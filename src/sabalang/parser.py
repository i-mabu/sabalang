# 📌 構文解析
"""SabaLang の構文解析。"""

import re

from . import ast_nodes as ast
from .commands import resolve_commands
from .errors import SabaError, suggestion_suffix
from .lexer import Token, tokenize

# 📌 予約語
RESERVED = {
    "bot",
    "intents",
    "on",
    "command",
    "description",
    "option",
    "required",
    "default",
    "min",
    "max",
    "let",
    "if",
    "else",
    "reply",
    "send",
    "log",
    "stop",
    "ephemeral",
    "true",
    "false",
    "and",
    "or",
    "not",
    "contains",
    "embed", "buttons", "button", "select", "modal", "field", "content",
    "title", "update", "show_modal", "disable", "pages", "page",
    "persistent", "owner_only", "style", "url", "emoji",
    "disabled", "placeholder", "label", "paragraph", "short",
    "min_length", "max_length", "footer", "color", "thumbnail",
    "image", "inline", "min_values", "max_values",
    "permission", "bot_permission", "bot_owner_only",
    "guild_only", "none", "exists", "components",
    "store", "schedule", "reset", "fn", "return", "for", "in",
    "break", "continue", "history", "limit",
    "guild_store", "member_store", "global_store",
    "command_group", "context_menu", "prefix_command",
    "defer", "followup", "edit_message",
    "while", "try", "catch", "finally", "throw",
    "import", "extension", "reminder", "remind",
}

# 📌 演算子・固定値としてだけ使う語（変数名・オプション名には使えない）
# 💡 これ以外の予約語は、コマンド名・オプション名の位置と式の中では
# 文脈で判定して名前として読む（例: command disable、option title）。
# 文の先頭では従来どおり文として読むため、既存構文は変わらない
OPERATOR_WORDS = {
    "true", "false", "none", "and", "or", "not", "contains",
    "exists", "in", "else",
}

# 📌 トップレベル宣言の名前（打ち間違い候補用）
DECLARATION_NAMES = (
    "bot", "import", "extension", "on", "command", "command_group",
    "context_menu", "prefix_command", "modal", "store", "schedule",
    "reminder", "fn", "history",
)

# 📌 bot宣言の中に書ける名前（打ち間違い候補用）
BOT_SETTING_NAMES = (
    "intents", "prefix", "presence", "voice_recording",
    "command_sync", "timezone", "sharding", "logging", "http",
    "reminder_restart", "env", "owner_id", "owner_env",
    "guild_leave", "speech", "execution_log", "external_commands",
)

# 📌 文の先頭に書ける主な名前（打ち間違い候補用）
# 💡 管理操作・音声操作は数が多いため、ここでは主な文だけを出す。
# 💡 候補に無い操作名の打ち間違いでは、従来どおり候補なしになる
STATEMENT_NAMES = (
    "let", "if", "else", "reply", "followup", "defer", "send",
    "update", "edit_message", "typing", "purge_messages",
    "show_modal", "disable", "log", "stop", "reset", "return",
    "break", "continue", "for", "while", "try", "catch",
    "finally", "throw", "remind",
)


class Parser:
    """トークン列から構文木を作る。"""

    def __init__(self, tokens: list[Token],
                 filename: str | None = None) -> None:
        self.tokens = tokens
        self.pos = 0
        self.filename = filename

    # 📌 トークン操作
    def peek(self) -> Token:
        return self.tokens[self.pos]

    def advance(self) -> Token:
        token = self.tokens[self.pos]
        if token.kind != "EOF":
            self.pos += 1
        return token

    def error(self, message: str, token: Token | None = None) -> SabaError:
        token = token or self.peek()
        return SabaError(message, token.line, self.filename)

    def skip_separators(self) -> None:
        while self.peek().kind == "NEWLINE" or self._is_symbol(";"):
            self.advance()

    def _is_symbol(self, value: str) -> bool:
        token = self.peek()
        return token.kind == "SYMBOL" and token.value == value

    def _is_ident(self, value: str) -> bool:
        token = self.peek()
        return token.kind == "IDENT" and token.value == value

    def _peek_at(self, offset: int) -> Token:
        index = min(self.pos + offset, len(self.tokens) - 1)
        return self.tokens[index]

    def _next_is_symbol(self, value: str) -> bool:
        token = self._peek_at(1)
        return token.kind == "SYMBOL" and token.value == value

    def expect_symbol(self, value: str, what: str) -> Token:
        if not self._is_symbol(value):
            raise self.error(f"{what}には {value} が必要です。")
        return self.advance()

    def expect_ident(self, what: str) -> Token:
        token = self.peek()
        if token.kind != "IDENT":
            raise self.error(f"{what}には名前が必要です。")
        return self.advance()

    def expect_new_name(self, what: str) -> Token:
        token = self.expect_ident(what)
        if token.value in RESERVED:
            raise self.error(f"{token.value} は予約語のため{what}に使えません。", token)
        return token

    # 📌 プログラム全体
    def parse_program(self) -> ast.Program:
        program = ast.Program(bot=None, filename=self.filename)
        self.skip_separators()
        while self.peek().kind != "EOF":
            self._parse_top_level(program, in_extension=False)
            self.skip_separators()
        # 💡 グループの設定を配下へ伝播しておく
        resolve_commands(program)
        return program

    def _parse_top_level(self, program: ast.Program,
                         in_extension: bool,
                         extension_name: str = "") -> None:
        """宣言を1件読んで program へ足す。"""
        decl: object = None
        if self._is_ident("bot"):
            if in_extension:
                raise self.error(
                    "extension の中に bot 宣言は書けません。")
            if program.bot is not None:
                raise self.error("bot 宣言は1つだけ書けます。")
            program.bot = self.parse_bot()
            decl = program.bot
        elif self._is_ident("import"):
            if in_extension:
                raise self.error(
                    "extension の中に import は書けません。"
                    "ファイルの先頭付近へ書いてください。")
            start = self.advance()
            relative = self._plain_string(
                self._expect_string("import"))
            program.imports.append((relative, start.line))
        elif self._is_ident("extension"):
            if in_extension:
                raise self.error("extension の入れ子はできません。")
            self._parse_extension(program)
        elif self._is_ident("on"):
            decl = self.parse_handler()
            program.handlers.append(decl)  # type: ignore[arg-type]
        elif self._is_ident("command"):
            decl = self.parse_command()
            program.commands.append(decl)  # type: ignore[arg-type]
        elif self._is_ident("command_group"):
            decl = self.parse_command_group()
            program.command_groups.append(decl)  # type: ignore[arg-type]
        elif self._is_ident("context_menu"):
            decl = self.parse_context_menu()
            program.context_menus.append(decl)  # type: ignore[arg-type]
        elif self._is_ident("prefix_command"):
            decl = self.parse_prefix_command()
            program.prefix_commands.append(decl)  # type: ignore[arg-type]
        elif self._is_ident("modal"):
            decl = self.parse_modal()
            program.modals.append(decl)  # type: ignore[arg-type]
        elif self._is_ident("store"):
            decl = self.parse_store()
            program.stores.append(decl)  # type: ignore[arg-type]
        elif self._is_ident("schedule"):
            decl = self.parse_schedule()
            program.schedules.append(decl)  # type: ignore[arg-type]
        elif self._is_ident("reminder"):
            decl = self.parse_reminder()
            program.reminders.append(decl)  # type: ignore[arg-type]
        elif self._is_ident("fn"):
            decl = self.parse_function()
            program.functions.append(decl)  # type: ignore[arg-type]
        elif self._is_ident("history"):
            decl = self.parse_history()
            program.histories.append(decl)  # type: ignore[arg-type]
        else:
            token = self.peek()
            suggestion = ""
            if token.kind == "IDENT":
                suggestion = suggestion_suffix(
                    str(token.value), DECLARATION_NAMES)
            raise self.error(
                "ここには bot、import、extension、on、command、"
                "command_group、context_menu、prefix_command、"
                "modal、store、schedule、reminder、fn、history の"
                "どれかが必要です。" + suggestion, token)
        if decl is not None and extension_name:
            decl.extension_name = extension_name  # type: ignore[attr-defined]

    def _parse_extension(self, program: ast.Program) -> None:
        """extension 名前 { 宣言... } のまとまりを読む。"""
        start = self.advance()  # 💡 extension
        name = self.expect_new_name("extension 名")
        extension_name = str(name.value)
        if extension_name in program.extensions:
            raise self.error(
                f"extension {extension_name} が重なっています。", start)
        program.extensions.append(extension_name)
        self.skip_separators()
        self.expect_symbol("{", "extension 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("extension 宣言が閉じていません。", start)
            self._parse_top_level(
                program, in_extension=True,
                extension_name=extension_name)
            self.skip_separators()
        self.advance()  # 💡 }

    def parse_bot(self) -> ast.BotDecl:
        start = self.advance()  # 💡 bot
        name_token = self.peek()
        if name_token.kind != "STRING":
            raise self.error("bot の後ろには名前の文字列が必要です。")
        self.advance()
        name = self._plain_string(name_token)
        self.skip_separators()
        self.expect_symbol("{", "bot 宣言")
        decl = ast.BotDecl(name=name, intents=[], line=start.line)
        seen_guild_leave = False
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("bot 宣言が閉じていません。", start)
            if self._is_ident("intents"):
                self.advance()
                while True:
                    decl.intents.append(self._expect_enum_name("intent"))
                    if self._is_symbol(","):
                        self.advance()
                        continue
                    break
            elif self._is_ident("prefix"):
                self.advance()
                if decl.prefix is not None:
                    raise self.error("prefix は1つだけ書けます。", start)
                decl.prefix = self._plain_string(
                    self._expect_string("prefix"))
            elif self._is_ident("presence"):
                self.advance()
                if decl.presence_status:
                    raise self.error("presence は1つだけ書けます。", start)
                status, activity, text, url = self._parse_presence_tail(
                    start)
                decl.presence_status = status
                decl.presence_activity = activity
                decl.presence_text = text
                decl.presence_url = url
            elif self._is_ident("voice_recording"):
                self.advance()
                mode = str(self.expect_ident(
                    "voice_recording の有効・無効").value)
                if mode not in {"enabled", "disabled"}:
                    raise self.error(
                        "voice_recording は enabled か disabled です。",
                        start)
                decl.voice_recording = mode == "enabled"
            elif self._is_ident("command_sync"):
                self.advance()
                mode = str(self.expect_ident("command_sync の方式").value)
                if mode not in {"global", "guilds", "manual"}:
                    raise self.error(
                        "command_sync は global、guilds、manual の"
                        "どれかです。", start)
                decl.sync_mode = mode
                if mode == "guilds":
                    decl.sync_guild_ids = self._parse_string_list(
                        "command_sync guilds")
            elif self._is_ident("timezone"):
                self.advance()
                decl.timezone_name = self._plain_string(
                    self._expect_string("timezone"))
            elif self._is_ident("sharding"):
                self._parse_sharding(decl, start)
            elif self._is_ident("logging"):
                self._parse_logging(decl, start)
            elif self._is_ident("http"):
                self._parse_http_settings(decl, start)
            elif self._is_ident("reminder_restart"):
                self.advance()
                mode = str(self.expect_ident(
                    "reminder_restart の方式").value)
                if mode not in {"fire", "skip"}:
                    raise self.error(
                        "reminder_restart は fire か skip です。",
                        start)
                decl.reminder_restart = mode
            elif self._is_ident("env"):
                self._parse_env_settings(decl, start)
            elif self._is_ident("owner_id"):
                self.advance()
                decl.owner_ids.extend(
                    self._parse_string_list("owner_id"))
            elif self._is_ident("guild_leave"):
                self.advance()
                if seen_guild_leave:
                    raise self.error(
                        "guild_leave は1つだけ書けます。", start)
                seen_guild_leave = True
                mode = str(self.expect_ident(
                    "guild_leave の有効・無効").value)
                if mode not in {"enabled", "disabled"}:
                    raise self.error(
                        "guild_leave は enabled か disabled です。"
                        "誤退出を防ぐため、退出を使うBotだけ"
                        "enabled と明示してください。",
                        start)
                decl.guild_leave = mode == "enabled"
            elif self._is_ident("speech"):
                self._parse_speech_settings(decl, start)
            elif self._is_ident("execution_log"):
                self.advance()
                mode = str(self.expect_ident(
                    "execution_log の有効・無効").value)
                if mode not in {"enabled", "disabled"}:
                    raise self.error(
                        "execution_log は enabled か disabled です。"
                        "実行ログは明示opt-inのため、必要なBotだけ"
                        "enabled と書いてください。", start)
                decl.execution_log = mode == "enabled"
            elif self._is_ident("external_commands"):
                self._parse_external_commands(decl, start)
            elif self._is_ident("owner_env"):
                self.advance()
                if decl.owner_env:
                    raise self.error(
                        "owner_env は1つだけ書けます。", start)
                decl.owner_env = self._plain_string(
                    self._expect_string("owner_env"))
            else:
                token = self.peek()
                suggestion = ""
                if token.kind == "IDENT":
                    suggestion = suggestion_suffix(
                        str(token.value), BOT_SETTING_NAMES)
                raise self.error(
                    "bot 宣言の中には intents、prefix、presence、"
                    "voice_recording、command_sync、timezone、"
                    "sharding、logging、http、reminder_restart、"
                    "env、owner_id、owner_env、guild_leave、"
                    "speech、execution_log、external_commands "
                    "だけ書けます。" + suggestion, token)
            self.skip_separators()
        self.advance()  # 💡 }
        return decl

    # 📌 bot 宣言の追加設定
    def _parse_sharding(self, decl: ast.BotDecl,
                        start: Token) -> None:
        # 💡 sharding auto / sharding manual count 4 ids 0, 1
        self.advance()
        if decl.shard_mode:
            raise self.error("sharding は1つだけ書けます。", start)
        mode = str(self.expect_ident("sharding の方式").value)
        if mode not in {"auto", "manual", "off"}:
            raise self.error(
                "sharding は auto、manual、off のどれかです。", start)
        decl.shard_mode = "" if mode == "off" else mode
        while self.peek().kind == "IDENT" and self.peek().value in {
                "count", "ids"}:
            key = str(self.advance().value)
            if key == "count":
                token = self.peek()
                if token.kind != "NUMBER" or not float(
                        token.value).is_integer():
                    raise self.error(
                        "sharding count の後ろには整数が必要です。",
                        start)
                self.advance()
                decl.shard_count = int(token.value)
            else:
                ids: list[int] = []
                while True:
                    token = self.peek()
                    if token.kind != "NUMBER" or not float(
                            token.value).is_integer():
                        raise self.error(
                            "sharding ids には整数の並びが必要です。",
                            start)
                    self.advance()
                    ids.append(int(token.value))
                    if self._is_symbol(","):
                        self.advance()
                        continue
                    break
                decl.shard_ids = ids

    def _parse_logging(self, decl: ast.BotDecl,
                       start: Token) -> None:
        # 💡 logging { level info format json }
        self.advance()
        self.skip_separators()
        self.expect_symbol("{", "logging 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("logging 宣言が閉じていません。", start)
            if self._is_ident("level"):
                self.advance()
                decl.log_level = str(
                    self.expect_ident("logging level").value)
            elif self._is_ident("format"):
                self.advance()
                decl.log_format = str(
                    self.expect_ident("logging format").value)
            else:
                raise self.error(
                    "logging の中には level と format だけ書けます。")
            self.skip_separators()
        self.advance()  # 💡 }

    def _parse_http_settings(self, decl: ast.BotDecl,
                             start: Token) -> None:
        # 💡 http { allow "api.example.com" timeout 5 }
        self.advance()
        self.skip_separators()
        self.expect_symbol("{", "http 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("http 宣言が閉じていません。", start)
            if self._is_ident("allow_local"):
                self.advance()
                decl.http_allow_local.extend(
                    self._parse_string_list("http allow_local"))
            elif self._is_ident("allow"):
                self.advance()
                decl.http_allow_hosts.extend(
                    self._parse_string_list("http allow"))
            elif self._is_ident("allow_http"):
                self.advance()
                decl.http_allow_http = True
            elif self._is_ident("timeout"):
                self.advance()
                token = self.peek()
                if token.kind != "NUMBER":
                    raise self.error(
                        "http timeout の後ろには数値が必要です。",
                        start)
                self.advance()
                decl.http_timeout = float(token.value)
            elif self._is_ident("max_bytes"):
                self.advance()
                token = self.peek()
                if token.kind != "NUMBER" or not float(
                        token.value).is_integer():
                    raise self.error(
                        "http max_bytes の後ろには整数が必要です。",
                        start)
                self.advance()
                decl.http_max_bytes = int(token.value)
            else:
                raise self.error(
                    "http の中には allow、allow_local、allow_http、"
                    "timeout、max_bytes だけ書けます。")
            self.skip_separators()
        self.advance()  # 💡 }

    def _parse_env_settings(self, decl: ast.BotDecl,
                            start: Token) -> None:
        # 💡 env { allow "ALLOWED_GUILD_IDS" override "ALLOWED_GUILD_IDS" }
        self.advance()
        self.skip_separators()
        self.expect_symbol("{", "env 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("env 宣言が閉じていません。", start)
            if self._is_ident("allow"):
                self.advance()
                decl.env_allow.extend(
                    self._parse_string_list("env allow"))
            elif self._is_ident("override"):
                self.advance()
                decl.env_override.extend(
                    self._parse_string_list("env override"))
            else:
                raise self.error(
                    "env の中には allow と override だけ書けます。")
            self.skip_separators()
        self.advance()  # 💡 }

    def _parse_speech_settings(self, decl: ast.BotDecl,
                               start: Token) -> None:
        # 💡 speech { max_chars 500 on_exceed split }
        self.advance()
        self.skip_separators()
        self.expect_symbol("{", "speech 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("speech 宣言が閉じていません。", start)
            if self._is_ident("max_chars"):
                self.advance()
                token = self.peek()
                if token.kind != "NUMBER" or not float(
                        token.value).is_integer():
                    raise self.error(
                        "speech max_chars の後ろには整数が必要です。",
                        start)
                self.advance()
                decl.speech_max_chars = int(token.value)
            elif self._is_ident("on_exceed"):
                self.advance()
                decl.speech_on_exceed = str(
                    self.expect_ident("speech on_exceed").value)
            else:
                raise self.error(
                    "speech の中には max_chars と on_exceed "
                    "だけ書けます。")
            self.skip_separators()
        self.advance()

    def _parse_external_commands(self, decl: ast.BotDecl,
                                 start: Token) -> None:
        # 💡 external_commands { allow "frame" command "/path/frame"
        #    timeout 10 max_output_bytes 65536 }
        self.advance()
        self.skip_separators()
        self.expect_symbol("{", "external_commands 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error(
                    "external_commands 宣言が閉じていません。", start)
            if not self._is_ident("allow"):
                raise self.error(
                    'external_commands の中には allow "名前" '
                    'command "実行ファイル" の形だけ書けます。')
            allow_token = self.advance()
            name = self._plain_string(
                self._expect_string("external_commands allow"))
            if not self._is_ident("command"):
                raise self.error(
                    'external_commands allow の後ろには '
                    'command "実行ファイル" が必要です。', allow_token)
            self.advance()
            command = self._plain_string(
                self._expect_string("external_commands command"))
            entry = ast.ExternalCommandDecl(
                name=name, command=command, line=allow_token.line)
            while self.peek().kind == "IDENT" and self.peek().value in {
                    "timeout", "max_output_bytes", "max_input_bytes"}:
                key = str(self.advance().value)
                token = self.peek()
                if token.kind != "NUMBER":
                    raise self.error(
                        f"external_commands {key} の後ろには"
                        "数値が必要です。", allow_token)
                self.advance()
                if key == "timeout":
                    entry.timeout_seconds = float(token.value)
                elif key == "max_output_bytes":
                    entry.max_output_bytes = int(token.value)
                else:
                    entry.max_input_bytes = int(token.value)
            decl.external_commands.append(entry)
            self.skip_separators()
        self.advance()

    def _fixed_value(self, value: object, sign: int = 1) -> object:
        """default 用の固定値（数値・文字列・真偽値・辞書・リスト）。"""
        if isinstance(value, ast.Literal):
            if sign < 0:
                if not isinstance(value.value, (int, float)) or \
                        isinstance(value.value, bool):
                    raise self.error(
                        "default の - は数値にだけ付けられます。")
                return -value.value
            return value.value
        if sign < 0:
            raise self.error("default の - は数値にだけ付けられます。")
        if isinstance(value, ast.RecordLiteral):
            result: dict[str, object] = {}
            for key, item in value.items:
                if key in result:
                    raise self.error(
                        f"default の辞書のキー {key} が重なっています。")
                result[key] = self._fixed_value(item)
            return result
        if isinstance(value, ast.ListLiteral):
            return [self._fixed_value(item) for item in value.items]
        if isinstance(value, ast.Unary) and value.op == "-":
            return self._fixed_value(value.operand, -1)
        raise self.error(
            "default には固定の値が必要です"
            "（例: default 0、default {}、default {a: 1}）。")

    def _parse_string_list(self, what: str) -> list[str]:
        values = [self._plain_string(self._expect_string(what))]
        while self._is_symbol(","):
            self.advance()
            values.append(self._plain_string(self._expect_string(what)))
        return values

    def _expect_enum_name(self, what: str) -> str:
        # 💡 guild-messages のようなハイフン違いも1つの名前として
        # 💡 読み、検査側で「もしかして guild_messages」と案内する
        name = str(self.expect_ident(what).value)
        while self._is_symbol("-") and self._peek_at(1).kind == "IDENT":
            self.advance()
            name += "-" + str(self.advance().value)
        return name

    def _parse_ident_list(self, what: str) -> list[str]:
        values = [self._expect_enum_name(what)]
        while self._is_symbol(","):
            self.advance()
            values.append(self._expect_enum_name(what))
        return values

    def _parse_presence_tail(
            self, start: Token) -> tuple[str, str, str, str]:
        # 💡 online playing "ゲーム" / idle / dnd listening "曲" の形
        status = str(self.expect_ident("プレゼンスの状態").value)
        activity = ""
        text = ""
        url = ""
        token = self.peek()
        if token.kind == "IDENT" and token.value in {
                "playing", "streaming", "listening", "watching",
                "competing", "custom"}:
            activity = str(self.advance().value)
            text = self._plain_string(
                self._expect_string("アクティビティの文章"))
            if self._is_ident("url"):
                self.advance()
                url = self._plain_string(self._expect_string("url"))
        return status, activity, text, url

    def parse_handler(self) -> ast.Handler:
        start = self.advance()  # 💡 on
        event_name = self._expect_enum_name("イベント名")
        target_id = None
        if event_name in {"button", "select", "modal"}:
            target = self.expect_new_name("部品ID")
            target_id = str(target.value)
        declared = self.parse_declared_block()
        return ast.Handler(
            event=event_name, body=declared[4], line=start.line,
            target_id=target_id, permissions=declared[0],
            bot_permissions=declared[1], guild_only=declared[2],
            bot_owner_only=declared[3],
        )

    # 📌 権限宣言つきブロック
    def parse_declared_block(
            self) -> tuple[list[str], list[str], bool, bool, list[object]]:
        # 💡 戻り値は permission、bot_permission、guild_only、
        # bot_owner_only、本文の順
        self.skip_separators()
        self.expect_symbol("{", "ブロック")
        permissions: list[str] = []
        bot_permissions: list[str] = []
        guild_only = False
        bot_owner_only = False
        body: list[object] = []
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("ブロックが閉じていません。")
            if not body and self._is_ident("permission"):
                self.advance()
                permissions.extend(self._parse_ident_list("権限名"))
            elif not body and self._is_ident("bot_permission"):
                self.advance()
                bot_permissions.extend(self._parse_ident_list("権限名"))
            elif not body and self._is_ident("guild_only"):
                self.advance()
                guild_only = True
            elif not body and self._is_ident("bot_owner_only"):
                self.advance()
                bot_owner_only = True
            else:
                body.append(self.parse_statement())
            self.skip_separators()
        self.advance()
        return (permissions, bot_permissions, guild_only,
                bot_owner_only, body)

    # 📌 モーダル宣言
    def parse_modal(self) -> ast.ModalDecl:
        start = self.advance()  # 💡 modal
        name = self.expect_new_name("モーダルID")
        modal = ast.ModalDecl(id=str(name.value), line=start.line)
        self.skip_separators()
        self.expect_symbol("{", "modal 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("modal 宣言が閉じていません。", start)
            if self._is_ident("title"):
                self.advance()
                modal.title = self._plain_string(self._expect_string("title"))
            elif self._is_ident("field"):
                modal.fields.append(self.parse_modal_field())
            else:
                token = self.peek()
                suggestion = ""
                if token.kind == "IDENT":
                    suggestion = suggestion_suffix(
                        str(token.value), ("title", "field"))
                raise self.error(
                    "modal の中には title と field だけ書けます。"
                    + suggestion, token)
            self.skip_separators()
        self.advance()
        return modal

    def parse_modal_field(self) -> ast.ModalField:
        start = self.advance()  # 💡 field
        name = self.expect_new_name("フィールド名")
        field_decl = ast.ModalField(name=str(name.value), line=start.line)
        self.skip_separators()
        self.expect_symbol("{", "field 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("field 宣言が閉じていません。", start)
            if self._is_ident("label"):
                self.advance()
                field_decl.label = self._plain_string(
                    self._expect_string("label"))
            elif self._is_ident("description"):
                self.advance()
                field_decl.description = self._plain_string(
                    self._expect_string("description"))
            elif self._is_ident("type"):
                self.advance()
                field_decl.kind = str(self.expect_ident("type").value)
            elif self._is_ident("style"):
                self.advance()
                field_decl.style = str(self.expect_ident("style").value)
            elif self._is_ident("required"):
                self.advance()
                field_decl.required = True
            elif self._is_ident("placeholder"):
                self.advance()
                field_decl.placeholder = self._plain_string(
                    self._expect_string("placeholder"))
            elif self._is_ident("default"):
                self.advance()
                # 💡 固定文字列は従来どおり、それ以外は表示時に評価する式
                if self.peek().kind == "STRING":
                    token = self.advance()
                    try:
                        field_decl.default = self._plain_string(token)
                    except SabaError:
                        # 💡 補間入りは動的な初期値として式で持つ
                        field_decl.default_expr = self._string_template(token)
                else:
                    field_decl.default_expr = self.parse_expression()
            elif self._is_ident("option"):
                field_decl.options.append(self._parse_select_option())
            elif self._is_ident("channel_types"):
                self.advance()
                field_decl.channel_types = self._parse_ident_list(
                    "チャンネルの種類")
            elif self._is_ident("extensions"):
                self.advance()
                field_decl.extensions = self._parse_ident_list("拡張子")
            elif self.peek().kind == "IDENT" and self.peek().value in {
                    "min_length", "max_length", "min_values",
                    "max_values", "max_size"}:
                key = str(self.advance().value)
                token = self.peek()
                if (token.kind != "NUMBER"
                        or not float(token.value).is_integer()):
                    raise self.error(f"{key} の後ろには整数が必要です。")
                self.advance()
                setattr(field_decl, key, int(token.value))
            else:
                raise self.error(
                    "field の中には label、description、type、style、"
                    "required、placeholder、default、option、"
                    "channel_types、extensions、min_length、max_length、"
                    "min_values、max_values、max_size だけ書けます。")
            self.skip_separators()
        self.advance()
        return field_decl

    def _expect_string(self, what: str) -> Token:
        token = self.peek()
        if token.kind != "STRING":
            raise self.error(f"{what} の後ろには文字列が必要です。")
        return self.advance()

    # 📌 store 宣言
    def parse_store(self) -> ast.StoreDecl:
        start = self.advance()  # 💡 store
        # 💡 store shared member の形で宣言全体を共有storeへ入れる
        shared = False
        if self._is_ident("shared"):
            self.advance()
            shared = True
        scope = self.expect_ident("store の範囲")
        if str(scope.value) not in {"guild", "member", "global"}:
            raise self.error(
                "store の範囲は guild、member、global のどれかです。"
                "共有する場合は store shared member のように"
                "書いてください。", scope)
        # 💡 store member shared の書き方も受け付ける
        if self._is_ident("shared"):
            self.advance()
            shared = True
        decl = ast.StoreDecl(scope=str(scope.value), line=start.line,
                             shared=shared)
        self.skip_separators()
        self.expect_symbol("{", "store 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("store 宣言が閉じていません。", start)
            name = self.expect_new_name("store の項目名")
            self.expect_symbol(":", "store の項目")
            type_token = self.expect_ident("store の型")
            field_decl = ast.StoreField(
                name=str(name.value), type_name=str(type_token.value),
                line=name.line)
            # 💡 default と shared はどちらの順でも書ける
            # （例: points: number default 0 shared）
            for _ in range(2):
                if self._is_ident("shared"):
                    self.advance()
                    field_decl.shared = True
                elif self._is_ident("default"):
                    self.advance()
                    sign = 1
                    if self._is_symbol("-"):
                        self.advance()
                        sign = -1
                    value = self.parse_expression()
                    field_decl.default = self._fixed_value(
                        value, sign)
                    field_decl.has_default = True
                else:
                    break
            decl.fields.append(field_decl)
            self.skip_separators()
        self.advance()
        return decl

    # 📌 schedule 宣言
    def parse_schedule(self) -> ast.ScheduleDecl:
        start = self.advance()  # 💡 schedule
        name = self.expect_new_name("schedule 名")
        decl = ast.ScheduleDecl(name=str(name.value), line=start.line)
        self.skip_separators()
        self.expect_symbol("{", "schedule 宣言")
        self.skip_separators()
        seen_timing = False
        seen_scope = False
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("schedule 宣言が閉じていません。", start)
            if not decl.body and self._is_ident("permission"):
                self.advance()
                decl.permissions.extend(
                    self._parse_ident_list("権限名"))
            elif not decl.body and self._is_ident("bot_permission"):
                self.advance()
                decl.bot_permissions.extend(
                    self._parse_ident_list("権限名"))
            elif not decl.body and self._is_ident("bot_owner_only"):
                self.advance()
                decl.bot_owner_only = True
            elif not decl.body and self._is_ident("daily"):
                if seen_timing:
                    raise self.error(
                        "daily と every はどちらか1つだけ書けます。", start)
                seen_timing = True
                self.advance()
                if not self._is_ident("at"):
                    raise self.error('daily の後ろには at "HH:MM" が必要です。')
                self.advance()
                decl.kind = "daily"
                decl.time_text = self._plain_string(
                    self._expect_string("daily at"))
                if self._is_ident("timezone"):
                    self.advance()
                    decl.timezone_name = self._plain_string(
                        self._expect_string("timezone"))
            elif not decl.body and self._is_ident("every"):
                if seen_timing:
                    raise self.error(
                        "daily と every はどちらか1つだけ書けます。", start)
                seen_timing = True
                self.advance()
                token = self.peek()
                if token.kind != "NUMBER" or not float(
                        token.value).is_integer():
                    raise self.error("every の後ろには整数が必要です。")
                self.advance()
                unit = self.expect_ident("every の単位")
                factors = {"seconds": 1, "minutes": 60, "hours": 3600,
                           "days": 86400}
                if str(unit.value) not in factors:
                    raise self.error(
                        "every の単位は seconds、minutes、hours、days の"
                        "どれかです。", unit)
                decl.kind = "interval"
                decl.interval_seconds = int(token.value) * factors[
                    str(unit.value)]
            elif not decl.body and self._is_ident("global"):
                if seen_scope:
                    raise self.error("実行範囲が重なっています。", start)
                seen_scope = True
                self.advance()
                decl.per_guild = False
            elif not decl.body and self._is_ident("per"):
                if seen_scope:
                    raise self.error("実行範囲が重なっています。", start)
                seen_scope = True
                self.advance()
                if not self._is_ident("guild"):
                    raise self.error("per の後ろには guild が必要です。")
                self.advance()
                decl.per_guild = True
            else:
                decl.body.append(self.parse_statement())
            self.skip_separators()
        self.advance()
        if not seen_timing:
            raise self.error(
                'schedule には daily at "HH:MM" か every のどちらかが'
                "必要です。", start)
        return decl

    # 📌 引数並び（fn / reminder 共通）
    def _parse_params(self, what: str) -> list[tuple[str, str]]:
        self.expect_symbol("(", what)
        params: list[tuple[str, str]] = []
        self.skip_separators()
        if not self._is_symbol(")"):
            while True:
                param = self.expect_new_name("引数名")
                type_name = "unknown"
                if self._is_symbol(":"):
                    self.advance()
                    type_name = self._expect_enum_name("引数の型")
                params.append((str(param.value), type_name))
                self.skip_separators()
                if self._is_symbol(","):
                    self.advance()
                    self.skip_separators()
                    continue
                break
        self.expect_symbol(")", what)
        return params

    # 📌 関数宣言
    def parse_function(self) -> ast.FunctionDecl:
        start = self.advance()  # 💡 fn
        name = self.expect_new_name("関数名")
        params = self._parse_params("関数宣言")
        declared = self.parse_declared_block()
        return ast.FunctionDecl(
            name=str(name.value), params=params, body=declared[4],
            line=start.line, permissions=declared[0],
            bot_permissions=declared[1], guild_only=declared[2],
            bot_owner_only=declared[3])

    # 📌 リマインダー宣言
    def parse_reminder(self) -> ast.ReminderDecl:
        start = self.advance()  # 💡 reminder
        name = self.expect_new_name("reminder 名")
        params: list[tuple[str, str]] = []
        if self._is_symbol("("):
            params = self._parse_params("reminder 宣言")
        declared = self.parse_declared_block()
        return ast.ReminderDecl(
            name=str(name.value), params=params, body=declared[4],
            line=start.line, permissions=declared[0],
            bot_permissions=declared[1], guild_only=declared[2],
            bot_owner_only=declared[3])

    # 📌 履歴宣言
    def parse_history(self) -> ast.HistoryDecl:
        start = self.advance()  # 💡 history
        # 💡 history shared 名前 の形で共有storeへ入れる
        shared = False
        if self._is_ident("shared"):
            self.advance()
            shared = True
        name = self.expect_new_name("履歴名")
        # 💡 history 名前 shared の書き方も受け付ける
        if self._is_ident("shared"):
            if shared:
                raise self.error("shared が重なっています。", start)
            self.advance()
            shared = True
        decl = ast.HistoryDecl(
            name=str(name.value), line=start.line, shared=shared)
        self.skip_separators()
        self.expect_symbol("{", "history 宣言")
        self.skip_separators()
        seen_limit = False
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("history 宣言が閉じていません。", start)
            if self._is_ident("shared"):
                if decl.shared:
                    raise self.error("shared が重なっています。", start)
                self.advance()
                decl.shared = True
                self.skip_separators()
                continue
            if not self._is_ident("limit"):
                token = self.peek()
                suggestion = ""
                if token.kind == "IDENT":
                    suggestion = suggestion_suffix(
                        str(token.value), ("limit", "shared"))
                raise self.error(
                    "history の中には limit と shared だけ書けます。"
                    + suggestion, token)
            if seen_limit:
                raise self.error("limit が重なっています。", start)
            seen_limit = True
            self.advance()
            token = self.peek()
            if token.kind != "NUMBER" or not float(token.value).is_integer():
                raise self.error("limit の後ろには整数が必要です。")
            self.advance()
            decl.limit = int(token.value)
            self.skip_separators()
        self.advance()
        return decl

    # 📌 コマンド宣言
    def _parse_command_name(self, what: str) -> str:
        # 💡 名前の位置は文脈が確定するため、予約語もそのまま使える
        # （例: command disable、command_group reset）。
        # 引用符表記（command "stop"）も同じ名前として読む
        token = self.peek()
        if token.kind == "STRING":
            self.advance()
            return self._plain_string(token)
        name = self.expect_ident(what)
        command_name = str(name.value)
        # 💡 コマンド名のハイフン（例: game-points）を受け付ける
        while self._is_symbol("-"):
            self.advance()
            part = self.peek()
            if part.kind == "IDENT":
                command_name += "-" + str(part.value)
                self.advance()
            elif part.kind == "NUMBER" and float(part.value).is_integer():
                command_name += "-" + str(int(part.value))
                self.advance()
            else:
                raise self.error(
                    "コマンド名の - の後ろには名前が必要です。", part)
        return command_name

    def _parse_locale(self) -> str:
        # 💡 ja、en-US、es-419 のようなロケール名
        token = self.expect_ident("ロケール")
        locale = str(token.value)
        while self._is_symbol("-"):
            self.advance()
            part = self.peek()
            if part.kind == "IDENT":
                locale += "-" + str(part.value)
                self.advance()
            elif part.kind == "NUMBER" and float(part.value).is_integer():
                locale += "-" + str(int(part.value))
                self.advance()
            else:
                raise self.error(
                    "ロケールの - の後ろには名前が必要です。", part)
        return locale

    def _parse_localization(self, target: object, kind: str) -> None:
        # 💡 name_localization ja "..." の形
        start = self.advance()
        locale = self._parse_locale()
        text = self._plain_string(
            self._expect_string(f"{kind}_localization"))
        table = getattr(target, f"{kind}_localizations")
        if locale in table:
            raise self.error(
                f"{kind}_localization {locale} が重なっています。", start)
        table[locale] = text

    def _parse_cooldown(self, target: object) -> None:
        # 💡 cooldown 10 seconds per user rate 3 の形
        start = self.advance()
        token = self.peek()
        if token.kind != "NUMBER":
            raise self.error("cooldown の後ろには数値が必要です。")
        self.advance()
        unit = str(self.expect_ident("cooldown の単位").value)
        factors = {"seconds": 1, "minutes": 60, "hours": 3600}
        if unit not in factors:
            raise self.error(
                "cooldown の単位は seconds、minutes、hours の"
                "どれかです。", start)
        target.cooldown_seconds = (  # type: ignore[attr-defined]
            float(token.value) * factors[unit])
        while self.peek().kind == "IDENT" and self.peek().value in {
                "per", "rate"}:
            key = str(self.advance().value)
            if key == "per":
                target.cooldown_scope = str(  # type: ignore[attr-defined]
                    self.expect_ident("cooldown の範囲").value)
            else:
                rate = self.peek()
                if rate.kind != "NUMBER" or not float(
                        rate.value).is_integer():
                    raise self.error("rate の後ろには整数が必要です。")
                self.advance()
                target.cooldown_rate = int(  # type: ignore[attr-defined]
                    rate.value)

    def _parse_command_header(self, target: object, *,
                              in_group: bool = False,
                              allow_description: bool = True) -> bool:
        """コマンド先頭の宣言を1つ読む。読めたら True。

        本文が始まった後の宣言は受け付けない（呼び出し側で制御する）。
        """
        # 💡 予約語のオプション名への代入（例: description = "..."）は
        # 宣言ではなく本文として読む
        if (self._peek_at(1).kind == "SYMBOL"
                and self._peek_at(1).value in {"=", "+=", "-="}):
            return False
        if self._is_ident("permission"):
            self.advance()
            target.permissions.extend(  # type: ignore[attr-defined]
                self._parse_ident_list("権限名"))
            return True
        if self._is_ident("bot_permission"):
            self.advance()
            target.bot_permissions.extend(  # type: ignore[attr-defined]
                self._parse_ident_list("権限名"))
            return True
        if self._is_ident("bot_owner_only"):
            self.advance()
            target.bot_owner_only = True  # type: ignore[attr-defined]
            return True
        if self._is_ident("guild_only"):
            self.advance()
            target.guild_only = True  # type: ignore[attr-defined]
            return True
        if self._is_ident("description") and allow_description:
            self.advance()
            text = self._plain_string(self._expect_string("description"))
            if target.description:  # type: ignore[attr-defined]
                raise self.error("description は1つだけ書けます。")
            target.description = text  # type: ignore[attr-defined]
            return True
        if self._is_ident("name_localization"):
            self._parse_localization(target, "name")
            return True
        if self._is_ident("description_localization"):
            if not allow_description:
                raise self.error(
                    "ここには description_localization を書けません。")
            self._parse_localization(target, "description")
            return True
        if self._is_ident("contexts") and not self._next_is_symbol("="):
            if in_group:
                raise self.error(
                    "グループ内のコマンドには contexts を書けません。"
                    "command_group へ書いてください。")
            self.advance()
            if target.contexts is not None:  # type: ignore[attr-defined]
                raise self.error("contexts は1つだけ書けます。")
            target.contexts = (  # type: ignore[attr-defined]
                self._parse_ident_list(
                    "実行文脈"))
            return True
        if self._is_ident("installs") and not self._next_is_symbol("="):
            if in_group:
                raise self.error(
                    "グループ内のコマンドには installs を書けません。"
                    "command_group へ書いてください。")
            self.advance()
            if target.installs is not None:  # type: ignore[attr-defined]
                raise self.error("installs は1つだけ書けます。")
            target.installs = (  # type: ignore[attr-defined]
                self._parse_ident_list(
                    "インストール種別"))
            return True
        if (self._is_ident("guilds")
                and self._peek_at(1).kind == "STRING"):
            if in_group:
                raise self.error(
                    "グループ内のコマンドには guilds を書けません。"
                    "command_group へ書いてください。")
            self.advance()
            if target.guild_ids:  # type: ignore[attr-defined]
                raise self.error("guilds は1つだけ書けます。")
            target.guild_ids = (  # type: ignore[attr-defined]
                self._parse_string_list("guilds"))
            return True
        if (self._is_ident("only_in_channels")
                and self._peek_at(1).kind == "STRING"):
            self.advance()
            if target.channel_ids:  # type: ignore[attr-defined]
                raise self.error("only_in_channels は1つだけ書けます。")
            target.channel_ids = (  # type: ignore[attr-defined]
                self._parse_string_list(
                    "only_in_channels"))
            return True
        if (self._is_ident("only_in_channel_env")
                and self._peek_at(1).kind == "STRING"):
            self.advance()
            if target.channel_env:  # type: ignore[attr-defined]
                raise self.error(
                    "only_in_channel_env は1つだけ書けます。")
            target.channel_env = (  # type: ignore[attr-defined]
                self._plain_string(
                    self._expect_string("only_in_channel_env")))
            return True
        if (self._is_ident("cooldown")
                and self._peek_at(1).kind == "NUMBER"):
            if (target.cooldown_seconds  # type: ignore[attr-defined]
                    is not None):
                raise self.error("cooldown は1つだけ書けます。")
            self._parse_cooldown(target)
            return True
        return False

    def parse_command(self, in_group: bool = False) -> ast.Command:
        start = self.advance()  # 💡 command
        command = ast.Command(
            name=self._parse_command_name("コマンド名"), line=start.line)
        self._parse_command_body(command, start, in_group=in_group)
        return command

    def _parse_command_body(self, command: ast.Command, start: Token, *,
                            in_group: bool = False,
                            allow_options: bool = True,
                            allow_description: bool = True) -> None:
        self.skip_separators()
        self.expect_symbol("{", "command 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("command 宣言が閉じていません。", start)
            if not command.body and self._parse_command_header(
                    command, in_group=in_group,
                    allow_description=allow_description):
                pass
            elif (not command.body and self._is_ident("option")
                    and allow_options
                    and not (self._peek_at(1).kind == "SYMBOL"
                             and self._peek_at(1).value in {
                                 "=", "+=", "-="})):
                command.options.append(self.parse_option())
            elif (not command.body and command.kind == "prefix"
                    and self._is_ident("aliases")
                    and not self._next_is_symbol("=")):
                self.advance()
                while True:
                    command.aliases.append(
                        self._parse_command_name("別名"))
                    if self._is_symbol(","):
                        self.advance()
                        continue
                    break
            elif (not command.body and command.kind == "prefix"
                    and self._is_ident("prefix")
                    and self._peek_at(1).kind == "STRING"):
                self.advance()
                if command.prefix is not None:
                    raise self.error("prefix は1つだけ書けます。", start)
                command.prefix = self._plain_string(
                    self._expect_string("prefix"))
            elif (not command.body and self._is_ident("option")
                    and not (self._peek_at(1).kind == "SYMBOL"
                             and self._peek_at(1).value in {
                                 "=", "+=", "-="})):
                raise self.error(
                    "ここには option を書けません。", start)
            elif (not command.body and self._is_ident("description")
                    and not (self._peek_at(1).kind == "SYMBOL"
                             and self._peek_at(1).value in {
                                 "=", "+=", "-="})):
                raise self.error(
                    "ここには description を書けません。", start)
            else:
                command.body.append(self.parse_statement())
            self.skip_separators()
        self.advance()  # 💡 }

    def parse_command_group(self, depth: int = 1) -> ast.CommandGroup:
        start = self.advance()  # 💡 command_group
        group = ast.CommandGroup(
            name=self._parse_command_name("グループ名"), line=start.line)
        self.skip_separators()
        self.expect_symbol("{", "command_group 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error(
                    "command_group 宣言が閉じていません。", start)
            if self._is_ident("command"):
                group.commands.append(self.parse_command(in_group=True))
            elif self._is_ident("command_group"):
                if depth >= 2:
                    raise self.error(
                        "command_group は2階層までです"
                        "（例: /config admin reset）。", start)
                group.groups.append(
                    self.parse_command_group(depth=depth + 1))
            elif not self._parse_command_header(
                    group, in_group=depth > 1):
                raise self.error(
                    "command_group の中には description、permission、"
                    "bot_permission、bot_owner_only、guild_only、"
                    "contexts、installs、guilds、cooldown、"
                    "only_in_channels、only_in_channel_env、"
                    "command、command_group だけ書けます。")
            self.skip_separators()
        self.advance()  # 💡 }
        return group

    def parse_context_menu(self) -> ast.Command:
        start = self.advance()  # 💡 context_menu
        kind_token = self.expect_ident("context_menu の種類")
        kind = str(kind_token.value)
        if kind not in {"user", "message"}:
            raise self.error(
                "context_menu の種類は user か message です。", kind_token)
        name = self._plain_string(self._expect_string("context_menu 名"))
        command = ast.Command(
            name=name, line=start.line, kind=f"context_{kind}")
        self._parse_command_body(
            command, start, allow_options=False, allow_description=False)
        return command

    def parse_prefix_command(self) -> ast.Command:
        start = self.advance()  # 💡 prefix_command
        command = ast.Command(
            name=self._parse_command_name("コマンド名"), line=start.line,
            kind="prefix")
        self._parse_command_body(command, start)
        return command

    def parse_option(self) -> ast.Option:
        start = self.advance()  # 💡 option
        # 💡 名前の位置は文脈が確定するため、予約語もそのまま使える
        # （例: option title: string）。引用符表記
        # （option "title": string）も同じ名前として読む。
        # 演算子・固定値の語だけは式の中で参照できないため弾く
        token = self.peek()
        if token.kind == "STRING":
            self.advance()
            option_name = self._plain_string(token)
            if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", option_name):
                raise self.error(
                    "引用符で書くオプション名は、英字か _ で始まる"
                    "英数字と _ だけにしてください"
                    "（本文でそのまま参照するため）。", token)
        else:
            option_name = str(self.expect_ident("オプション名").value)
        if option_name in OPERATOR_WORDS:
            raise self.error(
                f"{option_name} は演算子・固定値のため"
                "オプション名に使えません。", token)
        self.expect_symbol(":", "option 宣言")
        type_token = self.expect_ident("オプションの型")
        # 💡 text-channel のようなハイフン違いも型名として読み、
        # 💡 検査側で候補を案内する
        type_name = str(type_token.value)
        while self._is_symbol("-") and self._peek_at(1).kind == "IDENT":
            self.advance()
            type_name += "-" + str(self.advance().value)
        option = ast.Option(
            name=option_name, type_name=type_name,
            line=start.line)
        self.skip_separators()
        self.expect_symbol("{", "option 宣言")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("option 宣言が閉じていません。", start)
            if self._is_ident("description"):
                self.advance()
                option.description = self._plain_string(
                    self._expect_string("description"))
            elif self._is_ident("name_localization"):
                self._parse_localization(option, "name")
            elif self._is_ident("description_localization"):
                self._parse_localization(option, "description")
            elif self._is_ident("required"):
                self.advance()
                option.required = True
            elif self._is_ident("default"):
                self.advance()
                sign = 1
                if self._is_symbol("-"):
                    self.advance()
                    sign = -1
                value = self.parse_expression()
                if not isinstance(value, ast.Literal):
                    raise self.error("default には固定の値が必要です。")
                option.default = (
                    sign * value.value if sign < 0 else value.value)
                option.has_default = True
            elif self._is_ident("min") or self._is_ident("max"):
                key = str(self.advance().value)
                sign = 1
                if self._is_symbol("-"):
                    self.advance()
                    sign = -1
                token = self.peek()
                if token.kind != "NUMBER":
                    raise self.error(f"{key} の後ろには数値が必要です。")
                self.advance()
                if key == "min":
                    option.minimum = (  # type: ignore[operator]
                        sign * token.value)
                else:
                    option.maximum = (  # type: ignore[operator]
                        sign * token.value)
            elif (self._is_ident("min_length")
                    or self._is_ident("max_length")):
                key = str(self.advance().value)
                token = self.peek()
                if token.kind != "NUMBER" or not float(
                        token.value).is_integer():
                    raise self.error(f"{key} の後ろには整数が必要です。")
                self.advance()
                setattr(option, key, int(token.value))
            elif self._is_ident("choices"):
                self.advance()
                if option.choices:
                    raise self.error("choices は1つだけ書けます。", start)
                option.choices = self._parse_choices()
            elif self._is_ident("autocomplete"):
                self.advance()
                if option.autocomplete is not None:
                    raise self.error(
                        "autocomplete は1つだけ書けます。", start)
                option.autocomplete = str(
                    self.expect_new_name("候補を返す関数名").value)
            elif self._is_ident("max_size"):
                self.advance()
                token = self.peek()
                if token.kind != "NUMBER" or not float(
                        token.value).is_integer():
                    raise self.error("max_size の後ろには整数が必要です。")
                self.advance()
                option.max_size = int(token.value)
            elif self._is_ident("extensions"):
                self.advance()
                if option.extensions:
                    raise self.error("extensions は1つだけ書けます。", start)
                option.extensions = self._parse_ident_list("拡張子")
            else:
                raise self.error(
                    "option の中には description、required、default、"
                    "min、max、min_length、max_length、choices、"
                    "autocomplete、max_size、extensions、"
                    "name_localization、description_localization "
                    "だけ書けます。")
            self.skip_separators()
        self.advance()  # 💡 }
        return option

    def _parse_choices(self) -> list[ast.ChoiceDecl]:
        self.skip_separators()
        self.expect_symbol("{", "choices")
        choices: list[ast.ChoiceDecl] = []
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("choices が閉じていません。")
            if not self._is_ident("choice"):
                raise self.error("choices の中には choice だけ書けます。")
            start = self.advance()
            name = self._plain_string(self._expect_string("choice の表示名"))
            sign = 1
            if self._is_symbol("-"):
                self.advance()
                sign = -1
            value = self.parse_expression()
            if not isinstance(value, ast.Literal):
                raise self.error("choice の値には固定の値が必要です。")
            choice = ast.ChoiceDecl(
                name=name,
                value=sign * value.value if sign < 0 else value.value,
                line=start.line)
            # 💡 choice "表示名" 値 { name_localization ja "..." } も可
            self.skip_separators()
            if self._is_symbol("{"):
                self.advance()
                self.skip_separators()
                while not self._is_symbol("}"):
                    if not self._is_ident("name_localization"):
                        raise self.error(
                            "choice の中には name_localization だけ"
                            "書けます。")
                    self._parse_localization(choice, "name")
                    self.skip_separators()
                self.advance()
            choices.append(choice)
            self.skip_separators()
        self.advance()  # 💡 }
        return choices

    # 📌 送信オプション（メンション許可・返信参照）
    def _parse_allow_mentions(self) -> list[str]:
        # 💡 allow_mentions users, roles の形
        self.advance()
        return self._parse_ident_list("メンション種別")

    def _parse_trailing_options(self) -> dict[str, object]:
        """単文送信の後ろに付く修飾を読む。"""
        options: dict[str, object] = {}
        while self.peek().kind == "IDENT" and self.peek().value in {
                "allow_mentions", "allow_mention", "reply_to",
                "attach", "sticker", "video", "gif", "silent"}:
            key = str(self.peek().value)
            if key == "silent":
                # 💡 silent は通知なし送信の後置修飾（引数は取らない）
                self.advance()
                options["silent"] = True
            elif key == "allow_mentions":
                options.setdefault(
                    "allow_mentions", []).extend(  # type: ignore[attr-defined]
                    self._parse_allow_mentions())
            elif key == "allow_mention":
                self.advance()
                options.setdefault(
                    "allow_targets", []).append(  # type: ignore[attr-defined]
                    self.parse_unary())
            elif key == "attach":
                self.advance()
                options.setdefault("attachments", []).append(
                    self.parse_unary())
            elif key == "sticker":
                self.advance()
                options.setdefault("stickers", []).append(
                    self.parse_unary())
            elif key in {"video", "gif"}:
                self.advance()
                options.setdefault("media_urls", []).append(
                    (key, self.parse_unary()))
            else:
                self.advance()
                if "reference" in options:
                    raise self.error("reply_to は1つだけ書けます。")
                options["reference"] = self.parse_unary()
        return options

    def parse_payload(self) -> ast.PayloadDecl:
        start = self.expect_symbol("{", "返信ブロック")
        payload = ast.PayloadDecl(line=start.line)
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("返信ブロックが閉じていません。", start)
            if self._is_ident("content"):
                self.advance()
                payload.content = self.parse_expression()
            elif self._is_ident("embed"):
                payload.embeds.append(self.parse_embed())
            elif self._is_ident("buttons"):
                payload.buttons.extend(self.parse_buttons())
            elif self._is_ident("select"):
                payload.selects.append(self.parse_select())
            elif self._is_ident("pages"):
                payload.pages.extend(self.parse_pages())
            elif self._is_ident("layout"):
                if payload.layout is not None:
                    raise self.error("layout は1つだけ書けます。", start)
                payload.layout = self.parse_layout()
            elif self._is_ident("poll"):
                if payload.poll is not None:
                    raise self.error("poll は1つだけ書けます。", start)
                payload.poll = self.parse_poll()
            elif self._is_ident("allow_mentions"):
                payload.allow_mentions.extend(self._parse_allow_mentions())
            elif self._is_ident("allow_mention"):
                self.advance()
                payload.allow_targets.append(self.parse_expression())
            elif self._is_ident("reply_to"):
                self.advance()
                if payload.reference is not None:
                    raise self.error("reply_to は1つだけ書けます。", start)
                payload.reference = self.parse_expression()
            elif self._is_ident("attach"):
                self.advance()
                payload.attachments.append(self.parse_expression())
            elif self._is_ident("sticker"):
                self.advance()
                payload.stickers.append(self.parse_expression())
            elif self._is_ident("video") or self._is_ident("gif"):
                kind = str(self.advance().value)
                payload.media_urls.append(
                    (kind, self.parse_expression()))
            elif self._is_ident("clear_attachments"):
                self.advance()
                payload.clear_attachments = True
            elif self._is_ident("timeout"):
                self.advance()
                token = self.peek()
                if token.kind != "NUMBER":
                    raise self.error("timeout の後ろには秒数が必要です。")
                self.advance()
                payload.timeout = float(token.value)
            elif self._is_ident("owner_only"):
                self.advance()
                payload.owner_only = True
            elif self._is_ident("silent"):
                # 💡 silent 行は通知なし送信（引数は取らない）
                self.advance()
                payload.silent = True
            else:
                raise self.error(
                    "返信ブロックには content、embed、buttons、select、"
                    "pages、layout、poll、attach、sticker、video、gif、"
                    "clear_attachments、allow_mentions、allow_mention、"
                    "reply_to、timeout、owner_only、silent だけ"
                    "書けます。")
            self.skip_separators()
        self.advance()
        return payload

    # 📌 投票
    def parse_poll(self) -> ast.PollDecl:
        start = self.advance()  # 💡 poll
        poll = ast.PollDecl(line=start.line)
        self.skip_separators()
        self.expect_symbol("{", "poll")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("poll が閉じていません。", start)
            if self._is_ident("question"):
                self.advance()
                if poll.question is not None:
                    raise self.error("poll の question は1つだけ書けます。", start)
                poll.question = self.parse_expression()
            elif self._is_ident("answer"):
                answer_start = self.advance()
                text = self.parse_expression()
                emoji = None
                if (self._is_ident("emoji")
                        and self.peek().line == answer_start.line):
                    self.advance()
                    emoji = self.parse_expression()
                poll.answers.append((text, emoji, answer_start.line))
            elif self._is_ident("duration_hours"):
                self.advance()
                poll.duration_hours = self.parse_expression()
            elif self._is_ident("duration"):
                self.advance()
                poll.duration_hours = self.parse_expression()
                unit = self.expect_ident("duration の単位")
                if str(unit.value) not in {"hours", "days"}:
                    raise self.error(
                        "poll の duration の単位は hours か days です。", unit)
                if str(unit.value) == "days":
                    poll.duration_hours = ast.Binary(
                        op="*", left=poll.duration_hours,
                        right=ast.Literal(value=24, line=unit.line),
                        line=unit.line)
            elif self._is_ident("multiple"):
                self.advance()
                poll.multiple = True
            else:
                raise self.error(
                    "poll の中には question、answer、duration_hours、"
                    "duration、multiple だけ書けます。")
            self.skip_separators()
        self.advance()
        return poll

    # 📌 Components V2 レイアウト
    def parse_layout(self) -> ast.LayoutDecl:
        start = self.advance()  # 💡 layout
        layout = ast.LayoutDecl(line=start.line)
        self.skip_separators()
        self.expect_symbol("{", "layout")
        layout.items = self._parse_layout_items(start, top=True)
        return layout

    def _parse_layout_items(self, start: Token, *,
                            top: bool = False) -> list[ast.LayoutItem]:
        items: list[ast.LayoutItem] = []
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("layout が閉じていません。", start)
            items.append(self._parse_layout_item())
            self.skip_separators()
        self.advance()
        return items

    def _parse_layout_item(self) -> ast.LayoutItem:
        token = self.peek()
        if self._is_ident("container"):
            start = self.advance()
            item = ast.LayoutItem(kind="container", line=start.line)
            # 💡 container color "#5865F2" spoiler { ... } の形
            while self.peek().kind == "IDENT" and self.peek().value in {
                    "color", "spoiler"} and self.peek().line == start.line:
                key = str(self.advance().value)
                if key == "color":
                    item.options["color"] = self.parse_expression()
                else:
                    item.options["spoiler"] = True
            self.skip_separators()
            self.expect_symbol("{", "container")
            item.children = self._parse_layout_items(start)
            return item
        if self._is_ident("text"):
            start = self.advance()
            return ast.LayoutItem(
                kind="text", line=start.line,
                value=self.parse_expression())
        if self._is_ident("separator"):
            start = self.advance()
            item = ast.LayoutItem(kind="separator", line=start.line)
            while self.peek().kind == "IDENT" and self.peek().value in {
                    "large", "small", "hidden"}:
                key = str(self.advance().value)
                if key == "hidden":
                    item.options["visible"] = False
                else:
                    item.options["spacing"] = key
            return item
        if self._is_ident("section"):
            start = self.advance()
            item = ast.LayoutItem(kind="section", line=start.line)
            self.skip_separators()
            self.expect_symbol("{", "section")
            self.skip_separators()
            while not self._is_symbol("}"):
                if self.peek().kind == "EOF":
                    raise self.error("section が閉じていません。", start)
                if self._is_ident("text"):
                    text_start = self.advance()
                    item.children.append(ast.LayoutItem(
                        kind="text", line=text_start.line,
                        value=self.parse_expression()))
                elif self._is_ident("thumbnail"):
                    thumb_start = self.advance()
                    if item.accessory is not None:
                        raise self.error(
                            "section のアクセサリは1つだけです。", start)
                    thumb = ast.LayoutItem(
                        kind="thumbnail", line=thumb_start.line,
                        value=self.parse_expression())
                    while (self.peek().kind == "IDENT"
                           and self.peek().value in {
                               "description", "spoiler"}
                           and self.peek().line == thumb_start.line):
                        key = str(self.advance().value)
                        if key == "description":
                            thumb.options["description"] = (
                                self.parse_expression())
                        else:
                            thumb.options["spoiler"] = True
                    item.accessory = thumb
                elif self._is_ident("button"):
                    if item.accessory is not None:
                        raise self.error(
                            "section のアクセサリは1つだけです。", start)
                    item.accessory = self._parse_button()
                else:
                    raise self.error(
                        "section の中には text、thumbnail、button だけ"
                        "書けます。")
                self.skip_separators()
            self.advance()
            return item
        if self._is_ident("gallery"):
            start = self.advance()
            item = ast.LayoutItem(kind="gallery", line=start.line)
            self.skip_separators()
            self.expect_symbol("{", "gallery")
            self.skip_separators()
            while not self._is_symbol("}"):
                if self.peek().kind == "EOF":
                    raise self.error("gallery が閉じていません。", start)
                if not self._is_ident("image"):
                    raise self.error("gallery の中には image だけ書けます。")
                image_start = self.advance()
                image = ast.LayoutItem(
                    kind="image", line=image_start.line,
                    value=self.parse_expression())
                while (self.peek().kind == "IDENT"
                       and self.peek().value in {"description", "spoiler"}
                       and self.peek().line == image_start.line):
                    key = str(self.advance().value)
                    if key == "description":
                        image.options["description"] = (
                            self.parse_expression())
                    else:
                        image.options["spoiler"] = True
                item.children.append(image)
                self.skip_separators()
            self.advance()
            return item
        if self._is_ident("action_row"):
            start = self.advance()
            item = ast.LayoutItem(kind="action_row", line=start.line)
            self.skip_separators()
            self.expect_symbol("{", "action_row")
            self.skip_separators()
            while not self._is_symbol("}"):
                if self.peek().kind == "EOF":
                    raise self.error("action_row が閉じていません。", start)
                if self._is_ident("buttons"):
                    item.buttons.extend(self.parse_buttons())
                elif self._is_ident("button"):
                    item.buttons.append(self._parse_button())
                elif self._is_ident("select"):
                    item.selects.append(self.parse_select())
                else:
                    raise self.error(
                        "action_row の中には buttons、button、select "
                        "だけ書けます。")
                self.skip_separators()
            self.advance()
            return item
        raise self.error(
            "layout の中には container、text、separator、section、"
            "gallery、action_row だけ書けます。", token)

    def parse_embed(self) -> ast.EmbedDecl:
        start = self.advance()  # 💡 embed
        embed = ast.EmbedDecl(line=start.line)
        self.skip_separators()
        self.expect_symbol("{", "embed")
        self.skip_separators()
        keys = {"title", "description", "color", "url", "footer",
                "thumbnail", "image", "author", "timestamp"}
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("embed が閉じていません。", start)
            if self._is_ident("field"):
                field_start = self.advance()
                name = self.parse_expression()
                value = self.parse_expression()
                inline = False
                if self._is_ident("inline"):
                    self.advance()
                    inline = True
                embed.fields.append(ast.EmbedField(
                    name=name, value=value, line=field_start.line,
                    inline=inline))
            elif self.peek().kind == "IDENT" and self.peek().value in keys:
                key_token = self.advance()
                key = str(key_token.value)
                if key == "timestamp" and self._is_ident("now"):
                    self.advance()
                    embed.items.append(
                        (key, ast.Literal(value="now", line=key_token.line),
                         key_token.line))
                    self.skip_separators()
                    continue
                embed.items.append((key, self.parse_expression(),
                                    key_token.line))
                # 💡 author / footer の同じ行の修飾（url / icon）
                if key in {"author", "footer"}:
                    while (self.peek().kind == "IDENT"
                           and self.peek().value in {"url", "icon"}
                           and self.peek().line == key_token.line):
                        mod = str(self.advance().value)
                        if key == "footer" and mod == "url":
                            raise self.error(
                                "footer に url は書けません。", key_token)
                        embed.items.append((
                            f"{key}_{mod}", self.parse_expression(),
                            key_token.line))
            else:
                raise self.error(
                    "embed の中には title、description、color、url、"
                    "footer、thumbnail、image、author、timestamp、"
                    "field だけ書けます。")
            self.skip_separators()
        self.advance()
        return embed

    def _parse_button(self) -> ast.ButtonDecl:
        button_start = self.advance()  # 💡 button
        name = self.expect_new_name("ボタンID")
        button = ast.ButtonDecl(id=str(name.value),
                                label=self.parse_expression(),
                                line=button_start.line)
        # 💡 同じ行の修飾を読み取る
        while self.peek().kind == "IDENT" and self.peek().value in {
                "style", "url", "emoji", "disabled", "persistent"}:
            key = str(self.advance().value)
            if key == "style":
                button.style = str(self.expect_ident("style").value)
            elif key == "url":
                button.url = self.parse_expression()
            elif key == "emoji":
                button.emoji = self.parse_expression()
            elif key == "disabled":
                button.disabled = True
            elif key == "persistent":
                button.persistent = True
        return button

    def parse_buttons(self) -> list[ast.ButtonDecl]:
        start = self.advance()  # 💡 buttons
        self.skip_separators()
        self.expect_symbol("{", "buttons")
        buttons: list[ast.ButtonDecl] = []
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("buttons が閉じていません。", start)
            if not self._is_ident("button"):
                raise self.error("buttons の中には button だけ書けます。")
            buttons.append(self._parse_button())
            self.skip_separators()
        self.advance()
        return buttons

    def _parse_select_option(self) -> ast.SelectOptionDecl:
        option_start = self.advance()  # 💡 option
        value = self.parse_expression()
        label = self.parse_expression()
        description = None
        emoji = None
        default = False
        # 💡 説明は同じ行の文字列、emoji / default は修飾として読む
        if self.peek().kind == "STRING":
            description = self.parse_expression()
        while self.peek().kind == "IDENT" and self.peek().value in {
                "emoji", "default"}:
            key = str(self.advance().value)
            if key == "emoji":
                emoji = self.parse_expression()
            else:
                default = True
        return ast.SelectOptionDecl(
            value=value, label=label, line=option_start.line,
            description=description, emoji=emoji, default=default)

    def parse_select(self) -> ast.SelectDecl:
        start = self.advance()  # 💡 select
        kind = "string"
        # 💡 select user ID "placeholder" の形。従来形と区別するため
        # placeholder は文字列で書く
        if (self.peek().kind == "IDENT"
                and self.peek().value in {
                    "user", "role", "channel", "mentionable"}
                and self._peek_at(1).kind == "IDENT"
                and self._peek_at(1).value not in RESERVED
                and self._peek_at(2).kind == "STRING"):
            kind = str(self.advance().value)
        name = self.expect_new_name("選択メニューID")
        select = ast.SelectDecl(id=str(name.value),
                                placeholder=self.parse_expression(),
                                line=start.line, kind=kind)
        self.skip_separators()
        self.expect_symbol("{", "select")
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("select が閉じていません。", start)
            if self._is_ident("option"):
                select.options.append(self._parse_select_option())
            elif self._is_ident("channel_types"):
                self.advance()
                select.channel_types = self._parse_ident_list(
                    "チャンネルの種類")
            elif self._is_ident("default"):
                self.advance()
                select.default = self.parse_expression()
            elif self._is_ident("min_values") or self._is_ident("max_values"):
                key = str(self.advance().value)
                token = self.peek()
                if (token.kind != "NUMBER"
                        or not float(token.value).is_integer()):
                    raise self.error(f"{key} の後ろには整数が必要です。")
                self.advance()
                setattr(select, key, int(token.value))
            elif self._is_ident("persistent"):
                self.advance()
                select.persistent = True
            elif self._is_ident("disabled"):
                self.advance()
                select.disabled = True
            else:
                raise self.error(
                    "select の中には option、channel_types、default、"
                    "min_values、max_values、persistent、disabled "
                    "だけ書けます。")
            self.skip_separators()
        self.advance()
        return select

    def parse_pages(self) -> list[ast.PageDecl]:
        start = self.advance()  # 💡 pages
        self.skip_separators()
        self.expect_symbol("{", "pages")
        pages: list[ast.PageDecl] = []
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("pages が閉じていません。", start)
            if not self._is_ident("page"):
                raise self.error("pages の中には page だけ書けます。")
            page_start = self.advance()
            page = ast.PageDecl(line=page_start.line)
            self.skip_separators()
            self.expect_symbol("{", "page")
            self.skip_separators()
            while not self._is_symbol("}"):
                if self._is_ident("content"):
                    self.advance()
                    page.content = self.parse_expression()
                elif self._is_ident("embed"):
                    page.embeds.append(self.parse_embed())
                else:
                    raise self.error("page の中には content と embed だけ書けます。")
                self.skip_separators()
            self.advance()
            pages.append(page)
            self.skip_separators()
        self.advance()
        return pages

    def parse_block(self) -> list[object]:
        self.skip_separators()
        self.expect_symbol("{", "ブロック")
        body: list[object] = []
        self.skip_separators()
        while not self._is_symbol("}"):
            if self.peek().kind == "EOF":
                raise self.error("ブロックが閉じていません。")
            body.append(self.parse_statement())
            self.skip_separators()
        self.advance()  # 💡 }
        return body

    # 📌 文
    def parse_statement(self) -> object:
        token = self.peek()
        # 💡 予約語のオプション名への代入（例: title = "..."）。
        # 後ろが代入記号なら文ではなく代入として読む
        if (token.kind == "IDENT"
                and token.value not in OPERATOR_WORDS
                and self._peek_at(1).kind == "SYMBOL"
                and self._peek_at(1).value in {"=", "+=", "-="}):
            self.advance()
            op = str(self.advance().value)
            return ast.Assign(
                target=ast.Var(name=str(token.value), line=token.line),
                value=self.parse_expression(),
                line=token.line, op=op)
        if self._is_ident("let"):
            self.advance()
            name = self.expect_new_name("変数名")
            self.expect_symbol("=", "let 文")
            value = self.parse_expression()
            return ast.Let(name=str(name.value), value=value, line=token.line)
        if self._is_ident("if"):
            self.advance()
            condition = self.parse_expression()
            then_body = self.parse_block()
            else_body: list[object] = []
            # 💡 else は次の行に書いてもよい
            saved = self.pos
            self.skip_separators()
            if self._is_ident("else"):
                self.advance()
                else_body = self.parse_block()
            else:
                self.pos = saved
            return ast.If(
                condition=condition,
                then_body=then_body,
                else_body=else_body,
                line=token.line,
            )
        if self._is_ident("reply") or self._is_ident("followup"):
            kind = str(self.advance().value)
            ephemeral = False
            if self._is_ident("ephemeral"):
                self.advance()
                ephemeral = True
            cls = ast.Reply if kind == "reply" else ast.Followup
            if self._is_symbol("{"):
                return cls(value=None, ephemeral=ephemeral,
                           line=token.line,
                           payload=self.parse_payload())
            value = self.parse_expression()
            return cls(value=value, ephemeral=ephemeral, line=token.line,
                       options=self._parse_trailing_options())
        if self._is_ident("defer"):
            self.advance()
            ephemeral = False
            thinking = False
            while self.peek().kind == "IDENT" and self.peek().value in {
                    "ephemeral", "thinking"}:
                key = str(self.advance().value)
                if key == "ephemeral":
                    ephemeral = True
                else:
                    thinking = True
            return ast.Defer(line=token.line, ephemeral=ephemeral,
                             thinking=thinking)
        if self._is_ident("send"):
            self.advance()
            channel = self.parse_expression()
            if self._is_symbol("{"):
                return ast.Send(channel=channel, value=None, line=token.line,
                                payload=self.parse_payload())
            value = self.parse_expression()
            return ast.Send(channel=channel, value=value, line=token.line,
                            options=self._parse_trailing_options())
        if self._is_ident("update"):
            self.advance()
            if self._is_symbol("{"):
                return ast.Update(value=None, line=token.line,
                                  payload=self.parse_payload())
            value = self.parse_expression()
            return ast.Update(value=value, line=token.line,
                              options=self._parse_trailing_options())
        if self._is_ident("edit_message"):
            self.advance()
            target = self.parse_expression()
            if self._is_symbol("{"):
                return ast.EditMessage(
                    target=target, value=None, line=token.line,
                    payload=self.parse_payload())
            value = self.parse_expression()
            return ast.EditMessage(
                target=target, value=value, line=token.line,
                options=self._parse_trailing_options())
        if self._is_ident("typing") and not (
                self._peek_at(1).kind == "SYMBOL"
                and self._peek_at(1).value in {"=", "+=", "-=", "(", "."}):
            self.advance()
            if self.peek().kind in {"NEWLINE", "EOF"} or self._is_symbol(
                    "}") or self._is_symbol(";"):
                return ast.Typing(line=token.line)
            return ast.Typing(line=token.line,
                              channel=self.parse_expression())
        if self._is_ident("purge_messages"):
            self.advance()
            # 💡 修飾語と衝突しないよう対象は単独の式として読む
            channel = self.parse_unary()
            options: dict[str, object] = {}
            while self.peek().kind == "IDENT" and self.peek().value in {
                    "limit", "from", "contains", "reason", "before",
                    "after"}:
                key = str(self.advance().value)
                if key in options:
                    raise self.error(f"{key} が重なっています。", token)
                if key in {"contains", "reason"}:
                    options[key] = self.parse_additive()
                else:
                    options[key] = self.parse_unary()
            return ast.PurgeMessages(
                channel=channel, line=token.line, options=options)
        if self._is_ident("show_modal"):
            self.advance()
            name = self.expect_new_name("モーダルID")
            defaults = None
            if self._is_ident("with"):
                self.advance()
                defaults = self.parse_expression()
            return ast.ShowModal(modal_id=str(name.value), line=token.line,
                                 defaults=defaults)
        if self._is_ident("disable"):
            self.advance()
            if not (self._is_ident("buttons") or self._is_ident("components")):
                raise self.error("disable の後ろには buttons が必要です。")
            self.advance()
            return ast.DisableComponents(line=token.line)
        if self._is_ident("reset"):
            self.advance()
            target = self.parse_expression()
            if not isinstance(target, ast.Property):
                raise self.error(
                    "reset の後ろには store の項目"
                    "（例: reset member_store.points）が必要です。", token)
            return ast.Reset(target=target, line=token.line)
        # 💡 代入（変数 / storeの項目 / 辞書・リストの要素、+= と -= も可）
        if token.kind == "IDENT" and (
                token.value not in RESERVED
                or token.value in {
                    "guild_store", "member_store", "global_store"}):
            saved = self.pos
            target = self.parse_postfix()
            if (isinstance(target, (ast.Var, ast.Property, ast.Index))
                    and self.peek().kind == "SYMBOL"
                    and self.peek().value in {"=", "+=", "-="}):
                op = str(self.advance().value)
                return ast.Assign(
                    target=target, value=self.parse_expression(),
                    line=token.line, op=op)
            self.pos = saved
        if token.kind == "IDENT" and token.value in {
                "kick", "ban", "unban", "timeout", "remove_timeout",
                "add_role", "remove_role", "delete_role", "delete_channel",
                "rename_channel", "set_topic", "pin", "unpin",
                "delete_message", "end_poll", "add_reaction",
                "remove_reaction",
                "clear_reactions", "send_dm",
                "join_voice", "leave_voice", "play", "speak",
                "pause_playback", "resume_playback", "stop_playback",
                "set_nickname", "clear_nickname", "edit_role",
                "rename_role", "set_role_color", "set_role_position",
                "edit_channel", "set_slowmode", "set_nsfw",
                "set_channel_category", "set_channel_position",
                "set_channel_overwrite", "clear_channel_overwrite",
                "delete_invite", "delete_webhook", "edit_webhook",
                "send_webhook", "set_presence",
                "join_thread", "leave_thread", "add_thread_member",
                "remove_thread_member", "archive_thread",
                "unarchive_thread", "lock_thread", "unlock_thread",
                "edit_thread", "delete_thread", "add_thread_tags",
                "remove_thread_tags", "set_thread_tags",
                "crosspost", "publish_message",
                "edit_stage", "end_stage", "invite_speaker",
                "move_to_audience",
                "edit_scheduled_event", "delete_scheduled_event",
                "start_scheduled_event", "end_scheduled_event",
                "cancel_scheduled_event",
                "edit_automod_rule", "delete_automod_rule",
                "edit_guild", "edit_emoji", "delete_emoji",
                "edit_forum_tag", "delete_forum_tag",
                "edit_sticker", "delete_sticker",
                "edit_soundboard_sound", "delete_soundboard_sound",
                "play_soundboard_sound", "send_soundboard_sound",
                "mute_member", "unmute_member", "deafen_member",
                "undeafen_member", "move_member", "disconnect_member",
                "remove_user_reaction", "clear_reaction",
                "edit_channel_overwrite", "sync_channel_permissions",
                "lock_channel", "unlock_channel", "send_sticker",
                "start_recording", "stop_recording",
                "start_video", "stop_video",
                "leave_guild"}:
            return self.parse_action_statement()
        if self._is_ident("return"):
            self.advance()
            if self.peek().kind in {"NEWLINE", "EOF"} or self._is_symbol(
                    "}") or self._is_symbol(";"):
                return ast.Return(value=None, line=token.line)
            return ast.Return(
                value=self.parse_expression(), line=token.line)
        if self._is_ident("break"):
            self.advance()
            return ast.Break(line=token.line)
        if self._is_ident("continue"):
            self.advance()
            return ast.Continue(line=token.line)
        if self._is_ident("for"):
            self.advance()
            name = self.expect_new_name("繰り返しの変数名")
            value_name = None
            if self._is_symbol(","):
                self.advance()
                value_name = str(
                    self.expect_new_name("繰り返しの変数名").value)
            if not self._is_ident("in"):
                raise self.error("for の変数の後ろには in が必要です。")
            self.advance()
            iterable = self.parse_expression()
            body = self.parse_block()
            return ast.For(name=str(name.value), iterable=iterable,
                           body=body, line=token.line,
                           value_name=value_name)
        if self._is_ident("while"):
            self.advance()
            condition = self.parse_expression()
            body = self.parse_block()
            return ast.While(condition=condition, body=body,
                             line=token.line)
        if self._is_ident("try"):
            self.advance()
            body = self.parse_block()
            catch_name = None
            catch_body: list[object] = []
            finally_body: list[object] = []
            has_catch = False
            # 💡 catch / finally は次の行に書いてもよい
            saved = self.pos
            self.skip_separators()
            if self._is_ident("catch"):
                self.advance()
                has_catch = True
                if self.peek().kind == "IDENT":
                    catch_name = str(
                        self.expect_new_name("catch の変数名").value)
                catch_body = self.parse_block()
                saved = self.pos
                self.skip_separators()
            if self._is_ident("finally"):
                self.advance()
                finally_body = self.parse_block()
            else:
                self.pos = saved
            if not has_catch and not finally_body:
                raise self.error(
                    "try の後ろには catch か finally が必要です。",
                    token)
            return ast.Try(body=body, line=token.line,
                           catch_name=catch_name,
                           catch_body=catch_body,
                           finally_body=finally_body,
                           has_catch=has_catch)
        if self._is_ident("throw"):
            self.advance()
            return ast.Throw(value=self.parse_expression(),
                             line=token.line)
        if self._is_ident("remind"):
            return self._parse_remind(token)
        if self._is_ident("log"):
            self.advance()
            level = "info"
            # 💡 log warn "文章" の形。log warn だけなら変数 warn
            if (self.peek().kind == "IDENT"
                    and self.peek().value in {
                        "debug", "info", "warn", "warning", "error"}
                    and self._peek_at(1).kind not in {
                        "NEWLINE", "EOF"}
                    and not (self._peek_at(1).kind == "SYMBOL"
                             and self._peek_at(1).value in {
                                 "}", ";", "=", "+=", "-=", "(",
                                 ".", "[", "+", "-", "*", "/", "%",
                                 "==", "!=", "<", "<=", ">", ">="})):
                level = str(self.advance().value)
                if level == "warning":
                    level = "warn"
            value = self.parse_expression()
            return ast.Log(value=value, line=token.line, level=level)
        if self._is_ident("stop"):
            self.advance()
            return ast.Stop(line=token.line)
        # 💡 関数や組み込みの呼び出しを文として書ける
        if token.kind == "IDENT" and token.value not in RESERVED:
            expr = self.parse_postfix()
            if isinstance(expr, ast.Call):
                return ast.ExprStmt(value=expr, line=token.line)
            raise self.error(
                "文として書けるのは呼び出しだけです"
                "（例: do_thing()）。"
                + suggestion_suffix(
                    str(token.value), STATEMENT_NAMES),
                token)
        suggestion = ""
        if token.kind == "IDENT":
            suggestion = suggestion_suffix(
                str(token.value), STATEMENT_NAMES)
        raise self.error(
            "文の先頭では let、if、reply、followup、defer、send、"
            "update、edit_message、typing、purge_messages、show_modal、"
            "disable、log、stop、reset、return、for、while、try、"
            "throw、remind、管理操作、音声操作、呼び出し、または"
            "代入が必要です。" + suggestion,
            token,
        )

    # 📌 リマインダー予約の文
    def _parse_remind(self, start: Token) -> object:
        # 💡 remind 名前(引数) in 10 minutes / at "日時"
        self.advance()  # 💡 remind
        name = self.expect_new_name("reminder 名")
        args: list[object] = []
        if self._is_symbol("("):
            self.advance()
            self.skip_separators()
            if not self._is_symbol(")"):
                while True:
                    args.append(self.parse_expression())
                    self.skip_separators()
                    if self._is_symbol(","):
                        self.advance()
                        self.skip_separators()
                        continue
                    break
            self.expect_symbol(")", "remind の引数")
        if self._is_ident("at"):
            self.advance()
            return ast.Remind(name=str(name.value), args=args,
                              line=start.line,
                              at_text=self.parse_unary())
        if self._is_ident("in") or self._is_ident("after"):
            self.advance()
            amount = self.parse_unary()
            unit = self.expect_ident("remind の単位")
            factors = {"seconds": 1, "second": 1, "minutes": 60,
                       "minute": 60, "hours": 3600, "hour": 3600,
                       "days": 86400, "day": 86400}
            if str(unit.value) not in factors:
                raise self.error(
                    "remind の単位は seconds、minutes、hours、days の"
                    "どれかです。"
                    + suggestion_suffix(str(unit.value), factors),
                    unit)
            delay = ast.Binary(
                op="*", left=amount,
                right=ast.Literal(value=factors[str(unit.value)],
                                  line=unit.line),
                line=start.line)
            return ast.Remind(name=str(name.value), args=args,
                              line=start.line, delay_seconds=delay)
        raise self.error(
            "remind の後ろには in 数値 単位 か at 日時が必要です"
            "（例: remind water in 10 minutes）。", start)

    # 📌 サーバー管理の文
    def parse_action_statement(self) -> object:
        start = self.advance()
        kind = str(start.value)
        args: list[object] = []
        options: dict[str, object] = {}
        payload = None
        if kind == "set_presence":
            # 💡 set_presence online playing "ゲーム" の形。
            # 文章は式でも書けるよう、ここだけ式として読む
            status = str(self.expect_ident("プレゼンスの状態").value)
            args.append(ast.Literal(value=status, line=start.line))
            token = self.peek()
            if token.kind == "IDENT" and token.value in {
                    "playing", "streaming", "listening", "watching",
                    "competing", "custom", "none"}:
                activity = str(self.advance().value)
                args.append(ast.Literal(value=activity, line=start.line))
                if activity != "none":
                    args.append(self.parse_additive())
                    if self._is_ident("url"):
                        self.advance()
                        options["url"] = self.parse_additive()
            return ast.ActionStmt(kind=kind, args=args, line=start.line,
                                  options=options)
        # 💡 操作ごとの必須引数
        arity = {
            "kick": 1, "ban": 1, "unban": 1, "timeout": 1,
            "remove_timeout": 1, "add_role": 2, "remove_role": 2,
            "delete_role": 1, "delete_channel": 1, "rename_channel": 2,
            "set_topic": 2, "pin": 1, "unpin": 1, "delete_message": 1,
            "end_poll": 1,
            "add_reaction": 2, "remove_reaction": 2,
            "clear_reactions": 1, "send_dm": 1,
            "join_voice": 1, "leave_voice": 0, "play": 1, "speak": 1,
            "pause_playback": 0, "resume_playback": 0,
            "stop_playback": 0,
            "set_nickname": 2, "clear_nickname": 1,
            "edit_role": 1, "rename_role": 2, "set_role_color": 2,
            "set_role_position": 2,
            "edit_channel": 1, "set_slowmode": 2, "set_nsfw": 2,
            "set_channel_category": 2, "set_channel_position": 2,
            "set_channel_overwrite": 2, "clear_channel_overwrite": 2,
            "delete_invite": 1, "delete_webhook": 1, "edit_webhook": 1,
            "send_webhook": 1,
            "join_thread": 1, "leave_thread": 1,
            "add_thread_member": 2, "remove_thread_member": 2,
            "archive_thread": 1, "unarchive_thread": 1,
            "lock_thread": 1, "unlock_thread": 1,
            "edit_thread": 1, "delete_thread": 1,
            "add_thread_tags": 2, "remove_thread_tags": 2,
            "set_thread_tags": 2,
            "crosspost": 1, "publish_message": 1,
            "edit_stage": 1, "end_stage": 1,
            "invite_speaker": 1, "move_to_audience": 1,
            "edit_scheduled_event": 1, "delete_scheduled_event": 1,
            "start_scheduled_event": 1, "end_scheduled_event": 1,
            "cancel_scheduled_event": 1,
            "edit_automod_rule": 1, "delete_automod_rule": 1,
            "edit_guild": 1, "edit_emoji": 1, "delete_emoji": 1,
            "edit_forum_tag": 1, "delete_forum_tag": 1,
            "edit_sticker": 1, "delete_sticker": 1,
            "edit_soundboard_sound": 1,
            "delete_soundboard_sound": 1,
            "play_soundboard_sound": 2,
            "send_soundboard_sound": 2,
            "mute_member": 1, "unmute_member": 1,
            "deafen_member": 1, "undeafen_member": 1,
            "move_member": 2, "disconnect_member": 1,
            "remove_user_reaction": 3, "clear_reaction": 2,
            "edit_channel_overwrite": 2,
            "sync_channel_permissions": 1,
            "lock_channel": 1, "unlock_channel": 1,
            "send_sticker": 2,
            "start_recording": 0, "stop_recording": 0,
            "start_video": 1, "stop_video": 0,
            "leave_guild": 1,
        }[kind]
        # 💡 修飾語と衝突しないよう、対象は単独の式として読む操作
        unary_first = kind in {
            "edit_role", "edit_channel", "edit_webhook",
            "set_channel_overwrite", "clear_channel_overwrite",
            "edit_thread", "edit_stage", "edit_scheduled_event",
            "edit_automod_rule", "edit_guild", "edit_emoji",
            "edit_sticker", "edit_soundboard_sound",
            "edit_forum_tag",
            "add_thread_member", "remove_thread_member",
            "add_thread_tags", "remove_thread_tags",
            "set_thread_tags", "play_soundboard_sound",
            "send_soundboard_sound", "edit_channel_overwrite",
            "send_sticker", "move_member"}
        for index in range(arity):
            if kind in {"add_thread_tags", "remove_thread_tags",
                        "set_thread_tags"} and index == 0:
                # 💡 後ろのリストを添字と読み違えないよう対象だけ読む
                target = self.parse_primary()
                while self._is_symbol("."):
                    dot = self.advance()
                    prop = self.expect_ident("プロパティ名")
                    target = ast.Property(
                        target=target, name=str(prop.value),
                        line=dot.line)
                args.append(target)
            elif unary_first and index < 2:
                args.append(self.parse_unary())
            else:
                args.append(self.parse_expression())
        if kind in {"send_dm", "send_webhook"} and self._is_symbol("{"):
            payload = self.parse_payload()
        elif kind in {"send_dm", "send_webhook"}:
            args.append(self.parse_expression())
            options.update(self._parse_trailing_options())
        # 💡 同じ文の修飾（reason / delete_days / minutes など）
        modifiers = {
            "reason", "delete_days", "minutes", "hours", "days",
            "volume", "rate", "speaker", "loop", "delay",
            "name", "color", "position", "hoist", "mentionable",
            "permissions", "category", "topic", "slowmode", "nsfw",
            "allow", "deny", "username", "avatar_url",
            "archived", "locked", "invitable", "pinned",
            "auto_archive_minutes", "tags",
            "description", "location", "channel", "start_at",
            "end_at", "entity_type", "privacy",
            "enabled", "keywords", "regex_patterns", "presets",
            "allow_list", "mention_limit", "mention_raid_protection",
            "actions", "alert_channel", "timeout_minutes",
            "custom_message", "exempt_roles", "exempt_channels",
            "event_type", "trigger_type",
            "icon", "banner", "afk_channel", "afk_timeout",
            "system_channel", "rules_channel",
            "public_updates_channel", "preferred_locale",
            "verification_level", "default_notifications",
            "explicit_content_filter", "premium_progress_bar",
            "clear_icon", "clear_banner",
            "image", "clear_image", "splash", "discovery_splash",
            "clear_splash", "clear_discovery_splash",
            "system_channel_flags", "default_sort_order",
            "default_layout", "require_tag",
            "default_thread_slowmode", "default_reaction_emoji",
            "moderated",
            "roles", "emoji", "volume",
            "listen", "consent_notice", "notice_channel",
            "max_seconds", "language", "transcribe",
            "keep_recording", "neutral",
            # 💡 send_webhook の username 等の後ろでも silent を書ける
            "silent",
        }
        while self.peek().kind == "IDENT" and self.peek().value in modifiers:
            key_token = self.advance()
            key = str(key_token.value)
            if key in options:
                raise self.error(f"{key} が重なっています。", start)
            if key == "silent":
                # 💡 silent は式ではなく真偽値の旗として保持する
                options[key] = True
            elif key in {"loop", "clear_icon", "clear_banner",
                       "clear_image", "clear_splash",
                       "clear_discovery_splash",
                       "listen", "transcribe", "keep_recording"}:
                # 💡 値なしの旗
                options[key] = ast.Literal(value=True, line=key_token.line)
            elif key in {"permissions", "allow", "deny", "neutral"}:
                options[key] = self._parse_permission_list(key_token)
            elif key in {"category", "position", "slowmode", "hoist",
                         "mentionable", "nsfw", "archived", "locked",
                         "invitable", "pinned", "auto_archive_minutes",
                         "tags", "channel", "enabled", "keywords",
                         "regex_patterns", "presets", "allow_list",
                         "mention_limit", "mention_raid_protection",
                         "actions", "alert_channel", "timeout_minutes",
                         "exempt_roles", "exempt_channels",
                         "afk_channel", "afk_timeout", "system_channel",
                         "rules_channel", "public_updates_channel",
                         "premium_progress_bar", "roles", "volume",
                         "notice_channel", "max_seconds",
                         "system_channel_flags", "require_tag",
                         "default_thread_slowmode", "moderated"}:
                options[key] = self.parse_unary()
            else:
                options[key] = self.parse_additive()
        # 💡 別名の操作は edit 系へそろえる
        aliases = {
            "clear_nickname": ("set_nickname", None),
            "rename_role": ("edit_role", "name"),
            "set_role_color": ("edit_role", "color"),
            "set_role_position": ("edit_role", "position"),
            "set_slowmode": ("edit_channel", "slowmode"),
            "set_nsfw": ("edit_channel", "nsfw"),
            "set_channel_category": ("edit_channel", "category"),
            "set_channel_position": ("edit_channel", "position"),
            "publish_message": ("crosspost", None),
            "send_soundboard_sound": ("play_soundboard_sound", None),
        }
        if kind in aliases:
            target_kind, option_key = aliases[kind]
            if option_key is None:
                if kind == "clear_nickname":
                    args.append(ast.Literal(value="", line=start.line))
            else:
                if option_key in options:
                    raise self.error(
                        f"{option_key} が重なっています。", start)
                options[option_key] = args.pop()
            kind = target_kind
        return ast.ActionStmt(kind=kind, args=args, line=start.line,
                              options=options, payload=payload)

    def _parse_permission_list(self, start: Token) -> object:
        # 💡 permissions manage_messages, kick_members の形。
        # リスト式（変数など）も受け付ける
        if self._is_symbol("["):
            return self.parse_unary()
        names = self._parse_ident_list("権限名")
        return ast.ListLiteral(
            items=[ast.Literal(value=name, line=start.line)
                   for name in names],
            line=start.line)

    # 📌 式
    def parse_expression(self) -> object:
        return self.parse_or()

    def parse_or(self) -> object:
        left = self.parse_and()
        while self._is_ident("or"):
            op = self.advance()
            right = self.parse_and()
            left = ast.Binary(op="or", left=left, right=right, line=op.line)
        return left

    def parse_and(self) -> object:
        left = self.parse_comparison()
        while self._is_ident("and"):
            op = self.advance()
            right = self.parse_comparison()
            left = ast.Binary(op="and", left=left, right=right, line=op.line)
        return left

    def parse_comparison(self) -> object:
        left = self.parse_additive()
        while True:
            token = self.peek()
            if token.kind == "SYMBOL" and token.value in {
                "==",
                "!=",
                "<",
                "<=",
                ">",
                ">=",
            }:
                self.advance()
                right = self.parse_additive()
                left = ast.Binary(
                    op=str(token.value), left=left, right=right,
                    line=token.line
                )
            elif self._is_ident("exists"):
                op_token = self.advance()
                left = ast.Unary(op="exists", operand=left,
                                 line=op_token.line)
            elif self._is_ident("contains"):
                self.advance()
                right = self.parse_additive()
                left = ast.Binary(
                    op="contains", left=left, right=right,
                    line=token.line)
            else:
                return left

    def parse_additive(self) -> object:
        left = self.parse_multiplicative()
        while self._is_symbol("+") or self._is_symbol("-"):
            op = self.advance()
            right = self.parse_multiplicative()
            left = ast.Binary(
                op=str(op.value), left=left, right=right,
                line=op.line)
        return left

    def parse_multiplicative(self) -> object:
        left = self.parse_unary()
        while (self._is_symbol("*") or self._is_symbol("/")
               or self._is_symbol("%")):
            op = self.advance()
            right = self.parse_unary()
            left = ast.Binary(
                op=str(op.value), left=left, right=right,
                line=op.line)
        return left

    def parse_unary(self) -> object:
        token = self.peek()
        if self._is_ident("not"):
            self.advance()
            return ast.Unary(
                op="not", operand=self.parse_unary(),
                line=token.line)
        if self._is_symbol("-"):
            self.advance()
            return ast.Unary(
                op="-", operand=self.parse_unary(),
                line=token.line)
        return self.parse_postfix()

    def parse_postfix(self) -> object:
        expr = self.parse_primary()
        while True:
            if self._is_symbol("."):
                dot = self.advance()
                name = self.expect_ident("プロパティ名")
                expr = ast.Property(
                    target=expr, name=str(name.value), line=dot.line)
            elif self._is_symbol("["):
                bracket = self.advance()
                self.skip_separators()
                index = self.parse_expression()
                self.skip_separators()
                self.expect_symbol("]", "添字")
                expr = ast.Index(
                    target=expr, index=index, line=bracket.line)
            elif self._is_symbol("("):
                paren = self.advance()
                args: list[object] = []
                self.skip_separators()
                if not self._is_symbol(")"):
                    while True:
                        args.append(self.parse_expression())
                        self.skip_separators()
                        if self._is_symbol(","):
                            self.advance()
                            self.skip_separators()
                            continue
                        break
                self.expect_symbol(")", "呼び出し")
                expr = ast.Call(func=expr, args=args, line=paren.line)
            else:
                return expr

    def parse_primary(self) -> object:
        token = self.peek()
        if token.kind == "NUMBER":
            self.advance()
            return ast.Literal(value=token.value, line=token.line)
        if token.kind == "STRING":
            self.advance()
            return self._string_template(token)
        if self._is_symbol("("):
            self.advance()
            expr = self.parse_expression()
            self.expect_symbol(")", "括弧")
            return expr
        if self._is_symbol("["):
            start = self.advance()
            items: list[object] = []
            self.skip_separators()
            if not self._is_symbol("]"):
                while True:
                    items.append(self.parse_expression())
                    self.skip_separators()
                    if self._is_symbol(","):
                        self.advance()
                        self.skip_separators()
                        if self._is_symbol("]"):
                            break
                        continue
                    break
            self.expect_symbol("]", "リスト")
            return ast.ListLiteral(items=items, line=start.line)
        if self._is_symbol("{"):
            start = self.advance()
            record_items: list[tuple[str, object]] = []
            self.skip_separators()
            if not self._is_symbol("}"):
                while True:
                    key_token = self.peek()
                    if key_token.kind == "IDENT":
                        key = str(key_token.value)
                        self.advance()
                    elif key_token.kind == "STRING":
                        key = self._plain_string(key_token)
                        self.advance()
                    else:
                        raise self.error(
                            "レコードのキーには名前が必要です。", key_token)
                    self.expect_symbol(":", "レコード")
                    record_items.append((key, self.parse_expression()))
                    self.skip_separators()
                    if self._is_symbol(","):
                        self.advance()
                        self.skip_separators()
                        if self._is_symbol("}"):
                            break
                        continue
                    break
            self.expect_symbol("}", "レコード")
            return ast.RecordLiteral(items=record_items, line=start.line)
        if token.kind == "IDENT" and token.value in {
                "send", "reply", "followup"}:
            # 💡 送信の戻り値（送信したメッセージ）を式として受け取る
            # （例: let sent = send channel "本文"）。
            # 文の先頭では従来どおり文として読む
            return self._parse_send_expression()
        if token.kind == "IDENT":
            if token.value == "true":
                self.advance()
                return ast.Literal(value=True, line=token.line)
            if token.value == "false":
                self.advance()
                return ast.Literal(value=False, line=token.line)
            if token.value == "none":
                self.advance()
                return ast.Literal(value=None, line=token.line)
            # 💡 式の中では、演算子・固定値以外の予約語も名前として
            # 読む（予約語のオプション名を {title} のように参照する
            # ため）。定義されていない名前は検査で日本語エラーになる
            if token.value in OPERATOR_WORDS:
                raise self.error(
                    f"{token.value} は演算子・固定値のため"
                    "ここでは使えません。", token)
            self.advance()
            return ast.Var(name=str(token.value), line=token.line)
        raise self.error("値が必要です。", token)

    def _parse_send_expression(self) -> object:
        """send / reply / followup を式として読む。"""
        token = self.advance()
        kind = str(token.value)
        if kind == "send":
            channel = self.parse_expression()
            if self._is_symbol("{"):
                return ast.Send(channel=channel, value=None,
                                line=token.line,
                                payload=self.parse_payload())
            value = self.parse_expression()
            return ast.Send(channel=channel, value=value,
                            line=token.line,
                            options=self._parse_trailing_options())
        ephemeral = False
        if self._is_ident("ephemeral"):
            self.advance()
            ephemeral = True
        cls = ast.Reply if kind == "reply" else ast.Followup
        if self._is_symbol("{"):
            return cls(value=None, ephemeral=ephemeral,
                       line=token.line, payload=self.parse_payload())
        value = self.parse_expression()
        return cls(value=value, ephemeral=ephemeral, line=token.line,
                   options=self._parse_trailing_options())

    # 📌 文字列補間
    def _plain_string(self, token: Token) -> str:
        text = str(token.value)
        if "{" in text.replace("\x00{", ""):
            raise self.error("ここでは文字列補間を使えません。", token)
        return text.replace("\x00{", "{").replace("\x00}", "}")

    def _string_template(self, token: Token) -> object:
        text = str(token.value)
        parts: list[object] = []
        buf: list[str] = []
        i = 0
        while i < len(text):
            ch = text[i]
            if ch == "\x00" and i + 1 < len(text):
                buf.append(text[i + 1])
                i += 2
                continue
            if ch == "{":
                # 💡 レコード等の入れ子の { } に対応する
                depth = 0
                end = -1
                in_string = False
                for j in range(i, len(text)):
                    cj = text[j]
                    if cj == "\x00":
                        continue
                    if cj == '"':
                        in_string = not in_string
                    elif not in_string and cj == "{":
                        depth += 1
                    elif not in_string and cj == "}":
                        depth -= 1
                        if depth == 0:
                            end = j
                            break
                if end < 0:
                    raise self.error("文字列補間が閉じていません。", token)
                inner = text[i + 1 : end].strip()
                if not inner:
                    raise self.error("文字列補間の中身が空です。", token)
                if buf:
                    parts.append("".join(buf))
                    buf = []
                parts.append(self._parse_inner_expression(inner, token))
                i = end + 1
                continue
            if ch == "}":
                raise self.error(
                    "文字列の中の } は \\} と書いてください。", token
                )
            buf.append(ch)
            i += 1
        if buf:
            parts.append("".join(buf))
        if all(isinstance(part, str) for part in parts):
            return ast.Literal(  # type: ignore[arg-type]
                value="".join(parts), line=token.line)
        return ast.StringTemplate(parts=parts, line=token.line)

    def _parse_inner_expression(self, inner: str, token: Token) -> object:
        sub = Parser(tokenize(inner, self.filename), self.filename)
        try:
            expr = sub.parse_expression()
            sub.skip_separators()
            if sub.peek().kind != "EOF":
                raise sub.error("文字列補間の中身が正しくありません。")
        except SabaError as exc:
            raise SabaError(exc.message, token.line, self.filename) from exc
        # 💡 行番号を外側の文字列の行へそろえる
        self._fix_lines(expr, token.line)
        return expr

    def _fix_lines(self, node: object, line: int) -> None:
        if hasattr(node, "line"):
            node.line = line  # type: ignore[attr-defined]
        for attr in ("target", "operand", "left", "right", "func",
                     "index"):
            child = getattr(node, attr, None)
            if child is not None:
                self._fix_lines(child, line)
        if isinstance(node, ast.Call):
            for arg in node.args:
                self._fix_lines(arg, line)
        if isinstance(node, ast.ListLiteral):
            for item in node.items:
                self._fix_lines(item, line)
        if isinstance(node, ast.RecordLiteral):
            for _key, value in node.items:
                self._fix_lines(value, line)
        if isinstance(node, ast.StringTemplate):
            for part in node.parts:
                if not isinstance(part, str):
                    self._fix_lines(part, line)


# 💡 原始値は走査対象外（型で即判定して再帰を避ける）
_PRIMITIVES = (str, int, float, bool, type(None))


def _tag_filename(node: object, filename: str | None,
                  seen: set[int] | None = None) -> None:
    """構文木の各ノードへ由来ファイルを持たせる（エラー表示用）。

    dataclasses.fields()/is_dataclass() の再帰走査は構築時間の
    大半を占めるため、__dict__ を反復走査する高速経路にする。
    """
    visited = seen if seen is not None else set()
    stack = [node]
    while stack:
        current = stack.pop()
        if isinstance(current, _PRIMITIVES):
            continue
        marker = id(current)
        if marker in visited:
            continue
        visited.add(marker)
        if isinstance(current, (list, tuple)):
            stack.extend(current)
        elif isinstance(current, dict):
            stack.extend(current.values())
        elif isinstance(current, ast.Node):
            current.filename = filename
            stack.extend(
                getattr(current, name) for name in type(current)._fields)
        else:
            values = getattr(current, "__dict__", None)
            if values is not None:
                stack.extend(values.values())


def parse_source(source: str, filename: str | None = None) -> ast.Program:
    """ソース文字列を構文解析する。"""
    program = Parser(tokenize(source, filename), filename).parse_program()
    _tag_filename(program, filename)
    program.filename = filename
    if filename:
        program.source_files = [filename]
        program.entry_file = filename
    return program
