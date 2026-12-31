// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/checker.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること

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
thread_local! { static G_CHECKER_VOICE_ACTIONS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__CHANNEL_PROPS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__COMMAND_NAME: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__MEMBER_PROPS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__TIMEZONES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__TOKEN_LIKE: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__TYPE_NAMES_JA: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_CHECKER__CONTEXT: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker__available_timezones(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_available_timezones = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_is(G_CHECKER__TIMEZONES.with(|c| c.borrow().clone()), py_nil()))) {
		v_available_timezones.set(py_module_attr("zoneinfo", "available_timezones"));
		G_CHECKER__TIMEZONES.with(|c| *c.borrow_mut() = py_builtin("frozenset", &[py_call(v_available_timezones.get(), &[], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
	}
	return G_CHECKER__TIMEZONES.with(|c| c.borrow().clone());
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker__modal_value_type(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_field_decl = PyCell::new(py_pos(pos, kw, 0, "field_decl", py_missing()));
	let v_max_values = PyCell::new(py_nil());
	let v_single = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.get(), "kind"), py_str("text")))) {
		return py_str("string");
	}
	v_single.set(py_dict_get(py_dict_of(vec![py_str("select"), py_str("string"), py_str("user_select"), py_str("member"), py_str("role_select"), py_str("role"), py_str("channel_select"), py_str("channel"), py_str("mentionable_select"), py_str("mentionable"), py_str("file_upload"), py_str("attachment")]), py_get_attr(v_field_decl.get(), "kind"), py_str("string")));
	v_max_values.set(py_get_attr(v_field_decl.get(), "max_values"));
	if py_truthy(&py_bool(py_is(v_max_values.get(), py_nil()))) {
		v_max_values.set(py_int(1));
	}
	return { if py_truthy(&py_bool(py_eq(v_max_values.get(), py_int(1)))) { v_single.get() } else { py_str("list") } };
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker__literal_number(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_left = PyCell::new(py_nil());
	let v_right = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	if py_truthy(&{ let tmp1 = py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_is_instance(py_get_attr(v_expr.get(), "value"), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", py_bool(py_is_instance(py_get_attr(v_expr.get(), "value"), py_type_value("bool")))) } } } }) {
		return py_builtin("float", &[py_get_attr(v_expr.get(), "value")], &py_kw_dict(vec![]));
	}
	if py_truthy(&{ let tmp3 = py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Binary"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_eq(py_get_attr(v_expr.get(), "op"), py_str("*"))) } }) {
		v_left.set(fn_checker__literal_number(py_nil(), &[py_get_attr(v_expr.get(), "left")], &py_kw_dict(vec![])));
		v_right.set(fn_checker__literal_number(py_nil(), &[py_get_attr(v_expr.get(), "right")], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp4 = py_bool(!py_is(v_left.get(), py_nil())); if !py_truthy(&tmp4) { tmp4 } else { py_bool(!py_is(v_right.get(), py_nil())) } }) {
			return py_bin_op("*", v_left.get(), v_right.get());
		}
	}
	if py_truthy(&{ let tmp5 = py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Unary"))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_eq(py_get_attr(v_expr.get(), "op"), py_str("-"))) } }) {
		v_value.set(fn_checker__literal_number(py_nil(), &[py_get_attr(v_expr.get(), "operand")], &py_kw_dict(vec![])));
		return { if py_truthy(&py_bool(!py_is(v_value.get(), py_nil()))) { py_unary_op("-", v_value.get()) } else { py_nil() } };
	}
	return py_nil();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker___init__(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let _ = py_set_attr(v_self.get(), "program", v_program.get());
	let _ = py_set_attr(v_self.get(), "warnings", py_list_of(vec![]));
	let _ = py_set_attr(v_self.get(), "component_ids", py_dict_of(vec![py_str("button"), py_list_of(vec![]), py_str("select"), py_list_of(vec![])]));
	let _ = py_set_attr(v_self.get(), "modal_ids", py_builtin("set", &[], &py_kw_dict(vec![])));
	let _ = py_set_attr(v_self.get(), "store_decls", py_dict_of(vec![]));
	let _ = py_set_attr(v_self.get(), "function_decls", py_dict_of(vec![]));
	let _ = py_set_attr(v_self.get(), "history_decls", py_dict_of(vec![]));
	let _ = py_set_attr(v_self.get(), "reminder_decls", py_dict_of(vec![]));
	let _ = py_set_attr(v_self.get(), "_loop_depth", py_int(0));
	let _ = py_set_attr(v_self.get(), "_in_function", py_bool(false));
	let _ = py_set_attr(v_self.get(), "_actor_permissions", py_builtin("frozenset", &[], &py_kw_dict(vec![])));
	let _ = py_set_attr(v_self.get(), "_actor_bot_owner_only", py_bool(false));
	let _ = py_set_attr(v_self.get(), "_uses_bot_owner", py_bool(false));
	let _ = py_set_attr(v_self.get(), "_current_filename", py_get_attr(v_program.get(), "filename"));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker_error(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_message = PyCell::new(py_pos(pos, kw, 0, "message", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	return py_call(py_class_value("SabaError"), &[v_message.get(), v_line.get(), { let tmp2 = py_get_attr(v_self.get(), "_current_filename"); if py_truthy(&tmp2) { tmp2 } else { py_get_attr(py_get_attr(v_self.get(), "program"), "filename") } }], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker_check(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_bot = PyCell::new(py_nil());
	let v_field_decl = PyCell::new(py_nil());
	let v_handler = PyCell::new(py_nil());
	let v_intent = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_modal = PyCell::new(py_nil());
	let v_program = PyCell::new(py_nil());
	let v_required_intent = PyCell::new(py_nil());
	let v_scope = PyCell::new(py_nil());
	let v_seen_handlers = PyCell::new(py_nil());
	let v_seen_intents = PyCell::new(py_nil());
	v_program.set(py_get_attr(v_self.get(), "program"));
	if py_truthy(&py_bool(py_is(py_get_attr(v_program.get(), "bot"), py_nil()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("bot 宣言が必要です。"), py_int(1)], &py_kw_dict(vec![])));
	}
	v_bot.set(py_get_attr(v_program.get(), "bot"));
	if py_truthy(&py_unary_op("not", py_strip(py_get_attr(v_bot.get(), "name"), py_nil(), 0))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("bot の名前が空です。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen_intents.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp1 in py_iter(&py_get_attr(v_bot.get(), "intents")) {
		v_intent.set(tmp1);
		if py_truthy(&py_bool(!py_in(v_intent.get(), G_CHECKER_KNOWN_INTENTS.with(|c| c.borrow().clone())))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_string(["知らない intent ".to_string(), py_str_of(v_intent.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_intent.get(), G_CHECKER_KNOWN_INTENTS.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_intent.get(), v_seen_intents.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["intent ".to_string(), py_str_of(v_intent.get()), " が重なっています。".to_string()].concat()), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_intents.get(), v_intent.get());
	}
	let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[py_get_attr(v_bot.get(), "name"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_bot_settings"), &[v_bot.get()], &py_kw_dict(vec![]));
	let _ = fn_commands_resolve_commands(py_nil(), &[v_program.get()], &py_kw_dict(vec![]));
	if py_truthy(&py_bool(!py_eq(py_len(py_builtin("set", &[py_get_attr(v_program.get(), "extensions")], &py_kw_dict(vec![]))), py_len(py_get_attr(v_program.get(), "extensions"))))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("extension 名が重なっています。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp2 = py_unary_op("not", py_get_attr(v_program.get(), "handlers")); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_unary_op("not", py_call(py_get_attr(v_program.get(), "all_commands"), &[], &py_kw_dict(vec![]))); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_unary_op("not", py_get_attr(v_program.get(), "schedules")); if !py_truthy(&tmp4) { tmp4 } else { py_unary_op("not", py_get_attr(v_program.get(), "reminders")) } } } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("on ハンドラ、command、schedule、reminder のどれかが1つ以上必要です。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_check_stores"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_histories"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_functions"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_modals"), &[], &py_kw_dict(vec![]));
	v_seen_handlers.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp5 in py_iter(&py_get_attr(v_program.get(), "handlers")) {
		v_handler.set(tmp5);
		if py_truthy(&{ let tmp6 = py_bool(!py_in(py_get_attr(v_handler.get(), "event"), G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()))); if py_truthy(&tmp6) { tmp6 } else { py_bool(py_in(py_get_attr(v_handler.get(), "event"), py_set_of(vec![py_str("command"), py_str("prefix_command")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_bin_op("+", py_bin_op("+", py_string(["on ".to_string(), py_str_of(py_get_attr(v_handler.get(), "event")), " は使えません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_handler.get(), "event"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_name = PyCell::new(py_nil());
for tmp2 in py_iter(&G_CHECKER_CONTEXTS.with(|c| c.borrow().clone())) {
	v_name.set(tmp2);
	if !py_truthy(&py_bool(!py_in(v_name.get(), py_set_of(vec![py_str("command"), py_str("prefix_command")])))) { continue; }
	tmp1_out.push(v_name.get());
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))), py_str("使えるイベントは ")), py_join(py_str("、"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_name = PyCell::new(py_nil());
for tmp2 in py_iter(&G_CHECKER_CONTEXTS.with(|c| c.borrow().clone())) {
	v_name.set(tmp2);
	if !py_truthy(&py_bool(!py_in(v_name.get(), py_set_of(vec![py_str("command"), py_str("prefix_command")])))) { continue; }
	tmp1_out.push(py_string(["on ".to_string(), py_str_of(v_name.get())].concat()));
}
py_list_of(tmp1_out)
})), py_str(" です。")), py_get_attr(v_handler.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_declared_permissions"), &[v_handler.get()], &py_kw_dict(vec![]));
		if py_truthy(&py_get_attr(v_handler.get(), "bot_owner_only")) {
			let _ = py_set_attr(v_self.get(), "_uses_bot_owner", py_bool(true));
			if py_truthy(&py_unary_op("not", py_bin_op("&", py_set_of(vec![py_str("member"), py_str("author")]), py_builtin("set", &[py_index(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()), py_get_attr(v_handler.get(), "event"))], &py_kw_dict(vec![]))))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["on ".to_string(), py_str_of(py_get_attr(v_handler.get(), "event")), " には bot_owner_only を書けません（実行者がいないイベントです）。".to_string()].concat()), py_get_attr(v_handler.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		v_required_intent.set(py_dict_get(G_CHECKER_EVENT_INTENTS.with(|c| c.borrow().clone()), py_get_attr(v_handler.get(), "event"), py_nil()));
		if py_truthy(&{ let tmp7 = v_required_intent.get(); if !py_truthy(&tmp7) { tmp7 } else { py_bool(!py_in(v_required_intent.get(), py_get_attr(v_bot.get(), "intents"))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["on ".to_string(), py_str_of(py_get_attr(v_handler.get(), "event")), " には bot 宣言の intents に ".to_string(), py_str_of(v_required_intent.get()), " が必要です。".to_string()].concat()), py_get_attr(v_handler.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_handler.get(), "event"), py_set_of(vec![py_str("button"), py_str("select"), py_str("modal")])))) {
			if py_truthy(&py_unary_op("not", py_get_attr(v_handler.get(), "target_id"))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["on ".to_string(), py_str_of(py_get_attr(v_handler.get(), "event")), " には部品IDが必要です。".to_string()].concat()), py_get_attr(v_handler.get(), "line")], &py_kw_dict(vec![])));
			}
		} else {
			if py_truthy(&py_get_attr(v_handler.get(), "target_id")) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["on ".to_string(), py_str_of(py_get_attr(v_handler.get(), "event")), " には部品IDを書けません。".to_string()].concat()), py_get_attr(v_handler.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		v_key.set(py_tuple_of(vec![py_get_attr(v_handler.get(), "event"), py_get_attr(v_handler.get(), "target_id")]));
		if py_truthy(&py_bool(py_in(v_key.get(), v_seen_handlers.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("同じハンドラが重なっています。"), py_get_attr(v_handler.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_handlers.get(), v_key.get());
		v_scope.set(py_builtin("dict", &[py_index(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()), py_get_attr(v_handler.get(), "event"))], &py_kw_dict(vec![])));
		let _ = py_call(py_get_attr(v_self.get(), "_inject_store_scope"), &[v_scope.get()], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(py_eq(py_get_attr(v_handler.get(), "event"), py_str("modal")))) {
			v_modal.set(py_builtin("next", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_m = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_program.get(), "modals")) {
	v_m.set(tmp2);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_m.get(), "id"), py_get_attr(v_handler.get(), "target_id")))) { continue; }
	tmp1_out.push(v_m.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(py_is(v_modal.get(), py_nil()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_string(["モーダル ".to_string(), py_str_of(py_get_attr(v_handler.get(), "target_id")), " が宣言されていません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[{ let tmp11 = py_get_attr(v_handler.get(), "target_id"); if py_truthy(&tmp11) { tmp11 } else { py_str("") } }, py_get_attr(v_self.get(), "modal_ids")], &py_kw_dict(vec![]))), py_get_attr(v_handler.get(), "line")], &py_kw_dict(vec![])));
			}
			for tmp12 in py_iter(&py_get_attr(v_modal.get(), "fields")) {
				v_field_decl.set(tmp12);
				let _ = py_set_index(v_scope.get(), py_get_attr(v_field_decl.get(), "name"), fn_checker__modal_value_type(py_nil(), &[v_field_decl.get()], &py_kw_dict(vec![])));
				if py_truthy(&py_bool(!py_eq(py_get_attr(v_field_decl.get(), "kind"), py_str("text")))) {
					let _ = py_set_index(v_scope.get(), py_string([py_str_of(py_get_attr(v_field_decl.get(), "name")), "_values".to_string()].concat()), py_str("list"));
				}
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_declared_body"), &[v_handler.get(), py_get_attr(v_handler.get(), "body"), v_scope.get(), py_get_attr(v_handler.get(), "event"), py_get_attr(v_handler.get(), "guild_only")], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_check_all_commands"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_schedules"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_reminders"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_component_handlers"), &[v_seen_handlers.get()], &py_kw_dict(vec![]));
	if py_truthy(&{ let tmp13 = py_get_attr(v_self.get(), "_uses_bot_owner"); if !py_truthy(&tmp13) { tmp13 } else { py_unary_op("not", fn_env_config_owner_configured(py_nil(), &[v_program.get()], &py_kw_dict(vec![]))) } }) {
		let _ = py_append(py_get_attr(v_self.get(), "warnings"), py_str("bot_owner_only / is_bot_owner を使っていますが、bot 宣言に owner_id も owner_env もありません。このままでは誰もBotオーナーになれません。"));
	}
	return py_call(py_class_value("CheckResult"), &[], &py_kw_dict(vec![py_str("warnings"), py_get_attr(v_self.get(), "warnings")]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_declared_body(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_pos(pos, kw, 0, "decl", py_missing()));
	let v_body = PyCell::new(py_pos(pos, kw, 1, "body", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_previous_owner_only = PyCell::new(py_nil());
	let v_previous_permissions = PyCell::new(py_nil());
	v_previous_permissions.set(py_get_attr(v_self.get(), "_actor_permissions"));
	v_previous_owner_only.set(py_get_attr(v_self.get(), "_actor_bot_owner_only"));
	let _ = py_set_attr(v_self.get(), "_actor_permissions", py_builtin("frozenset", &[py_get_attr(v_decl.get(), "permissions")], &py_kw_dict(vec![])));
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
	let _ = py_call(py_get_attr(v_self.get(), "_check_body"), &[v_body.get(), v_scope.get(), v_context.get(), py_bin_op("|", py_builtin("frozenset", &[py_get_attr(v_decl.get(), "permissions")], &py_kw_dict(vec![])), py_builtin("frozenset", &[py_get_attr(v_decl.get(), "bot_permissions")], &py_kw_dict(vec![]))), v_guild_only.get()], &py_kw_dict(vec![]));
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

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_stores(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_nil());
	let v_exc = PyCell::new(py_nil());
	let v_field_decl = PyCell::new(py_nil());
	let v_ok = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	let v_validate_store_value = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	for tmp1 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "stores")) {
		v_decl.set(tmp1);
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.get(), "scope"), py_get_attr(v_self.get(), "store_decls")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["store ".to_string(), py_str_of(py_get_attr(v_decl.get(), "scope")), " が重なっています。".to_string()].concat()), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_set_index(py_get_attr(v_self.get(), "store_decls"), py_get_attr(v_decl.get(), "scope"), v_decl.get());
		if py_truthy(&py_unary_op("not", py_get_attr(v_decl.get(), "fields"))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["store ".to_string(), py_str_of(py_get_attr(v_decl.get(), "scope")), " には項目が1つ以上必要です。".to_string()].concat()), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_decl.get(), "fields")), py_int(100)) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("store の項目は100件までです。"), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
		for tmp2 in py_iter(&py_get_attr(v_decl.get(), "fields")) {
			v_field_decl.set(tmp2);
			if py_truthy(&py_bool(py_in(py_get_attr(v_field_decl.get(), "name"), v_seen.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["store の項目 ".to_string(), py_str_of(py_get_attr(v_field_decl.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_field_decl.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen.get(), py_get_attr(v_field_decl.get(), "name"));
			if py_truthy(&py_bool(!py_in(py_get_attr(v_field_decl.get(), "type_name"), G_CHECKER_STORE_TYPES.with(|c| c.borrow().clone())))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らない store の型 ".to_string(), py_str_of(py_get_attr(v_field_decl.get(), "type_name")), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_field_decl.get(), "type_name"), G_CHECKER_STORE_TYPES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("store の型は string、number、boolean、dict のどれかです（例: data: dict default {}）。")), py_get_attr(v_field_decl.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_unary_op("not", py_get_attr(v_field_decl.get(), "has_default"))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["store の項目 ".to_string(), py_str_of(py_get_attr(v_field_decl.get(), "name")), " には default が必要です。".to_string()].concat()), py_get_attr(v_field_decl.get(), "line")], &py_kw_dict(vec![])));
			}
			v_value.set(py_get_attr(v_field_decl.get(), "default"));
			v_ok.set(py_index(py_dict_of(vec![py_str("string"), py_bool(py_is_instance(v_value.get(), py_type_value("str"))), py_str("number"), { let tmp3 = py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))); if !py_truthy(&tmp3) { tmp3 } else { py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_type_value("bool")))) } }, py_str("boolean"), py_bool(py_is_instance(v_value.get(), py_type_value("bool"))), py_str("dict"), py_bool(py_is_instance(v_value.get(), py_type_value("dict")))]), py_get_attr(v_field_decl.get(), "type_name")));
			if py_truthy(&py_unary_op("not", v_ok.get())) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["store の項目 ".to_string(), py_str_of(py_get_attr(v_field_decl.get(), "name")), " の default が型と合っていません。".to_string()].concat()), py_get_attr(v_field_decl.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_is_instance(v_value.get(), py_type_value("str")))) {
				if py_truthy(&py_bool(py_compare(py_len(v_value.get()), py_int(4000)) > 0)) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("store の文字列は4000文字以内にしてください。"), py_get_attr(v_field_decl.get(), "line")], &py_kw_dict(vec![])));
				}
				let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[v_value.get(), py_get_attr(v_field_decl.get(), "line")], &py_kw_dict(vec![]));
			}
			if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.get(), "type_name"), py_str("dict")))) {
				v_validate_store_value.set(py_func("validate_store_value", py_validate_store_value));
				let tmp4_v_field_decl = v_field_decl.clone();
				let tmp5_v_self = v_self.clone();
				let tmp6_v_validate_store_value = v_validate_store_value.clone();
				let tmp7_v_value = v_value.clone();
				let tmp8_v_exc = v_exc.clone();
				let tmp9_v_field_decl = v_field_decl.clone();
				let tmp10_v_self = v_self.clone();
				let (tmp11, tmp12) = py_try(
					move || -> (String, PyValue) {
	let v_field_decl = tmp4_v_field_decl;
	let v_self = tmp5_v_self;
	let v_validate_store_value = tmp6_v_validate_store_value;
	let v_value = tmp7_v_value;
	let _ = py_call(v_validate_store_value.get(), &[v_field_decl.get(), v_value.get(), py_get_attr(v_field_decl.get(), "line"), py_get_attr(v_self.get(), "_current_filename")], &py_kw_dict(vec![]));
	("".to_string(), py_nil())
},
					vec![PyHandler { types: vec!["SabaError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_exc = tmp8_v_exc.clone();
	let v_field_decl = tmp9_v_field_decl.clone();
	let v_self = tmp10_v_self.clone();
	let v__exc = PyCell::new(v__exc);
	v_exc.set(v__exc.get());
	return ("".to_string(), py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_get_attr(v_exc.get(), "message"), py_get_attr(v_field_decl.get(), "line")], &py_kw_dict(vec![]))));
}) }],
					None);
				if tmp11 == "return" { return tmp12; }
				if tmp11 == "break" { break; }
				if tmp11 == "continue" { continue; }
				let _ = tmp12;
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_histories(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_nil());
	for tmp1 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "histories")) {
		v_decl.set(tmp1);
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.get(), "name"), py_get_attr(v_self.get(), "history_decls")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["history ".to_string(), py_str_of(py_get_attr(v_decl.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_set_index(py_get_attr(v_self.get(), "history_decls"), py_get_attr(v_decl.get(), "name"), v_decl.get());
		if py_truthy(&py_unary_op("not", py_bool({ let tmp2 = py_int(1); let tmp3 = py_get_attr(v_decl.get(), "limit"); let tmp4 = py_int(100000); py_compare(tmp2.clone(), tmp3.clone()) <= 0 && py_compare(tmp3.clone(), tmp4.clone()) <= 0 }))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("history の limit は1〜100000にしてください。"), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_functions(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_builtin_names = PyCell::new(py_nil());
	let v_decl = PyCell::new(py_nil());
	let v_param_name = PyCell::new(py_nil());
	let v_scope = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	let v_type_name = PyCell::new(py_nil());
	v_builtin_names.set(G_CHECKER_BUILTIN_NAMES.with(|c| c.borrow().clone()));
	for tmp1 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "functions")) {
		v_decl.set(tmp1);
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.get(), "name"), py_get_attr(v_self.get(), "function_decls")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["関数 ".to_string(), py_str_of(py_get_attr(v_decl.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.get(), "name"), v_builtin_names.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["関数名 ".to_string(), py_str_of(py_get_attr(v_decl.get(), "name")), " は組み込みと重なっています。".to_string()].concat()), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_set_index(py_get_attr(v_self.get(), "function_decls"), py_get_attr(v_decl.get(), "name"), v_decl.get());
	}
	for tmp2 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "functions")) {
		v_decl.set(tmp2);
		let _ = py_call(py_get_attr(v_self.get(), "_check_declared_permissions"), &[v_decl.get()], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_decl.get(), "params")), py_int(10)) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("関数の引数は10個までです。"), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		v_scope.set(py_dict_of(vec![py_str("bot"), py_str("bot"), py_str("guild"), py_str("guild"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("message"), py_str("message"), py_str("interaction"), py_str("interaction"), py_str("voice"), py_str("voice"), py_str("thread"), py_str("thread"), py_str("invite"), py_str("invite"), py_str("webhook"), py_str("webhook"), py_str("event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("rule"), py_str("automod_rule"), py_str("entry"), py_str("audit_log_entry"), py_str("emoji"), py_str("emoji"), py_str("sticker"), py_str("sticker"), py_str("tag"), py_str("forum_tag"), py_str("stage"), py_str("stage_instance"), py_str("sound"), py_str("soundboard_sound")]));
		v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
		for tmp3 in py_iter(&py_get_attr(v_decl.get(), "params")) {
			let tmp4 = py_unpack(tmp3, 2);
			v_param_name.set(tmp4[0].clone());
			v_type_name.set(tmp4[1].clone());
			if py_truthy(&py_bool(py_in(v_param_name.get(), v_seen.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["引数 ".to_string(), py_str_of(v_param_name.get()), " が重なっています。".to_string()].concat()), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen.get(), v_param_name.get());
			if py_truthy(&py_bool(!py_in(v_type_name.get(), G_CHECKER_PARAM_TYPES.with(|c| c.borrow().clone())))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_string(["知らない引数の型 ".to_string(), py_str_of(v_type_name.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_type_name.get(), G_CHECKER_PARAM_TYPES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_set_index(v_scope.get(), v_param_name.get(), { if py_truthy(&py_bool(py_in(v_type_name.get(), py_set_of(vec![py_str("dict"), py_str("datetime")])))) { py_str("record") } else { v_type_name.get() } });
		}
		let _ = py_call(py_get_attr(v_self.get(), "_inject_store_scope"), &[v_scope.get()], &py_kw_dict(vec![]));
		let _ = py_set_attr(v_self.get(), "_in_function", py_bool(true));
		let tmp5_v_decl = v_decl.clone();
		let tmp6_v_scope = v_scope.clone();
		let tmp7_v_self = v_self.clone();
		let tmp8_v_self = v_self.clone();
		let (tmp9, tmp10) = py_try(
			move || -> (String, PyValue) {
	let v_decl = tmp5_v_decl;
	let v_scope = tmp6_v_scope;
	let v_self = tmp7_v_self;
	let _ = py_call(py_get_attr(v_self.get(), "_check_declared_body"), &[v_decl.get(), py_get_attr(v_decl.get(), "body"), v_scope.get(), py_str("function"), py_get_attr(v_decl.get(), "guild_only")], &py_kw_dict(vec![]));
	("".to_string(), py_nil())
},
			vec![],
			Some(Rc::new(move || {
	let v_self = tmp8_v_self.clone();
	let _ = (move || -> (String, PyValue) {
	let _ = py_set_attr(v_self.get(), "_in_function", py_bool(false));
	("".to_string(), py_nil())
}
	)();
})));
		if tmp9 == "return" { return tmp10; }
		if tmp9 == "break" { break; }
		if tmp9 == "continue" { continue; }
		let _ = tmp10;
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__inject_store_scope(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_scope = PyCell::new(py_pos(pos, kw, 0, "scope", py_missing()));
	if py_truthy(&py_bool(py_in(py_str("global"), py_get_attr(v_self.get(), "store_decls")))) {
		let _ = py_set_index(v_scope.get(), py_str("global_store"), py_str("store_global"));
	}
	if py_truthy(&{ let tmp1 = py_bool(py_in(py_str("guild"), py_get_attr(v_self.get(), "store_decls"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_str("guild"), v_scope.get())) } }) {
		let _ = py_set_index(v_scope.get(), py_str("guild_store"), py_str("store_guild"));
	}
	if py_truthy(&{ let tmp2 = py_bool(py_in(py_str("member"), py_get_attr(v_self.get(), "store_decls"))); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_bool(py_in(py_str("member"), v_scope.get())); if py_truthy(&tmp3) { tmp3 } else { py_bool(py_in(py_str("author"), v_scope.get())) } } } }) {
		let _ = py_set_index(v_scope.get(), py_str("member_store"), py_str("store_member"));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_schedules(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_context = PyCell::new(py_nil());
	let v_decl = PyCell::new(py_nil());
	let v_scope = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp1 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "schedules")) {
		v_decl.set(tmp1);
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.get(), "name"), v_seen.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["schedule ".to_string(), py_str_of(py_get_attr(v_decl.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen.get(), py_get_attr(v_decl.get(), "name"));
		let _ = py_call(py_get_attr(v_self.get(), "_check_declared_permissions"), &[v_decl.get()], &py_kw_dict(vec![]));
		if py_truthy(&py_get_attr(v_decl.get(), "bot_owner_only")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("schedule には bot_owner_only を書けません（実行者がいないためです）。"), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_decl.get(), "kind"), py_str("daily")))) {
			if py_truthy(&py_bool(py_is(py_call(py_func_closure("parse_daily_time", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_parse_daily_time(&py_str_of(pos[0].clone())) })), &[py_get_attr(v_decl.get(), "time_text")], &py_kw_dict(vec![])), py_nil()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("daily at は \"07:00\" のような HH:MM 形式で書いてください。"), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_is(py_call(py_func_closure("load_timezone", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_load_timezone(&py_str_of(pos[0].clone())) })), &[py_get_attr(v_decl.get(), "timezone_name")], &py_kw_dict(vec![])), py_nil()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らない timezone ".to_string(), py_str_of(py_get_attr(v_decl.get(), "timezone_name")), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_decl.get(), "timezone_name"), fn_checker__available_timezones(py_nil(), &[], &py_kw_dict(vec![]))], &py_kw_dict(vec![]))), py_str("例: \"Asia/Tokyo\"")), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
			}
		} else {
			if py_truthy(&py_unary_op("not", py_bool({ let tmp2 = py_int(60); let tmp3 = py_get_attr(v_decl.get(), "interval_seconds"); let tmp4 = py_bin_op("*", py_int(7), py_int(86400)); py_compare(tmp2.clone(), tmp3.clone()) <= 0 && py_compare(tmp3.clone(), tmp4.clone()) <= 0 }))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("every の間隔は1分〜7日にしてください。"), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&py_get_attr(v_decl.get(), "per_guild")) {
			v_scope.set(py_dict_of(vec![py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot"), py_str("voice"), py_str("voice")]));
			v_context.set(py_str("schedule"));
		} else {
			v_scope.set(py_dict_of(vec![py_str("bot"), py_str("bot")]));
			v_context.set(py_str("schedule_global"));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_inject_store_scope"), &[v_scope.get()], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "_check_declared_body"), &[v_decl.get(), py_get_attr(v_decl.get(), "body"), v_scope.get(), v_context.get(), py_get_attr(v_decl.get(), "per_guild")], &py_kw_dict(vec![]));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_reminders(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_nil());
	let v_filename = PyCell::new(py_nil());
	let v_param_name = PyCell::new(py_nil());
	let v_scope = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	let v_type_name = PyCell::new(py_nil());
	for tmp1 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "reminders")) {
		v_decl.set(tmp1);
		v_filename.set(py_get_attr_call(v_decl.get(), py_str("filename"), py_nil(), true));
		if py_truthy(&v_filename.get()) {
			let _ = py_set_attr(v_self.get(), "_current_filename", v_filename.get());
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.get(), "name"), py_get_attr(v_self.get(), "reminder_decls")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["reminder ".to_string(), py_str_of(py_get_attr(v_decl.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_decl.get(), "name"), py_get_attr(v_self.get(), "function_decls")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["reminder ".to_string(), py_str_of(py_get_attr(v_decl.get(), "name")), " は関数名と重なっています。".to_string()].concat()), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_set_index(py_get_attr(v_self.get(), "reminder_decls"), py_get_attr(v_decl.get(), "name"), v_decl.get());
	}
	for tmp2 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "reminders")) {
		v_decl.set(tmp2);
		v_filename.set(py_get_attr_call(v_decl.get(), py_str("filename"), py_nil(), true));
		if py_truthy(&v_filename.get()) {
			let _ = py_set_attr(v_self.get(), "_current_filename", v_filename.get());
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_declared_permissions"), &[v_decl.get()], &py_kw_dict(vec![]));
		if py_truthy(&py_get_attr(v_decl.get(), "bot_owner_only")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reminder には bot_owner_only を書けません（実行者がいないためです）。"), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_decl.get(), "params")), py_int(10)) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reminder の引数は10個までです。"), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		v_scope.set(py_dict_of(vec![py_str("bot"), py_str("bot"), py_str("guild"), py_str("guild"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("voice"), py_str("voice")]));
		v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
		for tmp3 in py_iter(&py_get_attr(v_decl.get(), "params")) {
			let tmp4 = py_unpack(tmp3, 2);
			v_param_name.set(tmp4[0].clone());
			v_type_name.set(tmp4[1].clone());
			if py_truthy(&{ let tmp5 = py_bool(py_in(v_param_name.get(), v_seen.get())); if py_truthy(&tmp5) { tmp5 } else { py_bool(py_in(v_param_name.get(), v_scope.get())) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["reminder の引数 ".to_string(), py_str_of(v_param_name.get()), " が重なっています。".to_string()].concat()), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen.get(), v_param_name.get());
			if py_truthy(&py_bool(!py_in(v_type_name.get(), G_CHECKER_REMINDER_PARAM_TYPES.with(|c| c.borrow().clone())))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らない reminder の引数の型 ".to_string(), py_str_of(v_type_name.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_type_name.get(), G_CHECKER_REMINDER_PARAM_TYPES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("reminder の引数には文字列・数値・真偽値・リスト・辞書だけ使えます（保存して再起動後も使うため）。")), py_get_attr(v_decl.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_set_index(v_scope.get(), v_param_name.get(), { if py_truthy(&py_bool(py_in(v_type_name.get(), py_set_of(vec![py_str("dict"), py_str("datetime")])))) { py_str("record") } else { v_type_name.get() } });
		}
		let _ = py_call(py_get_attr(v_self.get(), "_inject_store_scope"), &[v_scope.get()], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "_check_declared_body"), &[v_decl.get(), py_get_attr(v_decl.get(), "body"), v_scope.get(), py_str("reminder"), py_get_attr(v_decl.get(), "guild_only")], &py_kw_dict(vec![]));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_modals(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_field_decl = PyCell::new(py_nil());
	let v_modal = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	for tmp1 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "modals")) {
		v_modal.set(tmp1);
		if py_truthy(&py_bool(py_in(py_get_attr(v_modal.get(), "id"), py_get_attr(v_self.get(), "modal_ids")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["モーダル ".to_string(), py_str_of(py_get_attr(v_modal.get(), "id")), " が重なっています。".to_string()].concat()), py_get_attr(v_modal.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(py_get_attr(v_self.get(), "modal_ids"), py_get_attr(v_modal.get(), "id"));
		if py_truthy(&{ let tmp2 = py_unary_op("not", py_strip(py_get_attr(v_modal.get(), "title"), py_nil(), 0)); if py_truthy(&tmp2) { tmp2 } else { py_bool(py_compare(py_len(py_get_attr(v_modal.get(), "title")), py_int(45)) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("モーダルの title は1〜45文字にしてください。"), py_get_attr(v_modal.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_bool({ let tmp3 = py_int(1); let tmp4 = py_len(py_get_attr(v_modal.get(), "fields")); let tmp5 = py_int(5); py_compare(tmp3.clone(), tmp4.clone()) <= 0 && py_compare(tmp4.clone(), tmp5.clone()) <= 0 }))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("モーダルの field は1〜5件にしてください。"), py_get_attr(v_modal.get(), "line")], &py_kw_dict(vec![])));
		}
		v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
		for tmp6 in py_iter(&py_get_attr(v_modal.get(), "fields")) {
			v_field_decl.set(tmp6);
			if py_truthy(&{ let tmp7 = py_bool(py_in(py_get_attr(v_field_decl.get(), "name"), v_seen.get())); if py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_bool(py_in(py_get_attr(v_field_decl.get(), "name"), py_index(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()), py_str("modal")))); if py_truthy(&tmp8) { tmp8 } else { py_bool(py_in(py_string([py_str_of(py_get_attr(v_field_decl.get(), "name")), "_values".to_string()].concat()), v_seen.get())) } } } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["フィールド ".to_string(), py_str_of(py_get_attr(v_field_decl.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_field_decl.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen.get(), py_get_attr(v_field_decl.get(), "name"));
			let _ = py_add(v_seen.get(), py_string([py_str_of(py_get_attr(v_field_decl.get(), "name")), "_values".to_string()].concat()));
			let _ = py_call(py_get_attr(v_self.get(), "_check_modal_field"), &[v_field_decl.get()], &py_kw_dict(vec![]));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_modal_field(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_field_decl = PyCell::new(py_pos(pos, kw, 0, "field_decl", py_missing()));
	let v_channel_type = PyCell::new(py_nil());
	let v_defaults = PyCell::new(py_nil());
	let v_ext = PyCell::new(py_nil());
	let v_line = PyCell::new(py_nil());
	let v_max_values = PyCell::new(py_nil());
	let v_min_values = PyCell::new(py_nil());
	let v_scope = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_line.set(py_get_attr(v_field_decl.get(), "line"));
	if py_truthy(&{ let tmp1 = py_unary_op("not", py_strip(py_get_attr(v_field_decl.get(), "label"), py_nil(), 0)); if py_truthy(&tmp1) { tmp1 } else { py_bool(py_compare(py_len(py_get_attr(v_field_decl.get(), "label")), py_int(45)) > 0) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("フィールドの label は1〜45文字にしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_field_decl.get(), "description")), py_int(100)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("フィールドの description は100文字以内にしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_in(py_get_attr(v_field_decl.get(), "kind"), G_CHECKER_MODAL_FIELD_KINDS.with(|c| c.borrow().clone())))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("フィールドの type は text、select、user_select、role_select、channel_select、mentionable_select、file_upload のどれかです。"), v_line.get()], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[py_get_attr(v_field_decl.get(), "label"), v_line.get()], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[py_get_attr(v_field_decl.get(), "description"), v_line.get()], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[py_get_attr(v_field_decl.get(), "placeholder"), v_line.get()], &py_kw_dict(vec![]));
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_field_decl.get(), "placeholder")), py_int(100)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("placeholder は100文字以内にしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_field_decl.get(), "default_expr"), py_nil()))) {
		v_scope.set(py_dict_of(vec![py_str("bot"), py_str("bot"), py_str("guild"), py_str("guild"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("message"), py_str("message"), py_str("interaction"), py_str("interaction")]));
		let _ = py_call(py_get_attr(v_self.get(), "_inject_store_scope"), &[v_scope.get()], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_field_decl.get(), "default_expr"), v_scope.get(), py_str("function")], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.get(), "kind"), py_str("text")))) {
		if py_truthy(&py_bool(!py_in(py_get_attr(v_field_decl.get(), "style"), py_set_of(vec![py_str("short"), py_str("paragraph")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("フィールドの style は short か paragraph です。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp2 = py_get_attr(v_field_decl.get(), "options"); if py_truthy(&tmp2) { tmp2 } else { py_get_attr(v_field_decl.get(), "channel_types") } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("テキスト入力に option / channel_types は書けません。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp3 = py_bool(!py_is(py_get_attr(v_field_decl.get(), "min_values"), py_nil())); if py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(!py_is(py_get_attr(v_field_decl.get(), "max_values"), py_nil())); if py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_bool(!py_is(py_get_attr(v_field_decl.get(), "max_size"), py_nil())); if py_truthy(&tmp5) { tmp5 } else { py_get_attr(v_field_decl.get(), "extensions") } } } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("テキスト入力に min_values / max_values / max_size / extensions は書けません。"), v_line.get()], &py_kw_dict(vec![])));
		}
		for tmp6 in py_iter(&py_tuple_of(vec![py_get_attr(v_field_decl.get(), "min_length"), py_get_attr(v_field_decl.get(), "max_length")])) {
			v_value.set(tmp6);
			if py_truthy(&{ let tmp7 = py_bool(!py_is(v_value.get(), py_nil())); if !py_truthy(&tmp7) { tmp7 } else { py_unary_op("not", py_bool({ let tmp8 = py_int(0); let tmp9 = v_value.get(); let tmp10 = py_int(4000); py_compare(tmp8.clone(), tmp9.clone()) <= 0 && py_compare(tmp9.clone(), tmp10.clone()) <= 0 })) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_length と max_length は0〜4000です。"), v_line.get()], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&{ let tmp11 = py_bool(!py_is(py_get_attr(v_field_decl.get(), "min_length"), py_nil())); if !py_truthy(&tmp11) { tmp11 } else { { let tmp12 = py_bool(!py_is(py_get_attr(v_field_decl.get(), "max_length"), py_nil())); if !py_truthy(&tmp12) { tmp12 } else { py_bool(py_compare(py_get_attr(v_field_decl.get(), "min_length"), py_get_attr(v_field_decl.get(), "max_length")) > 0) } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_length が max_length より大きくなっています。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp13 = py_bool(!py_is(py_get_attr(v_field_decl.get(), "max_length"), py_nil())); if !py_truthy(&tmp13) { tmp13 } else { py_bool(py_compare(py_len(py_get_attr(v_field_decl.get(), "default")), py_get_attr(v_field_decl.get(), "max_length")) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default が max_length を超えています。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_field_decl.get(), "default")), py_int(4000)) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default は4000文字以内にしてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		return py_nil();
	}
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_field_decl.get(), "style"), py_str("short")))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("style はテキスト入力だけに書けます。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp14 = py_bool(!py_is(py_get_attr(v_field_decl.get(), "min_length"), py_nil())); if py_truthy(&tmp14) { tmp14 } else { py_bool(!py_is(py_get_attr(v_field_decl.get(), "max_length"), py_nil())) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_length / max_length はテキスト入力だけに書けます。"), v_line.get()], &py_kw_dict(vec![])));
	}
	v_min_values.set(py_get_attr(v_field_decl.get(), "min_values"));
	v_max_values.set(py_get_attr(v_field_decl.get(), "max_values"));
	if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.get(), "kind"), py_str("file_upload")))) {
		if py_truthy(&py_get_attr(v_field_decl.get(), "placeholder")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("file_upload に placeholder は書けません。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp15 = py_get_attr(v_field_decl.get(), "options"); if py_truthy(&tmp15) { tmp15 } else { py_get_attr(v_field_decl.get(), "channel_types") } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("file_upload に option / channel_types は書けません。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp16 = py_get_attr(v_field_decl.get(), "default"); if py_truthy(&tmp16) { tmp16 } else { py_bool(!py_is(py_get_attr(v_field_decl.get(), "default_expr"), py_nil())) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("file_upload に default は書けません。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_is(v_min_values.get(), py_nil()))) {
			v_min_values.set({ if py_truthy(&py_get_attr(v_field_decl.get(), "required")) { py_int(1) } else { py_int(0) } });
		}
		if py_truthy(&py_bool(py_is(v_max_values.get(), py_nil()))) {
			v_max_values.set(py_int(1));
		}
		if py_truthy(&{ let tmp20 = py_unary_op("not", py_bool({ let tmp17 = py_int(0); let tmp18 = v_min_values.get(); let tmp19 = py_int(10); py_compare(tmp17.clone(), tmp18.clone()) <= 0 && py_compare(tmp18.clone(), tmp19.clone()) <= 0 })); if py_truthy(&tmp20) { tmp20 } else { py_unary_op("not", py_bool({ let tmp21 = py_int(1); let tmp22 = v_max_values.get(); let tmp23 = py_int(10); py_compare(tmp21.clone(), tmp22.clone()) <= 0 && py_compare(tmp22.clone(), tmp23.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("file_upload の min_values は0〜10、max_values は1〜10です。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_compare(v_min_values.get(), v_max_values.get()) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_values が max_values より大きくなっています。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp24 = py_get_attr(v_field_decl.get(), "required"); if !py_truthy(&tmp24) { tmp24 } else { py_bool(py_compare(v_min_values.get(), py_int(1)) < 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("required の file_upload は min_values を1以上にしてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp25 = py_bool(!py_is(py_get_attr(v_field_decl.get(), "max_size"), py_nil())); if !py_truthy(&tmp25) { tmp25 } else { py_unary_op("not", py_bool({ let tmp26 = py_int(1); let tmp27 = py_get_attr(v_field_decl.get(), "max_size"); let tmp28 = G_CHECKER_MODAL_FILE_MAX_SIZE.with(|c| c.borrow().clone()); py_compare(tmp26.clone(), tmp27.clone()) <= 0 && py_compare(tmp27.clone(), tmp28.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("file_upload の max_size は1〜25000000バイトにしてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		for tmp29 in py_iter(&py_get_attr(v_field_decl.get(), "extensions")) {
			v_ext.set(tmp29);
			if py_truthy(&py_unary_op("not", py_call(py_module_attr("re", "fullmatch"), &[py_str("[A-Za-z0-9]{1,16}"), v_ext.get()], &py_kw_dict(vec![])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["拡張子 ".to_string(), py_str_of(v_ext.get()), " の書き方が正しくありません。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
			}
		}
		let _ = py_set_attr(v_field_decl.get(), "min_values", v_min_values.get());
		let _ = py_set_attr(v_field_decl.get(), "max_values", v_max_values.get());
		return py_nil();
	}
	if py_truthy(&{ let tmp30 = py_bool(!py_is(py_get_attr(v_field_decl.get(), "max_size"), py_nil())); if py_truthy(&tmp30) { tmp30 } else { py_get_attr(v_field_decl.get(), "extensions") } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("max_size / extensions は file_upload だけに書けます。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_is(v_min_values.get(), py_nil()))) {
		v_min_values.set({ if py_truthy(&py_get_attr(v_field_decl.get(), "required")) { py_int(1) } else { py_int(0) } });
	}
	if py_truthy(&py_bool(py_is(v_max_values.get(), py_nil()))) {
		v_max_values.set(py_int(1));
	}
	if py_truthy(&{ let tmp34 = py_unary_op("not", py_bool({ let tmp31 = py_int(0); let tmp32 = v_min_values.get(); let tmp33 = py_int(25); py_compare(tmp31.clone(), tmp32.clone()) <= 0 && py_compare(tmp32.clone(), tmp33.clone()) <= 0 })); if py_truthy(&tmp34) { tmp34 } else { py_unary_op("not", py_bool({ let tmp35 = py_int(1); let tmp36 = v_max_values.get(); let tmp37 = py_int(25); py_compare(tmp35.clone(), tmp36.clone()) <= 0 && py_compare(tmp36.clone(), tmp37.clone()) <= 0 })) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_values は0〜25、max_values は1〜25です。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(v_min_values.get(), v_max_values.get()) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_values が max_values より大きくなっています。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp38 = py_get_attr(v_field_decl.get(), "required"); if !py_truthy(&tmp38) { tmp38 } else { py_bool(py_compare(v_min_values.get(), py_int(1)) < 0) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("required の選択メニューは min_values を1以上にしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	let _ = py_set_attr(v_field_decl.get(), "min_values", v_min_values.get());
	let _ = py_set_attr(v_field_decl.get(), "max_values", v_max_values.get());
	if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.get(), "kind"), py_str("select")))) {
		if py_truthy(&py_get_attr(v_field_decl.get(), "channel_types")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("channel_types は channel_select だけに書けます。"), v_line.get()], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_select_options"), &[py_get_attr(v_field_decl.get(), "options"), v_line.get(), py_dict_of(vec![]), py_str("function"), py_builtin("frozenset", &[], &py_kw_dict(vec![])), py_bool(false)], &py_kw_dict(vec![py_str("persistent"), py_bool(false)]));
		if py_truthy(&py_bool(py_compare(v_max_values.get(), py_len(py_get_attr(v_field_decl.get(), "options"))) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("max_values は option の件数以下にしてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		v_defaults.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_o = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_field_decl.get(), "options")) {
	v_o.set(tmp2);
	if !py_truthy(&py_get_attr(v_o.get(), "default")) { continue; }
	tmp1_out.push(v_o.get());
}
py_list_of(tmp1_out)
});
		if py_truthy(&py_bool(py_compare(py_len(v_defaults.get()), v_max_values.get()) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default の option が max_values を超えています。"), v_line.get()], &py_kw_dict(vec![])));
		}
	} else {
		if py_truthy(&py_get_attr(v_field_decl.get(), "options")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("対象を選ぶ選択メニューに option は書けません。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.get(), "kind"), py_str("channel_select")))) {
			for tmp39 in py_iter(&py_get_attr(v_field_decl.get(), "channel_types")) {
				v_channel_type.set(tmp39);
				if py_truthy(&py_bool(!py_in(v_channel_type.get(), G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_bin_op("+", py_bin_op("+", py_string(["知らないチャンネルの種類 ".to_string(), py_str_of(v_channel_type.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_channel_type.get(), G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("使えるのは ")), py_join(py_str("、"), py_builtin("sorted", &[G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())], &py_kw_dict(vec![])))), py_str(" です。")), v_line.get()], &py_kw_dict(vec![])));
				}
			}
		} else {
			if py_truthy(&py_get_attr(v_field_decl.get(), "channel_types")) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("channel_types は channel_select だけに書けます。"), v_line.get()], &py_kw_dict(vec![])));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_component_handlers(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_seen_handlers = PyCell::new(py_pos(pos, kw, 0, "seen_handlers", py_missing()));
	let v_component_id = PyCell::new(py_nil());
	let v_entries = PyCell::new(py_nil());
	let v_event = PyCell::new(py_nil());
	let v_kind = PyCell::new(py_nil());
	let v_known = PyCell::new(py_nil());
	let v_line = PyCell::new(py_nil());
	let v_needs_handler = PyCell::new(py_nil());
	let v_target_id = PyCell::new(py_nil());
	for tmp1 in py_iter(&py_items(py_get_attr(v_self.get(), "component_ids"))) {
		let tmp2 = py_unpack(tmp1, 2);
		v_kind.set(tmp2[0].clone());
		v_entries.set(tmp2[1].clone());
		for tmp3 in py_iter(&v_entries.get()) {
			let tmp4 = py_unpack(tmp3, 3);
			v_component_id.set(tmp4[0].clone());
			v_line.set(tmp4[1].clone());
			v_needs_handler.set(tmp4[2].clone());
			if py_truthy(&{ let tmp5 = v_needs_handler.get(); if !py_truthy(&tmp5) { tmp5 } else { py_bool(!py_in(py_tuple_of(vec![v_kind.get(), v_component_id.get()]), v_seen_handlers.get())) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_kind.get()), " ".to_string(), py_str_of(v_component_id.get()), " に対応する on ".to_string(), py_str_of(v_kind.get()), " ".to_string(), py_str_of(v_component_id.get()), " が必要です。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
			}
		}
	}
	for tmp6 in py_iter(&v_seen_handlers.get()) {
		let tmp7 = py_unpack(tmp6, 2);
		v_event.set(tmp7[0].clone());
		v_target_id.set(tmp7[1].clone());
		if py_truthy(&py_bool(py_in(v_event.get(), py_set_of(vec![py_str("button"), py_str("select")])))) {
			v_known.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_entry = PyCell::new(py_nil());
for tmp2 in py_iter(&py_index(py_get_attr(v_self.get(), "component_ids"), v_event.get())) {
	v_entry.set(tmp2);
	tmp1_out.push(py_index(v_entry.get(), py_int(0)));
}
py_set_of(tmp1_out)
});
			if py_truthy(&py_bool(!py_in(v_target_id.get(), v_known.get()))) {
				let _ = py_append(py_get_attr(v_self.get(), "warnings"), py_string(["on ".to_string(), py_str_of(v_event.get()), " ".to_string(), py_str_of(v_target_id.get()), " に対応する部品がこのファイルにありません。".to_string()].concat()));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_bot_settings(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_bot = PyCell::new(py_pos(pos, kw, 0, "bot", py_missing()));
	let v_entry = PyCell::new(py_nil());
	let v_guild_id = PyCell::new(py_nil());
	let v_host = PyCell::new(py_nil());
	let v_lowered = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_owner_id = PyCell::new(py_nil());
	let v_parsed_local = PyCell::new(py_nil());
	let v_problem = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	let v_seen_env = PyCell::new(py_nil());
	let v_seen_external = PyCell::new(py_nil());
	let v_seen_hosts = PyCell::new(py_nil());
	let v_seen_local = PyCell::new(py_nil());
	let v_seen_override = PyCell::new(py_nil());
	let v_seen_owners = PyCell::new(py_nil());
	let v_shard_id = PyCell::new(py_nil());
	if py_truthy(&py_bool(!py_is(py_get_attr(v_bot.get(), "prefix"), py_nil()))) {
		let _ = py_call(py_get_attr(v_self.get(), "_check_prefix_text"), &[py_get_attr(v_bot.get(), "prefix"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(!py_in(py_get_attr(v_bot.get(), "sync_mode"), py_set_of(vec![py_str("global"), py_str("guilds"), py_str("manual")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("command_sync は global、guilds、manual のどれかです。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp1 in py_iter(&py_get_attr(v_bot.get(), "sync_guild_ids")) {
		v_guild_id.set(tmp1);
		if py_truthy(&py_unary_op("not", fn_commands_is_guild_id(py_nil(), &[v_guild_id.get()], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("command_sync guilds にはサーバーID（17〜20桁の数字）を書いてください。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_guild_id.get(), v_seen.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("command_sync guilds のサーバーIDが重なっています。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen.get(), v_guild_id.get());
	}
	if py_truthy(&py_get_attr(v_bot.get(), "presence_status")) {
		let _ = py_call(py_get_attr(v_self.get(), "_check_presence_values"), &[py_get_attr(v_bot.get(), "presence_status"), py_get_attr(v_bot.get(), "presence_activity"), py_get_attr(v_bot.get(), "presence_text"), py_get_attr(v_bot.get(), "presence_url"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![]));
	}
	if py_truthy(&{ let tmp2 = py_get_attr(v_bot.get(), "voice_recording"); if !py_truthy(&tmp2) { tmp2 } else { py_bool(!py_in(py_str("guild_voice_states"), py_get_attr(v_bot.get(), "intents"))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("voice_recording enabled には intents に guild_voice_states が必要です。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp3 = py_bool(py_eq(py_get_attr(v_bot.get(), "sync_mode"), py_str("guilds"))); if !py_truthy(&tmp3) { tmp3 } else { py_unary_op("not", py_get_attr(v_bot.get(), "sync_guild_ids")) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("command_sync guilds にはサーバーIDが必要です。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_is(py_call(py_func_closure("load_timezone", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_load_timezone(&py_str_of(pos[0].clone())) })), &[py_get_attr(v_bot.get(), "timezone_name")], &py_kw_dict(vec![])), py_nil()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らない timezone ".to_string(), py_str_of(py_get_attr(v_bot.get(), "timezone_name")), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_bot.get(), "timezone_name"), fn_checker__available_timezones(py_nil(), &[], &py_kw_dict(vec![]))], &py_kw_dict(vec![]))), py_str("例: timezone \"Asia/Tokyo\"")), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_in(py_get_attr(v_bot.get(), "shard_mode"), py_set_of(vec![py_str(""), py_str("auto"), py_str("manual")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sharding は auto、manual、off のどれかです。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp4 = py_bool(py_eq(py_get_attr(v_bot.get(), "shard_mode"), py_str("manual"))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_is(py_get_attr(v_bot.get(), "shard_count"), py_nil())) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sharding manual には count が必要です（例: sharding manual count 4）。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp5 = py_bool(!py_is(py_get_attr(v_bot.get(), "shard_count"), py_nil())); if !py_truthy(&tmp5) { tmp5 } else { py_unary_op("not", py_bool({ let tmp6 = py_int(1); let tmp7 = py_get_attr(v_bot.get(), "shard_count"); let tmp8 = py_int(1024); py_compare(tmp6.clone(), tmp7.clone()) <= 0 && py_compare(tmp7.clone(), tmp8.clone()) <= 0 })) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sharding count は1〜1024にしてください。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_eq(py_len(py_builtin("set", &[py_get_attr(v_bot.get(), "shard_ids")], &py_kw_dict(vec![]))), py_len(py_get_attr(v_bot.get(), "shard_ids"))))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sharding ids が重なっています。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	for tmp9 in py_iter(&py_get_attr(v_bot.get(), "shard_ids")) {
		v_shard_id.set(tmp9);
		if py_truthy(&{ let tmp10 = py_bool(py_compare(v_shard_id.get(), py_int(0)) < 0); if py_truthy(&tmp10) { tmp10 } else { { let tmp11 = py_bool(!py_is(py_get_attr(v_bot.get(), "shard_count"), py_nil())); if !py_truthy(&tmp11) { tmp11 } else { py_bool(py_compare(v_shard_id.get(), py_get_attr(v_bot.get(), "shard_count")) >= 0) } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sharding ids は0以上、count 未満にしてください。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&{ let tmp12 = py_get_attr(v_bot.get(), "shard_ids"); if !py_truthy(&tmp12) { tmp12 } else { py_unary_op("not", py_get_attr(v_bot.get(), "shard_mode")) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sharding ids は sharding auto / manual と一緒に書いてください。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_is(py_call(py_func_closure("normalize_level", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_normalize_level(&py_str_of(pos[0].clone())) })), &[py_get_attr(v_bot.get(), "log_level")], &py_kw_dict(vec![])), py_nil()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("logging level は debug、info、warn、error のどれかです。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_in(py_get_attr(v_bot.get(), "log_format"), py_log_formats()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("logging format は text か json です。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_bot.get(), "http_allow_hosts")), py_int(50)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http allow は50件までです。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen_hosts.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp13 in py_iter(&py_get_attr(v_bot.get(), "http_allow_hosts")) {
		v_host.set(tmp13);
		if py_truthy(&py_unary_op("not", py_call(py_func_closure("valid_allow_host", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_valid_allow_host(&py_str_of(pos[0].clone())) })), &[v_host.get()], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["http allow のホスト ".to_string(), py_str_of(v_host.get()), " が正しくありません（例: allow \"api.example.com\"、サブドメインは \"*.example.com\"）。".to_string()].concat()), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		v_lowered.set(py_lower(v_host.get()));
		if py_truthy(&py_bool(py_in(v_lowered.get(), v_seen_hosts.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["http allow ".to_string(), py_str_of(v_host.get()), " が重なっています。".to_string()].concat()), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_hosts.get(), v_lowered.get());
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_bot.get(), "http_allow_local")), py_int(50)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http allow_local は50件までです。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen_local.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp14 in py_iter(&py_get_attr(v_bot.get(), "http_allow_local")) {
		v_entry.set(tmp14);
		v_parsed_local.set(py_call(py_func_closure("parse_allow_local", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_parse_allow_local(&py_str_of(pos[0].clone())) })), &[v_entry.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_is(v_parsed_local.get(), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["http allow_local の指定 ".to_string(), py_str_of(v_entry.get()), " が正しくありません。ループバックのホスト:ポートを書いてください（例: allow_local \"127.0.0.1:11434\"）。ワイルドカードやプライベートLAN・メタデータ宛先は書けません。".to_string()].concat()), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_parsed_local.get(), v_seen_local.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["http allow_local ".to_string(), py_str_of(v_entry.get()), " が重なっています。".to_string()].concat()), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_local.get(), v_parsed_local.get());
	}
	if py_truthy(&py_unary_op("not", py_bool({ let tmp15 = py_float(0.1); let tmp16 = py_get_attr(v_bot.get(), "http_timeout"); let tmp17 = py_int(30); py_compare(tmp15.clone(), tmp16.clone()) <= 0 && py_compare(tmp16.clone(), tmp17.clone()) <= 0 }))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http timeout は0.1〜30秒にしてください。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_unary_op("not", py_bool({ let tmp18 = py_int(1024); let tmp19 = py_get_attr(v_bot.get(), "http_max_bytes"); let tmp20 = py_int(1048576); py_compare(tmp18.clone(), tmp19.clone()) <= 0 && py_compare(tmp19.clone(), tmp20.clone()) <= 0 }))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http max_bytes は1024〜1048576にしてください。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_in(py_get_attr(v_bot.get(), "reminder_restart"), py_set_of(vec![py_str("fire"), py_str("skip")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reminder_restart は fire か skip です。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_bot.get(), "env_allow")), py_int(50)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("env allow は50件までです。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen_env.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp21 in py_iter(&py_get_attr(v_bot.get(), "env_allow")) {
		v_name.set(tmp21);
		v_problem.set(fn_env_config_env_name_problem(py_nil(), &[v_name.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_is(v_problem.get(), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[v_problem.get(), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_name.get(), v_seen_env.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["env allow ".to_string(), py_str_of(v_name.get()), " が重なっています。".to_string()].concat()), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_env.get(), v_name.get());
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_bot.get(), "env_override")), py_int(50)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("env override は50件までです。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen_override.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp22 in py_iter(&py_get_attr(v_bot.get(), "env_override")) {
		v_name.set(tmp22);
		v_problem.set(fn_env_config_env_name_problem(py_nil(), &[v_name.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_is(v_problem.get(), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[v_problem.get(), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_name.get(), v_seen_override.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["env override ".to_string(), py_str_of(v_name.get()), " が重なっています。".to_string()].concat()), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_override.get(), v_name.get());
		if py_truthy(&py_bool(!py_in(v_name.get(), v_seen_env.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["env override ".to_string(), py_str_of(v_name.get()), " は env allow にも書いてください（例: env { allow \"".to_string(), py_str_of(v_name.get()), "\" override \"".to_string(), py_str_of(v_name.get()), "\" }）。上書きできるのは、読むことを許可した非秘密の設定だけです。".to_string()].concat()), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&{ let tmp23 = py_get_attr(v_bot.get(), "owner_env"); if !py_truthy(&tmp23) { tmp23 } else { py_bool(py_in(py_get_attr(v_bot.get(), "owner_env"), v_seen_override.get())) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("owner_env の環境変数は env override できません。Botオーナーの判定は上書きの影響を受けないため、紛らわしい宣言は弾きます。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen_owners.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp24 in py_iter(&py_get_attr(v_bot.get(), "owner_ids")) {
		v_owner_id.set(tmp24);
		if py_truthy(&py_unary_op("not", fn_commands_is_guild_id(py_nil(), &[v_owner_id.get()], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("owner_id にはユーザーID（17〜20桁の数字）を書いてください。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_owner_id.get(), v_seen_owners.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("owner_id が重なっています。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_owners.get(), v_owner_id.get());
	}
	if py_truthy(&py_get_attr(v_bot.get(), "owner_env")) {
		v_problem.set(fn_env_config_env_name_problem(py_nil(), &[py_get_attr(v_bot.get(), "owner_env")], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_is(v_problem.get(), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[v_problem.get(), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_unary_op("not", py_bool({ let tmp25 = py_int(1); let tmp26 = py_get_attr(v_bot.get(), "speech_max_chars"); let tmp27 = py_int(2000); py_compare(tmp25.clone(), tmp26.clone()) <= 0 && py_compare(tmp26.clone(), tmp27.clone()) <= 0 }))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("speech max_chars は1〜2000にしてください（既定は200。環境変数 SABA_TTS_MAX_CHARS でも上書きできます）。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_in(py_get_attr(v_bot.get(), "speech_on_exceed"), py_set_of(vec![py_str("error"), py_str("truncate"), py_str("split")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("speech on_exceed は error、truncate、split のどれかです。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_bot.get(), "external_commands")), py_int(20)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("external_commands allow は20件までです。"), py_get_attr(v_bot.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen_external.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp28 in py_iter(&py_get_attr(v_bot.get(), "external_commands")) {
		v_entry.set(tmp28);
		if py_truthy(&py_unary_op("not", py_call(py_module_attr("re", "fullmatch"), &[py_str("[a-z][a-z0-9_-]{0,31}"), py_get_attr(v_entry.get(), "name")], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("external_commands の名前は小文字の英数字、-、_ の1〜32文字にしてください。"), py_get_attr(v_entry.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_entry.get(), "name"), v_seen_external.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["external_commands ".to_string(), py_str_of(py_get_attr(v_entry.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_entry.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_external.get(), py_get_attr(v_entry.get(), "name"));
		if py_truthy(&{ let tmp29 = py_unary_op("not", py_strip(py_get_attr(v_entry.get(), "command"), py_nil(), 0)); if py_truthy(&tmp29) { tmp29 } else { { let tmp30 = py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_ch = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_entry.get(), "command")) {
	v_ch.set(tmp2);
	tmp1_out.push(py_str_pred(v_ch.get(), 3));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![])); if py_truthy(&tmp30) { tmp30 } else { py_bool(py_in(py_str("\u{0}"), py_get_attr(v_entry.get(), "command"))) } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("external_commands command には実行ファイルの場所を1つだけ書いてください（シェルは使いません。引数は run_external のリストで渡します）。"), py_get_attr(v_entry.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_bool({ let tmp31 = py_float(0.1); let tmp32 = py_get_attr(v_entry.get(), "timeout_seconds"); let tmp33 = py_int(60); py_compare(tmp31.clone(), tmp32.clone()) <= 0 && py_compare(tmp32.clone(), tmp33.clone()) <= 0 }))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("external_commands timeout は0.1〜60秒にしてください。"), py_get_attr(v_entry.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_bool({ let tmp34 = py_int(1024); let tmp35 = py_get_attr(v_entry.get(), "max_output_bytes"); let tmp36 = py_int(1048576); py_compare(tmp34.clone(), tmp35.clone()) <= 0 && py_compare(tmp35.clone(), tmp36.clone()) <= 0 }))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("external_commands max_output_bytes は1024〜1048576にしてください。"), py_get_attr(v_entry.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_bool({ let tmp37 = py_int(0); let tmp38 = py_get_attr(v_entry.get(), "max_input_bytes"); let tmp39 = py_int(1048576); py_compare(tmp37.clone(), tmp38.clone()) <= 0 && py_compare(tmp38.clone(), tmp39.clone()) <= 0 }))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("external_commands max_input_bytes は0〜1048576にしてください。"), py_get_attr(v_entry.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_presence_values(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_status = PyCell::new(py_pos(pos, kw, 0, "status", py_missing()));
	let v_activity = PyCell::new(py_pos(pos, kw, 1, "activity", py_missing()));
	let v_text = PyCell::new(py_pos(pos, kw, 2, "text", py_missing()));
	let v_url = PyCell::new(py_pos(pos, kw, 3, "url", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 4, "line", py_missing()));
	if py_truthy(&py_bool(!py_in(v_status.get(), G_COMMANDS_PRESENCE_STATUSES.with(|c| c.borrow().clone())))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("プレゼンスの状態は online、idle、dnd、invisible、offline のどれかです。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp1 = v_activity.get(); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(v_activity.get(), G_COMMANDS_ACTIVITY_TYPES.with(|c| c.borrow().clone()))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("アクティビティは playing、streaming、listening、watching、competing、custom、none のどれかです。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp2 = v_activity.get(); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_bool(!py_eq(v_activity.get(), py_str("none"))); if !py_truthy(&tmp3) { tmp3 } else { py_unary_op("not", py_strip(v_text.get(), py_nil(), 0)) } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("アクティビティの文章が空です。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(py_len(v_text.get()), py_int(128)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("アクティビティの文章は128文字以内にしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_eq(v_activity.get(), py_str("streaming")))) {
		if py_truthy(&py_unary_op("not", py_starts_with(v_url.get(), py_str("https://")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("streaming には https の url が必要です（例: url \"https://twitch.tv/example\"）。"), v_line.get()], &py_kw_dict(vec![])));
		}
	} else {
		if py_truthy(&v_url.get()) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("url は streaming のときだけ書けます。"), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[v_text.get(), v_line.get()], &py_kw_dict(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_prefix_text(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_prefix = PyCell::new(py_pos(pos, kw, 0, "prefix", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	if py_truthy(&{ let tmp1 = py_unary_op("not", v_prefix.get()); if py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_compare(py_len(v_prefix.get()), py_int(5)) > 0); if py_truthy(&tmp2) { tmp2 } else { py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_ch = PyCell::new(py_nil());
for tmp2 in py_iter(&v_prefix.get()) {
	v_ch.set(tmp2);
	tmp1_out.push(py_str_pred(v_ch.get(), 3));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![])) } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix は空白を含まない1〜5文字にしてください（例: prefix \"!\"）。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp3 = py_starts_with(v_prefix.get(), py_str("/")); if py_truthy(&tmp3) { tmp3 } else { py_starts_with(v_prefix.get(), py_str("<@")) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix に / やメンションは使えません。"), v_line.get()], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[v_prefix.get(), v_line.get()], &py_kw_dict(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_all_commands(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_alias = PyCell::new(py_nil());
	let v_command = PyCell::new(py_nil());
	let v_group = PyCell::new(py_nil());
	let v_kind = PyCell::new(py_nil());
	let v_program = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	let v_seen_prefix = PyCell::new(py_nil());
	let v_seen_top = PyCell::new(py_nil());
	v_program.set(py_get_attr(v_self.get(), "program"));
	v_seen_top.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp1 in py_iter(&py_get_attr(v_program.get(), "commands")) {
		v_command.set(tmp1);
		let _ = py_call(py_get_attr(v_self.get(), "_check_command_name"), &[py_get_attr(v_command.get(), "name"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(py_in(py_get_attr(v_command.get(), "name"), v_seen_top.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["コマンド ".to_string(), py_str_of(py_get_attr(v_command.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_top.get(), py_get_attr(v_command.get(), "name"));
		let _ = py_call(py_get_attr(v_self.get(), "_check_command"), &[v_command.get()], &py_kw_dict(vec![]));
	}
	for tmp2 in py_iter(&py_get_attr(v_program.get(), "command_groups")) {
		v_group.set(tmp2);
		let _ = py_call(py_get_attr(v_self.get(), "_check_command_name"), &[py_get_attr(v_group.get(), "name"), py_get_attr(v_group.get(), "line")], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(py_in(py_get_attr(v_group.get(), "name"), v_seen_top.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["コマンド ".to_string(), py_str_of(py_get_attr(v_group.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_group.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_top.get(), py_get_attr(v_group.get(), "name"));
		let _ = py_call(py_get_attr(v_self.get(), "_check_group"), &[v_group.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(py_compare(py_len(v_seen_top.get()), py_int(100)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("スラッシュコマンドは100件までです。"), { if py_truthy(&py_get_attr(v_program.get(), "bot")) { py_get_attr(py_get_attr(v_program.get(), "bot"), "line") } else { py_int(1) } }], &py_kw_dict(vec![])));
	}
	for tmp3 in py_iter(&py_tuple_of(vec![py_str("context_user"), py_str("context_message")])) {
		v_kind.set(tmp3);
		v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
		for tmp4 in py_iter(&py_get_attr(v_program.get(), "context_menus")) {
			v_command.set(tmp4);
			if py_truthy(&py_bool(!py_eq(py_get_attr(v_command.get(), "kind"), v_kind.get()))) {
				continue;
			}
			if py_truthy(&py_bool(py_in(py_get_attr(v_command.get(), "name"), v_seen.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["コンテキストメニュー ".to_string(), py_str_of(py_get_attr(v_command.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen.get(), py_get_attr(v_command.get(), "name"));
			let _ = py_call(py_get_attr(v_self.get(), "_check_command"), &[v_command.get()], &py_kw_dict(vec![]));
		}
		if py_truthy(&py_bool(py_compare(py_len(v_seen.get()), py_int(15)) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("コンテキストメニューは種類ごとに15件までです。"), { if py_truthy(&py_get_attr(v_program.get(), "bot")) { py_get_attr(py_get_attr(v_program.get(), "bot"), "line") } else { py_int(1) } }], &py_kw_dict(vec![])));
		}
	}
	v_seen_prefix.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp5 in py_iter(&py_get_attr(v_program.get(), "prefix_commands")) {
		v_command.set(tmp5);
		let _ = py_call(py_get_attr(v_self.get(), "_check_command_name"), &[py_get_attr(v_command.get(), "name"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![]));
		for tmp6 in py_iter(&py_list_of(vec![py_get_attr(v_command.get(), "name"), py_star(py_get_attr(v_command.get(), "aliases"))])) {
			v_alias.set(tmp6);
			let _ = py_call(py_get_attr(v_self.get(), "_check_command_name"), &[v_alias.get(), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![]));
			if py_truthy(&py_bool(py_in(v_alias.get(), v_seen_prefix.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["プレフィックスコマンド ".to_string(), py_str_of(v_alias.get()), " が重なっています。".to_string()].concat()), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen_prefix.get(), v_alias.get());
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_command"), &[v_command.get()], &py_kw_dict(vec![]));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_command_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	if py_truthy(&py_unary_op("not", py_call(py_get_attr(G_CHECKER__COMMAND_NAME.with(|c| c.borrow().clone()), "match"), &[v_name.get()], &py_kw_dict(vec![])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("コマンド名は小文字の英数字、-、_ の1〜32文字にしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_group(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_group = PyCell::new(py_pos(pos, kw, 0, "group", py_missing()));
	let v_children = PyCell::new(py_nil());
	let v_command = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	let v_subgroup = PyCell::new(py_nil());
	if py_truthy(&py_unary_op("not", py_strip(py_get_attr(v_group.get(), "description"), py_nil(), 0))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["command_group ".to_string(), py_str_of(py_get_attr(v_group.get(), "name")), " には description が必要です。".to_string()].concat()), py_get_attr(v_group.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_group.get(), "description")), py_int(100)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("description は100文字以内にしてください。"), py_get_attr(v_group.get(), "line")], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[py_get_attr(v_group.get(), "description"), py_get_attr(v_group.get(), "line")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_declared_permissions"), &[v_group.get()], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_command_settings"), &[v_group.get()], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_localizations"), &[v_group.get()], &py_kw_dict(vec![py_str("name_is_command"), py_bool(true)]));
	v_children.set(py_bin_op("+", py_len(py_get_attr(v_group.get(), "commands")), py_len(py_get_attr(v_group.get(), "groups"))));
	if py_truthy(&py_bool(py_eq(v_children.get(), py_int(0)))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["command_group ".to_string(), py_str_of(py_get_attr(v_group.get(), "name")), " には command が1つ以上必要です。".to_string()].concat()), py_get_attr(v_group.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(v_children.get(), py_int(25)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("command_group の中身は25件までです。"), py_get_attr(v_group.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp1 in py_iter(&py_get_attr(v_group.get(), "commands")) {
		v_command.set(tmp1);
		let _ = py_call(py_get_attr(v_self.get(), "_check_command_name"), &[py_get_attr(v_command.get(), "name"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(py_in(py_get_attr(v_command.get(), "name"), v_seen.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["コマンド ".to_string(), py_str_of(py_get_attr(v_command.get(), "qualified_name")), " が重なっています。".to_string()].concat()), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen.get(), py_get_attr(v_command.get(), "name"));
		let _ = py_call(py_get_attr(v_self.get(), "_check_command"), &[v_command.get()], &py_kw_dict(vec![]));
	}
	for tmp2 in py_iter(&py_get_attr(v_group.get(), "groups")) {
		v_subgroup.set(tmp2);
		let _ = py_call(py_get_attr(v_self.get(), "_check_command_name"), &[py_get_attr(v_subgroup.get(), "name"), py_get_attr(v_subgroup.get(), "line")], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(py_in(py_get_attr(v_subgroup.get(), "name"), v_seen.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["コマンド ".to_string(), py_str_of(py_get_attr(v_subgroup.get(), "qualified_name")), " が重なっています。".to_string()].concat()), py_get_attr(v_subgroup.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen.get(), py_get_attr(v_subgroup.get(), "name"));
		let _ = py_call(py_get_attr(v_self.get(), "_check_group"), &[v_subgroup.get()], &py_kw_dict(vec![]));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_command_settings(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_target = PyCell::new(py_pos(pos, kw, 0, "target", py_missing()));
	let v_bot = PyCell::new(py_nil());
	let v_channel_env = PyCell::new(py_nil());
	let v_channel_id = PyCell::new(py_nil());
	let v_channel_ids = PyCell::new(py_nil());
	let v_context = PyCell::new(py_nil());
	let v_contexts = PyCell::new(py_nil());
	let v_effective_installs = PyCell::new(py_nil());
	let v_guild_id = PyCell::new(py_nil());
	let v_guild_ids = PyCell::new(py_nil());
	let v_install = PyCell::new(py_nil());
	let v_installs = PyCell::new(py_nil());
	let v_line = PyCell::new(py_nil());
	let v_problem = PyCell::new(py_nil());
	let v_seconds = PyCell::new(py_nil());
	let v_seen_channels = PyCell::new(py_nil());
	let v_seen_guilds = PyCell::new(py_nil());
	v_line.set(py_get_attr(v_target.get(), "line"));
	v_contexts.set(py_get_attr(v_target.get(), "contexts"));
	v_installs.set(py_get_attr(v_target.get(), "installs"));
	v_guild_ids.set(py_get_attr(v_target.get(), "guild_ids"));
	if py_truthy(&py_bool(!py_is(v_contexts.get(), py_nil()))) {
		if py_truthy(&{ let tmp1 = py_unary_op("not", v_contexts.get()); if py_truthy(&tmp1) { tmp1 } else { py_bool(!py_eq(py_len(py_builtin("set", &[v_contexts.get()], &py_kw_dict(vec![]))), py_len(v_contexts.get()))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("contexts は重ならないよう1つ以上書いてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		for tmp2 in py_iter(&v_contexts.get()) {
			v_context.set(tmp2);
			if py_truthy(&py_bool(!py_in(v_context.get(), G_COMMANDS_CONTEXT_NAMES.with(|c| c.borrow().clone())))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らない実行文脈 ".to_string(), py_str_of(v_context.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_context.get(), G_COMMANDS_CONTEXT_NAMES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("使えるのは guild、bot_dm、private_channel です。")), v_line.get()], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&{ let tmp3 = py_get_attr(v_target.get(), "guild_only"); if !py_truthy(&tmp3) { tmp3 } else { py_bool(!py_eq(v_contexts.get(), py_list_of(vec![py_str("guild")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("guild_only と contexts が食い違っています。どちらかだけ書いてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(!py_is(v_installs.get(), py_nil()))) {
		if py_truthy(&{ let tmp4 = py_unary_op("not", v_installs.get()); if py_truthy(&tmp4) { tmp4 } else { py_bool(!py_eq(py_len(py_builtin("set", &[v_installs.get()], &py_kw_dict(vec![]))), py_len(v_installs.get()))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("installs は重ならないよう1つ以上書いてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		for tmp5 in py_iter(&v_installs.get()) {
			v_install.set(tmp5);
			if py_truthy(&py_bool(!py_in(v_install.get(), G_COMMANDS_INSTALL_NAMES.with(|c| c.borrow().clone())))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らないインストール種別 ".to_string(), py_str_of(v_install.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_install.get(), G_COMMANDS_INSTALL_NAMES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("使えるのは guild、user です。")), v_line.get()], &py_kw_dict(vec![])));
			}
		}
	}
	v_effective_installs.set({ if py_truthy(&py_bool(!py_is(v_installs.get(), py_nil()))) { v_installs.get() } else { py_list_of(vec![py_str("guild")]) } });
	if py_truthy(&{ let tmp6 = py_bool(!py_is(v_contexts.get(), py_nil())); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(py_in(py_str("private_channel"), v_contexts.get())); if !py_truthy(&tmp7) { tmp7 } else { py_bool(!py_in(py_str("user"), v_effective_installs.get())) } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("private_channel で使うには installs に user が必要です（ユーザーインストール）。"), v_line.get()], &py_kw_dict(vec![])));
	}
	v_seen_guilds.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp8 in py_iter(&v_guild_ids.get()) {
		v_guild_id.set(tmp8);
		if py_truthy(&py_unary_op("not", fn_commands_is_guild_id(py_nil(), &[v_guild_id.get()], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("guilds にはサーバーID（17〜20桁の数字）を書いてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_guild_id.get(), v_seen_guilds.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("guilds のサーバーIDが重なっています。"), v_line.get()], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_guilds.get(), v_guild_id.get());
	}
	if py_truthy(&{ let tmp9 = v_guild_ids.get(); if !py_truthy(&tmp9) { tmp9 } else { py_bool(py_in(py_str("user"), v_effective_installs.get())) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("guilds で指定したサーバー専用コマンドは、ユーザーインストールでは使えません。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp10 = v_guild_ids.get(); if !py_truthy(&tmp10) { tmp10 } else { { let tmp11 = py_bool(!py_is(v_contexts.get(), py_nil())); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_eq(v_contexts.get(), py_list_of(vec![py_str("guild")]))) } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("guilds で指定したコマンドの contexts は guild だけにしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	v_channel_ids.set(py_get_attr(v_target.get(), "channel_ids"));
	if py_truthy(&py_bool(py_compare(py_len(v_channel_ids.get()), py_int(100)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("only_in_channels は100件までです。"), v_line.get()], &py_kw_dict(vec![])));
	}
	v_seen_channels.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp12 in py_iter(&v_channel_ids.get()) {
		v_channel_id.set(tmp12);
		if py_truthy(&py_unary_op("not", fn_commands_is_guild_id(py_nil(), &[v_channel_id.get()], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("only_in_channels にはチャンネルID（17〜20桁の数字）を書いてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_channel_id.get(), v_seen_channels.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("only_in_channels のチャンネルIDが重なっています。"), v_line.get()], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_channels.get(), v_channel_id.get());
	}
	v_channel_env.set(py_get_attr(v_target.get(), "channel_env"));
	if py_truthy(&v_channel_env.get()) {
		v_problem.set(fn_env_config_env_name_problem(py_nil(), &[v_channel_env.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_is(v_problem.get(), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[v_problem.get(), v_line.get()], &py_kw_dict(vec![])));
		}
		v_bot.set(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"));
		if py_truthy(&{ let tmp13 = py_bool(py_is(v_bot.get(), py_nil())); if py_truthy(&tmp13) { tmp13 } else { py_bool(!py_in(v_channel_env.get(), py_get_attr(v_bot.get(), "env_allow"))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["only_in_channel_env の環境変数 ".to_string(), py_str_of(v_channel_env.get()), " はbot 宣言の env allow にありません。bot 宣言へ env { allow \"".to_string(), py_str_of(v_channel_env.get()), "\" } のように許可してください。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	v_seconds.set(py_get_attr(v_target.get(), "cooldown_seconds"));
	if py_truthy(&py_bool(!py_is(v_seconds.get(), py_nil()))) {
		if py_truthy(&py_unary_op("not", py_bool({ let tmp14 = py_int(1); let tmp15 = v_seconds.get(); let tmp16 = py_bin_op("*", py_int(7), py_int(86400)); py_compare(tmp14.clone(), tmp15.clone()) <= 0 && py_compare(tmp15.clone(), tmp16.clone()) <= 0 }))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("cooldown は1秒〜7日にしてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_get_attr(v_target.get(), "cooldown_scope"), G_COMMANDS_COOLDOWN_SCOPES.with(|c| c.borrow().clone())))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("cooldown の per は user、guild、channel、global のどれかです。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_bool({ let tmp17 = py_int(1); let tmp18 = py_get_attr(v_target.get(), "cooldown_rate"); let tmp19 = py_int(100); py_compare(tmp17.clone(), tmp18.clone()) <= 0 && py_compare(tmp18.clone(), tmp19.clone()) <= 0 }))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("cooldown の rate は1〜100にしてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_localizations(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_target = PyCell::new(py_pos(pos, kw, 0, "target", py_missing()));
	let v_name_is_command = PyCell::new(py_kw(kw, "name_is_command", py_bool(false)));
	let v_name_allows_space = PyCell::new(py_kw(kw, "name_allows_space", py_bool(false)));
	let v_line = PyCell::new(py_nil());
	let v_locale = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	v_line.set(py_get_attr(v_target.get(), "line"));
	for tmp1 in py_iter(&py_items(py_get_attr(v_target.get(), "name_localizations"))) {
		let tmp2 = py_unpack(tmp1, 2);
		v_locale.set(tmp2[0].clone());
		v_text.set(tmp2[1].clone());
		if py_truthy(&py_bool(!py_in(v_locale.get(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らないロケール ".to_string(), py_str_of(v_locale.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_locale.get(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("例: ja、en-US、zh-CN")), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp3 = py_unary_op("not", py_strip(v_text.get(), py_nil(), 0)); if py_truthy(&tmp3) { tmp3 } else { py_bool(py_compare(py_len(v_text.get()), py_int(32)) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("name_localization は1〜32文字にしてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp4 = v_name_is_command.get(); if !py_truthy(&tmp4) { tmp4 } else { py_unary_op("not", v_name_allows_space.get()) } }) {
			if py_truthy(&py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_ch = PyCell::new(py_nil());
for tmp2 in py_iter(&v_text.get()) {
	v_ch.set(tmp2);
	tmp1_out.push(py_str_pred(v_ch.get(), 3));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("コマンド名の多言語化に空白は使えません。"), v_line.get()], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(!py_eq(v_text.get(), py_lower(v_text.get())))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("コマンド名の多言語化は小文字にしてください。"), v_line.get()], &py_kw_dict(vec![])));
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[v_text.get(), v_line.get()], &py_kw_dict(vec![]));
	}
	for tmp5 in py_iter(&py_items(py_get_attr(v_target.get(), "description_localizations"))) {
		let tmp6 = py_unpack(tmp5, 2);
		v_locale.set(tmp6[0].clone());
		v_text.set(tmp6[1].clone());
		if py_truthy(&py_bool(!py_in(v_locale.get(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らないロケール ".to_string(), py_str_of(v_locale.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_locale.get(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("例: ja、en-US、zh-CN")), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp7 = py_unary_op("not", py_strip(v_text.get(), py_nil(), 0)); if py_truthy(&tmp7) { tmp7 } else { py_bool(py_compare(py_len(v_text.get()), py_int(100)) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("description_localization は1〜100文字にしてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[v_text.get(), v_line.get()], &py_kw_dict(vec![]));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_command(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
	let v_bot = PyCell::new(py_nil());
	let v_context_kind = PyCell::new(py_nil());
	let v_contexts = PyCell::new(py_nil());
	let v_option = PyCell::new(py_nil());
	let v_prefix = PyCell::new(py_nil());
	let v_reserved_names = PyCell::new(py_nil());
	let v_scope = PyCell::new(py_nil());
	let v_seen_optional = PyCell::new(py_nil());
	let v_seen_options = PyCell::new(py_nil());
	v_bot.set(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"));
	if !py_truthy(&py_bool(!py_is(v_bot.get(), py_nil()))) {
		py_throw(py_exc("AssertionError", vec![py_str("")]));
	}
	if py_truthy(&py_bool(py_in(py_get_attr(v_command.get(), "kind"), py_set_of(vec![py_str("context_user"), py_str("context_message")])))) {
		if py_truthy(&{ let tmp1 = py_unary_op("not", py_strip(py_get_attr(v_command.get(), "name"), py_nil(), 0)); if py_truthy(&tmp1) { tmp1 } else { py_bool(py_compare(py_len(py_get_attr(v_command.get(), "name")), py_int(32)) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("context_menu の名前は1〜32文字にしてください。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp2 = py_get_attr(v_command.get(), "description"); if py_truthy(&tmp2) { tmp2 } else { py_get_attr(v_command.get(), "options") } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("context_menu には description と option を書けません。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
		}
	} else {
		if py_truthy(&py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("prefix")))) {
			if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_command.get(), "description")), py_int(100)) > 0)) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("description は100文字以内にしてください。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			v_prefix.set({ let tmp3 = py_get_attr(v_command.get(), "prefix"); if py_truthy(&tmp3) { tmp3 } else { py_get_attr(v_bot.get(), "prefix") } });
			if py_truthy(&py_unary_op("not", v_prefix.get())) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix_command には接頭辞が必要です。bot 宣言に prefix \"!\" を書くか、prefix_command の中に prefix \"!\" を書いてください。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_call(py_get_attr(v_self.get(), "_check_prefix_text"), &[v_prefix.get(), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![]));
			if py_truthy(&py_bool(!py_is(py_get_attr(v_command.get(), "installs"), py_nil()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix_command には installs を書けません（メッセージで受け取るため）。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_get_attr(v_command.get(), "guild_ids")) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix_command には guilds を書けません。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&{ let tmp4 = py_bool(!py_is(py_get_attr(v_command.get(), "contexts"), py_nil())); if !py_truthy(&tmp4) { tmp4 } else { py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_c = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_command.get(), "contexts")) {
	v_c.set(tmp2);
	tmp1_out.push(py_bool(!py_in(v_c.get(), py_set_of(vec![py_str("guild"), py_str("bot_dm")]))));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![])) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix_command の contexts は guild と bot_dm だけです。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(!py_in(py_str("message_content"), py_get_attr(v_bot.get(), "intents")))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix_command には bot 宣言の intents に message_content が必要です。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			v_contexts.set({ let tmp5 = py_get_attr(v_command.get(), "contexts"); if py_truthy(&tmp5) { tmp5 } else { { if py_truthy(&py_get_attr(v_command.get(), "guild_only")) { py_list_of(vec![py_str("guild")]) } else { py_list_of(vec![py_str("guild"), py_str("bot_dm")]) } } } });
			if py_truthy(&{ let tmp6 = py_bool(py_in(py_str("guild"), v_contexts.get())); if !py_truthy(&tmp6) { tmp6 } else { py_bool(!py_in(py_str("guild_messages"), py_get_attr(v_bot.get(), "intents"))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix_command には bot 宣言の intents に guild_messages が必要です。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&{ let tmp7 = py_bool(py_in(py_str("bot_dm"), v_contexts.get())); if !py_truthy(&tmp7) { tmp7 } else { py_bool(!py_in(py_str("direct_messages"), py_get_attr(v_bot.get(), "intents"))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("DMで使う prefix_command には bot 宣言の intents に direct_messages が必要です。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&{ let tmp8 = py_get_attr(v_command.get(), "name_localizations"); if py_truthy(&tmp8) { tmp8 } else { py_get_attr(v_command.get(), "description_localizations") } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix_command には多言語化を書けません（別名 aliases を使ってください）。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
		} else {
			if py_truthy(&py_unary_op("not", py_strip(py_get_attr(v_command.get(), "description"), py_nil(), 0))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["コマンド ".to_string(), py_str_of(py_get_attr(v_command.get(), "qualified_name")), " には description が必要です。".to_string()].concat()), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_command.get(), "description")), py_int(100)) > 0)) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("コマンドの description は100文字以内にしてください。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
			}
		}
	}
	let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[py_get_attr(v_command.get(), "description"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_declared_permissions"), &[v_command.get()], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_command_settings"), &[v_command.get()], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_localizations"), &[v_command.get()], &py_kw_dict(vec![py_str("name_is_command"), py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("slash"))), py_str("name_allows_space"), py_bool(!py_eq(py_get_attr(v_command.get(), "kind"), py_str("slash")))]));
	if py_truthy(&{ let tmp9 = py_get_attr(v_command.get(), "permissions"); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_bool(!py_is(py_get_attr(v_command.get(), "contexts"), py_nil())); if !py_truthy(&tmp10) { tmp10 } else { py_bool(!py_eq(py_get_attr(v_command.get(), "contexts"), py_list_of(vec![py_str("guild")]))) } } } }) {
		let _ = py_append(py_get_attr(v_self.get(), "warnings"), py_string(["コマンド ".to_string(), py_str_of(py_get_attr(v_command.get(), "qualified_name")), " の permission はサーバー内だけの制限です。DMなどでは実行できません。".to_string()].concat()));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_command.get(), "options")), py_int(25)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("オプションは25件までです。"), py_get_attr(v_command.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("prefix")))) {
		v_scope.set(py_builtin("dict", &[py_index(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()), py_str("prefix_command"))], &py_kw_dict(vec![])));
		v_context_kind.set(py_str("prefix_command"));
	} else {
		v_scope.set(py_builtin("dict", &[py_index(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()), py_str("command"))], &py_kw_dict(vec![])));
		v_context_kind.set(py_str("command"));
		if py_truthy(&py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("context_user")))) {
			let _ = py_set_index(v_scope.get(), py_str("target"), py_str("user"));
		} else {
			if py_truthy(&py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("context_message")))) {
				let _ = py_set_index(v_scope.get(), py_str("target"), py_str("message"));
				let _ = py_set_index(v_scope.get(), py_str("message"), py_str("message"));
			}
		}
	}
	v_seen_options.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	v_seen_optional.set(py_bool(false));
	for tmp11 in py_iter(&py_get_attr(v_command.get(), "options")) {
		v_option.set(tmp11);
		if py_truthy(&py_bool(py_in(py_get_attr(v_option.get(), "name"), v_seen_options.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["オプション ".to_string(), py_str_of(py_get_attr(v_option.get(), "name")), " が重なっています。".to_string()].concat()), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen_options.get(), py_get_attr(v_option.get(), "name"));
		v_reserved_names.set(py_set_of(vec![py_str("interaction"), py_str("author"), py_str("bot"), py_str("voice")]));
		if py_truthy(&py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("prefix")))) {
			let _ = py_add(v_reserved_names.get(), py_str("message"));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_option.get(), "name"), v_reserved_names.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["オプション名 ".to_string(), py_str_of(py_get_attr(v_option.get(), "name")), " は文脈変数と重なっています。".to_string()].concat()), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_get_attr(v_option.get(), "type_name"), G_CHECKER_OPTION_TYPES.with(|c| c.borrow().clone())))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らないオプション型 ".to_string(), py_str_of(py_get_attr(v_option.get(), "type_name")), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_option.get(), "type_name"), G_CHECKER_OPTION_TYPES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("使えるのは string、number、integer、boolean、member、channel、text_channel、voice_channel、role、user、mentionable、attachment です。")), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_strip(py_get_attr(v_option.get(), "description"), py_nil(), 0))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["オプション ".to_string(), py_str_of(py_get_attr(v_option.get(), "name")), " には description が必要です。".to_string()].concat()), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_option.get(), "description")), py_int(100)) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("オプションの description は100文字以内にしてください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp12 = py_get_attr(v_option.get(), "required"); if !py_truthy(&tmp12) { tmp12 } else { { let tmp13 = v_seen_optional.get(); if !py_truthy(&tmp13) { tmp13 } else { py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("prefix"))) } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix_command では required のオプションは、任意のオプションより前に書いてください（位置で受け取るため）。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_get_attr(v_option.get(), "required"))) {
			v_seen_optional.set(py_bool(true));
		}
		if py_truthy(&{ let tmp14 = py_get_attr(v_option.get(), "required"); if !py_truthy(&tmp14) { tmp14 } else { py_get_attr(v_option.get(), "has_default") } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("required のオプションには default を書けません。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_option"), &[v_command.get(), v_option.get()], &py_kw_dict(vec![]));
		if py_truthy(&py_get_attr(v_option.get(), "has_default")) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_default"), &[v_option.get()], &py_kw_dict(vec![]));
		}
		let _ = py_set_index(v_scope.get(), py_get_attr(v_option.get(), "name"), py_index(G_CHECKER_OPTION_TYPE_MAP.with(|c| c.borrow().clone()), py_get_attr(v_option.get(), "type_name")));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_inject_store_scope"), &[v_scope.get()], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_declared_body"), &[v_command.get(), py_get_attr(v_command.get(), "body"), v_scope.get(), v_context_kind.get(), py_get_attr(v_command.get(), "guild_guaranteed")], &py_kw_dict(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_option(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
	let v_option = PyCell::new(py_pos(pos, kw, 1, "option", py_missing()));
	let v_bound = PyCell::new(py_nil());
	let v_choice = PyCell::new(py_nil());
	let v_decl = PyCell::new(py_nil());
	let v_ext = PyCell::new(py_nil());
	let v_locale = PyCell::new(py_nil());
	let v_ok = PyCell::new(py_nil());
	let v_seen_ext = PyCell::new(py_nil());
	let v_seen_names = PyCell::new(py_nil());
	let v_seen_values = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "_check_localizations"), &[v_option.get()], &py_kw_dict(vec![py_str("name_is_command"), py_bool(true)]));
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("prefix"))); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_get_attr(v_option.get(), "name_localizations"); if py_truthy(&tmp2) { tmp2 } else { py_get_attr(v_option.get(), "description_localizations") } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix_command のオプションには多言語化を書けません。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp4 = { let tmp3 = py_bool(!py_is(py_get_attr(v_option.get(), "minimum"), py_nil())); if py_truthy(&tmp3) { tmp3 } else { py_bool(!py_is(py_get_attr(v_option.get(), "maximum"), py_nil())) } }; if !py_truthy(&tmp4) { tmp4 } else { py_bool(!py_in(py_get_attr(v_option.get(), "type_name"), py_set_of(vec![py_str("number"), py_str("integer")]))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min と max は number 型か integer 型のオプションだけに書けます。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_option.get(), "type_name"), py_str("integer")))) {
		for tmp5 in py_iter(&py_tuple_of(vec![py_get_attr(v_option.get(), "minimum"), py_get_attr(v_option.get(), "maximum")])) {
			v_bound.set(tmp5);
			if py_truthy(&{ let tmp6 = py_bool(!py_is(v_bound.get(), py_nil())); if !py_truthy(&tmp6) { tmp6 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[v_bound.get()], &py_kw_dict(vec![])))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("integer 型の min と max は整数にしてください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
			}
		}
	}
	if py_truthy(&{ let tmp7 = py_bool(!py_is(py_get_attr(v_option.get(), "minimum"), py_nil())); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_bool(!py_is(py_get_attr(v_option.get(), "maximum"), py_nil())); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_compare(py_get_attr(v_option.get(), "minimum"), py_get_attr(v_option.get(), "maximum")) > 0) } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min が max より大きくなっています。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp9 = py_bool(!py_is(py_get_attr(v_option.get(), "min_length"), py_nil())); if py_truthy(&tmp9) { tmp9 } else { py_bool(!py_is(py_get_attr(v_option.get(), "max_length"), py_nil())) } }) {
		if py_truthy(&py_bool(!py_eq(py_get_attr(v_option.get(), "type_name"), py_str("string")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_length と max_length は string 型のオプションだけに書けます。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		for tmp10 in py_iter(&py_tuple_of(vec![py_get_attr(v_option.get(), "min_length"), py_get_attr(v_option.get(), "max_length")])) {
			v_value.set(tmp10);
			if py_truthy(&{ let tmp11 = py_bool(!py_is(v_value.get(), py_nil())); if !py_truthy(&tmp11) { tmp11 } else { py_unary_op("not", py_bool({ let tmp12 = py_int(0); let tmp13 = v_value.get(); let tmp14 = py_int(6000); py_compare(tmp12.clone(), tmp13.clone()) <= 0 && py_compare(tmp13.clone(), tmp14.clone()) <= 0 })) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_length と max_length は0〜6000です。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&{ let tmp15 = py_bool(!py_is(py_get_attr(v_option.get(), "max_length"), py_nil())); if !py_truthy(&tmp15) { tmp15 } else { py_bool(py_compare(py_get_attr(v_option.get(), "max_length"), py_int(1)) < 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("max_length は1以上にしてください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp16 = py_bool(!py_is(py_get_attr(v_option.get(), "min_length"), py_nil())); if !py_truthy(&tmp16) { tmp16 } else { { let tmp17 = py_bool(!py_is(py_get_attr(v_option.get(), "max_length"), py_nil())); if !py_truthy(&tmp17) { tmp17 } else { py_bool(py_compare(py_get_attr(v_option.get(), "min_length"), py_get_attr(v_option.get(), "max_length")) > 0) } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_length が max_length より大きくなっています。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_get_attr(v_option.get(), "choices")) {
		if py_truthy(&py_bool(!py_in(py_get_attr(v_option.get(), "type_name"), py_set_of(vec![py_str("string"), py_str("number"), py_str("integer")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choices は string 型、number 型、integer 型のオプションだけに書けます。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_option.get(), "choices")), py_int(25)) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choices は25件までです。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		v_seen_names.set(py_builtin("set", &[], &py_kw_dict(vec![])));
		v_seen_values.set(py_builtin("set", &[], &py_kw_dict(vec![])));
		for tmp18 in py_iter(&py_get_attr(v_option.get(), "choices")) {
			v_choice.set(tmp18);
			if py_truthy(&{ let tmp19 = py_unary_op("not", py_strip(py_get_attr(v_choice.get(), "name"), py_nil(), 0)); if py_truthy(&tmp19) { tmp19 } else { py_bool(py_compare(py_len(py_get_attr(v_choice.get(), "name")), py_int(100)) > 0) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の表示名は1〜100文字にしてください。"), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_in(py_get_attr(v_choice.get(), "name"), v_seen_names.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の表示名が重なっています。"), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen_names.get(), py_get_attr(v_choice.get(), "name"));
			v_value.set(py_get_attr(v_choice.get(), "value"));
			if py_truthy(&py_bool(py_eq(py_get_attr(v_option.get(), "type_name"), py_str("string")))) {
				v_ok.set(py_bool(py_is_instance(v_value.get(), py_type_value("str"))));
			} else {
				if py_truthy(&py_bool(py_eq(py_get_attr(v_option.get(), "type_name"), py_str("integer")))) {
					v_ok.set({ let tmp20 = py_bool(py_is_instance(v_value.get(), py_type_value("int"))); if !py_truthy(&tmp20) { tmp20 } else { py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_type_value("bool")))) } });
				} else {
					v_ok.set({ let tmp21 = py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))); if !py_truthy(&tmp21) { tmp21 } else { py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_type_value("bool")))) } });
				}
			}
			if py_truthy(&py_unary_op("not", v_ok.get())) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の値がオプションの型と合っていません。"), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&{ let tmp22 = py_bool(py_is_instance(v_value.get(), py_type_value("str"))); if !py_truthy(&tmp22) { tmp22 } else { py_bool(py_compare(py_len(v_value.get()), py_int(100)) > 0) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の文字列は100文字以内にしてください。"), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_in(v_value.get(), v_seen_values.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の値が重なっています。"), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen_values.get(), v_value.get());
			if py_truthy(&py_bool(py_eq(py_get_attr(v_option.get(), "type_name"), py_str("string")))) {
				if py_truthy(&{ let tmp23 = py_bool(!py_is(py_get_attr(v_option.get(), "min_length"), py_nil())); if !py_truthy(&tmp23) { tmp23 } else { py_bool(py_compare(py_len(py_string(py_str_of(v_value.get()))), py_get_attr(v_option.get(), "min_length")) < 0) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の値が min_length より短いです。"), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&{ let tmp24 = py_bool(!py_is(py_get_attr(v_option.get(), "max_length"), py_nil())); if !py_truthy(&tmp24) { tmp24 } else { py_bool(py_compare(py_len(py_string(py_str_of(v_value.get()))), py_get_attr(v_option.get(), "max_length")) > 0) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の値が max_length を超えています。"), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
				}
			}
			if py_truthy(&py_bool(py_in(py_get_attr(v_option.get(), "type_name"), py_set_of(vec![py_str("number"), py_str("integer")])))) {
				if py_truthy(&{ let tmp25 = py_bool(!py_is(py_get_attr(v_option.get(), "minimum"), py_nil())); if !py_truthy(&tmp25) { tmp25 } else { py_bool(py_compare(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![])), py_get_attr(v_option.get(), "minimum")) < 0) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の値が min より小さいです。"), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&{ let tmp26 = py_bool(!py_is(py_get_attr(v_option.get(), "maximum"), py_nil())); if !py_truthy(&tmp26) { tmp26 } else { py_bool(py_compare(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![])), py_get_attr(v_option.get(), "maximum")) > 0) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の値が max を超えています。"), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
				}
			}
			for tmp27 in py_iter(&py_items(py_get_attr(v_choice.get(), "name_localizations"))) {
				let tmp28 = py_unpack(tmp27, 2);
				v_locale.set(tmp28[0].clone());
				v_text.set(tmp28[1].clone());
				if py_truthy(&py_bool(!py_in(v_locale.get(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_string(["知らないロケール ".to_string(), py_str_of(v_locale.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_locale.get(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&{ let tmp29 = py_unary_op("not", py_strip(v_text.get(), py_nil(), 0)); if py_truthy(&tmp29) { tmp29 } else { py_bool(py_compare(py_len(v_text.get()), py_int(100)) > 0) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の name_localization は1〜100文字にしてください。"), py_get_attr(v_choice.get(), "line")], &py_kw_dict(vec![])));
				}
			}
		}
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_option.get(), "autocomplete"), py_nil()))) {
		if py_truthy(&py_bool(!py_eq(py_get_attr(v_command.get(), "kind"), py_str("slash")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("autocomplete はスラッシュコマンドだけに書けます。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_get_attr(v_option.get(), "type_name"), py_set_of(vec![py_str("string"), py_str("number"), py_str("integer")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("autocomplete は string 型、number 型、integer 型のオプションだけに書けます。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_get_attr(v_option.get(), "choices")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choices と autocomplete は一緒に書けません。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		v_decl.set(py_dict_get(py_get_attr(v_self.get(), "function_decls"), py_get_attr(v_option.get(), "autocomplete"), py_nil()));
		if py_truthy(&py_bool(py_is(v_decl.get(), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["autocomplete の関数 ".to_string(), py_str_of(py_get_attr(v_option.get(), "autocomplete")), " がありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_option.get(), "autocomplete"), py_get_attr(v_self.get(), "function_decls")], &py_kw_dict(vec![]))), py_str("fn で宣言してください。")), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_eq(py_len(py_get_attr(v_decl.get(), "params")), py_int(1)))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("autocomplete の関数は引数を1つだけ受け取ります（入力中の文字列）。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp30 = py_get_attr(v_decl.get(), "permissions"); if py_truthy(&tmp30) { tmp30 } else { { let tmp31 = py_get_attr(v_decl.get(), "bot_permissions"); if py_truthy(&tmp31) { tmp31 } else { py_get_attr(v_decl.get(), "bot_owner_only") } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("autocomplete の関数に permission、bot_permission、bot_owner_only は書けません。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&{ let tmp32 = py_bool(!py_is(py_get_attr(v_option.get(), "max_size"), py_nil())); if py_truthy(&tmp32) { tmp32 } else { py_get_attr(v_option.get(), "extensions") } }) {
		if py_truthy(&py_bool(!py_eq(py_get_attr(v_option.get(), "type_name"), py_str("attachment")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("max_size と extensions は attachment 型のオプションだけに書けます。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp33 = py_bool(!py_is(py_get_attr(v_option.get(), "max_size"), py_nil())); if !py_truthy(&tmp33) { tmp33 } else { py_unary_op("not", py_bool({ let tmp34 = py_int(1); let tmp35 = py_get_attr(v_option.get(), "max_size"); let tmp36 = py_bin_op("*", py_bin_op("*", py_int(500), py_int(1024)), py_int(1024)); py_compare(tmp34.clone(), tmp35.clone()) <= 0 && py_compare(tmp35.clone(), tmp36.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("max_size は1〜524288000バイトにしてください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		v_seen_ext.set(py_builtin("set", &[], &py_kw_dict(vec![])));
		for tmp37 in py_iter(&py_get_attr(v_option.get(), "extensions")) {
			v_ext.set(tmp37);
			if py_truthy(&py_unary_op("not", py_call(py_module_attr("re", "fullmatch"), &[py_str("[a-z0-9]{1,10}"), v_ext.get()], &py_kw_dict(vec![])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("extensions は小文字の英数字で書いてください（例: extensions png, jpg）。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_in(v_ext.get(), v_seen_ext.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("extensions が重なっています。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen_ext.get(), v_ext.get());
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_default(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_option = PyCell::new(py_pos(pos, kw, 0, "option", py_missing()));
	let v_ok = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_value.set(py_get_attr(v_option.get(), "default"));
	v_ok.set(py_index(py_dict_of(vec![py_str("string"), py_bool(py_is_instance(v_value.get(), py_type_value("str"))), py_str("number"), { let tmp1 = py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_type_value("bool")))) } }, py_str("integer"), { let tmp2 = py_bool(py_is_instance(v_value.get(), py_type_value("int"))); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_type_value("bool")))) } }, py_str("boolean"), py_bool(py_is_instance(v_value.get(), py_type_value("bool"))), py_str("member"), py_bool(false), py_str("channel"), py_bool(false), py_str("text_channel"), py_bool(false), py_str("voice_channel"), py_bool(false), py_str("role"), py_bool(false), py_str("user"), py_bool(false), py_str("mentionable"), py_bool(false), py_str("attachment"), py_bool(false)]), py_get_attr(v_option.get(), "type_name")));
	if py_truthy(&py_unary_op("not", v_ok.get())) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["オプション ".to_string(), py_str_of(py_get_attr(v_option.get(), "name")), " の default が型と合っていません。".to_string()].concat()), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_is_instance(v_value.get(), py_type_value("str")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[v_value.get(), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![]));
		if py_truthy(&{ let tmp3 = py_bool(!py_is(py_get_attr(v_option.get(), "min_length"), py_nil())); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_compare(py_len(v_value.get()), py_get_attr(v_option.get(), "min_length")) < 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default が min_length より短いです。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp4 = py_bool(!py_is(py_get_attr(v_option.get(), "max_length"), py_nil())); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_compare(py_len(v_value.get()), py_get_attr(v_option.get(), "max_length")) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default が max_length を超えています。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(py_in(py_get_attr(v_option.get(), "type_name"), py_set_of(vec![py_str("number"), py_str("integer")])))) {
		if py_truthy(&{ let tmp5 = py_bool(!py_is(py_get_attr(v_option.get(), "minimum"), py_nil())); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_compare(v_value.get(), py_get_attr(v_option.get(), "minimum")) < 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default が min より小さくなっています。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp6 = py_bool(!py_is(py_get_attr(v_option.get(), "maximum"), py_nil())); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_compare(v_value.get(), py_get_attr(v_option.get(), "maximum")) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default が max より大きくなっています。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&{ let tmp7 = py_get_attr(v_option.get(), "choices"); if !py_truthy(&tmp7) { tmp7 } else { py_bool(!py_in(v_value.get(), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_choice = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_option.get(), "choices")) {
	v_choice.set(tmp2);
	tmp1_out.push(py_get_attr(v_choice.get(), "value"));
}
py_set_of(tmp1_out)
})) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default は choices の中から選んでください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_declared_permissions(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_pos(pos, kw, 0, "decl", py_missing()));
	let v_overlap = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "_check_permissions"), &[py_get_attr(v_decl.get(), "permissions"), py_get_attr(v_decl.get(), "line"), py_str("permission")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "_check_permissions"), &[py_get_attr(v_decl.get(), "bot_permissions"), py_get_attr(v_decl.get(), "line"), py_str("bot_permission")], &py_kw_dict(vec![]));
	v_overlap.set(py_bin_op("&", py_builtin("set", &[py_get_attr(v_decl.get(), "permissions")], &py_kw_dict(vec![])), py_builtin("set", &[py_get_attr(v_decl.get(), "bot_permissions")], &py_kw_dict(vec![]))));
	if py_truthy(&v_overlap.get()) {
		let _ = py_append(py_get_attr(v_self.get(), "warnings"), py_bin_op("+", py_bin_op("+", py_str("権限 "), py_join(py_str("、"), py_builtin("sorted", &[v_overlap.get()], &py_kw_dict(vec![])))), py_str(" は permission と bot_permission の両方に書かれています。permission はBot側の確認も含むため、bot_permission 側は不要です。")));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_permissions(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_permissions = PyCell::new(py_pos(pos, kw, 0, "permissions", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v_kind = PyCell::new(py_pos(pos, kw, 2, "kind", py_str("permission")));
	let v_permission = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp1 in py_iter(&v_permissions.get()) {
		v_permission.set(tmp1);
		if py_truthy(&py_bool(!py_in(v_permission.get(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_bin_op("+", py_bin_op("+", py_string(["知らない権限 ".to_string(), py_str_of(v_permission.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_permission.get(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("使えるのは ")), py_join(py_str("、"), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone()))), py_str(" です。")), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_permission.get(), v_seen.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["権限 ".to_string(), py_str_of(v_permission.get()), " が重なっています。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen.get(), v_permission.get());
	}
	if py_truthy(&{ let tmp2 = py_bool(py_in(py_str("administrator"), v_seen.get())); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_compare(py_len(v_seen.get()), py_int(1)) > 0) } }) {
		let _ = py_append(py_get_attr(v_self.get(), "warnings"), py_str("administrator はすべての権限を含むため、他の権限宣言は不要です。"));
	} else {
		if py_truthy(&py_bool(py_in(py_str("administrator"), v_seen.get()))) {
			let _ = py_append(py_get_attr(v_self.get(), "warnings"), py_string([py_str_of(v_kind.get()), " administrator は強すぎる権限です。必要な権限だけを宣言してください。".to_string()].concat()));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__require_permission(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_action = PyCell::new(py_pos(pos, kw, 0, "action", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 1, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 2, "guild_only", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 4, "line", py_missing()));
	let v_required = PyCell::new(py_nil());
	v_required.set(py_dict_get(G_CHECKER_ACTION_PERMISSIONS.with(|c| c.borrow().clone()), v_action.get(), py_nil()));
	if py_truthy(&py_bool(py_is(v_required.get(), py_nil()))) {
		return py_nil();
	}
	if py_truthy(&{ let tmp1 = py_bool(!py_in(v_required.get(), v_permissions.get())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str("administrator"), v_permissions.get())) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_action.get()), " には permission ".to_string(), py_str_of(v_required.get()), "（".to_string(), py_str_of(py_index(G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone()), v_required.get())), "）か bot_permission ".to_string(), py_str_of(v_required.get()), " の宣言が必要です。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp2 = py_bool(!py_in(v_context.get(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", v_guild_only.get()) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_action.get()), " はサーバー内だけの操作です。guild_only を宣言してください。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__require_voice_intent(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_line = PyCell::new(py_pos(pos, kw, 0, "line", py_missing()));
	let v_what = PyCell::new(py_pos(pos, kw, 1, "what", py_missing()));
	if py_truthy(&{ let tmp1 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str("guild_voice_states"), py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "intents"))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " には bot 宣言の intents に guild_voice_states が必要です。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_body(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_body = PyCell::new(py_pos(pos, kw, 0, "body", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_kw_dict(vec![]))));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_bool(false)));
	let v_block = PyCell::new(py_pos(pos, kw, 5, "block", py_bool(false)));
	let v_inner = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_stmt = PyCell::new(py_nil());
	let v_type_name = PyCell::new(py_nil());
	if py_truthy(&py_unary_op("not", v_block.get())) {
		for tmp1 in py_iter(&v_body.get()) {
			v_stmt.set(tmp1);
			let _ = py_call(py_get_attr(v_self.get(), "_check_statement"), &[v_stmt.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		}
		return py_nil();
	}
	v_inner.set(py_builtin("dict", &[v_scope.get()], &py_kw_dict(vec![])));
	for tmp2 in py_iter(&v_body.get()) {
		v_stmt.set(tmp2);
		let _ = py_call(py_get_attr(v_self.get(), "_check_statement"), &[v_stmt.get(), v_inner.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	for tmp3 in py_iter(&py_items(v_inner.get())) {
		let tmp4 = py_unpack(tmp3, 2);
		v_name.set(tmp4[0].clone());
		v_type_name.set(tmp4[1].clone());
		if py_truthy(&py_bool(!py_in(v_name.get(), v_scope.get()))) {
			let _ = py_set_index(v_scope.get(), v_name.get(), v_type_name.get());
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_statement(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_stmt = PyCell::new(py_pos(pos, kw, 0, "stmt", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_kw_dict(vec![]))));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_bool(false)));
	let v__value = PyCell::new(py_nil());
	let v_arg = PyCell::new(py_nil());
	let v_at_type = PyCell::new(py_nil());
	let v_base_type = PyCell::new(py_nil());
	let v_channel_type = PyCell::new(py_nil());
	let v_cond_type = PyCell::new(py_nil());
	let v_decl = PyCell::new(py_nil());
	let v_defaults_type = PyCell::new(py_nil());
	let v_delay_type = PyCell::new(py_nil());
	let v_filename = PyCell::new(py_nil());
	let v_iterable_type = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_known = PyCell::new(py_nil());
	let v_literal = PyCell::new(py_nil());
	let v_modal = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_previous = PyCell::new(py_nil());
	let v_previous_value = PyCell::new(py_nil());
	let v_target_type = PyCell::new(py_nil());
	let v_value_type = PyCell::new(py_nil());
	let v_var_name = PyCell::new(py_nil());
	let v_where = PyCell::new(py_nil());
	v_filename.set(py_get_attr_call(v_stmt.get(), py_str("filename"), py_nil(), true));
	if py_truthy(&v_filename.get()) {
		let _ = py_set_attr(v_self.get(), "_current_filename", v_filename.get());
	}
	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Let")))) {
		if py_truthy(&py_starts_with(py_dict_get(v_scope.get(), py_get_attr(v_stmt.get(), "name"), py_str("")), py_str("store_"))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["変数名に ".to_string(), py_str_of(py_get_attr(v_stmt.get(), "name")), " は使えません（store の保存領域です）。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "name"), py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
	} else {
		if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Assign")))) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_assign"), &[v_stmt.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		} else {
			if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Reset")))) {
				let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
				v_base_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(py_get_attr(v_stmt.get(), "target"), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
				if py_truthy(&py_unary_op("not", py_starts_with(v_base_type.get(), py_str("store_")))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reset できるのは store の項目だけです。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
				}
			} else {
				if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "If")))) {
					v_cond_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "condition"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
					if py_truthy(&py_bool(!py_in(v_cond_type.get(), py_set_of(vec![py_str("boolean"), py_str("unknown")])))) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("if の条件は真偽値にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
					}
					let _ = py_call(py_get_attr(v_self.get(), "_check_body"), &[py_get_attr(v_stmt.get(), "then_body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("block"), py_bool(true)]));
					let _ = py_call(py_get_attr(v_self.get(), "_check_body"), &[py_get_attr(v_stmt.get(), "else_body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("block"), py_bool(true)]));
				} else {
					if py_truthy(&{ let tmp1 = py_bool(py_eq(v_context.get(), py_str("disconnect"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance(v_stmt.get(), py_tuple_of(vec![py_module_attr("ast_nodes", "Reply"), py_module_attr("ast_nodes", "Followup"), py_module_attr("ast_nodes", "Send"), py_module_attr("ast_nodes", "Update"), py_module_attr("ast_nodes", "Defer"), py_module_attr("ast_nodes", "ShowModal"), py_module_attr("ast_nodes", "Typing"), py_module_attr("ast_nodes", "EditMessage"), py_module_attr("ast_nodes", "PurgeMessages")]))) } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("on disconnect の中では送信できません。接続が切れているため、log と store への記録だけにしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
					} else {
						if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_tuple_of(vec![py_module_attr("ast_nodes", "Reply"), py_module_attr("ast_nodes", "Followup")])))) {
							v_name.set({ if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Reply")))) { py_str("reply") } else { py_str("followup") } });
							if py_truthy(&py_bool(py_eq(v_name.get(), py_str("followup")))) {
								if py_truthy(&py_bool(!py_in(v_context.get(), py_set_of(vec![py_str("command"), py_str("button"), py_str("select"), py_str("modal"), py_str("function")])))) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("followup は command、on button、on select、on modal の中だけで使えます。defer の後で追加送信するときに使ってください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
							} else {
								if py_truthy(&py_bool(!py_in(v_context.get(), py_set_of(vec![py_str("message"), py_str("command"), py_str("prefix_command"), py_str("button"), py_str("select"), py_str("modal"), py_str("message_edit"), py_str("reaction_add"), py_str("reaction_remove"), py_str("function")])))) {
									v_where.set({ if py_truthy(&py_starts_with(v_context.get(), py_str("schedule"))) { py_str("schedule の中") } else { py_string(["on ".to_string(), py_str_of(v_context.get()), " の中".to_string()].concat()) } });
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_where.get()), "では reply を使えません。send でチャンネルへ送ってください。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
							}
							if py_truthy(&{ let tmp2 = py_get_attr(v_stmt.get(), "ephemeral"); if !py_truthy(&tmp2) { tmp2 } else { py_bool(!py_in(v_context.get(), py_set_of(vec![py_str("command"), py_str("button"), py_str("select"), py_str("modal"), py_str("function")]))) } }) {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " ephemeral は command、button、select、modal の中だけで使えます。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
							}
							let _ = py_call(py_get_attr(v_self.get(), "_check_send_options"), &[py_get_attr(v_stmt.get(), "options"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![py_str("allow_reference"), { let tmp3 = py_bool(py_eq(v_name.get(), py_str("reply"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_in(v_context.get(), py_set_of(vec![py_str("message"), py_str("prefix_command"), py_str("message_edit"), py_str("reaction_add"), py_str("reaction_remove"), py_str("function")]))) } }]));
							if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "payload"), py_nil()))) {
								if py_truthy(&py_get_attr(v_stmt.get(), "options")) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ブロック形式では allow_mentions などをブロックの中へ書いてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
								let _ = py_call(py_get_attr(v_self.get(), "_check_payload"), &[py_get_attr(v_stmt.get(), "payload"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("ephemeral"), py_get_attr(v_stmt.get(), "ephemeral"), py_str("allow_reference"), py_bool(py_in(v_context.get(), py_set_of(vec![py_str("message"), py_str("prefix_command"), py_str("message_edit"), py_str("reaction_add"), py_str("reaction_remove"), py_str("function")])))]));
							} else {
								let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
							}
						} else {
							if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Defer")))) {
								if py_truthy(&py_bool(!py_in(v_context.get(), py_set_of(vec![py_str("command"), py_str("button"), py_str("select"), py_str("modal"), py_str("function")])))) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("defer は command、on button、on select、on modal の中だけで使えます。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
							} else {
								if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "EditMessage")))) {
									v_target_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
									if py_truthy(&py_bool(!py_in(v_target_type.get(), py_set_of(vec![py_str("message"), py_str("unknown")])))) {
										return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("edit_message の最初にはメッセージが必要です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
									}
									let _ = py_call(py_get_attr(v_self.get(), "_check_send_options"), &[py_get_attr(v_stmt.get(), "options"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![py_str("allow_reference"), py_bool(false), py_str("allow_sticker"), py_bool(false), py_str("allow_silent"), py_bool(false)]));
									if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "payload"), py_nil()))) {
										if py_truthy(&py_get_attr(v_stmt.get(), "options")) {
											return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ブロック形式では allow_mentions などをブロックの中へ書いてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
										}
										let _ = py_call(py_get_attr(v_self.get(), "_check_payload"), &[py_get_attr(v_stmt.get(), "payload"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("allow_poll"), py_bool(false), py_str("allow_reference"), py_bool(false), py_str("allow_sticker"), py_bool(false), py_str("allow_clear"), py_bool(true), py_str("allow_silent"), py_bool(false)]));
									} else {
										let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
									}
								} else {
									if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Typing")))) {
										if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "channel"), py_nil()))) {
											v_channel_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "channel"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
											if py_truthy(&py_bool(!py_in(v_channel_type.get(), py_set_of(vec![py_str("channel"), py_str("unknown")])))) {
												return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("typing の後ろにはチャンネルが必要です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
											}
										} else {
											if py_truthy(&py_bool(!py_in(py_str("channel"), v_scope.get()))) {
												return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("この場所では typing にチャンネルが必要です（例: typing channel）。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
											}
										}
									} else {
										if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "PurgeMessages")))) {
											let _ = py_call(py_get_attr(v_self.get(), "_check_purge"), &[py_get_attr(v_stmt.get(), "channel"), py_get_attr(v_stmt.get(), "options"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![]));
										} else {
											if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Send")))) {
												v_channel_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "channel"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
												if py_truthy(&py_bool(!py_in(v_channel_type.get(), py_set_of(vec![py_str("channel"), py_str("unknown")])))) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("send の最初にはチャンネルが必要です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												let _ = py_call(py_get_attr(v_self.get(), "_check_send_options"), &[py_get_attr(v_stmt.get(), "options"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![py_str("allow_reference"), py_bool(true)]));
												if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "payload"), py_nil()))) {
													if py_truthy(&py_get_attr(v_stmt.get(), "options")) {
														return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ブロック形式では allow_mentions などをブロックの中へ書いてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
													}
													let _ = py_call(py_get_attr(v_self.get(), "_check_payload"), &[py_get_attr(v_stmt.get(), "payload"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
												} else {
													let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
												}
											} else {
												if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Update")))) {
													if py_truthy(&py_bool(!py_in(v_context.get(), py_set_of(vec![py_str("button"), py_str("select"), py_str("function")])))) {
														return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("update は on button と on select の中だけで使えます。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
													}
													let _ = py_call(py_get_attr(v_self.get(), "_check_send_options"), &[py_get_attr(v_stmt.get(), "options"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![py_str("allow_reference"), py_bool(false), py_str("allow_sticker"), py_bool(false), py_str("allow_silent"), py_bool(false)]));
													if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "payload"), py_nil()))) {
														if py_truthy(&py_get_attr(v_stmt.get(), "options")) {
															return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ブロック形式では allow_mentions などをブロックの中へ書いてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
														}
														let _ = py_call(py_get_attr(v_self.get(), "_check_payload"), &[py_get_attr(v_stmt.get(), "payload"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("allow_poll"), py_bool(false), py_str("allow_reference"), py_bool(false), py_str("allow_sticker"), py_bool(false), py_str("allow_clear"), py_bool(true), py_str("allow_silent"), py_bool(false)]));
													} else {
														let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
													}
												} else {
													if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "ShowModal")))) {
														if py_truthy(&py_bool(!py_in(v_context.get(), py_set_of(vec![py_str("command"), py_str("button"), py_str("select"), py_str("function")])))) {
															return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("show_modal は command、on button、on select の中だけで使えます。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
														}
														if py_truthy(&py_bool(!py_in(py_get_attr(v_stmt.get(), "modal_id"), py_get_attr(v_self.get(), "modal_ids")))) {
															return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_string(["モーダル ".to_string(), py_str_of(py_get_attr(v_stmt.get(), "modal_id")), " が宣言されていません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_stmt.get(), "modal_id"), py_get_attr(v_self.get(), "modal_ids")], &py_kw_dict(vec![]))), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
														}
														if py_truthy(&py_unary_op("not", py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_h = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "handlers")) {
	v_h.set(tmp2);
	tmp1_out.push({ let tmp3 = py_bool(py_eq(py_get_attr(v_h.get(), "event"), py_str("modal"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_eq(py_get_attr(v_h.get(), "target_id"), py_get_attr(v_stmt.get(), "modal_id"))) } });
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![])))) {
															return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["on modal ".to_string(), py_str_of(py_get_attr(v_stmt.get(), "modal_id")), " が必要です。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
														}
														if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "defaults"), py_nil()))) {
															v_defaults_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "defaults"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
															if py_truthy(&py_bool(!py_in(v_defaults_type.get(), py_set_of(vec![py_str("record"), py_str("unknown")])))) {
																return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("show_modal の with の後ろにはレコードが必要です（例: show_modal feedback with {name: member.display_name}）。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
															}
															if py_truthy(&py_bool(py_is_instance(py_get_attr(v_stmt.get(), "defaults"), py_module_attr("ast_nodes", "RecordLiteral")))) {
																v_modal.set(py_builtin("next", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_m = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "modals")) {
	v_m.set(tmp2);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_m.get(), "id"), py_get_attr(v_stmt.get(), "modal_id")))) { continue; }
	tmp1_out.push(v_m.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_kw_dict(vec![])));
																v_known.set({ if py_truthy(&v_modal.get()) { {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_modal.get(), "fields")) {
	v_f.set(tmp2);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_set_of(tmp1_out)
} } else { py_builtin("set", &[], &py_kw_dict(vec![])) } });
																for tmp4 in py_iter(&py_get_attr(py_get_attr(v_stmt.get(), "defaults"), "items")) {
																	let tmp5 = py_unpack(tmp4, 2);
																	v_key.set(tmp5[0].clone());
																	v__value.set(tmp5[1].clone());
																	if py_truthy(&py_bool(!py_in(v_key.get(), v_known.get()))) {
																		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_bin_op("+", py_bin_op("+", py_string(["モーダル ".to_string(), py_str_of(py_get_attr(v_stmt.get(), "modal_id")), " にフィールド ".to_string(), py_str_of(v_key.get()), " がありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_key.get(), v_known.get()], &py_kw_dict(vec![]))), py_str("使えるのは ")), py_join(py_str("、"), py_builtin("sorted", &[v_known.get()], &py_kw_dict(vec![])))), py_str(" です。")), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																	}
																}
															}
														}
													} else {
														if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "DisableComponents")))) {
															if py_truthy(&py_bool(!py_in(v_context.get(), py_set_of(vec![py_str("button"), py_str("select"), py_str("function")])))) {
																return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("disable buttons は on button と on select の中だけで使えます。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
															}
														} else {
															if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "ActionStmt")))) {
																let _ = py_call(py_get_attr(v_self.get(), "_check_action"), &[v_stmt.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
															} else {
																if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Return")))) {
																	if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "value"), py_nil()))) {
																		let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
																	}
																} else {
																	if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_tuple_of(vec![py_module_attr("ast_nodes", "Break"), py_module_attr("ast_nodes", "Continue")])))) {
																		if py_truthy(&py_bool(py_eq(py_get_attr(v_self.get(), "_loop_depth"), py_int(0)))) {
																			v_name.set({ if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Break")))) { py_str("break") } else { py_str("continue") } });
																			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は for / while の中だけで使えます。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																		}
																	} else {
																		if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "For")))) {
																			v_iterable_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "iterable"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
																			if py_truthy(&py_bool(!py_in(v_iterable_type.get(), py_set_of(vec![py_str("list"), py_str("string"), py_str("record"), py_str("unknown")])))) {
																				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("for で回せるのはリスト・文字列・辞書です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																			}
																			if py_truthy(&{ let tmp6 = py_get_attr(v_stmt.get(), "value_name"); if !py_truthy(&tmp6) { tmp6 } else { py_bool(!py_in(v_iterable_type.get(), py_set_of(vec![py_str("record"), py_str("list"), py_str("unknown")]))) } }) {
																				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("for key, value で回せるのは辞書か、key と value を持つレコードのリストです。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																			}
																			for tmp7 in py_iter(&py_tuple_of(vec![py_get_attr(v_stmt.get(), "name"), py_get_attr(v_stmt.get(), "value_name")])) {
																				v_var_name.set(tmp7);
																				if py_truthy(&{ let tmp8 = v_var_name.get(); if !py_truthy(&tmp8) { tmp8 } else { { let tmp9 = py_bool(py_in(v_var_name.get(), v_scope.get())); if !py_truthy(&tmp9) { tmp9 } else { py_starts_with(py_index(v_scope.get(), v_var_name.get()), py_str("store_")) } } } }) {
																					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["繰り返しの変数に ".to_string(), py_str_of(v_var_name.get()), " は使えません。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																				}
																			}
																			if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "value_name"), py_get_attr(v_stmt.get(), "name")))) {
																				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("for の変数名が重なっています。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																			}
																			v_previous.set(py_dict_get(v_scope.get(), py_get_attr(v_stmt.get(), "name"), py_nil()));
																			v_previous_value.set({ if py_truthy(&py_get_attr(v_stmt.get(), "value_name")) { py_dict_get(v_scope.get(), py_get_attr(v_stmt.get(), "value_name"), py_nil()) } else { py_nil() } });
																			let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "name"), { if py_truthy(&py_bool(py_eq(v_iterable_type.get(), py_str("record")))) { py_str("string") } else { py_str("unknown") } });
																			if py_truthy(&py_get_attr(v_stmt.get(), "value_name")) {
																				let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "value_name"), py_str("unknown"));
																			}
																			let tmp10 = v_self.get();
																			let _ = py_set_attr(tmp10.clone(), "_loop_depth", py_aug_op("+=", py_get_attr(tmp10, "_loop_depth"), py_int(1)));
																			let tmp11_v_context = v_context.clone();
																			let tmp12_v_guild_only = v_guild_only.clone();
																			let tmp13_v_permissions = v_permissions.clone();
																			let tmp14_v_scope = v_scope.clone();
																			let tmp15_v_self = v_self.clone();
																			let tmp16_v_stmt = v_stmt.clone();
																			let tmp17_v_previous = v_previous.clone();
																			let tmp18_v_previous_value = v_previous_value.clone();
																			let tmp19_v_scope = v_scope.clone();
																			let tmp20_v_self = v_self.clone();
																			let tmp21_v_stmt = v_stmt.clone();
																			let (tmp23, tmp24) = py_try(
																				move || -> (String, PyValue) {
	let v_context = tmp11_v_context;
	let v_guild_only = tmp12_v_guild_only;
	let v_permissions = tmp13_v_permissions;
	let v_scope = tmp14_v_scope;
	let v_self = tmp15_v_self;
	let v_stmt = tmp16_v_stmt;
	let _ = py_call(py_get_attr(v_self.get(), "_check_body"), &[py_get_attr(v_stmt.get(), "body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("block"), py_bool(true)]));
	("".to_string(), py_nil())
},
																				vec![],
																				Some(Rc::new(move || {
	let v_previous = tmp17_v_previous.clone();
	let v_previous_value = tmp18_v_previous_value.clone();
	let v_scope = tmp19_v_scope.clone();
	let v_self = tmp20_v_self.clone();
	let v_stmt = tmp21_v_stmt.clone();
	let _ = (move || -> (String, PyValue) {
	let tmp22 = v_self.get();
	let _ = py_set_attr(tmp22.clone(), "_loop_depth", py_aug_op("-=", py_get_attr(tmp22, "_loop_depth"), py_int(1)));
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
																			if tmp23 == "return" { return tmp24; }
																			let _ = tmp24;
																		} else {
																			if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "While")))) {
																				v_cond_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "condition"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
																				if py_truthy(&py_bool(!py_in(v_cond_type.get(), py_set_of(vec![py_str("boolean"), py_str("unknown")])))) {
																					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("while の条件は真偽値にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																				}
																				let tmp25 = v_self.get();
																				let _ = py_set_attr(tmp25.clone(), "_loop_depth", py_aug_op("+=", py_get_attr(tmp25, "_loop_depth"), py_int(1)));
																				let tmp26_v_context = v_context.clone();
																				let tmp27_v_guild_only = v_guild_only.clone();
																				let tmp28_v_permissions = v_permissions.clone();
																				let tmp29_v_scope = v_scope.clone();
																				let tmp30_v_self = v_self.clone();
																				let tmp31_v_stmt = v_stmt.clone();
																				let tmp32_v_self = v_self.clone();
																				let (tmp34, tmp35) = py_try(
																					move || -> (String, PyValue) {
	let v_context = tmp26_v_context;
	let v_guild_only = tmp27_v_guild_only;
	let v_permissions = tmp28_v_permissions;
	let v_scope = tmp29_v_scope;
	let v_self = tmp30_v_self;
	let v_stmt = tmp31_v_stmt;
	let _ = py_call(py_get_attr(v_self.get(), "_check_body"), &[py_get_attr(v_stmt.get(), "body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("block"), py_bool(true)]));
	("".to_string(), py_nil())
},
																					vec![],
																					Some(Rc::new(move || {
	let v_self = tmp32_v_self.clone();
	let _ = (move || -> (String, PyValue) {
	let tmp33 = v_self.get();
	let _ = py_set_attr(tmp33.clone(), "_loop_depth", py_aug_op("-=", py_get_attr(tmp33, "_loop_depth"), py_int(1)));
	("".to_string(), py_nil())
}
	)();
})));
																				if tmp34 == "return" { return tmp35; }
																				let _ = tmp35;
																			} else {
																				if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Try")))) {
																					let _ = py_call(py_get_attr(v_self.get(), "_check_body"), &[py_get_attr(v_stmt.get(), "body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("block"), py_bool(true)]));
																					if py_truthy(&py_get_attr(v_stmt.get(), "has_catch")) {
																						v_previous.set({ if py_truthy(&py_get_attr(v_stmt.get(), "catch_name")) { py_dict_get(v_scope.get(), py_get_attr(v_stmt.get(), "catch_name"), py_nil()) } else { py_nil() } });
																						if py_truthy(&py_get_attr(v_stmt.get(), "catch_name")) {
																							let _ = py_set_index(v_scope.get(), py_get_attr(v_stmt.get(), "catch_name"), py_str("record"));
																						}
																						let tmp36_v_context = v_context.clone();
																						let tmp37_v_guild_only = v_guild_only.clone();
																						let tmp38_v_permissions = v_permissions.clone();
																						let tmp39_v_scope = v_scope.clone();
																						let tmp40_v_self = v_self.clone();
																						let tmp41_v_stmt = v_stmt.clone();
																						let tmp42_v_previous = v_previous.clone();
																						let tmp43_v_scope = v_scope.clone();
																						let tmp44_v_stmt = v_stmt.clone();
																						let (tmp45, tmp46) = py_try(
																							move || -> (String, PyValue) {
	let v_context = tmp36_v_context;
	let v_guild_only = tmp37_v_guild_only;
	let v_permissions = tmp38_v_permissions;
	let v_scope = tmp39_v_scope;
	let v_self = tmp40_v_self;
	let v_stmt = tmp41_v_stmt;
	let _ = py_call(py_get_attr(v_self.get(), "_check_body"), &[py_get_attr(v_stmt.get(), "catch_body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("block"), py_bool(true)]));
	("".to_string(), py_nil())
},
																							vec![],
																							Some(Rc::new(move || {
	let v_previous = tmp42_v_previous.clone();
	let v_scope = tmp43_v_scope.clone();
	let v_stmt = tmp44_v_stmt.clone();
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
																						if tmp45 == "return" { return tmp46; }
																						let _ = tmp46;
																					}
																					if py_truthy(&py_get_attr(v_stmt.get(), "finally_body")) {
																						let _ = py_call(py_get_attr(v_self.get(), "_check_body"), &[py_get_attr(v_stmt.get(), "finally_body"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("block"), py_bool(true)]));
																					}
																				} else {
																					if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Throw")))) {
																						v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
																						if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("string"), py_str("record"), py_str("unknown")])))) {
																							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("throw の後ろは文字列か、message を持つレコードにしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																						}
																					} else {
																						if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Remind")))) {
																							v_decl.set(py_dict_get(py_get_attr(v_self.get(), "reminder_decls"), py_get_attr(v_stmt.get(), "name"), py_nil()));
																							if py_truthy(&py_bool(py_is(v_decl.get(), py_nil()))) {
																								v_decl.set(py_builtin("next", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_d = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "reminders")) {
	v_d.set(tmp2);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_d.get(), "name"), py_get_attr(v_stmt.get(), "name")))) { continue; }
	tmp1_out.push(v_d.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_kw_dict(vec![])));
																							}
																							if py_truthy(&py_bool(py_is(v_decl.get(), py_nil()))) {
																								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["reminder ".to_string(), py_str_of(py_get_attr(v_stmt.get(), "name")), " が宣言されていません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_stmt.get(), "name"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_d = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "reminders")) {
	v_d.set(tmp2);
	tmp1_out.push(py_get_attr(v_d.get(), "name"));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))), py_string(["reminder ".to_string(), py_str_of(py_get_attr(v_stmt.get(), "name")), " { ... } のように宣言してください。".to_string()].concat())), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																							}
																							if py_truthy(&py_bool(!py_eq(py_len(py_get_attr(v_stmt.get(), "args")), py_len(py_get_attr(v_decl.get(), "params"))))) {
																								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["reminder ".to_string(), py_str_of(py_get_attr(v_stmt.get(), "name")), " の引数は".to_string(), py_str_of(py_len(py_get_attr(v_decl.get(), "params"))), "個です。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																							}
																							for tmp47 in py_iter(&py_get_attr(v_stmt.get(), "args")) {
																								v_arg.set(tmp47);
																								let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
																							}
																							if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "at_text"), py_nil()))) {
																								v_at_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "at_text"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
																								if py_truthy(&py_bool(!py_in(v_at_type.get(), py_set_of(vec![py_str("string"), py_str("number"), py_str("record"), py_str("unknown")])))) {
																									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("remind at の後ろは日時文字列にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																								}
																								if py_truthy(&{ let tmp48 = py_bool(py_is_instance(py_get_attr(v_stmt.get(), "at_text"), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp48) { tmp48 } else { py_bool(py_is_instance(py_get_attr(py_get_attr(v_stmt.get(), "at_text"), "value"), py_type_value("str"))) } }) {
																									let _ = py_call(py_get_attr(v_self.get(), "_check_datetime_text"), &[py_get_attr(py_get_attr(v_stmt.get(), "at_text"), "value"), py_get_attr(v_stmt.get(), "line"), py_str("remind at")], &py_kw_dict(vec![]));
																								}
																							} else {
																								v_delay_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "delay_seconds"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
																								if py_truthy(&py_bool(!py_in(v_delay_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
																									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("remind の遅延は数値にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																								}
																								v_literal.set(fn_checker__literal_number(py_nil(), &[py_get_attr(v_stmt.get(), "delay_seconds")], &py_kw_dict(vec![])));
																								if py_truthy(&{ let tmp49 = py_bool(!py_is(v_literal.get(), py_nil())); if !py_truthy(&tmp49) { tmp49 } else { py_unary_op("not", py_bool({ let tmp50 = py_int(1); let tmp51 = v_literal.get(); let tmp52 = py_bin_op("*", py_int(365), py_int(86400)); py_compare(tmp50.clone(), tmp51.clone()) <= 0 && py_compare(tmp51.clone(), tmp52.clone()) <= 0 })) } }) {
																									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("リマインダーの遅延は1秒〜365日にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																								}
																							}
																						} else {
																							if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "ExprStmt")))) {
																								let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
																							} else {
																								if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Log")))) {
																									if py_truthy(&py_bool(py_is(py_call(py_func_closure("normalize_level", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_normalize_level(&py_str_of(pos[0].clone())) })), &[py_get_attr_call(v_stmt.get(), py_str("level"), py_str("info"), true)], &py_kw_dict(vec![])), py_nil()))) {
																										return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("log のレベルは debug、info、warn、error のどれかです。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
																									}
																									let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
																								} else {
																									if py_truthy(&py_bool(py_is_instance(v_stmt.get(), py_module_attr("ast_nodes", "Stop")))) {
																									} else {
																										return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("知らない文です。"), py_get_attr_call(v_stmt.get(), py_str("line"), py_int(1), true)], &py_kw_dict(vec![])));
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

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_assign(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_stmt = PyCell::new(py_pos(pos, kw, 0, "stmt", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_base_type = PyCell::new(py_nil());
	let v_expected = PyCell::new(py_nil());
	let v_index_type = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_value_type = PyCell::new(py_nil());
	v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "value"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(py_is_instance(py_get_attr(v_stmt.get(), "target"), py_module_attr("ast_nodes", "Var")))) {
		v_name.set(py_get_attr(py_get_attr(v_stmt.get(), "target"), "name"));
		if py_truthy(&py_bool(!py_in(v_name.get(), v_scope.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["変数 ".to_string(), py_str_of(v_name.get()), " がありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_name.get(), v_scope.get()], &py_kw_dict(vec![]))), py_str("最初は let で宣言してください。")), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
		v_expected.set(py_index(v_scope.get(), v_name.get()));
		if py_truthy(&py_starts_with(v_expected.get(), py_str("store_"))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " 自体には代入できません。項目へ代入してください（例: ".to_string(), py_str_of(v_name.get()), ".points = 1）。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	} else {
		if py_truthy(&py_bool(py_is_instance(py_get_attr(v_stmt.get(), "target"), py_module_attr("ast_nodes", "Index")))) {
			v_base_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(py_get_attr(v_stmt.get(), "target"), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
			v_index_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(py_get_attr(v_stmt.get(), "target"), "index"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(py_eq(v_base_type.get(), py_str("record")))) {
				if py_truthy(&py_bool(!py_in(v_index_type.get(), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("辞書のキーは文字列にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
				}
			} else {
				if py_truthy(&py_bool(py_in(v_base_type.get(), py_set_of(vec![py_str("list"), py_str("unknown")])))) {
					if py_truthy(&py_bool(!py_in(v_index_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("添字は整数にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
					}
				} else {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("添字へ代入できるのは辞書とリストです。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
				}
			}
			v_expected.set(py_str("unknown"));
		} else {
			if py_truthy(&py_bool(py_is_instance(py_get_attr(v_stmt.get(), "target"), py_module_attr("ast_nodes", "Property")))) {
				v_base_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(py_get_attr(v_stmt.get(), "target"), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
				if py_truthy(&py_bool(py_eq(v_base_type.get(), py_str("record")))) {
					v_expected.set(py_str("unknown"));
				} else {
					if py_truthy(&py_unary_op("not", py_starts_with(v_base_type.get(), py_str("store_")))) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("代入できるのは変数・store の項目・辞書・リストの要素だけです。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
					} else {
						v_expected.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_stmt.get(), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
					}
				}
			} else {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("代入できるのは変数・store の項目・辞書・リストの要素だけです。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
			}
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "op"), py_str("-=")))) {
		if py_truthy(&{ let tmp1 = py_bool(!py_in(v_expected.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))); if py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("-= の両側は数値にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_nil();
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "op"), py_str("+=")))) {
		if py_truthy(&py_bool(py_eq(v_expected.get(), py_str("record")))) {
			if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("record"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("+= で辞書へ足せるのは辞書です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_nil();
		}
		if py_truthy(&py_bool(py_eq(v_expected.get(), py_str("list")))) {
			if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("list"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("+= でリストへ足せるのはリストです。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_nil();
		}
		if py_truthy(&py_bool(py_eq(v_expected.get(), py_str("string")))) {
			if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("string"), py_str("number"), py_str("boolean"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("+= で文字列へ足せるのは文字列・数値・真偽値です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_nil();
		}
		if py_truthy(&{ let tmp2 = py_bool(!py_in(v_expected.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))); if py_truthy(&tmp2) { tmp2 } else { py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("+= の両側は数値か文字列にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_nil();
	}
	if py_truthy(&{ let tmp3 = py_bool(!py_eq(v_expected.get(), py_str("unknown"))); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(!py_eq(v_value_type.get(), py_str("unknown"))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(!py_eq(v_expected.get(), v_value_type.get())) } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["代入先は".to_string(), py_str_of(py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_expected.get(), v_expected.get())), "ですが、".to_string(), py_str_of(py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_value_type.get(), v_value_type.get())), "を入れようとしています。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_permission_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 5, "line", py_missing()));
	let v_what = PyCell::new(py_pos(pos, kw, 6, "what", py_missing()));
	let v_item = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	let v_value_type = PyCell::new(py_nil());
	v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("list"), py_str("unknown")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " は権限名の並びにしてください（例: permissions manage_messages, kick_members）。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "ListLiteral")))) {
		v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
		for tmp1 in py_iter(&py_get_attr(v_expr.get(), "items")) {
			v_item.set(tmp1);
			if py_truthy(&{ let tmp2 = py_unary_op("not", py_bool(py_is_instance(v_item.get(), py_module_attr("ast_nodes", "Literal")))); if py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", py_bool(py_is_instance(py_get_attr(v_item.get(), "value"), py_type_value("str")))) } }) {
				continue;
			}
			v_name.set(py_get_attr(v_item.get(), "value"));
			if py_truthy(&py_bool(!py_in(v_name.get(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_bin_op("+", py_bin_op("+", py_string(["知らない権限 ".to_string(), py_str_of(v_name.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_name.get(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("使えるのは ")), py_join(py_str("、"), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone()))), py_str(" です。")), v_line.get()], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_in(v_name.get(), v_seen.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["権限 ".to_string(), py_str_of(v_name.get()), " が重なっています。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen.get(), v_name.get());
			if py_truthy(&{ let tmp3 = py_bool(py_eq(v_name.get(), py_str("administrator"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(!py_in(py_str("administrator"), py_get_attr(v_self.get(), "_actor_permissions"))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("administrator 権限を与えるには permission administrator の宣言が必要です。強すぎるため、必要な権限だけにしてください。"), v_line.get()], &py_kw_dict(vec![])));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_leave_guild(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_stmt = PyCell::new(py_pos(pos, kw, 0, "stmt", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_actual = PyCell::new(py_nil());
	let v_bot = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_reason = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	v_bot.set(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"));
	if py_truthy(&{ let tmp1 = py_bool(py_is(v_bot.get(), py_nil())); if py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", py_get_attr(v_bot.get(), "guild_leave")) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("leave_guild には bot 宣言の guild_leave enabled が必要です。誤退出を防ぐため、退出を使うBotだけ明示してください（既定は無効です）。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_in(v_context.get(), py_set_of(vec![py_str("function"), py_str("reminder")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("leave_guild は関数や reminder の中には書けません。退出の判断をしたハンドラやコマンドへ、明示文として直接書いてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_in(v_context.get(), py_set_of(vec![py_str("guild_leave"), py_str("disconnect"), py_str("reconnect"), py_str("ready"), py_str("schedule_global")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["on ".to_string(), py_str_of(v_context.get()), " の中では leave_guild は使えません。サーバーが決まっている場所へ書いてください。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp2 = py_bool(!py_in(v_context.get(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", v_guild_only.get()) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("leave_guild はサーバー内だけの操作です。guild_only を宣言してください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_eq(py_len(py_get_attr(v_stmt.get(), "args")), py_int(1)))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("leave_guild の後ろには対象のサーバーが必要です（例: leave_guild guild reason \"許可サーバーではありません\"）。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
	}
	v_actual.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_index(py_get_attr(v_stmt.get(), "args"), py_int(0)), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_in(v_actual.get(), py_set_of(vec![py_str("guild"), py_str("unknown")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("leave_guild の対象はサーバーにしてください（例: leave_guild guild reason \"理由\"）。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
	}
	for tmp3 in py_iter(&py_get_attr(v_stmt.get(), "options")) {
		v_key.set(tmp3);
		if py_truthy(&py_bool(!py_eq(v_key.get(), py_str("reason")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["leave_guild に ".to_string(), py_str_of(v_key.get()), " は書けません。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(!py_in(py_str("reason"), py_get_attr(v_stmt.get(), "options")))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("leave_guild には reason が必要です（例: leave_guild guild reason \"許可サーバーではありません\"）。理由は記録に残ります。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_index(py_get_attr(v_stmt.get(), "options"), py_str("reason")), v_scope.get(), v_context.get(), py_str("reason"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	v_reason.set(py_index(py_get_attr(v_stmt.get(), "options"), py_str("reason")));
	if py_truthy(&py_bool(py_is_instance(v_reason.get(), py_module_attr("ast_nodes", "Literal")))) {
		v_text.set(py_strip(py_string(py_str_of(py_get_attr(v_reason.get(), "value"))), py_nil(), 0));
		if py_truthy(&py_unary_op("not", py_bool({ let tmp4 = py_int(1); let tmp5 = py_len(v_text.get()); let tmp6 = py_int(512); py_compare(tmp4.clone(), tmp5.clone()) <= 0 && py_compare(tmp5.clone(), tmp6.clone()) <= 0 }))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("leave_guild の reason は1〜512文字にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_action(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_stmt = PyCell::new(py_pos(pos, kw, 0, "stmt", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_activity = PyCell::new(py_nil());
	let v_actual = PyCell::new(py_nil());
	let v_allowed = PyCell::new(py_nil());
	let v_allowed_options = PyCell::new(py_nil());
	let v_arg_types = PyCell::new(py_nil());
	let v_category_type = PyCell::new(py_nil());
	let v_changed = PyCell::new(py_nil());
	let v_clear_key = PyCell::new(py_nil());
	let v_durations = PyCell::new(py_nil());
	let v_enum_values = PyCell::new(py_nil());
	let v_expected = PyCell::new(py_nil());
	let v_expr = PyCell::new(py_nil());
	let v_item = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_limit = PyCell::new(py_nil());
	let v_minutes = PyCell::new(py_nil());
	let v_notice = PyCell::new(py_nil());
	let v_status = PyCell::new(py_nil());
	let v_stmt_options = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	let v_text_type = PyCell::new(py_nil());
	let v_url = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let v_value_type = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("leave_guild")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_check_leave_guild"), &[v_stmt.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		return py_nil();
	}
	let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[py_get_attr(v_stmt.get(), "kind"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![]));
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("play_soundboard_sound")))) {
		if py_truthy(&{ let tmp1 = py_bool(!py_in(py_str("speak"), v_permissions.get())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str("administrator"), v_permissions.get())) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("play_soundboard_sound には permission speak（ボイスチャンネルでの発言）か bot_permission speak の宣言も必要です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(py_in(py_get_attr(v_stmt.get(), "kind"), py_set_of(vec![py_str("mute_member"), py_str("unmute_member"), py_str("deafen_member"), py_str("undeafen_member"), py_str("move_member"), py_str("disconnect_member")])))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_voice_intent"), &[py_get_attr(v_stmt.get(), "line"), py_get_attr(v_stmt.get(), "kind")], &py_kw_dict(vec![]));
	}
	if py_truthy(&{ let tmp2 = py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("join_voice"))); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_in(py_str("listen"), py_get_attr(v_stmt.get(), "options"))) } }) {
		if py_truthy(&py_unary_op("not", { let tmp3 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp3) { tmp3 } else { py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "voice_recording") } })) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("join_voice listen には bot 宣言の voice_recording enabled が必要です。音声受信は明示opt-inのときだけ有効になります。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("start_recording")))) {
		if py_truthy(&py_unary_op("not", { let tmp4 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp4) { tmp4 } else { py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "voice_recording") } })) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("start_recording には bot 宣言の voice_recording enabled が必要です。録音は既定で無効です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_str("consent_notice"), py_get_attr(v_stmt.get(), "options")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("start_recording には consent_notice が必要です（例: start_recording consent_notice \"録音を開始します\" max_seconds 60）。参加者への告知なしに録音はできません。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(py_in(py_get_attr(v_stmt.get(), "kind"), G_CHECKER_VOICE_ACTIONS.with(|c| c.borrow().clone())))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_voice_intent"), &[py_get_attr(v_stmt.get(), "line"), py_get_attr(v_stmt.get(), "kind")], &py_kw_dict(vec![]));
		if py_truthy(&{ let tmp5 = py_bool(!py_in(v_context.get(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp5) { tmp5 } else { py_unary_op("not", v_guild_only.get()) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(py_get_attr(v_stmt.get(), "kind")), " はサーバー内だけの操作です。guild_only を宣言してください。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("set_presence")))) {
		if py_truthy(&py_bool(py_eq(v_context.get(), py_str("disconnect")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("on disconnect の中ではプレゼンスを変更できません。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
		v_status.set({ if py_truthy(&{ let tmp6 = py_get_attr(v_stmt.get(), "args"); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_is_instance(py_index(py_get_attr(v_stmt.get(), "args"), py_int(0)), py_module_attr("ast_nodes", "Literal"))) } }) { py_get_attr(py_index(py_get_attr(v_stmt.get(), "args"), py_int(0)), "value") } else { py_str("") } });
		v_activity.set({ if py_truthy(&{ let tmp7 = py_bool(py_compare(py_len(py_get_attr(v_stmt.get(), "args")), py_int(1)) > 0); if !py_truthy(&tmp7) { tmp7 } else { py_bool(py_is_instance(py_index(py_get_attr(v_stmt.get(), "args"), py_int(1)), py_module_attr("ast_nodes", "Literal"))) } }) { py_get_attr(py_index(py_get_attr(v_stmt.get(), "args"), py_int(1)), "value") } else { py_str("") } });
		v_text.set(py_str(""));
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_stmt.get(), "args")), py_int(2)) > 0)) {
			v_text_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_index(py_get_attr(v_stmt.get(), "args"), py_int(2)), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(!py_in(v_text_type.get(), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("アクティビティの文章は文字列にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_is_instance(py_index(py_get_attr(v_stmt.get(), "args"), py_int(2)), py_module_attr("ast_nodes", "Literal")))) {
				v_text.set(py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_stmt.get(), "args"), py_int(2)), "value"))));
			}
		}
		v_url.set(py_str(""));
		if py_truthy(&py_bool(py_in(py_str("url"), py_get_attr(v_stmt.get(), "options")))) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_index(py_get_attr(v_stmt.get(), "options"), py_str("url")), v_scope.get(), v_context.get(), py_str("url"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
			if py_truthy(&py_bool(py_is_instance(py_index(py_get_attr(v_stmt.get(), "options"), py_str("url")), py_module_attr("ast_nodes", "Literal")))) {
				v_url.set(py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_stmt.get(), "options"), py_str("url")), "value"))));
			}
		}
		if py_truthy(&{ if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_stmt.get(), "args")), py_int(2)) > 0)) { py_bool(py_is_instance(py_index(py_get_attr(v_stmt.get(), "args"), py_int(2)), py_module_attr("ast_nodes", "Literal"))) } else { py_bool(true) } }) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_presence_values"), &[py_string(py_str_of(v_status.get())), py_string(py_str_of(v_activity.get())), v_text.get(), v_url.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![]));
		} else {
			let _ = py_call(py_get_attr(v_self.get(), "_check_presence_values"), &[py_string(py_str_of(v_status.get())), py_string(py_str_of(v_activity.get())), py_str("x"), { let tmp9 = v_url.get(); if py_truthy(&tmp9) { tmp9 } else { { if py_truthy(&py_bool(py_eq(v_activity.get(), py_str("streaming")))) { py_str("https://example.com") } else { py_str("") } } } }, py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![]));
		}
		return py_nil();
	}
	v_arg_types.set(py_index(py_dict_of(vec![py_str("kick"), py_list_of(vec![py_str("member")]), py_str("ban"), py_list_of(vec![py_str("member")]), py_str("unban"), py_list_of(vec![py_str("user")]), py_str("timeout"), py_list_of(vec![py_str("member")]), py_str("remove_timeout"), py_list_of(vec![py_str("member")]), py_str("add_role"), py_list_of(vec![py_str("member"), py_str("role")]), py_str("remove_role"), py_list_of(vec![py_str("member"), py_str("role")]), py_str("delete_role"), py_list_of(vec![py_str("role")]), py_str("delete_channel"), py_list_of(vec![py_str("channel")]), py_str("rename_channel"), py_list_of(vec![py_str("channel"), py_str("string")]), py_str("set_topic"), py_list_of(vec![py_str("channel"), py_str("string")]), py_str("pin"), py_list_of(vec![py_str("message")]), py_str("unpin"), py_list_of(vec![py_str("message")]), py_str("delete_message"), py_list_of(vec![py_str("message")]), py_str("end_poll"), py_list_of(vec![py_str("message")]), py_str("add_reaction"), py_list_of(vec![py_str("message"), py_str("string")]), py_str("remove_reaction"), py_list_of(vec![py_str("message"), py_str("string")]), py_str("clear_reactions"), py_list_of(vec![py_str("message")]), py_str("send_dm"), py_list_of(vec![py_str("member")]), py_str("join_voice"), py_list_of(vec![py_str("channel")]), py_str("leave_voice"), py_list_of(vec![]), py_str("play"), py_list_of(vec![py_str("string")]), py_str("speak"), py_list_of(vec![py_str("string")]), py_str("pause_playback"), py_list_of(vec![]), py_str("resume_playback"), py_list_of(vec![]), py_str("stop_playback"), py_list_of(vec![]), py_str("set_nickname"), py_list_of(vec![py_str("member"), py_str("string")]), py_str("edit_role"), py_list_of(vec![py_str("role")]), py_str("edit_channel"), py_list_of(vec![py_str("channel")]), py_str("set_channel_overwrite"), py_list_of(vec![py_str("channel"), py_str("role")]), py_str("clear_channel_overwrite"), py_list_of(vec![py_str("channel"), py_str("role")]), py_str("delete_invite"), py_list_of(vec![py_str("invite")]), py_str("delete_webhook"), py_list_of(vec![py_str("webhook")]), py_str("edit_webhook"), py_list_of(vec![py_str("webhook")]), py_str("send_webhook"), py_list_of(vec![py_str("webhook")]), py_str("join_thread"), py_list_of(vec![py_str("thread")]), py_str("leave_thread"), py_list_of(vec![py_str("thread")]), py_str("add_thread_member"), py_list_of(vec![py_str("thread"), py_str("member")]), py_str("remove_thread_member"), py_list_of(vec![py_str("thread"), py_str("member")]), py_str("archive_thread"), py_list_of(vec![py_str("thread")]), py_str("unarchive_thread"), py_list_of(vec![py_str("thread")]), py_str("lock_thread"), py_list_of(vec![py_str("thread")]), py_str("unlock_thread"), py_list_of(vec![py_str("thread")]), py_str("edit_thread"), py_list_of(vec![py_str("thread")]), py_str("delete_thread"), py_list_of(vec![py_str("thread")]), py_str("add_thread_tags"), py_list_of(vec![py_str("thread"), py_str("list")]), py_str("remove_thread_tags"), py_list_of(vec![py_str("thread"), py_str("list")]), py_str("set_thread_tags"), py_list_of(vec![py_str("thread"), py_str("list")]), py_str("crosspost"), py_list_of(vec![py_str("message")]), py_str("edit_stage"), py_list_of(vec![py_str("stage_instance")]), py_str("end_stage"), py_list_of(vec![py_str("stage_instance")]), py_str("invite_speaker"), py_list_of(vec![py_str("member")]), py_str("move_to_audience"), py_list_of(vec![py_str("member")]), py_str("edit_scheduled_event"), py_list_of(vec![py_str("scheduled_event")]), py_str("delete_scheduled_event"), py_list_of(vec![py_str("scheduled_event")]), py_str("start_scheduled_event"), py_list_of(vec![py_str("scheduled_event")]), py_str("end_scheduled_event"), py_list_of(vec![py_str("scheduled_event")]), py_str("cancel_scheduled_event"), py_list_of(vec![py_str("scheduled_event")]), py_str("edit_automod_rule"), py_list_of(vec![py_str("automod_rule")]), py_str("delete_automod_rule"), py_list_of(vec![py_str("automod_rule")]), py_str("edit_guild"), py_list_of(vec![py_str("guild")]), py_str("edit_emoji"), py_list_of(vec![py_str("emoji")]), py_str("delete_emoji"), py_list_of(vec![py_str("emoji")]), py_str("edit_forum_tag"), py_list_of(vec![py_str("forum_tag")]), py_str("delete_forum_tag"), py_list_of(vec![py_str("forum_tag")]), py_str("edit_sticker"), py_list_of(vec![py_str("sticker")]), py_str("delete_sticker"), py_list_of(vec![py_str("sticker")]), py_str("edit_soundboard_sound"), py_list_of(vec![py_str("soundboard_sound")]), py_str("delete_soundboard_sound"), py_list_of(vec![py_str("soundboard_sound")]), py_str("play_soundboard_sound"), py_list_of(vec![py_str("channel"), py_str("soundboard_sound")]), py_str("mute_member"), py_list_of(vec![py_str("member")]), py_str("unmute_member"), py_list_of(vec![py_str("member")]), py_str("deafen_member"), py_list_of(vec![py_str("member")]), py_str("undeafen_member"), py_list_of(vec![py_str("member")]), py_str("move_member"), py_list_of(vec![py_str("member"), py_str("channel")]), py_str("disconnect_member"), py_list_of(vec![py_str("member")]), py_str("remove_user_reaction"), py_list_of(vec![py_str("message"), py_str("string"), py_str("member")]), py_str("clear_reaction"), py_list_of(vec![py_str("message"), py_str("string")]), py_str("edit_channel_overwrite"), py_list_of(vec![py_str("channel"), py_str("role")]), py_str("sync_channel_permissions"), py_list_of(vec![py_str("channel")]), py_str("lock_channel"), py_list_of(vec![py_str("channel")]), py_str("unlock_channel"), py_list_of(vec![py_str("channel")]), py_str("send_sticker"), py_list_of(vec![py_str("channel"), py_str("sticker")]), py_str("start_recording"), py_list_of(vec![]), py_str("stop_recording"), py_list_of(vec![])]), py_get_attr(v_stmt.get(), "kind")));
	for tmp10 in py_iter(&py_builtin("zip", &[py_get_attr(v_stmt.get(), "args"), v_arg_types.get()], &py_kw_dict(vec![]))) {
		let tmp11 = py_unpack(tmp10, 2);
		v_expr.set(tmp11[0].clone());
		v_expected.set(tmp11[1].clone());
		v_actual.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		v_allowed.set(py_set_of(vec![v_expected.get(), py_str("unknown")]));
		if py_truthy(&py_bool(py_eq(v_expected.get(), py_str("user")))) {
			let _ = py_add(v_allowed.get(), py_str("member"));
		}
		if py_truthy(&{ let tmp12 = py_bool(py_eq(v_expected.get(), py_str("member"))); if !py_truthy(&tmp12) { tmp12 } else { py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("send_dm"))) } }) {
			let _ = py_add(v_allowed.get(), py_str("user"));
		}
		if py_truthy(&py_bool(py_eq(v_expected.get(), py_str("channel")))) {
			let _ = py_add(v_allowed.get(), py_str("thread"));
		}
		if py_truthy(&{ let tmp13 = py_bool(py_eq(v_expected.get(), py_str("role"))); if !py_truthy(&tmp13) { tmp13 } else { py_bool(py_in(py_get_attr(v_stmt.get(), "kind"), py_set_of(vec![py_str("set_channel_overwrite"), py_str("clear_channel_overwrite"), py_str("edit_channel_overwrite")]))) } }) {
			let _ = py_update(v_allowed.get(), py_set_of(vec![py_str("member"), py_str("user"), py_str("mentionable")]));
		}
		if py_truthy(&{ let tmp14 = py_bool(py_eq(v_expected.get(), py_str("string"))); if !py_truthy(&tmp14) { tmp14 } else { py_bool(py_in(py_get_attr(v_stmt.get(), "kind"), py_set_of(vec![py_str("add_reaction"), py_str("remove_reaction"), py_str("clear_reaction"), py_str("remove_user_reaction")]))) } }) {
			let _ = py_add(v_allowed.get(), py_str("emoji"));
		}
		if py_truthy(&py_bool(py_eq(v_expected.get(), py_str("sticker")))) {
			let _ = py_add(v_allowed.get(), py_str("string"));
		}
		if py_truthy(&{ let tmp15 = py_bool(py_eq(v_expected.get(), py_str("channel"))); if !py_truthy(&tmp15) { tmp15 } else { py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("move_member"))) } }) {
			let _ = py_add(v_allowed.get(), py_str("none"));
		}
		if py_truthy(&{ let tmp16 = py_bool(py_eq(v_expected.get(), py_str("member"))); if !py_truthy(&tmp16) { tmp16 } else { py_bool(py_in(py_get_attr(v_stmt.get(), "kind"), py_set_of(vec![py_str("mute_member"), py_str("unmute_member"), py_str("deafen_member"), py_str("undeafen_member"), py_str("move_member"), py_str("disconnect_member"), py_str("remove_user_reaction")]))) } }) {
			let _ = py_add(v_allowed.get(), py_str("user"));
		}
		if py_truthy(&py_bool(py_eq(v_expected.get(), py_str("invite")))) {
			let _ = py_add(v_allowed.get(), py_str("string"));
		}
		if py_truthy(&py_bool(py_eq(v_expected.get(), py_str("thread")))) {
			let _ = py_add(v_allowed.get(), py_str("channel"));
		}
		if py_truthy(&py_bool(py_eq(v_expected.get(), py_str("stage_instance")))) {
			let _ = py_update(v_allowed.get(), py_set_of(vec![py_str("channel"), py_str("thread")]));
		}
		if py_truthy(&py_bool(py_eq(v_expected.get(), py_str("soundboard_sound")))) {
			let _ = py_add(v_allowed.get(), py_str("string"));
		}
		if py_truthy(&{ let tmp17 = py_bool(py_eq(v_expected.get(), py_str("member"))); if !py_truthy(&tmp17) { tmp17 } else { py_bool(py_in(py_get_attr(v_stmt.get(), "kind"), py_set_of(vec![py_str("add_thread_member"), py_str("remove_thread_member"), py_str("invite_speaker"), py_str("move_to_audience")]))) } }) {
			let _ = py_add(v_allowed.get(), py_str("user"));
		}
		if py_truthy(&py_bool(!py_in(v_actual.get(), v_allowed.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(py_get_attr(v_stmt.get(), "kind")), " の引数は".to_string(), py_str_of(py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_expected.get(), v_expected.get())), "にしてください。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(py_in(py_get_attr(v_stmt.get(), "kind"), py_set_of(vec![py_str("send_dm"), py_str("send_webhook")])))) {
		let _ = py_call(py_get_attr(v_self.get(), "_check_send_options"), &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_k = PyCell::new(py_nil());
let v_v = PyCell::new(py_nil());
for tmp2 in py_iter(&py_items(py_get_attr(v_stmt.get(), "options"))) {
	let tmp3 = py_unpack(tmp2, 2);
	v_k.set(tmp3[0].clone());
	v_v.set(tmp3[1].clone());
	if !py_truthy(&py_bool(py_in(v_k.get(), py_set_of(vec![py_str("allow_mentions"), py_str("allow_targets"), py_str("reference"), py_str("attachments"), py_str("stickers"), py_str("media_urls"), py_str("silent")])))) { continue; }
	tmp1_out.push(v_k.get());
	tmp1_out.push(v_v.get());
}
py_dict_of(tmp1_out)
}, v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![py_str("allow_reference"), py_bool(true), py_str("allow_sticker"), py_bool(!py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("send_webhook")))]));
		if py_truthy(&py_bool(!py_is(py_get_attr(v_stmt.get(), "payload"), py_nil()))) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_payload"), &[py_get_attr(v_stmt.get(), "payload"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("allow_sticker"), py_bool(!py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("send_webhook")))]));
		} else {
			if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_stmt.get(), "args")), py_int(1)) > 0)) {
				let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_index(py_get_attr(v_stmt.get(), "args"), py_int(1)), v_scope.get(), v_context.get(), py_string([py_str_of(py_get_attr(v_stmt.get(), "kind")), " の本文".to_string()].concat()), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
			}
		}
		v_stmt_options.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_k = PyCell::new(py_nil());
let v_v = PyCell::new(py_nil());
for tmp2 in py_iter(&py_items(py_get_attr(v_stmt.get(), "options"))) {
	let tmp3 = py_unpack(tmp2, 2);
	v_k.set(tmp3[0].clone());
	v_v.set(tmp3[1].clone());
	if !py_truthy(&py_bool(!py_in(v_k.get(), py_set_of(vec![py_str("allow_mentions"), py_str("allow_targets"), py_str("reference"), py_str("attachments"), py_str("stickers"), py_str("media_urls"), py_str("silent")])))) { continue; }
	tmp1_out.push(v_k.get());
	tmp1_out.push(v_v.get());
}
py_dict_of(tmp1_out)
});
	} else {
		v_stmt_options.set(py_get_attr(v_stmt.get(), "options"));
	}
	v_allowed_options.set(py_dict_get(py_dict_of(vec![py_str("kick"), py_set_of(vec![py_str("reason")]), py_str("ban"), py_set_of(vec![py_str("reason"), py_str("delete_days")]), py_str("unban"), py_set_of(vec![py_str("reason")]), py_str("timeout"), py_set_of(vec![py_str("reason"), py_str("minutes"), py_str("hours"), py_str("days")]), py_str("remove_timeout"), py_set_of(vec![py_str("reason")]), py_str("delete_role"), py_set_of(vec![py_str("reason")]), py_str("delete_channel"), py_set_of(vec![py_str("reason")]), py_str("rename_channel"), py_set_of(vec![py_str("reason")]), py_str("set_topic"), py_set_of(vec![py_str("reason")]), py_str("add_role"), py_set_of(vec![py_str("reason")]), py_str("remove_role"), py_set_of(vec![py_str("reason")]), py_str("delete_message"), py_set_of(vec![py_str("delay")]), py_str("play"), py_set_of(vec![py_str("volume"), py_str("loop")]), py_str("speak"), py_set_of(vec![py_str("speaker"), py_str("rate"), py_str("volume")]), py_str("set_nickname"), py_set_of(vec![py_str("reason")]), py_str("edit_role"), py_set_of(vec![py_str("name"), py_str("color"), py_str("position"), py_str("hoist"), py_str("mentionable"), py_str("permissions"), py_str("reason")]), py_str("edit_channel"), py_set_of(vec![py_str("name"), py_str("topic"), py_str("category"), py_str("position"), py_str("slowmode"), py_str("nsfw"), py_str("reason"), py_str("default_sort_order"), py_str("default_layout"), py_str("require_tag"), py_str("default_thread_slowmode"), py_str("default_reaction_emoji")]), py_str("set_channel_overwrite"), py_set_of(vec![py_str("allow"), py_str("deny"), py_str("reason")]), py_str("clear_channel_overwrite"), py_set_of(vec![py_str("reason")]), py_str("delete_invite"), py_set_of(vec![py_str("reason")]), py_str("delete_webhook"), py_set_of(vec![py_str("reason")]), py_str("edit_webhook"), py_set_of(vec![py_str("name"), py_str("reason")]), py_str("send_webhook"), py_set_of(vec![py_str("username"), py_str("avatar_url")]), py_str("join_thread"), py_set_of(vec![py_str("reason")]), py_str("leave_thread"), py_set_of(vec![py_str("reason")]), py_str("add_thread_member"), py_set_of(vec![py_str("reason")]), py_str("remove_thread_member"), py_set_of(vec![py_str("reason")]), py_str("archive_thread"), py_set_of(vec![py_str("reason")]), py_str("unarchive_thread"), py_set_of(vec![py_str("reason")]), py_str("lock_thread"), py_set_of(vec![py_str("reason")]), py_str("unlock_thread"), py_set_of(vec![py_str("reason")]), py_str("edit_thread"), py_set_of(vec![py_str("name"), py_str("archived"), py_str("locked"), py_str("invitable"), py_str("pinned"), py_str("slowmode"), py_str("auto_archive_minutes"), py_str("tags"), py_str("reason")]), py_str("delete_thread"), py_set_of(vec![py_str("reason")]), py_str("add_thread_tags"), py_set_of(vec![py_str("reason")]), py_str("remove_thread_tags"), py_set_of(vec![py_str("reason")]), py_str("set_thread_tags"), py_set_of(vec![py_str("reason")]), py_str("crosspost"), py_set_of(vec![py_str("reason")]), py_str("edit_stage"), py_set_of(vec![py_str("topic"), py_str("privacy"), py_str("reason")]), py_str("end_stage"), py_set_of(vec![py_str("reason")]), py_str("invite_speaker"), py_set_of(vec![py_str("reason")]), py_str("move_to_audience"), py_set_of(vec![py_str("reason")]), py_str("edit_scheduled_event"), py_set_of(vec![py_str("name"), py_str("description"), py_str("channel"), py_str("location"), py_str("start_at"), py_str("end_at"), py_str("entity_type"), py_str("privacy"), py_str("image"), py_str("clear_image"), py_str("reason")]), py_str("delete_scheduled_event"), py_set_of(vec![py_str("reason")]), py_str("start_scheduled_event"), py_set_of(vec![py_str("reason")]), py_str("end_scheduled_event"), py_set_of(vec![py_str("reason")]), py_str("cancel_scheduled_event"), py_set_of(vec![py_str("reason")]), py_str("edit_automod_rule"), py_set_of(vec![py_str("name"), py_str("enabled"), py_str("keywords"), py_str("regex_patterns"), py_str("presets"), py_str("allow_list"), py_str("mention_limit"), py_str("mention_raid_protection"), py_str("actions"), py_str("alert_channel"), py_str("timeout_minutes"), py_str("custom_message"), py_str("exempt_roles"), py_str("exempt_channels"), py_str("event_type"), py_str("reason")]), py_str("delete_automod_rule"), py_set_of(vec![py_str("reason")]), py_str("edit_guild"), py_set_of(vec![py_str("name"), py_str("description"), py_str("icon"), py_str("banner"), py_str("clear_icon"), py_str("clear_banner"), py_str("splash"), py_str("discovery_splash"), py_str("clear_splash"), py_str("clear_discovery_splash"), py_str("system_channel_flags"), py_str("afk_channel"), py_str("afk_timeout"), py_str("system_channel"), py_str("rules_channel"), py_str("public_updates_channel"), py_str("preferred_locale"), py_str("verification_level"), py_str("default_notifications"), py_str("explicit_content_filter"), py_str("premium_progress_bar"), py_str("reason")]), py_str("edit_emoji"), py_set_of(vec![py_str("name"), py_str("roles"), py_str("reason")]), py_str("delete_emoji"), py_set_of(vec![py_str("reason")]), py_str("edit_sticker"), py_set_of(vec![py_str("name"), py_str("description"), py_str("emoji"), py_str("reason")]), py_str("delete_sticker"), py_set_of(vec![py_str("reason")]), py_str("edit_soundboard_sound"), py_set_of(vec![py_str("name"), py_str("volume"), py_str("emoji"), py_str("reason")]), py_str("delete_soundboard_sound"), py_set_of(vec![py_str("reason")]), py_str("edit_forum_tag"), py_set_of(vec![py_str("name"), py_str("emoji"), py_str("moderated"), py_str("reason")]), py_str("delete_forum_tag"), py_set_of(vec![py_str("reason")]), py_str("play_soundboard_sound"), py_set_of(vec![py_str("reason")]), py_str("join_voice"), py_set_of(vec![py_str("listen"), py_str("reason")]), py_str("mute_member"), py_set_of(vec![py_str("reason")]), py_str("unmute_member"), py_set_of(vec![py_str("reason")]), py_str("deafen_member"), py_set_of(vec![py_str("reason")]), py_str("undeafen_member"), py_set_of(vec![py_str("reason")]), py_str("move_member"), py_set_of(vec![py_str("reason")]), py_str("disconnect_member"), py_set_of(vec![py_str("reason")]), py_str("edit_channel_overwrite"), py_set_of(vec![py_str("allow"), py_str("deny"), py_str("neutral"), py_str("reason")]), py_str("sync_channel_permissions"), py_set_of(vec![py_str("reason")]), py_str("lock_channel"), py_set_of(vec![py_str("reason")]), py_str("unlock_channel"), py_set_of(vec![py_str("reason")]), py_str("start_recording"), py_set_of(vec![py_str("consent_notice"), py_str("notice_channel"), py_str("max_seconds"), py_str("language"), py_str("transcribe"), py_str("keep_recording")]), py_str("stop_recording"), py_set_of(vec![py_str("transcribe"), py_str("keep_recording")])]), py_get_attr(v_stmt.get(), "kind"), py_builtin("set", &[], &py_kw_dict(vec![]))));
	if py_truthy(&py_bool(py_in(py_get_attr(v_stmt.get(), "kind"), py_set_of(vec![py_str("edit_role"), py_str("edit_channel"), py_str("edit_webhook"), py_str("edit_thread"), py_str("edit_stage"), py_str("edit_scheduled_event"), py_str("edit_automod_rule"), py_str("edit_guild"), py_str("edit_emoji"), py_str("edit_sticker"), py_str("edit_soundboard_sound"), py_str("edit_forum_tag")])))) {
		v_changed.set(py_bin_op("-", py_builtin("set", &[v_stmt_options.get()], &py_kw_dict(vec![])), py_set_of(vec![py_str("reason")])));
		if py_truthy(&py_unary_op("not", v_changed.get())) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(py_get_attr(v_stmt.get(), "kind")), " には変更する項目が必要です（例: edit_role role name \"新しい名前\"）。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("edit_scheduled_event")))) {
		if py_truthy(&{ let tmp18 = py_bool(py_in(py_str("image"), v_stmt_options.get())); if !py_truthy(&tmp18) { tmp18 } else { py_bool(py_in(py_str("clear_image"), v_stmt_options.get())) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("image と clear_image は同時に指定できません。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("edit_guild")))) {
		for tmp19 in py_iter(&py_tuple_of(vec![py_tuple_of(vec![py_str("icon"), py_str("clear_icon")]), py_tuple_of(vec![py_str("banner"), py_str("clear_banner")]), py_tuple_of(vec![py_str("splash"), py_str("clear_splash")]), py_tuple_of(vec![py_str("discovery_splash"), py_str("clear_discovery_splash")])])) {
			let tmp20 = py_unpack(tmp19, 2);
			v_key.set(tmp20[0].clone());
			v_clear_key.set(tmp20[1].clone());
			if py_truthy(&{ let tmp21 = py_bool(py_in(v_key.get(), v_stmt_options.get())); if !py_truthy(&tmp21) { tmp21 } else { py_bool(py_in(v_clear_key.get(), v_stmt_options.get())) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " と ".to_string(), py_str_of(v_clear_key.get()), " は同時に指定できません。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
			}
		}
	}
	if py_truthy(&{ let tmp22 = py_bool(py_in(py_get_attr(v_stmt.get(), "kind"), py_set_of(vec![py_str("add_thread_tags"), py_str("remove_thread_tags"), py_str("set_thread_tags")]))); if !py_truthy(&tmp22) { tmp22 } else { py_bool(py_compare(py_len(py_get_attr(v_stmt.get(), "args")), py_int(1)) > 0) } }) {
		let _ = py_call(py_get_attr(v_self.get(), "_check_string_list_literal"), &[py_str("tags"), py_index(py_get_attr(v_stmt.get(), "args"), py_int(1)), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![]));
	}
	if py_truthy(&{ let tmp23 = py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("set_channel_overwrite"))); if !py_truthy(&tmp23) { tmp23 } else { py_unary_op("not", py_bin_op("&", py_set_of(vec![py_str("allow"), py_str("deny")]), py_builtin("set", &[v_stmt_options.get()], &py_kw_dict(vec![])))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("set_channel_overwrite には allow か deny が必要です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
	}
	for tmp24 in py_iter(&py_items(v_stmt_options.get())) {
		let tmp25 = py_unpack(tmp24, 2);
		v_key.set(tmp25[0].clone());
		v_expr.set(tmp25[1].clone());
		if py_truthy(&py_bool(!py_in(v_key.get(), v_allowed_options.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(py_get_attr(v_stmt.get(), "kind")), " に ".to_string(), py_str_of(v_key.get()), " は書けません。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(v_key.get(), py_str("reason")))) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), py_str("reason"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
			if py_truthy(&{ let tmp26 = py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp26) { tmp26 } else { py_bool(py_compare(py_len(py_string(py_str_of(py_get_attr(v_expr.get(), "value")))), py_int(512)) > 0) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reason は512文字以内にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
			}
		} else {
			if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("loop"), py_str("clear_icon"), py_str("clear_banner"), py_str("clear_image"), py_str("clear_splash"), py_str("clear_discovery_splash"), py_str("listen"), py_str("transcribe"), py_str("keep_recording")])))) {
				continue;
			} else {
				if py_truthy(&py_bool(py_eq(v_key.get(), py_str("system_channel_flags")))) {
					let _ = py_call(py_get_attr(v_self.get(), "_check_string_list_literal"), &[v_key.get(), v_expr.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![]));
					if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "ListLiteral")))) {
						for tmp27 in py_iter(&py_get_attr(v_expr.get(), "items")) {
							v_item.set(tmp27);
							if py_truthy(&{ let tmp28 = py_bool(py_is_instance(v_item.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp28) { tmp28 } else { py_bool(!py_in(py_string(py_str_of(py_get_attr(v_item.get(), "value"))), G_COMMANDS_SYSTEM_CHANNEL_FLAGS.with(|c| c.borrow().clone()))) } }) {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_str("system_channel_flags は "), py_join(py_str("、"), py_builtin("sorted", &[G_COMMANDS_SYSTEM_CHANNEL_FLAGS.with(|c| c.borrow().clone())], &py_kw_dict(vec![])))), py_str(" のどれかにしてください。")), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
							}
						}
					}
					let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
				} else {
					if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("permissions"), py_str("allow"), py_str("deny"), py_str("neutral")])))) {
						let _ = py_call(py_get_attr(v_self.get(), "_check_permission_list"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_stmt.get(), "line"), v_key.get()], &py_kw_dict(vec![]));
					} else {
						if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("name"), py_str("color"), py_str("topic"), py_str("username"), py_str("avatar_url"), py_str("description"), py_str("location"), py_str("start_at"), py_str("end_at"), py_str("entity_type"), py_str("privacy"), py_str("custom_message"), py_str("event_type"), py_str("trigger_type"), py_str("icon"), py_str("banner"), py_str("preferred_locale"), py_str("verification_level"), py_str("default_notifications"), py_str("explicit_content_filter"), py_str("emoji"), py_str("consent_notice"), py_str("language"), py_str("image"), py_str("splash"), py_str("discovery_splash"), py_str("default_sort_order"), py_str("default_layout"), py_str("default_reaction_emoji")])))) {
							let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_key.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
							if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal")))) {
								v_text.set(py_string(py_str_of(py_get_attr(v_expr.get(), "value"))));
								if py_truthy(&{ let tmp29 = py_bool(py_eq(v_key.get(), py_str("color"))); if !py_truthy(&tmp29) { tmp29 } else { py_unary_op("not", py_call(py_module_attr("re", "fullmatch"), &[py_str("#[0-9A-Fa-f]{6}"), v_text.get()], &py_kw_dict(vec![]))) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("color は #RRGGBB の形で書いてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&{ let tmp30 = py_bool(py_eq(v_key.get(), py_str("name"))); if !py_truthy(&tmp30) { tmp30 } else { py_unary_op("not", py_bool({ let tmp31 = py_int(1); let tmp32 = py_len(py_strip(v_text.get(), py_nil(), 0)); let tmp33 = py_int(100); py_compare(tmp31.clone(), tmp32.clone()) <= 0 && py_compare(tmp32.clone(), tmp33.clone()) <= 0 })) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("name は1〜100文字にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&{ let tmp34 = py_bool(py_eq(v_key.get(), py_str("topic"))); if !py_truthy(&tmp34) { tmp34 } else { py_bool(py_compare(py_len(v_text.get()), py_int(1024)) > 0) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("topic は1024文字以内にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&{ let tmp35 = py_bool(py_eq(v_key.get(), py_str("username"))); if !py_truthy(&tmp35) { tmp35 } else { py_unary_op("not", py_bool({ let tmp36 = py_int(1); let tmp37 = py_len(py_strip(v_text.get(), py_nil(), 0)); let tmp38 = py_int(80); py_compare(tmp36.clone(), tmp37.clone()) <= 0 && py_compare(tmp37.clone(), tmp38.clone()) <= 0 })) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("username は1〜80文字にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&{ let tmp39 = py_bool(py_eq(v_key.get(), py_str("avatar_url"))); if !py_truthy(&tmp39) { tmp39 } else { py_unary_op("not", py_starts_with(v_text.get(), py_str("https://"))) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("avatar_url は https のURLにしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
								v_enum_values.set(py_dict_get(py_dict_of(vec![py_str("entity_type"), G_COMMANDS_SCHEDULED_EVENT_ENTITY_TYPES.with(|c| c.borrow().clone()), py_str("privacy"), py_bin_op("|", G_COMMANDS_SCHEDULED_EVENT_PRIVACY_LEVELS.with(|c| c.borrow().clone()), G_COMMANDS_STAGE_PRIVACY_LEVELS.with(|c| c.borrow().clone())), py_str("event_type"), G_COMMANDS_AUTOMOD_EVENT_TYPES.with(|c| c.borrow().clone()), py_str("trigger_type"), G_COMMANDS_AUTOMOD_TRIGGER_TYPES.with(|c| c.borrow().clone()), py_str("verification_level"), G_COMMANDS_GUILD_VERIFICATION_LEVELS.with(|c| c.borrow().clone()), py_str("default_notifications"), G_COMMANDS_GUILD_NOTIFICATION_LEVELS.with(|c| c.borrow().clone()), py_str("explicit_content_filter"), G_COMMANDS_GUILD_CONTENT_FILTERS.with(|c| c.borrow().clone()), py_str("default_sort_order"), G_COMMANDS_FORUM_SORT_ORDERS.with(|c| c.borrow().clone()), py_str("default_layout"), G_COMMANDS_FORUM_LAYOUTS.with(|c| c.borrow().clone())]), v_key.get(), py_nil()));
								if py_truthy(&{ let tmp40 = py_bool(!py_is(v_enum_values.get(), py_nil())); if !py_truthy(&tmp40) { tmp40 } else { py_bool(!py_in(v_text.get(), v_enum_values.get())) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string([py_str_of(v_key.get()), " は ".to_string()].concat()), py_join(py_str("、"), py_builtin("sorted", &[v_enum_values.get()], &py_kw_dict(vec![])))), py_str(" のどれかにしてください。")), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("start_at"), py_str("end_at")])))) {
									let _ = py_call(py_get_attr(v_self.get(), "_check_datetime_text"), &[v_text.get(), py_get_attr(v_stmt.get(), "line"), v_key.get()], &py_kw_dict(vec![]));
								}
								if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("icon"), py_str("banner"), py_str("image"), py_str("splash"), py_str("discovery_splash")])))) {
									let _ = py_call(py_get_attr(v_self.get(), "_check_asset_path"), &[v_text.get(), py_get_attr(v_stmt.get(), "line"), v_key.get(), py_set_of(vec![py_str(".png"), py_str(".jpg"), py_str(".jpeg"), py_str(".gif"), py_str(".webp")])], &py_kw_dict(vec![]));
								}
								if py_truthy(&{ let tmp41 = py_bool(py_eq(v_key.get(), py_str("description"))); if !py_truthy(&tmp41) { tmp41 } else { py_bool(py_compare(py_len(v_text.get()), py_int(1000)) > 0) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("description は1000文字以内にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&{ let tmp42 = py_bool(py_eq(v_key.get(), py_str("location"))); if !py_truthy(&tmp42) { tmp42 } else { py_bool(py_compare(py_len(v_text.get()), py_int(100)) > 0) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("location は100文字以内にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&{ let tmp43 = py_bool(py_eq(v_key.get(), py_str("custom_message"))); if !py_truthy(&tmp43) { tmp43 } else { py_bool(py_compare(py_len(v_text.get()), py_int(150)) > 0) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("custom_message は150文字以内にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&{ let tmp44 = py_bool(py_eq(v_key.get(), py_str("preferred_locale"))); if !py_truthy(&tmp44) { tmp44 } else { py_bool(!py_in(v_text.get(), G_COMMANDS_LOCALES.with(|c| c.borrow().clone()))) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("preferred_locale は ja や en-US のようなロケールにしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
							}
						} else {
							if py_truthy(&py_bool(py_eq(v_key.get(), py_str("category")))) {
								v_category_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
								if py_truthy(&py_bool(!py_in(v_category_type.get(), py_set_of(vec![py_str("channel"), py_str("string"), py_str("none"), py_str("unknown")])))) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("category にはカテゴリチャンネルか none が必要です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
								}
							} else {
								if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("tags"), py_str("keywords"), py_str("regex_patterns"), py_str("presets"), py_str("allow_list"), py_str("actions"), py_str("exempt_roles"), py_str("exempt_channels"), py_str("roles")])))) {
									v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
									if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("list"), py_str("unknown")])))) {
										return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " はリストにしてください（例: ".to_string(), py_str_of(v_key.get()), " [\"a\"]）。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
									}
									let _ = py_call(py_get_attr(v_self.get(), "_check_string_list_literal"), &[v_key.get(), v_expr.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![]));
								} else {
									if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("channel"), py_str("alert_channel"), py_str("afk_channel"), py_str("system_channel"), py_str("rules_channel"), py_str("public_updates_channel"), py_str("notice_channel")])))) {
										v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
										if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("channel"), py_str("thread"), py_str("none"), py_str("unknown")])))) {
											return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " にはチャンネルか none が必要です。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
										}
									} else {
										if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("hoist"), py_str("mentionable"), py_str("nsfw"), py_str("archived"), py_str("locked"), py_str("invitable"), py_str("pinned"), py_str("enabled"), py_str("mention_raid_protection"), py_str("premium_progress_bar"), py_str("require_tag"), py_str("moderated")])))) {
											v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
											if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("boolean"), py_str("unknown")])))) {
												return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " は true か false にしてください。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
											}
										} else {
											v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
											if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
												return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " は数値にしてください。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
											}
											if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal")))) {
												v_value.set(py_get_attr(v_expr.get(), "value"));
												if py_truthy(&{ let tmp45 = py_bool(py_eq(v_key.get(), py_str("delete_days"))); if !py_truthy(&tmp45) { tmp45 } else { py_unary_op("not", { let tmp46 = py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![]))); if !py_truthy(&tmp46) { tmp46 } else { py_bool({ let tmp47 = py_int(0); let tmp48 = v_value.get(); let tmp49 = py_int(7); py_compare(tmp47.clone(), tmp48.clone()) <= 0 && py_compare(tmp48.clone(), tmp49.clone()) <= 0 }) } }) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("delete_days は0〜7の整数にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp50 = py_bool(py_eq(v_key.get(), py_str("volume"))); if !py_truthy(&tmp50) { tmp50 } else { py_unary_op("not", py_bool({ let tmp51 = py_int(0); let tmp52 = v_value.get(); let tmp53 = py_int(2); py_compare(tmp51.clone(), tmp52.clone()) <= 0 && py_compare(tmp52.clone(), tmp53.clone()) <= 0 })) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("volume は0〜2にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp54 = py_bool(py_eq(v_key.get(), py_str("rate"))); if !py_truthy(&tmp54) { tmp54 } else { py_unary_op("not", py_bool({ let tmp55 = py_float(0.5); let tmp56 = v_value.get(); let tmp57 = py_int(2); py_compare(tmp55.clone(), tmp56.clone()) <= 0 && py_compare(tmp56.clone(), tmp57.clone()) <= 0 })) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("rate は0.5〜2にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp58 = py_bool(py_eq(v_key.get(), py_str("speaker"))); if !py_truthy(&tmp58) { tmp58 } else { py_unary_op("not", { let tmp59 = py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![]))); if !py_truthy(&tmp59) { tmp59 } else { py_bool({ let tmp60 = py_int(0); let tmp61 = v_value.get(); let tmp62 = py_int(10000); py_compare(tmp60.clone(), tmp61.clone()) <= 0 && py_compare(tmp61.clone(), tmp62.clone()) <= 0 }) } }) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("speaker は0〜10000の整数にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp63 = py_bool(py_eq(v_key.get(), py_str("delay"))); if !py_truthy(&tmp63) { tmp63 } else { py_unary_op("not", py_bool({ let tmp64 = py_int(0); let tmp65 = v_value.get(); let tmp66 = py_int(3600); py_compare(tmp64.clone(), tmp65.clone()) <= 0 && py_compare(tmp65.clone(), tmp66.clone()) <= 0 })) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("delay は0〜3600秒にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp67 = py_bool(py_eq(v_key.get(), py_str("position"))); if !py_truthy(&tmp67) { tmp67 } else { py_unary_op("not", { let tmp68 = py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![]))); if !py_truthy(&tmp68) { tmp68 } else { py_bool({ let tmp69 = py_int(0); let tmp70 = v_value.get(); let tmp71 = py_int(1000); py_compare(tmp69.clone(), tmp70.clone()) <= 0 && py_compare(tmp70.clone(), tmp71.clone()) <= 0 }) } }) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("position は0〜1000の整数にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp72 = py_bool(py_eq(v_key.get(), py_str("default_thread_slowmode"))); if !py_truthy(&tmp72) { tmp72 } else { py_unary_op("not", { let tmp73 = py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![]))); if !py_truthy(&tmp73) { tmp73 } else { py_bool({ let tmp74 = py_int(0); let tmp75 = v_value.get(); let tmp76 = py_int(21600); py_compare(tmp74.clone(), tmp75.clone()) <= 0 && py_compare(tmp75.clone(), tmp76.clone()) <= 0 }) } }) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default_thread_slowmode は0〜21600秒の整数にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp77 = py_bool(py_eq(v_key.get(), py_str("slowmode"))); if !py_truthy(&tmp77) { tmp77 } else { py_unary_op("not", { let tmp78 = py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![]))); if !py_truthy(&tmp78) { tmp78 } else { py_bool({ let tmp79 = py_int(0); let tmp80 = v_value.get(); let tmp81 = py_int(21600); py_compare(tmp79.clone(), tmp80.clone()) <= 0 && py_compare(tmp80.clone(), tmp81.clone()) <= 0 }) } }) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("slowmode は0〜21600秒の整数にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp82 = py_bool(py_eq(v_key.get(), py_str("auto_archive_minutes"))); if !py_truthy(&tmp82) { tmp82 } else { py_bool(!py_in(v_value.get(), G_COMMANDS_THREAD_AUTO_ARCHIVE_MINUTES.with(|c| c.borrow().clone()))) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("auto_archive_minutes は60、1440、4320、10080のどれかにしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp83 = py_bool(py_eq(v_key.get(), py_str("mention_limit"))); if !py_truthy(&tmp83) { tmp83 } else { py_unary_op("not", { let tmp84 = py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![]))); if !py_truthy(&tmp84) { tmp84 } else { py_bool({ let tmp85 = py_int(1); let tmp86 = v_value.get(); let tmp87 = py_int(50); py_compare(tmp85.clone(), tmp86.clone()) <= 0 && py_compare(tmp86.clone(), tmp87.clone()) <= 0 }) } }) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("mention_limit は1〜50の整数にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp88 = py_bool(py_eq(v_key.get(), py_str("timeout_minutes"))); if !py_truthy(&tmp88) { tmp88 } else { py_unary_op("not", { let tmp89 = py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![]))); if !py_truthy(&tmp89) { tmp89 } else { py_bool({ let tmp90 = py_int(1); let tmp91 = v_value.get(); let tmp92 = py_int(40320); py_compare(tmp90.clone(), tmp91.clone()) <= 0 && py_compare(tmp91.clone(), tmp92.clone()) <= 0 }) } }) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("timeout_minutes は1〜40320の整数にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp93 = py_bool(py_eq(v_key.get(), py_str("afk_timeout"))); if !py_truthy(&tmp93) { tmp93 } else { py_bool(!py_in(v_value.get(), py_set_of(vec![py_int(60), py_int(300), py_int(900), py_int(1800), py_int(3600)]))) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("afk_timeout は60、300、900、1800、3600のどれかにしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp94 = py_bool(py_eq(v_key.get(), py_str("max_seconds"))); if !py_truthy(&tmp94) { tmp94 } else { py_unary_op("not", { let tmp95 = py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![]))); if !py_truthy(&tmp95) { tmp95 } else { py_bool({ let tmp96 = py_int(1); let tmp97 = v_value.get(); let tmp98 = py_int(600); py_compare(tmp96.clone(), tmp97.clone()) <= 0 && py_compare(tmp97.clone(), tmp98.clone()) <= 0 }) } }) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("max_seconds は1〜600の整数にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
												}
												if py_truthy(&{ let tmp99 = py_bool(py_eq(v_key.get(), py_str("volume"))); if !py_truthy(&tmp99) { tmp99 } else { { let tmp100 = py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("edit_soundboard_sound"))); if !py_truthy(&tmp100) { tmp100 } else { py_unary_op("not", py_bool({ let tmp101 = py_int(0); let tmp102 = v_value.get(); let tmp103 = py_int(1); py_compare(tmp101.clone(), tmp102.clone()) <= 0 && py_compare(tmp102.clone(), tmp103.clone()) <= 0 })) } } } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("サウンドボードの volume は0〜1にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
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
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("start_recording")))) {
		v_notice.set(py_dict_get(py_get_attr(v_stmt.get(), "options"), py_str("consent_notice"), py_nil()));
		if py_truthy(&{ let tmp104 = py_bool(py_is_instance(v_notice.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp104) { tmp104 } else { py_unary_op("not", py_bool({ let tmp105 = py_int(1); let tmp106 = py_len(py_strip(py_string(py_str_of(py_get_attr(v_notice.get(), "value"))), py_nil(), 0)); let tmp107 = py_int(500); py_compare(tmp105.clone(), tmp106.clone()) <= 0 && py_compare(tmp106.clone(), tmp107.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("consent_notice は1〜500文字にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&{ let tmp108 = py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("edit_channel_overwrite"))); if !py_truthy(&tmp108) { tmp108 } else { py_unary_op("not", py_bin_op("&", py_set_of(vec![py_str("allow"), py_str("deny"), py_str("neutral")]), py_builtin("set", &[v_stmt_options.get()], &py_kw_dict(vec![])))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("edit_channel_overwrite には allow、deny、neutral のどれかが必要です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp109 = py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("set_nickname"))); if !py_truthy(&tmp109) { tmp109 } else { py_bool(py_compare(py_len(py_get_attr(v_stmt.get(), "args")), py_int(1)) > 0) } }) {
		v_expr.set(py_index(py_get_attr(v_stmt.get(), "args"), py_int(1)));
		if py_truthy(&{ let tmp110 = py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp110) { tmp110 } else { py_bool(py_compare(py_len(py_string(py_str_of(py_get_attr(v_expr.get(), "value")))), py_int(32)) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ニックネームは32文字以内にしてください（空文字で元に戻ります）。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&{ let tmp111 = py_bool(py_in(py_get_attr(v_stmt.get(), "kind"), py_set_of(vec![py_str("play"), py_str("speak")]))); if !py_truthy(&tmp111) { tmp111 } else { py_get_attr(v_stmt.get(), "args") } }) {
		v_expr.set(py_index(py_get_attr(v_stmt.get(), "args"), py_int(0)));
		if py_truthy(&{ let tmp112 = py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp112) { tmp112 } else { py_bool(py_is_instance(py_get_attr(v_expr.get(), "value"), py_type_value("str"))) } }) {
			v_text.set(py_get_attr(v_expr.get(), "value"));
			if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("play")))) {
				let _ = py_call(py_get_attr(v_self.get(), "_check_audio_path"), &[v_text.get(), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![]));
			} else {
				if py_truthy(&{ let tmp113 = py_bool(py_compare(py_len(v_text.get()), { if py_truthy(&py_get_attr(py_get_attr(v_self.get(), "program"), "bot")) { py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "speech_max_chars") } else { py_int(200) } }) > 0); if !py_truthy(&tmp113) { tmp113 } else { { let tmp114 = py_unary_op("not", py_get_attr(py_get_attr(v_self.get(), "program"), "bot")); if py_truthy(&tmp114) { tmp114 } else { py_bool(py_eq(py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "speech_on_exceed"), py_str("error"))) } } } }) {
					v_limit.set({ if py_truthy(&py_get_attr(py_get_attr(v_self.get(), "program"), "bot")) { py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "speech_max_chars") } else { py_int(200) } });
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["speak の文章は".to_string(), py_str_of(v_limit.get()), "文字以内にしてください。上限は bot 宣言の speech { max_chars 数値 } で変えられ、on_exceed split / truncate も選べます。".to_string()].concat()), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
				}
			}
		}
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_stmt.get(), "kind"), py_str("timeout")))) {
		v_durations.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_key = PyCell::new(py_nil());
for tmp2 in py_iter(&py_tuple_of(vec![py_str("minutes"), py_str("hours"), py_str("days")])) {
	v_key.set(tmp2);
	if !py_truthy(&py_bool(py_in(v_key.get(), py_get_attr(v_stmt.get(), "options")))) { continue; }
	tmp1_out.push(v_key.get());
}
py_list_of(tmp1_out)
});
		if py_truthy(&py_bool(!py_eq(py_len(v_durations.get()), py_int(1)))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("timeout には minutes、hours、days のどれか1つが必要です。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
		}
		v_key.set(py_index(v_durations.get(), py_int(0)));
		v_expr.set(py_index(py_get_attr(v_stmt.get(), "options"), v_key.get()));
		if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal")))) {
			v_minutes.set(py_bin_op("*", py_builtin("float", &[py_get_attr(v_expr.get(), "value")], &py_kw_dict(vec![])), py_index(py_dict_of(vec![py_str("minutes"), py_int(1), py_str("hours"), py_int(60), py_str("days"), py_int(1440)]), v_key.get())));
			if py_truthy(&py_unary_op("not", py_bool({ let tmp115 = py_int(1); let tmp116 = v_minutes.get(); let tmp117 = py_int(40320); py_compare(tmp115.clone(), tmp116.clone()) <= 0 && py_compare(tmp116.clone(), tmp117.clone()) <= 0 }))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("timeout は1分〜28日にしてください。"), py_get_attr(v_stmt.get(), "line")], &py_kw_dict(vec![])));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_datetime_text(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_text = PyCell::new(py_pos(pos, kw, 0, "text", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v_what = PyCell::new(py_pos(pos, kw, 2, "what", py_missing()));
	let v_datetime = PyCell::new(py_nil());
	let v_normalized = PyCell::new(py_nil());
	let v_parsed = PyCell::new(py_nil());
	v_datetime.set(py_type_value("datetime"));
	v_normalized.set(py_strip(v_text.get(), py_nil(), 0));
	if py_truthy(&py_ends_with(v_normalized.get(), py_str("Z"))) {
		v_normalized.set(py_bin_op("+", py_slice(v_normalized.get(), py_nil(), py_unary_op("-", py_int(1)), py_nil()), py_str("+00:00")));
	}
	let tmp1_v_datetime = v_datetime.clone();
	let tmp2_v_normalized = v_normalized.clone();
	let tmp3_v_parsed = v_parsed.clone();
	let tmp4_v_line = v_line.clone();
	let tmp5_v_self = v_self.clone();
	let tmp6_v_what = v_what.clone();
	let (tmp7, tmp8) = py_try(
		move || -> (String, PyValue) {
	let v_datetime = tmp1_v_datetime;
	let v_normalized = tmp2_v_normalized;
	let v_parsed = tmp3_v_parsed;
	v_parsed.set(py_call(py_get_attr(v_datetime.get(), "fromisoformat"), &[v_normalized.get()], &py_kw_dict(vec![])));
	("".to_string(), py_nil())
},
		vec![PyHandler { types: vec!["ValueError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_line = tmp4_v_line.clone();
	let v_self = tmp5_v_self.clone();
	let v_what = tmp6_v_what.clone();
	let v__exc = PyCell::new(v__exc);
	return ("".to_string(), py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " は ISO 8601 の日時にしてください（例: \"2026-12-24T19:00:00+09:00\"）。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![]))));
}) }],
		None);
	if tmp7 == "return" { return tmp8; }
	let _ = tmp8;
	if py_truthy(&py_bool(py_is(py_get_attr(v_parsed.get(), "tzinfo"), py_nil()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " にはタイムゾーンが必要です（例: \"2026-12-24T19:00:00+09:00\"）。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_asset_path(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_text = PyCell::new(py_pos(pos, kw, 0, "text", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v_what = PyCell::new(py_pos(pos, kw, 2, "what", py_missing()));
	let v_extensions = PyCell::new(py_pos(pos, kw, 3, "extensions", py_missing()));
	let v_suffix = PyCell::new(py_nil());
	if py_truthy(&{ let tmp1 = py_bool(py_in(py_str("://"), v_text.get())); if py_truthy(&tmp1) { tmp1 } else { py_starts_with(v_text.get(), py_tuple_of(vec![py_str("http:"), py_str("https:")])) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " ではURLを使えません。Botフォルダへ置いたファイルの相対パスを指定してください。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp2 = py_starts_with(v_text.get(), py_tuple_of(vec![py_str("/"), py_str("~")])); if py_truthy(&tmp2) { tmp2 } else { py_bool(py_in(py_str(".."), py_split(v_text.get(), py_str("/"), py_nil(), "split"))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " のパスはBotフォルダ内の相対パスにしてください（例: assets/icon.png）。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
	}
	v_suffix.set({ if py_truthy(&py_bool(py_in(py_str("."), v_text.get()))) { py_bin_op("+", py_str("."), py_lower(py_index(py_split(v_text.get(), py_str("."), py_int(1), "rsplit"), py_unary_op("-", py_int(1))))) } else { py_str("") } });
	if py_truthy(&py_bool(!py_in(v_suffix.get(), v_extensions.get()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string([py_str_of(v_what.get()), " に使えるのは ".to_string()].concat()), py_join(py_str("、"), py_builtin("sorted", &[v_extensions.get()], &py_kw_dict(vec![])))), py_str(" ファイルです。")), v_line.get()], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_string_list_literal(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_key = PyCell::new(py_pos(pos, kw, 0, "key", py_missing()));
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 2, "line", py_missing()));
	let v_enum_values = PyCell::new(py_nil());
	let v_item = PyCell::new(py_nil());
	let v_limits = PyCell::new(py_nil());
	let v_max_count = PyCell::new(py_nil());
	let v_max_length = PyCell::new(py_nil());
	if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "ListLiteral"))))) {
		return py_nil();
	}
	v_limits.set(py_dict_of(vec![py_str("tags"), py_tuple_of(vec![py_int(5), py_int(100)]), py_str("keywords"), py_tuple_of(vec![py_int(1000), py_int(60)]), py_str("regex_patterns"), py_tuple_of(vec![py_int(10), py_int(260)]), py_str("allow_list"), py_tuple_of(vec![py_int(1000), py_int(60)]), py_str("presets"), py_tuple_of(vec![py_int(3), py_int(30)]), py_str("actions"), py_tuple_of(vec![py_int(5), py_int(40)])]));
	if py_truthy(&py_bool(py_in(v_key.get(), v_limits.get()))) {
		let tmp1 = py_unpack(py_index(v_limits.get(), v_key.get()), 2);
		v_max_count.set(tmp1[0].clone());
		v_max_length.set(tmp1[1].clone());
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "items")), v_max_count.get()) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " は".to_string(), py_str_of(v_max_count.get()), "件までにしてください。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
		}
		for tmp2 in py_iter(&py_get_attr(v_expr.get(), "items")) {
			v_item.set(tmp2);
			if py_truthy(&{ let tmp3 = py_bool(py_is_instance(v_item.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(py_is_instance(py_get_attr(v_item.get(), "value"), py_type_value("str"))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_compare(py_len(py_get_attr(v_item.get(), "value")), v_max_length.get()) > 0) } } } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " の各項目は".to_string(), py_str_of(v_max_length.get()), "文字以内にしてください。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
			}
		}
	}
	v_enum_values.set(py_dict_get(py_dict_of(vec![py_str("presets"), G_COMMANDS_AUTOMOD_PRESETS.with(|c| c.borrow().clone()), py_str("actions"), G_COMMANDS_AUTOMOD_ACTION_TYPES.with(|c| c.borrow().clone())]), v_key.get(), py_nil()));
	if py_truthy(&py_bool(!py_is(v_enum_values.get(), py_nil()))) {
		for tmp5 in py_iter(&py_get_attr(v_expr.get(), "items")) {
			v_item.set(tmp5);
			if py_truthy(&{ let tmp6 = py_bool(py_is_instance(v_item.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(py_is_instance(py_get_attr(v_item.get(), "value"), py_type_value("str"))); if !py_truthy(&tmp7) { tmp7 } else { py_bool(!py_in(py_get_attr(v_item.get(), "value"), v_enum_values.get())) } } } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string([py_str_of(v_key.get()), " は ".to_string()].concat()), py_join(py_str("、"), py_builtin("sorted", &[v_enum_values.get()], &py_kw_dict(vec![])))), py_str(" のどれかにしてください。")), v_line.get()], &py_kw_dict(vec![])));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_audio_path(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_text = PyCell::new(py_pos(pos, kw, 0, "text", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v_suffix = PyCell::new(py_nil());
	if py_truthy(&{ let tmp1 = py_bool(py_in(py_str("://"), v_text.get())); if py_truthy(&tmp1) { tmp1 } else { py_starts_with(v_text.get(), py_tuple_of(vec![py_str("http:"), py_str("https:")])) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("play ではURLを再生できません。Botフォルダへ置いた音声ファイルの相対パスを指定してください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp2 = py_starts_with(v_text.get(), py_tuple_of(vec![py_str("/"), py_str("~")])); if py_truthy(&tmp2) { tmp2 } else { py_bool(py_in(py_str(".."), py_split(v_text.get(), py_str("/"), py_nil(), "split"))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("play のパスはBotフォルダ内の相対パスにしてください（例: audio/chime.mp3）。"), v_line.get()], &py_kw_dict(vec![])));
	}
	v_suffix.set({ if py_truthy(&py_bool(py_in(py_str("."), v_text.get()))) { py_bin_op("+", py_str("."), py_lower(py_index(py_split(v_text.get(), py_str("."), py_int(1), "rsplit"), py_unary_op("-", py_int(1))))) } else { py_str("") } });
	if py_truthy(&py_bool(!py_in(v_suffix.get(), G_CHECKER_AUDIO_EXTENSIONS.with(|c| c.borrow().clone())))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("play できるのは mp3、wav、ogg、opus、m4a、flac、webm ファイルです。"), v_line.get()], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__require_declared(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_permission = PyCell::new(py_pos(pos, kw, 0, "permission", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 1, "permissions", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 2, "line", py_missing()));
	let v_what = PyCell::new(py_pos(pos, kw, 3, "what", py_missing()));
	if py_truthy(&{ let tmp1 = py_bool(!py_in(v_permission.get(), v_permissions.get())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str("administrator"), v_permissions.get())) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " には permission ".to_string(), py_str_of(v_permission.get()), "（".to_string(), py_str_of(py_index(G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone()), v_permission.get())), "）か bot_permission ".to_string(), py_str_of(v_permission.get()), " の宣言が必要です。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_media_send(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_attachments = PyCell::new(py_pos(pos, kw, 0, "attachments", py_missing()));
	let v_stickers = PyCell::new(py_pos(pos, kw, 1, "stickers", py_missing()));
	let v_media_urls = PyCell::new(py_pos(pos, kw, 2, "media_urls", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 3, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 4, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 5, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 6, "guild_only", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 7, "line", py_missing()));
	let v_allow_sticker = PyCell::new(py_kw(kw, "allow_sticker", py_bool(true)));
	let v_exc = PyCell::new(py_nil());
	let v_expr = PyCell::new(py_nil());
	let v_kind = PyCell::new(py_nil());
	let v_value_type = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_compare(py_len(v_attachments.get()), py_int(10)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("attach は10件までです。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&v_attachments.get()) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_declared"), &[py_str("attach_files"), v_permissions.get(), v_line.get(), py_str("attach")], &py_kw_dict(vec![]));
	}
	for tmp1 in py_iter(&v_attachments.get()) {
		v_expr.set(tmp1);
		v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("string"), py_str("file"), py_str("attachment"), py_str("list"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("attach の後ろにはファイルのパス、file、attachment が必要です（例: attach \"assets/cat.png\"）。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp2 = py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_is_instance(py_get_attr(v_expr.get(), "value"), py_type_value("str"))) } }) {
			let tmp3_v_expr = v_expr.clone();
			let tmp4_v_exc = v_exc.clone();
			let tmp5_v_line = v_line.clone();
			let tmp6_v_self = v_self.clone();
			let (tmp7, tmp8) = py_try(
				move || -> (String, PyValue) {
	let v_expr = tmp3_v_expr;
	let _ = py_call(py_func("validate_relative_path", py_validate_relative_path), &[py_get_attr(v_expr.get(), "value"), py_str("attach"), py_send_extensions()], &py_kw_dict(vec![]));
	("".to_string(), py_nil())
},
				vec![PyHandler { types: vec!["Exception".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_exc = tmp4_v_exc.clone();
	let v_line = tmp5_v_line.clone();
	let v_self = tmp6_v_self.clone();
	let v__exc = PyCell::new(v__exc);
	v_exc.set(v__exc.get());
	return ("".to_string(), py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(py_str_of(v_exc.get())), v_line.get()], &py_kw_dict(vec![]))));
}) }],
				None);
			if tmp7 == "return" { return tmp8; }
			if tmp7 == "break" { break; }
			if tmp7 == "continue" { continue; }
			let _ = tmp8;
		}
	}
	if py_truthy(&py_bool(py_compare(py_len(v_stickers.get()), py_int(3)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sticker は3件までです。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&v_stickers.get()) {
		if py_truthy(&py_unary_op("not", v_allow_sticker.get())) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("この送信では sticker を使えません。reply / send で送ってください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_require_declared"), &[py_str("use_external_stickers"), v_permissions.get(), v_line.get(), py_str("sticker")], &py_kw_dict(vec![]));
	}
	for tmp9 in py_iter(&v_stickers.get()) {
		v_expr.set(tmp9);
		v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("sticker"), py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sticker の後ろにはステッカーか名前・IDが必要です。"), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(py_compare(py_len(v_media_urls.get()), py_int(5)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("video / gif は合わせて5件までです。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&v_media_urls.get()) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_declared"), &[py_str("embed_links"), v_permissions.get(), v_line.get(), py_str("video / gif")], &py_kw_dict(vec![]));
	}
	for tmp10 in py_iter(&v_media_urls.get()) {
		let tmp11 = py_unpack(tmp10, 2);
		v_kind.set(tmp11[0].clone());
		v_expr.set(tmp11[1].clone());
		v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_kind.get()), " の後ろにはURLの文字列が必要です。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp12 = py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp12) { tmp12 } else { py_bool(py_is_instance(py_get_attr(v_expr.get(), "value"), py_type_value("str"))) } }) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_media_url"), &[v_kind.get(), py_get_attr(v_expr.get(), "value"), v_line.get()], &py_kw_dict(vec![]));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_media_url(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_kind = PyCell::new(py_pos(pos, kw, 0, "kind", py_missing()));
	let v_url = PyCell::new(py_pos(pos, kw, 1, "url", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 2, "line", py_missing()));
	let v_path = PyCell::new(py_nil());
	if py_truthy(&py_unary_op("not", py_starts_with(v_url.get(), py_str("https://")))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_kind.get()), " のURLは https:// で始めてください。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
	}
	v_path.set(py_lower(py_index(py_split(py_index(py_split(v_url.get(), py_str("?"), py_int(1), "split"), py_int(0)), py_str("#"), py_int(1), "split"), py_int(0))));
	if py_truthy(&{ let tmp1 = py_bool(py_eq(v_kind.get(), py_str("video"))); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", py_ends_with(v_path.get(), py_tuple_of(vec![py_str(".mp4"), py_str(".webm"), py_str(".mov"), py_str(".m4v")]))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("video のURLは mp4、webm、mov、m4v のどれかで終わるものにしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp2 = py_bool(py_eq(v_kind.get(), py_str("gif"))); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", { let tmp3 = py_ends_with(v_path.get(), py_str(".gif")); if py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(py_in(py_str("tenor.com"), v_url.get())); if py_truthy(&tmp4) { tmp4 } else { py_bool(py_in(py_str("giphy.com"), v_url.get())) } } } }) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("gif のURLは .gif で終わるか、Tenor / GIPHY のURLにしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_send_options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_options = PyCell::new(py_pos(pos, kw, 0, "options", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 5, "line", py_missing()));
	let v_allow_reference = PyCell::new(py_kw(kw, "allow_reference", py_missing()));
	let v_allow_sticker = PyCell::new(py_kw(kw, "allow_sticker", py_bool(true)));
	let v_allow_silent = PyCell::new(py_kw(kw, "allow_silent", py_bool(true)));
	let v_expr = PyCell::new(py_nil());
	let v_kind = PyCell::new(py_nil());
	let v_reference = PyCell::new(py_nil());
	let v_reference_type = PyCell::new(py_nil());
	let v_target_type = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_in(py_str("silent"), v_options.get()))) {
		if py_truthy(&py_unary_op("not", py_bool(py_is_instance(py_index(v_options.get(), py_str("silent")), py_type_value("bool"))))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("silent は引数を取らない修飾です。そのまま silent と書いてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp1 = py_index(v_options.get(), py_str("silent")); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", v_allow_silent.get()) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("silent は新規送信でだけ使えます。edit_message と update の編集では通知を抑えられません。"), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	for tmp2 in py_iter(&py_dict_get(v_options.get(), py_str("allow_mentions"), py_list_of(vec![]))) {
		v_kind.set(tmp2);
		if py_truthy(&py_bool(!py_in(v_kind.get(), G_CHECKER_MENTION_KINDS.with(|c| c.borrow().clone())))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らないメンション種別 ".to_string(), py_str_of(v_kind.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_kind.get(), G_CHECKER_MENTION_KINDS.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("使えるのは users、roles、everyone、replied_user です。")), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	for tmp3 in py_iter(&py_dict_get(v_options.get(), py_str("allow_targets"), py_list_of(vec![]))) {
		v_expr.set(tmp3);
		v_target_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(v_target_type.get(), py_set_of(vec![py_str("member"), py_str("user"), py_str("role"), py_str("mentionable"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("allow_mention の後ろにはメンバー・ユーザー・ロール・mentionable が必要です。"), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	v_reference.set(py_dict_get(v_options.get(), py_str("reference"), py_nil()));
	if py_truthy(&py_bool(!py_is(v_reference.get(), py_nil()))) {
		if py_truthy(&py_unary_op("not", v_allow_reference.get())) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reply_to は send と、メッセージへの reply でだけ使えます。コマンドや部品の返信には使えません。"), v_line.get()], &py_kw_dict(vec![])));
		}
		v_reference_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_reference.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(v_reference_type.get(), py_set_of(vec![py_str("message"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reply_to の後ろにはメッセージが必要です。"), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	let _ = py_call(py_get_attr(v_self.get(), "_check_media_send"), &[py_builtin("list", &[py_dict_get(v_options.get(), py_str("attachments"), py_list_of(vec![]))], &py_kw_dict(vec![])), py_builtin("list", &[py_dict_get(v_options.get(), py_str("stickers"), py_list_of(vec![]))], &py_kw_dict(vec![])), py_builtin("list", &[py_dict_get(v_options.get(), py_str("media_urls"), py_list_of(vec![]))], &py_kw_dict(vec![])), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), v_line.get()], &py_kw_dict(vec![py_str("allow_sticker"), v_allow_sticker.get()]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_purge(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_channel_expr = PyCell::new(py_pos(pos, kw, 0, "channel_expr", py_missing()));
	let v_options = PyCell::new(py_pos(pos, kw, 1, "options", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 6, "line", py_missing()));
	let v_channel_type = PyCell::new(py_nil());
	let v_expr = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let v_value_type = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[py_str("purge_messages"), v_permissions.get(), v_guild_only.get(), v_context.get(), v_line.get()], &py_kw_dict(vec![]));
	v_channel_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_channel_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_in(v_channel_type.get(), py_set_of(vec![py_str("channel"), py_str("unknown")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の最初にはチャンネルが必要です。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_in(py_str("limit"), v_options.get()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages には上限が必須です（例: purge_messages channel limit 50）。"), v_line.get()], &py_kw_dict(vec![])));
	}
	for tmp1 in py_iter(&py_items(v_options.get())) {
		let tmp2 = py_unpack(tmp1, 2);
		v_key.set(tmp2[0].clone());
		v_expr.set(tmp2[1].clone());
		if py_truthy(&py_bool(!py_in(v_key.get(), py_set_of(vec![py_str("limit"), py_str("from"), py_str("contains"), py_str("reason"), py_str("before"), py_str("after")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["purge_messages に ".to_string(), py_str_of(v_key.get()), " は書けません。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
		}
		v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_eq(v_key.get(), py_str("limit")))) {
			if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の limit は整数にしてください。"), v_line.get()], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal")))) {
				v_value.set(py_get_attr(v_expr.get(), "value"));
				if py_truthy(&{ let tmp3 = py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")])))); if py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(py_is_instance(v_value.get(), py_type_value("bool"))); if py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_unary_op("not", py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![])))); if py_truthy(&tmp5) { tmp5 } else { py_unary_op("not", py_bool({ let tmp6 = py_int(1); let tmp7 = v_value.get(); let tmp8 = py_int(100); py_compare(tmp6.clone(), tmp7.clone()) <= 0 && py_compare(tmp7.clone(), tmp8.clone()) <= 0 })) } } } } } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の limit は1〜100の整数にしてください。"), v_line.get()], &py_kw_dict(vec![])));
				}
			}
		} else {
			if py_truthy(&py_bool(py_eq(v_key.get(), py_str("from")))) {
				if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("member"), py_str("user"), py_str("unknown")])))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の from にはメンバーが必要です。"), v_line.get()], &py_kw_dict(vec![])));
				}
			} else {
				if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("contains"), py_str("reason")])))) {
					if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["purge_messages の ".to_string(), py_str_of(v_key.get()), " は文字列にしてください。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
					}
					if py_truthy(&{ let tmp9 = py_bool(py_eq(v_key.get(), py_str("contains"))); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp10) { tmp10 } else { py_bool(!py_in(py_str("message_content"), py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "intents"))) } } } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の contains には bot 宣言の intents に message_content が必要です。"), v_line.get()], &py_kw_dict(vec![])));
					}
				} else {
					if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("before"), py_str("after")])))) {
						if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("message"), py_str("unknown")])))) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["purge_messages の ".to_string(), py_str_of(v_key.get()), " にはメッセージが必要です。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
						}
					}
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_payload(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_payload = PyCell::new(py_pos(pos, kw, 0, "payload", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_kw_dict(vec![]))));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_bool(false)));
	let v_ephemeral = PyCell::new(py_kw(kw, "ephemeral", py_bool(false)));
	let v_allow_poll = PyCell::new(py_kw(kw, "allow_poll", py_bool(true)));
	let v_allow_reference = PyCell::new(py_kw(kw, "allow_reference", py_bool(true)));
	let v_allow_sticker = PyCell::new(py_kw(kw, "allow_sticker", py_bool(true)));
	let v_allow_clear = PyCell::new(py_kw(kw, "allow_clear", py_bool(false)));
	let v_allow_silent = PyCell::new(py_kw(kw, "allow_silent", py_bool(true)));
	let v_button = PyCell::new(py_nil());
	let v_embed = PyCell::new(py_nil());
	let v_page = PyCell::new(py_nil());
	let v_rows = PyCell::new(py_nil());
	let v_seen_components = PyCell::new(py_nil());
	let v_select = PyCell::new(py_nil());
	if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.get(), "content"), py_nil()))) {
		let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_payload.get(), "content"), v_scope.get(), v_context.get(), py_str("content"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_payload.get(), "embeds")), py_int(10)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("embed は10件までです。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	for tmp1 in py_iter(&py_get_attr(v_payload.get(), "embeds")) {
		v_embed.set(tmp1);
		let _ = py_call(py_get_attr(v_self.get(), "_check_embed"), &[v_embed.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_payload.get(), "buttons")), py_int(25)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("button は25件までです。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_payload.get(), "selects")), py_int(5)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("select は5件までです。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp2 = py_get_attr(v_payload.get(), "pages"); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_bool(!py_is(py_get_attr(v_payload.get(), "content"), py_nil())); if py_truthy(&tmp3) { tmp3 } else { py_get_attr(v_payload.get(), "embeds") } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("pages と content / embed は同じ返信に書けません。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp4 = py_get_attr(v_payload.get(), "pages"); if !py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_get_attr(v_payload.get(), "buttons"); if py_truthy(&tmp5) { tmp5 } else { py_get_attr(v_payload.get(), "selects") } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("pages と buttons / select は同じ返信に書けません。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.get(), "layout"), py_nil()))) {
		if py_truthy(&{ let tmp6 = py_bool(!py_is(py_get_attr(v_payload.get(), "content"), py_nil())); if py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_get_attr(v_payload.get(), "embeds"); if py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_get_attr(v_payload.get(), "pages"); if py_truthy(&tmp8) { tmp8 } else { { let tmp9 = py_get_attr(v_payload.get(), "buttons"); if py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_get_attr(v_payload.get(), "selects"); if py_truthy(&tmp10) { tmp10 } else { py_bool(!py_is(py_get_attr(v_payload.get(), "poll"), py_nil())) } } } } } } } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("layout と content / embed / pages / buttons / select / poll は同じ返信に書けません。ボタンと選択メニューは layout の action_row の中へ書いてください。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_layout"), &[py_get_attr(v_payload.get(), "layout"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&{ let tmp11 = py_get_attr(v_payload.get(), "pages"); if !py_truthy(&tmp11) { tmp11 } else { { let tmp12 = py_get_attr(v_payload.get(), "attachments"); if py_truthy(&tmp12) { tmp12 } else { { let tmp13 = py_get_attr(v_payload.get(), "stickers"); if py_truthy(&tmp13) { tmp13 } else { py_get_attr(v_payload.get(), "media_urls") } } } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("pages と attach / sticker / video / gif は同じ返信に書けません。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp14 = py_bool(!py_is(py_get_attr(v_payload.get(), "layout"), py_nil())); if !py_truthy(&tmp14) { tmp14 } else { { let tmp15 = py_get_attr(v_payload.get(), "stickers"); if py_truthy(&tmp15) { tmp15 } else { py_get_attr(v_payload.get(), "media_urls") } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("layout と sticker / video / gif は同じ返信に書けません。attach は書けます。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp16 = py_bool(!py_is(py_get_attr(v_payload.get(), "poll"), py_nil())); if !py_truthy(&tmp16) { tmp16 } else { { let tmp17 = py_get_attr(v_payload.get(), "attachments"); if py_truthy(&tmp17) { tmp17 } else { { let tmp18 = py_get_attr(v_payload.get(), "stickers"); if py_truthy(&tmp18) { tmp18 } else { py_get_attr(v_payload.get(), "media_urls") } } } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll と attach / sticker / video / gif は同じ返信に書けません。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp19 = py_get_attr(v_payload.get(), "clear_attachments"); if !py_truthy(&tmp19) { tmp19 } else { py_unary_op("not", v_allow_clear.get()) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("clear_attachments は edit_message と update でだけ書けます。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp20 = py_get_attr(v_payload.get(), "clear_attachments"); if !py_truthy(&tmp20) { tmp20 } else { py_get_attr(v_payload.get(), "attachments") } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("clear_attachments と attach は同時に書けません。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_check_media_send"), &[py_get_attr(v_payload.get(), "attachments"), py_get_attr(v_payload.get(), "stickers"), py_get_attr(v_payload.get(), "media_urls"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![py_str("allow_sticker"), v_allow_sticker.get()]));
	if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.get(), "poll"), py_nil()))) {
		if py_truthy(&py_unary_op("not", v_allow_poll.get())) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll は reply / followup / send / send_dm でだけ使えます。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&v_ephemeral.get()) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll は ephemeral 返信には使えません。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp21 = py_get_attr(v_payload.get(), "embeds"); if py_truthy(&tmp21) { tmp21 } else { { let tmp22 = py_get_attr(v_payload.get(), "pages"); if py_truthy(&tmp22) { tmp22 } else { { let tmp23 = py_get_attr(v_payload.get(), "buttons"); if py_truthy(&tmp23) { tmp23 } else { py_get_attr(v_payload.get(), "selects") } } } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll と embed / pages / buttons / select は同じ返信に書けません。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_poll"), &[py_get_attr(v_payload.get(), "poll"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_check_send_options"), &[py_dict_of(vec![py_str("allow_mentions"), py_get_attr(v_payload.get(), "allow_mentions"), py_str("allow_targets"), py_get_attr(v_payload.get(), "allow_targets"), py_str("reference"), py_get_attr(v_payload.get(), "reference"), py_str("silent"), py_bool(py_truthy(&py_get_attr(v_payload.get(), "silent")))]), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![py_str("allow_reference"), v_allow_reference.get(), py_str("allow_silent"), v_allow_silent.get()]));
	if py_truthy(&{ let tmp24 = py_bool(!py_is(py_get_attr(v_payload.get(), "timeout"), py_nil())); if !py_truthy(&tmp24) { tmp24 } else { py_unary_op("not", py_bool({ let tmp25 = py_int(1); let tmp26 = py_get_attr(v_payload.get(), "timeout"); let tmp27 = py_int(86400); py_compare(tmp25.clone(), tmp26.clone()) <= 0 && py_compare(tmp26.clone(), tmp27.clone()) <= 0 })) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("timeout は1〜86400秒にしてください。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen_components.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp28 in py_iter(&py_get_attr(v_payload.get(), "buttons")) {
		v_button.set(tmp28);
		let _ = py_call(py_get_attr(v_self.get(), "_check_button"), &[v_button.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), v_seen_components.get()], &py_kw_dict(vec![]));
	}
	for tmp29 in py_iter(&py_get_attr(v_payload.get(), "selects")) {
		v_select.set(tmp29);
		let _ = py_call(py_get_attr(v_self.get(), "_check_select"), &[v_select.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), v_seen_components.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(py_compare(py_bin_op("+", py_len(py_get_attr(v_payload.get(), "buttons")), py_len(py_get_attr(v_payload.get(), "selects"))), py_int(25)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("button と select は合わせて25件までです。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	v_rows.set(py_bin_op("+", py_len(py_get_attr(v_payload.get(), "selects")), { if py_truthy(&py_get_attr(v_payload.get(), "buttons")) { py_bin_op("//", py_bin_op("+", py_len(py_get_attr(v_payload.get(), "buttons")), py_int(4)), py_int(5)) } else { py_int(0) } }));
	if py_truthy(&py_bool(py_compare(v_rows.get(), py_int(5)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("button と select は合わせて5行までです（selectは1行、buttonは5件で1行）。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_get_attr(v_payload.get(), "pages")) {
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_payload.get(), "pages")), py_int(25)) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("page は25件までです。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
		}
		for tmp30 in py_iter(&py_get_attr(v_payload.get(), "pages")) {
			v_page.set(tmp30);
			if py_truthy(&{ let tmp31 = py_bool(py_is(py_get_attr(v_page.get(), "content"), py_nil())); if !py_truthy(&tmp31) { tmp31 } else { py_unary_op("not", py_get_attr(v_page.get(), "embeds")) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("page には content か embed が必要です。"), py_get_attr(v_page.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(!py_is(py_get_attr(v_page.get(), "content"), py_nil()))) {
				let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_page.get(), "content"), v_scope.get(), v_context.get(), py_str("content"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
			}
			if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_page.get(), "embeds")), py_int(10)) > 0)) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("embed は10件までです。"), py_get_attr(v_page.get(), "line")], &py_kw_dict(vec![])));
			}
			for tmp32 in py_iter(&py_get_attr(v_page.get(), "embeds")) {
				v_embed.set(tmp32);
				let _ = py_call(py_get_attr(v_self.get(), "_check_embed"), &[v_embed.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
			}
		}
	}
	if py_truthy(&{ let tmp33 = py_bool(py_is(py_get_attr(v_payload.get(), "content"), py_nil())); if !py_truthy(&tmp33) { tmp33 } else { { let tmp34 = py_unary_op("not", py_get_attr(v_payload.get(), "embeds")); if !py_truthy(&tmp34) { tmp34 } else { { let tmp35 = py_unary_op("not", py_get_attr(v_payload.get(), "pages")); if !py_truthy(&tmp35) { tmp35 } else { { let tmp36 = py_unary_op("not", py_get_attr(v_payload.get(), "buttons")); if !py_truthy(&tmp36) { tmp36 } else { { let tmp37 = py_unary_op("not", py_get_attr(v_payload.get(), "selects")); if !py_truthy(&tmp37) { tmp37 } else { { let tmp38 = py_bool(py_is(py_get_attr(v_payload.get(), "layout"), py_nil())); if !py_truthy(&tmp38) { tmp38 } else { { let tmp39 = py_bool(py_is(py_get_attr(v_payload.get(), "poll"), py_nil())); if !py_truthy(&tmp39) { tmp39 } else { { let tmp40 = py_unary_op("not", py_get_attr(v_payload.get(), "attachments")); if !py_truthy(&tmp40) { tmp40 } else { { let tmp41 = py_unary_op("not", py_get_attr(v_payload.get(), "stickers")); if !py_truthy(&tmp41) { tmp41 } else { { let tmp42 = py_unary_op("not", py_get_attr(v_payload.get(), "media_urls")); if !py_truthy(&tmp42) { tmp42 } else { py_unary_op("not", py_get_attr(v_payload.get(), "clear_attachments")) } } } } } } } } } } } } } } } } } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("返信ブロックが空です。"), py_get_attr(v_payload.get(), "line")], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_button(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_button = PyCell::new(py_pos(pos, kw, 0, "button", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_seen = PyCell::new(py_pos(pos, kw, 5, "seen", py_missing()));
	if py_truthy(&py_bool(py_in(py_get_attr(v_button.get(), "id"), v_seen.get()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["ボタン ".to_string(), py_str_of(py_get_attr(v_button.get(), "id")), " が重なっています。".to_string()].concat()), py_get_attr(v_button.get(), "line")], &py_kw_dict(vec![])));
	}
	let _ = py_add(v_seen.get(), py_get_attr(v_button.get(), "id"));
	let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_button.get(), "label"), v_scope.get(), v_context.get(), py_str("button のラベル"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	if py_truthy(&py_bool(!py_in(py_get_attr(v_button.get(), "style"), py_set_of(vec![py_str("primary"), py_str("secondary"), py_str("success"), py_str("danger"), py_str("link")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("button の style は primary、secondary、success、danger、link のどれかです。"), py_get_attr(v_button.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_button.get(), "style"), py_str("link")))) {
		if py_truthy(&py_bool(py_is(py_get_attr(v_button.get(), "url"), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("link ボタンには url が必要です。"), py_get_attr(v_button.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_button.get(), "url"), v_scope.get(), v_context.get(), py_str("url"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "_check_url"), &[py_get_attr(v_button.get(), "url"), py_get_attr(v_button.get(), "line"), py_str("link ボタンの url")], &py_kw_dict(vec![]));
		if py_truthy(&py_get_attr(v_button.get(), "persistent")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("link ボタンに persistent は書けません。"), py_get_attr(v_button.get(), "line")], &py_kw_dict(vec![])));
		}
	} else {
		if py_truthy(&py_bool(!py_is(py_get_attr(v_button.get(), "url"), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("url は link ボタンだけに書けます。"), py_get_attr(v_button.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_button.get(), "emoji"), py_nil()))) {
		let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_button.get(), "emoji"), v_scope.get(), v_context.get(), py_str("emoji"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_get_attr(v_button.get(), "persistent")) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_literal"), &[py_get_attr(v_button.get(), "label"), py_get_attr(v_button.get(), "line"), py_str("persistent ボタンのラベル")], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(!py_is(py_get_attr(v_button.get(), "emoji"), py_nil()))) {
			let _ = py_call(py_get_attr(v_self.get(), "_require_literal"), &[py_get_attr(v_button.get(), "emoji"), py_get_attr(v_button.get(), "line"), py_str("persistent ボタンの emoji")], &py_kw_dict(vec![]));
		}
	}
	let _ = py_append(py_index(py_get_attr(v_self.get(), "component_ids"), py_str("button")), py_tuple_of(vec![py_get_attr(v_button.get(), "id"), py_get_attr(v_button.get(), "line"), py_bool(!py_eq(py_get_attr(v_button.get(), "style"), py_str("link")))]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_select(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_select = PyCell::new(py_pos(pos, kw, 0, "select", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_seen = PyCell::new(py_pos(pos, kw, 5, "seen", py_missing()));
	let v_channel_type = PyCell::new(py_nil());
	let v_default_type = PyCell::new(py_nil());
	let v_defaults = PyCell::new(py_nil());
	let v_expected = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_in(py_get_attr(v_select.get(), "id"), v_seen.get()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["選択メニュー ".to_string(), py_str_of(py_get_attr(v_select.get(), "id")), " が重なっています。".to_string()].concat()), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
	}
	let _ = py_add(v_seen.get(), py_get_attr(v_select.get(), "id"));
	if py_truthy(&py_bool(!py_in(py_get_attr(v_select.get(), "kind"), G_CHECKER_SELECT_KINDS.with(|c| c.borrow().clone())))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("select の種類は user、role、channel、mentionable のどれかです（文字列選択は種類を書きません）。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_select.get(), "placeholder"), v_scope.get(), v_context.get(), py_str("placeholder"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	if py_truthy(&{ let tmp4 = py_unary_op("not", py_bool({ let tmp1 = py_int(0); let tmp2 = py_get_attr(v_select.get(), "min_values"); let tmp3 = py_int(25); py_compare(tmp1.clone(), tmp2.clone()) <= 0 && py_compare(tmp2.clone(), tmp3.clone()) <= 0 })); if py_truthy(&tmp4) { tmp4 } else { py_unary_op("not", py_bool({ let tmp5 = py_int(1); let tmp6 = py_get_attr(v_select.get(), "max_values"); let tmp7 = py_int(25); py_compare(tmp5.clone(), tmp6.clone()) <= 0 && py_compare(tmp6.clone(), tmp7.clone()) <= 0 })) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_values と max_values の範囲が正しくありません。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(py_get_attr(v_select.get(), "min_values"), py_get_attr(v_select.get(), "max_values")) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("min_values が max_values より大きくなっています。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_select.get(), "kind"), py_str("string")))) {
		if py_truthy(&py_get_attr(v_select.get(), "channel_types")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("channel_types は channel 選択だけに書けます。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_select_options"), &[py_get_attr(v_select.get(), "options"), py_get_attr(v_select.get(), "line"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![py_str("persistent"), py_get_attr(v_select.get(), "persistent")]));
		if py_truthy(&py_bool(py_compare(py_get_attr(v_select.get(), "max_values"), py_len(py_get_attr(v_select.get(), "options"))) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("max_values は option の件数以下にしてください。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
		}
		v_defaults.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_o = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_select.get(), "options")) {
	v_o.set(tmp2);
	if !py_truthy(&py_get_attr(v_o.get(), "default")) { continue; }
	tmp1_out.push(v_o.get());
}
py_list_of(tmp1_out)
});
		if py_truthy(&{ let tmp8 = py_bool(!py_is(py_get_attr(v_select.get(), "default"), py_nil())); if !py_truthy(&tmp8) { tmp8 } else { v_defaults.get() } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("select の default と option の default はどちらかだけ書いてください。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_compare(py_len(v_defaults.get()), py_get_attr(v_select.get(), "max_values")) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default の option が max_values を超えています。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
		}
	} else {
		if py_truthy(&py_get_attr(v_select.get(), "options")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("対象を選ぶ選択メニューに option は書けません。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_select.get(), "kind"), py_str("channel")))) {
			for tmp9 in py_iter(&py_get_attr(v_select.get(), "channel_types")) {
				v_channel_type.set(tmp9);
				if py_truthy(&py_bool(!py_in(v_channel_type.get(), G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_bin_op("+", py_bin_op("+", py_string(["知らないチャンネルの種類 ".to_string(), py_str_of(v_channel_type.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_channel_type.get(), G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("使えるのは ")), py_join(py_str("、"), py_builtin("sorted", &[G_CHECKER_CHANNEL_TYPES.with(|c| c.borrow().clone())], &py_kw_dict(vec![])))), py_str(" です。")), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
				}
			}
		} else {
			if py_truthy(&py_get_attr(v_select.get(), "channel_types")) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("channel_types は channel 選択だけに書けます。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
			}
		}
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_select.get(), "default"), py_nil()))) {
		v_default_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_select.get(), "default"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		v_expected.set(py_index(py_dict_of(vec![py_str("string"), py_set_of(vec![py_str("string"), py_str("list")]), py_str("user"), py_set_of(vec![py_str("member"), py_str("user"), py_str("list")]), py_str("role"), py_set_of(vec![py_str("role"), py_str("list")]), py_str("channel"), py_set_of(vec![py_str("channel"), py_str("list")]), py_str("mentionable"), py_set_of(vec![py_str("mentionable"), py_str("member"), py_str("user"), py_str("role"), py_str("list")])]), py_get_attr(v_select.get(), "kind")));
		if py_truthy(&py_bool(!py_in(v_default_type.get(), py_bin_op("|", v_expected.get(), py_set_of(vec![py_str("unknown")]))))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("select の default の型が選択の種類と合っていません。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_get_attr(v_select.get(), "persistent")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("persistent select に default は書けません（再起動後に復元できないためです）。"), py_get_attr(v_select.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_get_attr(v_select.get(), "persistent")) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_literal"), &[py_get_attr(v_select.get(), "placeholder"), py_get_attr(v_select.get(), "line"), py_str("persistent select の placeholder")], &py_kw_dict(vec![]));
	}
	let _ = py_append(py_index(py_get_attr(v_self.get(), "component_ids"), py_str("select")), py_tuple_of(vec![py_get_attr(v_select.get(), "id"), py_get_attr(v_select.get(), "line"), py_bool(true)]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_select_options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_options = PyCell::new(py_pos(pos, kw, 0, "options", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let v_persistent = PyCell::new(py_kw(kw, "persistent", py_missing()));
	let v_expr = PyCell::new(py_nil());
	let v_option = PyCell::new(py_nil());
	let v_seen_values = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let v_what = PyCell::new(py_nil());
	if py_truthy(&py_unary_op("not", py_bool({ let tmp1 = py_int(1); let tmp2 = py_len(v_options.get()); let tmp3 = py_int(25); py_compare(tmp1.clone(), tmp2.clone()) <= 0 && py_compare(tmp2.clone(), tmp3.clone()) <= 0 }))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("select の option は1〜25件にしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	v_seen_values.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	for tmp4 in py_iter(&v_options.get()) {
		v_option.set(tmp4);
		if py_truthy(&v_scope.get()) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_option.get(), "value"), v_scope.get(), v_context.get(), py_str("option の値"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
			let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_option.get(), "label"), v_scope.get(), v_context.get(), py_str("option のラベル"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
			if py_truthy(&py_bool(!py_is(py_get_attr(v_option.get(), "description"), py_nil()))) {
				let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_option.get(), "description"), v_scope.get(), v_context.get(), py_str("option の説明"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
			}
			if py_truthy(&py_bool(!py_is(py_get_attr(v_option.get(), "emoji"), py_nil()))) {
				let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_option.get(), "emoji"), v_scope.get(), v_context.get(), py_str("emoji"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
			}
		} else {
			for tmp5 in py_iter(&py_tuple_of(vec![py_tuple_of(vec![py_get_attr(v_option.get(), "value"), py_str("値")]), py_tuple_of(vec![py_get_attr(v_option.get(), "label"), py_str("ラベル")]), py_tuple_of(vec![py_get_attr(v_option.get(), "description"), py_str("説明")]), py_tuple_of(vec![py_get_attr(v_option.get(), "emoji"), py_str("emoji")])])) {
				let tmp6 = py_unpack(tmp5, 2);
				v_expr.set(tmp6[0].clone());
				v_what.set(tmp6[1].clone());
				if py_truthy(&{ let tmp7 = py_bool(!py_is(v_expr.get(), py_nil())); if !py_truthy(&tmp7) { tmp7 } else { py_unary_op("not", py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal")))) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["モーダルの option の".to_string(), py_str_of(v_what.get()), "は固定の文字列にしてください。".to_string()].concat()), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
				}
			}
		}
		if py_truthy(&py_bool(py_is_instance(py_get_attr(v_option.get(), "value"), py_module_attr("ast_nodes", "Literal")))) {
			v_value.set(py_string(py_str_of(py_get_attr(py_get_attr(v_option.get(), "value"), "value"))));
			if py_truthy(&py_bool(py_in(v_value.get(), v_seen_values.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("select の option の値が重なっています。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen_values.get(), v_value.get());
			if py_truthy(&py_bool(py_compare(py_len(v_value.get()), py_int(100)) > 0)) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("option の値は100文字以内にしてください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&{ let tmp8 = py_bool(py_is_instance(py_get_attr(v_option.get(), "label"), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_compare(py_len(py_string(py_str_of(py_get_attr(py_get_attr(v_option.get(), "label"), "value")))), py_int(100)) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("option のラベルは100文字以内にしてください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&v_persistent.get()) {
			for tmp9 in py_iter(&py_tuple_of(vec![py_tuple_of(vec![py_get_attr(v_option.get(), "value"), py_str("値")]), py_tuple_of(vec![py_get_attr(v_option.get(), "label"), py_str("ラベル")]), py_tuple_of(vec![py_get_attr(v_option.get(), "description"), py_str("説明")]), py_tuple_of(vec![py_get_attr(v_option.get(), "emoji"), py_str("emoji")])])) {
				let tmp10 = py_unpack(tmp9, 2);
				v_expr.set(tmp10[0].clone());
				v_what.set(tmp10[1].clone());
				if py_truthy(&py_bool(!py_is(v_expr.get(), py_nil()))) {
					let _ = py_call(py_get_attr(v_self.get(), "_require_literal"), &[v_expr.get(), py_get_attr(v_option.get(), "line"), py_string(["persistent select の option の".to_string(), py_str_of(v_what.get())].concat())], &py_kw_dict(vec![]));
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_poll(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_poll = PyCell::new(py_pos(pos, kw, 0, "poll", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_duration_type = PyCell::new(py_nil());
	let v_emoji = PyCell::new(py_nil());
	let v_line = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	if py_truthy(&{ let tmp1 = py_bool(!py_in(py_str("send_polls"), v_permissions.get())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str("administrator"), v_permissions.get())) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll には permission send_polls（投票の作成）か bot_permission send_polls の宣言が必要です。"), py_get_attr(v_poll.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_is(py_get_attr(v_poll.get(), "question"), py_nil()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll には question が必要です。"), py_get_attr(v_poll.get(), "line")], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_poll.get(), "question"), v_scope.get(), v_context.get(), py_str("poll の question"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	if py_truthy(&{ let tmp2 = py_bool(py_is_instance(py_get_attr(v_poll.get(), "question"), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", py_bool({ let tmp3 = py_int(1); let tmp4 = py_len(py_string(py_str_of(py_get_attr(py_get_attr(v_poll.get(), "question"), "value")))); let tmp5 = py_int(300); py_compare(tmp3.clone(), tmp4.clone()) <= 0 && py_compare(tmp4.clone(), tmp5.clone()) <= 0 })) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll の question は1〜300文字にしてください。"), py_get_attr(v_poll.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_unary_op("not", py_bool({ let tmp6 = py_int(2); let tmp7 = py_len(py_get_attr(v_poll.get(), "answers")); let tmp8 = py_int(10); py_compare(tmp6.clone(), tmp7.clone()) <= 0 && py_compare(tmp7.clone(), tmp8.clone()) <= 0 }))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll の answer は2〜10件にしてください。"), py_get_attr(v_poll.get(), "line")], &py_kw_dict(vec![])));
	}
	for tmp9 in py_iter(&py_get_attr(v_poll.get(), "answers")) {
		let tmp10 = py_unpack(tmp9, 3);
		v_text.set(tmp10[0].clone());
		v_emoji.set(tmp10[1].clone());
		v_line.set(tmp10[2].clone());
		let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[v_text.get(), v_scope.get(), v_context.get(), py_str("poll の answer"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		if py_truthy(&{ let tmp11 = py_bool(py_is_instance(v_text.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp11) { tmp11 } else { py_unary_op("not", py_bool({ let tmp12 = py_int(1); let tmp13 = py_len(py_string(py_str_of(py_get_attr(v_text.get(), "value")))); let tmp14 = py_int(55); py_compare(tmp12.clone(), tmp13.clone()) <= 0 && py_compare(tmp13.clone(), tmp14.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll の answer は1〜55文字にしてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_is(v_emoji.get(), py_nil()))) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[v_emoji.get(), v_scope.get(), v_context.get(), py_str("poll の emoji"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		}
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_poll.get(), "duration_hours"), py_nil()))) {
		v_duration_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_poll.get(), "duration_hours"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(v_duration_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll の duration は数値にしてください。"), py_get_attr(v_poll.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_is_instance(py_get_attr(v_poll.get(), "duration_hours"), py_module_attr("ast_nodes", "Literal")))) {
			v_value.set(py_get_attr(py_get_attr(v_poll.get(), "duration_hours"), "value"));
			if py_truthy(&{ let tmp15 = py_unary_op("not", py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![])))); if py_truthy(&tmp15) { tmp15 } else { py_unary_op("not", py_bool({ let tmp16 = py_int(1); let tmp17 = v_value.get(); let tmp18 = py_int(768); py_compare(tmp16.clone(), tmp17.clone()) <= 0 && py_compare(tmp17.clone(), tmp18.clone()) <= 0 })) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll の期間は1〜768時間（32日）にしてください。"), py_get_attr(v_poll.get(), "line")], &py_kw_dict(vec![])));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_layout(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_layout = PyCell::new(py_pos(pos, kw, 0, "layout", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v_accessory = PyCell::new(py_nil());
	let v_count = PyCell::new(py_nil());
	let v_entry = PyCell::new(py_nil());
	let v_item = PyCell::new(py_nil());
	let v_persistent_layout = PyCell::new(py_nil());
	let v_scan = PyCell::new(py_nil());
	let v_seen_buttons = PyCell::new(py_nil());
	let v_seen_selects = PyCell::new(py_nil());
	let v_text_total = PyCell::new(py_nil());
	let v_walk = PyCell::new(py_nil());
	if py_truthy(&py_unary_op("not", py_get_attr(v_layout.get(), "items"))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("layout が空です。"), py_get_attr(v_layout.get(), "line")], &py_kw_dict(vec![])));
	}
	v_seen_buttons.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	v_seen_selects.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	v_count.set(py_int(0));
	v_text_total.set(py_int(0));
	v_persistent_layout.set(py_bool(false));
	v_scan.set(py_builtin("list", &[py_get_attr(v_layout.get(), "items")], &py_kw_dict(vec![])));
	while py_truthy(&v_scan.get()) {
		v_entry.set(py_pop(v_scan.get(), 0, py_nil(), py_nil()));
		let _ = py_extend(v_scan.get(), py_get_attr(v_entry.get(), "children"));
		v_accessory.set(py_get_attr_call(v_entry.get(), py_str("accessory"), py_nil(), true));
		if py_truthy(&{ let tmp1 = py_bool(!py_is(v_accessory.get(), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { py_has_attr_call(v_accessory.get(), py_str("persistent")) } }) {
			v_persistent_layout.set({ let tmp2 = v_persistent_layout.get(); if py_truthy(&tmp2) { tmp2 } else { py_bool(py_truthy(&py_get_attr(v_accessory.get(), "persistent"))) } });
		} else {
			if py_truthy(&py_bool(!py_is(v_accessory.get(), py_nil()))) {
				let _ = py_append(v_scan.get(), v_accessory.get());
			}
		}
		v_persistent_layout.set({ let tmp3 = v_persistent_layout.get(); if py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_b = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_entry.get(), "buttons")) {
	v_b.set(tmp2);
	tmp1_out.push(py_get_attr(v_b.get(), "persistent"));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![])); if py_truthy(&tmp4) { tmp4 } else { py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_sel = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_entry.get(), "selects")) {
	v_sel.set(tmp2);
	tmp1_out.push(py_get_attr(v_sel.get(), "persistent"));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![])) } } } });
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
let v_item = PyCell::new(py_pos(pos, kw, 0, "item", py_missing()));
let v_inside_container = PyCell::new(py_pos(pos, kw, 1, "inside_container", py_missing()));
let v_button = PyCell::new(py_nil());
let v_child = PyCell::new(py_nil());
let v_color = PyCell::new(py_nil());
let v_description = PyCell::new(py_nil());
let v_select = PyCell::new(py_nil());
v_count.set(py_aug_op("+=", v_count.get(), py_int(1)));
if py_truthy(&py_bool(py_eq(py_get_attr(v_item.get(), "kind"), py_str("container")))) {
	if py_truthy(&v_inside_container.get()) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("container の中に container は書けません。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
	}
	v_color.set(py_dict_get(py_get_attr(v_item.get(), "options"), py_str("color"), py_nil()));
	if py_truthy(&{ let tmp1 = py_bool(!py_is(v_color.get(), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { v_persistent_layout.get() } }) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_literal"), &[v_color.get(), py_get_attr(v_item.get(), "line"), py_str("persistent layout の color")], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(!py_is(v_color.get(), py_nil()))) {
		let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[v_color.get(), v_scope.get(), v_context.get(), py_str("container の color"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		if py_truthy(&{ let tmp2 = py_bool(py_is_instance(v_color.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", py_call(py_module_attr("re", "fullmatch"), &[py_str("#[0-9A-Fa-f]{6}"), py_string(py_str_of(py_get_attr(v_color.get(), "value")))], &py_kw_dict(vec![]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("color は #RRGGBB の形で書いてください。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&py_unary_op("not", py_get_attr(v_item.get(), "children"))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("container が空です。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
	}
	for tmp3 in py_iter(&py_get_attr(v_item.get(), "children")) {
		v_child.set(tmp3);
		let _ = py_call(v_walk.get(), &[v_child.get(), py_bool(true)], &py_kw_dict(vec![]));
	}
} else {
	if py_truthy(&py_bool(py_eq(py_get_attr(v_item.get(), "kind"), py_str("text")))) {
		if py_truthy(&v_persistent_layout.get()) {
			let _ = py_call(py_get_attr(v_self.get(), "_require_literal"), &[py_get_attr(v_item.get(), "value"), py_get_attr(v_item.get(), "line"), py_str("persistent layout の text")], &py_kw_dict(vec![]));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_item.get(), "value"), v_scope.get(), v_context.get(), py_str("layout の text"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(py_is_instance(py_get_attr(v_item.get(), "value"), py_module_attr("ast_nodes", "Literal")))) {
			v_text_total.set(py_aug_op("+=", v_text_total.get(), py_len(py_string(py_str_of(py_get_attr(py_get_attr(v_item.get(), "value"), "value"))))));
		}
	} else {
		if py_truthy(&py_bool(py_eq(py_get_attr(v_item.get(), "kind"), py_str("separator")))) {
		} else {
			if py_truthy(&py_bool(py_eq(py_get_attr(v_item.get(), "kind"), py_str("section")))) {
				if py_truthy(&py_unary_op("not", py_bool({ let tmp4 = py_int(1); let tmp5 = py_len(py_get_attr(v_item.get(), "children")); let tmp6 = py_int(3); py_compare(tmp4.clone(), tmp5.clone()) <= 0 && py_compare(tmp5.clone(), tmp6.clone()) <= 0 }))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("section の text は1〜3件にしてください。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&py_bool(py_is(py_get_attr(v_item.get(), "accessory"), py_nil()))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("section には thumbnail か button が必要です。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
				}
				for tmp7 in py_iter(&py_get_attr(v_item.get(), "children")) {
					v_child.set(tmp7);
					let _ = py_call(v_walk.get(), &[v_child.get(), v_inside_container.get()], &py_kw_dict(vec![]));
				}
				v_accessory.set(py_get_attr(v_item.get(), "accessory"));
				if py_truthy(&py_bool(py_is_instance(v_accessory.get(), py_module_attr("ast_nodes", "ButtonDecl")))) {
					v_count.set(py_aug_op("+=", v_count.get(), py_int(1)));
					let _ = py_call(py_get_attr(v_self.get(), "_check_button"), &[v_accessory.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), v_seen_buttons.get()], &py_kw_dict(vec![]));
				} else {
					let _ = py_call(v_walk.get(), &[v_accessory.get(), v_inside_container.get()], &py_kw_dict(vec![]));
				}
			} else {
				if py_truthy(&py_bool(py_eq(py_get_attr(v_item.get(), "kind"), py_str("thumbnail")))) {
					if py_truthy(&v_persistent_layout.get()) {
						let _ = py_call(py_get_attr(v_self.get(), "_require_literal"), &[py_get_attr(v_item.get(), "value"), py_get_attr(v_item.get(), "line"), py_str("persistent layout の thumbnail")], &py_kw_dict(vec![]));
					}
					let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_item.get(), "value"), v_scope.get(), v_context.get(), py_str("thumbnail"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
					let _ = py_call(py_get_attr(v_self.get(), "_check_url"), &[py_get_attr(v_item.get(), "value"), py_get_attr(v_item.get(), "line"), py_str("thumbnail")], &py_kw_dict(vec![]));
					v_description.set(py_dict_get(py_get_attr(v_item.get(), "options"), py_str("description"), py_nil()));
					if py_truthy(&py_bool(!py_is(v_description.get(), py_nil()))) {
						let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[v_description.get(), v_scope.get(), v_context.get(), py_str("thumbnail の description"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
					}
				} else {
					if py_truthy(&py_bool(py_eq(py_get_attr(v_item.get(), "kind"), py_str("gallery")))) {
						if py_truthy(&py_unary_op("not", py_bool({ let tmp8 = py_int(1); let tmp9 = py_len(py_get_attr(v_item.get(), "children")); let tmp10 = py_int(10); py_compare(tmp8.clone(), tmp9.clone()) <= 0 && py_compare(tmp9.clone(), tmp10.clone()) <= 0 }))) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("gallery の image は1〜10件にしてください。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
						}
						for tmp11 in py_iter(&py_get_attr(v_item.get(), "children")) {
							v_child.set(tmp11);
							let _ = py_call(v_walk.get(), &[v_child.get(), v_inside_container.get()], &py_kw_dict(vec![]));
						}
					} else {
						if py_truthy(&py_bool(py_eq(py_get_attr(v_item.get(), "kind"), py_str("image")))) {
							if py_truthy(&v_persistent_layout.get()) {
								let _ = py_call(py_get_attr(v_self.get(), "_require_literal"), &[py_get_attr(v_item.get(), "value"), py_get_attr(v_item.get(), "line"), py_str("persistent layout の image")], &py_kw_dict(vec![]));
							}
							let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_item.get(), "value"), v_scope.get(), v_context.get(), py_str("gallery の image"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
							let _ = py_call(py_get_attr(v_self.get(), "_check_url"), &[py_get_attr(v_item.get(), "value"), py_get_attr(v_item.get(), "line"), py_str("gallery の image")], &py_kw_dict(vec![]));
							v_description.set(py_dict_get(py_get_attr(v_item.get(), "options"), py_str("description"), py_nil()));
							if py_truthy(&py_bool(!py_is(v_description.get(), py_nil()))) {
								let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[v_description.get(), v_scope.get(), v_context.get(), py_str("image の description"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
							}
						} else {
							if py_truthy(&py_bool(py_eq(py_get_attr(v_item.get(), "kind"), py_str("action_row")))) {
								if py_truthy(&{ let tmp12 = py_get_attr(v_item.get(), "selects"); if !py_truthy(&tmp12) { tmp12 } else { py_get_attr(v_item.get(), "buttons") } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("action_row には button か select のどちらかだけ書けます。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_item.get(), "selects")), py_int(1)) > 0)) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("action_row の select は1件だけです。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_item.get(), "buttons")), py_int(5)) > 0)) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("action_row の button は5件までです。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
								}
								if py_truthy(&{ let tmp13 = py_unary_op("not", py_get_attr(v_item.get(), "buttons")); if !py_truthy(&tmp13) { tmp13 } else { py_unary_op("not", py_get_attr(v_item.get(), "selects")) } }) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("action_row が空です。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
								}
								for tmp14 in py_iter(&py_get_attr(v_item.get(), "buttons")) {
									v_button.set(tmp14);
									v_count.set(py_aug_op("+=", v_count.get(), py_int(1)));
									let _ = py_call(py_get_attr(v_self.get(), "_check_button"), &[v_button.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), v_seen_buttons.get()], &py_kw_dict(vec![]));
								}
								for tmp15 in py_iter(&py_get_attr(v_item.get(), "selects")) {
									v_select.set(tmp15);
									v_count.set(py_aug_op("+=", v_count.get(), py_int(1)));
									let _ = py_call(py_get_attr(v_self.get(), "_check_select"), &[v_select.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), v_seen_selects.get()], &py_kw_dict(vec![]));
								}
							} else {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("知らない layout 部品です。"), py_get_attr(v_item.get(), "line")], &py_kw_dict(vec![])));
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
	for tmp5 in py_iter(&py_get_attr(v_layout.get(), "items")) {
		v_item.set(tmp5);
		let _ = py_call(v_walk.get(), &[v_item.get(), py_bool(false)], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(py_compare(v_count.get(), py_int(40)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("layout の部品は合計40件までです。"), py_get_attr(v_layout.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_compare(v_text_total.get(), py_int(4000)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("layout の text は合計4000文字以内にしてください。"), py_get_attr(v_layout.get(), "line")], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_url(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v_what = PyCell::new(py_pos(pos, kw, 2, "what", py_missing()));
	let v_text = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal")))) {
		v_text.set(py_string(py_str_of(py_get_attr(v_expr.get(), "value"))));
		if py_truthy(&py_unary_op("not", { let tmp1 = py_starts_with(v_text.get(), py_tuple_of(vec![py_str("https://"), py_str("http://"), py_str("attachment://")])); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_compare(py_len(v_text.get()), py_int(2048)) <= 0) } })) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " は https:// か http:// で始まるURLにしてください。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_embed(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_embed = PyCell::new(py_pos(pos, kw, 0, "embed", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_kw_dict(vec![]))));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_bool(false)));
	let v_expr = PyCell::new(py_nil());
	let v_field_decl = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_limits = PyCell::new(py_nil());
	let v_line = PyCell::new(py_nil());
	let v_seen = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	v_seen.set(py_builtin("set", &[], &py_kw_dict(vec![])));
	v_limits.set(py_dict_of(vec![py_str("title"), py_int(256), py_str("description"), py_int(4096), py_str("footer"), py_int(2048), py_str("author"), py_int(256)]));
	for tmp1 in py_iter(&py_get_attr(v_embed.get(), "items")) {
		let tmp2 = py_unpack(tmp1, 3);
		v_key.set(tmp2[0].clone());
		v_expr.set(tmp2[1].clone());
		v_line.set(tmp2[2].clone());
		if py_truthy(&py_bool(py_in(v_key.get(), v_seen.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["embed の ".to_string(), py_str_of(v_key.get()), " が重なっています。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
		}
		let _ = py_add(v_seen.get(), v_key.get());
		let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_key.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		if py_truthy(&{ let tmp3 = py_bool(py_in(v_key.get(), v_limits.get())); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal"))) } }) {
			if py_truthy(&py_bool(py_compare(py_len(py_string(py_str_of(py_get_attr(v_expr.get(), "value")))), py_index(v_limits.get(), v_key.get())) > 0)) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["embed の ".to_string(), py_str_of(v_key.get()), " は".to_string(), py_str_of(py_index(v_limits.get(), v_key.get())), "文字以内にしてください。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&{ let tmp4 = py_bool(py_eq(v_key.get(), py_str("color"))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal"))) } }) {
			if py_truthy(&py_unary_op("not", py_call(py_module_attr("re", "fullmatch"), &[py_str("#[0-9A-Fa-f]{6}"), py_string(py_str_of(py_get_attr(v_expr.get(), "value")))], &py_kw_dict(vec![])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("color は #RRGGBB の形で書いてください。"), v_line.get()], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("url"), py_str("thumbnail"), py_str("image"), py_str("author_url"), py_str("author_icon"), py_str("footer_icon")])))) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_url"), &[v_expr.get(), v_line.get(), py_string(["embed の ".to_string(), py_str_of(v_key.get())].concat())], &py_kw_dict(vec![]));
		}
		if py_truthy(&{ let tmp5 = py_bool(py_eq(v_key.get(), py_str("timestamp"))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal"))) } }) {
			v_text.set(py_string(py_str_of(py_get_attr(v_expr.get(), "value"))));
			if py_truthy(&{ let tmp6 = py_bool(!py_eq(v_text.get(), py_str("now"))); if !py_truthy(&tmp6) { tmp6 } else { py_unary_op("not", py_call(py_module_attr("re", "fullmatch"), &[py_str("\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}(:\\d{2})?(\\.\\d+)?(Z|[+-]\\d{2}:?\\d{2})?"), v_text.get()], &py_kw_dict(vec![]))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("timestamp は now か ISO 8601 形式（例: \"2026-12-23T12:00:00+09:00\"）で書いてください。"), v_line.get()], &py_kw_dict(vec![])));
			}
		}
	}
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_embed.get(), "fields")), py_int(25)) > 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("embed の field は25件までです。"), py_get_attr(v_embed.get(), "line")], &py_kw_dict(vec![])));
	}
	for tmp7 in py_iter(&py_get_attr(v_embed.get(), "fields")) {
		v_field_decl.set(tmp7);
		let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_field_decl.get(), "name"), v_scope.get(), v_context.get(), py_str("field 名"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "_check_text_expr"), &[py_get_attr(v_field_decl.get(), "value"), v_scope.get(), v_context.get(), py_str("field の値"), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		if py_truthy(&{ let tmp8 = py_bool(py_is_instance(py_get_attr(v_field_decl.get(), "name"), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_compare(py_len(py_string(py_str_of(py_get_attr(py_get_attr(v_field_decl.get(), "name"), "value")))), py_int(256)) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("field 名は256文字以内にしてください。"), py_get_attr(v_field_decl.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp9 = py_bool(py_is_instance(py_get_attr(v_field_decl.get(), "value"), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp9) { tmp9 } else { py_bool(py_compare(py_len(py_string(py_str_of(py_get_attr(py_get_attr(v_field_decl.get(), "value"), "value")))), py_int(1024)) > 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("field の値は1024文字以内にしてください。"), py_get_attr(v_field_decl.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	if py_truthy(&{ let tmp10 = py_unary_op("not", py_get_attr(v_embed.get(), "items")); if !py_truthy(&tmp10) { tmp10 } else { py_unary_op("not", py_get_attr(v_embed.get(), "fields")) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("embed が空です。"), py_get_attr(v_embed.get(), "line")], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_text_expr(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_what = PyCell::new(py_pos(pos, kw, 3, "what", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_builtin("frozenset", &[], &py_kw_dict(vec![]))));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_bool(false)));
	let v_value_type = PyCell::new(py_nil());
	v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("string"), py_str("number"), py_str("boolean"), py_str("unknown")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " は文字列にしてください。".to_string()].concat()), py_get_attr_call(v_expr.get(), py_str("line"), py_int(1), true)], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__require_literal(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v_what = PyCell::new(py_pos(pos, kw, 2, "what", py_missing()));
	if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal"))))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), "は固定の文字列にしてください。再起動後も部品を復元するためです。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_expr(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_kw_dict(vec![]))));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_bool(false)));
	let v_decl = PyCell::new(py_nil());
	let v_field_decl = PyCell::new(py_nil());
	let v_filename = PyCell::new(py_nil());
	let v_index_type = PyCell::new(py_nil());
	let v_item = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_operand_type = PyCell::new(py_nil());
	let v_part = PyCell::new(py_nil());
	let v_props = PyCell::new(py_nil());
	let v_scope_name = PyCell::new(py_nil());
	let v_seen_keys = PyCell::new(py_nil());
	let v_store_scopes = PyCell::new(py_nil());
	let v_target_type = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_filename.set(py_get_attr_call(v_expr.get(), py_str("filename"), py_nil(), true));
	if py_truthy(&v_filename.get()) {
		let _ = py_set_attr(v_self.get(), "_current_filename", v_filename.get());
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Literal")))) {
		if py_truthy(&py_bool(py_is(py_get_attr(v_expr.get(), "value"), py_nil()))) {
			return py_str("none");
		}
		if py_truthy(&py_bool(py_is_instance(py_get_attr(v_expr.get(), "value"), py_type_value("bool")))) {
			return py_str("boolean");
		}
		if py_truthy(&py_bool(py_is_instance(py_get_attr(v_expr.get(), "value"), py_type_value("str")))) {
			let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[py_get_attr(v_expr.get(), "value"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
			return py_str("string");
		}
		if py_truthy(&py_bool(py_is_instance(py_get_attr(v_expr.get(), "value"), py_tuple_of(vec![py_type_value("int"), py_type_value("float")])))) {
			return py_str("number");
		}
		return py_str("unknown");
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "ListLiteral")))) {
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "items")), py_int(10000)) > 0)) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("リストは10000件までです。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		for tmp1 in py_iter(&py_get_attr(v_expr.get(), "items")) {
			v_item.set(tmp1);
			let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_item.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
		v_seen_keys.set(py_builtin("set", &[], &py_kw_dict(vec![])));
		for tmp2 in py_iter(&py_get_attr(v_expr.get(), "items")) {
			let tmp3 = py_unpack(tmp2, 2);
			v_key.set(tmp3[0].clone());
			v_value.set(tmp3[1].clone());
			if py_truthy(&py_bool(py_in(v_key.get(), v_seen_keys.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["レコードのキー ".to_string(), py_str_of(v_key.get()), " が重なっています。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_add(v_seen_keys.get(), v_key.get());
			let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_value.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		}
		return py_str("record");
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Index")))) {
		v_target_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_expr.get(), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		v_index_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_expr.get(), "index"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_eq(v_target_type.get(), py_str("record")))) {
			if py_truthy(&py_bool(!py_in(v_index_type.get(), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("レコードのキーは文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		} else {
			if py_truthy(&py_bool(py_in(v_target_type.get(), py_set_of(vec![py_str("list"), py_str("string"), py_str("unknown")])))) {
				if py_truthy(&py_bool(!py_in(v_index_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("添字は整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
			} else {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("添字を使えるのはリスト・文字列・レコードです。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		return { if py_truthy(&py_bool(py_eq(v_target_type.get(), py_str("string")))) { py_str("string") } else { py_str("unknown") } };
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "StringTemplate")))) {
		for tmp4 in py_iter(&py_get_attr(v_expr.get(), "parts")) {
			v_part.set(tmp4);
			if py_truthy(&py_bool(py_is_instance(v_part.get(), py_type_value("str")))) {
				let _ = py_call(py_get_attr(v_self.get(), "_warn_token_like"), &[v_part.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
			} else {
				let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_part.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
			}
		}
		return py_str("string");
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Var")))) {
		if py_truthy(&py_bool(!py_in(py_get_attr(v_expr.get(), "name"), v_scope.get()))) {
			v_store_scopes.set(py_dict_of(vec![py_str("guild_store"), py_str("guild"), py_str("member_store"), py_str("member"), py_str("global_store"), py_str("global")]));
			if py_truthy(&py_bool(py_in(py_get_attr(v_expr.get(), "name"), v_store_scopes.get()))) {
				v_scope_name.set(py_index(v_store_scopes.get(), py_get_attr(v_expr.get(), "name")));
				if py_truthy(&py_bool(!py_in(v_scope_name.get(), py_get_attr(v_self.get(), "store_decls")))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(py_get_attr(v_expr.get(), "name")), " を使うには store ".to_string(), py_str_of(v_scope_name.get()), " の宣言が必要です。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["この場所では ".to_string(), py_str_of(py_get_attr(v_expr.get(), "name")), " を使えません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["変数 ".to_string(), py_str_of(py_get_attr(v_expr.get(), "name")), " がありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_expr.get(), "name"), v_scope.get()], &py_kw_dict(vec![]))), py_str("最初は let で宣言するか、コマンドの option で受け取ってください。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_expr.get(), "name"), py_str("voice")))) {
			let _ = py_call(py_get_attr(v_self.get(), "_require_voice_intent"), &[py_get_attr(v_expr.get(), "line"), py_str("voice")], &py_kw_dict(vec![]));
		}
		return py_index(v_scope.get(), py_get_attr(v_expr.get(), "name"));
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Property")))) {
		v_target_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_expr.get(), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp5 = py_bool(py_in(v_target_type.get(), py_set_of(vec![py_str("member"), py_str("user")]))); if !py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_bool(py_in(py_get_attr(v_expr.get(), "name"), py_set_of(vec![py_str("status"), py_str("activity"), py_str("activities"), py_str("presence"), py_str("is_on_mobile")]))); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp7) { tmp7 } else { py_bool(!py_in(py_str("guild_presences"), py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "intents"))) } } } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["member.".to_string(), py_str_of(py_get_attr(v_expr.get(), "name")), " を読むには、bot 宣言の intents に guild_presences（特権intent）が必要です。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp8 = py_bool(py_eq(v_target_type.get(), py_str("member"))); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_eq(py_get_attr(v_expr.get(), "name"), py_str("voice_channel"))) } }) {
			let _ = py_call(py_get_attr(v_self.get(), "_require_voice_intent"), &[py_get_attr(v_expr.get(), "line"), py_str("member.voice_channel")], &py_kw_dict(vec![]));
		}
		if py_truthy(&{ let tmp9 = py_bool(py_eq(v_target_type.get(), py_str("message"))); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_bool(py_in(py_get_attr(v_expr.get(), "name"), py_set_of(vec![py_str("content"), py_str("clean_content")]))); if !py_truthy(&tmp10) { tmp10 } else { { let tmp11 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_in(py_str("message_content"), py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "intents"))) } } } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("message.content を読むには、bot 宣言の intents に message_content が必要です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_starts_with(v_target_type.get(), py_str("store_"))) {
			v_decl.set(py_dict_get(py_get_attr(v_self.get(), "store_decls"), py_call(py_get_attr(v_target_type.get(), "removeprefix"), &[py_str("store_")], &py_kw_dict(vec![])), py_nil()));
			if py_truthy(&py_bool(!py_is(v_decl.get(), py_nil()))) {
				for tmp12 in py_iter(&py_get_attr(v_decl.get(), "fields")) {
					v_field_decl.set(tmp12);
					if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.get(), "name"), py_get_attr(v_expr.get(), "name")))) {
						return { if py_truthy(&py_bool(py_eq(py_get_attr(v_field_decl.get(), "type_name"), py_str("dict")))) { py_str("record") } else { py_get_attr(v_field_decl.get(), "type_name") } };
					}
				}
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_bin_op("+", py_bin_op("+", py_string([py_str_of(py_call(py_get_attr(v_target_type.get(), "removeprefix"), &[py_str("store_")], &py_kw_dict(vec![]))), "_store に項目 ".to_string(), py_str_of(py_get_attr(v_expr.get(), "name")), " がありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_expr.get(), "name"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_decl.get(), "fields")) {
	v_f.set(tmp2);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))), py_str("使えるのは ")), py_join(py_str("、"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_decl.get(), "fields")) {
	v_f.set(tmp2);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
})), py_str(" です。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&py_bool(py_eq(v_target_type.get(), py_str("record")))) {
			return { if py_truthy(&py_bool(py_in(py_get_attr(v_expr.get(), "name"), py_set_of(vec![py_str("count"), py_str("length")])))) { py_str("number") } else { py_str("unknown") } };
		}
		if py_truthy(&py_bool(py_eq(v_target_type.get(), py_str("list")))) {
			if py_truthy(&py_bool(py_in(py_get_attr(v_expr.get(), "name"), py_set_of(vec![py_str("count"), py_str("length")])))) {
				return py_str("number");
			}
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["リストにはプロパティ ".to_string(), py_str_of(py_get_attr(v_expr.get(), "name")), " がありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_expr.get(), "name"), py_set_of(vec![py_str("count"), py_str("length")])], &py_kw_dict(vec![]))), py_str("count(リスト) を使ってください。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(v_target_type.get(), py_str("string")))) {
			if py_truthy(&py_bool(py_in(py_get_attr(v_expr.get(), "name"), py_set_of(vec![py_str("count"), py_str("length")])))) {
				return py_str("number");
			}
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["文字列にはプロパティ ".to_string(), py_str_of(py_get_attr(v_expr.get(), "name")), " がありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_expr.get(), "name"), py_set_of(vec![py_str("count"), py_str("length")])], &py_kw_dict(vec![]))), py_str("count(文字列) を使ってください。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_props.set(py_dict_get(G_CHECKER_PROPERTIES.with(|c| c.borrow().clone()), v_target_type.get(), py_nil()));
		if py_truthy(&py_bool(py_is(v_props.get(), py_nil()))) {
			if py_truthy(&py_bool(py_eq(v_target_type.get(), py_str("unknown")))) {
				return py_str("unknown");
			}
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_target_type.get(), v_target_type.get())), "にはプロパティ ".to_string(), py_str_of(py_get_attr(v_expr.get(), "name")), " がありません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_get_attr(v_expr.get(), "name"), v_props.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_string([py_str_of(py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_target_type.get(), v_target_type.get())), "にはプロパティ ".to_string(), py_str_of(py_get_attr(v_expr.get(), "name")), " がありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_expr.get(), "name"), v_props.get()], &py_kw_dict(vec![]))), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_index(v_props.get(), py_get_attr(v_expr.get(), "name"));
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Unary")))) {
		v_operand_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_expr.get(), "operand"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_eq(py_get_attr(v_expr.get(), "op"), py_str("exists")))) {
			return py_str("boolean");
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_expr.get(), "op"), py_str("not")))) {
			if py_truthy(&py_bool(!py_in(v_operand_type.get(), py_set_of(vec![py_str("boolean"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("not の後ろは真偽値にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("boolean");
		}
		if py_truthy(&py_bool(!py_in(v_operand_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("- の後ろは数値にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("number");
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Binary")))) {
		return py_call(py_get_attr(v_self.get(), "_check_binary"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_tuple_of(vec![py_module_attr("ast_nodes", "Send"), py_module_attr("ast_nodes", "Reply"), py_module_attr("ast_nodes", "Followup")])))) {
		let _ = py_call(py_get_attr(v_self.get(), "_check_statement"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		return py_str("message");
	}
	if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Call")))) {
		return py_call(py_get_attr(v_self.get(), "_check_call"), &[v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("知らない式です。"), py_get_attr_call(v_expr.get(), py_str("line"), py_int(1), true)], &py_kw_dict(vec![])));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_call(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_missing()));
	let v__param = PyCell::new(py_nil());
	let v_actual = PyCell::new(py_nil());
	let v_allowed = PyCell::new(py_nil());
	let v_arg_types = PyCell::new(py_nil());
	let v_builtin_result = PyCell::new(py_nil());
	let v_decl = PyCell::new(py_nil());
	let v_expected = PyCell::new(py_nil());
	let v_known = PyCell::new(py_nil());
	let v_label = PyCell::new(py_nil());
	let v_list_methods = PyCell::new(py_nil());
	let v_method = PyCell::new(py_nil());
	let v_missing = PyCell::new(py_nil());
	let v_missing_bot = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_record_methods = PyCell::new(py_nil());
	let v_require = PyCell::new(py_nil());
	let v_scope_name = PyCell::new(py_nil());
	let v_string_methods = PyCell::new(py_nil());
	let v_table = PyCell::new(py_nil());
	let v_target_type = PyCell::new(py_nil());
	let v_types = PyCell::new(py_nil());
	let v_wanted = PyCell::new(py_nil());
	v_arg_types.set({
let v_context = v_context.clone();
let v_expr = v_expr.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_scope = v_scope.clone();
let v_self = v_self.clone();
py_func_closure("arg_types", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
return {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_arg = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_expr.get(), "args")) {
	v_arg.set(tmp2);
	tmp1_out.push(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
};
}))
});
	v_require.set({
let v_expr = v_expr.clone();
let v_self = v_self.clone();
py_func_closure("require", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let v_counts = PyCell::new(py_pos(pos, kw, 0, "counts", py_missing()));
let v_what = PyCell::new(py_pos(pos, kw, 1, "what", py_missing()));
if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), v_counts.get()))) {
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " の引数の数が正しくありません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
}
py_nil()
}))
});
	if py_truthy(&py_bool(py_is_instance(py_get_attr(v_expr.get(), "func"), py_module_attr("ast_nodes", "Var")))) {
		v_name.set(py_get_attr(py_get_attr(v_expr.get(), "func"), "name"));
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("member_store_for"), py_str("guild_store_for")])))) {
			v_scope_name.set({ if py_truthy(&py_bool(py_eq(v_name.get(), py_str("member_store_for")))) { py_str("member") } else { py_str("guild") } });
			if py_truthy(&py_bool(!py_in(v_scope_name.get(), py_get_attr(v_self.get(), "store_decls")))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " を使うには store ".to_string(), py_str_of(v_scope_name.get()), " の宣言が必要です。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), v_name.get()], &py_kw_dict(vec![]));
			v_types.set(py_call(v_arg_types.get(), &[], &py_kw_dict(vec![])));
			v_allowed.set({ if py_truthy(&py_bool(py_eq(v_scope_name.get(), py_str("member")))) { py_set_of(vec![py_str("member"), py_str("user"), py_str("unknown")]) } else { py_set_of(vec![py_str("guild"), py_str("unknown")]) } });
			if py_truthy(&py_bool(!py_in(py_index(v_types.get(), py_int(0)), v_allowed.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の引数が正しくありません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_string(["store_".to_string(), py_str_of(v_scope_name.get())].concat());
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("find_channel"), py_str("find_role"), py_str("find_member"), py_str("search_members"), py_str("list_members"), py_str("fetch_member"), py_str("create_dm"), py_str("open_dm"), py_str("role_members"), py_str("list_roles"), py_str("search_roles"), py_str("list_channels"), py_str("search_channels"), py_str("list_categories"), py_str("create_invite"), py_str("list_invites"), py_str("create_webhook"), py_str("list_webhooks"), py_str("create_role"), py_str("create_channel"), py_str("create_thread"), py_str("create_forum_post"), py_str("list_threads"), py_str("find_thread"), py_str("create_forum_tag"), py_str("list_forum_tags"), py_str("start_stage"), py_str("stage_instance"), py_str("create_scheduled_event"), py_str("list_scheduled_events"), py_str("find_scheduled_event"), py_str("fetch_audit_logs"), py_str("create_automod_rule"), py_str("list_automod_rules"), py_str("create_emoji"), py_str("list_emojis"), py_str("find_emoji"), py_str("create_sticker"), py_str("list_stickers"), py_str("find_sticker"), py_str("create_soundboard_sound"), py_str("list_soundboard_sounds"), py_str("find_soundboard_sound")])))) {
			return py_call(py_get_attr(v_self.get(), "_check_community_builtin"), &[v_name.get(), v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
		}
		v_decl.set(py_dict_get(py_get_attr(v_self.get(), "function_decls"), v_name.get(), py_nil()));
		if py_truthy(&py_bool(!py_is(v_decl.get(), py_nil()))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_len(py_get_attr(v_decl.get(), "params"))]), v_name.get()], &py_kw_dict(vec![]));
			v_types.set(py_call(v_arg_types.get(), &[], &py_kw_dict(vec![])));
			for tmp1 in py_iter(&py_builtin("zip", &[py_get_attr(v_decl.get(), "params"), v_types.get()], &py_kw_dict(vec![]))) {
				let tmp2 = py_unpack(tmp1, 2);
				let tmp3 = py_unpack(tmp2[0].clone(), 2);
				v__param.set(tmp3[0].clone());
				v_expected.set(tmp3[1].clone());
				v_actual.set(tmp2[1].clone());
				if py_truthy(&py_bool(py_in(v_expected.get(), py_tuple_of(vec![py_str("dict"), py_str("datetime")])))) {
					v_expected.set(py_str("record"));
				}
				if py_truthy(&{ let tmp4 = py_bool(!py_eq(v_expected.get(), py_str("unknown"))); if !py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_bool(!py_eq(v_actual.get(), py_str("unknown"))); if !py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_bool(!py_eq(v_expected.get(), v_actual.get())); if !py_truthy(&tmp6) { tmp6 } else { py_bool(!py_eq(py_set_of(vec![v_expected.get(), v_actual.get()]), py_set_of(vec![py_str("member"), py_str("user")]))) } } } } } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["関数 ".to_string(), py_str_of(v_name.get()), " の引数は".to_string(), py_str_of(py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_expected.get(), v_expected.get())), "にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
			}
			v_missing.set(py_bin_op("-", py_builtin("set", &[py_get_attr(v_decl.get(), "permissions")], &py_kw_dict(vec![])), py_builtin("set", &[py_get_attr(v_self.get(), "_actor_permissions")], &py_kw_dict(vec![]))));
			if py_truthy(&{ let tmp7 = v_missing.get(); if !py_truthy(&tmp7) { tmp7 } else { py_bool(!py_in(py_str("administrator"), py_get_attr(v_self.get(), "_actor_permissions"))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["関数 ".to_string(), py_str_of(v_name.get()), " には permission ".to_string()].concat()), py_join(py_str("、"), py_builtin("sorted", &[v_missing.get()], &py_kw_dict(vec![])))), py_str(" の宣言が必要です。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			v_missing_bot.set(py_bin_op("-", py_builtin("set", &[py_get_attr(v_decl.get(), "bot_permissions")], &py_kw_dict(vec![])), py_builtin("set", &[v_permissions.get()], &py_kw_dict(vec![]))));
			if py_truthy(&{ let tmp8 = v_missing_bot.get(); if !py_truthy(&tmp8) { tmp8 } else { py_bool(!py_in(py_str("administrator"), v_permissions.get())) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["関数 ".to_string(), py_str_of(v_name.get()), " には bot_permission ".to_string()].concat()), py_join(py_str("、"), py_builtin("sorted", &[v_missing_bot.get()], &py_kw_dict(vec![])))), py_str("（または permission）の宣言が必要です。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_get_attr(v_decl.get(), "bot_owner_only")) {
				let _ = py_set_attr(v_self.get(), "_uses_bot_owner", py_bool(true));
				if py_truthy(&py_unary_op("not", py_get_attr(v_self.get(), "_actor_bot_owner_only"))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["関数 ".to_string(), py_str_of(v_name.get()), " には bot_owner_only の宣言が必要です。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
			}
			if py_truthy(&{ let tmp9 = py_get_attr(v_decl.get(), "guild_only"); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_bool(!py_in(v_context.get(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp10) { tmp10 } else { py_unary_op("not", v_guild_only.get()) } } } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["関数 ".to_string(), py_str_of(v_name.get()), " はサーバー内だけの操作です。guild_only を宣言してください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("unknown");
		}
		v_builtin_result.set(py_call(py_get_attr(v_self.get(), "_check_builtin"), &[v_name.get(), v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_is(v_builtin_result.get(), py_nil()))) {
			return v_builtin_result.get();
		}
		v_known.set(py_bin_op("+", {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "functions")) {
	v_f.set(tmp2);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
}, py_list_of(vec![py_str("append"), py_str("count"), py_str("len"), py_str("text"), py_str("number"), py_str("integer"), py_str("random"), py_str("choice"), py_str("member_store_for"), py_str("guild_store_for"), py_str("env"), py_str("env_list")])));
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string([py_str_of(v_name.get()), " は呼び出せません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_name.get(), v_known.get()], &py_kw_dict(vec![]))), py_string(["関数は fn ".to_string(), py_str_of(v_name.get()), "(...) で宣言してください。".to_string()].concat())), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_is_instance(py_get_attr(v_expr.get(), "func"), py_module_attr("ast_nodes", "Property")))) {
		v_target_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(py_get_attr(v_expr.get(), "func"), "target"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
		v_method.set(py_get_attr(py_get_attr(v_expr.get(), "func"), "name"));
		if py_truthy(&py_bool(py_in(v_target_type.get(), py_set_of(vec![py_str("string"), py_str("record"), py_str("list")])))) {
			v_string_methods.set(py_dict_of(vec![py_str("trim"), py_str("string"), py_str("strip"), py_str("string"), py_str("lower"), py_str("string"), py_str("upper"), py_str("string"), py_str("title_case"), py_str("string"), py_str("capitalize"), py_str("string"), py_str("reverse"), py_str("string"), py_str("lines"), py_str("list"), py_str("words"), py_str("list"), py_str("replace"), py_str("string"), py_str("split"), py_str("list"), py_str("starts_with"), py_str("boolean"), py_str("ends_with"), py_str("boolean"), py_str("contains"), py_str("boolean"), py_str("index_of"), py_str("number"), py_str("last_index_of"), py_str("number"), py_str("substring"), py_str("string"), py_str("repeat"), py_str("string"), py_str("pad_left"), py_str("string"), py_str("pad_right"), py_str("string"), py_str("remove_prefix"), py_str("string"), py_str("remove_suffix"), py_str("string"), py_str("matches"), py_str("boolean"), py_str("truncate"), py_str("string"), py_str("count"), py_str("number"), py_str("length"), py_str("number")]));
			v_record_methods.set(py_dict_of(vec![py_str("keys"), py_str("list"), py_str("values"), py_str("list"), py_str("entries"), py_str("list"), py_str("get"), py_str("unknown"), py_str("set"), py_str("record"), py_str("remove"), py_str("unknown"), py_str("has"), py_str("boolean"), py_str("merge"), py_str("record"), py_str("count"), py_str("number"), py_str("length"), py_str("number")]));
			v_list_methods.set(py_dict_of(vec![py_str("count"), py_str("number"), py_str("length"), py_str("number"), py_str("contains"), py_str("boolean"), py_str("index_of"), py_str("number"), py_str("join"), py_str("string"), py_str("first"), py_str("unknown"), py_str("last"), py_str("unknown"), py_str("append"), py_str("list"), py_str("push"), py_str("list"), py_str("sorted"), py_str("list"), py_str("sort"), py_str("list"), py_str("reversed"), py_str("list"), py_str("reverse"), py_str("list"), py_str("unique"), py_str("list")]));
			v_table.set(py_index(py_dict_of(vec![py_str("string"), v_string_methods.get(), py_str("record"), v_record_methods.get(), py_str("list"), v_list_methods.get()]), v_target_type.get()));
			if py_truthy(&py_bool(!py_in(v_method.get(), v_table.get()))) {
				v_label.set(py_index(py_dict_of(vec![py_str("string"), py_str("文字列"), py_str("record"), py_str("辞書"), py_str("list"), py_str("リスト")]), v_target_type.get()));
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_string([py_str_of(v_label.get()), "にメソッド ".to_string(), py_str_of(v_method.get()), " はありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_method.get(), v_table.get()], &py_kw_dict(vec![]))), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			let _ = py_call(v_arg_types.get(), &[], &py_kw_dict(vec![]));
			return py_index(v_table.get(), v_method.get());
		}
		if py_truthy(&{ let tmp11 = py_bool(py_eq(v_target_type.get(), py_str("guild"))); if !py_truthy(&tmp11) { tmp11 } else { py_bool(py_in(v_method.get(), py_set_of(vec![py_str("channel"), py_str("role"), py_str("member"), py_str("category")]))) } }) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_string(["guild.".to_string(), py_str_of(v_method.get())].concat())], &py_kw_dict(vec![]));
			v_types.set(py_call(v_arg_types.get(), &[], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(!py_in(py_index(v_types.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["guild.".to_string(), py_str_of(v_method.get()), " の引数は文字列にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_index(py_dict_of(vec![py_str("channel"), py_str("channel"), py_str("role"), py_str("role"), py_str("member"), py_str("member"), py_str("category"), py_str("channel")]), v_method.get());
		}
		if py_truthy(&{ let tmp12 = py_bool(py_eq(v_target_type.get(), py_str("role"))); if !py_truthy(&tmp12) { tmp12 } else { py_bool(py_eq(v_method.get(), py_str("has_member"))) } }) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("role.has_member")], &py_kw_dict(vec![]));
			v_types.set(py_call(v_arg_types.get(), &[], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(!py_in(py_index(v_types.get(), py_int(0)), py_set_of(vec![py_str("member"), py_str("user"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("role.has_member の引数はメンバーにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("boolean");
		}
		if py_truthy(&{ let tmp13 = py_bool(py_in(v_target_type.get(), py_set_of(vec![py_str("member"), py_str("user")]))); if !py_truthy(&tmp13) { tmp13 } else { py_bool(py_in(v_method.get(), py_set_of(vec![py_str("has_role"), py_str("has_any_role"), py_str("has_all_roles")]))) } }) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_string(["member.".to_string(), py_str_of(v_method.get())].concat())], &py_kw_dict(vec![]));
			v_types.set(py_call(v_arg_types.get(), &[], &py_kw_dict(vec![])));
			v_allowed.set({ if py_truthy(&py_bool(py_eq(v_method.get(), py_str("has_role")))) { py_set_of(vec![py_str("role"), py_str("string"), py_str("unknown")]) } else { py_set_of(vec![py_str("list"), py_str("unknown")]) } });
			if py_truthy(&py_bool(!py_in(py_index(v_types.get(), py_int(0)), v_allowed.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["member.".to_string(), py_str_of(v_method.get()), " の引数が正しくありません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("boolean");
		}
		if py_truthy(&{ let tmp14 = py_bool(py_in(v_target_type.get(), py_set_of(vec![py_str("member"), py_str("user"), py_str("role")]))); if !py_truthy(&tmp14) { tmp14 } else { py_bool(py_in(v_method.get(), py_set_of(vec![py_str("has_permission"), py_str("has_any_permission"), py_str("has_all_permissions"), py_str("permissions")]))) } }) {
			if py_truthy(&py_bool(py_eq(v_method.get(), py_str("permissions")))) {
				let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0), py_int(1)]), py_string([py_str_of(v_target_type.get()), ".permissions".to_string()].concat())], &py_kw_dict(vec![]));
			} else {
				if py_truthy(&py_bool(py_eq(v_method.get(), py_str("has_permission")))) {
					let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_string([py_str_of(v_target_type.get()), ".has_permission".to_string()].concat())], &py_kw_dict(vec![]));
				} else {
					let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_string([py_str_of(v_target_type.get()), ".".to_string(), py_str_of(v_method.get())].concat())], &py_kw_dict(vec![]));
				}
			}
			v_types.set(py_call(v_arg_types.get(), &[], &py_kw_dict(vec![])));
			if py_truthy(&{ let tmp15 = py_bool(!py_eq(v_method.get(), py_str("permissions"))); if !py_truthy(&tmp15) { tmp15 } else { v_types.get() } }) {
				v_wanted.set({ if py_truthy(&py_bool(py_eq(v_method.get(), py_str("has_permission")))) { py_set_of(vec![py_str("string"), py_str("unknown")]) } else { py_set_of(vec![py_str("list"), py_str("unknown")]) } });
				if py_truthy(&py_bool(!py_in(py_index(v_types.get(), py_int(0)), v_wanted.get()))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_method.get()), " の引数が正しくありません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
				let _ = py_call(py_get_attr(v_self.get(), "_check_permission_name_literal"), &[v_expr.get()], &py_kw_dict(vec![]));
			}
			if py_truthy(&{ let tmp16 = py_bool(py_compare(py_len(v_types.get()), py_int(1)) > 0); if !py_truthy(&tmp16) { tmp16 } else { py_bool(!py_in(py_index(v_types.get(), py_int(1)), py_set_of(vec![py_str("channel"), py_str("thread"), py_str("unknown")]))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_method.get()), " の2番目はチャンネルにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return { if py_truthy(&py_bool(py_eq(v_method.get(), py_str("permissions")))) { py_str("list") } else { py_str("boolean") } };
		}
		if py_truthy(&{ let tmp17 = py_bool(py_in(v_target_type.get(), py_set_of(vec![py_str("channel"), py_str("thread")]))); if !py_truthy(&tmp17) { tmp17 } else { py_bool(py_eq(v_method.get(), py_str("permissions_for"))) } }) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("channel.permissions_for")], &py_kw_dict(vec![]));
			v_types.set(py_call(v_arg_types.get(), &[], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(!py_in(py_index(v_types.get(), py_int(0)), py_set_of(vec![py_str("member"), py_str("user"), py_str("role"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("channel.permissions_for の引数はメンバーかロールにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("list");
		}
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(py_dict_get(G_CHECKER__TYPE_NAMES_JA.with(|c| c.borrow().clone()), v_target_type.get(), v_target_type.get())), "にメソッド ".to_string(), py_str_of(v_method.get()), " はありません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("この形の呼び出しは使えません。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_permission_name_literal(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_first = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_names = PyCell::new(py_nil());
	if py_truthy(&py_unary_op("not", py_get_attr(v_expr.get(), "args"))) {
		return py_nil();
	}
	v_first.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)));
	v_names.set(py_list_of(vec![]));
	if py_truthy(&{ let tmp1 = py_bool(py_is_instance(v_first.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance(py_get_attr(v_first.get(), "value"), py_type_value("str"))) } }) {
		v_names.set(py_list_of(vec![py_get_attr(v_first.get(), "value")]));
	} else {
		if py_truthy(&py_bool(py_is_instance(v_first.get(), py_module_attr("ast_nodes", "ListLiteral")))) {
			v_names.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_item = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_first.get(), "items")) {
	v_item.set(tmp2);
	if !py_truthy(&{ let tmp3 = py_bool(py_is_instance(v_item.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_is_instance(py_get_attr(v_item.get(), "value"), py_type_value("str"))) } }) { continue; }
	tmp1_out.push(py_string(py_str_of(py_get_attr(v_item.get(), "value"))));
}
py_list_of(tmp1_out)
});
		}
	}
	for tmp2 in py_iter(&v_names.get()) {
		v_name.set(tmp2);
		if py_truthy(&py_bool(!py_in(v_name.get(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_bin_op("+", py_bin_op("+", py_string(["知らない権限 ".to_string(), py_str_of(v_name.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_name.get(), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_str("使えるのは ")), py_join(py_str("、"), G_CHECKER_PERMISSIONS.with(|c| c.borrow().clone()))), py_str(" です。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_community_builtin(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let v_allowed_keys = PyCell::new(py_nil());
	let v_check_limit = PyCell::new(py_nil());
	let v_check_record = PyCell::new(py_nil());
	let v_extensions = PyCell::new(py_nil());
	let v_found = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_keys = PyCell::new(py_nil());
	let v_label = PyCell::new(py_nil());
	let v_options_arg = PyCell::new(py_nil());
	let v_options_index = PyCell::new(py_nil());
	let v_private_value = PyCell::new(py_nil());
	let v_record = PyCell::new(py_nil());
	let v_require = PyCell::new(py_nil());
	let v_require_members_intent = PyCell::new(py_nil());
	let v_second = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	let v_types = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let v_webhook_name = PyCell::new(py_nil());
	v_types.set({
let v_context = v_context.clone();
let v_expr = v_expr.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_scope = v_scope.clone();
let v_self = v_self.clone();
py_func_closure("types", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
return {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_arg = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_expr.get(), "args")) {
	v_arg.set(tmp2);
	tmp1_out.push(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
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
let v_counts = PyCell::new(py_pos(pos, kw, 0, "counts", py_missing()));
let v_shape = PyCell::new(py_pos(pos, kw, 1, "shape", py_missing()));
if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), v_counts.get()))) {
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は ".to_string(), py_str_of(v_shape.get()), " の形で書いてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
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
let v_arg = PyCell::new(py_pos(pos, kw, 0, "arg", py_missing()));
let v_arg_type = PyCell::new(py_pos(pos, kw, 1, "arg_type", py_missing()));
let v_maximum = PyCell::new(py_pos(pos, kw, 2, "maximum", py_missing()));
if py_truthy(&py_bool(!py_in(v_arg_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の件数は整数にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
}
if py_truthy(&py_bool(py_is_instance(v_arg.get(), py_module_attr("ast_nodes", "Literal")))) {
	v_value.set(py_get_attr(v_arg.get(), "value"));
	if py_truthy(&{ let tmp1 = py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")])))); if py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_is_instance(v_value.get(), py_type_value("bool"))); if py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_unary_op("not", py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![])))); if py_truthy(&tmp3) { tmp3 } else { py_unary_op("not", py_bool({ let tmp4 = py_int(1); let tmp5 = v_value.get(); let tmp6 = v_maximum.get(); py_compare(tmp4.clone(), tmp5.clone()) <= 0 && py_compare(tmp5.clone(), tmp6.clone()) <= 0 })) } } } } } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の件数は1〜".to_string(), py_str_of(v_maximum.get()), "の整数にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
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
let v_arg = PyCell::new(py_pos(pos, kw, 0, "arg", py_missing()));
let v_allowed = PyCell::new(py_pos(pos, kw, 1, "allowed", py_missing()));
let v__value = PyCell::new(py_nil());
if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_arg.get(), py_module_attr("ast_nodes", "RecordLiteral"))))) {
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " のオプションはレコードにしてください（例: {reason: \"理由\"}）。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
}
for tmp1 in py_iter(&py_get_attr(v_arg.get(), "items")) {
	let tmp2 = py_unpack(tmp1, 2);
	v_key.set(tmp2[0].clone());
	v__value.set(tmp2[1].clone());
	if py_truthy(&py_bool(!py_in(v_key.get(), v_allowed.get()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string([py_str_of(v_name.get()), " に ".to_string(), py_str_of(v_key.get()), " は書けません。使えるのは ".to_string()].concat()), py_join(py_str("、"), py_builtin("sorted", &[v_allowed.get()], &py_kw_dict(vec![])))), py_str(" です。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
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
if py_truthy(&{ let tmp1 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_str("guild_members"), py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "intents"))) } }) {
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " には bot 宣言の intents に guild_members（特権intent）が必要です。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
}
py_nil()
}))
});
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("find_channel"), py_str("find_role"), py_str("find_member")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str("(guild, 名前かID)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp1 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")]))); if py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は (guild, 名前かID) の形で書いてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_index(py_dict_of(vec![py_str("find_channel"), py_str("channel"), py_str("find_role"), py_str("role"), py_str("find_member"), py_str("member")]), v_name.get());
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("fetch_member")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str("(guild, メンバーID)")], &py_kw_dict(vec![]));
		let _ = py_call(v_require_members_intent.get(), &[], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp2 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")]))); if py_truthy(&tmp2) { tmp2 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("fetch_member は (guild, メンバーID) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("member");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("search_members"), py_str("search_roles"), py_str("search_channels")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(3)]), py_str("(guild, キーワード, 件数)")], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("search_members")))) {
			let _ = py_call(v_require_members_intent.get(), &[], &py_kw_dict(vec![]));
		}
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp3 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")]))); if py_truthy(&tmp3) { tmp3 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は (guild, キーワード, 件数) の形で書いてください。件数は必須です。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_limit.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_index(v_found.get(), py_int(2)), py_int(100)], &py_kw_dict(vec![]));
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("list_members")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str("(guild, 件数)")], &py_kw_dict(vec![]));
		let _ = py_call(v_require_members_intent.get(), &[], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("list_members は (guild, 件数) の形で書いてください。件数は必須です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_limit.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_index(v_found.get(), py_int(1)), py_int(1000)], &py_kw_dict(vec![]));
		return py_str("list");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("list_roles"), py_str("list_categories")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("(guild)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は (guild) の形で書いてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("list_channels")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_str("(guild) か (guild, 種類)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("list_channels は (guild) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)))) {
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("list_channels の種類は文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			v_second.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)));
			if py_truthy(&{ let tmp4 = py_bool(py_is_instance(v_second.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(!py_in(py_get_attr(v_second.get(), "value"), py_set_of(vec![py_str("text"), py_str("voice"), py_str("category"), py_str("news"), py_str("stage_voice"), py_str("forum"), py_str("media"), py_str("public_thread"), py_str("private_thread"), py_str("news_thread")]))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("チャンネルの種類が正しくありません（例: \"text\"、\"voice\"、\"category\"）。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("create_dm"), py_str("open_dm")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("(member)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("member"), py_str("user"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の引数はメンバーにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("channel");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("role_members")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("(role)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("role"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("role_members の引数はロールにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_invite")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_str("(channel) か (channel, {max_age: 秒数})")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("thread"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("create_invite の1番目はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)))) {
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_set_of(vec![py_str("max_age"), py_str("max_uses"), py_str("temporary"), py_str("unique"), py_str("reason")])], &py_kw_dict(vec![]));
			v_record.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)));
			if py_truthy(&py_bool(py_is_instance(v_record.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
				for tmp5 in py_iter(&py_get_attr(v_record.get(), "items")) {
					let tmp6 = py_unpack(tmp5, 2);
					v_key.set(tmp6[0].clone());
					v_value.set(tmp6[1].clone());
					if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))))) {
						continue;
					}
					if py_truthy(&{ let tmp7 = py_bool(py_eq(v_key.get(), py_str("max_age"))); if !py_truthy(&tmp7) { tmp7 } else { py_unary_op("not", { let tmp8 = py_bool(py_is_instance(py_get_attr(v_value.get(), "value"), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))); if !py_truthy(&tmp8) { tmp8 } else { { let tmp9 = py_is_integer(py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_kw_dict(vec![]))); if !py_truthy(&tmp9) { tmp9 } else { py_bool({ let tmp10 = py_int(0); let tmp11 = py_get_attr(v_value.get(), "value"); let tmp12 = py_int(604800); py_compare(tmp10.clone(), tmp11.clone()) <= 0 && py_compare(tmp11.clone(), tmp12.clone()) <= 0 }) } } } }) } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("max_age は0〜604800秒の整数にしてください（0は無期限）。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
					if py_truthy(&{ let tmp13 = py_bool(py_eq(v_key.get(), py_str("max_uses"))); if !py_truthy(&tmp13) { tmp13 } else { py_unary_op("not", { let tmp14 = py_bool(py_is_instance(py_get_attr(v_value.get(), "value"), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))); if !py_truthy(&tmp14) { tmp14 } else { { let tmp15 = py_is_integer(py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_kw_dict(vec![]))); if !py_truthy(&tmp15) { tmp15 } else { py_bool({ let tmp16 = py_int(0); let tmp17 = py_get_attr(v_value.get(), "value"); let tmp18 = py_int(100); py_compare(tmp16.clone(), tmp17.clone()) <= 0 && py_compare(tmp17.clone(), tmp18.clone()) <= 0 }) } } } }) } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("max_uses は0〜100の整数にしてください（0は無制限）。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
				}
			}
		}
		return py_str("invite");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("list_invites")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("(guild) か (channel)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("channel"), py_str("thread"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("list_invites は (guild) か (channel) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_webhook")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str("(channel, 名前)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp19 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("thread"), py_str("unknown")]))); if py_truthy(&tmp19) { tmp19 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("create_webhook は (channel, 名前) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_module_attr("ast_nodes", "Literal")))) {
			v_webhook_name.set(py_strip(py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), "value"))), py_nil(), 0));
			if py_truthy(&{ let tmp23 = py_unary_op("not", py_bool({ let tmp20 = py_int(1); let tmp21 = py_len(v_webhook_name.get()); let tmp22 = py_int(80); py_compare(tmp20.clone(), tmp21.clone()) <= 0 && py_compare(tmp21.clone(), tmp22.clone()) <= 0 })); if py_truthy(&tmp23) { tmp23 } else { { let tmp24 = py_bool(py_in(py_str("discord"), py_lower(v_webhook_name.get()))); if py_truthy(&tmp24) { tmp24 } else { py_bool(py_in(py_str("clyde"), py_lower(v_webhook_name.get()))) } } } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("Webhookの名前は1〜80文字で、discord / clyde を含められません。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_set_of(vec![py_str("reason")])], &py_kw_dict(vec![]));
		}
		return py_str("webhook");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("list_webhooks")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("(channel) か (guild)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("thread"), py_str("guild"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("list_webhooks は (channel) か (guild) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("create_thread"), py_str("create_forum_post")])))) {
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_thread")))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str("(channel, 名前)")], &py_kw_dict(vec![]));
		} else {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(3), py_int(4)]), py_str("(channel, 名前, 本文)")], &py_kw_dict(vec![]));
		}
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp25 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("thread"), py_str("unknown")]))); if py_truthy(&tmp25) { tmp25 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は (channel, 名前) の形で書いてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp26 = py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp26) { tmp26 } else { py_unary_op("not", py_bool({ let tmp27 = py_int(1); let tmp28 = py_len(py_strip(py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), "value"))), py_nil(), 0)); let tmp29 = py_int(100); py_compare(tmp27.clone(), tmp28.clone()) <= 0 && py_compare(tmp28.clone(), tmp29.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("スレッドの名前は1〜100文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_options_index.set({ if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_thread")))) { py_int(2) } else { py_int(3) } });
		if py_truthy(&{ let tmp30 = py_bool(py_eq(v_name.get(), py_str("create_forum_post"))); if !py_truthy(&tmp30) { tmp30 } else { py_bool(!py_in(py_index(v_found.get(), py_int(2)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("create_forum_post の本文は文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_private_value.set(py_bool(false));
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), v_options_index.get()) > 0)) {
			v_allowed_keys.set({ if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_thread")))) { py_set_of(vec![py_str("message"), py_str("private"), py_str("auto_archive_minutes"), py_str("slowmode"), py_str("invitable"), py_str("reason")]) } else { py_set_of(vec![py_str("tags"), py_str("auto_archive_minutes"), py_str("slowmode"), py_str("reason")]) } });
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), v_options_index.get()), v_allowed_keys.get()], &py_kw_dict(vec![]));
			v_record.set(py_index(py_get_attr(v_expr.get(), "args"), v_options_index.get()));
			if py_truthy(&py_bool(py_is_instance(v_record.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
				for tmp31 in py_iter(&py_get_attr(v_record.get(), "items")) {
					let tmp32 = py_unpack(tmp31, 2);
					v_key.set(tmp32[0].clone());
					v_value.set(tmp32[1].clone());
					if py_truthy(&py_bool(py_eq(v_key.get(), py_str("private")))) {
						v_private_value.set({ if py_truthy(&py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal")))) { py_get_attr(v_value.get(), "value") } else { py_nil() } });
					}
					if py_truthy(&py_bool(py_eq(v_key.get(), py_str("tags")))) {
						let _ = py_call(py_get_attr(v_self.get(), "_check_string_list_literal"), &[v_key.get(), v_value.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
					}
					if py_truthy(&{ let tmp33 = py_bool(py_eq(v_key.get(), py_str("auto_archive_minutes"))); if !py_truthy(&tmp33) { tmp33 } else { { let tmp34 = py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp34) { tmp34 } else { py_bool(!py_in(py_get_attr(v_value.get(), "value"), G_COMMANDS_THREAD_AUTO_ARCHIVE_MINUTES.with(|c| c.borrow().clone()))) } } } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("auto_archive_minutes は60、1440、4320、10080のどれかにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
					if py_truthy(&{ let tmp35 = py_bool(py_eq(v_key.get(), py_str("slowmode"))); if !py_truthy(&tmp35) { tmp35 } else { { let tmp36 = py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp36) { tmp36 } else { py_unary_op("not", { let tmp37 = py_is_integer(py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_kw_dict(vec![]))); if !py_truthy(&tmp37) { tmp37 } else { py_bool({ let tmp38 = py_int(0); let tmp39 = py_get_attr(v_value.get(), "value"); let tmp40 = py_int(21600); py_compare(tmp38.clone(), tmp39.clone()) <= 0 && py_compare(tmp39.clone(), tmp40.clone()) <= 0 }) } }) } } } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("slowmode は0〜21600秒の整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
				}
			}
		}
		if py_truthy(&{ let tmp41 = py_bool(py_eq(v_name.get(), py_str("create_forum_post"))); if py_truthy(&tmp41) { tmp41 } else { py_bool(py_is(v_private_value.get(), py_bool(false))) } }) {
			let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		} else {
			if py_truthy(&py_bool(py_is(v_private_value.get(), py_bool(true)))) {
				let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[py_str("create_private_thread"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
			} else {
				let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[py_str("create_thread"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
				let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[py_str("create_private_thread"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
			}
		}
		return py_str("thread");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("list_threads")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_str("(guild) か (channel, 件数)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("channel"), py_str("thread"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("list_threads は (guild) か (channel) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)))) {
			let _ = py_call(v_check_limit.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_index(v_found.get(), py_int(1)), py_int(100)], &py_kw_dict(vec![]));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("find_thread")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str("(guild, 名前かID)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp42 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")]))); if py_truthy(&tmp42) { tmp42 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("find_thread は (guild, 名前かID) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("thread");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_forum_tag")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str("(channel, 名前)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp43 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("unknown")]))); if py_truthy(&tmp43) { tmp43 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("create_forum_tag は (channel, 名前) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp44 = py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp44) { tmp44 } else { py_unary_op("not", py_bool({ let tmp45 = py_int(1); let tmp46 = py_len(py_strip(py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), "value"))), py_nil(), 0)); let tmp47 = py_int(20); py_compare(tmp45.clone(), tmp46.clone()) <= 0 && py_compare(tmp46.clone(), tmp47.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("フォーラムタグの名前は1〜20文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_set_of(vec![py_str("emoji"), py_str("moderated"), py_str("reason")])], &py_kw_dict(vec![]));
		}
		return py_str("forum_tag");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("list_forum_tags")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("(channel)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("list_forum_tags は (channel) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("start_stage")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str("(channel, トピック)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp48 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("unknown")]))); if py_truthy(&tmp48) { tmp48 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("start_stage は (channel, トピック) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp49 = py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp49) { tmp49 } else { py_unary_op("not", py_bool({ let tmp50 = py_int(1); let tmp51 = py_len(py_strip(py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), "value"))), py_nil(), 0)); let tmp52 = py_int(120); py_compare(tmp50.clone(), tmp51.clone()) <= 0 && py_compare(tmp51.clone(), tmp52.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ステージのトピックは1〜120文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_set_of(vec![py_str("privacy"), py_str("send_start_notification"), py_str("scheduled_event"), py_str("reason")])], &py_kw_dict(vec![]));
		}
		return py_str("stage_instance");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("stage_instance")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("(channel)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("stage_instance は (channel) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("stage_instance");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_scheduled_event")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str("(名前, {start_at: 日時})")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("create_scheduled_event の名前は文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp53 = py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp53) { tmp53 } else { py_unary_op("not", py_bool({ let tmp54 = py_int(1); let tmp55 = py_len(py_strip(py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), "value"))), py_nil(), 0)); let tmp56 = py_int(100); py_compare(tmp54.clone(), tmp55.clone()) <= 0 && py_compare(tmp55.clone(), tmp56.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("スケジュールイベントの名前は1〜100文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_set_of(vec![py_str("start_at"), py_str("end_at"), py_str("channel"), py_str("location"), py_str("description"), py_str("entity_type"), py_str("privacy"), py_str("image"), py_str("reason")])], &py_kw_dict(vec![]));
		v_record.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)));
		if py_truthy(&py_bool(py_is_instance(v_record.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
			v_keys.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v__value = PyCell::new(py_nil());
let v_key = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_record.get(), "items")) {
	let tmp3 = py_unpack(tmp2, 2);
	v_key.set(tmp3[0].clone());
	v__value.set(tmp3[1].clone());
	tmp1_out.push(v_key.get());
}
py_set_of(tmp1_out)
});
			if py_truthy(&py_bool(!py_in(py_str("start_at"), v_keys.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("create_scheduled_event には start_at が必要です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			for tmp57 in py_iter(&py_get_attr(v_record.get(), "items")) {
				let tmp58 = py_unpack(tmp57, 2);
				v_key.set(tmp58[0].clone());
				v_value.set(tmp58[1].clone());
				if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))))) {
					continue;
				}
				v_text.set(py_string(py_str_of(py_get_attr(v_value.get(), "value"))));
				if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("start_at"), py_str("end_at")])))) {
					let _ = py_call(py_get_attr(v_self.get(), "_check_datetime_text"), &[v_text.get(), py_get_attr(v_expr.get(), "line"), v_key.get()], &py_kw_dict(vec![]));
				}
				if py_truthy(&{ let tmp59 = py_bool(py_eq(v_key.get(), py_str("entity_type"))); if !py_truthy(&tmp59) { tmp59 } else { py_bool(!py_in(v_text.get(), G_COMMANDS_SCHEDULED_EVENT_ENTITY_TYPES.with(|c| c.borrow().clone()))) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("entity_type は voice、stage_instance、external のどれかにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&{ let tmp60 = py_bool(py_eq(v_key.get(), py_str("privacy"))); if !py_truthy(&tmp60) { tmp60 } else { py_bool(!py_in(v_text.get(), G_COMMANDS_SCHEDULED_EVENT_PRIVACY_LEVELS.with(|c| c.borrow().clone()))) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("privacy は guild_only にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&{ let tmp61 = py_bool(py_eq(v_key.get(), py_str("description"))); if !py_truthy(&tmp61) { tmp61 } else { py_bool(py_compare(py_len(v_text.get()), py_int(1000)) > 0) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("description は1000文字以内にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&{ let tmp62 = py_bool(py_eq(v_key.get(), py_str("location"))); if !py_truthy(&tmp62) { tmp62 } else { py_bool(py_compare(py_len(v_text.get()), py_int(100)) > 0) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("location は100文字以内にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&py_bool(py_eq(v_key.get(), py_str("image")))) {
					let _ = py_call(py_get_attr(v_self.get(), "_check_asset_path"), &[v_text.get(), py_get_attr(v_expr.get(), "line"), v_key.get(), py_set_of(vec![py_str(".png"), py_str(".jpg"), py_str(".jpeg"), py_str(".gif"), py_str(".webp")])], &py_kw_dict(vec![]));
				}
			}
		}
		return py_str("scheduled_event");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("list_scheduled_events")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("(guild)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("list_scheduled_events は (guild) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("find_scheduled_event")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str("(guild, 名前かID)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp63 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")]))); if py_truthy(&tmp63) { tmp63 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("find_scheduled_event は (guild, 名前かID) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("scheduled_event");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("fetch_audit_logs")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str("(guild, 件数)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("fetch_audit_logs は (guild, 件数) の形で書いてください。件数は必須です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_limit.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_index(v_found.get(), py_int(1)), py_int(100)], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_set_of(vec![py_str("action"), py_str("user"), py_str("before"), py_str("after"), py_str("oldest_first")])], &py_kw_dict(vec![]));
			v_record.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)));
			if py_truthy(&py_bool(py_is_instance(v_record.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
				for tmp64 in py_iter(&py_get_attr(v_record.get(), "items")) {
					let tmp65 = py_unpack(tmp64, 2);
					v_key.set(tmp65[0].clone());
					v_value.set(tmp65[1].clone());
					if py_truthy(&{ let tmp66 = py_bool(py_eq(v_key.get(), py_str("action"))); if !py_truthy(&tmp66) { tmp66 } else { { let tmp67 = py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp67) { tmp67 } else { py_bool(!py_in(py_string(py_str_of(py_get_attr(v_value.get(), "value"))), G_COMMANDS_AUDIT_LOG_ACTIONS.with(|c| c.borrow().clone()))) } } } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_string(["知らない監査ログの操作 ".to_string(), py_str_of(py_get_attr(v_value.get(), "value")), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[py_get_attr(v_value.get(), "value"), G_COMMANDS_AUDIT_LOG_ACTIONS.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
				}
			}
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_automod_rule")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str("(名前, {keywords: [...]})")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("create_automod_rule の名前は文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp68 = py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp68) { tmp68 } else { py_unary_op("not", py_bool({ let tmp69 = py_int(1); let tmp70 = py_len(py_strip(py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), "value"))), py_nil(), 0)); let tmp71 = py_int(100); py_compare(tmp69.clone(), tmp70.clone()) <= 0 && py_compare(tmp70.clone(), tmp71.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("AutoModルールの名前は1〜100文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_set_of(vec![py_str("trigger_type"), py_str("event_type"), py_str("keywords"), py_str("regex_patterns"), py_str("presets"), py_str("allow_list"), py_str("mention_limit"), py_str("mention_raid_protection"), py_str("actions"), py_str("alert_channel"), py_str("timeout_minutes"), py_str("custom_message"), py_str("enabled"), py_str("exempt_roles"), py_str("exempt_channels"), py_str("reason")])], &py_kw_dict(vec![]));
		v_record.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)));
		if py_truthy(&py_bool(py_is_instance(v_record.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
			for tmp72 in py_iter(&py_get_attr(v_record.get(), "items")) {
				let tmp73 = py_unpack(tmp72, 2);
				v_key.set(tmp73[0].clone());
				v_value.set(tmp73[1].clone());
				if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("keywords"), py_str("regex_patterns"), py_str("presets"), py_str("allow_list"), py_str("actions")])))) {
					let _ = py_call(py_get_attr(v_self.get(), "_check_string_list_literal"), &[v_key.get(), v_value.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
				}
				if py_truthy(&py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal")))) {
					v_text.set(py_string(py_str_of(py_get_attr(v_value.get(), "value"))));
					if py_truthy(&{ let tmp74 = py_bool(py_eq(v_key.get(), py_str("trigger_type"))); if !py_truthy(&tmp74) { tmp74 } else { py_bool(!py_in(v_text.get(), G_COMMANDS_AUTOMOD_TRIGGER_TYPES.with(|c| c.borrow().clone()))) } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_str("trigger_type は "), py_join(py_str("、"), py_builtin("sorted", &[G_COMMANDS_AUTOMOD_TRIGGER_TYPES.with(|c| c.borrow().clone())], &py_kw_dict(vec![])))), py_str(" のどれかにしてください。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
					if py_truthy(&{ let tmp75 = py_bool(py_eq(v_key.get(), py_str("event_type"))); if !py_truthy(&tmp75) { tmp75 } else { py_bool(!py_in(v_text.get(), G_COMMANDS_AUTOMOD_EVENT_TYPES.with(|c| c.borrow().clone()))) } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("event_type は message_send か member_update にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
					if py_truthy(&{ let tmp76 = py_bool(py_eq(v_key.get(), py_str("custom_message"))); if !py_truthy(&tmp76) { tmp76 } else { py_bool(py_compare(py_len(v_text.get()), py_int(150)) > 0) } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("custom_message は150文字以内にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
					if py_truthy(&{ let tmp77 = py_bool(py_eq(v_key.get(), py_str("mention_limit"))); if !py_truthy(&tmp77) { tmp77 } else { py_unary_op("not", { let tmp78 = py_is_integer(py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_kw_dict(vec![]))); if !py_truthy(&tmp78) { tmp78 } else { py_bool({ let tmp79 = py_int(1); let tmp80 = py_get_attr(v_value.get(), "value"); let tmp81 = py_int(50); py_compare(tmp79.clone(), tmp80.clone()) <= 0 && py_compare(tmp80.clone(), tmp81.clone()) <= 0 }) } }) } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("mention_limit は1〜50の整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
					if py_truthy(&{ let tmp82 = py_bool(py_eq(v_key.get(), py_str("timeout_minutes"))); if !py_truthy(&tmp82) { tmp82 } else { py_unary_op("not", { let tmp83 = py_is_integer(py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_kw_dict(vec![]))); if !py_truthy(&tmp83) { tmp83 } else { py_bool({ let tmp84 = py_int(1); let tmp85 = py_get_attr(v_value.get(), "value"); let tmp86 = py_int(40320); py_compare(tmp84.clone(), tmp85.clone()) <= 0 && py_compare(tmp85.clone(), tmp86.clone()) <= 0 }) } }) } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("timeout_minutes は1〜40320の整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
				}
			}
		}
		return py_str("automod_rule");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("list_automod_rules")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("(guild)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("list_automod_rules は (guild) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("create_emoji"), py_str("create_sticker"), py_str("create_soundboard_sound")])))) {
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str("(名前, ファイルの相対パス)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp87 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")]))); if py_truthy(&tmp87) { tmp87 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は (名前, ファイルの相対パス) の形で書いてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), py_module_attr("ast_nodes", "Literal")))) {
			v_label.set(py_strip(py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), "value"))), py_nil(), 0));
			if py_truthy(&{ let tmp88 = py_bool(py_eq(v_name.get(), py_str("create_emoji"))); if !py_truthy(&tmp88) { tmp88 } else { py_unary_op("not", { let tmp92 = py_bool({ let tmp89 = py_int(2); let tmp90 = py_len(v_label.get()); let tmp91 = py_int(32); py_compare(tmp89.clone(), tmp90.clone()) <= 0 && py_compare(tmp90.clone(), tmp91.clone()) <= 0 }); if !py_truthy(&tmp92) { tmp92 } else { py_str_pred(py_replace(v_label.get(), py_str("_"), py_str(""), py_nil()), 2) } }) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("絵文字の名前は英数字と _ で2〜32文字にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&{ let tmp93 = py_bool(!py_eq(v_name.get(), py_str("create_emoji"))); if !py_truthy(&tmp93) { tmp93 } else { py_unary_op("not", py_bool({ let tmp94 = py_int(2); let tmp95 = py_len(v_label.get()); let tmp96 = py_int(32); py_compare(tmp94.clone(), tmp95.clone()) <= 0 && py_compare(tmp95.clone(), tmp96.clone()) <= 0 })) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の名前は2〜32文字にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_module_attr("ast_nodes", "Literal")))) {
			v_extensions.set({ if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_emoji")))) { py_set_of(vec![py_str(".png"), py_str(".jpg"), py_str(".jpeg"), py_str(".gif")]) } else { { if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_sticker")))) { py_set_of(vec![py_str(".png"), py_str(".apng"), py_str(".gif"), py_str(".json")]) } else { py_set_of(vec![py_str(".mp3"), py_str(".ogg")]) } } } });
			let _ = py_call(py_get_attr(v_self.get(), "_check_asset_path"), &[py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), "value"))), py_get_attr(v_expr.get(), "line"), v_name.get(), v_extensions.get()], &py_kw_dict(vec![]));
		}
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			v_allowed_keys.set(py_index(py_dict_of(vec![py_str("create_emoji"), py_set_of(vec![py_str("roles"), py_str("reason")]), py_str("create_sticker"), py_set_of(vec![py_str("description"), py_str("emoji"), py_str("reason")]), py_str("create_soundboard_sound"), py_set_of(vec![py_str("volume"), py_str("emoji"), py_str("reason")])]), v_name.get()));
			let _ = py_call(v_check_record.get(), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), v_allowed_keys.get()], &py_kw_dict(vec![]));
			v_record.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)));
			if py_truthy(&py_bool(py_is_instance(v_record.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
				for tmp97 in py_iter(&py_get_attr(v_record.get(), "items")) {
					let tmp98 = py_unpack(tmp97, 2);
					v_key.set(tmp98[0].clone());
					v_value.set(tmp98[1].clone());
					if py_truthy(&{ let tmp99 = py_bool(py_eq(v_key.get(), py_str("volume"))); if !py_truthy(&tmp99) { tmp99 } else { { let tmp100 = py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp100) { tmp100 } else { py_unary_op("not", py_bool({ let tmp101 = py_int(0); let tmp102 = py_get_attr(v_value.get(), "value"); let tmp103 = py_int(1); py_compare(tmp101.clone(), tmp102.clone()) <= 0 && py_compare(tmp102.clone(), tmp103.clone()) <= 0 })) } } } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("volume は0〜1にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
					if py_truthy(&{ let tmp104 = py_bool(py_eq(v_key.get(), py_str("description"))); if !py_truthy(&tmp104) { tmp104 } else { { let tmp105 = py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp105) { tmp105 } else { py_bool(py_compare(py_len(py_string(py_str_of(py_get_attr(v_value.get(), "value")))), py_int(100)) > 0) } } } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("description は100文字以内にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
				}
			}
		}
		return py_index(py_dict_of(vec![py_str("create_emoji"), py_str("emoji"), py_str("create_sticker"), py_str("sticker"), py_str("create_soundboard_sound"), py_str("soundboard_sound")]), v_name.get());
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("list_emojis"), py_str("list_stickers"), py_str("list_soundboard_sounds")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("(guild)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は (guild) の形で書いてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("find_emoji"), py_str("find_sticker"), py_str("find_soundboard_sound")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str("(guild, 名前かID)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp106 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("guild"), py_str("unknown")]))); if py_truthy(&tmp106) { tmp106 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は (guild, 名前かID) の形で書いてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_index(py_dict_of(vec![py_str("find_emoji"), py_str("emoji"), py_str("find_sticker"), py_str("sticker"), py_str("find_soundboard_sound"), py_str("soundboard_sound")]), v_name.get());
	}
	let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[v_name.get(), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
	let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2), py_int(3)]), py_str("(名前) など")], &py_kw_dict(vec![]));
	v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の名前は文字列にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp107 = py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp107) { tmp107 } else { py_unary_op("not", py_bool({ let tmp108 = py_int(1); let tmp109 = py_len(py_strip(py_string(py_str_of(py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), "value"))), py_nil(), 0)); let tmp110 = py_int(100); py_compare(tmp108.clone(), tmp109.clone()) <= 0 && py_compare(tmp109.clone(), tmp110.clone()) <= 0 })) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の名前は1〜100文字にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	v_options_arg.set(py_nil());
	if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)) >= 0)) {
		v_second.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)));
		if py_truthy(&py_bool(py_is_instance(v_second.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
			v_options_arg.set(v_second.get());
		} else {
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の2番目は文字列かオプションのレコードにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&{ let tmp111 = py_bool(py_eq(v_name.get(), py_str("create_channel"))); if !py_truthy(&tmp111) { tmp111 } else { { let tmp112 = py_bool(py_is_instance(v_second.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp112) { tmp112 } else { py_bool(!py_in(py_get_attr(v_second.get(), "value"), py_set_of(vec![py_str("text"), py_str("voice"), py_str("category"), py_str("news"), py_str("stage_voice"), py_str("forum"), py_str("media")]))) } } } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("チャンネルの種類は text、voice、category、news、stage_voice、forum、media のどれかです。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				} else {
					if py_truthy(&{ let tmp113 = py_bool(py_eq(v_name.get(), py_str("create_role"))); if !py_truthy(&tmp113) { tmp113 } else { { let tmp114 = py_bool(py_is_instance(v_second.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp114) { tmp114 } else { { let tmp115 = py_get_attr(v_second.get(), "value"); if !py_truthy(&tmp115) { tmp115 } else { py_unary_op("not", py_call(py_module_attr("re", "fullmatch"), &[py_str("#[0-9A-Fa-f]{6}"), py_string(py_str_of(py_get_attr(v_second.get(), "value")))], &py_kw_dict(vec![]))) } } } } } }) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("color は #RRGGBB の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
				}
			}
		}
	}
	if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
		if py_truthy(&py_bool(!py_is(v_options_arg.get(), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " のオプションは1つだけ書けます。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_options_arg.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)));
	}
	if py_truthy(&py_bool(!py_is(v_options_arg.get(), py_nil()))) {
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_channel")))) {
			let _ = py_call(v_check_record.get(), &[v_options_arg.get(), py_set_of(vec![py_str("category"), py_str("topic"), py_str("position"), py_str("slowmode"), py_str("nsfw"), py_str("reason"), py_str("bitrate"), py_str("user_limit"), py_str("default_sort_order"), py_str("default_layout"), py_str("require_tag"), py_str("default_thread_slowmode"), py_str("default_reaction_emoji")])], &py_kw_dict(vec![]));
		} else {
			let _ = py_call(v_check_record.get(), &[v_options_arg.get(), py_set_of(vec![py_str("color"), py_str("permissions"), py_str("hoist"), py_str("mentionable"), py_str("position"), py_str("reason")])], &py_kw_dict(vec![]));
			if py_truthy(&py_bool(py_is_instance(v_options_arg.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
				for tmp116 in py_iter(&py_get_attr(v_options_arg.get(), "items")) {
					let tmp117 = py_unpack(tmp116, 2);
					v_key.set(tmp117[0].clone());
					v_value.set(tmp117[1].clone());
					if py_truthy(&py_bool(py_eq(v_key.get(), py_str("permissions")))) {
						let _ = py_call(py_get_attr(v_self.get(), "_check_permission_list"), &[v_value.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get(), py_get_attr(v_expr.get(), "line"), py_str("permissions")], &py_kw_dict(vec![]));
					}
				}
			}
		}
	}
	return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str("create_role")))) { py_str("role") } else { py_str("channel") } };
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_builtin(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let v__value = PyCell::new(py_nil());
	let v_allowed = PyCell::new(py_nil());
	let v_bot = PyCell::new(py_nil());
	let v_counts = PyCell::new(py_nil());
	let v_decl = PyCell::new(py_nil());
	let v_declared = PyCell::new(py_nil());
	let v_default_type = PyCell::new(py_nil());
	let v_delay = PyCell::new(py_nil());
	let v_env_name = PyCell::new(py_nil());
	let v_field_decl = PyCell::new(py_nil());
	let v_field_name = PyCell::new(py_nil());
	let v_found = PyCell::new(py_nil());
	let v_high = PyCell::new(py_nil());
	let v_history_name = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_known = PyCell::new(py_nil());
	let v_literal = PyCell::new(py_nil());
	let v_low = PyCell::new(py_nil());
	let v_name_arg = PyCell::new(py_nil());
	let v_options = PyCell::new(py_nil());
	let v_override = PyCell::new(py_nil());
	let v_problem = PyCell::new(py_nil());
	let v_reminder_name = PyCell::new(py_nil());
	let v_require = PyCell::new(py_nil());
	let v_scope_name = PyCell::new(py_nil());
	let v_types = PyCell::new(py_nil());
	let v_tz_index = PyCell::new(py_nil());
	let v_tz_value = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let v_value_type = PyCell::new(py_nil());
	v_types.set({
let v_context = v_context.clone();
let v_expr = v_expr.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_scope = v_scope.clone();
let v_self = v_self.clone();
py_func_closure("types", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
return {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_arg = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_expr.get(), "args")) {
	v_arg.set(tmp2);
	tmp1_out.push(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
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
let v_counts = PyCell::new(py_pos(pos, kw, 0, "counts", py_missing()));
if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), v_counts.get()))) {
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の引数の数が正しくありません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
}
py_nil()
}))
});
	v_literal.set({
let v_expr = v_expr.clone();
py_func_closure("literal", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let v_index = PyCell::new(py_pos(pos, kw, 0, "index", py_missing()));
let v_arg = PyCell::new(py_nil());
v_arg.set(py_index(py_get_attr(v_expr.get(), "args"), v_index.get()));
return { if py_truthy(&py_bool(py_is_instance(v_arg.get(), py_module_attr("ast_nodes", "Literal")))) { py_get_attr(v_arg.get(), "value") } else { py_nil() } };
}))
});
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("session_set"), py_str("session_get"), py_str("session_exists"), py_str("session_delete"), py_str("session_keys")])))) {
		let _ = py_call(v_require.get(), &[py_dict_get(py_dict_of(vec![py_str("session_set"), py_set_of(vec![py_int(2), py_int(3)]), py_str("session_get"), py_set_of(vec![py_int(1), py_int(2)]), py_str("session_keys"), py_set_of(vec![py_int(0), py_int(1)])]), v_name.get(), py_set_of(vec![py_int(1)]))], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp1 = py_bool(!py_eq(v_name.get(), py_str("session_keys"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " のキーは文字列にしてください（例: \"panel:\" + sent.id）。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp2 = py_bool(py_eq(v_name.get(), py_str("session_keys"))); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = v_found.get(); if !py_truthy(&tmp3) { tmp3 } else { py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("session_keys の接頭辞は文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp4 = py_bool(py_eq(v_name.get(), py_str("session_set"))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)) > 0) } }) {
			v_options.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)));
			if py_truthy(&py_bool(py_is_instance(v_options.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
				for tmp5 in py_iter(&py_get_attr(v_options.get(), "items")) {
					let tmp6 = py_unpack(tmp5, 2);
					v_key.set(tmp6[0].clone());
					v__value.set(tmp6[1].clone());
					if py_truthy(&py_bool(!py_eq(v_key.get(), py_str("ttl_seconds")))) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("session_set のオプションは ttl_seconds だけ書けます。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
					}
				}
			}
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("session_exists"), py_str("session_delete")])))) {
			return py_str("boolean");
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("session_keys")))) {
			return py_str("list");
		}
		return py_str("unknown");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("invite_join"), py_str("invite_leave"), py_str("invite_snapshot"), py_str("invite_stats"), py_str("invite_stats_for")])))) {
		let _ = py_call(v_require.get(), &[py_index(py_dict_of(vec![py_str("invite_join"), py_set_of(vec![py_int(0), py_int(1)]), py_str("invite_leave"), py_set_of(vec![py_int(0), py_int(1)]), py_str("invite_snapshot"), py_set_of(vec![py_int(0)]), py_str("invite_stats"), py_set_of(vec![py_int(0)]), py_str("invite_stats_for"), py_set_of(vec![py_int(1)])]), v_name.get())], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp7 = py_bool(py_in(v_name.get(), py_set_of(vec![py_str("invite_join"), py_str("invite_leave")]))); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = v_found.get(); if !py_truthy(&tmp8) { tmp8 } else { py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("member"), py_str("user"), py_str("unknown")]))) } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の引数はメンバーにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("invite_join"), py_str("invite_leave")])))) {
			let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[py_str("list_invites"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		}
		if py_truthy(&{ let tmp9 = py_bool(!py_in(v_context.get(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp9) { tmp9 } else { py_unary_op("not", v_guild_only.get()) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " はサーバー内だけの操作です。guild_only を宣言してください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str("invite_stats")))) { py_str("list") } else { py_str("record") } };
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("tts_speakers")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0)])], &py_kw_dict(vec![]));
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("run_external")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2), py_int(3)])], &py_kw_dict(vec![]));
		v_name_arg.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)));
		if py_truthy(&py_unary_op("not", { let tmp10 = py_bool(py_is_instance(v_name_arg.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp10) { tmp10 } else { py_bool(py_is_instance(py_get_attr(v_name_arg.get(), "value"), py_type_value("str"))) } })) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("run_external の1番目は外部コマンド名の固定文字列にしてください（例: run_external(\"frame\", [\"--help\"])）。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_bot.set(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"));
		v_declared.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_entry = PyCell::new(py_nil());
for tmp2 in py_iter(&{ if py_truthy(&v_bot.get()) { py_get_attr(v_bot.get(), "external_commands") } else { py_list_of(vec![]) } }) {
	v_entry.set(tmp2);
	tmp1_out.push(py_get_attr(v_entry.get(), "name"));
}
py_set_of(tmp1_out)
});
		if py_truthy(&py_bool(!py_in(py_get_attr(v_name_arg.get(), "value"), v_declared.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["外部コマンド ".to_string(), py_str_of(py_get_attr(v_name_arg.get(), "value")), " は bot 宣言の external_commands で許可されていません。明示opt-inが必要です（例: external_commands { allow \"".to_string()].concat()), py_get_attr(v_name_arg.get(), "value")), py_str("\" command \"/path/to/command\" }）。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp11 = py_bool(py_compare(py_len(v_found.get()), py_int(1)) > 0); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("list"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("run_external の2番目は引数のリストにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp12 = py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)) > 0); if !py_truthy(&tmp12) { tmp12 } else { py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_module_attr("ast_nodes", "RecordLiteral"))) } }) {
			for tmp13 in py_iter(&py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), "items")) {
				let tmp14 = py_unpack(tmp13, 2);
				v_key.set(tmp14[0].clone());
				v__value.set(tmp14[1].clone());
				if py_truthy(&py_bool(!py_in(v_key.get(), py_set_of(vec![py_str("input"), py_str("timeout_seconds")])))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("run_external のオプションは input と timeout_seconds だけ書けます。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
			}
		}
		return py_str("record");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("env_set"), py_str("env_clear"), py_str("env_list_add"), py_str("env_list_remove"), py_str("env_list_reset")])))) {
		let _ = py_call(v_require.get(), &[{ if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("env_set"), py_str("env_list_add"), py_str("env_list_remove")])))) { py_set_of(vec![py_int(2)]) } else { py_set_of(vec![py_int(1)]) } }], &py_kw_dict(vec![]));
		v_name_arg.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)));
		if py_truthy(&py_unary_op("not", { let tmp15 = py_bool(py_is_instance(v_name_arg.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp15) { tmp15 } else { py_bool(py_is_instance(py_get_attr(v_name_arg.get(), "value"), py_type_value("str"))) } })) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string([py_str_of(v_name.get()), " の1番目は環境変数名の固定文字列にしてください（例: ".to_string(), py_str_of(v_name.get()), "(\"ALLOWED_GUILD_IDS\"".to_string()].concat()), { if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(1)) > 0)) { py_str(", guild.id") } else { py_str("") } }), py_str(")）。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_env_name.set(py_get_attr(v_name_arg.get(), "value"));
		v_problem.set(fn_env_config_env_name_problem(py_nil(), &[v_env_name.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_is(v_problem.get(), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[v_problem.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_bot.set(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"));
		v_allowed.set({ if py_truthy(&v_bot.get()) { py_builtin("list", &[py_get_attr(v_bot.get(), "env_allow")], &py_kw_dict(vec![])) } else { py_list_of(vec![]) } });
		if py_truthy(&py_bool(!py_in(v_env_name.get(), v_allowed.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["環境変数 ".to_string(), py_str_of(v_env_name.get()), " は bot 宣言の env allow にありません。bot 宣言へ env { allow \"".to_string(), py_str_of(v_env_name.get()), "\" } のように許可してください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_override.set({ if py_truthy(&v_bot.get()) { py_builtin("list", &[py_get_attr(v_bot.get(), "env_override")], &py_kw_dict(vec![])) } else { py_list_of(vec![]) } });
		if py_truthy(&py_bool(!py_in(v_env_name.get(), v_override.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["環境変数 ".to_string(), py_str_of(v_env_name.get()), " は上書きが許可されていません。bot 宣言へ env { allow \"".to_string(), py_str_of(v_env_name.get()), "\" override \"".to_string(), py_str_of(v_env_name.get()), "\" } のように明示してください（既定では環境変数は読み取り専用です）。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(1)) > 0)) {
			v_value_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(!py_in(v_value_type.get(), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の2番目は文字列にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		return { if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("env_set"), py_str("env_clear")])))) { py_str("string") } else { py_str("list") } };
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("env"), py_str("env_list")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)])], &py_kw_dict(vec![]));
		v_name_arg.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)));
		if py_truthy(&py_unary_op("not", { let tmp16 = py_bool(py_is_instance(v_name_arg.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp16) { tmp16 } else { py_bool(py_is_instance(py_get_attr(v_name_arg.get(), "value"), py_type_value("str"))) } })) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の1番目は環境変数名の固定文字列にしてください（例: ".to_string(), py_str_of(v_name.get()), "(\"ALLOWED_GUILD_IDS\")）。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_env_name.set(py_get_attr(v_name_arg.get(), "value"));
		v_problem.set(fn_env_config_env_name_problem(py_nil(), &[v_env_name.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_is(v_problem.get(), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[v_problem.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_bot.set(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"));
		v_allowed.set({ if py_truthy(&v_bot.get()) { py_builtin("list", &[py_get_attr(v_bot.get(), "env_allow")], &py_kw_dict(vec![])) } else { py_list_of(vec![]) } });
		if py_truthy(&py_bool(!py_in(v_env_name.get(), v_allowed.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["環境変数 ".to_string(), py_str_of(v_env_name.get()), " は bot 宣言の env allow にありません。bot 宣言へ env { allow \"".to_string(), py_str_of(v_env_name.get()), "\" } のように許可してください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(1)) > 0)) {
			v_default_type.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(!py_in(v_default_type.get(), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の2番目（未設定時の値）は文字列にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str("env")))) { py_str("string") } else { py_str("list") } };
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("random_int")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)])], &py_kw_dict(vec![]));
		if py_truthy(&py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_t = PyCell::new(py_nil());
for tmp2 in py_iter(&py_call(v_types.get(), &[], &py_kw_dict(vec![]))) {
	v_t.set(tmp2);
	tmp1_out.push(py_bool(!py_in(v_t.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("random_int の引数は整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let tmp17 = py_unpack(py_tuple_of(vec![py_call(v_literal.get(), &[py_int(0)], &py_kw_dict(vec![])), py_call(v_literal.get(), &[py_int(1)], &py_kw_dict(vec![]))]), 2);
		v_low.set(tmp17[0].clone());
		v_high.set(tmp17[1].clone());
		if py_truthy(&{ let tmp18 = py_bool(py_is_instance(v_low.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))); if !py_truthy(&tmp18) { tmp18 } else { { let tmp19 = py_bool(py_is_instance(v_high.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))); if !py_truthy(&tmp19) { tmp19 } else { py_bool(py_compare(v_low.get(), v_high.get()) > 0) } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("random_int は小さい順に書いてください（例: random_int(1, 6)）。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("number");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("random_number")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0), py_int(2)])], &py_kw_dict(vec![]));
		if py_truthy(&py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_t = PyCell::new(py_nil());
for tmp2 in py_iter(&py_call(v_types.get(), &[], &py_kw_dict(vec![]))) {
	v_t.set(tmp2);
	tmp1_out.push(py_bool(!py_in(v_t.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("random_number の引数は数値にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("number");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("chance")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(!py_in(py_index(py_call(v_types.get(), &[], &py_kw_dict(vec![])), py_int(0)), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("chance は0〜1の割合で書いてください（例: chance(0.05)）。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_value.set(py_call(v_literal.get(), &[py_int(0)], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp20 = py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))); if !py_truthy(&tmp20) { tmp20 } else { py_unary_op("not", py_bool({ let tmp21 = py_int(0); let tmp22 = v_value.get(); let tmp23 = py_int(1); py_compare(tmp21.clone(), tmp22.clone()) <= 0 && py_compare(tmp22.clone(), tmp23.clone()) <= 0 })) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("chance は0〜1の割合で書いてください（例: chance(0.05)）。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("boolean");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("choice"), py_str("random_choice"), py_str("shuffle"), py_str("first"), py_str("last")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(!py_in(py_index(py_call(v_types.get(), &[], &py_kw_dict(vec![])), py_int(0)), py_set_of(vec![py_str("list"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の引数はリストにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("shuffle")))) {
			return py_str("list");
		}
		return py_str("unknown");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("count")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(!py_in(py_index(py_call(v_types.get(), &[], &py_kw_dict(vec![])), py_int(0)), py_set_of(vec![py_str("list"), py_str("string"), py_str("record"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("count の引数はリスト・文字列・レコードにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("number");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("append"), py_str("push")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)])], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(!py_in(py_index(py_call(v_types.get(), &[], &py_kw_dict(vec![])), py_int(0)), py_set_of(vec![py_str("list"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の1番目はリストにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("join")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)])], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("list"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("join の1番目はリストにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp24 = py_bool(py_compare(py_len(v_found.get()), py_int(1)) > 0); if !py_truthy(&tmp24) { tmp24 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("join の区切りは文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("string");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("sum")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(!py_in(py_index(py_call(v_types.get(), &[], &py_kw_dict(vec![])), py_int(0)), py_set_of(vec![py_str("list"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sum の引数はリストにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("number");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("keys")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(!py_in(py_index(py_call(v_types.get(), &[], &py_kw_dict(vec![])), py_int(0)), py_set_of(vec![py_str("record"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("keys の引数はレコードにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("store_entries"), py_str("store_sum"), py_str("store_count"), py_str("top_members")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)])], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("top_members")))) {
			if py_truthy(&py_bool(!py_in(py_str("member"), py_get_attr(v_self.get(), "store_decls")))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("top_members を使うには store member の宣言が必要です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("top_members の1番目は項目名の文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("top_members の2番目は件数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			v_field_name.set(py_call(v_literal.get(), &[py_int(0)], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(py_is_instance(v_field_name.get(), py_type_value("str")))) {
				v_decl.set(py_index(py_get_attr(v_self.get(), "store_decls"), py_str("member")));
				v_field_decl.set(py_builtin("next", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_decl.get(), "fields")) {
	v_f.set(tmp2);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_f.get(), "name"), v_field_name.get()))) { continue; }
	tmp1_out.push(v_f.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_kw_dict(vec![])));
				if py_truthy(&py_bool(py_is(v_field_decl.get(), py_nil()))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_bin_op("+", py_bin_op("+", py_string(["member_store に項目 ".to_string(), py_str_of(v_field_name.get()), " がありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_field_name.get(), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_decl.get(), "fields")) {
	v_f.set(tmp2);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))), py_str("使えるのは ")), py_join(py_str("、"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_decl.get(), "fields")) {
	v_f.set(tmp2);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
})), py_str(" です。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&py_bool(!py_eq(py_get_attr(v_field_decl.get(), "type_name"), py_str("number")))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("top_members は数値の項目だけに使えます。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
			}
			if py_truthy(&{ let tmp25 = py_bool(!py_in(v_context.get(), G_CHECKER_GUILD_CONTEXTS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp25) { tmp25 } else { py_unary_op("not", v_guild_only.get()) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("top_members はサーバー内だけの操作です。guild_only を宣言してください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("list");
		}
		v_scope_name.set(py_call(v_literal.get(), &[py_int(0)], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_is_instance(v_scope_name.get(), py_type_value("str")))) {
			if py_truthy(&py_bool(!py_in(v_scope_name.get(), py_set_of(vec![py_str("guild"), py_str("member"), py_str("global")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("store の範囲は guild、member、global のどれかです。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(!py_in(v_scope_name.get(), py_get_attr(v_self.get(), "store_decls")))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["store ".to_string(), py_str_of(v_scope_name.get()), " の宣言が必要です。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			v_field_name.set(py_call(v_literal.get(), &[py_int(1)], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(py_is_instance(v_field_name.get(), py_type_value("str")))) {
				v_decl.set(py_index(py_get_attr(v_self.get(), "store_decls"), v_scope_name.get()));
				v_field_decl.set(py_builtin("next", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_decl.get(), "fields")) {
	v_f.set(tmp2);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_f.get(), "name"), v_field_name.get()))) { continue; }
	tmp1_out.push(v_f.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_kw_dict(vec![])));
				if py_truthy(&py_bool(py_is(v_field_decl.get(), py_nil()))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_bin_op("+", py_bin_op("+", py_string([py_str_of(v_scope_name.get()), "_store に項目 ".to_string(), py_str_of(v_field_name.get()), " がありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_field_name.get(), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_decl.get(), "fields")) {
	v_f.set(tmp2);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))), py_str("使えるのは ")), py_join(py_str("、"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_f = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_decl.get(), "fields")) {
	v_f.set(tmp2);
	tmp1_out.push(py_get_attr(v_f.get(), "name"));
}
py_list_of(tmp1_out)
})), py_str(" です。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&{ let tmp26 = py_bool(py_eq(v_name.get(), py_str("store_sum"))); if !py_truthy(&tmp26) { tmp26 } else { py_bool(!py_eq(py_get_attr(v_field_decl.get(), "type_name"), py_str("number"))) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("store_sum は数値の項目だけに使えます。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
			}
		}
		return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str("store_entries")))) { py_str("list") } else { py_str("number") } };
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("append_record"), py_str("recent_records"), py_str("count_records")])))) {
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("append_record")))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(3)])], &py_kw_dict(vec![]));
		} else {
			if py_truthy(&py_bool(py_eq(v_name.get(), py_str("recent_records")))) {
				let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)])], &py_kw_dict(vec![]));
			} else {
				let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)])], &py_kw_dict(vec![]));
			}
		}
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		v_history_name.set(py_call(v_literal.get(), &[py_int(0)], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp27 = py_bool(py_is_instance(v_history_name.get(), py_type_value("str"))); if !py_truthy(&tmp27) { tmp27 } else { py_bool(!py_in(v_history_name.get(), py_get_attr(v_self.get(), "history_decls"))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["履歴 ".to_string(), py_str_of(v_history_name.get()), " が宣言されていません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_history_name.get(), py_get_attr(v_self.get(), "history_decls")], &py_kw_dict(vec![]))), py_string(["history ".to_string(), py_str_of(v_history_name.get()), " { limit 1000 } のように宣言してください。".to_string()].concat())), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("append_record")))) {
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("member"), py_str("user"), py_str("none"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("append_record の2番目はメンバーにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(2)), py_set_of(vec![py_str("record"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("append_record の3番目はレコードにしてください（例: {game: \"dice\"}）。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("record");
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("recent_records")))) {
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("recent_records の2番目は件数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&{ let tmp28 = py_bool(py_compare(py_len(v_found.get()), py_int(2)) > 0); if !py_truthy(&tmp28) { tmp28 } else { py_bool(!py_in(py_index(v_found.get(), py_int(2)), py_set_of(vec![py_str("member"), py_str("user"), py_str("none"), py_str("unknown")]))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("recent_records の3番目はメンバーにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("list");
		}
		if py_truthy(&{ let tmp29 = py_bool(py_compare(py_len(v_found.get()), py_int(1)) > 0); if !py_truthy(&tmp29) { tmp29 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("member"), py_str("user"), py_str("none"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("count_records の2番目はメンバーにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("number");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("trim"), py_str("strip"), py_str("lower"), py_str("upper"), py_str("title_case"), py_str("capitalize"), py_str("reverse_text"), py_str("is_blank"), py_str("lines"), py_str("words"), py_str("split"), py_str("starts_with"), py_str("ends_with"), py_str("index_of"), py_str("find_text"), py_str("last_index_of"), py_str("replace"), py_str("remove_prefix"), py_str("remove_suffix"), py_str("matches"), py_str("count_text"), py_str("substring"), py_str("slice_text"), py_str("repeat_text"), py_str("pad_left"), py_str("pad_right"), py_str("truncate_text"), py_str("parse_number"), py_str("to_number"), py_str("to_text"), py_str("to_string"), py_str("format_number"), py_str("replace_dict"), py_str("apply_dictionary"), py_str("round_number"), py_str("floor_number"), py_str("ceil_number"), py_str("percent"), py_str("format_percent"), py_str("clamp_number"), py_str("abs_number"), py_str("min_number"), py_str("max_number")])))) {
		v_counts.set(py_dict_get(py_dict_of(vec![py_str("replace"), py_set_of(vec![py_int(3)]), py_str("split"), py_set_of(vec![py_int(1), py_int(2)]), py_str("substring"), py_set_of(vec![py_int(2), py_int(3)]), py_str("slice_text"), py_set_of(vec![py_int(2), py_int(3)]), py_str("repeat_text"), py_set_of(vec![py_int(2)]), py_str("pad_left"), py_set_of(vec![py_int(2), py_int(3)]), py_str("pad_right"), py_set_of(vec![py_int(2), py_int(3)]), py_str("truncate_text"), py_set_of(vec![py_int(2), py_int(3)]), py_str("format_number"), py_set_of(vec![py_int(1), py_int(2)]), py_str("replace_dict"), py_set_of(vec![py_int(2)]), py_str("apply_dictionary"), py_set_of(vec![py_int(2)]), py_str("round_number"), py_set_of(vec![py_int(1), py_int(2)]), py_str("percent"), py_set_of(vec![py_int(1), py_int(2)]), py_str("format_percent"), py_set_of(vec![py_int(1), py_int(2)]), py_str("clamp_number"), py_set_of(vec![py_int(3)]), py_str("min_number"), py_set_of(vec![py_int(2)]), py_str("max_number"), py_set_of(vec![py_int(2)])]), v_name.get(), py_nil()));
		if py_truthy(&py_bool(py_is(v_counts.get(), py_nil()))) {
			v_counts.set({ if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("starts_with"), py_str("ends_with"), py_str("index_of"), py_str("find_text"), py_str("last_index_of"), py_str("remove_prefix"), py_str("remove_suffix"), py_str("matches"), py_str("count_text")])))) { py_set_of(vec![py_int(2)]) } else { py_set_of(vec![py_int(1)]) } });
		}
		let _ = py_call(v_require.get(), &[v_counts.get()], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp30 = py_bool(!py_in(v_name.get(), py_set_of(vec![py_str("to_text"), py_str("to_string")]))); if !py_truthy(&tmp30) { tmp30 } else { py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("number"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の1番目は文字列にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("replace_dict"), py_str("apply_dictionary")])))) {
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の1番目は文字列にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("record"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の2番目は辞書にしてください（例: replace_dict(text, {\"旧\": \"新\"})）。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("string");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("round_number"), py_str("floor_number"), py_str("ceil_number"), py_str("abs_number"), py_str("clamp_number"), py_str("min_number"), py_str("max_number")])))) {
			if py_truthy(&py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_t = PyCell::new(py_nil());
for tmp2 in py_iter(&v_found.get()) {
	v_t.set(tmp2);
	tmp1_out.push(py_bool(!py_in(v_t.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の引数は数値にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("number");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("percent"), py_str("format_percent")])))) {
			if py_truthy(&py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_t = PyCell::new(py_nil());
for tmp2 in py_iter(&v_found.get()) {
	v_t.set(tmp2);
	tmp1_out.push(py_bool(!py_in(v_t.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の引数は数値にしてください（例: percent(0.123)）。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("string");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("parse_number"), py_str("to_number")])))) {
			return py_str("number");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("is_blank"), py_str("starts_with"), py_str("ends_with"), py_str("matches")])))) {
			return py_str("boolean");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("index_of"), py_str("find_text"), py_str("last_index_of"), py_str("count_text")])))) {
			return py_str("number");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("lines"), py_str("words"), py_str("split")])))) {
			return py_str("list");
		}
		return py_str("string");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("values"), py_str("dict_values"), py_str("entries"), py_str("dict_entries"), py_str("dict_get"), py_str("get_value"), py_str("dict_set"), py_str("set_value"), py_str("dict_remove"), py_str("remove_key"), py_str("delete_key"), py_str("dict_has"), py_str("has_key"), py_str("dict_merge"), py_str("merge_records"), py_str("merge"), py_str("dict_from_entries"), py_str("range"), py_str("enumerate"), py_str("sort_list"), py_str("sorted_list"), py_str("reverse_list"), py_str("reversed_list"), py_str("unique_list"), py_str("unique")])))) {
		v_counts.set(py_dict_get(py_dict_of(vec![py_str("dict_get"), py_set_of(vec![py_int(2), py_int(3)]), py_str("get_value"), py_set_of(vec![py_int(2), py_int(3)]), py_str("dict_set"), py_set_of(vec![py_int(3)]), py_str("set_value"), py_set_of(vec![py_int(3)]), py_str("dict_remove"), py_set_of(vec![py_int(2)]), py_str("remove_key"), py_set_of(vec![py_int(2)]), py_str("delete_key"), py_set_of(vec![py_int(2)]), py_str("dict_has"), py_set_of(vec![py_int(2)]), py_str("has_key"), py_set_of(vec![py_int(2)]), py_str("dict_merge"), py_set_of(vec![py_int(2)]), py_str("merge_records"), py_set_of(vec![py_int(2)]), py_str("merge"), py_set_of(vec![py_int(2)]), py_str("range"), py_set_of(vec![py_int(1), py_int(2), py_int(3)]), py_str("sort_list"), py_set_of(vec![py_int(1), py_int(2)]), py_str("sorted_list"), py_set_of(vec![py_int(1), py_int(2)])]), v_name.get(), py_set_of(vec![py_int(1)])));
		let _ = py_call(v_require.get(), &[v_counts.get()], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("range")])))) {
			if py_truthy(&py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_t = PyCell::new(py_nil());
for tmp2 in py_iter(&v_found.get()) {
	v_t.set(tmp2);
	tmp1_out.push(py_bool(!py_in(v_t.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("range の引数は整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("list");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("enumerate"), py_str("sort_list"), py_str("sorted_list"), py_str("reverse_list"), py_str("reversed_list"), py_str("unique_list"), py_str("unique"), py_str("dict_from_entries")])))) {
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("list"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の引数はリストにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str("dict_from_entries")))) { py_str("record") } else { py_str("list") } };
		}
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("record"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の1番目は辞書（レコード）にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("values"), py_str("dict_values"), py_str("entries"), py_str("dict_entries")])))) {
			return py_str("list");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("dict_has"), py_str("has_key")])))) {
			return py_str("boolean");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("dict_set"), py_str("set_value"), py_str("dict_merge"), py_str("merge_records"), py_str("merge")])))) {
			return py_str("record");
		}
		return py_str("unknown");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("now"), py_str("now_text"), py_str("today"), py_str("current_time"), py_str("timestamp"), py_str("date_parts"), py_str("parse_datetime"), py_str("format_datetime"), py_str("add_seconds"), py_str("add_minutes"), py_str("add_hours"), py_str("add_days"), py_str("seconds_between"), py_str("minutes_between"), py_str("hours_between"), py_str("days_between"), py_str("is_before"), py_str("is_after"), py_str("weekday"), py_str("weekday_name"), py_str("is_today"), py_str("time_until"), py_str("duration_text")])))) {
		v_counts.set(py_index(py_dict_of(vec![py_str("now"), py_set_of(vec![py_int(0), py_int(1)]), py_str("now_text"), py_set_of(vec![py_int(0), py_int(1)]), py_str("today"), py_set_of(vec![py_int(0), py_int(1)]), py_str("current_time"), py_set_of(vec![py_int(0), py_int(1)]), py_str("timestamp"), py_set_of(vec![py_int(0), py_int(1)]), py_str("date_parts"), py_set_of(vec![py_int(1), py_int(2)]), py_str("parse_datetime"), py_set_of(vec![py_int(1), py_int(2)]), py_str("format_datetime"), py_set_of(vec![py_int(2), py_int(3)]), py_str("add_seconds"), py_set_of(vec![py_int(2), py_int(3)]), py_str("add_minutes"), py_set_of(vec![py_int(2), py_int(3)]), py_str("add_hours"), py_set_of(vec![py_int(2), py_int(3)]), py_str("add_days"), py_set_of(vec![py_int(2), py_int(3)]), py_str("seconds_between"), py_set_of(vec![py_int(2)]), py_str("minutes_between"), py_set_of(vec![py_int(2)]), py_str("hours_between"), py_set_of(vec![py_int(2)]), py_str("days_between"), py_set_of(vec![py_int(2)]), py_str("is_before"), py_set_of(vec![py_int(2)]), py_str("is_after"), py_set_of(vec![py_int(2)]), py_str("weekday"), py_set_of(vec![py_int(1), py_int(2)]), py_str("weekday_name"), py_set_of(vec![py_int(1), py_int(2)]), py_str("is_today"), py_set_of(vec![py_int(1), py_int(2)]), py_str("time_until"), py_set_of(vec![py_int(1)]), py_str("duration_text"), py_set_of(vec![py_int(1)])]), v_name.get()));
		let _ = py_call(v_require.get(), &[v_counts.get()], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		v_tz_index.set(py_dict_get(py_dict_of(vec![py_str("now"), py_int(0), py_str("now_text"), py_int(0), py_str("today"), py_int(0), py_str("current_time"), py_int(0), py_str("date_parts"), py_int(1), py_str("parse_datetime"), py_int(1), py_str("format_datetime"), py_int(2), py_str("add_seconds"), py_int(2), py_str("add_minutes"), py_int(2), py_str("add_hours"), py_int(2), py_str("add_days"), py_int(2), py_str("weekday"), py_int(1), py_str("weekday_name"), py_int(1), py_str("is_today"), py_int(1)]), v_name.get(), py_nil()));
		if py_truthy(&{ let tmp31 = py_bool(!py_is(v_tz_index.get(), py_nil())); if !py_truthy(&tmp31) { tmp31 } else { py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), v_tz_index.get()) > 0) } }) {
			v_tz_value.set(py_call(v_literal.get(), &[v_tz_index.get()], &py_kw_dict(vec![])));
			if py_truthy(&{ let tmp32 = py_bool(py_is_instance(v_tz_value.get(), py_type_value("str"))); if !py_truthy(&tmp32) { tmp32 } else { py_bool(py_is(py_call(py_func_closure("load_timezone", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue { let _ = (self_, kw); py_load_timezone(&py_str_of(pos[0].clone())) })), &[v_tz_value.get()], &py_kw_dict(vec![])), py_nil())) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string(["知らない timezone ".to_string(), py_str_of(v_tz_value.get()), " です。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_tz_value.get(), fn_checker__available_timezones(py_nil(), &[], &py_kw_dict(vec![]))], &py_kw_dict(vec![]))), py_str("例: \"Asia/Tokyo\"")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("now"), py_str("date_parts"), py_str("parse_datetime")])))) {
			return py_str("record");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("now_text"), py_str("today"), py_str("current_time"), py_str("format_datetime"), py_str("add_seconds"), py_str("add_minutes"), py_str("add_hours"), py_str("add_days"), py_str("weekday_name"), py_str("duration_text")])))) {
			return py_str("string");
		}
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("is_before"), py_str("is_after"), py_str("is_today")])))) {
			return py_str("boolean");
		}
		return py_str("number");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("http_get"), py_str("http_post"), py_str("http_put"), py_str("http_patch"), py_str("http_delete"), py_str("http_head"), py_str("http_request")])))) {
		return py_call(py_get_attr(v_self.get(), "_check_http_builtin"), &[v_name.get(), v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("schedule_reminder"), py_str("cancel_reminder"), py_str("list_reminders"), py_str("reminder_count")])))) {
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("schedule_reminder")))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)])], &py_kw_dict(vec![]));
			v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("schedule_reminder の1番目は reminder 名の文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("schedule_reminder の2番目は遅延秒数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			v_reminder_name.set(py_call(v_literal.get(), &[py_int(0)], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(py_is_instance(v_reminder_name.get(), py_type_value("str")))) {
				v_decl.set(py_builtin("next", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_d = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(py_get_attr(v_self.get(), "program"), "reminders")) {
	v_d.set(tmp2);
	if !py_truthy(&py_bool(py_eq(py_get_attr(v_d.get(), "name"), v_reminder_name.get()))) { continue; }
	tmp1_out.push(v_d.get());
}
py_list_of(tmp1_out)
}, py_nil()], &py_kw_dict(vec![])));
				if py_truthy(&py_bool(py_is(v_decl.get(), py_nil()))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_string(["reminder ".to_string(), py_str_of(v_reminder_name.get()), " が宣言されていません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_reminder_name.get(), py_get_attr(v_self.get(), "reminder_decls")], &py_kw_dict(vec![]))), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
				if py_truthy(&{ let tmp33 = py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)) > 0); if !py_truthy(&tmp33) { tmp33 } else { py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_module_attr("ast_nodes", "RecordLiteral"))) } }) {
					v_known.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v__t = PyCell::new(py_nil());
let v_p = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_decl.get(), "params")) {
	let tmp3 = py_unpack(tmp2, 2);
	v_p.set(tmp3[0].clone());
	v__t.set(tmp3[1].clone());
	tmp1_out.push(v_p.get());
}
py_set_of(tmp1_out)
});
					for tmp34 in py_iter(&py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), "items")) {
						let tmp35 = py_unpack(tmp34, 2);
						v_key.set(tmp35[0].clone());
						v__value.set(tmp35[1].clone());
						if py_truthy(&{ let tmp36 = v_known.get(); if !py_truthy(&tmp36) { tmp36 } else { py_bool(!py_in(v_key.get(), v_known.get())) } }) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_string(["reminder ".to_string(), py_str_of(v_reminder_name.get()), " に引数 ".to_string(), py_str_of(v_key.get()), " はありません。".to_string()].concat()), fn_errors_suggestion_suffix(py_nil(), &[v_key.get(), v_known.get()], &py_kw_dict(vec![]))), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
						}
					}
				}
			}
			v_delay.set(py_call(v_literal.get(), &[py_int(1)], &py_kw_dict(vec![])));
			if py_truthy(&{ let tmp37 = py_bool(py_is_instance(v_delay.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))); if !py_truthy(&tmp37) { tmp37 } else { py_unary_op("not", py_bool({ let tmp38 = py_int(1); let tmp39 = v_delay.get(); let tmp40 = py_bin_op("*", py_int(365), py_int(86400)); py_compare(tmp38.clone(), tmp39.clone()) <= 0 && py_compare(tmp39.clone(), tmp40.clone()) <= 0 })) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("リマインダーの遅延は1秒〜365日にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			return py_str("record");
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("cancel_reminder")))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)])], &py_kw_dict(vec![]));
			let _ = py_call(v_types.get(), &[], &py_kw_dict(vec![]));
			return py_str("boolean");
		}
		if py_truthy(&py_bool(py_eq(v_name.get(), py_str("list_reminders")))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0), py_int(1)])], &py_kw_dict(vec![]));
			let _ = py_call(v_types.get(), &[], &py_kw_dict(vec![]));
			return py_str("list");
		}
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0)])], &py_kw_dict(vec![]));
		return py_str("number");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("fetch_message"), py_str("fetch_messages"), py_str("search_messages"), py_str("purge_messages")])))) {
		return py_call(py_get_attr(v_self.get(), "_check_message_builtin"), &[v_name.get(), v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("local_file"), py_str("spoiler_file"), py_str("download_attachment"), py_str("make_image"), py_str("process_image"), py_str("overlay_image"), py_str("frame_image"), py_str("image_info"), py_str("transcribe_file"), py_str("delete_recording"), py_str("reaction_users"), py_str("list_reaction_users"), py_str("guild_emoji"), py_str("emoji_mention"), py_str("has_permission"), py_str("has_any_permission"), py_str("has_all_permissions"), py_str("member_permissions"), py_str("bot_permissions"), py_str("has_role"), py_str("has_any_role"), py_str("has_all_roles"), py_str("is_owner"), py_str("is_administrator"), py_str("is_bot_owner"), py_str("bot_owner_ids"), py_str("list_channel_overwrites"), py_str("channel_overwrite"), py_str("first_attachment")])))) {
		return py_call(py_get_attr(v_self.get(), "_check_media_builtin"), &[v_name.get(), v_expr.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	return py_nil();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_http_builtin(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let v_allow_hosts = PyCell::new(py_nil());
	let v_allow_local = PyCell::new(py_nil());
	let v_arg = PyCell::new(py_nil());
	let v_bot = PyCell::new(py_nil());
	let v_exc = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_method_value = PyCell::new(py_nil());
	let v_require = PyCell::new(py_nil());
	let v_url_arg = PyCell::new(py_nil());
	let v_url_index = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_require.set({
let v_expr = v_expr.clone();
let v_name = v_name.clone();
let v_self = v_self.clone();
py_func_closure("require", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let v_counts = PyCell::new(py_pos(pos, kw, 0, "counts", py_missing()));
if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), v_counts.get()))) {
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の引数の数が正しくありません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
}
py_nil()
}))
});
	v_bot.set(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"));
	v_allow_hosts.set({ if py_truthy(&v_bot.get()) { py_builtin("list", &[py_get_attr(v_bot.get(), "http_allow_hosts")], &py_kw_dict(vec![])) } else { py_list_of(vec![]) } });
	v_allow_local.set({ if py_truthy(&v_bot.get()) { py_builtin("list", &[py_get_attr(v_bot.get(), "http_allow_local")], &py_kw_dict(vec![])) } else { py_list_of(vec![]) } });
	if py_truthy(&{ let tmp1 = py_unary_op("not", v_allow_hosts.get()); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", v_allow_local.get()) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("外部HTTPを使うには、bot 宣言に http { allow \"api.example.com\" } のように許可先が必要です。同一マシン宛ては allow_local \"127.0.0.1:11434\" と書きます。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("http_request")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)])], &py_kw_dict(vec![]));
		v_url_index.set(py_int(1));
		v_method_value.set({ if py_truthy(&py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), py_module_attr("ast_nodes", "Literal")))) { py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(0)), "value") } else { py_nil() } });
		if py_truthy(&{ let tmp2 = py_bool(py_is_instance(v_method_value.get(), py_type_value("str"))); if !py_truthy(&tmp2) { tmp2 } else { py_bool(!py_in(py_upper(v_method_value.get()), py_set_of(vec![py_str("GET"), py_str("POST"), py_str("PUT"), py_str("PATCH"), py_str("DELETE"), py_str("HEAD")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http_request のメソッドは GET、POST、PUT、PATCH、DELETE、HEAD のどれかです。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
	} else {
		if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("http_get"), py_str("http_delete"), py_str("http_head")])))) {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)])], &py_kw_dict(vec![]));
			v_url_index.set(py_int(0));
		} else {
			let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2), py_int(3)])], &py_kw_dict(vec![]));
			v_url_index.set(py_int(0));
		}
	}
	for tmp3 in py_iter(&py_get_attr(v_expr.get(), "args")) {
		v_arg.set(tmp3);
		let _ = py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![]));
	}
	v_url_arg.set(py_index(py_get_attr(v_expr.get(), "args"), v_url_index.get()));
	if py_truthy(&{ let tmp4 = py_bool(py_is_instance(v_url_arg.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_is_instance(py_get_attr(v_url_arg.get(), "value"), py_type_value("str"))) } }) {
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
	let _ = py_call(py_func("validate_url", py_validate_url), &[py_get_attr(v_url_arg.get(), "value"), v_allow_hosts.get(), py_bool(py_truthy(&{ let tmp9 = v_bot.get(); if !py_truthy(&tmp9) { tmp9 } else { py_get_attr(v_bot.get(), "http_allow_http") } }))], &py_kw_dict(vec![py_str("allow_local"), v_allow_local.get()]));
	("".to_string(), py_nil())
},
			vec![PyHandler { types: vec!["SabaError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_exc = tmp10_v_exc.clone();
	let v_expr = tmp11_v_expr.clone();
	let v_self = tmp12_v_self.clone();
	let v__exc = PyCell::new(v__exc);
	v_exc.set(v__exc.get());
	return ("".to_string(), py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_get_attr(v_exc.get(), "message"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]))));
}) }],
			None);
		if tmp13 == "return" { return tmp14; }
		let _ = tmp14;
	}
	for tmp15 in py_iter(&py_get_attr(v_expr.get(), "args")) {
		v_arg.set(tmp15);
		if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_arg.get(), py_module_attr("ast_nodes", "RecordLiteral"))))) {
			continue;
		}
		for tmp16 in py_iter(&py_get_attr(v_arg.get(), "items")) {
			let tmp17 = py_unpack(tmp16, 2);
			v_key.set(tmp17[0].clone());
			v_value.set(tmp17[1].clone());
			if py_truthy(&{ let tmp18 = py_bool(py_eq(v_key.get(), py_str("timeout"))); if !py_truthy(&tmp18) { tmp18 } else { { let tmp19 = py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp19) { tmp19 } else { py_bool(py_is_instance(py_get_attr(v_value.get(), "value"), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))) } } } }) {
				if py_truthy(&py_unary_op("not", py_bool({ let tmp20 = py_float(0.1); let tmp21 = py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_kw_dict(vec![])); let tmp22 = py_int(30); py_compare(tmp20.clone(), tmp21.clone()) <= 0 && py_compare(tmp21.clone(), tmp22.clone()) <= 0 }))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http の timeout は0.1〜30秒にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
			}
			if py_truthy(&{ let tmp23 = py_bool(py_eq(v_key.get(), py_str("max_bytes"))); if !py_truthy(&tmp23) { tmp23 } else { { let tmp24 = py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp24) { tmp24 } else { py_bool(py_is_instance(py_get_attr(v_value.get(), "value"), py_tuple_of(vec![py_type_value("int"), py_type_value("float")]))) } } } }) {
				if py_truthy(&py_unary_op("not", py_bool({ let tmp25 = py_int(1024); let tmp26 = py_builtin("float", &[py_get_attr(v_value.get(), "value")], &py_kw_dict(vec![])); let tmp27 = py_int(1048576); py_compare(tmp25.clone(), tmp26.clone()) <= 0 && py_compare(tmp26.clone(), tmp27.clone()) <= 0 }))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http の max_bytes は1024〜1048576にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
			}
		}
	}
	return py_str("record");
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_media_builtin(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let v_check_path_literal = PyCell::new(py_nil());
	let v_check_record = PyCell::new(py_nil());
	let v_found = PyCell::new(py_nil());
	let v_image_exts = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_require = PyCell::new(py_nil());
	let v_shifted = PyCell::new(py_nil());
	let v_types = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let v_wanted = PyCell::new(py_nil());
	v_types.set({
let v_context = v_context.clone();
let v_expr = v_expr.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_scope = v_scope.clone();
let v_self = v_self.clone();
py_func_closure("types", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
return {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_arg = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_expr.get(), "args")) {
	v_arg.set(tmp2);
	tmp1_out.push(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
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
let v_counts = PyCell::new(py_pos(pos, kw, 0, "counts", py_missing()));
let v_shape = PyCell::new(py_pos(pos, kw, 1, "shape", py_missing()));
if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), v_counts.get()))) {
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は ".to_string(), py_str_of(v_shape.get()), " の形で書いてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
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
let v_index = PyCell::new(py_pos(pos, kw, 0, "index", py_missing()));
let v_allowed = PyCell::new(py_pos(pos, kw, 1, "allowed", py_missing()));
let v__value = PyCell::new(py_nil());
let v_arg = PyCell::new(py_nil());
if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), v_index.get()) <= 0)) {
	return py_nil();
}
v_arg.set(py_index(py_get_attr(v_expr.get(), "args"), v_index.get()));
if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_arg.get(), py_module_attr("ast_nodes", "RecordLiteral"))))) {
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " のオプションはレコードにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
}
for tmp1 in py_iter(&py_get_attr(v_arg.get(), "items")) {
	let tmp2 = py_unpack(tmp1, 2);
	v_key.set(tmp2[0].clone());
	v__value.set(tmp2[1].clone());
	if py_truthy(&py_bool(!py_in(v_key.get(), v_allowed.get()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_bin_op("+", py_string([py_str_of(v_name.get()), " に ".to_string(), py_str_of(v_key.get()), " は書けません。使えるのは ".to_string()].concat()), py_join(py_str("、"), py_builtin("sorted", &[v_allowed.get()], &py_kw_dict(vec![])))), py_str(" です。")), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
}
py_nil()
}))
});
	v_check_path_literal.set({
let v_expr = v_expr.clone();
let v_self = v_self.clone();
py_func_closure("check_path_literal", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let v_index = PyCell::new(py_pos(pos, kw, 0, "index", py_missing()));
let v_extensions = PyCell::new(py_pos(pos, kw, 1, "extensions", py_missing()));
let v_what = PyCell::new(py_pos(pos, kw, 2, "what", py_missing()));
let v_arg = PyCell::new(py_nil());
let v_exc = PyCell::new(py_nil());
if py_truthy(&py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), v_index.get()) <= 0)) {
	return py_nil();
}
v_arg.set(py_index(py_get_attr(v_expr.get(), "args"), v_index.get()));
if py_truthy(&{ let tmp1 = py_bool(py_is_instance(v_arg.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance(py_get_attr(v_arg.get(), "value"), py_type_value("str"))) } }) {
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
	let _ = py_call(py_func("validate_relative_path", py_validate_relative_path), &[py_get_attr(v_arg.get(), "value"), v_what.get(), v_extensions.get()], &py_kw_dict(vec![]));
	("".to_string(), py_nil())
},
		vec![PyHandler { types: vec!["Exception".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_exc = tmp5_v_exc.clone();
	let v_expr = tmp6_v_expr.clone();
	let v_self = tmp7_v_self.clone();
	let v__exc = PyCell::new(v__exc);
	v_exc.set(v__exc.get());
	return ("".to_string(), py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(py_str_of(v_exc.get())), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]))));
}) }],
		None);
	if tmp8 == "return" { return tmp9; }
	let _ = tmp9;
}
py_nil()
}))
});
	v_image_exts.set(py_set_of(vec![py_str(".png"), py_str(".jpg"), py_str(".jpeg"), py_str(".gif"), py_str(".webp"), py_str(".bmp")]));
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("local_file"), py_str("spoiler_file")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_string([py_str_of(v_name.get()), "(\"assets/cat.png\")".to_string()].concat())], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の1番目はパスの文字列にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(0), py_send_extensions(), v_name.get()], &py_kw_dict(vec![]));
		let _ = py_call(v_check_record.get(), &[py_int(1), py_set_of(vec![py_str("filename"), py_str("description"), py_str("spoiler"), py_str("max_size")])], &py_kw_dict(vec![]));
		return py_str("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("download_attachment")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str("download_attachment(file, \"downloads/cat.png\")")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("attachment"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("download_attachment の1番目は attachment にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("download_attachment の2番目は保存先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(1), py_send_extensions(), v_name.get()], &py_kw_dict(vec![]));
		let _ = py_call(v_check_record.get(), &[py_int(2), py_set_of(vec![py_str("max_size"), py_str("extensions"), py_str("overwrite")])], &py_kw_dict(vec![]));
		return py_str("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("make_image")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_str("make_image(\"generated/card.png\", {width: 800, height: 450, text: \"hello\"})")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("make_image の1番目は出力先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(0), py_set_of(vec![py_str(".png")]), v_name.get()], &py_kw_dict(vec![]));
		let _ = py_call(v_check_record.get(), &[py_int(1), py_set_of(vec![py_str("width"), py_str("height"), py_str("color"), py_str("accent"), py_str("text"), py_str("description"), py_str("spoiler"), py_str("overwrite")])], &py_kw_dict(vec![]));
		return py_str("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("process_image")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str("process_image(file, \"generated/small.png\", {width: 400})")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("attachment"), py_str("file"), py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("process_image の1番目は画像にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("process_image の2番目は出力先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(1), v_image_exts.get(), v_name.get()], &py_kw_dict(vec![]));
		let _ = py_call(v_check_record.get(), &[py_int(2), py_set_of(vec![py_str("width"), py_str("height"), py_str("crop_x"), py_str("crop_y"), py_str("crop_width"), py_str("crop_height"), py_str("grayscale"), py_str("flip"), py_str("rotate"), py_str("description"), py_str("spoiler"), py_str("overwrite"), py_str("max_size")])], &py_kw_dict(vec![]));
		return py_str("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("overlay_image")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(3), py_int(4)]), py_str("overlay_image(file, \"assets/frame.png\", \"generated/framed.png\")")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp1 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("attachment"), py_str("file"), py_str("string"), py_str("unknown")]))); if py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("attachment"), py_str("file"), py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("overlay_image の1・2番目は画像にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(2)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("overlay_image の3番目は出力先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(2), v_image_exts.get(), v_name.get()], &py_kw_dict(vec![]));
		let _ = py_call(v_check_record.get(), &[py_int(3), py_set_of(vec![py_str("x"), py_str("y"), py_str("width"), py_str("height"), py_str("description"), py_str("spoiler"), py_str("overwrite"), py_str("max_size")])], &py_kw_dict(vec![]));
		return py_str("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("frame_image")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2), py_int(3)]), py_str("frame_image(file, \"generated/framed.png\", {style: \"gold\", shadow: true, title: \"題名\", author: \"作者\"})")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("attachment"), py_str("file"), py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("frame_image の1番目は画像にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("frame_image の2番目は出力先のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_path_literal.get(), &[py_int(1), v_image_exts.get(), v_name.get()], &py_kw_dict(vec![]));
		let _ = py_call(v_check_record.get(), &[py_int(2), py_set_of(vec![py_str("style"), py_str("shadow"), py_str("title"), py_str("author"), py_str("width"), py_str("frame_width"), py_str("description"), py_str("spoiler"), py_str("overwrite"), py_str("max_size")])], &py_kw_dict(vec![]));
		if py_truthy(&{ let tmp2 = py_bool(py_compare(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)) > 0); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_is_instance(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_module_attr("ast_nodes", "RecordLiteral"))) } }) {
			for tmp3 in py_iter(&py_get_attr(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), "items")) {
				let tmp4 = py_unpack(tmp3, 2);
				v_key.set(tmp4[0].clone());
				v_value.set(tmp4[1].clone());
				if py_truthy(&{ let tmp5 = py_bool(py_eq(v_key.get(), py_str("style"))); if !py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(py_is_instance(py_get_attr(v_value.get(), "value"), py_type_value("str"))); if !py_truthy(&tmp7) { tmp7 } else { py_bool(!py_in(py_lower(py_strip(py_get_attr(v_value.get(), "value"), py_nil(), 0)), py_set_of(vec![py_str("gold"), py_str("wood"), py_str("black"), py_str("white"), py_str("silver"), py_str("金"), py_str("木"), py_str("黒"), py_str("白"), py_str("銀")]))) } } } } } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("frame_image の style は gold（金）、wood（木）、black（黒）、white（白）、silver（銀）のどれかです。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
			}
		}
		return py_str("file");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("image_info")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("image_info(file)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("attachment"), py_str("file"), py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("image_info の引数は画像にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("record");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("transcribe_file")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2)]), py_str("transcribe_file(\"recordings/voice.wav\", {language: \"ja\"})")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("file"), py_str("attachment"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("transcribe_file の1番目は音声ファイルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(v_check_record.get(), &[py_int(1), py_set_of(vec![py_str("language"), py_str("prompt")])], &py_kw_dict(vec![]));
		return py_str("transcript");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("delete_recording")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("delete_recording(recording)")], &py_kw_dict(vec![]));
		if py_truthy(&py_unary_op("not", py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "voice_recording"))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("delete_recording には bot 宣言の voice_recording enabled が必要です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("recording"), py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("delete_recording の引数は録音か recordings/ 配下のパスにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("boolean");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("reaction_users"), py_str("list_reaction_users")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2), py_int(3)]), py_str("reaction_users(message, \"👍\", 100)")], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "_require_declared"), &[py_str("read_message_history"), v_permissions.get(), py_get_attr(v_expr.get(), "line"), v_name.get()], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("message"), py_str("reaction"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の1番目はメッセージかリアクションにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp8 = py_bool(py_compare(py_len(v_found.get()), py_int(1)) > 0); if !py_truthy(&tmp8) { tmp8 } else { { let tmp9 = py_bool(!py_eq(py_index(v_found.get(), py_int(0)), py_str("reaction"))); if !py_truthy(&tmp9) { tmp9 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("emoji"), py_str("unknown")]))) } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の2番目は絵文字にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("guild_emoji")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("guild_emoji(\"saba\")")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("guild_emoji の引数は絵文字名にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("emoji");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("emoji_mention")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("emoji_mention(\"saba\")")], &py_kw_dict(vec![]));
		let _ = py_call(v_types.get(), &[], &py_kw_dict(vec![]));
		return py_str("string");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("first_attachment")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("first_attachment(message)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("message"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("first_attachment の引数はメッセージにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("attachment");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("has_permission"), py_str("has_any_permission"), py_str("has_all_permissions"), py_str("member_permissions")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1), py_int(2), py_int(3)]), py_string([py_str_of(v_name.get()), "(member, ...)".to_string()].concat())], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("member"), py_str("user"), py_str("role"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の1番目はメンバーかロールにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp10 = py_bool(!py_eq(v_name.get(), py_str("member_permissions"))); if !py_truthy(&tmp10) { tmp10 } else { py_bool(py_compare(py_len(v_found.get()), py_int(2)) < 0) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " には権限名が必要です。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_compare(py_len(v_found.get()), py_int(1)) > 0)) {
			v_wanted.set({ if py_truthy(&py_bool(py_eq(v_name.get(), py_str("has_permission")))) { py_set_of(vec![py_str("string"), py_str("unknown")]) } else { py_set_of(vec![py_str("list"), py_str("channel"), py_str("thread"), py_str("unknown")]) } });
			if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), v_wanted.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の2番目が正しくありません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("has_permission"), py_str("has_any_permission"), py_str("has_all_permissions")])))) {
				v_shifted.set(py_call(py_module_attr("ast_nodes", "Call"), &[], &py_kw_dict(vec![py_str("func"), py_get_attr(v_expr.get(), "func"), py_str("args"), py_slice(py_get_attr(v_expr.get(), "args"), py_int(1), py_nil(), py_nil()), py_str("line"), py_get_attr(v_expr.get(), "line")])));
				let _ = py_call(py_get_attr(v_self.get(), "_check_permission_name_literal"), &[v_shifted.get()], &py_kw_dict(vec![]));
			}
		}
		return { if py_truthy(&py_bool(py_eq(v_name.get(), py_str("member_permissions")))) { py_str("list") } else { py_str("boolean") } };
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("bot_permissions")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0), py_int(1)]), py_str("bot_permissions()")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp11 = v_found.get(); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("thread"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("bot_permissions の引数はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("has_role"), py_str("has_any_role"), py_str("has_all_roles")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_string([py_str_of(v_name.get()), "(member, role)".to_string()].concat())], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("member"), py_str("user"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の1番目はメンバーにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_wanted.set({ if py_truthy(&py_bool(py_eq(v_name.get(), py_str("has_role")))) { py_set_of(vec![py_str("role"), py_str("string"), py_str("unknown")]) } else { py_set_of(vec![py_str("list"), py_str("unknown")]) } });
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), v_wanted.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の2番目が正しくありません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("boolean");
	}
	if py_truthy(&py_bool(py_in(v_name.get(), py_set_of(vec![py_str("is_owner"), py_str("is_administrator")])))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_string([py_str_of(v_name.get()), "(member)".to_string()].concat())], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("member"), py_str("user"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " の引数はメンバーにしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("boolean");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("is_bot_owner")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("is_bot_owner(member)")], &py_kw_dict(vec![]));
		let _ = py_set_attr(v_self.get(), "_uses_bot_owner", py_bool(true));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("member"), py_str("user"), py_str("string"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("is_bot_owner の引数はメンバーかユーザーIDの文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("boolean");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("bot_owner_ids")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(0)]), py_str("bot_owner_ids()")], &py_kw_dict(vec![]));
		let _ = py_set_attr(v_self.get(), "_uses_bot_owner", py_bool(true));
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("list_channel_overwrites")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(1)]), py_str("list_channel_overwrites(channel)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("thread"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("list_channel_overwrites の引数はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("channel_overwrite")))) {
		let _ = py_call(v_require.get(), &[py_set_of(vec![py_int(2)]), py_str("channel_overwrite(channel, role)")], &py_kw_dict(vec![]));
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("thread"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("channel_overwrite の1番目はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("role"), py_str("member"), py_str("user"), py_str("mentionable"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("channel_overwrite の2番目はロールかメンバーにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("record");
	}
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " は呼び出せません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_message_builtin(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_expr = PyCell::new(py_pos(pos, kw, 1, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 2, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 3, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 4, "permissions", py_missing()));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 5, "guild_only", py_missing()));
	let v_found = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_limit_arg = PyCell::new(py_nil());
	let v_options = PyCell::new(py_nil());
	let v_record = PyCell::new(py_nil());
	let v_types = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let v_value_expr = PyCell::new(py_nil());
	v_types.set({
let v_context = v_context.clone();
let v_expr = v_expr.clone();
let v_guild_only = v_guild_only.clone();
let v_permissions = v_permissions.clone();
let v_scope = v_scope.clone();
let v_self = v_self.clone();
py_func_closure("types", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
return {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_arg = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_expr.get(), "args")) {
	v_arg.set(tmp2);
	tmp1_out.push(py_call(py_get_attr(v_self.get(), "_check_expr"), &[v_arg.get(), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
};
}))
});
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("purge_messages")))) {
		if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), py_set_of(vec![py_int(2), py_int(3)])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages は (channel, 上限) の形で書いてください。上限は必須です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の1番目はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の上限は整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_limit_arg.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(1)));
		if py_truthy(&py_bool(py_is_instance(v_limit_arg.get(), py_module_attr("ast_nodes", "Literal")))) {
			v_value.set(py_get_attr(v_limit_arg.get(), "value"));
			if py_truthy(&{ let tmp1 = py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")])))); if py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_is_instance(v_value.get(), py_type_value("bool"))); if py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_unary_op("not", py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![])))); if py_truthy(&tmp3) { tmp3 } else { py_unary_op("not", py_bool({ let tmp4 = py_int(1); let tmp5 = v_value.get(); let tmp6 = py_int(100); py_compare(tmp4.clone(), tmp5.clone()) <= 0 && py_compare(tmp5.clone(), tmp6.clone()) <= 0 })) } } } } } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の上限は1〜100の整数にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		v_options.set(py_dict_of(vec![py_str("limit"), v_limit_arg.get()]));
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			v_record.set(py_index(py_get_attr(v_expr.get(), "args"), py_int(2)));
			if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_record.get(), py_module_attr("ast_nodes", "RecordLiteral"))))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の3番目はレコードにしてください（例: {from: member, contains: \"x\"}）。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			for tmp7 in py_iter(&py_get_attr(v_record.get(), "items")) {
				let tmp8 = py_unpack(tmp7, 2);
				v_key.set(tmp8[0].clone());
				v_value_expr.set(tmp8[1].clone());
				if py_truthy(&py_bool(py_eq(v_key.get(), py_str("limit")))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の上限は2番目に書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
				}
				let _ = py_set_index(v_options.get(), v_key.get(), v_value_expr.get());
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "_require_permission"), &[py_str("purge_messages"), v_permissions.get(), v_guild_only.get(), v_context.get(), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		for tmp9 in py_iter(&py_items(v_options.get())) {
			let tmp10 = py_unpack(tmp9, 2);
			v_key.set(tmp10[0].clone());
			v_value_expr.set(tmp10[1].clone());
			if py_truthy(&py_bool(py_eq(v_key.get(), py_str("limit")))) {
				continue;
			}
			if py_truthy(&py_bool(!py_in(v_key.get(), py_set_of(vec![py_str("from"), py_str("contains"), py_str("reason"), py_str("before"), py_str("after")])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["purge_messages に ".to_string(), py_str_of(v_key.get()), " は書けません。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&{ let tmp11 = py_bool(py_eq(v_key.get(), py_str("contains"))); if !py_truthy(&tmp11) { tmp11 } else { { let tmp12 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp12) { tmp12 } else { py_bool(!py_in(py_str("message_content"), py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "intents"))) } } } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("purge_messages の contains には bot 宣言の intents に message_content が必要です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		return py_str("number");
	}
	if py_truthy(&{ let tmp13 = py_bool(!py_in(py_str("read_message_history"), v_permissions.get())); if !py_truthy(&tmp13) { tmp13 } else { py_bool(!py_in(py_str("administrator"), v_permissions.get())) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_name.get()), " には permission read_message_history（メッセージ履歴の閲覧）か bot_permission read_message_history の宣言が必要です。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("fetch_message")))) {
		if py_truthy(&py_bool(!py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(2)))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("fetch_message は (channel, メッセージID) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp14 = py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("unknown")]))); if py_truthy(&tmp14) { tmp14 } else { py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("fetch_message は (channel, メッセージID) の形で書いてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("message");
	}
	if py_truthy(&py_bool(py_eq(v_name.get(), py_str("fetch_messages")))) {
		if py_truthy(&py_bool(!py_in(py_len(py_get_attr(v_expr.get(), "args")), py_set_of(vec![py_int(2), py_int(3)])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("fetch_messages は (channel, 件数) の形で書いてください。件数は必須です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("unknown")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("fetch_messages の1番目はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_check_history_limit"), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(1)), py_index(v_found.get(), py_int(1)), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
			let _ = py_call(py_get_attr(v_self.get(), "_check_history_options"), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
		}
		return py_str("list");
	}
	if py_truthy(&py_bool(!py_eq(py_len(py_get_attr(v_expr.get(), "args")), py_int(3)))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("search_messages は (channel, キーワード, 件数) の形で書いてください。件数は必須です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp15 = py_bool(!py_is(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), py_nil())); if !py_truthy(&tmp15) { tmp15 } else { py_bool(!py_in(py_str("message_content"), py_get_attr(py_get_attr(py_get_attr(v_self.get(), "program"), "bot"), "intents"))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("search_messages には bot 宣言の intents に message_content が必要です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	v_found.set(py_call(v_types.get(), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(0)), py_set_of(vec![py_str("channel"), py_str("unknown")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("search_messages の1番目はチャンネルにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_in(py_index(v_found.get(), py_int(1)), py_set_of(vec![py_str("string"), py_str("unknown")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("search_messages のキーワードは文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "_check_history_limit"), &[py_index(py_get_attr(v_expr.get(), "args"), py_int(2)), py_index(v_found.get(), py_int(2)), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![]));
	return py_str("list");
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_history_limit(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_arg = PyCell::new(py_pos(pos, kw, 0, "arg", py_missing()));
	let v_arg_type = PyCell::new(py_pos(pos, kw, 1, "arg_type", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 2, "line", py_missing()));
	let v_value = PyCell::new(py_nil());
	if py_truthy(&py_bool(!py_in(v_arg_type.get(), py_set_of(vec![py_str("number"), py_str("unknown")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("履歴取得の件数は整数にしてください。"), v_line.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_is_instance(v_arg.get(), py_module_attr("ast_nodes", "Literal")))) {
		v_value.set(py_get_attr(v_arg.get(), "value"));
		if py_truthy(&{ let tmp1 = py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")])))); if py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_is_instance(v_value.get(), py_type_value("bool"))); if py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_unary_op("not", py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![])))); if py_truthy(&tmp3) { tmp3 } else { py_unary_op("not", py_bool({ let tmp4 = py_int(1); let tmp5 = v_value.get(); let tmp6 = py_int(100); py_compare(tmp4.clone(), tmp5.clone()) <= 0 && py_compare(tmp5.clone(), tmp6.clone()) <= 0 })) } } } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("履歴取得の件数は1〜100の整数にしてください。"), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_history_options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_arg = PyCell::new(py_pos(pos, kw, 0, "arg", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v__value = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_arg.get(), py_module_attr("ast_nodes", "RecordLiteral"))))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("fetch_messages の3番目はレコードにしてください（例: {before: message}）。"), v_line.get()], &py_kw_dict(vec![])));
	}
	for tmp1 in py_iter(&py_get_attr(v_arg.get(), "items")) {
		let tmp2 = py_unpack(tmp1, 2);
		v_key.set(tmp2[0].clone());
		v__value.set(tmp2[1].clone());
		if py_truthy(&py_bool(!py_in(v_key.get(), py_set_of(vec![py_str("before"), py_str("after"), py_str("from")])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["fetch_messages に ".to_string(), py_str_of(v_key.get()), " は書けません。before、after、from だけ書けます。".to_string()].concat()), v_line.get()], &py_kw_dict(vec![])));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__check_binary(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_expr = PyCell::new(py_pos(pos, kw, 0, "expr", py_missing()));
	let v_scope = PyCell::new(py_pos(pos, kw, 1, "scope", py_missing()));
	let v_context = PyCell::new(py_pos(pos, kw, 2, "context", py_missing()));
	let v_permissions = PyCell::new(py_pos(pos, kw, 3, "permissions", py_builtin("frozenset", &[], &py_kw_dict(vec![]))));
	let v_guild_only = PyCell::new(py_pos(pos, kw, 4, "guild_only", py_bool(false)));
	let v_left = PyCell::new(py_nil());
	let v_op = PyCell::new(py_nil());
	let v_right = PyCell::new(py_nil());
	v_left.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_expr.get(), "left"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
	v_right.set(py_call(py_get_attr(v_self.get(), "_check_expr"), &[py_get_attr(v_expr.get(), "right"), v_scope.get(), v_context.get(), v_permissions.get(), v_guild_only.get()], &py_kw_dict(vec![])));
	v_op.set(py_get_attr(v_expr.get(), "op"));
	if py_truthy(&py_bool(py_in(v_op.get(), py_set_of(vec![py_str("and"), py_str("or")])))) {
		if py_truthy(&{ let tmp1 = py_bool(!py_in(v_left.get(), py_set_of(vec![py_str("boolean"), py_str("unknown")]))); if py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(v_right.get(), py_set_of(vec![py_str("boolean"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_op.get()), " の両側は真偽値にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("boolean");
	}
	if py_truthy(&py_bool(py_eq(v_op.get(), py_str("contains")))) {
		if py_truthy(&py_bool(py_in(v_left.get(), py_set_of(vec![py_str("list"), py_str("record")])))) {
			return py_str("boolean");
		}
		if py_truthy(&{ let tmp2 = py_bool(!py_in(v_left.get(), py_set_of(vec![py_str("string"), py_str("unknown")]))); if py_truthy(&tmp2) { tmp2 } else { py_bool(!py_in(v_right.get(), py_set_of(vec![py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("contains の左は文字列・リスト・レコードにしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("boolean");
	}
	if py_truthy(&py_bool(py_in(v_op.get(), py_set_of(vec![py_str("=="), py_str("!=")])))) {
		if py_truthy(&{ let tmp3 = py_bool(!py_in(v_left.get(), py_set_of(vec![py_str("unknown"), py_str("none")]))); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(!py_in(v_right.get(), py_set_of(vec![py_str("unknown"), py_str("none")]))); if !py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_bool(!py_eq(v_left.get(), v_right.get())); if !py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_bool(!py_eq(py_set_of(vec![v_left.get(), v_right.get()]), py_set_of(vec![py_str("member"), py_str("user")]))); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(!py_in(py_str("mentionable"), py_set_of(vec![v_left.get(), v_right.get()]))); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_bool(!py_in(py_str("list"), py_set_of(vec![v_left.get(), v_right.get()]))); if !py_truthy(&tmp8) { tmp8 } else { py_bool(!py_in(py_str("record"), py_set_of(vec![v_left.get(), v_right.get()]))) } } } } } } } } } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("比べる値の型が合っていません。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("boolean");
	}
	if py_truthy(&py_bool(py_in(v_op.get(), py_set_of(vec![py_str("<"), py_str("<="), py_str(">"), py_str(">=")])))) {
		if py_truthy(&{ let tmp9 = py_bool(!py_in(v_left.get(), py_set_of(vec![py_str("number"), py_str("string"), py_str("unknown")]))); if py_truthy(&tmp9) { tmp9 } else { py_bool(!py_in(v_right.get(), py_set_of(vec![py_str("number"), py_str("string"), py_str("unknown")]))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("大小を比べられるのは数値か文字列です。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp10 = py_bool(!py_eq(v_left.get(), py_str("unknown"))); if !py_truthy(&tmp10) { tmp10 } else { { let tmp11 = py_bool(!py_eq(v_right.get(), py_str("unknown"))); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_eq(v_left.get(), v_right.get())) } } } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("比べる値の型が合っていません。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
		}
		return py_str("boolean");
	}
	if py_truthy(&py_bool(py_eq(v_op.get(), py_str("+")))) {
		if py_truthy(&{ let tmp12 = py_bool(py_eq(v_left.get(), py_str("record"))); if !py_truthy(&tmp12) { tmp12 } else { py_bool(py_in(v_right.get(), py_set_of(vec![py_str("record"), py_str("unknown")]))) } }) {
			return py_str("record");
		}
		if py_truthy(&{ let tmp13 = py_bool(py_eq(v_right.get(), py_str("record"))); if !py_truthy(&tmp13) { tmp13 } else { py_bool(py_eq(v_left.get(), py_str("unknown"))) } }) {
			return py_str("record");
		}
		if py_truthy(&{ let tmp14 = py_bool(py_eq(v_left.get(), py_str("list"))); if !py_truthy(&tmp14) { tmp14 } else { py_bool(py_in(v_right.get(), py_set_of(vec![py_str("list"), py_str("unknown")]))) } }) {
			return py_str("list");
		}
		if py_truthy(&{ let tmp15 = py_bool(py_eq(v_right.get(), py_str("list"))); if !py_truthy(&tmp15) { tmp15 } else { py_bool(py_eq(v_left.get(), py_str("unknown"))) } }) {
			return py_str("list");
		}
		if py_truthy(&{ let tmp16 = py_bool(py_eq(v_left.get(), py_str("string"))); if py_truthy(&tmp16) { tmp16 } else { py_bool(py_eq(v_right.get(), py_str("string"))) } }) {
			return py_str("string");
		}
		if py_truthy(&{ let tmp17 = py_bool(py_in(v_left.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))); if !py_truthy(&tmp17) { tmp17 } else { py_bool(py_in(v_right.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))) } }) {
			return py_str("number");
		}
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("+ の両側は数値か文字列にしてください。"), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp18 = py_bool(py_eq(v_op.get(), py_str("*"))); if !py_truthy(&tmp18) { tmp18 } else { { let tmp19 = py_bool(py_in(v_left.get(), py_set_of(vec![py_str("string"), py_str("list")]))); if !py_truthy(&tmp19) { tmp19 } else { py_bool(py_in(v_right.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))) } } } }) {
		return v_left.get();
	}
	if py_truthy(&{ let tmp20 = py_bool(!py_in(v_left.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))); if py_truthy(&tmp20) { tmp20 } else { py_bool(!py_in(v_right.get(), py_set_of(vec![py_str("number"), py_str("unknown")]))) } }) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_op.get()), " の両側は数値にしてください。".to_string()].concat()), py_get_attr(v_expr.get(), "line")], &py_kw_dict(vec![])));
	}
	return py_str("number");
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_Checker__warn_token_like(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_text = PyCell::new(py_pos(pos, kw, 0, "text", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v_location = PyCell::new(py_nil());
	if py_truthy(&py_call(py_get_attr(G_CHECKER__TOKEN_LIKE.with(|c| c.borrow().clone()), "search"), &[v_text.get()], &py_kw_dict(vec![]))) {
		v_location.set({ if py_truthy(&py_get_attr(py_get_attr(v_self.get(), "program"), "filename")) { py_string([py_str_of(py_get_attr(py_get_attr(v_self.get(), "program"), "filename")), ":".to_string(), py_str_of(v_line.get())].concat()) } else { py_string([py_str_of(v_line.get()), "行目".to_string()].concat()) } });
		let _ = py_append(py_get_attr(v_self.get(), "warnings"), py_string([py_str_of(v_location.get()), ": トークンらしき文字列があります。トークンはコードへ書かず、環境変数 DISCORD_TOKEN を使ってください。".to_string()].concat()));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_checker_check_program(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	return py_call(py_get_attr(py_call(py_class_value("Checker"), &[v_program.get()], &py_kw_dict(vec![])), "check"), &[], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn py_init_checker() {
	let _ = py_register_class("CheckResult", py_class("CheckResult", vec![]));
	let _ = py_register_class("Checker", py_class("Checker", vec![("__init__", py_func("__init__", fn_checker_Checker___init__)), ("error", py_func("error", fn_checker_Checker_error)), ("check", py_func("check", fn_checker_Checker_check)), ("_check_declared_body", py_func("_check_declared_body", fn_checker_Checker__check_declared_body)), ("_check_stores", py_func("_check_stores", fn_checker_Checker__check_stores)), ("_check_histories", py_func("_check_histories", fn_checker_Checker__check_histories)), ("_check_functions", py_func("_check_functions", fn_checker_Checker__check_functions)), ("_inject_store_scope", py_func("_inject_store_scope", fn_checker_Checker__inject_store_scope)), ("_check_schedules", py_func("_check_schedules", fn_checker_Checker__check_schedules)), ("_check_reminders", py_func("_check_reminders", fn_checker_Checker__check_reminders)), ("_check_modals", py_func("_check_modals", fn_checker_Checker__check_modals)), ("_check_modal_field", py_func("_check_modal_field", fn_checker_Checker__check_modal_field)), ("_check_component_handlers", py_func("_check_component_handlers", fn_checker_Checker__check_component_handlers)), ("_check_bot_settings", py_func("_check_bot_settings", fn_checker_Checker__check_bot_settings)), ("_check_presence_values", py_func("_check_presence_values", fn_checker_Checker__check_presence_values)), ("_check_prefix_text", py_func("_check_prefix_text", fn_checker_Checker__check_prefix_text)), ("_check_all_commands", py_func("_check_all_commands", fn_checker_Checker__check_all_commands)), ("_check_command_name", py_func("_check_command_name", fn_checker_Checker__check_command_name)), ("_check_group", py_func("_check_group", fn_checker_Checker__check_group)), ("_check_command_settings", py_func("_check_command_settings", fn_checker_Checker__check_command_settings)), ("_check_localizations", py_func("_check_localizations", fn_checker_Checker__check_localizations)), ("_check_command", py_func("_check_command", fn_checker_Checker__check_command)), ("_check_option", py_func("_check_option", fn_checker_Checker__check_option)), ("_check_default", py_func("_check_default", fn_checker_Checker__check_default)), ("_check_declared_permissions", py_func("_check_declared_permissions", fn_checker_Checker__check_declared_permissions)), ("_check_permissions", py_func("_check_permissions", fn_checker_Checker__check_permissions)), ("_require_permission", py_func("_require_permission", fn_checker_Checker__require_permission)), ("_require_voice_intent", py_func("_require_voice_intent", fn_checker_Checker__require_voice_intent)), ("_check_body", py_func("_check_body", fn_checker_Checker__check_body)), ("_check_statement", py_func("_check_statement", fn_checker_Checker__check_statement)), ("_check_assign", py_func("_check_assign", fn_checker_Checker__check_assign)), ("_check_permission_list", py_func("_check_permission_list", fn_checker_Checker__check_permission_list)), ("_check_leave_guild", py_func("_check_leave_guild", fn_checker_Checker__check_leave_guild)), ("_check_action", py_func("_check_action", fn_checker_Checker__check_action)), ("_check_datetime_text", py_func("_check_datetime_text", fn_checker_Checker__check_datetime_text)), ("_check_asset_path", py_func("_check_asset_path", fn_checker_Checker__check_asset_path)), ("_check_string_list_literal", py_func("_check_string_list_literal", fn_checker_Checker__check_string_list_literal)), ("_check_audio_path", py_func("_check_audio_path", fn_checker_Checker__check_audio_path)), ("_require_declared", py_func("_require_declared", fn_checker_Checker__require_declared)), ("_check_media_send", py_func("_check_media_send", fn_checker_Checker__check_media_send)), ("_check_media_url", py_func("_check_media_url", fn_checker_Checker__check_media_url)), ("_check_send_options", py_func("_check_send_options", fn_checker_Checker__check_send_options)), ("_check_purge", py_func("_check_purge", fn_checker_Checker__check_purge)), ("_check_payload", py_func("_check_payload", fn_checker_Checker__check_payload)), ("_check_button", py_func("_check_button", fn_checker_Checker__check_button)), ("_check_select", py_func("_check_select", fn_checker_Checker__check_select)), ("_check_select_options", py_func("_check_select_options", fn_checker_Checker__check_select_options)), ("_check_poll", py_func("_check_poll", fn_checker_Checker__check_poll)), ("_check_layout", py_func("_check_layout", fn_checker_Checker__check_layout)), ("_check_url", py_func("_check_url", fn_checker_Checker__check_url)), ("_check_embed", py_func("_check_embed", fn_checker_Checker__check_embed)), ("_check_text_expr", py_func("_check_text_expr", fn_checker_Checker__check_text_expr)), ("_require_literal", py_func("_require_literal", fn_checker_Checker__require_literal)), ("_check_expr", py_func("_check_expr", fn_checker_Checker__check_expr)), ("_check_call", py_func("_check_call", fn_checker_Checker__check_call)), ("_check_permission_name_literal", py_func("_check_permission_name_literal", fn_checker_Checker__check_permission_name_literal)), ("_check_community_builtin", py_func("_check_community_builtin", fn_checker_Checker__check_community_builtin)), ("_check_builtin", py_func("_check_builtin", fn_checker_Checker__check_builtin)), ("_check_http_builtin", py_func("_check_http_builtin", fn_checker_Checker__check_http_builtin)), ("_check_media_builtin", py_func("_check_media_builtin", fn_checker_Checker__check_media_builtin)), ("_check_message_builtin", py_func("_check_message_builtin", fn_checker_Checker__check_message_builtin)), ("_check_history_limit", py_func("_check_history_limit", fn_checker_Checker__check_history_limit)), ("_check_history_options", py_func("_check_history_options", fn_checker_Checker__check_history_options)), ("_check_binary", py_func("_check_binary", fn_checker_Checker__check_binary)), ("_warn_token_like", py_func("_warn_token_like", fn_checker_Checker__warn_token_like))]));
	G_CHECKER__TIMEZONES.with(|c| *c.borrow_mut() = py_nil());
	G_CHECKER_KNOWN_INTENTS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("guilds"), py_str("guild_members"), py_str("guild_moderation"), py_str("guild_emojis_and_stickers"), py_str("guild_integrations"), py_str("guild_webhooks"), py_str("guild_invites"), py_str("guild_voice_states"), py_str("guild_presences"), py_str("guild_messages"), py_str("guild_reactions"), py_str("guild_typing"), py_str("direct_messages"), py_str("direct_reactions"), py_str("direct_typing"), py_str("message_content"), py_str("guild_scheduled_events"), py_str("auto_moderation_configuration"), py_str("auto_moderation_execution"), py_str("guild_polls"), py_str("direct_polls")]));
	G_CHECKER_OPTION_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("string"), py_str("number"), py_str("integer"), py_str("boolean"), py_str("member"), py_str("channel"), py_str("text_channel"), py_str("voice_channel"), py_str("role"), py_str("user"), py_str("mentionable"), py_str("attachment")]));
	G_CHECKER_PARAM_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("unknown"), py_str("string"), py_str("number"), py_str("boolean"), py_str("list"), py_str("record"), py_str("dict"), py_str("datetime"), py_str("member"), py_str("user"), py_str("channel"), py_str("guild"), py_str("role"), py_str("message"), py_str("mentionable"), py_str("attachment"), py_str("thread"), py_str("invite"), py_str("emoji"), py_str("sticker"), py_str("presence"), py_str("scheduled_event"), py_str("automod_rule"), py_str("automod_execution"), py_str("audit_log_entry"), py_str("webhook"), py_str("forum_tag"), py_str("stage_instance"), py_str("soundboard_sound"), py_str("file"), py_str("recording"), py_str("transcript")]));
	G_CHECKER_REMINDER_PARAM_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("unknown"), py_str("string"), py_str("number"), py_str("boolean"), py_str("list"), py_str("record"), py_str("dict"), py_str("datetime")]));
	G_CHECKER_STORE_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("string"), py_str("number"), py_str("boolean"), py_str("dict")]));
	G_CHECKER_OPTION_TYPE_MAP.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str("string"), py_str("string"), py_str("number"), py_str("number"), py_str("integer"), py_str("number"), py_str("boolean"), py_str("boolean"), py_str("member"), py_str("member"), py_str("channel"), py_str("channel"), py_str("text_channel"), py_str("channel"), py_str("voice_channel"), py_str("channel"), py_str("role"), py_str("role"), py_str("user"), py_str("user"), py_str("mentionable"), py_str("mentionable"), py_str("attachment"), py_str("attachment")]));
	G_CHECKER__MEMBER_PROPS.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("username"), py_str("string"), py_str("global_name"), py_str("string"), py_str("display_name"), py_str("string"), py_str("nickname"), py_str("string"), py_str("nick"), py_str("string"), py_str("mention"), py_str("string"), py_str("bot"), py_str("boolean"), py_str("avatar_url"), py_str("string"), py_str("created_at"), py_str("string"), py_str("joined_at"), py_str("string"), py_str("roles"), py_str("list"), py_str("role_count"), py_str("number"), py_str("role_names"), py_str("list"), py_str("top_role"), py_str("role"), py_str("color"), py_str("string"), py_str("guild"), py_str("guild"), py_str("voice_channel"), py_str("channel"), py_str("status"), py_str("string"), py_str("activity"), py_str("string"), py_str("activities"), py_str("list"), py_str("presence"), py_str("presence"), py_str("pending"), py_str("boolean"), py_str("premium_since"), py_str("string"), py_str("timed_out_until"), py_str("string"), py_str("is_on_mobile"), py_str("boolean"), py_str("voice_mute"), py_str("boolean"), py_str("voice_deaf"), py_str("boolean"), py_str("permissions"), py_str("list")]));
	G_CHECKER__CHANNEL_PROPS.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("mention"), py_str("string"), py_str("type"), py_str("string"), py_str("voice"), py_str("boolean"), py_str("topic"), py_str("string"), py_str("guild"), py_str("guild"), py_str("position"), py_str("number"), py_str("category"), py_str("channel"), py_str("category_id"), py_str("string"), py_str("slowmode_delay"), py_str("number"), py_str("nsfw"), py_str("boolean"), py_str("created_at"), py_str("string"), py_str("jump_url"), py_str("string"), py_str("member_count"), py_str("number"), py_str("members"), py_str("list"), py_str("overwrites"), py_str("list"), py_str("parent"), py_str("channel"), py_str("available_tags"), py_str("list"), py_str("applied_tags"), py_str("list"), py_str("default_sort_order"), py_str("string"), py_str("default_layout"), py_str("string"), py_str("require_tag"), py_str("boolean"), py_str("default_thread_slowmode"), py_str("number"), py_str("default_reaction_emoji"), py_str("string"), py_str("stage_instance"), py_str("stage_instance")]));
	G_CHECKER_PROPERTIES.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str("message"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("content"), py_str("string"), py_str("clean_content"), py_str("string"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("pinned"), py_str("boolean"), py_str("jump_url"), py_str("string"), py_str("created_at"), py_str("string"), py_str("edited_at"), py_str("string"), py_str("edited"), py_str("boolean"), py_str("reference"), py_str("message"), py_str("reference_id"), py_str("string"), py_str("attachments"), py_str("list"), py_str("attachment_count"), py_str("number"), py_str("embeds"), py_str("list"), py_str("embed_count"), py_str("number"), py_str("reactions"), py_str("list"), py_str("reaction_count"), py_str("number"), py_str("mentions"), py_str("list"), py_str("mention_count"), py_str("number"), py_str("role_mentions"), py_str("list"), py_str("channel_mentions"), py_str("list"), py_str("mention_everyone"), py_str("boolean"), py_str("type"), py_str("string"), py_str("system"), py_str("boolean"), py_str("tts"), py_str("boolean"), py_str("webhook_id"), py_str("string"), py_str("poll"), py_str("poll"), py_str("stickers"), py_str("list"), py_str("sticker_count"), py_str("number")]), py_str("poll"), py_dict_of(vec![py_str("question"), py_str("string"), py_str("answers"), py_str("list"), py_str("answer_count"), py_str("number"), py_str("total_votes"), py_str("number"), py_str("multiple"), py_str("boolean"), py_str("expires_at"), py_str("string"), py_str("finalized"), py_str("boolean"), py_str("victor"), py_str("string")]), py_str("member"), py_builtin("dict", &[G_CHECKER__MEMBER_PROPS.with(|c| c.borrow().clone())], &py_kw_dict(vec![])), py_str("user"), py_builtin("dict", &[G_CHECKER__MEMBER_PROPS.with(|c| c.borrow().clone())], &py_kw_dict(vec![])), py_str("channel"), py_builtin("dict", &[G_CHECKER__CHANNEL_PROPS.with(|c| c.borrow().clone())], &py_kw_dict(vec![])), py_str("thread"), py_dict_of(vec![py_star(G_CHECKER__CHANNEL_PROPS.with(|c| c.borrow().clone())), py_str("parent"), py_str("channel"), py_str("owner"), py_str("member"), py_str("archived"), py_str("boolean"), py_str("locked"), py_str("boolean"), py_str("private"), py_str("boolean"), py_str("auto_archive_duration"), py_str("number"), py_str("message_count"), py_str("number"), py_str("archived_at"), py_str("string"), py_str("applied_tags"), py_str("list"), py_str("tag_names"), py_str("list"), py_str("pinned"), py_str("boolean"), py_str("invitable"), py_str("boolean")]), py_str("guild"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("description"), py_str("string"), py_str("icon_url"), py_str("string"), py_str("banner_url"), py_str("string"), py_str("splash_url"), py_str("string"), py_str("discovery_splash_url"), py_str("string"), py_str("system_channel_flags"), py_str("list"), py_str("created_at"), py_str("string"), py_str("member_count"), py_str("number"), py_str("owner"), py_str("member"), py_str("role_count"), py_str("number"), py_str("channel_count"), py_str("number"), py_str("emoji_count"), py_str("number"), py_str("sticker_count"), py_str("number"), py_str("premium_tier"), py_str("number"), py_str("boost_count"), py_str("number"), py_str("members"), py_str("list"), py_str("roles"), py_str("list"), py_str("channels"), py_str("list"), py_str("categories"), py_str("list"), py_str("text_channels"), py_str("list"), py_str("voice_channels"), py_str("list"), py_str("threads"), py_str("list"), py_str("emojis"), py_str("list"), py_str("stickers"), py_str("list"), py_str("scheduled_events"), py_str("list"), py_str("automod_rules"), py_str("list"), py_str("soundboard_sounds"), py_str("list"), py_str("stage_instances"), py_str("list"), py_str("forums"), py_str("list"), py_str("stage_channels"), py_str("list"), py_str("afk_channel"), py_str("channel"), py_str("afk_timeout"), py_str("number"), py_str("system_channel"), py_str("channel"), py_str("rules_channel"), py_str("channel"), py_str("public_updates_channel"), py_str("channel"), py_str("verification_level"), py_str("string"), py_str("default_notifications"), py_str("string"), py_str("explicit_content_filter"), py_str("string"), py_str("preferred_locale"), py_str("string"), py_str("premium_progress_bar_enabled"), py_str("boolean"), py_str("features"), py_str("list")]), py_str("role"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("mention"), py_str("string"), py_str("color"), py_str("string"), py_str("position"), py_str("number"), py_str("managed"), py_str("boolean"), py_str("hoist"), py_str("boolean"), py_str("mentionable"), py_str("boolean"), py_str("created_at"), py_str("string"), py_str("member_count"), py_str("number"), py_str("members"), py_str("list"), py_str("permissions"), py_str("list"), py_str("icon_url"), py_str("string"), py_str("unicode_emoji"), py_str("string"), py_str("is_default"), py_str("boolean"), py_str("guild"), py_str("guild")]), py_str("reaction"), py_dict_of(vec![py_str("emoji"), py_str("string"), py_str("emoji_id"), py_str("string"), py_str("emoji_name"), py_str("string"), py_str("animated"), py_str("boolean"), py_str("custom"), py_str("boolean"), py_str("me"), py_str("boolean"), py_str("count"), py_str("number"), py_str("message"), py_str("message"), py_str("member"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild")]), py_str("voice_state"), py_dict_of(vec![py_str("channel"), py_str("channel"), py_str("self_mute"), py_str("boolean"), py_str("self_deaf"), py_str("boolean"), py_str("mute"), py_str("boolean"), py_str("deaf"), py_str("boolean"), py_str("streaming"), py_str("boolean"), py_str("video"), py_str("boolean"), py_str("suppress"), py_str("boolean"), py_str("requested_to_speak_at"), py_str("string")]), py_str("mentionable"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("mention"), py_str("string"), py_str("kind"), py_str("string")]), py_str("attachment"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("filename"), py_str("string"), py_str("size"), py_str("number"), py_str("content_type"), py_str("string"), py_str("url"), py_str("string"), py_str("width"), py_str("number"), py_str("height"), py_str("number"), py_str("description"), py_str("string"), py_str("proxy_url"), py_str("string"), py_str("extension"), py_str("string"), py_str("spoiler"), py_str("boolean"), py_str("ephemeral"), py_str("boolean"), py_str("duration_seconds"), py_str("number"), py_str("is_image"), py_str("boolean"), py_str("is_video"), py_str("boolean"), py_str("is_audio"), py_str("boolean"), py_str("is_gif"), py_str("boolean")]), py_str("file"), py_dict_of(vec![py_str("path"), py_str("string"), py_str("filename"), py_str("string"), py_str("size"), py_str("number"), py_str("content_type"), py_str("string"), py_str("extension"), py_str("string"), py_str("spoiler"), py_str("boolean"), py_str("description"), py_str("string"), py_str("width"), py_str("number"), py_str("height"), py_str("number"), py_str("is_image"), py_str("boolean"), py_str("is_video"), py_str("boolean"), py_str("is_audio"), py_str("boolean"), py_str("is_gif"), py_str("boolean")]), py_str("recording"), py_dict_of(vec![py_str("path"), py_str("string"), py_str("filename"), py_str("string"), py_str("size"), py_str("number"), py_str("duration_seconds"), py_str("number"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("member_count"), py_str("number"), py_str("transcribed"), py_str("boolean"), py_str("deleted"), py_str("boolean")]), py_str("transcript"), py_dict_of(vec![py_str("text"), py_str("string"), py_str("language"), py_str("string"), py_str("duration_seconds"), py_str("number"), py_str("member"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("recording"), py_str("recording")]), py_str("interaction"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild")]), py_str("bot"), py_dict_of(vec![py_str("name"), py_str("string"), py_str("id"), py_str("string"), py_str("mention"), py_str("string"), py_str("avatar_url"), py_str("string"), py_str("status"), py_str("string"), py_str("activity"), py_str("string"), py_str("shard_count"), py_str("number"), py_str("shard_ids"), py_str("list"), py_str("timezone"), py_str("string"), py_str("ping"), py_str("number"), py_str("uptime"), py_str("number")]), py_str("component"), py_dict_of(vec![py_str("id"), py_str("string")]), py_str("voice"), py_dict_of(vec![py_str("connected"), py_str("boolean"), py_str("playing"), py_str("boolean"), py_str("paused"), py_str("boolean"), py_str("channel"), py_str("channel"), py_str("queue_count"), py_str("number"), py_str("current"), py_str("string"), py_str("recording"), py_str("boolean"), py_str("transcribing"), py_str("boolean"), py_str("listening"), py_str("boolean")]), py_str("track"), py_dict_of(vec![py_str("title"), py_str("string"), py_str("kind"), py_str("string")]), py_str("invite"), py_dict_of(vec![py_str("code"), py_str("string"), py_str("url"), py_str("string"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("inviter"), py_str("member"), py_str("uses"), py_str("number"), py_str("max_uses"), py_str("number"), py_str("max_age"), py_str("number"), py_str("temporary"), py_str("boolean"), py_str("created_at"), py_str("string"), py_str("expires_at"), py_str("string")]), py_str("emoji"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("mention"), py_str("string"), py_str("url"), py_str("string"), py_str("animated"), py_str("boolean"), py_str("available"), py_str("boolean"), py_str("managed"), py_str("boolean"), py_str("require_colons"), py_str("boolean"), py_str("created_at"), py_str("string"), py_str("guild"), py_str("guild"), py_str("roles"), py_str("list")]), py_str("sticker"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("description"), py_str("string"), py_str("format"), py_str("string"), py_str("url"), py_str("string"), py_str("available"), py_str("boolean"), py_str("tags"), py_str("string"), py_str("emoji"), py_str("string"), py_str("guild"), py_str("guild")]), py_str("presence"), py_dict_of(vec![py_str("status"), py_str("string"), py_str("activity"), py_str("string"), py_str("activities"), py_str("list"), py_str("member"), py_str("member"), py_str("guild"), py_str("guild"), py_str("mobile_status"), py_str("string"), py_str("desktop_status"), py_str("string"), py_str("web_status"), py_str("string")]), py_str("scheduled_event"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("description"), py_str("string"), py_str("location"), py_str("string"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("creator"), py_str("member"), py_str("start_at"), py_str("string"), py_str("end_at"), py_str("string"), py_str("status"), py_str("string"), py_str("entity_type"), py_str("string"), py_str("user_count"), py_str("number"), py_str("cover_url"), py_str("string"), py_str("url"), py_str("string"), py_str("created_at"), py_str("string"), py_str("privacy_level"), py_str("string")]), py_str("automod_rule"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("guild"), py_str("guild"), py_str("enabled"), py_str("boolean"), py_str("event_type"), py_str("string"), py_str("trigger_type"), py_str("string"), py_str("actions"), py_str("list"), py_str("exempt_role_ids"), py_str("list"), py_str("exempt_channel_ids"), py_str("list"), py_str("keywords"), py_str("list"), py_str("regex_patterns"), py_str("list"), py_str("presets"), py_str("list"), py_str("allow_list"), py_str("list"), py_str("mention_limit"), py_str("number"), py_str("mention_raid_protection"), py_str("boolean"), py_str("creator"), py_str("member")]), py_str("automod_execution"), py_dict_of(vec![py_str("rule_id"), py_str("string"), py_str("rule_name"), py_str("string"), py_str("action_type"), py_str("string"), py_str("member"), py_str("member"), py_str("user"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("message_id"), py_str("string"), py_str("content"), py_str("string"), py_str("matched_keyword"), py_str("string"), py_str("matched_content"), py_str("string"), py_str("alert_message_id"), py_str("string")]), py_str("audit_log_entry"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("action"), py_str("string"), py_str("category"), py_str("string"), py_str("user"), py_str("member"), py_str("member"), py_str("member"), py_str("target_id"), py_str("string"), py_str("target_type"), py_str("string"), py_str("reason"), py_str("string"), py_str("created_at"), py_str("string"), py_str("guild"), py_str("guild")]), py_str("webhook"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("avatar_url"), py_str("string"), py_str("created_at"), py_str("string"), py_str("type"), py_str("string")]), py_str("forum_tag"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("emoji"), py_str("string"), py_str("moderated"), py_str("boolean"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild")]), py_str("stage_instance"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("topic"), py_str("string"), py_str("privacy_level"), py_str("string"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("scheduled_event"), py_str("scheduled_event")]), py_str("soundboard_sound"), py_dict_of(vec![py_str("id"), py_str("string"), py_str("name"), py_str("string"), py_str("volume"), py_str("number"), py_str("emoji"), py_str("string"), py_str("url"), py_str("string"), py_str("available"), py_str("boolean"), py_str("created_at"), py_str("string"), py_str("guild"), py_str("guild"), py_str("creator"), py_str("member")])]));
	G_CHECKER_CONTEXTS.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str("ready"), py_dict_of(vec![py_str("bot"), py_str("bot")]), py_str("message"), py_dict_of(vec![py_str("message"), py_str("message"), py_str("author"), py_str("member"), py_str("member"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("command"), py_dict_of(vec![py_str("interaction"), py_str("interaction"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("prefix_command"), py_dict_of(vec![py_str("message"), py_str("message"), py_str("author"), py_str("member"), py_str("member"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("button"), py_dict_of(vec![py_str("interaction"), py_str("interaction"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot"), py_str("message"), py_str("message"), py_str("component"), py_str("component")]), py_str("select"), py_dict_of(vec![py_str("interaction"), py_str("interaction"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot"), py_str("message"), py_str("message"), py_str("component"), py_str("component"), py_str("selected"), py_str("string"), py_str("selected_count"), py_str("number"), py_str("selected_items"), py_str("list"), py_str("selected_ids"), py_str("list")]), py_str("modal"), py_dict_of(vec![py_str("interaction"), py_str("interaction"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("member_join"), py_dict_of(vec![py_str("member"), py_str("member"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("member_leave"), py_dict_of(vec![py_str("member"), py_str("member"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("member_update"), py_dict_of(vec![py_str("member"), py_str("member"), py_str("before"), py_str("member"), py_str("after"), py_str("member"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("message_edit"), py_dict_of(vec![py_str("message"), py_str("message"), py_str("before"), py_str("message"), py_str("after"), py_str("message"), py_str("author"), py_str("member"), py_str("member"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("message_delete"), py_dict_of(vec![py_str("message"), py_str("message"), py_str("author"), py_str("member"), py_str("member"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("reaction_add"), py_dict_of(vec![py_str("reaction"), py_str("reaction"), py_str("message"), py_str("message"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("reaction_remove"), py_dict_of(vec![py_str("reaction"), py_str("reaction"), py_str("message"), py_str("message"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("voice_state"), py_dict_of(vec![py_str("member"), py_str("member"), py_str("before"), py_str("voice_state"), py_str("after"), py_str("voice_state"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("channel_create"), py_dict_of(vec![py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("channel_delete"), py_dict_of(vec![py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("channel_update"), py_dict_of(vec![py_str("channel"), py_str("channel"), py_str("before"), py_str("channel"), py_str("after"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("role_create"), py_dict_of(vec![py_str("role"), py_str("role"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("role_delete"), py_dict_of(vec![py_str("role"), py_str("role"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("role_update"), py_dict_of(vec![py_str("role"), py_str("role"), py_str("before"), py_str("role"), py_str("after"), py_str("role"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("guild_join"), py_dict_of(vec![py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("guild_leave"), py_dict_of(vec![py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("playback_end"), py_dict_of(vec![py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot"), py_str("track"), py_str("track")]), py_str("message_bulk_delete"), py_dict_of(vec![py_str("messages"), py_str("list"), py_str("message_count"), py_str("number"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("thread_create"), py_dict_of(vec![py_str("thread"), py_str("thread"), py_str("channel"), py_str("thread"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("thread_delete"), py_dict_of(vec![py_str("thread"), py_str("thread"), py_str("channel"), py_str("thread"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("thread_update"), py_dict_of(vec![py_str("thread"), py_str("thread"), py_str("channel"), py_str("thread"), py_str("before"), py_str("thread"), py_str("after"), py_str("thread"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("thread_member_join"), py_dict_of(vec![py_str("thread"), py_str("thread"), py_str("channel"), py_str("thread"), py_str("member"), py_str("member"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("thread_member_leave"), py_dict_of(vec![py_str("thread"), py_str("thread"), py_str("channel"), py_str("thread"), py_str("member"), py_str("member"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("invite_create"), py_dict_of(vec![py_str("invite"), py_str("invite"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("invite_delete"), py_dict_of(vec![py_str("invite"), py_str("invite"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("emoji_update"), py_dict_of(vec![py_str("guild"), py_str("guild"), py_str("before"), py_str("list"), py_str("after"), py_str("list"), py_str("emojis"), py_str("list"), py_str("bot"), py_str("bot")]), py_str("sticker_update"), py_dict_of(vec![py_str("guild"), py_str("guild"), py_str("before"), py_str("list"), py_str("after"), py_str("list"), py_str("stickers"), py_str("list"), py_str("bot"), py_str("bot")]), py_str("presence_update"), py_dict_of(vec![py_str("member"), py_str("member"), py_str("before"), py_str("presence"), py_str("after"), py_str("presence"), py_str("presence"), py_str("presence"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("typing_start"), py_dict_of(vec![py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot"), py_str("started_at"), py_str("string")]), py_str("webhook_update"), py_dict_of(vec![py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("scheduled_event_create"), py_dict_of(vec![py_str("event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("scheduled_event_update"), py_dict_of(vec![py_str("event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("before"), py_str("scheduled_event"), py_str("after"), py_str("scheduled_event"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("scheduled_event_delete"), py_dict_of(vec![py_str("event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("scheduled_event_start"), py_dict_of(vec![py_str("event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("scheduled_event_end"), py_dict_of(vec![py_str("event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("scheduled_event"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("automod_rule_create"), py_dict_of(vec![py_str("rule"), py_str("automod_rule"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("automod_rule_update"), py_dict_of(vec![py_str("rule"), py_str("automod_rule"), py_str("before"), py_str("automod_rule"), py_str("after"), py_str("automod_rule"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("automod_rule_delete"), py_dict_of(vec![py_str("rule"), py_str("automod_rule"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("automod_execution"), py_dict_of(vec![py_str("execution"), py_str("automod_execution"), py_str("rule"), py_str("automod_rule"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("audit_log_create"), py_dict_of(vec![py_str("entry"), py_str("audit_log_entry"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("transcription"), py_dict_of(vec![py_str("transcript"), py_str("transcript"), py_str("member"), py_str("member"), py_str("author"), py_str("member"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("recording_end"), py_dict_of(vec![py_str("recording"), py_str("recording"), py_str("channel"), py_str("channel"), py_str("guild"), py_str("guild"), py_str("bot"), py_str("bot")]), py_str("disconnect"), py_dict_of(vec![py_str("bot"), py_str("bot"), py_str("disconnect_count"), py_str("number")]), py_str("reconnect"), py_dict_of(vec![py_str("bot"), py_str("bot"), py_str("reconnect_count"), py_str("number")])]));
	for tmp1 in py_iter(&py_values(G_CHECKER_CONTEXTS.with(|c| c.borrow().clone()))) {
		G_CHECKER__CONTEXT.with(|c| *c.borrow_mut() = tmp1);
		if py_truthy(&py_bool(py_in(py_str("guild"), G_CHECKER__CONTEXT.with(|c| c.borrow().clone())))) {
			let _ = py_set_index(G_CHECKER__CONTEXT.with(|c| c.borrow().clone()), py_str("voice"), py_str("voice"));
		}
	}
	G_CHECKER_PERMISSIONS.with(|c| *c.borrow_mut() = G_COMMANDS_PERMISSION_NAMES.with(|c| c.borrow().clone()));
	G_CHECKER_ACTION_PERMISSIONS.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str("kick"), py_str("kick_members"), py_str("ban"), py_str("ban_members"), py_str("unban"), py_str("ban_members"), py_str("timeout"), py_str("moderate_members"), py_str("remove_timeout"), py_str("moderate_members"), py_str("add_role"), py_str("manage_roles"), py_str("remove_role"), py_str("manage_roles"), py_str("delete_role"), py_str("manage_roles"), py_str("create_role"), py_str("manage_roles"), py_str("edit_role"), py_str("manage_roles"), py_str("delete_channel"), py_str("manage_channels"), py_str("create_channel"), py_str("manage_channels"), py_str("rename_channel"), py_str("manage_channels"), py_str("set_topic"), py_str("manage_channels"), py_str("edit_channel"), py_str("manage_channels"), py_str("set_channel_overwrite"), py_str("manage_roles"), py_str("clear_channel_overwrite"), py_str("manage_roles"), py_str("set_nickname"), py_str("manage_nicknames"), py_str("create_invite"), py_str("create_instant_invite"), py_str("delete_invite"), py_str("manage_guild"), py_str("list_invites"), py_str("manage_guild"), py_str("create_webhook"), py_str("manage_webhooks"), py_str("delete_webhook"), py_str("manage_webhooks"), py_str("edit_webhook"), py_str("manage_webhooks"), py_str("list_webhooks"), py_str("manage_webhooks"), py_str("pin"), py_str("manage_messages"), py_str("unpin"), py_str("manage_messages"), py_str("delete_message"), py_str("manage_messages"), py_str("purge_messages"), py_str("manage_messages"), py_str("end_poll"), py_str("manage_messages"), py_str("clear_reactions"), py_str("manage_messages"), py_str("join_thread"), py_str("send_messages_in_threads"), py_str("leave_thread"), py_str("send_messages_in_threads"), py_str("add_thread_member"), py_str("manage_threads"), py_str("remove_thread_member"), py_str("manage_threads"), py_str("archive_thread"), py_str("manage_threads"), py_str("unarchive_thread"), py_str("manage_threads"), py_str("lock_thread"), py_str("manage_threads"), py_str("unlock_thread"), py_str("manage_threads"), py_str("edit_thread"), py_str("manage_threads"), py_str("delete_thread"), py_str("manage_threads"), py_str("add_thread_tags"), py_str("manage_threads"), py_str("remove_thread_tags"), py_str("manage_threads"), py_str("set_thread_tags"), py_str("manage_threads"), py_str("create_thread"), py_str("create_public_threads"), py_str("create_private_thread"), py_str("create_private_threads"), py_str("create_forum_post"), py_str("create_public_threads"), py_str("create_forum_tag"), py_str("manage_channels"), py_str("edit_forum_tag"), py_str("manage_channels"), py_str("delete_forum_tag"), py_str("manage_channels"), py_str("crosspost"), py_str("manage_messages"), py_str("start_stage"), py_str("manage_channels"), py_str("edit_stage"), py_str("manage_channels"), py_str("end_stage"), py_str("manage_channels"), py_str("invite_speaker"), py_str("mute_members"), py_str("move_to_audience"), py_str("mute_members"), py_str("create_scheduled_event"), py_str("manage_events"), py_str("edit_scheduled_event"), py_str("manage_events"), py_str("delete_scheduled_event"), py_str("manage_events"), py_str("start_scheduled_event"), py_str("manage_events"), py_str("end_scheduled_event"), py_str("manage_events"), py_str("cancel_scheduled_event"), py_str("manage_events"), py_str("fetch_audit_logs"), py_str("view_audit_log"), py_str("create_automod_rule"), py_str("manage_guild"), py_str("edit_automod_rule"), py_str("manage_guild"), py_str("delete_automod_rule"), py_str("manage_guild"), py_str("list_automod_rules"), py_str("manage_guild"), py_str("edit_guild"), py_str("manage_guild"), py_str("create_emoji"), py_str("create_expressions"), py_str("edit_emoji"), py_str("manage_expressions"), py_str("delete_emoji"), py_str("manage_expressions"), py_str("create_sticker"), py_str("create_expressions"), py_str("edit_sticker"), py_str("manage_expressions"), py_str("delete_sticker"), py_str("manage_expressions"), py_str("create_soundboard_sound"), py_str("create_expressions"), py_str("edit_soundboard_sound"), py_str("manage_expressions"), py_str("delete_soundboard_sound"), py_str("manage_expressions"), py_str("play_soundboard_sound"), py_str("use_soundboard"), py_str("mute_member"), py_str("mute_members"), py_str("unmute_member"), py_str("mute_members"), py_str("deafen_member"), py_str("deafen_members"), py_str("undeafen_member"), py_str("deafen_members"), py_str("move_member"), py_str("move_members"), py_str("disconnect_member"), py_str("move_members"), py_str("remove_user_reaction"), py_str("manage_messages"), py_str("clear_reaction"), py_str("manage_messages"), py_str("edit_channel_overwrite"), py_str("manage_roles"), py_str("sync_channel_permissions"), py_str("manage_roles"), py_str("lock_channel"), py_str("manage_roles"), py_str("unlock_channel"), py_str("manage_roles"), py_str("send_sticker"), py_str("use_external_stickers"), py_str("start_recording"), py_str("connect"), py_str("stop_recording"), py_str("connect"), py_str("join_voice"), py_str("connect"), py_str("leave_voice"), py_str("connect"), py_str("play"), py_str("speak"), py_str("speak"), py_str("speak")]));
	G_CHECKER_EVENT_INTENTS.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str("member_join"), py_str("guild_members"), py_str("member_leave"), py_str("guild_members"), py_str("member_update"), py_str("guild_members"), py_str("message"), py_str("guild_messages"), py_str("message_edit"), py_str("guild_messages"), py_str("message_delete"), py_str("guild_messages"), py_str("reaction_add"), py_str("guild_reactions"), py_str("reaction_remove"), py_str("guild_reactions"), py_str("voice_state"), py_str("guild_voice_states"), py_str("channel_create"), py_str("guilds"), py_str("channel_delete"), py_str("guilds"), py_str("channel_update"), py_str("guilds"), py_str("role_create"), py_str("guilds"), py_str("role_delete"), py_str("guilds"), py_str("role_update"), py_str("guilds"), py_str("guild_join"), py_str("guilds"), py_str("guild_leave"), py_str("guilds"), py_str("playback_end"), py_str("guild_voice_states"), py_str("message_bulk_delete"), py_str("guild_messages"), py_str("thread_create"), py_str("guilds"), py_str("thread_delete"), py_str("guilds"), py_str("thread_update"), py_str("guilds"), py_str("thread_member_join"), py_str("guild_members"), py_str("thread_member_leave"), py_str("guild_members"), py_str("invite_create"), py_str("guild_invites"), py_str("invite_delete"), py_str("guild_invites"), py_str("emoji_update"), py_str("guild_emojis_and_stickers"), py_str("sticker_update"), py_str("guild_emojis_and_stickers"), py_str("presence_update"), py_str("guild_presences"), py_str("typing_start"), py_str("guild_typing"), py_str("webhook_update"), py_str("guild_webhooks"), py_str("scheduled_event_create"), py_str("guild_scheduled_events"), py_str("scheduled_event_update"), py_str("guild_scheduled_events"), py_str("scheduled_event_delete"), py_str("guild_scheduled_events"), py_str("scheduled_event_start"), py_str("guild_scheduled_events"), py_str("scheduled_event_end"), py_str("guild_scheduled_events"), py_str("automod_rule_create"), py_str("auto_moderation_configuration"), py_str("automod_rule_update"), py_str("auto_moderation_configuration"), py_str("automod_rule_delete"), py_str("auto_moderation_configuration"), py_str("automod_execution"), py_str("auto_moderation_execution"), py_str("audit_log_create"), py_str("guild_moderation"), py_str("transcription"), py_str("guild_voice_states"), py_str("recording_end"), py_str("guild_voice_states")]));
	G_CHECKER_GUILD_CONTEXTS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("schedule"), py_str("member_join"), py_str("member_leave"), py_str("member_update"), py_str("reaction_add"), py_str("reaction_remove"), py_str("voice_state"), py_str("channel_create"), py_str("channel_delete"), py_str("channel_update"), py_str("role_create"), py_str("role_delete"), py_str("role_update"), py_str("guild_join"), py_str("guild_leave"), py_str("playback_end"), py_str("message_bulk_delete"), py_str("thread_create"), py_str("thread_delete"), py_str("thread_update"), py_str("thread_member_join"), py_str("thread_member_leave"), py_str("invite_create"), py_str("invite_delete"), py_str("emoji_update"), py_str("sticker_update"), py_str("presence_update"), py_str("webhook_update"), py_str("scheduled_event_create"), py_str("scheduled_event_update"), py_str("scheduled_event_delete"), py_str("scheduled_event_start"), py_str("scheduled_event_end"), py_str("automod_rule_create"), py_str("automod_rule_update"), py_str("automod_rule_delete"), py_str("automod_execution"), py_str("audit_log_create"), py_str("transcription"), py_str("recording_end")]));
	G_CHECKER_VOICE_ACTIONS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("join_voice"), py_str("leave_voice"), py_str("play"), py_str("speak"), py_str("pause_playback"), py_str("resume_playback"), py_str("stop_playback"), py_str("start_recording"), py_str("stop_recording")]));
	G_CHECKER_AUDIO_EXTENSIONS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str(".mp3"), py_str(".wav"), py_str(".ogg"), py_str(".opus"), py_str(".m4a"), py_str(".flac"), py_str(".webm")]));
	G_CHECKER__COMMAND_NAME.with(|c| *c.borrow_mut() = py_call(py_module_attr("re", "compile"), &[py_str("^[a-z0-9_-]{1,32}$")], &py_kw_dict(vec![])));
	G_CHECKER__TOKEN_LIKE.with(|c| *c.borrow_mut() = py_call(py_module_attr("re", "compile"), &[py_str("(?:[A-Za-z0-9_-]{24,}\\.[A-Za-z0-9_-]{6,}\\.[A-Za-z0-9_-]{27,}|mfa\\.[A-Za-z0-9_-]{20,})")], &py_kw_dict(vec![])));
	G_CHECKER__TYPE_NAMES_JA.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str("string"), py_str("文字列"), py_str("number"), py_str("数値"), py_str("boolean"), py_str("真偽値"), py_str("member"), py_str("メンバー"), py_str("channel"), py_str("チャンネル"), py_str("guild"), py_str("サーバー"), py_str("message"), py_str("メッセージ"), py_str("interaction"), py_str("インタラクション"), py_str("bot"), py_str("Bot"), py_str("component"), py_str("部品"), py_str("role"), py_str("ロール"), py_str("user"), py_str("ユーザー"), py_str("mentionable"), py_str("メンション対象"), py_str("attachment"), py_str("添付ファイル"), py_str("reaction"), py_str("リアクション"), py_str("voice_state"), py_str("VC状態"), py_str("voice"), py_str("音声"), py_str("track"), py_str("再生中の曲"), py_str("poll"), py_str("投票"), py_str("thread"), py_str("スレッド"), py_str("invite"), py_str("招待"), py_str("emoji"), py_str("絵文字"), py_str("sticker"), py_str("ステッカー"), py_str("presence"), py_str("プレゼンス"), py_str("scheduled_event"), py_str("スケジュールイベント"), py_str("automod_rule"), py_str("AutoModルール"), py_str("automod_execution"), py_str("AutoMod実行"), py_str("audit_log_entry"), py_str("監査ログ"), py_str("webhook"), py_str("Webhook"), py_str("forum_tag"), py_str("フォーラムタグ"), py_str("stage_instance"), py_str("ステージ"), py_str("soundboard_sound"), py_str("サウンドボード音声"), py_str("file"), py_str("ファイル"), py_str("recording"), py_str("録音"), py_str("transcript"), py_str("文字起こし"), py_str("none"), py_str("値なし"), py_str("unknown"), py_str("不明"), py_str("list"), py_str("リスト"), py_str("record"), py_str("辞書（レコード）"), py_str("dict"), py_str("辞書"), py_str("datetime"), py_str("日時"), py_str("store_guild"), py_str("サーバーの保存領域"), py_str("store_member"), py_str("メンバーの保存領域"), py_str("store_global"), py_str("全体の保存領域")]));
	G_CHECKER_SELECT_KINDS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("string"), py_str("user"), py_str("role"), py_str("channel"), py_str("mentionable")]));
	G_CHECKER_CHANNEL_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("text"), py_str("voice"), py_str("category"), py_str("news"), py_str("stage_voice"), py_str("forum"), py_str("media"), py_str("public_thread"), py_str("private_thread"), py_str("news_thread")]));
	G_CHECKER_MODAL_FIELD_KINDS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("text"), py_str("select"), py_str("user_select"), py_str("role_select"), py_str("channel_select"), py_str("mentionable_select"), py_str("file_upload")]));
	G_CHECKER_MENTION_KINDS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("users"), py_str("roles"), py_str("everyone"), py_str("replied_user")]));
	G_CHECKER_MODAL_FILE_DEFAULT_MAX_SIZE.with(|c| *c.borrow_mut() = py_int(10000000));
	G_CHECKER_MODAL_FILE_MAX_SIZE.with(|c| *c.borrow_mut() = py_int(25000000));
	G_CHECKER_BUILTIN_NAMES.with(|c| *c.borrow_mut() = py_builtin("frozenset", &[py_set_of(vec![py_str("random_int"), py_str("random_number"), py_str("chance"), py_str("choice"), py_str("random_choice"), py_str("shuffle"), py_str("count"), py_str("append"), py_str("push"), py_str("join"), py_str("first"), py_str("last"), py_str("sum"), py_str("keys"), py_str("store_entries"), py_str("store_sum"), py_str("store_count"), py_str("top_members"), py_str("append_record"), py_str("recent_records"), py_str("count_records"), py_str("find_channel"), py_str("find_role"), py_str("create_role"), py_str("fetch_message"), py_str("fetch_messages"), py_str("search_messages"), py_str("purge_messages"), py_str("create_channel"), py_str("member_store_for"), py_str("guild_store_for"), py_str("find_member"), py_str("search_members"), py_str("list_members"), py_str("fetch_member"), py_str("create_dm"), py_str("open_dm"), py_str("role_members"), py_str("list_roles"), py_str("search_roles"), py_str("list_channels"), py_str("search_channels"), py_str("list_categories"), py_str("create_invite"), py_str("list_invites"), py_str("create_webhook"), py_str("list_webhooks"), py_str("create_thread"), py_str("create_forum_post"), py_str("list_threads"), py_str("find_thread"), py_str("create_forum_tag"), py_str("list_forum_tags"), py_str("start_stage"), py_str("stage_instance"), py_str("create_scheduled_event"), py_str("list_scheduled_events"), py_str("find_scheduled_event"), py_str("fetch_audit_logs"), py_str("create_automod_rule"), py_str("list_automod_rules"), py_str("create_emoji"), py_str("list_emojis"), py_str("find_emoji"), py_str("create_sticker"), py_str("list_stickers"), py_str("find_sticker"), py_str("create_soundboard_sound"), py_str("list_soundboard_sounds"), py_str("find_soundboard_sound"), py_str("local_file"), py_str("spoiler_file"), py_str("download_attachment"), py_str("make_image"), py_str("process_image"), py_str("overlay_image"), py_str("frame_image"), py_str("image_info"), py_str("transcribe_file"), py_str("delete_recording"), py_str("reaction_users"), py_str("list_reaction_users"), py_str("guild_emoji"), py_str("emoji_mention"), py_str("has_permission"), py_str("has_any_permission"), py_str("has_all_permissions"), py_str("member_permissions"), py_str("bot_permissions"), py_str("has_role"), py_str("has_any_role"), py_str("has_all_roles"), py_str("is_owner"), py_str("is_administrator"), py_str("is_bot_owner"), py_str("bot_owner_ids"), py_str("env"), py_str("env_list"), py_str("env_set"), py_str("env_clear"), py_str("env_list_add"), py_str("env_list_remove"), py_str("env_list_reset"), py_str("list_channel_overwrites"), py_str("channel_overwrite"), py_str("first_attachment"), py_str("trim"), py_str("strip"), py_str("lower"), py_str("upper"), py_str("title_case"), py_str("capitalize"), py_str("reverse_text"), py_str("lines"), py_str("words"), py_str("is_blank"), py_str("starts_with"), py_str("ends_with"), py_str("index_of"), py_str("find_text"), py_str("last_index_of"), py_str("remove_prefix"), py_str("remove_suffix"), py_str("matches"), py_str("count_text"), py_str("replace"), py_str("split"), py_str("substring"), py_str("slice_text"), py_str("repeat_text"), py_str("pad_left"), py_str("pad_right"), py_str("truncate_text"), py_str("parse_number"), py_str("to_number"), py_str("to_text"), py_str("to_string"), py_str("format_number"), py_str("values"), py_str("dict_values"), py_str("entries"), py_str("dict_entries"), py_str("dict_get"), py_str("get_value"), py_str("dict_set"), py_str("set_value"), py_str("dict_remove"), py_str("remove_key"), py_str("delete_key"), py_str("dict_has"), py_str("has_key"), py_str("dict_merge"), py_str("merge_records"), py_str("merge"), py_str("dict_from_entries"), py_str("range"), py_str("enumerate"), py_str("sort_list"), py_str("sorted_list"), py_str("reverse_list"), py_str("reversed_list"), py_str("unique_list"), py_str("unique"), py_str("now"), py_str("now_text"), py_str("today"), py_str("current_time"), py_str("timestamp"), py_str("date_parts"), py_str("parse_datetime"), py_str("format_datetime"), py_str("add_seconds"), py_str("add_minutes"), py_str("add_hours"), py_str("add_days"), py_str("seconds_between"), py_str("minutes_between"), py_str("hours_between"), py_str("days_between"), py_str("is_before"), py_str("is_after"), py_str("weekday"), py_str("weekday_name"), py_str("is_today"), py_str("time_until"), py_str("duration_text"), py_str("http_get"), py_str("http_post"), py_str("http_put"), py_str("http_patch"), py_str("http_delete"), py_str("http_head"), py_str("http_request"), py_str("schedule_reminder"), py_str("cancel_reminder"), py_str("list_reminders"), py_str("reminder_count"), py_str("session_set"), py_str("session_get"), py_str("session_exists"), py_str("session_delete"), py_str("session_keys"), py_str("invite_join"), py_str("invite_leave"), py_str("invite_snapshot"), py_str("invite_stats"), py_str("invite_stats_for"), py_str("tts_speakers"), py_str("run_external"), py_str("replace_dict"), py_str("apply_dictionary"), py_str("round_number"), py_str("floor_number"), py_str("ceil_number"), py_str("percent"), py_str("format_percent"), py_str("clamp_number"), py_str("abs_number"), py_str("min_number"), py_str("max_number")])], &py_kw_dict(vec![])));
}
