use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Instant,
};

use async_trait::async_trait;
use common_core::contextual::ext::IntoContextualExt;
use dc_task::{
    entity::TaskRecord,
    worker::{TaskHandler, TaskOutcome},
};
use futures_util::StreamExt;
use s3_client::S3Client;
use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tracing::{info, warn};
use type_core::VisualId;
use video_processor::probe::Ffmpeg;

use crate::{error::VisualResult, process::VisualProcessConfig, visual};

pub const TRANSCODE_TASK_KIND: &str = "visual.transcode";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TranscodeDerivative {
    Thumbnail,
    Preview,
}
impl TranscodeDerivative {
    pub fn as_str(self) -> &'static str {
        match self {
            TranscodeDerivative::Thumbnail => "thumbnail",
            TranscodeDerivative::Preview => "preview",
        }
    }
}
impl std::fmt::Display for TranscodeDerivative {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TranscodePayload {
    pub derivative: TranscodeDerivative,
    pub visual_id: VisualId,
    pub file_id: String,
    pub ext: String,
}

pub struct VideoTranscodeHandler {
    s3: S3Client,
    db: DatabaseConnection,
    tmp_dir: PathBuf,
    config: VisualProcessConfig,
    ffmpeg: Ffmpeg,
}

impl VideoTranscodeHandler {
    pub fn new(
        s3: S3Client,
        db: DatabaseConnection,
        tmp_dir: PathBuf,
        config: VisualProcessConfig,
        ffmpeg: Ffmpeg,
    ) -> Self {
        Self {
            db,
            s3,
            tmp_dir,
            config,
            ffmpeg,
        }
    }

    async fn run(&self, task: TaskRecord) -> Result<TaskOutcome, TranscodeError> {
        let payload: TranscodePayload = serde_json::from_value(task.payload)
            .map_err(|error| TranscodeError::Payload(error.to_string()))?;

        // 确认影像是否未被删除
        if !visual::exist(&self.db, payload.visual_id).await? {
            info!("开始转码前, 影像已被删除, 跳过转码");
            return Ok(TaskOutcome::Cancelled(
                "开始转码前, 影像已被删除, 跳过转码".to_string(),
            ));
        }

        let input = self.download(&payload).await?;
        let output = tempfile::Builder::new()
            .suffix(".mp4")
            .tempfile_in(&self.tmp_dir)?;

        let started = Instant::now();
        run_ffmpeg(
            &self.config,
            &self.ffmpeg,
            payload.derivative,
            input.path(),
            output.path(),
        )
        .await?;
        let elapsed = started.elapsed();

        // 上传前再次确认影像是否未被删除
        if !visual::exist(&self.db, payload.visual_id).await? {
            info!("转码完成后, 影像被删除, 跳过上传");
            return Ok(TaskOutcome::Cancelled(
                "转码完成后, 影像被删除, 跳过上传".to_string(),
            ));
        }
        let object_key = format!("{}/{}.mp4", payload.file_id, payload.derivative.as_str());
        self.s3
            .upload_file(&object_key, output.path(), "video/mp4")
            .await?;

        info!(
            visual_id = ?task.subject_id,
            derivative = %payload.derivative,
            duration = ?elapsed,
            "视频衍生片生成完成"
        );
        Ok(TaskOutcome::Done)
    }

    async fn download(
        &self,
        payload: &TranscodePayload,
    ) -> Result<tempfile::NamedTempFile, TranscodeError> {
        let temp = tempfile::Builder::new()
            .suffix(&format!(".{}", payload.ext))
            .tempfile_in(&self.tmp_dir)?;

        let mut file = tokio::fs::File::create(temp.path()).await?;
        let mut stream = self
            .s3
            .get_download_stream(&payload.file_id)
            .await?
            .bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
        }
        file.flush().await?;
        drop(file);
        Ok(temp)
    }

    pub async fn delete(s3: &S3Client, file_id: &str) -> VisualResult<()> {
        let thumbnail = Self::derivative_file_id(TranscodeDerivative::Thumbnail, file_id);
        let preview = Self::derivative_file_id(TranscodeDerivative::Preview, file_id);
        s3.delete_batch(vec![thumbnail, preview])
            .await
            .into_contextual()?;
        Ok(())
    }

    fn derivative_file_id(derivative: TranscodeDerivative, file_id: &str) -> String {
        format!("{}/{}.mp4", file_id, derivative.as_str())
    }
}

#[async_trait]
impl TaskHandler for VideoTranscodeHandler {
    fn kind(&self) -> &'static str {
        TRANSCODE_TASK_KIND
    }

    async fn handle(&self, task: TaskRecord) -> TaskOutcome {
        let task_id = task.id;
        match self.run(task).await {
            Ok(outcome) => outcome,
            Err(error) => {
                warn!(
                    task_id = %task_id,
                    error = %error,
                    "视频转码失败"
                );
                TaskOutcome::Failed(error.to_string())
            }
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TranscodeError {
    #[error("payload 错误: {0}")]
    Payload(String),
    #[error("DB 错误: {0}")]
    Db(#[from] crate::error::VisualError),
    #[error("S3 错误: {0}")]
    S3(#[from] s3_client::S3Error),
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),
    #[error("ffmpeg 错误: {0}")]
    Ffmpeg(String),
}

async fn run_ffmpeg(
    cfg: &VisualProcessConfig,
    ffmpeg: &Ffmpeg,
    kind: TranscodeDerivative,
    input: &Path,
    output: &Path,
) -> Result<(), TranscodeError> {
    let mut cmd = Command::new(ffmpeg.path());
    cmd.args(build_args(cfg, kind, input, output));
    cmd.kill_on_drop(true);
    #[cfg(unix)]
    cmd.process_group(0);
    cmd.stdin(Stdio::null());

    let result = cmd.output().await?;
    if !result.status.success() {
        return Err(TranscodeError::Ffmpeg(format!(
            "退出码 {:?}: {}",
            result.status.code(),
            stderr_tail(&result.stderr, 8)
        )));
    }
    Ok(())
}

fn build_args(
    cfg: &VisualProcessConfig,
    kind: TranscodeDerivative,
    input: &Path,
    output: &Path,
) -> Vec<String> {
    let mut args = vec!["-y".to_owned()];

    if matches!(kind, TranscodeDerivative::Thumbnail) {
        args.extend([
            "-ss".to_owned(),
            "0".to_owned(),
            "-t".to_owned(),
            cfg.thumb_duration_secs.to_string(),
        ]);
    }

    args.extend(["-i".to_owned(), input.display().to_string()]);

    match kind {
        TranscodeDerivative::Thumbnail => {
            args.extend([
                "-an".to_owned(),
                "-vf".to_owned(),
                format!("scale=min({}\\,iw):-2", cfg.thumb_max_width),
            ]);
        }
        TranscodeDerivative::Preview => {
            args.extend([
                "-vf".to_owned(),
                format!("scale=-2:min({}\\,ih)", cfg.preview_max_height),
                "-c:a".to_owned(),
                "aac".to_owned(),
                "-b:a".to_owned(),
                "128k".to_owned(),
                "-ac".to_owned(),
                "2".to_owned(),
            ]);
        }
    }

    args.extend([
        "-c:v".to_owned(),
        "libsvtav1".to_owned(),
        "-preset".to_owned(),
        cfg.av1_preset.to_string(),
        "-crf".to_owned(),
        cfg.av1_crf.to_string(),
        "-pix_fmt".to_owned(),
        "yuv420p".to_owned(),
        "-r".to_owned(),
        "30".to_owned(),
        "-movflags".to_owned(),
        "+faststart".to_owned(),
        output.display().to_string(),
    ]);

    args
}

fn stderr_tail(stderr: &[u8], max_lines: usize) -> String {
    let text = String::from_utf8_lossy(stderr);
    let lines: Vec<&str> = text
        .lines()
        .map(|line| line.rsplit('\r').next().unwrap_or_default().trim_end())
        .filter(|line| !line.is_empty())
        .collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}
