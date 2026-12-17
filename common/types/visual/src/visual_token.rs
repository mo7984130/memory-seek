use std::sync::Arc;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use common_core::{
    contextual::{ContextualResult, Reason, ext::ResultExt},
    ext::result::ToOkExt,
};
use common_crypto::token_cipher::TokenCipher;
use serde::{Deserialize, Serialize};
use type_core::{
    UserId,
    visual::{VisualFormat, VisualTokenView},
};

use crate::{model::visual::VisualTokens, visual_kind::VisualKind};

pub const THUMBNAIL_WIDTH: u32 = 300;
pub const THUMBNAIL_WEBP_QUALITY: u8 = 75;

pub const PREVIEW_WIDTH: u32 = 1920;
pub const PREVIEW_WEBP_QUALITY: u8 = 80;

#[derive(Serialize, Deserialize, Clone, Copy)]
pub enum ImageTokenType {
    Thumbnail,
    Preview,
    Original,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub enum VideoTokenType {
    Thumbnail,
    Preview,
    Original,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub enum VisualTokenKind {
    Image(ImageTokenType),
    Video(VideoTokenType),
}

#[derive(Serialize, Deserialize)]
pub struct VisualToken {
    pub file_id: Arc<str>,
    pub kind: VisualTokenKind,
    pub viewer_id: UserId,
    pub format: VisualFormat,
}

impl VisualToken {
    pub fn encrypt(self, token_cipher: &TokenCipher) -> ContextualResult<VisualTokenView> {
        let bytes =
            postcard::to_allocvec(&self).contextual_error(Reason::EncryptFail, "加密错误")?;
        let visual_token = token_cipher.encrypt(&bytes)?;
        VisualTokenView::new(URL_SAFE_NO_PAD.encode(visual_token), self.format).to_ok()
    }

    /// 解密外部不可信令牌；任何失败都返回 None
    pub fn decrypt(token_cipher: &TokenCipher, token_str: &str) -> Option<VisualToken> {
        let encrypted_str = URL_SAFE_NO_PAD.decode(token_str).ok()?;
        let bytes = token_cipher.decrypt(&encrypted_str)?;
        postcard::from_bytes(&bytes).ok()
    }

    #[inline]
    pub fn image_thumbnail(file_id: impl Into<Arc<str>>, viewer_id: UserId) -> VisualToken {
        Self {
            file_id: file_id.into(),
            kind: VisualTokenKind::Image(ImageTokenType::Thumbnail),
            viewer_id,
            format: VisualFormat::Webp,
        }
    }

    #[inline]
    pub fn image_preview(file_id: impl Into<Arc<str>>, viewer_id: UserId) -> VisualToken {
        Self {
            file_id: file_id.into(),
            kind: VisualTokenKind::Image(ImageTokenType::Preview),
            viewer_id,
            format: VisualFormat::Webp,
        }
    }

    #[inline]
    pub fn image_original(
        file_id: impl Into<Arc<str>>,
        viewer_id: UserId,
        format: VisualFormat,
    ) -> VisualToken {
        Self {
            file_id: file_id.into(),
            kind: VisualTokenKind::Image(ImageTokenType::Original),
            viewer_id,
            format,
        }
    }

    #[inline]
    pub fn image_tokens(
        file_id: impl Into<Arc<str>>,
        viewer_id: UserId,
        token_cipher: &TokenCipher,
        format: VisualFormat,
    ) -> ContextualResult<VisualTokens> {
        let file_id = file_id.into();
        VisualTokens {
            thumbnail: Self::image_thumbnail(file_id.clone(), viewer_id).encrypt(token_cipher)?,
            preview: Self::image_preview(file_id.clone(), viewer_id).encrypt(token_cipher)?,
            original: Self::image_original(file_id, viewer_id, format).encrypt(token_cipher)?,
        }
        .to_ok()
    }

    #[inline]
    pub fn video_thumbnail(file_id: impl Into<Arc<str>>, viewer_id: UserId) -> VisualToken {
        Self {
            file_id: file_id.into(),
            kind: VisualTokenKind::Video(VideoTokenType::Thumbnail),
            viewer_id,
            format: VisualFormat::Mp4,
        }
    }

    #[inline]
    pub fn video_preview(file_id: impl Into<Arc<str>>, viewer_id: UserId) -> VisualToken {
        Self {
            file_id: file_id.into(),
            kind: VisualTokenKind::Video(VideoTokenType::Preview),
            viewer_id,
            format: VisualFormat::Mp4,
        }
    }

    #[inline]
    pub fn video_original(
        file_id: impl Into<Arc<str>>,
        viewer_id: UserId,
        format: VisualFormat,
    ) -> VisualToken {
        Self {
            file_id: file_id.into(),
            kind: VisualTokenKind::Video(VideoTokenType::Original),
            viewer_id,
            format,
        }
    }

    #[inline]
    pub fn video_tokens(
        file_id: impl Into<Arc<str>>,
        viewer_id: UserId,
        token_cipher: &TokenCipher,
        format: VisualFormat,
    ) -> ContextualResult<VisualTokens> {
        let file_id = file_id.into();
        VisualTokens {
            thumbnail: Self::video_thumbnail(file_id.clone(), viewer_id).encrypt(token_cipher)?,
            preview: Self::video_preview(file_id.clone(), viewer_id).encrypt(token_cipher)?,
            original: Self::video_original(file_id, viewer_id, format).encrypt(token_cipher)?,
        }
        .to_ok()
    }

    pub fn tokens(
        kind: VisualKind,
        file_id: String,
        viewer_id: UserId,
        token_cipher: &TokenCipher,
        format: VisualFormat,
    ) -> ContextualResult<VisualTokens> {
        match kind {
            VisualKind::Image => Self::image_tokens(file_id, viewer_id, token_cipher, format),
            VisualKind::Video => Self::video_tokens(file_id, viewer_id, token_cipher, format),
        }
    }
}
