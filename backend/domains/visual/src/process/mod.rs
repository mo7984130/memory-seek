use std::pin::Pin;

use crate::{
    error::Result,
    process::{local::LocalVisualProcess, oss::OssVisualProcess},
};
use async_trait::async_trait;
use bytes::Bytes;
use futures_util::Stream;
use serde::{Deserialize, Serialize};

mod local;
mod oss;

pub enum VisualDownloadData {
    Buffer {
        bytes: Bytes,
    },
    Stream {
        stream: Pin<Box<dyn Stream<Item = Result<Bytes>> + Send>>,
    },
}

#[async_trait]
pub trait VisualProcess: Send + Sync + 'static {
    async fn process(
        &self,
        s3: &s3_client::S3Client,
        file_id: &str,
        kind: type_visual::visual_token::VisualTokenKind,
    ) -> Result<VisualDownloadData>;
}

#[derive(Serialize, Deserialize, Clone)]
pub struct VisualProcessConfig {
    // 是否使用OSS作为处理后端
    // 否的话为本地
    oss: bool,
}
impl Default for VisualProcessConfig {
    fn default() -> Self {
        Self { oss: true }
    }
}
impl VisualProcessConfig {
    pub fn backend(&self) -> Box<dyn VisualProcess> {
        if self.oss {
            Box::new(OssVisualProcess)
        } else {
            Box::new(LocalVisualProcess)
        }
    }
}
