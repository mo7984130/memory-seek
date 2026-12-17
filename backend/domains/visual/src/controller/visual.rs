use common_core::{
    contextual::ContextualError,
    types::{CursorPage, R},
};
use common_web::{
    ext::ToROkExt,
    extractors::{AuthUser, ValidatedJson, ValidatedPath},
    web_error::WebResult,
};
use futures_util::StreamExt;
use std::sync::Arc;
use type_core::VisualId;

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

use crate::{error::VisualError, process::VisualDownloadData, state::VisualState, visual};

pub struct Controller;

impl ControllerRouter for Controller {
    type State = VisualState;

    fn protected_routes() -> axum::Router<std::sync::Arc<Self::State>> {
        axum::Router::new()
            .route("/", post(upload_visual))
            .route("/", get(get_visual_list))
            .route("/{visual_id}", get(get_visual_info))
            .route("/{visual_id}", axum::routing::delete(delete))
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
) -> WebResult<R<VisualView>> {
    visual::get_visual_info(state, user_id, visual_id)
        .await?
        .to_r_ok()
}

async fn upload_visual(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    body: Body,
) -> WebResult<R<VisualView>> {
    let stream = body
        .into_data_stream()
        .map(|res| res.map_err(|err| VisualError::Internal(ContextualError::from(err))));

    let view = visual::upload_visual(&state, user_id, stream).await?;
    Ok(R::ok(view))
}

async fn exists_by_hashes(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedJson(req): ValidatedJson<ExistsByHashesParam>,
) -> WebResult<R<Vec<bool>>> {
    visual::exists_by_hashes(&state, user_id, req)
        .await?
        .to_r_ok()
}

async fn get_visual_list(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedJson(req): ValidatedJson<GetVisualListParam>,
) -> WebResult<R<CursorPage<VisualView, TimeVisualIdCursor>>> {
    visual::get_visual_list(&state, user_id, req)
        .await?
        .to_r_ok()
}

async fn download(
    State(state): State<Arc<VisualState>>,
    Path(token_str): Path<String>,
) -> WebResult<Response> {
    let data = visual::download_visual(&state, &token_str).await?;

    let (body, format) = match data {
        VisualDownloadData::Buffer { bytes, format } => (Body::from(bytes), format),
        VisualDownloadData::Stream { stream, format } => (Body::from_stream(stream), format),
    };

    let resp = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, format.mime_type())
        .header(header::CACHE_CONTROL, "public, max-age=604800")
        .body(body)
        .expect("构建下载响应失败");

    Ok(resp)
}

async fn delete(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath(visual_id): ValidatedPath<VisualId>,
) -> WebResult<R<()>> {
    visual::delete(&state, user_id, visual_id).await?.to_r_ok()
}
