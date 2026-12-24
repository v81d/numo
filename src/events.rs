use serenity::{
    all::{
        Command, CommandInteraction, CommandOptionType, CreateCommand, CreateCommandOption,
        CreateInteractionResponse, CreateInteractionResponseMessage, Interaction,
    },
    async_trait,
    model::gateway::Ready,
    prelude::*,
};

pub struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} is online.", ready.user.name);

        // /say command
        let command = CreateCommand::new("say")
            .description("Send a message as the bot.")
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::String,
                    "message",
                    "The message to send.",
                )
                .required(true),
            );

        if let Err(error) = Command::create_global_command(&ctx.http, command).await {
            eprintln!("Failed to register command: {error}");
        }
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Command(command) = interaction {
            // use match statement later
            if command.data.name == "say" {
                say(&ctx, &command).await;
            }
        }
    }
}

async fn say(ctx: &Context, command: &CommandInteraction) {
    // right now it's just one arg so we can do this
    // but we will probably need .iter().find() when we have more args
    let message = command
        .data
        .options
        .first()
        .and_then(|option| option.value.as_str())
        .unwrap_or("No message provided.");

    let response = CreateInteractionResponse::Message(
        CreateInteractionResponseMessage::new().content(message),
    );

    if let Err(error) = command.create_response(&ctx.http, response).await {
        eprintln!("Failed to respond: {error}");
    }
}
