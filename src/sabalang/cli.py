# 📌 CLI
"""saba コマンド。"""

import argparse
import os
import sys
from pathlib import Path

from . import __version__
from .checker import check_program
from .errors import SabaError
from .fake import FakeChannel, FakeDiscord, FakeGuild, FakeMember, FakeRole
from .parser import parse_source


def _load(path_text: str):
    path = Path(path_text)
    if not path.is_file():
        raise SabaError(f"ファイル {path_text} が見つかりません。")
    source = path.read_text(encoding="utf-8")
    program = parse_source(source, str(path))
    result = check_program(program)
    for warning in result.warnings:
        print(f"警告: {warning}", file=sys.stderr)
    return program


def _parse_option_value(text: str):
    # 💡 --option key=value の値を軽く型変換する
    if text in {"true", "false"}:
        return text == "true"
    try:
        return int(text)
    except ValueError:
        pass
    try:
        return float(text)
    except ValueError:
        return text


def _cmd_check(args: argparse.Namespace) -> int:
    program = _load(args.file)
    assert program.bot is not None
    print(
        f"OK: {program.bot.name}"
        f"（コマンド {len(program.commands)} 件、"
        f"ハンドラ {len(program.handlers)} 件、"
        f"モーダル {len(program.modals)} 件、"
        f"store {len(program.stores)} 件、"
        f"schedule {len(program.schedules)} 件）"
    )
    return 0


def _print_actions(label: str, result) -> None:
    for action in result.actions:
        suffix = " (ephemeral)" if action.ephemeral else ""
        target = getattr(action.target, "name", "") if action.target else ""
        reason = f" reason={action.reason}" if action.reason else ""
        print(f"[{label}:{action.kind}] {target} {action.text}{suffix}"
              f"{reason}".replace("  ", " "))
        for embed in action.embeds:
            title = embed.get("title", "")
            description = embed.get("description", "")
            print(f"[{label}:embed] {title} {description}".rstrip())
        for component in action.components:
            if component["kind"] == "button":
                print(f"[{label}:button] {component['id']}: "
                      f"{component.get('label', '')}")
            else:
                options = ", ".join(
                    option["value"] for option in component.get("options", []))
                print(f"[{label}:select] {component['id']}: {options}")
        if action.modal is not None:
            print(f"[{label}:modal] {action.modal['id']}: "
                  f"{action.modal['title']}")
    if not result.actions:
        print(f"[{label}] 返信はありませんでした。")


def _cmd_run(args: argparse.Namespace) -> int:
    program = _load(args.file)
    assert program.bot is not None

    if args.dry_run:
        print("dry-run: Discordへ接続しません。")
        print(f"Bot: {program.bot.name}")
        intents = ", ".join(program.bot.intents) or "なし"
        print(f"intents: {intents}")
        for command in program.commands:
            print(f"command /{command.name}: {command.description}")
        for handler in program.handlers:
            suffix = f" {handler.target_id}" if handler.target_id else ""
            print(f"on {handler.event}{suffix}")
        for modal in program.modals:
            print(f"modal {modal.id}: {modal.title}")
        for decl in program.stores:
            fields = ", ".join(
                f"{f.name}: {f.type_name}" for f in decl.fields)
            print(f"store {decl.scope}: {fields}")
        for decl in program.schedules:
            if decl.kind == "daily":
                timing = f"daily at {decl.time_text} {decl.timezone_name}"
            else:
                timing = f"every {decl.interval_seconds} seconds"
            scope = "per guild" if decl.per_guild else "global"
            print(f"schedule {decl.name}: {timing} ({scope})")
        # 💡 dry-run は既定でメモリ内。--store 指定時だけ永続化する
        fake = FakeDiscord(program, store_path=args.store)
        result = fake.dispatch_ready()
        _print_actions("ready", result)
        if args.message is not None:
            result = fake.dispatch_message(args.message)
            _print_actions("message", result)
        if args.command is not None:
            options = {}
            for item in args.option or []:
                if "=" not in item:
                    raise SabaError(
                        "--option は key=value の形で書いてください。"
                    )
                key, value = item.split("=", 1)
                options[key] = _parse_option_value(value)
            # 💡 member / channel オプションは偽オブジェクトで補う
            command = next(
                (c for c in program.commands if c.name == args.command), None
            )
            if command is not None:
                for option in command.options:
                    if option.name in options:
                        if option.type_name == "member":
                            options[option.name] = FakeMember(
                                name=str(options[option.name])
                            )
                        elif option.type_name == "channel":
                            options[option.name] = FakeChannel(
                                name=str(options[option.name])
                            )
                        elif option.type_name == "role":
                            options[option.name] = FakeRole(
                                name=str(options[option.name])
                            )
                        elif option.type_name == "user":
                            options[option.name] = FakeMember(
                                name=str(options[option.name])
                            )
            result = fake.run_command(
                args.command, options,
                member=FakeMember(permissions={
                    "kick_members", "ban_members", "moderate_members",
                    "manage_roles", "manage_channels",
                    "manage_messages", "manage_guild"}),
                guild=FakeGuild(channels=[
                    FakeChannel(name="ようこそ"), FakeChannel(
                        id="200000000000000002", name="general")],
                    roles=[FakeRole(name="member"), FakeRole(
                        id="600000000000000002", name="運営")]))
            _print_actions("command", result)
        if args.button is not None:
            _print_actions("button", fake.dispatch_button(args.button))
        if args.select is not None:
            if "=" not in args.select:
                raise SabaError("--select は id=value の形で書いてください。")
            select_id, value = args.select.split("=", 1)
            _print_actions(
                "select", fake.dispatch_select(select_id, value.split(",")))
        if args.modal is not None:
            fields = {}
            for item in args.field or []:
                if "=" not in item:
                    raise SabaError("--field は key=value の形で書いてください。")
                key, value = item.split("=", 1)
                fields[key] = value
            _print_actions("modal", fake.submit_modal(args.modal, fields))
        if args.event is not None:
            guild = FakeGuild(channels=[
                FakeChannel(name="ようこそ"), FakeChannel(
                    id="200000000000000002", name="general")],
                roles=[FakeRole(name="member"), FakeRole(
                    id="600000000000000002", name="運営")])
            member = FakeMember(permissions={
                "kick_members", "ban_members", "moderate_members",
                "manage_roles", "manage_channels", "manage_messages"})
            dispatchers = {
                "member_join": lambda: fake.dispatch_member_join(
                    member, guild),
                "member_leave": lambda: fake.dispatch_member_leave(
                    member, guild),
                "message_edit": lambda: fake.dispatch_message_edit(
                    "前", "後", author=member, guild=guild),
                "message_delete": lambda: fake.dispatch_message_delete(
                    "消えた", author=member, guild=guild),
                "reaction_add": lambda: fake.dispatch_reaction_add(
                    args.emoji, member=member, guild=guild),
                "reaction_remove": lambda: fake.dispatch_reaction_remove(
                    args.emoji, member=member, guild=guild),
                "voice_state": lambda: fake.dispatch_voice_state(
                    member, after_channel=FakeChannel(
                        name="vc", type="voice"), guild=guild),
                "channel_create": lambda: fake.dispatch_channel_create(
                    guild=guild),
                "channel_delete": lambda: fake.dispatch_channel_delete(
                    guild=guild),
                "role_create": lambda: fake.dispatch_role_create(
                    guild=guild),
                "role_delete": lambda: fake.dispatch_role_delete(
                    guild=guild),
                "guild_join": lambda: fake.dispatch_guild_join(guild),
                "guild_leave": lambda: fake.dispatch_guild_leave(guild),
            }
            if args.event not in dispatchers:
                raise SabaError(
                    "--event は " + "、".join(dispatchers)
                    + " のどれかです。")
            _print_actions(args.event, dispatchers[args.event]())
        if args.schedule is not None:
            guild = FakeGuild(channels=[
                FakeChannel(name="ようこそ"), FakeChannel(
                    id="200000000000000002", name="general")],
                roles=[FakeRole(name="member")])
            _print_actions(
                "schedule",
                fake.dispatch_schedule(args.schedule, guild=guild))
        fake.close()
        return 0

    token = os.environ.get("DISCORD_TOKEN", "")
    if not token:
        raise SabaError(
            "環境変数 DISCORD_TOKEN が設定されていません。"
            "トークンはコードへ書かず、環境変数で渡してください。"
        )
    from .discord_adapter import run_bot

    # 💡 保存先の既定は .saba ファイルの隣（例: bot.store.db）
    store_path = args.store or str(
        Path(args.file).with_suffix(".store.db"))
    run_bot(program, token, store_path=store_path)
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="saba",
        description="SabaLang: Discordbot専用言語",
    )
    parser.add_argument(
        "--version", action="version", version=f"saba {__version__}"
    )
    sub = parser.add_subparsers(dest="subcommand")

    check = sub.add_parser("check", help="接続せずに構文と定義を検査する")
    check.add_argument("file", help=".saba ファイル")

    run = sub.add_parser("run", help="Botを実行する")
    run.add_argument("file", help=".saba ファイル")
    run.add_argument(
        "--dry-run",
        action="store_true",
        help="Discordへ接続せず、定義と送信予定を表示する",
    )
    run.add_argument(
        "--message",
        default=None,
        help="dry-runで流すメッセージ本文",
    )
    run.add_argument(
        "--command",
        default=None,
        help="dry-runで実行するコマンド名",
    )
    run.add_argument(
        "--option",
        action="append",
        default=None,
        help="dry-runのコマンドオプション（key=value、複数可）",
    )
    run.add_argument("--button", default=None,
                     help="dry-runで押すボタンID")
    run.add_argument("--select", default=None,
                     help="dry-runの選択（id=value、複数値はカンマ区切り）")
    run.add_argument("--modal", default=None,
                     help="dry-runで送信するモーダルID")
    run.add_argument("--field", action="append", default=None,
                     help="dry-runのモーダル項目（key=value、複数可）")
    run.add_argument("--event", default=None,
                     help="dry-runで流す追加イベント名")
    run.add_argument("--emoji", default="📌",
                     help="dry-runのリアクション絵文字")
    run.add_argument("--schedule", default=None,
                     help="dry-runで手動実行する schedule 名")
    run.add_argument("--store", default=None,
                     help="store の保存先ファイル（SQLite）。"
                          "dry-runでは指定時だけ永続化する")
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if args.subcommand is None:
        parser.print_help()
        return 0
    try:
        if args.subcommand == "check":
            return _cmd_check(args)
        if args.subcommand == "run":
            return _cmd_run(args)
    except SabaError as exc:
        print(f"エラー: {exc.format()}", file=sys.stderr)
        return 1
    except BrokenPipeError:
        return 0
    parser.print_help()
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
