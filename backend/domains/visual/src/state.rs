use common_core::{
    ext::result::ToOkExt,
    type_registry::{FromRegistry, GetDepExt},
};
use common_crypto::token_cipher::SharedTokenCipher;
use deadpool_redis::Pool;
use multi_level_cache::CacheConfig;
use sea_orm::DatabaseConnection;

use crate::repo::visual::VisualRepo;

pub struct VisualState {
    pub db: DatabaseConnection,
    pub token_cipher: SharedTokenCipher,
    pub visual_repo: VisualRepo,
}
impl FromRegistry for VisualState {
    fn from_registry(
        registry: &common_core::type_registry::TypeRegistry,
    ) -> Result<Self, common_core::contextual::ContextualError> {
        let redis: Pool = registry.get_dep("Visual", "Redis")?;
        let cache_config: CacheConfig = registry.get_dep("Visual", "CacheConfig")?;
        let visual_repo = VisualRepo::new(redis.clone(), cache_config.clone());

        Self {
            db: registry.get_dep("Visual", "DB")?,
            token_cipher: registry.get_dep("Visual", "TokenCipher")?,
            visual_repo,
        }
        .to_ok()
    }
}
