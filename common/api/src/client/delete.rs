use std::borrow::Cow;

use common_core::ext::result::ToOkExt;
use http::{Method, Response};

use crate::{
    ApiResult,
    client::ApiClient,
    storage::Storage,
    transport::{Body, ReqBody, Transport},
};

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub async fn delete(&self, uri: impl Into<Cow<'static, str>>) -> ApiResult<Response<Body>> {
        let uri = uri.into();
        let req = || {
            self.request_builder(&uri)
                .method(Method::DELETE)
                .body(ReqBody::Empty)?
                .to_ok()
        };
        self.exec(req).await
    }
}
