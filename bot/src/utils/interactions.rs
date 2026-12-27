use poise::serenity_prelude as serenity;

use crate::bot::{Context, Error};

pub async fn restrict_interaction_access(
    ctx: Context<'_>,
    interaction: &serenity::ComponentInteraction,
) -> Result<bool, Error> {
    if ctx.author().id == interaction.user.id {
        return Ok(true);
    }

    let embed = serenity::CreateEmbed::new()
        .title("Interaction Failed")
        .description("Only the user who ran this action can interact with this menu.")
        .timestamp(serenity::Timestamp::now())
        .color(serenity::colours::branding::RED);

    interaction
        .create_response(
            ctx,
            serenity::CreateInteractionResponse::Message(
                serenity::CreateInteractionResponseMessage::new()
                    .embed(embed)
                    .ephemeral(true),
            ),
        )
        .await?;

    Ok(false)
}
