use common_core::types::CursorPage;
use type_core::CollectionId;
use type_visual::model::collection::{
    ChangeCollectionInfoParam, CollectionIdTimeCursor, CollectionView, CreateCollectionParam,
    GetCollectionListParam,
};
use validator::Validate;

use crate::{ApiResult, client::ApiClient, storage::Storage, transport::Transport};

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub async fn get_collection_list(
        &self,
    ) -> ApiResult<CursorPage<CollectionView, CollectionIdTimeCursor>> {
        self.get("/visual/collection").await
    }

    pub async fn query_collection_list(
        &self,
        req: GetCollectionListParam,
    ) -> ApiResult<CursorPage<CollectionView, CollectionIdTimeCursor>> {
        req.validate()?;
        self.query("/visual/collection", req).await
    }

    pub async fn create_collection(&self, req: CreateCollectionParam) -> ApiResult<CollectionView> {
        req.validate()?;
        self.post("/visual/collection", req).await
    }

    pub async fn change_collection_info(
        &self,
        collection_id: CollectionId,
        req: ChangeCollectionInfoParam,
    ) -> ApiResult<CollectionView> {
        req.validate()?;
        self.patch(format!("/visual/collection/{collection_id}"), req)
            .await
    }

    pub async fn delete_collection(&self, collection_id: CollectionId) -> ApiResult<()> {
        self.delete(format!("/visual/collection/{collection_id}"))
            .await?;
        Ok(())
    }
}
