# 📌 最終段階（残件: カバー画像・サーバー設定・フォーラム細部）のテスト
"""対応範囲表の残件と CI サンプル実行の検証。"""

import unittest
from pathlib import Path

from sabalang import FakeDiscord, FakeMember, SabaError, parse_source
from sabalang.checker import check_program

ROOT = Path(__file__).resolve().parent.parent

BASE = '''
bot "testbot" {
  intents guilds, guild_messages, message_content, guild_scheduled_events
}
'''

PERMS = {"manage_channels", "create_public_threads",
         "manage_threads", "manage_events", "manage_guild"}


def make(source: str) -> FakeDiscord:
    return FakeDiscord.from_source(BASE + source)


def check_error(source: str) -> str:
    try:
        check_program(parse_source(BASE + source))
    except SabaError as exc:
        return exc.format()
    raise AssertionError("検査エラーになりませんでした")


class FinalCoverageTest(unittest.TestCase):
    def test_scheduled_event_cover_image(self) -> None:
        fake = make('''
command demo {
  description "カバー画像"
  permission manage_events
  guild_only
  let event = create_scheduled_event("集会", {start_at: "2027-01-01T19:00:00+09:00", end_at: "2027-01-01T21:00:00+09:00", location: "オンライン", image: "assets/cover.png"})
  reply ephemeral "cover {event.cover_url}"
  edit_scheduled_event event image "assets/cover2.jpg"
  edit_scheduled_event event clear_image
  reply ephemeral "cleared {event.cover_url}!"
}
''')
        result = fake.run_command(
            "demo", member=FakeMember(permissions=set(PERMS)))
        self.assertIn("cover assets/cover.png", result.replies[0])
        self.assertIn("cleared !", result.replies[1])
        kinds = [a.kind for a in result.actions]
        self.assertIn("create_scheduled_event", kinds)
        self.assertEqual(kinds.count("edit_scheduled_event"), 2)

    def test_cover_image_rejects_url_and_conflict(self) -> None:
        message = check_error('''
command demo {
  description "x"
  permission manage_events
  guild_only
  let event = create_scheduled_event("集会", {start_at: "2027-01-01T19:00:00+09:00", location: "x", end_at: "2027-01-01T21:00:00+09:00", image: "https://example.com/c.png"})
  reply "x"
}
''')
        self.assertIn("URL", message)
        message = check_error('''
command demo {
  description "x"
  permission manage_events
  guild_only
  let event = create_scheduled_event("集会", {start_at: "2027-01-01T19:00:00+09:00", location: "x", end_at: "2027-01-01T21:00:00+09:00"})
  edit_scheduled_event event image "assets/c.png" clear_image
  reply "x"
}
''')
        self.assertIn("同時に", message)

    def test_edit_guild_splash_and_flags(self) -> None:
        fake = make('''
command demo {
  description "サーバー設定"
  permission manage_guild
  guild_only
  edit_guild guild splash "assets/splash.png" discovery_splash "assets/discovery.png" system_channel_flags ["join_notifications", "premium_subscriptions"] reason "調整"
  reply ephemeral "splash {guild.splash_url} flags {join(guild.system_channel_flags, \\",\\")}"
  edit_guild guild clear_splash clear_discovery_splash
  reply ephemeral "cleared {guild.splash_url}!"
}
''')
        result = fake.run_command(
            "demo", member=FakeMember(permissions=set(PERMS)))
        self.assertIn("splash assets/splash.png", result.replies[0])
        self.assertIn(
            "join_notifications,premium_subscriptions",
            result.replies[0])
        self.assertIn("cleared !", result.replies[1])

    def test_system_channel_flags_rejects_unknown(self) -> None:
        message = check_error('''
command demo {
  description "x"
  permission manage_guild
  guild_only
  edit_guild guild system_channel_flags ["unknown_flag"]
  reply "x"
}
''')
        self.assertIn("system_channel_flags", message)

    def test_forum_settings_and_tag_lifecycle(self) -> None:
        fake = make('''
command demo {
  description "フォーラム細部"
  permission manage_channels, create_public_threads, manage_threads
  guild_only
  let forum = create_channel("質問", "forum", {topic: "質問", default_sort_order: "creation_date", default_layout: "gallery_view", require_tag: true, default_thread_slowmode: 30, default_reaction_emoji: "📌"})
  let tag = create_forum_tag(forum, "質問", {emoji: "📌"})
  edit_forum_tag tag name "相談" moderated true reason "整理"
  edit_channel forum default_sort_order "latest_activity" require_tag false
  reply ephemeral "tag {tag.name} moderated {tag.moderated} sort {forum.default_sort_order} layout {forum.default_layout} require {forum.require_tag} slow {forum.default_thread_slowmode}"
  delete_forum_tag tag reason "整理"
  let tags = list_forum_tags(forum)
  reply ephemeral "tags {count(tags)}"
}
''')
        result = fake.run_command(
            "demo", member=FakeMember(permissions=set(PERMS)))
        self.assertIn("tag 相談", result.replies[0])
        self.assertIn("moderated true", result.replies[0])
        self.assertIn("sort latest_activity", result.replies[0])
        self.assertIn("layout gallery_view", result.replies[0])
        self.assertIn("require false", result.replies[0])
        self.assertIn("slow 30", result.replies[0])
        self.assertIn("tags 0", result.replies[1])

    def test_media_channel_and_forum_option_guard(self) -> None:
        fake = make('''
command demo {
  description "メディア"
  permission manage_channels
  guild_only
  let media = create_channel("作品", "media", {default_layout: "gallery_view", require_tag: true})
  reply ephemeral "media {media.type} {media.default_layout}"
}
''')
        result = fake.run_command(
            "demo", member=FakeMember(permissions=set(PERMS)))
        self.assertIn("media media gallery_view", result.replies[0])
        # 💡 フォーラム設定をテキストへ書くと実行時に弾く
        fake = make('''
command demo {
  description "x"
  permission manage_channels
  guild_only
  let room = create_channel("部屋", "text", {require_tag: true})
  reply "x"
}
''')
        with self.assertRaises(SabaError):
            fake.run_command(
                "demo", member=FakeMember(permissions=set(PERMS)))

    def test_forum_tag_requires_permission(self) -> None:
        message = check_error('''
command demo {
  description "x"
  guild_only
  let forum = create_channel("質問", "forum")
  reply "x"
}
''')
        self.assertIn("manage_channels", message)

    def test_ci_media_permissions_passes_role_option(self) -> None:
        # 💡 v0.12/v0.13 の CI 失敗（必須 role 未指定）の再発防止
        ci = (ROOT / ".github/workflows/ci.yml").read_text(
            encoding="utf-8")
        self.assertIn(
            "--command media_permissions --option role=", ci)

    def test_voice_recv_extra_declared(self) -> None:
        pyproject = (ROOT / "pyproject.toml").read_text(
            encoding="utf-8")
        self.assertIn("voice-recv", pyproject)
        self.assertIn("discord-ext-voice-recv", pyproject)


if __name__ == "__main__":
    unittest.main()
