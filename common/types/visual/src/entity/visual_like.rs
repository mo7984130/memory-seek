use common_core::time::DateTime;
use sea_orm::{ActiveModelBehavior, DeriveEntityModel, DeriveRelation, EnumIter, prelude::*};
use serde::{Deserialize, Serialize};
use type_core::{UserId, VisualId, VisualLikeId};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, DeriveEntityModel)]
#[sea_orm(table_name = "visual_like")]
pub struct Model {
    /// 主键ID
    #[sea_orm(primary_key)]
    pub id: VisualLikeId,

    /// 喜欢的影像ID
    #[sea_orm(unique_key = "visual_like")]
    pub visual_id: VisualId,

    /// 喜欢者ID
    #[sea_orm(unique_key = "visual_like")]
    pub user_id: UserId,

    /// 创建时间
    #[sea_orm(default_expr = "sea_orm::sea_query::Expr::current_timestamp()")]
    pub created_at: DateTime,
}
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

pub struct VisualLikeRecord {
    pub id: VisualLikeId,
    pub visual_id: VisualId,
    pub user_id: UserId,
    pub created_at: DateTime,
}

impl From<Model> for VisualLikeRecord {
    fn from(model: Model) -> Self {
        Self {
            id: model.id,
            visual_id: model.visual_id,
            user_id: model.user_id,
            created_at: model.created_at,
        }
    }
}
