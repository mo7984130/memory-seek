use async_trait::async_trait;
use common_core::contextual::{ContextualError, ext::IntoContextualExt};
use futures_util::TryStreamExt;
use type_visual::visual_token::ImageTokenType;

use crate::{error::VisualError, process::VisualProcess};

pub struct LocalVisualProcess;

#[async_trait]
impl VisualProcess for LocalVisualProcess {
    async fn process(
        &self,
        s3: &s3_client::S3Client,
        file_id: &str,
        kind: type_visual::visual_token::VisualTokenKind,
    ) -> crate::error::Result<super::VisualDownloadData> {
        match kind {
            type_visual::visual_token::VisualTokenKind::Image(image_kind) => {
                // 原图流式传输
                // 缩略 和 预览图 直接返回
                match image_kind {
                    ImageTokenType::Thumbnail | ImageTokenType::Preview => {
                        let bytes = s3.download(file_id).await.into_contextual()?;
                        Ok(super::VisualDownloadData::Buffer { bytes })
                    }
                    ImageTokenType::Original => {
                        let stream = s3
                            .get_download_stream(file_id)
                            .await
                            .into_contextual()?
                            .response
                            .bytes_stream()
                            .map_err(|err| {
                                VisualError::from(ContextualError::error(
                                    common_core::contextual::Reason::NetworkError,
                                    "网络错误",
                                    err,
                                ))
                            });
                        Ok(super::VisualDownloadData::Stream {
                            stream: Box::pin(stream),
                        })
                    }
                }
            }
            type_visual::visual_token::VisualTokenKind::Video(_video_kind) => {
                todo!()
            }
        }
    }
}
