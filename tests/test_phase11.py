# 📌 第11段階（スレッド・フォーラム・ステージ、イベント・監査ログ・AutoMod）のテスト
"""スレッド、フォーラム、ステージ、イベント、AutoMod などの検証。"""

import unittest
from pathlib import Path

from sabalang import (
    FakeChannel,
    FakeDiscord,
    FakeGuild,
    FakeMember,
    FakeMessage,
    SabaError,
    parse_source,
)
from sabalang.checker import check_program
from sabalang.ops import run_tests

ROOT = Path(__file__).resolve().parent.parent

BASE = '''
bot "testbot" {
  intents guilds, guild_messages, message_content, guild_scheduled_events, auto_moderation_configuration, guild_moderation, guild_emojis_and_stickers
}
'''

PERMS = {
    "create_public_threads", "create_private_threads",
    "send_messages_in_threads", "manage_threads",
    "manage_channels", "manage_messages", "read_message_history",
    "manage_events", "view_audit_log", "manage_guild",
    "create_expressions", "manage_expressions",
    "use_soundboard", "speak", "mute_members",
}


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


class ThreadTest(unittest.TestCase):
    def test_thread_lifecycle(self) -> None:
        fake = make('''
command demo {
  description "スレッド"
  permission create_public_threads, send_messages_in_threads, manage_threads
  guild_only
  let thread = create_thread(channel, "相談", {auto_archive_minutes: 1440, slowmode: 5})
  join_thread thread
  add_thread_member thread member
  edit_thread thread name "相談2" pinned true
  archive_thread thread
  unarchive_thread thread
  lock_thread thread
  unlock_thread thread
  remove_thread_member thread member
  leave_thread thread
  reply "{thread.name} {thread.archived} {thread.locked} {thread.pinned} {count(list_threads(guild))}"
}
''')
        guild = FakeGuild()
        result = fake.run_command(
            "demo", member=member(), guild=guild)
        self.assertEqual(result.replies, ["相談2 false false true 1"])
        thread = guild.threads[0]
        self.assertEqual(thread.slowmode_delay, 5)
        self.assertEqual(thread.auto_archive_duration, 1440)
        kinds = [a.kind for a in result.actions]
        self.assertIn("create_thread", kinds)
        self.assertIn("join_thread", kinds)

    def test_private_thread_permission(self) -> None:
        message = check_error('''
command demo {
  description "非公開"
  permission create_public_threads
  guild_only
  let thread = create_thread(channel, "秘密", {private: true})
  reply "{thread.name}"
}
''')
        self.assertIn("create_private_threads", message)

    def test_private_thread_expression_needs_both(self) -> None:
        message = check_error('''
command demo {
  description "式"
  permission create_public_threads
  guild_only
  let flag = true
  let thread = create_thread(channel, "秘密", {private: flag})
  reply "{thread.name}"
}
''')
        self.assertIn("create_private_threads", message)

    def test_thread_from_message_and_delete(self) -> None:
        fake = make('''
command demo {
  description "メッセージから"
  permission create_public_threads, manage_threads, read_message_history
  guild_only
  let messages = fetch_messages(channel, 1)
  let thread = create_thread(channel, "議論", {message: messages[0]})
  delete_thread thread reason "終了"
  reply "{count(list_threads(guild))}"
}
''')
        channel = FakeChannel(
            messages=[FakeMessage(content="元メッセージ")])
        guild = FakeGuild(channels=[channel])
        result = fake.run_command(
            "demo", member=member(), guild=guild,
            channel=channel)
        self.assertEqual(result.replies, ["0"])

    def test_create_thread_on_forum_is_error(self) -> None:
        fake = make('''
command demo {
  description "フォーラム誤用"
  permission manage_channels, create_public_threads
  guild_only
  let forum = create_channel("質問", "forum")
  let thread = create_thread(forum, "相談")
  reply "{thread.name}"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("create_forum_post", caught.exception.format())

    def test_thread_permission_required(self) -> None:
        message = check_error('''
command demo {
  description "権限なし"
  guild_only
  let thread = create_thread(channel, "相談")
  reply "{thread.name}"
}
''')
        self.assertIn("create_public_threads", message)

    def test_auto_archive_minutes_validated(self) -> None:
        message = check_error('''
command demo {
  description "不正な値"
  permission create_public_threads
  guild_only
  let thread = create_thread(channel, "相談", {auto_archive_minutes: 30})
  reply "{thread.name}"
}
''')
        self.assertIn("60", message)


class ForumTest(unittest.TestCase):
    def test_forum_post_and_tags(self) -> None:
        fake = make('''
command demo {
  description "フォーラム"
  permission manage_channels, create_public_threads, manage_threads
  guild_only
  let forum = create_channel("質問", "forum")
  let tag = create_forum_tag(forum, "質問", {emoji: "📌"})
  let post = create_forum_post(forum, "使い方", "本文です", {tags: ["質問"]})
  remove_thread_tags post ["質問"]
  add_thread_tags post ["質問"]
  set_thread_tags post ["質問"]
  reply "{post.name} {join(post.tag_names, \\",\\")} {count(list_forum_tags(forum))} {tag.name}"
}
''')
        guild = FakeGuild()
        result = fake.run_command(
            "demo", member=member(), guild=guild)
        self.assertEqual(
            result.replies, ["使い方 質問 1 質問"])
        post = guild.threads[0]
        self.assertEqual(post.tag_names, ["質問"])
        self.assertEqual(
            post.starter_message.content, "本文です")

    def test_unknown_tag_is_error(self) -> None:
        fake = make('''
command demo {
  description "不明なタグ"
  permission manage_channels, create_public_threads
  guild_only
  let forum = create_channel("質問", "forum")
  let post = create_forum_post(forum, "使い方", "本文", {tags: ["無い"]})
  reply "{post.name}"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("見つかりません", caught.exception.format())

    def test_forum_post_requires_forum(self) -> None:
        fake = make('''
command demo {
  description "通常チャンネル誤用"
  permission create_public_threads
  guild_only
  let post = create_forum_post(channel, "使い方", "本文")
  reply "{post.name}"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("フォーラム", caught.exception.format())

    def test_too_many_tags_is_error(self) -> None:
        message = check_error('''
command demo {
  description "タグ過多"
  permission manage_threads
  guild_only
  let post = find_thread(guild, "x")
  set_thread_tags post ["a", "b", "c", "d", "e", "f"]
  reply "ok"
}
''')
        self.assertIn("5件まで", message)


class StageTest(unittest.TestCase):
    def test_stage_lifecycle(self) -> None:
        fake = make('''
command demo {
  description "ステージ"
  permission manage_channels, mute_members
  guild_only
  let stage_channel = create_channel("雑談", "stage_voice")
  let stage = start_stage(stage_channel, "雑談しましょう")
  edit_stage stage topic "質問歓迎"
  invite_speaker member
  move_to_audience member
  end_stage stage
  reply "{stage.topic} {count(guild.stage_instances)}"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(result.replies, ["質問歓迎 0"])
        kinds = [a.kind for a in result.actions]
        self.assertIn("start_stage", kinds)
        self.assertIn("invite_speaker", kinds)

    def test_stage_twice_is_error(self) -> None:
        fake = make('''
command demo {
  description "二重開始"
  permission manage_channels
  guild_only
  let stage_channel = create_channel("雑談", "stage_voice")
  let first = start_stage(stage_channel, "1回目")
  let second = start_stage(stage_channel, "2回目")
  reply "{second.topic}"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("既にステージが始まっています",
                      caught.exception.format())

    def test_stage_instance_lookup(self) -> None:
        fake = make('''
command demo {
  description "取得"
  permission manage_channels
  guild_only
  let stage_channel = create_channel("雑談", "stage_voice")
  let before = stage_instance(stage_channel)
  let started = start_stage(stage_channel, "雑談")
  let after = stage_instance(stage_channel)
  reply "{before == none} {after.topic}"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(result.replies, ["true 雑談"])


class CrosspostTest(unittest.TestCase):
    def test_crosspost_news_message(self) -> None:
        fake = make('''
command demo {
  description "公開"
  permission manage_channels, manage_messages, read_message_history
  guild_only
  let announcement = create_channel("お知らせ", "news")
  send announcement "お知らせです"
  let messages = fetch_messages(announcement, 1)
  crosspost messages[0]
  reply "公開しました"
}
''')
        guild = FakeGuild()
        result = fake.run_command(
            "demo", member=member(), guild=guild)
        self.assertEqual(result.replies, ["公開しました"])
        announcement = guild.channels[-1]
        self.assertTrue(announcement.messages[0].crossposted)

    def test_crosspost_text_channel_is_error(self) -> None:
        fake = make('''
command demo {
  description "誤用"
  permission manage_messages, read_message_history
  guild_only
  send channel "通常の投稿"
  let messages = fetch_messages(channel, 1)
  crosspost messages[0]
  reply "ok"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("アナウンス", caught.exception.format())


class ScheduledEventTest(unittest.TestCase):
    def test_event_lifecycle(self) -> None:
        fake = make('''
command demo {
  description "イベント"
  permission manage_events
  guild_only
  let event = create_scheduled_event("集会", {start_at: "2027-01-01T19:00:00+09:00", end_at: "2027-01-01T21:00:00+09:00", location: "オンライン"})
  edit_scheduled_event event name "集会2"
  start_scheduled_event event
  end_scheduled_event event
  let found = find_scheduled_event(guild, "集会2")
  reply "{found.name} {found.status} {count(list_scheduled_events(guild))} {count(guild.scheduled_events)}"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(
            result.replies, ["集会2 completed 1 1"])

    def test_event_voice_channel_inference(self) -> None:
        fake = make('''
command demo {
  description "ボイス"
  permission manage_channels, manage_events
  guild_only
  let voice_channel = create_channel("集会場", "voice")
  let event = create_scheduled_event("集会", {start_at: "2027-01-01T19:00:00+09:00", channel: voice_channel})
  cancel_scheduled_event event
  delete_scheduled_event event
  reply "{event.entity_type} {count(list_scheduled_events(guild))}"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(result.replies, ["voice 0"])

    def test_external_event_requires_location_and_end(self) -> None:
        fake = make('''
command demo {
  description "外部"
  permission manage_events
  guild_only
  let event = create_scheduled_event("集会", {start_at: "2027-01-01T19:00:00+09:00"})
  reply "{event.name}"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("location", caught.exception.format())

    def test_event_datetime_needs_timezone(self) -> None:
        message = check_error('''
command demo {
  description "日時"
  permission manage_events
  guild_only
  let event = create_scheduled_event("集会", {start_at: "2027-01-01T19:00:00", location: "x", end_at: "2027-01-01T21:00:00+09:00"})
  reply "{event.name}"
}
''')
        self.assertIn("タイムゾーン", message)

    def test_event_end_before_start_is_error(self) -> None:
        fake = make('''
command demo {
  description "逆転"
  permission manage_events
  guild_only
  let event = create_scheduled_event("集会", {start_at: "2027-01-01T21:00:00+09:00", end_at: "2027-01-01T19:00:00+09:00", location: "x"})
  reply "{event.name}"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("より後", caught.exception.format())


class AuditLogTest(unittest.TestCase):
    def _fake(self) -> FakeDiscord:
        from sabalang import FakeAuditLogEntry
        fake = make('''
command demo {
  description "監査ログ"
  permission view_audit_log
  guild_only
  let logs = fetch_audit_logs(guild, 2, {action: "ban"})
  let all_logs = fetch_audit_logs(guild, 10, {oldest_first: true})
  reply "{count(logs)} {logs[0].action} {count(all_logs)} {all_logs[0].action}"
}
''')
        guild = FakeGuild()
        fake._audit_guild = guild  # type: ignore[attr-defined]
        guild.audit_log_entries = [
            FakeAuditLogEntry(
                id="1", action="channel_create", user=FakeMember(id="9")),
            FakeAuditLogEntry(
                id="2", action="ban", user=FakeMember(id="9")),
            FakeAuditLogEntry(
                id="3", action="ban", user=FakeMember(id="8")),
        ]
        return fake

    def test_audit_logs_filter_and_limit(self) -> None:
        fake = self._fake()
        result = fake.run_command(
            "demo", member=member(), guild=fake._audit_guild)
        self.assertEqual(
            result.replies, ["2 ban 3 channel_create"])

    def test_audit_logs_limit_validated(self) -> None:
        message = check_error('''
command demo {
  description "上限"
  permission view_audit_log
  guild_only
  let logs = fetch_audit_logs(guild, 101)
  reply "{count(logs)}"
}
''')
        self.assertIn("100", message)

    def test_audit_logs_action_validated(self) -> None:
        message = check_error('''
command demo {
  description "種別"
  permission view_audit_log
  guild_only
  let logs = fetch_audit_logs(guild, 10, {action: "nope"})
  reply "{count(logs)}"
}
''')
        self.assertIn("知らない監査ログ", message)


class AutoModTest(unittest.TestCase):
    def test_rule_lifecycle_default_disabled(self) -> None:
        fake = make('''
command demo {
  description "AutoMod"
  permission manage_guild
  guild_only
  let rule = create_automod_rule("禁止語", {keywords: ["bad"], actions: ["block_message"], custom_message: "だめです"})
  let was_enabled = rule.enabled
  edit_automod_rule rule enabled true keywords ["bad", "worse"]
  reply "{was_enabled} {rule.enabled} {join(rule.keywords, \\",\\")} {count(list_automod_rules(guild))}"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(
            result.replies, ["false true bad,worse 1"])

    def test_rule_delete(self) -> None:
        fake = make('''
command demo {
  description "削除"
  permission manage_guild
  guild_only
  let rule = create_automod_rule("禁止語", {keywords: ["bad"]})
  delete_automod_rule rule reason "不要"
  reply "{count(list_automod_rules(guild))}"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(result.replies, ["0"])

    def test_keyword_rule_requires_keywords(self) -> None:
        fake = make('''
command demo {
  description "不足"
  permission manage_guild
  guild_only
  let rule = create_automod_rule("禁止語", {})
  reply "{rule.name}"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("keywords", caught.exception.format())

    def test_alert_action_requires_channel(self) -> None:
        fake = make('''
command demo {
  description "通知先不足"
  permission manage_guild
  guild_only
  let rule = create_automod_rule("禁止語", {keywords: ["bad"], actions: ["send_alert_message"]})
  reply "{rule.name}"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("alert_channel", caught.exception.format())

    def test_timeout_action_requires_minutes(self) -> None:
        fake = make('''
command demo {
  description "時間不足"
  permission manage_guild
  guild_only
  let rule = create_automod_rule("禁止語", {keywords: ["bad"], actions: ["timeout"]})
  reply "{rule.name}"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("timeout_minutes", caught.exception.format())

    def test_preset_rule(self) -> None:
        fake = make('''
command demo {
  description "プリセット"
  permission manage_guild
  guild_only
  let rule = create_automod_rule("既定", {trigger_type: "keyword_preset", presets: ["profanity"]})
  reply "{rule.trigger_type} {join(rule.presets, \\",\\")}"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(
            result.replies, ["keyword_preset profanity"])

    def test_invalid_trigger_type(self) -> None:
        message = check_error('''
command demo {
  description "不正"
  permission manage_guild
  guild_only
  let rule = create_automod_rule("x", {trigger_type: "nope", keywords: ["a"]})
  reply "{rule.name}"
}
''')
        self.assertIn("trigger_type", message)


class GuildSettingsTest(unittest.TestCase):
    def test_edit_guild(self) -> None:
        fake = make('''
command demo {
  description "サーバー設定"
  permission manage_guild
  guild_only
  edit_guild guild name "新しい名前" description "説明" verification_level "low" default_notifications "only_mentions" explicit_content_filter "all_members" preferred_locale "ja" premium_progress_bar true afk_timeout 300 icon "assets/icon.png" reason "調整"
  reply "{guild.name} {guild.verification_level} {guild.preferred_locale} {guild.premium_progress_bar_enabled}"
}
''')
        guild = FakeGuild()
        result = fake.run_command(
            "demo", member=member(), guild=guild)
        self.assertEqual(
            result.replies, ["新しい名前 low ja true"])
        self.assertEqual(guild.afk_timeout, 300)
        self.assertTrue(guild.icon_url)

    def test_edit_guild_clear_icon(self) -> None:
        fake = make('''
command demo {
  description "消去"
  permission manage_guild
  guild_only
  edit_guild guild icon "assets/icon.png"
  edit_guild guild clear_icon
  reply "{guild.icon_url}"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(result.replies, [""])

    def test_edit_guild_icon_conflict(self) -> None:
        message = check_error('''
command demo {
  description "競合"
  permission manage_guild
  guild_only
  edit_guild guild icon "assets/icon.png" clear_icon
  reply "ok"
}
''')
        self.assertIn("同時に指定できません", message)

    def test_edit_guild_invalid_level(self) -> None:
        message = check_error('''
command demo {
  description "不正"
  permission manage_guild
  guild_only
  edit_guild guild verification_level "nope"
  reply "ok"
}
''')
        self.assertIn("verification_level", message)


class ExpressionTest(unittest.TestCase):
    def test_emoji_sticker_soundboard(self) -> None:
        fake = make('''
command demo {
  description "表現"
  permission create_expressions, manage_expressions, use_soundboard, speak
  guild_only
  let my_emoji = create_emoji("saba", "assets/saba.png")
  edit_emoji my_emoji name "saba2"
  let sticker = create_sticker("saba", "assets/saba.png", {emoji: "📌"})
  edit_sticker sticker name "saba2" description "説明"
  let sound = create_soundboard_sound("saba", "assets/saba.mp3", {volume: 0.5})
  edit_soundboard_sound sound volume 0.8
  play_soundboard_sound channel sound
  reply "{my_emoji.name} {sticker.name} {sound.volume} {count(list_emojis(guild))} {count(list_stickers(guild))} {count(list_soundboard_sounds(guild))}"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(
            result.replies, ["saba2 saba2 0.8 1 1 1"])
        kinds = [a.kind for a in result.actions]
        self.assertIn("play_soundboard_sound", kinds)

    def test_expression_delete_and_find(self) -> None:
        fake = make('''
command demo {
  description "削除"
  permission create_expressions, manage_expressions
  guild_only
  let my_emoji = create_emoji("saba", "assets/saba.gif")
  let found = find_emoji(guild, "saba")
  delete_emoji found
  let sound = create_soundboard_sound("saba", "assets/saba.ogg")
  delete_soundboard_sound sound
  reply "{count(list_emojis(guild))} {count(list_soundboard_sounds(guild))}"
}
''')
        result = fake.run_command("demo", member=member())
        self.assertEqual(result.replies, ["0 0"])

    def test_asset_path_rejected(self) -> None:
        for path in ("https://example.com/saba.png",
                     "/tmp/saba.png", "../saba.png",
                     "assets/saba.txt"):
            with self.subTest(path=path):
                message = check_error(f'''
command demo {{
  description "パス"
  permission create_expressions
  guild_only
  let my_emoji = create_emoji("saba", "{path}")
  reply "{{my_emoji.name}}"
}}
''')
                self.assertTrue("パス" in message or "ファイル" in message, message)

    def test_emoji_name_validated(self) -> None:
        message = check_error('''
command demo {
  description "名前"
  permission create_expressions
  guild_only
  let my_emoji = create_emoji("a", "assets/saba.png")
  reply "{my_emoji.name}"
}
''')
        self.assertIn("2〜32", message)

    def test_sticker_requires_emoji(self) -> None:
        fake = make('''
command demo {
  description "絵文字必須"
  permission create_expressions
  guild_only
  let sticker = create_sticker("saba", "assets/saba.png")
  reply "{sticker.name}"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member())
        self.assertIn("emoji", caught.exception.format())

    def test_play_sound_requires_speak(self) -> None:
        message = check_error('''
command demo {
  description "権限不足"
  permission use_soundboard
  guild_only
  play_soundboard_sound channel "saba"
  reply "ok"
}
''')
        self.assertIn("speak", message)

    def test_sound_volume_range(self) -> None:
        message = check_error('''
command demo {
  description "音量"
  permission create_expressions
  guild_only
  let sound = create_soundboard_sound("saba", "assets/saba.mp3", {volume: 2})
  reply "{sound.name}"
}
''')
        self.assertIn("volume", message)


class SampleTest(unittest.TestCase):
    def test_threads_sample(self) -> None:
        outcome = run_tests(str(ROOT / "examples" / "threads.saba"))
        self.assertEqual(outcome.failed, 0, outcome.cases)
        self.assertGreater(outcome.passed, 0)


if __name__ == "__main__":
    unittest.main()
