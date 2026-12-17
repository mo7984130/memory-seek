use std::error::Error;

use clap::Parser;
use common_core::type_registry::FromRegistry;

use crate::state::CliState;

mod command;
mod error;
mod state;

#[tokio::main]
async fn main() {
    println!("{:?}", run().await);
}

async fn run() -> Result<(), Box<dyn Error>> {
    let init_bundle = server::init(None).await?;
    let state = CliState::from_registry(&init_bundle.registry)?;
    command::Command::parse().run(&state).await?;
    Ok(())
}
