use common_core::ext::result::ToOkExt;
use type_auth::{LoginRequest, LoginResponse, RegisterRequest, SendEmailRequest, UserInfo};
use validator::Validate;

use crate::{
    ApiResult, client::ApiClient, error::ApiError, storage::Storage, transport::Transport,
};

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub fn check_login(&self) -> ApiResult<bool> {
        self.inner.storage.check_login()?.to_ok()
    }

    pub async fn register(&self, req: RegisterRequest) -> ApiResult<UserInfo> {
        req.validate()?;
        self.post_no_auth("/auth/register", req).await
    }

    pub async fn send_email_code(&self, req: SendEmailRequest) -> ApiResult<()> {
        req.validate()?;
        self.post_no_auth("/auth/email-code", req).await
    }

    pub async fn login(&self, req: LoginRequest) -> ApiResult<LoginResponse> {
        req.validate()?;
        let resp = self.login_only(req).await?;
        self.inner.storage.login(&resp)?;
        Ok(resp)
    }

    // 仅发送登录请求, 无副作用
    pub async fn login_only(&self, req: LoginRequest) -> ApiResult<LoginResponse> {
        let resp = self.post_no_auth("/auth/login", req).await?;
        Ok(resp)
    }

    // 移除access_token, 后续由client自动刷新, 供测试使用
    pub async fn remove_access_token(&self) -> ApiResult<()> {
        self.inner.storage.remove_access_token()?;
        Ok(())
    }

    pub async fn refresh_access_token(&self) -> ApiResult<String> {
        self.refresh(
            self.inner.storage.user_id()?.ok_or(ApiError::NotLoggedIn)?,
            self.inner.storage.access_token()?.as_deref(),
        )
        .await?
        .ok_or(ApiError::NotLoggedIn)
    }
}
