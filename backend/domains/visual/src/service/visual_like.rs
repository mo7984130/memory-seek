use std::collections::HashSet;

use common_db::db_transaction;
use type_core::{UserId, VisualId};

use crate::{
    error::{VisualError, VisualResult},
    mapper,
    state::VisualState,
};

#[tracing::instrument(
    skip_all,
    fields(
        user_id = %user_id
    )
)]
pub async fn like(state: &VisualState, user_id: UserId, visual_id: VisualId) -> VisualResult<()> {
    db_transaction!(&state.db, |txn| {
        mapper::visual::ensure_exist(txn, visual_id).await?;
        if !mapper::visual_like::like(txn, user_id, visual_id).await? {
            return Err(VisualError::AlreadyLike(visual_id));
        }
        mapper::visual::add_like_count(txn, visual_id).await?;
        Ok::<_, VisualError>(())
    })
    .await?;

    Ok(())
}

#[tracing::instrument(
    skip_all,
    fields(
        user_id = %user_id
    )
)]
pub async fn unlike(state: &VisualState, user_id: UserId, visual_id: VisualId) -> VisualResult<()> {
    db_transaction!(&state.db, |txn| {
        if !mapper::visual_like::unlike(txn, user_id, visual_id).await? {
            return Err(VisualError::NotReadyLike(visual_id));
        }
        mapper::visual::sub_like_count(txn, visual_id).await?;
        Ok::<_, VisualError>(())
    })
    .await?;

    Ok(())
}

/// 内部使用, 暂不暴露到外部
pub async fn is_liked(
    state: &VisualState,
    user_id: UserId,
    visual_ids: &[VisualId],
) -> VisualResult<HashSet<VisualId>> {
    mapper::visual_like::is_liked(&state.db, user_id, visual_ids).await
}
