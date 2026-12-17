use std::borrow::Cow;

use common_core::ext::result::ToOkExt;
use http::{Method, Response};
use serde::{Serialize, de::DeserializeOwned};

use crate::{
    ApiResult,
    client::ApiClient,
    storage::Storage,
    transport::{Body, ReqBody, Transport},
};

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub async fn get<Res: Send + Sync + DeserializeOwned>(
        &self,
        uri: impl Into<Cow<'static, str>>,
    ) -> ApiResult<Res> {
        let uri = uri.into();
        let req = || {
            self.request_builder(&uri)
                .method(Method::GET)
                .body(ReqBody::Empty)?
                .to_ok()
        };
        Self::decode_json(self.exec(req).await?).await
    }

    pub async fn query<Req: Send + Sync + Serialize, Res: Send + Sync + DeserializeOwned>(
        &self,
        uri: impl Into<Cow<'static, str>>,
        body: Req,
    ) -> ApiResult<Res> {
        let uri = uri.into();
        let data = Self::serialize(&body)?;
        let req = || {
            self.request_builder(&uri)
                .method(Method::GET)
                .body(ReqBody::Bytes(data.clone()))?
                .to_ok()
        };
        Self::decode_json(self.exec(req).await?).await
    }

    pub async fn get_raw(&self, uri: impl Into<Cow<'static, str>>) -> ApiResult<Response<Body>> {
        let uri = uri.into();
        let req = || {
            self.request_builder(&uri)
                .method(Method::GET)
                .body(ReqBody::Empty)?
                .to_ok()
        };
        self.exec(req).await
    }
}
