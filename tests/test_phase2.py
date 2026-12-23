# 🧪 第2段階テスト
"""Embed・ボタン・選択メニュー・モーダル・ページ送り・永続部品のテスト。"""

import io
import unittest
from contextlib import redirect_stdout
from pathlib import Path

from sabalang import FakeDiscord, SabaError, parse_source
from sabalang.checker import check_program
from sabalang.cli import main
from sabalang.fake import FakeMember

ROOT = Path(__file__).resolve().parents[1]

PANEL = """
bot "panelbot" {
  intents guilds
}

modal feedback {
  title "感想"
  field message {
    label "感想"
    style paragraph
    required
    max_length 10
  }
}

command panel {
  description "パネル"
  reply {
    content "選んでください"
    owner_only
    timeout 60
    embed {
      title "操作パネル"
      description "説明"
      color "#5865F2"
      field "状態" "稼働中" inline
      footer "SabaLang"
    }
    buttons {
      button yes "はい" style success
      button docs "資料" style link url "https://example.com"
      button open_feedback "感想" style primary
    }
    select fruit "果物" {
      option "apple" "りんご" "赤い"
      option "banana" "バナナ"
    }
  }
}

command guide {
  description "案内"
  reply {
    owner_only
    pages {
      page { content "1ページ目" }
      page {
        embed {
          title "2ページ目"
        }
      }
    }
  }
}

command persistent_panel {
  description "永続"
  reply {
    content "永続"
    buttons {
      button keep "押す" style success persistent
    }
  }
}

on button yes {
  update "はい"
  disable buttons
}

on button open_feedback {
  show_modal feedback
}

on button keep {
  reply ephemeral "押されました"
}

on select fruit {
  reply ephemeral "選んだ: {selected} ({selected_count})"
}

on modal feedback {
  reply ephemeral "ありがとう: {message}"
}
"""


def load(source=PANEL):
    return FakeDiscord.from_source(source, "panel.saba")


class EmbedButtonTest(unittest.TestCase):
    def test_panel_payload(self):
        result = load().run_command("panel")
        self.assertEqual(result.replies, ["選んでください"])
        self.assertEqual(result.embeds[0]["title"], "操作パネル")
        self.assertEqual(result.embeds[0]["color"], 0x5865F2)
        self.assertEqual(result.embeds[0]["fields"][0]["name"], "状態")
        ids = [c["id"] for c in result.components]
        self.assertEqual(ids, ["yes", "docs", "open_feedback", "fruit"])

    def test_button_update_and_disable(self):
        fake = load()
        fake.run_command("panel")
        result = fake.dispatch_button("yes")
        self.assertEqual(result.updates, ["はい"])
        self.assertIn("disable", [a.kind for a in result.actions])

    def test_owner_only(self):
        fake = load()
        fake.run_command("panel", member=FakeMember(id="1"))
        result = fake.dispatch_button("yes", member=FakeMember(id="2"))
        self.assertEqual(result.updates, [])
        self.assertIn("実行した人だけ", result.notices[0])

    def test_timeout_expiry(self):
        fake = load()
        fake.run_command("panel")
        fake.advance_time(61)
        result = fake.dispatch_button("yes")
        self.assertIn("期限切れ", result.notices[0])

    def test_unknown_button_notice(self):
        result = load().dispatch_button("nope")
        self.assertIn("期限切れ", result.notices[0])

    def test_link_button_needs_no_handler(self):
        result = check_program(parse_source(PANEL))
        self.assertEqual(result.warnings, [])

    def test_missing_button_handler(self):
        source = PANEL.replace("on button yes {", "on button other {")
        with self.assertRaises(SabaError) as ctx:
            check_program(parse_source(source))
        self.assertIn("on button yes", str(ctx.exception))

    def test_bad_color(self):
        source = PANEL.replace('"#5865F2"', '"blue"')
        with self.assertRaises(SabaError):
            check_program(parse_source(source))

    def test_bad_button_style(self):
        source = PANEL.replace("style success", "style shiny", 1)
        with self.assertRaises(SabaError):
            check_program(parse_source(source))

    def test_duplicate_button_id(self):
        source = PANEL.replace(
            'button docs "資料"', 'button yes "資料"')
        with self.assertRaises(SabaError):
            check_program(parse_source(source))

    def test_update_outside_component_rejected(self):
        source = """
bot "b" { intents guilds }
command c {
  description "d"
  update "x"
}
"""
        with self.assertRaises(SabaError):
            check_program(parse_source(source))


class SelectTest(unittest.TestCase):
    def test_select(self):
        fake = load()
        fake.run_command("panel")
        result = fake.dispatch_select("fruit", "apple")
        self.assertEqual(result.replies, ["選んだ: apple (1)"])

    def test_select_unknown_value(self):
        fake = load()
        fake.run_command("panel")
        with self.assertRaises(SabaError):
            fake.dispatch_select("fruit", "melon")

    def test_select_too_many(self):
        fake = load()
        fake.run_command("panel")
        with self.assertRaises(SabaError):
            fake.dispatch_select("fruit", ["apple", "banana"])

    def test_select_duplicate_values(self):
        source = PANEL.replace('option "banana"', 'option "apple"')
        with self.assertRaises(SabaError):
            check_program(parse_source(source))


class ModalTest(unittest.TestCase):
    def test_show_and_submit(self):
        fake = load()
        fake.run_command("panel")
        shown = fake.dispatch_button("open_feedback")
        self.assertEqual(shown.modals[0]["id"], "feedback")
        result = fake.submit_modal("feedback", {"message": "よい"})
        self.assertEqual(result.replies, ["ありがとう: よい"])

    def test_modal_required(self):
        fake = load()
        fake.run_command("panel")
        fake.dispatch_button("open_feedback")
        with self.assertRaises(SabaError):
            fake.submit_modal("feedback", {"message": ""})

    def test_modal_max_length(self):
        fake = load()
        fake.run_command("panel")
        fake.dispatch_button("open_feedback")
        with self.assertRaises(SabaError):
            fake.submit_modal("feedback", {"message": "あ" * 11})

    def test_modal_mention_sanitized(self):
        fake = load()
        fake.run_command("panel")
        fake.dispatch_button("open_feedback")
        result = fake.submit_modal("feedback", {"message": "@everyone"})
        self.assertIn("@\u200beveryone", result.replies[0])

    def test_undeclared_modal(self):
        source = PANEL.replace("show_modal feedback", "show_modal nope")
        with self.assertRaises(SabaError):
            check_program(parse_source(source))

    def test_modal_field_limits(self):
        source = PANEL.replace("max_length 10", "max_length 5000")
        with self.assertRaises(SabaError):
            check_program(parse_source(source))


class PaginationTest(unittest.TestCase):
    def test_pages(self):
        fake = load()
        first = fake.run_command("guide")
        self.assertEqual(first.replies, ["1ページ目"])
        labels = [c["label"] for c in first.components]
        self.assertEqual(labels, ["前へ", "1 / 2", "次へ"])
        second = fake.dispatch_button("page_next")
        self.assertEqual(second.embeds[0]["title"], "2ページ目")
        self.assertTrue(second.components[2]["disabled"])
        back = fake.dispatch_button("page_prev")
        self.assertEqual(back.updates, ["1ページ目"])

    def test_pages_cannot_mix_buttons(self):
        source = PANEL.replace(
            "    pages {",
            '    buttons { button yes "はい" }\n    pages {', 1)
        with self.assertRaises(SabaError):
            check_program(parse_source(source))


class PersistentTest(unittest.TestCase):
    def test_persistent_without_session(self):
        # 💡 再起動直後を想定し、送信せずに押す
        result = load().dispatch_button("keep")
        self.assertEqual(result.replies, ["押されました"])

    def test_persistent_never_expires(self):
        fake = load()
        fake.run_command("persistent_panel")
        fake.advance_time(100000)
        result = fake.dispatch_button("keep")
        self.assertEqual(result.replies, ["押されました"])

    def test_persistent_label_must_be_literal(self):
        source = PANEL.replace(
            'button keep "押す" style success persistent',
            'button keep member.name style success persistent')
        with self.assertRaises(SabaError):
            check_program(parse_source(source))


class ExampleCliTest(unittest.TestCase):
    def test_panel_example_check(self):
        out = io.StringIO()
        with redirect_stdout(out):
            code = main(["check", str(ROOT / "examples" / "panel.saba")])
        self.assertEqual(code, 0)
        self.assertIn("モーダル 1 件", out.getvalue())

    def test_panel_dry_run_button(self):
        out = io.StringIO()
        with redirect_stdout(out):
            code = main([
                "run", "--dry-run", str(ROOT / "examples" / "panel.saba"),
                "--command", "panel", "--button", "yes"])
        self.assertEqual(code, 0)
        self.assertIn("[command:embed] 操作パネル", out.getvalue())
        self.assertIn("[button:update] はいが選ばれました", out.getvalue())

    def test_panel_dry_run_select_and_modal(self):
        out = io.StringIO()
        with redirect_stdout(out):
            code = main([
                "run", "--dry-run", str(ROOT / "examples" / "panel.saba"),
                "--command", "panel", "--select", "fruit=apple"])
        self.assertEqual(code, 0)
        self.assertIn("選んだ果物: apple", out.getvalue())


if __name__ == "__main__":
    unittest.main()
