use crate::{error::VisualResult, mapper};
use common_core::{
    contextual::ext::{EmitIfErrExt, IntoContextualExt},
    ext::result::ToOkExt,
    types::CursorPage,
};
use constant::RedisKeys::{self, visual::CACHE_DEFAULT_VISUAL_LIST_IDS_TTL};
use deadpool_redis::Pool;
use multi_level_cache::{CacheConfig, MultiLevelCache};
use sea_orm::ConnectionTrait;
use type_core::{UserId, VisualId};
use type_visual::{
    entity::viusal::{NewVisual, VisualRecord},
    model::visual::{GetVisualListParam, TimeVisualIdCursor},
};

use crate::error::VisualError;

pub struct VisualRepo {
    pub cache_visual_info: MultiLevelCache<VisualRecord, VisualError>,
    pub cache_default_visual_list:
        MultiLevelCache<CursorPage<VisualRecord, TimeVisualIdCursor>, VisualError>,
}
impl VisualRepo {
    pub fn new(redis: Pool, cfg: CacheConfig) -> Self {
        let cache_visual_info = MultiLevelCache::new(redis.clone(), cfg);
        let cache_default_visual_list = MultiLevelCache::new(redis, cfg);
        Self {
            cache_visual_info,
            cache_default_visual_list,
        }
    }
}

// 创建
impl VisualRepo {
    pub async fn insert_visual(
        &self,
        db: &impl ConnectionTrait,
        new_visual: NewVisual,
    ) -> VisualResult<VisualRecord> {
        let record = mapper::visual::insert_visual(db, new_visual).await?;
        self.cache_default_visual_list
            .invalidate(&constant::RedisKeys::visual::cache_default_visual_list_ids())
            .await
            .into_contextual()
            .emit_if_err();
        Ok(record)
    }
}

// 修改
impl VisualRepo {}

// 查询
impl VisualRepo {
    pub async fn load_visual_records(
        &self,
        db: &impl ConnectionTrait,
        _user_id: UserId,
        visual_ids: &[VisualId],
    ) -> VisualResult<Vec<Option<VisualRecord>>> {
        let visuals = self
            .cache_visual_info
            .get_or_load_batch(
                visual_ids,
                |id| RedisKeys::visual::cache_visual_info(*id),
                RedisKeys::visual::CACHE_VISUAL_INFO_TTL,
                |miss_ids| async move { mapper::visual::query_by_ids(db, &miss_ids).await },
                |visual| visual.id,
            )
            .await?;
        Ok(visuals)
    }

    pub async fn get_default_visual_list(
        &self,
        db: &impl ConnectionTrait,
        req: GetVisualListParam,
    ) -> VisualResult<CursorPage<VisualRecord, TimeVisualIdCursor>> {
        self.cache_default_visual_list
            .get_or_load(
                &constant::RedisKeys::visual::cache_default_visual_list_ids(),
                CACHE_DEFAULT_VISUAL_LIST_IDS_TTL,
                || async move {
                    mapper::visual::query_page(db, req.cursor, req.size)
                        .await?
                        .to_ok()
                },
            )
            .await
    }
}

// 删除
impl VisualRepo {}
