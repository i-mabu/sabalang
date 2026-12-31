# 📌 実Discord接続の画面部品変換
"""埋め込み・部品・モーダルなど、送信ペイロードの組み立て。"""

import os
import re
from datetime import datetime, timedelta
from types import SimpleNamespace
from typing import Any

from . import ast_nodes as ast
from .discord_context import BotContext
from .discord_views import (
    _AttachmentView,
    _ChannelView,
    _ComponentView,
    _GuildView,
    _InteractionView,
    _MemberView,
    _MentionableView,
    _MessageView,
    _RoleView,
    _ScheduledEventView,
    _silent_kwargs,
    _unwrap,
)
from .env_config import (
    BOT_OWNER_NOTICE,
    BOT_PERMISSION_NOTICE,
    is_bot_owner_id,
)
from .errors import SabaError
from .logbook import log_message
from .media import MAX_ATTACHMENT_SIZE, SEND_EXTENSIONS, validate_relative_path
from .runtime import Runtime


# 📌 画面部品の変換
def build_embed(ctx: BotContext, data: dict[str, Any]) -> Any:
    timestamp = None
    if data.get("timestamp"):
        timestamp = datetime.fromisoformat(data["timestamp"])
    embed = ctx.discord.Embed(
        title=data.get("title") or None,
        description=data.get("description") or None,
        color=data.get("color"),
        url=data.get("url") or None,
        timestamp=timestamp,
    )
    if data.get("footer") or data.get("footer_icon"):
        embed.set_footer(
            text=data.get("footer") or None,
            icon_url=data.get("footer_icon") or None)
    if data.get("author"):
        embed.set_author(
            name=data["author"],
            url=data.get("author_url") or None,
            icon_url=data.get("author_icon") or None)
    if data.get("thumbnail"):
        embed.set_thumbnail(url=data["thumbnail"])
    if data.get("image"):
        embed.set_image(url=data["image"])
    for field_data in data.get("fields", []):
        embed.add_field(name=field_data["name"],
                        value=field_data["value"],
                        inline=field_data.get("inline", False))
    return embed


def build_allowed_mentions(ctx: BotContext, payload: dict[str, Any]) -> Any:
    data = payload.get("allowed_mentions") or {}
    user_ids = data.get("user_ids") or []
    role_ids = data.get("role_ids") or []
    return ctx.discord.AllowedMentions(
        everyone=bool(data.get("everyone")),
        users=([ctx.discord.Object(id=int(uid)) for uid in user_ids]
               if user_ids else bool(data.get("users"))),
        roles=([ctx.discord.Object(id=int(rid)) for rid in role_ids]
               if role_ids else bool(data.get("roles"))),
        replied_user=bool(data.get("replied_user")),
    )


def build_poll(ctx: BotContext, data: dict[str, Any]) -> Any:
    poll = ctx.discord.Poll(
        question=data["question"],
        duration=timedelta(hours=int(data.get("duration_hours", 24))),
        multiple=bool(data.get("multiple")),
    )
    for answer in data.get("answers", []):
        poll.add_answer(text=answer["text"],
                        emoji=answer.get("emoji") or None)
    return poll


async def build_files(ctx: BotContext, payload: dict[str, Any]) -> list[Any]:
    """添付指定を discord.File へ変換する（上限と場所を検査）。"""
    import io
    files: list[Any] = []
    for entry in payload.get("attachments", []) or []:
        filename = str(entry.get("filename", "file"))
        description = str(entry.get("description", "") or "") or None
        spoiler = bool(entry.get("spoiler"))
        if entry.get("kind") == "attachment":
            source = entry.get("source")
            raw = _unwrap(source)
            size = int(getattr(raw, "size", 0) or 0)
            if size > MAX_ATTACHMENT_SIZE:
                raise SabaError(
                    "添付ファイルが大きすぎます"
                    f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
            data = await raw.read()
            if len(data) > MAX_ATTACHMENT_SIZE:
                raise SabaError(
                    "添付ファイルが大きすぎます"
                    f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
            files.append(ctx.discord.File(
                io.BytesIO(data), filename=filename,
                description=description, spoiler=spoiler))
            continue
        relative = validate_relative_path(
            str(entry.get("path", "")), "attach", SEND_EXTENSIONS)
        path = (ctx.audio_base / relative).resolve()
        if not path.is_relative_to(ctx.audio_base):
            raise SabaError(
                "attach のパスはBotフォルダ内の相対パスに"
                "してください。")
        if not path.is_file():
            raise SabaError(
                f"ファイル {relative} が見つかりません。"
                "Botフォルダからの相対パスを確認してください。")
        if path.stat().st_size > MAX_ATTACHMENT_SIZE:
            raise SabaError(
                f"ファイル {relative} が大きすぎます"
                f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
        files.append(ctx.discord.File(
            path, filename=filename, description=description,
            spoiler=spoiler))
    return files


def build_stickers(ctx: BotContext, payload: dict[str, Any]) -> list[Any]:
    stickers: list[Any] = []
    for sticker in payload.get("stickers", []) or []:
        if isinstance(sticker, str):
            raise SabaError(
                f"ステッカー {sticker} が見つかりません。"
                "list_stickers で確認してください。")
        stickers.append(_unwrap(sticker))
    return stickers


async def payload_kwargs(ctx: BotContext, payload: dict[str, Any], *,
                         reference: bool = False
                         ) -> dict[str, Any]:
    kwargs: dict[str, Any] = {
        "allowed_mentions": ctx.build_allowed_mentions(payload)}
    # 💡 layoutの早期returnより前に付けて全送信経路で効かせる。
    # 編集(edit_kwargs)には付けない
    kwargs.update(_silent_kwargs(payload))
    files = await ctx.build_files(payload)
    if files:
        kwargs["files"] = files
    if payload.get("layout"):
        # 💡 Components V2 は content / embeds と併用できない
        return kwargs
    if payload.get("content"):
        kwargs["content"] = payload["content"]
    embeds = [ctx.build_embed(e) for e in payload.get("embeds", [])]
    if embeds:
        kwargs["embeds"] = embeds
    stickers = ctx.build_stickers(payload)
    if stickers:
        kwargs["stickers"] = stickers
    if payload.get("poll"):
        kwargs["poll"] = ctx.build_poll(payload["poll"])
    if reference and payload.get("reference") is not None:
        kwargs["reference"] = _unwrap(payload["reference"])
        allowed = payload.get("allowed_mentions") or {}
        kwargs["mention_author"] = bool(allowed.get("replied_user"))
    return kwargs


async def edit_kwargs(ctx: BotContext, payload: dict[str, Any]) -> dict[str, Any]:
    kwargs: dict[str, Any] = {
        "allowed_mentions": ctx.build_allowed_mentions(payload)}
    if payload.get("clear_attachments"):
        kwargs["attachments"] = []
    elif payload.get("attachments"):
        kwargs["attachments"] = await ctx.build_files(payload)
    if payload.get("layout"):
        kwargs["content"] = None
        kwargs["embeds"] = []
        return kwargs
    kwargs["content"] = payload.get("content") or None
    kwargs["embeds"] = [ctx.build_embed(e)
                        for e in payload.get("embeds", [])]
    return kwargs


async def dispatch_component(ctx: BotContext, event: str, target_id: str,
                             interaction: Any,
                             extra: dict[str, Any] | None = None,
                             view: Any = None) -> None:
    # 💡 連打で同じ処理が二重に走らないよう実行中は弾く
    _lock_message = str(getattr(
        getattr(interaction, "message", None), "id", "") or "")
    _lock_user = str(getattr(
        getattr(interaction, "user", None), "id", "") or "")
    if not ctx.component_lock.acquire(
            event, target_id, _lock_message, _lock_user):
        if not interaction.response.is_done():
            await interaction.response.send_message(
                "処理中です。少し待ってからもう一度押してください。",
                ephemeral=True,
                allowed_mentions=ctx.discord.AllowedMentions.none())
        return
    try:
        await ctx._dispatch_component_locked(
            event, target_id, interaction, extra, view)
    finally:
        ctx.component_lock.release(
            event, target_id, _lock_message, _lock_user)


async def _dispatch_component_locked(ctx: BotContext, 
        event: str, target_id: str, interaction: Any,
        extra: dict[str, Any] | None = None,
        view: Any = None) -> None:
    handler = next((h for h in ctx.program.handlers
                    if h.event == event and h.target_id == target_id), None)
    if handler is None:
        if not interaction.response.is_done():
            await interaction.response.send_message(
                "この部品は期限切れか、もう使えません。",
                ephemeral=True,
                allowed_mentions=ctx.discord.AllowedMentions.none())
        return
    # 💡 bot_owner_only とBot側の権限だけをここで判定する
    if handler.bot_owner_only and not is_bot_owner_id(
            ctx.program, interaction.user.id, os.environ):
        if not interaction.response.is_done():
            await interaction.response.send_message(
                BOT_OWNER_NOTICE, ephemeral=True,
                allowed_mentions=ctx.discord.AllowedMentions.none())
        return
    if not ctx._bot_has_permissions(
            getattr(interaction, "guild", None),
            handler.permissions + handler.bot_permissions,
            getattr(interaction, "channel", None)):
        if not interaction.response.is_done():
            await interaction.response.send_message(
                BOT_PERMISSION_NOTICE, ephemeral=True,
                allowed_mentions=ctx.discord.AllowedMentions.none())
        return
    view_info = _InteractionView(interaction)
    raw_message = getattr(interaction, "message", None)
    context: dict[str, Any] = {
        "interaction": view_info, "member": view_info.member,
        "author": view_info.member, "channel": view_info.channel,
        "guild": view_info.guild, "bot": ctx.bot_info,
        "message": _MessageView(raw_message) if raw_message else None,
        "component": _ComponentView(target_id),
    }
    context.update(extra or {})
    adapter = ctx.InteractionAdapter(interaction, view)
    runtime = Runtime(
        ctx.program, adapter, context, event,
        store=ctx.store_backend,
        shared_store=ctx.shared_store_backend)
    adapter.start_auto_defer()
    try:
        await runtime.run_body(handler.body)
    except Exception as exc:  # 💡 利用者には詳細を出さない
        await ctx.report_error(f"on {event} {target_id}", exc)
        await adapter.reply(
            {"content": "エラーが発生しました。", "embeds": [],
             "components": []}, ephemeral=True)
    finally:
        adapter.stop_auto_defer()


def wrap_selected(ctx: BotContext, kind: str, values: list[Any]) -> list[Any]:
    wrapped = []
    for value in values:
        if kind == "string":
            wrapped.append(str(value))
        elif kind == "user":
            wrapped.append(_MemberView(value))
        elif kind == "role":
            wrapped.append(_RoleView(value))
        elif kind == "channel":
            wrapped.append(_ChannelView(value))
        elif kind == "mentionable":
            is_role = value.__class__.__name__ == "Role"
            wrapped.append(_MentionableView(
                value, "role" if is_role else "member"))
        else:
            wrapped.append(value)
    return wrapped


def make_button(ctx: BotContext, component: dict[str, Any], view: Any) -> Any:
    style_map = {
        "primary": ctx.discord.ButtonStyle.primary,
        "secondary": ctx.discord.ButtonStyle.secondary,
        "success": ctx.discord.ButtonStyle.success,
        "danger": ctx.discord.ButtonStyle.danger,
        "link": ctx.discord.ButtonStyle.link,
    }
    button = ctx.discord.ui.Button(
        label=component.get("label") or None,
        style=style_map.get(component.get("style"),
                            ctx.discord.ButtonStyle.primary),
        url=component.get("url"),
        emoji=component.get("emoji"),
        disabled=bool(component.get("disabled")),
        custom_id=None if component.get("style") == "link"
        else f"sabalang:{component['id']}",
    )
    if component.get("style") != "link":
        async def callback(interaction: Any,
                           cid: str = component["id"]) -> None:
            if cid in {"page_prev", "page_next", "page_info"}:
                await view._turn_page(interaction, cid)
            else:
                await ctx.dispatch_component(
                    "button", cid, interaction, view=view)
        button.callback = callback
    return button


def make_select(ctx: BotContext, component: dict[str, Any], view: Any = None,
                *, in_modal: bool = False) -> Any:
    kind = component.get("select_kind", "string")
    common: dict[str, Any] = {
        "placeholder": component.get("placeholder") or None,
        "min_values": int(component.get("min_values", 1)),
        "max_values": int(component.get("max_values", 1)),
        "disabled": bool(component.get("disabled")),
        "custom_id": f"sabalang:{component['id']}"
        if not in_modal else component["id"],
    }
    if in_modal:
        common["required"] = common["min_values"] >= 1
        common.pop("disabled")
    if kind == "string":
        options = [
            ctx.discord.SelectOption(
                label=option["label"], value=option["value"],
                description=option.get("description"),
                emoji=option.get("emoji"),
                default=bool(option.get("default")))
            for option in component.get("options", [])]
        select = ctx.discord.ui.Select(options=options, **common)
    else:
        defaults = []
        for value in component.get("default_values", []):
            raw = _unwrap(value)
            if isinstance(raw, (ctx.discord.Object, ctx.discord.User,
                                ctx.discord.Member, ctx.discord.Role,
                                ctx.discord.abc.GuildChannel,
                                ctx.discord.Thread)):
                defaults.append(raw)
                continue
            # 💡 偽Discordの対象などはIDだけのObjectへ寄せる
            if kind == "mentionable":
                object_type = (ctx.discord.Role if getattr(
                    value, "kind", "") == "role" else ctx.discord.User)
            else:
                object_type = {
                    "user": ctx.discord.User,
                    "role": ctx.discord.Role,
                    "channel": ctx.discord.abc.GuildChannel,
                }[kind]
            defaults.append(ctx.discord.Object(
                id=int(getattr(value, "id")), type=object_type))
        if defaults:
            common["default_values"] = defaults
        cls = {
            "user": ctx.discord.ui.UserSelect,
            "role": ctx.discord.ui.RoleSelect,
            "channel": ctx.discord.ui.ChannelSelect,
            "mentionable": ctx.discord.ui.MentionableSelect,
        }[kind]
        if kind == "channel" and component.get("channel_types"):
            common["channel_types"] = [
                getattr(ctx.discord.ChannelType, name)
                for name in component["channel_types"]]
        select = cls(**common)
    if not in_modal:
        async def callback(interaction: Any,
                           cid: str = component["id"],
                           item: Any = select,
                           select_kind: str = kind) -> None:
            raw_values = list(item.values)
            items = ctx.wrap_selected(select_kind, raw_values)
            if select_kind == "string":
                selected = items[0] if items else ""
                selected_ids = list(items)
            else:
                selected = (str(getattr(items[0], "mention", "")
                                or getattr(items[0], "name", ""))
                            if items else "")
                selected_ids = [str(getattr(i, "id", ""))
                                for i in items]
            await ctx.dispatch_component(
                "select", cid, interaction,
                {"selected": selected,
                 "selected_count": len(items),
                 "selected_items": items,
                 "selected_ids": selected_ids}, view=view)

        select.callback = callback
    return select


# 📌 部品ビュー生成
def make_view_classes(ctx: BotContext) -> tuple[Any, Any]:
    """discord.ui.View 系クラスを作る（基底が実ライブラリのため）。"""
    class _ViewCommon:
        payload: dict[str, Any]
        owner_id: int | None
        owner_only: bool
        message: Any
        page_index: int

        async def interaction_check(self, interaction: Any) -> bool:
            if (self.owner_only and self.owner_id is not None
                    and interaction.user.id != self.owner_id):
                await interaction.response.send_message(
                    "この操作は実行した人だけが使えます。",
                    ephemeral=True,
                    allowed_mentions=ctx.discord.AllowedMentions.none())
                return False
            return True

        def _disable_all(self) -> None:
            stack = list(self.children)  # type: ignore[attr-defined]
            while stack:
                item = stack.pop()
                if hasattr(item, "disabled"):
                    try:
                        item.disabled = True
                    except (AttributeError, TypeError):
                        pass
                stack.extend(getattr(item, "children", []) or [])
                accessory = getattr(item, "accessory", None)
                if accessory is not None:
                    stack.append(accessory)

        async def on_timeout(self) -> None:
            self._disable_all()
            if self.message is not None:
                try:
                    await self.message.edit(view=self)
                except Exception as exc:
                    log_message(
                        "debug",
                        "時間切れ部品の無効化表示に失敗しました"
                        f"（{type(exc).__name__}）。")

        def _init_common(self, payload: dict[str, Any],
                         owner_id: int | None) -> None:
            self.payload = payload
            self.owner_id = owner_id
            self.owner_only = bool(payload.get("owner_only"))
            self.message = None
            self.page_index = int(payload.get("page_index", 0))

        @staticmethod
        def _timeout_for(payload: dict[str, Any]) -> float | None:
            components = payload.get("components", [])
            if any(c.get("persistent") for c in components):
                return None
            timeout = payload.get("timeout")
            return float(timeout) if timeout is not None else 180.0
    class SabaView(_ViewCommon, ctx.discord.ui.View):
        def __init__(self, payload: dict[str, Any],
                     owner_id: int | None = None) -> None:
            super().__init__(timeout=self._timeout_for(payload))
            self._init_common(payload, owner_id)
            for component in payload.get("components", []):
                if component["kind"] == "select":
                    self.add_item(ctx.make_select(component, self))
                else:
                    self.add_item(ctx.make_button(component, self))

        async def _turn_page(self, interaction: Any, cid: str) -> None:
            pages = self.payload.get("pages") or []
            if not pages:
                await interaction.response.send_message(
                    "ページがありません。", ephemeral=True)
                return
            if cid == "page_prev":
                self.page_index = max(0, self.page_index - 1)
            elif cid == "page_next":
                self.page_index = min(len(pages) - 1, self.page_index + 1)
            page = pages[self.page_index]
            new_payload = dict(self.payload)
            new_payload["content"] = page["content"]
            new_payload["embeds"] = page["embeds"]
            new_payload["page_index"] = self.page_index
            new_payload["components"] = Runtime._page_components(
                self.page_index, len(pages))
            new_view = ctx.SabaView(new_payload, self.owner_id)
            new_view.message = interaction.message
            kwargs = await ctx.edit_kwargs(new_payload)
            await interaction.response.edit_message(
                view=new_view, **kwargs)
    class SabaLayoutView(_ViewCommon, ctx.discord.ui.LayoutView):
        """Components V2 のレイアウト。"""

        def __init__(self, payload: dict[str, Any],
                     owner_id: int | None = None) -> None:
            super().__init__(timeout=self._timeout_for(payload))
            self._init_common(payload, owner_id)
            layout = payload.get("layout") or {"items": []}
            for item in layout.get("items", []):
                self.add_item(self._build(item))

        def _build(self, item: dict[str, Any]) -> Any:
            kind = item["kind"]
            if kind == "container":
                return ctx.discord.ui.Container(
                    *[self._build(child) for child in item["children"]],
                    accent_colour=item.get("color"),
                    spoiler=bool(item.get("spoiler")))
            if kind == "text":
                return ctx.discord.ui.TextDisplay(item["content"])
            if kind == "separator":
                spacing = (ctx.discord.SeparatorSpacing.large
                           if item.get("spacing") == "large"
                           else ctx.discord.SeparatorSpacing.small)
                return ctx.discord.ui.Separator(
                    visible=bool(item.get("visible", True)),
                    spacing=spacing)
            if kind == "section":
                accessory = item["accessory"]
                if accessory.get("kind") == "button":
                    accessory_item = ctx.make_button(accessory, self)
                else:
                    accessory_item = self._build(accessory)
                return ctx.discord.ui.Section(
                    *[self._build(child) for child in item["children"]],
                    accessory=accessory_item)
            if kind == "thumbnail":
                return ctx.discord.ui.Thumbnail(
                    item["url"],
                    description=item.get("description"),
                    spoiler=bool(item.get("spoiler")))
            if kind == "gallery":
                return ctx.discord.ui.MediaGallery(*[
                    ctx.discord.MediaGalleryItem(
                        child["url"],
                        description=child.get("description"),
                        spoiler=bool(child.get("spoiler")))
                    for child in item["children"]])
            if kind == "action_row":
                children = [ctx.make_button(b, self)
                            for b in item.get("buttons", [])]
                children.extend(ctx.make_select(sel, self)
                                for sel in item.get("selects", []))
                return ctx.discord.ui.ActionRow(*children)
            raise SabaError(f"知らない layout 部品 {kind} です。")
    return SabaView, SabaLayoutView


def make_view(ctx: BotContext, payload: dict[str, Any],
              owner_id: int | None = None) -> Any:
    if payload.get("layout"):
        return ctx.SabaLayoutView(payload, owner_id)
    if not payload.get("components"):
        return None
    return ctx.SabaView(payload, owner_id)


def build_modal(ctx: BotContext, data: dict[str, Any]) -> Any:
    class SabaModal(ctx.discord.ui.Modal):
        def __init__(self) -> None:
            super().__init__(title=data["title"],
                             custom_id=f"sabalang:{data['id']}",
                             timeout=900)
            self.inputs: dict[str, Any] = {}
            self.field_data = {f["name"]: f for f in data["fields"]}
            for field_data in data["fields"]:
                item = self._make_field(field_data)
                self.inputs[field_data["name"]] = item
                self.add_item(ctx.discord.ui.Label(
                    text=field_data["label"],
                    description=field_data.get("description") or None,
                    component=item))

        def _make_field(self, field_data: dict[str, Any]) -> Any:
            kind = field_data.get("kind", "text")
            if kind == "text":
                return ctx.discord.ui.TextInput(
                    style=ctx.discord.TextStyle.paragraph
                    if field_data["style"] == "paragraph"
                    else ctx.discord.TextStyle.short,
                    required=field_data["required"],
                    placeholder=field_data.get("placeholder") or None,
                    default=field_data.get("default") or None,
                    min_length=field_data.get("min_length"),
                    max_length=field_data.get("max_length"),
                    custom_id=field_data["name"],
                )
            if kind == "file_upload":
                return ctx.discord.ui.FileUpload(
                    custom_id=field_data["name"],
                    required=field_data["required"],
                    min_values=field_data.get("min_values"),
                    max_values=field_data.get("max_values"),
                )
            select_kind = {
                "select": "string", "user_select": "user",
                "role_select": "role", "channel_select": "channel",
                "mentionable_select": "mentionable",
            }[kind]
            component = {
                "id": field_data["name"], "select_kind": select_kind,
                "placeholder": field_data.get("placeholder"),
                "options": field_data.get("options", []),
                "channel_types": field_data.get("channel_types", []),
                "default_values": field_data.get("default_values", []),
                "min_values": field_data.get("min_values") or 0,
                "max_values": field_data.get("max_values") or 1,
                "disabled": False,
            }
            return ctx.make_select(component, in_modal=True)

        async def on_submit(self, interaction: Any) -> None:
            values: dict[str, Any] = {}
            for name, item in self.inputs.items():
                field_data = self.field_data[name]
                kind = field_data.get("kind", "text")
                if kind == "text":
                    values[name] = str(item.value)
                    continue
                raw_values = list(getattr(item, "values", []) or [])
                max_values = int(field_data.get("max_values") or 1)
                if kind == "file_upload":
                    attachments = [_AttachmentView(v)
                                   for v in raw_values]
                    problem = self._file_problem(
                        field_data, attachments)
                    if problem:
                        await interaction.response.send_message(
                            problem, ephemeral=True,
                            allowed_mentions=(
                                ctx.discord.AllowedMentions.none()))
                        return
                    values[f"{name}_values"] = attachments
                    values[name] = (
                        attachments[0]
                        if max_values == 1 and attachments
                        else attachments if max_values != 1 else None)
                    continue
                select_kind = {
                    "select": "string", "user_select": "user",
                    "role_select": "role",
                    "channel_select": "channel",
                    "mentionable_select": "mentionable",
                }[kind]
                items = ctx.wrap_selected(select_kind, raw_values)
                values[f"{name}_values"] = items
                values[name] = (
                    items[0] if max_values == 1 and items
                    else items if max_values != 1 else "")
            await ctx.dispatch_component(
                "modal", data["id"], interaction, values)

        @staticmethod
        def _file_problem(field_data: dict[str, Any],
                          attachments: list[Any]) -> str | None:
            # 💡 サイズと拡張子は安全側に検査してから渡す
            max_size = field_data.get("max_size") or 10_000_000
            extensions = field_data.get("extensions") or []
            for attachment in attachments:
                if attachment.size > max_size:
                    return (f"{field_data['label']} のファイルが"
                            f"大きすぎます（{max_size}バイトまで）。")
                if extensions:
                    suffix = (attachment.filename.rsplit(".", 1)[-1]
                              .lower()
                              if "." in attachment.filename else "")
                    if suffix not in extensions:
                        return (f"{field_data['label']} は "
                                + "、".join(extensions)
                                + " のファイルだけ受け付けます。")
            return None

    return SabaModal()


def convert_prefix_value(ctx: BotContext, option: ast.Option, token: str,
                         guild: Any) -> Any:
    kind = option.type_name
    if kind == "string":
        return token
    if kind == "number":
        try:
            value = float(token)
        except ValueError:
            return None
        return int(value) if value.is_integer() else value
    if kind == "integer":
        try:
            return int(token)
        except ValueError:
            return None
    if kind == "boolean":
        lowered = token.lower()
        if lowered in {"true", "yes", "on", "1", "はい"}:
            return True
        if lowered in {"false", "no", "off", "0", "いいえ"}:
            return False
        return None
    member_match = re.fullmatch(r"<@!?([0-9]+)>", token)
    role_match = re.fullmatch(r"<@&([0-9]+)>", token)
    channel_match = re.fullmatch(r"<#([0-9]+)>", token)

    def find_member() -> Any:
        if guild is None:
            return None
        if member_match:
            return guild.get_member(int(member_match.group(1)))
        return next((m for m in guild.members
                     if token in {m.name, m.display_name}), None)

    def find_role() -> Any:
        if guild is None:
            return None
        if role_match:
            return guild.get_role(int(role_match.group(1)))
        return next((r for r in guild.roles if r.name == token), None)

    if kind in {"member", "user"}:
        found = find_member()
        return _MemberView(found) if found is not None else None
    if kind == "role":
        found = find_role()
        return _RoleView(found) if found is not None else None
    if kind in {"channel", "text_channel", "voice_channel"}:
        if guild is None:
            return None
        if channel_match:
            found = guild.get_channel(int(channel_match.group(1)))
        else:
            found = next((c for c in guild.channels
                          if getattr(c, "name", "") == token), None)
        if found is None:
            return None
        view = _ChannelView(found)
        if kind == "voice_channel" and not view.voice:
            return None
        if kind == "text_channel" and view.type not in {
                "text", "news"}:
            return None
        return view
    if kind == "mentionable":
        if role_match:
            found = find_role()
            return (_MentionableView(found, "role")
                    if found is not None else None)
        found = find_member()
        if found is not None:
            return _MentionableView(found, "member")
        found = find_role()
        if found is not None:
            return _MentionableView(found, "role")
        return None
    return None


def option_problem(ctx: BotContext, option: ast.Option, value: Any) -> str | None:
    """選択肢・長さ・添付制限に反する場合の案内文。"""
    if value is None:
        return None
    if option.choices and value not in {
            choice.value for choice in option.choices}:
        return (f"オプション {option.name} は選択肢の中から"
                "選んでください。")
    if option.type_name == "string" and isinstance(value, str):
        if (option.min_length is not None
                and len(value) < option.min_length):
            return (f"オプション {option.name} は "
                    f"{option.min_length} 文字以上にしてください。")
        if (option.max_length is not None
                and len(value) > option.max_length):
            return (f"オプション {option.name} は "
                    f"{option.max_length} 文字以内にしてください。")
    if option.type_name in {"number", "integer"} and isinstance(
            value, (int, float)):
        if option.minimum is not None and value < option.minimum:
            return (f"オプション {option.name} は "
                    f"{option.minimum} 以上にしてください。")
        if option.maximum is not None and value > option.maximum:
            return (f"オプション {option.name} は "
                    f"{option.maximum} 以下にしてください。")
    if option.type_name == "attachment":
        size = int(getattr(value, "size", 0) or 0)
        filename = str(getattr(value, "filename", ""))
        if option.max_size is not None and size > option.max_size:
            return (f"オプション {option.name} のファイルが"
                    f"大きすぎます（{option.max_size}バイトまで）。")
        if option.extensions:
            suffix = (filename.rsplit(".", 1)[-1].lower()
                      if "." in filename else "")
            if suffix not in option.extensions:
                return (f"オプション {option.name} は "
                        + "、".join(option.extensions)
                        + " のファイルだけ受け付けます。")
    return None


# 📌 追加イベント
def _bot_has_permissions(ctx: BotContext, guild: Any, permissions: list[str],
                         channel: Any = None) -> bool:
    if not permissions or guild is None:
        return True
    me = getattr(guild, "me", None)
    # 💡 チャンネルが分かれば権限上書きを反映した実効権限で判定する
    raw_channel = _unwrap(channel) if channel is not None else None
    permissions_for = getattr(raw_channel, "permissions_for", None)
    if me is not None and callable(permissions_for):
        try:
            perms = permissions_for(me)
        except Exception as exc:
            log_message(
                "debug",
                "実効権限を取得できませんでした"
                f"（{type(exc).__name__}）。")
            perms = getattr(me, "guild_permissions", None)
    else:
        perms = getattr(me, "guild_permissions", None)
    if perms is None:
        return True
    if getattr(perms, "administrator", False):
        return True
    return all(bool(getattr(perms, name, False))
               for name in permissions)


def _thread_member_view(ctx: BotContext, thread_member: Any) -> Any:
    thread = thread_member.thread
    guild = thread.guild
    member = guild.get_member(thread_member.id)
    if member is None:
        member = SimpleNamespace(
            id=thread_member.id, name=str(thread_member.id),
            display_name=str(thread_member.id), guild=guild,
            roles=[], bot=False)
    return _MemberView(member), thread, guild


def _scheduled_context(ctx: BotContext, event: Any) -> dict[str, Any]:
    view = _ScheduledEventView(event)
    return {"event": view, "scheduled_event": view,
            "channel": view.channel,
            "guild": _GuildView(event.guild)}
