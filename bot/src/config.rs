use std::env;

/// Configuration data for the bot.
pub struct Config {
    /// The Discord bot API token.
    pub discord_api_token: String,
    /// The backend API token.
    pub backend_api_token: String,
    /// The backend API base URL.
    pub backend_api_url: String,
}

impl Config {
    pub fn load() -> Self {
        Self {
            discord_api_token: env::var("DISCORD_API_TOKEN")
                .expect("DISCORD_API_TOKEN is missing."),
            backend_api_token: env::var("BACKEND_API_TOKEN")
                .expect("BACKEND_API_TOKEN is missing."),
            backend_api_url: env::var("BACKEND_API_URL").expect("BACKEND_API_URL is missing."),
        }
    }
}
