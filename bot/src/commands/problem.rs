use crate::bot::{Context, Error};
use poise::serenity_prelude as serenity;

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

    // attach image
    let image = reqwest::get(&problem.statement)
        .await?
        .error_for_status()?
        .bytes()
        .await?;
    let attachment = serenity::CreateAttachment::bytes(image, "problem.png");
    let mut embed = serenity::CreateEmbed::new()
        .title(
            problem
                .title
                .clone()
                .unwrap_or(format!("Problem #{}", problem.id)),
        )
        .description("A wild puzzle has appeared! Let's test your skills.")
        .timestamp(serenity::Timestamp::now())
        .color(serenity::colours::branding::YELLOW)
        .image("attachment://problem.png")
        .author(serenity::CreateEmbedAuthor::new(format!(
            "Problem requested by {}",
            ctx.author().display_name()
        )));

    if let Some(source) = problem.source {
        embed = embed.footer(serenity::CreateEmbedFooter::new(source));
    }

    if !problem.skills.is_empty() {
        embed = embed.field(
            "Skills",
            problem
                .skills
                .iter()
                .map(|skill| skill.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            false,
        )
    }

    ctx.send(
        poise::CreateReply::default()
            .embed(embed)
            .attachment(attachment)
            .components(vec![serenity::CreateActionRow::Buttons(vec![
                serenity::CreateButton::new("submit_answer")
                    .label("Submit Answer")
                    .style(serenity::ButtonStyle::Primary)
                    .emoji('📝'),
            ])]),
    )
    .await?;

    Ok(())
}
