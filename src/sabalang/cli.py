# 📌 CLI
"""saba コマンド。"""

import argparse
import json
import os
import sys
from pathlib import Path

from . import __version__
from .errors import SabaError, suggestion_suffix

# 💡 重い部品はサブコマンド実行時に読み込む（--version や
# 💡 --help、check の起動を軽くするため）。下の2つは引数候補
# 💡 表示用で、ops.TEMPLATE_NAMES / recompile.TARGETS と同じ並び
TEMPLATE_NAMES = ("minimal", "greeting", "points")
TARGETS = ("python", "node", "typescript", "go", "csharp", "java",
           "rust")


# 📌 CLIサブコマンド（打ち間違い候補用）
SUBCOMMANDS = (
    "check", "compile", "recompile", "new", "test", "doctor",
    "sync", "import-store", "reference", "format", "lsp", "run",
    "voice-sidecar", "self-update",
)


def _load(path_text: str):
    from .checker import check_program
    from .loader import load_program

    # 💡 import を解決して読み込む
    program = load_program(path_text)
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
        f"（コマンド {len(program.all_commands())} 件、"
        f"ハンドラ {len(program.handlers)} 件、"
        f"モーダル {len(program.modals)} 件、"
        f"store {len(program.stores)} 件、"
        f"schedule {len(program.schedules)} 件、"
        f"reminder {len(program.reminders)} 件、"
        f"extension {len(program.extensions)} 件、"
        f"ファイル {len(program.source_files)} 件）"
    )
    return 0


def _cmd_compile(args: argparse.Namespace) -> int:
    from .ir import compile_program

    # 💡 Java方式の中間表現をJSONで出す
    program = _load(args.file)
    text = json.dumps(compile_program(program),
                      ensure_ascii=False, indent=2)
    if args.out:
        from pathlib import Path as _Path
        _Path(args.out).write_text(text + "\n", encoding="utf-8")
        print(f"中間表現を書き出しました: {args.out}")
    else:
        print(text)
    return 0


def _cmd_recompile(args: argparse.Namespace) -> int:
    from .recompile import recompile

    # 💡 主要言語のプロジェクトへ再コンパイルする
    program = _load(args.file)
    written = recompile(program, Path(args.file).name, args.to,
                        args.out, force=args.force)
    print(f"再コンパイルしました: {args.out}（{args.to}）")
    for path in written:
        print(f"  {path}")
    print("実行手順は生成先の README.md を見てください。")
    return 0


def _print_actions(label: str, result) -> None:
    for action in result.actions:
        # 💡 silent送信は表示でも分かるようにする
        suffix = " (ephemeral)" if action.ephemeral else ""
        if getattr(action, "silent", False):
            suffix += " (silent)"
        target = getattr(action.target, "name", "") if action.target else ""
        reason = f" reason={action.reason}" if action.reason else ""
        print(f"[{label}:{action.kind}] {target} {action.text}{suffix}"
              f"{reason}".replace("  ", " "))
        for embed in action.embeds:
            title = embed.get("title", "")
            description = embed.get("description", "")
            print(f"[{label}:embed] {title} {description}".rstrip())
        payload = getattr(action, "payload", None) or {}
        for entry in payload.get("attachments", []) or []:
            print(f"[{label}:attach] {entry.get('filename', '')}")
        for sticker in payload.get("stickers", []) or []:
            print(f"[{label}:sticker] "
                  f"{getattr(sticker, 'name', sticker)}")
        for url in payload.get("media_urls", []) or []:
            print(f"[{label}:media] {url}")
        if action.poll is not None:
            print(f"[{label}:poll] {action.poll['question']}")
        if action.layout is not None:
            print(f"[{label}:layout] Components V2")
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
    from .commands import sync_plan
    from .fake import (
        FakeAttachment,
        FakeChannel,
        FakeDiscord,
        FakeGuild,
        FakeMember,
        FakeMentionable,
        FakeRole,
    )
    from .store import has_shared_store

    if args.watch and args.dry_run:
        raise SabaError(
            "--watch は実接続のときだけ使えます。"
            "dry-run では使えません。")
    program = _load(args.file)
    assert program.bot is not None

    if args.dry_run:
        print("dry-run: Discordへ接続しません。")
        print(f"Bot: {program.bot.name}")
        intents = ", ".join(program.bot.intents) or "なし"
        print(f"intents: {intents}")
        for command in program.slash_commands():
            print(f"command /{command.qualified_name}: "
                  f"{command.description}")
        for command in program.context_menus:
            kind = "user" if command.kind == "context_user" else "message"
            print(f"context_menu {kind} {command.name}")
        for command in program.prefix_commands:
            prefix = command.prefix or program.bot.prefix or ""
            print(f"prefix_command {prefix}{command.name}: "
                  f"{command.description}")
        plan = sync_plan(program)
        print(f"command_sync: {plan['mode']}")
        if plan["global"]:
            print("  global: " + ", ".join(plan["global"]))
        for guild_id, names in plan["guilds"].items():
            print(f"  guild {guild_id}: " + ", ".join(names))
        for handler in program.handlers:
            suffix = f" {handler.target_id}" if handler.target_id else ""
            print(f"on {handler.event}{suffix}")
        for modal in program.modals:
            print(f"modal {modal.id}: {modal.title}")
        for decl in program.stores:
            fields = ", ".join(
                f"{f.name}: {f.type_name}"
                + (" shared" if decl.is_shared(f) else "")
                for f in decl.fields)
            print(f"store {decl.scope}: {fields}")
        for decl in program.histories:
            print(f"history {decl.name}: limit {decl.limit}"
                  + (" shared" if decl.shared else ""))
        if has_shared_store(program):
            # 💡 dry-run は既定でメモリ内共有。--shared-store で
            # 💡 実際の共有ファイルへつなげる
            print("shared store: "
                  + (args.shared_store or "メモリ内（dry-run）"))
        for decl in program.schedules:
            if decl.kind == "daily":
                timing = f"daily at {decl.time_text} {decl.timezone_name}"
            else:
                timing = f"every {decl.interval_seconds} seconds"
            scope = "per guild" if decl.per_guild else "global"
            print(f"schedule {decl.name}: {timing} ({scope})")
        for decl in program.reminders:
            params = ", ".join(name for name, _t in decl.params)
            print(f"reminder {decl.name}({params})")
        print(f"timezone: {program.bot.timezone_name}")
        if program.bot.shard_mode:
            print(
                f"sharding: {program.bot.shard_mode}"
                f" count={program.bot.shard_count}"
                f" ids={program.bot.shard_ids}")
        print(
            f"logging: level={args.log_level or program.bot.log_level}"
            f" format={args.log_format or program.bot.log_format}")
        if program.bot.http_allow_hosts or \
                program.bot.http_allow_local:
            print(
                "http allow: "
                + ", ".join(program.bot.http_allow_hosts)
                + (" allow_local: "
                   + ", ".join(program.bot.http_allow_local)
                   if program.bot.http_allow_local else "")
                + f" timeout={program.bot.http_timeout}"
                + f" max_bytes={program.bot.http_max_bytes}")
        if program.bot.env_allow:
            # 💡 名前だけ出し、値は出さない。dry-run では未設定扱い
            print("env allow: " + ", ".join(program.bot.env_allow))
        if program.bot.env_override:
            print("env override: "
                  + ", ".join(program.bot.env_override))
        if program.bot.guild_leave:
            print("guild_leave: enabled（退出は明示文だけ）")
        if (program.bot.speech_max_chars != 200
                or program.bot.speech_on_exceed != "error"):
            print(f"speech: max_chars="
                  f"{program.bot.speech_max_chars} "
                  f"on_exceed={program.bot.speech_on_exceed}")
        if program.bot.execution_log:
            print("execution_log: enabled")
        if program.bot.external_commands:
            print("external_commands: " + ", ".join(
                entry.name
                for entry in program.bot.external_commands))
        if program.bot.owner_env or program.bot.owner_ids:
            print("bot owner: 設定あり（値は表示しません）")
        if program.extensions:
            print("extensions: " + ", ".join(program.extensions))
        if len(program.source_files) > 1:
            print("files: " + ", ".join(program.source_files))
        # 💡 dry-run は既定でメモリ内。--store / --shared-store
        # 💡 指定時だけ永続化する
        fake = FakeDiscord(program, store_path=args.store,
                           shared_store_path=args.shared_store)
        result = fake.dispatch_ready()
        _print_actions("ready", result)
        if args.message is not None:
            result = fake.dispatch_message(args.message, dm=args.dm)
            _print_actions("message", result)
        if args.command is not None and args.autocomplete is None:
            options = {}
            for item in args.option or []:
                if "=" not in item:
                    raise SabaError(
                        "--option は key=value の形で書いてください。"
                    )
                key, value = item.split("=", 1)
                options[key] = _parse_option_value(value)
            # 💡 member / channel オプションは偽オブジェクトで補う
            command = fake.find_command(args.command)
            if command is not None:
                for option in command.options:
                    if option.name in options:
                        if option.type_name == "member":
                            options[option.name] = FakeMember(
                                name=str(options[option.name])
                            )
                        elif option.type_name in {
                                "channel", "text_channel"}:
                            options[option.name] = FakeChannel(
                                name=str(options[option.name])
                            )
                        elif option.type_name == "voice_channel":
                            options[option.name] = FakeChannel(
                                name=str(options[option.name]),
                                type="voice"
                            )
                        elif option.type_name == "role":
                            options[option.name] = FakeRole(
                                name=str(options[option.name])
                            )
                        elif option.type_name == "user":
                            options[option.name] = FakeMember(
                                name=str(options[option.name])
                            )
                        elif option.type_name == "mentionable":
                            options[option.name] = (
                                FakeMentionable.from_member(FakeMember(
                                    name=str(options[option.name]))))
                        elif option.type_name == "attachment":
                            options[option.name] = FakeAttachment(
                                filename=str(options[option.name]))
            result = fake.run_command(
                args.command, options,
                member=FakeMember(permissions={
                    "kick_members", "ban_members", "moderate_members",
                    "manage_roles", "manage_channels",
                    "manage_messages", "manage_guild",
                    "connect", "speak", "read_message_history",
                    "send_polls", "manage_nicknames",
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
                        id="200000000000000003", name="vc", type="voice")),
                guild=FakeGuild(channels=[
                    FakeChannel(name="ようこそ"), FakeChannel(
                        id="200000000000000002", name="general"),
                    FakeChannel(id="200000000000000003", name="vc",
                                type="voice")],
                    roles=[FakeRole(name="member"), FakeRole(
                        id="600000000000000002", name="運営")]),
                dm=args.dm, install=args.install)
            _print_actions("command", result)
        if args.context_user is not None:
            result = fake.run_context_menu(
                "user", args.context_user, dm=args.dm,
                install=args.install)
            _print_actions("context_user", result)
        if args.context_message is not None:
            result = fake.run_context_menu(
                "message", args.context_message, dm=args.dm,
                install=args.install)
            _print_actions("context_message", result)
        if args.autocomplete is not None:
            if args.command is None or "=" not in args.autocomplete:
                raise SabaError(
                    "--autocomplete は --command と一緒に "
                    "option=入力中 の形で書いてください。")
            option_name, current = args.autocomplete.split("=", 1)
            choices = fake.autocomplete(
                args.command, option_name, current)
            for choice in choices:
                print(f"[autocomplete] {choice['name']} "
                      f"({choice['value']})")
            if not choices:
                print("[autocomplete] 候補はありませんでした。")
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
            decl = next(
                (m for m in program.modals if m.id == args.modal), None)
            kinds = {f.name: f.kind for f in decl.fields} if decl else {}
            for item in args.field or []:
                if "=" not in item:
                    raise SabaError("--field は key=value の形で書いてください。")
                key, value = item.split("=", 1)
                # 💡 ファイル欄はファイル名として受け取る（dry-run 用）
                if kinds.get(key) == "file_upload":
                    fields[key] = [FakeAttachment(filename=value)]
                elif kinds.get(key) not in (None, "text"):
                    fields[key] = value.split(",") if value else []
                else:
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
                "manage_roles", "manage_channels", "manage_messages",
                "connect", "speak", "read_message_history",
                "send_polls", "manage_nicknames",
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
                "message_bulk_delete": lambda: (
                    fake.dispatch_message_bulk_delete(guild=guild)),
                "thread_create": lambda: fake.dispatch_thread_create(
                    guild=guild),
                "thread_delete": lambda: fake.dispatch_thread_delete(
                    guild=guild),
                "thread_member_join": lambda: (
                    fake.dispatch_thread_member_join(
                        member, guild=guild)),
                "thread_member_leave": lambda: (
                    fake.dispatch_thread_member_leave(
                        member, guild=guild)),
                "invite_create": lambda: fake.dispatch_invite_create(
                    guild=guild),
                "invite_delete": lambda: fake.dispatch_invite_delete(
                    guild=guild),
                "emoji_update": lambda: fake.dispatch_emoji_update(
                    guild=guild),
                "sticker_update": lambda: fake.dispatch_sticker_update(
                    guild=guild),
                "presence_update": lambda: (
                    fake.dispatch_presence_update(member, guild=guild)),
                "typing_start": lambda: fake.dispatch_typing_start(
                    member, guild=guild),
                "webhook_update": lambda: fake.dispatch_webhook_update(
                    guild=guild),
                "scheduled_event_create": lambda: (
                    fake.dispatch_scheduled_event_create(guild=guild)),
                "scheduled_event_delete": lambda: (
                    fake.dispatch_scheduled_event_delete(guild=guild)),
                "scheduled_event_start": lambda: (
                    fake.dispatch_scheduled_event_start(guild=guild)),
                "scheduled_event_end": lambda: (
                    fake.dispatch_scheduled_event_end(guild=guild)),
                "automod_rule_create": lambda: (
                    fake.dispatch_automod_rule_create(guild=guild)),
                "automod_rule_delete": lambda: (
                    fake.dispatch_automod_rule_delete(guild=guild)),
                "automod_execution": lambda: (
                    fake.dispatch_automod_execution(
                        member=member, guild=guild)),
                "audit_log_create": lambda: (
                    fake.dispatch_audit_log_create(
                        member=member, guild=guild)),
                "disconnect": lambda: fake.dispatch_disconnect(),
                "reconnect": lambda: fake.dispatch_reconnect(),
            }
            if args.event not in dispatchers:
                raise SabaError(
                    "--event は " + "、".join(dispatchers)
                    + " のどれかです。")
            _print_actions(args.event, dispatchers[args.event]())
        if args.finish_playback:
            _print_actions("playback_end", fake.finish_playback())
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
    run_bot(program, token, store_path=store_path,
            shared_store_path=args.shared_store,
            watch=args.watch, log_level=args.log_level,
            log_format=args.log_format)
    return 0



def _cmd_sync(args: argparse.Namespace) -> int:
    from .commands import sync_plan

    program = _load(args.file)
    plan = sync_plan(program)
    print(f"command_sync: {plan['mode']}")
    if plan["global"]:
        print("  global: " + ", ".join(plan["global"]))
    for guild_id, names in plan["guilds"].items():
        print(f"  guild {guild_id}: " + ", ".join(names))
    if args.dry_run:
        print("dry-run: Discordへ接続しません。")
        return 0
    token = os.environ.get("DISCORD_TOKEN", "")
    if not token:
        raise SabaError(
            "環境変数 DISCORD_TOKEN が設定されていません。"
            "トークンはコードへ書かず、環境変数で渡してください。")
    from .discord_adapter import run_bot

    store_path = str(Path(args.file).with_suffix(".store.db"))
    run_bot(program, token, store_path=store_path,
            shared_store_path=args.shared_store, sync_only=True)
    print("コマンド同期が終わりました。")
    return 0


def _cmd_import_store(args: argparse.Namespace) -> int:
    from .migrate import import_rows, load_import_rows
    from .store import MemoryStore, SqliteStore

    program = _load(args.file)
    rows = load_import_rows(
        args.source, table=args.table or "", scope=args.scope or "",
        field_name=args.field or "", id_column=args.id_column or "",
        value_column=args.value_column or "")
    store_path = args.store or str(
        Path(args.file).with_suffix(".store.db"))
    # 💡 dry-run では保存先ファイルを作らない
    store = MemoryStore() if args.dry_run else SqliteStore(store_path)
    shared_store = None
    if args.shared_store:
        shared_store = (MemoryStore() if args.dry_run
                        else SqliteStore(args.shared_store))
    try:
        report = import_rows(
            program, rows, store, shared_store,
            overwrite=args.overwrite, dry_run=args.dry_run)
    finally:
        store.close()
        if shared_store is not None:
            shared_store.close()
    label = "dry-run（書き込みなし）" if args.dry_run else "取り込み"
    print(f"{label}: 全{report.total}件、"
          f"取り込み{report.imported}件、"
          f"既存のため見送り{report.skipped_existing}件")
    for name in sorted(report.fields):
        print(f"  {name}: {report.fields[name]}件")
    if not args.dry_run:
        print(f"保存先: {store_path}")
    return 0


def _cmd_new(args: argparse.Namespace) -> int:
    from .ops import create_project

    created = create_project(args.name, args.template, force=args.force)
    print(f"{args.name} を作りました（テンプレート: {args.template}）。")
    for path in created:
        print(f"  {path}")
    print("次に:")
    print(f"  cd {args.name}")
    print("  saba check bot.saba")
    print("  saba test .")
    print("  saba doctor bot.saba")
    return 0


def _cmd_test(args: argparse.Namespace) -> int:
    from .ops import run_tests

    report = run_tests(args.path)
    for case in report.cases:
        if case.ok:
            print(f"OK   {case.name}")
        else:
            print(f"失敗 {case.name}: {case.detail}")
    print(f"{report.passed} 件成功、{report.failed} 件失敗"
          f"（全 {len(report.cases)} 件）")
    return 0 if report.failed == 0 else 1


def _cmd_doctor(args: argparse.Namespace) -> int:
    from .ops import run_doctor

    checks = run_doctor(args.file)
    marks = {"ok": "OK  ", "warn": "警告", "error": "失敗"}
    for check in checks:
        print(f"[{marks[check.status]}] {check.name}: {check.message}")
    errors = sum(1 for check in checks if check.status == "error")
    warnings = sum(1 for check in checks if check.status == "warn")
    print(f"エラー {errors} 件、警告 {warnings} 件")
    return 1 if errors else 0



def _cmd_reference(args: argparse.Namespace) -> int:
    from .reference import (
        format_entry,
        not_found_message,
        reference_kinds,
        search_reference,
    )

    # 💡 名前から使い方を引く。引数なしでは分類の一覧を出す
    if not args.query and not args.kind:
        print("分類（--kind で絞れます）:")
        for kind, count in reference_kinds():
            print(f"  {kind}: {count} 件")
        print("例: saba reference reply / saba reference --kind 組み込み")
        return 0
    kinds = [kind for kind, _count in reference_kinds()]
    if args.kind and args.kind not in kinds:
        print(
            f"知らない分類 {args.kind} です。"
            + suggestion_suffix(args.kind, kinds)
            + "使える分類は " + "、".join(kinds) + " です。",
            file=sys.stderr)
        return 1
    entries = search_reference(args.query or "", args.kind)
    if not entries:
        print(not_found_message(args.query or ""), file=sys.stderr)
        return 1
    for index, entry in enumerate(entries):
        if index:
            print()
        print(format_entry(entry))
    return 0


def _cmd_format(args: argparse.Namespace) -> int:
    from .formatter import format_source

    # 💡 整形結果を表示、確認、または書き戻す
    path = Path(args.file)
    if not path.is_file():
        raise SabaError(f"ファイル {args.file} が見つかりません。")
    source = path.read_text(encoding="utf-8-sig")
    formatted = format_source(source, args.indent)
    if args.check:
        if formatted == source:
            print(f"整形済みです: {args.file}")
            return 0
        print(f"整形が必要です: {args.file}", file=sys.stderr)
        return 1
    if args.write:
        if formatted != source:
            path.write_text(formatted, encoding="utf-8")
        print(f"整形しました: {args.file}")
        return 0
    sys.stdout.write(formatted)
    return 0


def _cmd_self_update(args: argparse.Namespace) -> int:
    from .self_update import run_self_update

    # 💡 Python版は更新確認と導入形態ごとの更新コマンド案内に留める
    return run_self_update(
        check_only=args.check,
        target_version=args.version,
        runtime=args.runtime,
    )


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

    compile_cmd = sub.add_parser(
        "compile", help="中間表現（IR）へコンパイルする")
    compile_cmd.add_argument("file", help=".saba ファイル")
    compile_cmd.add_argument(
        "--out", default=None,
        help="出力先JSON（既定: 標準出力）")

    recompile_cmd = sub.add_parser(
        "recompile",
        help="主要言語（Python・Node.js・TypeScript・Go・C#・"
             "Java・Rust）のプロジェクトへ再コンパイルする")
    recompile_cmd.add_argument("file", help=".saba ファイル")
    recompile_cmd.add_argument(
        "--to", required=True,
        help="再コンパイル先（" + "、".join(TARGETS) + "）")
    recompile_cmd.add_argument(
        "--out", required=True, help="出力先フォルダ")
    recompile_cmd.add_argument(
        "--force", action="store_true",
        help="空でない出力先へも上書きする")

    new = sub.add_parser("new", help="新しいBotプロジェクトを作る")
    new.add_argument("name", help="プロジェクト名（小文字・数字・-・_）")
    new.add_argument("--template", choices=TEMPLATE_NAMES,
                     default="minimal", help="テンプレート")
    new.add_argument("--force", action="store_true",
                     help="空でないフォルダへも生成ファイルを上書きする")

    test = sub.add_parser(
        "test", help="偽Discordで動作確認する（接続しません）")
    test.add_argument("path", nargs="?", default=".",
                      help=".saba ファイルかフォルダ（既定: .）")

    doctor = sub.add_parser(
        "doctor", help="接続せずに環境と設定を診断する")
    doctor.add_argument("file", nargs="?", default="bot.saba",
                        help=".saba ファイル（既定: bot.saba）")

    sync = sub.add_parser(
        "sync", help="コマンド登録だけを同期する")
    sync.add_argument("file", help=".saba ファイル")
    sync.add_argument(
        "--dry-run", action="store_true",
        help="Discordへ接続せず、同期計画だけを表示する")
    sync.add_argument("--shared-store", default=None,
                      help="共有storeの保存先ファイル（SQLite）。"
                           "同期だけの場合は任意")

    import_store = sub.add_parser(
        "import-store",
        help="既存JSON / CSV / SQLiteからstoreへ取り込む")
    import_store.add_argument("file", help=".saba ファイル")
    import_store.add_argument(
        "--from", dest="source", required=True,
        help="移行元ファイル（.json / .csv / .db / .sqlite）")
    import_store.add_argument(
        "--store", default=None,
        help="store の保存先ファイル（既定: .saba の隣）")
    import_store.add_argument(
        "--shared-store", default=None,
        help="共有storeの保存先ファイル（shared 項目用）")
    import_store.add_argument(
        "--table", default=None,
        help="SQLiteの既存表名（sabalang_store が無い場合）")
    import_store.add_argument(
        "--scope", default=None,
        help="取り込み先の範囲（guild / member / global）")
    import_store.add_argument(
        "--field", default=None, help="取り込み先のstore項目名")
    import_store.add_argument(
        "--id-column", default=None,
        help="範囲IDが入った列名（既定: id）")
    import_store.add_argument(
        "--value-column", default=None,
        help="値が入った列名（既定: --field と同じ）")
    import_store.add_argument(
        "--overwrite", action="store_true",
        help="既存の値も上書きする（既定は見送る）")
    import_store.add_argument(
        "--dry-run", action="store_true",
        help="検査と件数だけ表示し、書き込まない")

    reference = sub.add_parser(
        "reference", help="組み込み・宣言・文の名前を検索する")
    reference.add_argument(
        "query", nargs="?", default="",
        help="探す名前や語（省略すると分類の一覧）")
    reference.add_argument(
        "--kind", default=None,
        help="分類で絞る（宣言 / 文 / 組み込み / イベント / intent / "
             "オプション型 / 権限 / 予約語 / CLI）")

    format_cmd = sub.add_parser(
        "format", help=".saba ファイルを整形する")
    format_cmd.add_argument("file", help=".saba ファイル")
    format_cmd.add_argument(
        "--check", action="store_true",
        help="整形が必要なら終了コード1で知らせる（書き換えない）")
    format_cmd.add_argument(
        "--write", action="store_true",
        help="整形結果をファイルへ書き戻す")
    format_cmd.add_argument(
        "--indent", type=int, default=2,
        help="インデント幅（既定: 2）")

    sub.add_parser(
        "lsp", help="エディタ向け言語サーバーを起動する（stdio）")

    sidecar = sub.add_parser(
        "voice-sidecar",
        help="音声サイドカーを起動する（localhost限定・"
             "各言語実行系からの音声委譲先）")
    sidecar.add_argument(
        "--host", default=None,
        help="待ち受け先（127.0.0.1、::1、localhost のどれか。"
             "既定: 環境変数 SABA_VOICE_SIDECAR_HOST か "
             "127.0.0.1）")
    sidecar.add_argument(
        "--port", type=int, default=None,
        help="待ち受けポート（既定: 環境変数 "
             "SABA_VOICE_SIDECAR_PORT か 8791）")

    self_update = sub.add_parser(
        "self-update",
        help="新しいリリースを確認し、更新方法を案内する"
             "（自動上書きしない）")
    self_update.add_argument(
        "--check", action="store_true",
        help="更新の有無だけを確認する")
    self_update.add_argument(
        "--version", default=None,
        help="確認対象のリリース版（例: vX.Y.Z）")
    self_update.add_argument(
        "--runtime", choices=["go", "rust"], default=None,
        help="単体バイナリ向けの実行系指定（Python版では注記のみ）")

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
        "--context-user", default=None,
        help="dry-runで実行するユーザー用コンテキストメニュー名")
    run.add_argument(
        "--context-message", default=None,
        help="dry-runで実行するメッセージ用コンテキストメニュー名")
    run.add_argument(
        "--autocomplete", default=None,
        help="dry-runのオートコンプリート（option=入力中、"
             "--command と一緒に使う）")
    run.add_argument(
        "--dm", action="store_true",
        help="dry-runをDM文脈で実行する")
    run.add_argument(
        "--install", choices=["guild", "user"], default="guild",
        help="dry-runのインストール種別（既定: guild）")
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
    run.add_argument("--finish-playback", action="store_true",
                     help="dry-runで再生中の1件を終えたことにする")
    run.add_argument("--schedule", default=None,
                     help="dry-runで手動実行する schedule 名")
    run.add_argument("--store", default=None,
                     help="store の保存先ファイル（SQLite）。"
                          "dry-runでは指定時だけ永続化する")
    run.add_argument("--shared-store", default=None,
                     help="共有store（shared の項目・共有履歴・env override）の保存先"
                          "ファイル（SQLite）。共有するBot全員に同じ"
                          "ファイルを指定する。環境変数 "
                          "SABA_SHARED_STORE_PATH でも指定できる。"
                          "dry-runでは指定時だけ永続化する")
    run.add_argument(
        "--watch", action="store_true",
        help="実接続中にソースの変更を読み直す（ホットリロード）。"
             "壊れた版は採用せず前の版で動き続ける")
    run.add_argument(
        "--log-level", choices=["debug", "info", "warn", "error"],
        default=None, help="ログレベル（bot宣言・環境変数より優先）")
    run.add_argument(
        "--log-format", choices=["text", "json"], default=None,
        help="ログ形式（bot宣言・環境変数より優先）")
    return parser


def _ensure_utf8_stdio() -> None:
    # 💡 Windowsコンソールの既定文字コードでは日本語の案内が
    # 💡 出力できずに落ちるため、標準入出力をUTF-8へ寄せる
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.reconfigure(encoding="utf-8", errors="replace")
        except (AttributeError, ValueError, OSError):
            pass


def main(argv: list[str] | None = None) -> int:
    _ensure_utf8_stdio()
    # 💡 知らないサブコマンドは、argparseの英語エラーではなく
    # 💡 近い候補つきの日本語で案内する
    words = list(sys.argv[1:] if argv is None else argv)
    if (words and not words[0].startswith("-")
            and words[0] not in SUBCOMMANDS):
        print(
            f"知らないコマンド {words[0]} です。"
            + suggestion_suffix(words[0], SUBCOMMANDS)
            + "使えるコマンドは " + "、".join(SUBCOMMANDS)
            + " です。saba --help で使い方を見られます。",
            file=sys.stderr)
        return 2
    parser = build_parser()
    args = parser.parse_args(argv)
    if args.subcommand is None:
        parser.print_help()
        return 0
    try:
        if args.subcommand == "check":
            return _cmd_check(args)
        if args.subcommand == "compile":
            return _cmd_compile(args)
        if args.subcommand == "recompile":
            return _cmd_recompile(args)
        if args.subcommand == "new":
            return _cmd_new(args)
        if args.subcommand == "test":
            return _cmd_test(args)
        if args.subcommand == "doctor":
            return _cmd_doctor(args)
        if args.subcommand == "sync":
            return _cmd_sync(args)
        if args.subcommand == "import-store":
            return _cmd_import_store(args)
        if args.subcommand == "reference":
            return _cmd_reference(args)
        if args.subcommand == "format":
            return _cmd_format(args)
        if args.subcommand == "lsp":
            from .lsp import run_lsp

            return run_lsp()
        if args.subcommand == "voice-sidecar":
            from .voice_sidecar import run_sidecar_from_env

            return run_sidecar_from_env(
                host=args.host, port=args.port)
        if args.subcommand == "self-update":
            return _cmd_self_update(args)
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
