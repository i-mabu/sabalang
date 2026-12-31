# 📌 運用まわり
"""プロジェクト作成、動作確認、環境診断、エラー通知の補助。"""

import json
import os
import re
import shutil
import stat
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Mapping
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

from .checker import check_program
from .env_config import resolve_owner_ids
from .errors import SabaError, suggestion_suffix
from .fake import (
    FakeAttachment,
    FakeChannel,
    FakeDiscord,
    FakeGuild,
    FakeMember,
    FakeMentionable,
    FakeRole,
)
from .loader import load_program
from .logbook import LOG_FORMATS, normalize_level
from .store import needs_private_store, shared_store_items

# 💡 特権intentは開発者ポータル側の有効化も必要になる
PRIVILEGED_INTENTS = {"message_content", "guild_members", "guild_presences"}

_NAME_RE = re.compile(r"^[a-z][a-z0-9_-]{0,31}$")


# 📌 プロジェクト作成（saba new）
_TEMPLATES: dict[str, str] = {
    "minimal": '''# 📌 {name} のBot
bot "{name}" {{
  intents guilds
}}

on ready {{
  log "ログインしました"
}}

command ping {{
  description "応答速度を確認します"
  reply "pong"
}}
''',
    "greeting": '''# 📌 {name} のBot
bot "{name}" {{
  intents guilds, guild_messages, message_content
}}

on ready {{
  log "挨拶Botが起動しました"
}}

on message {{
  if message.author.bot {{
    stop
  }}
  if message.content contains "おはよう" {{
    reply "おはようございます、{{member.mention}} さん"
  }}
}}

command hello {{
  description "挨拶します"
  reply "こんにちは、{{member.mention}} さん"
}}
''',
    "points": '''# 📌 {name} のBot
bot "{name}" {{
  intents guilds, guild_messages, message_content
}}

store member {{
  points: number default 0
}}

on ready {{
  log "ポイントBotが起動しました"
}}

on message {{
  if message.content contains "おはよう" {{
    member_store.points += 1
    reply "おはようございます。ポイントは {{member_store.points}} です"
  }}
}}

command points {{
  description "自分のポイントを確認します"
  reply ephemeral "ポイント: {{member_store.points}}"
}}
''',
}

_TEMPLATE_EXPECTATIONS: dict[str, dict[str, list[str]]] = {
    "minimal": {"command:ping": ["pong"]},
    "greeting": {"message": ["おはようございます"],
                 "command:hello": ["こんにちは"]},
    "points": {"message": ["ポイントは 1"], "command:points": ["ポイント:"]},
}

TEMPLATE_NAMES = tuple(_TEMPLATES)


def _project_files(name: str, template: str) -> dict[str, str]:
    # 💡 生成するDockerfileは実行中本体と同じ版へ固定する
    try:
        from importlib.metadata import (
            PackageNotFoundError, version as _pkg_version)
        saba_version = _pkg_version("sabalang")
    except (ImportError, PackageNotFoundError):
        saba_version = "0.37.1"
    return {
        "bot.saba": _TEMPLATES[template].format(name=name),
        "bot.test.json": json.dumps(
            {"expect": _TEMPLATE_EXPECTATIONS[template]},
            ensure_ascii=False, indent=2) + "\n",
        "README.md": f"""# {name}

SabaLang で書いた Discordbot です。

## 動作確認（Discordへ接続しません）

```bash
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

テンプレートによっては、dry-runで指定するコマンド名が
`hello` や `points` の場合があります。その場合は
`bot.saba` の `command` 名に合わせてください。


## 実接続

トークンは環境変数 `DISCORD_TOKEN` で渡します。コードや
Gitへ書かないでください。Discord側の準備（アプリ作成、Bot追加、
特権intent、招待）は、SabaLangの「はじめに」を参照してください。

Windows（PowerShell）:

```powershell
$env:DISCORD_TOKEN = Read-Host "Discord Bot Token" -MaskInput
saba doctor bot.saba
saba run bot.saba
```

Windows（コマンドプロンプト）:

```bat
set /p DISCORD_TOKEN=Discord Bot Token:
saba doctor bot.saba
saba run bot.saba
```

macOS／Linux:

```bash
read -rsp "Discord Bot Token: " DISCORD_TOKEN
echo
export DISCORD_TOKEN
saba doctor bot.saba
saba run bot.saba
```

任意で、エラー通知先チャンネルのIDを
`SABA_ERROR_CHANNEL_ID` に設定できます。同じエラーの通知は
60秒に1回までへ抑えます。store の保存先は
`SABA_STORE_PATH` でも変えられます。複数Botで共有する
store（`shared` と書いた項目）は、共有するBot全員に同じ
ファイルを `SABA_SHARED_STORE_PATH` で指定してください。ログは
`SABA_LOG_LEVEL` / `SABA_LOG_FORMAT` / `SABA_LOG_FILE` で
変えられます。実接続中にソースを読み直す場合は
`saba run --watch bot.saba` を使います。

## Docker

```bash
cp .env.example .env  # DISCORD_TOKEN を入れる
docker compose up -d --build
```

## systemd

`deploy/sabalang.service` は配置例です。パスと利用者を
環境に合わせて直してから使ってください。
""",
        ".env.example": (
            "# 💡 実接続に必要。値はGitへ入れない\n"
            "DISCORD_TOKEN=\n"
            "# 💡 任意。エラー通知先チャンネルのID（数字だけ）\n"
            "SABA_ERROR_CHANNEL_ID=\n"
            "# 💡 任意。store の保存先\n"
            "SABA_STORE_PATH=\n"
            "# 💡 共有storeを使う場合。共有するBot全員に同じファイル\n"
            "SABA_SHARED_STORE_PATH=\n"
            "# 💡 任意。ログのレベル（debug/info/warn/error）\n"
            "SABA_LOG_LEVEL=\n"
            "# 💡 任意。ログの形式（text/json）\n"
            "SABA_LOG_FORMAT=\n"
            "# 💡 任意。ログファイル（大きさで回ります）\n"
            "SABA_LOG_FILE=\n"
        ),
        ".gitignore": (
            ".env\n.env.*\n!.env.example\n"
            "*.store.db\n*.store.db-wal\n*.store.db-shm\n"
            "recordings/\ndata/\n__pycache__/\n"),
        "Dockerfile": f"""FROM python:3.12-slim
WORKDIR /app
RUN pip install --no-cache-dir \\
    "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v{saba_version}"
COPY bot.saba ./bot.saba
RUN mkdir -p /app/data
VOLUME ["/app/data"]
CMD ["saba", "run", "--store", "/app/data/bot.store.db", "bot.saba"]
""",
        "docker-compose.yml": f"""services:
  bot:
    build: .
    container_name: {name}
    restart: unless-stopped
    env_file:
      - .env
    volumes:
      - ./data:/app/data
""",
        "deploy/sabalang.service": f"""[Unit]
Description={name} (SabaLang Discordbot)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=sabalang
WorkingDirectory=/opt/{name}
EnvironmentFile=/etc/{name}.env
ExecStart=/usr/local/bin/saba run --store /var/lib/{name}/bot.store.db /opt/{name}/bot.saba
Restart=on-failure
RestartSec=10
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ReadWritePaths=/var/lib/{name}

[Install]
WantedBy=multi-user.target
""",
    }


def create_project(name: str, template: str = "minimal",
                   parent: str | Path = ".",
                   force: bool = False) -> list[Path]:
    """新しいBotプロジェクトを作り、作ったファイルの一覧を返す。"""
    if not _NAME_RE.match(name):
        raise SabaError(
            "プロジェクト名は小文字の英字で始まる、"
            "小文字・数字・-・_ の32文字以内にしてください。")
    if template not in _TEMPLATES:
        raise SabaError(
            f"知らないテンプレート {template} です。"
            + suggestion_suffix(template, TEMPLATE_NAMES)
            + "テンプレートは " + "、".join(TEMPLATE_NAMES)
            + " のどれかです。")
    root = Path(parent) / name
    if root.exists() and any(root.iterdir()) and not force:
        raise SabaError(
            f"{root} は空ではありません。"
            "上書きする場合は --force を付けてください。")
    created: list[Path] = []
    for relative, content in _project_files(name, template).items():
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        created.append(path)
    return created


# 📌 動作確認（saba test）
@dataclass(slots=True)
class TestCaseResult:
    name: str
    ok: bool
    detail: str = ""


@dataclass(slots=True)
class TestReport:
    cases: list[TestCaseResult] = field(default_factory=list)

    @property
    def passed(self) -> int:
        return sum(1 for case in self.cases if case.ok)

    @property
    def failed(self) -> int:
        return len(self.cases) - self.passed


def _discover_saba_files(path: Path) -> list[Path]:
    if path.is_file():
        return [path]
    if path.is_dir():
        files = sorted(
            p for p in path.rglob("*.saba")
            if not any(part.startswith(".") or part == "build"
                       for part in p.relative_to(path).parts))
        # 💡 import 先は入口経由で検査されるため単独では流さない
        imported: set[Path] = set()
        for candidate in files:
            try:
                source = candidate.read_text(encoding="utf-8-sig")
            except OSError:
                continue
            for match in re.finditer(
                    r'^\s*import\s+"([^"]+)"', source,
                    flags=re.MULTILINE):
                imported.add(
                    (candidate.parent / match.group(1)).resolve())
        entries = [p for p in files if p.resolve() not in imported]
        return entries or files
    raise SabaError(f"{path} が見つかりません。")


def _load_expectations(saba_path: Path) -> dict[str, list[str]]:
    sidecar = saba_path.with_suffix(".test.json")
    if not sidecar.is_file():
        return {}
    try:
        data = json.loads(sidecar.read_text(encoding="utf-8-sig"))
    except (OSError, json.JSONDecodeError) as exc:
        raise SabaError(
            f"{sidecar.name} を読めません: {exc}") from exc
    if not isinstance(data, dict):
        raise SabaError(
            f"{sidecar.name} はオブジェクトで書いてください。")
    unknown = sorted(set(data) - {"expect"})
    if unknown:
        raise SabaError(
            f"{sidecar.name} に知らない項目があります: "
            + "、".join(unknown))
    expect = data.get("expect", {})
    if not isinstance(expect, dict):
        raise SabaError(f"{sidecar.name} の expect はオブジェクトです。")
    result: dict[str, list[str]] = {}
    for key, value in expect.items():
        if isinstance(value, str):
            result[str(key)] = [value]
        elif isinstance(value, list) and all(
                isinstance(item, str) for item in value):
            result[str(key)] = list(value)
        else:
            raise SabaError(
                f"{sidecar.name} の expect.{key} は文字列か配列です。")
    return result


def _dummy_options(command: Any) -> dict[str, Any]:
    options: dict[str, Any] = {}
    for option in command.options:
        if option.choices:
            options[option.name] = option.choices[0].value
        elif option.type_name == "string":
            value = "テスト"
            if option.min_length and len(value) < option.min_length:
                value = value + "あ" * (option.min_length - len(value))
            if option.max_length and len(value) > option.max_length:
                value = value[:option.max_length]
            options[option.name] = value
        elif option.type_name in {"number", "integer"}:
            value = option.minimum if option.minimum is not None else 1
            if option.maximum is not None:
                value = min(value, option.maximum)
            if option.type_name == "integer":
                value = int(value)
            options[option.name] = value
        elif option.type_name == "boolean":
            options[option.name] = False
        elif option.type_name in {"channel", "text_channel"}:
            options[option.name] = FakeChannel(name="general")
        elif option.type_name == "voice_channel":
            options[option.name] = FakeChannel(name="vc", type="voice")
        elif option.type_name == "role":
            options[option.name] = FakeRole(name="member")
        elif option.type_name == "mentionable":
            options[option.name] = FakeMentionable.from_member(
                FakeMember(name="target"))
        elif option.type_name == "attachment":
            ext = option.extensions[0] if option.extensions else "png"
            size = 1024
            if option.max_size is not None:
                size = min(size, option.max_size)
            options[option.name] = FakeAttachment(
                filename=f"test.{ext}", size=size)
        else:  # 💡 member / user
            options[option.name] = FakeMember(name="target")
    return options


def _result_text(result: Any) -> str:
    parts: list[str] = []
    for choice in getattr(result, "choices", []) or []:
        parts.append(str(choice.get("name", "")))
        parts.append(str(choice.get("value", "")))
    for action in result.actions:
        if action.text:
            parts.append(action.text)
        if action.poll is not None:
            parts.append(str(action.poll.get("question", "")))
            parts.extend(
                str(a.get("text", ""))
                for a in action.poll.get("answers", []))
        if action.layout is not None:
            stack = [action.layout]
            while stack:
                node = stack.pop()
                if isinstance(node, dict):
                    for key in ("text", "content"):
                        if isinstance(node.get(key), str):
                            parts.append(node[key])
                    stack.extend(node.values())
                elif isinstance(node, list):
                    stack.extend(node)
        for embed in action.embeds:
            parts.append(str(embed.get("title", "")))
            parts.append(str(embed.get("description", "")))
        payload = getattr(action, "payload", None) or {}
        for entry in payload.get("attachments", []) or []:
            parts.append(str(entry.get("filename", "")))
            parts.append(str(entry.get("path", "")))
        for sticker in payload.get("stickers", []) or []:
            parts.append(str(getattr(sticker, "name", sticker)))
        for url in payload.get("media_urls", []) or []:
            parts.append(str(url))
    return "\n".join(parts)


class _AutocompleteResult:
    """オートコンプリート結果を期待文字列確認へ渡すための包み。"""

    def __init__(self, choices: list[dict[str, Any]]) -> None:
        self.actions: list[Any] = []
        self.choices = choices


def _run_prefix_case(fake: FakeDiscord, command: Any,
                     member: FakeMember, guild: FakeGuild) -> Any:
    """プレフィックスコマンドへ仮の引数を付けて流す。"""
    bot = fake.program.bot
    prefix = command.prefix or (bot.prefix if bot else "!")
    dummy = _dummy_options(command)
    tokens: list[str] = []
    attachments: list[FakeAttachment] = []
    for option in command.options:
        value = dummy[option.name]
        if option.type_name == "attachment":
            attachments.append(value)
        elif option.type_name in {"member", "user", "mentionable"}:
            tokens.append(f"<@{member.id}>")
        elif option.type_name == "role":
            tokens.append(f"<@&{guild.roles[0].id}>")
        elif option.type_name in {
                "channel", "text_channel", "voice_channel"}:
            channel = next(
                (c for c in guild.channels
                 if (option.type_name != "voice_channel" or c.voice)
                 and (option.type_name != "text_channel"
                      or c.type in {"text", "news"})),
                guild.channels[0])
            tokens.append(f"<#{channel.id}>")
        elif option.type_name == "boolean":
            tokens.append("true" if value else "false")
        else:
            tokens.append(str(value))
    content = prefix + command.name
    if tokens:
        content += " " + " ".join(tokens)
    dm = bool(command.contexts and "guild" not in command.contexts)
    return fake.dispatch_message(
        content, author=member, guild=guild, dm=dm,
        attachments=attachments)


def run_tests(path_text: str = ".") -> TestReport:
    """偽Discordで ready・message・全コマンド・全scheduleを流す。

    隣に `<名前>.test.json` があれば、ケース名ごとの期待文字列
    （部分一致）も確認する。実Discordへは接続しない。
    """
    path = Path(path_text)
    files = _discover_saba_files(path)
    if not files:
        raise SabaError(f"{path} の中に .saba ファイルがありません。")
    report = TestReport()
    for saba_path in files:
        label = str(saba_path)
        try:
            expectations = _load_expectations(saba_path)
            program = load_program(saba_path)
            check_program(program)
        except SabaError as exc:
            report.cases.append(
                TestCaseResult(f"{label}:check", False, exc.format()))
            continue
        report.cases.append(TestCaseResult(f"{label}:check", True))

        fake = FakeDiscord(program)
        # 💡 音声コマンドも流せるよう、仮のVCへ入った状態にする
        member = FakeMember(permissions={
            "kick_members", "ban_members", "moderate_members",
            "manage_roles", "manage_channels", "manage_messages",
            "manage_guild", "connect", "speak",
            "read_message_history", "send_polls", "manage_nicknames",
            "create_instant_invite", "manage_webhooks",
            "view_audit_log", "manage_threads",
                    "create_public_threads",
                    "create_private_threads",
                    "send_messages_in_threads", "manage_events",
                    "create_expressions", "manage_expressions",
                    "use_soundboard", "mute_members", "deafen_members",
                    "move_members", "attach_files", "embed_links",
                    "use_external_stickers", "use_external_emojis",
                    "send_messages", "view_channel", "add_reactions"},
            voice_channel=FakeChannel(
                id="200000000000000003", name="vc", type="voice"))
        guild = FakeGuild(
            channels=[FakeChannel(name="ようこそ"),
                      FakeChannel(id="200000000000000002", name="general"),
                      FakeChannel(id="200000000000000003", name="vc",
                                  type="voice")],
            roles=[FakeRole(name="member"),
                   FakeRole(id="600000000000000002", name="運営")])

        guild.members.append(member)
        cases: list[tuple[str, Any]] = [
            ("ready", lambda: fake.dispatch_ready()),
            ("message", lambda: fake.dispatch_message(
                "おはよう", author=member, guild=guild)),
        ]

        def run_slash(command: Any) -> Any:
            # 💡 登録先・文脈・インストール種別に合わせて流す
            target_guild = guild
            if command.guild_ids:
                target_guild = FakeGuild(
                    id=command.guild_ids[0], channels=guild.channels,
                    roles=guild.roles, members=guild.members)
            context = "guild"
            if command.contexts and "guild" not in command.contexts:
                context = command.contexts[0]
            install = "guild"
            if command.installs and "guild" not in command.installs:
                install = "user"
            elif context == "private_channel":
                install = "user"
            return fake.run_command(
                command.qualified_name, _dummy_options(command),
                member=member, guild=target_guild, context=context,
                install=install)

        for command in program.slash_commands():
            cases.append((
                f"command:{command.qualified_name}",
                lambda c=command: run_slash(c)))
            for option in command.options:
                if option.autocomplete is not None:
                    cases.append((
                        f"autocomplete:{command.qualified_name}:"
                        f"{option.name}",
                        lambda c=command, o=option: _AutocompleteResult(
                            fake.autocomplete(
                                c.qualified_name, o.name, "",
                                member=member, guild=guild))))
        for command in program.context_menus:
            cases.append((
                f"{command.kind}:{command.name}",
                lambda c=command: fake.run_context_menu(
                    c.kind, c.name, member=member, guild=guild,
                    context=("guild" if not c.contexts
                             or "guild" in c.contexts
                             else c.contexts[0]),
                    install=("user" if c.installs
                             and "guild" not in c.installs
                             else "guild"))))
        for command in program.prefix_commands:
            cases.append((
                f"prefix:{command.name}",
                lambda c=command: _run_prefix_case(
                    fake, c, member, guild)))
        for decl in program.schedules:
            cases.append((
                f"schedule:{decl.name}",
                lambda d=decl: fake.dispatch_schedule(d.name, guild=guild)))

        def run_reminder(decl: Any) -> Any:
            # 💡 期限切れとして1件入れて発火させる
            payload: dict[str, Any] = {}
            for param_name, type_name in decl.params:
                payload[param_name] = {
                    "string": "テスト", "number": 1,
                    "boolean": False, "list": [],
                    "record": {}, "dict": {}, "datetime": "2026-01-01",
                }.get(type_name, "テスト")
            fake.store.schedule_reminder(
                decl.name, fake.clock.timestamp() - 1,
                guild.id, guild.channels[1].id, member.id, payload,
                guild_name=guild.name,
                channel_name=guild.channels[1].name,
                member_name=member.display_name)
            return fake.dispatch_due_reminders()

        for decl in program.reminders:
            cases.append((
                f"reminder:{decl.name}",
                lambda d=decl: run_reminder(d)))

        try:
            for case_name, run in cases:
                name = f"{label}:{case_name}"
                try:
                    result = run()
                except SabaError as exc:
                    report.cases.append(
                        TestCaseResult(name, False, exc.format()))
                    continue
                except Exception as exc:  # 💡 1件の失敗で全体を止めない
                    report.cases.append(TestCaseResult(
                        name, False,
                        f"{type(exc).__name__}: {exc}"))
                    continue
                missing = [text for text in expectations.get(case_name, [])
                           if text not in _result_text(result)]
                if missing:
                    report.cases.append(TestCaseResult(
                        name, False,
                        "期待した文字列がありません: "
                        + "、".join(missing)))
                else:
                    report.cases.append(TestCaseResult(name, True))
        finally:
            fake.close()
        # 💡 対応するケースが無い期待値はタイプミスとして失敗にする
        known = {case_name for case_name, _run in cases} | {"check"}
        for key in sorted(set(expectations) - known):
            report.cases.append(TestCaseResult(
                f"{label}:expect:{key}", False,
                "対応するテストケースがありません"
                "（期待値のキー名を確認してください）"))
    return report


# 📌 環境診断（saba doctor）
@dataclass(slots=True)
class DoctorCheck:
    name: str
    status: str  # 💡 ok / warn / error
    message: str


def run_doctor(path_text: str = "bot.saba",
               env: Mapping[str, str] | None = None) -> list[DoctorCheck]:
    """接続せずに、実接続で詰まりやすい点を確認する。

    トークンの値は表示しない。
    """
    environ = os.environ if env is None else env
    checks: list[DoctorCheck] = []

    version = sys.version_info
    checks.append(DoctorCheck(
        "Python",
        "ok" if version >= (3, 11) else "error",
        f"{version.major}.{version.minor}.{version.micro}"
        + ("" if version >= (3, 11) else "（3.11以上が必要です）")))

    try:
        import discord  # noqa: F401
        checks.append(DoctorCheck(
            "discord.py", "ok", "入っています"))
    except ImportError:
        checks.append(DoctorCheck(
            "discord.py", "warn",
            "入っていません。実接続には "
            "pip install 'sabalang[discord]' が必要です"
            "（check / test / dry-run には不要です）"))

    path = Path(path_text)
    program = None
    if not path.is_file():
        checks.append(DoctorCheck(
            "Botファイル", "error",
            f"{path} がありません。saba new で作るか、"
            "パスを指定してください"))
    else:
        try:
            program = load_program(path)
            result = check_program(program)
            checks.append(DoctorCheck(
                "Botファイル", "ok",
                f"{path} は検査を通りました"
                f"（コマンド {len(program.all_commands())} 件、"
                f"ハンドラ {len(program.handlers)} 件）"))
            for warning in result.warnings:
                checks.append(DoctorCheck("検査の警告", "warn", warning))
        except SabaError as exc:
            checks.append(DoctorCheck(
                "Botファイル", "error", exc.format()))

    if environ.get("DISCORD_TOKEN"):
        checks.append(DoctorCheck(
            "DISCORD_TOKEN", "ok",
            "設定されています（値は表示しません）"))
    else:
        checks.append(DoctorCheck(
            "DISCORD_TOKEN", "warn",
            "未設定です。実接続のときだけ環境変数で渡してください。"
            "コードやGitへ書かないでください"))

    error_channel = environ.get("SABA_ERROR_CHANNEL_ID", "")
    if not error_channel:
        checks.append(DoctorCheck(
            "エラー通知", "warn",
            "SABA_ERROR_CHANNEL_ID が未設定です。設定すると、"
            "実行時エラーをそのチャンネルへ通知します"))
    elif error_channel.isdigit():
        checks.append(DoctorCheck(
            "エラー通知", "ok",
            "通知先チャンネルが設定されています"))
    else:
        checks.append(DoctorCheck(
            "エラー通知", "error",
            "SABA_ERROR_CHANNEL_ID は数字だけのチャンネルIDに"
            "してください"))

    if program is not None and program.bot is not None:
        privileged = [name for name in program.bot.intents
                      if name in PRIVILEGED_INTENTS]
        if privileged:
            checks.append(DoctorCheck(
                "特権intent", "warn",
                "、".join(privileged)
                + " を使います。Discord開発者ポータル側でも"
                  "有効化してください。無効だと接続時に弾かれます"))
        if any(c.installs and "user" in c.installs
               for c in program.all_commands()):
            checks.append(DoctorCheck(
                "ユーザーインストール", "warn",
                "installs に user を含むコマンドがあります。"
                "Discord開発者ポータルで User Install を有効化し、"
                "インストールリンクの設定を確認してください"))
        if program.bot.sync_mode == "manual":
            checks.append(DoctorCheck(
                "コマンド同期", "warn",
                "command_sync manual のため起動時に同期しません。"
                "変更後は saba sync で同期してください"))
        elif program.bot.sync_mode == "guilds":
            checks.append(DoctorCheck(
                "コマンド同期", "ok",
                "指定サーバーへ同期します（全体への反映は"
                "しません）"))
        for decl in program.schedules:
            if decl.kind == "daily":
                try:
                    ZoneInfo(decl.timezone_name)
                except (ZoneInfoNotFoundError, ValueError):
                    checks.append(DoctorCheck(
                        "タイムゾーン", "error",
                        f"schedule {decl.name} の "
                        f"{decl.timezone_name} を読み込めません"))
        if len(program.source_files) > 1:
            checks.append(DoctorCheck(
                "import", "ok",
                f"{len(program.source_files)} ファイルを読み込み"
                "ました（入口フォルダ配下だけ）"))
        if program.extensions:
            checks.append(DoctorCheck(
                "extension", "ok",
                "、".join(program.extensions)))
        if program.bot.shard_mode:
            checks.append(DoctorCheck(
                "シャーディング", "ok",
                f"{program.bot.shard_mode}"
                + (f" count={program.bot.shard_count}"
                   if program.bot.shard_count else "")
                + (f" ids={program.bot.shard_ids}"
                   if program.bot.shard_ids else "")
                + "。分割配置では各プロセスへ ids の部分集合を"
                  "割り当て、store は共有DBにしてください"))
        shard_env = environ.get("SABA_SHARD_COUNT", "").strip()
        if shard_env and not shard_env.isdigit():
            checks.append(DoctorCheck(
                "SABA_SHARD_COUNT", "error",
                "整数にしてください"))
        log_level = environ.get("SABA_LOG_LEVEL", "").strip()
        if log_level and normalize_level(log_level) is None:
            checks.append(DoctorCheck(
                "SABA_LOG_LEVEL", "error",
                "debug、info、warn、error のどれかにしてください"))
        log_format = environ.get("SABA_LOG_FORMAT", "").strip()
        if log_format and log_format.lower() not in LOG_FORMATS:
            checks.append(DoctorCheck(
                "SABA_LOG_FORMAT", "error",
                "text か json にしてください"))
        if program.bot.http_allow_hosts or \
                program.bot.http_allow_local:
            local_text = (
                "、ローカル許可: "
                + "、".join(program.bot.http_allow_local)
                if program.bot.http_allow_local else "")
            checks.append(DoctorCheck(
                "外部HTTP", "ok",
                "許可先: "
                + ("、".join(program.bot.http_allow_hosts)
                   or "（公開ホストなし）")
                + local_text
                + f"（timeout {program.bot.http_timeout}秒、"
                + f"応答上限 {program.bot.http_max_bytes}バイト、"
                + ("http可" if program.bot.http_allow_http
                   else "httpsのみ（allow_local宛てはhttp可）")
                + "）"))
        # 💡 環境変数とBotオーナーは名前と設定有無だけ出す
        for env_name in program.bot.env_allow:
            override_note = (
                "。共有store側の上書きが有効です"
                if env_name in program.bot.env_override else "")
            if environ.get(env_name):
                checks.append(DoctorCheck(
                    f"env {env_name}", "ok",
                    "設定されています（値は表示しません）"
                    + override_note))
            else:
                checks.append(DoctorCheck(
                    f"env {env_name}", "warn",
                    "未設定です。env() は未設定時の値を返します"
                    + override_note))
        if program.bot.guild_leave:
            checks.append(DoctorCheck(
                "guild_leave", "warn",
                "guild_leave enabled です。leave_guild の明示文で"
                "Bot自身がサーバーから退出できます"))
        if program.bot.owner_env or program.bot.owner_ids:
            owner_count = len(resolve_owner_ids(program, environ))
            if owner_count:
                checks.append(DoctorCheck(
                    "Botオーナー", "ok",
                    f"{owner_count} 件のユーザーIDが有効です"
                    "（値は表示しません）"))
            else:
                checks.append(DoctorCheck(
                    "Botオーナー", "warn",
                    "有効なユーザーIDがありません。"
                    "owner_env の環境変数を確認してください"
                    "（未設定の間は誰もオーナーになれません）"))
        if program.reminders:
            checks.append(DoctorCheck(
                "リマインダー", "ok",
                f"{len(program.reminders)} 件。再起動時に期限切れ"
                f"だった分は {program.bot.reminder_restart} "
                "として扱います"))
        if needs_private_store(program):
            store_text = (environ.get("SABA_STORE_PATH")
                          or str(path.with_suffix(".store.db")))
            store_path = Path(store_text)
            parent = store_path.parent
            if parent.is_dir() and os.access(parent, os.W_OK):
                checks.append(DoctorCheck(
                    "store保存先", "ok",
                    f"{store_path} へ書けます"))
            else:
                checks.append(DoctorCheck(
                    "store保存先", "error",
                    f"{store_path} の置き場所へ書けません。"
                    "フォルダと権限を確認してください"))
            if store_path.is_file() and os.name == "posix":
                mode = stat.S_IMODE(store_path.stat().st_mode)
                if mode & 0o077:
                    checks.append(DoctorCheck(
                        "store権限", "warn",
                        f"{store_path} が所有者以外にも読める"
                        "権限です。chmod 600 を勧めます"))
        shared_fields = shared_store_items(program)
        if shared_fields:
            shared_text = environ.get(
                "SABA_SHARED_STORE_PATH", "").strip()
            if not shared_text:
                checks.append(DoctorCheck(
                    "共有store", "error",
                    "共有対象（" + "、".join(shared_fields)
                    + "）がありますが SABA_SHARED_STORE_PATH が"
                    "未設定です。実接続では --shared-store か"
                    "環境変数で、共有するBot全員に同じSQLite"
                    "ファイルを指定してください"))
            else:
                shared_path = Path(shared_text)
                parent = shared_path.parent
                if parent.is_dir() and os.access(parent, os.W_OK):
                    checks.append(DoctorCheck(
                        "共有store", "ok",
                        f"{shared_path} へ書けます"
                        f"（共有対象: {'、'.join(shared_fields)}）"))
                else:
                    checks.append(DoctorCheck(
                        "共有store", "error",
                        f"{shared_path} の置き場所へ書けません。"
                        "フォルダと権限を確認してください"))
                if shared_path.is_file() and os.name == "posix":
                    mode = stat.S_IMODE(shared_path.stat().st_mode)
                    if mode & 0o077:
                        checks.append(DoctorCheck(
                            "共有store権限", "warn",
                            f"{shared_path} が所有者以外にも読める"
                            "権限です。chmod 600 を勧めます"))

    if program is not None:
        voice_kinds = _program_action_kinds(program)
        if voice_kinds & {"join_voice", "leave_voice", "play", "speak",
                          "pause_playback", "resume_playback",
                          "stop_playback", "start_video",
                          "stop_video"}:
            if shutil.which("ffmpeg"):
                checks.append(DoctorCheck(
                    "ffmpeg", "ok", "入っています（音声再生に必要です）"))
            else:
                checks.append(DoctorCheck(
                    "ffmpeg", "warn",
                    "見つかりません。play / speak の実接続には "
                    "ffmpeg が必要です"))
            try:
                import nacl  # noqa: F401
                checks.append(DoctorCheck(
                    "PyNaCl", "ok", "入っています（VC接続に必要です）"))
            except ImportError:
                checks.append(DoctorCheck(
                    "PyNaCl", "warn",
                    "入っていません。VC接続には "
                    "pip install 'sabalang[discord]' が必要です"))
            try:
                import davey  # noqa: F401
                checks.append(DoctorCheck(
                    "davey", "ok",
                    "入っています（DAVE暗号化音声に必要です）"))
            except ImportError:
                checks.append(DoctorCheck(
                    "davey", "warn",
                    "入っていません。discord.py 2.7.1のVC接続には "
                    "pip install 'sabalang[discord]' が必要です"))
        if program.bot is not None and program.bot.voice_recording:
            checks.append(DoctorCheck(
                "音声録音", "warn",
                "voice_recording enabled です。録音は参加者への"
                "告知（consent_notice）なしでは開始できません。"
                "実接続の受信には対応クライアントが必要です"))
            try:
                from discord.ext import voice_recv  # noqa: F401
                checks.append(DoctorCheck(
                    "discord-ext-voice-recv", "ok",
                    "入っています（音声受信に必要です）"))
            except ImportError:
                checks.append(DoctorCheck(
                    "discord-ext-voice-recv", "warn",
                    "入っていません。音声受信には "
                    "pip install 'sabalang[voice-recv]' が必要です"))
        if voice_kinds & {"transcribe_file", "start_recording"}:
            stt_format = str(
                environ.get("SABA_STT_FORMAT", "") or "").strip()
            stt_timeout = str(
                environ.get("SABA_STT_TIMEOUT", "") or "").strip()
            timeout_ok = True
            if stt_timeout:
                try:
                    timeout_ok = 1 <= float(stt_timeout) <= 600
                except ValueError:
                    timeout_ok = False
            if stt_format.lower() not in {"", "openai", "whisper"}:
                checks.append(DoctorCheck(
                    "文字起こしエンジン", "error",
                    "SABA_STT_FORMAT は openai か whisper に"
                    "してください"))
            elif not timeout_ok:
                checks.append(DoctorCheck(
                    "文字起こしエンジン", "error",
                    "SABA_STT_TIMEOUT は1〜600秒の数値に"
                    "してください"))
            elif environ.get("SABA_STT_COMMAND") or environ.get(
                    "SABA_STT_URL"):
                checks.append(DoctorCheck(
                    "文字起こしエンジン", "ok",
                    "設定されています（値は表示しません）"))
            else:
                checks.append(DoctorCheck(
                    "文字起こしエンジン", "warn",
                    "文字起こしを使いますが未設定です。"
                    "Whisper互換エンジンなら SABA_STT_URL、"
                    "外部コマンドなら SABA_STT_COMMAND を"
                    "設定してください"))
        if voice_kinds & {"process_image", "overlay_image",
                          "make_image", "frame_image"}:
            try:
                import PIL  # noqa: F401
                checks.append(DoctorCheck(
                    "Pillow", "ok",
                    "入っています（PNG以外の画像処理に使います）"))
            except ImportError:
                checks.append(DoctorCheck(
                    "Pillow", "warn",
                    "入っていません。PNGの生成・加工は標準"
                    "ライブラリで動きますが、PNG以外には "
                    "pip install 'sabalang[image]' が必要です"))
        if "speak" in voice_kinds:
            if environ.get("SABA_TTS_COMMAND") or environ.get(
                    "SABA_TTS_URL"):
                checks.append(DoctorCheck(
                    "読み上げエンジン", "ok",
                    "設定されています（値は表示しません）"))
            else:
                checks.append(DoctorCheck(
                    "読み上げエンジン", "warn",
                    "speak を使いますが未設定です。"
                    "VOICEVOX互換エンジンなら SABA_TTS_URL"
                    "（例: http://127.0.0.1:50021）、外部コマンドなら"
                    "SABA_TTS_COMMAND を設定してください"))

    env_file = path.parent / ".env"
    if env_file.is_file():
        message = (".env があります。Gitへ入れないでください"
                   "（.gitignore へ入れてください）")
        if os.name == "posix" and stat.S_IMODE(
                env_file.stat().st_mode) & 0o077:
            message += "。所有者以外にも読める権限なので chmod 600 を勧めます"
        checks.append(DoctorCheck(".env", "warn", message))
    return checks


def _program_action_kinds(program: Any) -> set[str]:
    """プログラム中の管理・音声操作の種類を集める。"""
    bodies = [h.body for h in program.handlers]
    bodies.extend(c.body for c in program.all_commands())
    bodies.extend(d.body for d in program.schedules)
    bodies.extend(f.body for f in program.functions)
    bodies.extend(d.body for d in program.reminders)
    kinds: set[str] = set()
    stack: list[Any] = [stmt for body in bodies for stmt in body]
    seen: set[int] = set()
    while stack:
        node = stack.pop()
        if id(node) in seen:
            continue
        seen.add(id(node))
        kind = getattr(node, "kind", None)
        if isinstance(kind, str):
            kinds.add(kind)
        func = getattr(node, "func", None)
        func_name = getattr(func, "name", None)
        if isinstance(func_name, str):
            kinds.add(func_name)
        # 💡 構文木ノードは __slots__ のため _fields から辿る
        if hasattr(node, "_fields"):
            values = [getattr(node, name) for name in node._fields]
        elif hasattr(node, "__dict__"):
            values = list(vars(node).values())
        else:
            values = []
        for value in values:
            if isinstance(value, list):
                stack.extend(value)
            elif isinstance(value, dict):
                stack.extend(value.values())
            elif hasattr(value, "_fields") or hasattr(value, "__dict__"):
                stack.append(value)
    return kinds


# 📌 エラー通知の抑制
class ErrorNotifier:
    """同じエラー通知を短時間に繰り返さないための判定。"""
    __slots__ = ('channel_id', 'interval_seconds', '_last_sent')

    def __init__(self, channel_id: str = "",
                 interval_seconds: float = 60.0) -> None:
        self.channel_id = channel_id.strip()
        self.interval_seconds = interval_seconds
        self._last_sent: dict[str, float] = {}

    @classmethod
    def from_env(cls, env: Mapping[str, str] | None = None,
                 interval_seconds: float = 60.0) -> "ErrorNotifier":
        environ = os.environ if env is None else env
        return cls(environ.get("SABA_ERROR_CHANNEL_ID", ""),
                   interval_seconds)

    @property
    def enabled(self) -> bool:
        return self.channel_id.isdigit()

    def should_notify(self, key: str,
                      now: float | None = None) -> bool:
        if not self.enabled:
            return False
        moment = time.monotonic() if now is None else now
        last = self._last_sent.get(key)
        if last is not None and moment - last < self.interval_seconds:
            return False
        self._last_sent[key] = moment
        return True


def format_error_notice(label: str, error_text: str,
                        limit: int = 1900) -> str:
    """通知文を作る。長すぎる場合は切り詰める。"""
    text = f"⚠️ SabaLang エラー（{label}）\n{error_text}"
    if len(text) > limit:
        text = text[:limit - 1] + "…"
    return text


# 📌 再接続の案内
def disconnect_guidance() -> str:
    return ("Discordとの接続が切れました。discord.py が自動で"
            "再接続を試みます。しばらく戻らない場合は、"
            "ネットワーク、トークンの有効性、開発者ポータルの"
            "intent 設定を確認してください。")


def reconnect_guidance(count: int) -> str:
    return (f"Discordへ再接続しました（{count}回目）。"
            "定時実行の取りこぼしは再実行せず、次回から数えます。"
            "永続部品はそのまま使えます。")
