use crate::error::Result;
use common_core::{contextual::ext::IntoContextualExt, ext::result::ToOkExt};
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter};
use type_core::VisualId;
use type_visual::entity::viusal::{Column, Entity, VisualRecord};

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
