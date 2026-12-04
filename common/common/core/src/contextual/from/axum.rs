use crate::contextual::ContextualError;

impl From<axum::Error> for ContextualError {
    fn from(value: axum::Error) -> Self {
        Self::error(crate::contextual::Reason::AxumError, "Axum错误", value)
    }
}
