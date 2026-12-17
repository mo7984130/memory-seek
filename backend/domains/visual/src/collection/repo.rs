use common_core::{contextual::ext::IntoContextualExt, types::CursorPage};
use constant::RedisKeys::{self, visual::CACHE_COLLECTION_LIST_TTL};
use deadpool_redis::Pool;
use multi_level_cache::{CacheConfig, MultiLevelCache};
use sea_orm::{ConnectionTrait, DatabaseTransaction};
use type_core::UserId;
use type_visual::{
    entity::collection::{CollectionRecord, NewCollection},
    model::collection::{
        ChangeCollectionInfoParam, CollectionIdTimeCursor, DEFAULT_COLLECTION_LIST_SIZE,
        GetCollectionListParam,
    },
};

use crate::{
    collection::{collection_mapper, collection_visual_mapper},
    error::{VisualError, VisualResult},
    ids::{ExistingVisualId, OwnedCollectionId, OwnedCollectionIds},
};

pub struct CollectionRepo {
    cache_collection_list:
        MultiLevelCache<CursorPage<CollectionRecord, CollectionIdTimeCursor>, VisualError>,
}
impl CollectionRepo {
    pub fn new(redis: Pool, cfg: CacheConfig) -> Self {
        let cache_collection_list = MultiLevelCache::new(redis.clone(), cfg);
        Self {
            cache_collection_list,
        }
    }
}

// 创建
impl CollectionRepo {
    pub async fn create(
        &self,
        db: &impl ConnectionTrait,
        user_id: UserId,
        new_collection: NewCollection,
    ) -> VisualResult<CollectionRecord> {
        let record = collection_mapper::create(db, new_collection).await?;
        self.on_change(user_id).await?;
        Ok(record)
    }

    pub async fn add_visuals(
        &self,
        txn: &DatabaseTransaction,
        owned_collection_id: OwnedCollectionId,
        visual_ids: &[ExistingVisualId],
    ) -> VisualResult<()> {
        collection_visual_mapper::add_visuals(txn, owned_collection_id, visual_ids).await?;
        self.on_change(owned_collection_id.owner()).await?;
        Ok(())
    }
}

// 修改
impl CollectionRepo {
    pub(super) async fn change_info(
        &self,
        db: &impl ConnectionTrait,
        owned_collection_id: OwnedCollectionId,
        req: &ChangeCollectionInfoParam,
    ) -> VisualResult<CollectionRecord> {
        let record = collection_mapper::change_info(
            db,
            owned_collection_id,
            req.name.clone(),
            req.description.clone(),
        )
        .await?;
        self.on_change(owned_collection_id.owner()).await?;
        Ok(record)
    }
}

// 查询
impl CollectionRepo {
    pub(super) async fn get_list(
        &self,
        db: &impl ConnectionTrait,
        user_id: UserId,
        req: GetCollectionListParam,
    ) -> VisualResult<CursorPage<CollectionRecord, CollectionIdTimeCursor>> {
        // 首页
        let page = if req.cursor.is_none() && req.size.is_none() {
            self.cache_collection_list
                .get_or_load(
                    &RedisKeys::visual::cache_collection_list(user_id),
                    CACHE_COLLECTION_LIST_TTL,
                    || async move {
                        collection_mapper::query_list(
                            db,
                            user_id,
                            None,
                            DEFAULT_COLLECTION_LIST_SIZE,
                        )
                        .await
                    },
                )
                .await?
        } else {
            let cursor = req.cursor;
            let size = req.size.unwrap_or(DEFAULT_COLLECTION_LIST_SIZE);
            collection_mapper::query_list(db, user_id, cursor, size).await?
        };

        Ok(page)
    }
}

// 删除
impl CollectionRepo {
    pub(super) async fn deletes(
        &self,
        db: &DatabaseTransaction,
        collection_ids: &OwnedCollectionIds,
    ) -> VisualResult<()> {
        collection_mapper::deletes(db, collection_ids).await?;
        self.on_change(collection_ids.owner()).await?;
        Ok(())
    }

    pub async fn remove_visuals(
        &self,
        txn: &DatabaseTransaction,
        collection_id: OwnedCollectionId,
        visual_ids: &[ExistingVisualId],
    ) -> VisualResult<u64> {
        let rows = collection_visual_mapper::remove_visuals(txn, collection_id, visual_ids).await?;
        self.on_change(collection_id.owner()).await?;
        Ok(rows)
    }
}

impl CollectionRepo {
    async fn on_change(&self, user_id: UserId) -> VisualResult<()> {
        self.cache_collection_list
            .invalidate(&RedisKeys::visual::cache_collection_list(user_id))
            .await
            .into_contextual()?;
        Ok(())
    }
}
