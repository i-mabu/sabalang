# 📌 CLI
"""saba コマンド。"""

import argparse
import os
import sys
from pathlib import Path

from . import __version__
from .checker import check_program
from .errors import SabaError
from .fake import FakeDiscord, FakeMember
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
        f"ハンドラ {len(program.handlers)} 件）"
    )
    return 0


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
            print(f"on {handler.event}")
        fake = FakeDiscord(program)
        result = fake.dispatch_ready()
        for action in result.actions:
            print(f"[ready:{action.kind}] {action.text}")
        if args.message is not None:
            result = fake.dispatch_message(args.message)
            for action in result.actions:
                print(f"[message:{action.kind}] {action.text}")
            if not result.actions:
                print("[message] 返信はありませんでした。")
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
                from .fake import FakeChannel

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
            result = fake.run_command(args.command, options)
            for action in result.actions:
                suffix = " (ephemeral)" if action.ephemeral else ""
                print(f"[command:{action.kind}] {action.text}{suffix}")
            if not result.actions:
                print("[command] 返信はありませんでした。")
        return 0

    token = os.environ.get("DISCORD_TOKEN", "")
    if not token:
        raise SabaError(
            "環境変数 DISCORD_TOKEN が設定されていません。"
            "トークンはコードへ書かず、環境変数で渡してください。"
        )
    from .discord_adapter import run_bot

    run_bot(program, token)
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
