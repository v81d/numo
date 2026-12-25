from django.contrib import admin

from .models import DiscordGuild, DiscordUser, GuildMembership

admin.site.register(DiscordUser)
admin.site.register(DiscordGuild)
admin.site.register(GuildMembership)
