from django.contrib import admin, messages
from django.contrib.admin.options import InlineModelAdmin

from puzzles.rendering import render_problem_images

from .models import (
    AcceptedExpressionAnswer,
    AnswerOption,
    Collection,
    MultipleChoiceAnswer,
    Problem,
    ProblemDiagram,
    Skill,
)


class ProblemDiagramInline(admin.TabularInline):
    model = ProblemDiagram
    extra = 1


class AcceptedExpressionAnswerInline(admin.TabularInline):
    model = AcceptedExpressionAnswer
    extra = 1


class MultipleChoiceAnswerInline(admin.StackedInline):
    model = MultipleChoiceAnswer
    extra = 1
    max_num = 1

    def formfield_for_foreignkey(self, db_field, request, **kwargs):
        if db_field.name == "correct_option":
            problem_id = (
                request.resolver_match.kwargs.get("object_id")
                if request.resolver_match
                else None
            )

            if problem_id:
                kwargs["queryset"] = AnswerOption.objects.filter(problem_id=problem_id)
            else:
                kwargs["queryset"] = AnswerOption.objects.none()

        return super().formfield_for_foreignkey(db_field, request, **kwargs)


class AnswerOptionInline(admin.TabularInline):
    model = AnswerOption
    extra = 0


@admin.action(description="Rerender selected problem images")
def rerender_images(modeladmin, request, queryset):
    for problem in queryset:
        render_problem_images(problem)

    modeladmin.message_user(
        request,
        f"Rerendered images for {queryset.count()} problem(s).",
        messages.SUCCESS,
    )


admin.site.register(Skill)


@admin.register(Problem)
class ProblemAdmin(admin.ModelAdmin):
    actions = [rerender_images]
    list_display = (
        "id",
        "active",
        "title",
        "display_skills",
        "display_collections",
        "answer_type",
        "created_at",
        "updated_at",
    )
    list_filter = ("active", "answer_type", "skills")
    search_fields = ("title", "statement")
    ordering = ("-created_at",)
    exclude = ("created_at", "updated_at")

    def get_queryset(self, request):
        queryset = super().get_queryset(request)
        return queryset.prefetch_related("skills")

    @admin.display(description="Skills")
    def display_skills(self, obj):
        return ", ".join(skill.name for skill in obj.skills.all())

    @admin.display(description="Collections")
    def display_collections(self, obj):
        return ", ".join(collection.name for collection in obj.collections.all())

    def get_inline_instances(self, request, obj=None) -> list[InlineModelAdmin]:
        if obj is None:
            return [
                ProblemDiagramInline(self.model, self.admin_site),
            ]

        inline_mapping = {
            Problem.AnswerType.EXPRESSION: [
                ProblemDiagramInline,
                AcceptedExpressionAnswerInline,
            ],
            Problem.AnswerType.MULTIPLE_CHOICE: [
                ProblemDiagramInline,
                MultipleChoiceAnswerInline,
                AnswerOptionInline,
            ],
        }

        inline_classes = inline_mapping.get(obj.answer_type, [])

        return [inline(self.model, self.admin_site) for inline in inline_classes]

    def save_model(self, request, obj, form, change):
        self.should_render = (
            not change  # creation
            or any(
                field in form.changed_data
                for field in ("statement", "solution", "diagrams")
            )
        )

        super().save_model(request, obj, form, change)

    def save_related(self, request, form, formsets, change):
        should_render = self.should_render or any(
            formset.model == ProblemDiagram and formset.has_changed()
            for formset in formsets
        )

        super().save_related(request, form, formsets, change)

        if should_render:
            # render Typst sources to images
            render_problem_images(form.instance)


@admin.register(Collection)
class CollectionAdmin(admin.ModelAdmin):
    list_display = (
        "id",
        "name",
        "display_direct_parents",
        "display_direct_children",
    )
    search_fields = ("name",)

    def get_queryset(self, request):
        return (
            super()
            .get_queryset(request)
            .prefetch_related(
                "parents",
                "children",
            )
        )

    @admin.display(description="Direct Parents")
    def display_direct_parents(self, obj):
        return ", ".join(parent.name for parent in obj.parents.all())

    @admin.display(description="Direct Children")
    def display_direct_children(self, obj):
        return ", ".join(child.name for child in obj.children.all())
