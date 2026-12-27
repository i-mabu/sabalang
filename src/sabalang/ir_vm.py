# 📌 中間表現のPython実行系
"""IRを読むPython実行系（VM相当）の最小形。

Node.js / Go 実行系と同じIR・同じ意味論で動くことを
テストで固定するための参照実装。Discord接続は持たず、
reply / log をアクションとして記録する。
"""

import copy
import json
import math
import os
import re
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo
from pathlib import Path
from typing import Any

from .errors import SabaError
from .errors import suggestion_suffix
from .ir import IR_FORMAT, IR_VERSION, SUPPORTED_IR_VERSIONS


class _Stop(Exception):
    pass


class _Break(Exception):
    pass


class _Continue(Exception):
    pass


class _Throw(Exception):
    def __init__(self, value: Any) -> None:
        self.value = value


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
    return str(value)


MAX_STEPS = 10000
_PURE_MISSING = object()
LIST_LIMIT = 10000


# 💡 メンション無効化（許可宣言がない限り全実行系で既定）
def neutralize_mentions(text: str,
                        allow: list[str] | None = None) -> str:
    allow = allow or []
    if "everyone" not in allow:
        text = text.replace("@everyone", "@ everyone")
    if "here" not in allow and "everyone" not in allow:
        text = text.replace("@here", "@ here")
    return text


class IrVm:
    """中間表現を実行し、アクションを記録する。

    安全機構: 命令数上限、メンション無効化、任意コード実行や
    ファイル・ネットワーク・プロセス・環境変数への逃げ道なし。
    """

    def __init__(self, ir: dict[str, Any],
                 store_path: str | None = None) -> None:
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
        self.store_data: dict[str, Any] = {}
        if store_path and Path(store_path).exists():
            try:
                loaded = json.loads(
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

    # 💡 storeの実体を文脈（サーバー・メンバー）ごとに用意する
    def _store_for(self, scope_name: str,
                   context: dict[str, Any],
                   member_id: Any = None,
                   guild_id: Any = None) -> dict[str, Any]:
        decl = next((st for st in self.ir.get("stores", [])
                     if st["scope"] == scope_name), None)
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
        bucket = self.store_data.setdefault(key, {})
        for f in decl["fields"]:
            if f["name"] not in bucket:
                bucket[f["name"]] = copy.deepcopy(
                    f.get("default") if f.get("has_default")
                    else None)
        return bucket

    # 💡 文脈へstoreを差し込んだ実行範囲を作る
    def _scope(self, context: dict[str, Any]) -> dict[str, Any]:
        scope = dict(context)
        for st in self.ir.get("stores", []):
            scope[f"{st['scope']}_store"] = self._store_for(
                st["scope"], context)
        scope["__context__"] = context
        return scope

    # 💡 保存先が指定されている場合だけstoreを書き戻す
    def _save_store(self) -> None:
        if not self.store_path:
            return
        path = Path(self.store_path)
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = path.with_suffix(path.suffix + ".tmp")
        tmp.write_text(json.dumps(
            self.store_data, ensure_ascii=False),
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

    # 💡 dry-run: 他実行系と同じ順序・文脈で一通り実行する
    def run_dry_run(self) -> list[dict]:
        self._dry_run = True
        self._rng_state = 42
        ctx: dict[str, Any] = {
            "bot": {"ping": 0, "uptime": 0},
            "guild": {"id": "dry-run-guild"},
            "member": {"id": "dry-run-member", "mention": "@テスト"},
            "author": {"id": "dry-run-member", "mention": "@テスト"},
            "message": {"content": "おはよう",
                        "author": {"bot": False}},
            "channel": {"id": "dry-run-channel"},
            "target": {"id": "dry-run-target", "name": "テスト",
                       "display_name": "テスト",
                       "content": "引用元"},
        }
        self.run_handler("ready", ctx)
        self.run_handler("message", ctx)
        for cmd in self.ir.get("commands", []):
            options = {o["name"]: "テスト"
                       for o in cmd.get("options", [])
                       if o.get("required")}
            self.run_command(
                " ".join(cmd.get("path") or [cmd["name"]]),
                options, ctx)
        for cmd in self.ir.get("context_menus", []):
            self.run_context_menu(cmd["name"], ctx, cmd.get("kind"))
        for cmd in self.ir.get("prefix_commands", []):
            options = {o["name"]: "テスト"
                       for o in cmd.get("options", [])
                       if o.get("required")}
            self.run_prefix_command(cmd["name"], options, ctx)
        for modal in self.ir.get("modals", []):
            values = {f["name"]: "テスト"
                      for f in modal.get("fields", [])}
            self.run_modal(modal["id"], values, ctx)
        for sc in self.ir.get("schedules", []):
            self.run_schedule(sc["name"], ctx)
        for decl in self.ir.get("reminders", []):
            self.run_reminder(
                decl["name"],
                ["テスト"] * len(decl.get("params", [])), ctx)
        return self.actions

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
            "timeout": payload.get("timeout"),
            "owner_only": bool(payload.get("owner_only")),
            # 💡 silent は通知なし送信の明示だけを保持する
            "silent": bool(payload.get("silent", False)),
            "allow_mentions": allow,
            "allow_targets": [
                self._expr(t, scope)
                for t in payload.get("allow_targets", [])],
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
        return action

    def _run_body(self, body: list[dict],
                  scope: dict[str, Any]) -> None:
        try:
            for stmt in body:
                self._stmt(stmt, scope)
        except _Stop:
            pass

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
        elif op == "log":
            self.actions.append({
                "kind": "log",
                "text": to_text(self._expr(stmt["value"], scope)),
                "level": stmt.get("level", "info")})
        elif op == "if":
            branch = (stmt["then"]
                      if self._expr(stmt["condition"], scope)
                      else stmt["else"])
            for s in branch:
                self._stmt(s, scope)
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
        elif op in ("update", "followup"):
            action = self._message_action(op, stmt, scope)
            action["ephemeral"] = bool(stmt.get("ephemeral"))
            self.actions.append(action)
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
            raise _Throw(self._expr(stmt["value"], scope))
        elif op == "try":
            try:
                for st in stmt["body"]:
                    self._stmt(st, scope)
            except (_Stop, _Return, _Break, _Continue):
                raise
            except Exception as exc:  # 💡 catchで受ける
                if not stmt.get("has_catch"):
                    raise
                if stmt.get("catch_name"):
                    scope[stmt["catch_name"]] = (
                        exc.value if isinstance(exc, _Throw)
                        else str(exc))
                for st in stmt["catch_body"]:
                    self._stmt(st, scope)
            finally:
                for st in stmt.get("finally_body", []):
                    self._stmt(st, scope)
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
            for item in items:
                if isinstance(iterable, dict):
                    scope[stmt["name"]] = item[0]
                    if stmt.get("value_name"):
                        scope[stmt["value_name"]] = item[1]
                else:
                    scope[stmt["name"]] = item
                try:
                    for s in stmt["body"]:
                        self._stmt(s, scope)
                except _Break:
                    break
                except _Continue:
                    continue
        elif op == "while":
            while self._expr(stmt["condition"], scope):
                try:
                    for s in stmt["body"]:
                        self._stmt(s, scope)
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
            return base + value
        if assign_op == "-=":
            return base - value
        if assign_op == "*=":
            return base * value
        if assign_op == "/=":
            return base / value
        raise SabaError(f"代入演算子に対応していません: {assign_op}", 1)

    def _expr(self, expr: dict, scope: dict[str, Any]) -> Any:
        kind = expr["kind"]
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
                return target.get(expr["name"])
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
            return self._expr(expr["target"], scope)[
                self._expr(expr["index"], scope)]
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
            return len(args[0])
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
                 "trim", "strip", "lower", "upper", "title_case", "capitalize", "reverse_text", "lines", "words", "is_blank", "starts_with", "ends_with", "index_of", "find_text", "last_index_of", "remove_prefix", "remove_suffix", "count_text", "replace", "split", "substring", "slice_text", "repeat_text", "pad_left", "pad_right", "truncate_text", "parse_number", "to_number", "to_text", "to_string", "format_number", "round_number", "floor_number", "ceil_number", "abs_number", "percent", "format_percent", "clamp_number", "min_number", "max_number", "keys", "values", "dict_values", "entries", "dict_entries", "dict_get", "get_value", "dict_set", "set_value", "dict_remove", "remove_key", "delete_key", "dict_has", "has_key", "dict_merge", "merge_records", "merge", "dict_from_entries", "range", "enumerate", "sort_list", "sorted_list", "reverse_list", "reversed_list", "unique_list", "unique", "join", "first", "last", "sum",
                 "random_int", "random_number", "chance", "choice",
                 "random_choice", "shuffle",
                 *self.functions]
        raise SabaError(
            f"中間表現の組み込みに対応していません: {name}。"
            + suggestion_suffix(name, known)
            + "Python版ではそのまま実行できます。",
            expr.get("line", 1))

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
                return separator.join(to_text(v) for v in args[0])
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
        except Exception:
            raise SabaError(
                f"{name} の引数が正しくありません。", line) from None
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
