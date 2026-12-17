use common_core::{
    contextual::{ContextualError, from::sea_orm::ContextualDbErrExt},
    type_registry::{GetDepExt, TypeRegistry},
};
use dc_task::{queue::TaskQueue, runtime::TaskRuntime};
use sea_orm::DatabaseConnection;
use tracing::{debug, info};

use crate::config::AppConfig;

pub async fn init(config: &AppConfig, registry: &mut TypeRegistry) -> Result<(), ContextualError> {
    debug!("初始化Job");
    let cfg = config.job_config.clone();
    let db: DatabaseConnection = registry.get_dep("Job", "Db")?;

    TaskQueue::ensure_schema(&db)
        .await
        .db_err("同步DcTask表错误")?;

    let queue = TaskQueue::new(db);
    let runtime = TaskRuntime::new(queue, cfg);

    registry.insert(runtime);
    info!("初始化DcTaskRuntime成功");
    Ok(())
}
