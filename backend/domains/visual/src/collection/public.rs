use audit::{AuditEvent, recorder::AuditRecorder};
use common_core::types::CursorPage;
use common_db::db_transaction;
use constant::AuditEventTypes;
use serde_json::json;
use type_core::{CollectionId, UserId};
use type_visual::{
    entity::collection::NewCollection,
    model::collection::{
        ChangeCollectionInfoParam, CollectionIdTimeCursor, CollectionView, CreateCollectionParam,
        GetCollectionListParam,
    },
};

use crate::{
    collection::collection_visual_db,
    error::{VisualError, VisualResult},
    state::VisualState,
};

pub async fn get_list(
    state: &VisualState,
    user_id: UserId,
    req: GetCollectionListParam,
) -> VisualResult<CursorPage<CollectionView, CollectionIdTimeCursor>> {
    let page = state
        .collection_repo
        .get_list(&state.db, user_id, req)
        .await?;
    let page = page.try_map_entity(|record| {
        CollectionView::from_record(record, user_id, &state.token_cipher)
    })?;

    Ok(page)
}

pub async fn delete(
    state: &VisualState,
    user_id: UserId,
    collection_id: CollectionId,
) -> VisualResult<()> {
    db_transaction!(&state.db, |txn| {
        let record = state
            .collection_repo
            .delete(txn, user_id, collection_id)
            .await?;
        collection_visual_db::delete(txn, user_id, collection_id).await?;

        AuditRecorder::append(
            txn,
            AuditEvent::new(
                AuditEventTypes::visual::collection::Delete,
                audit::AuditActor::User(user_id),
                Some(json!({"collection_id": &record.id})),
            ),
        )
        .await?;

        Ok::<_, VisualError>(())
    })
    .await?;
    Ok(())
}

pub async fn create(
    state: &VisualState,
    user_id: UserId,
    req: CreateCollectionParam,
) -> VisualResult<CollectionView> {
    let new_collection = NewCollection {
        user_id,
        name: req.name,
        description: req.description,
    };
    let record = db_transaction!(&state.db, |txn| {
        let record = state
            .collection_repo
            .create(txn, user_id, new_collection)
            .await?;
        AuditRecorder::append(
            txn,
            AuditEvent::new(
                AuditEventTypes::visual::collection::Create,
                audit::AuditActor::User(user_id),
                Some(json!({"collection_id": &record.id})),
            ),
        )
        .await?;
        Ok::<_, VisualError>(record)
    })
    .await?;
    let view = CollectionView::from_record(record, user_id, &state.token_cipher)?;
    Ok(view)
}

pub async fn change_info(
    state: &VisualState,
    user_id: UserId,
    collection_id: CollectionId,
    req: ChangeCollectionInfoParam,
) -> VisualResult<CollectionView> {
    let record = db_transaction!(&state.db, |txn| {
        let record = state
            .collection_repo
            .change_info(txn, user_id, collection_id, &req)
            .await?;

        AuditRecorder::append(
            txn,
            AuditEvent::new(
                AuditEventTypes::visual::collection::ChangeInfo,
                audit::AuditActor::User(user_id),
                Some(json!({"collection_id": &record.id, "req": req})),
            ),
        )
        .await?;
        Ok::<_, VisualError>(record)
    })
    .await?;

    Ok(CollectionView::from_record(
        record,
        user_id,
        &state.token_cipher,
    )?)
}
