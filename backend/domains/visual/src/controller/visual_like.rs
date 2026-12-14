use std::sync::Arc;

use axum::{extract::State, routing::post};
use common_core::types::R;
use common_web::{
    controller_router::ControllerRouter,
    ext::ToROkExt,
    extractors::{AuthUser, ValidatedPath},
    web_error::WebResult,
};
use type_core::VisualId;

use crate::{service, state::VisualState};

pub struct Controller;

impl ControllerRouter for Controller {
    type State = VisualState;

    fn protected_routes() -> axum::Router<std::sync::Arc<Self::State>> {
        axum::Router::new().route("/{visual_id}", post(like).delete(unlike))
    }
}

async fn like(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath(visual_id): ValidatedPath<VisualId>,
) -> WebResult<R<()>> {
    service::visual_like::like(&state, user_id, visual_id)
        .await?
        .to_r_ok()
}

async fn unlike(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath(visual_id): ValidatedPath<VisualId>,
) -> WebResult<R<()>> {
    service::visual_like::unlike(&state, user_id, visual_id)
        .await?
        .to_r_ok()
}
