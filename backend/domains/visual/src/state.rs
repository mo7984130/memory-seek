use std::{sync::Arc, thread};

use common_core::{
    contextual::ext::ResultExt,
    ext::result::ToOkExt,
    type_registry::{FromRegistry, GetDepExt},
    types::Dirs,
};
use common_crypto::token_cipher::SharedTokenCipher;
use dc_task::{queue::TaskQueue, runtime::TaskRuntime};
use deadpool_redis::Pool;
use multi_level_cache::CacheConfig;
use s3_client::S3Client;
use sea_orm::DatabaseConnection;
use tokio::sync::Semaphore;
use video_processor::probe::Ffmpeg;

use crate::{
    collection::CollectionRepo, config::VisualConfig, process::VisualProcess,
    transcode::VideoTranscodeHandler, visual::VisualRepo,
};

pub struct VisualState {
    pub db: DatabaseConnection,
    pub token_cipher: SharedTokenCipher,
    pub s3_client: S3Client,
    pub upload_semaphore: Arc<tokio::sync::Semaphore>,
    pub dirs: Dirs,
    pub task_queue: TaskQueue,

    pub visual_process: Box<dyn VisualProcess>,
    pub ffmpeg: Ffmpeg,

    pub visual_repo: VisualRepo,
    pub collection_repo: CollectionRepo,
}
impl FromRegistry for VisualState {
    fn from_registry(
        registry: &common_core::type_registry::TypeRegistry,
    ) -> Result<Self, common_core::contextual::ContextualError> {
        let redis: Pool = registry.get_dep("Visual", "Redis")?;
        let db: DatabaseConnection = registry.get_dep("Visual", "DB")?;
        let s3_client: S3Client = registry.get_dep("Visual", "S3Client")?;
        let dirs: Dirs = registry.get_dep("Visual", "Dirs")?;

        let cache_config: CacheConfig = registry.get_dep("Visual", "CacheConfig")?;
        let visual_repo = VisualRepo::new(redis.clone(), cache_config);
        let collection_repo = CollectionRepo::new(redis.clone(), cache_config);

        let upload_semaphore = Arc::new(Semaphore::new(
            thread::available_parallelism()
                .expect("获取可用并行数错误")
                .get()
                * 2,
        ));

        let visual_config: VisualConfig = registry.get_dep("Visual", "VisualConfig")?;
        let visual_process = visual_config.process_config.backend();
        let ffmpeg: Ffmpeg = registry.get_dep("Visual", "Ffmpeg")?;

        let task_runtime: TaskRuntime = registry.get_dep("Visual", "TaskRuntime")?;
        task_runtime
            .register(VideoTranscodeHandler::new(
                s3_client.clone(),
                db.clone(),
                dirs.tmp.clone(),
                visual_config.process_config,
                ffmpeg.clone(),
            ))
            .contextual_error(
                common_core::contextual::Reason::BuildFail,
                "注册任务处理器失败",
            )?;

        Self {
            db,
            token_cipher: registry.get_dep("Visual", "TokenCipher")?,
            s3_client,
            upload_semaphore,
            dirs,
            task_queue: task_runtime.queue().clone(),

            visual_process,
            ffmpeg,

            visual_repo,
            collection_repo,
        }
        .to_ok()
    }
}
