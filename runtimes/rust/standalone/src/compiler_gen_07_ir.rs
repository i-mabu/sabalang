// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/ir.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること

thread_local! { static G_IR_IR_FORMAT: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_IR_IR_VERSION: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_IR_SUPPORTED_IR_VERSIONS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__unsupported(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_node = PyCell::new(py_pos(pos, kw, 0, "node", py_missing()));
	let v_label = PyCell::new(py_nil());
	let v_line = PyCell::new(py_nil());
	let v_names = PyCell::new(py_nil());
	v_line.set(py_get_attr_call(v_node.get(), py_str("line"), py_int(1), true));
	v_names.set(py_dict_of(vec![py_str("Reply"), py_str("未対応のpayload付きreply"), py_str("Send"), py_str("未対応のpayload付きsend"), py_str("Update"), py_str("未対応のpayload付きupdate"), py_str("Followup"), py_str("未対応のpayload付きfollowup"), py_str("ActionStmt"), py_str("Discord操作の文"), py_str("Call"), py_str("メソッド呼び出し")]));
	v_label.set(py_dict_get(v_names.get(), py_get_attr(py_type_call(v_node.get()), "__name__"), py_get_attr(py_type_call(v_node.get()), "__name__")));
	return py_call(py_class_value("SabaError"), &[py_string(["中間表現への変換はまだ対応していません: ".to_string(), py_str_of(v_label.get()), "（".to_string(), py_str_of(v_line.get()), "行目）。Python版ではそのまま実行できます。IRで使える範囲はIR.mdの「現在の対応範囲」を確認してください。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__option_value(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_value = PyCell::new(py_pos(pos, kw, 0, "value", py_missing()));
	if py_truthy(&{ let tmp1 = py_bool(py_is(v_value.get(), py_nil())); if py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("str"), py_type_value("int"), py_type_value("float"), py_type_value("bool")]))) } }) {
		return py_dict_of(vec![py_str("kind"), py_str("literal"), py_str("value"), v_value.get(), py_str("line"), py_int(1)]);
	}
	if py_truthy(&py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("list"), py_type_value("tuple")])))) {
		return py_dict_of(vec![py_str("kind"), py_str("list"), py_str("line"), py_int(1), py_str("items"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_v = PyCell::new(py_nil());
for tmp2 in py_iter(&v_value.get()) {
	v_v.set(tmp2);
	tmp1_out.push(fn_ir__option_value(py_nil(), &[v_v.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}]);
	}
	if py_truthy(&py_bool(py_is_instance(v_value.get(), py_type_value("dict")))) {
		return py_dict_of(vec![py_str("kind"), py_str("record"), py_str("line"), py_int(1), py_str("items"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_k = PyCell::new(py_nil());
let v_v = PyCell::new(py_nil());
for tmp2 in py_iter(&py_items(v_value.get())) {
	let tmp3 = py_unpack(tmp2, 2);
	v_k.set(tmp3[0].clone());
	v_v.set(tmp3[1].clone());
	tmp1_out.push(py_list_of(vec![py_string(py_str_of(v_k.get())), fn_ir__option_value(py_nil(), &[v_v.get()], &py_kw_dict(vec![]))]));
}
py_list_of(tmp1_out)
}]);
	}
	return fn_ir__expr(py_nil(), &[v_value.get()], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_options = PyCell::new(py_pos(pos, kw, 0, "options", py_missing()));
	return {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_k = PyCell::new(py_nil());
let v_v = PyCell::new(py_nil());
for tmp2 in py_iter(&py_items({ let tmp1 = v_options.get(); if py_truthy(&tmp1) { tmp1 } else { py_dict_of(vec![]) } })) {
	let tmp3 = py_unpack(tmp2, 2);
	v_k.set(tmp3[0].clone());
	v_v.set(tmp3[1].clone());
	tmp1_out.push(py_string(py_str_of(v_k.get())));
	tmp1_out.push(fn_ir__option_value(py_nil(), &[v_v.get()], &py_kw_dict(vec![])));
}
py_dict_of(tmp1_out)
};
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__expr(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_func = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_tuple_of(vec![py_module_attr("ast_nodes", "Reply"), py_module_attr("ast_nodes", "Send"), py_module_attr("ast_nodes", "Update"), py_module_attr("ast_nodes", "Followup"), py_module_attr("ast_nodes", "EditMessage")])))) {
		return py_dict_of(vec![py_str("kind"), py_str("message_effect"), py_str("stmt"), fn_ir__stmt(py_nil(), &[v_expr.get()], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_expr.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal")))) {
		return py_dict_of(vec![py_str("kind"), py_str("literal"), py_str("value"), py_get_attr(v_expr.get(), "value"), py_str("line"), py_get_attr(v_expr.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "StringTemplate")))) {
		return py_dict_of(vec![py_str("kind"), py_str("template"), py_str("line"), py_get_attr(v_expr.get(), "line"), py_str("parts"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_p = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_expr.get(), "parts")) {
	v_p.set(tmp2);
	tmp1_out.push({ if py_truthy(&py_bool(py_is_instance(v_p.get(), py_type_value("str")))) { v_p.get() } else { fn_ir__expr(py_nil(), &[v_p.get()], &py_kw_dict(vec![])) } });
}
py_list_of(tmp1_out)
}]);
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Var")))) {
		return py_dict_of(vec![py_str("kind"), py_str("var"), py_str("name"), py_get_attr(v_expr.get(), "name"), py_str("line"), py_get_attr(v_expr.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Property")))) {
		return py_dict_of(vec![py_str("kind"), py_str("property"), py_str("name"), py_get_attr(v_expr.get(), "name"), py_str("target"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.get(), "target")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_expr.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Unary")))) {
		return py_dict_of(vec![py_str("kind"), py_str("unary"), py_str("op"), py_get_attr(v_expr.get(), "op"), py_str("operand"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.get(), "operand")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_expr.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Binary")))) {
		return py_dict_of(vec![py_str("kind"), py_str("binary"), py_str("op"), py_get_attr(v_expr.get(), "op"), py_str("left"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.get(), "left")], &py_kw_dict(vec![])), py_str("right"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.get(), "right")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_expr.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "ListLiteral")))) {
		return py_dict_of(vec![py_str("kind"), py_str("list"), py_str("line"), py_get_attr(v_expr.get(), "line"), py_str("items"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_i = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_expr.get(), "items")) {
	v_i.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_i.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}]);
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
		return py_dict_of(vec![py_str("kind"), py_str("record"), py_str("line"), py_get_attr(v_expr.get(), "line"), py_str("items"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_k = PyCell::new(py_nil());
let v_v = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_expr.get(), "items")) {
	let tmp3 = py_unpack(tmp2, 2);
	v_k.set(tmp3[0].clone());
	v_v.set(tmp3[1].clone());
	tmp1_out.push(py_list_of(vec![v_k.get(), fn_ir__expr(py_nil(), &[v_v.get()], &py_kw_dict(vec![]))]));
}
py_list_of(tmp1_out)
}]);
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Index")))) {
		return py_dict_of(vec![py_str("kind"), py_str("index"), py_str("target"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.get(), "target")], &py_kw_dict(vec![])), py_str("index"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.get(), "index")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_expr.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Call")))) {
		v_func.set(py_get_attr(v_expr.get(), "func"));
		if py_truthy(&py_bool(py_is_instance(v_func.get(), py_module_attr("ast_nodes", "Var")))) {
			return py_dict_of(vec![py_str("kind"), py_str("call"), py_str("name"), py_get_attr(v_func.get(), "name"), py_str("args"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_a = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_expr.get(), "args")) {
	v_a.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("line"), py_get_attr(v_expr.get(), "line")]);
		}
		if py_truthy(&py_bool(py_is_instance(v_func.get(), py_module_attr("ast_nodes", "Property")))) {
			return py_dict_of(vec![py_str("kind"), py_str("method"), py_str("target"), fn_ir__expr(py_nil(), &[py_get_attr(v_func.get(), "target")], &py_kw_dict(vec![])), py_str("name"), py_get_attr(v_func.get(), "name"), py_str("args"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_a = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_expr.get(), "args")) {
	v_a.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("line"), py_get_attr(v_expr.get(), "line")]);
		}
	}
	return py_raise_value(fn_ir__unsupported(py_nil(), &[v_expr.get()], &py_kw_dict(vec![])));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__embed(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_embed = PyCell::new(py_pos(pos, kw, 0, "embed", py_missing()));
	return py_dict_of(vec![py_str("line"), py_get_attr(v_embed.get(), "line"), py_str("items"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_key = PyCell::new(py_nil());
let v_line = PyCell::new(py_nil());
let v_value = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_embed.get(), "items")) {
	let tmp3 = py_unpack(tmp2, 3);
	v_key.set(tmp3[0].clone());
	v_value.set(tmp3[1].clone());
	v_line.set(tmp3[2].clone());
	tmp1_out.push(py_list_of(vec![v_key.get(), fn_ir__expr(py_nil(), &[v_value.get()], &py_kw_dict(vec![])), v_line.get()]));
}
py_list_of(tmp1_out)
}, py_str("fields"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_embed.get(), "fields")) {
	v_f.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("name"), fn_ir__expr(py_nil(), &[py_get_attr(v_f.get(), "name")], &py_kw_dict(vec![])), py_str("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_f.get(), "value")], &py_kw_dict(vec![])), py_str("inline"), py_get_attr(v_f.get(), "inline"), py_str("line"), py_get_attr(v_f.get(), "line")]));
}
py_list_of(tmp1_out)
}]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__button(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_button = PyCell::new(py_pos(pos, kw, 0, "button", py_missing()));
	return py_dict_of(vec![py_str("id"), py_get_attr(v_button.get(), "id"), py_str("label"), fn_ir__expr(py_nil(), &[py_get_attr(v_button.get(), "label")], &py_kw_dict(vec![])), py_str("style"), py_get_attr(v_button.get(), "style"), py_str("url"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_button.get(), "url"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_button.get(), "url")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("emoji"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_button.get(), "emoji"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_button.get(), "emoji")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("disabled"), py_get_attr(v_button.get(), "disabled"), py_str("persistent"), py_get_attr(v_button.get(), "persistent"), py_str("line"), py_get_attr(v_button.get(), "line")]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__select_option(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_o = PyCell::new(py_pos(pos, kw, 0, "o", py_missing()));
	return py_dict_of(vec![py_str("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "value")], &py_kw_dict(vec![])), py_str("label"), fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "label")], &py_kw_dict(vec![])), py_str("description"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_o.get(), "description"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "description")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("emoji"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_o.get(), "emoji"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "emoji")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("default"), py_get_attr(v_o.get(), "default"), py_str("line"), py_get_attr(v_o.get(), "line")]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__select(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_select = PyCell::new(py_pos(pos, kw, 0, "select", py_missing()));
	return py_dict_of(vec![py_str("id"), py_get_attr(v_select.get(), "id"), py_str("kind"), py_get_attr(v_select.get(), "kind"), py_str("placeholder"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_select.get(), "placeholder"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_select.get(), "placeholder")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("options"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_o = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_select.get(), "options")) {
	v_o.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "value")], &py_kw_dict(vec![])), py_str("label"), fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "label")], &py_kw_dict(vec![])), py_str("description"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_o.get(), "description"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "description")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("emoji"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_o.get(), "emoji"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "emoji")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("default"), py_get_attr(v_o.get(), "default"), py_str("line"), py_get_attr(v_o.get(), "line")]));
}
py_list_of(tmp1_out)
}, py_str("min_values"), py_get_attr(v_select.get(), "min_values"), py_str("max_values"), py_get_attr(v_select.get(), "max_values"), py_str("disabled"), py_get_attr(v_select.get(), "disabled"), py_str("persistent"), py_get_attr(v_select.get(), "persistent"), py_str("channel_types"), py_builtin("list", &[py_get_attr(v_select.get(), "channel_types")], &py_kw_dict(vec![])), py_str("default"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_select.get(), "default"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_select.get(), "default")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("line"), py_get_attr(v_select.get(), "line")]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__layout_item(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_item = PyCell::new(py_pos(pos, kw, 0, "item", py_missing()));
	let v_accessory = PyCell::new(py_nil());
	let v_accessory_ir = PyCell::new(py_nil());
	v_accessory.set(py_get_attr(v_item.get(), "accessory"));
	if py_truthy(&py_bool(py_is(v_accessory.get(), py_nil()))) {
		v_accessory_ir.set(py_nil());
	} else {
		if py_truthy(&py_bool(py_is_instance(v_accessory.get(), py_module_attr("ast_nodes", "ButtonDecl")))) {
			v_accessory_ir.set(py_dict_of(vec![py_str("button"), fn_ir__button(py_nil(), &[v_accessory.get()], &py_kw_dict(vec![]))]));
		} else {
			v_accessory_ir.set(py_dict_of(vec![py_str("item"), fn_ir__layout_item(py_nil(), &[v_accessory.get()], &py_kw_dict(vec![]))]));
		}
	}
	return py_dict_of(vec![py_str("kind"), py_get_attr(v_item.get(), "kind"), py_str("line"), py_get_attr(v_item.get(), "line"), py_str("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_item.get(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_item.get(), "value")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("children"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_child = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_item.get(), "children")) {
	v_child.set(tmp2);
	tmp1_out.push(fn_ir__layout_item(py_nil(), &[v_child.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("buttons"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_b = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_item.get(), "buttons")) {
	v_b.set(tmp2);
	tmp1_out.push(fn_ir__button(py_nil(), &[v_b.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("selects"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_sel = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_item.get(), "selects")) {
	v_sel.set(tmp2);
	tmp1_out.push(fn_ir__select(py_nil(), &[v_sel.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("accessory"), v_accessory_ir.get(), py_str("options"), fn_ir__options(py_nil(), &[py_get_attr(v_item.get(), "options")], &py_kw_dict(vec![]))]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__layout(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_layout = PyCell::new(py_pos(pos, kw, 0, "layout", py_missing()));
	if py_truthy(&py_bool(py_is(v_layout.get(), py_nil()))) {
		return py_nil();
	}
	return py_dict_of(vec![py_str("line"), py_get_attr(v_layout.get(), "line"), py_str("items"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_item = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_layout.get(), "items")) {
	v_item.set(tmp2);
	tmp1_out.push(fn_ir__layout_item(py_nil(), &[v_item.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__poll(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_poll = PyCell::new(py_pos(pos, kw, 0, "poll", py_missing()));
	if py_truthy(&py_bool(py_is(v_poll.get(), py_nil()))) {
		return py_nil();
	}
	return py_dict_of(vec![py_str("question"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_poll.get(), "question"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_poll.get(), "question")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("answers"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_emoji = PyCell::new(py_nil());
let v_line = PyCell::new(py_nil());
let v_text = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_poll.get(), "answers")) {
	let tmp3 = py_unpack(tmp2, 3);
	v_text.set(tmp3[0].clone());
	v_emoji.set(tmp3[1].clone());
	v_line.set(tmp3[2].clone());
	tmp1_out.push(py_dict_of(vec![py_str("text"), fn_ir__expr(py_nil(), &[v_text.get()], &py_kw_dict(vec![])), py_str("emoji"), { if py_truthy(&py_bool(!py_is(v_emoji.get(), py_nil()))) { fn_ir__expr(py_nil(), &[v_emoji.get()], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("line"), v_line.get()]));
}
py_list_of(tmp1_out)
}, py_str("duration_hours"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_poll.get(), "duration_hours"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_poll.get(), "duration_hours")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("multiple"), py_get_attr(v_poll.get(), "multiple"), py_str("line"), py_get_attr(v_poll.get(), "line")]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__payload(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_stmt = PyCell::new(py_pos(pos, kw, 0, "stmt", py_missing()));
	let v_options = PyCell::new(py_nil());
	let v_payload = PyCell::new(py_nil());
	v_payload.set(py_get_attr_call(v_stmt.get(), py_str("payload"), py_nil(), true));
	v_options.set({ let tmp1 = py_get_attr_call(v_stmt.get(), py_str("options"), py_dict_of(vec![]), true); if py_truthy(&tmp1) { tmp1 } else { py_dict_of(vec![]) } });
	if py_truthy(&{ let tmp2 = py_bool(py_is(v_payload.get(), py_nil())); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", v_options.get()) } }) {
		return py_nil();
	}
	if py_truthy(&py_bool(py_is(v_payload.get(), py_nil()))) {
		return py_dict_of(vec![py_str("line"), py_get_attr(v_stmt.get(), "line"), py_str("content"), py_nil(), py_str("embeds"), py_list_of(vec![]), py_str("buttons"), py_list_of(vec![]), py_str("timeout"), py_nil(), py_str("owner_only"), py_bool(false), py_str("allow_mentions"), py_builtin("list", &[py_dict_get(v_options.get(), py_str("allow_mentions"), py_list_of(vec![]))], &py_kw_dict(vec![])), py_str("allow_targets"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_t = PyCell::new(py_nil());
for tmp2 in py_iter(&py_dict_get(v_options.get(), py_str("allow_targets"), py_list_of(vec![]))) {
	v_t.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_t.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("selects"), py_list_of(vec![]), py_str("poll"), py_nil(), py_str("reference"), { if py_truthy(&py_bool(!py_is(py_dict_get(v_options.get(), py_str("reference"), py_nil()), py_nil()))) { fn_ir__expr(py_nil(), &[py_index(v_options.get(), py_str("reference"))], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("stickers"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_st = PyCell::new(py_nil());
for tmp2 in py_iter(&py_dict_get(v_options.get(), py_str("stickers"), py_list_of(vec![]))) {
	v_st.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_st.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("media_urls"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_kind = PyCell::new(py_nil());
let v_url = PyCell::new(py_nil());
for tmp2 in py_iter(&py_dict_get(v_options.get(), py_str("media_urls"), py_list_of(vec![]))) {
	let tmp3 = py_unpack(tmp2, 2);
	v_kind.set(tmp3[0].clone());
	v_url.set(tmp3[1].clone());
	tmp1_out.push(py_list_of(vec![v_kind.get(), fn_ir__expr(py_nil(), &[v_url.get()], &py_kw_dict(vec![]))]));
}
py_list_of(tmp1_out)
}, py_str("pages"), py_list_of(vec![]), py_str("layout"), py_nil(), py_str("silent"), py_bool(py_truthy(&py_dict_get(v_options.get(), py_str("silent"), py_bool(false)))), py_str("attachments"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_a = PyCell::new(py_nil());
for tmp2 in py_iter(&py_dict_get(v_options.get(), py_str("attachments"), py_list_of(vec![]))) {
	v_a.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("clear_attachments"), py_bool(py_truthy(&py_dict_get(v_options.get(), py_str("clear_attachments"), py_bool(false))))]);
	}
	return py_dict_of(vec![py_str("line"), py_get_attr(v_payload.get(), "line"), py_str("content"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.get(), "content"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_payload.get(), "content")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("embeds"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_e = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_payload.get(), "embeds")) {
	v_e.set(tmp2);
	tmp1_out.push(fn_ir__embed(py_nil(), &[v_e.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("buttons"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_b = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_payload.get(), "buttons")) {
	v_b.set(tmp2);
	tmp1_out.push(fn_ir__button(py_nil(), &[v_b.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("timeout"), py_get_attr(v_payload.get(), "timeout"), py_str("owner_only"), py_get_attr(v_payload.get(), "owner_only"), py_str("allow_mentions"), py_builtin("list", &[py_get_attr(v_payload.get(), "allow_mentions")], &py_kw_dict(vec![])), py_str("allow_targets"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_t = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_payload.get(), "allow_targets")) {
	v_t.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_t.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("selects"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_sel = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_payload.get(), "selects")) {
	v_sel.set(tmp2);
	tmp1_out.push(fn_ir__select(py_nil(), &[v_sel.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("poll"), fn_ir__poll(py_nil(), &[py_get_attr(v_payload.get(), "poll")], &py_kw_dict(vec![])), py_str("reference"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.get(), "reference"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_payload.get(), "reference")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("stickers"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_st = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_payload.get(), "stickers")) {
	v_st.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_st.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("media_urls"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_kind = PyCell::new(py_nil());
let v_url = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_payload.get(), "media_urls")) {
	let tmp3 = py_unpack(tmp2, 2);
	v_kind.set(tmp3[0].clone());
	v_url.set(tmp3[1].clone());
	tmp1_out.push(py_list_of(vec![v_kind.get(), fn_ir__expr(py_nil(), &[v_url.get()], &py_kw_dict(vec![]))]));
}
py_list_of(tmp1_out)
}, py_str("pages"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_page = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_payload.get(), "pages")) {
	v_page.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("content"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_page.get(), "content"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_page.get(), "content")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("embeds"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_e = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_page.get(), "embeds")) {
	v_e.set(tmp2);
	tmp1_out.push(fn_ir__embed(py_nil(), &[v_e.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("line"), py_get_attr(v_page.get(), "line")]));
}
py_list_of(tmp1_out)
}, py_str("layout"), fn_ir__layout(py_nil(), &[py_get_attr(v_payload.get(), "layout")], &py_kw_dict(vec![])), py_str("silent"), py_bool(py_truthy(&py_get_attr(v_payload.get(), "silent"))), py_str("attachments"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_a = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_payload.get(), "attachments")) {
	v_a.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("clear_attachments"), py_bool(py_truthy(&py_get_attr(v_payload.get(), "clear_attachments")))]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__stmt(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_stmt = PyCell::new(py_pos(pos, kw, 0, "stmt", py_missing()));
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Reply")))) {
		return py_dict_of(vec![py_str("op"), py_str("reply"), py_str("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("payload"), fn_ir__payload(py_nil(), &[v_stmt.get()], &py_kw_dict(vec![])), py_str("ephemeral"), py_get_attr(v_stmt.get(), "ephemeral"), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Log")))) {
		return py_dict_of(vec![py_str("op"), py_str("log"), py_str("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])), py_str("level"), py_get_attr(v_stmt.get(), "level"), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "If")))) {
		return py_dict_of(vec![py_str("op"), py_str("if"), py_str("condition"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "condition")], &py_kw_dict(vec![])), py_str("then"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_stmt.get(), "then_body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("else"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_stmt.get(), "else_body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Let")))) {
		return py_dict_of(vec![py_str("op"), py_str("let"), py_str("name"), py_get_attr(v_stmt.get(), "name"), py_str("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&{ let tmp1 = py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Assign"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance(py_get_attr(v_stmt.get(), "target"), py_module_attr("ast_nodes", "Var"))) } }) {
		return py_dict_of(vec![py_str("op"), py_str("assign"), py_str("name"), py_get_attr(py_get_attr(v_stmt.get(), "target"), "name"), py_str("assign_op"), py_get_attr(v_stmt.get(), "op"), py_str("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Stop")))) {
		return py_dict_of(vec![py_str("op"), py_str("stop"), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Return")))) {
		return py_dict_of(vec![py_str("op"), py_str("return"), py_str("line"), py_get_attr(v_stmt.get(), "line"), py_str("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])) } else { py_nil() } }]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "For")))) {
		return py_dict_of(vec![py_str("op"), py_str("for"), py_str("name"), py_get_attr(v_stmt.get(), "name"), py_str("value_name"), py_get_attr(v_stmt.get(), "value_name"), py_str("iterable"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "iterable")], &py_kw_dict(vec![])), py_str("body"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_stmt.get(), "body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "While")))) {
		return py_dict_of(vec![py_str("op"), py_str("while"), py_str("condition"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "condition")], &py_kw_dict(vec![])), py_str("body"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_stmt.get(), "body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&{ let tmp2 = py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Assign"))); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_is_instance(py_get_attr(v_stmt.get(), "target"), py_module_attr("ast_nodes", "Property"))) } }) {
		return py_dict_of(vec![py_str("op"), py_str("assign_property"), py_str("target"), fn_ir__expr(py_nil(), &[py_get_attr(py_get_attr(v_stmt.get(), "target"), "target")], &py_kw_dict(vec![])), py_str("name"), py_get_attr(py_get_attr(v_stmt.get(), "target"), "name"), py_str("assign_op"), py_get_attr(v_stmt.get(), "op"), py_str("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Reset")))) {
		return py_dict_of(vec![py_str("op"), py_str("reset"), py_str("target"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "target")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "ShowModal")))) {
		return py_dict_of(vec![py_str("op"), py_str("show_modal"), py_str("modal"), py_get_attr(v_stmt.get(), "modal_id"), py_str("defaults"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "defaults"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "defaults")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Send")))) {
		return py_dict_of(vec![py_str("op"), py_str("send"), py_str("channel"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "channel")], &py_kw_dict(vec![])), py_str("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("payload"), fn_ir__payload(py_nil(), &[v_stmt.get()], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Update")))) {
		return py_dict_of(vec![py_str("op"), py_str("update"), py_str("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("payload"), fn_ir__payload(py_nil(), &[v_stmt.get()], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Followup")))) {
		return py_dict_of(vec![py_str("op"), py_str("followup"), py_str("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("payload"), fn_ir__payload(py_nil(), &[v_stmt.get()], &py_kw_dict(vec![])), py_str("ephemeral"), py_get_attr(v_stmt.get(), "ephemeral"), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Defer")))) {
		return py_dict_of(vec![py_str("op"), py_str("defer"), py_str("ephemeral"), py_get_attr(v_stmt.get(), "ephemeral"), py_str("thinking"), py_get_attr(v_stmt.get(), "thinking"), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "DisableComponents")))) {
		return py_dict_of(vec![py_str("op"), py_str("disable_components"), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Break")))) {
		return py_dict_of(vec![py_str("op"), py_str("break"), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Continue")))) {
		return py_dict_of(vec![py_str("op"), py_str("continue"), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Try")))) {
		return py_dict_of(vec![py_str("op"), py_str("try"), py_str("body"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_stmt.get(), "body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("catch_name"), py_get_attr(v_stmt.get(), "catch_name"), py_str("catch_body"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_stmt.get(), "catch_body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("finally_body"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_stmt.get(), "finally_body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("has_catch"), py_get_attr(v_stmt.get(), "has_catch"), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Throw")))) {
		return py_dict_of(vec![py_str("op"), py_str("throw"), py_str("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Remind")))) {
		return py_dict_of(vec![py_str("op"), py_str("remind"), py_str("name"), py_get_attr(v_stmt.get(), "name"), py_str("args"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_a = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_stmt.get(), "args")) {
	v_a.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("delay_seconds"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "delay_seconds"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "delay_seconds")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("at_text"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "at_text"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "at_text")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&{ let tmp3 = py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Assign"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_is_instance(py_get_attr(v_stmt.get(), "target"), py_module_attr("ast_nodes", "Index"))) } }) {
		return py_dict_of(vec![py_str("op"), py_str("assign_index"), py_str("target"), fn_ir__expr(py_nil(), &[py_get_attr(py_get_attr(v_stmt.get(), "target"), "target")], &py_kw_dict(vec![])), py_str("index"), fn_ir__expr(py_nil(), &[py_get_attr(py_get_attr(v_stmt.get(), "target"), "index")], &py_kw_dict(vec![])), py_str("assign_op"), py_get_attr(v_stmt.get(), "op"), py_str("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "EditMessage")))) {
		return py_dict_of(vec![py_str("op"), py_str("edit_message"), py_str("target"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "target")], &py_kw_dict(vec![])), py_str("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("payload"), fn_ir__payload(py_nil(), &[v_stmt.get()], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Typing")))) {
		return py_dict_of(vec![py_str("op"), py_str("typing"), py_str("channel"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "channel"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "channel")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "ActionStmt")))) {
		return py_dict_of(vec![py_str("op"), py_str("action"), py_str("name"), py_get_attr(v_stmt.get(), "kind"), py_str("args"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_a = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_stmt.get(), "args")) {
	v_a.set(tmp2);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("options"), fn_ir__options(py_nil(), &[py_get_attr(v_stmt.get(), "options")], &py_kw_dict(vec![])), py_str("payload"), { if py_truthy(&py_bool(!py_is(py_get_attr_call(v_stmt.get(), py_str("payload"), py_nil(), true), py_nil()))) { fn_ir__payload(py_nil(), &[v_stmt.get()], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "PurgeMessages")))) {
		return py_dict_of(vec![py_str("op"), py_str("action"), py_str("name"), py_str("purge_messages"), py_str("args"), py_list_of(vec![fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "channel")], &py_kw_dict(vec![]))]), py_str("options"), fn_ir__options(py_nil(), &[py_get_attr(v_stmt.get(), "options")], &py_kw_dict(vec![])), py_str("payload"), py_nil(), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "ExprStmt")))) {
		return py_dict_of(vec![py_str("op"), py_str("expr"), py_str("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.get(), "value")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_stmt.get(), "line")]);
	}
	return py_raise_value(fn_ir__unsupported(py_nil(), &[v_stmt.get()], &py_kw_dict(vec![])));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__option(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_o = PyCell::new(py_pos(pos, kw, 0, "o", py_missing()));
	return py_dict_of(vec![py_str("name"), py_get_attr(v_o.get(), "name"), py_str("type"), py_get_attr(v_o.get(), "type_name"), py_str("description"), py_get_attr(v_o.get(), "description"), py_str("required"), py_get_attr(v_o.get(), "required"), py_str("default"), { if py_truthy(&py_get_attr(v_o.get(), "has_default")) { py_get_attr(v_o.get(), "default") } else { py_nil() } }, py_str("has_default"), py_get_attr(v_o.get(), "has_default"), py_str("minimum"), py_get_attr(v_o.get(), "minimum"), py_str("maximum"), py_get_attr(v_o.get(), "maximum"), py_str("min_length"), py_get_attr(v_o.get(), "min_length"), py_str("max_length"), py_get_attr(v_o.get(), "max_length"), py_str("choices"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_c = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_o.get(), "choices")) {
	v_c.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("name"), py_get_attr(v_c.get(), "name"), py_str("value"), py_get_attr(v_c.get(), "value")]));
}
py_list_of(tmp1_out)
}, py_str("autocomplete"), py_get_attr(v_o.get(), "autocomplete"), py_str("max_size"), py_get_attr(v_o.get(), "max_size"), py_str("extensions"), py_builtin("list", &[py_get_attr(v_o.get(), "extensions")], &py_kw_dict(vec![])), py_str("name_localizations"), py_builtin("dict", &[py_get_attr(v_o.get(), "name_localizations")], &py_kw_dict(vec![])), py_str("description_localizations"), py_builtin("dict", &[py_get_attr(v_o.get(), "description_localizations")], &py_kw_dict(vec![]))]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__command(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_cmd = PyCell::new(py_pos(pos, kw, 0, "cmd", py_missing()));
	return py_dict_of(vec![py_str("name"), py_get_attr(v_cmd.get(), "name"), py_str("path"), { if py_truthy(&py_get_attr(v_cmd.get(), "path")) { py_builtin("list", &[py_get_attr(v_cmd.get(), "path")], &py_kw_dict(vec![])) } else { py_list_of(vec![py_get_attr(v_cmd.get(), "name")]) } }, py_str("description"), py_get_attr(v_cmd.get(), "description"), py_str("line"), py_get_attr(v_cmd.get(), "line"), py_str("permissions"), py_builtin("list", &[py_get_attr(v_cmd.get(), "permissions")], &py_kw_dict(vec![])), py_str("bot_permissions"), py_builtin("list", &[py_get_attr(v_cmd.get(), "bot_permissions")], &py_kw_dict(vec![])), py_str("bot_owner_only"), py_get_attr(v_cmd.get(), "bot_owner_only"), py_str("guild_only"), py_get_attr(v_cmd.get(), "guild_only"), py_str("kind"), py_get_attr(v_cmd.get(), "kind"), py_str("aliases"), py_builtin("list", &[py_get_attr(v_cmd.get(), "aliases")], &py_kw_dict(vec![])), py_str("prefix"), py_get_attr(v_cmd.get(), "prefix"), py_str("contexts"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_cmd.get(), "contexts"), py_nil()))) { py_builtin("list", &[py_get_attr(v_cmd.get(), "contexts")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("installs"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_cmd.get(), "installs"), py_nil()))) { py_builtin("list", &[py_get_attr(v_cmd.get(), "installs")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("guild_ids"), py_builtin("list", &[py_get_attr(v_cmd.get(), "guild_ids")], &py_kw_dict(vec![])), py_str("cooldown_seconds"), py_get_attr(v_cmd.get(), "cooldown_seconds"), py_str("cooldown_scope"), py_get_attr(v_cmd.get(), "cooldown_scope"), py_str("cooldown_rate"), py_get_attr(v_cmd.get(), "cooldown_rate"), py_str("name_localizations"), py_builtin("dict", &[py_get_attr(v_cmd.get(), "name_localizations")], &py_kw_dict(vec![])), py_str("description_localizations"), py_builtin("dict", &[py_get_attr(v_cmd.get(), "description_localizations")], &py_kw_dict(vec![])), py_str("channel_ids"), py_builtin("list", &[py_get_attr(v_cmd.get(), "channel_ids")], &py_kw_dict(vec![])), py_str("channel_env"), py_get_attr(v_cmd.get(), "channel_env"), py_str("options"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_o = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_cmd.get(), "options")) {
	v_o.set(tmp2);
	tmp1_out.push(fn_ir__option(py_nil(), &[v_o.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("body"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_cmd.get(), "body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__group(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_group = PyCell::new(py_pos(pos, kw, 0, "group", py_missing()));
	return py_dict_of(vec![py_str("name"), py_get_attr(v_group.get(), "name"), py_str("path"), { if py_truthy(&py_get_attr(v_group.get(), "path")) { py_builtin("list", &[py_get_attr(v_group.get(), "path")], &py_kw_dict(vec![])) } else { py_list_of(vec![py_get_attr(v_group.get(), "name")]) } }, py_str("description"), py_get_attr(v_group.get(), "description"), py_str("line"), py_get_attr(v_group.get(), "line"), py_str("permissions"), py_builtin("list", &[py_get_attr(v_group.get(), "permissions")], &py_kw_dict(vec![])), py_str("bot_permissions"), py_builtin("list", &[py_get_attr(v_group.get(), "bot_permissions")], &py_kw_dict(vec![])), py_str("bot_owner_only"), py_get_attr(v_group.get(), "bot_owner_only"), py_str("guild_only"), py_get_attr(v_group.get(), "guild_only"), py_str("contexts"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_group.get(), "contexts"), py_nil()))) { py_builtin("list", &[py_get_attr(v_group.get(), "contexts")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("installs"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_group.get(), "installs"), py_nil()))) { py_builtin("list", &[py_get_attr(v_group.get(), "installs")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("guild_ids"), py_builtin("list", &[py_get_attr(v_group.get(), "guild_ids")], &py_kw_dict(vec![])), py_str("channel_ids"), py_builtin("list", &[py_get_attr(v_group.get(), "channel_ids")], &py_kw_dict(vec![])), py_str("channel_env"), py_get_attr(v_group.get(), "channel_env"), py_str("cooldown_seconds"), py_get_attr(v_group.get(), "cooldown_seconds"), py_str("cooldown_scope"), py_get_attr(v_group.get(), "cooldown_scope"), py_str("cooldown_rate"), py_get_attr(v_group.get(), "cooldown_rate"), py_str("commands"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_c = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_group.get(), "commands")) {
	v_c.set(tmp2);
	tmp1_out.push(py_get_attr(v_c.get(), "name"));
}
py_list_of(tmp1_out)
}, py_str("groups"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_g = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_group.get(), "groups")) {
	v_g.set(tmp2);
	tmp1_out.push(fn_ir__group(py_nil(), &[v_g.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir_compile_program(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_cmd = PyCell::new(py_nil());
	let v_commands = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_is(py_get_attr(v_program.get(), "bot"), py_nil()))) {
		return py_raise_value(py_call(py_class_value("SabaError"), &[py_str("bot宣言がありません。"), py_int(1)], &py_kw_dict(vec![])));
	}
	v_commands.set(py_list_of(vec![]));
	for tmp1 in py_iter(&py_call(py_get_attr(v_program.get(), "slash_commands"), &[], &py_kw_dict(vec![]))) {
		v_cmd.set(tmp1);
		if py_truthy(&py_bool(!py_eq(py_get_attr(v_cmd.get(), "kind"), py_str("slash")))) {
			return py_raise_value(fn_ir__unsupported(py_nil(), &[v_cmd.get()], &py_kw_dict(vec![])));
		}
		let _ = py_append(v_commands.get(), fn_ir__command(py_nil(), &[v_cmd.get()], &py_kw_dict(vec![])));
	}
	return py_dict_of(vec![py_str("format"), G_IR_IR_FORMAT.with(|c| c.borrow().clone()), py_str("version"), G_IR_IR_VERSION.with(|c| c.borrow().clone()), py_str("bot"), py_dict_of(vec![py_str("name"), py_get_attr(py_get_attr(v_program.get(), "bot"), "name"), py_str("intents"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.get(), "bot"), "intents")], &py_kw_dict(vec![])), py_str("presence_status"), py_get_attr(py_get_attr(v_program.get(), "bot"), "presence_status"), py_str("presence_activity"), py_get_attr(py_get_attr(v_program.get(), "bot"), "presence_activity"), py_str("presence_text"), py_get_attr(py_get_attr(v_program.get(), "bot"), "presence_text"), py_str("prefix"), py_get_attr(py_get_attr(v_program.get(), "bot"), "prefix"), py_str("timezone"), py_get_attr(py_get_attr(v_program.get(), "bot"), "timezone_name"), py_str("reminder_restart"), py_get_attr(py_get_attr(v_program.get(), "bot"), "reminder_restart"), py_str("owner_ids"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.get(), "bot"), "owner_ids")], &py_kw_dict(vec![])), py_str("owner_env"), py_get_attr(py_get_attr(v_program.get(), "bot"), "owner_env"), py_str("sync_mode"), py_get_attr(py_get_attr(v_program.get(), "bot"), "sync_mode"), py_str("sync_guild_ids"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.get(), "bot"), "sync_guild_ids")], &py_kw_dict(vec![])), py_str("presence_url"), py_get_attr(py_get_attr(v_program.get(), "bot"), "presence_url"), py_str("voice_recording"), py_get_attr(py_get_attr(v_program.get(), "bot"), "voice_recording"), py_str("shard_mode"), py_get_attr(py_get_attr(v_program.get(), "bot"), "shard_mode"), py_str("shard_count"), py_get_attr(py_get_attr(v_program.get(), "bot"), "shard_count"), py_str("shard_ids"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.get(), "bot"), "shard_ids")], &py_kw_dict(vec![])), py_str("log_level"), py_get_attr(py_get_attr(v_program.get(), "bot"), "log_level"), py_str("log_format"), py_get_attr(py_get_attr(v_program.get(), "bot"), "log_format"), py_str("http_allow_hosts"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.get(), "bot"), "http_allow_hosts")], &py_kw_dict(vec![])), py_str("http_allow_local"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.get(), "bot"), "http_allow_local")], &py_kw_dict(vec![])), py_str("http_allow_http"), py_get_attr(py_get_attr(v_program.get(), "bot"), "http_allow_http"), py_str("http_timeout"), py_get_attr(py_get_attr(v_program.get(), "bot"), "http_timeout"), py_str("http_max_bytes"), py_get_attr(py_get_attr(v_program.get(), "bot"), "http_max_bytes"), py_str("env_allow"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.get(), "bot"), "env_allow")], &py_kw_dict(vec![])), py_str("env_override"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.get(), "bot"), "env_override")], &py_kw_dict(vec![])), py_str("guild_leave"), py_get_attr(py_get_attr(v_program.get(), "bot"), "guild_leave"), py_str("speech_max_chars"), py_get_attr(py_get_attr(v_program.get(), "bot"), "speech_max_chars"), py_str("speech_on_exceed"), py_get_attr(py_get_attr(v_program.get(), "bot"), "speech_on_exceed"), py_str("execution_log"), py_get_attr(py_get_attr(v_program.get(), "bot"), "execution_log"), py_str("external_commands"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_decl = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(py_get_attr(v_program.get(), "bot"), "external_commands")) {
	v_decl.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("name"), py_get_attr(v_decl.get(), "name"), py_str("command"), py_get_attr(v_decl.get(), "command"), py_str("timeout_seconds"), py_get_attr(v_decl.get(), "timeout_seconds"), py_str("max_output_bytes"), py_get_attr(v_decl.get(), "max_output_bytes"), py_str("max_input_bytes"), py_get_attr(v_decl.get(), "max_input_bytes"), py_str("line"), py_get_attr(v_decl.get(), "line")]));
}
py_list_of(tmp1_out)
}]), py_str("handlers"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_h = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "handlers")) {
	v_h.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("event"), py_get_attr(v_h.get(), "event"), py_str("target_id"), py_get_attr(v_h.get(), "target_id"), py_str("line"), py_get_attr(v_h.get(), "line"), py_str("permissions"), py_builtin("list", &[py_get_attr(v_h.get(), "permissions")], &py_kw_dict(vec![])), py_str("bot_permissions"), py_builtin("list", &[py_get_attr(v_h.get(), "bot_permissions")], &py_kw_dict(vec![])), py_str("bot_owner_only"), py_get_attr(v_h.get(), "bot_owner_only"), py_str("guild_only"), py_get_attr(v_h.get(), "guild_only"), py_str("body"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_h.get(), "body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}, py_str("commands"), v_commands.get(), py_str("command_groups"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_g = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "command_groups")) {
	v_g.set(tmp2);
	tmp1_out.push(fn_ir__group(py_nil(), &[v_g.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("stores"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_st = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "stores")) {
	v_st.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("scope"), py_get_attr(v_st.get(), "scope"), py_str("shared"), py_get_attr(v_st.get(), "shared"), py_str("line"), py_get_attr(v_st.get(), "line"), py_str("fields"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_st.get(), "fields")) {
	v_f.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("name"), py_get_attr(v_f.get(), "name"), py_str("type"), py_get_attr(v_f.get(), "type_name"), py_str("default"), { if py_truthy(&py_get_attr(v_f.get(), "has_default")) { py_get_attr(v_f.get(), "default") } else { py_nil() } }, py_str("has_default"), py_get_attr(v_f.get(), "has_default"), py_str("shared"), py_call(py_get_attr(v_st.get(), "is_shared"), &[v_f.get()], &py_kw_dict(vec![]))]));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}, py_str("schedules"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_sc = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "schedules")) {
	v_sc.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("name"), py_get_attr(v_sc.get(), "name"), py_str("kind"), py_get_attr(v_sc.get(), "kind"), py_str("time"), py_get_attr(v_sc.get(), "time_text"), py_str("timezone"), py_get_attr(v_sc.get(), "timezone_name"), py_str("interval_seconds"), py_get_attr(v_sc.get(), "interval_seconds"), py_str("per_guild"), py_get_attr(v_sc.get(), "per_guild"), py_str("line"), py_get_attr(v_sc.get(), "line"), py_str("permissions"), py_builtin("list", &[py_get_attr(v_sc.get(), "permissions")], &py_kw_dict(vec![])), py_str("bot_permissions"), py_builtin("list", &[py_get_attr(v_sc.get(), "bot_permissions")], &py_kw_dict(vec![])), py_str("bot_owner_only"), py_get_attr(v_sc.get(), "bot_owner_only"), py_str("body"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_sc.get(), "body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}, py_str("modals"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_m = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "modals")) {
	v_m.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("id"), py_get_attr(v_m.get(), "id"), py_str("title"), py_get_attr(v_m.get(), "title"), py_str("line"), py_get_attr(v_m.get(), "line"), py_str("fields"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_m.get(), "fields")) {
	v_f.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("name"), py_get_attr(v_f.get(), "name"), py_str("label"), py_get_attr(v_f.get(), "label"), py_str("style"), py_get_attr(v_f.get(), "style"), py_str("required"), py_get_attr(v_f.get(), "required"), py_str("placeholder"), py_get_attr(v_f.get(), "placeholder"), py_str("default"), py_get_attr(v_f.get(), "default"), py_str("min_length"), py_get_attr(v_f.get(), "min_length"), py_str("max_length"), py_get_attr(v_f.get(), "max_length"), py_str("kind"), py_get_attr(v_f.get(), "kind"), py_str("description"), py_get_attr(v_f.get(), "description"), py_str("options"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_o = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_f.get(), "options")) {
	v_o.set(tmp2);
	tmp1_out.push(fn_ir__select_option(py_nil(), &[v_o.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("min_values"), py_get_attr(v_f.get(), "min_values"), py_str("max_values"), py_get_attr(v_f.get(), "max_values"), py_str("channel_types"), py_builtin("list", &[py_get_attr(v_f.get(), "channel_types")], &py_kw_dict(vec![])), py_str("default_expr"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_f.get(), "default_expr"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_f.get(), "default_expr")], &py_kw_dict(vec![])) } else { py_nil() } }, py_str("max_size"), py_get_attr(v_f.get(), "max_size"), py_str("extensions"), py_builtin("list", &[py_get_attr(v_f.get(), "extensions")], &py_kw_dict(vec![]))]));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}, py_str("context_menus"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_c = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "context_menus")) {
	v_c.set(tmp2);
	tmp1_out.push(fn_ir__command(py_nil(), &[v_c.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("prefix_commands"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_c = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "prefix_commands")) {
	v_c.set(tmp2);
	tmp1_out.push(fn_ir__command(py_nil(), &[v_c.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}, py_str("reminders"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_r = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "reminders")) {
	v_r.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("name"), py_get_attr(v_r.get(), "name"), py_str("params"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_p = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_r.get(), "params")) {
	v_p.set(tmp2);
	tmp1_out.push(py_index(v_p.get(), py_int(0)));
}
py_list_of(tmp1_out)
}, py_str("param_types"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_p = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_r.get(), "params")) {
	v_p.set(tmp2);
	tmp1_out.push(py_index(v_p.get(), py_int(1)));
}
py_list_of(tmp1_out)
}, py_str("line"), py_get_attr(v_r.get(), "line"), py_str("permissions"), py_builtin("list", &[py_get_attr(v_r.get(), "permissions")], &py_kw_dict(vec![])), py_str("bot_permissions"), py_builtin("list", &[py_get_attr(v_r.get(), "bot_permissions")], &py_kw_dict(vec![])), py_str("bot_owner_only"), py_get_attr(v_r.get(), "bot_owner_only"), py_str("guild_only"), py_get_attr(v_r.get(), "guild_only"), py_str("body"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_r.get(), "body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}, py_str("histories"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_h = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "histories")) {
	v_h.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("name"), py_get_attr(v_h.get(), "name"), py_str("limit"), py_get_attr(v_h.get(), "limit"), py_str("shared"), py_get_attr(v_h.get(), "shared"), py_str("line"), py_get_attr(v_h.get(), "line")]));
}
py_list_of(tmp1_out)
}, py_str("functions"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "functions")) {
	v_f.set(tmp2);
	tmp1_out.push(py_dict_of(vec![py_str("name"), py_get_attr(v_f.get(), "name"), py_str("params"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_p = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_f.get(), "params")) {
	v_p.set(tmp2);
	tmp1_out.push(py_index(v_p.get(), py_int(0)));
}
py_list_of(tmp1_out)
}, py_str("param_types"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_p = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_f.get(), "params")) {
	v_p.set(tmp2);
	tmp1_out.push(py_index(v_p.get(), py_int(1)));
}
py_list_of(tmp1_out)
}, py_str("permissions"), py_builtin("list", &[py_get_attr(v_f.get(), "permissions")], &py_kw_dict(vec![])), py_str("bot_permissions"), py_builtin("list", &[py_get_attr(v_f.get(), "bot_permissions")], &py_kw_dict(vec![])), py_str("bot_owner_only"), py_get_attr(v_f.get(), "bot_owner_only"), py_str("guild_only"), py_get_attr(v_f.get(), "guild_only"), py_str("line"), py_get_attr(v_f.get(), "line"), py_str("body"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_s = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_f.get(), "body")) {
	v_s.set(tmp2);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn py_init_ir() {
	G_IR_IR_FORMAT.with(|c| *c.borrow_mut() = py_str("sabalang-ir"));
	G_IR_IR_VERSION.with(|c| *c.borrow_mut() = py_int(5));
	G_IR_SUPPORTED_IR_VERSIONS.with(|c| *c.borrow_mut() = py_tuple_of(vec![py_int(1), py_int(2), py_int(3), py_int(4), py_int(5)]));
}
