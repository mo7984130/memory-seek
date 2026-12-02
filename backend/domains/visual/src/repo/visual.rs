use crate::{error::Result, mapper};
use constant::RedisKeys;
use deadpool_redis::Pool;
use multi_level_cache::{CacheConfig, MultiLevelCache};
use type_core::{UserId, VisualId};
use type_visual::entity::viusal::VisualRecord;

use crate::{error::VisualError, state::VisualState};

pub struct VisualRepo {
    pub cache_visual_info: MultiLevelCache<VisualRecord, VisualError>,
}
impl VisualRepo {
    pub fn new(redis: Pool, cfg: CacheConfig) -> Self {
        let cache_visual_info = MultiLevelCache::new(redis, cfg);
        Self { cache_visual_info }
    }
}

// 创建
impl VisualRepo {}

// 修改
impl VisualRepo {}

// 查询
impl VisualRepo {
    pub async fn load_visual_records(
        &self,
        state: &VisualState,
        _user_id: UserId,
        visual_ids: &[VisualId],
    ) -> Result<Vec<Option<VisualRecord>>> {
        let visuals = self
            .cache_visual_info
            .get_or_load_batch(
                visual_ids,
                |id| RedisKeys::visual::cache_visual_info(*id),
                RedisKeys::visual::CACHE_VISUAL_INFO_TTL,
                |miss_ids| async move { mapper::visual::query_by_ids(&state.db, &miss_ids).await },
                |visual| visual.id,
            )
            .await?;
        Ok(visuals)
    }
}

// 删除
impl VisualRepo {}
