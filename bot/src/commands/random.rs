use crate::{
    api::{ProblemResponse, payloads::AnswerPayload},
    bot::{Context, Error},
    utils::{interactions::restrict_interaction_access, time::seconds_to_hms_string},
};
use poise::serenity_prelude as serenity;
use std::{
    collections::HashMap,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const SUBMIT_ANSWER_INTERACTION_ID: &str = "submit_answer";
const SUBMIT_MULTIPLE_CHOICE_ANSWER_INTERACTION_ID: &str = "submit_multiple_choice_answer";

/// A participant of a problem (usually collaborative).
struct ProblemParticipant {
    /// The number of attempts made by the participant.
    attempts_made: u64,
    /// Whether or not the participant has solved the problem.
    solved: bool,
}

/// The answer submission modal for expression answers.
#[derive(Debug, poise::Modal)]
#[name = "Submit Answer"]
struct SubmitExpressionAnswerModal {
    /// The user's expression answer.
    #[name = "Your Answer"]
    #[placeholder = "Enter a LaTeX-compatible mathematical expression"]
    expression: String,
}

/// Collect a multiple-choice answer from a user's interaction data.
///
/// # Returns
///
/// Returns the user's selected multiple-choice answer ID, if one exists.
///
/// # Errors
///
/// Can return an `Error` if the user's selection value could not be parsed into a `u64`.
fn collect_multiple_choice_answer(
    interaction: &serenity::ComponentInteraction,
) -> Result<Option<u64>, Error> {
    let serenity::ComponentInteractionDataKind::StringSelect { values } = &interaction.data.kind
    else {
        return Ok(None);
    };

    let Some(selection) = values.first() else {
        return Ok(None);
    };

    Ok(Some(selection.parse()?))
}

/// Display a modal and collect an expression answer from a user's interaction.
///
/// # Returns
///
/// Returns the user's answer data as a `SubmitExpressionAnswerModal` along with the
/// `ModalInteraction`, if the user submitted their answer on time.
///
/// # Errors
///
/// Can return an `Error` if the modal could not be created for some reason, or if the data parsing
/// failed.
async fn collect_expression_answer(
    ctx: &serenity::Context,
    interaction: &serenity::ComponentInteraction,
    deadline: tokio::time::Instant,
) -> Result<Option<(SubmitExpressionAnswerModal, serenity::ModalInteraction)>, Error> {
    let modal_custom_id = interaction.id.to_string();
    let user_id = interaction.user.id;

    interaction
        .create_response(
            ctx,
            <SubmitExpressionAnswerModal as poise::Modal>::create(None, modal_custom_id.clone()),
        )
        .await?;

    let Some(modal_interaction) = serenity::ModalInteractionCollector::new(ctx)
        .filter(move |modal| modal.data.custom_id == modal_custom_id && modal.user.id == user_id)
        .timeout(deadline.saturating_duration_since(tokio::time::Instant::now()))
        .await
    else {
        return Ok(None); // too late!
    };

    let answer_data =
        <SubmitExpressionAnswerModal as poise::Modal>::parse(modal_interaction.data.clone())
            .map_err(serenity::Error::Other)?;

    Ok(Some((answer_data, modal_interaction)))
}

fn build_base_problem_embed(
    problem: &ProblemResponse,
    is_collaborative: bool,
) -> serenity::CreateEmbed {
    let mut embed = serenity::CreateEmbed::new()
        .title(
            problem
                .title
                .clone()
                .unwrap_or(format!("Problem `#{}`", problem.id)),
        )
        .timestamp(serenity::Timestamp::now());

    if !problem.collections.is_empty() {
        embed = embed.field(
            "Collections",
            problem
                .collections
                .iter()
                .map(|collection| collection.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            false,
        )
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
        );
    }

    if let Some(source) = &problem.source {
        embed = embed.footer(serenity::CreateEmbedFooter::new(source));
    }

    if is_collaborative {
        embed = embed.author(serenity::CreateEmbedAuthor::new("Collaborative"));
    }

    embed
}

fn build_incorrect_answer_embed() -> serenity::CreateEmbed {
    serenity::CreateEmbed::new()
        .title("Incorrect Answer")
        .description("Oops, not quite. Take another look and try again!")
        .timestamp(serenity::Timestamp::now())
        .color(serenity::colours::branding::RED)
}

/// Draw a random problem and test your skills.
#[poise::command(slash_command)]
pub async fn random(
    ctx: Context<'_>,
    #[description = "Whether or not to make the question collaborative."] is_collaborative: Option<
        bool,
    >,
    #[description = "The ID of the collection to draw the problem from."] collection_id: Option<
        u64,
    >,
) -> Result<(), Error> {
    ctx.defer().await?;

    let problem: ProblemResponse = match ctx
        .data()
        .platform_client
        .get_random_problem(ctx.author(), collection_id)
        .await
    {
        Ok(problem) => problem,
        Err(error) => {
            tracing::error!("Failed to fetch random problem: {error}");

            let embed = serenity::CreateEmbed::new()
                .title("Failed to Fetch Problem")
                .description(
                    "Something went wrong while retrieving a problem. Please try again later or consider reporting the issue.",
                )
                .timestamp(serenity::Timestamp::now())
                .color(serenity::colours::branding::RED);

            ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true))
                .await?;

            return Ok(());
        }
    };

    // attach problem image
    let problem_image = match async {
        reqwest::get(&problem.statement)
            .await?
            .error_for_status()?
            .bytes()
            .await
    }
    .await
    {
        Ok(problem_image) => problem_image,
        Err(error) => {
            tracing::error!("Failed to fetch problem image: {error}");

            let embed = serenity::CreateEmbed::new()
                .title("Failed to Fetch Problem Image")
                .description(
                    "Something went wrong while fetching the problem image. Please try again later or consider reporting the issue.",
                )
                .timestamp(serenity::Timestamp::now())
                .color(serenity::colours::branding::RED);

            ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true))
                .await?;

            return Ok(());
        }
    };

    let statement_attachment = serenity::CreateAttachment::bytes(problem_image, "problem.png");

    // problem state
    let is_collaborative = is_collaborative.unwrap_or_default();
    let participants = HashMap::<serenity::UserId, ProblemParticipant>::new();

    let start_instant = tokio::time::Instant::now();
    let deadline_instant = start_instant + Duration::from_secs(problem.default_time_limit);
    let deadline_timestamp =
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() + problem.default_time_limit;

    // use base embed
    // then add the stuff that should be displayed on a new problem
    let mut embed = build_base_problem_embed(&problem, is_collaborative);
    embed = embed
        .description(if is_collaborative {
            "A wild puzzle has appeared! Work together to solve the problem."
        } else {
            "A wild puzzle has appeared! Let's test your skills."
        })
        .field("Deadline", format!("<t:{deadline_timestamp}:R>"), true)
        .color(if is_collaborative {
            serenity::colours::branding::FUCHSIA
        } else {
            serenity::colours::branding::YELLOW
        })
        .image("attachment://problem.png");

    if is_collaborative {
        // always start at 0
        embed = embed.field("Participants", "0", true);
        embed = embed.field("Solvers", "0", true);
    }

    // dropdown if options exist (multiple-choice questions)
    // otherwise use a submit button
    let components = if let Some(options) = &problem.options {
        let options = options
            .iter()
            .map(|option| {
                serenity::CreateSelectMenuOption::new(
                    format!("({}) {}", option.label, option.text),
                    option.id.to_string(),
                )
            })
            .collect();

        vec![serenity::CreateActionRow::SelectMenu(
            serenity::CreateSelectMenu::new(
                SUBMIT_MULTIPLE_CHOICE_ANSWER_INTERACTION_ID,
                serenity::CreateSelectMenuKind::String { options },
            )
            .placeholder("Select an answer choice")
            .min_values(1)
            .max_values(1),
        )]
    } else {
        // button to submit the answer
        vec![serenity::CreateActionRow::Buttons(vec![
            serenity::CreateButton::new(SUBMIT_ANSWER_INTERACTION_ID)
                .label("Submit Answer")
                .style(serenity::ButtonStyle::Primary),
        ])]
    };

    let problem_message = ctx
        .send(
            poise::CreateReply::default()
                .embed(embed.clone())
                .attachment(statement_attachment.clone())
                .components(components),
        )
        .await?;

    if problem.options.is_some() {
        while let Some(time_left) =
            deadline_instant.checked_duration_since(tokio::time::Instant::now())
        {
            let Some(interaction) =
                serenity::ComponentInteractionCollector::new(ctx.serenity_context())
                    .filter(|interaction| {
                        interaction.data.custom_id == SUBMIT_MULTIPLE_CHOICE_ANSWER_INTERACTION_ID
                    })
                    .timeout(time_left)
                    .await
            else {
                break; // deadline reached
            };

            // NOTE: authorization check
            // only the original requester can continue if it's not collaborative
            if !is_collaborative && !restrict_interaction_access(ctx, &interaction).await? {
                continue;
            }

            let answer_id = match collect_multiple_choice_answer(&interaction) {
                Ok(Some(answer_id)) => answer_id,
                Ok(None) => continue, // no answer
                Err(error) => {
                    tracing::error!("Failed to process user's answer choice: {error}");

                    let submission_failed_embed = serenity::CreateEmbed::new()
                        .title("Answer Submission Failed")
                        .description(
                            "There was a problem processing your answer choice. Please consider reporting this issue.",
                        )
                        .timestamp(serenity::Timestamp::now())
                        .color(serenity::colours::branding::RED);

                    interaction
                        .create_response(
                            ctx,
                            serenity::CreateInteractionResponse::Message(
                                serenity::CreateInteractionResponseMessage::new()
                                    .embed(submission_failed_embed)
                                    .ephemeral(true),
                            ),
                        )
                        .await?;

                    continue; // allow another attempt
                }
            };

            // too late!
            if tokio::time::Instant::now() >= deadline_instant {
                interaction.delete_response(ctx).await?;
                break;
            }

            let time_spent = seconds_to_hms_string(start_instant.elapsed().as_secs());

            // defer in case the request takes long
            interaction
                .create_response(
                    ctx,
                    serenity::CreateInteractionResponse::Defer(
                        serenity::CreateInteractionResponseMessage::new().ephemeral(true),
                    ),
                )
                .await?;

            let result = match ctx
                .data()
                .platform_client
                .submit_problem_answer(
                    &interaction.user,
                    problem.id,
                    AnswerPayload::MultipleChoice(answer_id),
                )
                .await
            {
                Ok(result) => result,
                Err(error) => {
                    tracing::error!("Failed to submit user's answer choice: {error}");

                    let submission_failed_embed = serenity::CreateEmbed::new()
                        .title("Answer Submission Failed")
                        .description(error.to_string())
                        .timestamp(serenity::Timestamp::now())
                        .color(serenity::colours::branding::RED);

                    interaction
                        .edit_response(
                            ctx,
                            serenity::EditInteractionResponse::new().embed(submission_failed_embed),
                        )
                        .await?;

                    continue;
                }
            };

            if result.is_correct {
                interaction.delete_response(ctx).await?; // correct answer; dont edit the interaction response

                let mut answer_correct_embed = build_base_problem_embed(&problem, is_collaborative);
                answer_correct_embed = answer_correct_embed
                    .description("Congratulations! You solved the problem correctly!")
                    .field("Time Spent", time_spent, true)
                    .color(serenity::colours::branding::GREEN)
                    .image("attachment://problem.png");

                problem_message
                    .edit(
                        ctx,
                        poise::CreateReply::default()
                            .embed(answer_correct_embed)
                            .attachment(statement_attachment.clone())
                            .components(vec![]),
                    )
                    .await?;

                return Ok(());
            }

            // answer was wrong
            interaction
                .edit_response(
                    ctx,
                    serenity::EditInteractionResponse::new().embed(build_incorrect_answer_embed()),
                )
                .await?;
        }
    } else {
        while let Some(time_left) =
            deadline_instant.checked_duration_since(tokio::time::Instant::now())
        {
            let Some(interaction) =
                serenity::ComponentInteractionCollector::new(ctx.serenity_context())
                    .filter(|interaction| {
                        interaction.data.custom_id == SUBMIT_ANSWER_INTERACTION_ID
                    })
                    .timeout(time_left)
                    .await
            else {
                break; // deadline reached
            };

            // NOTE: authorization check
            // only the original requester can continue if it's not collaborative
            if !is_collaborative && !restrict_interaction_access(ctx, &interaction).await? {
                continue;
            }

            let Some((answer_data, modal_interaction)) =
                collect_expression_answer(ctx.serenity_context(), &interaction, deadline_instant)
                    .await?
            else {
                break; // modal timed out
            };

            // too late!
            if tokio::time::Instant::now() >= deadline_instant {
                let time_expired_embed = serenity::CreateEmbed::new()
                    .title("Time Limit Reached")
                    .description("Sorry, the time limit for this problem has already expired.")
                    .timestamp(serenity::Timestamp::now())
                    .color(serenity::colours::branding::RED);

                modal_interaction
                    .edit_response(
                        ctx,
                        serenity::EditInteractionResponse::new().embed(time_expired_embed),
                    )
                    .await?;

                break;
            }

            let time_spent = seconds_to_hms_string(start_instant.elapsed().as_secs());

            // defer in case the request takes long
            modal_interaction
                .create_response(
                    ctx,
                    serenity::CreateInteractionResponse::Defer(
                        serenity::CreateInteractionResponseMessage::new().ephemeral(true),
                    ),
                )
                .await?;

            let result = match ctx
                .data()
                .platform_client
                .submit_problem_answer(
                    &modal_interaction.user,
                    problem.id,
                    AnswerPayload::Expression(answer_data.expression),
                )
                .await
            {
                Ok(result) => result,
                Err(error) => {
                    tracing::error!("Failed to submit user's expression: {error}");

                    let submission_failed_embed = serenity::CreateEmbed::new()
                        .title("Answer Submission Failed")
                        .description(error.to_string())
                        .timestamp(serenity::Timestamp::now())
                        .color(serenity::colours::branding::RED);

                    modal_interaction
                        .edit_response(
                            ctx,
                            serenity::EditInteractionResponse::new().embed(submission_failed_embed),
                        )
                        .await?;

                    continue;
                }
            };

            if result.is_correct {
                modal_interaction.delete_response(ctx).await?; // correct answer; dont edit the interaction response

                let mut answer_correct_embed = build_base_problem_embed(&problem, is_collaborative);
                answer_correct_embed = answer_correct_embed
                    .description("Congratulations! You solved the problem correctly!")
                    .field("Time Spent", time_spent, true)
                    .color(serenity::colours::branding::GREEN)
                    .image("attachment://problem.png");

                problem_message
                    .edit(
                        ctx,
                        poise::CreateReply::default()
                            .embed(answer_correct_embed)
                            .attachment(statement_attachment.clone())
                            .components(vec![]),
                    )
                    .await?;

                return Ok(());
            }

            // answer was wrong
            modal_interaction
                .edit_response(
                    ctx,
                    serenity::EditInteractionResponse::new().embed(build_incorrect_answer_embed()),
                )
                .await?;
        }
    }

    embed = embed
        .description("Time's up! This problem is now closed.")
        .color(serenity::colours::branding::RED);

    problem_message
        .edit(
            ctx,
            poise::CreateReply::default()
                .embed(embed)
                .attachment(statement_attachment)
                .components(vec![]),
        )
        .await?;

    Ok(())
}
