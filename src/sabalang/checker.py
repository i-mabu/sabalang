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
    "component": {
        "id": "string",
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
    "button": {
        "interaction": "interaction", "member": "member",
        "author": "member", "channel": "channel", "guild": "guild",
        "bot": "bot", "message": "message", "component": "component",
    },
    "select": {
        "interaction": "interaction", "member": "member",
        "author": "member", "channel": "channel", "guild": "guild",
        "bot": "bot", "message": "message", "component": "component",
        "selected": "string", "selected_count": "number",
    },
    "modal": {
        "interaction": "interaction", "member": "member",
        "author": "member", "channel": "channel", "guild": "guild",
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
    "component": "部品",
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
        self.component_ids: dict[str, list[tuple[str, int, bool]]] = {
            "button": [], "select": []}
        self.modal_ids: set[str] = set()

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

        self._check_modals()
        seen_handlers: set[tuple[str, str | None]] = set()
        for handler in program.handlers:
            if handler.event not in {
                    "ready", "message", "button", "select", "modal"}:
                raise self.error(
                    f"on {handler.event} は使えません。使えるのは "
                    "on ready、on message、on button、on select、"
                    "on modal です。",
                    handler.line,
                )
            if handler.event in {"button", "select", "modal"}:
                if not handler.target_id:
                    raise self.error(
                        f"on {handler.event} には部品IDが必要です。",
                        handler.line)
            elif handler.target_id:
                raise self.error(
                    f"on {handler.event} には部品IDを書けません。",
                    handler.line)
            key = (handler.event, handler.target_id)
            if key in seen_handlers:
                raise self.error("同じハンドラが重なっています。", handler.line)
            seen_handlers.add(key)
            scope = dict(CONTEXTS[handler.event])
            if handler.event == "modal":
                modal = next((m for m in program.modals
                              if m.id == handler.target_id), None)
                if modal is None:
                    raise self.error(
                        f"モーダル {handler.target_id} が宣言されていません。",
                        handler.line)
                for field_decl in modal.fields:
                    scope[field_decl.name] = "string"
            self._check_body(handler.body, scope, handler.event)

        seen_commands: set[str] = set()
        for command in program.commands:
            self._check_command(command, seen_commands)

        self._check_component_handlers(seen_handlers)
        return CheckResult(warnings=self.warnings)

    # 📌 モーダル検査
    def _check_modals(self) -> None:
        for modal in self.program.modals:
            if modal.id in self.modal_ids:
                raise self.error(
                    f"モーダル {modal.id} が重なっています。", modal.line)
            self.modal_ids.add(modal.id)
            if not modal.title.strip() or len(modal.title) > 45:
                raise self.error(
                    "モーダルの title は1〜45文字にしてください。", modal.line)
            if not 1 <= len(modal.fields) <= 5:
                raise self.error(
                    "モーダルの field は1〜5件にしてください。", modal.line)
            seen: set[str] = set()
            for field_decl in modal.fields:
                if field_decl.name in seen or field_decl.name in CONTEXTS["modal"]:
                    raise self.error(
                        f"フィールド {field_decl.name} が重なっています。",
                        field_decl.line)
                seen.add(field_decl.name)
                if not field_decl.label.strip() or len(field_decl.label) > 45:
                    raise self.error(
                        "フィールドの label は1〜45文字にしてください。",
                        field_decl.line)
                if field_decl.style not in {"short", "paragraph"}:
                    raise self.error(
                        "フィールドの style は short か paragraph です。",
                        field_decl.line)
                if len(field_decl.placeholder) > 100:
                    raise self.error(
                        "placeholder は100文字以内にしてください。",
                        field_decl.line)
                for value in (field_decl.min_length, field_decl.max_length):
                    if value is not None and not 0 <= value <= 4000:
                        raise self.error(
                            "min_length と max_length は0〜4000です。",
                            field_decl.line)
                if (field_decl.min_length is not None
                        and field_decl.max_length is not None
                        and field_decl.min_length > field_decl.max_length):
                    raise self.error(
                        "min_length が max_length より大きくなっています。",
                        field_decl.line)
                if (field_decl.max_length is not None
                        and len(field_decl.default) > field_decl.max_length):
                    raise self.error(
                        "default が max_length を超えています。",
                        field_decl.line)
                self._warn_token_like(field_decl.label, field_decl.line)
                self._warn_token_like(field_decl.placeholder, field_decl.line)

    def _check_component_handlers(
            self, seen_handlers: set[tuple[str, str | None]]) -> None:
        for kind, entries in self.component_ids.items():
            for component_id, line, needs_handler in entries:
                if needs_handler and (kind, component_id) not in seen_handlers:
                    raise self.error(
                        f"{kind} {component_id} に対応する "
                        f"on {kind} {component_id} が必要です。", line)
        for event, target_id in seen_handlers:
            if event in {"button", "select"}:
                known = {entry[0] for entry in self.component_ids[event]}
                if target_id not in known:
                    # 💡 永続部品だけの再起動時ハンドラもあり得るため警告に留める
                    self.warnings.append(
                        f"on {event} {target_id} に対応する部品が"
                        "このファイルにありません。")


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
            if stmt.ephemeral and context not in {
                    "command", "button", "select", "modal"}:
                raise self.error(
                    "reply ephemeral は command、button、select、modal の"
                    "中だけで使えます。", stmt.line
                )
            if stmt.payload is not None:
                self._check_payload(stmt.payload, scope, context)
            else:
                self._check_expr(stmt.value, scope, context)
        elif isinstance(stmt, ast.Send):
            channel_type = self._check_expr(stmt.channel, scope, context)
            if channel_type not in {"channel", "unknown"}:
                raise self.error(
                    "send の最初にはチャンネルが必要です。", stmt.line
                )
            if stmt.payload is not None:
                self._check_payload(stmt.payload, scope, context)
            else:
                self._check_expr(stmt.value, scope, context)
        elif isinstance(stmt, ast.Update):
            if context not in {"button", "select"}:
                raise self.error(
                    "update は on button と on select の中だけで使えます。",
                    stmt.line)
            if stmt.payload is not None:
                self._check_payload(stmt.payload, scope, context)
            else:
                self._check_expr(stmt.value, scope, context)
        elif isinstance(stmt, ast.ShowModal):
            if context not in {"command", "button", "select"}:
                raise self.error(
                    "show_modal は command、on button、on select の中だけで"
                    "使えます。", stmt.line)
            if stmt.modal_id not in self.modal_ids:
                raise self.error(
                    f"モーダル {stmt.modal_id} が宣言されていません。",
                    stmt.line)
            if not any(h.event == "modal" and h.target_id == stmt.modal_id
                       for h in self.program.handlers):
                raise self.error(
                    f"on modal {stmt.modal_id} が必要です。", stmt.line)
        elif isinstance(stmt, ast.DisableComponents):
            if context not in {"button", "select"}:
                raise self.error(
                    "disable buttons は on button と on select の中だけで"
                    "使えます。", stmt.line)
        elif isinstance(stmt, ast.Log):
            self._check_expr(stmt.value, scope, context)
        elif isinstance(stmt, ast.Stop):
            pass
        else:  # pragma: no cover - 内部エラー
            raise self.error("知らない文です。", getattr(stmt, "line", 1))

    # 📌 画面部品の検査
    def _check_payload(self, payload: ast.PayloadDecl,
                       scope: dict[str, str], context: str) -> None:
        if payload.content is not None:
            self._check_text_expr(payload.content, scope, context, "content")
        if len(payload.embeds) > 10:
            raise self.error("embed は10件までです。", payload.line)
        for embed in payload.embeds:
            self._check_embed(embed, scope, context)
        if len(payload.buttons) > 25:
            raise self.error("button は25件までです。", payload.line)
        if len(payload.selects) > 5:
            raise self.error("select は5件までです。", payload.line)
        if payload.pages and (payload.content is not None or payload.embeds):
            raise self.error(
                "pages と content / embed は同じ返信に書けません。",
                payload.line)
        if payload.pages and (payload.buttons or payload.selects):
            raise self.error(
                "pages と buttons / select は同じ返信に書けません。",
                payload.line)
        if payload.timeout is not None and not 1 <= payload.timeout <= 86400:
            raise self.error("timeout は1〜86400秒にしてください。", payload.line)
        seen_buttons: set[str] = set()
        for button in payload.buttons:
            if button.id in seen_buttons:
                raise self.error(
                    f"ボタン {button.id} が重なっています。", button.line)
            seen_buttons.add(button.id)
            self._check_text_expr(button.label, scope, context, "button のラベル")
            if button.style not in {
                    "primary", "secondary", "success", "danger", "link"}:
                raise self.error(
                    "button の style は primary、secondary、success、"
                    "danger、link のどれかです。", button.line)
            if button.style == "link":
                if button.url is None:
                    raise self.error(
                        "link ボタンには url が必要です。", button.line)
                self._check_text_expr(button.url, scope, context, "url")
                if button.persistent:
                    raise self.error(
                        "link ボタンに persistent は書けません。", button.line)
            elif button.url is not None:
                raise self.error(
                    "url は link ボタンだけに書けます。", button.line)
            if button.emoji is not None:
                self._check_text_expr(button.emoji, scope, context, "emoji")
            if button.persistent:
                self._require_literal(button.label, button.line,
                                      "persistent ボタンのラベル")
                if button.emoji is not None:
                    self._require_literal(button.emoji, button.line,
                                          "persistent ボタンの emoji")
            self.component_ids["button"].append(
                (button.id, button.line, button.style != "link"))
        seen_selects: set[str] = set()
        for select in payload.selects:
            if select.id in seen_selects:
                raise self.error(
                    f"選択メニュー {select.id} が重なっています。", select.line)
            seen_selects.add(select.id)
            self._check_text_expr(
                select.placeholder, scope, context, "placeholder")
            if not 1 <= len(select.options) <= 25:
                raise self.error(
                    "select の option は1〜25件にしてください。", select.line)
            if not 0 <= select.min_values <= 25 or not 1 <= select.max_values <= 25:
                raise self.error(
                    "min_values と max_values の範囲が正しくありません。",
                    select.line)
            if select.min_values > select.max_values:
                raise self.error(
                    "min_values が max_values より大きくなっています。",
                    select.line)
            if select.max_values > len(select.options):
                raise self.error(
                    "max_values は option の件数以下にしてください。",
                    select.line)
            seen_values: set[str] = set()
            for option in select.options:
                self._check_text_expr(option.value, scope, context, "option の値")
                self._check_text_expr(option.label, scope, context, "option のラベル")
                if option.description is not None:
                    self._check_text_expr(
                        option.description, scope, context, "option の説明")
                if option.emoji is not None:
                    self._check_text_expr(option.emoji, scope, context, "emoji")
                if isinstance(option.value, ast.Literal):
                    value = str(option.value.value)
                    if value in seen_values:
                        raise self.error(
                            "select の option の値が重なっています。",
                            option.line)
                    seen_values.add(value)
                    if len(value) > 100:
                        raise self.error(
                            "option の値は100文字以内にしてください。",
                            option.line)
                if select.persistent:
                    for expr, what in (
                            (option.value, "値"), (option.label, "ラベル"),
                            (option.description, "説明"),
                            (option.emoji, "emoji")):
                        if expr is not None:
                            self._require_literal(
                                expr, option.line,
                                f"persistent select の option の{what}")
            if select.persistent:
                self._require_literal(
                    select.placeholder, select.line,
                    "persistent select の placeholder")
            self.component_ids["select"].append((select.id, select.line, True))
        if payload.pages:
            if len(payload.pages) > 25:
                raise self.error("page は25件までです。", payload.line)
            for page in payload.pages:
                if page.content is None and not page.embeds:
                    raise self.error(
                        "page には content か embed が必要です。", page.line)
                if page.content is not None:
                    self._check_text_expr(
                        page.content, scope, context, "content")
                if len(page.embeds) > 10:
                    raise self.error("embed は10件までです。", page.line)
                for embed in page.embeds:
                    self._check_embed(embed, scope, context)
        if (payload.content is None and not payload.embeds
                and not payload.pages and not payload.buttons
                and not payload.selects):
            raise self.error("返信ブロックが空です。", payload.line)

    def _check_embed(self, embed: ast.EmbedDecl,
                     scope: dict[str, str], context: str) -> None:
        seen: set[str] = set()
        limits = {"title": 256, "description": 4096, "footer": 2048,
                  "author": 256}
        for key, expr, line in embed.items:
            if key in seen:
                raise self.error(f"embed の {key} が重なっています。", line)
            seen.add(key)
            self._check_text_expr(expr, scope, context, key)
            if key in limits and isinstance(expr, ast.Literal):
                if len(str(expr.value)) > limits[key]:
                    raise self.error(
                        f"embed の {key} は{limits[key]}文字以内に"
                        "してください。", line)
            if key == "color" and isinstance(expr, ast.Literal):
                if not re.fullmatch(r"#[0-9A-Fa-f]{6}", str(expr.value)):
                    raise self.error(
                        "color は #RRGGBB の形で書いてください。", line)
        if len(embed.fields) > 25:
            raise self.error("embed の field は25件までです。", embed.line)
        for field_decl in embed.fields:
            self._check_text_expr(field_decl.name, scope, context, "field 名")
            self._check_text_expr(field_decl.value, scope, context, "field の値")
            if isinstance(field_decl.name, ast.Literal) and len(
                    str(field_decl.name.value)) > 256:
                raise self.error(
                    "field 名は256文字以内にしてください。", field_decl.line)
            if isinstance(field_decl.value, ast.Literal) and len(
                    str(field_decl.value.value)) > 1024:
                raise self.error(
                    "field の値は1024文字以内にしてください。",
                    field_decl.line)
        if not embed.items and not embed.fields:
            raise self.error("embed が空です。", embed.line)

    def _check_text_expr(self, expr: object, scope: dict[str, str],
                         context: str, what: str) -> None:
        value_type = self._check_expr(expr, scope, context)
        if value_type not in {"string", "number", "boolean", "unknown"}:
            raise self.error(f"{what} は文字列にしてください。",
                             getattr(expr, "line", 1))

    def _require_literal(self, expr: object, line: int, what: str) -> None:
        if not isinstance(expr, ast.Literal):
            raise self.error(
                f"{what}は固定の文字列にしてください。再起動後も"
                "部品を復元するためです。", line)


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
