use common_core::{
    contextual::ext::IntoContextualExt,
    ext::{apply_ext::Apply, result::ToOkExt},
    types::CursorPage,
};

use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, ExprTrait, Order, QueryFilter, QuerySelect,
    prelude::Expr,
};
use type_core::{CollectionId, UserId, VisualId, cursor::TimeIdCursorQueryExt};
use type_visual::{
    entity::{
        collection::{ActiveModel, CollectionRecord, Column, Entity, NewCollection},
        viusal::VisualRecord,
    },
    model::collection::CollectionIdTimeCursor,
    visual_kind::VisualKind,
};

use crate::{
    error::{VisualError, VisualResult},
    ids::{OwnedCollectionId, OwnedCollectionIds},
};

pub async fn query_list(
    db: &impl ConnectionTrait,
    user_id: UserId,
    cursor: Option<CollectionIdTimeCursor>,
    size: u64,
) -> VisualResult<CursorPage<CollectionRecord, CollectionIdTimeCursor>> {
    let models = Entity::find()
        .filter(Column::UserId.eq(user_id))
        .apply_time_id_cursor(
            cursor.as_ref(),
            Column::CreatedAt,
            Column::Id,
            Order::Asc,
            Order::Desc,
        )
        .limit(size + 1)
        .all(db)
        .await
        .into_contextual()?;
    let page = CursorPage::from_oversize(models, size)
        .map_entity(CollectionRecord::from)
        .with_next_cursor(|record| CollectionIdTimeCursor {
            time: record.created_at,
            id: record.id,
        });

    Ok(page)
}

pub async fn deletes(
    db: &impl ConnectionTrait,
    collection_ids: &OwnedCollectionIds,
) -> VisualResult<()> {
    Entity::delete_many()
        .filter(Column::Id.is_in(collection_ids.raws().iter().copied()))
        .filter(Column::UserId.eq(collection_ids.owner()))
        .exec(db)
        .await
        .into_contextual()?;
    Ok(())
}

pub async fn create(
    db: &impl ConnectionTrait,
    new_collection: NewCollection,
) -> VisualResult<CollectionRecord> {
    Entity::insert(ActiveModel::from(new_collection))
        .exec_with_returning(db)
        .await
        .into_contextual()?
        .apply(CollectionRecord::from)
        .to_ok()
}

pub async fn change_info(
    db: &impl ConnectionTrait,
    owned_collection_id: OwnedCollectionId,
    name: Option<String>,
    description: Option<Option<String>>,
) -> VisualResult<CollectionRecord> {
    let mut update = Entity::update_many()
        .filter(Column::Id.eq(owned_collection_id.raw()))
        .filter(Column::UserId.eq(owned_collection_id.owner()));

    if let Some(name) = name {
        update = update.col_expr(Column::Name, Expr::value(name));
    }

    if let Some(description) = description {
        update = update.col_expr(Column::Description, Expr::value(description));
    }

    update
        .exec_with_returning(db)
        .await
        .into_contextual()?
        .pop()
        .ok_or(VisualError::CollectionNotFound)?
        .apply(CollectionRecord::from)
        .to_ok()
}

pub async fn ensure_owned(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_id: CollectionId,
) -> VisualResult<OwnedCollectionId> {
    let id = Entity::find()
        .filter(Column::UserId.eq(user_id))
        .filter(Column::Id.eq(collection_id))
        .select_only()
        .column(Column::Id)
        .into_tuple::<CollectionId>()
        .one(db)
        .await
        .into_contextual()?;

    match id {
        None => Err(VisualError::CollectionNotFound),
        Some(id) => Ok(OwnedCollectionId::new(id, user_id)),
    }
}

pub async fn ensure_owned_many(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_ids: Vec<CollectionId>,
) -> VisualResult<OwnedCollectionIds> {
    let len = collection_ids.len();
    let ids = Entity::find()
        .filter(Column::UserId.eq(user_id))
        .filter(Column::Id.is_in(collection_ids))
        .select_only()
        .column(Column::Id)
        .into_tuple::<CollectionId>()
        .all(db)
        .await
        .into_contextual()?;

    if ids.len() != len {
        Err(VisualError::CollectionNotFound)
    } else {
        OwnedCollectionIds::new(ids, user_id).to_ok()
    }
}

pub async fn delta_visual_count_and_cover(
    db: &impl ConnectionTrait,
    collection_id: OwnedCollectionId,
    delta: i64,
    cover: Option<VisualRecord>,
) -> VisualResult<CollectionRecord> {
    let update = Entity::update_many().col_expr(
        Column::VisualCount,
        Expr::col(Column::VisualCount).add(delta),
    );

    let update = match cover {
        None => update
            .col_expr(Column::CoverFileId, Expr::value::<Option<String>>(None))
            .col_expr(Column::CoverVisualId, Expr::value::<Option<VisualId>>(None))
            .col_expr(Column::CoverKind, Expr::value::<Option<VisualKind>>(None)),
        Some(cover) => update
            .col_expr(Column::CoverFileId, Expr::value(Some(cover.file_id)))
            .col_expr(Column::CoverVisualId, Expr::value(Some(cover.id)))
            .col_expr(Column::CoverKind, Expr::value(Some(cover.kind))),
    };

    update
        .filter(Column::Id.eq(collection_id.raw()))
        .exec_with_returning(db)
        .await
        .into_contextual()?
        .pop()
        .ok_or(VisualError::CollectionNotFound)?
        .apply(CollectionRecord::from)
        .to_ok()
}
