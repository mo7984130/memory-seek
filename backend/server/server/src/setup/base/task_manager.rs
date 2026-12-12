use common_core::{contextual::ContextualError, type_registry::TypeRegistry};
use common_tokio::TaskManager;
use tracing::{debug, info};

use crate::config::AppConfig;

pub async fn init(_config: &AppConfig, registry: &mut TypeRegistry) -> Result<(), ContextualError> {
    debug!("初始化TaskManager");
    let task_manager = TaskManager::new();

    registry.insert(task_manager);
    info!("初始化TaskManager成功");
    Ok(())
}
