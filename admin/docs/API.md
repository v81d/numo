# Using the API

The numo backend uses Django REST Framework to host the API service that allows the bot to interact with the database securely. This guide documents how to set it up on your own server.

## Generating a Bot Secret

For security purposes, authenticate the bot using a secret key to ensure that no outside attackers can interfere with your API. To do so, first generate a random secret:

```bash
uv run scripts/generate_api_secret.py
```

Copy the output and add it to `.env` on a new line:

```
BOT_API_TOKEN="paste-your-generated-secret-here"
```
