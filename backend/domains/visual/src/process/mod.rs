use std::pin::Pin;

use crate::{
    error::{VisualError, VisualResult},
    process::{local::LocalVisualProcess, oss::OssVisualProcess},
    service::transcode::TranscodeDerivative,
};
use async_trait::async_trait;
use bytes::Bytes;
use common_core::contextual::{ContextualError, ext::IntoContextualExt};
use futures_util::{Stream, TryStreamExt};
use serde::{Deserialize, Serialize};
use type_core::visual::VisualFormat;
use type_visual::visual_token::{VideoTokenType, VisualTokenKind};

mod local;
mod oss;

pub enum VisualDownloadData {
    Buffer {
        bytes: Bytes,
        format: VisualFormat,
    },
    Stream {
        stream: Pin<Box<dyn Stream<Item = VisualResult<Bytes>> + Send>>,
        format: VisualFormat,
    },
}

#[async_trait]
pub trait VisualProcess: Send + Sync + 'static {
    async fn process(
        &self,
        s3: &s3_client::S3Client,
        file_id: &str,
        kind: type_visual::visual_token::VisualTokenKind,
        format: VisualFormat,
    ) -> VisualResult<VisualDownloadData> {
        match kind {
            VisualTokenKind::Image(image_kind) => {
                self.process_image(s3, file_id, image_kind, format).await
            }
            VisualTokenKind::Video(video_kind) => {
                self.process_video(s3, file_id, video_kind, format).await
            }
        }
    }

    async fn process_image(
        &self,
        s3: &s3_client::S3Client,
        file_id: &str,
        kind: type_visual::visual_token::ImageTokenType,
        format: VisualFormat,
    ) -> VisualResult<VisualDownloadData>;

    async fn process_video(
        &self,
        s3: &s3_client::S3Client,
        file_id: &str,
        kind: type_visual::visual_token::VideoTokenType,
        format: VisualFormat,
    ) -> VisualResult<VisualDownloadData> {
        match kind {
            VideoTokenType::Thumbnail => {
                let bytes = s3
                    .download(&format!(
                        "{}/{}.mp4",
                        file_id,
                        TranscodeDerivative::Thumbnail.as_str()
                    ))
                    .await
                    .into_contextual()?;
                Ok(VisualDownloadData::Buffer { bytes, format })
            }
            VideoTokenType::Preview => {
                let bytes = s3
                    .download(&format!(
                        "{}/{}.mp4",
                        file_id,
                        TranscodeDerivative::Preview.as_str()
                    ))
                    .await
                    .into_contextual()?;
                Ok(VisualDownloadData::Buffer { bytes, format })
            }
            VideoTokenType::Original => {
                let stream = s3
                    .get_download_stream(file_id)
                    .await
                    .into_contextual()?
                    .response
                    .bytes_stream()
                    .map_err(|err| {
                        VisualError::from(ContextualError::error(
                            common_core::contextual::Reason::NetworkError,
                            "网络错误",
                            err,
                        ))
                    });
                Ok(VisualDownloadData::Stream {
                    stream: Box::pin(stream),
                    format,
                })
            }
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct VisualProcessConfig {
    // 是否使用OSS作为处理后端
    // 否的话为本地
    oss: bool,
    #[serde(default = "default_ffmpeg_path")]
    pub ffmpeg_path: String,
    #[serde(default = "default_thumb_duration")]
    pub thumb_duration_secs: u32,
    #[serde(default = "default_thumb_width")]
    pub thumb_max_width: u32,
    #[serde(default = "default_preview_height")]
    pub preview_max_height: u32,
    #[serde(default = "default_av1_crf")]
    pub av1_crf: u32,
    #[serde(default = "default_av1_preset")]
    pub av1_preset: u32,
}
impl Default for VisualProcessConfig {
    fn default() -> Self {
        Self {
            oss: true,
            ffmpeg_path: default_ffmpeg_path(),
            thumb_duration_secs: default_thumb_duration(),
            thumb_max_width: default_thumb_width(),
            preview_max_height: default_preview_height(),
            av1_crf: default_av1_crf(),
            av1_preset: default_av1_preset(),
        }
    }
}
fn default_ffmpeg_path() -> String {
    "ffmpeg".to_owned()
}
fn default_thumb_duration() -> u32 {
    4
}
fn default_thumb_width() -> u32 {
    640
}
fn default_preview_height() -> u32 {
    1080
}
fn default_av1_crf() -> u32 {
    35
}
fn default_av1_preset() -> u32 {
    8
}

impl VisualProcessConfig {
    pub fn backend(&self) -> Box<dyn VisualProcess> {
        if self.oss {
            Box::new(OssVisualProcess)
        } else {
            Box::new(LocalVisualProcess)
        }
    }

    pub fn validate(&self) -> std::result::Result<(), String> {
        if self.ffmpeg_path.trim().is_empty() {
            return Err("ffmpeg_path 不能为空".to_owned());
        }
        if self.thumb_max_width == 0 || self.preview_max_height == 0 {
            return Err("缩略/预览尺寸必须大于 0".to_owned());
        }
        if self.av1_crf > 63 {
            return Err("av1_crf 必须在 0-63 之间".to_owned());
        }
        if self.av1_preset > 13 {
            return Err("av1_preset 必须在 0-13 之间".to_owned());
        }
        Ok(())
    }
}
