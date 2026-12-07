use std::time::Duration;

use type_core::VisualId;

#[inline]
pub fn cache_visual_info(id: VisualId) -> String {
    // visual:visual:info
    format!("v:v:i:{}", id)
}
pub const CACHE_VISUAL_INFO_TTL: Duration = Duration::from_hours(1);

pub fn cache_default_visual_list_ids() -> String {
    // visual:visual:cache_default_visual_list_ids
    "v:v:c_d_v_l_i".to_string()
}
pub const CACHE_DEFAULT_VISUAL_LIST_IDS_TTL: Duration = Duration::from_hours(24);
