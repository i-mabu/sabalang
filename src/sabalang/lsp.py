# 📌 言語サーバー
"""エディタ向け言語サーバー（LSP、stdio）。

標準ライブラリだけで動く。補完・ホバー・診断・整形・
ドキュメントシンボルを提供し、Discordへは接続しない。
トークンなどの秘密値は読みも表示もしない。
"""

import json
import re
import sys
from pathlib import Path
from typing import Any, BinaryIO
from urllib.parse import unquote, urlparse

from . import __version__
from .checker import check_program
from .errors import SabaError
from .formatter import format_source
from .loader import parse_tagged
from .numfmt import canonical_json_dumps
from .reference import format_entry, reference_entries, search_reference

_WORD = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
_DECL = re.compile(
    r"^\s*(bot|command|command_group|context_menu|prefix_command|"
    r"on|store|schedule|reminder|history|modal|fn)\s+"
    r"\"?([A-Za-z0-9_\- ]+?)\"?\s*(\{|$)")


# 📌 診断を作る
def diagnostics_for(source: str, filename: str) -> list[dict[str, Any]]:
    """構文と定義の検査結果をLSPの診断へ変える。"""
    lines = source.splitlines() or [""]
    try:
        program = parse_tagged(source, filename)
        result = check_program(program)
    except SabaError as exc:
        line = max((exc.line or 1) - 1, 0)
        text = lines[line] if line < len(lines) else ""
        return [{
            "range": {
                "start": {"line": line, "character": 0},
                "end": {"line": line,
                        "character": max(len(text), 1)},
            },
            "severity": 1,
            "source": "sabalang",
            "message": exc.message,
        }]
    diagnostics = []
    for warning in result.warnings:
        diagnostics.append({
            "range": {
                "start": {"line": 0, "character": 0},
                "end": {"line": 0, "character": 1},
            },
            "severity": 2,
            "source": "sabalang",
            "message": warning,
        })
    return diagnostics


# 📌 補完候補を作る
def completion_items(prefix: str) -> list[dict[str, Any]]:
    """入力中の語に合う補完候補を返す。"""
    kinds = {"宣言": 7, "文": 14, "組み込み": 3, "イベント": 23,
             "intent": 20, "オプション型": 25, "権限": 20,
             "予約語": 14, "CLI": 14}
    items = []
    for entry in search_reference(prefix):
        if prefix and not entry.name.lower().startswith(
                prefix.lower()):
            continue
        items.append({
            "label": entry.name,
            "kind": kinds.get(entry.kind, 1),
            "detail": entry.kind,
            "documentation": {
                "kind": "markdown",
                "value": format_entry(entry),
            },
        })
    return items[:200]


# 📌 ホバーを作る
def hover_for(word: str) -> dict[str, Any] | None:
    """語に合う説明を返す。"""
    for entry in reference_entries():
        if entry.name == word:
            return {"contents": {
                "kind": "markdown",
                "value": format_entry(entry),
            }}
    return None


# 📌 ドキュメントシンボルを作る
def document_symbols(source: str) -> list[dict[str, Any]]:
    """宣言の一覧を返す。"""
    symbols = []
    for index, line in enumerate(source.splitlines()):
        match = _DECL.match(line)
        if not match:
            continue
        name = match.group(2).strip()
        label = f"{match.group(1)} {name}" if name else match.group(1)
        symbols.append({
            "name": label,
            "kind": 5,
            "range": {
                "start": {"line": index, "character": 0},
                "end": {"line": index, "character": len(line)},
            },
            "selectionRange": {
                "start": {"line": index,
                          "character": match.start(1)},
                "end": {"line": index, "character": match.end(2)},
            },
        })
    return symbols


# 📌 URIからファイル名を作る
def _filename_from_uri(uri: str) -> str:
    parsed = urlparse(uri)
    if parsed.scheme == "file":
        return unquote(parsed.path)
    return uri


# 📌 言語サーバー本体
class LanguageServer:
    """stdioでJSON-RPCを受け付ける最小の言語サーバー。"""

    def __init__(self, reader: BinaryIO, writer: BinaryIO) -> None:
        self.reader = reader
        self.writer = writer
        self.documents: dict[str, str] = {}
        self.shutdown = False

    # 📌 1件送る
    def _send(self, payload: dict[str, Any]) -> None:
        # 💡 数値は正準表記（診断の位置等は整数のまま）
        body = canonical_json_dumps(payload).encode("utf-8")
        self.writer.write(
            f"Content-Length: {len(body)}\r\n\r\n".encode("ascii"))
        self.writer.write(body)
        self.writer.flush()

    # 📌 1件読む
    def _read(self) -> dict[str, Any] | None:
        length = None
        while True:
            line = self.reader.readline()
            if not line:
                return None
            if line in (b"\r\n", b"\n"):
                break
            if line.lower().startswith(b"content-length:"):
                length = int(line.split(b":", 1)[1].strip())
        if length is None:
            return None
        body = self.reader.read(length)
        if not body:
            return None
        return json.loads(body.decode("utf-8"))

    # 📌 診断を通知する
    def _publish(self, uri: str) -> None:
        source = self.documents.get(uri, "")
        self._send({
            "jsonrpc": "2.0",
            "method": "textDocument/publishDiagnostics",
            "params": {
                "uri": uri,
                "diagnostics": diagnostics_for(
                    source, _filename_from_uri(uri)),
            },
        })

    # 📌 位置の語を取り出す
    def _word_at(self, uri: str, position: dict[str, Any]) -> str:
        lines = self.documents.get(uri, "").splitlines()
        line_no = int(position.get("line", 0))
        if line_no >= len(lines):
            return ""
        line = lines[line_no]
        character = min(int(position.get("character", 0)), len(line))
        for match in _WORD.finditer(line):
            if match.start() <= character <= match.end():
                return match.group(0)
        return ""

    # 📌 要求を処理する
    def handle(self, message: dict[str, Any]) -> bool:
        """処理したらTrue、終了ならFalseを返す。"""
        method = message.get("method", "")
        params = message.get("params") or {}
        request_id = message.get("id")

        def reply(result: Any) -> None:
            if request_id is not None:
                self._send({"jsonrpc": "2.0", "id": request_id,
                            "result": result})

        if method == "initialize":
            reply({
                "capabilities": {
                    "textDocumentSync": 1,
                    "completionProvider": {
                        "triggerCharacters": [".", " "]},
                    "hoverProvider": True,
                    "documentFormattingProvider": True,
                    "documentSymbolProvider": True,
                },
                "serverInfo": {
                    "name": "sabalang-lsp",
                    "version": __version__,
                },
            })
        elif method in ("initialized", "$/cancelRequest"):
            pass
        elif method == "shutdown":
            self.shutdown = True
            reply(None)
        elif method == "exit":
            return False
        elif method == "textDocument/didOpen":
            document = params.get("textDocument") or {}
            uri = document.get("uri", "")
            self.documents[uri] = document.get("text", "")
            self._publish(uri)
        elif method == "textDocument/didChange":
            uri = (params.get("textDocument") or {}).get("uri", "")
            changes = params.get("contentChanges") or []
            if changes:
                self.documents[uri] = changes[-1].get("text", "")
            self._publish(uri)
        elif method == "textDocument/didSave":
            uri = (params.get("textDocument") or {}).get("uri", "")
            if "text" in params:
                self.documents[uri] = params["text"]
            self._publish(uri)
        elif method == "textDocument/didClose":
            uri = (params.get("textDocument") or {}).get("uri", "")
            self.documents.pop(uri, None)
            self._send({
                "jsonrpc": "2.0",
                "method": "textDocument/publishDiagnostics",
                "params": {"uri": uri, "diagnostics": []},
            })
        elif method == "textDocument/completion":
            uri = (params.get("textDocument") or {}).get("uri", "")
            word = self._word_at(uri, params.get("position") or {})
            reply({"isIncomplete": False,
                   "items": completion_items(word)})
        elif method == "textDocument/hover":
            uri = (params.get("textDocument") or {}).get("uri", "")
            word = self._word_at(uri, params.get("position") or {})
            reply(hover_for(word))
        elif method == "textDocument/formatting":
            uri = (params.get("textDocument") or {}).get("uri", "")
            source = self.documents.get(uri, "")
            options = params.get("options") or {}
            formatted = format_source(
                source, int(options.get("tabSize", 2)))
            lines = source.splitlines()
            reply([{
                "range": {
                    "start": {"line": 0, "character": 0},
                    "end": {
                        "line": len(lines),
                        "character": len(lines[-1]) if lines else 0,
                    },
                },
                "newText": formatted,
            }] if formatted != source else [])
        elif method == "textDocument/documentSymbol":
            uri = (params.get("textDocument") or {}).get("uri", "")
            reply(document_symbols(self.documents.get(uri, "")))
        elif request_id is not None:
            self._send({
                "jsonrpc": "2.0",
                "id": request_id,
                "error": {"code": -32601,
                          "message": f"未対応の要求です: {method}"},
            })
        return True

    # 📌 実行する
    def run(self) -> int:
        while True:
            message = self._read()
            if message is None:
                return 0 if self.shutdown else 1
            if not self.handle(message):
                return 0 if self.shutdown else 1


# 📌 入口
def run_lsp() -> int:
    """標準入出力で言語サーバーを起動する。"""
    return LanguageServer(sys.stdin.buffer, sys.stdout.buffer).run()


# 📌 ファイル名の補助（テスト用）
def display_name(uri: str) -> str:
    return Path(_filename_from_uri(uri)).name
