# 📌 中間表現のPython実行系
"""IRを読むPython実行系（VM相当）の最小形。

Node.js / Go 実行系と同じIR・同じ意味論で動くことを
テストで固定するための参照実装。Discord接続は持たず、
reply / log をアクションとして記録する。
"""

import copy
import math
import os
import re
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo
from pathlib import Path
from typing import Any

from .errors import SabaError
from .errors import suggestion_suffix
from .env_config import (effective_env_list, empty_env_override,
                         is_secret_env_name, normalize_env_override,
                         parse_env_list)
from .http_client import perform_request, validate_url
from .ir import IR_FORMAT, SUPPORTED_IR_VERSIONS
from .numfmt import (
    canonical_json_dumps, canonical_json_loads,
    canonical_number_text, normalize_number)
from .voice_spec import (
    VOICE_ACTIONS,
    VOICE_BUILTINS,
    apply_voice_action,
    initial_voice_status,
    normalize_voice_action,
    normalize_voice_builtin,
    recording_record,
    transcript_record,
)


class _Stop(Exception):
    pass


class _Break(Exception):
    pass


class _Continue(Exception):
    pass


class _Throw(Exception):
    def __init__(self, value: Any, line: int = 1) -> None:
        self.value = value
        self.line = line


class _Return(Exception):
    def __init__(self, value: Any) -> None:
        self.value = value


# 📌 値の文字列化（各実行系でそろえる）
def to_text(value: Any) -> str:
    if value is None:
        return ""
    if value is True:
        return "true"
    if value is False:
        return "false"
    # 💡 数値は正準表記にする（1.0は1、指数はJSと同じ形）
    if isinstance(value, (int, float)):
        return canonical_number_text(normalize_number(value))
    # 💡 リスト・レコードは他実行系（JSのString()）と同じ表記にする
    if isinstance(value, list):
        return ",".join(
            "" if item is None else to_text(item) for item in value)
    if isinstance(value, dict):
        return "[object Object]"
    return str(value)


MAX_STEPS = 10000
_PURE_MISSING = object()
LIST_LIMIT = 10000
# 💡 IR v5のホスト境界。実接続では各実行系のDiscord層が処理し、
# 💡 dry-runでは決定的な疑似応答とhost_callアクションになる
HOST_BUILTINS = frozenset({
    "env", "env_list", "env_set", "env_clear", "env_list_add",
    "env_list_remove", "env_list_reset",
    "http_get", "http_post", "http_put", "http_patch",
    "http_delete", "http_head", "http_request",
    "find_channel", "find_role", "find_member", "fetch_member",
    "search_members", "list_members", "role_members", "list_roles",
    "search_roles", "list_channels", "search_channels",
    "list_categories", "fetch_message", "fetch_messages",
    "search_messages", "purge_messages", "create_channel",
    "create_role", "create_dm", "open_dm", "create_invite",
    "list_invites", "create_webhook", "list_webhooks",
    "create_thread", "create_forum_post", "list_threads",
    "find_thread", "create_forum_tag", "list_forum_tags",
    "start_stage", "stage_instance", "create_scheduled_event",
    "list_scheduled_events", "find_scheduled_event",
    "fetch_audit_logs", "create_automod_rule",
    "list_automod_rules", "create_emoji", "list_emojis",
    "find_emoji", "create_sticker", "list_stickers",
    "find_sticker", "create_soundboard_sound",
    "list_soundboard_sounds", "find_soundboard_sound",
    "local_file", "spoiler_file", "download_attachment",
    "first_attachment", "reaction_users", "list_reaction_users",
    "guild_emoji", "emoji_mention", "has_permission",
    "has_any_permission", "has_all_permissions",
    "member_permissions", "bot_permissions", "has_role",
    "has_any_role", "has_all_roles", "is_owner",
    "is_administrator", "is_bot_owner", "bot_owner_ids",
    "list_channel_overwrites", "channel_overwrite",
    "session_set", "session_get", "session_exists",
    "session_delete", "session_keys", "invite_join",
    "invite_leave", "invite_snapshot", "invite_stats",
    "invite_stats_for", "store_entries", "store_sum",
    "store_count", "top_members",
    # 💡 音声系組み込み。実接続は音声サイドカーへ委譲する
    "tts_speakers", "transcribe_file", "delete_recording",
    # 💡 メディア生成・加工と外部コマンド。実接続はホスト境界が担い、
    # 💡 dry-runでは決定的な記述子・未実行エラーになる
    "make_image", "process_image", "overlay_image", "frame_image",
    "make_quote_image",
    "image_info", "run_external",
})


# 💡 メンション無効化（許可宣言がない限り全実行系で既定）
def neutralize_mentions(text: str,
                        allow: list[str] | None = None) -> str:
    allow = allow or []
    if "everyone" not in allow:
        text = text.replace("@everyone", "@ everyone")
    if "here" not in allow and "everyone" not in allow:
        text = text.replace("@here", "@ here")
    return text


class _StoreBucket(dict):
    """💡 shared/専用を項目ごとに振り分けるstoreビュー。"""

    def __init__(self) -> None:
        super().__init__()
        self._targets: dict[str, dict[str, Any]] = {}

    def __setitem__(self, key: str, value: Any) -> None:
        dict.__setitem__(self, key, value)
        target = self._targets.get(key)
        if target is not None:
            target[key] = value


class IrVm:
    """中間表現を実行し、アクションを記録する。

    安全機構: 命令数上限、メンション無効化、任意コード実行や
    ファイル・ネットワーク・プロセス・環境変数への逃げ道なし。
    """

    def __init__(self, ir: dict[str, Any],
                 store_path: str | None = None,
                 shared_store_path: str | None = None,
                 host: Any = None,
                 environ: dict[str, str] | None = None) -> None:
        if ir.get("format") != IR_FORMAT:
            raise SabaError(
                "中間表現の形式が違います: "
                f"{ir.get('format')!r}（期待: {IR_FORMAT}）", 1)
        if ir.get("version") not in SUPPORTED_IR_VERSIONS:
            raise SabaError(
                "中間表現の版に対応していません: "
                f"{ir.get('version')}"
                f"（対応: {list(SUPPORTED_IR_VERSIONS)}）。"
                "saba compile で作り直してください。", 1)
        self.ir = ir
        self.actions: list[dict[str, Any]] = []
        self.steps = 0
        # 💡 dry-runでは乱数の種と現在時刻を固定し、実行系や
        # 実行時刻でアクション列がぶれないようにする
        self._dry_run = False
        self._rng_state = int.from_bytes(os.urandom(4), "little")
        self.functions = {
            f["name"]: f for f in ir.get("functions", [])}
        # 💡 storeは実行系が保持する。保存先はホストが指定した場合
        # だけファイルへ書き、プログラムからは場所が見えない
        self.store_path = store_path
        self.shared_store_path = shared_store_path
        self.host = host
        # 💡 dry-runの既定は空。実環境はホストが明示した場合だけ読む
        self.environ = dict(environ or {})
        self._host_counter = 0
        self._message_counter = 0
        # 💡 音声状態はサーバーごとに保持し、voice.* へ反映する
        self._voice_statuses: dict[str, dict[str, Any]] = {}
        self._voice_queues: dict[str, list[str]] = {}
        # 💡 store宣言とビューは使い回す（毎イベントの再生成を避ける）
        self._store_decls = {
            st["scope"]: st for st in ir.get("stores", [])}
        self._store_views: dict[tuple[str, str], _StoreBucket] = {}
        self._store_shared = {
            scope: any(f.get("shared") for f in st["fields"])
            for scope, st in self._store_decls.items()}
        self.store_data: dict[str, Any] = {}
        if store_path and self._is_sqlite_path(store_path):
            self.store_data = self._load_sqlite(store_path)
        elif store_path and Path(store_path).exists():
            try:
                loaded = canonical_json_loads(
                    Path(store_path).read_text(encoding="utf-8"))
            except (OSError, ValueError) as exc:
                raise SabaError(
                    "storeの保存ファイルを読めません。"
                    "壊れている場合は退避してから"
                    "再実行してください。", 1) from exc
            if isinstance(loaded, dict):
                self.store_data = loaded
        # 💡 履歴と未実行リマインダーもホスト指定ファイルへ残す
        self.histories = self.store_data.setdefault(
            "__histories__", {})
        self.pending_reminders = self.store_data.setdefault(
            "__reminders__", [])
        self.shared_data: dict[str, Any] = {}
        if shared_store_path and self._is_sqlite_path(
                shared_store_path):
            self.shared_data = self._load_sqlite(shared_store_path)
        elif shared_store_path and Path(shared_store_path).exists():
            loaded = canonical_json_loads(
                Path(shared_store_path).read_text(
                    encoding="utf-8"))
            if isinstance(loaded, dict):
                self.shared_data = loaded


    # 💡 SQLite保存先かどうか（拡張子で判定し、JSONと混ぜない）
    @staticmethod
    def _is_sqlite_path(path: str) -> bool:
        return Path(path).suffix.lower() in {
            ".db", ".sqlite", ".sqlite3"}

    # 💡 Python版storeと同じ sabalang_store 表を読む
    def _load_sqlite(self, path: str) -> dict[str, Any]:
        from .store import SqliteStore
        backend = SqliteStore(path)
        try:
            data: dict[str, Any] = {}
            # 💡 宣言済み項目と内部領域だけを読み、他Botの項目は壊さない
            for decl in self.ir.get("stores", []):
                for field in decl.get("fields", []):
                    for scope_id, value in backend.entries(
                            decl["scope"], field["name"]):
                        key = ("global" if decl["scope"] == "global"
                               else f"{decl['scope']}:{scope_id}")
                        data.setdefault(key, {})[field["name"]] = value
            for name in self.ir.get("bot", {}).get("env_override", []):
                data.setdefault("__env_override__", {})[name] = \
                    backend.get_env_override(name)
            return data
        finally:
            # 💡 Windowsでファイル削除を妨げないよう必ず閉じる
            backend.close()

    # 💡 Python版storeと同じ表へ書き戻す（共有項目は共有先へ）
    def _save_sqlite(self, path: str, data: dict[str, Any],
                     shared: bool) -> None:
        from .store import SqliteStore
        backend = SqliteStore(path)
        try:
            self._save_sqlite_rows(backend, data, shared)
        finally:
            # 💡 Windowsでファイル削除を妨げないよう必ず閉じる
            backend.close()

    # 💡 開いたSQLite接続へ宣言済み項目を書き戻す
    def _save_sqlite_rows(self, backend: Any,
                          data: dict[str, Any], shared: bool) -> None:
        for decl in self.ir.get("stores", []):
            for field in decl.get("fields", []):
                if bool(field.get("shared")) != shared:
                    continue
                prefix = f"{decl['scope']}:"
                for key, bucket in data.items():
                    if not isinstance(bucket, dict):
                        continue
                    if decl["scope"] == "global":
                        if key != "global":
                            continue
                        scope_id = "global"
                    elif key.startswith(prefix):
                        scope_id = key[len(prefix):]
                    else:
                        continue
                    if field["name"] in bucket:
                        backend.set(decl["scope"], scope_id,
                                    field["name"],
                                    bucket[field["name"]])
        if shared:
            for name, state in data.get(
                    "__env_override__", {}).items():
                backend.mutate_env_override(
                    name, lambda _old, state=state: state)

    # 💡 アクションへ載せる安全な要約（秘密値・本文の垂れ流し防止）
    def _host_summary(self, value: Any) -> Any:
        if isinstance(value, dict):
            return {str(k): self._host_summary(v)
                    for k, v in value.items()
                    if k not in {"token", "authorization",
                                 "bearer", "secret"}}
        if isinstance(value, list):
            return [self._host_summary(v) for v in value]
        if isinstance(value, (str, int, float, bool)) \
                or value is None:
            return value
        return to_text(value)

    # 💡 storeの実体を文脈（サーバー・メンバー）ごとに用意する
    def _store_for(self, scope_name: str,
                   context: dict[str, Any],
                   member_id: Any = None,
                   guild_id: Any = None) -> dict[str, Any]:
        decl = self._store_decls.get(scope_name)
        if decl is None:
            raise SabaError(
                f"{scope_name} のstoreが宣言されていません。"
                f"store {scope_name} {{ ... }} を追加してください。",
                1)
        guild = context.get("guild") or {}
        member = context.get("member") or context.get("author") or {}
        gid = guild_id if guild_id is not None else (
            guild.get("id", "dry-run-guild")
            if isinstance(guild, dict) else "dry-run-guild")
        mid = member_id if member_id is not None else (
            member.get("id", "dry-run-member")
            if isinstance(member, dict) else "dry-run-member")
        if scope_name == "global":
            key = "global"
        elif scope_name == "guild":
            key = f"guild:{gid}"
        else:
            key = f"member:{gid}:{mid}"
        # 💡 shared項目は共有先、他はBot専用先へ振り分ける
        if self._store_shared.get(scope_name) \
                and not self.shared_store_path and self.host is not None:
            raise SabaError(
                "共有storeの保存先が指定されていません。"
                "SABA_SHARED_STORE_PATH で、共有するBot全員に"
                "同じSQLiteファイルを指定してください。", 1)
        cached = self._store_views.get((scope_name, key))
        if cached is not None:
            return cached
        bucket = _StoreBucket()
        for f in decl["fields"]:
            data = (self.shared_data if f.get("shared")
                    else self.store_data)
            target = data.setdefault(key, {})
            if f["name"] not in target:
                target[f["name"]] = copy.deepcopy(
                    f.get("default") if f.get("has_default")
                    else None)
            bucket._targets[f["name"]] = target
            dict.__setitem__(bucket, f["name"], target[f["name"]])
        self._store_views[(scope_name, key)] = bucket
        return bucket

    # 💡 文脈へstoreを差し込んだ実行範囲を作る
    # 💡 サーバーごとの音声状態（voice.connected 等の実体）
    def _voice_status_for(
            self, guild_id: str,
            provided: Any = None) -> dict[str, Any]:
        status = self._voice_statuses.get(guild_id)
        if status is not None:
            return status
        if isinstance(provided, dict) and "connected" in provided:
            # 💡 ホストが渡した実状態の写しを初期値として採用する
            status = initial_voice_status()
            for key in status:
                if key in provided:
                    status[key] = provided[key]
            queue_count = status.get("queue_count") or 0
            self._voice_queues[guild_id] = [""] * int(queue_count)
        else:
            status = initial_voice_status()
            self._voice_queues[guild_id] = []
        self._voice_statuses[guild_id] = status
        return status

    def _scope(self, context: dict[str, Any]) -> dict[str, Any]:
        scope = dict(context)
        for st in self.ir.get("stores", []):
            scope[f"{st['scope']}_store"] = self._store_for(
                st["scope"], context)
        guild = context.get("guild")
        guild_id = (to_text(guild.get("id"))
                    if isinstance(guild, dict) else "")
        scope["voice"] = self._voice_status_for(
            guild_id, context.get("voice"))
        scope["__context__"] = context
        return scope

    # 💡 保存先が指定されている場合だけstoreを書き戻す
    def _save_store(self) -> None:
        if self.shared_store_path:
            if self._is_sqlite_path(self.shared_store_path):
                self._save_sqlite(self.shared_store_path,
                                  self.shared_data, True)
            else:
                path = Path(self.shared_store_path)
                path.parent.mkdir(parents=True, exist_ok=True)
                tmp = path.with_suffix(path.suffix + ".tmp")
                tmp.write_text(canonical_json_dumps(
                    self.shared_data),
                    encoding="utf-8")
                tmp.replace(path)
        if not self.store_path:
            return
        if self._is_sqlite_path(self.store_path):
            self._save_sqlite(self.store_path, self.store_data,
                              False)
            return
        path = Path(self.store_path)
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = path.with_suffix(path.suffix + ".tmp")
        tmp.write_text(canonical_json_dumps(
            self.store_data),
            encoding="utf-8")
        tmp.replace(path)

    # 💡 イベントハンドラを1件実行する
    def run_handler(self, event: str,
                    context: dict[str, Any],
                    target_id: str | None = None) -> list[dict]:
        for handler in self.ir.get("handlers", []):
            if handler["event"] != event:
                continue
            if (target_id is not None
                    and handler.get("target_id") != target_id):
                continue
            self._run_body(handler["body"], self._scope(context))
        self._save_store()
        return self.actions

    # 💡 モーダル送信を1件実行する（入力値は名前で参照できる）
    def run_modal(self, modal_id: str, values: dict[str, Any],
                  context: dict[str, Any]) -> list[dict]:
        merged = dict(context)
        merged.update(values)
        return self.run_handler("modal", merged, target_id=modal_id)

    # 💡 定時実行を1件実行する
    def run_schedule(self, name: str,
                     context: dict[str, Any]) -> list[dict]:
        for sc in self.ir.get("schedules", []):
            if sc["name"] == name:
                self._run_body(sc["body"], self._scope(context))
                self._save_store()
                return self.actions
        names = [sc["name"] for sc in self.ir.get("schedules", [])]
        raise SabaError(
            f"scheduleがありません: {name}。"
            + suggestion_suffix(name, names), 1)

    # 💡 スラッシュコマンドを1件実行する（サブコマンドは空白区切り）
    def run_command(self, name: str, options: dict[str, Any],
                    context: dict[str, Any]) -> list[dict]:
        for cmd in self.ir.get("commands", []):
            qualified = " ".join(cmd.get("path") or [cmd["name"]])
            if qualified == name or cmd["name"] == name:
                scope = self._scope(context)
                for opt in cmd["options"]:
                    if opt["name"] in options:
                        scope[opt["name"]] = options[opt["name"]]
                    elif opt.get("has_default"):
                        scope[opt["name"]] = opt.get("default")
                    else:
                        scope[opt["name"]] = None
                self._run_body(cmd["body"], scope)
                self._save_store()
                return self.actions
        names = [" ".join(c.get("path") or [c["name"]])
                 for c in self.ir.get("commands", [])]
        raise SabaError(
            f"コマンドがありません: {name}。"
            + suggestion_suffix(name, names), 1)


    # 💡 コンテキストメニューを1件実行する
    def run_context_menu(self, name: str,
                         context: dict[str, Any],
                         kind: str | None = None) -> list[dict]:
        for cmd in self.ir.get("context_menus", []):
            if cmd["name"] == name and (
                    kind is None or cmd.get("kind") == kind):
                self._run_body(cmd["body"], self._scope(context))
                self._save_store()
                return self.actions
        names = [c["name"]
                 for c in self.ir.get("context_menus", [])]
        raise SabaError(
            f"コンテキストメニューがありません: {name}。"
            + suggestion_suffix(name, names), 1)

    # 💡 プレフィックスコマンドを名前か別名で1件実行する
    def run_prefix_command(self, name: str,
                           options: dict[str, Any],
                           context: dict[str, Any]) -> list[dict]:
        for cmd in self.ir.get("prefix_commands", []):
            if name != cmd["name"] and name not in cmd.get(
                    "aliases", []):
                continue
            scope = self._scope(context)
            for opt in cmd["options"]:
                if opt["name"] in options:
                    scope[opt["name"]] = options[opt["name"]]
                elif opt.get("has_default"):
                    scope[opt["name"]] = opt.get("default")
            self._run_body(cmd["body"], scope)
            self._save_store()
            return self.actions
        names = []
        for cmd in self.ir.get("prefix_commands", []):
            names.append(cmd["name"])
            names.extend(cmd.get("aliases", []))
        raise SabaError(
            f"プレフィックスコマンドがありません: {name}。"
            + suggestion_suffix(name, names), 1)

    # 💡 リマインダー本体を1件実行する
    def run_reminder(self, name: str, args: list[Any],
                     context: dict[str, Any]) -> list[dict]:
        for decl in self.ir.get("reminders", []):
            if decl["name"] != name:
                continue
            scope = self._scope(context)
            scope.update(zip(decl.get("params", []), args))
            self._run_body(decl["body"], scope)
            self._save_store()
            return self.actions
        names = [r["name"] for r in self.ir.get("reminders", [])]
        raise SabaError(
            f"reminderがありません: {name}。"
            + suggestion_suffix(name, names), 1)

    # 💡 dry-runの添付ダミー（他実行系と同じ形）
    @staticmethod
    def _dry_run_attachment(extensions: list, size: Any = 1024) -> dict:
        ext = next((str(e) for e in extensions if str(e)), "png")
        filename = f"test.{ext}"
        return {"id": "dry-run-attachment", "name": filename,
                "filename": filename, "url": "", "size": size,
                "spoiler": False}

    # 💡 dry-runのmentionableダミー（文脈のメンバーを指す）
    @staticmethod
    def _dry_run_mentionable(member: dict) -> dict:
        return {"id": member.get("id"), "name": member.get("name"),
                "mention": member.get("mention"), "kind": "member",
                "target": member}

    # 💡 必須オプションへdry-run用の値を入れる
    # 💡 宣言した型どおりのダミー値にする（偽Discordの
    # 💡 _dummy_optionsと同じ。数値へ文字列を渡して落ちないように）
    def _dry_run_options(self, command: dict,
                         ctx: dict[str, Any]) -> dict[str, Any]:
        options: dict[str, Any] = {}
        member = ctx["member"]
        for option in command.get("options", []):
            if not option.get("required"):
                continue
            choices = option.get("choices") or []
            if choices:
                options[option["name"]] = choices[0].get("value")
                continue
            type_name = option.get("type")
            if type_name == "string":
                value = "テスト"
                minimum = option.get("min_length")
                if minimum is not None:
                    while len(value) < minimum:
                        value += "あ"
                maximum = option.get("max_length")
                if maximum is not None:
                    value = value[:max(int(maximum), 0)]
                options[option["name"]] = value
            elif type_name in {"number", "integer"}:
                value = option.get("minimum")
                if value is None:
                    value = 1
                maximum = option.get("maximum")
                if maximum is not None and value > maximum:
                    value = maximum
                if type_name == "integer":
                    value = int(value)
                options[option["name"]] = value
            elif type_name == "boolean":
                options[option["name"]] = False
            elif type_name in {"channel", "text_channel"}:
                options[option["name"]] = ctx["channel"]
            elif type_name == "voice_channel":
                options[option["name"]] = member["voice_channel"]
            elif type_name == "role":
                roles = ctx["guild"].get("roles") or []
                options[option["name"]] = roles[0] if roles else None
            elif type_name == "mentionable":
                options[option["name"]] = self._dry_run_mentionable(
                    member)
            elif type_name == "attachment":
                size = 1024
                maximum = option.get("max_size")
                if maximum is not None and size > maximum:
                    size = maximum
                options[option["name"]] = self._dry_run_attachment(
                    option.get("extensions") or [], size)
            else:  # 💡 member / user は文脈のメンバーを渡す
                options[option["name"]] = member
        return options

    # 💡 モーダル送信のdry-run値を項目の種類どおりに作る
    # 💡 選択・ファイル系は偽Discordと同じく
    # 💡 <名前>_values の一覧と単体値の両方を渡す
    def _dry_run_modal_values(self, modal: dict,
                              ctx: dict[str, Any]) -> dict[str, Any]:
        values: dict[str, Any] = {}
        member = ctx["member"]
        for field_decl in modal.get("fields", []):
            name = field_decl["name"]
            kind = field_decl.get("kind") or ""
            if kind in {"", "text"}:
                values[name] = (
                    "1" if name.endswith(
                        ("capacity", "count", "number", "amount"))
                    else "テスト")
                continue
            if kind == "select":
                item: Any = "テスト"
                options = field_decl.get("options") or []
                if options:
                    raw = (options[0].get("value") or {}).get("value")
                    if raw is not None:
                        item = raw
            elif kind == "user_select":
                item = member
            elif kind == "role_select":
                roles = ctx["guild"].get("roles") or []
                item = roles[0] if roles else None
            elif kind == "channel_select":
                item = ctx["channel"]
            elif kind == "mentionable_select":
                item = self._dry_run_mentionable(member)
            elif kind == "file_upload":
                item = self._dry_run_attachment(
                    field_decl.get("extensions") or [])
            else:
                item = "テスト"
            values[f"{name}_values"] = [item]
            max_values = field_decl.get("max_values")
            if max_values is None:
                max_values = 1
            values[name] = item if max_values == 1 else [item]
        return values

    # 💡 dry-run: 他実行系と同じ順序・文脈で一通り実行する
    def run_dry_run(self) -> list[dict]:
        self._dry_run = True
        self._rng_state = 42
        channel = {"id": "dry-run-channel", "name": "テスト",
                   "type": "text", "parent_id": None,
                   "mention": "#テスト", "position": 0,
                   "topic": "", "overwrites": []}
        role = {"id": "dry-run-role", "name": "テスト",
                "mention": "@テスト", "position": 0,
                "color": "#000000"}
        # 💡 音声の決定的文脈。実行者はVC参加済み、Botは未参加から始める
        voice_channel = {
            "id": "dry-run-voice-channel", "name": "テスト",
            "type": "voice", "voice": True, "parent_id": None,
            "mention": "#テスト", "position": 1, "topic": "",
            "overwrites": [],
            "members": [{"id": "dry-run-member", "name": "テスト",
                         "display_name": "テスト",
                         "mention": "@テスト", "bot": False,
                         "roles": [], "role_ids": [],
                         "permissions": []}]}
        member = {"id": "dry-run-member", "name": "テスト",
                  "display_name": "テスト", "mention": "@テスト",
                  "bot": False, "roles": [], "role_ids": [],
                  "permissions": [], "voice_channel": voice_channel,
                  "content": "おはよう"}
        guild = {"id": "dry-run-guild", "name": "テスト",
                 "channels": [channel, voice_channel],
                 "roles": [role],
                 "members": [member], "owner_id": "dry-run-member"}
        message = {"id": "dry-run-message", "content": "おはよう",
                   "author": member, "channel": channel,
                   "channel_id": channel["id"],
                   "guild_id": guild["id"], "attachments": [],
                   "embeds": [], "roles": [], "role_ids": [],
                   "permissions": [], "display_name": "テスト",
                   "name": "テスト", "mention": "@テスト",
                   "embed_count": 0, "attachment_count": 0,
                   "position": 0, "created_at": "2026-01-01"}
        ctx: dict[str, Any] = {
            "bot": {"id": "dry-run-bot", "ping": 0, "uptime": 0,
                    "permissions": []},
            "guild": guild, "member": member, "author": member,
            "user": member, "message": message,
            "messages": [message], "selected": "テスト",
            "values": ["テスト"], "message_count": 1,
            "emoji": {"id": "dry-run-emoji", "name": "テスト"},
            "reaction": {"emoji": "テスト", "count": 1},
            "before": message, "after": message,
            "channel": channel, "thread": channel,
            "invite": {"code": "dry-run", "uses": 0,
                       "channel": channel, "inviter": member},
            "voice": initial_voice_status(),
            "track": {"title": "テスト", "kind": "speak"},
            "recording": recording_record(
                "recordings/recording-1.wav",
                channel=voice_channel,
                guild_id=guild["id"], guild_name=guild["name"],
                member_count=1),
            "transcript": transcript_record(
                "（偽Discordの文字起こし）", language="ja",
                duration_seconds=1, channel=channel,
                guild_id=guild["id"], guild_name=guild["name"]),
            "target": {"id": "dry-run-target", "name": "テスト",
                       "display_name": "テスト",
                       "content": "引用元"},
        }
        self.run_handler("ready", ctx)
        self.run_handler("message", ctx)
        # 💡 IR v5: イベント系ハンドラも決定的文脈で一通り実行する。
        # 💡 音声イベントは reaction 系の後、コマンドの前に置く
        for event in ("guild_join", "member_join", "member_leave",
                      "member_update", "message_edit",
                      "message_delete", "message_bulk_delete",
                      "voice_state", "thread_create",
                      "invite_create", "channel_delete",
                      "channel_create", "channel_update",
                      "role_create", "role_delete", "role_update",
                      "reaction_add", "reaction_remove",
                      "playback_end", "recording_end",
                      "transcription"):
            event_ctx = dict(ctx)
            if event == "voice_state":
                voice_state = {
                    "channel": None, "self_mute": False,
                    "self_deaf": False, "mute": False,
                    "deaf": False, "streaming": False,
                    "video": False, "suppress": False,
                    "requested_to_speak_at": ""}
                event_ctx["before"] = voice_state
                event_ctx["after"] = {
                    **voice_state, "channel": voice_channel}
            self.run_handler(event, event_ctx)
        for cmd in self.ir.get("commands", []):
            self.run_command(
                " ".join(cmd.get("path") or [cmd["name"]]),
                self._dry_run_options(cmd, ctx), ctx)
        for cmd in self.ir.get("context_menus", []):
            self.run_context_menu(cmd["name"], ctx, cmd.get("kind"))
        for cmd in self.ir.get("prefix_commands", []):
            self.run_prefix_command(
                cmd["name"], self._dry_run_options(cmd, ctx), ctx)
        for handler in self.ir.get("handlers", []):
            if handler["event"] in {"button", "select"}:
                component_ctx = dict(ctx)
                component_ctx["selected"] = "テスト"
                # 💡 選択件数・一覧・IDも偽Discordと同じ形で渡す
                component_ctx["selected_count"] = 1
                component_ctx["selected_items"] = ["テスト"]
                component_ctx["selected_ids"] = ["テスト"]
                component_ctx["values"] = ["テスト"]
                component_ctx["component"] = {
                    "id": handler.get("target_id")}
                self.run_handler(handler["event"], component_ctx,
                                 target_id=handler.get("target_id"))
        for modal in self.ir.get("modals", []):
            self.run_modal(
                modal["id"], self._dry_run_modal_values(modal, ctx),
                ctx)
        for sc in self.ir.get("schedules", []):
            self.run_schedule(sc["name"], ctx)
        for decl in self.ir.get("reminders", []):
            self.run_reminder(
                decl["name"],
                ["テスト"] * len(decl.get("params", [])), ctx)
        return self.actions

    # 💡 layout内のボタンをruntime._buttonと同じ形にする
    def _layout_button(self, button: dict, scope: dict[str, Any],
                       allow: list) -> dict:
        return {
            "kind": "button", "id": button["id"],
            "label": neutralize_mentions(to_text(
                self._expr(button["label"], scope)), allow),
            "style": button.get("style", "primary"),
            "url": self._expr(button["url"], scope)
            if button.get("url") is not None else None,
            "emoji": self._expr(button["emoji"], scope)
            if button.get("emoji") is not None else None,
            "disabled": bool(button.get("disabled")),
            "persistent": bool(button.get("persistent")),
        }

    # 💡 layout内の選択メニューをruntime._selectと同じ形にする
    def _layout_select(self, sel: dict, scope: dict[str, Any],
                       allow: list) -> dict:
        options = [{
            "value": to_text(self._expr(o["value"], scope)),
            "label": neutralize_mentions(to_text(
                self._expr(o["label"], scope)), allow),
            "description": neutralize_mentions(to_text(
                self._expr(o["description"], scope)), allow)
            if o.get("description") is not None else None,
            "emoji": self._expr(o["emoji"], scope)
            if o.get("emoji") is not None else None,
            "default": bool(o.get("default")),
        } for o in sel.get("options", [])]
        default_values: list[Any] = []
        if sel.get("default") is not None:
            raw = self._expr(sel["default"], scope)
            default_values = raw if isinstance(raw, list) else [raw]
            if sel.get("kind", "string") == "string":
                default_values = [to_text(v)
                                  for v in default_values]
                for option in options:
                    option["default"] = (
                        option["value"] in default_values)
        return {
            "kind": "select",
            "select_kind": sel.get("kind", "string"),
            "id": sel["id"],
            "placeholder": neutralize_mentions(to_text(
                self._expr(sel["placeholder"], scope)), allow)
            if sel.get("placeholder") is not None else None,
            "options": options,
            "channel_types": list(sel.get("channel_types", [])),
            "default_values": default_values,
            "min_values": sel.get("min_values", 1),
            "max_values": sel.get("max_values", 1),
            "disabled": bool(sel.get("disabled")),
            "persistent": bool(sel.get("persistent")),
        }

    # 💡 Components V2レイアウトをruntime._layoutと同じ形で評価する
    def _layout(self, layout: dict | None, scope: dict[str, Any],
                allow: list) -> dict | None:
        if not layout:
            return None
        state = {"count": 0, "text_total": 0}

        def option(item: dict, key: str) -> Any:
            raw = (item.get("options") or {}).get(key)
            return self._expr(raw, scope) if raw is not None else None

        def check_url(url: str, line: int, what: str) -> None:
            if not (url.startswith(
                    ("https://", "http://", "attachment://"))
                    and len(url) <= 2048):
                raise SabaError(
                    f"{what} は https:// か http:// で始まるURLに"
                    "してください。", line)

        def walk(item: dict) -> dict:
            state["count"] += 1
            kind = item.get("kind")
            line = item.get("line", 1)
            if kind == "container":
                color = None
                if option(item, "color") is not None:
                    text = to_text(option(item, "color"))
                    if not re.fullmatch(r"#[0-9A-Fa-f]{6}", text):
                        raise SabaError(
                            "color は #RRGGBB の形で書いてください。",
                            line)
                    color = int(text[1:], 16)
                return {"kind": "container", "color": color,
                        "spoiler": bool(option(item, "spoiler")),
                        "children": [walk(child) for child in
                                     item.get("children", [])]}
            if kind == "text":
                text = neutralize_mentions(to_text(
                    self._expr(item["value"], scope)), allow)
                state["text_total"] += len(text)
                if not text:
                    raise SabaError("layout の text が空です。", line)
                return {"kind": "text", "content": text}
            if kind == "separator":
                visible = option(item, "visible")
                return {"kind": "separator",
                        "visible": True if visible is None
                        else bool(visible),
                        "spacing": option(item, "spacing")
                        or "small"}
            if kind == "section":
                children = [walk(child) for child in
                            item.get("children", [])]
                accessory = item.get("accessory") or {}
                if "button" in accessory:
                    state["count"] += 1
                    accessory_data = self._layout_button(
                        accessory["button"], scope, allow)
                elif "item" in accessory:
                    accessory_data = walk(accessory["item"])
                else:
                    raise SabaError(
                        "section のアクセサリがありません。", line)
                return {"kind": "section", "children": children,
                        "accessory": accessory_data}
            if kind in ("thumbnail", "image"):
                what = ("thumbnail" if kind == "thumbnail"
                        else "gallery の image")
                url = to_text(self._expr(item["value"], scope))
                check_url(url, line, what)
                description = None
                if option(item, "description") is not None:
                    description = neutralize_mentions(
                        to_text(option(item, "description")), allow)
                    if len(description) > 1024:
                        raise SabaError(
                            f"{kind} の description は1024文字以内に"
                            "してください。", line)
                return {"kind": kind, "url": url,
                        "description": description,
                        "spoiler": bool(option(item, "spoiler"))}
            if kind == "gallery":
                return {"kind": "gallery",
                        "children": [walk(child) for child in
                                     item.get("children", [])]}
            if kind == "action_row":
                buttons = []
                for button in item.get("buttons", []):
                    state["count"] += 1
                    buttons.append(self._layout_button(
                        button, scope, allow))
                selects = []
                for sel in item.get("selects", []):
                    state["count"] += 1
                    selects.append(self._layout_select(
                        sel, scope, allow))
                return {"kind": "action_row", "buttons": buttons,
                        "selects": selects}
            raise SabaError("知らない layout 部品です。", line)

        items = [walk(item) for item in layout.get("items", [])]
        if state["count"] > 40:
            raise SabaError(
                "layout の部品は合計40件までです。",
                layout.get("line", 1))
        if state["text_total"] > 4000:
            raise SabaError(
                "layout の text は合計4000文字以内にしてください。",
                layout.get("line", 1))
        return {"kind": "layout", "items": items}

    # 💡 payloadを評価してアクションへ載せる形にする
    def _payload(self, payload: dict | None,
                 scope: dict[str, Any]) -> dict | None:
        if not payload:
            return None
        allow = list(payload.get("allow_mentions", []))
        embeds = []
        for embed in payload.get("embeds", []):
            item = {}
            for key, value, _line in embed.get("items", []):
                evaluated = self._expr(value, scope)
                item[key] = (neutralize_mentions(
                    to_text(evaluated), allow)
                    if isinstance(evaluated, str) else evaluated)
            item["fields"] = [{
                "name": neutralize_mentions(to_text(
                    self._expr(f["name"], scope)), allow),
                "value": neutralize_mentions(to_text(
                    self._expr(f["value"], scope)), allow),
                "inline": bool(f.get("inline")),
            } for f in embed.get("fields", [])]
            embeds.append(item)
        buttons = []
        for button in payload.get("buttons", []):
            buttons.append({
                "id": button["id"],
                "label": neutralize_mentions(to_text(
                    self._expr(button["label"], scope)), allow),
                "style": button.get("style", "primary"),
                "url": self._expr(button["url"], scope)
                if button.get("url") is not None else None,
                "emoji": self._expr(button["emoji"], scope)
                if button.get("emoji") is not None else None,
                "disabled": bool(button.get("disabled")),
                "persistent": bool(button.get("persistent")),
            })
        selects = []
        for sel in payload.get("selects", []):
            selects.append({
                "id": sel["id"], "kind": sel.get("kind", "string"),
                "placeholder": neutralize_mentions(to_text(
                    self._expr(sel["placeholder"], scope)), allow)
                if sel.get("placeholder") is not None else None,
                "options": [{
                    "value": self._expr(o["value"], scope),
                    "label": neutralize_mentions(to_text(
                        self._expr(o["label"], scope)), allow),
                    "description": neutralize_mentions(to_text(
                        self._expr(o["description"], scope)), allow)
                    if o.get("description") is not None else None,
                    "emoji": self._expr(o["emoji"], scope)
                    if o.get("emoji") is not None else None,
                    "default": bool(o.get("default")),
                } for o in sel.get("options", [])],
                "min_values": sel.get("min_values", 1),
                "max_values": sel.get("max_values", 1),
                "disabled": bool(sel.get("disabled")),
                "persistent": bool(sel.get("persistent")),
                "channel_types": list(sel.get("channel_types", [])),
                "default": self._expr(sel["default"], scope)
                if sel.get("default") is not None else None,
            })
        poll_decl = payload.get("poll")
        poll = None
        if poll_decl:
            poll = {
                "question": neutralize_mentions(to_text(
                    self._expr(poll_decl["question"], scope)), allow)
                if poll_decl.get("question") is not None else None,
                "answers": [{
                    "text": neutralize_mentions(to_text(
                        self._expr(a["text"], scope)), allow),
                    "emoji": self._expr(a["emoji"], scope)
                    if a.get("emoji") is not None else None,
                } for a in poll_decl.get("answers", [])],
                "duration_hours": self._expr(
                    poll_decl["duration_hours"], scope)
                if poll_decl.get("duration_hours") is not None
                else None,
                "multiple": bool(poll_decl.get("multiple")),
            }
        return {
            "content": neutralize_mentions(to_text(
                self._expr(payload["content"], scope)), allow)
            if payload.get("content") is not None else None,
            "embeds": embeds,
            "buttons": buttons,
            "selects": selects,
            "poll": poll,
            "reference": self._expr(payload["reference"], scope)
            if payload.get("reference") is not None else None,
            "stickers": [self._expr(st, scope)
                         for st in payload.get("stickers", [])],
            "media_urls": [[kind, to_text(self._expr(url, scope))]
                           for kind, url in
                           payload.get("media_urls", [])],
            "pages": [{
                "content": neutralize_mentions(to_text(
                    self._expr(page["content"], scope)), allow)
                if page.get("content") is not None else None,
                "embeds": self._payload(
                    {"embeds": page.get("embeds", []),
                     "allow_mentions": allow}, scope)["embeds"],
            } for page in payload.get("pages", [])],
            # 💡 layoutが無いときはキー自体を出さない
            # 💡 （他実行系のdry-run出力とそろえる）
            **({"layout": self._layout(
                payload.get("layout"), scope, allow)}
               if payload.get("layout") else {}),
            "timeout": payload.get("timeout"),
            "owner_only": bool(payload.get("owner_only")),
            # 💡 silent は通知なし送信の明示だけを保持する
            "silent": bool(payload.get("silent", False)),
            "allow_mentions": allow,
            "allow_targets": [
                self._expr(t, scope)
                for t in payload.get("allow_targets", [])],
            "attachments": [
                self._host_summary(self._expr(a, scope))
                for a in payload.get("attachments", [])],
            "clear_attachments": bool(
                payload.get("clear_attachments", False)),
        }

    # 💡 アクション本文とpayloadをそろえる
    def _message_action(self, kind: str, stmt: dict,
                        scope: dict[str, Any]) -> dict:
        payload = self._payload(stmt.get("payload"), scope)
        if payload and payload.get("content") is not None:
            text = payload["content"]
        elif stmt.get("value") is not None:
            text = neutralize_mentions(
                to_text(self._expr(stmt["value"], scope)),
                payload.get("allow_mentions") if payload else None)
        else:
            text = ""
        action = {"kind": kind, "text": text}
        if payload is not None:
            action["payload"] = payload
            action["embeds"] = payload["embeds"]
            action["buttons"] = payload["buttons"]
            action["selects"] = payload["selects"]
            action["poll"] = payload["poll"]
            action["pages"] = payload["pages"]
            if payload.get("layout") is not None:
                action["layout"] = payload["layout"]
        return action

    def _run_body(self, body: list[dict],
                  scope: dict[str, Any]) -> None:
        try:
            for stmt in body:
                self._stmt(stmt, scope)
        except _Stop:
            pass

    # 💡 ブロックスコープ（runtime._exec_block と同じ）。
    # 💡 ブロック内でletし直した既存の名前は外側の値へ戻し、
    # 💡 初めてletした名前は外でも使える。代入はそのまま残る
    def _exec_block(self, body: list[dict],
                    scope: dict[str, Any]) -> None:
        names: set[str] = set()
        stack = list(body)
        while stack:
            stmt = stack.pop()
            if not isinstance(stmt, dict):
                continue
            if stmt.get("op") == "let":
                names.add(stmt["name"])
            for attr in ("then", "else", "body", "catch_body",
                         "finally_body"):
                child = stmt.get(attr)
                if isinstance(child, list):
                    stack.extend(child)
        shadowed = {name: scope[name] for name in names
                    if name in scope}
        try:
            for stmt in body:
                self._stmt(stmt, scope)
        finally:
            for name, value in shadowed.items():
                scope[name] = value

    def _stmt(self, stmt: dict, scope: dict[str, Any]) -> None:
        self.steps += 1
        if self.steps > MAX_STEPS:
            raise SabaError(
                "実行が長すぎるため止めました"
                f"（命令数上限 {MAX_STEPS}）。"
                "ループの条件を確認してください。",
                stmt.get("line", 1))
        op = stmt["op"]
        if op == "reply":
            action = self._message_action("reply", stmt, scope)
            action["ephemeral"] = bool(stmt.get("ephemeral"))
            self.actions.append(action)
            self._last_message = self._message_record(action)
        elif op == "log":
            self.actions.append({
                "kind": "log",
                "text": to_text(self._expr(stmt["value"], scope)),
                "level": stmt.get("level", "info")})
        elif op == "if":
            branch = (stmt["then"]
                      if self._expr(stmt["condition"], scope)
                      else stmt["else"])
            self._exec_block(branch, scope)
        elif op in ("let", "assign"):
            value = self._expr(stmt["value"], scope)
            if op == "assign":
                value = self._apply_assign(
                    scope.get(stmt["name"]), value,
                    stmt.get("assign_op", "="))
            scope[stmt["name"]] = value
        elif op == "assign_property":
            target = self._expr(stmt["target"], scope)
            if not isinstance(target, dict):
                raise SabaError(
                    "保存先が見つかりません。"
                    "storeの項目へ代入してください。",
                    stmt.get("line", 1))
            target[stmt["name"]] = self._apply_assign(
                target.get(stmt["name"]),
                self._expr(stmt["value"], scope),
                stmt.get("assign_op", "="))
        elif op == "reset":
            target_expr = stmt["target"]
            target = self._expr(target_expr["target"], scope)
            field = target_expr["name"]
            default = None
            for st in self.ir.get("stores", []):
                for f in st["fields"]:
                    if f["name"] == field and f.get("has_default"):
                        default = copy.deepcopy(f.get("default"))
            if isinstance(target, dict):
                target[field] = default
        elif op == "show_modal":
            modal = next((m for m in self.ir.get("modals", [])
                          if m["id"] == stmt["modal"]), None)
            if modal is None:
                raise SabaError(
                    f"モーダルがありません: {stmt['modal']}。"
                    + suggestion_suffix(
                        stmt["modal"],
                        [m["id"] for m in self.ir.get("modals", [])]),
                    stmt.get("line", 1))
            self.actions.append({
                "kind": "show_modal", "modal": stmt["modal"],
                "title": modal.get("title", ""),
                "fields": modal.get("fields", []),
                "defaults": self._expr(stmt["defaults"], scope)
                if stmt.get("defaults") is not None else None})
        elif op == "send":
            channel = self._expr(stmt["channel"], scope)
            action = self._message_action("send", stmt, scope)
            action["channel"] = (
                channel.get("id", channel.get("name"))
                if isinstance(channel, dict) else to_text(channel))
            self.actions.append(action)
            self._last_message = self._message_record(action)
        elif op in ("update", "followup"):
            action = self._message_action(op, stmt, scope)
            action["ephemeral"] = bool(stmt.get("ephemeral"))
            self.actions.append(action)
            self._last_message = self._message_record(action)
        elif op == "remind":
            record = {
                "id": str(len(self.pending_reminders) + 1),
                "name": stmt["name"],
                "args": [self._expr(a, scope)
                         for a in stmt.get("args", [])],
                "delay_seconds": self._expr(
                    stmt["delay_seconds"], scope)
                if stmt.get("delay_seconds") is not None else None,
                "at_text": self._expr(stmt["at_text"], scope)
                if stmt.get("at_text") is not None else None,
            }
            self.pending_reminders.append(record)
            self.actions.append({"kind": "remind", **record})
        elif op == "defer":
            self.actions.append({
                "kind": "defer",
                "ephemeral": bool(stmt.get("ephemeral")),
                "thinking": bool(stmt.get("thinking"))})
        elif op == "disable_components":
            self.actions.append({"kind": "disable_components"})
        elif op == "break":
            raise _Break()
        elif op == "continue":
            raise _Continue()
        elif op == "throw":
            raise _Throw(self._expr(stmt["value"], scope),
                         stmt.get("line", 1))
        elif op == "try":
            try:
                self._exec_block(stmt["body"], scope)
            except (_Stop, _Return, _Break, _Continue):
                raise
            except Exception as exc:  # 💡 catchで受ける
                if not stmt.get("has_catch"):
                    raise
                if stmt.get("catch_name"):
                    # 💡 catch変数は本体実行系と同じ
                    # 💡 {message, line, filename} のレコードにする。
                    # 💡 throwした値もmessageへ寄せる
                    if isinstance(exc, _Throw):
                        value = exc.value
                        message = to_text(
                            value["message"]
                            if isinstance(value, dict)
                            and "message" in value else value)
                        line = exc.line
                    elif isinstance(exc, SabaError):
                        message = exc.message
                        line = exc.line or stmt.get("line", 1)
                    else:
                        message = str(exc)
                        line = stmt.get("line", 1)
                    scope[stmt["catch_name"]] = {
                        "message": message, "line": line,
                        "filename": ""}
                self._exec_block(stmt["catch_body"], scope)
            finally:
                self._exec_block(
                    stmt.get("finally_body", []), scope)
        elif op == "stop":
            raise _Stop()
        elif op == "return":
            value = (self._expr(stmt["value"], scope)
                     if stmt.get("value") is not None else None)
            raise _Return(value)
        elif op == "for":
            iterable = self._expr(stmt["iterable"], scope)
            items = (iterable.items()
                     if isinstance(iterable, dict) else iterable)
            missing = object()
            previous = scope.get(stmt["name"], missing)
            previous_value = (
                scope.get(stmt["value_name"], missing)
                if stmt.get("value_name") else missing)
            try:
                for item in items:
                    if isinstance(iterable, dict):
                        scope[stmt["name"]] = item[0]
                        if stmt.get("value_name"):
                            scope[stmt["value_name"]] = item[1]
                    else:
                        scope[stmt["name"]] = item
                    try:
                        self._exec_block(stmt["body"], scope)
                    except _Break:
                        break
                    except _Continue:
                        continue
            finally:
                if previous is missing:
                    scope.pop(stmt["name"], None)
                else:
                    scope[stmt["name"]] = previous
                if stmt.get("value_name"):
                    if previous_value is missing:
                        scope.pop(stmt["value_name"], None)
                    else:
                        scope[stmt["value_name"]] = previous_value
        elif op == "while":
            while self._expr(stmt["condition"], scope):
                try:
                    self._exec_block(stmt["body"], scope)
                except _Break:
                    break
                except _Continue:
                    continue
        elif op == "assign_index":
            target = self._expr(stmt["target"], scope)
            index = self._expr(stmt["index"], scope)
            if not isinstance(target, (dict, list)):
                raise SabaError(
                    "代入先が見つかりません。"
                    "レコードかリストへ代入してください。",
                    stmt.get("line", 1))
            current = (target.get(index) if isinstance(target, dict)
                       else target[index]
                       if isinstance(index, int)
                       and -len(target) <= index < len(target)
                       else None)
            value = self._apply_assign(
                current, self._expr(stmt["value"], scope),
                stmt.get("assign_op", "="))
            if isinstance(target, dict):
                target[index] = value
            else:
                target[index] = value
        elif op == "edit_message":
            target = self._expr(stmt["target"], scope)
            action = self._message_action("edit_message", stmt, scope)
            action["target"] = (
                target.get("id", target.get("name"))
                if isinstance(target, dict) else to_text(target))
            self.actions.append(action)
        elif op == "typing":
            channel = (self._expr(stmt["channel"], scope)
                       if stmt.get("channel") is not None else None)
            self.actions.append({
                "kind": "typing",
                "channel": channel.get("id", channel.get("name"))
                if isinstance(channel, dict)
                else to_text(channel) if channel is not None
                else None})
        elif op == "action":
            self._run_action(stmt, scope)
        elif op == "expr":
            self._expr(stmt["value"], scope)
        else:
            raise SabaError(
                f"中間表現の命令に対応していません: {op}",
                stmt.get("line", 1))

    # 💡 代入演算子（= / += / -= / *= / /=）を共通で処理する
    def _apply_assign(self, current: Any, value: Any,
                      assign_op: str) -> Any:
        if assign_op == "=":
            return value
        base = 0 if current is None else current
        if assign_op == "+=":
            return normalize_number(base + value)
        if assign_op == "-=":
            return normalize_number(base - value)
        if assign_op == "*=":
            return normalize_number(base * value)
        if assign_op == "/=":
            return normalize_number(base / value)
        raise SabaError(f"代入演算子に対応していません: {assign_op}", 1)

    # 💡 実行値は倍精度へそろえる（大きな整数は丸める）
    def _expr(self, expr: dict, scope: dict[str, Any]) -> Any:
        return normalize_number(self._expr_inner(expr, scope))

    def _expr_inner(self, expr: dict,
                    scope: dict[str, Any]) -> Any:
        kind = expr["kind"]
        if kind == "message_effect":
            self._stmt(expr["stmt"], scope)
            return getattr(self, "_last_message", None)
        if kind == "literal":
            return expr["value"]
        if kind == "template":
            return "".join(
                p if isinstance(p, str)
                else to_text(self._expr(p, scope))
                for p in expr["parts"])
        if kind == "var":
            if expr["name"] not in scope:
                names = [k for k in scope
                         if not k.startswith("__")]
                raise SabaError(
                    f"知らない名前です: {expr['name']}。"
                    + suggestion_suffix(expr["name"], names),
                    expr.get("line", 1))
            return scope[expr["name"]]
        if kind == "record":
            return {k: self._expr(v, scope)
                    for k, v in expr["items"]}
        if kind == "method":
            target = self._expr(expr["target"], scope)
            args = [self._expr(a, scope) for a in expr["args"]]
            if expr["name"] in {"has_role", "has_any_role",
                                "has_all_roles"}:
                return self._has_role(target, args, expr["name"])
            if expr["name"] in {"has_permission",
                                "has_any_permission",
                                "has_all_permissions"}:
                return self._has_permission(
                    target, args, expr["name"])
            # 💡 guild.channel("名前") 等は dry-run では名前を保持する
            if isinstance(target, dict) and callable(
                    target.get(expr["name"])):
                return target[expr["name"]](*args)
            label = to_text(args[0]) if args else expr["name"]
            return {"id": label, "name": label,
                    "kind": expr["name"]}
        if kind == "property":
            target = self._expr(expr["target"], scope)
            if isinstance(target, dict):
                # 💡 実フィールド（voice.queue_count・attachment.size等）を
                # 優先し、無いときだけ要素数や *_count を件数として補う
                if expr["name"] in target:
                    return target[expr["name"]]
                if expr["name"] in {"length", "count", "size"}:
                    return len(target)
                if expr["name"].endswith("_count"):
                    rows = target.get(expr["name"][:-6] + "s")
                    return len(rows) if isinstance(rows, list) else 0
                return None
            if expr["name"] in {"length", "count", "size"} and \
                    isinstance(target, (str, list)):
                return len(target)
            return getattr(target, expr["name"], None)
        if kind == "unary":
            value = self._expr(expr["operand"], scope)
            if expr["op"] == "not":
                return not value
            if expr["op"] == "exists":
                return value is not None
            return -value
        if kind == "binary":
            return self._binary(expr, scope)
        if kind == "list":
            return [self._expr(i, scope) for i in expr["items"]]
        if kind == "index":
            # 💡 添字の意味論は本体実行系（runtime.py）とそろえる。
            # 💡 欠けたキー・範囲外を黙ってNoneにせず日本語エラーにする
            target = self._expr(expr["target"], scope)
            index = self._expr(expr["index"], scope)
            line = expr.get("line", 1)
            if isinstance(target, dict):
                if not isinstance(index, str):
                    raise SabaError(
                        "レコードのキーは文字列にしてください。", line)
                if index not in target:
                    raise SabaError(
                        f"レコードにキー {index} がありません。", line)
                return target[index]
            if not isinstance(target, (list, str)):
                raise SabaError(
                    "添字を使えるのはリスト・文字列・レコードです。",
                    line)
            if (not isinstance(index, (int, float))
                    or isinstance(index, bool)
                    or not float(index).is_integer()):
                raise SabaError("添字は整数にしてください。", line)
            position = int(index)
            if position < 0:
                position += len(target)
            if not 0 <= position < len(target):
                raise SabaError(
                    f"添字 {int(index)} は範囲外です"
                    f"（{len(target)}件）。", line)
            return target[position]
        if kind == "call":
            return self._call(expr, scope)
        raise SabaError(
            f"中間表現の式に対応していません: {kind}",
            expr.get("line", 1))

    def _binary(self, expr: dict, scope: dict[str, Any]) -> Any:
        op = expr["op"]
        if op == "and":
            return bool(self._expr(expr["left"], scope)) and bool(
                self._expr(expr["right"], scope))
        if op == "or":
            return bool(self._expr(expr["left"], scope)) or bool(
                self._expr(expr["right"], scope))
        left = self._expr(expr["left"], scope)
        right = self._expr(expr["right"], scope)
        ops = {
            "==": lambda: left == right,
            "!=": lambda: left != right,
            "<": lambda: left < right,
            "<=": lambda: left <= right,
            ">": lambda: left > right,
            ">=": lambda: left >= right,
            "+": lambda: left + right,
            "-": lambda: left - right,
            "*": lambda: left * right,
            "/": lambda: left / right,
            "%": lambda: left % right,
            "contains": lambda: right in left,
            "in": lambda: left in right,
        }
        if op not in ops:
            raise SabaError(
                f"中間表現の演算子に対応していません: {op}",
                expr.get("line", 1))
        return ops[op]()

    def _call(self, expr: dict, scope: dict[str, Any]) -> Any:
        name = expr["name"]
        args = [self._expr(a, scope) for a in expr["args"]]
        if name in ("append", "push") and len(args) == 2:
            args[0].append(args[1])
            return args[0]
        if name in ("len", "count") and len(args) == 1:
            return 0 if args[0] is None else len(args[0])
        if name in ("member_store_for", "guild_store_for") \
                and len(args) == 1:
            scope_name = ("member" if name == "member_store_for"
                          else "guild")
            target = args[0]
            tid = (target.get("id") if isinstance(target, dict)
                   else target)
            context = scope.get("__context__", {})
            if scope_name == "member":
                return self._store_for(
                    scope_name, context, member_id=tid)
            return self._store_for(
                scope_name, context, guild_id=tid)
        if name == "text" and len(args) == 1:
            return to_text(args[0])
        if name == "number" and len(args) == 1:
            return float(args[0])
        if name == "integer" and len(args) == 1:
            return int(float(args[0]))

        if name == "append_record" and len(args) == 3:
            history_name, member, record = args
            decl = next((h for h in self.ir.get("histories", [])
                         if h["name"] == history_name), None)
            if decl is None:
                raise SabaError(
                    f"履歴 {history_name} が宣言されていません。",
                    expr.get("line", 1))
            entries = self.histories.setdefault(history_name, [])
            member_id = (member.get("id")
                         if isinstance(member, dict) else member)
            entries.append({
                "member_id": member_id,
                "record": copy.deepcopy(record)})
            limit = int(decl.get("limit") or 10000)
            del entries[:-limit]
            return None
        if name in ("recent_records", "count_records") and args:
            history_name = args[0]
            member = args[2] if len(args) > 2 else None
            if name == "count_records" and len(args) == 2:
                member = args[1]
            member_id = (member.get("id")
                         if isinstance(member, dict) else member)
            entries = [
                e for e in self.histories.get(history_name, [])
                if member is None
                or e.get("member_id") == member_id]
            if name == "count_records":
                return len(entries)
            limit = int(args[1]) if len(args) > 1 else 20
            return [copy.deepcopy(e["record"])
                    for e in reversed(entries[-limit:])]
        if name == "reminder_count" and not args:
            return len(self.pending_reminders)
        if name == "schedule_reminder" and len(args) >= 2:
            values = args[2] if len(args) > 2 else {}
            decl = next((r for r in self.ir.get("reminders", [])
                         if r["name"] == args[0]), None)
            if decl is None:
                raise SabaError(
                    f"reminder {args[0]} が宣言されていません。",
                    expr.get("line", 1))
            record = {
                "id": str(len(self.pending_reminders) + 1),
                "name": args[0],
                "args": [values.get(p) if isinstance(
                    values, dict) else None
                    for p in decl.get("params", [])],
                "delay_seconds": args[1], "at_text": None}
            self.pending_reminders.append(record)
            return record["id"]
        if name == "cancel_reminder" and len(args) == 1:
            before = len(self.pending_reminders)
            self.pending_reminders[:] = [
                r for r in self.pending_reminders
                if str(r.get("id")) != str(args[0])]
            return len(self.pending_reminders) != before
        if name == "list_reminders" and not args:
            return copy.deepcopy(self.pending_reminders)

        if name in HOST_BUILTINS:
            return self._host_builtin(name, args, scope,
                                      expr.get("line", 1))
        # 💡 純粋な組み込み（文字列・数値・レコード・リスト）
        pure = self._pure_builtin(name, args, expr.get("line", 1))
        if pure is not _PURE_MISSING:
            return pure
        if name in self.functions:
            fn = self.functions[name]
            inner = dict(scope)
            inner.update(zip(fn["params"], args))
            try:
                for s in fn["body"]:
                    self._stmt(s, inner)
            except _Return as ret:
                return ret.value
            return None
        known = ["append", "len", "count", "text", "number",
                 "integer", "member_store_for", "guild_store_for",
                 "append_record", "recent_records", "count_records",
                 "reminder_count", "schedule_reminder",
                 "cancel_reminder", "list_reminders",
                 "trim", "strip", "lower", "upper", "title_case", "capitalize", "reverse_text", "lines", "words", "is_blank", "starts_with", "ends_with", "index_of", "find_text", "last_index_of", "remove_prefix", "remove_suffix", "count_text", "replace", "split", "substring", "slice_text", "repeat_text", "pad_left", "pad_right", "truncate_text", "parse_number", "to_number", "to_text", "to_string", "format_number", "replace_dict", "apply_dictionary", "round_number", "floor_number", "ceil_number", "abs_number", "percent", "format_percent", "clamp_number", "min_number", "max_number", "keys", "values", "dict_values", "entries", "dict_entries", "dict_get", "get_value", "dict_set", "set_value", "dict_remove", "remove_key", "delete_key", "dict_has", "has_key", "dict_merge", "merge_records", "merge", "dict_from_entries", "range", "enumerate", "sort_list", "sorted_list", "reverse_list", "reversed_list", "unique_list", "unique", "join", "first", "last", "sum",
                 "random_int", "random_number", "chance", "choice",
                 "random_choice", "shuffle",
                 *self.functions]
        raise SabaError(
            f"中間表現の組み込みに対応していません: {name}。"
            + suggestion_suffix(name, known)
            + "Python版ではそのまま実行できます。",
            expr.get("line", 1))


    # 💡 send等の戻り値（決定的なメッセージ記録）
    def _message_record(self, action: dict[str, Any]) -> dict:
        self._message_counter += 1
        return {"id": f"dry-run-message-{self._message_counter}",
                "content": action.get("text", ""),
                "channel_id": action.get("channel"),
                "embeds": action.get("embeds", []),
                "attachments": (action.get("payload") or {}).get(
                    "attachments", [])}

    # 💡 ロール保持判定（文脈のroles/role_idsを実判定する）
    def _has_role(self, target: Any, args: list[Any],
                  name: str = "has_role") -> bool:
        if not isinstance(target, dict):
            return False
        held = {to_text(r.get("id") if isinstance(r, dict) else r)
                for r in target.get("roles", [])}
        held.update(to_text(r) for r in target.get("role_ids", []))
        wanted = [to_text(a.get("id") if isinstance(a, dict) else a)
                  for a in args]
        if name == "has_all_roles":
            return all(w in held for w in wanted)
        return any(w in held for w in wanted)

    # 💡 権限判定（administratorは全権限として扱う）
    def _has_permission(self, target: Any, args: list[Any],
                        name: str = "has_permission") -> bool:
        if not isinstance(target, dict):
            return False
        held = {to_text(v) for v in target.get("permissions", [])}
        if "administrator" in held:
            return True
        wanted = [to_text(a) for a in args]
        if name == "has_all_permissions":
            return all(w in held for w in wanted)
        return any(w in held for w in wanted)

    # 💡 Discord操作文。実接続はホスト、dry-runはaction記録
    def _run_action(self, stmt: dict, scope: dict[str, Any]) -> None:
        name = stmt["name"]
        line = stmt.get("line", 1)
        if name == "leave_guild" and not self.ir.get(
                "bot", {}).get("guild_leave"):
            raise SabaError(
                "leave_guild には bot 宣言の guild_leave enabled "
                "が必要です。", line)
        args = [self._expr(a, scope) for a in stmt.get("args", [])]
        options = {k: self._expr(v, scope) for k, v in
                   stmt.get("options", {}).items()}
        if name in VOICE_ACTIONS:
            self._run_voice_action(name, args, options, scope, line)
            return
        payload = self._payload(stmt.get("payload"), scope) \
            if stmt.get("payload") else None
        if self.host is not None:
            self.host("action:" + name, args,
                      {"options": options, "payload": payload}, line)
            return
        self.actions.append({
            "kind": "action", "name": name,
            "args": self._host_summary(args),
            "options": self._host_summary(options)})

    # 💡 音声操作文。正規形へそろえ、実接続はホスト経由で
    # 💡 音声サイドカーへ委譲し、dry-runはアクション記録だけにする。
    # 💡 接続状態の前提はサイドカーが判定し、安全機構はここで検査する
    def _run_voice_action(self, name: str, args: list[Any],
                          options: dict[str, Any],
                          scope: dict[str, Any], line: int) -> None:
        context = scope.get("__context__", {})
        guild = scope.get("guild") or context.get("guild")
        guild_id = (to_text(guild.get("id"))
                    if isinstance(guild, dict) else "")
        status = self._voice_status_for(
            guild_id, context.get("voice"))
        queue = self._voice_queues.setdefault(guild_id, [])
        actions = normalize_voice_action(
            name, guild_id, args, options,
            bot=self.ir.get("bot", {}), environ=self.environ,
            notice_channel=scope.get("channel")
            or context.get("channel"),
            queue_count=len(queue), line=line)
        for action in actions:
            if action["kind"] == "send":
                # 💡 録音告知は通常送信。メンションは無効化済み
                if self.host is not None:
                    self.host("action:send", [action["text"]],
                              {"options": {}, "payload": None,
                               "channel_id": action["channel"]},
                              line)
                else:
                    self.actions.append(action)
                continue
            public = {key: value for key, value in action.items()
                      if not key.startswith("_")}
            if self.host is not None:
                # 💡 ホストは正規アクションをそのままサイドカーへ送る
                self.host("voice_action", [public], {}, line)
            else:
                self.actions.append(public)
            apply_voice_action(status, queue, action)

    # 💡 env許可・秘密名検査
    def _env_name(self, name: str, args: list[Any], line: int) -> str:
        env_name = args[0] if args else None
        if not isinstance(env_name, str) or not env_name:
            raise SabaError(
                f"{name} の1番目は環境変数名の固定文字列に"
                "してください。", line)
        if is_secret_env_name(env_name):
            raise SabaError(
                f"環境変数 {env_name} は秘密情報らしい名前のため"
                "読めません。", line)
        if env_name not in self.ir.get("bot", {}).get(
                "env_allow", []):
            raise SabaError(
                f"環境変数 {env_name} は bot 宣言の env allow に"
                "ありません。", line)
        return env_name

    def _env_state(self, env_name: str, line: int) -> dict | None:
        if env_name not in self.ir.get("bot", {}).get(
                "env_override", []):
            return None
        if not self.shared_store_path and not self._dry_run:
            raise SabaError(
                f"環境変数 {env_name} の上書き保存先が指定されて"
                "いません。SABA_SHARED_STORE_PATH で共有先を"
                "指定してください。", line)
        raw = self.shared_data.setdefault(
            "__env_override__", {}).get(env_name)
        state = normalize_env_override(raw)
        if state is None:
            raise SabaError(
                f"環境変数 {env_name} の上書き状態が壊れています。",
                line)
        return state

    # 💡 ホスト組み込みの共通入口
    # 💡 store列挙・集計。Python実接続（runtime._store_aggregate）と
    # 同じ意味論で、範囲・項目・shared振り分け・現在サーバー絞り込みを行う
    def _store_aggregate(self, name: str, args: list[Any],
                         ctx: dict[str, Any], line: int) -> Any:
        if name == "top_members":
            scope_name = "member"
            field_name = to_text(args[0]) if args else ""
            raw_limit = args[1] if len(args) > 1 else 0
            if not isinstance(raw_limit, (int, float)) or \
                    isinstance(raw_limit, bool) or \
                    int(raw_limit) != raw_limit or \
                    not 1 <= int(raw_limit) <= 100:
                raise SabaError(
                    "top_members の件数は1〜100にしてください。", line)
            limit = int(raw_limit)
        else:
            scope_name = to_text(args[0]) if args else ""
            field_name = to_text(args[1]) if len(args) > 1 else ""
            limit = 0
        if scope_name not in {"guild", "member", "global"}:
            raise SabaError(
                "store の範囲は guild、member、global の"
                "どれかです。", line)
        decl = next((st for st in self.ir.get("stores", [])
                     if st.get("scope") == scope_name), None)
        if decl is None:
            raise SabaError(
                f"store {scope_name} の宣言が必要です。", line)
        field_decl = next(
            (f for f in decl.get("fields", [])
             if f.get("name") == field_name), None)
        if field_decl is None:
            raise SabaError(
                f"{scope_name}_store に項目 {field_name} が"
                "ありません。使えるのは "
                + "、".join(f.get("name", "")
                            for f in decl.get("fields", []))
                + " です。", line)
        data = (self.shared_data if field_decl.get("shared")
                else self.store_data)
        guild = ctx.get("guild") or {}
        guild_id = to_text(guild.get("id")) \
            if isinstance(guild, dict) else ""
        rows: list[dict[str, Any]] = []
        for key, bucket in data.items():
            if not isinstance(bucket, dict) \
                    or field_name not in bucket:
                continue
            if scope_name == "member":
                if not key.startswith("member:"):
                    continue
                scope_id = key[len("member:"):]
                saved_guild, _, member_id = \
                    scope_id.partition(":")
                if guild_id and saved_guild != guild_id:
                    continue
                rows.append({
                    "id": scope_id, "guild_id": saved_guild,
                    "member_id": member_id,
                    "value": copy.deepcopy(bucket[field_name])})
            elif scope_name == "guild":
                if not key.startswith("guild:"):
                    continue
                scope_id = key[len("guild:"):]
                rows.append({
                    "id": scope_id, "guild_id": scope_id,
                    "value": copy.deepcopy(bucket[field_name])})
            else:
                if key != "global":
                    continue
                rows.append({
                    "id": "global",
                    "value": copy.deepcopy(bucket[field_name])})
        if name == "store_count":
            return len(rows)
        if name == "store_sum":
            total = sum(float(row["value"] or 0) for row in rows)
            return int(total) if float(total).is_integer() else total
        if name == "store_entries":
            rows.sort(key=lambda row: str(row["id"]))
            return rows
        # 💡 top_members: 数値の大きい順、同点はメンバーID順
        if field_decl.get("type") != "number":
            raise SabaError(
                "top_members は数値の項目だけに使えます。", line)
        if not guild_id:
            raise SabaError(
                "top_members はサーバー内だけで使えます。", line)
        rows.sort(key=lambda row: (-float(row["value"] or 0),
                                   str(row["member_id"])))
        members = guild.get("members") \
            if isinstance(guild, dict) else None
        result: list[dict[str, Any]] = []
        for rank, row in enumerate(rows[:limit], start=1):
            member_id = str(row["member_id"])
            member = None
            if isinstance(members, list):
                member = next(
                    (m for m in members
                     if isinstance(m, dict)
                     and to_text(m.get("id")) == member_id), None)
            if member is None:
                for person_key in ("member", "author"):
                    person = ctx.get(person_key)
                    if isinstance(person, dict) and \
                            to_text(person.get("id")) == member_id:
                        member = person
                        break
            display = ""
            mention = ""
            if isinstance(member, dict):
                display = to_text(member.get("display_name")
                                  or member.get("name"))
                mention = to_text(member.get("mention"))
            result.append({
                "rank": rank, "member_id": member_id,
                "name": display or member_id,
                "mention": mention or f"<@{member_id}>",
                "value": row["value"],
                "member": copy.deepcopy(member)
                if isinstance(member, dict) else None})
        return result

    # 💡 メディア組み込みの決定的な記述子（偽Discordの寸法計算と同じ）
    def _media_builtin(self, name: str, args: list[Any],
                       line: int) -> Any:
        def options_at(index: int) -> dict:
            if len(args) > index and isinstance(args[index], dict):
                return args[index]
            return {}

        def source_dims(source: Any) -> tuple[int, int]:
            if isinstance(source, dict):
                width = int(source.get("width") or 0)
                height = int(source.get("height") or 0)
                if width and height:
                    return width, height
                label = to_text(source.get("filename")
                                or source.get("path") or "")
            else:
                label = to_text(source)
            # 💡 偽Discordの合成PNGは64x64
            if label.lower().endswith(".png"):
                return 64, 64
            return 0, 0

        def descriptor(path: str, width: int, height: int,
                       options: dict) -> dict:
            filename = path.replace("\\", "/").rstrip(
                "/").split("/")[-1] or "file"
            spoiler = bool(options.get("spoiler"))
            if spoiler and not filename.startswith("SPOILER_"):
                filename = "SPOILER_" + filename
            extension = (filename.rsplit(".", 1)[-1].lower()
                         if "." in filename else "")
            content_types = {
                "png": "image/png", "jpg": "image/jpeg",
                "jpeg": "image/jpeg", "gif": "image/gif",
                "webp": "image/webp", "bmp": "image/bmp"}
            return {
                "id": "dry-run-attachment", "name": filename,
                "filename": filename, "url": path, "size": 0,
                "spoiler": spoiler, "path": path,
                "width": width, "height": height,
                "content_type": content_types.get(
                    extension, "application/octet-stream")}

        if name == "make_image":
            options = options_at(1)
            width = int(options.get("width", 800) or 800)
            height = int(options.get("height", 450) or 450)
            if not 16 <= width <= 4000 or not 16 <= height <= 4000:
                raise SabaError(
                    "画像の幅と高さは16〜4000にしてください。", line)
            return descriptor(to_text(args[0]), width, height,
                              options)
        if name == "image_info":
            source = args[0] if args else ""
            width, height = source_dims(source)
            label = (to_text(source.get("filename")
                             or source.get("path") or "")
                     if isinstance(source, dict)
                     else to_text(source))
            filename = label.replace("\\", "/").rstrip(
                "/").split("/")[-1] or "file"
            extension = (filename.rsplit(".", 1)[-1].lower()
                         if "." in filename else "")
            record = descriptor(label, width, height, {})
            return {
                "filename": filename, "extension": extension,
                "format": extension, "size": 0,
                "width": width, "height": height,
                "content_type": record["content_type"]}
        if name == "process_image":
            options = options_at(2)
            width, height = source_dims(args[0])
            crop_w = int(options.get("crop_width", 0) or 0)
            crop_h = int(options.get("crop_height", 0) or 0)
            if crop_w or crop_h:
                width = crop_w or width - int(
                    options.get("crop_x", 0) or 0)
                height = crop_h or height - int(
                    options.get("crop_y", 0) or 0)
            rotate = int(options.get("rotate", 0) or 0) % 360
            if rotate in (90, 270):
                width, height = height, width
            target_w = int(options.get("width", 0) or 0)
            target_h = int(options.get("height", 0) or 0)
            if target_w or target_h:
                if not target_w:
                    target_w = max(1, round(
                        width * target_h / height)) if height else 1
                if not target_h:
                    target_h = max(1, round(
                        height * target_w / width)) if width else 1
                width, height = target_w, target_h
            return descriptor(to_text(args[1]), width, height,
                              options)
        if name == "overlay_image":
            options = options_at(3)
            width, height = source_dims(args[0])
            return descriptor(to_text(args[2]), width, height,
                              options)
        if name == "make_quote_image":
            options = options_at(2)
            if not to_text(options.get("text") or "").strip():
                raise SabaError(
                    "make_quote_image には text が必要です。", line)
            return descriptor(to_text(args[1]), 1200, 675, options)
        # 💡 frame_image（media.frame_image_bytes の寸法計算と同じ）
        options = options_at(2)
        style = to_text(options.get("style") or "gold").lower()
        if style not in {"gold", "wood", "black", "white",
                         "silver", "金", "木", "黒", "白", "銀"}:
            raise SabaError(
                "frame_image の style は gold（金）、wood（木）、"
                "black（黒）、white（白）、silver（銀）の"
                "どれかです。", line)
        inner_w, inner_h = source_dims(args[0])
        target_w = int(options.get("width", 0) or 0)
        if target_w and inner_w and target_w != inner_w:
            inner_h = max(1, round(inner_h * target_w / inner_w))
            inner_w = target_w
        frame_w = int(options.get("frame_width", 0) or 0)
        if not frame_w:
            frame_w = max(20, min(76, round(inner_w * 0.062)))
        mat = max(10, round(frame_w * 0.55))
        scale = max(0.5, inner_w / 800)
        plate_lines = [v for v in (options.get("title"),
                                   options.get("author")) if v]
        bottom_w = frame_w
        if plate_lines:
            bottom_w = max(frame_w, round(
                (64 if len(plate_lines) > 1 else 52) * scale))
        shadow = options.get("shadow", True)
        pad = round(frame_w * 0.95) if shadow else 0
        total_w = pad * 2 + frame_w * 2 + mat * 2 + inner_w
        total_h = pad * 2 + frame_w + bottom_w + mat * 2 + inner_h
        return descriptor(to_text(args[1]), total_w, total_h,
                          options)

    def _host_builtin(self, name: str, args: list[Any],
                      scope: dict[str, Any], line: int) -> Any:
        bot = self.ir.get("bot", {})
        ctx = scope.get("__context__", {})
        if name == "emoji_mention":
            if not args:
                return ""
            if isinstance(args[0], dict):
                if args[0].get("mention"):
                    return to_text(args[0]["mention"])
                animated = "a" if args[0].get("animated") else ""
                return (f"<{animated}:{to_text(args[0].get('name'))}"
                        f":{to_text(args[0].get('id'))}>")
            return to_text(args[0])
        if name in {"make_image", "process_image", "overlay_image",
                    "frame_image", "make_quote_image", "image_info"}:
            if self.host is not None:
                return self.host(name, args, {}, line)
            return self._media_builtin(name, args, line)
        if name == "run_external":
            decl_name = to_text(args[0]) if args else ""
            declared = {decl.get("name") for decl in
                        bot.get("external_commands", [])}
            if decl_name not in declared:
                raise SabaError(
                    f"外部コマンド {decl_name} は bot 宣言の "
                    "external_commands で許可されていません。"
                    "明示opt-inが必要です。", line)
            if self.host is not None:
                return self.host(name, args, {}, line)
            # 💡 偽Discordと同じくdry-run / テストでは実実行しない
            raise SabaError(
                f"外部コマンド {decl_name} は dry-run / テストでは"
                "実行しません。偽Discordの external_stubs へ"
                "結果を用意してください。", line)
        if name in {"env", "env_list"}:
            env_name = self._env_name(name, args, line)
            default = to_text(args[1]) if len(args) > 1 else ""
            state = self._env_state(env_name, line)
            if state is not None and state.get("has_set"):
                value = str(state.get("set", ""))
            else:
                value = self.environ.get(env_name, default)
            if name == "env":
                return value
            base = parse_env_list(value)
            return effective_env_list(base, state) \
                if state is not None else base
        if name in {"env_set", "env_clear", "env_list_add",
                    "env_list_remove", "env_list_reset"}:
            env_name = self._env_name(name, args, line)
            state = self._env_state(env_name, line)
            if state is None:
                raise SabaError(
                    f"環境変数 {env_name} は上書きが許可されて"
                    "いません。", line)
            value = to_text(args[1]) if len(args) > 1 else ""
            if name == "env_set":
                state["has_set"] = True
                state["set"] = value
            elif name == "env_clear":
                state["has_set"] = False
                state["set"] = ""
            elif name == "env_list_reset":
                state.update(empty_env_override())
            elif name == "env_list_add":
                if value not in state["add"]:
                    state["add"].append(value)
                state["remove"] = [v for v in state["remove"]
                                    if v != value]
            else:
                if value not in state["remove"]:
                    state["remove"].append(value)
                state["add"] = [v for v in state["add"]
                                 if v != value]
            self.shared_data.setdefault(
                "__env_override__", {})[env_name] = state
            return None
        if name.startswith("http_"):
            method = ("GET" if name == "http_get" else
                      "POST" if name == "http_post" else
                      name[5:].upper())
            url = to_text(args[0]) if args else ""
            options = args[1] if len(args) > 1 and isinstance(
                args[1], dict) else {}
            if name == "http_request":
                method = to_text(args[0]).upper() if args else "GET"
                url = to_text(args[1]) if len(args) > 1 else ""
                options = args[2] if len(args) > 2 and isinstance(
                    args[2], dict) else {}
            # 💡 許可ホスト検証はdry-runでも必ず行う
            validate_url(url, bot.get("http_allow_hosts", []),
                         bool(bot.get("http_allow_http")), line,
                         allow_local=bot.get("http_allow_local", []))
            if self.host is not None:
                return self.host(name, args, {}, line)
            if not self._dry_run:
                return perform_request(
                    method, url, options,
                    bot.get("http_allow_hosts", []),
                    bool(bot.get("http_allow_http")),
                    float(bot.get("http_timeout", 5.0)),
                    int(bot.get("http_max_bytes", 262144)),
                    line=line,
                    allow_local=bot.get("http_allow_local", []))
            self.actions.append({
                "kind": "host_call", "name": name,
                "args": [url, self._host_summary(options)]})
            return {"ok": True, "status": 200, "json": {},
                    "text": "", "headers": {}, "url": url,
                    "bytes": 0}
        if name in {"session_set", "session_get", "session_exists",
                    "session_delete", "session_keys"}:
            sessions = self.store_data.setdefault("__sessions__", {})
            key = to_text(args[0]) if args else ""
            if name == "session_set":
                sessions[key] = copy.deepcopy(
                    args[1] if len(args) > 1 else None)
                return None
            if name == "session_get":
                return copy.deepcopy(sessions.get(
                    key, args[1] if len(args) > 1 else None))
            if name == "session_exists":
                return key in sessions
            if name == "session_delete":
                return sessions.pop(key, None) is not None
            return sorted(sessions)
        if name.startswith("invite_"):
            invites = self.store_data.setdefault("__invites__", {})
            if name == "invite_snapshot":
                guild = args[0] if args else ctx.get("guild", {})
                rows = guild.get("invites", []) \
                    if isinstance(guild, dict) else []
                invites[to_text(guild.get("id"))] = copy.deepcopy(rows)
                return rows
            if name in {"invite_join", "invite_leave"}:
                record = {"member": self._host_summary(
                    args[0] if args else None),
                    "invite": self._host_summary(
                        args[1] if len(args) > 1 else None)}
                invites.setdefault(name, []).append(record)
                return record
            rows = invites.get("invite_join", [])
            return {"joins": len(rows), "leaves": len(
                invites.get("invite_leave", [])), "records": rows}
        if name in {"has_permission", "has_any_permission",
                    "has_all_permissions"}:
            return self._has_permission(
                args[0] if args else None, args[1:], name)
        if name in {"has_role", "has_any_role", "has_all_roles"}:
            return self._has_role(args[0] if args else None,
                                  args[1:], name)
        if name == "member_permissions":
            target = args[0] if args else {}
            return list(target.get("permissions", [])) \
                if isinstance(target, dict) else []
        if name == "bot_permissions":
            return list(ctx.get("bot", {}).get("permissions", []))
        if name == "is_owner":
            guild = ctx.get("guild", {})
            target = args[0] if args else ctx.get("author", {})
            return to_text(target.get("id") if isinstance(
                target, dict) else target) == to_text(
                    guild.get("owner_id"))
        if name == "is_administrator":
            return self._has_permission(
                args[0] if args else ctx.get("author"),
                ["administrator"])
        if name in {"is_bot_owner", "bot_owner_ids"}:
            owners = [to_text(v) for v in bot.get("owner_ids", [])]
            owner_env = bot.get("owner_env", "")
            if owner_env and not is_secret_env_name(owner_env):
                owners.extend(parse_env_list(
                    self.environ.get(owner_env, "")))
            if name == "bot_owner_ids":
                return owners
            target = args[0] if args else ctx.get("author", {})
            return to_text(target.get("id") if isinstance(
                target, dict) else target) in owners
        if name in {"find_channel", "find_role", "find_member",
                    "fetch_member", "find_thread", "find_emoji",
                    "find_sticker", "find_scheduled_event",
                    "find_soundboard_sound"}:
            guild = args[0] if args and isinstance(
                args[0], dict) else ctx.get("guild", {})
            wanted = to_text(args[1]) if len(args) > 1 else ""
            if not wanted:
                return None
            key = {"find_channel": "channels",
                   "find_role": "roles",
                   "find_member": "members",
                   "fetch_member": "members",
                   "find_thread": "threads"}.get(name, "channels")
            for row in guild.get(key, []) if isinstance(
                    guild, dict) else []:
                if isinstance(row, dict) and wanted in {
                        to_text(row.get("id")),
                        to_text(row.get("name"))}:
                    return row
            if self.host is not None:
                return self.host(name, args, {}, line)
            return None
        if name.startswith("list_") or name.startswith("search_") \
                or name in {"role_members", "reaction_users"}:
            if self.host is not None:
                return self.host(name, args, {}, line)
            guild = ctx.get("guild", {})
            key = {"list_channels": "channels",
                   "search_channels": "channels",
                   "list_categories": "channels",
                   "list_roles": "roles", "search_roles": "roles",
                   "list_members": "members",
                   "search_members": "members",
                   "list_invites": "invites",
                   "list_threads": "threads"}.get(name)
            rows = list(guild.get(key, [])) if key and isinstance(
                guild, dict) else []
            if name == "list_channel_overwrites":
                channel = args[0] if args else {}
                return list(channel.get("overwrites", [])) \
                    if isinstance(channel, dict) else []
            return rows
        if name == "channel_overwrite":
            channel = args[0] if args else {}
            wanted = to_text(args[1]) if len(args) > 1 else ""
            for row in channel.get("overwrites", []) if isinstance(
                    channel, dict) else []:
                if to_text(row.get("id")) == wanted:
                    return row
            return None
        if name in {"fetch_message", "fetch_messages",
                    "search_messages", "first_attachment"}:
            if self.host is not None:
                return self.host(name, args, {}, line)
            message = ctx.get("message", {})
            if name == "fetch_messages" or name == "search_messages":
                return [message]
            if name == "first_attachment":
                rows = message.get("attachments", [])
                return rows[0] if rows else None
            return message
        if name in {"local_file", "spoiler_file",
                    "download_attachment"}:
            if self.host is not None:
                return self.host(name, args, {}, line)
            raw = args[0] if args else ""
            label = to_text(raw.get("name") or raw.get("filename")
                            or raw.get("url")) \
                if isinstance(raw, dict) else to_text(raw)
            filename = label.replace("\\", "/").rstrip("/").split(
                "/")[-1] or "file"
            return {"id": "dry-run-attachment", "name": filename,
                    "filename": filename, "url": label,
                    "size": 0, "spoiler": name == "spoiler_file"}
        if name in VOICE_BUILTINS:
            normalized = normalize_voice_builtin(
                name, args, bot=bot, line=line)
            if self.host is not None:
                return self.host(name, normalized, {}, line)
            self.actions.append({
                "kind": "host_call", "name": name,
                "args": normalized})
            # 💡 dry-runの決定的な戻り値（偽Discordとそろえる）
            if name == "tts_speakers":
                return []
            if name == "delete_recording":
                return True
            guild = ctx.get("guild") or {}
            return transcript_record(
                "（偽Discordの文字起こし）",
                language=normalized[1]["language"],
                channel=ctx.get("channel"),
                guild_id=to_text(guild.get("id"))
                if isinstance(guild, dict) else "",
                guild_name=to_text(guild.get("name"))
                if isinstance(guild, dict) else "")
        if name in {"store_entries", "store_sum", "store_count",
                    "top_members"}:
            return self._store_aggregate(name, args, ctx, line)
        # 💡 create_*等の残りホスト効果
        if self.host is not None:
            return self.host(name, args, {}, line)
        self._host_counter += 1
        self.actions.append({
            "kind": "host_call", "name": name,
            "args": self._host_summary(args)})
        return {"id": f"dry-run-{name}-{self._host_counter}",
                "name": to_text(args[-1]) if args else name,
                "code": f"dry-run-{self._host_counter}",
                "url": f"https://discord.com/dry-run/{name}"}

    # 💡 オートコンプリート候補（関数を実評価する）
    def run_autocomplete(self, function_name: str,
                         args: list[Any],
                         context: dict[str, Any]) -> list[Any]:
        fn = self.functions.get(function_name)
        if fn is None:
            raise SabaError(
                f"オートコンプリート関数がありません: {function_name}",
                1)
        scope = self._scope(context)
        scope.update(zip(fn["params"], args))
        try:
            for stmt in fn["body"]:
                self._stmt(stmt, scope)
        except _Return as ret:
            return list(ret.value or [])
        return []

    # 💡 per_guild scheduleを参加ギルドごとに実行する
    def run_schedule_per_guild(
            self, name: str, guilds: list[dict[str, Any]],
            base_context: dict[str, Any]) -> list[dict]:
        decl = next((sc for sc in self.ir.get("schedules", [])
                     if sc["name"] == name), None)
        if decl is None:
            raise SabaError(f"scheduleがありません: {name}", 1)
        if not decl.get("per_guild"):
            return self.run_schedule(name, base_context)
        for guild in guilds:
            ctx = dict(base_context)
            ctx["guild"] = guild
            self._run_body(decl["body"], self._scope(ctx))
        self._save_store()
        return self.actions

    # 💡 現在時刻。dry-runでは固定し、実行系同士でそろえる
    def _now(self) -> datetime:
        if self._dry_run:
            return datetime(2026, 1, 1, tzinfo=timezone.utc)
        return datetime.now(timezone.utc)

    # 💡 乱数。Node.js実行系と同じ手順で0以上1未満を返す
    def _random(self) -> float:
        mask = 0xFFFFFFFF
        self._rng_state = (self._rng_state + 0x6D2B79F5) & mask
        value = self._rng_state
        value = ((value ^ (value >> 15)) * (value | 1)) & mask
        value ^= (value + (((value ^ (value >> 7))
                             * (value | 61)) & mask)) & mask
        value &= mask
        return ((value ^ (value >> 14)) & mask) / 4294967296

    # 💡 純粋な組み込み。対応しない名前は _PURE_MISSING を返す
    def _pure_builtin(self, name: str, args: list[Any],
                      line: int) -> Any:
        def text(v: Any) -> str:
            return to_text(v)
        def num(v: Any) -> float:
            return float(v)
        try:
            if name in ("trim", "strip") and len(args) == 1:
                return text(args[0]).strip()
            if name == "lower" and len(args) == 1:
                return text(args[0]).lower()
            if name == "upper" and len(args) == 1:
                return text(args[0]).upper()
            if name == "title_case" and len(args) == 1:
                return text(args[0]).title()
            if name == "capitalize" and len(args) == 1:
                return text(args[0]).capitalize()
            if name == "reverse_text" and len(args) == 1:
                return text(args[0])[::-1]
            if name == "lines" and len(args) == 1:
                return text(args[0]).splitlines()[:LIST_LIMIT]
            if name == "words" and len(args) == 1:
                return text(args[0]).split()[:LIST_LIMIT]
            if name == "is_blank" and len(args) == 1:
                return not text(args[0]).strip()
            if name == "starts_with" and len(args) == 2:
                return text(args[0]).startswith(text(args[1]))
            if name == "ends_with" and len(args) == 2:
                return text(args[0]).endswith(text(args[1]))
            if name in ("index_of", "find_text") and len(args) == 2:
                return text(args[0]).find(text(args[1]))
            if name == "last_index_of" and len(args) == 2:
                return text(args[0]).rfind(text(args[1]))
            if name == "remove_prefix" and len(args) == 2:
                t, o = text(args[0]), text(args[1])
                return t[len(o):] if o and t.startswith(o) else t
            if name == "remove_suffix" and len(args) == 2:
                t, o = text(args[0]), text(args[1])
                return t[:-len(o)] if o and t.endswith(o) else t
            if name == "count_text" and len(args) == 2:
                if not text(args[1]):
                    raise SabaError("count_text の2番目が空です。", line)
                return text(args[0]).count(text(args[1]))
            if name == "replace" and len(args) == 3:
                if not text(args[1]):
                    raise SabaError("replace の2番目が空です。", line)
                result = text(args[0]).replace(
                    text(args[1]), text(args[2]))
                if len(result) > 100000:
                    raise SabaError("replace の結果が長すぎます。", line)
                return result
            if name == "split" and len(args) in (1, 2):
                if len(args) == 1:
                    return text(args[0]).split()[:LIST_LIMIT]
                if not text(args[1]):
                    raise SabaError("split の区切りが空です。", line)
                parts = text(args[0]).split(text(args[1]))
                if len(parts) > LIST_LIMIT:
                    raise SabaError(
                        f"split の結果は{LIST_LIMIT}件までです。", line)
                return parts
            if name in ("substring", "slice_text") \
                    and len(args) in (2, 3):
                t = text(args[0])
                start = int(num(args[1]))
                end = int(num(args[2])) if len(args) > 2 else len(t)
                if start < 0:
                    start += len(t)
                if end < 0:
                    end += len(t)
                start = min(max(start, 0), len(t))
                end = min(max(end, 0), len(t))
                return t[start:end] if end >= start else ""
            if name == "repeat_text" and len(args) == 2:
                count = int(num(args[1]))
                if not 0 <= count <= 10000 \
                        or len(text(args[0])) * count > 100000:
                    raise SabaError(
                        "repeat_text の結果は100000文字までです。", line)
                return text(args[0]) * count
            if name in ("pad_left", "pad_right") \
                    and len(args) in (2, 3):
                width = int(num(args[1]))
                fill = text(args[2]) if len(args) > 2 else " "
                if not 0 <= width <= 10000 or len(fill) != 1:
                    raise SabaError(
                        f"{name} の幅は0〜10000、埋める文字は1文字に"
                        "してください。", line)
                return (text(args[0]).rjust(width, fill)
                        if name == "pad_left"
                        else text(args[0]).ljust(width, fill))
            if name == "truncate_text" and len(args) in (2, 3):
                t, limit = text(args[0]), int(num(args[1]))
                suffix = text(args[2]) if len(args) > 2 else "…"
                if len(t) <= limit:
                    return t
                if limit <= len(suffix):
                    return suffix[:limit]
                return t[:limit - len(suffix)] + suffix
            if name in ("parse_number", "to_number") and len(args) == 1:
                if isinstance(args[0], (int, float)) \
                        and not isinstance(args[0], bool):
                    return args[0]
                value = float(text(args[0]).strip().replace(",", ""))
                if not math.isfinite(value):
                    raise SabaError(
                        f"{name} の結果が有限の数値ではありません。", line)
                return int(value) if value.is_integer() else value
            if name in ("to_text", "to_string") and len(args) == 1:
                return to_text(args[0])
            if name == "format_number" and len(args) in (1, 2):
                decimals = int(num(args[1])) if len(args) > 1 else 0
                return f"{num(args[0]):,.{decimals}f}"
            if name in ("replace_dict", "apply_dictionary") \
                    and len(args) == 2:
                # 💡 最長一致で置換し、置換結果は再置換しない
                # 💡 （extras.replace_dict と同じ）
                source = text(args[0])
                mapping = args[1] if isinstance(
                    args[1], dict) else {}
                entries = [(key, to_text(value))
                           for key, value in mapping.items() if key]
                if len(entries) > 1000:
                    raise SabaError(
                        "replace_dict の辞書は1000件までです。", line)
                entries.sort(key=lambda item: -len(item[0]))
                result = []
                index = 0
                while index < len(source):
                    for key, value in entries:
                        if source.startswith(key, index):
                            result.append(value)
                            index += len(key)
                            break
                    else:
                        result.append(source[index])
                        index += 1
                return "".join(result)
            if name == "abs_number" and len(args) == 1:
                return abs(num(args[0]))
            if name == "floor_number" and len(args) == 1:
                return math.floor(num(args[0]))
            if name == "ceil_number" and len(args) == 1:
                return math.ceil(num(args[0]))
            if name == "round_number" and len(args) in (1, 2):
                digits = int(num(args[1])) if len(args) > 1 else 0
                factor = 10 ** digits
                rounded = math.floor(
                    abs(num(args[0])) * factor + 0.5) / factor
                if num(args[0]) < 0:
                    rounded = -rounded
                return int(rounded) if digits <= 0 else rounded
            if name in ("percent", "format_percent") \
                    and len(args) in (1, 2):
                digits = int(num(args[1])) if len(args) > 1 else 1
                return f"{num(args[0]) * 100:.{digits}f}%"
            if name == "clamp_number" and len(args) == 3:
                return min(max(num(args[0]), num(args[1])),
                           num(args[2]))
            if name == "min_number" and len(args) == 2:
                return min(num(args[0]), num(args[1]))
            if name == "max_number" and len(args) == 2:
                return max(num(args[0]), num(args[1]))
            if name == "keys" and len(args) == 1:
                return list(args[0].keys())
            if name in ("values", "dict_values") and len(args) == 1:
                return list(args[0].values())
            if name in ("entries", "dict_entries") and len(args) == 1:
                return [{"key": k, "value": v}
                        for k, v in args[0].items()]
            if name in ("dict_get", "get_value") \
                    and len(args) in (2, 3):
                return args[0].get(
                    text(args[1]), args[2] if len(args) > 2 else None)
            if name in ("dict_set", "set_value") and len(args) == 3:
                args[0][text(args[1])] = args[2]
                return args[0]
            if name in ("dict_remove", "remove_key", "delete_key") \
                    and len(args) == 2:
                return args[0].pop(text(args[1]), None)
            if name in ("dict_has", "has_key") and len(args) == 2:
                return text(args[1]) in args[0]
            if name in ("dict_merge", "merge_records", "merge") \
                    and len(args) == 2:
                merged = dict(args[0])
                merged.update(args[1])
                return merged
            if name == "dict_from_entries" and len(args) == 1:
                record = {}
                for item in args[0]:
                    if isinstance(item, dict) and "key" in item:
                        record[to_text(item["key"])] = item.get("value")
                    elif isinstance(item, list) and len(item) == 2:
                        record[to_text(item[0])] = item[1]
                    else:
                        raise SabaError(
                            "dict_from_entries には key と value を"
                            "持つレコードのリストが必要です。", line)
                return record
            if name == "range" and len(args) in (1, 2, 3):
                numbers = [int(num(a)) for a in args]
                if len(numbers) == 1:
                    start, end, step = 0, numbers[0], 1
                elif len(numbers) == 2:
                    start, end, step = numbers[0], numbers[1], 1
                else:
                    start, end, step = numbers
                if step == 0:
                    raise SabaError("range の刻みは0にできません。", line)
                result = list(range(start, end, step))
                if len(result) > LIST_LIMIT:
                    raise SabaError(
                        f"range は{LIST_LIMIT}件までです。", line)
                return result
            if name == "enumerate" and len(args) == 1:
                return [{"index": i, "value": v}
                        for i, v in enumerate(args[0])]
            if name in ("sort_list", "sorted_list") \
                    and len(args) in (1, 2):
                return sorted(
                    list(args[0]),
                    reverse=bool(args[1]) if len(args) > 1 else False)
            if name in ("reverse_list", "reversed_list") \
                    and len(args) == 1:
                return list(reversed(args[0]))
            if name in ("unique_list", "unique") and len(args) == 1:
                result = []
                for item in args[0]:
                    if item not in result:
                        result.append(item)
                return result
            if name == "join" and len(args) in (1, 2):
                separator = text(args[1]) if len(args) > 1 else "、"
                # 💡 欠けた一覧プロパティ（None）は空として扱う
                # 💡 （他実行系のdry-run出力とそろえる）
                items = args[0] if isinstance(args[0], list) else []
                if args[0] is not None and not isinstance(
                        args[0], list):
                    raise SabaError(
                        "join の引数が正しくありません。", line)
                return separator.join(to_text(v) for v in items)
            if name in ("first", "last") and len(args) == 1:
                if not args[0]:
                    return None
                return args[0][0] if name == "first" else args[0][-1]
            if name == "sum" and len(args) == 1:
                total = sum(num(v) for v in args[0])
                return int(total) if float(total).is_integer() else total

            # 💡 乱数。dry-runでは種を固定して実行系同士でそろえる
            if name == "random_int" and len(args) == 2:
                low, high = num(args[0]), num(args[1])
                if not low.is_integer() or not high.is_integer():
                    raise SabaError(
                        "random_int の引数は整数にしてください。", line)
                if low > high:
                    raise SabaError(
                        "random_int は小さい順に書いてください"
                        "（例: random_int(1, 6)）。", line)
                return int(low + self._random() * (high - low + 1))
            if name == "random_number" and len(args) in (0, 2):
                if not args:
                    return self._random()
                low, high = num(args[0]), num(args[1])
                if low > high:
                    raise SabaError(
                        "random_number は小さい順に書いてください。",
                        line)
                return low + self._random() * (high - low)
            if name == "chance" and len(args) == 1:
                probability = num(args[0])
                if not 0 <= probability <= 1:
                    raise SabaError(
                        "chance は0〜1の割合で書いてください"
                        "（例: chance(0.05)）。", line)
                return self._random() < probability
            if name in ("choice", "random_choice") \
                    and len(args) == 1:
                if not isinstance(args[0], list):
                    raise SabaError(
                        f"{name} の引数はリストにしてください。", line)
                if not args[0]:
                    raise SabaError(
                        f"{name} のリストが空です。", line)
                return args[0][int(self._random() * len(args[0]))]
            if name == "shuffle" and len(args) == 1:
                if not isinstance(args[0], list):
                    raise SabaError(
                        "shuffle の引数はリストにしてください。", line)
                items = list(args[0])
                for index in range(len(items) - 1, 0, -1):
                    other = int(self._random() * (index + 1))
                    items[index], items[other] = \
                        items[other], items[index]
                return items

            # 💡 日付・時刻
            if name in ("now", "now_text", "today", "current_time") \
                    and len(args) in (0, 1):
                zone = ZoneInfo(text(args[0])) if args else ZoneInfo(
                    self.ir.get("bot", {}).get("timezone")
                    or "Asia/Tokyo")
                moment = self._now()
                record = self._datetime_record(moment, zone)
                if name == "now":
                    return record
                if name == "now_text":
                    return record["iso"]
                return record["date"] if name == "today" \
                    else record["time"]
            if name == "timestamp" and len(args) in (0, 1):
                if not args:
                    return int(self._now().timestamp())
                return int(self._parse_moment(args[0]).timestamp())
            if name in ("date_parts", "parse_datetime") \
                    and len(args) in (1, 2):
                zone = ZoneInfo(text(args[1])) if len(args) > 1 \
                    else ZoneInfo(self.ir.get("bot", {}).get(
                        "timezone") or "Asia/Tokyo")
                return self._datetime_record(
                    self._parse_moment(args[0], zone), zone)
            if name == "format_datetime" and len(args) in (2, 3):
                zone = ZoneInfo(text(args[2])) if len(args) > 2 \
                    else ZoneInfo(self.ir.get("bot", {}).get(
                        "timezone") or "Asia/Tokyo")
                pattern = text(args[1])
                if len(pattern) > 100:
                    raise SabaError(
                        "format_datetime の形式は100文字までです。", line)
                allowed = set("YymdHMSjUWwAaBbBpPzZ%")
                for code in re.findall(r"%(.)", pattern):
                    if code not in allowed:
                        raise SabaError(
                            f"format_datetime で %{code} は使えません。",
                            line)
                return self._parse_moment(
                    args[0], zone).astimezone(zone).strftime(pattern)
            if name in ("add_seconds", "add_minutes", "add_hours",
                        "add_days") and len(args) in (2, 3):
                zone = ZoneInfo(text(args[2])) if len(args) > 2 \
                    else ZoneInfo(self.ir.get("bot", {}).get(
                        "timezone") or "Asia/Tokyo")
                factor = {"add_seconds": 1, "add_minutes": 60,
                          "add_hours": 3600,
                          "add_days": 86400}[name]
                shifted = self._parse_moment(args[0], zone) \
                    + timedelta(seconds=num(args[1]) * factor)
                return self._datetime_record(shifted, zone)["iso"]
            if name in ("seconds_between", "minutes_between",
                        "hours_between", "days_between",
                        "is_before", "is_after") and len(args) == 2:
                first = self._parse_moment(args[0])
                second = self._parse_moment(args[1])
                if name == "is_before":
                    return first < second
                if name == "is_after":
                    return first > second
                factor = {"seconds_between": 1,
                          "minutes_between": 60,
                          "hours_between": 3600,
                          "days_between": 86400}[name]
                value = (second - first).total_seconds() / factor
                return int(value) if float(value).is_integer() else value
            if name in ("weekday", "weekday_name", "is_today") \
                    and len(args) in (1, 2):
                zone = ZoneInfo(text(args[1])) if len(args) > 1 \
                    else ZoneInfo(self.ir.get("bot", {}).get(
                        "timezone") or "Asia/Tokyo")
                record = self._datetime_record(
                    self._parse_moment(args[0], zone), zone)
                if name == "weekday":
                    return record["weekday"]
                if name == "weekday_name":
                    return record["weekday_name"]
                today = self._datetime_record(
                    self._now(), zone)["date"]
                return record["date"] == today
            if name == "time_until" and len(args) == 1:
                return int((self._parse_moment(args[0])
                            - self._now())
                           .total_seconds())
            if name == "duration_text" and len(args) == 1:
                seconds = int(num(args[0]))
                sign = "-" if seconds < 0 else ""
                rest = abs(seconds)
                days, rest = divmod(rest, 86400)
                hours, rest = divmod(rest, 3600)
                minutes, secs = divmod(rest, 60)
                parts = []
                if days:
                    parts.append(f"{days}日")
                if hours:
                    parts.append(f"{hours}時間")
                if minutes:
                    parts.append(f"{minutes}分")
                if secs or not parts:
                    parts.append(f"{secs}秒")
                return sign + "".join(parts)
        except SabaError:
            raise
        except Exception as exc:
            raise SabaError(
                f"{name} の引数が正しくありません。", line) from exc
        return _PURE_MISSING

    # 💡 日時文字列・epoch秒・レコードをUTCのdatetimeへ
    def _parse_moment(self, value: Any,
                      zone: ZoneInfo | None = None) -> datetime:
        zone = zone or ZoneInfo(
            self.ir.get("bot", {}).get("timezone") or "Asia/Tokyo")
        if isinstance(value, dict):
            for key in ("timestamp", "iso", "date"):
                if key in value:
                    value = value[key]
                    break
        if isinstance(value, (int, float)) \
                and not isinstance(value, bool):
            return datetime.fromtimestamp(float(value), timezone.utc)
        text_value = to_text(value).strip()
        if re.fullmatch(r"\d{4}-\d{2}-\d{2}", text_value):
            parsed = datetime.strptime(text_value, "%Y-%m-%d")
            parsed = parsed.replace(tzinfo=zone)
        elif re.fullmatch(r"\d{2}:\d{2}(:\d{2})?", text_value):
            today = self._now().astimezone(zone).date()
            clock = datetime.strptime(
                text_value,
                "%H:%M:%S" if len(text_value) == 8 else "%H:%M")
            parsed = datetime.combine(today, clock.time(), tzinfo=zone)
        else:
            parsed = datetime.fromisoformat(
                text_value.replace("Z", "+00:00"))
            if parsed.tzinfo is None:
                parsed = parsed.replace(tzinfo=zone)
        return parsed.astimezone(timezone.utc)

    # 💡 日時レコード（Python版と同じ項目）
    def _datetime_record(self, moment: datetime,
                         zone: ZoneInfo) -> dict[str, Any]:
        local = moment.astimezone(zone)
        weekday_names = ["monday", "tuesday", "wednesday",
                         "thursday", "friday", "saturday", "sunday"]
        return {
            "iso": local.isoformat(timespec="seconds"),
            "date": local.strftime("%Y-%m-%d"),
            "time": local.strftime("%H:%M:%S"),
            "year": local.year, "month": local.month,
            "day": local.day, "hour": local.hour,
            "minute": local.minute, "second": local.second,
            "weekday": local.isoweekday(),
            "weekday_name": weekday_names[local.weekday()],
            "timestamp": int(moment.timestamp()),
            "timezone": str(zone),
        }
