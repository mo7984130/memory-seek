use std::collections::HashSet;

use crate::error::Result;
use common_core::{contextual::ext::IntoContextualExt, ext::result::ToOkExt};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QuerySelect,
};
use type_core::VisualId;
use type_visual::entity::viusal::{ActiveModel, Column, Entity, NewVisual, VisualRecord};

pub async fn query_by_ids(
    db: &impl ConnectionTrait,
    ids: &[VisualId],
) -> Result<Vec<VisualRecord>> {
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

pub async fn exists_by_hash(db: &impl ConnectionTrait, hash: &str) -> Result<Option<VisualId>> {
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

pub async fn exists_by_hashes(
    db: &impl ConnectionTrait,
    hashes: &[String],
) -> Result<HashSet<String>> {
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

pub async fn insert_visual(db: &impl ConnectionTrait, visual: NewVisual) -> Result<VisualRecord> {
    let model: ActiveModel = visual.into();
    model
        .insert(db)
        .await
        .into_contextual()
        .map(VisualRecord::from)?
        .to_ok()
}
