use async_trait::async_trait;
use common_core::contextual::{ContextualError, ext::IntoContextualExt};
use futures_util::TryStreamExt;
use type_core::visual::VisualFormat;
use type_visual::visual_token::{
    ImageTokenType, PREVIEW_WEBP_QUALITY, PREVIEW_WIDTH, THUMBNAIL_WEBP_QUALITY, THUMBNAIL_WIDTH,
};

use crate::{
    error::VisualError,
    process::{VisualDownloadData, VisualProcess},
};

pub struct OssVisualProcess;

#[async_trait]
impl VisualProcess for OssVisualProcess {
    async fn process_image(
        &self,
        s3: &s3_client::S3Client,
        file_id: &str,
        kind: type_visual::visual_token::ImageTokenType,
        format: VisualFormat,
    ) -> crate::error::VisualResult<super::VisualDownloadData> {
        match kind {
            ImageTokenType::Thumbnail => {
                let param = format!(
                    "image/resize,w_{}/auto-orient,1/format,webp/quality,Q_{}",
                    THUMBNAIL_WIDTH, THUMBNAIL_WEBP_QUALITY
                );
                let bytes = s3
                    .download_with_process(file_id, param)
                    .await
                    .into_contextual()?;
                Ok(VisualDownloadData::Buffer { bytes, format })
            }
            ImageTokenType::Preview => {
                let param = format!(
                    "image/resize,w_{}/auto-orient,1/format,webp/quality,Q_{}",
                    PREVIEW_WIDTH, PREVIEW_WEBP_QUALITY
                );
                let bytes = s3
                    .download_with_process(file_id, param)
                    .await
                    .into_contextual()?;
                Ok(VisualDownloadData::Buffer { bytes, format })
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
                Ok(VisualDownloadData::Stream {
                    stream: Box::pin(stream),
                    format,
                })
            }
        }
    }
}
