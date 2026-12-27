# 📌 音声依存とDAVE復号の回帰検査
"""discord.py 2.7.1 の音声依存固定と接続失敗案内を確かめる。"""

import pathlib
import sys
import types
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "src"))

from sabalang.discord_adapter import (  # noqa: E402
    _install_dave_decrypt_shim,
    _voice_connect_error,
)


class VoiceDepsTest(unittest.TestCase):
    def test_voice_dependencies_pinned(self) -> None:
        pyproject = (ROOT / "pyproject.toml").read_text("utf-8")
        lock = (ROOT / "requirements.lock.txt").read_text("utf-8")
        for spec in ("discord.py==2.7.1", "PyNaCl==1.5.0",
                     "davey==0.1.7",
                     "discord-ext-voice-recv==0.5.2a179"):
            self.assertIn(spec, pyproject)
            self.assertIn(spec, lock)

    def test_connect_error_names_missing_dependency(self) -> None:
        davey_error = _voice_connect_error(
            RuntimeError("davey library needed in order to use voice"))
        self.assertIn("davey", str(davey_error))
        self.assertNotIn("PyNaCl が入っていません", str(davey_error))
        nacl_error = _voice_connect_error(
            RuntimeError("PyNaCl library needed in order to use voice"))
        self.assertIn("PyNaCl", str(nacl_error))
        other = _voice_connect_error(RuntimeError("boom"))
        self.assertIn("boom", str(other))
        self.assertNotIn("入っていません", str(other))

    def test_dave_shim_decrypts_and_silences_failures(self) -> None:
        # 💡 実ライブラリが無い環境でも、偽モジュールで流れを確かめる
        calls = []

        class FakeSession:
            def decrypt(self, user_id, media_type, data):
                calls.append((user_id, media_type, data))
                if data == b"bad!":
                    raise ValueError("cannot decrypt")
                return b"plain:" + data

        class FakeState:
            dave_session = FakeSession()
            dave_protocol_version = 1

        class FakeVoiceClient:
            _connection = FakeState()

            def _get_id_from_ssrc(self, ssrc):
                return 4242

        class FakeSink:
            voice_client = FakeVoiceClient()

        class FakeDecoder:
            def __init__(self):
                self.sink = FakeSink()
                self.ssrc = 7
                self._cached_id = None

            def _decode_packet(self, packet):
                return packet.decrypted_data

        opus_module = types.ModuleType("discord.ext.voice_recv.opus")
        opus_module.PacketDecoder = FakeDecoder
        rtp_module = types.ModuleType("discord.ext.voice_recv.rtp")
        rtp_module.OPUS_SILENCE = b"\xf8\xff\xfe"
        voice_recv_module = types.ModuleType("discord.ext.voice_recv")
        davey_module = types.ModuleType("davey")
        davey_module.MediaType = types.SimpleNamespace(audio="audio")
        saved = {name: sys.modules.get(name) for name in (
            "davey", "discord.ext.voice_recv",
            "discord.ext.voice_recv.opus",
            "discord.ext.voice_recv.rtp")}
        sys.modules.update({
            "davey": davey_module,
            "discord.ext.voice_recv": voice_recv_module,
            "discord.ext.voice_recv.opus": opus_module,
            "discord.ext.voice_recv.rtp": rtp_module,
        })
        import sabalang.discord_adapter as adapter
        adapter._DAVE_SHIM_INSTALLED = False
        try:
            self.assertTrue(
                _install_dave_decrypt_shim(voice_recv_module))
            decoder = FakeDecoder()
            packet = types.SimpleNamespace(decrypted_data=b"cipher")
            self.assertEqual(
                decoder._decode_packet(packet), b"plain:cipher")
            self.assertEqual(calls[-1], (4242, "audio", b"cipher"))
            bad = types.SimpleNamespace(decrypted_data=b"bad!")
            self.assertEqual(
                decoder._decode_packet(bad), b"\xf8\xff\xfe")
            tiny = types.SimpleNamespace(decrypted_data=b"\xf8\xff\xfe")
            self.assertEqual(
                decoder._decode_packet(tiny), b"\xf8\xff\xfe")
        finally:
            adapter._DAVE_SHIM_INSTALLED = False
            for name, module in saved.items():
                if module is None:
                    sys.modules.pop(name, None)
                else:
                    sys.modules[name] = module


if __name__ == "__main__":
    unittest.main()
