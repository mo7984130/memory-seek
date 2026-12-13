use std::path::PathBuf;

use common_core::ext::println_ext::DebugExt;
use server::state::AppState;
use tracing::info;
use type_core::VisualId;
use type_visual::model::visual::ExistsByHashesParam;

use crate::{ApiClient, error::E2eError};

pub async fn run(_state: &AppState, client: &ApiClient) -> Result<(), E2eError> {
    let img_dir = PathBuf::from("./tests/run/imgs");
    info!("上传影像");
    client.upload_visual(img_dir.join("1.jpg")).await?;
    client.upload_visual(img_dir.join("2.jpg")).await?;
    client.upload_visual(img_dir.join("1.mp4")).await?;
    client.upload_visual(img_dir.join("2.MOV")).await?;

    info!("获取影像信息");
    let info = client.get_visual_info(VisualId(1)).await?;

    info!("检查Hash");
    let hash = ApiClient::hash(&std::fs::read(img_dir.join("1.jpg"))?);
    assert!(
        client
            .exists_by_hashes(ExistsByHashesParam { hashes: vec![hash] })
            .await?
            .pop()
            .unwrap()
    );

    info!("获取影像列表");
    let visuals = client.get_visual_list().await?;
    assert!(visuals.records.contains(&info));
    visuals.debugln();

    info!("下载影像");
    client.download(&info.tokens.thumbnail).await?;
    client.download(&info.tokens.preview).await?;
    let original = client
        .download(&info.tokens.original)
        .await?
        .collect()
        .await?;
    assert!(original == std::fs::read(img_dir.join("1.jpg"))?);

    Ok(())
}
