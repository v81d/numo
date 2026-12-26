from django.urls import path

from .views import CollectionListView, DiscordUserSyncView, RandomProblemView

urlpatterns = [
    path("collections/", CollectionListView.as_view()),
    path("problems/random/", RandomProblemView.as_view()),
    path("discord-users/sync/", DiscordUserSyncView.as_view()),
]
