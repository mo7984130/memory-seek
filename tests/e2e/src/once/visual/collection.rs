use common_core::ext::println_ext::DebugExt;
use server::state::AppState;
use tracing::info;
use type_visual::model::collection::{ChangeCollectionInfoParam, CreateCollectionParam};

use crate::{ApiClient, error::E2eError};

pub async fn run(_state: &AppState, client: &ApiClient) -> Result<(), E2eError> {
    info!("创建收藏夹");
    let name = "collection_1";
    let info = client
        .create_collection(CreateCollectionParam {
            name: name.to_string(),
            description: None,
        })
        .await?;
    assert!(info.name == name);

    info!("获取收藏夹列表");
    let collections = client.get_collection_list().await?;
    collections.debugln();
    assert!(collections.records.len() == 1);
    assert!(info == collections.records[0]);

    info!("修改收藏夹信息");
    let description = "This is a collection";
    let new_info = client
        .change_collection_info(
            info.id,
            ChangeCollectionInfoParam {
                name: None,
                description: Some(Some(description.to_string())),
            },
        )
        .await?;
    let collections = client.get_collection_list().await?;
    collections.debugln();
    assert!(collections.records.len() == 1);
    assert!(new_info == collections.records[0]);
    assert!(new_info.id == info.id);

    info!("删除收藏夹");
    client.delete_collection(info.id).await?;
    let collections = client.get_collection_list().await?;
    collections.debugln();
    assert!(collections.records.len() == 0);

    Ok(())
}
