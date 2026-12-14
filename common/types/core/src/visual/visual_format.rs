use serde::{Deserialize, Serialize};

#[cfg(feature = "orm")]
use sea_orm::entity::prelude::*;

/// 视觉文件格式。
///
/// 数据库中以字符串存储（`jpg` / `webp` / `mp4` ...），
/// 同时提供文件后缀与 MIME 类型。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "orm", derive(EnumIter, DeriveActiveEnum))]
#[cfg_attr(
    feature = "orm",
    sea_orm(rs_type = "String", db_type = "String(StringLen::N(8))")
)]
pub enum VisualFormat {
    /// JPEG，数据库/JSON 中存为 `jpg`
    #[serde(rename = "jpg")]
    #[cfg_attr(feature = "orm", sea_orm(string_value = "jpg"))]
    Jpeg,

    #[cfg_attr(feature = "orm", sea_orm(string_value = "png"))]
    Png,

    #[cfg_attr(feature = "orm", sea_orm(string_value = "webp"))]
    Webp,

    #[cfg_attr(feature = "orm", sea_orm(string_value = "mp4"))]
    Mp4,

    #[cfg_attr(feature = "orm", sea_orm(string_value = "mov"))]
    Mov,

    #[cfg_attr(feature = "orm", sea_orm(string_value = "webm"))]
    Webm,

    #[cfg_attr(feature = "orm", sea_orm(string_value = "mkv"))]
    Mkv,
}

impl VisualFormat {
    /// 文件后缀，不含点。
    pub const fn ext(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Mp4 => "mp4",
            Self::Mov => "mov",
            Self::Webm => "webm",
            Self::Mkv => "mkv",
        }
    }

    /// MIME 类型。
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
            Self::Mp4 => "video/mp4",
            Self::Mov => "video/quicktime",
            Self::Webm => "video/webm",
            Self::Mkv => "video/x-matroska",
        }
    }

    pub const fn is_image(self) -> bool {
        matches!(self, Self::Jpeg | Self::Png | Self::Webp)
    }

    pub const fn is_video(self) -> bool {
        !self.is_image()
    }
}

impl std::fmt::Display for VisualFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.ext())
    }
}
