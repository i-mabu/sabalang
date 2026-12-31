// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/ir.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること
// 💡 Pythonのローカルは冒頭で全てnil宣言するため、
// 💡 未使用代入等の警告は生成関数ごとに許可している

thread_local! { static G_IR_IR_FORMAT: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_IR_IR_VERSION: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_IR_SUPPORTED_IR_VERSIONS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__unsupported(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_node: PyValue = py_pos(pos, kw, 0, "node", py_missing());
	let mut v_label: PyValue = py_nil();
	let mut v_line: PyValue = py_nil();
	let mut v_names: PyValue = py_nil();
	v_line = py_get_attr_or(v_node.clone(), "line", || py_int(1));
	v_names = py_dict_of(vec![py_str_lit("Reply"), py_str_lit("未対応のpayload付きreply"), py_str_lit("Send"), py_str_lit("未対応のpayload付きsend"), py_str_lit("Update"), py_str_lit("未対応のpayload付きupdate"), py_str_lit("Followup"), py_str_lit("未対応のpayload付きfollowup"), py_str_lit("ActionStmt"), py_str_lit("Discord操作の文"), py_str_lit("Call"), py_str_lit("メソッド呼び出し")]);
	v_label = py_dict_get(v_names.clone(), py_get_attr(py_type_call(v_node.clone()), "__name__"), py_get_attr(py_type_call(v_node.clone()), "__name__"));
	return py_construct_named("SabaError", &[{
let mut tmp2 = String::new();
tmp2.push_str("中間表現への変換はまだ対応していません: ");
py_push_str_of(&mut tmp2, &v_label.clone());
tmp2.push_str("（");
py_push_str_of(&mut tmp2, &v_line.clone());
tmp2.push_str("行目）。Python版ではそのまま実行できます。IRで使える範囲はIR.mdの「現在の対応範囲」を確認してください。");
py_string(tmp2)
}, v_line.clone()], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__option_value(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_value: PyValue = py_pos(pos, kw, 0, "value", py_missing());
	if py_truthy(&{ let tmp1 = py_bool(py_is(v_value.clone(), py_nil())); if py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance_named(v_value.clone(), &["str", "int", "float", "bool"])) } }) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("literal"), py_str_lit("value"), v_value.clone(), py_str_lit("line"), py_int(1)]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_value.clone(), &["list", "tuple"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("list"), py_str_lit("line"), py_int(1), py_str_lit("items"), {
let tmp2 = v_value.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_v = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_v.set(tmp3);
	tmp1_out.push(fn_ir__option_value(py_nil(), &[v_v.get()], &py_nil()));
}
py_list_of(tmp1_out)
}]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_value.clone(), &["dict"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("record"), py_str_lit("line"), py_int(1), py_str_lit("items"), {
let tmp2 = py_items(v_value.clone());
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_k = PyCell::new(py_nil());
let v_v = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 2);
	v_k.set(tmp4[0].clone());
	v_v.set(tmp4[1].clone());
	tmp1_out.push(py_list_of(vec![py_to_str_value(v_k.get()), fn_ir__option_value(py_nil(), &[v_v.get()], &py_nil())]));
}
py_list_of(tmp1_out)
}]);
	}
	return fn_ir__expr(py_nil(), &[v_value.clone()], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_options: PyValue = py_pos(pos, kw, 0, "options", py_missing());
	return {
let tmp2 = py_items({ let tmp1 = v_options.clone(); if py_truthy(&tmp1) { tmp1 } else { py_dict_of(vec![]) } });
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2) * 2);
let v_k = PyCell::new(py_nil());
let v_v = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 2);
	v_k.set(tmp4[0].clone());
	v_v.set(tmp4[1].clone());
	tmp1_out.push(py_to_str_value(v_k.get()));
	tmp1_out.push(fn_ir__option_value(py_nil(), &[v_v.get()], &py_nil()));
}
py_dict_of(tmp1_out)
};
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__expr(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_expr: PyValue = py_pos(pos, kw, 0, "expr", py_missing());
	let mut v_func: PyValue = py_nil();
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Reply", "Send", "Update", "Followup", "EditMessage"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("message_effect"), py_str_lit("stmt"), fn_ir__stmt(py_nil(), &[v_expr.clone()], &py_nil()), py_str_lit("line"), py_get_attr(v_expr.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Literal"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("literal"), py_str_lit("value"), py_get_attr(v_expr.clone(), "value"), py_str_lit("line"), py_get_attr(v_expr.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["StringTemplate"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("template"), py_str_lit("line"), py_get_attr(v_expr.clone(), "line"), py_str_lit("parts"), {
let tmp2 = py_get_attr(v_expr.clone(), "parts");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_p = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_p.set(tmp3);
	tmp1_out.push({ if py_truthy(&py_bool(py_is_instance_named(v_p.get(), &["str"]))) { v_p.get() } else { fn_ir__expr(py_nil(), &[v_p.get()], &py_nil()) } });
}
py_list_of(tmp1_out)
}]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Var"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("var"), py_str_lit("name"), py_get_attr(v_expr.clone(), "name"), py_str_lit("line"), py_get_attr(v_expr.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Property"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("property"), py_str_lit("name"), py_get_attr(v_expr.clone(), "name"), py_str_lit("target"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.clone(), "target")], &py_nil()), py_str_lit("line"), py_get_attr(v_expr.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Unary"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("unary"), py_str_lit("op"), py_get_attr(v_expr.clone(), "op"), py_str_lit("operand"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.clone(), "operand")], &py_nil()), py_str_lit("line"), py_get_attr(v_expr.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Binary"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("binary"), py_str_lit("op"), py_get_attr(v_expr.clone(), "op"), py_str_lit("left"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.clone(), "left")], &py_nil()), py_str_lit("right"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.clone(), "right")], &py_nil()), py_str_lit("line"), py_get_attr(v_expr.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["ListLiteral"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("list"), py_str_lit("line"), py_get_attr(v_expr.clone(), "line"), py_str_lit("items"), {
let tmp2 = py_get_attr(v_expr.clone(), "items");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_i = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_i.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_i.get()], &py_nil()));
}
py_list_of(tmp1_out)
}]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["RecordLiteral"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("record"), py_str_lit("line"), py_get_attr(v_expr.clone(), "line"), py_str_lit("items"), {
let tmp2 = py_get_attr(v_expr.clone(), "items");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_k = PyCell::new(py_nil());
let v_v = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 2);
	v_k.set(tmp4[0].clone());
	v_v.set(tmp4[1].clone());
	tmp1_out.push(py_list_of(vec![v_k.get(), fn_ir__expr(py_nil(), &[v_v.get()], &py_nil())]));
}
py_list_of(tmp1_out)
}]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Index"]))) {
		return py_dict_of(vec![py_str_lit("kind"), py_str_lit("index"), py_str_lit("target"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.clone(), "target")], &py_nil()), py_str_lit("index"), fn_ir__expr(py_nil(), &[py_get_attr(v_expr.clone(), "index")], &py_nil()), py_str_lit("line"), py_get_attr(v_expr.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Call"]))) {
		v_func = py_get_attr(v_expr.clone(), "func");
		if py_truthy(&py_bool(py_is_instance_named(v_func.clone(), &["Var"]))) {
			return py_dict_of(vec![py_str_lit("kind"), py_str_lit("call"), py_str_lit("name"), py_get_attr(v_func.clone(), "name"), py_str_lit("args"), {
let tmp2 = py_get_attr(v_expr.clone(), "args");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_a = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_a.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("line"), py_get_attr(v_expr.clone(), "line")]);
		}
		if py_truthy(&py_bool(py_is_instance_named(v_func.clone(), &["Property"]))) {
			return py_dict_of(vec![py_str_lit("kind"), py_str_lit("method"), py_str_lit("target"), fn_ir__expr(py_nil(), &[py_get_attr(v_func.clone(), "target")], &py_nil()), py_str_lit("name"), py_get_attr(v_func.clone(), "name"), py_str_lit("args"), {
let tmp2 = py_get_attr(v_expr.clone(), "args");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_a = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_a.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("line"), py_get_attr(v_expr.clone(), "line")]);
		}
	}
	return py_raise_value(fn_ir__unsupported(py_nil(), &[v_expr.clone()], &py_nil()));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__embed(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_embed: PyValue = py_pos(pos, kw, 0, "embed", py_missing());
	return py_dict_of(vec![py_str_lit("line"), py_get_attr(v_embed.clone(), "line"), py_str_lit("items"), {
let tmp2 = py_get_attr(v_embed.clone(), "items");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_key = PyCell::new(py_nil());
let v_line = PyCell::new(py_nil());
let v_value = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 3);
	v_key.set(tmp4[0].clone());
	v_value.set(tmp4[1].clone());
	v_line.set(tmp4[2].clone());
	tmp1_out.push(py_list_of(vec![v_key.get(), fn_ir__expr(py_nil(), &[v_value.get()], &py_nil()), v_line.get()]));
}
py_list_of(tmp1_out)
}, py_str_lit("fields"), {
let tmp2 = py_get_attr(v_embed.clone(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("name"), fn_ir__expr(py_nil(), &[py_get_attr(v_f.get(), "name")], &py_nil()), py_str_lit("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_f.get(), "value")], &py_nil()), py_str_lit("inline"), py_get_attr(v_f.get(), "inline"), py_str_lit("line"), py_get_attr(v_f.get(), "line")]));
}
py_list_of(tmp1_out)
}]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__button(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_button: PyValue = py_pos(pos, kw, 0, "button", py_missing());
	return py_dict_of(vec![py_str_lit("id"), py_get_attr(v_button.clone(), "id"), py_str_lit("label"), fn_ir__expr(py_nil(), &[py_get_attr(v_button.clone(), "label")], &py_nil()), py_str_lit("style"), py_get_attr(v_button.clone(), "style"), py_str_lit("url"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_button.clone(), "url"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_button.clone(), "url")], &py_nil()) } else { py_nil() } }, py_str_lit("emoji"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_button.clone(), "emoji"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_button.clone(), "emoji")], &py_nil()) } else { py_nil() } }, py_str_lit("disabled"), py_get_attr(v_button.clone(), "disabled"), py_str_lit("persistent"), py_get_attr(v_button.clone(), "persistent"), py_str_lit("line"), py_get_attr(v_button.clone(), "line")]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__select_option(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_o: PyValue = py_pos(pos, kw, 0, "o", py_missing());
	return py_dict_of(vec![py_str_lit("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_o.clone(), "value")], &py_nil()), py_str_lit("label"), fn_ir__expr(py_nil(), &[py_get_attr(v_o.clone(), "label")], &py_nil()), py_str_lit("description"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_o.clone(), "description"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_o.clone(), "description")], &py_nil()) } else { py_nil() } }, py_str_lit("emoji"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_o.clone(), "emoji"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_o.clone(), "emoji")], &py_nil()) } else { py_nil() } }, py_str_lit("default"), py_get_attr(v_o.clone(), "default"), py_str_lit("line"), py_get_attr(v_o.clone(), "line")]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__select(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_select: PyValue = py_pos(pos, kw, 0, "select", py_missing());
	return py_dict_of(vec![py_str_lit("id"), py_get_attr(v_select.clone(), "id"), py_str_lit("kind"), py_get_attr(v_select.clone(), "kind"), py_str_lit("placeholder"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_select.clone(), "placeholder"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_select.clone(), "placeholder")], &py_nil()) } else { py_nil() } }, py_str_lit("options"), {
let tmp2 = py_get_attr(v_select.clone(), "options");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_o = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_o.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "value")], &py_nil()), py_str_lit("label"), fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "label")], &py_nil()), py_str_lit("description"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_o.get(), "description"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "description")], &py_nil()) } else { py_nil() } }, py_str_lit("emoji"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_o.get(), "emoji"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_o.get(), "emoji")], &py_nil()) } else { py_nil() } }, py_str_lit("default"), py_get_attr(v_o.get(), "default"), py_str_lit("line"), py_get_attr(v_o.get(), "line")]));
}
py_list_of(tmp1_out)
}, py_str_lit("min_values"), py_get_attr(v_select.clone(), "min_values"), py_str_lit("max_values"), py_get_attr(v_select.clone(), "max_values"), py_str_lit("disabled"), py_get_attr(v_select.clone(), "disabled"), py_str_lit("persistent"), py_get_attr(v_select.clone(), "persistent"), py_str_lit("channel_types"), py_builtin("list", &[py_get_attr(v_select.clone(), "channel_types")], &py_nil()), py_str_lit("default"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_select.clone(), "default"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_select.clone(), "default")], &py_nil()) } else { py_nil() } }, py_str_lit("line"), py_get_attr(v_select.clone(), "line")]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__layout_item(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_item: PyValue = py_pos(pos, kw, 0, "item", py_missing());
	let mut v_accessory: PyValue = py_nil();
	let mut v_accessory_ir: PyValue = py_nil();
	v_accessory = py_get_attr(v_item.clone(), "accessory");
	if py_truthy(&py_bool(py_is(v_accessory.clone(), py_nil()))) {
		v_accessory_ir = py_nil();
	} else {
		if py_truthy(&py_bool(py_is_instance_named(v_accessory.clone(), &["ButtonDecl"]))) {
			v_accessory_ir = py_dict_of(vec![py_str_lit("button"), fn_ir__button(py_nil(), &[v_accessory.clone()], &py_nil())]);
		} else {
			v_accessory_ir = py_dict_of(vec![py_str_lit("item"), fn_ir__layout_item(py_nil(), &[v_accessory.clone()], &py_nil())]);
		}
	}
	return py_dict_of(vec![py_str_lit("kind"), py_get_attr(v_item.clone(), "kind"), py_str_lit("line"), py_get_attr(v_item.clone(), "line"), py_str_lit("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_item.clone(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_item.clone(), "value")], &py_nil()) } else { py_nil() } }, py_str_lit("children"), {
let tmp2 = py_get_attr(v_item.clone(), "children");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_child = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_child.set(tmp3);
	tmp1_out.push(fn_ir__layout_item(py_nil(), &[v_child.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("buttons"), {
let tmp2 = py_get_attr(v_item.clone(), "buttons");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_b = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_b.set(tmp3);
	tmp1_out.push(fn_ir__button(py_nil(), &[v_b.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("selects"), {
let tmp2 = py_get_attr(v_item.clone(), "selects");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_sel = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_sel.set(tmp3);
	tmp1_out.push(fn_ir__select(py_nil(), &[v_sel.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("accessory"), v_accessory_ir.clone(), py_str_lit("options"), fn_ir__options(py_nil(), &[py_get_attr(v_item.clone(), "options")], &py_nil())]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__layout(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_layout: PyValue = py_pos(pos, kw, 0, "layout", py_missing());
	if py_truthy(&py_bool(py_is(v_layout.clone(), py_nil()))) {
		return py_nil();
	}
	return py_dict_of(vec![py_str_lit("line"), py_get_attr(v_layout.clone(), "line"), py_str_lit("items"), {
let tmp2 = py_get_attr(v_layout.clone(), "items");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_item = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_item.set(tmp3);
	tmp1_out.push(fn_ir__layout_item(py_nil(), &[v_item.get()], &py_nil()));
}
py_list_of(tmp1_out)
}]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__poll(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_poll: PyValue = py_pos(pos, kw, 0, "poll", py_missing());
	if py_truthy(&py_bool(py_is(v_poll.clone(), py_nil()))) {
		return py_nil();
	}
	return py_dict_of(vec![py_str_lit("question"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_poll.clone(), "question"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_poll.clone(), "question")], &py_nil()) } else { py_nil() } }, py_str_lit("answers"), {
let tmp2 = py_get_attr(v_poll.clone(), "answers");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_emoji = PyCell::new(py_nil());
let v_line = PyCell::new(py_nil());
let v_text = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 3);
	v_text.set(tmp4[0].clone());
	v_emoji.set(tmp4[1].clone());
	v_line.set(tmp4[2].clone());
	tmp1_out.push(py_dict_of(vec![py_str_lit("text"), fn_ir__expr(py_nil(), &[v_text.get()], &py_nil()), py_str_lit("emoji"), { if py_truthy(&py_bool(!py_is(v_emoji.get(), py_nil()))) { fn_ir__expr(py_nil(), &[v_emoji.get()], &py_nil()) } else { py_nil() } }, py_str_lit("line"), v_line.get()]));
}
py_list_of(tmp1_out)
}, py_str_lit("duration_hours"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_poll.clone(), "duration_hours"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_poll.clone(), "duration_hours")], &py_nil()) } else { py_nil() } }, py_str_lit("multiple"), py_get_attr(v_poll.clone(), "multiple"), py_str_lit("line"), py_get_attr(v_poll.clone(), "line")]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__payload(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_stmt: PyValue = py_pos(pos, kw, 0, "stmt", py_missing());
	let mut v_options: PyValue = py_nil();
	let mut v_payload: PyValue = py_nil();
	v_payload = py_get_attr_or(v_stmt.clone(), "payload", || py_nil());
	v_options = { let tmp1 = py_get_attr_or(v_stmt.clone(), "options", || py_dict_of(vec![])); if py_truthy(&tmp1) { tmp1 } else { py_dict_of(vec![]) } };
	if py_truthy(&{ let tmp2 = py_bool(py_is(v_payload.clone(), py_nil())); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op(0, v_options.clone()) } }) {
		return py_nil();
	}
	if py_truthy(&py_bool(py_is(v_payload.clone(), py_nil()))) {
		return py_dict_of(vec![py_str_lit("line"), py_get_attr(v_stmt.clone(), "line"), py_str_lit("content"), py_nil(), py_str_lit("embeds"), py_list_of(vec![]), py_str_lit("buttons"), py_list_of(vec![]), py_str_lit("timeout"), py_nil(), py_str_lit("owner_only"), py_bool(false), py_str_lit("allow_mentions"), py_builtin("list", &[py_dict_get_or(v_options.clone(), py_str_lit("allow_mentions"), || py_list_of(vec![]))], &py_nil()), py_str_lit("allow_targets"), {
let tmp2 = py_dict_get_or(v_options.clone(), py_str_lit("allow_targets"), || py_list_of(vec![]));
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_t = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_t.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_t.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("selects"), py_list_of(vec![]), py_str_lit("poll"), py_nil(), py_str_lit("reference"), { if py_truthy(&py_bool(!py_is(py_dict_get(v_options.clone(), py_str_lit("reference"), py_nil()), py_nil()))) { fn_ir__expr(py_nil(), &[py_index(v_options.clone(), py_str_lit("reference"))], &py_nil()) } else { py_nil() } }, py_str_lit("stickers"), {
let tmp2 = py_dict_get_or(v_options.clone(), py_str_lit("stickers"), || py_list_of(vec![]));
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_st = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_st.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_st.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("media_urls"), {
let tmp2 = py_dict_get_or(v_options.clone(), py_str_lit("media_urls"), || py_list_of(vec![]));
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_kind = PyCell::new(py_nil());
let v_url = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 2);
	v_kind.set(tmp4[0].clone());
	v_url.set(tmp4[1].clone());
	tmp1_out.push(py_list_of(vec![v_kind.get(), fn_ir__expr(py_nil(), &[v_url.get()], &py_nil())]));
}
py_list_of(tmp1_out)
}, py_str_lit("pages"), py_list_of(vec![]), py_str_lit("layout"), py_nil(), py_str_lit("silent"), py_bool(py_truthy(&py_dict_get(v_options.clone(), py_str_lit("silent"), py_bool(false)))), py_str_lit("attachments"), {
let tmp2 = py_dict_get_or(v_options.clone(), py_str_lit("attachments"), || py_list_of(vec![]));
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_a = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_a.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("clear_attachments"), py_bool(py_truthy(&py_dict_get(v_options.clone(), py_str_lit("clear_attachments"), py_bool(false))))]);
	}
	return py_dict_of(vec![py_str_lit("line"), py_get_attr(v_payload.clone(), "line"), py_str_lit("content"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.clone(), "content"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_payload.clone(), "content")], &py_nil()) } else { py_nil() } }, py_str_lit("embeds"), {
let tmp2 = py_get_attr(v_payload.clone(), "embeds");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_e = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_e.set(tmp3);
	tmp1_out.push(fn_ir__embed(py_nil(), &[v_e.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("buttons"), {
let tmp2 = py_get_attr(v_payload.clone(), "buttons");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_b = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_b.set(tmp3);
	tmp1_out.push(fn_ir__button(py_nil(), &[v_b.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("timeout"), py_get_attr(v_payload.clone(), "timeout"), py_str_lit("owner_only"), py_get_attr(v_payload.clone(), "owner_only"), py_str_lit("allow_mentions"), py_builtin("list", &[py_get_attr(v_payload.clone(), "allow_mentions")], &py_nil()), py_str_lit("allow_targets"), {
let tmp2 = py_get_attr(v_payload.clone(), "allow_targets");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_t = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_t.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_t.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("selects"), {
let tmp2 = py_get_attr(v_payload.clone(), "selects");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_sel = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_sel.set(tmp3);
	tmp1_out.push(fn_ir__select(py_nil(), &[v_sel.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("poll"), fn_ir__poll(py_nil(), &[py_get_attr(v_payload.clone(), "poll")], &py_nil()), py_str_lit("reference"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.clone(), "reference"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_payload.clone(), "reference")], &py_nil()) } else { py_nil() } }, py_str_lit("stickers"), {
let tmp2 = py_get_attr(v_payload.clone(), "stickers");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_st = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_st.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_st.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("media_urls"), {
let tmp2 = py_get_attr(v_payload.clone(), "media_urls");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_kind = PyCell::new(py_nil());
let v_url = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 2);
	v_kind.set(tmp4[0].clone());
	v_url.set(tmp4[1].clone());
	tmp1_out.push(py_list_of(vec![v_kind.get(), fn_ir__expr(py_nil(), &[v_url.get()], &py_nil())]));
}
py_list_of(tmp1_out)
}, py_str_lit("pages"), {
let tmp2 = py_get_attr(v_payload.clone(), "pages");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_page = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_page.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("content"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_page.get(), "content"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_page.get(), "content")], &py_nil()) } else { py_nil() } }, py_str_lit("embeds"), {
let tmp2 = py_get_attr(v_page.get(), "embeds");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_e = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_e.set(tmp3);
	tmp1_out.push(fn_ir__embed(py_nil(), &[v_e.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("line"), py_get_attr(v_page.get(), "line")]));
}
py_list_of(tmp1_out)
}, py_str_lit("layout"), fn_ir__layout(py_nil(), &[py_get_attr(v_payload.clone(), "layout")], &py_nil()), py_str_lit("silent"), py_bool(py_truthy(&py_get_attr(v_payload.clone(), "silent"))), py_str_lit("attachments"), {
let tmp2 = py_get_attr(v_payload.clone(), "attachments");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_a = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_a.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("clear_attachments"), py_bool(py_truthy(&py_get_attr(v_payload.clone(), "clear_attachments")))]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__stmt(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_stmt: PyValue = py_pos(pos, kw, 0, "stmt", py_missing());
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Reply"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("reply"), py_str_lit("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()) } else { py_nil() } }, py_str_lit("payload"), fn_ir__payload(py_nil(), &[v_stmt.clone()], &py_nil()), py_str_lit("ephemeral"), py_get_attr(v_stmt.clone(), "ephemeral"), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Log"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("log"), py_str_lit("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()), py_str_lit("level"), py_get_attr(v_stmt.clone(), "level"), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["If"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("if"), py_str_lit("condition"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "condition")], &py_nil()), py_str_lit("then"), {
let tmp2 = py_get_attr(v_stmt.clone(), "then_body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("else"), {
let tmp2 = py_get_attr(v_stmt.clone(), "else_body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Let"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("let"), py_str_lit("name"), py_get_attr(v_stmt.clone(), "name"), py_str_lit("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&{ let tmp1 = py_bool(py_is_instance_named(v_stmt.clone(), &["Assign"])); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance_named(py_get_attr(v_stmt.clone(), "target"), &["Var"])) } }) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("assign"), py_str_lit("name"), py_get_attr(py_get_attr(v_stmt.clone(), "target"), "name"), py_str_lit("assign_op"), py_get_attr(v_stmt.clone(), "op"), py_str_lit("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Stop"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("stop"), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Return"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("return"), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line"), py_str_lit("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()) } else { py_nil() } }]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["For"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("for"), py_str_lit("name"), py_get_attr(v_stmt.clone(), "name"), py_str_lit("value_name"), py_get_attr(v_stmt.clone(), "value_name"), py_str_lit("iterable"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "iterable")], &py_nil()), py_str_lit("body"), {
let tmp2 = py_get_attr(v_stmt.clone(), "body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["While"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("while"), py_str_lit("condition"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "condition")], &py_nil()), py_str_lit("body"), {
let tmp2 = py_get_attr(v_stmt.clone(), "body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&{ let tmp2 = py_bool(py_is_instance_named(v_stmt.clone(), &["Assign"])); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_is_instance_named(py_get_attr(v_stmt.clone(), "target"), &["Property"])) } }) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("assign_property"), py_str_lit("target"), fn_ir__expr(py_nil(), &[py_get_attr(py_get_attr(v_stmt.clone(), "target"), "target")], &py_nil()), py_str_lit("name"), py_get_attr(py_get_attr(v_stmt.clone(), "target"), "name"), py_str_lit("assign_op"), py_get_attr(v_stmt.clone(), "op"), py_str_lit("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Reset"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("reset"), py_str_lit("target"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "target")], &py_nil()), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["ShowModal"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("show_modal"), py_str_lit("modal"), py_get_attr(v_stmt.clone(), "modal_id"), py_str_lit("defaults"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "defaults"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "defaults")], &py_nil()) } else { py_nil() } }, py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Send"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("send"), py_str_lit("channel"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "channel")], &py_nil()), py_str_lit("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()) } else { py_nil() } }, py_str_lit("payload"), fn_ir__payload(py_nil(), &[v_stmt.clone()], &py_nil()), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Update"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("update"), py_str_lit("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()) } else { py_nil() } }, py_str_lit("payload"), fn_ir__payload(py_nil(), &[v_stmt.clone()], &py_nil()), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Followup"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("followup"), py_str_lit("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()) } else { py_nil() } }, py_str_lit("payload"), fn_ir__payload(py_nil(), &[v_stmt.clone()], &py_nil()), py_str_lit("ephemeral"), py_get_attr(v_stmt.clone(), "ephemeral"), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Defer"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("defer"), py_str_lit("ephemeral"), py_get_attr(v_stmt.clone(), "ephemeral"), py_str_lit("thinking"), py_get_attr(v_stmt.clone(), "thinking"), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["DisableComponents"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("disable_components"), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Break"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("break"), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Continue"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("continue"), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Try"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("try"), py_str_lit("body"), {
let tmp2 = py_get_attr(v_stmt.clone(), "body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("catch_name"), py_get_attr(v_stmt.clone(), "catch_name"), py_str_lit("catch_body"), {
let tmp2 = py_get_attr(v_stmt.clone(), "catch_body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("finally_body"), {
let tmp2 = py_get_attr(v_stmt.clone(), "finally_body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("has_catch"), py_get_attr(v_stmt.clone(), "has_catch"), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Throw"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("throw"), py_str_lit("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Remind"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("remind"), py_str_lit("name"), py_get_attr(v_stmt.clone(), "name"), py_str_lit("args"), {
let tmp2 = py_get_attr(v_stmt.clone(), "args");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_a = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_a.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("delay_seconds"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "delay_seconds"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "delay_seconds")], &py_nil()) } else { py_nil() } }, py_str_lit("at_text"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "at_text"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "at_text")], &py_nil()) } else { py_nil() } }, py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&{ let tmp3 = py_bool(py_is_instance_named(v_stmt.clone(), &["Assign"])); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_is_instance_named(py_get_attr(v_stmt.clone(), "target"), &["Index"])) } }) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("assign_index"), py_str_lit("target"), fn_ir__expr(py_nil(), &[py_get_attr(py_get_attr(v_stmt.clone(), "target"), "target")], &py_nil()), py_str_lit("index"), fn_ir__expr(py_nil(), &[py_get_attr(py_get_attr(v_stmt.clone(), "target"), "index")], &py_nil()), py_str_lit("assign_op"), py_get_attr(v_stmt.clone(), "op"), py_str_lit("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["EditMessage"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("edit_message"), py_str_lit("target"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "target")], &py_nil()), py_str_lit("value"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "value"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()) } else { py_nil() } }, py_str_lit("payload"), fn_ir__payload(py_nil(), &[v_stmt.clone()], &py_nil()), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["Typing"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("typing"), py_str_lit("channel"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "channel"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "channel")], &py_nil()) } else { py_nil() } }, py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["ActionStmt"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("action"), py_str_lit("name"), py_get_attr(v_stmt.clone(), "kind"), py_str_lit("args"), {
let tmp2 = py_get_attr(v_stmt.clone(), "args");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_a = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_a.set(tmp3);
	tmp1_out.push(fn_ir__expr(py_nil(), &[v_a.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("options"), fn_ir__options(py_nil(), &[py_get_attr(v_stmt.clone(), "options")], &py_nil()), py_str_lit("payload"), { if py_truthy(&py_bool(!py_is(py_get_attr_or(v_stmt.clone(), "payload", || py_nil()), py_nil()))) { fn_ir__payload(py_nil(), &[v_stmt.clone()], &py_nil()) } else { py_nil() } }, py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["PurgeMessages"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("action"), py_str_lit("name"), py_str_lit("purge_messages"), py_str_lit("args"), py_list_of(vec![fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "channel")], &py_nil())]), py_str_lit("options"), fn_ir__options(py_nil(), &[py_get_attr(v_stmt.clone(), "options")], &py_nil()), py_str_lit("payload"), py_nil(), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.clone(), &["ExprStmt"]))) {
		return py_dict_of(vec![py_str_lit("op"), py_str_lit("expr"), py_str_lit("value"), fn_ir__expr(py_nil(), &[py_get_attr(v_stmt.clone(), "value")], &py_nil()), py_str_lit("line"), py_get_attr(v_stmt.clone(), "line")]);
	}
	return py_raise_value(fn_ir__unsupported(py_nil(), &[v_stmt.clone()], &py_nil()));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__option(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_o: PyValue = py_pos(pos, kw, 0, "o", py_missing());
	return py_dict_of(vec![py_str_lit("name"), py_get_attr(v_o.clone(), "name"), py_str_lit("type"), py_get_attr(v_o.clone(), "type_name"), py_str_lit("description"), py_get_attr(v_o.clone(), "description"), py_str_lit("required"), py_get_attr(v_o.clone(), "required"), py_str_lit("default"), { if py_truthy(&py_get_attr(v_o.clone(), "has_default")) { py_get_attr(v_o.clone(), "default") } else { py_nil() } }, py_str_lit("has_default"), py_get_attr(v_o.clone(), "has_default"), py_str_lit("minimum"), py_get_attr(v_o.clone(), "minimum"), py_str_lit("maximum"), py_get_attr(v_o.clone(), "maximum"), py_str_lit("min_length"), py_get_attr(v_o.clone(), "min_length"), py_str_lit("max_length"), py_get_attr(v_o.clone(), "max_length"), py_str_lit("choices"), {
let tmp2 = py_get_attr(v_o.clone(), "choices");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_c = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_c.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("name"), py_get_attr(v_c.get(), "name"), py_str_lit("value"), py_get_attr(v_c.get(), "value")]));
}
py_list_of(tmp1_out)
}, py_str_lit("autocomplete"), py_get_attr(v_o.clone(), "autocomplete"), py_str_lit("max_size"), py_get_attr(v_o.clone(), "max_size"), py_str_lit("extensions"), py_builtin("list", &[py_get_attr(v_o.clone(), "extensions")], &py_nil()), py_str_lit("name_localizations"), py_builtin("dict", &[py_get_attr(v_o.clone(), "name_localizations")], &py_nil()), py_str_lit("description_localizations"), py_builtin("dict", &[py_get_attr(v_o.clone(), "description_localizations")], &py_nil())]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__command(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_cmd: PyValue = py_pos(pos, kw, 0, "cmd", py_missing());
	return py_dict_of(vec![py_str_lit("name"), py_get_attr(v_cmd.clone(), "name"), py_str_lit("path"), { if py_truthy(&py_get_attr(v_cmd.clone(), "path")) { py_builtin("list", &[py_get_attr(v_cmd.clone(), "path")], &py_nil()) } else { py_list_of(vec![py_get_attr(v_cmd.clone(), "name")]) } }, py_str_lit("description"), py_get_attr(v_cmd.clone(), "description"), py_str_lit("line"), py_get_attr(v_cmd.clone(), "line"), py_str_lit("permissions"), py_builtin("list", &[py_get_attr(v_cmd.clone(), "permissions")], &py_nil()), py_str_lit("bot_permissions"), py_builtin("list", &[py_get_attr(v_cmd.clone(), "bot_permissions")], &py_nil()), py_str_lit("bot_owner_only"), py_get_attr(v_cmd.clone(), "bot_owner_only"), py_str_lit("guild_only"), py_get_attr(v_cmd.clone(), "guild_only"), py_str_lit("kind"), py_get_attr(v_cmd.clone(), "kind"), py_str_lit("aliases"), py_builtin("list", &[py_get_attr(v_cmd.clone(), "aliases")], &py_nil()), py_str_lit("prefix"), py_get_attr(v_cmd.clone(), "prefix"), py_str_lit("contexts"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_cmd.clone(), "contexts"), py_nil()))) { py_builtin("list", &[py_get_attr(v_cmd.clone(), "contexts")], &py_nil()) } else { py_nil() } }, py_str_lit("installs"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_cmd.clone(), "installs"), py_nil()))) { py_builtin("list", &[py_get_attr(v_cmd.clone(), "installs")], &py_nil()) } else { py_nil() } }, py_str_lit("guild_ids"), py_builtin("list", &[py_get_attr(v_cmd.clone(), "guild_ids")], &py_nil()), py_str_lit("cooldown_seconds"), py_get_attr(v_cmd.clone(), "cooldown_seconds"), py_str_lit("cooldown_scope"), py_get_attr(v_cmd.clone(), "cooldown_scope"), py_str_lit("cooldown_rate"), py_get_attr(v_cmd.clone(), "cooldown_rate"), py_str_lit("name_localizations"), py_builtin("dict", &[py_get_attr(v_cmd.clone(), "name_localizations")], &py_nil()), py_str_lit("description_localizations"), py_builtin("dict", &[py_get_attr(v_cmd.clone(), "description_localizations")], &py_nil()), py_str_lit("channel_ids"), py_builtin("list", &[py_get_attr(v_cmd.clone(), "channel_ids")], &py_nil()), py_str_lit("channel_env"), py_get_attr(v_cmd.clone(), "channel_env"), py_str_lit("options"), {
let tmp2 = py_get_attr(v_cmd.clone(), "options");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_o = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_o.set(tmp3);
	tmp1_out.push(fn_ir__option(py_nil(), &[v_o.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("body"), {
let tmp2 = py_get_attr(v_cmd.clone(), "body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir__group(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_group: PyValue = py_pos(pos, kw, 0, "group", py_missing());
	return py_dict_of(vec![py_str_lit("name"), py_get_attr(v_group.clone(), "name"), py_str_lit("path"), { if py_truthy(&py_get_attr(v_group.clone(), "path")) { py_builtin("list", &[py_get_attr(v_group.clone(), "path")], &py_nil()) } else { py_list_of(vec![py_get_attr(v_group.clone(), "name")]) } }, py_str_lit("description"), py_get_attr(v_group.clone(), "description"), py_str_lit("line"), py_get_attr(v_group.clone(), "line"), py_str_lit("permissions"), py_builtin("list", &[py_get_attr(v_group.clone(), "permissions")], &py_nil()), py_str_lit("bot_permissions"), py_builtin("list", &[py_get_attr(v_group.clone(), "bot_permissions")], &py_nil()), py_str_lit("bot_owner_only"), py_get_attr(v_group.clone(), "bot_owner_only"), py_str_lit("guild_only"), py_get_attr(v_group.clone(), "guild_only"), py_str_lit("contexts"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_group.clone(), "contexts"), py_nil()))) { py_builtin("list", &[py_get_attr(v_group.clone(), "contexts")], &py_nil()) } else { py_nil() } }, py_str_lit("installs"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_group.clone(), "installs"), py_nil()))) { py_builtin("list", &[py_get_attr(v_group.clone(), "installs")], &py_nil()) } else { py_nil() } }, py_str_lit("guild_ids"), py_builtin("list", &[py_get_attr(v_group.clone(), "guild_ids")], &py_nil()), py_str_lit("channel_ids"), py_builtin("list", &[py_get_attr(v_group.clone(), "channel_ids")], &py_nil()), py_str_lit("channel_env"), py_get_attr(v_group.clone(), "channel_env"), py_str_lit("cooldown_seconds"), py_get_attr(v_group.clone(), "cooldown_seconds"), py_str_lit("cooldown_scope"), py_get_attr(v_group.clone(), "cooldown_scope"), py_str_lit("cooldown_rate"), py_get_attr(v_group.clone(), "cooldown_rate"), py_str_lit("commands"), {
let tmp2 = py_get_attr(v_group.clone(), "commands");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_c = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_c.set(tmp3);
	tmp1_out.push(py_get_attr(v_c.get(), "name"));
}
py_list_of(tmp1_out)
}, py_str_lit("groups"), {
let tmp2 = py_get_attr(v_group.clone(), "groups");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_g = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_g.set(tmp3);
	tmp1_out.push(fn_ir__group(py_nil(), &[v_g.get()], &py_nil()));
}
py_list_of(tmp1_out)
}]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_ir_compile_program(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_cmd: PyValue = py_nil();
	let mut v_commands: PyValue = py_nil();
	if py_truthy(&py_bool(py_is(py_get_attr(v_program.clone(), "bot"), py_nil()))) {
		return py_raise_value(py_construct_named("SabaError", &[py_str_lit("bot宣言がありません。"), py_int(1)], &py_nil()));
	}
	v_commands = py_list_of(vec![]);
	for tmp1 in py_iter_of(&py_call(py_get_attr(v_program.clone(), "slash_commands"), &[], &py_nil())) {
		v_cmd = tmp1;
		if py_truthy(&py_bool(!py_eq(py_get_attr(v_cmd.clone(), "kind"), py_str_lit("slash")))) {
			return py_raise_value(fn_ir__unsupported(py_nil(), &[v_cmd.clone()], &py_nil()));
		}
		let _ = py_append(v_commands.clone(), fn_ir__command(py_nil(), &[v_cmd.clone()], &py_nil()));
	}
	return py_dict_of(vec![py_str_lit("format"), G_IR_IR_FORMAT.with(|c| c.borrow().clone()), py_str_lit("version"), G_IR_IR_VERSION.with(|c| c.borrow().clone()), py_str_lit("bot"), py_dict_of(vec![py_str_lit("name"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "name"), py_str_lit("intents"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.clone(), "bot"), "intents")], &py_nil()), py_str_lit("presence_status"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "presence_status"), py_str_lit("presence_activity"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "presence_activity"), py_str_lit("presence_text"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "presence_text"), py_str_lit("prefix"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "prefix"), py_str_lit("timezone"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "timezone_name"), py_str_lit("reminder_restart"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "reminder_restart"), py_str_lit("owner_ids"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.clone(), "bot"), "owner_ids")], &py_nil()), py_str_lit("owner_env"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "owner_env"), py_str_lit("sync_mode"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "sync_mode"), py_str_lit("sync_guild_ids"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.clone(), "bot"), "sync_guild_ids")], &py_nil()), py_str_lit("presence_url"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "presence_url"), py_str_lit("voice_recording"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "voice_recording"), py_str_lit("shard_mode"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "shard_mode"), py_str_lit("shard_count"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "shard_count"), py_str_lit("shard_ids"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.clone(), "bot"), "shard_ids")], &py_nil()), py_str_lit("log_level"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "log_level"), py_str_lit("log_format"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "log_format"), py_str_lit("http_allow_hosts"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.clone(), "bot"), "http_allow_hosts")], &py_nil()), py_str_lit("http_allow_local"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.clone(), "bot"), "http_allow_local")], &py_nil()), py_str_lit("http_allow_http"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "http_allow_http"), py_str_lit("http_timeout"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "http_timeout"), py_str_lit("http_max_bytes"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "http_max_bytes"), py_str_lit("env_allow"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.clone(), "bot"), "env_allow")], &py_nil()), py_str_lit("env_override"), py_builtin("list", &[py_get_attr(py_get_attr(v_program.clone(), "bot"), "env_override")], &py_nil()), py_str_lit("guild_leave"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "guild_leave"), py_str_lit("speech_max_chars"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "speech_max_chars"), py_str_lit("speech_on_exceed"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "speech_on_exceed"), py_str_lit("execution_log"), py_get_attr(py_get_attr(v_program.clone(), "bot"), "execution_log"), py_str_lit("external_commands"), {
let tmp2 = py_get_attr(py_get_attr(v_program.clone(), "bot"), "external_commands");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_decl = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_decl.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("name"), py_get_attr(v_decl.get(), "name"), py_str_lit("command"), py_get_attr(v_decl.get(), "command"), py_str_lit("timeout_seconds"), py_get_attr(v_decl.get(), "timeout_seconds"), py_str_lit("max_output_bytes"), py_get_attr(v_decl.get(), "max_output_bytes"), py_str_lit("max_input_bytes"), py_get_attr(v_decl.get(), "max_input_bytes"), py_str_lit("line"), py_get_attr(v_decl.get(), "line")]));
}
py_list_of(tmp1_out)
}]), py_str_lit("handlers"), {
let tmp2 = py_get_attr(v_program.clone(), "handlers");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_h = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_h.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("event"), py_get_attr(v_h.get(), "event"), py_str_lit("target_id"), py_get_attr(v_h.get(), "target_id"), py_str_lit("line"), py_get_attr(v_h.get(), "line"), py_str_lit("permissions"), py_builtin("list", &[py_get_attr(v_h.get(), "permissions")], &py_nil()), py_str_lit("bot_permissions"), py_builtin("list", &[py_get_attr(v_h.get(), "bot_permissions")], &py_nil()), py_str_lit("bot_owner_only"), py_get_attr(v_h.get(), "bot_owner_only"), py_str_lit("guild_only"), py_get_attr(v_h.get(), "guild_only"), py_str_lit("body"), {
let tmp2 = py_get_attr(v_h.get(), "body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}, py_str_lit("commands"), v_commands.clone(), py_str_lit("command_groups"), {
let tmp2 = py_get_attr(v_program.clone(), "command_groups");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_g = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_g.set(tmp3);
	tmp1_out.push(fn_ir__group(py_nil(), &[v_g.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("stores"), {
let tmp2 = py_get_attr(v_program.clone(), "stores");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_st = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_st.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("scope"), py_get_attr(v_st.get(), "scope"), py_str_lit("shared"), py_get_attr(v_st.get(), "shared"), py_str_lit("line"), py_get_attr(v_st.get(), "line"), py_str_lit("fields"), {
let tmp2 = py_get_attr(v_st.get(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("name"), py_get_attr(v_f.get(), "name"), py_str_lit("type"), py_get_attr(v_f.get(), "type_name"), py_str_lit("default"), { if py_truthy(&py_get_attr(v_f.get(), "has_default")) { py_get_attr(v_f.get(), "default") } else { py_nil() } }, py_str_lit("has_default"), py_get_attr(v_f.get(), "has_default"), py_str_lit("shared"), py_call(py_get_attr(v_st.get(), "is_shared"), &[v_f.get()], &py_nil())]));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}, py_str_lit("schedules"), {
let tmp2 = py_get_attr(v_program.clone(), "schedules");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_sc = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_sc.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("name"), py_get_attr(v_sc.get(), "name"), py_str_lit("kind"), py_get_attr(v_sc.get(), "kind"), py_str_lit("time"), py_get_attr(v_sc.get(), "time_text"), py_str_lit("timezone"), py_get_attr(v_sc.get(), "timezone_name"), py_str_lit("interval_seconds"), py_get_attr(v_sc.get(), "interval_seconds"), py_str_lit("per_guild"), py_get_attr(v_sc.get(), "per_guild"), py_str_lit("line"), py_get_attr(v_sc.get(), "line"), py_str_lit("permissions"), py_builtin("list", &[py_get_attr(v_sc.get(), "permissions")], &py_nil()), py_str_lit("bot_permissions"), py_builtin("list", &[py_get_attr(v_sc.get(), "bot_permissions")], &py_nil()), py_str_lit("bot_owner_only"), py_get_attr(v_sc.get(), "bot_owner_only"), py_str_lit("body"), {
let tmp2 = py_get_attr(v_sc.get(), "body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}, py_str_lit("modals"), {
let tmp2 = py_get_attr(v_program.clone(), "modals");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_m = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_m.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("id"), py_get_attr(v_m.get(), "id"), py_str_lit("title"), py_get_attr(v_m.get(), "title"), py_str_lit("line"), py_get_attr(v_m.get(), "line"), py_str_lit("fields"), {
let tmp2 = py_get_attr(v_m.get(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("name"), py_get_attr(v_f.get(), "name"), py_str_lit("label"), py_get_attr(v_f.get(), "label"), py_str_lit("style"), py_get_attr(v_f.get(), "style"), py_str_lit("required"), py_get_attr(v_f.get(), "required"), py_str_lit("placeholder"), py_get_attr(v_f.get(), "placeholder"), py_str_lit("default"), py_get_attr(v_f.get(), "default"), py_str_lit("min_length"), py_get_attr(v_f.get(), "min_length"), py_str_lit("max_length"), py_get_attr(v_f.get(), "max_length"), py_str_lit("kind"), py_get_attr(v_f.get(), "kind"), py_str_lit("description"), py_get_attr(v_f.get(), "description"), py_str_lit("options"), {
let tmp2 = py_get_attr(v_f.get(), "options");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_o = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_o.set(tmp3);
	tmp1_out.push(fn_ir__select_option(py_nil(), &[v_o.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("min_values"), py_get_attr(v_f.get(), "min_values"), py_str_lit("max_values"), py_get_attr(v_f.get(), "max_values"), py_str_lit("channel_types"), py_builtin("list", &[py_get_attr(v_f.get(), "channel_types")], &py_nil()), py_str_lit("default_expr"), { if py_truthy(&py_bool(!py_is(py_get_attr(v_f.get(), "default_expr"), py_nil()))) { fn_ir__expr(py_nil(), &[py_get_attr(v_f.get(), "default_expr")], &py_nil()) } else { py_nil() } }, py_str_lit("max_size"), py_get_attr(v_f.get(), "max_size"), py_str_lit("extensions"), py_builtin("list", &[py_get_attr(v_f.get(), "extensions")], &py_nil())]));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}, py_str_lit("context_menus"), {
let tmp2 = py_get_attr(v_program.clone(), "context_menus");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_c = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_c.set(tmp3);
	tmp1_out.push(fn_ir__command(py_nil(), &[v_c.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("prefix_commands"), {
let tmp2 = py_get_attr(v_program.clone(), "prefix_commands");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_c = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_c.set(tmp3);
	tmp1_out.push(fn_ir__command(py_nil(), &[v_c.get()], &py_nil()));
}
py_list_of(tmp1_out)
}, py_str_lit("reminders"), {
let tmp2 = py_get_attr(v_program.clone(), "reminders");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_r = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_r.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("name"), py_get_attr(v_r.get(), "name"), py_str_lit("params"), {
let tmp2 = py_get_attr(v_r.get(), "params");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_p = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_p.set(tmp3);
	tmp1_out.push(py_index(v_p.get(), py_int(0)));
}
py_list_of(tmp1_out)
}, py_str_lit("param_types"), {
let tmp2 = py_get_attr(v_r.get(), "params");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_p = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_p.set(tmp3);
	tmp1_out.push(py_index(v_p.get(), py_int(1)));
}
py_list_of(tmp1_out)
}, py_str_lit("line"), py_get_attr(v_r.get(), "line"), py_str_lit("permissions"), py_builtin("list", &[py_get_attr(v_r.get(), "permissions")], &py_nil()), py_str_lit("bot_permissions"), py_builtin("list", &[py_get_attr(v_r.get(), "bot_permissions")], &py_nil()), py_str_lit("bot_owner_only"), py_get_attr(v_r.get(), "bot_owner_only"), py_str_lit("guild_only"), py_get_attr(v_r.get(), "guild_only"), py_str_lit("body"), {
let tmp2 = py_get_attr(v_r.get(), "body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}, py_str_lit("histories"), {
let tmp2 = py_get_attr(v_program.clone(), "histories");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_h = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_h.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("name"), py_get_attr(v_h.get(), "name"), py_str_lit("limit"), py_get_attr(v_h.get(), "limit"), py_str_lit("shared"), py_get_attr(v_h.get(), "shared"), py_str_lit("line"), py_get_attr(v_h.get(), "line")]));
}
py_list_of(tmp1_out)
}, py_str_lit("functions"), {
let tmp2 = py_get_attr(v_program.clone(), "functions");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_dict_of(vec![py_str_lit("name"), py_get_attr(v_f.get(), "name"), py_str_lit("params"), {
let tmp2 = py_get_attr(v_f.get(), "params");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_p = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_p.set(tmp3);
	tmp1_out.push(py_index(v_p.get(), py_int(0)));
}
py_list_of(tmp1_out)
}, py_str_lit("param_types"), {
let tmp2 = py_get_attr(v_f.get(), "params");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_p = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_p.set(tmp3);
	tmp1_out.push(py_index(v_p.get(), py_int(1)));
}
py_list_of(tmp1_out)
}, py_str_lit("permissions"), py_builtin("list", &[py_get_attr(v_f.get(), "permissions")], &py_nil()), py_str_lit("bot_permissions"), py_builtin("list", &[py_get_attr(v_f.get(), "bot_permissions")], &py_nil()), py_str_lit("bot_owner_only"), py_get_attr(v_f.get(), "bot_owner_only"), py_str_lit("guild_only"), py_get_attr(v_f.get(), "guild_only"), py_str_lit("line"), py_get_attr(v_f.get(), "line"), py_str_lit("body"), {
let tmp2 = py_get_attr(v_f.get(), "body");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_s = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_s.set(tmp3);
	tmp1_out.push(fn_ir__stmt(py_nil(), &[v_s.get()], &py_nil()));
}
py_list_of(tmp1_out)
}]));
}
py_list_of(tmp1_out)
}]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn py_init_ir() {
	G_IR_IR_FORMAT.with(|c| *c.borrow_mut() = py_str_lit("sabalang-ir"));
	G_IR_IR_VERSION.with(|c| *c.borrow_mut() = py_int(5));
	G_IR_SUPPORTED_IR_VERSIONS.with(|c| *c.borrow_mut() = py_tuple_of(vec![py_int(1), py_int(2), py_int(3), py_int(4), py_int(5)]));
}
