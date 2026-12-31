// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/commands.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること
// 💡 Pythonのローカルは冒頭で全てnil宣言するため、
// 💡 未使用代入等の警告は生成関数ごとに許可している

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

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_is_guild_id(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_text: PyValue = py_pos(pos, kw, 0, "text", py_missing());
	return py_bool(py_truthy(&py_call(py_get_attr(G_COMMANDS__GUILD_ID.with(|c| c.borrow().clone()), "match"), &[v_text.clone()], &py_nil())));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_resolve_commands(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_command: PyValue = py_nil();
	let mut v_group: PyValue = py_nil();
	for tmp1 in py_iter_of(&py_get_attr(v_program.clone(), "commands")) {
		v_command = tmp1;
		if py_truthy(&py_unary_op(0, py_get_attr(v_command.clone(), "path"))) {
			let _ = py_set_attr(v_command.clone(), "path", py_tuple_of(vec![py_get_attr(v_command.clone(), "name")]));
		}
	}
	for tmp2 in py_iter_of(&py_get_attr(v_program.clone(), "command_groups")) {
		v_group = tmp2;
		let _ = fn_commands__resolve_group(py_nil(), &[v_group.clone(), py_tuple_of(vec![py_get_attr(v_group.clone(), "name")]), py_dict_of(vec![])], &py_nil());
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands__resolve_group(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_group: PyValue = py_pos(pos, kw, 0, "group", py_missing());
	let mut v_path: PyValue = py_pos(pos, kw, 1, "path", py_missing());
	let mut v_inherited: PyValue = py_pos(pos, kw, 2, "inherited", py_missing());
	let mut v_command: PyValue = py_nil();
	let mut v_effective: PyValue = py_nil();
	let mut v_permission: PyValue = py_nil();
	let mut v_subgroup: PyValue = py_nil();
	let _ = py_set_attr(v_group.clone(), "path", v_path.clone());
	if py_truthy(&{ let tmp1 = py_bool(py_is(py_get_attr(v_group.clone(), "contexts"), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_is(py_dict_get(v_inherited.clone(), py_str_lit("contexts"), py_nil()), py_nil())) } }) {
		let _ = py_set_attr(v_group.clone(), "contexts", py_builtin("list", &[py_index(v_inherited.clone(), py_str_lit("contexts"))], &py_nil()));
	}
	if py_truthy(&{ let tmp2 = py_bool(py_is(py_get_attr(v_group.clone(), "installs"), py_nil())); if !py_truthy(&tmp2) { tmp2 } else { py_bool(!py_is(py_dict_get(v_inherited.clone(), py_str_lit("installs"), py_nil()), py_nil())) } }) {
		let _ = py_set_attr(v_group.clone(), "installs", py_builtin("list", &[py_index(v_inherited.clone(), py_str_lit("installs"))], &py_nil()));
	}
	if py_truthy(&{ let tmp3 = py_unary_op(0, py_get_attr(v_group.clone(), "guild_ids")); if !py_truthy(&tmp3) { tmp3 } else { py_dict_get(v_inherited.clone(), py_str_lit("guild_ids"), py_nil()) } }) {
		let _ = py_set_attr(v_group.clone(), "guild_ids", py_builtin("list", &[py_index(v_inherited.clone(), py_str_lit("guild_ids"))], &py_nil()));
	}
	if py_truthy(&{ let tmp4 = py_bool(py_is(py_get_attr(v_group.clone(), "guild_only"), py_bool(false))); if !py_truthy(&tmp4) { tmp4 } else { py_dict_get(v_inherited.clone(), py_str_lit("guild_only"), py_nil()) } }) {
		let _ = py_set_attr(v_group.clone(), "guild_only", py_bool(true));
	}
	for tmp5 in py_iter_of(&py_dict_get_or(v_inherited.clone(), py_str_lit("permissions"), || py_list_of(vec![]))) {
		v_permission = tmp5;
		if py_truthy(&py_bool(!py_in(v_permission.clone(), py_get_attr(v_group.clone(), "permissions")))) {
			let _ = py_append(py_get_attr(v_group.clone(), "permissions"), v_permission.clone());
		}
	}
	for tmp6 in py_iter_of(&py_dict_get_or(v_inherited.clone(), py_str_lit("bot_permissions"), || py_list_of(vec![]))) {
		v_permission = tmp6;
		if py_truthy(&py_bool(!py_in(v_permission.clone(), py_get_attr(v_group.clone(), "bot_permissions")))) {
			let _ = py_append(py_get_attr(v_group.clone(), "bot_permissions"), v_permission.clone());
		}
	}
	if py_truthy(&py_dict_get(v_inherited.clone(), py_str_lit("bot_owner_only"), py_nil())) {
		let _ = py_set_attr(v_group.clone(), "bot_owner_only", py_bool(true));
	}
	if py_truthy(&{ let tmp7 = py_unary_op(0, py_get_attr(v_group.clone(), "channel_ids")); if !py_truthy(&tmp7) { tmp7 } else { py_dict_get(v_inherited.clone(), py_str_lit("channel_ids"), py_nil()) } }) {
		let _ = py_set_attr(v_group.clone(), "channel_ids", py_builtin("list", &[py_index(v_inherited.clone(), py_str_lit("channel_ids"))], &py_nil()));
	}
	if py_truthy(&{ let tmp8 = py_unary_op(0, py_get_attr(v_group.clone(), "channel_env")); if !py_truthy(&tmp8) { tmp8 } else { py_dict_get(v_inherited.clone(), py_str_lit("channel_env"), py_nil()) } }) {
		let _ = py_set_attr(v_group.clone(), "channel_env", py_index(v_inherited.clone(), py_str_lit("channel_env")));
	}
	if py_truthy(&{ let tmp9 = py_bool(py_is(py_get_attr(v_group.clone(), "cooldown_seconds"), py_nil())); if !py_truthy(&tmp9) { tmp9 } else { py_bool(!py_is(py_dict_get(v_inherited.clone(), py_str_lit("cooldown_seconds"), py_nil()), py_nil())) } }) {
		let _ = py_set_attr(v_group.clone(), "cooldown_seconds", py_index(v_inherited.clone(), py_str_lit("cooldown_seconds")));
		let _ = py_set_attr(v_group.clone(), "cooldown_scope", py_dict_get(v_inherited.clone(), py_str_lit("cooldown_scope"), py_str_lit("user")));
		let _ = py_set_attr(v_group.clone(), "cooldown_rate", py_dict_get(v_inherited.clone(), py_str_lit("cooldown_rate"), py_int(1)));
	}
	v_effective = py_dict_of(vec![py_str_lit("contexts"), py_get_attr(v_group.clone(), "contexts"), py_str_lit("installs"), py_get_attr(v_group.clone(), "installs"), py_str_lit("guild_ids"), py_get_attr(v_group.clone(), "guild_ids"), py_str_lit("guild_only"), py_get_attr(v_group.clone(), "guild_only"), py_str_lit("permissions"), py_builtin("list", &[py_get_attr(v_group.clone(), "permissions")], &py_nil()), py_str_lit("bot_permissions"), py_builtin("list", &[py_get_attr(v_group.clone(), "bot_permissions")], &py_nil()), py_str_lit("bot_owner_only"), py_get_attr(v_group.clone(), "bot_owner_only"), py_str_lit("cooldown_seconds"), py_get_attr(v_group.clone(), "cooldown_seconds"), py_str_lit("cooldown_scope"), py_get_attr(v_group.clone(), "cooldown_scope"), py_str_lit("cooldown_rate"), py_get_attr(v_group.clone(), "cooldown_rate"), py_str_lit("channel_ids"), py_builtin("list", &[py_get_attr(v_group.clone(), "channel_ids")], &py_nil()), py_str_lit("channel_env"), py_get_attr(v_group.clone(), "channel_env")]);
	for tmp10 in py_iter_of(&py_get_attr(v_group.clone(), "commands")) {
		v_command = tmp10;
		let _ = py_set_attr(v_command.clone(), "path", py_bin_op(0, v_path.clone(), py_tuple_of(vec![py_get_attr(v_command.clone(), "name")])));
		if py_truthy(&{ let tmp11 = py_bool(py_is(py_get_attr(v_command.clone(), "contexts"), py_nil())); if !py_truthy(&tmp11) { tmp11 } else { py_bool(!py_is(py_index(v_effective.clone(), py_str_lit("contexts")), py_nil())) } }) {
			let _ = py_set_attr(v_command.clone(), "contexts", py_builtin("list", &[py_index(v_effective.clone(), py_str_lit("contexts"))], &py_nil()));
		}
		if py_truthy(&{ let tmp12 = py_bool(py_is(py_get_attr(v_command.clone(), "installs"), py_nil())); if !py_truthy(&tmp12) { tmp12 } else { py_bool(!py_is(py_index(v_effective.clone(), py_str_lit("installs")), py_nil())) } }) {
			let _ = py_set_attr(v_command.clone(), "installs", py_builtin("list", &[py_index(v_effective.clone(), py_str_lit("installs"))], &py_nil()));
		}
		if py_truthy(&{ let tmp13 = py_unary_op(0, py_get_attr(v_command.clone(), "guild_ids")); if !py_truthy(&tmp13) { tmp13 } else { py_index(v_effective.clone(), py_str_lit("guild_ids")) } }) {
			let _ = py_set_attr(v_command.clone(), "guild_ids", py_builtin("list", &[py_index(v_effective.clone(), py_str_lit("guild_ids"))], &py_nil()));
		}
		if py_truthy(&py_index(v_effective.clone(), py_str_lit("guild_only"))) {
			let _ = py_set_attr(v_command.clone(), "guild_only", py_bool(true));
		}
		for tmp14 in py_iter_of(&py_index(v_effective.clone(), py_str_lit("permissions"))) {
			v_permission = tmp14;
			if py_truthy(&py_bool(!py_in(v_permission.clone(), py_get_attr(v_command.clone(), "permissions")))) {
				let _ = py_append(py_get_attr(v_command.clone(), "permissions"), v_permission.clone());
			}
		}
		for tmp15 in py_iter_of(&py_index(v_effective.clone(), py_str_lit("bot_permissions"))) {
			v_permission = tmp15;
			if py_truthy(&py_bool(!py_in(v_permission.clone(), py_get_attr(v_command.clone(), "bot_permissions")))) {
				let _ = py_append(py_get_attr(v_command.clone(), "bot_permissions"), v_permission.clone());
			}
		}
		if py_truthy(&py_index(v_effective.clone(), py_str_lit("bot_owner_only"))) {
			let _ = py_set_attr(v_command.clone(), "bot_owner_only", py_bool(true));
		}
		if py_truthy(&{ let tmp16 = py_unary_op(0, py_get_attr(v_command.clone(), "channel_ids")); if !py_truthy(&tmp16) { tmp16 } else { py_index(v_effective.clone(), py_str_lit("channel_ids")) } }) {
			let _ = py_set_attr(v_command.clone(), "channel_ids", py_builtin("list", &[py_index(v_effective.clone(), py_str_lit("channel_ids"))], &py_nil()));
		}
		if py_truthy(&{ let tmp17 = py_unary_op(0, py_get_attr(v_command.clone(), "channel_env")); if !py_truthy(&tmp17) { tmp17 } else { py_index(v_effective.clone(), py_str_lit("channel_env")) } }) {
			let _ = py_set_attr(v_command.clone(), "channel_env", py_index(v_effective.clone(), py_str_lit("channel_env")));
		}
		if py_truthy(&{ let tmp18 = py_bool(py_is(py_get_attr(v_command.clone(), "cooldown_seconds"), py_nil())); if !py_truthy(&tmp18) { tmp18 } else { py_bool(!py_is(py_index(v_effective.clone(), py_str_lit("cooldown_seconds")), py_nil())) } }) {
			let _ = py_set_attr(v_command.clone(), "cooldown_seconds", py_index(v_effective.clone(), py_str_lit("cooldown_seconds")));
			let _ = py_set_attr(v_command.clone(), "cooldown_scope", py_index(v_effective.clone(), py_str_lit("cooldown_scope")));
			let _ = py_set_attr(v_command.clone(), "cooldown_rate", py_index(v_effective.clone(), py_str_lit("cooldown_rate")));
		}
	}
	for tmp19 in py_iter_of(&py_get_attr(v_group.clone(), "groups")) {
		v_subgroup = tmp19;
		let _ = fn_commands__resolve_group(py_nil(), &[v_subgroup.clone(), py_bin_op(0, v_path.clone(), py_tuple_of(vec![py_get_attr(v_subgroup.clone(), "name")])), v_effective.clone()], &py_nil());
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_registration_options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_command: PyValue = py_pos(pos, kw, 0, "command", py_missing());
	return py_bin_op(0, {
let tmp2 = py_get_attr(v_command.clone(), "options");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_option = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_option.set(tmp3);
	if !py_truthy(&py_get_attr(v_option.get(), "required")) { continue; }
	tmp1_out.push(v_option.get());
}
py_list_of(tmp1_out)
}, {
let tmp2 = py_get_attr(v_command.clone(), "options");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_option = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_option.set(tmp3);
	if !py_truthy(&py_unary_op(0, py_get_attr(v_option.get(), "required"))) { continue; }
	tmp1_out.push(v_option.get());
}
py_list_of(tmp1_out)
});
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_CooldownTracker___init__(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let _ = py_set_attr(v_self.clone(), "_uses", py_dict_of(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_CooldownTracker_check(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_command: PyValue = py_pos(pos, kw, 0, "command", py_missing());
	let mut v_user_id: PyValue = py_kw(kw, "user_id", py_missing());
	let mut v_guild_id: PyValue = py_kw(kw, "guild_id", py_str_lit(""));
	let mut v_channel_id: PyValue = py_kw(kw, "channel_id", py_str_lit(""));
	let mut v_now: PyValue = py_kw(kw, "now", py_missing());
	let mut v_drop: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_remaining: PyValue = py_nil();
	let mut v_scope: PyValue = py_nil();
	let mut v_scope_id: PyValue = py_nil();
	let mut v_seconds: PyValue = py_nil();
	let mut v_window: PyValue = py_nil();
	v_seconds = py_get_attr(v_command.clone(), "cooldown_seconds");
	if py_truthy(&py_unary_op(0, v_seconds.clone())) {
		return py_float(0.0);
	}
	v_scope = py_get_attr(v_command.clone(), "cooldown_scope");
	if py_truthy(&py_bool(py_eq(v_scope.clone(), py_str_lit("guild")))) {
		v_scope_id = { let tmp1 = v_guild_id.clone(); if py_truthy(&tmp1) { tmp1 } else { {
let mut tmp2 = String::new();
tmp2.push_str("dm:");
py_push_str_of(&mut tmp2, &v_user_id.clone());
py_string(tmp2)
} } };
	} else {
		if py_truthy(&py_bool(py_eq(v_scope.clone(), py_str_lit("channel")))) {
			v_scope_id = { let tmp3 = v_channel_id.clone(); if py_truthy(&tmp3) { tmp3 } else { {
let mut tmp4 = String::new();
tmp4.push_str("dm:");
py_push_str_of(&mut tmp4, &v_user_id.clone());
py_string(tmp4)
} } };
		} else {
			if py_truthy(&py_bool(py_eq(v_scope.clone(), py_str_lit("global")))) {
				v_scope_id = py_str_lit("global");
			} else {
				v_scope_id = v_user_id.clone();
			}
		}
	}
	v_key = {
let mut tmp5 = String::new();
py_push_str_of(&mut tmp5, &py_get_attr(v_command.clone(), "kind"));
tmp5.push_str(":");
py_push_str_of(&mut tmp5, &py_get_attr(v_command.clone(), "qualified_name"));
tmp5.push_str(":");
py_push_str_of(&mut tmp5, &v_scope.clone());
tmp5.push_str(":");
py_push_str_of(&mut tmp5, &v_scope_id.clone());
py_string(tmp5)
};
	v_window = py_dict_get_or(py_get_attr(v_self.clone(), "_uses"), v_key.clone(), || py_list_of(vec![]));
	v_drop = py_int(0);
	while py_truthy(&{ let tmp6 = py_bool(py_compare(v_drop.clone(), py_len(v_window.clone())) < 0); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_compare(py_bin_op(1, v_now.clone(), py_index(v_window.clone(), v_drop.clone())), v_seconds.clone()) >= 0) } }) {
		v_drop = py_aug_op(0, v_drop.clone(), py_int(1));
	}
	if py_truthy(&v_drop.clone()) {
		let _ = py_del_slice(v_window.clone(), py_nil(), v_drop.clone(), py_nil());
	}
	if py_truthy(&py_bool(py_compare(py_len(v_window.clone()), py_builtin("max", &[py_int(1), py_get_attr(v_command.clone(), "cooldown_rate")], &py_nil())) >= 0)) {
		v_remaining = py_bin_op(1, v_seconds.clone(), py_bin_op(1, v_now.clone(), py_index(v_window.clone(), py_int(0))));
		let _ = py_set_index(py_get_attr(v_self.clone(), "_uses"), v_key.clone(), v_window.clone());
		return py_builtin("max", &[v_remaining.clone(), py_float(0.0)], &py_nil());
	}
	let _ = py_append(v_window.clone(), v_now.clone());
	let _ = py_set_index(py_get_attr(v_self.clone(), "_uses"), v_key.clone(), v_window.clone());
	return py_float(0.0);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_CooldownTracker_reset(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let _ = py_clear(py_get_attr(v_self.clone(), "_uses"));
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_cooldown_notice(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_remaining: PyValue = py_pos(pos, kw, 0, "remaining", py_missing());
	let mut v_text: PyValue = py_nil();
	let mut v_wait: PyValue = py_nil();
	v_wait = py_builtin("max", &[py_int(1), py_call(py_module_attr_lit("math", "ceil"), &[v_remaining.clone()], &py_nil())], &py_nil());
	if py_truthy(&py_bool(py_compare(v_wait.clone(), py_int(3600)) >= 0)) {
		v_text = {
let mut tmp1 = String::new();
tmp1.push_str("約");
py_push_str_of(&mut tmp1, &py_call(py_module_attr_lit("math", "ceil"), &[py_bin_op(3, v_wait.clone(), py_int(3600))], &py_nil()));
tmp1.push_str("時間");
py_string(tmp1)
};
	} else {
		if py_truthy(&py_bool(py_compare(v_wait.clone(), py_int(60)) >= 0)) {
			v_text = {
let mut tmp2 = String::new();
tmp2.push_str("約");
py_push_str_of(&mut tmp2, &py_call(py_module_attr_lit("math", "ceil"), &[py_bin_op(3, v_wait.clone(), py_int(60))], &py_nil()));
tmp2.push_str("分");
py_string(tmp2)
};
		} else {
			v_text = {
let mut tmp3 = String::new();
tmp3.push_str("あと");
py_push_str_of(&mut tmp3, &v_wait.clone());
tmp3.push_str("秒");
py_string(tmp3)
};
		}
	}
	return {
let mut tmp4 = String::new();
tmp4.push_str("クールダウン中です。");
py_push_str_of(&mut tmp4, &v_text.clone());
tmp4.push_str("待ってからもう一度試してください。");
py_string(tmp4)
};
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_context_notice(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_command: PyValue = py_pos(pos, kw, 0, "command", py_missing());
	let mut v_context: PyValue = py_kw(kw, "context", py_missing());
	let mut v_install: PyValue = py_kw(kw, "install", py_missing());
	let mut v_guild_id: PyValue = py_kw(kw, "guild_id", py_missing());
	let mut v_installs: PyValue = py_nil();
	v_installs = { if py_truthy(&py_bool(!py_is(py_get_attr(v_command.clone(), "installs"), py_nil()))) { py_get_attr(v_command.clone(), "installs") } else { py_list_of(vec![py_str_lit("guild")]) } };
	if py_truthy(&py_bool(!py_in(v_install.clone(), v_installs.clone()))) {
		if py_truthy(&py_bool(py_eq(v_install.clone(), py_str_lit("user")))) {
			return py_str_lit("このコマンドはユーザーインストールでは使えません。");
		}
		return py_str_lit("このコマンドはサーバーへのインストールでは使えません。");
	}
	if py_truthy(&py_get_attr(v_command.clone(), "guild_ids")) {
		if py_truthy(&{ let tmp1 = py_bool(!py_eq(v_context.clone(), py_str_lit("guild"))); if py_truthy(&tmp1) { tmp1 } else { py_bool(!py_in(v_guild_id.clone(), py_get_attr(v_command.clone(), "guild_ids"))) } }) {
			return py_str_lit("このコマンドはこのサーバーでは使えません。");
		}
		return py_nil();
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_command.clone(), "contexts"), py_nil()))) {
		if py_truthy(&py_bool(!py_in(v_context.clone(), py_get_attr(v_command.clone(), "contexts")))) {
			if py_truthy(&py_bool(py_eq(v_context.clone(), py_str_lit("guild")))) {
				return py_str_lit("このコマンドはサーバー内では使えません。");
			}
			return py_str_lit("このコマンドはサーバー内だけで使えます。");
		}
	} else {
		if py_truthy(&{ let tmp2 = py_get_attr(v_command.clone(), "guild_only"); if !py_truthy(&tmp2) { tmp2 } else { py_bool(!py_eq(v_context.clone(), py_str_lit("guild"))) } }) {
			return py_str_lit("このコマンドはサーバー内だけで使えます。");
		}
	}
	return py_nil();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_channel_restriction_ids(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
	let mut v_program: PyValue = py_pos(pos, kw, 1, "program", py_missing());
	let mut v_environ: PyValue = py_pos(pos, kw, 2, "environ", py_missing());
	let v_shared_store = PyCell::new(py_pos(pos, kw, 3, "shared_store", py_nil()));
	let mut v_bot: PyValue = py_nil();
	let mut v_effective_env_list: PyValue = py_nil();
	let mut v_env_value: PyValue = py_nil();
	let mut v_ids: PyValue = py_nil();
	let mut v_override_env_names: PyValue = py_nil();
	let mut v_parse_env_list: PyValue = py_nil();
	let mut v_raw: PyValue = py_nil();
	let v_state = PyCell::new(py_nil());
	if py_truthy(&{ let tmp1 = py_unary_op(0, py_get_attr(v_command.get(), "channel_ids")); if !py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, py_get_attr(v_command.get(), "channel_env")) } }) {
		return py_nil();
	}
	if py_truthy(&py_get_attr(v_command.get(), "channel_env")) {
		v_effective_env_list = py_func("effective_env_list", fn_env_config_effective_env_list);
		v_env_value = py_func("env_value", fn_env_config_env_value);
		v_override_env_names = py_func("override_env_names", fn_env_config_override_env_names);
		v_parse_env_list = py_func("parse_env_list", fn_env_config_parse_env_list);
		v_raw = py_call(v_env_value.clone(), &[v_program.clone(), py_get_attr(v_command.get(), "channel_env"), v_environ.clone()], &py_nil());
		if py_truthy(&{ let tmp2 = py_bool(!py_is(v_raw.clone(), py_nil())); if !py_truthy(&tmp2) { tmp2 } else { py_strip(v_raw.clone(), py_nil(), 0) } }) {
			v_ids = py_call(v_parse_env_list.clone(), &[v_raw.clone()], &py_nil());
			v_bot = py_get_attr(v_program.clone(), "bot");
			if py_truthy(&{ let tmp3 = py_bool(!py_is(v_bot.clone(), py_nil())); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(py_in(py_get_attr(v_command.get(), "channel_env"), py_call(v_override_env_names.clone(), &[v_program.clone()], &py_nil()))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(!py_is(v_shared_store.get(), py_nil())) } } } }) {
				let tmp5_v_command = v_command.clone();
				let tmp6_v_shared_store = v_shared_store.clone();
				let tmp7_v_state = v_state.clone();
				let tmp8_v_state = v_state.clone();
				let (tmp9, tmp10) = py_try(
					move || -> (String, PyValue) {
	let v_command = tmp5_v_command;
	let v_shared_store = tmp6_v_shared_store;
	let v_state = tmp7_v_state;
	v_state.set(py_call(py_get_attr(v_shared_store.get(), "get_env_override"), &[py_get_attr(v_command.get(), "channel_env")], &py_nil()));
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
					if py_truthy(&py_dict_get(v_state.get(), py_str_lit("has_set"), py_nil())) {
						v_ids = py_call(v_parse_env_list.clone(), &[py_to_str_value(py_dict_get(v_state.get(), py_str_lit("set"), py_str_lit("")))], &py_nil());
					}
					v_ids = py_call(v_effective_env_list.clone(), &[v_ids.clone(), v_state.get()], &py_nil());
				}
			}
			return {
let tmp2 = v_ids.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_item = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_item.set(tmp3);
	if !py_truthy(&py_str_pred(v_item.get(), 0)) { continue; }
	tmp1_out.push(v_item.get());
}
py_list_of(tmp1_out)
};
		}
		if py_truthy(&py_unary_op(0, py_get_attr(v_command.get(), "channel_ids"))) {
			return py_list_of(vec![]);
		}
	}
	return py_builtin("list", &[py_get_attr(v_command.get(), "channel_ids")], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_channel_notice(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_command: PyValue = py_pos(pos, kw, 0, "command", py_missing());
	let mut v_program: PyValue = py_pos(pos, kw, 1, "program", py_missing());
	let mut v_environ: PyValue = py_pos(pos, kw, 2, "environ", py_missing());
	let mut v_channel_id: PyValue = py_pos(pos, kw, 3, "channel_id", py_missing());
	let mut v_shared_store: PyValue = py_pos(pos, kw, 4, "shared_store", py_nil());
	let mut v_allowed: PyValue = py_nil();
	v_allowed = fn_commands_channel_restriction_ids(py_nil(), &[v_command.clone(), v_program.clone(), v_environ.clone(), v_shared_store.clone()], &py_nil());
	if py_truthy(&py_bool(py_is(v_allowed.clone(), py_nil()))) {
		return py_nil();
	}
	if py_truthy(&py_bool(py_in(py_to_str_value({ let tmp1 = v_channel_id.clone(); if py_truthy(&tmp1) { tmp1 } else { py_str_lit("") } }), v_allowed.clone()))) {
		return py_nil();
	}
	return G_COMMANDS_CHANNEL_NOTICE.with(|c| c.borrow().clone());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_sync_plan(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_bot: PyValue = py_nil();
	let v_command = PyCell::new(py_nil());
	let mut v_global_names: PyValue = py_nil();
	let mut v_group: PyValue = py_nil();
	let mut v_guild_id: PyValue = py_nil();
	let mut v_guild_ids: PyValue = py_nil();
	let mut v_guild_names: PyValue = py_nil();
	let v_label = PyCell::new(py_nil());
	let mut v_mode: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_top_level: PyValue = py_nil();
	let _ = fn_commands_resolve_commands(py_nil(), &[v_program.clone()], &py_nil());
	v_bot = py_get_attr(v_program.clone(), "bot");
	v_mode = { if py_truthy(&v_bot.clone()) { py_get_attr(v_bot.clone(), "sync_mode") } else { py_str_lit("global") } };
	v_global_names = py_list_of(vec![]);
	v_guild_names = py_dict_of(vec![]);
	v_label.set({
py_func_closure("label", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_command: PyValue = py_pos(pos, kw, 0, "command", py_missing());
if py_truthy(&py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("context_user")))) {
	return {
let mut tmp1 = String::new();
tmp1.push_str("user:");
py_push_str_of(&mut tmp1, &py_get_attr(v_command.clone(), "name"));
py_string(tmp1)
};
}
if py_truthy(&py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("context_message")))) {
	return {
let mut tmp2 = String::new();
tmp2.push_str("message:");
py_push_str_of(&mut tmp2, &py_get_attr(v_command.clone(), "name"));
py_string(tmp2)
};
}
return py_bin_op(0, py_str_lit("/"), py_get_attr(v_command.clone(), "qualified_name"));
}))
});
	v_top_level = py_list_of(vec![]);
	for tmp1 in py_iter_of(&py_get_attr(v_program.clone(), "commands")) {
		v_command.set(tmp1);
		let _ = py_append(v_top_level.clone(), py_tuple_of(vec![py_call(v_label.get(), &[v_command.get()], &py_nil()), py_get_attr(v_command.get(), "guild_ids")]));
	}
	for tmp2 in py_iter_of(&py_get_attr(v_program.clone(), "command_groups")) {
		v_group = tmp2;
		let _ = py_append(v_top_level.clone(), py_tuple_of(vec![py_bin_op(0, py_str_lit("/"), py_get_attr(v_group.clone(), "name")), py_get_attr(v_group.clone(), "guild_ids")]));
	}
	for tmp3 in py_iter_of(&py_get_attr(v_program.clone(), "context_menus")) {
		v_command.set(tmp3);
		let _ = py_append(v_top_level.clone(), py_tuple_of(vec![py_call(v_label.get(), &[v_command.get()], &py_nil()), py_get_attr(v_command.get(), "guild_ids")]));
	}
	for tmp4 in py_iter_of(&v_top_level.clone()) {
		let tmp5 = py_unpack(tmp4, 2);
		v_name = tmp5[0].clone();
		v_guild_ids = tmp5[1].clone();
		if py_truthy(&v_guild_ids.clone()) {
			for tmp6 in py_iter_of(&v_guild_ids.clone()) {
				v_guild_id = tmp6;
				let _ = py_append(py_set_default_or(v_guild_names.clone(), v_guild_id.clone(), || py_list_of(vec![])), v_name.clone());
			}
		} else {
			if py_truthy(&{ let tmp7 = py_bool(py_eq(v_mode.clone(), py_str_lit("guilds"))); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = v_bot.clone(); if !py_truthy(&tmp8) { tmp8 } else { py_get_attr(v_bot.clone(), "sync_guild_ids") } } } }) {
				for tmp9 in py_iter_of(&py_get_attr(v_bot.clone(), "sync_guild_ids")) {
					v_guild_id = tmp9;
					let _ = py_append(py_set_default_or(v_guild_names.clone(), v_guild_id.clone(), || py_list_of(vec![])), v_name.clone());
				}
			} else {
				let _ = py_append(v_global_names.clone(), v_name.clone());
			}
		}
	}
	return py_dict_of(vec![py_str_lit("mode"), v_mode.clone(), py_str_lit("global"), v_global_names.clone(), py_str_lit("guilds"), v_guild_names.clone()]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_registered_names(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_guild_id: PyValue = py_pos(pos, kw, 1, "guild_id", py_nil());
	let mut v_plan: PyValue = py_nil();
	v_plan = fn_commands_sync_plan(py_nil(), &[v_program.clone()], &py_nil());
	if py_truthy(&py_bool(py_is(v_guild_id.clone(), py_nil()))) {
		return py_builtin("list", &[py_index(v_plan.clone(), py_str_lit("global"))], &py_nil());
	}
	return py_builtin("list", &[py_dict_get_or(py_index(v_plan.clone(), py_str_lit("guilds")), v_guild_id.clone(), || py_list_of(vec![]))], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_split_prefix_args(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_text = PyCell::new(py_pos(pos, kw, 0, "text", py_missing()));
	let tmp1_v_text = v_text.clone();
	let (tmp2, tmp3) = py_try(
		move || -> (String, PyValue) {
	let v_text = tmp1_v_text;
	return ("return".to_string(), py_call(py_module_attr_lit("shlex", "split"), &[v_text.get()], &py_nil()));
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

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_usage_text(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_command: PyValue = py_pos(pos, kw, 0, "command", py_missing());
	let mut v_prefix: PyValue = py_pos(pos, kw, 1, "prefix", py_missing());
	let mut v_option: PyValue = py_nil();
	let mut v_parts: PyValue = py_nil();
	let mut v_shown: PyValue = py_nil();
	v_parts = py_list_of(vec![{
let mut tmp1 = String::new();
py_push_str_of(&mut tmp1, &v_prefix.clone());
py_push_str_of(&mut tmp1, &py_get_attr(v_command.clone(), "name"));
py_string(tmp1)
}]);
	for tmp2 in py_iter_of(&py_get_attr(v_command.clone(), "options")) {
		v_option = tmp2;
		v_shown = {
let mut tmp3 = String::new();
tmp3.push_str("<");
py_push_str_of(&mut tmp3, &py_get_attr(v_option.clone(), "name"));
tmp3.push_str(">");
py_string(tmp3)
};
		if py_truthy(&py_get_attr(v_option.clone(), "choices")) {
			v_shown = py_bin_op(0, py_bin_op(0, py_str_lit("<"), py_join(py_str_lit("|"), {
let tmp2 = py_get_attr(v_option.clone(), "choices");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_choice = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_choice.set(tmp3);
	tmp1_out.push(py_to_str_value(py_get_attr(v_choice.get(), "value")));
}
py_list_of(tmp1_out)
})), py_str_lit(">"));
		}
		let _ = py_append(v_parts.clone(), { if py_truthy(&py_get_attr(v_option.clone(), "required")) { v_shown.clone() } else { {
let mut tmp4 = String::new();
tmp4.push_str("[");
py_push_str_of(&mut tmp4, &py_slice(v_shown.clone(), py_int(1), py_unary_op(1, py_int(1)), py_nil()));
tmp4.push_str("]");
py_string(tmp4)
} } });
	}
	return py_join(py_str_lit(" "), v_parts.clone());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_commands_normalize_autocomplete(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_values: PyValue = py_pos(pos, kw, 0, "values", py_missing());
	let mut v_option: PyValue = py_pos(pos, kw, 1, "option", py_missing());
	let mut v_SabaError: PyValue = py_nil();
	let mut v_choices: PyValue = py_nil();
	let mut v_item: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_shown: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_SabaError = py_class_value("SabaError");
	if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_values.clone(), &["list"])))) {
		return py_raise_value(py_call(v_SabaError.clone(), &[py_str_lit("autocomplete の関数はリストを返してください（例: return [\"apple\", \"banana\"]）。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
	}
	v_choices = py_list_of(vec![]);
	for tmp1 in py_iter_of(&py_slice(v_values.clone(), py_nil(), py_int(25), py_nil())) {
		v_item = tmp1;
		if py_truthy(&py_bool(py_is_instance_named(v_item.clone(), &["dict"]))) {
			v_name = py_dict_get(v_item.clone(), py_str_lit("name"), py_nil());
			v_value = py_dict_get(v_item.clone(), py_str_lit("value"), v_name.clone());
		} else {
			v_name = v_item.clone();
			v_value = v_item.clone();
		}
		if py_truthy(&py_bool(py_in_strs(py_get_attr(v_option.clone(), "type_name"), &["number", "integer"]))) {
			if py_truthy(&{ let tmp2 = py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["int", "float"]))); if py_truthy(&tmp2) { tmp2 } else { py_bool(py_is_instance_named(v_value.clone(), &["bool"])) } }) {
				return py_raise_value(py_call(v_SabaError.clone(), &[py_str_lit("autocomplete の候補は数値にしてください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
			}
			if py_truthy(&py_bool(py_eq(py_get_attr(v_option.clone(), "type_name"), py_str_lit("integer")))) {
				if py_truthy(&py_unary_op(0, py_is_integer(py_builtin("float", &[v_value.clone()], &py_nil())))) {
					return py_raise_value(py_call(v_SabaError.clone(), &[py_str_lit("autocomplete の候補は整数にしてください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
				}
				v_value = py_builtin("int", &[v_value.clone()], &py_nil());
			}
			v_shown = py_to_str_value(v_name.clone());
		} else {
			if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["str"])))) {
				return py_raise_value(py_call(v_SabaError.clone(), &[py_str_lit("autocomplete の候補は文字列にしてください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
			}
			v_shown = py_to_str_value(v_name.clone());
			if py_truthy(&py_bool(py_compare(py_len(v_value.clone()), py_int(100)) > 0)) {
				return py_raise_value(py_call(v_SabaError.clone(), &[py_str_lit("autocomplete の候補は100文字以内にしてください。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
			}
		}
		if py_truthy(&py_unary_op(0, py_strip(v_shown.clone(), py_nil(), 0))) {
			return py_raise_value(py_call(v_SabaError.clone(), &[py_str_lit("autocomplete の候補名が空です。"), py_get_attr(v_option.clone(), "line")], &py_nil()));
		}
		let _ = py_append(v_choices.clone(), py_dict_of(vec![py_str_lit("name"), py_slice(v_shown.clone(), py_nil(), py_int(100), py_nil()), py_str_lit("value"), v_value.clone()]));
	}
	return v_choices.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn py_init_commands() {
	let _ = py_register_class("CooldownTracker", py_class("CooldownTracker", vec![("__init__", py_func("__init__", fn_commands_CooldownTracker___init__)), ("check", py_func("check", fn_commands_CooldownTracker_check)), ("reset", py_func("reset", fn_commands_CooldownTracker_reset))]));
	G_COMMANDS_LOCALES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("en-US"), py_str_lit("en-GB"), py_str_lit("bg"), py_str_lit("zh-CN"), py_str_lit("zh-TW"), py_str_lit("hr"), py_str_lit("cs"), py_str_lit("da"), py_str_lit("nl"), py_str_lit("fi"), py_str_lit("fr"), py_str_lit("de"), py_str_lit("el"), py_str_lit("hi"), py_str_lit("hu"), py_str_lit("id"), py_str_lit("it"), py_str_lit("ja"), py_str_lit("ko"), py_str_lit("lt"), py_str_lit("no"), py_str_lit("pl"), py_str_lit("pt-BR"), py_str_lit("ro"), py_str_lit("ru"), py_str_lit("es-ES"), py_str_lit("es-419"), py_str_lit("sv-SE"), py_str_lit("th"), py_str_lit("tr"), py_str_lit("uk"), py_str_lit("vi")]));
	G_COMMANDS_PERMISSION_NAMES.with(|c| *c.borrow_mut() = py_dict_of(vec![py_str_lit("create_instant_invite"), py_str_lit("招待の作成"), py_str_lit("kick_members"), py_str_lit("メンバーをキック"), py_str_lit("ban_members"), py_str_lit("メンバーをBAN"), py_str_lit("administrator"), py_str_lit("管理者"), py_str_lit("manage_channels"), py_str_lit("チャンネルの管理"), py_str_lit("manage_guild"), py_str_lit("サーバーの管理"), py_str_lit("add_reactions"), py_str_lit("リアクションの追加"), py_str_lit("view_audit_log"), py_str_lit("監査ログの閲覧"), py_str_lit("priority_speaker"), py_str_lit("優先スピーカー"), py_str_lit("stream"), py_str_lit("配信"), py_str_lit("view_channel"), py_str_lit("チャンネルの閲覧"), py_str_lit("send_messages"), py_str_lit("メッセージの送信"), py_str_lit("send_tts_messages"), py_str_lit("TTSメッセージの送信"), py_str_lit("manage_messages"), py_str_lit("メッセージの管理"), py_str_lit("embed_links"), py_str_lit("リンクの埋め込み"), py_str_lit("attach_files"), py_str_lit("ファイルの添付"), py_str_lit("read_message_history"), py_str_lit("メッセージ履歴の閲覧"), py_str_lit("mention_everyone"), py_str_lit("everyone のメンション"), py_str_lit("use_external_emojis"), py_str_lit("外部絵文字の使用"), py_str_lit("view_guild_insights"), py_str_lit("サーバーインサイトの閲覧"), py_str_lit("connect"), py_str_lit("ボイスチャンネルへの接続"), py_str_lit("speak"), py_str_lit("ボイスチャンネルでの発言"), py_str_lit("mute_members"), py_str_lit("メンバーのミュート"), py_str_lit("deafen_members"), py_str_lit("メンバーのスピーカーミュート"), py_str_lit("move_members"), py_str_lit("メンバーの移動"), py_str_lit("use_voice_activation"), py_str_lit("音声検出の使用"), py_str_lit("change_nickname"), py_str_lit("ニックネームの変更"), py_str_lit("manage_nicknames"), py_str_lit("ニックネームの管理"), py_str_lit("manage_roles"), py_str_lit("ロールの管理"), py_str_lit("manage_webhooks"), py_str_lit("Webhookの管理"), py_str_lit("manage_emojis_and_stickers"), py_str_lit("絵文字・ステッカーの管理"), py_str_lit("use_application_commands"), py_str_lit("アプリコマンドの使用"), py_str_lit("request_to_speak"), py_str_lit("スピーカー希望"), py_str_lit("manage_events"), py_str_lit("イベントの管理"), py_str_lit("manage_threads"), py_str_lit("スレッドの管理"), py_str_lit("create_public_threads"), py_str_lit("公開スレッドの作成"), py_str_lit("create_private_threads"), py_str_lit("プライベートスレッドの作成"), py_str_lit("use_external_stickers"), py_str_lit("外部ステッカーの使用"), py_str_lit("send_messages_in_threads"), py_str_lit("スレッドでの送信"), py_str_lit("use_embedded_activities"), py_str_lit("アクティビティの使用"), py_str_lit("moderate_members"), py_str_lit("メンバーをタイムアウト"), py_str_lit("use_soundboard"), py_str_lit("サウンドボードの使用"), py_str_lit("create_events"), py_str_lit("イベントの作成"), py_str_lit("send_voice_messages"), py_str_lit("ボイスメッセージの送信"), py_str_lit("send_polls"), py_str_lit("投票の作成"), py_str_lit("use_external_apps"), py_str_lit("外部アプリの使用"), py_str_lit("create_expressions"), py_str_lit("絵文字・ステッカー・サウンドの作成"), py_str_lit("manage_expressions"), py_str_lit("絵文字・ステッカー・サウンドの管理"), py_str_lit("use_external_sounds"), py_str_lit("外部サウンドボードの使用"), py_str_lit("pin_messages"), py_str_lit("メッセージのピン留め"), py_str_lit("bypass_slowmode"), py_str_lit("スローモードの回避"), py_str_lit("manage_permissions"), py_str_lit("権限の管理"), py_str_lit("set_voice_channel_status"), py_str_lit("ボイスチャンネル状態の設定"), py_str_lit("create_polls"), py_str_lit("投票の作成")]));
	G_COMMANDS_THREAD_AUTO_ARCHIVE_MINUTES.with(|c| *c.borrow_mut() = py_set_of(vec![py_int(60), py_int(1440), py_int(4320), py_int(10080)]));
	G_COMMANDS_STAGE_PRIVACY_LEVELS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("guild_only")]));
	G_COMMANDS_SCHEDULED_EVENT_ENTITY_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("voice"), py_str_lit("stage_instance"), py_str_lit("external")]));
	G_COMMANDS_SCHEDULED_EVENT_PRIVACY_LEVELS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("guild_only")]));
	G_COMMANDS_AUTOMOD_EVENT_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("message_send"), py_str_lit("member_update")]));
	G_COMMANDS_AUTOMOD_TRIGGER_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("keyword"), py_str_lit("spam"), py_str_lit("keyword_preset"), py_str_lit("mention_spam"), py_str_lit("member_profile"), py_str_lit("harmful_link")]));
	G_COMMANDS_AUTOMOD_ACTION_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("block_message"), py_str_lit("send_alert_message"), py_str_lit("timeout"), py_str_lit("block_member_interactions")]));
	G_COMMANDS_AUTOMOD_PRESETS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("profanity"), py_str_lit("sexual_content"), py_str_lit("slurs")]));
	G_COMMANDS_AUDIT_LOG_ACTIONS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("app_command_permission_update"), py_str_lit("automod_block_message"), py_str_lit("automod_flag_message"), py_str_lit("automod_quarantine_user"), py_str_lit("automod_rule_create"), py_str_lit("automod_rule_delete"), py_str_lit("automod_rule_update"), py_str_lit("automod_timeout_member"), py_str_lit("ban"), py_str_lit("bot_add"), py_str_lit("channel_create"), py_str_lit("channel_delete"), py_str_lit("channel_update"), py_str_lit("creator_monetization_request_created"), py_str_lit("creator_monetization_terms_accepted"), py_str_lit("emoji_create"), py_str_lit("emoji_delete"), py_str_lit("emoji_update"), py_str_lit("guild_update"), py_str_lit("home_settings_create"), py_str_lit("home_settings_update"), py_str_lit("integration_create"), py_str_lit("integration_delete"), py_str_lit("integration_update"), py_str_lit("invite_create"), py_str_lit("invite_delete"), py_str_lit("invite_update"), py_str_lit("kick"), py_str_lit("member_disconnect"), py_str_lit("member_move"), py_str_lit("member_prune"), py_str_lit("member_role_update"), py_str_lit("member_update"), py_str_lit("message_bulk_delete"), py_str_lit("message_delete"), py_str_lit("message_pin"), py_str_lit("message_unpin"), py_str_lit("onboarding_create"), py_str_lit("onboarding_prompt_create"), py_str_lit("onboarding_prompt_delete"), py_str_lit("onboarding_prompt_update"), py_str_lit("onboarding_update"), py_str_lit("overwrite_create"), py_str_lit("overwrite_delete"), py_str_lit("overwrite_update"), py_str_lit("role_create"), py_str_lit("role_delete"), py_str_lit("role_update"), py_str_lit("scheduled_event_create"), py_str_lit("scheduled_event_delete"), py_str_lit("scheduled_event_update"), py_str_lit("soundboard_sound_create"), py_str_lit("soundboard_sound_delete"), py_str_lit("soundboard_sound_update"), py_str_lit("stage_instance_create"), py_str_lit("stage_instance_delete"), py_str_lit("stage_instance_update"), py_str_lit("sticker_create"), py_str_lit("sticker_delete"), py_str_lit("sticker_update"), py_str_lit("thread_create"), py_str_lit("thread_delete"), py_str_lit("thread_update"), py_str_lit("unban"), py_str_lit("webhook_create"), py_str_lit("webhook_delete"), py_str_lit("webhook_update")]));
	G_COMMANDS_GUILD_VERIFICATION_LEVELS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("none"), py_str_lit("low"), py_str_lit("medium"), py_str_lit("high"), py_str_lit("highest")]));
	G_COMMANDS_GUILD_NOTIFICATION_LEVELS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("all_messages"), py_str_lit("only_mentions")]));
	G_COMMANDS_GUILD_CONTENT_FILTERS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("disabled"), py_str_lit("no_role"), py_str_lit("all_members")]));
	G_COMMANDS_SYSTEM_CHANNEL_FLAGS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("join_notifications"), py_str_lit("premium_subscriptions"), py_str_lit("guild_reminder_notifications"), py_str_lit("join_notification_replies"), py_str_lit("role_subscription_purchase_notifications"), py_str_lit("role_subscription_purchase_notification_replies")]));
	G_COMMANDS_FORUM_SORT_ORDERS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("latest_activity"), py_str_lit("creation_date")]));
	G_COMMANDS_FORUM_LAYOUTS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("not_set"), py_str_lit("list_view"), py_str_lit("gallery_view")]));
	G_COMMANDS_PRESENCE_STATUSES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("online"), py_str_lit("idle"), py_str_lit("dnd"), py_str_lit("invisible"), py_str_lit("offline")]));
	G_COMMANDS_ACTIVITY_TYPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("playing"), py_str_lit("streaming"), py_str_lit("listening"), py_str_lit("watching"), py_str_lit("competing"), py_str_lit("custom"), py_str_lit("none")]));
	G_COMMANDS_CONTEXT_NAMES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("guild"), py_str_lit("bot_dm"), py_str_lit("private_channel")]));
	G_COMMANDS_INSTALL_NAMES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("guild"), py_str_lit("user")]));
	G_COMMANDS_COOLDOWN_SCOPES.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("user"), py_str_lit("guild"), py_str_lit("channel"), py_str_lit("global")]));
	G_COMMANDS__GUILD_ID.with(|c| *c.borrow_mut() = py_call(py_module_attr_lit("re", "compile"), &[py_str_lit("^[0-9]{17,20}$")], &py_nil()));
	G_COMMANDS_CHANNEL_NOTICE.with(|c| *c.borrow_mut() = py_str_lit("このコマンドは決められたチャンネルでだけ使えます。"));
}
