# 📌 Botフォルダ内相対パスの検証
"""添付・音声ファイルの相対パス検証（軽量モジュール）。

media.py（画像処理を含む重い読み込み）を避け、IR実行系と
音声仕様が起動時に読み込んでも負担にならない形にする。
安全機構として、URL・絶対パス・親参照・実行形式を拒否する。
"""

from .errors import SabaError

# 📌 拡張子の一覧
AUDIO_FILE_EXTENSIONS = {
    ".mp3", ".wav", ".ogg", ".opus", ".m4a", ".flac", ".webm"}
# 💡 実行形式は受け取り・送信のどちらでも扱わない
BLOCKED_EXTENSIONS = {
    ".exe", ".dll", ".bat", ".cmd", ".sh", ".ps1", ".msi", ".com",
    ".scr", ".jar", ".app", ".dmg", ".vbs", ".js", ".html", ".htm"}


# 💡 ファイル名から拡張子を取り出す
def extension_of(filename: str) -> str:
    name = str(filename or "").replace("\\", "/").rsplit("/", 1)[-1]
    # 🔐 Windowsは末尾のドット・空白を取り除き、":"以降を
    # 🔐 代替データストリームとして扱うため、実ファイル名側で判定する
    # 💡 （例: "a.exe." や "a.exe::$DATA" も ".exe" として扱う）
    name = name.split(":", 1)[0].rstrip(". ")
    if "." not in name:
        return ""
    return "." + name.rsplit(".", 1)[-1].lower()


# 🔐 Botフォルダ内の相対パスだけを受け付ける
def validate_relative_path(text: str, what: str,
                           extensions: set[str] | None = None,
                           line: int | None = None) -> str:
    cleaned = str(text or "").strip().replace("\\", "/")
    if "://" in cleaned or cleaned.startswith(("http:", "https:")):
        raise SabaError(
            f"{what} ではURLを使えません。Botフォルダへ置いた"
            "ファイルの相対パスを指定してください。", line)
    parts = [part for part in cleaned.split("/") if part not in {"", "."}]
    # 🔐 ":"はドライブ指定と代替データストリームの両方を指すため
    # 🔐 どの要素にあっても拒否する。末尾ドット・空白の要素も
    # 🔐 Windowsで別名へ丸められるため拒否する
    if (not parts or cleaned.startswith(("/", "~"))
            or ".." in parts or ":" in cleaned
            or any(part.endswith((".", " ")) for part in parts)):
        raise SabaError(
            f"{what} のパスはBotフォルダ内の相対パスにしてください"
            "（例: assets/cat.png）。", line)
    normalized = "/".join(parts)
    suffix = extension_of(normalized)
    if suffix in BLOCKED_EXTENSIONS:
        raise SabaError(
            f"{what} では実行形式のファイル（{suffix}）を"
            "扱えません。", line)
    if extensions is not None and suffix not in extensions:
        raise SabaError(
            f"{what} に使えるのは "
            + "、".join(sorted(extensions)) + " ファイルです。", line)
    return normalized
