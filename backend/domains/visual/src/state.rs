use std::{path::PathBuf, sync::Arc, thread};

use common_core::{
    ext::result::ToOkExt,
    type_registry::{FromRegistry, GetDepExt},
};
use common_crypto::token_cipher::SharedTokenCipher;
use deadpool_redis::Pool;
use multi_level_cache::CacheConfig;
use s3_client::S3Client;
use sea_orm::DatabaseConnection;
use tokio::sync::Semaphore;

use crate::{config::VisualConfig, process::VisualProcess, repo::visual::VisualRepo};

pub struct VisualState {
    pub db: DatabaseConnection,
    pub token_cipher: SharedTokenCipher,
    pub s3_client: S3Client,
    pub upload_semaphore: Arc<tokio::sync::Semaphore>,
    pub visual_repo: VisualRepo,
    pub data_dir: PathBuf,
    pub visual_process: Box<dyn VisualProcess>,
}
impl FromRegistry for VisualState {
    fn from_registry(
        registry: &common_core::type_registry::TypeRegistry,
    ) -> Result<Self, common_core::contextual::ContextualError> {
        let redis: Pool = registry.get_dep("Visual", "Redis")?;
        let cache_config: CacheConfig = registry.get_dep("Visual", "CacheConfig")?;
        let visual_repo = VisualRepo::new(redis.clone(), cache_config);

        let upload_semaphore = Arc::new(Semaphore::new(
            thread::available_parallelism()
                .expect("获取可用并行数错误")
                .get()
                * 2,
        ));

        let data_dir: PathBuf = registry.get_dep("Visual", "Path")?;

        let visual_config: VisualConfig = registry.get_dep("Visual", "VisualConfig")?;
        let visual_process = visual_config.process_config.backend();

        Self {
            db: registry.get_dep("Visual", "DB")?,
            token_cipher: registry.get_dep("Visual", "TokenCipher")?,
            s3_client: registry.get_dep("Visual", "S3Client")?,
            visual_repo,
            upload_semaphore,
            data_dir,
            visual_process,
        }
        .to_ok()
    }
}
