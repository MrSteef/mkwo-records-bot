# MKWO Records Bot

A Discord bot, written in Rust, that logs Mario Kart World time trial records from screenshots.

Pick a track with `/play`, then post a screenshot of your result. The bot reads your time with a vision model, saves the record to a Google Sheet, and replies with a record card.

## Features

- **Reads times from screenshots** with a vision model on [OpenRouter](https://openrouter.ai) or [Groq](https://groq.com)
- **Switches provider automatically** when one is rate limited or down
- **Catches up after downtime** by processing screenshots posted while the bot was offline
- **Stores everything in Google Sheets**, where records are easy to view, share and correct by hand
- **Autocompletes track names** in the `/play` command
- **Lets you fix mistakes** from Discord: change the driver with a button, or the time with a command

## How it works

```mermaid
flowchart LR
    A[Screenshot posted<br>in Discord] --> B[Validate channel<br>and file type]
    B --> G[Shrink and<br>compress image]
    G --> C[Read time with<br>OpenRouter or Groq]
    C --> D[Look up player's<br>current track]
    D --> E[Save record to<br>Google Sheets]
    E --> F[Reply with<br>record card]
```

The model is prompted to return only the time on the yellow result card. Its answer must contain a valid `m:ss.mmm` time, otherwise the image is rejected and nothing is saved.

## Commands

| Command | Description |
| --- | --- |
| `/play <track>` | Set the track you're playing. New screenshots are logged against it. |
| `/register <message_id>` | Process a screenshot the bot missed. Use the ID of the message with the screenshot. |
| `/update_time <message_id> <record_time>` | Correct a record's time, e.g. `1:42.318`. |
| `/refresh <message_id>` | Redraw a record card after editing the sheet by hand. |

For `/update_time` and `/refresh`, `message_id` is the ID of the bot's record card, and the command must be run in the same channel as the card.

To copy an ID, turn on Developer Mode in Discord, right-click the message and choose **Copy Message ID**.

To reassign a record to someone else, use the **Change driver** button on the card.

## Setup

### Requirements

- [Rust](https://rustup.rs) 1.85 or newer
- An API key for [OpenRouter](https://openrouter.ai), [Groq](https://console.groq.com), or both
- A Discord application with a bot user
- A Google Cloud service account with the Google Sheets API enabled

### 1. Clone the project

```sh
git clone https://github.com/<your-username>/mkwo-records-bot.git
cd mkwo-records-bot
```

### 2. Create the Discord bot

In the [Discord Developer Portal](https://discord.com/developers/applications), enable the **Message Content** intent for your bot. Invite it to your server with the `bot` and `applications.commands` scopes, and allow it to view channels, send messages, embed links and read message history.

### 3. Create the Google Sheet

Create a spreadsheet with these three tabs. Row 1 of each is a header row, which the bot skips.

| Tab | A | B | C | D | E | F |
| --- | --- | --- | --- | --- | --- | --- |
| `Tracks` | Name | Icon URL | | | | |
| `Players` | User ID | Display name | Current track | | | |
| `Records` | User message ID | Bot message ID | Reported at | Driver user ID | Track | Time |

Then:

1. Fill in `Tracks` with a name and a public image URL for each track. The icons in [`assets/maps`](assets/maps) can be used once they're hosted somewhere public. The bot fills in the other two tabs.
2. In `Records`, set these custom number formats. The bot reads cells as they are displayed, so it ignores rows in any other format. Ignored records can't be edited, and their screenshots are logged again at the next catch-up.
   - Column C: `dd-mm-yyyy hh:mm:ss`
   - Column F: `[m]:ss.000`
3. Share the spreadsheet with your service account's email address as an **Editor**.

### 4. Configure the environment

Create a `.env` file in the project root, or set these as regular environment variables:

```env
DISCORD_TOKEN=your-bot-token
GUILD_ID=your-server-id
CHANNEL_ID=channel-to-watch-for-screenshots
GOOGLE_SHEET_ID=id-from-the-spreadsheet-url
SERVICE_ACCOUNT_JSON=path/to/service-account.json

# Providers to use, in order
PROVIDER_ORDER=openrouter,groq

OPENROUTER_API_KEY=your-openrouter-key
OPENROUTER_MODEL=model-id-from-openrouter

GROQ_API_KEY=your-groq-key
GROQ_MODEL=model-id-from-groq
```

#### Choosing a provider

`PROVIDER_ORDER` accepts `openrouter`, `groq`, or both separated by a comma. It defaults to `openrouter,groq`.

- **List only providers you have a key for.** The bot moves on to the next provider after a rate limit, a connection error or a server error (500, 502, 503 or 504). A missing key or a rejected request stops it.
- **Set the model for each provider you use.** It must accept images. Replies are capped at 16 tokens, so choose a model that answers directly instead of reasoning first.

Optional settings:

| Variable | Purpose |
| --- | --- |
| `OPENROUTER_BASE_URL`, `GROQ_BASE_URL` | Override the API address |
| `OPENROUTER_REFERRER`, `OPENROUTER_TITLE` | Identify your app to OpenRouter |

Keep `.env` and the service account key out of version control.

### 5. Run the bot

```sh
cargo run --release
```

When the bot connects, it registers the slash commands in your server and checks the last 100 messages in the screenshot channel for any it hasn't logged. Track names for autocomplete are loaded at startup, so restart the bot after adding tracks.

## Project structure

```
src/
├── main.rs            Startup and configuration
├── discord/
│   ├── handler.rs     Routes Discord events
│   ├── catchup.rs     Processes screenshots missed while offline
│   ├── interactions/  Commands, buttons, autocomplete and screenshot messages
│   └── templates/     Record card layout
├── ocr/               Image compression, provider clients, prompt and time parsing
└── sheets/            Google Sheets access for tracks, players and records
```

Built with [serenity](https://github.com/serenity-rs/serenity), [tokio](https://tokio.rs) and [google-sheets4](https://crates.io/crates/google-sheets4).

## Current limitations

- One server and one screenshot channel per bot instance
- Screenshots must be PNG or JPEG, with one per message
- The track comes from `/play`; it isn't detected from the screenshot. Catch-up and `/register` use the track the player has selected at that moment, which may not be the one they were playing when they posted.
- Screenshots that couldn't be read are tried again, with a new reply, each time catch-up runs
- A record's track can only be changed in the sheet, followed by `/refresh`

## License

The code is available under the [MIT License](LICENSE).

This is an unofficial fan project, not affiliated with or endorsed by Nintendo. Mario Kart and the track artwork belong to Nintendo and aren't covered by the MIT License.
