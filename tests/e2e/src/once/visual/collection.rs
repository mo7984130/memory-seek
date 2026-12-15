use common_core::ext::println_ext::DebugExt;
use server::state::AppState;
use tracing::info;
use type_core::VisualId;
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
    assert!(collections.records.is_empty());

    info!("批量删除收藏夹");
    let info1 = client
        .create_collection(CreateCollectionParam {
            name: name.to_string(),
            description: None,
        })
        .await?;
    let info2 = client
        .create_collection(CreateCollectionParam {
            name: name.to_string(),
            description: None,
        })
        .await?;
    let list = client.get_collection_list().await?;
    list.debugln();
    assert!(list.records.len() == 2);
    client.delete_collections(vec![info1.id, info2.id]).await?;
    let list = client.get_collection_list().await?;
    list.debugln();
    assert!(list.records.is_empty());

    let collection_info = client
        .create_collection(CreateCollectionParam {
            name: name.to_string(),
            description: None,
        })
        .await?;
    info!("添加影像 和 批量添加影像");
    client
        .add_visual_to_collection(collection_info.id, VisualId(5))
        .await?;
    let list = client
        .get_collection_visual_list(collection_info.id)
        .await?;
    list.debugln();
    assert!(list.records.len() == 1);
    let collection_info_1 = client.get_collection_list().await?.records.pop().unwrap();
    assert!(collection_info_1.cover_token.is_some());
    client
        .add_visuals_to_collection(collection_info.id, vec![VisualId(6), VisualId(7)])
        .await?;
    let list = client
        .get_collection_visual_list(collection_info.id)
        .await?;
    list.debugln();
    let collection_info_2 = client.get_collection_list().await?.records.pop().unwrap();
    assert!(collection_info_1.cover_token != collection_info_2.cover_token);
    assert!(list.records.len() == 3);

    info!("删除影像 和 批量删除影像");
    client
        .remove_visual_to_collection(collection_info.id, VisualId(5))
        .await?;
    let list = client
        .get_collection_visual_list(collection_info.id)
        .await?;
    list.debugln();

    assert!(list.records.len() == 2);
    let collection_info_1 = client.get_collection_list().await?.records.pop().unwrap();
    assert!(collection_info_1.cover_token.is_some());
    client
        .remove_visuals_to_collection(collection_info.id, vec![VisualId(6), VisualId(7)])
        .await?;
    let list = client
        .get_collection_visual_list(collection_info.id)
        .await?;
    list.debugln();
    assert!(list.records.is_empty());
    let collection_info_1 = client.get_collection_list().await?.records.pop().unwrap();
    assert!(collection_info_1.cover_token.is_none());

    client
        .add_visual_to_collection(collection_info.id, VisualId(5))
        .await?;

    Ok(())
}
