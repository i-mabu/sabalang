# 📌 VoiceManager（読み上げ・録音）の回帰テスト
import asyncio
import sys
import tempfile
import types
import unittest
from collections import deque
from pathlib import Path
from types import SimpleNamespace

from sabalang.errors import SabaError
from sabalang.voice_manager import VoiceManager


class FakeVoiceClient:
    def __init__(self, guild, channel):
        self.guild = guild
        self.channel = channel
        self.connected = True
        self.playing = False
        self.paused = False
        self.disconnects = 0
        self.sink = None
        self.played = []

    def is_connected(self):
        return self.connected

    def is_playing(self):
        return self.playing

    def is_paused(self):
        return self.paused

    async def move_to(self, channel):
        self.channel = channel

    async def disconnect(self, force=False):
        self.disconnects += 1
        self.connected = False
        self.playing = False

    def play(self, source, after=None):
        self.playing = True
        self.played.append(source)
        self.after = after

    def stop(self):
        self.playing = False

    def pause(self):
        self.paused = True

    def resume(self):
        self.paused = False

    def listen(self, sink):
        self.sink = sink
        Path(sink.path).write_bytes(b"wav")

    def start_recording(self, sink, callback=None):
        self.listen(sink)

    def stop_listening(self):
        self.sink = None


class FakeChannel:
    def __init__(self, guild, channel_id=222):
        self.guild = guild
        self.id = channel_id
        self.name = "vc"
        self.type = "voice"
        self.members = []

    async def connect(self, **kwargs):
        client = FakeVoiceClient(self.guild, self)
        self.guild.client.voice_clients.append(client)
        return client


class FakeGuild:
    def __init__(self):
        self.id = 111
        self.name = "guild"
        self.client = SimpleNamespace(voice_clients=[])
        self.voice_state_calls = []

    async def change_voice_state(self, *, channel, self_deaf=False):
        self.voice_state_calls.append((channel.id, self_deaf))


class FakeTts:
    def __init__(self):
        self.calls = 0

    def synthesize(self, text, speaker, rate):
        self.calls += 1
        handle, name = tempfile.mkstemp(suffix=".wav")
        Path(name).write_bytes(b"wav")
        return Path(name)


def make_manager(tmp, add_cleanup=None):
    guild = FakeGuild()
    channel = FakeChannel(guild)
    tts = FakeTts()
    errors = []

    async def report_error(label, exc):
        errors.append((label, exc))

    class WaveSink:
        def __init__(self, path):
            self.path = path

    discord_module = SimpleNamespace(
        PCMVolumeTransformer=lambda source, volume=1: source,
        FFmpegPCMAudio=lambda path: path,
        sinks=SimpleNamespace(WaveSink=WaveSink))
    # 💡 optional extraが無い環境でもlisten経路を偽モジュールで検証する
    names = ("discord", "discord.ext", "discord.ext.voice_recv")
    saved_modules = {name: sys.modules.get(name) for name in names}
    discord_package = types.ModuleType("discord")
    discord_package.__path__ = []
    ext_package = types.ModuleType("discord.ext")
    ext_package.__path__ = []
    voice_recv = types.ModuleType("discord.ext.voice_recv")
    voice_recv.VoiceRecvClient = object
    voice_recv.WaveSink = WaveSink
    discord_package.ext = ext_package
    ext_package.voice_recv = voice_recv
    sys.modules.update({
        "discord": discord_package,
        "discord.ext": ext_package,
        "discord.ext.voice_recv": voice_recv,
    })

    def restore_modules():
        for name, module in saved_modules.items():
            if module is None:
                sys.modules.pop(name, None)
            else:
                sys.modules[name] = module

    if add_cleanup is not None:
        add_cleanup(restore_modules)
    manager = VoiceManager(
        client=guild.client, discord_module=discord_module,
        tts_engine=tts, audio_base=Path(tmp),
        report_error=report_error,
        channel_view=lambda ch: {"id": str(ch.id), "name": ch.name,
                                 "type": "voice", "members": []},
        unwrap=lambda value: value,
        install_dave_shim=lambda module: None,
        connect_error=lambda exc: SabaError(str(exc)))
    return manager, guild, channel, tts, errors


class VoiceManagerTest(unittest.IsolatedAsyncioTestCase):
    async def test_speak_prechecks_before_synthesis(self):
        with tempfile.TemporaryDirectory() as tmp:
            manager, guild, channel, tts, _ = make_manager(tmp, self.addCleanup)
            with self.assertRaises(SabaError):
                await manager.speak(guild, "テスト", {})
            self.assertEqual(tts.calls, 0)
            await manager.join_voice(channel, guild, {})
            state = manager._state(guild.id)
            state["queue"] = deque(
                {"kind": "speak", "title": "x", "path": Path(tmp) / "x",
                 "volume": 1, "loop": False, "cleanup": False}
                for _ in range(20))
            with self.assertRaises(SabaError):
                await manager.speak(guild, "テスト", {})
            self.assertEqual(tts.calls, 0)

    async def test_stop_playback_cleans_queue_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            manager, guild, channel, _, _ = make_manager(tmp, self.addCleanup)
            await manager.join_voice(channel, guild, {})
            queued = Path(tmp) / "queued.wav"
            queued.write_bytes(b"wav")
            state = manager._state(guild.id)
            state["queue"].append({
                "kind": "speak", "title": "x", "path": queued,
                "volume": 1, "loop": False, "cleanup": True})
            await manager.stop_playback(guild, {})
            self.assertFalse(queued.exists())
            self.assertEqual(len(state["queue"]), 0)

    async def test_track_failure_drains_queue(self):
        with tempfile.TemporaryDirectory() as tmp:
            manager, guild, channel, _, errors = make_manager(tmp, self.addCleanup)
            await manager.join_voice(channel, guild, {})
            voice_client = guild.client.voice_clients[0]
            original_play = voice_client.play
            calls = {"count": 0}

            def flaky_play(source, after=None):
                calls["count"] += 1
                if calls["count"] == 1:
                    raise RuntimeError("boom")
                return original_play(source, after=after)

            voice_client.play = flaky_play
            tracks = []
            for index in range(3):
                path = Path(tmp) / f"{index}.wav"
                path.write_bytes(b"wav")
                tracks.append({
                    "kind": "speak", "title": str(index), "path": path,
                    "volume": 1, "loop": False, "cleanup": True})
            state = manager._state(guild.id)
            state["current"] = tracks[0]
            state["queue"].extend(tracks[1:])
            await manager._track_finished(guild.id, tracks[0], None)
            self.assertIs(state["current"], tracks[2])
            self.assertEqual(len(state["queue"]), 0)
            self.assertTrue(errors)

    async def test_recording_stop_restores_deaf_and_unique_names(self):
        with tempfile.TemporaryDirectory() as tmp:
            manager, guild, channel, _, _ = make_manager(tmp, self.addCleanup)
            events = []

            async def on_end(g, recording, transcript):
                events.append(recording.path)

            manager.on_recording_end = on_end
            await manager.join_voice(
                channel, guild, {"listen": True})
            paths = []
            for _ in range(2):
                await manager.start_recording(guild, {
                    "max_seconds": 60, "keep_recording": True})
                recording = await manager.stop_recording(
                    guild, {"keep_recording": True})
                paths.append(recording.path)
                status = manager.voice_status(guild)
                self.assertFalse(status["listening"])
                self.assertFalse(status["recording"])
                # 💡 次の録音は入り直さずself_deaf切替で受信へ戻る
                await manager.join_voice(
                    channel, guild, {"listen": True})
            self.assertNotEqual(paths[0], paths[1])
            self.assertEqual(events, paths)
            self.assertEqual(
                guild.client.voice_clients[0].disconnects, 0)
            self.assertIn((channel.id, True),
                          guild.voice_state_calls)
            self.assertIn((channel.id, False),
                          guild.voice_state_calls)

    async def test_recording_timeout_auto_stops(self):
        with tempfile.TemporaryDirectory() as tmp:
            manager, guild, channel, _, _ = make_manager(tmp, self.addCleanup)
            events = []

            async def on_end(g, recording, transcript):
                events.append(recording.path)

            manager.on_recording_end = on_end
            await manager.join_voice(
                channel, guild, {"listen": True})
            await manager.start_recording(guild, {
                "max_seconds": 1, "keep_recording": True})
            await asyncio.sleep(1.3)
            self.assertEqual(len(events), 1)
            self.assertFalse(
                manager.voice_status(guild)["recording"])
            self.assertFalse(
                manager.voice_status(guild)["listening"])

    async def test_leave_during_recording_discards_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            manager, guild, channel, _, _ = make_manager(tmp, self.addCleanup)
            events = []

            async def on_end(g, recording, transcript):
                events.append(recording.path)

            manager.on_recording_end = on_end
            await manager.join_voice(
                channel, guild, {"listen": True})
            await manager.start_recording(guild, {
                "max_seconds": 60, "keep_recording": True})
            path = manager._state(guild.id)["recording"]["path"]
            self.assertTrue(path.exists())
            await manager.leave_voice(guild, {})
            self.assertFalse(path.exists())
            self.assertEqual(events, [])
            self.assertFalse(
                manager.voice_status(guild)["connected"])

    async def test_concurrent_stop_only_one_succeeds(self):
        with tempfile.TemporaryDirectory() as tmp:
            manager, guild, channel, _, _ = make_manager(tmp, self.addCleanup)
            await manager.join_voice(
                channel, guild, {"listen": True})
            await manager.start_recording(guild, {
                "max_seconds": 60, "keep_recording": True})
            results = await asyncio.gather(
                manager.stop_recording(guild, {}),
                manager.stop_recording(guild, {}),
                return_exceptions=True)
            successes = [r for r in results
                         if not isinstance(r, Exception)]
            failures = [r for r in results
                        if isinstance(r, SabaError)]
            self.assertEqual(len(successes), 1)
            self.assertEqual(len(failures), 1)


if __name__ == "__main__":
    unittest.main()
