use std::{collections::HashSet, env, str::FromStr};

use serenity::all::{ChannelId, Context, GetMessages};

use crate::discord::{
    handler::Handler,
    interactions::messages,
};

pub async fn run_catchup(ctx: Context, handler: Handler) {
    println!("Starting catch-up scan for offline record messages...");

    let channel_id_str = match env::var("CHANNEL_ID") {
        Ok(val) => val,
        Err(_) => {
            eprintln!("Catch-up: CHANNEL_ID env var not found");
            return;
        }
    };

    let channel_id = match ChannelId::from_str(&channel_id_str) {
        Ok(id) => id,
        Err(_) => {
            eprintln!("Catch-up: Invalid CHANNEL_ID format");
            return;
        }
    };

    let existing_records = match handler.gsheet.records().get_all().await {
        Ok(records) => records,
        Err(e) => {
            eprintln!("Catch-up: Failed to fetch existing records from GSheet: {e}");
            return;
        }
    };

    let registered_ids: HashSet<u64> = existing_records
        .into_iter()
        .map(|r| r.user_message_id)
        .collect();

    let builder = GetMessages::new().limit(100);
    let messages = match channel_id.messages(&ctx.http, builder).await {
        Ok(msgs) => msgs,
        Err(e) => {
            eprintln!("Catch-up: Failed to fetch channel messages: {e}");
            return;
        }
    };

    let mut to_process = Vec::new();
    for msg in messages {
        if msg.author.bot {
            continue;
        }
        if registered_ids.contains(&msg.id.get()) {
            continue;
        }
        if msg.attachments.is_empty() {
            continue;
        }
        to_process.push(msg);
    }

    // Process messages in chronological order (oldest to newest)
    to_process.sort_by_key(|m| m.timestamp);

    let count = to_process.len();
    if count == 0 {
        println!("Catch-up: No unregistered photo messages found.");
        return;
    }

    println!("Catch-up: Found {count} unregistered candidate message(s). Processing...");

    for msg in to_process {
        println!("Catch-up: Processing message ID {}", msg.id);
        messages::image::handle_message(&ctx, &msg, &handler).await;
    }

    println!("Catch-up scan completed!");
}
