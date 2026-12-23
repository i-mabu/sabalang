# 📌 パッケージ公開API
"""SabaLang: Discordbot専用言語。"""

from .checker import CheckResult, check_program
from .errors import SabaError
from .fake import (
    FakeAttachment,
    FakeChannel,
    FakeDiscord,
    FakeGuild,
    FakeMember,
    FakeMentionable,
    FakeMessage,
    FakePoll,
    FakePollAnswer,
    FakeReaction,
    FakeRole,
    FakeTrack,
    FakeUser,
    FakeVoiceState,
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

__version__ = "0.9.0"

__all__ = [
    "CheckResult",
    "FakeAttachment",
    "FakeChannel",
    "FakeDiscord",
    "FakeGuild",
    "FakeMember",
    "FakeMentionable",
    "FakeMessage",
    "FakePoll",
    "FakePollAnswer",
    "FakeReaction",
    "FakeRole",
    "FakeTrack",
    "FakeUser",
    "FakeVoiceState",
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
