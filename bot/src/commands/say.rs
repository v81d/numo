use crate::bot::{Context, Error};

#[poise::command(slash_command)]
pub async fn say(
    ctx: Context<'_>,
    #[description = "The message to send."] message: String,
) -> Result<(), Error> {
    ctx.say(message).await?;
    Ok(())
}
