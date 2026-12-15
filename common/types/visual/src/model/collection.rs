use common_core::time::DateTime;
use serde::{Deserialize, Serialize};
use type_core::{CollectionId, cursor::TimeIdCursor, visual::VisualTokenView};
use validator::{Validate, ValidationError};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CollectionView {
    pub id: CollectionId,
    pub name: String,
    pub description: Option<String>,
    pub visual_count: u64,
    pub cover_token: Option<VisualTokenView>,
    pub created_at: DateTime,
}
pub type CollectionIdTimeCursor = TimeIdCursor<CollectionId>;

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct GetCollectionListParam {
    pub cursor: Option<CollectionIdTimeCursor>,
    #[validate(range(min = 1, max = 1024, message = "获取列表长度在 1 到 1024符"))]
    pub size: Option<u64>,
}
pub const DEFAULT_COLLECTION_LIST_SIZE: u64 = 64;

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct CreateCollectionParam {
    #[validate(length(min = 1, max = 32, message = "收藏夹名描述在 1 到 32 个字符"))]
    pub name: String,
    #[validate(length(min = 1, max = 128, message = "收藏夹描述在 1 到 128 个字符"))]
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct ChangeCollectionInfoParam {
    #[validate(length(min = 1, max = 32, message = "收藏夹名描述在 1 到 32 个字符"))]
    pub name: Option<String>,
    #[validate(custom(function = "validate_description"))]
    pub description: Option<Option<String>>,
}
fn validate_description(value: &str) -> Result<(), ValidationError> {
    if !(1..=128).contains(&value.chars().count()) {
        return Err(ValidationError::new("description_length"));
    }

    Ok(())
}
