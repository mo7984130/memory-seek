use common_core::contextual::ContextualError;
use type_core::VisualId;

#[derive(Debug, thiserror::Error)]
pub enum VisualError {
    #[error("内部错误")]
    Internal(#[from] ContextualError),

    #[error("影像不存在: {0}")]
    VisualNotExist(VisualId),
}

pub type Result<T> = std::result::Result<T, VisualError>;
