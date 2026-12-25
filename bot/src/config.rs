use std::env;

/// Configuration data for the bot.
pub struct Config {
    /// The Discord bot API token.
    pub discord_api_token: String,
    /// The backend API token.
    pub backend_api_token: String,
}

impl Config {
    pub fn load() -> Self {
        let discord_api_token = env::var("DISCORD_API_TOKEN")
            .expect("DISCORD_API_TOKEN is missing from the environment.");
        let backend_api_token = env::var("BACKEND_API_TOKEN")
            .expect("BACKEND_API_TOKEN is missing from the environment.");
        Self {
            discord_api_token,
            backend_api_token,
        }
    }
}
