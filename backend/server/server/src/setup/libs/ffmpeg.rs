use common_core::{
    contextual::{ContextualError, ext::ResultExt},
    type_registry::TypeRegistry,
};
use tracing::debug;
use video_processor::probe::DEFAULT_REQUIRMENTS;

use crate::config::AppConfig;

pub fn init(config: &AppConfig, registry: &mut TypeRegistry) -> Result<(), ContextualError> {
    debug!("初始化 Ffmpeg");
    let cfg = config.video_processor_config.clone();
    let ffmpeg = video_processor::probe::Ffmpeg::probe(cfg.ffmpeg_path, &DEFAULT_REQUIRMENTS)
        .contextual_error(common_core::contextual::Reason::BuildFail, "探测FFmpeg失败")?;
    registry.insert(ffmpeg);
    Ok(())
}
