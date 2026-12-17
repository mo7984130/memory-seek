mod body;
pub use body::{Body, ReqBody, StreamFactory};

pub mod impls;

use http::{Request, Response};
use std::sync::Arc;

use crate::error::ApiError;

pub trait Transport: Send + Sync {
    fn send(
        &self,
        request: Request<ReqBody>,
    ) -> impl Future<Output = Result<Response<Body>, ApiError>> + Send;
}

impl<T: Transport + ?Sized> Transport for Arc<T> {
    async fn send(&self, request: Request<ReqBody>) -> Result<Response<Body>, ApiError> {
        (**self).send(request).await
    }
}
impl<T: Transport + ?Sized> Transport for Box<T> {
    async fn send(&self, request: Request<ReqBody>) -> Result<Response<Body>, ApiError> {
        (**self).send(request).await
    }
}
