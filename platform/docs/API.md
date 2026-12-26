# Using the API (Platform Client)

The numo backend uses Django REST Framework to host the API service that allows the bot to interact with the database securely. This guide documents how to set it up on your own server.

First, make sure your working directory is `admin/`.

## Entering the Nix Development Shell

Make sure you have the [Nix package manager](https://nixos.org) (available on macOS and Linux, including WSL2 for Windows) installed. Then:

```bash
nix develop
```

## Generating a Bot Secret

For security purposes, authenticate the bot using a secret key to ensure that no outside attackers can interfere with your API. To do so, first generate a random secret:

```bash
uv run scripts/generate_api_secret.py
```

## Updating the Environment

Copy the output and add it to `.env` on a new line:

```
BOT_API_TOKEN=paste-your-generated-secret-here
```

## Authenticating the Bot

After generating the bot secret, you must connect the bot to the platform API. Please refer to the [bot API docmentation](/bot/docs/API.md) for instructions.
