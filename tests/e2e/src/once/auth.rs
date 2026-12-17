use api::error::ApiError;
use common_core::{contextual::ext::ContextualOptionExt, ext::redis::RedisExt};
use server::state::AppState;
use tracing::info;
use type_auth::{LoginRequest, RegisterRequest, SendEmailRequest};

use crate::{ApiClient, error::E2eError, new_client};

pub async fn run(state: &AppState, client: &ApiClient) -> Result<(), E2eError> {
    register_new_user(state, client).await?;

    info!("测试刷新access_token");
    info!("UserInfo: {:?}", client.get_self_info().await?);
    info!("移除AccessToken");
    client.remove_access_token().await?;
    info!("UserInfo: {:?}", client.get_self_info().await?);

    Ok(())
}

const E2E_PASSWORD: &str = "test1234";
/// 确保返回一个已登录 `username` 对应账号的客户端：
/// 1. 本地已有有效凭据 -> 直接复用
/// 2. 服务端已有该用户 -> 用固定密码重新登录
/// 3. 服务端不存在 -> 注册该用户名并登录
pub async fn login_user(state: &AppState, username: &str) -> Result<ApiClient, E2eError> {
    let client = new_client()?;

    // 先切换到该用户名对应的本地凭据文件
    client.switch_user(username)?;

    // 1. 本地凭据可用则直接复用
    if client.check_login()? {
        match client.get_self_info().await {
            Ok(info) => {
                assert_eq!(info.username, username);
                return Ok(client);
            }
            // token 已失效，ApiClient 内部已经清理当前用户凭据，继续下面的登录/注册
            Err(ApiError::NotLoggedIn) => {}
            Err(err) => return Err(err.into()),
        }
    }

    // 2. 尝试用固定密码登录已有用户
    match client
        .login(LoginRequest {
            account: username.to_owned(),
            password: E2E_PASSWORD.to_owned(),
        })
        .await
    {
        Ok(_) => return Ok(client),
        // 账号不存在（或密码不匹配），继续尝试注册
        Err(ApiError::HttpStatus { status, .. })
            if status == api::http::StatusCode::BAD_REQUEST => {}
        Err(err) => return Err(err.into()),
    }

    // 3. 注册指定用户名并登录
    register_user(state, &client, username).await?;

    Ok(client)
}
pub async fn register_user(
    state: &AppState,
    client: &ApiClient,
    username: &str,
) -> Result<(), E2eError> {
    let email = format!("e2e_{username}@example.com");
    register_and_login(state, client, username, &email).await
}

/// 注册一个随机用户名的测试账号并登录
pub async fn register_new_user(state: &AppState, client: &ApiClient) -> Result<(), E2eError> {
    let username = format!("{}", uuid::Uuid::new_v4().simple());
    let email = format!("e2e_{}@example.com", uuid::Uuid::new_v4().simple());

    register_and_login(state, client, &username, &email).await
}

async fn register_and_login(
    state: &AppState,
    client: &ApiClient,
    username: &str,
    email: &str,
) -> Result<(), E2eError> {
    let password = E2E_PASSWORD.to_owned();

    client
        .send_email_code(SendEmailRequest {
            email: email.to_owned(),
        })
        .await?;

    let email_code: Option<String> = state
        .redis
        .get_as(constant::RedisKeys::auth::email_verify_code(email))
        .await?;
    let email_code = email_code.ok_or_error(
        common_core::contextual::Reason::RedisError,
        "获取邮箱验证码错误",
    )?;

    let info = client
        .register(RegisterRequest {
            username: username.to_owned(),
            email: email.to_owned(),
            password: password.clone(),
            confirm_password: password.clone(),
            nickname: "register_test".to_owned(),
            inviter_code: "DRIFTC".to_owned(),
            email_verify_code: email_code,
        })
        .await?;
    assert_eq!(info.email, email);
    info!("注册成功: {:?}", info);

    client
        .login(LoginRequest {
            account: username.to_owned(),
            password,
        })
        .await?;

    Ok(())
}
