use std::path::PathBuf;

use common_core::ext::println_ext::DebugExt;
use server::state::AppState;
use tracing::info;
use type_core::VisualId;
use type_visual::model::visual::{ExistsByHashesParam, VisualView};

use crate::{ApiClient, error::E2eError};

pub async fn run(_state: &AppState, client: &ApiClient) -> Result<(), E2eError> {
    info!("获取影像信息");
    let (img_dir, _visuals) = upload_visual(client).await?;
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
    assert!(visuals.records.len() == 4);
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

    info!("删除影像");
    client.delete_visual(VisualId(2)).await?;
    client.delete_visual(VisualId(3)).await?;
    client.delete_visual(VisualId(4)).await?;

    let visuals = client.get_visual_list().await?;
    assert!(visuals.records.len() == 1);

    // 重新上传, 给后续使用
    client.upload_visual(img_dir.join("2.jpg")).await?;
    client.upload_visual(img_dir.join("1.mp4")).await?;
    client.upload_visual(img_dir.join("2.MOV")).await?;

    Ok(())
}

pub async fn upload_visual(client: &ApiClient) -> Result<(PathBuf, Vec<VisualView>), E2eError> {
    let img_dir = PathBuf::from("./tests/run/imgs");
    info!("上传影像");
    let visual1 = client.upload_visual(img_dir.join("1.jpg")).await?;
    let visual2 = client.upload_visual(img_dir.join("2.jpg")).await?;
    let visual3 = client.upload_visual(img_dir.join("1.mp4")).await?;
    let visual4 = client.upload_visual(img_dir.join("2.MOV")).await?;
    Ok((img_dir, vec![visual1, visual2, visual3, visual4]))
}

pub async fn clean_visual(client: &ApiClient) -> Result<(), E2eError> {
    let list = client.get_visual_list().await?;
    for visual in list.records {
        client.delete_visual(visual.id).await?;
    }
    Ok(())
}
