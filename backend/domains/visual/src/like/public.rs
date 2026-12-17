use common_db::db_transaction;
use type_core::{UserId, VisualId};

use crate::{
    error::{VisualError, VisualResult},
    like::db,
    state::VisualState,
    visual,
};

#[tracing::instrument(
    skip_all,
    fields(
        user_id = %user_id
    )
)]
pub async fn like(state: &VisualState, user_id: UserId, visual_id: VisualId) -> VisualResult<()> {
    db_transaction!(&state.db, |txn| {
        let visual_id = visual::ensure_exist(txn, visual_id).await?;
        if !db::like(txn, user_id, visual_id).await? {
            return Err(VisualError::AlreadyLike(visual_id.raw()));
        }
        visual::add_like_count(txn, visual_id).await?;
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
        let visual_id = visual::ensure_exist(txn, visual_id).await?;
        if !db::unlike(txn, user_id, visual_id).await? {
            return Err(VisualError::NotReadyLike(visual_id.raw()));
        }
        visual::sub_like_count(txn, visual_id).await?;
        Ok::<_, VisualError>(())
    })
    .await?;

    Ok(())
}
