from rest_framework import serializers

from puzzles.models import Problem


class ProblemSerializer(serializers.ModelSerializer):
    # why does pyright keep doing this
    class Meta:  # pyright: ignore[reportIncompatibleVariableOverride]
        model = Problem
        fields = [
            "id",
            "title",
            "statement",
            "skills",
            "answer_type",
            "source",
        ]
