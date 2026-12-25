# 📌 中間表現（IR）
"""Java方式の中間表現: .sabaを一度IRへコンパイルし、
Python / Node.js / Go の各実行系が同じIRを読む。

IRはJSONで、形式名と版を持つ。実行系は未知の版を
日本語エラーで拒否する（後方互換は版を上げて管理する）。
命令は文単位、式は木構造で、行番号を保持して
日本語エラーへつなげる。Discord API呼び出しは
reply / log のような高水準命令として表し、
各実行系が discord.py / discord.js / discordgo へ接続する。
"""

from typing import Any

from . import ast_nodes as ast
from .errors import SabaError

IR_FORMAT = "sabalang-ir"
IR_VERSION = 1


# 💡 未対応の構文は黙って落とさず、行番号付きで知らせる
def _unsupported(node: Any) -> SabaError:
    line = getattr(node, "line", 1)
    return SabaError(
        f"中間表現への変換はまだ対応していません: "
        f"{type(node).__name__}（{line}行目）。"
        f"Python版ではそのまま実行できます。", line)


def _expr(expr: Any) -> dict[str, Any]:
    if isinstance(expr, ast.Literal):
        return {"kind": "literal", "value": expr.value,
                "line": expr.line}
    if isinstance(expr, ast.StringTemplate):
        return {"kind": "template", "line": expr.line, "parts": [
            p if isinstance(p, str) else _expr(p)
            for p in expr.parts]}
    if isinstance(expr, ast.Var):
        return {"kind": "var", "name": expr.name, "line": expr.line}
    if isinstance(expr, ast.Property):
        return {"kind": "property", "name": expr.name,
                "target": _expr(expr.target), "line": expr.line}
    if isinstance(expr, ast.Unary):
        return {"kind": "unary", "op": expr.op,
                "operand": _expr(expr.operand), "line": expr.line}
    if isinstance(expr, ast.Binary):
        return {"kind": "binary", "op": expr.op,
                "left": _expr(expr.left),
                "right": _expr(expr.right), "line": expr.line}
    if isinstance(expr, ast.ListLiteral):
        return {"kind": "list", "line": expr.line,
                "items": [_expr(i) for i in expr.items]}
    if isinstance(expr, ast.Index):
        return {"kind": "index", "target": _expr(expr.target),
                "index": _expr(expr.index), "line": expr.line}
    if isinstance(expr, ast.Call):
        func = expr.func
        if isinstance(func, ast.Var):
            return {"kind": "call", "name": func.name,
                    "args": [_expr(a) for a in expr.args],
                    "line": expr.line}
    raise _unsupported(expr)


def _stmt(stmt: Any) -> dict[str, Any]:
    if isinstance(stmt, ast.Reply):
        if stmt.payload is not None:
            raise _unsupported(stmt)
        return {"op": "reply", "value": _expr(stmt.value),
                "ephemeral": stmt.ephemeral, "line": stmt.line}
    if isinstance(stmt, ast.Log):
        return {"op": "log", "value": _expr(stmt.value),
                "level": stmt.level, "line": stmt.line}
    if isinstance(stmt, ast.If):
        return {"op": "if", "condition": _expr(stmt.condition),
                "then": [_stmt(s) for s in stmt.then_body],
                "else": [_stmt(s) for s in stmt.else_body],
                "line": stmt.line}
    if isinstance(stmt, ast.Let):
        return {"op": "let", "name": stmt.name,
                "value": _expr(stmt.value), "line": stmt.line}
    if isinstance(stmt, ast.Assign) and isinstance(
            stmt.target, ast.Var):
        return {"op": "assign", "name": stmt.target.name,
                "assign_op": stmt.op,
                "value": _expr(stmt.value), "line": stmt.line}
    if isinstance(stmt, ast.Stop):
        return {"op": "stop", "line": stmt.line}
    if isinstance(stmt, ast.Return):
        return {"op": "return", "line": stmt.line,
                "value": _expr(stmt.value)
                if stmt.value is not None else None}
    if isinstance(stmt, ast.For):
        return {"op": "for", "name": stmt.name,
                "value_name": stmt.value_name,
                "iterable": _expr(stmt.iterable),
                "body": [_stmt(s) for s in stmt.body],
                "line": stmt.line}
    if isinstance(stmt, ast.While):
        return {"op": "while",
                "condition": _expr(stmt.condition),
                "body": [_stmt(s) for s in stmt.body],
                "line": stmt.line}
    if isinstance(stmt, ast.ExprStmt):
        return {"op": "expr", "value": _expr(stmt.value),
                "line": stmt.line}
    raise _unsupported(stmt)


# 📌 プログラム全体をIRへ
def compile_program(program: ast.Program) -> dict[str, Any]:
    """検査済みプログラムを中間表現（dict）へ変換する。"""
    if program.bot is None:
        raise SabaError("bot宣言がありません。", 1)
    if (program.modals or program.stores or program.schedules
            or program.command_groups or program.context_menus
            or program.prefix_commands or program.reminders
            or program.histories):
        raise SabaError(
            "中間表現への変換はまだ対応していません: "
            "modal / store / schedule / command_group / "
            "context_menu / prefix_command / reminder / "
            "history のいずれかを含むプログラム。"
            "Python版ではそのまま実行できます。", 1)
    commands = []
    for cmd in program.commands:
        if cmd.kind != "slash" or len(cmd.path) > 1:
            raise _unsupported(cmd)
        commands.append({
            "name": cmd.name,
            "description": cmd.description,
            "line": cmd.line,
            "options": [{
                "name": o.name, "type": o.type_name,
                "description": o.description,
                "required": o.required,
                "default": o.default if o.has_default else None,
                "has_default": o.has_default,
            } for o in cmd.options],
            "body": [_stmt(s) for s in cmd.body],
        })
    return {
        "format": IR_FORMAT,
        "version": IR_VERSION,
        "bot": {"name": program.bot.name,
                "intents": list(program.bot.intents)},
        "handlers": [{
            "event": h.event, "line": h.line,
            "body": [_stmt(s) for s in h.body],
        } for h in program.handlers],
        "commands": commands,
        "functions": [{
            "name": f.name,
            "params": [p[0] for p in f.params],
            "line": f.line,
            "body": [_stmt(s) for s in f.body],
        } for f in program.functions],
    }
