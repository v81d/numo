mod api;
mod bot;
mod commands;
mod config;
mod utils;

use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    // RUST_LOG env var:
    // - ERROR
    // - WARN
    // - INFO
    // - DEBUG
    // - TRACE
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or(EnvFilter::new("info")))
        .init();

    let config = config::Config::load();

    if let Err(error) = bot::start(config).await {
        tracing::error!("An error occurred with the bot: {error}");
    }
}
