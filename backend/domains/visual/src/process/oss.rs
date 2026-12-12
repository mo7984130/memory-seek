use async_trait::async_trait;
use common_core::contextual::{ContextualError, ext::IntoContextualExt};
use futures_util::TryStreamExt;
use type_visual::visual_token::{
    ImageTokenType, PREVIEW_WEBP_QUALITY, PREVIEW_WIDTH, THUMBNAIL_WEBP_QUALITY, THUMBNAIL_WIDTH,
    VideoTokenType,
};

use crate::{error::VisualError, process::VisualProcess, service::transcode::TranscodeDerivative};

pub struct OssVisualProcess;

#[async_trait]
impl VisualProcess for OssVisualProcess {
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
                    ImageTokenType::Thumbnail => {
                        let param = format!(
                            "image/resize,w_{}/auto-orient,1/format,webp/quality,Q_{}",
                            THUMBNAIL_WIDTH, THUMBNAIL_WEBP_QUALITY
                        );
                        let bytes = s3
                            .download_with_process(file_id, param)
                            .await
                            .into_contextual()?;
                        Ok(super::VisualDownloadData::Buffer { bytes })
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
            type_visual::visual_token::VisualTokenKind::Video(video_kind) => match video_kind {
                VideoTokenType::Thumbnail => {
                    let bytes = s3
                        .download(&format!(
                            "{}/{}.mp4",
                            file_id,
                            TranscodeDerivative::Thumbnail.as_str()
                        ))
                        .await
                        .into_contextual()?;
                    Ok(super::VisualDownloadData::Buffer { bytes })
                }
                VideoTokenType::Preview => {
                    let bytes = s3
                        .download(&format!(
                            "{}/{}.mp4",
                            file_id,
                            TranscodeDerivative::Preview.as_str()
                        ))
                        .await
                        .into_contextual()?;
                    Ok(super::VisualDownloadData::Buffer { bytes })
                }
                VideoTokenType::Original => {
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
            },
        }
    }
}
