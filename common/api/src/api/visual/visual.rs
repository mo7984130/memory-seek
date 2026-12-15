use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

use bytes::Bytes;

use common_core::ext::result::ToOkExt;
use common_core::types::CursorPage;
use http_body::Frame;
use type_core::VisualId;
use type_core::visual::VisualTokenView;
use type_visual::model::visual::{
    ExistsByHashesParam, GetVisualListParam, TimeVisualIdCursor, VisualView,
};
use validator::Validate;

use crate::ApiResult;
use crate::client::ApiClient;
use crate::error::ApiError;
use crate::storage::Storage;
use crate::transport::{Body, StreamFactory, Transport};

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub async fn get_visual_info(&self, visual_id: VisualId) -> ApiResult<VisualView> {
        self.get(format!("/visual/{}", visual_id)).await
    }

    pub async fn upload_visual(&self, path: impl Into<PathBuf>) -> ApiResult<VisualView> {
        let path = path.into();
        let fac: StreamFactory = Arc::new(move || {
            let path = path.clone();
            Box::pin(async move {
                let file = tokio::fs::File::open(&path).await?;
                let stream = tokio_util::io::ReaderStream::new(file);
                let body = http_body_util::StreamBody::new(tokio_stream::StreamExt::map(
                    stream,
                    |chunk| chunk.map(Frame::data).map_err(ApiError::from),
                ));
                Ok(Box::pin(body)
                    as Pin<
                        Box<dyn http_body::Body<Data = Bytes, Error = ApiError> + Send>,
                    >)
            })
        });
        self.post_stream("/visual", fac).await
    }

    pub async fn exists_by_hashes(&self, req: ExistsByHashesParam) -> ApiResult<Vec<bool>> {
        req.validate()?;

        self.post("/visual/exists-by-hashes", req).await
    }

    pub fn hash(bytes: &[u8]) -> String {
        blake3::hash(bytes).to_string()
    }

    pub async fn get_visual_list(&self) -> ApiResult<CursorPage<VisualView, TimeVisualIdCursor>> {
        self.get("/visual").await
    }

    pub async fn query_visual_list(
        &self,
        req: GetVisualListParam,
    ) -> ApiResult<CursorPage<VisualView, TimeVisualIdCursor>> {
        req.validate()?;
        self.query("/visual", req).await
    }

    pub async fn download(&self, token_str: &VisualTokenView) -> ApiResult<Body> {
        self.get_raw(format!("/visual/token/{}", token_str))
            .await?
            .into_body()
            .to_ok()
    }

    pub async fn delete_visual(&self, visual_id: VisualId) -> ApiResult<()> {
        let _: () = self.delete(format!("/visual/{}", visual_id)).await?;
        Ok(())
    }
}
