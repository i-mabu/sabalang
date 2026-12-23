# 📌 第15段階（Bot権限だけの宣言・環境変数・オーナー確認）のテスト
"""bot_permission / env / bot_owner_only の検証（#8）。"""

import os
import unittest
from pathlib import Path
from unittest import mock

from sabalang import (
    FakeDiscord,
    FakeGuild,
    FakeMember,
    FakeRole,
    SabaError,
    parse_source,
)
from sabalang.checker import check_program
from sabalang.ops import run_doctor

ROOT = Path(__file__).resolve().parent.parent

OWNER_ID = "100000000000000001"
OTHER_ID = "100000000000000002"

BASE = '''
bot "testbot" {
  intents guilds, guild_members, guild_messages, message_content, direct_messages
  prefix "!"
  owner_env "SABA_OWNER_ID"
  env {
    allow "ALLOWED_GUILD_IDS", "NOTIFY_CHANNEL_ID", "SITE_API_URL"
  }
}
'''

BUY = '''
command buy {
  description "ロールを買う"
  bot_permission manage_roles
  guild_only
  option role: role {
    description "ロール"
    required
  }
  add_role author role
  reply ephemeral "付けました"
}
'''


def make(source: str, environ: dict | None = None) -> FakeDiscord:
    return FakeDiscord.from_source(BASE + source, environ=environ)


def check_error(source: str, base: str = BASE) -> str:
    try:
        check_program(parse_source(base + source))
    except SabaError as exc:
        return exc.format()
    raise AssertionError("検査エラーになりませんでした")


class BotPermissionTest(unittest.TestCase):
    # 📌 実行者に権限が無くてもBot側の権限で実行できる
    def test_actor_needs_no_permission(self) -> None:
        fake = make(BUY)
        member = FakeMember(permissions=set())
        result = fake.run_command(
            "buy", {"role": FakeRole(name="member")}, member=member)
        self.assertEqual(result.replies, ["付けました"])
        self.assertEqual(
            [a.kind for a in result.moderations], ["add_role"])

    # 📌 Bot側に権限が無ければ止まる
    def test_bot_permission_gate(self) -> None:
        fake = make(BUY)
        fake.bot_permissions = {"send_messages"}
        result = fake.run_command(
            "buy", {"role": FakeRole(name="member")},
            member=FakeMember(permissions={"manage_roles"}))
        self.assertIn("Botに必要な権限がありません", result.notices[0])
        self.assertEqual(result.moderations, [])

    # 📌 permission は従来どおり実行者にも要求する
    def test_permission_still_requires_actor(self) -> None:
        fake = make('''
command give {
  description "ロールを付ける"
  permission manage_roles
  guild_only
  option role: role {
    description "ロール"
    required
  }
  add_role author role
  reply ephemeral "付けました"
}
''')
        result = fake.run_command(
            "give", {"role": FakeRole(name="member")},
            member=FakeMember(permissions=set()))
        self.assertEqual(
            result.notices, ["このコマンドを使う権限がありません。"])

    # 📌 無宣言の危険な操作は従来どおり検査エラー
    def test_undeclared_action_is_error(self) -> None:
        message = check_error('''
command buy {
  description "買う"
  guild_only
  option role: role {
    description "ロール"
    required
  }
  add_role author role
  reply "x"
}
''')
        self.assertIn("permission manage_roles", message)
        self.assertIn("bot_permission manage_roles", message)

    # 📌 ボタンハンドラでもBot側だけで判定する
    def test_button_handler_bot_permission(self) -> None:
        fake = make('''
command panel {
  description "パネル"
  reply {
    content "押してください"
    buttons {
      button join "参加" style primary persistent
    }
  }
}
on button join {
  bot_permission manage_roles
  guild_only
  let role = guild.role("member")
  if role exists {
    add_role author role
  }
  reply ephemeral "参加しました"
}
''')
        guild = FakeGuild(roles=[FakeRole(name="member")])
        member = FakeMember(permissions=set())
        result = fake.dispatch_button(
            "join", member=member, guild=guild)
        self.assertEqual(result.replies, ["参加しました"])
        fake.bot_permissions = set()
        result = fake.dispatch_button(
            "join", member=FakeMember(id=OTHER_ID), guild=guild)
        self.assertIn("Botに必要な権限がありません", result.notices[0])

    # 📌 グループの bot_permission / bot_owner_only は配下へ伝わる
    def test_group_inheritance(self) -> None:
        fake = make('''
command_group shop {
  description "店"
  bot_permission manage_roles
  guild_only
  command buy {
    description "買う"
    option role: role {
      description "ロール"
      required
    }
    add_role author role
    reply ephemeral "付けました"
  }
}
''', environ={"SABA_OWNER_ID": OWNER_ID})
        result = fake.run_command(
            "shop buy", {"role": FakeRole(name="member")},
            member=FakeMember(permissions=set()))
        self.assertEqual(result.replies, ["付けました"])
        fake.bot_permissions = set()
        result = fake.run_command(
            "shop buy", {"role": FakeRole(name="member")},
            member=FakeMember(permissions=set()))
        self.assertIn("Botに必要な権限がありません", result.notices[0])

    # 📌 関数への伝播は宣言の種類ごとに判定する
    def test_function_propagation(self) -> None:
        body = '''
fn grant(target: member, role: role) {
  bot_permission manage_roles
  guild_only
  add_role target role
}
command buy {
  description "買う"
  %s
  guild_only
  option role: role {
    description "ロール"
    required
  }
  grant(author, role)
  reply ephemeral "付けました"
}
'''
        for declaration in ("bot_permission manage_roles",
                            "permission manage_roles"):
            fake = make(body % declaration)
            result = fake.run_command(
                "buy", {"role": FakeRole(name="member")},
                member=FakeMember(permissions={"manage_roles"}))
            self.assertEqual(result.replies, ["付けました"])
        message = check_error(body % "")
        self.assertIn("bot_permission manage_roles", message)

    # 📌 permission の関数は bot_permission だけでは呼べない
    def test_function_permission_not_covered_by_bot(self) -> None:
        message = check_error('''
fn grant(target: member, role: role) {
  permission manage_roles
  guild_only
  add_role target role
}
command buy {
  description "買う"
  bot_permission manage_roles
  guild_only
  option role: role {
    description "ロール"
    required
  }
  grant(author, role)
  reply "x"
}
''')
        self.assertIn("permission manage_roles", message)

    # 📌 administrator 付与は bot_permission では代替できない
    def test_administrator_grant_needs_actor_permission(self) -> None:
        message = check_error('''
command make_admin {
  description "管理者ロールを作る"
  bot_permission administrator, manage_roles
  guild_only
  let role = create_role("管理者", "#FF0000",
    {permissions: ["administrator"]})
  reply ephemeral "作りました"
}
''')
        self.assertIn("permission administrator", message)

    # 📌 schedule / reminder でもBot側の権限で判定する
    def test_schedule_bot_permission(self) -> None:
        fake = make('''
schedule cleanup {
  bot_permission manage_messages
  every 1 hours
  log "掃除"
}
''')
        self.assertEqual(fake.dispatch_schedule("cleanup").logs, ["掃除"])
        fake.bot_permissions = set()
        result = fake.dispatch_schedule("cleanup")
        self.assertIn("Botに必要な権限がありません", result.notices[0])
        self.assertEqual(result.logs, [])


class EnvTest(unittest.TestCase):
    # 📌 許可した名前だけ読める（未設定時は既定値）
    def test_env_read_and_default(self) -> None:
        fake = make('''
command show {
  description "設定を見る"
  let value = env("NOTIFY_CHANNEL_ID", "未設定")
  reply ephemeral "{value}"
}
''', environ={"NOTIFY_CHANNEL_ID": "200000000000000009"})
        self.assertEqual(
            fake.run_command("show").replies, ["200000000000000009"])
        fake.environ = {}
        self.assertEqual(fake.run_command("show").replies, ["未設定"])

    # 📌 env_list はカンマ・空白区切りをリストにする
    def test_env_list(self) -> None:
        fake = make('''
command allowed {
  description "許可サーバーか"
  let allowed = env_list("ALLOWED_GUILD_IDS") contains guild.id
  reply ephemeral "{allowed}"
}
''', environ={
            "ALLOWED_GUILD_IDS":
                "300000000000000001, 300000000000000002"})
        self.assertEqual(fake.run_command("allowed").replies, ["true"])
        fake.environ = {"ALLOWED_GUILD_IDS": "300000000000000099"}
        self.assertEqual(fake.run_command("allowed").replies, ["false"])
        fake.environ = {}
        self.assertEqual(fake.run_command("allowed").replies, ["false"])

    # 📌 許可リストに無い名前は検査エラー
    def test_unlisted_env_is_error(self) -> None:
        message = check_error('''
command show {
  description "見る"
  let value = env("OTHER_SETTING")
  reply ephemeral "{value}"
}
''')
        self.assertIn("env allow", message)
        self.assertIn("OTHER_SETTING", message)

    # 📌 秘密情報らしい名前は許可リストへ書いても読めない
    def test_secret_env_names_rejected(self) -> None:
        for name in ("DISCORD_TOKEN", "MY_API_KEY", "APP_SECRET",
                     "DATABASE_URL", "SESSION_COOKIE"):
            base = f'''
bot "testbot" {{
  intents guilds
  env {{
    allow "{name}"
  }}
}}
'''
            message = check_error('''
command show {
  description "見る"
  reply ephemeral "x"
}
''', base=base)
            self.assertIn("秘密情報", message, name)

    # 📌 名前は固定文字列だけ（動的な名前は不可）
    def test_dynamic_env_name_is_error(self) -> None:
        message = check_error('''
command show {
  description "見る"
  let name = "NOTIFY_CHANNEL_ID"
  let value = env(name)
  reply ephemeral "{value}"
}
''')
        self.assertIn("固定文字列", message)

    # 📌 偽Discordは実環境を読まない
    def test_fake_does_not_read_real_environ(self) -> None:
        fake = make('''
command show {
  description "見る"
  let value = env("NOTIFY_CHANNEL_ID", "未設定")
  reply ephemeral "{value}"
}
''')
        with mock.patch.dict(
                os.environ, {"NOTIFY_CHANNEL_ID": "200000000000000009"}):
            self.assertEqual(
                fake.run_command("show").replies, ["未設定"])

    # 📌 検査を通っていない変更でも実行時に読めない
    def test_runtime_rejects_unlisted_env(self) -> None:
        fake = make('''
command show {
  description "見る"
  let value = env("NOTIFY_CHANNEL_ID", "未設定")
  reply ephemeral "{value}"
}
''', environ={"NOTIFY_CHANNEL_ID": "200000000000000009"})
        assert fake.program.bot is not None
        fake.program.bot.env_allow = []
        with self.assertRaises(SabaError):
            fake.run_command("show")


class BotOwnerTest(unittest.TestCase):
    OWNER_COMMAND = '''
command owner {
  description "オーナー専用"
  bot_owner_only
  reply ephemeral "オーナーです"
}
'''

    # 📌 owner_env の本人だけ実行できる
    def test_owner_env_gate(self) -> None:
        fake = make(self.OWNER_COMMAND,
                    environ={"SABA_OWNER_ID": OWNER_ID})
        self.assertEqual(
            fake.run_command(
                "owner", member=FakeMember(id=OWNER_ID)).replies,
            ["オーナーです"])
        result = fake.run_command(
            "owner", member=FakeMember(id=OTHER_ID))
        self.assertEqual(
            result.notices,
            ["この操作はBotのオーナーだけが使えます。"])

    # 📌 未設定時は誰もオーナーでない（安全側）
    def test_unset_owner_means_nobody(self) -> None:
        fake = make(self.OWNER_COMMAND)
        result = fake.run_command(
            "owner", member=FakeMember(id=OWNER_ID))
        self.assertEqual(
            result.notices,
            ["この操作はBotのオーナーだけが使えます。"])
        fake.environ = {"SABA_OWNER_ID": "not-an-id"}
        result = fake.run_command(
            "owner", member=FakeMember(id=OWNER_ID))
        self.assertEqual(
            result.notices,
            ["この操作はBotのオーナーだけが使えます。"])

    # 📌 owner_env はカンマ区切りで複数指定できる
    def test_owner_env_multiple(self) -> None:
        fake = make(self.OWNER_COMMAND, environ={
            "SABA_OWNER_ID": f"{OWNER_ID},{OTHER_ID}"})
        for user_id in (OWNER_ID, OTHER_ID):
            self.assertEqual(
                fake.run_command(
                    "owner", member=FakeMember(id=user_id)).replies,
                ["オーナーです"])

    # 📌 owner_id の直書きでも判定できる
    def test_owner_id_literal(self) -> None:
        base = f'''
bot "testbot" {{
  intents guilds
  owner_id "{OWNER_ID}"
}}
'''
        fake = FakeDiscord.from_source(base + self.OWNER_COMMAND)
        self.assertEqual(
            fake.run_command(
                "owner", member=FakeMember(id=OWNER_ID)).replies,
            ["オーナーです"])
        message = check_error(self.OWNER_COMMAND, base='''
bot "testbot" {
  intents guilds
  owner_id "abc"
}
''')
        self.assertIn("owner_id", message)

    # 📌 is_bot_owner はサーバーオーナーの is_owner と別物
    def test_is_bot_owner_distinct_from_guild_owner(self) -> None:
        fake = make('''
command check {
  description "確認"
  reply ephemeral "{is_bot_owner(author)} {is_owner(author)} {count(bot_owner_ids())}"
}
''', environ={"SABA_OWNER_ID": OWNER_ID})
        result = fake.run_command(
            "check", member=FakeMember(id=OWNER_ID))
        self.assertEqual(result.replies, ["true false 1"])
        result = fake.run_command(
            "check", member=FakeMember(id="100000000000000099"))
        self.assertEqual(result.replies, ["false true 1"])

    # 📌 プレフィックスコマンドとメッセージハンドラにも効く
    def test_prefix_and_message_handler(self) -> None:
        fake = make('''
prefix_command owner {
  description "オーナー専用"
  bot_owner_only
  reply "オーナーです"
}
on message {
  bot_owner_only
  if message.content == "秘密" {
    reply "オーナーの秘密"
  }
}
''', environ={"SABA_OWNER_ID": OWNER_ID})
        result = fake.dispatch_message(
            "!owner", author=FakeMember(id=OWNER_ID))
        self.assertIn("オーナーです", result.replies)
        result = fake.dispatch_message(
            "!owner", author=FakeMember(id=OTHER_ID))
        self.assertNotIn("オーナーです", result.replies)
        result = fake.dispatch_message(
            "秘密", author=FakeMember(id=OTHER_ID))
        self.assertNotIn("オーナーの秘密", result.replies)
        result = fake.dispatch_message(
            "秘密", author=FakeMember(id=OWNER_ID))
        self.assertIn("オーナーの秘密", result.replies)

    # 📌 実行者がいない場所へは書けない
    def test_owner_only_rejected_without_actor(self) -> None:
        message = check_error('''
schedule job {
  bot_owner_only
  every 1 hours
  log "x"
}
''')
        self.assertIn("bot_owner_only", message)
        message = check_error('''
on ready {
  bot_owner_only
  log "x"
}
''')
        self.assertIn("bot_owner_only", message)

    # 📌 オーナー未指定のまま使うと警告する
    def test_owner_not_configured_warning(self) -> None:
        result = check_program(parse_source('''
bot "testbot" {
  intents guilds
}
command owner {
  description "オーナー専用"
  bot_owner_only
  reply ephemeral "x"
}
'''))
        self.assertTrue(any(
            "owner_id" in warning for warning in result.warnings))

    # 📌 doctor は名前と設定有無だけ出し、値は出さない
    def test_doctor_hides_values(self) -> None:
        checks = run_doctor(
            str(ROOT / "examples" / "settings.saba"),
            env={"SABA_OWNER_ID": OWNER_ID,
                 "ALLOWED_GUILD_IDS": "300000000000000001"})
        text = "\n".join(
            f"{check.name} {check.status} {check.message}"
            for check in checks)
        self.assertIn("env ALLOWED_GUILD_IDS", text)
        self.assertIn("Botオーナー", text)
        self.assertNotIn(OWNER_ID, text)
        self.assertNotIn("300000000000000001", text)


if __name__ == "__main__":
    unittest.main()
