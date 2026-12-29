use crate::{
    api::{AnswerSubmissionResponse, PlatformClient, ProblemResponse, payloads::AnswerPayload},
    bot::{Context, Error},
    utils::{
        interactions::restrict_interaction_access, string::inflect, time::seconds_to_hms_string,
    },
};
use poise::serenity_prelude as serenity;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use tokio::{sync::Mutex, task::JoinSet};

const SUBMIT_ANSWER_INTERACTION_ID: &str = "submit_answer";
const SUBMIT_MULTIPLE_CHOICE_ANSWER_INTERACTION_ID: &str = "submit_multiple_choice_answer";

/// A participant of a problem (usually collaborative).
struct ProblemParticipant {
    /// The number of attempts made by the participant.
    attempts_made: u64,
    /// Whether or not the participant has solved the problem.
    solved: bool,
}

/// A submission result tied to one user.
struct SubmissionResult {
    /// The ID of the user who submitted their answer.
    user_id: serenity::UserId,
    /// Whether or not the user's answer is correct.
    is_correct: bool,
}

/// A result of a submission task.
enum SubmissionTaskResult {
    /// An expression-answer submission task.
    Expression {
        /// The interaction tied to the submission.
        interaction: Box<serenity::ModalInteraction>,
        /// The result of the answer submission.
        result: Result<AnswerSubmissionResponse, Error>,
    },
    /// A multiple-choice answer submission task.
    MultipleChoice {
        /// The interaction tied to the submission.
        interaction: Box<serenity::ComponentInteraction>,
        /// The result of the answer submission.
        result: Result<AnswerSubmissionResponse, Error>,
    },
}

/// An event received by the main problem loop.
enum ProblemEvent {
    /// A new component interaction.
    Interaction(Option<Box<serenity::ComponentInteraction>>),
    /// A completed submission task.
    Task(Option<Result<Option<SubmissionTaskResult>, Error>>),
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
/// Returns the user's selected multiple-choice answer ID if one exists.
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
/// `ModalInteraction` if the user submitted their answer on time.
///
/// # Errors
///
/// Can return an `Error` if the modal could not be created for some reason or if the data parsing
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
        return Ok(None); // expired
    };

    let answer_data =
        <SubmitExpressionAnswerModal as poise::Modal>::parse(modal_interaction.data.clone())
            .map_err(serenity::Error::Other)?;

    Ok(Some((answer_data, modal_interaction)))
}

/// Submit an expression answer independently of the main interaction loop.
///
/// # Returns
///
/// Returns the submission task result if the user submitted an answer on time.
///
/// # Errors
///
/// Can return an `Error` if the modal interaction or answer submission failed.
async fn submit_expression(
    ctx: serenity::Context,
    interaction: serenity::ComponentInteraction,
    deadline: tokio::time::Instant,
    platform_client: PlatformClient,
    users_being_checked: Arc<Mutex<HashSet<serenity::UserId>>>,
    problem_id: u64,
) -> Result<Option<SubmissionTaskResult>, Error> {
    let Some((answer_data, modal_interaction)) =
        collect_expression_answer(&ctx, &interaction, deadline).await?
    else {
        return Ok(None); // modal timed out
    };

    // too late!
    if tokio::time::Instant::now() >= deadline {
        let time_expired_embed = serenity::CreateEmbed::new()
            .title("Time Limit Reached")
            .description("Sorry, the time limit for this problem has already expired.")
            .timestamp(serenity::Timestamp::now())
            .color(serenity::colours::branding::RED);

        modal_interaction
            .create_response(
                &ctx,
                serenity::CreateInteractionResponse::Message(
                    serenity::CreateInteractionResponseMessage::new()
                        .embed(time_expired_embed)
                        .ephemeral(true),
                ),
            )
            .await?;

        return Ok(None);
    }

    let user_id = modal_interaction.user.id;

    {
        let mut is_being_checked = users_being_checked.lock().await;

        // false if the user is in the set already
        if !is_being_checked.insert(user_id) {
            let submission_failed_embed = serenity::CreateEmbed::new()
                .title("Answer Submission Failed")
                .description("Your previous answer is still being checked.")
                .timestamp(serenity::Timestamp::now())
                .color(serenity::colours::branding::RED);

            modal_interaction
                .create_response(
                    &ctx,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .embed(submission_failed_embed)
                            .ephemeral(true),
                    ),
                )
                .await?;

            return Ok(None);
        }
    }

    // defer in case the request takes long
    if let Err(error) = modal_interaction
        .create_response(
            &ctx,
            serenity::CreateInteractionResponse::Defer(
                serenity::CreateInteractionResponseMessage::new().ephemeral(true),
            ),
        )
        .await
    {
        users_being_checked.lock().await.remove(&user_id);
        return Err(error.into());
    }

    let result = platform_client
        .submit_problem_answer(
            &modal_interaction.user,
            problem_id,
            AnswerPayload::Expression(answer_data.expression),
        )
        .await;

    Ok(Some(SubmissionTaskResult::Expression {
        interaction: Box::new(modal_interaction),
        result,
    }))
}

/// Handle the result of a completed submission task.
///
/// # Returns
///
/// Returns the submission result if the request completed successfully.
///
/// # Errors
///
/// Can return an `Error` if the interaction response could not be updated.
async fn handle_submission_task_result(
    ctx: &serenity::Context,
    task: SubmissionTaskResult,
    is_collaborative: bool,
    attempts_made: u64,
) -> Result<Option<SubmissionResult>, Error> {
    match task {
        SubmissionTaskResult::Expression {
            interaction,
            result,
        } => {
            let result = match result {
                Ok(result) => result,
                Err(error) => {
                    tracing::error!("Failed to submit user's expression answer: {error}");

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

                    return Ok(None);
                }
            };

            if !result.is_correct || is_collaborative {
                interaction
                    .edit_response(
                        ctx,
                        serenity::EditInteractionResponse::new().embed(if result.is_correct {
                            build_correct_answer_embed(attempts_made)
                        } else {
                            build_incorrect_answer_embed()
                        }),
                    )
                    .await?;
            } else {
                // if correct and NOT collaborative
                interaction.delete_response(ctx).await?;
            }

            Ok(Some(SubmissionResult {
                user_id: interaction.user.id,
                is_correct: result.is_correct,
            }))
        }
        SubmissionTaskResult::MultipleChoice {
            interaction,
            result,
        } => {
            let result = match result {
                Ok(result) => result,
                Err(error) => {
                    tracing::error!("Failed to submit user's multiple-choice answer: {error}");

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

                    return Ok(None);
                }
            };

            if !result.is_correct || is_collaborative {
                interaction
                    .edit_response(
                        ctx,
                        serenity::EditInteractionResponse::new().embed(if result.is_correct {
                            build_correct_answer_embed(attempts_made)
                        } else {
                            build_incorrect_answer_embed()
                        }),
                    )
                    .await?;
            } else {
                interaction.delete_response(ctx).await?;
            }

            Ok(Some(SubmissionResult {
                user_id: interaction.user.id,
                is_correct: result.is_correct,
            }))
        }
    }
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

/// Build an embed to notify a user that their answer is correct.
///
/// This should only be displayed for collaborative problems, where the problem does not necessarily
/// close as soon as the original requester answers it correctly.
fn build_correct_answer_embed(attempts_made: u64) -> serenity::CreateEmbed {
    serenity::CreateEmbed::new()
        .title("Problem Solved")
        .description(format!(
            "Congratulations! You solved the problem correctly in **{attempts_made} {}**.",
            inflect(attempts_made, "attempt", "attempts")
        ))
        .timestamp(serenity::Timestamp::now())
        .color(serenity::colours::branding::GREEN)
}

/// Build an embed to notify a user that their answer is incorrect.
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
                    "Something went wrong while fetching the problem image. Please try again later or consider reporting this issue.",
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
    let mut participants = HashMap::<serenity::UserId, ProblemParticipant>::new();
    let users_being_checked = Arc::new(Mutex::new(HashSet::<serenity::UserId>::new()));
    let mut tasks = JoinSet::<Result<Option<SubmissionTaskResult>, Error>>::new();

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
                .components(components.clone()),
        )
        .await?;
    let problem_message_id = problem_message.message().await?.id;

    // determine which kind of answer is expected
    let is_multiple_choice = problem.options.is_some();

    // collect interactions and completed submission tasks until the deadline
    loop {
        let event = if let Some(time_left) =
            deadline_instant.checked_duration_since(tokio::time::Instant::now())
        {
            let interaction_future =
                serenity::ComponentInteractionCollector::new(ctx.serenity_context())
                    .filter(move |interaction| {
                        interaction.message.id == problem_message_id
                            && if is_multiple_choice {
                                interaction.data.custom_id
                                    == SUBMIT_MULTIPLE_CHOICE_ANSWER_INTERACTION_ID
                            } else {
                                interaction.data.custom_id == SUBMIT_ANSWER_INTERACTION_ID
                            }
                    })
                    .timeout(time_left);

            tokio::select! {
                interaction = interaction_future => {
                    ProblemEvent::Interaction(interaction.map(Box::new))
                }

                task = tasks.join_next(), if !tasks.is_empty() => {
                    ProblemEvent::Task(task.map(|joined| match joined {
                        Ok(result) => result,
                        Err(error) => Err(Box::new(error) as Error),
                    }))
                }
            }
        } else if !tasks.is_empty() {
            // the deadline has passed
            // wait for all active checks to finish
            let task = tasks.join_next().await;
            ProblemEvent::Task(task.map(|joined| match joined {
                Ok(result) => result,
                Err(error) => Err(Box::new(error) as Error),
            }))
        } else {
            break;
        };

        match event {
            ProblemEvent::Interaction(None) => {
                // deadline reached
                continue;
            }
            ProblemEvent::Interaction(Some(interaction)) => {
                // authorization check
                // only the original requester can continue if it's not collaborative
                if !is_collaborative && !restrict_interaction_access(ctx, &interaction).await? {
                    continue;
                }

                // too late!
                if tokio::time::Instant::now() >= deadline_instant {
                    continue;
                }

                // don't let one user submit again after already getting it correct
                if participants
                    .get(&interaction.user.id)
                    .is_some_and(|participant| participant.solved)
                {
                    let submission_failed_embed = serenity::CreateEmbed::new()
                        .title("Answer Submission Failed")
                        .description("You've already solved this problem. No need to submit again!")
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

                    continue;
                }

                if is_multiple_choice {
                    let answer_id = match collect_multiple_choice_answer(&interaction) {
                        Ok(Some(answer_id)) => answer_id,
                        Ok(None) => continue,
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

                            continue;
                        }
                    };

                    let user_id = interaction.user.id;

                    {
                        let mut users_being_checked = users_being_checked.lock().await;

                        // false if the user is in the set already
                        if !users_being_checked.insert(user_id) {
                            let submission_failed_embed = serenity::CreateEmbed::new()
                                .title("Answer Submission Failed")
                                .description("Your previous answer is still being checked.")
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

                            continue;
                        }
                    }

                    // defer in case the request takes long
                    if let Err(error) = interaction
                        .create_response(
                            ctx,
                            serenity::CreateInteractionResponse::Defer(
                                serenity::CreateInteractionResponseMessage::new().ephemeral(true),
                            ),
                        )
                        .await
                    {
                        users_being_checked.lock().await.remove(&user_id);
                        return Err(error.into());
                    }

                    let platform_client = ctx.data().platform_client.clone();
                    let problem_id = problem.id;
                    let interaction = Box::new(interaction);

                    // check the answer in a separate task
                    tasks.spawn(async move {
                        let result = platform_client
                            .submit_problem_answer(
                                &interaction.user,
                                problem_id,
                                AnswerPayload::MultipleChoice(answer_id),
                            )
                            .await;

                        Ok(Some(SubmissionTaskResult::MultipleChoice {
                            interaction: *interaction,
                            result,
                        }))
                    });
                } else {
                    // collect the modal and check the answer in another task
                    let serenity_ctx = ctx.serenity_context().clone();
                    let platform_client = ctx.data().platform_client.clone();
                    let users_being_checked = Arc::clone(&users_being_checked);
                    let problem_id = problem.id;

                    tasks.spawn(async move {
                        submit_expression(
                            serenity_ctx,
                            *interaction,
                            deadline_instant,
                            platform_client,
                            users_being_checked,
                            problem_id,
                        )
                        .await
                    });
                }
            }
            ProblemEvent::Task(Some(Ok(Some(task_result)))) => {
                // release user after checking
                let user_id = match &task_result {
                    SubmissionTaskResult::Expression { interaction, .. } => interaction.user.id,
                    SubmissionTaskResult::MultipleChoice { interaction, .. } => interaction.user.id,
                };

                users_being_checked.lock().await.remove(&user_id);

                let attempts_made = participants
                    .get(&user_id)
                    .map_or(1, |participant| participant.attempts_made + 1);

                if let Some(result) = handle_submission_task_result(
                    ctx.serenity_context(),
                    task_result,
                    is_collaborative,
                    attempts_made,
                )
                .await?
                {
                    let participant =
                        participants
                            .entry(result.user_id)
                            .or_insert(ProblemParticipant {
                                attempts_made: 0,
                                solved: false,
                            });

                    participant.attempts_made = attempts_made;

                    if result.is_correct {
                        participant.solved = true;

                        if !is_collaborative {
                            let time_spent =
                                seconds_to_hms_string(start_instant.elapsed().as_secs());

                            let answer_correct_embed = build_base_problem_embed(&problem, false)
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
                    }

                    if is_collaborative {
                        let solver_count = participants
                            .values()
                            .filter(|participant| participant.solved)
                            .count();

                        let progress_embed = build_base_problem_embed(&problem, true)
                            .description(
                                "A wild puzzle has appeared! Work together to solve the problem.",
                            )
                            .field("Deadline", format!("<t:{deadline_timestamp}:R>"), true)
                            .field("Participants", participants.len().to_string(), true)
                            .field("Solvers", solver_count.to_string(), true)
                            .color(serenity::colours::branding::FUCHSIA)
                            .image("attachment://problem.png");

                        problem_message
                            .edit(
                                ctx,
                                poise::CreateReply::default()
                                    .embed(progress_embed)
                                    .attachment(statement_attachment.clone())
                                    .components(components.clone()),
                            )
                            .await?;
                    }
                }
            }
            ProblemEvent::Task(Some(Err(error))) => {
                tracing::error!("Submission task failed: {error}");
            }
            _ => (),
        }
    }

    // close the problem after the deadline
    let solver_count = participants
        .values()
        .filter(|participant| participant.solved)
        .count();

    let mut final_embed = build_base_problem_embed(&problem, is_collaborative)
        .description("Time's up! This problem is now closed.")
        .field("Deadline", format!("<t:{deadline_timestamp}:R>"), true)
        .color(serenity::colours::branding::RED)
        .image("attachment://problem.png");

    if is_collaborative {
        final_embed = final_embed
            .field("Participants", participants.len().to_string(), true)
            .field("Solvers", solver_count.to_string(), true);

        if solver_count >= 1 {
            final_embed = final_embed.color(serenity::colours::branding::GREEN);
        }
    }

    problem_message
        .edit(
            ctx,
            poise::CreateReply::default()
                .embed(final_embed)
                .attachment(statement_attachment)
                .components(vec![]),
        )
        .await?;

    Ok(())
}
