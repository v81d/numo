from django.contrib import admin

from .models import DiscordGuild, DiscordUser

admin.site.register(DiscordUser)
admin.site.register(DiscordGuild)
