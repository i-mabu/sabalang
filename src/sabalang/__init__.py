# 📌 パッケージ公開API
"""SabaLang: Discordbot専用言語。"""

from .checker import CheckResult, check_program
from .errors import SabaError
from .fake import (
    FakeAttachment,
    FakeAuditLogEntry,
    FakeAutoModExecution,
    FakeAutoModRule,
    FakeChannel,
    FakeDiscord,
    FakeEmoji,
    FakeForumTag,
    FakeGuild,
    FakeInvite,
    FakeMember,
    FakeMentionable,
    FakeMessage,
    FakePoll,
    FakePollAnswer,
    FakePresence,
    FakeReaction,
    FakeRole,
    FakeScheduledEvent,
    FakeSoundboardSound,
    FakeStageInstance,
    FakeSticker,
    FakeThread,
    FakeTrack,
    FakeUser,
    FakeVoiceState,
    FakeWebhook,
)
from .ops import (
    DoctorCheck,
    ErrorNotifier,
    TestCaseResult,
    TestReport,
    create_project,
    run_doctor,
    run_tests,
)
from .loader import ProgramReloader, load_program
from .logbook import configure_logging, get_logger, log_message
from .media import LocalFile
from .parser import parse_source
from .stt import Recording, SpeechToText, Transcript
from .store import MemoryStore, SqliteStore
from .tts import TextToSpeech

__version__ = "0.17.0"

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
