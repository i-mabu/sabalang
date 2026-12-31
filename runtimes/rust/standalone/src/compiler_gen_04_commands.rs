// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/commands.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること

thread_local! { static G_COMMANDS_ACTIVITY_TYPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_AUDIT_LOG_ACTIONS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_AUTOMOD_ACTION_TYPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_AUTOMOD_EVENT_TYPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_AUTOMOD_PRESETS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_AUTOMOD_TRIGGER_TYPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_CHANNEL_NOTICE: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_CONTEXT_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_COOLDOWN_SCOPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_FORUM_LAYOUTS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_FORUM_SORT_ORDERS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_GUILD_CONTENT_FILTERS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_GUILD_NOTIFICATION_LEVELS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_GUILD_VERIFICATION_LEVELS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_INSTALL_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_LOCALES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_PERMISSION_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_PRESENCE_STATUSES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_SCHEDULED_EVENT_ENTITY_TYPES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_SCHEDULED_EVENT_PRIVACY_LEVELS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_STAGE_PRIVACY_LEVELS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_SYSTEM_CHANNEL_FLAGS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS_THREAD_AUTO_ARCHIVE_MINUTES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_COMMANDS__GUILD_ID: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_is_guild_id(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_text = PyCell::new(py_pos(pos, kw, 0, "text", py_missing()));
	return py_bool(py_truthy(&py_call(py_get_attr(G_COMMANDS__GUILD_ID.with(|c| c.borrow().clone()), "match"), &[v_text.get()], &py_kw_dict(vec![]))));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_resolve_commands(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_command = PyCell::new(py_nil());
	let v_group = PyCell::new(py_nil());
	for tmp1 in py_iter(&py_get_attr(v_program.get(), "commands")) {
		v_command.set(tmp1);
		if py_truthy(&py_unary_op("not", py_get_attr(v_command.get(), "path"))) {
			let _ = py_set_attr(v_command.get(), "path", py_tuple_of(vec![py_get_attr(v_command.get(), "name")]));
		}
	}
	for tmp2 in py_iter(&py_get_attr(v_program.get(), "command_groups")) {
		v_group.set(tmp2);
		let _ = fn_commands__resolve_group(py_nil(), &[v_group.get(), py_tuple_of(vec![py_get_attr(v_group.get(), "name")]), py_dict_of(vec![])], &py_kw_dict(vec![]));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands__resolve_group(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_group = PyCell::new(py_pos(pos, kw, 0, "group", py_missing()));
	let v_path = PyCell::new(py_pos(pos, kw, 1, "path", py_missing()));
	let v_inherited = PyCell::new(py_pos(pos, kw, 2, "inherited", py_missing()));
	let v_command = PyCell::new(py_nil());
	let v_effective = PyCell::new(py_nil());
	let v_permission = PyCell::new(py_nil());
	let v_subgroup = PyCell::new(py_nil());
	let _ = py_set_attr(v_group.get(), "path", v_path.get());
	if py_truthy(&{ let tmp1 = py_bool(py_is(py_get_attr(v_group.get(), "contexts"), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_is(py_dict_get(v_inherited.get(), py_str("contexts"), py_nil()), py_nil())) } }) {
		let _ = py_set_attr(v_group.get(), "contexts", py_builtin("list", &[py_index(v_inherited.get(), py_str("contexts"))], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp2 = py_bool(py_is(py_get_attr(v_group.get(), "installs"), py_nil())); if !py_truthy(&tmp2) { tmp2 } else { py_bool(!py_is(py_dict_get(v_inherited.get(), py_str("installs"), py_nil()), py_nil())) } }) {
		let _ = py_set_attr(v_group.get(), "installs", py_builtin("list", &[py_index(v_inherited.get(), py_str("installs"))], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp3 = py_unary_op("not", py_get_attr(v_group.get(), "guild_ids")); if !py_truthy(&tmp3) { tmp3 } else { py_dict_get(v_inherited.get(), py_str("guild_ids"), py_nil()) } }) {
		let _ = py_set_attr(v_group.get(), "guild_ids", py_builtin("list", &[py_index(v_inherited.get(), py_str("guild_ids"))], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp4 = py_bool(py_is(py_get_attr(v_group.get(), "guild_only"), py_bool(false))); if !py_truthy(&tmp4) { tmp4 } else { py_dict_get(v_inherited.get(), py_str("guild_only"), py_nil()) } }) {
		let _ = py_set_attr(v_group.get(), "guild_only", py_bool(true));
	}
	for tmp5 in py_iter(&py_dict_get(v_inherited.get(), py_str("permissions"), py_list_of(vec![]))) {
		v_permission.set(tmp5);
		if py_truthy(&py_bool(!py_in(v_permission.get(), py_get_attr(v_group.get(), "permissions")))) {
			let _ = py_append(py_get_attr(v_group.get(), "permissions"), v_permission.get());
		}
	}
	for tmp6 in py_iter(&py_dict_get(v_inherited.get(), py_str("bot_permissions"), py_list_of(vec![]))) {
		v_permission.set(tmp6);
		if py_truthy(&py_bool(!py_in(v_permission.get(), py_get_attr(v_group.get(), "bot_permissions")))) {
			let _ = py_append(py_get_attr(v_group.get(), "bot_permissions"), v_permission.get());
		}
	}
	if py_truthy(&py_dict_get(v_inherited.get(), py_str("bot_owner_only"), py_nil())) {
		let _ = py_set_attr(v_group.get(), "bot_owner_only", py_bool(true));
	}
	if py_truthy(&{ let tmp7 = py_unary_op("not", py_get_attr(v_group.get(), "channel_ids")); if !py_truthy(&tmp7) { tmp7 } else { py_dict_get(v_inherited.get(), py_str("channel_ids"), py_nil()) } }) {
		let _ = py_set_attr(v_group.get(), "channel_ids", py_builtin("list", &[py_index(v_inherited.get(), py_str("channel_ids"))], &py_kw_dict(vec![])));
	}
	if py_truthy(&{ let tmp8 = py_unary_op("not", py_get_attr(v_group.get(), "channel_env")); if !py_truthy(&tmp8) { tmp8 } else { py_dict_get(v_inherited.get(), py_str("channel_env"), py_nil()) } }) {
		let _ = py_set_attr(v_group.get(), "channel_env", py_index(v_inherited.get(), py_str("channel_env")));
	}
	if py_truthy(&{ let tmp9 = py_bool(py_is(py_get_attr(v_group.get(), "cooldown_seconds"), py_nil())); if !py_truthy(&tmp9) { tmp9 } else { py_bool(!py_is(py_dict_get(v_inherited.get(), py_str("cooldown_seconds"), py_nil()), py_nil())) } }) {
		let _ = py_set_attr(v_group.get(), "cooldown_seconds", py_index(v_inherited.get(), py_str("cooldown_seconds")));
		let _ = py_set_attr(v_group.get(), "cooldown_scope", py_dict_get(v_inherited.get(), py_str("cooldown_scope"), py_str("user")));
		let _ = py_set_attr(v_group.get(), "cooldown_rate", py_dict_get(v_inherited.get(), py_str("cooldown_rate"), py_int(1)));
	}
	v_effective.set(py_dict_of(vec![py_str("contexts"), py_get_attr(v_group.get(), "contexts"), py_str("installs"), py_get_attr(v_group.get(), "installs"), py_str("guild_ids"), py_get_attr(v_group.get(), "guild_ids"), py_str("guild_only"), py_get_attr(v_group.get(), "guild_only"), py_str("permissions"), py_builtin("list", &[py_get_attr(v_group.get(), "permissions")], &py_kw_dict(vec![])), py_str("bot_permissions"), py_builtin("list", &[py_get_attr(v_group.get(), "bot_permissions")], &py_kw_dict(vec![])), py_str("bot_owner_only"), py_get_attr(v_group.get(), "bot_owner_only"), py_str("cooldown_seconds"), py_get_attr(v_group.get(), "cooldown_seconds"), py_str("cooldown_scope"), py_get_attr(v_group.get(), "cooldown_scope"), py_str("cooldown_rate"), py_get_attr(v_group.get(), "cooldown_rate"), py_str("channel_ids"), py_builtin("list", &[py_get_attr(v_group.get(), "channel_ids")], &py_kw_dict(vec![])), py_str("channel_env"), py_get_attr(v_group.get(), "channel_env")]));
	for tmp10 in py_iter(&py_get_attr(v_group.get(), "commands")) {
		v_command.set(tmp10);
		let _ = py_set_attr(v_command.get(), "path", py_bin_op("+", v_path.get(), py_tuple_of(vec![py_get_attr(v_command.get(), "name")])));
		if py_truthy(&{ let tmp11 = py_bool(py_is(py_get_attr(v_command.get(), "contexts"), py_nil())); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_is(py_index(v_effective.get(), py_str("contexts")), py_nil())) } }) {
			let _ = py_set_attr(v_command.get(), "contexts", py_builtin("list", &[py_index(v_effective.get(), py_str("contexts"))], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp12 = py_bool(py_is(py_get_attr(v_command.get(), "installs"), py_nil())); if !py_truthy(&tmp12) { tmp12 } else { py_bool(!py_is(py_index(v_effective.get(), py_str("installs")), py_nil())) } }) {
			let _ = py_set_attr(v_command.get(), "installs", py_builtin("list", &[py_index(v_effective.get(), py_str("installs"))], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp13 = py_unary_op("not", py_get_attr(v_command.get(), "guild_ids")); if !py_truthy(&tmp13) { tmp13 } else { py_index(v_effective.get(), py_str("guild_ids")) } }) {
			let _ = py_set_attr(v_command.get(), "guild_ids", py_builtin("list", &[py_index(v_effective.get(), py_str("guild_ids"))], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_index(v_effective.get(), py_str("guild_only"))) {
			let _ = py_set_attr(v_command.get(), "guild_only", py_bool(true));
		}
		for tmp14 in py_iter(&py_index(v_effective.get(), py_str("permissions"))) {
			v_permission.set(tmp14);
			if py_truthy(&py_bool(!py_in(v_permission.get(), py_get_attr(v_command.get(), "permissions")))) {
				let _ = py_append(py_get_attr(v_command.get(), "permissions"), v_permission.get());
			}
		}
		for tmp15 in py_iter(&py_index(v_effective.get(), py_str("bot_permissions"))) {
			v_permission.set(tmp15);
			if py_truthy(&py_bool(!py_in(v_permission.get(), py_get_attr(v_command.get(), "bot_permissions")))) {
				let _ = py_append(py_get_attr(v_command.get(), "bot_permissions"), v_permission.get());
			}
		}
		if py_truthy(&py_index(v_effective.get(), py_str("bot_owner_only"))) {
			let _ = py_set_attr(v_command.get(), "bot_owner_only", py_bool(true));
		}
		if py_truthy(&{ let tmp16 = py_unary_op("not", py_get_attr(v_command.get(), "channel_ids")); if !py_truthy(&tmp16) { tmp16 } else { py_index(v_effective.get(), py_str("channel_ids")) } }) {
			let _ = py_set_attr(v_command.get(), "channel_ids", py_builtin("list", &[py_index(v_effective.get(), py_str("channel_ids"))], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp17 = py_unary_op("not", py_get_attr(v_command.get(), "channel_env")); if !py_truthy(&tmp17) { tmp17 } else { py_index(v_effective.get(), py_str("channel_env")) } }) {
			let _ = py_set_attr(v_command.get(), "channel_env", py_index(v_effective.get(), py_str("channel_env")));
		}
		if py_truthy(&{ let tmp18 = py_bool(py_is(py_get_attr(v_command.get(), "cooldown_seconds"), py_nil())); if !py_truthy(&tmp18) { tmp18 } else { py_bool(!py_is(py_index(v_effective.get(), py_str("cooldown_seconds")), py_nil())) } }) {
			let _ = py_set_attr(v_command.get(), "cooldown_seconds", py_index(v_effective.get(), py_str("cooldown_seconds")));
			let _ = py_set_attr(v_command.get(), "cooldown_scope", py_index(v_effective.get(), py_str("cooldown_scope")));
			let _ = py_set_attr(v_command.get(), "cooldown_rate", py_index(v_effective.get(), py_str("cooldown_rate")));
		}
	}
	for tmp19 in py_iter(&py_get_attr(v_group.get(), "groups")) {
		v_subgroup.set(tmp19);
		let _ = fn_commands__resolve_group(py_nil(), &[v_subgroup.get(), py_bin_op("+", v_path.get(), py_tuple_of(vec![py_get_attr(v_subgroup.get(), "name")])), v_effective.get()], &py_kw_dict(vec![]));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_registration_options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
	return py_bin_op("+", {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_option = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_command.get(), "options")) {
	v_option.set(tmp2);
	if !py_truthy(&py_get_attr(v_option.get(), "required")) { continue; }
	tmp1_out.push(v_option.get());
}
py_list_of(tmp1_out)
}, {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_option = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_command.get(), "options")) {
	v_option.set(tmp2);
	if !py_truthy(&py_unary_op("not", py_get_attr(v_option.get(), "required"))) { continue; }
	tmp1_out.push(v_option.get());
}
py_list_of(tmp1_out)
});
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_CooldownTracker___init__(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let _ = py_set_attr(v_self.get(), "_uses", py_dict_of(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_CooldownTracker_check(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
	let v_user_id = PyCell::new(py_kw(kw, "user_id", py_missing()));
	let v_guild_id = PyCell::new(py_kw(kw, "guild_id", py_str("")));
	let v_channel_id = PyCell::new(py_kw(kw, "channel_id", py_str("")));
	let v_now = PyCell::new(py_kw(kw, "now", py_missing()));
	let v_drop = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_remaining = PyCell::new(py_nil());
	let v_scope = PyCell::new(py_nil());
	let v_scope_id = PyCell::new(py_nil());
	let v_seconds = PyCell::new(py_nil());
	let v_window = PyCell::new(py_nil());
	v_seconds.set(py_get_attr(v_command.get(), "cooldown_seconds"));
	if py_truthy(&py_unary_op("not", v_seconds.get())) {
		return py_float(0.0);
	}
	v_scope.set(py_get_attr(v_command.get(), "cooldown_scope"));
	if py_truthy(&py_bool(py_eq(v_scope.get(), py_str("guild")))) {
		v_scope_id.set({ let tmp1 = v_guild_id.get(); if py_truthy(&tmp1) { tmp1 } else { py_string(["dm:".to_string(), py_str_of(v_user_id.get())].concat()) } });
	} else {
		if py_truthy(&py_bool(py_eq(v_scope.get(), py_str("channel")))) {
			v_scope_id.set({ let tmp2 = v_channel_id.get(); if py_truthy(&tmp2) { tmp2 } else { py_string(["dm:".to_string(), py_str_of(v_user_id.get())].concat()) } });
		} else {
			if py_truthy(&py_bool(py_eq(v_scope.get(), py_str("global")))) {
				v_scope_id.set(py_str("global"));
			} else {
				v_scope_id.set(v_user_id.get());
			}
		}
	}
	v_key.set(py_string([py_str_of(py_get_attr(v_command.get(), "kind")), ":".to_string(), py_str_of(py_get_attr(v_command.get(), "qualified_name")), ":".to_string(), py_str_of(v_scope.get()), ":".to_string(), py_str_of(v_scope_id.get())].concat()));
	v_window.set(py_dict_get(py_get_attr(v_self.get(), "_uses"), v_key.get(), py_list_of(vec![])));
	v_drop.set(py_int(0));
	while py_truthy(&{ let tmp3 = py_bool(py_compare(v_drop.get(), py_len(v_window.get())) < 0); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_compare(py_bin_op("-", v_now.get(), py_index(v_window.get(), v_drop.get())), v_seconds.get()) >= 0) } }) {
		v_drop.set(py_aug_op("+=", v_drop.get(), py_int(1)));
	}
	if py_truthy(&v_drop.get()) {
		let _ = py_del_slice(v_window.get(), py_nil(), v_drop.get(), py_nil());
	}
	if py_truthy(&py_bool(py_compare(py_len(v_window.get()), py_builtin("max", &[py_int(1), py_get_attr(v_command.get(), "cooldown_rate")], &py_kw_dict(vec![]))) >= 0)) {
		v_remaining.set(py_bin_op("-", v_seconds.get(), py_bin_op("-", v_now.get(), py_index(v_window.get(), py_int(0)))));
		let _ = py_set_index(py_get_attr(v_self.get(), "_uses"), v_key.get(), v_window.get());
		return py_builtin("max", &[v_remaining.get(), py_float(0.0)], &py_kw_dict(vec![]));
	}
	let _ = py_append(v_window.get(), v_now.get());
	let _ = py_set_index(py_get_attr(v_self.get(), "_uses"), v_key.get(), v_window.get());
	return py_float(0.0);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_CooldownTracker_reset(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let _ = py_clear(py_get_attr(v_self.get(), "_uses"));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_cooldown_notice(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_remaining = PyCell::new(py_pos(pos, kw, 0, "remaining", py_missing()));
	let v_text = PyCell::new(py_nil());
	let v_wait = PyCell::new(py_nil());
	v_wait.set(py_builtin("max", &[py_int(1), py_call(py_module_attr("math", "ceil"), &[v_remaining.get()], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(py_compare(v_wait.get(), py_int(3600)) >= 0)) {
		v_text.set(py_string(["約".to_string(), py_str_of(py_call(py_module_attr("math", "ceil"), &[py_bin_op("/", v_wait.get(), py_int(3600))], &py_kw_dict(vec![]))), "時間".to_string()].concat()));
	} else {
		if py_truthy(&py_bool(py_compare(v_wait.get(), py_int(60)) >= 0)) {
			v_text.set(py_string(["約".to_string(), py_str_of(py_call(py_module_attr("math", "ceil"), &[py_bin_op("/", v_wait.get(), py_int(60))], &py_kw_dict(vec![]))), "分".to_string()].concat()));
		} else {
			v_text.set(py_string(["あと".to_string(), py_str_of(v_wait.get()), "秒".to_string()].concat()));
		}
	}
	return py_string(["クールダウン中です。".to_string(), py_str_of(v_text.get()), "待ってからもう一度試してください。".to_string()].concat());
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_context_notice(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
	let v_context = PyCell::new(py_kw(kw, "context", py_missing()));
	let v_install = PyCell::new(py_kw(kw, "install", py_missing()));
	let v_guild_id = PyCell::new(py_kw(kw, "guild_id", py_missing()));
	let v_installs = PyCell::new(py_nil());
	v_installs.set({ if py_truthy(&py_bool(!py_is(py_get_attr(v_command.get(), "installs"), py_nil()))) { py_get_attr(v_command.get(), "installs") } else { py_list_of(vec![py_str("guild")]) } });
	if py_truthy(&py_bool(!py_in(v_install.get(), v_installs.get()))) {
		if py_truthy(&py_bool(py_eq(v_install.get(), py_str("user")))) {
			return py_str("このコマンドはユーザーインストールでは使えません。");
		}
		return py_str("このコマンドはサーバーへのインストールでは使えません。");
	}
	if py_truthy(&py_get_attr(v_command.get(), "guild_ids")) {
		if py_truthy(&{ let tmp1 = py_bool(!py_eq(v_context.get(), py_str("guild"))); if py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(v_guild_id.get(), py_get_attr(v_command.get(), "guild_ids"))) } }) {
			return py_str("このコマンドはこのサーバーでは使えません。");
		}
		return py_nil();
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_command.get(), "contexts"), py_nil()))) {
		if py_truthy(&py_bool(!py_in(v_context.get(), py_get_attr(v_command.get(), "contexts")))) {
			if py_truthy(&py_bool(py_eq(v_context.get(), py_str("guild")))) {
				return py_str("このコマンドはサーバー内では使えません。");
			}
			return py_str("このコマンドはサーバー内だけで使えます。");
		}
	} else {
		if py_truthy(&{ let tmp2 = py_get_attr(v_command.get(), "guild_only"); if !py_truthy(&tmp2) { tmp2 } else { py_bool(!py_eq(v_context.get(), py_str("guild"))) } }) {
			return py_str("このコマンドはサーバー内だけで使えます。");
		}
	}
	return py_nil();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_channel_restriction_ids(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
	let v_program = PyCell::new(py_pos(pos, kw, 1, "program", py_missing()));
	let v_environ = PyCell::new(py_pos(pos, kw, 2, "environ", py_missing()));
	let v_shared_store = PyCell::new(py_pos(pos, kw, 3, "shared_store", py_nil()));
	let v_bot = PyCell::new(py_nil());
	let v_effective_env_list = PyCell::new(py_nil());
	let v_env_value = PyCell::new(py_nil());
	let v_ids = PyCell::new(py_nil());
	let v_override_env_names = PyCell::new(py_nil());
	let v_parse_env_list = PyCell::new(py_nil());
	let v_raw = PyCell::new(py_nil());
	let v_state = PyCell::new(py_nil());
	if py_truthy(&{ let tmp1 = py_unary_op("not", py_get_attr(v_command.get(), "channel_ids")); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", py_get_attr(v_command.get(), "channel_env")) } }) {
		return py_nil();
	}
	if py_truthy(&py_get_attr(v_command.get(), "channel_env")) {
		v_effective_env_list.set(py_func("effective_env_list", fn_env_config_effective_env_list));
		v_env_value.set(py_func("env_value", fn_env_config_env_value));
		v_override_env_names.set(py_func("override_env_names", fn_env_config_override_env_names));
		v_parse_env_list.set(py_func("parse_env_list", fn_env_config_parse_env_list));
		v_raw.set(py_call(v_env_value.get(), &[v_program.get(), py_get_attr(v_command.get(), "channel_env"), v_environ.get()], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp2 = py_bool(!py_is(v_raw.get(), py_nil())); if !py_truthy(&tmp2) { tmp2 } else { py_strip(v_raw.get(), py_nil(), 0) } }) {
			v_ids.set(py_call(v_parse_env_list.get(), &[v_raw.get()], &py_kw_dict(vec![])));
			v_bot.set(py_get_attr(v_program.get(), "bot"));
			if py_truthy(&{ let tmp3 = py_bool(!py_is(v_bot.get(), py_nil())); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(py_in(py_get_attr(v_command.get(), "channel_env"), py_call(v_override_env_names.get(), &[v_program.get()], &py_kw_dict(vec![])))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(!py_is(v_shared_store.get(), py_nil())) } } } }) {
				let tmp5_v_command = v_command.clone();
				let tmp6_v_shared_store = v_shared_store.clone();
				let tmp7_v_state = v_state.clone();
				let tmp8_v_state = v_state.clone();
				let (tmp9, tmp10) = py_try(
					move || -> (String, PyValue) {
	let v_command = tmp5_v_command;
	let v_shared_store = tmp6_v_shared_store;
	let v_state = tmp7_v_state;
	v_state.set(py_call(py_get_attr(v_shared_store.get(), "get_env_override"), &[py_get_attr(v_command.get(), "channel_env")], &py_kw_dict(vec![])));
	("".to_string(), py_nil())
},
					vec![PyHandler { types: vec!["Exception".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_state = tmp8_v_state.clone();
	let v__exc = PyCell::new(v__exc);
	v_state.set(py_nil());
	("".to_string(), py_nil())
}) }],
					None);
				if tmp9 == "return" { return tmp10; }
				let _ = tmp10;
				if py_truthy(&py_bool(!py_is(v_state.get(), py_nil()))) {
					if py_truthy(&py_dict_get(v_state.get(), py_str("has_set"), py_nil())) {
						v_ids.set(py_call(v_parse_env_list.get(), &[py_string(py_str_of(py_dict_get(v_state.get(), py_str("set"), py_str(""))))], &py_kw_dict(vec![])));
					}
					v_ids.set(py_call(v_effective_env_list.get(), &[v_ids.get(), v_state.get()], &py_kw_dict(vec![])));
				}
			}
			return {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_item = PyCell::new(py_nil());
for tmp2 in py_iter(&v_ids.get()) {
	v_item.set(tmp2);
	if !py_truthy(&py_str_pred(v_item.get(), 0)) { continue; }
	tmp1_out.push(v_item.get());
}
py_list_of(tmp1_out)
};
		}
		if py_truthy(&py_unary_op("not", py_get_attr(v_command.get(), "channel_ids"))) {
			return py_list_of(vec![]);
		}
	}
	return py_builtin("list", &[py_get_attr(v_command.get(), "channel_ids")], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_channel_notice(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
	let v_program = PyCell::new(py_pos(pos, kw, 1, "program", py_missing()));
	let v_environ = PyCell::new(py_pos(pos, kw, 2, "environ", py_missing()));
	let v_channel_id = PyCell::new(py_pos(pos, kw, 3, "channel_id", py_missing()));
	let v_shared_store = PyCell::new(py_pos(pos, kw, 4, "shared_store", py_nil()));
	let v_allowed = PyCell::new(py_nil());
	v_allowed.set(fn_commands_channel_restriction_ids(py_nil(), &[v_command.get(), v_program.get(), v_environ.get(), v_shared_store.get()], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(py_is(v_allowed.get(), py_nil()))) {
		return py_nil();
	}
	if py_truthy(&py_bool(py_in(py_string(py_str_of({ let tmp1 = v_channel_id.get(); if py_truthy(&tmp1) { tmp1 } else { py_str("") } })), v_allowed.get()))) {
		return py_nil();
	}
	return G_COMMANDS_CHANNEL_NOTICE.with(|c| c.borrow().clone());
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_sync_plan(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_bot = PyCell::new(py_nil());
	let v_command = PyCell::new(py_nil());
	let v_global_names = PyCell::new(py_nil());
	let v_group = PyCell::new(py_nil());
	let v_guild_id = PyCell::new(py_nil());
	let v_guild_ids = PyCell::new(py_nil());
	let v_guild_names = PyCell::new(py_nil());
	let v_label = PyCell::new(py_nil());
	let v_mode = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_top_level = PyCell::new(py_nil());
	let _ = fn_commands_resolve_commands(py_nil(), &[v_program.get()], &py_kw_dict(vec![]));
	v_bot.set(py_get_attr(v_program.get(), "bot"));
	v_mode.set({ if py_truthy(&v_bot.get()) { py_get_attr(v_bot.get(), "sync_mode") } else { py_str("global") } });
	v_global_names.set(py_list_of(vec![]));
	v_guild_names.set(py_dict_of(vec![]));
	v_label.set({
py_func_closure("label", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
if py_truthy(&py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("context_user")))) {
	return py_string(["user:".to_string(), py_str_of(py_get_attr(v_command.get(), "name"))].concat());
}
if py_truthy(&py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("context_message")))) {
	return py_string(["message:".to_string(), py_str_of(py_get_attr(v_command.get(), "name"))].concat());
}
return py_bin_op("+", py_str("/"), py_get_attr(v_command.get(), "qualified_name"));
}))
});
	v_top_level.set(py_list_of(vec![]));
	for tmp1 in py_iter(&py_get_attr(v_program.get(), "commands")) {
		v_command.set(tmp1);
		let _ = py_append(v_top_level.get(), py_tuple_of(vec![py_call(v_label.get(), &[v_command.get()], &py_kw_dict(vec![])), py_get_attr(v_command.get(), "guild_ids")]));
	}
	for tmp2 in py_iter(&py_get_attr(v_program.get(), "command_groups")) {
		v_group.set(tmp2);
		let _ = py_append(v_top_level.get(), py_tuple_of(vec![py_bin_op("+", py_str("/"), py_get_attr(v_group.get(), "name")), py_get_attr(v_group.get(), "guild_ids")]));
	}
	for tmp3 in py_iter(&py_get_attr(v_program.get(), "context_menus")) {
		v_command.set(tmp3);
		let _ = py_append(v_top_level.get(), py_tuple_of(vec![py_call(v_label.get(), &[v_command.get()], &py_kw_dict(vec![])), py_get_attr(v_command.get(), "guild_ids")]));
	}
	for tmp4 in py_iter(&v_top_level.get()) {
		let tmp5 = py_unpack(tmp4, 2);
		v_name.set(tmp5[0].clone());
		v_guild_ids.set(tmp5[1].clone());
		if py_truthy(&v_guild_ids.get()) {
			for tmp6 in py_iter(&v_guild_ids.get()) {
				v_guild_id.set(tmp6);
				let _ = py_append(py_set_default(v_guild_names.get(), v_guild_id.get(), py_list_of(vec![])), v_name.get());
			}
		} else {
			if py_truthy(&{ let tmp7 = py_bool(py_eq(v_mode.get(), py_str("guilds"))); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = v_bot.get(); if !py_truthy(&tmp8) { tmp8 } else { py_get_attr(v_bot.get(), "sync_guild_ids") } } } }) {
				for tmp9 in py_iter(&py_get_attr(v_bot.get(), "sync_guild_ids")) {
					v_guild_id.set(tmp9);
					let _ = py_append(py_set_default(v_guild_names.get(), v_guild_id.get(), py_list_of(vec![])), v_name.get());
				}
			} else {
				let _ = py_append(v_global_names.get(), v_name.get());
			}
		}
	}
	return py_dict_of(vec![py_str("mode"), v_mode.get(), py_str("global"), v_global_names.get(), py_str("guilds"), v_guild_names.get()]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_registered_names(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_guild_id = PyCell::new(py_pos(pos, kw, 1, "guild_id", py_nil()));
	let v_plan = PyCell::new(py_nil());
	v_plan.set(fn_commands_sync_plan(py_nil(), &[v_program.get()], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(py_is(v_guild_id.get(), py_nil()))) {
		return py_builtin("list", &[py_index(v_plan.get(), py_str("global"))], &py_kw_dict(vec![]));
	}
	return py_builtin("list", &[py_dict_get(py_index(v_plan.get(), py_str("guilds")), v_guild_id.get(), py_list_of(vec![]))], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_split_prefix_args(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_text = PyCell::new(py_pos(pos, kw, 0, "text", py_missing()));
	let tmp1_v_text = v_text.clone();
	let (tmp2, tmp3) = py_try(
		move || -> (String, PyValue) {
	let v_text = tmp1_v_text;
	return ("return".to_string(), py_call(py_module_attr("shlex", "split"), &[v_text.get()], &py_kw_dict(vec![])));
},
		vec![PyHandler { types: vec!["ValueError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v__exc = PyCell::new(v__exc);
	return ("return".to_string(), py_nil());
}) }],
		None);
	if tmp2 == "return" { return tmp3; }
	let _ = tmp3;
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_usage_text(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
	let v_prefix = PyCell::new(py_pos(pos, kw, 1, "prefix", py_missing()));
	let v_option = PyCell::new(py_nil());
	let v_parts = PyCell::new(py_nil());
	let v_shown = PyCell::new(py_nil());
	v_parts.set(py_list_of(vec![py_string([py_str_of(v_prefix.get()), py_str_of(py_get_attr(v_command.get(), "name"))].concat())]));
	for tmp1 in py_iter(&py_get_attr(v_command.get(), "options")) {
		v_option.set(tmp1);
		v_shown.set(py_string(["<".to_string(), py_str_of(py_get_attr(v_option.get(), "name")), ">".to_string()].concat()));
		if py_truthy(&py_get_attr(v_option.get(), "choices")) {
			v_shown.set(py_bin_op("+", py_bin_op("+", py_str("<"), py_join(py_str("|"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_choice = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_option.get(), "choices")) {
	v_choice.set(tmp2);
	tmp1_out.push(py_string(py_str_of(py_get_attr(v_choice.get(), "value"))));
}
py_list_of(tmp1_out)
})), py_str(">")));
		}
		let _ = py_append(v_parts.get(), { if py_truthy(&py_get_attr(v_option.get(), "required")) { v_shown.get() } else { py_string(["[".to_string(), py_str_of(py_slice(v_shown.get(), py_int(1), py_unary_op("-", py_int(1)), py_nil())), "]".to_string()].concat()) } });
	}
	return py_join(py_str(" "), v_parts.get());
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_normalize_autocomplete(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_values = PyCell::new(py_pos(pos, kw, 0, "values", py_missing()));
	let v_option = PyCell::new(py_pos(pos, kw, 1, "option", py_missing()));
	let v_SabaError = PyCell::new(py_nil());
	let v_choices = PyCell::new(py_nil());
	let v_item = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_shown = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_SabaError.set(py_class_value("SabaError"));
	if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_values.get(), py_type_value("list"))))) {
		return py_raise_value(py_call(v_SabaError.get(), &[py_str("autocomplete の関数はリストを返してください（例: return [\"apple\", \"banana\"]）。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
	}
	v_choices.set(py_list_of(vec![]));
	for tmp1 in py_iter(&py_slice(v_values.get(), py_nil(), py_int(25), py_nil())) {
		v_item.set(tmp1);
		if py_truthy(&py_bool(py_is_instance(v_item.get(), py_type_value("dict")))) {
			v_name.set(py_dict_get(v_item.get(), py_str("name"), py_nil()));
			v_value.set(py_dict_get(v_item.get(), py_str("value"), v_name.get()));
		} else {
			v_name.set(v_item.get());
			v_value.set(v_item.get());
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_option.get(), "type_name"), py_set_of(vec![py_str("number"), py_str("integer")])))) {
			if py_truthy(&{ let tmp2 = py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_tuple_of(vec![py_type_value("int"), py_type_value("float")])))); if py_truthy(&tmp2) { tmp2 } else { py_bool(py_is_instance(v_value.get(), py_type_value("bool"))) } }) {
				return py_raise_value(py_call(v_SabaError.get(), &[py_str("autocomplete の候補は数値にしてください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_eq(py_get_attr(v_option.get(), "type_name"), py_str("integer")))) {
				if py_truthy(&py_unary_op("not", py_is_integer(py_builtin("float", &[v_value.get()], &py_kw_dict(vec![]))))) {
					return py_raise_value(py_call(v_SabaError.get(), &[py_str("autocomplete の候補は整数にしてください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
				}
				v_value.set(py_builtin("int", &[v_value.get()], &py_kw_dict(vec![])));
			}
			v_shown.set(py_string(py_str_of(v_name.get())));
		} else {
			if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_type_value("str"))))) {
				return py_raise_value(py_call(v_SabaError.get(), &[py_str("autocomplete の候補は文字列にしてください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
			}
			v_shown.set(py_string(py_str_of(v_name.get())));
			if py_truthy(&py_bool(py_compare(py_len(v_value.get()), py_int(100)) > 0)) {
				return py_raise_value(py_call(v_SabaError.get(), &[py_str("autocomplete の候補は100文字以内にしてください。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
			}
		}
		if py_truthy(&py_unary_op("not", py_strip(v_shown.get(), py_nil(), 0))) {
			return py_raise_value(py_call(v_SabaError.get(), &[py_str("autocomplete の候補名が空です。"), py_get_attr(v_option.get(), "line")], &py_kw_dict(vec![])));
		}
		let _ = py_append(v_choices.get(), py_dict_of(vec![py_str("name"), py_slice(v_shown.get(), py_nil(), py_int(100), py_nil()), py_str("value"), v_value.get()]));
	}
	return v_choices.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn py_init_commands() {
	let _ = py_register_class("CooldownTracker", py_class("CooldownTracker", vec![("__init__", py_func("__init__", fn_commands_CooldownTracker___init__)), ("check", py_func("check", fn_commands_CooldownTracker_check)), ("reset", py_func("reset", fn_commands_CooldownTracker_reset))]));
	G_COMMANDS_LOCALES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("en-US"), py_str("en-GB"), py_str("bg"), py_str("zh-CN"), py_str("zh-TW"), py_str("hr"), py_str("cs"), py_str("da"), py_str("nl"), py_str("fi"), py_str("fr"), py_str("de"), py_str("el"), py_str("hi"), py_str("hu"), py_str("id"), py_str("it"), py_str("ja"), py_str("ko"), py_str("lt"), py_str("no"), py_str("pl"), py_str("pt-BR"), py_str("ro"), py_str("ru"), py_str("es-ES"), py_str("es-419"), py_str("sv-SE"), py_str("th"), py_str("tr"), py_str("uk"), py_str("vi")]));
	G_COMMANDS_PERMISSION_NAMES.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str("create_instant_invite"), py_str("招待の作成"), py_str("kick_members"), py_str("メンバーをキック"), py_str("ban_members"), py_str("メンバーをBAN"), py_str("administrator"), py_str("管理者"), py_str("manage_channels"), py_str("チャンネルの管理"), py_str("manage_guild"), py_str("サーバーの管理"), py_str("add_reactions"), py_str("リアクションの追加"), py_str("view_audit_log"), py_str("監査ログの閲覧"), py_str("priority_speaker"), py_str("優先スピーカー"), py_str("stream"), py_str("配信"), py_str("view_channel"), py_str("チャンネルの閲覧"), py_str("send_messages"), py_str("メッセージの送信"), py_str("send_tts_messages"), py_str("TTSメッセージの送信"), py_str("manage_messages"), py_str("メッセージの管理"), py_str("embed_links"), py_str("リンクの埋め込み"), py_str("attach_files"), py_str("ファイルの添付"), py_str("read_message_history"), py_str("メッセージ履歴の閲覧"), py_str("mention_everyone"), py_str("everyone のメンション"), py_str("use_external_emojis"), py_str("外部絵文字の使用"), py_str("view_guild_insights"), py_str("サーバーインサイトの閲覧"), py_str("connect"), py_str("ボイスチャンネルへの接続"), py_str("speak"), py_str("ボイスチャンネルでの発言"), py_str("mute_members"), py_str("メンバーのミュート"), py_str("deafen_members"), py_str("メンバーのスピーカーミュート"), py_str("move_members"), py_str("メンバーの移動"), py_str("use_voice_activation"), py_str("音声検出の使用"), py_str("change_nickname"), py_str("ニックネームの変更"), py_str("manage_nicknames"), py_str("ニックネームの管理"), py_str("manage_roles"), py_str("ロールの管理"), py_str("manage_webhooks"), py_str("Webhookの管理"), py_str("manage_emojis_and_stickers"), py_str("絵文字・ステッカーの管理"), py_str("use_application_commands"), py_str("アプリコマンドの使用"), py_str("request_to_speak"), py_str("スピーカー希望"), py_str("manage_events"), py_str("イベントの管理"), py_str("manage_threads"), py_str("スレッドの管理"), py_str("create_public_threads"), py_str("公開スレッドの作成"), py_str("create_private_threads"), py_str("プライベートスレッドの作成"), py_str("use_external_stickers"), py_str("外部ステッカーの使用"), py_str("send_messages_in_threads"), py_str("スレッドでの送信"), py_str("use_embedded_activities"), py_str("アクティビティの使用"), py_str("moderate_members"), py_str("メンバーをタイムアウト"), py_str("use_soundboard"), py_str("サウンドボードの使用"), py_str("create_events"), py_str("イベントの作成"), py_str("send_voice_messages"), py_str("ボイスメッセージの送信"), py_str("send_polls"), py_str("投票の作成"), py_str("use_external_apps"), py_str("外部アプリの使用"), py_str("create_expressions"), py_str("絵文字・ステッカー・サウンドの作成"), py_str("manage_expressions"), py_str("絵文字・ステッカー・サウンドの管理"), py_str("use_external_sounds"), py_str("外部サウンドボードの使用"), py_str("pin_messages"), py_str("メッセージのピン留め"), py_str("bypass_slowmode"), py_str("スローモードの回避"), py_str("manage_permissions"), py_str("権限の管理"), py_str("set_voice_channel_status"), py_str("ボイスチャンネル状態の設定"), py_str("create_polls"), py_str("投票の作成")]));
	G_COMMANDS_THREAD_AUTO_ARCHIVE_MINUTES.with(|c| *c.borrow_mut() = py_set_of(vec![py_int(60), py_int(1440), py_int(4320), py_int(10080)]));
	G_COMMANDS_STAGE_PRIVACY_LEVELS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("guild_only")]));
	G_COMMANDS_SCHEDULED_EVENT_ENTITY_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("voice"), py_str("stage_instance"), py_str("external")]));
	G_COMMANDS_SCHEDULED_EVENT_PRIVACY_LEVELS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("guild_only")]));
	G_COMMANDS_AUTOMOD_EVENT_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("message_send"), py_str("member_update")]));
	G_COMMANDS_AUTOMOD_TRIGGER_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("keyword"), py_str("spam"), py_str("keyword_preset"), py_str("mention_spam"), py_str("member_profile"), py_str("harmful_link")]));
	G_COMMANDS_AUTOMOD_ACTION_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("block_message"), py_str("send_alert_message"), py_str("timeout"), py_str("block_member_interactions")]));
	G_COMMANDS_AUTOMOD_PRESETS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("profanity"), py_str("sexual_content"), py_str("slurs")]));
	G_COMMANDS_AUDIT_LOG_ACTIONS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("app_command_permission_update"), py_str("automod_block_message"), py_str("automod_flag_message"), py_str("automod_quarantine_user"), py_str("automod_rule_create"), py_str("automod_rule_delete"), py_str("automod_rule_update"), py_str("automod_timeout_member"), py_str("ban"), py_str("bot_add"), py_str("channel_create"), py_str("channel_delete"), py_str("channel_update"), py_str("creator_monetization_request_created"), py_str("creator_monetization_terms_accepted"), py_str("emoji_create"), py_str("emoji_delete"), py_str("emoji_update"), py_str("guild_update"), py_str("home_settings_create"), py_str("home_settings_update"), py_str("integration_create"), py_str("integration_delete"), py_str("integration_update"), py_str("invite_create"), py_str("invite_delete"), py_str("invite_update"), py_str("kick"), py_str("member_disconnect"), py_str("member_move"), py_str("member_prune"), py_str("member_role_update"), py_str("member_update"), py_str("message_bulk_delete"), py_str("message_delete"), py_str("message_pin"), py_str("message_unpin"), py_str("onboarding_create"), py_str("onboarding_prompt_create"), py_str("onboarding_prompt_delete"), py_str("onboarding_prompt_update"), py_str("onboarding_update"), py_str("overwrite_create"), py_str("overwrite_delete"), py_str("overwrite_update"), py_str("role_create"), py_str("role_delete"), py_str("role_update"), py_str("scheduled_event_create"), py_str("scheduled_event_delete"), py_str("scheduled_event_update"), py_str("soundboard_sound_create"), py_str("soundboard_sound_delete"), py_str("soundboard_sound_update"), py_str("stage_instance_create"), py_str("stage_instance_delete"), py_str("stage_instance_update"), py_str("sticker_create"), py_str("sticker_delete"), py_str("sticker_update"), py_str("thread_create"), py_str("thread_delete"), py_str("thread_update"), py_str("unban"), py_str("webhook_create"), py_str("webhook_delete"), py_str("webhook_update")]));
	G_COMMANDS_GUILD_VERIFICATION_LEVELS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("none"), py_str("low"), py_str("medium"), py_str("high"), py_str("highest")]));
	G_COMMANDS_GUILD_NOTIFICATION_LEVELS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("all_messages"), py_str("only_mentions")]));
	G_COMMANDS_GUILD_CONTENT_FILTERS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("disabled"), py_str("no_role"), py_str("all_members")]));
	G_COMMANDS_SYSTEM_CHANNEL_FLAGS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("join_notifications"), py_str("premium_subscriptions"), py_str("guild_reminder_notifications"), py_str("join_notification_replies"), py_str("role_subscription_purchase_notifications"), py_str("role_subscription_purchase_notification_replies")]));
	G_COMMANDS_FORUM_SORT_ORDERS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("latest_activity"), py_str("creation_date")]));
	G_COMMANDS_FORUM_LAYOUTS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("not_set"), py_str("list_view"), py_str("gallery_view")]));
	G_COMMANDS_PRESENCE_STATUSES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("online"), py_str("idle"), py_str("dnd"), py_str("invisible"), py_str("offline")]));
	G_COMMANDS_ACTIVITY_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("playing"), py_str("streaming"), py_str("listening"), py_str("watching"), py_str("competing"), py_str("custom"), py_str("none")]));
	G_COMMANDS_CONTEXT_NAMES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("guild"), py_str("bot_dm"), py_str("private_channel")]));
	G_COMMANDS_INSTALL_NAMES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("guild"), py_str("user")]));
	G_COMMANDS_COOLDOWN_SCOPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("user"), py_str("guild"), py_str("channel"), py_str("global")]));
	G_COMMANDS__GUILD_ID.with(|c| *c.borrow_mut() = py_call(py_module_attr("re", "compile"), &[py_str("^[0-9]{17,20}$")], &py_kw_dict(vec![])));
	G_COMMANDS_CHANNEL_NOTICE.with(|c| *c.borrow_mut() = py_str("このコマンドは決められたチャンネルでだけ使えます。"));
}
