# 📌 実Discord接続のアダプタ
"""言語側の操作を discord.py の呼び出しへ変換するアダプタ群。

ModerationMixin は操作の種類ごとに分けたミックスインの合成。
クラス生成は基底や共有状態（ctx）に依存するため工場関数にする。
"""

import asyncio
from types import SimpleNamespace
from typing import Any

from .discord_context import BotContext
from .discord_moderation import make_moderation_mixin
from .discord_views import (
    _MessageView,
    _is_unknown_interaction,
    _unwrap,
    _view_kwargs,
)
from .errors import SabaError
from .logbook import log_message


# 📌 アダプタ生成
def make_adapter_classes(ctx: BotContext) -> tuple[Any, Any, Any]:
    """Message / Interaction / Log アダプタクラスを作る。"""
    ModerationMixin = make_moderation_mixin(ctx)

    class MessageAdapter(ModerationMixin):
        def __init__(self, message: Any) -> None:
            self.message = message

        def _guild_raw(self) -> Any:
            return getattr(self.message, "guild", None)

        async def reply(self, payload: Any, ephemeral: bool = False) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = ctx.make_view(payload, self.message.author.id)
            if payload.get("reference") is not None:
                sent = await self.message.channel.send(
                    **_view_kwargs(view), **await ctx.payload_kwargs(payload, reference=True))
            else:
                allowed = payload.get("allowed_mentions") or {}
                sent = await self.message.reply(
                    **_view_kwargs(view), mention_author=bool(
                        allowed.get("replied_user")),
                    **await ctx.payload_kwargs(payload))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = ctx.make_view(payload, self.message.author.id)
            sent = await _unwrap(channel).send(
                **_view_kwargs(view), **await ctx.payload_kwargs(payload, reference=True))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def defer(self, ephemeral: bool = False,
                        thinking: bool = False) -> None:
            raise SabaError(
                "defer はコマンドや部品の応答でだけ使えます。")

        async def followup(self, payload: Any,
                           ephemeral: bool = False) -> None:
            raise SabaError(
                "followup はコマンドや部品の応答でだけ使えます。")

        async def show_modal(self, modal: dict[str, Any]) -> None:
            print("モーダルはコマンドかボタンから開いてください。")

        def log(self, text: str, level: str = "info") -> None:
            log_message(level, text)

    class InteractionAdapter(ModerationMixin):
        # 💡 応答期限（3秒）対策: 処理が長引いたら自動で defer し、
        # それでも期限切れになったらチャンネル送信へ倒す
        # （2026-12-23実機で /ranking の応答が期限切れになった）
        AUTO_DEFER_SECONDS = 2.0

        def __init__(self, interaction: Any, view: Any = None) -> None:
            self.interaction = interaction
            self.view = view
            self._response_lock = asyncio.Lock()
            self._responding = False
            self._auto_deferred = False
            self._auto_defer_task: Any = None

        def _guild_raw(self) -> Any:
            return getattr(self.interaction, "guild", None)

        def start_auto_defer(self) -> None:
            if self._auto_defer_task is None:
                self._auto_defer_task = asyncio.ensure_future(
                    self._auto_defer())

        def stop_auto_defer(self) -> None:
            task = self._auto_defer_task
            self._auto_defer_task = None
            if task is not None and not task.done():
                task.cancel()

        async def _auto_defer(self) -> None:
            try:
                await asyncio.sleep(self.AUTO_DEFER_SECONDS)
                async with self._response_lock:
                    if (self._responding
                            or self.interaction.response.is_done()):
                        return
                    self._responding = True
                    try:
                        await self.interaction.response.defer(
                            thinking=True)
                        self._auto_deferred = True
                    finally:
                        self._responding = False
            except asyncio.CancelledError:
                raise
            except Exception as exc:
                # 💡 自動defer失敗時は通常の応答経路に任せる
                log_message(
                    "debug",
                    "自動deferに失敗しました"
                    f"（{type(exc).__name__}）。")

        async def _fallback_send(self, payload: dict[str, Any],
                                 view: Any, ephemeral: bool) -> Any:
            """期限切れ時に通常メッセージとして届ける。"""
            kwargs = await ctx.payload_kwargs(payload)
            if ephemeral:
                # 💡 本人だけに見せる意図を保つためDMへ送る
                return await self.interaction.user.send(
                    **_view_kwargs(view), **kwargs)
            channel = getattr(self.interaction, "channel", None)
            if channel is None:
                raise SabaError(
                    "応答の期限が切れ、送信先も分かりませんでした。")
            return await channel.send(
                **_view_kwargs(view), **kwargs)

        async def _cleanup_auto_defer(self) -> None:
            if not self._auto_deferred:
                return
            self._auto_deferred = False
            try:
                await self.interaction.delete_original_response()
            except Exception as exc:
                log_message(
                    "debug",
                    "自動deferの後始末に失敗しました"
                    f"（{type(exc).__name__}）。")

        async def defer(self, ephemeral: bool = False,
                        thinking: bool = False) -> None:
            async with self._response_lock:
                if self._auto_deferred:
                    # 💡 自動defer済みなら明示deferは成功扱いにする
                    return
                if self.interaction.response.is_done():
                    raise SabaError(
                        "defer は最初の応答として1回だけ使えます。")
                self._responding = True
                try:
                    await self.interaction.response.defer(
                        ephemeral=ephemeral, thinking=thinking)
                finally:
                    self._responding = False

        async def followup(self, payload: Any,
                           ephemeral: bool = False) -> None:
            if not self.interaction.response.is_done():
                raise SabaError(
                    "followup の前に defer か reply が必要です。")
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            if payload.get("reference") is not None:
                raise SabaError(
                    "followup に reply_to は使えません。"
                    "send で送ってください。")
            view = ctx.make_view(payload, self.interaction.user.id)
            try:
                sent = await self.interaction.followup.send(
                    ephemeral=ephemeral, **_view_kwargs(view), wait=True,
                    **await ctx.payload_kwargs(payload))
            except Exception as exc:
                if not _is_unknown_interaction(exc):
                    raise
                sent = await self._fallback_send(payload, view, ephemeral)
            await self._cleanup_auto_defer()
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def reply(self, payload: Any, ephemeral: bool = False) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            if payload.get("reference") is not None:
                raise SabaError(
                    "コマンドや部品の reply に reply_to は使えません。"
                    "send で送ってください。")
            view = ctx.make_view(payload, self.interaction.user.id)
            async with self._response_lock:
                self._responding = True
                try:
                    if self.interaction.response.is_done():
                        sent = await self.interaction.followup.send(
                            ephemeral=ephemeral, **_view_kwargs(view),
                            wait=True, **await ctx.payload_kwargs(payload))
                    else:
                        response = await (
                            self.interaction.response.send_message(
                                ephemeral=ephemeral,
                                **_view_kwargs(view),
                                **await ctx.payload_kwargs(payload)))
                        try:
                            sent = await (
                                self.interaction.original_response())
                        except Exception as exc:
                            # 💡 送信自体は済んでいるため、IDだけの
                            # 表示で続行する
                            log_message(
                                "debug",
                                "送信済みメッセージを取得できません"
                                f"でした（{type(exc).__name__}）。")
                            sent = SimpleNamespace(
                                id=getattr(response, "message_id", 0),
                                author=getattr(ctx.client, "user", None)
                                or self.interaction.user,
                                channel=self.interaction.channel,
                                guild=getattr(
                                    self.interaction, "guild", None),
                                content=payload.get("content", ""))
                except Exception as exc:
                    if not _is_unknown_interaction(exc):
                        raise
                    sent = await self._fallback_send(
                        payload, view, ephemeral)
                finally:
                    self._responding = False
            await self._cleanup_auto_defer()
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            view = ctx.make_view(payload, self.interaction.user.id)
            sent = await _unwrap(channel).send(
                **_view_kwargs(view), **await ctx.payload_kwargs(payload, reference=True))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def update(self, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            view = ctx.make_view(payload, self.interaction.user.id)
            kwargs = await ctx.edit_kwargs(payload)
            async with self._response_lock:
                self._responding = True
                try:
                    if self.interaction.response.is_done():
                        message = getattr(
                            self.interaction, "message", None)
                        if message is not None:
                            await message.edit(view=view, **kwargs)
                    else:
                        await self.interaction.response.edit_message(
                            view=view, **kwargs)
                finally:
                    self._responding = False
            # 💡 自動deferの「考え中」を孤児にしない
            await self._cleanup_auto_defer()
            if view is not None:
                view.message = getattr(self.interaction, "message", None)

        async def show_modal(self, modal: dict[str, Any]) -> None:
            async with self._response_lock:
                if self.interaction.response.is_done():
                    raise SabaError(
                        "モーダルは最初の応答として開いてください。"
                        "defer や reply の後には開けません。")
                self._responding = True
                try:
                    await self.interaction.response.send_modal(
                        ctx.build_modal(modal))
                finally:
                    self._responding = False

        async def disable_components(self) -> None:
            if self.view is None:
                return
            disable = getattr(self.view, "_disable_all", None)
            if disable is not None:
                disable()
            else:
                for item in self.view.children:
                    item.disabled = True
            message = getattr(self.interaction, "message", None)
            if message is not None:
                await message.edit(view=self.view)

        def log(self, text: str, level: str = "info") -> None:
            log_message(level, text)

    class LogAdapter(ModerationMixin):
        def __init__(self, guild: Any = None,
                     message: Any = None) -> None:
            self.guild = guild
            self.message = message

        def _guild_raw(self) -> Any:
            if self.guild is not None:
                return _unwrap(self.guild)
            if self.message is not None:
                return getattr(self.message, "guild", None)
            return None

        async def reply(self, payload: Any, ephemeral: bool = False) -> None:
            if self.message is not None:
                if isinstance(payload, str):
                    payload = {"content": payload, "embeds": [],
                               "components": []}
                view = ctx.make_view(payload)
                if payload.get("reference") is not None:
                    sent = await self.message.channel.send(
                        **_view_kwargs(view),
                        **await ctx.payload_kwargs(payload, reference=True))
                else:
                    sent = await self.message.reply(
                        **_view_kwargs(view), **await ctx.payload_kwargs(payload))
                if view is not None:
                    view.message = sent
                payload["message"] = _MessageView(sent)
                return payload["message"]
            print(payload.get("content", "") if isinstance(payload, dict)
                  else payload)

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = ctx.make_view(payload)
            sent = await _unwrap(channel).send(
                **_view_kwargs(view), **await ctx.payload_kwargs(payload, reference=True))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def defer(self, ephemeral: bool = False,
                        thinking: bool = False) -> None:
            raise SabaError(
                "defer はコマンドや部品の応答でだけ使えます。")

        async def followup(self, payload: Any,
                           ephemeral: bool = False) -> None:
            raise SabaError(
                "followup はコマンドや部品の応答でだけ使えます。")

        def log(self, text: str, level: str = "info") -> None:
            log_message(level, text)
    return MessageAdapter, InteractionAdapter, LogAdapter
