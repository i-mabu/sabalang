# 📌 「もしかして」候補のテスト
"""知らない名前のエラーへ近い候補が付くことを検証する。"""

import unittest
from pathlib import Path

from sabalang import SabaError, parse_source
from sabalang.checker import check_program
from sabalang.errors import suggestion_suffix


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
