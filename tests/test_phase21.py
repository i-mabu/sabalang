# 🧪 第21段階（残件対応）のテスト
"""永続部品分割・連打ロック・録音削除・種別判定・展開爆弾の検証。"""

import struct
import unittest
import zlib

from sabalang import FakeChannel, FakeDiscord, FakeGuild, FakeMember, SabaError
from sabalang.commands import PERMISSION_NAMES
from sabalang.parser import parse_source
from sabalang.checker import check_program
from sabalang.discord_adapter import (
    ComponentLock,
    split_persistent_components,
)
from sabalang.media import decode_png, make_image_bytes

def _member(voice=None):
    return FakeMember(permissions=set(PERMISSION_NAMES),
                      voice_channel=voice)


def _guild_with_voice():
    voice = FakeChannel(
        id="200000000000000003", name="vc", type="voice")
    guild = FakeGuild(channels=[FakeChannel(name="general"), voice])
    voice.guild = guild
    return guild, voice


BASE = """
bot "testbot" {
  intents guilds, guild_messages, message_content, guild_voice_states
  voice_recording enabled
}
"""


class PersistentSplitTest(unittest.TestCase):
    # 🧪 容量分割
    def test_buttons_split_by_rows(self) -> None:
        components = [{"kind": "button", "id": str(i)}
                      for i in range(30)]
        groups = split_persistent_components(components)
        self.assertEqual([len(g) for g in groups], [25, 5])

    def test_selects_occupy_rows(self) -> None:
        components = [{"kind": "select", "id": str(i)}
                      for i in range(7)]
        groups = split_persistent_components(components)
        self.assertEqual([len(g) for g in groups], [5, 2])

    def test_mixed_components(self) -> None:
        components = (
            [{"kind": "button", "id": f"b{i}"} for i in range(6)]
            + [{"kind": "select", "id": "s"}]
            + [{"kind": "button", "id": f"c{i}"} for i in range(20)])
        groups = split_persistent_components(components)
        self.assertEqual(
            sum(len(g) for g in groups), len(components))
        for group in groups:
            rows = 0
            run = 0
            for component in group:
                if component["kind"] == "select":
                    rows += 1
                    run = 0
                else:
                    rows += 1 if run % 5 == 0 else 0
                    run += 1
            self.assertLessEqual(rows, 5)


class ComponentLockTest(unittest.TestCase):
    # 🧪 連打ロック
    def test_same_press_locked_until_release(self) -> None:
        lock = ComponentLock()
        self.assertTrue(lock.acquire("button", "yes", "1", "2"))
        self.assertFalse(lock.acquire("button", "yes", "1", "2"))
        # 💡 別の人・別のメッセージは通る
        self.assertTrue(lock.acquire("button", "yes", "1", "3"))
        self.assertTrue(lock.acquire("button", "yes", "9", "2"))
        lock.release("button", "yes", "1", "2")
        self.assertTrue(lock.acquire("button", "yes", "1", "2"))


class DeleteRecordingTest(unittest.TestCase):
    # 🧪 録音ファイル削除
    def test_delete_recording_in_fake(self) -> None:
        source = BASE + """
on recording_end {
  let deleted = delete_recording(recording)
  log "削除: {deleted} {recording.deleted}"
}
command rec {
  description "録音します"
  permission connect
  guild_only
  join_voice author.voice_channel listen
  start_recording consent_notice "録音します" max_seconds 10 keep_recording
  stop_recording
}
"""
        fake = FakeDiscord.from_source(source)
        guild, voice = _guild_with_voice()
        fake.run_command(
            "rec", member=_member(voice), guild=guild)
        finished = fake.finish_recording(guild)
        self.assertTrue(any(
            action.kind == "delete_recording"
            for action in finished.actions))
        self.assertTrue(any(
            "削除: true true" in action.text
            for action in finished.actions))

    def test_delete_recording_path_restricted(self) -> None:
        source = BASE + """
command clean {
  description "消します"
  permission connect
  guild_only
  let deleted = delete_recording("audio/keep.wav")
  reply "{deleted}"
}
"""
        fake = FakeDiscord.from_source(source)
        guild, voice = _guild_with_voice()
        with self.assertRaises(SabaError):
            fake.run_command(
                "clean", member=_member(voice), guild=guild)

    def test_delete_recording_requires_opt_in(self) -> None:
        source = """
bot "testbot" {
  intents guilds
}
command clean {
  description "消します"
  let deleted = delete_recording("recordings/a.wav")
  reply "{deleted}"
}
"""
        with self.assertRaises(SabaError):
            check_program(parse_source(source, "x.saba"))


class ChannelKindTest(unittest.TestCase):
    # 🧪 チャンネル種別不一致の事前判定
    def test_send_to_voice_channel_rejected(self) -> None:
        source = BASE + """
command bad {
  description "誤送信"
  permission connect
  guild_only
  send author.voice_channel "こんにちは"
}
"""
        fake = FakeDiscord.from_source(source)
        guild, voice = _guild_with_voice()
        with self.assertRaises(SabaError) as caught:
            fake.run_command(
                "bad", member=_member(voice), guild=guild)
        self.assertIn("send", str(caught.exception))

    def test_set_topic_on_voice_rejected(self) -> None:
        source = BASE + """
command bad {
  description "誤操作"
  permission manage_channels
  guild_only
  set_topic author.voice_channel "話題"
}
"""
        fake = FakeDiscord.from_source(source)
        guild, voice = _guild_with_voice()
        with self.assertRaises(SabaError):
            fake.run_command(
                "bad", member=_member(voice), guild=guild)


class DecompressionBombTest(unittest.TestCase):
    # 🧪 PNG展開爆弾
    def test_oversized_idat_rejected(self) -> None:
        data = bytearray(make_image_bytes(16, 16))
        # 💡 IDATを巨大に展開される内容へ差し替える
        pos = 8
        chunks = []
        while pos + 8 <= len(data):
            length = struct.unpack(">I", data[pos:pos + 4])[0]
            kind = bytes(data[pos + 4:pos + 8])
            body = bytes(data[pos + 8:pos + 8 + length])
            chunks.append((kind, body))
            pos += 12 + length
        bomb = zlib.compress(b"\x00" * 5_000_000)
        rebuilt = bytearray(b"\x89PNG\r\n\x1a\n")
        for kind, body in chunks:
            if kind == b"IDAT":
                body = bomb
            rebuilt += struct.pack(">I", len(body)) + kind + body
            rebuilt += struct.pack(
                ">I", zlib.crc32(kind + body) & 0xFFFFFFFF)
        with self.assertRaises(SabaError):
            decode_png(bytes(rebuilt))


if __name__ == "__main__":
    unittest.main()
