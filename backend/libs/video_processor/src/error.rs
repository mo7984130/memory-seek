use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum VideoProcessorError {
    #[error("ffmpeg 启动失败: {path} ({source})")]
    Spawn {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("ffmpeg 探测失败: {0}")]
    Probe(String),

    #[error("ffmpeg 版本过低, 当前 {found}, 最低要求 {required}")]
    VersionTooOld { found: String, required: String },

    #[error("ffmpeg 缺少所需编码器: {0}")]
    MissingEncoder(String),

    #[error("ffmpeg 执行失败: {0}")]
    Ffmpeg(String),
}
pub(crate) type VResult<T> = std::result::Result<T, VideoProcessorError>;
