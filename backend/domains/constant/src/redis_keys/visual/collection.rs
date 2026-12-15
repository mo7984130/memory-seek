use std::time::Duration;

use type_core::UserId;

#[inline(always)]
pub fn cache_collection_list(user_id: UserId) -> String {
    // visual:collection:list
    format!("v:c:l:{user_id}")
}
pub const CACHE_COLLECTION_LIST_TTL: Duration = Duration::from_hours(1);
