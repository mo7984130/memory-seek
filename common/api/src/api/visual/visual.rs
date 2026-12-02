use type_core::VisualId;
use type_visual::model::visual::VisualView;

use crate::Result;
use crate::client::ApiClient;
use crate::storage::Storage;
use crate::transport::Transport;

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub async fn get_visual_info(&self, visual_id: VisualId) -> Result<VisualView> {
        self.get(format!("/visual/{}", visual_id)).await
    }
}
