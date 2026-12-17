use server::state::AppState;

use crate::{ApiClient, error::E2eError};

mod collection;
mod like;
#[allow(clippy::module_inception)]
pub mod visual;

pub async fn run(state: &AppState, client: &ApiClient) -> Result<(), E2eError> {
    visual::run(state, client).await?;
    like::run(state, client).await?;
    collection::run(state, client).await?;
    Ok(())
}
