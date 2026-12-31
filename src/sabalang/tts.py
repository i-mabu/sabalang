# 📌 読み上げ連携
"""speak 文の音声合成。エンジンは環境変数で差し替える。

- SABA_TTS_URL: VOICEVOX互換HTTPエンジンの場所
  （例: http://127.0.0.1:50021）。話者は SABA_TTS_SPEAKER。
- SABA_TTS_COMMAND: 外部コマンド。{text} {output} {speaker} {rate}
  を置き換えて、シェルを使わずに実行する。{output} は必須。

どちらも未設定なら、speak は日本語エラーで案内する。
設定値はログやエラーへ出さない。
"""

import json
import os
import subprocess
import tempfile
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any, Mapping

from .errors import SabaError
from .extras import split_command
from .numfmt import canonical_json_dumps, canonical_number_text

# 💡 合成結果の上限。暴走したエンジンから守る
_MAX_AUDIO_BYTES = 20 * 1024 * 1024
# 💡 合成は文章の長さに比例して時間がかかり、話者モデルの初回
# 💡 読み込みでも数十秒かかることがあるため、余裕を持たせる
_TIMEOUT_SECONDS = 120


class TextToSpeech:
    """環境変数で選んだ読み上げエンジン。"""

    def __init__(self, url: str = "", command: str = "",
                 default_speaker: int = 1) -> None:
        self.url = url.strip().rstrip("/")
        self.command = command.strip()
        self.default_speaker = default_speaker

    @classmethod
    def from_env(cls, env: Mapping[str, str] | None = None
                 ) -> "TextToSpeech":
        environ = os.environ if env is None else env
        speaker_text = environ.get("SABA_TTS_SPEAKER", "").strip()
        try:
            speaker = int(speaker_text) if speaker_text else 1
        except ValueError:
            speaker = 1
        return cls(url=environ.get("SABA_TTS_URL", ""),
                   command=environ.get("SABA_TTS_COMMAND", ""),
                   default_speaker=speaker)

    @property
    def configured(self) -> bool:
        return bool(self.command or self.url)

    @property
    def kind(self) -> str:
        if self.command:
            return "command"
        if self.url:
            return "voicevox"
        return ""

    def synthesize(self, text: str, speaker: int | None = None,
                   rate: float = 1.0) -> Path:
        """文章を音声ファイルへ合成し、そのパスを返す。

        呼び出し側が再生後にファイルを消すこと。
        """
        chosen = self.default_speaker if speaker is None else speaker
        if self.command:
            return self._synthesize_command(text, chosen, rate)
        if self.url:
            return self._synthesize_voicevox(text, chosen, rate)
        raise SabaError(
            "読み上げエンジンが設定されていません。"
            "VOICEVOX互換エンジンなら環境変数 SABA_TTS_URL"
            "（例: http://127.0.0.1:50021）、外部コマンドなら"
            "SABA_TTS_COMMAND を設定してください。")

    # 📌 話者一覧（VOICEVOX互換API）
    def list_speakers(self) -> list[dict[str, Any]]:
        """話者一覧を [{name, id, style, speaker_uuid}] で返す。

        SABA_TTS_URL 設定時だけ実取得する。外部コマンド方式では
        話者一覧の取得方法が決まらないため案内エラーにする。
        """
        if self.command and not self.url:
            raise SabaError(
                "話者一覧は VOICEVOX互換エンジン"
                "（SABA_TTS_URL）設定時だけ取得できます。"
                "外部コマンド方式では取得できません。")
        if not self.url:
            raise SabaError(
                "読み上げエンジンが設定されていません。"
                "話者一覧を取得するには環境変数 SABA_TTS_URL"
                "（例: http://127.0.0.1:50021）を"
                "設定してください。")
        parsed = urllib.parse.urlparse(self.url)
        if parsed.scheme not in {"http", "https"} or not parsed.hostname:
            raise SabaError(
                "SABA_TTS_URL は http:// か https:// で始まる"
                "エンジンの場所にしてください。")
        if parsed.username or parsed.password:
            raise SabaError(
                "SABA_TTS_URL へ認証情報を埋め込まないでください。")
        request = urllib.request.Request(
            f"{self.url}/speakers", method="GET",
            headers={"Accept": "application/json"})
        try:
            with urllib.request.urlopen(
                    request, timeout=_TIMEOUT_SECONDS) as response:
                body = response.read(_MAX_AUDIO_BYTES + 1)
        except urllib.error.HTTPError as exc:
            raise SabaError(
                "読み上げエンジンがエラーを返しました"
                f"（HTTP {exc.code}）。話者IDと文章、"
                "SABA_TTS_URL を確認してください。") from exc
        except TimeoutError as exc:
            raise SabaError(
                "読み上げエンジンの応答が時間内に返りませんでした。"
                "文章を短くするか、時間をおいて再度お試しください。"
                ) from exc
        except (urllib.error.URLError, OSError) as exc:
            if isinstance(getattr(exc, "reason", None), TimeoutError):
                raise SabaError(
                    "読み上げエンジンの応答が時間内に返りませんでした。"
                    "文章を短くするか、時間をおいて再度お試しください。"
                    ) from exc
            raise SabaError(
                "読み上げエンジンへ接続できませんでした。"
                "エンジンが起動しているか、SABA_TTS_URL が"
                "正しいか確認してください。") from exc
        if len(body) > _MAX_AUDIO_BYTES:
            raise SabaError("話者一覧の応答が大きすぎます。")
        try:
            data = json.loads(body.decode("utf-8"))
        except (UnicodeDecodeError, json.JSONDecodeError) as exc:
            raise SabaError(
                "読み上げエンジンの応答が正しくありません。") from exc
        return normalize_speakers(data)

    # 📌 VOICEVOX互換HTTP
    def _synthesize_voicevox(self, text: str, speaker: int,
                             rate: float) -> Path:
        parsed = urllib.parse.urlparse(self.url)
        if parsed.scheme not in {"http", "https"} or not parsed.hostname:
            raise SabaError(
                "SABA_TTS_URL は http:// か https:// で始まる"
                "エンジンの場所にしてください。")
        if parsed.username or parsed.password:
            raise SabaError(
                "SABA_TTS_URL へ認証情報を埋め込まないでください。")
        query = urllib.parse.urlencode(
            {"text": text, "speaker": speaker})
        audio_query = self._request_json(
            f"{self.url}/audio_query?{query}", data=b"")
        if not isinstance(audio_query, dict):
            raise SabaError(
                "読み上げエンジンの応答が正しくありません。")
        audio_query["speedScale"] = rate
        synthesis_query = urllib.parse.urlencode({"speaker": speaker})
        audio = self._request_bytes(
            f"{self.url}/synthesis?{synthesis_query}",
            # 💡 数値は正準表記（audio_queryの再送でも意味は同じ）
            data=canonical_json_dumps(audio_query).encode("utf-8"),
            content_type="application/json")
        return self._write_temp(audio)

    def _request_json(self, url: str, data: bytes) -> Any:
        body = self._request_bytes(url, data=data)
        try:
            return json.loads(body.decode("utf-8"))
        except (UnicodeDecodeError, json.JSONDecodeError) as exc:
            raise SabaError(
                "読み上げエンジンの応答が正しくありません。") from exc

    def _request_bytes(self, url: str, data: bytes,
                       content_type: str | None = None) -> bytes:
        headers = {"Accept": "application/json, audio/wav"}
        if content_type:
            headers["Content-Type"] = content_type
        request = urllib.request.Request(
            url, data=data, headers=headers, method="POST")
        try:
            with urllib.request.urlopen(
                    request, timeout=_TIMEOUT_SECONDS) as response:
                body = response.read(_MAX_AUDIO_BYTES + 1)
        except urllib.error.HTTPError as exc:
            raise SabaError(
                "読み上げエンジンがエラーを返しました"
                f"（HTTP {exc.code}）。話者IDと文章、"
                "SABA_TTS_URL を確認してください。") from exc
        except TimeoutError as exc:
            raise SabaError(
                "読み上げエンジンの応答が時間内に返りませんでした。"
                "文章を短くするか、時間をおいて再度お試しください。"
                ) from exc
        except (urllib.error.URLError, OSError) as exc:
            if isinstance(getattr(exc, "reason", None), TimeoutError):
                raise SabaError(
                    "読み上げエンジンの応答が時間内に返りませんでした。"
                    "文章を短くするか、時間をおいて再度お試しください。"
                    ) from exc
            raise SabaError(
                "読み上げエンジンへ接続できませんでした。"
                "エンジンが起動しているか、SABA_TTS_URL が"
                "正しいか確認してください。") from exc
        if len(body) > _MAX_AUDIO_BYTES:
            raise SabaError("読み上げ音声が大きすぎます。")
        if not body:
            raise SabaError("読み上げエンジンから音声が返りませんでした。")
        return body

    # 📌 外部コマンド
    def _synthesize_command(self, text: str, speaker: int,
                            rate: float) -> Path:
        try:
            argv = split_command(self.command)
        except ValueError as exc:
            raise SabaError(
                "SABA_TTS_COMMAND の書き方が正しくありません。"
                "引用符の対応を確認してください。") from exc
        if not argv or not any("{output}" in part for part in argv):
            raise SabaError(
                "SABA_TTS_COMMAND には出力先の {output} が必要です"
                "（例: my-tts --text {text} --out {output}）。")
        handle, name = tempfile.mkstemp(
            prefix="sabalang-tts-", suffix=".wav")
        os.close(handle)
        output = Path(name)
        replacements = {
            "{text}": text,
            "{output}": str(output),
            "{speaker}": str(speaker),
            # 💡 数値は正準表記（他実行系の{rate}と同じ）
            "{rate}": canonical_number_text(rate),
        }
        # 💡 シェルを使わず、文章は1つの引数として渡す
        command = []
        for part in argv:
            for placeholder, value in replacements.items():
                part = part.replace(placeholder, value)
            command.append(part)
        try:
            completed = subprocess.run(
                command, shell=False, timeout=_TIMEOUT_SECONDS,
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                check=False)
        except FileNotFoundError as exc:
            output.unlink(missing_ok=True)
            raise SabaError(
                "SABA_TTS_COMMAND のコマンドが見つかりません。"
                "パスを確認してください。") from exc
        except subprocess.TimeoutExpired as exc:
            output.unlink(missing_ok=True)
            raise SabaError(
                "読み上げコマンドが時間内に終わりませんでした。"
                ) from exc
        if completed.returncode != 0 or not output.is_file() \
                or output.stat().st_size == 0:
            output.unlink(missing_ok=True)
            raise SabaError(
                "読み上げコマンドが失敗しました。"
                f"終了コード: {completed.returncode}")
        if output.stat().st_size > _MAX_AUDIO_BYTES:
            output.unlink(missing_ok=True)
            raise SabaError("読み上げ音声が大きすぎます。")
        return output

    @staticmethod
    def _write_temp(audio: bytes) -> Path:
        handle, name = tempfile.mkstemp(
            prefix="sabalang-tts-", suffix=".wav")
        with os.fdopen(handle, "wb") as file:
            file.write(audio)
        return Path(name)


# 📌 話者一覧の整形
def normalize_speakers(data: Any) -> list[dict[str, Any]]:
    """VOICEVOX互換 /speakers の応答を平らなリストへそろえる。"""
    if not isinstance(data, list):
        raise SabaError("読み上げエンジンの応答が正しくありません。")
    result: list[dict[str, Any]] = []
    for speaker in data[:200]:
        if not isinstance(speaker, dict):
            continue
        name = str(speaker.get("name", "") or "")
        uuid = str(speaker.get("speaker_uuid", "") or "")
        styles = speaker.get("styles")
        if not isinstance(styles, list) or not styles:
            result.append({"name": name, "id": -1, "style": "",
                           "speaker_uuid": uuid})
            continue
        for style in styles[:100]:
            if not isinstance(style, dict):
                continue
            style_id = style.get("id")
            result.append({
                "name": name,
                "id": int(style_id) if isinstance(
                    style_id, (int, float))
                and not isinstance(style_id, bool) else -1,
                "style": str(style.get("name", "") or ""),
                "speaker_uuid": uuid,
            })
    return result
