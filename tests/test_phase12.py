# 📌 第12段階（添付・メディア、リアクション、VC・録音、権限）のテスト
"""添付送信、画像処理、リアクション一覧、録音、権限チェックの検証。"""

import tempfile
import unittest
from pathlib import Path

from sabalang import (
    FakeAttachment,
    FakeChannel,
    FakeDiscord,
    FakeEmoji,
    FakeGuild,
    FakeMember,
    FakeRole,
    FakeSticker,
    SabaError,
    parse_source,
)
from sabalang.checker import check_program
from sabalang.commands import PERMISSION_NAMES
from sabalang.media import decode_png, make_image_bytes
from sabalang.ops import run_doctor, run_tests
from sabalang.stt import SpeechToText

ROOT = Path(__file__).resolve().parent.parent

BASE = '''
bot "testbot" {
  intents guilds, guild_members, guild_messages, message_content, guild_reactions, guild_emojis_and_stickers, guild_voice_states
  voice_recording enabled
}
'''

NO_RECORDING = '''
bot "testbot" {
  intents guilds, guild_messages, message_content, guild_voice_states
}
'''


def make(source: str, base: str = BASE) -> FakeDiscord:
    return FakeDiscord.from_source(base + source)


def check_error(source: str, base: str = BASE) -> str:
    try:
        check_program(parse_source(base + source))
    except SabaError as exc:
        return exc.format()
    raise AssertionError("検査エラーになりませんでした")


def member(**kwargs) -> FakeMember:
    kwargs.setdefault("permissions", set(PERMISSION_NAMES))
    return FakeMember(**kwargs)


def guild_with_voice() -> tuple[FakeGuild, FakeChannel]:
    voice = FakeChannel(
        id="200000000000000003", name="vc", type="voice")
    guild = FakeGuild(channels=[FakeChannel(name="general"), voice])
    voice.guild = guild
    return guild, voice


class AttachmentSendTest(unittest.TestCase):
    def test_attach_sticker_video_gif(self) -> None:
        fake = make('''
command demo {
  description "添付"
  permission attach_files, embed_links, use_external_stickers
  guild_only
  reply {
    content "添付です"
    attach "assets/cat.png"
    attach spoiler_file("assets/secret.png")
    sticker "saba"
    video "https://example.com/movie.mp4"
    gif "https://example.com/cat.gif"
  }
}
''')
        guild = FakeGuild(stickers=[FakeSticker(name="saba")])
        result = fake.run_command(
            "demo", member=member(), guild=guild)
        self.assertEqual(
            [item["filename"] for item in result.attachments],
            ["cat.png", "SPOILER_secret.png"])
        self.assertEqual(
            [item.name for item in result.stickers], ["saba"])
        self.assertIn("https://example.com/movie.mp4", result.replies[0])
        sent = fake.messages()[-1]
        self.assertEqual(sent.attachment_count, 2)
        self.assertEqual(sent.sticker_count, 1)
        self.assertTrue(sent.attachments[1].spoiler)

    def test_attach_requires_permission(self) -> None:
        message = check_error('''
command demo {
  description "添付"
  guild_only
  reply "hi" attach "assets/cat.png"
}
''')
        self.assertIn("attach_files", message)

    def test_attach_rejects_unsafe_paths(self) -> None:
        for path in ("../secret.png", "/tmp/cat.png",
                     "https://example.com/cat.png", "assets/run.exe"):
            message = check_error(f'''
command demo {{
  description "添付"
  permission attach_files
  guild_only
  reply "hi" attach "{path}"
}}
''')
            self.assertTrue(message, path)

    def test_media_url_rules(self) -> None:
        message = check_error('''
command demo {
  description "動画"
  permission embed_links
  guild_only
  reply "hi" video "http://example.com/movie.mp4"
}
''')
        self.assertIn("https://", message)
        message = check_error('''
command demo {
  description "動画"
  permission embed_links
  guild_only
  reply "hi" gif "https://example.com/cat.png"
}
''')
        self.assertIn("gif", message)

    def test_edit_clear_attachments(self) -> None:
        fake = make('''
command demo {
  description "編集"
  permission attach_files, manage_messages, read_message_history
  guild_only
  send channel "対象" attach "assets/cat.png"
  let messages = fetch_messages(channel, 1)
  edit_message messages[0] {
    content "差し替え"
    clear_attachments
  }
  reply "done"
}
''')
        result = fake.run_command(
            "demo", member=member(), guild=FakeGuild())
        self.assertEqual(result.replies, ["done"])
        self.assertEqual(fake.messages()[0].attachment_count, 0)

    def test_webhook_sticker_rejected(self) -> None:
        message = check_error('''
command demo {
  description "Webhook"
  permission manage_webhooks, use_external_stickers
  guild_only
  let webhook = create_webhook(channel, "お知らせ")
  send_webhook webhook "hi" sticker "saba"
  reply "hi"
}
''')
        self.assertIn("sticker", message)


class AttachmentReceiveTest(unittest.TestCase):
    def test_download_and_resend(self) -> None:
        fake = make('''
command demo {
  description "受け取り"
  permission attach_files
  guild_only
  option file: attachment {
    description "画像"
    required
    extensions png
  }
  let saved = download_attachment(file, "downloads/in.png", {overwrite: true})
  reply "保存 {saved.filename} {file.extension} {file.is_image}" attach saved
}
''')
        result = fake.run_command(
            "demo", {"file": FakeAttachment(filename="in.png")},
            member=member(), guild=FakeGuild())
        self.assertEqual(result.replies, ["保存 in.png png true"])
        self.assertIsNotNone(fake.file_bytes("downloads/in.png"))

    def test_download_size_limit(self) -> None:
        fake = make('''
command demo {
  description "受け取り"
  permission attach_files
  guild_only
  option file: attachment {
    description "画像"
    required
  }
  let saved = download_attachment(file, "downloads/in.png", {max_size: 10, overwrite: true})
  reply "保存"
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command(
                "demo",
                {"file": FakeAttachment(
                    filename="in.png", size=100,
                    data=make_image_bytes(64, 64))},
                member=member(), guild=FakeGuild())
        self.assertIn("大きすぎます", caught.exception.format())

    def test_message_attachments(self) -> None:
        fake = make('''
on message {
  let file = first_attachment(message)
  if file exists {
    reply "{file.filename} {message.attachment_count}"
  }
}
''')
        result = fake.dispatch_message(
            "添付", author=member(), guild=FakeGuild(),
            attachments=[FakeAttachment(filename="a.png")])
        self.assertEqual(result.replies, ["a.png 1"])


class ImageTest(unittest.TestCase):
    def test_make_process_overlay_info(self) -> None:
        fake = make('''
command demo {
  description "画像"
  permission attach_files
  guild_only
  let card = make_image("generated/card.png", {width: 320, height: 180, text: "hi", overwrite: true})
  let small = process_image(card, "generated/small.png", {width: 160, grayscale: true, overwrite: true})
  let framed = overlay_image(small, "assets/frame.png", "generated/framed.png", {width: 160, height: 90, overwrite: true})
  let info = image_info(framed)
  reply "{info.width}x{info.height} {info.format}" attach framed
}
''')
        result = fake.run_command(
            "demo", member=member(), guild=FakeGuild())
        self.assertEqual(result.replies, ["160x90 png"])
        data = fake.file_bytes("generated/framed.png")
        self.assertIsNotNone(data)
        width, height, _ = decode_png(data or b"")
        self.assertEqual((width, height), (160, 90))

    def test_png_stdlib_roundtrip(self) -> None:
        data = make_image_bytes(64, 48, text="saba")
        width, height, pixels = decode_png(data)
        self.assertEqual((width, height), (64, 48))
        self.assertEqual(len(pixels), 64 * 48)

    def test_image_path_safety(self) -> None:
        message = check_error('''
command demo {
  description "画像"
  permission attach_files
  guild_only
  let card = make_image("../card.png")
  reply "hi"
}
''')
        self.assertIn("Botフォルダ", message)


class ReactionTest(unittest.TestCase):
    def test_reaction_users_and_clear(self) -> None:
        fake = make('''
command demo {
  description "リアクション"
  permission read_message_history, manage_messages
  guild_only
  send channel "対象"
  let messages = fetch_messages(channel, 1)
  let target = messages[0]
  add_reaction target "👍"
  let users = reaction_users(target, "👍", 100)
  remove_user_reaction target "👍" author
  reply "{count(users)} {users[0].name}"
}
''')
        result = fake.run_command(
            "demo", member=member(), guild=FakeGuild())
        self.assertEqual(result.replies, ["1 sabalang"])

    def test_custom_emoji(self) -> None:
        fake = make('''
command demo {
  description "絵文字"
  permission read_message_history, manage_messages
  guild_only
  let my_emoji = guild_emoji("saba")
  let mention = emoji_mention("saba")
  send channel "対象"
  let messages = fetch_messages(channel, 1)
  add_reaction messages[0] my_emoji
  reply "{mention} {my_emoji.name}"
}
''')
        guild = FakeGuild(emojis=[FakeEmoji(name="saba")])
        result = fake.run_command(
            "demo", member=member(), guild=guild)
        self.assertIn("<:saba:", result.replies[0])
        self.assertIn("saba", result.replies[0])
        sent = fake.messages(guild.channels[0])[0]
        self.assertTrue(sent.reactions[0].startswith("<:saba:"))

    def test_reaction_users_permission(self) -> None:
        message = check_error('''
command demo {
  description "リアクション"
  guild_only
  let users = reaction_users(message, "👍")
  reply "hi"
}
''')
        self.assertIn("read_message_history", message)

    def test_dispatch_reaction_records_users(self) -> None:
        fake = make('''
on reaction_add {
  permission read_message_history
  guild_only
  let users = reaction_users(message, reaction.emoji)
  log "{reaction.emoji_name} {reaction.count} {count(users)}"
}
''')
        result = fake.dispatch_reaction_add(
            "👍", member=member(), guild=FakeGuild())
        self.assertEqual(
            [action.text for action in result.actions if action.kind == "log"], ["👍 1 1"])


class VoiceMemberTest(unittest.TestCase):
    def test_mute_deafen_move_disconnect(self) -> None:
        fake = make('''
command demo {
  description "VC管理"
  permission mute_members, deafen_members, move_members
  guild_only
  option member: member {
    description "対象"
    required
  }
  mute_member member reason "テスト"
  deafen_member member
  move_member member author.voice_channel
  reply "{member.voice_mute} {member.voice_deaf}"
}
''')
        guild, voice = guild_with_voice()
        target = FakeMember(id="100000000000000002", name="target")
        author = member(voice_channel=voice)
        result = fake.run_command(
            "demo", {"member": target}, member=author, guild=guild)
        self.assertEqual(result.replies, ["true true"])
        self.assertIs(target.voice_channel, voice)

    def test_voice_member_permission(self) -> None:
        message = check_error('''
command demo {
  description "VC管理"
  guild_only
  option member: member {
    description "対象"
    required
  }
  disconnect_member member
  reply "hi"
}
''')
        self.assertIn("move_members", message)


class RecordingTest(unittest.TestCase):
    def test_recording_flow_and_events(self) -> None:
        fake = make('''
command demo {
  description "録音"
  permission connect, speak
  guild_only
  join_voice author.voice_channel listen
  start_recording consent_notice "録音を開始します" max_seconds 30 language "ja" transcribe
  stop_recording
  leave_voice
  reply "done {voice.recording}"
}
on recording_end {
  log "end {recording.filename} {recording.deleted}"
}
on transcription {
  log "text {transcript.text}"
}
''')
        guild, voice = guild_with_voice()
        result = fake.run_command(
            "demo", member=member(voice_channel=voice), guild=guild)
        self.assertEqual(result.replies, ["done false"])
        kinds = [action.kind for action in result.actions]
        self.assertLess(
            kinds.index("send"), kinds.index("start_recording"))
        finished = fake.finish_recording(guild)
        texts = [action.text for action in finished.actions]
        self.assertTrue(any("recording-1.wav" in t for t in texts))
        self.assertTrue(any("文字起こし" in t for t in texts))

    def test_recording_requires_opt_in(self) -> None:
        message = check_error('''
command demo {
  description "録音"
  permission connect
  guild_only
  join_voice author.voice_channel listen
  reply "hi"
}
''', base=NO_RECORDING)
        self.assertIn("voice_recording enabled", message)

    def test_recording_requires_notice(self) -> None:
        message = check_error('''
command demo {
  description "録音"
  permission connect
  guild_only
  join_voice author.voice_channel listen
  start_recording max_seconds 30
  reply "hi"
}
''')
        self.assertIn("consent_notice", message)

    def test_transcribe_file_fake(self) -> None:
        fake = make('''
command demo {
  description "文字起こし"
  permission connect
  guild_only
  let transcript = transcribe_file("recordings/a.wav", {language: "ja"})
  reply "{transcript.language} {transcript.text}"
}
''')
        result = fake.run_command(
            "demo", member=member(), guild=FakeGuild())
        self.assertIn("ja", result.replies[0])
        self.assertIn("文字起こし", result.replies[0])

    def test_stt_unconfigured_message(self) -> None:
        engine = SpeechToText()
        self.assertFalse(engine.configured)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "a.wav"
            path.write_bytes(b"RIFF")
            with self.assertRaises(SabaError) as caught:
                engine.transcribe(path)
        self.assertIn("SABA_STT_URL", caught.exception.format())


class PermissionTest(unittest.TestCase):
    def test_overwrite_edit_sync_lock(self) -> None:
        fake = make('''
command demo {
  description "権限"
  permission manage_roles, manage_channels
  guild_only
  option role: role {
    description "ロール"
    required
  }
  let category = create_channel("カテゴリ", "category")
  let room = create_channel("部屋", "text", {category: category})
  edit_channel_overwrite category role deny attach_files allow send_messages
  sync_channel_permissions room
  let entries = list_channel_overwrites(room)
  let entry = channel_overwrite(room, role)
  lock_channel room
  unlock_channel room
  reply "{count(entries)} {entry.target_name}"
}
''')
        role = FakeRole(id="600000000000000002", name="運営")
        result = fake.run_command(
            "demo", {"role": role}, member=member(),
            guild=FakeGuild())
        self.assertEqual(result.replies, ["1 運営"])

    def test_permission_checks_with_overwrite(self) -> None:
        fake = make('''
command demo {
  description "権限確認"
  permission manage_roles
  guild_only
  option role: role {
    description "ロール"
    required
  }
  edit_channel_overwrite channel role deny attach_files
  let before = has_permission(author, "attach_files")
  let after = has_permission(author, "attach_files", channel)
  let any_ok = has_any_permission(author, ["administrator", "manage_roles"])
  let all_ok = author.has_all_permissions(["send_messages", "attach_files"])
  let perms = member_permissions(author, channel)
  reply "{before} {after} {any_ok} {all_ok} {count(perms)}"
}
''')
        role = FakeRole(
            id="600000000000000002", name="運営",
            permissions=["attach_files", "send_messages"])
        author = member(permissions={"manage_roles"}, roles=[role])
        guild = FakeGuild(roles=[role])
        result = fake.run_command(
            "demo", {"role": role}, member=author, guild=guild)
        parts = result.replies[0].split()
        self.assertEqual(parts[:4], ["true", "false", "true", "true"])

    def test_role_checks(self) -> None:
        fake = make('''
command demo {
  description "ロール確認"
  guild_only
  let a = has_role(author, "運営")
  let b = has_any_role(author, ["運営", "モデレーター"])
  let c = author.has_all_roles(["運営"])
  let owner = is_owner(author)
  let admin = is_administrator(author)
  reply "{a} {b} {c} {owner} {admin}"
}
''')
        role = FakeRole(name="運営", permissions=["administrator"])
        author = member(permissions=set(), roles=[role])
        result = fake.run_command(
            "demo", member=author, guild=FakeGuild(roles=[role]))
        self.assertEqual(
            result.replies, ["true true true false true"])

    def test_bot_permissions(self) -> None:
        fake = make('''
command demo {
  description "Bot権限"
  guild_only
  let perms = bot_permissions(channel)
  reply "{count(perms)}"
}
''')
        result = fake.run_command(
            "demo", member=member(), guild=FakeGuild())
        self.assertGreater(int(result.replies[0]), 10)


class SampleAndDoctorTest(unittest.TestCase):
    def test_media_sample(self) -> None:
        report = run_tests(str(ROOT / "examples" / "media.saba"))
        failures = [case for case in report.cases if not case.ok]
        self.assertEqual(
            failures, [],
            "\n".join(f"{c.name}: {c.message}" for c in failures))

    def test_doctor_mentions_recording_and_stt(self) -> None:
        checks = run_doctor(
            str(ROOT / "examples" / "media.saba"), env={})
        names = [check.name for check in checks]
        self.assertIn("音声録音", names)
        self.assertIn("文字起こしエンジン", names)


if __name__ == "__main__":
    unittest.main()
