use serde::{Deserialize, Serialize};

#[cfg(feature = "orm")]
use sea_orm::entity::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "orm", derive(EnumIter, DeriveActiveEnum))]
#[cfg_attr(
    feature = "orm",
    sea_orm(rs_type = "String", db_type = "String(StringLen::N(10))")
)]
pub enum VisualKind {
    #[cfg_attr(feature = "orm", sea_orm(string_value = "image"))]
    Image,
    #[cfg_attr(feature = "orm", sea_orm(string_value = "video"))]
    Video,
}
