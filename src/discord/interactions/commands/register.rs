use std::{env, str::FromStr};

use serenity::all::{
    ChannelId, CommandInteraction, CommandOptionType, Context, CreateCommand, CreateCommandOption,
    CreateInteractionResponse, CreateInteractionResponseMessage, GuildId, Http, MessageId,
};

use crate::discord::{
    handler::Handler,
    interactions::messages,
};

pub async fn handle(ctx: &Context, cmd: &CommandInteraction, handler: &Handler) {
    let message_id_str = cmd
        .data
        .options
        .iter()
        .find(|opt| opt.name == "message_id")
        .and_then(|opt| opt.value.as_str())
        .unwrap_or_default();

    let message_id_u64 = match message_id_str.trim().parse::<u64>() {
        Ok(id) => id,
        Err(_) => {
            let _ = cmd
                .create_response(
                    &ctx.http,
                    CreateInteractionResponse::Message(
                        CreateInteractionResponseMessage::new()
                            .content("Invalid message ID format. Please provide a numeric Discord message ID.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return;
        }
    };

    let channel_id_str = match env::var("CHANNEL_ID") {
        Ok(val) => val,
        Err(_) => {
            let _ = cmd
                .create_response(
                    &ctx.http,
                    CreateInteractionResponse::Message(
                        CreateInteractionResponseMessage::new()
                            .content("CHANNEL_ID is not configured in environment.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return;
        }
    };

    let channel_id = match ChannelId::from_str(&channel_id_str) {
        Ok(id) => id,
        Err(_) => {
            let _ = cmd
                .create_response(
                    &ctx.http,
                    CreateInteractionResponse::Message(
                        CreateInteractionResponseMessage::new()
                            .content("CHANNEL_ID in environment is invalid.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return;
        }
    };

    match handler.gsheet.records().is_user_message_registered(message_id_u64).await {
        Ok(true) => {
            let _ = cmd
                .create_response(
                    &ctx.http,
                    CreateInteractionResponse::Message(
                        CreateInteractionResponseMessage::new()
                            .content(format!("Message ID {message_id_u64} has already been registered!"))
                            .ephemeral(true),
                    ),
                )
                .await;
            return;
        }
        Err(e) => {
            eprintln!("Failed to check records: {e}");
        }
        Ok(false) => {}
    }

    let msg = match ctx.http.get_message(channel_id, MessageId::new(message_id_u64)).await {
        Ok(m) => m,
        Err(_) => {
            let _ = cmd
                .create_response(
                    &ctx.http,
                    CreateInteractionResponse::Message(
                        CreateInteractionResponseMessage::new()
                            .content(format!("Could not find message with ID {message_id_u64} in the records channel."))
                            .ephemeral(true),
                    ),
                )
                .await;
            return;
        }
    };

    let _ = cmd
        .create_response(
            &ctx.http,
            CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new()
                    .content(format!("Processing registration for message {message_id_u64}..."))
                    .ephemeral(true),
            ),
        )
        .await;

    messages::image::handle_message(ctx, &msg, handler).await;
}

pub async fn register(http: &Http, guild_id: GuildId) -> serenity::Result<()> {
    let message_id_option = CreateCommandOption::new(
        CommandOptionType::String,
        "message_id",
        "The ID of the message containing the record photo",
    )
    .required(true);

    let register_command = CreateCommand::new("register")
        .description("Manually register a missed record photo from a message ID")
        .add_option(message_id_option);

    guild_id.create_command(http, register_command).await?;

    Ok(())
}
