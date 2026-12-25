mod api;
mod bot;
mod config;
mod events;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let config = config::Config::load();

    if let Err(error) = bot::start(config).await {
        eprintln!("Bot error: {error}");
    }
}
