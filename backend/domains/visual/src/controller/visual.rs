use common_core::{contextual::ContextualError, types::R};
use common_web::{
    ext::ToROkExt,
    extractors::{AuthUser, ValidatedPath},
    web_error::Result,
};
use futures_util::StreamExt;
use std::sync::Arc;
use type_core::VisualId;

use axum::{
    body::Body,
    extract::State,
    routing::{get, post},
};
use common_web::controller_router::ControllerRouter;
use type_visual::model::visual::VisualView;

use crate::{
    error::VisualError,
    service::{self},
    state::VisualState,
};

pub struct Controller;

impl ControllerRouter for Controller {
    type State = VisualState;

    fn protected_routes() -> axum::Router<std::sync::Arc<Self::State>> {
        axum::Router::new()
            .route("/", post(upload_visual))
            .route("/{visual_id}", get(get_visual_info))
    }

    fn public_routes() -> axum::Router<std::sync::Arc<Self::State>> {
        axum::Router::new()
    }
}

async fn get_visual_info(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath(visual_id): ValidatedPath<VisualId>,
) -> Result<R<VisualView>> {
    service::visual::get_visual_info(state, user_id, visual_id)
        .await?
        .to_r_ok()
}

async fn upload_visual(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    body: Body,
) -> Result<R<VisualView>> {
    let stream = body
        .into_data_stream()
        .map(|res| res.map_err(|err| VisualError::Internal(ContextualError::from(err))));

    let view = service::visual::upload_visual(&state, user_id, stream).await?;
    Ok(R::ok(view))
}
