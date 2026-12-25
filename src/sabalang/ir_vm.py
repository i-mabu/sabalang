# 📌 中間表現のPython実行系
"""IRを読むPython実行系（VM相当）の最小形。

Node.js / Go 実行系と同じIR・同じ意味論で動くことを
テストで固定するための参照実装。Discord接続は持たず、
reply / log をアクションとして記録する。
"""

import copy
import json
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
        return {
            "content": neutralize_mentions(to_text(
                self._expr(payload["content"], scope)), allow)
            if payload.get("content") is not None else None,
            "embeds": embeds,
            "buttons": buttons,
            "timeout": payload.get("timeout"),
            "owner_only": bool(payload.get("owner_only")),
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
        if name == "append" and len(args) == 2:
            args[0].append(args[1])
            return None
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
                 *self.functions]
        raise SabaError(
            f"中間表現の組み込みに対応していません: {name}。"
            + suggestion_suffix(name, known)
            + "Python版ではそのまま実行できます。",
            expr.get("line", 1))
