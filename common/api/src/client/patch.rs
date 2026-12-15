use std::borrow::Cow;

use common_core::ext::result::ToOkExt;
use http::Method;
use serde::{Serialize, de::DeserializeOwned};

use crate::{
    ApiResult,
    client::ApiClient,
    storage::Storage,
    transport::{ReqBody, Transport},
};

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub async fn patch<Req: Send + Sync + Serialize, Res: Send + Sync + DeserializeOwned>(
        &self,
        uri: impl Into<Cow<'static, str>>,
        body: Req,
    ) -> ApiResult<Res> {
        let uri = uri.into();
        let data = Self::serialize(&body)?;
        let req = || {
            self.request_builder(&uri)
                .method(Method::PATCH)
                .body(ReqBody::Bytes(data.clone()))?
                .to_ok()
        };
        Self::decode_json(self.exec(req).await?).await
    }
}
