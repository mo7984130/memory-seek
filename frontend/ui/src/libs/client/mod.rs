mod transport;
use std::ops::Deref;

use crate::{config::dir, error::AppResult};
use api::{client::ApiClient, config::ApiConfig, storage::impls::FileStorage};
use gpui_kit::{App, Global};
use tokio::sync::mpsc::{self, UnboundedReceiver};
use tracing::error;
pub use transport::TokioRuntimeTransport;

#[derive(Clone)]
pub struct Client {
    api: ApiClient<TokioRuntimeTransport, FileStorage>,
}
impl Global for Client {}
impl Deref for Client {
    type Target = ApiClient<TokioRuntimeTransport, FileStorage>;

    fn deref(&self) -> &Self::Target {
        &self.api
    }
}
impl Client {
    pub fn init(cx: &mut App) -> AppResult<UnboundedReceiver<()>> {
        let client = ApiClient::new(
            ApiConfig::default(),
            TokioRuntimeTransport::default(),
            FileStorage::new(dir::config_dir().join("cred.json"))?,
        );
        let (tx, rx) = mpsc::unbounded_channel();
        client.register_unauth_callback(move || match tx.send(()) {
            Ok(_) => {}
            Err(err) => {
                error!("发送未登录回调失败: {}", err);
            }
        });
        let this = Self { api: client };
        cx.set_global(this);
        Ok(rx)
    }
}
