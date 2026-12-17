use std::error::Error;

use api::error::ApiError;
use common_core::contextual::ContextualError;

#[derive(Debug, thiserror::Error)]
pub enum E2eError {
    #[error("Api错误: {0}")]
    Api(#[from] ApiError),

    #[error("序列化错误: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Io错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("构建错误")]
    Build(#[from] Box<dyn Error>),

    #[error("内部错误: {0}")]
    Internal(#[from] ContextualError),
}
