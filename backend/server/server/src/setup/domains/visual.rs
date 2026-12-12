use common_core::{
    contextual::ContextualError,
    type_registry::{FromRegistry, TypeRegistry},
};
use tracing::debug;
use visual::state::VisualState;

use crate::config::AppConfig;

pub fn init(config: &AppConfig, registry: &mut TypeRegistry) -> Result<(), ContextualError> {
    debug!("初始化 Visual");
    let cfg = config.visual_config.clone();
    registry.insert(cfg);

    let state = VisualState::new_arc(registry)?;
    registry.insert(state);

    Ok(())
}
