from pathlib import Path
from uuid import uuid4

from django.core.exceptions import ValidationError
from django.db import models
from django.utils.safestring import mark_safe


def problem_diagram_upload_to(instance, filename):
    extension = Path(filename).suffix.lower()
    return f"problems/diagrams/problem-{instance.problem.pk}-{uuid4().hex}{extension}"


class Skill(models.Model):
    name = models.CharField(
        max_length=100,
        help_text="Enter the name of the skill.",
    )

    def __str__(self):
        return self.name


class Collection(models.Model):
    name = models.CharField(
        max_length=100,
        help_text="Enter the name of the collection.",
    )
    parents = models.ManyToManyField(
        "self",
        blank=True,
        symmetrical=False,
        related_name="children",
        help_text="Select the parent collection(s) this collection belongs to.",
    )

    def __str__(self):
        return self.name


class Problem(models.Model):
    class Meta:
        ordering = ["-created_at"]

    class AnswerType(models.TextChoices):
        EXPRESSION = "expression_answer", "Expression"
        MULTIPLE_CHOICE = "multiple_choice_answer", "Multiple-choice"

    active = models.BooleanField(
        default=False,
        help_text="Enable to publish this problem.",
    )
    title = models.CharField(
        max_length=100,
        null=True,
        blank=True,
        help_text="Enter an optional short name for the problem.",
    )
    source = models.TextField(
        null=True,
        blank=True,
        help_text="Enter the problem source or author, if applicable.",
    )
    statement = models.TextField(
        help_text=mark_safe(
            "Enter the Typst source for the problem statement.<br><br>"
            "You can use Typst syntax for mathematical expressions, formatting, and other content.<br><br>"
            "To insert an uploaded diagram, use its label:<br>"
            "<code>{{diagram:label}}</code><br><br>"
            'For example, if a diagram has the label "triangle", write:<br>'
            "<code>{{diagram:triangle}}</code>"
        ),
    )
    solution = models.TextField(
        help_text=mark_safe(
            "Enter the Typst source for the problem solution.<br><br>"
            "You can use Typst syntax for mathematical expressions, formatting, and other content.<br><br>"
            "To insert an uploaded diagram, use its label:<br>"
            "<code>{{diagram:label}}</code><br><br>"
            'For example, if a diagram has the label "triangle", write:<br>'
            "<code>{{diagram:triangle}}</code>"
        ),
    )
    collections = models.ManyToManyField(
        Collection,
        blank=True,
        related_name="problems",
        help_text="Select the collection(s) the problem belongs to.",
    )
    skills = models.ManyToManyField(
        Skill,
        blank=True,
        related_name="problems",
        help_text="Select the skills associated with the problem.",
    )
    default_time_limit = models.PositiveIntegerField(
        default=900,  # 15 mins
        help_text="Enter the default time limit, in seconds, of the problem.",
    )
    answer_type = models.CharField(
        max_length=30,
        choices=AnswerType.choices,
        help_text="Select the expected answer type.",
    )
    created_at = models.DateTimeField(
        auto_now_add=True,
        help_text="The date and time the problem was created.",
    )
    updated_at = models.DateTimeField(
        auto_now=True,
        help_text="The date and time the problem was last updated.",
    )

    # rendered
    rendered_statement = models.ImageField(
        upload_to="problems/statements/",
        blank=True,
        help_text="The rendered Typst statement image.",
    )
    rendered_solution = models.ImageField(
        upload_to="problems/solutions/",
        blank=True,
        help_text="The rendered Typst solution image.",
    )

    def clean(self):
        super().clean()

        if self.answer_type not in self.AnswerType.values:
            raise ValidationError(
                {
                    "answer_type": "Select a valid answer type.",
                }
            )

        if not self.pk:  # primary key (id)
            return

        for answer_type in self.AnswerType.values:
            if answer_type == self.answer_type:
                continue

            if getattr(self, answer_type, None) is not None:
                raise ValidationError(
                    f"This problem already has an answer of type {answer_type}."
                )

    def validate_answer(self):
        if self.answer_type not in self.AnswerType.values:
            raise ValidationError(
                {
                    "answer_type": "Select a valid answer type.",
                }
            )

        match self.answer_type:
            case self.AnswerType.EXPRESSION:
                if not AcceptedExpressionAnswer.objects.filter(problem=self).exists():
                    raise ValidationError(
                        "Expression problems must have at least one accepted expression."
                    )
            case self.AnswerType.MULTIPLE_CHOICE:
                if AnswerOption.objects.filter(problem=self).count() < 2:
                    raise ValidationError(
                        "Multiple-choice problems must have at least two options."
                    )

    def __str__(self):
        return self.title or (f"Problem {self.pk}" if self.pk else "New Problem")


class ProblemDiagram(models.Model):
    class Meta:
        constraints = [
            models.UniqueConstraint(
                fields=["problem", "label"],
                name="unique_problem_diagram_label",
            ),
        ]

    problem = models.ForeignKey(
        Problem,
        on_delete=models.CASCADE,
        related_name="diagrams",
        help_text="Select the problem this image belongs to.",
    )
    label = models.CharField(
        max_length=255,
        help_text="Enter a label used to reference the image in the problem statement or solution source.",
    )
    image = models.ImageField(
        upload_to=problem_diagram_upload_to,
        help_text="Upload an image used in the problem statement or solution.",
    )
    caption = models.CharField(
        max_length=255,
        blank=True,
        help_text="Enter an optional Typst caption for the diagram.",
    )

    def __str__(self):
        return f"Image for {self.problem}"


class AcceptedExpressionAnswer(models.Model):
    """
    An answer form of a LaTeX mathematical expression.

    A mathematical expression can also be an integer, decimal, fractions, and
    more. The answer checking system evaluates it as a LaTeX expression.
    Luckily, this does not complicate the submission of trivial values like
    `24`, `1/4`, `x + y`, etc. Such expressions will still be processed when
    written normally.

    Due to the versatility of questions accepting answers in the form of
    mathematical expressions, it is best to accept multiple possible answers,
    hence this model.
    """

    problem = models.ForeignKey(
        Problem,
        on_delete=models.CASCADE,
        related_name="accepted_expression_answers",
        help_text="Select the problem this answer belongs to.",
    )
    expression = models.CharField(
        max_length=512,
        help_text="Enter the LaTeX source of an accepted mathematical expression for this answer set.",
    )

    def __str__(self):
        return self.expression


class MultipleChoiceAnswer(models.Model):
    class Meta:
        verbose_name = "Multiple-choice answer"
        verbose_name_plural = "Multiple-choice answers"

    problem = models.OneToOneField(
        Problem,
        on_delete=models.CASCADE,
        related_name="multiple_choice_answer",
        help_text="Select the problem this answer belongs to.",
    )
    correct_option = models.ForeignKey(
        "AnswerOption",
        on_delete=models.PROTECT,
        related_name="+",
        help_text="Select the correct answer option.",
    )

    def clean(self):
        super().clean()

        if (
            self.problem
            and self.correct_option
            and self.correct_option.problem != self.problem
        ):
            raise ValidationError(
                {
                    "correct_option": (
                        "The correct option must belong to this problem."
                    ),
                }
            )

    def __str__(self):
        return f"Multiple-choice answer for {self.problem}"


class AnswerOption(models.Model):
    class Meta:
        ordering = ["label"]
        constraints = [
            models.UniqueConstraint(
                fields=["problem", "label"],
                name="unique_problem_option_label",
            ),
        ]

    problem = models.ForeignKey(
        Problem,
        on_delete=models.CASCADE,
        related_name="options",
        help_text="Select the problem this option belongs to.",
    )
    label = models.CharField(
        max_length=10,
        help_text="Enter the option label, such as A, B, C, or D.",
    )
    text = models.TextField(
        null=True,
        blank=True,
        help_text=(
            "Enter some optional text for this option. Leave blank if the option is included in the problem statement."
        ),
    )

    def __str__(self):
        return f"{self.problem} - {self.label}"
