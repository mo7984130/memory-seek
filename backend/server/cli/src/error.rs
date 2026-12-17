#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error("Auth错误: {0}")]
    Auth(#[from] auth::error::AuthError),

    #[error("Visual错误: {0}")]
    Visual(#[from] visual::error::VisualError),

    #[error("内部错误")]
    Internal(#[from] common_core::contextual::ContextualError),
}
