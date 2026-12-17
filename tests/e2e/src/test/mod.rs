use common_core::ext::println_ext::DebugExt;
use server::state::AppState;
use type_core::VisualId;
use type_visual::model::collection::CreateCollectionParam;

use crate::{
    ApiClient,
    error::E2eError,
    once::{
        auth::login_user,
        visual::visual::{clean_visual, upload_visual},
    },
};

pub async fn run(state: &AppState, _client: &ApiClient) -> Result<(), E2eError> {
    let client1 = login_user(state, "Test1234-1").await?;
    let client2 = login_user(state, "Test1234-2").await?;

    clean_visual(&client1).await?;
    let (_, visuals) = upload_visual(&client1).await?;

    let collection1 = client1
        .create_collection(CreateCollectionParam {
            name: "User1s Collection".to_string(),
            description: None,
        })
        .await?;
    let collection2 = client2
        .create_collection(CreateCollectionParam {
            name: "User2s Collection".to_string(),
            description: None,
        })
        .await?;
    client1
        .add_visuals_to_collection(
            collection1.id,
            vec![visuals[0].id, visuals[1].id, VisualId(999)],
        )
        .await?;
    client2
        .get_collection_visual_list(collection2.id)
        .await?
        .debugln();

    Ok(())
}
