# 📌 第9段階（メッセージ・Embed・部品・モーダル）のテスト
"""defer、履歴、投票、レイアウト、モーダル拡張などの検証。"""

import unittest
from pathlib import Path

from sabalang import (
    FakeAttachment,
    FakeChannel,
    FakeDiscord,
    FakeGuild,
    FakeMember,
    FakeRole,
    SabaError,
    parse_source,
)
from sabalang.checker import check_program
from sabalang.ops import run_tests

ROOT = Path(__file__).resolve().parent.parent

BASE = '''
bot "testbot" {
  intents guilds, guild_messages, message_content
}
'''

PERMS = {"manage_messages", "read_message_history", "send_polls"}


def make(source: str) -> FakeDiscord:
    return FakeDiscord.from_source(BASE + source)


def check_error(source: str, base: str = BASE) -> str:
    try:
        check_program(parse_source(base + source))
    except SabaError as exc:
        return exc.format()
    raise AssertionError("検査エラーになりませんでした")


def member() -> FakeMember:
    return FakeMember(permissions=set(PERMS))


class DeferFollowupTest(unittest.TestCase):
    def test_defer_then_followup(self) -> None:
        fake = make('''
command slow {
  description "遅い処理"
  defer thinking
  typing channel
  followup "完了"
  followup ephemeral "補足"
}
''')
        result = fake.run_command("slow", member=member())
        self.assertEqual(
            [a.kind for a in result.actions],
            ["defer", "typing", "followup", "followup"])
        self.assertTrue(result.actions[0].details["thinking"])
        self.assertEqual(result.followups, ["完了", "補足"])
        self.assertTrue(result.actions[3].ephemeral)

    def test_followup_without_defer_is_error(self) -> None:
        fake = make('''
command bad {
  description "順序違反"
  followup "先に送る"
}
''')
        with self.assertRaises(SabaError):
            fake.run_command("bad", member=member())

    def test_defer_twice_is_error(self) -> None:
        fake = make('''
command bad {
  description "二重defer"
  defer
  defer
}
''')
        with self.assertRaises(SabaError):
            fake.run_command("bad", member=member())

    def test_defer_in_message_handler_is_check_error(self) -> None:
        message = check_error('''
on message {
  defer
}
''')
        self.assertIn("defer", message)


class MessageOpsTest(unittest.TestCase):
    def test_edit_and_delete_delay(self) -> None:
        fake = make('''
command demo {
  description "編集"
  permission read_message_history
  guild_only
  send channel "編集前"
  let messages = fetch_messages(channel, 1)
  for entry in messages {
    edit_message entry "編集後"
  }
  reply ephemeral "ok"
}
command remove {
  description "削除"
  permission manage_messages
  permission read_message_history
  guild_only
  let messages = fetch_messages(channel, 1)
  for entry in messages {
    delete_message entry delay 5
  }
  reply ephemeral "ok"
}
''')
        channel = FakeChannel()
        result = fake.run_command(
            "demo", member=member(), channel=channel)
        self.assertEqual(result.replies, ["ok"])
        self.assertEqual(fake.messages(channel)[0].content, "編集後")
        self.assertTrue(fake.messages(channel)[0].edited)
        fake.run_command("remove", member=member(), channel=channel)
        self.assertEqual(fake.messages(channel), [])
        self.assertIn("3600", check_error('''
on message {
  permission manage_messages
  guild_only
  delete_message message delay 9999
}
'''))

    def test_history_fetch_search_and_purge(self) -> None:
        fake = make('''
command recent {
  description "履歴"
  permission read_message_history
  guild_only
  let messages = fetch_messages(channel, 2)
  let text = ""
  for entry in messages {
    text += entry.content + ","
  }
  reply ephemeral text
}
command search {
  description "検索"
  permission read_message_history
  guild_only
  let messages = search_messages(channel, "spam", 10)
  let count = 0
  for entry in messages {
    count += 1
  }
  reply ephemeral "found {count}"
}
command cleanup {
  description "掃除"
  permission manage_messages
  guild_only
  purge_messages channel limit 3 from member contains "spam" reason "掃除"
  reply ephemeral "done"
}
''')
        channel = FakeChannel()
        author = member()
        fake.add_message("hello", author=author, channel=channel)
        fake.add_message("spam one", author=author, channel=channel)
        fake.add_message("spam pinned", author=author, channel=channel,
                         pinned=True)
        fake.add_message("spam two", author=author, channel=channel)
        result = fake.run_command(
            "recent", member=author, channel=channel)
        self.assertEqual(result.replies, ["spam two,spam pinned,"])
        result = fake.run_command(
            "search", member=author, channel=channel)
        self.assertEqual(result.replies, ["found 3"])
        fake.run_command("cleanup", member=author, channel=channel)
        # 💡 limit は走査上限。新しい3件のうちピン留めは残る
        self.assertEqual(
            [m.content for m in fake.messages(channel)],
            ["hello", "spam pinned"])

    def test_history_requires_permission_and_limit(self) -> None:
        self.assertIn("read_message_history", check_error('''
command bad {
  description "権限なし"
  guild_only
  let messages = fetch_messages(channel, 5)
  reply "x"
}
'''))
        self.assertIn("上限", check_error('''
command bad {
  description "上限なし"
  permission manage_messages
  guild_only
  purge_messages channel
}
'''))
        self.assertIn("1〜100", check_error('''
command bad {
  description "上限過大"
  permission manage_messages
  guild_only
  purge_messages channel limit 101
}
'''))

    def test_message_properties(self) -> None:
        fake = make('''
on message {
  if message.content contains "info" {
    reply "{message.author.name} {message.channel.name} {message.pinned} {message.attachment_count} {message.mention_count}"
  }
}
''')
        result = fake.dispatch_message("info please")
        self.assertEqual(result.replies, ["tester general false 0 0"])


class MentionReferenceTest(unittest.TestCase):
    def test_mentions_sanitized_by_default(self) -> None:
        fake = make('''
command shout {
  description "既定は無効"
  reply "@everyone <@&600000000000000001> {member.mention}"
}
''')
        result = fake.run_command("shout", member=member())
        text = result.replies[0]
        self.assertNotIn("@everyone", text)
        self.assertNotIn("<@&", text)
        allowed = result.actions[0].payload["allowed_mentions"]
        self.assertEqual(allowed["user_ids"], [])
        self.assertFalse(allowed["everyone"])

    def test_allow_mention_and_allow_mentions(self) -> None:
        fake = make('''
command shout {
  description "個別許可"
  reply "{member.mention} @everyone" allow_mention member allow_mentions everyone
}
''')
        result = fake.run_command("shout", member=member())
        self.assertIn("@everyone", result.replies[0])
        allowed = result.actions[0].payload["allowed_mentions"]
        self.assertEqual(allowed["user_ids"], [member().id])
        self.assertTrue(allowed["everyone"])

    def test_reply_to_reference(self) -> None:
        fake = make('''
on message {
  if message.content contains "返信" {
    reply "返しました" reply_to message allow_mentions replied_user
  }
}
''')
        result = fake.dispatch_message("返信して")
        payload = result.actions[0].payload
        self.assertIsNotNone(payload["reference"])
        self.assertTrue(payload["allowed_mentions"]["replied_user"])
        self.assertIn("reply_to", check_error('''
command bad {
  description "コマンド返信に参照"
  reply "x" reply_to message
}
'''))


class PollTest(unittest.TestCase):
    def test_poll_vote_and_end(self) -> None:
        fake = make('''
command vote {
  description "投票"
  permission send_polls
  guild_only
  reply {
    content "投票です"
    poll {
      question "どちらですか"
      answer "A"
      answer "B"
      duration 1 days
    }
  }
}
command close {
  description "投票終了"
  permission manage_messages
  permission read_message_history
  guild_only
  let messages = fetch_messages(channel, 1)
  for entry in messages {
    end_poll entry
  }
  reply ephemeral "closed"
}
''')
        channel = FakeChannel()
        result = fake.run_command(
            "vote", member=member(), channel=channel)
        self.assertEqual(result.polls[0]["question"], "どちらですか")
        message = fake.messages(channel)[0]
        fake.vote_poll(message, "A")
        fake.vote_poll(message, 2)
        self.assertEqual(message.poll.total_votes, 2)
        fake.run_command("close", member=member(), channel=channel)
        self.assertTrue(message.poll.finalized)
        with self.assertRaises(SabaError):
            fake.vote_poll(message, "A")

    def test_poll_requires_permission_and_limits(self) -> None:
        self.assertIn("send_polls", check_error('''
command bad {
  description "権限なし"
  guild_only
  reply {
    poll {
      question "q"
      answer "A"
      answer "B"
      duration_hours 1
    }
  }
}
'''))
        self.assertIn("2〜10", check_error('''
command bad {
  description "回答不足"
  permission send_polls
  guild_only
  reply {
    poll {
      question "q"
      answer "A"
      duration_hours 1
    }
  }
}
'''))


class EmbedTest(unittest.TestCase):
    def test_embed_extensions_and_multiple(self) -> None:
        fake = make('''
command cards {
  description "カード"
  reply {
    content "お知らせ"
    embed {
      title "題名"
      url "https://example.com"
      author "作者" url "https://example.com/a" icon "https://example.com/i.png"
      thumbnail "https://example.com/t.png"
      image "https://example.com/m.png"
      footer "脚注" icon "https://example.com/f.png"
      timestamp "2026-12-23T12:00:00+09:00"
    }
    embed {
      title "2つ目"
    }
  }
}
''')
        result = fake.run_command("cards", member=member())
        self.assertEqual(len(result.embeds), 2)
        first = result.embeds[0]
        self.assertEqual(first["author"], "作者")
        self.assertEqual(first["thumbnail"], "https://example.com/t.png")
        self.assertTrue(first["timestamp"].startswith("2026-12-23"))

    def test_embed_url_checked(self) -> None:
        self.assertIn("https://", check_error('''
command bad {
  description "URL不正"
  reply {
    embed {
      title "x"
      thumbnail "javascript:alert(1)"
    }
  }
}
'''))


class EntitySelectTest(unittest.TestCase):
    SOURCE = '''
command pick {
  description "選択"
  guild_only
  reply {
    content "選んでください"
    select user target_user "ユーザー" {
      max_values 2
      default member
    }
    select channel destination "送信先" {
      channel_types text
    }
  }
}
on select target_user {
  reply ephemeral "{selected_count} {selected}"
}
on select destination {
  reply ephemeral "{selected}"
}
'''

    def test_entity_select_dispatch(self) -> None:
        fake = make(self.SOURCE)
        guild = FakeGuild(channels=[FakeChannel(name="general")])
        result = fake.run_command(
            "pick", member=member(), guild=guild)
        component = result.components[0]
        self.assertEqual(component["select_kind"], "user")
        self.assertEqual(len(component["default_values"]), 1)
        other = FakeMember(id="100000000000000009", name="other")
        result = fake.dispatch_select(
            "target_user", [member(), other], guild=guild)
        self.assertIn("2", result.replies[0])
        result = fake.dispatch_select(
            "destination", ["<#200000000000000001>"], guild=guild)
        self.assertIn("<#200000000000000001>", result.replies[0])

    def test_channel_type_checked(self) -> None:
        fake = make(self.SOURCE)
        guild = FakeGuild(channels=[
            FakeChannel(id="200000000000000009", name="vc",
                        type="voice")])
        fake.run_command("pick", member=member(), guild=guild)
        with self.assertRaises(SabaError):
            fake.dispatch_select(
                "destination", ["200000000000000009"], guild=guild)

    def test_persistent_entity_select_without_session(self) -> None:
        fake = make('''
command pick {
  description "永続選択"
  guild_only
  reply {
    content "選んでください"
    select role target_role "ロール" {
      persistent
    }
  }
}
on select target_role {
  reply ephemeral "{selected}"
}
''')
        guild = FakeGuild(roles=[FakeRole(name="運営")])
        result = fake.dispatch_select(
            "target_role", ["600000000000000001"], guild=guild)
        self.assertIn("600000000000000001", result.replies[0])


class LayoutTest(unittest.TestCase):
    def test_layout_payload(self) -> None:
        fake = make('''
command demo {
  description "レイアウト"
  reply {
    layout {
      container color "#5865F2" {
        text "# 見出し"
        separator large
        section {
          text "説明"
          thumbnail "https://example.com/t.png" description "画像"
        }
        action_row {
          buttons {
            button yes "はい" style success
          }
        }
      }
    }
  }
}
on button yes {
  reply ephemeral "ok"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(len(result.layouts), 1)
        self.assertEqual(
            [c["id"] for c in result.components], ["yes"])
        result = fake.dispatch_button("yes", member=member())
        self.assertEqual(result.replies, ["ok"])

    def test_layout_cannot_mix_with_content(self) -> None:
        self.assertIn("layout", check_error('''
command bad {
  description "併用"
  reply {
    content "本文"
    layout {
      text "見出し"
    }
  }
}
'''))


class ModalExtensionTest(unittest.TestCase):
    SOURCE = '''
modal application {
  title "申請"
  field name {
    label "名前"
    default "{member.display_name}"
  }
  field category {
    label "分類"
    type select
    required
    option "bug" "不具合"
    option "feature" "要望" default
  }
  field assignee {
    label "担当"
    type user_select
    required
  }
  field screenshot {
    label "画像"
    type file_upload
    max_size 1024
    extensions png, jpg
  }
}
command apply {
  description "申請"
  show_modal application with {name: "上書き名"}
}
on modal application {
  let files = 0
  for entry in screenshot_values {
    files += 1
  }
  reply ephemeral "{name} {category} {assignee.name} {files}"
}
'''

    def test_modal_defaults_and_submit(self) -> None:
        fake = make(self.SOURCE)
        result = fake.run_command("apply", member=member())
        modal = result.modals[0]
        fields = {f["name"]: f for f in modal["fields"]}
        # 💡 show_modal の with が宣言側 default より優先される
        self.assertEqual(fields["name"]["default"], "上書き名")
        self.assertEqual(fields["category"]["default_values"],
                         ["feature"])
        # 💡 省略した欄は表示時の初期値で補われる
        result = fake.submit_modal("application", {
            "assignee": [FakeMember(name="担当者")],
            "screenshot": [FakeAttachment(
                filename="a.png", size=100)],
        }, member=member())
        self.assertEqual(
            result.replies, ["上書き名 feature 担当者 1"])

    def test_modal_file_restrictions(self) -> None:
        fake = make(self.SOURCE)
        fake.run_command("apply", member=member())
        with self.assertRaises(SabaError):
            fake.submit_modal("application", {
                "assignee": [FakeMember()],
                "screenshot": [FakeAttachment(
                    filename="a.gif", size=100)],
            }, member=member())
        with self.assertRaises(SabaError):
            fake.submit_modal("application", {
                "assignee": [FakeMember()],
                "screenshot": [FakeAttachment(
                    filename="a.png", size=99999)],
            }, member=member())

    def test_modal_field_kind_checked(self) -> None:
        self.assertIn("type", check_error('''
modal bad {
  title "x"
  field value {
    label "値"
    type unknown_kind
  }
}
command open_bad {
  description "開く"
  show_modal bad
}
'''))


class SampleTest(unittest.TestCase):
    def test_messages_sample(self) -> None:
        report = run_tests(str(ROOT / "examples" / "messages.saba"))
        self.assertEqual(report.failed, 0, [
            (case.name, case.detail) for case in report.cases
            if not case.ok])


if __name__ == "__main__":
    unittest.main()
