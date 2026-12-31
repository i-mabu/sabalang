// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/env_config.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること

thread_local! { static G_ENV_CONFIG_BOT_OWNER_NOTICE: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG_BOT_PERMISSION_NOTICE: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG_ENV_OVERRIDE_ITEM_LIMIT: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG_ENV_OVERRIDE_LIST_LIMIT: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG_ENV_OVERRIDE_VALUE_LIMIT: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG__ENV_NAME: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG__SECRET_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG__SECRET_PARTS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_ENV_CONFIG__USER_ID: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_valid_env_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	return py_bool(py_truthy(&py_call(py_get_attr(G_ENV_CONFIG__ENV_NAME.with(|c| c.borrow().clone()), "match"), &[v_name.get()], &py_kw_dict(vec![]))));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_is_secret_env_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_parts = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_in(py_upper(v_name.get()), G_ENV_CONFIG__SECRET_NAMES.with(|c| c.borrow().clone())))) {
		return py_bool(true);
	}
	v_parts.set(py_builtin("set", &[py_split(py_upper(v_name.get()), py_str("_"), py_nil(), "split")], &py_kw_dict(vec![])));
	return py_bool(py_truthy(&py_bin_op("&", v_parts.get(), G_ENV_CONFIG__SECRET_PARTS.with(|c| c.borrow().clone()))));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_env_name_problem(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	if py_truthy(&py_unary_op("not", fn_env_config_valid_env_name(py_nil(), &[v_name.get()], &py_kw_dict(vec![])))) {
		return py_string(["環境変数名 ".to_string(), py_str_of(v_name.get()), " の形が正しくありません。大文字の英字・数字・_ で書いてください（例: \"ALLOWED_GUILD_IDS\"）。".to_string()].concat());
	}
	if py_truthy(&fn_env_config_is_secret_env_name(py_nil(), &[v_name.get()], &py_kw_dict(vec![]))) {
		return py_string(["環境変数 ".to_string(), py_str_of(v_name.get()), " は秘密情報らしい名前のため読めません。トークンや鍵は env では読めません。".to_string()].concat());
	}
	return py_nil();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_allowed_env_names(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_bot = PyCell::new(py_nil());
	v_bot.set(py_get_attr(v_program.get(), "bot"));
	if py_truthy(&py_bool(py_is(v_bot.get(), py_nil()))) {
		return py_builtin("set", &[], &py_kw_dict(vec![]));
	}
	return py_builtin("set", &[py_get_attr(v_bot.get(), "env_allow")], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_env_value(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_name = PyCell::new(py_pos(pos, kw, 1, "name", py_missing()));
	let v_environ = PyCell::new(py_pos(pos, kw, 2, "environ", py_missing()));
	let v_value = PyCell::new(py_nil());
	if py_truthy(&py_bool(!py_in(v_name.get(), fn_env_config_allowed_env_names(py_nil(), &[v_program.get()], &py_kw_dict(vec![]))))) {
		return py_nil();
	}
	if py_truthy(&fn_env_config_is_secret_env_name(py_nil(), &[v_name.get()], &py_kw_dict(vec![]))) {
		return py_nil();
	}
	v_value.set(py_dict_get(v_environ.get(), v_name.get(), py_nil()));
	return { if py_truthy(&py_bool(py_is(v_value.get(), py_nil()))) { py_nil() } else { py_string(py_str_of(v_value.get())) } };
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_parse_env_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_value = PyCell::new(py_pos(pos, kw, 0, "value", py_missing()));
	return {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_part = PyCell::new(py_nil());
for tmp2 in py_iter(&py_call(py_module_attr("re", "split"), &[py_str("[,\\s]+"), py_strip(v_value.get(), py_nil(), 0)], &py_kw_dict(vec![]))) {
	v_part.set(tmp2);
	if !py_truthy(&v_part.get()) { continue; }
	tmp1_out.push(v_part.get());
}
py_list_of(tmp1_out)
};
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_owner_configured(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_bot = PyCell::new(py_nil());
	v_bot.set(py_get_attr(v_program.get(), "bot"));
	return py_bool(py_truthy(&{ let tmp1 = v_bot.get(); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_get_attr(v_bot.get(), "owner_ids"); if py_truthy(&tmp2) { tmp2 } else { py_get_attr(v_bot.get(), "owner_env") } } } }));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_resolve_owner_ids(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_environ = PyCell::new(py_pos(pos, kw, 1, "environ", py_missing()));
	let v_bot = PyCell::new(py_nil());
	let v_found = PyCell::new(py_nil());
	let v_part = PyCell::new(py_nil());
	let v_raw = PyCell::new(py_nil());
	v_bot.set(py_get_attr(v_program.get(), "bot"));
	if py_truthy(&py_bool(py_is(v_bot.get(), py_nil()))) {
		return py_builtin("set", &[], &py_kw_dict(vec![]));
	}
	v_found.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_owner_id = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_bot.get(), "owner_ids")) {
	v_owner_id.set(tmp2);
	if !py_truthy(&py_call(py_get_attr(G_ENV_CONFIG__USER_ID.with(|c| c.borrow().clone()), "match"), &[v_owner_id.get()], &py_kw_dict(vec![]))) { continue; }
	tmp1_out.push(v_owner_id.get());
}
py_set_of(tmp1_out)
});
	if py_truthy(&{ let tmp1 = py_get_attr(v_bot.get(), "owner_env"); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", fn_env_config_is_secret_env_name(py_nil(), &[py_get_attr(v_bot.get(), "owner_env")], &py_kw_dict(vec![]))) } }) {
		v_raw.set(py_dict_get(v_environ.get(), py_get_attr(v_bot.get(), "owner_env"), py_str("")));
		for tmp2 in py_iter(&fn_env_config_parse_env_list(py_nil(), &[py_string(py_str_of(v_raw.get()))], &py_kw_dict(vec![]))) {
			v_part.set(tmp2);
			if py_truthy(&py_call(py_get_attr(G_ENV_CONFIG__USER_ID.with(|c| c.borrow().clone()), "match"), &[v_part.get()], &py_kw_dict(vec![]))) {
				let _ = py_add(v_found.get(), v_part.get());
			}
		}
	}
	return v_found.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_is_bot_owner_id(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_user_id = PyCell::new(py_pos(pos, kw, 1, "user_id", py_missing()));
	let v_environ = PyCell::new(py_pos(pos, kw, 2, "environ", py_missing()));
	let v_text = PyCell::new(py_nil());
	v_text.set(py_string(py_str_of({ let tmp1 = v_user_id.get(); if py_truthy(&tmp1) { tmp1 } else { py_str("") } })));
	if py_truthy(&py_unary_op("not", v_text.get())) {
		return py_bool(false);
	}
	return py_bool(py_in(v_text.get(), fn_env_config_resolve_owner_ids(py_nil(), &[v_program.get(), v_environ.get()], &py_kw_dict(vec![]))));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_override_env_names(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_bot = PyCell::new(py_nil());
	v_bot.set(py_get_attr(v_program.get(), "bot"));
	if py_truthy(&py_bool(py_is(v_bot.get(), py_nil()))) {
		return py_builtin("set", &[], &py_kw_dict(vec![]));
	}
	return py_builtin("set", &[py_get_attr(v_bot.get(), "env_override")], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_empty_env_override(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	return py_dict_of(vec![py_str("has_set"), py_bool(false), py_str("set"), py_str(""), py_str("add"), py_list_of(vec![]), py_str("remove"), py_list_of(vec![])]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_normalize_env_override(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_raw = PyCell::new(py_pos(pos, kw, 0, "raw", py_missing()));
	let v_add = PyCell::new(py_nil());
	let v_has_set = PyCell::new(py_nil());
	let v_items = PyCell::new(py_nil());
	let v_remove = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_is(v_raw.get(), py_nil()))) {
		return fn_env_config_empty_env_override(py_nil(), &[], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_raw.get(), py_type_value("dict"))))) {
		return py_nil();
	}
	v_has_set.set(py_dict_get(v_raw.get(), py_str("has_set"), py_bool(false)));
	v_value.set(py_dict_get(v_raw.get(), py_str("set"), py_str("")));
	v_add.set(py_dict_get(v_raw.get(), py_str("add"), py_list_of(vec![])));
	v_remove.set(py_dict_get(v_raw.get(), py_str("remove"), py_list_of(vec![])));
	if py_truthy(&{ let tmp1 = py_unary_op("not", py_bool(py_is_instance(v_has_set.get(), py_type_value("bool")))); if py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_type_value("str")))) } }) {
		return py_nil();
	}
	if py_truthy(&py_bool(py_compare(py_len(v_value.get()), G_ENV_CONFIG_ENV_OVERRIDE_VALUE_LIMIT.with(|c| c.borrow().clone())) > 0)) {
		return py_nil();
	}
	for tmp2 in py_iter(&py_tuple_of(vec![v_add.get(), v_remove.get()])) {
		v_items.set(tmp2);
		if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_items.get(), py_type_value("list"))))) {
			return py_nil();
		}
		if py_truthy(&py_bool(py_compare(py_len(v_items.get()), G_ENV_CONFIG_ENV_OVERRIDE_LIST_LIMIT.with(|c| c.borrow().clone())) > 0)) {
			return py_nil();
		}
		if py_truthy(&py_builtin("any", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_item = PyCell::new(py_nil());
for tmp2 in py_iter(&v_items.get()) {
	v_item.set(tmp2);
	tmp1_out.push({ let tmp3 = py_unary_op("not", py_bool(py_is_instance(v_item.get(), py_type_value("str")))); if py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_unary_op("not", v_item.get()); if py_truthy(&tmp4) { tmp4 } else { py_bool(py_compare(py_len(v_item.get()), G_ENV_CONFIG_ENV_OVERRIDE_ITEM_LIMIT.with(|c| c.borrow().clone())) > 0) } } } });
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))) {
			return py_nil();
		}
	}
	v_add.set(py_builtin("list", &[py_call(py_get_attr(py_type_value("dict"), "fromkeys"), &[v_add.get()], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
	v_remove.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_item = PyCell::new(py_nil());
for tmp2 in py_iter(&py_call(py_get_attr(py_type_value("dict"), "fromkeys"), &[v_remove.get()], &py_kw_dict(vec![]))) {
	v_item.set(tmp2);
	if !py_truthy(&py_bool(!py_in(v_item.get(), v_add.get()))) { continue; }
	tmp1_out.push(v_item.get());
}
py_list_of(tmp1_out)
});
	return py_dict_of(vec![py_str("has_set"), v_has_set.get(), py_str("set"), v_value.get(), py_str("add"), v_add.get(), py_str("remove"), v_remove.get()]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_env_config_effective_env_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_base = PyCell::new(py_pos(pos, kw, 0, "base", py_missing()));
	let v_state = PyCell::new(py_pos(pos, kw, 1, "state", py_missing()));
	let v_item = PyCell::new(py_nil());
	let v_removed = PyCell::new(py_nil());
	let v_result = PyCell::new(py_nil());
	v_removed.set(py_builtin("set", &[py_dict_get(v_state.get(), py_str("remove"), py_list_of(vec![]))], &py_kw_dict(vec![])));
	v_result.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_item = PyCell::new(py_nil());
for tmp2 in py_iter(&py_call(py_get_attr(py_type_value("dict"), "fromkeys"), &[v_base.get()], &py_kw_dict(vec![]))) {
	v_item.set(tmp2);
	if !py_truthy(&py_bool(!py_in(v_item.get(), v_removed.get()))) { continue; }
	tmp1_out.push(v_item.get());
}
py_list_of(tmp1_out)
});
	for tmp1 in py_iter(&py_dict_get(v_state.get(), py_str("add"), py_list_of(vec![]))) {
		v_item.set(tmp1);
		if py_truthy(&py_bool(!py_in(v_item.get(), v_result.get()))) {
			let _ = py_append(v_result.get(), v_item.get());
		}
	}
	return v_result.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn py_init_env_config() {
	G_ENV_CONFIG__ENV_NAME.with(|c| *c.borrow_mut() = py_call(py_module_attr("re", "compile"), &[py_str("^[A-Z_][A-Z0-9_]*$")], &py_kw_dict(vec![])));
	G_ENV_CONFIG__USER_ID.with(|c| *c.borrow_mut() = py_call(py_module_attr("re", "compile"), &[py_str("^[0-9]{17,20}$")], &py_kw_dict(vec![])));
	G_ENV_CONFIG__SECRET_PARTS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("TOKEN"), py_str("SECRET"), py_str("PASSWORD"), py_str("PASSWD"), py_str("PRIVATE"), py_str("CREDENTIAL"), py_str("CREDENTIALS"), py_str("KEY"), py_str("AUTH"), py_str("SESSION"), py_str("COOKIE"), py_str("BEARER"), py_str("DSN"), py_str("OAUTH"), py_str("JWT")]));
	G_ENV_CONFIG__SECRET_NAMES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("DATABASE_URL"), py_str("REDIS_URL"), py_str("AMQP_URL"), py_str("MONGODB_URI"), py_str("MONGO_URL"), py_str("MYSQL_URL"), py_str("POSTGRES_URL"), py_str("POSTGRESQL_URL")]));
	G_ENV_CONFIG_BOT_OWNER_NOTICE.with(|c| *c.borrow_mut() = py_str("この操作はBotのオーナーだけが使えます。"));
	G_ENV_CONFIG_BOT_PERMISSION_NOTICE.with(|c| *c.borrow_mut() = py_str("Botに必要な権限がありません。Botの権限とロール順位を確認してください。"));
	G_ENV_CONFIG_ENV_OVERRIDE_VALUE_LIMIT.with(|c| *c.borrow_mut() = py_int(4000));
	G_ENV_CONFIG_ENV_OVERRIDE_ITEM_LIMIT.with(|c| *c.borrow_mut() = py_int(200));
	G_ENV_CONFIG_ENV_OVERRIDE_LIST_LIMIT.with(|c| *c.borrow_mut() = py_int(1000));
}
