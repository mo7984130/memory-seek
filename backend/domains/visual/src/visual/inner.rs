use sea_orm::ConnectionTrait;
use type_core::VisualId;

use crate::{error::VisualResult, visual::db};

pub async fn add_like_count(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<()> {
    db::add_like_count(db, visual_id).await
}

pub async fn sub_like_count(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<()> {
    db::sub_like_count(db, visual_id).await
}

pub async fn exist(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<bool> {
    db::exist(db, visual_id).await
}

pub async fn ensure_exist(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<()> {
    db::ensure_exist(db, visual_id).await
}
