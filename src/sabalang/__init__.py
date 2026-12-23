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
from .parser import parse_source

__version__ = "0.3.0"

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
    "SabaError",
    "__version__",
    "check_program",
    "parse_source",
]
