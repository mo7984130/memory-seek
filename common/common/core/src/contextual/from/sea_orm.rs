use std::{borrow::Cow, error::Error};

use crate::contextual::{ContextualError, Reason};

impl From<sea_orm::error::DbErr> for ContextualError {
    #[track_caller]
    fn from(value: sea_orm::error::DbErr) -> Self {
        ContextualError::error(Reason::DbError, "数据库错误", value)
    }
}

pub trait ContextualDbErrExt<T> {
    #[track_caller]
    fn db_err(self, context: impl Into<Cow<'static, str>>) -> Result<T, ContextualError>;
}
impl<T, E: Error + Send + Sync + 'static> ContextualDbErrExt<T> for Result<T, E> {
    #[track_caller]
    fn db_err(self, context: impl Into<Cow<'static, str>>) -> Result<T, ContextualError> {
        match self {
            Ok(v) => Ok(v),
            Err(e) => Err(ContextualError::error(Reason::DbError, context.into(), e)),
        }
    }
}
