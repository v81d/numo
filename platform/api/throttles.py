from rest_framework.throttling import ScopedRateThrottle


class DiscordUserScopedRateThrottle(ScopedRateThrottle):
    def get_cache_key(self, request, view):
        discord_user_id = request.headers.get("X-Discord-User-ID")

        if not discord_user_id and isinstance(request.data, dict):
            discord_user_id = request.data.get("discord_user_id")

        if not discord_user_id:
            return super().get_cache_key(request, view)

        return self.cache_format % {
            "scope": self.scope,
            "ident": discord_user_id,
        }
