use common_core::contextual::ContextualResult;
use common_core::ext::result::ToOkExt;
use common_core::time::{DateTime, now};
use common_crypto::token_cipher::TokenCipher;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::prelude::*;
use sea_orm::sea_query::{Index, IndexOrder};
use sea_orm::{ActiveModelBehavior, DeriveEntityModel, DeriveRelation, EnumIter};
use serde::{Deserialize, Serialize};
use type_core::visual::VisualFormat;
use type_core::{UserId, VisualId};

use crate::model::visual::VisualView;
use crate::visual_kind::VisualKind;
use crate::visual_token::VisualToken;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, DeriveEntityModel)]
#[sea_orm(table_name = "visual_visual")]
pub struct Model {
    /// 主键ID
    #[sea_orm(primary_key)]
    pub id: VisualId,

    /// 上传者ID
    pub owner_id: UserId,

    /// 文件大小(字节)
    pub size: i64,

    /// 宽度(像素)
    pub width: i32,

    /// 高度(像素)
    pub height: i32,

    /// 类型
    pub kind: VisualKind,

    /// 视频的长度 (照片为0)
    pub duration_ms: i64,

    /// 文件哈希值
    #[sea_orm(unique)]
    pub hash: String,

    /// OSS文件ID
    pub file_id: String,

    /// 文件格式
    pub format: VisualFormat,

    /// 喜欢的总数
    pub like_count: i64,

    /// 评论总数
    pub comment_count: i64,

    #[sea_orm(default_expr = "sea_orm::sea_query::Expr::current_timestamp()")]
    pub updated_at: DateTime,

    #[sea_orm(default_expr = "sea_orm::sea_query::Expr::current_timestamp()")]
    pub created_at: DateTime,
}
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
impl ActiveModelBehavior for ActiveModel {}

async fn init_index(db: &DatabaseConnection) -> ContextualResult<()> {
    let stmt = Index::create()
        .name("idx_visual_created_at_id")
        .table(Entity)
        .col((Column::CreatedAt, IndexOrder::Asc))
        .col((Column::Id, IndexOrder::Desc))
        .if_not_exists()
        .to_owned();

    db.execute(&stmt).await?;
    Ok(())
}

common_db::register_index_init!(INIT_VISUAL_INDEX, init_index);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualRecord {
    pub id: VisualId,
    pub owner_id: UserId,
    pub size: u64,
    pub width: u32,
    pub height: u32,
    pub kind: VisualKind,
    pub duration_ms: u64,
    pub hash: String,
    pub file_id: String,
    pub format: VisualFormat,
    pub like_count: u64,
    pub comment_count: u64,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

impl From<Model> for VisualRecord {
    fn from(value: Model) -> Self {
        Self {
            id: value.id,
            owner_id: value.owner_id,
            size: value.size as u64,
            width: value.width as u32,
            height: value.height as u32,
            duration_ms: value.duration_ms as u64,
            kind: value.kind,
            hash: value.hash,
            file_id: value.file_id,
            format: value.format,
            comment_count: value.comment_count as u64,
            like_count: value.like_count as u64,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

impl VisualView {
    pub fn from_record(
        record: VisualRecord,
        viewer_id: UserId,
        is_liked: bool,
        token_cipher: &TokenCipher,
    ) -> ContextualResult<Self> {
        let tokens = VisualToken::tokens(
            record.kind,
            record.file_id,
            viewer_id,
            token_cipher,
            record.format,
        )?;
        Self {
            id: record.id,
            owner_id: record.owner_id,
            width: record.width,
            height: record.height,
            size: record.size,
            created_at: record.created_at,
            kind: record.kind,
            format: record.format,
            duration_ms: record.duration_ms,
            is_liked,
            tokens,
        }
        .to_ok()
    }
}

pub struct NewVisual {
    pub owner_id: UserId,
    pub size: u64,
    pub width: u32,
    pub height: u32,
    pub kind: VisualKind,
    pub duration_ms: u64,
    pub hash: String,
    pub file_id: String,
    pub format: VisualFormat,
}
impl From<NewVisual> for ActiveModel {
    fn from(val: NewVisual) -> Self {
        ActiveModel {
            owner_id: Set(val.owner_id),
            size: Set(val.size as i64),
            width: Set(val.width as i32),
            height: Set(val.height as i32),
            duration_ms: Set(val.duration_ms as i64),
            kind: Set(val.kind),
            hash: Set(val.hash),
            file_id: Set(val.file_id),
            format: Set(val.format),
            id: NotSet,
            like_count: Set(0),
            comment_count: Set(0),
            updated_at: Set(now()),
            created_at: Set(now()),
        }
    }
}
