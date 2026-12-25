use crate::bot::{Context, Error};

/// Commands for fetching problems.
#[poise::command(slash_command, subcommands("random"))]
pub async fn problem(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Get a random problem.
#[poise::command(slash_command)]
pub async fn random(ctx: Context<'_>) -> Result<(), Error> {
    ctx.defer().await?; // give the bot more time since it's an API request

    let problem = ctx.data().backend_api_client.random_problem().await?;
    // TODO: use an embed with all the details
    ctx.say(problem.statement).await?;

    Ok(())
}
