use clap::Args;
use common_core::contextual::{ContextualError, ext::IntoContextualExt};
use futures_util::TryStreamExt;
use tokio_util::io::ReaderStream;
use type_core::UserId;
use visual::error::VisualError;

use crate::{error::CliError, state::CliState};

#[derive(Args)]
pub struct UploadParam {
    path: String,
}
impl UploadParam {
    pub async fn exec(self, state: &CliState) -> Result<(), CliError> {
        let file = tokio::fs::File::open(self.path).await.into_contextual()?;
        let stream = ReaderStream::new(file)
            .map_err(|err| VisualError::Internal(ContextualError::from(err)));

        visual::service::visual::upload_visual(&state.visual_state, UserId(1), stream).await?;
        Ok(())
    }
}
