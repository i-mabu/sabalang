# 📌 ファイル読み込みと import
"""import を解決して複数ファイルを1つのプログラムへまとめる。

安全側の既定値:
- import は入口ファイルのあるフォルダ配下の .saba だけ
  （絶対パス・URL・フォルダ外への .. は不可）
- 循環 import はエラー。ファイル数と合計サイズに上限がある
- bot 宣言は入口ファイルに1つだけ。import 先には書けない
"""

import os
from dataclasses import fields, is_dataclass
from pathlib import Path
from typing import Any

from . import ast_nodes as ast
from .errors import SabaError
from .parser import parse_source

# 📌 上限
MAX_IMPORT_FILES = 50
MAX_SOURCE_BYTES = 2_000_000


def _tag_filename(node: Any, filename: str,
                  seen: set[int] | None = None) -> None:
    """構文木の各ノードへ由来ファイルを持たせる（エラー表示用）。"""
    visited = seen if seen is not None else set()
    if id(node) in visited:
        return
    visited.add(id(node))
    if is_dataclass(node):
        try:
            node.filename = filename  # type: ignore[attr-defined]
        except Exception:
            pass
        for field_decl in fields(node):
            _tag_filename(getattr(node, field_decl.name), filename,
                          visited)
    elif isinstance(node, (list, tuple)):
        for item in node:
            _tag_filename(item, filename, visited)
    elif isinstance(node, dict):
        for item in node.values():
            _tag_filename(item, filename, visited)


def parse_tagged(source: str, filename: str) -> ast.Program:
    """構文解析し、ノードへファイル名を付ける。"""
    program = parse_source(source, filename)
    _tag_filename(program, filename)
    program.filename = filename
    return program


def _merge_into(target: ast.Program, source: ast.Program) -> None:
    target.handlers.extend(source.handlers)
    target.commands.extend(source.commands)
    target.command_groups.extend(source.command_groups)
    target.context_menus.extend(source.context_menus)
    target.prefix_commands.extend(source.prefix_commands)
    target.modals.extend(source.modals)
    target.stores.extend(source.stores)
    target.schedules.extend(source.schedules)
    target.functions.extend(source.functions)
    target.histories.extend(source.histories)
    target.reminders.extend(source.reminders)
    for name in source.extensions:
        if name not in target.extensions:
            target.extensions.append(name)


def load_program(path_text: str | Path) -> ast.Program:
    """入口ファイルと import 先を読み、1つのプログラムを返す。"""
    entry = Path(path_text).expanduser()
    if not entry.is_file():
        raise SabaError(f"ファイル {path_text} が見つかりません。")
    entry = entry.resolve()
    root = entry.parent
    loaded: dict[Path, ast.Program] = {}
    order: list[Path] = []
    total_bytes = 0

    def load_one(path: Path, stack: list[Path],
                 importer: Path | None, line: int | None) -> ast.Program:
        nonlocal total_bytes
        if path in stack:
            chain = " → ".join(
                item.name for item in [*stack, path])
            raise SabaError(
                f"import が循環しています（{chain}）。",
                line, str(importer) if importer else str(path))
        if path in loaded:
            return loaded[path]
        if len(loaded) >= MAX_IMPORT_FILES:
            raise SabaError(
                f"import できるファイルは{MAX_IMPORT_FILES}件までです。",
                line, str(importer) if importer else str(path))
        try:
            raw = path.read_bytes()
        except OSError as exc:
            raise SabaError(
                f"ファイル {path} を読めませんでした。",
                line, str(importer) if importer else str(path)) from exc
        total_bytes += len(raw)
        if total_bytes > MAX_SOURCE_BYTES:
            raise SabaError(
                "ソースの合計が大きすぎます"
                f"（{MAX_SOURCE_BYTES}バイトまで）。",
                line, str(importer) if importer else str(path))
        try:
            source = raw.decode("utf-8-sig")
        except UnicodeDecodeError as exc:
            raise SabaError(
                f"ファイル {path.name} はUTF-8で書いてください。",
                line, str(importer) if importer else str(path)) from exc
        program = parse_tagged(source, str(path))
        loaded[path] = program
        order.append(path)
        merged = ast.Program(bot=program.bot, filename=str(path))
        _merge_into(merged, program)
        merged.extensions = list(program.extensions)
        for relative, import_line in program.imports:
            child = _resolve_import(
                relative, path, root, import_line)
            child_program = load_one(
                child, [*stack, path], path, import_line)
            if child_program.bot is not None:
                raise SabaError(
                    "import 先に bot 宣言は書けません。"
                    "bot 宣言は入口ファイルに1つだけ書いてください。",
                    import_line, str(path))
            _merge_into(merged, child_program)
        loaded[path] = merged
        return merged

    program = load_one(entry, [], None, None)
    program.filename = str(entry)
    program.entry_file = str(entry)
    program.source_files = [str(path) for path in order]
    return program


def _resolve_import(relative: str, importer: Path, root: Path,
                    line: int) -> Path:
    """import の相対パスを検査して解決する。"""
    def fail(message: str) -> SabaError:
        return SabaError(message, line, str(importer))

    text = relative.strip()
    if not text or "://" in text or text.startswith(("/", "\\", "~")):
        raise fail(
            "import には入口ファイルのあるフォルダ配下の相対パスを"
            "書いてください（例: import \"parts/commands.saba\"）。")
    if not text.endswith(".saba"):
        raise fail("import できるのは .saba ファイルだけです。")
    candidate = (importer.parent / text).resolve()
    if not candidate.is_relative_to(root):
        raise fail(
            "import は入口ファイルのあるフォルダ配下だけに"
            "してください。フォルダ外のファイルは読めません。")
    if not candidate.is_file():
        raise fail(f"import 先 {text} が見つかりません。")
    return candidate


# 📌 ホットリロード
class ProgramReloader:
    """ソースの変更を見張り、検査を通った版だけを渡す。

    壊れた版は採用せず、前の版で動き続ける。bot 宣言の
    intents・シャーディングが変わった場合は再起動が必要なため
    採用しない。
    """

    def __init__(self, entry_file: str | Path) -> None:
        self.entry_file = str(Path(entry_file).expanduser().resolve())
        self.program = load_program(self.entry_file)
        self._stamps = self._current_stamps(self.program)

    @staticmethod
    def _current_stamps(
            program: ast.Program) -> dict[str, tuple[int, int]]:
        stamps: dict[str, tuple[int, int]] = {}
        for name in program.source_files or [program.entry_file or ""]:
            try:
                stat = os.stat(name)
                stamps[name] = (stat.st_mtime_ns, stat.st_size)
            except OSError:
                stamps[name] = (0, 0)
        return stamps

    def check_changed(self) -> ast.Program | None:
        """変わっていて検査を通れば新プログラム、変わりなければ None。

        検査に落ちた場合は SabaError を上げ、前の版を保持する。
        """
        from .checker import check_program

        stamps = self._current_stamps(self.program)
        if stamps == self._stamps:
            return None
        candidate = load_program(self.entry_file)
        check_program(candidate)
        old_bot = self.program.bot
        new_bot = candidate.bot
        if old_bot is not None and new_bot is not None:
            if (old_bot.intents != new_bot.intents
                    or old_bot.shard_mode != new_bot.shard_mode
                    or old_bot.shard_count != new_bot.shard_count
                    or old_bot.shard_ids != new_bot.shard_ids
                    or old_bot.voice_recording
                    != new_bot.voice_recording
                    or old_bot.guild_leave != new_bot.guild_leave):
                raise SabaError(
                    "intents・sharding・voice_recording・"
                    "guild_leave の変更は"
                    "ホットリロードできません。Botを再起動して"
                    "ください。前の版で動き続けます。")
        self.program = candidate
        self._stamps = self._current_stamps(candidate)
        return candidate

    def mark_seen(self) -> None:
        """現在のファイル状態を既読にする（失敗時の再試行抑制用）。"""
        self._stamps = self._current_stamps(self.program)
