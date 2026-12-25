use serenity::prelude::*;

use crate::config::Config;
use crate::events::Handler;

pub async fn start(config: Config) -> serenity::Result<()> {
    let intents = GatewayIntents::GUILDS; // only one we need

    let mut client = Client::builder(&config.discord_api_token, intents)
        .event_handler(Handler)
        .await?;

    client.start().await
}
