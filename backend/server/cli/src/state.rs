use common_core::type_registry::{FromRegistry, GetDepExt};
use sea_orm::DatabaseConnection;
use visual::state::VisualState;

pub struct CliState {
    pub db: DatabaseConnection,
    pub visual_state: VisualState,
}

impl FromRegistry for CliState {
    fn from_registry(
        registry: &common_core::type_registry::TypeRegistry,
    ) -> Result<Self, common_core::contextual::ContextualError> {
        Ok(Self {
            db: registry.get_dep("Cli", "Database")?,
            visual_state: VisualState::from_registry(registry)?,
        })
    }
}
