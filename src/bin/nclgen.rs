use std::process::ExitCode;

use clap::Parser;
use tracing_subscriber::{filter::LevelFilter, layer::SubscriberExt, util::SubscriberInitExt};

fn main() -> ExitCode {
    match exec() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:?}");
            ExitCode::FAILURE
        }
    }
}

fn exec() -> anyhow::Result<()> {
    let cli = nclgen::Cli::parse();
    init_tracing(cli.log_level());
    cli.exec()
}

fn init_tracing(log_level: tracing::Level) {
    let fmt = tracing_subscriber::fmt::layer()
        .without_time()
        .with_target(false);
    tracing_subscriber::registry()
        .with(fmt)
        .with(LevelFilter::from_level(log_level))
        .init();
}
