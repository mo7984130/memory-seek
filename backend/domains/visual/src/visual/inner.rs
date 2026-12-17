use common_core::{contextual::ContextualError, ext::result::ToOkExt};
use sea_orm::ConnectionTrait;
use type_core::{UserId, VisualId};
use type_visual::{entity::viusal::VisualRecord, model::visual::VisualView};

use crate::{error::VisualResult, ids::ExistingVisualId, state::VisualState, visual::mapper};

pub async fn add_like_count(
    db: &impl ConnectionTrait,
    visual_id: ExistingVisualId,
) -> VisualResult<()> {
    mapper::add_like_count(db, visual_id).await
}

pub async fn sub_like_count(
    db: &impl ConnectionTrait,
    visual_id: ExistingVisualId,
) -> VisualResult<()> {
    mapper::sub_like_count(db, visual_id).await
}

pub async fn exist(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<bool> {
    mapper::exist(db, visual_id).await
}

pub async fn ensure_exist(
    db: &impl ConnectionTrait,
    visual_id: VisualId,
) -> VisualResult<ExistingVisualId> {
    mapper::ensure_exist(db, visual_id).await
}

/// 消费传入的id, 要以返回的id为真相源
pub async fn ensure_exists(
    db: &impl ConnectionTrait,
    visual_ids: Vec<VisualId>,
) -> VisualResult<Vec<ExistingVisualId>> {
    mapper::ensure_exists(db, visual_ids).await
}

/// 消费传入的visual_ids, 应该使用返回的record的id作为真相源
pub async fn load_visuals_records(
    state: &VisualState,
    db: &impl ConnectionTrait,
    visual_ids: Vec<VisualId>,
) -> VisualResult<Vec<VisualRecord>> {
    state
        .visual_repo
        .load_visual_records(db, visual_ids)
        .await?
        .to_ok()
}

/// 消费传入的visual_ids, 应该使用返回的record的id作为真相源
pub async fn load_visuals_views(
    state: &VisualState,
    db: &impl ConnectionTrait,
    user_id: UserId,
    visual_ids: Vec<VisualId>,
) -> VisualResult<Vec<VisualView>> {
    let visuals = state
        .visual_repo
        .load_visual_records(db, visual_ids)
        .await?;
    let visual_ids = visuals
        .iter()
        .map(|visual| ExistingVisualId::new(visual.id))
        .collect::<Vec<_>>();
    let is_liked = crate::like::is_liked(db, user_id, &visual_ids).await?;
    let views = visuals
        .into_iter()
        .map(|record| {
            let id = ExistingVisualId::new(record.id);
            VisualView::from_record(record, user_id, is_liked.contains(&id), &state.token_cipher)
        })
        .collect::<std::result::Result<Vec<_>, ContextualError>>()?;

    Ok(views)
}
