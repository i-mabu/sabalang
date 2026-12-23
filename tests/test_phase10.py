# 📌 第10段階（イベント・メンバー・ロール・チャンネル）のテスト
"""新イベント、プレゼンス、招待、Webhook、権限上書きなどの検証。"""

import unittest
from pathlib import Path

from sabalang import (
    FakeChannel,
    FakeDiscord,
    FakeEmoji,
    FakeGuild,
    FakeInvite,
    FakeMember,
    FakeRole,
    FakeScheduledEvent,
    FakeSticker,
    FakeThread,
    FakeWebhook,
    SabaError,
    parse_source,
)
from sabalang.checker import check_program
from sabalang.ops import run_tests

ROOT = Path(__file__).resolve().parent.parent

BASE = '''
bot "testbot" {
  intents guilds, guild_members, guild_messages, message_content, guild_invites, guild_emojis_and_stickers, guild_presences, guild_typing, guild_webhooks, guild_scheduled_events, auto_moderation_configuration, auto_moderation_execution, guild_moderation
  presence online playing "SabaLang"
}
'''

PERMS = {
    "manage_roles", "manage_channels", "manage_nicknames",
    "create_instant_invite", "manage_webhooks", "manage_guild",
    "manage_messages",
}


def make(source: str, base: str = BASE) -> FakeDiscord:
    return FakeDiscord.from_source(base + source)


def check_error(source: str, base: str = BASE) -> str:
    try:
        check_program(parse_source(base + source))
    except SabaError as exc:
        return exc.format()
    raise AssertionError("検査エラーになりませんでした")


def member(**kwargs: object) -> FakeMember:
    kwargs.setdefault("permissions", set(PERMS))
    return FakeMember(**kwargs)  # type: ignore[arg-type]


def guild_with(*members: FakeMember) -> FakeGuild:
    role = FakeRole(id="600000000000000001", name="member")
    guild = FakeGuild(
        channels=[
            FakeChannel(id="200000000000000001", name="general"),
            FakeChannel(id="200000000000000002", name="カテゴリ",
                        type="category"),
        ],
        roles=[role],
        members=list(members),
    )
    for person in members:
        if role not in person.roles:
            person.roles.append(role)
    guild.sync()
    return guild


class EventTest(unittest.TestCase):
    def test_bulk_delete_event(self) -> None:
        fake = make('''
on message_bulk_delete {
  log "{channel.name}:{message_count}:{count(messages)}"
}
''')
        guild = guild_with(member())
        result = fake.dispatch_message_bulk_delete(3, guild=guild)
        self.assertEqual(result.logs, ["general:3:3"])
        self.assertEqual(len(fake.messages()), 0)

    def test_thread_events(self) -> None:
        fake = make('''
on thread_create {
  log "create {thread.name} {thread.parent.name}"
}
on thread_update {
  log "update {before.name}->{after.name} archived={after.archived}"
}
on thread_member_join {
  log "join {member.display_name} {thread.member_count}"
}
on thread_member_leave {
  log "leave {member.display_name}"
}
''')
        guild = guild_with(member())
        parent = guild.channels[0]
        thread = FakeThread(name="相談", guild=guild, parent=parent)
        self.assertEqual(
            fake.dispatch_thread_create(thread, guild).logs,
            ["create 相談 general"])
        after = FakeThread(name="相談2", guild=guild, parent=parent,
                           archived=True)
        self.assertEqual(
            fake.dispatch_thread_update(thread, after, guild).logs,
            ["update 相談->相談2 archived=true"])
        person = member()
        self.assertEqual(
            fake.dispatch_thread_member_join(
                person, thread=thread, guild=guild).logs,
            ["join テスター 1"])
        self.assertEqual(
            fake.dispatch_thread_member_leave(
                person, thread=thread, guild=guild).logs,
            ["leave テスター"])

    def test_invite_emoji_sticker_events(self) -> None:
        fake = make('''
on invite_create {
  log "invite {invite.code} {invite.url}"
}
on invite_delete {
  log "deleted {invite.code}"
}
on emoji_update {
  log "emoji {count(before)}->{count(after)} {first(after).mention}"
}
on sticker_update {
  log "sticker {count(after)} {first(stickers).name}"
}
''')
        guild = guild_with(member())
        invite = FakeInvite(code="abc123", guild=guild,
                            channel=guild.channels[0])
        self.assertIn(
            "invite abc123 https://discord.gg/abc123",
            fake.dispatch_invite_create(invite, guild).logs)
        self.assertEqual(
            fake.dispatch_invite_delete(invite, guild).logs,
            ["deleted abc123"])
        self.assertTrue(invite.deleted)
        result = fake.dispatch_emoji_update(
            [], [FakeEmoji(name="saba")], guild=guild)
        self.assertEqual(
            result.logs, ["emoji 0->1 <:saba:800000000000000001>"])
        result = fake.dispatch_sticker_update(
            [], [FakeSticker(name="stamp")], guild=guild)
        self.assertEqual(result.logs, ["sticker 1 stamp"])

    def test_presence_typing_webhook_events(self) -> None:
        fake = make('''
on presence_update {
  log "{member.display_name} {before.status}->{after.status} {after.activity}"
}
on typing_start {
  log "typing {member.display_name} {channel.name}"
}
on webhook_update {
  log "webhook {channel.name}"
}
''')
        guild = guild_with(member())
        person = member()
        result = fake.dispatch_presence_update(
            person, before_status="offline", after_status="idle",
            activity="ゲーム", guild=guild)
        self.assertEqual(result.logs, ["テスター offline->idle ゲーム"])
        self.assertEqual(person.status, "idle")
        result = fake.dispatch_typing_start(person, guild=guild)
        self.assertEqual(result.logs, ["typing テスター general"])
        result = fake.dispatch_webhook_update(guild=guild)
        self.assertEqual(result.logs, ["webhook general"])

    def test_scheduled_automod_audit_events(self) -> None:
        fake = make('''
on scheduled_event_create {
  log "create {event.name} {event.status}"
}
on scheduled_event_start {
  log "start {event.name} {event.status}"
}
on scheduled_event_end {
  log "end {event.name} {event.status}"
}
on automod_rule_create {
  log "rule {rule.name} {rule.trigger_type}"
}
on automod_execution {
  log "exec {execution.rule_name} {member.display_name} {execution.matched_keyword}"
}
on audit_log_create {
  log "audit {entry.action} {member.display_name} {entry.reason}"
}
''')
        guild = guild_with(member())
        event = FakeScheduledEvent(name="大会", guild=guild)
        self.assertEqual(
            fake.dispatch_scheduled_event_create(event, guild).logs,
            ["create 大会 scheduled"])
        self.assertEqual(
            fake.dispatch_scheduled_event_start(event, guild).logs,
            ["start 大会 active"])
        self.assertEqual(
            fake.dispatch_scheduled_event_end(event, guild).logs,
            ["end 大会 completed"])
        self.assertEqual(
            fake.dispatch_automod_rule_create(guild=guild).logs,
            ["rule AutoMod keyword"])
        from sabalang import FakeAutoModExecution
        execution = FakeAutoModExecution(matched_keyword="spam")
        self.assertEqual(
            fake.dispatch_automod_execution(
                execution, guild=guild).logs,
            ["exec AutoMod テスター spam"])
        from sabalang import FakeAuditLogEntry
        entry = FakeAuditLogEntry(action="channel_update",
                                  reason="整理")
        self.assertEqual(
            fake.dispatch_audit_log_create(entry, guild=guild).logs,
            ["audit channel_update テスター 整理"])

    def test_disconnect_reconnect_handlers(self) -> None:
        fake = make('''
on disconnect {
  log "切断 {disconnect_count}"
}
on reconnect {
  log "再接続 {reconnect_count}"
}
''')
        self.assertEqual(fake.dispatch_disconnect().logs, ["切断 1"])
        self.assertEqual(fake.dispatch_reconnect().logs, ["再接続 1"])
        self.assertEqual(fake.dispatch_disconnect().logs, ["切断 2"])

    def test_event_intents_required(self) -> None:
        base = 'bot "x" {\n  intents guilds\n}\n'
        for event, intent in [
                ("presence_update", "guild_presences"),
                ("invite_create", "guild_invites"),
                ("typing_start", "guild_typing"),
                ("webhook_update", "guild_webhooks"),
                ("scheduled_event_create", "guild_scheduled_events"),
                ("automod_execution", "auto_moderation_execution"),
                ("audit_log_create", "guild_moderation"),
                ("emoji_update", "guild_emojis_and_stickers")]:
            message = check_error(
                f"on {event} {{\n  log \"x\"\n}}\n", base)
            self.assertIn(intent, message, event)

    def test_disconnect_cannot_send(self) -> None:
        message = check_error('''
on disconnect {
  send channel "x"
}
''')
        self.assertIn("disconnect", message)


class MemberTest(unittest.TestCase):
    def test_member_properties_and_presence(self) -> None:
        fake = make('''
command profile {
  description "プロフィール"
  guild_only
  reply ephemeral "{member.avatar_url} {member.joined_at} {member.role_count} {join(member.role_names, \\",\\")} {member.status} {member.presence.status} {member.color}"
}
''')
        person = member(status="idle")
        guild = guild_with(person)
        result = fake.run_command(
            "profile", member=person, guild=guild)
        self.assertIn("idle idle", result.replies[0])
        self.assertIn("member", result.replies[0])
        self.assertIn("2026-01-01", result.replies[0])

    def test_presence_property_requires_intent(self) -> None:
        base = ('bot "x" {\n  intents guilds, guild_messages, '
                'message_content\n}\n')
        message = check_error('''
on message {
  log member.status
}
''', base)
        self.assertIn("guild_presences", message)

    def test_nickname_change_and_clear(self) -> None:
        fake = make('''
command nick {
  description "ニックネーム"
  permission manage_nicknames
  guild_only
  set_nickname member "新しい名前" reason "変更"
  reply ephemeral "{member.nickname} / {member.display_name}"
}
command clear {
  description "ニックネーム解除"
  permission manage_nicknames
  guild_only
  clear_nickname member
  reply ephemeral "{member.display_name}"
}
''')
        person = member()
        guild = guild_with(person)
        result = fake.run_command("nick", member=person, guild=guild)
        self.assertEqual(result.replies, ["新しい名前 / 新しい名前"])
        self.assertEqual(person.nickname, "新しい名前")
        result = fake.run_command("clear", member=person, guild=guild)
        self.assertEqual(result.replies, ["テスター"])
        self.assertEqual(person.nickname, "")

    def test_nickname_requires_permission(self) -> None:
        message = check_error('''
command nick {
  description "ニックネーム"
  guild_only
  set_nickname member "x"
}
''')
        self.assertIn("manage_nicknames", message)

    def test_member_search_list_fetch(self) -> None:
        fake = make('''
command demo {
  description "検索"
  guild_only
  let found = search_members(guild, "alice", 10)
  let everyone = list_members(guild, 10)
  let by_name = find_member(guild, "bob")
  let fetched = fetch_member(guild, "100000000000000002")
  reply ephemeral "{count(found)} {count(everyone)} {by_name.display_name} {fetched.name}"
}
''')
        alice = member(id="100000000000000001", name="alice",
                       display_name="アリス")
        bob = member(id="100000000000000002", name="bob",
                     display_name="ボブ")
        guild = guild_with(alice, bob)
        result = fake.run_command(
            "demo", member=alice, guild=guild)
        self.assertEqual(result.replies, ["1 2 ボブ bob"])

    def test_member_search_requires_intent_and_limit(self) -> None:
        base = 'bot "x" {\n  intents guilds\n}\n'
        message = check_error('''
command demo {
  description "検索"
  guild_only
  let found = list_members(guild, 10)
  reply ephemeral "x"
}
''', base)
        self.assertIn("guild_members", message)
        message = check_error('''
command demo {
  description "検索"
  guild_only
  let found = search_members(guild, "a", 101)
  reply ephemeral "x"
}
''')
        self.assertIn("1〜100", message)

    def test_create_dm(self) -> None:
        fake = make('''
command dm {
  description "DM"
  let dm = create_dm(member)
  send dm "こんにちは"
  reply ephemeral "送りました {dm.type}"
}
''')
        person = member()
        guild = guild_with(person)
        result = fake.run_command("dm", member=person, guild=guild)
        self.assertEqual(result.replies, ["送りました private"])
        self.assertEqual(result.sends, ["こんにちは"])
        self.assertIsNotNone(person.dm_channel)

    def test_bot_presence_declaration_and_statement(self) -> None:
        fake = make('''
command demo {
  description "プレゼンス"
  set_presence dnd listening "音楽"
  reply ephemeral "{bot.status} {bot.activity}"
}
on ready {
  log "{bot.status} {bot.activity}"
}
''')
        self.assertEqual(fake.dispatch_ready().logs,
                         ["online SabaLang"])
        result = fake.run_command("demo", member=member(),
                                  guild=guild_with(member()))
        self.assertEqual(result.replies, ["dnd 音楽"])
        self.assertEqual(fake.bot_info.status, "dnd")
        self.assertEqual(fake.adapter.presence["activity"],
                         "listening")

    def test_presence_validation(self) -> None:
        message = check_error('''
command demo {
  description "プレゼンス"
  set_presence busy playing "x"
}
''')
        self.assertIn("online", message)
        message = check_error('''
command demo {
  description "プレゼンス"
  set_presence online streaming "配信"
}
''')
        self.assertIn("streaming", message)


class RoleChannelTest(unittest.TestCase):
    def test_edit_role_and_members(self) -> None:
        fake = make('''
command demo {
  description "ロール編集"
  permission manage_roles
  guild_only
  let role = guild.role("member")
  edit_role role name "メンバー" color "#5865F2" position 5 hoist true mentionable true permissions view_channel, send_messages reason "整理"
  let holders = role_members(role)
  reply ephemeral "{role.name} {role.color} {role.position} {role.member_count} {count(holders)} {join(role.permissions, \\",\\")}"
}
''')
        person = member()
        guild = guild_with(person)
        result = fake.run_command(
            "demo", member=person, guild=guild)
        self.assertEqual(
            result.replies,
            ["メンバー #5865F2 5 1 1 view_channel,send_messages"])

    def test_edit_role_administrator_guard(self) -> None:
        message = check_error('''
command demo {
  description "ロール編集"
  permission manage_roles
  guild_only
  let role = guild.role("member")
  edit_role role permissions administrator
}
''')
        self.assertIn("administrator", message)

    def test_create_channel_with_category_and_edit(self) -> None:
        fake = make('''
command demo {
  description "チャンネル作成"
  permission manage_channels, manage_roles
  guild_only
  let category = create_channel("お知らせカテゴリ", "category")
  let created = create_channel("お知らせ", "text", {category: category, topic: "話題", slowmode: 10, nsfw: true})
  edit_channel created position 3 slowmode 5 nsfw false reason "調整"
  let role = guild.role("member")
  set_channel_overwrite created role allow view_channel deny mention_everyone reason "権限"
  reply ephemeral "{created.name} {created.category.name} {created.position} {created.slowmode_delay} {created.nsfw} {count(created.overwrites)}"
}
command clear {
  description "上書き解除"
  permission manage_roles
  guild_only
  let target = find_channel(guild, "お知らせ")
  let role = guild.role("member")
  clear_channel_overwrite target role
  reply ephemeral "{count(target.overwrites)}"
}
''')
        person = member()
        guild = guild_with(person)
        result = fake.run_command(
            "demo", member=person, guild=guild)
        self.assertEqual(
            result.replies,
            ["お知らせ お知らせカテゴリ 3 5 false 1"])
        result = fake.run_command(
            "clear", member=person, guild=guild)
        self.assertEqual(result.replies, ["0"])

    def test_channel_search_list(self) -> None:
        fake = make('''
command demo {
  description "チャンネル検索"
  guild_only
  let found = search_channels(guild, "gen", 10)
  let texts = list_channels(guild, "text")
  let categories = list_categories(guild)
  let category = guild.category("カテゴリ")
  reply ephemeral "{count(found)} {count(texts)} {count(categories)} {category.name} {guild.channel_count}"
}
''')
        person = member()
        guild = guild_with(person)
        result = fake.run_command(
            "demo", member=person, guild=guild)
        self.assertEqual(result.replies, ["1 1 1 カテゴリ 2"])

    def test_slowmode_range_checked(self) -> None:
        message = check_error('''
command demo {
  description "スローモード"
  permission manage_channels
  guild_only
  set_slowmode channel 99999
}
''')
        self.assertIn("slowmode", message)

    def test_invite_create_and_delete(self) -> None:
        fake = make('''
command demo {
  description "招待"
  permission create_instant_invite, manage_guild
  guild_only
  let invite = create_invite(channel, {max_age: 3600, max_uses: 5})
  let invites = list_invites(guild)
  reply ephemeral "{invite.url} {invite.max_uses} {count(invites)}"
  delete_invite invite reason "終了"
}
''')
        person = member()
        guild = guild_with(person)
        result = fake.run_command(
            "demo", member=person, guild=guild)
        self.assertEqual(
            result.replies, ["https://discord.gg/saba0001 5 1"])
        self.assertTrue(guild.invites[0].deleted)

    def test_webhook_create_send_no_secret(self) -> None:
        fake = make('''
command demo {
  description "Webhook"
  permission manage_webhooks
  guild_only
  let webhook = create_webhook(channel, "お知らせ", {reason: "通知"})
  send_webhook webhook "本文です" username "運営"
  let hooks = list_webhooks(channel)
  reply ephemeral "{webhook.name} {count(hooks)}"
  delete_webhook webhook reason "終了"
}
''')
        person = member()
        guild = guild_with(person)
        result = fake.run_command(
            "demo", member=person, guild=guild)
        self.assertEqual(result.replies, ["お知らせ 1"])
        kinds = [a.kind for a in result.actions]
        self.assertIn("send_webhook", kinds)
        webhook = guild.webhooks[0]
        self.assertTrue(webhook.deleted)
        self.assertFalse(hasattr(webhook, "url"))
        self.assertFalse(hasattr(webhook, "token"))
        sent = fake.messages(guild.channels[0])
        self.assertEqual(sent[-1].content, "本文です")
        self.assertEqual(sent[-1].webhook_id, webhook.id)

    def test_webhook_name_validation(self) -> None:
        message = check_error('''
command demo {
  description "Webhook"
  permission manage_webhooks
  guild_only
  let webhook = create_webhook(channel, "discord bot")
  reply ephemeral "x"
}
''')
        self.assertIn("Webhook", message)

    def test_guild_properties(self) -> None:
        fake = make('''
command demo {
  description "サーバー"
  guild_only
  reply ephemeral "{guild.member_count} {guild.role_count} {guild.channel_count} {count(guild.roles)} {count(guild.channels)} {count(guild.members)}"
}
''')
        person = member()
        guild = guild_with(person)
        result = fake.run_command(
            "demo", member=person, guild=guild)
        self.assertEqual(result.replies, ["10 1 2 1 2 1"])


class ExampleTest(unittest.TestCase):
    def test_community_example(self) -> None:
        report = run_tests(str(ROOT / "examples"))
        failures = [case for case in report.cases if not case.ok]
        self.assertEqual(failures, [])


if __name__ == "__main__":
    unittest.main()
