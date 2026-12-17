use std::sync::Arc;

use axum::{extract::State, routing};
use common_core::types::{CursorPage, R};
use common_web::{
    controller_router::ControllerRouter,
    ext::ToROkExt,
    extractors::{AuthUser, ValidatedJson, ValidatedPath},
    web_error::WebResult,
};
use type_core::{CollectionId, VisualId};
use type_visual::model::{
    collection::{
        AddVisualsParam, ChangeCollectionInfoParam, CollectionIdTimeCursor, CollectionView,
        CreateCollectionParam, DeleteCollectionsParam, GetCollectionListParam,
        GetCollectionVisualListParam, RemoveVisualsParam,
    },
    visual::{TimeVisualIdCursor, VisualView},
};

use crate::{collection, state::VisualState};

pub struct Controller;
impl ControllerRouter for Controller {
    type State = VisualState;

    fn protected_routes() -> axum::Router<std::sync::Arc<Self::State>> {
        axum::Router::new()
            .route("/", routing::get(get_list))
            .route("/", routing::post(create))
            .route("/", routing::delete(deletes))
            .route("/{collection_id}", routing::delete(delete))
            .route("/{collection_id}", routing::patch(change_info))
            .route(
                "/{collection_id}/",
                routing::get(get_collection_visual_list),
            )
            .route("/{collection_id}/", routing::post(add_visuals))
            .route("/{collection_id}/{visual_id}", routing::post(add_visual))
            .route("/{collection_id}/", routing::delete(remove_visuals))
            .route(
                "/{collection_id}/{visual_id}",
                routing::delete(remove_visual),
            )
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
    collection::deletes(
        &state,
        user_id,
        DeleteCollectionsParam {
            collection_ids: vec![collection_id],
        },
    )
    .await?
    .to_r_ok()
}

async fn deletes(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedJson(req): ValidatedJson<DeleteCollectionsParam>,
) -> WebResult<R<()>> {
    collection::deletes(&state, user_id, req).await?.to_r_ok()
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

async fn add_visual(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath((collection_id, visual_id)): ValidatedPath<(CollectionId, VisualId)>,
) -> WebResult<R<CollectionView>> {
    collection::add_visuals(
        &state,
        user_id,
        collection_id,
        AddVisualsParam {
            visual_ids: vec![visual_id],
        },
    )
    .await?
    .to_r_ok()
}

async fn add_visuals(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath(collection_id): ValidatedPath<CollectionId>,
    ValidatedJson(req): ValidatedJson<AddVisualsParam>,
) -> WebResult<R<CollectionView>> {
    collection::add_visuals(&state, user_id, collection_id, req)
        .await?
        .to_r_ok()
}

async fn remove_visual(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath((collection_id, visual_id)): ValidatedPath<(CollectionId, VisualId)>,
) -> WebResult<R<CollectionView>> {
    collection::remove_visuals(
        &state,
        user_id,
        collection_id,
        RemoveVisualsParam {
            visual_ids: vec![visual_id],
        },
    )
    .await?
    .to_r_ok()
}

async fn remove_visuals(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath(collection_id): ValidatedPath<CollectionId>,
    ValidatedJson(req): ValidatedJson<RemoveVisualsParam>,
) -> WebResult<R<CollectionView>> {
    collection::remove_visuals(&state, user_id, collection_id, req)
        .await?
        .to_r_ok()
}

async fn get_collection_visual_list(
    State(state): State<Arc<VisualState>>,
    AuthUser(user_id): AuthUser,
    ValidatedPath(collection_id): ValidatedPath<CollectionId>,
    ValidatedJson(req): ValidatedJson<GetCollectionVisualListParam>,
) -> WebResult<R<CursorPage<VisualView, TimeVisualIdCursor>>> {
    collection::get_collection_visual_list(&state, user_id, collection_id, req)
        .await?
        .to_r_ok()
}
