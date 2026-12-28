from rest_framework import serializers

from puzzles.models import AnswerOption, Collection, Problem, Skill


class SkillSerializer(serializers.ModelSerializer):
    class Meta:  # pyright: ignore[reportIncompatibleVariableOverride]
        model = Skill
        fields = ["id", "name"]


class CollectionSerializer(serializers.ModelSerializer):
    children = serializers.SerializerMethodField()
    problem_ids = serializers.PrimaryKeyRelatedField(
        source="problems", many=True, read_only=True
    )

    class Meta:  # pyright: ignore[reportIncompatibleVariableOverride]
        model = Collection
        fields = ["id", "name", "children", "problem_ids"]

    def get_children(self, obj: CollectionSerializer):
        return CollectionSerializer(
            obj.children.all(),  # pyright: ignore[reportAttributeAccessIssue]
            many=True,
            context=self.context,
        ).data


class AnswerOptionSerializer(serializers.ModelSerializer):
    class Meta:  # pyright: ignore[reportIncompatibleVariableOverride]
        model = AnswerOption
        fields = ["id", "label", "text"]


class ProblemSerializer(serializers.ModelSerializer):
    statement = serializers.SerializerMethodField()
    skills = SkillSerializer(many=True, read_only=True)
    collections = CollectionSerializer(many=True, read_only=True)
    options = serializers.SerializerMethodField()

    # why does pyright keep doing this
    class Meta:  # pyright: ignore[reportIncompatibleVariableOverride]
        model = Problem
        fields = [
            "id",
            "title",
            "source",
            "statement",
            "collections",
            "skills",
            "default_time_limit",
            "options",
        ]

    def get_statement(self, obj: Problem):
        if not obj.rendered_statement:
            return None

        request = self.context.get("request")
        if request is None:
            return obj.rendered_statement.url

        return request.build_absolute_uri(obj.rendered_statement.url)

    def get_options(self, obj: Problem):
        # only return answer options for multiple-choice questions
        if obj.answer_type != Problem.AnswerType.MULTIPLE_CHOICE:
            return None

        return AnswerOptionSerializer(
            obj.options.all(),  # pyright: ignore[reportAttributeAccessIssue]
            many=True,
        ).data
