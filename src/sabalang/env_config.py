# 📌 環境変数とBotオーナー
"""許可制の環境変数読み取りとBotオーナー判定。

環境変数は bot 宣言の env allow に書いた名前だけ読める。
トークン・鍵らしい名前は許可リストへ書いても読めない。
値はここでは表示せず、判定と受け渡しだけを行う。
"""

import re
from collections.abc import Mapping
from typing import Any

from . import ast_nodes as ast

# 📌 環境変数名の形
_ENV_NAME = re.compile(r"^[A-Z_][A-Z0-9_]*$")
_USER_ID = re.compile(r"^[0-9]{17,20}$")

# 💡 名前の部品（_ 区切り）がこれらなら秘密情報として読めない
_SECRET_PARTS = {
    "TOKEN", "SECRET", "PASSWORD", "PASSWD", "PRIVATE",
    "CREDENTIAL", "CREDENTIALS", "KEY", "AUTH", "SESSION",
    "COOKIE", "BEARER", "DSN", "OAUTH", "JWT",
}

# 💡 認証情報を埋め込みやすい接続文字列の名前
_SECRET_NAMES = {
    "DATABASE_URL", "REDIS_URL", "AMQP_URL", "MONGODB_URI",
    "MONGO_URL", "MYSQL_URL", "POSTGRES_URL", "POSTGRESQL_URL",
}

# 📌 案内文（偽Discordと実接続でそろえる）
BOT_OWNER_NOTICE = "この操作はBotのオーナーだけが使えます。"
BOT_PERMISSION_NOTICE = (
    "Botに必要な権限がありません。"
    "Botの権限とロール順位を確認してください。"
)


def valid_env_name(name: str) -> bool:
    """環境変数名として書ける形かどうか。"""
    return bool(_ENV_NAME.match(name))


def is_secret_env_name(name: str) -> bool:
    """トークン・鍵らしい名前かどうか。"""
    if name.upper() in _SECRET_NAMES:
        return True
    parts = set(name.upper().split("_"))
    return bool(parts & _SECRET_PARTS)


def env_name_problem(name: str) -> str | None:
    """環境変数名の問題を日本語で返す。問題なければ None。"""
    if not valid_env_name(name):
        return (
            f"環境変数名 {name} の形が正しくありません。"
            "大文字の英字・数字・_ で書いてください"
            '（例: "ALLOWED_GUILD_IDS"）。'
        )
    if is_secret_env_name(name):
        return (
            f"環境変数 {name} は秘密情報らしい名前のため"
            "読めません。トークンや鍵は env では読めません。"
        )
    return None


def allowed_env_names(program: ast.Program) -> set[str]:
    """bot 宣言で読み取りを許可した環境変数名。"""
    bot = program.bot
    if bot is None:
        return set()
    return set(bot.env_allow)


def env_value(program: ast.Program, name: str,
              environ: Mapping[str, str]) -> str | None:
    """許可済みの環境変数の値を返す。未設定は None。

    許可リストに無い名前と秘密情報らしい名前は、検査を
    通っていないプログラムでも読めないよう None を返す。
    呼び出し側は None の理由を区別してエラーにする。
    """
    if name not in allowed_env_names(program):
        return None
    if is_secret_env_name(name):
        return None
    value = environ.get(name)
    return None if value is None else str(value)


def parse_env_list(value: str) -> list[str]:
    """カンマ・空白区切りの環境変数値をリストにする。"""
    return [part for part in re.split(r"[,\s]+", value.strip()) if part]


def owner_configured(program: ast.Program) -> bool:
    """Botオーナーの指定（owner_id / owner_env）があるかどうか。"""
    bot = program.bot
    return bool(bot and (bot.owner_ids or bot.owner_env))


def resolve_owner_ids(program: ast.Program,
                      environ: Mapping[str, str]) -> set[str]:
    """BotオーナーのユーザーID集合を返す。

    owner_id の直書きと owner_env の環境変数（カンマ区切りで
    複数可）の合併。未設定・形が正しくない値は安全側に倒し、
    誰もオーナーにならない。値は表示しない。
    """
    bot = program.bot
    if bot is None:
        return set()
    found = {owner_id for owner_id in bot.owner_ids
             if _USER_ID.match(owner_id)}
    if bot.owner_env and not is_secret_env_name(bot.owner_env):
        raw = environ.get(bot.owner_env, "")
        for part in parse_env_list(str(raw)):
            if _USER_ID.match(part):
                found.add(part)
    return found


def is_bot_owner_id(program: ast.Program, user_id: Any,
                   environ: Mapping[str, str]) -> bool:
    """ユーザーIDがBotオーナーかどうか。未設定時は常に False。"""
    text = str(user_id or "")
    if not text:
        return False
    return text in resolve_owner_ids(program, environ)
