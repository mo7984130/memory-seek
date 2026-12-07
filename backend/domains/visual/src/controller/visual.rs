use common_core::{
    contextual::ContextualError,
    types::{CursorPage, R},
};
use common_web::{
    ext::ToROkExt,
    extractors::{AuthUser, ValidatedJson, ValidatedPath},
    web_error::Result,
};
use futures_util::StreamExt;
use std::sync::Arc;
use type_core::{VisualId, viusal::VisualTokenStr};

use axum::{
    body::Body,
    extract::{Path, State},
    http::{StatusCode, header},
    response::Response,
    routing::{get, post},
};
use common_web::controller_router::ControllerRouter;
use type_visual::model::visual::{
    ExistsByHashesParam, GetVisualListParam, TimeVisualIdCursor, VisualView,
};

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
            .route("/", get(get_visual_list))
            .route("/{visual_id}", get(get_visual_info))
            .route("/exists-by-hashes", post(exists_by_hashes))
    }

    fn public_routes() -> axum::Router<std::sync::Arc<Self::State>> {
        axum::Router::new().route("/token/{token}", get(download))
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

async fn exists_by_hashes(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedJson(req): ValidatedJson<ExistsByHashesParam>,
) -> Result<R<Vec<bool>>> {
    service::visual::exists_by_hashes(&state, user_id, req)
        .await?
        .to_r_ok()
}

async fn get_visual_list(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedJson(req): ValidatedJson<GetVisualListParam>,
) -> Result<R<CursorPage<VisualView, TimeVisualIdCursor>>> {
    service::visual::get_visual_list(&state, user_id, req)
        .await?
        .to_r_ok()
}

async fn download(
    State(state): State<Arc<VisualState>>,
    Path(token_str): Path<VisualTokenStr>,
) -> Result<Response> {
    let data = service::visual::download_visual(&state, token_str).await?;

    let resp = match data {
        crate::process::VisualDownloadData::Buffer { bytes } => Response::builder()
            .status(StatusCode::OK)
            .header(header::CACHE_CONTROL, "public, max-age=604800")
            .body(Body::from(bytes))
            .unwrap(),
        crate::process::VisualDownloadData::Stream { stream } => Response::builder()
            .status(StatusCode::OK)
            .header(header::CACHE_CONTROL, "public, max-age=604800")
            .body(Body::from_stream(stream))
            .unwrap(),
    };

    Ok(resp)
}
