mod admin;
mod visual;

use clap::Parser;

use crate::{
    command::{admin::AdminCommand, visual::VisualCommand},
    error::CliError,
    state::CliState,
};

#[derive(Parser)]
pub enum Command {
    Admin {
        #[command(subcommand)]
        action: AdminCommand,
    },
    Visual {
        #[command(subcommand)]
        action: VisualCommand,
    },
}

impl Command {
    pub async fn run(self, state: &CliState) -> Result<(), CliError> {
        match self {
            Self::Admin { action } => action.exec(state).await?,
            Self::Visual { action } => action.exec(state).await?,
        }
        Ok(())
    }
}
