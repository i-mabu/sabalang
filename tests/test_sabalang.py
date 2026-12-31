# 🧪 SabaLang テスト
"""lexer / parser / checker / runtime / fake / cli のテスト。"""

import io
import os
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest import mock

from sabalang import FakeDiscord, SabaError, __version__, parse_source
from sabalang.checker import check_program
from sabalang.cli import main
from sabalang.fake import FakeChannel, FakeMember
from sabalang.lexer import tokenize
from sabalang.runtime import sanitize_mentions

ROOT = Path(__file__).resolve().parents[1]

BASE = """
bot "testbot" {
  intents guilds, guild_messages, message_content
}

on ready {
  log "ready"
}

on message {
  if message.author.bot {
    stop
  }
  if message.content contains "おはよう" {
    reply "おはようございます、{member.mention} さん"
  }
}

command ping {
  description "応答速度を確認します"
  reply "pong"
}
"""


def load(source=BASE):
    return FakeDiscord.from_source(source, "test.saba")


class LexerTest(unittest.TestCase):
    def test_tokens(self):
        tokens = tokenize('let x = 1 + 2.5 # comment\nlog "hi"')
        kinds = [t.kind for t in tokens]
        self.assertIn("NUMBER", kinds)
        self.assertIn("STRING", kinds)
        self.assertEqual(tokens[-1].kind, "EOF")

    def test_unclosed_string(self):
        with self.assertRaises(SabaError) as ctx:
            tokenize('log "abc')
        self.assertIn("文字列が閉じていません", str(ctx.exception))

    def test_bad_escape(self):
        with self.assertRaises(SabaError):
            tokenize(r'log "\q"')

    def test_bad_character(self):
        with self.assertRaises(SabaError) as ctx:
            tokenize("let x = @")
        self.assertIn("使えない文字", str(ctx.exception))

    def test_line_numbers(self):
        tokens = tokenize("let x = 1\nlet y = 2")
        idents = [t for t in tokens if t.kind == "IDENT"]
        self.assertEqual(idents[-1].line, 2)


class ParserTest(unittest.TestCase):
    def test_parse_base(self):
        program = parse_source(BASE)
        self.assertEqual(program.bot.name, "testbot")
        self.assertIn("message_content", program.bot.intents)
        self.assertEqual(len(program.handlers), 2)
        self.assertEqual(len(program.commands), 1)

    def test_semicolons_optional_and_allowed(self):
        program = parse_source(
            'bot "b" { intents guilds }\n'
            'command ping { description "d"; reply "pong"; }'
        )
        self.assertEqual(program.commands[0].name, "ping")

    def test_unknown_top_level(self):
        with self.assertRaises(SabaError):
            parse_source('bot "b" { intents guilds }\nfoo { }')

    def test_duplicate_bot(self):
        with self.assertRaises(SabaError) as ctx:
            parse_source(
                'bot "a" { intents guilds }\nbot "b" { intents guilds }'
            )
        self.assertIn("1つだけ", str(ctx.exception))

    def test_reserved_variable_name(self):
        with self.assertRaises(SabaError):
            parse_source(
                'bot "b" { intents guilds }\n'
                'on ready { let reply = 1 }'
            )

    def test_string_interpolation_parse(self):
        fake = load(
            'bot "b" { intents guilds }\n'
            'command hi { description "d"\n'
            '  reply "hi {member.name} {1 + 2}" }'
        )
        result = fake.run_command("hi", member=FakeMember(name="mabu"))
        self.assertEqual(result.replies, ["hi mabu 3"])

    def test_escaped_braces(self):
        fake = load(
            r'bot "b" { intents guilds }' "\n"
            r'command hi { description "d" reply "\{not\}" }'
        )
        self.assertEqual(fake.run_command("hi").replies, ["{not}"])

    def test_unclosed_interpolation(self):
        with self.assertRaises(SabaError):
            parse_source(
                'bot "b" { intents guilds }\n'
                'command hi { description "d" reply "{member" }'
            )


class CheckerTest(unittest.TestCase):
    def check(self, source):
        return check_program(parse_source(source, "test.saba"))

    def test_missing_bot(self):
        with self.assertRaises(SabaError) as ctx:
            self.check('on ready { log "x" }')
        self.assertIn("bot 宣言", str(ctx.exception))

    def test_unknown_intent(self):
        with self.assertRaises(SabaError) as ctx:
            self.check('bot "b" { intents nope }\non ready { log "x" }')
        self.assertIn("知らない intent", str(ctx.exception))

    def test_duplicate_intent(self):
        with self.assertRaises(SabaError):
            self.check(
                'bot "b" { intents guilds, guilds }\non ready { log "x" }'
            )

    def test_message_content_intent_required(self):
        with self.assertRaises(SabaError) as ctx:
            self.check(
                'bot "b" { intents guilds, guild_messages }\n'
                'on message { log message.content }'
            )
        self.assertIn("message_content", str(ctx.exception))

    def test_unknown_event(self):
        with self.assertRaises(SabaError) as ctx:
            self.check('bot "b" { intents guilds }\non nope { log "x" }')
        self.assertIn("on nope は使えません", str(ctx.exception))

    def test_command_name_rules(self):
        with self.assertRaises(SabaError):
            self.check(
                'bot "b" { intents guilds }\n'
                'command Ping { description "d" reply "x" }'
            )

    def test_command_description_required(self):
        with self.assertRaises(SabaError):
            self.check(
                'bot "b" { intents guilds }\ncommand ping { reply "x" }'
            )

    def test_duplicate_command(self):
        with self.assertRaises(SabaError):
            self.check(
                'bot "b" { intents guilds }\n'
                'command ping { description "d" reply "x" }\n'
                'command ping { description "d" reply "y" }'
            )

    def test_option_type_and_order(self):
        # 💡 第19段階: スラッシュコマンドは宣言順自由
        # 💡 （登録時に required 優先で並べ替える）
        self.check(
            'bot "b" { intents guilds }\n'
            'command c { description "d"\n'
            '  option a: string { description "a" }\n'
            '  option b: string { description "b" required }\n'
            '  reply b }'
        )
        # 💡 プレフィックスコマンドは位置で受け取るため従来どおり
        with self.assertRaises(SabaError):
            self.check(
                'bot "b" { intents guilds, guild_messages, '
                'message_content prefix "!" }\n'
                'prefix_command c { description "d"\n'
                '  option a: string { description "a" }\n'
                '  option b: string { description "b" required }\n'
                '  reply b }'
            )

    def test_option_min_max_only_number(self):
        with self.assertRaises(SabaError):
            self.check(
                'bot "b" { intents guilds }\n'
                'command c { description "d"\n'
                '  option a: string { description "a" min 1 }\n'
                '  reply a }'
            )

    def test_option_default_type(self):
        with self.assertRaises(SabaError):
            self.check(
                'bot "b" { intents guilds }\n'
                'command c { description "d"\n'
                '  option a: number { description "a" default "x" }\n'
                '  reply "x" }'
            )

    def test_unknown_variable(self):
        with self.assertRaises(SabaError) as ctx:
            self.check('bot "b" { intents guilds }\non ready { log nope }')
        self.assertIn("変数 nope", str(ctx.exception))

    def test_unknown_property(self):
        with self.assertRaises(SabaError) as ctx:
            self.check(
                'bot "b" { intents guilds }\n'
                'command c { description "d" reply member.nope }'
            )
        self.assertIn("プロパティ nope", str(ctx.exception))

    def test_reply_in_ready_rejected(self):
        with self.assertRaises(SabaError):
            self.check('bot "b" { intents guilds }\non ready { reply "x" }')

    def test_ephemeral_only_command(self):
        with self.assertRaises(SabaError):
            self.check(
                'bot "b" { intents guilds, guild_messages }\n'
                'on message { reply ephemeral "x" }'
            )

    def test_if_condition_must_be_boolean(self):
        with self.assertRaises(SabaError):
            self.check(
                'bot "b" { intents guilds }\n'
                'on ready { if 1 { log "x" } }'
            )

    def test_token_like_warning(self):
        token_like = "A" * 24 + "." + "B" * 6 + "." + "C" * 27
        result = self.check(
            'bot "b" { intents guilds }\n'
            f'on ready {{ log "{token_like}" }}'
        )
        self.assertTrue(any("トークンらしき" in w for w in result.warnings))


class RuntimeTest(unittest.TestCase):
    def test_ready_log(self):
        self.assertEqual(load().dispatch_ready().logs, ["ready"])

    def test_message_reply(self):
        result = load().dispatch_message(
            "おはよう！", author=FakeMember(id="42", name="mabu")
        )
        self.assertEqual(result.replies, ["おはようございます、<@42> さん"])

    def test_message_no_match(self):
        self.assertEqual(load().dispatch_message("こんにちは").replies, [])

    def test_bot_author_stopped_by_program(self):
        result = load().dispatch_message(
            "おはよう", author=FakeMember(bot=True)
        )
        self.assertEqual(result.replies, [])
        self.assertTrue(result.stopped)

    def test_self_message_skipped(self):
        result = load().dispatch_message("おはよう", is_self=True)
        self.assertEqual(result.actions, [])
        self.assertTrue(result.stopped)

    def test_command_ping(self):
        self.assertEqual(load().run_command("ping").replies, ["pong"])

    def test_unknown_command(self):
        with self.assertRaises(SabaError):
            load().run_command("nope")

    def test_arithmetic_and_let(self):
        fake = load(
            'bot "b" { intents guilds }\n'
            'command calc { description "d"\n'
            "  let x = 1 + 2 * 3\n"
            "  x = x % 4\n"
            '  reply "{x}" }'
        )
        self.assertEqual(fake.run_command("calc").replies, ["3"])

    def test_string_concat(self):
        fake = load(
            'bot "b" { intents guilds }\n'
            'command c { description "d" reply "a" + 1 + true }'
        )
        self.assertEqual(fake.run_command("c").replies, ["a1true"])

    def test_logic_short_circuit(self):
        fake = load(
            'bot "b" { intents guilds }\n'
            'command c { description "d"\n'
            "  if false and 1 / 0 == 0 { reply \"bad\" } else { reply \"ok\" } }"
        )
        self.assertEqual(fake.run_command("c").replies, ["ok"])

    def test_division_by_zero(self):
        fake = load(
            'bot "b" { intents guilds }\n'
            'command c { description "d" reply 1 / 0 }'
        )
        with self.assertRaises(SabaError) as ctx:
            fake.run_command("c")
        self.assertIn("0 では割れません", str(ctx.exception))

    def test_comparison_and_contains(self):
        fake = load(
            'bot "b" { intents guilds }\n'
            'command c { description "d"\n'
            '  if "abc" contains "b" and 2 >= 2 and not false '
            '{ reply "yes" } else { reply "no" } }'
        )
        self.assertEqual(fake.run_command("c").replies, ["yes"])

    def test_send_to_channel_option(self):
        fake = load(
            'bot "b" { intents guilds }\n'
            'command shout { description "d"\n'
            "  option target: channel { description \"t\" required }\n"
            '  send target "hello {target.name}"\n'
            '  reply "sent" }'
        )
        channel = FakeChannel(name="general")
        result = fake.run_command("shout", {"target": channel})
        self.assertEqual(result.sends, ["hello general"])
        self.assertEqual(result.replies, ["sent"])
        self.assertIs(result.actions[0].channel, channel)

    def test_member_option_and_ephemeral(self):
        fake = load(
            'bot "b" { intents guilds }\n'
            'command greet { description "d"\n'
            "  option who: member { description \"w\" required }\n"
            '  reply ephemeral "hi {who.mention}" }'
        )
        result = fake.run_command(
            "greet", {"who": FakeMember(id="7", name="mabu")}
        )
        self.assertEqual(result.replies, ["hi <@7>"])
        self.assertTrue(result.actions[0].ephemeral)

    def test_number_option_range(self):
        fake = load(
            'bot "b" { intents guilds }\n'
            'command c { description "d"\n'
            "  option n: number { description \"n\" min 1 max 10 required }\n"
            '  reply "{n}" }'
        )
        self.assertEqual(fake.run_command("c", {"n": 3}).replies, ["3"])
        with self.assertRaises(SabaError):
            fake.run_command("c", {"n": 11})
        with self.assertRaises(SabaError):
            fake.run_command("c", {})

    def test_option_default(self):
        fake = load(
            'bot "b" { intents guilds }\n'
            'command c { description "d"\n'
            '  option text: string { description "t" default "hi" }\n'
            "  reply text }"
        )
        self.assertEqual(fake.run_command("c").replies, ["hi"])
        self.assertEqual(
            fake.run_command("c", {"text": "yo"}).replies, ["yo"]
        )

    def test_mention_sanitized(self):
        self.assertEqual(
            sanitize_mentions("@everyone @here <@&123>"),
            "@\u200beveryone @\u200bhere <@\u200b&123>",
        )
        fake = load(
            'bot "b" { intents guilds }\n'
            'command c { description "d" reply "@everyone hi" }'
        )
        self.assertEqual(
            fake.run_command("c").replies, ["@\u200beveryone hi"]
        )


class CliTest(unittest.TestCase):
    def run_cli(self, argv, env=None):
        out = io.StringIO()
        err = io.StringIO()
        with mock.patch.dict(os.environ, env or {}, clear=False):
            with redirect_stdout(out), redirect_stderr(err):
                code = main(argv)
        return code, out.getvalue(), err.getvalue()

    def test_version(self):
        out = io.StringIO()
        with redirect_stdout(out):
            with self.assertRaises(SystemExit) as ctx:
                main(["--version"])
        self.assertEqual(ctx.exception.code, 0)
        self.assertIn(__version__, out.getvalue())

    def test_help(self):
        out = io.StringIO()
        with redirect_stdout(out):
            with self.assertRaises(SystemExit) as ctx:
                main(["--help"])
        self.assertEqual(ctx.exception.code, 0)
        self.assertIn("SabaLang", out.getvalue())

    def test_check_examples(self):
        for name in ("ping.saba", "greeting.saba"):
            code, out, _ = self.run_cli(
                ["check", str(ROOT / "examples" / name)])
            self.assertEqual(code, 0)
            self.assertIn("OK:", out)

    def test_dry_run_command(self):
        code, out, _ = self.run_cli(
            [
                "run",
                "--dry-run",
                str(ROOT / "examples" / "ping.saba"),
                "--command",
                "ping",
            ]
        )
        self.assertEqual(code, 0)
        self.assertIn("dry-run", out)
        self.assertIn("pong", out)

    def test_dry_run_message(self):
        code, out, _ = self.run_cli(
            [
                "run",
                "--dry-run",
                str(ROOT / "examples" / "greeting.saba"),
                "--message",
                "おはよう",
            ]
        )
        self.assertEqual(code, 0)
        self.assertIn("おはようございます", out)

    def test_dry_run_option(self):
        code, out, _ = self.run_cli(
            [
                "run",
                "--dry-run",
                str(ROOT / "examples" / "ping.saba"),
                "--command",
                "echo",
                "--option",
                "text=hello",
            ]
        )
        self.assertEqual(code, 0)
        self.assertIn("hello", out)

    def test_missing_file(self):
        code, _, err = self.run_cli(["check", "no-such-file.saba"])
        self.assertEqual(code, 1)
        self.assertIn("見つかりません", err)

    def test_run_without_token(self):
        with mock.patch.dict(os.environ, {}, clear=True):
            out = io.StringIO()
            err = io.StringIO()
            with redirect_stdout(out), redirect_stderr(err):
                code = main(["run", str(ROOT / "examples" / "ping.saba")])
        self.assertEqual(code, 1)
        self.assertIn("DISCORD_TOKEN", err.getvalue())


if __name__ == "__main__":
    unittest.main()
