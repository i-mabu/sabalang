# 📌 パッケージ公開API
"""SabaLang: Discordbot専用言語。"""

from .checker import CheckResult, check_program
from .errors import SabaError
from .fake import (
    FakeChannel,
    FakeDiscord,
    FakeGuild,
    FakeMember,
    FakeMessage,
    FakeReaction,
    FakeRole,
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

__version__ = "0.5.0"

__all__ = [
    "CheckResult",
    "FakeChannel",
    "FakeDiscord",
    "FakeGuild",
    "FakeMember",
    "FakeMessage",
    "FakeReaction",
    "FakeRole",
    "FakeUser",
    "FakeVoiceState",
    "MemoryStore",
    "SabaError",
    "SqliteStore",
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
