from django.urls import path

from .views import DiscordUserSyncView, RandomProblemView

urlpatterns = [
    path("problems/random/", RandomProblemView.as_view()),
    path("discord-users/sync/", DiscordUserSyncView.as_view()),
]
