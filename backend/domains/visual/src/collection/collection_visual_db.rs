use common_core::{contextual::ext::IntoContextualExt, ext::result::ToOkExt};
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter};
use type_core::{CollectionId, UserId};
use type_visual::entity::collection_visual::{Column, Entity};

use crate::error::VisualResult;

pub async fn delete(
    db: &impl ConnectionTrait,
    user_id: UserId,
    collection_id: CollectionId,
) -> VisualResult<u64> {
    Entity::delete_many()
        .filter(Column::UserId.eq(user_id))
        .filter(Column::CollectionId.eq(collection_id))
        .exec(db)
        .await
        .into_contextual()?
        .rows_affected
        .to_ok()
}
