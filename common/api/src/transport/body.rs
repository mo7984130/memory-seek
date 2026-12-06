use std::{
    sync::Arc,
    task::{Context, Poll},
};

use bytes::Bytes;
use common_core::ext::result::ToOkExt;
use http_body::{Frame, SizeHint};

use crate::transport::TransportError;
use http_body_util::BodyExt;
use std::pin::Pin;

pub enum Body {
    Empty,
    Bytes(Option<bytes::Bytes>),
    Stream(
        Pin<Box<dyn http_body::Body<Data = bytes::Bytes, Error = TransportError> + Send + 'static>>,
    ),
}
impl From<Body> for reqwest::Body {
    fn from(body: Body) -> Self {
        match body {
            Body::Empty => reqwest::Body::from(""),
            Body::Bytes(None) => reqwest::Body::from(""),
            Body::Bytes(Some(b)) => reqwest::Body::from(b),
            Body::Stream(stream_body) => {
                let data_stream = stream_body.into_data_stream();
                reqwest::Body::wrap_stream(data_stream)
            }
        }
    }
}

impl Body {
    #[inline]
    pub fn empty() -> Self {
        Self::Empty
    }

    #[inline]
    pub fn bytes(bytes: impl Into<bytes::Bytes>) -> Self {
        Self::Bytes(Some(bytes.into()))
    }

    #[inline]
    pub fn stream<B>(body: B) -> Self
    where
        B: http_body::Body<Data = bytes::Bytes, Error = TransportError> + Send + 'static,
    {
        Self::Stream(Box::pin(body))
    }

    /// 将响应体完整读取为字节。
    ///
    /// 流式响应体会被全量缓冲,大响应或事件流请改用逐帧读取。
    pub async fn collect(self) -> Result<bytes::Bytes, TransportError> {
        Ok(BodyExt::collect(self).await?.to_bytes())
    }
}

impl http_body::Body for Body {
    type Data = bytes::Bytes;
    type Error = TransportError;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        match self.get_mut() {
            Body::Empty => Poll::Ready(None),
            Body::Bytes(bytes) => Poll::Ready(bytes.take().map(|bytes| Ok(Frame::data(bytes)))),
            Body::Stream(body) => body.as_mut().poll_frame(cx),
        }
    }

    fn is_end_stream(&self) -> bool {
        match self {
            Body::Empty => true,
            Body::Bytes(bytes) => bytes.is_none(),
            Body::Stream(body) => body.is_end_stream(),
        }
    }

    fn size_hint(&self) -> SizeHint {
        match self {
            Body::Empty => SizeHint::with_exact(0),
            Body::Bytes(bytes) => {
                SizeHint::with_exact(bytes.as_ref().map_or(0, |bytes| bytes.len() as u64))
            }
            Body::Stream(body) => body.size_hint(),
        }
    }
}

pub type StreamFactory = Arc<
    dyn Fn() -> Pin<
            Box<
                dyn Future<
                        Output = Result<
                            Pin<
                                Box<
                                    dyn http_body::Body<Data = Bytes, Error = TransportError>
                                        + Send,
                                >,
                            >,
                            TransportError,
                        >,
                    > + Send,
            >,
        > + Send
        + Sync,
>;

#[derive(Clone)]
pub enum ReqBody {
    Empty,
    Bytes(bytes::Bytes),
    Stream(StreamFactory),
}
impl ReqBody {
    pub async fn into_body(self) -> Result<Body, TransportError> {
        match self {
            ReqBody::Empty => Body::Empty,
            ReqBody::Bytes(b) => Body::Bytes(Some(b)),
            ReqBody::Stream(fac) => Body::Stream((fac)().await?),
        }
        .to_ok()
    }
}
