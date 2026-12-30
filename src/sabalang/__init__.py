# 📌 パッケージ公開API
"""SabaLang: Discordbot専用言語。"""

from typing import Any

__version__ = "0.37.1"

# 💡 公開名と読み込み先。import sabalang だけでは重い部品を
# 読まず、名前を使ったときに初めて読み込む（起動を軽くするため）
_LAZY: dict[str, tuple[str, str]] = {
    "CheckResult": (".checker", "CheckResult"),
    "check_program": (".checker", "check_program"),
    "SabaError": (".errors", "SabaError"),
    "FakeAttachment": (".fake", "FakeAttachment"),
    "FakeAuditLogEntry": (".fake", "FakeAuditLogEntry"),
    "FakeAutoModExecution": (".fake", "FakeAutoModExecution"),
    "FakeAutoModRule": (".fake", "FakeAutoModRule"),
    "FakeChannel": (".fake", "FakeChannel"),
    "FakeDiscord": (".fake", "FakeDiscord"),
    "FakeEmoji": (".fake", "FakeEmoji"),
    "FakeForumTag": (".fake", "FakeForumTag"),
    "FakeGuild": (".fake", "FakeGuild"),
    "FakeInvite": (".fake", "FakeInvite"),
    "FakeMember": (".fake", "FakeMember"),
    "FakeMentionable": (".fake", "FakeMentionable"),
    "FakeMessage": (".fake", "FakeMessage"),
    "FakePoll": (".fake", "FakePoll"),
    "FakePollAnswer": (".fake", "FakePollAnswer"),
    "FakePresence": (".fake", "FakePresence"),
    "FakeReaction": (".fake", "FakeReaction"),
    "FakeRole": (".fake", "FakeRole"),
    "FakeScheduledEvent": (".fake", "FakeScheduledEvent"),
    "FakeSoundboardSound": (".fake", "FakeSoundboardSound"),
    "FakeStageInstance": (".fake", "FakeStageInstance"),
    "FakeSticker": (".fake", "FakeSticker"),
    "FakeThread": (".fake", "FakeThread"),
    "FakeTrack": (".fake", "FakeTrack"),
    "FakeUser": (".fake", "FakeUser"),
    "FakeVoiceState": (".fake", "FakeVoiceState"),
    "FakeWebhook": (".fake", "FakeWebhook"),
    "DoctorCheck": (".ops", "DoctorCheck"),
    "ErrorNotifier": (".ops", "ErrorNotifier"),
    "TestCaseResult": (".ops", "TestCaseResult"),
    "TestReport": (".ops", "TestReport"),
    "create_project": (".ops", "create_project"),
    "run_doctor": (".ops", "run_doctor"),
    "run_tests": (".ops", "run_tests"),
    "ProgramReloader": (".loader", "ProgramReloader"),
    "load_program": (".loader", "load_program"),
    "configure_logging": (".logbook", "configure_logging"),
    "get_logger": (".logbook", "get_logger"),
    "log_message": (".logbook", "log_message"),
    "LocalFile": (".media", "LocalFile"),
    "parse_source": (".parser", "parse_source"),
    "Recording": (".stt", "Recording"),
    "SpeechToText": (".stt", "SpeechToText"),
    "Transcript": (".stt", "Transcript"),
    "MemoryStore": (".store", "MemoryStore"),
    "SqliteStore": (".store", "SqliteStore"),
    "TextToSpeech": (".tts", "TextToSpeech"),
}

__all__ = [
    "CheckResult",
    "FakeAttachment",
    "FakeAuditLogEntry",
    "FakeAutoModExecution",
    "FakeAutoModRule",
    "FakeChannel",
    "FakeDiscord",
    "FakeEmoji",
    "FakeForumTag",
    "FakeGuild",
    "FakeInvite",
    "FakeMember",
    "FakeMentionable",
    "FakeMessage",
    "FakePoll",
    "FakePollAnswer",
    "FakePresence",
    "FakeReaction",
    "FakeRole",
    "FakeScheduledEvent",
    "FakeSoundboardSound",
    "FakeStageInstance",
    "FakeSticker",
    "FakeThread",
    "FakeTrack",
    "FakeUser",
    "FakeVoiceState",
    "FakeWebhook",
    "LocalFile",
    "MemoryStore",
    "Recording",
    "SpeechToText",
    "Transcript",
    "SabaError",
    "SqliteStore",
    "TextToSpeech",
    "__version__",
    "DoctorCheck",
    "check_program",
    "parse_source",
    "ErrorNotifier",
    "TestCaseResult",
    "TestReport",
    "create_project",
    "run_doctor",
    "run_tests",
    "ProgramReloader",
    "load_program",
    "configure_logging",
    "get_logger",
    "log_message",
]


# 📌 遅延読み込み
def __getattr__(name: str) -> Any:
    target = _LAZY.get(name)
    if target is None:
        raise AttributeError(
            f"module {__name__!r} has no attribute {name!r}")
    from importlib import import_module

    module = import_module(target[0], __name__)
    value = getattr(module, target[1])
    globals()[name] = value
    return value


# 📌 補完・dir 用の一覧
def __dir__() -> list[str]:
    return sorted(set(globals()) | set(__all__))
