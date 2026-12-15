use common_core::{contextual::ContextualResult, ext::result::ToOkExt, time::DateTime};
use common_crypto::token_cipher::TokenCipher;
use sea_orm::{
    ActiveValue::{NotSet, Set},
    DeriveEntityModel,
    prelude::*,
};
use serde::{Deserialize, Serialize};
use type_core::{CollectionId, UserId};

use crate::{model::collection::CollectionView, visual_token::VisualToken};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "visual_collection")]
pub struct Model {
    /// 主键ID
    #[sea_orm(primary_key)]
    pub id: CollectionId,

    /// 所有者
    /// 索引用在 查询用户的收藏夹时
    #[sea_orm(indexed)]
    pub user_id: UserId,

    /// 名称
    #[sea_orm(column_type = "String(StringLen::N(255))")]
    pub name: String,

    /// 描述
    #[sea_orm(column_type = "String(StringLen::N(255))")]
    pub description: Option<String>,

    /// 收藏的影像总数
    pub visual_count: i64,

    /// 封面影像的文件ID
    pub cover_file_id: Option<String>,

    /// 创建时间
    #[sea_orm(default_expr = "sea_orm::sea_query::Expr::current_timestamp()")]
    pub created_at: DateTime,

    /// 更新时间
    #[sea_orm(default_expr = "sea_orm::sea_query::Expr::current_timestamp()")]
    pub updated_at: DateTime,
}
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
impl ActiveModelBehavior for ActiveModel {}

pub struct NewCollection {
    pub user_id: UserId,
    pub name: String,
    pub description: Option<String>,
}
impl From<NewCollection> for ActiveModel {
    fn from(value: NewCollection) -> Self {
        Self {
            id: NotSet,
            user_id: Set(value.user_id),
            name: Set(value.name),
            description: Set(value.description),
            visual_count: Set(0),
            cover_file_id: Set(None),
            created_at: NotSet,
            updated_at: NotSet,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionRecord {
    pub id: CollectionId,
    pub user_id: UserId,
    pub name: String,
    pub description: Option<String>,
    pub visual_count: u64,
    pub cover_file_id: Option<String>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}
impl From<Model> for CollectionRecord {
    fn from(model: Model) -> Self {
        Self {
            id: model.id,
            user_id: model.user_id,
            name: model.name,
            description: model.description,
            visual_count: model.visual_count as u64,
            cover_file_id: model.cover_file_id,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

impl CollectionView {
    pub fn from_record(
        record: CollectionRecord,
        viewer_id: UserId,
        token_cipher: &TokenCipher,
    ) -> ContextualResult<Self> {
        let token = match record.cover_file_id {
            None => None,
            Some(file_id) => {
                Some(VisualToken::image_thumbnail(file_id, viewer_id).encrypt(token_cipher)?)
            }
        };
        Self {
            id: record.id,
            name: record.name,
            description: record.description,
            visual_count: record.visual_count,
            cover_token: token,
            created_at: record.created_at,
        }
        .to_ok()
    }
}
