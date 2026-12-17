use common_core::types::CursorPage;
use type_core::{CollectionId, VisualId};
use type_visual::model::{
    collection::{
        AddVisualsParam, ChangeCollectionInfoParam, CollectionIdTimeCursor, CollectionView,
        CreateCollectionParam, DeleteCollectionsParam, GetCollectionListParam,
        GetCollectionVisualListParam, RemoveVisualsParam,
    },
    visual::VisualView,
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

    pub async fn delete_collection(&self, collection_id: CollectionId) -> ApiResult<()> {
        let _: () = self
            .delete(format!("/visual/collection/{collection_id}"))
            .await?;
        Ok(())
    }

    pub async fn delete_collections(&self, collection_ids: Vec<CollectionId>) -> ApiResult<()> {
        let req = DeleteCollectionsParam { collection_ids };
        req.validate()?;
        let _: () = self.delete_body("/visual/collection", req).await?;
        Ok(())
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

    pub async fn add_visual_to_collection(
        &self,
        collection_id: CollectionId,
        visual_id: VisualId,
    ) -> ApiResult<CollectionView> {
        self.post_empty(format!("/visual/collection/{collection_id}/{visual_id}"))
            .await
    }

    pub async fn add_visuals_to_collection(
        &self,
        collection_id: CollectionId,
        visual_ids: Vec<VisualId>,
    ) -> ApiResult<CollectionView> {
        let req = AddVisualsParam { visual_ids };
        req.validate()?;
        self.post(format!("/visual/collection/{collection_id}/"), req)
            .await
    }

    pub async fn remove_visual_to_collection(
        &self,
        collection_id: CollectionId,
        visual_id: VisualId,
    ) -> ApiResult<CollectionView> {
        self.delete(format!("/visual/collection/{collection_id}/{visual_id}"))
            .await
    }

    pub async fn remove_visuals_to_collection(
        &self,
        collection_id: CollectionId,
        visual_ids: Vec<VisualId>,
    ) -> ApiResult<CollectionView> {
        let req = RemoveVisualsParam { visual_ids };
        req.validate()?;
        self.delete_body(format!("/visual/collection/{collection_id}/"), req)
            .await
    }

    pub async fn get_collection_visual_list(
        &self,
        collection_id: CollectionId,
    ) -> ApiResult<CursorPage<VisualView, CollectionIdTimeCursor>> {
        self.get(format!("/visual/collection/{collection_id}/"))
            .await
    }

    pub async fn query_collection_visual_list(
        &self,
        collection_id: CollectionId,
        req: GetCollectionVisualListParam,
    ) -> ApiResult<CursorPage<VisualView, CollectionIdTimeCursor>> {
        req.validate()?;
        self.query(format!("/visual/collection/{collection_id}/"), req)
            .await
    }
}
