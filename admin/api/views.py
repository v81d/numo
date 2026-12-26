from rest_framework import status
from rest_framework.response import Response
from rest_framework.views import APIView

from accounts.models import DiscordUser
from puzzles.models import Problem

from .permissions import IsBot
from .serializers import ProblemSerializer


class DiscordUserSyncView(APIView):
    permission_classes = [IsBot]

    def post(self, request):
        discord_user_id = request.data["discord_user_id"]

        user, created = DiscordUser.objects.update_or_create(
            discord_user_id=discord_user_id,
        )

        return Response(
            {
                "id": user.id,  # pyright: ignore[reportAttributeAccessIssue]
                "discord_user_id": user.discord_user_id,
                "created": created,
            }
        )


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
