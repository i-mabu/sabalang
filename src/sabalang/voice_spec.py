# 📌 音声操作の正規形（全実行系共通）
"""IR音声操作・dry-runアクション・音声サイドカー要求の正本。

各言語の実行系は、音声操作をここで定義する正規形へそろえてから
記録（dry-run）または音声サイドカーへ委譲（実接続）します。
フィールド名・順序・既定値・エラー文は VOICE_SIDECAR.md と
このモジュールが正本です。安全機構（speech上限、voice_recording
宣言、consent_notice、パス制限、キュー上限）は dry-run でも
検査し、接続状態の前提（参加中かどうか等）は実接続側の
サイドカーが最終判定します。
"""

import re
from typing import Any, Mapping

from .errors import SabaError
from .numfmt import canonical_number_text
from .paths import AUDIO_FILE_EXTENSIONS, validate_relative_path

# 📌 音声操作の一覧（この順序を文書・エラー文でも使う）
VOICE_ACTIONS = (
    "join_voice", "leave_voice", "play", "speak",
    "pause_playback", "resume_playback", "stop_playback",
    "start_recording", "stop_recording",
    "start_video", "stop_video",
)
# 💡 音声系の組み込み（式として使う）
VOICE_BUILTINS = ("tts_speakers", "transcribe_file",
                  "delete_recording")
# 💡 サイドカーが受け付ける操作名のホワイトリスト
SIDECAR_OPERATIONS = VOICE_ACTIONS + VOICE_BUILTINS + (
    "voice_status",)

AUDIO_EXTENSIONS = {".mp3", ".wav", ".ogg", ".opus", ".m4a",
                    ".flac", ".webm"}
VIDEO_EXTENSIONS = {".mp4", ".mov", ".webm", ".mkv"}
# 💡 映像送信を持たないサイドカー・実行系の明示エラー（全実行系共通）
VIDEO_UNSUPPORTED_ERROR = (
    "映像配信はこの音声サイドカーでは使えません。"
    "Rust単体版の saba-rust voice-sidecar を起動してください。")
VOICE_QUEUE_LIMIT = 20
SPEECH_LIMIT = 200
# 💡 speech宣言の上限（checkerと同じ）。サイドカーの絶対上限
SPEECH_MAX_CHARS = 2000

_MENTION_MARKUP = re.compile(r"<@[!&]?\d+>|<#\d+>")
_URL_TEXT = re.compile(r"https?://\S+")
_CUSTOM_EMOJI = re.compile(r"<a?:([A-Za-z0-9_]+):\d+>")
_ROLE_MENTION = re.compile(r"<@&(\d+)>")
_LANGUAGE_RE = re.compile(r"^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})?$")
_SNOWFLAKE_RE = re.compile(r"^[0-9]{1,25}$")

# 💡 操作ごとの許可オプション（正規形のフィールド順）
VOICE_OPTION_ORDER: dict[str, tuple[str, ...]] = {
    "join_voice": ("listen", "reason"),
    "leave_voice": (),
    "play": ("volume", "loop"),
    "speak": ("speaker", "rate", "volume"),
    "pause_playback": (),
    "resume_playback": (),
    "stop_playback": (),
    "start_recording": ("consent_notice", "notice_channel_id",
                        "max_seconds", "language", "transcribe",
                        "keep_recording"),
    "stop_recording": ("transcribe", "keep_recording"),
    "start_video": ("loop",),
    "stop_video": (),
}


# 📌 読み上げ用テキスト整形（本体実行系と共通）
def clean_speech_text(text: str,
                      limit: int | None = SPEECH_LIMIT) -> str:
    """読み上げ用に文章を整える。メンションやURLはそのまま読まない。"""
    text = _CUSTOM_EMOJI.sub(r"\1", text)
    text = _MENTION_MARKUP.sub("メンション", text)
    text = _URL_TEXT.sub("リンク", text)
    text = text.replace("@everyone", "全員").replace(
        "@here", "ここにいる人")
    text = " ".join(text.split())
    if limit is not None and len(text) > limit:
        text = text[:limit] + "、以下省略"
    return text


# 📌 メンション無効化（本体実行系と共通）
def sanitize_mentions(text: str,
                      allowed: frozenset | set = frozenset()) -> str:
    """@everyone / @here / ロールメンションを既定で無効化する。"""
    if "@" not in text:
        return text
    if "everyone" not in allowed:
        text = text.replace("@everyone", "@\u200beveryone")
        text = text.replace("@here", "@\u200bhere")
    if "roles" not in allowed:
        text = _ROLE_MENTION.sub("<@\u200b&\\1>", text)
    return text


# 📌 読み上げの分割（extras.split_speech と同じ手順）
def split_speech(text: str, limit: int) -> list[str]:
    """文章を上限以内へ分ける。句読点・空白の位置を優先する。"""
    if len(text) <= limit:
        return [text] if text else []
    chunks: list[str] = []
    rest = text
    while len(rest) > limit:
        window = rest[:limit]
        cut = -1
        for mark in ("。", "！", "？", "!", "?", "、", " ", "\n"):
            found = window.rfind(mark)
            if found > cut:
                cut = found
        if cut < limit // 3:
            cut = limit - 1
        chunks.append(rest[:cut + 1].strip())
        rest = rest[cut + 1:].strip()
    if rest:
        chunks.append(rest)
    return [chunk for chunk in chunks if chunk]


# 💡 数値かどうか（真偽値は数値として扱わない）
def _is_number(value: Any) -> bool:
    return isinstance(value, (int, float)) and not isinstance(
        value, bool)


def _to_text(value: Any) -> str:
    if value is None:
        return ""
    if value is True:
        return "true"
    if value is False:
        return "false"
    if isinstance(value, (int, float)):
        return canonical_number_text(value)
    return str(value)


# 💡 チャンネル値からIDを取り出す（辞書・文字列・オブジェクト対応）
def channel_id_of(value: Any) -> str:
    if isinstance(value, dict):
        return _to_text(value.get("id"))
    if isinstance(value, str):
        return value
    return _to_text(getattr(value, "id", ""))


# 💡 チャンネルの要約（状態表示用。循環参照を作らない）
def channel_summary(value: Any) -> dict[str, Any] | None:
    if value is None:
        return None
    if isinstance(value, dict):
        members = value.get("members") or []
        return {
            "id": _to_text(value.get("id")),
            "name": _to_text(value.get("name")),
            "type": _to_text(value.get("type") or "voice"),
            "members": [member_summary(m) for m in members],
            "member_count": max(
                len(members),
                int(value.get("member_count") or 0)),
        }
    members = getattr(value, "members", None) or []
    return {
        "id": _to_text(getattr(value, "id", "")),
        "name": _to_text(getattr(value, "name", "")),
        "type": _to_text(getattr(value, "type", "") or "voice"),
        "members": [member_summary(m) for m in members],
        "member_count": max(
            len(members),
            int(getattr(value, "member_count", 0) or 0)),
    }


# 💡 メンバーの要約（VC参加者一覧用）
def member_summary(value: Any) -> dict[str, Any]:
    if isinstance(value, dict):
        return {
            "id": _to_text(value.get("id")),
            "name": _to_text(value.get("name")
                             or value.get("display_name")),
            "bot": bool(value.get("bot")),
        }
    return {
        "id": _to_text(getattr(value, "id", "")),
        "name": _to_text(getattr(value, "name", "")
                         or getattr(value, "display_name", "")),
        "bot": bool(getattr(value, "bot", False)),
    }


# 📌 音声状態の初期値（voice.connected 等の正規形）
def initial_voice_status() -> dict[str, Any]:
    return {
        "connected": False,
        "playing": False,
        "paused": False,
        "channel": None,
        "queue_count": 0,
        "current": "",
        "recording": False,
        "transcribing": False,
        "listening": False,
        "streaming": False,
        "stream": "",
    }


# 💡 状態へ再生キューを反映する内部項目は状態辞書へ混ぜない。
# 💡 キューの中身は実行系側で別に保持し、ここでは件数と現在だけ保つ
def apply_voice_action(status: dict[str, Any],
                       queue: list[str],
                       action: dict[str, Any]) -> None:
    """正規アクション1件を音声状態の写しへ反映する。

    dry-runと実接続の状態表示をそろえるための決定的な遷移です。
    実接続ではサイドカーの voice_status が正であり、これは
    委譲直後の表示を更新するための近似です。
    """
    name = action.get("name")
    options = action.get("options") or {}
    if name == "join_voice":
        listen = bool(options.get("listen"))
        if status.get("connected") and bool(
                status.get("listening")) != listen:
            # 💡 受信有無の切替は入り直しになるため再生は破棄する
            queue.clear()
            status["current"] = ""
            status["paused"] = False
        status["connected"] = True
        status["listening"] = listen
        channel = action.get("_channel")
        if channel is not None:
            status["channel"] = channel_summary(channel)
        elif status.get("channel") is None:
            status["channel"] = {
                "id": _to_text(action.get("channel_id")),
                "name": "", "type": "voice", "members": []}
        else:
            status["channel"]["id"] = _to_text(
                action.get("channel_id"))
    elif name == "leave_voice":
        queue.clear()
        status.update(initial_voice_status())
    elif name in {"play", "speak"}:
        title = _to_text((action.get("args") or [""])[0])
        if not status.get("current"):
            status["current"] = title
        else:
            queue.append(title)
    elif name == "pause_playback":
        if status.get("current"):
            status["paused"] = True
    elif name == "resume_playback":
        status["paused"] = False
    elif name == "stop_playback":
        queue.clear()
        status["current"] = ""
        status["paused"] = False
    elif name == "start_recording":
        status["recording"] = True
    elif name == "stop_recording":
        status["recording"] = False
        status["transcribing"] = False
    elif name == "start_video":
        status["streaming"] = True
        status["stream"] = _to_text((action.get("args") or [""])[0])
    elif name == "stop_video":
        status["streaming"] = False
        status["stream"] = ""
    status["queue_count"] = len(queue)
    status["playing"] = bool(status.get("current")) and not bool(
        status.get("paused"))


# 💡 許可されていないオプションを黙って落とさない
def _check_option_keys(name: str, options: Mapping[str, Any],
                       line: int) -> None:
    allowed = VOICE_OPTION_ORDER[name]
    # 💡 start_recording の notice_channel は入力側の名前で、
    # 💡 正規形では notice_channel_id へ寄せる
    input_allowed = set(allowed)
    if name == "start_recording":
        input_allowed.add("notice_channel")
    for key in options:
        if key not in input_allowed:
            raise SabaError(
                f"{name} に {key} は書けません。使えるのは "
                + ("、".join(sorted(input_allowed))
                   if input_allowed else "なし")
                + " です。", line)


# 💡 play のパス検査（本体実行系と同じエラー文）
def check_audio_path(text: str, line: int) -> None:
    if "://" in text or text.startswith(("http:", "https:")):
        raise SabaError(
            "play ではURLを再生できません。Botフォルダへ置いた"
            "音声ファイルの相対パスを指定してください。", line)
    if (not text or text.startswith(("/", "~"))
            or ".." in text.replace("\\", "/").split("/")):
        raise SabaError(
            "play のパスはBotフォルダ内の相対パスにしてください"
            "（例: audio/chime.mp3）。", line)
    suffix = "." + text.rsplit(".", 1)[-1].lower() \
        if "." in text else ""
    if suffix not in AUDIO_EXTENSIONS:
        raise SabaError(
            "play できるのは mp3、wav、ogg、opus、m4a、flac、"
            "webm ファイルです。", line)


# 💡 start_video のパス検査（playと同じ安全側の決め）
def check_video_path(text: str, line: int) -> None:
    if "://" in text or text.startswith(("http:", "https:")):
        raise SabaError(
            "start_video ではURLを配信できません。Botフォルダへ"
            "置いた動画ファイルの相対パスを指定してください。", line)
    if (not text or text.startswith(("/", "~"))
            or ".." in text.replace("\\", "/").split("/")):
        raise SabaError(
            "start_video のパスはBotフォルダ内の相対パスに"
            "してください（例: video/clip.mp4）。", line)
    suffix = "." + text.rsplit(".", 1)[-1].lower() \
        if "." in text else ""
    if suffix not in VIDEO_EXTENSIONS:
        raise SabaError(
            "start_video できるのは mp4、mov、webm、mkv "
            "ファイルです。", line)


# 💡 speak の上限（bot宣言 speech と SABA_TTS_MAX_CHARS）
def speech_limit(bot: Mapping[str, Any],
                 environ: Mapping[str, str] | None,
                 line: int) -> int:
    limit = bot.get("speech_max_chars", SPEECH_LIMIT)
    if not _is_number(limit) or not 1 <= int(limit) <= SPEECH_MAX_CHARS:
        limit = SPEECH_LIMIT
    limit = int(limit)
    raw = str((environ or {}).get(
        "SABA_TTS_MAX_CHARS", "") or "").strip()
    if raw:
        try:
            value = int(raw)
        except ValueError:
            raise SabaError(
                "環境変数 SABA_TTS_MAX_CHARS は整数に"
                "してください。", line) from None
        if not 1 <= value <= SPEECH_MAX_CHARS:
            raise SabaError(
                "環境変数 SABA_TTS_MAX_CHARS は1〜2000に"
                "してください。", line)
        limit = value
    return limit


# 📌 音声操作を正規アクション列へそろえる
def normalize_voice_action(
        name: str, guild_id: str, args: list[Any],
        options: Mapping[str, Any], *,
        bot: Mapping[str, Any] | None = None,
        environ: Mapping[str, str] | None = None,
        notice_channel: Any = None,
        queue_count: int = 0,
        line: int = 1) -> list[dict[str, Any]]:
    """音声操作1文を正規アクションの列にする。

    speak の分割と start_recording の告知送信は、ここで
    複数アクションへ展開します。返る各要素は
    {kind, name, guild_id, channel_id, args, options} の順で、
    告知だけは通常の send アクション {kind, text, channel} です。
    join_voice には状態更新用の _channel が付く場合がありますが、
    記録・送信の前に実行系が取り除いてください。
    """
    bot = bot or {}
    options = dict(options or {})
    if name not in VOICE_ACTIONS:
        raise SabaError(
            f"音声操作に対応していません: {name}", line)
    _check_option_keys(name, options, line)
    if not guild_id:
        raise SabaError(
            f"{name} はサーバー内だけで使えます。", line)
    intents = bot.get("intents")
    if intents is not None and "guild_voice_states" not in intents:
        raise SabaError(
            f"{name} には bot 宣言の intents に "
            "guild_voice_states が必要です。", line)

    def action(channel_id: Any, action_args: list[Any],
               action_options: dict[str, Any]
               ) -> dict[str, Any]:
        return {
            "kind": "action",
            "name": name,
            "guild_id": guild_id,
            "channel_id": channel_id,
            "args": action_args,
            "options": action_options,
        }

    if name == "join_voice":
        channel = args[0] if args else None
        if channel is None:
            raise SabaError(
                "参加先のボイスチャンネルがありません。"
                "先にVCへ入ってから実行してください。", line)
        channel_type = ""
        is_voice = False
        if isinstance(channel, dict):
            channel_type = _to_text(channel.get("type"))
            is_voice = bool(channel.get("voice")) or (
                channel_type in {"voice", "stage_voice"})
        else:
            channel_type = _to_text(getattr(channel, "type", ""))
            is_voice = bool(getattr(channel, "voice", False)) or (
                channel_type in {"voice", "stage_voice"})
        if not is_voice:
            raise SabaError(
                "join_voice にはボイスチャンネルが必要です。"
                "member.voice_channel や voice_channel 型の"
                "オプションを使ってください。", line)
        listen = bool(options.get("listen", False))
        if listen and not bot.get("voice_recording"):
            raise SabaError(
                "join_voice listen には bot 宣言の "
                "voice_recording enabled が必要です。"
                "音声受信は明示opt-inのときだけ有効になります。",
                line)
        result = action(channel_id_of(channel),
                        [channel_id_of(channel)],
                        {"listen": listen,
                         "reason": _to_text(
                             options.get("reason", ""))})
        result["_channel"] = channel
        return [result]

    if name in {"leave_voice", "pause_playback",
                "resume_playback", "stop_playback", "stop_video"}:
        return [action(None, [], {})]

    if name == "start_video":
        text = _to_text(args[0] if args else "").strip()
        check_video_path(text, line)
        return [action(None, [text], {
            "loop": bool(options.get("loop", False))})]

    if name in {"play", "speak"}:
        if queue_count >= VOICE_QUEUE_LIMIT:
            raise SabaError(
                f"再生キューがいっぱいです"
                f"（{VOICE_QUEUE_LIMIT}件まで）。"
                "stop_playback で止めるか、終わるまで"
                "待ってください。", line)
        volume = options.get("volume", 1)
        if not _is_number(volume) or not 0 <= volume <= 2:
            raise SabaError(
                "volume は0〜2にしてください。", line)
        volume = float(volume)
        if name == "play":
            text = _to_text(args[0] if args else "").strip()
            check_audio_path(text, line)
            return [action(None, [text], {
                "volume": volume,
                "loop": bool(options.get("loop", False))})]
        text = sanitize_mentions(clean_speech_text(
            _to_text(args[0] if args else ""), limit=None))
        if not text:
            raise SabaError("speak の文章が空です。", line)
        rate = options.get("rate", 1)
        if not _is_number(rate) or not 0.5 <= rate <= 2:
            raise SabaError("rate は0.5〜2にしてください。", line)
        speaker = options.get("speaker")
        if speaker is not None:
            if (not _is_number(speaker)
                    or not float(speaker).is_integer()
                    or not 0 <= speaker <= 10000):
                raise SabaError(
                    "speaker は0〜10000の整数にしてください。", line)
            speaker = int(speaker)
        limit = speech_limit(bot, environ, line)
        on_exceed = _to_text(bot.get("speech_on_exceed") or "error")
        if len(text) > limit and on_exceed == "error":
            raise SabaError(
                f"speak の文章は{limit}文字以内にしてください。"
                "上限は bot 宣言の speech { max_chars 数値 } か"
                "環境変数 SABA_TTS_MAX_CHARS で変えられ、"
                "on_exceed split / truncate も選べます。", line)
        if on_exceed == "truncate":
            chunks = [text[:limit]]
        elif on_exceed == "split":
            chunks = split_speech(text, limit)
        else:
            chunks = [text]
        if queue_count + len(chunks) > VOICE_QUEUE_LIMIT:
            raise SabaError(
                f"再生キューがいっぱいです"
                f"（{VOICE_QUEUE_LIMIT}件まで）。"
                "stop_playback で止めるか、終わるまで"
                "待ってください。", line)
        return [action(None, [chunk], {
            "speaker": speaker, "rate": float(rate),
            "volume": volume}) for chunk in chunks]

    if name == "start_recording":
        if not bot.get("voice_recording"):
            raise SabaError(
                "start_recording には bot 宣言の "
                "voice_recording enabled が必要です。"
                "録音は既定で無効です。", line)
        if "consent_notice" not in options:
            raise SabaError(
                "start_recording には consent_notice が必要です"
                "（例: start_recording consent_notice "
                "\"録音を開始します\" max_seconds 60）。"
                "参加者への告知なしに録音はできません。", line)
        notice = sanitize_mentions(
            _to_text(options.get("consent_notice", "")).strip())
        if not 1 <= len(notice) <= 500:
            raise SabaError(
                "consent_notice は1〜500文字にしてください。", line)
        max_seconds = options.get("max_seconds", 60)
        if (not _is_number(max_seconds)
                or not float(max_seconds).is_integer()
                or not 1 <= max_seconds <= 600):
            raise SabaError(
                "max_seconds は1〜600の整数にしてください。", line)
        language = _to_text(options.get("language", "")).strip()
        _check_language(language, line)
        target = options.get("notice_channel", notice_channel)
        if target is None:
            target_id = _to_text(options.get("notice_channel_id"))
        else:
            target_id = channel_id_of(target)
        if not target_id:
            raise SabaError(
                "録音の告知先チャンネルがありません。"
                "notice_channel で指定してください。", line)
        # 💡 告知してから録音を始める（プライバシー配慮）。
        # 💡 告知送信は実行系の通常送信で、サイドカーは送らない
        return [
            {"kind": "send", "text": notice, "channel": target_id},
            action(None, [], {
                "consent_notice": notice,
                "notice_channel_id": target_id,
                "max_seconds": int(max_seconds),
                "language": language,
                "transcribe": bool(options.get("transcribe", False)),
                "keep_recording": bool(
                    options.get("keep_recording", False)),
            }),
        ]

    # 💡 stop_recording
    return [action(None, [], {
        "transcribe": bool(options.get("transcribe", False)),
        "keep_recording": bool(options.get("keep_recording", False)),
    })]


# 💡 言語コードの検査（whisper連携と同じ）
def _check_language(language: str, line: int) -> None:
    if language and not _LANGUAGE_RE.match(language):
        raise SabaError(
            "文字起こしの language は \"ja\" のような"
            "言語コードにしてください。", line)


# 📌 音声系組み込みの引数を正規形へそろえる
def normalize_voice_builtin(
        name: str, args: list[Any], *,
        bot: Mapping[str, Any] | None = None,
        line: int = 1) -> list[Any]:
    """tts_speakers / transcribe_file / delete_recording の正規引数。"""
    bot = bot or {}
    if name == "tts_speakers":
        if args:
            raise SabaError(
                "tts_speakers の引数の数が正しくありません。", line)
        return []
    if name == "transcribe_file":
        if len(args) not in {1, 2}:
            raise SabaError(
                "transcribe_file の引数の数が正しくありません。",
                line)
        source = args[0]
        if isinstance(source, dict):
            path = _to_text(source.get("path")
                            or source.get("filename"))
        elif isinstance(source, str):
            path = source
        else:
            path = _to_text(getattr(source, "path", "")
                            or getattr(source, "filename", ""))
        path = validate_relative_path(
            path, "transcribe_file", AUDIO_FILE_EXTENSIONS, line)
        options = args[1] if len(args) > 1 else {}
        if options is None:
            options = {}
        if not isinstance(options, dict):
            raise SabaError(
                "transcribe_file のオプションはレコードに"
                "してください。", line)
        for key in options:
            if key not in {"language", "prompt"}:
                raise SabaError(
                    f"transcribe_file に {key} は書けません。"
                    "使えるのは language、prompt です。", line)
        language = _to_text(options.get("language", "")).strip()
        _check_language(language, line)
        prompt = _to_text(options.get("prompt", ""))
        if len(prompt) > 2000:
            raise SabaError(
                "文字起こしの prompt は2000文字までに"
                "してください。", line)
        return [path, {"language": language, "prompt": prompt}]
    if name == "delete_recording":
        if len(args) != 1:
            raise SabaError(
                "delete_recording の引数の数が正しくありません。",
                line)
        if not bot.get("voice_recording"):
            raise SabaError(
                "delete_recording には bot 宣言の "
                "voice_recording enabled が必要です。", line)
        source = args[0]
        if isinstance(source, dict):
            path = _to_text(source.get("path"))
        elif isinstance(source, str):
            path = source
        else:
            path = _to_text(getattr(source, "path", ""))
        path = validate_relative_path(
            path, "delete_recording", AUDIO_FILE_EXTENSIONS, line)
        if not path.startswith("recordings/"):
            raise SabaError(
                "delete_recording できるのは recordings/ 配下の"
                "録音だけです。", line)
        return [path]
    raise SabaError(f"音声系の組み込みに対応していません: {name}",
                    line)


# 📌 録音・文字起こし結果の正規レコード
def recording_record(path: str, *, size: int = 44,
                     duration_seconds: float = 1,
                     channel: Any = None,
                     guild_id: str = "", guild_name: str = "",
                     member_count: int = 0,
                     transcribed: bool = False,
                     deleted: bool = False) -> dict[str, Any]:
    return {
        "path": path,
        "filename": path.replace("\\", "/").rsplit("/", 1)[-1],
        "size": size,
        "duration_seconds": duration_seconds,
        "channel": channel_summary(channel),
        "guild": {"id": guild_id, "name": guild_name}
        if guild_id else None,
        "member_count": member_count,
        "transcribed": transcribed,
        "deleted": deleted,
    }


def transcript_record(text: str, *, language: str = "",
                      duration_seconds: float = 0,
                      channel: Any = None,
                      guild_id: str = "", guild_name: str = "",
                      recording: Any = None) -> dict[str, Any]:
    return {
        "text": text,
        "language": language,
        "duration_seconds": duration_seconds,
        "member": None,
        "channel": channel_summary(channel),
        "guild": {"id": guild_id, "name": guild_name}
        if guild_id else None,
        "recording": recording,
    }


# 📌 サイドカー要求の検証（実接続側の最終防衛線）
def validate_sidecar_request(
        payload: Any, *, recording_enabled: bool = False,
        allowed_guild_ids: Any = None) -> dict[str, Any]:
    """HTTP JSON要求を検証し、正規形の要求辞書を返す。

    実行系が正規化済みでも、サイドカーは操作名・ID・値域を
    必ず再検査します。未知のフィールドは黙って落とさず拒否します。
    """
    if not isinstance(payload, dict):
        raise SabaError(
            "音声サイドカーへの要求はJSONオブジェクトに"
            "してください。")
    for key in payload:
        if key not in {"name", "guild_id", "channel_id", "args",
                       "options"}:
            raise SabaError(
                f"音声サイドカーの要求に {key} は書けません。"
                "使えるのは name、guild_id、channel_id、args、"
                "options です。")
    name = payload.get("name")
    if name not in SIDECAR_OPERATIONS:
        raise SabaError(
            f"音声サイドカーで使えない操作です: {name}。"
            "使えるのは " + "、".join(SIDECAR_OPERATIONS)
            + " です。")
    guild_id = payload.get("guild_id")
    channel_id = payload.get("channel_id")
    args = payload.get("args", [])
    options = payload.get("options", {})
    if not isinstance(args, list):
        raise SabaError("音声サイドカーの args は配列にしてください。")
    if not isinstance(options, dict):
        raise SabaError(
            "音声サイドカーの options はオブジェクトにしてください。")

    # 💡 話者一覧はサーバーに紐づかない
    if name == "tts_speakers":
        if args or options:
            raise SabaError(
                "tts_speakers には args と options を"
                "付けないでください。")
        return {"name": name, "guild_id": None,
                "channel_id": None, "args": [], "options": {}}
    if name in {"transcribe_file", "delete_recording"}:
        # 💡 ファイル操作もサーバー必須にし、許可サーバー制限を効かせる
        _check_guild_id(guild_id, allowed_guild_ids)
        if name == "delete_recording" and not recording_enabled:
            raise SabaError(
                "録音は音声サイドカー側で有効化されていません。"
                "SABA_VOICE_RECORDING_ENABLED=1 を"
                "設定してください。")
        normalized = normalize_voice_builtin(
            name, list(args),
            bot={"voice_recording": recording_enabled
                 or name == "transcribe_file"})
        return {"name": name, "guild_id": guild_id,
                "channel_id": None, "args": normalized,
                "options": {}}
    if name == "voice_status":
        _check_guild_id(guild_id, allowed_guild_ids)
        if args or options:
            raise SabaError(
                "voice_status には args と options を"
                "付けないでください。")
        return {"name": name, "guild_id": guild_id,
                "channel_id": None, "args": [], "options": {}}

    _check_guild_id(guild_id, allowed_guild_ids)
    # 💡 正規化を再実行して値域・宣言相当の検査を効かせる。
    # 💡 speech上限は宣言が分からないため絶対上限2000で検査する
    bot = {
        "intents": ["guild_voice_states"],
        "voice_recording": recording_enabled,
        "speech_max_chars": SPEECH_MAX_CHARS,
        "speech_on_exceed": "error",
    }
    if name == "join_voice":
        if not isinstance(channel_id, str) or not _SNOWFLAKE_RE.match(
                channel_id):
            raise SabaError(
                "channel_id はDiscordのチャンネルID（数字）に"
                "してください。")
        if options.get("listen") and not recording_enabled:
            raise SabaError(
                "録音は音声サイドカー側で有効化されていません。"
                "SABA_VOICE_RECORDING_ENABLED=1 を"
                "設定してください。")
        channel = {"id": channel_id, "name": "", "type": "voice",
                   "members": []}
        actions = normalize_voice_action(
            name, guild_id, [channel], options, bot=bot)
        if args != [channel_id]:
            raise SabaError(
                "join_voice の args は [channel_id] に"
                "してください。")
    elif name == "start_recording":
        if not recording_enabled:
            raise SabaError(
                "録音は音声サイドカー側で有効化されていません。"
                "SABA_VOICE_RECORDING_ENABLED=1 を"
                "設定してください。")
        if "notice_channel" in options:
            raise SabaError(
                "start_recording に notice_channel は書けません。"
                "使えるのは consent_notice、notice_channel_id、"
                "max_seconds、language、transcribe、"
                "keep_recording です。")
        actions = normalize_voice_action(
            name, guild_id, [], options, bot=bot)
        actions = [a for a in actions if a["kind"] == "action"]
        notice_id = actions[0]["options"]["notice_channel_id"]
        if not _SNOWFLAKE_RE.match(notice_id):
            raise SabaError(
                "notice_channel_id はDiscordのチャンネルID"
                "（数字）にしてください。")
        if args:
            raise SabaError(
                "start_recording の args は空にしてください。")
    else:
        actions = normalize_voice_action(
            name, guild_id, list(args), options, bot=bot)
        if channel_id is not None:
            raise SabaError(
                f"{name} の channel_id は null にしてください。")
    result = actions[0]
    result.pop("_channel", None)
    result.pop("kind", None)
    # 💡 要求の正規形は {name, guild_id, channel_id, args, options}
    return {
        "name": result["name"],
        "guild_id": result["guild_id"],
        "channel_id": result["channel_id"],
        "args": result["args"],
        "options": result["options"],
    }


# 💡 サーバーIDと許可サーバー制限の検査
def _check_guild_id(guild_id: Any,
                    allowed_guild_ids: Any) -> None:
    if not isinstance(guild_id, str) or not _SNOWFLAKE_RE.match(
            guild_id):
        raise SabaError(
            "guild_id はDiscordのサーバーID（数字）に"
            "してください。")
    if allowed_guild_ids and guild_id not in {
            str(v) for v in allowed_guild_ids}:
        raise SabaError(
            "このサーバーでは音声サイドカーを使えません。")
