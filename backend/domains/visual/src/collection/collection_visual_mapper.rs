use std::collections::HashMap;

use common_core::{contextual::ext::IntoContextualExt, ext::result::ToOkExt, types::CursorPage};
use sea_orm::{
    ActiveValue::{NotSet, Set},
    ColumnTrait, ConnectionTrait, EntityTrait, ExprTrait, Order, QueryFilter, QueryOrder,
    QuerySelect,
    prelude::Expr,
};
use type_core::{CollectionId, UserId, VisualId, cursor::TimeIdCursorQueryExt};
use type_visual::{
    entity::collection_visual::{ActiveModel, Column, Entity},
    model::visual::TimeVisualIdCursor,
};

use crate::{
    error::{VisualError, VisualResult},
    ids::{ExistingVisualId, OwnedCollectionId, OwnedCollectionIds, OwnedVisualId},
};

pub async fn deletes(
    db: &impl ConnectionTrait,
    collection_ids: &OwnedCollectionIds,
) -> VisualResult<u64> {
    Entity::delete_many()
        .filter(Column::UserId.eq(collection_ids.owner()))
        .filter(Column::CollectionId.is_in(collection_ids.raws().iter().copied()))
        .exec(db)
        .await
        .into_contextual()?
        .rows_affected
        .to_ok()
}

/// 校验这批影像尚未加入该收藏夹。
/// 如果存在任意一个已添加的影像，返回 VisualAlreadyInCollection。
pub async fn exists(
    db: &impl ConnectionTrait,
    collection_id: OwnedCollectionId,
    visual_ids: &[ExistingVisualId],
) -> VisualResult<()> {
    let already_added = Entity::find()
        .filter(Column::CollectionId.eq(collection_id.raw()))
        .filter(Column::UserId.eq(collection_id.owner()))
        .filter(Column::VisualId.is_in(visual_ids.iter().map(|id| id.raw())))
        .select_only()
        .column(Column::VisualId)
        .into_tuple::<VisualId>()
        .one(db)
        .await
        .into_contextual()?;

    match already_added {
        Some(visual_id) => Err(VisualError::VisualAlreadyInCollection(visual_id)),
        None => Ok(()),
    }
}

pub async fn delete_by_visual_id(
    db: &impl ConnectionTrait,
    visual_id: OwnedVisualId,
) -> VisualResult<Vec<(OwnedCollectionId, u64)>> {
    let records = Entity::find()
        .select_only()
        .column(Column::CollectionId)
        .column(Column::UserId)
        .column_as(Expr::col(Column::Id).count(), "count")
        .filter(Column::VisualId.eq(visual_id.raw()))
        .group_by(Column::CollectionId)
        .group_by(Column::UserId)
        .into_tuple::<(CollectionId, UserId, i64)>()
        .all(db)
        .await
        .into_contextual()?
        .into_iter()
        .map(|(collection_id, user_id, rows)| {
            (OwnedCollectionId::new(collection_id, user_id), rows as u64)
        })
        .collect::<Vec<_>>();

    Entity::delete_many()
        .filter(Column::VisualId.eq(visual_id.raw()))
        .exec(db)
        .await
        .into_contextual()?;

    Ok(records)
}

pub async fn query_list(
    db: &impl ConnectionTrait,
    collection_id: OwnedCollectionId,
    cursor: Option<TimeVisualIdCursor>,
    size: u64,
) -> VisualResult<CursorPage<VisualId, TimeVisualIdCursor>> {
    let models = Entity::find()
        .filter(Column::CollectionId.eq(collection_id.raw()))
        .filter(Column::UserId.eq(collection_id.owner()))
        .apply_time_id_cursor(
            cursor.as_ref(),
            Column::CreatedAt,
            Column::VisualId,
            sea_orm::Order::Asc,
            sea_orm::Order::Desc,
        )
        .limit(size + 1)
        .all(db)
        .await
        .into_contextual()?;

    let page = CursorPage::from_oversize(models, size)
        .with_next_cursor(|record| TimeVisualIdCursor {
            time: record.created_at,
            id: record.visual_id,
        })
        .map_entity(|model| model.visual_id);

    Ok(page)
}

pub async fn query_first_visual(
    db: &impl ConnectionTrait,
    collection_id: OwnedCollectionId,
) -> VisualResult<Option<VisualId>> {
    Entity::find()
        .filter(Column::CollectionId.eq(collection_id.raw()))
        .order_by(Column::CreatedAt, sea_orm::Order::Desc)
        .select_only()
        .column(Column::VisualId)
        .into_tuple::<VisualId>()
        .one(db)
        .await
        .into_contextual()?
        .to_ok()
}

pub async fn query_first_visuals(
    db: &impl ConnectionTrait,
    collection_ids: &[OwnedCollectionId],
) -> VisualResult<HashMap<OwnedCollectionId, Option<VisualId>>> {
    let rows = Entity::find()
        .filter(Column::CollectionId.is_in(collection_ids.iter().map(|id| id.raw())))
        .distinct_on([Column::CollectionId])
        .order_by(Column::CollectionId, Order::Asc)
        .order_by(Column::CreatedAt, Order::Desc)
        .select_only()
        .column(Column::CollectionId)
        .column(Column::VisualId)
        .into_tuple::<(CollectionId, VisualId)>()
        .all(db)
        .await
        .into_contextual()?;

    let found: HashMap<CollectionId, VisualId> = rows.into_iter().collect();

    collection_ids
        .iter()
        .copied()
        .map(|cid| (cid, found.get(&cid.raw()).copied()))
        .collect::<HashMap<_, _>>()
        .to_ok()
}

pub async fn add_visuals(
    db: &impl ConnectionTrait,
    owned_collection_id: OwnedCollectionId,
    visual_ids: &[ExistingVisualId],
) -> VisualResult<()> {
    Entity::insert_many(visual_ids.iter().map(|visual_id| ActiveModel {
        id: NotSet,
        collection_id: Set(owned_collection_id.raw()),
        visual_id: Set(visual_id.raw()),
        user_id: Set(owned_collection_id.owner()),
        created_at: NotSet,
    }))
    .exec(db)
    .await
    .into_contextual()?;
    Ok(())
}

pub async fn remove_visuals(
    db: &impl ConnectionTrait,
    collection_id: OwnedCollectionId,
    visual_ids: &[ExistingVisualId],
) -> VisualResult<u64> {
    Entity::delete_many()
        .filter(Column::CollectionId.eq(collection_id.raw()))
        .filter(Column::UserId.eq(collection_id.owner()))
        .filter(Column::VisualId.is_in(visual_ids.iter().map(|id| id.raw())))
        .exec(db)
        .await
        .into_contextual()?
        .rows_affected
        .to_ok()
}
