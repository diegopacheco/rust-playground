use apache_iggy_poc::broker::{self, IggyPublisher, IggySource};
use apache_iggy_poc::config::{Command, Config, USAGE};
use apache_iggy_poc::{order, service, telemetry};
use iggy::prelude::Client;
use std::error::Error;
use std::process::ExitCode;
use tracing::Instrument;

#[tokio::main]
async fn main() -> ExitCode {
    telemetry::init();
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "command failed");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn Error>> {
    match Command::parse(std::env::args().skip(1))? {
        Command::Produce { count } => {
            produce(count)
                .instrument(telemetry::role_span("producer"))
                .await
        }
        Command::Consume { worker } => consume().instrument(telemetry::role_span(&worker)).await,
        Command::Help => {
            println!("{USAGE}");
            Ok(())
        }
    }
}

async fn produce(count: u64) -> Result<(), Box<dyn Error>> {
    let config = Config::from_env()?;
    let client = broker::connect(&config).await?;
    let publisher = IggyPublisher::open(&client, &config).await?;
    let sent = service::produce(&publisher, order::generate(count)).await?;
    tracing::info!(sent, "producer finished");
    client.shutdown().await?;
    Ok(())
}

async fn consume() -> Result<(), Box<dyn Error>> {
    let config = Config::from_env()?;
    let client = broker::connect(&config).await?;
    let mut source = IggySource::join(&client, &config).await?;
    let outcome = service::consume(&mut source).await;
    source.leave().await?;
    client.shutdown().await?;
    let ledger = outcome?;
    tracing::info!(
        ledger.orders,
        ledger.rejected,
        totals = ?ledger.cents_by_customer,
        "consumer finished"
    );
    Ok(())
}
