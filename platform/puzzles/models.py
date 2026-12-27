from django.core.exceptions import ValidationError
from django.db import models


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
        INTEGER = "integer_answer", "Integer"
        DECIMAL = "decimal_answer", "Decimal"
        FRACTION = "fraction_answer", "Fraction"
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
    statement = models.TextField(
        help_text="Enter the Typst source for the problem statement.",
    )
    solution = models.TextField(
        help_text="Enter the Typst source for the problem solution.",
    )
    default_time_limit = models.PositiveIntegerField(
        default=900,  # 15 mins
        null=True,
        blank=True,
        help_text="Enter the default time limit, in seconds, of the problem.",
    )
    skills = models.ManyToManyField(
        Skill,
        blank=True,
        related_name="problems",
        help_text="Select the skills associated with the problem.",
    )
    answer_type = models.CharField(
        max_length=30,
        choices=AnswerType.choices,
        help_text="Select the expected answer type.",
    )
    source = models.TextField(
        null=True,
        blank=True,
        help_text="Enter the problem source or author, if applicable.",
    )
    collections = models.ManyToManyField(
        Collection,
        blank=True,
        related_name="problems",
        help_text="Select the collection(s) the problem belongs to.",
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

        if not hasattr(self, self.answer_type):
            raise ValidationError(
                f"This problem requires an answer of type {self.answer_type}."
            )

        if self.answer_type == self.AnswerType.MULTIPLE_CHOICE:
            if AnswerOption.objects.filter(problem=self).count() < 2:
                raise ValidationError(
                    "Multiple choice problems must have at least two options."
                )

    def __str__(self):
        return self.title or (f"Problem {self.pk}" if self.pk else "New problem")


class IntegerAnswer(models.Model):
    problem = models.OneToOneField(
        Problem,
        on_delete=models.CASCADE,
        related_name="integer_answer",
        help_text="Select the problem this answer belongs to.",
    )
    value = models.BigIntegerField(
        help_text="Enter the expected integer answer.",
    )

    def __str__(self):
        return f"Integer answer for {self.problem}"


class DecimalAnswer(models.Model):
    problem = models.OneToOneField(
        Problem,
        on_delete=models.CASCADE,
        related_name="decimal_answer",
        help_text="Select the problem this answer belongs to.",
    )
    value = models.DecimalField(
        max_digits=30,
        decimal_places=15,
        help_text="Enter the expected decimal answer.",
    )
    tolerance = models.DecimalField(
        max_digits=30,
        decimal_places=15,
        default=0,
        help_text="Enter the accepted absolute error tolerance. Must be nonnegative.",
    )

    def clean(self):
        super().clean()

        if self.tolerance is not None and self.tolerance < 0:
            raise ValidationError(
                {
                    "tolerance": "Tolerance cannot be negative.",
                }
            )

    def __str__(self):
        return f"Decimal answer for {self.problem}"


class FractionAnswer(models.Model):
    problem = models.OneToOneField(
        Problem,
        on_delete=models.CASCADE,
        related_name="fraction_answer",
        help_text="Select the problem this answer belongs to.",
    )
    numerator = models.BigIntegerField(
        help_text="Enter the numerator of the expected fraction.",
    )
    denominator = models.BigIntegerField(
        help_text="Enter the nonzero denominator of the expected fraction.",
    )

    def clean(self):
        super().clean()

        if self.denominator == 0:
            raise ValidationError(
                {
                    "denominator": "The denominator cannot be zero.",
                }
            )

    def __str__(self):
        return f"Fraction answer for {self.problem}"


class ExpressionAnswer(models.Model):
    problem = models.OneToOneField(
        Problem,
        on_delete=models.CASCADE,
        related_name="expression_answer",
        help_text="Select the problem this answer belongs to.",
    )
    expression = models.TextField(
        help_text="Enter the expected mathematical expression.",
    )

    def __str__(self):
        return f"Expression answer for {self.problem}"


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
