use common_core::time::DateTime;
use serde::{Deserialize, Serialize};
use type_core::{UserId, VisualId, viusal::VisualTokenStr};

use crate::visual_kind::VisualKind;

#[derive(Debug, Serialize, Deserialize)]
pub struct VisualTokens {
    pub thumbnail: VisualTokenStr,
    pub preview: VisualTokenStr,
    pub original: VisualTokenStr,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VisualView {
    pub id: VisualId,
    pub owner_id: UserId,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub size: u64,
    pub created_at: DateTime,
    pub kind: VisualKind,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub duration_ms: u64,
    pub is_liked: bool,
    pub tokens: VisualTokens,
}
fn is_zero(num: &u64) -> bool {
    *num == 0
}
