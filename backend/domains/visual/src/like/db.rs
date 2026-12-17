use std::collections::HashSet;

use common_core::{contextual::ext::IntoContextualExt, ext::result::ToOkExt};
use sea_orm::{
    ActiveValue::Set, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QuerySelect,
    sea_query::OnConflict,
};
use type_core::{UserId, VisualId};
use type_visual::entity::visual_like::{ActiveModel, Column, Entity};

use crate::{
    error::VisualResult,
    ids::{ExistingVisualId, OwnedVisualId},
};

// 创建

/// 返回是否喜欢成功
/// 否意味者 已喜欢
pub(super) async fn like(
    db: &impl ConnectionTrait,
    user_id: UserId,
    visual_id: ExistingVisualId,
) -> VisualResult<bool> {
    let rows = Entity::insert(ActiveModel {
        user_id: Set(user_id),
        visual_id: Set(visual_id.raw()),
        ..Default::default()
    })
    .on_conflict(
        OnConflict::columns([Column::VisualId, Column::UserId])
            .do_nothing()
            .to_owned(),
    )
    .exec_without_returning(db)
    .await
    .into_contextual()?;

    Ok(rows != 0)
}

// 修改

// 查询
pub(super) async fn is_liked(
    db: &impl ConnectionTrait,
    user_id: UserId,
    visual_ids: &[ExistingVisualId],
) -> VisualResult<HashSet<ExistingVisualId>> {
    let visual_ids = Entity::find()
        .filter(Column::UserId.eq(user_id))
        .filter(Column::VisualId.is_in(visual_ids.iter().map(|id| id.raw())))
        .select_only()
        .column(Column::VisualId)
        .into_tuple::<VisualId>()
        .all(db)
        .await
        .into_contextual()?;
    let set = visual_ids
        .into_iter()
        .map(|id| ExistingVisualId::new(id))
        .collect::<HashSet<_>>();
    Ok(set)
}

// 删除
pub(super) async fn unlike(
    db: &impl ConnectionTrait,
    user_id: UserId,
    visual_id: ExistingVisualId,
) -> VisualResult<bool> {
    let rows = Entity::delete_many()
        .filter(Column::UserId.eq(user_id))
        .filter(Column::VisualId.eq(visual_id.raw()))
        .exec(db)
        .await
        .into_contextual()?
        .rows_affected;

    Ok(rows != 0)
}

pub(super) async fn delete(
    db: &impl ConnectionTrait,
    visual_id: OwnedVisualId,
) -> VisualResult<u64> {
    Entity::delete_many()
        .filter(Column::VisualId.eq(visual_id.raw()))
        .exec(db)
        .await
        .into_contextual()?
        .rows_affected
        .to_ok()
}
