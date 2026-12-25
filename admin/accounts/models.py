from django.db import models


class DiscordUser(models.Model):
    class Meta:
        verbose_name = "Discord user"
        verbose_name_plural = "Discord users"

    discord_user_id = models.CharField(
        max_length=20,
        unique=True,
        verbose_name="Discord user ID",
        help_text="The Discord user's snowflake ID.",
    )
    puzzles_solved = models.PositiveBigIntegerField(
        default=0, help_text="The number of puzzles solved by the user."
    )
    competitions_won = models.PositiveBigIntegerField(
        default=0, help_text="The number of competitions won by the user."
    )
    registered_at = models.DateTimeField(
        auto_now_add=True,
        help_text="The date and time the user was registered by the bot.",
    )

    def __str__(self):
        return self.discord_user_id


class DiscordGuild(models.Model):
    class Meta:
        verbose_name = "Discord guild"
        verbose_name_plural = "Discord guilds"

    discord_guild_id = models.CharField(
        max_length=20,
        unique=True,
        verbose_name="Discord guild ID",
        help_text="The Discord server's snowflake ID.",
    )
    periodic_questions_enabled = models.BooleanField(
        default=False,
        help_text="Enable or disable periodic questions.",
    )
    periodic_questions_interval = models.PositiveIntegerField(
        default=1440, help_text="The number of minutes between each periodic question."
    )
    registered_at = models.DateTimeField(
        auto_now_add=True,
        help_text="The date and time the server was registered by the bot.",
    )
    updated_at = models.DateTimeField(
        auto_now=True, help_text="The date and time the server data was updated."
    )

    def __str__(self):
        return self.discord_guild_id
