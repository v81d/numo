from rest_framework import generics
from rest_framework.exceptions import NotFound
from rest_framework.response import Response
from rest_framework.views import APIView

from accounts.models import DiscordUser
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


class CollectionListView(generics.ListAPIView):
    permission_classes = [IsBot]
    serializer_class = CollectionSerializer

    def get_queryset(self):
        parent_collection_id = self.request.query_params.get("parent_collection_id")

        if parent_collection_id:
            parent_collection = Collection.objects.filter(
                pk=parent_collection_id
            ).first()

            if parent_collection is None:
                raise NotFound("Parent collection not found.")

            return Collection.objects.filter(pk=parent_collection.pk)

        return Collection.objects.filter(parents__isnull=True).distinct()


class RandomProblemView(APIView):
    permission_classes = [IsBot]

    def get(self, request):
        collection_id = request.query_params.get("collection_id")

        # get all active problems
        problems = Problem.objects.filter(active=True)

        if collection_id:
            collection = Collection.objects.filter(pk=collection_id).first()
            if collection is None:
                raise NotFound("Collection not found.")

            # include child collections
            collection_ids = get_descendant_collection_ids(collection)
            collection_ids.add(collection.pk)

            problems = problems.filter(collections__id__in=collection_ids).distinct()

        problem = problems.order_by("?").first()

        if problem is None:
            # INFO: https://www.django-rest-framework.org/api-guide/exceptions
            # use "detail" for error messages
            raise NotFound("No active problems available.")

        serializer = ProblemSerializer(
            problem,
            context={"request": request},
        )

        return Response(serializer.data)
