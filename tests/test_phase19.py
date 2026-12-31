# 📌 第19段階（予約語の名前・オプション順序・型・ping）のテスト
"""disable / reset / stop / title、integer / text_channel、
bot.ping / bot.uptime の検証（#9）。

実Discordへは接続しない。登録順は偽Discordの
registered_option_names で確認する。
"""

import unittest
from pathlib import Path
from types import SimpleNamespace

from sabalang import (
    FakeChannel,
    FakeDiscord,
    FakeGuild,
    FakeMember,
    SabaError,
    parse_source,
)
from sabalang.checker import check_program
from sabalang.commands import registration_options
from sabalang.discord_adapter import _BotInfo
from sabalang.ops import run_tests

ROOT = Path(__file__).resolve().parent.parent

BASE = """
bot "optionbot" {
  intents guilds, guild_messages, message_content
  prefix "!"
}
command_group welcome {
  description "ようこそ設定"
  command disable {
    description "無効化"
    reply ephemeral "disabled"
  }
  command "reset" {
    description "初期化"
    reply ephemeral "reset done"
  }
}
command_group transcribe {
  description "文字起こし"
  command stop {
    description "停止"
    option destination: text_channel {
      description "投稿先"
    }
    option speaker: integer {
      description "話者"
      min 0
      max 100
      default 1
    }
    if destination exists {
      reply ephemeral "stop {speaker} {destination.name}"
    } else {
      reply ephemeral "stop {speaker}"
    }
  }
}
command role-panel {
  description "パネル"
  option title: string {
    description "題名"
    required
  }
  title = title + "!"
  reply ephemeral "panel {title}"
}
command dictionary {
  description "辞書"
  option target: member {
    description "対象"
  }
  option word: string {
    description "単語"
    required
  }
  option note: string {
    description "メモ"
  }
  option count: integer {
    description "件数"
    required
    min 1
  }
  reply ephemeral "dict {word} {count}"
}
command ping {
  description "応答"
  reply ephemeral "pong {bot.ping} {bot.uptime}"
}
prefix_command disable {
  description "無効化"
  guild_only
  aliases reset
  option speaker: integer {
    description "話者"
    required
  }
  option destination: text_channel {
    description "投稿先"
  }
  reply "prefix {speaker}"
}
"""


def check(source: str) -> None:
    check_program(parse_source(source))


class ReservedNameTest(unittest.TestCase):
    def test_reserved_subcommand_names(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        self.assertEqual(
            fake.run_command("welcome disable").replies, ["disabled"])
        self.assertEqual(
            fake.run_command("welcome reset").replies, ["reset done"])
        result = fake.run_command(
            "transcribe stop",
            {"destination": FakeChannel(name="log"), "speaker": 3})
        self.assertEqual(result.replies, ["stop 3 log"])

    def test_reserved_group_and_top_level_names(self) -> None:
        fake = FakeDiscord.from_source("""
bot "b" { intents guilds }
command_group reset {
  description "初期化"
  command clear {
    description "消す"
    reply ephemeral "cleared"
  }
}
command stop {
  description "止める"
  reply ephemeral "stopped"
}
command "disable" {
  description "無効化"
  reply ephemeral "disabled"
}
""")
        self.assertEqual(
            fake.run_command("reset clear").replies, ["cleared"])
        self.assertEqual(fake.run_command("stop").replies, ["stopped"])
        self.assertEqual(
            fake.run_command("disable").replies, ["disabled"])

    def test_reserved_prefix_command_and_alias(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        guild = FakeGuild(channels=[
            FakeChannel(id="200000000000000001", name="general")])
        result = fake.dispatch_message(
            "!disable 3", author=FakeMember(), guild=guild)
        self.assertEqual(result.replies, ["prefix 3"])
        result = fake.dispatch_message(
            "!reset 4 <#200000000000000001>",
            author=FakeMember(), guild=guild)
        self.assertEqual(result.replies, ["prefix 4"])

    def test_existing_statements_still_work(self) -> None:
        # 💡 文の先頭では従来どおり文として読む
        fake = FakeDiscord.from_source("""
bot "b" { intents guilds }
store member {
  points: number default 0
}
command demo {
  description "確認"
  member_store.points = 5
  reset member_store.points
  reply ephemeral "points {member_store.points}"
  stop
  reply ephemeral "ここには来ません"
}
on button yes {
  disable buttons
  update "押しました"
}
""")
        result = fake.run_command("demo")
        self.assertEqual(result.replies, ["points 0"])
        self.assertTrue(result.stopped)

    def test_reserved_option_name_reference(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        self.assertEqual(
            fake.run_command("role-panel", {"title": "役職"}).replies,
            ["panel 役職!"])

    def test_quoted_option_name_and_embed_value(self) -> None:
        fake = FakeDiscord.from_source("""
bot "b" { intents guilds }
command panel {
  description "パネル"
  option "title": string {
    description "題名"
    required
  }
  option description: string {
    description "説明"
    default "なし"
  }
  reply {
    embed {
      title title
      description description
    }
  }
}
""")
        result = fake.run_command("panel", {"title": "題名です"})
        self.assertEqual(result.embeds[0]["title"], "題名です")
        self.assertEqual(result.embeds[0]["description"], "なし")

    def test_operator_words_rejected_as_option_name(self) -> None:
        for name in ("and", "true", "none", "else"):
            with self.assertRaises(SabaError) as ctx:
                check(
                    'bot "b" { intents guilds }\n'
                    'command c { description "d"\n'
                    f'  option {name}: string '
                    '{ description "x" }\n'
                    '  reply "x" }')
            self.assertIn("演算子・固定値", str(ctx.exception))

    def test_quoted_option_name_must_be_identifier(self) -> None:
        with self.assertRaises(SabaError) as ctx:
            check(
                'bot "b" { intents guilds }\n'
                'command c { description "d"\n'
                '  option "my-title": string { description "x" }\n'
                '  reply "x" }')
        self.assertIn("引用符で書くオプション名", str(ctx.exception))

    def test_unknown_reserved_variable_is_checker_error(self) -> None:
        with self.assertRaises(SabaError):
            check(
                'bot "b" { intents guilds }\n'
                'command c { description "d" reply title }')


class OptionOrderTest(unittest.TestCase):
    def test_declaration_order_is_free(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        result = fake.run_command(
            "dictionary", {"word": "ねこ", "count": 2})
        self.assertEqual(result.replies, ["dict ねこ 2"])

    def test_registration_order_required_first(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        # 💡 宣言順 target, word, note, count のうち
        # 💡 required（word, count）が宣言順のまま先に並ぶ
        self.assertEqual(
            fake.registered_option_names("dictionary"),
            ["word", "count", "target", "note"])
        command = fake.find_command("dictionary")
        assert command is not None
        self.assertEqual(
            [o.name for o in registration_options(command)],
            ["word", "count", "target", "note"])
        # 💡 宣言順そのものは変わらない
        self.assertEqual(
            [o.name for o in command.options],
            ["target", "word", "note", "count"])

    def test_prefix_order_still_constrained(self) -> None:
        with self.assertRaises(SabaError) as ctx:
            check("""
bot "b" {
  intents guilds, guild_messages, message_content
  prefix "!"
}
prefix_command c {
  description "d"
  option a: string { description "a" }
  option b: string { description "b" required }
  reply b
}
""")
        self.assertIn("prefix_command", str(ctx.exception))


class IntegerTypeTest(unittest.TestCase):
    def test_integer_value_and_default(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        result = fake.run_command("transcribe stop")
        self.assertEqual(result.replies, ["stop 1"])

    def test_integer_rejects_float_and_bool(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        for value in (1.5, True, "3"):
            with self.assertRaises(SabaError):
                fake.run_command(
                    "transcribe stop", {"speaker": value})

    def test_integer_range(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        with self.assertRaises(SabaError):
            fake.run_command("transcribe stop", {"speaker": 101})

    def test_integer_choices_and_autocomplete(self) -> None:
        fake = FakeDiscord.from_source("""
bot "b" { intents guilds }
fn speakers(current: string) {
  return [1, 2, 3]
}
command pick {
  description "選ぶ"
  option speaker: integer {
    description "話者"
    required
    autocomplete speakers
  }
  option level: integer {
    description "段階"
    default 1
    choices {
      choice "弱" 1
      choice "強" 2
    }
  }
  reply ephemeral "{speaker} {level}"
}
""")
        choices = fake.autocomplete("pick", "speaker", "")
        self.assertEqual(
            [c["value"] for c in choices], [1, 2, 3])
        self.assertEqual(
            fake.run_command("pick", {"speaker": 2}).replies, ["2 1"])

    def test_integer_declaration_checks(self) -> None:
        for body in (
                'option a: integer { description "a" min 1.5 }',
                'option a: integer { description "a" default 1.5 }',
                'option a: integer { description "a" '
                'choices { choice "x" 1.5 } }'):
            with self.assertRaises(SabaError):
                check(
                    'bot "b" { intents guilds }\n'
                    'command c { description "d"\n'
                    f'  {body}\n  reply "x" }}')

    def test_integer_prefix_value(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        guild = FakeGuild()
        result = fake.dispatch_message(
            "!disable 1.5", author=FakeMember(), guild=guild)
        self.assertIn("正しくありません", result.replies[0])


class TextChannelTypeTest(unittest.TestCase):
    def test_text_and_news_accepted(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        for channel_type in ("text", "news"):
            result = fake.run_command(
                "transcribe stop",
                {"destination": FakeChannel(
                    name="log", type=channel_type)})
            self.assertEqual(result.replies, ["stop 1 log"])

    def test_voice_and_forum_rejected(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        for channel_type in ("voice", "forum", "category"):
            with self.assertRaises(SabaError):
                fake.run_command(
                    "transcribe stop",
                    {"destination": FakeChannel(
                        name="x", type=channel_type)})

    def test_text_channel_prefix_value(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        guild = FakeGuild(channels=[
            FakeChannel(id="200000000000000009", name="vc",
                        type="voice")])
        result = fake.dispatch_message(
            "!disable 3 <#200000000000000009>",
            author=FakeMember(), guild=guild)
        self.assertIn("正しくありません", result.replies[0])

    def test_text_channel_default_rejected(self) -> None:
        with self.assertRaises(SabaError):
            check(
                'bot "b" { intents guilds }\n'
                'command c { description "d"\n'
                '  option a: text_channel '
                '{ description "a" default "x" }\n'
                '  reply "x" }')


class PingUptimeTest(unittest.TestCase):
    def test_fake_ping_and_uptime(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        self.assertEqual(fake.run_command("ping").replies,
                         ["pong 42 0"])
        fake.bot_info.ping = 12.5
        fake.advance_time(90)
        self.assertEqual(fake.run_command("ping").replies,
                         ["pong 12.5 90"])

    def test_fake_uptime_setter(self) -> None:
        fake = FakeDiscord.from_source(BASE)
        fake.bot_info.uptime = 3600
        fake.advance_time(60)
        self.assertEqual(fake.bot_info.uptime, 3660)

    def test_unknown_bot_property_still_rejected(self) -> None:
        with self.assertRaises(SabaError):
            check(
                'bot "b" { intents guilds }\n'
                'command c { description "d" reply "{bot.nope}" }')

    def test_real_bot_info_ping_and_uptime(self) -> None:
        info = _BotInfo("b")
        # 💡 未接続時は -1
        self.assertEqual(info.ping, -1.0)
        info.client = SimpleNamespace(latency=float("inf"))
        self.assertEqual(info.ping, -1.0)
        info.client = SimpleNamespace(latency=0.042)
        self.assertAlmostEqual(info.ping, 42.0)
        self.assertGreaterEqual(info.uptime, 0.0)


class ExampleTest(unittest.TestCase):
    def test_command_options_example(self) -> None:
        report = run_tests(str(ROOT / "examples" / "command-options.saba"))
        self.assertEqual(report.failed, 0, report.cases)

    def test_ping_example_shows_ping(self) -> None:
        fake = FakeDiscord.from_file(ROOT / "examples" / "ping.saba")
        self.assertIn("pong（42ms", fake.run_command("ping").replies[0])


if __name__ == "__main__":
    unittest.main()
