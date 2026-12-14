use common_core::types::CursorPage;
use type_visual::model::visual::{GetVisualListParam, TimeVisualIdCursor, VisualView};

use crate::{ApiResult, client::ApiClient, storage::Storage, transport::Transport};

pub struct VisualList(CursorPage<VisualView, TimeVisualIdCursor>);
impl Default for VisualList {
    fn default() -> Self {
        Self(CursorPage {
            records: vec![],
            next_cursor: None,
            has_more: true,
        })
    }
}

impl VisualList {
    pub fn has_more(&self) -> bool {
        self.0.has_more
    }

    pub fn record(&self) -> &[VisualView] {
        &self.0.records
    }

    pub async fn next<T: Transport, S: Storage>(
        &mut self,
        client: ApiClient<T, S>,
    ) -> ApiResult<bool> {
        if !self.has_more() {
            return Ok(false);
        }

        let next_page = if self.0.next_cursor.is_none() {
            client.get_visual_list().await?
        } else {
            client
                .query_visual_list(GetVisualListParam {
                    cursor: self.0.next_cursor.clone(),
                    size: 64,
                })
                .await?
        };

        self.0.append(next_page);
        Ok(true)
    }
}
