use std::collections::HashSet;

use type_core::{UserId, VisualId};

use crate::{error::VisualResult, like::mapper, state::VisualState};

pub async fn is_liked(
    state: &VisualState,
    user_id: UserId,
    visual_ids: &[VisualId],
) -> VisualResult<HashSet<VisualId>> {
    mapper::is_liked(&state.db, user_id, visual_ids).await
}
