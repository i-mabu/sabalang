// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/commands.py と同じ手順。手で直さず
// 💡 runtimes/go/gen/compiler_gen.py で再生成すること
package main

var g_commands_ACTIVITY_TYPES interface{}
var g_commands_AUDIT_LOG_ACTIONS interface{}
var g_commands_AUTOMOD_ACTION_TYPES interface{}
var g_commands_AUTOMOD_EVENT_TYPES interface{}
var g_commands_AUTOMOD_PRESETS interface{}
var g_commands_AUTOMOD_TRIGGER_TYPES interface{}
var g_commands_CHANNEL_NOTICE interface{}
var g_commands_CONTEXT_NAMES interface{}
var g_commands_COOLDOWN_SCOPES interface{}
var g_commands_FORUM_LAYOUTS interface{}
var g_commands_FORUM_SORT_ORDERS interface{}
var g_commands_GUILD_CONTENT_FILTERS interface{}
var g_commands_GUILD_NOTIFICATION_LEVELS interface{}
var g_commands_GUILD_VERIFICATION_LEVELS interface{}
var g_commands_INSTALL_NAMES interface{}
var g_commands_LOCALES interface{}
var g_commands_PERMISSION_NAMES interface{}
var g_commands_PRESENCE_STATUSES interface{}
var g_commands_SCHEDULED_EVENT_ENTITY_TYPES interface{}
var g_commands_SCHEDULED_EVENT_PRIVACY_LEVELS interface{}
var g_commands_STAGE_PRIVACY_LEVELS interface{}
var g_commands_SYSTEM_CHANNEL_FLAGS interface{}
var g_commands_THREAD_AUTO_ARCHIVE_MINUTES interface{}
var g_commands__GUILD_ID interface{}

func fn_commands_is_guild_id(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_text := pyPos(pos, kw, 0, "text", pyMissing)
	_ = v_text
	return pyTruthy(pyCall(pyGetAttr(g_commands__GUILD_ID, "match"), []interface{}{v_text}, pyKwDict()))
}

func fn_commands_resolve_commands(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_program := pyPos(pos, kw, 0, "program", pyMissing)
	_ = v_program
	var v_command interface{}
	_ = v_command
	var v_group interface{}
	_ = v_group
	for _, tmp1 := range pyIter(pyGetAttr(v_program, "commands")) {
		v_command = tmp1
		if pyTruthy(pyUnaryOp("not", pyGetAttr(v_command, "path"))) {
			tmp2 := pyTupleOf(pyGetAttr(v_command, "name"))
			pySetAttr(v_command, "path", tmp2)
		}
	}
	for _, tmp3 := range pyIter(pyGetAttr(v_program, "command_groups")) {
		v_group = tmp3
		_ = fn_commands__resolve_group(nil, []interface{}{v_group, pyTupleOf(pyGetAttr(v_group, "name")), pyDictOf()}, pyKwDict())
	}
	return nil
}

func fn_commands__resolve_group(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_group := pyPos(pos, kw, 0, "group", pyMissing)
	_ = v_group
	v_path := pyPos(pos, kw, 1, "path", pyMissing)
	_ = v_path
	v_inherited := pyPos(pos, kw, 2, "inherited", pyMissing)
	_ = v_inherited
	var v_command interface{}
	_ = v_command
	var v_effective interface{}
	_ = v_effective
	var v_permission interface{}
	_ = v_permission
	var v_subgroup interface{}
	_ = v_subgroup
	tmp1 := v_path
	pySetAttr(v_group, "path", tmp1)
	if pyTruthy(func() interface{} {
		tmp2 := (pyIs(pyGetAttr(v_group, "contexts"), nil))
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := (!pyIs(pyDictGet(v_inherited, "contexts", nil), nil))
		return tmp3
	}()) {
		tmp4 := pyBuiltin("list", []interface{}{pyIndex(v_inherited, "contexts")}, pyKwDict())
		pySetAttr(v_group, "contexts", tmp4)
	}
	if pyTruthy(func() interface{} {
		tmp5 := (pyIs(pyGetAttr(v_group, "installs"), nil))
		if !pyTruthy(tmp5) {
			return tmp5
		}
		tmp6 := (!pyIs(pyDictGet(v_inherited, "installs", nil), nil))
		return tmp6
	}()) {
		tmp7 := pyBuiltin("list", []interface{}{pyIndex(v_inherited, "installs")}, pyKwDict())
		pySetAttr(v_group, "installs", tmp7)
	}
	if pyTruthy(func() interface{} {
		tmp8 := pyUnaryOp("not", pyGetAttr(v_group, "guild_ids"))
		if !pyTruthy(tmp8) {
			return tmp8
		}
		tmp9 := pyDictGet(v_inherited, "guild_ids", nil)
		return tmp9
	}()) {
		tmp10 := pyBuiltin("list", []interface{}{pyIndex(v_inherited, "guild_ids")}, pyKwDict())
		pySetAttr(v_group, "guild_ids", tmp10)
	}
	if pyTruthy(func() interface{} {
		tmp11 := (pyIs(pyGetAttr(v_group, "guild_only"), false))
		if !pyTruthy(tmp11) {
			return tmp11
		}
		tmp12 := pyDictGet(v_inherited, "guild_only", nil)
		return tmp12
	}()) {
		tmp13 := true
		pySetAttr(v_group, "guild_only", tmp13)
	}
	for _, tmp14 := range pyIter(pyDictGet(v_inherited, "permissions", pyListOf())) {
		v_permission = tmp14
		if pyTruthy((!pyIn(v_permission, pyGetAttr(v_group, "permissions")))) {
			_ = pyAppend(pyGetAttr(v_group, "permissions"), v_permission)
		}
	}
	for _, tmp15 := range pyIter(pyDictGet(v_inherited, "bot_permissions", pyListOf())) {
		v_permission = tmp15
		if pyTruthy((!pyIn(v_permission, pyGetAttr(v_group, "bot_permissions")))) {
			_ = pyAppend(pyGetAttr(v_group, "bot_permissions"), v_permission)
		}
	}
	if pyTruthy(pyDictGet(v_inherited, "bot_owner_only", nil)) {
		tmp16 := true
		pySetAttr(v_group, "bot_owner_only", tmp16)
	}
	if pyTruthy(func() interface{} {
		tmp17 := pyUnaryOp("not", pyGetAttr(v_group, "channel_ids"))
		if !pyTruthy(tmp17) {
			return tmp17
		}
		tmp18 := pyDictGet(v_inherited, "channel_ids", nil)
		return tmp18
	}()) {
		tmp19 := pyBuiltin("list", []interface{}{pyIndex(v_inherited, "channel_ids")}, pyKwDict())
		pySetAttr(v_group, "channel_ids", tmp19)
	}
	if pyTruthy(func() interface{} {
		tmp20 := pyUnaryOp("not", pyGetAttr(v_group, "channel_env"))
		if !pyTruthy(tmp20) {
			return tmp20
		}
		tmp21 := pyDictGet(v_inherited, "channel_env", nil)
		return tmp21
	}()) {
		tmp22 := pyIndex(v_inherited, "channel_env")
		pySetAttr(v_group, "channel_env", tmp22)
	}
	if pyTruthy(func() interface{} {
		tmp23 := (pyIs(pyGetAttr(v_group, "cooldown_seconds"), nil))
		if !pyTruthy(tmp23) {
			return tmp23
		}
		tmp24 := (!pyIs(pyDictGet(v_inherited, "cooldown_seconds", nil), nil))
		return tmp24
	}()) {
		tmp25 := pyIndex(v_inherited, "cooldown_seconds")
		pySetAttr(v_group, "cooldown_seconds", tmp25)
		tmp26 := pyDictGet(v_inherited, "cooldown_scope", "user")
		pySetAttr(v_group, "cooldown_scope", tmp26)
		tmp27 := pyDictGet(v_inherited, "cooldown_rate", int64(1))
		pySetAttr(v_group, "cooldown_rate", tmp27)
	}
	v_effective = pyDictOf("contexts", pyGetAttr(v_group, "contexts"), "installs", pyGetAttr(v_group, "installs"), "guild_ids", pyGetAttr(v_group, "guild_ids"), "guild_only", pyGetAttr(v_group, "guild_only"), "permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_group, "permissions")}, pyKwDict()), "bot_permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_group, "bot_permissions")}, pyKwDict()), "bot_owner_only", pyGetAttr(v_group, "bot_owner_only"), "cooldown_seconds", pyGetAttr(v_group, "cooldown_seconds"), "cooldown_scope", pyGetAttr(v_group, "cooldown_scope"), "cooldown_rate", pyGetAttr(v_group, "cooldown_rate"), "channel_ids", pyBuiltin("list", []interface{}{pyGetAttr(v_group, "channel_ids")}, pyKwDict()), "channel_env", pyGetAttr(v_group, "channel_env"))
	for _, tmp28 := range pyIter(pyGetAttr(v_group, "commands")) {
		v_command = tmp28
		tmp29 := pyBinOp("+", v_path, pyTupleOf(pyGetAttr(v_command, "name")))
		pySetAttr(v_command, "path", tmp29)
		if pyTruthy(func() interface{} {
			tmp30 := (pyIs(pyGetAttr(v_command, "contexts"), nil))
			if !pyTruthy(tmp30) {
				return tmp30
			}
			tmp31 := (!pyIs(pyIndex(v_effective, "contexts"), nil))
			return tmp31
		}()) {
			tmp32 := pyBuiltin("list", []interface{}{pyIndex(v_effective, "contexts")}, pyKwDict())
			pySetAttr(v_command, "contexts", tmp32)
		}
		if pyTruthy(func() interface{} {
			tmp33 := (pyIs(pyGetAttr(v_command, "installs"), nil))
			if !pyTruthy(tmp33) {
				return tmp33
			}
			tmp34 := (!pyIs(pyIndex(v_effective, "installs"), nil))
			return tmp34
		}()) {
			tmp35 := pyBuiltin("list", []interface{}{pyIndex(v_effective, "installs")}, pyKwDict())
			pySetAttr(v_command, "installs", tmp35)
		}
		if pyTruthy(func() interface{} {
			tmp36 := pyUnaryOp("not", pyGetAttr(v_command, "guild_ids"))
			if !pyTruthy(tmp36) {
				return tmp36
			}
			tmp37 := pyIndex(v_effective, "guild_ids")
			return tmp37
		}()) {
			tmp38 := pyBuiltin("list", []interface{}{pyIndex(v_effective, "guild_ids")}, pyKwDict())
			pySetAttr(v_command, "guild_ids", tmp38)
		}
		if pyTruthy(pyIndex(v_effective, "guild_only")) {
			tmp39 := true
			pySetAttr(v_command, "guild_only", tmp39)
		}
		for _, tmp40 := range pyIter(pyIndex(v_effective, "permissions")) {
			v_permission = tmp40
			if pyTruthy((!pyIn(v_permission, pyGetAttr(v_command, "permissions")))) {
				_ = pyAppend(pyGetAttr(v_command, "permissions"), v_permission)
			}
		}
		for _, tmp41 := range pyIter(pyIndex(v_effective, "bot_permissions")) {
			v_permission = tmp41
			if pyTruthy((!pyIn(v_permission, pyGetAttr(v_command, "bot_permissions")))) {
				_ = pyAppend(pyGetAttr(v_command, "bot_permissions"), v_permission)
			}
		}
		if pyTruthy(pyIndex(v_effective, "bot_owner_only")) {
			tmp42 := true
			pySetAttr(v_command, "bot_owner_only", tmp42)
		}
		if pyTruthy(func() interface{} {
			tmp43 := pyUnaryOp("not", pyGetAttr(v_command, "channel_ids"))
			if !pyTruthy(tmp43) {
				return tmp43
			}
			tmp44 := pyIndex(v_effective, "channel_ids")
			return tmp44
		}()) {
			tmp45 := pyBuiltin("list", []interface{}{pyIndex(v_effective, "channel_ids")}, pyKwDict())
			pySetAttr(v_command, "channel_ids", tmp45)
		}
		if pyTruthy(func() interface{} {
			tmp46 := pyUnaryOp("not", pyGetAttr(v_command, "channel_env"))
			if !pyTruthy(tmp46) {
				return tmp46
			}
			tmp47 := pyIndex(v_effective, "channel_env")
			return tmp47
		}()) {
			tmp48 := pyIndex(v_effective, "channel_env")
			pySetAttr(v_command, "channel_env", tmp48)
		}
		if pyTruthy(func() interface{} {
			tmp49 := (pyIs(pyGetAttr(v_command, "cooldown_seconds"), nil))
			if !pyTruthy(tmp49) {
				return tmp49
			}
			tmp50 := (!pyIs(pyIndex(v_effective, "cooldown_seconds"), nil))
			return tmp50
		}()) {
			tmp51 := pyIndex(v_effective, "cooldown_seconds")
			pySetAttr(v_command, "cooldown_seconds", tmp51)
			tmp52 := pyIndex(v_effective, "cooldown_scope")
			pySetAttr(v_command, "cooldown_scope", tmp52)
			tmp53 := pyIndex(v_effective, "cooldown_rate")
			pySetAttr(v_command, "cooldown_rate", tmp53)
		}
	}
	for _, tmp54 := range pyIter(pyGetAttr(v_group, "groups")) {
		v_subgroup = tmp54
		_ = fn_commands__resolve_group(nil, []interface{}{v_subgroup, pyBinOp("+", v_path, pyTupleOf(pyGetAttr(v_subgroup, "name"))), v_effective}, pyKwDict())
	}
	return nil
}

func fn_commands_registration_options(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_command := pyPos(pos, kw, 0, "command", pyMissing)
	_ = v_command
	return pyBinOp("+", func() interface{} {
		out := &pyList{}
		var v_option interface{}
		_ = v_option
		for _, tmp1 := range pyIter(pyGetAttr(v_command, "options")) {
			v_option = tmp1
			if !pyTruthy(pyGetAttr(v_option, "required")) {
				continue
			}
			out.items = append(out.items, v_option)
		}
		return out
	}(), func() interface{} {
		out := &pyList{}
		var v_option interface{}
		_ = v_option
		for _, tmp1 := range pyIter(pyGetAttr(v_command, "options")) {
			v_option = tmp1
			if !pyTruthy(pyUnaryOp("not", pyGetAttr(v_option, "required"))) {
				continue
			}
			out.items = append(out.items, v_option)
		}
		return out
	}())
}

func fn_commands_CooldownTracker___init__(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_self := self
	_ = v_self
	pySetAttr(v_self, "_uses", pyDictOf())
	return nil
}

func fn_commands_CooldownTracker_check(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_self := self
	_ = v_self
	v_command := pyPos(pos, kw, 0, "command", pyMissing)
	_ = v_command
	v_user_id := pyKw(kw, "user_id", pyMissing)
	_ = v_user_id
	v_guild_id := pyKw(kw, "guild_id", "")
	_ = v_guild_id
	v_channel_id := pyKw(kw, "channel_id", "")
	_ = v_channel_id
	v_now := pyKw(kw, "now", pyMissing)
	_ = v_now
	var v_drop interface{}
	_ = v_drop
	var v_key interface{}
	_ = v_key
	var v_remaining interface{}
	_ = v_remaining
	var v_scope interface{}
	_ = v_scope
	var v_scope_id interface{}
	_ = v_scope_id
	var v_seconds interface{}
	_ = v_seconds
	var v_window interface{}
	_ = v_window
	v_seconds = pyGetAttr(v_command, "cooldown_seconds")
	if pyTruthy(pyUnaryOp("not", v_seconds)) {
		return 0.0
	}
	v_scope = pyGetAttr(v_command, "cooldown_scope")
	if pyTruthy((pyEq(v_scope, "guild"))) {
		v_scope_id = func() interface{} {
			tmp1 := v_guild_id
			if pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := ("dm:" + pyStr(v_user_id))
			return tmp2
		}()
	} else {
		if pyTruthy((pyEq(v_scope, "channel"))) {
			v_scope_id = func() interface{} {
				tmp3 := v_channel_id
				if pyTruthy(tmp3) {
					return tmp3
				}
				tmp4 := ("dm:" + pyStr(v_user_id))
				return tmp4
			}()
		} else {
			if pyTruthy((pyEq(v_scope, "global"))) {
				v_scope_id = "global"
			} else {
				v_scope_id = v_user_id
			}
		}
	}
	v_key = (pyStr(pyGetAttr(v_command, "kind")) + ":" + pyStr(pyGetAttr(v_command, "qualified_name")) + ":" + pyStr(v_scope) + ":" + pyStr(v_scope_id))
	v_window = pyDictGet(pyGetAttr(v_self, "_uses"), v_key, pyListOf())
	v_drop = int64(0)
	for pyTruthy(func() interface{} {
		tmp5 := (pyCompare(v_drop, pyLen(v_window)) < 0)
		if !pyTruthy(tmp5) {
			return tmp5
		}
		tmp6 := (pyCompare(pyBinOp("-", v_now, pyIndex(v_window, v_drop)), v_seconds) >= 0)
		return tmp6
	}()) {
		v_drop = pyAugOp("+=", v_drop, int64(1))
	}
	if pyTruthy(v_drop) {
		pyDelSlice(v_window, nil, v_drop, nil)
	}
	if pyTruthy((pyCompare(pyLen(v_window), pyBuiltin("max", []interface{}{int64(1), pyGetAttr(v_command, "cooldown_rate")}, pyKwDict())) >= 0)) {
		v_remaining = pyBinOp("-", v_seconds, pyBinOp("-", v_now, pyIndex(v_window, int64(0))))
		tmp7 := v_window
		pySetIndex(pyGetAttr(v_self, "_uses"), v_key, tmp7)
		return pyBuiltin("max", []interface{}{v_remaining, 0.0}, pyKwDict())
	}
	_ = pyAppend(v_window, v_now)
	tmp8 := v_window
	pySetIndex(pyGetAttr(v_self, "_uses"), v_key, tmp8)
	return 0.0
}

func fn_commands_CooldownTracker_reset(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_self := self
	_ = v_self
	_ = pyClear(pyGetAttr(v_self, "_uses"))
	return nil
}

func fn_commands_cooldown_notice(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_remaining := pyPos(pos, kw, 0, "remaining", pyMissing)
	_ = v_remaining
	var v_text interface{}
	_ = v_text
	var v_wait interface{}
	_ = v_wait
	v_wait = pyBuiltin("max", []interface{}{int64(1), pyCall(pyModuleAttr("math", "ceil"), []interface{}{v_remaining}, pyKwDict())}, pyKwDict())
	if pyTruthy((pyCompare(v_wait, int64(3600)) >= 0)) {
		v_text = ("約" + pyStr(pyCall(pyModuleAttr("math", "ceil"), []interface{}{pyBinOp("/", v_wait, int64(3600))}, pyKwDict())) + "時間")
	} else {
		if pyTruthy((pyCompare(v_wait, int64(60)) >= 0)) {
			v_text = ("約" + pyStr(pyCall(pyModuleAttr("math", "ceil"), []interface{}{pyBinOp("/", v_wait, int64(60))}, pyKwDict())) + "分")
		} else {
			v_text = ("あと" + pyStr(v_wait) + "秒")
		}
	}
	return ("クールダウン中です。" + pyStr(v_text) + "待ってからもう一度試してください。")
}

func fn_commands_context_notice(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_command := pyPos(pos, kw, 0, "command", pyMissing)
	_ = v_command
	v_context := pyKw(kw, "context", pyMissing)
	_ = v_context
	v_install := pyKw(kw, "install", pyMissing)
	_ = v_install
	v_guild_id := pyKw(kw, "guild_id", pyMissing)
	_ = v_guild_id
	var v_installs interface{}
	_ = v_installs
	v_installs = func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_command, "installs"), nil))) {
			return pyGetAttr(v_command, "installs")
		}
		return pyListOf("guild")
	}()
	if pyTruthy((!pyIn(v_install, v_installs))) {
		if pyTruthy((pyEq(v_install, "user"))) {
			return "このコマンドはユーザーインストールでは使えません。"
		}
		return "このコマンドはサーバーへのインストールでは使えません。"
	}
	if pyTruthy(pyGetAttr(v_command, "guild_ids")) {
		if pyTruthy(func() interface{} {
			tmp1 := (!pyEq(v_context, "guild"))
			if pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (!pyIn(v_guild_id, pyGetAttr(v_command, "guild_ids")))
			return tmp2
		}()) {
			return "このコマンドはこのサーバーでは使えません。"
		}
		return nil
	}
	if pyTruthy((!pyIs(pyGetAttr(v_command, "contexts"), nil))) {
		if pyTruthy((!pyIn(v_context, pyGetAttr(v_command, "contexts")))) {
			if pyTruthy((pyEq(v_context, "guild"))) {
				return "このコマンドはサーバー内では使えません。"
			}
			return "このコマンドはサーバー内だけで使えます。"
		}
	} else {
		if pyTruthy(func() interface{} {
			tmp3 := pyGetAttr(v_command, "guild_only")
			if !pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := (!pyEq(v_context, "guild"))
			return tmp4
		}()) {
			return "このコマンドはサーバー内だけで使えます。"
		}
	}
	return nil
}

func fn_commands_channel_restriction_ids(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_command := pyPos(pos, kw, 0, "command", pyMissing)
	_ = v_command
	v_program := pyPos(pos, kw, 1, "program", pyMissing)
	_ = v_program
	v_environ := pyPos(pos, kw, 2, "environ", pyMissing)
	_ = v_environ
	v_shared_store := pyPos(pos, kw, 3, "shared_store", nil)
	_ = v_shared_store
	var v_bot interface{}
	_ = v_bot
	var v_effective_env_list interface{}
	_ = v_effective_env_list
	var v_env_value interface{}
	_ = v_env_value
	var v_ids interface{}
	_ = v_ids
	var v_override_env_names interface{}
	_ = v_override_env_names
	var v_parse_env_list interface{}
	_ = v_parse_env_list
	var v_raw interface{}
	_ = v_raw
	var v_state interface{}
	_ = v_state
	if pyTruthy(func() interface{} {
		tmp1 := pyUnaryOp("not", pyGetAttr(v_command, "channel_ids"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyUnaryOp("not", pyGetAttr(v_command, "channel_env"))
		return tmp2
	}()) {
		return nil
	}
	if pyTruthy(pyGetAttr(v_command, "channel_env")) {
		v_effective_env_list = &pyFunc{name: "effective_env_list", fn: fn_env_config_effective_env_list}
		v_env_value = &pyFunc{name: "env_value", fn: fn_env_config_env_value}
		v_override_env_names = &pyFunc{name: "override_env_names", fn: fn_env_config_override_env_names}
		v_parse_env_list = &pyFunc{name: "parse_env_list", fn: fn_env_config_parse_env_list}
		v_raw = pyCall(v_env_value, []interface{}{v_program, pyGetAttr(v_command, "channel_env"), v_environ}, pyKwDict())
		if pyTruthy(func() interface{} {
			tmp3 := (!pyIs(v_raw, nil))
			if !pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := pyStrip(v_raw, nil, 0)
			return tmp4
		}()) {
			v_ids = pyCall(v_parse_env_list, []interface{}{v_raw}, pyKwDict())
			v_bot = pyGetAttr(v_program, "bot")
			if pyTruthy(func() interface{} {
				tmp5 := (!pyIs(v_bot, nil))
				if !pyTruthy(tmp5) {
					return tmp5
				}
				tmp6 := (pyIn(pyGetAttr(v_command, "channel_env"), pyCall(v_override_env_names, []interface{}{v_program}, pyKwDict())))
				if !pyTruthy(tmp6) {
					return tmp6
				}
				tmp7 := (!pyIs(v_shared_store, nil))
				return tmp7
			}()) {
				tmp8, tmp9 := pyTry(
					func() (string, interface{}) {
						v_state = pyCall(pyGetAttr(v_shared_store, "get_env_override"), []interface{}{pyGetAttr(v_command, "channel_env")}, pyKwDict())
						return "", nil
					},
					[]pyHandler{{types: []string{"Exception"}, fn: func(exc interface{}) (string, interface{}) {
						v__exc := exc
						_ = v__exc
						v_state = nil
						return "", nil
					}}},
					nil)
				if tmp8 == "return" {
					return tmp9
				}
				_ = tmp9
				if pyTruthy((!pyIs(v_state, nil))) {
					if pyTruthy(pyDictGet(v_state, "has_set", nil)) {
						v_ids = pyCall(v_parse_env_list, []interface{}{pyStr(pyDictGet(v_state, "set", ""))}, pyKwDict())
					}
					v_ids = pyCall(v_effective_env_list, []interface{}{v_ids, v_state}, pyKwDict())
				}
			}
			return func() interface{} {
				out := &pyList{}
				var v_item interface{}
				_ = v_item
				for _, tmp1 := range pyIter(v_ids) {
					v_item = tmp1
					if !pyTruthy(pyStrPred(v_item, 0)) {
						continue
					}
					out.items = append(out.items, v_item)
				}
				return out
			}()
		}
		if pyTruthy(pyUnaryOp("not", pyGetAttr(v_command, "channel_ids"))) {
			return pyListOf()
		}
	}
	return pyBuiltin("list", []interface{}{pyGetAttr(v_command, "channel_ids")}, pyKwDict())
}

func fn_commands_channel_notice(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_command := pyPos(pos, kw, 0, "command", pyMissing)
	_ = v_command
	v_program := pyPos(pos, kw, 1, "program", pyMissing)
	_ = v_program
	v_environ := pyPos(pos, kw, 2, "environ", pyMissing)
	_ = v_environ
	v_channel_id := pyPos(pos, kw, 3, "channel_id", pyMissing)
	_ = v_channel_id
	v_shared_store := pyPos(pos, kw, 4, "shared_store", nil)
	_ = v_shared_store
	var v_allowed interface{}
	_ = v_allowed
	v_allowed = fn_commands_channel_restriction_ids(nil, []interface{}{v_command, v_program, v_environ, v_shared_store}, pyKwDict())
	if pyTruthy((pyIs(v_allowed, nil))) {
		return nil
	}
	if pyTruthy((pyIn(pyStr(func() interface{} {
		tmp1 := v_channel_id
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := ""
		return tmp2
	}()), v_allowed))) {
		return nil
	}
	return g_commands_CHANNEL_NOTICE
}

func fn_commands_sync_plan(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_program := pyPos(pos, kw, 0, "program", pyMissing)
	_ = v_program
	var v_bot interface{}
	_ = v_bot
	var v_command interface{}
	_ = v_command
	var v_global_names interface{}
	_ = v_global_names
	var v_group interface{}
	_ = v_group
	var v_guild_id interface{}
	_ = v_guild_id
	var v_guild_ids interface{}
	_ = v_guild_ids
	var v_guild_names interface{}
	_ = v_guild_names
	var v_label interface{}
	_ = v_label
	var v_mode interface{}
	_ = v_mode
	var v_name interface{}
	_ = v_name
	var v_top_level interface{}
	_ = v_top_level
	_ = fn_commands_resolve_commands(nil, []interface{}{v_program}, pyKwDict())
	v_bot = pyGetAttr(v_program, "bot")
	v_mode = func() interface{} {
		if pyTruthy(v_bot) {
			return pyGetAttr(v_bot, "sync_mode")
		}
		return "global"
	}()
	v_global_names = pyListOf()
	v_guild_names = pyDictOf()
	v_label = &pyFunc{name: "label", fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
		v_command := pyPos(pos, kw, 0, "command", pyMissing)
		_ = v_command
		if pyTruthy((pyEq(pyGetAttr(v_command, "kind"), "context_user"))) {
			return ("user:" + pyStr(pyGetAttr(v_command, "name")))
		}
		if pyTruthy((pyEq(pyGetAttr(v_command, "kind"), "context_message"))) {
			return ("message:" + pyStr(pyGetAttr(v_command, "name")))
		}
		return pyBinOp("+", "/", pyGetAttr(v_command, "qualified_name"))
	}}
	v_top_level = pyListOf()
	for _, tmp1 := range pyIter(pyGetAttr(v_program, "commands")) {
		v_command = tmp1
		_ = pyAppend(v_top_level, pyTupleOf(pyCall(v_label, []interface{}{v_command}, pyKwDict()), pyGetAttr(v_command, "guild_ids")))
	}
	for _, tmp2 := range pyIter(pyGetAttr(v_program, "command_groups")) {
		v_group = tmp2
		_ = pyAppend(v_top_level, pyTupleOf(pyBinOp("+", "/", pyGetAttr(v_group, "name")), pyGetAttr(v_group, "guild_ids")))
	}
	for _, tmp3 := range pyIter(pyGetAttr(v_program, "context_menus")) {
		v_command = tmp3
		_ = pyAppend(v_top_level, pyTupleOf(pyCall(v_label, []interface{}{v_command}, pyKwDict()), pyGetAttr(v_command, "guild_ids")))
	}
	for _, tmp4 := range pyIter(v_top_level) {
		tmp5 := pyUnpack(tmp4, 2)
		v_name = tmp5[0]
		v_guild_ids = tmp5[1]
		if pyTruthy(v_guild_ids) {
			for _, tmp6 := range pyIter(v_guild_ids) {
				v_guild_id = tmp6
				_ = pyAppend(pySetDefault(v_guild_names, v_guild_id, pyListOf()), v_name)
			}
		} else {
			if pyTruthy(func() interface{} {
				tmp7 := (pyEq(v_mode, "guilds"))
				if !pyTruthy(tmp7) {
					return tmp7
				}
				tmp8 := v_bot
				if !pyTruthy(tmp8) {
					return tmp8
				}
				tmp9 := pyGetAttr(v_bot, "sync_guild_ids")
				return tmp9
			}()) {
				for _, tmp10 := range pyIter(pyGetAttr(v_bot, "sync_guild_ids")) {
					v_guild_id = tmp10
					_ = pyAppend(pySetDefault(v_guild_names, v_guild_id, pyListOf()), v_name)
				}
			} else {
				_ = pyAppend(v_global_names, v_name)
			}
		}
	}
	return pyDictOf("mode", v_mode, "global", v_global_names, "guilds", v_guild_names)
}

func fn_commands_registered_names(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_program := pyPos(pos, kw, 0, "program", pyMissing)
	_ = v_program
	v_guild_id := pyPos(pos, kw, 1, "guild_id", nil)
	_ = v_guild_id
	var v_plan interface{}
	_ = v_plan
	v_plan = fn_commands_sync_plan(nil, []interface{}{v_program}, pyKwDict())
	if pyTruthy((pyIs(v_guild_id, nil))) {
		return pyBuiltin("list", []interface{}{pyIndex(v_plan, "global")}, pyKwDict())
	}
	return pyBuiltin("list", []interface{}{pyDictGet(pyIndex(v_plan, "guilds"), v_guild_id, pyListOf())}, pyKwDict())
}

func fn_commands_split_prefix_args(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_text := pyPos(pos, kw, 0, "text", pyMissing)
	_ = v_text
	tmp1, tmp2 := pyTry(
		func() (string, interface{}) {
			return "return", pySplit(&pyModule{name: "shlex"}, v_text, nil, "split")
		},
		[]pyHandler{{types: []string{"ValueError"}, fn: func(exc interface{}) (string, interface{}) {
			v__exc := exc
			_ = v__exc
			return "return", nil
		}}},
		nil)
	if tmp1 == "return" {
		return tmp2
	}
	_ = tmp2
	return nil
}

func fn_commands_usage_text(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_command := pyPos(pos, kw, 0, "command", pyMissing)
	_ = v_command
	v_prefix := pyPos(pos, kw, 1, "prefix", pyMissing)
	_ = v_prefix
	var v_option interface{}
	_ = v_option
	var v_parts interface{}
	_ = v_parts
	var v_shown interface{}
	_ = v_shown
	v_parts = pyListOf((pyStr(v_prefix) + pyStr(pyGetAttr(v_command, "name"))))
	for _, tmp1 := range pyIter(pyGetAttr(v_command, "options")) {
		v_option = tmp1
		v_shown = ("<" + pyStr(pyGetAttr(v_option, "name")) + ">")
		if pyTruthy(pyGetAttr(v_option, "choices")) {
			v_shown = pyBinOp("+", pyBinOp("+", "<", pyJoin("|", func() interface{} {
				out := &pyList{}
				var v_choice interface{}
				_ = v_choice
				for _, tmp1 := range pyIter(pyGetAttr(v_option, "choices")) {
					v_choice = tmp1
					out.items = append(out.items, pyStr(pyGetAttr(v_choice, "value")))
				}
				return out
			}())), ">")
		}
		_ = pyAppend(v_parts, func() interface{} {
			if pyTruthy(pyGetAttr(v_option, "required")) {
				return v_shown
			}
			return ("[" + pyStr(pySlice(v_shown, int64(1), pyUnaryOp("-", int64(1)), nil)) + "]")
		}())
	}
	return pyJoin(" ", v_parts)
}

func fn_commands_normalize_autocomplete(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_values := pyPos(pos, kw, 0, "values", pyMissing)
	_ = v_values
	v_option := pyPos(pos, kw, 1, "option", pyMissing)
	_ = v_option
	var v_SabaError interface{}
	_ = v_SabaError
	var v_choices interface{}
	_ = v_choices
	var v_item interface{}
	_ = v_item
	var v_name interface{}
	_ = v_name
	var v_shown interface{}
	_ = v_shown
	var v_value interface{}
	_ = v_value
	v_SabaError = pyClasses["SabaError"]
	if pyTruthy(pyUnaryOp("not", pyIsInstance(v_values, &pyType{name: "list"}))) {
		return pyRaiseValue(pyCall(v_SabaError, []interface{}{"autocomplete の関数はリストを返してください（例: return [\"apple\", \"banana\"]）。", pyGetAttr(v_option, "line")}, pyKwDict()))
	}
	v_choices = pyListOf()
	for _, tmp1 := range pyIter(pySlice(v_values, nil, int64(25), nil)) {
		v_item = tmp1
		if pyTruthy(pyIsInstance(v_item, &pyType{name: "dict"})) {
			v_name = pyDictGet(v_item, "name", nil)
			v_value = pyDictGet(v_item, "value", v_name)
		} else {
			v_name = v_item
			v_value = v_item
		}
		if pyTruthy((pyIn(pyGetAttr(v_option, "type_name"), pySetOf("number", "integer")))) {
			if pyTruthy(func() interface{} {
				tmp2 := pyUnaryOp("not", pyIsInstance(v_value, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})))
				if pyTruthy(tmp2) {
					return tmp2
				}
				tmp3 := pyIsInstance(v_value, &pyType{name: "bool"})
				return tmp3
			}()) {
				return pyRaiseValue(pyCall(v_SabaError, []interface{}{"autocomplete の候補は数値にしてください。", pyGetAttr(v_option, "line")}, pyKwDict()))
			}
			if pyTruthy((pyEq(pyGetAttr(v_option, "type_name"), "integer"))) {
				if pyTruthy(pyUnaryOp("not", pyIsInteger(pyBuiltin("float", []interface{}{v_value}, pyKwDict())))) {
					return pyRaiseValue(pyCall(v_SabaError, []interface{}{"autocomplete の候補は整数にしてください。", pyGetAttr(v_option, "line")}, pyKwDict()))
				}
				v_value = pyBuiltin("int", []interface{}{v_value}, pyKwDict())
			}
			v_shown = pyStr(v_name)
		} else {
			if pyTruthy(pyUnaryOp("not", pyIsInstance(v_value, &pyType{name: "str"}))) {
				return pyRaiseValue(pyCall(v_SabaError, []interface{}{"autocomplete の候補は文字列にしてください。", pyGetAttr(v_option, "line")}, pyKwDict()))
			}
			v_shown = pyStr(v_name)
			if pyTruthy((pyCompare(pyLen(v_value), int64(100)) > 0)) {
				return pyRaiseValue(pyCall(v_SabaError, []interface{}{"autocomplete の候補は100文字以内にしてください。", pyGetAttr(v_option, "line")}, pyKwDict()))
			}
		}
		if pyTruthy(pyUnaryOp("not", pyStrip(v_shown, nil, 0))) {
			return pyRaiseValue(pyCall(v_SabaError, []interface{}{"autocomplete の候補名が空です。", pyGetAttr(v_option, "line")}, pyKwDict()))
		}
		_ = pyAppend(v_choices, pyDictOf("name", pySlice(v_shown, nil, int64(100), nil), "value", v_value))
	}
	return v_choices
}

func init() {
	pyClasses["CooldownTracker"] = &pyClass{name: "CooldownTracker", methods: map[string]*pyFunc{"__init__": {name: "__init__", fn: fn_commands_CooldownTracker___init__}, "check": {name: "check", fn: fn_commands_CooldownTracker_check}, "reset": {name: "reset", fn: fn_commands_CooldownTracker_reset}}}
	g_commands_LOCALES = pySetOf("en-US", "en-GB", "bg", "zh-CN", "zh-TW", "hr", "cs", "da", "nl", "fi", "fr", "de", "el", "hi", "hu", "id", "it", "ja", "ko", "lt", "no", "pl", "pt-BR", "ro", "ru", "es-ES", "es-419", "sv-SE", "th", "tr", "uk", "vi")
	g_commands_PERMISSION_NAMES = pyDictOf("create_instant_invite", "招待の作成", "kick_members", "メンバーをキック", "ban_members", "メンバーをBAN", "administrator", "管理者", "manage_channels", "チャンネルの管理", "manage_guild", "サーバーの管理", "add_reactions", "リアクションの追加", "view_audit_log", "監査ログの閲覧", "priority_speaker", "優先スピーカー", "stream", "配信", "view_channel", "チャンネルの閲覧", "send_messages", "メッセージの送信", "send_tts_messages", "TTSメッセージの送信", "manage_messages", "メッセージの管理", "embed_links", "リンクの埋め込み", "attach_files", "ファイルの添付", "read_message_history", "メッセージ履歴の閲覧", "mention_everyone", "everyone のメンション", "use_external_emojis", "外部絵文字の使用", "view_guild_insights", "サーバーインサイトの閲覧", "connect", "ボイスチャンネルへの接続", "speak", "ボイスチャンネルでの発言", "mute_members", "メンバーのミュート", "deafen_members", "メンバーのスピーカーミュート", "move_members", "メンバーの移動", "use_voice_activation", "音声検出の使用", "change_nickname", "ニックネームの変更", "manage_nicknames", "ニックネームの管理", "manage_roles", "ロールの管理", "manage_webhooks", "Webhookの管理", "manage_emojis_and_stickers", "絵文字・ステッカーの管理", "use_application_commands", "アプリコマンドの使用", "request_to_speak", "スピーカー希望", "manage_events", "イベントの管理", "manage_threads", "スレッドの管理", "create_public_threads", "公開スレッドの作成", "create_private_threads", "プライベートスレッドの作成", "use_external_stickers", "外部ステッカーの使用", "send_messages_in_threads", "スレッドでの送信", "use_embedded_activities", "アクティビティの使用", "moderate_members", "メンバーをタイムアウト", "use_soundboard", "サウンドボードの使用", "create_events", "イベントの作成", "send_voice_messages", "ボイスメッセージの送信", "send_polls", "投票の作成", "use_external_apps", "外部アプリの使用", "create_expressions", "絵文字・ステッカー・サウンドの作成", "manage_expressions", "絵文字・ステッカー・サウンドの管理", "use_external_sounds", "外部サウンドボードの使用", "pin_messages", "メッセージのピン留め", "bypass_slowmode", "スローモードの回避", "manage_permissions", "権限の管理", "set_voice_channel_status", "ボイスチャンネル状態の設定", "create_polls", "投票の作成")
	g_commands_THREAD_AUTO_ARCHIVE_MINUTES = pySetOf(int64(60), int64(1440), int64(4320), int64(10080))
	g_commands_STAGE_PRIVACY_LEVELS = pySetOf("guild_only")
	g_commands_SCHEDULED_EVENT_ENTITY_TYPES = pySetOf("voice", "stage_instance", "external")
	g_commands_SCHEDULED_EVENT_PRIVACY_LEVELS = pySetOf("guild_only")
	g_commands_AUTOMOD_EVENT_TYPES = pySetOf("message_send", "member_update")
	g_commands_AUTOMOD_TRIGGER_TYPES = pySetOf("keyword", "spam", "keyword_preset", "mention_spam", "member_profile", "harmful_link")
	g_commands_AUTOMOD_ACTION_TYPES = pySetOf("block_message", "send_alert_message", "timeout", "block_member_interactions")
	g_commands_AUTOMOD_PRESETS = pySetOf("profanity", "sexual_content", "slurs")
	g_commands_AUDIT_LOG_ACTIONS = pySetOf("app_command_permission_update", "automod_block_message", "automod_flag_message", "automod_quarantine_user", "automod_rule_create", "automod_rule_delete", "automod_rule_update", "automod_timeout_member", "ban", "bot_add", "channel_create", "channel_delete", "channel_update", "creator_monetization_request_created", "creator_monetization_terms_accepted", "emoji_create", "emoji_delete", "emoji_update", "guild_update", "home_settings_create", "home_settings_update", "integration_create", "integration_delete", "integration_update", "invite_create", "invite_delete", "invite_update", "kick", "member_disconnect", "member_move", "member_prune", "member_role_update", "member_update", "message_bulk_delete", "message_delete", "message_pin", "message_unpin", "onboarding_create", "onboarding_prompt_create", "onboarding_prompt_delete", "onboarding_prompt_update", "onboarding_update", "overwrite_create", "overwrite_delete", "overwrite_update", "role_create", "role_delete", "role_update", "scheduled_event_create", "scheduled_event_delete", "scheduled_event_update", "soundboard_sound_create", "soundboard_sound_delete", "soundboard_sound_update", "stage_instance_create", "stage_instance_delete", "stage_instance_update", "sticker_create", "sticker_delete", "sticker_update", "thread_create", "thread_delete", "thread_update", "unban", "webhook_create", "webhook_delete", "webhook_update")
	g_commands_GUILD_VERIFICATION_LEVELS = pySetOf("none", "low", "medium", "high", "highest")
	g_commands_GUILD_NOTIFICATION_LEVELS = pySetOf("all_messages", "only_mentions")
	g_commands_GUILD_CONTENT_FILTERS = pySetOf("disabled", "no_role", "all_members")
	g_commands_SYSTEM_CHANNEL_FLAGS = pySetOf("join_notifications", "premium_subscriptions", "guild_reminder_notifications", "join_notification_replies", "role_subscription_purchase_notifications", "role_subscription_purchase_notification_replies")
	g_commands_FORUM_SORT_ORDERS = pySetOf("latest_activity", "creation_date")
	g_commands_FORUM_LAYOUTS = pySetOf("not_set", "list_view", "gallery_view")
	g_commands_PRESENCE_STATUSES = pySetOf("online", "idle", "dnd", "invisible", "offline")
	g_commands_ACTIVITY_TYPES = pySetOf("playing", "streaming", "listening", "watching", "competing", "custom", "none")
	g_commands_CONTEXT_NAMES = pySetOf("guild", "bot_dm", "private_channel")
	g_commands_INSTALL_NAMES = pySetOf("guild", "user")
	g_commands_COOLDOWN_SCOPES = pySetOf("user", "guild", "channel", "global")
	g_commands__GUILD_ID = pyCall(pyModuleAttr("re", "compile"), []interface{}{"^[0-9]{17,20}$"}, pyKwDict())
	g_commands_CHANNEL_NOTICE = "このコマンドは決められたチャンネルでだけ使えます。"
}
