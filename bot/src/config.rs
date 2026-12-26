use std::env;

/// Configuration data for the bot.
pub struct Config {
    /// The Discord bot API token.
    pub discord_api_token: String,
    /// The platform API base URL.
    pub platform_api_base_url: String,
    /// The platform API token.
    pub platform_api_token: String,
}

impl Config {
    pub fn load() -> Self {
        Self {
            discord_api_token: env::var("DISCORD_API_TOKEN")
                .expect("DISCORD_API_TOKEN is missing."),
            platform_api_base_url: env::var("PLATFORM_API_BASE_URL")
                .expect("PLATFORM_API_BASE_URL is missing."),
            platform_api_token: env::var("PLATFORM_API_TOKEN")
                .expect("PLATFORM_API_TOKEN is missing."),
        }
    }
}
