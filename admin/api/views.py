from rest_framework import status
from rest_framework.response import Response
from rest_framework.views import APIView

from puzzles.models import Problem

from .permissions import IsBot
from .serializers import ProblemSerializer


class RandomProblemView(APIView):
    permission_classes = [IsBot]

    def get(self, request):
        # get all active problems in random order
        problem = Problem.objects.filter(active=True).order_by("?").first()

        if problem is None:
            # INFO: https://www.django-rest-framework.org/api-guide/exceptions
            # use "detail" for error messages
            return Response(
                {"detail": "No active problems available."},
                status=status.HTTP_404_NOT_FOUND,
            )

        serializer = ProblemSerializer(
            problem,
            context={"request": request},
        )

        return Response(serializer.data)
