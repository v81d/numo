from rest_framework import serializers

from puzzles.models import AnswerOption, Collection, Problem, Skill


class SkillSerializer(serializers.ModelSerializer):
    class Meta:  # pyright: ignore[reportIncompatibleVariableOverride]
        model = Skill
        fields = "__all__"


class CollectionSerializer(serializers.ModelSerializer):
    class Meta:  # pyright: ignore[reportIncompatibleVariableOverride]
        model = Collection
        fields = "__all__"


class AnswerOptionSerializer(serializers.ModelSerializer):
    class Meta:  # pyright: ignore[reportIncompatibleVariableOverride]
        model = AnswerOption
        fields = ["label", "text"]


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
            "statement",
            "skills",
            "source",
            "collections",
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
        # only return answer options for multiple-chocie questions
        if obj.answer_type != Problem.AnswerType.MULTIPLE_CHOICE:
            return None

        return AnswerOptionSerializer(
            obj.options.all(),  # pyright: ignore[reportAttributeAccessIssue]
            many=True,
        ).data
