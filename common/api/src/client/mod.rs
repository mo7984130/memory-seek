use std::sync::Arc;

use crate::{
    ApiResult,
    error::ApiError,
    transport::{Body, ReqBody},
};
use bytes::Bytes;
use common_core::{
    ext::result::ToOkExt,
    time::DateTime,
    types::{ErrR, SucR},
};
use http::{
    HeaderValue, Method, Request, Response, StatusCode,
    header::{self},
    request::Builder,
};
use serde::{Serialize, de::DeserializeOwned};
use type_auth::RefreshAccessTokenResponse;
use type_core::UserId;

use crate::{
    config::ApiConfig,
    storage::{AuthStorage, Storage},
    transport::Transport,
};

use tracing::error;

pub mod delete;
pub mod get;
pub mod patch;
pub mod post;

type OnUnauthCallback = Arc<dyn Fn() + Send + Sync + 'static>;

pub struct ApiClient<T: Transport, S: Storage> {
    pub inner: Arc<Inner<T, S>>,
}
impl<T: Transport, S: Storage> Clone for ApiClient<T, S> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

pub struct Inner<T: Transport, S: Storage> {
    config: ApiConfig,
    pub transport: T,
    pub storage: AuthStorage<S>,
    on_unauth: std::sync::Mutex<Option<OnUnauthCallback>>,
    refresh_lock: tokio::sync::Mutex<()>,
}

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub fn new(config: ApiConfig, transport: T, storage: S) -> Self {
        Self {
            inner: Arc::new(Inner {
                config,
                transport,
                storage: AuthStorage::new(storage),
                on_unauth: std::sync::Mutex::new(None),
                refresh_lock: tokio::sync::Mutex::new(()),
            }),
        }
    }

    /// 切换到指定用户名的本地凭据，不发起网络请求，也不校验密码。
    /// 用于启动恢复、测试复用已有账号凭据等场景。
    pub fn switch_user(&self, username: &str) -> ApiResult<()> {
        self.inner.storage.bind_user(username)?;
        Ok(())
    }

    pub fn register_unauth_callback<F>(&self, callback: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        *self.inner.on_unauth.lock().unwrap() = Some(Arc::new(callback));
    }

    fn notify_unauth(&self) -> ApiError {
        let callback = self.inner.on_unauth.lock().unwrap().clone();
        if let Some(callback) = callback {
            callback();
        };
        ApiError::NotLoggedIn
    }

    async fn exec(
        &self,
        mut req_builder: impl FnMut() -> ApiResult<Request<ReqBody>>,
    ) -> ApiResult<Response<Body>> {
        let user_id = self
            .inner
            .storage
            .user_id()?
            .ok_or_else(|| self.notify_unauth())?;
        let access_token = self.inner.storage.access_token()?;
        let access_token = match access_token {
            None => self.refresh(user_id, None).await?,
            Some(v) => Some(v),
        }
        .ok_or_else(|| self.unauth())?;

        let mut req = req_builder()?;
        req.headers_mut().insert(
            header::AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {user_id} {access_token}"))?,
        );

        let resp = self.inner.transport.send(req).await?;

        let resp = if resp.status() == StatusCode::UNAUTHORIZED {
            let access_token = self
                .refresh(user_id, Some(access_token.as_str()))
                .await?
                .ok_or_else(|| self.unauth())?;
            let mut req = req_builder()?;
            req.headers_mut().insert(
                header::AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {user_id} {access_token}"))?,
            );
            let resp = self.inner.transport.send(req).await?;
            if resp.status() == StatusCode::UNAUTHORIZED {
                Err(self.notify_unauth())
            } else {
                Ok(resp)
            }
        } else {
            Ok(resp)
        }?;

        Self::ensure_success(resp).await
    }

    async fn exec_no_auth(&self, req: Request<ReqBody>) -> ApiResult<Response<Body>> {
        let resp = self.inner.transport.send(req).await?;
        Self::ensure_success(resp).await
    }

    async fn ensure_success(resp: Response<Body>) -> ApiResult<Response<Body>> {
        let status = resp.status();
        if status.is_success() {
            Ok(resp)
        } else {
            let body = resp.into_body().collect().await?;
            Err(ApiError::HttpStatus {
                status,
                msg: Self::error_message(&body),
            })
        }
    }

    fn error_message(body: &[u8]) -> String {
        match serde_json::from_slice::<ErrR>(body) {
            Ok(r) => r.msg,
            Err(e) => {
                error!("解析错误响应失败, 降级: {:?}", e);
                String::from_utf8_lossy(body).into_owned()
            }
        }
    }

    pub async fn refresh(
        &self,
        user_id: UserId,
        old_access_token: Option<&str>,
    ) -> ApiResult<Option<String>> {
        let _guard = self.inner.refresh_lock.lock().await;

        // 再次检查 Token 是否已经被其他请求刷新
        let current_token = self.inner.storage.access_token()?;

        if current_token.as_deref() != old_access_token {
            return Ok(current_token);
        }

        let refresh_token = self
            .inner
            .storage
            .refresh_token()?
            .ok_or_else(|| self.unauth())?;

        let (access_token, access_token_expire_at) =
            self.fetch_new_access_token(user_id, refresh_token).await?;
        self.inner
            .storage
            .set_access_token(access_token.clone(), access_token_expire_at)?;

        Ok(Some(access_token))
    }

    async fn fetch_new_access_token(
        &self,
        user_id: UserId,
        refresh_token: String,
    ) -> ApiResult<(String, DateTime)> {
        let req = self
            .request_builder("/auth/token")
            .method(Method::POST)
            .header("X-User-Id", user_id.to_string())
            .header("X-Refresh-Token", refresh_token)
            .body(ReqBody::Empty)?;
        let resp = self.inner.transport.send(req).await?;
        if resp.status() == StatusCode::UNAUTHORIZED {
            return Err(self.unauth());
        }
        let body = resp.into_body().collect().await?;
        Self::deserialize::<SucR<RefreshAccessTokenResponse>>(&body)?
            .data
            .into_pair()
            .to_ok()
    }

    fn request_builder(&self, uri: &str) -> Builder {
        Builder::new().uri(format!("{}{}", self.inner.config.base_url(), uri))
    }

    #[inline]
    pub(crate) fn deserialize<V: DeserializeOwned>(bytes: impl AsRef<[u8]>) -> ApiResult<V> {
        serde_json::from_slice::<V>(bytes.as_ref())?.to_ok()
    }

    #[inline]
    pub(crate) fn serialize<V: Serialize + ?Sized>(value: &V) -> ApiResult<Bytes> {
        Ok(Bytes::from(serde_json::to_vec(value)?))
    }

    async fn decode_json<V: DeserializeOwned>(resp: Response<Body>) -> ApiResult<V> {
        let body = resp.into_body().collect().await?;
        Ok(Self::deserialize::<SucR<V>>(&body)?.data)
    }

    fn unauth(&self) -> ApiError {
        if let Err(e) = self.inner.storage.clear() {
            error!("清理登录状态失败: {:?}", e);
        }
        self.notify_unauth();
        ApiError::NotLoggedIn
    }
}
