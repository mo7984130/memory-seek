use crate::{command::visual::visual::UploadParam, error::CliError, state::CliState};
use clap::Subcommand;

mod visual;

#[derive(Subcommand)]
pub enum VisualCommand {
    Upload(UploadParam),
}

impl VisualCommand {
    pub async fn exec(self, state: &CliState) -> Result<(), CliError> {
        match self {
            Self::Upload(arg) => arg.exec(state).await,
        }
    }
}
