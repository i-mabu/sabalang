# 📌 ロギング基盤
"""レベル・形式・出力先をそろえた構造化ロギング。

既定は標準エラーへ text 形式。環境変数 SABA_LOG_LEVEL /
SABA_LOG_FORMAT / SABA_LOG_FILE で上書きできる。トークンら
しき文字列と認証情報は出力前に伏せる。
"""

import logging
import os
import re
import sys
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Mapping

from .numfmt import canonical_json_dumps

# 📌 レベルと形式
LOG_LEVELS = ("debug", "info", "warn", "error")
LOG_FORMATS = ("text", "json")
_LEVEL_VALUES = {
    "debug": logging.DEBUG,
    "info": logging.INFO,
    "warn": logging.WARNING,
    "warning": logging.WARNING,
    "error": logging.ERROR,
}

# 📌 伏せる文字列
_TOKEN_LIKE = re.compile(
    r"(?:[A-Za-z0-9_-]{24,}\.[A-Za-z0-9_-]{6,}\.[A-Za-z0-9_-]{27,}"
    r"|mfa\.[A-Za-z0-9_-]{20,})")
_AUTH_LIKE = re.compile(
    r"(?i)\b(authorization|bearer|api[-_]?key|token|secret|password)"
    r"(\s*[:=]\s*|\s+)([^\s,;]+)")


def redact(text: str) -> str:
    """トークン・認証情報らしき部分を伏せる。"""
    text = _TOKEN_LIKE.sub("***", text)
    return _AUTH_LIKE.sub(lambda m: f"{m.group(1)}{m.group(2)}***", text)


def normalize_level(name: str) -> str | None:
    """レベル名を debug / info / warn / error へそろえる。"""
    lowered = str(name).strip().lower()
    if lowered == "warning":
        return "warn"
    return lowered if lowered in LOG_LEVELS else None


# 📌 形式化
class _TextFormatter(logging.Formatter):
    """text 形式: 時刻 レベル [名前] 本文。"""

    def format(self, record: logging.LogRecord) -> str:
        stamp = datetime.fromtimestamp(
            record.created, timezone.utc).astimezone().isoformat(
                timespec="seconds")
        level = record.levelname.lower()
        if level == "warning":
            level = "warn"
        return redact(
            f"{stamp} {level} [{record.name}] {record.getMessage()}")


class _JsonFormatter(logging.Formatter):
    """json 形式: 1行1レコードのJSON。"""

    def format(self, record: logging.LogRecord) -> str:
        level = record.levelname.lower()
        if level == "warning":
            level = "warn"
        payload: dict[str, Any] = {
            "time": datetime.fromtimestamp(
                record.created, timezone.utc).isoformat(
                    timespec="seconds"),
            "level": level,
            "logger": record.name,
            "message": redact(record.getMessage()),
        }
        extra = getattr(record, "saba_extra", None)
        if isinstance(extra, dict) and extra:
            payload.update(extra)
        # 💡 数値は正準表記（1.0は1、指数はJSと同じ形）
        return canonical_json_dumps(payload)


def configure_logging(
        level: str = "info", format_name: str = "text",
        env: Mapping[str, str] | None = None,
        stream: Any = None) -> logging.Logger:
    """sabalang ロガーを設定して返す。何度呼んでもよい。"""
    environ = os.environ if env is None else env
    chosen_level = normalize_level(
        environ.get("SABA_LOG_LEVEL", "") or level) or "info"
    chosen_format = (
        environ.get("SABA_LOG_FORMAT", "") or format_name).strip().lower()
    if chosen_format not in LOG_FORMATS:
        chosen_format = "text"
    logger = logging.getLogger("sabalang")
    logger.setLevel(_LEVEL_VALUES[chosen_level])
    logger.propagate = False
    for handler in list(logger.handlers):
        logger.removeHandler(handler)
        handler.close()
    formatter: logging.Formatter = (
        _JsonFormatter() if chosen_format == "json" else _TextFormatter())
    console = logging.StreamHandler(stream or sys.stderr)
    console.setFormatter(formatter)
    logger.addHandler(console)
    log_file = environ.get("SABA_LOG_FILE", "").strip()
    if log_file:
        # 💡 ファイル出力は大きさで回す（5MB × 3世代）
        path = Path(log_file).expanduser()
        try:
            from logging.handlers import RotatingFileHandler

            path.parent.mkdir(parents=True, exist_ok=True)
            file_handler = RotatingFileHandler(
                path, maxBytes=5_000_000, backupCount=3,
                encoding="utf-8")
            file_handler.setFormatter(formatter)
            logger.addHandler(file_handler)
        except OSError:
            logger.warning(
                "ログファイル %s へ書けません。標準エラーだけへ"
                "出します。", path)
    return logger


def get_logger(name: str = "sabalang") -> logging.Logger:
    """名前付きロガーを返す（未設定なら既定で設定する）。"""
    root = logging.getLogger("sabalang")
    if not root.handlers:
        configure_logging()
    if name == "sabalang" or name.startswith("sabalang."):
        return logging.getLogger(name)
    return logging.getLogger(f"sabalang.{name}")


def log_message(level: str, text: str, name: str = "sabalang",
                extra: dict[str, Any] | None = None) -> None:
    """レベル付きで1件記録する。"""
    chosen = normalize_level(level) or "info"
    logger = get_logger(name)
    logger.log(_LEVEL_VALUES[chosen], "%s", text,
               extra={"saba_extra": extra or {}})
