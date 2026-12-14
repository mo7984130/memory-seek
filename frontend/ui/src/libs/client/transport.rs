use std::{
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};

use api::{
    error::ApiError,
    transport::{ReqBody, Transport, impls::ReqwestTransport},
};
use bytes::Bytes;
use http_body::{Frame, SizeHint};
use tokio::runtime::Handle;

use crate::libs::tokio::tokio_runtime;

struct RuntimeBody {
    inner: api::transport::Body,
    handle: Handle,
}

impl http_body::Body for RuntimeBody {
    type Data = Bytes;
    type Error = ApiError;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Self::Error>>> {
        let this = self.get_mut();
        let _guard = this.handle.enter();
        Pin::new(&mut this.inner).poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }
    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}

pub struct TokioRuntimeTransport {
    inner: Arc<ReqwestTransport>,
    handle: Handle,
}

impl Default for TokioRuntimeTransport {
    fn default() -> Self {
        let handle = tokio_runtime().handle().clone();

        let inner = {
            let _guard = handle.enter();
            Arc::new(ReqwestTransport::default())
        };

        Self { inner, handle }
    }
}

impl Transport for TokioRuntimeTransport {
    async fn send(
        &self,
        request: api::http::Request<ReqBody>,
    ) -> Result<api::http::Response<api::transport::Body>, ApiError> {
        let inner = self.inner.clone();

        let resp = self
            .handle
            .spawn(async move { inner.send(request).await })
            .await
            .map_err(|e| ApiError::Other(Box::new(e)))??;

        Ok(resp.map(|body| {
            api::transport::Body::stream(RuntimeBody {
                inner: body,
                handle: self.handle.clone(),
            })
        }))
    }
}
