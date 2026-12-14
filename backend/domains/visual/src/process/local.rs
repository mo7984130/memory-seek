use async_trait::async_trait;
use common_core::contextual::{
    ContextualError, Reason,
    ext::{IntoContextualExt, ResultExt},
};
use futures_util::TryStreamExt;
use type_core::visual::VisualFormat;
use type_visual::visual_token::{ImageTokenType, PREVIEW_WIDTH, THUMBNAIL_WIDTH};

use crate::{
    error::{VisualError, VisualResult},
    process::{VisualDownloadData, VisualProcess},
};

pub struct LocalVisualProcess;

#[async_trait]
impl VisualProcess for LocalVisualProcess {
    async fn process_image(
        &self,
        s3: &s3_client::S3Client,
        file_id: &str,
        kind: type_visual::visual_token::ImageTokenType,
        format: VisualFormat,
    ) -> VisualResult<VisualDownloadData> {
        match kind {
            ImageTokenType::Thumbnail => {
                let webp = image_processor::to_webp(
                    &s3.download(file_id).await.into_contextual()?,
                    image_processor::WebpOptions::square(THUMBNAIL_WIDTH),
                )
                .contextual_error(Reason::ProcessError, "处理图像错误")?;
                Ok(VisualDownloadData::Buffer {
                    bytes: webp.bytes,
                    format,
                })
            }
            ImageTokenType::Preview => {
                let webp = image_processor::to_webp(
                    &s3.download(file_id).await.into_contextual()?,
                    image_processor::WebpOptions::square(PREVIEW_WIDTH),
                )
                .contextual_error(Reason::ProcessError, "处理图像错误")?;
                Ok(VisualDownloadData::Buffer {
                    bytes: webp.bytes,
                    format,
                })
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
