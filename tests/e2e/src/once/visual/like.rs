use server::state::AppState;
use tracing::info;
use type_core::VisualId;

use crate::{ApiClient, error::E2eError};

pub async fn run(_state: &AppState, client: &ApiClient) -> Result<(), E2eError> {
    info!("喜欢");
    let id = VisualId(1);
    client.like(id).await?;
    let info = client.get_visual_info(id).await?;
    assert!(info.is_liked);

    info!("取消喜欢");
    client.unlike(id).await?;
    let info = client.get_visual_info(id).await?;
    assert!(!info.is_liked);
    Ok(())
}
