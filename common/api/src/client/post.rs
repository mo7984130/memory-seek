use std::borrow::Cow;

use bytes::Bytes;
use common_core::ext::result::ToOkExt;
use http::Method;
use serde::{Serialize, de::DeserializeOwned};

use crate::{
    ApiResult,
    client::ApiClient,
    storage::Storage,
    transport::{ReqBody, StreamFactory, Transport},
};

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub async fn post<Req: Send + Sync + Serialize, Res: Send + Sync + DeserializeOwned>(
        &self,
        uri: impl Into<Cow<'static, str>>,
        body: Req,
    ) -> ApiResult<Res> {
        let uri = uri.into();
        let data = Self::serialize(&body)?;
        let req = || {
            self.request_builder(&uri)
                .method(Method::POST)
                .body(ReqBody::Bytes(data.clone()))?
                .to_ok()
        };
        Self::decode_json(self.exec(req).await?).await
    }

    pub async fn post_empty<Res: Send + Sync + DeserializeOwned>(
        &self,
        uri: impl Into<Cow<'static, str>>,
    ) -> ApiResult<Res> {
        let uri = uri.into();
        let req = || {
            self.request_builder(&uri)
                .method(Method::POST)
                .body(ReqBody::Empty)?
                .to_ok()
        };
        Self::decode_json(self.exec(req).await?).await
    }

    pub async fn post_raw<Res: Send + Sync + DeserializeOwned>(
        &self,
        uri: impl Into<Cow<'static, str>>,
        body: Bytes,
    ) -> ApiResult<Res> {
        let uri = uri.into();
        let req = || {
            self.request_builder(&uri)
                .method(Method::POST)
                .body(ReqBody::Bytes(body.clone()))?
                .to_ok()
        };
        Self::decode_json(self.exec(req).await?).await
    }

    pub async fn post_stream<Res: Send + Sync + DeserializeOwned>(
        &self,
        uri: impl Into<Cow<'static, str>>,
        stream: StreamFactory,
    ) -> ApiResult<Res> {
        let uri = uri.into();
        let body = ReqBody::Stream(stream);
        let req = || {
            self.request_builder(&uri)
                .method(Method::POST)
                .body(body.clone())?
                .to_ok()
        };
        Self::decode_json(self.exec(req).await?).await
    }

    pub async fn post_no_auth<Req: Send + Sync + Serialize, Res: Send + Sync + DeserializeOwned>(
        &self,
        uri: impl Into<Cow<'static, str>>,
        body: Req,
    ) -> ApiResult<Res> {
        let req = self
            .request_builder(&uri.into())
            .method(Method::POST)
            .body(ReqBody::Bytes(Self::serialize(&body)?))?;
        Self::decode_json(self.exec_no_auth(req).await?).await
    }
}
