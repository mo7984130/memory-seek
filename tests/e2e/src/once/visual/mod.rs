use server::state::AppState;

use crate::{ApiClient, error::E2eError};

mod like;
#[allow(clippy::module_inception)]
mod visual;

pub async fn run(state: &AppState, client: &ApiClient) -> Result<(), E2eError> {
    visual::run(state, client).await?;
    like::run(state, client).await?;
    Ok(())
}
