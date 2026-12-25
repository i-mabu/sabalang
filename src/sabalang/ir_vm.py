# 📌 中間表現のPython実行系
"""IRを読むPython実行系（VM相当）の最小形。

Node.js / Go 実行系と同じIR・同じ意味論で動くことを
テストで固定するための参照実装。Discord接続は持たず、
reply / log をアクションとして記録する。
"""

from typing import Any

from .errors import SabaError
from .ir import IR_FORMAT, IR_VERSION


class _Stop(Exception):
    pass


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
def neutralize_mentions(text: str) -> str:
    return (text.replace("@everyone", "@ everyone")
            .replace("@here", "@ here"))


class IrVm:
    """中間表現を実行し、アクションを記録する。

    安全機構: 命令数上限、メンション無効化、任意コード実行や
    ファイル・ネットワーク・プロセス・環境変数への逃げ道なし。
    """

    def __init__(self, ir: dict[str, Any]) -> None:
        if ir.get("format") != IR_FORMAT:
            raise SabaError(
                "中間表現の形式が違います: "
                f"{ir.get('format')!r}（期待: {IR_FORMAT}）", 1)
        if ir.get("version") != IR_VERSION:
            raise SabaError(
                "中間表現の版に対応していません: "
                f"{ir.get('version')}（対応: {IR_VERSION}）", 1)
        self.ir = ir
        self.actions: list[dict[str, Any]] = []
        self.steps = 0
        self.functions = {
            f["name"]: f for f in ir.get("functions", [])}

    # 💡 イベントハンドラを1件実行する
    def run_handler(self, event: str,
                    context: dict[str, Any]) -> list[dict]:
        for handler in self.ir.get("handlers", []):
            if handler["event"] == event:
                self._run_body(handler["body"], dict(context))
        return self.actions

    # 💡 スラッシュコマンドを1件実行する
    def run_command(self, name: str, options: dict[str, Any],
                    context: dict[str, Any]) -> list[dict]:
        for cmd in self.ir.get("commands", []):
            if cmd["name"] == name:
                scope = dict(context)
                for opt in cmd["options"]:
                    if opt["name"] in options:
                        scope[opt["name"]] = options[opt["name"]]
                    elif opt.get("has_default"):
                        scope[opt["name"]] = opt.get("default")
                self._run_body(cmd["body"], scope)
                return self.actions
        raise SabaError(f"コマンドがありません: {name}", 1)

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
            self.actions.append({
                "kind": "reply",
                "text": neutralize_mentions(
                    to_text(self._expr(stmt["value"], scope))),
                "ephemeral": bool(stmt.get("ephemeral"))})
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
            if op == "assign" and stmt.get("assign_op") == "+=":
                value = scope.get(stmt["name"], 0) + value
            scope[stmt["name"]] = value
        elif op == "stop":
            raise _Stop()
        elif op == "return":
            value = (self._expr(stmt["value"], scope)
                     if stmt.get("value") is not None else None)
            raise _Return(value)
        elif op == "for":
            for item in self._expr(stmt["iterable"], scope):
                scope[stmt["name"]] = item
                for s in stmt["body"]:
                    self._stmt(s, scope)
        elif op == "while":
            while self._expr(stmt["condition"], scope):
                for s in stmt["body"]:
                    self._stmt(s, scope)
        elif op == "expr":
            self._expr(stmt["value"], scope)
        else:
            raise SabaError(
                f"中間表現の命令に対応していません: {op}",
                stmt.get("line", 1))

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
                raise SabaError(
                    f"知らない名前です: {expr['name']}",
                    expr.get("line", 1))
            return scope[expr["name"]]
        if kind == "property":
            target = self._expr(expr["target"], scope)
            if isinstance(target, dict):
                return target.get(expr["name"])
            return getattr(target, expr["name"], None)
        if kind == "unary":
            value = self._expr(expr["operand"], scope)
            return not value if expr["op"] == "not" else -value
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
        if name == "len" and len(args) == 1:
            return len(args[0])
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
        raise SabaError(
            f"中間表現の組み込みに対応していません: {name}",
            expr.get("line", 1))
