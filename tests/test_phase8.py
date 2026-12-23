# 📌 第8段階（コマンド拡張）のテスト
"""サブコマンド、コンテキストメニュー、プレフィックスなどの検証。"""

import unittest

from sabalang import (
    FakeAttachment,
    FakeDiscord,
    FakeGuild,
    FakeMember,
    FakeMentionable,
    FakeRole,
    SabaError,
    parse_source,
)
from sabalang.checker import check_program
from sabalang.ops import run_tests

BASE = '''
bot "testbot" {
  intents guilds, guild_messages, direct_messages, message_content
  prefix "!"
}
'''


def make(source: str) -> FakeDiscord:
    return FakeDiscord.from_source(BASE + source)


def check_error(source: str) -> str:
    try:
        check_program(parse_source(BASE + source))
    except SabaError as exc:
        return exc.format()
    raise AssertionError("検査エラーになりませんでした")


class SubcommandTest(unittest.TestCase):
    def test_group_and_subgroup(self) -> None:
        fake = make('''
command_group config {
  description "設定"
  contexts guild
  command set {
    description "設定する"
    reply "set"
  }
  command_group admin {
    description "管理"
    command clear {
      description "消す"
      reply "clear"
    }
  }
}
''')
        self.assertEqual(
            fake.run_command("config set").replies, ["set"])
        self.assertEqual(
            fake.run_command("config admin clear").replies, ["clear"])
        self.assertEqual(
            fake.run_command("config/clear".replace(
                "clear", "admin clear")).replies, ["clear"])
        # 💡 グループの contexts は配下へ伝わる
        result = fake.run_command("config set", dm=True)
        self.assertTrue(result.notices)

    def test_group_inherits_permission_and_cooldown(self) -> None:
        fake = make('''
command_group admin {
  description "管理"
  permission manage_guild
  cooldown 30 seconds per user
  command clear {
    description "消す"
    reply "clear"
  }
}
''')
        denied = fake.run_command("admin clear")
        self.assertTrue(denied.notices)
        member = FakeMember(permissions={"manage_guild"})
        self.assertEqual(
            fake.run_command("admin clear", member=member).replies,
            ["clear"])
        again = fake.run_command("admin clear", member=member)
        self.assertIn("クールダウン", again.notices[0])

    def test_group_errors(self) -> None:
        self.assertIn("description", check_error('''
command_group config {
  command set { description "x" reply "y" }
}
'''))
        self.assertIn("重なっています", check_error('''
command config { description "x" reply "y" }
command_group config {
  description "設定"
  command set { description "x" reply "y" }
}
'''))
        self.assertIn("command_group", check_error('''
command_group a {
  description "a"
  command_group b {
    description "b"
    command_group c {
      description "c"
      command x { description "x" reply "y" }
    }
  }
}
'''))


class ContextMenuTest(unittest.TestCase):
    def test_user_and_message(self) -> None:
        fake = make('''
context_menu user "プロフィール" {
  reply ephemeral "{target.name}"
}
context_menu message "引用する" {
  reply ephemeral "{target.content}"
}
''')
        self.assertEqual(
            fake.run_context_menu("user", "プロフィール").replies,
            ["target"])
        self.assertEqual(
            fake.run_context_menu("message", "引用する").replies,
            ["対象メッセージ"])

    def test_context_menu_errors(self) -> None:
        with self.assertRaises(SabaError):
            parse_source(BASE + '''
context_menu user "x" {
  description "説明"
  reply "y"
}
''')
        self.assertIn("重なっています", check_error('''
context_menu user "同じ" { reply "a" }
context_menu user "同じ" { reply "b" }
'''))
        # 💡 種類が違えば同じ名前でもよい
        make('''
context_menu user "同じ" { reply "a" }
context_menu message "同じ" { reply "b" }
''')


class OptionExtensionTest(unittest.TestCase):
    def test_choices_and_length(self) -> None:
        fake = make('''
command pick {
  description "選ぶ"
  option fruit: string {
    description "果物"
    required
    min_length 2
    max_length 10
    choices {
      choice "りんご" "apple"
      choice "バナナ" "banana"
    }
  }
  reply fruit
}
command memo {
  description "メモ"
  option text: string {
    description "本文"
    required
    min_length 2
    max_length 4
  }
  reply text
}
''')
        self.assertEqual(
            fake.run_command("pick", {"fruit": "apple"}).replies,
            ["apple"])
        with self.assertRaises(SabaError):
            fake.run_command("pick", {"fruit": "orange"})
        with self.assertRaises(SabaError):
            fake.run_command("memo", {"text": "あ"})
        with self.assertRaises(SabaError):
            fake.run_command("memo", {"text": "あいうえお"})

    def test_number_choices(self) -> None:
        fake = make('''
command level {
  description "段階"
  option value: number {
    description "値"
    required
    choices {
      choice "小" 1
      choice "大" 10
    }
  }
  reply "{value}"
}
''')
        self.assertEqual(
            fake.run_command("level", {"value": 10}).replies, ["10"])

    def test_choice_errors(self) -> None:
        self.assertIn("choices", check_error('''
command pick {
  description "選ぶ"
  option target: member {
    description "対象"
    choices { choice "x" "y" }
  }
  reply "ok"
}
'''))
        self.assertIn("重なっています", check_error('''
command pick {
  description "選ぶ"
  option fruit: string {
    description "果物"
    choices {
      choice "りんご" "apple"
      choice "林檎" "apple"
    }
  }
  reply "ok"
}
'''))
        self.assertIn("min_length", check_error('''
command pick {
  description "選ぶ"
  option count: number {
    description "数"
    min_length 1
  }
  reply "ok"
}
'''))

    def test_mentionable_and_attachment(self) -> None:
        fake = make('''
command upload {
  description "受け取る"
  option file: attachment {
    description "ファイル"
    required
    max_size 2048
    extensions png, jpg
  }
  option target: mentionable {
    description "対象"
  }
  reply "{file.filename}:{file.size}:{target.kind}:{target.name}"
}
''')
        result = fake.run_command("upload", {
            "file": FakeAttachment(filename="a.png", size=100),
            "target": FakeRole(name="mod"),
        })
        self.assertEqual(result.replies, ["a.png:100:role:mod"])
        result = fake.run_command("upload", {
            "file": FakeAttachment(filename="a.jpg", size=100),
            "target": FakeMentionable.from_member(
                FakeMember(name="alice")),
        })
        self.assertEqual(result.replies, ["a.jpg:100:member:alice"])
        with self.assertRaises(SabaError):
            fake.run_command("upload", {
                "file": FakeAttachment(filename="a.gif", size=100)})
        with self.assertRaises(SabaError):
            fake.run_command("upload", {
                "file": FakeAttachment(filename="a.png", size=9999)})

    def test_autocomplete(self) -> None:
        fake = make('''
fn search_fruit(current: string) {
  let found = []
  for fruit in ["apple", "banana", "orange"] {
    if fruit contains current {
      append(found, {name: fruit, value: fruit})
    }
  }
  return found
}
command find {
  description "探す"
  option query: string {
    description "検索"
    required
    autocomplete search_fruit
  }
  reply query
}
''')
        choices = fake.autocomplete("find", "query", "ap")
        self.assertEqual(choices, [{"name": "apple", "value": "apple"}])
        self.assertEqual(len(fake.autocomplete("find", "query")), 3)

    def test_autocomplete_errors(self) -> None:
        self.assertIn("autocomplete", check_error('''
command find {
  description "探す"
  option query: string {
    description "検索"
    autocomplete missing_fn
  }
  reply "ok"
}
'''))
        self.assertIn("一緒に書けません", check_error('''
fn search(current: string) { return ["a"] }
command find {
  description "探す"
  option query: string {
    description "検索"
    choices { choice "a" "a" }
    autocomplete search
  }
  reply "ok"
}
'''))


class ContextInstallTest(unittest.TestCase):
    def test_contexts_and_installs(self) -> None:
        fake = make('''
command hello {
  description "挨拶"
  contexts guild, private_channel
  installs guild, user
  reply "hello"
}
command guild-cmd {
  description "サーバー用"
  contexts guild
  reply "guild"
}
''')
        self.assertEqual(fake.run_command("hello").replies, ["hello"])
        self.assertEqual(
            fake.run_command(
                "hello", context="private_channel",
                install="user").replies, ["hello"])
        self.assertTrue(fake.run_command("hello", dm=True).notices)
        self.assertTrue(
            fake.run_command("hello", install="user").notices
            or fake.run_command(
                "guild-cmd", install="user").notices)
        self.assertTrue(fake.run_command("guild-cmd", dm=True).notices)

    def test_context_errors(self) -> None:
        self.assertIn("private_channel", check_error('''
command hello {
  description "挨拶"
  contexts private_channel
  reply "hello"
}
'''))
        self.assertIn("guild_only", check_error('''
command hello {
  description "挨拶"
  guild_only
  contexts guild, bot_dm
  reply "hello"
}
'''))
        self.assertIn("実行文脈", check_error('''
command hello {
  description "挨拶"
  contexts everywhere
  reply "hello"
}
'''))

    def test_guild_specific_and_sync_plan(self) -> None:
        fake = make('''
command everywhere {
  description "全体用"
  reply "ok"
}
command only-here {
  description "専用"
  guilds "300000000000000001"
  reply "here"
}
''')
        self.assertEqual(fake.run_command("only-here").replies, ["here"])
        other = FakeGuild(id="300000000000000002")
        self.assertTrue(
            fake.run_command("only-here", guild=other).notices)
        plan = fake.command_sync_plan()
        self.assertEqual(plan["mode"], "global")
        self.assertIn("/everywhere", plan["global"])
        self.assertEqual(
            fake.registered_commands("300000000000000001"),
            ["/only-here"])

    def test_sync_modes(self) -> None:
        source = '''
bot "testbot" {
  intents guilds
  command_sync guilds "300000000000000001"
}
command ping { description "確認" reply "pong" }
'''
        fake = FakeDiscord.from_source(source)
        plan = fake.command_sync_plan()
        self.assertEqual(plan["mode"], "guilds")
        self.assertEqual(plan["global"], [])
        self.assertEqual(
            plan["guilds"]["300000000000000001"], ["/ping"])

        manual = FakeDiscord.from_source(source.replace(
            'command_sync guilds "300000000000000001"',
            "command_sync manual"))
        self.assertEqual(manual.command_sync_plan()["mode"], "manual")


class LocalizationTest(unittest.TestCase):
    def test_localizations_parsed(self) -> None:
        program = parse_source(BASE + '''
command hello {
  description "Say hello"
  name_localization ja "こんにちは"
  description_localization ja "挨拶します"
  description_localization en-US "Say hello"
  option name: string {
    description "Name"
    name_localization ja "なまえ"
  }
  reply "hello"
}
''')
        check_program(program)
        command = program.commands[0]
        self.assertEqual(command.name_localizations["ja"], "こんにちは")
        self.assertEqual(
            command.options[0].name_localizations["ja"], "なまえ")

    def test_localization_errors(self) -> None:
        self.assertIn("ロケール", check_error('''
command hello {
  description "Say hello"
  name_localization xx "hello"
  reply "hello"
}
'''))
        self.assertIn("空白", check_error('''
command hello {
  description "Say hello"
  name_localization ja "こんにちは 世界"
  reply "hello"
}
'''))


class CooldownTest(unittest.TestCase):
    def test_scopes_and_rate(self) -> None:
        fake = make('''
command daily {
  description "毎日"
  cooldown 60 seconds per user rate 2
  reply "ok"
}
command shared {
  description "共有"
  cooldown 60 seconds per guild
  reply "shared"
}
''')
        member = FakeMember()
        self.assertEqual(
            fake.run_command("daily", member=member).replies, ["ok"])
        self.assertEqual(
            fake.run_command("daily", member=member).replies, ["ok"])
        blocked = fake.run_command("daily", member=member)
        self.assertIn("クールダウン", blocked.notices[0])
        # 💡 別の人は使える
        other = FakeMember(id="100000000000000002")
        self.assertEqual(
            fake.run_command("daily", member=other).replies, ["ok"])
        fake.advance_time(61)
        self.assertEqual(
            fake.run_command("daily", member=member).replies, ["ok"])
        # 💡 guild 範囲は全員で共有する
        self.assertEqual(
            fake.run_command("shared", member=member).replies,
            ["shared"])
        self.assertTrue(
            fake.run_command("shared", member=other).notices)

    def test_cooldown_errors(self) -> None:
        self.assertIn("cooldown", check_error('''
command daily {
  description "毎日"
  cooldown 0 seconds
  reply "ok"
}
'''))
        self.assertIn("per", check_error('''
command daily {
  description "毎日"
  cooldown 10 seconds per planet
  reply "ok"
}
'''))


class PrefixCommandTest(unittest.TestCase):
    def test_basic_and_alias(self) -> None:
        fake = make('''
prefix_command echo {
  description "返す"
  aliases e
  option text: string {
    description "文章"
    required
  }
  reply "echo:{text}"
}
on message {
  reply "handler"
}
''')
        self.assertEqual(
            fake.dispatch_message("!echo こんにちは 世界").replies,
            ["echo:こんにちは 世界"])
        self.assertEqual(
            fake.dispatch_message("!e hi").replies, ["echo:hi"])
        self.assertEqual(
            fake.dispatch_message("hello").replies, ["handler"])
        usage = fake.dispatch_message("!echo")
        self.assertIn("使い方: !echo", usage.replies[0])

    def test_typed_options(self) -> None:
        fake = make('''
prefix_command give {
  description "渡す"
  guild_only
  option target: member {
    description "対象"
    required
  }
  option count: number {
    description "個数"
    required
    min 1
    max 10
  }
  option loud: boolean {
    description "大声"
  }
  reply "{target.name}:{count}:{loud}"
}
''')
        guild = FakeGuild(members=[FakeMember(name="alice")])
        result = fake.dispatch_message(
            "!give alice 3 true", guild=guild)
        self.assertEqual(result.replies, ["alice:3:true"])
        result = fake.dispatch_message(
            "!give <@100000000000000001> 2", guild=guild)
        self.assertEqual(result.replies, ["alice:2:"])
        bad = fake.dispatch_message("!give alice 99", guild=guild)
        self.assertIn("使い方:", bad.replies[0])

    def test_attachment_and_mentionable(self) -> None:
        fake = make('''
prefix_command frame {
  description "額縁"
  option file: attachment {
    description "画像"
    required
    extensions png
  }
  option target: mentionable {
    description "対象"
  }
  reply "{file.filename}:{target.kind}"
}
''')
        guild = FakeGuild(roles=[FakeRole(name="mod")])
        result = fake.dispatch_message(
            "!frame mod", guild=guild,
            attachments=[FakeAttachment(filename="a.png")])
        self.assertEqual(result.replies, ["a.png:role"])

    def test_prefix_errors(self) -> None:
        self.assertIn("message_content", self._prefix_intent_error())
        self.assertIn("重なっています", check_error('''
prefix_command ping { aliases p reply "pong" }
prefix_command pong { aliases p reply "pong" }
'''))

    def _prefix_intent_error(self) -> str:
        source = '''
bot "testbot" {
  intents guilds, guild_messages
  prefix "!"
}
prefix_command ping { reply "pong" }
'''
        try:
            check_program(parse_source(source))
        except SabaError as exc:
            return exc.format()
        raise AssertionError("検査エラーになりませんでした")

    def test_prefix_cooldown_and_dm(self) -> None:
        fake = make('''
prefix_command ping {
  description "確認"
  cooldown 10 seconds per user
  reply "pong"
}
''')
        self.assertEqual(fake.dispatch_message("!ping").replies, ["pong"])
        blocked = fake.dispatch_message("!ping")
        self.assertIn("クールダウン", blocked.replies[0])
        fake.advance_time(11)
        self.assertEqual(
            fake.dispatch_message("!ping", dm=True).replies, ["pong"])


class ExampleTest(unittest.TestCase):
    def test_commands_example(self) -> None:
        report = run_tests("examples/commands.saba")
        failures = [c for c in report.cases if not c.ok]
        self.assertEqual(failures, [])


if __name__ == "__main__":
    unittest.main()
