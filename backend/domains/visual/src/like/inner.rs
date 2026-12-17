use std::collections::HashSet;

use sea_orm::ConnectionTrait;
use type_core::UserId;

use crate::{
    error::VisualResult,
    ids::{ExistingVisualId, OwnedVisualId},
    like::db,
};

pub async fn is_liked(
    db: &impl ConnectionTrait,
    user_id: UserId,
    visual_ids: &[ExistingVisualId],
) -> VisualResult<HashSet<ExistingVisualId>> {
    db::is_liked(db, user_id, visual_ids).await
}

pub async fn delete(db: &impl ConnectionTrait, visual_id: OwnedVisualId) -> VisualResult<u64> {
    db::delete(db, visual_id).await
}
