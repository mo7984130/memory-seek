use common_core::time::DateTime;
use serde::{Deserialize, Serialize};
use type_core::{
    UserId, VisualId,
    cursor::TimeIdCursor,
    visual::{VisualFormat, VisualTokenView},
};
use validator::Validate;

use crate::visual_kind::VisualKind;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct VisualTokens {
    pub thumbnail: VisualTokenView,
    pub preview: VisualTokenView,
    pub original: VisualTokenView,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct VisualView {
    pub id: VisualId,
    pub owner_id: UserId,
    pub width: u32,
    pub height: u32,
    pub size: u64,
    pub created_at: DateTime,
    pub kind: VisualKind,
    pub format: VisualFormat,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub duration_ms: u64,
    pub is_liked: bool,
    pub tokens: VisualTokens,
}
fn is_zero(num: &u64) -> bool {
    *num == 0
}

#[derive(Serialize, Deserialize, Validate)]
pub struct ExistsByHashesParam {
    #[validate(length(min = 1, max = 1024, message = "哈希值数量在 1 - 1024 之间"))]
    pub hashes: Vec<String>,
}

pub type TimeVisualIdCursor = TimeIdCursor<VisualId>;
pub const DEFAULT_VISUAL_LIST_SIZE: u64 = 64;
#[derive(Serialize, Deserialize, Validate)]
#[serde(default)]
pub struct GetVisualListParam {
    pub cursor: Option<TimeVisualIdCursor>,
    #[validate(range(min = 1, max = 1024, message = "分页大小在 1 - 1024 之间"))]
    pub size: u64,
}
impl Default for GetVisualListParam {
    fn default() -> Self {
        Self {
            cursor: None,
            size: DEFAULT_VISUAL_LIST_SIZE,
        }
    }
}
impl GetVisualListParam {
    pub fn is_default(&self) -> bool {
        self.cursor.is_none() && self.size == DEFAULT_VISUAL_LIST_SIZE
    }
}
