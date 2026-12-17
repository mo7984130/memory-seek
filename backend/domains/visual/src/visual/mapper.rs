use std::collections::HashSet;

use crate::{
    error::{VisualError, VisualResult},
    ids::{ExistingVisualId, OwnedVisualId},
};
use common_core::{contextual::ext::IntoContextualExt, ext::result::ToOkExt, types::CursorPage};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, ExprTrait, Order, QueryFilter,
    QuerySelect, SelectExt, prelude::Expr,
};
use type_core::{UserId, VisualId, cursor::TimeIdCursorQueryExt};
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
    visual_id: ExistingVisualId,
) -> VisualResult<()> {
    Entity::update_many()
        .col_expr(Column::LikeCount, Expr::col(Column::LikeCount).add(1))
        .filter(Column::Id.eq(visual_id.raw()))
        .exec(db)
        .await
        .into_contextual()?;

    Ok(())
}

pub(super) async fn sub_like_count(
    db: &impl ConnectionTrait,
    visual_id: ExistingVisualId,
) -> VisualResult<()> {
    Entity::update_many()
        .col_expr(Column::LikeCount, Expr::col(Column::LikeCount).sub(1))
        .filter(Column::Id.eq(visual_id.raw()))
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
) -> VisualResult<Option<ExistingVisualId>> {
    Entity::find()
        .filter(Column::Hash.eq(hash))
        .select_only()
        .column(Column::Id)
        .into_tuple::<VisualId>()
        .one(db)
        .await
        .into_contextual()?
        .map(|id| ExistingVisualId::new(id))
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
    let records = Entity::find()
        .limit(size + 1)
        .apply_time_id_cursor(
            cursor.as_ref(),
            Column::CreatedAt,
            Column::Id,
            Order::Asc,
            Order::Desc,
        )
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

pub(super) async fn ensure_exists(
    db: &impl ConnectionTrait,
    visual_ids: Vec<VisualId>,
) -> VisualResult<Vec<ExistingVisualId>> {
    let existing_ids = Entity::find()
        .select_only()
        .column(Column::Id)
        .filter(Column::Id.is_in(visual_ids.iter().copied()))
        .into_tuple::<VisualId>()
        .all(db)
        .await
        .into_contextual()?
        .into_iter()
        .map(|id| ExistingVisualId::new(id))
        .collect::<Vec<_>>();

    if existing_ids.len() != visual_ids.len() {
        Err(VisualError::VisualPartNotExist)
    } else {
        Ok(existing_ids)
    }
}

pub(super) async fn ensure_exist(
    db: &impl ConnectionTrait,
    visual_id: VisualId,
) -> VisualResult<ExistingVisualId> {
    let existed = exist(db, visual_id).await?;
    if !existed {
        Err(VisualError::VisualNotExist(visual_id))
    } else {
        Ok(ExistingVisualId::new(visual_id))
    }
}

pub(super) async fn ensure_owned(
    db: &impl ConnectionTrait,
    user_id: UserId,
    visual_id: VisualId,
) -> VisualResult<OwnedVisualId> {
    let owner_id = Entity::find()
        .filter(Column::Id.eq(visual_id))
        .select_only()
        .column(Column::OwnerId)
        .into_tuple::<UserId>()
        .one(db)
        .await
        .into_contextual()?;

    match owner_id {
        None => Err(VisualError::VisualNotExist(visual_id)),
        Some(owner_id) if owner_id != user_id => Err(VisualError::VisualNotOwned(visual_id)),
        Some(_) => Ok(OwnedVisualId::new(visual_id, user_id)),
    }
}

// 删除
pub(super) async fn delete(
    db: &impl ConnectionTrait,
    visual_id: OwnedVisualId,
) -> VisualResult<Option<VisualRecord>> {
    Entity::delete_many()
        .filter(Column::Id.eq(visual_id.raw()))
        .filter(Column::OwnerId.eq(visual_id.owner()))
        .exec_with_returning(db)
        .await
        .into_contextual()?
        .pop()
        .map(VisualRecord::from)
        .to_ok()
}
