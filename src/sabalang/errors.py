# 📌 エラー型
"""行番号付き日本語エラー。"""

import difflib
from collections.abc import Iterable


# 📌 打ち間違いの候補
def suggestion_suffix(name: str, candidates: Iterable[str]) -> str:
    """近い名前が1件だけある場合に「もしかして」案内を返す。

    候補が遠い場合は空文字列を返し、誤った案内を出さない。
    """
    # 💡 短い名前は似ていない候補を出しやすいため、基準を上げる
    cutoff = 0.6 if len(name) >= 5 else 0.75
    matches = difflib.get_close_matches(
        name, sorted(set(candidates)), n=1, cutoff=cutoff)
    if not matches:
        return ""
    return f"もしかして {matches[0]} ですか。"


class SabaError(Exception):
    """利用者へそのまま見せられるエラー。"""

    def __init__(
        self,
        message: str,
        line: int | None = None,
        filename: str | None = None,
    ) -> None:
        super().__init__(message)
        self.message = message
        self.line = line
        self.filename = filename

    def format(self) -> str:
        # 💡 場所が分かる場合はファイル名と行番号を先頭へ付ける
        if self.filename and self.line is not None:
            return f"{self.filename}:{self.line}: {self.message}"
        if self.line is not None:
            return f"{self.line}行目: {self.message}"
        if self.filename:
            return f"{self.filename}: {self.message}"
        return self.message

    def __str__(self) -> str:
        return self.format()
