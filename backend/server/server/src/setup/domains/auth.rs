use auth::state::AuthState;
use common_core::{
    contextual::ContextualError,
    type_registry::{FromRegistry, TypeRegistry},
};
use tracing::debug;

use crate::config::AppConfig;

pub fn init(_config: &AppConfig, registry: &mut TypeRegistry) -> Result<(), ContextualError> {
    debug!("初始化 Auth");

    let state = AuthState::new_arc(registry)?;
    registry.insert(state);

    Ok(())
}
