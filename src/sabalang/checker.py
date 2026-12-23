# 📌 検査
"""型・権限・intent などの実行前検査。"""

import re
from dataclasses import dataclass, field

from . import ast_nodes as ast
from .errors import SabaError

# 📌 既知の intent
KNOWN_INTENTS = {
    "guilds",
    "guild_members",
    "guild_moderation",
    "guild_emojis_and_stickers",
    "guild_integrations",
    "guild_webhooks",
    "guild_invites",
    "guild_voice_states",
    "guild_presences",
    "guild_messages",
    "guild_reactions",
    "guild_typing",
    "direct_messages",
    "direct_reactions",
    "direct_typing",
    "message_content",
    "guild_scheduled_events",
    "auto_moderation_configuration",
    "auto_moderation_execution",
    "guild_polls",
    "direct_polls",
}

# 📌 オプション型
OPTION_TYPES = {"string", "number", "boolean", "member", "channel"}
OPTION_TYPE_MAP = {
    "string": "string",
    "number": "number",
    "boolean": "boolean",
    "member": "member",
    "channel": "channel",
}

# 📌 プロパティの型表
PROPERTIES: dict[str, dict[str, str]] = {
    "message": {
        "id": "string",
        "content": "string",
        "author": "member",
        "channel": "channel",
        "guild": "guild",
    },
    "member": {
        "id": "string",
        "name": "string",
        "display_name": "string",
        "mention": "string",
        "bot": "boolean",
    },
    "channel": {
        "id": "string",
        "name": "string",
        "mention": "string",
        "type": "string",
    },
    "guild": {
        "id": "string",
        "name": "string",
        "member_count": "number",
    },
    "interaction": {
        "id": "string",
        "member": "member",
        "author": "member",
        "channel": "channel",
        "guild": "guild",
    },
    "bot": {
        "name": "string",
    },
}

# 📌 文脈変数
CONTEXTS: dict[str, dict[str, str]] = {
    "ready": {"bot": "bot"},
    "message": {
        "message": "message",
        "author": "member",
        "member": "member",
        "channel": "channel",
        "guild": "guild",
        "bot": "bot",
    },
    "command": {
        "interaction": "interaction",
        "member": "member",
        "author": "member",
        "channel": "channel",
        "guild": "guild",
        "bot": "bot",
    },
}

_COMMAND_NAME = re.compile(r"^[a-z0-9_-]{1,32}$")
_TOKEN_LIKE = re.compile(
    r"(?:[A-Za-z0-9_-]{24,}\.[A-Za-z0-9_-]{6,}\.[A-Za-z0-9_-]{27,}"
    r"|mfa\.[A-Za-z0-9_-]{20,})"
)

_TYPE_NAMES_JA = {
    "string": "文字列",
    "number": "数値",
    "boolean": "真偽値",
    "member": "メンバー",
    "channel": "チャンネル",
    "guild": "サーバー",
    "message": "メッセージ",
    "interaction": "インタラクション",
    "bot": "Bot",
    "unknown": "不明",
}


@dataclass
class CheckResult:
    warnings: list[str] = field(default_factory=list)


class Checker:
    """プログラムを検査する。"""

    def __init__(self, program: ast.Program) -> None:
        self.program = program
        self.warnings: list[str] = []

    def error(self, message: str, line: int) -> SabaError:
        return SabaError(message, line, self.program.filename)

    def check(self) -> CheckResult:
        program = self.program
        if program.bot is None:
            raise self.error("bot 宣言が必要です。", 1)
        bot = program.bot
        if not bot.name.strip():
            raise self.error("bot の名前が空です。", bot.line)
        seen_intents: set[str] = set()
        for intent in bot.intents:
            if intent not in KNOWN_INTENTS:
                raise self.error(f"知らない intent {intent} です。", bot.line)
            if intent in seen_intents:
                raise self.error(f"intent {intent} が重なっています。", bot.line)
            seen_intents.add(intent)
        self._warn_token_like(bot.name, bot.line)

        if not program.handlers and not program.commands:
            raise self.error(
                "on ハンドラか command が1つ以上必要です。", bot.line
            )

        for handler in program.handlers:
            if handler.event not in {"ready", "message"}:
                raise self.error(
                    f"第1段階では on {handler.event} は使えません。"
                    "使えるのは on ready と on message です。",
                    handler.line,
                )
            scope = dict(CONTEXTS[handler.event])
            self._check_body(handler.body, scope, handler.event)

        seen_commands: set[str] = set()
        for command in program.commands:
            self._check_command(command, seen_commands)

        return CheckResult(warnings=self.warnings)

    # 📌 コマンド検査
    def _check_command(self, command: ast.Command, seen: set[str]) -> None:
        if not _COMMAND_NAME.match(command.name):
            raise self.error(
                "コマンド名は小文字の英数字、-、_ の1〜32文字にしてください。",
                command.line,
            )
        if command.name in seen:
            raise self.error(
                f"コマンド {command.name} が重なっています。", command.line
            )
        seen.add(command.name)
        if not command.description.strip():
            raise self.error(
                f"コマンド {command.name} には description が必要です。",
                command.line,
            )
        if len(command.description) > 100:
            raise self.error(
                "コマンドの description は100文字以内にしてください。",
                command.line,
            )
        self._warn_token_like(command.description, command.line)

        scope = dict(CONTEXTS["command"])
        seen_options: set[str] = set()
        seen_optional = False
        for option in command.options:
            if option.name in seen_options:
                raise self.error(
                    f"オプション {option.name} が重なっています。", option.line
                )
            seen_options.add(option.name)
            if option.name in CONTEXTS["command"]:
                raise self.error(
                    f"オプション名 {option.name} は文脈変数と重なっています。",
                    option.line,
                )
            if option.type_name not in OPTION_TYPES:
                raise self.error(
                    f"知らないオプション型 {option.type_name} です。"
                    "使えるのは string、number、boolean、member、channel です。",
                    option.line,
                )
            if not option.description.strip():
                raise self.error(
                    f"オプション {option.name} には description が必要です。",
                    option.line,
                )
            if len(option.description) > 100:
                raise self.error(
                    "オプションの description は100文字以内にしてください。",
                    option.line,
                )
            if option.required and seen_optional:
                raise self.error(
                    "required のオプションは、任意のオプションより前に"
                    "書いてください。",
                    option.line,
                )
            if not option.required:
                seen_optional = True
            if option.required and option.has_default:
                raise self.error(
                    "required のオプションには default を書けません。",
                    option.line,
                )
            if (option.minimum is not None or option.maximum is not None) and (
                option.type_name != "number"
            ):
                raise self.error(
                    "min と max は number 型のオプションだけに書けます。",
                    option.line,
                )
            if (
                option.minimum is not None
                and option.maximum is not None
                and option.minimum > option.maximum
            ):
                raise self.error("min が max より大きくなっています。", option.line)
            if option.has_default:
                self._check_default(option)
            scope[option.name] = OPTION_TYPE_MAP[option.type_name]

        self._check_body(command.body, scope, "command")

    def _check_default(self, option: ast.Option) -> None:
        value = option.default
        ok = {
            "string": isinstance(value, str),
            "number": isinstance(value, (int, float))
            and not isinstance(value, bool),
            "boolean": isinstance(value, bool),
            "member": False,
            "channel": False,
        }[option.type_name]
        if not ok:
            raise self.error(
                f"オプション {option.name} の default が型と合っていません。",
                option.line,
            )
        if isinstance(value, str):
            self._warn_token_like(value, option.line)
        if option.type_name == "number":
            if option.minimum is not None and value < option.minimum:
                raise self.error(
                    "default が min より小さくなっています。", option.line
                )
            if option.maximum is not None and value > option.maximum:
                raise self.error(
                    "default が max より大きくなっています。", option.line
                )

    # 📌 文の検査
    def _check_body(
        self, body: list[object], scope: dict[str, str], context: str
    ) -> None:
        for stmt in body:
            self._check_statement(stmt, scope, context)

    def _check_statement(
        self, stmt: object, scope: dict[str, str], context: str
    ) -> None:
        if isinstance(stmt, ast.Let):
            if stmt.name in scope:
                raise self.error(
                    f"変数 {stmt.name} はすでに使われています。", stmt.line
                )
            scope[stmt.name] = self._check_expr(stmt.value, scope, context)
        elif isinstance(stmt, ast.Assign):
            if stmt.name not in scope:
                raise self.error(
                    f"変数 {stmt.name} がありません。"
                    "最初は let で宣言してください。",
                    stmt.line,
                )
            value_type = self._check_expr(stmt.value, scope, context)
            expected = scope[stmt.name]
            if (
                expected != "unknown"
                and value_type != "unknown"
                and expected != value_type
            ):
                raise self.error(
                    f"変数 {stmt.name} は{_TYPE_NAMES_JA.get(expected, expected)}"
                    f"ですが、{_TYPE_NAMES_JA.get(value_type, value_type)}を"
                    "入れようとしています。",
                    stmt.line,
                )
        elif isinstance(stmt, ast.If):
            cond_type = self._check_expr(stmt.condition, scope, context)
            if cond_type not in {"boolean", "unknown"}:
                raise self.error("if の条件は真偽値にしてください。", stmt.line)
            self._check_body(stmt.then_body, scope, context)
            self._check_body(stmt.else_body, scope, context)
        elif isinstance(stmt, ast.Reply):
            if context == "ready":
                raise self.error(
                    "on ready の中では reply を使えません。", stmt.line
                )
            if stmt.ephemeral and context != "command":
                raise self.error(
                    "reply ephemeral は command の中だけで使えます。", stmt.line
                )
            self._check_expr(stmt.value, scope, context)
        elif isinstance(stmt, ast.Send):
            channel_type = self._check_expr(stmt.channel, scope, context)
            if channel_type not in {"channel", "unknown"}:
                raise self.error(
                    "send の最初にはチャンネルが必要です。", stmt.line
                )
            self._check_expr(stmt.value, scope, context)
        elif isinstance(stmt, ast.Log):
            self._check_expr(stmt.value, scope, context)
        elif isinstance(stmt, ast.Stop):
            pass
        else:  # pragma: no cover - 内部エラー
            raise self.error("知らない文です。", getattr(stmt, "line", 1))

    # 📌 式の検査と型推論
    def _check_expr(
        self, expr: object, scope: dict[str, str], context: str
    ) -> str:
        if isinstance(expr, ast.Literal):
            if isinstance(expr.value, bool):
                return "boolean"
            if isinstance(expr.value, str):
                self._warn_token_like(expr.value, expr.line)
                return "string"
            if isinstance(expr.value, (int, float)):
                return "number"
            return "unknown"
        if isinstance(expr, ast.StringTemplate):
            for part in expr.parts:
                if isinstance(part, str):
                    self._warn_token_like(part, expr.line)
                else:
                    self._check_expr(part, scope, context)
            return "string"
        if isinstance(expr, ast.Var):
            if expr.name not in scope:
                raise self.error(f"変数 {expr.name} がありません。", expr.line)
            return scope[expr.name]
        if isinstance(expr, ast.Property):
            target_type = self._check_expr(expr.target, scope, context)
            # 💡 message.content は特権 intent が必須
            if (
                isinstance(expr.target, ast.Var)
                and expr.target.name == "message"
                and expr.name == "content"
                and self.program.bot is not None
                and "message_content" not in self.program.bot.intents
            ):
                raise self.error(
                    "message.content を読むには、bot 宣言の intents に "
                    "message_content が必要です。",
                    expr.line,
                )
            props = PROPERTIES.get(target_type)
            if props is None:
                if target_type == "unknown":
                    return "unknown"
                raise self.error(
                    f"{_TYPE_NAMES_JA.get(target_type, target_type)}には"
                    f"プロパティ {expr.name} がありません。",
                    expr.line,
                )
            if expr.name not in props:
                raise self.error(
                    f"{_TYPE_NAMES_JA.get(target_type, target_type)}には"
                    f"プロパティ {expr.name} がありません。",
                    expr.line,
                )
            return props[expr.name]
        if isinstance(expr, ast.Unary):
            operand_type = self._check_expr(expr.operand, scope, context)
            if expr.op == "not":
                if operand_type not in {"boolean", "unknown"}:
                    raise self.error("not の後ろは真偽値にしてください。", expr.line)
                return "boolean"
            if operand_type not in {"number", "unknown"}:
                raise self.error("- の後ろは数値にしてください。", expr.line)
            return "number"
        if isinstance(expr, ast.Binary):
            return self._check_binary(expr, scope, context)
        raise self.error("知らない式です。", getattr(expr, "line", 1))

    def _check_binary(
        self, expr: ast.Binary, scope: dict[str, str], context: str
    ) -> str:
        left = self._check_expr(expr.left, scope, context)
        right = self._check_expr(expr.right, scope, context)
        op = expr.op
        if op in {"and", "or"}:
            if left not in {"boolean", "unknown"} or right not in {
                "boolean",
                "unknown",
            }:
                raise self.error(
                    f"{op} の両側は真偽値にしてください。", expr.line
                )
            return "boolean"
        if op == "contains":
            if left not in {"string", "unknown"} or right not in {
                "string",
                "unknown",
            }:
                raise self.error(
                    "contains の両側は文字列にしてください。", expr.line
                )
            return "boolean"
        if op in {"==", "!="}:
            if (
                left != "unknown"
                and right != "unknown"
                and left != right
            ):
                raise self.error(
                    "比べる値の型が合っていません。", expr.line
                )
            return "boolean"
        if op in {"<", "<=", ">", ">="}:
            if left not in {"number", "string", "unknown"} or right not in {
                "number",
                "string",
                "unknown",
            }:
                raise self.error(
                    "大小を比べられるのは数値か文字列です。", expr.line
                )
            if left != "unknown" and right != "unknown" and left != right:
                raise self.error("比べる値の型が合っていません。", expr.line)
            return "boolean"
        if op == "+":
            if left == "string" or right == "string":
                return "string"
            if left in {"number", "unknown"} and right in {"number", "unknown"}:
                return "number"
            raise self.error("+ の両側は数値か文字列にしてください。", expr.line)
        # 💡 - * / %
        if left not in {"number", "unknown"} or right not in {"number", "unknown"}:
            raise self.error(f"{op} の両側は数値にしてください。", expr.line)
        return "number"

    # 📌 警告
    def _warn_token_like(self, text: str, line: int) -> None:
        if _TOKEN_LIKE.search(text):
            location = (
                f"{self.program.filename}:{line}"
                if self.program.filename
                else f"{line}行目"
            )
            self.warnings.append(
                f"{location}: トークンらしき文字列があります。"
                "トークンはコードへ書かず、環境変数 DISCORD_TOKEN を"
                "使ってください。"
            )


def check_program(program: ast.Program) -> CheckResult:
    """プログラムを検査し、警告を返す。"""
    return Checker(program).check()
