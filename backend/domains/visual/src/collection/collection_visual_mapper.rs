use common_core::{contextual::ext::IntoContextualExt, ext::result::ToOkExt, types::CursorPage};
use sea_orm::{
    ActiveValue::{NotSet, Set},
    ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect,
};
use type_core::{CollectionId, UserId, VisualId, cursor::TimeIdCursorQueryExt};
use type_visual::{
    entity::collection_visual::{ActiveModel, Column, Entity},
    model::visual::TimeVisualIdCursor,
};

use crate::error::VisualResult;

pub async fn deletes(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_ids: &[CollectionId],
) -> VisualResult<u64> {
    Entity::delete_many()
        .filter(Column::UserId.eq(user_id))
        .filter(Column::CollectionId.is_in(collection_ids.iter().copied()))
        .exec(db)
        .await
        .into_contextual()?
        .rows_affected
        .to_ok()
}

pub async fn query_list(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_id: CollectionId,
    cursor: Option<TimeVisualIdCursor>,
    size: u64,
) -> VisualResult<CursorPage<VisualId, TimeVisualIdCursor>> {
    let models = Entity::find()
        .filter(Column::CollectionId.eq(collection_id))
        .filter(Column::UserId.eq(user_id))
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
    collection_id: CollectionId,
) -> VisualResult<Option<VisualId>> {
    Entity::find()
        .filter(Column::CollectionId.eq(collection_id))
        .order_by(Column::CreatedAt, sea_orm::Order::Desc)
        .select_only()
        .column(Column::VisualId)
        .into_tuple::<VisualId>()
        .one(db)
        .await
        .into_contextual()?
        .to_ok()
}

pub async fn add_visuals(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_id: CollectionId,
    visual_ids: &[VisualId],
) -> VisualResult<()> {
    Entity::insert_many(visual_ids.iter().map(|visual_id| ActiveModel {
        id: NotSet,
        collection_id: Set(collection_id),
        visual_id: Set(*visual_id),
        user_id: Set(user_id),
        created_at: NotSet,
    }))
    .exec(db)
    .await
    .into_contextual()?;
    Ok(())
}

pub async fn remove_visuals(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_id: CollectionId,
    visual_ids: &[VisualId],
) -> VisualResult<u64> {
    Entity::delete_many()
        .filter(Column::CollectionId.eq(collection_id))
        .filter(Column::UserId.eq(user_id))
        .filter(Column::VisualId.is_in(visual_ids.iter().copied()))
        .exec(db)
        .await
        .into_contextual()?
        .rows_affected
        .to_ok()
}
