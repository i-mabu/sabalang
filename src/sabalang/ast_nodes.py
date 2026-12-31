# 📌 構文木
"""SabaLang の構文木ノード。

dataclass の生成処理は import 時間の大半を占めるため、
__slots__ 付きの軽量ノードで同じ初期化・等価・表示を提供する。
"""

from typing import Any

_MISSING = object()


# 📌 既定値マーカー（dataclasses.field 相当の最小形）
class _Field:
    __slots__ = ("default", "factory")

    def __init__(self, default=_MISSING, default_factory=None):
        self.default = default
        self.factory = default_factory


def field(default=_MISSING, default_factory=None):
    return _Field(default, default_factory)


# 📌 軽量ノード生成（クラス生成時に __slots__ を決める）
class _NodeMeta(type):
    def __new__(mcls, name, bases, namespace):
        # 💡 項目名は明示する（Python 3.14の注釈遅延評価に依存しない）
        names = tuple(namespace.get("_fields", ()))
        if names:
            defaults = {}
            for field_name in names:
                value = namespace.get(field_name, _MISSING)
                if isinstance(value, _Field):
                    defaults[field_name] = value
                    del namespace[field_name]
                elif value is not _MISSING:
                    defaults[field_name] = _Field(value)
                    del namespace[field_name]
            namespace["_fields"] = names
            namespace["_defaults"] = defaults
            # 💡 filename は基底のslot。宣言側にある場合は重ねない
            namespace["__slots__"] = tuple(
                n for n in names if n != "filename")
        return super().__new__(mcls, name, bases, namespace)


# 📌 軽量ノード基底
class Node(metaclass=_NodeMeta):
    """__slots__ 付き構文木ノード。filename は由来ファイル。"""

    __slots__ = ("filename", "extension_name")
    __hash__ = None  # type: ignore[assignment]
    _fields: tuple = ()
    _defaults: dict = {}

    def __init__(self, *args, **kwargs):
        names = type(self)._fields
        if len(args) > len(names):
            raise TypeError(
                f"{type(self).__name__} takes {len(names)} arguments")
        values = dict(zip(names, args))
        for key, value in kwargs.items():
            if key in values:
                raise TypeError(f"multiple values for {key!r}")
            if key not in names and key != "filename":
                raise TypeError(f"unknown field {key!r}")
            values[key] = value
        defaults = type(self)._defaults
        for name in names:
            if name in values:
                object.__setattr__(self, name, values[name])
            elif name in defaults:
                marker = defaults[name]
                object.__setattr__(
                    self, name,
                    marker.factory() if marker.factory is not None
                    else marker.default)
            else:
                raise TypeError(f"missing required field {name!r}")
        object.__setattr__(self, "filename", values.get("filename"))
        object.__setattr__(self, "extension_name", "")

    def __eq__(self, other):
        if type(other) is not type(self):
            return NotImplemented
        return all(getattr(self, name) == getattr(other, name)
                   for name in type(self)._fields)

    def __repr__(self):
        inner = ", ".join(
            f"{name}={getattr(self, name)!r}"
            for name in type(self)._fields)
        return f"{type(self).__name__}({inner})"



# 📌 式
class Literal(Node):
    _fields = ('value', 'line')
    value: Any
    line: int


class StringTemplate(Node):
    _fields = ('parts', 'line')
    # 💡 parts は文字列か式の並び
    parts: list[Any]
    line: int


class Var(Node):
    _fields = ('name', 'line')
    name: str
    line: int


class Property(Node):
    _fields = ('target', 'name', 'line')
    target: Any
    name: str
    line: int


class Unary(Node):
    _fields = ('op', 'operand', 'line')
    op: str
    operand: Any
    line: int


class Binary(Node):
    _fields = ('op', 'left', 'right', 'line')
    op: str
    left: Any
    right: Any
    line: int


class ListLiteral(Node):
    _fields = ('items', 'line')
    items: list[Any]
    line: int


class RecordLiteral(Node):
    _fields = ('items', 'line')
    # 💡 items は (キー, 値) の並び
    items: list[tuple[str, Any]]
    line: int


class Index(Node):
    _fields = ('target', 'index', 'line')
    target: Any
    index: Any
    line: int


# 📌 文
class Let(Node):
    _fields = ('name', 'value', 'line')
    name: str
    value: Any
    line: int


class Assign(Node):
    _fields = ('target', 'value', 'line', 'op')
    # 💡 target は Var（変数）か Property（storeの項目）
    target: Any
    value: Any
    line: int
    op: str = "="


class If(Node):
    _fields = ('condition', 'then_body', 'else_body', 'line')
    condition: Any
    then_body: list[Any]
    else_body: list[Any]
    line: int


class EmbedField(Node):
    _fields = ('name', 'value', 'line', 'inline')
    name: Any
    value: Any
    line: int
    inline: bool = False


class EmbedDecl(Node):
    _fields = ('items', 'fields', 'line')
    items: list[tuple[str, Any, int]] = field(default_factory=list)
    fields: list[EmbedField] = field(default_factory=list)
    line: int = 1


class ButtonDecl(Node):
    _fields = (
        'id', 'label', 'line', 'style', 'url', 'emoji', 'disabled',
        'persistent',
    )
    id: str
    label: Any
    line: int
    style: str = "primary"
    url: Any = None
    emoji: Any = None
    disabled: bool = False
    persistent: bool = False


class SelectOptionDecl(Node):
    _fields = ('value', 'label', 'line', 'description', 'emoji', 'default')
    value: Any
    label: Any
    line: int
    description: Any = None
    emoji: Any = None
    default: bool = False


class SelectDecl(Node):
    _fields = (
        'id', 'placeholder', 'line', 'options', 'min_values', 'max_values',
        'disabled', 'persistent', 'kind', 'channel_types', 'default',
    )
    id: str
    placeholder: Any
    line: int
    options: list[SelectOptionDecl] = field(default_factory=list)
    min_values: int = 1
    max_values: int = 1
    disabled: bool = False
    persistent: bool = False
    # 💡 kind は string / user / role / channel / mentionable
    kind: str = "string"
    # 💡 channel 種別だけに書ける絞り込み（text / voice など）
    channel_types: list[str] = field(default_factory=list)
    # 💡 初期選択（対象か対象のリスト、文字列選択では値か値のリスト）
    default: Any = None


# 📌 Components V2 レイアウト
class LayoutItem(Node):
    _fields = (
        'kind', 'line', 'value', 'children', 'buttons', 'selects',
        'accessory', 'options',
    )
    # 💡 kind は container / text / separator / section / gallery /
    # 💡 action_row / thumbnail / image
    kind: str
    line: int
    value: Any = None
    children: list["LayoutItem"] = field(default_factory=list)
    buttons: list[ButtonDecl] = field(default_factory=list)
    selects: list[SelectDecl] = field(default_factory=list)
    # 💡 section のアクセサリ（thumbnail か button）
    accessory: Any = None
    options: dict[str, Any] = field(default_factory=dict)


class LayoutDecl(Node):
    _fields = ('line', 'items')
    line: int
    items: list[LayoutItem] = field(default_factory=list)


# 📌 投票
class PollDecl(Node):
    _fields = ('line', 'question', 'answers', 'duration_hours', 'multiple')
    line: int
    question: Any = None
    # 💡 answers は (本文, emoji式かNone, 行) の並び
    answers: list[tuple[Any, Any, int]] = field(default_factory=list)
    duration_hours: Any = None
    multiple: bool = False


class PageDecl(Node):
    _fields = ('line', 'content', 'embeds')
    line: int
    content: Any = None
    embeds: list[EmbedDecl] = field(default_factory=list)


class PayloadDecl(Node):
    _fields = (
        'line', 'content', 'embeds', 'buttons', 'selects', 'pages',
        'timeout', 'owner_only', 'layout', 'poll', 'allow_mentions',
        'allow_targets', 'reference', 'attachments', 'stickers',
        'media_urls', 'clear_attachments', 'silent',
    )
    line: int
    content: Any = None
    embeds: list[EmbedDecl] = field(default_factory=list)
    buttons: list[ButtonDecl] = field(default_factory=list)
    selects: list[SelectDecl] = field(default_factory=list)
    pages: list[PageDecl] = field(default_factory=list)
    timeout: float | None = None
    owner_only: bool = False
    layout: LayoutDecl | None = None
    poll: PollDecl | None = None
    # 💡 個別に許可するメンション種別（users / roles / everyone /
    # 💡 replied_user）。既定は全部無効
    allow_mentions: list[str] = field(default_factory=list)
    # 💡 個別に許可するメンション対象（メンバー・ロール等）の式
    allow_targets: list[Any] = field(default_factory=list)
    # 💡 返信参照にするメッセージの式
    reference: Any = None
    # 💡 添付するファイル（パス文字列・file・attachment の式）
    attachments: list[Any] = field(default_factory=list)
    # 💡 送信するステッカー（対象・名前・IDの式）
    stickers: list[Any] = field(default_factory=list)
    # 💡 埋め込み動画・GIFのURL式（本文へ足して埋め込ませる）
    media_urls: list[tuple[str, Any]] = field(default_factory=list)
    # 💡 編集時に既存の添付を消す
    clear_attachments: bool = False
    # 💡 通知なしで送る（DiscordのSUPPRESS_NOTIFICATIONS）。
    # 💡 既定は通知ありで、明示したときだけTrueになる
    silent: bool = False


class Reply(Node):
    _fields = ('value', 'ephemeral', 'line', 'payload', 'options')
    value: Any
    ephemeral: bool
    line: int
    payload: PayloadDecl | None = None
    options: dict[str, Any] = field(default_factory=dict)


class Send(Node):
    _fields = ('channel', 'value', 'line', 'payload', 'options')
    channel: Any
    value: Any
    line: int
    payload: PayloadDecl | None = None
    options: dict[str, Any] = field(default_factory=dict)


class Update(Node):
    _fields = ('value', 'line', 'payload', 'options')
    value: Any
    line: int
    payload: PayloadDecl | None = None
    options: dict[str, Any] = field(default_factory=dict)


# 📌 考え中表示と追加送信
class Defer(Node):
    _fields = ('line', 'ephemeral', 'thinking')
    line: int
    ephemeral: bool = False
    thinking: bool = False


class Followup(Node):
    _fields = ('value', 'ephemeral', 'line', 'payload', 'options')
    value: Any
    ephemeral: bool
    line: int
    payload: PayloadDecl | None = None
    options: dict[str, Any] = field(default_factory=dict)


# 📌 メッセージ編集・タイピング・一括削除
class EditMessage(Node):
    _fields = ('target', 'value', 'line', 'payload', 'options')
    target: Any
    value: Any
    line: int
    payload: PayloadDecl | None = None
    options: dict[str, Any] = field(default_factory=dict)


class Typing(Node):
    _fields = ('line', 'channel')
    line: int
    channel: Any = None


class PurgeMessages(Node):
    _fields = ('channel', 'line', 'options')
    channel: Any
    line: int
    options: dict[str, Any] = field(default_factory=dict)


class ShowModal(Node):
    _fields = ('modal_id', 'line', 'defaults')
    modal_id: str
    line: int
    # 💡 初期値の動的指定（レコード式）。宣言側の default より優先
    defaults: Any = None


class DisableComponents(Node):
    _fields = ('line',)
    line: int


class Call(Node):
    _fields = ('func', 'args', 'line')
    func: Any
    args: list[Any]
    line: int


class ActionStmt(Node):
    _fields = ('kind', 'args', 'line', 'options', 'payload')
    kind: str
    args: list[Any]
    line: int
    options: dict[str, Any] = field(default_factory=dict)
    payload: Any = None


class Log(Node):
    _fields = ('value', 'line', 'level')
    value: Any
    line: int
    # 💡 level は debug / info / warn / error
    level: str = "info"


class Stop(Node):
    _fields = ('line',)
    line: int


class Return(Node):
    _fields = ('value', 'line')
    value: Any
    line: int


class Break(Node):
    _fields = ('line',)
    line: int


class Continue(Node):
    _fields = ('line',)
    line: int


class For(Node):
    _fields = ('name', 'iterable', 'body', 'line', 'value_name')
    name: str
    iterable: Any
    body: list[Any]
    line: int
    # 💡 for key, value in 辞書 の2つ目（任意）
    value_name: str | None = None


class While(Node):
    _fields = ('condition', 'body', 'line')
    condition: Any
    body: list[Any]
    line: int


class Try(Node):
    _fields = (
        'body', 'line', 'catch_name', 'catch_body', 'finally_body',
        'has_catch',
    )
    body: list[Any]
    line: int
    # 💡 catch の変数名（任意）と本体、finally 本体（任意）
    catch_name: str | None = None
    catch_body: list[Any] = field(default_factory=list)
    finally_body: list[Any] = field(default_factory=list)
    has_catch: bool = False


class Throw(Node):
    _fields = ('value', 'line')
    value: Any
    line: int


class Remind(Node):
    _fields = ('name', 'args', 'line', 'delay_seconds', 'at_text')
    # 💡 remind 名前(引数) in 数値 単位 / at 日時文字列
    name: str
    args: list[Any]
    line: int
    delay_seconds: Any = None
    at_text: Any = None


class ExprStmt(Node):
    _fields = ('value', 'line')
    value: Any
    line: int


class Reset(Node):
    _fields = ('target', 'line')
    # 💡 target は store の項目（Property）
    target: Any
    line: int


# 📌 宣言
class BotDecl(Node):
    _fields = (
        'name', 'intents', 'line', 'prefix', 'sync_mode', 'sync_guild_ids',
        'presence_status', 'presence_activity', 'presence_text',
        'presence_url', 'voice_recording', 'timezone_name', 'shard_mode',
        'shard_count', 'shard_ids', 'log_level', 'log_format',
        'http_allow_hosts', 'http_allow_local', 'http_allow_http',
        'http_timeout', 'http_max_bytes', 'reminder_restart', 'env_allow',
        'env_override', 'guild_leave', 'owner_ids', 'owner_env',
        'speech_max_chars', 'speech_on_exceed', 'execution_log',
        'external_commands',
    )
    name: str
    intents: list[str]
    line: int
    # 💡 プレフィックスコマンドの既定の接頭辞（未指定はなし）
    prefix: str | None = None
    # 💡 command_sync は global / guilds / manual
    sync_mode: str = "global"
    sync_guild_ids: list[str] = field(default_factory=list)
    # 💡 Bot自身の初期プレゼンス（presence 宣言）
    presence_status: str = ""
    presence_activity: str = ""
    presence_text: str = ""
    presence_url: str = ""
    # 💡 音声受信・録音の明示opt-in（既定は無効）
    voice_recording: bool = False
    # 💡 日付・時刻とリマインダーの既定タイムゾーン
    timezone_name: str = "Asia/Tokyo"
    # 💡 シャーディング（mode は "" / auto / manual）
    shard_mode: str = ""
    shard_count: int | None = None
    shard_ids: list[int] = field(default_factory=list)
    # 💡 ロギング（level / format は環境変数で上書きできる）
    log_level: str = "info"
    log_format: str = "text"
    # 💡 外部HTTP通信の許可先（空なら外部HTTPは使えない）
    http_allow_hosts: list[str] = field(default_factory=list)
    # 💡 同一マシン宛ての許可（"127.0.0.1:11434" 完全一致のみ）
    http_allow_local: list[str] = field(default_factory=list)
    http_allow_http: bool = False
    http_timeout: float = 5.0
    http_max_bytes: int = 262144
    # 💡 再起動時に期限を過ぎていたリマインダーの扱い（fire / skip）
    reminder_restart: str = "fire"
    # 💡 env() で読める環境変数名の許可リスト（空なら読めない）
    env_allow: list[str] = field(default_factory=list)
    # 💡 共有store側の上書きを許す環境変数名（env_allow の部分集合）
    env_override: list[str] = field(default_factory=list)
    # 💡 Bot自身のギルド退出の明示opt-in（既定は無効）
    guild_leave: bool = False
    # 💡 BotオーナーのユーザーID（直書き、複数可）
    owner_ids: list[str] = field(default_factory=list)
    # 💡 BotオーナーのユーザーIDを持つ環境変数名（空なら未指定）
    owner_env: str = ""
    # 💡 speak の文字数上限と超過時の扱い（error / truncate / split）
    speech_max_chars: int = 200
    speech_on_exceed: str = "error"
    # 💡 実行ログの自動出力（明示opt-in。既定は無効）
    execution_log: bool = False
    # 💡 外部コマンド連携の許可リスト（明示opt-in。既定は空）
    external_commands: list["ExternalCommandDecl"] = field(
        default_factory=list)


# 📌 外部コマンド宣言
class ExternalCommandDecl(Node):
    _fields = (
        'name', 'command', 'line', 'timeout_seconds', 'max_output_bytes',
        'max_input_bytes',
    )
    # 💡 name はコードから呼ぶ名前、command は実行ファイルの場所。
    # 💡 シェルは使わず、引数はリストで渡す
    name: str
    command: str
    line: int
    timeout_seconds: float = 10.0
    max_output_bytes: int = 65536
    max_input_bytes: int = 65536


class Handler(Node):
    _fields = (
        'event', 'body', 'line', 'target_id', 'permissions',
        'bot_permissions', 'bot_owner_only', 'guild_only',
    )
    event: str
    body: list[Any]
    line: int
    target_id: str | None = None
    permissions: list[str] = field(default_factory=list)
    # 💡 Bot側の権限だけを必須にする宣言（実行者には要求しない）
    bot_permissions: list[str] = field(default_factory=list)
    # 💡 Botオーナーだけが実行できる宣言
    bot_owner_only: bool = False
    guild_only: bool = False


class ModalField(Node):
    _fields = (
        'name', 'line', 'label', 'style', 'required', 'placeholder',
        'default', 'min_length', 'max_length', 'kind', 'description',
        'options', 'min_values', 'max_values', 'channel_types',
        'default_expr', 'max_size', 'extensions',
    )
    name: str
    line: int
    label: str = ""
    style: str = "short"
    required: bool = False
    placeholder: str = ""
    default: str = ""
    min_length: int | None = None
    max_length: int | None = None
    # 💡 kind は text / select / user_select / role_select /
    # 💡 channel_select / mentionable_select / file_upload
    kind: str = "text"
    description: str = ""
    options: list[SelectOptionDecl] = field(default_factory=list)
    min_values: int | None = None
    max_values: int | None = None
    channel_types: list[str] = field(default_factory=list)
    # 💡 動的な初期値の式（表示する文脈で評価する）
    default_expr: Any = None
    # 💡 file_upload の受け取り制限
    max_size: int | None = None
    extensions: list[str] = field(default_factory=list)


class ModalDecl(Node):
    _fields = ('id', 'line', 'title', 'fields')
    id: str
    line: int
    title: str = ""
    fields: list[ModalField] = field(default_factory=list)


class ChoiceDecl(Node):
    _fields = ('name', 'value', 'line', 'name_localizations')
    # 💡 固定選択肢。name は表示名、value は渡される値
    name: str
    value: Any
    line: int
    name_localizations: dict[str, str] = field(default_factory=dict)


class Option(Node):
    _fields = (
        'name', 'type_name', 'line', 'description', 'required', 'default',
        'has_default', 'minimum', 'maximum', 'min_length', 'max_length',
        'choices', 'autocomplete', 'max_size', 'extensions',
        'name_localizations', 'description_localizations',
    )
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


class Command(Node):
    _fields = (
        'name', 'line', 'description', 'options', 'body', 'permissions',
        'bot_permissions', 'bot_owner_only', 'guild_only', 'kind', 'path',
        'contexts', 'installs', 'guild_ids', 'cooldown_seconds',
        'cooldown_scope', 'cooldown_rate', 'name_localizations',
        'description_localizations', 'aliases', 'prefix', 'channel_ids',
        'channel_env',
    )
    name: str
    line: int
    description: str = ""
    options: list[Option] = field(default_factory=list)
    body: list[Any] = field(default_factory=list)
    permissions: list[str] = field(default_factory=list)
    # 💡 Bot側の権限だけを必須にする宣言（実行者には要求しない）
    bot_permissions: list[str] = field(default_factory=list)
    # 💡 Botオーナーだけが実行できる宣言
    bot_owner_only: bool = False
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
    # 💡 実行できるチャンネルの制限（空なら制限なし）。
    # 💡 channel_env の環境変数が設定されていればそちらで上書きする
    channel_ids: list[str] = field(default_factory=list)
    channel_env: str = ""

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


class CommandGroup(Node):
    _fields = (
        'name', 'line', 'description', 'commands', 'groups', 'permissions',
        'bot_permissions', 'bot_owner_only', 'guild_only', 'contexts',
        'installs', 'guild_ids', 'cooldown_seconds', 'cooldown_scope',
        'cooldown_rate', 'name_localizations', 'description_localizations',
        'path', 'channel_ids', 'channel_env',
    )
    # 💡 サブコマンド／グループの入れ物。自身は実行できない
    name: str
    line: int
    description: str = ""
    commands: list[Command] = field(default_factory=list)
    groups: list["CommandGroup"] = field(default_factory=list)
    permissions: list[str] = field(default_factory=list)
    # 💡 Bot側の権限だけを必須にする宣言（実行者には要求しない）
    bot_permissions: list[str] = field(default_factory=list)
    # 💡 Botオーナーだけが実行できる宣言
    bot_owner_only: bool = False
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
    # 💡 配下へ伝わるチャンネル制限
    channel_ids: list[str] = field(default_factory=list)
    channel_env: str = ""

    @property
    def qualified_name(self) -> str:
        if self.path:
            return " ".join(self.path)
        return self.name


class StoreField(Node):
    _fields = ('name', 'type_name', 'line', 'default', 'has_default', 'shared')
    name: str
    type_name: str
    line: int
    default: Any = None
    has_default: bool = False
    # 💡 共有storeへ入れる項目（複数Botで同じ値を指す）
    shared: bool = False


class StoreDecl(Node):
    _fields = ('scope', 'line', 'fields', 'shared')
    # 💡 scope は guild / member / global
    scope: str
    line: int
    fields: list[StoreField] = field(default_factory=list)
    # 💡 宣言全体を共有storeへ入れる（項目単位の shared と併用可）
    shared: bool = False

    def is_shared(self, field_decl: StoreField) -> bool:
        """項目が共有store行きかどうか。"""
        return self.shared or field_decl.shared


class ScheduleDecl(Node):
    _fields = (
        'name', 'line', 'kind', 'time_text', 'timezone_name',
        'interval_seconds', 'per_guild', 'permissions', 'bot_permissions',
        'bot_owner_only', 'body',
    )
    name: str
    line: int
    # 💡 kind は daily / interval
    kind: str = "interval"
    time_text: str = ""
    timezone_name: str = "Asia/Tokyo"
    interval_seconds: int = 0
    per_guild: bool = True
    permissions: list[str] = field(default_factory=list)
    # 💡 Bot側の権限だけを必須にする宣言（実行者には要求しない）
    bot_permissions: list[str] = field(default_factory=list)
    # 💡 Botオーナーだけが実行できる宣言
    bot_owner_only: bool = False
    body: list[Any] = field(default_factory=list)


class FunctionDecl(Node):
    _fields = (
        'name', 'params', 'body', 'line', 'permissions', 'bot_permissions',
        'bot_owner_only', 'guild_only',
    )
    name: str
    params: list[tuple[str, str]]
    body: list[Any]
    line: int
    permissions: list[str] = field(default_factory=list)
    # 💡 Bot側の権限だけを必須にする宣言（実行者には要求しない）
    bot_permissions: list[str] = field(default_factory=list)
    # 💡 Botオーナーだけが実行できる宣言
    bot_owner_only: bool = False
    guild_only: bool = False


class HistoryDecl(Node):
    _fields = ('name', 'line', 'limit', 'shared')
    name: str
    line: int
    limit: int = 10000
    # 💡 共有storeへ入れる履歴（複数Botで同じ履歴を指す）
    shared: bool = False


class ReminderDecl(Node):
    _fields = (
        'name', 'params', 'body', 'line', 'permissions', 'bot_permissions',
        'bot_owner_only', 'guild_only',
    )
    # 💡 遅延実行の本体。引数は保存できる値だけを受け取る
    name: str
    params: list[tuple[str, str]]
    body: list[Any]
    line: int
    permissions: list[str] = field(default_factory=list)
    # 💡 Bot側の権限だけを必須にする宣言（実行者には要求しない）
    bot_permissions: list[str] = field(default_factory=list)
    # 💡 Botオーナーだけが実行できる宣言
    bot_owner_only: bool = False
    guild_only: bool = False


class Program(Node):
    _fields = (
        'bot', 'handlers', 'commands', 'modals', 'stores', 'schedules',
        'functions', 'histories', 'filename', 'command_groups',
        'context_menus', 'prefix_commands', 'reminders', 'extensions',
        'imports', 'source_files', 'entry_file',
    )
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
    reminders: list[ReminderDecl] = field(default_factory=list)
    # 💡 extension 名の一覧（宣言のまとまり。実行時の意味は持たない）
    extensions: list[str] = field(default_factory=list)
    # 💡 import の (相対パス, 行) の並び（loader が解決する）
    imports: list[tuple[str, int]] = field(default_factory=list)
    # 💡 読み込んだファイルの一覧（ホットリロードの監視対象）
    source_files: list[str] = field(default_factory=list)
    entry_file: str | None = None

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
