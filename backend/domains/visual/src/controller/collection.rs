use std::sync::Arc;

use axum::extract::State;
use common_core::types::{CursorPage, R};
use common_web::{
    controller_router::ControllerRouter,
    ext::ToROkExt,
    extractors::{AuthUser, ValidatedJson, ValidatedPath},
    web_error::WebResult,
};
use type_core::CollectionId;
use type_visual::model::collection::{
    ChangeCollectionInfoParam, CollectionIdTimeCursor, CollectionView, CreateCollectionParam,
    GetCollectionListParam,
};

use crate::{collection, state::VisualState};

pub struct Controller;
impl ControllerRouter for Controller {
    type State = VisualState;

    fn protected_routes() -> axum::Router<std::sync::Arc<Self::State>> {
        axum::Router::new()
            .route("/", axum::routing::get(get_list))
            .route("/", axum::routing::post(create))
            .route("/{collection_id}", axum::routing::delete(delete))
            .route("/{collection_id}", axum::routing::patch(change_info))
    }
}

async fn get_list(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedJson(req): ValidatedJson<GetCollectionListParam>,
) -> WebResult<R<CursorPage<CollectionView, CollectionIdTimeCursor>>> {
    collection::get_list(&state, user_id, req).await?.to_r_ok()
}

async fn delete(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath(collection_id): ValidatedPath<CollectionId>,
) -> WebResult<R<()>> {
    collection::delete(&state, user_id, collection_id)
        .await?
        .to_r_ok()
}

async fn create(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedJson(req): ValidatedJson<CreateCollectionParam>,
) -> WebResult<R<CollectionView>> {
    collection::create(&state, user_id, req).await?.to_r_ok()
}

async fn change_info(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath(collection_id): ValidatedPath<CollectionId>,
    ValidatedJson(req): ValidatedJson<ChangeCollectionInfoParam>,
) -> WebResult<R<CollectionView>> {
    collection::change_info(&state, user_id, collection_id, req)
        .await?
        .to_r_ok()
}
