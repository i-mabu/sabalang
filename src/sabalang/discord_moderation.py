# 📌 実Discord接続のサーバー管理操作
"""モデレーション・構造・スレッド・管理・メディア・音声の操作群。

操作の種類ごとに分けたミックスインを合成して ModerationMixin
を返す。共有状態は ctx 経由で読む。
"""

import asyncio
from datetime import timedelta
from pathlib import Path
from types import SimpleNamespace
from typing import Any

from .discord_context import BotContext
from .discord_views import (
    _AuditLogEntryView,
    _AutoModRuleView,
    _ChannelView,
    _EmojiView,
    _ForumTagView,
    _InviteView,
    _MemberView,
    _MessageView,
    _RoleView,
    _ScheduledEventView,
    _SoundboardSoundView,
    _StageInstanceView,
    _StickerView,
    _ThreadView,
    _WebhookView,
    _permission_names,
    _read_file_or_error,
    _unwrap,
    _view_kwargs,
    _write_file_or_error,
)
from .errors import SabaError
from .logbook import log_message
from .media import (
    AUDIO_FILE_EXTENSIONS,
    DEFAULT_DOWNLOAD_SIZE,
    IMAGE_EXTENSIONS,
    MAX_ATTACHMENT_SIZE,
    SEND_EXTENSIONS,
    LocalFile,
    extension_of,
    guess_content_type,
    image_info as media_image_info,
    make_image_bytes,
    frame_image_bytes,
    quote_image_bytes,
    overlay_image_bytes,
    process_image_bytes,
    validate_relative_path,
)
from .stt import SpeechToText, Transcript
from .tts import TextToSpeech


# 📌 操作ミックスイン生成
def make_moderation_mixin(ctx: BotContext) -> Any:
    """種類別ミックスインを合成した ModerationMixin を作る。"""
    # 💡 サーバー・メンバー・メッセージの基本操作
    class _ModerationCoreMixin:
        # 💡 外部コマンドは別スレッドで実行する
        _external_in_thread = True

        def _guild_raw(self) -> Any:
            return None

        def execution_log(self, text: str) -> None:
            log_message("info", text)

        def tts_speakers(self) -> list[dict[str, Any]]:
            return TextToSpeech.from_env().list_speakers()

        def run_external(self, decl: Any, args: list[str],
                         input_text: str,
                         timeout_seconds: float | None
                         ) -> dict[str, Any]:
            from .extras import run_external_command
            base = None
            entry = getattr(ctx.program, "entry_file", None)
            if entry:
                base = Path(entry).resolve().parent
            return run_external_command(
                decl, args, input_text, timeout_seconds, cwd=base)

        def _reason(options: dict[str, Any]) -> str | None:
            return str(options.get("reason") or "") or None

        async def leave_guild(self, guild: Any,
                              options: dict[str, Any]) -> None:
            # 💡 Discord側に理由欄は無いため、理由はログにだけ残す。
            # 対象は実行部で現在のサーバーに絞ってある
            raw = _unwrap(guild)
            if raw is None or not hasattr(raw, "leave"):
                raise SabaError(
                    "退出するサーバーが見つかりませんでした。")
            await raw.leave()
            log_message(
                "warn",
                "サーバーから退出しました: "
                f"{getattr(raw, 'name', '')} "
                f"({getattr(raw, 'id', '')}) 理由: "
                f"{options.get('reason', '')}")

        async def kick(self, member: Any, options: dict[str, Any]) -> None:
            await _unwrap(member).kick(reason=self._reason(options))

        async def ban(self, member: Any, options: dict[str, Any]) -> None:
            guild = self._guild_raw()
            await guild.ban(
                _unwrap(member), reason=self._reason(options),
                delete_message_days=int(options.get("delete_days", 0)))

        async def unban(self, user: Any, options: dict[str, Any]) -> None:
            await self._guild_raw().unban(
                _unwrap(user), reason=self._reason(options))

        async def timeout(self, member: Any,
                          options: dict[str, Any]) -> None:
            await _unwrap(member).timeout(
                timedelta(minutes=float(options["duration_minutes"])),
                reason=self._reason(options))

        async def remove_timeout(self, member: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(member).timeout(
                None, reason=self._reason(options))

        async def add_role(self, member: Any, role: Any,
                           options: dict[str, Any]) -> None:
            await _unwrap(member).add_roles(
                _unwrap(role), reason=self._reason(options))

        async def remove_role(self, member: Any, role: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(member).remove_roles(
                _unwrap(role), reason=self._reason(options))

        async def delete_role(self, role: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(role).delete(reason=self._reason(options))

        async def delete_channel(self, channel: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(channel).delete(reason=self._reason(options))

        async def rename_channel(self, channel: Any, name: str,
                                 options: dict[str, Any]) -> None:
            await _unwrap(channel).edit(
                name=name, reason=self._reason(options))

        async def set_topic(self, channel: Any, topic: str,
                            options: dict[str, Any]) -> None:
            await _unwrap(channel).edit(
                topic=topic, reason=self._reason(options))

        async def pin(self, message: Any, options: dict[str, Any]) -> None:
            await _unwrap(message).pin(reason=self._reason(options))

        async def unpin(self, message: Any,
                        options: dict[str, Any]) -> None:
            await _unwrap(message).unpin(reason=self._reason(options))

        async def delete_message(self, message: Any,
                                 options: dict[str, Any]) -> None:
            delay = options.get("delay")
            await _unwrap(message).delete(
                delay=float(delay) if delay else None)

        async def edit_message(self, message: Any,
                               payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            view = ctx.make_view(payload)
            sent = await _unwrap(message).edit(
                view=view, **await ctx.edit_kwargs(payload))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def typing(self, channel: Any) -> None:
            await _unwrap(channel).typing()

        async def fetch_message(self, channel: Any,
                                message_id: str) -> Any:
            try:
                found = await _unwrap(channel).fetch_message(
                    int(message_id))
            except Exception as exc:
                if type(exc).__name__ == "NotFound":
                    return None
                raise
            return _MessageView(found)

        async def fetch_messages(self, channel: Any, limit: int,
                                 options: dict[str, Any]) -> list[Any]:
            raw_channel = _unwrap(channel)
            kwargs: dict[str, Any] = {}
            for key in ("before", "after"):
                if options.get(key) is not None:
                    kwargs[key] = _unwrap(options[key])
            # 💡 絞り込みがあるときは多めに読んでから絞る（上限200件）
            scan = 200 if (options.get("from")
                           or options.get("contains")) else limit
            found = []
            async for message in raw_channel.history(
                    limit=scan, **kwargs):
                sender = options.get("from")
                if sender is not None and str(
                        message.author.id) != str(
                        getattr(sender, "id", "")):
                    continue
                contains = options.get("contains")
                if contains and contains not in (
                        getattr(message, "content", "") or ""):
                    continue
                found.append(_MessageView(message))
                if len(found) >= limit:
                    break
            return found

        async def purge_messages(self, channel: Any,
                                 options: dict[str, Any]) -> int:
            raw_channel = _unwrap(channel)
            limit = int(options["limit"])

            def check(message: Any) -> bool:
                # 💡 ピン留めは安全側として残す
                if getattr(message, "pinned", False):
                    return False
                sender = options.get("from")
                if sender is not None and str(
                        message.author.id) != str(
                        getattr(sender, "id", "")):
                    return False
                contains = options.get("contains")
                if contains and contains not in (
                        getattr(message, "content", "") or ""):
                    return False
                return True

            kwargs: dict[str, Any] = {
                "limit": limit, "check": check,
                "reason": self._reason(options)}
            for key in ("before", "after"):
                if options.get(key) is not None:
                    kwargs[key] = _unwrap(options[key])
            deleted = await raw_channel.purge(**kwargs)
            return len(deleted)

        async def end_poll(self, message: Any,
                           options: dict[str, Any]) -> None:
            await _unwrap(message).end_poll()

        async def add_reaction(self, message: Any, emoji: str,
                               options: dict[str, Any]) -> None:
            await _unwrap(message).add_reaction(emoji)

        async def remove_reaction(self, message: Any, emoji: str,
                                  options: dict[str, Any]) -> None:
            await _unwrap(message).remove_reaction(emoji, ctx.client.user)

        async def clear_reactions(self, message: Any,
                                  options: dict[str, Any]) -> None:
            await _unwrap(message).clear_reactions()

        async def send_dm(self, member: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            view = ctx.make_view(payload)
            sent = await _unwrap(member).send(
                **_view_kwargs(view), **await ctx.payload_kwargs(payload, reference=True))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def set_presence(self, status: str, activity: str,
                               text: str, url: str = "") -> None:
            status_map = {
                "online": ctx.discord.Status.online,
                "idle": ctx.discord.Status.idle,
                "dnd": ctx.discord.Status.dnd,
                "invisible": ctx.discord.Status.invisible,
                "offline": ctx.discord.Status.offline,
            }
            activity_obj = None
            if activity == "playing":
                activity_obj = ctx.discord.Game(name=text)
            elif activity == "streaming":
                activity_obj = ctx.discord.Streaming(name=text, url=url)
            elif activity in {"listening", "watching", "competing"}:
                activity_obj = ctx.discord.Activity(
                    type=getattr(ctx.discord.ActivityType, activity),
                    name=text)
            elif activity == "custom":
                activity_obj = ctx.discord.CustomActivity(name=text)
            await ctx.client.change_presence(
                status=status_map.get(status, ctx.discord.Status.online),
                activity=activity_obj)
            ctx.bot_info.status = status
            ctx.bot_info.activity = text if activity not in {
                "", "none"} else ""

    # 💡 ロール・チャンネル・招待・Webhookの構造操作
    class _GuildStructureMixin:
        async def set_nickname(self, member: Any, nickname: str,
                               options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                nick=nickname or None, reason=self._reason(options))

        async def edit_role(self, role: Any,
                            options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "color" in options:
                kwargs["color"] = ctx.discord.Color(
                    int(str(options["color"]).lstrip("#"), 16))
            if "position" in options:
                kwargs["position"] = int(options["position"])
            if "hoist" in options:
                kwargs["hoist"] = bool(options["hoist"])
            if "mentionable" in options:
                kwargs["mentionable"] = bool(options["mentionable"])
            if "permissions" in options:
                kwargs["permissions"] = ctx.discord.Permissions(
                    **{name: True for name in options["permissions"]})
            await _unwrap(role).edit(
                reason=self._reason(options), **kwargs)

        async def edit_channel(self, channel: Any,
                               options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {}
            for key in ("name", "topic", "position", "nsfw"):
                if key in options:
                    kwargs[key] = options[key]
            if "default_sort_order" in options:
                kwargs["default_sort_order"] = getattr(
                    ctx.discord.ForumOrderType,
                    options["default_sort_order"])
            if "default_layout" in options:
                kwargs["default_layout"] = getattr(
                    ctx.discord.ForumLayoutType,
                    options["default_layout"])
            if "require_tag" in options:
                kwargs["require_tag"] = bool(
                    options["require_tag"])
            if "default_thread_slowmode" in options:
                kwargs["default_thread_slowmode_delay"] = int(
                    options["default_thread_slowmode"])
            if "default_reaction_emoji" in options:
                emoji = options["default_reaction_emoji"]
                kwargs["default_reaction_emoji"] = (
                    ctx.discord.PartialEmoji.from_str(emoji)
                    if isinstance(emoji, str) and emoji else None)
            if "slowmode_delay" in options:
                kwargs["slowmode_delay"] = int(
                    options["slowmode_delay"])
            if "category" in options:
                category = options["category"]
                kwargs["category"] = (
                    _unwrap(category) if category is not None else None)
            await _unwrap(channel).edit(
                reason=self._reason(options), **kwargs)

        async def set_channel_overwrite(
                self, channel: Any, target: Any,
                options: dict[str, Any]) -> None:
            overwrite_kwargs: dict[str, bool] = {}
            for name in options.get("allow", []):
                overwrite_kwargs[name] = True
            for name in options.get("deny", []):
                overwrite_kwargs[name] = False
            await _unwrap(channel).set_permissions(
                _unwrap(target),
                overwrite=ctx.discord.PermissionOverwrite(
                    **overwrite_kwargs),
                reason=self._reason(options))

        async def clear_channel_overwrite(
                self, channel: Any, target: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(channel).set_permissions(
                _unwrap(target), overwrite=None,
                reason=self._reason(options))

        async def create_dm(self, member: Any) -> Any:
            channel = await _unwrap(member).create_dm()
            return _ChannelView(channel)

        async def fetch_member(self, guild: Any,
                               member_id: str) -> Any:
            try:
                found = await _unwrap(guild).fetch_member(
                    int(member_id))
            except Exception as exc:
                if type(exc).__name__ == "NotFound":
                    return None
                raise
            return _MemberView(found)

        async def search_members(self, guild: Any, query: str,
                                 limit: int) -> list[Any]:
            found = await _unwrap(guild).query_members(
                query=query, limit=limit)
            return [_MemberView(member) for member in found]

        async def list_members(self, guild: Any,
                               limit: int) -> list[Any]:
            found = []
            async for member in _unwrap(guild).fetch_members(
                    limit=limit):
                found.append(_MemberView(member))
            return found

        async def create_invite(self, channel: Any,
                                options: dict[str, Any]) -> Any:
            invite = await _unwrap(channel).create_invite(
                max_age=int(options.get("max_age", 86400)),
                max_uses=int(options.get("max_uses", 0)),
                temporary=bool(options.get("temporary", False)),
                unique=bool(options.get("unique", True)),
                reason=self._reason(options))
            return _InviteView(invite)

        async def list_invites(self, target: Any) -> list[Any]:
            invites = await _unwrap(target).invites()
            return [_InviteView(invite) for invite in invites]

        async def delete_invite(self, invite: Any,
                                options: dict[str, Any]) -> None:
            if isinstance(invite, str):
                code = invite.rstrip("/").rsplit("/", 1)[-1]
                found = await ctx.client.fetch_invite(code)
                await found.delete(reason=self._reason(options))
            else:
                await _unwrap(invite).delete(
                    reason=self._reason(options))

        async def create_webhook(self, channel: Any, name: str,
                                 options: dict[str, Any]) -> Any:
            webhook = await _unwrap(channel).create_webhook(
                name=name, reason=self._reason(options))
            return _WebhookView(webhook)

        async def list_webhooks(self, target: Any) -> list[Any]:
            webhooks = await _unwrap(target).webhooks()
            return [_WebhookView(hook) for hook in webhooks]

        async def delete_webhook(self, webhook: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(webhook).delete(
                reason=self._reason(options))

        async def edit_webhook(self, webhook: Any,
                               options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {}
            if "name" in options:
                kwargs["name"] = options["name"]
            await _unwrap(webhook).edit(
                reason=self._reason(options), **kwargs)

        async def send_webhook(self, webhook: Any,
                               payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            if payload.get("stickers"):
                raise SabaError(
                    "Webhook ではステッカーを送れません。")
            view = ctx.make_view(payload)
            kwargs = await ctx.payload_kwargs(payload)
            if payload.get("username"):
                kwargs["username"] = payload["username"]
            if payload.get("avatar_url"):
                kwargs["avatar_url"] = payload["avatar_url"]
            sent = await _unwrap(webhook).send(
                **_view_kwargs(view), wait=True, **kwargs)
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def create_role(self, guild: Any, name: str,
                              color: str,
                              options: dict[str, Any] | None = None
                              ) -> Any:
            options = options or {}
            kwargs: dict[str, Any] = {"name": name}
            if color:
                kwargs["color"] = ctx.discord.Color(
                    int(color.lstrip("#"), 16))
            if "permissions" in options:
                kwargs["permissions"] = ctx.discord.Permissions(
                    **{n: True for n in options["permissions"]})
            if "hoist" in options:
                kwargs["hoist"] = bool(options["hoist"])
            if "mentionable" in options:
                kwargs["mentionable"] = bool(options["mentionable"])
            kwargs["reason"] = self._reason(options)
            created = await _unwrap(guild).create_role(**kwargs)
            if "position" in options:
                await created.edit(
                    position=int(options["position"]),
                    reason=self._reason(options))
            return _RoleView(created)

        async def create_channel(self, guild: Any, name: str,
                                 channel_type: str,
                                 options: dict[str, Any] | None = None
                                 ) -> Any:
            options = options or {}
            raw_guild = _unwrap(guild)
            kwargs: dict[str, Any] = {}
            if options.get("category") is not None:
                kwargs["category"] = _unwrap(options["category"])
            if "position" in options:
                kwargs["position"] = int(options["position"])
            kwargs["reason"] = self._reason(options)
            if channel_type == "voice":
                if "bitrate" in options:
                    kwargs["bitrate"] = int(options["bitrate"])
                if "user_limit" in options:
                    kwargs["user_limit"] = int(options["user_limit"])
                created = await raw_guild.create_voice_channel(
                    name, **kwargs)
            elif channel_type == "stage_voice":
                created = await raw_guild.create_stage_channel(
                    name, **kwargs)
            elif channel_type == "category":
                created = await raw_guild.create_category(name, **kwargs)
            elif channel_type in {"forum", "media"}:
                if "topic" in options:
                    kwargs["topic"] = options["topic"]
                if "slowmode_delay" in options:
                    kwargs["default_thread_slowmode_delay"] = int(
                        options["slowmode_delay"])
                if "default_thread_slowmode" in options:
                    kwargs["default_thread_slowmode_delay"] = int(
                        options["default_thread_slowmode"])
                if "nsfw" in options:
                    kwargs["nsfw"] = bool(options["nsfw"])
                if "default_sort_order" in options:
                    kwargs["default_sort_order"] = getattr(
                        ctx.discord.ForumOrderType,
                        options["default_sort_order"])
                if "default_layout" in options:
                    kwargs["default_layout"] = getattr(
                        ctx.discord.ForumLayoutType,
                        options["default_layout"])
                if "require_tag" in options:
                    kwargs["require_tag"] = bool(
                        options["require_tag"])
                if "default_reaction_emoji" in options:
                    emoji = options["default_reaction_emoji"]
                    kwargs["default_reaction_emoji"] = (
                        ctx.discord.PartialEmoji.from_str(emoji)
                        if isinstance(emoji, str) and emoji
                        else None)
                # 💡 mediaはcreate_forum(media=True)で作る
                # 💡 （create_media_channelはdiscord.pyに無い）
                if channel_type == "media":
                    kwargs["media"] = True
                created = await raw_guild.create_forum(
                    name, **kwargs)
            else:
                if "topic" in options:
                    kwargs["topic"] = options["topic"]
                if "slowmode_delay" in options:
                    kwargs["slowmode_delay"] = int(
                        options["slowmode_delay"])
                if "nsfw" in options:
                    kwargs["nsfw"] = bool(options["nsfw"])
                created = await raw_guild.create_text_channel(
                    name, **kwargs)
                if channel_type == "news":
                    await created.edit(
                        type=ctx.discord.ChannelType.news,
                        reason=self._reason(options))
            return _ChannelView(created)

    # 💡 スレッド・フォーラム・ステージの操作
    class _ThreadStageMixin:
        # 📌 素材ファイル（Botフォルダ内だけ）
        def _read_asset(self, source: str,
                        max_bytes: int) -> bytes:
            path = (ctx.audio_base / source).resolve()
            if not path.is_relative_to(ctx.audio_base):
                raise SabaError(
                    "ファイルのパスはBotフォルダ内の相対パスに"
                    "してください。")
            if not path.is_file():
                raise SabaError(
                    f"ファイル {source} が見つかりません。"
                    "Botフォルダからの相対パスを確認してください。")
            if path.stat().st_size > max_bytes:
                raise SabaError(
                    f"ファイル {source} が大きすぎます"
                    f"（{max_bytes}バイトまで）。")
            return _read_file_or_error(source, path, "素材ファイル")

        def _resolve_tags(self, channel: Any,
                          tags: list[Any]) -> list[Any]:
            raw_channel = _unwrap(channel)
            parent = getattr(raw_channel, "parent", None) or raw_channel
            available = list(
                getattr(parent, "available_tags", []) or [])
            resolved = []
            for tag in tags:
                if isinstance(tag, str):
                    found = next(
                        (item for item in available
                         if tag in {str(getattr(item, "id", "")),
                                    str(getattr(item, "name", ""))}),
                        None)
                    if found is None:
                        raise SabaError(
                            f"フォーラムタグ {tag} が見つかりません。"
                            "list_forum_tags で確認してください。")
                    resolved.append(found)
                else:
                    resolved.append(_unwrap(tag))
            return resolved

        # 📌 スレッド・フォーラム・ステージ（実Discord）
        async def create_thread(self, channel: Any, name: str,
                                options: dict[str, Any]) -> Any:
            kwargs: dict[str, Any] = {
                "name": name, "reason": self._reason(options)}
            if options.get("message") is not None:
                kwargs["message"] = _unwrap(options["message"])
            if "auto_archive_minutes" in options:
                kwargs["auto_archive_duration"] = int(
                    options["auto_archive_minutes"])
            if "slowmode_delay" in options:
                kwargs["slowmode_delay"] = int(
                    options["slowmode_delay"])
            if "invitable" in options:
                kwargs["invitable"] = bool(options["invitable"])
            if options.get("private"):
                kwargs["type"] = ctx.discord.ChannelType.private_thread
            created = await _unwrap(channel).create_thread(**kwargs)
            return _ThreadView(created)

        async def create_forum_post(
                self, channel: Any, name: str, content: str,
                options: dict[str, Any]) -> Any:
            kwargs: dict[str, Any] = {
                "name": name, "content": content,
                "allowed_mentions": ctx.discord.AllowedMentions.none(),
                "reason": self._reason(options)}
            if "auto_archive_minutes" in options:
                kwargs["auto_archive_duration"] = int(
                    options["auto_archive_minutes"])
            if "slowmode_delay" in options:
                kwargs["slowmode_delay"] = int(
                    options["slowmode_delay"])
            if options.get("tags"):
                kwargs["applied_tags"] = self._resolve_tags(
                    channel, options["tags"])
            created = await _unwrap(channel).create_thread(**kwargs)
            # 💡 フォーラム投稿は ThreadWithMessage で返る
            thread = getattr(created, "thread", created)
            return _ThreadView(thread)

        async def list_threads(self, target: Any,
                               limit: int = 100) -> list[Any]:
            raw_target = _unwrap(target)
            threads = list(getattr(raw_target, "threads", []) or [])
            if not threads and hasattr(raw_target, "active_threads"):
                threads = await raw_target.active_threads()
            return [_ThreadView(thread) for thread in threads[:limit]]

        def find_thread(self, guild: Any, wanted: str) -> Any:
            found = self._find(_unwrap(guild).threads, wanted)
            return _ThreadView(found) if found is not None else None

        async def create_forum_tag(
                self, channel: Any, name: str,
                options: dict[str, Any]) -> Any:
            emoji = options.get("emoji") or None
            if isinstance(emoji, str) and emoji:
                emoji = ctx.discord.PartialEmoji.from_str(emoji)
            tag = await _unwrap(channel).create_tag(
                name=name, emoji=emoji,
                moderated=bool(options.get("moderated", False)),
                reason=self._reason(options))
            return _ForumTagView(tag, _unwrap(channel))

        async def list_forum_tags(self, channel: Any) -> list[Any]:
            raw_channel = _unwrap(channel)
            return [_ForumTagView(tag, raw_channel) for tag in
                    getattr(raw_channel, "available_tags", []) or []]

        async def edit_forum_tag(self, tag: Any,
                                 options: dict[str, Any]) -> None:
            raw_tag = _unwrap(tag)
            parent = getattr(tag, "_channel", None)
            edit = getattr(raw_tag, "edit", None)
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "moderated" in options:
                kwargs["moderated"] = bool(options["moderated"])
            if "emoji" in options:
                emoji = options["emoji"]
                kwargs["emoji"] = (
                    ctx.discord.PartialEmoji.from_str(emoji)
                    if isinstance(emoji, str) and emoji else None)
            if callable(edit):
                await edit(**kwargs)
            elif parent is not None:
                # 💡 ForumTag.editは無いためタグ一覧の編集で代用する
                current = list(
                    getattr(parent, "available_tags", []) or [])
                updated = []
                for item in current:
                    if int(getattr(item, "id", 0) or 0) == int(
                            getattr(raw_tag, "id", 0) or 0):
                        updated.append(ctx.discord.ForumTag(
                            name=kwargs.get(
                                "name",
                                str(getattr(item, "name", ""))),
                            emoji=kwargs.get(
                                "emoji",
                                getattr(item, "emoji", None)),
                            moderated=kwargs.get(
                                "moderated",
                                bool(getattr(
                                    item, "moderated", False))),
                            id=int(getattr(item, "id", 0) or 0)))
                    else:
                        updated.append(item)
                await parent.edit(
                    available_tags=updated,
                    reason=self._reason(options))
            else:
                raise SabaError(
                    "この discord.py ではフォーラムタグを"
                    "編集できません。discord.py 2.7 以上へ"
                    "更新してください。")

        async def delete_forum_tag(
                self, tag: Any,
                options: dict[str, Any]) -> None:
            raw_tag = _unwrap(tag)
            parent = getattr(tag, "_channel", None)
            delete = getattr(raw_tag, "delete", None)
            if callable(delete):
                await delete(reason=self._reason(options))
            elif parent is not None:
                current = [
                    item for item in
                    getattr(parent, "available_tags", []) or []
                    if int(getattr(item, "id", 0) or 0) != int(
                        getattr(raw_tag, "id", 0) or 0)]
                await parent.edit(
                    available_tags=current,
                    reason=self._reason(options))
            else:
                raise SabaError(
                    "この discord.py ではフォーラムタグを"
                    "削除できません。discord.py 2.7 以上へ"
                    "更新してください。")

        async def join_thread(self, thread: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(thread).join()

        async def leave_thread(self, thread: Any,
                               options: dict[str, Any]) -> None:
            await _unwrap(thread).leave()

        async def add_thread_member(
                self, thread: Any, member: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(thread).add_user(_unwrap(member))

        async def remove_thread_member(
                self, thread: Any, member: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(thread).remove_user(_unwrap(member))

        async def archive_thread(self, thread: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(thread).edit(
                archived=True, reason=self._reason(options))

        async def unarchive_thread(self, thread: Any,
                                   options: dict[str, Any]) -> None:
            await _unwrap(thread).edit(
                archived=False, reason=self._reason(options))

        async def lock_thread(self, thread: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(thread).edit(
                locked=True, reason=self._reason(options))

        async def unlock_thread(self, thread: Any,
                                options: dict[str, Any]) -> None:
            await _unwrap(thread).edit(
                locked=False, reason=self._reason(options))

        async def edit_thread(self, thread: Any,
                              options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {}
            for key in ("name", "archived", "locked", "invitable",
                        "pinned"):
                if key in options:
                    kwargs[key] = options[key]
            if "slowmode_delay" in options:
                kwargs["slowmode_delay"] = int(
                    options["slowmode_delay"])
            if "auto_archive_minutes" in options:
                kwargs["auto_archive_duration"] = int(
                    options["auto_archive_minutes"])
            if "tags" in options:
                kwargs["applied_tags"] = self._resolve_tags(
                    thread, options["tags"])
            await _unwrap(thread).edit(
                reason=self._reason(options), **kwargs)

        async def delete_thread(self, thread: Any,
                                options: dict[str, Any]) -> None:
            await _unwrap(thread).delete(
                reason=self._reason(options))

        async def add_thread_tags(
                self, thread: Any, tags: list[Any],
                options: dict[str, Any]) -> None:
            await _unwrap(thread).add_tags(
                *self._resolve_tags(thread, tags),
                reason=self._reason(options))

        async def remove_thread_tags(
                self, thread: Any, tags: list[Any],
                options: dict[str, Any]) -> None:
            await _unwrap(thread).remove_tags(
                *self._resolve_tags(thread, tags),
                reason=self._reason(options))

        async def set_thread_tags(
                self, thread: Any, tags: list[Any],
                options: dict[str, Any]) -> None:
            await _unwrap(thread).edit(
                applied_tags=self._resolve_tags(thread, tags),
                reason=self._reason(options))

        async def crosspost(self, message: Any,
                            options: dict[str, Any]) -> None:
            await _unwrap(message).publish()

        async def start_stage(self, channel: Any, topic: str,
                              options: dict[str, Any]) -> Any:
            kwargs: dict[str, Any] = {
                "topic": topic,
                "privacy_level": ctx.discord.PrivacyLevel.guild_only,
                "send_start_notification": bool(
                    options.get("send_start_notification", False)),
                "reason": self._reason(options)}
            if options.get("scheduled_event") is not None:
                kwargs["scheduled_event"] = _unwrap(
                    options["scheduled_event"])
            instance = await _unwrap(channel).create_instance(
                **kwargs)
            return _StageInstanceView(instance)

        async def stage_instance(self, channel: Any) -> Any:
            raw_channel = _unwrap(channel)
            instance = getattr(raw_channel, "instance", None)
            if instance is None:
                try:
                    instance = await raw_channel.fetch_instance()
                except Exception as exc:
                    if type(exc).__name__ == "NotFound":
                        return None
                    raise
            return (_StageInstanceView(instance)
                    if instance is not None else None)

        def _stage_raw(self, target: Any) -> Any:
            raw_target = _unwrap(target)
            instance = getattr(raw_target, "instance", None)
            return instance if instance is not None else raw_target

        async def edit_stage(self, target: Any,
                             options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {}
            if "topic" in options:
                kwargs["topic"] = options["topic"]
            if "privacy" in options:
                kwargs["privacy_level"] = (
                    ctx.discord.PrivacyLevel.guild_only)
            await self._stage_raw(target).edit(
                reason=self._reason(options), **kwargs)

        async def end_stage(self, target: Any,
                            options: dict[str, Any]) -> None:
            await self._stage_raw(target).delete(
                reason=self._reason(options))

        async def invite_speaker(
                self, member: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                suppress=False, reason=self._reason(options))

        async def move_to_audience(
                self, member: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                suppress=True, reason=self._reason(options))

    # 💡 イベント・AutoMod・サーバー設定・絵文字等の管理操作
    class _GuildAdminMixin:
        # 📌 スケジュールイベント・監査ログ・AutoMod（実Discord）
        def _scheduled_kwargs(self, options: dict[str, Any]
                              ) -> dict[str, Any]:
            kwargs: dict[str, Any] = {}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "description" in options:
                kwargs["description"] = options["description"]
            if "location" in options:
                kwargs["location"] = options["location"]
            if "channel" in options:
                channel = options["channel"]
                kwargs["channel"] = (
                    _unwrap(channel) if channel is not None else None)
            if "start_at" in options:
                kwargs["start_time"] = options["start_at"]
            if "end_at" in options:
                kwargs["end_time"] = options["end_at"]
            if "entity_type" in options:
                kwargs["entity_type"] = getattr(
                    ctx.discord.EntityType, options["entity_type"])
            if "privacy" in options:
                kwargs["privacy_level"] = (
                    ctx.discord.PrivacyLevel.guild_only)
            if "image" in options and options["image"]:
                kwargs["image"] = self._read_asset(
                    options["image"], 10_000_000)
            if options.get("clear_image"):
                kwargs["image"] = None
            kwargs["reason"] = self._reason(options)
            return kwargs

        async def create_scheduled_event(
                self, guild: Any, name: str,
                options: dict[str, Any]) -> Any:
            kwargs = self._scheduled_kwargs(options)
            kwargs["name"] = name
            kwargs.setdefault(
                "privacy_level", ctx.discord.PrivacyLevel.guild_only)
            created = await _unwrap(guild).create_scheduled_event(
                **kwargs)
            return _ScheduledEventView(created)

        async def list_scheduled_events(
                self, guild: Any) -> list[Any]:
            events = await _unwrap(guild).fetch_scheduled_events()
            return [_ScheduledEventView(event) for event in events]

        def find_scheduled_event(self, guild: Any,
                                 wanted: str) -> Any:
            found = self._find(
                _unwrap(guild).scheduled_events, wanted)
            return (_ScheduledEventView(found)
                    if found is not None else None)

        async def edit_scheduled_event(
                self, event: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(event).edit(
                **self._scheduled_kwargs(options))

        async def delete_scheduled_event(
                self, event: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(event).delete(
                reason=self._reason(options))

        async def start_scheduled_event(
                self, event: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(event).start(
                reason=self._reason(options))

        async def end_scheduled_event(
                self, event: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(event).end(reason=self._reason(options))

        async def cancel_scheduled_event(
                self, event: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(event).cancel(
                reason=self._reason(options))

        async def fetch_audit_logs(
                self, guild: Any, limit: int,
                options: dict[str, Any]) -> list[Any]:
            kwargs: dict[str, Any] = {"limit": limit}
            if options.get("action"):
                kwargs["action"] = getattr(
                    ctx.discord.AuditLogAction, options["action"])
            if options.get("user") is not None:
                kwargs["user"] = _unwrap(options["user"])
            for key in ("before", "after"):
                if options.get(key) is not None:
                    value = options[key]
                    kwargs[key] = (
                        _unwrap(value)
                        if hasattr(value, "id")
                        else ctx.discord.Object(id=int(value)))
            if "oldest_first" in options:
                kwargs["oldest_first"] = bool(
                    options["oldest_first"])
            entries = []
            async for entry in _unwrap(guild).audit_logs(**kwargs):
                entries.append(_AuditLogEntryView(entry))
            return entries

        def _automod_trigger(self, options: dict[str, Any],
                             current: Any = None) -> Any:
            trigger_type = options.get("trigger_type")
            if trigger_type is None and current is not None:
                trigger_type = str(getattr(
                    getattr(current, "type", ""), "name", "keyword"))
            kwargs: dict[str, Any] = {
                "type": getattr(
                    ctx.discord.AutoModRuleTriggerType,
                    trigger_type or "keyword")}
            if "keywords" in options:
                kwargs["keyword_filter"] = list(options["keywords"])
            elif current is not None:
                kwargs["keyword_filter"] = list(
                    getattr(current, "keyword_filter", []) or [])
            if "regex_patterns" in options:
                kwargs["regex_patterns"] = list(
                    options["regex_patterns"])
            elif current is not None:
                kwargs["regex_patterns"] = list(
                    getattr(current, "regex_patterns", []) or [])
            if "allow_list" in options:
                kwargs["allow_list"] = list(options["allow_list"])
            elif current is not None:
                kwargs["allow_list"] = list(
                    getattr(current, "allow_list", []) or [])
            presets = options.get("presets")
            if presets is not None:
                kwargs["presets"] = ctx.discord.AutoModPresets(
                    **{name: name in presets for name in (
                        "profanity", "sexual_content", "slurs")})
            elif current is not None:
                kwargs["presets"] = getattr(
                    current, "presets", None)
            if "mention_limit" in options:
                kwargs["mention_limit"] = int(
                    options["mention_limit"])
            elif current is not None:
                kwargs["mention_limit"] = getattr(
                    current, "mention_limit", None)
            if "mention_raid_protection" in options:
                kwargs["mention_raid_protection"] = bool(
                    options["mention_raid_protection"])
            elif current is not None:
                kwargs["mention_raid_protection"] = getattr(
                    current, "mention_raid_protection", None)
            return ctx.discord.AutoModTrigger(**kwargs)

        def _automod_actions(self, options: dict[str, Any],
                             current: Any = None) -> list[Any]:
            names = options.get("actions")
            if names is None:
                return list(current or [])
            actions = []
            for name in names:
                kwargs: dict[str, Any] = {
                    "type": getattr(
                        ctx.discord.AutoModRuleActionType, name)}
                if name == "block_message" and options.get(
                        "custom_message"):
                    kwargs["custom_message"] = options[
                        "custom_message"]
                if name == "send_alert_message":
                    channel = options.get("alert_channel")
                    kwargs["channel_id"] = int(
                        getattr(channel, "id", channel))
                if name == "timeout":
                    kwargs["duration"] = timedelta(
                        minutes=int(options["timeout_minutes"]))
                actions.append(ctx.discord.AutoModRuleAction(**kwargs))
            return actions

        async def create_automod_rule(
                self, guild: Any, name: str,
                options: dict[str, Any]) -> Any:
            created = await _unwrap(guild).create_automod_rule(
                name=name,
                event_type=getattr(
                    ctx.discord.AutoModRuleEventType,
                    options.get("event_type", "message_send")),
                trigger=self._automod_trigger(options),
                actions=self._automod_actions(options),
                enabled=bool(options.get("enabled", False)),
                exempt_roles=[
                    _unwrap(role)
                    for role in options.get("exempt_roles", [])],
                exempt_channels=[
                    _unwrap(channel)
                    for channel in options.get(
                        "exempt_channels", [])],
                reason=self._reason(options))
            return _AutoModRuleView(created)

        async def list_automod_rules(
                self, guild: Any) -> list[Any]:
            rules = await _unwrap(guild).fetch_automod_rules()
            return [_AutoModRuleView(rule) for rule in rules]

        async def edit_automod_rule(
                self, rule: Any,
                options: dict[str, Any]) -> None:
            raw_rule = _unwrap(rule)
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "enabled" in options:
                kwargs["enabled"] = bool(options["enabled"])
            if "event_type" in options:
                kwargs["event_type"] = getattr(
                    ctx.discord.AutoModRuleEventType,
                    options["event_type"])
            trigger_keys = {
                "keywords", "regex_patterns", "presets",
                "allow_list", "mention_limit",
                "mention_raid_protection"}
            if trigger_keys & set(options):
                kwargs["trigger"] = self._automod_trigger(
                    options, getattr(raw_rule, "trigger", None))
            if {"actions", "alert_channel", "timeout_minutes",
                    "custom_message"} & set(options):
                current_actions = getattr(raw_rule, "actions", [])
                if "actions" not in options:
                    # 💡 既存アクションの種別を引き継いで作り直す
                    options = {
                        **options,
                        "actions": [
                            str(getattr(
                                getattr(action, "type", ""),
                                "name", ""))
                            for action in current_actions]}
                    for action in current_actions:
                        if getattr(action, "channel_id", None):
                            options.setdefault(
                                "alert_channel",
                                SimpleNamespace(
                                    id=action.channel_id))
                        if getattr(action, "duration", None):
                            options.setdefault(
                                "timeout_minutes", int(
                                    action.duration.total_seconds()
                                    // 60))
                kwargs["actions"] = self._automod_actions(options)
            if "exempt_roles" in options:
                kwargs["exempt_roles"] = [
                    _unwrap(role) for role in options["exempt_roles"]]
            if "exempt_channels" in options:
                kwargs["exempt_channels"] = [
                    _unwrap(channel)
                    for channel in options["exempt_channels"]]
            await raw_rule.edit(**kwargs)

        async def delete_automod_rule(
                self, rule: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(rule).delete(
                reason=self._reason(options))

        # 📌 サーバー設定・絵文字・ステッカー・サウンドボード
        async def edit_guild(self, guild: Any,
                             options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            for key in ("name", "description", "preferred_locale",
                        "afk_timeout"):
                if key in options:
                    kwargs[key] = options[key]
            for key in ("afk_channel", "system_channel",
                        "rules_channel", "public_updates_channel"):
                if key in options:
                    channel = options[key]
                    kwargs[key] = (
                        _unwrap(channel)
                        if channel is not None else None)
            if "verification_level" in options:
                kwargs["verification_level"] = getattr(
                    ctx.discord.VerificationLevel,
                    options["verification_level"])
            if "default_notifications" in options:
                kwargs["default_notifications"] = getattr(
                    ctx.discord.NotificationLevel,
                    options["default_notifications"])
            if "explicit_content_filter" in options:
                kwargs["explicit_content_filter"] = getattr(
                    ctx.discord.ContentFilter,
                    options["explicit_content_filter"])
            if "premium_progress_bar" in options:
                kwargs["premium_progress_bar_enabled"] = bool(
                    options["premium_progress_bar"])
            if "icon" in options:
                kwargs["icon"] = self._read_asset(
                    options["icon"], 10_000_000)
            if options.get("clear_icon"):
                kwargs["icon"] = None
            if "banner" in options:
                kwargs["banner"] = self._read_asset(
                    options["banner"], 10_000_000)
            if options.get("clear_banner"):
                kwargs["banner"] = None
            if "splash" in options:
                kwargs["splash"] = self._read_asset(
                    options["splash"], 10_000_000)
            if options.get("clear_splash"):
                kwargs["splash"] = None
            if "discovery_splash" in options:
                kwargs["discovery_splash"] = self._read_asset(
                    options["discovery_splash"], 10_000_000)
            if options.get("clear_discovery_splash"):
                kwargs["discovery_splash"] = None
            if "system_channel_flags" in options:
                kwargs["system_channel_flags"] = (
                    ctx.discord.SystemChannelFlags(
                        **{name: True for name in
                           options["system_channel_flags"]}))
            await _unwrap(guild).edit(**kwargs)

        async def create_emoji(self, guild: Any, name: str,
                               path: str,
                               options: dict[str, Any]) -> Any:
            kwargs: dict[str, Any] = {
                "name": name,
                "image": self._read_asset(path, 256_000),
                "reason": self._reason(options)}
            if options.get("roles"):
                kwargs["roles"] = [
                    _unwrap(role) for role in options["roles"]]
            created = await _unwrap(guild).create_custom_emoji(
                **kwargs)
            return _EmojiView(created)

        async def list_emojis(self, guild: Any) -> list[Any]:
            emojis = await _unwrap(guild).fetch_emojis()
            return [_EmojiView(emoji) for emoji in emojis]

        def find_emoji(self, guild: Any, wanted: str) -> Any:
            found = self._find(_unwrap(guild).emojis, wanted)
            return _EmojiView(found) if found is not None else None

        async def edit_emoji(self, emoji: Any,
                             options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "roles" in options:
                kwargs["roles"] = [
                    _unwrap(role) for role in options["roles"]]
            await _unwrap(emoji).edit(**kwargs)

        async def delete_emoji(self, emoji: Any,
                               options: dict[str, Any]) -> None:
            await _unwrap(emoji).delete(
                reason=self._reason(options))

        async def create_sticker(self, guild: Any, name: str,
                                 path: str,
                                 options: dict[str, Any]) -> Any:
            asset_path = (ctx.audio_base / path).resolve()
            if not asset_path.is_relative_to(ctx.audio_base):
                raise SabaError(
                    "ファイルのパスはBotフォルダ内の相対パスに"
                    "してください。")
            if not asset_path.is_file():
                raise SabaError(
                    f"ファイル {path} が見つかりません。"
                    "Botフォルダからの相対パスを確認してください。")
            if asset_path.stat().st_size > 512_000:
                raise SabaError(
                    f"ファイル {path} が大きすぎます"
                    "（512000バイトまで）。")
            created = await _unwrap(guild).create_sticker(
                name=name,
                description=options.get("description") or None,
                emoji=str(options.get("emoji", "")),
                file=ctx.discord.File(asset_path),
                reason=self._reason(options))
            return _StickerView(created)

        async def list_stickers(self, guild: Any) -> list[Any]:
            stickers = await _unwrap(guild).fetch_stickers()
            return [_StickerView(sticker) for sticker in stickers]

        def find_sticker(self, guild: Any, wanted: str) -> Any:
            found = self._find(_unwrap(guild).stickers, wanted)
            return (_StickerView(found)
                    if found is not None else None)

        async def edit_sticker(self, sticker: Any,
                               options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            for key in ("name", "description", "emoji"):
                if key in options:
                    kwargs[key] = options[key]
            await _unwrap(sticker).edit(**kwargs)

        async def delete_sticker(self, sticker: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(sticker).delete(
                reason=self._reason(options))

        async def create_soundboard_sound(
                self, guild: Any, name: str, path: str,
                options: dict[str, Any]) -> Any:
            emoji = options.get("emoji") or None
            if isinstance(emoji, str) and emoji:
                emoji = ctx.discord.PartialEmoji.from_str(emoji)
            created = await _unwrap(guild).create_soundboard_sound(
                name=name, sound=self._read_asset(path, 512_000),
                volume=float(options.get("volume", 1)),
                emoji=emoji, reason=self._reason(options))
            return _SoundboardSoundView(created)

        async def list_soundboard_sounds(
                self, guild: Any) -> list[Any]:
            sounds = await _unwrap(guild).fetch_soundboard_sounds()
            return [_SoundboardSoundView(sound) for sound in sounds]

        def find_soundboard_sound(self, guild: Any,
                                  wanted: str) -> Any:
            found = self._find(
                _unwrap(guild).soundboard_sounds, wanted)
            return (_SoundboardSoundView(found)
                    if found is not None else None)

        async def edit_soundboard_sound(
                self, sound: Any,
                options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "volume" in options:
                kwargs["volume"] = float(options["volume"])
            if "emoji" in options:
                emoji = options["emoji"]
                kwargs["emoji"] = (
                    ctx.discord.PartialEmoji.from_str(emoji)
                    if isinstance(emoji, str) and emoji else None)
            await _unwrap(sound).edit(**kwargs)

        async def delete_soundboard_sound(
                self, sound: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(sound).delete(
                reason=self._reason(options))

        async def play_soundboard_sound(
                self, channel: Any, sound: Any,
                options: dict[str, Any]) -> None:
            raw_sound = sound
            if isinstance(sound, str):
                guild = self._guild_raw()
                found = None
                if guild is not None:
                    found = self._find(
                        guild.soundboard_sounds, sound)
                if found is None:
                    raise SabaError(
                        f"サウンドボード音声 {sound} が"
                        "見つかりません。")
                raw_sound = found
            else:
                raw_sound = _unwrap(sound)
            await _unwrap(channel).send_sound(raw_sound)

    # 💡 ファイル・画像・文字起こし・リアクションの操作
    class _MediaFileMixin:
        def bot_member(self) -> Any:
            guild = self._guild_raw()
            me = getattr(guild, "me", None) if guild else None
            return _MemberView(me) if me is not None else None

        def _resolve_bot_path(self, relative: str, what: str,
                              extensions: Any = None) -> tuple[str, Path]:
            relative = validate_relative_path(
                relative, what, extensions)
            path = (ctx.audio_base / relative).resolve()
            if not path.is_relative_to(ctx.audio_base):
                raise SabaError(
                    f"{what} のパスはBotフォルダ内の相対パスに"
                    "してください。")
            return relative, path

        def _local_result(self, relative: str, path: Path,
                          options: dict[str, Any]) -> LocalFile:
            result = LocalFile(
                path=relative, size=path.stat().st_size,
                content_type=guess_content_type(relative),
                spoiler=bool(options.get("spoiler")),
                description=str(options.get("description", "") or ""))
            if extension_of(relative) == ".png":
                info = media_image_info(
                    _read_file_or_error(relative, path, "local_file"),
                    result.filename)
                result.width = int(info["width"])
                result.height = int(info["height"])
            return result

        def _write_bot_file(self, relative: str, path: Path,
                            data: bytes, options: dict[str, Any],
                            what: str) -> LocalFile:
            if path.exists() and not options.get("overwrite"):
                raise SabaError(
                    f"{relative} はすでにあります。"
                    "overwrite: true で上書きできます。")
            if len(data) > MAX_ATTACHMENT_SIZE:
                raise SabaError(
                    f"{what} が大きすぎます"
                    f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
            _write_file_or_error(relative, path, data, what)
            return self._local_result(relative, path, options)

        async def _source_bytes(self, source: Any, what: str
                                ) -> tuple[bytes, str]:
            if isinstance(source, LocalFile):
                relative, path = self._resolve_bot_path(
                    source.path, what, SEND_EXTENSIONS)
                if not path.is_file():
                    raise SabaError(
                        f"ファイル {relative} が見つかりません。")
                if path.stat().st_size > MAX_ATTACHMENT_SIZE:
                    raise SabaError(
                        f"ファイル {relative} が大きすぎます"
                        f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
                return (_read_file_or_error(relative, path, what),
                        source.filename)
            if isinstance(source, str) and source.startswith(
                    "https://"):
                # 🔐 Discord CDN の画像だけを取得する
                from urllib.parse import urlparse
                from urllib.request import Request, urlopen
                host = urlparse(source).hostname or ""
                if host not in {"cdn.discordapp.com",
                                "media.discordapp.net"}:
                    raise SabaError(
                        f"{what} の対象はBotフォルダ内のファイルか"
                        "Discordの画像URLにしてください。")

                def fetch() -> bytes:
                    request = Request(
                        source, headers={"User-Agent": "SabaLang"})
                    with urlopen(request, timeout=30) as response:
                        final_host = urlparse(
                            response.geturl()).hostname or ""
                        if final_host not in {
                                "cdn.discordapp.com",
                                "media.discordapp.net"}:
                            raise SabaError(
                                "Discordの画像URLではありません。")
                        return response.read(MAX_ATTACHMENT_SIZE + 1)

                try:
                    data = await asyncio.to_thread(fetch)
                except SabaError:
                    raise
                except Exception as exc:
                    raise SabaError(
                        "Discordの画像をダウンロードできません"
                        "でした。") from exc
                if len(data) > MAX_ATTACHMENT_SIZE:
                    raise SabaError(
                        "添付ファイルが大きすぎます"
                        f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
                name = urlparse(source).path.rsplit("/", 1)[-1]
                return data, name or "avatar.png"
            if isinstance(source, str):
                relative, path = self._resolve_bot_path(source, what)
                if not path.is_file():
                    raise SabaError(
                        f"ファイル {relative} が見つかりません。")
                if path.stat().st_size > MAX_ATTACHMENT_SIZE:
                    raise SabaError(
                        f"ファイル {relative} が大きすぎます"
                        f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
                return (_read_file_or_error(relative, path, what),
                        path.name)
            raw = _unwrap(source)
            filename = str(getattr(raw, "filename", "") or "")
            if filename and hasattr(raw, "read"):
                if int(getattr(raw, "size", 0) or 0) > (
                        MAX_ATTACHMENT_SIZE):
                    raise SabaError(
                        "添付ファイルが大きすぎます"
                        f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
                return await raw.read(), filename
            raise SabaError(f"{what} の対象が分かりません。")

        def local_file(self, path: str,
                       options: dict[str, Any]) -> LocalFile:
            relative, resolved = self._resolve_bot_path(
                path, "local_file", SEND_EXTENSIONS)
            if not resolved.is_file():
                raise SabaError(
                    f"ファイル {relative} が見つかりません。"
                    "Botフォルダからの相対パスを確認してください。")
            if resolved.stat().st_size > MAX_ATTACHMENT_SIZE:
                raise SabaError(
                    f"ファイル {relative} が大きすぎます"
                    f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
            return self._local_result(relative, resolved, options)

        async def download_attachment(
                self, source: Any, dest: str,
                options: dict[str, Any]) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "download_attachment", SEND_EXTENSIONS)
            extensions = options.get("extensions")
            if extensions:
                allowed = {
                    "." + str(item).lstrip(".").lower()
                    for item in extensions}
                if extension_of(relative) not in allowed:
                    raise SabaError(
                        "保存先の拡張子が extensions に"
                        "入っていません。")
            data, _ = await self._source_bytes(
                source, "download_attachment")
            max_size = int(options.get("max_size")
                           or DEFAULT_DOWNLOAD_SIZE)
            if len(data) > max_size:
                raise SabaError(
                    f"添付ファイルが大きすぎます"
                    f"（{max_size}バイトまで）。")
            return self._write_bot_file(
                relative, path, data, options, "download_attachment")

        async def make_image(self, dest: str,
                             options: dict[str, Any]) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "make_image", {".png"})
            # 💡 画像生成は重いので別スレッドで回す
            data = await asyncio.to_thread(
                make_image_bytes,
                int(options.get("width", 800)),
                int(options.get("height", 450)),
                color=str(options.get("color", "#5865F2") or "#5865F2"),
                accent=str(options.get("accent", "") or ""),
                text=str(options.get("text", "") or ""))
            result = self._write_bot_file(
                relative, path, data, options, "make_image")
            result.width = int(options.get("width", 800))
            result.height = int(options.get("height", 450))
            return result

        async def process_image(self, source: Any, dest: str,
                                options: dict[str, Any]) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "process_image", IMAGE_EXTENSIONS)
            data, filename = await self._source_bytes(
                source, "process_image")
            max_size = options.get("max_size")
            if max_size is not None and len(data) > int(max_size):
                raise SabaError(
                    f"画像が大きすぎます（{int(max_size)}バイトまで）。")
            output, width, height = await asyncio.to_thread(
                process_image_bytes, data, filename, path.name, options)
            result = self._write_bot_file(
                relative, path, output, options, "process_image")
            result.width = width
            result.height = height
            return result

        async def overlay_image(self, source: Any, overlay: Any,
                                dest: str,
                                options: dict[str, Any]) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "overlay_image", IMAGE_EXTENSIONS)
            data, filename = await self._source_bytes(
                source, "overlay_image")
            over, over_name = await self._source_bytes(
                overlay, "overlay_image")
            max_size = options.get("max_size")
            if max_size is not None and max(
                    len(data), len(over)) > int(max_size):
                raise SabaError(
                    f"画像が大きすぎます（{int(max_size)}バイトまで）。")
            output, width, height = await asyncio.to_thread(
                overlay_image_bytes, data, filename, over, over_name,
                path.name, options)
            result = self._write_bot_file(
                relative, path, output, options, "overlay_image")
            result.width = width
            result.height = height
            return result

        async def frame_image(self, source: Any, dest: str,
                              options: dict[str, Any]) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "frame_image", IMAGE_EXTENSIONS)
            data, filename = await self._source_bytes(
                source, "frame_image")
            max_size = options.get("max_size")
            if max_size is not None and len(data) > int(max_size):
                raise SabaError(
                    f"画像が大きすぎます（{int(max_size)}バイトまで）。")
            # 💡 画像生成は重いので別スレッドで回す
            output, width, height = await asyncio.to_thread(
                frame_image_bytes, data, filename, path.name, options)
            result = self._write_bot_file(
                relative, path, output, options, "frame_image")
            result.width = width
            result.height = height
            return result

        async def make_quote_image(self, source: Any, dest: str,
                                   options: dict[str, Any]
                                   ) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "make_quote_image", IMAGE_EXTENSIONS)
            data, filename = await self._source_bytes(
                source, "make_quote_image")
            max_size = options.get("max_size")
            if max_size is not None and len(data) > int(max_size):
                raise SabaError(
                    f"画像が大きすぎます（{int(max_size)}バイトまで）。")
            output, width, height = await asyncio.to_thread(
                quote_image_bytes, data, filename, path.name, options)
            result = self._write_bot_file(
                relative, path, output, options, "make_quote_image")
            result.width = width
            result.height = height
            return result

        async def image_info(self, source: Any,
                             options: dict[str, Any]) -> dict[str, Any]:
            data, filename = await self._source_bytes(
                source, "image_info")
            return media_image_info(data, filename)

        async def transcribe_file(self, source: Any,
                                  options: dict[str, Any]) -> Transcript:
            if isinstance(source, str):
                relative, path = self._resolve_bot_path(
                    source, "transcribe_file", AUDIO_FILE_EXTENSIONS)
            elif isinstance(source, LocalFile):
                relative, path = self._resolve_bot_path(
                    source.path, "transcribe_file",
                    AUDIO_FILE_EXTENSIONS)
            else:
                # 💡 添付は一時的に保存せず、Botフォルダへ置いてから
                filename = str(getattr(source, "filename", "") or "")
                if extension_of(filename) not in AUDIO_FILE_EXTENSIONS:
                    raise SabaError(
                        "transcribe_file できるのは音声ファイルだけです"
                        "（mp3、wav、ogg、opus、m4a、flac、webm）。")
                data, _ = await self._source_bytes(
                    source, "transcribe_file")
                relative = f"recordings/transcribe-{filename}"
                relative, path = self._resolve_bot_path(
                    relative, "transcribe_file", AUDIO_FILE_EXTENSIONS)
                _write_file_or_error(
                    relative, path, data, "transcribe_file")
                try:
                    return await asyncio.to_thread(
                        SpeechToText.from_env().transcribe, path,
                        str(options.get("language", "") or ""),
                        str(options.get("prompt", "") or ""))
                finally:
                    path.unlink(missing_ok=True)
            if not path.is_file():
                raise SabaError(
                    f"ファイル {relative} が見つかりません。")
            return await asyncio.to_thread(
                SpeechToText.from_env().transcribe, path,
                str(options.get("language", "") or ""),
                str(options.get("prompt", "") or ""))

        async def delete_recording(self, source: Any,
                                   options: dict[str, Any]) -> bool:
            # 💡 recordings/ 配下の音声だけを消せる（保持した録音の後始末用）
            raw = (source if isinstance(source, str)
                   else str(getattr(source, "path", "") or ""))
            relative, path = self._resolve_bot_path(
                raw, "delete_recording", AUDIO_FILE_EXTENSIONS)
            if not relative.startswith("recordings/"):
                raise SabaError(
                    "delete_recording できるのは recordings/ 配下の"
                    "録音だけです。")
            try:
                existed = path.is_file()
                path.unlink(missing_ok=True)
            except OSError:
                raise SabaError(
                    "録音ファイルを削除できませんでした。") from None
            if not isinstance(source, str):
                source.deleted = True
                source.size = 0
            return existed

        def resolve_emoji(self, guild: Any, text: str) -> str:
            if text.startswith("<"):
                return text
            name = text.strip(":")
            raw_guild = _unwrap(guild)
            for emoji in getattr(raw_guild, "emojis", []) or []:
                if name in {str(getattr(emoji, "id", "")),
                            str(getattr(emoji, "name", ""))}:
                    return str(emoji)
            if text.startswith(":") and text.endswith(":"):
                raise SabaError(
                    f"カスタム絵文字 {name} が見つかりません。"
                    "list_emojis で確認してください。")
            return text

        def resolve_sticker(self, guild: Any, value: Any) -> Any:
            if not isinstance(value, str):
                return value
            raw_guild = _unwrap(guild)
            for sticker in getattr(raw_guild, "stickers", []) or []:
                if value in {str(getattr(sticker, "id", "")),
                             str(getattr(sticker, "name", ""))}:
                    return _StickerView(sticker)
            raise SabaError(
                f"ステッカー {value} が見つかりません。"
                "list_stickers で確認してください。")

        async def send_sticker(self, channel: Any, sticker: Any,
                               options: dict[str, Any]) -> None:
            await _unwrap(channel).send(
                stickers=[_unwrap(sticker)],
                allowed_mentions=ctx.discord.AllowedMentions.none())

        async def remove_user_reaction(
                self, message: Any, emoji: str, member: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(message).remove_reaction(
                emoji, _unwrap(member))

        async def clear_reaction(self, message: Any, emoji: str,
                                 options: dict[str, Any]) -> None:
            await _unwrap(message).clear_reaction(emoji)

        async def reaction_users(self, message: Any, emoji: str,
                                 limit: int) -> list[Any]:
            raw_message = _unwrap(message)
            for reaction in getattr(raw_message, "reactions", []) or []:
                if str(getattr(reaction, "emoji", "")) != emoji:
                    continue
                users: list[Any] = []
                async for user in reaction.users(limit=limit):
                    users.append(_MemberView(user))
                return users
            return []

    # 💡 音声・権限上書き・検索の操作
    class _VoicePermissionMixin:
        async def mute_member(self, member: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                mute=True, reason=self._reason(options))

        async def unmute_member(self, member: Any,
                                options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                mute=False, reason=self._reason(options))

        async def deafen_member(self, member: Any,
                                options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                deafen=True, reason=self._reason(options))

        async def undeafen_member(self, member: Any,
                                  options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                deafen=False, reason=self._reason(options))

        async def move_member(self, member: Any, channel: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                voice_channel=(_unwrap(channel)
                               if channel is not None else None),
                reason=self._reason(options))

        async def disconnect_member(self, member: Any,
                                    options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                voice_channel=None, reason=self._reason(options))

        def channel_overwrites(self, channel: Any
                               ) -> list[dict[str, Any]]:
            view = channel if hasattr(channel, "overwrites") else (
                _ChannelView(_unwrap(channel)))
            return list(view.overwrites)

        async def edit_channel_overwrite(
                self, channel: Any, target: Any,
                options: dict[str, Any]) -> None:
            raw_channel = _unwrap(channel)
            raw_target = _unwrap(target)
            current = raw_channel.overwrites.get(raw_target)
            overwrite = (ctx.discord.PermissionOverwrite.from_pair(
                *current.pair()) if current is not None
                else ctx.discord.PermissionOverwrite())
            for name in options.get("allow", []):
                setattr(overwrite, name, True)
            for name in options.get("deny", []):
                setattr(overwrite, name, False)
            for name in options.get("neutral", []):
                setattr(overwrite, name, None)
            await raw_channel.set_permissions(
                raw_target, overwrite=overwrite,
                reason=self._reason(options))

        async def sync_channel_permissions(
                self, channel: Any, options: dict[str, Any]) -> None:
            raw_channel = _unwrap(channel)
            if getattr(raw_channel, "category", None) is None:
                raise SabaError(
                    "カテゴリに属していないチャンネルは"
                    "同期できません。")
            await raw_channel.edit(
                sync_permissions=True, reason=self._reason(options))

        async def _lock_like(self, channel: Any,
                             options: dict[str, Any],
                             lock: bool) -> None:
            raw_channel = _unwrap(channel)
            guild = getattr(raw_channel, "guild", None)
            everyone = getattr(guild, "default_role", None)
            if everyone is None:
                raise SabaError("サーバーが分かりません。")
            channel_type = str(
                getattr(getattr(raw_channel, "type", None), "name", "")
                or "")
            permission = ("connect" if channel_type in {
                "voice", "stage_voice"} else "send_messages")
            await self.edit_channel_overwrite(
                channel,
                _RoleView(everyone),
                {"allow": [],
                 "deny": [permission] if lock else [],
                 "neutral": [] if lock else [permission],
                 "reason": options.get("reason", "")})

        async def lock_channel(self, channel: Any,
                               options: dict[str, Any]) -> None:
            await self._lock_like(channel, options, True)

        async def unlock_channel(self, channel: Any,
                                 options: dict[str, Any]) -> None:
            await self._lock_like(channel, options, False)

        def permission_names_for(self, member: Any,
                                 channel: Any = None) -> list[str]:
            raw_member = _unwrap(member)
            if channel is not None:
                raw_channel = _unwrap(channel)
                permissions_for = getattr(
                    raw_channel, "permissions_for", None)
                if callable(permissions_for):
                    return _permission_names(
                        permissions_for(raw_member))
            guild_permissions = getattr(
                raw_member, "guild_permissions", None)
            if guild_permissions is not None:
                return _permission_names(guild_permissions)
            return _permission_names(raw_member)

        # 📌 音声操作（共有マネージャへ委ねる）
        def voice_status(self, guild: Any) -> dict[str, Any]:
            return ctx.voice_manager.voice_status(guild)

        async def join_voice(self, channel: Any, guild: Any,
                             options: dict[str, Any]) -> None:
            await ctx.voice_manager.join_voice(channel, guild, options)

        async def leave_voice(self, guild: Any,
                              options: dict[str, Any]) -> None:
            await ctx.voice_manager.leave_voice(guild, options)

        async def play(self, guild: Any, source: str,
                       options: dict[str, Any]) -> None:
            await ctx.voice_manager.play(guild, source, options)

        async def speak(self, guild: Any, text: str,
                        options: dict[str, Any]) -> None:
            await ctx.voice_manager.speak(guild, text, options)

        async def pause_playback(self, guild: Any,
                                 options: dict[str, Any]) -> None:
            await ctx.voice_manager.pause_playback(guild, options)

        async def resume_playback(self, guild: Any,
                                  options: dict[str, Any]) -> None:
            await ctx.voice_manager.resume_playback(guild, options)

        async def stop_playback(self, guild: Any,
                                options: dict[str, Any]) -> None:
            await ctx.voice_manager.stop_playback(guild, options)

        async def start_video(self, guild: Any, source: str,
                              options: dict[str, Any]) -> None:
            await ctx.voice_manager.start_video(guild, source, options)

        async def stop_video(self, guild: Any,
                             options: dict[str, Any]) -> None:
            await ctx.voice_manager.stop_video(guild, options)

        async def start_recording(self, guild: Any,
                                  options: dict[str, Any]) -> None:
            await ctx.voice_manager.start_recording(guild, options)

        async def stop_recording(self, guild: Any,
                                 options: dict[str, Any]) -> Any:
            return await ctx.voice_manager.stop_recording(guild, options)

        def _find(items: Any, wanted: str) -> Any:
            for item in items or []:
                names = {
                    str(getattr(item, "id", "") or ""),
                    str(getattr(item, "name", "") or ""),
                    str(getattr(item, "display_name", "") or ""),
                    str(getattr(item, "nick", "") or ""),
                }
                if wanted in names:
                    return item
            return None

        def find_channel(self, guild: Any, name: str) -> Any:
            found = self._find(_unwrap(guild).channels, name)
            return _ChannelView(found) if found is not None else None

        def find_role(self, guild: Any, name: str) -> Any:
            found = self._find(_unwrap(guild).roles, name)
            return _RoleView(found) if found is not None else None

        def find_member(self, guild: Any, member_id: str) -> Any:
            found = self._find(_unwrap(guild).members, member_id)
            return _MemberView(found) if found is not None else None

    class ModerationMixin(
            _ModerationCoreMixin, _GuildStructureMixin,
            _ThreadStageMixin, _GuildAdminMixin, _MediaFileMixin,
            _VoicePermissionMixin):
        """全アダプタ共通の操作（種類別ミックスインの合成）。"""

    # 📌 送信アダプタ
    return ModerationMixin
