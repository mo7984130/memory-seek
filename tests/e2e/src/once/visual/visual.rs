use common_core::ext::println_ext::DebugExt;
use server::state::AppState;
use tracing::info;
use type_core::VisualId;
use type_visual::model::visual::ExistsByHashesParam;

use crate::{ApiClient, error::E2eError};

pub async fn run(_state: &AppState, client: &ApiClient) -> Result<(), E2eError> {
    let img_path = "./tests/run/imgs/1.jpg";
    info!("上传影像");
    client.upload_visual(&img_path).await?;

    info!("获取影像信息");
    let info = client.get_visual_info(VisualId(1)).await?;

    info!("检查Hash");
    let hash = ApiClient::hash(&std::fs::read(img_path)?);
    assert!(
        client
            .exists_by_hashes(ExistsByHashesParam { hashes: vec![hash] })
            .await?
            .pop()
            .unwrap()
    );

    info!("获取影像列表");
    let visuals = client.get_visual_list().await?;
    assert_eq!(visuals[0], info);
    visuals.debugln();

    info!("下载影像");
    client.download(info.tokens.thumbnail).await?;
    client.download(info.tokens.preview).await?;
    let original = client
        .download(info.tokens.original)
        .await?
        .collect()
        .await?;
    assert!(original == std::fs::read(img_path)?);

    Ok(())
}
