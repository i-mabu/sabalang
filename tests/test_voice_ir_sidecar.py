# 📌 音声IR・dry-run正規形・音声サイドカーのテスト
import json
import tempfile
import threading
import unittest
import urllib.error
import urllib.request
from pathlib import Path
from types import SimpleNamespace

from sabalang.errors import SabaError
from sabalang.ir import compile_program
from sabalang.ir_vm import IrVm
from sabalang.loader import load_program
from sabalang.voice_sidecar import (
    DiscordVoiceBackend,
    VoiceSidecarClient,
    VoiceSidecarService,
    make_server,
)
from sabalang.voice_spec import validate_sidecar_request

ROOT = Path(__file__).resolve().parent.parent

VOICE_BOT = """bot "voicebot" {
  intents guilds, guild_messages, message_content, guild_voice_states
  speech {
    max_chars 6
    on_exceed split
  }
  voice_recording enabled
}
command join {
  description "入る"
  guild_only
  join_voice author.voice_channel listen
  reply "{voice.connected} {voice.listening} {voice.channel.name}"
}
command say {
  description "読む"
  guild_only
  speak "こんにちは。世界です" speaker 3 rate 1.5 volume 0.5
  reply "キュー {voice.queue_count} 現在 {voice.current}"
}
command rec {
  description "録る"
  guild_only
  start_recording consent_notice "録音を開始します" max_seconds 30 language "ja" keep_recording
  reply "録音 {voice.recording}"
}
command stop_rec {
  description "止める"
  guild_only
  stop_recording keep_recording
  reply "録音 {voice.recording}"
}
command speakers {
  description "話者"
  reply "話者 {count(tts_speakers())}"
}
on recording_end {
  let transcript = transcribe_file(recording.path, {language: "ja"})
  send channel transcript.text
  let deleted = delete_recording(recording.path)
  log "削除 {deleted}"
}
"""


def _compile(source: str):
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "bot.saba"
        path.write_text(source, encoding="utf-8")
        return compile_program(load_program(str(path)))


class VoiceIrTest(unittest.TestCase):
    def test_voice_actions_compile_and_keep_declarations(self):
        ir = _compile(VOICE_BOT)
        self.assertTrue(ir["bot"]["voice_recording"])
        self.assertEqual(ir["bot"]["speech_max_chars"], 6)
        self.assertEqual(ir["bot"]["speech_on_exceed"], "split")
        names = [stmt["name"] for cmd in ir["commands"]
                 for stmt in cmd["body"]
                 if stmt["op"] == "action"]
        self.assertEqual(names, ["join_voice", "speak",
                                 "start_recording",
                                 "stop_recording"])

    def test_dry_run_canonical_actions_and_state(self):
        actions = IrVm(_compile(VOICE_BOT)).run_dry_run()
        voice = [a for a in actions if a["kind"] == "action"]
        self.assertEqual(voice[0], {
            "kind": "action", "name": "join_voice",
            "guild_id": "dry-run-guild",
            "channel_id": "dry-run-voice-channel",
            "args": ["dry-run-voice-channel"],
            "options": {"listen": True, "reason": ""},
        })
        # 💡 フィールド順も正規形の一部
        self.assertEqual(list(voice[0]), [
            "kind", "name", "guild_id", "channel_id", "args",
            "options"])
        speaks = [a for a in voice if a["name"] == "speak"]
        self.assertEqual([a["args"][0] for a in speaks],
                         ["こんにちは。", "世界です"])
        self.assertEqual(speaks[0]["options"], {
            "speaker": 3, "rate": 1.5, "volume": 0.5})
        # 💡 告知送信が start_recording の直前に来る
        kinds = [(a["kind"], a.get("name")) for a in actions]
        start = kinds.index(("action", "start_recording"))
        self.assertEqual(actions[start - 1], {
            "kind": "send", "text": "録音を開始します",
            "channel": "dry-run-channel"})
        self.assertEqual(actions[start]["options"], {
            "consent_notice": "録音を開始します",
            "notice_channel_id": "dry-run-channel",
            "max_seconds": 30, "language": "ja",
            "transcribe": False, "keep_recording": True})
        replies = [a["text"] for a in actions
                   if a["kind"] == "reply"]
        self.assertIn("true true テスト", replies)
        self.assertIn("録音 true", replies)
        self.assertIn("録音 false", replies)
        self.assertIn("話者 0", replies)
        host_calls = [a for a in actions
                      if a["kind"] == "host_call"]
        self.assertIn({"kind": "host_call",
                       "name": "transcribe_file",
                       "args": ["recordings/recording-1.wav",
                                {"language": "ja", "prompt": ""}]},
                      host_calls)
        self.assertIn({"kind": "host_call",
                       "name": "delete_recording",
                       "args": ["recordings/recording-1.wav"]},
                      host_calls)
        # 💡 決定的であること
        self.assertEqual(actions,
                         IrVm(_compile(VOICE_BOT)).run_dry_run())

    def test_example_voice_bot_dry_run(self):
        ir = compile_program(
            load_program(str(ROOT / "examples" / "voice.saba")))
        names = [a["name"] for a in IrVm(ir).run_dry_run()
                 if a["kind"] == "action"]
        self.assertEqual(names, [
            "join_voice", "play", "speak", "pause_playback",
            "resume_playback", "stop_playback", "leave_voice"])

    def test_speech_error_and_truncate(self):
        source = VOICE_BOT.replace("on_exceed split",
                                   "on_exceed error")
        with self.assertRaises(SabaError) as caught:
            IrVm(_compile(source)).run_dry_run()
        self.assertIn("speak の文章は6文字以内", str(caught.exception))
        source = VOICE_BOT.replace("on_exceed split",
                                   "on_exceed truncate")
        speaks = [a for a in IrVm(_compile(source)).run_dry_run()
                  if a.get("name") == "speak"]
        self.assertEqual([a["args"][0] for a in speaks],
                         ["こんにちは。"])

    def test_recording_declaration_is_enforced_in_vm(self):
        ir = _compile(VOICE_BOT)
        ir["bot"]["voice_recording"] = False
        with self.assertRaises(SabaError) as caught:
            IrVm(ir).run_dry_run()
        self.assertIn("voice_recording enabled",
                      str(caught.exception))

    def test_video_actions_compile_dry_run_and_validate(self):
        source = VOICE_BOT.replace(
            'command speakers {',
            'command video {\n'
            '  description "映像"\n'
            '  guild_only\n'
            '  permission stream\n'
            '  start_video "video/clip.mp4" loop\n'
            '  reply "{voice.streaming} {voice.stream}"\n'
            '  stop_video\n'
            '}\n'
            'command speakers {')
        ir = _compile(source)
        actions = IrVm(ir).run_dry_run()
        video = [a for a in actions
                 if a.get("name") in ("start_video", "stop_video")]
        self.assertEqual(video[0]["args"], ["video/clip.mp4"])
        self.assertEqual(video[0]["options"], {"loop": True})
        self.assertEqual(video[1]["args"], [])
        self.assertEqual(video[1]["options"], {})
        request = validate_sidecar_request({
            "name": "start_video", "guild_id": "123",
            "channel_id": None, "args": ["video/clip.mp4"],
            "options": {"loop": True}})
        self.assertEqual(request["options"], {"loop": True})
        for bad in ("https://example.com/a.mp4", "/tmp/a.mp4",
                    "../a.mp4", "video/a.txt"):
            with self.assertRaises(SabaError):
                validate_sidecar_request({
                    "name": "start_video", "guild_id": "123",
                    "channel_id": None, "args": [bad],
                    "options": {"loop": False}})

    def test_play_path_and_volume_validation(self):
        source = VOICE_BOT.replace(
            'speak "こんにちは。世界です" speaker 3 rate 1.5 '
            'volume 0.5',
            'play "https://example.com/a.mp3"')
        with self.assertRaises(SabaError) as caught:
            IrVm(_compile(source)).run_dry_run()
        self.assertIn("play ではURLを再生できません",
                      str(caught.exception))


class FakeBackend:
    ready = True
    loop = None

    def __init__(self):
        self.requests = []
        self.sink = None

    def set_event_sink(self, sink):
        self.sink = sink

    def execute(self, request):
        self.requests.append(request)
        if request["name"] == "tts_speakers":
            return {"name": "tts_speakers", "speakers": [
                {"name": "テスト", "id": 1, "style": "通常",
                 "speaker_uuid": "dry-run"}]}
        if self.sink is not None:
            self.sink({"event": "playback_end",
                       "guild_id": request["guild_id"],
                       "track": {"title": "テスト",
                                 "kind": "speak"}})
        return {"name": request["name"],
                "guild_id": request["guild_id"],
                "channel_id": request["channel_id"],
                "status": {"connected": True}}


class VoiceSidecarTest(unittest.TestCase):
    def test_token_is_required(self):
        with self.assertRaises(SabaError):
            VoiceSidecarService(FakeBackend(), "")
        with self.assertRaises(SabaError):
            VoiceSidecarClient(environ={})

    def test_client_refuses_non_loopback(self):
        with self.assertRaises(SabaError):
            VoiceSidecarClient(
                "http://example.com:8791", "token")

    def test_server_refuses_non_loopback_bind(self):
        service = VoiceSidecarService(FakeBackend(), "token")
        with self.assertRaises(SabaError):
            make_server("0.0.0.0", 0, service)

    def test_request_validation_whitelist_and_ids(self):
        with self.assertRaises(SabaError) as caught:
            validate_sidecar_request(
                {"name": "kick", "guild_id": "123",
                 "channel_id": None, "args": [], "options": {}})
        self.assertIn("使えない操作です", str(caught.exception))
        with self.assertRaises(SabaError):
            validate_sidecar_request(
                {"name": "leave_voice", "guild_id": "abc",
                 "channel_id": None, "args": [], "options": {}})
        with self.assertRaises(SabaError) as caught:
            validate_sidecar_request(
                {"name": "start_recording", "guild_id": "123",
                 "channel_id": None, "args": [],
                 "options": {"consent_notice": "録音します",
                             "notice_channel_id": "456"}},
                recording_enabled=False)
        self.assertIn("SABA_VOICE_RECORDING_ENABLED=1",
                      str(caught.exception))
        request = validate_sidecar_request(
            {"name": "speak", "guild_id": "123",
             "channel_id": None, "args": ["こんにちは"],
             "options": {"speaker": 1}},
            recording_enabled=False)
        self.assertEqual(request, {
            "name": "speak", "guild_id": "123",
            "channel_id": None, "args": ["こんにちは"],
            "options": {"speaker": 1, "rate": 1.0,
                        "volume": 1.0}})

    def test_http_auth_execute_and_events(self):
        backend = FakeBackend()
        service = VoiceSidecarService(
            backend, "secret-token", recording_enabled=True)
        server = make_server("127.0.0.1", 0, service)
        port = server.server_address[1]
        thread = threading.Thread(
            target=server.serve_forever, daemon=True)
        thread.start()
        try:
            client = VoiceSidecarClient(
                f"http://127.0.0.1:{port}", "secret-token")
            self.assertEqual(client.health()["status"], "ready")
            result = client.action({
                "kind": "action", "name": "join_voice",
                "guild_id": "123", "channel_id": "456",
                "args": ["456"],
                "options": {"listen": False, "reason": ""}})
            self.assertTrue(result["ok"])
            self.assertEqual(backend.requests[0]["name"],
                             "join_voice")
            events = client.events(0)
            self.assertEqual(events["events"][0]["event"],
                             "playback_end")
            self.assertEqual(events["next_seq"], 1)
            # 💡 認証なしは401で、本文にトークンを含めない
            request = urllib.request.Request(
                f"http://127.0.0.1:{port}/v1/voice/health")
            with self.assertRaises(urllib.error.HTTPError) as caught:
                urllib.request.urlopen(request, timeout=5)
            self.assertEqual(caught.exception.code, 401)
            body = caught.exception.read().decode("utf-8")
            self.assertNotIn("secret-token", body)
            self.assertEqual(json.loads(body)["error"],
                             "音声サイドカーの認証に失敗しました。")
        finally:
            server.shutdown()
            server.server_close()

    def test_backend_guild_channel_verification(self):
        backend = DiscordVoiceBackend(
            "dummy", environ={"SABA_AUDIO_DIR": str(ROOT)})
        guild = SimpleNamespace(id=123, name="テスト")
        voice = SimpleNamespace(
            id=456, name="vc", type="voice", guild=guild,
            members=[])
        text = SimpleNamespace(
            id=789, name="general", type="text", guild=guild,
            members=[])
        other = SimpleNamespace(
            id=999, name="vc", type="voice",
            guild=SimpleNamespace(id=555, name="他"), members=[])
        backend.client = SimpleNamespace(
            get_guild=lambda guild_id: guild,
            get_channel=lambda channel_id: {
                456: voice, 789: text, 999: other}[channel_id])
        backend._ready.set()
        calls = []

        class Manager:
            async def join_voice(self, channel, guild_, options):
                calls.append((channel.id, guild_.id, options))

            def voice_status(self, guild_):
                return {"connected": True, "playing": False,
                        "paused": False, "channel": voice,
                        "queue_count": 0, "current": "",
                        "recording": False, "transcribing": False,
                        "listening": False}

        backend.manager = Manager()
        service = VoiceSidecarService(backend, "token")
        status, response = service.handle({
            "name": "join_voice", "guild_id": "123",
            "channel_id": "456", "args": ["456"],
            "options": {"listen": False, "reason": ""}})
        self.assertEqual(status, 200)
        self.assertEqual(response["status"]["channel"]["id"],
                         "456")
        self.assertEqual(calls[0][0], 456)
        # 💡 他サーバーのチャンネルは拒否する
        status, response = service.handle({
            "name": "join_voice", "guild_id": "123",
            "channel_id": "999", "args": ["999"],
            "options": {"listen": False, "reason": ""}})
        self.assertEqual(status, 400)
        self.assertIn("このサーバーのボイスチャンネルでは",
                      response["error"])
        # 💡 テキストチャンネルへの参加も拒否する
        status, _response = service.handle({
            "name": "join_voice", "guild_id": "123",
            "channel_id": "789", "args": ["789"],
            "options": {"listen": False, "reason": ""}})
        self.assertEqual(status, 400)


if __name__ == "__main__":
    unittest.main()
