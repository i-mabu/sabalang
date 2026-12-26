# 📌 「もしかして」候補のテスト
"""知らない名前のエラーへ近い候補が付くことを検証する。"""

import contextlib
import io
import unittest
from pathlib import Path

from sabalang import SabaError, parse_source
from sabalang.checker import check_program
from sabalang.cli import main as cli_main
from sabalang.errors import suggestion_suffix
from sabalang.recompile import normalize_target


def check_error(source: str) -> str:
    # 💡 検査エラーの文面だけを取り出す
    try:
        check_program(parse_source(source, "test.saba"))
    except SabaError as exc:
        return str(exc)
    raise AssertionError("検査エラーになりませんでした")


class SuggestionSuffixTest(unittest.TestCase):
    # 💡 近い名前だけを候補にし、遠い名前では何も出さないこと
    def test_close_name_is_suggested(self) -> None:
        self.assertEqual(
            suggestion_suffix("guild_mesages", ["guilds", "guild_messages"]),
            "もしかして guild_messages ですか。")

    def test_far_name_is_not_suggested(self) -> None:
        self.assertEqual(
            suggestion_suffix("zzzzzz", ["guilds", "guild_messages"]), "")

    def test_short_name_needs_closer_match(self) -> None:
        self.assertEqual(suggestion_suffix("usr", ["user", "role"]),
                         "もしかして user ですか。")
        self.assertEqual(suggestion_suffix("abc", ["user", "role"]), "")


class CheckerSuggestionTest(unittest.TestCase):
    # 💡 intent・権限・オプション型の打ち間違いで候補が出ること
    def test_intent_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guild_mesages }\n'
            'command ping { description "x" reply "pong" }\n')
        self.assertIn("もしかして guild_messages ですか", message)

    def test_permission_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'command clean { description "x" '
            'permission manage_mesages reply "ok" }\n')
        self.assertIn("もしかして manage_messages ですか", message)

    def test_option_type_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'command echo { description "x" '
            'option text: strin { description "y" } reply text }\n')
        self.assertIn("もしかして string ですか", message)

    def test_unknown_name_without_candidate(self) -> None:
        message = check_error(
            'bot "b" { intents zzzzzz }\n'
            'command ping { description "x" reply "pong" }\n')
        self.assertIn("知らない intent zzzzzz です", message)
        self.assertNotIn("もしかして", message)


class CheckerNameSuggestionTest(unittest.TestCase):
    # 💡 変数・関数・store項目の打ち間違いで候補が出ること
    def test_variable_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'command ping { description "x" '
            'reply "{memberr.mention}" }\n')
        self.assertIn("もしかして member ですか", message)

    def test_function_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'command ping { description "x" '
            'let x = coun([1]) reply "ok" }\n')
        self.assertIn("もしかして count ですか", message)

    def test_store_field_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'store member { points: number default 0 }\n'
            'command ping { description "x" '
            'reply "{member_store.point}" }\n')
        self.assertIn("もしかして points ですか", message)


class ExamplesIndexTest(unittest.TestCase):
    # 💡 索引に全サンプルが載り、載っているファイルが実在すること
    def test_index_covers_all_examples(self) -> None:
        examples = Path(__file__).resolve().parent.parent / "examples"
        index = (examples / "README.md").read_text(encoding="utf-8")
        for sample in sorted(examples.glob("*.saba")):
            self.assertIn(sample.name, index)


class SuggestionKindsTest(unittest.TestCase):
    # 💡 大文字小文字・ハイフン・単複・接頭辞・編集距離の候補
    def test_case_difference(self) -> None:
        self.assertEqual(
            suggestion_suffix("Guilds", ["guilds", "guild_messages"]),
            "もしかして guilds ですか。")

    def test_hyphen_difference(self) -> None:
        self.assertEqual(
            suggestion_suffix(
                "guild-messages", ["guilds", "guild_messages"]),
            "もしかして guild_messages ですか。")
        self.assertEqual(
            suggestion_suffix("en_US", ["en-US", "en-GB"]),
            "もしかして en-US ですか。")

    def test_singular_and_plural(self) -> None:
        self.assertEqual(
            suggestion_suffix(
                "guild", ["guilds", "guild_messages", "guild_members"]),
            "もしかして guilds ですか。")
        self.assertEqual(
            suggestion_suffix("guild_message", ["guild_messages"]),
            "もしかして guild_messages ですか。")
        self.assertEqual(
            suggestion_suffix("category", ["categories", "channel"]),
            "もしかして categories ですか。")

    def test_prefix_match(self) -> None:
        self.assertEqual(
            suggestion_suffix("manage_mes", ["manage_messages"]),
            "もしかして manage_messages ですか。")

    def test_small_edit_distance(self) -> None:
        # 💡 入れ替え（chek）と1文字違い
        self.assertEqual(
            suggestion_suffix("chek", ["check", "compile", "new"]),
            "もしかして check ですか。")
        self.assertEqual(
            suggestion_suffix("comannd", ["command", "command_group"]),
            "もしかして command ですか。")

    def test_multiple_close_candidates(self) -> None:
        self.assertEqual(
            suggestion_suffix(
                "guild_mes",
                ["guild_messages", "guild_members",
                 "guild_moderation"]),
            "もしかして guild_messages / guild_members ですか。")
        self.assertEqual(
            suggestion_suffix("mesage", ["message", "messages"]),
            "もしかして message / messages ですか。")

    def test_ambiguous_prefix_without_close_candidate(self) -> None:
        # 💡 guild_m のように候補を絞れない形では誤候補を出さない
        self.assertEqual(
            suggestion_suffix(
                "guild_m",
                ["guilds", "guild_messages", "guild_members"]),
            "")

    def test_exact_name_is_not_suggested(self) -> None:
        self.assertEqual(suggestion_suffix("guilds", ["guilds"]), "")


class ExpandedCheckerSuggestionTest(unittest.TestCase):
    # 💡 候補が出ていなかった検査エラーへ候補が付くこと
    def test_case_and_hyphen_intent(self) -> None:
        for intent in ("Guilds", "guild-messages", "guild"):
            message = check_error(
                f'bot "b" {{ intents {intent} }}\n'
                'command ping { description "x" reply "pong" }\n')
            expected = "guild_messages" if "-" in intent else "guilds"
            self.assertIn(f"もしかして {expected} ですか", message)

    def test_event_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'on mesage { reply "x" }\n')
        self.assertIn("もしかして message ですか", message)

    def test_function_param_type_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'fn f(x: strin) { return x }\n'
            'command ping { description "x" reply "pong" }\n')
        self.assertIn("もしかして string ですか", message)

    def test_store_type_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'store member { points: numbr default 0 }\n'
            'command ping { description "x" reply "pong" }\n')
        self.assertIn("もしかして number ですか", message)

    def test_timezone_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds timezone "Asia/Tokio" }\n'
            'command ping { description "x" reply "pong" }\n')
        self.assertIn("もしかして Asia/Tokyo ですか", message)

    def test_locale_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'command ping { description "x" '
            'name_localization ja-JP "ping" reply "pong" }\n')
        self.assertIn("もしかして ja ですか", message)

    def test_modal_and_reminder_name_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'modal application { title "x" '
            'field name { label "n" } }\n'
            'command ping { description "x" '
            'show_modal applicaton }\n')
        self.assertIn("もしかして application ですか", message)
        message = check_error(
            'bot "b" { intents guilds }\n'
            'reminder greet { log "x" }\n'
            'command ping { description "x" '
            'remind gret in 10 minutes reply "pong" }\n')
        self.assertIn("もしかして greet ですか", message)


class ParserSuggestionTest(unittest.TestCase):
    # 💡 宣言名・bot設定名・文の名前の打ち間違いで候補が出ること
    def test_declaration_typo(self) -> None:
        message = check_error(
            'comannd ping { description "x" reply "pong" }\n')
        self.assertIn("もしかして command ですか", message)

    def test_bot_setting_typo(self) -> None:
        message = check_error(
            'bot "b" { intent guilds }\n'
            'command ping { description "x" reply "pong" }\n')
        self.assertIn("もしかして intents ですか", message)

    def test_statement_typo(self) -> None:
        message = check_error(
            'bot "b" { intents guilds }\n'
            'command ping { description "x" repli "pong" }\n')
        self.assertIn("もしかして reply ですか", message)


class CliSuggestionTest(unittest.TestCase):
    # 💡 CLIサブコマンド・分類・再コンパイル先の打ち間違い
    def test_subcommand_typo(self) -> None:
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            code = cli_main(["chek", "bot.saba"])
        self.assertEqual(code, 2)
        self.assertIn("もしかして check ですか", stderr.getvalue())

    def test_reference_kind_typo(self) -> None:
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            code = cli_main(["reference", "--kind", "組み込"])
        self.assertEqual(code, 1)
        self.assertIn("もしかして 組み込み ですか", stderr.getvalue())

    def test_recompile_target_typo(self) -> None:
        with self.assertRaises(SabaError) as caught:
            normalize_target("pythn")
        self.assertIn("もしかして python ですか", str(caught.exception))
