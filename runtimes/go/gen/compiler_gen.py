# 📌 Python版コンパイラのGo移植コード生成
"""src/sabalang のコンパイラ部品をGoへ変換する。

対象: errors・lexer・env_config・commands・parser・checker・ir。
生成物は runtimes/go/compiler_gen_*.go で、動的な値の基盤
（compiler_runtime.go / compiler_builtins.go）の上でPython版と
同じ手順を踏む。Python版を変更したら再生成して差分を確認する:

    python3 runtimes/go/gen/compiler_gen.py

checkerが借りる http_client・media・logbook・scheduling の
検査関数は compiler_builtins.go 側の手書き実装へつなぐ。
"""

import ast
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
SRC = ROOT / "src" / "sabalang"
OUT = ROOT / "runtimes" / "go"

# 💡 init の実行順をファイル名で固定する（依存順）
MODULES = [
    ("01", "errors"),
    ("02", "lexer"),
    ("03", "env_config"),
    ("04", "commands"),
    ("05", "parser"),
    ("06", "checker"),
    ("07", "ir"),
]

BUILTINS = {
    "len", "str", "repr", "bool", "int", "float", "list", "tuple",
    "set", "frozenset", "dict", "sorted", "reversed", "any", "all",
    "sum", "min", "max", "abs", "round", "range", "enumerate",
    "zip", "next", "isinstance", "getattr", "hasattr", "setattr",
    "type", "id", "super", "print",
}
TYPE_NAMES = {"str", "int", "float", "bool", "list", "tuple", "set",
              "frozenset", "dict"}

# 💡 メソッド呼び出しの直接実行（compiler_fastcall.go）。
# 💡 属性名 -> (最小引数, 最大引数, Go関数, 不足分を埋める式)。
# 💡 受け手の型が想定と違う場合はヘルパー側が通常経路へ戻す
METHOD_HELPERS = {
    "append": (1, 1, "pyAppend", []),
    "extend": (1, 1, "pyExtend", []),
    "insert": (2, 2, "pyInsert", []),
    "remove": (1, 1, "pyRemove", []),
    "add": (1, 1, "pyAdd", []),
    "discard": (1, 1, "pyDiscard", []),
    "update": (1, 1, "pyUpdate", []),
    "clear": (0, 0, "pyClear", []),
    "copy": (0, 0, "pyCopy", []),
    "sort": (0, 0, "pySort", []),
    "reverse": (0, 0, "pyReverse", []),
    "get": (1, 2, "pyDictGet", ["nil"]),
    "keys": (0, 0, "pyKeys", []),
    "values": (0, 0, "pyValues", []),
    "items": (0, 0, "pyItems", []),
    "setdefault": (1, 2, "pySetDefault", ["nil"]),
    "join": (1, 1, "pyJoin", []),
    "lower": (0, 0, "pyLower", []),
    "upper": (0, 0, "pyUpper", []),
    "startswith": (1, 1, "pyStartsWith", []),
    "endswith": (1, 1, "pyEndsWith", []),
    "replace": (2, 3, "pyReplace", ["nil"]),
    "count": (1, 1, "pyCount", []),
    "index": (1, 1, "pyIndexOf", []),
    "is_integer": (0, 0, "pyIsInteger", []),
}
STRIP_MODES = {"strip": 0, "lstrip": 1, "rstrip": 2}
STR_PRED_KINDS = {"isdigit": 0, "isalpha": 1, "isalnum": 2,
                  "isspace": 3, "isupper": 4, "islower": 5}
FIND_METHODS = {"find", "rfind"}

# 💡 手書き実装へつなぐ import（モジュール名, 名前）→ Go式
STUB_IMPORTS = {
    ("http_client", "parse_allow_local"):
        '&pyFunc{name: "parse_allow_local", fn: func(self interface{}, pos []interface{}, kw *pyDict) '
        'interface{} { return pyParseAllowLocal(pyStr(pos[0])) }}',
    ("http_client", "valid_allow_host"):
        '&pyFunc{name: "valid_allow_host", fn: func(self interface{}, pos []interface{}, kw *pyDict) '
        'interface{} { return pyValidAllowHost(pyStr(pos[0])) }}',
    ("http_client", "validate_url"):
        '&pyFunc{name: "validate_url", fn: pyValidateURL}',
    ("media", "SEND_EXTENSIONS"): "pySendExtensions",
    ("media", "validate_relative_path"):
        '&pyFunc{name: "validate_relative_path", '
        'fn: pyValidateRelativePath}',
    ("logbook", "LOG_FORMATS"): "pyLogFormats",
    ("logbook", "normalize_level"):
        '&pyFunc{name: "normalize_level", fn: func(self interface{}, pos []interface{}, kw *pyDict) '
        'interface{} { return pyNormalizeLevel(pyStr(pos[0])) }}',
    ("scheduling", "load_timezone"):
        '&pyFunc{name: "load_timezone", fn: func(self interface{}, pos []interface{}, kw *pyDict) '
        'interface{} { return pyLoadTimezone(pyStr(pos[0])) }}',
    ("store", "validate_store_value"):
        '&pyFunc{name: "validate_store_value", '
        'fn: pyValidateStoreValue}',
    ("scheduling", "parse_daily_time"):
        '&pyFunc{name: "parse_daily_time", fn: func(self interface{}, pos []interface{}, kw *pyDict) '
        'interface{} { return pyParseDailyTime(pyStr(pos[0])) }}',
}

# 💡 標準ライブラリのモジュール import
STDLIB_MODULES = {"re", "math", "shlex", "difflib", "zoneinfo"}


def go_string(text):
    return json.dumps(text, ensure_ascii=False)


class ModuleInfo:
    """モジュールのトップレベル定義の一覧。"""

    def __init__(self, name, tree):
        self.name = name
        self.tree = tree
        self.functions = {}   # 💡 名前 -> FunctionDef
        self.classes = {}     # 💡 名前 -> ClassDef
        self.globals = set()  # 💡 変数名
        self.imports = {}     # 💡 ローカル名 -> Go式
        self.import_funcs = {}  # 💡 ローカル名 -> 直接呼べるGo関数名
        for node in tree.body:
            if isinstance(node, ast.FunctionDef):
                self.functions[node.name] = node
            elif isinstance(node, ast.ClassDef):
                self.classes[node.name] = node
            elif isinstance(node, ast.Assign):
                for target in node.targets:
                    for name in target_names(target):
                        self.globals.add(name)
            elif isinstance(node, ast.AnnAssign):
                for name in target_names(node.target):
                    self.globals.add(name)
            elif isinstance(node, ast.For):
                for name in target_names(node.target):
                    self.globals.add(name)
        self.collect_imports(tree.body)

    def collect_imports(self, body):
        for node in body:
            if isinstance(node, ast.Import):
                for alias in node.names:
                    local = alias.asname or alias.name.split(".")[0]
                    if alias.name in STDLIB_MODULES:
                        self.imports[local] = (
                            f'&pyModule{{name: "{alias.name}"}}')
            elif isinstance(node, ast.ImportFrom):
                self.collect_from(node)

    def collect_from(self, node):
        module = node.module or ""
        for alias in node.names:
            local = alias.asname or alias.name
            if module in ("typing", "collections.abc", "dataclasses"):
                continue
            if module == "" and alias.name == "ast_nodes":
                self.imports[local] = '&pyModule{name: "ast_nodes"}'
                continue
            if (module, alias.name) in STUB_IMPORTS:
                self.imports[local] = STUB_IMPORTS[(module, alias.name)]
                continue
            # 💡 他モジュールの関数・クラス・定数
            self.imports[local] = ("module", module, alias.name)


def target_names(target):
    if isinstance(target, ast.Name):
        yield target.id
    elif isinstance(target, (ast.Tuple, ast.List)):
        for elt in target.elts:
            yield from target_names(elt)
    elif isinstance(target, ast.Starred):
        yield from target_names(target.value)


class Scope:
    """関数スコープ（ローカル名と外側の名前解決）。"""

    def __init__(self, module, outer=None):
        self.module = module
        self.outer = outer
        self.locals = set()
        self.globals_declared = set()
        self.loop_depth = 0
        self.in_try = 0
        self.temp = 0

    def new_temp(self):
        self.temp += 1
        return f"tmp{self.temp}"

    def is_local(self, name):
        if name in self.locals:
            return True
        if self.outer is not None:
            return self.outer.is_local(name)
        return False


class Generator:
    def __init__(self, modules):
        self.modules = modules  # 💡 名前 -> ModuleInfo
        self.warnings = []

    # 📌 名前解決
    def resolve_value(self, scope, name, node):
        """名前をGo式にする。"""
        if scope is not None and scope.is_local(name):
            return f"v_{name}"
        module = scope.module if scope else None
        if module is not None:
            if name in module.functions:
                return (f'&pyFunc{{name: "{name}", '
                        f'fn: fn_{module.name}_{name}}}')
            if name in module.classes:
                return f'pyClasses["{name}"]'
            if name in module.globals:
                return f"g_{module.name}_{name}"
            if name in module.imports:
                return self.import_value(module.imports[name], name)
        if name in TYPE_NAMES:
            return f'&pyType{{name: "{name}"}}'
        if name in BUILTINS:
            return f'pyBuiltinValue("{name}")'
        if name in ("True", "False", "None"):
            return {"True": "true", "False": "false",
                    "None": "nil"}[name]
        self.warnings.append(
            f"{module.name if module else '?'}:{node.lineno} "
            f"未解決の名前 {name}")
        return f'pyBuiltinValue("{name}")'

    def import_value(self, entry, local):
        if isinstance(entry, str):
            return entry
        _, module_name, name = entry
        target = self.modules.get(module_name)
        if target is None:
            self.warnings.append(f"未対応モジュール {module_name}.{name}")
            return "nil"
        if name in target.functions:
            return (f'&pyFunc{{name: "{name}", '
                    f'fn: fn_{module_name}_{name}}}')
        if name in target.classes:
            return f'pyClasses["{name}"]'
        return f"g_{module_name}_{name}"

    def direct_call_target(self, scope, func):
        """直接呼べるGo関数名を返す（無ければ None）。"""
        if not isinstance(func, ast.Name):
            return None
        name = func.id
        if scope is not None and scope.is_local(name):
            return None
        module = scope.module if scope else None
        if module is None:
            return None
        if name in module.functions:
            return f"fn_{module.name}_{name}"
        entry = module.imports.get(name)
        if isinstance(entry, tuple):
            _, module_name, orig = entry
            target = self.modules.get(module_name)
            if target is not None and orig in target.functions:
                return f"fn_{module_name}_{orig}"
        return None

    # 📌 式の変換
    def expr(self, scope, node):
        handler = getattr(self, "expr_" + type(node).__name__, None)
        if handler is None:
            raise ValueError(
                f"未対応の式 {type(node).__name__} "
                f"({scope.module.name}:{node.lineno})")
        return handler(scope, node)

    def expr_Constant(self, scope, node):
        value = node.value
        if value is None:
            return "nil"
        if value is True:
            return "true"
        if value is False:
            return "false"
        if isinstance(value, int):
            return f"int64({value})"
        if isinstance(value, float):
            return repr(value)
        if isinstance(value, str):
            return go_string(value)
        raise ValueError(f"未対応の定数 {value!r}")

    def expr_Name(self, scope, node):
        return self.resolve_value(scope, node.id, node)

    def module_name_of(self, scope, node):
        """モジュール import を指す名前ならモジュール名を返す。"""
        if not isinstance(node, ast.Name):
            return None
        if scope is not None and scope.is_local(node.id):
            return None
        module = scope.module if scope else None
        if module is None:
            return None
        entry = module.imports.get(node.id)
        if isinstance(entry, str) and entry.startswith(
                '&pyModule{name: "'):
            return entry.split('"')[1]
        return None

    def expr_Attribute(self, scope, node):
        module_name = self.module_name_of(scope, node.value)
        if module_name is not None:
            return (f'pyModuleAttr("{module_name}", '
                    f'"{node.attr}")')
        return (f'pyGetAttr({self.expr(scope, node.value)}, '
                f'"{node.attr}")')

    def call_args(self, scope, node):
        pos = []
        for arg in node.args:
            if isinstance(arg, ast.Starred):
                pos.append(f"&pyStar{{value: "
                           f"{self.expr(scope, arg.value)}}}")
            else:
                pos.append(self.expr(scope, arg))
        kw_pairs = []
        kw_extra = []
        for keyword in node.keywords:
            if keyword.arg is None:
                kw_extra.append(self.expr(scope, keyword.value))
            else:
                kw_pairs.append(go_string(keyword.arg))
                kw_pairs.append(self.expr(scope, keyword.value))
        kw = f"pyKwDict({', '.join(kw_pairs)})"
        for extra in kw_extra:
            kw = f"pyMergeKw({kw}, {extra})"
        return f"[]interface{{}}{{{', '.join(pos)}}}, {kw}"

    def expr_Call(self, scope, node):
        fast = self.fast_call(scope, node)
        if fast is not None:
            return fast
        args = self.call_args(scope, node)
        direct = self.direct_call_target(scope, node.func)
        if direct is not None:
            return f"{direct}(nil, {args})"
        return f"pyCall({self.expr(scope, node.func)}, {args})"

    def fast_call(self, scope, node):
        """メソッド・組み込み呼び出しの直接実行形（無ければ None）。"""
        if node.keywords or any(isinstance(arg, ast.Starred)
                                for arg in node.args):
            return None
        arg_code = [self.expr(scope, arg) for arg in node.args]
        if isinstance(node.func, ast.Attribute):
            attr = node.func.attr
            recv = self.expr(scope, node.func.value)
            if attr in STRIP_MODES and len(arg_code) <= 1:
                chars = arg_code[0] if arg_code else "nil"
                return (f"pyStrip({recv}, {chars}, "
                        f"{STRIP_MODES[attr]})")
            if attr in STR_PRED_KINDS and not arg_code:
                return (f"pyStrPred({recv}, "
                        f"{STR_PRED_KINDS[attr]})")
            if attr in FIND_METHODS and len(arg_code) == 1:
                return f'pyFind({recv}, {arg_code[0]}, "{attr}")'
            if attr in ("split", "rsplit") and len(arg_code) <= 2:
                filled = arg_code + ["nil"] * (2 - len(arg_code))
                return (f'pySplit({recv}, {filled[0]}, {filled[1]}, '
                        f'"{attr}")')
            if attr == "pop" and len(arg_code) <= 2:
                filled = arg_code + ["nil"] * (2 - len(arg_code))
                return (f"pyPop({recv}, {len(arg_code)}, "
                        f"{filled[0]}, {filled[1]})")
            helper = METHOD_HELPERS.get(attr)
            if helper is not None:
                low, high, go_name, fill = helper
                if low <= len(arg_code) <= high:
                    filled = arg_code + fill[:high - len(arg_code)]
                    return f"{go_name}({', '.join([recv] + filled)})"
            return None
        if not isinstance(node.func, ast.Name):
            return None
        name = node.func.id
        if scope is not None and scope.is_local(name):
            return None
        module = scope.module if scope else None
        if module is not None and (name in module.functions or
                                   name in module.classes or
                                   name in module.globals or
                                   name in module.imports):
            return None
        if name == "len" and len(arg_code) == 1:
            return f"pyLen({arg_code[0]})"
        if name == "str" and len(arg_code) <= 1:
            return f"pyStr({arg_code[0]})" if arg_code else '""'
        if name == "repr" and len(arg_code) == 1:
            return f"pyRepr({arg_code[0]})"
        if name == "bool" and len(arg_code) <= 1:
            return (f"pyTruthy({arg_code[0]})" if arg_code
                    else "false")
        if name == "isinstance" and len(arg_code) == 2:
            return f"pyIsInstance({arg_code[0]}, {arg_code[1]})"
        if name == "hasattr" and len(arg_code) == 2:
            return f"pyHasAttrCall({arg_code[0]}, {arg_code[1]})"
        if name == "getattr" and 2 <= len(arg_code) <= 3:
            if len(arg_code) == 3:
                return (f"pyGetAttrCall({arg_code[0]}, "
                        f"{arg_code[1]}, {arg_code[2]}, true)")
            return (f"pyGetAttrCall({arg_code[0]}, {arg_code[1]}, "
                    f"nil, false)")
        if name == "setattr" and len(arg_code) == 3:
            return (f"pySetAttrCall({arg_code[0]}, {arg_code[1]}, "
                    f"{arg_code[2]})")
        if name == "type" and len(arg_code) == 1:
            return f"pyTypeCall({arg_code[0]})"
        if name == "id" and len(arg_code) == 1:
            return f"pyID({arg_code[0]})"
        if name in BUILTINS or name in TYPE_NAMES:
            args = self.call_args(scope, node)
            return f'pyBuiltin("{name}", {args})'
        return None

    def expr_BinOp(self, scope, node):
        op = {ast.Add: "+", ast.Sub: "-", ast.Mult: "*",
              ast.Div: "/", ast.FloorDiv: "//", ast.Mod: "%",
              ast.Pow: "**", ast.BitAnd: "&", ast.BitOr: "|",
              ast.BitXor: "^", ast.LShift: "<<",
              ast.RShift: ">>"}[type(node.op)]
        return (f'pyBinOp("{op}", {self.expr(scope, node.left)}, '
                f'{self.expr(scope, node.right)})')

    def expr_UnaryOp(self, scope, node):
        op = {ast.Not: "not", ast.USub: "-", ast.UAdd: "+",
              ast.Invert: "~"}[type(node.op)]
        return f'pyUnaryOp("{op}", {self.expr(scope, node.operand)})'

    def expr_BoolOp(self, scope, node):
        # 💡 短絡評価を保つため即時関数にする
        lines = ["func() interface{} {"]
        op = "&&" if isinstance(node.op, ast.And) else "||"
        for index, value in enumerate(node.values):
            temp = scope.new_temp()
            lines.append(f"\t{temp} := {self.expr(scope, value)}")
            if index < len(node.values) - 1:
                cond = f"!pyTruthy({temp})" if op == "&&" \
                    else f"pyTruthy({temp})"
                lines.append(f"\tif {cond} {{ return {temp} }}")
            else:
                lines.append(f"\treturn {temp}")
        lines.append("}()")
        return "\n".join(lines)

    def expr_Compare(self, scope, node):
        parts = []
        left = node.left
        for op, right in zip(node.ops, node.comparators):
            left_code = self.expr(scope, left)
            right_code = self.expr(scope, right)
            if isinstance(op, ast.Eq):
                parts.append(f"pyEq({left_code}, {right_code})")
            elif isinstance(op, ast.NotEq):
                parts.append(f"!pyEq({left_code}, {right_code})")
            elif isinstance(op, ast.Is):
                parts.append(f"pyIs({left_code}, {right_code})")
            elif isinstance(op, ast.IsNot):
                parts.append(f"!pyIs({left_code}, {right_code})")
            elif isinstance(op, ast.In):
                parts.append(f"pyIn({left_code}, {right_code})")
            elif isinstance(op, ast.NotIn):
                parts.append(f"!pyIn({left_code}, {right_code})")
            else:
                symbol = {ast.Lt: "< 0", ast.LtE: "<= 0",
                          ast.Gt: "> 0", ast.GtE: ">= 0"}[type(op)]
                parts.append(
                    f"pyCompare({left_code}, {right_code}) {symbol}")
            left = right
        return "(" + " && ".join(parts) + ")"

    def expr_IfExp(self, scope, node):
        return (f"func() interface{{}} {{ if pyTruthy("
                f"{self.expr(scope, node.test)}) "
                f"{{ return {self.expr(scope, node.body)} }}; "
                f"return {self.expr(scope, node.orelse)} }}()")

    def expr_JoinedStr(self, scope, node):
        parts = []
        for value in node.values:
            if isinstance(value, ast.Constant):
                if value.value:
                    parts.append(go_string(value.value))
            elif isinstance(value, ast.FormattedValue):
                inner = self.expr(scope, value.value)
                if value.conversion == ord("r"):
                    parts.append(f"pyRepr({inner})")
                elif value.format_spec is not None:
                    spec = "".join(
                        part.value for part in value.format_spec.values
                        if isinstance(part, ast.Constant))
                    parts.append(
                        f'pyFormatSpec({inner}, {go_string(spec)})')
                else:
                    parts.append(f"pyStr({inner})")
        if not parts:
            return '""'
        return "(" + " + ".join(parts) + ")"

    def display_items(self, scope, elts):
        items = []
        for elt in elts:
            if isinstance(elt, ast.Starred):
                items.append(f"&pyStar{{value: "
                             f"{self.expr(scope, elt.value)}}}")
            else:
                items.append(self.expr(scope, elt))
        return ", ".join(items)

    def expr_List(self, scope, node):
        return f"pyListOf({self.display_items(scope, node.elts)})"

    def expr_Tuple(self, scope, node):
        return f"pyTupleOf({self.display_items(scope, node.elts)})"

    def expr_Set(self, scope, node):
        return f"pySetOf({self.display_items(scope, node.elts)})"

    def expr_Dict(self, scope, node):
        pairs = []
        for key, value in zip(node.keys, node.values):
            if key is None:
                pairs.append(f"&pyStar{{value: "
                             f"{self.expr(scope, value)}}}")
            else:
                pairs.append(self.expr(scope, key))
                pairs.append(self.expr(scope, value))
        return f"pyDictOf({', '.join(pairs)})"

    def expr_Subscript(self, scope, node):
        container = self.expr(scope, node.value)
        if isinstance(node.slice, ast.Slice):
            sl = node.slice
            lo = self.expr(scope, sl.lower) if sl.lower else "nil"
            hi = self.expr(scope, sl.upper) if sl.upper else "nil"
            step = self.expr(scope, sl.step) if sl.step else "nil"
            return f"pySlice({container}, {lo}, {hi}, {step})"
        return f"pyIndex({container}, {self.expr(scope, node.slice)})"

    def comprehension(self, scope, node, kind):
        inner = Scope(scope.module, outer=scope)
        inner.loop_depth = scope.loop_depth
        inner.in_try = scope.in_try
        for gen in node.generators:
            for name in target_names(gen.target):
                inner.locals.add(name)
        lines = ["func() interface{} {"]
        if kind == "dict":
            lines.append("\tout := newPyDict()")
        elif kind == "set":
            lines.append("\tout := &pySet{}")
        else:
            lines.append("\tout := &pyList{}")
        for name in sorted(inner.locals):
            lines.append(f"\tvar v_{name} interface{{}}")
            lines.append(f"\t_ = v_{name}")
        indent = "\t"

        def emit_generators(index):
            nonlocal indent
            if index == len(node.generators):
                if kind == "dict":
                    lines.append(
                        f"{indent}out.set({self.expr(inner, node.key)}, "
                        f"{self.expr(inner, node.value)})")
                elif kind == "set":
                    lines.append(
                        f"{indent}out.add({self.expr(inner, node.elt)})")
                else:
                    lines.append(
                        f"{indent}out.items = append(out.items, "
                        f"{self.expr(inner, node.elt)})")
                return
            gen = node.generators[index]
            temp = inner.new_temp()
            lines.append(
                f"{indent}for _, {temp} := range "
                f"pyIter({self.expr(inner if index else scope, gen.iter)}) {{")
            indent += "\t"
            lines.extend(self.assign_target(
                inner, gen.target, temp, indent))
            for cond in gen.ifs:
                lines.append(
                    f"{indent}if !pyTruthy({self.expr(inner, cond)}) "
                    f"{{ continue }}")
            emit_generators(index + 1)
            indent = indent[:-1]
            lines.append(f"{indent}}}")

        emit_generators(0)
        lines.append("\treturn out")
        lines.append("}()")
        return "\n".join(lines)

    def expr_ListComp(self, scope, node):
        return self.comprehension(scope, node, "list")

    def expr_SetComp(self, scope, node):
        return self.comprehension(scope, node, "set")

    def expr_DictComp(self, scope, node):
        return self.comprehension(scope, node, "dict")

    def expr_GeneratorExp(self, scope, node):
        # 💡 any/all/sum/join 等へ渡る想定でリスト化する
        return self.comprehension(scope, node, "list")

    def expr_Lambda(self, scope, node):
        inner = Scope(scope.module, outer=scope)
        for arg in node.args.args:
            inner.locals.add(arg.arg)
        binding = self.bind_params(inner, node.args)
        body = self.expr(inner, node.body)
        lines = ["&pyFunc{name: \"<lambda>\", "
                 "fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {"]
        lines.extend("\t" + line for line in binding)
        lines.append(f"\treturn {body}")
        lines.append("}}")
        return "\n".join(lines)

    def expr_Starred(self, scope, node):
        return f"&pyStar{{value: {self.expr(scope, node.value)}}}"

    # 📌 代入先
    def assign_target(self, scope, target, value_code, indent):
        lines = []
        if isinstance(target, ast.Name):
            lines.append(f"{indent}{self.name_target(scope, target.id)}"
                         f" = {value_code}")
        elif isinstance(target, ast.Attribute):
            lines.append(
                f"{indent}pySetAttr({self.expr(scope, target.value)}, "
                f'"{target.attr}", {value_code})')
        elif isinstance(target, ast.Subscript):
            if isinstance(target.slice, ast.Slice):
                raise ValueError("スライス代入は未対応")
            lines.append(
                f"{indent}pySetIndex({self.expr(scope, target.value)}, "
                f"{self.expr(scope, target.slice)}, {value_code})")
        elif isinstance(target, (ast.Tuple, ast.List)):
            temp = scope.new_temp()
            starred = [i for i, elt in enumerate(target.elts)
                       if isinstance(elt, ast.Starred)]
            if starred:
                at = starred[0]
                lines.append(f"{indent}{temp} := pyIter({value_code})")
                for i, elt in enumerate(target.elts):
                    if isinstance(elt, ast.Starred):
                        tail = len(target.elts) - i - 1
                        end = f"len({temp})-{tail}" if tail else \
                            f"len({temp})"
                        lines.extend(self.assign_target(
                            scope, elt.value,
                            f"&pyList{{items: append([]interface{{}}{{}}"
                            f", {temp}[{i}:{end}]...)}}", indent))
                    elif i < at:
                        lines.extend(self.assign_target(
                            scope, elt, f"{temp}[{i}]", indent))
                    else:
                        back = len(target.elts) - i
                        lines.extend(self.assign_target(
                            scope, elt, f"{temp}[len({temp})-{back}]",
                            indent))
            else:
                lines.append(
                    f"{indent}{temp} := pyUnpack({value_code}, "
                    f"{len(target.elts)})")
                for i, elt in enumerate(target.elts):
                    lines.extend(self.assign_target(
                        scope, elt, f"{temp}[{i}]", indent))
        elif isinstance(target, ast.Starred):
            lines.extend(self.assign_target(
                scope, target.value, value_code, indent))
        else:
            raise ValueError(f"未対応の代入先 {type(target).__name__}")
        return lines

    def name_target(self, scope, name):
        if scope is not None and scope.is_local(name) and \
                name not in scope.globals_declared:
            return f"v_{name}"
        module = scope.module
        if name in module.globals:
            return f"g_{module.name}_{name}"
        # 💡 モジュール初期化中の代入
        module.globals.add(name)
        return f"g_{module.name}_{name}"

    # 📌 文の変換
    def stmts(self, scope, body, indent):
        lines = []
        for node in body:
            lines.extend(self.stmt(scope, node, indent))
        return lines

    def stmt(self, scope, node, indent):
        handler = getattr(self, "stmt_" + type(node).__name__, None)
        if handler is None:
            raise ValueError(
                f"未対応の文 {type(node).__name__} "
                f"({scope.module.name}:{node.lineno})")
        return handler(scope, node, indent)

    def stmt_Expr(self, scope, node, indent):
        if isinstance(node.value, ast.Constant) and \
                isinstance(node.value.value, str):
            return []  # 💡 docstring
        return [f"{indent}_ = {self.expr(scope, node.value)}"]

    def stmt_Assign(self, scope, node, indent):
        value = self.expr(scope, node.value)
        if len(node.targets) == 1 and \
                isinstance(node.targets[0], ast.Name):
            return self.assign_target(scope, node.targets[0], value,
                                      indent)
        temp = scope.new_temp()
        lines = [f"{indent}{temp} := {value}"]
        for target in node.targets:
            lines.extend(self.assign_target(scope, target, temp, indent))
        return lines

    def stmt_AnnAssign(self, scope, node, indent):
        if node.value is None:
            return []
        return self.assign_target(scope, node.target,
                                  self.expr(scope, node.value), indent)

    def stmt_AugAssign(self, scope, node, indent):
        op = {ast.Add: "+=", ast.Sub: "-=", ast.Mult: "*=",
              ast.Div: "/=", ast.FloorDiv: "//=", ast.Mod: "%=",
              ast.BitAnd: "&=", ast.BitOr: "|=",
              ast.BitXor: "^="}[type(node.op)]
        value = self.expr(scope, node.value)
        target = node.target
        if isinstance(target, ast.Name):
            name = self.name_target(scope, target.id)
            return [f'{indent}{name} = pyAugOp("{op}", {name}, {value})']
        if isinstance(target, ast.Attribute):
            obj = self.expr(scope, target.value)
            temp = scope.new_temp()
            return [
                f"{indent}{temp} := {obj}",
                f'{indent}pySetAttr({temp}, "{target.attr}", '
                f'pyAugOp("{op}", pyGetAttr({temp}, "{target.attr}"), '
                f'{value}))',
            ]
        if isinstance(target, ast.Subscript):
            container = self.expr(scope, target.value)
            index = self.expr(scope, target.slice)
            temp = scope.new_temp()
            itemp = scope.new_temp()
            return [
                f"{indent}{temp} := {container}",
                f"{indent}{itemp} := {index}",
                f'{indent}pySetIndex({temp}, {itemp}, '
                f'pyAugOp("{op}", pyIndex({temp}, {itemp}), {value}))',
            ]
        raise ValueError("未対応の複合代入先")

    def stmt_Return(self, scope, node, indent):
        value = self.expr(scope, node.value) if node.value else "nil"
        if scope.in_try:
            return [f'{indent}return "return", {value}']
        return [f"{indent}return {value}"]

    def stmt_If(self, scope, node, indent):
        lines = [f"{indent}if pyTruthy({self.expr(scope, node.test)}) {{"]
        lines.extend(self.stmts(scope, node.body, indent + "\t"))
        if node.orelse:
            lines.append(f"{indent}}} else {{")
            lines.extend(self.stmts(scope, node.orelse, indent + "\t"))
        lines.append(f"{indent}}}")
        return lines

    def stmt_While(self, scope, node, indent):
        lines = [f"{indent}for pyTruthy({self.expr(scope, node.test)}) {{"]
        scope.loop_depth += 1
        lines.extend(self.stmts(scope, node.body, indent + "\t"))
        scope.loop_depth -= 1
        lines.append(f"{indent}}}")
        if node.orelse:
            lines.extend(self.stmts(scope, node.orelse, indent))
        return lines

    def stmt_For(self, scope, node, indent):
        temp = scope.new_temp()
        lines = [f"{indent}for _, {temp} := range "
                 f"pyIter({self.expr(scope, node.iter)}) {{"]
        lines.extend(self.assign_target(scope, node.target, temp,
                                        indent + "\t"))
        scope.loop_depth += 1
        lines.extend(self.stmts(scope, node.body, indent + "\t"))
        scope.loop_depth -= 1
        lines.append(f"{indent}}}")
        if node.orelse:
            lines.extend(self.stmts(scope, node.orelse, indent))
        return lines

    def stmt_Break(self, scope, node, indent):
        if scope.in_try and scope.loop_depth == 0:
            return [f'{indent}return "break", nil']
        return [f"{indent}break"]

    def stmt_Continue(self, scope, node, indent):
        if scope.in_try and scope.loop_depth == 0:
            return [f'{indent}return "continue", nil']
        return [f"{indent}continue"]

    def stmt_Raise(self, scope, node, indent):
        if node.exc is None:
            return [f"{indent}panic(v__exc)"]
        if scope.in_try:
            return [f'{indent}return "", '
                    f'pyRaiseValue({self.expr(scope, node.exc)})']
        return [f"{indent}return "
                f"pyRaiseValue({self.expr(scope, node.exc)})"]

    def stmt_Assert(self, scope, node, indent):
        message = self.expr(scope, node.msg) if node.msg else '""'
        return [f"{indent}if !pyTruthy({self.expr(scope, node.test)}) {{",
                f'{indent}\tpanic(&pyExc{{typeName: "AssertionError", '
                f'args: []interface{{}}{{{message}}}}})',
                f"{indent}}}"]

    def stmt_Pass(self, scope, node, indent):
        return []

    def stmt_Global(self, scope, node, indent):
        return []

    def stmt_Nonlocal(self, scope, node, indent):
        return []

    def stmt_Delete(self, scope, node, indent):
        lines = []
        for target in node.targets:
            if isinstance(target, ast.Subscript):
                if isinstance(target.slice, ast.Slice):
                    sl = target.slice
                    lo = self.expr(scope, sl.lower) if sl.lower else "nil"
                    hi = self.expr(scope, sl.upper) if sl.upper else "nil"
                    step = self.expr(scope, sl.step) if sl.step else "nil"
                    lines.append(
                        f"{indent}pyDelSlice("
                        f"{self.expr(scope, target.value)}, "
                        f"{lo}, {hi}, {step})")
                else:
                    lines.append(
                        f"{indent}pyDelIndex("
                        f"{self.expr(scope, target.value)}, "
                        f"{self.expr(scope, target.slice)})")
            elif isinstance(target, ast.Attribute):
                lines.append(
                    f"{indent}pySetAttr("
                    f"{self.expr(scope, target.value)}, "
                    f'"{target.attr}", nil)')
            else:
                lines.append(
                    f"{indent}{self.name_target(scope, target.id)} = nil")
        return lines

    def stmt_Import(self, scope, node, indent):
        lines = []
        for alias in node.names:
            local = alias.asname or alias.name.split(".")[0]
            if alias.name in STDLIB_MODULES:
                lines.append(
                    f'{indent}v_{local} = &pyModule{{name: '
                    f'"{alias.name}"}}')
        return lines

    def stmt_ImportFrom(self, scope, node, indent):
        module = node.module or ""
        lines = []
        for alias in node.names:
            local = alias.asname or alias.name
            if module in ("typing", "collections.abc", "dataclasses"):
                continue
            if module == "datetime" and alias.name == "datetime":
                lines.append(f'{indent}v_{local} = &pyType{{name: '
                             f'"datetime"}}')
                continue
            if module == "zoneinfo":
                lines.append(
                    f'{indent}v_{local} = pyModuleAttr("zoneinfo", '
                    f'"{alias.name}")')
                continue
            if (module, alias.name) in STUB_IMPORTS:
                lines.append(
                    f"{indent}v_{local} = "
                    f"{STUB_IMPORTS[(module, alias.name)]}")
                continue
            if module == "" :
                lines.append(
                    f'{indent}v_{local} = &pyModule{{name: '
                    f'"{alias.name}"}}')
                continue
            entry = ("module", module, alias.name)
            lines.append(f"{indent}v_{local} = "
                         f"{self.import_value(entry, local)}")
        return lines

    def stmt_FunctionDef(self, scope, node, indent):
        # 💡 入れ子関数。外側のローカルはGoのクロージャで捕まえる
        inner = Scope(scope.module, outer=scope)
        self.collect_locals(inner, node)
        lines = [f"{indent}v_{node.name} = &pyFunc{{name: "
                 f'"{node.name}", fn: func(self interface{{}}, '
                 f'pos []interface{{}}, kw *pyDict) interface{{}} {{']
        lines.extend(indent + "\t" + line
                     for line in self.function_body(inner, node))
        lines.append(f"{indent}}}}}")
        return lines

    def stmt_Try(self, scope, node, indent):
        def closure(body, extra_locals=()):
            inner = Scope(scope.module, outer=scope)
            inner.locals = scope.locals
            inner.globals_declared = scope.globals_declared
            inner.in_try = scope.in_try + 1
            inner.loop_depth = 0
            inner.temp = scope.temp
            lines = ["func() (string, interface{}) {"]
            for name in extra_locals:
                lines.append(f"\tvar v_{name} interface{{}}")
                lines.append(f"\t_ = v_{name}")
            lines.extend(self.stmts(inner, body, "\t"))
            scope.temp = inner.temp
            if not body or not isinstance(
                    body[-1], (ast.Return, ast.Raise, ast.Break,
                               ast.Continue)):
                lines.append('\treturn "", nil')
            lines.append("}")
            return "\n".join(lines)

        handlers = []
        for handler in node.handlers:
            if handler.type is None:
                types = "nil"
            elif isinstance(handler.type, ast.Tuple):
                names = [self.type_name(elt) for elt in handler.type.elts]
                types = ("[]string{" +
                         ", ".join(go_string(n) for n in names) + "}")
            else:
                types = f'[]string{{"{self.type_name(handler.type)}"}}'
            body = handler.body
            if handler.name:
                body = [ast.Assign(
                    targets=[ast.Name(id=handler.name, ctx=ast.Store())],
                    value=ast.Name(id="_exc", ctx=ast.Load()))] + body
            inner = Scope(scope.module, outer=scope)
            inner.locals = set(scope.locals) | {"_exc"}
            if handler.name:
                inner.locals.add(handler.name)
            inner.globals_declared = scope.globals_declared
            inner.in_try = scope.in_try + 1
            inner.loop_depth = 0
            inner.temp = scope.temp
            lines = ["func(exc interface{}) (string, interface{}) {",
                     "\tv__exc := exc",
                     "\t_ = v__exc"]
            if handler.name:
                lines.append(f"\tvar v_{handler.name} interface{{}}")
                lines.append(f"\t_ = v_{handler.name}")
            lines.extend(self.stmts(inner, body, "\t"))
            scope.temp = inner.temp
            if not body or not isinstance(
                    body[-1], (ast.Return, ast.Raise, ast.Break,
                               ast.Continue)):
                lines.append('\treturn "", nil')
            lines.append("}")
            handlers.append(
                f"{{types: {types}, fn: " + "\n".join(lines) + "}")
        finally_code = "nil"
        if node.finalbody:
            finally_code = closure(node.finalbody)
        flow = scope.new_temp()
        value = scope.new_temp()
        lines = [
            f"{indent}{flow}, {value} := pyTry(",
            f"{indent}\t{closure(node.body)},",
            f"{indent}\t[]pyHandler{{{', '.join(handlers)}}},",
            f"{indent}\t{finally_code})",
        ]
        if node.orelse:
            # 💡 else節は例外なしのときだけ（対象コードでは未使用）
            lines.extend(self.stmts(scope, node.orelse, indent))
        if scope.in_try:
            lines.append(f'{indent}if {flow} != "" {{ '
                         f'return {flow}, {value} }}')
        else:
            lines.append(f'{indent}if {flow} == "return" {{ '
                         f'return {value} }}')
            if scope.loop_depth > 0:
                lines.append(f'{indent}if {flow} == "break" {{ break }}')
                lines.append(
                    f'{indent}if {flow} == "continue" {{ continue }}')
        lines.append(f"{indent}_ = {value}")
        return lines

    def type_name(self, node):
        if isinstance(node, ast.Name):
            return node.id
        if isinstance(node, ast.Attribute):
            return node.attr
        return "?"

    # 📌 関数本体
    def collect_locals(self, scope, node):
        args = node.args
        for arg in args.posonlyargs + args.args + args.kwonlyargs:
            scope.locals.add(arg.arg)
        if args.vararg:
            scope.locals.add(args.vararg.arg)
        if args.kwarg:
            scope.locals.add(args.kwarg.arg)

        def visit(current):
            if isinstance(current, ast.Global):
                scope.globals_declared.update(current.names)
                return
            if isinstance(current, ast.FunctionDef) and \
                    current is not node:
                scope.locals.add(current.name)
                return  # 💡 入れ子の中は別スコープ
            if isinstance(current, ast.Lambda):
                return
            if isinstance(current, (ast.ListComp, ast.SetComp,
                                    ast.DictComp, ast.GeneratorExp)):
                # 💡 内包表記の変数は別スコープ。ただし iter は外側
                visit(current.generators[0].iter)
                for gen in current.generators:
                    for cond in gen.ifs:
                        visit(cond)
                if isinstance(current, ast.DictComp):
                    visit(current.key)
                    visit(current.value)
                else:
                    visit(current.elt)
                return
            if isinstance(current, ast.Name) and \
                    isinstance(current.ctx, ast.Store):
                scope.locals.add(current.id)
            if isinstance(current, ast.ExceptHandler) and current.name:
                scope.locals.add(current.name)
            if isinstance(current, (ast.Import, ast.ImportFrom)):
                for alias in current.names:
                    scope.locals.add(alias.asname or
                                     alias.name.split(".")[0])
            for child in ast.iter_child_nodes(current):
                visit(child)

        for stmt_node in node.body:
            visit(stmt_node)
        scope.locals -= scope.globals_declared

    def bind_params(self, scope, args, is_method=False):
        lines = []
        positional = args.posonlyargs + args.args
        defaults = [None] * (len(positional) - len(args.defaults)) + \
            list(args.defaults)
        for index, (arg, default) in enumerate(
                zip(positional, defaults)):
            if is_method and index == 0:
                # 💡 メソッドのselfは呼び出し規約で別に渡る
                lines.append(f"v_{arg.arg} := self")
                lines.append(f"_ = v_{arg.arg}")
                continue
            default_code = self.expr(scope, default) if default \
                else "pyMissing"
            at = index - 1 if is_method else index
            lines.append(
                f'v_{arg.arg} := pyPos(pos, kw, {at}, "{arg.arg}", '
                f'{default_code})')
            lines.append(f"_ = v_{arg.arg}")
        if args.vararg:
            lines.append(
                f"v_{args.vararg.arg} := pyVarargs(pos, "
                f"{len(positional) - (1 if is_method else 0)})")
            lines.append(f"_ = v_{args.vararg.arg}")
        for arg, default in zip(args.kwonlyargs, args.kw_defaults):
            default_code = self.expr(scope, default) if default \
                else "pyMissing"
            lines.append(
                f'v_{arg.arg} := pyKw(kw, "{arg.arg}", '
                f'{default_code})')
            lines.append(f"_ = v_{arg.arg}")
        if args.kwarg:
            known = [arg.arg for arg in positional + args.kwonlyargs]
            known_code = ", ".join(go_string(name) for name in known)
            lines.append(
                f"v_{args.kwarg.arg} := pyKwargs(kw, {known_code})")
            lines.append(f"_ = v_{args.kwarg.arg}")
        return lines

    def function_body(self, scope, node, is_method=False):
        lines = self.bind_params(scope, node.args, is_method)
        params = {arg.arg for arg in
                  node.args.posonlyargs + node.args.args +
                  node.args.kwonlyargs}
        if node.args.vararg:
            params.add(node.args.vararg.arg)
        if node.args.kwarg:
            params.add(node.args.kwarg.arg)
        for name in sorted(scope.locals - params):
            # 💡 外側スコープの変数は再宣言しない
            if scope.outer is not None and scope.outer.is_local(name):
                continue
            lines.append(f"var v_{name} interface{{}}")
            lines.append(f"_ = v_{name}")
        lines.extend(self.stmts(scope, node.body, ""))
        if not node.body or not isinstance(node.body[-1],
                                          (ast.Return, ast.Raise)):
            lines.append("return nil")
        return lines

    def function_def(self, module, node, go_name, is_method=False):
        scope = Scope(module)
        self.collect_locals(scope, node)
        lines = [f"func {go_name}(self interface{{}}, "
                 f"pos []interface{{}}, kw *pyDict) interface{{}} {{"]
        lines.extend("\t" + line
                     for line in self.function_body(
                         scope, node, is_method))
        lines.append("}")
        return lines

    # 📌 モジュール全体
    def module_code(self, module):
        lines = [
            "// 📌 Python版コンパイラの移植（生成コード）",
            f"// 💡 src/sabalang/{module.name}.py と同じ手順。"
            "手で直さず",
            "// 💡 runtimes/go/gen/compiler_gen.py で再生成すること",
            "package main",
            "",
        ]
        for name in sorted(module.globals):
            lines.append(f"var g_{module.name}_{name} interface{{}}")
        if module.globals:
            lines.append("")
        for node in module.tree.body:
            if isinstance(node, ast.FunctionDef):
                lines.extend(self.function_def(
                    module, node, f"fn_{module.name}_{node.name}"))
                lines.append("")
            elif isinstance(node, ast.ClassDef):
                for item in node.body:
                    if isinstance(item, ast.FunctionDef):
                        lines.extend(self.function_def(
                            module, item,
                            f"fn_{module.name}_{node.name}_{item.name}",
                            is_method=True))
                        lines.append("")
        # 💡 初期化: クラス登録とトップレベル文を順に実行する
        lines.append("func init() {")
        for node in module.tree.body:
            if isinstance(node, ast.ClassDef):
                methods = []
                for item in node.body:
                    if isinstance(item, ast.FunctionDef):
                        methods.append(
                            f'"{item.name}": {{name: "{item.name}", '
                            f'fn: fn_{module.name}_{node.name}_'
                            f'{item.name}}}')
                lines.append(
                    f'\tpyClasses["{node.name}"] = &pyClass{{'
                    f'name: "{node.name}", methods: '
                    f'map[string]*pyFunc{{{", ".join(methods)}}}}}')
        scope = Scope(module)
        for node in module.tree.body:
            if isinstance(node, (ast.FunctionDef, ast.ClassDef,
                                 ast.Import, ast.ImportFrom)):
                continue
            if isinstance(node, ast.Expr) and \
                    isinstance(node.value, ast.Constant):
                continue
            lines.extend(self.stmt(scope, node, "\t"))
        lines.append("}")
        return "\n".join(lines) + "\n"


def generate_ast_table():
    """ast_nodes.py の項目・既定値表とタイムゾーン一覧を生成する。"""
    import inspect
    import sys as _sys
    _sys.path.insert(0, str(ROOT / "src"))
    from sabalang import ast_nodes as ast_nodes
    from zoneinfo import available_timezones

    def go_value(value):
        if value is None:
            return "nil"
        if value is True:
            return "true"
        if value is False:
            return "false"
        if isinstance(value, str):
            return go_string(value)
        if isinstance(value, float):
            return repr(value)
        if isinstance(value, int):
            return f"int64({value})"
        if isinstance(value, tuple) and not value:
            return "&pyTuple{}"
        raise ValueError(repr(value))

    lines = ["// 📌 構文木ノードの項目と既定値",
             "// 💡 Python版 ast_nodes.py の _fields / 既定値を"
             "そのまま写した表",
             "// 💡 生成: runtimes/go/gen/compiler_gen.py",
             "package main", "",
             "// 💡 ノード種別ごとの項目名（順序つき）",
             "var astNodeFields = map[string][]string{"]
    defaults = ["", "// 💡 ノード種別ごとの既定値"
                "（list/dict は生成のたびに新しく作る）",
                "var astNodeDefaults = "
                "map[string]map[string]interface{}{"]
    for name in sorted(dir(ast_nodes)):
        obj = getattr(ast_nodes, name)
        if inspect.isclass(obj) and issubclass(obj, ast_nodes.Node) \
                and obj is not ast_nodes.Node:
            fields = ", ".join(go_string(f) for f in obj._fields)
            lines.append(f'\t"{name}": {{{fields}}},')
            entries = []
            for key, marker in obj._defaults.items():
                if marker.factory is list:
                    value = "&pyList{}"
                elif marker.factory is dict:
                    value = "newPyDict()"
                elif marker.factory:
                    raise ValueError(marker.factory)
                else:
                    value = go_value(marker.default)
                entries.append(f"{go_string(key)}: {value}")
            defaults.append(f'\t"{name}": {{{", ".join(entries)}}},')
    lines.append("}")
    defaults.append("}")
    (OUT / "compiler_ast.go").write_text(
        "\n".join(lines + defaults) + "\n", encoding="utf-8")
    print("生成: compiler_ast.go")

    names = sorted(available_timezones())
    tz = ["// 📌 タイムゾーン名の一覧（打ち間違い候補用）",
          "// 💡 Python版 zoneinfo.available_timezones() と同じ並び",
          "package main", "",
          "// 💡 利用できるタイムゾーン名の集合を返す",
          "func pyAvailableTimezones() interface{} {",
          "\tset := &pySet{}",
          "\tfor _, name := range pyTimezoneNames {",
          "\t\tset.add(name)", "\t}", "\treturn set", "}", "",
          "var pyTimezoneNames = []string{"]
    for i in range(0, len(names), 4):
        tz.append("\t" + ", ".join(
            go_string(n) for n in names[i:i + 4]) + ",")
    tz.append("}")
    (OUT / "compiler_timezones.go").write_text(
        "\n".join(tz) + "\n", encoding="utf-8")
    print("生成: compiler_timezones.go")


def main():
    modules = {}
    for _, name in MODULES:
        tree = ast.parse((SRC / f"{name}.py").read_text(
            encoding="utf-8"))
        modules[name] = ModuleInfo(name, tree)
    generate_ast_table()
    generator = Generator(modules)
    for order, name in MODULES:
        code = generator.module_code(modules[name])
        path = OUT / f"compiler_gen_{order}_{name}.go"
        path.write_text(code, encoding="utf-8")
        print(f"生成: {path.name} ({len(code.splitlines())}行)")
    for warning in generator.warnings:
        print(f"警告: {warning}", file=sys.stderr)
    return 1 if generator.warnings else 0


if __name__ == "__main__":
    sys.exit(main())
