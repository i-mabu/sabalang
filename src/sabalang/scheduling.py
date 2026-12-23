# 📌 定時実行の時刻計算
"""daily / every の次回実行時刻を求める。"""

from datetime import datetime, time, timedelta, timezone
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

from . import ast_nodes as ast


def load_timezone(name: str) -> ZoneInfo | None:
    """タイムゾーン名を読み込む。使えない名前は None。"""
    try:
        return ZoneInfo(name)
    except (ZoneInfoNotFoundError, ValueError):
        return None


def parse_daily_time(text: str) -> time | None:
    """HH:MM 形式を時刻へ変換する。形が違う場合は None。"""
    parts = text.split(":")
    if len(parts) != 2:
        return None
    try:
        hour, minute = int(parts[0]), int(parts[1])
    except ValueError:
        return None
    if len(parts[0]) != 2 or len(parts[1]) != 2:
        return None
    if not 0 <= hour <= 23 or not 0 <= minute <= 59:
        return None
    return time(hour=hour, minute=minute)


def next_daily(after: datetime, decl: ast.ScheduleDecl) -> datetime:
    """after より後で最初に来る daily の実行時刻（UTCで返す）。"""
    tz = load_timezone(decl.timezone_name) or timezone.utc
    at = parse_daily_time(decl.time_text) or time(0, 0)
    local_after = after.astimezone(tz)
    candidate = datetime.combine(local_after.date(), at, tzinfo=tz)
    if candidate <= local_after:
        candidate += timedelta(days=1)
    return candidate.astimezone(timezone.utc)


def next_run(after: datetime, decl: ast.ScheduleDecl) -> datetime:
    """after を基準に次回実行時刻を求める（UTCで返す）。"""
    if decl.kind == "daily":
        return next_daily(after, decl)
    return after.astimezone(timezone.utc) + timedelta(
        seconds=decl.interval_seconds)


def advance_due(due: datetime, decl: ast.ScheduleDecl) -> datetime:
    """実行済みの due から次の実行時刻を求める。"""
    if decl.kind == "daily":
        return next_daily(due, decl)
    return due + timedelta(seconds=decl.interval_seconds)
