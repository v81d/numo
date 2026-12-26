from django.db import models

from accounts.models import DiscordGuild, DiscordUser
from puzzles.models import Problem


class Attempt(models.Model):
    class Meta:
        ordering = ["-attempted_at"]
        indexes = [
            models.Index(fields=["user", "attempted_at"]),
            models.Index(fields=["guild", "attempted_at"]),
            models.Index(fields=["problem", "attempted_at"]),
        ]

    user = models.ForeignKey(
        DiscordUser,
        on_delete=models.CASCADE,
        related_name="attempts",
        help_text="The user who made the attempt.",
    )
    problem = models.ForeignKey(
        Problem,
        on_delete=models.PROTECT,
        related_name="attempts",
        help_text="The problem this attempt is for.",
    )
    guild = models.ForeignKey(
        DiscordGuild,
        on_delete=models.SET_NULL,
        null=True,
        blank=True,
        related_name="attempts",
        help_text="The server where the attempt occurred, if applicable.",
    )
    is_correct = models.BooleanField(
        help_text="Whether or not the submitted answer was correct.",
    )
    attempted_at = models.DateTimeField(
        auto_now_add=True, help_text="The date and time the attempt was submitted."
    )

    def __str__(self):
        return f"Attempt {self.pk} - {self.user}"
