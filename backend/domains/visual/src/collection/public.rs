use audit::{AuditActor, AuditEvent, recorder::AuditRecorder};
use common_core::types::CursorPage;
use common_db::db_transaction;
use constant::AuditEventTypes;
use serde_json::json;
use type_core::{CollectionId, UserId};
use type_visual::{
    entity::collection::NewCollection,
    model::{
        collection::{
            AddVisualsParam, ChangeCollectionInfoParam, CollectionIdTimeCursor, CollectionView,
            CreateCollectionParam, DEFAULT_GET_COLLECTION_VISUAL_LIST_SIZE, DeleteCollectionsParam,
            GetCollectionListParam, GetCollectionVisualListParam, RemoveVisualsParam,
        },
        visual::{TimeVisualIdCursor, VisualView},
    },
};

use crate::{
    collection::{collection_mapper, collection_visual_mapper},
    error::{VisualError, VisualResult},
    state::VisualState,
    visual,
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

pub async fn get_collection_visual_list(
    state: &VisualState,
    user_id: UserId,
    collection_id: CollectionId,
    req: GetCollectionVisualListParam,
) -> VisualResult<CursorPage<VisualView, TimeVisualIdCursor>> {
    let cursor = req.cursor;
    let size = req.size.unwrap_or(DEFAULT_GET_COLLECTION_VISUAL_LIST_SIZE);

    let collection_id = collection_mapper::ensure_owned(&state.db, user_id, collection_id).await?;
    let page = collection_visual_mapper::query_list(&state.db, collection_id, cursor, size).await?;
    let CursorPage {
        records: visual_ids,
        next_cursor,
        has_more,
    } = page;
    let views = visual::load_visuals_views(state, &state.db, user_id, visual_ids).await?;

    let page = CursorPage {
        records: views,
        next_cursor,
        has_more,
    };

    Ok(page)
}
pub async fn deletes(
    state: &VisualState,
    user_id: UserId,
    req: DeleteCollectionsParam,
) -> VisualResult<()> {
    let collection_ids = req.collection_ids;
    db_transaction!(&state.db, |txn| {
        let collection_ids =
            collection_mapper::ensure_owned_many(txn, user_id, collection_ids).await?;
        state.collection_repo.deletes(txn, &collection_ids).await?;
        collection_visual_mapper::deletes(txn, &collection_ids).await?;

        AuditRecorder::append(
            txn,
            AuditEvent::new(
                AuditEventTypes::visual::collection::Delete,
                audit::AuditActor::User(user_id),
                Some(json!({"collection_ids": collection_ids})),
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
        let owned_collection_id =
            collection_mapper::ensure_owned(txn, user_id, collection_id).await?;
        let record = state
            .collection_repo
            .change_info(txn, owned_collection_id, &req)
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

pub async fn add_visuals(
    state: &VisualState,
    user_id: UserId,
    collection_id: CollectionId,
    req: AddVisualsParam,
) -> VisualResult<CollectionView> {
    let visual_ids = req.visual_ids;
    let record = db_transaction!(&state.db, |txn| {
        // 效验收藏夹是否存在
        let collection_id = collection_mapper::ensure_owned(txn, user_id, collection_id).await?;
        // 效验影像是否存在
        let visual_ids = visual::ensure_exists(txn, visual_ids).await?;
        // 效验是否已经添加过
        collection_visual_mapper::exists(txn, collection_id, &visual_ids).await?;

        state
            .collection_repo
            .add_visuals(txn, collection_id, &visual_ids)
            .await?;

        // 选取封面, 并且查询封面 file_id
        let cover = {
            let cover_visual_id = visual_ids.first().expect("Req效验保证不为空");
            visual::load_visuals_records(state, txn, vec![cover_visual_id.raw()])
                .await?
                .pop()
                .ok_or(VisualError::VisualNotExist(cover_visual_id.raw()))?
        };

        let record = collection_mapper::delta_visual_count_and_cover(
            txn,
            collection_id,
            visual_ids.len() as i64,
            Some(cover),
        )
        .await?;

        AuditRecorder::append(
            txn,
            AuditEvent::new(
                AuditEventTypes::visual::collection::Add,
                AuditActor::User(user_id),
                Some(json!({"collection_id": collection_id, "visual_ids": &visual_ids})),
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

pub async fn remove_visuals(
    state: &VisualState,
    user_id: UserId,
    collection_id: CollectionId,
    req: RemoveVisualsParam,
) -> VisualResult<CollectionView> {
    let visual_ids = req.visual_ids;
    let record = db_transaction!(&state.db, |txn| {
        let collection_id = collection_mapper::ensure_owned(txn, user_id, collection_id).await?;
        let visual_ids = visual::ensure_exists(txn, visual_ids).await?;
        let rows = state
            .collection_repo
            .remove_visuals(txn, collection_id, &visual_ids)
            .await?;

        let cover_visual_id =
            collection_visual_mapper::query_first_visual(txn, collection_id).await?;

        let cover = match cover_visual_id {
            None => None,
            Some(visual_id) => Some(
                visual::load_visuals_records(state, txn, vec![visual_id])
                    .await?
                    .pop()
                    .ok_or(VisualError::VisualNotExist(visual_id))?,
            ),
        };
        let record = collection_mapper::delta_visual_count_and_cover(
            txn,
            collection_id,
            -(rows as i64),
            cover,
        )
        .await?;

        AuditRecorder::append(
            txn,
            AuditEvent::new(
                AuditEventTypes::visual::collection::Remove,
                AuditActor::User(user_id),
                Some(json!({"collection_id": collection_id, "visual_ids": &visual_ids})),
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
