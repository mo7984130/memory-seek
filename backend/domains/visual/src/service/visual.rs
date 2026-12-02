use std::sync::Arc;

use crate::error::{Result, VisualError};
use common_core::contextual::ContextualError;
use type_core::{UserId, VisualId};
use type_visual::model::visual::VisualView;

use crate::state::VisualState;

#[tracing::instrument(
    skip_all,
    fields(user_id = %user_id, visual_id = %visual_id)
)]
pub async fn get_visual_info(
    state: Arc<VisualState>,
    user_id: UserId,
    visual_id: VisualId,
) -> Result<VisualView> {
    load_visuals_info(state, user_id, &[visual_id])
        .await?
        .pop()
        .ok_or(VisualError::VisualNotExist(visual_id))
}

#[tracing::instrument(
    skip_all,
    fields(user_id = %user_id, count = %visual_ids.len())
)]
async fn load_visuals_info(
    state: Arc<VisualState>,
    user_id: UserId,
    visual_ids: &[VisualId],
) -> Result<Vec<VisualView>> {
    let visuals = state
        .visual_repo
        .load_visual_records(&state, user_id, visual_ids)
        .await?;
    let views = visuals
        .into_iter()
        .flatten()
        .map(|record| {
            // todo like
            VisualView::from_record(record, user_id, false, &state.token_cipher)
        })
        .collect::<std::result::Result<Vec<_>, ContextualError>>()?;

    Ok(views)
}
