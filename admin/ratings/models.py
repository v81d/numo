from django.core.validators import MaxValueValidator, MinValueValidator
from django.db import models

from accounts.models import DiscordUser
from puzzles.models import Problem


class ProblemRating(models.Model):
    class Meta:
        constraints = [
            models.CheckConstraint(
                condition=models.Q(rating__gte=0.0, rating__lte=10.0),
                name="rating_between_0_and_10",
            ),
        ]

    # store the user so that one user can't rate the same problem more than once
    user = models.ForeignKey(
        DiscordUser,
        on_delete=models.CASCADE,
        related_name="ratings",
        help_text="The user who submitted the rating.",
    )
    problem = models.ForeignKey(
        Problem,
        on_delete=models.CASCADE,
        related_name="ratings",
        help_text="The problem this rating is for.",
    )
    rating = models.FloatField(
        validators=[
            MinValueValidator(0.0),
            MaxValueValidator(10.0),
        ],
        help_text="The rating value.",
    )
    recorded_at = models.DateTimeField(
        auto_now_add=True, help_text="The date and time the rating was recorded."
    )
