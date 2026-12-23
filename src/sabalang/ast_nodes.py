# 📌 構文木
"""SabaLang の構文木ノード。"""

from dataclasses import dataclass, field
from typing import Any


# 📌 式
@dataclass
class Literal:
    value: Any
    line: int


@dataclass
class StringTemplate:
    # 💡 parts は文字列か式の並び
    parts: list[Any]
    line: int


@dataclass
class Var:
    name: str
    line: int


@dataclass
class Property:
    target: Any
    name: str
    line: int


@dataclass
class Unary:
    op: str
    operand: Any
    line: int


@dataclass
class Binary:
    op: str
    left: Any
    right: Any
    line: int


@dataclass
class ListLiteral:
    items: list[Any]
    line: int


@dataclass
class RecordLiteral:
    # 💡 items は (キー, 値) の並び
    items: list[tuple[str, Any]]
    line: int


@dataclass
class Index:
    target: Any
    index: Any
    line: int


# 📌 文
@dataclass
class Let:
    name: str
    value: Any
    line: int


@dataclass
class Assign:
    # 💡 target は Var（変数）か Property（storeの項目）
    target: Any
    value: Any
    line: int
    op: str = "="


@dataclass
class If:
    condition: Any
    then_body: list[Any]
    else_body: list[Any]
    line: int


@dataclass
class EmbedField:
    name: Any
    value: Any
    line: int
    inline: bool = False


@dataclass
class EmbedDecl:
    items: list[tuple[str, Any, int]] = field(default_factory=list)
    fields: list[EmbedField] = field(default_factory=list)
    line: int = 1


@dataclass
class ButtonDecl:
    id: str
    label: Any
    line: int
    style: str = "primary"
    url: Any = None
    emoji: Any = None
    disabled: bool = False
    persistent: bool = False


@dataclass
class SelectOptionDecl:
    value: Any
    label: Any
    line: int
    description: Any = None
    emoji: Any = None


@dataclass
class SelectDecl:
    id: str
    placeholder: Any
    line: int
    options: list[SelectOptionDecl] = field(default_factory=list)
    min_values: int = 1
    max_values: int = 1
    disabled: bool = False
    persistent: bool = False


@dataclass
class PageDecl:
    line: int
    content: Any = None
    embeds: list[EmbedDecl] = field(default_factory=list)


@dataclass
class PayloadDecl:
    line: int
    content: Any = None
    embeds: list[EmbedDecl] = field(default_factory=list)
    buttons: list[ButtonDecl] = field(default_factory=list)
    selects: list[SelectDecl] = field(default_factory=list)
    pages: list[PageDecl] = field(default_factory=list)
    timeout: float | None = None
    owner_only: bool = False


@dataclass
class Reply:
    value: Any
    ephemeral: bool
    line: int
    payload: PayloadDecl | None = None


@dataclass
class Send:
    channel: Any
    value: Any
    line: int
    payload: PayloadDecl | None = None


@dataclass
class Update:
    value: Any
    line: int
    payload: PayloadDecl | None = None


@dataclass
class ShowModal:
    modal_id: str
    line: int


@dataclass
class DisableComponents:
    line: int


@dataclass
class Call:
    func: Any
    args: list[Any]
    line: int


@dataclass
class ActionStmt:
    kind: str
    args: list[Any]
    line: int
    options: dict[str, Any] = field(default_factory=dict)
    payload: Any = None


@dataclass
class Log:
    value: Any
    line: int


@dataclass
class Stop:
    line: int


@dataclass
class Return:
    value: Any
    line: int


@dataclass
class Break:
    line: int


@dataclass
class Continue:
    line: int


@dataclass
class For:
    name: str
    iterable: Any
    body: list[Any]
    line: int


@dataclass
class ExprStmt:
    value: Any
    line: int


@dataclass
class Reset:
    # 💡 target は store の項目（Property）
    target: Any
    line: int


# 📌 宣言
@dataclass
class BotDecl:
    name: str
    intents: list[str]
    line: int
    # 💡 プレフィックスコマンドの既定の接頭辞（未指定はなし）
    prefix: str | None = None
    # 💡 command_sync は global / guilds / manual
    sync_mode: str = "global"
    sync_guild_ids: list[str] = field(default_factory=list)


@dataclass
class Handler:
    event: str
    body: list[Any]
    line: int
    target_id: str | None = None
    permissions: list[str] = field(default_factory=list)
    guild_only: bool = False


@dataclass
class ModalField:
    name: str
    line: int
    label: str = ""
    style: str = "short"
    required: bool = False
    placeholder: str = ""
    default: str = ""
    min_length: int | None = None
    max_length: int | None = None


@dataclass
class ModalDecl:
    id: str
    line: int
    title: str = ""
    fields: list[ModalField] = field(default_factory=list)


@dataclass
class ChoiceDecl:
    # 💡 固定選択肢。name は表示名、value は渡される値
    name: str
    value: Any
    line: int
    name_localizations: dict[str, str] = field(default_factory=dict)


@dataclass
class Option:
    name: str
    type_name: str
    line: int
    description: str = ""
    required: bool = False
    default: Any = None
    has_default: bool = False
    minimum: float | int | None = None
    maximum: float | int | None = None
    # 💡 文字列長制限（string 型のみ）
    min_length: int | None = None
    max_length: int | None = None
    choices: list[ChoiceDecl] = field(default_factory=list)
    # 💡 オートコンプリート候補を返す関数名（string / number 型のみ）
    autocomplete: str | None = None
    # 💡 添付ファイルの受け取り制限（attachment 型のみ）
    max_size: int | None = None
    extensions: list[str] = field(default_factory=list)
    name_localizations: dict[str, str] = field(default_factory=dict)
    description_localizations: dict[str, str] = field(
        default_factory=dict)


@dataclass
class Command:
    name: str
    line: int
    description: str = ""
    options: list[Option] = field(default_factory=list)
    body: list[Any] = field(default_factory=list)
    permissions: list[str] = field(default_factory=list)
    guild_only: bool = False
    # 💡 kind は slash / context_user / context_message / prefix
    kind: str = "slash"
    # 💡 サブコマンドの経路（例: ("config", "admin", "reset")）
    path: tuple[str, ...] = ()
    # 💡 実行文脈（guild / bot_dm / private_channel）。未指定は既定
    contexts: list[str] | None = None
    # 💡 インストール種別（guild / user）。未指定はサーバー用のみ
    installs: list[str] | None = None
    # 💡 特定サーバーだけへ登録する場合のサーバーID
    guild_ids: list[str] = field(default_factory=list)
    # 💡 クールダウン（秒数、範囲、窓あたりの回数）
    cooldown_seconds: float | None = None
    cooldown_scope: str = "user"
    cooldown_rate: int = 1
    name_localizations: dict[str, str] = field(default_factory=dict)
    description_localizations: dict[str, str] = field(
        default_factory=dict)
    # 💡 プレフィックスコマンド用（別名と接頭辞の上書き）
    aliases: list[str] = field(default_factory=list)
    prefix: str | None = None

    @property
    def qualified_name(self) -> str:
        """表示・検索用の名前。サブコマンドは空白区切り。"""
        if self.path:
            return " ".join(self.path)
        return self.name

    @property
    def guild_guaranteed(self) -> bool:
        """サーバー内での実行が保証されるかどうか。"""
        if self.guild_only or self.guild_ids:
            return True
        return self.contexts is not None and self.contexts == ["guild"]


@dataclass
class CommandGroup:
    # 💡 サブコマンド／グループの入れ物。自身は実行できない
    name: str
    line: int
    description: str = ""
    commands: list[Command] = field(default_factory=list)
    groups: list["CommandGroup"] = field(default_factory=list)
    permissions: list[str] = field(default_factory=list)
    guild_only: bool = False
    contexts: list[str] | None = None
    installs: list[str] | None = None
    guild_ids: list[str] = field(default_factory=list)
    cooldown_seconds: float | None = None
    cooldown_scope: str = "user"
    cooldown_rate: int = 1
    name_localizations: dict[str, str] = field(default_factory=dict)
    description_localizations: dict[str, str] = field(
        default_factory=dict)
    path: tuple[str, ...] = ()

    @property
    def qualified_name(self) -> str:
        if self.path:
            return " ".join(self.path)
        return self.name


@dataclass
class StoreField:
    name: str
    type_name: str
    line: int
    default: Any = None
    has_default: bool = False


@dataclass
class StoreDecl:
    # 💡 scope は guild / member / global
    scope: str
    line: int
    fields: list[StoreField] = field(default_factory=list)


@dataclass
class ScheduleDecl:
    name: str
    line: int
    # 💡 kind は daily / interval
    kind: str = "interval"
    time_text: str = ""
    timezone_name: str = "Asia/Tokyo"
    interval_seconds: int = 0
    per_guild: bool = True
    permissions: list[str] = field(default_factory=list)
    body: list[Any] = field(default_factory=list)


@dataclass
class FunctionDecl:
    name: str
    params: list[tuple[str, str]]
    body: list[Any]
    line: int
    permissions: list[str] = field(default_factory=list)
    guild_only: bool = False


@dataclass
class HistoryDecl:
    name: str
    line: int
    limit: int = 10000


@dataclass
class Program:
    bot: BotDecl | None
    handlers: list[Handler] = field(default_factory=list)
    commands: list[Command] = field(default_factory=list)
    modals: list[ModalDecl] = field(default_factory=list)
    stores: list[StoreDecl] = field(default_factory=list)
    schedules: list[ScheduleDecl] = field(default_factory=list)
    functions: list[FunctionDecl] = field(default_factory=list)
    histories: list[HistoryDecl] = field(default_factory=list)
    filename: str | None = None
    command_groups: list[CommandGroup] = field(default_factory=list)
    context_menus: list[Command] = field(default_factory=list)
    prefix_commands: list[Command] = field(default_factory=list)

    def slash_commands(self) -> list[Command]:
        """グループ配下を含むスラッシュコマンドをすべて返す。"""
        found = list(self.commands)
        stack = list(self.command_groups)
        while stack:
            group = stack.pop(0)
            found.extend(group.commands)
            stack.extend(group.groups)
        return found

    def all_commands(self) -> list[Command]:
        """実行できるコマンド宣言をすべて返す。"""
        return (self.slash_commands() + list(self.context_menus)
                + list(self.prefix_commands))
