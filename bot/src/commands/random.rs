use crate::{
    api::ProblemResponse,
    bot::{Context, Error},
    utils::interactions::restrict_interaction_access,
};
use poise::serenity_prelude as serenity;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SELECT_ANSWER_TYPE_INTERACTION_ID: &str = "select_answer_type";
const SUBMIT_ANSWER_INTERACTION_ID: &str = "submit_answer";
const SUBMIT_MULTIPLE_CHOICE_ANSWER_INTERACTION_ID: &str = "submit_multiple_choice_answer";

const NUMBER_MENU_OPTION_VALUE: &str = "number";
const FRACTION_MENU_OPTION_VALUE: &str = "fraction";
const EXPRESSION_MENU_OPTION_VALUE: &str = "expression";

/// The answer submission modal for integer and decimal answers.
#[derive(Debug, poise::Modal)]
#[name = "Submit Integer or Decimal"]
struct NumberSubmitAnswerModal {
    /// The user's integer or decimal answer.
    #[name = "Your Answer"]
    #[placeholder = "Enter an integer or decimal"]
    answer: String,
}

/// The answer submission modal for fraction answers.
#[derive(Debug, poise::Modal)]
#[name = "Submit Fraction"]
struct FractionSubmitAnswerModal {
    /// The numerator of the user's answer.
    #[name = "Numerator"]
    #[placeholder = "Enter the numerator of the fraction"]
    numerator: String,
    /// The denominator of the user's answer.
    #[name = "Denominator"]
    #[placeholder = "Enter the denominator of the fraction"]
    denominator: String,
}

/// The answer submission modal for expression answers.
#[derive(Debug, poise::Modal)]
#[name = "Submit Expression"]
struct ExpressionSubmitAnswerModal {
    /// The expression of the user's answer.
    #[name = "Your Answer"]
    #[placeholder = "Enter a mathematical expression"]
    expression: String,
}

/// Create the answer type menu dropdown.
fn create_answer_type_menu() -> serenity::CreateActionRow {
    serenity::CreateActionRow::SelectMenu(
        serenity::CreateSelectMenu::new(
            SELECT_ANSWER_TYPE_INTERACTION_ID,
            serenity::CreateSelectMenuKind::String {
                options: vec![
                    serenity::CreateSelectMenuOption::new(
                        "Integer or Decimal",
                        NUMBER_MENU_OPTION_VALUE,
                    ),
                    serenity::CreateSelectMenuOption::new("Fraction", FRACTION_MENU_OPTION_VALUE),
                    serenity::CreateSelectMenuOption::new(
                        "Expression",
                        EXPRESSION_MENU_OPTION_VALUE,
                    ),
                ],
            },
        )
        .placeholder("Choose your answer type")
        .min_values(1)
        .max_values(1),
    )
}

/// Handle the user's selected answer type.
async fn handle_answer_submission(
    ctx: Context<'_>,
    button_interaction: serenity::ComponentInteraction,
    author_id: serenity::UserId,
    problem_deadline: tokio::time::Instant,
) -> Result<(), Error> {
    let embed = serenity::CreateEmbed::new()
        .title("Select Answer Type")
        .description("Please select the format of your answer to continue.")
        .timestamp(serenity::Timestamp::now())
        .color(serenity::colours::branding::GREEN);

    button_interaction
        .create_response(
            ctx.serenity_context(),
            serenity::CreateInteractionResponse::Message(
                serenity::CreateInteractionResponseMessage::new()
                    .embed(embed)
                    .components(vec![create_answer_type_menu()])
                    .ephemeral(true),
            ),
        )
        .await?;

    // calculate time remaining
    let Some(time_left) = problem_deadline.checked_duration_since(tokio::time::Instant::now())
    else {
        return Ok(());
    };

    // wait for the user to choose an answer type
    let Some(interaction) = serenity::ComponentInteractionCollector::new(ctx.serenity_context())
        .filter(move |interaction| interaction.data.custom_id == SELECT_ANSWER_TYPE_INTERACTION_ID)
        .timeout(time_left)
        .await
    else {
        // NOTE: also authenticate user here
        return Ok(());
    };

    let Some(answer_type) = (match &interaction.data.kind {
        serenity::ComponentInteractionDataKind::StringSelect { values } => values.first().cloned(),
        _ => None,
    }) else {
        return Ok(());
    };

    button_interaction
        .delete_response(ctx.serenity_context())
        .await?;

    let serenity_ctx = ctx.serenity_context().clone();

    tokio::spawn(async move {
        let result: Result<(), Error> = async {
            let Some(time_left) =
                problem_deadline.checked_duration_since(tokio::time::Instant::now())
            else {
                return Ok(());
            };

            match answer_type.as_str() {
                NUMBER_MENU_OPTION_VALUE => {
                    let submission = poise::execute_modal_on_component_interaction::<
                        NumberSubmitAnswerModal,
                    >(
                        &serenity_ctx, interaction, None, Some(time_left)
                    )
                    .await?;

                    if let Some(submission) = submission {
                        // TODO: validate user answer
                    }
                }
                FRACTION_MENU_OPTION_VALUE => {
                    let submission = poise::execute_modal_on_component_interaction::<
                        FractionSubmitAnswerModal,
                    >(
                        &serenity_ctx, interaction, None, Some(time_left)
                    )
                    .await?;

                    if let Some(submission) = submission {
                        // TODO: validate user answer
                    }
                }
                EXPRESSION_MENU_OPTION_VALUE => {
                    let submission = poise::execute_modal_on_component_interaction::<
                        ExpressionSubmitAnswerModal,
                    >(
                        &serenity_ctx, interaction, None, Some(time_left)
                    )
                    .await?;

                    if let Some(submission) = submission {
                        // TODO: validate user answer
                    }
                }
                _ => {}
            }

            Ok(())
        }
        .await;

        if let Err(error) = result {
            tracing::error!("Failed to handle answer modal: {error}");
        }
    });

    Ok(())
}

/// Draw a random problem and test your skills.
#[poise::command(slash_command)]
pub async fn random(
    ctx: Context<'_>,
    #[description = "The ID of the collection to draw the problem from."] collection_id: Option<
        u64,
    >,
) -> Result<(), Error> {
    ctx.defer().await?;

    let problem: ProblemResponse = ctx
        .data()
        .platform_client
        .get_random_problem(collection_id)
        .await?;

    // attach problem image
    let image = reqwest::get(&problem.statement)
        .await?
        .error_for_status()?
        .bytes()
        .await?;
    let attachment = serenity::CreateAttachment::bytes(image, "problem.png");

    let deadline_timestamp =
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() + problem.default_time_limit;

    // enforces the limit
    let deadline_instant =
        tokio::time::Instant::now() + Duration::from_secs(problem.default_time_limit);

    // create embed with all the problem info
    let mut embed = serenity::CreateEmbed::new()
        .title(
            problem
                .title
                .clone()
                .unwrap_or(format!("Problem `#{}`", problem.id)),
        )
        .description("A wild puzzle has appeared! Let's test your skills.")
        .field("Deadline", format!("<t:{deadline_timestamp}:R>"), true)
        .timestamp(serenity::Timestamp::now())
        .color(serenity::colours::branding::YELLOW)
        .image("attachment://problem.png");

    // add the collections
    if !problem.skills.is_empty() {
        embed = embed.field(
            "Collections",
            problem
                .collections
                .iter()
                .map(|collection| collection.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            true,
        )
    }

    // add the skills
    if !problem.skills.is_empty() {
        embed = embed.field(
            "Skills",
            problem
                .skills
                .iter()
                .map(|skill| skill.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            true,
        );
    }

    // add the source if one exists
    if let Some(source) = &problem.source {
        embed = embed.footer(serenity::CreateEmbedFooter::new(source));
    }

    // dropdown if options exist (multiple-choice questions)
    // otherwise use a submit button
    let components = if let Some(options) = &problem.options {
        let options = options
            .iter()
            .map(|option| {
                serenity::CreateSelectMenuOption::new(
                    format!("({}) {}", option.label, option.text),
                    option.label.clone(),
                )
            })
            .collect();

        // we only need to include the options menu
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
        // just a button to submit the answer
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
                .attachment(attachment.clone())
                .components(components),
        )
        .await?;

    // wait for the user to interact with the problem
    let author_id = ctx.author().id; // NOTE: this is to check if the interacting user is the original requester

    // wait for the multiple-choice selection
    if problem.options.is_some()
        && let Some(time_left) =
            deadline_instant.checked_duration_since(tokio::time::Instant::now())
        && let Some(interaction) =
            serenity::ComponentInteractionCollector::new(ctx.serenity_context())
                .filter(|interaction| {
                    interaction.data.custom_id == SUBMIT_MULTIPLE_CHOICE_ANSWER_INTERACTION_ID
                })
                .timeout(time_left)
                .await
    {
        // TODO: have to decide whether other users should be allowed to solve a user's requested
        // problem
        // if so we have to add:
        // if !restrict_interaction_access(ctx, &interaction).await? {
        //     return Ok(());
        // }

        if let serenity::ComponentInteractionDataKind::StringSelect { values } =
            &interaction.data.kind
            && let Some(answer) = values.first()
        {
            // TODO: validate user selection
        }
    } else {
        // wait for user to press the button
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
                break;
            };

            handle_answer_submission(ctx, interaction, author_id, deadline_instant).await?;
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
                .attachment(attachment)
                .components(vec![]),
        )
        .await?;

    Ok(())
}
