# 📌 サイレント送信（silent修飾）のテスト
"""通知なし送信の構文・検査・実行・IR・adapterの検証。"""

import unittest

from sabalang import FakeChannel, FakeDiscord, FakeGuild, FakeMember
from sabalang import SabaError, parse_source
from sabalang.checker import check_program
from sabalang.discord_adapter import _silent_kwargs
from sabalang.ir import compile_program
from sabalang.ir_vm import IrVm
from sabalang.lsp import completion_items
from sabalang.reference import search_reference

BASE = '''
bot "testbot" {
  intents guilds, guild_messages, message_content
}
'''


def make(source: str) -> FakeDiscord:
    return FakeDiscord.from_source(BASE + source)


def check_error(source: str) -> str:
    try:
        check_program(parse_source(BASE + source))
    except SabaError as exc:
        return exc.format()
    raise AssertionError("検査エラーになりませんでした")


class SilentParseTest(unittest.TestCase):
    # 💡 単文送信の後置修飾として読めること
    def test_trailing_silent_parses(self) -> None:
        program = parse_source(BASE + '''
command demo {
  description "通知なし"
  send channel "本文" silent
  reply "本文" silent allow_mention member
  reply "本文" allow_mentions everyone silent
}
''')
        body = program.commands[0].body
        self.assertTrue(body[0].options["silent"])
        self.assertTrue(body[1].options["silent"])
        self.assertIn("allow_targets", body[1].options)
        self.assertTrue(body[2].options["silent"])
        self.assertEqual(body[2].options["allow_mentions"], ["everyone"])

    # 💡 ブロック内の silent 行として読めること
    def test_block_silent_parses(self) -> None:
        program = parse_source(BASE + '''
command demo {
  description "通知なし"
  reply {
    content "本文"
    silent
  }
  reply {
    content "通常"
  }
}
''')
        body = program.commands[0].body
        self.assertTrue(body[0].payload.silent)
        # 💡 既定は通知あり（silentではない）
        self.assertFalse(body[1].payload.silent)

    # 💡 silent という名前の変数は従来どおり使えること
    def test_silent_as_variable_name_still_works(self) -> None:
        fake = make('''
command demo {
  description "変数名"
  let silent = "変数の値"
  reply silent
}
''')
        result = fake.run_command("demo", member=FakeMember())
        self.assertEqual(result.replies, ["変数の値"])
        self.assertFalse(result.actions[0].silent)


class SilentCheckTest(unittest.TestCase):
    # 💡 編集では silent を使えないこと（単文・ブロック両方）
    def test_edit_message_silent_is_error(self) -> None:
        self.assertIn("silent", check_error('''
on message {
  edit_message message "本文" silent
}
'''))
        self.assertIn("silent", check_error('''
on message {
  edit_message message {
    content "本文"
    silent
  }
}
'''))

    # 💡 update でも silent を使えないこと（単文・ブロック両方）
    def test_update_silent_is_error(self) -> None:
        self.assertIn("silent", check_error('''
command demo {
  description "部品"
  reply {
    content "選んでください"
    buttons {
      button go "進む"
    }
  }
}
on button go {
  update "本文" silent
}
'''))
        self.assertIn("silent", check_error('''
command demo {
  description "部品"
  reply {
    content "選んでください"
    buttons {
      button go "進む"
    }
  }
}
on button go {
  update {
    content "本文"
    silent
  }
}
'''))

    # 💡 送信以外の操作に silent は書けないこと
    def test_non_send_silent_is_error(self) -> None:
        self.assertIn("silent", check_error('''
command demo {
  description "追放"
  permission kick_members
  guild_only
  kick member silent
}
'''))

    # 💡 silent だけの空ブロックは従来どおり空として弾くこと
    def test_silent_only_block_is_empty_error(self) -> None:
        self.assertIn("空", check_error('''
command demo {
  description "空"
  reply {
    silent
  }
}
'''))


class SilentFakeTest(unittest.TestCase):
    # 💡 fake実行で silent がアクションとpayloadへ記録されること
    def test_fake_records_silent(self) -> None:
        fake = make('''
command demo {
  description "通知なし"
  send channel "お知らせ" silent
  reply "{member.mention} さん" silent allow_mention member
  reply {
    content "ブロック"
    silent
  }
  reply "通常"
}
''')
        result = fake.run_command("demo", member=FakeMember())
        self.assertEqual(
            [action.silent for action in result.actions],
            [True, True, True, False])
        self.assertEqual(
            [action.payload["silent"] for action in result.actions],
            [True, True, True, False])
        # 💡 偽Discord側の記録にも残ること
        self.assertEqual(
            [action.silent for action in fake.adapter.actions],
            [True, True, True, False])
        # 💡 送信された偽メッセージにも残ること
        self.assertTrue(result.actions[0].target.silent)
        self.assertFalse(result.actions[3].target.silent)

    # 💡 followup と ephemeral の併用でも効くこと
    def test_followup_and_ephemeral_silent(self) -> None:
        fake = make('''
command demo {
  description "追加送信"
  defer
  followup "追加" silent
  followup ephemeral "本人だけ" silent
}
''')
        result = fake.run_command("demo", member=FakeMember())
        followups = [a for a in result.actions if a.kind == "followup"]
        self.assertEqual([a.silent for a in followups], [True, True])
        self.assertTrue(followups[1].ephemeral)

    # 💡 send_dm でも効くこと
    def test_send_dm_silent(self) -> None:
        fake = make('''
command demo {
  description "DM"
  send_dm member "連絡" silent
  reply "送りました"
}
''')
        result = fake.run_command("demo", member=FakeMember())
        self.assertEqual(result.actions[0].kind, "send_dm")
        self.assertTrue(result.actions[0].silent)
        self.assertTrue(result.actions[0].payload["silent"])
        self.assertFalse(result.actions[1].silent)

    # 💡 send_webhook でも効くこと（username の前後どちらでも）
    def test_send_webhook_silent(self) -> None:
        fake = make('''
command demo {
  description "Webhook"
  permission manage_webhooks
  guild_only
  let webhook = create_webhook(channel, "お知らせ")
  send_webhook webhook "前" silent username "運営"
  send_webhook webhook "後" username "運営" silent
  reply ephemeral "送りました"
}
''')
        person = FakeMember(permissions={"manage_webhooks"})
        guild = FakeGuild(channels=[
            FakeChannel(id="200000000000000001", name="general")])
        result = fake.run_command("demo", member=person, guild=guild)
        hooks = [a for a in result.actions if a.kind == "send_webhook"]
        self.assertEqual([a.silent for a in hooks], [True, True])
        self.assertEqual(
            [a.payload["silent"] for a in hooks], [True, True])


class SilentIrTest(unittest.TestCase):
    # 💡 IRのpayloadへ silent が入ること（単文・ブロック・既定）
    def test_ir_payload_silent(self) -> None:
        program = parse_source(BASE + '''
command demo {
  description "通知なし"
  reply "単文" silent
  reply {
    content "ブロック"
    silent
  }
  reply "通常" allow_mentions everyone
}
''')
        check_program(program)
        ir = compile_program(program)
        body = ir["commands"][0]["body"]
        self.assertTrue(body[0]["payload"]["silent"])
        self.assertTrue(body[1]["payload"]["silent"])
        self.assertFalse(body[2]["payload"]["silent"])

    # 💡 IR VMのpayload評価結果へ silent が入ること
    def test_ir_vm_payload_silent(self) -> None:
        program = parse_source(BASE + '''
command demo {
  description "通知なし"
  reply "単文" silent
  reply "通常" allow_mentions everyone
}
''')
        check_program(program)
        vm = IrVm(compile_program(program))
        vm.run_command("demo", {}, {"member": {"mention": "@テスト"}})
        self.assertTrue(vm.actions[0]["payload"]["silent"])
        self.assertFalse(vm.actions[1]["payload"]["silent"])


class SilentAdapterTest(unittest.TestCase):
    # 💡 payload_kwargsへ渡す silent が明示時だけ付くこと
    def test_silent_kwargs(self) -> None:
        self.assertEqual(
            _silent_kwargs({"silent": True}), {"silent": True})
        self.assertEqual(_silent_kwargs({"silent": False}), {})
        self.assertEqual(_silent_kwargs({}), {})

    # 💡 リファレンスと補完候補に silent が出ること
    def test_reference_and_completion(self) -> None:
        entries = search_reference("silent")
        self.assertTrue(entries)
        self.assertEqual(entries[0].name, "silent")
        labels = [item["label"] for item in completion_items("sil")]
        self.assertIn("silent", labels)


if __name__ == "__main__":
    unittest.main()
