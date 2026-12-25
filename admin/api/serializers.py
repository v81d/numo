from rest_framework import serializers

from puzzles.models import AnswerOption, Problem


class AnswerOptionSerializer(serializers.ModelSerializer):
    class Meta:  # pyright: ignore[reportIncompatibleVariableOverride]
        model = AnswerOption
        fields = ["label", "text"]


class ProblemSerializer(serializers.ModelSerializer):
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
            "options",
        ]

    def get_options(self, obj: Problem):
        # only return answer options for multiple-chocie questions
        if obj.answer_type != Problem.AnswerType.MULTIPLE_CHOICE:
            return None

        return AnswerOptionSerializer(
            obj.options.all(),  # pyright: ignore[reportAttributeAccessIssue]
            many=True,
        ).data
