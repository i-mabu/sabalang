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


# 📌 文
@dataclass
class Let:
    name: str
    value: Any
    line: int


@dataclass
class Assign:
    name: str
    value: Any
    line: int


@dataclass
class If:
    condition: Any
    then_body: list[Any]
    else_body: list[Any]
    line: int


@dataclass
class Reply:
    value: Any
    ephemeral: bool
    line: int


@dataclass
class Send:
    channel: Any
    value: Any
    line: int


@dataclass
class Log:
    value: Any
    line: int


@dataclass
class Stop:
    line: int


# 📌 宣言
@dataclass
class BotDecl:
    name: str
    intents: list[str]
    line: int


@dataclass
class Handler:
    event: str
    body: list[Any]
    line: int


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


@dataclass
class Command:
    name: str
    line: int
    description: str = ""
    options: list[Option] = field(default_factory=list)
    body: list[Any] = field(default_factory=list)


@dataclass
class Program:
    bot: BotDecl | None
    handlers: list[Handler] = field(default_factory=list)
    commands: list[Command] = field(default_factory=list)
    filename: str | None = None
