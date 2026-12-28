from rest_framework import viewsets
from rest_framework.decorators import action
from rest_framework.exceptions import NotFound
from rest_framework.response import Response
from rest_framework.views import APIView

from accounts.models import DiscordGuild, DiscordUser
from puzzles.answers import check_problem_answer
from puzzles.models import Collection, Problem

from .permissions import IsBot
from .serializers import CollectionSerializer, ProblemSerializer


def get_descendant_collection_ids(collection):
    relationships = Collection.objects.values_list(
        "id",
        "parents__id",
    )

    children_by_parent = {}

    for child_id, parent_id in relationships:
        if parent_id is not None:
            children_by_parent.setdefault(parent_id, []).append(child_id)

    descendants = set()
    pending = list(children_by_parent.get(collection.pk, []))

    while pending:
        child_id = pending.pop()

        if child_id in descendants:
            continue

        descendants.add(child_id)
        pending.extend(children_by_parent.get(child_id, []))

    return descendants


class DiscordGuildSyncView(APIView):
    permission_classes = [IsBot]
    throttle_scope = "api"

    def post(self, request):
        discord_guild_id = request.body["guild_id"]

        guild, created = DiscordGuild.objects.update_or_create(
            discord_guild_id=discord_guild_id,
        )

        return Response()


class DiscordUserSyncView(APIView):
    permission_classes = [IsBot]
    throttle_scope = "api"

    def post(self, request):
        discord_user_id = request.headers["X-Discord-User-ID"]

        user, created = DiscordUser.objects.update_or_create(
            discord_user_id=discord_user_id,
        )

        return Response()


class CollectionViewSet(viewsets.ReadOnlyModelViewSet):
    permission_classes = [IsBot]
    serializer_class = CollectionSerializer
    queryset = Collection.objects.all()
    throttle_scope = "api"


class ProblemViewSet(viewsets.ReadOnlyModelViewSet):
    authentication_classes = []
    permission_classes = [IsBot]
    serializer_class = ProblemSerializer
    queryset = Problem.objects.filter(active=True)
    throttle_scope = "api"

    @action(detail=False, methods=["get"])
    def random(self, request):
        collection_id = request.query_params.get("collection_id")

        problems = self.get_queryset()

        if collection_id:
            collection = Collection.objects.filter(pk=collection_id).first()

            if collection is None:
                raise NotFound("The collection does not exist.")

            collection_ids = get_descendant_collection_ids(collection)
            collection_ids.add(collection.pk)

            problems = problems.filter(collections__id__in=collection_ids).distinct()

        problem = problems.order_by("?").first()

        if problem is None:
            raise NotFound("No active problems available.")

        serializer = self.get_serializer(problem)

        return Response(serializer.data)

    @action(detail=True, methods=["post"], throttle_scope="problem_submit")
    def submit(self, request, pk=None):
        problem = self.get_object()
        is_correct = check_problem_answer(problem, request.data)
        return Response({"is_correct": is_correct})
