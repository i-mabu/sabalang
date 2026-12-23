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

    kind: str  # 💡 reply / send / log / update / modal / notice / disable
    text: str = ""
    ephemeral: bool = False
    channel: Any = None
    embeds: list[dict[str, Any]] = field(default_factory=list)
    components: list[dict[str, Any]] = field(default_factory=list)
    modal: dict[str, Any] | None = None
    payload: dict[str, Any] | None = None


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

    @property
    def updates(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "update"]

    @property
    def notices(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "notice"]

    @property
    def embeds(self) -> list[dict[str, Any]]:
        return [e for a in self.actions for e in a.embeds]

    @property
    def components(self) -> list[dict[str, Any]]:
        return [c for a in self.actions for c in a.components]

    @property
    def modals(self) -> list[dict[str, Any]]:
        return [a.modal for a in self.actions if a.modal is not None]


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
            payload = self._payload(stmt.payload, stmt.value, stmt.line)
            action = self._action("reply", payload, ephemeral=stmt.ephemeral)
            self.result.actions.append(action)
            await self._call_adapter("reply", payload, stmt.ephemeral)
        elif isinstance(stmt, ast.Send):
            channel = self.eval_expr(stmt.channel)
            payload = self._payload(stmt.payload, stmt.value, stmt.line)
            action = self._action("send", payload, channel=channel)
            self.result.actions.append(action)
            await self._call_adapter("send", channel, payload)
        elif isinstance(stmt, ast.Update):
            payload = self._payload(stmt.payload, stmt.value, stmt.line)
            action = self._action("update", payload)
            self.result.actions.append(action)
            await self._call_adapter("update", payload)
        elif isinstance(stmt, ast.ShowModal):
            modal = self._modal_payload(stmt.modal_id, stmt.line)
            self.result.actions.append(Action(kind="modal", modal=modal))
            await self._call_adapter("show_modal", modal)
        elif isinstance(stmt, ast.DisableComponents):
            self.result.actions.append(Action(kind="disable"))
            await self._call_adapter("disable_components")
        elif isinstance(stmt, ast.Log):
            text = to_text(self.eval_expr(stmt.value))
            self.result.actions.append(Action(kind="log", text=text))
            await self._call_adapter("log", text)
        elif isinstance(stmt, ast.Stop):
            raise _StopSignal()
        else:  # pragma: no cover - 内部エラー
            raise self.error("知らない文です。", getattr(stmt, "line", 1))

    # 📌 画面部品の評価
    def _action(self, kind: str, payload: dict[str, Any], **kwargs: Any) -> Action:
        return Action(kind=kind, text=payload.get("content", ""),
                      embeds=payload.get("embeds", []),
                      components=payload.get("components", []),
                      payload=payload, **kwargs)

    def _payload(self, decl: Any, value: Any, line: int) -> dict[str, Any]:
        if decl is None:
            text = sanitize_mentions(to_text(self.eval_expr(value)))
            self._check_length(text, 2000, "本文", line)
            return {"content": text, "embeds": [], "components": [],
                    "timeout": None, "owner_only": False, "pages": []}
        pages = [self._page(page) for page in decl.pages]
        if pages:
            content = pages[0]["content"]
            embeds = pages[0]["embeds"]
            components = self._page_components(0, len(pages))
        else:
            content = ""
            if decl.content is not None:
                content = sanitize_mentions(
                    to_text(self.eval_expr(decl.content)))
            embeds = [self._embed(e) for e in decl.embeds]
            components = [self._button(b) for b in decl.buttons]
            components.extend(self._select(sel) for sel in decl.selects)
        self._check_length(content, 2000, "本文", line)
        return {"content": content, "embeds": embeds,
                "components": components, "timeout": decl.timeout,
                "owner_only": decl.owner_only, "pages": pages,
                "page_index": 0}

    def _page(self, page: Any) -> dict[str, Any]:
        content = ""
        if page.content is not None:
            content = sanitize_mentions(to_text(self.eval_expr(page.content)))
        self._check_length(content, 2000, "本文", page.line)
        return {"content": content,
                "embeds": [self._embed(e) for e in page.embeds]}

    @staticmethod
    def _page_components(index: int, total: int) -> list[dict[str, Any]]:
        return [
            {"kind": "button", "id": "page_prev", "label": "前へ",
             "style": "secondary", "disabled": index <= 0,
             "persistent": False, "url": None, "emoji": None},
            {"kind": "button", "id": "page_info",
             "label": f"{index + 1} / {total}", "style": "secondary",
             "disabled": True, "persistent": False, "url": None,
             "emoji": None},
            {"kind": "button", "id": "page_next", "label": "次へ",
             "style": "secondary", "disabled": index >= total - 1,
             "persistent": False, "url": None, "emoji": None},
        ]

    def _embed(self, decl: Any) -> dict[str, Any]:
        embed: dict[str, Any] = {"fields": []}
        limits = {"title": 256, "description": 4096, "footer": 2048,
                  "author": 256}
        for key, expr, line in decl.items:
            text = sanitize_mentions(to_text(self.eval_expr(expr)))
            if key in limits:
                self._check_length(text, limits[key], key, line)
            if key == "color":
                if not re.fullmatch(r"#[0-9A-Fa-f]{6}", text):
                    raise self.error(
                        "color は #RRGGBB の形で書いてください。", line)
                embed[key] = int(text[1:], 16)
            else:
                embed[key] = text
        for field_decl in decl.fields:
            name = sanitize_mentions(to_text(self.eval_expr(field_decl.name)))
            value = sanitize_mentions(to_text(self.eval_expr(field_decl.value)))
            self._check_length(name, 256, "field 名", field_decl.line)
            self._check_length(value, 1024, "field の値", field_decl.line)
            embed["fields"].append({"name": name, "value": value,
                                    "inline": field_decl.inline})
        total = sum(len(str(v)) for k, v in embed.items() if k != "fields")
        total += sum(len(f["name"]) + len(f["value"]) for f in embed["fields"])
        if total > 6000:
            raise self.error("embed の合計は6000文字以内です。", decl.line)
        return embed

    def _button(self, decl: Any) -> dict[str, Any]:
        label = sanitize_mentions(to_text(self.eval_expr(decl.label)))
        self._check_length(label, 80, "button のラベル", decl.line)
        return {"kind": "button", "id": decl.id, "label": label,
                "style": decl.style,
                "url": to_text(self.eval_expr(decl.url)) if decl.url else None,
                "emoji": to_text(self.eval_expr(decl.emoji)) if decl.emoji else None,
                "disabled": decl.disabled, "persistent": decl.persistent}

    def _select(self, decl: Any) -> dict[str, Any]:
        placeholder = sanitize_mentions(
            to_text(self.eval_expr(decl.placeholder)))
        self._check_length(placeholder, 150, "placeholder", decl.line)
        options = []
        for option in decl.options:
            value = to_text(self.eval_expr(option.value))
            label = sanitize_mentions(to_text(self.eval_expr(option.label)))
            self._check_length(value, 100, "option の値", option.line)
            self._check_length(label, 100, "option のラベル", option.line)
            description = None
            if option.description is not None:
                description = sanitize_mentions(
                    to_text(self.eval_expr(option.description)))
                self._check_length(description, 100, "option の説明",
                                   option.line)
            options.append({
                "value": value, "label": label,
                "description": description,
                "emoji": to_text(self.eval_expr(option.emoji))
                if option.emoji else None})
        return {"kind": "select", "id": decl.id,
                "placeholder": placeholder, "options": options,
                "min_values": decl.min_values,
                "max_values": decl.max_values,
                "disabled": decl.disabled, "persistent": decl.persistent}

    def _modal_payload(self, modal_id: str, line: int) -> dict[str, Any]:
        modal = next((m for m in self.program.modals if m.id == modal_id), None)
        if modal is None:
            raise self.error(f"モーダル {modal_id} がありません。", line)
        return {"id": modal.id, "title": modal.title, "fields": [
            {"name": f.name, "label": f.label, "style": f.style,
             "required": f.required, "placeholder": f.placeholder,
             "default": f.default, "min_length": f.min_length,
             "max_length": f.max_length} for f in modal.fields]}

    def _check_length(self, text: str, limit: int, what: str, line: int) -> None:
        if len(text) > limit:
            raise self.error(f"{what}は{limit}文字以内にしてください。", line)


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
