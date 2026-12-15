use std::collections::HashSet;

use sea_orm::ConnectionTrait;
use type_core::{UserId, VisualId};

use crate::{error::VisualResult, like::db};

pub async fn is_liked(
    db: &impl ConnectionTrait,
    user_id: UserId,
    visual_ids: &[VisualId],
) -> VisualResult<HashSet<VisualId>> {
    db::is_liked(db, user_id, visual_ids).await
}

pub async fn delete(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<u64> {
    db::delete(db, visual_id).await
}
