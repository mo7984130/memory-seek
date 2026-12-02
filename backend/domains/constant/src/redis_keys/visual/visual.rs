use std::time::Duration;

use type_core::VisualId;

#[inline]
pub fn cache_visual_info(id: VisualId) -> String {
    // visual:visual:info
    format!("v:v:i:{}", id)
}
pub const CACHE_VISUAL_INFO_TTL: Duration = Duration::from_hours(1);
