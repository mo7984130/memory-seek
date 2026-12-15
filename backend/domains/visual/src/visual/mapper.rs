use std::collections::HashSet;

use crate::error::{VisualError, VisualResult};
use common_core::{contextual::ext::IntoContextualExt, ext::result::ToOkExt, types::CursorPage};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, EntityTrait, ExprTrait, QueryFilter,
    QueryOrder, QuerySelect, SelectExt, prelude::Expr,
};
use type_core::{UserId, VisualId};
use type_visual::{
    entity::viusal::{ActiveModel, Column, Entity, NewVisual, VisualRecord},
    model::visual::TimeVisualIdCursor,
};

// 创建
pub(super) async fn insert_visual(
    db: &impl ConnectionTrait,
    visual: NewVisual,
) -> VisualResult<VisualRecord> {
    let model: ActiveModel = visual.into();
    model
        .insert(db)
        .await
        .into_contextual()
        .map(VisualRecord::from)?
        .to_ok()
}

// 修改
pub(super) async fn add_like_count(
    db: &impl ConnectionTrait,
    visual_id: VisualId,
) -> VisualResult<()> {
    Entity::update_many()
        .col_expr(Column::LikeCount, Expr::col(Column::LikeCount).add(1))
        .filter(Column::Id.eq(visual_id))
        .exec(db)
        .await
        .into_contextual()?;

    Ok(())
}

pub(super) async fn sub_like_count(
    db: &impl ConnectionTrait,
    visual_id: VisualId,
) -> VisualResult<()> {
    Entity::update_many()
        .col_expr(Column::LikeCount, Expr::col(Column::LikeCount).sub(1))
        .filter(Column::Id.eq(visual_id))
        .exec(db)
        .await
        .into_contextual()?;

    Ok(())
}

// 查询
pub(super) async fn query_by_ids(
    db: &impl ConnectionTrait,
    ids: &[VisualId],
) -> VisualResult<Vec<VisualRecord>> {
    Entity::find()
        .filter(Column::Id.is_in(ids.iter().copied()))
        .all(db)
        .await
        .into_contextual()?
        .into_iter()
        .map(VisualRecord::from)
        .collect::<Vec<_>>()
        .to_ok()
}

pub(super) async fn exists_by_hash(
    db: &impl ConnectionTrait,
    hash: &str,
) -> VisualResult<Option<VisualId>> {
    Entity::find()
        .filter(Column::Hash.eq(hash))
        .select_only()
        .column(Column::Id)
        .into_tuple::<VisualId>()
        .one(db)
        .await
        .into_contextual()?
        .to_ok()
}

pub(super) async fn exists_by_hashes(
    db: &impl ConnectionTrait,
    hashes: &[String],
) -> VisualResult<HashSet<String>> {
    Entity::find()
        .filter(Column::Hash.is_in(hashes.iter().map(|s| s.as_str())))
        .select_only()
        .column(Column::Hash)
        .into_tuple::<String>()
        .all(db)
        .await
        .into_contextual()?
        .into_iter()
        .collect::<HashSet<_>>()
        .to_ok()
}

pub(super) async fn query_page(
    db: &impl ConnectionTrait,
    cursor: Option<TimeVisualIdCursor>,
    size: u64,
) -> VisualResult<CursorPage<VisualRecord, TimeVisualIdCursor>> {
    let mut query = Entity::find()
        .limit(size + 1)
        .order_by_asc(Column::CreatedAt)
        .order_by_desc(Column::Id);

    if let Some(cursor) = cursor.as_ref() {
        query = query.filter(
            Condition::any().add(Column::CreatedAt.gt(cursor.time)).add(
                Condition::all()
                    .add(Column::CreatedAt.eq(cursor.time))
                    .add(Column::Id.lt(cursor.id)),
            ),
        );
    }

    let records = query
        .all(db)
        .await
        .into_contextual()?
        .into_iter()
        .map(VisualRecord::from)
        .collect::<_>();

    CursorPage::from_oversize(records, size)
        .with_next_cursor(|last| TimeVisualIdCursor {
            time: last.created_at,
            id: last.id,
        })
        .to_ok()
}

pub(super) async fn exist(db: &impl ConnectionTrait, visual_id: VisualId) -> VisualResult<bool> {
    let exist = Entity::find()
        .filter(Column::Id.eq(visual_id))
        .exists(db)
        .await
        .into_contextual()?;
    Ok(exist)
}

pub(super) async fn ensure_exist(
    db: &impl ConnectionTrait,
    visual_id: VisualId,
) -> VisualResult<()> {
    let existd = exist(db, visual_id).await?;
    if !existd {
        Err(VisualError::VisualNotExist(visual_id))
    } else {
        Ok(())
    }
}

// 删除
pub(super) async fn delete(
    db: &impl ConnectionTrait,
    user_id: UserId,
    visual_id: VisualId,
) -> VisualResult<Option<VisualRecord>> {
    Entity::delete_many()
        .filter(Column::Id.eq(visual_id))
        .filter(Column::OwnerId.eq(user_id))
        .exec_with_returning(db)
        .await
        .into_contextual()?
        .pop()
        .map(VisualRecord::from)
        .to_ok()
}
