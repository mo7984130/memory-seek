use common_core::{contextual::ContextualError, type_registry::TypeRegistry};
use tracing::debug;

use crate::config::AppConfig;

pub fn init(config: &AppConfig, registry: &mut TypeRegistry) -> Result<(), ContextualError> {
    debug!("初始化 Visual");
    let cfg = config.visual_config.clone();
    registry.insert(cfg);
    Ok(())
}
