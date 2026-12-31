// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/env_config.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること
// 💡 Pythonのローカルは冒頭で全てnil宣言するため、
// 💡 未使用代入等の警告は生成関数ごとに許可している

thread_local! { static G_ENV_CONFIG_BOT_OWNER_NOTICE: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG_BOT_PERMISSION_NOTICE: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG_ENV_OVERRIDE_ITEM_LIMIT: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG_ENV_OVERRIDE_LIST_LIMIT: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG_ENV_OVERRIDE_VALUE_LIMIT: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG__ENV_NAME: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG__SECRET_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG__SECRET_PARTS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG__USER_ID: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_valid_env_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_name: PyValue = py_pos(pos, kw, 0, "name", py_missing());
	return py_bool(py_truthy(&py_call(py_get_attr(G_ENV_CONFIG__ENV_NAME.with(|c| c.borrow().clone()), "match"), &[v_name.clone()], &py_nil())));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_is_secret_env_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_name: PyValue = py_pos(pos, kw, 0, "name", py_missing());
	let mut v_parts: PyValue = py_nil();
	if py_truthy(&py_bool(py_in(py_upper(v_name.clone()), G_ENV_CONFIG__SECRET_NAMES.with(|c| c.borrow().clone())))) {
		return py_bool(true);
	}
	v_parts = py_builtin("set", &[py_split(py_upper(v_name.clone()), py_str_lit("_"), py_nil(), "split")], &py_nil());
	return py_bool(py_truthy(&py_bin_op(7, v_parts.clone(), G_ENV_CONFIG__SECRET_PARTS.with(|c| c.borrow().clone()))));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_env_name_problem(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_name: PyValue = py_pos(pos, kw, 0, "name", py_missing());
	if py_truthy(&py_unary_op(0, fn_env_config_valid_env_name(py_nil(), &[v_name.clone()], &py_nil()))) {
		return {
let mut tmp1 = String::new();
tmp1.push_str("環境変数名 ");
py_push_str_of(&mut tmp1, &v_name.clone());
tmp1.push_str(" の形が正しくありません。大文字の英字・数字・_ で書いてください（例: \"ALLOWED_GUILD_IDS\"）。");
py_string(tmp1)
};
	}
	if py_truthy(&fn_env_config_is_secret_env_name(py_nil(), &[v_name.clone()], &py_nil())) {
		return {
let mut tmp2 = String::new();
tmp2.push_str("環境変数 ");
py_push_str_of(&mut tmp2, &v_name.clone());
tmp2.push_str(" は秘密情報らしい名前のため読めません。トークンや鍵は env では読めません。");
py_string(tmp2)
};
	}
	return py_nil();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_allowed_env_names(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_bot: PyValue = py_nil();
	v_bot = py_get_attr(v_program.clone(), "bot");
	if py_truthy(&py_bool(py_is(v_bot.clone(), py_nil()))) {
		return py_builtin("set", &[], &py_nil());
	}
	return py_builtin("set", &[py_get_attr(v_bot.clone(), "env_allow")], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_env_value(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_name: PyValue = py_pos(pos, kw, 1, "name", py_missing());
	let mut v_environ: PyValue = py_pos(pos, kw, 2, "environ", py_missing());
	let mut v_value: PyValue = py_nil();
	if py_truthy(&py_bool(!py_in(v_name.clone(), fn_env_config_allowed_env_names(py_nil(), &[v_program.clone()], &py_nil())))) {
		return py_nil();
	}
	if py_truthy(&fn_env_config_is_secret_env_name(py_nil(), &[v_name.clone()], &py_nil())) {
		return py_nil();
	}
	v_value = py_dict_get(v_environ.clone(), v_name.clone(), py_nil());
	return { if py_truthy(&py_bool(py_is(v_value.clone(), py_nil()))) { py_nil() } else { py_to_str_value(v_value.clone()) } };
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_parse_env_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_value: PyValue = py_pos(pos, kw, 0, "value", py_missing());
	return {
let tmp2 = py_call(py_module_attr_lit("re", "split"), &[py_str_lit("[,\\s]+"), py_strip(v_value.clone(), py_nil(), 0)], &py_nil());
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_part = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_part.set(tmp3);
	if !py_truthy(&v_part.get()) { continue; }
	tmp1_out.push(v_part.get());
}
py_list_of(tmp1_out)
};
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_owner_configured(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_bot: PyValue = py_nil();
	v_bot = py_get_attr(v_program.clone(), "bot");
	return py_bool(py_truthy(&{ let tmp1 = v_bot.clone(); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_get_attr(v_bot.clone(), "owner_ids"); if py_truthy(&tmp2) { tmp2 } else { py_get_attr(v_bot.clone(), "owner_env") } } } }));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_resolve_owner_ids(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_environ: PyValue = py_pos(pos, kw, 1, "environ", py_missing());
	let mut v_bot: PyValue = py_nil();
	let mut v_found: PyValue = py_nil();
	let mut v_part: PyValue = py_nil();
	let mut v_raw: PyValue = py_nil();
	v_bot = py_get_attr(v_program.clone(), "bot");
	if py_truthy(&py_bool(py_is(v_bot.clone(), py_nil()))) {
		return py_builtin("set", &[], &py_nil());
	}
	v_found = {
let tmp2 = py_get_attr(v_bot.clone(), "owner_ids");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_owner_id = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_owner_id.set(tmp3);
	if !py_truthy(&py_call(py_get_attr(G_ENV_CONFIG__USER_ID.with(|c| c.borrow().clone()), "match"), &[v_owner_id.get()], &py_nil())) { continue; }
	tmp1_out.push(v_owner_id.get());
}
py_set_of(tmp1_out)
};
	if py_truthy(&{ let tmp1 = py_get_attr(v_bot.clone(), "owner_env"); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, fn_env_config_is_secret_env_name(py_nil(), &[py_get_attr(v_bot.clone(), "owner_env")], &py_nil())) } }) {
		v_raw = py_dict_get(v_environ.clone(), py_get_attr(v_bot.clone(), "owner_env"), py_str_lit(""));
		for tmp2 in py_iter_of(&fn_env_config_parse_env_list(py_nil(), &[py_to_str_value(v_raw.clone())], &py_nil())) {
			v_part = tmp2;
			if py_truthy(&py_call(py_get_attr(G_ENV_CONFIG__USER_ID.with(|c| c.borrow().clone()), "match"), &[v_part.clone()], &py_nil())) {
				let _ = py_add(v_found.clone(), v_part.clone());
			}
		}
	}
	return v_found.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_is_bot_owner_id(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_user_id: PyValue = py_pos(pos, kw, 1, "user_id", py_missing());
	let mut v_environ: PyValue = py_pos(pos, kw, 2, "environ", py_missing());
	let mut v_text: PyValue = py_nil();
	v_text = py_to_str_value({ let tmp1 = v_user_id.clone(); if py_truthy(&tmp1) { tmp1 } else { py_str_lit("") } });
	if py_truthy(&py_unary_op(0, v_text.clone())) {
		return py_bool(false);
	}
	return py_bool(py_in(v_text.clone(), fn_env_config_resolve_owner_ids(py_nil(), &[v_program.clone(), v_environ.clone()], &py_nil())));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_override_env_names(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_bot: PyValue = py_nil();
	v_bot = py_get_attr(v_program.clone(), "bot");
	if py_truthy(&py_bool(py_is(v_bot.clone(), py_nil()))) {
		return py_builtin("set", &[], &py_nil());
	}
	return py_builtin("set", &[py_get_attr(v_bot.clone(), "env_override")], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_empty_env_override(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	return py_dict_of(vec![py_str_lit("has_set"), py_bool(false), py_str_lit("set"), py_str_lit(""), py_str_lit("add"), py_list_of(vec![]), py_str_lit("remove"), py_list_of(vec![])]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_normalize_env_override(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_raw: PyValue = py_pos(pos, kw, 0, "raw", py_missing());
	let mut v_add: PyValue = py_nil();
	let mut v_has_set: PyValue = py_nil();
	let mut v_items: PyValue = py_nil();
	let mut v_remove: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	if py_truthy(&py_bool(py_is(v_raw.clone(), py_nil()))) {
		return fn_env_config_empty_env_override(py_nil(), &[], &py_nil());
	}
	if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_raw.clone(), &["dict"])))) {
		return py_nil();
	}
	v_has_set = py_dict_get(v_raw.clone(), py_str_lit("has_set"), py_bool(false));
	v_value = py_dict_get(v_raw.clone(), py_str_lit("set"), py_str_lit(""));
	v_add = py_dict_get_or(v_raw.clone(), py_str_lit("add"), || py_list_of(vec![]));
	v_remove = py_dict_get_or(v_raw.clone(), py_str_lit("remove"), || py_list_of(vec![]));
	if py_truthy(&{ let tmp1 = py_unary_op(0, py_bool(py_is_instance_named(v_has_set.clone(), &["bool"]))); if py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["str"]))) } }) {
		return py_nil();
	}
	if py_truthy(&py_bool(py_compare(py_len(v_value.clone()), G_ENV_CONFIG_ENV_OVERRIDE_VALUE_LIMIT.with(|c| c.borrow().clone())) > 0)) {
		return py_nil();
	}
	for tmp2 in py_iter_of(&py_tuple_of(vec![v_add.clone(), v_remove.clone()])) {
		v_items = tmp2;
		if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_items.clone(), &["list"])))) {
			return py_nil();
		}
		if py_truthy(&py_bool(py_compare(py_len(v_items.clone()), G_ENV_CONFIG_ENV_OVERRIDE_LIST_LIMIT.with(|c| c.borrow().clone())) > 0)) {
			return py_nil();
		}
		if py_truthy(&py_builtin("any", &[{
let tmp2 = v_items.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_item = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_item.set(tmp3);
	tmp1_out.push({ let tmp4 = py_unary_op(0, py_bool(py_is_instance_named(v_item.get(), &["str"]))); if py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_unary_op(0, v_item.get()); if py_truthy(&tmp5) { tmp5 } else { py_bool(py_compare(py_len(v_item.get()), G_ENV_CONFIG_ENV_OVERRIDE_ITEM_LIMIT.with(|c| c.borrow().clone())) > 0) } } } });
}
py_list_of(tmp1_out)
}], &py_nil())) {
			return py_nil();
		}
	}
	v_add = py_builtin("list", &[py_call(py_get_attr(py_type_value("dict"), "fromkeys"), &[v_add.clone()], &py_nil())], &py_nil());
	v_remove = {
let tmp2 = py_call(py_get_attr(py_type_value("dict"), "fromkeys"), &[v_remove.clone()], &py_nil());
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_item = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_item.set(tmp3);
	if !py_truthy(&py_bool(!py_in(v_item.get(), v_add.clone()))) { continue; }
	tmp1_out.push(v_item.get());
}
py_list_of(tmp1_out)
};
	return py_dict_of(vec![py_str_lit("has_set"), v_has_set.clone(), py_str_lit("set"), v_value.clone(), py_str_lit("add"), v_add.clone(), py_str_lit("remove"), v_remove.clone()]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_effective_env_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_base: PyValue = py_pos(pos, kw, 0, "base", py_missing());
	let mut v_state: PyValue = py_pos(pos, kw, 1, "state", py_missing());
	let mut v_item: PyValue = py_nil();
	let mut v_removed: PyValue = py_nil();
	let mut v_result: PyValue = py_nil();
	v_removed = py_builtin("set", &[py_dict_get_or(v_state.clone(), py_str_lit("remove"), || py_list_of(vec![]))], &py_nil());
	v_result = {
let tmp2 = py_call(py_get_attr(py_type_value("dict"), "fromkeys"), &[v_base.clone()], &py_nil());
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_item = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_item.set(tmp3);
	if !py_truthy(&py_bool(!py_in(v_item.get(), v_removed.clone()))) { continue; }
	tmp1_out.push(v_item.get());
}
py_list_of(tmp1_out)
};
	for tmp1 in py_iter_of(&py_dict_get_or(v_state.clone(), py_str_lit("add"), || py_list_of(vec![]))) {
		v_item = tmp1;
		if py_truthy(&py_bool(!py_in(v_item.clone(), v_result.clone()))) {
			let _ = py_append(v_result.clone(), v_item.clone());
		}
	}
	return v_result.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn py_init_env_config() {
	G_ENV_CONFIG__ENV_NAME.with(|c| *c.borrow_mut() = py_call(py_module_attr_lit("re", "compile"), &[py_str_lit("^[A-Z_][A-Z0-9_]*$")], &py_nil()));
	G_ENV_CONFIG__USER_ID.with(|c| *c.borrow_mut() = py_call(py_module_attr_lit("re", "compile"), &[py_str_lit("^[0-9]{17,20}$")], &py_nil()));
	G_ENV_CONFIG__SECRET_PARTS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("TOKEN"), py_str_lit("SECRET"), py_str_lit("PASSWORD"), py_str_lit("PASSWD"), py_str_lit("PRIVATE"), py_str_lit("CREDENTIAL"), py_str_lit("CREDENTIALS"), py_str_lit("KEY"), py_str_lit("AUTH"), py_str_lit("SESSION"), py_str_lit("COOKIE"), py_str_lit("BEARER"), py_str_lit("DSN"), py_str_lit("OAUTH"), py_str_lit("JWT")]));
	G_ENV_CONFIG__SECRET_NAMES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("DATABASE_URL"), py_str_lit("REDIS_URL"), py_str_lit("AMQP_URL"), py_str_lit("MONGODB_URI"), py_str_lit("MONGO_URL"), py_str_lit("MYSQL_URL"), py_str_lit("POSTGRES_URL"), py_str_lit("POSTGRESQL_URL")]));
	G_ENV_CONFIG_BOT_OWNER_NOTICE.with(|c| *c.borrow_mut() = py_str_lit("この操作はBotのオーナーだけが使えます。"));
	G_ENV_CONFIG_BOT_PERMISSION_NOTICE.with(|c| *c.borrow_mut() = py_str_lit("Botに必要な権限がありません。Botの権限とロール順位を確認してください。"));
	G_ENV_CONFIG_ENV_OVERRIDE_VALUE_LIMIT.with(|c| *c.borrow_mut() = py_int(4000));
	G_ENV_CONFIG_ENV_OVERRIDE_ITEM_LIMIT.with(|c| *c.borrow_mut() = py_int(200));
	G_ENV_CONFIG_ENV_OVERRIDE_LIST_LIMIT.with(|c| *c.borrow_mut() = py_int(1000));
}
