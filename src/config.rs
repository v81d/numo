use std::env;

pub struct Config {
    pub token: String,
}

impl Config {
    pub fn load() -> Self {
        let token =
            env::var("DISCORD_TOKEN").expect("DISCORD_TOKEN is missing from the environment.");
        Self { token }
    }
}
