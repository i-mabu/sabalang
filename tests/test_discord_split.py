# 📌 discord_adapter分割の回帰検査
"""run_bot の部品分割後も組み立てと登録が通ることを確かめる。

実Discordへは接続せず、最小の偽 discord モジュールを使う。
"""

import asyncio
import types
import unittest
from unittest import mock

from sabalang import parse_source
from sabalang.discord_adapter import _bind_parts
from sabalang.discord_context import BotContext, make_client_class
from sabalang.discord_events import EVENT_HANDLERS, register_events


def fake_discord():
    discord = types.SimpleNamespace()

    class View:
        def __init__(self, timeout=None):
            self.timeout = timeout
            self.children = []

        def add_item(self, item):
            self.children.append(item)

        def stop(self):
            pass

    class LayoutView(View):
        pass

    class Button:
        def __init__(self, **kwargs):
            self.kwargs = kwargs
            self.disabled = False

    class Select:
        def __init__(self, **kwargs):
            self.kwargs = kwargs
            self.disabled = False
            self.options = kwargs.get("options", [])

    class Modal:
        def __init__(self, **kwargs):
            self.kwargs = kwargs
            self.children = []

        def add_item(self, item):
            self.children.append(item)

    class TextInput:
        def __init__(self, **kwargs):
            self.kwargs = kwargs

    class Label:
        def __init__(self, **kwargs):
            self.kwargs = kwargs

    discord.ui = types.SimpleNamespace(
        View=View, LayoutView=LayoutView, Button=Button,
        Select=Select, Modal=Modal, TextInput=TextInput,
        Label=Label, FileUpload=TextInput,
        button=lambda **kw: (lambda fn: fn),
        select=lambda **kw: (lambda fn: fn))
    discord.ButtonStyle = types.SimpleNamespace(
        primary=1, secondary=2, success=3, danger=4, link=5)
    discord.TextStyle = types.SimpleNamespace(short=1, paragraph=2)
    class AllowedMentions:
        def __init__(self, **kwargs):
            self.kwargs = kwargs

        @classmethod
        def none(cls):
            return cls()

        @classmethod
        def all(cls):
            return cls()

    discord.AllowedMentions = AllowedMentions
    discord.Embed = lambda **kw: types.SimpleNamespace(**kw)
    discord.File = lambda *a, **kw: types.SimpleNamespace(
        args=a, kwargs=kw)
    discord.Poll = object
    discord.Object = lambda id: types.SimpleNamespace(id=id)
    discord.Permissions = lambda **kw: types.SimpleNamespace(**kw)
    discord.Member = type("Member", (), {})
    discord.Role = type("Role", (), {})
    discord.User = type("User", (), {})
    discord.TextChannel = type("TextChannel", (), {})
    discord.VoiceChannel = type("VoiceChannel", (), {})
    discord.Attachment = type("Attachment", (), {})
    discord.abc = types.SimpleNamespace(
        GuildChannel=type("GuildChannel", (), {}))
    return discord


def make_ctx():
    program = parse_source(
        'bot "b" {\n  intents guilds\n}\n'
        'command ping {\n  description "p"\n  reply "pong"\n}\n')
    ctx = BotContext(program=program, bot_decl=program.bot,
                     discord=fake_discord(),
                     app_commands=types.SimpleNamespace(
                         Translator=object,
                         locale_str=lambda text, **kw: text))
    _bind_parts(ctx)
    return ctx


class DiscordSplitTest(unittest.TestCase):
    def test_bind_parts_and_factories(self):
        ctx = make_ctx()
        self.assertIsNotNone(ctx.SabaView)
        self.assertIsNotNone(ctx.SabaLayoutView)
        self.assertIsNotNone(ctx.MessageAdapter)
        self.assertIsNotNone(ctx.InteractionAdapter)
        self.assertIsNotNone(ctx.LogAdapter)
        self.assertIn("string", ctx.type_map)
        # 💡 アダプタはミックスイン合成で全操作を持つ
        adapter = ctx.LogAdapter()
        for name in ("kick", "create_channel", "create_thread",
                     "create_automod_rule", "make_image",
                     "join_voice", "reaction_users", "find_member"):
            self.assertTrue(callable(getattr(adapter, name)), name)

    def test_register_events_names(self):
        ctx = make_ctx()
        registered = []
        ctx.client = types.SimpleNamespace(
            event=lambda fn: registered.append(fn.__name__))
        register_events(ctx)
        self.assertEqual(
            registered, [h.__name__ for h in EVENT_HANDLERS])
        self.assertIn("on_ready", registered)
        self.assertIn("on_message", registered)

    def test_payload_helpers(self):
        ctx = make_ctx()
        embed = ctx.build_embed({"title": "t", "description": "d"})
        self.assertEqual(embed.title, "t")
        kwargs = asyncio.run(ctx.payload_kwargs(
            {"content": "hi", "embeds": [], "components": []}))
        self.assertEqual(kwargs["content"], "hi")

    def test_client_setup_hook_sync_only(self):
        ctx = make_ctx()
        ctx.sync_only = True
        synced = []

        async def fake_sync():
            synced.append(True)

        ctx.sync_commands = fake_sync

        class Base:
            def __init__(self, **kwargs):
                self.kwargs = kwargs
                self.closed = False

            async def close(self):
                self.closed = True

        ctx.client_base = Base
        ctx.intents = "intents"
        ctx.app_commands.CommandTree = lambda client: "tree"
        client = make_client_class(ctx)()
        asyncio.run(client.setup_hook())
        self.assertEqual(synced, [True])
        self.assertTrue(client.closed)
        self.assertEqual(client.tree, "tree")

    def test_run_bot_requires_shared_path_still(self):
        # 💡 分割前と同じく、接続前に設定不備で止まる
        from sabalang.discord_adapter import run_bot
        from sabalang.errors import SabaError

        program = parse_source(
            'bot "b" {\n  intents guilds\n}\n'
            'store shared guild {\n  total: number default 0\n}\n'
            'command ping {\n  description "p"\n'
            '  reply "pong"\n}\n')
        with mock.patch.dict("os.environ", {}, clear=True):
            with self.assertRaises(SabaError):
                run_bot(program, "dummy-token")


if __name__ == "__main__":
    unittest.main()
