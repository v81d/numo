use poise::serenity_prelude as serenity;

use crate::{api::PlatformClient, commands, config::Config};

/// Data available to every command.
pub struct Data {
    /// The platform API client.
    pub platform_client: PlatformClient,
}

/// Any error implementing `std::error::Error`, `Send`, and `Sync`.
/// `Send` allows the value to be transferred between threads.
/// `Sync` allows references to the value to be transferred between threads.
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;

async fn sync_discord_guild(ctx: Context<'_>) -> Result<bool, Error> {
    let Some(guild_id) = ctx.guild_id() else {
        // used outside of a guild (e.g., a DM)
        return Ok(true);
    };

    // only sync guilds that exist in the bot's cache
    if ctx.guild().is_none() {
        return Ok(true);
    }

    if let Err(error) = ctx
        .data()
        .platform_client
        .sync_discord_guild(ctx.author(), &guild_id)
        .await
    {
        tracing::error!("Failed to synchronize Discord guild (ID: {guild_id}): {error}");

        let embed = serenity::CreateEmbed::new()
            .title("Server Synchronization Failed")
            .description(
                "Something went wrong while synchronizing this server. Please try again later or consider reporting the issue.",
            )
            .timestamp(serenity::Timestamp::now())
            .color(serenity::colours::branding::RED);

        ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true))
            .await?;

        return Ok(false);
    }

    Ok(true)
}

async fn sync_discord_user(ctx: Context<'_>) -> Result<bool, Error> {
    if let Err(error) = ctx
        .data()
        .platform_client
        .sync_discord_user(ctx.author())
        .await
    {
        tracing::error!(
            "Failed to synchronize Discord user (ID: {:?}): {error}",
            ctx.author()
        );

        let embed = serenity::CreateEmbed::new()
            .title("Account Synchronization Failed")
            .description(
                "Something went wrong while synchronizing your account. Perhaps you're sending requests too quickly? Please try again later or consider reporting the issue.",
            )
            .timestamp(serenity::Timestamp::now())
            .color(serenity::colours::branding::RED);

        ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true))
            .await?;

        return Ok(false);
    }

    Ok(true)
}

pub async fn start(config: Config) -> Result<(), Error> {
    let platform_client =
        PlatformClient::new(config.platform_api_base_url, config.platform_api_token);

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: commands::all(),
            command_check: Some(|ctx| {
                Box::pin(async move {
                    if !sync_discord_user(ctx).await? {
                        return Ok(false);
                    }

                    sync_discord_guild(ctx).await
                })
            }),
            ..Default::default()
        }) // use specified commands but keep defaults for everything else
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data { platform_client })
            })
        }) // move the client into the closures so the framework owns it
        .build();

    let intents = serenity::GatewayIntents::GUILDS;

    let mut client = serenity::ClientBuilder::new(config.discord_api_token, intents)
        .framework(framework)
        .await?;

    // sharding:
    // https://serenity-rs.github.io/poise/current/serenity/gateway/index.html#sharding
    // https://docs.discord.com/developers/events/gateway#sharding
    client.start_autosharded().await?;

    Ok(())
}
