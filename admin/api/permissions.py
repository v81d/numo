import secrets

from django.conf import settings
from rest_framework.permissions import BasePermission
from rest_framework.request import Request
from rest_framework.views import APIView


class IsBot(BasePermission):
    def has_permission(self, request: Request, view: APIView) -> bool:
        # make sure the token in the request is the same as the configured token
        provided = request.headers.get("Authorization", "")
        expected = f"Bearer {settings.BOT_API_TOKEN}"
        return secrets.compare_digest(provided, expected)
