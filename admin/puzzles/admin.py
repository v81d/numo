from django.contrib import admin

from .models import (
    AnswerOption,
    DecimalAnswer,
    ExpressionAnswer,
    FractionAnswer,
    IntegerAnswer,
    MultipleChoiceAnswer,
    Problem,
    Skill,
)


class IntegerAnswerInline(admin.StackedInline):
    model = IntegerAnswer
    extra = 0
    max_num = 1


class DecimalAnswerInline(admin.StackedInline):
    model = DecimalAnswer
    extra = 0
    max_num = 1


class FractionAnswerInline(admin.StackedInline):
    model = FractionAnswer
    extra = 0
    max_num = 1


class ExpressionAnswerInline(admin.StackedInline):
    model = ExpressionAnswer
    extra = 0
    max_num = 1


class MultipleChoiceAnswerInline(admin.StackedInline):
    model = MultipleChoiceAnswer
    extra = 1
    max_num = 1


class AnswerOptionInline(admin.TabularInline):
    model = AnswerOption
    extra = 0


@admin.register(Problem)
class ProblemAdmin(admin.ModelAdmin):
    list_display = (
        "id",
        "active",
        "title",
        "display_skills",
        "answer_type",
        "created_at",
        "updated_at",
    )
    list_filter = ("active", "answer_type", "skills")
    search_fields = ("title", "statement")
    ordering = ("-created_at",)

    def get_queryset(self, request):
        queryset = super().get_queryset(request)
        return queryset.prefetch_related("skills")

    @admin.display(description="Skills")
    def display_skills(self, obj):
        return ", ".join(skill.title for skill in obj.skills.all())

    def get_inline_instances(self, request, obj=None):
        if obj is None:
            # no answer inlines when creating a new problem
            return []

        inline_mapping = {
            Problem.AnswerType.INTEGER: [IntegerAnswerInline],
            Problem.AnswerType.DECIMAL: [DecimalAnswerInline],
            Problem.AnswerType.FRACTION: [FractionAnswerInline],
            Problem.AnswerType.EXPRESSION: [ExpressionAnswerInline],
            Problem.AnswerType.MULTIPLE_CHOICE: [
                MultipleChoiceAnswerInline,
                AnswerOptionInline,
            ],
        }

        inline_classes = inline_mapping.get(obj.answer_type, [])

        return [inline(self.model, self.admin_site) for inline in inline_classes]


admin.site.register(Skill)
