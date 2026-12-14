use std::{fmt::Display, hash::Hash, ops::Deref, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::visual::VisualFormat;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualTokenView {
    payload: Arc<str>,
    format: VisualFormat,
}

impl VisualTokenView {
    pub fn new(encrypted: impl Into<Arc<str>>, format: VisualFormat) -> Self {
        Self {
            payload: encrypted.into(),
            format,
        }
    }

    /// 取得加密字符串。
    pub fn as_str(&self) -> &str {
        &self.payload
    }

    pub fn format(&self) -> VisualFormat {
        self.format
    }
}
impl Deref for VisualTokenView {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.payload
    }
}
impl Display for VisualTokenView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.payload)
    }
}
impl Hash for VisualTokenView {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.payload.hash(state);
        self.format.hash(state);
    }
}
