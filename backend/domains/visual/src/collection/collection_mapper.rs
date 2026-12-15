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

pub async fn deletes(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_ids: &[CollectionId],
) -> VisualResult<()> {
    Entity::delete_many()
        .filter(Column::Id.is_in(collection_ids.iter().copied()))
        .filter(Column::UserId.eq(user_id))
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
        .ok_or(VisualError::CollectionNotFound)?
        .apply(CollectionRecord::from)
        .to_ok()
}

pub async fn ensure_belong(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_id: CollectionId,
) -> VisualResult<()> {
    let id = Entity::find()
        .filter(Column::UserId.eq(user_id))
        .filter(Column::Id.eq(collection_id))
        .select_only()
        .column(Column::Id)
        .into_tuple::<CollectionId>()
        .one(db)
        .await
        .into_contextual()?;

    if id.is_none() {
        Err(VisualError::CollectionNotFound)
    } else {
        Ok(())
    }
}

pub async fn ensure_belongs(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_ids: &[CollectionId],
) -> VisualResult<()> {
    let ids = Entity::find()
        .filter(Column::UserId.eq(user_id))
        .filter(Column::Id.is_in(collection_ids.iter().copied()))
        .select_only()
        .column(Column::Id)
        .into_tuple::<CollectionId>()
        .all(db)
        .await
        .into_contextual()?;

    if ids.len() != collection_ids.len() {
        Err(VisualError::CollectionNotFound)
    } else {
        Ok(())
    }
}

pub async fn delta_visual_count_and_cover(
    db: &impl ConnectionTrait,
    collection_id: CollectionId,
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
        .filter(Column::Id.eq(collection_id))
        .exec_with_returning(db)
        .await
        .into_contextual()?
        .pop()
        .ok_or(VisualError::CollectionNotFound)?
        .apply(CollectionRecord::from)
        .to_ok()
}
