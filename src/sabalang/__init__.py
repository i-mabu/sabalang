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
from .parser import parse_source
from .store import MemoryStore, SqliteStore
from .tts import TextToSpeech

__version__ = "0.10.0"

__all__ = [
    "CheckResult",
    "FakeAttachment",
    "FakeAuditLogEntry",
    "FakeAutoModExecution",
    "FakeAutoModRule",
    "FakeChannel",
    "FakeDiscord",
    "FakeEmoji",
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
    "FakeSticker",
    "FakeThread",
    "FakeTrack",
    "FakeUser",
    "FakeVoiceState",
    "FakeWebhook",
    "MemoryStore",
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
]
