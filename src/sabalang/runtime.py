# 📌 実行部
"""構文木の評価。Discord への送信はアダプタへ委ねる。"""

import inspect
import re
from dataclasses import dataclass, field
from typing import Any

from . import ast_nodes as ast
from .errors import SabaError

# 📌 メンション無効化
_ROLE_MENTION = re.compile(r"<@&(\d+)>")


def sanitize_mentions(text: str) -> str:
    """@everyone / @here / ロールメンションを既定で無効化する。"""
    text = text.replace("@everyone", "@\u200beveryone")
    text = text.replace("@here", "@\u200bhere")
    return _ROLE_MENTION.sub("<@\u200b&\\1>", text)


def to_text(value: Any) -> str:
    """値を表示用文字列へ変換する。"""
    if isinstance(value, bool):
        return "true" if value else "false"
    if value is None:
        return ""
    if isinstance(value, float) and value.is_integer():
        return str(int(value))
    mention = getattr(value, "mention", None)
    if isinstance(mention, str) and mention:
        return mention
    name = getattr(value, "name", None)
    if isinstance(name, str) and name:
        return name
    return str(value)


@dataclass
class Action:
    """送信・返信・ログの記録。"""

    kind: str  # 💡 reply / send / log
    text: str
    ephemeral: bool = False
    channel: Any = None


@dataclass
class ExecutionResult:
    actions: list[Action] = field(default_factory=list)
    stopped: bool = False

    @property
    def replies(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "reply"]

    @property
    def sends(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "send"]

    @property
    def logs(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "log"]


class _StopSignal(Exception):
    """stop 文による正常終了。"""


class Runtime:
    """1イベント分の実行を担当する。

    アダプタは reply / send / log メソッドを持ち、同期・非同期の
    どちらでもよい。非同期の場合は await する。
    """

    def __init__(
        self,
        program: ast.Program,
        adapter: Any,
        context: dict[str, Any],
        context_kind: str,
    ) -> None:
        self.program = program
        self.adapter = adapter
        self.env: dict[str, Any] = dict(context)
        self.context_kind = context_kind
        self.result = ExecutionResult()

    def error(self, message: str, line: int) -> SabaError:
        return SabaError(message, line, self.program.filename)

    async def run_body(self, body: list[Any]) -> ExecutionResult:
        try:
            for stmt in body:
                await self.exec_statement(stmt)
        except _StopSignal:
            self.result.stopped = True
        return self.result

    # 📌 文の実行
    async def exec_statement(self, stmt: Any) -> None:
        if isinstance(stmt, ast.Let):
            self.env[stmt.name] = self.eval_expr(stmt.value)
        elif isinstance(stmt, ast.Assign):
            self.env[stmt.name] = self.eval_expr(stmt.value)
        elif isinstance(stmt, ast.If):
            condition = self.eval_expr(stmt.condition)
            if not isinstance(condition, bool):
                raise self.error("if の条件は真偽値にしてください。", stmt.line)
            body = stmt.then_body if condition else stmt.else_body
            for inner in body:
                await self.exec_statement(inner)
        elif isinstance(stmt, ast.Reply):
            text = sanitize_mentions(to_text(self.eval_expr(stmt.value)))
            action = Action(kind="reply", text=text, ephemeral=stmt.ephemeral)
            self.result.actions.append(action)
            await self._call_adapter("reply", text, stmt.ephemeral)
        elif isinstance(stmt, ast.Send):
            channel = self.eval_expr(stmt.channel)
            text = sanitize_mentions(to_text(self.eval_expr(stmt.value)))
            action = Action(kind="send", text=text, channel=channel)
            self.result.actions.append(action)
            await self._call_adapter("send", channel, text)
        elif isinstance(stmt, ast.Log):
            text = to_text(self.eval_expr(stmt.value))
            self.result.actions.append(Action(kind="log", text=text))
            await self._call_adapter("log", text)
        elif isinstance(stmt, ast.Stop):
            raise _StopSignal()
        else:  # pragma: no cover - 内部エラー
            raise self.error("知らない文です。", getattr(stmt, "line", 1))

    async def _call_adapter(self, method: str, *args: Any) -> None:
        func = getattr(self.adapter, method, None)
        if func is None:
            return
        outcome = func(*args)
        if inspect.isawaitable(outcome):
            await outcome

    # 📌 式の評価
    def eval_expr(self, expr: Any) -> Any:
        if isinstance(expr, ast.Literal):
            return expr.value
        if isinstance(expr, ast.StringTemplate):
            chunks: list[str] = []
            for part in expr.parts:
                if isinstance(part, str):
                    chunks.append(part)
                else:
                    chunks.append(to_text(self.eval_expr(part)))
            return "".join(chunks)
        if isinstance(expr, ast.Var):
            if expr.name not in self.env:
                raise self.error(f"変数 {expr.name} がありません。", expr.line)
            return self.env[expr.name]
        if isinstance(expr, ast.Property):
            target = self.eval_expr(expr.target)
            return self._get_property(target, expr.name, expr.line)
        if isinstance(expr, ast.Unary):
            value = self.eval_expr(expr.operand)
            if expr.op == "not":
                if not isinstance(value, bool):
                    raise self.error(
                        "not の後ろは真偽値にしてください。", expr.line
                    )
                return not value
            if not self._is_number(value):
                raise self.error("- の後ろは数値にしてください。", expr.line)
            return -value
        if isinstance(expr, ast.Binary):
            return self._eval_binary(expr)
        raise self.error("知らない式です。", getattr(expr, "line", 1))

    def _get_property(self, target: Any, name: str, line: int) -> Any:
        if target is None:
            raise self.error(
                f"値が無いためプロパティ {name} を読めません。", line
            )
        if isinstance(target, dict):
            if name in target:
                return target[name]
            raise self.error(f"プロパティ {name} がありません。", line)
        if hasattr(target, name):
            return getattr(target, name)
        raise self.error(f"プロパティ {name} がありません。", line)

    @staticmethod
    def _is_number(value: Any) -> bool:
        return isinstance(value, (int, float)) and not isinstance(value, bool)

    def _eval_binary(self, expr: ast.Binary) -> Any:
        op = expr.op
        # 💡 and / or は短絡評価する
        if op == "and":
            left = self.eval_expr(expr.left)
            if not isinstance(left, bool):
                raise self.error("and の両側は真偽値にしてください。", expr.line)
            if not left:
                return False
            right = self.eval_expr(expr.right)
            if not isinstance(right, bool):
                raise self.error("and の両側は真偽値にしてください。", expr.line)
            return right
        if op == "or":
            left = self.eval_expr(expr.left)
            if not isinstance(left, bool):
                raise self.error("or の両側は真偽値にしてください。", expr.line)
            if left:
                return True
            right = self.eval_expr(expr.right)
            if not isinstance(right, bool):
                raise self.error("or の両側は真偽値にしてください。", expr.line)
            return right

        left = self.eval_expr(expr.left)
        right = self.eval_expr(expr.right)

        if op == "contains":
            if not isinstance(left, str) or not isinstance(right, str):
                raise self.error(
                    "contains の両側は文字列にしてください。", expr.line
                )
            return right in left
        if op == "==":
            return left == right
        if op == "!=":
            return left != right
        if op in {"<", "<=", ">", ">="}:
            try:
                if op == "<":
                    return left < right
                if op == "<=":
                    return left <= right
                if op == ">":
                    return left > right
                return left >= right
            except TypeError:
                raise self.error(
                    "比べる値の型が合っていません。", expr.line
                ) from None
        if op == "+":
            if isinstance(left, str) or isinstance(right, str):
                return to_text(left) + to_text(right)
            if self._is_number(left) and self._is_number(right):
                return left + right
            raise self.error(
                "+ の両側は数値か文字列にしてください。", expr.line
            )
        if not self._is_number(left) or not self._is_number(right):
            raise self.error(f"{op} の両側は数値にしてください。", expr.line)
        if op == "-":
            return left - right
        if op == "*":
            return left * right
        if op == "/":
            if right == 0:
                raise self.error("0 では割れません。", expr.line)
            return left / right
        if op == "%":
            if right == 0:
                raise self.error("0 では割れません。", expr.line)
            return left % right
        raise self.error(f"知らない演算子 {op} です。", expr.line)
