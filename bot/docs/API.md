# Using the API (Bot)

After generating a bot token on the backend platform, you can now connect it to the bot. Follow the instructions below to get started.

First, make sure your working directory is `bot/`.

## Prerequisites

You must have already completed the [platform client API setup](/admin/docs/API.md). If you have not already completed this prerequisite, please refer to its docs for instructions.

## Updating the Environment

First, get a bot token so that you can connect to Discord's API. You can do so at the official [Discord Developer Portal](https://discord.com/developers/applications). Then, add this to `.env`:

```
DISCORD_API_TOKEN=paste-your-discord-bot-token-here
```

Next, add the bot platform authentication token you generated from the previous steps and add these to `.env`:

```
PLATFORM_API_BASE_URL=https://your-api-url.com/api
PLATFORM_API_TOKEN=paste-your-platform-api-token-here
```
