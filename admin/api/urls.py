from django.urls import path

from .views import RandomProblemView

urlpatterns = [
    path("problems/random/", RandomProblemView.as_view()),
]
