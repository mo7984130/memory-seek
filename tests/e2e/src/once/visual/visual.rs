use common_core::ext::println_ext::DebugExt;
use server::state::AppState;
use tracing::info;
use type_core::VisualId;

use crate::{ApiClient, error::E2eError};

pub async fn run(_state: &AppState, client: &ApiClient) -> Result<(), E2eError> {
    info!("上传影像");
    client.upload_visual("./tests/run/imgs/1.jpg").await?;

    info!("获取影像信息");
    client.get_visual_info(VisualId(1)).await?.debugln();
    Ok(())
}
