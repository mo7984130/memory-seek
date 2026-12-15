use common_core::contextual::ContextualError;
use type_core::{CollectionId, VisualId};

#[derive(Debug, thiserror::Error)]
pub enum VisualError {
    #[error("内部错误")]
    Internal(#[from] ContextualError),

    #[error("影像不存在: {0}")]
    VisualNotExist(VisualId),

    #[error("上传服务繁忙, 稍后再试")]
    UploadBusy,

    #[error("不支持的文件类型")]
    UnsupportedMeidaType,

    #[error("文件过大")]
    FileTooLarge,

    #[error("文件为空")]
    FileEmpty,

    #[error("文件效验错误: {0}")]
    MediaValidateFail(String),

    #[error("影像已经存在, ID为 {0}")]
    VisualExist(VisualId),

    #[error("还没有喜欢该影像")]
    NotReadyLike(VisualId),

    #[error("已经喜欢该影像了")]
    AlreadyLike(VisualId),

    #[error("该影像不属于你")]
    NotBelong(VisualId),

    #[error("未找到该收藏夹")]
    CollectionNotFound(CollectionId),

    #[error("非法的VisualToken")]
    BadVisualTokenStr,
}

pub type VisualResult<T> = std::result::Result<T, VisualError>;
