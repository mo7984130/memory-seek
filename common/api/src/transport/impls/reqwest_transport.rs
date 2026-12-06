use http::Response;
use http_body_util::BodyExt;
use std::time::Duration;

use crate::transport::{Body, ReqBody, Transport, TransportError};

/// 基于 [`reqwest`] 的传输实现。
pub struct ReqwestTransport {
    client: reqwest::Client,
}

impl ReqwestTransport {
    /// 使用外部提供的 [`reqwest::Client`],由调用方决定超时、代理等配置。
    pub fn new(client: reqwest::Client) -> Self {
        Self { client }
    }

    /// 返回内部的 [`reqwest::Client`]。
    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }
}

impl Default for ReqwestTransport {
    fn default() -> Self {
        Self {
            client: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(10))
                .read_timeout(Duration::from_secs(60))
                .build()
                .expect("构建 reqwest Client 失败"),
        }
    }
}

impl Transport for ReqwestTransport {
    async fn send(
        &self,
        request: http::Request<ReqBody>,
    ) -> Result<http::Response<Body>, TransportError> {
        let (parts, body) = request.into_parts();
        let body: Body = body.into_body().await?;
        let body = reqwest::Body::from(body);
        let request = http::Request::from_parts(parts, body);

        let request = reqwest::Request::try_from(request)?;
        let response = self.client.execute(request).await?;

        let response: http::Response<reqwest::Body> = response.into();
        let (parts, body) = response.into_parts();

        Ok(Response::from_parts(
            parts,
            Body::stream(body.map_err(TransportError::Reqwest)),
        ))
    }
}
