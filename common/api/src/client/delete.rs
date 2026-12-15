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
    pub async fn delete<Res: DeserializeOwned>(
        &self,
        uri: impl Into<Cow<'static, str>>,
    ) -> ApiResult<Res> {
        let uri = uri.into();
        let req = || {
            self.request_builder(&uri)
                .method(Method::DELETE)
                .body(ReqBody::Empty)?
                .to_ok()
        };
        Self::decode_json(self.exec(req).await?).await
    }

    pub async fn delete_body<Req: Serialize, Res: DeserializeOwned>(
        &self,
        uri: impl Into<Cow<'static, str>>,
        body: Req,
    ) -> ApiResult<Res> {
        let uri = uri.into();
        let body = Self::serialize(&body)?;
        let req = || {
            self.request_builder(&uri)
                .method(Method::DELETE)
                .body(ReqBody::Bytes(body.clone()))?
                .to_ok()
        };
        Self::decode_json(self.exec(req).await?).await
    }
}
