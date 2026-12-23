# 📌 第3段階のテスト
import io
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from sabalang import FakeDiscord, SabaError, check_program, parse_source
from sabalang.cli import main
from sabalang.fake import (
    FakeChannel,
    FakeGuild,
    FakeMember,
    FakeMessage,
    FakeRole,
)

ROOT = Path(__file__).resolve().parent.parent

HEADER = (
    'bot "modbot" {\n'
    "  intents guilds, guild_members, guild_messages, message_content,"
    " guild_reactions, guild_voice_states\n"
    "}\n"
)


def load(body: str) -> FakeDiscord:
    return FakeDiscord.from_source(HEADER + body, "test.saba")


def check(body: str):
    return check_program(parse_source(HEADER + body, "test.saba"))


class EventTest(unittest.TestCase):
    def test_member_join_welcome_and_role(self):
        fake = load(
            """
on member_join {
  permission manage_roles
  let channel = guild.channel("ようこそ")
  if channel exists {
    send channel "ようこそ {member.mention}"
  }
  let role = guild.role("member")
  if role exists {
    add_role member role
  }
}
"""
        )
        guild = FakeGuild(channels=[FakeChannel(name="ようこそ")])
        member = FakeMember(name="new")
        result = fake.dispatch_member_join(member, guild)
        self.assertEqual(len(result.sends), 1)
        self.assertIn("ようこそ", result.sends[0])
        self.assertEqual([a.kind for a in result.moderations], ["add_role"])
        self.assertEqual(member.roles[0].name, "member")

    def test_member_leave_and_update(self):
        fake = load(
            """
on member_leave { log "{member.name} left" }
on member_update { log "{before.name} -> {after.name}" }
"""
        )
        guild = FakeGuild()
        self.assertEqual(
            fake.dispatch_member_leave(FakeMember(name="a"), guild).logs,
            ["a left"],
        )
        self.assertEqual(
            fake.dispatch_member_update(
                FakeMember(name="a"), FakeMember(name="b"), guild
            ).logs,
            ["a -> b"],
        )

    def test_message_edit_and_delete(self):
        fake = load(
            """
on message_edit { log "{before.content} -> {after.content}" }
on message_delete { log "deleted {message.content}" }
"""
        )
        self.assertEqual(
            fake.dispatch_message_edit("前", "後").logs, ["前 -> 後"])
        self.assertEqual(
            fake.dispatch_message_delete("消えた").logs, ["deleted 消えた"])

    def test_reaction_pin(self):
        fake = load(
            """
on reaction_add {
  permission manage_messages
  if reaction.emoji == "📌" {
    pin message
  }
}
"""
        )
        message = FakeMessage(content="大事")
        result = fake.dispatch_reaction_add("📌", message=message)
        self.assertTrue(message.pinned)
        self.assertEqual([a.kind for a in result.moderations], ["pin"])

    def test_voice_state(self):
        fake = load(
            """
on voice_state {
  if before.channel == none and after.channel exists {
    log "{member.name} joined {after.channel.name}"
  }
}
"""
        )
        result = fake.dispatch_voice_state(
            FakeMember(name="a"),
            after_channel=FakeChannel(name="vc", type="voice"),
        )
        self.assertEqual(result.logs, ["a joined vc"])

    def test_channel_and_role_events(self):
        fake = load(
            """
on channel_create { log "channel {channel.name}" }
on role_create { log "role {role.name}" }
on guild_join { log "guild {guild.name}" }
"""
        )
        guild = FakeGuild()
        self.assertEqual(
            fake.dispatch_channel_create(guild=guild).logs,
            ["channel new-channel"])
        self.assertEqual(
            fake.dispatch_role_create(guild=guild).logs, ["role new-role"])
        self.assertEqual(
            fake.dispatch_guild_join(guild).logs, ["guild テストサーバー"])

    def test_event_requires_intent(self):
        with self.assertRaises(SabaError) as ctx:
            check_program(parse_source(
                'bot "b" { intents guilds }\n'
                'on member_join { log "x" }', "test.saba"))
        self.assertIn("guild_members", str(ctx.exception))

    def test_unknown_event(self):
        with self.assertRaises(SabaError) as ctx:
            check('on nope { log "x" }')
        self.assertIn("on nope は使えません", str(ctx.exception))

    def test_reply_not_allowed_in_member_join(self):
        with self.assertRaises(SabaError) as ctx:
            check('on member_join { reply "x" }')
        self.assertIn("reply を使えません", str(ctx.exception))


class PermissionTest(unittest.TestCase):
    def test_dangerous_action_requires_permission(self):
        with self.assertRaises(SabaError) as ctx:
            check(
                """
command ban {
  description "ban"
  guild_only
  option member: member { description "m" required }
  ban member
}
"""
            )
        self.assertIn("permission ban_members", str(ctx.exception))

    def test_dangerous_action_requires_guild_only(self):
        with self.assertRaises(SabaError) as ctx:
            check(
                """
command ban {
  description "ban"
  permission ban_members
  option member: member { description "m" required }
  ban member
}
"""
            )
        self.assertIn("guild_only", str(ctx.exception))

    def test_unknown_permission(self):
        with self.assertRaises(SabaError) as ctx:
            check(
                """
command x {
  description "x"
  permission nope
  reply "x"
}
"""
            )
        self.assertIn("知らない権限 nope", str(ctx.exception))

    def test_administrator_warns_and_satisfies(self):
        result = check(
            """
command ban {
  description "ban"
  permission administrator
  guild_only
  option member: member { description "m" required }
  ban member
}
"""
        )
        self.assertTrue(any("administrator" in w for w in result.warnings))

    def test_command_actor_permission_gate(self):
        fake = load(
            """
command kick {
  description "kick"
  permission kick_members
  guild_only
  option member: member { description "m" required }
  kick member reason "規約違反"
  reply "done"
}
"""
        )
        target = FakeMember(id="2", name="bad")
        denied = fake.run_command(
            "kick", {"member": target}, member=FakeMember())
        self.assertEqual(
            denied.notices, ["このコマンドを使う権限がありません。"])
        self.assertFalse(target.kicked)
        allowed = fake.run_command(
            "kick", {"member": target},
            member=FakeMember(permissions={"kick_members"}))
        self.assertEqual(allowed.replies, ["done"])
        self.assertTrue(target.kicked)
        self.assertEqual(allowed.moderations[0].reason, "規約違反")

    def test_bot_permission_gate(self):
        fake = load(
            """
command kick {
  description "kick"
  permission kick_members
  guild_only
  option member: member { description "m" required }
  kick member
}
"""
        )
        fake.bot_permissions = set()
        target = FakeMember(id="2")
        result = fake.run_command(
            "kick", {"member": target},
            member=FakeMember(permissions={"kick_members"}))
        self.assertIn("Botに必要な権限がありません", result.notices[0])
        self.assertFalse(target.kicked)

    def test_guild_only_dm_gate(self):
        fake = load(
            """
command kick {
  description "kick"
  permission kick_members
  guild_only
  option member: member { description "m" required }
  kick member
}
"""
        )
        result = fake.run_command(
            "kick", {"member": FakeMember(id="2")},
            member=FakeMember(permissions={"kick_members"}), dm=True)
        self.assertEqual(
            result.notices, ["このコマンドはサーバー内だけで使えます。"])


class ModerationTest(unittest.TestCase):
    def test_timeout_ban_unban(self):
        fake = load(
            """
command punish {
  description "punish"
  permission moderate_members, ban_members
  guild_only
  option member: member { description "m" required }
  timeout member hours 2 reason "荒らし"
  ban member delete_days 1 reason "荒らし"
  unban member reason "反省"
  remove_timeout member
  reply "done"
}
"""
        )
        target = FakeMember(id="2")
        result = fake.run_command(
            "punish", {"member": target},
            member=FakeMember(
                permissions={"moderate_members", "ban_members"}))
        self.assertEqual(
            [a.kind for a in result.moderations],
            ["timeout", "ban", "unban", "remove_timeout"])
        self.assertFalse(target.banned)
        self.assertIsNone(target.timeout_minutes)

    def test_timeout_range_checked(self):
        with self.assertRaises(SabaError):
            check(
                """
command x {
  description "x"
  permission moderate_members
  guild_only
  option member: member { description "m" required }
  timeout member days 29
}
"""
            )

    def test_role_operations(self):
        fake = load(
            """
command roles {
  description "roles"
  permission manage_roles
  guild_only
  option member: member { description "m" required }
  option role: role { description "r" required }
  if member.has_role(role) {
    remove_role member role
  } else {
    add_role member role
  }
  let created = create_role("新しい役職", "#5865F2")
  reply "{created.name}"
}
"""
        )
        guild = FakeGuild()
        target = FakeMember(id="2")
        role = FakeRole(name="運営")
        admin = FakeMember(permissions={"manage_roles"})
        result = fake.run_command(
            "roles", {"member": target, "role": role},
            member=admin, guild=guild)
        self.assertEqual(result.replies, ["新しい役職"])
        self.assertEqual(target.roles, [role])
        self.assertEqual(guild.roles[-1].name, "新しい役職")
        self.assertEqual(guild.roles[-1].color, "#5865F2")

    def test_channel_operations(self):
        fake = load(
            """
command channels {
  description "channels"
  permission manage_channels
  guild_only
  let created = create_channel("雑談2")
  rename_channel created "雑談3" reason "整理"
  set_topic created "話題"
  send created "hello"
  reply "{created.name} {created.topic}"
}
"""
        )
        guild = FakeGuild()
        result = fake.run_command(
            "channels", {},
            member=FakeMember(permissions={"manage_channels"}),
            guild=guild)
        self.assertEqual(result.replies, ["雑談3 話題"])
        self.assertEqual(result.sends, ["hello"])
        self.assertEqual(guild.channels[-1].name, "雑談3")

    def test_message_operations_and_dm(self):
        fake = load(
            """
on message {
  permission manage_messages
  guild_only
  if message.content contains "pin" {
    pin message
    add_reaction message "👍"
  }
  if message.content contains "dm" {
    send_dm member "秘密の連絡"
  }
}
"""
        )
        message = FakeMessage(content="pin please")
        # 💡 dispatch_message は内部で別メッセージを作るため結果で確認する
        result = fake.dispatch_message("pin please")
        self.assertEqual(
            [a.kind for a in result.moderations],
            ["pin", "add_reaction"])
        result = fake.dispatch_message("dm please")
        self.assertEqual(
            [a.text for a in result.actions if a.kind == "send_dm"],
            ["秘密の連絡"])
        self.assertFalse(message.pinned)

    def test_find_helpers_and_none(self):
        fake = load(
            """
command find {
  description "find"
  guild_only
  let found = find_channel(guild, "ない部屋")
  if found == none {
    reply "ありません"
  } else {
    reply found.name
  }
}
"""
        )
        self.assertEqual(fake.run_command("find").replies, ["ありません"])

    def test_create_requires_permission(self):
        with self.assertRaises(SabaError) as ctx:
            check(
                """
command x {
  description "x"
  guild_only
  let created = create_channel("x")
  reply created.name
}
"""
            )
        self.assertIn("permission manage_channels", str(ctx.exception))

    def test_wrong_action_argument_type(self):
        with self.assertRaises(SabaError):
            check(
                """
command x {
  description "x"
  permission kick_members
  guild_only
  kick "文字列"
}
"""
            )


class SampleAndCliTest(unittest.TestCase):
    def test_moderation_sample(self):
        fake = FakeDiscord.from_file(ROOT / "examples" / "moderation.saba")
        guild = FakeGuild(
            channels=[FakeChannel(name="ようこそ")],
            roles=[FakeRole(name="member")])
        result = fake.dispatch_member_join(FakeMember(name="new"), guild)
        self.assertEqual(len(result.sends), 1)
        admin = FakeMember(permissions={"moderate_members"})
        target = FakeMember(id="2", name="bad")
        result = fake.run_command(
            "timeout", {"member": target, "minutes": 30},
            member=admin, guild=guild)
        self.assertEqual(target.timeout_minutes, 30)
        self.assertIn("30 分", result.replies[0])

    def test_cli_dry_run_event(self):
        out = io.StringIO()
        with redirect_stdout(out), redirect_stderr(io.StringIO()):
            code = main([
                "run", "--dry-run",
                str(ROOT / "examples" / "moderation.saba"),
                "--event", "member_join",
            ])
        self.assertEqual(code, 0)
        self.assertIn("[member_join:send]", out.getvalue())
        self.assertIn("[member_join:add_role]", out.getvalue())

    def test_cli_dry_run_moderation_command(self):
        out = io.StringIO()
        with redirect_stdout(out), redirect_stderr(io.StringIO()):
            code = main([
                "run", "--dry-run",
                str(ROOT / "examples" / "moderation.saba"),
                "--command", "timeout",
                "--option", "member=bad", "--option", "minutes=10",
            ])
        self.assertEqual(code, 0)
        self.assertIn("[command:timeout]", out.getvalue())


if __name__ == "__main__":
    unittest.main()
