# 📌 Python版コンパイラのRust移植コード生成
"""src/sabalang のコンパイラ部品をRustへ変換する。

対象: errors・lexer・env_config・commands・parser・checker・ir。
生成物は runtimes/rust/standalone/src/compiler_gen_*.rs で、
動的な値の基盤（compiler_runtime.rs / compiler_builtins.rs）の
上でPython版と同じ手順を踏む。取り込みは親側で
`mod compiler { include!(runtime); include!(builtins);
include!(gen01); ... }` の形を想定する。
Python版を変更したら再生成して差分を確認する:

    python3 runtimes/rust/standalone/gen/compiler_gen.py

checkerが借りる http_client・media・logbook・scheduling・store の
検査関数は compiler_builtins.rs 側の手書き実装へつなぐ。
Go版（runtimes/go/gen/compiler_gen.py）と同じ変換をRust向けに
適応したもので、値は PyValue、ローカル変数は PyCell
（cloneで共有するセル）で表す。
"""

import ast
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[4]
SRC = ROOT / "src" / "sabalang"
OUT = ROOT / "runtimes" / "rust" / "standalone" / "src"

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

# 💡 生成関数ごとの警告許可。Pythonのローカルは関数冒頭で
# 💡 全てnil宣言してから代入するため、読まれる前に上書き
# 💡 される代入（unused_assignments）や未使用のローカルが
# 💡 構造上避けられない。手書きコードには適用しない
GENERATED_ALLOW = (
    "#[allow(unused_variables, unused_mut, unused_assignments, "
    "dead_code, non_snake_case, unused_braces)]")

BUILTINS = {
    "len", "str", "repr", "bool", "int", "float", "list", "tuple",
    "set", "frozenset", "dict", "sorted", "reversed", "any", "all",
    "sum", "min", "max", "abs", "round", "range", "enumerate",
    "zip", "next", "isinstance", "getattr", "hasattr", "setattr",
    "type", "id", "super", "print",
}
TYPE_NAMES = {"str", "int", "float", "bool", "list", "tuple", "set",
              "frozenset", "dict"}

# 💡 メソッド呼び出しの直接実行（fastcall）。
# 💡 属性名 -> (最小引数, 最大引数, Rust関数, 不足分を埋める式)。
# 💡 受け手の型が想定と違う場合はヘルパー側が通常経路へ戻す
METHOD_HELPERS = {
    "append": (1, 1, "py_append", []),
    "extend": (1, 1, "py_extend", []),
    "insert": (2, 2, "py_insert", []),
    "remove": (1, 1, "py_remove", []),
    "add": (1, 1, "py_add", []),
    "discard": (1, 1, "py_discard", []),
    "update": (1, 1, "py_update", []),
    "clear": (0, 0, "py_clear", []),
    "copy": (0, 0, "py_copy", []),
    "sort": (0, 0, "py_sort", []),
    "reverse": (0, 0, "py_reverse", []),
    "get": (1, 2, "py_dict_get", ["py_nil()"]),
    "keys": (0, 0, "py_keys", []),
    "values": (0, 0, "py_values", []),
    "items": (0, 0, "py_items", []),
    "setdefault": (1, 2, "py_set_default", ["py_nil()"]),
    "join": (1, 1, "py_join", []),
    "lower": (0, 0, "py_lower", []),
    "upper": (0, 0, "py_upper", []),
    "startswith": (1, 1, "py_starts_with", []),
    "endswith": (1, 1, "py_ends_with", []),
    "replace": (2, 3, "py_replace", ["py_nil()"]),
    "count": (1, 1, "py_count", []),
    "index": (1, 1, "py_index_of", []),
    "is_integer": (0, 0, "py_is_integer", []),
}
STRIP_MODES = {"strip": 0, "lstrip": 1, "rstrip": 2}
STR_PRED_KINDS = {"isdigit": 0, "isalpha": 1, "isalnum": 2,
                  "isspace": 3, "isupper": 4, "islower": 5}
FIND_METHODS = {"find", "rfind"}


# 💡 手書き実装へつなぐ import（モジュール名, 名前）→ Rust式
def _stub_wrap(name, rust_name):
    # 💡 手書き側は &str を受ける（Go版の pyStr(pos[0]) と同じ）
    return (
        f'py_func_closure("{name}", Rc::new(move |self_: PyValue, '
        f'pos: &[PyValue], kw: &PyValue| -> PyValue '
        f'{{ let _ = (self_, kw); '
        f'{rust_name}(&py_str_of(pos[0].clone())) }}))')


STUB_IMPORTS = {
    ("http_client", "parse_allow_local"):
        _stub_wrap("parse_allow_local", "py_parse_allow_local"),
    ("http_client", "valid_allow_host"):
        _stub_wrap("valid_allow_host", "py_valid_allow_host"),
    ("http_client", "validate_url"):
        'py_func("validate_url", py_validate_url)',
    ("media", "SEND_EXTENSIONS"): "py_send_extensions()",
    ("media", "validate_relative_path"):
        'py_func("validate_relative_path", '
        'py_validate_relative_path)',
    ("logbook", "LOG_FORMATS"): "py_log_formats()",
    ("logbook", "normalize_level"):
        _stub_wrap("normalize_level", "py_normalize_level"),
    ("scheduling", "load_timezone"):
        _stub_wrap("load_timezone", "py_load_timezone"),
    ("store", "validate_store_value"):
        'py_func("validate_store_value", py_validate_store_value)',
    ("scheduling", "parse_daily_time"):
        _stub_wrap("parse_daily_time", "py_parse_daily_time"),
}

# 💡 標準ライブラリのモジュール import
STDLIB_MODULES = {"re", "math", "shlex", "difflib", "zoneinfo"}


def rust_string(text):
    """Rustの文字列リテラルにする。"""
    out = ['"']
    for char in text:
        if char == '"':
            out.append('\\"')
        elif char == "\\":
            out.append("\\\\")
        elif char == "\n":
            out.append("\\n")
        elif char == "\r":
            out.append("\\r")
        elif char == "\t":
            out.append("\\t")
        elif ord(char) < 0x20 or ord(char) == 0x7F:
            out.append("\\u{%x}" % ord(char))
        else:
            out.append(char)
    out.append('"')
    return "".join(out)


def global_name(module_name, name):
    """グローバル変数の thread_local 名。"""
    cleaned = re.sub(r"[^0-9A-Za-z]", "_", name.upper())
    return f"G_{module_name.upper()}_{cleaned}"


class ModuleInfo:
    """モジュールのトップレベル定義の一覧。"""

    def __init__(self, name, tree):
        self.name = name
        self.tree = tree
        self.functions = {}   # 💡 名前 -> FunctionDef
        self.classes = {}     # 💡 名前 -> ClassDef
        self.globals = set()  # 💡 変数名
        self.imports = {}     # 💡 ローカル名 -> Rust式かタプル
        for node in tree.body:
            if isinstance(node, ast.FunctionDef):
                self.functions[node.name] = node
            elif isinstance(node, ast.ClassDef):
                self.classes[node.name] = node
            elif isinstance(node, ast.Assign):
                for target in node.targets:
                    for name_ in target_names(target):
                        self.globals.add(name_)
            elif isinstance(node, ast.AnnAssign):
                for name_ in target_names(node.target):
                    self.globals.add(name_)
            elif isinstance(node, ast.For):
                for name_ in target_names(node.target):
                    self.globals.add(name_)
        self.collect_imports(tree.body)

    def collect_imports(self, body):
        for node in body:
            if isinstance(node, ast.Import):
                for alias in node.names:
                    local = alias.asname or alias.name.split(".")[0]
                    if alias.name in STDLIB_MODULES:
                        self.imports[local] = ("module_value",
                                               alias.name)
            elif isinstance(node, ast.ImportFrom):
                self.collect_from(node)

    def collect_from(self, node):
        module = node.module or ""
        for alias in node.names:
            local = alias.asname or alias.name
            if module in ("typing", "collections.abc", "dataclasses"):
                continue
            if module == "" and alias.name == "ast_nodes":
                self.imports[local] = ("module_value", "ast_nodes")
                continue
            if module == "datetime" and alias.name == "datetime":
                self.imports[local] = 'py_type_value("datetime")'
                continue
            if module == "zoneinfo":
                self.imports[local] = (
                    f'py_module_attr_lit("zoneinfo", "{alias.name}")')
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
        # 💡 引数名と、セル（共有変数）で持つローカル名。
        # 💡 入れ子関数・lambda・try節から触られる変数だけを
        # 💡 セルにし、それ以外は通常のRust変数で持つ
        self.params = set()
        self.cells = set()
        # 💡 このスコープ自身のローカル（外側の同名変数と区別する）
        self.own = set()
        # 💡 メソッド直呼び用のクラス文脈（self引数名とメソッド一覧）
        self.class_name = outer.class_name if outer else None
        self.class_methods = outer.class_methods if outer else set()
        self.self_param = outer.self_param if outer else None

    def new_temp(self):
        self.temp += 1
        return f"tmp{self.temp}"

    def is_local(self, name):
        if name in self.locals:
            return True
        if self.outer is not None:
            return self.outer.is_local(name)
        return False

    def is_cell(self, name):
        """ローカル変数がセル持ちかどうか。"""
        if name in self.own:
            return name in self.cells
        if self.outer is not None and self.outer.is_local(name):
            # 💡 外側の変数への代入はnonlocal相当として扱う
            return self.outer.is_cell(name)
        if name in self.locals:
            return name in self.cells
        if self.outer is not None:
            return self.outer.is_cell(name)
        return False

    def visible_locals(self):
        """このスコープから見えるローカル名の集合。"""
        names = set(self.locals)
        if self.outer is not None:
            names |= self.outer.visible_locals()
        return names


def referenced_names(nodes):
    """構文木の中で参照・代入される名前と裸raiseの有無。

    入れ子関数・lambdaの中も含める（キャプチャの伝播のため）。
    戻り値は (名前の集合, 裸raiseがあるか)。
    """
    names = set()
    bare_raise = False
    stack = list(nodes)
    while stack:
        node = stack.pop()
        if isinstance(node, ast.Name):
            names.add(node.id)
        elif isinstance(node, ast.FunctionDef):
            names.add(node.name)
        elif isinstance(node, ast.ExceptHandler) and node.name:
            names.add(node.name)
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            for alias in node.names:
                names.add(alias.asname or alias.name.split(".")[0])
        elif isinstance(node, ast.Raise) and node.exc is None:
            bare_raise = True
        stack.extend(ast.iter_child_nodes(node))
    return names, bare_raise


def cell_names(body, locals_):
    """セルで持つ必要があるローカル名の集合。

    入れ子関数・lambda・try節（flowクロージャ）の中から
    参照・代入される変数は、外側と共有するためセルにする。
    それ以外は通常のRust変数で持ち、割り当てを避ける。
    """
    names = set()
    stack = list(body)
    while stack:
        node = stack.pop()
        if isinstance(node, (ast.FunctionDef, ast.Lambda, ast.Try)):
            referenced, _ = referenced_names([node])
            names |= referenced
        if isinstance(node, ast.ExceptHandler) and node.name:
            names.add(node.name)
        stack.extend(ast.iter_child_nodes(node))
    return names & locals_


def param_names(args):
    """引数名の一覧（位置・キーワード専用・可変長）。"""
    names = [arg.arg for arg in
             args.posonlyargs + args.args + args.kwonlyargs]
    if args.vararg:
        names.append(args.vararg.arg)
    if args.kwarg:
        names.append(args.kwarg.arg)
    return names


def is_pure_literal(node):
    """副作用のないリテラル式か（既定値の遅延評価用）。"""
    if isinstance(node, ast.Constant):
        return True
    if isinstance(node, (ast.List, ast.Tuple, ast.Set)):
        return all(is_pure_literal(elt) for elt in node.elts)
    if isinstance(node, ast.Dict):
        return all(key is not None and is_pure_literal(key)
                   and is_pure_literal(value)
                   for key, value in zip(node.keys, node.values))
    if isinstance(node, ast.UnaryOp) and \
            isinstance(node.op, (ast.USub, ast.UAdd)):
        return is_pure_literal(node.operand)
    return False


def declared_globals(body):
    """関数本体の直下で宣言された global 名。"""
    names = set()
    for node in body:
        if isinstance(node, ast.Global):
            names.update(node.names)
    return names


def always_flow(body, in_try):
    """文の並びが必ず return/raise/break/continue で抜けるか。"""
    for node in body:
        if isinstance(node, (ast.Return, ast.Raise)):
            return True
        if in_try and isinstance(node, (ast.Break, ast.Continue)):
            return True
        if isinstance(node, ast.If) and node.orelse and \
                always_flow(node.body, in_try) and \
                always_flow(node.orelse, in_try):
            return True
        # 💡 Try は flow 伝播の形のため末尾到達扱いにする
    return False


class Generator:
    def __init__(self, modules):
        self.modules = modules  # 💡 名前 -> ModuleInfo
        self.warnings = []

    # 📌 名前解決
    def global_read(self, module_name, name):
        return (f"{global_name(module_name, name)}"
                f".with(|c| c.borrow().clone())")

    def resolve_value(self, scope, name, node):
        """名前をRust式にする。"""
        if scope is not None and name in scope.globals_declared:
            return self.global_read(scope.module.name, name)
        if scope is not None and scope.is_local(name):
            return self.local_read(scope, name)
        module = scope.module if scope else None
        if module is not None:
            if name in module.functions:
                return (f'py_func("{name}", '
                        f'fn_{module.name}_{name})')
            if name in module.classes:
                return f'py_class_value("{name}")'
            if name in module.globals:
                return self.global_read(module.name, name)
            if name in module.imports:
                return self.import_value(module.imports[name], name)
        if name in TYPE_NAMES:
            return f'py_type_value("{name}")'
        if name in BUILTINS:
            return f'py_builtin_value("{name}")'
        self.warnings.append(
            f"{module.name if module else '?'}:{node.lineno} "
            f"未解決の名前 {name}")
        return f'py_builtin_value("{name}")'

    def import_value(self, entry, local):
        if isinstance(entry, str):
            return entry
        if entry[0] == "module_value":
            return f'py_module_value("{entry[1]}")'
        _, module_name, name = entry
        target = self.modules.get(module_name)
        if target is None:
            self.warnings.append(f"未対応モジュール {module_name}.{name}")
            return "py_nil()"
        if name in target.functions:
            return (f'py_func("{name}", '
                    f'fn_{module_name}_{name})')
        if name in target.classes:
            return f'py_class_value("{name}")'
        return self.global_read(module_name, name)

    def direct_call_target(self, scope, func):
        """直接呼べるRust関数名を返す（無ければ None）。"""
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
        if isinstance(entry, tuple) and entry[0] == "module":
            _, module_name, orig = entry
            target = self.modules.get(module_name)
            if target is not None and orig in target.functions:
                return f"fn_{module_name}_{orig}"
        return None

    def local_read(self, scope, name):
        """ローカル変数の読み取り式（セルか通常変数かで分ける）。"""
        if scope.is_cell(name):
            return f"v_{name}.get()"
        return f"v_{name}.clone()"

    def self_method_target(self, scope, func):
        """self.メソッド() の直接呼び出し先（無ければ None）。"""
        if scope is None or scope.self_param is None:
            return None
        if not isinstance(func, ast.Attribute):
            return None
        if not isinstance(func.value, ast.Name):
            return None
        if func.value.id != scope.self_param:
            return None
        if func.attr not in scope.class_methods:
            return None
        return (f"fn_{scope.module.name}_{scope.class_name}_"
                f"{func.attr}")

    def construct_target(self, scope, func):
        """クラス生成の直接形で使うクラス名（無ければ None）。"""
        if isinstance(func, ast.Attribute):
            if self.module_name_of(scope, func.value) == "ast_nodes":
                return func.attr
            return None
        if not isinstance(func, ast.Name):
            return None
        name = func.id
        if scope is not None and scope.is_local(name):
            return None
        module = scope.module if scope else None
        if module is None:
            return None
        if name in module.classes:
            return name
        entry = module.imports.get(name)
        if isinstance(entry, tuple) and entry[0] == "module":
            _, module_name, orig = entry
            target = self.modules.get(module_name)
            if target is not None and orig in target.classes:
                return orig
        return None

    def capture_names(self, scope, nodes, exclude=()):
        """クロージャへ clone して渡す外側ローカル名。"""
        names, bare_raise = referenced_names(nodes)
        if bare_raise:
            names.add("_exc")
        visible = scope.visible_locals() if scope else set()
        skip = set(exclude)
        if scope is not None:
            skip |= scope.globals_declared
        return sorted((names & visible) - skip)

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
            return "py_nil()"
        if value is True:
            return "py_bool(true)"
        if value is False:
            return "py_bool(false)"
        if isinstance(value, int):
            return f"py_int({value})"
        if isinstance(value, float):
            return f"py_float({value!r})"
        if isinstance(value, str):
            return f"py_str_lit({rust_string(value)})"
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
        if isinstance(entry, tuple) and entry[0] == "module_value":
            return entry[1]
        return None

    def expr_Attribute(self, scope, node):
        module_name = self.module_name_of(scope, node.value)
        if module_name is not None:
            return (f'py_module_attr_lit("{module_name}", '
                    f'"{node.attr}")')
        return (f'py_get_attr({self.expr(scope, node.value)}, '
                f'"{node.attr}")')

    def call_args(self, scope, node):
        pos = []
        for arg in node.args:
            if isinstance(arg, ast.Starred):
                pos.append(f"py_star({self.expr(scope, arg.value)})")
            else:
                pos.append(self.expr(scope, arg))
        kw_pairs = []
        kw_extra = []
        for keyword in node.keywords:
            if keyword.arg is None:
                kw_extra.append(self.expr(scope, keyword.value))
            else:
                kw_pairs.append(
                    f"({rust_string(keyword.arg)}, "
                    f"{self.expr(scope, keyword.value)})")
        if kw_pairs:
            kw = f"py_kw_pairs(&[{', '.join(kw_pairs)}])"
        else:
            kw = "py_nil()"
        for extra in kw_extra:
            kw = f"py_merge_kw({kw}, {extra})"
        return f"&[{', '.join(pos)}], &{kw}"

    def expr_Call(self, scope, node):
        fast = self.fast_call(scope, node)
        if fast is not None:
            return fast
        args = self.call_args(scope, node)
        # 💡 self.メソッド() は属性取得を経由せず直接呼ぶ
        method = self.self_method_target(scope, node.func)
        if method is not None:
            self_code = self.local_read(scope, scope.self_param)
            return f"{method}({self_code}, {args})"
        # 💡 クラス生成はクラス値を経由せず名前で直接作る
        construct = self.construct_target(scope, node.func)
        if construct is not None:
            return f'py_construct_named("{construct}", {args})'
        direct = self.direct_call_target(scope, node.func)
        if direct is not None:
            return f"{direct}(py_nil(), {args})"
        return f"py_call({self.expr(scope, node.func)}, {args})"

    def fast_call(self, scope, node):
        """メソッド・組み込み呼び出しの直接実行形（無ければ None）。"""
        if node.keywords or any(isinstance(arg, ast.Starred)
                                for arg in node.args):
            return None
        arg_code = [self.expr(scope, arg) for arg in node.args]
        if isinstance(node.func, ast.Attribute):
            attr = node.func.attr
            if self.module_name_of(scope, node.func.value) is not None:
                return None
            # 💡 selfのメソッドは直接呼び出しへ回す
            if self.self_method_target(scope, node.func) is not None:
                return None
            recv = self.expr(scope, node.func.value)
            # 💡 既定値リテラルは必要なときだけ作る
            if attr in ("get", "setdefault") and len(arg_code) == 2 \
                    and is_pure_literal(node.args[1]) \
                    and not isinstance(node.args[1], ast.Constant):
                helper = ("py_dict_get_or" if attr == "get"
                          else "py_set_default_or")
                return (f"{helper}({recv}, {arg_code[0]}, "
                        f"|| {arg_code[1]})")
            if attr == "pop" and len(arg_code) == 2 \
                    and is_pure_literal(node.args[1]) \
                    and not isinstance(node.args[1], ast.Constant):
                return (f"py_pop_or({recv}, {arg_code[0]}, "
                        f"|| {arg_code[1]})")
            if attr in STRIP_MODES and len(arg_code) <= 1:
                chars = arg_code[0] if arg_code else "py_nil()"
                return (f"py_strip({recv}, {chars}, "
                        f"{STRIP_MODES[attr]})")
            if attr in STR_PRED_KINDS and not arg_code:
                return (f"py_str_pred({recv}, "
                        f"{STR_PRED_KINDS[attr]})")
            if attr in FIND_METHODS and len(arg_code) == 1:
                return f'py_find({recv}, {arg_code[0]}, "{attr}")'
            if attr in ("split", "rsplit") and len(arg_code) <= 2:
                filled = arg_code + ["py_nil()"] * (2 - len(arg_code))
                return (f'py_split({recv}, {filled[0]}, {filled[1]}, '
                        f'"{attr}")')
            if attr == "pop" and len(arg_code) <= 2:
                filled = arg_code + ["py_nil()"] * (2 - len(arg_code))
                return (f"py_pop({recv}, {len(arg_code)}, "
                        f"{filled[0]}, {filled[1]})")
            helper = METHOD_HELPERS.get(attr)
            if helper is not None:
                low, high, rust_name, fill = helper
                if low <= len(arg_code) <= high:
                    filled = arg_code + fill[:high - len(arg_code)]
                    return (f"{rust_name}({', '.join([recv] + filled)})")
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
            return f"py_len({arg_code[0]})"
        if name == "str" and len(arg_code) <= 1:
            return (f"py_to_str_value({arg_code[0]})"
                    if arg_code else 'py_str_lit("")')
        if name == "repr" and len(arg_code) == 1:
            return f"py_string(py_repr({arg_code[0]}))"
        if name == "bool" and len(arg_code) <= 1:
            return (f"py_bool(py_truthy(&{arg_code[0]}))"
                    if arg_code else "py_bool(false)")
        if name == "isinstance" and len(arg_code) == 2:
            type_names = self.isinstance_type_names(scope, node.args[1])
            if type_names is not None:
                listed = ", ".join(rust_string(t) for t in type_names)
                return (f"py_bool(py_is_instance_named("
                        f"{arg_code[0]}, &[{listed}]))")
            return (f"py_bool(py_is_instance({arg_code[0]}, "
                    f"{arg_code[1]}))")
        if name == "hasattr" and len(arg_code) == 2:
            attr = self.constant_str(node.args[1])
            if attr is not None:
                return (f"py_bool(py_has_attr(&{arg_code[0]}, "
                        f"{rust_string(attr)}))")
            return f"py_has_attr_call({arg_code[0]}, {arg_code[1]})"
        if name == "getattr" and 2 <= len(arg_code) <= 3:
            attr = self.constant_str(node.args[1])
            if attr is not None and len(arg_code) == 2:
                return (f"py_get_attr({arg_code[0]}, "
                        f"{rust_string(attr)})")
            if attr is not None and is_pure_literal(node.args[2]):
                return (f"py_get_attr_or({arg_code[0]}, "
                        f"{rust_string(attr)}, || {arg_code[2]})")
            if len(arg_code) == 3:
                return (f"py_get_attr_call({arg_code[0]}, "
                        f"{arg_code[1]}, {arg_code[2]}, true)")
            return (f"py_get_attr_call({arg_code[0]}, {arg_code[1]}, "
                    f"py_nil(), false)")
        if name == "setattr" and len(arg_code) == 3:
            attr = self.constant_str(node.args[1])
            if attr is not None:
                return (f"{{ py_set_attr({arg_code[0]}, "
                        f"{rust_string(attr)}, {arg_code[2]}); "
                        f"py_nil() }}")
            return (f"py_set_attr_call({arg_code[0]}, {arg_code[1]}, "
                    f"{arg_code[2]})")
        if name == "type" and len(arg_code) == 1:
            return f"py_type_call({arg_code[0]})"
        if name == "id" and len(arg_code) == 1:
            return f"py_id({arg_code[0]})"
        if name in BUILTINS or name in TYPE_NAMES:
            args = self.call_args(scope, node)
            return f'py_builtin("{name}", {args})'
        return None

    def constant_str(self, node):
        """文字列定数ならその値（無ければ None）。"""
        if isinstance(node, ast.Constant) and \
                isinstance(node.value, str):
            return node.value
        return None

    def isinstance_type_names(self, scope, node):
        """isinstanceの型指定を型名一覧にする（無ければ None）。"""
        if isinstance(node, ast.Tuple):
            names = []
            for elt in node.elts:
                single = self.isinstance_type_names(scope, elt)
                if single is None:
                    return None
                names.extend(single)
            return names
        if isinstance(node, ast.Attribute):
            if self.module_name_of(scope, node.value) == "ast_nodes":
                return [node.attr]
            return None
        if not isinstance(node, ast.Name):
            return None
        name = node.id
        if scope is not None and scope.is_local(name):
            return None
        if name in TYPE_NAMES:
            return [name]
        module = scope.module if scope else None
        if module is None:
            return None
        if name in module.classes:
            return [name]
        entry = module.imports.get(name)
        if isinstance(entry, tuple) and entry[0] == "module":
            _, module_name, orig = entry
            target = self.modules.get(module_name)
            if target is not None and orig in target.classes:
                return [orig]
        return None

    def expr_BinOp(self, scope, node):
        op = {ast.Add: 0, ast.Sub: 1, ast.Mult: 2,
              ast.Div: 3, ast.FloorDiv: 4, ast.Mod: 5,
              ast.Pow: 6, ast.BitAnd: 7, ast.BitOr: 8,
              ast.BitXor: 9, ast.LShift: 10,
              ast.RShift: 11}[type(node.op)]
        return (f'py_bin_op({op}, {self.expr(scope, node.left)}, '
                f'{self.expr(scope, node.right)})')

    def expr_UnaryOp(self, scope, node):
        op = {ast.Not: 0, ast.USub: 1, ast.UAdd: 2,
              ast.Invert: 3}[type(node.op)]
        return (f'py_unary_op({op}, '
                f'{self.expr(scope, node.operand)})')

    def expr_BoolOp(self, scope, node):
        # 💡 短絡評価を保つためブロック式の入れ子にする
        def build(index):
            value = self.expr(scope, node.values[index])
            if index == len(node.values) - 1:
                return value
            temp = scope.new_temp()
            cond = f"!py_truthy(&{temp})" \
                if isinstance(node.op, ast.And) \
                else f"py_truthy(&{temp})"
            return (f"{{ let {temp} = {value}; "
                    f"if {cond} {{ {temp} }} else "
                    f"{{ {build(index + 1)} }} }}")

        return build(0)

    def compare_one(self, op, left_code, right_code):
        if isinstance(op, ast.Eq):
            return f"py_eq({left_code}, {right_code})"
        if isinstance(op, ast.NotEq):
            return f"!py_eq({left_code}, {right_code})"
        if isinstance(op, ast.Is):
            return f"py_is({left_code}, {right_code})"
        if isinstance(op, ast.IsNot):
            return f"!py_is({left_code}, {right_code})"
        if isinstance(op, ast.In):
            return f"py_in({left_code}, {right_code})"
        if isinstance(op, ast.NotIn):
            return f"!py_in({left_code}, {right_code})"
        symbol = {ast.Lt: "< 0", ast.LtE: "<= 0",
                  ast.Gt: "> 0", ast.GtE: ">= 0"}[type(op)]
        return f"py_compare({left_code}, {right_code}) {symbol}"

    def expr_Compare(self, scope, node):
        # 💡 定数の並びへの所属判定は集合を作らず比べる
        if len(node.ops) == 1 and isinstance(
                node.ops[0], (ast.In, ast.NotIn)):
            literal = self.in_literal_code(scope, node)
            if literal is not None:
                return literal
        # 💡 比較結果は値として使うため PyValue に包む
        if len(node.ops) == 1:
            return "py_bool(" + self.compare_one(
                node.ops[0], self.expr(scope, node.left),
                self.expr(scope, node.comparators[0])) + ")"
        # 💡 連鎖比較は中間の値を1回だけ評価する
        temps = []
        lines = []
        for operand in [node.left] + list(node.comparators):
            temp = scope.new_temp()
            temps.append(temp)
            lines.append(f"let {temp} = {self.expr(scope, operand)};")
        parts = []
        for index, op in enumerate(node.ops):
            parts.append(self.compare_one(
                op, f"{temps[index]}.clone()",
                f"{temps[index + 1]}.clone()"))
        lines.append(" && ".join(parts))
        return "py_bool({ " + " ".join(lines) + " })"

    def in_literal_code(self, scope, node):
        """x in {定数,...} の構築なし判定（無ければ None）。"""
        right = node.comparators[0]
        if not isinstance(right, (ast.Set, ast.Tuple, ast.List)):
            return None
        if not right.elts:
            return None
        values = []
        for elt in right.elts:
            if not isinstance(elt, ast.Constant):
                return None
            values.append(elt.value)
        left = self.expr(scope, node.left)
        negate = "!" if isinstance(node.ops[0], ast.NotIn) else ""
        if all(isinstance(v, str) for v in values):
            listed = ", ".join(rust_string(v) for v in values)
            return f"py_bool({negate}py_in_strs({left}, &[{listed}]))"
        if all(isinstance(v, int) and not isinstance(v, bool)
               for v in values):
            listed = ", ".join(str(v) for v in values)
            return f"py_bool({negate}py_in_ints({left}, &[{listed}]))"
        return None

    def expr_IfExp(self, scope, node):
        return (f"{{ if py_truthy(&{self.expr(scope, node.test)}) "
                f"{{ {self.expr(scope, node.body)} }} else "
                f"{{ {self.expr(scope, node.orelse)} }} }}")

    def expr_JoinedStr(self, scope, node):
        # 💡 部品ごとにStringを作らず1本へ直接書き込む
        if not node.values:
            return 'py_str_lit("")'
        if len(node.values) == 1:
            only = node.values[0]
            if isinstance(only, ast.Constant):
                return f"py_str_lit({rust_string(only.value)})"
            if isinstance(only, ast.FormattedValue) and \
                    only.conversion == -1 and only.format_spec is None:
                return f"py_to_str_value({self.expr(scope, only.value)})"
        temp = scope.new_temp()
        lines = ["{", f"let mut {temp} = String::new();"]
        for value in node.values:
            if isinstance(value, ast.Constant):
                if value.value:
                    lines.append(
                        f"{temp}.push_str({rust_string(value.value)});")
            elif isinstance(value, ast.FormattedValue):
                inner = self.expr(scope, value.value)
                if value.conversion == ord("r"):
                    lines.append(f"{temp}.push_str(&py_repr({inner}));")
                elif value.format_spec is not None:
                    spec = "".join(
                        part.value for part in value.format_spec.values
                        if isinstance(part, ast.Constant))
                    lines.append(
                        f"{temp}.push_str(&py_format_spec("
                        f"{inner}, {rust_string(spec)}));")
                else:
                    lines.append(
                        f"py_push_str_of(&mut {temp}, &{inner});")
        lines.append(f"py_string({temp})")
        lines.append("}")
        return "\n".join(lines)

    def display_items(self, scope, elts):
        items = []
        for elt in elts:
            if isinstance(elt, ast.Starred):
                items.append(f"py_star({self.expr(scope, elt.value)})")
            else:
                items.append(self.expr(scope, elt))
        return ", ".join(items)

    def expr_List(self, scope, node):
        return (f"py_list_of(vec!["
                f"{self.display_items(scope, node.elts)}])")

    def expr_Tuple(self, scope, node):
        return (f"py_tuple_of(vec!["
                f"{self.display_items(scope, node.elts)}])")

    def expr_Set(self, scope, node):
        return (f"py_set_of(vec!["
                f"{self.display_items(scope, node.elts)}])")

    def expr_Dict(self, scope, node):
        pairs = []
        for key, value in zip(node.keys, node.values):
            if key is None:
                pairs.append(f"py_star({self.expr(scope, value)})")
            else:
                pairs.append(self.expr(scope, key))
                pairs.append(self.expr(scope, value))
        return f"py_dict_of(vec![{', '.join(pairs)}])"

    def expr_Subscript(self, scope, node):
        container = self.expr(scope, node.value)
        if isinstance(node.slice, ast.Slice):
            sl = node.slice
            lo = self.expr(scope, sl.lower) if sl.lower else "py_nil()"
            hi = self.expr(scope, sl.upper) if sl.upper else "py_nil()"
            step = self.expr(scope, sl.step) if sl.step else "py_nil()"
            return f"py_slice({container}, {lo}, {hi}, {step})"
        return (f"py_index({container}, "
                f"{self.expr(scope, node.slice)})")

    def comprehension(self, scope, node, kind):
        inner = Scope(scope.module, outer=scope)
        inner.loop_depth = scope.loop_depth
        inner.in_try = scope.in_try
        for gen in node.generators:
            for name in target_names(gen.target):
                inner.locals.add(name)
                inner.cells.add(name)
                inner.own.add(name)
        if inner.self_param in inner.locals:
            inner.self_param = None
            inner.class_name = None
            inner.class_methods = set()
        out = f"{inner.new_temp()}_out"
        first_temp = inner.new_temp()
        # 💡 外側の反復対象は1回だけ評価し、容量の目安にも使う
        lines = ["{",
                 f"let {first_temp} = "
                 f"{self.expr(scope, node.generators[0].iter)};",
                 f"let mut {out}: Vec<PyValue> = "
                 f"Vec::with_capacity(py_len_hint(&{first_temp})"
                 f"{' * 2' if kind == 'dict' else ''});"]
        for name in sorted(inner.locals):
            lines.append(f"let v_{name} = PyCell::new(py_nil());")
        indent = ""

        def emit_generators(index):
            nonlocal indent
            if index == len(node.generators):
                if kind == "dict":
                    lines.append(
                        f"{indent}{out}.push("
                        f"{self.expr(inner, node.key)});")
                    lines.append(
                        f"{indent}{out}.push("
                        f"{self.expr(inner, node.value)});")
                else:
                    lines.append(
                        f"{indent}{out}.push("
                        f"{self.expr(inner, node.elt)});")
                return
            gen = node.generators[index]
            temp = inner.new_temp()
            if index == 0:
                lines.append(
                    f"{indent}for {temp} in "
                    f"py_iter_of(&{first_temp}) {{")
            else:
                lines.append(
                    f"{indent}for {temp} in "
                    f"py_iter_of(&{self.expr(inner, gen.iter)}) {{")
            indent += "\t"
            lines.extend(self.assign_target(
                inner, gen.target, temp, indent))
            for cond in gen.ifs:
                lines.append(
                    f"{indent}if !py_truthy("
                    f"&{self.expr(inner, cond)}) {{ continue; }}")
            emit_generators(index + 1)
            indent = indent[:-1]
            lines.append(f"{indent}}}")

        emit_generators(0)
        maker = {"dict": "py_dict_of", "set": "py_set_of"}.get(
            kind, "py_list_of")
        lines.append(f"{maker}({out})")
        lines.append("}")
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

    def closure_expr(self, scope, name, args, body_lines, captures):
        """入れ子関数・lambda の py_func_closure 式。"""
        lines = ["{"]
        for capture in captures:
            lines.append(f"let v_{capture} = v_{capture}.clone();")
        lines.append(
            f'py_func_closure("{name}", Rc::new(move |self_: PyValue, '
            f'pos: &[PyValue], kw: &PyValue| -> PyValue {{')
        lines.extend(body_lines)
        lines.append("}))")
        lines.append("}")
        return "\n".join(lines)

    def expr_Lambda(self, scope, node):
        inner = Scope(scope.module, outer=scope)
        params = param_names(node.args)
        for name in params:
            inner.locals.add(name)
        inner.params = set(params)
        inner.own = set(params)
        inner.cells = cell_names([ast.Expr(value=node.body)],
                                 inner.locals)
        if inner.self_param in inner.params:
            inner.self_param = None
            inner.class_name = None
            inner.class_methods = set()
        captures = self.capture_names(
            scope, [node.body] + list(node.args.defaults) +
            [d for d in node.args.kw_defaults if d],
            exclude=params)
        body = self.bind_params(inner, node.args)
        body.append(self.expr(inner, node.body))
        return self.closure_expr(scope, "<lambda>", node.args, body,
                                 captures)

    def expr_Starred(self, scope, node):
        return f"py_star({self.expr(scope, node.value)})"

    # 📌 代入先
    def name_write(self, scope, name, value_code, indent):
        if scope is not None and name not in scope.globals_declared \
                and scope.is_local(name):
            if scope.is_cell(name):
                return [f"{indent}v_{name}.set({value_code});"]
            return [f"{indent}v_{name} = {value_code};"]
        module = scope.module
        module.globals.add(name)
        return [f"{indent}{global_name(module.name, name)}"
                f".with(|c| *c.borrow_mut() = {value_code});"]

    def assign_target(self, scope, target, value_code, indent):
        lines = []
        if isinstance(target, ast.Name):
            lines.extend(self.name_write(scope, target.id,
                                         value_code, indent))
        elif isinstance(target, ast.Attribute):
            lines.append(
                f"{indent}let _ = py_set_attr("
                f"{self.expr(scope, target.value)}, "
                f'"{target.attr}", {value_code});')
        elif isinstance(target, ast.Subscript):
            if isinstance(target.slice, ast.Slice):
                raise ValueError("スライス代入は未対応")
            lines.append(
                f"{indent}let _ = py_set_index("
                f"{self.expr(scope, target.value)}, "
                f"{self.expr(scope, target.slice)}, {value_code});")
        elif isinstance(target, (ast.Tuple, ast.List)):
            temp = scope.new_temp()
            starred = [i for i, elt in enumerate(target.elts)
                       if isinstance(elt, ast.Starred)]
            if starred:
                at = starred[0]
                lines.append(
                    f"{indent}let {temp} = py_iter(&{value_code});")
                for i, elt in enumerate(target.elts):
                    if isinstance(elt, ast.Starred):
                        tail = len(target.elts) - i - 1
                        end = f"{temp}.len() - {tail}" if tail else \
                            f"{temp}.len()"
                        lines.extend(self.assign_target(
                            scope, elt.value,
                            f"py_list_of({temp}[{i}..{end}].to_vec())",
                            indent))
                    elif i < at:
                        lines.extend(self.assign_target(
                            scope, elt, f"{temp}[{i}].clone()",
                            indent))
                    else:
                        back = len(target.elts) - i
                        lines.extend(self.assign_target(
                            scope, elt,
                            f"{temp}[{temp}.len() - {back}].clone()",
                            indent))
            else:
                lines.append(
                    f"{indent}let {temp} = py_unpack({value_code}, "
                    f"{len(target.elts)});")
                for i, elt in enumerate(target.elts):
                    lines.extend(self.assign_target(
                        scope, elt, f"{temp}[{i}].clone()", indent))
        elif isinstance(target, ast.Starred):
            lines.extend(self.assign_target(
                scope, target.value, value_code, indent))
        else:
            raise ValueError(f"未対応の代入先 {type(target).__name__}")
        return lines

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
        return [f"{indent}let _ = {self.expr(scope, node.value)};"]

    def stmt_Assign(self, scope, node, indent):
        value = self.expr(scope, node.value)
        if len(node.targets) == 1:
            return self.assign_target(scope, node.targets[0], value,
                                      indent)
        temp = scope.new_temp()
        lines = [f"{indent}let {temp} = {value};"]
        for target in node.targets:
            lines.extend(self.assign_target(
                scope, target, f"{temp}.clone()", indent))
        return lines

    def stmt_AnnAssign(self, scope, node, indent):
        if node.value is None:
            return []
        return self.assign_target(scope, node.target,
                                  self.expr(scope, node.value), indent)

    def stmt_AugAssign(self, scope, node, indent):
        op = {ast.Add: 0, ast.Sub: 1, ast.Mult: 2,
              ast.Div: 3, ast.FloorDiv: 4, ast.Mod: 5,
              ast.Pow: 6, ast.BitAnd: 7, ast.BitOr: 8,
              ast.BitXor: 9, ast.LShift: 10,
              ast.RShift: 11}[type(node.op)]
        value = self.expr(scope, node.value)
        target = node.target
        if isinstance(target, ast.Name):
            name = target.id
            if name not in scope.globals_declared and \
                    scope.is_local(name):
                read = self.local_read(scope, name)
                if scope.is_cell(name):
                    return [f'{indent}v_{name}.set(py_aug_op({op}, '
                            f'{read}, {value}));']
                return [f'{indent}v_{name} = py_aug_op({op}, '
                        f'{read}, {value});']
            module = scope.module
            module.globals.add(name)
            temp = scope.new_temp()
            return [
                f"{indent}let {temp} = "
                f"{self.global_read(module.name, name)};",
                f"{indent}{global_name(module.name, name)}"
                f'.with(|c| *c.borrow_mut() = py_aug_op({op}, '
                f"{temp}, {value}));",
            ]
        if isinstance(target, ast.Attribute):
            obj = self.expr(scope, target.value)
            temp = scope.new_temp()
            return [
                f"{indent}let {temp} = {obj};",
                f'{indent}let _ = py_set_attr({temp}.clone(), '
                f'"{target.attr}", py_aug_op({op}, '
                f'py_get_attr({temp}, "{target.attr}"), {value}));',
            ]
        if isinstance(target, ast.Subscript):
            if isinstance(target.slice, ast.Slice):
                raise ValueError("スライス複合代入は未対応")
            container = self.expr(scope, target.value)
            index = self.expr(scope, target.slice)
            temp = scope.new_temp()
            itemp = scope.new_temp()
            return [
                f"{indent}let {temp} = {container};",
                f"{indent}let {itemp} = {index};",
                f'{indent}let _ = py_set_index({temp}.clone(), '
                f'{itemp}.clone(), py_aug_op({op}, '
                f'py_index({temp}, {itemp}), {value}));',
            ]
        raise ValueError("未対応の複合代入先")

    def stmt_Return(self, scope, node, indent):
        value = self.expr(scope, node.value) if node.value \
            else "py_nil()"
        if scope.in_try:
            return [f'{indent}return ("return".to_string(), {value});']
        return [f"{indent}return {value};"]

    def stmt_If(self, scope, node, indent):
        lines = [f"{indent}if py_truthy(&{self.expr(scope, node.test)}) {{"]
        lines.extend(self.stmts(scope, node.body, indent + "\t"))
        if node.orelse:
            lines.append(f"{indent}}} else {{")
            lines.extend(self.stmts(scope, node.orelse, indent + "\t"))
        lines.append(f"{indent}}}")
        return lines

    def stmt_While(self, scope, node, indent):
        lines = [f"{indent}while py_truthy("
                 f"&{self.expr(scope, node.test)}) {{"]
        scope.loop_depth += 1
        lines.extend(self.stmts(scope, node.body, indent + "\t"))
        scope.loop_depth -= 1
        lines.append(f"{indent}}}")
        if node.orelse:
            lines.extend(self.stmts(scope, node.orelse, indent))
        return lines

    def stmt_For(self, scope, node, indent):
        temp = scope.new_temp()
        lines = [f"{indent}for {temp} in "
                 f"py_iter_of(&{self.expr(scope, node.iter)}) {{"]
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
            return [f'{indent}return ("break".to_string(), py_nil());']
        return [f"{indent}break;"]

    def stmt_Continue(self, scope, node, indent):
        if scope.in_try and scope.loop_depth == 0:
            return [f'{indent}return ("continue".to_string(), '
                    f'py_nil());']
        return [f"{indent}continue;"]

    def stmt_Raise(self, scope, node, indent):
        if node.exc is None:
            # 💡 PyValue は Send でないため基盤の py_throw で運ぶ
            return [f"{indent}py_throw(v__exc.get());"]
        if scope.in_try:
            return [f'{indent}return ("".to_string(), '
                    f'py_raise_value({self.expr(scope, node.exc)}));']
        return [f"{indent}return "
                f"py_raise_value({self.expr(scope, node.exc)});"]

    def stmt_Assert(self, scope, node, indent):
        message = self.expr(scope, node.msg) if node.msg \
            else 'py_str_lit("")'
        return [f"{indent}if !py_truthy("
                f"&{self.expr(scope, node.test)}) {{",
                f"{indent}\tpy_throw(py_exc("
                f'"AssertionError", vec![{message}]));',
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
                    lo = self.expr(scope, sl.lower) if sl.lower \
                        else "py_nil()"
                    hi = self.expr(scope, sl.upper) if sl.upper \
                        else "py_nil()"
                    step = self.expr(scope, sl.step) if sl.step \
                        else "py_nil()"
                    lines.append(
                        f"{indent}let _ = py_del_slice("
                        f"{self.expr(scope, target.value)}, "
                        f"{lo}, {hi}, {step});")
                else:
                    lines.append(
                        f"{indent}let _ = py_del_index("
                        f"{self.expr(scope, target.value)}, "
                        f"{self.expr(scope, target.slice)});")
            elif isinstance(target, ast.Attribute):
                lines.append(
                    f"{indent}let _ = py_set_attr("
                    f"{self.expr(scope, target.value)}, "
                    f'"{target.attr}", py_nil());')
            else:
                lines.extend(self.name_write(scope, target.id,
                                             "py_nil()", indent))
        return lines

    def stmt_Import(self, scope, node, indent):
        lines = []
        for alias in node.names:
            local = alias.asname or alias.name.split(".")[0]
            if alias.name in STDLIB_MODULES:
                lines.extend(self.name_write(
                    scope, local, f'py_module_value("{alias.name}")',
                    indent))
        return lines

    def stmt_ImportFrom(self, scope, node, indent):
        module = node.module or ""
        lines = []
        for alias in node.names:
            local = alias.asname or alias.name
            if module in ("typing", "collections.abc", "dataclasses"):
                continue
            if module == "datetime" and alias.name == "datetime":
                value = 'py_type_value("datetime")'
            elif module == "zoneinfo":
                value = f'py_module_attr_lit("zoneinfo", "{alias.name}")'
            elif (module, alias.name) in STUB_IMPORTS:
                value = STUB_IMPORTS[(module, alias.name)]
            elif module == "":
                value = f'py_module_value("{alias.name}")'
            else:
                value = self.import_value(
                    ("module", module, alias.name), local)
            lines.extend(self.name_write(scope, local, value, indent))
        return lines

    def stmt_FunctionDef(self, scope, node, indent):
        # 💡 入れ子関数。外側のローカルは clone したセルを捕まえる
        inner = Scope(scope.module, outer=scope)
        self.collect_locals(inner, node)
        params = param_names(node.args)
        inner.params = set(params)
        inner.own = set(params)
        inner.cells = cell_names(list(node.body), inner.locals)
        if inner.self_param in inner.params:
            inner.self_param = None
            inner.class_name = None
            inner.class_methods = set()
        captures = self.capture_names(
            scope, list(node.body) + list(node.args.defaults) +
            [d for d in node.args.kw_defaults if d],
            exclude=params + sorted(declared_globals(node.body)))
        body = self.function_body(inner, node)
        closure = self.closure_expr(scope, node.name, node.args,
                                    body, captures)
        return self.name_write(scope, node.name, closure, indent)

    def flow_closure(self, scope, body, indent, handler=None,
                     finally_=False):
        """try本体・except節・finally用の flow クロージャ。

        戻り値は (clone の前置き行, クロージャ式)。
        handler があれば except節（引数は例外値 v__exc）。
        finally_ のときは Fn() 契約に合わせ、外側でセルを
        clone し直してから内側の flow クロージャを呼ぶ形にする。
        """
        inner = Scope(scope.module, outer=scope)
        inner.locals = set(scope.locals)
        inner.params = set(scope.params)
        inner.cells = set(scope.cells)
        inner.own = set(scope.own)
        inner.globals_declared = set(scope.globals_declared)
        inner.in_try = scope.in_try + 1
        inner.loop_depth = 0
        exclude = []
        if handler is not None:
            inner.locals.add("_exc")
            inner.cells.add("_exc")
            inner.own.add("_exc")
            if handler.name:
                inner.locals.add(handler.name)
                inner.cells.add(handler.name)
                if not scope.is_local(handler.name):
                    inner.own.add(handler.name)
                if handler.name == inner.self_param:
                    inner.self_param = None
                    inner.class_name = None
                    inner.class_methods = set()
            exclude.append("_exc")
        captures = self.capture_names(scope, list(body),
                                      exclude=exclude)
        prelude = []
        renames = []
        clone_vars = []
        for name in captures:
            clone_var = f"{scope.new_temp()}_v_{name}"
            clone_vars.append(clone_var)
            prelude.append(
                f"{indent}let {clone_var} = v_{name}.clone();")
            renames.append(f"\tlet v_{name} = {clone_var};")
        inner.temp = scope.temp
        lines = []
        if finally_:
            # 💡 Fn は複数回呼ばれうるため clone は外側で行う
            lines.append("move || {")
            for name, clone_var in zip(captures, clone_vars):
                lines.append(f"\tlet v_{name} = {clone_var}.clone();")
            lines.append("\tlet _ = (move || -> (String, PyValue) {")
        if handler is not None:
            lines.append(
                "move |v__exc: PyValue| -> (String, PyValue) {")
            # 💡 Rc<dyn Fn> のため捕まえたセルは clone して使う
            for name, clone_var in zip(captures, clone_vars):
                lines.append(f"\tlet v_{name} = {clone_var}.clone();")
            lines.append("\tlet v__exc = PyCell::new(v__exc);")
            if handler.name and handler.name not in captures and \
                    not scope.is_local(handler.name):
                lines.append(
                    f"\tlet v_{handler.name} = "
                    f"PyCell::new(py_nil());")
            if handler.name:
                if scope.is_local(handler.name):
                    lines.append(
                        f"\tv_{handler.name}.set(v__exc.get());")
                else:
                    lines.append(
                        f"\tv_{handler.name}.set(v__exc.get());")
        elif not finally_:
            lines.append("move || -> (String, PyValue) {")
            lines.extend(renames)
        lines.extend(self.stmts(inner, body, "\t"))
        scope.temp = inner.temp
        if not always_flow(body, in_try=True):
            lines.append('\t("".to_string(), py_nil())')
        lines.append("}")
        if finally_:
            lines.append("\t)();")
            lines.append("}")
        return prelude, "\n".join(lines)

    def stmt_Try(self, scope, node, indent):
        prelude, body_code = self.flow_closure(
            scope, node.body, indent)
        handler_codes = []
        for handler in node.handlers:
            if handler.type is None:
                types = "vec![]"
            elif isinstance(handler.type, ast.Tuple):
                names = [self.type_name(elt)
                         for elt in handler.type.elts]
                types = ("vec![" + ", ".join(
                    f"{rust_string(n)}.to_string()" for n in names)
                    + "]")
            else:
                types = (f'vec!["{self.type_name(handler.type)}"'
                         f".to_string()]")
            handler_prelude, handler_code = self.flow_closure(
                scope, handler.body, indent, handler=handler)
            prelude.extend(handler_prelude)
            handler_codes.append(
                f"PyHandler {{ types: {types}, "
                f"body: Rc::new({handler_code}) }}")
        if node.finalbody:
            # 💡 finally は Fn() 契約のため flow は捨てる
            # 💡 （現行コードの finally に return/break は無い）
            finally_prelude, finally_code = self.flow_closure(
                scope, node.finalbody, indent, finally_=True)
            prelude.extend(finally_prelude)
            finally_expr = f"Some(Rc::new({finally_code}))"
        else:
            finally_expr = "None"
        flow = scope.new_temp()
        value = scope.new_temp()
        lines = list(prelude)
        lines.append(f"{indent}let ({flow}, {value}) = py_try(")
        lines.append(f"{indent}\t{body_code},")
        lines.append(
            f"{indent}\tvec![{', '.join(handler_codes)}],")
        lines.append(f"{indent}\t{finally_expr});")
        if node.orelse:
            # 💡 else節は例外なしのときだけ（対象コードでは未使用）
            lines.extend(self.stmts(scope, node.orelse, indent))
        if scope.in_try:
            lines.append(f'{indent}if {flow} != "" {{ '
                         f'return ({flow}, {value}); }}')
        else:
            lines.append(f'{indent}if {flow} == "return" {{ '
                         f'return {value}; }}')
            if scope.loop_depth > 0:
                lines.append(f'{indent}if {flow} == "break" '
                             f'{{ break; }}')
                lines.append(f'{indent}if {flow} == "continue" '
                             f'{{ continue; }}')
        lines.append(f"{indent}let _ = {value};")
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

    def declare_local(self, scope, name, value_code):
        """ローカル宣言（セルか通常変数かで分ける）。"""
        if scope.is_cell(name):
            return f"let v_{name} = PyCell::new({value_code});"
        return f"let mut v_{name}: PyValue = {value_code};"

    def bind_params(self, scope, args, is_method=False):
        lines = []
        positional = args.posonlyargs + args.args
        defaults = [None] * (len(positional) - len(args.defaults)) + \
            list(args.defaults)
        for index, (arg, default) in enumerate(
                zip(positional, defaults)):
            if is_method and index == 0:
                # 💡 メソッドのselfは呼び出し規約で別に渡る
                lines.append(self.declare_local(scope, arg.arg, "self_"))
                continue
            at = index - 1 if is_method else index
            if default is not None and is_pure_literal(default) and \
                    not isinstance(default, ast.Constant):
                # 💡 リテラル既定値は渡されなかったときだけ作る
                value = (
                    f"if {at} < pos.len() {{ pos[{at}].clone() }} "
                    f"else if let Some(found) = "
                    f'py_kw_get(kw, "{arg.arg}") {{ found }} '
                    f"else {{ {self.expr(scope, default)} }}")
                lines.append(self.declare_local(scope, arg.arg, value))
                continue
            default_code = self.expr(scope, default) if default \
                else "py_missing()"
            lines.append(self.declare_local(
                scope, arg.arg,
                f"py_pos(pos, kw, {at}, \"{arg.arg}\", "
                f"{default_code})"))
        if args.vararg:
            lines.append(self.declare_local(
                scope, args.vararg.arg,
                f"py_varargs(pos, "
                f"{len(positional) - (1 if is_method else 0)})"))
        for arg, default in zip(args.kwonlyargs, args.kw_defaults):
            if default is not None and is_pure_literal(default) and \
                    not isinstance(default, ast.Constant):
                value = (
                    f"if let Some(found) = "
                    f'py_kw_get(kw, "{arg.arg}") {{ found }} '
                    f"else {{ {self.expr(scope, default)} }}")
                lines.append(self.declare_local(scope, arg.arg, value))
                continue
            default_code = self.expr(scope, default) if default \
                else "py_missing()"
            lines.append(self.declare_local(
                scope, arg.arg,
                f'py_kw(kw, "{arg.arg}", {default_code})'))
        if args.kwarg:
            known = [arg.arg for arg in positional + args.kwonlyargs]
            known_code = ", ".join(rust_string(name) for name in known)
            lines.append(self.declare_local(
                scope, args.kwarg.arg,
                f"py_kwargs(kw, &[{known_code}])"))
        return lines

    def function_body(self, scope, node, is_method=False):
        lines = self.bind_params(scope, node.args, is_method)
        params = set(param_names(node.args))
        for name in sorted(scope.locals - params):
            # 💡 外側スコープの変数は再宣言せず捕まえたセルを使う
            # 💡 （nonlocal 相当。Go版と同じ扱い）
            if scope.outer is not None and scope.outer.is_local(name):
                continue
            lines.append(self.declare_local(scope, name, "py_nil()"))
        lines.extend(self.stmts(scope, node.body, ""))
        if not always_flow(node.body, in_try=False):
            lines.append("py_nil()")
        return lines

    def function_def(self, module, node, rust_name, is_method=False,
                     class_name=None, class_methods=None):
        scope = Scope(module)
        self.collect_locals(scope, node)
        scope.params = set(param_names(node.args))
        scope.own = set(scope.locals)
        scope.cells = cell_names(list(node.body), scope.locals)
        if is_method and class_name is not None:
            positional = node.args.posonlyargs + node.args.args
            if positional:
                scope.self_param = positional[0].arg
                scope.class_name = class_name
                scope.class_methods = set(class_methods or ())
        lines = [GENERATED_ALLOW,
                 f"pub fn {rust_name}(self_: PyValue, pos: &[PyValue], "
                 f"kw: &PyValue) -> PyValue {{"]
        lines.extend("\t" + line
                     for line in self.function_body(
                         scope, node, is_method))
        lines.append("}")
        return lines

    # 📌 モジュール全体
    def module_code(self, module):
        body_lines = []
        for node in module.tree.body:
            if isinstance(node, ast.FunctionDef):
                body_lines.extend(self.function_def(
                    module, node, f"fn_{module.name}_{node.name}"))
                body_lines.append("")
            elif isinstance(node, ast.ClassDef):
                methods = [item.name for item in node.body
                           if isinstance(item, ast.FunctionDef)]
                for item in node.body:
                    if isinstance(item, ast.FunctionDef):
                        body_lines.extend(self.function_def(
                            module, item,
                            f"fn_{module.name}_{node.name}_{item.name}",
                            is_method=True, class_name=node.name,
                            class_methods=methods))
                        body_lines.append("")
        # 💡 初期化: クラス登録とトップレベル文を順に実行する
        body_lines.append(GENERATED_ALLOW)
        body_lines.append(f"pub fn py_init_{module.name}() {{")
        for node in module.tree.body:
            if isinstance(node, ast.ClassDef):
                methods = []
                for item in node.body:
                    if isinstance(item, ast.FunctionDef):
                        methods.append(
                            f'("{item.name}", py_func("{item.name}", '
                            f"fn_{module.name}_{node.name}_"
                            f"{item.name}))")
                body_lines.append(
                    f'\tlet _ = py_register_class("{node.name}", '
                    f'py_class("{node.name}", '
                    f"vec![{', '.join(methods)}]));")
        scope = Scope(module)
        for node in module.tree.body:
            if isinstance(node, (ast.FunctionDef, ast.ClassDef,
                                 ast.Import, ast.ImportFrom)):
                continue
            if isinstance(node, ast.Expr) and \
                    isinstance(node.value, ast.Constant):
                continue
            body_lines.extend(self.stmt(scope, node, "\t"))
        body_lines.append("}")
        lines = [
            "// 📌 Python版コンパイラの移植（生成コード）",
            f"// 💡 src/sabalang/{module.name}.py と同じ手順。"
            "手で直さず",
            "// 💡 runtimes/rust/standalone/gen/compiler_gen.py "
            "で再生成すること",
            "// 💡 Pythonのローカルは冒頭で全てnil宣言するため、",
            "// 💡 未使用代入等の警告は生成関数ごとに許可している",
            "",
        ]
        for name in sorted(module.globals):
            lines.append(
                f"thread_local! {{ static "
                f"{global_name(module.name, name)}: "
                f"std::cell::RefCell<PyValue> = "
                f"std::cell::RefCell::new(py_nil()); }}")
        if module.globals:
            lines.append("")
        lines.extend(body_lines)
        return "\n".join(lines) + "\n"


def main():
    modules = {}
    for _, name in MODULES:
        tree = ast.parse((SRC / f"{name}.py").read_text(
            encoding="utf-8"))
        modules[name] = ModuleInfo(name, tree)
    OUT.mkdir(parents=True, exist_ok=True)
    generator = Generator(modules)
    for order, name in MODULES:
        code = generator.module_code(modules[name])
        path = OUT / f"compiler_gen_{order}_{name}.rs"
        path.write_text(code, encoding="utf-8")
        print(f"生成: {path.name} ({len(code.splitlines())}行)")
    for warning in generator.warnings:
        print(f"警告: {warning}", file=sys.stderr)
    return 1 if generator.warnings else 0


if __name__ == "__main__":
    sys.exit(main())
