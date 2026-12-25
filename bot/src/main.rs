mod api;
mod bot;
mod commands;
mod config;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let config = config::Config::load();

    if let Err(error) = bot::start(config).await {
        eprintln!("Bot error: {error}");
    }
}
