use common_core::{
    contextual::ext::IntoContextualExt,
    ext::{apply_ext::Apply, result::ToOkExt},
    types::CursorPage,
};

use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, Order, QueryFilter, QuerySelect, prelude::Expr,
};
use type_core::{CollectionId, UserId, cursor::TimeIdCursorQueryExt};
use type_visual::{
    entity::collection::{ActiveModel, CollectionRecord, Column, Entity, NewCollection},
    model::collection::CollectionIdTimeCursor,
};

use crate::error::{VisualError, VisualResult};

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

pub async fn delete(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_id: CollectionId,
) -> VisualResult<CollectionRecord> {
    Entity::delete_many()
        .filter(Column::Id.eq(collection_id))
        .filter(Column::UserId.eq(user_id))
        .exec_with_returning(db)
        .await
        .into_contextual()?
        .pop()
        .ok_or(VisualError::CollectionNotFound(collection_id))?
        .apply(CollectionRecord::from)
        .to_ok()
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
    user_id: UserId,
    collection_id: CollectionId,
    name: Option<String>,
    description: Option<Option<String>>,
) -> VisualResult<CollectionRecord> {
    let mut update = Entity::update_many()
        .filter(Column::Id.eq(collection_id))
        .filter(Column::UserId.eq(user_id));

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
        .ok_or(VisualError::CollectionNotFound(collection_id))?
        .apply(CollectionRecord::from)
        .to_ok()
}
