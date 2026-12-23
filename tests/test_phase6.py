# 📌 第6段階（音声）のテスト
import io
import json
import sys
import tempfile
import threading
import unittest
from contextlib import redirect_stderr, redirect_stdout
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

from sabalang import (
    FakeChannel,
    FakeDiscord,
    FakeGuild,
    FakeMember,
    SabaError,
    TextToSpeech,
    check_program,
    parse_source,
    run_doctor,
    run_tests,
)
from sabalang.cli import main
from sabalang.runtime import clean_speech_text

ROOT = Path(__file__).resolve().parent.parent

VOICE_BOT = '''
bot "voicebot" {
  intents guilds, guild_messages, message_content, guild_voice_states
}

on message {
  permission speak
  guild_only
  if voice.connected {
    speak message.content
  }
}

on playback_end {
  log "終わり {track.kind} {track.title}"
}

command join {
  description "参加します"
  permission connect
  guild_only
  join_voice author.voice_channel
  reply ephemeral "{voice.channel.name} に参加しました"
}

command chime {
  description "再生します"
  permission speak
  guild_only
  play "audio/chime.mp3" volume 0.8
  reply ephemeral "再生 {voice.current} キュー {voice.queue_count}"
}

command say {
  description "読み上げます"
  permission speak
  guild_only
  option text: string {
    description "文章"
    required
  }
  speak text
  reply ephemeral "読み上げます"
}

command pause {
  description "一時停止します"
  permission speak
  guild_only
  pause_playback
  reply ephemeral "一時停止 {voice.paused}"
}

command resume {
  description "再開します"
  permission speak
  guild_only
  resume_playback
  reply ephemeral "再開 {voice.playing}"
}

command halt {
  description "止めます"
  permission speak
  guild_only
  stop_playback
  reply ephemeral "止めました"
}

command leave {
  description "退出します"
  permission connect
  guild_only
  leave_voice
  reply ephemeral "退出 {voice.connected}"
}
'''


def voice_member(**kwargs):
    kwargs.setdefault("permissions", {"connect", "speak"})
    kwargs.setdefault(
        "voice_channel",
        FakeChannel(id="200000000000000003", name="vc", type="voice"))
    return FakeMember(**kwargs)


class VoiceCheckerTest(unittest.TestCase):
    def assert_check_error(self, source, text):
        with self.assertRaises(SabaError) as caught:
            check_program(parse_source(source))
        self.assertIn(text, caught.exception.format())

    def test_permission_and_guild_only_required(self):
        base = 'bot "v" { intents guilds, guild_voice_states }\n'
        self.assert_check_error(base + '''
command join {
  description "参加"
  guild_only
  join_voice author.voice_channel
}
''', "permission connect")
        self.assert_check_error(base + '''
command join {
  description "参加"
  permission connect
  join_voice author.voice_channel
}
''', "guild_only")
        self.assert_check_error(base + '''
command say {
  description "読み上げ"
  guild_only
  speak "こんにちは"
}
''', "permission speak")
        self.assert_check_error(base + '''
command halt {
  description "停止"
  stop_playback
}
''', "guild_only")

    def test_voice_intent_required(self):
        self.assert_check_error('''
bot "v" { intents guilds }
command join {
  description "参加"
  permission connect
  guild_only
  join_voice author.voice_channel
}
''', "guild_voice_states")
        self.assert_check_error('''
bot "v" { intents guilds }
command state {
  description "状態"
  reply ephemeral "{voice.connected}"
}
''', "guild_voice_states")
        self.assert_check_error('''
bot "v" { intents guilds }
on playback_end {
  log "{track.title}"
}
''', "guild_voice_states")

    def test_play_path_safety(self):
        template = '''
bot "v" { intents guilds, guild_voice_states }
command play_it {
  description "再生"
  permission speak
  guild_only
  play "%s"
}
'''
        for path, text in [
                ("https://example.com/a.mp3", "URLを再生できません"),
                ("/tmp/a.mp3", "相対パス"),
                ("../a.mp3", "相対パス"),
                ("audio/a.txt", "mp3")]:
            with self.subTest(path=path):
                self.assert_check_error(template % path, text)
        check_program(parse_source(template % "audio/chime.mp3"))

    def test_modifier_ranges_and_misuse(self):
        base = 'bot "v" { intents guilds, guild_voice_states }\n'
        self.assert_check_error(base + '''
command say {
  description "読み上げ"
  permission speak
  guild_only
  speak "こんにちは" volume 3
}
''', "volume は0〜2")
        self.assert_check_error(base + '''
command say {
  description "読み上げ"
  permission speak
  guild_only
  speak "こんにちは" rate 3
}
''', "rate は0.5〜2")
        self.assert_check_error(base + '''
command say {
  description "読み上げ"
  permission speak
  guild_only
  speak "こんにちは" speaker 1.5
}
''', "speaker は0〜10000の整数")
        self.assert_check_error(base + '''
command play_it {
  description "再生"
  permission speak
  guild_only
  play "audio/a.mp3" rate 1
}
''', "play に rate は書けません")
        self.assert_check_error(base + '''
command say {
  description "読み上げ"
  permission speak
  guild_only
  speak "%s"
}
''' % ("あ" * 201), "200文字以内")

    def test_voice_channel_option(self):
        check_program(parse_source('''
bot "v" { intents guilds, guild_voice_states }
command join {
  description "参加"
  permission connect
  guild_only
  option target: voice_channel {
    description "参加先"
    required
  }
  join_voice target
  reply ephemeral "参加しました"
}
'''))
        self.assert_check_error('''
bot "v" { intents guilds, guild_voice_states }
command join {
  description "参加"
  option voice: string {
    description "名前"
  }
  reply ephemeral "ok"
}
''', "文脈変数と重なっています")


class VoiceFakeTest(unittest.TestCase):
    def setUp(self):
        self.fake = FakeDiscord.from_source(VOICE_BOT)
        self.guild = FakeGuild()
        self.member = voice_member()

    def join(self):
        return self.fake.run_command(
            "join", member=self.member, guild=self.guild)

    def test_join_play_queue_and_finish(self):
        self.assertEqual(self.join().replies, ["vc に参加しました"])
        result = self.fake.run_command(
            "chime", member=self.member, guild=self.guild)
        self.assertEqual(
            result.replies, ["再生 audio/chime.mp3 キュー 0"])
        self.assertEqual(
            [a.kind for a in result.voice_actions], ["play"])
        result = self.fake.run_command(
            "say", {"text": "こんにちは"},
            member=self.member, guild=self.guild)
        self.assertEqual(result.replies, ["読み上げます"])
        status = self.fake.voice_status(self.guild)
        self.assertTrue(status["connected"])
        self.assertTrue(status["playing"])
        self.assertEqual(status["queue_count"], 1)
        # 💡 1件終わると次が始まり、playback_end が流れる
        result = self.fake.finish_playback(self.guild)
        self.assertEqual(result.logs, ["終わり play audio/chime.mp3"])
        status = self.fake.voice_status(self.guild)
        self.assertEqual(status["current"], "こんにちは")
        self.assertEqual(status["queue_count"], 0)
        result = self.fake.finish_playback(self.guild)
        self.assertEqual(result.logs, ["終わり speak こんにちは"])
        self.assertEqual(self.fake.finish_playback(self.guild).actions, [])

    def test_pause_resume_stop_leave(self):
        self.join()
        self.fake.run_command("chime", member=self.member,
                              guild=self.guild)
        self.fake.run_command(
            "say", {"text": "次"}, member=self.member, guild=self.guild)
        result = self.fake.run_command(
            "pause", member=self.member, guild=self.guild)
        self.assertEqual(result.replies, ["一時停止 true"])
        self.assertTrue(self.fake.voice_status(self.guild)["paused"])
        result = self.fake.run_command(
            "resume", member=self.member, guild=self.guild)
        self.assertEqual(result.replies, ["再開 true"])
        self.fake.run_command("halt", member=self.member,
                              guild=self.guild)
        status = self.fake.voice_status(self.guild)
        self.assertEqual(status["current"], "")
        self.assertEqual(status["queue_count"], 0)
        self.assertTrue(status["connected"])
        result = self.fake.run_command(
            "leave", member=self.member, guild=self.guild)
        self.assertEqual(result.replies, ["退出 false"])
        self.assertFalse(self.fake.voice_status(self.guild)["connected"])

    def test_play_before_join_is_guidance_error(self):
        with self.assertRaises(SabaError) as caught:
            self.fake.run_command(
                "chime", member=self.member, guild=self.guild)
        self.assertIn("join_voice", caught.exception.format())

    def test_join_requires_voice_channel(self):
        member = voice_member(voice_channel=None)
        with self.assertRaises(SabaError) as caught:
            self.fake.run_command(
                "join", member=member, guild=self.guild)
        self.assertIn("先にVCへ入って", caught.exception.format())
        member = voice_member(
            voice_channel=FakeChannel(name="general", type="text"))
        with self.assertRaises(SabaError) as caught:
            self.fake.run_command(
                "join", member=member, guild=self.guild)
        self.assertIn("ボイスチャンネルが必要", caught.exception.format())

    def test_read_aloud_message_and_cleaning(self):
        # 💡 参加前は読み上げない
        result = self.fake.dispatch_message(
            "おはよう", author=self.member, guild=self.guild)
        self.assertEqual(result.voice_actions, [])
        self.join()
        result = self.fake.dispatch_message(
            "見て <@123> https://example.com/a @everyone",
            author=self.member, guild=self.guild)
        self.assertEqual(
            [a.text for a in result.voice_actions],
            ["見て メンション リンク 全員"])

    def test_queue_limit(self):
        self.join()
        for index in range(21):
            self.fake.run_command(
                "say", {"text": f"文章{index}"},
                member=self.member, guild=self.guild)
        with self.assertRaises(SabaError) as caught:
            self.fake.run_command(
                "say", {"text": "あふれる"},
                member=self.member, guild=self.guild)
        self.assertIn("キューがいっぱい", caught.exception.format())

    def test_loop_track_restarts(self):
        fake = FakeDiscord.from_source('''
bot "v" { intents guilds, guild_voice_states }
on playback_end {
  log "終わり {track.title}"
}
command join {
  description "参加"
  permission connect
  guild_only
  join_voice author.voice_channel
  reply ephemeral "参加"
}
command loop_it {
  description "繰り返し"
  permission speak
  guild_only
  play "audio/loop.ogg" loop
  reply ephemeral "再生"
}
''')
        fake.run_command("join", member=self.member, guild=self.guild)
        fake.run_command("loop_it", member=self.member, guild=self.guild)
        result = fake.finish_playback(self.guild)
        self.assertEqual(result.logs, ["終わり audio/loop.ogg"])
        self.assertEqual(
            fake.voice_status(self.guild)["current"], "audio/loop.ogg")

    def test_permission_gates(self):
        member = voice_member(permissions=set())
        result = self.fake.run_command(
            "join", member=member, guild=self.guild)
        self.assertEqual(
            result.notices, ["このコマンドを使う権限がありません。"])
        self.fake.bot_permissions = {"speak"}
        result = self.join()
        self.assertIn("Botに必要な権限がありません", result.notices[0])

    def test_voice_state_updates_member_channel(self):
        member = FakeMember()
        channel = FakeChannel(name="vc", type="voice")
        self.fake.dispatch_voice_state(
            member, after_channel=channel, guild=self.guild)
        self.assertIs(member.voice_channel, channel)

    def test_voice_channel_option_value(self):
        fake = FakeDiscord.from_source('''
bot "v" { intents guilds, guild_voice_states }
command join {
  description "参加"
  permission connect
  guild_only
  option target: voice_channel {
    description "参加先"
    required
  }
  join_voice target
  reply ephemeral "{voice.channel.name}"
}
''')
        channel = FakeChannel(name="会議室", type="voice")
        result = fake.run_command(
            "join", {"target": channel},
            member=self.member, guild=self.guild)
        self.assertEqual(result.replies, ["会議室"])
        with self.assertRaises(SabaError):
            fake.run_command(
                "join", {"target": FakeChannel(name="general")},
                member=self.member, guild=self.guild)


class SpeechTextTest(unittest.TestCase):
    def test_clean_speech_text(self):
        self.assertEqual(
            clean_speech_text("やあ <@!123> <#456> <:wave:789>"),
            "やあ メンション メンション wave")
        long_text = clean_speech_text("あ" * 250)
        self.assertTrue(long_text.endswith("、以下省略"))
        self.assertEqual(len(long_text), 205)


class TextToSpeechTest(unittest.TestCase):
    def test_unconfigured_guidance(self):
        engine = TextToSpeech.from_env({})
        self.assertFalse(engine.configured)
        with self.assertRaises(SabaError) as caught:
            engine.synthesize("こんにちは")
        self.assertIn("SABA_TTS_URL", caught.exception.format())
        self.assertIn("SABA_TTS_COMMAND", caught.exception.format())

    def test_command_engine(self):
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "tts.py"
            script.write_text(
                "import sys\n"
                "text, output, speaker, rate = sys.argv[1:5]\n"
                "open(output, 'wb').write(\n"
                "    f'{text}|{speaker}|{rate}'.encode())\n",
                encoding="utf-8")
            engine = TextToSpeech(command=(
                f"{sys.executable} {script} "
                "{text} {output} {speaker} {rate}"))
            path = engine.synthesize(
                "こんにちは; rm -rf /", speaker=3, rate=1.2)
            try:
                self.assertEqual(
                    path.read_bytes().decode("utf-8"),
                    "こんにちは; rm -rf /|3|1.2")
            finally:
                path.unlink(missing_ok=True)

    def test_command_engine_requires_output(self):
        engine = TextToSpeech(command="my-tts {text}")
        with self.assertRaises(SabaError) as caught:
            engine.synthesize("こんにちは")
        self.assertIn("{output}", caught.exception.format())

    def test_voicevox_engine(self):
        seen = {}

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                parsed = urlparse(self.path)
                query = parse_qs(parsed.query)
                length = int(self.headers.get("Content-Length", 0))
                body = self.rfile.read(length)
                if parsed.path == "/audio_query":
                    seen["text"] = query["text"][0]
                    seen["speaker"] = query["speaker"][0]
                    payload = json.dumps(
                        {"speedScale": 1.0, "accent_phrases": []}
                    ).encode("utf-8")
                    self.send_response(200)
                    self.send_header("Content-Type", "application/json")
                    self.send_header("Content-Length", str(len(payload)))
                    self.end_headers()
                    self.wfile.write(payload)
                elif parsed.path == "/synthesis":
                    seen["query"] = json.loads(body.decode("utf-8"))
                    payload = b"RIFF-fake-wav"
                    self.send_response(200)
                    self.send_header("Content-Type", "audio/wav")
                    self.send_header("Content-Length", str(len(payload)))
                    self.end_headers()
                    self.wfile.write(payload)
                else:
                    self.send_response(404)
                    self.end_headers()

            def log_message(self, *args):
                pass

        server = HTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            engine = TextToSpeech(
                url=f"http://127.0.0.1:{server.server_port}",
                default_speaker=2)
            path = engine.synthesize("こんにちは", rate=1.3)
            try:
                self.assertEqual(path.read_bytes(), b"RIFF-fake-wav")
            finally:
                path.unlink(missing_ok=True)
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=5)
        self.assertEqual(seen["text"], "こんにちは")
        self.assertEqual(seen["speaker"], "2")
        self.assertEqual(seen["query"]["speedScale"], 1.3)

    def test_voicevox_url_safety(self):
        for url in ["ftp://example.com", "http://user:pass@example.com"]:
            with self.subTest(url=url):
                with self.assertRaises(SabaError):
                    TextToSpeech(url=url).synthesize("こんにちは")


class VoiceOpsTest(unittest.TestCase):
    def test_sample_passes_saba_test(self):
        report = run_tests(str(ROOT / "examples" / "voice.saba"))
        self.assertEqual(report.failed, 0, report.cases)

    def test_doctor_voice_checks(self):
        checks = run_doctor(
            str(ROOT / "examples" / "voice.saba"), env={})
        by_name = {check.name: check for check in checks}
        self.assertIn("ffmpeg", by_name)
        self.assertIn("PyNaCl", by_name)
        self.assertEqual(by_name["読み上げエンジン"].status, "warn")
        self.assertIn("SABA_TTS_URL",
                      by_name["読み上げエンジン"].message)
        checks = run_doctor(
            str(ROOT / "examples" / "voice.saba"),
            env={"SABA_TTS_URL": "http://127.0.0.1:50021"})
        by_name = {check.name: check for check in checks}
        self.assertEqual(by_name["読み上げエンジン"].status, "ok")
        self.assertNotIn("50021", by_name["読み上げエンジン"].message)

    def test_cli_dry_run_join_and_finish(self):
        out = io.StringIO()
        with redirect_stdout(out):
            code = main([
                "run", "--dry-run", str(ROOT / "examples" / "voice.saba"),
                "--command", "join", "--finish-playback"])
        self.assertEqual(code, 0)
        self.assertIn("join_voice", out.getvalue())
        self.assertIn("参加しました", out.getvalue())

    def test_cli_dry_run_say_without_join_fails(self):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = main([
                "run", "--dry-run", str(ROOT / "examples" / "voice.saba"),
                "--command", "say", "--option", "text=こんにちは"])
        self.assertEqual(code, 1)
        self.assertIn("join_voice", err.getvalue())


if __name__ == "__main__":
    unittest.main()
