use std::{
    collections::{HashMap, VecDeque},
    fs,
    hash::Hasher,
    path::PathBuf,
    sync::Arc,
};

use bytes::Bytes;
use gpui_kit::{App, BackgroundExecutor, Context, Image, ImageFormat};
use tracing::error;
use type_core::visual::VisualTokenView;

use crate::{config::dir::cache_dir, error::AppError, libs::client::Client};

const MAX_INFLIGHT: usize = 8;
const MAX_THUMBNAIL: usize = 1024;
const MAX_PREVIEW: usize = 8;

pub enum CacheState {
    Ready(Arc<Image>),
    Loading,
    Failed,
    Idle,
}

#[derive(Debug, Clone, Copy)]
pub enum CacheClass {
    THUMBNAIL,
    PREVIEW,
}

pub struct ImageCache {
    client: Client,

    thumbnail_ready: HashMap<VisualTokenView, Arc<Image>>,
    thumbnail_recent: VecDeque<VisualTokenView>,
    preview_ready: HashMap<VisualTokenView, Arc<Image>>,
    preview_recent: VecDeque<VisualTokenView>,

    inflight: HashMap<VisualTokenView, CacheClass>,
    queued: VecDeque<(VisualTokenView, CacheClass)>,
    failed: HashMap<VisualTokenView, CacheClass>,
}

impl ImageCache {
    pub fn new(cx: &mut App) -> Self {
        let client = cx.global::<Client>().clone();

        Self {
            client,

            thumbnail_ready: HashMap::new(),
            thumbnail_recent: VecDeque::new(),
            preview_ready: HashMap::new(),
            preview_recent: VecDeque::new(),

            inflight: HashMap::new(),
            queued: VecDeque::new(),
            failed: HashMap::new(),
        }
    }

    pub fn get(&self, token: &VisualTokenView) -> CacheState {
        if let Some(image) = self
            .thumbnail_ready
            .get(token)
            .or_else(|| self.preview_ready.get(token))
        {
            return CacheState::Ready(image.clone());
        };

        if self.failed.contains_key(token) {
            return CacheState::Failed;
        };

        if self.inflight.contains_key(token) || self.is_queued(token) {
            return CacheState::Loading;
        };

        CacheState::Idle
    }

    fn is_queued(&self, token: &VisualTokenView) -> bool {
        self.queued.iter().any(|(queued, _)| queued == token)
    }

    pub fn request(&mut self, token: VisualTokenView, class: CacheClass, cx: &mut Context<Self>) {
        let known = {
            let ready = match class {
                CacheClass::THUMBNAIL => self.thumbnail_ready.contains_key(&token),
                CacheClass::PREVIEW => self.preview_ready.contains_key(&token),
            };
            ready
                || self.inflight.contains_key(&token)
                || self.is_queued(&token)
                || self.failed.contains_key(&token)
        };
        if known {
            return;
        }

        if self.inflight.len() >= MAX_INFLIGHT {
            match class {
                CacheClass::PREVIEW => self.queued.push_front((token, class)),
                CacheClass::THUMBNAIL => self.queued.push_back((token, class)),
            }
            cx.notify();
            return;
        }

        self.start(token, class, cx);
    }

    fn start(&mut self, token: VisualTokenView, class: CacheClass, cx: &mut Context<Self>) {
        self.inflight.insert(token.clone(), class);
        cx.notify();

        let client = self.client.clone();
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            let outcome = Self::load(&client, &token, &executor).await;

            let _ = this.update(cx, |this, cx| this.finish(token, class, outcome, cx));
        })
        .detach();
    }

    async fn load(
        client: &Client,
        token: &VisualTokenView,
        executor: &BackgroundExecutor,
    ) -> Result<Arc<Image>, AppError> {
        let path = Self::cache_path(token);

        let bytes = match Self::read(&path, executor).await {
            Some(bytes) => bytes,
            None => {
                let bytes = Self::fetch(client, token).await?;
                Self::write(path, bytes.clone(), executor).await;
                bytes
            }
        };

        Ok(Arc::new(Image::from_bytes(
            ImageFormat::from_mime_type(token.format().mime_type())
                .ok_or(AppError::UnsupportVisualFormat(token.format()))?,
            bytes.into(),
        )))
    }

    fn cache_path(token: &VisualTokenView) -> PathBuf {
        let mut hasher = std::hash::DefaultHasher::new();
        hasher.write(&token.as_bytes());
        cache_dir()
            .join("images")
            .join(format!("{:016x}", hasher.finish()))
    }

    async fn read(path: impl Into<PathBuf>, executor: &BackgroundExecutor) -> Option<Bytes> {
        let path = path.into();
        executor
            .spawn(async move { fs::read(path).map(Bytes::from).ok() })
            .await
    }

    async fn fetch(client: &Client, token: &VisualTokenView) -> Result<Bytes, AppError> {
        Ok(client.download(token).await?.collect().await?)
    }

    async fn write(file_path: PathBuf, bytes: Bytes, executor: &BackgroundExecutor) {
        let result = executor
            .spawn(async move { fs::write(file_path, bytes) })
            .await;

        if let Err(e) = result {
            error!("图片缓存写入失败: {e}")
        }
    }

    fn finish(
        &mut self,
        token: VisualTokenView,
        class: CacheClass,
        outcome: Result<Arc<Image>, AppError>,
        cx: &mut Context<Self>,
    ) {
        self.inflight.remove(&token);

        match outcome {
            Ok(image) => {
                self.failed.remove(&token);
                self.insert(token, class, image);
            }
            Err(e) => {
                self.failed.insert(token, class);
                error!("图片加载失败: {e}")
            }
        }

        self.drain(cx);
        cx.notify();
    }

    fn insert(&mut self, token: VisualTokenView, class: CacheClass, image: Arc<Image>) {
        match class {
            CacheClass::THUMBNAIL => {
                if self.thumbnail_ready.insert(token.clone(), image).is_none() {
                    self.thumbnail_recent.push_back(token);
                }

                while self.thumbnail_recent.len() > MAX_THUMBNAIL {
                    if let Some(token) = self.thumbnail_recent.pop_front() {
                        self.thumbnail_ready.remove(&token);
                    }
                }
            }
            CacheClass::PREVIEW => {
                if self.preview_ready.insert(token.clone(), image).is_none() {
                    self.preview_recent.push_back(token);
                }

                while self.preview_recent.len() > MAX_PREVIEW {
                    if let Some(token) = self.preview_recent.pop_front() {
                        self.preview_ready.remove(&token);
                    }
                }
            }
        };
    }

    fn drain(&mut self, cx: &mut Context<Self>) {
        while self.inflight.len() < MAX_INFLIGHT {
            let Some((token, class)) = self.queued.pop_front() else {
                break;
            };

            self.start(token, class, cx);
        }
    }
}
