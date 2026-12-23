# 📌 エラー型
"""行番号付き日本語エラー。"""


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
