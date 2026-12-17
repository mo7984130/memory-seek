use std::sync::Arc;

use common_core::type_registry::{FromRegistry, GetDepExt};
use sea_orm::DatabaseConnection;
use visual::state::VisualState;

pub struct CliState {
    pub db: DatabaseConnection,
    pub visual_state: Arc<VisualState>,
}

impl FromRegistry for CliState {
    fn from_registry(
        registry: &common_core::type_registry::TypeRegistry,
    ) -> Result<Self, common_core::contextual::ContextualError> {
        let visual_state: Arc<VisualState> = registry.get_dep("Cli", "VisualState")?;
        Ok(Self {
            db: registry.get_dep("Cli", "Database")?,
            visual_state,
        })
    }
}
