mod body;
pub use body::{Body, ReqBody, StreamFactory};

pub mod impls;

use http::{Request, Response};
use std::{error::Error, sync::Arc};

#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    /// 请求构建失败(URI、请求头等非法),与网络状态无关。
    #[error("请求构建失败: {0}")]
    Build(#[from] http::Error),

    /// 网络传输失败,流式响应体读取过程中的错误也归入此类。
    #[error("传输失败: {0}")]
    Reqwest(#[from] reqwest::Error),

    #[error("Io错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("其他错误: {0}")]
    Other(#[from] Box<dyn Error + Send + Sync>),
}

pub trait Transport: Send + Sync {
    fn send(
        &self,
        request: Request<ReqBody>,
    ) -> impl Future<Output = Result<Response<Body>, TransportError>> + Send;
}

impl<T: Transport + ?Sized> Transport for Arc<T> {
    async fn send(&self, request: Request<ReqBody>) -> Result<Response<Body>, TransportError> {
        (**self).send(request).await
    }
}
impl<T: Transport + ?Sized> Transport for Box<T> {
    async fn send(&self, request: Request<ReqBody>) -> Result<Response<Body>, TransportError> {
        (**self).send(request).await
    }
}
