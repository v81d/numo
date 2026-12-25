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
    )
    problem = models.ForeignKey(
        Problem,
        on_delete=models.PROTECT,
        related_name="attempts",
    )
    guild = models.ForeignKey(
        DiscordGuild,
        on_delete=models.SET_NULL,
        null=True,
        blank=True,
        related_name="attempts",
        help_text="The server where the attempt occurred, if applicable.",
    )
    submitted_answer = models.TextField(
        help_text="The answer submitted by the user.",
    )
    is_correct = models.BooleanField(
        help_text="Whether or not the submitted answer was correct.",
    )
    hints_used = models.PositiveSmallIntegerField(default=0)
    attempted_at = models.DateTimeField(auto_now_add=True)

    def __str__(self):
        return f"Attempt {self.pk} - {self.user}"
