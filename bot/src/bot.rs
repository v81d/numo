use poise::serenity_prelude as serenity;

use crate::{api::ApiClient, commands, config::Config};

/// Data available to every command.
pub struct Data {
    /// The backend API client.
    pub backend_api_client: ApiClient,
}

/// Any error implementing `std::error::Error`, `Send`, and `Sync`.
/// `Send` allows the value to be transferred between threads.
/// `Sync` allows references to the value to be transferred between threads.
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;

async fn sync_discord_user(ctx: Context<'_>) -> Result<bool, Error> {
    if let Err(error) = ctx
        .data()
        .backend_api_client
        .sync_discord_user(ctx.author())
        .await
    {
        tracing::error!(
            "Failed to synchronize Discord user (ID: {}): {error}",
            ctx.author().id
        );

        let embed = serenity::CreateEmbed::new()
            .title("Failed to Synchronize Account")
            .description(
                "Something went wrong while synchronizing your account. Please try again later or reach out for help.",
            )
            .color(serenity::colours::branding::RED);

        ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true))
            .await?;

        return Ok(false);
    }

    Ok(true)
}

pub async fn start(config: Config) -> Result<(), Error> {
    let backend_api_client = ApiClient::new(config.backend_api_url, config.backend_api_token);

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: commands::all(),
            command_check: Some(|ctx| Box::pin(sync_discord_user(ctx))),
            ..Default::default()
        }) // use specified commands but keep defaults for everything else
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data { backend_api_client })
            })
        }) // move backend_api_client into the closures so the framework owns it
        .build();

    let intents = serenity::GatewayIntents::GUILDS;

    let mut client = serenity::ClientBuilder::new(config.discord_api_token, intents)
        .framework(framework)
        .await?;

    client.start().await?;

    Ok(())
}
