use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct VideoProcessorConfig {
    #[serde(default = "default_ffmpeg_path")]
    pub ffmpeg_path: String,
}
impl Default for VideoProcessorConfig {
    fn default() -> Self {
        Self {
            ffmpeg_path: default_ffmpeg_path(),
        }
    }
}
fn default_ffmpeg_path() -> String {
    "ffmpeg".to_owned()
}
