// 📌 コンパイラ移植の組み込み関数とメソッド
// 💡 Python版コンパイラが使う組み込み・文字列/入れ物メソッド・
// 💡 標準ライブラリ相当（re・difflib等）と、checkerが借りる
// 💡 http・media・logbook・scheduling の検査関数をRustで用意する
// 💡 正規表現は std に無いため自前のバックトラッキング実装を持つ

// 📌 呼び出しの振り分け
pub fn py_call(func: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
    // 💡 Star展開が無い通常呼び出しでは引数並びを作り直さない
    let expanded;
    let pos: &[PyValue] =
        if pos.iter().any(|item| matches!(item, PyValue::Star(_))) {
            expanded = py_expand_args(pos);
            &expanded
        } else {
            pos
        };
    match &func {
        PyValue::Func(f) => (f.f)(f.self_.clone(), pos, kw),
        PyValue::Class(class) => py_construct(class, pos, kw),
        PyValue::Type(name) => py_builtin_type_call(name, pos, kw),
        PyValue::Builtin(name) => py_builtin(name, pos, kw),
        _ => py_raise_exc(
            "TypeError",
            format!("呼べない値です: {}", py_type_name(&func)),
        ),
    }
}

// 💡 組み込み関数の値（名前だけで運び、割り当てない）
pub fn py_builtin_value(name: &'static str) -> PyValue {
    PyValue::Builtin(name)
}

// 📌 クラスの生成（構文木ノード・dataclass・__init__持ち）
pub fn py_construct(
    class: &PyClass,
    pos: &[PyValue],
    kw: &PyValue,
) -> PyValue {
    py_construct_inner(&class.name, Some(class), pos, kw)
}

// 💡 クラス名から直接生成する（クラス値を経由しない生成コード用）
pub fn py_construct_named(
    name: &str,
    pos: &[PyValue],
    kw: &PyValue,
) -> PyValue {
    // 💡 Star展開がある場合は通常呼び出しと同じく開く
    let expanded;
    let pos: &[PyValue] =
        if pos.iter().any(|item| matches!(item, PyValue::Star(_))) {
            expanded = py_expand_args(pos);
            &expanded
        } else {
            pos
        };
    py_construct_inner(name, None, pos, kw)
}

fn py_construct_inner(
    name: &str,
    class: Option<&PyClass>,
    pos: &[PyValue],
    kw: &PyValue,
) -> PyValue {
    if name == "SabaError" {
        let message = py_pos(pos, kw, 0, "message", py_missing());
        let line = py_pos(pos, kw, 1, "line", py_nil());
        let filename = py_pos(pos, kw, 2, "filename", py_nil());
        return py_saba_error(py_str_of(message), line, filename);
    }
    if let Some(fields) = ast_node_fields(name) {
        return py_construct_fields(name, fields, pos, kw, true);
    }
    if let Some(fields) = py_dataclass_fields(name) {
        return py_construct_fields(name, fields, pos, kw, false);
    }
    // 💡 登録済みクラス（Parser・Checker等）は__init__を呼ぶ
    let registered;
    let class = match class {
        Some(class) => Some(class),
        None => {
            registered = py_registered_class(name);
            match &registered {
                Some(PyValue::Class(class)) => Some(&**class),
                _ => None,
            }
        }
    };
    let node = py_node(name);
    if let Some(class) = class {
        if let Some(init) = class.method("__init__") {
            if let PyValue::Func(init) = init {
                (init.f)(node.clone(), pos, kw);
            }
        }
    }
    node
}

// 💡 項目表のあるノードを生成する
// 💡 既定値は渡されなかった項目にだけ作る（list/dictは毎回新しく）
fn py_construct_fields(
    name: &str,
    fields: &[&'static str],
    pos: &[PyValue],
    kw: &PyValue,
    is_ast_node: bool,
) -> PyValue {
    // 💡 種別名は静的表の名前を使い、割り当てない
    let kind: &'static str = ast_node_kind_name(name)
        .unwrap_or_else(|| match name {
            "Token" => "Token",
            "CheckResult" => "CheckResult",
            _ => "",
        });
    let node = if kind.is_empty() {
        py_node(name)
    } else {
        py_node_lit(kind, fields.len())
    };
    let PyValue::Node(inner) = &node else { unreachable!() };
    let mut inner = inner.borrow_mut();
    // 💡 まず位置引数を項目順に入れる
    for (i, field) in fields.iter().enumerate() {
        let value = pos.get(i).cloned().unwrap_or_else(py_missing);
        inner.fields.push((PyStr::Lit(field), value));
    }
    // 💡 キーワード引数は項目へ上書きする（未知の名前は無視）
    let mut kw_filename: Option<PyValue> = None;
    py_kw_each(kw, |key, value| {
        if key == "filename" {
            kw_filename = Some(value.clone());
        }
        if let Some(at) =
            fields.iter().position(|field| *field == key)
        {
            inner.fields[at].1 = value.clone();
        }
    });
    // 💡 未指定の項目へ既定値を入れる。無ければ必須引数エラー
    for (i, field) in fields.iter().enumerate() {
        if py_is_missing(&inner.fields[i].1) {
            let def = if is_ast_node {
                ast_node_default(name, field)
            } else {
                py_dataclass_default(name, field)
            };
            match def {
                Some(value) => inner.fields[i].1 = value,
                None => {
                    py_raise_exc(
                        "TypeError",
                        format!("missing argument: {field}"),
                    );
                }
            }
        }
    }
    if let Some(filename) = kw_filename {
        inner.filename = filename.clone();
        if let Some(at) =
            fields.iter().position(|field| *field == "filename")
        {
            inner.fields[at].1 = filename;
        }
    }
    if matches!(inner.filename, PyValue::Nil) {
        if let Some(value) = inner.field("filename") {
            inner.filename = value.clone();
        }
    }
    drop(inner);
    node
}

// 💡 dataclass相当の項目（Token・CheckResult）
fn py_dataclass_fields(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "Token" => Some(&["kind", "value", "line"]),
        "CheckResult" => Some(&["warnings"]),
        _ => None,
    }
}

// 💡 dataclass相当の既定値
fn py_dataclass_default(name: &str, field: &str) -> Option<PyValue> {
    match (name, field) {
        ("CheckResult", "warnings") => Some(py_list_of(vec![])),
        _ => None,
    }
}

// 📌 属性の読み取り
pub fn py_get_attr(obj: PyValue, name: &str) -> PyValue {
    match &obj {
        PyValue::Node(node) => {
            {
                let node = node.borrow();
                if let Some(value) = node.field(name) {
                    return value.clone();
                }
                if name == "filename" {
                    return node.filename.clone();
                }
                if name == "extension_name" {
                    return py_string(node.ext_name.clone());
                }
            }
            if let Some(method) = py_node_method(&obj, name) {
                return method;
            }
            if name == "__dict__" {
                let out = Rc::new(RefCell::new(PyDict::new()));
                for (key, value) in &node.borrow().fields {
                    out.borrow_mut()
                        .set(PyValue::Str(key.clone()), value.clone());
                }
                return PyValue::Dict(out);
            }
        }
        PyValue::SabaError(error) => match name {
            "message" => return py_string(error.borrow().message.clone()),
            "line" => return error.borrow().line.clone(),
            "filename" => return error.borrow().filename.clone(),
            "format" => {
                let error = error.clone();
                return py_func_closure(
                    "format",
                    Rc::new(move |_, _, _| {
                        py_string(error.borrow().format())
                    }),
                );
            }
            _ => {}
        },
        PyValue::Exc(exc) => {
            if name == "args" {
                return py_tuple_of(exc.args.clone());
            }
        }
        PyValue::Type(type_name) => match name {
            "__name__" => return PyValue::Str(type_name.clone()),
            "_fields" => return py_fields_tuple(type_name),
            "fromkeys" => {
                return py_func_closure(
                    "fromkeys",
                    Rc::new(|_, pos, kw| {
                        let out = Rc::new(RefCell::new(PyDict::new()));
                        let value = py_pos(pos, kw, 1, "value", py_nil());
                        for key in
                            py_iter(&py_pos(pos, kw, 0, "keys", py_missing()))
                        {
                            out.borrow_mut().set(key, value.clone());
                        }
                        PyValue::Dict(out)
                    }),
                );
            }
            "fromisoformat" => {
                return py_func_closure(
                    "fromisoformat",
                    Rc::new(|_, pos, kw| {
                        py_from_iso_format(&py_str_of(py_pos(
                            pos,
                            kw,
                            0,
                            "text",
                            py_missing(),
                        )))
                    }),
                );
            }
            _ => {}
        },
        PyValue::Class(class) => match name {
            "__name__" => return PyValue::Str(class.name.clone()),
            "_fields" => return py_fields_tuple(&class.name),
            _ => {}
        },
        PyValue::Module(module) => return py_module_attr(module, name),
        PyValue::Regex(regex) => return py_regex_method(regex, name),
        PyValue::Match(matched) => return py_match_method(matched, name),
        PyValue::Str(text) => return py_string_method(text.clone(), name),
        PyValue::List(items) => return py_list_method(items.clone(), name),
        PyValue::Tuple(items) => return py_tuple_method(items.clone(), name),
        PyValue::Dict(dict) => return py_dict_method(dict.clone(), name),
        PyValue::Set(set) => return py_set_method(set.clone(), name),
        PyValue::Float(value) => {
            if name == "is_integer" {
                let value = *value;
                return py_func_closure(
                    name,
                    Rc::new(move |_, _, _| py_bool(value == value.trunc())),
                );
            }
        }
        PyValue::Int(_) => {
            if name == "is_integer" {
                return py_func_closure(
                    name,
                    Rc::new(|_, _, _| py_bool(true)),
                );
            }
        }
        _ => {}
    }
    py_raise_exc(
        "AttributeError",
        format!("{} に {name} はありません", py_type_name(&obj)),
    )
}

// 💡 属性があるか（例外を出さない）
pub fn py_has_attr(obj: &PyValue, name: &str) -> bool {
    if let PyValue::Node(node) = obj {
        let node = node.borrow();
        if matches!(name, "filename" | "extension_name" | "__dict__") {
            return true;
        }
        if node.has_field(name) || node.bound_method(name).is_some() {
            return true;
        }
        if name == "qualified_name"
            && matches!(node.kind.as_str(), "Command" | "CommandGroup")
        {
            return true;
        }
        if name == "guild_guaranteed" && node.kind == "Command" {
            return true;
        }
        match (node.kind.as_str(), name) {
            ("Program", "slash_commands")
            | ("Program", "all_commands")
            | ("StoreDecl", "is_shared") => return true,
            ("<SequenceMatcher>", "ratio") => return true,
            _ => {}
        }
        if let Some(PyValue::Class(class)) =
            py_registered_class(&node.kind)
        {
            return class.method(name).is_some();
        }
        return false;
    }
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        py_get_attr(obj.clone(), name)
    }))
    .is_ok()
}

// 📌 属性への代入
pub fn py_set_attr(obj: PyValue, name: &str, value: PyValue) {
    match &obj {
        PyValue::Node(node) => {
            let mut node = node.borrow_mut();
            if name == "filename" {
                node.filename = value.clone();
                if node.has_field("filename") {
                    node.set_field_lit("filename", value);
                }
                return;
            }
            if name == "extension_name" {
                node.ext_name = py_str_of(value);
                return;
            }
            node.set_field(name, value);
        }
        PyValue::SabaError(error) => {
            let mut error = error.borrow_mut();
            match name {
                "message" => error.message = py_str_of(value),
                "line" => error.line = value,
                "filename" => error.filename = value,
                _ => {}
            }
        }
        _ => py_raise_exc(
            "AttributeError",
            format!("{} の {name} へ代入できません", py_type_name(&obj)),
        ),
    }
}

// 💡 ノードのメソッドとプロパティ（ast_nodes.py の定義どおり）
fn py_node_method(obj: &PyValue, name: &str) -> Option<PyValue> {
    let PyValue::Node(node) = obj else { return None };
    // 💡 束縛済みメソッドはクラス表を引かずに返す
    if let Some(bound) = node.borrow().bound_method(name) {
        return Some(bound);
    }
    let kind = node.borrow().kind.clone();
    if kind == "<SequenceMatcher>" && name == "ratio" {
        let node = node.clone();
        return Some(py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                let node = node.borrow();
                let left = py_str_of(
                    node.field("left").cloned().unwrap_or(PyValue::Nil),
                );
                let right = py_str_of(
                    node.field("right").cloned().unwrap_or(PyValue::Nil),
                );
                py_float(py_sequence_ratio(&left, &right))
            }),
        ));
    }
    if kind == "<super>" {
        return Some(py_func_closure(name, Rc::new(|_, _, _| py_nil())));
    }
    // 💡 Program の集計メソッド
    match (kind.as_str(), name) {
        ("Program", "slash_commands") | ("Program", "all_commands") => {
            let obj = obj.clone();
            let all = name == "all_commands";
            return Some(py_func_closure(
                name,
                Rc::new(move |_, _, _| py_program_commands(obj.clone(), all)),
            ));
        }
        ("StoreDecl", "is_shared") => {
            let node = node.clone();
            return Some(py_func_closure(
                name,
                Rc::new(move |_, pos, kw| {
                    let field =
                        py_pos(pos, kw, 0, "field_decl", py_missing());
                    if py_truthy(
                        &node
                            .borrow()
                            .field("shared")
                            .cloned()
                            .unwrap_or(PyValue::Nil),
                    ) {
                        return py_bool(true);
                    }
                    if let PyValue::Node(field) = &field {
                        return py_bool(py_truthy(
                            &field
                                .borrow()
                                .field("shared")
                                .cloned()
                                .unwrap_or(PyValue::Nil),
                        ));
                    }
                    py_bool(false)
                }),
            ));
        }
        _ => {}
    }
    if name == "qualified_name"
        && matches!(kind.as_str(), "Command" | "CommandGroup")
    {
        let node = node.borrow();
        let path = py_iter(
            &node.field("path").cloned().unwrap_or(PyValue::Nil),
        );
        if !path.is_empty() {
            let parts: Vec<String> =
                path.iter().map(|item| py_str_of(item.clone())).collect();
            return Some(py_string(parts.join(" ")));
        }
        return Some(
            node.field("name").cloned().unwrap_or(PyValue::Nil),
        );
    }
    if name == "guild_guaranteed" && kind == "Command" {
        let node = node.borrow();
        let get = |field: &str| {
            node.field(field).cloned().unwrap_or(PyValue::Nil)
        };
        if py_truthy(&get("guild_only")) || py_truthy(&get("guild_ids")) {
            return Some(py_bool(true));
        }
        let contexts = get("contexts");
        return Some(py_bool(
            !matches!(contexts, PyValue::Nil)
                && py_eq(contexts, py_list_of(vec![py_str_lit("guild")])),
        ));
    }
    if let Some(PyValue::Class(class)) = py_registered_class(&kind) {
        if let Some(method) = class.method(name) {
            // 💡 Parser・Checker等のselfメソッドは同じ束縛を使い回す
            let bound = py_bound(method, obj.clone());
            // 💡 束縛メソッドの名前はメソッド名にそろえる
            let bound = match &bound {
                PyValue::Func(f) => PyValue::Func(Rc::new(PyFunc {
                    name: PyStr::owned(name),
                    self_: f.self_.clone(),
                    f: f.f.clone(),
                })),
                _ => bound,
            };
            node.borrow_mut().set_bound(name, bound.clone());
            return Some(bound);
        }
    }
    None
}

// 💡 slash_commands / all_commands の実装
pub fn py_program_commands(program: PyValue, all: bool) -> PyValue {
    let field = |obj: &PyValue, name: &str| -> Vec<PyValue> {
        match obj {
            PyValue::Node(node) => py_iter(
                &node
                    .borrow()
                    .field(name)
                    .cloned()
                    .unwrap_or(PyValue::Nil),
            ),
            _ => Vec::new(),
        }
    };
    let mut found = field(&program, "commands");
    let mut queue = field(&program, "command_groups");
    let mut at = 0;
    while at < queue.len() {
        let group = queue[at].clone();
        at += 1;
        found.extend(field(&group, "commands"));
        queue.extend(field(&group, "groups"));
    }
    if all {
        found.extend(field(&program, "context_menus"));
        found.extend(field(&program, "prefix_commands"));
    }
    py_list_of(found)
}

// 📌 isinstance の判定
pub fn py_is_instance(value: PyValue, types: PyValue) -> bool {
    if let PyValue::Tuple(items) = &types {
        return items
            .iter()
            .any(|entry| py_is_instance_one(&value, entry));
    }
    py_is_instance_one(&value, &types)
}

// 💡 型名の並びに対する判定（生成コードのisinstance用）
pub fn py_is_instance_named(value: PyValue, names: &[&str]) -> bool {
    names
        .iter()
        .any(|name| py_is_instance_name(&value, name))
}

// 💡 1つの型に対する判定
fn py_is_instance_one(value: &PyValue, typ: &PyValue) -> bool {
    let name = match typ {
        PyValue::Class(class) => class.name.as_str(),
        PyValue::Type(name) => name.as_str(),
        _ => return false,
    };
    py_is_instance_name(value, name)
}

// 💡 型名1つに対する判定
fn py_is_instance_name(value: &PyValue, name: &str) -> bool {
    match name {
        "str" => matches!(value, PyValue::Str(_)),
        "bool" => matches!(value, PyValue::Bool(_)),
        "int" => matches!(value, PyValue::Int(_) | PyValue::Bool(_)),
        "float" => matches!(value, PyValue::Float(_)),
        "list" => matches!(value, PyValue::List(_)),
        "tuple" => matches!(value, PyValue::Tuple(_)),
        "dict" => matches!(value, PyValue::Dict(_)),
        "set" | "frozenset" => matches!(value, PyValue::Set(_)),
        "NoneType" => matches!(value, PyValue::Nil),
        "Node" => match value {
            PyValue::Node(node) => {
                ast_node_fields(&node.borrow().kind).is_some()
            }
            _ => false,
        },
        "SabaError" => matches!(value, PyValue::SabaError(_)),
        "Exception" => {
            matches!(value, PyValue::Exc(_) | PyValue::SabaError(_))
        }
        _ => match value {
            PyValue::Node(node) => node.borrow().kind == name,
            _ => false,
        },
    }
}

// 📌 組み込み関数
pub fn py_builtin(name: &str, pos: &[PyValue], kw: &PyValue) -> PyValue {
    let arg0 = |pos: &[PyValue], kw: &PyValue| {
        py_pos(pos, kw, 0, "value", py_missing())
    };
    match name {
        "len" => py_len(arg0(pos, kw)),
        "str" => {
            if pos.is_empty() {
                py_str_lit("")
            } else {
                py_string(py_str_of(arg0(pos, kw)))
            }
        }
        "repr" => py_string(py_repr(arg0(pos, kw))),
        "bool" => {
            if pos.is_empty() {
                py_bool(false)
            } else {
                py_bool(py_truthy(&arg0(pos, kw)))
            }
        }
        "int" => py_to_int(pos, kw),
        "float" => py_to_float(&arg0(pos, kw)),
        "list" => {
            if pos.is_empty() {
                py_list_of(vec![])
            } else {
                py_list_of(py_iter(&arg0(pos, kw)))
            }
        }
        "tuple" => {
            if pos.is_empty() {
                py_tuple_of(vec![])
            } else {
                py_tuple_of(py_iter(&arg0(pos, kw)))
            }
        }
        "set" | "frozenset" => {
            if pos.is_empty() {
                py_set_of(vec![])
            } else {
                py_set_of(py_iter(&arg0(pos, kw)))
            }
        }
        "dict" => {
            let out = Rc::new(RefCell::new(PyDict::new()));
            if !pos.is_empty() {
                match &pos[0] {
                    PyValue::Dict(dict) => {
                        let dict = dict.borrow();
                        for (i, key) in dict.keys.iter().enumerate() {
                            out.borrow_mut()
                                .set(key.clone(), dict.values[i].clone());
                        }
                    }
                    source => {
                        for pair in py_iter(source) {
                            let items = py_iter(&pair);
                            out.borrow_mut()
                                .set(items[0].clone(), items[1].clone());
                        }
                    }
                }
            }
            py_kw_each(kw, |name, value| {
                out.borrow_mut()
                    .set(py_intern_str(name), value.clone());
            });
            PyValue::Dict(out)
        }
        "sorted" => {
            let key_fn = py_kw_get(kw, "key");
            let reverse = py_kw_get(kw, "reverse")
                .map(|value| py_truthy(&value))
                .unwrap_or(false);
            py_list_of(py_sorted(py_iter(&arg0(pos, kw)), key_fn, reverse))
        }
        "reversed" => {
            let mut items = py_iter(&arg0(pos, kw));
            items.reverse();
            py_list_of(items)
        }
        "any" => py_bool(
            py_iter_of(&arg0(pos, kw)).any(|item| py_truthy(&item)),
        ),
        "all" => py_bool(
            py_iter_of(&arg0(pos, kw)).all(|item| py_truthy(&item)),
        ),
        "sum" => {
            let mut total = py_pos(pos, kw, 1, "start", py_int(0));
            for item in py_iter_of(&arg0(pos, kw)) {
                total = py_bin_op(0, total, item);
            }
            total
        }
        "min" | "max" => py_min_max(name == "max", pos, kw),
        "abs" => {
            let value = arg0(pos, kw);
            if let Some(n) = py_int_value(&value) {
                py_int(n.wrapping_abs())
            } else {
                py_float(py_number(&value).unwrap_or(0.0).abs())
            }
        }
        "round" => {
            let f = py_number(&arg0(pos, kw)).unwrap_or(0.0);
            if pos.len() < 2 {
                py_int(f.round_ties_even() as i64)
            } else {
                let digits = py_int_value(&pos[1]).unwrap_or(0);
                let scale = 10f64.powi(digits as i32);
                py_float((f * scale).round_ties_even() / scale)
            }
        }
        "range" => py_range(pos),
        "enumerate" => {
            let start = if pos.len() > 1 {
                py_int_value(&pos[1]).unwrap_or(0)
            } else {
                0
            };
            let out = py_iter(&arg0(pos, kw))
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    py_tuple_of(vec![py_int(start + i as i64), item])
                })
                .collect();
            py_list_of(out)
        }
        "zip" => {
            let lists: Vec<Vec<PyValue>> =
                pos.iter().map(|arg| py_iter(arg)).collect();
            let size = lists.iter().map(|list| list.len()).min().unwrap_or(0);
            let out = (0..size)
                .map(|i| {
                    py_tuple_of(
                        lists.iter().map(|list| list[i].clone()).collect(),
                    )
                })
                .collect();
            py_list_of(out)
        }
        "next" => {
            let first = py_iter_of(&arg0(pos, kw)).next();
            if let Some(item) = first {
                item
            } else if pos.len() > 1 {
                pos[1].clone()
            } else {
                py_panic_exc("StopIteration", vec![])
            }
        }
        "isinstance" => py_bool(py_is_instance(
            arg0(pos, kw),
            py_pos(pos, kw, 1, "types", py_missing()),
        )),
        "getattr" => {
            let obj = arg0(pos, kw);
            let attr_value = py_pos(pos, kw, 1, "name", py_missing());
            let attr = py_str_cow(&attr_value);
            if pos.len() > 2 {
                if py_has_attr(&obj, &attr) {
                    py_get_attr(obj, &attr)
                } else {
                    pos[2].clone()
                }
            } else {
                py_get_attr(obj, &attr)
            }
        }
        "hasattr" => py_bool(py_has_attr(
            &arg0(pos, kw),
            &py_str_cow(&py_pos(pos, kw, 1, "name", py_missing())),
        )),
        "setattr" => {
            py_set_attr(
                arg0(pos, kw),
                &py_str_cow(&py_pos(pos, kw, 1, "name", py_missing())),
                py_pos(pos, kw, 2, "value", py_missing()),
            );
            py_nil()
        }
        "type" => {
            if pos.len() == 1 {
                py_type_call(arg0(pos, kw))
            } else {
                py_raise_exc(
                    "TypeError",
                    "type() のこの形は未対応です".to_string(),
                )
            }
        }
        "id" => py_id(arg0(pos, kw)),
        "super" => py_node("<super>"),
        "print" => {
            let parts: Vec<String> =
                pos.iter().map(|arg| py_str_of(arg.clone())).collect();
            eprintln!("{}", parts.join(" "));
            py_nil()
        }
        _ => py_raise_exc(
            "NameError",
            format!("知らない組み込みです: {name}"),
        ),
    }
}

// 💡 int() 変換
fn py_to_int(pos: &[PyValue], _kw: &PyValue) -> PyValue {
    if pos.is_empty() {
        return py_int(0);
    }
    let value = &pos[0];
    if pos.len() > 1 {
        let base = py_int_value(&pos[1]).unwrap_or(0);
        let text = py_str_of(value.clone());
        let text = text.trim();
        let parsed = if base == 0 {
            // 💡 基数0は接頭辞で判定する
            let (radix, digits) = if let Some(rest) =
                text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"))
            {
                (16, rest)
            } else if let Some(rest) =
                text.strip_prefix("0o").or_else(|| text.strip_prefix("0O"))
            {
                (8, rest)
            } else if let Some(rest) =
                text.strip_prefix("0b").or_else(|| text.strip_prefix("0B"))
            {
                (2, rest)
            } else {
                (10, text)
            };
            i64::from_str_radix(&digits.replace('_', ""), radix)
        } else {
            // 💡 符号付きの基数指定も読む
            let (sign, digits) = match text.strip_prefix('-') {
                Some(rest) => (-1i64, rest),
                None => (1, text.strip_prefix('+').unwrap_or(text)),
            };
            i64::from_str_radix(&digits.replace('_', ""), base as u32)
                .map(|n| sign * n)
        };
        return match parsed {
            Ok(n) => py_int(n),
            Err(_) => py_raise_exc(
                "ValueError",
                format!("invalid literal for int(): {}", py_repr(value.clone())),
            ),
        };
    }
    match value {
        PyValue::Bool(v) => py_int(if *v { 1 } else { 0 }),
        PyValue::Int(v) => py_int(*v),
        PyValue::Float(v) => py_int(*v as i64),
        PyValue::Str(v) => {
            let text = v.trim().replace('_', "");
            match text.parse::<i64>() {
                Ok(n) => py_int(n),
                Err(_) => py_raise_exc(
                    "ValueError",
                    format!(
                        "invalid literal for int(): {}",
                        py_repr(value.clone())
                    ),
                ),
            }
        }
        _ => py_raise_exc("TypeError", "int() へ変換できません".to_string()),
    }
}

// 💡 float() 変換
fn py_to_float(value: &PyValue) -> PyValue {
    match value {
        PyValue::Bool(v) => py_float(if *v { 1.0 } else { 0.0 }),
        PyValue::Int(v) => py_float(*v as f64),
        PyValue::Float(v) => py_float(*v),
        PyValue::Str(v) => {
            let text = v.trim().replace('_', "");
            match text.to_lowercase().as_str() {
                "inf" | "+inf" | "infinity" | "+infinity" => {
                    return py_float(f64::INFINITY);
                }
                "-inf" | "-infinity" => return py_float(f64::NEG_INFINITY),
                "nan" => return py_float(f64::NAN),
                _ => {}
            }
            match text.parse::<f64>() {
                Ok(n) => py_float(n),
                Err(_) => py_raise_exc(
                    "ValueError",
                    format!(
                        "could not convert string to float: {}",
                        py_repr(value.clone())
                    ),
                ),
            }
        }
        _ => py_raise_exc("TypeError", "float() へ変換できません".to_string()),
    }
}

// 💡 min / max
fn py_min_max(is_max: bool, pos: &[PyValue], kw: &PyValue) -> PyValue {
    let items: Vec<PyValue> = if pos.len() == 1 {
        py_iter(&pos[0])
    } else {
        pos.to_vec()
    };
    let key_fn = py_kw_get(kw, "key");
    if items.is_empty() {
        if let Some(def) = py_kw_get(kw, "default") {
            return def;
        }
        py_raise_exc("ValueError", "空の並びです".to_string());
    }
    let key_of = |item: &PyValue| match &key_fn {
        Some(func) => py_call(func.clone(), &[item.clone()], &PyValue::Nil),
        None => item.clone(),
    };
    let mut best = items[0].clone();
    let mut best_key = key_of(&best);
    for item in &items[1..] {
        let key = key_of(item);
        let cmp = py_compare_ref(&key, &best_key);
        if (is_max && cmp > 0) || (!is_max && cmp < 0) {
            best = item.clone();
            best_key = key;
        }
    }
    best
}

// 💡 range() をリストで返す
fn py_range(pos: &[PyValue]) -> PyValue {
    let (mut start, mut stop, mut step) = (0i64, 0i64, 1i64);
    let _ = stop;
    match pos.len() {
        1 => stop = py_int_value(&pos[0]).unwrap_or(0),
        2 => {
            start = py_int_value(&pos[0]).unwrap_or(0);
            stop = py_int_value(&pos[1]).unwrap_or(0);
        }
        3 => {
            start = py_int_value(&pos[0]).unwrap_or(0);
            stop = py_int_value(&pos[1]).unwrap_or(0);
            step = py_int_value(&pos[2]).unwrap_or(0);
        }
        _ => py_raise_exc(
            "TypeError",
            "range() の引数が正しくありません".to_string(),
        ),
    }
    let mut out = Vec::new();
    if step > 0 {
        let mut i = start;
        while i < stop {
            out.push(py_int(i));
            i += step;
        }
    } else if step < 0 {
        let mut i = start;
        while i > stop {
            out.push(py_int(i));
            i += step;
        }
    }
    py_list_of(out)
}

// 💡 型名での生成（str() 等を型として呼ぶ形）
fn py_builtin_type_call(
    name: &str,
    pos: &[PyValue],
    kw: &PyValue,
) -> PyValue {
    match name {
        "str" | "int" | "float" | "bool" | "list" | "tuple" | "set"
        | "frozenset" | "dict" => py_builtin(name, pos, kw),
        "NoneType" => py_nil(),
        _ => {
            if let Some(PyValue::Class(class)) = py_registered_class(name) {
                return py_construct(&class, pos, kw);
            }
            if ast_node_fields(name).is_some() {
                return py_construct_named(name, pos, kw);
            }
            // 💡 例外型の生成（ValueError("...") 等）
            py_exc(name, pos.to_vec())
        }
    }
}

// 📌 モジュール属性（re・math・difflib・ast_nodes 等）
// 💡 モジュール属性は同じ値を使い回す（クラス生成のたびに作らない）
thread_local! {
    static PY_MODULE_ATTR_CACHE: RefCell<
        PyHashMap<(usize, usize, usize, usize), PyValue>,
    > = RefCell::new(PyHashMap::default());
}

// 💡 モジュール値（静的名で運び、割り当てない）
pub fn py_module_value(name: &'static str) -> PyValue {
    PyValue::Module(PyStr::Lit(name))
}

// 💡 静的なモジュール属性（生成コード用、使い回す）
pub fn py_module_attr_lit(
    module: &'static str,
    name: &'static str,
) -> PyValue {
    let key = (
        module.as_ptr() as usize,
        module.len(),
        name.as_ptr() as usize,
        name.len(),
    );
    if let Some(value) = PY_MODULE_ATTR_CACHE
        .with(|cache| cache.borrow().get(&key).cloned())
    {
        return value;
    }
    let value = py_module_attr_fresh(module, name);
    PY_MODULE_ATTR_CACHE.with(|cache| {
        cache.borrow_mut().insert(key, value.clone());
    });
    value
}

pub fn py_module_attr(module: &str, name: &str) -> PyValue {
    py_module_attr_fresh(module, name)
}

fn py_module_attr_fresh(module: &str, name: &str) -> PyValue {
    match module {
        "ast_nodes" => {
            if name == "Node" {
                return PyValue::Type(PyStr::Lit("Node"));
            }
            if let Some(kind) = ast_node_kind_name(name) {
                return py_class_value(kind);
            }
        }
        "re" => match name {
            "compile" => {
                return py_func_closure(
                    name,
                    Rc::new(|_, pos, kw| {
                        py_compile_regex(&py_str_of(py_pos(
                            pos,
                            kw,
                            0,
                            "pattern",
                            py_missing(),
                        )))
                    }),
                );
            }
            "fullmatch" | "match" | "search" => {
                let mode = name.to_string();
                return py_func_closure(
                    name,
                    Rc::new(move |_, pos, kw| {
                        let regex = py_compile_regex(&py_str_of(py_pos(
                            pos,
                            kw,
                            0,
                            "pattern",
                            py_missing(),
                        )));
                        let PyValue::Regex(regex) = regex else {
                            unreachable!()
                        };
                        py_regex_run(
                            &regex,
                            &mode,
                            &py_str_of(py_pos(pos, kw, 1, "text", py_missing())),
                        )
                    }),
                );
            }
            "split" => {
                return py_func_closure(
                    name,
                    Rc::new(|_, pos, kw| {
                        let regex = py_compile_regex(&py_str_of(py_pos(
                            pos,
                            kw,
                            0,
                            "pattern",
                            py_missing(),
                        )));
                        let PyValue::Regex(regex) = regex else {
                            unreachable!()
                        };
                        py_regex_split(
                            &regex,
                            &py_str_of(py_pos(pos, kw, 1, "text", py_missing())),
                            py_pos(pos, kw, 2, "maxsplit", py_int(0)),
                        )
                    }),
                );
            }
            "sub" => {
                return py_func_closure(
                    name,
                    Rc::new(|_, pos, kw| {
                        let regex = py_compile_regex(&py_str_of(py_pos(
                            pos,
                            kw,
                            0,
                            "pattern",
                            py_missing(),
                        )));
                        let PyValue::Regex(regex) = regex else {
                            unreachable!()
                        };
                        py_regex_sub(
                            &regex,
                            &py_str_of(py_pos(pos, kw, 1, "repl", py_missing())),
                            &py_str_of(py_pos(pos, kw, 2, "text", py_missing())),
                            py_pos(pos, kw, 3, "count", py_int(0)),
                        )
                    }),
                );
            }
            _ => {}
        },
        "math" => match name {
            "ceil" => {
                return py_func_closure(
                    name,
                    Rc::new(|_, pos, kw| {
                        let f = py_number(&py_pos(
                            pos,
                            kw,
                            0,
                            "value",
                            py_missing(),
                        ))
                        .unwrap_or(0.0);
                        py_int(f.ceil() as i64)
                    }),
                );
            }
            "floor" => {
                return py_func_closure(
                    name,
                    Rc::new(|_, pos, kw| {
                        let f = py_number(&py_pos(
                            pos,
                            kw,
                            0,
                            "value",
                            py_missing(),
                        ))
                        .unwrap_or(0.0);
                        py_int(f.floor() as i64)
                    }),
                );
            }
            "isfinite" => {
                return py_func_closure(
                    name,
                    Rc::new(|_, pos, kw| {
                        let f = py_number(&py_pos(
                            pos,
                            kw,
                            0,
                            "value",
                            py_missing(),
                        ))
                        .unwrap_or(0.0);
                        py_bool(f.is_finite())
                    }),
                );
            }
            _ => {}
        },
        "difflib" => {
            if name == "SequenceMatcher" {
                return py_func_closure(
                    name,
                    Rc::new(|_, pos, kw| {
                        // 💡 SequenceMatcher(None, a, b).ratio() だけ使う
                        let left = py_str_of(py_pos(
                            pos,
                            kw,
                            1,
                            "a",
                            py_missing(),
                        ));
                        let right = py_str_of(py_pos(
                            pos,
                            kw,
                            2,
                            "b",
                            py_missing(),
                        ));
                        let node = py_node("<SequenceMatcher>");
                        if let PyValue::Node(inner) = &node {
                            let mut inner = inner.borrow_mut();
                            inner.set_field_lit("left", py_string(left));
                            inner.set_field_lit(
                                "right",
                                py_string(right),
                            );
                        }
                        node
                    }),
                );
            }
        }
        "shlex" => {
            if name == "split" {
                return py_func_closure(
                    name,
                    Rc::new(|_, pos, kw| {
                        py_shlex_split(&py_str_of(py_pos(
                            pos,
                            kw,
                            0,
                            "text",
                            py_missing(),
                        )))
                    }),
                );
            }
        }
        "datetime" => {
            if name == "datetime" {
                return PyValue::Type(PyStr::Lit("datetime"));
            }
        }
        "zoneinfo" => {
            if name == "available_timezones" {
                return py_func_closure(
                    name,
                    Rc::new(|_, _, _| py_available_timezones()),
                );
            }
        }
        _ => {}
    }
    py_raise_exc(
        "AttributeError",
        format!("{module} に {name} はありません"),
    )
}

// 📌 正規表現（Pythonの re を自前実装で賄う）
// 💡 バックトラッキング方式で、左端優先（Pythonと同じ）の
// 💡 一致を探す。対応範囲: 文字・.・文字クラス（範囲/否定/
// 💡 \d\w\s 等）・^$ \b\B \A\Z・捕捉/非捕捉/名前付きグループ・
// 💡 選択 |・量指定子 * + ? {n,m}（最長/最短）・後方参照・
// 💡 先読み (?= (?!・インラインフラグ (?imsxa) と (?imsxa:...)
#[derive(Clone, Copy, PartialEq)]
enum ReKind {
    Digit,
    Space,
    Word,
}

#[derive(Clone)]
enum ReNode {
    Empty,
    Char(char, bool),
    AnyChar(bool),
    Class {
        negated: bool,
        ranges: Vec<(char, char)>,
        kinds: Vec<(ReKind, bool)>,
        ignore_case: bool,
        ascii: bool,
    },
    StartText,
    EndText,
    StartAnchor(bool),
    EndAnchor(bool),
    WordBoundary(bool),
    Group(Option<usize>, Box<ReNode>),
    Alt(Vec<ReNode>),
    Concat(Vec<ReNode>),
    Repeat {
        node: Box<ReNode>,
        min: usize,
        max: Option<usize>,
        greedy: bool,
    },
    BackRef(usize, bool),
    LookAhead(bool, Box<ReNode>),
}

struct ReProg {
    root: ReNode,
    group_count: usize,
    group_names: PyHashMap<String, usize>,
}

#[derive(Clone, Copy, Default)]
struct ReFlags {
    ignore_case: bool,
    multiline: bool,
    dotall: bool,
    verbose: bool,
    ascii: bool,
}

struct ReParser {
    chars: Vec<char>,
    at: usize,
    group_count: usize,
    group_names: PyHashMap<String, usize>,
}

impl ReParser {
    // 💡 次の文字を覗く
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    // 💡 次の文字を消費する
    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.at += 1;
        }
        c
    }

    // 💡 残りが接頭辞で始まるか
    fn starts_with(&self, prefix: &str) -> bool {
        let prefix: Vec<char> = prefix.chars().collect();
        self.chars[self.at..].starts_with(&prefix)
    }

    // 💡 verbose時の空白とコメントを読み飛ばす
    fn skip_verbose(&mut self, flags: ReFlags) {
        if !flags.verbose {
            return;
        }
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => {
                    self.at += 1;
                }
                Some('#') => {
                    while let Some(c) = self.peek() {
                        self.at += 1;
                        if c == '\n' {
                            break;
                        }
                    }
                }
                _ => break,
            }
        }
    }

    // 💡 選択（| 区切り）を読む
    fn parse_alt(&mut self, flags: ReFlags) -> Result<ReNode, String> {
        let mut branches = vec![self.parse_concat(flags)?];
        loop {
            self.skip_verbose(flags);
            if self.peek() == Some('|') {
                self.at += 1;
                branches.push(self.parse_concat(flags)?);
            } else {
                break;
            }
        }
        if branches.len() == 1 {
            Ok(branches.pop().unwrap())
        } else {
            Ok(ReNode::Alt(branches))
        }
    }

    // 💡 連接を読む（) と | で止まる）
    fn parse_concat(&mut self, mut flags: ReFlags) -> Result<ReNode, String> {
        let mut nodes = Vec::new();
        loop {
            self.skip_verbose(flags);
            match self.peek() {
                None | Some(')') | Some('|') => break,
                _ => {}
            }
            // 💡 (?flags) は以降のフラグを変えるだけ
            if self.starts_with("(?") {
                if let Some(new_flags) = self.try_parse_flag_group(flags)? {
                    flags = new_flags;
                    continue;
                }
            }
            let atom = self.parse_atom(flags)?;
            nodes.push(self.parse_quantifier(atom, flags)?);
        }
        match nodes.len() {
            0 => Ok(ReNode::Empty),
            1 => Ok(nodes.pop().unwrap()),
            _ => Ok(ReNode::Concat(nodes)),
        }
    }

    // 💡 (?imsxa) 形式ならフラグを返し、そうでなければ None
    fn try_parse_flag_group(
        &mut self,
        flags: ReFlags,
    ) -> Result<Option<ReFlags>, String> {
        let mut i = self.at + 2;
        let mut seen = String::new();
        while let Some(c) = self.chars.get(i) {
            if "imsxa-".contains(*c) {
                seen.push(*c);
                i += 1;
            } else {
                break;
            }
        }
        if seen.is_empty() || self.chars.get(i) != Some(&')') {
            return Ok(None);
        }
        self.at = i + 1;
        Ok(Some(apply_re_flags(flags, &seen)?))
    }

    // 💡 量指定子を読む
    fn parse_quantifier(
        &mut self,
        atom: ReNode,
        _flags: ReFlags,
    ) -> Result<ReNode, String> {
        let (min, max) = match self.peek() {
            Some('*') => {
                self.at += 1;
                (0, None)
            }
            Some('+') => {
                self.at += 1;
                (1, None)
            }
            Some('?') => {
                self.at += 1;
                (0, Some(1))
            }
            Some('{') => match self.try_parse_brace() {
                Some(range) => range,
                None => return Ok(atom),
            },
            _ => return Ok(atom),
        };
        let greedy = if self.peek() == Some('?') {
            self.at += 1;
            false
        } else {
            // 💡 所有量指定子 *+ は最長として受ける
            if self.peek() == Some('+') {
                self.at += 1;
            }
            true
        };
        Ok(ReNode::Repeat { node: Box::new(atom), min, max, greedy })
    }

    // 💡 {n} {n,} {n,m} を読む。形が違えば None（リテラル扱い）
    fn try_parse_brace(&mut self) -> Option<(usize, Option<usize>)> {
        let mut i = self.at + 1;
        let read_number = |i: &mut usize| -> Option<usize> {
            let start = *i;
            let mut value = 0usize;
            while let Some(c) = self.chars.get(*i) {
                if let Some(d) = c.to_digit(10) {
                    value = value.saturating_mul(10).saturating_add(d as usize);
                    *i += 1;
                } else {
                    break;
                }
            }
            if *i == start {
                None
            } else {
                Some(value)
            }
        };
        let min = read_number(&mut i)?;
        let max = if self.chars.get(i) == Some(&',') {
            i += 1;
            match read_number(&mut i) {
                Some(n) => Some(n),
                None => None,
            }
        } else {
            Some(min)
        };
        if self.chars.get(i) != Some(&'}') {
            return None;
        }
        self.at = i + 1;
        Some((min, max))
    }

    // 💡 1要素を読む
    fn parse_atom(&mut self, flags: ReFlags) -> Result<ReNode, String> {
        match self.bump() {
            Some('(') => self.parse_group(flags),
            Some('[') => self.parse_class(flags),
            Some('.') => Ok(ReNode::AnyChar(flags.dotall)),
            Some('^') => Ok(ReNode::StartAnchor(flags.multiline)),
            Some('$') => Ok(ReNode::EndAnchor(flags.multiline)),
            Some('\\') => self.parse_escape(flags, false),
            Some(c) => Ok(ReNode::Char(c, flags.ignore_case)),
            None => Err("正規表現が途中で終わっています".to_string()),
        }
    }

    // 💡 グループを読む
    fn parse_group(&mut self, flags: ReFlags) -> Result<ReNode, String> {
        if self.peek() == Some('?') {
            self.at += 1;
            match self.peek() {
                Some(':') => {
                    self.at += 1;
                    let inner = self.parse_alt(flags)?;
                    self.expect_close()?;
                    return Ok(inner);
                }
                Some('=') => {
                    self.at += 1;
                    let inner = self.parse_alt(flags)?;
                    self.expect_close()?;
                    return Ok(ReNode::LookAhead(false, Box::new(inner)));
                }
                Some('!') => {
                    self.at += 1;
                    let inner = self.parse_alt(flags)?;
                    self.expect_close()?;
                    return Ok(ReNode::LookAhead(true, Box::new(inner)));
                }
                Some('P') => {
                    self.at += 1;
                    if self.peek() == Some('<') {
                        self.at += 1;
                        let name = self.read_until('>')?;
                        self.group_count += 1;
                        let index = self.group_count;
                        self.group_names.insert(name, index);
                        let inner = self.parse_alt(flags)?;
                        self.expect_close()?;
                        return Ok(ReNode::Group(Some(index), Box::new(inner)));
                    }
                    if self.peek() == Some('=') {
                        self.at += 1;
                        let name = self.read_until(')')?;
                        let index = self
                            .group_names
                            .get(&name)
                            .copied()
                            .ok_or("知らないグループ名です")?;
                        return Ok(ReNode::BackRef(index, flags.ignore_case));
                    }
                    return Err("正規表現のグループが正しくありません".to_string());
                }
                Some('<') => {
                    // 💡 (?<name>...) 名前付き、(?<= (?<! は後読みで未対応
                    let next = self.chars.get(self.at + 1).copied();
                    if next == Some('=') || next == Some('!') {
                        return Err("後読みは未対応です".to_string());
                    }
                    self.at += 1;
                    let name = self.read_until('>')?;
                    self.group_count += 1;
                    let index = self.group_count;
                    self.group_names.insert(name, index);
                    let inner = self.parse_alt(flags)?;
                    self.expect_close()?;
                    return Ok(ReNode::Group(Some(index), Box::new(inner)));
                }
                _ => {
                    // 💡 (?flags:...) 形式
                    let mut seen = String::new();
                    while let Some(c) = self.peek() {
                        if "imsxa-".contains(c) {
                            seen.push(c);
                            self.at += 1;
                        } else {
                            break;
                        }
                    }
                    if !seen.is_empty() && self.peek() == Some(':') {
                        self.at += 1;
                        let inner_flags = apply_re_flags(flags, &seen)?;
                        let inner = self.parse_alt(inner_flags)?;
                        self.expect_close()?;
                        return Ok(inner);
                    }
                    return Err("正規表現のグループが正しくありません".to_string());
                }
            }
        }
        self.group_count += 1;
        let index = self.group_count;
        let inner = self.parse_alt(flags)?;
        self.expect_close()?;
        Ok(ReNode::Group(Some(index), Box::new(inner)))
    }

    // 💡 閉じ括弧を消費する
    fn expect_close(&mut self) -> Result<(), String> {
        if self.bump() == Some(')') {
            Ok(())
        } else {
            Err("正規表現の括弧が閉じていません".to_string())
        }
    }

    // 💡 区切り文字まで読む
    fn read_until(&mut self, end: char) -> Result<String, String> {
        let mut out = String::new();
        loop {
            match self.bump() {
                Some(c) if c == end => return Ok(out),
                Some(c) => out.push(c),
                None => return Err("正規表現が途中で終わっています".to_string()),
            }
        }
    }

    // 💡 文字クラスを読む
    fn parse_class(&mut self, flags: ReFlags) -> Result<ReNode, String> {
        let negated = if self.peek() == Some('^') {
            self.at += 1;
            true
        } else {
            false
        };
        let mut ranges: Vec<(char, char)> = Vec::new();
        let mut kinds: Vec<(ReKind, bool)> = Vec::new();
        let mut first = true;
        loop {
            let Some(c) = self.peek() else {
                return Err("文字クラスが閉じていません".to_string());
            };
            if c == ']' && !first {
                self.at += 1;
                break;
            }
            first = false;
            // 💡 POSIXクラス [:alpha:] 等
            if c == '[' && self.chars.get(self.at + 1) == Some(&':') {
                if let Some(node) = self.try_parse_posix(&mut ranges, &mut kinds)
                {
                    let _ = node;
                    continue;
                }
            }
            let lo = self.parse_class_char(flags, &mut kinds)?;
            let Some(lo) = lo else { continue };
            // 💡 範囲 a-z（末尾の - はリテラル）
            if self.peek() == Some('-')
                && self.chars.get(self.at + 1).map_or(false, |next| *next != ']')
            {
                self.at += 1;
                let hi = self.parse_class_char(flags, &mut kinds)?;
                let Some(hi) = hi else {
                    return Err("文字クラスの範囲が正しくありません".to_string());
                };
                ranges.push((lo, hi));
            } else {
                ranges.push((lo, lo));
            }
        }
        Ok(ReNode::Class {
            negated,
            ranges,
            kinds,
            ignore_case: flags.ignore_case,
            ascii: flags.ascii,
        })
    }

    // 💡 POSIXクラスを範囲へ展開する
    fn try_parse_posix(
        &mut self,
        ranges: &mut Vec<(char, char)>,
        kinds: &mut Vec<(ReKind, bool)>,
    ) -> Option<()> {
        let rest: String = self.chars[self.at..].iter().collect();
        let end = rest.find(":]")?;
        let name = &rest[2..end];
        let (negated, name) = match name.strip_prefix('^') {
            Some(rest) => (true, rest),
            None => (false, name),
        };
        match name {
            "digit" => kinds.push((ReKind::Digit, negated)),
            "space" => kinds.push((ReKind::Space, negated)),
            "word" | "alnum" => kinds.push((ReKind::Word, negated)),
            "alpha" => {
                ranges.push(('a', 'z'));
                ranges.push(('A', 'Z'));
            }
            "lower" => ranges.push(('a', 'z')),
            "upper" => ranges.push(('A', 'Z')),
            "xdigit" => {
                ranges.push(('0', '9'));
                ranges.push(('a', 'f'));
                ranges.push(('A', 'F'));
            }
            _ => return None,
        }
        self.at += end + 2;
        Some(())
    }

    // 💡 文字クラス内の1文字（\d 等は kinds へ入れて None）
    fn parse_class_char(
        &mut self,
        flags: ReFlags,
        kinds: &mut Vec<(ReKind, bool)>,
    ) -> Result<Option<char>, String> {
        match self.bump() {
            Some('\\') => match self.parse_escape(flags, true)? {
                ReNode::Char(c, _) => Ok(Some(c)),
                ReNode::Class { kinds: inner, .. } => {
                    kinds.extend(inner);
                    Ok(None)
                }
                _ => Err("文字クラス内のエスケープが正しくありません".to_string()),
            },
            Some(c) => Ok(Some(c)),
            None => Err("文字クラスが閉じていません".to_string()),
        }
    }

    // 💡 エスケープを読む
    fn parse_escape(
        &mut self,
        flags: ReFlags,
        in_class: bool,
    ) -> Result<ReNode, String> {
        let Some(c) = self.bump() else {
            return Err("正規表現が途中で終わっています".to_string());
        };
        let kind_node = |kind: ReKind, negated: bool| ReNode::Class {
            negated: false,
            ranges: Vec::new(),
            kinds: vec![(kind, negated)],
            ignore_case: flags.ignore_case,
            ascii: flags.ascii,
        };
        match c {
            'd' => Ok(kind_node(ReKind::Digit, false)),
            'D' => Ok(kind_node(ReKind::Digit, true)),
            's' => Ok(kind_node(ReKind::Space, false)),
            'S' => Ok(kind_node(ReKind::Space, true)),
            'w' => Ok(kind_node(ReKind::Word, false)),
            'W' => Ok(kind_node(ReKind::Word, true)),
            'b' if !in_class => Ok(ReNode::WordBoundary(false)),
            'B' if !in_class => Ok(ReNode::WordBoundary(true)),
            'b' => Ok(ReNode::Char('\u{8}', flags.ignore_case)),
            'A' => Ok(ReNode::StartText),
            'Z' | 'z' => Ok(ReNode::EndText),
            'n' => Ok(ReNode::Char('\n', flags.ignore_case)),
            'r' => Ok(ReNode::Char('\r', flags.ignore_case)),
            't' => Ok(ReNode::Char('\t', flags.ignore_case)),
            'f' => Ok(ReNode::Char('\u{c}', flags.ignore_case)),
            'v' => Ok(ReNode::Char('\u{b}', flags.ignore_case)),
            'a' => Ok(ReNode::Char('\u{7}', flags.ignore_case)),
            'x' => {
                let value = self.read_hex(2)?;
                Ok(ReNode::Char(
                    char::from_u32(value).unwrap_or('\0'),
                    flags.ignore_case,
                ))
            }
            'u' => {
                let value = if self.peek() == Some('{') {
                    self.at += 1;
                    let text = self.read_until('}')?;
                    u32::from_str_radix(&text, 16)
                        .map_err(|_| "16進エスケープが正しくありません")?
                } else {
                    self.read_hex(4)?
                };
                Ok(ReNode::Char(
                    char::from_u32(value).unwrap_or('\0'),
                    flags.ignore_case,
                ))
            }
            'U' => {
                let value = self.read_hex(8)?;
                Ok(ReNode::Char(
                    char::from_u32(value).unwrap_or('\0'),
                    flags.ignore_case,
                ))
            }
            '1'..='9' if !in_class => Ok(ReNode::BackRef(
                c.to_digit(10).unwrap() as usize,
                flags.ignore_case,
            )),
            '0'..='7' => {
                // 💡 8進エスケープ（最大3桁）
                let mut value = c.to_digit(8).unwrap();
                for _ in 0..2 {
                    match self.peek().and_then(|next| next.to_digit(8)) {
                        Some(d) => {
                            value = value * 8 + d;
                            self.at += 1;
                        }
                        None => break,
                    }
                }
                Ok(ReNode::Char(
                    char::from_u32(value).unwrap_or('\0'),
                    flags.ignore_case,
                ))
            }
            // 💡 その他はリテラル（\. \+ \\ 等）
            _ => Ok(ReNode::Char(c, flags.ignore_case)),
        }
    }

    // 💡 16進数を桁数分読む
    fn read_hex(&mut self, digits: usize) -> Result<u32, String> {
        let mut value = 0u32;
        for _ in 0..digits {
            let Some(d) = self.peek().and_then(|c| c.to_digit(16)) else {
                return Err("16進エスケープが正しくありません".to_string());
            };
            value = value * 16 + d;
            self.at += 1;
        }
        Ok(value)
    }
}

// 💡 フラグ文字列を適用する（- の後は無効化）
fn apply_re_flags(flags: ReFlags, seen: &str) -> Result<ReFlags, String> {
    let mut flags = flags;
    let mut enable = true;
    for c in seen.chars() {
        if c == '-' {
            enable = false;
            continue;
        }
        match c {
            'i' => flags.ignore_case = enable,
            'm' => flags.multiline = enable,
            's' => flags.dotall = enable,
            'x' => flags.verbose = enable,
            'a' => flags.ascii = enable,
            'u' => flags.ascii = !enable,
            _ => return Err(format!("知らない正規表現フラグです: {c}")),
        }
    }
    Ok(flags)
}

// 💡 パターンをコンパイルする
fn re_compile(pattern: &str) -> Result<ReProg, String> {
    let mut parser = ReParser {
        chars: pattern.chars().collect(),
        at: 0,
        group_count: 0,
        group_names: PyHashMap::default(),
    };
    let root = parser.parse_alt(ReFlags::default())?;
    if parser.at < parser.chars.len() {
        return Err("正規表現に余分な文字があります".to_string());
    }
    Ok(ReProg {
        root,
        group_count: parser.group_count,
        group_names: parser.group_names,
    })
}

// 💡 文字種の判定
fn re_kind_matches(kind: ReKind, c: char, ascii: bool) -> bool {
    match kind {
        ReKind::Digit => {
            if ascii {
                c.is_ascii_digit()
            } else {
                // 💡 Pythonの \d は10進数字（Nd）。stdに無いため近似
                c.is_numeric()
            }
        }
        ReKind::Space => {
            if ascii {
                matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{b}' | '\u{c}')
            } else {
                c.is_whitespace()
            }
        }
        ReKind::Word => {
            if ascii {
                c.is_ascii_alphanumeric() || c == '_'
            } else {
                c.is_alphanumeric() || c == '_'
            }
        }
    }
}

// 💡 大文字小文字を無視した文字の等価
fn re_char_eq(a: char, b: char, ignore_case: bool) -> bool {
    if a == b {
        return true;
    }
    if !ignore_case {
        return false;
    }
    a.to_lowercase().eq(b.to_lowercase())
}

type ReCaps = Vec<Option<(usize, usize)>>;

// 💡 継続渡しで一致を探す。cont が true を返したら成功
fn re_match_node(
    node: &ReNode,
    text: &[char],
    pos: usize,
    caps: &mut ReCaps,
    cont: &mut dyn FnMut(&mut ReCaps, usize) -> bool,
) -> bool {
    match node {
        ReNode::Empty => cont(caps, pos),
        ReNode::Char(expected, ignore_case) => {
            pos < text.len()
                && re_char_eq(text[pos], *expected, *ignore_case)
                && cont(caps, pos + 1)
        }
        ReNode::AnyChar(dotall) => {
            pos < text.len()
                && (*dotall || text[pos] != '\n')
                && cont(caps, pos + 1)
        }
        ReNode::Class { negated, ranges, kinds, ignore_case, ascii } => {
            if pos >= text.len() {
                return false;
            }
            let c = text[pos];
            let in_range = |c: char| {
                ranges.iter().any(|(lo, hi)| *lo <= c && c <= *hi)
            };
            let mut matched = in_range(c)
                || kinds.iter().any(|(kind, kind_negated)| {
                    re_kind_matches(*kind, c, *ascii) != *kind_negated
                });
            if !matched && *ignore_case {
                for folded in c.to_lowercase().chain(c.to_uppercase()) {
                    if in_range(folded) {
                        matched = true;
                        break;
                    }
                }
            }
            matched != *negated && cont(caps, pos + 1)
        }
        ReNode::StartText => pos == 0 && cont(caps, pos),
        ReNode::EndText => pos == text.len() && cont(caps, pos),
        ReNode::StartAnchor(multiline) => {
            (pos == 0 || (*multiline && text[pos - 1] == '\n'))
                && cont(caps, pos)
        }
        ReNode::EndAnchor(multiline) => {
            // 💡 $ は末尾か末尾改行の前（multiline では各行末）
            let at_end = pos == text.len()
                || (pos + 1 == text.len() && text[pos] == '\n');
            let at_line_end = *multiline
                && pos < text.len()
                && text[pos] == '\n';
            (at_end || at_line_end) && cont(caps, pos)
        }
        ReNode::WordBoundary(negated) => {
            let before = pos > 0
                && re_kind_matches(ReKind::Word, text[pos - 1], false);
            let after = pos < text.len()
                && re_kind_matches(ReKind::Word, text[pos], false);
            (before != after) != *negated && cont(caps, pos)
        }
        ReNode::Group(index, inner) => {
            let saved = index.map(|i| caps[i]);
            let matched = re_match_node(inner, text, pos, caps, &mut |caps, end| {
                let previous = index.map(|i| {
                    let previous = caps[i];
                    caps[i] = Some((pos, end));
                    previous
                });
                if cont(caps, end) {
                    true
                } else {
                    if let (Some(i), Some(previous)) = (index, previous) {
                        caps[*i] = previous;
                    }
                    false
                }
            });
            if !matched {
                if let (Some(i), Some(saved)) = (index, saved) {
                    caps[*i] = saved;
                }
            }
            matched
        }
        ReNode::Alt(branches) => {
            for branch in branches {
                let snapshot = caps.clone();
                if re_match_node(branch, text, pos, caps, cont) {
                    return true;
                }
                *caps = snapshot;
            }
            false
        }
        ReNode::Concat(nodes) => re_match_concat(nodes, 0, text, pos, caps, cont),
        ReNode::Repeat { node: inner, min, max, greedy } => re_match_repeat(
            inner, *min, *max, *greedy, 0, text, pos, caps, cont,
        ),
        ReNode::BackRef(index, ignore_case) => {
            let Some(Some((start, end))) = caps.get(*index).copied() else {
                return false;
            };
            let len = end - start;
            if pos + len > text.len() {
                return false;
            }
            let matched = (0..len).all(|i| {
                re_char_eq(text[pos + i], text[start + i], *ignore_case)
            });
            matched && cont(caps, pos + len)
        }
        ReNode::LookAhead(negated, inner) => {
            let snapshot = caps.clone();
            let found = re_match_node(inner, text, pos, caps, &mut |_, _| true);
            if found == *negated {
                *caps = snapshot;
                false
            } else {
                if *negated {
                    *caps = snapshot;
                }
                cont(caps, pos)
            }
        }
    }
}

// 💡 連接の残りを順に照合する
fn re_match_concat(
    nodes: &[ReNode],
    index: usize,
    text: &[char],
    pos: usize,
    caps: &mut ReCaps,
    cont: &mut dyn FnMut(&mut ReCaps, usize) -> bool,
) -> bool {
    if index >= nodes.len() {
        return cont(caps, pos);
    }
    re_match_node(&nodes[index], text, pos, caps, &mut |caps, next| {
        re_match_concat(nodes, index + 1, text, next, caps, cont)
    })
}

// 💡 量指定子の照合（最長優先/最短優先）
#[allow(clippy::too_many_arguments)]
fn re_match_repeat(
    inner: &ReNode,
    min: usize,
    max: Option<usize>,
    greedy: bool,
    count: usize,
    text: &[char],
    pos: usize,
    caps: &mut ReCaps,
    cont: &mut dyn FnMut(&mut ReCaps, usize) -> bool,
) -> bool {
    let can_more = max.map_or(true, |max| count < max);
    let try_more = |caps: &mut ReCaps,
                    cont: &mut dyn FnMut(&mut ReCaps, usize) -> bool|
     -> bool {
        if !can_more {
            return false;
        }
        let snapshot = caps.clone();
        let matched = re_match_node(inner, text, pos, caps, &mut |caps, next| {
            if next == pos {
                // 💡 空一致では進まない。最小回数を満たせば先へ進む
                if count + 1 >= min {
                    cont(caps, next)
                } else {
                    false
                }
            } else {
                re_match_repeat(
                    inner,
                    min,
                    max,
                    greedy,
                    count + 1,
                    text,
                    next,
                    caps,
                    cont,
                )
            }
        });
        if !matched {
            *caps = snapshot;
        }
        matched
    };
    if greedy {
        try_more(caps, cont) || (count >= min && cont(caps, pos))
    } else {
        (count >= min && cont(caps, pos)) || try_more(caps, cont)
    }
}

// 💡 開始位置を固定して照合する。end_condition が末端の条件
fn re_search_from(
    prog: &ReProg,
    text: &[char],
    start: usize,
    anchored: bool,
    full: bool,
) -> Option<(usize, usize, ReCaps)> {
    let mut begin = start;
    loop {
        let mut caps: ReCaps = vec![None; prog.group_count + 1];
        let mut found_end: Option<usize> = None;
        let matched = re_match_node(
            &prog.root,
            text,
            begin,
            &mut caps,
            &mut |_, end| {
                if full && end != text.len() {
                    false
                } else {
                    found_end = Some(end);
                    true
                }
            },
        );
        if matched {
            let end = found_end.unwrap();
            caps[0] = Some((begin, end));
            return Some((begin, end, caps));
        }
        if anchored || begin >= text.len() {
            return None;
        }
        begin += 1;
    }
}

// 💡 パターンをコンパイルして Regex 値にする
pub fn py_compile_regex(pattern: &str) -> PyValue {
    match re_compile(pattern) {
        Ok(prog) => PyValue::Regex(Rc::new(PyRegex {
            pattern: pattern.to_string(),
            prog: Rc::new(prog),
        })),
        Err(_) => py_raise_exc(
            "error",
            format!("正規表現が正しくありません: {pattern}"),
        ),
    }
}

// 💡 捕捉結果を Match 値にする
fn py_match_value(
    text: &[char],
    caps: &ReCaps,
    group_count: usize,
) -> PyValue {
    let mut groups = Vec::with_capacity(group_count + 1);
    for i in 0..=group_count {
        match caps.get(i).copied().flatten() {
            Some((start, end)) => {
                groups.push(text[start..end].iter().collect())
            }
            None => groups.push(String::new()),
        }
    }
    PyValue::Match(Rc::new(PyMatch {
        text: text.iter().collect(),
        groups,
    }))
}

// 💡 match / fullmatch / search の実行
fn py_regex_run(regex: &PyRegex, mode: &str, text: &str) -> PyValue {
    let chars: Vec<char> = text.chars().collect();
    let anchored = mode != "search";
    let full = mode == "fullmatch";
    match re_search_from(&regex.prog, &chars, 0, anchored, full) {
        Some((_, _, caps)) => {
            py_match_value(&chars, &caps, regex.prog.group_count)
        }
        None => py_nil(),
    }
}

// 💡 非重複の一致を全て集める（空一致の扱いはPythonと同じ）
fn py_regex_find_all(
    regex: &PyRegex,
    text: &[char],
) -> Vec<(usize, usize, ReCaps)> {
    let mut out = Vec::new();
    let mut start = 0;
    while start <= text.len() {
        let Some((begin, end, caps)) =
            re_search_from(&regex.prog, text, start, false, false)
        else {
            break;
        };
        out.push((begin, end, caps));
        start = if end == begin { end + 1 } else { end };
    }
    out
}

// 💡 正規表現で分割する（捕捉グループも残す）
fn py_regex_split(regex: &PyRegex, text: &str, max_split: PyValue) -> PyValue {
    let max_split = py_int_value(&max_split).unwrap_or(0);
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<PyValue> = Vec::new();
    let mut last = 0;
    let mut splits = 0;
    let mut start = 0;
    while start <= chars.len() {
        if max_split > 0 && splits >= max_split {
            break;
        }
        let Some((begin, end, caps)) =
            re_search_from(&regex.prog, &chars, start, false, false)
        else {
            break;
        };
        out.push(py_string(chars[last..begin].iter().collect()));
        for i in 1..=regex.prog.group_count {
            match caps.get(i).copied().flatten() {
                Some((group_start, group_end)) => out.push(py_string(
                    chars[group_start..group_end].iter().collect(),
                )),
                None => out.push(py_nil()),
            }
        }
        splits += 1;
        last = end;
        start = if end == begin { end + 1 } else { end };
    }
    out.push(py_string(chars[last..].iter().collect()));
    py_list_of(out)
}

// 💡 置換文字列の後方参照（\1・\g<name>）を展開する
fn py_regex_expand_repl(
    regex: &PyRegex,
    repl: &str,
    text: &[char],
    caps: &ReCaps,
) -> String {
    let group_text = |index: usize| -> String {
        match caps.get(index).copied().flatten() {
            Some((start, end)) => text[start..end].iter().collect(),
            None => String::new(),
        }
    };
    let mut out = String::new();
    let mut chars = repl.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some(d) if d.is_ascii_digit() && d != '0' => {
                out.push_str(&group_text(d.to_digit(10).unwrap() as usize));
            }
            Some('g') => {
                if chars.next() == Some('<') {
                    let mut name = String::new();
                    for next in chars.by_ref() {
                        if next == '>' {
                            break;
                        }
                        name.push(next);
                    }
                    let index = name
                        .parse::<usize>()
                        .ok()
                        .or_else(|| regex.prog.group_names.get(&name).copied())
                        .unwrap_or(0);
                    out.push_str(&group_text(index));
                } else {
                    out.push_str("\\g");
                }
            }
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

// 💡 正規表現で置き換える（\1 形式の後方参照に対応）
fn py_regex_sub(
    regex: &PyRegex,
    repl: &str,
    text: &str,
    count: PyValue,
) -> PyValue {
    let count = py_int_value(&count).unwrap_or(0);
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut last = 0;
    let mut done = 0;
    for (begin, end, caps) in py_regex_find_all(regex, &chars) {
        if count > 0 && done >= count {
            break;
        }
        out.extend(&chars[last..begin]);
        out.push_str(&py_regex_expand_repl(regex, repl, &chars, &caps));
        last = end;
        done += 1;
    }
    out.extend(&chars[last..]);
    py_string(out)
}

// 💡 コンパイル済み正規表現のメソッド
fn py_regex_method(regex: &Rc<PyRegex>, name: &str) -> PyValue {
    match name {
        "match" | "fullmatch" | "search" => {
            let regex = regex.clone();
            let mode = name.to_string();
            py_func_closure(
                name,
                Rc::new(move |_, pos, kw| {
                    py_regex_run(
                        &regex,
                        &mode,
                        &py_str_of(py_pos(pos, kw, 0, "text", py_missing())),
                    )
                }),
            )
        }
        "split" => {
            let regex = regex.clone();
            py_func_closure(
                name,
                Rc::new(move |_, pos, kw| {
                    py_regex_split(
                        &regex,
                        &py_str_of(py_pos(pos, kw, 0, "text", py_missing())),
                        py_pos(pos, kw, 1, "maxsplit", py_int(0)),
                    )
                }),
            )
        }
        "sub" => {
            let regex = regex.clone();
            py_func_closure(
                name,
                Rc::new(move |_, pos, kw| {
                    py_regex_sub(
                        &regex,
                        &py_str_of(py_pos(pos, kw, 0, "repl", py_missing())),
                        &py_str_of(py_pos(pos, kw, 1, "text", py_missing())),
                        py_pos(pos, kw, 2, "count", py_int(0)),
                    )
                }),
            )
        }
        "findall" => {
            let regex = regex.clone();
            py_func_closure(
                name,
                Rc::new(move |_, pos, kw| {
                    let text =
                        py_str_of(py_pos(pos, kw, 0, "text", py_missing()));
                    let chars: Vec<char> = text.chars().collect();
                    let mut out = Vec::new();
                    for (_, _, caps) in py_regex_find_all(&regex, &chars) {
                        let group = |index: usize| -> String {
                            match caps.get(index).copied().flatten() {
                                Some((start, end)) => {
                                    chars[start..end].iter().collect()
                                }
                                None => String::new(),
                            }
                        };
                        if regex.prog.group_count == 0 {
                            out.push(py_string(group(0)));
                        } else if regex.prog.group_count == 1 {
                            out.push(py_string(group(1)));
                        } else {
                            out.push(py_tuple_of(
                                (1..=regex.prog.group_count)
                                    .map(|i| py_string(group(i)))
                                    .collect(),
                            ));
                        }
                    }
                    py_list_of(out)
                }),
            )
        }
        "pattern" => py_string(regex.pattern.clone()),
        _ => py_raise_exc(
            "AttributeError",
            format!("正規表現に {name} はありません"),
        ),
    }
}

// 💡 マッチ結果のメソッド
fn py_match_method(matched: &Rc<PyMatch>, name: &str) -> PyValue {
    match name {
        "group" => {
            let matched = matched.clone();
            py_func_closure(
                name,
                Rc::new(move |_, pos, _| {
                    let index = if pos.is_empty() {
                        0
                    } else {
                        py_int_value(&pos[0]).unwrap_or(0)
                    };
                    if index < 0 || index as usize >= matched.groups.len() {
                        py_raise_exc(
                            "IndexError",
                            "no such group".to_string(),
                        );
                    }
                    py_string(matched.groups[index as usize].clone())
                }),
            )
        }
        "groups" => {
            let matched = matched.clone();
            py_func_closure(
                name,
                Rc::new(move |_, _, _| {
                    py_tuple_of(
                        matched.groups[1..]
                            .iter()
                            .map(|group| py_string(group.clone()))
                            .collect(),
                    )
                }),
            )
        }
        _ => py_raise_exc(
            "AttributeError",
            format!("マッチ結果に {name} はありません"),
        ),
    }
}

// 📌 文字列メソッド
fn py_string_method(text: PyStr, name: &str) -> PyValue {
    let str_arg = |pos: &[PyValue], kw: &PyValue, index: usize| -> String {
        py_str_of(py_pos(pos, kw, index, "value", py_missing()))
    };
    match name {
        "strip" | "lstrip" | "rstrip" => {
            let mode = name.to_string();
            py_func_closure(
                name,
                Rc::new(move |_, pos, _| {
                    let chars = if !pos.is_empty()
                        && !matches!(pos[0], PyValue::Nil)
                    {
                        py_str_of(pos[0].clone())
                    } else {
                        String::new()
                    };
                    let trim = |r: char| {
                        if chars.is_empty() {
                            r.is_whitespace()
                        } else {
                            chars.contains(r)
                        }
                    };
                    let out = match mode.as_str() {
                        "strip" => text.trim_matches(trim),
                        "lstrip" => text.trim_start_matches(trim),
                        _ => text.trim_end_matches(trim),
                    };
                    py_string(out.to_string())
                }),
            )
        }
        "lower" => py_func_closure(
            name,
            Rc::new(move |_, _, _| py_string(text.to_lowercase())),
        ),
        "upper" => py_func_closure(
            name,
            Rc::new(move |_, _, _| py_string(text.to_uppercase())),
        ),
        "title" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                // 💡 単語の頭だけ大文字にする（Go版 strings.Title 相当）
                let lowered = text.to_lowercase();
                let mut out = String::new();
                let mut previous_is_letter = false;
                for r in lowered.chars() {
                    if r.is_alphabetic() && !previous_is_letter {
                        out.extend(r.to_uppercase());
                    } else {
                        out.push(r);
                    }
                    previous_is_letter = r.is_alphabetic();
                }
                py_string(out)
            }),
        ),
        "capitalize" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                let lowered = text.to_lowercase();
                let mut chars = lowered.chars();
                match chars.next() {
                    Some(first) => py_string(
                        first.to_uppercase().collect::<String>()
                            + chars.as_str(),
                    ),
                    None => py_str_lit(""),
                }
            }),
        ),
        "startswith" | "endswith" => {
            let is_start = name == "startswith";
            py_func_closure(
                name,
                Rc::new(move |_, pos, _| {
                    for prefix in py_iter_or_single(&pos[0]) {
                        let candidate = py_str_of(prefix);
                        if is_start && text.starts_with(&candidate) {
                            return py_bool(true);
                        }
                        if !is_start && text.ends_with(&candidate) {
                            return py_bool(true);
                        }
                    }
                    py_bool(false)
                }),
            )
        }
        "replace" => py_func_closure(
            name,
            Rc::new(move |_, pos, kw| {
                let count = if pos.len() > 2 {
                    py_int_value(&pos[2]).unwrap_or(-1)
                } else {
                    -1
                };
                py_string(py_string_replace(
                    &text,
                    &str_arg(pos, kw, 0),
                    &str_arg(pos, kw, 1),
                    count,
                ))
            }),
        ),
        "split" | "rsplit" => {
            let mode = name.to_string();
            py_func_closure(
                name,
                Rc::new(move |_, pos, kw| {
                    py_string_split(&text, &mode, pos, kw)
                }),
            )
        }
        "join" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                let mut out = String::new();
                for (i, item) in py_iter_of(&pos[0]).enumerate() {
                    if i > 0 {
                        out.push_str(&text);
                    }
                    py_push_str_of(&mut out, &item);
                }
                py_string(out)
            }),
        ),
        "isdigit" | "isalpha" | "isalnum" | "isspace" | "isupper"
        | "islower" => {
            let kind = match name {
                "isdigit" => 0,
                "isalpha" => 1,
                "isalnum" => 2,
                "isspace" => 3,
                "isupper" => 4,
                _ => 5,
            };
            py_func_closure(
                name,
                Rc::new(move |_, _, _| {
                    py_bool(py_str_pred_text(&text, kind))
                }),
            )
        }
        "removeprefix" => py_func_closure(
            name,
            Rc::new(move |_, pos, kw| {
                let prefix = str_arg(pos, kw, 0);
                py_string(
                    text.strip_prefix(&prefix).unwrap_or(&text).to_string(),
                )
            }),
        ),
        "removesuffix" => py_func_closure(
            name,
            Rc::new(move |_, pos, kw| {
                let suffix = str_arg(pos, kw, 0);
                py_string(
                    text.strip_suffix(&suffix).unwrap_or(&text).to_string(),
                )
            }),
        ),
        "count" => py_func_closure(
            name,
            Rc::new(move |_, pos, kw| {
                py_int(py_string_count(&text, &str_arg(pos, kw, 0)))
            }),
        ),
        "find" | "index" | "rfind" | "rindex" => {
            let mode = name.to_string();
            py_func_closure(
                name,
                Rc::new(move |_, pos, kw| {
                    py_string_find(&text, &str_arg(pos, kw, 0), &mode)
                }),
            )
        }
        "partition" | "rpartition" => {
            let is_right = name == "rpartition";
            py_func_closure(
                name,
                Rc::new(move |_, pos, kw| {
                    let sep = str_arg(pos, kw, 0);
                    let at = if is_right {
                        text.rfind(&sep)
                    } else {
                        text.find(&sep)
                    };
                    match at {
                        Some(at) => py_tuple_of(vec![
                            py_string(text[..at].to_string()),
                            py_string(sep.clone()),
                            py_string(text[at + sep.len()..].to_string()),
                        ]),
                        None => {
                            if is_right {
                                py_tuple_of(vec![
                                    py_str_lit(""),
                                    py_str_lit(""),
                                    py_string(text.to_string()),
                                ])
                            } else {
                                py_tuple_of(vec![
                                    py_string(text.to_string()),
                                    py_str_lit(""),
                                    py_str_lit(""),
                                ])
                            }
                        }
                    }
                }),
            )
        }
        "zfill" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                let width = py_int_value(&pos[0]).unwrap_or(0);
                let mut out = text.to_string();
                while (out.chars().count() as i64) < width {
                    out = format!("0{out}");
                }
                py_string(out)
            }),
        ),
        "format" => py_func_closure(
            name,
            Rc::new(move |_, pos, kw| {
                py_string(py_string_format(&text, pos, kw))
            }),
        ),
        _ => py_raise_exc(
            "AttributeError",
            format!("文字列に {name} はありません"),
        ),
    }
}

// 💡 文字種判定の本体（kind: 0:isdigit 1:isalpha 2:isalnum
// 💡 3:isspace 4:isupper 5:islower）
fn py_str_pred_text(text: &str, kind: i64) -> bool {
    if text.is_empty() {
        return false;
    }
    // 💡 isupper/islower は英字が1つ以上あることも要る（Pythonと同じ）
    let mut has_letter = false;
    for r in text.chars() {
        // 💡 ASCIIは表引きなしで判定する（字句解析の1文字判定用）
        let (alpha, ok) = if r.is_ascii() {
            let alpha = r.is_ascii_alphabetic();
            let ok = match kind {
                0 => r.is_ascii_digit(),
                1 => alpha,
                2 => r.is_ascii_alphanumeric(),
                3 => matches!(
                    r,
                    ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c'
                ),
                4 => !alpha || r.is_ascii_uppercase(),
                _ => !alpha || r.is_ascii_lowercase(),
            };
            (alpha, ok)
        } else {
            let alpha = r.is_alphabetic();
            let ok = match kind {
                // 💡 Pythonの isdigit は10進数字中心。stdに無いため近似
                0 => r.is_numeric(),
                1 => alpha,
                2 => r.is_alphanumeric(),
                3 => r.is_whitespace(),
                4 => !alpha || r.is_uppercase(),
                _ => !alpha || r.is_lowercase(),
            };
            (alpha, ok)
        };
        if alpha {
            has_letter = true;
        }
        if !ok {
            return false;
        }
    }
    if matches!(kind, 4 | 5) {
        return has_letter;
    }
    true
}

// 💡 文字列の置き換え（count が負なら全て）
fn py_string_replace(
    text: &str,
    old: &str,
    new_text: &str,
    count: i64,
) -> String {
    if count < 0 {
        return text.replace(old, new_text);
    }
    text.replacen(old, new_text, count as usize)
}

// 💡 部分文字列の出現回数（重なりは数えない）
fn py_string_count(text: &str, sub: &str) -> i64 {
    if sub.is_empty() {
        return text.chars().count() as i64 + 1;
    }
    text.matches(sub).count() as i64
}

// 💡 部分文字列の位置（文字単位）
fn py_string_find(text: &str, sub: &str, mode: &str) -> PyValue {
    let at = if mode.starts_with('r') {
        text.rfind(sub)
    } else {
        text.find(sub)
    };
    match at {
        Some(at) => py_int(text[..at].chars().count() as i64),
        None => {
            if mode.contains("index") {
                py_raise_exc("ValueError", "substring not found".to_string())
            } else {
                py_int(-1)
            }
        }
    }
}

// 💡 タプルか単一値かを並びに開く
fn py_iter_or_single(value: &PyValue) -> Vec<PyValue> {
    match value {
        PyValue::Tuple(items) => (**items).clone(),
        _ => vec![value.clone()],
    }
}

// 💡 文字列の分割（区切りなしは空白区切り）
fn py_string_split(
    text: &str,
    name: &str,
    pos: &[PyValue],
    _kw: &PyValue,
) -> PyValue {
    let mut max_split: i64 = -1;
    if pos.len() > 1 && !matches!(pos[1], PyValue::Nil) {
        max_split = py_int_value(&pos[1]).unwrap_or(-1);
    }
    let parts: Vec<PyValue> =
        if pos.is_empty() || matches!(pos[0], PyValue::Nil) {
            let fields: Vec<&str> = text.split_whitespace().collect();
            if max_split < 0 || fields.len() as i64 <= max_split {
                fields.iter().map(|part| py_intern_str(part)).collect()
            } else if name == "split" {
                let mut parts = Vec::new();
                let mut rest = text.trim_start();
                for _ in 0..max_split {
                    let at = rest.find(char::is_whitespace).unwrap();
                    parts.push(py_intern_str(&rest[..at]));
                    rest = rest[at..].trim_start();
                }
                parts.push(py_intern_str(rest));
                parts
            } else {
                let keep = fields.len() - max_split as usize;
                let mut parts: Vec<PyValue> = fields[..keep]
                    .iter()
                    .map(|part| py_intern_str(part))
                    .collect();
                parts.push(py_string(fields[keep..].join(" ")));
                parts
            }
        } else {
            let sep = py_str_cow(&pos[0]);
            if sep.is_empty() {
                py_raise_exc("ValueError", "empty separator".to_string());
            }
            if max_split < 0 {
                text.split(&*sep).map(py_intern_str).collect()
            } else if name == "split" {
                text.splitn(max_split as usize + 1, &*sep)
                    .map(py_intern_str)
                    .collect()
            } else {
                let all: Vec<&str> = text.split(&*sep).collect();
                if all.len() as i64 <= max_split + 1 {
                    all.iter().map(|part| py_intern_str(part)).collect()
                } else {
                    let keep = all.len() - max_split as usize;
                    let mut parts =
                        vec![py_string(all[..keep].join(&sep))];
                    parts.extend(
                        all[keep..]
                            .iter()
                            .map(|part| py_intern_str(part)),
                    );
                    parts
                }
            }
        };
    py_list_of(parts)
}

// 💡 文字列の format（{} と {0} と {name} 程度）
fn py_string_format(format: &str, pos: &[PyValue], kw: &PyValue) -> String {
    let mut out = String::new();
    let mut auto_index = 0;
    let mut rest = format;
    while let Some(at) = rest.find(['{', '}']) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(stripped) = rest.strip_prefix("{{") {
            out.push('{');
            rest = stripped;
            continue;
        }
        if let Some(stripped) = rest.strip_prefix("}}") {
            out.push('}');
            rest = stripped;
            continue;
        }
        if !rest.starts_with('{') {
            out.push('}');
            rest = &rest[1..];
            continue;
        }
        let Some(end) = rest.find('}') else {
            out.push_str(rest);
            return out;
        };
        let field = &rest[1..end];
        // 💡 書式指定 {0:.2f} と変換 {!r} にも対応する
        let (field, spec) = match field.split_once(':') {
            Some((field, spec)) => (field, spec),
            None => (field, ""),
        };
        let (field, conversion) = match field.split_once('!') {
            Some((field, conversion)) => (field, conversion),
            None => (field, ""),
        };
        let value = if field.is_empty() {
            let value = pos.get(auto_index).cloned().unwrap_or(PyValue::Nil);
            auto_index += 1;
            value
        } else if let Ok(index) = field.parse::<usize>() {
            pos.get(index).cloned().unwrap_or(PyValue::Nil)
        } else {
            py_kw_get(kw, field).unwrap_or(PyValue::Nil)
        };
        if conversion == "r" {
            out.push_str(&py_repr(value));
        } else if spec.is_empty() {
            out.push_str(&py_str_of(value));
        } else {
            out.push_str(&py_format_spec(value, spec));
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

// 📌 リストのメソッド
fn py_list_method(
    list: Rc<RefCell<Vec<PyValue>>>,
    name: &str,
) -> PyValue {
    match name {
        "append" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                list.borrow_mut().push(pos[0].clone());
                py_nil()
            }),
        ),
        "extend" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                list.borrow_mut().extend(py_iter(&pos[0]));
                py_nil()
            }),
        ),
        "insert" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                py_list_insert(&list, &pos[0], pos[1].clone());
                py_nil()
            }),
        ),
        "pop" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                py_list_pop(&list, pos.first())
            }),
        ),
        "remove" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                py_list_remove(&list, &pos[0]);
                py_nil()
            }),
        ),
        "clear" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                list.borrow_mut().clear();
                py_nil()
            }),
        ),
        "sort" => py_func_closure(
            name,
            Rc::new(move |_, _, kw| {
                let key_fn = py_kw_get(kw, "key");
                let reverse = py_kw_get(kw, "reverse")
                    .map(|value| py_truthy(&value))
                    .unwrap_or(false);
                let items = list.borrow().clone();
                *list.borrow_mut() = py_sorted(items, key_fn, reverse);
                py_nil()
            }),
        ),
        "reverse" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                list.borrow_mut().reverse();
                py_nil()
            }),
        ),
        "count" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                py_int(py_count_items(&list.borrow(), &pos[0]))
            }),
        ),
        "index" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                py_index_of_items(&list.borrow(), &pos[0], "list")
            }),
        ),
        "copy" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                PyValue::List(Rc::new(RefCell::new(list.borrow().clone())))
            }),
        ),
        _ => py_raise_exc(
            "AttributeError",
            format!("リストに {name} はありません"),
        ),
    }
}

// 💡 リストへ挿入する
fn py_list_insert(
    list: &Rc<RefCell<Vec<PyValue>>>,
    index: &PyValue,
    item: PyValue,
) {
    let mut at = py_int_value(index).unwrap_or(0);
    let len = list.borrow().len() as i64;
    if at < 0 {
        at += len;
    }
    let at = at.clamp(0, len) as usize;
    list.borrow_mut().insert(at, item);
}

// 💡 リストから取り出す
fn py_list_pop(
    list: &Rc<RefCell<Vec<PyValue>>>,
    index: Option<&PyValue>,
) -> PyValue {
    if list.borrow().is_empty() {
        py_raise_exc("IndexError", "pop from empty list".to_string());
    }
    let at = match index {
        Some(index) => py_index_int(index, list.borrow().len()),
        None => list.borrow().len() - 1,
    };
    list.borrow_mut().remove(at)
}

// 💡 リストから消す
fn py_list_remove(list: &Rc<RefCell<Vec<PyValue>>>, item: &PyValue) {
    let at = list
        .borrow()
        .iter()
        .position(|entry| py_eq_ref(entry, item));
    match at {
        Some(at) => {
            list.borrow_mut().remove(at);
        }
        None => py_raise_exc(
            "ValueError",
            "list.remove(x): x not in list".to_string(),
        ),
    }
}

// 💡 並びの中の出現回数
fn py_count_items(items: &[PyValue], item: &PyValue) -> i64 {
    items
        .iter()
        .filter(|entry| py_eq_ref(entry, item))
        .count() as i64
}

// 💡 並びの中の位置
fn py_index_of_items(
    items: &[PyValue],
    item: &PyValue,
    kind: &str,
) -> PyValue {
    match items
        .iter()
        .position(|entry| py_eq_ref(entry, item))
    {
        Some(at) => py_int(at as i64),
        None => py_raise_exc(
            "ValueError",
            if kind == "tuple" {
                "tuple.index(x): x not in tuple".to_string()
            } else {
                "value is not in list".to_string()
            },
        ),
    }
}

// 💡 タプルのメソッド
fn py_tuple_method(items: Rc<Vec<PyValue>>, name: &str) -> PyValue {
    match name {
        "count" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| py_int(py_count_items(&items, &pos[0]))),
        ),
        "index" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                py_index_of_items(&items, &pos[0], "tuple")
            }),
        ),
        _ => py_raise_exc(
            "AttributeError",
            format!("タプルに {name} はありません"),
        ),
    }
}

// 📌 辞書のメソッド
fn py_dict_method(dict: Rc<RefCell<PyDict>>, name: &str) -> PyValue {
    match name {
        "get" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                match dict.borrow().get(&pos[0]) {
                    Some(value) => value,
                    None => {
                        if pos.len() > 1 {
                            pos[1].clone()
                        } else {
                            py_nil()
                        }
                    }
                }
            }),
        ),
        "keys" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                py_list_of(dict.borrow().keys.clone())
            }),
        ),
        "values" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                py_list_of(dict.borrow().values.clone())
            }),
        ),
        "items" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                let dict = dict.borrow();
                py_list_of(
                    dict.keys
                        .iter()
                        .enumerate()
                        .map(|(i, key)| {
                            py_tuple_of(vec![
                                key.clone(),
                                dict.values[i].clone(),
                            ])
                        })
                        .collect(),
                )
            }),
        ),
        "setdefault" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                if let Some(value) = dict.borrow().get(&pos[0]) {
                    return value;
                }
                let def = if pos.len() > 1 {
                    pos[1].clone()
                } else {
                    py_nil()
                };
                dict.borrow_mut().set(pos[0].clone(), def.clone());
                def
            }),
        ),
        "update" => py_func_closure(
            name,
            Rc::new(move |_, pos, kw| {
                py_dict_update(&dict, pos.first(), kw);
                py_nil()
            }),
        ),
        "pop" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                let value = dict.borrow().get(&pos[0]);
                match value {
                    Some(value) => {
                        dict.borrow_mut().del(&pos[0]);
                        value
                    }
                    None => {
                        if pos.len() > 1 {
                            pos[1].clone()
                        } else {
                            py_panic_exc("KeyError", vec![pos[0].clone()])
                        }
                    }
                }
            }),
        ),
        "clear" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                dict.borrow_mut().clear();
                py_nil()
            }),
        ),
        "copy" => py_func_closure(
            name,
            Rc::new(move |_, _, _| py_dict_copy(&dict)),
        ),
        _ => py_raise_exc(
            "AttributeError",
            format!("辞書に {name} はありません"),
        ),
    }
}

// 💡 辞書を更新する
fn py_dict_update(
    dict: &Rc<RefCell<PyDict>>,
    source: Option<&PyValue>,
    kw: &PyValue,
) {
    if let Some(source) = source {
        match source {
            PyValue::Dict(other) => {
                let other = other.borrow();
                for (i, key) in other.keys.iter().enumerate() {
                    dict.borrow_mut().set(key.clone(), other.values[i].clone());
                }
            }
            _ => {
                for pair in py_iter(source) {
                    let items = py_iter(&pair);
                    dict.borrow_mut().set(items[0].clone(), items[1].clone());
                }
            }
        }
    }
    py_kw_each(kw, |name, value| {
        dict.borrow_mut().set(py_intern_str(name), value.clone());
    });
}

// 💡 辞書を複製する
fn py_dict_copy(dict: &Rc<RefCell<PyDict>>) -> PyValue {
    let dict = dict.borrow();
    let mut out = PyDict::with_capacity(dict.keys.len());
    out.keys = dict.keys.clone();
    out.values = dict.values.clone();
    if out.keys.len() > PY_CONTAINER_MAP_THRESHOLD {
        out.rebuild_index();
    }
    PyValue::Dict(Rc::new(RefCell::new(out)))
}

// 📌 集合のメソッド
fn py_set_method(set: Rc<RefCell<PySet>>, name: &str) -> PyValue {
    match name {
        "add" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                set.borrow_mut().add(pos[0].clone());
                py_nil()
            }),
        ),
        "update" => py_func_closure(
            name,
            Rc::new(move |_, pos, _| {
                for arg in pos {
                    for item in py_iter(arg) {
                        set.borrow_mut().add(item);
                    }
                }
                py_nil()
            }),
        ),
        "discard" | "remove" => {
            let is_remove = name == "remove";
            py_func_closure(
                name,
                Rc::new(move |_, pos, _| {
                    if !set.borrow_mut().remove(&pos[0]) && is_remove {
                        py_panic_exc("KeyError", vec![pos[0].clone()]);
                    }
                    py_nil()
                }),
            )
        }
        "clear" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                set.borrow_mut().clear();
                py_nil()
            }),
        ),
        "union" | "intersection" | "difference" => {
            let mode = name.to_string();
            py_func_closure(
                name,
                Rc::new(move |_, pos, _| {
                    let other = py_set_of(py_iter(&pos[0]));
                    let PyValue::Set(other) = other else {
                        unreachable!()
                    };
                    let out = Rc::new(RefCell::new(PySet::new()));
                    let set = set.borrow();
                    let other = other.borrow();
                    match mode.as_str() {
                        "union" => {
                            for item in
                                set.items.iter().chain(other.items.iter())
                            {
                                out.borrow_mut().add(item.clone());
                            }
                        }
                        "intersection" => {
                            for item in &set.items {
                                if other.has(item) {
                                    out.borrow_mut().add(item.clone());
                                }
                            }
                        }
                        _ => {
                            for item in &set.items {
                                if !other.has(item) {
                                    out.borrow_mut().add(item.clone());
                                }
                            }
                        }
                    }
                    PyValue::Set(out)
                }),
            )
        }
        "issubset" | "issuperset" | "isdisjoint" => {
            let mode = name.to_string();
            py_func_closure(
                name,
                Rc::new(move |_, pos, _| {
                    let other = py_set_of(py_iter(&pos[0]));
                    let PyValue::Set(other) = other else {
                        unreachable!()
                    };
                    let set = set.borrow();
                    let other = other.borrow();
                    let result = match mode.as_str() {
                        "issubset" => {
                            set.items.iter().all(|item| other.has(item))
                        }
                        "issuperset" => {
                            other.items.iter().all(|item| set.has(item))
                        }
                        _ => set.items.iter().all(|item| !other.has(item)),
                    };
                    py_bool(result)
                }),
            )
        }
        "copy" => py_func_closure(
            name,
            Rc::new(move |_, _, _| {
                py_set_of(set.borrow().items.clone())
            }),
        ),
        _ => py_raise_exc(
            "AttributeError",
            format!("集合に {name} はありません"),
        ),
    }
}

// 📌 difflib.SequenceMatcher.ratio 相当（打ち間違い候補用）
// 💡 Python版と同じ最長一致ブロックの再帰で一致数を数える
fn py_sequence_ratio(left: &str, right: &str) -> f64 {
    let a: Vec<char> = left.chars().collect();
    let b: Vec<char> = right.chars().collect();
    if a.len() + b.len() == 0 {
        return 1.0;
    }
    let matches = py_matching_blocks(&a, &b);
    2.0 * matches as f64 / (a.len() + b.len()) as f64
}

// 💡 最長一致ブロックを再帰的に集めた一致文字数
fn py_matching_blocks(a: &[char], b: &[char]) -> usize {
    // 💡 b の位置表（出現位置の並び）
    let mut positions: PyHashMap<char, Vec<usize>> = PyHashMap::default();
    for (i, r) in b.iter().enumerate() {
        positions.entry(*r).or_default().push(i);
    }
    fn count(
        a: &[char],
        positions: &PyHashMap<char, Vec<usize>>,
        alo: usize,
        ahi: usize,
        blo: usize,
        bhi: usize,
    ) -> usize {
        let (mut best_i, mut best_j, mut best_size) = (alo, blo, 0);
        let mut lengths: PyHashMap<usize, usize> = PyHashMap::default();
        for i in alo..ahi {
            let mut next: PyHashMap<usize, usize> = PyHashMap::default();
            if let Some(js) = positions.get(&a[i]) {
                for &j in js {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let size = if j == 0 {
                        1
                    } else {
                        lengths.get(&(j - 1)).copied().unwrap_or(0) + 1
                    };
                    next.insert(j, size);
                    if size > best_size {
                        best_i = i + 1 - size;
                        best_j = j + 1 - size;
                        best_size = size;
                    }
                }
            }
            lengths = next;
        }
        if best_size == 0 {
            return 0;
        }
        count(a, positions, alo, best_i, blo, best_j)
            + best_size
            + count(
                a,
                positions,
                best_i + best_size,
                ahi,
                best_j + best_size,
                bhi,
            )
    }
    count(a, &positions, 0, a.len(), 0, b.len())
}

// 📌 shlex.split 相当（プレフィックスコマンドの引数分割）
fn py_shlex_split(text: &str) -> PyValue {
    let mut out: Vec<PyValue> = Vec::new();
    let mut current = String::new();
    let mut has_current = false;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for r in text.chars() {
        if escaped {
            current.push(r);
            has_current = true;
            escaped = false;
            continue;
        }
        if let Some(q) = quote {
            if r == q {
                quote = None;
                continue;
            }
            if r == '\\' && q == '"' {
                escaped = true;
                continue;
            }
            current.push(r);
            has_current = true;
            continue;
        }
        match r {
            '\\' => {
                escaped = true;
                has_current = true;
            }
            '\'' | '"' => {
                quote = Some(r);
                has_current = true;
            }
            _ if r.is_whitespace() => {
                if has_current {
                    out.push(py_string(std::mem::take(&mut current)));
                    has_current = false;
                }
            }
            _ => {
                current.push(r);
                has_current = true;
            }
        }
    }
    if quote.is_some() || escaped {
        py_raise_exc("ValueError", "No closing quotation".to_string());
    }
    if has_current {
        out.push(py_string(current));
    }
    py_list_of(out)
}

// 📌 datetime.fromisoformat 相当（checkerの日時検査用）
// 💡 ISO 8601 日時を検査し、tzinfo の有無を持つ値を返す
fn py_from_iso_format(text: &str) -> PyValue {
    let fail = || -> ! {
        py_raise_exc(
            "ValueError",
            format!("Invalid isoformat string: {}", py_repr_string(text)),
        )
    };
    let text = text.trim();
    let chars: Vec<char> = text.chars().collect();
    let digits = |from: usize, len: usize| -> Option<i64> {
        let slice = chars.get(from..from + len)?;
        if slice.iter().all(|c| c.is_ascii_digit()) {
            slice.iter().collect::<String>().parse().ok()
        } else {
            None
        }
    };
    let (Some(year), Some(month), Some(day)) =
        (digits(0, 4), digits(5, 2), digits(8, 2))
    else {
        fail();
    };
    if chars.get(4) != Some(&'-') || chars.get(7) != Some(&'-') {
        fail();
    }
    if !(1..=12).contains(&month) {
        fail();
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let month_days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if day < 1 || day > month_days[(month - 1) as usize] {
        fail();
    }
    let mut at = 10;
    let mut tzinfo = PyValue::Nil;
    if at < chars.len() {
        if !matches!(chars[at], 'T' | ' ') {
            fail();
        }
        at += 1;
        let (Some(hour), Some(minute)) = (digits(at, 2), digits(at + 3, 2))
        else {
            fail();
        };
        if chars.get(at + 2) != Some(&':') || hour > 23 || minute > 59 {
            fail();
        }
        at += 5;
        if chars.get(at) == Some(&':') {
            let Some(second) = digits(at + 1, 2) else { fail() };
            if second > 59 {
                fail();
            }
            at += 3;
            if chars.get(at) == Some(&'.') {
                at += 1;
                let start = at;
                while chars.get(at).map_or(false, |c| c.is_ascii_digit())
                    && at - start < 6
                {
                    at += 1;
                }
                if at == start {
                    fail();
                }
            }
        }
        if at < chars.len() {
            // 💡 タイムゾーン指定 [+-]HH:MM[:SS] / [+-]HHMM / [+-]HH
            let rest: String = chars[at..].iter().collect();
            let valid = {
                let bytes = rest.as_bytes();
                let digit_at = |i: usize| {
                    bytes.get(i).map_or(false, |b| b.is_ascii_digit())
                };
                (bytes[0] == b'+' || bytes[0] == b'-')
                    && digit_at(1)
                    && digit_at(2)
                    && match rest.len() {
                        3 => true,
                        5 => digit_at(3) && digit_at(4),
                        6 => bytes[3] == b':' && digit_at(4) && digit_at(5),
                        9 => {
                            bytes[3] == b':'
                                && digit_at(4)
                                && digit_at(5)
                                && bytes[6] == b':'
                                && digit_at(7)
                                && digit_at(8)
                        }
                        _ => false,
                    }
            };
            if !valid {
                fail();
            }
            tzinfo = py_string(rest);
        }
    }
    let node = py_node("datetime");
    if let PyValue::Node(inner) = &node {
        inner.borrow_mut().set_field_lit("tzinfo", tzinfo);
    }
    node
}

// 📌 checkerが借りる検査関数（http_client・media・logbook・scheduling）
// 💡 ホスト名の形（http_client._HOST_NAME と同じ条件）
fn py_valid_host_name(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 {
        return false;
    }
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    labels.iter().all(|label| {
        let bytes = label.as_bytes();
        let edge_ok = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
        !bytes.is_empty()
            && bytes.len() <= 63
            && edge_ok(bytes[0])
            && edge_ok(bytes[bytes.len() - 1])
            && bytes
                .iter()
                .all(|b| edge_ok(*b) || *b == b'-')
    })
}

// 💡 allow に書けるホスト指定かどうか
pub fn py_valid_allow_host(pattern: &str) -> PyValue {
    let text = pattern.trim().to_lowercase();
    let text = text.strip_prefix("*.").unwrap_or(&text);
    py_bool(py_valid_host_name(text))
}

// 💡 ホストが許可一覧に合うかどうか
fn py_host_allowed(host: &str, patterns: &[PyValue]) -> bool {
    let lowered = host.trim().to_lowercase();
    let lowered = lowered.strip_suffix('.').unwrap_or(&lowered);
    for entry_value in patterns {
        let entry = py_str_of(entry_value.clone()).trim().to_lowercase();
        if let Some(suffix) = entry.strip_prefix('*') {
            if lowered.ends_with(suffix) && lowered != &entry[2..] {
                return true;
            }
        } else if lowered == entry {
            return true;
        }
    }
    false
}

// 💡 IPアドレスとして読む（stdの解釈にそろえる）
fn py_parse_ip(host: &str) -> Option<std::net::IpAddr> {
    host.parse().ok()
}

// 💡 allow_local の1件を (ホスト, ポート) にする。不正なら Nil
pub fn py_parse_allow_local(entry: &str) -> PyValue {
    let text = entry.trim().to_lowercase();
    if text.is_empty() || text.contains(['*', '/', '@']) {
        return py_nil();
    }
    let (host, port_text) = if let Some(rest) = text.strip_prefix('[') {
        let Some(closing) = rest.find(']') else {
            return py_nil();
        };
        let after = &rest[closing + 1..];
        let Some(port_text) = after.strip_prefix(':') else {
            return py_nil();
        };
        (rest[..closing].to_string(), port_text.to_string())
    } else {
        let Some(at) = text.rfind(':') else {
            return py_nil();
        };
        (text[..at].to_string(), text[at + 1..].to_string())
    };
    if port_text.is_empty()
        || !port_text.chars().all(|c| c.is_ascii_digit())
    {
        return py_nil();
    }
    let Ok(port) = port_text.parse::<i64>() else {
        return py_nil();
    };
    if !(1..=65535).contains(&port) {
        return py_nil();
    }
    let host = host.strip_suffix('.').unwrap_or(&host);
    if host == "localhost" {
        return py_tuple_of(vec![py_str(host), py_int(port)]);
    }
    match py_parse_ip(host) {
        Some(ip) if ip.is_loopback() => {
            py_tuple_of(vec![py_string(ip.to_string()), py_int(port)])
        }
        _ => py_nil(),
    }
}

// 💡 localhost かループバックIPかどうか
fn py_is_local_host(host: &str) -> bool {
    host == "localhost"
        || py_parse_ip(host).map_or(false, |ip| ip.is_loopback())
}

// 💡 ホスト:ポートが allow_local に完全一致するかどうか
fn py_local_allowed(host: &str, port: i64, entries: &[PyValue]) -> bool {
    let lowered = host.trim().to_lowercase();
    let lowered = lowered.strip_suffix('.').unwrap_or(&lowered);
    let lowered = match py_parse_ip(lowered) {
        Some(ip) => ip.to_string(),
        None => lowered.to_string(),
    };
    entries.iter().any(|entry| {
        match py_parse_allow_local(&py_str_of(entry.clone())) {
            PyValue::Tuple(items) => {
                py_str_of(items[0].clone()) == lowered
                    && py_int_value(&items[1]) == Some(port)
            }
            _ => false,
        }
    })
}

// 💡 URLを scheme・認証情報・ホスト・ポートへ分ける。
// 💡 Go版 net/url.Parse の失敗条件に寄せる
struct PyParsedUrl {
    scheme: String,
    has_userinfo: bool,
    host: String,
    port_text: String,
}

fn py_parse_url(text: &str) -> Option<PyParsedUrl> {
    // 💡 %エスケープの不正は Go版でも解析失敗になる
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = |at: usize| {
                bytes.get(at).map_or(false, |b| b.is_ascii_hexdigit())
            };
            if !hex(i + 1) || !hex(i + 2) {
                return None;
            }
            i += 3;
        } else {
            i += 1;
        }
    }
    // 💡 scheme は英字で始まり英数字と +-. が続いて : で終わる
    let mut scheme = String::new();
    let mut rest = text;
    if let Some(colon) = text.find(':') {
        let candidate = &text[..colon];
        if !candidate.is_empty()
            && candidate.as_bytes()[0].is_ascii_alphabetic()
            && candidate.bytes().all(|b| {
                b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.')
            })
        {
            scheme = candidate.to_string();
            rest = &text[colon + 1..];
        }
    }
    let mut has_userinfo = false;
    let mut host = String::new();
    let mut port_text = String::new();
    if let Some(authority_and_path) = rest.strip_prefix("//") {
        let authority = authority_and_path
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("");
        let host_port = match authority.rfind('@') {
            Some(at) => {
                has_userinfo = true;
                &authority[at + 1..]
            }
            None => authority,
        };
        if let Some(bracketed) = host_port.strip_prefix('[') {
            let closing = bracketed.find(']')?;
            host = bracketed[..closing].to_string();
            let after = &bracketed[closing + 1..];
            if let Some(port) = after.strip_prefix(':') {
                port_text = port.to_string();
            } else if !after.is_empty() {
                return None;
            }
        } else if let Some(at) = host_port.rfind(':') {
            host = host_port[..at].to_string();
            port_text = host_port[at + 1..].to_string();
        } else {
            host = host_port.to_string();
        }
        // 💡 ポートに数字以外があれば Go版でも解析失敗になる
        if !port_text.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
    }
    Some(PyParsedUrl { scheme, has_userinfo, host, port_text })
}

// 💡 URLの形と送信先を検査する（http_client.validate_url と同じ文面）
// 💡 生成コードは py_func("validate_url", py_validate_url) で包んで使う
pub fn py_validate_url(
    _self: PyValue,
    pos: &[PyValue],
    kw: &PyValue,
) -> PyValue {
    let raw_url = py_pos(pos, kw, 0, "url", py_missing());
    let allow_hosts = py_iter(&py_pos(pos, kw, 1, "allow_hosts", py_missing()));
    let allow_http =
        py_truthy(&py_pos(pos, kw, 2, "allow_http", py_bool(false)));
    let line = py_pos(pos, kw, 3, "line", py_nil());
    let filename = py_pos(pos, kw, 4, "filename", py_nil());
    let allow_local = match py_kw(kw, "allow_local", py_nil()) {
        PyValue::Nil => Vec::new(),
        value => py_iter(&value),
    };
    let fail = |message: &str| -> ! {
        py_throw(py_saba_error(
            message.to_string(),
            line.clone(),
            filename.clone(),
        ))
    };
    let PyValue::Str(text) = &raw_url else {
        fail("http のURLは2048文字以内の文字列にしてください。");
    };
    if text.trim().is_empty() || text.chars().count() > 2048 {
        fail("http のURLは2048文字以内の文字列にしてください。");
    }
    if text.chars().any(|r| (r as u32) < 0x20) {
        fail("http のURLに制御文字は使えません。");
    }
    let Some(parts) = py_parse_url(text.trim()) else {
        fail("http のURLは https:// で始めてください。");
    };
    let scheme = parts.scheme.to_lowercase();
    if scheme != "https" && scheme != "http" {
        fail("http のURLは https:// で始めてください。");
    }
    if parts.has_userinfo {
        fail("http のURLに認証情報を埋め込めません。");
    }
    let host = parts.host.to_lowercase();
    let host = host.strip_suffix('.').unwrap_or(&host).to_string();
    if host.is_empty() {
        fail("http のURLにホストがありません。");
    }
    let mut port: i64 = -1;
    if !parts.port_text.is_empty() {
        match parts.port_text.parse::<i64>() {
            Ok(parsed) if (0..=65535).contains(&parsed) => port = parsed,
            _ => fail("http のURLのポートが正しくありません。"),
        }
    }
    let expected_port = if scheme == "http" { 80 } else { 443 };
    let effective_port = if port < 0 { expected_port } else { port };
    if py_is_local_host(&host) {
        if py_local_allowed(&host, effective_port, &allow_local) {
            return py_node("ParseResult");
        }
        fail(
            "http の送信先にローカルなホストは使えません。\
             同一マシンのサービスへつなぐ場合は、bot 宣言の \
             http に allow_local \"127.0.0.1:11434\" のように\
             ホスト:ポートを明示してください\
             （許可したポート以外へは送れません）。",
        );
    }
    if scheme == "http" && !allow_http {
        fail(
            "http:// は既定で使えません。bot 宣言の http に \
             allow_http を書いた場合だけ使えます。",
        );
    }
    for suffix in [".local", ".internal", ".home", ".lan"] {
        if host.ends_with(suffix) {
            fail("http の送信先にローカルなホストは使えません。");
        }
    }
    if py_parse_ip(&host).is_some() {
        fail(
            "http の送信先はIPアドレスではなく、許可した\
             ホスト名で書いてください。同一マシンへは \
             allow_local でループバックを指定してください。",
        );
    }
    if !py_valid_host_name(&host) {
        fail("http のホスト名が正しくありません。");
    }
    if allow_hosts.is_empty() {
        fail(
            "外部HTTPを使うには、bot 宣言に http { allow \
             \"api.example.com\" } のように許可先が必要です。",
        );
    }
    if !py_host_allowed(&host, &allow_hosts) {
        fail(&format!(
            "http の送信先 {host} は許可されていません。\
             bot 宣言の http allow へ追加してください。"
        ));
    }
    if port >= 0 && port != expected_port {
        fail(&format!("http のポートは {expected_port} だけ使えます。"));
    }
    py_node("ParseResult")
}

// 💡 送信できる拡張子（media.SEND_EXTENSIONS）
pub fn py_send_extensions() -> PyValue {
    thread_local! {
        static SEND_EXTENSIONS: RefCell<Option<PyValue>> =
            const { RefCell::new(None) };
    }
    SEND_EXTENSIONS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.is_none() {
            *cache = Some(py_set_of(
                [
                    ".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp", ".mp4",
                    ".webm", ".mov", ".m4v", ".mp3", ".wav", ".ogg",
                    ".opus", ".m4a", ".flac", ".pdf", ".txt", ".md", ".csv",
                    ".json", ".zip", ".log",
                ]
                .iter()
                .map(|ext| py_str(ext))
                .collect(),
            ));
        }
        cache.clone().unwrap()
    })
}

// 💡 実行形式の拡張子（paths.BLOCKED_EXTENSIONS）
fn py_blocked_extension(suffix: &str) -> bool {
    matches!(
        suffix,
        ".exe" | ".dll" | ".bat" | ".cmd" | ".sh" | ".ps1" | ".msi"
            | ".com" | ".scr" | ".jar" | ".app" | ".dmg" | ".vbs" | ".js"
            | ".html" | ".htm"
    )
}

// 💡 ファイル名から拡張子を取り出す
fn py_extension_of(filename: &str) -> String {
    let name = filename.replace('\\', "/");
    let name = match name.rfind('/') {
        Some(at) => &name[at + 1..],
        None => &name,
    };
    // 🔐 Windowsの代替データストリームと末尾ドット・空白を
    // 🔐 実ファイル名側へ丸めて判定する（paths.pyと同じ）
    let name = match name.find(':') {
        Some(at) => &name[..at],
        None => name,
    };
    let name = name.trim_end_matches(['.', ' ']);
    match name.rfind('.') {
        Some(at) => format!(".{}", name[at + 1..].to_lowercase()),
        None => String::new(),
    }
}

// 💡 Botフォルダ内の相対パスだけを受け付ける（paths.py と同じ文面）
// 💡 生成コードは py_func("validate_relative_path", ...) で包んで使う
pub fn py_validate_relative_path(
    _self: PyValue,
    pos: &[PyValue],
    kw: &PyValue,
) -> PyValue {
    let text = py_str_of(py_pos(pos, kw, 0, "text", py_missing()));
    let what = py_str_of(py_pos(pos, kw, 1, "what", py_missing()));
    let extensions = py_pos(pos, kw, 2, "extensions", py_nil());
    let line = py_pos(pos, kw, 3, "line", py_nil());
    let fail = |message: String| -> ! {
        py_throw(py_saba_error(message, line.clone(), py_nil()))
    };
    let cleaned = text.trim().replace('\\', "/");
    if cleaned.contains("://")
        || cleaned.starts_with("http:")
        || cleaned.starts_with("https:")
    {
        fail(format!(
            "{what} ではURLを使えません。\
             Botフォルダへ置いたファイルの相対パスを指定してください。"
        ));
    }
    let parts: Vec<&str> = cleaned
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    let has_parent = parts.contains(&"..");
    let has_trailing = parts
        .iter()
        .any(|part| part.ends_with('.') || part.ends_with(' '));
    if parts.is_empty()
        || cleaned.starts_with('/')
        || cleaned.starts_with('~')
        || has_parent
        || cleaned.contains(':')
        || has_trailing
    {
        fail(format!(
            "{what} のパスはBotフォルダ内の相対パスにしてください\
             （例: assets/cat.png）。"
        ));
    }
    let normalized = parts.join("/");
    let suffix = py_extension_of(&normalized);
    if py_blocked_extension(&suffix) {
        fail(format!(
            "{what} では実行形式のファイル（{suffix}）を扱えません。"
        ));
    }
    if !matches!(extensions, PyValue::Nil) {
        let allowed = py_iter(&extensions);
        let mut names: Vec<String> =
            allowed.iter().map(|entry| py_str_of(entry.clone())).collect();
        if !names.contains(&suffix) {
            names.sort();
            fail(format!(
                "{what} に使えるのは {} ファイルです。",
                names.join("、")
            ));
        }
    }
    py_string(normalized)
}

// 💡 ログ形式の一覧（logbook.LOG_FORMATS）
pub fn py_log_formats() -> PyValue {
    py_tuple_of(vec![py_str_lit("text"), py_str_lit("json")])
}

// 💡 レベル名をそろえる（logbook.normalize_level）
pub fn py_normalize_level(name: &str) -> PyValue {
    let lowered = name.trim().to_lowercase();
    if lowered == "warning" {
        return py_str_lit("warn");
    }
    match lowered.as_str() {
        "debug" | "info" | "warn" | "error" => py_string(lowered),
        _ => py_nil(),
    }
}

// 💡 タイムゾーン名を読み込む。使えない名前は Nil
pub fn py_load_timezone(name: &str) -> PyValue {
    if name.is_empty() || name == "Local" {
        return py_nil();
    }
    if !PY_TIMEZONE_NAMES.contains(&name)
        && !PY_TIMEZONE_ALIASES.contains(&name)
    {
        return py_nil();
    }
    let node = py_node("ZoneInfo");
    if let PyValue::Node(inner) = &node {
        inner
            .borrow_mut()
            .set_field_lit("key", py_intern_str(name));
    }
    node
}

// 💡 利用できるタイムゾーン名の集合を返す
pub fn py_available_timezones() -> PyValue {
    py_set_of(
        PY_TIMEZONE_NAMES.iter().map(|name| py_str_lit(name)).collect(),
    )
}

// 💡 HH:MM 形式を時刻へ変換する。形が違う場合は Nil
pub fn py_parse_daily_time(text: &str) -> PyValue {
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() != 2 || parts[0].len() != 2 || parts[1].len() != 2 {
        return py_nil();
    }
    let (Ok(hour), Ok(minute)) =
        (parts[0].parse::<i64>(), parts[1].parse::<i64>())
    else {
        return py_nil();
    };
    if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) {
        return py_nil();
    }
    let node = py_node("time");
    if let PyValue::Node(inner) = &node {
        let mut inner = inner.borrow_mut();
        inner.set_field_lit("hour", py_int(hour));
        inner.set_field_lit("minute", py_int(minute));
    }
    node
}

// 💡 store へ入れる値の型と大きさを検査する（store.py と同じ上限・文面）
// 💡 生成コードは py_func("validate_store_value", ...) で包んで使う
pub fn py_validate_store_value(
    _self: PyValue,
    pos: &[PyValue],
    kw: &PyValue,
) -> PyValue {
    let field_decl = py_pos(pos, kw, 0, "field_decl", py_missing());
    let value = py_pos(pos, kw, 1, "value", py_missing());
    let line = py_pos(pos, kw, 2, "line", py_nil());
    let filename = py_pos(pos, kw, 3, "filename", py_nil());
    let (type_name, field_name) = match &field_decl {
        PyValue::Node(node) => {
            let node = node.borrow();
            (
                py_str_of(
                    node.field("type_name")
                        .cloned()
                        .unwrap_or(PyValue::Nil),
                ),
                py_str_of(
                    node.field("name").cloned().unwrap_or(PyValue::Nil),
                ),
            )
        }
        _ => (String::new(), String::new()),
    };
    let fail = |message: String| -> ! {
        py_throw(py_saba_error(
            message,
            line.clone(),
            filename.clone(),
        ))
    };
    let ok = match type_name.as_str() {
        "string" => matches!(value, PyValue::Str(_)),
        "number" => matches!(value, PyValue::Int(_) | PyValue::Float(_)),
        "boolean" => matches!(value, PyValue::Bool(_)),
        "dict" => matches!(value, PyValue::Dict(_)),
        _ => false,
    };
    if !ok {
        let label = match type_name.as_str() {
            "string" => "文字列",
            "number" => "数値",
            "boolean" => "真偽値",
            "dict" => "辞書",
            _ => &type_name,
        };
        fail(format!(
            "store の項目 {field_name} は{label}にしてください。"
        ));
    }
    if type_name == "dict" {
        if !py_validate_json_value(&value, 0) {
            fail(format!(
                "store の項目 {field_name}（辞書）には、文字列キーと、\
                 文字列・数値・真偽値・none・リスト・辞書だけ\
                 入れられます（項目は1000件まで、入れ子は8段まで、\
                 文字列は4000文字まで）。"
            ));
        }
        if py_json_text(value.clone()).chars().count() > 65536 {
            fail(format!(
                "store の項目 {field_name}（辞書）が大きすぎます\
                 （65536文字分まで）。"
            ));
        }
        return py_copy_store_value(&value);
    }
    if type_name == "string" {
        if let PyValue::Str(text) = &value {
            if text.chars().count() > 4000 {
                fail(format!(
                    "store の項目 {field_name} は4000文字以内にしてください。"
                ));
            }
        }
    }
    if type_name == "number" {
        let number = py_number(&value).unwrap_or(0.0);
        if !number.is_finite() {
            fail(format!(
                "store の項目 {field_name} には有限の数値を入れてください。"
            ));
        }
    }
    value
}

// 💡 辞書へ入れられる値かどうか（JSONで保存できる形だけ）
fn py_validate_json_value(value: &PyValue, depth: usize) -> bool {
    if depth > 8 {
        return false;
    }
    match value {
        PyValue::Nil | PyValue::Bool(_) | PyValue::Int(_) => true,
        PyValue::Str(text) => text.chars().count() <= 4000,
        PyValue::Float(v) => v.is_finite(),
        PyValue::List(items) => {
            let items = items.borrow();
            items.len() <= 1000
                && items
                    .iter()
                    .all(|item| py_validate_json_value(item, depth + 1))
        }
        PyValue::Dict(dict) => {
            let dict = dict.borrow();
            dict.keys.len() <= 1000
                && dict.keys.iter().enumerate().all(|(i, key)| {
                    match key {
                        PyValue::Str(key_text) => {
                            !key_text.is_empty()
                                && key_text.chars().count() <= 200
                                && py_validate_json_value(
                                    &dict.values[i],
                                    depth + 1,
                                )
                        }
                        _ => false,
                    }
                })
        }
        _ => false,
    }
}

// 💡 辞書・リストを複製する
fn py_copy_store_value(value: &PyValue) -> PyValue {
    match value {
        PyValue::Dict(dict) => {
            let dict = dict.borrow();
            let out = Rc::new(RefCell::new(PyDict::new()));
            for (i, key) in dict.keys.iter().enumerate() {
                out.borrow_mut()
                    .set(key.clone(), py_copy_store_value(&dict.values[i]));
            }
            PyValue::Dict(out)
        }
        PyValue::List(items) => py_list_of(
            items.borrow().iter().map(py_copy_store_value).collect(),
        ),
        _ => value.clone(),
    }
}

// 📌 メソッド呼び出しの直接実行（生成コードの高速化）
// 💡 生成コードは receiver.method(args) をここへ直接つなぐ。
// 💡 受け手が想定した型でない場合は通常の属性取得＋呼び出しへ
// 💡 戻すので、意味は py_get_attr＋py_call の経路と変わらない
// 💡 通常経路へのフォールバック
fn py_method_fallback(recv: PyValue, name: &str, pos: &[PyValue]) -> PyValue {
    py_call(py_get_attr(recv, name), pos, &PyValue::Nil)
}

// 📌 リスト・集合・辞書の更新系
pub fn py_append(recv: PyValue, item: PyValue) -> PyValue {
    if let PyValue::List(items) = &recv {
        items.borrow_mut().push(item);
        return py_nil();
    }
    py_method_fallback(recv, "append", &[item])
}

pub fn py_extend(recv: PyValue, iterable: PyValue) -> PyValue {
    if let PyValue::List(items) = &recv {
        if let PyValue::List(other) = &iterable {
            if Rc::ptr_eq(items, other) {
                let copy = items.borrow().clone();
                items.borrow_mut().extend(copy);
                return py_nil();
            }
        }
        let mut iter = py_iter_of(&iterable);
        // 💡 借用を保ったまま回すため、要素ごとに短く借りる
        while let Some(item) = iter.next() {
            items.borrow_mut().push(item);
        }
        return py_nil();
    }
    py_method_fallback(recv, "extend", &[iterable])
}

pub fn py_insert(recv: PyValue, index: PyValue, item: PyValue) -> PyValue {
    if let PyValue::List(items) = &recv {
        py_list_insert(items, &index, item);
        return py_nil();
    }
    py_method_fallback(recv, "insert", &[index, item])
}

pub fn py_remove(recv: PyValue, item: PyValue) -> PyValue {
    match &recv {
        PyValue::List(items) => {
            py_list_remove(items, &item);
            py_nil()
        }
        PyValue::Set(set) => {
            if !set.borrow_mut().remove(&item) {
                py_panic_exc("KeyError", vec![item]);
            }
            py_nil()
        }
        _ => py_method_fallback(recv, "remove", &[item]),
    }
}

pub fn py_add(recv: PyValue, item: PyValue) -> PyValue {
    if let PyValue::Set(set) = &recv {
        set.borrow_mut().add(item);
        return py_nil();
    }
    py_method_fallback(recv, "add", &[item])
}

pub fn py_discard(recv: PyValue, item: PyValue) -> PyValue {
    if let PyValue::Set(set) = &recv {
        set.borrow_mut().remove(&item);
        return py_nil();
    }
    py_method_fallback(recv, "discard", &[item])
}

pub fn py_update(recv: PyValue, other: PyValue) -> PyValue {
    match &recv {
        PyValue::Dict(dict) => {
            py_dict_update(dict, Some(&other), &PyValue::Nil);
            py_nil()
        }
        PyValue::Set(set) => {
            for item in py_iter_of(&other) {
                set.borrow_mut().add(item);
            }
            py_nil()
        }
        _ => py_method_fallback(recv, "update", &[other]),
    }
}

pub fn py_clear(recv: PyValue) -> PyValue {
    match &recv {
        PyValue::List(items) => {
            items.borrow_mut().clear();
            py_nil()
        }
        PyValue::Dict(dict) => {
            dict.borrow_mut().clear();
            py_nil()
        }
        PyValue::Set(set) => {
            set.borrow_mut().clear();
            py_nil()
        }
        _ => py_method_fallback(recv, "clear", &[]),
    }
}

pub fn py_copy(recv: PyValue) -> PyValue {
    match &recv {
        PyValue::List(items) => {
            PyValue::List(Rc::new(RefCell::new(items.borrow().clone())))
        }
        PyValue::Dict(dict) => py_dict_copy(dict),
        PyValue::Set(set) => {
            let items = set.borrow().items.clone();
            let out = Rc::new(RefCell::new(PySet::with_capacity(
                items.len(),
            )));
            out.borrow_mut().items = items;
            PyValue::Set(out)
        }
        _ => py_method_fallback(recv, "copy", &[]),
    }
}

pub fn py_sort(recv: PyValue) -> PyValue {
    if let PyValue::List(items) = &recv {
        let sorted = py_sorted(items.borrow().clone(), None, false);
        *items.borrow_mut() = sorted;
        return py_nil();
    }
    py_method_fallback(recv, "sort", &[])
}

pub fn py_reverse(recv: PyValue) -> PyValue {
    if let PyValue::List(items) = &recv {
        items.borrow_mut().reverse();
        return py_nil();
    }
    py_method_fallback(recv, "reverse", &[])
}

// 📌 辞書の読み取り系
pub fn py_dict_get(recv: PyValue, key: PyValue, def: PyValue) -> PyValue {
    if let PyValue::Dict(dict) = &recv {
        return dict.borrow().get(&key).unwrap_or(def);
    }
    py_method_fallback(recv, "get", &[key, def])
}

// 💡 辞書getの既定値を必要なときだけ作る
pub fn py_dict_get_or<F: FnOnce() -> PyValue>(
    recv: PyValue,
    key: PyValue,
    def: F,
) -> PyValue {
    if let PyValue::Dict(dict) = &recv {
        return dict.borrow().get(&key).unwrap_or_else(def);
    }
    py_method_fallback(recv, "get", &[key, def()])
}

// 💡 setdefaultの既定値を必要なときだけ作る
pub fn py_set_default_or<F: FnOnce() -> PyValue>(
    recv: PyValue,
    key: PyValue,
    def: F,
) -> PyValue {
    if let PyValue::Dict(dict) = &recv {
        if let Some(value) = dict.borrow().get(&key) {
            return value;
        }
        let value = def();
        dict.borrow_mut().set(key, value.clone());
        return value;
    }
    py_method_fallback(recv, "setdefault", &[key, def()])
}

// 💡 popの既定値を必要なときだけ作る（引数2つの形）
pub fn py_pop_or<F: FnOnce() -> PyValue>(
    recv: PyValue,
    arg: PyValue,
    def: F,
) -> PyValue {
    match &recv {
        PyValue::List(items) => py_list_pop(items, Some(&arg)),
        PyValue::Dict(dict) => {
            let value = dict.borrow().get(&arg);
            match value {
                Some(value) => {
                    dict.borrow_mut().del(&arg);
                    value
                }
                None => def(),
            }
        }
        _ => py_method_fallback(recv, "pop", &[arg, def()]),
    }
}

pub fn py_keys(recv: PyValue) -> PyValue {
    if let PyValue::Dict(dict) = &recv {
        return py_list_of(dict.borrow().keys.clone());
    }
    py_method_fallback(recv, "keys", &[])
}

pub fn py_values(recv: PyValue) -> PyValue {
    if let PyValue::Dict(dict) = &recv {
        return py_list_of(dict.borrow().values.clone());
    }
    py_method_fallback(recv, "values", &[])
}

pub fn py_items(recv: PyValue) -> PyValue {
    if let PyValue::Dict(dict) = &recv {
        let dict = dict.borrow();
        return py_list_of(
            dict.keys
                .iter()
                .enumerate()
                .map(|(i, key)| {
                    py_tuple_of(vec![key.clone(), dict.values[i].clone()])
                })
                .collect(),
        );
    }
    py_method_fallback(recv, "items", &[])
}

pub fn py_set_default(
    recv: PyValue,
    key: PyValue,
    def: PyValue,
) -> PyValue {
    if let PyValue::Dict(dict) = &recv {
        if let Some(value) = dict.borrow().get(&key) {
            return value;
        }
        dict.borrow_mut().set(key, def.clone());
        return def;
    }
    py_method_fallback(recv, "setdefault", &[key, def])
}

// 💡 pop は引数の個数で意味が変わるため個数も渡す
pub fn py_pop(
    recv: PyValue,
    arity: usize,
    arg: PyValue,
    def: PyValue,
) -> PyValue {
    match &recv {
        PyValue::List(items) => {
            py_list_pop(items, if arity > 0 { Some(&arg) } else { None })
        }
        PyValue::Dict(dict) => {
            let value = dict.borrow().get(&arg);
            match value {
                Some(value) => {
                    dict.borrow_mut().del(&arg);
                    value
                }
                None => {
                    if arity > 1 {
                        def
                    } else {
                        py_panic_exc("KeyError", vec![arg])
                    }
                }
            }
        }
        _ => match arity {
            0 => py_method_fallback(recv, "pop", &[]),
            1 => py_method_fallback(recv, "pop", &[arg]),
            _ => py_method_fallback(recv, "pop", &[arg, def]),
        },
    }
}

// 📌 文字列のメソッド
pub fn py_join(recv: PyValue, iterable: PyValue) -> PyValue {
    if let PyValue::Str(sep) = &recv {
        let mut out = String::new();
        for (i, item) in py_iter_of(&iterable).enumerate() {
            if i > 0 {
                out.push_str(sep);
            }
            py_push_str_of(&mut out, &item);
        }
        return py_string(out);
    }
    py_method_fallback(recv, "join", &[iterable])
}

// 💡 strip 系（chars が Nil なら空白を落とす。mode 0/1/2 = 両端/左/右）
pub fn py_strip(recv: PyValue, chars: PyValue, mode: i64) -> PyValue {
    let PyValue::Str(text) = &recv else {
        let name = ["strip", "lstrip", "rstrip"][mode as usize];
        if matches!(chars, PyValue::Nil) {
            return py_method_fallback(recv, name, &[]);
        }
        return py_method_fallback(recv, name, &[chars]);
    };
    let chars_text = if matches!(chars, PyValue::Nil) {
        std::borrow::Cow::Borrowed("")
    } else {
        py_str_cow(&chars)
    };
    let trim = |r: char| {
        if chars_text.is_empty() {
            r.is_whitespace()
        } else {
            chars_text.contains(r)
        }
    };
    let out = match mode {
        1 => text.trim_start_matches(trim),
        2 => text.trim_end_matches(trim),
        _ => text.trim_matches(trim),
    };
    if out.len() == text.len() {
        return recv.clone();
    }
    py_intern_str(out)
}

pub fn py_lower(recv: PyValue) -> PyValue {
    if let PyValue::Str(text) = &recv {
        if !text.chars().any(|r| r.is_uppercase()) {
            return recv.clone();
        }
        return py_string(text.to_lowercase());
    }
    py_method_fallback(recv, "lower", &[])
}

pub fn py_upper(recv: PyValue) -> PyValue {
    if let PyValue::Str(text) = &recv {
        if !text.chars().any(|r| r.is_lowercase()) {
            return recv.clone();
        }
        return py_string(text.to_uppercase());
    }
    py_method_fallback(recv, "upper", &[])
}

pub fn py_starts_with(recv: PyValue, prefix: PyValue) -> PyValue {
    if let PyValue::Str(text) = &recv {
        return py_bool(py_str_affix(text, &prefix, true));
    }
    py_method_fallback(recv, "startswith", &[prefix])
}

pub fn py_ends_with(recv: PyValue, suffix: PyValue) -> PyValue {
    if let PyValue::Str(text) = &recv {
        return py_bool(py_str_affix(text, &suffix, false));
    }
    py_method_fallback(recv, "endswith", &[suffix])
}

// 💡 接頭辞・接尾辞の候補（タプルか単一値）を写さずに比べる
fn py_str_affix(text: &str, affix: &PyValue, prefix: bool) -> bool {
    let check = |candidate: &PyValue| -> bool {
        let candidate = py_str_cow(candidate);
        if prefix {
            text.starts_with(&*candidate)
        } else {
            text.ends_with(&*candidate)
        }
    };
    match affix {
        PyValue::Tuple(items) => items.iter().any(check),
        _ => check(affix),
    }
}

pub fn py_split(
    recv: PyValue,
    sep: PyValue,
    max_split: PyValue,
    name: &str,
) -> PyValue {
    if let PyValue::Str(text) = &recv {
        return py_string_split(text, name, &[sep, max_split], &PyValue::Nil);
    }
    py_method_fallback(recv, name, &[sep, max_split])
}

pub fn py_replace(
    recv: PyValue,
    old: PyValue,
    new_text: PyValue,
    count: PyValue,
) -> PyValue {
    if let PyValue::Str(text) = &recv {
        let n = if matches!(count, PyValue::Nil) {
            -1
        } else {
            py_int_value(&count).unwrap_or(-1)
        };
        return py_string(py_string_replace(
            text,
            &py_str_cow(&old),
            &py_str_cow(&new_text),
            n,
        ));
    }
    if matches!(count, PyValue::Nil) {
        py_method_fallback(recv, "replace", &[old, new_text])
    } else {
        py_method_fallback(recv, "replace", &[old, new_text, count])
    }
}

pub fn py_find(recv: PyValue, sub: PyValue, name: &str) -> PyValue {
    if let PyValue::Str(text) = &recv {
        return py_string_find(text, &py_str_cow(&sub), name);
    }
    py_method_fallback(recv, name, &[sub])
}

pub fn py_count(recv: PyValue, item: PyValue) -> PyValue {
    match &recv {
        PyValue::Str(text) => {
            py_int(py_string_count(text, &py_str_cow(&item)))
        }
        PyValue::List(items) => py_int(py_count_items(&items.borrow(), &item)),
        PyValue::Tuple(items) => py_int(py_count_items(items, &item)),
        _ => py_method_fallback(recv, "count", &[item]),
    }
}

pub fn py_index_of(recv: PyValue, item: PyValue) -> PyValue {
    match &recv {
        PyValue::Str(_) => py_find(recv, item, "index"),
        PyValue::List(items) => {
            py_index_of_items(&items.borrow(), &item, "list")
        }
        PyValue::Tuple(items) => py_index_of_items(items, &item, "tuple"),
        _ => py_method_fallback(recv, "index", &[item]),
    }
}

// 💡 isdigit 等の文字種判定（kind は生成コードが渡す定数）
pub fn py_str_pred(recv: PyValue, kind: i64) -> PyValue {
    let name = ["isdigit", "isalpha", "isalnum", "isspace", "isupper", "islower"]
        [kind as usize];
    let PyValue::Str(text) = &recv else {
        return py_method_fallback(recv, name, &[]);
    };
    py_bool(py_str_pred_text(text, kind))
}

pub fn py_is_integer(recv: PyValue) -> PyValue {
    match &recv {
        PyValue::Float(value) => py_bool(*value == value.trunc()),
        PyValue::Int(_) => py_bool(true),
        _ => py_method_fallback(recv, "is_integer", &[]),
    }
}

// 📌 組み込み関数の直接実行
pub fn py_get_attr_call(
    obj: PyValue,
    name: PyValue,
    def: PyValue,
    has_def: bool,
) -> PyValue {
    let attr = py_str_cow(&name);
    if has_def {
        if py_has_attr(&obj, &attr) {
            return py_get_attr(obj, &attr);
        }
        return def;
    }
    py_get_attr(obj, &attr)
}

pub fn py_has_attr_call(obj: PyValue, name: PyValue) -> PyValue {
    py_bool(py_has_attr(&obj, &py_str_cow(&name)))
}

pub fn py_set_attr_call(
    obj: PyValue,
    name: PyValue,
    value: PyValue,
) -> PyValue {
    py_set_attr(obj, &py_str_cow(&name), value);
    py_nil()
}

// 💡 getattr(obj, "名前", 既定値) の直接形
// 💡 既定値は属性が無いときだけ作る
pub fn py_get_attr_or<F: FnOnce() -> PyValue>(
    obj: PyValue,
    name: &str,
    def: F,
) -> PyValue {
    if py_has_attr(&obj, name) {
        return py_get_attr(obj, name);
    }
    def()
}

// 💡 型名から型値を作る（静的名で運び、割り当てない）
pub fn py_type_value(name: &'static str) -> PyValue {
    PyValue::Type(PyStr::Lit(name))
}

pub fn py_type_call(value: PyValue) -> PyValue {
    let name = match &value {
        PyValue::Nil => PyStr::Lit("NoneType"),
        PyValue::Bool(_) => PyStr::Lit("bool"),
        PyValue::Int(_) => PyStr::Lit("int"),
        PyValue::Float(_) => PyStr::Lit("float"),
        PyValue::Str(_) => PyStr::Lit("str"),
        PyValue::List(_) => PyStr::Lit("list"),
        PyValue::Tuple(_) => PyStr::Lit("tuple"),
        PyValue::Dict(_) | PyValue::Kw(_) => PyStr::Lit("dict"),
        PyValue::Set(_) => PyStr::Lit("set"),
        PyValue::Node(node) => node.borrow().kind.clone(),
        PyValue::SabaError(_) => PyStr::Lit("SabaError"),
        PyValue::Exc(exc) => PyStr::owned(&exc.type_name),
        PyValue::Func(_) | PyValue::Builtin(_) => {
            PyStr::Lit("function")
        }
        PyValue::Class(_) | PyValue::Type(_) => PyStr::Lit("type"),
        PyValue::Module(_) => PyStr::Lit("module"),
        PyValue::Regex(_) => PyStr::Lit("Pattern"),
        PyValue::Match(_) => PyStr::Lit("Match"),
        PyValue::Star(inner) => return py_type_call((**inner).clone()),
    };
    PyValue::Type(name)
}

// 💡 _fields タプルはノード種別ごとに使い回す
thread_local! {
    static PY_FIELDS_TUPLES: RefCell<PyHashMap<String, PyValue>> =
        RefCell::new(PyHashMap::default());
}

fn py_fields_tuple(kind: &str) -> PyValue {
    if let Some(value) = PY_FIELDS_TUPLES
        .with(|tuples| tuples.borrow().get(kind).cloned())
    {
        return value;
    }
    let value = py_tuple_of(
        ast_node_fields(kind)
            .unwrap_or(&[])
            .iter()
            .map(|field| py_str_lit(field))
            .collect(),
    );
    PY_FIELDS_TUPLES.with(|tuples| {
        tuples.borrow_mut().insert(kind.to_string(), value.clone());
    });
    value
}
// 💡 利用できるタイムゾーン名の一覧（Python版 available_timezones と同じ並び）
const PY_TIMEZONE_NAMES: &[&str] = &[
    "Africa/Abidjan", "Africa/Accra", "Africa/Addis_Ababa", "Africa/Algiers",
    "Africa/Asmara", "Africa/Bamako", "Africa/Bangui", "Africa/Banjul",
    "Africa/Bissau", "Africa/Blantyre", "Africa/Brazzaville", "Africa/Bujumbura",
    "Africa/Cairo", "Africa/Casablanca", "Africa/Ceuta", "Africa/Conakry",
    "Africa/Dakar", "Africa/Dar_es_Salaam", "Africa/Djibouti", "Africa/Douala",
    "Africa/El_Aaiun", "Africa/Freetown", "Africa/Gaborone", "Africa/Harare",
    "Africa/Johannesburg", "Africa/Juba", "Africa/Kampala", "Africa/Khartoum",
    "Africa/Kigali", "Africa/Kinshasa", "Africa/Lagos", "Africa/Libreville",
    "Africa/Lome", "Africa/Luanda", "Africa/Lubumbashi", "Africa/Lusaka",
    "Africa/Malabo", "Africa/Maputo", "Africa/Maseru", "Africa/Mbabane",
    "Africa/Mogadishu", "Africa/Monrovia", "Africa/Nairobi", "Africa/Ndjamena",
    "Africa/Niamey", "Africa/Nouakchott", "Africa/Ouagadougou", "Africa/Porto-Novo",
    "Africa/Sao_Tome", "Africa/Timbuktu", "Africa/Tripoli", "Africa/Tunis",
    "Africa/Windhoek", "America/Adak", "America/Anchorage", "America/Anguilla",
    "America/Antigua", "America/Araguaina", "America/Argentina/Buenos_Aires", "America/Argentina/Catamarca",
    "America/Argentina/Cordoba", "America/Argentina/Jujuy", "America/Argentina/La_Rioja", "America/Argentina/Mendoza",
    "America/Argentina/Rio_Gallegos", "America/Argentina/Salta", "America/Argentina/San_Juan", "America/Argentina/San_Luis",
    "America/Argentina/Tucuman", "America/Argentina/Ushuaia", "America/Aruba", "America/Asuncion",
    "America/Atikokan", "America/Atka", "America/Bahia", "America/Bahia_Banderas",
    "America/Barbados", "America/Belem", "America/Belize", "America/Blanc-Sablon",
    "America/Boa_Vista", "America/Bogota", "America/Boise", "America/Cambridge_Bay",
    "America/Campo_Grande", "America/Cancun", "America/Caracas", "America/Cayenne",
    "America/Cayman", "America/Chicago", "America/Chihuahua", "America/Ciudad_Juarez",
    "America/Coral_Harbour", "America/Costa_Rica", "America/Coyhaique", "America/Creston",
    "America/Cuiaba", "America/Curacao", "America/Danmarkshavn", "America/Dawson",
    "America/Dawson_Creek", "America/Denver", "America/Detroit", "America/Dominica",
    "America/Edmonton", "America/Eirunepe", "America/El_Salvador", "America/Ensenada",
    "America/Fort_Nelson", "America/Fortaleza", "America/Glace_Bay", "America/Goose_Bay",
    "America/Grand_Turk", "America/Grenada", "America/Guadeloupe", "America/Guatemala",
    "America/Guayaquil", "America/Guyana", "America/Halifax", "America/Havana",
    "America/Hermosillo", "America/Indiana/Indianapolis", "America/Indiana/Knox", "America/Indiana/Marengo",
    "America/Indiana/Petersburg", "America/Indiana/Tell_City", "America/Indiana/Vevay", "America/Indiana/Vincennes",
    "America/Indiana/Winamac", "America/Inuvik", "America/Iqaluit", "America/Jamaica",
    "America/Juneau", "America/Kentucky/Louisville", "America/Kentucky/Monticello", "America/Kralendijk",
    "America/La_Paz", "America/Lima", "America/Los_Angeles", "America/Lower_Princes",
    "America/Maceio", "America/Managua", "America/Manaus", "America/Marigot",
    "America/Martinique", "America/Matamoros", "America/Mazatlan", "America/Menominee",
    "America/Merida", "America/Metlakatla", "America/Mexico_City", "America/Miquelon",
    "America/Moncton", "America/Monterrey", "America/Montevideo", "America/Montreal",
    "America/Montserrat", "America/Nassau", "America/New_York", "America/Nipigon",
    "America/Nome", "America/Noronha", "America/North_Dakota/Beulah", "America/North_Dakota/Center",
    "America/North_Dakota/New_Salem", "America/Nuuk", "America/Ojinaga", "America/Panama",
    "America/Pangnirtung", "America/Paramaribo", "America/Phoenix", "America/Port-au-Prince",
    "America/Port_of_Spain", "America/Porto_Acre", "America/Porto_Velho", "America/Puerto_Rico",
    "America/Punta_Arenas", "America/Rainy_River", "America/Rankin_Inlet", "America/Recife",
    "America/Regina", "America/Resolute", "America/Rio_Branco", "America/Santa_Isabel",
    "America/Santarem", "America/Santiago", "America/Santo_Domingo", "America/Sao_Paulo",
    "America/Scoresbysund", "America/Shiprock", "America/Sitka", "America/St_Barthelemy",
    "America/St_Johns", "America/St_Kitts", "America/St_Lucia", "America/St_Thomas",
    "America/St_Vincent", "America/Swift_Current", "America/Tegucigalpa", "America/Thule",
    "America/Thunder_Bay", "America/Tijuana", "America/Toronto", "America/Tortola",
    "America/Vancouver", "America/Virgin", "America/Whitehorse", "America/Winnipeg",
    "America/Yakutat", "America/Yellowknife", "Antarctica/Casey", "Antarctica/Davis",
    "Antarctica/DumontDUrville", "Antarctica/Macquarie", "Antarctica/Mawson", "Antarctica/McMurdo",
    "Antarctica/Palmer", "Antarctica/Rothera", "Antarctica/Syowa", "Antarctica/Troll",
    "Antarctica/Vostok", "Arctic/Longyearbyen", "Asia/Aden", "Asia/Almaty",
    "Asia/Amman", "Asia/Anadyr", "Asia/Aqtau", "Asia/Aqtobe",
    "Asia/Ashgabat", "Asia/Atyrau", "Asia/Baghdad", "Asia/Bahrain",
    "Asia/Baku", "Asia/Bangkok", "Asia/Barnaul", "Asia/Beirut",
    "Asia/Bishkek", "Asia/Brunei", "Asia/Chita", "Asia/Choibalsan",
    "Asia/Chongqing", "Asia/Colombo", "Asia/Damascus", "Asia/Dhaka",
    "Asia/Dili", "Asia/Dubai", "Asia/Dushanbe", "Asia/Famagusta",
    "Asia/Gaza", "Asia/Harbin", "Asia/Hebron", "Asia/Ho_Chi_Minh",
    "Asia/Hong_Kong", "Asia/Hovd", "Asia/Irkutsk", "Asia/Istanbul",
    "Asia/Jakarta", "Asia/Jayapura", "Asia/Jerusalem", "Asia/Kabul",
    "Asia/Kamchatka", "Asia/Karachi", "Asia/Kashgar", "Asia/Kathmandu",
    "Asia/Khandyga", "Asia/Kolkata", "Asia/Krasnoyarsk", "Asia/Kuala_Lumpur",
    "Asia/Kuching", "Asia/Kuwait", "Asia/Macau", "Asia/Magadan",
    "Asia/Makassar", "Asia/Manila", "Asia/Muscat", "Asia/Nicosia",
    "Asia/Novokuznetsk", "Asia/Novosibirsk", "Asia/Omsk", "Asia/Oral",
    "Asia/Phnom_Penh", "Asia/Pontianak", "Asia/Pyongyang", "Asia/Qatar",
    "Asia/Qostanay", "Asia/Qyzylorda", "Asia/Riyadh", "Asia/Sakhalin",
    "Asia/Samarkand", "Asia/Seoul", "Asia/Shanghai", "Asia/Singapore",
    "Asia/Srednekolymsk", "Asia/Taipei", "Asia/Tashkent", "Asia/Tbilisi",
    "Asia/Tehran", "Asia/Tel_Aviv", "Asia/Thimphu", "Asia/Tokyo",
    "Asia/Tomsk", "Asia/Ulaanbaatar", "Asia/Urumqi", "Asia/Ust-Nera",
    "Asia/Vientiane", "Asia/Vladivostok", "Asia/Yakutsk", "Asia/Yangon",
    "Asia/Yekaterinburg", "Asia/Yerevan", "Atlantic/Azores", "Atlantic/Bermuda",
    "Atlantic/Canary", "Atlantic/Cape_Verde", "Atlantic/Faroe", "Atlantic/Jan_Mayen",
    "Atlantic/Madeira", "Atlantic/Reykjavik", "Atlantic/South_Georgia", "Atlantic/St_Helena",
    "Atlantic/Stanley", "Australia/Adelaide", "Australia/Brisbane", "Australia/Broken_Hill",
    "Australia/Canberra", "Australia/Currie", "Australia/Darwin", "Australia/Eucla",
    "Australia/Hobart", "Australia/Lindeman", "Australia/Lord_Howe", "Australia/Melbourne",
    "Australia/Perth", "Australia/Sydney", "Australia/Yancowinna", "CET",
    "CST6CDT", "EET", "EST", "EST5EDT",
    "Etc/GMT", "Etc/GMT+0", "Etc/GMT+1", "Etc/GMT+10",
    "Etc/GMT+11", "Etc/GMT+12", "Etc/GMT+2", "Etc/GMT+3",
    "Etc/GMT+4", "Etc/GMT+5", "Etc/GMT+6", "Etc/GMT+7",
    "Etc/GMT+8", "Etc/GMT+9", "Etc/GMT-0", "Etc/GMT-1",
    "Etc/GMT-10", "Etc/GMT-11", "Etc/GMT-12", "Etc/GMT-13",
    "Etc/GMT-14", "Etc/GMT-2", "Etc/GMT-3", "Etc/GMT-4",
    "Etc/GMT-5", "Etc/GMT-6", "Etc/GMT-7", "Etc/GMT-8",
    "Etc/GMT-9", "Etc/GMT0", "Etc/Greenwich", "Etc/UCT",
    "Etc/UTC", "Etc/Universal", "Etc/Zulu", "Europe/Amsterdam",
    "Europe/Andorra", "Europe/Astrakhan", "Europe/Athens", "Europe/Belfast",
    "Europe/Belgrade", "Europe/Berlin", "Europe/Bratislava", "Europe/Brussels",
    "Europe/Bucharest", "Europe/Budapest", "Europe/Busingen", "Europe/Chisinau",
    "Europe/Copenhagen", "Europe/Dublin", "Europe/Gibraltar", "Europe/Guernsey",
    "Europe/Helsinki", "Europe/Isle_of_Man", "Europe/Istanbul", "Europe/Jersey",
    "Europe/Kaliningrad", "Europe/Kirov", "Europe/Kyiv", "Europe/Lisbon",
    "Europe/Ljubljana", "Europe/London", "Europe/Luxembourg", "Europe/Madrid",
    "Europe/Malta", "Europe/Mariehamn", "Europe/Minsk", "Europe/Monaco",
    "Europe/Moscow", "Europe/Nicosia", "Europe/Oslo", "Europe/Paris",
    "Europe/Podgorica", "Europe/Prague", "Europe/Riga", "Europe/Rome",
    "Europe/Samara", "Europe/San_Marino", "Europe/Sarajevo", "Europe/Saratov",
    "Europe/Simferopol", "Europe/Skopje", "Europe/Sofia", "Europe/Stockholm",
    "Europe/Tallinn", "Europe/Tirane", "Europe/Tiraspol", "Europe/Ulyanovsk",
    "Europe/Vaduz", "Europe/Vatican", "Europe/Vienna", "Europe/Vilnius",
    "Europe/Volgograd", "Europe/Warsaw", "Europe/Zagreb", "Europe/Zurich",
    "Factory", "GMT", "HST", "Indian/Antananarivo",
    "Indian/Chagos", "Indian/Christmas", "Indian/Cocos", "Indian/Comoro",
    "Indian/Kerguelen", "Indian/Mahe", "Indian/Maldives", "Indian/Mauritius",
    "Indian/Mayotte", "Indian/Reunion", "MET", "MST",
    "MST7MDT", "PST8PDT", "Pacific/Apia", "Pacific/Auckland",
    "Pacific/Bougainville", "Pacific/Chatham", "Pacific/Chuuk", "Pacific/Easter",
    "Pacific/Efate", "Pacific/Fakaofo", "Pacific/Fiji", "Pacific/Funafuti",
    "Pacific/Galapagos", "Pacific/Gambier", "Pacific/Guadalcanal", "Pacific/Guam",
    "Pacific/Honolulu", "Pacific/Johnston", "Pacific/Kanton", "Pacific/Kiritimati",
    "Pacific/Kosrae", "Pacific/Kwajalein", "Pacific/Majuro", "Pacific/Marquesas",
    "Pacific/Midway", "Pacific/Nauru", "Pacific/Niue", "Pacific/Norfolk",
    "Pacific/Noumea", "Pacific/Pago_Pago", "Pacific/Palau", "Pacific/Pitcairn",
    "Pacific/Pohnpei", "Pacific/Port_Moresby", "Pacific/Rarotonga", "Pacific/Saipan",
    "Pacific/Samoa", "Pacific/Tahiti", "Pacific/Tarawa", "Pacific/Tongatapu",
    "Pacific/Wake", "Pacific/Wallis", "Pacific/Yap", "UTC",
    "WET", "localtime",
];

// 💡 タイムゾーン名の別名（Go版 time.LoadLocation が読める名前の補完。
// 💡 一覧に無い別名でも ZoneInfo として受け付ける）
const PY_TIMEZONE_ALIASES: &[&str] = &[
    "Africa/Asmera", "America/Buenos_Aires", "America/Catamarca",
    "America/Cordoba", "America/Godthab", "America/Indianapolis",
    "America/Jujuy", "America/Knox_IN", "America/Louisville",
    "America/Mendoza", "America/Porto_Acre", "America/Rosario",
    "America/Santa_Isabel", "America/Shiprock", "America/Virgin",
    "Antarctica/South_Pole", "Asia/Calcutta", "Asia/Chungking",
    "Asia/Dacca", "Asia/Harbin", "Asia/Istanbul", "Asia/Kashgar",
    "Asia/Katmandu", "Asia/Macao", "Asia/Rangoon", "Asia/Saigon",
    "Asia/Tel_Aviv", "Asia/Thimbu", "Asia/Ujung_Pandang", "Asia/Ulan_Bator",
    "Atlantic/Faeroe", "Atlantic/Jan_Mayen", "Australia/ACT",
    "Australia/Canberra", "Australia/Currie", "Australia/LHI",
    "Australia/NSW", "Australia/North", "Australia/Queensland",
    "Australia/South", "Australia/Tasmania", "Australia/Victoria",
    "Australia/West", "Australia/Yancowinna", "Brazil/Acre",
    "Brazil/DeNoronha", "Brazil/East", "Brazil/West", "Canada/Atlantic",
    "Canada/Central", "Canada/Eastern", "Canada/Mountain",
    "Canada/Newfoundland", "Canada/Pacific", "Canada/Saskatchewan",
    "Canada/Yukon", "Chile/Continental", "Chile/EasterIsland", "Cuba",
    "Egypt", "Eire", "Europe/Kiev", "Europe/Nicosia", "GB", "GB-Eire",
    "GMT+0", "GMT-0", "GMT0", "Greenwich", "Hongkong", "Iceland",
    "Indian/Antananarivo", "Iran", "Israel", "Jamaica", "Japan",
    "Kwajalein", "Libya", "Mexico/BajaNorte", "Mexico/BajaSur",
    "Mexico/General", "NZ", "NZ-CHAT", "Navajo", "PRC", "Poland",
    "Portugal", "ROC", "ROK", "Singapore", "Turkey", "UCT",
    "US/Alaska", "US/Aleutian", "US/Arizona", "US/Central",
    "US/East-Indiana", "US/Eastern", "US/Hawaii", "US/Indiana-Starke",
    "US/Michigan", "US/Mountain", "US/Pacific", "US/Samoa", "UTC",
    "Universal", "W-SU", "Zulu",
];
