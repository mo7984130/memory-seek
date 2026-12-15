use common_core::contextual::ContextualResult;
use common_core::time::DateTime;
use sea_orm::{prelude::*, sea_query::Index};
use serde::{Deserialize, Serialize};
use type_core::{CollectionId, CollectionVisualId, UserId, VisualId};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "visual_collection_visual")]
pub struct Model {
    /// 主键ID
    #[sea_orm(primary_key)]
    pub id: CollectionVisualId,

    /// 所属收藏夹的ID
    #[sea_orm(unique_key = "collection_visual")]
    pub collection_id: CollectionId,

    /// 收藏的影像ID
    #[sea_orm(unique_key = "collection_visual")]
    pub visual_id: VisualId,

    /// 收藏夹所有者
    pub user_id: UserId,

    /// 创建时间
    #[sea_orm(default_expr = "sea_orm::sea_query::Expr::current_timestamp()")]
    pub created_at: DateTime,
}
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
impl ActiveModelBehavior for ActiveModel {}

async fn init_index(db: &DatabaseConnection) -> ContextualResult<()> {
    // 查询影像时, 按照CollectionId 和 CreatedAt查找
    let stmt = Index::create()
        .name("idx_collection_id_created_at")
        .table(Entity)
        .col(Column::CollectionId)
        .col(Column::CreatedAt)
        .if_not_exists()
        .to_owned();
    db.execute_raw(db.get_database_backend().build(&stmt))
        .await?;

    Ok(())
}
common_db::register_index_init!(INIT_COLLECTION_INDEX, init_index);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CollectionVisualRecord {
    pub id: CollectionVisualId,
    pub collection_id: CollectionId,
    pub visual_id: VisualId,
    pub user_id: UserId,
    pub created_at: DateTime,
}

impl From<Model> for CollectionVisualRecord {
    fn from(model: Model) -> Self {
        Self {
            id: model.id,
            collection_id: model.collection_id,
            visual_id: model.visual_id,
            user_id: model.user_id,
            created_at: model.created_at,
        }
    }
}
