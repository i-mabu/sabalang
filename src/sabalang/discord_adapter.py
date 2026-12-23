# 📌 実Discord接続
"""discord.py を使う実接続。任意依存として分離する。"""

import inspect
from typing import Any

from . import ast_nodes as ast
from .errors import SabaError
from .runtime import Runtime


# 📌 値の包み直し
class _MemberView:
    """discord.Member / User を SabaLang のプロパティ形へそろえる。"""

    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(raw.id)
        self.name = str(getattr(raw, "name", ""))
        self.display_name = str(getattr(raw, "display_name", self.name))
        self.mention = str(getattr(raw, "mention", f"<@{self.id}>"))
        self.bot = bool(getattr(raw, "bot", False))


class _ChannelView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", ""))
        self.name = str(getattr(raw, "name", "DM"))
        self.mention = str(getattr(raw, "mention", f"<#{self.id}>"))
        self.type = str(getattr(raw, "type", "text"))


class _GuildView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "")) if raw is not None else ""
        self.name = str(getattr(raw, "name", "")) if raw is not None else ""
        self.member_count = (
            int(getattr(raw, "member_count", 0) or 0) if raw is not None else 0
        )


class _MessageView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(raw.id)
        self.content = str(getattr(raw, "content", ""))
        self.author = _MemberView(raw.author)
        self.channel = _ChannelView(raw.channel)
        self.guild = _GuildView(getattr(raw, "guild", None))


class _InteractionView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(raw.id)
        self.member = _MemberView(raw.user)
        self.author = self.member
        self.channel = _ChannelView(raw.channel)
        self.guild = _GuildView(getattr(raw, "guild", None))


class _ComponentView:
    def __init__(self, component_id: str) -> None:
        self.id = component_id


class _BotInfo:
    def __init__(self, name: str) -> None:
        self.name = name


def _unwrap(value: Any) -> Any:
    return getattr(value, "raw", value)


def run_bot(program: ast.Program, token: str) -> None:
    """実Discordへ接続して Bot を動かす。"""
    try:
        import discord
        from discord import app_commands
    except ImportError as exc:
        raise SabaError(
            "discord.py が入っていません。"
            "pip install 'sabalang[discord]' で入れてください。"
        ) from exc

    assert program.bot is not None
    bot_decl = program.bot

    intents = discord.Intents.none()
    for name in bot_decl.intents:
        if hasattr(intents, name):
            setattr(intents, name, True)

    class SabaClient(discord.Client):
        def __init__(self) -> None:
            super().__init__(intents=intents)
            self.tree = app_commands.CommandTree(self)

        async def setup_hook(self) -> None:
            await self.tree.sync()

    client = SabaClient()
    bot_info = _BotInfo(bot_decl.name)

    # 📌 画面部品の変換
    def build_embed(data: dict[str, Any]) -> Any:
        embed = discord.Embed(
            title=data.get("title") or None,
            description=data.get("description") or None,
            color=data.get("color"),
            url=data.get("url") or None,
        )
        if data.get("footer"):
            embed.set_footer(text=data["footer"])
        if data.get("author"):
            embed.set_author(name=data["author"])
        if data.get("thumbnail"):
            embed.set_thumbnail(url=data["thumbnail"])
        if data.get("image"):
            embed.set_image(url=data["image"])
        for field_data in data.get("fields", []):
            embed.add_field(name=field_data["name"],
                            value=field_data["value"],
                            inline=field_data.get("inline", False))
        return embed

    def payload_kwargs(payload: dict[str, Any]) -> dict[str, Any]:
        kwargs: dict[str, Any] = {
            "allowed_mentions": discord.AllowedMentions.none()}
        if payload.get("content"):
            kwargs["content"] = payload["content"]
        embeds = [build_embed(e) for e in payload.get("embeds", [])]
        if embeds:
            kwargs["embeds"] = embeds
        return kwargs

    async def dispatch_component(event: str, target_id: str,
                                 interaction: Any,
                                 extra: dict[str, Any] | None = None,
                                 view: Any = None) -> None:
        handler = next((h for h in program.handlers
                        if h.event == event and h.target_id == target_id), None)
        if handler is None:
            if not interaction.response.is_done():
                await interaction.response.send_message(
                    "この部品は期限切れか、もう使えません。",
                    ephemeral=True,
                    allowed_mentions=discord.AllowedMentions.none())
            return
        view_info = _InteractionView(interaction)
        raw_message = getattr(interaction, "message", None)
        context: dict[str, Any] = {
            "interaction": view_info, "member": view_info.member,
            "author": view_info.member, "channel": view_info.channel,
            "guild": view_info.guild, "bot": bot_info,
            "message": _MessageView(raw_message) if raw_message else None,
            "component": _ComponentView(target_id),
        }
        context.update(extra or {})
        runtime = Runtime(
            program, InteractionAdapter(interaction, view), context, event)
        try:
            await runtime.run_body(handler.body)
        except SabaError as exc:
            print(exc.format())
            adapter = InteractionAdapter(interaction, view)
            await adapter.reply(
                {"content": "エラーが発生しました。", "embeds": [],
                 "components": []}, ephemeral=True)

    class SabaView(discord.ui.View):
        def __init__(self, payload: dict[str, Any],
                     owner_id: int | None = None) -> None:
            components = payload.get("components", [])
            persistent = any(c.get("persistent") for c in components)
            timeout = None if persistent else (
                payload.get("timeout") if payload.get("timeout") is not None
                else 180.0)
            super().__init__(timeout=timeout)
            self.payload = payload
            self.owner_id = owner_id
            self.owner_only = bool(payload.get("owner_only"))
            self.message: Any = None
            self.page_index = int(payload.get("page_index", 0))
            for component in components:
                self.add_item(self._make_item(component))

        async def interaction_check(self, interaction: Any) -> bool:
            if (self.owner_only and self.owner_id is not None
                    and interaction.user.id != self.owner_id):
                await interaction.response.send_message(
                    "この操作は実行した人だけが使えます。",
                    ephemeral=True,
                    allowed_mentions=discord.AllowedMentions.none())
                return False
            return True

        async def on_timeout(self) -> None:
            for item in self.children:
                item.disabled = True
            if self.message is not None:
                try:
                    await self.message.edit(view=self)
                except Exception:
                    pass

        def _make_item(self, component: dict[str, Any]) -> Any:
            if component["kind"] == "select":
                return self._make_select(component)
            return self._make_button(component)

        def _make_button(self, component: dict[str, Any]) -> Any:
            style_map = {
                "primary": discord.ButtonStyle.primary,
                "secondary": discord.ButtonStyle.secondary,
                "success": discord.ButtonStyle.success,
                "danger": discord.ButtonStyle.danger,
                "link": discord.ButtonStyle.link,
            }
            button = discord.ui.Button(
                label=component.get("label") or None,
                style=style_map.get(component.get("style"),
                                    discord.ButtonStyle.primary),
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
                        await self._turn_page(interaction, cid)
                    else:
                        await dispatch_component(
                            "button", cid, interaction, view=self)
                button.callback = callback
            return button

        def _make_select(self, component: dict[str, Any]) -> Any:
            options = [
                discord.SelectOption(
                    label=option["label"], value=option["value"],
                    description=option.get("description"),
                    emoji=option.get("emoji"))
                for option in component.get("options", [])]
            select = discord.ui.Select(
                placeholder=component.get("placeholder"),
                options=options,
                min_values=int(component.get("min_values", 1)),
                max_values=int(component.get("max_values", 1)),
                disabled=bool(component.get("disabled")),
                custom_id=f"sabalang:{component['id']}",
            )

            async def callback(interaction: Any,
                               cid: str = component["id"],
                               item: Any = select) -> None:
                values = list(item.values)
                await dispatch_component(
                    "select", cid, interaction,
                    {"selected": values[0] if values else "",
                     "selected_count": len(values)}, view=self)

            select.callback = callback
            return select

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
            new_view = SabaView(new_payload, self.owner_id)
            new_view.message = interaction.message
            kwargs = payload_kwargs(new_payload)
            kwargs.setdefault("content", None)
            if not new_payload.get("embeds"):
                kwargs["embeds"] = []
            await interaction.response.edit_message(view=new_view, **kwargs)

    def make_view(payload: dict[str, Any],
                  owner_id: int | None = None) -> Any:
        if not payload.get("components"):
            return None
        return SabaView(payload, owner_id)

    def build_modal(data: dict[str, Any]) -> Any:
        class SabaModal(discord.ui.Modal):
            def __init__(self) -> None:
                super().__init__(title=data["title"],
                                 custom_id=f"sabalang:{data['id']}",
                                 timeout=900)
                self.inputs: dict[str, Any] = {}
                for field_data in data["fields"]:
                    text_input = discord.ui.TextInput(
                        label=field_data["label"],
                        style=discord.TextStyle.paragraph
                        if field_data["style"] == "paragraph"
                        else discord.TextStyle.short,
                        required=field_data["required"],
                        placeholder=field_data.get("placeholder") or None,
                        default=field_data.get("default") or None,
                        min_length=field_data.get("min_length"),
                        max_length=field_data.get("max_length"),
                        custom_id=field_data["name"],
                    )
                    self.inputs[field_data["name"]] = text_input
                    self.add_item(text_input)

            async def on_submit(self, interaction: Any) -> None:
                values = {name: str(item.value)
                          for name, item in self.inputs.items()}
                await dispatch_component(
                    "modal", data["id"], interaction, values)

        return SabaModal()


    # 📌 送信アダプタ
    class MessageAdapter:
        def __init__(self, message: Any) -> None:
            self.message = message

        async def reply(self, payload: Any, ephemeral: bool = False) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.message.author.id)
            sent = await self.message.reply(
                view=view, **payload_kwargs(payload))
            if view is not None:
                view.message = sent

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.message.author.id)
            sent = await _unwrap(channel).send(
                view=view, **payload_kwargs(payload))
            if view is not None:
                view.message = sent

        async def show_modal(self, modal: dict[str, Any]) -> None:
            print("モーダルはコマンドかボタンから開いてください。")

        def log(self, text: str) -> None:
            print(text)

    class InteractionAdapter:
        def __init__(self, interaction: Any, view: Any = None) -> None:
            self.interaction = interaction
            self.view = view

        async def reply(self, payload: Any, ephemeral: bool = False) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.interaction.user.id)
            if self.interaction.response.is_done():
                sent = await self.interaction.followup.send(
                    ephemeral=ephemeral, view=view,
                    wait=True, **payload_kwargs(payload))
            else:
                await self.interaction.response.send_message(
                    ephemeral=ephemeral, view=view,
                    **payload_kwargs(payload))
                sent = await self.interaction.original_response()
            if view is not None:
                view.message = sent

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.interaction.user.id)
            sent = await _unwrap(channel).send(
                view=view, **payload_kwargs(payload))
            if view is not None:
                view.message = sent

        async def update(self, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.interaction.user.id)
            kwargs = payload_kwargs(payload)
            kwargs.setdefault("content", None)
            if not payload.get("embeds"):
                kwargs["embeds"] = []
            if self.interaction.response.is_done():
                message = getattr(self.interaction, "message", None)
                if message is not None:
                    await message.edit(view=view, **kwargs)
            else:
                await self.interaction.response.edit_message(
                    view=view, **kwargs)
            if view is not None:
                view.message = getattr(self.interaction, "message", None)

        async def show_modal(self, modal: dict[str, Any]) -> None:
            await self.interaction.response.send_modal(build_modal(modal))

        async def disable_components(self) -> None:
            if self.view is None:
                return
            for item in self.view.children:
                item.disabled = True
            message = getattr(self.interaction, "message", None)
            if message is not None:
                await message.edit(view=self.view)

        def log(self, text: str) -> None:
            print(text)

    class LogAdapter:
        async def reply(self, payload: Any, ephemeral: bool = False) -> None:
            print(payload.get("content", "") if isinstance(payload, dict)
                  else payload)

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload)
            sent = await _unwrap(channel).send(
                view=view, **payload_kwargs(payload))
            if view is not None:
                view.message = sent

        def log(self, text: str) -> None:
            print(text)

    # 📌 イベント
    _persistent_registered = False

    def register_persistent() -> None:
        nonlocal _persistent_registered
        if _persistent_registered:
            return
        _persistent_registered = True
        bodies = [h.body for h in program.handlers]
        bodies.extend(c.body for c in program.commands)
        stack: list[Any] = [stmt for body in bodies for stmt in body]
        components: list[dict[str, Any]] = []
        seen: set[str] = set()
        # 💡 永続部品は固定ラベルだけなので、文脈なしで組み立てられる
        helper = Runtime(program, LogAdapter(), {}, "ready")
        while stack:
            node = stack.pop()
            payload_decl = getattr(node, "payload", None)
            if payload_decl is not None:
                for button in payload_decl.buttons:
                    if button.persistent and button.id not in seen:
                        seen.add(button.id)
                        components.append(helper._button(button))
                for select in payload_decl.selects:
                    if select.persistent and select.id not in seen:
                        seen.add(select.id)
                        components.append(helper._select(select))
            for attr in ("then_body", "else_body"):
                stack.extend(getattr(node, attr, []) or [])
        if components:
            client.add_view(SabaView({
                "content": "", "embeds": [], "components": components,
                "timeout": None, "owner_only": False, "pages": []}))

    @client.event
    async def on_ready() -> None:
        register_persistent()
        for handler in program.handlers:
            if handler.event != "ready":
                continue
            runtime = Runtime(
                program, LogAdapter(), {"bot": bot_info}, "ready"
            )
            try:
                await runtime.run_body(handler.body)
            except SabaError as exc:
                print(exc.format())

    @client.event
    async def on_message(message: Any) -> None:
        # 💡 Bot自身のメッセージは既定で処理しない
        if client.user is not None and message.author.id == client.user.id:
            return
        view = _MessageView(message)
        context = {
            "message": view,
            "author": view.author,
            "member": view.author,
            "channel": view.channel,
            "guild": view.guild,
            "bot": bot_info,
        }
        for handler in program.handlers:
            if handler.event != "message":
                continue
            runtime = Runtime(program, MessageAdapter(message), context, "message")
            try:
                await runtime.run_body(handler.body)
            except SabaError as exc:
                print(exc.format())

    # 📌 スラッシュコマンド登録
    type_map = {
        "string": str,
        "number": float,
        "boolean": bool,
        "member": discord.Member,
        "channel": discord.TextChannel,
    }

    def make_callback(command: ast.Command) -> Any:
        async def callback(interaction: Any, **kwargs: Any) -> None:
            view = _InteractionView(interaction)
            context: dict[str, Any] = {
                "interaction": view,
                "member": view.member,
                "author": view.member,
                "channel": view.channel,
                "guild": view.guild,
                "bot": bot_info,
            }
            for option in command.options:
                value = kwargs.get(option.name)
                if value is None and option.has_default:
                    value = option.default
                if option.type_name == "member" and value is not None:
                    value = _MemberView(value)
                elif option.type_name == "channel" and value is not None:
                    value = _ChannelView(value)
                context[option.name] = value
            runtime = Runtime(
                program, InteractionAdapter(interaction), context, "command"
            )
            try:
                await runtime.run_body(command.body)
            except SabaError as exc:
                print(exc.format())
                adapter = InteractionAdapter(interaction)
                await adapter.reply({"content": "エラーが発生しました。", "embeds": [], "components": []}, ephemeral=True)

        # 💡 discord.py が読む署名と型注釈を組み立てる
        params = [
            inspect.Parameter(
                "interaction",
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=discord.Interaction,
            )
        ]
        annotations: dict[str, Any] = {"interaction": discord.Interaction}
        for option in command.options:
            annotation = type_map[option.type_name]
            if not option.required:
                annotation = annotation | None  # type: ignore[operator]
            default = (
                inspect.Parameter.empty if option.required else None
            )
            params.append(
                inspect.Parameter(
                    option.name,
                    inspect.Parameter.POSITIONAL_OR_KEYWORD,
                    default=default,
                    annotation=annotation,
                )
            )
            annotations[option.name] = annotation
        callback.__signature__ = inspect.Signature(params)  # type: ignore[attr-defined]
        callback.__annotations__ = annotations
        return callback

    for command in program.commands:
        app_command = app_commands.Command(
            name=command.name,
            description=command.description[:100],
            callback=make_callback(command),
        )
        for option in command.options:
            if option.name in app_command._params:  # noqa: SLF001
                param = app_command._params[option.name]  # noqa: SLF001
                param.description = option.description[:100]
                if option.type_name == "number":
                    if option.minimum is not None:
                        param.min_value = float(option.minimum)
                    if option.maximum is not None:
                        param.max_value = float(option.maximum)
        client.tree.add_command(app_command)

    client.run(token)
