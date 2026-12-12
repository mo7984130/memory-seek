use std::{fmt::Display, hash::Hash, ops::Deref, sync::Arc};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualTokenStr {
    payload: Arc<str>,
    ext: Arc<str>,
}

impl VisualTokenStr {
    pub fn new(encrypted: impl Into<Arc<str>>, ext: impl Into<Arc<str>>) -> Self {
        Self {
            payload: encrypted.into(),
            ext: ext.into(),
        }
    }

    /// 取得加密字符串。
    pub fn as_str(&self) -> &str {
        &self.payload
    }

    pub fn ext(&self) -> &str {
        &self.ext
    }
}
impl Deref for VisualTokenStr {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.payload
    }
}
impl Display for VisualTokenStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.payload)
    }
}
impl Hash for VisualTokenStr {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.payload.hash(state);
        self.ext.hash(state);
    }
}
