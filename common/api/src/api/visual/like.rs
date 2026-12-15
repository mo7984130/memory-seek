use type_core::VisualId;

use crate::{ApiResult, client::ApiClient, storage::Storage, transport::Transport};

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub async fn like(&self, visual_id: VisualId) -> ApiResult<()> {
        self.post_empty(format!("/visual/like/{}", visual_id)).await
    }

    pub async fn unlike(&self, visual_id: VisualId) -> ApiResult<()> {
        let _: () = self.delete(format!("/visual/like/{}", visual_id)).await?;
        Ok(())
    }
}
