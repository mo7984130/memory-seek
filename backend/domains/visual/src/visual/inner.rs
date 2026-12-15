use common_core::contextual::ContextualError;
use sea_orm::ConnectionTrait;
use type_core::{UserId, VisualId};
use type_visual::{entity::viusal::VisualRecord, model::visual::VisualView};

use crate::{error::VisualResult, state::VisualState, visual::mapper};

pub async fn add_like_count(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<()> {
    mapper::add_like_count(db, visual_id).await
}

pub async fn sub_like_count(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<()> {
    mapper::sub_like_count(db, visual_id).await
}

pub async fn exist(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<bool> {
    mapper::exist(db, visual_id).await
}

pub async fn ensure_exist(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<()> {
    mapper::ensure_exist(db, visual_id).await
}

pub async fn load_visuals_records(
    state: &VisualState,
    db: &impl ConnectionTrait,
    user_id: UserId,
    visual_ids: &[VisualId],
) -> VisualResult<Vec<VisualRecord>> {
    let records = state
        .visual_repo
        .load_visual_records(db, user_id, visual_ids)
        .await?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();

    Ok(records)
}

pub async fn load_visuals_views(
    state: &VisualState,
    db: &impl ConnectionTrait,
    user_id: UserId,
    visual_ids: &[VisualId],
) -> VisualResult<Vec<VisualView>> {
    let visuals = state
        .visual_repo
        .load_visual_records(db, user_id, visual_ids)
        .await?;
    let is_liked = crate::like::is_liked(db, user_id, visual_ids).await?;
    let views = visuals
        .into_iter()
        .flatten()
        .map(|record| {
            let id = record.id;
            VisualView::from_record(record, user_id, is_liked.contains(&id), &state.token_cipher)
        })
        .collect::<std::result::Result<Vec<_>, ContextualError>>()?;

    Ok(views)
}
