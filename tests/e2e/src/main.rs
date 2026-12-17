use std::error::Error;

use api::{config::ApiConfig, storage::impls::FileStorage, transport::impls::ReqwestTransport};
use clap::Parser;

type ApiClient = api::client::ApiClient<ReqwestTransport, FileStorage>;
mod error;
pub(crate) mod once;
pub(crate) mod test;

#[derive(clap::Parser)]
struct Args {
    #[command(subcommand)]
    command: Option<Cli>,
}

#[derive(clap::Subcommand)]
enum Cli {
    Once,
    Test,
}

#[tokio::main]
async fn main() {
    let cli = Args::parse().command.unwrap_or(Cli::Once);

    if let Err(error) = run(cli).await {
        eprintln!("{:?}", error);
        std::process::exit(1);
    } else {
        std::process::exit(0);
    }
}

async fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    let state = server::init(None).await?.state;

    let client = new_client()?;
    match cli {
        Cli::Once => once::run(&state, &client).await?,
        Cli::Test => test::run(&state, &client).await?,
    }

    Ok(())
}

pub fn new_client() -> Result<ApiClient, Box<dyn Error>> {
    let mut builder = reqwest::Client::builder();
    if let Ok(proxy) = std::env::var("E2E_PROXY") {
        builder = builder.proxy(reqwest::Proxy::all(proxy)?);
    }

    let base_url =
        std::env::var("E2E_BASE_URL").unwrap_or_else(|_| "http://127.0.0.1:7984".to_owned());

    let client = ApiClient::new(
        ApiConfig::new(base_url)?,
        ReqwestTransport::new(builder.build()?),
        FileStorage::new("./tests/run/cred")?,
    );

    Ok(client)
}
