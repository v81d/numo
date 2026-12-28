from django.urls import include, path
from rest_framework.routers import DefaultRouter

from .views import (
    CollectionViewSet,
    DiscordGuildSyncView,
    DiscordUserSyncView,
    ProblemViewSet,
)

router = DefaultRouter()
router.register("collections", CollectionViewSet)
router.register("problems", ProblemViewSet)

urlpatterns = [
    path("", include(router.urls)),
    path("discord/users/sync/", DiscordUserSyncView.as_view()),
    path("discord/guilds/sync/", DiscordGuildSyncView.as_view()),
]
