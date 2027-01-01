// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/checker.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること
// 💡 Pythonのローカルは冒頭で全てnil宣言するため、
// 💡 未使用代入等の警告は生成関数ごとに許可している

thread_local! { static G_CHECKER_ACTION_PERMISSIONS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_AUDIO_EXTENSIONS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_BUILTIN_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_CHANNEL_TYPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_CONTEXTS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_EVENT_INTENTS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_GUILD_CONTEXTS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_KNOWN_INTENTS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_MENTION_KINDS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_MODAL_FIELD_KINDS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_MODAL_FILE_DEFAULT_MAX_SIZE: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_MODAL_FILE_MAX_SIZE: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_OPTION_TYPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_OPTION_TYPE_MAP: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_PARAM_TYPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_PERMISSIONS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_PROPERTIES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_REMINDER_PARAM_TYPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_SELECT_KINDS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_STORE_TYPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_VIDEO_EXTENSIONS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER_VOICE_ACTIONS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__CHANNEL_PROPS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__COMMAND_NAME: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__MEMBER_PROPS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__TIMEZONES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__TOKEN_LIKE: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__TYPE_NAMES_JA: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__CONTEXT: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker__available_timezones(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_available_timezones: PyValue = py_nil();
	if py_truthy(&py_bool(py_is(G_CHECKER__TIMEZONES.with(|c| c.borrow().clone()), py_nil()))) {
		v_available_timezones = py_module_attr_lit("zoneinfo", "available_timezones");
		G_CHECKER__TIMEZONES.with(|c| *c.borrow_mut() = py_builtin("frozenset", &[py_call(v_available_timezones.clone(), &[], &py_nil())], &py_nil()));
	}
	return G_CHECKER__TIMEZONES.with(|c| c.borrow().clone());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker__modal_value_type(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_field_decl: PyValue = py_pos(pos, kw, 0, "field_decl", py_missing());
	let mut v_max_values: PyValue = py_nil();
	let mut v_single: PyValue = py_nil();
	if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.clone(), "kind"), py_str_lit("text")))) {
		return py_str_lit("string");
	}
	v_single = py_dict_get(py_dict_of(vec![py_str_lit("select"), py_str_lit("string"), py_str_lit("user_select"), py_str_lit("member"), py_str_lit("role_select"), py_str_lit("role"), py_str_lit("channel_select"), py_str_lit("channel"), py_str_lit("mentionable_select"), py_str_lit("mentionable"), py_str_lit("file_upload"), py_str_lit("attachment")]), py_get_attr(v_field_decl.clone(), "kind"), py_str_lit("string"));
	v_max_values = py_get_attr(v_field_decl.clone(), "max_values");
	if py_truthy(&py_bool(py_is(v_max_values.clone(), py_nil()))) {
		v_max_values = py_int(1);
	}
	return { if py_truthy(&py_bool(py_eq(v_max_values.clone(), py_int(1)))) { v_single.clone() } else { py_str_lit("list") } };
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker__literal_number(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_expr: PyValue = py_pos(pos, kw, 0, "expr", py_missing());
	let mut v_left: PyValue = py_nil();
	let mut v_right: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	if py_truthy(&{ let tmp1 = py_bool(py_is_instance_named(v_expr.clone(), &["Literal"])); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_is_instance_named(py_get_attr(v_expr.clone(), "value"), &["int", "float"])); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op(0, py_bool(py_is_instance_named(py_get_attr(v_expr.clone(), "value"), &["bool"]))) } } } }) {
		return py_builtin("float", &[py_get_attr(v_expr.clone(), "value")], &py_nil());
	}
	if py_truthy(&{ let tmp3 = py_bool(py_is_instance_named(v_expr.clone(), &["Binary"])); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_eq(py_get_attr(v_expr.clone(), "op"), py_str_lit("*"))) } }) {
		v_left = fn_checker__literal_number(py_nil(), &[py_get_attr(v_expr.clone(), "left")], &py_nil());
		v_right = fn_checker__literal_number(py_nil(), &[py_get_attr(v_expr.clone(), "right")], &py_nil());
		if py_truthy(&{ let tmp4 = py_bool(!py_is(v_left.clone(), py_nil())); if !py_truthy(&tmp4) { tmp4 } else { py_bool(!py_is(v_right.clone(), py_nil())) } }) {
			return py_bin_op(2, v_left.clone(), v_right.clone());
		}
	}
	if py_truthy(&{ let tmp5 = py_bool(py_is_instance_named(v_expr.clone(), &["Unary"])); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_eq(py_get_attr(v_expr.clone(), "op"), py_str_lit("-"))) } }) {
		v_value = fn_checker__literal_number(py_nil(), &[py_get_attr(v_expr.clone(), "operand")], &py_nil());
		return { if py_truthy(&py_bool(!py_is(v_value.clone(), py_nil()))) { py_unary_op(1, v_value.clone()) } else { py_nil() } };
	}
	return py_nil();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker___init__(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let _ = py_set_attr(v_self.clone(), "program", v_program.clone());
	let _ = py_set_attr(v_self.clone(), "warnings", py_list_of(vec![]));
	let _ = py_set_attr(v_self.clone(), "component_ids", py_dict_of(vec![py_str_lit("button"), py_list_of(vec![]), py_str_lit("select"), py_list_of(vec![])]));
	let _ = py_set_attr(v_self.clone(), "modal_ids", py_builtin("set", &[], &py_nil()));
	let _ = py_set_attr(v_self.clone(), "store_decls", py_dict_of(vec![]));
	let _ = py_set_attr(v_self.clone(), "function_decls", py_dict_of(vec![]));
	let _ = py_set_attr(v_self.clone(), "history_decls", py_dict_of(vec![]));
	let _ = py_set_attr(v_self.clone(), "reminder_decls", py_dict_of(vec![]));
	let _ = py_set_attr(v_self.clone(), "_loop_depth", py_int(0));
	let _ = py_set_attr(v_self.clone(), "_in_function", py_bool(false));
	let _ = py_set_attr(v_self.clone(), "_actor_permissions", py_builtin("frozenset", &[], &py_nil()));
	let _ = py_set_attr(v_self.clone(), "_actor_bot_owner_only", py_bool(false));
	let _ = py_set_attr(v_self.clone(), "_uses_bot_owner", py_bool(false));
	let _ = py_set_attr(v_self.clone(), "_current_filename", py_get_attr(v_program.clone(), "filename"));
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker_error(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_message: PyValue = py_pos(pos, kw, 0, "message", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	return py_construct_named("SabaError", &[v_message.clone(), v_line.clone(), { let tmp2 = py_get_attr(v_self.clone(), "_current_filename"); if py_truthy(&tmp2) { tmp2 } else { py_get_attr(py_get_attr(v_self.clone(), "program"), "filename") } }], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker_check(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_bot: PyValue = py_nil();
	let mut v_field_decl: PyValue = py_nil();
	let mut v_handler: PyValue = py_nil();
	let mut v_intent: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_modal: PyValue = py_nil();
	let mut v_program: PyValue = py_nil();
	let mut v_required_intent: PyValue = py_nil();
	let mut v_scope: PyValue = py_nil();
	let mut v_seen_handlers: PyValue = py_nil();
	let mut v_seen_intents: PyValue = py_nil();
	v_program = py_get_attr(v_self.clone(), "program");
	if py_truthy(&py_bool(py_is(py_get_attr(v_program.clone(), "bot"), py_nil()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("bot 宣言が必要です。"), py_int(1)], &py_nil()));
	}
	v_bot = py_get_attr(v_program.clone(), "bot");
	if py_truthy(&py_unary_op(0, py_strip(py_get_attr(v_bot.clone(), "name"), py_nil(), 0))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("bot の名前が空です。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	v_seen_intents = py_builtin("set", &[], &py_nil());
	for tmp1 in py_iter_of(&py_get_attr(v_bot.clone(), "intents")) {
		v_intent = tmp1;
		if py_truthy(&py_bool(!py_in(v_intent.clone(), G_CHECKER_KNOWN_INTENTS.with(|c| c.borrow().clone())))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, {
let mut tmp3 = String::new();
tmp3.push_str("知らない intent ");
py_push_str_of(&mut tmp3, &v_intent.clone());
tmp3.push_str(" です。");
py_string(tmp3)
}, fn_errors_suggestion_suffix(py_nil(), &[v_intent.clone(), G_CHECKER_KNOWN_INTENTS.with(|c| c.borrow().clone())], &py_nil())), py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(v_intent.clone(), v_seen_intents.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp5 = String::new();
tmp5.push_str("intent ");
py_push_str_of(&mut tmp5, &v_intent.clone());
tmp5.push_str(" が重なっています。");
py_string(tmp5)
}, py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_intents.clone(), v_intent.clone());
	}
	let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[py_get_attr(v_bot.clone(), "name"), py_get_attr(v_bot.clone(), "line")], &py_nil());
	let _ = fn_checker_Checker__check_bot_settings(v_self.clone(), &[v_bot.clone()], &py_nil());
	let _ = fn_commands_resolve_commands(py_nil(), &[v_program.clone()], &py_nil());
	if py_truthy(&py_bool(!py_eq(py_len(py_builtin("set", &[py_get_attr(v_program.clone(), "extensions")], &py_nil())), py_len(py_get_attr(v_program.clone(), "extensions"))))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("extension 名が重なっています。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp6 = py_unary_op(0, py_get_attr(v_program.clone(), "handlers")); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_unary_op(0, py_call(py_get_attr(v_program.clone(), "all_commands"), &[], &py_nil())); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_unary_op(0, py_get_attr(v_program.clone(), "schedules")); if !py_truthy(&tmp8) { tmp8 } else { py_unary_op(0, py_get_attr(v_program.clone(), "reminders")) } } } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("on ハンドラ、command、schedule、reminder のどれかが1つ以上必要です。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	let _ = fn_checker_Checker__check_stores(v_self.clone(), &[], &py_nil());
	let _ = fn_checker_Checker__check_histories(v_self.clone(), &[], &py_nil());
	let _ = fn_checker_Checker__check_functions(v_self.clone(), &[], &py_nil());
	let _ = fn_checker_Checker__check_modals(v_self.clone(), &[], &py_nil());
	v_seen_handlers = py_builtin("set", &[], &py_nil());
	for tmp9 in py_iter_of(&py_get_attr(v_program.clone(), "handlers")) {
		v_handler = tmp9;
		if py_truthy(&{ let tmp10 = py_bool(!py_in(py_get_attr(v_handler.clone(), "event"), G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()))); if py_truthy(&tmp10) { tmp10 } else { py_bool(py_in_strs(py_get_attr(v_handler.clone(), "event"), &["command", "prefix_command"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, py_bin_op(0, py_bin_op(0, {
let mut tmp12 = String::new();
tmp12.push_str("on ");
py_push_str_of(&mut tmp12, &py_get_attr(v_handler.clone(), "event"));
tmp12.push_str(" は使えません。");
py_string(tmp12)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_handler.clone(), "event"), {
let tmp2 = G_CHECKER_CONTEXTS.with(|c| c.borrow().clone());
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_name = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_name.set(tmp3);
	if !py_truthy(&py_bool(!py_in_strs(v_name.get(), &["command", "prefix_command"]))) { continue; }
	tmp1_out.push(v_name.get());
}
py_list_of(tmp1_out)
}], &py_nil())), py_str_lit("使えるイベントは ")), py_join(py_str_lit("、"), {
let tmp2 = G_CHECKER_CONTEXTS.with(|c| c.borrow().clone());
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_name = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_name.set(tmp3);
	if !py_truthy(&py_bool(!py_in_strs(v_name.get(), &["command", "prefix_command"]))) { continue; }
	tmp1_out.push({
let mut tmp4 = String::new();
tmp4.push_str("on ");
py_push_str_of(&mut tmp4, &v_name.get());
py_string(tmp4)
});
}
py_list_of(tmp1_out)
})), py_str_lit(" です。")), py_get_attr(v_handler.clone(), "line")], &py_nil()));
		}
		let _ = fn_checker_Checker__check_declared_permissions(v_self.clone(), &[v_handler.clone()], &py_nil());
		if py_truthy(&py_get_attr(v_handler.clone(), "bot_owner_only")) {
			let _ = py_set_attr(v_self.clone(), "_uses_bot_owner", py_bool(true));
			if py_truthy(&py_unary_op(0, py_bin_op(7, py_set_of(vec![py_str_lit("member"), py_str_lit("author")]), py_builtin("set", &[py_index(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()), py_get_attr(v_handler.clone(), "event"))], &py_nil())))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp14 = String::new();
tmp14.push_str("on ");
py_push_str_of(&mut tmp14, &py_get_attr(v_handler.clone(), "event"));
tmp14.push_str(" には bot_owner_only を書けません（実行者がいないイベントです）。");
py_string(tmp14)
}, py_get_attr(v_handler.clone(), "line")], &py_nil()));
			}
		}
		v_required_intent = py_dict_get(G_CHECKER_EVENT_INTENTS.with(|c| c.borrow().clone()), py_get_attr(v_handler.clone(), "event"), py_nil());
		if py_truthy(&{ let tmp15 = v_required_intent.clone(); if !py_truthy(&tmp15) { tmp15 } else { py_bool(!py_in(v_required_intent.clone(), py_get_attr(v_bot.clone(), "intents"))) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp17 = String::new();
tmp17.push_str("on ");
py_push_str_of(&mut tmp17, &py_get_attr(v_handler.clone(), "event"));
tmp17.push_str(" には bot 宣言の intents に ");
py_push_str_of(&mut tmp17, &v_required_intent.clone());
tmp17.push_str(" が必要です。");
py_string(tmp17)
}, py_get_attr(v_handler.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in_strs(py_get_attr(v_handler.clone(), "event"), &["button", "select", "modal"]))) {
			if py_truthy(&py_unary_op(0, py_get_attr(v_handler.clone(), "target_id"))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp19 = String::new();
tmp19.push_str("on ");
py_push_str_of(&mut tmp19, &py_get_attr(v_handler.clone(), "event"));
tmp19.push_str(" には部品IDが必要です。");
py_string(tmp19)
}, py_get_attr(v_handler.clone(), "line")], &py_nil()));
			}
		} else {
			if py_truthy(&py_get_attr(v_handler.clone(), "target_id")) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp21 = String::new();
tmp21.push_str("on ");
py_push_str_of(&mut tmp21, &py_get_attr(v_handler.clone(), "event"));
tmp21.push_str(" には部品IDを書けません。");
py_string(tmp21)
}, py_get_attr(v_handler.clone(), "line")], &py_nil()));
			}
		}
		v_key = py_tuple_of(vec![py_get_attr(v_handler.clone(), "event"), py_get_attr(v_handler.clone(), "target_id")]);
		if py_truthy(&py_bool(py_in(v_key.clone(), v_seen_handlers.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("同じハンドラが重なっています。"), py_get_attr(v_handler.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_handlers.clone(), v_key.clone());
		v_scope = py_builtin("dict", &[py_index(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()), py_get_attr(v_handler.clone(), "event"))], &py_nil());
		let _ = fn_checker_Checker__inject_store_scope(v_self.clone(), &[v_scope.clone()], &py_nil());
		if py_truthy(&py_bool(py_eq(py_get_attr(v_handler.clone(), "event"), py_str_lit("modal")))) {
			v_modal = py_builtin("next", &[{
let tmp2 = py_get_attr(v_program.clone(), "modals");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_m = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_m.set(tmp3);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_m.get(), "id"), py_get_attr(v_handler.clone(), "target_id")))) { continue; }
	tmp1_out.push(v_m.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_nil());
			if py_truthy(&py_bool(py_is(v_modal.clone(), py_nil()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, {
let mut tmp25 = String::new();
tmp25.push_str("モーダル ");
py_push_str_of(&mut tmp25, &py_get_attr(v_handler.clone(), "target_id"));
tmp25.push_str(" が宣言されていません。");
py_string(tmp25)
}, fn_errors_suggestion_suffix(py_nil(), &[{ let tmp27 = py_get_attr(v_handler.clone(), "target_id"); if py_truthy(&tmp27) { tmp27 } else { py_str_lit("") } }, py_get_attr(v_self.clone(), "modal_ids")], &py_nil())), py_get_attr(v_handler.clone(), "line")], &py_nil()));
			}
			for tmp28 in py_iter_of(&py_get_attr(v_modal.clone(), "fields")) {
				v_field_decl = tmp28;
				let _ = py_set_index(v_scope.clone(), py_get_attr(v_field_decl.clone(), "name"), fn_checker__modal_value_type(py_nil(), &[v_field_decl.clone()], &py_nil()));
				if py_truthy(&py_bool(!py_eq(py_get_attr(v_field_decl.clone(), "kind"), py_str_lit("text")))) {
					let _ = py_set_index(v_scope.clone(), {
let mut tmp29 = String::new();
py_push_str_of(&mut tmp29, &py_get_attr(v_field_decl.clone(), "name"));
tmp29.push_str("_values");
py_string(tmp29)
}, py_str_lit("list"));
				}
			}
		}
		let _ = fn_checker_Checker__check_declared_body(v_self.clone(), &[v_handler.clone(), py_get_attr(v_handler.clone(), "body"), v_scope.clone(), py_get_attr(v_handler.clone(), "event"), py_get_attr(v_handler.clone(), "guild_only")], &py_nil());
	}
	let _ = fn_checker_Checker__check_all_commands(v_self.clone(), &[], &py_nil());
	let _ = fn_checker_Checker__check_schedules(v_self.clone(), &[], &py_nil());
	let _ = fn_checker_Checker__check_reminders(v_self.clone(), &[], &py_nil());
	let _ = fn_checker_Checker__check_component_handlers(v_self.clone(), &[v_seen_handlers.clone()], &py_nil());
	if py_truthy(&{ let tmp30 = py_get_attr(v_self.clone(), "_uses_bot_owner"); if !py_truthy(&tmp30) { tmp30 } else { py_unary_op(0, fn_env_config_owner_configured(py_nil(), &[v_program.clone()], &py_nil())) } }) {
		let _ = py_append(py_get_attr(v_self.clone(), "warnings"), py_str_lit("bot_owner_only / is_bot_owner を使っていますが、bot 宣言に owner_id も owner_env もありません。このままでは誰もBotオーナーになれません。"));
	}
	return py_construct_named("CheckResult", &[], &py_kw_pairs(&[("warnings", py_get_attr(v_self.clone(), "warnings"))]));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_declared_body(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let v_decl = PyCell::new(py_pos(pos, kw, 0, "decl", py_missing()));
	let v_body = PyCell::new(py_pos(pos, kw, 1, "body", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_previous_owner_only = PyCell::new(py_nil());
	let v_previous_permissions = PyCell::new(py_nil());
	v_previous_permissions.set(py_get_attr(v_self.get(), "_actor_permissions"));
	v_previous_owner_only.set(py_get_attr(v_self.get(), "_actor_bot_owner_only"));
	let _ = py_set_attr(v_self.get(), "_actor_permissions", py_builtin("frozenset", &[py_get_attr(v_decl.get(), "permissions")], &py_nil()));
	let _ = py_set_attr(v_self.get(), "_actor_bot_owner_only", py_bool(py_truthy(&py_get_attr(v_decl.get(), "bot_owner_only"))));
	if py_truthy(&py_get_attr(v_decl.get(), "bot_owner_only")) {
		let _ = py_set_attr(v_self.get(), "_uses_bot_owner", py_bool(true));
	}
	let tmp1_v_body = v_body.clone();
	let tmp2_v_context = v_context.clone();
	let tmp3_v_decl = v_decl.clone();
	let tmp4_v_guild_only = v_guild_only.clone();
	let tmp5_v_scope = v_scope.clone();
	let tmp6_v_self = v_self.clone();
	let tmp7_v_previous_owner_only = v_previous_owner_only.clone();
	let tmp8_v_previous_permissions = v_previous_permissions.clone();
	let tmp9_v_self = v_self.clone();
	let (tmp10, tmp11) = py_try(
		move || -> (String, PyValue) {
	let v_body = tmp1_v_body;
	let v_context = tmp2_v_context;
	let v_decl = tmp3_v_decl;
	let v_guild_only = tmp4_v_guild_only;
	let v_scope = tmp5_v_scope;
	let v_self = tmp6_v_self;
	let _ = fn_checker_Checker__check_body(v_self.get(), &[v_body.get(), v_scope.get(), v_context.get(), py_bin_op(8, py_builtin("frozenset", &[py_get_attr(v_decl.get(), "permissions")], &py_nil()), py_builtin("frozenset", &[py_get_attr(v_decl.get(), "bot_permissions")], &py_nil())), v_guild_only.get()], &py_nil());
	("".to_string(), py_nil())
},
		vec![],
		Some(Rc::new(move || {
	let v_previous_owner_only = tmp7_v_previous_owner_only.clone();
	let v_previous_permissions = tmp8_v_previous_permissions.clone();
	let v_self = tmp9_v_self.clone();
	let _ = (move || -> (String, PyValue) {
	let _ = py_set_attr(v_self.get(), "_actor_permissions", v_previous_permissions.get());
	let _ = py_set_attr(v_self.get(), "_actor_bot_owner_only", v_previous_owner_only.get());
	("".to_string(), py_nil())
}
	)();
})));
	if tmp10 == "return" { return tmp11; }
	let _ = tmp11;
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_stores(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let mut v_decl: PyValue = py_nil();
	let v_exc = PyCell::new(py_nil());
	let v_field_decl = PyCell::new(py_nil());
	let mut v_ok: PyValue = py_nil();
	let mut v_seen: PyValue = py_nil();
	let v_validate_store_value = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	for tmp1 in py_iter_of(&py_get_attr(py_get_attr(v_self.get(), "program"), "stores")) {
		v_decl = tmp1;
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.clone(), "scope"), py_get_attr(v_self.get(), "store_decls")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp3 = String::new();
tmp3.push_str("store ");
py_push_str_of(&mut tmp3, &py_get_attr(v_decl.clone(), "scope"));
tmp3.push_str(" が重なっています。");
py_string(tmp3)
}, py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
		let _ = py_set_index(py_get_attr(v_self.get(), "store_decls"), py_get_attr(v_decl.clone(), "scope"), v_decl.clone());
		if py_truthy(&py_unary_op(0, py_get_attr(v_decl.clone(), "fields"))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp5 = String::new();
tmp5.push_str("store ");
py_push_str_of(&mut tmp5, &py_get_attr(v_decl.clone(), "scope"));
tmp5.push_str(" には項目が1つ以上必要です。");
py_string(tmp5)
}, py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_decl.clone(), "fields")), py_int(100)) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("store の項目は100件までです。"), py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
		v_seen = py_builtin("set", &[], &py_nil());
		for tmp6 in py_iter_of(&py_get_attr(v_decl.clone(), "fields")) {
			v_field_decl.set(tmp6);
			if py_truthy(&py_bool(py_in(py_get_attr(v_field_decl.get(), "name"), v_seen.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp8 = String::new();
tmp8.push_str("store の項目 ");
py_push_str_of(&mut tmp8, &py_get_attr(v_field_decl.get(), "name"));
tmp8.push_str(" が重なっています。");
py_string(tmp8)
}, py_get_attr(v_field_decl.get(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen.clone(), py_get_attr(v_field_decl.get(), "name"));
			if py_truthy(&py_bool(!py_in(py_get_attr(v_field_decl.get(), "type_name"), G_CHECKER_STORE_TYPES.with(|c| c.borrow().clone())))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp10 = String::new();
tmp10.push_str("知らない store の型 ");
py_push_str_of(&mut tmp10, &py_get_attr(v_field_decl.get(), "type_name"));
tmp10.push_str(" です。");
py_string(tmp10)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_field_decl.get(), "type_name"), G_CHECKER_STORE_TYPES.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("store の型は string、number、boolean、dict のどれかです（例: data: dict default {}）。")), py_get_attr(v_field_decl.get(), "line")], &py_nil()));
			}
			if py_truthy(&py_unary_op(0, py_get_attr(v_field_decl.get(), "has_default"))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp12 = String::new();
tmp12.push_str("store の項目 ");
py_push_str_of(&mut tmp12, &py_get_attr(v_field_decl.get(), "name"));
tmp12.push_str(" には default が必要です。");
py_string(tmp12)
}, py_get_attr(v_field_decl.get(), "line")], &py_nil()));
			}
			v_value.set(py_get_attr(v_field_decl.get(), "default"));
			v_ok = py_index(py_dict_of(vec![py_str_lit("string"), py_bool(py_is_instance_named(v_value.get(), &["str"])), py_str_lit("number"), { let tmp13 = py_bool(py_is_instance_named(v_value.get(), &["int", "float"])); if !py_truthy(&tmp13) { tmp13 } else { py_unary_op(0, py_bool(py_is_instance_named(v_value.get(), &["bool"]))) } }, py_str_lit("boolean"), py_bool(py_is_instance_named(v_value.get(), &["bool"])), py_str_lit("dict"), py_bool(py_is_instance_named(v_value.get(), &["dict"]))]), py_get_attr(v_field_decl.get(), "type_name"));
			if py_truthy(&py_unary_op(0, v_ok.clone())) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp15 = String::new();
tmp15.push_str("store の項目 ");
py_push_str_of(&mut tmp15, &py_get_attr(v_field_decl.get(), "name"));
tmp15.push_str(" の default が型と合っていません。");
py_string(tmp15)
}, py_get_attr(v_field_decl.get(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(py_is_instance_named(v_value.get(), &["str"]))) {
				if py_truthy(&py_bool(py_compare(py_len(v_value.get()), py_int(4000)) > 0)) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("store の文字列は4000文字以内にしてください。"), py_get_attr(v_field_decl.get(), "line")], &py_nil()));
				}
				let _ = fn_checker_Checker__warn_token_like(v_self.get(), &[v_value.get(), py_get_attr(v_field_decl.get(), "line")], &py_nil());
			}
			if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.get(), "type_name"), py_str_lit("dict")))) {
				v_validate_store_value.set(py_func("validate_store_value", py_validate_store_value));
				let tmp16_v_field_decl = v_field_decl.clone();
				let tmp17_v_self = v_self.clone();
				let tmp18_v_validate_store_value = v_validate_store_value.clone();
				let tmp19_v_value = v_value.clone();
				let tmp20_v_exc = v_exc.clone();
				let tmp21_v_field_decl = v_field_decl.clone();
				let tmp22_v_self = v_self.clone();
				let (tmp23, tmp24) = py_try(
					move || -> (String, PyValue) {
	let v_field_decl = tmp16_v_field_decl;
	let v_self = tmp17_v_self;
	let v_validate_store_value = tmp18_v_validate_store_value;
	let v_value = tmp19_v_value;
	let _ = py_call(v_validate_store_value.get(), &[v_field_decl.get(), v_value.get(), py_get_attr(v_field_decl.get(), "line"), py_get_attr(v_self.get(), "_current_filename")], &py_nil());
	("".to_string(), py_nil())
},
					vec![PyHandler { types: vec!["SabaError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_exc = tmp20_v_exc.clone();
	let v_field_decl = tmp21_v_field_decl.clone();
	let v_self = tmp22_v_self.clone();
	let v__exc = PyCell::new(v__exc);
	v_exc.set(v__exc.get());
	return ("".to_string(), py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_get_attr(v_exc.get(), "message"), py_get_attr(v_field_decl.get(), "line")], &py_nil())));
}) }],
					None);
				if tmp23 == "return" { return tmp24; }
				if tmp23 == "break" { break; }
				if tmp23 == "continue" { continue; }
				let _ = tmp24;
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_histories(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_nil();
	for tmp1 in py_iter_of(&py_get_attr(py_get_attr(v_self.clone(), "program"), "histories")) {
		v_decl = tmp1;
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.clone(), "name"), py_get_attr(v_self.clone(), "history_decls")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
tmp3.push_str("history ");
py_push_str_of(&mut tmp3, &py_get_attr(v_decl.clone(), "name"));
tmp3.push_str(" が重なっています。");
py_string(tmp3)
}, py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
		let _ = py_set_index(py_get_attr(v_self.clone(), "history_decls"), py_get_attr(v_decl.clone(), "name"), v_decl.clone());
		if py_truthy(&py_unary_op(0, py_bool({ let tmp4 = py_int(1); let tmp5 = py_get_attr(v_decl.clone(), "limit"); let tmp6 = py_int(100000); py_compare(tmp4.clone(), tmp5.clone()) <= 0 && py_compare(tmp5.clone(), tmp6.clone()) <= 0 }))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("history の limit は1〜100000にしてください。"), py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_functions(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let mut v_builtin_names: PyValue = py_nil();
	let v_decl = PyCell::new(py_nil());
	let mut v_param_name: PyValue = py_nil();
	let v_scope = PyCell::new(py_nil());
	let mut v_seen: PyValue = py_nil();
	let mut v_type_name: PyValue = py_nil();
	v_builtin_names = G_CHECKER_BUILTIN_NAMES.with(|c| c.borrow().clone());
	for tmp1 in py_iter_of(&py_get_attr(py_get_attr(v_self.get(), "program"), "functions")) {
		v_decl.set(tmp1);
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.get(), "name"), py_get_attr(v_self.get(), "function_decls")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp3 = String::new();
tmp3.push_str("関数 ");
py_push_str_of(&mut tmp3, &py_get_attr(v_decl.get(), "name"));
tmp3.push_str(" が重なっています。");
py_string(tmp3)
}, py_get_attr(v_decl.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.get(), "name"), v_builtin_names.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp5 = String::new();
tmp5.push_str("関数名 ");
py_push_str_of(&mut tmp5, &py_get_attr(v_decl.get(), "name"));
tmp5.push_str(" は組み込みと重なっています。");
py_string(tmp5)
}, py_get_attr(v_decl.get(), "line")], &py_nil()));
		}
		let _ = py_set_index(py_get_attr(v_self.get(), "function_decls"), py_get_attr(v_decl.get(), "name"), v_decl.get());
	}
	for tmp6 in py_iter_of(&py_get_attr(py_get_attr(v_self.get(), "program"), "functions")) {
		v_decl.set(tmp6);
		let _ = fn_checker_Checker__check_declared_permissions(v_self.get(), &[v_decl.get()], &py_nil());
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_decl.get(), "params")), py_int(10)) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("関数の引数は10個までです。"), py_get_attr(v_decl.get(), "line")], &py_nil()));
		}
		v_scope.set(py_dict_of(vec![py_str_lit("bot"), py_str_lit("bot"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("message"), py_str_lit("message"), py_str_lit("interaction"), py_str_lit("interaction"), py_str_lit("voice"), py_str_lit("voice"), py_str_lit("thread"), py_str_lit("thread"), py_str_lit("invite"), py_str_lit("invite"), py_str_lit("webhook"), py_str_lit("webhook"), py_str_lit("event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("rule"), py_str_lit("automod_rule"), py_str_lit("entry"), py_str_lit("audit_log_entry"), py_str_lit("emoji"), py_str_lit("emoji"), py_str_lit("sticker"), py_str_lit("sticker"), py_str_lit("tag"), py_str_lit("forum_tag"), py_str_lit("stage"), py_str_lit("stage_instance"), py_str_lit("sound"), py_str_lit("soundboard_sound")]));
		v_seen = py_builtin("set", &[], &py_nil());
		for tmp7 in py_iter_of(&py_get_attr(v_decl.get(), "params")) {
			let tmp8 = py_unpack(tmp7, 2);
			v_param_name = tmp8[0].clone();
			v_type_name = tmp8[1].clone();
			if py_truthy(&py_bool(py_in(v_param_name.clone(), v_seen.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp10 = String::new();
tmp10.push_str("引数 ");
py_push_str_of(&mut tmp10, &v_param_name.clone());
tmp10.push_str(" が重なっています。");
py_string(tmp10)
}, py_get_attr(v_decl.get(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen.clone(), v_param_name.clone());
			if py_truthy(&py_bool(!py_in(v_type_name.clone(), G_CHECKER_PARAM_TYPES.with(|c| c.borrow().clone())))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, {
let mut tmp12 = String::new();
tmp12.push_str("知らない引数の型 ");
py_push_str_of(&mut tmp12, &v_type_name.clone());
tmp12.push_str(" です。");
py_string(tmp12)
}, fn_errors_suggestion_suffix(py_nil(), &[v_type_name.clone(), G_CHECKER_PARAM_TYPES.with(|c| c.borrow().clone())], &py_nil())), py_get_attr(v_decl.get(), "line")], &py_nil()));
			}
			let _ = py_set_index(v_scope.get(), v_param_name.clone(), { if py_truthy(&py_bool(py_in_strs(v_type_name.clone(), &["dict", "datetime"]))) { py_str_lit("record") } else { v_type_name.clone() } });
		}
		let _ = fn_checker_Checker__inject_store_scope(v_self.get(), &[v_scope.get()], &py_nil());
		let _ = py_set_attr(v_self.get(), "_in_function", py_bool(true));
		let tmp13_v_decl = v_decl.clone();
		let tmp14_v_scope = v_scope.clone();
		let tmp15_v_self = v_self.clone();
		let tmp16_v_self = v_self.clone();
		let (tmp17, tmp18) = py_try(
			move || -> (String, PyValue) {
	let v_decl = tmp13_v_decl;
	let v_scope = tmp14_v_scope;
	let v_self = tmp15_v_self;
	let _ = fn_checker_Checker__check_declared_body(v_self.get(), &[v_decl.get(), py_get_attr(v_decl.get(), "body"), v_scope.get(), py_str_lit("function"), py_get_attr(v_decl.get(), "guild_only")], &py_nil());
	("".to_string(), py_nil())
},
			vec![],
			Some(Rc::new(move || {
	let v_self = tmp16_v_self.clone();
	let _ = (move || -> (String, PyValue) {
	let _ = py_set_attr(v_self.get(), "_in_function", py_bool(false));
	("".to_string(), py_nil())
}
	)();
})));
		if tmp17 == "return" { return tmp18; }
		if tmp17 == "break" { break; }
		if tmp17 == "continue" { continue; }
		let _ = tmp18;
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__inject_store_scope(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_scope: PyValue = py_pos(pos, kw, 0, "scope", py_missing());
	if py_truthy(&py_bool(py_in(py_str_lit("global"), py_get_attr(v_self.clone(), "store_decls")))) {
		let _ = py_set_index(v_scope.clone(), py_str_lit("global_store"), py_str_lit("store_global"));
	}
	if py_truthy(&{ let tmp1 = py_bool(py_in(py_str_lit("guild"), py_get_attr(v_self.clone(), "store_decls"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_str_lit("guild"), v_scope.clone())) } }) {
		let _ = py_set_index(v_scope.clone(), py_str_lit("guild_store"), py_str_lit("store_guild"));
	}
	if py_truthy(&{ let tmp2 = py_bool(py_in(py_str_lit("member"), py_get_attr(v_self.clone(), "store_decls"))); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_bool(py_in(py_str_lit("member"), v_scope.clone())); if py_truthy(&tmp3) { tmp3 } else { py_bool(py_in(py_str_lit("author"), v_scope.clone())) } } } }) {
		let _ = py_set_index(v_scope.clone(), py_str_lit("member_store"), py_str_lit("store_member"));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_schedules(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_context: PyValue = py_nil();
	let mut v_decl: PyValue = py_nil();
	let mut v_scope: PyValue = py_nil();
	let mut v_seen: PyValue = py_nil();
	v_seen = py_builtin("set", &[], &py_nil());
	for tmp1 in py_iter_of(&py_get_attr(py_get_attr(v_self.clone(), "program"), "schedules")) {
		v_decl = tmp1;
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.clone(), "name"), v_seen.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
tmp3.push_str("schedule ");
py_push_str_of(&mut tmp3, &py_get_attr(v_decl.clone(), "name"));
tmp3.push_str(" が重なっています。");
py_string(tmp3)
}, py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen.clone(), py_get_attr(v_decl.clone(), "name"));
		let _ = fn_checker_Checker__check_declared_permissions(v_self.clone(), &[v_decl.clone()], &py_nil());
		if py_truthy(&py_get_attr(v_decl.clone(), "bot_owner_only")) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("schedule には bot_owner_only を書けません（実行者がいないためです）。"), py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_decl.clone(), "kind"), py_str_lit("daily")))) {
			if py_truthy(&py_bool(py_is(py_call(py_func_closure("parse_daily_time", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_parse_daily_time(&py_str_of(pos[0].clone())) })), &[py_get_attr(v_decl.clone(), "time_text")], &py_nil()), py_nil()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("daily at は \"07:00\" のような HH:MM 形式で書いてください。"), py_get_attr(v_decl.clone(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(py_is(py_call(py_func_closure("load_timezone", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_load_timezone(&py_str_of(pos[0].clone())) })), &[py_get_attr(v_decl.clone(), "timezone_name")], &py_nil()), py_nil()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp5 = String::new();
tmp5.push_str("知らない timezone ");
py_push_str_of(&mut tmp5, &py_get_attr(v_decl.clone(), "timezone_name"));
tmp5.push_str(" です。");
py_string(tmp5)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_decl.clone(), "timezone_name"), fn_checker__available_timezones(py_nil(), &[], &py_nil())], &py_nil())), py_str_lit("例: \"Asia/Tokyo\"")), py_get_attr(v_decl.clone(), "line")], &py_nil()));
			}
		} else {
			if py_truthy(&py_unary_op(0, py_bool({ let tmp6 = py_int(60); let tmp7 = py_get_attr(v_decl.clone(), "interval_seconds"); let tmp8 = py_bin_op(2, py_int(7), py_int(86400)); py_compare(tmp6.clone(), tmp7.clone()) <= 0 && py_compare(tmp7.clone(), tmp8.clone()) <= 0 }))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("every の間隔は1分〜7日にしてください。"), py_get_attr(v_decl.clone(), "line")], &py_nil()));
			}
		}
		if py_truthy(&py_get_attr(v_decl.clone(), "per_guild")) {
			v_scope = py_dict_of(vec![py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot"), py_str_lit("voice"), py_str_lit("voice")]);
			v_context = py_str_lit("schedule");
		} else {
			v_scope = py_dict_of(vec![py_str_lit("bot"), py_str_lit("bot")]);
			v_context = py_str_lit("schedule_global");
		}
		let _ = fn_checker_Checker__inject_store_scope(v_self.clone(), &[v_scope.clone()], &py_nil());
		let _ = fn_checker_Checker__check_declared_body(v_self.clone(), &[v_decl.clone(), py_get_attr(v_decl.clone(), "body"), v_scope.clone(), v_context.clone(), py_get_attr(v_decl.clone(), "per_guild")], &py_nil());
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_reminders(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_nil();
	let mut v_filename: PyValue = py_nil();
	let mut v_param_name: PyValue = py_nil();
	let mut v_scope: PyValue = py_nil();
	let mut v_seen: PyValue = py_nil();
	let mut v_type_name: PyValue = py_nil();
	for tmp1 in py_iter_of(&py_get_attr(py_get_attr(v_self.clone(), "program"), "reminders")) {
		v_decl = tmp1;
		v_filename = py_get_attr_or(v_decl.clone(), "filename", || py_nil());
		if py_truthy(&v_filename.clone()) {
			let _ = py_set_attr(v_self.clone(), "_current_filename", v_filename.clone());
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.clone(), "name"), py_get_attr(v_self.clone(), "reminder_decls")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
tmp3.push_str("reminder ");
py_push_str_of(&mut tmp3, &py_get_attr(v_decl.clone(), "name"));
tmp3.push_str(" が重なっています。");
py_string(tmp3)
}, py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.clone(), "name"), py_get_attr(v_self.clone(), "function_decls")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp5 = String::new();
tmp5.push_str("reminder ");
py_push_str_of(&mut tmp5, &py_get_attr(v_decl.clone(), "name"));
tmp5.push_str(" は関数名と重なっています。");
py_string(tmp5)
}, py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
		let _ = py_set_index(py_get_attr(v_self.clone(), "reminder_decls"), py_get_attr(v_decl.clone(), "name"), v_decl.clone());
	}
	for tmp6 in py_iter_of(&py_get_attr(py_get_attr(v_self.clone(), "program"), "reminders")) {
		v_decl = tmp6;
		v_filename = py_get_attr_or(v_decl.clone(), "filename", || py_nil());
		if py_truthy(&v_filename.clone()) {
			let _ = py_set_attr(v_self.clone(), "_current_filename", v_filename.clone());
		}
		let _ = fn_checker_Checker__check_declared_permissions(v_self.clone(), &[v_decl.clone()], &py_nil());
		if py_truthy(&py_get_attr(v_decl.clone(), "bot_owner_only")) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("reminder には bot_owner_only を書けません（実行者がいないためです）。"), py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_decl.clone(), "params")), py_int(10)) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("reminder の引数は10個までです。"), py_get_attr(v_decl.clone(), "line")], &py_nil()));
		}
		v_scope = py_dict_of(vec![py_str_lit("bot"), py_str_lit("bot"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("voice"), py_str_lit("voice")]);
		v_seen = py_builtin("set", &[], &py_nil());
		for tmp7 in py_iter_of(&py_get_attr(v_decl.clone(), "params")) {
			let tmp8 = py_unpack(tmp7, 2);
			v_param_name = tmp8[0].clone();
			v_type_name = tmp8[1].clone();
			if py_truthy(&{ let tmp9 = py_bool(py_in(v_param_name.clone(), v_seen.clone())); if py_truthy(&tmp9) { tmp9 } else { py_bool(py_in(v_param_name.clone(), v_scope.clone())) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp11 = String::new();
tmp11.push_str("reminder の引数 ");
py_push_str_of(&mut tmp11, &v_param_name.clone());
tmp11.push_str(" が重なっています。");
py_string(tmp11)
}, py_get_attr(v_decl.clone(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen.clone(), v_param_name.clone());
			if py_truthy(&py_bool(!py_in(v_type_name.clone(), G_CHECKER_REMINDER_PARAM_TYPES.with(|c| c.borrow().clone())))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp13 = String::new();
tmp13.push_str("知らない reminder の引数の型 ");
py_push_str_of(&mut tmp13, &v_type_name.clone());
tmp13.push_str(" です。");
py_string(tmp13)
}, fn_errors_suggestion_suffix(py_nil(), &[v_type_name.clone(), G_CHECKER_REMINDER_PARAM_TYPES.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("reminder の引数には文字列・数値・真偽値・リスト・辞書だけ使えます（保存して再起動後も使うため）。")), py_get_attr(v_decl.clone(), "line")], &py_nil()));
			}
			let _ = py_set_index(v_scope.clone(), v_param_name.clone(), { if py_truthy(&py_bool(py_in_strs(v_type_name.clone(), &["dict", "datetime"]))) { py_str_lit("record") } else { v_type_name.clone() } });
		}
		let _ = fn_checker_Checker__inject_store_scope(v_self.clone(), &[v_scope.clone()], &py_nil());
		let _ = fn_checker_Checker__check_declared_body(v_self.clone(), &[v_decl.clone(), py_get_attr(v_decl.clone(), "body"), v_scope.clone(), py_str_lit("reminder"), py_get_attr(v_decl.clone(), "guild_only")], &py_nil());
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_modals(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_field_decl: PyValue = py_nil();
	let mut v_modal: PyValue = py_nil();
	let mut v_seen: PyValue = py_nil();
	for tmp1 in py_iter_of(&py_get_attr(py_get_attr(v_self.clone(), "program"), "modals")) {
		v_modal = tmp1;
		if py_truthy(&py_bool(py_in(py_get_attr(v_modal.clone(), "id"), py_get_attr(v_self.clone(), "modal_ids")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
tmp3.push_str("モーダル ");
py_push_str_of(&mut tmp3, &py_get_attr(v_modal.clone(), "id"));
tmp3.push_str(" が重なっています。");
py_string(tmp3)
}, py_get_attr(v_modal.clone(), "line")], &py_nil()));
		}
		let _ = py_add(py_get_attr(v_self.clone(), "modal_ids"), py_get_attr(v_modal.clone(), "id"));
		if py_truthy(&{ let tmp4 = py_unary_op(0, py_strip(py_get_attr(v_modal.clone(), "title"), py_nil(), 0)); if py_truthy(&tmp4) { tmp4 } else { py_bool(py_compare(py_len(py_get_attr(v_modal.clone(), "title")), py_int(45)) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("モーダルの title は1〜45文字にしてください。"), py_get_attr(v_modal.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, py_bool({ let tmp5 = py_int(1); let tmp6 = py_len(py_get_attr(v_modal.clone(), "fields")); let tmp7 = py_int(5); py_compare(tmp5.clone(), tmp6.clone()) <= 0 && py_compare(tmp6.clone(), tmp7.clone()) <= 0 }))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("モーダルの field は1〜5件にしてください。"), py_get_attr(v_modal.clone(), "line")], &py_nil()));
		}
		v_seen = py_builtin("set", &[], &py_nil());
		for tmp8 in py_iter_of(&py_get_attr(v_modal.clone(), "fields")) {
			v_field_decl = tmp8;
			if py_truthy(&{ let tmp9 = py_bool(py_in(py_get_attr(v_field_decl.clone(), "name"), v_seen.clone())); if py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_bool(py_in(py_get_attr(v_field_decl.clone(), "name"), py_index(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()), py_str_lit("modal")))); if py_truthy(&tmp10) { tmp10 } else { py_bool(py_in({
let mut tmp11 = String::new();
py_push_str_of(&mut tmp11, &py_get_attr(v_field_decl.clone(), "name"));
tmp11.push_str("_values");
py_string(tmp11)
}, v_seen.clone())) } } } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp13 = String::new();
tmp13.push_str("フィールド ");
py_push_str_of(&mut tmp13, &py_get_attr(v_field_decl.clone(), "name"));
tmp13.push_str(" が重なっています。");
py_string(tmp13)
}, py_get_attr(v_field_decl.clone(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen.clone(), py_get_attr(v_field_decl.clone(), "name"));
			let _ = py_add(v_seen.clone(), {
let mut tmp14 = String::new();
py_push_str_of(&mut tmp14, &py_get_attr(v_field_decl.clone(), "name"));
tmp14.push_str("_values");
py_string(tmp14)
});
			let _ = fn_checker_Checker__check_modal_field(v_self.clone(), &[v_field_decl.clone()], &py_nil());
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_modal_field(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_field_decl: PyValue = py_pos(pos, kw, 0, "field_decl", py_missing());
	let mut v_channel_type: PyValue = py_nil();
	let mut v_defaults: PyValue = py_nil();
	let mut v_ext: PyValue = py_nil();
	let mut v_line: PyValue = py_nil();
	let mut v_max_values: PyValue = py_nil();
	let mut v_min_values: PyValue = py_nil();
	let mut v_scope: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_line = py_get_attr(v_field_decl.clone(), "line");
	if py_truthy(&{ let tmp1 = py_unary_op(0, py_strip(py_get_attr(v_field_decl.clone(), "label"), py_nil(), 0)); if py_truthy(&tmp1) { tmp1 } else { py_bool(py_compare(py_len(py_get_attr(v_field_decl.clone(), "label")), py_int(45)) > 0) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("フィールドの label は1〜45文字にしてください。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_field_decl.clone(), "description")), py_int(100)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("フィールドの description は100文字以内にしてください。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&py_bool(!py_in(py_get_attr(v_field_decl.clone(), "kind"), G_CHECKER_MODAL_FIELD_KINDS.with(|c| c.borrow().clone())))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("フィールドの type は text、select、user_select、role_select、channel_select、mentionable_select、file_upload のどれかです。"), v_line.clone()], &py_nil()));
	}
	let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[py_get_attr(v_field_decl.clone(), "label"), v_line.clone()], &py_nil());
	let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[py_get_attr(v_field_decl.clone(), "description"), v_line.clone()], &py_nil());
	let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[py_get_attr(v_field_decl.clone(), "placeholder"), v_line.clone()], &py_nil());
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_field_decl.clone(), "placeholder")), py_int(100)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("placeholder は100文字以内にしてください。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_field_decl.clone(), "default_expr"), py_nil()))) {
		v_scope = py_dict_of(vec![py_str_lit("bot"), py_str_lit("bot"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("message"), py_str_lit("message"), py_str_lit("interaction"), py_str_lit("interaction")]);
		let _ = fn_checker_Checker__inject_store_scope(v_self.clone(), &[v_scope.clone()], &py_nil());
		let _ = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_field_decl.clone(), "default_expr"), v_scope.clone(), py_str_lit("function")], &py_nil());
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.clone(), "kind"), py_str_lit("text")))) {
		if py_truthy(&py_bool(!py_in_strs(py_get_attr(v_field_decl.clone(), "style"), &["short", "paragraph"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("フィールドの style は short か paragraph です。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp2 = py_get_attr(v_field_decl.clone(), "options"); if py_truthy(&tmp2) { tmp2 } else { py_get_attr(v_field_decl.clone(), "channel_types") } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("テキスト入力に option / channel_types は書けません。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp3 = py_bool(!py_is(py_get_attr(v_field_decl.clone(), "min_values"), py_nil())); if py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(!py_is(py_get_attr(v_field_decl.clone(), "max_values"), py_nil())); if py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_bool(!py_is(py_get_attr(v_field_decl.clone(), "max_size"), py_nil())); if py_truthy(&tmp5) { tmp5 } else { py_get_attr(v_field_decl.clone(), "extensions") } } } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("テキスト入力に min_values / max_values / max_size / extensions は書けません。"), v_line.clone()], &py_nil()));
		}
		for tmp6 in py_iter_of(&py_tuple_of(vec![py_get_attr(v_field_decl.clone(), "min_length"), py_get_attr(v_field_decl.clone(), "max_length")])) {
			v_value = tmp6;
			if py_truthy(&{ let tmp7 = py_bool(!py_is(v_value.clone(), py_nil())); if !py_truthy(&tmp7) { tmp7 } else { py_unary_op(0, py_bool({ let tmp8 = py_int(0); let tmp9 = v_value.clone(); let tmp10 = py_int(4000); py_compare(tmp8.clone(), tmp9.clone()) <= 0 && py_compare(tmp9.clone(), tmp10.clone()) <= 0 })) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_length と max_length は0〜4000です。"), v_line.clone()], &py_nil()));
			}
		}
		if py_truthy(&{ let tmp11 = py_bool(!py_is(py_get_attr(v_field_decl.clone(), "min_length"), py_nil())); if !py_truthy(&tmp11) { tmp11 } else { { let tmp12 = py_bool(!py_is(py_get_attr(v_field_decl.clone(), "max_length"), py_nil())); if !py_truthy(&tmp12) { tmp12 } else { py_bool(py_compare(py_get_attr(v_field_decl.clone(), "min_length"), py_get_attr(v_field_decl.clone(), "max_length")) > 0) } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_length が max_length より大きくなっています。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp13 = py_bool(!py_is(py_get_attr(v_field_decl.clone(), "max_length"), py_nil())); if !py_truthy(&tmp13) { tmp13 } else { py_bool(py_compare(py_len(py_get_attr(v_field_decl.clone(), "default")), py_get_attr(v_field_decl.clone(), "max_length")) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("default が max_length を超えています。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_field_decl.clone(), "default")), py_int(4000)) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("default は4000文字以内にしてください。"), v_line.clone()], &py_nil()));
		}
		return py_nil();
	}
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_field_decl.clone(), "style"), py_str_lit("short")))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("style はテキスト入力だけに書けます。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp14 = py_bool(!py_is(py_get_attr(v_field_decl.clone(), "min_length"), py_nil())); if py_truthy(&tmp14) { tmp14 } else { py_bool(!py_is(py_get_attr(v_field_decl.clone(), "max_length"), py_nil())) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_length / max_length はテキスト入力だけに書けます。"), v_line.clone()], &py_nil()));
	}
	v_min_values = py_get_attr(v_field_decl.clone(), "min_values");
	v_max_values = py_get_attr(v_field_decl.clone(), "max_values");
	if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.clone(), "kind"), py_str_lit("file_upload")))) {
		if py_truthy(&py_get_attr(v_field_decl.clone(), "placeholder")) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("file_upload に placeholder は書けません。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp15 = py_get_attr(v_field_decl.clone(), "options"); if py_truthy(&tmp15) { tmp15 } else { py_get_attr(v_field_decl.clone(), "channel_types") } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("file_upload に option / channel_types は書けません。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp16 = py_get_attr(v_field_decl.clone(), "default"); if py_truthy(&tmp16) { tmp16 } else { py_bool(!py_is(py_get_attr(v_field_decl.clone(), "default_expr"), py_nil())) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("file_upload に default は書けません。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&py_bool(py_is(v_min_values.clone(), py_nil()))) {
			v_min_values = { if py_truthy(&py_get_attr(v_field_decl.clone(), "required")) { py_int(1) } else { py_int(0) } };
		}
		if py_truthy(&py_bool(py_is(v_max_values.clone(), py_nil()))) {
			v_max_values = py_int(1);
		}
		if py_truthy(&{ let tmp20 = py_unary_op(0, py_bool({ let tmp17 = py_int(0); let tmp18 = v_min_values.clone(); let tmp19 = py_int(10); py_compare(tmp17.clone(), tmp18.clone()) <= 0 && py_compare(tmp18.clone(), tmp19.clone()) <= 0 })); if py_truthy(&tmp20) { tmp20 } else { py_unary_op(0, py_bool({ let tmp21 = py_int(1); let tmp22 = v_max_values.clone(); let tmp23 = py_int(10); py_compare(tmp21.clone(), tmp22.clone()) <= 0 && py_compare(tmp22.clone(), tmp23.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("file_upload の min_values は0〜10、max_values は1〜10です。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&py_bool(py_compare(v_min_values.clone(), v_max_values.clone()) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_values が max_values より大きくなっています。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp24 = py_get_attr(v_field_decl.clone(), "required"); if !py_truthy(&tmp24) { tmp24 } else { py_bool(py_compare(v_min_values.clone(), py_int(1)) < 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("required の file_upload は min_values を1以上にしてください。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp25 = py_bool(!py_is(py_get_attr(v_field_decl.clone(), "max_size"), py_nil())); if !py_truthy(&tmp25) { tmp25 } else { py_unary_op(0, py_bool({ let tmp26 = py_int(1); let tmp27 = py_get_attr(v_field_decl.clone(), "max_size"); let tmp28 = G_CHECKER_MODAL_FILE_MAX_SIZE.with(|c| c.borrow().clone()); py_compare(tmp26.clone(), tmp27.clone()) <= 0 && py_compare(tmp27.clone(), tmp28.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("file_upload の max_size は1〜25000000バイトにしてください。"), v_line.clone()], &py_nil()));
		}
		for tmp29 in py_iter_of(&py_get_attr(v_field_decl.clone(), "extensions")) {
			v_ext = tmp29;
			if py_truthy(&py_unary_op(0, py_call(py_module_attr_lit("re", "fullmatch"), &[py_str_lit("[A-Za-z0-9]{1,16}"), v_ext.clone()], &py_nil()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp31 = String::new();
tmp31.push_str("拡張子 ");
py_push_str_of(&mut tmp31, &v_ext.clone());
tmp31.push_str(" の書き方が正しくありません。");
py_string(tmp31)
}, v_line.clone()], &py_nil()));
			}
		}
		let _ = py_set_attr(v_field_decl.clone(), "min_values", v_min_values.clone());
		let _ = py_set_attr(v_field_decl.clone(), "max_values", v_max_values.clone());
		return py_nil();
	}
	if py_truthy(&{ let tmp32 = py_bool(!py_is(py_get_attr(v_field_decl.clone(), "max_size"), py_nil())); if py_truthy(&tmp32) { tmp32 } else { py_get_attr(v_field_decl.clone(), "extensions") } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("max_size / extensions は file_upload だけに書けます。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&py_bool(py_is(v_min_values.clone(), py_nil()))) {
		v_min_values = { if py_truthy(&py_get_attr(v_field_decl.clone(), "required")) { py_int(1) } else { py_int(0) } };
	}
	if py_truthy(&py_bool(py_is(v_max_values.clone(), py_nil()))) {
		v_max_values = py_int(1);
	}
	if py_truthy(&{ let tmp36 = py_unary_op(0, py_bool({ let tmp33 = py_int(0); let tmp34 = v_min_values.clone(); let tmp35 = py_int(25); py_compare(tmp33.clone(), tmp34.clone()) <= 0 && py_compare(tmp34.clone(), tmp35.clone()) <= 0 })); if py_truthy(&tmp36) { tmp36 } else { py_unary_op(0, py_bool({ let tmp37 = py_int(1); let tmp38 = v_max_values.clone(); let tmp39 = py_int(25); py_compare(tmp37.clone(), tmp38.clone()) <= 0 && py_compare(tmp38.clone(), tmp39.clone()) <= 0 })) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_values は0〜25、max_values は1〜25です。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(v_min_values.clone(), v_max_values.clone()) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_values が max_values より大きくなっています。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp40 = py_get_attr(v_field_decl.clone(), "required"); if !py_truthy(&tmp40) { tmp40 } else { py_bool(py_compare(v_min_values.clone(), py_int(1)) < 0) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("required の選択メニューは min_values を1以上にしてください。"), v_line.clone()], &py_nil()));
	}
	let _ = py_set_attr(v_field_decl.clone(), "min_values", v_min_values.clone());
	let _ = py_set_attr(v_field_decl.clone(), "max_values", v_max_values.clone());
	if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.clone(), "kind"), py_str_lit("select")))) {
		if py_truthy(&py_get_attr(v_field_decl.clone(), "channel_types")) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("channel_types は channel_select だけに書けます。"), v_line.clone()], &py_nil()));
		}
		let _ = fn_checker_Checker__check_select_options(v_self.clone(), &[py_get_attr(v_field_decl.clone(), "options"), v_line.clone(), py_dict_of(vec![]), py_str_lit("function"), py_builtin("frozenset", &[], &py_nil()), py_bool(false)], &py_kw_pairs(&[("persistent", py_bool(false))]));
		if py_truthy(&py_bool(py_compare(v_max_values.clone(), py_len(py_get_attr(v_field_decl.clone(), "options"))) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("max_values は option の件数以下にしてください。"), v_line.clone()], &py_nil()));
		}
		v_defaults = {
let tmp2 = py_get_attr(v_field_decl.clone(), "options");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_o = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_o.set(tmp3);
	if !py_truthy(&py_get_attr(v_o.get(), "default")) { continue; }
	tmp1_out.push(v_o.get());
}
py_list_of(tmp1_out)
};
		if py_truthy(&py_bool(py_compare(py_len(v_defaults.clone()), v_max_values.clone()) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("default の option が max_values を超えています。"), v_line.clone()], &py_nil()));
		}
	} else {
		if py_truthy(&py_get_attr(v_field_decl.clone(), "options")) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("対象を選ぶ選択メニューに option は書けません。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.clone(), "kind"), py_str_lit("channel_select")))) {
			for tmp41 in py_iter_of(&py_get_attr(v_field_decl.clone(), "channel_types")) {
				v_channel_type = tmp41;
				if py_truthy(&py_bool(!py_in(v_channel_type.clone(), G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())))) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, py_bin_op(0, py_bin_op(0, {
let mut tmp43 = String::new();
tmp43.push_str("知らないチャンネルの種類 ");
py_push_str_of(&mut tmp43, &v_channel_type.clone());
tmp43.push_str(" です。");
py_string(tmp43)
}, fn_errors_suggestion_suffix(py_nil(), &[v_channel_type.clone(), G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("使えるのは ")), py_join(py_str_lit("、"), py_builtin("sorted", &[G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())], &py_nil()))), py_str_lit(" です。")), v_line.clone()], &py_nil()));
				}
			}
		} else {
			if py_truthy(&py_get_attr(v_field_decl.clone(), "channel_types")) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("channel_types は channel_select だけに書けます。"), v_line.clone()], &py_nil()));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_component_handlers(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_seen_handlers: PyValue = py_pos(pos, kw, 0, "seen_handlers", py_missing());
	let mut v_component_id: PyValue = py_nil();
	let mut v_entries: PyValue = py_nil();
	let mut v_event: PyValue = py_nil();
	let mut v_kind: PyValue = py_nil();
	let mut v_known: PyValue = py_nil();
	let mut v_line: PyValue = py_nil();
	let mut v_needs_handler: PyValue = py_nil();
	let mut v_target_id: PyValue = py_nil();
	for tmp1 in py_iter_of(&py_items(py_get_attr(v_self.clone(), "component_ids"))) {
		let tmp2 = py_unpack(tmp1, 2);
		v_kind = tmp2[0].clone();
		v_entries = tmp2[1].clone();
		for tmp3 in py_iter_of(&v_entries.clone()) {
			let tmp4 = py_unpack(tmp3, 3);
			v_component_id = tmp4[0].clone();
			v_line = tmp4[1].clone();
			v_needs_handler = tmp4[2].clone();
			if py_truthy(&{ let tmp5 = v_needs_handler.clone(); if !py_truthy(&tmp5) { tmp5 } else { py_bool(!py_in(py_tuple_of(vec![v_kind.clone(), v_component_id.clone()]), v_seen_handlers.clone())) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp7 = String::new();
py_push_str_of(&mut tmp7, &v_kind.clone());
tmp7.push_str(" ");
py_push_str_of(&mut tmp7, &v_component_id.clone());
tmp7.push_str(" に対応する on ");
py_push_str_of(&mut tmp7, &v_kind.clone());
tmp7.push_str(" ");
py_push_str_of(&mut tmp7, &v_component_id.clone());
tmp7.push_str(" が必要です。");
py_string(tmp7)
}, v_line.clone()], &py_nil()));
			}
		}
	}
	for tmp8 in py_iter_of(&v_seen_handlers.clone()) {
		let tmp9 = py_unpack(tmp8, 2);
		v_event = tmp9[0].clone();
		v_target_id = tmp9[1].clone();
		if py_truthy(&py_bool(py_in_strs(v_event.clone(), &["button", "select"]))) {
			v_known = {
let tmp2 = py_index(py_get_attr(v_self.clone(), "component_ids"), v_event.clone());
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_entry = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_entry.set(tmp3);
	tmp1_out.push(py_index(v_entry.get(), py_int(0)));
}
py_set_of(tmp1_out)
};
			if py_truthy(&py_bool(!py_in(v_target_id.clone(), v_known.clone()))) {
				let _ = py_append(py_get_attr(v_self.clone(), "warnings"), {
let mut tmp10 = String::new();
tmp10.push_str("on ");
py_push_str_of(&mut tmp10, &v_event.clone());
tmp10.push_str(" ");
py_push_str_of(&mut tmp10, &v_target_id.clone());
tmp10.push_str(" に対応する部品がこのファイルにありません。");
py_string(tmp10)
});
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_bot_settings(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_bot: PyValue = py_pos(pos, kw, 0, "bot", py_missing());
	let mut v_entry: PyValue = py_nil();
	let mut v_guild_id: PyValue = py_nil();
	let mut v_host: PyValue = py_nil();
	let mut v_lowered: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_owner_id: PyValue = py_nil();
	let mut v_parsed_local: PyValue = py_nil();
	let mut v_problem: PyValue = py_nil();
	let mut v_seen: PyValue = py_nil();
	let mut v_seen_env: PyValue = py_nil();
	let mut v_seen_external: PyValue = py_nil();
	let mut v_seen_hosts: PyValue = py_nil();
	let mut v_seen_local: PyValue = py_nil();
	let mut v_seen_override: PyValue = py_nil();
	let mut v_seen_owners: PyValue = py_nil();
	let mut v_shard_id: PyValue = py_nil();
	if py_truthy(&py_bool(!py_is(py_get_attr(v_bot.clone(), "prefix"), py_nil()))) {
		let _ = fn_checker_Checker__check_prefix_text(v_self.clone(), &[py_get_attr(v_bot.clone(), "prefix"), py_get_attr(v_bot.clone(), "line")], &py_nil());
	}
	if py_truthy(&py_bool(!py_in_strs(py_get_attr(v_bot.clone(), "sync_mode"), &["global", "guilds", "manual"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("command_sync は global、guilds、manual のどれかです。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	v_seen = py_builtin("set", &[], &py_nil());
	for tmp1 in py_iter_of(&py_get_attr(v_bot.clone(), "sync_guild_ids")) {
		v_guild_id = tmp1;
		if py_truthy(&py_unary_op(0, fn_commands_is_guild_id(py_nil(), &[v_guild_id.clone()], &py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("command_sync guilds にはサーバーID（17〜20桁の数字）を書いてください。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(v_guild_id.clone(), v_seen.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("command_sync guilds のサーバーIDが重なっています。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen.clone(), v_guild_id.clone());
	}
	if py_truthy(&py_get_attr(v_bot.clone(), "presence_status")) {
		let _ = fn_checker_Checker__check_presence_values(v_self.clone(), &[py_get_attr(v_bot.clone(), "presence_status"), py_get_attr(v_bot.clone(), "presence_activity"), py_get_attr(v_bot.clone(), "presence_text"), py_get_attr(v_bot.clone(), "presence_url"), py_get_attr(v_bot.clone(), "line")], &py_nil());
	}
	if py_truthy(&{ let tmp2 = py_get_attr(v_bot.clone(), "voice_recording"); if !py_truthy(&tmp2) { tmp2 } else { py_bool(!py_in(py_str_lit("guild_voice_states"), py_get_attr(v_bot.clone(), "intents"))) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("voice_recording enabled には intents に guild_voice_states が必要です。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp3 = py_bool(py_eq(py_get_attr(v_bot.clone(), "sync_mode"), py_str_lit("guilds"))); if !py_truthy(&tmp3) { tmp3 } else { py_unary_op(0, py_get_attr(v_bot.clone(), "sync_guild_ids")) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("command_sync guilds にはサーバーIDが必要です。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_is(py_call(py_func_closure("load_timezone", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_load_timezone(&py_str_of(pos[0].clone())) })), &[py_get_attr(v_bot.clone(), "timezone_name")], &py_nil()), py_nil()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp5 = String::new();
tmp5.push_str("知らない timezone ");
py_push_str_of(&mut tmp5, &py_get_attr(v_bot.clone(), "timezone_name"));
tmp5.push_str(" です。");
py_string(tmp5)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_bot.clone(), "timezone_name"), fn_checker__available_timezones(py_nil(), &[], &py_nil())], &py_nil())), py_str_lit("例: timezone \"Asia/Tokyo\"")), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(!py_in_strs(py_get_attr(v_bot.clone(), "shard_mode"), &["", "auto", "manual"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("sharding は auto、manual、off のどれかです。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp6 = py_bool(py_eq(py_get_attr(v_bot.clone(), "shard_mode"), py_str_lit("manual"))); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_is(py_get_attr(v_bot.clone(), "shard_count"), py_nil())) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("sharding manual には count が必要です（例: sharding manual count 4）。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp7 = py_bool(!py_is(py_get_attr(v_bot.clone(), "shard_count"), py_nil())); if !py_truthy(&tmp7) { tmp7 } else { py_unary_op(0, py_bool({ let tmp8 = py_int(1); let tmp9 = py_get_attr(v_bot.clone(), "shard_count"); let tmp10 = py_int(1024); py_compare(tmp8.clone(), tmp9.clone()) <= 0 && py_compare(tmp9.clone(), tmp10.clone()) <= 0 })) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("sharding count は1〜1024にしてください。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(!py_eq(py_len(py_builtin("set", &[py_get_attr(v_bot.clone(), "shard_ids")], &py_nil())), py_len(py_get_attr(v_bot.clone(), "shard_ids"))))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("sharding ids が重なっています。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	for tmp11 in py_iter_of(&py_get_attr(v_bot.clone(), "shard_ids")) {
		v_shard_id = tmp11;
		if py_truthy(&{ let tmp12 = py_bool(py_compare(v_shard_id.clone(), py_int(0)) < 0); if py_truthy(&tmp12) { tmp12 } else { { let tmp13 = py_bool(!py_is(py_get_attr(v_bot.clone(), "shard_count"), py_nil())); if !py_truthy(&tmp13) { tmp13 } else { py_bool(py_compare(v_shard_id.clone(), py_get_attr(v_bot.clone(), "shard_count")) >= 0) } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("sharding ids は0以上、count 未満にしてください。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&{ let tmp14 = py_get_attr(v_bot.clone(), "shard_ids"); if !py_truthy(&tmp14) { tmp14 } else { py_unary_op(0, py_get_attr(v_bot.clone(), "shard_mode")) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("sharding ids は sharding auto / manual と一緒に書いてください。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_is(py_call(py_func_closure("normalize_level", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_normalize_level(&py_str_of(pos[0].clone())) })), &[py_get_attr(v_bot.clone(), "log_level")], &py_nil()), py_nil()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("logging level は debug、info、warn、error のどれかです。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(!py_in(py_get_attr(v_bot.clone(), "log_format"), py_log_formats()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("logging format は text か json です。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_bot.clone(), "http_allow_hosts")), py_int(50)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("http allow は50件までです。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	v_seen_hosts = py_builtin("set", &[], &py_nil());
	for tmp15 in py_iter_of(&py_get_attr(v_bot.clone(), "http_allow_hosts")) {
		v_host = tmp15;
		if py_truthy(&py_unary_op(0, py_call(py_func_closure("valid_allow_host", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_valid_allow_host(&py_str_of(pos[0].clone())) })), &[v_host.clone()], &py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp17 = String::new();
tmp17.push_str("http allow のホスト ");
py_push_str_of(&mut tmp17, &v_host.clone());
tmp17.push_str(" が正しくありません（例: allow \"api.example.com\"、サブドメインは \"*.example.com\"）。");
py_string(tmp17)
}, py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		v_lowered = py_lower(v_host.clone());
		if py_truthy(&py_bool(py_in(v_lowered.clone(), v_seen_hosts.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp19 = String::new();
tmp19.push_str("http allow ");
py_push_str_of(&mut tmp19, &v_host.clone());
tmp19.push_str(" が重なっています。");
py_string(tmp19)
}, py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_hosts.clone(), v_lowered.clone());
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_bot.clone(), "http_allow_local")), py_int(50)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("http allow_local は50件までです。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	v_seen_local = py_builtin("set", &[], &py_nil());
	for tmp20 in py_iter_of(&py_get_attr(v_bot.clone(), "http_allow_local")) {
		v_entry = tmp20;
		v_parsed_local = py_call(py_func_closure("parse_allow_local", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_parse_allow_local(&py_str_of(pos[0].clone())) })), &[v_entry.clone()], &py_nil());
		if py_truthy(&py_bool(py_is(v_parsed_local.clone(), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp22 = String::new();
tmp22.push_str("http allow_local の指定 ");
py_push_str_of(&mut tmp22, &v_entry.clone());
tmp22.push_str(" が正しくありません。ループバックのホスト:ポートを書いてください（例: allow_local \"127.0.0.1:11434\"）。ワイルドカードやプライベートLAN・メタデータ宛先は書けません。");
py_string(tmp22)
}, py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(v_parsed_local.clone(), v_seen_local.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp24 = String::new();
tmp24.push_str("http allow_local ");
py_push_str_of(&mut tmp24, &v_entry.clone());
tmp24.push_str(" が重なっています。");
py_string(tmp24)
}, py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_local.clone(), v_parsed_local.clone());
	}
	if py_truthy(&py_unary_op(0, py_bool({ let tmp25 = py_float(0.1); let tmp26 = py_get_attr(v_bot.clone(), "http_timeout"); let tmp27 = py_int(30); py_compare(tmp25.clone(), tmp26.clone()) <= 0 && py_compare(tmp26.clone(), tmp27.clone()) <= 0 }))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("http timeout は0.1〜30秒にしてください。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_unary_op(0, py_bool({ let tmp28 = py_int(1024); let tmp29 = py_get_attr(v_bot.clone(), "http_max_bytes"); let tmp30 = py_int(1048576); py_compare(tmp28.clone(), tmp29.clone()) <= 0 && py_compare(tmp29.clone(), tmp30.clone()) <= 0 }))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("http max_bytes は1024〜1048576にしてください。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(!py_in_strs(py_get_attr(v_bot.clone(), "reminder_restart"), &["fire", "skip"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("reminder_restart は fire か skip です。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_bot.clone(), "env_allow")), py_int(50)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("env allow は50件までです。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	v_seen_env = py_builtin("set", &[], &py_nil());
	for tmp31 in py_iter_of(&py_get_attr(v_bot.clone(), "env_allow")) {
		v_name = tmp31;
		v_problem = fn_env_config_env_name_problem(py_nil(), &[v_name.clone()], &py_nil());
		if py_truthy(&py_bool(!py_is(v_problem.clone(), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[v_problem.clone(), py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(v_name.clone(), v_seen_env.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp33 = String::new();
tmp33.push_str("env allow ");
py_push_str_of(&mut tmp33, &v_name.clone());
tmp33.push_str(" が重なっています。");
py_string(tmp33)
}, py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_env.clone(), v_name.clone());
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_bot.clone(), "env_override")), py_int(50)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("env override は50件までです。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	v_seen_override = py_builtin("set", &[], &py_nil());
	for tmp34 in py_iter_of(&py_get_attr(v_bot.clone(), "env_override")) {
		v_name = tmp34;
		v_problem = fn_env_config_env_name_problem(py_nil(), &[v_name.clone()], &py_nil());
		if py_truthy(&py_bool(!py_is(v_problem.clone(), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[v_problem.clone(), py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(v_name.clone(), v_seen_override.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp36 = String::new();
tmp36.push_str("env override ");
py_push_str_of(&mut tmp36, &v_name.clone());
tmp36.push_str(" が重なっています。");
py_string(tmp36)
}, py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_override.clone(), v_name.clone());
		if py_truthy(&py_bool(!py_in(v_name.clone(), v_seen_env.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp38 = String::new();
tmp38.push_str("env override ");
py_push_str_of(&mut tmp38, &v_name.clone());
tmp38.push_str(" は env allow にも書いてください（例: env { allow \"");
py_push_str_of(&mut tmp38, &v_name.clone());
tmp38.push_str("\" override \"");
py_push_str_of(&mut tmp38, &v_name.clone());
tmp38.push_str("\" }）。上書きできるのは、読むことを許可した非秘密の設定だけです。");
py_string(tmp38)
}, py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&{ let tmp39 = py_get_attr(v_bot.clone(), "owner_env"); if !py_truthy(&tmp39) { tmp39 } else { py_bool(py_in(py_get_attr(v_bot.clone(), "owner_env"), v_seen_override.clone())) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("owner_env の環境変数は env override できません。Botオーナーの判定は上書きの影響を受けないため、紛らわしい宣言は弾きます。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	v_seen_owners = py_builtin("set", &[], &py_nil());
	for tmp40 in py_iter_of(&py_get_attr(v_bot.clone(), "owner_ids")) {
		v_owner_id = tmp40;
		if py_truthy(&py_unary_op(0, fn_commands_is_guild_id(py_nil(), &[v_owner_id.clone()], &py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("owner_id にはユーザーID（17〜20桁の数字）を書いてください。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(v_owner_id.clone(), v_seen_owners.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("owner_id が重なっています。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_owners.clone(), v_owner_id.clone());
	}
	if py_truthy(&py_get_attr(v_bot.clone(), "owner_env")) {
		v_problem = fn_env_config_env_name_problem(py_nil(), &[py_get_attr(v_bot.clone(), "owner_env")], &py_nil());
		if py_truthy(&py_bool(!py_is(v_problem.clone(), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[v_problem.clone(), py_get_attr(v_bot.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_unary_op(0, py_bool({ let tmp41 = py_int(1); let tmp42 = py_get_attr(v_bot.clone(), "speech_max_chars"); let tmp43 = py_int(2000); py_compare(tmp41.clone(), tmp42.clone()) <= 0 && py_compare(tmp42.clone(), tmp43.clone()) <= 0 }))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("speech max_chars は1〜2000にしてください（既定は200。環境変数 SABA_TTS_MAX_CHARS でも上書きできます）。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(!py_in_strs(py_get_attr(v_bot.clone(), "speech_on_exceed"), &["error", "truncate", "split"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("speech on_exceed は error、truncate、split のどれかです。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_bot.clone(), "external_commands")), py_int(20)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("external_commands allow は20件までです。"), py_get_attr(v_bot.clone(), "line")], &py_nil()));
	}
	v_seen_external = py_builtin("set", &[], &py_nil());
	for tmp44 in py_iter_of(&py_get_attr(v_bot.clone(), "external_commands")) {
		v_entry = tmp44;
		if py_truthy(&py_unary_op(0, py_call(py_module_attr_lit("re", "fullmatch"), &[py_str_lit("[a-z][a-z0-9_-]{0,31}"), py_get_attr(v_entry.clone(), "name")], &py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("external_commands の名前は小文字の英数字、-、_ の1〜32文字にしてください。"), py_get_attr(v_entry.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_entry.clone(), "name"), v_seen_external.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp46 = String::new();
tmp46.push_str("external_commands ");
py_push_str_of(&mut tmp46, &py_get_attr(v_entry.clone(), "name"));
tmp46.push_str(" が重なっています。");
py_string(tmp46)
}, py_get_attr(v_entry.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_external.clone(), py_get_attr(v_entry.clone(), "name"));
		if py_truthy(&{ let tmp47 = py_unary_op(0, py_strip(py_get_attr(v_entry.clone(), "command"), py_nil(), 0)); if py_truthy(&tmp47) { tmp47 } else { { let tmp48 = py_builtin("any", &[{
let tmp2 = py_get_attr(v_entry.clone(), "command");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_ch = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_ch.set(tmp3);
	tmp1_out.push(py_str_pred(v_ch.get(), 3));
}
py_list_of(tmp1_out)
}], &py_nil()); if py_truthy(&tmp48) { tmp48 } else { py_bool(py_in(py_str_lit("\u{0}"), py_get_attr(v_entry.clone(), "command"))) } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("external_commands command には実行ファイルの場所を1つだけ書いてください（シェルは使いません。引数は run_external のリストで渡します）。"), py_get_attr(v_entry.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, py_bool({ let tmp49 = py_float(0.1); let tmp50 = py_get_attr(v_entry.clone(), "timeout_seconds"); let tmp51 = py_int(60); py_compare(tmp49.clone(), tmp50.clone()) <= 0 && py_compare(tmp50.clone(), tmp51.clone()) <= 0 }))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("external_commands timeout は0.1〜60秒にしてください。"), py_get_attr(v_entry.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, py_bool({ let tmp52 = py_int(1024); let tmp53 = py_get_attr(v_entry.clone(), "max_output_bytes"); let tmp54 = py_int(1048576); py_compare(tmp52.clone(), tmp53.clone()) <= 0 && py_compare(tmp53.clone(), tmp54.clone()) <= 0 }))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("external_commands max_output_bytes は1024〜1048576にしてください。"), py_get_attr(v_entry.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, py_bool({ let tmp55 = py_int(0); let tmp56 = py_get_attr(v_entry.clone(), "max_input_bytes"); let tmp57 = py_int(1048576); py_compare(tmp55.clone(), tmp56.clone()) <= 0 && py_compare(tmp56.clone(), tmp57.clone()) <= 0 }))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("external_commands max_input_bytes は0〜1048576にしてください。"), py_get_attr(v_entry.clone(), "line")], &py_nil()));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_presence_values(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_status: PyValue = py_pos(pos, kw, 0, "status", py_missing());
	let mut v_activity: PyValue = py_pos(pos, kw, 1, "activity", py_missing());
	let mut v_text: PyValue = py_pos(pos, kw, 2, "text", py_missing());
	let mut v_url: PyValue = py_pos(pos, kw, 3, "url", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 4, "line", py_missing());
	if py_truthy(&py_bool(!py_in(v_status.clone(), G_COMMANDS_PRESENCE_STATUSES.with(|c| c.borrow().clone())))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("プレゼンスの状態は online、idle、dnd、invisible、offline のどれかです。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp1 = v_activity.clone(); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(v_activity.clone(), G_COMMANDS_ACTIVITY_TYPES.with(|c| c.borrow().clone()))) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("アクティビティは playing、streaming、listening、watching、competing、custom、none のどれかです。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp2 = v_activity.clone(); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_bool(!py_eq(v_activity.clone(), py_str_lit("none"))); if !py_truthy(&tmp3) { tmp3 } else { py_unary_op(0, py_strip(v_text.clone(), py_nil(), 0)) } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("アクティビティの文章が空です。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(py_len(v_text.clone()), py_int(128)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("アクティビティの文章は128文字以内にしてください。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&py_bool(py_eq(v_activity.clone(), py_str_lit("streaming")))) {
		if py_truthy(&py_unary_op(0, py_starts_with(v_url.clone(), py_str_lit("https://")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("streaming には https の url が必要です（例: url \"https://twitch.tv/example\"）。"), v_line.clone()], &py_nil()));
		}
	} else {
		if py_truthy(&v_url.clone()) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("url は streaming のときだけ書けます。"), v_line.clone()], &py_nil()));
		}
	}
	let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[v_text.clone(), v_line.clone()], &py_nil());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_prefix_text(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_prefix: PyValue = py_pos(pos, kw, 0, "prefix", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	if py_truthy(&{ let tmp1 = py_unary_op(0, v_prefix.clone()); if py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_compare(py_len(v_prefix.clone()), py_int(5)) > 0); if py_truthy(&tmp2) { tmp2 } else { py_builtin("any", &[{
let tmp2 = v_prefix.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_ch = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_ch.set(tmp3);
	tmp1_out.push(py_str_pred(v_ch.get(), 3));
}
py_list_of(tmp1_out)
}], &py_nil()) } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix は空白を含まない1〜5文字にしてください（例: prefix \"!\"）。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp3 = py_starts_with(v_prefix.clone(), py_str_lit("/")); if py_truthy(&tmp3) { tmp3 } else { py_starts_with(v_prefix.clone(), py_str_lit("<@")) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix に / やメンションは使えません。"), v_line.clone()], &py_nil()));
	}
	let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[v_prefix.clone(), v_line.clone()], &py_nil());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_all_commands(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_alias: PyValue = py_nil();
	let mut v_command: PyValue = py_nil();
	let mut v_group: PyValue = py_nil();
	let mut v_kind: PyValue = py_nil();
	let mut v_program: PyValue = py_nil();
	let mut v_seen: PyValue = py_nil();
	let mut v_seen_prefix: PyValue = py_nil();
	let mut v_seen_top: PyValue = py_nil();
	v_program = py_get_attr(v_self.clone(), "program");
	v_seen_top = py_builtin("set", &[], &py_nil());
	for tmp1 in py_iter_of(&py_get_attr(v_program.clone(), "commands")) {
		v_command = tmp1;
		let _ = fn_checker_Checker__check_command_name(v_self.clone(), &[py_get_attr(v_command.clone(), "name"), py_get_attr(v_command.clone(), "line")], &py_nil());
		if py_truthy(&py_bool(py_in(py_get_attr(v_command.clone(), "name"), v_seen_top.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
tmp3.push_str("コマンド ");
py_push_str_of(&mut tmp3, &py_get_attr(v_command.clone(), "name"));
tmp3.push_str(" が重なっています。");
py_string(tmp3)
}, py_get_attr(v_command.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_top.clone(), py_get_attr(v_command.clone(), "name"));
		let _ = fn_checker_Checker__check_command(v_self.clone(), &[v_command.clone()], &py_nil());
	}
	for tmp4 in py_iter_of(&py_get_attr(v_program.clone(), "command_groups")) {
		v_group = tmp4;
		let _ = fn_checker_Checker__check_command_name(v_self.clone(), &[py_get_attr(v_group.clone(), "name"), py_get_attr(v_group.clone(), "line")], &py_nil());
		if py_truthy(&py_bool(py_in(py_get_attr(v_group.clone(), "name"), v_seen_top.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp6 = String::new();
tmp6.push_str("コマンド ");
py_push_str_of(&mut tmp6, &py_get_attr(v_group.clone(), "name"));
tmp6.push_str(" が重なっています。");
py_string(tmp6)
}, py_get_attr(v_group.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_top.clone(), py_get_attr(v_group.clone(), "name"));
		let _ = fn_checker_Checker__check_group(v_self.clone(), &[v_group.clone()], &py_nil());
	}
	if py_truthy(&py_bool(py_compare(py_len(v_seen_top.clone()), py_int(100)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("スラッシュコマンドは100件までです。"), { if py_truthy(&py_get_attr(v_program.clone(), "bot")) { py_get_attr(py_get_attr(v_program.clone(), "bot"), "line") } else { py_int(1) } }], &py_nil()));
	}
	for tmp7 in py_iter_of(&py_tuple_of(vec![py_str_lit("context_user"), py_str_lit("context_message")])) {
		v_kind = tmp7;
		v_seen = py_builtin("set", &[], &py_nil());
		for tmp8 in py_iter_of(&py_get_attr(v_program.clone(), "context_menus")) {
			v_command = tmp8;
			if py_truthy(&py_bool(!py_eq(py_get_attr(v_command.clone(), "kind"), v_kind.clone()))) {
				continue;
			}
			if py_truthy(&py_bool(py_in(py_get_attr(v_command.clone(), "name"), v_seen.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp10 = String::new();
tmp10.push_str("コンテキストメニュー ");
py_push_str_of(&mut tmp10, &py_get_attr(v_command.clone(), "name"));
tmp10.push_str(" が重なっています。");
py_string(tmp10)
}, py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen.clone(), py_get_attr(v_command.clone(), "name"));
			let _ = fn_checker_Checker__check_command(v_self.clone(), &[v_command.clone()], &py_nil());
		}
		if py_truthy(&py_bool(py_compare(py_len(v_seen.clone()), py_int(15)) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("コンテキストメニューは種類ごとに15件までです。"), { if py_truthy(&py_get_attr(v_program.clone(), "bot")) { py_get_attr(py_get_attr(v_program.clone(), "bot"), "line") } else { py_int(1) } }], &py_nil()));
		}
	}
	v_seen_prefix = py_builtin("set", &[], &py_nil());
	for tmp11 in py_iter_of(&py_get_attr(v_program.clone(), "prefix_commands")) {
		v_command = tmp11;
		let _ = fn_checker_Checker__check_command_name(v_self.clone(), &[py_get_attr(v_command.clone(), "name"), py_get_attr(v_command.clone(), "line")], &py_nil());
		for tmp12 in py_iter_of(&py_list_of(vec![py_get_attr(v_command.clone(), "name"), py_star(py_get_attr(v_command.clone(), "aliases"))])) {
			v_alias = tmp12;
			let _ = fn_checker_Checker__check_command_name(v_self.clone(), &[v_alias.clone(), py_get_attr(v_command.clone(), "line")], &py_nil());
			if py_truthy(&py_bool(py_in(v_alias.clone(), v_seen_prefix.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp14 = String::new();
tmp14.push_str("プレフィックスコマンド ");
py_push_str_of(&mut tmp14, &v_alias.clone());
tmp14.push_str(" が重なっています。");
py_string(tmp14)
}, py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen_prefix.clone(), v_alias.clone());
		}
		let _ = fn_checker_Checker__check_command(v_self.clone(), &[v_command.clone()], &py_nil());
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_command_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_name: PyValue = py_pos(pos, kw, 0, "name", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	if py_truthy(&py_unary_op(0, py_call(py_get_attr(G_CHECKER__COMMAND_NAME.with(|c| c.borrow().clone()), "match"), &[v_name.clone()], &py_nil()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("コマンド名は小文字の英数字、-、_ の1〜32文字にしてください。"), v_line.clone()], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_group(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_group: PyValue = py_pos(pos, kw, 0, "group", py_missing());
	let mut v_children: PyValue = py_nil();
	let mut v_command: PyValue = py_nil();
	let mut v_seen: PyValue = py_nil();
	let mut v_subgroup: PyValue = py_nil();
	if py_truthy(&py_unary_op(0, py_strip(py_get_attr(v_group.clone(), "description"), py_nil(), 0))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp2 = String::new();
tmp2.push_str("command_group ");
py_push_str_of(&mut tmp2, &py_get_attr(v_group.clone(), "name"));
tmp2.push_str(" には description が必要です。");
py_string(tmp2)
}, py_get_attr(v_group.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_group.clone(), "description")), py_int(100)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("description は100文字以内にしてください。"), py_get_attr(v_group.clone(), "line")], &py_nil()));
	}
	let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[py_get_attr(v_group.clone(), "description"), py_get_attr(v_group.clone(), "line")], &py_nil());
	let _ = fn_checker_Checker__check_declared_permissions(v_self.clone(), &[v_group.clone()], &py_nil());
	let _ = fn_checker_Checker__check_command_settings(v_self.clone(), &[v_group.clone()], &py_nil());
	let _ = fn_checker_Checker__check_localizations(v_self.clone(), &[v_group.clone()], &py_kw_pairs(&[("name_is_command", py_bool(true))]));
	v_children = py_bin_op(0, py_len(py_get_attr(v_group.clone(), "commands")), py_len(py_get_attr(v_group.clone(), "groups")));
	if py_truthy(&py_bool(py_eq(v_children.clone(), py_int(0)))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp4 = String::new();
tmp4.push_str("command_group ");
py_push_str_of(&mut tmp4, &py_get_attr(v_group.clone(), "name"));
tmp4.push_str(" には command が1つ以上必要です。");
py_string(tmp4)
}, py_get_attr(v_group.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(v_children.clone(), py_int(25)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("command_group の中身は25件までです。"), py_get_attr(v_group.clone(), "line")], &py_nil()));
	}
	v_seen = py_builtin("set", &[], &py_nil());
	for tmp5 in py_iter_of(&py_get_attr(v_group.clone(), "commands")) {
		v_command = tmp5;
		let _ = fn_checker_Checker__check_command_name(v_self.clone(), &[py_get_attr(v_command.clone(), "name"), py_get_attr(v_command.clone(), "line")], &py_nil());
		if py_truthy(&py_bool(py_in(py_get_attr(v_command.clone(), "name"), v_seen.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp7 = String::new();
tmp7.push_str("コマンド ");
py_push_str_of(&mut tmp7, &py_get_attr(v_command.clone(), "qualified_name"));
tmp7.push_str(" が重なっています。");
py_string(tmp7)
}, py_get_attr(v_command.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen.clone(), py_get_attr(v_command.clone(), "name"));
		let _ = fn_checker_Checker__check_command(v_self.clone(), &[v_command.clone()], &py_nil());
	}
	for tmp8 in py_iter_of(&py_get_attr(v_group.clone(), "groups")) {
		v_subgroup = tmp8;
		let _ = fn_checker_Checker__check_command_name(v_self.clone(), &[py_get_attr(v_subgroup.clone(), "name"), py_get_attr(v_subgroup.clone(), "line")], &py_nil());
		if py_truthy(&py_bool(py_in(py_get_attr(v_subgroup.clone(), "name"), v_seen.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp10 = String::new();
tmp10.push_str("コマンド ");
py_push_str_of(&mut tmp10, &py_get_attr(v_subgroup.clone(), "qualified_name"));
tmp10.push_str(" が重なっています。");
py_string(tmp10)
}, py_get_attr(v_subgroup.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen.clone(), py_get_attr(v_subgroup.clone(), "name"));
		let _ = fn_checker_Checker__check_group(v_self.clone(), &[v_subgroup.clone()], &py_nil());
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_command_settings(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_target: PyValue = py_pos(pos, kw, 0, "target", py_missing());
	let mut v_bot: PyValue = py_nil();
	let mut v_channel_env: PyValue = py_nil();
	let mut v_channel_id: PyValue = py_nil();
	let mut v_channel_ids: PyValue = py_nil();
	let mut v_context: PyValue = py_nil();
	let mut v_contexts: PyValue = py_nil();
	let mut v_effective_installs: PyValue = py_nil();
	let mut v_guild_id: PyValue = py_nil();
	let mut v_guild_ids: PyValue = py_nil();
	let mut v_install: PyValue = py_nil();
	let mut v_installs: PyValue = py_nil();
	let mut v_line: PyValue = py_nil();
	let mut v_problem: PyValue = py_nil();
	let mut v_seconds: PyValue = py_nil();
	let mut v_seen_channels: PyValue = py_nil();
	let mut v_seen_guilds: PyValue = py_nil();
	v_line = py_get_attr(v_target.clone(), "line");
	v_contexts = py_get_attr(v_target.clone(), "contexts");
	v_installs = py_get_attr(v_target.clone(), "installs");
	v_guild_ids = py_get_attr(v_target.clone(), "guild_ids");
	if py_truthy(&py_bool(!py_is(v_contexts.clone(), py_nil()))) {
		if py_truthy(&{ let tmp1 = py_unary_op(0, v_contexts.clone()); if py_truthy(&tmp1) { tmp1 } else { py_bool(!py_eq(py_len(py_builtin("set", &[v_contexts.clone()], &py_nil())), py_len(v_contexts.clone()))) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("contexts は重ならないよう1つ以上書いてください。"), v_line.clone()], &py_nil()));
		}
		for tmp2 in py_iter_of(&v_contexts.clone()) {
			v_context = tmp2;
			if py_truthy(&py_bool(!py_in(v_context.clone(), G_COMMANDS_CONTEXT_NAMES.with(|c| c.borrow().clone())))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp4 = String::new();
tmp4.push_str("知らない実行文脈 ");
py_push_str_of(&mut tmp4, &v_context.clone());
tmp4.push_str(" です。");
py_string(tmp4)
}, fn_errors_suggestion_suffix(py_nil(), &[v_context.clone(), G_COMMANDS_CONTEXT_NAMES.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("使えるのは guild、bot_dm、private_channel です。")), v_line.clone()], &py_nil()));
			}
		}
		if py_truthy(&{ let tmp5 = py_get_attr(v_target.clone(), "guild_only"); if !py_truthy(&tmp5) { tmp5 } else { py_bool(!py_eq(v_contexts.clone(), py_list_of(vec![py_str_lit("guild")]))) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("guild_only と contexts が食い違っています。どちらかだけ書いてください。"), v_line.clone()], &py_nil()));
		}
	}
	if py_truthy(&py_bool(!py_is(v_installs.clone(), py_nil()))) {
		if py_truthy(&{ let tmp6 = py_unary_op(0, v_installs.clone()); if py_truthy(&tmp6) { tmp6 } else { py_bool(!py_eq(py_len(py_builtin("set", &[v_installs.clone()], &py_nil())), py_len(v_installs.clone()))) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("installs は重ならないよう1つ以上書いてください。"), v_line.clone()], &py_nil()));
		}
		for tmp7 in py_iter_of(&v_installs.clone()) {
			v_install = tmp7;
			if py_truthy(&py_bool(!py_in(v_install.clone(), G_COMMANDS_INSTALL_NAMES.with(|c| c.borrow().clone())))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp9 = String::new();
tmp9.push_str("知らないインストール種別 ");
py_push_str_of(&mut tmp9, &v_install.clone());
tmp9.push_str(" です。");
py_string(tmp9)
}, fn_errors_suggestion_suffix(py_nil(), &[v_install.clone(), G_COMMANDS_INSTALL_NAMES.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("使えるのは guild、user です。")), v_line.clone()], &py_nil()));
			}
		}
	}
	v_effective_installs = { if py_truthy(&py_bool(!py_is(v_installs.clone(), py_nil()))) { v_installs.clone() } else { py_list_of(vec![py_str_lit("guild")]) } };
	if py_truthy(&{ let tmp10 = py_bool(!py_is(v_contexts.clone(), py_nil())); if !py_truthy(&tmp10) { tmp10 } else { { let tmp11 = py_bool(py_in(py_str_lit("private_channel"), v_contexts.clone())); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_in(py_str_lit("user"), v_effective_installs.clone())) } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("private_channel で使うには installs に user が必要です（ユーザーインストール）。"), v_line.clone()], &py_nil()));
	}
	v_seen_guilds = py_builtin("set", &[], &py_nil());
	for tmp12 in py_iter_of(&v_guild_ids.clone()) {
		v_guild_id = tmp12;
		if py_truthy(&py_unary_op(0, fn_commands_is_guild_id(py_nil(), &[v_guild_id.clone()], &py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("guilds にはサーバーID（17〜20桁の数字）を書いてください。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(v_guild_id.clone(), v_seen_guilds.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("guilds のサーバーIDが重なっています。"), v_line.clone()], &py_nil()));
		}
		let _ = py_add(v_seen_guilds.clone(), v_guild_id.clone());
	}
	if py_truthy(&{ let tmp13 = v_guild_ids.clone(); if !py_truthy(&tmp13) { tmp13 } else { py_bool(py_in(py_str_lit("user"), v_effective_installs.clone())) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("guilds で指定したサーバー専用コマンドは、ユーザーインストールでは使えません。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp14 = v_guild_ids.clone(); if !py_truthy(&tmp14) { tmp14 } else { { let tmp15 = py_bool(!py_is(v_contexts.clone(), py_nil())); if !py_truthy(&tmp15) { tmp15 } else { py_bool(!py_eq(v_contexts.clone(), py_list_of(vec![py_str_lit("guild")]))) } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("guilds で指定したコマンドの contexts は guild だけにしてください。"), v_line.clone()], &py_nil()));
	}
	v_channel_ids = py_get_attr(v_target.clone(), "channel_ids");
	if py_truthy(&py_bool(py_compare(py_len(v_channel_ids.clone()), py_int(100)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("only_in_channels は100件までです。"), v_line.clone()], &py_nil()));
	}
	v_seen_channels = py_builtin("set", &[], &py_nil());
	for tmp16 in py_iter_of(&v_channel_ids.clone()) {
		v_channel_id = tmp16;
		if py_truthy(&py_unary_op(0, fn_commands_is_guild_id(py_nil(), &[v_channel_id.clone()], &py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("only_in_channels にはチャンネルID（17〜20桁の数字）を書いてください。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(v_channel_id.clone(), v_seen_channels.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("only_in_channels のチャンネルIDが重なっています。"), v_line.clone()], &py_nil()));
		}
		let _ = py_add(v_seen_channels.clone(), v_channel_id.clone());
	}
	v_channel_env = py_get_attr(v_target.clone(), "channel_env");
	if py_truthy(&v_channel_env.clone()) {
		v_problem = fn_env_config_env_name_problem(py_nil(), &[v_channel_env.clone()], &py_nil());
		if py_truthy(&py_bool(!py_is(v_problem.clone(), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[v_problem.clone(), v_line.clone()], &py_nil()));
		}
		v_bot = py_get_attr(py_get_attr(v_self.clone(), "program"), "bot");
		if py_truthy(&{ let tmp17 = py_bool(py_is(v_bot.clone(), py_nil())); if py_truthy(&tmp17) { tmp17 } else { py_bool(!py_in(v_channel_env.clone(), py_get_attr(v_bot.clone(), "env_allow"))) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp19 = String::new();
tmp19.push_str("only_in_channel_env の環境変数 ");
py_push_str_of(&mut tmp19, &v_channel_env.clone());
tmp19.push_str(" はbot 宣言の env allow にありません。bot 宣言へ env { allow \"");
py_push_str_of(&mut tmp19, &v_channel_env.clone());
tmp19.push_str("\" } のように許可してください。");
py_string(tmp19)
}, v_line.clone()], &py_nil()));
		}
	}
	v_seconds = py_get_attr(v_target.clone(), "cooldown_seconds");
	if py_truthy(&py_bool(!py_is(v_seconds.clone(), py_nil()))) {
		if py_truthy(&py_unary_op(0, py_bool({ let tmp20 = py_int(1); let tmp21 = v_seconds.clone(); let tmp22 = py_bin_op(2, py_int(7), py_int(86400)); py_compare(tmp20.clone(), tmp21.clone()) <= 0 && py_compare(tmp21.clone(), tmp22.clone()) <= 0 }))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("cooldown は1秒〜7日にしてください。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in(py_get_attr(v_target.clone(), "cooldown_scope"), G_COMMANDS_COOLDOWN_SCOPES.with(|c| c.borrow().clone())))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("cooldown の per は user、guild、channel、global のどれかです。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, py_bool({ let tmp23 = py_int(1); let tmp24 = py_get_attr(v_target.clone(), "cooldown_rate"); let tmp25 = py_int(100); py_compare(tmp23.clone(), tmp24.clone()) <= 0 && py_compare(tmp24.clone(), tmp25.clone()) <= 0 }))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("cooldown の rate は1〜100にしてください。"), v_line.clone()], &py_nil()));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_localizations(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_target: PyValue = py_pos(pos, kw, 0, "target", py_missing());
	let mut v_name_is_command: PyValue = py_kw(kw, "name_is_command", py_bool(false));
	let mut v_name_allows_space: PyValue = py_kw(kw, "name_allows_space", py_bool(false));
	let mut v_line: PyValue = py_nil();
	let mut v_locale: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	v_line = py_get_attr(v_target.clone(), "line");
	for tmp1 in py_iter_of(&py_items(py_get_attr(v_target.clone(), "name_localizations"))) {
		let tmp2 = py_unpack(tmp1, 2);
		v_locale = tmp2[0].clone();
		v_text = tmp2[1].clone();
		if py_truthy(&py_bool(!py_in(v_locale.clone(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp4 = String::new();
tmp4.push_str("知らないロケール ");
py_push_str_of(&mut tmp4, &v_locale.clone());
tmp4.push_str(" です。");
py_string(tmp4)
}, fn_errors_suggestion_suffix(py_nil(), &[v_locale.clone(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("例: ja、en-US、zh-CN")), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp5 = py_unary_op(0, py_strip(v_text.clone(), py_nil(), 0)); if py_truthy(&tmp5) { tmp5 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(32)) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("name_localization は1〜32文字にしてください。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp6 = v_name_is_command.clone(); if !py_truthy(&tmp6) { tmp6 } else { py_unary_op(0, v_name_allows_space.clone()) } }) {
			if py_truthy(&py_builtin("any", &[{
let tmp2 = v_text.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_ch = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_ch.set(tmp3);
	tmp1_out.push(py_str_pred(v_ch.get(), 3));
}
py_list_of(tmp1_out)
}], &py_nil())) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("コマンド名の多言語化に空白は使えません。"), v_line.clone()], &py_nil()));
			}
			if py_truthy(&py_bool(!py_eq(v_text.clone(), py_lower(v_text.clone())))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("コマンド名の多言語化は小文字にしてください。"), v_line.clone()], &py_nil()));
			}
		}
		let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[v_text.clone(), v_line.clone()], &py_nil());
	}
	for tmp7 in py_iter_of(&py_items(py_get_attr(v_target.clone(), "description_localizations"))) {
		let tmp8 = py_unpack(tmp7, 2);
		v_locale = tmp8[0].clone();
		v_text = tmp8[1].clone();
		if py_truthy(&py_bool(!py_in(v_locale.clone(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp10 = String::new();
tmp10.push_str("知らないロケール ");
py_push_str_of(&mut tmp10, &v_locale.clone());
tmp10.push_str(" です。");
py_string(tmp10)
}, fn_errors_suggestion_suffix(py_nil(), &[v_locale.clone(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("例: ja、en-US、zh-CN")), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp11 = py_unary_op(0, py_strip(v_text.clone(), py_nil(), 0)); if py_truthy(&tmp11) { tmp11 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(100)) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("description_localization は1〜100文字にしてください。"), v_line.clone()], &py_nil()));
		}
		let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[v_text.clone(), v_line.clone()], &py_nil());
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_command(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_command: PyValue = py_pos(pos, kw, 0, "command", py_missing());
	let mut v_bot: PyValue = py_nil();
	let mut v_context_kind: PyValue = py_nil();
	let mut v_contexts: PyValue = py_nil();
	let mut v_option: PyValue = py_nil();
	let mut v_prefix: PyValue = py_nil();
	let mut v_reserved_names: PyValue = py_nil();
	let mut v_scope: PyValue = py_nil();
	let mut v_seen_optional: PyValue = py_nil();
	let mut v_seen_options: PyValue = py_nil();
	v_bot = py_get_attr(py_get_attr(v_self.clone(), "program"), "bot");
	if !py_truthy(&py_bool(!py_is(v_bot.clone(), py_nil()))) {
		py_throw(py_exc("AssertionError", vec![py_str_lit("")]));
	}
	if py_truthy(&py_bool(py_in_strs(py_get_attr(v_command.clone(), "kind"), &["context_user", "context_message"]))) {
		if py_truthy(&{ let tmp1 = py_unary_op(0, py_strip(py_get_attr(v_command.clone(), "name"), py_nil(), 0)); if py_truthy(&tmp1) { tmp1 } else { py_bool(py_compare(py_len(py_get_attr(v_command.clone(), "name")), py_int(32)) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("context_menu の名前は1〜32文字にしてください。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp2 = py_get_attr(v_command.clone(), "description"); if py_truthy(&tmp2) { tmp2 } else { py_get_attr(v_command.clone(), "options") } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("context_menu には description と option を書けません。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
		}
	} else {
		if py_truthy(&py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("prefix")))) {
			if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_command.clone(), "description")), py_int(100)) > 0)) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("description は100文字以内にしてください。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			v_prefix = { let tmp3 = py_get_attr(v_command.clone(), "prefix"); if py_truthy(&tmp3) { tmp3 } else { py_get_attr(v_bot.clone(), "prefix") } };
			if py_truthy(&py_unary_op(0, v_prefix.clone())) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix_command には接頭辞が必要です。bot 宣言に prefix \"!\" を書くか、prefix_command の中に prefix \"!\" を書いてください。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			let _ = fn_checker_Checker__check_prefix_text(v_self.clone(), &[v_prefix.clone(), py_get_attr(v_command.clone(), "line")], &py_nil());
			if py_truthy(&py_bool(!py_is(py_get_attr(v_command.clone(), "installs"), py_nil()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix_command には installs を書けません（メッセージで受け取るため）。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			if py_truthy(&py_get_attr(v_command.clone(), "guild_ids")) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix_command には guilds を書けません。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			if py_truthy(&{ let tmp4 = py_bool(!py_is(py_get_attr(v_command.clone(), "contexts"), py_nil())); if !py_truthy(&tmp4) { tmp4 } else { py_builtin("any", &[{
let tmp2 = py_get_attr(v_command.clone(), "contexts");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_c = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_c.set(tmp3);
	tmp1_out.push(py_bool(!py_in_strs(v_c.get(), &["guild", "bot_dm"])));
}
py_list_of(tmp1_out)
}], &py_nil()) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix_command の contexts は guild と bot_dm だけです。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(!py_in(py_str_lit("message_content"), py_get_attr(v_bot.clone(), "intents")))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix_command には bot 宣言の intents に message_content が必要です。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			v_contexts = { let tmp5 = py_get_attr(v_command.clone(), "contexts"); if py_truthy(&tmp5) { tmp5 } else { { if py_truthy(&py_get_attr(v_command.clone(), "guild_only")) { py_list_of(vec![py_str_lit("guild")]) } else { py_list_of(vec![py_str_lit("guild"), py_str_lit("bot_dm")]) } } } };
			if py_truthy(&{ let tmp6 = py_bool(py_in(py_str_lit("guild"), v_contexts.clone())); if !py_truthy(&tmp6) { tmp6 } else { py_bool(!py_in(py_str_lit("guild_messages"), py_get_attr(v_bot.clone(), "intents"))) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix_command には bot 宣言の intents に guild_messages が必要です。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			if py_truthy(&{ let tmp7 = py_bool(py_in(py_str_lit("bot_dm"), v_contexts.clone())); if !py_truthy(&tmp7) { tmp7 } else { py_bool(!py_in(py_str_lit("direct_messages"), py_get_attr(v_bot.clone(), "intents"))) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("DMで使う prefix_command には bot 宣言の intents に direct_messages が必要です。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			if py_truthy(&{ let tmp8 = py_get_attr(v_command.clone(), "name_localizations"); if py_truthy(&tmp8) { tmp8 } else { py_get_attr(v_command.clone(), "description_localizations") } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix_command には多言語化を書けません（別名 aliases を使ってください）。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
		} else {
			if py_truthy(&py_unary_op(0, py_strip(py_get_attr(v_command.clone(), "description"), py_nil(), 0))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp10 = String::new();
tmp10.push_str("コマンド ");
py_push_str_of(&mut tmp10, &py_get_attr(v_command.clone(), "qualified_name"));
tmp10.push_str(" には description が必要です。");
py_string(tmp10)
}, py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_command.clone(), "description")), py_int(100)) > 0)) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("コマンドの description は100文字以内にしてください。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
			}
		}
	}
	let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[py_get_attr(v_command.clone(), "description"), py_get_attr(v_command.clone(), "line")], &py_nil());
	let _ = fn_checker_Checker__check_declared_permissions(v_self.clone(), &[v_command.clone()], &py_nil());
	let _ = fn_checker_Checker__check_command_settings(v_self.clone(), &[v_command.clone()], &py_nil());
	let _ = fn_checker_Checker__check_localizations(v_self.clone(), &[v_command.clone()], &py_kw_pairs(&[("name_is_command", py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("slash")))), ("name_allows_space", py_bool(!py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("slash"))))]));
	if py_truthy(&{ let tmp11 = py_get_attr(v_command.clone(), "permissions"); if !py_truthy(&tmp11) { tmp11 } else { { let tmp12 = py_bool(!py_is(py_get_attr(v_command.clone(), "contexts"), py_nil())); if !py_truthy(&tmp12) { tmp12 } else { py_bool(!py_eq(py_get_attr(v_command.clone(), "contexts"), py_list_of(vec![py_str_lit("guild")]))) } } } }) {
		let _ = py_append(py_get_attr(v_self.clone(), "warnings"), {
let mut tmp13 = String::new();
tmp13.push_str("コマンド ");
py_push_str_of(&mut tmp13, &py_get_attr(v_command.clone(), "qualified_name"));
tmp13.push_str(" の permission はサーバー内だけの制限です。DMなどでは実行できません。");
py_string(tmp13)
});
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_command.clone(), "options")), py_int(25)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("オプションは25件までです。"), py_get_attr(v_command.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("prefix")))) {
		v_scope = py_builtin("dict", &[py_index(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()), py_str_lit("prefix_command"))], &py_nil());
		v_context_kind = py_str_lit("prefix_command");
	} else {
		v_scope = py_builtin("dict", &[py_index(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()), py_str_lit("command"))], &py_nil());
		v_context_kind = py_str_lit("command");
		if py_truthy(&py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("context_user")))) {
			let _ = py_set_index(v_scope.clone(), py_str_lit("target"), py_str_lit("user"));
		} else {
			if py_truthy(&py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("context_message")))) {
				let _ = py_set_index(v_scope.clone(), py_str_lit("target"), py_str_lit("message"));
				let _ = py_set_index(v_scope.clone(), py_str_lit("message"), py_str_lit("message"));
			}
		}
	}
	v_seen_options = py_builtin("set", &[], &py_nil());
	v_seen_optional = py_bool(false);
	for tmp14 in py_iter_of(&py_get_attr(v_command.clone(), "options")) {
		v_option = tmp14;
		if py_truthy(&py_bool(py_in(py_get_attr(v_option.clone(), "name"), v_seen_options.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp16 = String::new();
tmp16.push_str("オプション ");
py_push_str_of(&mut tmp16, &py_get_attr(v_option.clone(), "name"));
tmp16.push_str(" が重なっています。");
py_string(tmp16)
}, py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		let _ = py_add(v_seen_options.clone(), py_get_attr(v_option.clone(), "name"));
		v_reserved_names = py_set_of(vec![py_str_lit("interaction"), py_str_lit("author"), py_str_lit("bot"), py_str_lit("voice")]);
		if py_truthy(&py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("prefix")))) {
			let _ = py_add(v_reserved_names.clone(), py_str_lit("message"));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_option.clone(), "name"), v_reserved_names.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp18 = String::new();
tmp18.push_str("オプション名 ");
py_push_str_of(&mut tmp18, &py_get_attr(v_option.clone(), "name"));
tmp18.push_str(" は文脈変数と重なっています。");
py_string(tmp18)
}, py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in(py_get_attr(v_option.clone(), "type_name"), G_CHECKER_OPTION_TYPES.with(|c| c.borrow().clone())))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp20 = String::new();
tmp20.push_str("知らないオプション型 ");
py_push_str_of(&mut tmp20, &py_get_attr(v_option.clone(), "type_name"));
tmp20.push_str(" です。");
py_string(tmp20)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_option.clone(), "type_name"), G_CHECKER_OPTION_TYPES.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("使えるのは string、number、integer、boolean、member、channel、text_channel、voice_channel、role、user、mentionable、attachment です。")), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, py_strip(py_get_attr(v_option.clone(), "description"), py_nil(), 0))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp22 = String::new();
tmp22.push_str("オプション ");
py_push_str_of(&mut tmp22, &py_get_attr(v_option.clone(), "name"));
tmp22.push_str(" には description が必要です。");
py_string(tmp22)
}, py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_option.clone(), "description")), py_int(100)) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("オプションの description は100文字以内にしてください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp23 = py_get_attr(v_option.clone(), "required"); if !py_truthy(&tmp23) { tmp23 } else { { let tmp24 = v_seen_optional.clone(); if !py_truthy(&tmp24) { tmp24 } else { py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("prefix"))) } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix_command では required のオプションは、任意のオプションより前に書いてください（位置で受け取るため）。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, py_get_attr(v_option.clone(), "required"))) {
			v_seen_optional = py_bool(true);
		}
		if py_truthy(&{ let tmp25 = py_get_attr(v_option.clone(), "required"); if !py_truthy(&tmp25) { tmp25 } else { py_get_attr(v_option.clone(), "has_default") } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("required のオプションには default を書けません。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		let _ = fn_checker_Checker__check_option(v_self.clone(), &[v_command.clone(), v_option.clone()], &py_nil());
		if py_truthy(&py_get_attr(v_option.clone(), "has_default")) {
			let _ = fn_checker_Checker__check_default(v_self.clone(), &[v_option.clone()], &py_nil());
		}
		let _ = py_set_index(v_scope.clone(), py_get_attr(v_option.clone(), "name"), py_index(G_CHECKER_OPTION_TYPE_MAP.with(|c| c.borrow().clone()), py_get_attr(v_option.clone(), "type_name")));
	}
	let _ = fn_checker_Checker__inject_store_scope(v_self.clone(), &[v_scope.clone()], &py_nil());
	let _ = fn_checker_Checker__check_declared_body(v_self.clone(), &[v_command.clone(), py_get_attr(v_command.clone(), "body"), v_scope.clone(), v_context_kind.clone(), py_get_attr(v_command.clone(), "guild_guaranteed")], &py_nil());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_option(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_command: PyValue = py_pos(pos, kw, 0, "command", py_missing());
	let mut v_option: PyValue = py_pos(pos, kw, 1, "option", py_missing());
	let mut v_bound: PyValue = py_nil();
	let mut v_choice: PyValue = py_nil();
	let mut v_decl: PyValue = py_nil();
	let mut v_ext: PyValue = py_nil();
	let mut v_locale: PyValue = py_nil();
	let mut v_ok: PyValue = py_nil();
	let mut v_seen_ext: PyValue = py_nil();
	let mut v_seen_names: PyValue = py_nil();
	let mut v_seen_values: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	let _ = fn_checker_Checker__check_localizations(v_self.clone(), &[v_option.clone()], &py_kw_pairs(&[("name_is_command", py_bool(true))]));
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("prefix"))); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_get_attr(v_option.clone(), "name_localizations"); if py_truthy(&tmp2) { tmp2 } else { py_get_attr(v_option.clone(), "description_localizations") } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("prefix_command のオプションには多言語化を書けません。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp4 = { let tmp3 = py_bool(!py_is(py_get_attr(v_option.clone(), "minimum"), py_nil())); if py_truthy(&tmp3) { tmp3 } else { py_bool(!py_is(py_get_attr(v_option.clone(), "maximum"), py_nil())) } }; if !py_truthy(&tmp4) { tmp4 } else { py_bool(!py_in_strs(py_get_attr(v_option.clone(), "type_name"), &["number", "integer"])) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min と max は number 型か integer 型のオプションだけに書けます。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_option.clone(), "type_name"), py_str_lit("integer")))) {
		for tmp5 in py_iter_of(&py_tuple_of(vec![py_get_attr(v_option.clone(), "minimum"), py_get_attr(v_option.clone(), "maximum")])) {
			v_bound = tmp5;
			if py_truthy(&{ let tmp6 = py_bool(!py_is(v_bound.clone(), py_nil())); if !py_truthy(&tmp6) { tmp6 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[v_bound.clone()], &py_nil()))) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("integer 型の min と max は整数にしてください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
			}
		}
	}
	if py_truthy(&{ let tmp7 = py_bool(!py_is(py_get_attr(v_option.clone(), "minimum"), py_nil())); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_bool(!py_is(py_get_attr(v_option.clone(), "maximum"), py_nil())); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_compare(py_get_attr(v_option.clone(), "minimum"), py_get_attr(v_option.clone(), "maximum")) > 0) } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min が max より大きくなっています。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp9 = py_bool(!py_is(py_get_attr(v_option.clone(), "min_length"), py_nil())); if py_truthy(&tmp9) { tmp9 } else { py_bool(!py_is(py_get_attr(v_option.clone(), "max_length"), py_nil())) } }) {
		if py_truthy(&py_bool(!py_eq(py_get_attr(v_option.clone(), "type_name"), py_str_lit("string")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_length と max_length は string 型のオプションだけに書けます。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		for tmp10 in py_iter_of(&py_tuple_of(vec![py_get_attr(v_option.clone(), "min_length"), py_get_attr(v_option.clone(), "max_length")])) {
			v_value = tmp10;
			if py_truthy(&{ let tmp11 = py_bool(!py_is(v_value.clone(), py_nil())); if !py_truthy(&tmp11) { tmp11 } else { py_unary_op(0, py_bool({ let tmp12 = py_int(0); let tmp13 = v_value.clone(); let tmp14 = py_int(6000); py_compare(tmp12.clone(), tmp13.clone()) <= 0 && py_compare(tmp13.clone(), tmp14.clone()) <= 0 })) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_length と max_length は0〜6000です。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
			}
		}
		if py_truthy(&{ let tmp15 = py_bool(!py_is(py_get_attr(v_option.clone(), "max_length"), py_nil())); if !py_truthy(&tmp15) { tmp15 } else { py_bool(py_compare(py_get_attr(v_option.clone(), "max_length"), py_int(1)) < 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("max_length は1以上にしてください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp16 = py_bool(!py_is(py_get_attr(v_option.clone(), "min_length"), py_nil())); if !py_truthy(&tmp16) { tmp16 } else { { let tmp17 = py_bool(!py_is(py_get_attr(v_option.clone(), "max_length"), py_nil())); if !py_truthy(&tmp17) { tmp17 } else { py_bool(py_compare(py_get_attr(v_option.clone(), "min_length"), py_get_attr(v_option.clone(), "max_length")) > 0) } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_length が max_length より大きくなっています。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_get_attr(v_option.clone(), "choices")) {
		if py_truthy(&py_bool(!py_in_strs(py_get_attr(v_option.clone(), "type_name"), &["string", "number", "integer"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choices は string 型、number 型、integer 型のオプションだけに書けます。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_option.clone(), "choices")), py_int(25)) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choices は25件までです。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		v_seen_names = py_builtin("set", &[], &py_nil());
		v_seen_values = py_builtin("set", &[], &py_nil());
		for tmp18 in py_iter_of(&py_get_attr(v_option.clone(), "choices")) {
			v_choice = tmp18;
			if py_truthy(&{ let tmp19 = py_unary_op(0, py_strip(py_get_attr(v_choice.clone(), "name"), py_nil(), 0)); if py_truthy(&tmp19) { tmp19 } else { py_bool(py_compare(py_len(py_get_attr(v_choice.clone(), "name")), py_int(100)) > 0) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choice の表示名は1〜100文字にしてください。"), py_get_attr(v_choice.clone(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(py_in(py_get_attr(v_choice.clone(), "name"), v_seen_names.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choice の表示名が重なっています。"), py_get_attr(v_choice.clone(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen_names.clone(), py_get_attr(v_choice.clone(), "name"));
			v_value = py_get_attr(v_choice.clone(), "value");
			if py_truthy(&py_bool(py_eq(py_get_attr(v_option.clone(), "type_name"), py_str_lit("string")))) {
				v_ok = py_bool(py_is_instance_named(v_value.clone(), &["str"]));
			} else {
				if py_truthy(&py_bool(py_eq(py_get_attr(v_option.clone(), "type_name"), py_str_lit("integer")))) {
					v_ok = { let tmp20 = py_bool(py_is_instance_named(v_value.clone(), &["int"])); if !py_truthy(&tmp20) { tmp20 } else { py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["bool"]))) } };
				} else {
					v_ok = { let tmp21 = py_bool(py_is_instance_named(v_value.clone(), &["int", "float"])); if !py_truthy(&tmp21) { tmp21 } else { py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["bool"]))) } };
				}
			}
			if py_truthy(&py_unary_op(0, v_ok.clone())) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choice の値がオプションの型と合っていません。"), py_get_attr(v_choice.clone(), "line")], &py_nil()));
			}
			if py_truthy(&{ let tmp22 = py_bool(py_is_instance_named(v_value.clone(), &["str"])); if !py_truthy(&tmp22) { tmp22 } else { py_bool(py_compare(py_len(v_value.clone()), py_int(100)) > 0) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choice の文字列は100文字以内にしてください。"), py_get_attr(v_choice.clone(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(py_in(v_value.clone(), v_seen_values.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choice の値が重なっています。"), py_get_attr(v_choice.clone(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen_values.clone(), v_value.clone());
			if py_truthy(&py_bool(py_eq(py_get_attr(v_option.clone(), "type_name"), py_str_lit("string")))) {
				if py_truthy(&{ let tmp23 = py_bool(!py_is(py_get_attr(v_option.clone(), "min_length"), py_nil())); if !py_truthy(&tmp23) { tmp23 } else { py_bool(py_compare(py_len(py_to_str_value(v_value.clone())), py_get_attr(v_option.clone(), "min_length")) < 0) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choice の値が min_length より短いです。"), py_get_attr(v_choice.clone(), "line")], &py_nil()));
				}
				if py_truthy(&{ let tmp24 = py_bool(!py_is(py_get_attr(v_option.clone(), "max_length"), py_nil())); if !py_truthy(&tmp24) { tmp24 } else { py_bool(py_compare(py_len(py_to_str_value(v_value.clone())), py_get_attr(v_option.clone(), "max_length")) > 0) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choice の値が max_length を超えています。"), py_get_attr(v_choice.clone(), "line")], &py_nil()));
				}
			}
			if py_truthy(&py_bool(py_in_strs(py_get_attr(v_option.clone(), "type_name"), &["number", "integer"]))) {
				if py_truthy(&{ let tmp25 = py_bool(!py_is(py_get_attr(v_option.clone(), "minimum"), py_nil())); if !py_truthy(&tmp25) { tmp25 } else { py_bool(py_compare(py_builtin("float", &[v_value.clone()], &py_nil()), py_get_attr(v_option.clone(), "minimum")) < 0) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choice の値が min より小さいです。"), py_get_attr(v_choice.clone(), "line")], &py_nil()));
				}
				if py_truthy(&{ let tmp26 = py_bool(!py_is(py_get_attr(v_option.clone(), "maximum"), py_nil())); if !py_truthy(&tmp26) { tmp26 } else { py_bool(py_compare(py_builtin("float", &[v_value.clone()], &py_nil()), py_get_attr(v_option.clone(), "maximum")) > 0) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choice の値が max を超えています。"), py_get_attr(v_choice.clone(), "line")], &py_nil()));
				}
			}
			for tmp27 in py_iter_of(&py_items(py_get_attr(v_choice.clone(), "name_localizations"))) {
				let tmp28 = py_unpack(tmp27, 2);
				v_locale = tmp28[0].clone();
				v_text = tmp28[1].clone();
				if py_truthy(&py_bool(!py_in(v_locale.clone(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())))) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, {
let mut tmp30 = String::new();
tmp30.push_str("知らないロケール ");
py_push_str_of(&mut tmp30, &v_locale.clone());
tmp30.push_str(" です。");
py_string(tmp30)
}, fn_errors_suggestion_suffix(py_nil(), &[v_locale.clone(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())], &py_nil())), py_get_attr(v_choice.clone(), "line")], &py_nil()));
				}
				if py_truthy(&{ let tmp31 = py_unary_op(0, py_strip(v_text.clone(), py_nil(), 0)); if py_truthy(&tmp31) { tmp31 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(100)) > 0) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choice の name_localization は1〜100文字にしてください。"), py_get_attr(v_choice.clone(), "line")], &py_nil()));
				}
			}
		}
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_option.clone(), "autocomplete"), py_nil()))) {
		if py_truthy(&py_bool(!py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("slash")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("autocomplete はスラッシュコマンドだけに書けます。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in_strs(py_get_attr(v_option.clone(), "type_name"), &["string", "number", "integer"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("autocomplete は string 型、number 型、integer 型のオプションだけに書けます。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_get_attr(v_option.clone(), "choices")) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("choices と autocomplete は一緒に書けません。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		v_decl = py_dict_get(py_get_attr(v_self.clone(), "function_decls"), py_get_attr(v_option.clone(), "autocomplete"), py_nil());
		if py_truthy(&py_bool(py_is(v_decl.clone(), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp33 = String::new();
tmp33.push_str("autocomplete の関数 ");
py_push_str_of(&mut tmp33, &py_get_attr(v_option.clone(), "autocomplete"));
tmp33.push_str(" がありません。");
py_string(tmp33)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_option.clone(), "autocomplete"), py_get_attr(v_self.clone(), "function_decls")], &py_nil())), py_str_lit("fn で宣言してください。")), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_eq(py_len(py_get_attr(v_decl.clone(), "params")), py_int(1)))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("autocomplete の関数は引数を1つだけ受け取ります（入力中の文字列）。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp34 = py_get_attr(v_decl.clone(), "permissions"); if py_truthy(&tmp34) { tmp34 } else { { let tmp35 = py_get_attr(v_decl.clone(), "bot_permissions"); if py_truthy(&tmp35) { tmp35 } else { py_get_attr(v_decl.clone(), "bot_owner_only") } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("autocomplete の関数に permission、bot_permission、bot_owner_only は書けません。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&{ let tmp36 = py_bool(!py_is(py_get_attr(v_option.clone(), "max_size"), py_nil())); if py_truthy(&tmp36) { tmp36 } else { py_get_attr(v_option.clone(), "extensions") } }) {
		if py_truthy(&py_bool(!py_eq(py_get_attr(v_option.clone(), "type_name"), py_str_lit("attachment")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("max_size と extensions は attachment 型のオプションだけに書けます。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp37 = py_bool(!py_is(py_get_attr(v_option.clone(), "max_size"), py_nil())); if !py_truthy(&tmp37) { tmp37 } else { py_unary_op(0, py_bool({ let tmp38 = py_int(1); let tmp39 = py_get_attr(v_option.clone(), "max_size"); let tmp40 = py_bin_op(2, py_bin_op(2, py_int(500), py_int(1024)), py_int(1024)); py_compare(tmp38.clone(), tmp39.clone()) <= 0 && py_compare(tmp39.clone(), tmp40.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("max_size は1〜524288000バイトにしてください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		v_seen_ext = py_builtin("set", &[], &py_nil());
		for tmp41 in py_iter_of(&py_get_attr(v_option.clone(), "extensions")) {
			v_ext = tmp41;
			if py_truthy(&py_unary_op(0, py_call(py_module_attr_lit("re", "fullmatch"), &[py_str_lit("[a-z0-9]{1,10}"), v_ext.clone()], &py_nil()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("extensions は小文字の英数字で書いてください（例: extensions png, jpg）。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(py_in(v_ext.clone(), v_seen_ext.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("extensions が重なっています。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen_ext.clone(), v_ext.clone());
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_default(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_option: PyValue = py_pos(pos, kw, 0, "option", py_missing());
	let mut v_ok: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_value = py_get_attr(v_option.clone(), "default");
	v_ok = py_index(py_dict_of(vec![py_str_lit("string"), py_bool(py_is_instance_named(v_value.clone(), &["str"])), py_str_lit("number"), { let tmp1 = py_bool(py_is_instance_named(v_value.clone(), &["int", "float"])); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["bool"]))) } }, py_str_lit("integer"), { let tmp2 = py_bool(py_is_instance_named(v_value.clone(), &["int"])); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["bool"]))) } }, py_str_lit("boolean"), py_bool(py_is_instance_named(v_value.clone(), &["bool"])), py_str_lit("member"), py_bool(false), py_str_lit("channel"), py_bool(false), py_str_lit("text_channel"), py_bool(false), py_str_lit("voice_channel"), py_bool(false), py_str_lit("role"), py_bool(false), py_str_lit("user"), py_bool(false), py_str_lit("mentionable"), py_bool(false), py_str_lit("attachment"), py_bool(false)]), py_get_attr(v_option.clone(), "type_name"));
	if py_truthy(&py_unary_op(0, v_ok.clone())) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp4 = String::new();
tmp4.push_str("オプション ");
py_push_str_of(&mut tmp4, &py_get_attr(v_option.clone(), "name"));
tmp4.push_str(" の default が型と合っていません。");
py_string(tmp4)
}, py_get_attr(v_option.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_is_instance_named(v_value.clone(), &["str"]))) {
		let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[v_value.clone(), py_get_attr(v_option.clone(), "line")], &py_nil());
		if py_truthy(&{ let tmp5 = py_bool(!py_is(py_get_attr(v_option.clone(), "min_length"), py_nil())); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_compare(py_len(v_value.clone()), py_get_attr(v_option.clone(), "min_length")) < 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("default が min_length より短いです。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp6 = py_bool(!py_is(py_get_attr(v_option.clone(), "max_length"), py_nil())); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_compare(py_len(v_value.clone()), py_get_attr(v_option.clone(), "max_length")) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("default が max_length を超えています。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_bool(py_in_strs(py_get_attr(v_option.clone(), "type_name"), &["number", "integer"]))) {
		if py_truthy(&{ let tmp7 = py_bool(!py_is(py_get_attr(v_option.clone(), "minimum"), py_nil())); if !py_truthy(&tmp7) { tmp7 } else { py_bool(py_compare(v_value.clone(), py_get_attr(v_option.clone(), "minimum")) < 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("default が min より小さくなっています。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp8 = py_bool(!py_is(py_get_attr(v_option.clone(), "maximum"), py_nil())); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_compare(v_value.clone(), py_get_attr(v_option.clone(), "maximum")) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("default が max より大きくなっています。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&{ let tmp9 = py_get_attr(v_option.clone(), "choices"); if !py_truthy(&tmp9) { tmp9 } else { py_bool(!py_in(v_value.clone(), {
let tmp2 = py_get_attr(v_option.clone(), "choices");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_choice = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_choice.set(tmp3);
	tmp1_out.push(py_get_attr(v_choice.get(), "value"));
}
py_set_of(tmp1_out)
})) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("default は choices の中から選んでください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_declared_permissions(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_pos(pos, kw, 0, "decl", py_missing());
	let mut v_overlap: PyValue = py_nil();
	let _ = fn_checker_Checker__check_permissions(v_self.clone(), &[py_get_attr(v_decl.clone(), "permissions"), py_get_attr(v_decl.clone(), "line"), py_str_lit("permission")], &py_nil());
	let _ = fn_checker_Checker__check_permissions(v_self.clone(), &[py_get_attr(v_decl.clone(), "bot_permissions"), py_get_attr(v_decl.clone(), "line"), py_str_lit("bot_permission")], &py_nil());
	v_overlap = py_bin_op(7, py_builtin("set", &[py_get_attr(v_decl.clone(), "permissions")], &py_nil()), py_builtin("set", &[py_get_attr(v_decl.clone(), "bot_permissions")], &py_nil()));
	if py_truthy(&v_overlap.clone()) {
		let _ = py_append(py_get_attr(v_self.clone(), "warnings"), py_bin_op(0, py_bin_op(0, py_str_lit("権限 "), py_join(py_str_lit("、"), py_builtin("sorted", &[v_overlap.clone()], &py_nil()))), py_str_lit(" は permission と bot_permission の両方に書かれています。permission はBot側の確認も含むため、bot_permission 側は不要です。")));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_permissions(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_permissions: PyValue = py_pos(pos, kw, 0, "permissions", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	let mut v_kind: PyValue = py_pos(pos, kw, 2, "kind", py_str_lit("permission"));
	let mut v_permission: PyValue = py_nil();
	let mut v_seen: PyValue = py_nil();
	v_seen = py_builtin("set", &[], &py_nil());
	for tmp1 in py_iter_of(&v_permissions.clone()) {
		v_permission = tmp1;
		if py_truthy(&py_bool(!py_in(v_permission.clone(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, py_bin_op(0, py_bin_op(0, {
let mut tmp3 = String::new();
tmp3.push_str("知らない権限 ");
py_push_str_of(&mut tmp3, &v_permission.clone());
tmp3.push_str(" です。");
py_string(tmp3)
}, fn_errors_suggestion_suffix(py_nil(), &[v_permission.clone(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("使えるのは ")), py_join(py_str_lit("、"), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone()))), py_str_lit(" です。")), v_line.clone()], &py_nil()));
		}
		if py_truthy(&py_bool(py_in(v_permission.clone(), v_seen.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp5 = String::new();
tmp5.push_str("権限 ");
py_push_str_of(&mut tmp5, &v_permission.clone());
tmp5.push_str(" が重なっています。");
py_string(tmp5)
}, v_line.clone()], &py_nil()));
		}
		let _ = py_add(v_seen.clone(), v_permission.clone());
	}
	if py_truthy(&{ let tmp6 = py_bool(py_in(py_str_lit("administrator"), v_seen.clone())); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_compare(py_len(v_seen.clone()), py_int(1)) > 0) } }) {
		let _ = py_append(py_get_attr(v_self.clone(), "warnings"), py_str_lit("administrator はすべての権限を含むため、他の権限宣言は不要です。"));
	} else {
		if py_truthy(&py_bool(py_in(py_str_lit("administrator"), v_seen.clone()))) {
			let _ = py_append(py_get_attr(v_self.clone(), "warnings"), {
let mut tmp7 = String::new();
py_push_str_of(&mut tmp7, &v_kind.clone());
tmp7.push_str(" administrator は強すぎる権限です。必要な権限だけを宣言してください。");
py_string(tmp7)
});
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__require_permission(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_action: PyValue = py_pos(pos, kw, 0, "action", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 1, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 2, "guild_only", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 3, "context", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 4, "line", py_missing());
	let mut v_required: PyValue = py_nil();
	v_required = py_dict_get(G_CHECKER_ACTION_PERMISSIONS.with(|c| c.borrow().clone()), v_action.clone(), py_nil());
	if py_truthy(&py_bool(py_is(v_required.clone(), py_nil()))) {
		return py_nil();
	}
	if py_truthy(&{ let tmp1 = py_bool(!py_in(v_required.clone(), v_permissions.clone())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str_lit("administrator"), v_permissions.clone())) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_action.clone());
tmp3.push_str(" には permission ");
py_push_str_of(&mut tmp3, &v_required.clone());
tmp3.push_str("（");
py_push_str_of(&mut tmp3, &py_index(G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone()), v_required.clone()));
tmp3.push_str("）か bot_permission ");
py_push_str_of(&mut tmp3, &v_required.clone());
tmp3.push_str(" の宣言が必要です。");
py_string(tmp3)
}, v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp4 = py_bool(!py_in(v_context.clone(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp4) { tmp4 } else { py_unary_op(0, v_guild_only.clone()) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp6 = String::new();
py_push_str_of(&mut tmp6, &v_action.clone());
tmp6.push_str(" はサーバー内だけの操作です。guild_only を宣言してください。");
py_string(tmp6)
}, v_line.clone()], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__require_voice_intent(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_line: PyValue = py_pos(pos, kw, 0, "line", py_missing());
	let mut v_what: PyValue = py_pos(pos, kw, 1, "what", py_missing());
	if py_truthy(&{ let tmp1 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str_lit("guild_voice_states"), py_get_attr(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), "intents"))) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_what.clone());
tmp3.push_str(" には bot 宣言の intents に guild_voice_states が必要です。");
py_string(tmp3)
}, v_line.clone()], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_body(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_body: PyValue = py_pos(pos, kw, 0, "body", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_nil()));
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_bool(false));
	let mut v_block: PyValue = py_pos(pos, kw, 5, "block", py_bool(false));
	let mut v_inner: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_stmt: PyValue = py_nil();
	let mut v_type_name: PyValue = py_nil();
	if py_truthy(&py_unary_op(0, v_block.clone())) {
		for tmp1 in py_iter_of(&v_body.clone()) {
			v_stmt = tmp1;
			let _ = fn_checker_Checker__check_statement(v_self.clone(), &[v_stmt.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		}
		return py_nil();
	}
	v_inner = py_builtin("dict", &[v_scope.clone()], &py_nil());
	for tmp2 in py_iter_of(&v_body.clone()) {
		v_stmt = tmp2;
		let _ = fn_checker_Checker__check_statement(v_self.clone(), &[v_stmt.clone(), v_inner.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	}
	for tmp3 in py_iter_of(&py_items(v_inner.clone())) {
		let tmp4 = py_unpack(tmp3, 2);
		v_name = tmp4[0].clone();
		v_type_name = tmp4[1].clone();
		if py_truthy(&py_bool(!py_in(v_name.clone(), v_scope.clone()))) {
			let _ = py_set_index(v_scope.clone(), v_name.clone(), v_type_name.clone());
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_statement(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let v_stmt = PyCell::new(py_pos(pos, kw, 0, "stmt", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_nil())));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_bool(false)));
	let mut v__value: PyValue = py_nil();
	let mut v_arg: PyValue = py_nil();
	let mut v_at_type: PyValue = py_nil();
	let mut v_base_type: PyValue = py_nil();
	let mut v_channel_type: PyValue = py_nil();
	let mut v_cond_type: PyValue = py_nil();
	let mut v_decl: PyValue = py_nil();
	let mut v_defaults_type: PyValue = py_nil();
	let mut v_delay_type: PyValue = py_nil();
	let mut v_filename: PyValue = py_nil();
	let mut v_iterable_type: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_known: PyValue = py_nil();
	let mut v_literal: PyValue = py_nil();
	let mut v_modal: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let v_previous = PyCell::new(py_nil());
	let v_previous_value = PyCell::new(py_nil());
	let mut v_target_type: PyValue = py_nil();
	let mut v_value_type: PyValue = py_nil();
	let mut v_var_name: PyValue = py_nil();
	let mut v_where: PyValue = py_nil();
	v_filename = py_get_attr_or(v_stmt.get(), "filename", || py_nil());
	if py_truthy(&v_filename.clone()) {
		let _ = py_set_attr(v_self.get(), "_current_filename", v_filename.clone());
	}
	if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Let"]))) {
		if py_truthy(&py_starts_with(py_dict_get(v_scope.get(), py_get_attr(v_stmt.get(), "name"), py_str_lit("")), py_str_lit("store_"))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp2 = String::new();
tmp2.push_str("変数名に ");
py_push_str_of(&mut tmp2, &py_get_attr(v_stmt.get(), "name"));
tmp2.push_str(" は使えません（store の保存領域です）。");
py_string(tmp2)
}, py_get_attr(v_stmt.get(), "line")], &py_nil()));
		}
		let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "name"), fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil()));
	} else {
		if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Assign"]))) {
			let _ = fn_checker_Checker__check_assign(v_self.get(), &[v_stmt.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
		} else {
			if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Reset"]))) {
				let _ = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
				v_base_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(py_get_attr(v_stmt.get(), "target"), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
				if py_truthy(&py_unary_op(0, py_starts_with(v_base_type.clone(), py_str_lit("store_")))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("reset できるのは store の項目だけです。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
				}
			} else {
				if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["If"]))) {
					v_cond_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "condition"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
					if py_truthy(&py_bool(!py_in_strs(v_cond_type.clone(), &["boolean", "unknown"]))) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("if の条件は真偽値にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
					}
					let _ = fn_checker_Checker__check_body(v_self.get(), &[py_get_attr(v_stmt.get(), "then_body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_pairs(&[("block", py_bool(true))]));
					let _ = fn_checker_Checker__check_body(v_self.get(), &[py_get_attr(v_stmt.get(), "else_body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_pairs(&[("block", py_bool(true))]));
				} else {
					if py_truthy(&{ let tmp3 = py_bool(py_eq(v_context.get(), py_str_lit("disconnect"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_is_instance_named(v_stmt.get(), &["Reply", "Followup", "Send", "Update", "Defer", "ShowModal", "Typing", "EditMessage", "PurgeMessages"])) } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("on disconnect の中では送信できません。接続が切れているため、log と store への記録だけにしてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
					} else {
						if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Reply", "Followup"]))) {
							v_name = { if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Reply"]))) { py_str_lit("reply") } else { py_str_lit("followup") } };
							if py_truthy(&py_bool(py_eq(v_name.clone(), py_str_lit("followup")))) {
								if py_truthy(&py_bool(!py_in_strs(v_context.get(), &["command", "button", "select", "modal", "function"]))) {
									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("followup は command、on button、on select、on modal の中だけで使えます。defer の後で追加送信するときに使ってください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
								}
							} else {
								if py_truthy(&py_bool(!py_in_strs(v_context.get(), &["message", "command", "prefix_command", "button", "select", "modal", "message_edit", "reaction_add", "reaction_remove", "function"]))) {
									v_where = { if py_truthy(&py_starts_with(v_context.get(), py_str_lit("schedule"))) { py_str_lit("schedule の中") } else { {
let mut tmp4 = String::new();
tmp4.push_str("on ");
py_push_str_of(&mut tmp4, &v_context.get());
tmp4.push_str(" の中");
py_string(tmp4)
} } };
									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp6 = String::new();
py_push_str_of(&mut tmp6, &v_where.clone());
tmp6.push_str("では reply を使えません。send でチャンネルへ送ってください。");
py_string(tmp6)
}, py_get_attr(v_stmt.get(), "line")], &py_nil()));
								}
							}
							if py_truthy(&{ let tmp7 = py_get_attr(v_stmt.get(), "ephemeral"); if !py_truthy(&tmp7) { tmp7 } else { py_bool(!py_in_strs(v_context.get(), &["command", "button", "select", "modal", "function"])) } }) {
								return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp9 = String::new();
py_push_str_of(&mut tmp9, &v_name.clone());
tmp9.push_str(" ephemeral は command、button、select、modal の中だけで使えます。");
py_string(tmp9)
}, py_get_attr(v_stmt.get(), "line")], &py_nil()));
							}
							let _ = fn_checker_Checker__check_send_options(v_self.get(), &[py_get_attr(v_stmt.get(), "options"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_pairs(&[("allow_reference", { let tmp10 = py_bool(py_eq(v_name.clone(), py_str_lit("reply"))); if !py_truthy(&tmp10) { tmp10 } else { py_bool(py_in_strs(v_context.get(), &["message", "prefix_command", "message_edit", "reaction_add", "reaction_remove", "function"])) } })]));
							if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "payload"), py_nil()))) {
								if py_truthy(&py_get_attr(v_stmt.get(), "options")) {
									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("ブロック形式では allow_mentions などをブロックの中へ書いてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
								}
								let _ = fn_checker_Checker__check_payload(v_self.get(), &[py_get_attr(v_stmt.get(), "payload"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_pairs(&[("ephemeral", py_get_attr(v_stmt.get(), "ephemeral")), ("allow_reference", py_bool(py_in_strs(v_context.get(), &["message", "prefix_command", "message_edit", "reaction_add", "reaction_remove", "function"])))]));
							} else {
								let _ = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
							}
						} else {
							if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Defer"]))) {
								if py_truthy(&py_bool(!py_in_strs(v_context.get(), &["command", "button", "select", "modal", "function"]))) {
									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("defer は command、on button、on select、on modal の中だけで使えます。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
								}
							} else {
								if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["EditMessage"]))) {
									v_target_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
									if py_truthy(&py_bool(!py_in_strs(v_target_type.clone(), &["message", "unknown"]))) {
										return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("edit_message の最初にはメッセージが必要です。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
									}
									let _ = fn_checker_Checker__check_send_options(v_self.get(), &[py_get_attr(v_stmt.get(), "options"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_pairs(&[("allow_reference", py_bool(false)), ("allow_sticker", py_bool(false)), ("allow_silent", py_bool(false))]));
									if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "payload"), py_nil()))) {
										if py_truthy(&py_get_attr(v_stmt.get(), "options")) {
											return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("ブロック形式では allow_mentions などをブロックの中へ書いてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
										}
										let _ = fn_checker_Checker__check_payload(v_self.get(), &[py_get_attr(v_stmt.get(), "payload"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_pairs(&[("allow_poll", py_bool(false)), ("allow_reference", py_bool(false)), ("allow_sticker", py_bool(false)), ("allow_clear", py_bool(true)), ("allow_silent", py_bool(false))]));
									} else {
										let _ = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
									}
								} else {
									if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Typing"]))) {
										if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "channel"), py_nil()))) {
											v_channel_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "channel"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
											if py_truthy(&py_bool(!py_in_strs(v_channel_type.clone(), &["channel", "unknown"]))) {
												return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("typing の後ろにはチャンネルが必要です。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
											}
										} else {
											if py_truthy(&py_bool(!py_in(py_str_lit("channel"), v_scope.get()))) {
												return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("この場所では typing にチャンネルが必要です（例: typing channel）。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
											}
										}
									} else {
										if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["PurgeMessages"]))) {
											let _ = fn_checker_Checker__check_purge(v_self.get(), &[py_get_attr(v_stmt.get(), "channel"), py_get_attr(v_stmt.get(), "options"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_nil());
										} else {
											if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Send"]))) {
												v_channel_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "channel"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
												if py_truthy(&py_bool(!py_in_strs(v_channel_type.clone(), &["channel", "unknown"]))) {
													return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("send の最初にはチャンネルが必要です。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
												}
												let _ = fn_checker_Checker__check_send_options(v_self.get(), &[py_get_attr(v_stmt.get(), "options"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_pairs(&[("allow_reference", py_bool(true))]));
												if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "payload"), py_nil()))) {
													if py_truthy(&py_get_attr(v_stmt.get(), "options")) {
														return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("ブロック形式では allow_mentions などをブロックの中へ書いてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
													}
													let _ = fn_checker_Checker__check_payload(v_self.get(), &[py_get_attr(v_stmt.get(), "payload"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
												} else {
													let _ = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
												}
											} else {
												if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Update"]))) {
													if py_truthy(&py_bool(!py_in_strs(v_context.get(), &["button", "select", "function"]))) {
														return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("update は on button と on select の中だけで使えます。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
													}
													let _ = fn_checker_Checker__check_send_options(v_self.get(), &[py_get_attr(v_stmt.get(), "options"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_pairs(&[("allow_reference", py_bool(false)), ("allow_sticker", py_bool(false)), ("allow_silent", py_bool(false))]));
													if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "payload"), py_nil()))) {
														if py_truthy(&py_get_attr(v_stmt.get(), "options")) {
															return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("ブロック形式では allow_mentions などをブロックの中へ書いてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
														}
														let _ = fn_checker_Checker__check_payload(v_self.get(), &[py_get_attr(v_stmt.get(), "payload"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_pairs(&[("allow_poll", py_bool(false)), ("allow_reference", py_bool(false)), ("allow_sticker", py_bool(false)), ("allow_clear", py_bool(true)), ("allow_silent", py_bool(false))]));
													} else {
														let _ = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
													}
												} else {
													if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["ShowModal"]))) {
														if py_truthy(&py_bool(!py_in_strs(v_context.get(), &["command", "button", "select", "function"]))) {
															return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("show_modal は command、on button、on select の中だけで使えます。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
														}
														if py_truthy(&py_bool(!py_in(py_get_attr(v_stmt.get(), "modal_id"), py_get_attr(v_self.get(), "modal_ids")))) {
															return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, {
let mut tmp12 = String::new();
tmp12.push_str("モーダル ");
py_push_str_of(&mut tmp12, &py_get_attr(v_stmt.get(), "modal_id"));
tmp12.push_str(" が宣言されていません。");
py_string(tmp12)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_stmt.get(), "modal_id"), py_get_attr(v_self.get(), "modal_ids")], &py_nil())), py_get_attr(v_stmt.get(), "line")], &py_nil()));
														}
														if py_truthy(&py_unary_op(0, py_builtin("any", &[{
let tmp2 = py_get_attr(py_get_attr(v_self.get(), "program"), "handlers");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_h = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_h.set(tmp3);
	tmp1_out.push({ let tmp4 = py_bool(py_eq(py_get_attr(v_h.get(), "event"), py_str_lit("modal"))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(py_get_attr(v_h.get(), "target_id"), py_get_attr(v_stmt.get(), "modal_id"))) } });
}
py_list_of(tmp1_out)
}], &py_nil()))) {
															return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp14 = String::new();
tmp14.push_str("on modal ");
py_push_str_of(&mut tmp14, &py_get_attr(v_stmt.get(), "modal_id"));
tmp14.push_str(" が必要です。");
py_string(tmp14)
}, py_get_attr(v_stmt.get(), "line")], &py_nil()));
														}
														if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "defaults"), py_nil()))) {
															v_defaults_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "defaults"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
															if py_truthy(&py_bool(!py_in_strs(v_defaults_type.clone(), &["record", "unknown"]))) {
																return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("show_modal の with の後ろにはレコードが必要です（例: show_modal feedback with {name: member.display_name}）。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
															}
															if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_stmt.get(), "defaults"), &["RecordLiteral"]))) {
																v_modal = py_builtin("next", &[{
let tmp2 = py_get_attr(py_get_attr(v_self.get(), "program"), "modals");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_m = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_m.set(tmp3);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_m.get(), "id"), py_get_attr(v_stmt.get(), "modal_id")))) { continue; }
	tmp1_out.push(v_m.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_nil());
																v_known = { if py_truthy(&v_modal.clone()) { {
let tmp2 = py_get_attr(v_modal.clone(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_set_of(tmp1_out)
} } else { py_builtin("set", &[], &py_nil()) } };
																for tmp15 in py_iter_of(&py_get_attr(py_get_attr(v_stmt.get(), "defaults"), "items")) {
																	let tmp16 = py_unpack(tmp15, 2);
																	v_key = tmp16[0].clone();
																	v__value = tmp16[1].clone();
																	if py_truthy(&py_bool(!py_in(v_key.clone(), v_known.clone()))) {
																		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, py_bin_op(0, py_bin_op(0, {
let mut tmp18 = String::new();
tmp18.push_str("モーダル ");
py_push_str_of(&mut tmp18, &py_get_attr(v_stmt.get(), "modal_id"));
tmp18.push_str(" にフィールド ");
py_push_str_of(&mut tmp18, &v_key.clone());
tmp18.push_str(" がありません。");
py_string(tmp18)
}, fn_errors_suggestion_suffix(py_nil(), &[v_key.clone(), v_known.clone()], &py_nil())), py_str_lit("使えるのは ")), py_join(py_str_lit("、"), py_builtin("sorted", &[v_known.clone()], &py_nil()))), py_str_lit(" です。")), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																	}
																}
															}
														}
													} else {
														if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["DisableComponents"]))) {
															if py_truthy(&py_bool(!py_in_strs(v_context.get(), &["button", "select", "function"]))) {
																return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("disable buttons は on button と on select の中だけで使えます。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
															}
														} else {
															if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["ActionStmt"]))) {
																let _ = fn_checker_Checker__check_action(v_self.get(), &[v_stmt.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
															} else {
																if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Return"]))) {
																	if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "value"), py_nil()))) {
																		let _ = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
																	}
																} else {
																	if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Break", "Continue"]))) {
																		if py_truthy(&py_bool(py_eq(py_get_attr(v_self.get(), "_loop_depth"), py_int(0)))) {
																			v_name = { if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Break"]))) { py_str_lit("break") } else { py_str_lit("continue") } };
																			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp20 = String::new();
py_push_str_of(&mut tmp20, &v_name.clone());
tmp20.push_str(" は for / while の中だけで使えます。");
py_string(tmp20)
}, py_get_attr(v_stmt.get(), "line")], &py_nil()));
																		}
																	} else {
																		if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["For"]))) {
																			v_iterable_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "iterable"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
																			if py_truthy(&py_bool(!py_in_strs(v_iterable_type.clone(), &["list", "string", "record", "unknown"]))) {
																				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("for で回せるのはリスト・文字列・辞書です。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																			}
																			if py_truthy(&{ let tmp21 = py_get_attr(v_stmt.get(), "value_name"); if !py_truthy(&tmp21) { tmp21 } else { py_bool(!py_in_strs(v_iterable_type.clone(), &["record", "list", "unknown"])) } }) {
																				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("for key, value で回せるのは辞書か、key と value を持つレコードのリストです。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																			}
																			for tmp22 in py_iter_of(&py_tuple_of(vec![py_get_attr(v_stmt.get(), "name"), py_get_attr(v_stmt.get(), "value_name")])) {
																				v_var_name = tmp22;
																				if py_truthy(&{ let tmp23 = v_var_name.clone(); if !py_truthy(&tmp23) { tmp23 } else { { let tmp24 = py_bool(py_in(v_var_name.clone(), v_scope.get())); if !py_truthy(&tmp24) { tmp24 } else { py_starts_with(py_index(v_scope.get(), v_var_name.clone()), py_str_lit("store_")) } } } }) {
																					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp26 = String::new();
tmp26.push_str("繰り返しの変数に ");
py_push_str_of(&mut tmp26, &v_var_name.clone());
tmp26.push_str(" は使えません。");
py_string(tmp26)
}, py_get_attr(v_stmt.get(), "line")], &py_nil()));
																				}
																			}
																			if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "value_name"), py_get_attr(v_stmt.get(), "name")))) {
																				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("for の変数名が重なっています。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																			}
																			v_previous.set(py_dict_get(v_scope.get(), py_get_attr(v_stmt.get(), "name"), py_nil()));
																			v_previous_value.set({ if py_truthy(&py_get_attr(v_stmt.get(), "value_name")) { py_dict_get(v_scope.get(), py_get_attr(v_stmt.get(), "value_name"), py_nil()) } else { py_nil() } });
																			let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "name"), { if py_truthy(&py_bool(py_eq(v_iterable_type.clone(), py_str_lit("record")))) { py_str_lit("string") } else { py_str_lit("unknown") } });
																			if py_truthy(&py_get_attr(v_stmt.get(), "value_name")) {
																				let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "value_name"), py_str_lit("unknown"));
																			}
																			let tmp27 = v_self.get();
																			let _ = py_set_attr(tmp27.clone(), "_loop_depth", py_aug_op(0, py_get_attr(tmp27, "_loop_depth"), py_int(1)));
																			let tmp28_v_context = v_context.clone();
																			let tmp29_v_guild_only = v_guild_only.clone();
																			let tmp30_v_permissions = v_permissions.clone();
																			let tmp31_v_scope = v_scope.clone();
																			let tmp32_v_self = v_self.clone();
																			let tmp33_v_stmt = v_stmt.clone();
																			let tmp34_v_previous = v_previous.clone();
																			let tmp35_v_previous_value = v_previous_value.clone();
																			let tmp36_v_scope = v_scope.clone();
																			let tmp37_v_self = v_self.clone();
																			let tmp38_v_stmt = v_stmt.clone();
																			let (tmp40, tmp41) = py_try(
																				move || -> (String, PyValue) {
	let v_context = tmp28_v_context;
	let v_guild_only = tmp29_v_guild_only;
	let v_permissions = tmp30_v_permissions;
	let v_scope = tmp31_v_scope;
	let v_self = tmp32_v_self;
	let v_stmt = tmp33_v_stmt;
	let _ = fn_checker_Checker__check_body(v_self.get(), &[py_get_attr(v_stmt.get(), "body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_pairs(&[("block", py_bool(true))]));
	("".to_string(), py_nil())
},
																				vec![],
																				Some(Rc::new(move || {
	let v_previous = tmp34_v_previous.clone();
	let v_previous_value = tmp35_v_previous_value.clone();
	let v_scope = tmp36_v_scope.clone();
	let v_self = tmp37_v_self.clone();
	let v_stmt = tmp38_v_stmt.clone();
	let _ = (move || -> (String, PyValue) {
	let tmp39 = v_self.get();
	let _ = py_set_attr(tmp39.clone(), "_loop_depth", py_aug_op(1, py_get_attr(tmp39, "_loop_depth"), py_int(1)));
	if py_truthy(&py_bool(py_is(v_previous.get(), py_nil()))) {
		let _ = py_pop(v_scope.get(), 2, py_get_attr(v_stmt.get(), "name"), py_nil());
	} else {
		let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "name"), v_previous.get());
	}
	if py_truthy(&py_get_attr(v_stmt.get(), "value_name")) {
		if py_truthy(&py_bool(py_is(v_previous_value.get(), py_nil()))) {
			let _ = py_pop(v_scope.get(), 2, py_get_attr(v_stmt.get(), "value_name"), py_nil());
		} else {
			let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "value_name"), v_previous_value.get());
		}
	}
	("".to_string(), py_nil())
}
	)();
})));
																			if tmp40 == "return" { return tmp41; }
																			let _ = tmp41;
																		} else {
																			if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["While"]))) {
																				v_cond_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "condition"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
																				if py_truthy(&py_bool(!py_in_strs(v_cond_type.clone(), &["boolean", "unknown"]))) {
																					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("while の条件は真偽値にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																				}
																				let tmp42 = v_self.get();
																				let _ = py_set_attr(tmp42.clone(), "_loop_depth", py_aug_op(0, py_get_attr(tmp42, "_loop_depth"), py_int(1)));
																				let tmp43_v_context = v_context.clone();
																				let tmp44_v_guild_only = v_guild_only.clone();
																				let tmp45_v_permissions = v_permissions.clone();
																				let tmp46_v_scope = v_scope.clone();
																				let tmp47_v_self = v_self.clone();
																				let tmp48_v_stmt = v_stmt.clone();
																				let tmp49_v_self = v_self.clone();
																				let (tmp51, tmp52) = py_try(
																					move || -> (String, PyValue) {
	let v_context = tmp43_v_context;
	let v_guild_only = tmp44_v_guild_only;
	let v_permissions = tmp45_v_permissions;
	let v_scope = tmp46_v_scope;
	let v_self = tmp47_v_self;
	let v_stmt = tmp48_v_stmt;
	let _ = fn_checker_Checker__check_body(v_self.get(), &[py_get_attr(v_stmt.get(), "body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_pairs(&[("block", py_bool(true))]));
	("".to_string(), py_nil())
},
																					vec![],
																					Some(Rc::new(move || {
	let v_self = tmp49_v_self.clone();
	let _ = (move || -> (String, PyValue) {
	let tmp50 = v_self.get();
	let _ = py_set_attr(tmp50.clone(), "_loop_depth", py_aug_op(1, py_get_attr(tmp50, "_loop_depth"), py_int(1)));
	("".to_string(), py_nil())
}
	)();
})));
																				if tmp51 == "return" { return tmp52; }
																				let _ = tmp52;
																			} else {
																				if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Try"]))) {
																					let _ = fn_checker_Checker__check_body(v_self.get(), &[py_get_attr(v_stmt.get(), "body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_pairs(&[("block", py_bool(true))]));
																					if py_truthy(&py_get_attr(v_stmt.get(), "has_catch")) {
																						v_previous.set({ if py_truthy(&py_get_attr(v_stmt.get(), "catch_name")) { py_dict_get(v_scope.get(), py_get_attr(v_stmt.get(), "catch_name"), py_nil()) } else { py_nil() } });
																						if py_truthy(&py_get_attr(v_stmt.get(), "catch_name")) {
																							let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "catch_name"), py_str_lit("record"));
																						}
																						let tmp53_v_context = v_context.clone();
																						let tmp54_v_guild_only = v_guild_only.clone();
																						let tmp55_v_permissions = v_permissions.clone();
																						let tmp56_v_scope = v_scope.clone();
																						let tmp57_v_self = v_self.clone();
																						let tmp58_v_stmt = v_stmt.clone();
																						let tmp59_v_previous = v_previous.clone();
																						let tmp60_v_scope = v_scope.clone();
																						let tmp61_v_stmt = v_stmt.clone();
																						let (tmp62, tmp63) = py_try(
																							move || -> (String, PyValue) {
	let v_context = tmp53_v_context;
	let v_guild_only = tmp54_v_guild_only;
	let v_permissions = tmp55_v_permissions;
	let v_scope = tmp56_v_scope;
	let v_self = tmp57_v_self;
	let v_stmt = tmp58_v_stmt;
	let _ = fn_checker_Checker__check_body(v_self.get(), &[py_get_attr(v_stmt.get(), "catch_body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_pairs(&[("block", py_bool(true))]));
	("".to_string(), py_nil())
},
																							vec![],
																							Some(Rc::new(move || {
	let v_previous = tmp59_v_previous.clone();
	let v_scope = tmp60_v_scope.clone();
	let v_stmt = tmp61_v_stmt.clone();
	let _ = (move || -> (String, PyValue) {
	if py_truthy(&py_get_attr(v_stmt.get(), "catch_name")) {
		if py_truthy(&py_bool(py_is(v_previous.get(), py_nil()))) {
			let _ = py_pop(v_scope.get(), 2, py_get_attr(v_stmt.get(), "catch_name"), py_nil());
		} else {
			let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "catch_name"), v_previous.get());
		}
	}
	("".to_string(), py_nil())
}
	)();
})));
																						if tmp62 == "return" { return tmp63; }
																						let _ = tmp63;
																					}
																					if py_truthy(&py_get_attr(v_stmt.get(), "finally_body")) {
																						let _ = fn_checker_Checker__check_body(v_self.get(), &[py_get_attr(v_stmt.get(), "finally_body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_pairs(&[("block", py_bool(true))]));
																					}
																				} else {
																					if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Throw"]))) {
																						v_value_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
																						if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["string", "record", "unknown"]))) {
																							return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("throw の後ろは文字列か、message を持つレコードにしてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																						}
																					} else {
																						if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Remind"]))) {
																							v_decl = py_dict_get(py_get_attr(v_self.get(), "reminder_decls"), py_get_attr(v_stmt.get(), "name"), py_nil());
																							if py_truthy(&py_bool(py_is(v_decl.clone(), py_nil()))) {
																								v_decl = py_builtin("next", &[{
let tmp2 = py_get_attr(py_get_attr(v_self.get(), "program"), "reminders");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_d = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_d.set(tmp3);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_d.get(), "name"), py_get_attr(v_stmt.get(), "name")))) { continue; }
	tmp1_out.push(v_d.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_nil());
																							}
																							if py_truthy(&py_bool(py_is(v_decl.clone(), py_nil()))) {
																								return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp66 = String::new();
tmp66.push_str("reminder ");
py_push_str_of(&mut tmp66, &py_get_attr(v_stmt.get(), "name"));
tmp66.push_str(" が宣言されていません。");
py_string(tmp66)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_stmt.get(), "name"), {
let tmp2 = py_get_attr(py_get_attr(v_self.get(), "program"), "reminders");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_d = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_d.set(tmp3);
	tmp1_out.push(py_get_attr(v_d.get(), "name"));
}
py_list_of(tmp1_out)
}], &py_nil())), {
let mut tmp67 = String::new();
tmp67.push_str("reminder ");
py_push_str_of(&mut tmp67, &py_get_attr(v_stmt.get(), "name"));
tmp67.push_str(" { ... } のように宣言してください。");
py_string(tmp67)
}), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																							}
																							if py_truthy(&py_bool(!py_eq(py_len(py_get_attr(v_stmt.get(), "args")), py_len(py_get_attr(v_decl.clone(), "params"))))) {
																								return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp69 = String::new();
tmp69.push_str("reminder ");
py_push_str_of(&mut tmp69, &py_get_attr(v_stmt.get(), "name"));
tmp69.push_str(" の引数は");
py_push_str_of(&mut tmp69, &py_len(py_get_attr(v_decl.clone(), "params")));
tmp69.push_str("個です。");
py_string(tmp69)
}, py_get_attr(v_stmt.get(), "line")], &py_nil()));
																							}
																							for tmp70 in py_iter_of(&py_get_attr(v_stmt.get(), "args")) {
																								v_arg = tmp70;
																								let _ = fn_checker_Checker__check_expr(v_self.get(), &[v_arg.clone(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
																							}
																							if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "at_text"), py_nil()))) {
																								v_at_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "at_text"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
																								if py_truthy(&py_bool(!py_in_strs(v_at_type.clone(), &["string", "number", "record", "unknown"]))) {
																									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("remind at の後ろは日時文字列にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																								}
																								if py_truthy(&{ let tmp71 = py_bool(py_is_instance_named(py_get_attr(v_stmt.get(), "at_text"), &["Literal"])); if !py_truthy(&tmp71) { tmp71 } else { py_bool(py_is_instance_named(py_get_attr(py_get_attr(v_stmt.get(), "at_text"), "value"), &["str"])) } }) {
																									let _ = fn_checker_Checker__check_datetime_text(v_self.get(), &[py_get_attr(py_get_attr(v_stmt.get(), "at_text"), "value"), py_get_attr(v_stmt.get(), "line"), py_str_lit("remind at")], &py_nil());
																								}
																							} else {
																								v_delay_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "delay_seconds"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
																								if py_truthy(&py_bool(!py_in_strs(v_delay_type.clone(), &["number", "unknown"]))) {
																									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("remind の遅延は数値にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																								}
																								v_literal = fn_checker__literal_number(py_nil(), &[py_get_attr(v_stmt.get(), "delay_seconds")], &py_nil());
																								if py_truthy(&{ let tmp72 = py_bool(!py_is(v_literal.clone(), py_nil())); if !py_truthy(&tmp72) { tmp72 } else { py_unary_op(0, py_bool({ let tmp73 = py_int(1); let tmp74 = v_literal.clone(); let tmp75 = py_bin_op(2, py_int(365), py_int(86400)); py_compare(tmp73.clone(), tmp74.clone()) <= 0 && py_compare(tmp74.clone(), tmp75.clone()) <= 0 })) } }) {
																									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("リマインダーの遅延は1秒〜365日にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																								}
																							}
																						} else {
																							if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["ExprStmt"]))) {
																								let _ = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
																							} else {
																								if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Log"]))) {
																									if py_truthy(&py_bool(py_is(py_call(py_func_closure("normalize_level", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_normalize_level(&py_str_of(pos[0].clone())) })), &[py_get_attr_or(v_stmt.get(), "level", || py_str_lit("info"))], &py_nil()), py_nil()))) {
																										return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("log のレベルは debug、info、warn、error のどれかです。"), py_get_attr(v_stmt.get(), "line")], &py_nil()));
																									}
																									let _ = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
																								} else {
																									if py_truthy(&py_bool(py_is_instance_named(v_stmt.get(), &["Stop"]))) {
																									} else {
																										return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("知らない文です。"), py_get_attr_or(v_stmt.get(), "line", || py_int(1))], &py_nil()));
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_assign(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_stmt: PyValue = py_pos(pos, kw, 0, "stmt", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_missing());
	let mut v_base_type: PyValue = py_nil();
	let mut v_expected: PyValue = py_nil();
	let mut v_index_type: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_value_type: PyValue = py_nil();
	v_value_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_stmt.clone(), "value"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_stmt.clone(), "target"), &["Var"]))) {
		v_name = py_get_attr(py_get_attr(v_stmt.clone(), "target"), "name");
		if py_truthy(&py_bool(!py_in(v_name.clone(), v_scope.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp2 = String::new();
tmp2.push_str("変数 ");
py_push_str_of(&mut tmp2, &v_name.clone());
tmp2.push_str(" がありません。");
py_string(tmp2)
}, fn_errors_suggestion_suffix(py_nil(), &[v_name.clone(), v_scope.clone()], &py_nil())), py_str_lit("最初は let で宣言してください。")), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
		v_expected = py_index(v_scope.clone(), v_name.clone());
		if py_truthy(&py_starts_with(v_expected.clone(), py_str_lit("store_"))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp4 = String::new();
py_push_str_of(&mut tmp4, &v_name.clone());
tmp4.push_str(" 自体には代入できません。項目へ代入してください（例: ");
py_push_str_of(&mut tmp4, &v_name.clone());
tmp4.push_str(".points = 1）。");
py_string(tmp4)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	} else {
		if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_stmt.clone(), "target"), &["Index"]))) {
			v_base_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(py_get_attr(v_stmt.clone(), "target"), "target"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			v_index_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(py_get_attr(v_stmt.clone(), "target"), "index"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			if py_truthy(&py_bool(py_eq(v_base_type.clone(), py_str_lit("record")))) {
				if py_truthy(&py_bool(!py_in_strs(v_index_type.clone(), &["string", "unknown"]))) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("辞書のキーは文字列にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
				}
			} else {
				if py_truthy(&py_bool(py_in_strs(v_base_type.clone(), &["list", "unknown"]))) {
					if py_truthy(&py_bool(!py_in_strs(v_index_type.clone(), &["number", "unknown"]))) {
						return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("添字は整数にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
					}
				} else {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("添字へ代入できるのは辞書とリストです。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
				}
			}
			v_expected = py_str_lit("unknown");
		} else {
			if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_stmt.clone(), "target"), &["Property"]))) {
				v_base_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(py_get_attr(v_stmt.clone(), "target"), "target"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
				if py_truthy(&py_bool(py_eq(v_base_type.clone(), py_str_lit("record")))) {
					v_expected = py_str_lit("unknown");
				} else {
					if py_truthy(&py_unary_op(0, py_starts_with(v_base_type.clone(), py_str_lit("store_")))) {
						return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("代入できるのは変数・store の項目・辞書・リストの要素だけです。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
					} else {
						v_expected = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_stmt.clone(), "target"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
					}
				}
			} else {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("代入できるのは変数・store の項目・辞書・リストの要素だけです。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
			}
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "op"), py_str_lit("-=")))) {
		if py_truthy(&{ let tmp5 = py_bool(!py_in_strs(v_expected.clone(), &["number", "unknown"])); if py_truthy(&tmp5) { tmp5 } else { py_bool(!py_in_strs(v_value_type.clone(), &["number", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("-= の両側は数値にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
		return py_nil();
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "op"), py_str_lit("+=")))) {
		if py_truthy(&py_bool(py_eq(v_expected.clone(), py_str_lit("record")))) {
			if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["record", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("+= で辞書へ足せるのは辞書です。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
			}
			return py_nil();
		}
		if py_truthy(&py_bool(py_eq(v_expected.clone(), py_str_lit("list")))) {
			if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["list", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("+= でリストへ足せるのはリストです。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
			}
			return py_nil();
		}
		if py_truthy(&py_bool(py_eq(v_expected.clone(), py_str_lit("string")))) {
			if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["string", "number", "boolean", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("+= で文字列へ足せるのは文字列・数値・真偽値です。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
			}
			return py_nil();
		}
		if py_truthy(&{ let tmp6 = py_bool(!py_in_strs(v_expected.clone(), &["number", "unknown"])); if py_truthy(&tmp6) { tmp6 } else { py_bool(!py_in_strs(v_value_type.clone(), &["number", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("+= の両側は数値か文字列にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
		return py_nil();
	}
	if py_truthy(&{ let tmp7 = py_bool(!py_eq(v_expected.clone(), py_str_lit("unknown"))); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_bool(!py_eq(v_value_type.clone(), py_str_lit("unknown"))); if !py_truthy(&tmp8) { tmp8 } else { py_bool(!py_eq(v_expected.clone(), v_value_type.clone())) } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp10 = String::new();
tmp10.push_str("代入先は");
py_push_str_of(&mut tmp10, &py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_expected.clone(), v_expected.clone()));
tmp10.push_str("ですが、");
py_push_str_of(&mut tmp10, &py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_value_type.clone(), v_value_type.clone()));
tmp10.push_str("を入れようとしています。");
py_string(tmp10)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_permission_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_expr: PyValue = py_pos(pos, kw, 0, "expr", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 5, "line", py_missing());
	let mut v_what: PyValue = py_pos(pos, kw, 6, "what", py_missing());
	let mut v_item: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_seen: PyValue = py_nil();
	let mut v_value_type: PyValue = py_nil();
	v_value_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["list", "unknown"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_what.clone());
tmp2.push_str(" は権限名の並びにしてください（例: permissions manage_messages, kick_members）。");
py_string(tmp2)
}, v_line.clone()], &py_nil()));
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["ListLiteral"]))) {
		v_seen = py_builtin("set", &[], &py_nil());
		for tmp3 in py_iter_of(&py_get_attr(v_expr.clone(), "items")) {
			v_item = tmp3;
			if py_truthy(&{ let tmp4 = py_unary_op(0, py_bool(py_is_instance_named(v_item.clone(), &["Literal"]))); if py_truthy(&tmp4) { tmp4 } else { py_unary_op(0, py_bool(py_is_instance_named(py_get_attr(v_item.clone(), "value"), &["str"]))) } }) {
				continue;
			}
			v_name = py_get_attr(v_item.clone(), "value");
			if py_truthy(&py_bool(!py_in(v_name.clone(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, py_bin_op(0, py_bin_op(0, {
let mut tmp6 = String::new();
tmp6.push_str("知らない権限 ");
py_push_str_of(&mut tmp6, &v_name.clone());
tmp6.push_str(" です。");
py_string(tmp6)
}, fn_errors_suggestion_suffix(py_nil(), &[v_name.clone(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("使えるのは ")), py_join(py_str_lit("、"), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone()))), py_str_lit(" です。")), v_line.clone()], &py_nil()));
			}
			if py_truthy(&py_bool(py_in(v_name.clone(), v_seen.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp8 = String::new();
tmp8.push_str("権限 ");
py_push_str_of(&mut tmp8, &v_name.clone());
tmp8.push_str(" が重なっています。");
py_string(tmp8)
}, v_line.clone()], &py_nil()));
			}
			let _ = py_add(v_seen.clone(), v_name.clone());
			if py_truthy(&{ let tmp9 = py_bool(py_eq(v_name.clone(), py_str_lit("administrator"))); if !py_truthy(&tmp9) { tmp9 } else { py_bool(!py_in(py_str_lit("administrator"), py_get_attr(v_self.clone(), "_actor_permissions"))) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("administrator 権限を与えるには permission administrator の宣言が必要です。強すぎるため、必要な権限だけにしてください。"), v_line.clone()], &py_nil()));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_leave_guild(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_stmt: PyValue = py_pos(pos, kw, 0, "stmt", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_missing());
	let mut v_actual: PyValue = py_nil();
	let mut v_bot: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_reason: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	v_bot = py_get_attr(py_get_attr(v_self.clone(), "program"), "bot");
	if py_truthy(&{ let tmp1 = py_bool(py_is(v_bot.clone(), py_nil())); if py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, py_get_attr(v_bot.clone(), "guild_leave")) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("leave_guild には bot 宣言の guild_leave enabled が必要です。誤退出を防ぐため、退出を使うBotだけ明示してください（既定は無効です）。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_in_strs(v_context.clone(), &["function", "reminder"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("leave_guild は関数や reminder の中には書けません。退出の判断をしたハンドラやコマンドへ、明示文として直接書いてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_in_strs(v_context.clone(), &["guild_leave", "disconnect", "reconnect", "ready", "schedule_global"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
tmp3.push_str("on ");
py_push_str_of(&mut tmp3, &v_context.clone());
tmp3.push_str(" の中では leave_guild は使えません。サーバーが決まっている場所へ書いてください。");
py_string(tmp3)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp4 = py_bool(!py_in(v_context.clone(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp4) { tmp4 } else { py_unary_op(0, v_guild_only.clone()) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("leave_guild はサーバー内だけの操作です。guild_only を宣言してください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(!py_eq(py_len(py_get_attr(v_stmt.clone(), "args")), py_int(1)))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("leave_guild の後ろには対象のサーバーが必要です（例: leave_guild guild reason \"許可サーバーではありません\"）。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
	}
	v_actual = fn_checker_Checker__check_expr(v_self.clone(), &[py_index(py_get_attr(v_stmt.clone(), "args"), py_int(0)), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	if py_truthy(&py_bool(!py_in_strs(v_actual.clone(), &["guild", "unknown"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("leave_guild の対象はサーバーにしてください（例: leave_guild guild reason \"理由\"）。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
	}
	for tmp5 in py_iter_of(&py_get_attr(v_stmt.clone(), "options")) {
		v_key = tmp5;
		if py_truthy(&py_bool(!py_eq(v_key.clone(), py_str_lit("reason")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp7 = String::new();
tmp7.push_str("leave_guild に ");
py_push_str_of(&mut tmp7, &v_key.clone());
tmp7.push_str(" は書けません。");
py_string(tmp7)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_bool(!py_in(py_str_lit("reason"), py_get_attr(v_stmt.clone(), "options")))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("leave_guild には reason が必要です（例: leave_guild guild reason \"許可サーバーではありません\"）。理由は記録に残ります。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
	}
	let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_index(py_get_attr(v_stmt.clone(), "options"), py_str_lit("reason")), v_scope.clone(), v_context.clone(), py_str_lit("reason"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	v_reason = py_index(py_get_attr(v_stmt.clone(), "options"), py_str_lit("reason"));
	if py_truthy(&py_bool(py_is_instance_named(v_reason.clone(), &["Literal"]))) {
		v_text = py_strip(py_to_str_value(py_get_attr(v_reason.clone(), "value")), py_nil(), 0);
		if py_truthy(&py_unary_op(0, py_bool({ let tmp8 = py_int(1); let tmp9 = py_len(v_text.clone()); let tmp10 = py_int(512); py_compare(tmp8.clone(), tmp9.clone()) <= 0 && py_compare(tmp9.clone(), tmp10.clone()) <= 0 }))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("leave_guild の reason は1〜512文字にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_action(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_stmt: PyValue = py_pos(pos, kw, 0, "stmt", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_missing());
	let mut v_activity: PyValue = py_nil();
	let mut v_actual: PyValue = py_nil();
	let mut v_allowed: PyValue = py_nil();
	let mut v_allowed_options: PyValue = py_nil();
	let mut v_arg_types: PyValue = py_nil();
	let mut v_category_type: PyValue = py_nil();
	let mut v_changed: PyValue = py_nil();
	let mut v_clear_key: PyValue = py_nil();
	let mut v_durations: PyValue = py_nil();
	let mut v_enum_values: PyValue = py_nil();
	let mut v_expected: PyValue = py_nil();
	let mut v_expr: PyValue = py_nil();
	let mut v_item: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_limit: PyValue = py_nil();
	let mut v_minutes: PyValue = py_nil();
	let mut v_notice: PyValue = py_nil();
	let mut v_status: PyValue = py_nil();
	let mut v_stmt_options: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	let mut v_text_type: PyValue = py_nil();
	let mut v_url: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	let mut v_value_type: PyValue = py_nil();
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("leave_guild")))) {
		let _ = fn_checker_Checker__check_leave_guild(v_self.clone(), &[v_stmt.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		return py_nil();
	}
	let _ = fn_checker_Checker__require_permission(v_self.clone(), &[py_get_attr(v_stmt.clone(), "kind"), v_permissions.clone(), v_guild_only.clone(), v_context.clone(), py_get_attr(v_stmt.clone(), "line")], &py_nil());
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("play_soundboard_sound")))) {
		if py_truthy(&{ let tmp1 = py_bool(!py_in(py_str_lit("speak"), v_permissions.clone())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str_lit("administrator"), v_permissions.clone())) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("play_soundboard_sound には permission speak（ボイスチャンネルでの発言）か bot_permission speak の宣言も必要です。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_bool(py_in_strs(py_get_attr(v_stmt.clone(), "kind"), &["mute_member", "unmute_member", "deafen_member", "undeafen_member", "move_member", "disconnect_member"]))) {
		let _ = fn_checker_Checker__require_voice_intent(v_self.clone(), &[py_get_attr(v_stmt.clone(), "line"), py_get_attr(v_stmt.clone(), "kind")], &py_nil());
	}
	if py_truthy(&{ let tmp2 = py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("join_voice"))); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_in(py_str_lit("listen"), py_get_attr(v_stmt.clone(), "options"))) } }) {
		if py_truthy(&py_unary_op(0, { let tmp3 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), py_nil())); if !py_truthy(&tmp3) { tmp3 } else { py_get_attr(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), "voice_recording") } })) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("join_voice listen には bot 宣言の voice_recording enabled が必要です。音声受信は明示opt-inのときだけ有効になります。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("start_recording")))) {
		if py_truthy(&py_unary_op(0, { let tmp4 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), py_nil())); if !py_truthy(&tmp4) { tmp4 } else { py_get_attr(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), "voice_recording") } })) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("start_recording には bot 宣言の voice_recording enabled が必要です。録音は既定で無効です。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in(py_str_lit("consent_notice"), py_get_attr(v_stmt.clone(), "options")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("start_recording には consent_notice が必要です（例: start_recording consent_notice \"録音を開始します\" max_seconds 60）。参加者への告知なしに録音はできません。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_bool(py_in(py_get_attr(v_stmt.clone(), "kind"), G_CHECKER_VOICE_ACTIONS.with(|c| c.borrow().clone())))) {
		let _ = fn_checker_Checker__require_voice_intent(v_self.clone(), &[py_get_attr(v_stmt.clone(), "line"), py_get_attr(v_stmt.clone(), "kind")], &py_nil());
		if py_truthy(&{ let tmp5 = py_bool(!py_in(v_context.clone(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp5) { tmp5 } else { py_unary_op(0, v_guild_only.clone()) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp7 = String::new();
py_push_str_of(&mut tmp7, &py_get_attr(v_stmt.clone(), "kind"));
tmp7.push_str(" はサーバー内だけの操作です。guild_only を宣言してください。");
py_string(tmp7)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("set_presence")))) {
		if py_truthy(&py_bool(py_eq(v_context.clone(), py_str_lit("disconnect")))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("on disconnect の中ではプレゼンスを変更できません。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
		v_status = { if py_truthy(&{ let tmp8 = py_get_attr(v_stmt.clone(), "args"); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_is_instance_named(py_index(py_get_attr(v_stmt.clone(), "args"), py_int(0)), &["Literal"])) } }) { py_get_attr(py_index(py_get_attr(v_stmt.clone(), "args"), py_int(0)), "value") } else { py_str_lit("") } };
		v_activity = { if py_truthy(&{ let tmp9 = py_bool(py_compare(py_len(py_get_attr(v_stmt.clone(), "args")), py_int(1)) > 0); if !py_truthy(&tmp9) { tmp9 } else { py_bool(py_is_instance_named(py_index(py_get_attr(v_stmt.clone(), "args"), py_int(1)), &["Literal"])) } }) { py_get_attr(py_index(py_get_attr(v_stmt.clone(), "args"), py_int(1)), "value") } else { py_str_lit("") } };
		v_text = py_str_lit("");
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_stmt.clone(), "args")), py_int(2)) > 0)) {
			v_text_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_index(py_get_attr(v_stmt.clone(), "args"), py_int(2)), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			if py_truthy(&py_bool(!py_in_strs(v_text_type.clone(), &["string", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("アクティビティの文章は文字列にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(py_is_instance_named(py_index(py_get_attr(v_stmt.clone(), "args"), py_int(2)), &["Literal"]))) {
				v_text = py_to_str_value(py_get_attr(py_index(py_get_attr(v_stmt.clone(), "args"), py_int(2)), "value"));
			}
		}
		v_url = py_str_lit("");
		if py_truthy(&py_bool(py_in(py_str_lit("url"), py_get_attr(v_stmt.clone(), "options")))) {
			let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_index(py_get_attr(v_stmt.clone(), "options"), py_str_lit("url")), v_scope.clone(), v_context.clone(), py_str_lit("url"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			if py_truthy(&py_bool(py_is_instance_named(py_index(py_get_attr(v_stmt.clone(), "options"), py_str_lit("url")), &["Literal"]))) {
				v_url = py_to_str_value(py_get_attr(py_index(py_get_attr(v_stmt.clone(), "options"), py_str_lit("url")), "value"));
			}
		}
		if py_truthy(&{ if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_stmt.clone(), "args")), py_int(2)) > 0)) { py_bool(py_is_instance_named(py_index(py_get_attr(v_stmt.clone(), "args"), py_int(2)), &["Literal"])) } else { py_bool(true) } }) {
			let _ = fn_checker_Checker__check_presence_values(v_self.clone(), &[py_to_str_value(v_status.clone()), py_to_str_value(v_activity.clone()), v_text.clone(), v_url.clone(), py_get_attr(v_stmt.clone(), "line")], &py_nil());
		} else {
			let _ = fn_checker_Checker__check_presence_values(v_self.clone(), &[py_to_str_value(v_status.clone()), py_to_str_value(v_activity.clone()), py_str_lit("x"), { let tmp11 = v_url.clone(); if py_truthy(&tmp11) { tmp11 } else { { if py_truthy(&py_bool(py_eq(v_activity.clone(), py_str_lit("streaming")))) { py_str_lit("https://example.com") } else { py_str_lit("") } } } }, py_get_attr(v_stmt.clone(), "line")], &py_nil());
		}
		return py_nil();
	}
	v_arg_types = py_index(py_dict_of(vec![py_str_lit("kick"), py_list_of(vec![py_str_lit("member")]), py_str_lit("ban"), py_list_of(vec![py_str_lit("member")]), py_str_lit("unban"), py_list_of(vec![py_str_lit("user")]), py_str_lit("timeout"), py_list_of(vec![py_str_lit("member")]), py_str_lit("remove_timeout"), py_list_of(vec![py_str_lit("member")]), py_str_lit("add_role"), py_list_of(vec![py_str_lit("member"), py_str_lit("role")]), py_str_lit("remove_role"), py_list_of(vec![py_str_lit("member"), py_str_lit("role")]), py_str_lit("delete_role"), py_list_of(vec![py_str_lit("role")]), py_str_lit("delete_channel"), py_list_of(vec![py_str_lit("channel")]), py_str_lit("rename_channel"), py_list_of(vec![py_str_lit("channel"), py_str_lit("string")]), py_str_lit("set_topic"), py_list_of(vec![py_str_lit("channel"), py_str_lit("string")]), py_str_lit("pin"), py_list_of(vec![py_str_lit("message")]), py_str_lit("unpin"), py_list_of(vec![py_str_lit("message")]), py_str_lit("delete_message"), py_list_of(vec![py_str_lit("message")]), py_str_lit("end_poll"), py_list_of(vec![py_str_lit("message")]), py_str_lit("add_reaction"), py_list_of(vec![py_str_lit("message"), py_str_lit("string")]), py_str_lit("remove_reaction"), py_list_of(vec![py_str_lit("message"), py_str_lit("string")]), py_str_lit("clear_reactions"), py_list_of(vec![py_str_lit("message")]), py_str_lit("send_dm"), py_list_of(vec![py_str_lit("member")]), py_str_lit("join_voice"), py_list_of(vec![py_str_lit("channel")]), py_str_lit("leave_voice"), py_list_of(vec![]), py_str_lit("play"), py_list_of(vec![py_str_lit("string")]), py_str_lit("speak"), py_list_of(vec![py_str_lit("string")]), py_str_lit("pause_playback"), py_list_of(vec![]), py_str_lit("resume_playback"), py_list_of(vec![]), py_str_lit("stop_playback"), py_list_of(vec![]), py_str_lit("set_nickname"), py_list_of(vec![py_str_lit("member"), py_str_lit("string")]), py_str_lit("edit_role"), py_list_of(vec![py_str_lit("role")]), py_str_lit("edit_channel"), py_list_of(vec![py_str_lit("channel")]), py_str_lit("set_channel_overwrite"), py_list_of(vec![py_str_lit("channel"), py_str_lit("role")]), py_str_lit("clear_channel_overwrite"), py_list_of(vec![py_str_lit("channel"), py_str_lit("role")]), py_str_lit("delete_invite"), py_list_of(vec![py_str_lit("invite")]), py_str_lit("delete_webhook"), py_list_of(vec![py_str_lit("webhook")]), py_str_lit("edit_webhook"), py_list_of(vec![py_str_lit("webhook")]), py_str_lit("send_webhook"), py_list_of(vec![py_str_lit("webhook")]), py_str_lit("join_thread"), py_list_of(vec![py_str_lit("thread")]), py_str_lit("leave_thread"), py_list_of(vec![py_str_lit("thread")]), py_str_lit("add_thread_member"), py_list_of(vec![py_str_lit("thread"), py_str_lit("member")]), py_str_lit("remove_thread_member"), py_list_of(vec![py_str_lit("thread"), py_str_lit("member")]), py_str_lit("archive_thread"), py_list_of(vec![py_str_lit("thread")]), py_str_lit("unarchive_thread"), py_list_of(vec![py_str_lit("thread")]), py_str_lit("lock_thread"), py_list_of(vec![py_str_lit("thread")]), py_str_lit("unlock_thread"), py_list_of(vec![py_str_lit("thread")]), py_str_lit("edit_thread"), py_list_of(vec![py_str_lit("thread")]), py_str_lit("delete_thread"), py_list_of(vec![py_str_lit("thread")]), py_str_lit("add_thread_tags"), py_list_of(vec![py_str_lit("thread"), py_str_lit("list")]), py_str_lit("remove_thread_tags"), py_list_of(vec![py_str_lit("thread"), py_str_lit("list")]), py_str_lit("set_thread_tags"), py_list_of(vec![py_str_lit("thread"), py_str_lit("list")]), py_str_lit("crosspost"), py_list_of(vec![py_str_lit("message")]), py_str_lit("edit_stage"), py_list_of(vec![py_str_lit("stage_instance")]), py_str_lit("end_stage"), py_list_of(vec![py_str_lit("stage_instance")]), py_str_lit("invite_speaker"), py_list_of(vec![py_str_lit("member")]), py_str_lit("move_to_audience"), py_list_of(vec![py_str_lit("member")]), py_str_lit("edit_scheduled_event"), py_list_of(vec![py_str_lit("scheduled_event")]), py_str_lit("delete_scheduled_event"), py_list_of(vec![py_str_lit("scheduled_event")]), py_str_lit("start_scheduled_event"), py_list_of(vec![py_str_lit("scheduled_event")]), py_str_lit("end_scheduled_event"), py_list_of(vec![py_str_lit("scheduled_event")]), py_str_lit("cancel_scheduled_event"), py_list_of(vec![py_str_lit("scheduled_event")]), py_str_lit("edit_automod_rule"), py_list_of(vec![py_str_lit("automod_rule")]), py_str_lit("delete_automod_rule"), py_list_of(vec![py_str_lit("automod_rule")]), py_str_lit("edit_guild"), py_list_of(vec![py_str_lit("guild")]), py_str_lit("edit_emoji"), py_list_of(vec![py_str_lit("emoji")]), py_str_lit("delete_emoji"), py_list_of(vec![py_str_lit("emoji")]), py_str_lit("edit_forum_tag"), py_list_of(vec![py_str_lit("forum_tag")]), py_str_lit("delete_forum_tag"), py_list_of(vec![py_str_lit("forum_tag")]), py_str_lit("edit_sticker"), py_list_of(vec![py_str_lit("sticker")]), py_str_lit("delete_sticker"), py_list_of(vec![py_str_lit("sticker")]), py_str_lit("edit_soundboard_sound"), py_list_of(vec![py_str_lit("soundboard_sound")]), py_str_lit("delete_soundboard_sound"), py_list_of(vec![py_str_lit("soundboard_sound")]), py_str_lit("play_soundboard_sound"), py_list_of(vec![py_str_lit("channel"), py_str_lit("soundboard_sound")]), py_str_lit("mute_member"), py_list_of(vec![py_str_lit("member")]), py_str_lit("unmute_member"), py_list_of(vec![py_str_lit("member")]), py_str_lit("deafen_member"), py_list_of(vec![py_str_lit("member")]), py_str_lit("undeafen_member"), py_list_of(vec![py_str_lit("member")]), py_str_lit("move_member"), py_list_of(vec![py_str_lit("member"), py_str_lit("channel")]), py_str_lit("disconnect_member"), py_list_of(vec![py_str_lit("member")]), py_str_lit("remove_user_reaction"), py_list_of(vec![py_str_lit("message"), py_str_lit("string"), py_str_lit("member")]), py_str_lit("clear_reaction"), py_list_of(vec![py_str_lit("message"), py_str_lit("string")]), py_str_lit("edit_channel_overwrite"), py_list_of(vec![py_str_lit("channel"), py_str_lit("role")]), py_str_lit("sync_channel_permissions"), py_list_of(vec![py_str_lit("channel")]), py_str_lit("lock_channel"), py_list_of(vec![py_str_lit("channel")]), py_str_lit("unlock_channel"), py_list_of(vec![py_str_lit("channel")]), py_str_lit("send_sticker"), py_list_of(vec![py_str_lit("channel"), py_str_lit("sticker")]), py_str_lit("start_recording"), py_list_of(vec![]), py_str_lit("stop_recording"), py_list_of(vec![]), py_str_lit("start_video"), py_list_of(vec![py_str_lit("string")]), py_str_lit("stop_video"), py_list_of(vec![])]), py_get_attr(v_stmt.clone(), "kind"));
	for tmp12 in py_iter_of(&py_builtin("zip", &[py_get_attr(v_stmt.clone(), "args"), v_arg_types.clone()], &py_nil())) {
		let tmp13 = py_unpack(tmp12, 2);
		v_expr = tmp13[0].clone();
		v_expected = tmp13[1].clone();
		v_actual = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		v_allowed = py_set_of(vec![v_expected.clone(), py_str_lit("unknown")]);
		if py_truthy(&py_bool(py_eq(v_expected.clone(), py_str_lit("user")))) {
			let _ = py_add(v_allowed.clone(), py_str_lit("member"));
		}
		if py_truthy(&{ let tmp14 = py_bool(py_eq(v_expected.clone(), py_str_lit("member"))); if !py_truthy(&tmp14) { tmp14 } else { py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("send_dm"))) } }) {
			let _ = py_add(v_allowed.clone(), py_str_lit("user"));
		}
		if py_truthy(&py_bool(py_eq(v_expected.clone(), py_str_lit("channel")))) {
			let _ = py_add(v_allowed.clone(), py_str_lit("thread"));
		}
		if py_truthy(&{ let tmp15 = py_bool(py_eq(v_expected.clone(), py_str_lit("role"))); if !py_truthy(&tmp15) { tmp15 } else { py_bool(py_in_strs(py_get_attr(v_stmt.clone(), "kind"), &["set_channel_overwrite", "clear_channel_overwrite", "edit_channel_overwrite"])) } }) {
			let _ = py_update(v_allowed.clone(), py_set_of(vec![py_str_lit("member"), py_str_lit("user"), py_str_lit("mentionable")]));
		}
		if py_truthy(&{ let tmp16 = py_bool(py_eq(v_expected.clone(), py_str_lit("string"))); if !py_truthy(&tmp16) { tmp16 } else { py_bool(py_in_strs(py_get_attr(v_stmt.clone(), "kind"), &["add_reaction", "remove_reaction", "clear_reaction", "remove_user_reaction"])) } }) {
			let _ = py_add(v_allowed.clone(), py_str_lit("emoji"));
		}
		if py_truthy(&py_bool(py_eq(v_expected.clone(), py_str_lit("sticker")))) {
			let _ = py_add(v_allowed.clone(), py_str_lit("string"));
		}
		if py_truthy(&{ let tmp17 = py_bool(py_eq(v_expected.clone(), py_str_lit("channel"))); if !py_truthy(&tmp17) { tmp17 } else { py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("move_member"))) } }) {
			let _ = py_add(v_allowed.clone(), py_str_lit("none"));
		}
		if py_truthy(&{ let tmp18 = py_bool(py_eq(v_expected.clone(), py_str_lit("member"))); if !py_truthy(&tmp18) { tmp18 } else { py_bool(py_in_strs(py_get_attr(v_stmt.clone(), "kind"), &["mute_member", "unmute_member", "deafen_member", "undeafen_member", "move_member", "disconnect_member", "remove_user_reaction"])) } }) {
			let _ = py_add(v_allowed.clone(), py_str_lit("user"));
		}
		if py_truthy(&py_bool(py_eq(v_expected.clone(), py_str_lit("invite")))) {
			let _ = py_add(v_allowed.clone(), py_str_lit("string"));
		}
		if py_truthy(&py_bool(py_eq(v_expected.clone(), py_str_lit("thread")))) {
			let _ = py_add(v_allowed.clone(), py_str_lit("channel"));
		}
		if py_truthy(&py_bool(py_eq(v_expected.clone(), py_str_lit("stage_instance")))) {
			let _ = py_update(v_allowed.clone(), py_set_of(vec![py_str_lit("channel"), py_str_lit("thread")]));
		}
		if py_truthy(&py_bool(py_eq(v_expected.clone(), py_str_lit("soundboard_sound")))) {
			let _ = py_add(v_allowed.clone(), py_str_lit("string"));
		}
		if py_truthy(&{ let tmp19 = py_bool(py_eq(v_expected.clone(), py_str_lit("member"))); if !py_truthy(&tmp19) { tmp19 } else { py_bool(py_in_strs(py_get_attr(v_stmt.clone(), "kind"), &["add_thread_member", "remove_thread_member", "invite_speaker", "move_to_audience"])) } }) {
			let _ = py_add(v_allowed.clone(), py_str_lit("user"));
		}
		if py_truthy(&py_bool(!py_in(v_actual.clone(), v_allowed.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp21 = String::new();
py_push_str_of(&mut tmp21, &py_get_attr(v_stmt.clone(), "kind"));
tmp21.push_str(" の引数は");
py_push_str_of(&mut tmp21, &py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_expected.clone(), v_expected.clone()));
tmp21.push_str("にしてください。");
py_string(tmp21)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_bool(py_in_strs(py_get_attr(v_stmt.clone(), "kind"), &["send_dm", "send_webhook"]))) {
		let _ = fn_checker_Checker__check_send_options(v_self.clone(), &[{
let tmp2 = py_items(py_get_attr(v_stmt.clone(), "options"));
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2) * 2);
let v_k = PyCell::new(py_nil());
let v_v = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 2);
	v_k.set(tmp4[0].clone());
	v_v.set(tmp4[1].clone());
	if !py_truthy(&py_bool(py_in_strs(v_k.get(), &["allow_mentions", "allow_targets", "reference", "attachments", "stickers", "media_urls", "silent"]))) { continue; }
	tmp1_out.push(v_k.get());
	tmp1_out.push(v_v.get());
}
py_dict_of(tmp1_out)
}, v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone(), py_get_attr(v_stmt.clone(), "line")], &py_kw_pairs(&[("allow_reference", py_bool(true)), ("allow_sticker", py_bool(!py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("send_webhook"))))]));
		if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.clone(), "payload"), py_nil()))) {
			let _ = fn_checker_Checker__check_payload(v_self.clone(), &[py_get_attr(v_stmt.clone(), "payload"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_kw_pairs(&[("allow_sticker", py_bool(!py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("send_webhook"))))]));
		} else {
			if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_stmt.clone(), "args")), py_int(1)) > 0)) {
				let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_index(py_get_attr(v_stmt.clone(), "args"), py_int(1)), v_scope.clone(), v_context.clone(), {
let mut tmp23 = String::new();
py_push_str_of(&mut tmp23, &py_get_attr(v_stmt.clone(), "kind"));
tmp23.push_str(" の本文");
py_string(tmp23)
}, v_permissions.clone(), v_guild_only.clone()], &py_nil());
			}
		}
		v_stmt_options = {
let tmp2 = py_items(py_get_attr(v_stmt.clone(), "options"));
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2) * 2);
let v_k = PyCell::new(py_nil());
let v_v = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 2);
	v_k.set(tmp4[0].clone());
	v_v.set(tmp4[1].clone());
	if !py_truthy(&py_bool(!py_in_strs(v_k.get(), &["allow_mentions", "allow_targets", "reference", "attachments", "stickers", "media_urls", "silent"]))) { continue; }
	tmp1_out.push(v_k.get());
	tmp1_out.push(v_v.get());
}
py_dict_of(tmp1_out)
};
	} else {
		v_stmt_options = py_get_attr(v_stmt.clone(), "options");
	}
	v_allowed_options = py_dict_get(py_dict_of(vec![py_str_lit("kick"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("ban"), py_set_of(vec![py_str_lit("reason"), py_str_lit("delete_days")]), py_str_lit("unban"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("timeout"), py_set_of(vec![py_str_lit("reason"), py_str_lit("minutes"), py_str_lit("hours"), py_str_lit("days")]), py_str_lit("remove_timeout"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("delete_role"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("delete_channel"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("rename_channel"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("set_topic"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("add_role"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("remove_role"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("delete_message"), py_set_of(vec![py_str_lit("delay")]), py_str_lit("play"), py_set_of(vec![py_str_lit("volume"), py_str_lit("loop")]), py_str_lit("speak"), py_set_of(vec![py_str_lit("speaker"), py_str_lit("rate"), py_str_lit("volume")]), py_str_lit("set_nickname"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_role"), py_set_of(vec![py_str_lit("name"), py_str_lit("color"), py_str_lit("position"), py_str_lit("hoist"), py_str_lit("mentionable"), py_str_lit("permissions"), py_str_lit("reason")]), py_str_lit("edit_channel"), py_set_of(vec![py_str_lit("name"), py_str_lit("topic"), py_str_lit("category"), py_str_lit("position"), py_str_lit("slowmode"), py_str_lit("nsfw"), py_str_lit("reason"), py_str_lit("default_sort_order"), py_str_lit("default_layout"), py_str_lit("require_tag"), py_str_lit("default_thread_slowmode"), py_str_lit("default_reaction_emoji")]), py_str_lit("set_channel_overwrite"), py_set_of(vec![py_str_lit("allow"), py_str_lit("deny"), py_str_lit("reason")]), py_str_lit("clear_channel_overwrite"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("delete_invite"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("delete_webhook"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_webhook"), py_set_of(vec![py_str_lit("name"), py_str_lit("reason")]), py_str_lit("send_webhook"), py_set_of(vec![py_str_lit("username"), py_str_lit("avatar_url")]), py_str_lit("join_thread"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("leave_thread"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("add_thread_member"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("remove_thread_member"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("archive_thread"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("unarchive_thread"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("lock_thread"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("unlock_thread"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_thread"), py_set_of(vec![py_str_lit("name"), py_str_lit("archived"), py_str_lit("locked"), py_str_lit("invitable"), py_str_lit("pinned"), py_str_lit("slowmode"), py_str_lit("auto_archive_minutes"), py_str_lit("tags"), py_str_lit("reason")]), py_str_lit("delete_thread"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("add_thread_tags"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("remove_thread_tags"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("set_thread_tags"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("crosspost"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_stage"), py_set_of(vec![py_str_lit("topic"), py_str_lit("privacy"), py_str_lit("reason")]), py_str_lit("end_stage"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("invite_speaker"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("move_to_audience"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_scheduled_event"), py_set_of(vec![py_str_lit("name"), py_str_lit("description"), py_str_lit("channel"), py_str_lit("location"), py_str_lit("start_at"), py_str_lit("end_at"), py_str_lit("entity_type"), py_str_lit("privacy"), py_str_lit("image"), py_str_lit("clear_image"), py_str_lit("reason")]), py_str_lit("delete_scheduled_event"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("start_scheduled_event"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("end_scheduled_event"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("cancel_scheduled_event"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_automod_rule"), py_set_of(vec![py_str_lit("name"), py_str_lit("enabled"), py_str_lit("keywords"), py_str_lit("regex_patterns"), py_str_lit("presets"), py_str_lit("allow_list"), py_str_lit("mention_limit"), py_str_lit("mention_raid_protection"), py_str_lit("actions"), py_str_lit("alert_channel"), py_str_lit("timeout_minutes"), py_str_lit("custom_message"), py_str_lit("exempt_roles"), py_str_lit("exempt_channels"), py_str_lit("event_type"), py_str_lit("reason")]), py_str_lit("delete_automod_rule"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_guild"), py_set_of(vec![py_str_lit("name"), py_str_lit("description"), py_str_lit("icon"), py_str_lit("banner"), py_str_lit("clear_icon"), py_str_lit("clear_banner"), py_str_lit("splash"), py_str_lit("discovery_splash"), py_str_lit("clear_splash"), py_str_lit("clear_discovery_splash"), py_str_lit("system_channel_flags"), py_str_lit("afk_channel"), py_str_lit("afk_timeout"), py_str_lit("system_channel"), py_str_lit("rules_channel"), py_str_lit("public_updates_channel"), py_str_lit("preferred_locale"), py_str_lit("verification_level"), py_str_lit("default_notifications"), py_str_lit("explicit_content_filter"), py_str_lit("premium_progress_bar"), py_str_lit("reason")]), py_str_lit("edit_emoji"), py_set_of(vec![py_str_lit("name"), py_str_lit("roles"), py_str_lit("reason")]), py_str_lit("delete_emoji"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_sticker"), py_set_of(vec![py_str_lit("name"), py_str_lit("description"), py_str_lit("emoji"), py_str_lit("reason")]), py_str_lit("delete_sticker"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_soundboard_sound"), py_set_of(vec![py_str_lit("name"), py_str_lit("volume"), py_str_lit("emoji"), py_str_lit("reason")]), py_str_lit("delete_soundboard_sound"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_forum_tag"), py_set_of(vec![py_str_lit("name"), py_str_lit("emoji"), py_str_lit("moderated"), py_str_lit("reason")]), py_str_lit("delete_forum_tag"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("play_soundboard_sound"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("join_voice"), py_set_of(vec![py_str_lit("listen"), py_str_lit("reason")]), py_str_lit("mute_member"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("unmute_member"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("deafen_member"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("undeafen_member"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("move_member"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("disconnect_member"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("edit_channel_overwrite"), py_set_of(vec![py_str_lit("allow"), py_str_lit("deny"), py_str_lit("neutral"), py_str_lit("reason")]), py_str_lit("sync_channel_permissions"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("lock_channel"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("unlock_channel"), py_set_of(vec![py_str_lit("reason")]), py_str_lit("start_recording"), py_set_of(vec![py_str_lit("consent_notice"), py_str_lit("notice_channel"), py_str_lit("max_seconds"), py_str_lit("language"), py_str_lit("transcribe"), py_str_lit("keep_recording")]), py_str_lit("stop_recording"), py_set_of(vec![py_str_lit("transcribe"), py_str_lit("keep_recording")]), py_str_lit("start_video"), py_set_of(vec![py_str_lit("loop")]), py_str_lit("stop_video"), py_builtin("set", &[], &py_nil())]), py_get_attr(v_stmt.clone(), "kind"), py_builtin("set", &[], &py_nil()));
	if py_truthy(&py_bool(py_in_strs(py_get_attr(v_stmt.clone(), "kind"), &["edit_role", "edit_channel", "edit_webhook", "edit_thread", "edit_stage", "edit_scheduled_event", "edit_automod_rule", "edit_guild", "edit_emoji", "edit_sticker", "edit_soundboard_sound", "edit_forum_tag"]))) {
		v_changed = py_bin_op(1, py_builtin("set", &[v_stmt_options.clone()], &py_nil()), py_set_of(vec![py_str_lit("reason")]));
		if py_truthy(&py_unary_op(0, v_changed.clone())) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp25 = String::new();
py_push_str_of(&mut tmp25, &py_get_attr(v_stmt.clone(), "kind"));
tmp25.push_str(" には変更する項目が必要です（例: edit_role role name \"新しい名前\"）。");
py_string(tmp25)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("edit_scheduled_event")))) {
		if py_truthy(&{ let tmp26 = py_bool(py_in(py_str_lit("image"), v_stmt_options.clone())); if !py_truthy(&tmp26) { tmp26 } else { py_bool(py_in(py_str_lit("clear_image"), v_stmt_options.clone())) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("image と clear_image は同時に指定できません。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("edit_guild")))) {
		for tmp27 in py_iter_of(&py_tuple_of(vec![py_tuple_of(vec![py_str_lit("icon"), py_str_lit("clear_icon")]), py_tuple_of(vec![py_str_lit("banner"), py_str_lit("clear_banner")]), py_tuple_of(vec![py_str_lit("splash"), py_str_lit("clear_splash")]), py_tuple_of(vec![py_str_lit("discovery_splash"), py_str_lit("clear_discovery_splash")])])) {
			let tmp28 = py_unpack(tmp27, 2);
			v_key = tmp28[0].clone();
			v_clear_key = tmp28[1].clone();
			if py_truthy(&{ let tmp29 = py_bool(py_in(v_key.clone(), v_stmt_options.clone())); if !py_truthy(&tmp29) { tmp29 } else { py_bool(py_in(v_clear_key.clone(), v_stmt_options.clone())) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp31 = String::new();
py_push_str_of(&mut tmp31, &v_key.clone());
tmp31.push_str(" と ");
py_push_str_of(&mut tmp31, &v_clear_key.clone());
tmp31.push_str(" は同時に指定できません。");
py_string(tmp31)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
			}
		}
	}
	if py_truthy(&{ let tmp32 = py_bool(py_in_strs(py_get_attr(v_stmt.clone(), "kind"), &["add_thread_tags", "remove_thread_tags", "set_thread_tags"])); if !py_truthy(&tmp32) { tmp32 } else { py_bool(py_compare(py_len(py_get_attr(v_stmt.clone(), "args")), py_int(1)) > 0) } }) {
		let _ = fn_checker_Checker__check_string_list_literal(v_self.clone(), &[py_str_lit("tags"), py_index(py_get_attr(v_stmt.clone(), "args"), py_int(1)), py_get_attr(v_stmt.clone(), "line")], &py_nil());
	}
	if py_truthy(&{ let tmp33 = py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("set_channel_overwrite"))); if !py_truthy(&tmp33) { tmp33 } else { py_unary_op(0, py_bin_op(7, py_set_of(vec![py_str_lit("allow"), py_str_lit("deny")]), py_builtin("set", &[v_stmt_options.clone()], &py_nil()))) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("set_channel_overwrite には allow か deny が必要です。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
	}
	for tmp34 in py_iter_of(&py_items(v_stmt_options.clone())) {
		let tmp35 = py_unpack(tmp34, 2);
		v_key = tmp35[0].clone();
		v_expr = tmp35[1].clone();
		if py_truthy(&py_bool(!py_in(v_key.clone(), v_allowed_options.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp37 = String::new();
py_push_str_of(&mut tmp37, &py_get_attr(v_stmt.clone(), "kind"));
tmp37.push_str(" に ");
py_push_str_of(&mut tmp37, &v_key.clone());
tmp37.push_str(" は書けません。");
py_string(tmp37)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("reason")))) {
			let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), py_str_lit("reason"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			if py_truthy(&{ let tmp38 = py_bool(py_is_instance_named(v_expr.clone(), &["Literal"])); if !py_truthy(&tmp38) { tmp38 } else { py_bool(py_compare(py_len(py_to_str_value(py_get_attr(v_expr.clone(), "value"))), py_int(512)) > 0) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("reason は512文字以内にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
			}
		} else {
			if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["loop", "clear_icon", "clear_banner", "clear_image", "clear_splash", "clear_discovery_splash", "listen", "transcribe", "keep_recording"]))) {
				continue;
			} else {
				if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("system_channel_flags")))) {
					let _ = fn_checker_Checker__check_string_list_literal(v_self.clone(), &[v_key.clone(), v_expr.clone(), py_get_attr(v_stmt.clone(), "line")], &py_nil());
					if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["ListLiteral"]))) {
						for tmp39 in py_iter_of(&py_get_attr(v_expr.clone(), "items")) {
							v_item = tmp39;
							if py_truthy(&{ let tmp40 = py_bool(py_is_instance_named(v_item.clone(), &["Literal"])); if !py_truthy(&tmp40) { tmp40 } else { py_bool(!py_in(py_to_str_value(py_get_attr(v_item.clone(), "value")), G_COMMANDS_SYSTEM_CHANNEL_FLAGS.with(|c| c.borrow().clone()))) } }) {
								return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, py_str_lit("system_channel_flags は "), py_join(py_str_lit("、"), py_builtin("sorted", &[G_COMMANDS_SYSTEM_CHANNEL_FLAGS.with(|c| c.borrow().clone())], &py_nil()))), py_str_lit(" のどれかにしてください。")), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
							}
						}
					}
					let _ = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
				} else {
					if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["permissions", "allow", "deny", "neutral"]))) {
						let _ = fn_checker_Checker__check_permission_list(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone(), py_get_attr(v_stmt.clone(), "line"), v_key.clone()], &py_nil());
					} else {
						if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["name", "color", "topic", "username", "avatar_url", "description", "location", "start_at", "end_at", "entity_type", "privacy", "custom_message", "event_type", "trigger_type", "icon", "banner", "preferred_locale", "verification_level", "default_notifications", "explicit_content_filter", "emoji", "consent_notice", "language", "image", "splash", "discovery_splash", "default_sort_order", "default_layout", "default_reaction_emoji"]))) {
							let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_key.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
							if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Literal"]))) {
								v_text = py_to_str_value(py_get_attr(v_expr.clone(), "value"));
								if py_truthy(&{ let tmp41 = py_bool(py_eq(v_key.clone(), py_str_lit("color"))); if !py_truthy(&tmp41) { tmp41 } else { py_unary_op(0, py_call(py_module_attr_lit("re", "fullmatch"), &[py_str_lit("#[0-9A-Fa-f]{6}"), v_text.clone()], &py_nil())) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("color は #RRGGBB の形で書いてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
								if py_truthy(&{ let tmp42 = py_bool(py_eq(v_key.clone(), py_str_lit("name"))); if !py_truthy(&tmp42) { tmp42 } else { py_unary_op(0, py_bool({ let tmp43 = py_int(1); let tmp44 = py_len(py_strip(v_text.clone(), py_nil(), 0)); let tmp45 = py_int(100); py_compare(tmp43.clone(), tmp44.clone()) <= 0 && py_compare(tmp44.clone(), tmp45.clone()) <= 0 })) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("name は1〜100文字にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
								if py_truthy(&{ let tmp46 = py_bool(py_eq(v_key.clone(), py_str_lit("topic"))); if !py_truthy(&tmp46) { tmp46 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(1024)) > 0) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("topic は1024文字以内にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
								if py_truthy(&{ let tmp47 = py_bool(py_eq(v_key.clone(), py_str_lit("username"))); if !py_truthy(&tmp47) { tmp47 } else { py_unary_op(0, py_bool({ let tmp48 = py_int(1); let tmp49 = py_len(py_strip(v_text.clone(), py_nil(), 0)); let tmp50 = py_int(80); py_compare(tmp48.clone(), tmp49.clone()) <= 0 && py_compare(tmp49.clone(), tmp50.clone()) <= 0 })) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("username は1〜80文字にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
								if py_truthy(&{ let tmp51 = py_bool(py_eq(v_key.clone(), py_str_lit("avatar_url"))); if !py_truthy(&tmp51) { tmp51 } else { py_unary_op(0, py_starts_with(v_text.clone(), py_str_lit("https://"))) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("avatar_url は https のURLにしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
								v_enum_values = py_dict_get(py_dict_of(vec![py_str_lit("entity_type"), G_COMMANDS_SCHEDULED_EVENT_ENTITY_TYPES.with(|c| c.borrow().clone()), py_str_lit("privacy"), py_bin_op(8, G_COMMANDS_SCHEDULED_EVENT_PRIVACY_LEVELS.with(|c| c.borrow().clone()), G_COMMANDS_STAGE_PRIVACY_LEVELS.with(|c| c.borrow().clone())), py_str_lit("event_type"), G_COMMANDS_AUTOMOD_EVENT_TYPES.with(|c| c.borrow().clone()), py_str_lit("trigger_type"), G_COMMANDS_AUTOMOD_TRIGGER_TYPES.with(|c| c.borrow().clone()), py_str_lit("verification_level"), G_COMMANDS_GUILD_VERIFICATION_LEVELS.with(|c| c.borrow().clone()), py_str_lit("default_notifications"), G_COMMANDS_GUILD_NOTIFICATION_LEVELS.with(|c| c.borrow().clone()), py_str_lit("explicit_content_filter"), G_COMMANDS_GUILD_CONTENT_FILTERS.with(|c| c.borrow().clone()), py_str_lit("default_sort_order"), G_COMMANDS_FORUM_SORT_ORDERS.with(|c| c.borrow().clone()), py_str_lit("default_layout"), G_COMMANDS_FORUM_LAYOUTS.with(|c| c.borrow().clone())]), v_key.clone(), py_nil());
								if py_truthy(&{ let tmp52 = py_bool(!py_is(v_enum_values.clone(), py_nil())); if !py_truthy(&tmp52) { tmp52 } else { py_bool(!py_in(v_text.clone(), v_enum_values.clone())) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp54 = String::new();
py_push_str_of(&mut tmp54, &v_key.clone());
tmp54.push_str(" は ");
py_string(tmp54)
}, py_join(py_str_lit("、"), py_builtin("sorted", &[v_enum_values.clone()], &py_nil()))), py_str_lit(" のどれかにしてください。")), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
								if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["start_at", "end_at"]))) {
									let _ = fn_checker_Checker__check_datetime_text(v_self.clone(), &[v_text.clone(), py_get_attr(v_stmt.clone(), "line"), v_key.clone()], &py_nil());
								}
								if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["icon", "banner", "image", "splash", "discovery_splash"]))) {
									let _ = fn_checker_Checker__check_asset_path(v_self.clone(), &[v_text.clone(), py_get_attr(v_stmt.clone(), "line"), v_key.clone(), py_set_of(vec![py_str_lit(".png"), py_str_lit(".jpg"), py_str_lit(".jpeg"), py_str_lit(".gif"), py_str_lit(".webp")])], &py_nil());
								}
								if py_truthy(&{ let tmp55 = py_bool(py_eq(v_key.clone(), py_str_lit("description"))); if !py_truthy(&tmp55) { tmp55 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(1000)) > 0) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("description は1000文字以内にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
								if py_truthy(&{ let tmp56 = py_bool(py_eq(v_key.clone(), py_str_lit("location"))); if !py_truthy(&tmp56) { tmp56 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(100)) > 0) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("location は100文字以内にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
								if py_truthy(&{ let tmp57 = py_bool(py_eq(v_key.clone(), py_str_lit("custom_message"))); if !py_truthy(&tmp57) { tmp57 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(150)) > 0) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("custom_message は150文字以内にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
								if py_truthy(&{ let tmp58 = py_bool(py_eq(v_key.clone(), py_str_lit("preferred_locale"))); if !py_truthy(&tmp58) { tmp58 } else { py_bool(!py_in(v_text.clone(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone()))) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("preferred_locale は ja や en-US のようなロケールにしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
							}
						} else {
							if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("category")))) {
								v_category_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
								if py_truthy(&py_bool(!py_in_strs(v_category_type.clone(), &["channel", "string", "none", "unknown"]))) {
									return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("category にはカテゴリチャンネルか none が必要です。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
								}
							} else {
								if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["tags", "keywords", "regex_patterns", "presets", "allow_list", "actions", "exempt_roles", "exempt_channels", "roles"]))) {
									v_value_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
									if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["list", "unknown"]))) {
										return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp60 = String::new();
py_push_str_of(&mut tmp60, &v_key.clone());
tmp60.push_str(" はリストにしてください（例: ");
py_push_str_of(&mut tmp60, &v_key.clone());
tmp60.push_str(" [\"a\"]）。");
py_string(tmp60)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
									}
									let _ = fn_checker_Checker__check_string_list_literal(v_self.clone(), &[v_key.clone(), v_expr.clone(), py_get_attr(v_stmt.clone(), "line")], &py_nil());
								} else {
									if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["channel", "alert_channel", "afk_channel", "system_channel", "rules_channel", "public_updates_channel", "notice_channel"]))) {
										v_value_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
										if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["channel", "thread", "none", "unknown"]))) {
											return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp62 = String::new();
py_push_str_of(&mut tmp62, &v_key.clone());
tmp62.push_str(" にはチャンネルか none が必要です。");
py_string(tmp62)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
										}
									} else {
										if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["hoist", "mentionable", "nsfw", "archived", "locked", "invitable", "pinned", "enabled", "mention_raid_protection", "premium_progress_bar", "require_tag", "moderated"]))) {
											v_value_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
											if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["boolean", "unknown"]))) {
												return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp64 = String::new();
py_push_str_of(&mut tmp64, &v_key.clone());
tmp64.push_str(" は true か false にしてください。");
py_string(tmp64)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
											}
										} else {
											v_value_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
											if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["number", "unknown"]))) {
												return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp66 = String::new();
py_push_str_of(&mut tmp66, &v_key.clone());
tmp66.push_str(" は数値にしてください。");
py_string(tmp66)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
											}
											if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Literal"]))) {
												v_value = py_get_attr(v_expr.clone(), "value");
												if py_truthy(&{ let tmp67 = py_bool(py_eq(v_key.clone(), py_str_lit("delete_days"))); if !py_truthy(&tmp67) { tmp67 } else { py_unary_op(0, { let tmp68 = py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil())); if !py_truthy(&tmp68) { tmp68 } else { py_bool({ let tmp69 = py_int(0); let tmp70 = v_value.clone(); let tmp71 = py_int(7); py_compare(tmp69.clone(), tmp70.clone()) <= 0 && py_compare(tmp70.clone(), tmp71.clone()) <= 0 }) } }) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("delete_days は0〜7の整数にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp72 = py_bool(py_eq(v_key.clone(), py_str_lit("volume"))); if !py_truthy(&tmp72) { tmp72 } else { py_unary_op(0, py_bool({ let tmp73 = py_int(0); let tmp74 = v_value.clone(); let tmp75 = py_int(2); py_compare(tmp73.clone(), tmp74.clone()) <= 0 && py_compare(tmp74.clone(), tmp75.clone()) <= 0 })) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("volume は0〜2にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp76 = py_bool(py_eq(v_key.clone(), py_str_lit("rate"))); if !py_truthy(&tmp76) { tmp76 } else { py_unary_op(0, py_bool({ let tmp77 = py_float(0.5); let tmp78 = v_value.clone(); let tmp79 = py_int(2); py_compare(tmp77.clone(), tmp78.clone()) <= 0 && py_compare(tmp78.clone(), tmp79.clone()) <= 0 })) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("rate は0.5〜2にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp80 = py_bool(py_eq(v_key.clone(), py_str_lit("speaker"))); if !py_truthy(&tmp80) { tmp80 } else { py_unary_op(0, { let tmp81 = py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil())); if !py_truthy(&tmp81) { tmp81 } else { py_bool({ let tmp82 = py_int(0); let tmp83 = v_value.clone(); let tmp84 = py_int(10000); py_compare(tmp82.clone(), tmp83.clone()) <= 0 && py_compare(tmp83.clone(), tmp84.clone()) <= 0 }) } }) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("speaker は0〜10000の整数にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp85 = py_bool(py_eq(v_key.clone(), py_str_lit("delay"))); if !py_truthy(&tmp85) { tmp85 } else { py_unary_op(0, py_bool({ let tmp86 = py_int(0); let tmp87 = v_value.clone(); let tmp88 = py_int(3600); py_compare(tmp86.clone(), tmp87.clone()) <= 0 && py_compare(tmp87.clone(), tmp88.clone()) <= 0 })) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("delay は0〜3600秒にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp89 = py_bool(py_eq(v_key.clone(), py_str_lit("position"))); if !py_truthy(&tmp89) { tmp89 } else { py_unary_op(0, { let tmp90 = py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil())); if !py_truthy(&tmp90) { tmp90 } else { py_bool({ let tmp91 = py_int(0); let tmp92 = v_value.clone(); let tmp93 = py_int(1000); py_compare(tmp91.clone(), tmp92.clone()) <= 0 && py_compare(tmp92.clone(), tmp93.clone()) <= 0 }) } }) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("position は0〜1000の整数にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp94 = py_bool(py_eq(v_key.clone(), py_str_lit("default_thread_slowmode"))); if !py_truthy(&tmp94) { tmp94 } else { py_unary_op(0, { let tmp95 = py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil())); if !py_truthy(&tmp95) { tmp95 } else { py_bool({ let tmp96 = py_int(0); let tmp97 = v_value.clone(); let tmp98 = py_int(21600); py_compare(tmp96.clone(), tmp97.clone()) <= 0 && py_compare(tmp97.clone(), tmp98.clone()) <= 0 }) } }) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("default_thread_slowmode は0〜21600秒の整数にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp99 = py_bool(py_eq(v_key.clone(), py_str_lit("slowmode"))); if !py_truthy(&tmp99) { tmp99 } else { py_unary_op(0, { let tmp100 = py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil())); if !py_truthy(&tmp100) { tmp100 } else { py_bool({ let tmp101 = py_int(0); let tmp102 = v_value.clone(); let tmp103 = py_int(21600); py_compare(tmp101.clone(), tmp102.clone()) <= 0 && py_compare(tmp102.clone(), tmp103.clone()) <= 0 }) } }) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("slowmode は0〜21600秒の整数にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp104 = py_bool(py_eq(v_key.clone(), py_str_lit("auto_archive_minutes"))); if !py_truthy(&tmp104) { tmp104 } else { py_bool(!py_in(v_value.clone(), G_COMMANDS_THREAD_AUTO_ARCHIVE_MINUTES.with(|c| c.borrow().clone()))) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("auto_archive_minutes は60、1440、4320、10080のどれかにしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp105 = py_bool(py_eq(v_key.clone(), py_str_lit("mention_limit"))); if !py_truthy(&tmp105) { tmp105 } else { py_unary_op(0, { let tmp106 = py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil())); if !py_truthy(&tmp106) { tmp106 } else { py_bool({ let tmp107 = py_int(1); let tmp108 = v_value.clone(); let tmp109 = py_int(50); py_compare(tmp107.clone(), tmp108.clone()) <= 0 && py_compare(tmp108.clone(), tmp109.clone()) <= 0 }) } }) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("mention_limit は1〜50の整数にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp110 = py_bool(py_eq(v_key.clone(), py_str_lit("timeout_minutes"))); if !py_truthy(&tmp110) { tmp110 } else { py_unary_op(0, { let tmp111 = py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil())); if !py_truthy(&tmp111) { tmp111 } else { py_bool({ let tmp112 = py_int(1); let tmp113 = v_value.clone(); let tmp114 = py_int(40320); py_compare(tmp112.clone(), tmp113.clone()) <= 0 && py_compare(tmp113.clone(), tmp114.clone()) <= 0 }) } }) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("timeout_minutes は1〜40320の整数にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp115 = py_bool(py_eq(v_key.clone(), py_str_lit("afk_timeout"))); if !py_truthy(&tmp115) { tmp115 } else { py_bool(!py_in_ints(v_value.clone(), &[60, 300, 900, 1800, 3600])) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("afk_timeout は60、300、900、1800、3600のどれかにしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp116 = py_bool(py_eq(v_key.clone(), py_str_lit("max_seconds"))); if !py_truthy(&tmp116) { tmp116 } else { py_unary_op(0, { let tmp117 = py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil())); if !py_truthy(&tmp117) { tmp117 } else { py_bool({ let tmp118 = py_int(1); let tmp119 = v_value.clone(); let tmp120 = py_int(600); py_compare(tmp118.clone(), tmp119.clone()) <= 0 && py_compare(tmp119.clone(), tmp120.clone()) <= 0 }) } }) } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("max_seconds は1〜600の整数にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
												if py_truthy(&{ let tmp121 = py_bool(py_eq(v_key.clone(), py_str_lit("volume"))); if !py_truthy(&tmp121) { tmp121 } else { { let tmp122 = py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("edit_soundboard_sound"))); if !py_truthy(&tmp122) { tmp122 } else { py_unary_op(0, py_bool({ let tmp123 = py_int(0); let tmp124 = v_value.clone(); let tmp125 = py_int(1); py_compare(tmp123.clone(), tmp124.clone()) <= 0 && py_compare(tmp124.clone(), tmp125.clone()) <= 0 })) } } } }) {
													return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("サウンドボードの volume は0〜1にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("start_recording")))) {
		v_notice = py_dict_get(py_get_attr(v_stmt.clone(), "options"), py_str_lit("consent_notice"), py_nil());
		if py_truthy(&{ let tmp126 = py_bool(py_is_instance_named(v_notice.clone(), &["Literal"])); if !py_truthy(&tmp126) { tmp126 } else { py_unary_op(0, py_bool({ let tmp127 = py_int(1); let tmp128 = py_len(py_strip(py_to_str_value(py_get_attr(v_notice.clone(), "value")), py_nil(), 0)); let tmp129 = py_int(500); py_compare(tmp127.clone(), tmp128.clone()) <= 0 && py_compare(tmp128.clone(), tmp129.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("consent_notice は1〜500文字にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&{ let tmp130 = py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("edit_channel_overwrite"))); if !py_truthy(&tmp130) { tmp130 } else { py_unary_op(0, py_bin_op(7, py_set_of(vec![py_str_lit("allow"), py_str_lit("deny"), py_str_lit("neutral")]), py_builtin("set", &[v_stmt_options.clone()], &py_nil()))) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("edit_channel_overwrite には allow、deny、neutral のどれかが必要です。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp131 = py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("set_nickname"))); if !py_truthy(&tmp131) { tmp131 } else { py_bool(py_compare(py_len(py_get_attr(v_stmt.clone(), "args")), py_int(1)) > 0) } }) {
		v_expr = py_index(py_get_attr(v_stmt.clone(), "args"), py_int(1));
		if py_truthy(&{ let tmp132 = py_bool(py_is_instance_named(v_expr.clone(), &["Literal"])); if !py_truthy(&tmp132) { tmp132 } else { py_bool(py_compare(py_len(py_to_str_value(py_get_attr(v_expr.clone(), "value"))), py_int(32)) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("ニックネームは32文字以内にしてください（空文字で元に戻ります）。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&{ let tmp133 = py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("start_video"))); if !py_truthy(&tmp133) { tmp133 } else { py_get_attr(v_stmt.clone(), "args") } }) {
		v_expr = py_index(py_get_attr(v_stmt.clone(), "args"), py_int(0));
		if py_truthy(&{ let tmp134 = py_bool(py_is_instance_named(v_expr.clone(), &["Literal"])); if !py_truthy(&tmp134) { tmp134 } else { py_bool(py_is_instance_named(py_get_attr(v_expr.clone(), "value"), &["str"])) } }) {
			let _ = fn_checker_Checker__check_video_path(v_self.clone(), &[py_get_attr(v_expr.clone(), "value"), py_get_attr(v_stmt.clone(), "line")], &py_nil());
		}
	}
	if py_truthy(&{ let tmp135 = py_bool(py_in_strs(py_get_attr(v_stmt.clone(), "kind"), &["play", "speak"])); if !py_truthy(&tmp135) { tmp135 } else { py_get_attr(v_stmt.clone(), "args") } }) {
		v_expr = py_index(py_get_attr(v_stmt.clone(), "args"), py_int(0));
		if py_truthy(&{ let tmp136 = py_bool(py_is_instance_named(v_expr.clone(), &["Literal"])); if !py_truthy(&tmp136) { tmp136 } else { py_bool(py_is_instance_named(py_get_attr(v_expr.clone(), "value"), &["str"])) } }) {
			v_text = py_get_attr(v_expr.clone(), "value");
			if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("play")))) {
				let _ = fn_checker_Checker__check_audio_path(v_self.clone(), &[v_text.clone(), py_get_attr(v_stmt.clone(), "line")], &py_nil());
			} else {
				if py_truthy(&{ let tmp137 = py_bool(py_compare(py_len(v_text.clone()), { if py_truthy(&py_get_attr(py_get_attr(v_self.clone(), "program"), "bot")) { py_get_attr(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), "speech_max_chars") } else { py_int(200) } }) > 0); if !py_truthy(&tmp137) { tmp137 } else { { let tmp138 = py_unary_op(0, py_get_attr(py_get_attr(v_self.clone(), "program"), "bot")); if py_truthy(&tmp138) { tmp138 } else { py_bool(py_eq(py_get_attr(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), "speech_on_exceed"), py_str_lit("error"))) } } } }) {
					v_limit = { if py_truthy(&py_get_attr(py_get_attr(v_self.clone(), "program"), "bot")) { py_get_attr(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), "speech_max_chars") } else { py_int(200) } };
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp140 = String::new();
tmp140.push_str("speak の文章は");
py_push_str_of(&mut tmp140, &v_limit.clone());
tmp140.push_str("文字以内にしてください。上限は bot 宣言の speech { max_chars 数値 } で変えられ、on_exceed split / truncate も選べます。");
py_string(tmp140)
}, py_get_attr(v_stmt.clone(), "line")], &py_nil()));
				}
			}
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.clone(), "kind"), py_str_lit("timeout")))) {
		v_durations = {
let tmp2 = py_tuple_of(vec![py_str_lit("minutes"), py_str_lit("hours"), py_str_lit("days")]);
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_key = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_key.set(tmp3);
	if !py_truthy(&py_bool(py_in(v_key.get(), py_get_attr(v_stmt.clone(), "options")))) { continue; }
	tmp1_out.push(v_key.get());
}
py_list_of(tmp1_out)
};
		if py_truthy(&py_bool(!py_eq(py_len(v_durations.clone()), py_int(1)))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("timeout には minutes、hours、days のどれか1つが必要です。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
		}
		v_key = py_index(v_durations.clone(), py_int(0));
		v_expr = py_index(py_get_attr(v_stmt.clone(), "options"), v_key.clone());
		if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Literal"]))) {
			v_minutes = py_bin_op(2, py_builtin("float", &[py_get_attr(v_expr.clone(), "value")], &py_nil()), py_index(py_dict_of(vec![py_str_lit("minutes"), py_int(1), py_str_lit("hours"), py_int(60), py_str_lit("days"), py_int(1440)]), v_key.clone()));
			if py_truthy(&py_unary_op(0, py_bool({ let tmp141 = py_int(1); let tmp142 = v_minutes.clone(); let tmp143 = py_int(40320); py_compare(tmp141.clone(), tmp142.clone()) <= 0 && py_compare(tmp142.clone(), tmp143.clone()) <= 0 }))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("timeout は1分〜28日にしてください。"), py_get_attr(v_stmt.clone(), "line")], &py_nil()));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_datetime_text(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let mut v_text: PyValue = py_pos(pos, kw, 0, "text", py_missing());
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v_what = PyCell::new(py_pos(pos, kw, 2, "what", py_missing()));
	let v_datetime = PyCell::new(py_nil());
	let v_normalized = PyCell::new(py_nil());
	let v_parsed = PyCell::new(py_nil());
	v_datetime.set(py_type_value("datetime"));
	v_normalized.set(py_strip(v_text.clone(), py_nil(), 0));
	if py_truthy(&py_ends_with(v_normalized.get(), py_str_lit("Z"))) {
		v_normalized.set(py_bin_op(0, py_slice(v_normalized.get(), py_nil(), py_unary_op(1, py_int(1)), py_nil()), py_str_lit("+00:00")));
	}
	let tmp1_v_datetime = v_datetime.clone();
	let tmp2_v_normalized = v_normalized.clone();
	let tmp3_v_parsed = v_parsed.clone();
	let tmp4_v_line = v_line.clone();
	let tmp5_v_self = v_self.clone();
	let tmp6_v_what = v_what.clone();
	let (tmp9, tmp10) = py_try(
		move || -> (String, PyValue) {
	let v_datetime = tmp1_v_datetime;
	let v_normalized = tmp2_v_normalized;
	let v_parsed = tmp3_v_parsed;
	v_parsed.set(py_call(py_get_attr(v_datetime.get(), "fromisoformat"), &[v_normalized.get()], &py_nil()));
	("".to_string(), py_nil())
},
		vec![PyHandler { types: vec!["ValueError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_line = tmp4_v_line.clone();
	let v_self = tmp5_v_self.clone();
	let v_what = tmp6_v_what.clone();
	let v__exc = PyCell::new(v__exc);
	return ("".to_string(), py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp8 = String::new();
py_push_str_of(&mut tmp8, &v_what.get());
tmp8.push_str(" は ISO 8601 の日時にしてください（例: \"2026-12-24T19:00:00+09:00\"）。");
py_string(tmp8)
}, v_line.get()], &py_nil())));
}) }],
		None);
	if tmp9 == "return" { return tmp10; }
	let _ = tmp10;
	if py_truthy(&py_bool(py_is(py_get_attr(v_parsed.get(), "tzinfo"), py_nil()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp12 = String::new();
py_push_str_of(&mut tmp12, &v_what.get());
tmp12.push_str(" にはタイムゾーンが必要です（例: \"2026-12-24T19:00:00+09:00\"）。");
py_string(tmp12)
}, v_line.get()], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_asset_path(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_text: PyValue = py_pos(pos, kw, 0, "text", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	let mut v_what: PyValue = py_pos(pos, kw, 2, "what", py_missing());
	let mut v_extensions: PyValue = py_pos(pos, kw, 3, "extensions", py_missing());
	let mut v_suffix: PyValue = py_nil();
	if py_truthy(&{ let tmp1 = py_bool(py_in(py_str_lit("://"), v_text.clone())); if py_truthy(&tmp1) { tmp1 } else { py_starts_with(v_text.clone(), py_tuple_of(vec![py_str_lit("http:"), py_str_lit("https:")])) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_what.clone());
tmp3.push_str(" ではURLを使えません。Botフォルダへ置いたファイルの相対パスを指定してください。");
py_string(tmp3)
}, v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp4 = py_starts_with(v_text.clone(), py_tuple_of(vec![py_str_lit("/"), py_str_lit("~")])); if py_truthy(&tmp4) { tmp4 } else { py_bool(py_in(py_str_lit(".."), py_split(v_text.clone(), py_str_lit("/"), py_nil(), "split"))) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp6 = String::new();
py_push_str_of(&mut tmp6, &v_what.clone());
tmp6.push_str(" のパスはBotフォルダ内の相対パスにしてください（例: assets/icon.png）。");
py_string(tmp6)
}, v_line.clone()], &py_nil()));
	}
	v_suffix = { if py_truthy(&py_bool(py_in(py_str_lit("."), v_text.clone()))) { py_bin_op(0, py_str_lit("."), py_lower(py_index(py_split(v_text.clone(), py_str_lit("."), py_int(1), "rsplit"), py_unary_op(1, py_int(1))))) } else { py_str_lit("") } };
	if py_truthy(&py_bool(!py_in(v_suffix.clone(), v_extensions.clone()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp8 = String::new();
py_push_str_of(&mut tmp8, &v_what.clone());
tmp8.push_str(" に使えるのは ");
py_string(tmp8)
}, py_join(py_str_lit("、"), py_builtin("sorted", &[v_extensions.clone()], &py_nil()))), py_str_lit(" ファイルです。")), v_line.clone()], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_string_list_literal(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_key: PyValue = py_pos(pos, kw, 0, "key", py_missing());
	let mut v_expr: PyValue = py_pos(pos, kw, 1, "expr", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 2, "line", py_missing());
	let mut v_enum_values: PyValue = py_nil();
	let mut v_item: PyValue = py_nil();
	let mut v_limits: PyValue = py_nil();
	let mut v_max_count: PyValue = py_nil();
	let mut v_max_length: PyValue = py_nil();
	if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_expr.clone(), &["ListLiteral"])))) {
		return py_nil();
	}
	v_limits = py_dict_of(vec![py_str_lit("tags"), py_tuple_of(vec![py_int(5), py_int(100)]), py_str_lit("keywords"), py_tuple_of(vec![py_int(1000), py_int(60)]), py_str_lit("regex_patterns"), py_tuple_of(vec![py_int(10), py_int(260)]), py_str_lit("allow_list"), py_tuple_of(vec![py_int(1000), py_int(60)]), py_str_lit("presets"), py_tuple_of(vec![py_int(3), py_int(30)]), py_str_lit("actions"), py_tuple_of(vec![py_int(5), py_int(40)])]);
	if py_truthy(&py_bool(py_in(v_key.clone(), v_limits.clone()))) {
		let tmp1 = py_unpack(py_index(v_limits.clone(), v_key.clone()), 2);
		v_max_count = tmp1[0].clone();
		v_max_length = tmp1[1].clone();
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.clone(), "items")), v_max_count.clone()) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_key.clone());
tmp3.push_str(" は");
py_push_str_of(&mut tmp3, &v_max_count.clone());
tmp3.push_str("件までにしてください。");
py_string(tmp3)
}, v_line.clone()], &py_nil()));
		}
		for tmp4 in py_iter_of(&py_get_attr(v_expr.clone(), "items")) {
			v_item = tmp4;
			if py_truthy(&{ let tmp5 = py_bool(py_is_instance_named(v_item.clone(), &["Literal"])); if !py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_bool(py_is_instance_named(py_get_attr(v_item.clone(), "value"), &["str"])); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_compare(py_len(py_get_attr(v_item.clone(), "value")), v_max_length.clone()) > 0) } } } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp8 = String::new();
py_push_str_of(&mut tmp8, &v_key.clone());
tmp8.push_str(" の各項目は");
py_push_str_of(&mut tmp8, &v_max_length.clone());
tmp8.push_str("文字以内にしてください。");
py_string(tmp8)
}, v_line.clone()], &py_nil()));
			}
		}
	}
	v_enum_values = py_dict_get(py_dict_of(vec![py_str_lit("presets"), G_COMMANDS_AUTOMOD_PRESETS.with(|c| c.borrow().clone()), py_str_lit("actions"), G_COMMANDS_AUTOMOD_ACTION_TYPES.with(|c| c.borrow().clone())]), v_key.clone(), py_nil());
	if py_truthy(&py_bool(!py_is(v_enum_values.clone(), py_nil()))) {
		for tmp9 in py_iter_of(&py_get_attr(v_expr.clone(), "items")) {
			v_item = tmp9;
			if py_truthy(&{ let tmp10 = py_bool(py_is_instance_named(v_item.clone(), &["Literal"])); if !py_truthy(&tmp10) { tmp10 } else { { let tmp11 = py_bool(py_is_instance_named(py_get_attr(v_item.clone(), "value"), &["str"])); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_in(py_get_attr(v_item.clone(), "value"), v_enum_values.clone())) } } } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp13 = String::new();
py_push_str_of(&mut tmp13, &v_key.clone());
tmp13.push_str(" は ");
py_string(tmp13)
}, py_join(py_str_lit("、"), py_builtin("sorted", &[v_enum_values.clone()], &py_nil()))), py_str_lit(" のどれかにしてください。")), v_line.clone()], &py_nil()));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_audio_path(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_text: PyValue = py_pos(pos, kw, 0, "text", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	let mut v_suffix: PyValue = py_nil();
	if py_truthy(&{ let tmp1 = py_bool(py_in(py_str_lit("://"), v_text.clone())); if py_truthy(&tmp1) { tmp1 } else { py_starts_with(v_text.clone(), py_tuple_of(vec![py_str_lit("http:"), py_str_lit("https:")])) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("play ではURLを再生できません。Botフォルダへ置いた音声ファイルの相対パスを指定してください。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp2 = py_starts_with(v_text.clone(), py_tuple_of(vec![py_str_lit("/"), py_str_lit("~")])); if py_truthy(&tmp2) { tmp2 } else { py_bool(py_in(py_str_lit(".."), py_split(v_text.clone(), py_str_lit("/"), py_nil(), "split"))) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("play のパスはBotフォルダ内の相対パスにしてください（例: audio/chime.mp3）。"), v_line.clone()], &py_nil()));
	}
	v_suffix = { if py_truthy(&py_bool(py_in(py_str_lit("."), v_text.clone()))) { py_bin_op(0, py_str_lit("."), py_lower(py_index(py_split(v_text.clone(), py_str_lit("."), py_int(1), "rsplit"), py_unary_op(1, py_int(1))))) } else { py_str_lit("") } };
	if py_truthy(&py_bool(!py_in(v_suffix.clone(), G_CHECKER_AUDIO_EXTENSIONS.with(|c| c.borrow().clone())))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("play できるのは mp3、wav、ogg、opus、m4a、flac、webm ファイルです。"), v_line.clone()], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_video_path(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_text: PyValue = py_pos(pos, kw, 0, "text", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	let mut v_suffix: PyValue = py_nil();
	if py_truthy(&{ let tmp1 = py_bool(py_in(py_str_lit("://"), v_text.clone())); if py_truthy(&tmp1) { tmp1 } else { py_starts_with(v_text.clone(), py_tuple_of(vec![py_str_lit("http:"), py_str_lit("https:")])) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("start_video ではURLを配信できません。Botフォルダへ置いた動画ファイルの相対パスを指定してください。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp2 = py_starts_with(v_text.clone(), py_tuple_of(vec![py_str_lit("/"), py_str_lit("~")])); if py_truthy(&tmp2) { tmp2 } else { py_bool(py_in(py_str_lit(".."), py_split(v_text.clone(), py_str_lit("/"), py_nil(), "split"))) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("start_video のパスはBotフォルダ内の相対パスにしてください（例: video/clip.mp4）。"), v_line.clone()], &py_nil()));
	}
	v_suffix = { if py_truthy(&py_bool(py_in(py_str_lit("."), v_text.clone()))) { py_bin_op(0, py_str_lit("."), py_lower(py_index(py_split(v_text.clone(), py_str_lit("."), py_int(1), "rsplit"), py_unary_op(1, py_int(1))))) } else { py_str_lit("") } };
	if py_truthy(&py_bool(!py_in(v_suffix.clone(), G_CHECKER_VIDEO_EXTENSIONS.with(|c| c.borrow().clone())))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("start_video できるのは mp4、mov、webm、mkv ファイルです。"), v_line.clone()], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__require_declared(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_permission: PyValue = py_pos(pos, kw, 0, "permission", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 1, "permissions", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 2, "line", py_missing());
	let mut v_what: PyValue = py_pos(pos, kw, 3, "what", py_missing());
	if py_truthy(&{ let tmp1 = py_bool(!py_in(v_permission.clone(), v_permissions.clone())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str_lit("administrator"), v_permissions.clone())) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_what.clone());
tmp3.push_str(" には permission ");
py_push_str_of(&mut tmp3, &v_permission.clone());
tmp3.push_str("（");
py_push_str_of(&mut tmp3, &py_index(G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone()), v_permission.clone()));
tmp3.push_str("）か bot_permission ");
py_push_str_of(&mut tmp3, &v_permission.clone());
tmp3.push_str(" の宣言が必要です。");
py_string(tmp3)
}, v_line.clone()], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_media_send(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let mut v_attachments: PyValue = py_pos(pos, kw, 0, "attachments", py_missing());
	let mut v_stickers: PyValue = py_pos(pos, kw, 1, "stickers", py_missing());
	let mut v_media_urls: PyValue = py_pos(pos, kw, 2, "media_urls", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 3, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 4, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 5, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 6, "guild_only", py_missing());
	let v_line = PyCell::new(py_pos(pos, kw, 7, "line", py_missing()));
	let mut v_allow_sticker: PyValue = py_kw(kw, "allow_sticker", py_bool(true));
	let v_exc = PyCell::new(py_nil());
	let v_expr = PyCell::new(py_nil());
	let mut v_kind: PyValue = py_nil();
	let mut v_value_type: PyValue = py_nil();
	if py_truthy(&py_bool(py_compare(py_len(v_attachments.clone()), py_int(10)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("attach は10件までです。"), v_line.get()], &py_nil()));
	}
	if py_truthy(&v_attachments.clone()) {
		let _ = fn_checker_Checker__require_declared(v_self.get(), &[py_str_lit("attach_files"), v_permissions.clone(), v_line.get(), py_str_lit("attach")], &py_nil());
	}
	for tmp1 in py_iter_of(&v_attachments.clone()) {
		v_expr.set(tmp1);
		v_value_type = fn_checker_Checker__check_expr(v_self.get(), &[v_expr.get(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["string", "file", "attachment", "list", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("attach の後ろにはファイルのパス、file、attachment が必要です（例: attach \"assets/cat.png\"）。"), v_line.get()], &py_nil()));
		}
		if py_truthy(&{ let tmp2 = py_bool(py_is_instance_named(v_expr.get(), &["Literal"])); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_is_instance_named(py_get_attr(v_expr.get(), "value"), &["str"])) } }) {
			let tmp3_v_expr = v_expr.clone();
			let tmp4_v_exc = v_exc.clone();
			let tmp5_v_line = v_line.clone();
			let tmp6_v_self = v_self.clone();
			let (tmp7, tmp8) = py_try(
				move || -> (String, PyValue) {
	let v_expr = tmp3_v_expr;
	let _ = py_call(py_func("validate_relative_path", py_validate_relative_path), &[py_get_attr(v_expr.get(), "value"), py_str_lit("attach"), py_send_extensions()], &py_nil());
	("".to_string(), py_nil())
},
				vec![PyHandler { types: vec!["Exception".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_exc = tmp4_v_exc.clone();
	let v_line = tmp5_v_line.clone();
	let v_self = tmp6_v_self.clone();
	let v__exc = PyCell::new(v__exc);
	v_exc.set(v__exc.get());
	return ("".to_string(), py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_to_str_value(v_exc.get()), v_line.get()], &py_nil())));
}) }],
				None);
			if tmp7 == "return" { return tmp8; }
			if tmp7 == "break" { break; }
			if tmp7 == "continue" { continue; }
			let _ = tmp8;
		}
	}
	if py_truthy(&py_bool(py_compare(py_len(v_stickers.clone()), py_int(3)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("sticker は3件までです。"), v_line.get()], &py_nil()));
	}
	if py_truthy(&v_stickers.clone()) {
		if py_truthy(&py_unary_op(0, v_allow_sticker.clone())) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("この送信では sticker を使えません。reply / send で送ってください。"), v_line.get()], &py_nil()));
		}
		let _ = fn_checker_Checker__require_declared(v_self.get(), &[py_str_lit("use_external_stickers"), v_permissions.clone(), v_line.get(), py_str_lit("sticker")], &py_nil());
	}
	for tmp9 in py_iter_of(&v_stickers.clone()) {
		v_expr.set(tmp9);
		v_value_type = fn_checker_Checker__check_expr(v_self.get(), &[v_expr.get(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["sticker", "string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("sticker の後ろにはステッカーか名前・IDが必要です。"), v_line.get()], &py_nil()));
		}
	}
	if py_truthy(&py_bool(py_compare(py_len(v_media_urls.clone()), py_int(5)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("video / gif は合わせて5件までです。"), v_line.get()], &py_nil()));
	}
	if py_truthy(&v_media_urls.clone()) {
		let _ = fn_checker_Checker__require_declared(v_self.get(), &[py_str_lit("embed_links"), v_permissions.clone(), v_line.get(), py_str_lit("video / gif")], &py_nil());
	}
	for tmp10 in py_iter_of(&v_media_urls.clone()) {
		let tmp11 = py_unpack(tmp10, 2);
		v_kind = tmp11[0].clone();
		v_expr.set(tmp11[1].clone());
		v_value_type = fn_checker_Checker__check_expr(v_self.get(), &[v_expr.get(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp13 = String::new();
py_push_str_of(&mut tmp13, &v_kind.clone());
tmp13.push_str(" の後ろにはURLの文字列が必要です。");
py_string(tmp13)
}, v_line.get()], &py_nil()));
		}
		if py_truthy(&{ let tmp14 = py_bool(py_is_instance_named(v_expr.get(), &["Literal"])); if !py_truthy(&tmp14) { tmp14 } else { py_bool(py_is_instance_named(py_get_attr(v_expr.get(), "value"), &["str"])) } }) {
			let _ = fn_checker_Checker__check_media_url(v_self.get(), &[v_kind.clone(), py_get_attr(v_expr.get(), "value"), v_line.get()], &py_nil());
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_media_url(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_kind: PyValue = py_pos(pos, kw, 0, "kind", py_missing());
	let mut v_url: PyValue = py_pos(pos, kw, 1, "url", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 2, "line", py_missing());
	let mut v_path: PyValue = py_nil();
	if py_truthy(&py_unary_op(0, py_starts_with(v_url.clone(), py_str_lit("https://")))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_kind.clone());
tmp2.push_str(" のURLは https:// で始めてください。");
py_string(tmp2)
}, v_line.clone()], &py_nil()));
	}
	v_path = py_lower(py_index(py_split(py_index(py_split(v_url.clone(), py_str_lit("?"), py_int(1), "split"), py_int(0)), py_str_lit("#"), py_int(1), "split"), py_int(0)));
	if py_truthy(&{ let tmp3 = py_bool(py_eq(v_kind.clone(), py_str_lit("video"))); if !py_truthy(&tmp3) { tmp3 } else { py_unary_op(0, py_ends_with(v_path.clone(), py_tuple_of(vec![py_str_lit(".mp4"), py_str_lit(".webm"), py_str_lit(".mov"), py_str_lit(".m4v")]))) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("video のURLは mp4、webm、mov、m4v のどれかで終わるものにしてください。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&{ let tmp4 = py_bool(py_eq(v_kind.clone(), py_str_lit("gif"))); if !py_truthy(&tmp4) { tmp4 } else { py_unary_op(0, { let tmp5 = py_ends_with(v_path.clone(), py_str_lit(".gif")); if py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_bool(py_in(py_str_lit("tenor.com"), v_url.clone())); if py_truthy(&tmp6) { tmp6 } else { py_bool(py_in(py_str_lit("giphy.com"), v_url.clone())) } } } }) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("gif のURLは .gif で終わるか、Tenor / GIPHY のURLにしてください。"), v_line.clone()], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_send_options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_options: PyValue = py_pos(pos, kw, 0, "options", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 5, "line", py_missing());
	let mut v_allow_reference: PyValue = py_kw(kw, "allow_reference", py_missing());
	let mut v_allow_sticker: PyValue = py_kw(kw, "allow_sticker", py_bool(true));
	let mut v_allow_silent: PyValue = py_kw(kw, "allow_silent", py_bool(true));
	let mut v_expr: PyValue = py_nil();
	let mut v_kind: PyValue = py_nil();
	let mut v_reference: PyValue = py_nil();
	let mut v_reference_type: PyValue = py_nil();
	let mut v_target_type: PyValue = py_nil();
	if py_truthy(&py_bool(py_in(py_str_lit("silent"), v_options.clone()))) {
		if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(py_index(v_options.clone(), py_str_lit("silent")), &["bool"])))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("silent は引数を取らない修飾です。そのまま silent と書いてください。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp1 = py_index(v_options.clone(), py_str_lit("silent")); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, v_allow_silent.clone()) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("silent は新規送信でだけ使えます。edit_message と update の編集では通知を抑えられません。"), v_line.clone()], &py_nil()));
		}
	}
	for tmp2 in py_iter_of(&py_dict_get_or(v_options.clone(), py_str_lit("allow_mentions"), || py_list_of(vec![]))) {
		v_kind = tmp2;
		if py_truthy(&py_bool(!py_in(v_kind.clone(), G_CHECKER_MENTION_KINDS.with(|c| c.borrow().clone())))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp4 = String::new();
tmp4.push_str("知らないメンション種別 ");
py_push_str_of(&mut tmp4, &v_kind.clone());
tmp4.push_str(" です。");
py_string(tmp4)
}, fn_errors_suggestion_suffix(py_nil(), &[v_kind.clone(), G_CHECKER_MENTION_KINDS.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("使えるのは users、roles、everyone、replied_user です。")), v_line.clone()], &py_nil()));
		}
	}
	for tmp5 in py_iter_of(&py_dict_get_or(v_options.clone(), py_str_lit("allow_targets"), || py_list_of(vec![]))) {
		v_expr = tmp5;
		v_target_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(v_target_type.clone(), &["member", "user", "role", "mentionable", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("allow_mention の後ろにはメンバー・ユーザー・ロール・mentionable が必要です。"), v_line.clone()], &py_nil()));
		}
	}
	v_reference = py_dict_get(v_options.clone(), py_str_lit("reference"), py_nil());
	if py_truthy(&py_bool(!py_is(v_reference.clone(), py_nil()))) {
		if py_truthy(&py_unary_op(0, v_allow_reference.clone())) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("reply_to は send と、メッセージへの reply でだけ使えます。コマンドや部品の返信には使えません。"), v_line.clone()], &py_nil()));
		}
		v_reference_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_reference.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(v_reference_type.clone(), &["message", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("reply_to の後ろにはメッセージが必要です。"), v_line.clone()], &py_nil()));
		}
	}
	let _ = fn_checker_Checker__check_media_send(v_self.clone(), &[py_builtin("list", &[py_dict_get_or(v_options.clone(), py_str_lit("attachments"), || py_list_of(vec![]))], &py_nil()), py_builtin("list", &[py_dict_get_or(v_options.clone(), py_str_lit("stickers"), || py_list_of(vec![]))], &py_nil()), py_builtin("list", &[py_dict_get_or(v_options.clone(), py_str_lit("media_urls"), || py_list_of(vec![]))], &py_nil()), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone(), v_line.clone()], &py_kw_pairs(&[("allow_sticker", v_allow_sticker.clone())]));
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_purge(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_channel_expr: PyValue = py_pos(pos, kw, 0, "channel_expr", py_missing());
	let mut v_options: PyValue = py_pos(pos, kw, 1, "options", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 2, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 3, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 4, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 5, "guild_only", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 6, "line", py_missing());
	let mut v_channel_type: PyValue = py_nil();
	let mut v_expr: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	let mut v_value_type: PyValue = py_nil();
	let _ = fn_checker_Checker__require_permission(v_self.clone(), &[py_str_lit("purge_messages"), v_permissions.clone(), v_guild_only.clone(), v_context.clone(), v_line.clone()], &py_nil());
	v_channel_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_channel_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	if py_truthy(&py_bool(!py_in_strs(v_channel_type.clone(), &["channel", "unknown"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("purge_messages の最初にはチャンネルが必要です。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&py_bool(!py_in(py_str_lit("limit"), v_options.clone()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("purge_messages には上限が必須です（例: purge_messages channel limit 50）。"), v_line.clone()], &py_nil()));
	}
	for tmp1 in py_iter_of(&py_items(v_options.clone())) {
		let tmp2 = py_unpack(tmp1, 2);
		v_key = tmp2[0].clone();
		v_expr = tmp2[1].clone();
		if py_truthy(&py_bool(!py_in_strs(v_key.clone(), &["limit", "from", "contains", "reason", "before", "after"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp4 = String::new();
tmp4.push_str("purge_messages に ");
py_push_str_of(&mut tmp4, &v_key.clone());
tmp4.push_str(" は書けません。");
py_string(tmp4)
}, v_line.clone()], &py_nil()));
		}
		v_value_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("limit")))) {
			if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["number", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("purge_messages の limit は整数にしてください。"), v_line.clone()], &py_nil()));
			}
			if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Literal"]))) {
				v_value = py_get_attr(v_expr.clone(), "value");
				if py_truthy(&{ let tmp5 = py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["int", "float"]))); if py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_bool(py_is_instance_named(v_value.clone(), &["bool"])); if py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_unary_op(0, py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil()))); if py_truthy(&tmp7) { tmp7 } else { py_unary_op(0, py_bool({ let tmp8 = py_int(1); let tmp9 = v_value.clone(); let tmp10 = py_int(100); py_compare(tmp8.clone(), tmp9.clone()) <= 0 && py_compare(tmp9.clone(), tmp10.clone()) <= 0 })) } } } } } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("purge_messages の limit は1〜100の整数にしてください。"), v_line.clone()], &py_nil()));
				}
			}
		} else {
			if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("from")))) {
				if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["member", "user", "unknown"]))) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("purge_messages の from にはメンバーが必要です。"), v_line.clone()], &py_nil()));
				}
			} else {
				if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["contains", "reason"]))) {
					if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["string", "unknown"]))) {
						return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp12 = String::new();
tmp12.push_str("purge_messages の ");
py_push_str_of(&mut tmp12, &v_key.clone());
tmp12.push_str(" は文字列にしてください。");
py_string(tmp12)
}, v_line.clone()], &py_nil()));
					}
					if py_truthy(&{ let tmp13 = py_bool(py_eq(v_key.clone(), py_str_lit("contains"))); if !py_truthy(&tmp13) { tmp13 } else { { let tmp14 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), py_nil())); if !py_truthy(&tmp14) { tmp14 } else { py_bool(!py_in(py_str_lit("message_content"), py_get_attr(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), "intents"))) } } } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("purge_messages の contains には bot 宣言の intents に message_content が必要です。"), v_line.clone()], &py_nil()));
					}
				} else {
					if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["before", "after"]))) {
						if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["message", "unknown"]))) {
							return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp16 = String::new();
tmp16.push_str("purge_messages の ");
py_push_str_of(&mut tmp16, &v_key.clone());
tmp16.push_str(" にはメッセージが必要です。");
py_string(tmp16)
}, v_line.clone()], &py_nil()));
						}
					}
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_payload(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_payload: PyValue = py_pos(pos, kw, 0, "payload", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_nil()));
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_bool(false));
	let mut v_ephemeral: PyValue = py_kw(kw, "ephemeral", py_bool(false));
	let mut v_allow_poll: PyValue = py_kw(kw, "allow_poll", py_bool(true));
	let mut v_allow_reference: PyValue = py_kw(kw, "allow_reference", py_bool(true));
	let mut v_allow_sticker: PyValue = py_kw(kw, "allow_sticker", py_bool(true));
	let mut v_allow_clear: PyValue = py_kw(kw, "allow_clear", py_bool(false));
	let mut v_allow_silent: PyValue = py_kw(kw, "allow_silent", py_bool(true));
	let mut v_button: PyValue = py_nil();
	let mut v_embed: PyValue = py_nil();
	let mut v_page: PyValue = py_nil();
	let mut v_rows: PyValue = py_nil();
	let mut v_seen_components: PyValue = py_nil();
	let mut v_select: PyValue = py_nil();
	if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.clone(), "content"), py_nil()))) {
		let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_payload.clone(), "content"), v_scope.clone(), v_context.clone(), py_str_lit("content"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_payload.clone(), "embeds")), py_int(10)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("embed は10件までです。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	for tmp1 in py_iter_of(&py_get_attr(v_payload.clone(), "embeds")) {
		v_embed = tmp1;
		let _ = fn_checker_Checker__check_embed(v_self.clone(), &[v_embed.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_payload.clone(), "buttons")), py_int(25)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("button は25件までです。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_payload.clone(), "selects")), py_int(5)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("select は5件までです。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp2 = py_get_attr(v_payload.clone(), "pages"); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_bool(!py_is(py_get_attr(v_payload.clone(), "content"), py_nil())); if py_truthy(&tmp3) { tmp3 } else { py_get_attr(v_payload.clone(), "embeds") } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("pages と content / embed は同じ返信に書けません。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp4 = py_get_attr(v_payload.clone(), "pages"); if !py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_get_attr(v_payload.clone(), "buttons"); if py_truthy(&tmp5) { tmp5 } else { py_get_attr(v_payload.clone(), "selects") } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("pages と buttons / select は同じ返信に書けません。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.clone(), "layout"), py_nil()))) {
		if py_truthy(&{ let tmp6 = py_bool(!py_is(py_get_attr(v_payload.clone(), "content"), py_nil())); if py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_get_attr(v_payload.clone(), "embeds"); if py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_get_attr(v_payload.clone(), "pages"); if py_truthy(&tmp8) { tmp8 } else { { let tmp9 = py_get_attr(v_payload.clone(), "buttons"); if py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_get_attr(v_payload.clone(), "selects"); if py_truthy(&tmp10) { tmp10 } else { py_bool(!py_is(py_get_attr(v_payload.clone(), "poll"), py_nil())) } } } } } } } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("layout と content / embed / pages / buttons / select / poll は同じ返信に書けません。ボタンと選択メニューは layout の action_row の中へ書いてください。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
		}
		let _ = fn_checker_Checker__check_layout(v_self.clone(), &[py_get_attr(v_payload.clone(), "layout"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	}
	if py_truthy(&{ let tmp11 = py_get_attr(v_payload.clone(), "pages"); if !py_truthy(&tmp11) { tmp11 } else { { let tmp12 = py_get_attr(v_payload.clone(), "attachments"); if py_truthy(&tmp12) { tmp12 } else { { let tmp13 = py_get_attr(v_payload.clone(), "stickers"); if py_truthy(&tmp13) { tmp13 } else { py_get_attr(v_payload.clone(), "media_urls") } } } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("pages と attach / sticker / video / gif は同じ返信に書けません。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp14 = py_bool(!py_is(py_get_attr(v_payload.clone(), "layout"), py_nil())); if !py_truthy(&tmp14) { tmp14 } else { { let tmp15 = py_get_attr(v_payload.clone(), "stickers"); if py_truthy(&tmp15) { tmp15 } else { py_get_attr(v_payload.clone(), "media_urls") } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("layout と sticker / video / gif は同じ返信に書けません。attach は書けます。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp16 = py_bool(!py_is(py_get_attr(v_payload.clone(), "poll"), py_nil())); if !py_truthy(&tmp16) { tmp16 } else { { let tmp17 = py_get_attr(v_payload.clone(), "attachments"); if py_truthy(&tmp17) { tmp17 } else { { let tmp18 = py_get_attr(v_payload.clone(), "stickers"); if py_truthy(&tmp18) { tmp18 } else { py_get_attr(v_payload.clone(), "media_urls") } } } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll と attach / sticker / video / gif は同じ返信に書けません。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp19 = py_get_attr(v_payload.clone(), "clear_attachments"); if !py_truthy(&tmp19) { tmp19 } else { py_unary_op(0, v_allow_clear.clone()) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("clear_attachments は edit_message と update でだけ書けます。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp20 = py_get_attr(v_payload.clone(), "clear_attachments"); if !py_truthy(&tmp20) { tmp20 } else { py_get_attr(v_payload.clone(), "attachments") } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("clear_attachments と attach は同時に書けません。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	let _ = fn_checker_Checker__check_media_send(v_self.clone(), &[py_get_attr(v_payload.clone(), "attachments"), py_get_attr(v_payload.clone(), "stickers"), py_get_attr(v_payload.clone(), "media_urls"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone(), py_get_attr(v_payload.clone(), "line")], &py_kw_pairs(&[("allow_sticker", v_allow_sticker.clone())]));
	if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.clone(), "poll"), py_nil()))) {
		if py_truthy(&py_unary_op(0, v_allow_poll.clone())) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll は reply / followup / send / send_dm でだけ使えます。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
		}
		if py_truthy(&v_ephemeral.clone()) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll は ephemeral 返信には使えません。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp21 = py_get_attr(v_payload.clone(), "embeds"); if py_truthy(&tmp21) { tmp21 } else { { let tmp22 = py_get_attr(v_payload.clone(), "pages"); if py_truthy(&tmp22) { tmp22 } else { { let tmp23 = py_get_attr(v_payload.clone(), "buttons"); if py_truthy(&tmp23) { tmp23 } else { py_get_attr(v_payload.clone(), "selects") } } } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll と embed / pages / buttons / select は同じ返信に書けません。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
		}
		let _ = fn_checker_Checker__check_poll(v_self.clone(), &[py_get_attr(v_payload.clone(), "poll"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	}
	let _ = fn_checker_Checker__check_send_options(v_self.clone(), &[py_dict_of(vec![py_str_lit("allow_mentions"), py_get_attr(v_payload.clone(), "allow_mentions"), py_str_lit("allow_targets"), py_get_attr(v_payload.clone(), "allow_targets"), py_str_lit("reference"), py_get_attr(v_payload.clone(), "reference"), py_str_lit("silent"), py_bool(py_truthy(&py_get_attr(v_payload.clone(), "silent")))]), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone(), py_get_attr(v_payload.clone(), "line")], &py_kw_pairs(&[("allow_reference", v_allow_reference.clone()), ("allow_silent", v_allow_silent.clone())]));
	if py_truthy(&{ let tmp24 = py_bool(!py_is(py_get_attr(v_payload.clone(), "timeout"), py_nil())); if !py_truthy(&tmp24) { tmp24 } else { py_unary_op(0, py_bool({ let tmp25 = py_int(1); let tmp26 = py_get_attr(v_payload.clone(), "timeout"); let tmp27 = py_int(86400); py_compare(tmp25.clone(), tmp26.clone()) <= 0 && py_compare(tmp26.clone(), tmp27.clone()) <= 0 })) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("timeout は1〜86400秒にしてください。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	v_seen_components = py_builtin("set", &[], &py_nil());
	for tmp28 in py_iter_of(&py_get_attr(v_payload.clone(), "buttons")) {
		v_button = tmp28;
		let _ = fn_checker_Checker__check_button(v_self.clone(), &[v_button.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone(), v_seen_components.clone()], &py_nil());
	}
	for tmp29 in py_iter_of(&py_get_attr(v_payload.clone(), "selects")) {
		v_select = tmp29;
		let _ = fn_checker_Checker__check_select(v_self.clone(), &[v_select.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone(), v_seen_components.clone()], &py_nil());
	}
	if py_truthy(&py_bool(py_compare(py_bin_op(0, py_len(py_get_attr(v_payload.clone(), "buttons")), py_len(py_get_attr(v_payload.clone(), "selects"))), py_int(25)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("button と select は合わせて25件までです。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	v_rows = py_bin_op(0, py_len(py_get_attr(v_payload.clone(), "selects")), { if py_truthy(&py_get_attr(v_payload.clone(), "buttons")) { py_bin_op(4, py_bin_op(0, py_len(py_get_attr(v_payload.clone(), "buttons")), py_int(4)), py_int(5)) } else { py_int(0) } });
	if py_truthy(&py_bool(py_compare(v_rows.clone(), py_int(5)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("button と select は合わせて5行までです（selectは1行、buttonは5件で1行）。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_get_attr(v_payload.clone(), "pages")) {
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_payload.clone(), "pages")), py_int(25)) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("page は25件までです。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
		}
		for tmp30 in py_iter_of(&py_get_attr(v_payload.clone(), "pages")) {
			v_page = tmp30;
			if py_truthy(&{ let tmp31 = py_bool(py_is(py_get_attr(v_page.clone(), "content"), py_nil())); if !py_truthy(&tmp31) { tmp31 } else { py_unary_op(0, py_get_attr(v_page.clone(), "embeds")) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("page には content か embed が必要です。"), py_get_attr(v_page.clone(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(!py_is(py_get_attr(v_page.clone(), "content"), py_nil()))) {
				let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_page.clone(), "content"), v_scope.clone(), v_context.clone(), py_str_lit("content"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			}
			if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_page.clone(), "embeds")), py_int(10)) > 0)) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("embed は10件までです。"), py_get_attr(v_page.clone(), "line")], &py_nil()));
			}
			for tmp32 in py_iter_of(&py_get_attr(v_page.clone(), "embeds")) {
				v_embed = tmp32;
				let _ = fn_checker_Checker__check_embed(v_self.clone(), &[v_embed.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			}
		}
	}
	if py_truthy(&{ let tmp33 = py_bool(py_is(py_get_attr(v_payload.clone(), "content"), py_nil())); if !py_truthy(&tmp33) { tmp33 } else { { let tmp34 = py_unary_op(0, py_get_attr(v_payload.clone(), "embeds")); if !py_truthy(&tmp34) { tmp34 } else { { let tmp35 = py_unary_op(0, py_get_attr(v_payload.clone(), "pages")); if !py_truthy(&tmp35) { tmp35 } else { { let tmp36 = py_unary_op(0, py_get_attr(v_payload.clone(), "buttons")); if !py_truthy(&tmp36) { tmp36 } else { { let tmp37 = py_unary_op(0, py_get_attr(v_payload.clone(), "selects")); if !py_truthy(&tmp37) { tmp37 } else { { let tmp38 = py_bool(py_is(py_get_attr(v_payload.clone(), "layout"), py_nil())); if !py_truthy(&tmp38) { tmp38 } else { { let tmp39 = py_bool(py_is(py_get_attr(v_payload.clone(), "poll"), py_nil())); if !py_truthy(&tmp39) { tmp39 } else { { let tmp40 = py_unary_op(0, py_get_attr(v_payload.clone(), "attachments")); if !py_truthy(&tmp40) { tmp40 } else { { let tmp41 = py_unary_op(0, py_get_attr(v_payload.clone(), "stickers")); if !py_truthy(&tmp41) { tmp41 } else { { let tmp42 = py_unary_op(0, py_get_attr(v_payload.clone(), "media_urls")); if !py_truthy(&tmp42) { tmp42 } else { py_unary_op(0, py_get_attr(v_payload.clone(), "clear_attachments")) } } } } } } } } } } } } } } } } } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("返信ブロックが空です。"), py_get_attr(v_payload.clone(), "line")], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_button(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_button: PyValue = py_pos(pos, kw, 0, "button", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_missing());
	let mut v_seen: PyValue = py_pos(pos, kw, 5, "seen", py_missing());
	if py_truthy(&py_bool(py_in(py_get_attr(v_button.clone(), "id"), v_seen.clone()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp2 = String::new();
tmp2.push_str("ボタン ");
py_push_str_of(&mut tmp2, &py_get_attr(v_button.clone(), "id"));
tmp2.push_str(" が重なっています。");
py_string(tmp2)
}, py_get_attr(v_button.clone(), "line")], &py_nil()));
	}
	let _ = py_add(v_seen.clone(), py_get_attr(v_button.clone(), "id"));
	let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_button.clone(), "label"), v_scope.clone(), v_context.clone(), py_str_lit("button のラベル"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	if py_truthy(&py_bool(!py_in_strs(py_get_attr(v_button.clone(), "style"), &["primary", "secondary", "success", "danger", "link"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("button の style は primary、secondary、success、danger、link のどれかです。"), py_get_attr(v_button.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_button.clone(), "style"), py_str_lit("link")))) {
		if py_truthy(&py_bool(py_is(py_get_attr(v_button.clone(), "url"), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("link ボタンには url が必要です。"), py_get_attr(v_button.clone(), "line")], &py_nil()));
		}
		let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_button.clone(), "url"), v_scope.clone(), v_context.clone(), py_str_lit("url"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		let _ = fn_checker_Checker__check_url(v_self.clone(), &[py_get_attr(v_button.clone(), "url"), py_get_attr(v_button.clone(), "line"), py_str_lit("link ボタンの url")], &py_nil());
		if py_truthy(&py_get_attr(v_button.clone(), "persistent")) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("link ボタンに persistent は書けません。"), py_get_attr(v_button.clone(), "line")], &py_nil()));
		}
	} else {
		if py_truthy(&py_bool(!py_is(py_get_attr(v_button.clone(), "url"), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("url は link ボタンだけに書けます。"), py_get_attr(v_button.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_button.clone(), "emoji"), py_nil()))) {
		let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_button.clone(), "emoji"), v_scope.clone(), v_context.clone(), py_str_lit("emoji"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	}
	if py_truthy(&py_get_attr(v_button.clone(), "persistent")) {
		let _ = fn_checker_Checker__require_literal(v_self.clone(), &[py_get_attr(v_button.clone(), "label"), py_get_attr(v_button.clone(), "line"), py_str_lit("persistent ボタンのラベル")], &py_nil());
		if py_truthy(&py_bool(!py_is(py_get_attr(v_button.clone(), "emoji"), py_nil()))) {
			let _ = fn_checker_Checker__require_literal(v_self.clone(), &[py_get_attr(v_button.clone(), "emoji"), py_get_attr(v_button.clone(), "line"), py_str_lit("persistent ボタンの emoji")], &py_nil());
		}
	}
	let _ = py_append(py_index(py_get_attr(v_self.clone(), "component_ids"), py_str_lit("button")), py_tuple_of(vec![py_get_attr(v_button.clone(), "id"), py_get_attr(v_button.clone(), "line"), py_bool(!py_eq(py_get_attr(v_button.clone(), "style"), py_str_lit("link")))]));
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_select(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_select: PyValue = py_pos(pos, kw, 0, "select", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_missing());
	let mut v_seen: PyValue = py_pos(pos, kw, 5, "seen", py_missing());
	let mut v_channel_type: PyValue = py_nil();
	let mut v_default_type: PyValue = py_nil();
	let mut v_defaults: PyValue = py_nil();
	let mut v_expected: PyValue = py_nil();
	if py_truthy(&py_bool(py_in(py_get_attr(v_select.clone(), "id"), v_seen.clone()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp2 = String::new();
tmp2.push_str("選択メニュー ");
py_push_str_of(&mut tmp2, &py_get_attr(v_select.clone(), "id"));
tmp2.push_str(" が重なっています。");
py_string(tmp2)
}, py_get_attr(v_select.clone(), "line")], &py_nil()));
	}
	let _ = py_add(v_seen.clone(), py_get_attr(v_select.clone(), "id"));
	if py_truthy(&py_bool(!py_in(py_get_attr(v_select.clone(), "kind"), G_CHECKER_SELECT_KINDS.with(|c| c.borrow().clone())))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("select の種類は user、role、channel、mentionable のどれかです（文字列選択は種類を書きません）。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
	}
	let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_select.clone(), "placeholder"), v_scope.clone(), v_context.clone(), py_str_lit("placeholder"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	if py_truthy(&{ let tmp6 = py_unary_op(0, py_bool({ let tmp3 = py_int(0); let tmp4 = py_get_attr(v_select.clone(), "min_values"); let tmp5 = py_int(25); py_compare(tmp3.clone(), tmp4.clone()) <= 0 && py_compare(tmp4.clone(), tmp5.clone()) <= 0 })); if py_truthy(&tmp6) { tmp6 } else { py_unary_op(0, py_bool({ let tmp7 = py_int(1); let tmp8 = py_get_attr(v_select.clone(), "max_values"); let tmp9 = py_int(25); py_compare(tmp7.clone(), tmp8.clone()) <= 0 && py_compare(tmp8.clone(), tmp9.clone()) <= 0 })) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_values と max_values の範囲が正しくありません。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(py_get_attr(v_select.clone(), "min_values"), py_get_attr(v_select.clone(), "max_values")) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("min_values が max_values より大きくなっています。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_select.clone(), "kind"), py_str_lit("string")))) {
		if py_truthy(&py_get_attr(v_select.clone(), "channel_types")) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("channel_types は channel 選択だけに書けます。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
		}
		let _ = fn_checker_Checker__check_select_options(v_self.clone(), &[py_get_attr(v_select.clone(), "options"), py_get_attr(v_select.clone(), "line"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_kw_pairs(&[("persistent", py_get_attr(v_select.clone(), "persistent"))]));
		if py_truthy(&py_bool(py_compare(py_get_attr(v_select.clone(), "max_values"), py_len(py_get_attr(v_select.clone(), "options"))) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("max_values は option の件数以下にしてください。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
		}
		v_defaults = {
let tmp2 = py_get_attr(v_select.clone(), "options");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_o = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_o.set(tmp3);
	if !py_truthy(&py_get_attr(v_o.get(), "default")) { continue; }
	tmp1_out.push(v_o.get());
}
py_list_of(tmp1_out)
};
		if py_truthy(&{ let tmp10 = py_bool(!py_is(py_get_attr(v_select.clone(), "default"), py_nil())); if !py_truthy(&tmp10) { tmp10 } else { v_defaults.clone() } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("select の default と option の default はどちらかだけ書いてください。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_compare(py_len(v_defaults.clone()), py_get_attr(v_select.clone(), "max_values")) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("default の option が max_values を超えています。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
		}
	} else {
		if py_truthy(&py_get_attr(v_select.clone(), "options")) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("対象を選ぶ選択メニューに option は書けません。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_select.clone(), "kind"), py_str_lit("channel")))) {
			for tmp11 in py_iter_of(&py_get_attr(v_select.clone(), "channel_types")) {
				v_channel_type = tmp11;
				if py_truthy(&py_bool(!py_in(v_channel_type.clone(), G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())))) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, py_bin_op(0, py_bin_op(0, {
let mut tmp13 = String::new();
tmp13.push_str("知らないチャンネルの種類 ");
py_push_str_of(&mut tmp13, &v_channel_type.clone());
tmp13.push_str(" です。");
py_string(tmp13)
}, fn_errors_suggestion_suffix(py_nil(), &[v_channel_type.clone(), G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("使えるのは ")), py_join(py_str_lit("、"), py_builtin("sorted", &[G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())], &py_nil()))), py_str_lit(" です。")), py_get_attr(v_select.clone(), "line")], &py_nil()));
				}
			}
		} else {
			if py_truthy(&py_get_attr(v_select.clone(), "channel_types")) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("channel_types は channel 選択だけに書けます。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
			}
		}
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_select.clone(), "default"), py_nil()))) {
		v_default_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_select.clone(), "default"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		v_expected = py_index(py_dict_of(vec![py_str_lit("string"), py_set_of(vec![py_str_lit("string"), py_str_lit("list")]), py_str_lit("user"), py_set_of(vec![py_str_lit("member"), py_str_lit("user"), py_str_lit("list")]), py_str_lit("role"), py_set_of(vec![py_str_lit("role"), py_str_lit("list")]), py_str_lit("channel"), py_set_of(vec![py_str_lit("channel"), py_str_lit("list")]), py_str_lit("mentionable"), py_set_of(vec![py_str_lit("mentionable"), py_str_lit("member"), py_str_lit("user"), py_str_lit("role"), py_str_lit("list")])]), py_get_attr(v_select.clone(), "kind"));
		if py_truthy(&py_bool(!py_in(v_default_type.clone(), py_bin_op(8, v_expected.clone(), py_set_of(vec![py_str_lit("unknown")]))))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("select の default の型が選択の種類と合っていません。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_get_attr(v_select.clone(), "persistent")) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("persistent select に default は書けません（再起動後に復元できないためです）。"), py_get_attr(v_select.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_get_attr(v_select.clone(), "persistent")) {
		let _ = fn_checker_Checker__require_literal(v_self.clone(), &[py_get_attr(v_select.clone(), "placeholder"), py_get_attr(v_select.clone(), "line"), py_str_lit("persistent select の placeholder")], &py_nil());
	}
	let _ = py_append(py_index(py_get_attr(v_self.clone(), "component_ids"), py_str_lit("select")), py_tuple_of(vec![py_get_attr(v_select.clone(), "id"), py_get_attr(v_select.clone(), "line"), py_bool(true)]));
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_select_options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_options: PyValue = py_pos(pos, kw, 0, "options", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 2, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 3, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 4, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 5, "guild_only", py_missing());
	let mut v_persistent: PyValue = py_kw(kw, "persistent", py_missing());
	let mut v_expr: PyValue = py_nil();
	let mut v_option: PyValue = py_nil();
	let mut v_seen_values: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	let mut v_what: PyValue = py_nil();
	if py_truthy(&py_unary_op(0, py_bool({ let tmp1 = py_int(1); let tmp2 = py_len(v_options.clone()); let tmp3 = py_int(25); py_compare(tmp1.clone(), tmp2.clone()) <= 0 && py_compare(tmp2.clone(), tmp3.clone()) <= 0 }))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("select の option は1〜25件にしてください。"), v_line.clone()], &py_nil()));
	}
	v_seen_values = py_builtin("set", &[], &py_nil());
	for tmp4 in py_iter_of(&v_options.clone()) {
		v_option = tmp4;
		if py_truthy(&v_scope.clone()) {
			let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_option.clone(), "value"), v_scope.clone(), v_context.clone(), py_str_lit("option の値"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_option.clone(), "label"), v_scope.clone(), v_context.clone(), py_str_lit("option のラベル"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			if py_truthy(&py_bool(!py_is(py_get_attr(v_option.clone(), "description"), py_nil()))) {
				let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_option.clone(), "description"), v_scope.clone(), v_context.clone(), py_str_lit("option の説明"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			}
			if py_truthy(&py_bool(!py_is(py_get_attr(v_option.clone(), "emoji"), py_nil()))) {
				let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_option.clone(), "emoji"), v_scope.clone(), v_context.clone(), py_str_lit("emoji"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			}
		} else {
			for tmp5 in py_iter_of(&py_tuple_of(vec![py_tuple_of(vec![py_get_attr(v_option.clone(), "value"), py_str_lit("値")]), py_tuple_of(vec![py_get_attr(v_option.clone(), "label"), py_str_lit("ラベル")]), py_tuple_of(vec![py_get_attr(v_option.clone(), "description"), py_str_lit("説明")]), py_tuple_of(vec![py_get_attr(v_option.clone(), "emoji"), py_str_lit("emoji")])])) {
				let tmp6 = py_unpack(tmp5, 2);
				v_expr = tmp6[0].clone();
				v_what = tmp6[1].clone();
				if py_truthy(&{ let tmp7 = py_bool(!py_is(v_expr.clone(), py_nil())); if !py_truthy(&tmp7) { tmp7 } else { py_unary_op(0, py_bool(py_is_instance_named(v_expr.clone(), &["Literal"]))) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp9 = String::new();
tmp9.push_str("モーダルの option の");
py_push_str_of(&mut tmp9, &v_what.clone());
tmp9.push_str("は固定の文字列にしてください。");
py_string(tmp9)
}, py_get_attr(v_option.clone(), "line")], &py_nil()));
				}
			}
		}
		if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_option.clone(), "value"), &["Literal"]))) {
			v_value = py_to_str_value(py_get_attr(py_get_attr(v_option.clone(), "value"), "value"));
			if py_truthy(&py_bool(py_in(v_value.clone(), v_seen_values.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("select の option の値が重なっています。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen_values.clone(), v_value.clone());
			if py_truthy(&py_bool(py_compare(py_len(v_value.clone()), py_int(100)) > 0)) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("option の値は100文字以内にしてください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
			}
		}
		if py_truthy(&{ let tmp10 = py_bool(py_is_instance_named(py_get_attr(v_option.clone(), "label"), &["Literal"])); if !py_truthy(&tmp10) { tmp10 } else { py_bool(py_compare(py_len(py_to_str_value(py_get_attr(py_get_attr(v_option.clone(), "label"), "value"))), py_int(100)) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("option のラベルは100文字以内にしてください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		if py_truthy(&v_persistent.clone()) {
			for tmp11 in py_iter_of(&py_tuple_of(vec![py_tuple_of(vec![py_get_attr(v_option.clone(), "value"), py_str_lit("値")]), py_tuple_of(vec![py_get_attr(v_option.clone(), "label"), py_str_lit("ラベル")]), py_tuple_of(vec![py_get_attr(v_option.clone(), "description"), py_str_lit("説明")]), py_tuple_of(vec![py_get_attr(v_option.clone(), "emoji"), py_str_lit("emoji")])])) {
				let tmp12 = py_unpack(tmp11, 2);
				v_expr = tmp12[0].clone();
				v_what = tmp12[1].clone();
				if py_truthy(&py_bool(!py_is(v_expr.clone(), py_nil()))) {
					let _ = fn_checker_Checker__require_literal(v_self.clone(), &[v_expr.clone(), py_get_attr(v_option.clone(), "line"), {
let mut tmp14 = String::new();
tmp14.push_str("persistent select の option の");
py_push_str_of(&mut tmp14, &v_what.clone());
py_string(tmp14)
}], &py_nil());
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_poll(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_poll: PyValue = py_pos(pos, kw, 0, "poll", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_missing());
	let mut v_duration_type: PyValue = py_nil();
	let mut v_emoji: PyValue = py_nil();
	let mut v_line: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	if py_truthy(&{ let tmp1 = py_bool(!py_in(py_str_lit("send_polls"), v_permissions.clone())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str_lit("administrator"), v_permissions.clone())) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll には permission send_polls（投票の作成）か bot_permission send_polls の宣言が必要です。"), py_get_attr(v_poll.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_is(py_get_attr(v_poll.clone(), "question"), py_nil()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll には question が必要です。"), py_get_attr(v_poll.clone(), "line")], &py_nil()));
	}
	let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_poll.clone(), "question"), v_scope.clone(), v_context.clone(), py_str_lit("poll の question"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	if py_truthy(&{ let tmp2 = py_bool(py_is_instance_named(py_get_attr(v_poll.clone(), "question"), &["Literal"])); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op(0, py_bool({ let tmp3 = py_int(1); let tmp4 = py_len(py_to_str_value(py_get_attr(py_get_attr(v_poll.clone(), "question"), "value"))); let tmp5 = py_int(300); py_compare(tmp3.clone(), tmp4.clone()) <= 0 && py_compare(tmp4.clone(), tmp5.clone()) <= 0 })) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll の question は1〜300文字にしてください。"), py_get_attr(v_poll.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_unary_op(0, py_bool({ let tmp6 = py_int(2); let tmp7 = py_len(py_get_attr(v_poll.clone(), "answers")); let tmp8 = py_int(10); py_compare(tmp6.clone(), tmp7.clone()) <= 0 && py_compare(tmp7.clone(), tmp8.clone()) <= 0 }))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll の answer は2〜10件にしてください。"), py_get_attr(v_poll.clone(), "line")], &py_nil()));
	}
	for tmp9 in py_iter_of(&py_get_attr(v_poll.clone(), "answers")) {
		let tmp10 = py_unpack(tmp9, 3);
		v_text = tmp10[0].clone();
		v_emoji = tmp10[1].clone();
		v_line = tmp10[2].clone();
		let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[v_text.clone(), v_scope.clone(), v_context.clone(), py_str_lit("poll の answer"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&{ let tmp11 = py_bool(py_is_instance_named(v_text.clone(), &["Literal"])); if !py_truthy(&tmp11) { tmp11 } else { py_unary_op(0, py_bool({ let tmp12 = py_int(1); let tmp13 = py_len(py_to_str_value(py_get_attr(v_text.clone(), "value"))); let tmp14 = py_int(55); py_compare(tmp12.clone(), tmp13.clone()) <= 0 && py_compare(tmp13.clone(), tmp14.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll の answer は1〜55文字にしてください。"), v_line.clone()], &py_nil()));
		}
		if py_truthy(&py_bool(!py_is(v_emoji.clone(), py_nil()))) {
			let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[v_emoji.clone(), v_scope.clone(), v_context.clone(), py_str_lit("poll の emoji"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		}
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_poll.clone(), "duration_hours"), py_nil()))) {
		v_duration_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_poll.clone(), "duration_hours"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(v_duration_type.clone(), &["number", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll の duration は数値にしてください。"), py_get_attr(v_poll.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_poll.clone(), "duration_hours"), &["Literal"]))) {
			v_value = py_get_attr(py_get_attr(v_poll.clone(), "duration_hours"), "value");
			if py_truthy(&{ let tmp15 = py_unary_op(0, py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil()))); if py_truthy(&tmp15) { tmp15 } else { py_unary_op(0, py_bool({ let tmp16 = py_int(1); let tmp17 = v_value.clone(); let tmp18 = py_int(768); py_compare(tmp16.clone(), tmp17.clone()) <= 0 && py_compare(tmp17.clone(), tmp18.clone()) <= 0 })) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("poll の期間は1〜768時間（32日）にしてください。"), py_get_attr(v_poll.clone(), "line")], &py_nil()));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_layout(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let mut v_layout: PyValue = py_pos(pos, kw, 0, "layout", py_missing());
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_accessory = PyCell::new(py_nil());
	let v_count = PyCell::new(py_nil());
	let mut v_entry: PyValue = py_nil();
	let v_item = PyCell::new(py_nil());
	let v_persistent_layout = PyCell::new(py_nil());
	let mut v_scan: PyValue = py_nil();
	let v_seen_buttons = PyCell::new(py_nil());
	let v_seen_selects = PyCell::new(py_nil());
	let v_text_total = PyCell::new(py_nil());
	let v_walk = PyCell::new(py_nil());
	if py_truthy(&py_unary_op(0, py_get_attr(v_layout.clone(), "items"))) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("layout が空です。"), py_get_attr(v_layout.clone(), "line")], &py_nil()));
	}
	v_seen_buttons.set(py_builtin("set", &[], &py_nil()));
	v_seen_selects.set(py_builtin("set", &[], &py_nil()));
	v_count.set(py_int(0));
	v_text_total.set(py_int(0));
	v_persistent_layout.set(py_bool(false));
	v_scan = py_builtin("list", &[py_get_attr(v_layout.clone(), "items")], &py_nil());
	while py_truthy(&v_scan.clone()) {
		v_entry = py_pop(v_scan.clone(), 0, py_nil(), py_nil());
		let _ = py_extend(v_scan.clone(), py_get_attr(v_entry.clone(), "children"));
		v_accessory.set(py_get_attr_or(v_entry.clone(), "accessory", || py_nil()));
		if py_truthy(&{ let tmp1 = py_bool(!py_is(v_accessory.get(), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_has_attr(&v_accessory.get(), "persistent")) } }) {
			v_persistent_layout.set({ let tmp2 = v_persistent_layout.get(); if py_truthy(&tmp2) { tmp2 } else { py_bool(py_truthy(&py_get_attr(v_accessory.get(), "persistent"))) } });
		} else {
			if py_truthy(&py_bool(!py_is(v_accessory.get(), py_nil()))) {
				let _ = py_append(v_scan.clone(), v_accessory.get());
			}
		}
		v_persistent_layout.set({ let tmp3 = v_persistent_layout.get(); if py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_builtin("any", &[{
let tmp2 = py_get_attr(v_entry.clone(), "buttons");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_b = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_b.set(tmp3);
	tmp1_out.push(py_get_attr(v_b.get(), "persistent"));
}
py_list_of(tmp1_out)
}], &py_nil()); if py_truthy(&tmp4) { tmp4 } else { py_builtin("any", &[{
let tmp2 = py_get_attr(v_entry.clone(), "selects");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_sel = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_sel.set(tmp3);
	tmp1_out.push(py_get_attr(v_sel.get(), "persistent"));
}
py_list_of(tmp1_out)
}], &py_nil()) } } } });
	}
	v_walk.set({
let v_accessory = v_accessory.clone();
let v_context = v_context.clone();
let v_count = v_count.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_persistent_layout = v_persistent_layout.clone();
let v_scope = v_scope.clone();
let v_seen_buttons = v_seen_buttons.clone();
let v_seen_selects = v_seen_selects.clone();
let v_self = v_self.clone();
let v_text_total = v_text_total.clone();
let v_walk = v_walk.clone();
py_func_closure("walk", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_item: PyValue = py_pos(pos, kw, 0, "item", py_missing());
let mut v_inside_container: PyValue = py_pos(pos, kw, 1, "inside_container", py_missing());
let mut v_button: PyValue = py_nil();
let mut v_child: PyValue = py_nil();
let mut v_color: PyValue = py_nil();
let mut v_description: PyValue = py_nil();
let mut v_select: PyValue = py_nil();
v_count.set(py_aug_op(0, v_count.get(), py_int(1)));
if py_truthy(&py_bool(py_eq(py_get_attr(v_item.clone(), "kind"), py_str_lit("container")))) {
	if py_truthy(&v_inside_container.clone()) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("container の中に container は書けません。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
	}
	v_color = py_dict_get(py_get_attr(v_item.clone(), "options"), py_str_lit("color"), py_nil());
	if py_truthy(&{ let tmp1 = py_bool(!py_is(v_color.clone(), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { v_persistent_layout.get() } }) {
		let _ = fn_checker_Checker__require_literal(v_self.get(), &[v_color.clone(), py_get_attr(v_item.clone(), "line"), py_str_lit("persistent layout の color")], &py_nil());
	}
	if py_truthy(&py_bool(!py_is(v_color.clone(), py_nil()))) {
		let _ = fn_checker_Checker__check_text_expr(v_self.get(), &[v_color.clone(), v_scope.get(), v_context.get(), py_str_lit("container の color"), v_permissions.get(), v_guild_only.get()], &py_nil());
		if py_truthy(&{ let tmp2 = py_bool(py_is_instance_named(v_color.clone(), &["Literal"])); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op(0, py_call(py_module_attr_lit("re", "fullmatch"), &[py_str_lit("#[0-9A-Fa-f]{6}"), py_to_str_value(py_get_attr(v_color.clone(), "value"))], &py_nil())) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("color は #RRGGBB の形で書いてください。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&py_unary_op(0, py_get_attr(v_item.clone(), "children"))) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("container が空です。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
	}
	for tmp3 in py_iter_of(&py_get_attr(v_item.clone(), "children")) {
		v_child = tmp3;
		let _ = py_call(v_walk.get(), &[v_child.clone(), py_bool(true)], &py_nil());
	}
} else {
	if py_truthy(&py_bool(py_eq(py_get_attr(v_item.clone(), "kind"), py_str_lit("text")))) {
		if py_truthy(&v_persistent_layout.get()) {
			let _ = fn_checker_Checker__require_literal(v_self.get(), &[py_get_attr(v_item.clone(), "value"), py_get_attr(v_item.clone(), "line"), py_str_lit("persistent layout の text")], &py_nil());
		}
		let _ = fn_checker_Checker__check_text_expr(v_self.get(), &[py_get_attr(v_item.clone(), "value"), v_scope.get(), v_context.get(), py_str_lit("layout の text"), v_permissions.get(), v_guild_only.get()], &py_nil());
		if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_item.clone(), "value"), &["Literal"]))) {
			v_text_total.set(py_aug_op(0, v_text_total.get(), py_len(py_to_str_value(py_get_attr(py_get_attr(v_item.clone(), "value"), "value")))));
		}
	} else {
		if py_truthy(&py_bool(py_eq(py_get_attr(v_item.clone(), "kind"), py_str_lit("separator")))) {
		} else {
			if py_truthy(&py_bool(py_eq(py_get_attr(v_item.clone(), "kind"), py_str_lit("section")))) {
				if py_truthy(&py_unary_op(0, py_bool({ let tmp4 = py_int(1); let tmp5 = py_len(py_get_attr(v_item.clone(), "children")); let tmp6 = py_int(3); py_compare(tmp4.clone(), tmp5.clone()) <= 0 && py_compare(tmp5.clone(), tmp6.clone()) <= 0 }))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("section の text は1〜3件にしてください。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
				}
				if py_truthy(&py_bool(py_is(py_get_attr(v_item.clone(), "accessory"), py_nil()))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("section には thumbnail か button が必要です。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
				}
				for tmp7 in py_iter_of(&py_get_attr(v_item.clone(), "children")) {
					v_child = tmp7;
					let _ = py_call(v_walk.get(), &[v_child.clone(), v_inside_container.clone()], &py_nil());
				}
				v_accessory.set(py_get_attr(v_item.clone(), "accessory"));
				if py_truthy(&py_bool(py_is_instance_named(v_accessory.get(), &["ButtonDecl"]))) {
					v_count.set(py_aug_op(0, v_count.get(), py_int(1)));
					let _ = fn_checker_Checker__check_button(v_self.get(), &[v_accessory.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), v_seen_buttons.get()], &py_nil());
				} else {
					let _ = py_call(v_walk.get(), &[v_accessory.get(), v_inside_container.clone()], &py_nil());
				}
			} else {
				if py_truthy(&py_bool(py_eq(py_get_attr(v_item.clone(), "kind"), py_str_lit("thumbnail")))) {
					if py_truthy(&v_persistent_layout.get()) {
						let _ = fn_checker_Checker__require_literal(v_self.get(), &[py_get_attr(v_item.clone(), "value"), py_get_attr(v_item.clone(), "line"), py_str_lit("persistent layout の thumbnail")], &py_nil());
					}
					let _ = fn_checker_Checker__check_text_expr(v_self.get(), &[py_get_attr(v_item.clone(), "value"), v_scope.get(), v_context.get(), py_str_lit("thumbnail"), v_permissions.get(), v_guild_only.get()], &py_nil());
					let _ = fn_checker_Checker__check_url(v_self.get(), &[py_get_attr(v_item.clone(), "value"), py_get_attr(v_item.clone(), "line"), py_str_lit("thumbnail")], &py_nil());
					v_description = py_dict_get(py_get_attr(v_item.clone(), "options"), py_str_lit("description"), py_nil());
					if py_truthy(&py_bool(!py_is(v_description.clone(), py_nil()))) {
						let _ = fn_checker_Checker__check_text_expr(v_self.get(), &[v_description.clone(), v_scope.get(), v_context.get(), py_str_lit("thumbnail の description"), v_permissions.get(), v_guild_only.get()], &py_nil());
					}
				} else {
					if py_truthy(&py_bool(py_eq(py_get_attr(v_item.clone(), "kind"), py_str_lit("gallery")))) {
						if py_truthy(&py_unary_op(0, py_bool({ let tmp8 = py_int(1); let tmp9 = py_len(py_get_attr(v_item.clone(), "children")); let tmp10 = py_int(10); py_compare(tmp8.clone(), tmp9.clone()) <= 0 && py_compare(tmp9.clone(), tmp10.clone()) <= 0 }))) {
							return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("gallery の image は1〜10件にしてください。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
						}
						for tmp11 in py_iter_of(&py_get_attr(v_item.clone(), "children")) {
							v_child = tmp11;
							let _ = py_call(v_walk.get(), &[v_child.clone(), v_inside_container.clone()], &py_nil());
						}
					} else {
						if py_truthy(&py_bool(py_eq(py_get_attr(v_item.clone(), "kind"), py_str_lit("image")))) {
							if py_truthy(&v_persistent_layout.get()) {
								let _ = fn_checker_Checker__require_literal(v_self.get(), &[py_get_attr(v_item.clone(), "value"), py_get_attr(v_item.clone(), "line"), py_str_lit("persistent layout の image")], &py_nil());
							}
							let _ = fn_checker_Checker__check_text_expr(v_self.get(), &[py_get_attr(v_item.clone(), "value"), v_scope.get(), v_context.get(), py_str_lit("gallery の image"), v_permissions.get(), v_guild_only.get()], &py_nil());
							let _ = fn_checker_Checker__check_url(v_self.get(), &[py_get_attr(v_item.clone(), "value"), py_get_attr(v_item.clone(), "line"), py_str_lit("gallery の image")], &py_nil());
							v_description = py_dict_get(py_get_attr(v_item.clone(), "options"), py_str_lit("description"), py_nil());
							if py_truthy(&py_bool(!py_is(v_description.clone(), py_nil()))) {
								let _ = fn_checker_Checker__check_text_expr(v_self.get(), &[v_description.clone(), v_scope.get(), v_context.get(), py_str_lit("image の description"), v_permissions.get(), v_guild_only.get()], &py_nil());
							}
						} else {
							if py_truthy(&py_bool(py_eq(py_get_attr(v_item.clone(), "kind"), py_str_lit("action_row")))) {
								if py_truthy(&{ let tmp12 = py_get_attr(v_item.clone(), "selects"); if !py_truthy(&tmp12) { tmp12 } else { py_get_attr(v_item.clone(), "buttons") } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("action_row には button か select のどちらかだけ書けます。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
								}
								if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_item.clone(), "selects")), py_int(1)) > 0)) {
									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("action_row の select は1件だけです。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
								}
								if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_item.clone(), "buttons")), py_int(5)) > 0)) {
									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("action_row の button は5件までです。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
								}
								if py_truthy(&{ let tmp13 = py_unary_op(0, py_get_attr(v_item.clone(), "buttons")); if !py_truthy(&tmp13) { tmp13 } else { py_unary_op(0, py_get_attr(v_item.clone(), "selects")) } }) {
									return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("action_row が空です。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
								}
								for tmp14 in py_iter_of(&py_get_attr(v_item.clone(), "buttons")) {
									v_button = tmp14;
									v_count.set(py_aug_op(0, v_count.get(), py_int(1)));
									let _ = fn_checker_Checker__check_button(v_self.get(), &[v_button.clone(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), v_seen_buttons.get()], &py_nil());
								}
								for tmp15 in py_iter_of(&py_get_attr(v_item.clone(), "selects")) {
									v_select = tmp15;
									v_count.set(py_aug_op(0, v_count.get(), py_int(1)));
									let _ = fn_checker_Checker__check_select(v_self.get(), &[v_select.clone(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), v_seen_selects.get()], &py_nil());
								}
							} else {
								return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("知らない layout 部品です。"), py_get_attr(v_item.clone(), "line")], &py_nil()));
							}
						}
					}
				}
			}
		}
	}
}
py_nil()
}))
});
	for tmp5 in py_iter_of(&py_get_attr(v_layout.clone(), "items")) {
		v_item.set(tmp5);
		let _ = py_call(v_walk.get(), &[v_item.get(), py_bool(false)], &py_nil());
	}
	if py_truthy(&py_bool(py_compare(v_count.get(), py_int(40)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("layout の部品は合計40件までです。"), py_get_attr(v_layout.clone(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_compare(v_text_total.get(), py_int(4000)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("layout の text は合計4000文字以内にしてください。"), py_get_attr(v_layout.clone(), "line")], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_url(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_expr: PyValue = py_pos(pos, kw, 0, "expr", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	let mut v_what: PyValue = py_pos(pos, kw, 2, "what", py_missing());
	let mut v_text: PyValue = py_nil();
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Literal"]))) {
		v_text = py_to_str_value(py_get_attr(v_expr.clone(), "value"));
		if py_truthy(&py_unary_op(0, { let tmp1 = py_starts_with(v_text.clone(), py_tuple_of(vec![py_str_lit("https://"), py_str_lit("http://"), py_str_lit("attachment://")])); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(2048)) <= 0) } })) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_what.clone());
tmp3.push_str(" は https:// か http:// で始まるURLにしてください。");
py_string(tmp3)
}, v_line.clone()], &py_nil()));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_embed(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_embed: PyValue = py_pos(pos, kw, 0, "embed", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_nil()));
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_bool(false));
	let mut v_expr: PyValue = py_nil();
	let mut v_field_decl: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_limits: PyValue = py_nil();
	let mut v_line: PyValue = py_nil();
	let mut v_seen: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	v_seen = py_builtin("set", &[], &py_nil());
	v_limits = py_dict_of(vec![py_str_lit("title"), py_int(256), py_str_lit("description"), py_int(4096), py_str_lit("footer"), py_int(2048), py_str_lit("author"), py_int(256)]);
	for tmp1 in py_iter_of(&py_get_attr(v_embed.clone(), "items")) {
		let tmp2 = py_unpack(tmp1, 3);
		v_key = tmp2[0].clone();
		v_expr = tmp2[1].clone();
		v_line = tmp2[2].clone();
		if py_truthy(&py_bool(py_in(v_key.clone(), v_seen.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp4 = String::new();
tmp4.push_str("embed の ");
py_push_str_of(&mut tmp4, &v_key.clone());
tmp4.push_str(" が重なっています。");
py_string(tmp4)
}, v_line.clone()], &py_nil()));
		}
		let _ = py_add(v_seen.clone(), v_key.clone());
		let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_key.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&{ let tmp5 = py_bool(py_in(v_key.clone(), v_limits.clone())); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_is_instance_named(v_expr.clone(), &["Literal"])) } }) {
			if py_truthy(&py_bool(py_compare(py_len(py_to_str_value(py_get_attr(v_expr.clone(), "value"))), py_index(v_limits.clone(), v_key.clone())) > 0)) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp7 = String::new();
tmp7.push_str("embed の ");
py_push_str_of(&mut tmp7, &v_key.clone());
tmp7.push_str(" は");
py_push_str_of(&mut tmp7, &py_index(v_limits.clone(), v_key.clone()));
tmp7.push_str("文字以内にしてください。");
py_string(tmp7)
}, v_line.clone()], &py_nil()));
			}
		}
		if py_truthy(&{ let tmp8 = py_bool(py_eq(v_key.clone(), py_str_lit("color"))); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_is_instance_named(v_expr.clone(), &["Literal"])) } }) {
			if py_truthy(&py_unary_op(0, py_call(py_module_attr_lit("re", "fullmatch"), &[py_str_lit("#[0-9A-Fa-f]{6}"), py_to_str_value(py_get_attr(v_expr.clone(), "value"))], &py_nil()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("color は #RRGGBB の形で書いてください。"), v_line.clone()], &py_nil()));
			}
		}
		if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["url", "thumbnail", "image", "author_url", "author_icon", "footer_icon"]))) {
			let _ = fn_checker_Checker__check_url(v_self.clone(), &[v_expr.clone(), v_line.clone(), {
let mut tmp10 = String::new();
tmp10.push_str("embed の ");
py_push_str_of(&mut tmp10, &v_key.clone());
py_string(tmp10)
}], &py_nil());
		}
		if py_truthy(&{ let tmp11 = py_bool(py_eq(v_key.clone(), py_str_lit("timestamp"))); if !py_truthy(&tmp11) { tmp11 } else { py_bool(py_is_instance_named(v_expr.clone(), &["Literal"])) } }) {
			v_text = py_to_str_value(py_get_attr(v_expr.clone(), "value"));
			if py_truthy(&{ let tmp12 = py_bool(!py_eq(v_text.clone(), py_str_lit("now"))); if !py_truthy(&tmp12) { tmp12 } else { py_unary_op(0, py_call(py_module_attr_lit("re", "fullmatch"), &[py_str_lit("\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}(:\\d{2})?(\\.\\d+)?(Z|[+-]\\d{2}:?\\d{2})?"), v_text.clone()], &py_nil())) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("timestamp は now か ISO 8601 形式（例: \"2026-12-23T12:00:00+09:00\"）で書いてください。"), v_line.clone()], &py_nil()));
			}
		}
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_embed.clone(), "fields")), py_int(25)) > 0)) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("embed の field は25件までです。"), py_get_attr(v_embed.clone(), "line")], &py_nil()));
	}
	for tmp13 in py_iter_of(&py_get_attr(v_embed.clone(), "fields")) {
		v_field_decl = tmp13;
		let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_field_decl.clone(), "name"), v_scope.clone(), v_context.clone(), py_str_lit("field 名"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		let _ = fn_checker_Checker__check_text_expr(v_self.clone(), &[py_get_attr(v_field_decl.clone(), "value"), v_scope.clone(), v_context.clone(), py_str_lit("field の値"), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&{ let tmp14 = py_bool(py_is_instance_named(py_get_attr(v_field_decl.clone(), "name"), &["Literal"])); if !py_truthy(&tmp14) { tmp14 } else { py_bool(py_compare(py_len(py_to_str_value(py_get_attr(py_get_attr(v_field_decl.clone(), "name"), "value"))), py_int(256)) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("field 名は256文字以内にしてください。"), py_get_attr(v_field_decl.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp15 = py_bool(py_is_instance_named(py_get_attr(v_field_decl.clone(), "value"), &["Literal"])); if !py_truthy(&tmp15) { tmp15 } else { py_bool(py_compare(py_len(py_to_str_value(py_get_attr(py_get_attr(v_field_decl.clone(), "value"), "value"))), py_int(1024)) > 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("field の値は1024文字以内にしてください。"), py_get_attr(v_field_decl.clone(), "line")], &py_nil()));
		}
	}
	if py_truthy(&{ let tmp16 = py_unary_op(0, py_get_attr(v_embed.clone(), "items")); if !py_truthy(&tmp16) { tmp16 } else { py_unary_op(0, py_get_attr(v_embed.clone(), "fields")) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("embed が空です。"), py_get_attr(v_embed.clone(), "line")], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_text_expr(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_expr: PyValue = py_pos(pos, kw, 0, "expr", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_what: PyValue = py_pos(pos, kw, 3, "what", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 4, "permissions", py_builtin("frozenset", &[], &py_nil()));
	let mut v_guild_only: PyValue = py_pos(pos, kw, 5, "guild_only", py_bool(false));
	let mut v_value_type: PyValue = py_nil();
	v_value_type = fn_checker_Checker__check_expr(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["string", "number", "boolean", "unknown"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_what.clone());
tmp2.push_str(" は文字列にしてください。");
py_string(tmp2)
}, py_get_attr_or(v_expr.clone(), "line", || py_int(1))], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__require_literal(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_expr: PyValue = py_pos(pos, kw, 0, "expr", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	let mut v_what: PyValue = py_pos(pos, kw, 2, "what", py_missing());
	if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_expr.clone(), &["Literal"])))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_what.clone());
tmp2.push_str("は固定の文字列にしてください。再起動後も部品を復元するためです。");
py_string(tmp2)
}, v_line.clone()], &py_nil()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_expr(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_expr: PyValue = py_pos(pos, kw, 0, "expr", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_nil()));
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_bool(false));
	let mut v_decl: PyValue = py_nil();
	let mut v_field_decl: PyValue = py_nil();
	let mut v_filename: PyValue = py_nil();
	let mut v_index_type: PyValue = py_nil();
	let mut v_item: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_operand_type: PyValue = py_nil();
	let mut v_part: PyValue = py_nil();
	let mut v_props: PyValue = py_nil();
	let mut v_scope_name: PyValue = py_nil();
	let mut v_seen_keys: PyValue = py_nil();
	let mut v_store_scopes: PyValue = py_nil();
	let mut v_target_type: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_filename = py_get_attr_or(v_expr.clone(), "filename", || py_nil());
	if py_truthy(&v_filename.clone()) {
		let _ = py_set_attr(v_self.clone(), "_current_filename", v_filename.clone());
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Literal"]))) {
		if py_truthy(&py_bool(py_is(py_get_attr(v_expr.clone(), "value"), py_nil()))) {
			return py_str_lit("none");
		}
		if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_expr.clone(), "value"), &["bool"]))) {
			return py_str_lit("boolean");
		}
		if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_expr.clone(), "value"), &["str"]))) {
			let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[py_get_attr(v_expr.clone(), "value"), py_get_attr(v_expr.clone(), "line")], &py_nil());
			return py_str_lit("string");
		}
		if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_expr.clone(), "value"), &["int", "float"]))) {
			return py_str_lit("number");
		}
		return py_str_lit("unknown");
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["ListLiteral"]))) {
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.clone(), "items")), py_int(10000)) > 0)) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("リストは10000件までです。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		for tmp1 in py_iter_of(&py_get_attr(v_expr.clone(), "items")) {
			v_item = tmp1;
			let _ = fn_checker_Checker__check_expr(v_self.clone(), &[v_item.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["RecordLiteral"]))) {
		v_seen_keys = py_builtin("set", &[], &py_nil());
		for tmp2 in py_iter_of(&py_get_attr(v_expr.clone(), "items")) {
			let tmp3 = py_unpack(tmp2, 2);
			v_key = tmp3[0].clone();
			v_value = tmp3[1].clone();
			if py_truthy(&py_bool(py_in(v_key.clone(), v_seen_keys.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp5 = String::new();
tmp5.push_str("レコードのキー ");
py_push_str_of(&mut tmp5, &v_key.clone());
tmp5.push_str(" が重なっています。");
py_string(tmp5)
}, py_get_attr(v_expr.clone(), "line")], &py_nil()));
			}
			let _ = py_add(v_seen_keys.clone(), v_key.clone());
			let _ = fn_checker_Checker__check_expr(v_self.clone(), &[v_value.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		}
		return py_str_lit("record");
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Index"]))) {
		v_target_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_expr.clone(), "target"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		v_index_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_expr.clone(), "index"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&py_bool(py_eq(v_target_type.clone(), py_str_lit("record")))) {
			if py_truthy(&py_bool(!py_in_strs(v_index_type.clone(), &["string", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("レコードのキーは文字列にしてください。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
			}
		} else {
			if py_truthy(&py_bool(py_in_strs(v_target_type.clone(), &["list", "string", "unknown"]))) {
				if py_truthy(&py_bool(!py_in_strs(v_index_type.clone(), &["number", "unknown"]))) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("添字は整数にしてください。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
				}
			} else {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("添字を使えるのはリスト・文字列・レコードです。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
			}
		}
		return { if py_truthy(&py_bool(py_eq(v_target_type.clone(), py_str_lit("string")))) { py_str_lit("string") } else { py_str_lit("unknown") } };
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["StringTemplate"]))) {
		for tmp6 in py_iter_of(&py_get_attr(v_expr.clone(), "parts")) {
			v_part = tmp6;
			if py_truthy(&py_bool(py_is_instance_named(v_part.clone(), &["str"]))) {
				let _ = fn_checker_Checker__warn_token_like(v_self.clone(), &[v_part.clone(), py_get_attr(v_expr.clone(), "line")], &py_nil());
			} else {
				let _ = fn_checker_Checker__check_expr(v_self.clone(), &[v_part.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
			}
		}
		return py_str_lit("string");
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Var"]))) {
		if py_truthy(&py_bool(!py_in(py_get_attr(v_expr.clone(), "name"), v_scope.clone()))) {
			v_store_scopes = py_dict_of(vec![py_str_lit("guild_store"), py_str_lit("guild"), py_str_lit("member_store"), py_str_lit("member"), py_str_lit("global_store"), py_str_lit("global")]);
			if py_truthy(&py_bool(py_in(py_get_attr(v_expr.clone(), "name"), v_store_scopes.clone()))) {
				v_scope_name = py_index(v_store_scopes.clone(), py_get_attr(v_expr.clone(), "name"));
				if py_truthy(&py_bool(!py_in(v_scope_name.clone(), py_get_attr(v_self.clone(), "store_decls")))) {
					return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp8 = String::new();
py_push_str_of(&mut tmp8, &py_get_attr(v_expr.clone(), "name"));
tmp8.push_str(" を使うには store ");
py_push_str_of(&mut tmp8, &v_scope_name.clone());
tmp8.push_str(" の宣言が必要です。");
py_string(tmp8)
}, py_get_attr(v_expr.clone(), "line")], &py_nil()));
				}
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp10 = String::new();
tmp10.push_str("この場所では ");
py_push_str_of(&mut tmp10, &py_get_attr(v_expr.clone(), "name"));
tmp10.push_str(" を使えません。");
py_string(tmp10)
}, py_get_attr(v_expr.clone(), "line")], &py_nil()));
			}
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp12 = String::new();
tmp12.push_str("変数 ");
py_push_str_of(&mut tmp12, &py_get_attr(v_expr.clone(), "name"));
tmp12.push_str(" がありません。");
py_string(tmp12)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_expr.clone(), "name"), v_scope.clone()], &py_nil())), py_str_lit("最初は let で宣言するか、コマンドの option で受け取ってください。")), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_expr.clone(), "name"), py_str_lit("voice")))) {
			let _ = fn_checker_Checker__require_voice_intent(v_self.clone(), &[py_get_attr(v_expr.clone(), "line"), py_str_lit("voice")], &py_nil());
		}
		return py_index(v_scope.clone(), py_get_attr(v_expr.clone(), "name"));
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Property"]))) {
		v_target_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_expr.clone(), "target"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&{ let tmp13 = py_bool(py_in_strs(v_target_type.clone(), &["member", "user"])); if !py_truthy(&tmp13) { tmp13 } else { { let tmp14 = py_bool(py_in_strs(py_get_attr(v_expr.clone(), "name"), &["status", "activity", "activities", "presence", "is_on_mobile"])); if !py_truthy(&tmp14) { tmp14 } else { { let tmp15 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), py_nil())); if !py_truthy(&tmp15) { tmp15 } else { py_bool(!py_in(py_str_lit("guild_presences"), py_get_attr(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), "intents"))) } } } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp17 = String::new();
tmp17.push_str("member.");
py_push_str_of(&mut tmp17, &py_get_attr(v_expr.clone(), "name"));
tmp17.push_str(" を読むには、bot 宣言の intents に guild_presences（特権intent）が必要です。");
py_string(tmp17)
}, py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp18 = py_bool(py_eq(v_target_type.clone(), py_str_lit("member"))); if !py_truthy(&tmp18) { tmp18 } else { py_bool(py_eq(py_get_attr(v_expr.clone(), "name"), py_str_lit("voice_channel"))) } }) {
			let _ = fn_checker_Checker__require_voice_intent(v_self.clone(), &[py_get_attr(v_expr.clone(), "line"), py_str_lit("member.voice_channel")], &py_nil());
		}
		if py_truthy(&{ let tmp19 = py_bool(py_eq(v_target_type.clone(), py_str_lit("message"))); if !py_truthy(&tmp19) { tmp19 } else { { let tmp20 = py_bool(py_in_strs(py_get_attr(v_expr.clone(), "name"), &["content", "clean_content"])); if !py_truthy(&tmp20) { tmp20 } else { { let tmp21 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), py_nil())); if !py_truthy(&tmp21) { tmp21 } else { py_bool(!py_in(py_str_lit("message_content"), py_get_attr(py_get_attr(py_get_attr(v_self.clone(), "program"), "bot"), "intents"))) } } } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("message.content を読むには、bot 宣言の intents に message_content が必要です。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_starts_with(v_target_type.clone(), py_str_lit("store_"))) {
			v_decl = py_dict_get(py_get_attr(v_self.clone(), "store_decls"), py_call(py_get_attr(v_target_type.clone(), "removeprefix"), &[py_str_lit("store_")], &py_nil()), py_nil());
			if py_truthy(&py_bool(!py_is(v_decl.clone(), py_nil()))) {
				for tmp22 in py_iter_of(&py_get_attr(v_decl.clone(), "fields")) {
					v_field_decl = tmp22;
					if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.clone(), "name"), py_get_attr(v_expr.clone(), "name")))) {
						return { if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.clone(), "type_name"), py_str_lit("dict")))) { py_str_lit("record") } else { py_get_attr(v_field_decl.clone(), "type_name") } };
					}
				}
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, py_bin_op(0, py_bin_op(0, {
let mut tmp24 = String::new();
py_push_str_of(&mut tmp24, &py_call(py_get_attr(v_target_type.clone(), "removeprefix"), &[py_str_lit("store_")], &py_nil()));
tmp24.push_str("_store に項目 ");
py_push_str_of(&mut tmp24, &py_get_attr(v_expr.clone(), "name"));
tmp24.push_str(" がありません。");
py_string(tmp24)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_expr.clone(), "name"), {
let tmp2 = py_get_attr(v_decl.clone(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
}], &py_nil())), py_str_lit("使えるのは ")), py_join(py_str_lit("、"), {
let tmp2 = py_get_attr(v_decl.clone(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
})), py_str_lit(" です。")), py_get_attr(v_expr.clone(), "line")], &py_nil()));
			}
		}
		if py_truthy(&py_bool(py_eq(v_target_type.clone(), py_str_lit("record")))) {
			return { if py_truthy(&py_bool(py_in_strs(py_get_attr(v_expr.clone(), "name"), &["count", "length"]))) { py_str_lit("number") } else { py_str_lit("unknown") } };
		}
		if py_truthy(&py_bool(py_eq(v_target_type.clone(), py_str_lit("list")))) {
			if py_truthy(&py_bool(py_in_strs(py_get_attr(v_expr.clone(), "name"), &["count", "length"]))) {
				return py_str_lit("number");
			}
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp26 = String::new();
tmp26.push_str("リストにはプロパティ ");
py_push_str_of(&mut tmp26, &py_get_attr(v_expr.clone(), "name"));
tmp26.push_str(" がありません。");
py_string(tmp26)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_expr.clone(), "name"), py_set_of(vec![py_str_lit("count"), py_str_lit("length")])], &py_nil())), py_str_lit("count(リスト) を使ってください。")), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(v_target_type.clone(), py_str_lit("string")))) {
			if py_truthy(&py_bool(py_in_strs(py_get_attr(v_expr.clone(), "name"), &["count", "length"]))) {
				return py_str_lit("number");
			}
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp28 = String::new();
tmp28.push_str("文字列にはプロパティ ");
py_push_str_of(&mut tmp28, &py_get_attr(v_expr.clone(), "name"));
tmp28.push_str(" がありません。");
py_string(tmp28)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_expr.clone(), "name"), py_set_of(vec![py_str_lit("count"), py_str_lit("length")])], &py_nil())), py_str_lit("count(文字列) を使ってください。")), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		v_props = py_dict_get(G_CHECKER_PROPERTIES.with(|c| c.borrow().clone()), v_target_type.clone(), py_nil());
		if py_truthy(&py_bool(py_is(v_props.clone(), py_nil()))) {
			if py_truthy(&py_bool(py_eq(v_target_type.clone(), py_str_lit("unknown")))) {
				return py_str_lit("unknown");
			}
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp30 = String::new();
py_push_str_of(&mut tmp30, &py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_target_type.clone(), v_target_type.clone()));
tmp30.push_str("にはプロパティ ");
py_push_str_of(&mut tmp30, &py_get_attr(v_expr.clone(), "name"));
tmp30.push_str(" がありません。");
py_string(tmp30)
}, py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in(py_get_attr(v_expr.clone(), "name"), v_props.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, {
let mut tmp32 = String::new();
py_push_str_of(&mut tmp32, &py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_target_type.clone(), v_target_type.clone()));
tmp32.push_str("にはプロパティ ");
py_push_str_of(&mut tmp32, &py_get_attr(v_expr.clone(), "name"));
tmp32.push_str(" がありません。");
py_string(tmp32)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_expr.clone(), "name"), v_props.clone()], &py_nil())), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		return py_index(v_props.clone(), py_get_attr(v_expr.clone(), "name"));
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Unary"]))) {
		v_operand_type = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_expr.clone(), "operand"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		if py_truthy(&py_bool(py_eq(py_get_attr(v_expr.clone(), "op"), py_str_lit("exists")))) {
			return py_str_lit("boolean");
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_expr.clone(), "op"), py_str_lit("not")))) {
			if py_truthy(&py_bool(!py_in_strs(v_operand_type.clone(), &["boolean", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("not の後ろは真偽値にしてください。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
			}
			return py_str_lit("boolean");
		}
		if py_truthy(&py_bool(!py_in_strs(v_operand_type.clone(), &["number", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("- の後ろは数値にしてください。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		return py_str_lit("number");
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Binary"]))) {
		return fn_checker_Checker__check_binary(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Send", "Reply", "Followup"]))) {
		let _ = fn_checker_Checker__check_statement(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
		return py_str_lit("message");
	}
	if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Call"]))) {
		return fn_checker_Checker__check_call(v_self.clone(), &[v_expr.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	}
	return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("知らない式です。"), py_get_attr_or(v_expr.clone(), "line", || py_int(1))], &py_nil()));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_call(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let mut v__param: PyValue = py_nil();
	let mut v_actual: PyValue = py_nil();
	let mut v_allowed: PyValue = py_nil();
	let v_arg_types = PyCell::new(py_nil());
	let mut v_builtin_result: PyValue = py_nil();
	let mut v_decl: PyValue = py_nil();
	let mut v_expected: PyValue = py_nil();
	let mut v_known: PyValue = py_nil();
	let mut v_label: PyValue = py_nil();
	let mut v_list_methods: PyValue = py_nil();
	let mut v_method: PyValue = py_nil();
	let mut v_missing: PyValue = py_nil();
	let mut v_missing_bot: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_record_methods: PyValue = py_nil();
	let v_require = PyCell::new(py_nil());
	let mut v_scope_name: PyValue = py_nil();
	let mut v_string_methods: PyValue = py_nil();
	let mut v_table: PyValue = py_nil();
	let mut v_target_type: PyValue = py_nil();
	let mut v_types: PyValue = py_nil();
	let mut v_wanted: PyValue = py_nil();
	v_arg_types.set({
let v_context = v_context.clone();
let v_expr = v_expr.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_scope = v_scope.clone();
let v_self = v_self.clone();
py_func_closure("arg_types", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
return {
let tmp2 = py_get_attr(v_expr.get(), "args");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_arg = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_arg.set(tmp3);
	tmp1_out.push(fn_checker_Checker__check_expr(v_self.get(), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil()));
}
py_list_of(tmp1_out)
};
}))
});
	v_require.set({
let v_expr = v_expr.clone();
let v_self = v_self.clone();
py_func_closure("require", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_counts: PyValue = py_pos(pos, kw, 0, "counts", py_missing());
let mut v_what: PyValue = py_pos(pos, kw, 1, "what", py_missing());
if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), v_counts.clone()))) {
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_what.clone());
tmp2.push_str(" の引数の数が正しくありません。");
py_string(tmp2)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
}
py_nil()
}))
});
	if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_expr.get(), "func"), &["Var"]))) {
		v_name = py_get_attr(py_get_attr(v_expr.get(), "func"), "name");
		if py_truthy(&py_bool(py_in_strs(v_name.clone(), &["member_store_for", "guild_store_for"]))) {
			v_scope_name = { if py_truthy(&py_bool(py_eq(v_name.clone(), py_str_lit("member_store_for")))) { py_str_lit("member") } else { py_str_lit("guild") } };
			if py_truthy(&py_bool(!py_in(v_scope_name.clone(), py_get_attr(v_self.get(), "store_decls")))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_name.clone());
tmp2.push_str(" を使うには store ");
py_push_str_of(&mut tmp2, &v_scope_name.clone());
tmp2.push_str(" の宣言が必要です。");
py_string(tmp2)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), v_name.clone()], &py_nil());
			v_types = py_call(v_arg_types.get(), &[], &py_nil());
			v_allowed = { if py_truthy(&py_bool(py_eq(v_scope_name.clone(), py_str_lit("member")))) { py_set_of(vec![py_str_lit("member"), py_str_lit("user"), py_str_lit("unknown")]) } else { py_set_of(vec![py_str_lit("guild"), py_str_lit("unknown")]) } };
			if py_truthy(&py_bool(!py_in(py_index(v_types.clone(), py_int(0)), v_allowed.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp4 = String::new();
py_push_str_of(&mut tmp4, &v_name.clone());
tmp4.push_str(" の引数が正しくありません。");
py_string(tmp4)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return {
let mut tmp5 = String::new();
tmp5.push_str("store_");
py_push_str_of(&mut tmp5, &v_scope_name.clone());
py_string(tmp5)
};
		}
		if py_truthy(&py_bool(py_in_strs(v_name.clone(), &["find_channel", "find_role", "find_member", "search_members", "list_members", "fetch_member", "create_dm", "open_dm", "role_members", "list_roles", "search_roles", "list_channels", "search_channels", "list_categories", "create_invite", "list_invites", "create_webhook", "list_webhooks", "create_role", "create_channel", "create_thread", "create_forum_post", "list_threads", "find_thread", "create_forum_tag", "list_forum_tags", "start_stage", "stage_instance", "create_scheduled_event", "list_scheduled_events", "find_scheduled_event", "fetch_audit_logs", "create_automod_rule", "list_automod_rules", "create_emoji", "list_emojis", "find_emoji", "create_sticker", "list_stickers", "find_sticker", "create_soundboard_sound", "list_soundboard_sounds", "find_soundboard_sound"]))) {
			return fn_checker_Checker__check_community_builtin(v_self.get(), &[v_name.clone(), v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
		}
		v_decl = py_dict_get(py_get_attr(v_self.get(), "function_decls"), v_name.clone(), py_nil());
		if py_truthy(&py_bool(!py_is(v_decl.clone(), py_nil()))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_len(py_get_attr(v_decl.clone(), "params"))]), v_name.clone()], &py_nil());
			v_types = py_call(v_arg_types.get(), &[], &py_nil());
			for tmp6 in py_iter_of(&py_builtin("zip", &[py_get_attr(v_decl.clone(), "params"), v_types.clone()], &py_nil())) {
				let tmp7 = py_unpack(tmp6, 2);
				let tmp8 = py_unpack(tmp7[0].clone(), 2);
				v__param = tmp8[0].clone();
				v_expected = tmp8[1].clone();
				v_actual = tmp7[1].clone();
				if py_truthy(&py_bool(py_in_strs(v_expected.clone(), &["dict", "datetime"]))) {
					v_expected = py_str_lit("record");
				}
				if py_truthy(&{ let tmp9 = py_bool(!py_eq(v_expected.clone(), py_str_lit("unknown"))); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_bool(!py_eq(v_actual.clone(), py_str_lit("unknown"))); if !py_truthy(&tmp10) { tmp10 } else { { let tmp11 = py_bool(!py_eq(v_expected.clone(), v_actual.clone())); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_eq(py_set_of(vec![v_expected.clone(), v_actual.clone()]), py_set_of(vec![py_str_lit("member"), py_str_lit("user")]))) } } } } } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp13 = String::new();
tmp13.push_str("関数 ");
py_push_str_of(&mut tmp13, &v_name.clone());
tmp13.push_str(" の引数は");
py_push_str_of(&mut tmp13, &py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_expected.clone(), v_expected.clone()));
tmp13.push_str("にしてください。");
py_string(tmp13)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
			}
			v_missing = py_bin_op(1, py_builtin("set", &[py_get_attr(v_decl.clone(), "permissions")], &py_nil()), py_builtin("set", &[py_get_attr(v_self.get(), "_actor_permissions")], &py_nil()));
			if py_truthy(&{ let tmp14 = v_missing.clone(); if !py_truthy(&tmp14) { tmp14 } else { py_bool(!py_in(py_str_lit("administrator"), py_get_attr(v_self.get(), "_actor_permissions"))) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp16 = String::new();
tmp16.push_str("関数 ");
py_push_str_of(&mut tmp16, &v_name.clone());
tmp16.push_str(" には permission ");
py_string(tmp16)
}, py_join(py_str_lit("、"), py_builtin("sorted", &[v_missing.clone()], &py_nil()))), py_str_lit(" の宣言が必要です。")), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			v_missing_bot = py_bin_op(1, py_builtin("set", &[py_get_attr(v_decl.clone(), "bot_permissions")], &py_nil()), py_builtin("set", &[v_permissions.get()], &py_nil()));
			if py_truthy(&{ let tmp17 = v_missing_bot.clone(); if !py_truthy(&tmp17) { tmp17 } else { py_bool(!py_in(py_str_lit("administrator"), v_permissions.get())) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp19 = String::new();
tmp19.push_str("関数 ");
py_push_str_of(&mut tmp19, &v_name.clone());
tmp19.push_str(" には bot_permission ");
py_string(tmp19)
}, py_join(py_str_lit("、"), py_builtin("sorted", &[v_missing_bot.clone()], &py_nil()))), py_str_lit("（または permission）の宣言が必要です。")), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&py_get_attr(v_decl.clone(), "bot_owner_only")) {
				let _ = py_set_attr(v_self.get(), "_uses_bot_owner", py_bool(true));
				if py_truthy(&py_unary_op(0, py_get_attr(v_self.get(), "_actor_bot_owner_only"))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp21 = String::new();
tmp21.push_str("関数 ");
py_push_str_of(&mut tmp21, &v_name.clone());
tmp21.push_str(" には bot_owner_only の宣言が必要です。");
py_string(tmp21)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
			}
			if py_truthy(&{ let tmp22 = py_get_attr(v_decl.clone(), "guild_only"); if !py_truthy(&tmp22) { tmp22 } else { { let tmp23 = py_bool(!py_in(v_context.get(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp23) { tmp23 } else { py_unary_op(0, v_guild_only.get()) } } } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp25 = String::new();
tmp25.push_str("関数 ");
py_push_str_of(&mut tmp25, &v_name.clone());
tmp25.push_str(" はサーバー内だけの操作です。guild_only を宣言してください。");
py_string(tmp25)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("unknown");
		}
		v_builtin_result = fn_checker_Checker__check_builtin(v_self.get(), &[v_name.clone(), v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
		if py_truthy(&py_bool(!py_is(v_builtin_result.clone(), py_nil()))) {
			return v_builtin_result.clone();
		}
		v_known = py_bin_op(0, {
let tmp2 = py_get_attr(py_get_attr(v_self.get(), "program"), "functions");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
}, py_list_of(vec![py_str_lit("append"), py_str_lit("count"), py_str_lit("len"), py_str_lit("text"), py_str_lit("number"), py_str_lit("integer"), py_str_lit("random"), py_str_lit("choice"), py_str_lit("member_store_for"), py_str_lit("guild_store_for"), py_str_lit("env"), py_str_lit("env_list")]));
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp28 = String::new();
py_push_str_of(&mut tmp28, &v_name.clone());
tmp28.push_str(" は呼び出せません。");
py_string(tmp28)
}, fn_errors_suggestion_suffix(py_nil(), &[v_name.clone(), v_known.clone()], &py_nil())), {
let mut tmp29 = String::new();
tmp29.push_str("関数は fn ");
py_push_str_of(&mut tmp29, &v_name.clone());
tmp29.push_str("(...) で宣言してください。");
py_string(tmp29)
}), py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_is_instance_named(py_get_attr(v_expr.get(), "func"), &["Property"]))) {
		v_target_type = fn_checker_Checker__check_expr(v_self.get(), &[py_get_attr(py_get_attr(v_expr.get(), "func"), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
		v_method = py_get_attr(py_get_attr(v_expr.get(), "func"), "name");
		if py_truthy(&py_bool(py_in_strs(v_target_type.clone(), &["string", "record", "list"]))) {
			v_string_methods = py_dict_of(vec![py_str_lit("trim"), py_str_lit("string"), py_str_lit("strip"), py_str_lit("string"), py_str_lit("lower"), py_str_lit("string"), py_str_lit("upper"), py_str_lit("string"), py_str_lit("title_case"), py_str_lit("string"), py_str_lit("capitalize"), py_str_lit("string"), py_str_lit("reverse"), py_str_lit("string"), py_str_lit("lines"), py_str_lit("list"), py_str_lit("words"), py_str_lit("list"), py_str_lit("replace"), py_str_lit("string"), py_str_lit("split"), py_str_lit("list"), py_str_lit("starts_with"), py_str_lit("boolean"), py_str_lit("ends_with"), py_str_lit("boolean"), py_str_lit("contains"), py_str_lit("boolean"), py_str_lit("index_of"), py_str_lit("number"), py_str_lit("last_index_of"), py_str_lit("number"), py_str_lit("substring"), py_str_lit("string"), py_str_lit("repeat"), py_str_lit("string"), py_str_lit("pad_left"), py_str_lit("string"), py_str_lit("pad_right"), py_str_lit("string"), py_str_lit("remove_prefix"), py_str_lit("string"), py_str_lit("remove_suffix"), py_str_lit("string"), py_str_lit("matches"), py_str_lit("boolean"), py_str_lit("truncate"), py_str_lit("string"), py_str_lit("count"), py_str_lit("number"), py_str_lit("length"), py_str_lit("number")]);
			v_record_methods = py_dict_of(vec![py_str_lit("keys"), py_str_lit("list"), py_str_lit("values"), py_str_lit("list"), py_str_lit("entries"), py_str_lit("list"), py_str_lit("get"), py_str_lit("unknown"), py_str_lit("set"), py_str_lit("record"), py_str_lit("remove"), py_str_lit("unknown"), py_str_lit("has"), py_str_lit("boolean"), py_str_lit("merge"), py_str_lit("record"), py_str_lit("count"), py_str_lit("number"), py_str_lit("length"), py_str_lit("number")]);
			v_list_methods = py_dict_of(vec![py_str_lit("count"), py_str_lit("number"), py_str_lit("length"), py_str_lit("number"), py_str_lit("contains"), py_str_lit("boolean"), py_str_lit("index_of"), py_str_lit("number"), py_str_lit("join"), py_str_lit("string"), py_str_lit("first"), py_str_lit("unknown"), py_str_lit("last"), py_str_lit("unknown"), py_str_lit("append"), py_str_lit("list"), py_str_lit("push"), py_str_lit("list"), py_str_lit("sorted"), py_str_lit("list"), py_str_lit("sort"), py_str_lit("list"), py_str_lit("reversed"), py_str_lit("list"), py_str_lit("reverse"), py_str_lit("list"), py_str_lit("unique"), py_str_lit("list")]);
			v_table = py_index(py_dict_of(vec![py_str_lit("string"), v_string_methods.clone(), py_str_lit("record"), v_record_methods.clone(), py_str_lit("list"), v_list_methods.clone()]), v_target_type.clone());
			if py_truthy(&py_bool(!py_in(v_method.clone(), v_table.clone()))) {
				v_label = py_index(py_dict_of(vec![py_str_lit("string"), py_str_lit("文字列"), py_str_lit("record"), py_str_lit("辞書"), py_str_lit("list"), py_str_lit("リスト")]), v_target_type.clone());
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, {
let mut tmp31 = String::new();
py_push_str_of(&mut tmp31, &v_label.clone());
tmp31.push_str("にメソッド ");
py_push_str_of(&mut tmp31, &v_method.clone());
tmp31.push_str(" はありません。");
py_string(tmp31)
}, fn_errors_suggestion_suffix(py_nil(), &[v_method.clone(), v_table.clone()], &py_nil())), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			let _ = py_call(v_arg_types.get(), &[], &py_nil());
			return py_index(v_table.clone(), v_method.clone());
		}
		if py_truthy(&{ let tmp32 = py_bool(py_eq(v_target_type.clone(), py_str_lit("guild"))); if !py_truthy(&tmp32) { tmp32 } else { py_bool(py_in_strs(v_method.clone(), &["channel", "role", "member", "category"])) } }) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), {
let mut tmp34 = String::new();
tmp34.push_str("guild.");
py_push_str_of(&mut tmp34, &v_method.clone());
py_string(tmp34)
}], &py_nil());
			v_types = py_call(v_arg_types.get(), &[], &py_nil());
			if py_truthy(&py_bool(!py_in_strs(py_index(v_types.clone(), py_int(0)), &["string", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp36 = String::new();
tmp36.push_str("guild.");
py_push_str_of(&mut tmp36, &v_method.clone());
tmp36.push_str(" の引数は文字列にしてください。");
py_string(tmp36)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_index(py_dict_of(vec![py_str_lit("channel"), py_str_lit("channel"), py_str_lit("role"), py_str_lit("role"), py_str_lit("member"), py_str_lit("member"), py_str_lit("category"), py_str_lit("channel")]), v_method.clone());
		}
		if py_truthy(&{ let tmp37 = py_bool(py_eq(v_target_type.clone(), py_str_lit("role"))); if !py_truthy(&tmp37) { tmp37 } else { py_bool(py_eq(v_method.clone(), py_str_lit("has_member"))) } }) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("role.has_member")], &py_nil());
			v_types = py_call(v_arg_types.get(), &[], &py_nil());
			if py_truthy(&py_bool(!py_in_strs(py_index(v_types.clone(), py_int(0)), &["member", "user", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("role.has_member の引数はメンバーにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("boolean");
		}
		if py_truthy(&{ let tmp38 = py_bool(py_in_strs(v_target_type.clone(), &["member", "user"])); if !py_truthy(&tmp38) { tmp38 } else { py_bool(py_in_strs(v_method.clone(), &["has_role", "has_any_role", "has_all_roles"])) } }) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), {
let mut tmp40 = String::new();
tmp40.push_str("member.");
py_push_str_of(&mut tmp40, &v_method.clone());
py_string(tmp40)
}], &py_nil());
			v_types = py_call(v_arg_types.get(), &[], &py_nil());
			v_allowed = { if py_truthy(&py_bool(py_eq(v_method.clone(), py_str_lit("has_role")))) { py_set_of(vec![py_str_lit("role"), py_str_lit("string"), py_str_lit("unknown")]) } else { py_set_of(vec![py_str_lit("list"), py_str_lit("unknown")]) } };
			if py_truthy(&py_bool(!py_in(py_index(v_types.clone(), py_int(0)), v_allowed.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp42 = String::new();
tmp42.push_str("member.");
py_push_str_of(&mut tmp42, &v_method.clone());
tmp42.push_str(" の引数が正しくありません。");
py_string(tmp42)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("boolean");
		}
		if py_truthy(&{ let tmp43 = py_bool(py_in_strs(v_target_type.clone(), &["member", "user", "role"])); if !py_truthy(&tmp43) { tmp43 } else { py_bool(py_in_strs(v_method.clone(), &["has_permission", "has_any_permission", "has_all_permissions", "permissions"])) } }) {
			if py_truthy(&py_bool(py_eq(v_method.clone(), py_str_lit("permissions")))) {
				let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0), py_int(1)]), {
let mut tmp45 = String::new();
py_push_str_of(&mut tmp45, &v_target_type.clone());
tmp45.push_str(".permissions");
py_string(tmp45)
}], &py_nil());
			} else {
				if py_truthy(&py_bool(py_eq(v_method.clone(), py_str_lit("has_permission")))) {
					let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), {
let mut tmp47 = String::new();
py_push_str_of(&mut tmp47, &v_target_type.clone());
tmp47.push_str(".has_permission");
py_string(tmp47)
}], &py_nil());
				} else {
					let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), {
let mut tmp49 = String::new();
py_push_str_of(&mut tmp49, &v_target_type.clone());
tmp49.push_str(".");
py_push_str_of(&mut tmp49, &v_method.clone());
py_string(tmp49)
}], &py_nil());
				}
			}
			v_types = py_call(v_arg_types.get(), &[], &py_nil());
			if py_truthy(&{ let tmp50 = py_bool(!py_eq(v_method.clone(), py_str_lit("permissions"))); if !py_truthy(&tmp50) { tmp50 } else { v_types.clone() } }) {
				v_wanted = { if py_truthy(&py_bool(py_eq(v_method.clone(), py_str_lit("has_permission")))) { py_set_of(vec![py_str_lit("string"), py_str_lit("unknown")]) } else { py_set_of(vec![py_str_lit("list"), py_str_lit("unknown")]) } };
				if py_truthy(&py_bool(!py_in(py_index(v_types.clone(), py_int(0)), v_wanted.clone()))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp52 = String::new();
py_push_str_of(&mut tmp52, &v_method.clone());
tmp52.push_str(" の引数が正しくありません。");
py_string(tmp52)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
				let _ = fn_checker_Checker__check_permission_name_literal(v_self.get(), &[v_expr.get()], &py_nil());
			}
			if py_truthy(&{ let tmp53 = py_bool(py_compare(py_len(v_types.clone()), py_int(1)) > 0); if !py_truthy(&tmp53) { tmp53 } else { py_bool(!py_in_strs(py_index(v_types.clone(), py_int(1)), &["channel", "thread", "unknown"])) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp55 = String::new();
py_push_str_of(&mut tmp55, &v_method.clone());
tmp55.push_str(" の2番目はチャンネルにしてください。");
py_string(tmp55)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return { if py_truthy(&py_bool(py_eq(v_method.clone(), py_str_lit("permissions")))) { py_str_lit("list") } else { py_str_lit("boolean") } };
		}
		if py_truthy(&{ let tmp56 = py_bool(py_in_strs(v_target_type.clone(), &["channel", "thread"])); if !py_truthy(&tmp56) { tmp56 } else { py_bool(py_eq(v_method.clone(), py_str_lit("permissions_for"))) } }) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("channel.permissions_for")], &py_nil());
			v_types = py_call(v_arg_types.get(), &[], &py_nil());
			if py_truthy(&py_bool(!py_in_strs(py_index(v_types.clone(), py_int(0)), &["member", "user", "role", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("channel.permissions_for の引数はメンバーかロールにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("list");
		}
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp58 = String::new();
py_push_str_of(&mut tmp58, &py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_target_type.clone(), v_target_type.clone()));
tmp58.push_str("にメソッド ");
py_push_str_of(&mut tmp58, &v_method.clone());
tmp58.push_str(" はありません。");
py_string(tmp58)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("この形の呼び出しは使えません。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_permission_name_literal(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_expr: PyValue = py_pos(pos, kw, 0, "expr", py_missing());
	let mut v_first: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_names: PyValue = py_nil();
	if py_truthy(&py_unary_op(0, py_get_attr(v_expr.clone(), "args"))) {
		return py_nil();
	}
	v_first = py_index(py_get_attr(v_expr.clone(), "args"), py_int(0));
	v_names = py_list_of(vec![]);
	if py_truthy(&{ let tmp1 = py_bool(py_is_instance_named(v_first.clone(), &["Literal"])); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance_named(py_get_attr(v_first.clone(), "value"), &["str"])) } }) {
		v_names = py_list_of(vec![py_get_attr(v_first.clone(), "value")]);
	} else {
		if py_truthy(&py_bool(py_is_instance_named(v_first.clone(), &["ListLiteral"]))) {
			v_names = {
let tmp2 = py_get_attr(v_first.clone(), "items");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_item = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_item.set(tmp3);
	if !py_truthy(&{ let tmp4 = py_bool(py_is_instance_named(v_item.get(), &["Literal"])); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_is_instance_named(py_get_attr(v_item.get(), "value"), &["str"])) } }) { continue; }
	tmp1_out.push(py_to_str_value(py_get_attr(v_item.get(), "value")));
}
py_list_of(tmp1_out)
};
		}
	}
	for tmp2 in py_iter_of(&v_names.clone()) {
		v_name = tmp2;
		if py_truthy(&py_bool(!py_in(v_name.clone(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_bin_op(0, py_bin_op(0, py_bin_op(0, py_bin_op(0, {
let mut tmp4 = String::new();
tmp4.push_str("知らない権限 ");
py_push_str_of(&mut tmp4, &v_name.clone());
tmp4.push_str(" です。");
py_string(tmp4)
}, fn_errors_suggestion_suffix(py_nil(), &[v_name.clone(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())], &py_nil())), py_str_lit("使えるのは ")), py_join(py_str_lit("、"), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone()))), py_str_lit(" です。")), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_community_builtin(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let mut v_allowed_keys: PyValue = py_nil();
	let v_check_limit = PyCell::new(py_nil());
	let v_check_record = PyCell::new(py_nil());
	let mut v_extensions: PyValue = py_nil();
	let mut v_found: PyValue = py_nil();
	let v_key = PyCell::new(py_nil());
	let mut v_keys: PyValue = py_nil();
	let mut v_label: PyValue = py_nil();
	let mut v_options_arg: PyValue = py_nil();
	let mut v_options_index: PyValue = py_nil();
	let mut v_private_value: PyValue = py_nil();
	let mut v_record: PyValue = py_nil();
	let v_require = PyCell::new(py_nil());
	let v_require_members_intent = PyCell::new(py_nil());
	let mut v_second: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	let v_types = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let mut v_webhook_name: PyValue = py_nil();
	v_types.set({
let v_context = v_context.clone();
let v_expr = v_expr.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_scope = v_scope.clone();
let v_self = v_self.clone();
py_func_closure("types", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
return {
let tmp2 = py_get_attr(v_expr.get(), "args");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_arg = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_arg.set(tmp3);
	tmp1_out.push(fn_checker_Checker__check_expr(v_self.get(), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil()));
}
py_list_of(tmp1_out)
};
}))
});
	v_require.set({
let v_expr = v_expr.clone();
let v_name = v_name.clone();
let v_self = v_self.clone();
py_func_closure("require", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_counts: PyValue = py_pos(pos, kw, 0, "counts", py_missing());
let mut v_shape: PyValue = py_pos(pos, kw, 1, "shape", py_missing());
if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), v_counts.clone()))) {
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_name.get());
tmp2.push_str(" は ");
py_push_str_of(&mut tmp2, &v_shape.clone());
tmp2.push_str(" の形で書いてください。");
py_string(tmp2)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
}
py_nil()
}))
});
	v_check_limit.set({
let v_expr = v_expr.clone();
let v_name = v_name.clone();
let v_self = v_self.clone();
let v_value = v_value.clone();
py_func_closure("check_limit", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_arg: PyValue = py_pos(pos, kw, 0, "arg", py_missing());
let mut v_arg_type: PyValue = py_pos(pos, kw, 1, "arg_type", py_missing());
let mut v_maximum: PyValue = py_pos(pos, kw, 2, "maximum", py_missing());
if py_truthy(&py_bool(!py_in_strs(v_arg_type.clone(), &["number", "unknown"]))) {
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_name.get());
tmp2.push_str(" の件数は整数にしてください。");
py_string(tmp2)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
}
if py_truthy(&py_bool(py_is_instance_named(v_arg.clone(), &["Literal"]))) {
	v_value.set(py_get_attr(v_arg.clone(), "value"));
	if py_truthy(&{ let tmp3 = py_unary_op(0, py_bool(py_is_instance_named(v_value.get(), &["int", "float"]))); if py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(py_is_instance_named(v_value.get(), &["bool"])); if py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_unary_op(0, py_is_integer(py_builtin("float", &[v_value.get()], &py_nil()))); if py_truthy(&tmp5) { tmp5 } else { py_unary_op(0, py_bool({ let tmp6 = py_int(1); let tmp7 = v_value.get(); let tmp8 = v_maximum.clone(); py_compare(tmp6.clone(), tmp7.clone()) <= 0 && py_compare(tmp7.clone(), tmp8.clone()) <= 0 })) } } } } } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp10 = String::new();
py_push_str_of(&mut tmp10, &v_name.get());
tmp10.push_str(" の件数は1〜");
py_push_str_of(&mut tmp10, &v_maximum.clone());
tmp10.push_str("の整数にしてください。");
py_string(tmp10)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
}
py_nil()
}))
});
	v_check_record.set({
let v_expr = v_expr.clone();
let v_key = v_key.clone();
let v_name = v_name.clone();
let v_self = v_self.clone();
py_func_closure("check_record", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_arg: PyValue = py_pos(pos, kw, 0, "arg", py_missing());
let mut v_allowed: PyValue = py_pos(pos, kw, 1, "allowed", py_missing());
let mut v__value: PyValue = py_nil();
if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_arg.clone(), &["RecordLiteral"])))) {
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_name.get());
tmp2.push_str(" のオプションはレコードにしてください（例: {reason: \"理由\"}）。");
py_string(tmp2)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
}
for tmp3 in py_iter_of(&py_get_attr(v_arg.clone(), "items")) {
	let tmp4 = py_unpack(tmp3, 2);
	v_key.set(tmp4[0].clone());
	v__value = tmp4[1].clone();
	if py_truthy(&py_bool(!py_in(v_key.get(), v_allowed.clone()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp6 = String::new();
py_push_str_of(&mut tmp6, &v_name.get());
tmp6.push_str(" に ");
py_push_str_of(&mut tmp6, &v_key.get());
tmp6.push_str(" は書けません。使えるのは ");
py_string(tmp6)
}, py_join(py_str_lit("、"), py_builtin("sorted", &[v_allowed.clone()], &py_nil()))), py_str_lit(" です。")), py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
}
py_nil()
}))
});
	v_require_members_intent.set({
let v_expr = v_expr.clone();
let v_name = v_name.clone();
let v_self = v_self.clone();
py_func_closure("require_members_intent", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
if py_truthy(&{ let tmp1 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str_lit("guild_members"), py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "intents"))) } }) {
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_name.get());
tmp3.push_str(" には bot 宣言の intents に guild_members（特権intent）が必要です。");
py_string(tmp3)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
}
py_nil()
}))
});
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["find_channel", "find_role", "find_member"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str_lit("(guild, 名前かID)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp1 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"])); if py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_name.get());
tmp3.push_str(" は (guild, 名前かID) の形で書いてください。");
py_string(tmp3)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_index(py_dict_of(vec![py_str_lit("find_channel"), py_str_lit("channel"), py_str_lit("find_role"), py_str_lit("role"), py_str_lit("find_member"), py_str_lit("member")]), v_name.get());
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("fetch_member")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str_lit("(guild, メンバーID)")], &py_nil());
		let _ = py_call(v_require_members_intent.get(), &[], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp4 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"])); if py_truthy(&tmp4) { tmp4 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("fetch_member は (guild, メンバーID) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("member");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["search_members", "search_roles", "search_channels"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(3)]), py_str_lit("(guild, キーワード, 件数)")], &py_nil());
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("search_members")))) {
			let _ = py_call(v_require_members_intent.get(), &[], &py_nil());
		}
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp5 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"])); if py_truthy(&tmp5) { tmp5 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp7 = String::new();
py_push_str_of(&mut tmp7, &v_name.get());
tmp7.push_str(" は (guild, キーワード, 件数) の形で書いてください。件数は必須です。");
py_string(tmp7)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_limit.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_index(v_found.clone(), py_int(2)), py_int(100)], &py_nil());
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("list_members")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str_lit("(guild, 件数)")], &py_nil());
		let _ = py_call(v_require_members_intent.get(), &[], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("list_members は (guild, 件数) の形で書いてください。件数は必須です。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_limit.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_index(v_found.clone(), py_int(1)), py_int(1000)], &py_nil());
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["list_roles", "list_categories"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("(guild)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp9 = String::new();
py_push_str_of(&mut tmp9, &v_name.get());
tmp9.push_str(" は (guild) の形で書いてください。");
py_string(tmp9)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("list_channels")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("(guild) か (guild, 種類)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("list_channels は (guild) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)))) {
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("list_channels の種類は文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			v_second = py_index(py_get_attr(v_expr.get(), "args"), py_int(1));
			if py_truthy(&{ let tmp10 = py_bool(py_is_instance_named(v_second.clone(), &["Literal"])); if !py_truthy(&tmp10) { tmp10 } else { py_bool(!py_in_strs(py_get_attr(v_second.clone(), "value"), &["text", "voice", "category", "news", "stage_voice", "forum", "media", "public_thread", "private_thread", "news_thread"])) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("チャンネルの種類が正しくありません（例: \"text\"、\"voice\"、\"category\"）。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["create_dm", "open_dm"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("(member)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["member", "user", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp12 = String::new();
py_push_str_of(&mut tmp12, &v_name.get());
tmp12.push_str(" の引数はメンバーにしてください。");
py_string(tmp12)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("channel");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("role_members")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("(role)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["role", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("role_members の引数はロールにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_invite")))) {
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("(channel) か (channel, {max_age: 秒数})")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "thread", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("create_invite の1番目はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)))) {
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_set_of(vec![py_str_lit("max_age"), py_str_lit("max_uses"), py_str_lit("temporary"), py_str_lit("unique"), py_str_lit("reason")])], &py_nil());
			v_record = py_index(py_get_attr(v_expr.get(), "args"), py_int(1));
			if py_truthy(&py_bool(py_is_instance_named(v_record.clone(), &["RecordLiteral"]))) {
				for tmp13 in py_iter_of(&py_get_attr(v_record.clone(), "items")) {
					let tmp14 = py_unpack(tmp13, 2);
					v_key.set(tmp14[0].clone());
					v_value.set(tmp14[1].clone());
					if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_value.get(), &["Literal"])))) {
						continue;
					}
					if py_truthy(&{ let tmp15 = py_bool(py_eq(v_key.get(), py_str_lit("max_age"))); if !py_truthy(&tmp15) { tmp15 } else { py_unary_op(0, { let tmp16 = py_bool(py_is_instance_named(py_get_attr(v_value.get(), "value"), &["int", "float"])); if !py_truthy(&tmp16) { tmp16 } else { { let tmp17 = py_is_integer(py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_nil())); if !py_truthy(&tmp17) { tmp17 } else { py_bool({ let tmp18 = py_int(0); let tmp19 = py_get_attr(v_value.get(), "value"); let tmp20 = py_int(604800); py_compare(tmp18.clone(), tmp19.clone()) <= 0 && py_compare(tmp19.clone(), tmp20.clone()) <= 0 }) } } } }) } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("max_age は0〜604800秒の整数にしてください（0は無期限）。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
					if py_truthy(&{ let tmp21 = py_bool(py_eq(v_key.get(), py_str_lit("max_uses"))); if !py_truthy(&tmp21) { tmp21 } else { py_unary_op(0, { let tmp22 = py_bool(py_is_instance_named(py_get_attr(v_value.get(), "value"), &["int", "float"])); if !py_truthy(&tmp22) { tmp22 } else { { let tmp23 = py_is_integer(py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_nil())); if !py_truthy(&tmp23) { tmp23 } else { py_bool({ let tmp24 = py_int(0); let tmp25 = py_get_attr(v_value.get(), "value"); let tmp26 = py_int(100); py_compare(tmp24.clone(), tmp25.clone()) <= 0 && py_compare(tmp25.clone(), tmp26.clone()) <= 0 }) } } } }) } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("max_uses は0〜100の整数にしてください（0は無制限）。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
				}
			}
		}
		return py_str_lit("invite");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("list_invites")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("(guild) か (channel)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "channel", "thread", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("list_invites は (guild) か (channel) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_webhook")))) {
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("(channel, 名前)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp27 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "thread", "unknown"])); if py_truthy(&tmp27) { tmp27 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("create_webhook は (channel, 名前) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), &["Literal"]))) {
			v_webhook_name = py_strip(py_to_str_value(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), "value")), py_nil(), 0);
			if py_truthy(&{ let tmp31 = py_unary_op(0, py_bool({ let tmp28 = py_int(1); let tmp29 = py_len(v_webhook_name.clone()); let tmp30 = py_int(80); py_compare(tmp28.clone(), tmp29.clone()) <= 0 && py_compare(tmp29.clone(), tmp30.clone()) <= 0 })); if py_truthy(&tmp31) { tmp31 } else { { let tmp32 = py_bool(py_in(py_str_lit("discord"), py_lower(v_webhook_name.clone()))); if py_truthy(&tmp32) { tmp32 } else { py_bool(py_in(py_str_lit("clyde"), py_lower(v_webhook_name.clone()))) } } } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("Webhookの名前は1〜80文字で、discord / clyde を含められません。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_set_of(vec![py_str_lit("reason")])], &py_nil());
		}
		return py_str_lit("webhook");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("list_webhooks")))) {
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("(channel) か (guild)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "thread", "guild", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("list_webhooks は (channel) か (guild) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["create_thread", "create_forum_post"]))) {
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_thread")))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("(channel, 名前)")], &py_nil());
		} else {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(3), py_int(4)]), py_str_lit("(channel, 名前, 本文)")], &py_nil());
		}
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp33 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "thread", "unknown"])); if py_truthy(&tmp33) { tmp33 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp35 = String::new();
py_push_str_of(&mut tmp35, &v_name.get());
tmp35.push_str(" は (channel, 名前) の形で書いてください。");
py_string(tmp35)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp36 = py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), &["Literal"])); if !py_truthy(&tmp36) { tmp36 } else { py_unary_op(0, py_bool({ let tmp37 = py_int(1); let tmp38 = py_len(py_strip(py_to_str_value(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), "value")), py_nil(), 0)); let tmp39 = py_int(100); py_compare(tmp37.clone(), tmp38.clone()) <= 0 && py_compare(tmp38.clone(), tmp39.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("スレッドの名前は1〜100文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_options_index = { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_thread")))) { py_int(2) } else { py_int(3) } };
		if py_truthy(&{ let tmp40 = py_bool(py_eq(v_name.get(), py_str_lit("create_forum_post"))); if !py_truthy(&tmp40) { tmp40 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(2)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("create_forum_post の本文は文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_private_value = py_bool(false);
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), v_options_index.clone()) > 0)) {
			v_allowed_keys = { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_thread")))) { py_set_of(vec![py_str_lit("message"), py_str_lit("private"), py_str_lit("auto_archive_minutes"), py_str_lit("slowmode"), py_str_lit("invitable"), py_str_lit("reason")]) } else { py_set_of(vec![py_str_lit("tags"), py_str_lit("auto_archive_minutes"), py_str_lit("slowmode"), py_str_lit("reason")]) } };
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), v_options_index.clone()), v_allowed_keys.clone()], &py_nil());
			v_record = py_index(py_get_attr(v_expr.get(), "args"), v_options_index.clone());
			if py_truthy(&py_bool(py_is_instance_named(v_record.clone(), &["RecordLiteral"]))) {
				for tmp41 in py_iter_of(&py_get_attr(v_record.clone(), "items")) {
					let tmp42 = py_unpack(tmp41, 2);
					v_key.set(tmp42[0].clone());
					v_value.set(tmp42[1].clone());
					if py_truthy(&py_bool(py_eq(v_key.get(), py_str_lit("private")))) {
						v_private_value = { if py_truthy(&py_bool(py_is_instance_named(v_value.get(), &["Literal"]))) { py_get_attr(v_value.get(), "value") } else { py_nil() } };
					}
					if py_truthy(&py_bool(py_eq(v_key.get(), py_str_lit("tags")))) {
						let _ = fn_checker_Checker__check_string_list_literal(v_self.get(), &[v_key.get(), v_value.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
					}
					if py_truthy(&{ let tmp43 = py_bool(py_eq(v_key.get(), py_str_lit("auto_archive_minutes"))); if !py_truthy(&tmp43) { tmp43 } else { { let tmp44 = py_bool(py_is_instance_named(v_value.get(), &["Literal"])); if !py_truthy(&tmp44) { tmp44 } else { py_bool(!py_in(py_get_attr(v_value.get(), "value"), G_COMMANDS_THREAD_AUTO_ARCHIVE_MINUTES.with(|c| c.borrow().clone()))) } } } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("auto_archive_minutes は60、1440、4320、10080のどれかにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
					if py_truthy(&{ let tmp45 = py_bool(py_eq(v_key.get(), py_str_lit("slowmode"))); if !py_truthy(&tmp45) { tmp45 } else { { let tmp46 = py_bool(py_is_instance_named(v_value.get(), &["Literal"])); if !py_truthy(&tmp46) { tmp46 } else { py_unary_op(0, { let tmp47 = py_is_integer(py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_nil())); if !py_truthy(&tmp47) { tmp47 } else { py_bool({ let tmp48 = py_int(0); let tmp49 = py_get_attr(v_value.get(), "value"); let tmp50 = py_int(21600); py_compare(tmp48.clone(), tmp49.clone()) <= 0 && py_compare(tmp49.clone(), tmp50.clone()) <= 0 }) } }) } } } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("slowmode は0〜21600秒の整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
				}
			}
		}
		if py_truthy(&{ let tmp51 = py_bool(py_eq(v_name.get(), py_str_lit("create_forum_post"))); if py_truthy(&tmp51) { tmp51 } else { py_bool(py_is(v_private_value.clone(), py_bool(false))) } }) {
			let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		} else {
			if py_truthy(&py_bool(py_is(v_private_value.clone(), py_bool(true)))) {
				let _ = fn_checker_Checker__require_permission(v_self.get(), &[py_str_lit("create_private_thread"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
			} else {
				let _ = fn_checker_Checker__require_permission(v_self.get(), &[py_str_lit("create_thread"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
				let _ = fn_checker_Checker__require_permission(v_self.get(), &[py_str_lit("create_private_thread"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
			}
		}
		return py_str_lit("thread");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("list_threads")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("(guild) か (channel, 件数)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "channel", "thread", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("list_threads は (guild) か (channel) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)))) {
			let _ = py_call(v_check_limit.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_index(v_found.clone(), py_int(1)), py_int(100)], &py_nil());
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("find_thread")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str_lit("(guild, 名前かID)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp52 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"])); if py_truthy(&tmp52) { tmp52 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("find_thread は (guild, 名前かID) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("thread");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_forum_tag")))) {
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("(channel, 名前)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp53 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "unknown"])); if py_truthy(&tmp53) { tmp53 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("create_forum_tag は (channel, 名前) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp54 = py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), &["Literal"])); if !py_truthy(&tmp54) { tmp54 } else { py_unary_op(0, py_bool({ let tmp55 = py_int(1); let tmp56 = py_len(py_strip(py_to_str_value(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), "value")), py_nil(), 0)); let tmp57 = py_int(20); py_compare(tmp55.clone(), tmp56.clone()) <= 0 && py_compare(tmp56.clone(), tmp57.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("フォーラムタグの名前は1〜20文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_set_of(vec![py_str_lit("emoji"), py_str_lit("moderated"), py_str_lit("reason")])], &py_nil());
		}
		return py_str_lit("forum_tag");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("list_forum_tags")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("(channel)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("list_forum_tags は (channel) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("start_stage")))) {
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("(channel, トピック)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp58 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "unknown"])); if py_truthy(&tmp58) { tmp58 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("start_stage は (channel, トピック) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp59 = py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), &["Literal"])); if !py_truthy(&tmp59) { tmp59 } else { py_unary_op(0, py_bool({ let tmp60 = py_int(1); let tmp61 = py_len(py_strip(py_to_str_value(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), "value")), py_nil(), 0)); let tmp62 = py_int(120); py_compare(tmp60.clone(), tmp61.clone()) <= 0 && py_compare(tmp61.clone(), tmp62.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("ステージのトピックは1〜120文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_set_of(vec![py_str_lit("privacy"), py_str_lit("send_start_notification"), py_str_lit("scheduled_event"), py_str_lit("reason")])], &py_nil());
		}
		return py_str_lit("stage_instance");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("stage_instance")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("(channel)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("stage_instance は (channel) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("stage_instance");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_scheduled_event")))) {
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str_lit("(名前, {start_at: 日時})")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("create_scheduled_event の名前は文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp63 = py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), &["Literal"])); if !py_truthy(&tmp63) { tmp63 } else { py_unary_op(0, py_bool({ let tmp64 = py_int(1); let tmp65 = py_len(py_strip(py_to_str_value(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), "value")), py_nil(), 0)); let tmp66 = py_int(100); py_compare(tmp64.clone(), tmp65.clone()) <= 0 && py_compare(tmp65.clone(), tmp66.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("スケジュールイベントの名前は1〜100文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_set_of(vec![py_str_lit("start_at"), py_str_lit("end_at"), py_str_lit("channel"), py_str_lit("location"), py_str_lit("description"), py_str_lit("entity_type"), py_str_lit("privacy"), py_str_lit("image"), py_str_lit("reason")])], &py_nil());
		v_record = py_index(py_get_attr(v_expr.get(), "args"), py_int(1));
		if py_truthy(&py_bool(py_is_instance_named(v_record.clone(), &["RecordLiteral"]))) {
			v_keys = {
let tmp2 = py_get_attr(v_record.clone(), "items");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v__value = PyCell::new(py_nil());
let v_key = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 2);
	v_key.set(tmp4[0].clone());
	v__value.set(tmp4[1].clone());
	tmp1_out.push(v_key.get());
}
py_set_of(tmp1_out)
};
			if py_truthy(&py_bool(!py_in(py_str_lit("start_at"), v_keys.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("create_scheduled_event には start_at が必要です。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			for tmp67 in py_iter_of(&py_get_attr(v_record.clone(), "items")) {
				let tmp68 = py_unpack(tmp67, 2);
				v_key.set(tmp68[0].clone());
				v_value.set(tmp68[1].clone());
				if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_value.get(), &["Literal"])))) {
					continue;
				}
				v_text = py_to_str_value(py_get_attr(v_value.get(), "value"));
				if py_truthy(&py_bool(py_in_strs(v_key.get(), &["start_at", "end_at"]))) {
					let _ = fn_checker_Checker__check_datetime_text(v_self.get(), &[v_text.clone(), py_get_attr(v_expr.get(), "line"), v_key.get()], &py_nil());
				}
				if py_truthy(&{ let tmp69 = py_bool(py_eq(v_key.get(), py_str_lit("entity_type"))); if !py_truthy(&tmp69) { tmp69 } else { py_bool(!py_in(v_text.clone(), G_COMMANDS_SCHEDULED_EVENT_ENTITY_TYPES.with(|c| c.borrow().clone()))) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("entity_type は voice、stage_instance、external のどれかにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
				if py_truthy(&{ let tmp70 = py_bool(py_eq(v_key.get(), py_str_lit("privacy"))); if !py_truthy(&tmp70) { tmp70 } else { py_bool(!py_in(v_text.clone(), G_COMMANDS_SCHEDULED_EVENT_PRIVACY_LEVELS.with(|c| c.borrow().clone()))) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("privacy は guild_only にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
				if py_truthy(&{ let tmp71 = py_bool(py_eq(v_key.get(), py_str_lit("description"))); if !py_truthy(&tmp71) { tmp71 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(1000)) > 0) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("description は1000文字以内にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
				if py_truthy(&{ let tmp72 = py_bool(py_eq(v_key.get(), py_str_lit("location"))); if !py_truthy(&tmp72) { tmp72 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(100)) > 0) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("location は100文字以内にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
				if py_truthy(&py_bool(py_eq(v_key.get(), py_str_lit("image")))) {
					let _ = fn_checker_Checker__check_asset_path(v_self.get(), &[v_text.clone(), py_get_attr(v_expr.get(), "line"), v_key.get(), py_set_of(vec![py_str_lit(".png"), py_str_lit(".jpg"), py_str_lit(".jpeg"), py_str_lit(".gif"), py_str_lit(".webp")])], &py_nil());
				}
			}
		}
		return py_str_lit("scheduled_event");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("list_scheduled_events")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("(guild)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("list_scheduled_events は (guild) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("find_scheduled_event")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str_lit("(guild, 名前かID)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp73 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"])); if py_truthy(&tmp73) { tmp73 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("find_scheduled_event は (guild, 名前かID) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("scheduled_event");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("fetch_audit_logs")))) {
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("(guild, 件数)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("fetch_audit_logs は (guild, 件数) の形で書いてください。件数は必須です。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_limit.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_index(v_found.clone(), py_int(1)), py_int(100)], &py_nil());
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_set_of(vec![py_str_lit("action"), py_str_lit("user"), py_str_lit("before"), py_str_lit("after"), py_str_lit("oldest_first")])], &py_nil());
			v_record = py_index(py_get_attr(v_expr.get(), "args"), py_int(2));
			if py_truthy(&py_bool(py_is_instance_named(v_record.clone(), &["RecordLiteral"]))) {
				for tmp74 in py_iter_of(&py_get_attr(v_record.clone(), "items")) {
					let tmp75 = py_unpack(tmp74, 2);
					v_key.set(tmp75[0].clone());
					v_value.set(tmp75[1].clone());
					if py_truthy(&{ let tmp76 = py_bool(py_eq(v_key.get(), py_str_lit("action"))); if !py_truthy(&tmp76) { tmp76 } else { { let tmp77 = py_bool(py_is_instance_named(v_value.get(), &["Literal"])); if !py_truthy(&tmp77) { tmp77 } else { py_bool(!py_in(py_to_str_value(py_get_attr(v_value.get(), "value")), G_COMMANDS_AUDIT_LOG_ACTIONS.with(|c| c.borrow().clone()))) } } } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, {
let mut tmp79 = String::new();
tmp79.push_str("知らない監査ログの操作 ");
py_push_str_of(&mut tmp79, &py_get_attr(v_value.get(), "value"));
tmp79.push_str(" です。");
py_string(tmp79)
}, fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_value.get(), "value"), G_COMMANDS_AUDIT_LOG_ACTIONS.with(|c| c.borrow().clone())], &py_nil())), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
				}
			}
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_automod_rule")))) {
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str_lit("(名前, {keywords: [...]})")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("create_automod_rule の名前は文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp80 = py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), &["Literal"])); if !py_truthy(&tmp80) { tmp80 } else { py_unary_op(0, py_bool({ let tmp81 = py_int(1); let tmp82 = py_len(py_strip(py_to_str_value(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), "value")), py_nil(), 0)); let tmp83 = py_int(100); py_compare(tmp81.clone(), tmp82.clone()) <= 0 && py_compare(tmp82.clone(), tmp83.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("AutoModルールの名前は1〜100文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_set_of(vec![py_str_lit("trigger_type"), py_str_lit("event_type"), py_str_lit("keywords"), py_str_lit("regex_patterns"), py_str_lit("presets"), py_str_lit("allow_list"), py_str_lit("mention_limit"), py_str_lit("mention_raid_protection"), py_str_lit("actions"), py_str_lit("alert_channel"), py_str_lit("timeout_minutes"), py_str_lit("custom_message"), py_str_lit("enabled"), py_str_lit("exempt_roles"), py_str_lit("exempt_channels"), py_str_lit("reason")])], &py_nil());
		v_record = py_index(py_get_attr(v_expr.get(), "args"), py_int(1));
		if py_truthy(&py_bool(py_is_instance_named(v_record.clone(), &["RecordLiteral"]))) {
			for tmp84 in py_iter_of(&py_get_attr(v_record.clone(), "items")) {
				let tmp85 = py_unpack(tmp84, 2);
				v_key.set(tmp85[0].clone());
				v_value.set(tmp85[1].clone());
				if py_truthy(&py_bool(py_in_strs(v_key.get(), &["keywords", "regex_patterns", "presets", "allow_list", "actions"]))) {
					let _ = fn_checker_Checker__check_string_list_literal(v_self.get(), &[v_key.get(), v_value.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
				}
				if py_truthy(&py_bool(py_is_instance_named(v_value.get(), &["Literal"]))) {
					v_text = py_to_str_value(py_get_attr(v_value.get(), "value"));
					if py_truthy(&{ let tmp86 = py_bool(py_eq(v_key.get(), py_str_lit("trigger_type"))); if !py_truthy(&tmp86) { tmp86 } else { py_bool(!py_in(v_text.clone(), G_COMMANDS_AUTOMOD_TRIGGER_TYPES.with(|c| c.borrow().clone()))) } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, py_str_lit("trigger_type は "), py_join(py_str_lit("、"), py_builtin("sorted", &[G_COMMANDS_AUTOMOD_TRIGGER_TYPES.with(|c| c.borrow().clone())], &py_nil()))), py_str_lit(" のどれかにしてください。")), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
					if py_truthy(&{ let tmp87 = py_bool(py_eq(v_key.get(), py_str_lit("event_type"))); if !py_truthy(&tmp87) { tmp87 } else { py_bool(!py_in(v_text.clone(), G_COMMANDS_AUTOMOD_EVENT_TYPES.with(|c| c.borrow().clone()))) } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("event_type は message_send か member_update にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
					if py_truthy(&{ let tmp88 = py_bool(py_eq(v_key.get(), py_str_lit("custom_message"))); if !py_truthy(&tmp88) { tmp88 } else { py_bool(py_compare(py_len(v_text.clone()), py_int(150)) > 0) } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("custom_message は150文字以内にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
					if py_truthy(&{ let tmp89 = py_bool(py_eq(v_key.get(), py_str_lit("mention_limit"))); if !py_truthy(&tmp89) { tmp89 } else { py_unary_op(0, { let tmp90 = py_is_integer(py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_nil())); if !py_truthy(&tmp90) { tmp90 } else { py_bool({ let tmp91 = py_int(1); let tmp92 = py_get_attr(v_value.get(), "value"); let tmp93 = py_int(50); py_compare(tmp91.clone(), tmp92.clone()) <= 0 && py_compare(tmp92.clone(), tmp93.clone()) <= 0 }) } }) } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("mention_limit は1〜50の整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
					if py_truthy(&{ let tmp94 = py_bool(py_eq(v_key.get(), py_str_lit("timeout_minutes"))); if !py_truthy(&tmp94) { tmp94 } else { py_unary_op(0, { let tmp95 = py_is_integer(py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_nil())); if !py_truthy(&tmp95) { tmp95 } else { py_bool({ let tmp96 = py_int(1); let tmp97 = py_get_attr(v_value.get(), "value"); let tmp98 = py_int(40320); py_compare(tmp96.clone(), tmp97.clone()) <= 0 && py_compare(tmp97.clone(), tmp98.clone()) <= 0 }) } }) } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("timeout_minutes は1〜40320の整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
				}
			}
		}
		return py_str_lit("automod_rule");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("list_automod_rules")))) {
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("(guild)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("list_automod_rules は (guild) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["create_emoji", "create_sticker", "create_soundboard_sound"]))) {
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("(名前, ファイルの相対パス)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp99 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"])); if py_truthy(&tmp99) { tmp99 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp101 = String::new();
py_push_str_of(&mut tmp101, &v_name.get());
tmp101.push_str(" は (名前, ファイルの相対パス) の形で書いてください。");
py_string(tmp101)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), &["Literal"]))) {
			v_label = py_strip(py_to_str_value(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), "value")), py_nil(), 0);
			if py_truthy(&{ let tmp102 = py_bool(py_eq(v_name.get(), py_str_lit("create_emoji"))); if !py_truthy(&tmp102) { tmp102 } else { py_unary_op(0, { let tmp106 = py_bool({ let tmp103 = py_int(2); let tmp104 = py_len(v_label.clone()); let tmp105 = py_int(32); py_compare(tmp103.clone(), tmp104.clone()) <= 0 && py_compare(tmp104.clone(), tmp105.clone()) <= 0 }); if !py_truthy(&tmp106) { tmp106 } else { py_str_pred(py_replace(v_label.clone(), py_str_lit("_"), py_str_lit(""), py_nil()), 2) } }) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("絵文字の名前は英数字と _ で2〜32文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&{ let tmp107 = py_bool(!py_eq(v_name.get(), py_str_lit("create_emoji"))); if !py_truthy(&tmp107) { tmp107 } else { py_unary_op(0, py_bool({ let tmp108 = py_int(2); let tmp109 = py_len(v_label.clone()); let tmp110 = py_int(32); py_compare(tmp108.clone(), tmp109.clone()) <= 0 && py_compare(tmp109.clone(), tmp110.clone()) <= 0 })) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp112 = String::new();
py_push_str_of(&mut tmp112, &v_name.get());
tmp112.push_str(" の名前は2〜32文字にしてください。");
py_string(tmp112)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
		}
		if py_truthy(&py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), &["Literal"]))) {
			v_extensions = { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_emoji")))) { py_set_of(vec![py_str_lit(".png"), py_str_lit(".jpg"), py_str_lit(".jpeg"), py_str_lit(".gif")]) } else { { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_sticker")))) { py_set_of(vec![py_str_lit(".png"), py_str_lit(".apng"), py_str_lit(".gif"), py_str_lit(".json")]) } else { py_set_of(vec![py_str_lit(".mp3"), py_str_lit(".ogg")]) } } } };
			let _ = fn_checker_Checker__check_asset_path(v_self.get(), &[py_to_str_value(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), "value")), py_get_attr(v_expr.get(), "line"), v_name.get(), v_extensions.clone()], &py_nil());
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			v_allowed_keys = py_index(py_dict_of(vec![py_str_lit("create_emoji"), py_set_of(vec![py_str_lit("roles"), py_str_lit("reason")]), py_str_lit("create_sticker"), py_set_of(vec![py_str_lit("description"), py_str_lit("emoji"), py_str_lit("reason")]), py_str_lit("create_soundboard_sound"), py_set_of(vec![py_str_lit("volume"), py_str_lit("emoji"), py_str_lit("reason")])]), v_name.get());
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), v_allowed_keys.clone()], &py_nil());
			v_record = py_index(py_get_attr(v_expr.get(), "args"), py_int(2));
			if py_truthy(&py_bool(py_is_instance_named(v_record.clone(), &["RecordLiteral"]))) {
				for tmp113 in py_iter_of(&py_get_attr(v_record.clone(), "items")) {
					let tmp114 = py_unpack(tmp113, 2);
					v_key.set(tmp114[0].clone());
					v_value.set(tmp114[1].clone());
					if py_truthy(&{ let tmp115 = py_bool(py_eq(v_key.get(), py_str_lit("volume"))); if !py_truthy(&tmp115) { tmp115 } else { { let tmp116 = py_bool(py_is_instance_named(v_value.get(), &["Literal"])); if !py_truthy(&tmp116) { tmp116 } else { py_unary_op(0, py_bool({ let tmp117 = py_int(0); let tmp118 = py_get_attr(v_value.get(), "value"); let tmp119 = py_int(1); py_compare(tmp117.clone(), tmp118.clone()) <= 0 && py_compare(tmp118.clone(), tmp119.clone()) <= 0 })) } } } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("volume は0〜1にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
					if py_truthy(&{ let tmp120 = py_bool(py_eq(v_key.get(), py_str_lit("description"))); if !py_truthy(&tmp120) { tmp120 } else { { let tmp121 = py_bool(py_is_instance_named(v_value.get(), &["Literal"])); if !py_truthy(&tmp121) { tmp121 } else { py_bool(py_compare(py_len(py_to_str_value(py_get_attr(v_value.get(), "value"))), py_int(100)) > 0) } } } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("description は100文字以内にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
				}
			}
		}
		return py_index(py_dict_of(vec![py_str_lit("create_emoji"), py_str_lit("emoji"), py_str_lit("create_sticker"), py_str_lit("sticker"), py_str_lit("create_soundboard_sound"), py_str_lit("soundboard_sound")]), v_name.get());
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["list_emojis", "list_stickers", "list_soundboard_sounds"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("(guild)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp123 = String::new();
py_push_str_of(&mut tmp123, &v_name.get());
tmp123.push_str(" は (guild) の形で書いてください。");
py_string(tmp123)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["find_emoji", "find_sticker", "find_soundboard_sound"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str_lit("(guild, 名前かID)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp124 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["guild", "unknown"])); if py_truthy(&tmp124) { tmp124 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp126 = String::new();
py_push_str_of(&mut tmp126, &v_name.get());
tmp126.push_str(" は (guild, 名前かID) の形で書いてください。");
py_string(tmp126)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_index(py_dict_of(vec![py_str_lit("find_emoji"), py_str_lit("emoji"), py_str_lit("find_sticker"), py_str_lit("sticker"), py_str_lit("find_soundboard_sound"), py_str_lit("soundboard_sound")]), v_name.get());
	}
	let _ = fn_checker_Checker__require_permission(v_self.get(), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
	let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2), py_int(3)]), py_str_lit("(名前) など")], &py_nil());
	v_found = py_call(v_types.get(), &[], &py_nil());
	if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp128 = String::new();
py_push_str_of(&mut tmp128, &v_name.get());
tmp128.push_str(" の名前は文字列にしてください。");
py_string(tmp128)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp129 = py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), &["Literal"])); if !py_truthy(&tmp129) { tmp129 } else { py_unary_op(0, py_bool({ let tmp130 = py_int(1); let tmp131 = py_len(py_strip(py_to_str_value(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), "value")), py_nil(), 0)); let tmp132 = py_int(100); py_compare(tmp130.clone(), tmp131.clone()) <= 0 && py_compare(tmp131.clone(), tmp132.clone()) <= 0 })) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp134 = String::new();
py_push_str_of(&mut tmp134, &v_name.get());
tmp134.push_str(" の名前は1〜100文字にしてください。");
py_string(tmp134)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
	v_options_arg = py_nil();
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)) >= 0)) {
		v_second = py_index(py_get_attr(v_expr.get(), "args"), py_int(1));
		if py_truthy(&py_bool(py_is_instance_named(v_second.clone(), &["RecordLiteral"]))) {
			v_options_arg = v_second.clone();
		} else {
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp136 = String::new();
py_push_str_of(&mut tmp136, &v_name.get());
tmp136.push_str(" の2番目は文字列かオプションのレコードにしてください。");
py_string(tmp136)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			} else {
				if py_truthy(&{ let tmp137 = py_bool(py_eq(v_name.get(), py_str_lit("create_channel"))); if !py_truthy(&tmp137) { tmp137 } else { { let tmp138 = py_bool(py_is_instance_named(v_second.clone(), &["Literal"])); if !py_truthy(&tmp138) { tmp138 } else { py_bool(!py_in_strs(py_get_attr(v_second.clone(), "value"), &["text", "voice", "category", "news", "stage_voice", "forum", "media"])) } } } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("チャンネルの種類は text、voice、category、news、stage_voice、forum、media のどれかです。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				} else {
					if py_truthy(&{ let tmp139 = py_bool(py_eq(v_name.get(), py_str_lit("create_role"))); if !py_truthy(&tmp139) { tmp139 } else { { let tmp140 = py_bool(py_is_instance_named(v_second.clone(), &["Literal"])); if !py_truthy(&tmp140) { tmp140 } else { { let tmp141 = py_get_attr(v_second.clone(), "value"); if !py_truthy(&tmp141) { tmp141 } else { py_unary_op(0, py_call(py_module_attr_lit("re", "fullmatch"), &[py_str_lit("#[0-9A-Fa-f]{6}"), py_to_str_value(py_get_attr(v_second.clone(), "value"))], &py_nil())) } } } } } }) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("color は #RRGGBB の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
				}
			}
		}
	}
	if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
		if py_truthy(&py_bool(!py_is(v_options_arg.clone(), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp143 = String::new();
py_push_str_of(&mut tmp143, &v_name.get());
tmp143.push_str(" のオプションは1つだけ書けます。");
py_string(tmp143)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_options_arg = py_index(py_get_attr(v_expr.get(), "args"), py_int(2));
	}
	if py_truthy(&py_bool(!py_is(v_options_arg.clone(), py_nil()))) {
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_channel")))) {
			let _ = py_call(v_check_record.get(), &[v_options_arg.clone(), py_set_of(vec![py_str_lit("category"), py_str_lit("topic"), py_str_lit("position"), py_str_lit("slowmode"), py_str_lit("nsfw"), py_str_lit("reason"), py_str_lit("bitrate"), py_str_lit("user_limit"), py_str_lit("default_sort_order"), py_str_lit("default_layout"), py_str_lit("require_tag"), py_str_lit("default_thread_slowmode"), py_str_lit("default_reaction_emoji")])], &py_nil());
		} else {
			let _ = py_call(v_check_record.get(), &[v_options_arg.clone(), py_set_of(vec![py_str_lit("color"), py_str_lit("permissions"), py_str_lit("hoist"), py_str_lit("mentionable"), py_str_lit("position"), py_str_lit("reason")])], &py_nil());
			if py_truthy(&py_bool(py_is_instance_named(v_options_arg.clone(), &["RecordLiteral"]))) {
				for tmp144 in py_iter_of(&py_get_attr(v_options_arg.clone(), "items")) {
					let tmp145 = py_unpack(tmp144, 2);
					v_key.set(tmp145[0].clone());
					v_value.set(tmp145[1].clone());
					if py_truthy(&py_bool(py_eq(v_key.get(), py_str_lit("permissions")))) {
						let _ = fn_checker_Checker__check_permission_list(v_self.get(), &[v_value.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_expr.get(), "line"), py_str_lit("permissions")], &py_nil());
					}
				}
			}
		}
	}
	return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("create_role")))) { py_str_lit("role") } else { py_str_lit("channel") } };
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_builtin(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let mut v__value: PyValue = py_nil();
	let mut v_allowed: PyValue = py_nil();
	let mut v_bot: PyValue = py_nil();
	let v_counts = PyCell::new(py_nil());
	let mut v_decl: PyValue = py_nil();
	let mut v_declared: PyValue = py_nil();
	let mut v_default_type: PyValue = py_nil();
	let mut v_delay: PyValue = py_nil();
	let mut v_env_name: PyValue = py_nil();
	let mut v_field_decl: PyValue = py_nil();
	let mut v_field_name: PyValue = py_nil();
	let mut v_found: PyValue = py_nil();
	let mut v_high: PyValue = py_nil();
	let mut v_history_name: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_known: PyValue = py_nil();
	let v_literal = PyCell::new(py_nil());
	let mut v_low: PyValue = py_nil();
	let mut v_name_arg: PyValue = py_nil();
	let mut v_options: PyValue = py_nil();
	let mut v_override: PyValue = py_nil();
	let mut v_problem: PyValue = py_nil();
	let mut v_reminder_name: PyValue = py_nil();
	let v_require = PyCell::new(py_nil());
	let mut v_scope_name: PyValue = py_nil();
	let v_types = PyCell::new(py_nil());
	let mut v_tz_index: PyValue = py_nil();
	let mut v_tz_value: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	let mut v_value_type: PyValue = py_nil();
	v_types.set({
let v_context = v_context.clone();
let v_expr = v_expr.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_scope = v_scope.clone();
let v_self = v_self.clone();
py_func_closure("types", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
return {
let tmp2 = py_get_attr(v_expr.get(), "args");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_arg = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_arg.set(tmp3);
	tmp1_out.push(fn_checker_Checker__check_expr(v_self.get(), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil()));
}
py_list_of(tmp1_out)
};
}))
});
	v_require.set({
let v_expr = v_expr.clone();
let v_name = v_name.clone();
let v_self = v_self.clone();
py_func_closure("require", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_counts: PyValue = py_pos(pos, kw, 0, "counts", py_missing());
if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), v_counts.clone()))) {
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_name.get());
tmp2.push_str(" の引数の数が正しくありません。");
py_string(tmp2)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
}
py_nil()
}))
});
	v_literal.set({
let v_expr = v_expr.clone();
py_func_closure("literal", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_index: PyValue = py_pos(pos, kw, 0, "index", py_missing());
let mut v_arg: PyValue = py_nil();
v_arg = py_index(py_get_attr(v_expr.get(), "args"), v_index.clone());
return { if py_truthy(&py_bool(py_is_instance_named(v_arg.clone(), &["Literal"]))) { py_get_attr(v_arg.clone(), "value") } else { py_nil() } };
}))
});
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["session_set", "session_get", "session_exists", "session_delete", "session_keys"]))) {
		let _ = py_call(v_require.get(), &[py_dict_get_or(py_dict_of(vec![py_str_lit("session_set"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("session_get"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("session_keys"), py_set_of(vec![py_int(0), py_int(1)])]), v_name.get(), || py_set_of(vec![py_int(1)]))], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp1 = py_bool(!py_eq(v_name.get(), py_str_lit("session_keys"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_name.get());
tmp3.push_str(" のキーは文字列にしてください（例: \"panel:\" + sent.id）。");
py_string(tmp3)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp4 = py_bool(py_eq(v_name.get(), py_str_lit("session_keys"))); if !py_truthy(&tmp4) { tmp4 } else { { let tmp5 = v_found.clone(); if !py_truthy(&tmp5) { tmp5 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"])) } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("session_keys の接頭辞は文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp6 = py_bool(py_eq(v_name.get(), py_str_lit("session_set"))); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)) > 0) } }) {
			v_options = py_index(py_get_attr(v_expr.get(), "args"), py_int(2));
			if py_truthy(&py_bool(py_is_instance_named(v_options.clone(), &["RecordLiteral"]))) {
				for tmp7 in py_iter_of(&py_get_attr(v_options.clone(), "items")) {
					let tmp8 = py_unpack(tmp7, 2);
					v_key = tmp8[0].clone();
					v__value = tmp8[1].clone();
					if py_truthy(&py_bool(!py_eq(v_key.clone(), py_str_lit("ttl_seconds")))) {
						return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("session_set のオプションは ttl_seconds だけ書けます。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
					}
				}
			}
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["session_exists", "session_delete"]))) {
			return py_str_lit("boolean");
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("session_keys")))) {
			return py_str_lit("list");
		}
		return py_str_lit("unknown");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["invite_join", "invite_leave", "invite_snapshot", "invite_stats", "invite_stats_for"]))) {
		let _ = py_call(v_require.get(), &[py_index(py_dict_of(vec![py_str_lit("invite_join"), py_set_of(vec![py_int(0), py_int(1)]), py_str_lit("invite_leave"), py_set_of(vec![py_int(0), py_int(1)]), py_str_lit("invite_snapshot"), py_set_of(vec![py_int(0)]), py_str_lit("invite_stats"), py_set_of(vec![py_int(0)]), py_str_lit("invite_stats_for"), py_set_of(vec![py_int(1)])]), v_name.get())], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp9 = py_bool(py_in_strs(v_name.get(), &["invite_join", "invite_leave"])); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = v_found.clone(); if !py_truthy(&tmp10) { tmp10 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["member", "user", "unknown"])) } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp12 = String::new();
py_push_str_of(&mut tmp12, &v_name.get());
tmp12.push_str(" の引数はメンバーにしてください。");
py_string(tmp12)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["invite_join", "invite_leave"]))) {
			let _ = fn_checker_Checker__require_permission(v_self.get(), &[py_str_lit("list_invites"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		}
		if py_truthy(&{ let tmp13 = py_bool(!py_in(v_context.get(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp13) { tmp13 } else { py_unary_op(0, v_guild_only.get()) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp15 = String::new();
py_push_str_of(&mut tmp15, &v_name.get());
tmp15.push_str(" はサーバー内だけの操作です。guild_only を宣言してください。");
py_string(tmp15)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("invite_stats")))) { py_str_lit("list") } else { py_str_lit("record") } };
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("tts_speakers")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0)])], &py_nil());
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("run_external")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2), py_int(3)])], &py_nil());
		v_name_arg = py_index(py_get_attr(v_expr.get(), "args"), py_int(0));
		if py_truthy(&py_unary_op(0, { let tmp16 = py_bool(py_is_instance_named(v_name_arg.clone(), &["Literal"])); if !py_truthy(&tmp16) { tmp16 } else { py_bool(py_is_instance_named(py_get_attr(v_name_arg.clone(), "value"), &["str"])) } })) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("run_external の1番目は外部コマンド名の固定文字列にしてください（例: run_external(\"frame\", [\"--help\"])）。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_bot = py_get_attr(py_get_attr(v_self.get(), "program"), "bot");
		v_declared = {
let tmp2 = { if py_truthy(&v_bot.clone()) { py_get_attr(v_bot.clone(), "external_commands") } else { py_list_of(vec![]) } };
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_entry = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_entry.set(tmp3);
	tmp1_out.push(py_get_attr(v_entry.get(), "name"));
}
py_set_of(tmp1_out)
};
		if py_truthy(&py_bool(!py_in(py_get_attr(v_name_arg.clone(), "value"), v_declared.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp18 = String::new();
tmp18.push_str("外部コマンド ");
py_push_str_of(&mut tmp18, &py_get_attr(v_name_arg.clone(), "value"));
tmp18.push_str(" は bot 宣言の external_commands で許可されていません。明示opt-inが必要です（例: external_commands { allow \"");
py_string(tmp18)
}, py_get_attr(v_name_arg.clone(), "value")), py_str_lit("\" command \"/path/to/command\" }）。")), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp19 = py_bool(py_compare(py_len(v_found.clone()), py_int(1)) > 0); if !py_truthy(&tmp19) { tmp19 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["list", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("run_external の2番目は引数のリストにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp20 = py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)) > 0); if !py_truthy(&tmp20) { tmp20 } else { py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), &["RecordLiteral"])) } }) {
			for tmp21 in py_iter_of(&py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), "items")) {
				let tmp22 = py_unpack(tmp21, 2);
				v_key = tmp22[0].clone();
				v__value = tmp22[1].clone();
				if py_truthy(&py_bool(!py_in_strs(v_key.clone(), &["input", "timeout_seconds"]))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("run_external のオプションは input と timeout_seconds だけ書けます。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
			}
		}
		return py_str_lit("record");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["env_set", "env_clear", "env_list_add", "env_list_remove", "env_list_reset"]))) {
		let _ = py_call(v_require.get(), &[{ if py_truthy(&py_bool(py_in_strs(v_name.get(), &["env_set", "env_list_add", "env_list_remove"]))) { py_set_of(vec![py_int(2)]) } else { py_set_of(vec![py_int(1)]) } }], &py_nil());
		v_name_arg = py_index(py_get_attr(v_expr.get(), "args"), py_int(0));
		if py_truthy(&py_unary_op(0, { let tmp23 = py_bool(py_is_instance_named(v_name_arg.clone(), &["Literal"])); if !py_truthy(&tmp23) { tmp23 } else { py_bool(py_is_instance_named(py_get_attr(v_name_arg.clone(), "value"), &["str"])) } })) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp25 = String::new();
py_push_str_of(&mut tmp25, &v_name.get());
tmp25.push_str(" の1番目は環境変数名の固定文字列にしてください（例: ");
py_push_str_of(&mut tmp25, &v_name.get());
tmp25.push_str("(\"ALLOWED_GUILD_IDS\"");
py_string(tmp25)
}, { if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(1)) > 0)) { py_str_lit(", guild.id") } else { py_str_lit("") } }), py_str_lit(")）。")), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_env_name = py_get_attr(v_name_arg.clone(), "value");
		v_problem = fn_env_config_env_name_problem(py_nil(), &[v_env_name.clone()], &py_nil());
		if py_truthy(&py_bool(!py_is(v_problem.clone(), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[v_problem.clone(), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_bot = py_get_attr(py_get_attr(v_self.get(), "program"), "bot");
		v_allowed = { if py_truthy(&v_bot.clone()) { py_builtin("list", &[py_get_attr(v_bot.clone(), "env_allow")], &py_nil()) } else { py_list_of(vec![]) } };
		if py_truthy(&py_bool(!py_in(v_env_name.clone(), v_allowed.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp27 = String::new();
tmp27.push_str("環境変数 ");
py_push_str_of(&mut tmp27, &v_env_name.clone());
tmp27.push_str(" は bot 宣言の env allow にありません。bot 宣言へ env { allow \"");
py_push_str_of(&mut tmp27, &v_env_name.clone());
tmp27.push_str("\" } のように許可してください。");
py_string(tmp27)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_override = { if py_truthy(&v_bot.clone()) { py_builtin("list", &[py_get_attr(v_bot.clone(), "env_override")], &py_nil()) } else { py_list_of(vec![]) } };
		if py_truthy(&py_bool(!py_in(v_env_name.clone(), v_override.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp29 = String::new();
tmp29.push_str("環境変数 ");
py_push_str_of(&mut tmp29, &v_env_name.clone());
tmp29.push_str(" は上書きが許可されていません。bot 宣言へ env { allow \"");
py_push_str_of(&mut tmp29, &v_env_name.clone());
tmp29.push_str("\" override \"");
py_push_str_of(&mut tmp29, &v_env_name.clone());
tmp29.push_str("\" } のように明示してください（既定では環境変数は読み取り専用です）。");
py_string(tmp29)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(1)) > 0)) {
			v_value_type = fn_checker_Checker__check_expr(v_self.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
			if py_truthy(&py_bool(!py_in_strs(v_value_type.clone(), &["string", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp31 = String::new();
py_push_str_of(&mut tmp31, &v_name.get());
tmp31.push_str(" の2番目は文字列にしてください。");
py_string(tmp31)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
		}
		return { if py_truthy(&py_bool(py_in_strs(v_name.get(), &["env_set", "env_clear"]))) { py_str_lit("string") } else { py_str_lit("list") } };
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["env", "env_list"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)])], &py_nil());
		v_name_arg = py_index(py_get_attr(v_expr.get(), "args"), py_int(0));
		if py_truthy(&py_unary_op(0, { let tmp32 = py_bool(py_is_instance_named(v_name_arg.clone(), &["Literal"])); if !py_truthy(&tmp32) { tmp32 } else { py_bool(py_is_instance_named(py_get_attr(v_name_arg.clone(), "value"), &["str"])) } })) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp34 = String::new();
py_push_str_of(&mut tmp34, &v_name.get());
tmp34.push_str(" の1番目は環境変数名の固定文字列にしてください（例: ");
py_push_str_of(&mut tmp34, &v_name.get());
tmp34.push_str("(\"ALLOWED_GUILD_IDS\")）。");
py_string(tmp34)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_env_name = py_get_attr(v_name_arg.clone(), "value");
		v_problem = fn_env_config_env_name_problem(py_nil(), &[v_env_name.clone()], &py_nil());
		if py_truthy(&py_bool(!py_is(v_problem.clone(), py_nil()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[v_problem.clone(), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_bot = py_get_attr(py_get_attr(v_self.get(), "program"), "bot");
		v_allowed = { if py_truthy(&v_bot.clone()) { py_builtin("list", &[py_get_attr(v_bot.clone(), "env_allow")], &py_nil()) } else { py_list_of(vec![]) } };
		if py_truthy(&py_bool(!py_in(v_env_name.clone(), v_allowed.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp36 = String::new();
tmp36.push_str("環境変数 ");
py_push_str_of(&mut tmp36, &v_env_name.clone());
tmp36.push_str(" は bot 宣言の env allow にありません。bot 宣言へ env { allow \"");
py_push_str_of(&mut tmp36, &v_env_name.clone());
tmp36.push_str("\" } のように許可してください。");
py_string(tmp36)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(1)) > 0)) {
			v_default_type = fn_checker_Checker__check_expr(v_self.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
			if py_truthy(&py_bool(!py_in_strs(v_default_type.clone(), &["string", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp38 = String::new();
py_push_str_of(&mut tmp38, &v_name.get());
tmp38.push_str(" の2番目（未設定時の値）は文字列にしてください。");
py_string(tmp38)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
		}
		return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("env")))) { py_str_lit("string") } else { py_str_lit("list") } };
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("random_int")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)])], &py_nil());
		if py_truthy(&py_builtin("any", &[{
let tmp2 = py_call(v_types.get(), &[], &py_nil());
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_t = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_t.set(tmp3);
	tmp1_out.push(py_bool(!py_in_strs(v_t.get(), &["number", "unknown"])));
}
py_list_of(tmp1_out)
}], &py_nil())) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("random_int の引数は整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let tmp39 = py_unpack(py_tuple_of(vec![py_call(v_literal.get(), &[py_int(0)], &py_nil()), py_call(v_literal.get(), &[py_int(1)], &py_nil())]), 2);
		v_low = tmp39[0].clone();
		v_high = tmp39[1].clone();
		if py_truthy(&{ let tmp40 = py_bool(py_is_instance_named(v_low.clone(), &["int", "float"])); if !py_truthy(&tmp40) { tmp40 } else { { let tmp41 = py_bool(py_is_instance_named(v_high.clone(), &["int", "float"])); if !py_truthy(&tmp41) { tmp41 } else { py_bool(py_compare(v_low.clone(), v_high.clone()) > 0) } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("random_int は小さい順に書いてください（例: random_int(1, 6)）。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("number");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("random_number")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0), py_int(2)])], &py_nil());
		if py_truthy(&py_builtin("any", &[{
let tmp2 = py_call(v_types.get(), &[], &py_nil());
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_t = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_t.set(tmp3);
	tmp1_out.push(py_bool(!py_in_strs(v_t.get(), &["number", "unknown"])));
}
py_list_of(tmp1_out)
}], &py_nil())) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("random_number の引数は数値にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("number");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("chance")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(py_call(v_types.get(), &[], &py_nil()), py_int(0)), &["number", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("chance は0〜1の割合で書いてください（例: chance(0.05)）。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_value = py_call(v_literal.get(), &[py_int(0)], &py_nil());
		if py_truthy(&{ let tmp42 = py_bool(py_is_instance_named(v_value.clone(), &["int", "float"])); if !py_truthy(&tmp42) { tmp42 } else { py_unary_op(0, py_bool({ let tmp43 = py_int(0); let tmp44 = v_value.clone(); let tmp45 = py_int(1); py_compare(tmp43.clone(), tmp44.clone()) <= 0 && py_compare(tmp44.clone(), tmp45.clone()) <= 0 })) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("chance は0〜1の割合で書いてください（例: chance(0.05)）。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("boolean");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["choice", "random_choice", "shuffle", "first", "last"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(py_call(v_types.get(), &[], &py_nil()), py_int(0)), &["list", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp47 = String::new();
py_push_str_of(&mut tmp47, &v_name.get());
tmp47.push_str(" の引数はリストにしてください。");
py_string(tmp47)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("shuffle")))) {
			return py_str_lit("list");
		}
		return py_str_lit("unknown");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("count")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(py_call(v_types.get(), &[], &py_nil()), py_int(0)), &["list", "string", "record", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("count の引数はリスト・文字列・レコードにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("number");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["append", "push"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)])], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(py_call(v_types.get(), &[], &py_nil()), py_int(0)), &["list", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp49 = String::new();
py_push_str_of(&mut tmp49, &v_name.get());
tmp49.push_str(" の1番目はリストにしてください。");
py_string(tmp49)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("join")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)])], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["list", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("join の1番目はリストにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp50 = py_bool(py_compare(py_len(v_found.clone()), py_int(1)) > 0); if !py_truthy(&tmp50) { tmp50 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("join の区切りは文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("string");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("sum")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(py_call(v_types.get(), &[], &py_nil()), py_int(0)), &["list", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("sum の引数はリストにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("number");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("keys")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(py_call(v_types.get(), &[], &py_nil()), py_int(0)), &["record", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("keys の引数はレコードにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["store_entries", "store_sum", "store_count", "top_members"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)])], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("top_members")))) {
			if py_truthy(&py_bool(!py_in(py_str_lit("member"), py_get_attr(v_self.get(), "store_decls")))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("top_members を使うには store member の宣言が必要です。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("top_members の1番目は項目名の文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["number", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("top_members の2番目は件数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			v_field_name = py_call(v_literal.get(), &[py_int(0)], &py_nil());
			if py_truthy(&py_bool(py_is_instance_named(v_field_name.clone(), &["str"]))) {
				v_decl = py_index(py_get_attr(v_self.get(), "store_decls"), py_str_lit("member"));
				v_field_decl = py_builtin("next", &[{
let tmp2 = py_get_attr(v_decl.clone(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_f.get(), "name"), v_field_name.clone()))) { continue; }
	tmp1_out.push(v_f.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_nil());
				if py_truthy(&py_bool(py_is(v_field_decl.clone(), py_nil()))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, py_bin_op(0, py_bin_op(0, {
let mut tmp52 = String::new();
tmp52.push_str("member_store に項目 ");
py_push_str_of(&mut tmp52, &v_field_name.clone());
tmp52.push_str(" がありません。");
py_string(tmp52)
}, fn_errors_suggestion_suffix(py_nil(), &[v_field_name.clone(), {
let tmp2 = py_get_attr(v_decl.clone(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
}], &py_nil())), py_str_lit("使えるのは ")), py_join(py_str_lit("、"), {
let tmp2 = py_get_attr(v_decl.clone(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
})), py_str_lit(" です。")), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
				if py_truthy(&py_bool(!py_eq(py_get_attr(v_field_decl.clone(), "type_name"), py_str_lit("number")))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("top_members は数値の項目だけに使えます。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
			}
			if py_truthy(&{ let tmp53 = py_bool(!py_in(v_context.get(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp53) { tmp53 } else { py_unary_op(0, v_guild_only.get()) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("top_members はサーバー内だけの操作です。guild_only を宣言してください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("list");
		}
		v_scope_name = py_call(v_literal.get(), &[py_int(0)], &py_nil());
		if py_truthy(&py_bool(py_is_instance_named(v_scope_name.clone(), &["str"]))) {
			if py_truthy(&py_bool(!py_in_strs(v_scope_name.clone(), &["guild", "member", "global"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("store の範囲は guild、member、global のどれかです。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(!py_in(v_scope_name.clone(), py_get_attr(v_self.get(), "store_decls")))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp55 = String::new();
tmp55.push_str("store ");
py_push_str_of(&mut tmp55, &v_scope_name.clone());
tmp55.push_str(" の宣言が必要です。");
py_string(tmp55)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			v_field_name = py_call(v_literal.get(), &[py_int(1)], &py_nil());
			if py_truthy(&py_bool(py_is_instance_named(v_field_name.clone(), &["str"]))) {
				v_decl = py_index(py_get_attr(v_self.get(), "store_decls"), v_scope_name.clone());
				v_field_decl = py_builtin("next", &[{
let tmp2 = py_get_attr(v_decl.clone(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_f.get(), "name"), v_field_name.clone()))) { continue; }
	tmp1_out.push(v_f.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_nil());
				if py_truthy(&py_bool(py_is(v_field_decl.clone(), py_nil()))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, py_bin_op(0, py_bin_op(0, {
let mut tmp57 = String::new();
py_push_str_of(&mut tmp57, &v_scope_name.clone());
tmp57.push_str("_store に項目 ");
py_push_str_of(&mut tmp57, &v_field_name.clone());
tmp57.push_str(" がありません。");
py_string(tmp57)
}, fn_errors_suggestion_suffix(py_nil(), &[v_field_name.clone(), {
let tmp2 = py_get_attr(v_decl.clone(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
}], &py_nil())), py_str_lit("使えるのは ")), py_join(py_str_lit("、"), {
let tmp2 = py_get_attr(v_decl.clone(), "fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_f = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_f.set(tmp3);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
})), py_str_lit(" です。")), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
				if py_truthy(&{ let tmp58 = py_bool(py_eq(v_name.get(), py_str_lit("store_sum"))); if !py_truthy(&tmp58) { tmp58 } else { py_bool(!py_eq(py_get_attr(v_field_decl.clone(), "type_name"), py_str_lit("number"))) } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("store_sum は数値の項目だけに使えます。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
			}
		}
		return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("store_entries")))) { py_str_lit("list") } else { py_str_lit("number") } };
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["append_record", "recent_records", "count_records"]))) {
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("append_record")))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(3)])], &py_nil());
		} else {
			if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("recent_records")))) {
				let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)])], &py_nil());
			} else {
				let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)])], &py_nil());
			}
		}
		v_found = py_call(v_types.get(), &[], &py_nil());
		v_history_name = py_call(v_literal.get(), &[py_int(0)], &py_nil());
		if py_truthy(&{ let tmp59 = py_bool(py_is_instance_named(v_history_name.clone(), &["str"])); if !py_truthy(&tmp59) { tmp59 } else { py_bool(!py_in(v_history_name.clone(), py_get_attr(v_self.get(), "history_decls"))) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp62 = String::new();
tmp62.push_str("履歴 ");
py_push_str_of(&mut tmp62, &v_history_name.clone());
tmp62.push_str(" が宣言されていません。");
py_string(tmp62)
}, fn_errors_suggestion_suffix(py_nil(), &[v_history_name.clone(), py_get_attr(v_self.get(), "history_decls")], &py_nil())), {
let mut tmp63 = String::new();
tmp63.push_str("history ");
py_push_str_of(&mut tmp63, &v_history_name.clone());
tmp63.push_str(" { limit 1000 } のように宣言してください。");
py_string(tmp63)
}), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("append_record")))) {
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["member", "user", "none", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("append_record の2番目はメンバーにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(2)), &["record", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("append_record の3番目はレコードにしてください（例: {game: \"dice\"}）。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("record");
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("recent_records")))) {
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["number", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("recent_records の2番目は件数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&{ let tmp64 = py_bool(py_compare(py_len(v_found.clone()), py_int(2)) > 0); if !py_truthy(&tmp64) { tmp64 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(2)), &["member", "user", "none", "unknown"])) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("recent_records の3番目はメンバーにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("list");
		}
		if py_truthy(&{ let tmp65 = py_bool(py_compare(py_len(v_found.clone()), py_int(1)) > 0); if !py_truthy(&tmp65) { tmp65 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["member", "user", "none", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("count_records の2番目はメンバーにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("number");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["trim", "strip", "lower", "upper", "title_case", "capitalize", "reverse_text", "is_blank", "lines", "words", "split", "starts_with", "ends_with", "index_of", "find_text", "last_index_of", "replace", "remove_prefix", "remove_suffix", "matches", "count_text", "substring", "slice_text", "repeat_text", "pad_left", "pad_right", "truncate_text", "parse_number", "to_number", "to_text", "to_string", "format_number", "replace_dict", "apply_dictionary", "round_number", "floor_number", "ceil_number", "percent", "format_percent", "clamp_number", "abs_number", "min_number", "max_number"]))) {
		v_counts.set(py_dict_get(py_dict_of(vec![py_str_lit("replace"), py_set_of(vec![py_int(3)]), py_str_lit("split"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("substring"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("slice_text"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("repeat_text"), py_set_of(vec![py_int(2)]), py_str_lit("pad_left"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("pad_right"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("truncate_text"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("format_number"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("replace_dict"), py_set_of(vec![py_int(2)]), py_str_lit("apply_dictionary"), py_set_of(vec![py_int(2)]), py_str_lit("round_number"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("percent"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("format_percent"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("clamp_number"), py_set_of(vec![py_int(3)]), py_str_lit("min_number"), py_set_of(vec![py_int(2)]), py_str_lit("max_number"), py_set_of(vec![py_int(2)])]), v_name.get(), py_nil()));
		if py_truthy(&py_bool(py_is(v_counts.get(), py_nil()))) {
			v_counts.set({ if py_truthy(&py_bool(py_in_strs(v_name.get(), &["starts_with", "ends_with", "index_of", "find_text", "last_index_of", "remove_prefix", "remove_suffix", "matches", "count_text"]))) { py_set_of(vec![py_int(2)]) } else { py_set_of(vec![py_int(1)]) } });
		}
		let _ = py_call(v_require.get(), &[v_counts.get()], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp66 = py_bool(!py_in_strs(v_name.get(), &["to_text", "to_string"])); if !py_truthy(&tmp66) { tmp66 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "number", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp68 = String::new();
py_push_str_of(&mut tmp68, &v_name.get());
tmp68.push_str(" の1番目は文字列にしてください。");
py_string(tmp68)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["replace_dict", "apply_dictionary"]))) {
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp70 = String::new();
py_push_str_of(&mut tmp70, &v_name.get());
tmp70.push_str(" の1番目は文字列にしてください。");
py_string(tmp70)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["record", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp72 = String::new();
py_push_str_of(&mut tmp72, &v_name.get());
tmp72.push_str(" の2番目は辞書にしてください（例: replace_dict(text, {\"旧\": \"新\"})）。");
py_string(tmp72)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("string");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["round_number", "floor_number", "ceil_number", "abs_number", "clamp_number", "min_number", "max_number"]))) {
			if py_truthy(&py_builtin("any", &[{
let tmp2 = v_found.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_t = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_t.set(tmp3);
	tmp1_out.push(py_bool(!py_in_strs(v_t.get(), &["number", "unknown"])));
}
py_list_of(tmp1_out)
}], &py_nil())) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp74 = String::new();
py_push_str_of(&mut tmp74, &v_name.get());
tmp74.push_str(" の引数は数値にしてください。");
py_string(tmp74)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("number");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["percent", "format_percent"]))) {
			if py_truthy(&py_builtin("any", &[{
let tmp2 = v_found.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_t = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_t.set(tmp3);
	tmp1_out.push(py_bool(!py_in_strs(v_t.get(), &["number", "unknown"])));
}
py_list_of(tmp1_out)
}], &py_nil())) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp76 = String::new();
py_push_str_of(&mut tmp76, &v_name.get());
tmp76.push_str(" の引数は数値にしてください（例: percent(0.123)）。");
py_string(tmp76)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("string");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["parse_number", "to_number"]))) {
			return py_str_lit("number");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["is_blank", "starts_with", "ends_with", "matches"]))) {
			return py_str_lit("boolean");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["index_of", "find_text", "last_index_of", "count_text"]))) {
			return py_str_lit("number");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["lines", "words", "split"]))) {
			return py_str_lit("list");
		}
		return py_str_lit("string");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["values", "dict_values", "entries", "dict_entries", "dict_get", "get_value", "dict_set", "set_value", "dict_remove", "remove_key", "delete_key", "dict_has", "has_key", "dict_merge", "merge_records", "merge", "dict_from_entries", "range", "enumerate", "sort_list", "sorted_list", "reverse_list", "reversed_list", "unique_list", "unique"]))) {
		v_counts.set(py_dict_get_or(py_dict_of(vec![py_str_lit("dict_get"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("get_value"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("dict_set"), py_set_of(vec![py_int(3)]), py_str_lit("set_value"), py_set_of(vec![py_int(3)]), py_str_lit("dict_remove"), py_set_of(vec![py_int(2)]), py_str_lit("remove_key"), py_set_of(vec![py_int(2)]), py_str_lit("delete_key"), py_set_of(vec![py_int(2)]), py_str_lit("dict_has"), py_set_of(vec![py_int(2)]), py_str_lit("has_key"), py_set_of(vec![py_int(2)]), py_str_lit("dict_merge"), py_set_of(vec![py_int(2)]), py_str_lit("merge_records"), py_set_of(vec![py_int(2)]), py_str_lit("merge"), py_set_of(vec![py_int(2)]), py_str_lit("range"), py_set_of(vec![py_int(1), py_int(2), py_int(3)]), py_str_lit("sort_list"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("sorted_list"), py_set_of(vec![py_int(1), py_int(2)])]), v_name.get(), || py_set_of(vec![py_int(1)])));
		let _ = py_call(v_require.get(), &[v_counts.get()], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["range"]))) {
			if py_truthy(&py_builtin("any", &[{
let tmp2 = v_found.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_t = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_t.set(tmp3);
	tmp1_out.push(py_bool(!py_in_strs(v_t.get(), &["number", "unknown"])));
}
py_list_of(tmp1_out)
}], &py_nil())) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("range の引数は整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("list");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["enumerate", "sort_list", "sorted_list", "reverse_list", "reversed_list", "unique_list", "unique", "dict_from_entries"]))) {
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["list", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp78 = String::new();
py_push_str_of(&mut tmp78, &v_name.get());
tmp78.push_str(" の引数はリストにしてください。");
py_string(tmp78)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("dict_from_entries")))) { py_str_lit("record") } else { py_str_lit("list") } };
		}
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["record", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp80 = String::new();
py_push_str_of(&mut tmp80, &v_name.get());
tmp80.push_str(" の1番目は辞書（レコード）にしてください。");
py_string(tmp80)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["values", "dict_values", "entries", "dict_entries"]))) {
			return py_str_lit("list");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["dict_has", "has_key"]))) {
			return py_str_lit("boolean");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["dict_set", "set_value", "dict_merge", "merge_records", "merge"]))) {
			return py_str_lit("record");
		}
		return py_str_lit("unknown");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["now", "now_text", "today", "current_time", "timestamp", "date_parts", "parse_datetime", "format_datetime", "add_seconds", "add_minutes", "add_hours", "add_days", "seconds_between", "minutes_between", "hours_between", "days_between", "is_before", "is_after", "weekday", "weekday_name", "is_today", "time_until", "duration_text"]))) {
		v_counts.set(py_index(py_dict_of(vec![py_str_lit("now"), py_set_of(vec![py_int(0), py_int(1)]), py_str_lit("now_text"), py_set_of(vec![py_int(0), py_int(1)]), py_str_lit("today"), py_set_of(vec![py_int(0), py_int(1)]), py_str_lit("current_time"), py_set_of(vec![py_int(0), py_int(1)]), py_str_lit("timestamp"), py_set_of(vec![py_int(0), py_int(1)]), py_str_lit("date_parts"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("parse_datetime"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("format_datetime"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("add_seconds"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("add_minutes"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("add_hours"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("add_days"), py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("seconds_between"), py_set_of(vec![py_int(2)]), py_str_lit("minutes_between"), py_set_of(vec![py_int(2)]), py_str_lit("hours_between"), py_set_of(vec![py_int(2)]), py_str_lit("days_between"), py_set_of(vec![py_int(2)]), py_str_lit("is_before"), py_set_of(vec![py_int(2)]), py_str_lit("is_after"), py_set_of(vec![py_int(2)]), py_str_lit("weekday"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("weekday_name"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("is_today"), py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("time_until"), py_set_of(vec![py_int(1)]), py_str_lit("duration_text"), py_set_of(vec![py_int(1)])]), v_name.get()));
		let _ = py_call(v_require.get(), &[v_counts.get()], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		v_tz_index = py_dict_get(py_dict_of(vec![py_str_lit("now"), py_int(0), py_str_lit("now_text"), py_int(0), py_str_lit("today"), py_int(0), py_str_lit("current_time"), py_int(0), py_str_lit("date_parts"), py_int(1), py_str_lit("parse_datetime"), py_int(1), py_str_lit("format_datetime"), py_int(2), py_str_lit("add_seconds"), py_int(2), py_str_lit("add_minutes"), py_int(2), py_str_lit("add_hours"), py_int(2), py_str_lit("add_days"), py_int(2), py_str_lit("weekday"), py_int(1), py_str_lit("weekday_name"), py_int(1), py_str_lit("is_today"), py_int(1)]), v_name.get(), py_nil());
		if py_truthy(&{ let tmp81 = py_bool(!py_is(v_tz_index.clone(), py_nil())); if !py_truthy(&tmp81) { tmp81 } else { py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), v_tz_index.clone()) > 0) } }) {
			v_tz_value = py_call(v_literal.get(), &[v_tz_index.clone()], &py_nil());
			if py_truthy(&{ let tmp82 = py_bool(py_is_instance_named(v_tz_value.clone(), &["str"])); if !py_truthy(&tmp82) { tmp82 } else { py_bool(py_is(py_call(py_func_closure("load_timezone", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_load_timezone(&py_str_of(pos[0].clone())) })), &[v_tz_value.clone()], &py_nil()), py_nil())) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp84 = String::new();
tmp84.push_str("知らない timezone ");
py_push_str_of(&mut tmp84, &v_tz_value.clone());
tmp84.push_str(" です。");
py_string(tmp84)
}, fn_errors_suggestion_suffix(py_nil(), &[v_tz_value.clone(), fn_checker__available_timezones(py_nil(), &[], &py_nil())], &py_nil())), py_str_lit("例: \"Asia/Tokyo\"")), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["now", "date_parts", "parse_datetime"]))) {
			return py_str_lit("record");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["now_text", "today", "current_time", "format_datetime", "add_seconds", "add_minutes", "add_hours", "add_days", "weekday_name", "duration_text"]))) {
			return py_str_lit("string");
		}
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["is_before", "is_after", "is_today"]))) {
			return py_str_lit("boolean");
		}
		return py_str_lit("number");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["http_get", "http_post", "http_put", "http_patch", "http_delete", "http_head", "http_request"]))) {
		return fn_checker_Checker__check_http_builtin(v_self.get(), &[v_name.get(), v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["schedule_reminder", "cancel_reminder", "list_reminders", "reminder_count"]))) {
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("schedule_reminder")))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)])], &py_nil());
			v_found = py_call(v_types.get(), &[], &py_nil());
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("schedule_reminder の1番目は reminder 名の文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["number", "unknown"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("schedule_reminder の2番目は遅延秒数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			v_reminder_name = py_call(v_literal.get(), &[py_int(0)], &py_nil());
			if py_truthy(&py_bool(py_is_instance_named(v_reminder_name.clone(), &["str"]))) {
				v_decl = py_builtin("next", &[{
let tmp2 = py_get_attr(py_get_attr(v_self.get(), "program"), "reminders");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_d = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_d.set(tmp3);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_d.get(), "name"), v_reminder_name.clone()))) { continue; }
	tmp1_out.push(v_d.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_nil());
				if py_truthy(&py_bool(py_is(v_decl.clone(), py_nil()))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, {
let mut tmp86 = String::new();
tmp86.push_str("reminder ");
py_push_str_of(&mut tmp86, &v_reminder_name.clone());
tmp86.push_str(" が宣言されていません。");
py_string(tmp86)
}, fn_errors_suggestion_suffix(py_nil(), &[v_reminder_name.clone(), py_get_attr(v_self.get(), "reminder_decls")], &py_nil())), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
				if py_truthy(&{ let tmp87 = py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)) > 0); if !py_truthy(&tmp87) { tmp87 } else { py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), &["RecordLiteral"])) } }) {
					v_known = {
let tmp2 = py_get_attr(v_decl.clone(), "params");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v__t = PyCell::new(py_nil());
let v_p = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 2);
	v_p.set(tmp4[0].clone());
	v__t.set(tmp4[1].clone());
	tmp1_out.push(v_p.get());
}
py_set_of(tmp1_out)
};
					for tmp88 in py_iter_of(&py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), "items")) {
						let tmp89 = py_unpack(tmp88, 2);
						v_key = tmp89[0].clone();
						v__value = tmp89[1].clone();
						if py_truthy(&{ let tmp90 = v_known.clone(); if !py_truthy(&tmp90) { tmp90 } else { py_bool(!py_in(v_key.clone(), v_known.clone())) } }) {
							return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, {
let mut tmp92 = String::new();
tmp92.push_str("reminder ");
py_push_str_of(&mut tmp92, &v_reminder_name.clone());
tmp92.push_str(" に引数 ");
py_push_str_of(&mut tmp92, &v_key.clone());
tmp92.push_str(" はありません。");
py_string(tmp92)
}, fn_errors_suggestion_suffix(py_nil(), &[v_key.clone(), v_known.clone()], &py_nil())), py_get_attr(v_expr.get(), "line")], &py_nil()));
						}
					}
				}
			}
			v_delay = py_call(v_literal.get(), &[py_int(1)], &py_nil());
			if py_truthy(&{ let tmp93 = py_bool(py_is_instance_named(v_delay.clone(), &["int", "float"])); if !py_truthy(&tmp93) { tmp93 } else { py_unary_op(0, py_bool({ let tmp94 = py_int(1); let tmp95 = v_delay.clone(); let tmp96 = py_bin_op(2, py_int(365), py_int(86400)); py_compare(tmp94.clone(), tmp95.clone()) <= 0 && py_compare(tmp95.clone(), tmp96.clone()) <= 0 })) } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("リマインダーの遅延は1秒〜365日にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			return py_str_lit("record");
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("cancel_reminder")))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_nil());
			let _ = py_call(v_types.get(), &[], &py_nil());
			return py_str_lit("boolean");
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("list_reminders")))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0), py_int(1)])], &py_nil());
			let _ = py_call(v_types.get(), &[], &py_nil());
			return py_str_lit("list");
		}
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0)])], &py_nil());
		return py_str_lit("number");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["fetch_message", "fetch_messages", "search_messages", "purge_messages"]))) {
		return fn_checker_Checker__check_message_builtin(v_self.get(), &[v_name.get(), v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["local_file", "spoiler_file", "download_attachment", "make_image", "process_image", "overlay_image", "frame_image", "make_quote_image", "image_info", "transcribe_file", "delete_recording", "reaction_users", "list_reaction_users", "guild_emoji", "emoji_mention", "has_permission", "has_any_permission", "has_all_permissions", "member_permissions", "bot_permissions", "has_role", "has_any_role", "has_all_roles", "is_owner", "is_administrator", "is_bot_owner", "bot_owner_ids", "list_channel_overwrites", "channel_overwrite", "first_attachment"]))) {
		return fn_checker_Checker__check_media_builtin(v_self.get(), &[v_name.get(), v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil());
	}
	return py_nil();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_http_builtin(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let mut v_scope: PyValue = py_pos(pos, kw, 2, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 3, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 4, "permissions", py_missing());
	let mut v_guild_only: PyValue = py_pos(pos, kw, 5, "guild_only", py_missing());
	let v_allow_hosts = PyCell::new(py_nil());
	let v_allow_local = PyCell::new(py_nil());
	let mut v_arg: PyValue = py_nil();
	let v_bot = PyCell::new(py_nil());
	let v_exc = PyCell::new(py_nil());
	let mut v_key: PyValue = py_nil();
	let mut v_method_value: PyValue = py_nil();
	let v_require = PyCell::new(py_nil());
	let v_url_arg = PyCell::new(py_nil());
	let mut v_url_index: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_require.set({
let v_expr = v_expr.clone();
let v_name = v_name.clone();
let v_self = v_self.clone();
py_func_closure("require", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_counts: PyValue = py_pos(pos, kw, 0, "counts", py_missing());
if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), v_counts.clone()))) {
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_name.get());
tmp2.push_str(" の引数の数が正しくありません。");
py_string(tmp2)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
}
py_nil()
}))
});
	v_bot.set(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"));
	v_allow_hosts.set({ if py_truthy(&v_bot.get()) { py_builtin("list", &[py_get_attr(v_bot.get(), "http_allow_hosts")], &py_nil()) } else { py_list_of(vec![]) } });
	v_allow_local.set({ if py_truthy(&v_bot.get()) { py_builtin("list", &[py_get_attr(v_bot.get(), "http_allow_local")], &py_nil()) } else { py_list_of(vec![]) } });
	if py_truthy(&{ let tmp1 = py_unary_op(0, v_allow_hosts.get()); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, v_allow_local.get()) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("外部HTTPを使うには、bot 宣言に http { allow \"api.example.com\" } のように許可先が必要です。同一マシン宛ては allow_local \"127.0.0.1:11434\" と書きます。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("http_request")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)])], &py_nil());
		v_url_index = py_int(1);
		v_method_value = { if py_truthy(&py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), &["Literal"]))) { py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), "value") } else { py_nil() } };
		if py_truthy(&{ let tmp2 = py_bool(py_is_instance_named(v_method_value.clone(), &["str"])); if !py_truthy(&tmp2) { tmp2 } else { py_bool(!py_in_strs(py_upper(v_method_value.clone()), &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("http_request のメソッドは GET、POST、PUT、PATCH、DELETE、HEAD のどれかです。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
	} else {
		if py_truthy(&py_bool(py_in_strs(v_name.get(), &["http_get", "http_delete", "http_head"]))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)])], &py_nil());
			v_url_index = py_int(0);
		} else {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2), py_int(3)])], &py_nil());
			v_url_index = py_int(0);
		}
	}
	for tmp3 in py_iter_of(&py_get_attr(v_expr.get(), "args")) {
		v_arg = tmp3;
		let _ = fn_checker_Checker__check_expr(v_self.get(), &[v_arg.clone(), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	}
	v_url_arg.set(py_index(py_get_attr(v_expr.get(), "args"), v_url_index.clone()));
	if py_truthy(&{ let tmp4 = py_bool(py_is_instance_named(v_url_arg.get(), &["Literal"])); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_is_instance_named(py_get_attr(v_url_arg.get(), "value"), &["str"])) } }) {
		let tmp5_v_allow_hosts = v_allow_hosts.clone();
		let tmp6_v_allow_local = v_allow_local.clone();
		let tmp7_v_bot = v_bot.clone();
		let tmp8_v_url_arg = v_url_arg.clone();
		let tmp10_v_exc = v_exc.clone();
		let tmp11_v_expr = v_expr.clone();
		let tmp12_v_self = v_self.clone();
		let (tmp13, tmp14) = py_try(
			move || -> (String, PyValue) {
	let v_allow_hosts = tmp5_v_allow_hosts;
	let v_allow_local = tmp6_v_allow_local;
	let v_bot = tmp7_v_bot;
	let v_url_arg = tmp8_v_url_arg;
	let _ = py_call(py_func("validate_url", py_validate_url), &[py_get_attr(v_url_arg.get(), "value"), v_allow_hosts.get(), py_bool(py_truthy(&{ let tmp9 = v_bot.get(); if !py_truthy(&tmp9) { tmp9 } else { py_get_attr(v_bot.get(), "http_allow_http") } }))], &py_kw_pairs(&[("allow_local", v_allow_local.get())]));
	("".to_string(), py_nil())
},
			vec![PyHandler { types: vec!["SabaError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_exc = tmp10_v_exc.clone();
	let v_expr = tmp11_v_expr.clone();
	let v_self = tmp12_v_self.clone();
	let v__exc = PyCell::new(v__exc);
	v_exc.set(v__exc.get());
	return ("".to_string(), py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_get_attr(v_exc.get(), "message"), py_get_attr(v_expr.get(), "line")], &py_nil())));
}) }],
			None);
		if tmp13 == "return" { return tmp14; }
		let _ = tmp14;
	}
	for tmp15 in py_iter_of(&py_get_attr(v_expr.get(), "args")) {
		v_arg = tmp15;
		if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_arg.clone(), &["RecordLiteral"])))) {
			continue;
		}
		for tmp16 in py_iter_of(&py_get_attr(v_arg.clone(), "items")) {
			let tmp17 = py_unpack(tmp16, 2);
			v_key = tmp17[0].clone();
			v_value = tmp17[1].clone();
			if py_truthy(&{ let tmp18 = py_bool(py_eq(v_key.clone(), py_str_lit("timeout"))); if !py_truthy(&tmp18) { tmp18 } else { { let tmp19 = py_bool(py_is_instance_named(v_value.clone(), &["Literal"])); if !py_truthy(&tmp19) { tmp19 } else { py_bool(py_is_instance_named(py_get_attr(v_value.clone(), "value"), &["int", "float"])) } } } }) {
				if py_truthy(&py_unary_op(0, py_bool({ let tmp20 = py_float(0.1); let tmp21 = py_builtin("float", &[py_get_attr(v_value.clone(), "value")], &py_nil()); let tmp22 = py_int(30); py_compare(tmp20.clone(), tmp21.clone()) <= 0 && py_compare(tmp21.clone(), tmp22.clone()) <= 0 }))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("http の timeout は0.1〜30秒にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
			}
			if py_truthy(&{ let tmp23 = py_bool(py_eq(v_key.clone(), py_str_lit("max_bytes"))); if !py_truthy(&tmp23) { tmp23 } else { { let tmp24 = py_bool(py_is_instance_named(v_value.clone(), &["Literal"])); if !py_truthy(&tmp24) { tmp24 } else { py_bool(py_is_instance_named(py_get_attr(v_value.clone(), "value"), &["int", "float"])) } } } }) {
				if py_truthy(&py_unary_op(0, py_bool({ let tmp25 = py_int(1024); let tmp26 = py_builtin("float", &[py_get_attr(v_value.clone(), "value")], &py_nil()); let tmp27 = py_int(1048576); py_compare(tmp25.clone(), tmp26.clone()) <= 0 && py_compare(tmp26.clone(), tmp27.clone()) <= 0 }))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("http の max_bytes は1024〜1048576にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
			}
		}
	}
	return py_str_lit("record");
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_media_builtin(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let v_check_path_literal = PyCell::new(py_nil());
	let v_check_record = PyCell::new(py_nil());
	let mut v_found: PyValue = py_nil();
	let mut v_image_exts: PyValue = py_nil();
	let v_key = PyCell::new(py_nil());
	let v_require = PyCell::new(py_nil());
	let mut v_shifted: PyValue = py_nil();
	let v_types = PyCell::new(py_nil());
	let mut v_value: PyValue = py_nil();
	let mut v_wanted: PyValue = py_nil();
	v_types.set({
let v_context = v_context.clone();
let v_expr = v_expr.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_scope = v_scope.clone();
let v_self = v_self.clone();
py_func_closure("types", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
return {
let tmp2 = py_get_attr(v_expr.get(), "args");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_arg = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_arg.set(tmp3);
	tmp1_out.push(fn_checker_Checker__check_expr(v_self.get(), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil()));
}
py_list_of(tmp1_out)
};
}))
});
	v_require.set({
let v_expr = v_expr.clone();
let v_name = v_name.clone();
let v_self = v_self.clone();
py_func_closure("require", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_counts: PyValue = py_pos(pos, kw, 0, "counts", py_missing());
let mut v_shape: PyValue = py_pos(pos, kw, 1, "shape", py_missing());
if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), v_counts.clone()))) {
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_name.get());
tmp2.push_str(" は ");
py_push_str_of(&mut tmp2, &v_shape.clone());
tmp2.push_str(" の形で書いてください。");
py_string(tmp2)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
}
py_nil()
}))
});
	v_check_record.set({
let v_expr = v_expr.clone();
let v_key = v_key.clone();
let v_name = v_name.clone();
let v_self = v_self.clone();
py_func_closure("check_record", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_index: PyValue = py_pos(pos, kw, 0, "index", py_missing());
let mut v_allowed: PyValue = py_pos(pos, kw, 1, "allowed", py_missing());
let mut v__value: PyValue = py_nil();
let mut v_arg: PyValue = py_nil();
if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), v_index.clone()) <= 0)) {
	return py_nil();
}
v_arg = py_index(py_get_attr(v_expr.get(), "args"), v_index.clone());
if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_arg.clone(), &["RecordLiteral"])))) {
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_name.get());
tmp2.push_str(" のオプションはレコードにしてください。");
py_string(tmp2)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
}
for tmp3 in py_iter_of(&py_get_attr(v_arg.clone(), "items")) {
	let tmp4 = py_unpack(tmp3, 2);
	v_key.set(tmp4[0].clone());
	v__value = tmp4[1].clone();
	if py_truthy(&py_bool(!py_in(v_key.get(), v_allowed.clone()))) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_bin_op(0, py_bin_op(0, {
let mut tmp6 = String::new();
py_push_str_of(&mut tmp6, &v_name.get());
tmp6.push_str(" に ");
py_push_str_of(&mut tmp6, &v_key.get());
tmp6.push_str(" は書けません。使えるのは ");
py_string(tmp6)
}, py_join(py_str_lit("、"), py_builtin("sorted", &[v_allowed.clone()], &py_nil()))), py_str_lit(" です。")), py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
}
py_nil()
}))
});
	v_check_path_literal.set({
let v_expr = v_expr.clone();
let v_self = v_self.clone();
py_func_closure("check_path_literal", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_index: PyValue = py_pos(pos, kw, 0, "index", py_missing());
let v_extensions = PyCell::new(py_pos(pos, kw, 1, "extensions", py_missing()));
let v_what = PyCell::new(py_pos(pos, kw, 2, "what", py_missing()));
let v_arg = PyCell::new(py_nil());
let v_exc = PyCell::new(py_nil());
if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), v_index.clone()) <= 0)) {
	return py_nil();
}
v_arg.set(py_index(py_get_attr(v_expr.get(), "args"), v_index.clone()));
if py_truthy(&{ let tmp1 = py_bool(py_is_instance_named(v_arg.get(), &["Literal"])); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance_named(py_get_attr(v_arg.get(), "value"), &["str"])) } }) {
	let tmp2_v_arg = v_arg.clone();
	let tmp3_v_extensions = v_extensions.clone();
	let tmp4_v_what = v_what.clone();
	let tmp5_v_exc = v_exc.clone();
	let tmp6_v_expr = v_expr.clone();
	let tmp7_v_self = v_self.clone();
	let (tmp8, tmp9) = py_try(
		move || -> (String, PyValue) {
	let v_arg = tmp2_v_arg;
	let v_extensions = tmp3_v_extensions;
	let v_what = tmp4_v_what;
	let _ = py_call(py_func("validate_relative_path", py_validate_relative_path), &[py_get_attr(v_arg.get(), "value"), v_what.get(), v_extensions.get()], &py_nil());
	("".to_string(), py_nil())
},
		vec![PyHandler { types: vec!["Exception".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_exc = tmp5_v_exc.clone();
	let v_expr = tmp6_v_expr.clone();
	let v_self = tmp7_v_self.clone();
	let v__exc = PyCell::new(v__exc);
	v_exc.set(v__exc.get());
	return ("".to_string(), py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_to_str_value(v_exc.get()), py_get_attr(v_expr.get(), "line")], &py_nil())));
}) }],
		None);
	if tmp8 == "return" { return tmp9; }
	let _ = tmp9;
}
py_nil()
}))
});
	v_image_exts = py_set_of(vec![py_str_lit(".png"), py_str_lit(".jpg"), py_str_lit(".jpeg"), py_str_lit(".gif"), py_str_lit(".webp"), py_str_lit(".bmp")]);
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["local_file", "spoiler_file"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), {
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_name.get());
tmp2.push_str("(\"assets/cat.png\")");
py_string(tmp2)
}], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp4 = String::new();
py_push_str_of(&mut tmp4, &v_name.get());
tmp4.push_str(" の1番目はパスの文字列にしてください。");
py_string(tmp4)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(0), py_send_extensions(), v_name.get()], &py_nil());
		let _ = py_call(v_check_record.get(), &[py_int(1), py_set_of(vec![py_str_lit("filename"), py_str_lit("description"), py_str_lit("spoiler"), py_str_lit("max_size")])], &py_nil());
		return py_str_lit("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("download_attachment")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("download_attachment(file, \"downloads/cat.png\")")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["attachment", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("download_attachment の1番目は attachment にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("download_attachment の2番目は保存先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(1), py_send_extensions(), v_name.get()], &py_nil());
		let _ = py_call(v_check_record.get(), &[py_int(2), py_set_of(vec![py_str_lit("max_size"), py_str_lit("extensions"), py_str_lit("overwrite")])], &py_nil());
		return py_str_lit("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("make_image")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("make_image(\"generated/card.png\", {width: 800, height: 450, text: \"hello\"})")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("make_image の1番目は出力先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(0), py_set_of(vec![py_str_lit(".png")]), v_name.get()], &py_nil());
		let _ = py_call(v_check_record.get(), &[py_int(1), py_set_of(vec![py_str_lit("width"), py_str_lit("height"), py_str_lit("color"), py_str_lit("accent"), py_str_lit("text"), py_str_lit("description"), py_str_lit("spoiler"), py_str_lit("overwrite")])], &py_nil());
		return py_str_lit("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("process_image")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("process_image(file, \"generated/small.png\", {width: 400})")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["attachment", "file", "string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("process_image の1番目は画像にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("process_image の2番目は出力先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(1), v_image_exts.clone(), v_name.get()], &py_nil());
		let _ = py_call(v_check_record.get(), &[py_int(2), py_set_of(vec![py_str_lit("width"), py_str_lit("height"), py_str_lit("crop_x"), py_str_lit("crop_y"), py_str_lit("crop_width"), py_str_lit("crop_height"), py_str_lit("grayscale"), py_str_lit("flip"), py_str_lit("rotate"), py_str_lit("description"), py_str_lit("spoiler"), py_str_lit("overwrite"), py_str_lit("max_size")])], &py_nil());
		return py_str_lit("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("overlay_image")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(3), py_int(4)]), py_str_lit("overlay_image(file, \"assets/frame.png\", \"generated/framed.png\")")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp5 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["attachment", "file", "string", "unknown"])); if py_truthy(&tmp5) { tmp5 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["attachment", "file", "string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("overlay_image の1・2番目は画像にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(2)), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("overlay_image の3番目は出力先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(2), v_image_exts.clone(), v_name.get()], &py_nil());
		let _ = py_call(v_check_record.get(), &[py_int(3), py_set_of(vec![py_str_lit("x"), py_str_lit("y"), py_str_lit("width"), py_str_lit("height"), py_str_lit("description"), py_str_lit("spoiler"), py_str_lit("overwrite"), py_str_lit("max_size")])], &py_nil());
		return py_str_lit("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("frame_image")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("frame_image(file, \"generated/framed.png\", {style: \"gold\", shadow: true, title: \"題名\", author: \"作者\"})")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["attachment", "file", "string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("frame_image の1番目は画像にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("frame_image の2番目は出力先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(1), v_image_exts.clone(), v_name.get()], &py_nil());
		let _ = py_call(v_check_record.get(), &[py_int(2), py_set_of(vec![py_str_lit("style"), py_str_lit("shadow"), py_str_lit("title"), py_str_lit("author"), py_str_lit("width"), py_str_lit("frame_width"), py_str_lit("description"), py_str_lit("spoiler"), py_str_lit("overwrite"), py_str_lit("max_size")])], &py_nil());
		if py_truthy(&{ let tmp6 = py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)) > 0); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_is_instance_named(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), &["RecordLiteral"])) } }) {
			for tmp7 in py_iter_of(&py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), "items")) {
				let tmp8 = py_unpack(tmp7, 2);
				v_key.set(tmp8[0].clone());
				v_value = tmp8[1].clone();
				if py_truthy(&{ let tmp9 = py_bool(py_eq(v_key.get(), py_str_lit("style"))); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_bool(py_is_instance_named(v_value.clone(), &["Literal"])); if !py_truthy(&tmp10) { tmp10 } else { { let tmp11 = py_bool(py_is_instance_named(py_get_attr(v_value.clone(), "value"), &["str"])); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_in_strs(py_lower(py_strip(py_get_attr(v_value.clone(), "value"), py_nil(), 0)), &["gold", "wood", "black", "white", "silver", "金", "木", "黒", "白", "銀"])) } } } } } }) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("frame_image の style は gold（金）、wood（木）、black（黒）、white（白）、silver（銀）のどれかです。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
			}
		}
		return py_str_lit("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("make_quote_image")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str_lit("make_quote_image(avatar_url, \"generated/quote.png\", {text: \"名言\", author: \"表示名\", username: \"user\"})")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["attachment", "file", "string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("make_quote_image の1番目はアバター画像にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("make_quote_image の2番目は出力先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(1), v_image_exts.clone(), v_name.get()], &py_nil());
		let _ = py_call(v_check_record.get(), &[py_int(2), py_set_of(vec![py_str_lit("text"), py_str_lit("author"), py_str_lit("username"), py_str_lit("description"), py_str_lit("spoiler"), py_str_lit("overwrite"), py_str_lit("max_size")])], &py_nil());
		return py_str_lit("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("image_info")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("image_info(file)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["attachment", "file", "string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("image_info の引数は画像にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("record");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("transcribe_file")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_str_lit("transcribe_file(\"recordings/voice.wav\", {language: \"ja\"})")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "file", "attachment", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("transcribe_file の1番目は音声ファイルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = py_call(v_check_record.get(), &[py_int(1), py_set_of(vec![py_str_lit("language"), py_str_lit("prompt")])], &py_nil());
		return py_str_lit("transcript");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("delete_recording")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("delete_recording(recording)")], &py_nil());
		if py_truthy(&py_unary_op(0, py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "voice_recording"))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("delete_recording には bot 宣言の voice_recording enabled が必要です。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["recording", "string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("delete_recording の引数は録音か recordings/ 配下のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("boolean");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["reaction_users", "list_reaction_users"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2), py_int(3)]), py_str_lit("reaction_users(message, \"👍\", 100)")], &py_nil());
		let _ = fn_checker_Checker__require_declared(v_self.get(), &[py_str_lit("read_message_history"), v_permissions.get(), py_get_attr(v_expr.get(), "line"), v_name.get()], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["message", "reaction", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp13 = String::new();
py_push_str_of(&mut tmp13, &v_name.get());
tmp13.push_str(" の1番目はメッセージかリアクションにしてください。");
py_string(tmp13)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp14 = py_bool(py_compare(py_len(v_found.clone()), py_int(1)) > 0); if !py_truthy(&tmp14) { tmp14 } else { { let tmp15 = py_bool(!py_eq(py_index(v_found.clone(), py_int(0)), py_str_lit("reaction"))); if !py_truthy(&tmp15) { tmp15 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "emoji", "unknown"])) } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp17 = String::new();
py_push_str_of(&mut tmp17, &v_name.get());
tmp17.push_str(" の2番目は絵文字にしてください。");
py_string(tmp17)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("guild_emoji")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("guild_emoji(\"saba\")")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("guild_emoji の引数は絵文字名にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("emoji");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("emoji_mention")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("emoji_mention(\"saba\")")], &py_nil());
		let _ = py_call(v_types.get(), &[], &py_nil());
		return py_str_lit("string");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("first_attachment")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("first_attachment(message)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["message", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("first_attachment の引数はメッセージにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("attachment");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["has_permission", "has_any_permission", "has_all_permissions", "member_permissions"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2), py_int(3)]), {
let mut tmp19 = String::new();
py_push_str_of(&mut tmp19, &v_name.get());
tmp19.push_str("(member, ...)");
py_string(tmp19)
}], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["member", "user", "role", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp21 = String::new();
py_push_str_of(&mut tmp21, &v_name.get());
tmp21.push_str(" の1番目はメンバーかロールにしてください。");
py_string(tmp21)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp22 = py_bool(!py_eq(v_name.get(), py_str_lit("member_permissions"))); if !py_truthy(&tmp22) { tmp22 } else { py_bool(py_compare(py_len(v_found.clone()), py_int(2)) < 0) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp24 = String::new();
py_push_str_of(&mut tmp24, &v_name.get());
tmp24.push_str(" には権限名が必要です。");
py_string(tmp24)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(py_compare(py_len(v_found.clone()), py_int(1)) > 0)) {
			v_wanted = { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("has_permission")))) { py_set_of(vec![py_str_lit("string"), py_str_lit("unknown")]) } else { py_set_of(vec![py_str_lit("list"), py_str_lit("channel"), py_str_lit("thread"), py_str_lit("unknown")]) } };
			if py_truthy(&py_bool(!py_in(py_index(v_found.clone(), py_int(1)), v_wanted.clone()))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp26 = String::new();
py_push_str_of(&mut tmp26, &v_name.get());
tmp26.push_str(" の2番目が正しくありません。");
py_string(tmp26)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(py_in_strs(v_name.get(), &["has_permission", "has_any_permission", "has_all_permissions"]))) {
				v_shifted = py_construct_named("Call", &[], &py_kw_pairs(&[("func", py_get_attr(v_expr.get(), "func")), ("args", py_slice(py_get_attr(v_expr.get(), "args"), py_int(1), py_nil(), py_nil())), ("line", py_get_attr(v_expr.get(), "line"))]));
				let _ = fn_checker_Checker__check_permission_name_literal(v_self.get(), &[v_shifted.clone()], &py_nil());
			}
		}
		return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("member_permissions")))) { py_str_lit("list") } else { py_str_lit("boolean") } };
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("bot_permissions")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0), py_int(1)]), py_str_lit("bot_permissions()")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp27 = v_found.clone(); if !py_truthy(&tmp27) { tmp27 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "thread", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("bot_permissions の引数はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["has_role", "has_any_role", "has_all_roles"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), {
let mut tmp29 = String::new();
py_push_str_of(&mut tmp29, &v_name.get());
tmp29.push_str("(member, role)");
py_string(tmp29)
}], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["member", "user", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp31 = String::new();
py_push_str_of(&mut tmp31, &v_name.get());
tmp31.push_str(" の1番目はメンバーにしてください。");
py_string(tmp31)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_wanted = { if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("has_role")))) { py_set_of(vec![py_str_lit("role"), py_str_lit("string"), py_str_lit("unknown")]) } else { py_set_of(vec![py_str_lit("list"), py_str_lit("unknown")]) } };
		if py_truthy(&py_bool(!py_in(py_index(v_found.clone(), py_int(1)), v_wanted.clone()))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp33 = String::new();
py_push_str_of(&mut tmp33, &v_name.get());
tmp33.push_str(" の2番目が正しくありません。");
py_string(tmp33)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("boolean");
	}
	if py_truthy(&py_bool(py_in_strs(v_name.get(), &["is_owner", "is_administrator"]))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), {
let mut tmp35 = String::new();
py_push_str_of(&mut tmp35, &v_name.get());
tmp35.push_str("(member)");
py_string(tmp35)
}], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["member", "user", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp37 = String::new();
py_push_str_of(&mut tmp37, &v_name.get());
tmp37.push_str(" の引数はメンバーにしてください。");
py_string(tmp37)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("boolean");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("is_bot_owner")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("is_bot_owner(member)")], &py_nil());
		let _ = py_set_attr(v_self.get(), "_uses_bot_owner", py_bool(true));
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["member", "user", "string", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("is_bot_owner の引数はメンバーかユーザーIDの文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("boolean");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("bot_owner_ids")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0)]), py_str_lit("bot_owner_ids()")], &py_nil());
		let _ = py_set_attr(v_self.get(), "_uses_bot_owner", py_bool(true));
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("list_channel_overwrites")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str_lit("list_channel_overwrites(channel)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "thread", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("list_channel_overwrites の引数はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str_lit("channel_overwrite")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str_lit("channel_overwrite(channel, role)")], &py_nil());
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "thread", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("channel_overwrite の1番目はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["role", "member", "user", "mentionable", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("channel_overwrite の2番目はロールかメンバーにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("record");
	}
	return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp39 = String::new();
py_push_str_of(&mut tmp39, &v_name.get());
tmp39.push_str(" は呼び出せません。");
py_string(tmp39)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_message_builtin(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let mut v_name: PyValue = py_pos(pos, kw, 0, "name", py_missing());
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let mut v_found: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_limit_arg: PyValue = py_nil();
	let mut v_options: PyValue = py_nil();
	let mut v_record: PyValue = py_nil();
	let v_types = PyCell::new(py_nil());
	let mut v_value: PyValue = py_nil();
	let mut v_value_expr: PyValue = py_nil();
	v_types.set({
let v_context = v_context.clone();
let v_expr = v_expr.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_scope = v_scope.clone();
let v_self = v_self.clone();
py_func_closure("types", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
return {
let tmp2 = py_get_attr(v_expr.get(), "args");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_arg = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_arg.set(tmp3);
	tmp1_out.push(fn_checker_Checker__check_expr(v_self.get(), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_nil()));
}
py_list_of(tmp1_out)
};
}))
});
	if py_truthy(&py_bool(py_eq(v_name.clone(), py_str_lit("purge_messages")))) {
		if py_truthy(&py_bool(!py_in_ints(py_len(py_get_attr(v_expr.get(), "args")), &[2, 3]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("purge_messages は (channel, 上限) の形で書いてください。上限は必須です。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("purge_messages の1番目はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["number", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("purge_messages の上限は整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_limit_arg = py_index(py_get_attr(v_expr.get(), "args"), py_int(1));
		if py_truthy(&py_bool(py_is_instance_named(v_limit_arg.clone(), &["Literal"]))) {
			v_value = py_get_attr(v_limit_arg.clone(), "value");
			if py_truthy(&{ let tmp1 = py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["int", "float"]))); if py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_is_instance_named(v_value.clone(), &["bool"])); if py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_unary_op(0, py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil()))); if py_truthy(&tmp3) { tmp3 } else { py_unary_op(0, py_bool({ let tmp4 = py_int(1); let tmp5 = v_value.clone(); let tmp6 = py_int(100); py_compare(tmp4.clone(), tmp5.clone()) <= 0 && py_compare(tmp5.clone(), tmp6.clone()) <= 0 })) } } } } } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("purge_messages の上限は1〜100の整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
		}
		v_options = py_dict_of(vec![py_str_lit("limit"), v_limit_arg.clone()]);
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			v_record = py_index(py_get_attr(v_expr.get(), "args"), py_int(2));
			if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_record.clone(), &["RecordLiteral"])))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("purge_messages の3番目はレコードにしてください（例: {from: member, contains: \"x\"}）。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			for tmp7 in py_iter_of(&py_get_attr(v_record.clone(), "items")) {
				let tmp8 = py_unpack(tmp7, 2);
				v_key = tmp8[0].clone();
				v_value_expr = tmp8[1].clone();
				if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("limit")))) {
					return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("purge_messages の上限は2番目に書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
				}
				let _ = py_set_index(v_options.clone(), v_key.clone(), v_value_expr.clone());
			}
		}
		let _ = fn_checker_Checker__require_permission(v_self.get(), &[py_str_lit("purge_messages"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_nil());
		for tmp9 in py_iter_of(&py_items(v_options.clone())) {
			let tmp10 = py_unpack(tmp9, 2);
			v_key = tmp10[0].clone();
			v_value_expr = tmp10[1].clone();
			if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("limit")))) {
				continue;
			}
			if py_truthy(&py_bool(!py_in_strs(v_key.clone(), &["from", "contains", "reason", "before", "after"]))) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp12 = String::new();
tmp12.push_str("purge_messages に ");
py_push_str_of(&mut tmp12, &v_key.clone());
tmp12.push_str(" は書けません。");
py_string(tmp12)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
			if py_truthy(&{ let tmp13 = py_bool(py_eq(v_key.clone(), py_str_lit("contains"))); if !py_truthy(&tmp13) { tmp13 } else { { let tmp14 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp14) { tmp14 } else { py_bool(!py_in(py_str_lit("message_content"), py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "intents"))) } } } }) {
				return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("purge_messages の contains には bot 宣言の intents に message_content が必要です。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
			}
		}
		return py_str_lit("number");
	}
	if py_truthy(&{ let tmp15 = py_bool(!py_in(py_str_lit("read_message_history"), v_permissions.get())); if !py_truthy(&tmp15) { tmp15 } else { py_bool(!py_in(py_str_lit("administrator"), v_permissions.get())) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[{
let mut tmp17 = String::new();
py_push_str_of(&mut tmp17, &v_name.clone());
tmp17.push_str(" には permission read_message_history（メッセージ履歴の閲覧）か bot_permission read_message_history の宣言が必要です。");
py_string(tmp17)
}, py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(py_eq(v_name.clone(), py_str_lit("fetch_message")))) {
		if py_truthy(&py_bool(!py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("fetch_message は (channel, メッセージID) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&{ let tmp18 = py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "unknown"])); if py_truthy(&tmp18) { tmp18 } else { py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("fetch_message は (channel, メッセージID) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		return py_str_lit("message");
	}
	if py_truthy(&py_bool(py_eq(v_name.clone(), py_str_lit("fetch_messages")))) {
		if py_truthy(&py_bool(!py_in_ints(py_len(py_get_attr(v_expr.get(), "args")), &[2, 3]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("fetch_messages は (channel, 件数) の形で書いてください。件数は必須です。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		v_found = py_call(v_types.get(), &[], &py_nil());
		if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "unknown"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("fetch_messages の1番目はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
		}
		let _ = fn_checker_Checker__check_history_limit(v_self.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_index(v_found.clone(), py_int(1)), py_get_attr(v_expr.get(), "line")], &py_nil());
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			let _ = fn_checker_Checker__check_history_options(v_self.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_get_attr(v_expr.get(), "line")], &py_nil());
		}
		return py_str_lit("list");
	}
	if py_truthy(&py_bool(!py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("search_messages は (channel, キーワード, 件数) の形で書いてください。件数は必須です。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp19 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp19) { tmp19 } else { py_bool(!py_in(py_str_lit("message_content"), py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "intents"))) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("search_messages には bot 宣言の intents に message_content が必要です。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
	v_found = py_call(v_types.get(), &[], &py_nil());
	if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(0)), &["channel", "unknown"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("search_messages の1番目はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
	if py_truthy(&py_bool(!py_in_strs(py_index(v_found.clone(), py_int(1)), &["string", "unknown"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.get(), &[py_str_lit("search_messages のキーワードは文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_nil()));
	}
	let _ = fn_checker_Checker__check_history_limit(v_self.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_index(v_found.clone(), py_int(2)), py_get_attr(v_expr.get(), "line")], &py_nil());
	return py_str_lit("list");
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_history_limit(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_arg: PyValue = py_pos(pos, kw, 0, "arg", py_missing());
	let mut v_arg_type: PyValue = py_pos(pos, kw, 1, "arg_type", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 2, "line", py_missing());
	let mut v_value: PyValue = py_nil();
	if py_truthy(&py_bool(!py_in_strs(v_arg_type.clone(), &["number", "unknown"]))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("履歴取得の件数は整数にしてください。"), v_line.clone()], &py_nil()));
	}
	if py_truthy(&py_bool(py_is_instance_named(v_arg.clone(), &["Literal"]))) {
		v_value = py_get_attr(v_arg.clone(), "value");
		if py_truthy(&{ let tmp1 = py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["int", "float"]))); if py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_is_instance_named(v_value.clone(), &["bool"])); if py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_unary_op(0, py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil()))); if py_truthy(&tmp3) { tmp3 } else { py_unary_op(0, py_bool({ let tmp4 = py_int(1); let tmp5 = v_value.clone(); let tmp6 = py_int(100); py_compare(tmp4.clone(), tmp5.clone()) <= 0 && py_compare(tmp5.clone(), tmp6.clone()) <= 0 })) } } } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("履歴取得の件数は1〜100の整数にしてください。"), v_line.clone()], &py_nil()));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_history_options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_arg: PyValue = py_pos(pos, kw, 0, "arg", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	let mut v__value: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_arg.clone(), &["RecordLiteral"])))) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("fetch_messages の3番目はレコードにしてください（例: {before: message}）。"), v_line.clone()], &py_nil()));
	}
	for tmp1 in py_iter_of(&py_get_attr(v_arg.clone(), "items")) {
		let tmp2 = py_unpack(tmp1, 2);
		v_key = tmp2[0].clone();
		v__value = tmp2[1].clone();
		if py_truthy(&py_bool(!py_in_strs(v_key.clone(), &["before", "after", "from"]))) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp4 = String::new();
tmp4.push_str("fetch_messages に ");
py_push_str_of(&mut tmp4, &v_key.clone());
tmp4.push_str(" は書けません。before、after、from だけ書けます。");
py_string(tmp4)
}, v_line.clone()], &py_nil()));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_binary(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_expr: PyValue = py_pos(pos, kw, 0, "expr", py_missing());
	let mut v_scope: PyValue = py_pos(pos, kw, 1, "scope", py_missing());
	let mut v_context: PyValue = py_pos(pos, kw, 2, "context", py_missing());
	let mut v_permissions: PyValue = py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_nil()));
	let mut v_guild_only: PyValue = py_pos(pos, kw, 4, "guild_only", py_bool(false));
	let mut v_left: PyValue = py_nil();
	let mut v_op: PyValue = py_nil();
	let mut v_right: PyValue = py_nil();
	v_left = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_expr.clone(), "left"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	v_right = fn_checker_Checker__check_expr(v_self.clone(), &[py_get_attr(v_expr.clone(), "right"), v_scope.clone(), v_context.clone(), v_permissions.clone(), v_guild_only.clone()], &py_nil());
	v_op = py_get_attr(v_expr.clone(), "op");
	if py_truthy(&py_bool(py_in_strs(v_op.clone(), &["and", "or"]))) {
		if py_truthy(&{ let tmp1 = py_bool(!py_in_strs(v_left.clone(), &["boolean", "unknown"])); if py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in_strs(v_right.clone(), &["boolean", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_op.clone());
tmp3.push_str(" の両側は真偽値にしてください。");
py_string(tmp3)
}, py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		return py_str_lit("boolean");
	}
	if py_truthy(&py_bool(py_eq(v_op.clone(), py_str_lit("contains")))) {
		if py_truthy(&py_bool(py_in_strs(v_left.clone(), &["list", "record"]))) {
			return py_str_lit("boolean");
		}
		if py_truthy(&{ let tmp4 = py_bool(!py_in_strs(v_left.clone(), &["string", "unknown"])); if py_truthy(&tmp4) { tmp4 } else { py_bool(!py_in_strs(v_right.clone(), &["string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("contains の左は文字列・リスト・レコードにしてください。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		return py_str_lit("boolean");
	}
	if py_truthy(&py_bool(py_in_strs(v_op.clone(), &["==", "!="]))) {
		if py_truthy(&{ let tmp5 = py_bool(!py_in_strs(v_left.clone(), &["unknown", "none"])); if !py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_bool(!py_in_strs(v_right.clone(), &["unknown", "none"])); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(!py_eq(v_left.clone(), v_right.clone())); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_bool(!py_eq(py_set_of(vec![v_left.clone(), v_right.clone()]), py_set_of(vec![py_str_lit("member"), py_str_lit("user")]))); if !py_truthy(&tmp8) { tmp8 } else { { let tmp9 = py_bool(!py_in(py_str_lit("mentionable"), py_set_of(vec![v_left.clone(), v_right.clone()]))); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_bool(!py_in(py_str_lit("list"), py_set_of(vec![v_left.clone(), v_right.clone()]))); if !py_truthy(&tmp10) { tmp10 } else { py_bool(!py_in(py_str_lit("record"), py_set_of(vec![v_left.clone(), v_right.clone()]))) } } } } } } } } } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("比べる値の型が合っていません。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		return py_str_lit("boolean");
	}
	if py_truthy(&py_bool(py_in_strs(v_op.clone(), &["<", "<=", ">", ">="]))) {
		if py_truthy(&{ let tmp11 = py_bool(!py_in_strs(v_left.clone(), &["number", "string", "unknown"])); if py_truthy(&tmp11) { tmp11 } else { py_bool(!py_in_strs(v_right.clone(), &["number", "string", "unknown"])) } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("大小を比べられるのは数値か文字列です。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		if py_truthy(&{ let tmp12 = py_bool(!py_eq(v_left.clone(), py_str_lit("unknown"))); if !py_truthy(&tmp12) { tmp12 } else { { let tmp13 = py_bool(!py_eq(v_right.clone(), py_str_lit("unknown"))); if !py_truthy(&tmp13) { tmp13 } else { py_bool(!py_eq(v_left.clone(), v_right.clone())) } } } }) {
			return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("比べる値の型が合っていません。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
		}
		return py_str_lit("boolean");
	}
	if py_truthy(&py_bool(py_eq(v_op.clone(), py_str_lit("+")))) {
		if py_truthy(&{ let tmp14 = py_bool(py_eq(v_left.clone(), py_str_lit("record"))); if !py_truthy(&tmp14) { tmp14 } else { py_bool(py_in_strs(v_right.clone(), &["record", "unknown"])) } }) {
			return py_str_lit("record");
		}
		if py_truthy(&{ let tmp15 = py_bool(py_eq(v_right.clone(), py_str_lit("record"))); if !py_truthy(&tmp15) { tmp15 } else { py_bool(py_eq(v_left.clone(), py_str_lit("unknown"))) } }) {
			return py_str_lit("record");
		}
		if py_truthy(&{ let tmp16 = py_bool(py_eq(v_left.clone(), py_str_lit("list"))); if !py_truthy(&tmp16) { tmp16 } else { py_bool(py_in_strs(v_right.clone(), &["list", "unknown"])) } }) {
			return py_str_lit("list");
		}
		if py_truthy(&{ let tmp17 = py_bool(py_eq(v_right.clone(), py_str_lit("list"))); if !py_truthy(&tmp17) { tmp17 } else { py_bool(py_eq(v_left.clone(), py_str_lit("unknown"))) } }) {
			return py_str_lit("list");
		}
		if py_truthy(&{ let tmp18 = py_bool(py_eq(v_left.clone(), py_str_lit("string"))); if py_truthy(&tmp18) { tmp18 } else { py_bool(py_eq(v_right.clone(), py_str_lit("string"))) } }) {
			return py_str_lit("string");
		}
		if py_truthy(&{ let tmp19 = py_bool(py_in_strs(v_left.clone(), &["number", "unknown"])); if !py_truthy(&tmp19) { tmp19 } else { py_bool(py_in_strs(v_right.clone(), &["number", "unknown"])) } }) {
			return py_str_lit("number");
		}
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[py_str_lit("+ の両側は数値か文字列にしてください。"), py_get_attr(v_expr.clone(), "line")], &py_nil()));
	}
	if py_truthy(&{ let tmp20 = py_bool(py_eq(v_op.clone(), py_str_lit("*"))); if !py_truthy(&tmp20) { tmp20 } else { { let tmp21 = py_bool(py_in_strs(v_left.clone(), &["string", "list"])); if !py_truthy(&tmp21) { tmp21 } else { py_bool(py_in_strs(v_right.clone(), &["number", "unknown"])) } } } }) {
		return v_left.clone();
	}
	if py_truthy(&{ let tmp22 = py_bool(!py_in_strs(v_left.clone(), &["number", "unknown"])); if py_truthy(&tmp22) { tmp22 } else { py_bool(!py_in_strs(v_right.clone(), &["number", "unknown"])) } }) {
		return py_raise_value(fn_checker_Checker_error(v_self.clone(), &[{
let mut tmp24 = String::new();
py_push_str_of(&mut tmp24, &v_op.clone());
tmp24.push_str(" の両側は数値にしてください。");
py_string(tmp24)
}, py_get_attr(v_expr.clone(), "line")], &py_nil()));
	}
	return py_str_lit("number");
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__warn_token_like(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_text: PyValue = py_pos(pos, kw, 0, "text", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	let mut v_location: PyValue = py_nil();
	if py_truthy(&py_call(py_get_attr(G_CHECKER__TOKEN_LIKE.with(|c| c.borrow().clone()), "search"), &[v_text.clone()], &py_nil())) {
		v_location = { if py_truthy(&py_get_attr(py_get_attr(v_self.clone(), "program"), "filename")) { {
let mut tmp1 = String::new();
py_push_str_of(&mut tmp1, &py_get_attr(py_get_attr(v_self.clone(), "program"), "filename"));
tmp1.push_str(":");
py_push_str_of(&mut tmp1, &v_line.clone());
py_string(tmp1)
} } else { {
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_line.clone());
tmp2.push_str("行目");
py_string(tmp2)
} } };
		let _ = py_append(py_get_attr(v_self.clone(), "warnings"), {
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &v_location.clone());
tmp3.push_str(": トークンらしき文字列があります。トークンはコードへ書かず、環境変数 DISCORD_TOKEN を使ってください。");
py_string(tmp3)
});
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_check_program(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	return py_call(py_get_attr(py_construct_named("Checker", &[v_program.clone()], &py_nil()), "check"), &[], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn py_init_checker() {
	let _ = py_register_class("CheckResult", py_class("CheckResult", vec![]));
	let _ = py_register_class("Checker", py_class("Checker", vec![("__init__", py_func("__init__", fn_checker_Checker___init__)), ("error", py_func("error", fn_checker_Checker_error)), ("check", py_func("check", fn_checker_Checker_check)), ("_check_declared_body", py_func("_check_declared_body", fn_checker_Checker__check_declared_body)), ("_check_stores", py_func("_check_stores", fn_checker_Checker__check_stores)), ("_check_histories", py_func("_check_histories", fn_checker_Checker__check_histories)), ("_check_functions", py_func("_check_functions", fn_checker_Checker__check_functions)), ("_inject_store_scope", py_func("_inject_store_scope", fn_checker_Checker__inject_store_scope)), ("_check_schedules", py_func("_check_schedules", fn_checker_Checker__check_schedules)), ("_check_reminders", py_func("_check_reminders", fn_checker_Checker__check_reminders)), ("_check_modals", py_func("_check_modals", fn_checker_Checker__check_modals)), ("_check_modal_field", py_func("_check_modal_field", fn_checker_Checker__check_modal_field)), ("_check_component_handlers", py_func("_check_component_handlers", fn_checker_Checker__check_component_handlers)), ("_check_bot_settings", py_func("_check_bot_settings", fn_checker_Checker__check_bot_settings)), ("_check_presence_values", py_func("_check_presence_values", fn_checker_Checker__check_presence_values)), ("_check_prefix_text", py_func("_check_prefix_text", fn_checker_Checker__check_prefix_text)), ("_check_all_commands", py_func("_check_all_commands", fn_checker_Checker__check_all_commands)), ("_check_command_name", py_func("_check_command_name", fn_checker_Checker__check_command_name)), ("_check_group", py_func("_check_group", fn_checker_Checker__check_group)), ("_check_command_settings", py_func("_check_command_settings", fn_checker_Checker__check_command_settings)), ("_check_localizations", py_func("_check_localizations", fn_checker_Checker__check_localizations)), ("_check_command", py_func("_check_command", fn_checker_Checker__check_command)), ("_check_option", py_func("_check_option", fn_checker_Checker__check_option)), ("_check_default", py_func("_check_default", fn_checker_Checker__check_default)), ("_check_declared_permissions", py_func("_check_declared_permissions", fn_checker_Checker__check_declared_permissions)), ("_check_permissions", py_func("_check_permissions", fn_checker_Checker__check_permissions)), ("_require_permission", py_func("_require_permission", fn_checker_Checker__require_permission)), ("_require_voice_intent", py_func("_require_voice_intent", fn_checker_Checker__require_voice_intent)), ("_check_body", py_func("_check_body", fn_checker_Checker__check_body)), ("_check_statement", py_func("_check_statement", fn_checker_Checker__check_statement)), ("_check_assign", py_func("_check_assign", fn_checker_Checker__check_assign)), ("_check_permission_list", py_func("_check_permission_list", fn_checker_Checker__check_permission_list)), ("_check_leave_guild", py_func("_check_leave_guild", fn_checker_Checker__check_leave_guild)), ("_check_action", py_func("_check_action", fn_checker_Checker__check_action)), ("_check_datetime_text", py_func("_check_datetime_text", fn_checker_Checker__check_datetime_text)), ("_check_asset_path", py_func("_check_asset_path", fn_checker_Checker__check_asset_path)), ("_check_string_list_literal", py_func("_check_string_list_literal", fn_checker_Checker__check_string_list_literal)), ("_check_audio_path", py_func("_check_audio_path", fn_checker_Checker__check_audio_path)), ("_check_video_path", py_func("_check_video_path", fn_checker_Checker__check_video_path)), ("_require_declared", py_func("_require_declared", fn_checker_Checker__require_declared)), ("_check_media_send", py_func("_check_media_send", fn_checker_Checker__check_media_send)), ("_check_media_url", py_func("_check_media_url", fn_checker_Checker__check_media_url)), ("_check_send_options", py_func("_check_send_options", fn_checker_Checker__check_send_options)), ("_check_purge", py_func("_check_purge", fn_checker_Checker__check_purge)), ("_check_payload", py_func("_check_payload", fn_checker_Checker__check_payload)), ("_check_button", py_func("_check_button", fn_checker_Checker__check_button)), ("_check_select", py_func("_check_select", fn_checker_Checker__check_select)), ("_check_select_options", py_func("_check_select_options", fn_checker_Checker__check_select_options)), ("_check_poll", py_func("_check_poll", fn_checker_Checker__check_poll)), ("_check_layout", py_func("_check_layout", fn_checker_Checker__check_layout)), ("_check_url", py_func("_check_url", fn_checker_Checker__check_url)), ("_check_embed", py_func("_check_embed", fn_checker_Checker__check_embed)), ("_check_text_expr", py_func("_check_text_expr", fn_checker_Checker__check_text_expr)), ("_require_literal", py_func("_require_literal", fn_checker_Checker__require_literal)), ("_check_expr", py_func("_check_expr", fn_checker_Checker__check_expr)), ("_check_call", py_func("_check_call", fn_checker_Checker__check_call)), ("_check_permission_name_literal", py_func("_check_permission_name_literal", fn_checker_Checker__check_permission_name_literal)), ("_check_community_builtin", py_func("_check_community_builtin", fn_checker_Checker__check_community_builtin)), ("_check_builtin", py_func("_check_builtin", fn_checker_Checker__check_builtin)), ("_check_http_builtin", py_func("_check_http_builtin", fn_checker_Checker__check_http_builtin)), ("_check_media_builtin", py_func("_check_media_builtin", fn_checker_Checker__check_media_builtin)), ("_check_message_builtin", py_func("_check_message_builtin", fn_checker_Checker__check_message_builtin)), ("_check_history_limit", py_func("_check_history_limit", fn_checker_Checker__check_history_limit)), ("_check_history_options", py_func("_check_history_options", fn_checker_Checker__check_history_options)), ("_check_binary", py_func("_check_binary", fn_checker_Checker__check_binary)), ("_warn_token_like", py_func("_warn_token_like", fn_checker_Checker__warn_token_like))]));
	G_CHECKER__TIMEZONES.with(|c| *c.borrow_mut() = py_nil());
	G_CHECKER_KNOWN_INTENTS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("guilds"), py_str_lit("guild_members"), py_str_lit("guild_moderation"), py_str_lit("guild_emojis_and_stickers"), py_str_lit("guild_integrations"), py_str_lit("guild_webhooks"), py_str_lit("guild_invites"), py_str_lit("guild_voice_states"), py_str_lit("guild_presences"), py_str_lit("guild_messages"), py_str_lit("guild_reactions"), py_str_lit("guild_typing"), py_str_lit("direct_messages"), py_str_lit("direct_reactions"), py_str_lit("direct_typing"), py_str_lit("message_content"), py_str_lit("guild_scheduled_events"), py_str_lit("auto_moderation_configuration"), py_str_lit("auto_moderation_execution"), py_str_lit("guild_polls"), py_str_lit("direct_polls")]));
	G_CHECKER_OPTION_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("string"), py_str_lit("number"), py_str_lit("integer"), py_str_lit("boolean"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("text_channel"), py_str_lit("voice_channel"), py_str_lit("role"), py_str_lit("user"), py_str_lit("mentionable"), py_str_lit("attachment")]));
	G_CHECKER_PARAM_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("unknown"), py_str_lit("string"), py_str_lit("number"), py_str_lit("boolean"), py_str_lit("list"), py_str_lit("record"), py_str_lit("dict"), py_str_lit("datetime"), py_str_lit("member"), py_str_lit("user"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("role"), py_str_lit("message"), py_str_lit("mentionable"), py_str_lit("attachment"), py_str_lit("thread"), py_str_lit("invite"), py_str_lit("emoji"), py_str_lit("sticker"), py_str_lit("presence"), py_str_lit("scheduled_event"), py_str_lit("automod_rule"), py_str_lit("automod_execution"), py_str_lit("audit_log_entry"), py_str_lit("webhook"), py_str_lit("forum_tag"), py_str_lit("stage_instance"), py_str_lit("soundboard_sound"), py_str_lit("file"), py_str_lit("recording"), py_str_lit("transcript")]));
	G_CHECKER_REMINDER_PARAM_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("unknown"), py_str_lit("string"), py_str_lit("number"), py_str_lit("boolean"), py_str_lit("list"), py_str_lit("record"), py_str_lit("dict"), py_str_lit("datetime")]));
	G_CHECKER_STORE_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("string"), py_str_lit("number"), py_str_lit("boolean"), py_str_lit("dict")]));
	G_CHECKER_OPTION_TYPE_MAP.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str_lit("string"), py_str_lit("string"), py_str_lit("number"), py_str_lit("number"), py_str_lit("integer"), py_str_lit("number"), py_str_lit("boolean"), py_str_lit("boolean"), py_str_lit("member"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("text_channel"), py_str_lit("channel"), py_str_lit("voice_channel"), py_str_lit("channel"), py_str_lit("role"), py_str_lit("role"), py_str_lit("user"), py_str_lit("user"), py_str_lit("mentionable"), py_str_lit("mentionable"), py_str_lit("attachment"), py_str_lit("attachment")]));
	G_CHECKER__MEMBER_PROPS.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("username"), py_str_lit("string"), py_str_lit("global_name"), py_str_lit("string"), py_str_lit("display_name"), py_str_lit("string"), py_str_lit("nickname"), py_str_lit("string"), py_str_lit("nick"), py_str_lit("string"), py_str_lit("mention"), py_str_lit("string"), py_str_lit("bot"), py_str_lit("boolean"), py_str_lit("avatar_url"), py_str_lit("string"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("joined_at"), py_str_lit("string"), py_str_lit("roles"), py_str_lit("list"), py_str_lit("role_count"), py_str_lit("number"), py_str_lit("role_names"), py_str_lit("list"), py_str_lit("top_role"), py_str_lit("role"), py_str_lit("color"), py_str_lit("string"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("voice_channel"), py_str_lit("channel"), py_str_lit("status"), py_str_lit("string"), py_str_lit("activity"), py_str_lit("string"), py_str_lit("activities"), py_str_lit("list"), py_str_lit("presence"), py_str_lit("presence"), py_str_lit("pending"), py_str_lit("boolean"), py_str_lit("premium_since"), py_str_lit("string"), py_str_lit("timed_out_until"), py_str_lit("string"), py_str_lit("is_on_mobile"), py_str_lit("boolean"), py_str_lit("voice_mute"), py_str_lit("boolean"), py_str_lit("voice_deaf"), py_str_lit("boolean"), py_str_lit("permissions"), py_str_lit("list")]));
	G_CHECKER__CHANNEL_PROPS.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("mention"), py_str_lit("string"), py_str_lit("type"), py_str_lit("string"), py_str_lit("voice"), py_str_lit("boolean"), py_str_lit("topic"), py_str_lit("string"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("position"), py_str_lit("number"), py_str_lit("category"), py_str_lit("channel"), py_str_lit("category_id"), py_str_lit("string"), py_str_lit("slowmode_delay"), py_str_lit("number"), py_str_lit("nsfw"), py_str_lit("boolean"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("jump_url"), py_str_lit("string"), py_str_lit("member_count"), py_str_lit("number"), py_str_lit("members"), py_str_lit("list"), py_str_lit("overwrites"), py_str_lit("list"), py_str_lit("parent"), py_str_lit("channel"), py_str_lit("available_tags"), py_str_lit("list"), py_str_lit("applied_tags"), py_str_lit("list"), py_str_lit("default_sort_order"), py_str_lit("string"), py_str_lit("default_layout"), py_str_lit("string"), py_str_lit("require_tag"), py_str_lit("boolean"), py_str_lit("default_thread_slowmode"), py_str_lit("number"), py_str_lit("default_reaction_emoji"), py_str_lit("string"), py_str_lit("stage_instance"), py_str_lit("stage_instance")]));
	G_CHECKER_PROPERTIES.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str_lit("message"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("content"), py_str_lit("string"), py_str_lit("clean_content"), py_str_lit("string"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("pinned"), py_str_lit("boolean"), py_str_lit("jump_url"), py_str_lit("string"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("edited_at"), py_str_lit("string"), py_str_lit("edited"), py_str_lit("boolean"), py_str_lit("reference"), py_str_lit("message"), py_str_lit("reference_id"), py_str_lit("string"), py_str_lit("attachments"), py_str_lit("list"), py_str_lit("attachment_count"), py_str_lit("number"), py_str_lit("embeds"), py_str_lit("list"), py_str_lit("embed_count"), py_str_lit("number"), py_str_lit("reactions"), py_str_lit("list"), py_str_lit("reaction_count"), py_str_lit("number"), py_str_lit("mentions"), py_str_lit("list"), py_str_lit("mention_count"), py_str_lit("number"), py_str_lit("role_mentions"), py_str_lit("list"), py_str_lit("channel_mentions"), py_str_lit("list"), py_str_lit("mention_everyone"), py_str_lit("boolean"), py_str_lit("type"), py_str_lit("string"), py_str_lit("system"), py_str_lit("boolean"), py_str_lit("tts"), py_str_lit("boolean"), py_str_lit("webhook_id"), py_str_lit("string"), py_str_lit("poll"), py_str_lit("poll"), py_str_lit("stickers"), py_str_lit("list"), py_str_lit("sticker_count"), py_str_lit("number")]), py_str_lit("poll"), py_dict_of(vec![py_str_lit("question"), py_str_lit("string"), py_str_lit("answers"), py_str_lit("list"), py_str_lit("answer_count"), py_str_lit("number"), py_str_lit("total_votes"), py_str_lit("number"), py_str_lit("multiple"), py_str_lit("boolean"), py_str_lit("expires_at"), py_str_lit("string"), py_str_lit("finalized"), py_str_lit("boolean"), py_str_lit("victor"), py_str_lit("string")]), py_str_lit("member"), py_builtin("dict", &[G_CHECKER__MEMBER_PROPS.with(|c| c.borrow().clone())], &py_nil()), py_str_lit("user"), py_builtin("dict", &[G_CHECKER__MEMBER_PROPS.with(|c| c.borrow().clone())], &py_nil()), py_str_lit("channel"), py_builtin("dict", &[G_CHECKER__CHANNEL_PROPS.with(|c| c.borrow().clone())], &py_nil()), py_str_lit("thread"), py_dict_of(vec![py_star(G_CHECKER__CHANNEL_PROPS.with(|c| c.borrow().clone())), py_str_lit("parent"), py_str_lit("channel"), py_str_lit("owner"), py_str_lit("member"), py_str_lit("archived"), py_str_lit("boolean"), py_str_lit("locked"), py_str_lit("boolean"), py_str_lit("private"), py_str_lit("boolean"), py_str_lit("auto_archive_duration"), py_str_lit("number"), py_str_lit("message_count"), py_str_lit("number"), py_str_lit("archived_at"), py_str_lit("string"), py_str_lit("applied_tags"), py_str_lit("list"), py_str_lit("tag_names"), py_str_lit("list"), py_str_lit("pinned"), py_str_lit("boolean"), py_str_lit("invitable"), py_str_lit("boolean")]), py_str_lit("guild"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("description"), py_str_lit("string"), py_str_lit("icon_url"), py_str_lit("string"), py_str_lit("banner_url"), py_str_lit("string"), py_str_lit("splash_url"), py_str_lit("string"), py_str_lit("discovery_splash_url"), py_str_lit("string"), py_str_lit("system_channel_flags"), py_str_lit("list"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("member_count"), py_str_lit("number"), py_str_lit("owner"), py_str_lit("member"), py_str_lit("role_count"), py_str_lit("number"), py_str_lit("channel_count"), py_str_lit("number"), py_str_lit("emoji_count"), py_str_lit("number"), py_str_lit("sticker_count"), py_str_lit("number"), py_str_lit("premium_tier"), py_str_lit("number"), py_str_lit("boost_count"), py_str_lit("number"), py_str_lit("members"), py_str_lit("list"), py_str_lit("roles"), py_str_lit("list"), py_str_lit("channels"), py_str_lit("list"), py_str_lit("categories"), py_str_lit("list"), py_str_lit("text_channels"), py_str_lit("list"), py_str_lit("voice_channels"), py_str_lit("list"), py_str_lit("threads"), py_str_lit("list"), py_str_lit("emojis"), py_str_lit("list"), py_str_lit("stickers"), py_str_lit("list"), py_str_lit("scheduled_events"), py_str_lit("list"), py_str_lit("automod_rules"), py_str_lit("list"), py_str_lit("soundboard_sounds"), py_str_lit("list"), py_str_lit("stage_instances"), py_str_lit("list"), py_str_lit("forums"), py_str_lit("list"), py_str_lit("stage_channels"), py_str_lit("list"), py_str_lit("afk_channel"), py_str_lit("channel"), py_str_lit("afk_timeout"), py_str_lit("number"), py_str_lit("system_channel"), py_str_lit("channel"), py_str_lit("rules_channel"), py_str_lit("channel"), py_str_lit("public_updates_channel"), py_str_lit("channel"), py_str_lit("verification_level"), py_str_lit("string"), py_str_lit("default_notifications"), py_str_lit("string"), py_str_lit("explicit_content_filter"), py_str_lit("string"), py_str_lit("preferred_locale"), py_str_lit("string"), py_str_lit("premium_progress_bar_enabled"), py_str_lit("boolean"), py_str_lit("features"), py_str_lit("list")]), py_str_lit("role"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("mention"), py_str_lit("string"), py_str_lit("color"), py_str_lit("string"), py_str_lit("position"), py_str_lit("number"), py_str_lit("managed"), py_str_lit("boolean"), py_str_lit("hoist"), py_str_lit("boolean"), py_str_lit("mentionable"), py_str_lit("boolean"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("member_count"), py_str_lit("number"), py_str_lit("members"), py_str_lit("list"), py_str_lit("permissions"), py_str_lit("list"), py_str_lit("icon_url"), py_str_lit("string"), py_str_lit("unicode_emoji"), py_str_lit("string"), py_str_lit("is_default"), py_str_lit("boolean"), py_str_lit("guild"), py_str_lit("guild")]), py_str_lit("reaction"), py_dict_of(vec![py_str_lit("emoji"), py_str_lit("string"), py_str_lit("emoji_id"), py_str_lit("string"), py_str_lit("emoji_name"), py_str_lit("string"), py_str_lit("animated"), py_str_lit("boolean"), py_str_lit("custom"), py_str_lit("boolean"), py_str_lit("me"), py_str_lit("boolean"), py_str_lit("count"), py_str_lit("number"), py_str_lit("message"), py_str_lit("message"), py_str_lit("member"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild")]), py_str_lit("voice_state"), py_dict_of(vec![py_str_lit("channel"), py_str_lit("channel"), py_str_lit("self_mute"), py_str_lit("boolean"), py_str_lit("self_deaf"), py_str_lit("boolean"), py_str_lit("mute"), py_str_lit("boolean"), py_str_lit("deaf"), py_str_lit("boolean"), py_str_lit("streaming"), py_str_lit("boolean"), py_str_lit("video"), py_str_lit("boolean"), py_str_lit("suppress"), py_str_lit("boolean"), py_str_lit("requested_to_speak_at"), py_str_lit("string")]), py_str_lit("mentionable"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("mention"), py_str_lit("string"), py_str_lit("kind"), py_str_lit("string")]), py_str_lit("attachment"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("filename"), py_str_lit("string"), py_str_lit("size"), py_str_lit("number"), py_str_lit("content_type"), py_str_lit("string"), py_str_lit("url"), py_str_lit("string"), py_str_lit("width"), py_str_lit("number"), py_str_lit("height"), py_str_lit("number"), py_str_lit("description"), py_str_lit("string"), py_str_lit("proxy_url"), py_str_lit("string"), py_str_lit("extension"), py_str_lit("string"), py_str_lit("spoiler"), py_str_lit("boolean"), py_str_lit("ephemeral"), py_str_lit("boolean"), py_str_lit("duration_seconds"), py_str_lit("number"), py_str_lit("is_image"), py_str_lit("boolean"), py_str_lit("is_video"), py_str_lit("boolean"), py_str_lit("is_audio"), py_str_lit("boolean"), py_str_lit("is_gif"), py_str_lit("boolean")]), py_str_lit("file"), py_dict_of(vec![py_str_lit("path"), py_str_lit("string"), py_str_lit("filename"), py_str_lit("string"), py_str_lit("size"), py_str_lit("number"), py_str_lit("content_type"), py_str_lit("string"), py_str_lit("extension"), py_str_lit("string"), py_str_lit("spoiler"), py_str_lit("boolean"), py_str_lit("description"), py_str_lit("string"), py_str_lit("width"), py_str_lit("number"), py_str_lit("height"), py_str_lit("number"), py_str_lit("is_image"), py_str_lit("boolean"), py_str_lit("is_video"), py_str_lit("boolean"), py_str_lit("is_audio"), py_str_lit("boolean"), py_str_lit("is_gif"), py_str_lit("boolean")]), py_str_lit("recording"), py_dict_of(vec![py_str_lit("path"), py_str_lit("string"), py_str_lit("filename"), py_str_lit("string"), py_str_lit("size"), py_str_lit("number"), py_str_lit("duration_seconds"), py_str_lit("number"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("member_count"), py_str_lit("number"), py_str_lit("transcribed"), py_str_lit("boolean"), py_str_lit("deleted"), py_str_lit("boolean")]), py_str_lit("transcript"), py_dict_of(vec![py_str_lit("text"), py_str_lit("string"), py_str_lit("language"), py_str_lit("string"), py_str_lit("duration_seconds"), py_str_lit("number"), py_str_lit("member"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("recording"), py_str_lit("recording")]), py_str_lit("interaction"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild")]), py_str_lit("bot"), py_dict_of(vec![py_str_lit("name"), py_str_lit("string"), py_str_lit("id"), py_str_lit("string"), py_str_lit("mention"), py_str_lit("string"), py_str_lit("avatar_url"), py_str_lit("string"), py_str_lit("status"), py_str_lit("string"), py_str_lit("activity"), py_str_lit("string"), py_str_lit("shard_count"), py_str_lit("number"), py_str_lit("shard_ids"), py_str_lit("list"), py_str_lit("timezone"), py_str_lit("string"), py_str_lit("ping"), py_str_lit("number"), py_str_lit("uptime"), py_str_lit("number")]), py_str_lit("component"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string")]), py_str_lit("voice"), py_dict_of(vec![py_str_lit("connected"), py_str_lit("boolean"), py_str_lit("playing"), py_str_lit("boolean"), py_str_lit("paused"), py_str_lit("boolean"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("queue_count"), py_str_lit("number"), py_str_lit("current"), py_str_lit("string"), py_str_lit("recording"), py_str_lit("boolean"), py_str_lit("transcribing"), py_str_lit("boolean"), py_str_lit("listening"), py_str_lit("boolean"), py_str_lit("streaming"), py_str_lit("boolean"), py_str_lit("stream"), py_str_lit("string")]), py_str_lit("track"), py_dict_of(vec![py_str_lit("title"), py_str_lit("string"), py_str_lit("kind"), py_str_lit("string")]), py_str_lit("invite"), py_dict_of(vec![py_str_lit("code"), py_str_lit("string"), py_str_lit("url"), py_str_lit("string"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("inviter"), py_str_lit("member"), py_str_lit("uses"), py_str_lit("number"), py_str_lit("max_uses"), py_str_lit("number"), py_str_lit("max_age"), py_str_lit("number"), py_str_lit("temporary"), py_str_lit("boolean"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("expires_at"), py_str_lit("string")]), py_str_lit("emoji"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("mention"), py_str_lit("string"), py_str_lit("url"), py_str_lit("string"), py_str_lit("animated"), py_str_lit("boolean"), py_str_lit("available"), py_str_lit("boolean"), py_str_lit("managed"), py_str_lit("boolean"), py_str_lit("require_colons"), py_str_lit("boolean"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("roles"), py_str_lit("list")]), py_str_lit("sticker"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("description"), py_str_lit("string"), py_str_lit("format"), py_str_lit("string"), py_str_lit("url"), py_str_lit("string"), py_str_lit("available"), py_str_lit("boolean"), py_str_lit("tags"), py_str_lit("string"), py_str_lit("emoji"), py_str_lit("string"), py_str_lit("guild"), py_str_lit("guild")]), py_str_lit("presence"), py_dict_of(vec![py_str_lit("status"), py_str_lit("string"), py_str_lit("activity"), py_str_lit("string"), py_str_lit("activities"), py_str_lit("list"), py_str_lit("member"), py_str_lit("member"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("mobile_status"), py_str_lit("string"), py_str_lit("desktop_status"), py_str_lit("string"), py_str_lit("web_status"), py_str_lit("string")]), py_str_lit("scheduled_event"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("description"), py_str_lit("string"), py_str_lit("location"), py_str_lit("string"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("creator"), py_str_lit("member"), py_str_lit("start_at"), py_str_lit("string"), py_str_lit("end_at"), py_str_lit("string"), py_str_lit("status"), py_str_lit("string"), py_str_lit("entity_type"), py_str_lit("string"), py_str_lit("user_count"), py_str_lit("number"), py_str_lit("cover_url"), py_str_lit("string"), py_str_lit("url"), py_str_lit("string"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("privacy_level"), py_str_lit("string")]), py_str_lit("automod_rule"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("enabled"), py_str_lit("boolean"), py_str_lit("event_type"), py_str_lit("string"), py_str_lit("trigger_type"), py_str_lit("string"), py_str_lit("actions"), py_str_lit("list"), py_str_lit("exempt_role_ids"), py_str_lit("list"), py_str_lit("exempt_channel_ids"), py_str_lit("list"), py_str_lit("keywords"), py_str_lit("list"), py_str_lit("regex_patterns"), py_str_lit("list"), py_str_lit("presets"), py_str_lit("list"), py_str_lit("allow_list"), py_str_lit("list"), py_str_lit("mention_limit"), py_str_lit("number"), py_str_lit("mention_raid_protection"), py_str_lit("boolean"), py_str_lit("creator"), py_str_lit("member")]), py_str_lit("automod_execution"), py_dict_of(vec![py_str_lit("rule_id"), py_str_lit("string"), py_str_lit("rule_name"), py_str_lit("string"), py_str_lit("action_type"), py_str_lit("string"), py_str_lit("member"), py_str_lit("member"), py_str_lit("user"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("message_id"), py_str_lit("string"), py_str_lit("content"), py_str_lit("string"), py_str_lit("matched_keyword"), py_str_lit("string"), py_str_lit("matched_content"), py_str_lit("string"), py_str_lit("alert_message_id"), py_str_lit("string")]), py_str_lit("audit_log_entry"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("action"), py_str_lit("string"), py_str_lit("category"), py_str_lit("string"), py_str_lit("user"), py_str_lit("member"), py_str_lit("member"), py_str_lit("member"), py_str_lit("target_id"), py_str_lit("string"), py_str_lit("target_type"), py_str_lit("string"), py_str_lit("reason"), py_str_lit("string"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("guild"), py_str_lit("guild")]), py_str_lit("webhook"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("avatar_url"), py_str_lit("string"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("type"), py_str_lit("string")]), py_str_lit("forum_tag"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("emoji"), py_str_lit("string"), py_str_lit("moderated"), py_str_lit("boolean"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild")]), py_str_lit("stage_instance"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("topic"), py_str_lit("string"), py_str_lit("privacy_level"), py_str_lit("string"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event")]), py_str_lit("soundboard_sound"), py_dict_of(vec![py_str_lit("id"), py_str_lit("string"), py_str_lit("name"), py_str_lit("string"), py_str_lit("volume"), py_str_lit("number"), py_str_lit("emoji"), py_str_lit("string"), py_str_lit("url"), py_str_lit("string"), py_str_lit("available"), py_str_lit("boolean"), py_str_lit("created_at"), py_str_lit("string"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("creator"), py_str_lit("member")])]));
	G_CHECKER_CONTEXTS.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str_lit("ready"), py_dict_of(vec![py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("message"), py_dict_of(vec![py_str_lit("message"), py_str_lit("message"), py_str_lit("author"), py_str_lit("member"), py_str_lit("member"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("command"), py_dict_of(vec![py_str_lit("interaction"), py_str_lit("interaction"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("prefix_command"), py_dict_of(vec![py_str_lit("message"), py_str_lit("message"), py_str_lit("author"), py_str_lit("member"), py_str_lit("member"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("button"), py_dict_of(vec![py_str_lit("interaction"), py_str_lit("interaction"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot"), py_str_lit("message"), py_str_lit("message"), py_str_lit("component"), py_str_lit("component")]), py_str_lit("select"), py_dict_of(vec![py_str_lit("interaction"), py_str_lit("interaction"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot"), py_str_lit("message"), py_str_lit("message"), py_str_lit("component"), py_str_lit("component"), py_str_lit("selected"), py_str_lit("string"), py_str_lit("selected_count"), py_str_lit("number"), py_str_lit("selected_items"), py_str_lit("list"), py_str_lit("selected_ids"), py_str_lit("list")]), py_str_lit("modal"), py_dict_of(vec![py_str_lit("interaction"), py_str_lit("interaction"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("member_join"), py_dict_of(vec![py_str_lit("member"), py_str_lit("member"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("member_leave"), py_dict_of(vec![py_str_lit("member"), py_str_lit("member"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("member_update"), py_dict_of(vec![py_str_lit("member"), py_str_lit("member"), py_str_lit("before"), py_str_lit("member"), py_str_lit("after"), py_str_lit("member"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("message_edit"), py_dict_of(vec![py_str_lit("message"), py_str_lit("message"), py_str_lit("before"), py_str_lit("message"), py_str_lit("after"), py_str_lit("message"), py_str_lit("author"), py_str_lit("member"), py_str_lit("member"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("message_delete"), py_dict_of(vec![py_str_lit("message"), py_str_lit("message"), py_str_lit("author"), py_str_lit("member"), py_str_lit("member"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("reaction_add"), py_dict_of(vec![py_str_lit("reaction"), py_str_lit("reaction"), py_str_lit("message"), py_str_lit("message"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("reaction_remove"), py_dict_of(vec![py_str_lit("reaction"), py_str_lit("reaction"), py_str_lit("message"), py_str_lit("message"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("voice_state"), py_dict_of(vec![py_str_lit("member"), py_str_lit("member"), py_str_lit("before"), py_str_lit("voice_state"), py_str_lit("after"), py_str_lit("voice_state"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("channel_create"), py_dict_of(vec![py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("channel_delete"), py_dict_of(vec![py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("channel_update"), py_dict_of(vec![py_str_lit("channel"), py_str_lit("channel"), py_str_lit("before"), py_str_lit("channel"), py_str_lit("after"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("role_create"), py_dict_of(vec![py_str_lit("role"), py_str_lit("role"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("role_delete"), py_dict_of(vec![py_str_lit("role"), py_str_lit("role"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("role_update"), py_dict_of(vec![py_str_lit("role"), py_str_lit("role"), py_str_lit("before"), py_str_lit("role"), py_str_lit("after"), py_str_lit("role"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("guild_join"), py_dict_of(vec![py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("guild_leave"), py_dict_of(vec![py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("playback_end"), py_dict_of(vec![py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot"), py_str_lit("track"), py_str_lit("track")]), py_str_lit("message_bulk_delete"), py_dict_of(vec![py_str_lit("messages"), py_str_lit("list"), py_str_lit("message_count"), py_str_lit("number"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("thread_create"), py_dict_of(vec![py_str_lit("thread"), py_str_lit("thread"), py_str_lit("channel"), py_str_lit("thread"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("thread_delete"), py_dict_of(vec![py_str_lit("thread"), py_str_lit("thread"), py_str_lit("channel"), py_str_lit("thread"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("thread_update"), py_dict_of(vec![py_str_lit("thread"), py_str_lit("thread"), py_str_lit("channel"), py_str_lit("thread"), py_str_lit("before"), py_str_lit("thread"), py_str_lit("after"), py_str_lit("thread"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("thread_member_join"), py_dict_of(vec![py_str_lit("thread"), py_str_lit("thread"), py_str_lit("channel"), py_str_lit("thread"), py_str_lit("member"), py_str_lit("member"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("thread_member_leave"), py_dict_of(vec![py_str_lit("thread"), py_str_lit("thread"), py_str_lit("channel"), py_str_lit("thread"), py_str_lit("member"), py_str_lit("member"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("invite_create"), py_dict_of(vec![py_str_lit("invite"), py_str_lit("invite"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("invite_delete"), py_dict_of(vec![py_str_lit("invite"), py_str_lit("invite"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("emoji_update"), py_dict_of(vec![py_str_lit("guild"), py_str_lit("guild"), py_str_lit("before"), py_str_lit("list"), py_str_lit("after"), py_str_lit("list"), py_str_lit("emojis"), py_str_lit("list"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("sticker_update"), py_dict_of(vec![py_str_lit("guild"), py_str_lit("guild"), py_str_lit("before"), py_str_lit("list"), py_str_lit("after"), py_str_lit("list"), py_str_lit("stickers"), py_str_lit("list"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("presence_update"), py_dict_of(vec![py_str_lit("member"), py_str_lit("member"), py_str_lit("before"), py_str_lit("presence"), py_str_lit("after"), py_str_lit("presence"), py_str_lit("presence"), py_str_lit("presence"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("typing_start"), py_dict_of(vec![py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot"), py_str_lit("started_at"), py_str_lit("string")]), py_str_lit("webhook_update"), py_dict_of(vec![py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("scheduled_event_create"), py_dict_of(vec![py_str_lit("event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("scheduled_event_update"), py_dict_of(vec![py_str_lit("event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("before"), py_str_lit("scheduled_event"), py_str_lit("after"), py_str_lit("scheduled_event"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("scheduled_event_delete"), py_dict_of(vec![py_str_lit("event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("scheduled_event_start"), py_dict_of(vec![py_str_lit("event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("scheduled_event_end"), py_dict_of(vec![py_str_lit("event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("scheduled_event"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("automod_rule_create"), py_dict_of(vec![py_str_lit("rule"), py_str_lit("automod_rule"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("automod_rule_update"), py_dict_of(vec![py_str_lit("rule"), py_str_lit("automod_rule"), py_str_lit("before"), py_str_lit("automod_rule"), py_str_lit("after"), py_str_lit("automod_rule"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("automod_rule_delete"), py_dict_of(vec![py_str_lit("rule"), py_str_lit("automod_rule"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("automod_execution"), py_dict_of(vec![py_str_lit("execution"), py_str_lit("automod_execution"), py_str_lit("rule"), py_str_lit("automod_rule"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("audit_log_create"), py_dict_of(vec![py_str_lit("entry"), py_str_lit("audit_log_entry"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("transcription"), py_dict_of(vec![py_str_lit("transcript"), py_str_lit("transcript"), py_str_lit("member"), py_str_lit("member"), py_str_lit("author"), py_str_lit("member"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("recording_end"), py_dict_of(vec![py_str_lit("recording"), py_str_lit("recording"), py_str_lit("channel"), py_str_lit("channel"), py_str_lit("guild"), py_str_lit("guild"), py_str_lit("bot"), py_str_lit("bot")]), py_str_lit("disconnect"), py_dict_of(vec![py_str_lit("bot"), py_str_lit("bot"), py_str_lit("disconnect_count"), py_str_lit("number")]), py_str_lit("reconnect"), py_dict_of(vec![py_str_lit("bot"), py_str_lit("bot"), py_str_lit("reconnect_count"), py_str_lit("number")])]));
	for tmp1 in py_iter_of(&py_values(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()))) {
		G_CHECKER__CONTEXT.with(|c| *c.borrow_mut() = tmp1);
		if py_truthy(&py_bool(py_in(py_str_lit("guild"), G_CHECKER__CONTEXT.with(|c| c.borrow().clone())))) {
			let _ = py_set_index(G_CHECKER__CONTEXT.with(|c| c.borrow().clone()), py_str_lit("voice"), py_str_lit("voice"));
		}
	}
	G_CHECKER_PERMISSIONS.with(|c| *c.borrow_mut() = G_COMMANDS_PERMISSION_NAMES.with(|c| c.borrow().clone()));
	G_CHECKER_ACTION_PERMISSIONS.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str_lit("kick"), py_str_lit("kick_members"), py_str_lit("ban"), py_str_lit("ban_members"), py_str_lit("unban"), py_str_lit("ban_members"), py_str_lit("timeout"), py_str_lit("moderate_members"), py_str_lit("remove_timeout"), py_str_lit("moderate_members"), py_str_lit("add_role"), py_str_lit("manage_roles"), py_str_lit("remove_role"), py_str_lit("manage_roles"), py_str_lit("delete_role"), py_str_lit("manage_roles"), py_str_lit("create_role"), py_str_lit("manage_roles"), py_str_lit("edit_role"), py_str_lit("manage_roles"), py_str_lit("delete_channel"), py_str_lit("manage_channels"), py_str_lit("create_channel"), py_str_lit("manage_channels"), py_str_lit("rename_channel"), py_str_lit("manage_channels"), py_str_lit("set_topic"), py_str_lit("manage_channels"), py_str_lit("edit_channel"), py_str_lit("manage_channels"), py_str_lit("set_channel_overwrite"), py_str_lit("manage_roles"), py_str_lit("clear_channel_overwrite"), py_str_lit("manage_roles"), py_str_lit("set_nickname"), py_str_lit("manage_nicknames"), py_str_lit("create_invite"), py_str_lit("create_instant_invite"), py_str_lit("delete_invite"), py_str_lit("manage_guild"), py_str_lit("list_invites"), py_str_lit("manage_guild"), py_str_lit("create_webhook"), py_str_lit("manage_webhooks"), py_str_lit("delete_webhook"), py_str_lit("manage_webhooks"), py_str_lit("edit_webhook"), py_str_lit("manage_webhooks"), py_str_lit("list_webhooks"), py_str_lit("manage_webhooks"), py_str_lit("pin"), py_str_lit("manage_messages"), py_str_lit("unpin"), py_str_lit("manage_messages"), py_str_lit("delete_message"), py_str_lit("manage_messages"), py_str_lit("purge_messages"), py_str_lit("manage_messages"), py_str_lit("end_poll"), py_str_lit("manage_messages"), py_str_lit("clear_reactions"), py_str_lit("manage_messages"), py_str_lit("join_thread"), py_str_lit("send_messages_in_threads"), py_str_lit("leave_thread"), py_str_lit("send_messages_in_threads"), py_str_lit("add_thread_member"), py_str_lit("manage_threads"), py_str_lit("remove_thread_member"), py_str_lit("manage_threads"), py_str_lit("archive_thread"), py_str_lit("manage_threads"), py_str_lit("unarchive_thread"), py_str_lit("manage_threads"), py_str_lit("lock_thread"), py_str_lit("manage_threads"), py_str_lit("unlock_thread"), py_str_lit("manage_threads"), py_str_lit("edit_thread"), py_str_lit("manage_threads"), py_str_lit("delete_thread"), py_str_lit("manage_threads"), py_str_lit("add_thread_tags"), py_str_lit("manage_threads"), py_str_lit("remove_thread_tags"), py_str_lit("manage_threads"), py_str_lit("set_thread_tags"), py_str_lit("manage_threads"), py_str_lit("create_thread"), py_str_lit("create_public_threads"), py_str_lit("create_private_thread"), py_str_lit("create_private_threads"), py_str_lit("create_forum_post"), py_str_lit("create_public_threads"), py_str_lit("create_forum_tag"), py_str_lit("manage_channels"), py_str_lit("edit_forum_tag"), py_str_lit("manage_channels"), py_str_lit("delete_forum_tag"), py_str_lit("manage_channels"), py_str_lit("crosspost"), py_str_lit("manage_messages"), py_str_lit("start_stage"), py_str_lit("manage_channels"), py_str_lit("edit_stage"), py_str_lit("manage_channels"), py_str_lit("end_stage"), py_str_lit("manage_channels"), py_str_lit("invite_speaker"), py_str_lit("mute_members"), py_str_lit("move_to_audience"), py_str_lit("mute_members"), py_str_lit("create_scheduled_event"), py_str_lit("manage_events"), py_str_lit("edit_scheduled_event"), py_str_lit("manage_events"), py_str_lit("delete_scheduled_event"), py_str_lit("manage_events"), py_str_lit("start_scheduled_event"), py_str_lit("manage_events"), py_str_lit("end_scheduled_event"), py_str_lit("manage_events"), py_str_lit("cancel_scheduled_event"), py_str_lit("manage_events"), py_str_lit("fetch_audit_logs"), py_str_lit("view_audit_log"), py_str_lit("create_automod_rule"), py_str_lit("manage_guild"), py_str_lit("edit_automod_rule"), py_str_lit("manage_guild"), py_str_lit("delete_automod_rule"), py_str_lit("manage_guild"), py_str_lit("list_automod_rules"), py_str_lit("manage_guild"), py_str_lit("edit_guild"), py_str_lit("manage_guild"), py_str_lit("create_emoji"), py_str_lit("create_expressions"), py_str_lit("edit_emoji"), py_str_lit("manage_expressions"), py_str_lit("delete_emoji"), py_str_lit("manage_expressions"), py_str_lit("create_sticker"), py_str_lit("create_expressions"), py_str_lit("edit_sticker"), py_str_lit("manage_expressions"), py_str_lit("delete_sticker"), py_str_lit("manage_expressions"), py_str_lit("create_soundboard_sound"), py_str_lit("create_expressions"), py_str_lit("edit_soundboard_sound"), py_str_lit("manage_expressions"), py_str_lit("delete_soundboard_sound"), py_str_lit("manage_expressions"), py_str_lit("play_soundboard_sound"), py_str_lit("use_soundboard"), py_str_lit("mute_member"), py_str_lit("mute_members"), py_str_lit("unmute_member"), py_str_lit("mute_members"), py_str_lit("deafen_member"), py_str_lit("deafen_members"), py_str_lit("undeafen_member"), py_str_lit("deafen_members"), py_str_lit("move_member"), py_str_lit("move_members"), py_str_lit("disconnect_member"), py_str_lit("move_members"), py_str_lit("remove_user_reaction"), py_str_lit("manage_messages"), py_str_lit("clear_reaction"), py_str_lit("manage_messages"), py_str_lit("edit_channel_overwrite"), py_str_lit("manage_roles"), py_str_lit("sync_channel_permissions"), py_str_lit("manage_roles"), py_str_lit("lock_channel"), py_str_lit("manage_roles"), py_str_lit("unlock_channel"), py_str_lit("manage_roles"), py_str_lit("send_sticker"), py_str_lit("use_external_stickers"), py_str_lit("start_recording"), py_str_lit("connect"), py_str_lit("stop_recording"), py_str_lit("connect"), py_str_lit("join_voice"), py_str_lit("connect"), py_str_lit("leave_voice"), py_str_lit("connect"), py_str_lit("play"), py_str_lit("speak"), py_str_lit("speak"), py_str_lit("speak"), py_str_lit("start_video"), py_str_lit("stream"), py_str_lit("stop_video"), py_str_lit("stream")]));
	G_CHECKER_EVENT_INTENTS.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str_lit("member_join"), py_str_lit("guild_members"), py_str_lit("member_leave"), py_str_lit("guild_members"), py_str_lit("member_update"), py_str_lit("guild_members"), py_str_lit("message"), py_str_lit("guild_messages"), py_str_lit("message_edit"), py_str_lit("guild_messages"), py_str_lit("message_delete"), py_str_lit("guild_messages"), py_str_lit("reaction_add"), py_str_lit("guild_reactions"), py_str_lit("reaction_remove"), py_str_lit("guild_reactions"), py_str_lit("voice_state"), py_str_lit("guild_voice_states"), py_str_lit("channel_create"), py_str_lit("guilds"), py_str_lit("channel_delete"), py_str_lit("guilds"), py_str_lit("channel_update"), py_str_lit("guilds"), py_str_lit("role_create"), py_str_lit("guilds"), py_str_lit("role_delete"), py_str_lit("guilds"), py_str_lit("role_update"), py_str_lit("guilds"), py_str_lit("guild_join"), py_str_lit("guilds"), py_str_lit("guild_leave"), py_str_lit("guilds"), py_str_lit("playback_end"), py_str_lit("guild_voice_states"), py_str_lit("message_bulk_delete"), py_str_lit("guild_messages"), py_str_lit("thread_create"), py_str_lit("guilds"), py_str_lit("thread_delete"), py_str_lit("guilds"), py_str_lit("thread_update"), py_str_lit("guilds"), py_str_lit("thread_member_join"), py_str_lit("guild_members"), py_str_lit("thread_member_leave"), py_str_lit("guild_members"), py_str_lit("invite_create"), py_str_lit("guild_invites"), py_str_lit("invite_delete"), py_str_lit("guild_invites"), py_str_lit("emoji_update"), py_str_lit("guild_emojis_and_stickers"), py_str_lit("sticker_update"), py_str_lit("guild_emojis_and_stickers"), py_str_lit("presence_update"), py_str_lit("guild_presences"), py_str_lit("typing_start"), py_str_lit("guild_typing"), py_str_lit("webhook_update"), py_str_lit("guild_webhooks"), py_str_lit("scheduled_event_create"), py_str_lit("guild_scheduled_events"), py_str_lit("scheduled_event_update"), py_str_lit("guild_scheduled_events"), py_str_lit("scheduled_event_delete"), py_str_lit("guild_scheduled_events"), py_str_lit("scheduled_event_start"), py_str_lit("guild_scheduled_events"), py_str_lit("scheduled_event_end"), py_str_lit("guild_scheduled_events"), py_str_lit("automod_rule_create"), py_str_lit("auto_moderation_configuration"), py_str_lit("automod_rule_update"), py_str_lit("auto_moderation_configuration"), py_str_lit("automod_rule_delete"), py_str_lit("auto_moderation_configuration"), py_str_lit("automod_execution"), py_str_lit("auto_moderation_execution"), py_str_lit("audit_log_create"), py_str_lit("guild_moderation"), py_str_lit("transcription"), py_str_lit("guild_voice_states"), py_str_lit("recording_end"), py_str_lit("guild_voice_states")]));
	G_CHECKER_GUILD_CONTEXTS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("schedule"), py_str_lit("member_join"), py_str_lit("member_leave"), py_str_lit("member_update"), py_str_lit("reaction_add"), py_str_lit("reaction_remove"), py_str_lit("voice_state"), py_str_lit("channel_create"), py_str_lit("channel_delete"), py_str_lit("channel_update"), py_str_lit("role_create"), py_str_lit("role_delete"), py_str_lit("role_update"), py_str_lit("guild_join"), py_str_lit("guild_leave"), py_str_lit("playback_end"), py_str_lit("message_bulk_delete"), py_str_lit("thread_create"), py_str_lit("thread_delete"), py_str_lit("thread_update"), py_str_lit("thread_member_join"), py_str_lit("thread_member_leave"), py_str_lit("invite_create"), py_str_lit("invite_delete"), py_str_lit("emoji_update"), py_str_lit("sticker_update"), py_str_lit("presence_update"), py_str_lit("webhook_update"), py_str_lit("scheduled_event_create"), py_str_lit("scheduled_event_update"), py_str_lit("scheduled_event_delete"), py_str_lit("scheduled_event_start"), py_str_lit("scheduled_event_end"), py_str_lit("automod_rule_create"), py_str_lit("automod_rule_update"), py_str_lit("automod_rule_delete"), py_str_lit("automod_execution"), py_str_lit("audit_log_create"), py_str_lit("transcription"), py_str_lit("recording_end")]));
	G_CHECKER_VOICE_ACTIONS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("join_voice"), py_str_lit("leave_voice"), py_str_lit("play"), py_str_lit("speak"), py_str_lit("pause_playback"), py_str_lit("resume_playback"), py_str_lit("stop_playback"), py_str_lit("start_recording"), py_str_lit("stop_recording"), py_str_lit("start_video"), py_str_lit("stop_video")]));
	G_CHECKER_AUDIO_EXTENSIONS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit(".mp3"), py_str_lit(".wav"), py_str_lit(".ogg"), py_str_lit(".opus"), py_str_lit(".m4a"), py_str_lit(".flac"), py_str_lit(".webm")]));
	G_CHECKER_VIDEO_EXTENSIONS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit(".mp4"), py_str_lit(".mov"), py_str_lit(".webm"), py_str_lit(".mkv")]));
	G_CHECKER__COMMAND_NAME.with(|c| *c.borrow_mut() = py_call(py_module_attr_lit("re", "compile"), &[py_str_lit("^[a-z0-9_-]{1,32}$")], &py_nil()));
	G_CHECKER__TOKEN_LIKE.with(|c| *c.borrow_mut() = py_call(py_module_attr_lit("re", "compile"), &[py_str_lit("(?:[A-Za-z0-9_-]{24,}\\.[A-Za-z0-9_-]{6,}\\.[A-Za-z0-9_-]{27,}|mfa\\.[A-Za-z0-9_-]{20,})")], &py_nil()));
	G_CHECKER__TYPE_NAMES_JA.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str_lit("string"), py_str_lit("文字列"), py_str_lit("number"), py_str_lit("数値"), py_str_lit("boolean"), py_str_lit("真偽値"), py_str_lit("member"), py_str_lit("メンバー"), py_str_lit("channel"), py_str_lit("チャンネル"), py_str_lit("guild"), py_str_lit("サーバー"), py_str_lit("message"), py_str_lit("メッセージ"), py_str_lit("interaction"), py_str_lit("インタラクション"), py_str_lit("bot"), py_str_lit("Bot"), py_str_lit("component"), py_str_lit("部品"), py_str_lit("role"), py_str_lit("ロール"), py_str_lit("user"), py_str_lit("ユーザー"), py_str_lit("mentionable"), py_str_lit("メンション対象"), py_str_lit("attachment"), py_str_lit("添付ファイル"), py_str_lit("reaction"), py_str_lit("リアクション"), py_str_lit("voice_state"), py_str_lit("VC状態"), py_str_lit("voice"), py_str_lit("音声"), py_str_lit("track"), py_str_lit("再生中の曲"), py_str_lit("poll"), py_str_lit("投票"), py_str_lit("thread"), py_str_lit("スレッド"), py_str_lit("invite"), py_str_lit("招待"), py_str_lit("emoji"), py_str_lit("絵文字"), py_str_lit("sticker"), py_str_lit("ステッカー"), py_str_lit("presence"), py_str_lit("プレゼンス"), py_str_lit("scheduled_event"), py_str_lit("スケジュールイベント"), py_str_lit("automod_rule"), py_str_lit("AutoModルール"), py_str_lit("automod_execution"), py_str_lit("AutoMod実行"), py_str_lit("audit_log_entry"), py_str_lit("監査ログ"), py_str_lit("webhook"), py_str_lit("Webhook"), py_str_lit("forum_tag"), py_str_lit("フォーラムタグ"), py_str_lit("stage_instance"), py_str_lit("ステージ"), py_str_lit("soundboard_sound"), py_str_lit("サウンドボード音声"), py_str_lit("file"), py_str_lit("ファイル"), py_str_lit("recording"), py_str_lit("録音"), py_str_lit("transcript"), py_str_lit("文字起こし"), py_str_lit("none"), py_str_lit("値なし"), py_str_lit("unknown"), py_str_lit("不明"), py_str_lit("list"), py_str_lit("リスト"), py_str_lit("record"), py_str_lit("辞書（レコード）"), py_str_lit("dict"), py_str_lit("辞書"), py_str_lit("datetime"), py_str_lit("日時"), py_str_lit("store_guild"), py_str_lit("サーバーの保存領域"), py_str_lit("store_member"), py_str_lit("メンバーの保存領域"), py_str_lit("store_global"), py_str_lit("全体の保存領域")]));
	G_CHECKER_SELECT_KINDS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("string"), py_str_lit("user"), py_str_lit("role"), py_str_lit("channel"), py_str_lit("mentionable")]));
	G_CHECKER_CHANNEL_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("text"), py_str_lit("voice"), py_str_lit("category"), py_str_lit("news"), py_str_lit("stage_voice"), py_str_lit("forum"), py_str_lit("media"), py_str_lit("public_thread"), py_str_lit("private_thread"), py_str_lit("news_thread")]));
	G_CHECKER_MODAL_FIELD_KINDS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("text"), py_str_lit("select"), py_str_lit("user_select"), py_str_lit("role_select"), py_str_lit("channel_select"), py_str_lit("mentionable_select"), py_str_lit("file_upload")]));
	G_CHECKER_MENTION_KINDS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("users"), py_str_lit("roles"), py_str_lit("everyone"), py_str_lit("replied_user")]));
	G_CHECKER_MODAL_FILE_DEFAULT_MAX_SIZE.with(|c| *c.borrow_mut() = py_int(10000000));
	G_CHECKER_MODAL_FILE_MAX_SIZE.with(|c| *c.borrow_mut() = py_int(25000000));
	G_CHECKER_BUILTIN_NAMES.with(|c| *c.borrow_mut() = py_builtin("frozenset", &[py_set_of(vec![py_str_lit("random_int"), py_str_lit("random_number"), py_str_lit("chance"), py_str_lit("choice"), py_str_lit("random_choice"), py_str_lit("shuffle"), py_str_lit("count"), py_str_lit("append"), py_str_lit("push"), py_str_lit("join"), py_str_lit("first"), py_str_lit("last"), py_str_lit("sum"), py_str_lit("keys"), py_str_lit("store_entries"), py_str_lit("store_sum"), py_str_lit("store_count"), py_str_lit("top_members"), py_str_lit("append_record"), py_str_lit("recent_records"), py_str_lit("count_records"), py_str_lit("find_channel"), py_str_lit("find_role"), py_str_lit("create_role"), py_str_lit("fetch_message"), py_str_lit("fetch_messages"), py_str_lit("search_messages"), py_str_lit("purge_messages"), py_str_lit("create_channel"), py_str_lit("member_store_for"), py_str_lit("guild_store_for"), py_str_lit("find_member"), py_str_lit("search_members"), py_str_lit("list_members"), py_str_lit("fetch_member"), py_str_lit("create_dm"), py_str_lit("open_dm"), py_str_lit("role_members"), py_str_lit("list_roles"), py_str_lit("search_roles"), py_str_lit("list_channels"), py_str_lit("search_channels"), py_str_lit("list_categories"), py_str_lit("create_invite"), py_str_lit("list_invites"), py_str_lit("create_webhook"), py_str_lit("list_webhooks"), py_str_lit("create_thread"), py_str_lit("create_forum_post"), py_str_lit("list_threads"), py_str_lit("find_thread"), py_str_lit("create_forum_tag"), py_str_lit("list_forum_tags"), py_str_lit("start_stage"), py_str_lit("stage_instance"), py_str_lit("create_scheduled_event"), py_str_lit("list_scheduled_events"), py_str_lit("find_scheduled_event"), py_str_lit("fetch_audit_logs"), py_str_lit("create_automod_rule"), py_str_lit("list_automod_rules"), py_str_lit("create_emoji"), py_str_lit("list_emojis"), py_str_lit("find_emoji"), py_str_lit("create_sticker"), py_str_lit("list_stickers"), py_str_lit("find_sticker"), py_str_lit("create_soundboard_sound"), py_str_lit("list_soundboard_sounds"), py_str_lit("find_soundboard_sound"), py_str_lit("local_file"), py_str_lit("spoiler_file"), py_str_lit("download_attachment"), py_str_lit("make_image"), py_str_lit("process_image"), py_str_lit("overlay_image"), py_str_lit("frame_image"), py_str_lit("image_info"), py_str_lit("transcribe_file"), py_str_lit("delete_recording"), py_str_lit("reaction_users"), py_str_lit("list_reaction_users"), py_str_lit("guild_emoji"), py_str_lit("emoji_mention"), py_str_lit("has_permission"), py_str_lit("has_any_permission"), py_str_lit("has_all_permissions"), py_str_lit("member_permissions"), py_str_lit("bot_permissions"), py_str_lit("has_role"), py_str_lit("has_any_role"), py_str_lit("has_all_roles"), py_str_lit("is_owner"), py_str_lit("is_administrator"), py_str_lit("is_bot_owner"), py_str_lit("bot_owner_ids"), py_str_lit("env"), py_str_lit("env_list"), py_str_lit("env_set"), py_str_lit("env_clear"), py_str_lit("env_list_add"), py_str_lit("env_list_remove"), py_str_lit("env_list_reset"), py_str_lit("list_channel_overwrites"), py_str_lit("channel_overwrite"), py_str_lit("first_attachment"), py_str_lit("trim"), py_str_lit("strip"), py_str_lit("lower"), py_str_lit("upper"), py_str_lit("title_case"), py_str_lit("capitalize"), py_str_lit("reverse_text"), py_str_lit("lines"), py_str_lit("words"), py_str_lit("is_blank"), py_str_lit("starts_with"), py_str_lit("ends_with"), py_str_lit("index_of"), py_str_lit("find_text"), py_str_lit("last_index_of"), py_str_lit("remove_prefix"), py_str_lit("remove_suffix"), py_str_lit("matches"), py_str_lit("count_text"), py_str_lit("replace"), py_str_lit("split"), py_str_lit("substring"), py_str_lit("slice_text"), py_str_lit("repeat_text"), py_str_lit("pad_left"), py_str_lit("pad_right"), py_str_lit("truncate_text"), py_str_lit("parse_number"), py_str_lit("to_number"), py_str_lit("to_text"), py_str_lit("to_string"), py_str_lit("format_number"), py_str_lit("values"), py_str_lit("dict_values"), py_str_lit("entries"), py_str_lit("dict_entries"), py_str_lit("dict_get"), py_str_lit("get_value"), py_str_lit("dict_set"), py_str_lit("set_value"), py_str_lit("dict_remove"), py_str_lit("remove_key"), py_str_lit("delete_key"), py_str_lit("dict_has"), py_str_lit("has_key"), py_str_lit("dict_merge"), py_str_lit("merge_records"), py_str_lit("merge"), py_str_lit("dict_from_entries"), py_str_lit("range"), py_str_lit("enumerate"), py_str_lit("sort_list"), py_str_lit("sorted_list"), py_str_lit("reverse_list"), py_str_lit("reversed_list"), py_str_lit("unique_list"), py_str_lit("unique"), py_str_lit("now"), py_str_lit("now_text"), py_str_lit("today"), py_str_lit("current_time"), py_str_lit("timestamp"), py_str_lit("date_parts"), py_str_lit("parse_datetime"), py_str_lit("format_datetime"), py_str_lit("add_seconds"), py_str_lit("add_minutes"), py_str_lit("add_hours"), py_str_lit("add_days"), py_str_lit("seconds_between"), py_str_lit("minutes_between"), py_str_lit("hours_between"), py_str_lit("days_between"), py_str_lit("is_before"), py_str_lit("is_after"), py_str_lit("weekday"), py_str_lit("weekday_name"), py_str_lit("is_today"), py_str_lit("time_until"), py_str_lit("duration_text"), py_str_lit("http_get"), py_str_lit("http_post"), py_str_lit("http_put"), py_str_lit("http_patch"), py_str_lit("http_delete"), py_str_lit("http_head"), py_str_lit("http_request"), py_str_lit("schedule_reminder"), py_str_lit("cancel_reminder"), py_str_lit("list_reminders"), py_str_lit("reminder_count"), py_str_lit("session_set"), py_str_lit("session_get"), py_str_lit("session_exists"), py_str_lit("session_delete"), py_str_lit("session_keys"), py_str_lit("invite_join"), py_str_lit("invite_leave"), py_str_lit("invite_snapshot"), py_str_lit("invite_stats"), py_str_lit("invite_stats_for"), py_str_lit("tts_speakers"), py_str_lit("run_external"), py_str_lit("replace_dict"), py_str_lit("apply_dictionary"), py_str_lit("round_number"), py_str_lit("floor_number"), py_str_lit("ceil_number"), py_str_lit("percent"), py_str_lit("format_percent"), py_str_lit("clamp_number"), py_str_lit("abs_number"), py_str_lit("min_number"), py_str_lit("max_number")])], &py_nil()));
}
