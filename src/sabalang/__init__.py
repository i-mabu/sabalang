# 📌 パッケージ公開API
"""SabaLang: Discordbot専用言語。"""

from .checker import CheckResult, check_program
from .errors import SabaError
from .fake import FakeDiscord
from .parser import parse_source

__version__ = "0.1.0"

__all__ = [
    "CheckResult",
    "FakeDiscord",
    "SabaError",
    "__version__",
    "check_program",
    "parse_source",
]
