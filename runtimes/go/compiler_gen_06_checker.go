// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/checker.py と同じ手順。手で直さず
// 💡 runtimes/go/gen/compiler_gen.py で再生成すること
package main

var g_checker_ACTION_PERMISSIONS interface{}
var g_checker_AUDIO_EXTENSIONS interface{}
var g_checker_BUILTIN_NAMES interface{}
var g_checker_CHANNEL_TYPES interface{}
var g_checker_CONTEXTS interface{}
var g_checker_EVENT_INTENTS interface{}
var g_checker_GUILD_CONTEXTS interface{}
var g_checker_KNOWN_INTENTS interface{}
var g_checker_MENTION_KINDS interface{}
var g_checker_MODAL_FIELD_KINDS interface{}
var g_checker_MODAL_FILE_DEFAULT_MAX_SIZE interface{}
var g_checker_MODAL_FILE_MAX_SIZE interface{}
var g_checker_OPTION_TYPES interface{}
var g_checker_OPTION_TYPE_MAP interface{}
var g_checker_PARAM_TYPES interface{}
var g_checker_PERMISSIONS interface{}
var g_checker_PROPERTIES interface{}
var g_checker_REMINDER_PARAM_TYPES interface{}
var g_checker_SELECT_KINDS interface{}
var g_checker_STORE_TYPES interface{}
var g_checker_VOICE_ACTIONS interface{}
var g_checker__CHANNEL_PROPS interface{}
var g_checker__COMMAND_NAME interface{}
var g_checker__MEMBER_PROPS interface{}
var g_checker__TIMEZONES interface{}
var g_checker__TOKEN_LIKE interface{}
var g_checker__TYPE_NAMES_JA interface{}
var g_checker__context interface{}

func fn_checker__available_timezones(args *pyArgs) interface{} {
	var v_available_timezones interface{}
	_ = v_available_timezones
	if pyTruthy((pyIs(g_checker__TIMEZONES, nil))) {
		v_available_timezones = pyModuleAttr("zoneinfo", "available_timezones")
		g_checker__TIMEZONES = pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{pyCall(v_available_timezones, pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
	}
	return g_checker__TIMEZONES
}

func fn_checker__modal_value_type(args *pyArgs) interface{} {
	v_field_decl := pyPos(args, 0, "field_decl", pyMissing)
	_ = v_field_decl
	var v_max_values interface{}
	_ = v_max_values
	var v_single interface{}
	_ = v_single
	if pyTruthy((pyEq(pyGetAttr(v_field_decl, "kind"), "text"))) {
		return "string"
	}
	v_single = pyCall(pyGetAttr(pyDictOf("select", "string", "user_select", "member", "role_select", "role", "channel_select", "channel", "mentionable_select", "mentionable", "file_upload", "attachment"), "get"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "kind"), "string"}, pyKwDict()))
	v_max_values = pyGetAttr(v_field_decl, "max_values")
	if pyTruthy((pyIs(v_max_values, nil))) {
		v_max_values = int64(1)
	}
	return func() interface{} {
		if pyTruthy((pyEq(v_max_values, int64(1)))) {
			return v_single
		}
		return "list"
	}()
}

func fn_checker__literal_number(args *pyArgs) interface{} {
	v_expr := pyPos(args, 0, "expr", pyMissing)
	_ = v_expr
	var v_left interface{}
	_ = v_left
	var v_right interface{}
	_ = v_right
	var v_value interface{}
	_ = v_value
	if pyTruthy(func() interface{} {
		tmp1 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value"), pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value"), &pyType{name: "bool"}}, pyKwDict())))
		return tmp3
	}()) {
		return pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value")}, pyKwDict()))
	}
	if pyTruthy(func() interface{} {
		tmp4 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Binary")}, pyKwDict()))
		if !pyTruthy(tmp4) {
			return tmp4
		}
		tmp5 := (pyEq(pyGetAttr(v_expr, "op"), "*"))
		return tmp5
	}()) {
		v_left = fn_checker__literal_number(pyMakeArgs([]interface{}{pyGetAttr(v_expr, "left")}, pyKwDict()))
		v_right = fn_checker__literal_number(pyMakeArgs([]interface{}{pyGetAttr(v_expr, "right")}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp6 := (!pyIs(v_left, nil))
			if !pyTruthy(tmp6) {
				return tmp6
			}
			tmp7 := (!pyIs(v_right, nil))
			return tmp7
		}()) {
			return pyBinOp("*", v_left, v_right)
		}
	}
	if pyTruthy(func() interface{} {
		tmp8 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Unary")}, pyKwDict()))
		if !pyTruthy(tmp8) {
			return tmp8
		}
		tmp9 := (pyEq(pyGetAttr(v_expr, "op"), "-"))
		return tmp9
	}()) {
		v_value = fn_checker__literal_number(pyMakeArgs([]interface{}{pyGetAttr(v_expr, "operand")}, pyKwDict()))
		return func() interface{} {
			if pyTruthy((!pyIs(v_value, nil))) {
				return pyUnaryOp("-", v_value)
			}
			return nil
		}()
	}
	return nil
}

func fn_checker_Checker___init__(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_program := pyPos(args, 1, "program", pyMissing)
	_ = v_program
	tmp1 := v_program
	pySetAttr(v_self, "program", tmp1)
	pySetAttr(v_self, "warnings", pyListOf())
	pySetAttr(v_self, "component_ids", pyDictOf("button", pyListOf(), "select", pyListOf()))
	pySetAttr(v_self, "modal_ids", pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict())))
	pySetAttr(v_self, "store_decls", pyDictOf())
	pySetAttr(v_self, "function_decls", pyDictOf())
	pySetAttr(v_self, "history_decls", pyDictOf())
	pySetAttr(v_self, "reminder_decls", pyDictOf())
	tmp2 := int64(0)
	pySetAttr(v_self, "_loop_depth", tmp2)
	tmp3 := false
	pySetAttr(v_self, "_in_function", tmp3)
	pySetAttr(v_self, "_actor_permissions", pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{}, pyKwDict())))
	tmp4 := false
	pySetAttr(v_self, "_actor_bot_owner_only", tmp4)
	tmp5 := false
	pySetAttr(v_self, "_uses_bot_owner", tmp5)
	tmp6 := pyGetAttr(v_program, "filename")
	pySetAttr(v_self, "_current_filename", tmp6)
	return nil
}

func fn_checker_Checker_error(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_message := pyPos(args, 1, "message", pyMissing)
	_ = v_message
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	return pyCall(pyClasses["SabaError"], pyMakeArgs([]interface{}{v_message, v_line, func() interface{} {
		tmp1 := pyGetAttr(v_self, "_current_filename")
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyGetAttr(pyGetAttr(v_self, "program"), "filename")
		return tmp2
	}()}, pyKwDict()))
}

func fn_checker_Checker_check(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_bot interface{}
	_ = v_bot
	var v_field_decl interface{}
	_ = v_field_decl
	var v_handler interface{}
	_ = v_handler
	var v_intent interface{}
	_ = v_intent
	var v_key interface{}
	_ = v_key
	var v_modal interface{}
	_ = v_modal
	var v_program interface{}
	_ = v_program
	var v_required_intent interface{}
	_ = v_required_intent
	var v_scope interface{}
	_ = v_scope
	var v_seen_handlers interface{}
	_ = v_seen_handlers
	var v_seen_intents interface{}
	_ = v_seen_intents
	v_program = pyGetAttr(v_self, "program")
	if pyTruthy((pyIs(pyGetAttr(v_program, "bot"), nil))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"bot 宣言が必要です。", int64(1)}, pyKwDict())))
	}
	v_bot = pyGetAttr(v_program, "bot")
	if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(pyGetAttr(v_bot, "name"), "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"bot の名前が空です。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	v_seen_intents = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp1 := range pyIter(pyGetAttr(v_bot, "intents")) {
		v_intent = tmp1
		if pyTruthy((!pyIn(v_intent, g_checker_KNOWN_INTENTS))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", ("知らない intent " + pyStr(v_intent) + " です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_intent, g_checker_KNOWN_INTENTS}, pyKwDict()))), pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_intent, v_seen_intents))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("intent " + pyStr(v_intent) + " が重なっています。"), pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_intents, "add"), pyMakeArgs([]interface{}{v_intent}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{pyGetAttr(v_bot, "name"), pyGetAttr(v_bot, "line")}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_bot_settings"), pyMakeArgs([]interface{}{v_bot}, pyKwDict()))
	_ = fn_commands_resolve_commands(pyMakeArgs([]interface{}{v_program}, pyKwDict()))
	if pyTruthy((!pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{pyGetAttr(v_program, "extensions")}, pyKwDict()))}, pyKwDict())), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_program, "extensions")}, pyKwDict()))))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"extension 名が重なっています。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp2 := pyUnaryOp("not", pyGetAttr(v_program, "handlers"))
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := pyUnaryOp("not", pyCall(pyGetAttr(v_program, "all_commands"), pyMakeArgs([]interface{}{}, pyKwDict())))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := pyUnaryOp("not", pyGetAttr(v_program, "schedules"))
		if !pyTruthy(tmp4) {
			return tmp4
		}
		tmp5 := pyUnaryOp("not", pyGetAttr(v_program, "reminders"))
		return tmp5
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"on ハンドラ、command、schedule、reminder のどれかが1つ以上必要です。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "_check_stores"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_histories"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_functions"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_modals"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_seen_handlers = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp6 := range pyIter(pyGetAttr(v_program, "handlers")) {
		v_handler = tmp6
		if pyTruthy(func() interface{} {
			tmp7 := (!pyIn(pyGetAttr(v_handler, "event"), g_checker_CONTEXTS))
			if pyTruthy(tmp7) {
				return tmp7
			}
			tmp8 := (pyIn(pyGetAttr(v_handler, "event"), pySetOf("command", "prefix_command")))
			return tmp8
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", ("on "+pyStr(pyGetAttr(v_handler, "event"))+" は使えません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_handler, "event"), func() interface{} {
				out := &pyList{}
				var v_name interface{}
				_ = v_name
				for _, tmp1 := range pyIter(g_checker_CONTEXTS) {
					v_name = tmp1
					if !pyTruthy((!pyIn(v_name, pySetOf("command", "prefix_command")))) {
						continue
					}
					out.items = append(out.items, v_name)
				}
				return out
			}()}, pyKwDict()))), "使えるイベントは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{func() interface{} {
				out := &pyList{}
				var v_name interface{}
				_ = v_name
				for _, tmp1 := range pyIter(g_checker_CONTEXTS) {
					v_name = tmp1
					if !pyTruthy((!pyIn(v_name, pySetOf("command", "prefix_command")))) {
						continue
					}
					out.items = append(out.items, ("on " + pyStr(v_name)))
				}
				return out
			}()}, pyKwDict()))), " です。"), pyGetAttr(v_handler, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_check_declared_permissions"), pyMakeArgs([]interface{}{v_handler}, pyKwDict()))
		if pyTruthy(pyGetAttr(v_handler, "bot_owner_only")) {
			tmp9 := true
			pySetAttr(v_self, "_uses_bot_owner", tmp9)
			if pyTruthy(pyUnaryOp("not", pyBinOp("&", pySetOf("member", "author"), pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{pyIndex(g_checker_CONTEXTS, pyGetAttr(v_handler, "event"))}, pyKwDict()))))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("on " + pyStr(pyGetAttr(v_handler, "event")) + " には bot_owner_only を書けません（実行者がいないイベントです）。"), pyGetAttr(v_handler, "line")}, pyKwDict())))
			}
		}
		v_required_intent = pyCall(pyGetAttr(g_checker_EVENT_INTENTS, "get"), pyMakeArgs([]interface{}{pyGetAttr(v_handler, "event")}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp10 := v_required_intent
			if !pyTruthy(tmp10) {
				return tmp10
			}
			tmp11 := (!pyIn(v_required_intent, pyGetAttr(v_bot, "intents")))
			return tmp11
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("on " + pyStr(pyGetAttr(v_handler, "event")) + " には bot 宣言の intents に " + pyStr(v_required_intent) + " が必要です。"), pyGetAttr(v_handler, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(pyGetAttr(v_handler, "event"), pySetOf("button", "select", "modal")))) {
			if pyTruthy(pyUnaryOp("not", pyGetAttr(v_handler, "target_id"))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("on " + pyStr(pyGetAttr(v_handler, "event")) + " には部品IDが必要です。"), pyGetAttr(v_handler, "line")}, pyKwDict())))
			}
		} else {
			if pyTruthy(pyGetAttr(v_handler, "target_id")) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("on " + pyStr(pyGetAttr(v_handler, "event")) + " には部品IDを書けません。"), pyGetAttr(v_handler, "line")}, pyKwDict())))
			}
		}
		v_key = pyTupleOf(pyGetAttr(v_handler, "event"), pyGetAttr(v_handler, "target_id"))
		if pyTruthy((pyIn(v_key, v_seen_handlers))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"同じハンドラが重なっています。", pyGetAttr(v_handler, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_handlers, "add"), pyMakeArgs([]interface{}{v_key}, pyKwDict()))
		v_scope = pyCall(&pyType{name: "dict"}, pyMakeArgs([]interface{}{pyIndex(g_checker_CONTEXTS, pyGetAttr(v_handler, "event"))}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_inject_store_scope"), pyMakeArgs([]interface{}{v_scope}, pyKwDict()))
		if pyTruthy((pyEq(pyGetAttr(v_handler, "event"), "modal"))) {
			v_modal = pyCall(pyBuiltinValue("next"), pyMakeArgs([]interface{}{func() interface{} {
				out := &pyList{}
				var v_m interface{}
				_ = v_m
				for _, tmp1 := range pyIter(pyGetAttr(v_program, "modals")) {
					v_m = tmp1
					if !pyTruthy((pyEq(pyGetAttr(v_m, "id"), pyGetAttr(v_handler, "target_id")))) {
						continue
					}
					out.items = append(out.items, v_m)
				}
				return out
			}(), nil}, pyKwDict()))
			if pyTruthy((pyIs(v_modal, nil))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", ("モーダル " + pyStr(pyGetAttr(v_handler, "target_id")) + " が宣言されていません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{func() interface{} {
					tmp12 := pyGetAttr(v_handler, "target_id")
					if pyTruthy(tmp12) {
						return tmp12
					}
					tmp13 := ""
					return tmp13
				}(), pyGetAttr(v_self, "modal_ids")}, pyKwDict()))), pyGetAttr(v_handler, "line")}, pyKwDict())))
			}
			for _, tmp14 := range pyIter(pyGetAttr(v_modal, "fields")) {
				v_field_decl = tmp14
				tmp15 := fn_checker__modal_value_type(pyMakeArgs([]interface{}{v_field_decl}, pyKwDict()))
				pySetIndex(v_scope, pyGetAttr(v_field_decl, "name"), tmp15)
				if pyTruthy((!pyEq(pyGetAttr(v_field_decl, "kind"), "text"))) {
					tmp16 := "list"
					pySetIndex(v_scope, (pyStr(pyGetAttr(v_field_decl, "name")) + "_values"), tmp16)
				}
			}
		}
		_ = pyCall(pyGetAttr(v_self, "_check_declared_body"), pyMakeArgs([]interface{}{v_handler, pyGetAttr(v_handler, "body"), v_scope, pyGetAttr(v_handler, "event"), pyGetAttr(v_handler, "guild_only")}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "_check_all_commands"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_schedules"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_reminders"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_component_handlers"), pyMakeArgs([]interface{}{v_seen_handlers}, pyKwDict()))
	if pyTruthy(func() interface{} {
		tmp17 := pyGetAttr(v_self, "_uses_bot_owner")
		if !pyTruthy(tmp17) {
			return tmp17
		}
		tmp18 := pyUnaryOp("not", fn_env_config_owner_configured(pyMakeArgs([]interface{}{v_program}, pyKwDict())))
		return tmp18
	}()) {
		_ = pyCall(pyGetAttr(pyGetAttr(v_self, "warnings"), "append"), pyMakeArgs([]interface{}{"bot_owner_only / is_bot_owner を使っていますが、bot 宣言に owner_id も owner_env もありません。このままでは誰もBotオーナーになれません。"}, pyKwDict()))
	}
	return pyCall(pyClasses["CheckResult"], pyMakeArgs([]interface{}{}, pyKwDict("warnings", pyGetAttr(v_self, "warnings"))))
}

func fn_checker_Checker__check_declared_body(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_decl := pyPos(args, 1, "decl", pyMissing)
	_ = v_decl
	v_body := pyPos(args, 2, "body", pyMissing)
	_ = v_body
	v_scope := pyPos(args, 3, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 4, "context", pyMissing)
	_ = v_context
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	var v_previous_owner_only interface{}
	_ = v_previous_owner_only
	var v_previous_permissions interface{}
	_ = v_previous_permissions
	v_previous_permissions = pyGetAttr(v_self, "_actor_permissions")
	v_previous_owner_only = pyGetAttr(v_self, "_actor_bot_owner_only")
	tmp1 := pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{pyGetAttr(v_decl, "permissions")}, pyKwDict()))
	pySetAttr(v_self, "_actor_permissions", tmp1)
	tmp2 := pyCall(&pyType{name: "bool"}, pyMakeArgs([]interface{}{pyGetAttr(v_decl, "bot_owner_only")}, pyKwDict()))
	pySetAttr(v_self, "_actor_bot_owner_only", tmp2)
	if pyTruthy(pyGetAttr(v_decl, "bot_owner_only")) {
		tmp3 := true
		pySetAttr(v_self, "_uses_bot_owner", tmp3)
	}
	tmp6, tmp7 := pyTry(
		func() (string, interface{}) {
			_ = pyCall(pyGetAttr(v_self, "_check_body"), pyMakeArgs([]interface{}{v_body, v_scope, v_context, pyBinOp("|", pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{pyGetAttr(v_decl, "permissions")}, pyKwDict())), pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{pyGetAttr(v_decl, "bot_permissions")}, pyKwDict()))), v_guild_only}, pyKwDict()))
			return "", nil
		},
		[]pyHandler{},
		func() (string, interface{}) {
			tmp4 := v_previous_permissions
			pySetAttr(v_self, "_actor_permissions", tmp4)
			tmp5 := v_previous_owner_only
			pySetAttr(v_self, "_actor_bot_owner_only", tmp5)
			return "", nil
		})
	if tmp6 == "return" {
		return tmp7
	}
	_ = tmp7
	return nil
}

func fn_checker_Checker__check_stores(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_decl interface{}
	_ = v_decl
	var v_exc interface{}
	_ = v_exc
	var v_field_decl interface{}
	_ = v_field_decl
	var v_ok interface{}
	_ = v_ok
	var v_seen interface{}
	_ = v_seen
	var v_validate_store_value interface{}
	_ = v_validate_store_value
	var v_value interface{}
	_ = v_value
	for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "stores")) {
		v_decl = tmp1
		if pyTruthy((pyIn(pyGetAttr(v_decl, "scope"), pyGetAttr(v_self, "store_decls")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("store " + pyStr(pyGetAttr(v_decl, "scope")) + " が重なっています。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		tmp2 := v_decl
		pySetIndex(pyGetAttr(v_self, "store_decls"), pyGetAttr(v_decl, "scope"), tmp2)
		if pyTruthy(pyUnaryOp("not", pyGetAttr(v_decl, "fields"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("store " + pyStr(pyGetAttr(v_decl, "scope")) + " には項目が1つ以上必要です。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "fields")}, pyKwDict())), int64(100)) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"store の項目は100件までです。", pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
		for _, tmp3 := range pyIter(pyGetAttr(v_decl, "fields")) {
			v_field_decl = tmp3
			if pyTruthy((pyIn(pyGetAttr(v_field_decl, "name"), v_seen))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("store の項目 " + pyStr(pyGetAttr(v_field_decl, "name")) + " が重なっています。"), pyGetAttr(v_field_decl, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "name")}, pyKwDict()))
			if pyTruthy((!pyIn(pyGetAttr(v_field_decl, "type_name"), g_checker_STORE_TYPES))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らない store の型 "+pyStr(pyGetAttr(v_field_decl, "type_name"))+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "type_name"), g_checker_STORE_TYPES}, pyKwDict()))), "store の型は string、number、boolean、dict のどれかです（例: data: dict default {}）。"), pyGetAttr(v_field_decl, "line")}, pyKwDict())))
			}
			if pyTruthy(pyUnaryOp("not", pyGetAttr(v_field_decl, "has_default"))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("store の項目 " + pyStr(pyGetAttr(v_field_decl, "name")) + " には default が必要です。"), pyGetAttr(v_field_decl, "line")}, pyKwDict())))
			}
			v_value = pyGetAttr(v_field_decl, "default")
			v_ok = pyIndex(pyDictOf("string", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "str"}}, pyKwDict())), "number", func() interface{} {
				tmp4 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
				if !pyTruthy(tmp4) {
					return tmp4
				}
				tmp5 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict())))
				return tmp5
			}(), "boolean", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict())), "dict", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "dict"}}, pyKwDict()))), pyGetAttr(v_field_decl, "type_name"))
			if pyTruthy(pyUnaryOp("not", v_ok)) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("store の項目 " + pyStr(pyGetAttr(v_field_decl, "name")) + " の default が型と合っていません。"), pyGetAttr(v_field_decl, "line")}, pyKwDict())))
			}
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "str"}}, pyKwDict()))) {
				if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_value}, pyKwDict())), int64(4000)) > 0)) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"store の文字列は4000文字以内にしてください。", pyGetAttr(v_field_decl, "line")}, pyKwDict())))
				}
				_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{v_value, pyGetAttr(v_field_decl, "line")}, pyKwDict()))
			}
			if pyTruthy((pyEq(pyGetAttr(v_field_decl, "type_name"), "dict"))) {
				v_validate_store_value = &pyFunc{name: "validate_store_value", fn: pyValidateStoreValue}
				tmp6, tmp7 := pyTry(
					func() (string, interface{}) {
						_ = pyCall(v_validate_store_value, pyMakeArgs([]interface{}{v_field_decl, v_value, pyGetAttr(v_field_decl, "line"), pyGetAttr(v_self, "_current_filename")}, pyKwDict()))
						return "", nil
					},
					[]pyHandler{{types: []string{"SabaError"}, fn: func(exc interface{}) (string, interface{}) {
						v__exc := exc
						_ = v__exc
						var v_exc interface{}
						_ = v_exc
						v_exc = v__exc
						return "", pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyGetAttr(v_exc, "message"), pyGetAttr(v_field_decl, "line")}, pyKwDict())))
					}}},
					nil)
				if tmp6 == "return" {
					return tmp7
				}
				if tmp6 == "break" {
					break
				}
				if tmp6 == "continue" {
					continue
				}
				_ = tmp7
			}
		}
	}
	return nil
}

func fn_checker_Checker__check_histories(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_decl interface{}
	_ = v_decl
	for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "histories")) {
		v_decl = tmp1
		if pyTruthy((pyIn(pyGetAttr(v_decl, "name"), pyGetAttr(v_self, "history_decls")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("history " + pyStr(pyGetAttr(v_decl, "name")) + " が重なっています。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		tmp2 := v_decl
		pySetIndex(pyGetAttr(v_self, "history_decls"), pyGetAttr(v_decl, "name"), tmp2)
		if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1), pyGetAttr(v_decl, "limit")) <= 0 && pyCompare(pyGetAttr(v_decl, "limit"), int64(100000)) <= 0))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"history の limit は1〜100000にしてください。", pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
	}
	return nil
}

func fn_checker_Checker__check_functions(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_builtin_names interface{}
	_ = v_builtin_names
	var v_decl interface{}
	_ = v_decl
	var v_param_name interface{}
	_ = v_param_name
	var v_scope interface{}
	_ = v_scope
	var v_seen interface{}
	_ = v_seen
	var v_type_name interface{}
	_ = v_type_name
	v_builtin_names = g_checker_BUILTIN_NAMES
	for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "functions")) {
		v_decl = tmp1
		if pyTruthy((pyIn(pyGetAttr(v_decl, "name"), pyGetAttr(v_self, "function_decls")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("関数 " + pyStr(pyGetAttr(v_decl, "name")) + " が重なっています。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(pyGetAttr(v_decl, "name"), v_builtin_names))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("関数名 " + pyStr(pyGetAttr(v_decl, "name")) + " は組み込みと重なっています。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		tmp2 := v_decl
		pySetIndex(pyGetAttr(v_self, "function_decls"), pyGetAttr(v_decl, "name"), tmp2)
	}
	for _, tmp3 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "functions")) {
		v_decl = tmp3
		_ = pyCall(pyGetAttr(v_self, "_check_declared_permissions"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "params")}, pyKwDict())), int64(10)) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"関数の引数は10個までです。", pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		v_scope = pyDictOf("bot", "bot", "guild", "guild", "member", "member", "author", "member", "channel", "channel", "message", "message", "interaction", "interaction", "voice", "voice", "thread", "thread", "invite", "invite", "webhook", "webhook", "event", "scheduled_event", "scheduled_event", "scheduled_event", "rule", "automod_rule", "entry", "audit_log_entry", "emoji", "emoji", "sticker", "sticker", "tag", "forum_tag", "stage", "stage_instance", "sound", "soundboard_sound")
		v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
		for _, tmp4 := range pyIter(pyGetAttr(v_decl, "params")) {
			tmp5 := pyUnpack(tmp4, 2)
			v_param_name = tmp5[0]
			v_type_name = tmp5[1]
			if pyTruthy((pyIn(v_param_name, v_seen))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("引数 " + pyStr(v_param_name) + " が重なっています。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{v_param_name}, pyKwDict()))
			if pyTruthy((!pyIn(v_type_name, g_checker_PARAM_TYPES))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", ("知らない引数の型 " + pyStr(v_type_name) + " です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_type_name, g_checker_PARAM_TYPES}, pyKwDict()))), pyGetAttr(v_decl, "line")}, pyKwDict())))
			}
			tmp6 := func() interface{} {
				if pyTruthy((pyIn(v_type_name, pySetOf("dict", "datetime")))) {
					return "record"
				}
				return v_type_name
			}()
			pySetIndex(v_scope, v_param_name, tmp6)
		}
		_ = pyCall(pyGetAttr(v_self, "_inject_store_scope"), pyMakeArgs([]interface{}{v_scope}, pyKwDict()))
		tmp7 := true
		pySetAttr(v_self, "_in_function", tmp7)
		tmp9, tmp10 := pyTry(
			func() (string, interface{}) {
				_ = pyCall(pyGetAttr(v_self, "_check_declared_body"), pyMakeArgs([]interface{}{v_decl, pyGetAttr(v_decl, "body"), v_scope, "function", pyGetAttr(v_decl, "guild_only")}, pyKwDict()))
				return "", nil
			},
			[]pyHandler{},
			func() (string, interface{}) {
				tmp8 := false
				pySetAttr(v_self, "_in_function", tmp8)
				return "", nil
			})
		if tmp9 == "return" {
			return tmp10
		}
		if tmp9 == "break" {
			break
		}
		if tmp9 == "continue" {
			continue
		}
		_ = tmp10
	}
	return nil
}

func fn_checker_Checker__inject_store_scope(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_scope := pyPos(args, 1, "scope", pyMissing)
	_ = v_scope
	if pyTruthy((pyIn("global", pyGetAttr(v_self, "store_decls")))) {
		tmp1 := "store_global"
		pySetIndex(v_scope, "global_store", tmp1)
	}
	if pyTruthy(func() interface{} {
		tmp2 := (pyIn("guild", pyGetAttr(v_self, "store_decls")))
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := (pyIn("guild", v_scope))
		return tmp3
	}()) {
		tmp4 := "store_guild"
		pySetIndex(v_scope, "guild_store", tmp4)
	}
	if pyTruthy(func() interface{} {
		tmp5 := (pyIn("member", pyGetAttr(v_self, "store_decls")))
		if !pyTruthy(tmp5) {
			return tmp5
		}
		tmp6 := func() interface{} {
			tmp7 := (pyIn("member", v_scope))
			if pyTruthy(tmp7) {
				return tmp7
			}
			tmp8 := (pyIn("author", v_scope))
			return tmp8
		}()
		return tmp6
	}()) {
		tmp9 := "store_member"
		pySetIndex(v_scope, "member_store", tmp9)
	}
	return nil
}

func fn_checker_Checker__check_schedules(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_context interface{}
	_ = v_context
	var v_decl interface{}
	_ = v_decl
	var v_scope interface{}
	_ = v_scope
	var v_seen interface{}
	_ = v_seen
	v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "schedules")) {
		v_decl = tmp1
		if pyTruthy((pyIn(pyGetAttr(v_decl, "name"), v_seen))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("schedule " + pyStr(pyGetAttr(v_decl, "name")) + " が重なっています。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "name")}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_declared_permissions"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
		if pyTruthy(pyGetAttr(v_decl, "bot_owner_only")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"schedule には bot_owner_only を書けません（実行者がいないためです）。", pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(pyGetAttr(v_decl, "kind"), "daily"))) {
			if pyTruthy((pyIs(pyCall(&pyFunc{name: "parse_daily_time", fn: func(args *pyArgs) interface{} { return pyParseDailyTime(pyStr(args.pos[0])) }}, pyMakeArgs([]interface{}{pyGetAttr(v_decl, "time_text")}, pyKwDict())), nil))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"daily at は \"07:00\" のような HH:MM 形式で書いてください。", pyGetAttr(v_decl, "line")}, pyKwDict())))
			}
			if pyTruthy((pyIs(pyCall(&pyFunc{name: "load_timezone", fn: func(args *pyArgs) interface{} { return pyLoadTimezone(pyStr(args.pos[0])) }}, pyMakeArgs([]interface{}{pyGetAttr(v_decl, "timezone_name")}, pyKwDict())), nil))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らない timezone "+pyStr(pyGetAttr(v_decl, "timezone_name"))+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_decl, "timezone_name"), fn_checker__available_timezones(pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))), "例: \"Asia/Tokyo\""), pyGetAttr(v_decl, "line")}, pyKwDict())))
			}
		} else {
			if pyTruthy(pyUnaryOp("not", (pyCompare(int64(60), pyGetAttr(v_decl, "interval_seconds")) <= 0 && pyCompare(pyGetAttr(v_decl, "interval_seconds"), pyBinOp("*", int64(7), int64(86400))) <= 0))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"every の間隔は1分〜7日にしてください。", pyGetAttr(v_decl, "line")}, pyKwDict())))
			}
		}
		if pyTruthy(pyGetAttr(v_decl, "per_guild")) {
			v_scope = pyDictOf("guild", "guild", "bot", "bot", "voice", "voice")
			v_context = "schedule"
		} else {
			v_scope = pyDictOf("bot", "bot")
			v_context = "schedule_global"
		}
		_ = pyCall(pyGetAttr(v_self, "_inject_store_scope"), pyMakeArgs([]interface{}{v_scope}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_declared_body"), pyMakeArgs([]interface{}{v_decl, pyGetAttr(v_decl, "body"), v_scope, v_context, pyGetAttr(v_decl, "per_guild")}, pyKwDict()))
	}
	return nil
}

func fn_checker_Checker__check_reminders(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_decl interface{}
	_ = v_decl
	var v_filename interface{}
	_ = v_filename
	var v_param_name interface{}
	_ = v_param_name
	var v_scope interface{}
	_ = v_scope
	var v_seen interface{}
	_ = v_seen
	var v_type_name interface{}
	_ = v_type_name
	for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "reminders")) {
		v_decl = tmp1
		v_filename = pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_decl, "filename", nil}, pyKwDict()))
		if pyTruthy(v_filename) {
			tmp2 := v_filename
			pySetAttr(v_self, "_current_filename", tmp2)
		}
		if pyTruthy((pyIn(pyGetAttr(v_decl, "name"), pyGetAttr(v_self, "reminder_decls")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("reminder " + pyStr(pyGetAttr(v_decl, "name")) + " が重なっています。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(pyGetAttr(v_decl, "name"), pyGetAttr(v_self, "function_decls")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("reminder " + pyStr(pyGetAttr(v_decl, "name")) + " は関数名と重なっています。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		tmp3 := v_decl
		pySetIndex(pyGetAttr(v_self, "reminder_decls"), pyGetAttr(v_decl, "name"), tmp3)
	}
	for _, tmp4 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "reminders")) {
		v_decl = tmp4
		v_filename = pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_decl, "filename", nil}, pyKwDict()))
		if pyTruthy(v_filename) {
			tmp5 := v_filename
			pySetAttr(v_self, "_current_filename", tmp5)
		}
		_ = pyCall(pyGetAttr(v_self, "_check_declared_permissions"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
		if pyTruthy(pyGetAttr(v_decl, "bot_owner_only")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reminder には bot_owner_only を書けません（実行者がいないためです）。", pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "params")}, pyKwDict())), int64(10)) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reminder の引数は10個までです。", pyGetAttr(v_decl, "line")}, pyKwDict())))
		}
		v_scope = pyDictOf("bot", "bot", "guild", "guild", "member", "member", "author", "member", "channel", "channel", "voice", "voice")
		v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
		for _, tmp6 := range pyIter(pyGetAttr(v_decl, "params")) {
			tmp7 := pyUnpack(tmp6, 2)
			v_param_name = tmp7[0]
			v_type_name = tmp7[1]
			if pyTruthy(func() interface{} {
				tmp8 := (pyIn(v_param_name, v_seen))
				if pyTruthy(tmp8) {
					return tmp8
				}
				tmp9 := (pyIn(v_param_name, v_scope))
				return tmp9
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("reminder の引数 " + pyStr(v_param_name) + " が重なっています。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{v_param_name}, pyKwDict()))
			if pyTruthy((!pyIn(v_type_name, g_checker_REMINDER_PARAM_TYPES))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らない reminder の引数の型 "+pyStr(v_type_name)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_type_name, g_checker_REMINDER_PARAM_TYPES}, pyKwDict()))), "reminder の引数には文字列・数値・真偽値・リスト・辞書だけ使えます（保存して再起動後も使うため）。"), pyGetAttr(v_decl, "line")}, pyKwDict())))
			}
			tmp10 := func() interface{} {
				if pyTruthy((pyIn(v_type_name, pySetOf("dict", "datetime")))) {
					return "record"
				}
				return v_type_name
			}()
			pySetIndex(v_scope, v_param_name, tmp10)
		}
		_ = pyCall(pyGetAttr(v_self, "_inject_store_scope"), pyMakeArgs([]interface{}{v_scope}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_declared_body"), pyMakeArgs([]interface{}{v_decl, pyGetAttr(v_decl, "body"), v_scope, "reminder", pyGetAttr(v_decl, "guild_only")}, pyKwDict()))
	}
	return nil
}

func fn_checker_Checker__check_modals(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_field_decl interface{}
	_ = v_field_decl
	var v_modal interface{}
	_ = v_modal
	var v_seen interface{}
	_ = v_seen
	for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "modals")) {
		v_modal = tmp1
		if pyTruthy((pyIn(pyGetAttr(v_modal, "id"), pyGetAttr(v_self, "modal_ids")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("モーダル " + pyStr(pyGetAttr(v_modal, "id")) + " が重なっています。"), pyGetAttr(v_modal, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(pyGetAttr(v_self, "modal_ids"), "add"), pyMakeArgs([]interface{}{pyGetAttr(v_modal, "id")}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp2 := pyUnaryOp("not", pyCall(pyGetAttr(pyGetAttr(v_modal, "title"), "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))
			if pyTruthy(tmp2) {
				return tmp2
			}
			tmp3 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_modal, "title")}, pyKwDict())), int64(45)) > 0)
			return tmp3
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"モーダルの title は1〜45文字にしてください。", pyGetAttr(v_modal, "line")}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_modal, "fields")}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_modal, "fields")}, pyKwDict())), int64(5)) <= 0))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"モーダルの field は1〜5件にしてください。", pyGetAttr(v_modal, "line")}, pyKwDict())))
		}
		v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
		for _, tmp4 := range pyIter(pyGetAttr(v_modal, "fields")) {
			v_field_decl = tmp4
			if pyTruthy(func() interface{} {
				tmp5 := (pyIn(pyGetAttr(v_field_decl, "name"), v_seen))
				if pyTruthy(tmp5) {
					return tmp5
				}
				tmp6 := (pyIn(pyGetAttr(v_field_decl, "name"), pyIndex(g_checker_CONTEXTS, "modal")))
				if pyTruthy(tmp6) {
					return tmp6
				}
				tmp7 := (pyIn((pyStr(pyGetAttr(v_field_decl, "name")) + "_values"), v_seen))
				return tmp7
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("フィールド " + pyStr(pyGetAttr(v_field_decl, "name")) + " が重なっています。"), pyGetAttr(v_field_decl, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "name")}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{(pyStr(pyGetAttr(v_field_decl, "name")) + "_values")}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_self, "_check_modal_field"), pyMakeArgs([]interface{}{v_field_decl}, pyKwDict()))
		}
	}
	return nil
}

func fn_checker_Checker__check_modal_field(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_field_decl := pyPos(args, 1, "field_decl", pyMissing)
	_ = v_field_decl
	var v_channel_type interface{}
	_ = v_channel_type
	var v_defaults interface{}
	_ = v_defaults
	var v_ext interface{}
	_ = v_ext
	var v_line interface{}
	_ = v_line
	var v_max_values interface{}
	_ = v_max_values
	var v_min_values interface{}
	_ = v_min_values
	var v_scope interface{}
	_ = v_scope
	var v_value interface{}
	_ = v_value
	v_line = pyGetAttr(v_field_decl, "line")
	if pyTruthy(func() interface{} {
		tmp1 := pyUnaryOp("not", pyCall(pyGetAttr(pyGetAttr(v_field_decl, "label"), "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "label")}, pyKwDict())), int64(45)) > 0)
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"フィールドの label は1〜45文字にしてください。", v_line}, pyKwDict())))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "description")}, pyKwDict())), int64(100)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"フィールドの description は100文字以内にしてください。", v_line}, pyKwDict())))
	}
	if pyTruthy((!pyIn(pyGetAttr(v_field_decl, "kind"), g_checker_MODAL_FIELD_KINDS))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"フィールドの type は text、select、user_select、role_select、channel_select、mentionable_select、file_upload のどれかです。", v_line}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "label"), v_line}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "description"), v_line}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "placeholder"), v_line}, pyKwDict()))
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "placeholder")}, pyKwDict())), int64(100)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"placeholder は100文字以内にしてください。", v_line}, pyKwDict())))
	}
	if pyTruthy((!pyIs(pyGetAttr(v_field_decl, "default_expr"), nil))) {
		v_scope = pyDictOf("bot", "bot", "guild", "guild", "member", "member", "author", "member", "channel", "channel", "message", "message", "interaction", "interaction")
		_ = pyCall(pyGetAttr(v_self, "_inject_store_scope"), pyMakeArgs([]interface{}{v_scope}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "default_expr"), v_scope, "function"}, pyKwDict()))
	}
	if pyTruthy((pyEq(pyGetAttr(v_field_decl, "kind"), "text"))) {
		if pyTruthy((!pyIn(pyGetAttr(v_field_decl, "style"), pySetOf("short", "paragraph")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"フィールドの style は short か paragraph です。", v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp3 := pyGetAttr(v_field_decl, "options")
			if pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := pyGetAttr(v_field_decl, "channel_types")
			return tmp4
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"テキスト入力に option / channel_types は書けません。", v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp5 := (!pyIs(pyGetAttr(v_field_decl, "min_values"), nil))
			if pyTruthy(tmp5) {
				return tmp5
			}
			tmp6 := (!pyIs(pyGetAttr(v_field_decl, "max_values"), nil))
			if pyTruthy(tmp6) {
				return tmp6
			}
			tmp7 := (!pyIs(pyGetAttr(v_field_decl, "max_size"), nil))
			if pyTruthy(tmp7) {
				return tmp7
			}
			tmp8 := pyGetAttr(v_field_decl, "extensions")
			return tmp8
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"テキスト入力に min_values / max_values / max_size / extensions は書けません。", v_line}, pyKwDict())))
		}
		for _, tmp9 := range pyIter(pyTupleOf(pyGetAttr(v_field_decl, "min_length"), pyGetAttr(v_field_decl, "max_length"))) {
			v_value = tmp9
			if pyTruthy(func() interface{} {
				tmp10 := (!pyIs(v_value, nil))
				if !pyTruthy(tmp10) {
					return tmp10
				}
				tmp11 := pyUnaryOp("not", (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(4000)) <= 0))
				return tmp11
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_length と max_length は0〜4000です。", v_line}, pyKwDict())))
			}
		}
		if pyTruthy(func() interface{} {
			tmp12 := (!pyIs(pyGetAttr(v_field_decl, "min_length"), nil))
			if !pyTruthy(tmp12) {
				return tmp12
			}
			tmp13 := (!pyIs(pyGetAttr(v_field_decl, "max_length"), nil))
			if !pyTruthy(tmp13) {
				return tmp13
			}
			tmp14 := (pyCompare(pyGetAttr(v_field_decl, "min_length"), pyGetAttr(v_field_decl, "max_length")) > 0)
			return tmp14
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_length が max_length より大きくなっています。", v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp15 := (!pyIs(pyGetAttr(v_field_decl, "max_length"), nil))
			if !pyTruthy(tmp15) {
				return tmp15
			}
			tmp16 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "default")}, pyKwDict())), pyGetAttr(v_field_decl, "max_length")) > 0)
			return tmp16
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default が max_length を超えています。", v_line}, pyKwDict())))
		}
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "default")}, pyKwDict())), int64(4000)) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default は4000文字以内にしてください。", v_line}, pyKwDict())))
		}
		return nil
	}
	if pyTruthy((!pyEq(pyGetAttr(v_field_decl, "style"), "short"))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"style はテキスト入力だけに書けます。", v_line}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp17 := (!pyIs(pyGetAttr(v_field_decl, "min_length"), nil))
		if pyTruthy(tmp17) {
			return tmp17
		}
		tmp18 := (!pyIs(pyGetAttr(v_field_decl, "max_length"), nil))
		return tmp18
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_length / max_length はテキスト入力だけに書けます。", v_line}, pyKwDict())))
	}
	v_min_values = pyGetAttr(v_field_decl, "min_values")
	v_max_values = pyGetAttr(v_field_decl, "max_values")
	if pyTruthy((pyEq(pyGetAttr(v_field_decl, "kind"), "file_upload"))) {
		if pyTruthy(pyGetAttr(v_field_decl, "placeholder")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"file_upload に placeholder は書けません。", v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp19 := pyGetAttr(v_field_decl, "options")
			if pyTruthy(tmp19) {
				return tmp19
			}
			tmp20 := pyGetAttr(v_field_decl, "channel_types")
			return tmp20
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"file_upload に option / channel_types は書けません。", v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp21 := pyGetAttr(v_field_decl, "default")
			if pyTruthy(tmp21) {
				return tmp21
			}
			tmp22 := (!pyIs(pyGetAttr(v_field_decl, "default_expr"), nil))
			return tmp22
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"file_upload に default は書けません。", v_line}, pyKwDict())))
		}
		if pyTruthy((pyIs(v_min_values, nil))) {
			v_min_values = func() interface{} {
				if pyTruthy(pyGetAttr(v_field_decl, "required")) {
					return int64(1)
				}
				return int64(0)
			}()
		}
		if pyTruthy((pyIs(v_max_values, nil))) {
			v_max_values = int64(1)
		}
		if pyTruthy(func() interface{} {
			tmp23 := pyUnaryOp("not", (pyCompare(int64(0), v_min_values) <= 0 && pyCompare(v_min_values, int64(10)) <= 0))
			if pyTruthy(tmp23) {
				return tmp23
			}
			tmp24 := pyUnaryOp("not", (pyCompare(int64(1), v_max_values) <= 0 && pyCompare(v_max_values, int64(10)) <= 0))
			return tmp24
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"file_upload の min_values は0〜10、max_values は1〜10です。", v_line}, pyKwDict())))
		}
		if pyTruthy((pyCompare(v_min_values, v_max_values) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_values が max_values より大きくなっています。", v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp25 := pyGetAttr(v_field_decl, "required")
			if !pyTruthy(tmp25) {
				return tmp25
			}
			tmp26 := (pyCompare(v_min_values, int64(1)) < 0)
			return tmp26
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"required の file_upload は min_values を1以上にしてください。", v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp27 := (!pyIs(pyGetAttr(v_field_decl, "max_size"), nil))
			if !pyTruthy(tmp27) {
				return tmp27
			}
			tmp28 := pyUnaryOp("not", (pyCompare(int64(1), pyGetAttr(v_field_decl, "max_size")) <= 0 && pyCompare(pyGetAttr(v_field_decl, "max_size"), g_checker_MODAL_FILE_MAX_SIZE) <= 0))
			return tmp28
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"file_upload の max_size は1〜25000000バイトにしてください。", v_line}, pyKwDict())))
		}
		for _, tmp29 := range pyIter(pyGetAttr(v_field_decl, "extensions")) {
			v_ext = tmp29
			if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(&pyModule{name: "re"}, "fullmatch"), pyMakeArgs([]interface{}{"[A-Za-z0-9]{1,16}", v_ext}, pyKwDict())))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("拡張子 " + pyStr(v_ext) + " の書き方が正しくありません。"), v_line}, pyKwDict())))
			}
		}
		tmp30 := v_min_values
		pySetAttr(v_field_decl, "min_values", tmp30)
		tmp31 := v_max_values
		pySetAttr(v_field_decl, "max_values", tmp31)
		return nil
	}
	if pyTruthy(func() interface{} {
		tmp32 := (!pyIs(pyGetAttr(v_field_decl, "max_size"), nil))
		if pyTruthy(tmp32) {
			return tmp32
		}
		tmp33 := pyGetAttr(v_field_decl, "extensions")
		return tmp33
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"max_size / extensions は file_upload だけに書けます。", v_line}, pyKwDict())))
	}
	if pyTruthy((pyIs(v_min_values, nil))) {
		v_min_values = func() interface{} {
			if pyTruthy(pyGetAttr(v_field_decl, "required")) {
				return int64(1)
			}
			return int64(0)
		}()
	}
	if pyTruthy((pyIs(v_max_values, nil))) {
		v_max_values = int64(1)
	}
	if pyTruthy(func() interface{} {
		tmp34 := pyUnaryOp("not", (pyCompare(int64(0), v_min_values) <= 0 && pyCompare(v_min_values, int64(25)) <= 0))
		if pyTruthy(tmp34) {
			return tmp34
		}
		tmp35 := pyUnaryOp("not", (pyCompare(int64(1), v_max_values) <= 0 && pyCompare(v_max_values, int64(25)) <= 0))
		return tmp35
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_values は0〜25、max_values は1〜25です。", v_line}, pyKwDict())))
	}
	if pyTruthy((pyCompare(v_min_values, v_max_values) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_values が max_values より大きくなっています。", v_line}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp36 := pyGetAttr(v_field_decl, "required")
		if !pyTruthy(tmp36) {
			return tmp36
		}
		tmp37 := (pyCompare(v_min_values, int64(1)) < 0)
		return tmp37
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"required の選択メニューは min_values を1以上にしてください。", v_line}, pyKwDict())))
	}
	tmp38 := v_min_values
	pySetAttr(v_field_decl, "min_values", tmp38)
	tmp39 := v_max_values
	pySetAttr(v_field_decl, "max_values", tmp39)
	if pyTruthy((pyEq(pyGetAttr(v_field_decl, "kind"), "select"))) {
		if pyTruthy(pyGetAttr(v_field_decl, "channel_types")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"channel_types は channel_select だけに書けます。", v_line}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_check_select_options"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "options"), v_line, pyDictOf(), "function", pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{}, pyKwDict())), false}, pyKwDict("persistent", false)))
		if pyTruthy((pyCompare(v_max_values, pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "options")}, pyKwDict()))) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"max_values は option の件数以下にしてください。", v_line}, pyKwDict())))
		}
		v_defaults = func() interface{} {
			out := &pyList{}
			var v_o interface{}
			_ = v_o
			for _, tmp1 := range pyIter(pyGetAttr(v_field_decl, "options")) {
				v_o = tmp1
				if !pyTruthy(pyGetAttr(v_o, "default")) {
					continue
				}
				out.items = append(out.items, v_o)
			}
			return out
		}()
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_defaults}, pyKwDict())), v_max_values) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default の option が max_values を超えています。", v_line}, pyKwDict())))
		}
	} else {
		if pyTruthy(pyGetAttr(v_field_decl, "options")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"対象を選ぶ選択メニューに option は書けません。", v_line}, pyKwDict())))
		}
		if pyTruthy((pyEq(pyGetAttr(v_field_decl, "kind"), "channel_select"))) {
			for _, tmp40 := range pyIter(pyGetAttr(v_field_decl, "channel_types")) {
				v_channel_type = tmp40
				if pyTruthy((!pyIn(v_channel_type, g_checker_CHANNEL_TYPES))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", ("知らないチャンネルの種類 "+pyStr(v_channel_type)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_channel_type, g_checker_CHANNEL_TYPES}, pyKwDict()))), "使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{g_checker_CHANNEL_TYPES}, pyKwDict()))}, pyKwDict()))), " です。"), v_line}, pyKwDict())))
				}
			}
		} else {
			if pyTruthy(pyGetAttr(v_field_decl, "channel_types")) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"channel_types は channel_select だけに書けます。", v_line}, pyKwDict())))
			}
		}
	}
	return nil
}

func fn_checker_Checker__check_component_handlers(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_seen_handlers := pyPos(args, 1, "seen_handlers", pyMissing)
	_ = v_seen_handlers
	var v_component_id interface{}
	_ = v_component_id
	var v_entries interface{}
	_ = v_entries
	var v_event interface{}
	_ = v_event
	var v_kind interface{}
	_ = v_kind
	var v_known interface{}
	_ = v_known
	var v_line interface{}
	_ = v_line
	var v_needs_handler interface{}
	_ = v_needs_handler
	var v_target_id interface{}
	_ = v_target_id
	for _, tmp1 := range pyIter(pyCall(pyGetAttr(pyGetAttr(v_self, "component_ids"), "items"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
		tmp2 := pyUnpack(tmp1, 2)
		v_kind = tmp2[0]
		v_entries = tmp2[1]
		for _, tmp3 := range pyIter(v_entries) {
			tmp4 := pyUnpack(tmp3, 3)
			v_component_id = tmp4[0]
			v_line = tmp4[1]
			v_needs_handler = tmp4[2]
			if pyTruthy(func() interface{} {
				tmp5 := v_needs_handler
				if !pyTruthy(tmp5) {
					return tmp5
				}
				tmp6 := (!pyIn(pyTupleOf(v_kind, v_component_id), v_seen_handlers))
				return tmp6
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_kind) + " " + pyStr(v_component_id) + " に対応する on " + pyStr(v_kind) + " " + pyStr(v_component_id) + " が必要です。"), v_line}, pyKwDict())))
			}
		}
	}
	for _, tmp7 := range pyIter(v_seen_handlers) {
		tmp8 := pyUnpack(tmp7, 2)
		v_event = tmp8[0]
		v_target_id = tmp8[1]
		if pyTruthy((pyIn(v_event, pySetOf("button", "select")))) {
			v_known = func() interface{} {
				out := &pySet{}
				var v_entry interface{}
				_ = v_entry
				for _, tmp1 := range pyIter(pyIndex(pyGetAttr(v_self, "component_ids"), v_event)) {
					v_entry = tmp1
					out.add(pyIndex(v_entry, int64(0)))
				}
				return out
			}()
			if pyTruthy((!pyIn(v_target_id, v_known))) {
				_ = pyCall(pyGetAttr(pyGetAttr(v_self, "warnings"), "append"), pyMakeArgs([]interface{}{("on " + pyStr(v_event) + " " + pyStr(v_target_id) + " に対応する部品がこのファイルにありません。")}, pyKwDict()))
			}
		}
	}
	return nil
}

func fn_checker_Checker__check_bot_settings(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_bot := pyPos(args, 1, "bot", pyMissing)
	_ = v_bot
	var v_entry interface{}
	_ = v_entry
	var v_guild_id interface{}
	_ = v_guild_id
	var v_host interface{}
	_ = v_host
	var v_lowered interface{}
	_ = v_lowered
	var v_name interface{}
	_ = v_name
	var v_owner_id interface{}
	_ = v_owner_id
	var v_parsed_local interface{}
	_ = v_parsed_local
	var v_problem interface{}
	_ = v_problem
	var v_seen interface{}
	_ = v_seen
	var v_seen_env interface{}
	_ = v_seen_env
	var v_seen_external interface{}
	_ = v_seen_external
	var v_seen_hosts interface{}
	_ = v_seen_hosts
	var v_seen_local interface{}
	_ = v_seen_local
	var v_seen_override interface{}
	_ = v_seen_override
	var v_seen_owners interface{}
	_ = v_seen_owners
	var v_shard_id interface{}
	_ = v_shard_id
	if pyTruthy((!pyIs(pyGetAttr(v_bot, "prefix"), nil))) {
		_ = pyCall(pyGetAttr(v_self, "_check_prefix_text"), pyMakeArgs([]interface{}{pyGetAttr(v_bot, "prefix"), pyGetAttr(v_bot, "line")}, pyKwDict()))
	}
	if pyTruthy((!pyIn(pyGetAttr(v_bot, "sync_mode"), pySetOf("global", "guilds", "manual")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"command_sync は global、guilds、manual のどれかです。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp1 := range pyIter(pyGetAttr(v_bot, "sync_guild_ids")) {
		v_guild_id = tmp1
		if pyTruthy(pyUnaryOp("not", fn_commands_is_guild_id(pyMakeArgs([]interface{}{v_guild_id}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"command_sync guilds にはサーバーID（17〜20桁の数字）を書いてください。", pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_guild_id, v_seen))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"command_sync guilds のサーバーIDが重なっています。", pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{v_guild_id}, pyKwDict()))
	}
	if pyTruthy(pyGetAttr(v_bot, "presence_status")) {
		_ = pyCall(pyGetAttr(v_self, "_check_presence_values"), pyMakeArgs([]interface{}{pyGetAttr(v_bot, "presence_status"), pyGetAttr(v_bot, "presence_activity"), pyGetAttr(v_bot, "presence_text"), pyGetAttr(v_bot, "presence_url"), pyGetAttr(v_bot, "line")}, pyKwDict()))
	}
	if pyTruthy(func() interface{} {
		tmp2 := pyGetAttr(v_bot, "voice_recording")
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := (!pyIn("guild_voice_states", pyGetAttr(v_bot, "intents")))
		return tmp3
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"voice_recording enabled には intents に guild_voice_states が必要です。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp4 := (pyEq(pyGetAttr(v_bot, "sync_mode"), "guilds"))
		if !pyTruthy(tmp4) {
			return tmp4
		}
		tmp5 := pyUnaryOp("not", pyGetAttr(v_bot, "sync_guild_ids"))
		return tmp5
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"command_sync guilds にはサーバーIDが必要です。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy((pyIs(pyCall(&pyFunc{name: "load_timezone", fn: func(args *pyArgs) interface{} { return pyLoadTimezone(pyStr(args.pos[0])) }}, pyMakeArgs([]interface{}{pyGetAttr(v_bot, "timezone_name")}, pyKwDict())), nil))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らない timezone "+pyStr(pyGetAttr(v_bot, "timezone_name"))+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_bot, "timezone_name"), fn_checker__available_timezones(pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))), "例: timezone \"Asia/Tokyo\""), pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy((!pyIn(pyGetAttr(v_bot, "shard_mode"), pySetOf("", "auto", "manual")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sharding は auto、manual、off のどれかです。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp6 := (pyEq(pyGetAttr(v_bot, "shard_mode"), "manual"))
		if !pyTruthy(tmp6) {
			return tmp6
		}
		tmp7 := (pyIs(pyGetAttr(v_bot, "shard_count"), nil))
		return tmp7
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sharding manual には count が必要です（例: sharding manual count 4）。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp8 := (!pyIs(pyGetAttr(v_bot, "shard_count"), nil))
		if !pyTruthy(tmp8) {
			return tmp8
		}
		tmp9 := pyUnaryOp("not", (pyCompare(int64(1), pyGetAttr(v_bot, "shard_count")) <= 0 && pyCompare(pyGetAttr(v_bot, "shard_count"), int64(1024)) <= 0))
		return tmp9
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sharding count は1〜1024にしてください。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy((!pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{pyGetAttr(v_bot, "shard_ids")}, pyKwDict()))}, pyKwDict())), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_bot, "shard_ids")}, pyKwDict()))))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sharding ids が重なっています。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	for _, tmp10 := range pyIter(pyGetAttr(v_bot, "shard_ids")) {
		v_shard_id = tmp10
		if pyTruthy(func() interface{} {
			tmp11 := (pyCompare(v_shard_id, int64(0)) < 0)
			if pyTruthy(tmp11) {
				return tmp11
			}
			tmp12 := func() interface{} {
				tmp13 := (!pyIs(pyGetAttr(v_bot, "shard_count"), nil))
				if !pyTruthy(tmp13) {
					return tmp13
				}
				tmp14 := (pyCompare(v_shard_id, pyGetAttr(v_bot, "shard_count")) >= 0)
				return tmp14
			}()
			return tmp12
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sharding ids は0以上、count 未満にしてください。", pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
	}
	if pyTruthy(func() interface{} {
		tmp15 := pyGetAttr(v_bot, "shard_ids")
		if !pyTruthy(tmp15) {
			return tmp15
		}
		tmp16 := pyUnaryOp("not", pyGetAttr(v_bot, "shard_mode"))
		return tmp16
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sharding ids は sharding auto / manual と一緒に書いてください。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy((pyIs(pyCall(&pyFunc{name: "normalize_level", fn: func(args *pyArgs) interface{} { return pyNormalizeLevel(pyStr(args.pos[0])) }}, pyMakeArgs([]interface{}{pyGetAttr(v_bot, "log_level")}, pyKwDict())), nil))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"logging level は debug、info、warn、error のどれかです。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy((!pyIn(pyGetAttr(v_bot, "log_format"), pyLogFormats))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"logging format は text か json です。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_bot, "http_allow_hosts")}, pyKwDict())), int64(50)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http allow は50件までです。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	v_seen_hosts = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp17 := range pyIter(pyGetAttr(v_bot, "http_allow_hosts")) {
		v_host = tmp17
		if pyTruthy(pyUnaryOp("not", pyCall(&pyFunc{name: "valid_allow_host", fn: func(args *pyArgs) interface{} { return pyValidAllowHost(pyStr(args.pos[0])) }}, pyMakeArgs([]interface{}{v_host}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("http allow のホスト " + pyStr(v_host) + " が正しくありません（例: allow \"api.example.com\"、サブドメインは \"*.example.com\"）。"), pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		v_lowered = pyCall(pyGetAttr(v_host, "lower"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((pyIn(v_lowered, v_seen_hosts))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("http allow " + pyStr(v_host) + " が重なっています。"), pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_hosts, "add"), pyMakeArgs([]interface{}{v_lowered}, pyKwDict()))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_bot, "http_allow_local")}, pyKwDict())), int64(50)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http allow_local は50件までです。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	v_seen_local = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp18 := range pyIter(pyGetAttr(v_bot, "http_allow_local")) {
		v_entry = tmp18
		v_parsed_local = pyCall(&pyFunc{name: "parse_allow_local", fn: func(args *pyArgs) interface{} { return pyParseAllowLocal(pyStr(args.pos[0])) }}, pyMakeArgs([]interface{}{v_entry}, pyKwDict()))
		if pyTruthy((pyIs(v_parsed_local, nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("http allow_local の指定 " + pyStr(v_entry) + " が正しくありません。ループバックのホスト:ポートを書いてください（例: allow_local \"127.0.0.1:11434\"）。ワイルドカードやプライベートLAN・メタデータ宛先は書けません。"), pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_parsed_local, v_seen_local))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("http allow_local " + pyStr(v_entry) + " が重なっています。"), pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_local, "add"), pyMakeArgs([]interface{}{v_parsed_local}, pyKwDict()))
	}
	if pyTruthy(pyUnaryOp("not", (pyCompare(0.1, pyGetAttr(v_bot, "http_timeout")) <= 0 && pyCompare(pyGetAttr(v_bot, "http_timeout"), int64(30)) <= 0))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http timeout は0.1〜30秒にしてください。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1024), pyGetAttr(v_bot, "http_max_bytes")) <= 0 && pyCompare(pyGetAttr(v_bot, "http_max_bytes"), int64(1048576)) <= 0))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http max_bytes は1024〜1048576にしてください。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy((!pyIn(pyGetAttr(v_bot, "reminder_restart"), pySetOf("fire", "skip")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reminder_restart は fire か skip です。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_bot, "env_allow")}, pyKwDict())), int64(50)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"env allow は50件までです。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	v_seen_env = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp19 := range pyIter(pyGetAttr(v_bot, "env_allow")) {
		v_name = tmp19
		v_problem = fn_env_config_env_name_problem(pyMakeArgs([]interface{}{v_name}, pyKwDict()))
		if pyTruthy((!pyIs(v_problem, nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{v_problem, pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_name, v_seen_env))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("env allow " + pyStr(v_name) + " が重なっています。"), pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_env, "add"), pyMakeArgs([]interface{}{v_name}, pyKwDict()))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_bot, "env_override")}, pyKwDict())), int64(50)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"env override は50件までです。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	v_seen_override = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp20 := range pyIter(pyGetAttr(v_bot, "env_override")) {
		v_name = tmp20
		v_problem = fn_env_config_env_name_problem(pyMakeArgs([]interface{}{v_name}, pyKwDict()))
		if pyTruthy((!pyIs(v_problem, nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{v_problem, pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_name, v_seen_override))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("env override " + pyStr(v_name) + " が重なっています。"), pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_override, "add"), pyMakeArgs([]interface{}{v_name}, pyKwDict()))
		if pyTruthy((!pyIn(v_name, v_seen_env))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("env override " + pyStr(v_name) + " は env allow にも書いてください（例: env { allow \"" + pyStr(v_name) + "\" override \"" + pyStr(v_name) + "\" }）。上書きできるのは、読むことを許可した非秘密の設定だけです。"), pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
	}
	if pyTruthy(func() interface{} {
		tmp21 := pyGetAttr(v_bot, "owner_env")
		if !pyTruthy(tmp21) {
			return tmp21
		}
		tmp22 := (pyIn(pyGetAttr(v_bot, "owner_env"), v_seen_override))
		return tmp22
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"owner_env の環境変数は env override できません。Botオーナーの判定は上書きの影響を受けないため、紛らわしい宣言は弾きます。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	v_seen_owners = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp23 := range pyIter(pyGetAttr(v_bot, "owner_ids")) {
		v_owner_id = tmp23
		if pyTruthy(pyUnaryOp("not", fn_commands_is_guild_id(pyMakeArgs([]interface{}{v_owner_id}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"owner_id にはユーザーID（17〜20桁の数字）を書いてください。", pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_owner_id, v_seen_owners))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"owner_id が重なっています。", pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_owners, "add"), pyMakeArgs([]interface{}{v_owner_id}, pyKwDict()))
	}
	if pyTruthy(pyGetAttr(v_bot, "owner_env")) {
		v_problem = fn_env_config_env_name_problem(pyMakeArgs([]interface{}{pyGetAttr(v_bot, "owner_env")}, pyKwDict()))
		if pyTruthy((!pyIs(v_problem, nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{v_problem, pyGetAttr(v_bot, "line")}, pyKwDict())))
		}
	}
	if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1), pyGetAttr(v_bot, "speech_max_chars")) <= 0 && pyCompare(pyGetAttr(v_bot, "speech_max_chars"), int64(2000)) <= 0))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"speech max_chars は1〜2000にしてください（既定は200。環境変数 SABA_TTS_MAX_CHARS でも上書きできます）。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy((!pyIn(pyGetAttr(v_bot, "speech_on_exceed"), pySetOf("error", "truncate", "split")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"speech on_exceed は error、truncate、split のどれかです。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_bot, "external_commands")}, pyKwDict())), int64(20)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"external_commands allow は20件までです。", pyGetAttr(v_bot, "line")}, pyKwDict())))
	}
	v_seen_external = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp24 := range pyIter(pyGetAttr(v_bot, "external_commands")) {
		v_entry = tmp24
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(&pyModule{name: "re"}, "fullmatch"), pyMakeArgs([]interface{}{"[a-z][a-z0-9_-]{0,31}", pyGetAttr(v_entry, "name")}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"external_commands の名前は小文字の英数字、-、_ の1〜32文字にしてください。", pyGetAttr(v_entry, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(pyGetAttr(v_entry, "name"), v_seen_external))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("external_commands " + pyStr(pyGetAttr(v_entry, "name")) + " が重なっています。"), pyGetAttr(v_entry, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_external, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_entry, "name")}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp25 := pyUnaryOp("not", pyCall(pyGetAttr(pyGetAttr(v_entry, "command"), "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))
			if pyTruthy(tmp25) {
				return tmp25
			}
			tmp26 := pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
				out := &pyList{}
				var v_ch interface{}
				_ = v_ch
				for _, tmp1 := range pyIter(pyGetAttr(v_entry, "command")) {
					v_ch = tmp1
					out.items = append(out.items, pyCall(pyGetAttr(v_ch, "isspace"), pyMakeArgs([]interface{}{}, pyKwDict())))
				}
				return out
			}()}, pyKwDict()))
			if pyTruthy(tmp26) {
				return tmp26
			}
			tmp27 := (pyIn("\u0000", pyGetAttr(v_entry, "command")))
			return tmp27
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"external_commands command には実行ファイルの場所を1つだけ書いてください（シェルは使いません。引数は run_external のリストで渡します）。", pyGetAttr(v_entry, "line")}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", (pyCompare(0.1, pyGetAttr(v_entry, "timeout_seconds")) <= 0 && pyCompare(pyGetAttr(v_entry, "timeout_seconds"), int64(60)) <= 0))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"external_commands timeout は0.1〜60秒にしてください。", pyGetAttr(v_entry, "line")}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1024), pyGetAttr(v_entry, "max_output_bytes")) <= 0 && pyCompare(pyGetAttr(v_entry, "max_output_bytes"), int64(1048576)) <= 0))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"external_commands max_output_bytes は1024〜1048576にしてください。", pyGetAttr(v_entry, "line")}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", (pyCompare(int64(0), pyGetAttr(v_entry, "max_input_bytes")) <= 0 && pyCompare(pyGetAttr(v_entry, "max_input_bytes"), int64(1048576)) <= 0))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"external_commands max_input_bytes は0〜1048576にしてください。", pyGetAttr(v_entry, "line")}, pyKwDict())))
		}
	}
	return nil
}

func fn_checker_Checker__check_presence_values(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_status := pyPos(args, 1, "status", pyMissing)
	_ = v_status
	v_activity := pyPos(args, 2, "activity", pyMissing)
	_ = v_activity
	v_text := pyPos(args, 3, "text", pyMissing)
	_ = v_text
	v_url := pyPos(args, 4, "url", pyMissing)
	_ = v_url
	v_line := pyPos(args, 5, "line", pyMissing)
	_ = v_line
	if pyTruthy((!pyIn(v_status, g_commands_PRESENCE_STATUSES))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"プレゼンスの状態は online、idle、dnd、invisible、offline のどれかです。", v_line}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp1 := v_activity
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (!pyIn(v_activity, g_commands_ACTIVITY_TYPES))
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"アクティビティは playing、streaming、listening、watching、competing、custom、none のどれかです。", v_line}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp3 := v_activity
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := (!pyEq(v_activity, "none"))
		if !pyTruthy(tmp4) {
			return tmp4
		}
		tmp5 := pyUnaryOp("not", pyCall(pyGetAttr(v_text, "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))
		return tmp5
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"アクティビティの文章が空です。", v_line}, pyKwDict())))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(128)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"アクティビティの文章は128文字以内にしてください。", v_line}, pyKwDict())))
	}
	if pyTruthy((pyEq(v_activity, "streaming"))) {
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_url, "startswith"), pyMakeArgs([]interface{}{"https://"}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"streaming には https の url が必要です（例: url \"https://twitch.tv/example\"）。", v_line}, pyKwDict())))
		}
	} else {
		if pyTruthy(v_url) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"url は streaming のときだけ書けます。", v_line}, pyKwDict())))
		}
	}
	_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{v_text, v_line}, pyKwDict()))
	return nil
}

func fn_checker_Checker__check_prefix_text(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_prefix := pyPos(args, 1, "prefix", pyMissing)
	_ = v_prefix
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	if pyTruthy(func() interface{} {
		tmp1 := pyUnaryOp("not", v_prefix)
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_prefix}, pyKwDict())), int64(5)) > 0)
		if pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
			out := &pyList{}
			var v_ch interface{}
			_ = v_ch
			for _, tmp1 := range pyIter(v_prefix) {
				v_ch = tmp1
				out.items = append(out.items, pyCall(pyGetAttr(v_ch, "isspace"), pyMakeArgs([]interface{}{}, pyKwDict())))
			}
			return out
		}()}, pyKwDict()))
		return tmp3
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix は空白を含まない1〜5文字にしてください（例: prefix \"!\"）。", v_line}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp4 := pyCall(pyGetAttr(v_prefix, "startswith"), pyMakeArgs([]interface{}{"/"}, pyKwDict()))
		if pyTruthy(tmp4) {
			return tmp4
		}
		tmp5 := pyCall(pyGetAttr(v_prefix, "startswith"), pyMakeArgs([]interface{}{"<@"}, pyKwDict()))
		return tmp5
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix に / やメンションは使えません。", v_line}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{v_prefix, v_line}, pyKwDict()))
	return nil
}

func fn_checker_Checker__check_all_commands(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_alias interface{}
	_ = v_alias
	var v_command interface{}
	_ = v_command
	var v_group interface{}
	_ = v_group
	var v_kind interface{}
	_ = v_kind
	var v_program interface{}
	_ = v_program
	var v_seen interface{}
	_ = v_seen
	var v_seen_prefix interface{}
	_ = v_seen_prefix
	var v_seen_top interface{}
	_ = v_seen_top
	v_program = pyGetAttr(v_self, "program")
	v_seen_top = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp1 := range pyIter(pyGetAttr(v_program, "commands")) {
		v_command = tmp1
		_ = pyCall(pyGetAttr(v_self, "_check_command_name"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "name"), pyGetAttr(v_command, "line")}, pyKwDict()))
		if pyTruthy((pyIn(pyGetAttr(v_command, "name"), v_seen_top))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("コマンド " + pyStr(pyGetAttr(v_command, "name")) + " が重なっています。"), pyGetAttr(v_command, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_top, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "name")}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_command"), pyMakeArgs([]interface{}{v_command}, pyKwDict()))
	}
	for _, tmp2 := range pyIter(pyGetAttr(v_program, "command_groups")) {
		v_group = tmp2
		_ = pyCall(pyGetAttr(v_self, "_check_command_name"), pyMakeArgs([]interface{}{pyGetAttr(v_group, "name"), pyGetAttr(v_group, "line")}, pyKwDict()))
		if pyTruthy((pyIn(pyGetAttr(v_group, "name"), v_seen_top))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("コマンド " + pyStr(pyGetAttr(v_group, "name")) + " が重なっています。"), pyGetAttr(v_group, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_top, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_group, "name")}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_group"), pyMakeArgs([]interface{}{v_group}, pyKwDict()))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_seen_top}, pyKwDict())), int64(100)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"スラッシュコマンドは100件までです。", func() interface{} {
			if pyTruthy(pyGetAttr(v_program, "bot")) {
				return pyGetAttr(pyGetAttr(v_program, "bot"), "line")
			}
			return int64(1)
		}()}, pyKwDict())))
	}
	for _, tmp3 := range pyIter(pyTupleOf("context_user", "context_message")) {
		v_kind = tmp3
		v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
		for _, tmp4 := range pyIter(pyGetAttr(v_program, "context_menus")) {
			v_command = tmp4
			if pyTruthy((!pyEq(pyGetAttr(v_command, "kind"), v_kind))) {
				continue
			}
			if pyTruthy((pyIn(pyGetAttr(v_command, "name"), v_seen))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("コンテキストメニュー " + pyStr(pyGetAttr(v_command, "name")) + " が重なっています。"), pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "name")}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_self, "_check_command"), pyMakeArgs([]interface{}{v_command}, pyKwDict()))
		}
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_seen}, pyKwDict())), int64(15)) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"コンテキストメニューは種類ごとに15件までです。", func() interface{} {
				if pyTruthy(pyGetAttr(v_program, "bot")) {
					return pyGetAttr(pyGetAttr(v_program, "bot"), "line")
				}
				return int64(1)
			}()}, pyKwDict())))
		}
	}
	v_seen_prefix = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp5 := range pyIter(pyGetAttr(v_program, "prefix_commands")) {
		v_command = tmp5
		_ = pyCall(pyGetAttr(v_self, "_check_command_name"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "name"), pyGetAttr(v_command, "line")}, pyKwDict()))
		for _, tmp6 := range pyIter(pyListOf(pyGetAttr(v_command, "name"), &pyStar{value: pyGetAttr(v_command, "aliases")})) {
			v_alias = tmp6
			_ = pyCall(pyGetAttr(v_self, "_check_command_name"), pyMakeArgs([]interface{}{v_alias, pyGetAttr(v_command, "line")}, pyKwDict()))
			if pyTruthy((pyIn(v_alias, v_seen_prefix))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("プレフィックスコマンド " + pyStr(v_alias) + " が重なっています。"), pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen_prefix, "add"), pyMakeArgs([]interface{}{v_alias}, pyKwDict()))
		}
		_ = pyCall(pyGetAttr(v_self, "_check_command"), pyMakeArgs([]interface{}{v_command}, pyKwDict()))
	}
	return nil
}

func fn_checker_Checker__check_command_name(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_name := pyPos(args, 1, "name", pyMissing)
	_ = v_name
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(g_checker__COMMAND_NAME, "match"), pyMakeArgs([]interface{}{v_name}, pyKwDict())))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"コマンド名は小文字の英数字、-、_ の1〜32文字にしてください。", v_line}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_group(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_group := pyPos(args, 1, "group", pyMissing)
	_ = v_group
	var v_children interface{}
	_ = v_children
	var v_command interface{}
	_ = v_command
	var v_seen interface{}
	_ = v_seen
	var v_subgroup interface{}
	_ = v_subgroup
	if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(pyGetAttr(v_group, "description"), "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("command_group " + pyStr(pyGetAttr(v_group, "name")) + " には description が必要です。"), pyGetAttr(v_group, "line")}, pyKwDict())))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_group, "description")}, pyKwDict())), int64(100)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"description は100文字以内にしてください。", pyGetAttr(v_group, "line")}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{pyGetAttr(v_group, "description"), pyGetAttr(v_group, "line")}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_declared_permissions"), pyMakeArgs([]interface{}{v_group}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_command_settings"), pyMakeArgs([]interface{}{v_group}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_localizations"), pyMakeArgs([]interface{}{v_group}, pyKwDict("name_is_command", true)))
	v_children = pyBinOp("+", pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_group, "commands")}, pyKwDict())), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_group, "groups")}, pyKwDict())))
	if pyTruthy((pyEq(v_children, int64(0)))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("command_group " + pyStr(pyGetAttr(v_group, "name")) + " には command が1つ以上必要です。"), pyGetAttr(v_group, "line")}, pyKwDict())))
	}
	if pyTruthy((pyCompare(v_children, int64(25)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"command_group の中身は25件までです。", pyGetAttr(v_group, "line")}, pyKwDict())))
	}
	v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp1 := range pyIter(pyGetAttr(v_group, "commands")) {
		v_command = tmp1
		_ = pyCall(pyGetAttr(v_self, "_check_command_name"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "name"), pyGetAttr(v_command, "line")}, pyKwDict()))
		if pyTruthy((pyIn(pyGetAttr(v_command, "name"), v_seen))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("コマンド " + pyStr(pyGetAttr(v_command, "qualified_name")) + " が重なっています。"), pyGetAttr(v_command, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "name")}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_command"), pyMakeArgs([]interface{}{v_command}, pyKwDict()))
	}
	for _, tmp2 := range pyIter(pyGetAttr(v_group, "groups")) {
		v_subgroup = tmp2
		_ = pyCall(pyGetAttr(v_self, "_check_command_name"), pyMakeArgs([]interface{}{pyGetAttr(v_subgroup, "name"), pyGetAttr(v_subgroup, "line")}, pyKwDict()))
		if pyTruthy((pyIn(pyGetAttr(v_subgroup, "name"), v_seen))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("コマンド " + pyStr(pyGetAttr(v_subgroup, "qualified_name")) + " が重なっています。"), pyGetAttr(v_subgroup, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_subgroup, "name")}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_group"), pyMakeArgs([]interface{}{v_subgroup}, pyKwDict()))
	}
	return nil
}

func fn_checker_Checker__check_command_settings(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_target := pyPos(args, 1, "target", pyMissing)
	_ = v_target
	var v_bot interface{}
	_ = v_bot
	var v_channel_env interface{}
	_ = v_channel_env
	var v_channel_id interface{}
	_ = v_channel_id
	var v_channel_ids interface{}
	_ = v_channel_ids
	var v_context interface{}
	_ = v_context
	var v_contexts interface{}
	_ = v_contexts
	var v_effective_installs interface{}
	_ = v_effective_installs
	var v_guild_id interface{}
	_ = v_guild_id
	var v_guild_ids interface{}
	_ = v_guild_ids
	var v_install interface{}
	_ = v_install
	var v_installs interface{}
	_ = v_installs
	var v_line interface{}
	_ = v_line
	var v_problem interface{}
	_ = v_problem
	var v_seconds interface{}
	_ = v_seconds
	var v_seen_channels interface{}
	_ = v_seen_channels
	var v_seen_guilds interface{}
	_ = v_seen_guilds
	v_line = pyGetAttr(v_target, "line")
	v_contexts = pyGetAttr(v_target, "contexts")
	v_installs = pyGetAttr(v_target, "installs")
	v_guild_ids = pyGetAttr(v_target, "guild_ids")
	if pyTruthy((!pyIs(v_contexts, nil))) {
		if pyTruthy(func() interface{} {
			tmp1 := pyUnaryOp("not", v_contexts)
			if pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (!pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{v_contexts}, pyKwDict()))}, pyKwDict())), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_contexts}, pyKwDict()))))
			return tmp2
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"contexts は重ならないよう1つ以上書いてください。", v_line}, pyKwDict())))
		}
		for _, tmp3 := range pyIter(v_contexts) {
			v_context = tmp3
			if pyTruthy((!pyIn(v_context, g_commands_CONTEXT_NAMES))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らない実行文脈 "+pyStr(v_context)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_context, g_commands_CONTEXT_NAMES}, pyKwDict()))), "使えるのは guild、bot_dm、private_channel です。"), v_line}, pyKwDict())))
			}
		}
		if pyTruthy(func() interface{} {
			tmp4 := pyGetAttr(v_target, "guild_only")
			if !pyTruthy(tmp4) {
				return tmp4
			}
			tmp5 := (!pyEq(v_contexts, pyListOf("guild")))
			return tmp5
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"guild_only と contexts が食い違っています。どちらかだけ書いてください。", v_line}, pyKwDict())))
		}
	}
	if pyTruthy((!pyIs(v_installs, nil))) {
		if pyTruthy(func() interface{} {
			tmp6 := pyUnaryOp("not", v_installs)
			if pyTruthy(tmp6) {
				return tmp6
			}
			tmp7 := (!pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{v_installs}, pyKwDict()))}, pyKwDict())), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_installs}, pyKwDict()))))
			return tmp7
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"installs は重ならないよう1つ以上書いてください。", v_line}, pyKwDict())))
		}
		for _, tmp8 := range pyIter(v_installs) {
			v_install = tmp8
			if pyTruthy((!pyIn(v_install, g_commands_INSTALL_NAMES))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らないインストール種別 "+pyStr(v_install)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_install, g_commands_INSTALL_NAMES}, pyKwDict()))), "使えるのは guild、user です。"), v_line}, pyKwDict())))
			}
		}
	}
	v_effective_installs = func() interface{} {
		if pyTruthy((!pyIs(v_installs, nil))) {
			return v_installs
		}
		return pyListOf("guild")
	}()
	if pyTruthy(func() interface{} {
		tmp9 := (!pyIs(v_contexts, nil))
		if !pyTruthy(tmp9) {
			return tmp9
		}
		tmp10 := (pyIn("private_channel", v_contexts))
		if !pyTruthy(tmp10) {
			return tmp10
		}
		tmp11 := (!pyIn("user", v_effective_installs))
		return tmp11
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"private_channel で使うには installs に user が必要です（ユーザーインストール）。", v_line}, pyKwDict())))
	}
	v_seen_guilds = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp12 := range pyIter(v_guild_ids) {
		v_guild_id = tmp12
		if pyTruthy(pyUnaryOp("not", fn_commands_is_guild_id(pyMakeArgs([]interface{}{v_guild_id}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"guilds にはサーバーID（17〜20桁の数字）を書いてください。", v_line}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_guild_id, v_seen_guilds))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"guilds のサーバーIDが重なっています。", v_line}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_guilds, "add"), pyMakeArgs([]interface{}{v_guild_id}, pyKwDict()))
	}
	if pyTruthy(func() interface{} {
		tmp13 := v_guild_ids
		if !pyTruthy(tmp13) {
			return tmp13
		}
		tmp14 := (pyIn("user", v_effective_installs))
		return tmp14
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"guilds で指定したサーバー専用コマンドは、ユーザーインストールでは使えません。", v_line}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp15 := v_guild_ids
		if !pyTruthy(tmp15) {
			return tmp15
		}
		tmp16 := (!pyIs(v_contexts, nil))
		if !pyTruthy(tmp16) {
			return tmp16
		}
		tmp17 := (!pyEq(v_contexts, pyListOf("guild")))
		return tmp17
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"guilds で指定したコマンドの contexts は guild だけにしてください。", v_line}, pyKwDict())))
	}
	v_channel_ids = pyGetAttr(v_target, "channel_ids")
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_channel_ids}, pyKwDict())), int64(100)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"only_in_channels は100件までです。", v_line}, pyKwDict())))
	}
	v_seen_channels = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp18 := range pyIter(v_channel_ids) {
		v_channel_id = tmp18
		if pyTruthy(pyUnaryOp("not", fn_commands_is_guild_id(pyMakeArgs([]interface{}{v_channel_id}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"only_in_channels にはチャンネルID（17〜20桁の数字）を書いてください。", v_line}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_channel_id, v_seen_channels))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"only_in_channels のチャンネルIDが重なっています。", v_line}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_channels, "add"), pyMakeArgs([]interface{}{v_channel_id}, pyKwDict()))
	}
	v_channel_env = pyGetAttr(v_target, "channel_env")
	if pyTruthy(v_channel_env) {
		v_problem = fn_env_config_env_name_problem(pyMakeArgs([]interface{}{v_channel_env}, pyKwDict()))
		if pyTruthy((!pyIs(v_problem, nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{v_problem, v_line}, pyKwDict())))
		}
		v_bot = pyGetAttr(pyGetAttr(v_self, "program"), "bot")
		if pyTruthy(func() interface{} {
			tmp19 := (pyIs(v_bot, nil))
			if pyTruthy(tmp19) {
				return tmp19
			}
			tmp20 := (!pyIn(v_channel_env, pyGetAttr(v_bot, "env_allow")))
			return tmp20
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("only_in_channel_env の環境変数 " + pyStr(v_channel_env) + " はbot 宣言の env allow にありません。bot 宣言へ env { allow \"" + pyStr(v_channel_env) + "\" } のように許可してください。"), v_line}, pyKwDict())))
		}
	}
	v_seconds = pyGetAttr(v_target, "cooldown_seconds")
	if pyTruthy((!pyIs(v_seconds, nil))) {
		if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1), v_seconds) <= 0 && pyCompare(v_seconds, pyBinOp("*", int64(7), int64(86400))) <= 0))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"cooldown は1秒〜7日にしてください。", v_line}, pyKwDict())))
		}
		if pyTruthy((!pyIn(pyGetAttr(v_target, "cooldown_scope"), g_commands_COOLDOWN_SCOPES))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"cooldown の per は user、guild、channel、global のどれかです。", v_line}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1), pyGetAttr(v_target, "cooldown_rate")) <= 0 && pyCompare(pyGetAttr(v_target, "cooldown_rate"), int64(100)) <= 0))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"cooldown の rate は1〜100にしてください。", v_line}, pyKwDict())))
		}
	}
	return nil
}

func fn_checker_Checker__check_localizations(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_target := pyPos(args, 1, "target", pyMissing)
	_ = v_target
	v_name_is_command := pyKw(args, "name_is_command", false)
	_ = v_name_is_command
	v_name_allows_space := pyKw(args, "name_allows_space", false)
	_ = v_name_allows_space
	var v_line interface{}
	_ = v_line
	var v_locale interface{}
	_ = v_locale
	var v_text interface{}
	_ = v_text
	v_line = pyGetAttr(v_target, "line")
	for _, tmp1 := range pyIter(pyCall(pyGetAttr(pyGetAttr(v_target, "name_localizations"), "items"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
		tmp2 := pyUnpack(tmp1, 2)
		v_locale = tmp2[0]
		v_text = tmp2[1]
		if pyTruthy((!pyIn(v_locale, g_commands_LOCALES))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らないロケール "+pyStr(v_locale)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_locale, g_commands_LOCALES}, pyKwDict()))), "例: ja、en-US、zh-CN"), v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp3 := pyUnaryOp("not", pyCall(pyGetAttr(v_text, "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))
			if pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(32)) > 0)
			return tmp4
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"name_localization は1〜32文字にしてください。", v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp5 := v_name_is_command
			if !pyTruthy(tmp5) {
				return tmp5
			}
			tmp6 := pyUnaryOp("not", v_name_allows_space)
			return tmp6
		}()) {
			if pyTruthy(pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
				out := &pyList{}
				var v_ch interface{}
				_ = v_ch
				for _, tmp1 := range pyIter(v_text) {
					v_ch = tmp1
					out.items = append(out.items, pyCall(pyGetAttr(v_ch, "isspace"), pyMakeArgs([]interface{}{}, pyKwDict())))
				}
				return out
			}()}, pyKwDict()))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"コマンド名の多言語化に空白は使えません。", v_line}, pyKwDict())))
			}
			if pyTruthy((!pyEq(v_text, pyCall(pyGetAttr(v_text, "lower"), pyMakeArgs([]interface{}{}, pyKwDict()))))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"コマンド名の多言語化は小文字にしてください。", v_line}, pyKwDict())))
			}
		}
		_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{v_text, v_line}, pyKwDict()))
	}
	for _, tmp7 := range pyIter(pyCall(pyGetAttr(pyGetAttr(v_target, "description_localizations"), "items"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
		tmp8 := pyUnpack(tmp7, 2)
		v_locale = tmp8[0]
		v_text = tmp8[1]
		if pyTruthy((!pyIn(v_locale, g_commands_LOCALES))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らないロケール "+pyStr(v_locale)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_locale, g_commands_LOCALES}, pyKwDict()))), "例: ja、en-US、zh-CN"), v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp9 := pyUnaryOp("not", pyCall(pyGetAttr(v_text, "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))
			if pyTruthy(tmp9) {
				return tmp9
			}
			tmp10 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(100)) > 0)
			return tmp10
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"description_localization は1〜100文字にしてください。", v_line}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{v_text, v_line}, pyKwDict()))
	}
	return nil
}

func fn_checker_Checker__check_command(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_command := pyPos(args, 1, "command", pyMissing)
	_ = v_command
	var v_bot interface{}
	_ = v_bot
	var v_context_kind interface{}
	_ = v_context_kind
	var v_contexts interface{}
	_ = v_contexts
	var v_option interface{}
	_ = v_option
	var v_prefix interface{}
	_ = v_prefix
	var v_reserved_names interface{}
	_ = v_reserved_names
	var v_scope interface{}
	_ = v_scope
	var v_seen_optional interface{}
	_ = v_seen_optional
	var v_seen_options interface{}
	_ = v_seen_options
	v_bot = pyGetAttr(pyGetAttr(v_self, "program"), "bot")
	if !pyTruthy((!pyIs(v_bot, nil))) {
		panic(&pyExc{typeName: "AssertionError", args: []interface{}{""}})
	}
	if pyTruthy((pyIn(pyGetAttr(v_command, "kind"), pySetOf("context_user", "context_message")))) {
		if pyTruthy(func() interface{} {
			tmp1 := pyUnaryOp("not", pyCall(pyGetAttr(pyGetAttr(v_command, "name"), "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))
			if pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "name")}, pyKwDict())), int64(32)) > 0)
			return tmp2
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"context_menu の名前は1〜32文字にしてください。", pyGetAttr(v_command, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp3 := pyGetAttr(v_command, "description")
			if pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := pyGetAttr(v_command, "options")
			return tmp4
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"context_menu には description と option を書けません。", pyGetAttr(v_command, "line")}, pyKwDict())))
		}
	} else {
		if pyTruthy((pyEq(pyGetAttr(v_command, "kind"), "prefix"))) {
			if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "description")}, pyKwDict())), int64(100)) > 0)) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"description は100文字以内にしてください。", pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			v_prefix = func() interface{} {
				tmp5 := pyGetAttr(v_command, "prefix")
				if pyTruthy(tmp5) {
					return tmp5
				}
				tmp6 := pyGetAttr(v_bot, "prefix")
				return tmp6
			}()
			if pyTruthy(pyUnaryOp("not", v_prefix)) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix_command には接頭辞が必要です。bot 宣言に prefix \"!\" を書くか、prefix_command の中に prefix \"!\" を書いてください。", pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_self, "_check_prefix_text"), pyMakeArgs([]interface{}{v_prefix, pyGetAttr(v_command, "line")}, pyKwDict()))
			if pyTruthy((!pyIs(pyGetAttr(v_command, "installs"), nil))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix_command には installs を書けません（メッセージで受け取るため）。", pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			if pyTruthy(pyGetAttr(v_command, "guild_ids")) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix_command には guilds を書けません。", pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			if pyTruthy(func() interface{} {
				tmp7 := (!pyIs(pyGetAttr(v_command, "contexts"), nil))
				if !pyTruthy(tmp7) {
					return tmp7
				}
				tmp8 := pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
					out := &pyList{}
					var v_c interface{}
					_ = v_c
					for _, tmp1 := range pyIter(pyGetAttr(v_command, "contexts")) {
						v_c = tmp1
						out.items = append(out.items, (!pyIn(v_c, pySetOf("guild", "bot_dm"))))
					}
					return out
				}()}, pyKwDict()))
				return tmp8
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix_command の contexts は guild と bot_dm だけです。", pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			if pyTruthy((!pyIn("message_content", pyGetAttr(v_bot, "intents")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix_command には bot 宣言の intents に message_content が必要です。", pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			v_contexts = func() interface{} {
				tmp9 := pyGetAttr(v_command, "contexts")
				if pyTruthy(tmp9) {
					return tmp9
				}
				tmp10 := func() interface{} {
					if pyTruthy(pyGetAttr(v_command, "guild_only")) {
						return pyListOf("guild")
					}
					return pyListOf("guild", "bot_dm")
				}()
				return tmp10
			}()
			if pyTruthy(func() interface{} {
				tmp11 := (pyIn("guild", v_contexts))
				if !pyTruthy(tmp11) {
					return tmp11
				}
				tmp12 := (!pyIn("guild_messages", pyGetAttr(v_bot, "intents")))
				return tmp12
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix_command には bot 宣言の intents に guild_messages が必要です。", pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			if pyTruthy(func() interface{} {
				tmp13 := (pyIn("bot_dm", v_contexts))
				if !pyTruthy(tmp13) {
					return tmp13
				}
				tmp14 := (!pyIn("direct_messages", pyGetAttr(v_bot, "intents")))
				return tmp14
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"DMで使う prefix_command には bot 宣言の intents に direct_messages が必要です。", pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			if pyTruthy(func() interface{} {
				tmp15 := pyGetAttr(v_command, "name_localizations")
				if pyTruthy(tmp15) {
					return tmp15
				}
				tmp16 := pyGetAttr(v_command, "description_localizations")
				return tmp16
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix_command には多言語化を書けません（別名 aliases を使ってください）。", pyGetAttr(v_command, "line")}, pyKwDict())))
			}
		} else {
			if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(pyGetAttr(v_command, "description"), "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("コマンド " + pyStr(pyGetAttr(v_command, "qualified_name")) + " には description が必要です。"), pyGetAttr(v_command, "line")}, pyKwDict())))
			}
			if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "description")}, pyKwDict())), int64(100)) > 0)) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"コマンドの description は100文字以内にしてください。", pyGetAttr(v_command, "line")}, pyKwDict())))
			}
		}
	}
	_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "description"), pyGetAttr(v_command, "line")}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_declared_permissions"), pyMakeArgs([]interface{}{v_command}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_command_settings"), pyMakeArgs([]interface{}{v_command}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_localizations"), pyMakeArgs([]interface{}{v_command}, pyKwDict("name_is_command", (pyEq(pyGetAttr(v_command, "kind"), "slash")), "name_allows_space", (!pyEq(pyGetAttr(v_command, "kind"), "slash")))))
	if pyTruthy(func() interface{} {
		tmp17 := pyGetAttr(v_command, "permissions")
		if !pyTruthy(tmp17) {
			return tmp17
		}
		tmp18 := (!pyIs(pyGetAttr(v_command, "contexts"), nil))
		if !pyTruthy(tmp18) {
			return tmp18
		}
		tmp19 := (!pyEq(pyGetAttr(v_command, "contexts"), pyListOf("guild")))
		return tmp19
	}()) {
		_ = pyCall(pyGetAttr(pyGetAttr(v_self, "warnings"), "append"), pyMakeArgs([]interface{}{("コマンド " + pyStr(pyGetAttr(v_command, "qualified_name")) + " の permission はサーバー内だけの制限です。DMなどでは実行できません。")}, pyKwDict()))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_command, "options")}, pyKwDict())), int64(25)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"オプションは25件までです。", pyGetAttr(v_command, "line")}, pyKwDict())))
	}
	if pyTruthy((pyEq(pyGetAttr(v_command, "kind"), "prefix"))) {
		v_scope = pyCall(&pyType{name: "dict"}, pyMakeArgs([]interface{}{pyIndex(g_checker_CONTEXTS, "prefix_command")}, pyKwDict()))
		v_context_kind = "prefix_command"
	} else {
		v_scope = pyCall(&pyType{name: "dict"}, pyMakeArgs([]interface{}{pyIndex(g_checker_CONTEXTS, "command")}, pyKwDict()))
		v_context_kind = "command"
		if pyTruthy((pyEq(pyGetAttr(v_command, "kind"), "context_user"))) {
			tmp20 := "user"
			pySetIndex(v_scope, "target", tmp20)
		} else {
			if pyTruthy((pyEq(pyGetAttr(v_command, "kind"), "context_message"))) {
				tmp21 := "message"
				pySetIndex(v_scope, "target", tmp21)
				tmp22 := "message"
				pySetIndex(v_scope, "message", tmp22)
			}
		}
	}
	v_seen_options = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	v_seen_optional = false
	for _, tmp23 := range pyIter(pyGetAttr(v_command, "options")) {
		v_option = tmp23
		if pyTruthy((pyIn(pyGetAttr(v_option, "name"), v_seen_options))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("オプション " + pyStr(pyGetAttr(v_option, "name")) + " が重なっています。"), pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen_options, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_option, "name")}, pyKwDict()))
		v_reserved_names = pySetOf("interaction", "author", "bot", "voice")
		if pyTruthy((pyEq(pyGetAttr(v_command, "kind"), "prefix"))) {
			_ = pyCall(pyGetAttr(v_reserved_names, "add"), pyMakeArgs([]interface{}{"message"}, pyKwDict()))
		}
		if pyTruthy((pyIn(pyGetAttr(v_option, "name"), v_reserved_names))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("オプション名 " + pyStr(pyGetAttr(v_option, "name")) + " は文脈変数と重なっています。"), pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyIn(pyGetAttr(v_option, "type_name"), g_checker_OPTION_TYPES))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らないオプション型 "+pyStr(pyGetAttr(v_option, "type_name"))+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_option, "type_name"), g_checker_OPTION_TYPES}, pyKwDict()))), "使えるのは string、number、integer、boolean、member、channel、text_channel、voice_channel、role、user、mentionable、attachment です。"), pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(pyGetAttr(v_option, "description"), "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("オプション " + pyStr(pyGetAttr(v_option, "name")) + " には description が必要です。"), pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_option, "description")}, pyKwDict())), int64(100)) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"オプションの description は100文字以内にしてください。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp24 := pyGetAttr(v_option, "required")
			if !pyTruthy(tmp24) {
				return tmp24
			}
			tmp25 := v_seen_optional
			if !pyTruthy(tmp25) {
				return tmp25
			}
			tmp26 := (pyEq(pyGetAttr(v_command, "kind"), "prefix"))
			return tmp26
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix_command では required のオプションは、任意のオプションより前に書いてください（位置で受け取るため）。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", pyGetAttr(v_option, "required"))) {
			v_seen_optional = true
		}
		if pyTruthy(func() interface{} {
			tmp27 := pyGetAttr(v_option, "required")
			if !pyTruthy(tmp27) {
				return tmp27
			}
			tmp28 := pyGetAttr(v_option, "has_default")
			return tmp28
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"required のオプションには default を書けません。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_check_option"), pyMakeArgs([]interface{}{v_command, v_option}, pyKwDict()))
		if pyTruthy(pyGetAttr(v_option, "has_default")) {
			_ = pyCall(pyGetAttr(v_self, "_check_default"), pyMakeArgs([]interface{}{v_option}, pyKwDict()))
		}
		tmp29 := pyIndex(g_checker_OPTION_TYPE_MAP, pyGetAttr(v_option, "type_name"))
		pySetIndex(v_scope, pyGetAttr(v_option, "name"), tmp29)
	}
	_ = pyCall(pyGetAttr(v_self, "_inject_store_scope"), pyMakeArgs([]interface{}{v_scope}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_declared_body"), pyMakeArgs([]interface{}{v_command, pyGetAttr(v_command, "body"), v_scope, v_context_kind, pyGetAttr(v_command, "guild_guaranteed")}, pyKwDict()))
	return nil
}

func fn_checker_Checker__check_option(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_command := pyPos(args, 1, "command", pyMissing)
	_ = v_command
	v_option := pyPos(args, 2, "option", pyMissing)
	_ = v_option
	var v_bound interface{}
	_ = v_bound
	var v_choice interface{}
	_ = v_choice
	var v_decl interface{}
	_ = v_decl
	var v_ext interface{}
	_ = v_ext
	var v_locale interface{}
	_ = v_locale
	var v_ok interface{}
	_ = v_ok
	var v_seen_ext interface{}
	_ = v_seen_ext
	var v_seen_names interface{}
	_ = v_seen_names
	var v_seen_values interface{}
	_ = v_seen_values
	var v_text interface{}
	_ = v_text
	var v_value interface{}
	_ = v_value
	_ = pyCall(pyGetAttr(v_self, "_check_localizations"), pyMakeArgs([]interface{}{v_option}, pyKwDict("name_is_command", true)))
	if pyTruthy(func() interface{} {
		tmp1 := (pyEq(pyGetAttr(v_command, "kind"), "prefix"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := func() interface{} {
			tmp3 := pyGetAttr(v_option, "name_localizations")
			if pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := pyGetAttr(v_option, "description_localizations")
			return tmp4
		}()
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix_command のオプションには多言語化を書けません。", pyGetAttr(v_option, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp5 := func() interface{} {
			tmp6 := (!pyIs(pyGetAttr(v_option, "minimum"), nil))
			if pyTruthy(tmp6) {
				return tmp6
			}
			tmp7 := (!pyIs(pyGetAttr(v_option, "maximum"), nil))
			return tmp7
		}()
		if !pyTruthy(tmp5) {
			return tmp5
		}
		tmp8 := (!pyIn(pyGetAttr(v_option, "type_name"), pySetOf("number", "integer")))
		return tmp8
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min と max は number 型か integer 型のオプションだけに書けます。", pyGetAttr(v_option, "line")}, pyKwDict())))
	}
	if pyTruthy((pyEq(pyGetAttr(v_option, "type_name"), "integer"))) {
		for _, tmp9 := range pyIter(pyTupleOf(pyGetAttr(v_option, "minimum"), pyGetAttr(v_option, "maximum"))) {
			v_bound = tmp9
			if pyTruthy(func() interface{} {
				tmp10 := (!pyIs(v_bound, nil))
				if !pyTruthy(tmp10) {
					return tmp10
				}
				tmp11 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_bound}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
				return tmp11
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"integer 型の min と max は整数にしてください。", pyGetAttr(v_option, "line")}, pyKwDict())))
			}
		}
	}
	if pyTruthy(func() interface{} {
		tmp12 := (!pyIs(pyGetAttr(v_option, "minimum"), nil))
		if !pyTruthy(tmp12) {
			return tmp12
		}
		tmp13 := (!pyIs(pyGetAttr(v_option, "maximum"), nil))
		if !pyTruthy(tmp13) {
			return tmp13
		}
		tmp14 := (pyCompare(pyGetAttr(v_option, "minimum"), pyGetAttr(v_option, "maximum")) > 0)
		return tmp14
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min が max より大きくなっています。", pyGetAttr(v_option, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp15 := (!pyIs(pyGetAttr(v_option, "min_length"), nil))
		if pyTruthy(tmp15) {
			return tmp15
		}
		tmp16 := (!pyIs(pyGetAttr(v_option, "max_length"), nil))
		return tmp16
	}()) {
		if pyTruthy((!pyEq(pyGetAttr(v_option, "type_name"), "string"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_length と max_length は string 型のオプションだけに書けます。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		for _, tmp17 := range pyIter(pyTupleOf(pyGetAttr(v_option, "min_length"), pyGetAttr(v_option, "max_length"))) {
			v_value = tmp17
			if pyTruthy(func() interface{} {
				tmp18 := (!pyIs(v_value, nil))
				if !pyTruthy(tmp18) {
					return tmp18
				}
				tmp19 := pyUnaryOp("not", (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(6000)) <= 0))
				return tmp19
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_length と max_length は0〜6000です。", pyGetAttr(v_option, "line")}, pyKwDict())))
			}
		}
		if pyTruthy(func() interface{} {
			tmp20 := (!pyIs(pyGetAttr(v_option, "max_length"), nil))
			if !pyTruthy(tmp20) {
				return tmp20
			}
			tmp21 := (pyCompare(pyGetAttr(v_option, "max_length"), int64(1)) < 0)
			return tmp21
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"max_length は1以上にしてください。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp22 := (!pyIs(pyGetAttr(v_option, "min_length"), nil))
			if !pyTruthy(tmp22) {
				return tmp22
			}
			tmp23 := (!pyIs(pyGetAttr(v_option, "max_length"), nil))
			if !pyTruthy(tmp23) {
				return tmp23
			}
			tmp24 := (pyCompare(pyGetAttr(v_option, "min_length"), pyGetAttr(v_option, "max_length")) > 0)
			return tmp24
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_length が max_length より大きくなっています。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
	}
	if pyTruthy(pyGetAttr(v_option, "choices")) {
		if pyTruthy((!pyIn(pyGetAttr(v_option, "type_name"), pySetOf("string", "number", "integer")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choices は string 型、number 型、integer 型のオプションだけに書けます。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_option, "choices")}, pyKwDict())), int64(25)) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choices は25件までです。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		v_seen_names = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
		v_seen_values = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
		for _, tmp25 := range pyIter(pyGetAttr(v_option, "choices")) {
			v_choice = tmp25
			if pyTruthy(func() interface{} {
				tmp26 := pyUnaryOp("not", pyCall(pyGetAttr(pyGetAttr(v_choice, "name"), "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))
				if pyTruthy(tmp26) {
					return tmp26
				}
				tmp27 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_choice, "name")}, pyKwDict())), int64(100)) > 0)
				return tmp27
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の表示名は1〜100文字にしてください。", pyGetAttr(v_choice, "line")}, pyKwDict())))
			}
			if pyTruthy((pyIn(pyGetAttr(v_choice, "name"), v_seen_names))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の表示名が重なっています。", pyGetAttr(v_choice, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen_names, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_choice, "name")}, pyKwDict()))
			v_value = pyGetAttr(v_choice, "value")
			if pyTruthy((pyEq(pyGetAttr(v_option, "type_name"), "string"))) {
				v_ok = pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "str"}}, pyKwDict()))
			} else {
				if pyTruthy((pyEq(pyGetAttr(v_option, "type_name"), "integer"))) {
					v_ok = func() interface{} {
						tmp28 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "int"}}, pyKwDict()))
						if !pyTruthy(tmp28) {
							return tmp28
						}
						tmp29 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict())))
						return tmp29
					}()
				} else {
					v_ok = func() interface{} {
						tmp30 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
						if !pyTruthy(tmp30) {
							return tmp30
						}
						tmp31 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict())))
						return tmp31
					}()
				}
			}
			if pyTruthy(pyUnaryOp("not", v_ok)) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の値がオプションの型と合っていません。", pyGetAttr(v_choice, "line")}, pyKwDict())))
			}
			if pyTruthy(func() interface{} {
				tmp32 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "str"}}, pyKwDict()))
				if !pyTruthy(tmp32) {
					return tmp32
				}
				tmp33 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_value}, pyKwDict())), int64(100)) > 0)
				return tmp33
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の文字列は100文字以内にしてください。", pyGetAttr(v_choice, "line")}, pyKwDict())))
			}
			if pyTruthy((pyIn(v_value, v_seen_values))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の値が重なっています。", pyGetAttr(v_choice, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen_values, "add"), pyMakeArgs([]interface{}{v_value}, pyKwDict()))
			if pyTruthy((pyEq(pyGetAttr(v_option, "type_name"), "string"))) {
				if pyTruthy(func() interface{} {
					tmp34 := (!pyIs(pyGetAttr(v_option, "min_length"), nil))
					if !pyTruthy(tmp34) {
						return tmp34
					}
					tmp35 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{v_value}, pyKwDict()))}, pyKwDict())), pyGetAttr(v_option, "min_length")) < 0)
					return tmp35
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の値が min_length より短いです。", pyGetAttr(v_choice, "line")}, pyKwDict())))
				}
				if pyTruthy(func() interface{} {
					tmp36 := (!pyIs(pyGetAttr(v_option, "max_length"), nil))
					if !pyTruthy(tmp36) {
						return tmp36
					}
					tmp37 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{v_value}, pyKwDict()))}, pyKwDict())), pyGetAttr(v_option, "max_length")) > 0)
					return tmp37
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の値が max_length を超えています。", pyGetAttr(v_choice, "line")}, pyKwDict())))
				}
			}
			if pyTruthy((pyIn(pyGetAttr(v_option, "type_name"), pySetOf("number", "integer")))) {
				if pyTruthy(func() interface{} {
					tmp38 := (!pyIs(pyGetAttr(v_option, "minimum"), nil))
					if !pyTruthy(tmp38) {
						return tmp38
					}
					tmp39 := (pyCompare(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), pyGetAttr(v_option, "minimum")) < 0)
					return tmp39
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の値が min より小さいです。", pyGetAttr(v_choice, "line")}, pyKwDict())))
				}
				if pyTruthy(func() interface{} {
					tmp40 := (!pyIs(pyGetAttr(v_option, "maximum"), nil))
					if !pyTruthy(tmp40) {
						return tmp40
					}
					tmp41 := (pyCompare(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), pyGetAttr(v_option, "maximum")) > 0)
					return tmp41
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の値が max を超えています。", pyGetAttr(v_choice, "line")}, pyKwDict())))
				}
			}
			for _, tmp42 := range pyIter(pyCall(pyGetAttr(pyGetAttr(v_choice, "name_localizations"), "items"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
				tmp43 := pyUnpack(tmp42, 2)
				v_locale = tmp43[0]
				v_text = tmp43[1]
				if pyTruthy((!pyIn(v_locale, g_commands_LOCALES))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", ("知らないロケール " + pyStr(v_locale) + " です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_locale, g_commands_LOCALES}, pyKwDict()))), pyGetAttr(v_choice, "line")}, pyKwDict())))
				}
				if pyTruthy(func() interface{} {
					tmp44 := pyUnaryOp("not", pyCall(pyGetAttr(v_text, "strip"), pyMakeArgs([]interface{}{}, pyKwDict())))
					if pyTruthy(tmp44) {
						return tmp44
					}
					tmp45 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(100)) > 0)
					return tmp45
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の name_localization は1〜100文字にしてください。", pyGetAttr(v_choice, "line")}, pyKwDict())))
				}
			}
		}
	}
	if pyTruthy((!pyIs(pyGetAttr(v_option, "autocomplete"), nil))) {
		if pyTruthy((!pyEq(pyGetAttr(v_command, "kind"), "slash"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"autocomplete はスラッシュコマンドだけに書けます。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyIn(pyGetAttr(v_option, "type_name"), pySetOf("string", "number", "integer")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"autocomplete は string 型、number 型、integer 型のオプションだけに書けます。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy(pyGetAttr(v_option, "choices")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choices と autocomplete は一緒に書けません。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		v_decl = pyCall(pyGetAttr(pyGetAttr(v_self, "function_decls"), "get"), pyMakeArgs([]interface{}{pyGetAttr(v_option, "autocomplete")}, pyKwDict()))
		if pyTruthy((pyIs(v_decl, nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("autocomplete の関数 "+pyStr(pyGetAttr(v_option, "autocomplete"))+" がありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_option, "autocomplete"), pyGetAttr(v_self, "function_decls")}, pyKwDict()))), "fn で宣言してください。"), pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "params")}, pyKwDict())), int64(1)))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"autocomplete の関数は引数を1つだけ受け取ります（入力中の文字列）。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp46 := pyGetAttr(v_decl, "permissions")
			if pyTruthy(tmp46) {
				return tmp46
			}
			tmp47 := pyGetAttr(v_decl, "bot_permissions")
			if pyTruthy(tmp47) {
				return tmp47
			}
			tmp48 := pyGetAttr(v_decl, "bot_owner_only")
			return tmp48
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"autocomplete の関数に permission、bot_permission、bot_owner_only は書けません。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
	}
	if pyTruthy(func() interface{} {
		tmp49 := (!pyIs(pyGetAttr(v_option, "max_size"), nil))
		if pyTruthy(tmp49) {
			return tmp49
		}
		tmp50 := pyGetAttr(v_option, "extensions")
		return tmp50
	}()) {
		if pyTruthy((!pyEq(pyGetAttr(v_option, "type_name"), "attachment"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"max_size と extensions は attachment 型のオプションだけに書けます。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp51 := (!pyIs(pyGetAttr(v_option, "max_size"), nil))
			if !pyTruthy(tmp51) {
				return tmp51
			}
			tmp52 := pyUnaryOp("not", (pyCompare(int64(1), pyGetAttr(v_option, "max_size")) <= 0 && pyCompare(pyGetAttr(v_option, "max_size"), pyBinOp("*", pyBinOp("*", int64(500), int64(1024)), int64(1024))) <= 0))
			return tmp52
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"max_size は1〜524288000バイトにしてください。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		v_seen_ext = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
		for _, tmp53 := range pyIter(pyGetAttr(v_option, "extensions")) {
			v_ext = tmp53
			if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(&pyModule{name: "re"}, "fullmatch"), pyMakeArgs([]interface{}{"[a-z0-9]{1,10}", v_ext}, pyKwDict())))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"extensions は小文字の英数字で書いてください（例: extensions png, jpg）。", pyGetAttr(v_option, "line")}, pyKwDict())))
			}
			if pyTruthy((pyIn(v_ext, v_seen_ext))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"extensions が重なっています。", pyGetAttr(v_option, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen_ext, "add"), pyMakeArgs([]interface{}{v_ext}, pyKwDict()))
		}
	}
	return nil
}

func fn_checker_Checker__check_default(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_option := pyPos(args, 1, "option", pyMissing)
	_ = v_option
	var v_ok interface{}
	_ = v_ok
	var v_value interface{}
	_ = v_value
	v_value = pyGetAttr(v_option, "default")
	v_ok = pyIndex(pyDictOf("string", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "str"}}, pyKwDict())), "number", func() interface{} {
		tmp1 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict())))
		return tmp2
	}(), "integer", func() interface{} {
		tmp3 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "int"}}, pyKwDict()))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict())))
		return tmp4
	}(), "boolean", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict())), "member", false, "channel", false, "text_channel", false, "voice_channel", false, "role", false, "user", false, "mentionable", false, "attachment", false), pyGetAttr(v_option, "type_name"))
	if pyTruthy(pyUnaryOp("not", v_ok)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("オプション " + pyStr(pyGetAttr(v_option, "name")) + " の default が型と合っていません。"), pyGetAttr(v_option, "line")}, pyKwDict())))
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "str"}}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{v_value, pyGetAttr(v_option, "line")}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp5 := (!pyIs(pyGetAttr(v_option, "min_length"), nil))
			if !pyTruthy(tmp5) {
				return tmp5
			}
			tmp6 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_value}, pyKwDict())), pyGetAttr(v_option, "min_length")) < 0)
			return tmp6
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default が min_length より短いです。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp7 := (!pyIs(pyGetAttr(v_option, "max_length"), nil))
			if !pyTruthy(tmp7) {
				return tmp7
			}
			tmp8 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_value}, pyKwDict())), pyGetAttr(v_option, "max_length")) > 0)
			return tmp8
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default が max_length を超えています。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
	}
	if pyTruthy((pyIn(pyGetAttr(v_option, "type_name"), pySetOf("number", "integer")))) {
		if pyTruthy(func() interface{} {
			tmp9 := (!pyIs(pyGetAttr(v_option, "minimum"), nil))
			if !pyTruthy(tmp9) {
				return tmp9
			}
			tmp10 := (pyCompare(v_value, pyGetAttr(v_option, "minimum")) < 0)
			return tmp10
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default が min より小さくなっています。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp11 := (!pyIs(pyGetAttr(v_option, "maximum"), nil))
			if !pyTruthy(tmp11) {
				return tmp11
			}
			tmp12 := (pyCompare(v_value, pyGetAttr(v_option, "maximum")) > 0)
			return tmp12
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default が max より大きくなっています。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
	}
	if pyTruthy(func() interface{} {
		tmp13 := pyGetAttr(v_option, "choices")
		if !pyTruthy(tmp13) {
			return tmp13
		}
		tmp14 := (!pyIn(v_value, func() interface{} {
			out := &pySet{}
			var v_choice interface{}
			_ = v_choice
			for _, tmp1 := range pyIter(pyGetAttr(v_option, "choices")) {
				v_choice = tmp1
				out.add(pyGetAttr(v_choice, "value"))
			}
			return out
		}()))
		return tmp14
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default は choices の中から選んでください。", pyGetAttr(v_option, "line")}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_declared_permissions(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_decl := pyPos(args, 1, "decl", pyMissing)
	_ = v_decl
	var v_overlap interface{}
	_ = v_overlap
	_ = pyCall(pyGetAttr(v_self, "_check_permissions"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "permissions"), pyGetAttr(v_decl, "line"), "permission"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_permissions"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "bot_permissions"), pyGetAttr(v_decl, "line"), "bot_permission"}, pyKwDict()))
	v_overlap = pyBinOp("&", pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{pyGetAttr(v_decl, "permissions")}, pyKwDict())), pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{pyGetAttr(v_decl, "bot_permissions")}, pyKwDict())))
	if pyTruthy(v_overlap) {
		_ = pyCall(pyGetAttr(pyGetAttr(v_self, "warnings"), "append"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", "権限 ", pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{v_overlap}, pyKwDict()))}, pyKwDict()))), " は permission と bot_permission の両方に書かれています。permission はBot側の確認も含むため、bot_permission 側は不要です。")}, pyKwDict()))
	}
	return nil
}

func fn_checker_Checker__check_permissions(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_permissions := pyPos(args, 1, "permissions", pyMissing)
	_ = v_permissions
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	v_kind := pyPos(args, 3, "kind", "permission")
	_ = v_kind
	var v_permission interface{}
	_ = v_permission
	var v_seen interface{}
	_ = v_seen
	v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp1 := range pyIter(v_permissions) {
		v_permission = tmp1
		if pyTruthy((!pyIn(v_permission, g_checker_PERMISSIONS))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", ("知らない権限 "+pyStr(v_permission)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_permission, g_checker_PERMISSIONS}, pyKwDict()))), "使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{g_checker_PERMISSIONS}, pyKwDict()))), " です。"), v_line}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_permission, v_seen))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("権限 " + pyStr(v_permission) + " が重なっています。"), v_line}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{v_permission}, pyKwDict()))
	}
	if pyTruthy(func() interface{} {
		tmp2 := (pyIn("administrator", v_seen))
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_seen}, pyKwDict())), int64(1)) > 0)
		return tmp3
	}()) {
		_ = pyCall(pyGetAttr(pyGetAttr(v_self, "warnings"), "append"), pyMakeArgs([]interface{}{"administrator はすべての権限を含むため、他の権限宣言は不要です。"}, pyKwDict()))
	} else {
		if pyTruthy((pyIn("administrator", v_seen))) {
			_ = pyCall(pyGetAttr(pyGetAttr(v_self, "warnings"), "append"), pyMakeArgs([]interface{}{(pyStr(v_kind) + " administrator は強すぎる権限です。必要な権限だけを宣言してください。")}, pyKwDict()))
		}
	}
	return nil
}

func fn_checker_Checker__require_permission(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_action := pyPos(args, 1, "action", pyMissing)
	_ = v_action
	v_permissions := pyPos(args, 2, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 3, "guild_only", pyMissing)
	_ = v_guild_only
	v_context := pyPos(args, 4, "context", pyMissing)
	_ = v_context
	v_line := pyPos(args, 5, "line", pyMissing)
	_ = v_line
	var v_required interface{}
	_ = v_required
	v_required = pyCall(pyGetAttr(g_checker_ACTION_PERMISSIONS, "get"), pyMakeArgs([]interface{}{v_action}, pyKwDict()))
	if pyTruthy((pyIs(v_required, nil))) {
		return nil
	}
	if pyTruthy(func() interface{} {
		tmp1 := (!pyIn(v_required, v_permissions))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (!pyIn("administrator", v_permissions))
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_action) + " には permission " + pyStr(v_required) + "（" + pyStr(pyIndex(g_checker_PERMISSIONS, v_required)) + "）か bot_permission " + pyStr(v_required) + " の宣言が必要です。"), v_line}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp3 := (!pyIn(v_context, g_checker_GUILD_CONTEXTS))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := pyUnaryOp("not", v_guild_only)
		return tmp4
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_action) + " はサーバー内だけの操作です。guild_only を宣言してください。"), v_line}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__require_voice_intent(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_line := pyPos(args, 1, "line", pyMissing)
	_ = v_line
	v_what := pyPos(args, 2, "what", pyMissing)
	_ = v_what
	if pyTruthy(func() interface{} {
		tmp1 := (!pyIs(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), nil))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (!pyIn("guild_voice_states", pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "intents")))
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " には bot 宣言の intents に guild_voice_states が必要です。"), v_line}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_body(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_body := pyPos(args, 1, "body", pyMissing)
	_ = v_body
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{}, pyKwDict())))
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", false)
	_ = v_guild_only
	v_block := pyPos(args, 6, "block", false)
	_ = v_block
	var v_inner interface{}
	_ = v_inner
	var v_name interface{}
	_ = v_name
	var v_stmt interface{}
	_ = v_stmt
	var v_type_name interface{}
	_ = v_type_name
	if pyTruthy(pyUnaryOp("not", v_block)) {
		for _, tmp1 := range pyIter(v_body) {
			v_stmt = tmp1
			_ = pyCall(pyGetAttr(v_self, "_check_statement"), pyMakeArgs([]interface{}{v_stmt, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		}
		return nil
	}
	v_inner = pyCall(&pyType{name: "dict"}, pyMakeArgs([]interface{}{v_scope}, pyKwDict()))
	for _, tmp2 := range pyIter(v_body) {
		v_stmt = tmp2
		_ = pyCall(pyGetAttr(v_self, "_check_statement"), pyMakeArgs([]interface{}{v_stmt, v_inner, v_context, v_permissions, v_guild_only}, pyKwDict()))
	}
	for _, tmp3 := range pyIter(pyCall(pyGetAttr(v_inner, "items"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
		tmp4 := pyUnpack(tmp3, 2)
		v_name = tmp4[0]
		v_type_name = tmp4[1]
		if pyTruthy((!pyIn(v_name, v_scope))) {
			tmp5 := v_type_name
			pySetIndex(v_scope, v_name, tmp5)
		}
	}
	return nil
}

func fn_checker_Checker__check_statement(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_stmt := pyPos(args, 1, "stmt", pyMissing)
	_ = v_stmt
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{}, pyKwDict())))
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", false)
	_ = v_guild_only
	var v__value interface{}
	_ = v__value
	var v_arg interface{}
	_ = v_arg
	var v_at_type interface{}
	_ = v_at_type
	var v_base_type interface{}
	_ = v_base_type
	var v_channel_type interface{}
	_ = v_channel_type
	var v_cond_type interface{}
	_ = v_cond_type
	var v_decl interface{}
	_ = v_decl
	var v_defaults_type interface{}
	_ = v_defaults_type
	var v_delay_type interface{}
	_ = v_delay_type
	var v_filename interface{}
	_ = v_filename
	var v_iterable_type interface{}
	_ = v_iterable_type
	var v_key interface{}
	_ = v_key
	var v_known interface{}
	_ = v_known
	var v_literal interface{}
	_ = v_literal
	var v_modal interface{}
	_ = v_modal
	var v_name interface{}
	_ = v_name
	var v_previous interface{}
	_ = v_previous
	var v_previous_value interface{}
	_ = v_previous_value
	var v_target_type interface{}
	_ = v_target_type
	var v_value_type interface{}
	_ = v_value_type
	var v_var_name interface{}
	_ = v_var_name
	var v_where interface{}
	_ = v_where
	v_filename = pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_stmt, "filename", nil}, pyKwDict()))
	if pyTruthy(v_filename) {
		tmp1 := v_filename
		pySetAttr(v_self, "_current_filename", tmp1)
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Let")}, pyKwDict()))) {
		if pyTruthy(pyCall(pyGetAttr(pyCall(pyGetAttr(v_scope, "get"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "name"), ""}, pyKwDict())), "startswith"), pyMakeArgs([]interface{}{"store_"}, pyKwDict()))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("変数名に " + pyStr(pyGetAttr(v_stmt, "name")) + " は使えません（store の保存領域です）。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
		tmp2 := pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		pySetIndex(v_scope, pyGetAttr(v_stmt, "name"), tmp2)
	} else {
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Assign")}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "_check_assign"), pyMakeArgs([]interface{}{v_stmt, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		} else {
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Reset")}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "target"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
				v_base_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_stmt, "target"), "target"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
				if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_base_type, "startswith"), pyMakeArgs([]interface{}{"store_"}, pyKwDict())))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reset できるのは store の項目だけです。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
				}
			} else {
				if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "If")}, pyKwDict()))) {
					v_cond_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "condition"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
					if pyTruthy((!pyIn(v_cond_type, pySetOf("boolean", "unknown")))) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"if の条件は真偽値にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
					}
					_ = pyCall(pyGetAttr(v_self, "_check_body"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "then_body"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("block", true)))
					_ = pyCall(pyGetAttr(v_self, "_check_body"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "else_body"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("block", true)))
				} else {
					if pyTruthy(func() interface{} {
						tmp3 := (pyEq(v_context, "disconnect"))
						if !pyTruthy(tmp3) {
							return tmp3
						}
						tmp4 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyTupleOf(pyGetAttr(&pyModule{name: "ast_nodes"}, "Reply"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Followup"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Send"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Update"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Defer"), pyGetAttr(&pyModule{name: "ast_nodes"}, "ShowModal"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Typing"), pyGetAttr(&pyModule{name: "ast_nodes"}, "EditMessage"), pyGetAttr(&pyModule{name: "ast_nodes"}, "PurgeMessages"))}, pyKwDict()))
						return tmp4
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"on disconnect の中では送信できません。接続が切れているため、log と store への記録だけにしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
					} else {
						if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyTupleOf(pyGetAttr(&pyModule{name: "ast_nodes"}, "Reply"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Followup"))}, pyKwDict()))) {
							v_name = func() interface{} {
								if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Reply")}, pyKwDict()))) {
									return "reply"
								}
								return "followup"
							}()
							if pyTruthy((pyEq(v_name, "followup"))) {
								if pyTruthy((!pyIn(v_context, pySetOf("command", "button", "select", "modal", "function")))) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"followup は command、on button、on select、on modal の中だけで使えます。defer の後で追加送信するときに使ってください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
							} else {
								if pyTruthy((!pyIn(v_context, pySetOf("message", "command", "prefix_command", "button", "select", "modal", "message_edit", "reaction_add", "reaction_remove", "function")))) {
									v_where = func() interface{} {
										if pyTruthy(pyCall(pyGetAttr(v_context, "startswith"), pyMakeArgs([]interface{}{"schedule"}, pyKwDict()))) {
											return "schedule の中"
										}
										return ("on " + pyStr(v_context) + " の中")
									}()
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_where) + "では reply を使えません。send でチャンネルへ送ってください。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
							}
							if pyTruthy(func() interface{} {
								tmp5 := pyGetAttr(v_stmt, "ephemeral")
								if !pyTruthy(tmp5) {
									return tmp5
								}
								tmp6 := (!pyIn(v_context, pySetOf("command", "button", "select", "modal", "function")))
								return tmp6
							}()) {
								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " ephemeral は command、button、select、modal の中だけで使えます。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
							}
							_ = pyCall(pyGetAttr(v_self, "_check_send_options"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "options"), v_scope, v_context, v_permissions, v_guild_only, pyGetAttr(v_stmt, "line")}, pyKwDict("allow_reference", func() interface{} {
								tmp7 := (pyEq(v_name, "reply"))
								if !pyTruthy(tmp7) {
									return tmp7
								}
								tmp8 := (pyIn(v_context, pySetOf("message", "prefix_command", "message_edit", "reaction_add", "reaction_remove", "function")))
								return tmp8
							}())))
							if pyTruthy((!pyIs(pyGetAttr(v_stmt, "payload"), nil))) {
								if pyTruthy(pyGetAttr(v_stmt, "options")) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ブロック形式では allow_mentions などをブロックの中へ書いてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
								_ = pyCall(pyGetAttr(v_self, "_check_payload"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "payload"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("ephemeral", pyGetAttr(v_stmt, "ephemeral"), "allow_reference", (pyIn(v_context, pySetOf("message", "prefix_command", "message_edit", "reaction_add", "reaction_remove", "function"))))))
							} else {
								_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
							}
						} else {
							if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Defer")}, pyKwDict()))) {
								if pyTruthy((!pyIn(v_context, pySetOf("command", "button", "select", "modal", "function")))) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"defer は command、on button、on select、on modal の中だけで使えます。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
							} else {
								if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "EditMessage")}, pyKwDict()))) {
									v_target_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "target"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
									if pyTruthy((!pyIn(v_target_type, pySetOf("message", "unknown")))) {
										return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"edit_message の最初にはメッセージが必要です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
									}
									_ = pyCall(pyGetAttr(v_self, "_check_send_options"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "options"), v_scope, v_context, v_permissions, v_guild_only, pyGetAttr(v_stmt, "line")}, pyKwDict("allow_reference", false, "allow_sticker", false, "allow_silent", false)))
									if pyTruthy((!pyIs(pyGetAttr(v_stmt, "payload"), nil))) {
										if pyTruthy(pyGetAttr(v_stmt, "options")) {
											return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ブロック形式では allow_mentions などをブロックの中へ書いてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
										}
										_ = pyCall(pyGetAttr(v_self, "_check_payload"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "payload"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("allow_poll", false, "allow_reference", false, "allow_sticker", false, "allow_clear", true, "allow_silent", false)))
									} else {
										_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
									}
								} else {
									if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Typing")}, pyKwDict()))) {
										if pyTruthy((!pyIs(pyGetAttr(v_stmt, "channel"), nil))) {
											v_channel_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "channel"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
											if pyTruthy((!pyIn(v_channel_type, pySetOf("channel", "unknown")))) {
												return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"typing の後ろにはチャンネルが必要です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
											}
										} else {
											if pyTruthy((!pyIn("channel", v_scope))) {
												return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"この場所では typing にチャンネルが必要です（例: typing channel）。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
											}
										}
									} else {
										if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "PurgeMessages")}, pyKwDict()))) {
											_ = pyCall(pyGetAttr(v_self, "_check_purge"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "channel"), pyGetAttr(v_stmt, "options"), v_scope, v_context, v_permissions, v_guild_only, pyGetAttr(v_stmt, "line")}, pyKwDict()))
										} else {
											if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Send")}, pyKwDict()))) {
												v_channel_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "channel"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
												if pyTruthy((!pyIn(v_channel_type, pySetOf("channel", "unknown")))) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"send の最初にはチャンネルが必要です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												_ = pyCall(pyGetAttr(v_self, "_check_send_options"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "options"), v_scope, v_context, v_permissions, v_guild_only, pyGetAttr(v_stmt, "line")}, pyKwDict("allow_reference", true)))
												if pyTruthy((!pyIs(pyGetAttr(v_stmt, "payload"), nil))) {
													if pyTruthy(pyGetAttr(v_stmt, "options")) {
														return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ブロック形式では allow_mentions などをブロックの中へ書いてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
													}
													_ = pyCall(pyGetAttr(v_self, "_check_payload"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "payload"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
												} else {
													_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
												}
											} else {
												if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Update")}, pyKwDict()))) {
													if pyTruthy((!pyIn(v_context, pySetOf("button", "select", "function")))) {
														return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"update は on button と on select の中だけで使えます。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
													}
													_ = pyCall(pyGetAttr(v_self, "_check_send_options"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "options"), v_scope, v_context, v_permissions, v_guild_only, pyGetAttr(v_stmt, "line")}, pyKwDict("allow_reference", false, "allow_sticker", false, "allow_silent", false)))
													if pyTruthy((!pyIs(pyGetAttr(v_stmt, "payload"), nil))) {
														if pyTruthy(pyGetAttr(v_stmt, "options")) {
															return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ブロック形式では allow_mentions などをブロックの中へ書いてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
														}
														_ = pyCall(pyGetAttr(v_self, "_check_payload"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "payload"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("allow_poll", false, "allow_reference", false, "allow_sticker", false, "allow_clear", true, "allow_silent", false)))
													} else {
														_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
													}
												} else {
													if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "ShowModal")}, pyKwDict()))) {
														if pyTruthy((!pyIn(v_context, pySetOf("command", "button", "select", "function")))) {
															return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"show_modal は command、on button、on select の中だけで使えます。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
														}
														if pyTruthy((!pyIn(pyGetAttr(v_stmt, "modal_id"), pyGetAttr(v_self, "modal_ids")))) {
															return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", ("モーダル " + pyStr(pyGetAttr(v_stmt, "modal_id")) + " が宣言されていません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "modal_id"), pyGetAttr(v_self, "modal_ids")}, pyKwDict()))), pyGetAttr(v_stmt, "line")}, pyKwDict())))
														}
														if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
															out := &pyList{}
															var v_h interface{}
															_ = v_h
															for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "handlers")) {
																v_h = tmp1
																out.items = append(out.items, func() interface{} {
																	tmp2 := (pyEq(pyGetAttr(v_h, "event"), "modal"))
																	if !pyTruthy(tmp2) {
																		return tmp2
																	}
																	tmp3 := (pyEq(pyGetAttr(v_h, "target_id"), pyGetAttr(v_stmt, "modal_id")))
																	return tmp3
																}())
															}
															return out
														}()}, pyKwDict())))) {
															return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("on modal " + pyStr(pyGetAttr(v_stmt, "modal_id")) + " が必要です。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
														}
														if pyTruthy((!pyIs(pyGetAttr(v_stmt, "defaults"), nil))) {
															v_defaults_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "defaults"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
															if pyTruthy((!pyIn(v_defaults_type, pySetOf("record", "unknown")))) {
																return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"show_modal の with の後ろにはレコードが必要です（例: show_modal feedback with {name: member.display_name}）。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
															}
															if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "defaults"), pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
																v_modal = pyCall(pyBuiltinValue("next"), pyMakeArgs([]interface{}{func() interface{} {
																	out := &pyList{}
																	var v_m interface{}
																	_ = v_m
																	for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "modals")) {
																		v_m = tmp1
																		if !pyTruthy((pyEq(pyGetAttr(v_m, "id"), pyGetAttr(v_stmt, "modal_id")))) {
																			continue
																		}
																		out.items = append(out.items, v_m)
																	}
																	return out
																}(), nil}, pyKwDict()))
																v_known = func() interface{} {
																	if pyTruthy(v_modal) {
																		return func() interface{} {
																			out := &pySet{}
																			var v_f interface{}
																			_ = v_f
																			for _, tmp1 := range pyIter(pyGetAttr(v_modal, "fields")) {
																				v_f = tmp1
																				out.add(pyGetAttr(v_f, "name"))
																			}
																			return out
																		}()
																	}
																	return pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
																}()
																for _, tmp9 := range pyIter(pyGetAttr(pyGetAttr(v_stmt, "defaults"), "items")) {
																	tmp10 := pyUnpack(tmp9, 2)
																	v_key = tmp10[0]
																	v__value = tmp10[1]
																	if pyTruthy((!pyIn(v_key, v_known))) {
																		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", ("モーダル "+pyStr(pyGetAttr(v_stmt, "modal_id"))+" にフィールド "+pyStr(v_key)+" がありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_key, v_known}, pyKwDict()))), "使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{v_known}, pyKwDict()))}, pyKwDict()))), " です。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
																	}
																}
															}
														}
													} else {
														if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "DisableComponents")}, pyKwDict()))) {
															if pyTruthy((!pyIn(v_context, pySetOf("button", "select", "function")))) {
																return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"disable buttons は on button と on select の中だけで使えます。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
															}
														} else {
															if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "ActionStmt")}, pyKwDict()))) {
																_ = pyCall(pyGetAttr(v_self, "_check_action"), pyMakeArgs([]interface{}{v_stmt, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
															} else {
																if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Return")}, pyKwDict()))) {
																	if pyTruthy((!pyIs(pyGetAttr(v_stmt, "value"), nil))) {
																		_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
																	}
																} else {
																	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyTupleOf(pyGetAttr(&pyModule{name: "ast_nodes"}, "Break"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Continue"))}, pyKwDict()))) {
																		if pyTruthy((pyEq(pyGetAttr(v_self, "_loop_depth"), int64(0)))) {
																			v_name = func() interface{} {
																				if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Break")}, pyKwDict()))) {
																					return "break"
																				}
																				return "continue"
																			}()
																			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は for / while の中だけで使えます。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
																		}
																	} else {
																		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "For")}, pyKwDict()))) {
																			v_iterable_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "iterable"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
																			if pyTruthy((!pyIn(v_iterable_type, pySetOf("list", "string", "record", "unknown")))) {
																				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"for で回せるのはリスト・文字列・辞書です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
																			}
																			if pyTruthy(func() interface{} {
																				tmp11 := pyGetAttr(v_stmt, "value_name")
																				if !pyTruthy(tmp11) {
																					return tmp11
																				}
																				tmp12 := (!pyIn(v_iterable_type, pySetOf("record", "list", "unknown")))
																				return tmp12
																			}()) {
																				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"for key, value で回せるのは辞書か、key と value を持つレコードのリストです。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
																			}
																			for _, tmp13 := range pyIter(pyTupleOf(pyGetAttr(v_stmt, "name"), pyGetAttr(v_stmt, "value_name"))) {
																				v_var_name = tmp13
																				if pyTruthy(func() interface{} {
																					tmp14 := v_var_name
																					if !pyTruthy(tmp14) {
																						return tmp14
																					}
																					tmp15 := (pyIn(v_var_name, v_scope))
																					if !pyTruthy(tmp15) {
																						return tmp15
																					}
																					tmp16 := pyCall(pyGetAttr(pyIndex(v_scope, v_var_name), "startswith"), pyMakeArgs([]interface{}{"store_"}, pyKwDict()))
																					return tmp16
																				}()) {
																					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("繰り返しの変数に " + pyStr(v_var_name) + " は使えません。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
																				}
																			}
																			if pyTruthy((pyEq(pyGetAttr(v_stmt, "value_name"), pyGetAttr(v_stmt, "name")))) {
																				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"for の変数名が重なっています。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
																			}
																			v_previous = pyCall(pyGetAttr(v_scope, "get"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "name")}, pyKwDict()))
																			v_previous_value = func() interface{} {
																				if pyTruthy(pyGetAttr(v_stmt, "value_name")) {
																					return pyCall(pyGetAttr(v_scope, "get"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value_name")}, pyKwDict()))
																				}
																				return nil
																			}()
																			tmp17 := func() interface{} {
																				if pyTruthy((pyEq(v_iterable_type, "record"))) {
																					return "string"
																				}
																				return "unknown"
																			}()
																			pySetIndex(v_scope, pyGetAttr(v_stmt, "name"), tmp17)
																			if pyTruthy(pyGetAttr(v_stmt, "value_name")) {
																				tmp18 := "unknown"
																				pySetIndex(v_scope, pyGetAttr(v_stmt, "value_name"), tmp18)
																			}
																			tmp19 := v_self
																			pySetAttr(tmp19, "_loop_depth", pyAugOp("+=", pyGetAttr(tmp19, "_loop_depth"), int64(1)))
																			tmp23, tmp24 := pyTry(
																				func() (string, interface{}) {
																					_ = pyCall(pyGetAttr(v_self, "_check_body"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "body"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("block", true)))
																					return "", nil
																				},
																				[]pyHandler{},
																				func() (string, interface{}) {
																					tmp20 := v_self
																					pySetAttr(tmp20, "_loop_depth", pyAugOp("-=", pyGetAttr(tmp20, "_loop_depth"), int64(1)))
																					if pyTruthy((pyIs(v_previous, nil))) {
																						_ = pyCall(pyGetAttr(v_scope, "pop"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "name"), nil}, pyKwDict()))
																					} else {
																						tmp21 := v_previous
																						pySetIndex(v_scope, pyGetAttr(v_stmt, "name"), tmp21)
																					}
																					if pyTruthy(pyGetAttr(v_stmt, "value_name")) {
																						if pyTruthy((pyIs(v_previous_value, nil))) {
																							_ = pyCall(pyGetAttr(v_scope, "pop"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value_name"), nil}, pyKwDict()))
																						} else {
																							tmp22 := v_previous_value
																							pySetIndex(v_scope, pyGetAttr(v_stmt, "value_name"), tmp22)
																						}
																					}
																					return "", nil
																				})
																			if tmp23 == "return" {
																				return tmp24
																			}
																			_ = tmp24
																		} else {
																			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "While")}, pyKwDict()))) {
																				v_cond_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "condition"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
																				if pyTruthy((!pyIn(v_cond_type, pySetOf("boolean", "unknown")))) {
																					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"while の条件は真偽値にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
																				}
																				tmp25 := v_self
																				pySetAttr(tmp25, "_loop_depth", pyAugOp("+=", pyGetAttr(tmp25, "_loop_depth"), int64(1)))
																				tmp27, tmp28 := pyTry(
																					func() (string, interface{}) {
																						_ = pyCall(pyGetAttr(v_self, "_check_body"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "body"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("block", true)))
																						return "", nil
																					},
																					[]pyHandler{},
																					func() (string, interface{}) {
																						tmp26 := v_self
																						pySetAttr(tmp26, "_loop_depth", pyAugOp("-=", pyGetAttr(tmp26, "_loop_depth"), int64(1)))
																						return "", nil
																					})
																				if tmp27 == "return" {
																					return tmp28
																				}
																				_ = tmp28
																			} else {
																				if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Try")}, pyKwDict()))) {
																					_ = pyCall(pyGetAttr(v_self, "_check_body"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "body"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("block", true)))
																					if pyTruthy(pyGetAttr(v_stmt, "has_catch")) {
																						v_previous = func() interface{} {
																							if pyTruthy(pyGetAttr(v_stmt, "catch_name")) {
																								return pyCall(pyGetAttr(v_scope, "get"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "catch_name")}, pyKwDict()))
																							}
																							return nil
																						}()
																						if pyTruthy(pyGetAttr(v_stmt, "catch_name")) {
																							tmp29 := "record"
																							pySetIndex(v_scope, pyGetAttr(v_stmt, "catch_name"), tmp29)
																						}
																						tmp31, tmp32 := pyTry(
																							func() (string, interface{}) {
																								_ = pyCall(pyGetAttr(v_self, "_check_body"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "catch_body"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("block", true)))
																								return "", nil
																							},
																							[]pyHandler{},
																							func() (string, interface{}) {
																								if pyTruthy(pyGetAttr(v_stmt, "catch_name")) {
																									if pyTruthy((pyIs(v_previous, nil))) {
																										_ = pyCall(pyGetAttr(v_scope, "pop"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "catch_name"), nil}, pyKwDict()))
																									} else {
																										tmp30 := v_previous
																										pySetIndex(v_scope, pyGetAttr(v_stmt, "catch_name"), tmp30)
																									}
																								}
																								return "", nil
																							})
																						if tmp31 == "return" {
																							return tmp32
																						}
																						_ = tmp32
																					}
																					if pyTruthy(pyGetAttr(v_stmt, "finally_body")) {
																						_ = pyCall(pyGetAttr(v_self, "_check_body"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "finally_body"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("block", true)))
																					}
																				} else {
																					if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Throw")}, pyKwDict()))) {
																						v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
																						if pyTruthy((!pyIn(v_value_type, pySetOf("string", "record", "unknown")))) {
																							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"throw の後ろは文字列か、message を持つレコードにしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
																						}
																					} else {
																						if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Remind")}, pyKwDict()))) {
																							v_decl = pyCall(pyGetAttr(pyGetAttr(v_self, "reminder_decls"), "get"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "name")}, pyKwDict()))
																							if pyTruthy((pyIs(v_decl, nil))) {
																								v_decl = pyCall(pyBuiltinValue("next"), pyMakeArgs([]interface{}{func() interface{} {
																									out := &pyList{}
																									var v_d interface{}
																									_ = v_d
																									for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "reminders")) {
																										v_d = tmp1
																										if !pyTruthy((pyEq(pyGetAttr(v_d, "name"), pyGetAttr(v_stmt, "name")))) {
																											continue
																										}
																										out.items = append(out.items, v_d)
																									}
																									return out
																								}(), nil}, pyKwDict()))
																							}
																							if pyTruthy((pyIs(v_decl, nil))) {
																								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("reminder "+pyStr(pyGetAttr(v_stmt, "name"))+" が宣言されていません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "name"), func() interface{} {
																									out := &pyList{}
																									var v_d interface{}
																									_ = v_d
																									for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "reminders")) {
																										v_d = tmp1
																										out.items = append(out.items, pyGetAttr(v_d, "name"))
																									}
																									return out
																								}()}, pyKwDict()))), ("reminder " + pyStr(pyGetAttr(v_stmt, "name")) + " { ... } のように宣言してください。")), pyGetAttr(v_stmt, "line")}, pyKwDict())))
																							}
																							if pyTruthy((!pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "args")}, pyKwDict())), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "params")}, pyKwDict()))))) {
																								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("reminder " + pyStr(pyGetAttr(v_stmt, "name")) + " の引数は" + pyStr(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "params")}, pyKwDict()))) + "個です。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
																							}
																							for _, tmp33 := range pyIter(pyGetAttr(v_stmt, "args")) {
																								v_arg = tmp33
																								_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_arg, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
																							}
																							if pyTruthy((!pyIs(pyGetAttr(v_stmt, "at_text"), nil))) {
																								v_at_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "at_text"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
																								if pyTruthy((!pyIn(v_at_type, pySetOf("string", "number", "record", "unknown")))) {
																									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"remind at の後ろは日時文字列にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
																								}
																								if pyTruthy(func() interface{} {
																									tmp34 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "at_text"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
																									if !pyTruthy(tmp34) {
																										return tmp34
																									}
																									tmp35 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_stmt, "at_text"), "value"), &pyType{name: "str"}}, pyKwDict()))
																									return tmp35
																								}()) {
																									_ = pyCall(pyGetAttr(v_self, "_check_datetime_text"), pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_stmt, "at_text"), "value"), pyGetAttr(v_stmt, "line"), "remind at"}, pyKwDict()))
																								}
																							} else {
																								v_delay_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "delay_seconds"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
																								if pyTruthy((!pyIn(v_delay_type, pySetOf("number", "unknown")))) {
																									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"remind の遅延は数値にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
																								}
																								v_literal = fn_checker__literal_number(pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "delay_seconds")}, pyKwDict()))
																								if pyTruthy(func() interface{} {
																									tmp36 := (!pyIs(v_literal, nil))
																									if !pyTruthy(tmp36) {
																										return tmp36
																									}
																									tmp37 := pyUnaryOp("not", (pyCompare(int64(1), v_literal) <= 0 && pyCompare(v_literal, pyBinOp("*", int64(365), int64(86400))) <= 0))
																									return tmp37
																								}()) {
																									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"リマインダーの遅延は1秒〜365日にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
																								}
																							}
																						} else {
																							if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "ExprStmt")}, pyKwDict()))) {
																								_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
																							} else {
																								if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Log")}, pyKwDict()))) {
																									if pyTruthy((pyIs(pyCall(&pyFunc{name: "normalize_level", fn: func(args *pyArgs) interface{} { return pyNormalizeLevel(pyStr(args.pos[0])) }}, pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_stmt, "level", "info"}, pyKwDict()))}, pyKwDict())), nil))) {
																										return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"log のレベルは debug、info、warn、error のどれかです。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
																									}
																									_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
																								} else {
																									if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_stmt, pyGetAttr(&pyModule{name: "ast_nodes"}, "Stop")}, pyKwDict()))) {
																									} else {
																										return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"知らない文です。", pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_stmt, "line", int64(1)}, pyKwDict()))}, pyKwDict())))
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
	return nil
}

func fn_checker_Checker__check_assign(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_stmt := pyPos(args, 1, "stmt", pyMissing)
	_ = v_stmt
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	var v_base_type interface{}
	_ = v_base_type
	var v_expected interface{}
	_ = v_expected
	var v_index_type interface{}
	_ = v_index_type
	var v_name interface{}
	_ = v_name
	var v_value_type interface{}
	_ = v_value_type
	v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "value"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "target"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Var")}, pyKwDict()))) {
		v_name = pyGetAttr(pyGetAttr(v_stmt, "target"), "name")
		if pyTruthy((!pyIn(v_name, v_scope))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("変数 "+pyStr(v_name)+" がありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_name, v_scope}, pyKwDict()))), "最初は let で宣言してください。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
		v_expected = pyIndex(v_scope, v_name)
		if pyTruthy(pyCall(pyGetAttr(v_expected, "startswith"), pyMakeArgs([]interface{}{"store_"}, pyKwDict()))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " 自体には代入できません。項目へ代入してください（例: " + pyStr(v_name) + ".points = 1）。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	} else {
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "target"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Index")}, pyKwDict()))) {
			v_base_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_stmt, "target"), "target"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
			v_index_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_stmt, "target"), "index"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
			if pyTruthy((pyEq(v_base_type, "record"))) {
				if pyTruthy((!pyIn(v_index_type, pySetOf("string", "unknown")))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"辞書のキーは文字列にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
				}
			} else {
				if pyTruthy((pyIn(v_base_type, pySetOf("list", "unknown")))) {
					if pyTruthy((!pyIn(v_index_type, pySetOf("number", "unknown")))) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"添字は整数にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
					}
				} else {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"添字へ代入できるのは辞書とリストです。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
				}
			}
			v_expected = "unknown"
		} else {
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "target"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Property")}, pyKwDict()))) {
				v_base_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_stmt, "target"), "target"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
				if pyTruthy((pyEq(v_base_type, "record"))) {
					v_expected = "unknown"
				} else {
					if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_base_type, "startswith"), pyMakeArgs([]interface{}{"store_"}, pyKwDict())))) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"代入できるのは変数・store の項目・辞書・リストの要素だけです。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
					} else {
						v_expected = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "target"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
					}
				}
			} else {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"代入できるのは変数・store の項目・辞書・リストの要素だけです。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
			}
		}
	}
	if pyTruthy((pyEq(pyGetAttr(v_stmt, "op"), "-="))) {
		if pyTruthy(func() interface{} {
			tmp1 := (!pyIn(v_expected, pySetOf("number", "unknown")))
			if pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (!pyIn(v_value_type, pySetOf("number", "unknown")))
			return tmp2
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"-= の両側は数値にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
		return nil
	}
	if pyTruthy((pyEq(pyGetAttr(v_stmt, "op"), "+="))) {
		if pyTruthy((pyEq(v_expected, "record"))) {
			if pyTruthy((!pyIn(v_value_type, pySetOf("record", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"+= で辞書へ足せるのは辞書です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
			}
			return nil
		}
		if pyTruthy((pyEq(v_expected, "list"))) {
			if pyTruthy((!pyIn(v_value_type, pySetOf("list", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"+= でリストへ足せるのはリストです。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
			}
			return nil
		}
		if pyTruthy((pyEq(v_expected, "string"))) {
			if pyTruthy((!pyIn(v_value_type, pySetOf("string", "number", "boolean", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"+= で文字列へ足せるのは文字列・数値・真偽値です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
			}
			return nil
		}
		if pyTruthy(func() interface{} {
			tmp3 := (!pyIn(v_expected, pySetOf("number", "unknown")))
			if pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := (!pyIn(v_value_type, pySetOf("number", "unknown")))
			return tmp4
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"+= の両側は数値か文字列にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
		return nil
	}
	if pyTruthy(func() interface{} {
		tmp5 := (!pyEq(v_expected, "unknown"))
		if !pyTruthy(tmp5) {
			return tmp5
		}
		tmp6 := (!pyEq(v_value_type, "unknown"))
		if !pyTruthy(tmp6) {
			return tmp6
		}
		tmp7 := (!pyEq(v_expected, v_value_type))
		return tmp7
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("代入先は" + pyStr(pyCall(pyGetAttr(g_checker__TYPE_NAMES_JA, "get"), pyMakeArgs([]interface{}{v_expected, v_expected}, pyKwDict()))) + "ですが、" + pyStr(pyCall(pyGetAttr(g_checker__TYPE_NAMES_JA, "get"), pyMakeArgs([]interface{}{v_value_type, v_value_type}, pyKwDict()))) + "を入れようとしています。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_permission_list(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_expr := pyPos(args, 1, "expr", pyMissing)
	_ = v_expr
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	v_line := pyPos(args, 6, "line", pyMissing)
	_ = v_line
	v_what := pyPos(args, 7, "what", pyMissing)
	_ = v_what
	var v_item interface{}
	_ = v_item
	var v_name interface{}
	_ = v_name
	var v_seen interface{}
	_ = v_seen
	var v_value_type interface{}
	_ = v_value_type
	v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	if pyTruthy((!pyIn(v_value_type, pySetOf("list", "unknown")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " は権限名の並びにしてください（例: permissions manage_messages, kick_members）。"), v_line}, pyKwDict())))
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "ListLiteral")}, pyKwDict()))) {
		v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
		for _, tmp1 := range pyIter(pyGetAttr(v_expr, "items")) {
			v_item = tmp1
			if pyTruthy(func() interface{} {
				tmp2 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_item, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict())))
				if pyTruthy(tmp2) {
					return tmp2
				}
				tmp3 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), &pyType{name: "str"}}, pyKwDict())))
				return tmp3
			}()) {
				continue
			}
			v_name = pyGetAttr(v_item, "value")
			if pyTruthy((!pyIn(v_name, g_checker_PERMISSIONS))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", ("知らない権限 "+pyStr(v_name)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_name, g_checker_PERMISSIONS}, pyKwDict()))), "使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{g_checker_PERMISSIONS}, pyKwDict()))), " です。"), v_line}, pyKwDict())))
			}
			if pyTruthy((pyIn(v_name, v_seen))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("権限 " + pyStr(v_name) + " が重なっています。"), v_line}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{v_name}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp4 := (pyEq(v_name, "administrator"))
				if !pyTruthy(tmp4) {
					return tmp4
				}
				tmp5 := (!pyIn("administrator", pyGetAttr(v_self, "_actor_permissions")))
				return tmp5
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"administrator 権限を与えるには permission administrator の宣言が必要です。強すぎるため、必要な権限だけにしてください。", v_line}, pyKwDict())))
			}
		}
	}
	return nil
}

func fn_checker_Checker__check_leave_guild(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_stmt := pyPos(args, 1, "stmt", pyMissing)
	_ = v_stmt
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	var v_actual interface{}
	_ = v_actual
	var v_bot interface{}
	_ = v_bot
	var v_key interface{}
	_ = v_key
	var v_reason interface{}
	_ = v_reason
	var v_text interface{}
	_ = v_text
	v_bot = pyGetAttr(pyGetAttr(v_self, "program"), "bot")
	if pyTruthy(func() interface{} {
		tmp1 := (pyIs(v_bot, nil))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyUnaryOp("not", pyGetAttr(v_bot, "guild_leave"))
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"leave_guild には bot 宣言の guild_leave enabled が必要です。誤退出を防ぐため、退出を使うBotだけ明示してください（既定は無効です）。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
	}
	if pyTruthy((pyIn(v_context, pySetOf("function", "reminder")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"leave_guild は関数や reminder の中には書けません。退出の判断をしたハンドラやコマンドへ、明示文として直接書いてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
	}
	if pyTruthy((pyIn(v_context, pySetOf("guild_leave", "disconnect", "reconnect", "ready", "schedule_global")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("on " + pyStr(v_context) + " の中では leave_guild は使えません。サーバーが決まっている場所へ書いてください。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp3 := (!pyIn(v_context, g_checker_GUILD_CONTEXTS))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := pyUnaryOp("not", v_guild_only)
		return tmp4
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"leave_guild はサーバー内だけの操作です。guild_only を宣言してください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
	}
	if pyTruthy((!pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "args")}, pyKwDict())), int64(1)))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"leave_guild の後ろには対象のサーバーが必要です（例: leave_guild guild reason \"許可サーバーではありません\"）。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
	}
	v_actual = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_stmt, "args"), int64(0)), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	if pyTruthy((!pyIn(v_actual, pySetOf("guild", "unknown")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"leave_guild の対象はサーバーにしてください（例: leave_guild guild reason \"理由\"）。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
	}
	for _, tmp5 := range pyIter(pyGetAttr(v_stmt, "options")) {
		v_key = tmp5
		if pyTruthy((!pyEq(v_key, "reason"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("leave_guild に " + pyStr(v_key) + " は書けません。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	if pyTruthy((!pyIn("reason", pyGetAttr(v_stmt, "options")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"leave_guild には reason が必要です（例: leave_guild guild reason \"許可サーバーではありません\"）。理由は記録に残ります。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_stmt, "options"), "reason"), v_scope, v_context, "reason", v_permissions, v_guild_only}, pyKwDict()))
	v_reason = pyIndex(pyGetAttr(v_stmt, "options"), "reason")
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_reason, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
		v_text = pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_reason, "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(512)) <= 0))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"leave_guild の reason は1〜512文字にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	return nil
}

func fn_checker_Checker__check_action(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_stmt := pyPos(args, 1, "stmt", pyMissing)
	_ = v_stmt
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	var v_activity interface{}
	_ = v_activity
	var v_actual interface{}
	_ = v_actual
	var v_allowed interface{}
	_ = v_allowed
	var v_allowed_options interface{}
	_ = v_allowed_options
	var v_arg_types interface{}
	_ = v_arg_types
	var v_category_type interface{}
	_ = v_category_type
	var v_changed interface{}
	_ = v_changed
	var v_clear_key interface{}
	_ = v_clear_key
	var v_durations interface{}
	_ = v_durations
	var v_enum_values interface{}
	_ = v_enum_values
	var v_expected interface{}
	_ = v_expected
	var v_expr interface{}
	_ = v_expr
	var v_item interface{}
	_ = v_item
	var v_key interface{}
	_ = v_key
	var v_limit interface{}
	_ = v_limit
	var v_minutes interface{}
	_ = v_minutes
	var v_notice interface{}
	_ = v_notice
	var v_status interface{}
	_ = v_status
	var v_stmt_options interface{}
	_ = v_stmt_options
	var v_text interface{}
	_ = v_text
	var v_text_type interface{}
	_ = v_text_type
	var v_url interface{}
	_ = v_url
	var v_value interface{}
	_ = v_value
	var v_value_type interface{}
	_ = v_value_type
	if pyTruthy((pyEq(pyGetAttr(v_stmt, "kind"), "leave_guild"))) {
		_ = pyCall(pyGetAttr(v_self, "_check_leave_guild"), pyMakeArgs([]interface{}{v_stmt, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		return nil
	}
	_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "kind"), v_permissions, v_guild_only, v_context, pyGetAttr(v_stmt, "line")}, pyKwDict()))
	if pyTruthy((pyEq(pyGetAttr(v_stmt, "kind"), "play_soundboard_sound"))) {
		if pyTruthy(func() interface{} {
			tmp1 := (!pyIn("speak", v_permissions))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (!pyIn("administrator", v_permissions))
			return tmp2
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"play_soundboard_sound には permission speak（ボイスチャンネルでの発言）か bot_permission speak の宣言も必要です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	if pyTruthy((pyIn(pyGetAttr(v_stmt, "kind"), pySetOf("mute_member", "unmute_member", "deafen_member", "undeafen_member", "move_member", "disconnect_member")))) {
		_ = pyCall(pyGetAttr(v_self, "_require_voice_intent"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "line"), pyGetAttr(v_stmt, "kind")}, pyKwDict()))
	}
	if pyTruthy(func() interface{} {
		tmp3 := (pyEq(pyGetAttr(v_stmt, "kind"), "join_voice"))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := (pyIn("listen", pyGetAttr(v_stmt, "options")))
		return tmp4
	}()) {
		if pyTruthy(pyUnaryOp("not", func() interface{} {
			tmp5 := (!pyIs(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), nil))
			if !pyTruthy(tmp5) {
				return tmp5
			}
			tmp6 := pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "voice_recording")
			return tmp6
		}())) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"join_voice listen には bot 宣言の voice_recording enabled が必要です。音声受信は明示opt-inのときだけ有効になります。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	if pyTruthy((pyEq(pyGetAttr(v_stmt, "kind"), "start_recording"))) {
		if pyTruthy(pyUnaryOp("not", func() interface{} {
			tmp7 := (!pyIs(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), nil))
			if !pyTruthy(tmp7) {
				return tmp7
			}
			tmp8 := pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "voice_recording")
			return tmp8
		}())) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"start_recording には bot 宣言の voice_recording enabled が必要です。録音は既定で無効です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyIn("consent_notice", pyGetAttr(v_stmt, "options")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"start_recording には consent_notice が必要です（例: start_recording consent_notice \"録音を開始します\" max_seconds 60）。参加者への告知なしに録音はできません。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	if pyTruthy((pyIn(pyGetAttr(v_stmt, "kind"), g_checker_VOICE_ACTIONS))) {
		_ = pyCall(pyGetAttr(v_self, "_require_voice_intent"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "line"), pyGetAttr(v_stmt, "kind")}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp9 := (!pyIn(v_context, g_checker_GUILD_CONTEXTS))
			if !pyTruthy(tmp9) {
				return tmp9
			}
			tmp10 := pyUnaryOp("not", v_guild_only)
			return tmp10
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(pyGetAttr(v_stmt, "kind")) + " はサーバー内だけの操作です。guild_only を宣言してください。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	if pyTruthy((pyEq(pyGetAttr(v_stmt, "kind"), "set_presence"))) {
		if pyTruthy((pyEq(v_context, "disconnect"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"on disconnect の中ではプレゼンスを変更できません。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
		v_status = func() interface{} {
			if pyTruthy(func() interface{} {
				tmp11 := pyGetAttr(v_stmt, "args")
				if !pyTruthy(tmp11) {
					return tmp11
				}
				tmp12 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_stmt, "args"), int64(0)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
				return tmp12
			}()) {
				return pyGetAttr(pyIndex(pyGetAttr(v_stmt, "args"), int64(0)), "value")
			}
			return ""
		}()
		v_activity = func() interface{} {
			if pyTruthy(func() interface{} {
				tmp13 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "args")}, pyKwDict())), int64(1)) > 0)
				if !pyTruthy(tmp13) {
					return tmp13
				}
				tmp14 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_stmt, "args"), int64(1)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
				return tmp14
			}()) {
				return pyGetAttr(pyIndex(pyGetAttr(v_stmt, "args"), int64(1)), "value")
			}
			return ""
		}()
		v_text = ""
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "args")}, pyKwDict())), int64(2)) > 0)) {
			v_text_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_stmt, "args"), int64(2)), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
			if pyTruthy((!pyIn(v_text_type, pySetOf("string", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"アクティビティの文章は文字列にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
			}
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_stmt, "args"), int64(2)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
				v_text = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_stmt, "args"), int64(2)), "value")}, pyKwDict()))
			}
		}
		v_url = ""
		if pyTruthy((pyIn("url", pyGetAttr(v_stmt, "options")))) {
			_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_stmt, "options"), "url"), v_scope, v_context, "url", v_permissions, v_guild_only}, pyKwDict()))
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_stmt, "options"), "url"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
				v_url = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_stmt, "options"), "url"), "value")}, pyKwDict()))
			}
		}
		if pyTruthy(func() interface{} {
			if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "args")}, pyKwDict())), int64(2)) > 0)) {
				return pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_stmt, "args"), int64(2)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			}
			return true
		}()) {
			_ = pyCall(pyGetAttr(v_self, "_check_presence_values"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{v_status}, pyKwDict())), pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{v_activity}, pyKwDict())), v_text, v_url, pyGetAttr(v_stmt, "line")}, pyKwDict()))
		} else {
			_ = pyCall(pyGetAttr(v_self, "_check_presence_values"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{v_status}, pyKwDict())), pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{v_activity}, pyKwDict())), "x", func() interface{} {
				tmp15 := v_url
				if pyTruthy(tmp15) {
					return tmp15
				}
				tmp16 := func() interface{} {
					if pyTruthy((pyEq(v_activity, "streaming"))) {
						return "https://example.com"
					}
					return ""
				}()
				return tmp16
			}(), pyGetAttr(v_stmt, "line")}, pyKwDict()))
		}
		return nil
	}
	v_arg_types = pyIndex(pyDictOf("kick", pyListOf("member"), "ban", pyListOf("member"), "unban", pyListOf("user"), "timeout", pyListOf("member"), "remove_timeout", pyListOf("member"), "add_role", pyListOf("member", "role"), "remove_role", pyListOf("member", "role"), "delete_role", pyListOf("role"), "delete_channel", pyListOf("channel"), "rename_channel", pyListOf("channel", "string"), "set_topic", pyListOf("channel", "string"), "pin", pyListOf("message"), "unpin", pyListOf("message"), "delete_message", pyListOf("message"), "end_poll", pyListOf("message"), "add_reaction", pyListOf("message", "string"), "remove_reaction", pyListOf("message", "string"), "clear_reactions", pyListOf("message"), "send_dm", pyListOf("member"), "join_voice", pyListOf("channel"), "leave_voice", pyListOf(), "play", pyListOf("string"), "speak", pyListOf("string"), "pause_playback", pyListOf(), "resume_playback", pyListOf(), "stop_playback", pyListOf(), "set_nickname", pyListOf("member", "string"), "edit_role", pyListOf("role"), "edit_channel", pyListOf("channel"), "set_channel_overwrite", pyListOf("channel", "role"), "clear_channel_overwrite", pyListOf("channel", "role"), "delete_invite", pyListOf("invite"), "delete_webhook", pyListOf("webhook"), "edit_webhook", pyListOf("webhook"), "send_webhook", pyListOf("webhook"), "join_thread", pyListOf("thread"), "leave_thread", pyListOf("thread"), "add_thread_member", pyListOf("thread", "member"), "remove_thread_member", pyListOf("thread", "member"), "archive_thread", pyListOf("thread"), "unarchive_thread", pyListOf("thread"), "lock_thread", pyListOf("thread"), "unlock_thread", pyListOf("thread"), "edit_thread", pyListOf("thread"), "delete_thread", pyListOf("thread"), "add_thread_tags", pyListOf("thread", "list"), "remove_thread_tags", pyListOf("thread", "list"), "set_thread_tags", pyListOf("thread", "list"), "crosspost", pyListOf("message"), "edit_stage", pyListOf("stage_instance"), "end_stage", pyListOf("stage_instance"), "invite_speaker", pyListOf("member"), "move_to_audience", pyListOf("member"), "edit_scheduled_event", pyListOf("scheduled_event"), "delete_scheduled_event", pyListOf("scheduled_event"), "start_scheduled_event", pyListOf("scheduled_event"), "end_scheduled_event", pyListOf("scheduled_event"), "cancel_scheduled_event", pyListOf("scheduled_event"), "edit_automod_rule", pyListOf("automod_rule"), "delete_automod_rule", pyListOf("automod_rule"), "edit_guild", pyListOf("guild"), "edit_emoji", pyListOf("emoji"), "delete_emoji", pyListOf("emoji"), "edit_forum_tag", pyListOf("forum_tag"), "delete_forum_tag", pyListOf("forum_tag"), "edit_sticker", pyListOf("sticker"), "delete_sticker", pyListOf("sticker"), "edit_soundboard_sound", pyListOf("soundboard_sound"), "delete_soundboard_sound", pyListOf("soundboard_sound"), "play_soundboard_sound", pyListOf("channel", "soundboard_sound"), "mute_member", pyListOf("member"), "unmute_member", pyListOf("member"), "deafen_member", pyListOf("member"), "undeafen_member", pyListOf("member"), "move_member", pyListOf("member", "channel"), "disconnect_member", pyListOf("member"), "remove_user_reaction", pyListOf("message", "string", "member"), "clear_reaction", pyListOf("message", "string"), "edit_channel_overwrite", pyListOf("channel", "role"), "sync_channel_permissions", pyListOf("channel"), "lock_channel", pyListOf("channel"), "unlock_channel", pyListOf("channel"), "send_sticker", pyListOf("channel", "sticker"), "start_recording", pyListOf(), "stop_recording", pyListOf()), pyGetAttr(v_stmt, "kind"))
	for _, tmp17 := range pyIter(pyCall(pyBuiltinValue("zip"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "args"), v_arg_types}, pyKwDict()))) {
		tmp18 := pyUnpack(tmp17, 2)
		v_expr = tmp18[0]
		v_expected = tmp18[1]
		v_actual = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		v_allowed = pySetOf(v_expected, "unknown")
		if pyTruthy((pyEq(v_expected, "user"))) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"member"}, pyKwDict()))
		}
		if pyTruthy(func() interface{} {
			tmp19 := (pyEq(v_expected, "member"))
			if !pyTruthy(tmp19) {
				return tmp19
			}
			tmp20 := (pyEq(pyGetAttr(v_stmt, "kind"), "send_dm"))
			return tmp20
		}()) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"user"}, pyKwDict()))
		}
		if pyTruthy((pyEq(v_expected, "channel"))) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"thread"}, pyKwDict()))
		}
		if pyTruthy(func() interface{} {
			tmp21 := (pyEq(v_expected, "role"))
			if !pyTruthy(tmp21) {
				return tmp21
			}
			tmp22 := (pyIn(pyGetAttr(v_stmt, "kind"), pySetOf("set_channel_overwrite", "clear_channel_overwrite", "edit_channel_overwrite")))
			return tmp22
		}()) {
			_ = pyCall(pyGetAttr(v_allowed, "update"), pyMakeArgs([]interface{}{pySetOf("member", "user", "mentionable")}, pyKwDict()))
		}
		if pyTruthy(func() interface{} {
			tmp23 := (pyEq(v_expected, "string"))
			if !pyTruthy(tmp23) {
				return tmp23
			}
			tmp24 := (pyIn(pyGetAttr(v_stmt, "kind"), pySetOf("add_reaction", "remove_reaction", "clear_reaction", "remove_user_reaction")))
			return tmp24
		}()) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"emoji"}, pyKwDict()))
		}
		if pyTruthy((pyEq(v_expected, "sticker"))) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"string"}, pyKwDict()))
		}
		if pyTruthy(func() interface{} {
			tmp25 := (pyEq(v_expected, "channel"))
			if !pyTruthy(tmp25) {
				return tmp25
			}
			tmp26 := (pyEq(pyGetAttr(v_stmt, "kind"), "move_member"))
			return tmp26
		}()) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"none"}, pyKwDict()))
		}
		if pyTruthy(func() interface{} {
			tmp27 := (pyEq(v_expected, "member"))
			if !pyTruthy(tmp27) {
				return tmp27
			}
			tmp28 := (pyIn(pyGetAttr(v_stmt, "kind"), pySetOf("mute_member", "unmute_member", "deafen_member", "undeafen_member", "move_member", "disconnect_member", "remove_user_reaction")))
			return tmp28
		}()) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"user"}, pyKwDict()))
		}
		if pyTruthy((pyEq(v_expected, "invite"))) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"string"}, pyKwDict()))
		}
		if pyTruthy((pyEq(v_expected, "thread"))) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"channel"}, pyKwDict()))
		}
		if pyTruthy((pyEq(v_expected, "stage_instance"))) {
			_ = pyCall(pyGetAttr(v_allowed, "update"), pyMakeArgs([]interface{}{pySetOf("channel", "thread")}, pyKwDict()))
		}
		if pyTruthy((pyEq(v_expected, "soundboard_sound"))) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"string"}, pyKwDict()))
		}
		if pyTruthy(func() interface{} {
			tmp29 := (pyEq(v_expected, "member"))
			if !pyTruthy(tmp29) {
				return tmp29
			}
			tmp30 := (pyIn(pyGetAttr(v_stmt, "kind"), pySetOf("add_thread_member", "remove_thread_member", "invite_speaker", "move_to_audience")))
			return tmp30
		}()) {
			_ = pyCall(pyGetAttr(v_allowed, "add"), pyMakeArgs([]interface{}{"user"}, pyKwDict()))
		}
		if pyTruthy((!pyIn(v_actual, v_allowed))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(pyGetAttr(v_stmt, "kind")) + " の引数は" + pyStr(pyCall(pyGetAttr(g_checker__TYPE_NAMES_JA, "get"), pyMakeArgs([]interface{}{v_expected, v_expected}, pyKwDict()))) + "にしてください。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	if pyTruthy((pyIn(pyGetAttr(v_stmt, "kind"), pySetOf("send_dm", "send_webhook")))) {
		_ = pyCall(pyGetAttr(v_self, "_check_send_options"), pyMakeArgs([]interface{}{func() interface{} {
			out := newPyDict()
			var v_k interface{}
			_ = v_k
			var v_v interface{}
			_ = v_v
			for _, tmp1 := range pyIter(pyCall(pyGetAttr(pyGetAttr(v_stmt, "options"), "items"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
				tmp2 := pyUnpack(tmp1, 2)
				v_k = tmp2[0]
				v_v = tmp2[1]
				if !pyTruthy((pyIn(v_k, pySetOf("allow_mentions", "allow_targets", "reference", "attachments", "stickers", "media_urls", "silent")))) {
					continue
				}
				out.set(v_k, v_v)
			}
			return out
		}(), v_scope, v_context, v_permissions, v_guild_only, pyGetAttr(v_stmt, "line")}, pyKwDict("allow_reference", true, "allow_sticker", (!pyEq(pyGetAttr(v_stmt, "kind"), "send_webhook")))))
		if pyTruthy((!pyIs(pyGetAttr(v_stmt, "payload"), nil))) {
			_ = pyCall(pyGetAttr(v_self, "_check_payload"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "payload"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("allow_sticker", (!pyEq(pyGetAttr(v_stmt, "kind"), "send_webhook")))))
		} else {
			if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "args")}, pyKwDict())), int64(1)) > 0)) {
				_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_stmt, "args"), int64(1)), v_scope, v_context, (pyStr(pyGetAttr(v_stmt, "kind")) + " の本文"), v_permissions, v_guild_only}, pyKwDict()))
			}
		}
		v_stmt_options = func() interface{} {
			out := newPyDict()
			var v_k interface{}
			_ = v_k
			var v_v interface{}
			_ = v_v
			for _, tmp1 := range pyIter(pyCall(pyGetAttr(pyGetAttr(v_stmt, "options"), "items"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
				tmp2 := pyUnpack(tmp1, 2)
				v_k = tmp2[0]
				v_v = tmp2[1]
				if !pyTruthy((!pyIn(v_k, pySetOf("allow_mentions", "allow_targets", "reference", "attachments", "stickers", "media_urls", "silent")))) {
					continue
				}
				out.set(v_k, v_v)
			}
			return out
		}()
	} else {
		v_stmt_options = pyGetAttr(v_stmt, "options")
	}
	v_allowed_options = pyCall(pyGetAttr(pyDictOf("kick", pySetOf("reason"), "ban", pySetOf("reason", "delete_days"), "unban", pySetOf("reason"), "timeout", pySetOf("reason", "minutes", "hours", "days"), "remove_timeout", pySetOf("reason"), "delete_role", pySetOf("reason"), "delete_channel", pySetOf("reason"), "rename_channel", pySetOf("reason"), "set_topic", pySetOf("reason"), "add_role", pySetOf("reason"), "remove_role", pySetOf("reason"), "delete_message", pySetOf("delay"), "play", pySetOf("volume", "loop"), "speak", pySetOf("speaker", "rate", "volume"), "set_nickname", pySetOf("reason"), "edit_role", pySetOf("name", "color", "position", "hoist", "mentionable", "permissions", "reason"), "edit_channel", pySetOf("name", "topic", "category", "position", "slowmode", "nsfw", "reason", "default_sort_order", "default_layout", "require_tag", "default_thread_slowmode", "default_reaction_emoji"), "set_channel_overwrite", pySetOf("allow", "deny", "reason"), "clear_channel_overwrite", pySetOf("reason"), "delete_invite", pySetOf("reason"), "delete_webhook", pySetOf("reason"), "edit_webhook", pySetOf("name", "reason"), "send_webhook", pySetOf("username", "avatar_url"), "join_thread", pySetOf("reason"), "leave_thread", pySetOf("reason"), "add_thread_member", pySetOf("reason"), "remove_thread_member", pySetOf("reason"), "archive_thread", pySetOf("reason"), "unarchive_thread", pySetOf("reason"), "lock_thread", pySetOf("reason"), "unlock_thread", pySetOf("reason"), "edit_thread", pySetOf("name", "archived", "locked", "invitable", "pinned", "slowmode", "auto_archive_minutes", "tags", "reason"), "delete_thread", pySetOf("reason"), "add_thread_tags", pySetOf("reason"), "remove_thread_tags", pySetOf("reason"), "set_thread_tags", pySetOf("reason"), "crosspost", pySetOf("reason"), "edit_stage", pySetOf("topic", "privacy", "reason"), "end_stage", pySetOf("reason"), "invite_speaker", pySetOf("reason"), "move_to_audience", pySetOf("reason"), "edit_scheduled_event", pySetOf("name", "description", "channel", "location", "start_at", "end_at", "entity_type", "privacy", "image", "clear_image", "reason"), "delete_scheduled_event", pySetOf("reason"), "start_scheduled_event", pySetOf("reason"), "end_scheduled_event", pySetOf("reason"), "cancel_scheduled_event", pySetOf("reason"), "edit_automod_rule", pySetOf("name", "enabled", "keywords", "regex_patterns", "presets", "allow_list", "mention_limit", "mention_raid_protection", "actions", "alert_channel", "timeout_minutes", "custom_message", "exempt_roles", "exempt_channels", "event_type", "reason"), "delete_automod_rule", pySetOf("reason"), "edit_guild", pySetOf("name", "description", "icon", "banner", "clear_icon", "clear_banner", "splash", "discovery_splash", "clear_splash", "clear_discovery_splash", "system_channel_flags", "afk_channel", "afk_timeout", "system_channel", "rules_channel", "public_updates_channel", "preferred_locale", "verification_level", "default_notifications", "explicit_content_filter", "premium_progress_bar", "reason"), "edit_emoji", pySetOf("name", "roles", "reason"), "delete_emoji", pySetOf("reason"), "edit_sticker", pySetOf("name", "description", "emoji", "reason"), "delete_sticker", pySetOf("reason"), "edit_soundboard_sound", pySetOf("name", "volume", "emoji", "reason"), "delete_soundboard_sound", pySetOf("reason"), "edit_forum_tag", pySetOf("name", "emoji", "moderated", "reason"), "delete_forum_tag", pySetOf("reason"), "play_soundboard_sound", pySetOf("reason"), "join_voice", pySetOf("listen", "reason"), "mute_member", pySetOf("reason"), "unmute_member", pySetOf("reason"), "deafen_member", pySetOf("reason"), "undeafen_member", pySetOf("reason"), "move_member", pySetOf("reason"), "disconnect_member", pySetOf("reason"), "edit_channel_overwrite", pySetOf("allow", "deny", "neutral", "reason"), "sync_channel_permissions", pySetOf("reason"), "lock_channel", pySetOf("reason"), "unlock_channel", pySetOf("reason"), "start_recording", pySetOf("consent_notice", "notice_channel", "max_seconds", "language", "transcribe", "keep_recording"), "stop_recording", pySetOf("transcribe", "keep_recording")), "get"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "kind"), pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
	if pyTruthy((pyIn(pyGetAttr(v_stmt, "kind"), pySetOf("edit_role", "edit_channel", "edit_webhook", "edit_thread", "edit_stage", "edit_scheduled_event", "edit_automod_rule", "edit_guild", "edit_emoji", "edit_sticker", "edit_soundboard_sound", "edit_forum_tag")))) {
		v_changed = pyBinOp("-", pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{v_stmt_options}, pyKwDict())), pySetOf("reason"))
		if pyTruthy(pyUnaryOp("not", v_changed)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(pyGetAttr(v_stmt, "kind")) + " には変更する項目が必要です（例: edit_role role name \"新しい名前\"）。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	if pyTruthy((pyEq(pyGetAttr(v_stmt, "kind"), "edit_scheduled_event"))) {
		if pyTruthy(func() interface{} {
			tmp31 := (pyIn("image", v_stmt_options))
			if !pyTruthy(tmp31) {
				return tmp31
			}
			tmp32 := (pyIn("clear_image", v_stmt_options))
			return tmp32
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"image と clear_image は同時に指定できません。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	if pyTruthy((pyEq(pyGetAttr(v_stmt, "kind"), "edit_guild"))) {
		for _, tmp33 := range pyIter(pyTupleOf(pyTupleOf("icon", "clear_icon"), pyTupleOf("banner", "clear_banner"), pyTupleOf("splash", "clear_splash"), pyTupleOf("discovery_splash", "clear_discovery_splash"))) {
			tmp34 := pyUnpack(tmp33, 2)
			v_key = tmp34[0]
			v_clear_key = tmp34[1]
			if pyTruthy(func() interface{} {
				tmp35 := (pyIn(v_key, v_stmt_options))
				if !pyTruthy(tmp35) {
					return tmp35
				}
				tmp36 := (pyIn(v_clear_key, v_stmt_options))
				return tmp36
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " と " + pyStr(v_clear_key) + " は同時に指定できません。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
			}
		}
	}
	if pyTruthy(func() interface{} {
		tmp37 := (pyIn(pyGetAttr(v_stmt, "kind"), pySetOf("add_thread_tags", "remove_thread_tags", "set_thread_tags")))
		if !pyTruthy(tmp37) {
			return tmp37
		}
		tmp38 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "args")}, pyKwDict())), int64(1)) > 0)
		return tmp38
	}()) {
		_ = pyCall(pyGetAttr(v_self, "_check_string_list_literal"), pyMakeArgs([]interface{}{"tags", pyIndex(pyGetAttr(v_stmt, "args"), int64(1)), pyGetAttr(v_stmt, "line")}, pyKwDict()))
	}
	if pyTruthy(func() interface{} {
		tmp39 := (pyEq(pyGetAttr(v_stmt, "kind"), "set_channel_overwrite"))
		if !pyTruthy(tmp39) {
			return tmp39
		}
		tmp40 := pyUnaryOp("not", pyBinOp("&", pySetOf("allow", "deny"), pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{v_stmt_options}, pyKwDict()))))
		return tmp40
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"set_channel_overwrite には allow か deny が必要です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
	}
	for _, tmp41 := range pyIter(pyCall(pyGetAttr(v_stmt_options, "items"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
		tmp42 := pyUnpack(tmp41, 2)
		v_key = tmp42[0]
		v_expr = tmp42[1]
		if pyTruthy((!pyIn(v_key, v_allowed_options))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(pyGetAttr(v_stmt, "kind")) + " に " + pyStr(v_key) + " は書けません。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(v_key, "reason"))) {
			_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, "reason", v_permissions, v_guild_only}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp43 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
				if !pyTruthy(tmp43) {
					return tmp43
				}
				tmp44 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value")}, pyKwDict()))}, pyKwDict())), int64(512)) > 0)
				return tmp44
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reason は512文字以内にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
			}
		} else {
			if pyTruthy((pyIn(v_key, pySetOf("loop", "clear_icon", "clear_banner", "clear_image", "clear_splash", "clear_discovery_splash", "listen", "transcribe", "keep_recording")))) {
				continue
			} else {
				if pyTruthy((pyEq(v_key, "system_channel_flags"))) {
					_ = pyCall(pyGetAttr(v_self, "_check_string_list_literal"), pyMakeArgs([]interface{}{v_key, v_expr, pyGetAttr(v_stmt, "line")}, pyKwDict()))
					if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "ListLiteral")}, pyKwDict()))) {
						for _, tmp45 := range pyIter(pyGetAttr(v_expr, "items")) {
							v_item = tmp45
							if pyTruthy(func() interface{} {
								tmp46 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_item, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
								if !pyTruthy(tmp46) {
									return tmp46
								}
								tmp47 := (!pyIn(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_item, "value")}, pyKwDict())), g_commands_SYSTEM_CHANNEL_FLAGS))
								return tmp47
							}()) {
								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", "system_channel_flags は ", pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{g_commands_SYSTEM_CHANNEL_FLAGS}, pyKwDict()))}, pyKwDict()))), " のどれかにしてください。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
							}
						}
					}
					_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
				} else {
					if pyTruthy((pyIn(v_key, pySetOf("permissions", "allow", "deny", "neutral")))) {
						_ = pyCall(pyGetAttr(v_self, "_check_permission_list"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only, pyGetAttr(v_stmt, "line"), v_key}, pyKwDict()))
					} else {
						if pyTruthy((pyIn(v_key, pySetOf("name", "color", "topic", "username", "avatar_url", "description", "location", "start_at", "end_at", "entity_type", "privacy", "custom_message", "event_type", "trigger_type", "icon", "banner", "preferred_locale", "verification_level", "default_notifications", "explicit_content_filter", "emoji", "consent_notice", "language", "image", "splash", "discovery_splash", "default_sort_order", "default_layout", "default_reaction_emoji")))) {
							_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_key, v_permissions, v_guild_only}, pyKwDict()))
							if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
								v_text = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value")}, pyKwDict()))
								if pyTruthy(func() interface{} {
									tmp48 := (pyEq(v_key, "color"))
									if !pyTruthy(tmp48) {
										return tmp48
									}
									tmp49 := pyUnaryOp("not", pyCall(pyGetAttr(&pyModule{name: "re"}, "fullmatch"), pyMakeArgs([]interface{}{"#[0-9A-Fa-f]{6}", v_text}, pyKwDict())))
									return tmp49
								}()) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"color は #RRGGBB の形で書いてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
								if pyTruthy(func() interface{} {
									tmp50 := (pyEq(v_key, "name"))
									if !pyTruthy(tmp50) {
										return tmp50
									}
									tmp51 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_text, "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_text, "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict())), int64(100)) <= 0))
									return tmp51
								}()) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"name は1〜100文字にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
								if pyTruthy(func() interface{} {
									tmp52 := (pyEq(v_key, "topic"))
									if !pyTruthy(tmp52) {
										return tmp52
									}
									tmp53 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(1024)) > 0)
									return tmp53
								}()) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"topic は1024文字以内にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
								if pyTruthy(func() interface{} {
									tmp54 := (pyEq(v_key, "username"))
									if !pyTruthy(tmp54) {
										return tmp54
									}
									tmp55 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_text, "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_text, "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict())), int64(80)) <= 0))
									return tmp55
								}()) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"username は1〜80文字にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
								if pyTruthy(func() interface{} {
									tmp56 := (pyEq(v_key, "avatar_url"))
									if !pyTruthy(tmp56) {
										return tmp56
									}
									tmp57 := pyUnaryOp("not", pyCall(pyGetAttr(v_text, "startswith"), pyMakeArgs([]interface{}{"https://"}, pyKwDict())))
									return tmp57
								}()) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"avatar_url は https のURLにしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
								v_enum_values = pyCall(pyGetAttr(pyDictOf("entity_type", g_commands_SCHEDULED_EVENT_ENTITY_TYPES, "privacy", pyBinOp("|", g_commands_SCHEDULED_EVENT_PRIVACY_LEVELS, g_commands_STAGE_PRIVACY_LEVELS), "event_type", g_commands_AUTOMOD_EVENT_TYPES, "trigger_type", g_commands_AUTOMOD_TRIGGER_TYPES, "verification_level", g_commands_GUILD_VERIFICATION_LEVELS, "default_notifications", g_commands_GUILD_NOTIFICATION_LEVELS, "explicit_content_filter", g_commands_GUILD_CONTENT_FILTERS, "default_sort_order", g_commands_FORUM_SORT_ORDERS, "default_layout", g_commands_FORUM_LAYOUTS), "get"), pyMakeArgs([]interface{}{v_key}, pyKwDict()))
								if pyTruthy(func() interface{} {
									tmp58 := (!pyIs(v_enum_values, nil))
									if !pyTruthy(tmp58) {
										return tmp58
									}
									tmp59 := (!pyIn(v_text, v_enum_values))
									return tmp59
								}()) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", (pyStr(v_key)+" は "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{v_enum_values}, pyKwDict()))}, pyKwDict()))), " のどれかにしてください。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
								if pyTruthy((pyIn(v_key, pySetOf("start_at", "end_at")))) {
									_ = pyCall(pyGetAttr(v_self, "_check_datetime_text"), pyMakeArgs([]interface{}{v_text, pyGetAttr(v_stmt, "line"), v_key}, pyKwDict()))
								}
								if pyTruthy((pyIn(v_key, pySetOf("icon", "banner", "image", "splash", "discovery_splash")))) {
									_ = pyCall(pyGetAttr(v_self, "_check_asset_path"), pyMakeArgs([]interface{}{v_text, pyGetAttr(v_stmt, "line"), v_key, pySetOf(".png", ".jpg", ".jpeg", ".gif", ".webp")}, pyKwDict()))
								}
								if pyTruthy(func() interface{} {
									tmp60 := (pyEq(v_key, "description"))
									if !pyTruthy(tmp60) {
										return tmp60
									}
									tmp61 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(1000)) > 0)
									return tmp61
								}()) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"description は1000文字以内にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
								if pyTruthy(func() interface{} {
									tmp62 := (pyEq(v_key, "location"))
									if !pyTruthy(tmp62) {
										return tmp62
									}
									tmp63 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(100)) > 0)
									return tmp63
								}()) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"location は100文字以内にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
								if pyTruthy(func() interface{} {
									tmp64 := (pyEq(v_key, "custom_message"))
									if !pyTruthy(tmp64) {
										return tmp64
									}
									tmp65 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(150)) > 0)
									return tmp65
								}()) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"custom_message は150文字以内にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
								if pyTruthy(func() interface{} {
									tmp66 := (pyEq(v_key, "preferred_locale"))
									if !pyTruthy(tmp66) {
										return tmp66
									}
									tmp67 := (!pyIn(v_text, g_commands_LOCALES))
									return tmp67
								}()) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"preferred_locale は ja や en-US のようなロケールにしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
							}
						} else {
							if pyTruthy((pyEq(v_key, "category"))) {
								v_category_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
								if pyTruthy((!pyIn(v_category_type, pySetOf("channel", "string", "none", "unknown")))) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"category にはカテゴリチャンネルか none が必要です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
								}
							} else {
								if pyTruthy((pyIn(v_key, pySetOf("tags", "keywords", "regex_patterns", "presets", "allow_list", "actions", "exempt_roles", "exempt_channels", "roles")))) {
									v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
									if pyTruthy((!pyIn(v_value_type, pySetOf("list", "unknown")))) {
										return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " はリストにしてください（例: " + pyStr(v_key) + " [\"a\"]）。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
									}
									_ = pyCall(pyGetAttr(v_self, "_check_string_list_literal"), pyMakeArgs([]interface{}{v_key, v_expr, pyGetAttr(v_stmt, "line")}, pyKwDict()))
								} else {
									if pyTruthy((pyIn(v_key, pySetOf("channel", "alert_channel", "afk_channel", "system_channel", "rules_channel", "public_updates_channel", "notice_channel")))) {
										v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
										if pyTruthy((!pyIn(v_value_type, pySetOf("channel", "thread", "none", "unknown")))) {
											return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " にはチャンネルか none が必要です。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
										}
									} else {
										if pyTruthy((pyIn(v_key, pySetOf("hoist", "mentionable", "nsfw", "archived", "locked", "invitable", "pinned", "enabled", "mention_raid_protection", "premium_progress_bar", "require_tag", "moderated")))) {
											v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
											if pyTruthy((!pyIn(v_value_type, pySetOf("boolean", "unknown")))) {
												return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " は true か false にしてください。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
											}
										} else {
											v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
											if pyTruthy((!pyIn(v_value_type, pySetOf("number", "unknown")))) {
												return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " は数値にしてください。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
											}
											if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
												v_value = pyGetAttr(v_expr, "value")
												if pyTruthy(func() interface{} {
													tmp68 := (pyEq(v_key, "delete_days"))
													if !pyTruthy(tmp68) {
														return tmp68
													}
													tmp69 := pyUnaryOp("not", func() interface{} {
														tmp70 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
														if !pyTruthy(tmp70) {
															return tmp70
														}
														tmp71 := (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(7)) <= 0)
														return tmp71
													}())
													return tmp69
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"delete_days は0〜7の整数にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp72 := (pyEq(v_key, "volume"))
													if !pyTruthy(tmp72) {
														return tmp72
													}
													tmp73 := pyUnaryOp("not", (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(2)) <= 0))
													return tmp73
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"volume は0〜2にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp74 := (pyEq(v_key, "rate"))
													if !pyTruthy(tmp74) {
														return tmp74
													}
													tmp75 := pyUnaryOp("not", (pyCompare(0.5, v_value) <= 0 && pyCompare(v_value, int64(2)) <= 0))
													return tmp75
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"rate は0.5〜2にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp76 := (pyEq(v_key, "speaker"))
													if !pyTruthy(tmp76) {
														return tmp76
													}
													tmp77 := pyUnaryOp("not", func() interface{} {
														tmp78 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
														if !pyTruthy(tmp78) {
															return tmp78
														}
														tmp79 := (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(10000)) <= 0)
														return tmp79
													}())
													return tmp77
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"speaker は0〜10000の整数にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp80 := (pyEq(v_key, "delay"))
													if !pyTruthy(tmp80) {
														return tmp80
													}
													tmp81 := pyUnaryOp("not", (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(3600)) <= 0))
													return tmp81
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"delay は0〜3600秒にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp82 := (pyEq(v_key, "position"))
													if !pyTruthy(tmp82) {
														return tmp82
													}
													tmp83 := pyUnaryOp("not", func() interface{} {
														tmp84 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
														if !pyTruthy(tmp84) {
															return tmp84
														}
														tmp85 := (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(1000)) <= 0)
														return tmp85
													}())
													return tmp83
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"position は0〜1000の整数にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp86 := (pyEq(v_key, "default_thread_slowmode"))
													if !pyTruthy(tmp86) {
														return tmp86
													}
													tmp87 := pyUnaryOp("not", func() interface{} {
														tmp88 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
														if !pyTruthy(tmp88) {
															return tmp88
														}
														tmp89 := (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(21600)) <= 0)
														return tmp89
													}())
													return tmp87
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default_thread_slowmode は0〜21600秒の整数にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp90 := (pyEq(v_key, "slowmode"))
													if !pyTruthy(tmp90) {
														return tmp90
													}
													tmp91 := pyUnaryOp("not", func() interface{} {
														tmp92 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
														if !pyTruthy(tmp92) {
															return tmp92
														}
														tmp93 := (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(21600)) <= 0)
														return tmp93
													}())
													return tmp91
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"slowmode は0〜21600秒の整数にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp94 := (pyEq(v_key, "auto_archive_minutes"))
													if !pyTruthy(tmp94) {
														return tmp94
													}
													tmp95 := (!pyIn(v_value, g_commands_THREAD_AUTO_ARCHIVE_MINUTES))
													return tmp95
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"auto_archive_minutes は60、1440、4320、10080のどれかにしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp96 := (pyEq(v_key, "mention_limit"))
													if !pyTruthy(tmp96) {
														return tmp96
													}
													tmp97 := pyUnaryOp("not", func() interface{} {
														tmp98 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
														if !pyTruthy(tmp98) {
															return tmp98
														}
														tmp99 := (pyCompare(int64(1), v_value) <= 0 && pyCompare(v_value, int64(50)) <= 0)
														return tmp99
													}())
													return tmp97
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"mention_limit は1〜50の整数にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp100 := (pyEq(v_key, "timeout_minutes"))
													if !pyTruthy(tmp100) {
														return tmp100
													}
													tmp101 := pyUnaryOp("not", func() interface{} {
														tmp102 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
														if !pyTruthy(tmp102) {
															return tmp102
														}
														tmp103 := (pyCompare(int64(1), v_value) <= 0 && pyCompare(v_value, int64(40320)) <= 0)
														return tmp103
													}())
													return tmp101
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"timeout_minutes は1〜40320の整数にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp104 := (pyEq(v_key, "afk_timeout"))
													if !pyTruthy(tmp104) {
														return tmp104
													}
													tmp105 := (!pyIn(v_value, pySetOf(int64(60), int64(300), int64(900), int64(1800), int64(3600))))
													return tmp105
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"afk_timeout は60、300、900、1800、3600のどれかにしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp106 := (pyEq(v_key, "max_seconds"))
													if !pyTruthy(tmp106) {
														return tmp106
													}
													tmp107 := pyUnaryOp("not", func() interface{} {
														tmp108 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
														if !pyTruthy(tmp108) {
															return tmp108
														}
														tmp109 := (pyCompare(int64(1), v_value) <= 0 && pyCompare(v_value, int64(600)) <= 0)
														return tmp109
													}())
													return tmp107
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"max_seconds は1〜600の整数にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
												}
												if pyTruthy(func() interface{} {
													tmp110 := (pyEq(v_key, "volume"))
													if !pyTruthy(tmp110) {
														return tmp110
													}
													tmp111 := (pyEq(pyGetAttr(v_stmt, "kind"), "edit_soundboard_sound"))
													if !pyTruthy(tmp111) {
														return tmp111
													}
													tmp112 := pyUnaryOp("not", (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(1)) <= 0))
													return tmp112
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"サウンドボードの volume は0〜1にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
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
	if pyTruthy((pyEq(pyGetAttr(v_stmt, "kind"), "start_recording"))) {
		v_notice = pyCall(pyGetAttr(pyGetAttr(v_stmt, "options"), "get"), pyMakeArgs([]interface{}{"consent_notice"}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp113 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_notice, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp113) {
				return tmp113
			}
			tmp114 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_notice, "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_notice, "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict())), int64(500)) <= 0))
			return tmp114
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"consent_notice は1〜500文字にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	if pyTruthy(func() interface{} {
		tmp115 := (pyEq(pyGetAttr(v_stmt, "kind"), "edit_channel_overwrite"))
		if !pyTruthy(tmp115) {
			return tmp115
		}
		tmp116 := pyUnaryOp("not", pyBinOp("&", pySetOf("allow", "deny", "neutral"), pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{v_stmt_options}, pyKwDict()))))
		return tmp116
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"edit_channel_overwrite には allow、deny、neutral のどれかが必要です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp117 := (pyEq(pyGetAttr(v_stmt, "kind"), "set_nickname"))
		if !pyTruthy(tmp117) {
			return tmp117
		}
		tmp118 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_stmt, "args")}, pyKwDict())), int64(1)) > 0)
		return tmp118
	}()) {
		v_expr = pyIndex(pyGetAttr(v_stmt, "args"), int64(1))
		if pyTruthy(func() interface{} {
			tmp119 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp119) {
				return tmp119
			}
			tmp120 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value")}, pyKwDict()))}, pyKwDict())), int64(32)) > 0)
			return tmp120
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ニックネームは32文字以内にしてください（空文字で元に戻ります）。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
	}
	if pyTruthy(func() interface{} {
		tmp121 := (pyIn(pyGetAttr(v_stmt, "kind"), pySetOf("play", "speak")))
		if !pyTruthy(tmp121) {
			return tmp121
		}
		tmp122 := pyGetAttr(v_stmt, "args")
		return tmp122
	}()) {
		v_expr = pyIndex(pyGetAttr(v_stmt, "args"), int64(0))
		if pyTruthy(func() interface{} {
			tmp123 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp123) {
				return tmp123
			}
			tmp124 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value"), &pyType{name: "str"}}, pyKwDict()))
			return tmp124
		}()) {
			v_text = pyGetAttr(v_expr, "value")
			if pyTruthy((pyEq(pyGetAttr(v_stmt, "kind"), "play"))) {
				_ = pyCall(pyGetAttr(v_self, "_check_audio_path"), pyMakeArgs([]interface{}{v_text, pyGetAttr(v_stmt, "line")}, pyKwDict()))
			} else {
				if pyTruthy(func() interface{} {
					tmp125 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), func() interface{} {
						if pyTruthy(pyGetAttr(pyGetAttr(v_self, "program"), "bot")) {
							return pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "speech_max_chars")
						}
						return int64(200)
					}()) > 0)
					if !pyTruthy(tmp125) {
						return tmp125
					}
					tmp126 := func() interface{} {
						tmp127 := pyUnaryOp("not", pyGetAttr(pyGetAttr(v_self, "program"), "bot"))
						if pyTruthy(tmp127) {
							return tmp127
						}
						tmp128 := (pyEq(pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "speech_on_exceed"), "error"))
						return tmp128
					}()
					return tmp126
				}()) {
					v_limit = func() interface{} {
						if pyTruthy(pyGetAttr(pyGetAttr(v_self, "program"), "bot")) {
							return pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "speech_max_chars")
						}
						return int64(200)
					}()
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("speak の文章は" + pyStr(v_limit) + "文字以内にしてください。上限は bot 宣言の speech { max_chars 数値 } で変えられ、on_exceed split / truncate も選べます。"), pyGetAttr(v_stmt, "line")}, pyKwDict())))
				}
			}
		}
	}
	if pyTruthy((pyEq(pyGetAttr(v_stmt, "kind"), "timeout"))) {
		v_durations = func() interface{} {
			out := &pyList{}
			var v_key interface{}
			_ = v_key
			for _, tmp1 := range pyIter(pyTupleOf("minutes", "hours", "days")) {
				v_key = tmp1
				if !pyTruthy((pyIn(v_key, pyGetAttr(v_stmt, "options")))) {
					continue
				}
				out.items = append(out.items, v_key)
			}
			return out
		}()
		if pyTruthy((!pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_durations}, pyKwDict())), int64(1)))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"timeout には minutes、hours、days のどれか1つが必要です。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
		}
		v_key = pyIndex(v_durations, int64(0))
		v_expr = pyIndex(pyGetAttr(v_stmt, "options"), v_key)
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
			v_minutes = pyBinOp("*", pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value")}, pyKwDict())), pyIndex(pyDictOf("minutes", int64(1), "hours", int64(60), "days", int64(1440)), v_key))
			if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1), v_minutes) <= 0 && pyCompare(v_minutes, int64(40320)) <= 0))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"timeout は1分〜28日にしてください。", pyGetAttr(v_stmt, "line")}, pyKwDict())))
			}
		}
	}
	return nil
}

func fn_checker_Checker__check_datetime_text(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_text := pyPos(args, 1, "text", pyMissing)
	_ = v_text
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	v_what := pyPos(args, 3, "what", pyMissing)
	_ = v_what
	var v_datetime interface{}
	_ = v_datetime
	var v_normalized interface{}
	_ = v_normalized
	var v_parsed interface{}
	_ = v_parsed
	v_datetime = &pyType{name: "datetime"}
	v_normalized = pyCall(pyGetAttr(v_text, "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy(pyCall(pyGetAttr(v_normalized, "endswith"), pyMakeArgs([]interface{}{"Z"}, pyKwDict()))) {
		v_normalized = pyBinOp("+", pySlice(v_normalized, nil, pyUnaryOp("-", int64(1)), nil), "+00:00")
	}
	tmp1, tmp2 := pyTry(
		func() (string, interface{}) {
			v_parsed = pyCall(pyGetAttr(v_datetime, "fromisoformat"), pyMakeArgs([]interface{}{v_normalized}, pyKwDict()))
			return "", nil
		},
		[]pyHandler{{types: []string{"ValueError"}, fn: func(exc interface{}) (string, interface{}) {
			v__exc := exc
			_ = v__exc
			return "", pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " は ISO 8601 の日時にしてください（例: \"2026-12-24T19:00:00+09:00\"）。"), v_line}, pyKwDict())))
		}}},
		nil)
	if tmp1 == "return" {
		return tmp2
	}
	_ = tmp2
	if pyTruthy((pyIs(pyGetAttr(v_parsed, "tzinfo"), nil))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " にはタイムゾーンが必要です（例: \"2026-12-24T19:00:00+09:00\"）。"), v_line}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_asset_path(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_text := pyPos(args, 1, "text", pyMissing)
	_ = v_text
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	v_what := pyPos(args, 3, "what", pyMissing)
	_ = v_what
	v_extensions := pyPos(args, 4, "extensions", pyMissing)
	_ = v_extensions
	var v_suffix interface{}
	_ = v_suffix
	if pyTruthy(func() interface{} {
		tmp1 := (pyIn("://", v_text))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyCall(pyGetAttr(v_text, "startswith"), pyMakeArgs([]interface{}{pyTupleOf("http:", "https:")}, pyKwDict()))
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " ではURLを使えません。Botフォルダへ置いたファイルの相対パスを指定してください。"), v_line}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp3 := pyCall(pyGetAttr(v_text, "startswith"), pyMakeArgs([]interface{}{pyTupleOf("/", "~")}, pyKwDict()))
		if pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := (pyIn("..", pyCall(pyGetAttr(v_text, "split"), pyMakeArgs([]interface{}{"/"}, pyKwDict()))))
		return tmp4
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " のパスはBotフォルダ内の相対パスにしてください（例: assets/icon.png）。"), v_line}, pyKwDict())))
	}
	v_suffix = func() interface{} {
		if pyTruthy((pyIn(".", v_text))) {
			return pyBinOp("+", ".", pyCall(pyGetAttr(pyIndex(pyCall(pyGetAttr(v_text, "rsplit"), pyMakeArgs([]interface{}{".", int64(1)}, pyKwDict())), pyUnaryOp("-", int64(1))), "lower"), pyMakeArgs([]interface{}{}, pyKwDict())))
		}
		return ""
	}()
	if pyTruthy((!pyIn(v_suffix, v_extensions))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", (pyStr(v_what)+" に使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{v_extensions}, pyKwDict()))}, pyKwDict()))), " ファイルです。"), v_line}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_string_list_literal(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_key := pyPos(args, 1, "key", pyMissing)
	_ = v_key
	v_expr := pyPos(args, 2, "expr", pyMissing)
	_ = v_expr
	v_line := pyPos(args, 3, "line", pyMissing)
	_ = v_line
	var v_enum_values interface{}
	_ = v_enum_values
	var v_item interface{}
	_ = v_item
	var v_limits interface{}
	_ = v_limits
	var v_max_count interface{}
	_ = v_max_count
	var v_max_length interface{}
	_ = v_max_length
	if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "ListLiteral")}, pyKwDict())))) {
		return nil
	}
	v_limits = pyDictOf("tags", pyTupleOf(int64(5), int64(100)), "keywords", pyTupleOf(int64(1000), int64(60)), "regex_patterns", pyTupleOf(int64(10), int64(260)), "allow_list", pyTupleOf(int64(1000), int64(60)), "presets", pyTupleOf(int64(3), int64(30)), "actions", pyTupleOf(int64(5), int64(40)))
	if pyTruthy((pyIn(v_key, v_limits))) {
		tmp1 := pyIndex(v_limits, v_key)
		tmp2 := pyUnpack(tmp1, 2)
		v_max_count = tmp2[0]
		v_max_length = tmp2[1]
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "items")}, pyKwDict())), v_max_count) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " は" + pyStr(v_max_count) + "件までにしてください。"), v_line}, pyKwDict())))
		}
		for _, tmp3 := range pyIter(pyGetAttr(v_expr, "items")) {
			v_item = tmp3
			if pyTruthy(func() interface{} {
				tmp4 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_item, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
				if !pyTruthy(tmp4) {
					return tmp4
				}
				tmp5 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), &pyType{name: "str"}}, pyKwDict()))
				if !pyTruthy(tmp5) {
					return tmp5
				}
				tmp6 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value")}, pyKwDict())), v_max_length) > 0)
				return tmp6
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " の各項目は" + pyStr(v_max_length) + "文字以内にしてください。"), v_line}, pyKwDict())))
			}
		}
	}
	v_enum_values = pyCall(pyGetAttr(pyDictOf("presets", g_commands_AUTOMOD_PRESETS, "actions", g_commands_AUTOMOD_ACTION_TYPES), "get"), pyMakeArgs([]interface{}{v_key}, pyKwDict()))
	if pyTruthy((!pyIs(v_enum_values, nil))) {
		for _, tmp7 := range pyIter(pyGetAttr(v_expr, "items")) {
			v_item = tmp7
			if pyTruthy(func() interface{} {
				tmp8 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_item, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
				if !pyTruthy(tmp8) {
					return tmp8
				}
				tmp9 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), &pyType{name: "str"}}, pyKwDict()))
				if !pyTruthy(tmp9) {
					return tmp9
				}
				tmp10 := (!pyIn(pyGetAttr(v_item, "value"), v_enum_values))
				return tmp10
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", (pyStr(v_key)+" は "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{v_enum_values}, pyKwDict()))}, pyKwDict()))), " のどれかにしてください。"), v_line}, pyKwDict())))
			}
		}
	}
	return nil
}

func fn_checker_Checker__check_audio_path(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_text := pyPos(args, 1, "text", pyMissing)
	_ = v_text
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	var v_suffix interface{}
	_ = v_suffix
	if pyTruthy(func() interface{} {
		tmp1 := (pyIn("://", v_text))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyCall(pyGetAttr(v_text, "startswith"), pyMakeArgs([]interface{}{pyTupleOf("http:", "https:")}, pyKwDict()))
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"play ではURLを再生できません。Botフォルダへ置いた音声ファイルの相対パスを指定してください。", v_line}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp3 := pyCall(pyGetAttr(v_text, "startswith"), pyMakeArgs([]interface{}{pyTupleOf("/", "~")}, pyKwDict()))
		if pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := (pyIn("..", pyCall(pyGetAttr(v_text, "split"), pyMakeArgs([]interface{}{"/"}, pyKwDict()))))
		return tmp4
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"play のパスはBotフォルダ内の相対パスにしてください（例: audio/chime.mp3）。", v_line}, pyKwDict())))
	}
	v_suffix = func() interface{} {
		if pyTruthy((pyIn(".", v_text))) {
			return pyBinOp("+", ".", pyCall(pyGetAttr(pyIndex(pyCall(pyGetAttr(v_text, "rsplit"), pyMakeArgs([]interface{}{".", int64(1)}, pyKwDict())), pyUnaryOp("-", int64(1))), "lower"), pyMakeArgs([]interface{}{}, pyKwDict())))
		}
		return ""
	}()
	if pyTruthy((!pyIn(v_suffix, g_checker_AUDIO_EXTENSIONS))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"play できるのは mp3、wav、ogg、opus、m4a、flac、webm ファイルです。", v_line}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__require_declared(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_permission := pyPos(args, 1, "permission", pyMissing)
	_ = v_permission
	v_permissions := pyPos(args, 2, "permissions", pyMissing)
	_ = v_permissions
	v_line := pyPos(args, 3, "line", pyMissing)
	_ = v_line
	v_what := pyPos(args, 4, "what", pyMissing)
	_ = v_what
	if pyTruthy(func() interface{} {
		tmp1 := (!pyIn(v_permission, v_permissions))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (!pyIn("administrator", v_permissions))
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " には permission " + pyStr(v_permission) + "（" + pyStr(pyIndex(g_checker_PERMISSIONS, v_permission)) + "）か bot_permission " + pyStr(v_permission) + " の宣言が必要です。"), v_line}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_media_send(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_attachments := pyPos(args, 1, "attachments", pyMissing)
	_ = v_attachments
	v_stickers := pyPos(args, 2, "stickers", pyMissing)
	_ = v_stickers
	v_media_urls := pyPos(args, 3, "media_urls", pyMissing)
	_ = v_media_urls
	v_scope := pyPos(args, 4, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 5, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 6, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 7, "guild_only", pyMissing)
	_ = v_guild_only
	v_line := pyPos(args, 8, "line", pyMissing)
	_ = v_line
	v_allow_sticker := pyKw(args, "allow_sticker", true)
	_ = v_allow_sticker
	var v_exc interface{}
	_ = v_exc
	var v_expr interface{}
	_ = v_expr
	var v_kind interface{}
	_ = v_kind
	var v_value_type interface{}
	_ = v_value_type
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_attachments}, pyKwDict())), int64(10)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"attach は10件までです。", v_line}, pyKwDict())))
	}
	if pyTruthy(v_attachments) {
		_ = pyCall(pyGetAttr(v_self, "_require_declared"), pyMakeArgs([]interface{}{"attach_files", v_permissions, v_line, "attach"}, pyKwDict()))
	}
	for _, tmp1 := range pyIter(v_attachments) {
		v_expr = tmp1
		v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy((!pyIn(v_value_type, pySetOf("string", "file", "attachment", "list", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"attach の後ろにはファイルのパス、file、attachment が必要です（例: attach \"assets/cat.png\"）。", v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp2 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp2) {
				return tmp2
			}
			tmp3 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value"), &pyType{name: "str"}}, pyKwDict()))
			return tmp3
		}()) {
			tmp4, tmp5 := pyTry(
				func() (string, interface{}) {
					_ = pyCall(&pyFunc{name: "validate_relative_path", fn: pyValidateRelativePath}, pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value"), "attach", pySendExtensions}, pyKwDict()))
					return "", nil
				},
				[]pyHandler{{types: []string{"Exception"}, fn: func(exc interface{}) (string, interface{}) {
					v__exc := exc
					_ = v__exc
					var v_exc interface{}
					_ = v_exc
					v_exc = v__exc
					return "", pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{v_exc}, pyKwDict())), v_line}, pyKwDict())))
				}}},
				nil)
			if tmp4 == "return" {
				return tmp5
			}
			if tmp4 == "break" {
				break
			}
			if tmp4 == "continue" {
				continue
			}
			_ = tmp5
		}
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_stickers}, pyKwDict())), int64(3)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sticker は3件までです。", v_line}, pyKwDict())))
	}
	if pyTruthy(v_stickers) {
		if pyTruthy(pyUnaryOp("not", v_allow_sticker)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"この送信では sticker を使えません。reply / send で送ってください。", v_line}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_require_declared"), pyMakeArgs([]interface{}{"use_external_stickers", v_permissions, v_line, "sticker"}, pyKwDict()))
	}
	for _, tmp6 := range pyIter(v_stickers) {
		v_expr = tmp6
		v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy((!pyIn(v_value_type, pySetOf("sticker", "string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sticker の後ろにはステッカーか名前・IDが必要です。", v_line}, pyKwDict())))
		}
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_media_urls}, pyKwDict())), int64(5)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"video / gif は合わせて5件までです。", v_line}, pyKwDict())))
	}
	if pyTruthy(v_media_urls) {
		_ = pyCall(pyGetAttr(v_self, "_require_declared"), pyMakeArgs([]interface{}{"embed_links", v_permissions, v_line, "video / gif"}, pyKwDict()))
	}
	for _, tmp7 := range pyIter(v_media_urls) {
		tmp8 := pyUnpack(tmp7, 2)
		v_kind = tmp8[0]
		v_expr = tmp8[1]
		v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy((!pyIn(v_value_type, pySetOf("string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_kind) + " の後ろにはURLの文字列が必要です。"), v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp9 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp9) {
				return tmp9
			}
			tmp10 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value"), &pyType{name: "str"}}, pyKwDict()))
			return tmp10
		}()) {
			_ = pyCall(pyGetAttr(v_self, "_check_media_url"), pyMakeArgs([]interface{}{v_kind, pyGetAttr(v_expr, "value"), v_line}, pyKwDict()))
		}
	}
	return nil
}

func fn_checker_Checker__check_media_url(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_kind := pyPos(args, 1, "kind", pyMissing)
	_ = v_kind
	v_url := pyPos(args, 2, "url", pyMissing)
	_ = v_url
	v_line := pyPos(args, 3, "line", pyMissing)
	_ = v_line
	var v_path interface{}
	_ = v_path
	if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_url, "startswith"), pyMakeArgs([]interface{}{"https://"}, pyKwDict())))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_kind) + " のURLは https:// で始めてください。"), v_line}, pyKwDict())))
	}
	v_path = pyCall(pyGetAttr(pyIndex(pyCall(pyGetAttr(pyIndex(pyCall(pyGetAttr(v_url, "split"), pyMakeArgs([]interface{}{"?", int64(1)}, pyKwDict())), int64(0)), "split"), pyMakeArgs([]interface{}{"#", int64(1)}, pyKwDict())), int64(0)), "lower"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy(func() interface{} {
		tmp1 := (pyEq(v_kind, "video"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyUnaryOp("not", pyCall(pyGetAttr(v_path, "endswith"), pyMakeArgs([]interface{}{pyTupleOf(".mp4", ".webm", ".mov", ".m4v")}, pyKwDict())))
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"video のURLは mp4、webm、mov、m4v のどれかで終わるものにしてください。", v_line}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp3 := (pyEq(v_kind, "gif"))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := pyUnaryOp("not", func() interface{} {
			tmp5 := pyCall(pyGetAttr(v_path, "endswith"), pyMakeArgs([]interface{}{".gif"}, pyKwDict()))
			if pyTruthy(tmp5) {
				return tmp5
			}
			tmp6 := (pyIn("tenor.com", v_url))
			if pyTruthy(tmp6) {
				return tmp6
			}
			tmp7 := (pyIn("giphy.com", v_url))
			return tmp7
		}())
		return tmp4
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"gif のURLは .gif で終わるか、Tenor / GIPHY のURLにしてください。", v_line}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_send_options(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_options := pyPos(args, 1, "options", pyMissing)
	_ = v_options
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	v_line := pyPos(args, 6, "line", pyMissing)
	_ = v_line
	v_allow_reference := pyKw(args, "allow_reference", pyMissing)
	_ = v_allow_reference
	v_allow_sticker := pyKw(args, "allow_sticker", true)
	_ = v_allow_sticker
	v_allow_silent := pyKw(args, "allow_silent", true)
	_ = v_allow_silent
	var v_expr interface{}
	_ = v_expr
	var v_kind interface{}
	_ = v_kind
	var v_reference interface{}
	_ = v_reference
	var v_reference_type interface{}
	_ = v_reference_type
	var v_target_type interface{}
	_ = v_target_type
	if pyTruthy((pyIn("silent", v_options))) {
		if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(v_options, "silent"), &pyType{name: "bool"}}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"silent は引数を取らない修飾です。そのまま silent と書いてください。", v_line}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp1 := pyIndex(v_options, "silent")
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := pyUnaryOp("not", v_allow_silent)
			return tmp2
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"silent は新規送信でだけ使えます。edit_message と update の編集では通知を抑えられません。", v_line}, pyKwDict())))
		}
	}
	for _, tmp3 := range pyIter(pyCall(pyGetAttr(v_options, "get"), pyMakeArgs([]interface{}{"allow_mentions", pyListOf()}, pyKwDict()))) {
		v_kind = tmp3
		if pyTruthy((!pyIn(v_kind, g_checker_MENTION_KINDS))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らないメンション種別 "+pyStr(v_kind)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_kind, g_checker_MENTION_KINDS}, pyKwDict()))), "使えるのは users、roles、everyone、replied_user です。"), v_line}, pyKwDict())))
		}
	}
	for _, tmp4 := range pyIter(pyCall(pyGetAttr(v_options, "get"), pyMakeArgs([]interface{}{"allow_targets", pyListOf()}, pyKwDict()))) {
		v_expr = tmp4
		v_target_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy((!pyIn(v_target_type, pySetOf("member", "user", "role", "mentionable", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"allow_mention の後ろにはメンバー・ユーザー・ロール・mentionable が必要です。", v_line}, pyKwDict())))
		}
	}
	v_reference = pyCall(pyGetAttr(v_options, "get"), pyMakeArgs([]interface{}{"reference"}, pyKwDict()))
	if pyTruthy((!pyIs(v_reference, nil))) {
		if pyTruthy(pyUnaryOp("not", v_allow_reference)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reply_to は send と、メッセージへの reply でだけ使えます。コマンドや部品の返信には使えません。", v_line}, pyKwDict())))
		}
		v_reference_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_reference, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy((!pyIn(v_reference_type, pySetOf("message", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reply_to の後ろにはメッセージが必要です。", v_line}, pyKwDict())))
		}
	}
	_ = pyCall(pyGetAttr(v_self, "_check_media_send"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "list"}, pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_options, "get"), pyMakeArgs([]interface{}{"attachments", pyListOf()}, pyKwDict()))}, pyKwDict())), pyCall(&pyType{name: "list"}, pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_options, "get"), pyMakeArgs([]interface{}{"stickers", pyListOf()}, pyKwDict()))}, pyKwDict())), pyCall(&pyType{name: "list"}, pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_options, "get"), pyMakeArgs([]interface{}{"media_urls", pyListOf()}, pyKwDict()))}, pyKwDict())), v_scope, v_context, v_permissions, v_guild_only, v_line}, pyKwDict("allow_sticker", v_allow_sticker)))
	return nil
}

func fn_checker_Checker__check_purge(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_channel_expr := pyPos(args, 1, "channel_expr", pyMissing)
	_ = v_channel_expr
	v_options := pyPos(args, 2, "options", pyMissing)
	_ = v_options
	v_scope := pyPos(args, 3, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 4, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 5, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 6, "guild_only", pyMissing)
	_ = v_guild_only
	v_line := pyPos(args, 7, "line", pyMissing)
	_ = v_line
	var v_channel_type interface{}
	_ = v_channel_type
	var v_expr interface{}
	_ = v_expr
	var v_key interface{}
	_ = v_key
	var v_value interface{}
	_ = v_value
	var v_value_type interface{}
	_ = v_value_type
	_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{"purge_messages", v_permissions, v_guild_only, v_context, v_line}, pyKwDict()))
	v_channel_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_channel_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	if pyTruthy((!pyIn(v_channel_type, pySetOf("channel", "unknown")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の最初にはチャンネルが必要です。", v_line}, pyKwDict())))
	}
	if pyTruthy((!pyIn("limit", v_options))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages には上限が必須です（例: purge_messages channel limit 50）。", v_line}, pyKwDict())))
	}
	for _, tmp1 := range pyIter(pyCall(pyGetAttr(v_options, "items"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
		tmp2 := pyUnpack(tmp1, 2)
		v_key = tmp2[0]
		v_expr = tmp2[1]
		if pyTruthy((!pyIn(v_key, pySetOf("limit", "from", "contains", "reason", "before", "after")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("purge_messages に " + pyStr(v_key) + " は書けません。"), v_line}, pyKwDict())))
		}
		v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy((pyEq(v_key, "limit"))) {
			if pyTruthy((!pyIn(v_value_type, pySetOf("number", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の limit は整数にしてください。", v_line}, pyKwDict())))
			}
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
				v_value = pyGetAttr(v_expr, "value")
				if pyTruthy(func() interface{} {
					tmp3 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict())))
					if pyTruthy(tmp3) {
						return tmp3
					}
					tmp4 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict()))
					if pyTruthy(tmp4) {
						return tmp4
					}
					tmp5 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
					if pyTruthy(tmp5) {
						return tmp5
					}
					tmp6 := pyUnaryOp("not", (pyCompare(int64(1), v_value) <= 0 && pyCompare(v_value, int64(100)) <= 0))
					return tmp6
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の limit は1〜100の整数にしてください。", v_line}, pyKwDict())))
				}
			}
		} else {
			if pyTruthy((pyEq(v_key, "from"))) {
				if pyTruthy((!pyIn(v_value_type, pySetOf("member", "user", "unknown")))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の from にはメンバーが必要です。", v_line}, pyKwDict())))
				}
			} else {
				if pyTruthy((pyIn(v_key, pySetOf("contains", "reason")))) {
					if pyTruthy((!pyIn(v_value_type, pySetOf("string", "unknown")))) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("purge_messages の " + pyStr(v_key) + " は文字列にしてください。"), v_line}, pyKwDict())))
					}
					if pyTruthy(func() interface{} {
						tmp7 := (pyEq(v_key, "contains"))
						if !pyTruthy(tmp7) {
							return tmp7
						}
						tmp8 := func() interface{} {
							tmp9 := (!pyIs(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), nil))
							if !pyTruthy(tmp9) {
								return tmp9
							}
							tmp10 := (!pyIn("message_content", pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "intents")))
							return tmp10
						}()
						return tmp8
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の contains には bot 宣言の intents に message_content が必要です。", v_line}, pyKwDict())))
					}
				} else {
					if pyTruthy((pyIn(v_key, pySetOf("before", "after")))) {
						if pyTruthy((!pyIn(v_value_type, pySetOf("message", "unknown")))) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("purge_messages の " + pyStr(v_key) + " にはメッセージが必要です。"), v_line}, pyKwDict())))
						}
					}
				}
			}
		}
	}
	return nil
}

func fn_checker_Checker__check_payload(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_payload := pyPos(args, 1, "payload", pyMissing)
	_ = v_payload
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{}, pyKwDict())))
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", false)
	_ = v_guild_only
	v_ephemeral := pyKw(args, "ephemeral", false)
	_ = v_ephemeral
	v_allow_poll := pyKw(args, "allow_poll", true)
	_ = v_allow_poll
	v_allow_reference := pyKw(args, "allow_reference", true)
	_ = v_allow_reference
	v_allow_sticker := pyKw(args, "allow_sticker", true)
	_ = v_allow_sticker
	v_allow_clear := pyKw(args, "allow_clear", false)
	_ = v_allow_clear
	v_allow_silent := pyKw(args, "allow_silent", true)
	_ = v_allow_silent
	var v_button interface{}
	_ = v_button
	var v_embed interface{}
	_ = v_embed
	var v_page interface{}
	_ = v_page
	var v_rows interface{}
	_ = v_rows
	var v_seen_components interface{}
	_ = v_seen_components
	var v_select interface{}
	_ = v_select
	if pyTruthy((!pyIs(pyGetAttr(v_payload, "content"), nil))) {
		_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "content"), v_scope, v_context, "content", v_permissions, v_guild_only}, pyKwDict()))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "embeds")}, pyKwDict())), int64(10)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"embed は10件までです。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	for _, tmp1 := range pyIter(pyGetAttr(v_payload, "embeds")) {
		v_embed = tmp1
		_ = pyCall(pyGetAttr(v_self, "_check_embed"), pyMakeArgs([]interface{}{v_embed, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "buttons")}, pyKwDict())), int64(25)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"button は25件までです。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "selects")}, pyKwDict())), int64(5)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"select は5件までです。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp2 := pyGetAttr(v_payload, "pages")
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := func() interface{} {
			tmp4 := (!pyIs(pyGetAttr(v_payload, "content"), nil))
			if pyTruthy(tmp4) {
				return tmp4
			}
			tmp5 := pyGetAttr(v_payload, "embeds")
			return tmp5
		}()
		return tmp3
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"pages と content / embed は同じ返信に書けません。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp6 := pyGetAttr(v_payload, "pages")
		if !pyTruthy(tmp6) {
			return tmp6
		}
		tmp7 := func() interface{} {
			tmp8 := pyGetAttr(v_payload, "buttons")
			if pyTruthy(tmp8) {
				return tmp8
			}
			tmp9 := pyGetAttr(v_payload, "selects")
			return tmp9
		}()
		return tmp7
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"pages と buttons / select は同じ返信に書けません。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	if pyTruthy((!pyIs(pyGetAttr(v_payload, "layout"), nil))) {
		if pyTruthy(func() interface{} {
			tmp10 := (!pyIs(pyGetAttr(v_payload, "content"), nil))
			if pyTruthy(tmp10) {
				return tmp10
			}
			tmp11 := pyGetAttr(v_payload, "embeds")
			if pyTruthy(tmp11) {
				return tmp11
			}
			tmp12 := pyGetAttr(v_payload, "pages")
			if pyTruthy(tmp12) {
				return tmp12
			}
			tmp13 := pyGetAttr(v_payload, "buttons")
			if pyTruthy(tmp13) {
				return tmp13
			}
			tmp14 := pyGetAttr(v_payload, "selects")
			if pyTruthy(tmp14) {
				return tmp14
			}
			tmp15 := (!pyIs(pyGetAttr(v_payload, "poll"), nil))
			return tmp15
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"layout と content / embed / pages / buttons / select / poll は同じ返信に書けません。ボタンと選択メニューは layout の action_row の中へ書いてください。", pyGetAttr(v_payload, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_check_layout"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "layout"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	}
	if pyTruthy(func() interface{} {
		tmp16 := pyGetAttr(v_payload, "pages")
		if !pyTruthy(tmp16) {
			return tmp16
		}
		tmp17 := func() interface{} {
			tmp18 := pyGetAttr(v_payload, "attachments")
			if pyTruthy(tmp18) {
				return tmp18
			}
			tmp19 := pyGetAttr(v_payload, "stickers")
			if pyTruthy(tmp19) {
				return tmp19
			}
			tmp20 := pyGetAttr(v_payload, "media_urls")
			return tmp20
		}()
		return tmp17
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"pages と attach / sticker / video / gif は同じ返信に書けません。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp21 := (!pyIs(pyGetAttr(v_payload, "layout"), nil))
		if !pyTruthy(tmp21) {
			return tmp21
		}
		tmp22 := func() interface{} {
			tmp23 := pyGetAttr(v_payload, "stickers")
			if pyTruthy(tmp23) {
				return tmp23
			}
			tmp24 := pyGetAttr(v_payload, "media_urls")
			return tmp24
		}()
		return tmp22
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"layout と sticker / video / gif は同じ返信に書けません。attach は書けます。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp25 := (!pyIs(pyGetAttr(v_payload, "poll"), nil))
		if !pyTruthy(tmp25) {
			return tmp25
		}
		tmp26 := func() interface{} {
			tmp27 := pyGetAttr(v_payload, "attachments")
			if pyTruthy(tmp27) {
				return tmp27
			}
			tmp28 := pyGetAttr(v_payload, "stickers")
			if pyTruthy(tmp28) {
				return tmp28
			}
			tmp29 := pyGetAttr(v_payload, "media_urls")
			return tmp29
		}()
		return tmp26
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll と attach / sticker / video / gif は同じ返信に書けません。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp30 := pyGetAttr(v_payload, "clear_attachments")
		if !pyTruthy(tmp30) {
			return tmp30
		}
		tmp31 := pyUnaryOp("not", v_allow_clear)
		return tmp31
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"clear_attachments は edit_message と update でだけ書けます。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp32 := pyGetAttr(v_payload, "clear_attachments")
		if !pyTruthy(tmp32) {
			return tmp32
		}
		tmp33 := pyGetAttr(v_payload, "attachments")
		return tmp33
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"clear_attachments と attach は同時に書けません。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "_check_media_send"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "attachments"), pyGetAttr(v_payload, "stickers"), pyGetAttr(v_payload, "media_urls"), v_scope, v_context, v_permissions, v_guild_only, pyGetAttr(v_payload, "line")}, pyKwDict("allow_sticker", v_allow_sticker)))
	if pyTruthy((!pyIs(pyGetAttr(v_payload, "poll"), nil))) {
		if pyTruthy(pyUnaryOp("not", v_allow_poll)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll は reply / followup / send / send_dm でだけ使えます。", pyGetAttr(v_payload, "line")}, pyKwDict())))
		}
		if pyTruthy(v_ephemeral) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll は ephemeral 返信には使えません。", pyGetAttr(v_payload, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp34 := pyGetAttr(v_payload, "embeds")
			if pyTruthy(tmp34) {
				return tmp34
			}
			tmp35 := pyGetAttr(v_payload, "pages")
			if pyTruthy(tmp35) {
				return tmp35
			}
			tmp36 := pyGetAttr(v_payload, "buttons")
			if pyTruthy(tmp36) {
				return tmp36
			}
			tmp37 := pyGetAttr(v_payload, "selects")
			return tmp37
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll と embed / pages / buttons / select は同じ返信に書けません。", pyGetAttr(v_payload, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_check_poll"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "poll"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "_check_send_options"), pyMakeArgs([]interface{}{pyDictOf("allow_mentions", pyGetAttr(v_payload, "allow_mentions"), "allow_targets", pyGetAttr(v_payload, "allow_targets"), "reference", pyGetAttr(v_payload, "reference"), "silent", pyCall(&pyType{name: "bool"}, pyMakeArgs([]interface{}{pyGetAttr(v_payload, "silent")}, pyKwDict()))), v_scope, v_context, v_permissions, v_guild_only, pyGetAttr(v_payload, "line")}, pyKwDict("allow_reference", v_allow_reference, "allow_silent", v_allow_silent)))
	if pyTruthy(func() interface{} {
		tmp38 := (!pyIs(pyGetAttr(v_payload, "timeout"), nil))
		if !pyTruthy(tmp38) {
			return tmp38
		}
		tmp39 := pyUnaryOp("not", (pyCompare(int64(1), pyGetAttr(v_payload, "timeout")) <= 0 && pyCompare(pyGetAttr(v_payload, "timeout"), int64(86400)) <= 0))
		return tmp39
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"timeout は1〜86400秒にしてください。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	v_seen_components = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp40 := range pyIter(pyGetAttr(v_payload, "buttons")) {
		v_button = tmp40
		_ = pyCall(pyGetAttr(v_self, "_check_button"), pyMakeArgs([]interface{}{v_button, v_scope, v_context, v_permissions, v_guild_only, v_seen_components}, pyKwDict()))
	}
	for _, tmp41 := range pyIter(pyGetAttr(v_payload, "selects")) {
		v_select = tmp41
		_ = pyCall(pyGetAttr(v_self, "_check_select"), pyMakeArgs([]interface{}{v_select, v_scope, v_context, v_permissions, v_guild_only, v_seen_components}, pyKwDict()))
	}
	if pyTruthy((pyCompare(pyBinOp("+", pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "buttons")}, pyKwDict())), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "selects")}, pyKwDict()))), int64(25)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"button と select は合わせて25件までです。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	v_rows = pyBinOp("+", pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "selects")}, pyKwDict())), func() interface{} {
		if pyTruthy(pyGetAttr(v_payload, "buttons")) {
			return pyBinOp("//", pyBinOp("+", pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "buttons")}, pyKwDict())), int64(4)), int64(5))
		}
		return int64(0)
	}())
	if pyTruthy((pyCompare(v_rows, int64(5)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"button と select は合わせて5行までです（selectは1行、buttonは5件で1行）。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	if pyTruthy(pyGetAttr(v_payload, "pages")) {
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_payload, "pages")}, pyKwDict())), int64(25)) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"page は25件までです。", pyGetAttr(v_payload, "line")}, pyKwDict())))
		}
		for _, tmp42 := range pyIter(pyGetAttr(v_payload, "pages")) {
			v_page = tmp42
			if pyTruthy(func() interface{} {
				tmp43 := (pyIs(pyGetAttr(v_page, "content"), nil))
				if !pyTruthy(tmp43) {
					return tmp43
				}
				tmp44 := pyUnaryOp("not", pyGetAttr(v_page, "embeds"))
				return tmp44
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"page には content か embed が必要です。", pyGetAttr(v_page, "line")}, pyKwDict())))
			}
			if pyTruthy((!pyIs(pyGetAttr(v_page, "content"), nil))) {
				_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_page, "content"), v_scope, v_context, "content", v_permissions, v_guild_only}, pyKwDict()))
			}
			if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_page, "embeds")}, pyKwDict())), int64(10)) > 0)) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"embed は10件までです。", pyGetAttr(v_page, "line")}, pyKwDict())))
			}
			for _, tmp45 := range pyIter(pyGetAttr(v_page, "embeds")) {
				v_embed = tmp45
				_ = pyCall(pyGetAttr(v_self, "_check_embed"), pyMakeArgs([]interface{}{v_embed, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
			}
		}
	}
	if pyTruthy(func() interface{} {
		tmp46 := (pyIs(pyGetAttr(v_payload, "content"), nil))
		if !pyTruthy(tmp46) {
			return tmp46
		}
		tmp47 := pyUnaryOp("not", pyGetAttr(v_payload, "embeds"))
		if !pyTruthy(tmp47) {
			return tmp47
		}
		tmp48 := pyUnaryOp("not", pyGetAttr(v_payload, "pages"))
		if !pyTruthy(tmp48) {
			return tmp48
		}
		tmp49 := pyUnaryOp("not", pyGetAttr(v_payload, "buttons"))
		if !pyTruthy(tmp49) {
			return tmp49
		}
		tmp50 := pyUnaryOp("not", pyGetAttr(v_payload, "selects"))
		if !pyTruthy(tmp50) {
			return tmp50
		}
		tmp51 := (pyIs(pyGetAttr(v_payload, "layout"), nil))
		if !pyTruthy(tmp51) {
			return tmp51
		}
		tmp52 := (pyIs(pyGetAttr(v_payload, "poll"), nil))
		if !pyTruthy(tmp52) {
			return tmp52
		}
		tmp53 := pyUnaryOp("not", pyGetAttr(v_payload, "attachments"))
		if !pyTruthy(tmp53) {
			return tmp53
		}
		tmp54 := pyUnaryOp("not", pyGetAttr(v_payload, "stickers"))
		if !pyTruthy(tmp54) {
			return tmp54
		}
		tmp55 := pyUnaryOp("not", pyGetAttr(v_payload, "media_urls"))
		if !pyTruthy(tmp55) {
			return tmp55
		}
		tmp56 := pyUnaryOp("not", pyGetAttr(v_payload, "clear_attachments"))
		return tmp56
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"返信ブロックが空です。", pyGetAttr(v_payload, "line")}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_button(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_button := pyPos(args, 1, "button", pyMissing)
	_ = v_button
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	v_seen := pyPos(args, 6, "seen", pyMissing)
	_ = v_seen
	if pyTruthy((pyIn(pyGetAttr(v_button, "id"), v_seen))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("ボタン " + pyStr(pyGetAttr(v_button, "id")) + " が重なっています。"), pyGetAttr(v_button, "line")}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_button, "id")}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_button, "label"), v_scope, v_context, "button のラベル", v_permissions, v_guild_only}, pyKwDict()))
	if pyTruthy((!pyIn(pyGetAttr(v_button, "style"), pySetOf("primary", "secondary", "success", "danger", "link")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"button の style は primary、secondary、success、danger、link のどれかです。", pyGetAttr(v_button, "line")}, pyKwDict())))
	}
	if pyTruthy((pyEq(pyGetAttr(v_button, "style"), "link"))) {
		if pyTruthy((pyIs(pyGetAttr(v_button, "url"), nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"link ボタンには url が必要です。", pyGetAttr(v_button, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_button, "url"), v_scope, v_context, "url", v_permissions, v_guild_only}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_url"), pyMakeArgs([]interface{}{pyGetAttr(v_button, "url"), pyGetAttr(v_button, "line"), "link ボタンの url"}, pyKwDict()))
		if pyTruthy(pyGetAttr(v_button, "persistent")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"link ボタンに persistent は書けません。", pyGetAttr(v_button, "line")}, pyKwDict())))
		}
	} else {
		if pyTruthy((!pyIs(pyGetAttr(v_button, "url"), nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"url は link ボタンだけに書けます。", pyGetAttr(v_button, "line")}, pyKwDict())))
		}
	}
	if pyTruthy((!pyIs(pyGetAttr(v_button, "emoji"), nil))) {
		_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_button, "emoji"), v_scope, v_context, "emoji", v_permissions, v_guild_only}, pyKwDict()))
	}
	if pyTruthy(pyGetAttr(v_button, "persistent")) {
		_ = pyCall(pyGetAttr(v_self, "_require_literal"), pyMakeArgs([]interface{}{pyGetAttr(v_button, "label"), pyGetAttr(v_button, "line"), "persistent ボタンのラベル"}, pyKwDict()))
		if pyTruthy((!pyIs(pyGetAttr(v_button, "emoji"), nil))) {
			_ = pyCall(pyGetAttr(v_self, "_require_literal"), pyMakeArgs([]interface{}{pyGetAttr(v_button, "emoji"), pyGetAttr(v_button, "line"), "persistent ボタンの emoji"}, pyKwDict()))
		}
	}
	_ = pyCall(pyGetAttr(pyIndex(pyGetAttr(v_self, "component_ids"), "button"), "append"), pyMakeArgs([]interface{}{pyTupleOf(pyGetAttr(v_button, "id"), pyGetAttr(v_button, "line"), (!pyEq(pyGetAttr(v_button, "style"), "link")))}, pyKwDict()))
	return nil
}

func fn_checker_Checker__check_select(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_select := pyPos(args, 1, "select", pyMissing)
	_ = v_select
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	v_seen := pyPos(args, 6, "seen", pyMissing)
	_ = v_seen
	var v_channel_type interface{}
	_ = v_channel_type
	var v_default_type interface{}
	_ = v_default_type
	var v_defaults interface{}
	_ = v_defaults
	var v_expected interface{}
	_ = v_expected
	if pyTruthy((pyIn(pyGetAttr(v_select, "id"), v_seen))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("選択メニュー " + pyStr(pyGetAttr(v_select, "id")) + " が重なっています。"), pyGetAttr(v_select, "line")}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{pyGetAttr(v_select, "id")}, pyKwDict()))
	if pyTruthy((!pyIn(pyGetAttr(v_select, "kind"), g_checker_SELECT_KINDS))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"select の種類は user、role、channel、mentionable のどれかです（文字列選択は種類を書きません）。", pyGetAttr(v_select, "line")}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_select, "placeholder"), v_scope, v_context, "placeholder", v_permissions, v_guild_only}, pyKwDict()))
	if pyTruthy(func() interface{} {
		tmp1 := pyUnaryOp("not", (pyCompare(int64(0), pyGetAttr(v_select, "min_values")) <= 0 && pyCompare(pyGetAttr(v_select, "min_values"), int64(25)) <= 0))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyUnaryOp("not", (pyCompare(int64(1), pyGetAttr(v_select, "max_values")) <= 0 && pyCompare(pyGetAttr(v_select, "max_values"), int64(25)) <= 0))
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_values と max_values の範囲が正しくありません。", pyGetAttr(v_select, "line")}, pyKwDict())))
	}
	if pyTruthy((pyCompare(pyGetAttr(v_select, "min_values"), pyGetAttr(v_select, "max_values")) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"min_values が max_values より大きくなっています。", pyGetAttr(v_select, "line")}, pyKwDict())))
	}
	if pyTruthy((pyEq(pyGetAttr(v_select, "kind"), "string"))) {
		if pyTruthy(pyGetAttr(v_select, "channel_types")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"channel_types は channel 選択だけに書けます。", pyGetAttr(v_select, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_check_select_options"), pyMakeArgs([]interface{}{pyGetAttr(v_select, "options"), pyGetAttr(v_select, "line"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict("persistent", pyGetAttr(v_select, "persistent"))))
		if pyTruthy((pyCompare(pyGetAttr(v_select, "max_values"), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_select, "options")}, pyKwDict()))) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"max_values は option の件数以下にしてください。", pyGetAttr(v_select, "line")}, pyKwDict())))
		}
		v_defaults = func() interface{} {
			out := &pyList{}
			var v_o interface{}
			_ = v_o
			for _, tmp1 := range pyIter(pyGetAttr(v_select, "options")) {
				v_o = tmp1
				if !pyTruthy(pyGetAttr(v_o, "default")) {
					continue
				}
				out.items = append(out.items, v_o)
			}
			return out
		}()
		if pyTruthy(func() interface{} {
			tmp3 := (!pyIs(pyGetAttr(v_select, "default"), nil))
			if !pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := v_defaults
			return tmp4
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"select の default と option の default はどちらかだけ書いてください。", pyGetAttr(v_select, "line")}, pyKwDict())))
		}
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_defaults}, pyKwDict())), pyGetAttr(v_select, "max_values")) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default の option が max_values を超えています。", pyGetAttr(v_select, "line")}, pyKwDict())))
		}
	} else {
		if pyTruthy(pyGetAttr(v_select, "options")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"対象を選ぶ選択メニューに option は書けません。", pyGetAttr(v_select, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(pyGetAttr(v_select, "kind"), "channel"))) {
			for _, tmp5 := range pyIter(pyGetAttr(v_select, "channel_types")) {
				v_channel_type = tmp5
				if pyTruthy((!pyIn(v_channel_type, g_checker_CHANNEL_TYPES))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", ("知らないチャンネルの種類 "+pyStr(v_channel_type)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_channel_type, g_checker_CHANNEL_TYPES}, pyKwDict()))), "使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{g_checker_CHANNEL_TYPES}, pyKwDict()))}, pyKwDict()))), " です。"), pyGetAttr(v_select, "line")}, pyKwDict())))
				}
			}
		} else {
			if pyTruthy(pyGetAttr(v_select, "channel_types")) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"channel_types は channel 選択だけに書けます。", pyGetAttr(v_select, "line")}, pyKwDict())))
			}
		}
	}
	if pyTruthy((!pyIs(pyGetAttr(v_select, "default"), nil))) {
		v_default_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_select, "default"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		v_expected = pyIndex(pyDictOf("string", pySetOf("string", "list"), "user", pySetOf("member", "user", "list"), "role", pySetOf("role", "list"), "channel", pySetOf("channel", "list"), "mentionable", pySetOf("mentionable", "member", "user", "role", "list")), pyGetAttr(v_select, "kind"))
		if pyTruthy((!pyIn(v_default_type, pyBinOp("|", v_expected, pySetOf("unknown"))))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"select の default の型が選択の種類と合っていません。", pyGetAttr(v_select, "line")}, pyKwDict())))
		}
		if pyTruthy(pyGetAttr(v_select, "persistent")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"persistent select に default は書けません（再起動後に復元できないためです）。", pyGetAttr(v_select, "line")}, pyKwDict())))
		}
	}
	if pyTruthy(pyGetAttr(v_select, "persistent")) {
		_ = pyCall(pyGetAttr(v_self, "_require_literal"), pyMakeArgs([]interface{}{pyGetAttr(v_select, "placeholder"), pyGetAttr(v_select, "line"), "persistent select の placeholder"}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(pyIndex(pyGetAttr(v_self, "component_ids"), "select"), "append"), pyMakeArgs([]interface{}{pyTupleOf(pyGetAttr(v_select, "id"), pyGetAttr(v_select, "line"), true)}, pyKwDict()))
	return nil
}

func fn_checker_Checker__check_select_options(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_options := pyPos(args, 1, "options", pyMissing)
	_ = v_options
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	v_scope := pyPos(args, 3, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 4, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 5, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 6, "guild_only", pyMissing)
	_ = v_guild_only
	v_persistent := pyKw(args, "persistent", pyMissing)
	_ = v_persistent
	var v_expr interface{}
	_ = v_expr
	var v_option interface{}
	_ = v_option
	var v_seen_values interface{}
	_ = v_seen_values
	var v_value interface{}
	_ = v_value
	var v_what interface{}
	_ = v_what
	if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_options}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_options}, pyKwDict())), int64(25)) <= 0))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"select の option は1〜25件にしてください。", v_line}, pyKwDict())))
	}
	v_seen_values = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	for _, tmp1 := range pyIter(v_options) {
		v_option = tmp1
		if pyTruthy(v_scope) {
			_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_option, "value"), v_scope, v_context, "option の値", v_permissions, v_guild_only}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_option, "label"), v_scope, v_context, "option のラベル", v_permissions, v_guild_only}, pyKwDict()))
			if pyTruthy((!pyIs(pyGetAttr(v_option, "description"), nil))) {
				_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_option, "description"), v_scope, v_context, "option の説明", v_permissions, v_guild_only}, pyKwDict()))
			}
			if pyTruthy((!pyIs(pyGetAttr(v_option, "emoji"), nil))) {
				_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_option, "emoji"), v_scope, v_context, "emoji", v_permissions, v_guild_only}, pyKwDict()))
			}
		} else {
			for _, tmp2 := range pyIter(pyTupleOf(pyTupleOf(pyGetAttr(v_option, "value"), "値"), pyTupleOf(pyGetAttr(v_option, "label"), "ラベル"), pyTupleOf(pyGetAttr(v_option, "description"), "説明"), pyTupleOf(pyGetAttr(v_option, "emoji"), "emoji"))) {
				tmp3 := pyUnpack(tmp2, 2)
				v_expr = tmp3[0]
				v_what = tmp3[1]
				if pyTruthy(func() interface{} {
					tmp4 := (!pyIs(v_expr, nil))
					if !pyTruthy(tmp4) {
						return tmp4
					}
					tmp5 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict())))
					return tmp5
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("モーダルの option の" + pyStr(v_what) + "は固定の文字列にしてください。"), pyGetAttr(v_option, "line")}, pyKwDict())))
				}
			}
		}
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_option, "value"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
			v_value = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_option, "value"), "value")}, pyKwDict()))
			if pyTruthy((pyIn(v_value, v_seen_values))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"select の option の値が重なっています。", pyGetAttr(v_option, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen_values, "add"), pyMakeArgs([]interface{}{v_value}, pyKwDict()))
			if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_value}, pyKwDict())), int64(100)) > 0)) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"option の値は100文字以内にしてください。", pyGetAttr(v_option, "line")}, pyKwDict())))
			}
		}
		if pyTruthy(func() interface{} {
			tmp6 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_option, "label"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp6) {
				return tmp6
			}
			tmp7 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_option, "label"), "value")}, pyKwDict()))}, pyKwDict())), int64(100)) > 0)
			return tmp7
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"option のラベルは100文字以内にしてください。", pyGetAttr(v_option, "line")}, pyKwDict())))
		}
		if pyTruthy(v_persistent) {
			for _, tmp8 := range pyIter(pyTupleOf(pyTupleOf(pyGetAttr(v_option, "value"), "値"), pyTupleOf(pyGetAttr(v_option, "label"), "ラベル"), pyTupleOf(pyGetAttr(v_option, "description"), "説明"), pyTupleOf(pyGetAttr(v_option, "emoji"), "emoji"))) {
				tmp9 := pyUnpack(tmp8, 2)
				v_expr = tmp9[0]
				v_what = tmp9[1]
				if pyTruthy((!pyIs(v_expr, nil))) {
					_ = pyCall(pyGetAttr(v_self, "_require_literal"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(v_option, "line"), ("persistent select の option の" + pyStr(v_what))}, pyKwDict()))
				}
			}
		}
	}
	return nil
}

func fn_checker_Checker__check_poll(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_poll := pyPos(args, 1, "poll", pyMissing)
	_ = v_poll
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	var v_duration_type interface{}
	_ = v_duration_type
	var v_emoji interface{}
	_ = v_emoji
	var v_line interface{}
	_ = v_line
	var v_text interface{}
	_ = v_text
	var v_value interface{}
	_ = v_value
	if pyTruthy(func() interface{} {
		tmp1 := (!pyIn("send_polls", v_permissions))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (!pyIn("administrator", v_permissions))
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll には permission send_polls（投票の作成）か bot_permission send_polls の宣言が必要です。", pyGetAttr(v_poll, "line")}, pyKwDict())))
	}
	if pyTruthy((pyIs(pyGetAttr(v_poll, "question"), nil))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll には question が必要です。", pyGetAttr(v_poll, "line")}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_poll, "question"), v_scope, v_context, "poll の question", v_permissions, v_guild_only}, pyKwDict()))
	if pyTruthy(func() interface{} {
		tmp3 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_poll, "question"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_poll, "question"), "value")}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_poll, "question"), "value")}, pyKwDict()))}, pyKwDict())), int64(300)) <= 0))
		return tmp4
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll の question は1〜300文字にしてください。", pyGetAttr(v_poll, "line")}, pyKwDict())))
	}
	if pyTruthy(pyUnaryOp("not", (pyCompare(int64(2), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_poll, "answers")}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_poll, "answers")}, pyKwDict())), int64(10)) <= 0))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll の answer は2〜10件にしてください。", pyGetAttr(v_poll, "line")}, pyKwDict())))
	}
	for _, tmp5 := range pyIter(pyGetAttr(v_poll, "answers")) {
		tmp6 := pyUnpack(tmp5, 3)
		v_text = tmp6[0]
		v_emoji = tmp6[1]
		v_line = tmp6[2]
		_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{v_text, v_scope, v_context, "poll の answer", v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp7 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_text, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp7) {
				return tmp7
			}
			tmp8 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_text, "value")}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_text, "value")}, pyKwDict()))}, pyKwDict())), int64(55)) <= 0))
			return tmp8
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll の answer は1〜55文字にしてください。", v_line}, pyKwDict())))
		}
		if pyTruthy((!pyIs(v_emoji, nil))) {
			_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{v_emoji, v_scope, v_context, "poll の emoji", v_permissions, v_guild_only}, pyKwDict()))
		}
	}
	if pyTruthy((!pyIs(pyGetAttr(v_poll, "duration_hours"), nil))) {
		v_duration_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_poll, "duration_hours"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy((!pyIn(v_duration_type, pySetOf("number", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll の duration は数値にしてください。", pyGetAttr(v_poll, "line")}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_poll, "duration_hours"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
			v_value = pyGetAttr(pyGetAttr(v_poll, "duration_hours"), "value")
			if pyTruthy(func() interface{} {
				tmp9 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
				if pyTruthy(tmp9) {
					return tmp9
				}
				tmp10 := pyUnaryOp("not", (pyCompare(int64(1), v_value) <= 0 && pyCompare(v_value, int64(768)) <= 0))
				return tmp10
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll の期間は1〜768時間（32日）にしてください。", pyGetAttr(v_poll, "line")}, pyKwDict())))
			}
		}
	}
	return nil
}

func fn_checker_Checker__check_layout(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_layout := pyPos(args, 1, "layout", pyMissing)
	_ = v_layout
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	var v_accessory interface{}
	_ = v_accessory
	var v_count interface{}
	_ = v_count
	var v_entry interface{}
	_ = v_entry
	var v_item interface{}
	_ = v_item
	var v_persistent_layout interface{}
	_ = v_persistent_layout
	var v_scan interface{}
	_ = v_scan
	var v_seen_buttons interface{}
	_ = v_seen_buttons
	var v_seen_selects interface{}
	_ = v_seen_selects
	var v_text_total interface{}
	_ = v_text_total
	var v_walk interface{}
	_ = v_walk
	if pyTruthy(pyUnaryOp("not", pyGetAttr(v_layout, "items"))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"layout が空です。", pyGetAttr(v_layout, "line")}, pyKwDict())))
	}
	v_seen_buttons = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	v_seen_selects = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	v_count = int64(0)
	v_text_total = int64(0)
	v_persistent_layout = false
	v_scan = pyCall(&pyType{name: "list"}, pyMakeArgs([]interface{}{pyGetAttr(v_layout, "items")}, pyKwDict()))
	for pyTruthy(v_scan) {
		v_entry = pyCall(pyGetAttr(v_scan, "pop"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_scan, "extend"), pyMakeArgs([]interface{}{pyGetAttr(v_entry, "children")}, pyKwDict()))
		v_accessory = pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_entry, "accessory", nil}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp1 := (!pyIs(v_accessory, nil))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := pyCall(pyBuiltinValue("hasattr"), pyMakeArgs([]interface{}{v_accessory, "persistent"}, pyKwDict()))
			return tmp2
		}()) {
			v_persistent_layout = func() interface{} {
				tmp3 := v_persistent_layout
				if pyTruthy(tmp3) {
					return tmp3
				}
				tmp4 := pyCall(&pyType{name: "bool"}, pyMakeArgs([]interface{}{pyGetAttr(v_accessory, "persistent")}, pyKwDict()))
				return tmp4
			}()
		} else {
			if pyTruthy((!pyIs(v_accessory, nil))) {
				_ = pyCall(pyGetAttr(v_scan, "append"), pyMakeArgs([]interface{}{v_accessory}, pyKwDict()))
			}
		}
		v_persistent_layout = func() interface{} {
			tmp5 := v_persistent_layout
			if pyTruthy(tmp5) {
				return tmp5
			}
			tmp6 := pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
				out := &pyList{}
				var v_b interface{}
				_ = v_b
				for _, tmp1 := range pyIter(pyGetAttr(v_entry, "buttons")) {
					v_b = tmp1
					out.items = append(out.items, pyGetAttr(v_b, "persistent"))
				}
				return out
			}()}, pyKwDict()))
			if pyTruthy(tmp6) {
				return tmp6
			}
			tmp7 := pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
				out := &pyList{}
				var v_sel interface{}
				_ = v_sel
				for _, tmp1 := range pyIter(pyGetAttr(v_entry, "selects")) {
					v_sel = tmp1
					out.items = append(out.items, pyGetAttr(v_sel, "persistent"))
				}
				return out
			}()}, pyKwDict()))
			return tmp7
		}()
	}
	v_walk = &pyFunc{name: "walk", fn: func(args *pyArgs) interface{} {
		v_item := pyPos(args, 0, "item", pyMissing)
		_ = v_item
		v_inside_container := pyPos(args, 1, "inside_container", pyMissing)
		_ = v_inside_container
		var v_button interface{}
		_ = v_button
		var v_child interface{}
		_ = v_child
		var v_color interface{}
		_ = v_color
		var v_description interface{}
		_ = v_description
		var v_select interface{}
		_ = v_select
		v_count = pyAugOp("+=", v_count, int64(1))
		if pyTruthy((pyEq(pyGetAttr(v_item, "kind"), "container"))) {
			if pyTruthy(v_inside_container) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"container の中に container は書けません。", pyGetAttr(v_item, "line")}, pyKwDict())))
			}
			v_color = pyCall(pyGetAttr(pyGetAttr(v_item, "options"), "get"), pyMakeArgs([]interface{}{"color"}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp1 := (!pyIs(v_color, nil))
				if !pyTruthy(tmp1) {
					return tmp1
				}
				tmp2 := v_persistent_layout
				return tmp2
			}()) {
				_ = pyCall(pyGetAttr(v_self, "_require_literal"), pyMakeArgs([]interface{}{v_color, pyGetAttr(v_item, "line"), "persistent layout の color"}, pyKwDict()))
			}
			if pyTruthy((!pyIs(v_color, nil))) {
				_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{v_color, v_scope, v_context, "container の color", v_permissions, v_guild_only}, pyKwDict()))
				if pyTruthy(func() interface{} {
					tmp3 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_color, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
					if !pyTruthy(tmp3) {
						return tmp3
					}
					tmp4 := pyUnaryOp("not", pyCall(pyGetAttr(&pyModule{name: "re"}, "fullmatch"), pyMakeArgs([]interface{}{"#[0-9A-Fa-f]{6}", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_color, "value")}, pyKwDict()))}, pyKwDict())))
					return tmp4
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"color は #RRGGBB の形で書いてください。", pyGetAttr(v_item, "line")}, pyKwDict())))
				}
			}
			if pyTruthy(pyUnaryOp("not", pyGetAttr(v_item, "children"))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"container が空です。", pyGetAttr(v_item, "line")}, pyKwDict())))
			}
			for _, tmp5 := range pyIter(pyGetAttr(v_item, "children")) {
				v_child = tmp5
				_ = pyCall(v_walk, pyMakeArgs([]interface{}{v_child, true}, pyKwDict()))
			}
		} else {
			if pyTruthy((pyEq(pyGetAttr(v_item, "kind"), "text"))) {
				if pyTruthy(v_persistent_layout) {
					_ = pyCall(pyGetAttr(v_self, "_require_literal"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), pyGetAttr(v_item, "line"), "persistent layout の text"}, pyKwDict()))
				}
				_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), v_scope, v_context, "layout の text", v_permissions, v_guild_only}, pyKwDict()))
				if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
					v_text_total = pyAugOp("+=", v_text_total, pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_item, "value"), "value")}, pyKwDict()))}, pyKwDict())))
				}
			} else {
				if pyTruthy((pyEq(pyGetAttr(v_item, "kind"), "separator"))) {
				} else {
					if pyTruthy((pyEq(pyGetAttr(v_item, "kind"), "section"))) {
						if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "children")}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "children")}, pyKwDict())), int64(3)) <= 0))) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"section の text は1〜3件にしてください。", pyGetAttr(v_item, "line")}, pyKwDict())))
						}
						if pyTruthy((pyIs(pyGetAttr(v_item, "accessory"), nil))) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"section には thumbnail か button が必要です。", pyGetAttr(v_item, "line")}, pyKwDict())))
						}
						for _, tmp6 := range pyIter(pyGetAttr(v_item, "children")) {
							v_child = tmp6
							_ = pyCall(v_walk, pyMakeArgs([]interface{}{v_child, v_inside_container}, pyKwDict()))
						}
						v_accessory = pyGetAttr(v_item, "accessory")
						if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_accessory, pyGetAttr(&pyModule{name: "ast_nodes"}, "ButtonDecl")}, pyKwDict()))) {
							v_count = pyAugOp("+=", v_count, int64(1))
							_ = pyCall(pyGetAttr(v_self, "_check_button"), pyMakeArgs([]interface{}{v_accessory, v_scope, v_context, v_permissions, v_guild_only, v_seen_buttons}, pyKwDict()))
						} else {
							_ = pyCall(v_walk, pyMakeArgs([]interface{}{v_accessory, v_inside_container}, pyKwDict()))
						}
					} else {
						if pyTruthy((pyEq(pyGetAttr(v_item, "kind"), "thumbnail"))) {
							if pyTruthy(v_persistent_layout) {
								_ = pyCall(pyGetAttr(v_self, "_require_literal"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), pyGetAttr(v_item, "line"), "persistent layout の thumbnail"}, pyKwDict()))
							}
							_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), v_scope, v_context, "thumbnail", v_permissions, v_guild_only}, pyKwDict()))
							_ = pyCall(pyGetAttr(v_self, "_check_url"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), pyGetAttr(v_item, "line"), "thumbnail"}, pyKwDict()))
							v_description = pyCall(pyGetAttr(pyGetAttr(v_item, "options"), "get"), pyMakeArgs([]interface{}{"description"}, pyKwDict()))
							if pyTruthy((!pyIs(v_description, nil))) {
								_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{v_description, v_scope, v_context, "thumbnail の description", v_permissions, v_guild_only}, pyKwDict()))
							}
						} else {
							if pyTruthy((pyEq(pyGetAttr(v_item, "kind"), "gallery"))) {
								if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "children")}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "children")}, pyKwDict())), int64(10)) <= 0))) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"gallery の image は1〜10件にしてください。", pyGetAttr(v_item, "line")}, pyKwDict())))
								}
								for _, tmp7 := range pyIter(pyGetAttr(v_item, "children")) {
									v_child = tmp7
									_ = pyCall(v_walk, pyMakeArgs([]interface{}{v_child, v_inside_container}, pyKwDict()))
								}
							} else {
								if pyTruthy((pyEq(pyGetAttr(v_item, "kind"), "image"))) {
									if pyTruthy(v_persistent_layout) {
										_ = pyCall(pyGetAttr(v_self, "_require_literal"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), pyGetAttr(v_item, "line"), "persistent layout の image"}, pyKwDict()))
									}
									_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), v_scope, v_context, "gallery の image", v_permissions, v_guild_only}, pyKwDict()))
									_ = pyCall(pyGetAttr(v_self, "_check_url"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), pyGetAttr(v_item, "line"), "gallery の image"}, pyKwDict()))
									v_description = pyCall(pyGetAttr(pyGetAttr(v_item, "options"), "get"), pyMakeArgs([]interface{}{"description"}, pyKwDict()))
									if pyTruthy((!pyIs(v_description, nil))) {
										_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{v_description, v_scope, v_context, "image の description", v_permissions, v_guild_only}, pyKwDict()))
									}
								} else {
									if pyTruthy((pyEq(pyGetAttr(v_item, "kind"), "action_row"))) {
										if pyTruthy(func() interface{} {
											tmp8 := pyGetAttr(v_item, "selects")
											if !pyTruthy(tmp8) {
												return tmp8
											}
											tmp9 := pyGetAttr(v_item, "buttons")
											return tmp9
										}()) {
											return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"action_row には button か select のどちらかだけ書けます。", pyGetAttr(v_item, "line")}, pyKwDict())))
										}
										if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "selects")}, pyKwDict())), int64(1)) > 0)) {
											return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"action_row の select は1件だけです。", pyGetAttr(v_item, "line")}, pyKwDict())))
										}
										if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "buttons")}, pyKwDict())), int64(5)) > 0)) {
											return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"action_row の button は5件までです。", pyGetAttr(v_item, "line")}, pyKwDict())))
										}
										if pyTruthy(func() interface{} {
											tmp10 := pyUnaryOp("not", pyGetAttr(v_item, "buttons"))
											if !pyTruthy(tmp10) {
												return tmp10
											}
											tmp11 := pyUnaryOp("not", pyGetAttr(v_item, "selects"))
											return tmp11
										}()) {
											return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"action_row が空です。", pyGetAttr(v_item, "line")}, pyKwDict())))
										}
										for _, tmp12 := range pyIter(pyGetAttr(v_item, "buttons")) {
											v_button = tmp12
											v_count = pyAugOp("+=", v_count, int64(1))
											_ = pyCall(pyGetAttr(v_self, "_check_button"), pyMakeArgs([]interface{}{v_button, v_scope, v_context, v_permissions, v_guild_only, v_seen_buttons}, pyKwDict()))
										}
										for _, tmp13 := range pyIter(pyGetAttr(v_item, "selects")) {
											v_select = tmp13
											v_count = pyAugOp("+=", v_count, int64(1))
											_ = pyCall(pyGetAttr(v_self, "_check_select"), pyMakeArgs([]interface{}{v_select, v_scope, v_context, v_permissions, v_guild_only, v_seen_selects}, pyKwDict()))
										}
									} else {
										return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"知らない layout 部品です。", pyGetAttr(v_item, "line")}, pyKwDict())))
									}
								}
							}
						}
					}
				}
			}
		}
		return nil
	}}
	for _, tmp8 := range pyIter(pyGetAttr(v_layout, "items")) {
		v_item = tmp8
		_ = pyCall(v_walk, pyMakeArgs([]interface{}{v_item, false}, pyKwDict()))
	}
	if pyTruthy((pyCompare(v_count, int64(40)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"layout の部品は合計40件までです。", pyGetAttr(v_layout, "line")}, pyKwDict())))
	}
	if pyTruthy((pyCompare(v_text_total, int64(4000)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"layout の text は合計4000文字以内にしてください。", pyGetAttr(v_layout, "line")}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_url(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_expr := pyPos(args, 1, "expr", pyMissing)
	_ = v_expr
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	v_what := pyPos(args, 3, "what", pyMissing)
	_ = v_what
	var v_text interface{}
	_ = v_text
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
		v_text = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value")}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", func() interface{} {
			tmp1 := pyCall(pyGetAttr(v_text, "startswith"), pyMakeArgs([]interface{}{pyTupleOf("https://", "http://", "attachment://")}, pyKwDict()))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(2048)) <= 0)
			return tmp2
		}())) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " は https:// か http:// で始まるURLにしてください。"), v_line}, pyKwDict())))
		}
	}
	return nil
}

func fn_checker_Checker__check_embed(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_embed := pyPos(args, 1, "embed", pyMissing)
	_ = v_embed
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{}, pyKwDict())))
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", false)
	_ = v_guild_only
	var v_expr interface{}
	_ = v_expr
	var v_field_decl interface{}
	_ = v_field_decl
	var v_key interface{}
	_ = v_key
	var v_limits interface{}
	_ = v_limits
	var v_line interface{}
	_ = v_line
	var v_seen interface{}
	_ = v_seen
	var v_text interface{}
	_ = v_text
	v_seen = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	v_limits = pyDictOf("title", int64(256), "description", int64(4096), "footer", int64(2048), "author", int64(256))
	for _, tmp1 := range pyIter(pyGetAttr(v_embed, "items")) {
		tmp2 := pyUnpack(tmp1, 3)
		v_key = tmp2[0]
		v_expr = tmp2[1]
		v_line = tmp2[2]
		if pyTruthy((pyIn(v_key, v_seen))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("embed の " + pyStr(v_key) + " が重なっています。"), v_line}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_seen, "add"), pyMakeArgs([]interface{}{v_key}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_key, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp3 := (pyIn(v_key, v_limits))
			if !pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			return tmp4
		}()) {
			if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value")}, pyKwDict()))}, pyKwDict())), pyIndex(v_limits, v_key)) > 0)) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("embed の " + pyStr(v_key) + " は" + pyStr(pyIndex(v_limits, v_key)) + "文字以内にしてください。"), v_line}, pyKwDict())))
			}
		}
		if pyTruthy(func() interface{} {
			tmp5 := (pyEq(v_key, "color"))
			if !pyTruthy(tmp5) {
				return tmp5
			}
			tmp6 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			return tmp6
		}()) {
			if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(&pyModule{name: "re"}, "fullmatch"), pyMakeArgs([]interface{}{"#[0-9A-Fa-f]{6}", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value")}, pyKwDict()))}, pyKwDict())))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"color は #RRGGBB の形で書いてください。", v_line}, pyKwDict())))
			}
		}
		if pyTruthy((pyIn(v_key, pySetOf("url", "thumbnail", "image", "author_url", "author_icon", "footer_icon")))) {
			_ = pyCall(pyGetAttr(v_self, "_check_url"), pyMakeArgs([]interface{}{v_expr, v_line, ("embed の " + pyStr(v_key))}, pyKwDict()))
		}
		if pyTruthy(func() interface{} {
			tmp7 := (pyEq(v_key, "timestamp"))
			if !pyTruthy(tmp7) {
				return tmp7
			}
			tmp8 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			return tmp8
		}()) {
			v_text = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value")}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp9 := (!pyEq(v_text, "now"))
				if !pyTruthy(tmp9) {
					return tmp9
				}
				tmp10 := pyUnaryOp("not", pyCall(pyGetAttr(&pyModule{name: "re"}, "fullmatch"), pyMakeArgs([]interface{}{"\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}(:\\d{2})?(\\.\\d+)?(Z|[+-]\\d{2}:?\\d{2})?", v_text}, pyKwDict())))
				return tmp10
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"timestamp は now か ISO 8601 形式（例: \"2026-12-23T12:00:00+09:00\"）で書いてください。", v_line}, pyKwDict())))
			}
		}
	}
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_embed, "fields")}, pyKwDict())), int64(25)) > 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"embed の field は25件までです。", pyGetAttr(v_embed, "line")}, pyKwDict())))
	}
	for _, tmp11 := range pyIter(pyGetAttr(v_embed, "fields")) {
		v_field_decl = tmp11
		_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "name"), v_scope, v_context, "field 名", v_permissions, v_guild_only}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_check_text_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "value"), v_scope, v_context, "field の値", v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp12 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "name"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp12) {
				return tmp12
			}
			tmp13 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_field_decl, "name"), "value")}, pyKwDict()))}, pyKwDict())), int64(256)) > 0)
			return tmp13
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"field 名は256文字以内にしてください。", pyGetAttr(v_field_decl, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp14 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_field_decl, "value"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp14) {
				return tmp14
			}
			tmp15 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_field_decl, "value"), "value")}, pyKwDict()))}, pyKwDict())), int64(1024)) > 0)
			return tmp15
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"field の値は1024文字以内にしてください。", pyGetAttr(v_field_decl, "line")}, pyKwDict())))
		}
	}
	if pyTruthy(func() interface{} {
		tmp16 := pyUnaryOp("not", pyGetAttr(v_embed, "items"))
		if !pyTruthy(tmp16) {
			return tmp16
		}
		tmp17 := pyUnaryOp("not", pyGetAttr(v_embed, "fields"))
		return tmp17
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"embed が空です。", pyGetAttr(v_embed, "line")}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_text_expr(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_expr := pyPos(args, 1, "expr", pyMissing)
	_ = v_expr
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_what := pyPos(args, 4, "what", pyMissing)
	_ = v_what
	v_permissions := pyPos(args, 5, "permissions", pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{}, pyKwDict())))
	_ = v_permissions
	v_guild_only := pyPos(args, 6, "guild_only", false)
	_ = v_guild_only
	var v_value_type interface{}
	_ = v_value_type
	v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	if pyTruthy((!pyIn(v_value_type, pySetOf("string", "number", "boolean", "unknown")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " は文字列にしてください。"), pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_expr, "line", int64(1)}, pyKwDict()))}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__require_literal(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_expr := pyPos(args, 1, "expr", pyMissing)
	_ = v_expr
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	v_what := pyPos(args, 3, "what", pyMissing)
	_ = v_what
	if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict())))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + "は固定の文字列にしてください。再起動後も部品を復元するためです。"), v_line}, pyKwDict())))
	}
	return nil
}

func fn_checker_Checker__check_expr(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_expr := pyPos(args, 1, "expr", pyMissing)
	_ = v_expr
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{}, pyKwDict())))
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", false)
	_ = v_guild_only
	var v_decl interface{}
	_ = v_decl
	var v_field_decl interface{}
	_ = v_field_decl
	var v_filename interface{}
	_ = v_filename
	var v_index_type interface{}
	_ = v_index_type
	var v_item interface{}
	_ = v_item
	var v_key interface{}
	_ = v_key
	var v_operand_type interface{}
	_ = v_operand_type
	var v_part interface{}
	_ = v_part
	var v_props interface{}
	_ = v_props
	var v_scope_name interface{}
	_ = v_scope_name
	var v_seen_keys interface{}
	_ = v_seen_keys
	var v_store_scopes interface{}
	_ = v_store_scopes
	var v_target_type interface{}
	_ = v_target_type
	var v_value interface{}
	_ = v_value
	v_filename = pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_expr, "filename", nil}, pyKwDict()))
	if pyTruthy(v_filename) {
		tmp1 := v_filename
		pySetAttr(v_self, "_current_filename", tmp1)
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
		if pyTruthy((pyIs(pyGetAttr(v_expr, "value"), nil))) {
			return "none"
		}
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value"), &pyType{name: "bool"}}, pyKwDict()))) {
			return "boolean"
		}
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value"), &pyType{name: "str"}}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value"), pyGetAttr(v_expr, "line")}, pyKwDict()))
			return "string"
		}
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "value"), pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))) {
			return "number"
		}
		return "unknown"
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "ListLiteral")}, pyKwDict()))) {
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "items")}, pyKwDict())), int64(10000)) > 0)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"リストは10000件までです。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		for _, tmp2 := range pyIter(pyGetAttr(v_expr, "items")) {
			v_item = tmp2
			_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_item, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		}
		return "list"
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
		v_seen_keys = pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
		for _, tmp3 := range pyIter(pyGetAttr(v_expr, "items")) {
			tmp4 := pyUnpack(tmp3, 2)
			v_key = tmp4[0]
			v_value = tmp4[1]
			if pyTruthy((pyIn(v_key, v_seen_keys))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("レコードのキー " + pyStr(v_key) + " が重なっています。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_seen_keys, "add"), pyMakeArgs([]interface{}{v_key}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_value, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		}
		return "record"
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Index")}, pyKwDict()))) {
		v_target_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "target"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		v_index_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "index"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy((pyEq(v_target_type, "record"))) {
			if pyTruthy((!pyIn(v_index_type, pySetOf("string", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"レコードのキーは文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		} else {
			if pyTruthy((pyIn(v_target_type, pySetOf("list", "string", "unknown")))) {
				if pyTruthy((!pyIn(v_index_type, pySetOf("number", "unknown")))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"添字は整数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
			} else {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"添字を使えるのはリスト・文字列・レコードです。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		return func() interface{} {
			if pyTruthy((pyEq(v_target_type, "string"))) {
				return "string"
			}
			return "unknown"
		}()
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "StringTemplate")}, pyKwDict()))) {
		for _, tmp5 := range pyIter(pyGetAttr(v_expr, "parts")) {
			v_part = tmp5
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_part, &pyType{name: "str"}}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "_warn_token_like"), pyMakeArgs([]interface{}{v_part, pyGetAttr(v_expr, "line")}, pyKwDict()))
			} else {
				_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_part, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
			}
		}
		return "string"
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Var")}, pyKwDict()))) {
		if pyTruthy((!pyIn(pyGetAttr(v_expr, "name"), v_scope))) {
			v_store_scopes = pyDictOf("guild_store", "guild", "member_store", "member", "global_store", "global")
			if pyTruthy((pyIn(pyGetAttr(v_expr, "name"), v_store_scopes))) {
				v_scope_name = pyIndex(v_store_scopes, pyGetAttr(v_expr, "name"))
				if pyTruthy((!pyIn(v_scope_name, pyGetAttr(v_self, "store_decls")))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(pyGetAttr(v_expr, "name")) + " を使うには store " + pyStr(v_scope_name) + " の宣言が必要です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("この場所では " + pyStr(pyGetAttr(v_expr, "name")) + " を使えません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("変数 "+pyStr(pyGetAttr(v_expr, "name"))+" がありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_expr, "name"), v_scope}, pyKwDict()))), "最初は let で宣言するか、コマンドの option で受け取ってください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(pyGetAttr(v_expr, "name"), "voice"))) {
			_ = pyCall(pyGetAttr(v_self, "_require_voice_intent"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "line"), "voice"}, pyKwDict()))
		}
		return pyIndex(v_scope, pyGetAttr(v_expr, "name"))
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Property")}, pyKwDict()))) {
		v_target_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "target"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp6 := (pyIn(v_target_type, pySetOf("member", "user")))
			if !pyTruthy(tmp6) {
				return tmp6
			}
			tmp7 := (pyIn(pyGetAttr(v_expr, "name"), pySetOf("status", "activity", "activities", "presence", "is_on_mobile")))
			if !pyTruthy(tmp7) {
				return tmp7
			}
			tmp8 := (!pyIs(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), nil))
			if !pyTruthy(tmp8) {
				return tmp8
			}
			tmp9 := (!pyIn("guild_presences", pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "intents")))
			return tmp9
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("member." + pyStr(pyGetAttr(v_expr, "name")) + " を読むには、bot 宣言の intents に guild_presences（特権intent）が必要です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp10 := (pyEq(v_target_type, "member"))
			if !pyTruthy(tmp10) {
				return tmp10
			}
			tmp11 := (pyEq(pyGetAttr(v_expr, "name"), "voice_channel"))
			return tmp11
		}()) {
			_ = pyCall(pyGetAttr(v_self, "_require_voice_intent"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "line"), "member.voice_channel"}, pyKwDict()))
		}
		if pyTruthy(func() interface{} {
			tmp12 := (pyEq(v_target_type, "message"))
			if !pyTruthy(tmp12) {
				return tmp12
			}
			tmp13 := (pyIn(pyGetAttr(v_expr, "name"), pySetOf("content", "clean_content")))
			if !pyTruthy(tmp13) {
				return tmp13
			}
			tmp14 := (!pyIs(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), nil))
			if !pyTruthy(tmp14) {
				return tmp14
			}
			tmp15 := (!pyIn("message_content", pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "intents")))
			return tmp15
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"message.content を読むには、bot 宣言の intents に message_content が必要です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_target_type, "startswith"), pyMakeArgs([]interface{}{"store_"}, pyKwDict()))) {
			v_decl = pyCall(pyGetAttr(pyGetAttr(v_self, "store_decls"), "get"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_target_type, "removeprefix"), pyMakeArgs([]interface{}{"store_"}, pyKwDict()))}, pyKwDict()))
			if pyTruthy((!pyIs(v_decl, nil))) {
				for _, tmp16 := range pyIter(pyGetAttr(v_decl, "fields")) {
					v_field_decl = tmp16
					if pyTruthy((pyEq(pyGetAttr(v_field_decl, "name"), pyGetAttr(v_expr, "name")))) {
						return func() interface{} {
							if pyTruthy((pyEq(pyGetAttr(v_field_decl, "type_name"), "dict"))) {
								return "record"
							}
							return pyGetAttr(v_field_decl, "type_name")
						}()
					}
				}
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", (pyStr(pyCall(pyGetAttr(v_target_type, "removeprefix"), pyMakeArgs([]interface{}{"store_"}, pyKwDict())))+"_store に項目 "+pyStr(pyGetAttr(v_expr, "name"))+" がありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_expr, "name"), func() interface{} {
					out := &pyList{}
					var v_f interface{}
					_ = v_f
					for _, tmp1 := range pyIter(pyGetAttr(v_decl, "fields")) {
						v_f = tmp1
						out.items = append(out.items, pyGetAttr(v_f, "name"))
					}
					return out
				}()}, pyKwDict()))), "使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{func() interface{} {
					out := &pyList{}
					var v_f interface{}
					_ = v_f
					for _, tmp1 := range pyIter(pyGetAttr(v_decl, "fields")) {
						v_f = tmp1
						out.items = append(out.items, pyGetAttr(v_f, "name"))
					}
					return out
				}()}, pyKwDict()))), " です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		if pyTruthy((pyEq(v_target_type, "record"))) {
			return func() interface{} {
				if pyTruthy((pyIn(pyGetAttr(v_expr, "name"), pySetOf("count", "length")))) {
					return "number"
				}
				return "unknown"
			}()
		}
		if pyTruthy((pyEq(v_target_type, "list"))) {
			if pyTruthy((pyIn(pyGetAttr(v_expr, "name"), pySetOf("count", "length")))) {
				return "number"
			}
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("リストにはプロパティ "+pyStr(pyGetAttr(v_expr, "name"))+" がありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_expr, "name"), pySetOf("count", "length")}, pyKwDict()))), "count(リスト) を使ってください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(v_target_type, "string"))) {
			if pyTruthy((pyIn(pyGetAttr(v_expr, "name"), pySetOf("count", "length")))) {
				return "number"
			}
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("文字列にはプロパティ "+pyStr(pyGetAttr(v_expr, "name"))+" がありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_expr, "name"), pySetOf("count", "length")}, pyKwDict()))), "count(文字列) を使ってください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_props = pyCall(pyGetAttr(g_checker_PROPERTIES, "get"), pyMakeArgs([]interface{}{v_target_type}, pyKwDict()))
		if pyTruthy((pyIs(v_props, nil))) {
			if pyTruthy((pyEq(v_target_type, "unknown"))) {
				return "unknown"
			}
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(pyCall(pyGetAttr(g_checker__TYPE_NAMES_JA, "get"), pyMakeArgs([]interface{}{v_target_type, v_target_type}, pyKwDict()))) + "にはプロパティ " + pyStr(pyGetAttr(v_expr, "name")) + " がありません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyIn(pyGetAttr(v_expr, "name"), v_props))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", (pyStr(pyCall(pyGetAttr(g_checker__TYPE_NAMES_JA, "get"), pyMakeArgs([]interface{}{v_target_type, v_target_type}, pyKwDict()))) + "にはプロパティ " + pyStr(pyGetAttr(v_expr, "name")) + " がありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_expr, "name"), v_props}, pyKwDict()))), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return pyIndex(v_props, pyGetAttr(v_expr, "name"))
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Unary")}, pyKwDict()))) {
		v_operand_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "operand"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy((pyEq(pyGetAttr(v_expr, "op"), "exists"))) {
			return "boolean"
		}
		if pyTruthy((pyEq(pyGetAttr(v_expr, "op"), "not"))) {
			if pyTruthy((!pyIn(v_operand_type, pySetOf("boolean", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"not の後ろは真偽値にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "boolean"
		}
		if pyTruthy((!pyIn(v_operand_type, pySetOf("number", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"- の後ろは数値にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "number"
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Binary")}, pyKwDict()))) {
		return pyCall(pyGetAttr(v_self, "_check_binary"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyTupleOf(pyGetAttr(&pyModule{name: "ast_nodes"}, "Send"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Reply"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Followup"))}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "_check_statement"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		return "message"
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Call")}, pyKwDict()))) {
		return pyCall(pyGetAttr(v_self, "_check_call"), pyMakeArgs([]interface{}{v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	}
	return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"知らない式です。", pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_expr, "line", int64(1)}, pyKwDict()))}, pyKwDict())))
}

func fn_checker_Checker__check_call(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_expr := pyPos(args, 1, "expr", pyMissing)
	_ = v_expr
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", pyMissing)
	_ = v_guild_only
	var v__param interface{}
	_ = v__param
	var v_actual interface{}
	_ = v_actual
	var v_allowed interface{}
	_ = v_allowed
	var v_arg_types interface{}
	_ = v_arg_types
	var v_builtin_result interface{}
	_ = v_builtin_result
	var v_decl interface{}
	_ = v_decl
	var v_expected interface{}
	_ = v_expected
	var v_known interface{}
	_ = v_known
	var v_label interface{}
	_ = v_label
	var v_list_methods interface{}
	_ = v_list_methods
	var v_method interface{}
	_ = v_method
	var v_missing interface{}
	_ = v_missing
	var v_missing_bot interface{}
	_ = v_missing_bot
	var v_name interface{}
	_ = v_name
	var v_record_methods interface{}
	_ = v_record_methods
	var v_require interface{}
	_ = v_require
	var v_scope_name interface{}
	_ = v_scope_name
	var v_string_methods interface{}
	_ = v_string_methods
	var v_table interface{}
	_ = v_table
	var v_target_type interface{}
	_ = v_target_type
	var v_types interface{}
	_ = v_types
	var v_wanted interface{}
	_ = v_wanted
	v_arg_types = &pyFunc{name: "arg_types", fn: func(args *pyArgs) interface{} {
		return func() interface{} {
			out := &pyList{}
			var v_arg interface{}
			_ = v_arg
			for _, tmp1 := range pyIter(pyGetAttr(v_expr, "args")) {
				v_arg = tmp1
				out.items = append(out.items, pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_arg, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict())))
			}
			return out
		}()
	}}
	v_require = &pyFunc{name: "require", fn: func(args *pyArgs) interface{} {
		v_counts := pyPos(args, 0, "counts", pyMissing)
		_ = v_counts
		v_what := pyPos(args, 1, "what", pyMissing)
		_ = v_what
		if pyTruthy((!pyIn(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), v_counts))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " の引数の数が正しくありません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return nil
	}}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "func"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Var")}, pyKwDict()))) {
		v_name = pyGetAttr(pyGetAttr(v_expr, "func"), "name")
		if pyTruthy((pyIn(v_name, pySetOf("member_store_for", "guild_store_for")))) {
			v_scope_name = func() interface{} {
				if pyTruthy((pyEq(v_name, "member_store_for"))) {
					return "member"
				}
				return "guild"
			}()
			if pyTruthy((!pyIn(v_scope_name, pyGetAttr(v_self, "store_decls")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " を使うには store " + pyStr(v_scope_name) + " の宣言が必要です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), v_name}, pyKwDict()))
			v_types = pyCall(v_arg_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			v_allowed = func() interface{} {
				if pyTruthy((pyEq(v_scope_name, "member"))) {
					return pySetOf("member", "user", "unknown")
				}
				return pySetOf("guild", "unknown")
			}()
			if pyTruthy((!pyIn(pyIndex(v_types, int64(0)), v_allowed))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の引数が正しくありません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return ("store_" + pyStr(v_scope_name))
		}
		if pyTruthy((pyIn(v_name, pySetOf("find_channel", "find_role", "find_member", "search_members", "list_members", "fetch_member", "create_dm", "open_dm", "role_members", "list_roles", "search_roles", "list_channels", "search_channels", "list_categories", "create_invite", "list_invites", "create_webhook", "list_webhooks", "create_role", "create_channel", "create_thread", "create_forum_post", "list_threads", "find_thread", "create_forum_tag", "list_forum_tags", "start_stage", "stage_instance", "create_scheduled_event", "list_scheduled_events", "find_scheduled_event", "fetch_audit_logs", "create_automod_rule", "list_automod_rules", "create_emoji", "list_emojis", "find_emoji", "create_sticker", "list_stickers", "find_sticker", "create_soundboard_sound", "list_soundboard_sounds", "find_soundboard_sound")))) {
			return pyCall(pyGetAttr(v_self, "_check_community_builtin"), pyMakeArgs([]interface{}{v_name, v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		}
		v_decl = pyCall(pyGetAttr(pyGetAttr(v_self, "function_decls"), "get"), pyMakeArgs([]interface{}{v_name}, pyKwDict()))
		if pyTruthy((!pyIs(v_decl, nil))) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "params")}, pyKwDict()))), v_name}, pyKwDict()))
			v_types = pyCall(v_arg_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			for _, tmp1 := range pyIter(pyCall(pyBuiltinValue("zip"), pyMakeArgs([]interface{}{pyGetAttr(v_decl, "params"), v_types}, pyKwDict()))) {
				tmp2 := pyUnpack(tmp1, 2)
				tmp3 := pyUnpack(tmp2[0], 2)
				v__param = tmp3[0]
				v_expected = tmp3[1]
				v_actual = tmp2[1]
				if pyTruthy((pyIn(v_expected, pyTupleOf("dict", "datetime")))) {
					v_expected = "record"
				}
				if pyTruthy(func() interface{} {
					tmp4 := (!pyEq(v_expected, "unknown"))
					if !pyTruthy(tmp4) {
						return tmp4
					}
					tmp5 := (!pyEq(v_actual, "unknown"))
					if !pyTruthy(tmp5) {
						return tmp5
					}
					tmp6 := (!pyEq(v_expected, v_actual))
					if !pyTruthy(tmp6) {
						return tmp6
					}
					tmp7 := (!pyEq(pySetOf(v_expected, v_actual), pySetOf("member", "user")))
					return tmp7
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("関数 " + pyStr(v_name) + " の引数は" + pyStr(pyCall(pyGetAttr(g_checker__TYPE_NAMES_JA, "get"), pyMakeArgs([]interface{}{v_expected, v_expected}, pyKwDict()))) + "にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
			}
			v_missing = pyBinOp("-", pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{pyGetAttr(v_decl, "permissions")}, pyKwDict())), pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{pyGetAttr(v_self, "_actor_permissions")}, pyKwDict())))
			if pyTruthy(func() interface{} {
				tmp8 := v_missing
				if !pyTruthy(tmp8) {
					return tmp8
				}
				tmp9 := (!pyIn("administrator", pyGetAttr(v_self, "_actor_permissions")))
				return tmp9
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("関数 "+pyStr(v_name)+" には permission "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{v_missing}, pyKwDict()))}, pyKwDict()))), " の宣言が必要です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			v_missing_bot = pyBinOp("-", pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{pyGetAttr(v_decl, "bot_permissions")}, pyKwDict())), pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{v_permissions}, pyKwDict())))
			if pyTruthy(func() interface{} {
				tmp10 := v_missing_bot
				if !pyTruthy(tmp10) {
					return tmp10
				}
				tmp11 := (!pyIn("administrator", v_permissions))
				return tmp11
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("関数 "+pyStr(v_name)+" には bot_permission "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{v_missing_bot}, pyKwDict()))}, pyKwDict()))), "（または permission）の宣言が必要です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy(pyGetAttr(v_decl, "bot_owner_only")) {
				tmp12 := true
				pySetAttr(v_self, "_uses_bot_owner", tmp12)
				if pyTruthy(pyUnaryOp("not", pyGetAttr(v_self, "_actor_bot_owner_only"))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("関数 " + pyStr(v_name) + " には bot_owner_only の宣言が必要です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
			}
			if pyTruthy(func() interface{} {
				tmp13 := pyGetAttr(v_decl, "guild_only")
				if !pyTruthy(tmp13) {
					return tmp13
				}
				tmp14 := (!pyIn(v_context, g_checker_GUILD_CONTEXTS))
				if !pyTruthy(tmp14) {
					return tmp14
				}
				tmp15 := pyUnaryOp("not", v_guild_only)
				return tmp15
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("関数 " + pyStr(v_name) + " はサーバー内だけの操作です。guild_only を宣言してください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "unknown"
		}
		v_builtin_result = pyCall(pyGetAttr(v_self, "_check_builtin"), pyMakeArgs([]interface{}{v_name, v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		if pyTruthy((!pyIs(v_builtin_result, nil))) {
			return v_builtin_result
		}
		v_known = pyBinOp("+", func() interface{} {
			out := &pyList{}
			var v_f interface{}
			_ = v_f
			for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "functions")) {
				v_f = tmp1
				out.items = append(out.items, pyGetAttr(v_f, "name"))
			}
			return out
		}(), pyListOf("append", "count", "len", "text", "number", "integer", "random", "choice", "member_store_for", "guild_store_for", "env", "env_list"))
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", (pyStr(v_name)+" は呼び出せません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_name, v_known}, pyKwDict()))), ("関数は fn " + pyStr(v_name) + "(...) で宣言してください。")), pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "func"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Property")}, pyKwDict()))) {
		v_target_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(pyGetAttr(v_expr, "func"), "target"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
		v_method = pyGetAttr(pyGetAttr(v_expr, "func"), "name")
		if pyTruthy((pyIn(v_target_type, pySetOf("string", "record", "list")))) {
			v_string_methods = pyDictOf("trim", "string", "strip", "string", "lower", "string", "upper", "string", "title_case", "string", "capitalize", "string", "reverse", "string", "lines", "list", "words", "list", "replace", "string", "split", "list", "starts_with", "boolean", "ends_with", "boolean", "contains", "boolean", "index_of", "number", "last_index_of", "number", "substring", "string", "repeat", "string", "pad_left", "string", "pad_right", "string", "remove_prefix", "string", "remove_suffix", "string", "matches", "boolean", "truncate", "string", "count", "number", "length", "number")
			v_record_methods = pyDictOf("keys", "list", "values", "list", "entries", "list", "get", "unknown", "set", "record", "remove", "unknown", "has", "boolean", "merge", "record", "count", "number", "length", "number")
			v_list_methods = pyDictOf("count", "number", "length", "number", "contains", "boolean", "index_of", "number", "join", "string", "first", "unknown", "last", "unknown", "append", "list", "push", "list", "sorted", "list", "sort", "list", "reversed", "list", "reverse", "list", "unique", "list")
			v_table = pyIndex(pyDictOf("string", v_string_methods, "record", v_record_methods, "list", v_list_methods), v_target_type)
			if pyTruthy((!pyIn(v_method, v_table))) {
				v_label = pyIndex(pyDictOf("string", "文字列", "record", "辞書", "list", "リスト"), v_target_type)
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", (pyStr(v_label) + "にメソッド " + pyStr(v_method) + " はありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_method, v_table}, pyKwDict()))), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			_ = pyCall(v_arg_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			return pyIndex(v_table, v_method)
		}
		if pyTruthy(func() interface{} {
			tmp16 := (pyEq(v_target_type, "guild"))
			if !pyTruthy(tmp16) {
				return tmp16
			}
			tmp17 := (pyIn(v_method, pySetOf("channel", "role", "member", "category")))
			return tmp17
		}()) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), ("guild." + pyStr(v_method))}, pyKwDict()))
			v_types = pyCall(v_arg_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy((!pyIn(pyIndex(v_types, int64(0)), pySetOf("string", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("guild." + pyStr(v_method) + " の引数は文字列にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return pyIndex(pyDictOf("channel", "channel", "role", "role", "member", "member", "category", "channel"), v_method)
		}
		if pyTruthy(func() interface{} {
			tmp18 := (pyEq(v_target_type, "role"))
			if !pyTruthy(tmp18) {
				return tmp18
			}
			tmp19 := (pyEq(v_method, "has_member"))
			return tmp19
		}()) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "role.has_member"}, pyKwDict()))
			v_types = pyCall(v_arg_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy((!pyIn(pyIndex(v_types, int64(0)), pySetOf("member", "user", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"role.has_member の引数はメンバーにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "boolean"
		}
		if pyTruthy(func() interface{} {
			tmp20 := (pyIn(v_target_type, pySetOf("member", "user")))
			if !pyTruthy(tmp20) {
				return tmp20
			}
			tmp21 := (pyIn(v_method, pySetOf("has_role", "has_any_role", "has_all_roles")))
			return tmp21
		}()) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), ("member." + pyStr(v_method))}, pyKwDict()))
			v_types = pyCall(v_arg_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			v_allowed = func() interface{} {
				if pyTruthy((pyEq(v_method, "has_role"))) {
					return pySetOf("role", "string", "unknown")
				}
				return pySetOf("list", "unknown")
			}()
			if pyTruthy((!pyIn(pyIndex(v_types, int64(0)), v_allowed))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("member." + pyStr(v_method) + " の引数が正しくありません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "boolean"
		}
		if pyTruthy(func() interface{} {
			tmp22 := (pyIn(v_target_type, pySetOf("member", "user", "role")))
			if !pyTruthy(tmp22) {
				return tmp22
			}
			tmp23 := (pyIn(v_method, pySetOf("has_permission", "has_any_permission", "has_all_permissions", "permissions")))
			return tmp23
		}()) {
			if pyTruthy((pyEq(v_method, "permissions"))) {
				_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(0), int64(1)), (pyStr(v_target_type) + ".permissions")}, pyKwDict()))
			} else {
				if pyTruthy((pyEq(v_method, "has_permission"))) {
					_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2)), (pyStr(v_target_type) + ".has_permission")}, pyKwDict()))
				} else {
					_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2)), (pyStr(v_target_type) + "." + pyStr(v_method))}, pyKwDict()))
				}
			}
			v_types = pyCall(v_arg_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp24 := (!pyEq(v_method, "permissions"))
				if !pyTruthy(tmp24) {
					return tmp24
				}
				tmp25 := v_types
				return tmp25
			}()) {
				v_wanted = func() interface{} {
					if pyTruthy((pyEq(v_method, "has_permission"))) {
						return pySetOf("string", "unknown")
					}
					return pySetOf("list", "unknown")
				}()
				if pyTruthy((!pyIn(pyIndex(v_types, int64(0)), v_wanted))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_method) + " の引数が正しくありません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
				_ = pyCall(pyGetAttr(v_self, "_check_permission_name_literal"), pyMakeArgs([]interface{}{v_expr}, pyKwDict()))
			}
			if pyTruthy(func() interface{} {
				tmp26 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_types}, pyKwDict())), int64(1)) > 0)
				if !pyTruthy(tmp26) {
					return tmp26
				}
				tmp27 := (!pyIn(pyIndex(v_types, int64(1)), pySetOf("channel", "thread", "unknown")))
				return tmp27
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_method) + " の2番目はチャンネルにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return func() interface{} {
				if pyTruthy((pyEq(v_method, "permissions"))) {
					return "list"
				}
				return "boolean"
			}()
		}
		if pyTruthy(func() interface{} {
			tmp28 := (pyIn(v_target_type, pySetOf("channel", "thread")))
			if !pyTruthy(tmp28) {
				return tmp28
			}
			tmp29 := (pyEq(v_method, "permissions_for"))
			return tmp29
		}()) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "channel.permissions_for"}, pyKwDict()))
			v_types = pyCall(v_arg_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy((!pyIn(pyIndex(v_types, int64(0)), pySetOf("member", "user", "role", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"channel.permissions_for の引数はメンバーかロールにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "list"
		}
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(pyCall(pyGetAttr(g_checker__TYPE_NAMES_JA, "get"), pyMakeArgs([]interface{}{v_target_type, v_target_type}, pyKwDict()))) + "にメソッド " + pyStr(v_method) + " はありません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"この形の呼び出しは使えません。", pyGetAttr(v_expr, "line")}, pyKwDict())))
}

func fn_checker_Checker__check_permission_name_literal(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_expr := pyPos(args, 1, "expr", pyMissing)
	_ = v_expr
	var v_first interface{}
	_ = v_first
	var v_name interface{}
	_ = v_name
	var v_names interface{}
	_ = v_names
	if pyTruthy(pyUnaryOp("not", pyGetAttr(v_expr, "args"))) {
		return nil
	}
	v_first = pyIndex(pyGetAttr(v_expr, "args"), int64(0))
	v_names = pyListOf()
	if pyTruthy(func() interface{} {
		tmp1 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_first, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_first, "value"), &pyType{name: "str"}}, pyKwDict()))
		return tmp2
	}()) {
		v_names = pyListOf(pyGetAttr(v_first, "value"))
	} else {
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_first, pyGetAttr(&pyModule{name: "ast_nodes"}, "ListLiteral")}, pyKwDict()))) {
			v_names = func() interface{} {
				out := &pyList{}
				var v_item interface{}
				_ = v_item
				for _, tmp1 := range pyIter(pyGetAttr(v_first, "items")) {
					v_item = tmp1
					if !pyTruthy(func() interface{} {
						tmp2 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_item, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
						if !pyTruthy(tmp2) {
							return tmp2
						}
						tmp3 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_item, "value"), &pyType{name: "str"}}, pyKwDict()))
						return tmp3
					}()) {
						continue
					}
					out.items = append(out.items, pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_item, "value")}, pyKwDict())))
				}
				return out
			}()
		}
	}
	for _, tmp3 := range pyIter(v_names) {
		v_name = tmp3
		if pyTruthy((!pyIn(v_name, g_checker_PERMISSIONS))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", ("知らない権限 "+pyStr(v_name)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_name, g_checker_PERMISSIONS}, pyKwDict()))), "使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{g_checker_PERMISSIONS}, pyKwDict()))), " です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
	}
	return nil
}

func fn_checker_Checker__check_community_builtin(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_name := pyPos(args, 1, "name", pyMissing)
	_ = v_name
	v_expr := pyPos(args, 2, "expr", pyMissing)
	_ = v_expr
	v_scope := pyPos(args, 3, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 4, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 5, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 6, "guild_only", pyMissing)
	_ = v_guild_only
	var v_allowed_keys interface{}
	_ = v_allowed_keys
	var v_check_limit interface{}
	_ = v_check_limit
	var v_check_record interface{}
	_ = v_check_record
	var v_extensions interface{}
	_ = v_extensions
	var v_found interface{}
	_ = v_found
	var v_key interface{}
	_ = v_key
	var v_keys interface{}
	_ = v_keys
	var v_label interface{}
	_ = v_label
	var v_options_arg interface{}
	_ = v_options_arg
	var v_options_index interface{}
	_ = v_options_index
	var v_private_value interface{}
	_ = v_private_value
	var v_record interface{}
	_ = v_record
	var v_require interface{}
	_ = v_require
	var v_require_members_intent interface{}
	_ = v_require_members_intent
	var v_second interface{}
	_ = v_second
	var v_text interface{}
	_ = v_text
	var v_types interface{}
	_ = v_types
	var v_value interface{}
	_ = v_value
	var v_webhook_name interface{}
	_ = v_webhook_name
	v_types = &pyFunc{name: "types", fn: func(args *pyArgs) interface{} {
		return func() interface{} {
			out := &pyList{}
			var v_arg interface{}
			_ = v_arg
			for _, tmp1 := range pyIter(pyGetAttr(v_expr, "args")) {
				v_arg = tmp1
				out.items = append(out.items, pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_arg, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict())))
			}
			return out
		}()
	}}
	v_require = &pyFunc{name: "require", fn: func(args *pyArgs) interface{} {
		v_counts := pyPos(args, 0, "counts", pyMissing)
		_ = v_counts
		v_shape := pyPos(args, 1, "shape", pyMissing)
		_ = v_shape
		if pyTruthy((!pyIn(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), v_counts))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は " + pyStr(v_shape) + " の形で書いてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return nil
	}}
	v_check_limit = &pyFunc{name: "check_limit", fn: func(args *pyArgs) interface{} {
		v_arg := pyPos(args, 0, "arg", pyMissing)
		_ = v_arg
		v_arg_type := pyPos(args, 1, "arg_type", pyMissing)
		_ = v_arg_type
		v_maximum := pyPos(args, 2, "maximum", pyMissing)
		_ = v_maximum
		if pyTruthy((!pyIn(v_arg_type, pySetOf("number", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の件数は整数にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
			v_value = pyGetAttr(v_arg, "value")
			if pyTruthy(func() interface{} {
				tmp1 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict())))
				if pyTruthy(tmp1) {
					return tmp1
				}
				tmp2 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict()))
				if pyTruthy(tmp2) {
					return tmp2
				}
				tmp3 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
				if pyTruthy(tmp3) {
					return tmp3
				}
				tmp4 := pyUnaryOp("not", (pyCompare(int64(1), v_value) <= 0 && pyCompare(v_value, v_maximum) <= 0))
				return tmp4
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の件数は1〜" + pyStr(v_maximum) + "の整数にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		return nil
	}}
	v_check_record = &pyFunc{name: "check_record", fn: func(args *pyArgs) interface{} {
		v_arg := pyPos(args, 0, "arg", pyMissing)
		_ = v_arg
		v_allowed := pyPos(args, 1, "allowed", pyMissing)
		_ = v_allowed
		var v__value interface{}
		_ = v__value
		if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " のオプションはレコードにしてください（例: {reason: \"理由\"}）。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		for _, tmp1 := range pyIter(pyGetAttr(v_arg, "items")) {
			tmp2 := pyUnpack(tmp1, 2)
			v_key = tmp2[0]
			v__value = tmp2[1]
			if pyTruthy((!pyIn(v_key, v_allowed))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", (pyStr(v_name)+" に "+pyStr(v_key)+" は書けません。使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{v_allowed}, pyKwDict()))}, pyKwDict()))), " です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		return nil
	}}
	v_require_members_intent = &pyFunc{name: "require_members_intent", fn: func(args *pyArgs) interface{} {
		if pyTruthy(func() interface{} {
			tmp1 := (!pyIs(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), nil))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (!pyIn("guild_members", pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "intents")))
			return tmp2
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " には bot 宣言の intents に guild_members（特権intent）が必要です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return nil
	}}
	if pyTruthy((pyIn(v_name, pySetOf("find_channel", "find_role", "find_member")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2)), "(guild, 名前かID)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp1 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))
			if pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp2
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は (guild, 名前かID) の形で書いてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return pyIndex(pyDictOf("find_channel", "channel", "find_role", "role", "find_member", "member"), v_name)
	}
	if pyTruthy((pyEq(v_name, "fetch_member"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2)), "(guild, メンバーID)"}, pyKwDict()))
		_ = pyCall(v_require_members_intent, pyMakeArgs([]interface{}{}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp3 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))
			if pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp4
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"fetch_member は (guild, メンバーID) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "member"
	}
	if pyTruthy((pyIn(v_name, pySetOf("search_members", "search_roles", "search_channels")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(3)), "(guild, キーワード, 件数)"}, pyKwDict()))
		if pyTruthy((pyEq(v_name, "search_members"))) {
			_ = pyCall(v_require_members_intent, pyMakeArgs([]interface{}{}, pyKwDict()))
		}
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp5 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))
			if pyTruthy(tmp5) {
				return tmp5
			}
			tmp6 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp6
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は (guild, キーワード, 件数) の形で書いてください。件数は必須です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_limit, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), pyIndex(v_found, int64(2)), int64(100)}, pyKwDict()))
		return "list"
	}
	if pyTruthy((pyEq(v_name, "list_members"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2)), "(guild, 件数)"}, pyKwDict()))
		_ = pyCall(v_require_members_intent, pyMakeArgs([]interface{}{}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"list_members は (guild, 件数) の形で書いてください。件数は必須です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_limit, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pyIndex(v_found, int64(1)), int64(1000)}, pyKwDict()))
		return "list"
	}
	if pyTruthy((pyIn(v_name, pySetOf("list_roles", "list_categories")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "(guild)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は (guild) の形で書いてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyEq(v_name, "list_channels"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2)), "(guild) か (guild, 種類)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"list_channels は (guild) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(2)))) {
			if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"list_channels の種類は文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			v_second = pyIndex(pyGetAttr(v_expr, "args"), int64(1))
			if pyTruthy(func() interface{} {
				tmp7 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_second, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
				if !pyTruthy(tmp7) {
					return tmp7
				}
				tmp8 := (!pyIn(pyGetAttr(v_second, "value"), pySetOf("text", "voice", "category", "news", "stage_voice", "forum", "media", "public_thread", "private_thread", "news_thread")))
				return tmp8
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"チャンネルの種類が正しくありません（例: \"text\"、\"voice\"、\"category\"）。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		return "list"
	}
	if pyTruthy((pyIn(v_name, pySetOf("create_dm", "open_dm")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "(member)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("member", "user", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の引数はメンバーにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "channel"
	}
	if pyTruthy((pyEq(v_name, "role_members"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "(role)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("role", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"role_members の引数はロールにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyEq(v_name, "create_invite"))) {
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2)), "(channel) か (channel, {max_age: 秒数})"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "thread", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"create_invite の1番目はチャンネルにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(2)))) {
			_ = pyCall(v_check_record, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pySetOf("max_age", "max_uses", "temporary", "unique", "reason")}, pyKwDict()))
			v_record = pyIndex(pyGetAttr(v_expr, "args"), int64(1))
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_record, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
				for _, tmp9 := range pyIter(pyGetAttr(v_record, "items")) {
					tmp10 := pyUnpack(tmp9, 2)
					v_key = tmp10[0]
					v_value = tmp10[1]
					if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict())))) {
						continue
					}
					if pyTruthy(func() interface{} {
						tmp11 := (pyEq(v_key, "max_age"))
						if !pyTruthy(tmp11) {
							return tmp11
						}
						tmp12 := pyUnaryOp("not", func() interface{} {
							tmp13 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_value, "value"), pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
							if !pyTruthy(tmp13) {
								return tmp13
							}
							tmp14 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
							if !pyTruthy(tmp14) {
								return tmp14
							}
							tmp15 := (pyCompare(int64(0), pyGetAttr(v_value, "value")) <= 0 && pyCompare(pyGetAttr(v_value, "value"), int64(604800)) <= 0)
							return tmp15
						}())
						return tmp12
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"max_age は0〜604800秒の整数にしてください（0は無期限）。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
					if pyTruthy(func() interface{} {
						tmp16 := (pyEq(v_key, "max_uses"))
						if !pyTruthy(tmp16) {
							return tmp16
						}
						tmp17 := pyUnaryOp("not", func() interface{} {
							tmp18 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_value, "value"), pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
							if !pyTruthy(tmp18) {
								return tmp18
							}
							tmp19 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
							if !pyTruthy(tmp19) {
								return tmp19
							}
							tmp20 := (pyCompare(int64(0), pyGetAttr(v_value, "value")) <= 0 && pyCompare(pyGetAttr(v_value, "value"), int64(100)) <= 0)
							return tmp20
						}())
						return tmp17
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"max_uses は0〜100の整数にしてください（0は無制限）。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
				}
			}
		}
		return "invite"
	}
	if pyTruthy((pyEq(v_name, "list_invites"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "(guild) か (channel)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "channel", "thread", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"list_invites は (guild) か (channel) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyEq(v_name, "create_webhook"))) {
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3)), "(channel, 名前)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp21 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "thread", "unknown")))
			if pyTruthy(tmp21) {
				return tmp21
			}
			tmp22 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp22
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"create_webhook は (channel, 名前) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
			v_webhook_name = pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(1)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp23 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_webhook_name}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_webhook_name}, pyKwDict())), int64(80)) <= 0))
				if pyTruthy(tmp23) {
					return tmp23
				}
				tmp24 := func() interface{} {
					tmp25 := (pyIn("discord", pyCall(pyGetAttr(v_webhook_name, "lower"), pyMakeArgs([]interface{}{}, pyKwDict()))))
					if pyTruthy(tmp25) {
						return tmp25
					}
					tmp26 := (pyIn("clyde", pyCall(pyGetAttr(v_webhook_name, "lower"), pyMakeArgs([]interface{}{}, pyKwDict()))))
					return tmp26
				}()
				return tmp24
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"Webhookの名前は1〜80文字で、discord / clyde を含められません。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(3)))) {
			_ = pyCall(v_check_record, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), pySetOf("reason")}, pyKwDict()))
		}
		return "webhook"
	}
	if pyTruthy((pyEq(v_name, "list_webhooks"))) {
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "(channel) か (guild)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "thread", "guild", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"list_webhooks は (channel) か (guild) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyIn(v_name, pySetOf("create_thread", "create_forum_post")))) {
		if pyTruthy((pyEq(v_name, "create_thread"))) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3)), "(channel, 名前)"}, pyKwDict()))
		} else {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(3), int64(4)), "(channel, 名前, 本文)"}, pyKwDict()))
		}
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp27 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "thread", "unknown")))
			if pyTruthy(tmp27) {
				return tmp27
			}
			tmp28 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp28
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は (channel, 名前) の形で書いてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp29 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp29) {
				return tmp29
			}
			tmp30 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(1)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(1)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict())), int64(100)) <= 0))
			return tmp30
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"スレッドの名前は1〜100文字にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_options_index = func() interface{} {
			if pyTruthy((pyEq(v_name, "create_thread"))) {
				return int64(2)
			}
			return int64(3)
		}()
		if pyTruthy(func() interface{} {
			tmp31 := (pyEq(v_name, "create_forum_post"))
			if !pyTruthy(tmp31) {
				return tmp31
			}
			tmp32 := (!pyIn(pyIndex(v_found, int64(2)), pySetOf("string", "unknown")))
			return tmp32
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"create_forum_post の本文は文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_private_value = false
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), v_options_index) > 0)) {
			v_allowed_keys = func() interface{} {
				if pyTruthy((pyEq(v_name, "create_thread"))) {
					return pySetOf("message", "private", "auto_archive_minutes", "slowmode", "invitable", "reason")
				}
				return pySetOf("tags", "auto_archive_minutes", "slowmode", "reason")
			}()
			_ = pyCall(v_check_record, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), v_options_index), v_allowed_keys}, pyKwDict()))
			v_record = pyIndex(pyGetAttr(v_expr, "args"), v_options_index)
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_record, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
				for _, tmp33 := range pyIter(pyGetAttr(v_record, "items")) {
					tmp34 := pyUnpack(tmp33, 2)
					v_key = tmp34[0]
					v_value = tmp34[1]
					if pyTruthy((pyEq(v_key, "private"))) {
						v_private_value = func() interface{} {
							if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
								return pyGetAttr(v_value, "value")
							}
							return nil
						}()
					}
					if pyTruthy((pyEq(v_key, "tags"))) {
						_ = pyCall(pyGetAttr(v_self, "_check_string_list_literal"), pyMakeArgs([]interface{}{v_key, v_value, pyGetAttr(v_expr, "line")}, pyKwDict()))
					}
					if pyTruthy(func() interface{} {
						tmp35 := (pyEq(v_key, "auto_archive_minutes"))
						if !pyTruthy(tmp35) {
							return tmp35
						}
						tmp36 := func() interface{} {
							tmp37 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
							if !pyTruthy(tmp37) {
								return tmp37
							}
							tmp38 := (!pyIn(pyGetAttr(v_value, "value"), g_commands_THREAD_AUTO_ARCHIVE_MINUTES))
							return tmp38
						}()
						return tmp36
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"auto_archive_minutes は60、1440、4320、10080のどれかにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
					if pyTruthy(func() interface{} {
						tmp39 := (pyEq(v_key, "slowmode"))
						if !pyTruthy(tmp39) {
							return tmp39
						}
						tmp40 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
						if !pyTruthy(tmp40) {
							return tmp40
						}
						tmp41 := pyUnaryOp("not", func() interface{} {
							tmp42 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
							if !pyTruthy(tmp42) {
								return tmp42
							}
							tmp43 := (pyCompare(int64(0), pyGetAttr(v_value, "value")) <= 0 && pyCompare(pyGetAttr(v_value, "value"), int64(21600)) <= 0)
							return tmp43
						}())
						return tmp41
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"slowmode は0〜21600秒の整数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
				}
			}
		}
		if pyTruthy(func() interface{} {
			tmp44 := (pyEq(v_name, "create_forum_post"))
			if pyTruthy(tmp44) {
				return tmp44
			}
			tmp45 := (pyIs(v_private_value, false))
			return tmp45
		}()) {
			_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		} else {
			if pyTruthy((pyIs(v_private_value, true))) {
				_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{"create_private_thread", v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
			} else {
				_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{"create_thread", v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{"create_private_thread", v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
			}
		}
		return "thread"
	}
	if pyTruthy((pyEq(v_name, "list_threads"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2)), "(guild) か (channel, 件数)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "channel", "thread", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"list_threads は (guild) か (channel) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(2)))) {
			_ = pyCall(v_check_limit, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pyIndex(v_found, int64(1)), int64(100)}, pyKwDict()))
		}
		return "list"
	}
	if pyTruthy((pyEq(v_name, "find_thread"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2)), "(guild, 名前かID)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp46 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))
			if pyTruthy(tmp46) {
				return tmp46
			}
			tmp47 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp47
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"find_thread は (guild, 名前かID) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "thread"
	}
	if pyTruthy((pyEq(v_name, "create_forum_tag"))) {
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3)), "(channel, 名前)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp48 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "unknown")))
			if pyTruthy(tmp48) {
				return tmp48
			}
			tmp49 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp49
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"create_forum_tag は (channel, 名前) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp50 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp50) {
				return tmp50
			}
			tmp51 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(1)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(1)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict())), int64(20)) <= 0))
			return tmp51
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"フォーラムタグの名前は1〜20文字にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(3)))) {
			_ = pyCall(v_check_record, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), pySetOf("emoji", "moderated", "reason")}, pyKwDict()))
		}
		return "forum_tag"
	}
	if pyTruthy((pyEq(v_name, "list_forum_tags"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "(channel)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"list_forum_tags は (channel) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyEq(v_name, "start_stage"))) {
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3)), "(channel, トピック)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp52 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "unknown")))
			if pyTruthy(tmp52) {
				return tmp52
			}
			tmp53 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp53
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"start_stage は (channel, トピック) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp54 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp54) {
				return tmp54
			}
			tmp55 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(1)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(1)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict())), int64(120)) <= 0))
			return tmp55
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ステージのトピックは1〜120文字にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(3)))) {
			_ = pyCall(v_check_record, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), pySetOf("privacy", "send_start_notification", "scheduled_event", "reason")}, pyKwDict()))
		}
		return "stage_instance"
	}
	if pyTruthy((pyEq(v_name, "stage_instance"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "(channel)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"stage_instance は (channel) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "stage_instance"
	}
	if pyTruthy((pyEq(v_name, "create_scheduled_event"))) {
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2)), "(名前, {start_at: 日時})"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"create_scheduled_event の名前は文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp56 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(0)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp56) {
				return tmp56
			}
			tmp57 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(0)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(0)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict())), int64(100)) <= 0))
			return tmp57
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"スケジュールイベントの名前は1〜100文字にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_record, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pySetOf("start_at", "end_at", "channel", "location", "description", "entity_type", "privacy", "image", "reason")}, pyKwDict()))
		v_record = pyIndex(pyGetAttr(v_expr, "args"), int64(1))
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_record, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
			v_keys = func() interface{} {
				out := &pySet{}
				var v__value interface{}
				_ = v__value
				var v_key interface{}
				_ = v_key
				for _, tmp1 := range pyIter(pyGetAttr(v_record, "items")) {
					tmp2 := pyUnpack(tmp1, 2)
					v_key = tmp2[0]
					v__value = tmp2[1]
					out.add(v_key)
				}
				return out
			}()
			if pyTruthy((!pyIn("start_at", v_keys))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"create_scheduled_event には start_at が必要です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			for _, tmp58 := range pyIter(pyGetAttr(v_record, "items")) {
				tmp59 := pyUnpack(tmp58, 2)
				v_key = tmp59[0]
				v_value = tmp59[1]
				if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict())))) {
					continue
				}
				v_text = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict()))
				if pyTruthy((pyIn(v_key, pySetOf("start_at", "end_at")))) {
					_ = pyCall(pyGetAttr(v_self, "_check_datetime_text"), pyMakeArgs([]interface{}{v_text, pyGetAttr(v_expr, "line"), v_key}, pyKwDict()))
				}
				if pyTruthy(func() interface{} {
					tmp60 := (pyEq(v_key, "entity_type"))
					if !pyTruthy(tmp60) {
						return tmp60
					}
					tmp61 := (!pyIn(v_text, g_commands_SCHEDULED_EVENT_ENTITY_TYPES))
					return tmp61
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"entity_type は voice、stage_instance、external のどれかにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
				if pyTruthy(func() interface{} {
					tmp62 := (pyEq(v_key, "privacy"))
					if !pyTruthy(tmp62) {
						return tmp62
					}
					tmp63 := (!pyIn(v_text, g_commands_SCHEDULED_EVENT_PRIVACY_LEVELS))
					return tmp63
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"privacy は guild_only にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
				if pyTruthy(func() interface{} {
					tmp64 := (pyEq(v_key, "description"))
					if !pyTruthy(tmp64) {
						return tmp64
					}
					tmp65 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(1000)) > 0)
					return tmp65
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"description は1000文字以内にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
				if pyTruthy(func() interface{} {
					tmp66 := (pyEq(v_key, "location"))
					if !pyTruthy(tmp66) {
						return tmp66
					}
					tmp67 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(100)) > 0)
					return tmp67
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"location は100文字以内にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
				if pyTruthy((pyEq(v_key, "image"))) {
					_ = pyCall(pyGetAttr(v_self, "_check_asset_path"), pyMakeArgs([]interface{}{v_text, pyGetAttr(v_expr, "line"), v_key, pySetOf(".png", ".jpg", ".jpeg", ".gif", ".webp")}, pyKwDict()))
				}
			}
		}
		return "scheduled_event"
	}
	if pyTruthy((pyEq(v_name, "list_scheduled_events"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "(guild)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"list_scheduled_events は (guild) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyEq(v_name, "find_scheduled_event"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2)), "(guild, 名前かID)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp68 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))
			if pyTruthy(tmp68) {
				return tmp68
			}
			tmp69 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp69
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"find_scheduled_event は (guild, 名前かID) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "scheduled_event"
	}
	if pyTruthy((pyEq(v_name, "fetch_audit_logs"))) {
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3)), "(guild, 件数)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"fetch_audit_logs は (guild, 件数) の形で書いてください。件数は必須です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_limit, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pyIndex(v_found, int64(1)), int64(100)}, pyKwDict()))
		if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(3)))) {
			_ = pyCall(v_check_record, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), pySetOf("action", "user", "before", "after", "oldest_first")}, pyKwDict()))
			v_record = pyIndex(pyGetAttr(v_expr, "args"), int64(2))
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_record, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
				for _, tmp70 := range pyIter(pyGetAttr(v_record, "items")) {
					tmp71 := pyUnpack(tmp70, 2)
					v_key = tmp71[0]
					v_value = tmp71[1]
					if pyTruthy(func() interface{} {
						tmp72 := (pyEq(v_key, "action"))
						if !pyTruthy(tmp72) {
							return tmp72
						}
						tmp73 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
						if !pyTruthy(tmp73) {
							return tmp73
						}
						tmp74 := (!pyIn(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict())), g_commands_AUDIT_LOG_ACTIONS))
						return tmp74
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", ("知らない監査ログの操作 " + pyStr(pyGetAttr(v_value, "value")) + " です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyGetAttr(v_value, "value"), g_commands_AUDIT_LOG_ACTIONS}, pyKwDict()))), pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
				}
			}
		}
		return "list"
	}
	if pyTruthy((pyEq(v_name, "create_automod_rule"))) {
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2)), "(名前, {keywords: [...]})"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"create_automod_rule の名前は文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp75 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(0)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp75) {
				return tmp75
			}
			tmp76 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(0)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(0)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict())), int64(100)) <= 0))
			return tmp76
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"AutoModルールの名前は1〜100文字にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_record, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pySetOf("trigger_type", "event_type", "keywords", "regex_patterns", "presets", "allow_list", "mention_limit", "mention_raid_protection", "actions", "alert_channel", "timeout_minutes", "custom_message", "enabled", "exempt_roles", "exempt_channels", "reason")}, pyKwDict()))
		v_record = pyIndex(pyGetAttr(v_expr, "args"), int64(1))
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_record, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
			for _, tmp77 := range pyIter(pyGetAttr(v_record, "items")) {
				tmp78 := pyUnpack(tmp77, 2)
				v_key = tmp78[0]
				v_value = tmp78[1]
				if pyTruthy((pyIn(v_key, pySetOf("keywords", "regex_patterns", "presets", "allow_list", "actions")))) {
					_ = pyCall(pyGetAttr(v_self, "_check_string_list_literal"), pyMakeArgs([]interface{}{v_key, v_value, pyGetAttr(v_expr, "line")}, pyKwDict()))
				}
				if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
					v_text = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict()))
					if pyTruthy(func() interface{} {
						tmp79 := (pyEq(v_key, "trigger_type"))
						if !pyTruthy(tmp79) {
							return tmp79
						}
						tmp80 := (!pyIn(v_text, g_commands_AUTOMOD_TRIGGER_TYPES))
						return tmp80
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", "trigger_type は ", pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{g_commands_AUTOMOD_TRIGGER_TYPES}, pyKwDict()))}, pyKwDict()))), " のどれかにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
					if pyTruthy(func() interface{} {
						tmp81 := (pyEq(v_key, "event_type"))
						if !pyTruthy(tmp81) {
							return tmp81
						}
						tmp82 := (!pyIn(v_text, g_commands_AUTOMOD_EVENT_TYPES))
						return tmp82
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"event_type は message_send か member_update にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
					if pyTruthy(func() interface{} {
						tmp83 := (pyEq(v_key, "custom_message"))
						if !pyTruthy(tmp83) {
							return tmp83
						}
						tmp84 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict())), int64(150)) > 0)
						return tmp84
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"custom_message は150文字以内にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
					if pyTruthy(func() interface{} {
						tmp85 := (pyEq(v_key, "mention_limit"))
						if !pyTruthy(tmp85) {
							return tmp85
						}
						tmp86 := pyUnaryOp("not", func() interface{} {
							tmp87 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
							if !pyTruthy(tmp87) {
								return tmp87
							}
							tmp88 := (pyCompare(int64(1), pyGetAttr(v_value, "value")) <= 0 && pyCompare(pyGetAttr(v_value, "value"), int64(50)) <= 0)
							return tmp88
						}())
						return tmp86
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"mention_limit は1〜50の整数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
					if pyTruthy(func() interface{} {
						tmp89 := (pyEq(v_key, "timeout_minutes"))
						if !pyTruthy(tmp89) {
							return tmp89
						}
						tmp90 := pyUnaryOp("not", func() interface{} {
							tmp91 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
							if !pyTruthy(tmp91) {
								return tmp91
							}
							tmp92 := (pyCompare(int64(1), pyGetAttr(v_value, "value")) <= 0 && pyCompare(pyGetAttr(v_value, "value"), int64(40320)) <= 0)
							return tmp92
						}())
						return tmp90
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"timeout_minutes は1〜40320の整数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
				}
			}
		}
		return "automod_rule"
	}
	if pyTruthy((pyEq(v_name, "list_automod_rules"))) {
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "(guild)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"list_automod_rules は (guild) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyIn(v_name, pySetOf("create_emoji", "create_sticker", "create_soundboard_sound")))) {
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3)), "(名前, ファイルの相対パス)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp93 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))
			if pyTruthy(tmp93) {
				return tmp93
			}
			tmp94 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp94
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は (名前, ファイルの相対パス) の形で書いてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(0)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
			v_label = pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(0)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp95 := (pyEq(v_name, "create_emoji"))
				if !pyTruthy(tmp95) {
					return tmp95
				}
				tmp96 := pyUnaryOp("not", func() interface{} {
					tmp97 := (pyCompare(int64(2), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_label}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_label}, pyKwDict())), int64(32)) <= 0)
					if !pyTruthy(tmp97) {
						return tmp97
					}
					tmp98 := pyCall(pyGetAttr(pyCall(pyGetAttr(v_label, "replace"), pyMakeArgs([]interface{}{"_", ""}, pyKwDict())), "isalnum"), pyMakeArgs([]interface{}{}, pyKwDict()))
					return tmp98
				}())
				return tmp96
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"絵文字の名前は英数字と _ で2〜32文字にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy(func() interface{} {
				tmp99 := (!pyEq(v_name, "create_emoji"))
				if !pyTruthy(tmp99) {
					return tmp99
				}
				tmp100 := pyUnaryOp("not", (pyCompare(int64(2), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_label}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_label}, pyKwDict())), int64(32)) <= 0))
				return tmp100
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の名前は2〜32文字にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
			v_extensions = func() interface{} {
				if pyTruthy((pyEq(v_name, "create_emoji"))) {
					return pySetOf(".png", ".jpg", ".jpeg", ".gif")
				}
				return func() interface{} {
					if pyTruthy((pyEq(v_name, "create_sticker"))) {
						return pySetOf(".png", ".apng", ".gif", ".json")
					}
					return pySetOf(".mp3", ".ogg")
				}()
			}()
			_ = pyCall(pyGetAttr(v_self, "_check_asset_path"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(1)), "value")}, pyKwDict())), pyGetAttr(v_expr, "line"), v_name, v_extensions}, pyKwDict()))
		}
		if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(3)))) {
			v_allowed_keys = pyIndex(pyDictOf("create_emoji", pySetOf("roles", "reason"), "create_sticker", pySetOf("description", "emoji", "reason"), "create_soundboard_sound", pySetOf("volume", "emoji", "reason")), v_name)
			_ = pyCall(v_check_record, pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), v_allowed_keys}, pyKwDict()))
			v_record = pyIndex(pyGetAttr(v_expr, "args"), int64(2))
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_record, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
				for _, tmp101 := range pyIter(pyGetAttr(v_record, "items")) {
					tmp102 := pyUnpack(tmp101, 2)
					v_key = tmp102[0]
					v_value = tmp102[1]
					if pyTruthy(func() interface{} {
						tmp103 := (pyEq(v_key, "volume"))
						if !pyTruthy(tmp103) {
							return tmp103
						}
						tmp104 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
						if !pyTruthy(tmp104) {
							return tmp104
						}
						tmp105 := pyUnaryOp("not", (pyCompare(int64(0), pyGetAttr(v_value, "value")) <= 0 && pyCompare(pyGetAttr(v_value, "value"), int64(1)) <= 0))
						return tmp105
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"volume は0〜1にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
					if pyTruthy(func() interface{} {
						tmp106 := (pyEq(v_key, "description"))
						if !pyTruthy(tmp106) {
							return tmp106
						}
						tmp107 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
						if !pyTruthy(tmp107) {
							return tmp107
						}
						tmp108 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict()))}, pyKwDict())), int64(100)) > 0)
						return tmp108
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"description は100文字以内にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
				}
			}
		}
		return pyIndex(pyDictOf("create_emoji", "emoji", "create_sticker", "sticker", "create_soundboard_sound", "soundboard_sound"), v_name)
	}
	if pyTruthy((pyIn(v_name, pySetOf("list_emojis", "list_stickers", "list_soundboard_sounds")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "(guild)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は (guild) の形で書いてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyIn(v_name, pySetOf("find_emoji", "find_sticker", "find_soundboard_sound")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2)), "(guild, 名前かID)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp109 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("guild", "unknown")))
			if pyTruthy(tmp109) {
				return tmp109
			}
			tmp110 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp110
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は (guild, 名前かID) の形で書いてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return pyIndex(pyDictOf("find_emoji", "emoji", "find_sticker", "sticker", "find_soundboard_sound", "soundboard_sound"), v_name)
	}
	_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{v_name, v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
	_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2), int64(3)), "(名前) など"}, pyKwDict()))
	v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の名前は文字列にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp111 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(0)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
		if !pyTruthy(tmp111) {
			return tmp111
		}
		tmp112 := pyUnaryOp("not", (pyCompare(int64(1), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(0)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))) <= 0 && pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(0)), "value")}, pyKwDict())), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict())), int64(100)) <= 0))
		return tmp112
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の名前は1〜100文字にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	v_options_arg = nil
	if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(2)) >= 0)) {
		v_second = pyIndex(pyGetAttr(v_expr, "args"), int64(1))
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_second, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
			v_options_arg = v_second
		} else {
			if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の2番目は文字列かオプションのレコードにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			} else {
				if pyTruthy(func() interface{} {
					tmp113 := (pyEq(v_name, "create_channel"))
					if !pyTruthy(tmp113) {
						return tmp113
					}
					tmp114 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_second, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
					if !pyTruthy(tmp114) {
						return tmp114
					}
					tmp115 := (!pyIn(pyGetAttr(v_second, "value"), pySetOf("text", "voice", "category", "news", "stage_voice", "forum", "media")))
					return tmp115
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"チャンネルの種類は text、voice、category、news、stage_voice、forum、media のどれかです。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				} else {
					if pyTruthy(func() interface{} {
						tmp116 := (pyEq(v_name, "create_role"))
						if !pyTruthy(tmp116) {
							return tmp116
						}
						tmp117 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_second, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
						if !pyTruthy(tmp117) {
							return tmp117
						}
						tmp118 := pyGetAttr(v_second, "value")
						if !pyTruthy(tmp118) {
							return tmp118
						}
						tmp119 := pyUnaryOp("not", pyCall(pyGetAttr(&pyModule{name: "re"}, "fullmatch"), pyMakeArgs([]interface{}{"#[0-9A-Fa-f]{6}", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_second, "value")}, pyKwDict()))}, pyKwDict())))
						return tmp119
					}()) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"color は #RRGGBB の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
				}
			}
		}
	}
	if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(3)))) {
		if pyTruthy((!pyIs(v_options_arg, nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " のオプションは1つだけ書けます。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_options_arg = pyIndex(pyGetAttr(v_expr, "args"), int64(2))
	}
	if pyTruthy((!pyIs(v_options_arg, nil))) {
		if pyTruthy((pyEq(v_name, "create_channel"))) {
			_ = pyCall(v_check_record, pyMakeArgs([]interface{}{v_options_arg, pySetOf("category", "topic", "position", "slowmode", "nsfw", "reason", "bitrate", "user_limit", "default_sort_order", "default_layout", "require_tag", "default_thread_slowmode", "default_reaction_emoji")}, pyKwDict()))
		} else {
			_ = pyCall(v_check_record, pyMakeArgs([]interface{}{v_options_arg, pySetOf("color", "permissions", "hoist", "mentionable", "position", "reason")}, pyKwDict()))
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_options_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
				for _, tmp120 := range pyIter(pyGetAttr(v_options_arg, "items")) {
					tmp121 := pyUnpack(tmp120, 2)
					v_key = tmp121[0]
					v_value = tmp121[1]
					if pyTruthy((pyEq(v_key, "permissions"))) {
						_ = pyCall(pyGetAttr(v_self, "_check_permission_list"), pyMakeArgs([]interface{}{v_value, v_scope, v_context, v_permissions, v_guild_only, pyGetAttr(v_expr, "line"), "permissions"}, pyKwDict()))
					}
				}
			}
		}
	}
	return func() interface{} {
		if pyTruthy((pyEq(v_name, "create_role"))) {
			return "role"
		}
		return "channel"
	}()
}

func fn_checker_Checker__check_builtin(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_name := pyPos(args, 1, "name", pyMissing)
	_ = v_name
	v_expr := pyPos(args, 2, "expr", pyMissing)
	_ = v_expr
	v_scope := pyPos(args, 3, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 4, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 5, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 6, "guild_only", pyMissing)
	_ = v_guild_only
	var v__value interface{}
	_ = v__value
	var v_allowed interface{}
	_ = v_allowed
	var v_bot interface{}
	_ = v_bot
	var v_counts interface{}
	_ = v_counts
	var v_decl interface{}
	_ = v_decl
	var v_declared interface{}
	_ = v_declared
	var v_default_type interface{}
	_ = v_default_type
	var v_delay interface{}
	_ = v_delay
	var v_env_name interface{}
	_ = v_env_name
	var v_field_decl interface{}
	_ = v_field_decl
	var v_field_name interface{}
	_ = v_field_name
	var v_found interface{}
	_ = v_found
	var v_high interface{}
	_ = v_high
	var v_history_name interface{}
	_ = v_history_name
	var v_key interface{}
	_ = v_key
	var v_known interface{}
	_ = v_known
	var v_literal interface{}
	_ = v_literal
	var v_low interface{}
	_ = v_low
	var v_name_arg interface{}
	_ = v_name_arg
	var v_options interface{}
	_ = v_options
	var v_override interface{}
	_ = v_override
	var v_problem interface{}
	_ = v_problem
	var v_reminder_name interface{}
	_ = v_reminder_name
	var v_require interface{}
	_ = v_require
	var v_scope_name interface{}
	_ = v_scope_name
	var v_types interface{}
	_ = v_types
	var v_tz_index interface{}
	_ = v_tz_index
	var v_tz_value interface{}
	_ = v_tz_value
	var v_value interface{}
	_ = v_value
	var v_value_type interface{}
	_ = v_value_type
	v_types = &pyFunc{name: "types", fn: func(args *pyArgs) interface{} {
		return func() interface{} {
			out := &pyList{}
			var v_arg interface{}
			_ = v_arg
			for _, tmp1 := range pyIter(pyGetAttr(v_expr, "args")) {
				v_arg = tmp1
				out.items = append(out.items, pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_arg, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict())))
			}
			return out
		}()
	}}
	v_require = &pyFunc{name: "require", fn: func(args *pyArgs) interface{} {
		v_counts := pyPos(args, 0, "counts", pyMissing)
		_ = v_counts
		if pyTruthy((!pyIn(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), v_counts))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の引数の数が正しくありません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return nil
	}}
	v_literal = &pyFunc{name: "literal", fn: func(args *pyArgs) interface{} {
		v_index := pyPos(args, 0, "index", pyMissing)
		_ = v_index
		var v_arg interface{}
		_ = v_arg
		v_arg = pyIndex(pyGetAttr(v_expr, "args"), v_index)
		return func() interface{} {
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
				return pyGetAttr(v_arg, "value")
			}
			return nil
		}()
	}}
	if pyTruthy((pyIn(v_name, pySetOf("session_set", "session_get", "session_exists", "session_delete", "session_keys")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pyCall(pyGetAttr(pyDictOf("session_set", pySetOf(int64(2), int64(3)), "session_get", pySetOf(int64(1), int64(2)), "session_keys", pySetOf(int64(0), int64(1))), "get"), pyMakeArgs([]interface{}{v_name, pySetOf(int64(1))}, pyKwDict()))}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp1 := (!pyEq(v_name, "session_keys"))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))
			return tmp2
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " のキーは文字列にしてください（例: \"panel:\" + sent.id）。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp3 := (pyEq(v_name, "session_keys"))
			if !pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := v_found
			if !pyTruthy(tmp4) {
				return tmp4
			}
			tmp5 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))
			return tmp5
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"session_keys の接頭辞は文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp6 := (pyEq(v_name, "session_set"))
			if !pyTruthy(tmp6) {
				return tmp6
			}
			tmp7 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(2)) > 0)
			return tmp7
		}()) {
			v_options = pyIndex(pyGetAttr(v_expr, "args"), int64(2))
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_options, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
				for _, tmp8 := range pyIter(pyGetAttr(v_options, "items")) {
					tmp9 := pyUnpack(tmp8, 2)
					v_key = tmp9[0]
					v__value = tmp9[1]
					if pyTruthy((!pyEq(v_key, "ttl_seconds"))) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"session_set のオプションは ttl_seconds だけ書けます。", pyGetAttr(v_expr, "line")}, pyKwDict())))
					}
				}
			}
		}
		if pyTruthy((pyIn(v_name, pySetOf("session_exists", "session_delete")))) {
			return "boolean"
		}
		if pyTruthy((pyEq(v_name, "session_keys"))) {
			return "list"
		}
		return "unknown"
	}
	if pyTruthy((pyIn(v_name, pySetOf("invite_join", "invite_leave", "invite_snapshot", "invite_stats", "invite_stats_for")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pyIndex(pyDictOf("invite_join", pySetOf(int64(0), int64(1)), "invite_leave", pySetOf(int64(0), int64(1)), "invite_snapshot", pySetOf(int64(0)), "invite_stats", pySetOf(int64(0)), "invite_stats_for", pySetOf(int64(1))), v_name)}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp10 := (pyIn(v_name, pySetOf("invite_join", "invite_leave")))
			if !pyTruthy(tmp10) {
				return tmp10
			}
			tmp11 := v_found
			if !pyTruthy(tmp11) {
				return tmp11
			}
			tmp12 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("member", "user", "unknown")))
			return tmp12
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の引数はメンバーにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_name, pySetOf("invite_join", "invite_leave")))) {
			_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{"list_invites", v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		}
		if pyTruthy(func() interface{} {
			tmp13 := (!pyIn(v_context, g_checker_GUILD_CONTEXTS))
			if !pyTruthy(tmp13) {
				return tmp13
			}
			tmp14 := pyUnaryOp("not", v_guild_only)
			return tmp14
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " はサーバー内だけの操作です。guild_only を宣言してください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return func() interface{} {
			if pyTruthy((pyEq(v_name, "invite_stats"))) {
				return "list"
			}
			return "record"
		}()
	}
	if pyTruthy((pyEq(v_name, "tts_speakers"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(0))}, pyKwDict()))
		return "list"
	}
	if pyTruthy((pyEq(v_name, "run_external"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2), int64(3))}, pyKwDict()))
		v_name_arg = pyIndex(pyGetAttr(v_expr, "args"), int64(0))
		if pyTruthy(pyUnaryOp("not", func() interface{} {
			tmp15 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_name_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp15) {
				return tmp15
			}
			tmp16 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_name_arg, "value"), &pyType{name: "str"}}, pyKwDict()))
			return tmp16
		}())) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"run_external の1番目は外部コマンド名の固定文字列にしてください（例: run_external(\"frame\", [\"--help\"])）。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_bot = pyGetAttr(pyGetAttr(v_self, "program"), "bot")
		v_declared = func() interface{} {
			out := &pySet{}
			var v_entry interface{}
			_ = v_entry
			for _, tmp1 := range pyIter(func() interface{} {
				if pyTruthy(v_bot) {
					return pyGetAttr(v_bot, "external_commands")
				}
				return pyListOf()
			}()) {
				v_entry = tmp1
				out.add(pyGetAttr(v_entry, "name"))
			}
			return out
		}()
		if pyTruthy((!pyIn(pyGetAttr(v_name_arg, "value"), v_declared))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("外部コマンド "+pyStr(pyGetAttr(v_name_arg, "value"))+" は bot 宣言の external_commands で許可されていません。明示opt-inが必要です（例: external_commands { allow \""), pyGetAttr(v_name_arg, "value")), "\" command \"/path/to/command\" }）。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp17 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_found}, pyKwDict())), int64(1)) > 0)
			if !pyTruthy(tmp17) {
				return tmp17
			}
			tmp18 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("list", "unknown")))
			return tmp18
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"run_external の2番目は引数のリストにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp19 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(2)) > 0)
			if !pyTruthy(tmp19) {
				return tmp19
			}
			tmp20 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))
			return tmp20
		}()) {
			for _, tmp21 := range pyIter(pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(2)), "items")) {
				tmp22 := pyUnpack(tmp21, 2)
				v_key = tmp22[0]
				v__value = tmp22[1]
				if pyTruthy((!pyIn(v_key, pySetOf("input", "timeout_seconds")))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"run_external のオプションは input と timeout_seconds だけ書けます。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
			}
		}
		return "record"
	}
	if pyTruthy((pyIn(v_name, pySetOf("env_set", "env_clear", "env_list_add", "env_list_remove", "env_list_reset")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{func() interface{} {
			if pyTruthy((pyIn(v_name, pySetOf("env_set", "env_list_add", "env_list_remove")))) {
				return pySetOf(int64(2))
			}
			return pySetOf(int64(1))
		}()}, pyKwDict()))
		v_name_arg = pyIndex(pyGetAttr(v_expr, "args"), int64(0))
		if pyTruthy(pyUnaryOp("not", func() interface{} {
			tmp23 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_name_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp23) {
				return tmp23
			}
			tmp24 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_name_arg, "value"), &pyType{name: "str"}}, pyKwDict()))
			return tmp24
		}())) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", (pyStr(v_name)+" の1番目は環境変数名の固定文字列にしてください（例: "+pyStr(v_name)+"(\"ALLOWED_GUILD_IDS\""), func() interface{} {
				if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(1)) > 0)) {
					return ", guild.id"
				}
				return ""
			}()), ")）。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_env_name = pyGetAttr(v_name_arg, "value")
		v_problem = fn_env_config_env_name_problem(pyMakeArgs([]interface{}{v_env_name}, pyKwDict()))
		if pyTruthy((!pyIs(v_problem, nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{v_problem, pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_bot = pyGetAttr(pyGetAttr(v_self, "program"), "bot")
		v_allowed = func() interface{} {
			if pyTruthy(v_bot) {
				return pyCall(&pyType{name: "list"}, pyMakeArgs([]interface{}{pyGetAttr(v_bot, "env_allow")}, pyKwDict()))
			}
			return pyListOf()
		}()
		if pyTruthy((!pyIn(v_env_name, v_allowed))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("環境変数 " + pyStr(v_env_name) + " は bot 宣言の env allow にありません。bot 宣言へ env { allow \"" + pyStr(v_env_name) + "\" } のように許可してください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_override = func() interface{} {
			if pyTruthy(v_bot) {
				return pyCall(&pyType{name: "list"}, pyMakeArgs([]interface{}{pyGetAttr(v_bot, "env_override")}, pyKwDict()))
			}
			return pyListOf()
		}()
		if pyTruthy((!pyIn(v_env_name, v_override))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("環境変数 " + pyStr(v_env_name) + " は上書きが許可されていません。bot 宣言へ env { allow \"" + pyStr(v_env_name) + "\" override \"" + pyStr(v_env_name) + "\" } のように明示してください（既定では環境変数は読み取り専用です）。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(1)) > 0)) {
			v_value_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
			if pyTruthy((!pyIn(v_value_type, pySetOf("string", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の2番目は文字列にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		return func() interface{} {
			if pyTruthy((pyIn(v_name, pySetOf("env_set", "env_clear")))) {
				return "string"
			}
			return "list"
		}()
	}
	if pyTruthy((pyIn(v_name, pySetOf("env", "env_list")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2))}, pyKwDict()))
		v_name_arg = pyIndex(pyGetAttr(v_expr, "args"), int64(0))
		if pyTruthy(pyUnaryOp("not", func() interface{} {
			tmp25 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_name_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp25) {
				return tmp25
			}
			tmp26 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_name_arg, "value"), &pyType{name: "str"}}, pyKwDict()))
			return tmp26
		}())) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の1番目は環境変数名の固定文字列にしてください（例: " + pyStr(v_name) + "(\"ALLOWED_GUILD_IDS\")）。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_env_name = pyGetAttr(v_name_arg, "value")
		v_problem = fn_env_config_env_name_problem(pyMakeArgs([]interface{}{v_env_name}, pyKwDict()))
		if pyTruthy((!pyIs(v_problem, nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{v_problem, pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_bot = pyGetAttr(pyGetAttr(v_self, "program"), "bot")
		v_allowed = func() interface{} {
			if pyTruthy(v_bot) {
				return pyCall(&pyType{name: "list"}, pyMakeArgs([]interface{}{pyGetAttr(v_bot, "env_allow")}, pyKwDict()))
			}
			return pyListOf()
		}()
		if pyTruthy((!pyIn(v_env_name, v_allowed))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("環境変数 " + pyStr(v_env_name) + " は bot 宣言の env allow にありません。bot 宣言へ env { allow \"" + pyStr(v_env_name) + "\" } のように許可してください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(1)) > 0)) {
			v_default_type = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
			if pyTruthy((!pyIn(v_default_type, pySetOf("string", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の2番目（未設定時の値）は文字列にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		return func() interface{} {
			if pyTruthy((pyEq(v_name, "env"))) {
				return "string"
			}
			return "list"
		}()
	}
	if pyTruthy((pyEq(v_name, "random_int"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2))}, pyKwDict()))
		if pyTruthy(pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
			out := &pyList{}
			var v_t interface{}
			_ = v_t
			for _, tmp1 := range pyIter(pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))) {
				v_t = tmp1
				out.items = append(out.items, (!pyIn(v_t, pySetOf("number", "unknown"))))
			}
			return out
		}()}, pyKwDict()))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"random_int の引数は整数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		tmp27 := pyTupleOf(pyCall(v_literal, pyMakeArgs([]interface{}{int64(0)}, pyKwDict())), pyCall(v_literal, pyMakeArgs([]interface{}{int64(1)}, pyKwDict())))
		tmp28 := pyUnpack(tmp27, 2)
		v_low = tmp28[0]
		v_high = tmp28[1]
		if pyTruthy(func() interface{} {
			tmp29 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_low, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
			if !pyTruthy(tmp29) {
				return tmp29
			}
			tmp30 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_high, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
			if !pyTruthy(tmp30) {
				return tmp30
			}
			tmp31 := (pyCompare(v_low, v_high) > 0)
			return tmp31
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"random_int は小さい順に書いてください（例: random_int(1, 6)）。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "number"
	}
	if pyTruthy((pyEq(v_name, "random_number"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(0), int64(2))}, pyKwDict()))
		if pyTruthy(pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
			out := &pyList{}
			var v_t interface{}
			_ = v_t
			for _, tmp1 := range pyIter(pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))) {
				v_t = tmp1
				out.items = append(out.items, (!pyIn(v_t, pySetOf("number", "unknown"))))
			}
			return out
		}()}, pyKwDict()))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"random_number の引数は数値にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "number"
	}
	if pyTruthy((pyEq(v_name, "chance"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1))}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict())), int64(0)), pySetOf("number", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"chance は0〜1の割合で書いてください（例: chance(0.05)）。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_value = pyCall(v_literal, pyMakeArgs([]interface{}{int64(0)}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp32 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
			if !pyTruthy(tmp32) {
				return tmp32
			}
			tmp33 := pyUnaryOp("not", (pyCompare(int64(0), v_value) <= 0 && pyCompare(v_value, int64(1)) <= 0))
			return tmp33
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"chance は0〜1の割合で書いてください（例: chance(0.05)）。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "boolean"
	}
	if pyTruthy((pyIn(v_name, pySetOf("choice", "random_choice", "shuffle", "first", "last")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1))}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict())), int64(0)), pySetOf("list", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の引数はリストにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(v_name, "shuffle"))) {
			return "list"
		}
		return "unknown"
	}
	if pyTruthy((pyEq(v_name, "count"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1))}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict())), int64(0)), pySetOf("list", "string", "record", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"count の引数はリスト・文字列・レコードにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "number"
	}
	if pyTruthy((pyIn(v_name, pySetOf("append", "push")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2))}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict())), int64(0)), pySetOf("list", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の1番目はリストにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyEq(v_name, "join"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2))}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("list", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"join の1番目はリストにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp34 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_found}, pyKwDict())), int64(1)) > 0)
			if !pyTruthy(tmp34) {
				return tmp34
			}
			tmp35 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp35
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"join の区切りは文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "string"
	}
	if pyTruthy((pyEq(v_name, "sum"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1))}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict())), int64(0)), pySetOf("list", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sum の引数はリストにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "number"
	}
	if pyTruthy((pyEq(v_name, "keys"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1))}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict())), int64(0)), pySetOf("record", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"keys の引数はレコードにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyIn(v_name, pySetOf("store_entries", "store_sum", "store_count", "top_members")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2))}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((pyEq(v_name, "top_members"))) {
			if pyTruthy((!pyIn("member", pyGetAttr(v_self, "store_decls")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"top_members を使うには store member の宣言が必要です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"top_members の1番目は項目名の文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("number", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"top_members の2番目は件数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			v_field_name = pyCall(v_literal, pyMakeArgs([]interface{}{int64(0)}, pyKwDict()))
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_field_name, &pyType{name: "str"}}, pyKwDict()))) {
				v_decl = pyIndex(pyGetAttr(v_self, "store_decls"), "member")
				v_field_decl = pyCall(pyBuiltinValue("next"), pyMakeArgs([]interface{}{func() interface{} {
					out := &pyList{}
					var v_f interface{}
					_ = v_f
					for _, tmp1 := range pyIter(pyGetAttr(v_decl, "fields")) {
						v_f = tmp1
						if !pyTruthy((pyEq(pyGetAttr(v_f, "name"), v_field_name))) {
							continue
						}
						out.items = append(out.items, v_f)
					}
					return out
				}(), nil}, pyKwDict()))
				if pyTruthy((pyIs(v_field_decl, nil))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", ("member_store に項目 "+pyStr(v_field_name)+" がありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_field_name, func() interface{} {
						out := &pyList{}
						var v_f interface{}
						_ = v_f
						for _, tmp1 := range pyIter(pyGetAttr(v_decl, "fields")) {
							v_f = tmp1
							out.items = append(out.items, pyGetAttr(v_f, "name"))
						}
						return out
					}()}, pyKwDict()))), "使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{func() interface{} {
						out := &pyList{}
						var v_f interface{}
						_ = v_f
						for _, tmp1 := range pyIter(pyGetAttr(v_decl, "fields")) {
							v_f = tmp1
							out.items = append(out.items, pyGetAttr(v_f, "name"))
						}
						return out
					}()}, pyKwDict()))), " です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
				if pyTruthy((!pyEq(pyGetAttr(v_field_decl, "type_name"), "number"))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"top_members は数値の項目だけに使えます。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
			}
			if pyTruthy(func() interface{} {
				tmp36 := (!pyIn(v_context, g_checker_GUILD_CONTEXTS))
				if !pyTruthy(tmp36) {
					return tmp36
				}
				tmp37 := pyUnaryOp("not", v_guild_only)
				return tmp37
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"top_members はサーバー内だけの操作です。guild_only を宣言してください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "list"
		}
		v_scope_name = pyCall(v_literal, pyMakeArgs([]interface{}{int64(0)}, pyKwDict()))
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_scope_name, &pyType{name: "str"}}, pyKwDict()))) {
			if pyTruthy((!pyIn(v_scope_name, pySetOf("guild", "member", "global")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"store の範囲は guild、member、global のどれかです。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy((!pyIn(v_scope_name, pyGetAttr(v_self, "store_decls")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("store " + pyStr(v_scope_name) + " の宣言が必要です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			v_field_name = pyCall(v_literal, pyMakeArgs([]interface{}{int64(1)}, pyKwDict()))
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_field_name, &pyType{name: "str"}}, pyKwDict()))) {
				v_decl = pyIndex(pyGetAttr(v_self, "store_decls"), v_scope_name)
				v_field_decl = pyCall(pyBuiltinValue("next"), pyMakeArgs([]interface{}{func() interface{} {
					out := &pyList{}
					var v_f interface{}
					_ = v_f
					for _, tmp1 := range pyIter(pyGetAttr(v_decl, "fields")) {
						v_f = tmp1
						if !pyTruthy((pyEq(pyGetAttr(v_f, "name"), v_field_name))) {
							continue
						}
						out.items = append(out.items, v_f)
					}
					return out
				}(), nil}, pyKwDict()))
				if pyTruthy((pyIs(v_field_decl, nil))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", (pyStr(v_scope_name)+"_store に項目 "+pyStr(v_field_name)+" がありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_field_name, func() interface{} {
						out := &pyList{}
						var v_f interface{}
						_ = v_f
						for _, tmp1 := range pyIter(pyGetAttr(v_decl, "fields")) {
							v_f = tmp1
							out.items = append(out.items, pyGetAttr(v_f, "name"))
						}
						return out
					}()}, pyKwDict()))), "使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{func() interface{} {
						out := &pyList{}
						var v_f interface{}
						_ = v_f
						for _, tmp1 := range pyIter(pyGetAttr(v_decl, "fields")) {
							v_f = tmp1
							out.items = append(out.items, pyGetAttr(v_f, "name"))
						}
						return out
					}()}, pyKwDict()))), " です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
				if pyTruthy(func() interface{} {
					tmp38 := (pyEq(v_name, "store_sum"))
					if !pyTruthy(tmp38) {
						return tmp38
					}
					tmp39 := (!pyEq(pyGetAttr(v_field_decl, "type_name"), "number"))
					return tmp39
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"store_sum は数値の項目だけに使えます。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
			}
		}
		return func() interface{} {
			if pyTruthy((pyEq(v_name, "store_entries"))) {
				return "list"
			}
			return "number"
		}()
	}
	if pyTruthy((pyIn(v_name, pySetOf("append_record", "recent_records", "count_records")))) {
		if pyTruthy((pyEq(v_name, "append_record"))) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(3))}, pyKwDict()))
		} else {
			if pyTruthy((pyEq(v_name, "recent_records"))) {
				_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3))}, pyKwDict()))
			} else {
				_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2))}, pyKwDict()))
			}
		}
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		v_history_name = pyCall(v_literal, pyMakeArgs([]interface{}{int64(0)}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp40 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_history_name, &pyType{name: "str"}}, pyKwDict()))
			if !pyTruthy(tmp40) {
				return tmp40
			}
			tmp41 := (!pyIn(v_history_name, pyGetAttr(v_self, "history_decls")))
			return tmp41
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("履歴 "+pyStr(v_history_name)+" が宣言されていません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_history_name, pyGetAttr(v_self, "history_decls")}, pyKwDict()))), ("history " + pyStr(v_history_name) + " { limit 1000 } のように宣言してください。")), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyEq(v_name, "append_record"))) {
			if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("member", "user", "none", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"append_record の2番目はメンバーにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy((!pyIn(pyIndex(v_found, int64(2)), pySetOf("record", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"append_record の3番目はレコードにしてください（例: {game: \"dice\"}）。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "record"
		}
		if pyTruthy((pyEq(v_name, "recent_records"))) {
			if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("number", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"recent_records の2番目は件数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy(func() interface{} {
				tmp42 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_found}, pyKwDict())), int64(2)) > 0)
				if !pyTruthy(tmp42) {
					return tmp42
				}
				tmp43 := (!pyIn(pyIndex(v_found, int64(2)), pySetOf("member", "user", "none", "unknown")))
				return tmp43
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"recent_records の3番目はメンバーにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "list"
		}
		if pyTruthy(func() interface{} {
			tmp44 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_found}, pyKwDict())), int64(1)) > 0)
			if !pyTruthy(tmp44) {
				return tmp44
			}
			tmp45 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("member", "user", "none", "unknown")))
			return tmp45
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"count_records の2番目はメンバーにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "number"
	}
	if pyTruthy((pyIn(v_name, pySetOf("trim", "strip", "lower", "upper", "title_case", "capitalize", "reverse_text", "is_blank", "lines", "words", "split", "starts_with", "ends_with", "index_of", "find_text", "last_index_of", "replace", "remove_prefix", "remove_suffix", "matches", "count_text", "substring", "slice_text", "repeat_text", "pad_left", "pad_right", "truncate_text", "parse_number", "to_number", "to_text", "to_string", "format_number", "replace_dict", "apply_dictionary", "round_number", "floor_number", "ceil_number", "percent", "format_percent", "clamp_number", "abs_number", "min_number", "max_number")))) {
		v_counts = pyCall(pyGetAttr(pyDictOf("replace", pySetOf(int64(3)), "split", pySetOf(int64(1), int64(2)), "substring", pySetOf(int64(2), int64(3)), "slice_text", pySetOf(int64(2), int64(3)), "repeat_text", pySetOf(int64(2)), "pad_left", pySetOf(int64(2), int64(3)), "pad_right", pySetOf(int64(2), int64(3)), "truncate_text", pySetOf(int64(2), int64(3)), "format_number", pySetOf(int64(1), int64(2)), "replace_dict", pySetOf(int64(2)), "apply_dictionary", pySetOf(int64(2)), "round_number", pySetOf(int64(1), int64(2)), "percent", pySetOf(int64(1), int64(2)), "format_percent", pySetOf(int64(1), int64(2)), "clamp_number", pySetOf(int64(3)), "min_number", pySetOf(int64(2)), "max_number", pySetOf(int64(2))), "get"), pyMakeArgs([]interface{}{v_name}, pyKwDict()))
		if pyTruthy((pyIs(v_counts, nil))) {
			v_counts = func() interface{} {
				if pyTruthy((pyIn(v_name, pySetOf("starts_with", "ends_with", "index_of", "find_text", "last_index_of", "remove_prefix", "remove_suffix", "matches", "count_text")))) {
					return pySetOf(int64(2))
				}
				return pySetOf(int64(1))
			}()
		}
		_ = pyCall(v_require, pyMakeArgs([]interface{}{v_counts}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp46 := (!pyIn(v_name, pySetOf("to_text", "to_string")))
			if !pyTruthy(tmp46) {
				return tmp46
			}
			tmp47 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "number", "unknown")))
			return tmp47
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の1番目は文字列にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_name, pySetOf("replace_dict", "apply_dictionary")))) {
			if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の1番目は文字列にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("record", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の2番目は辞書にしてください（例: replace_dict(text, {\"旧\": \"新\"})）。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "string"
		}
		if pyTruthy((pyIn(v_name, pySetOf("round_number", "floor_number", "ceil_number", "abs_number", "clamp_number", "min_number", "max_number")))) {
			if pyTruthy(pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
				out := &pyList{}
				var v_t interface{}
				_ = v_t
				for _, tmp1 := range pyIter(v_found) {
					v_t = tmp1
					out.items = append(out.items, (!pyIn(v_t, pySetOf("number", "unknown"))))
				}
				return out
			}()}, pyKwDict()))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の引数は数値にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "number"
		}
		if pyTruthy((pyIn(v_name, pySetOf("percent", "format_percent")))) {
			if pyTruthy(pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
				out := &pyList{}
				var v_t interface{}
				_ = v_t
				for _, tmp1 := range pyIter(v_found) {
					v_t = tmp1
					out.items = append(out.items, (!pyIn(v_t, pySetOf("number", "unknown"))))
				}
				return out
			}()}, pyKwDict()))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の引数は数値にしてください（例: percent(0.123)）。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "string"
		}
		if pyTruthy((pyIn(v_name, pySetOf("parse_number", "to_number")))) {
			return "number"
		}
		if pyTruthy((pyIn(v_name, pySetOf("is_blank", "starts_with", "ends_with", "matches")))) {
			return "boolean"
		}
		if pyTruthy((pyIn(v_name, pySetOf("index_of", "find_text", "last_index_of", "count_text")))) {
			return "number"
		}
		if pyTruthy((pyIn(v_name, pySetOf("lines", "words", "split")))) {
			return "list"
		}
		return "string"
	}
	if pyTruthy((pyIn(v_name, pySetOf("values", "dict_values", "entries", "dict_entries", "dict_get", "get_value", "dict_set", "set_value", "dict_remove", "remove_key", "delete_key", "dict_has", "has_key", "dict_merge", "merge_records", "merge", "dict_from_entries", "range", "enumerate", "sort_list", "sorted_list", "reverse_list", "reversed_list", "unique_list", "unique")))) {
		v_counts = pyCall(pyGetAttr(pyDictOf("dict_get", pySetOf(int64(2), int64(3)), "get_value", pySetOf(int64(2), int64(3)), "dict_set", pySetOf(int64(3)), "set_value", pySetOf(int64(3)), "dict_remove", pySetOf(int64(2)), "remove_key", pySetOf(int64(2)), "delete_key", pySetOf(int64(2)), "dict_has", pySetOf(int64(2)), "has_key", pySetOf(int64(2)), "dict_merge", pySetOf(int64(2)), "merge_records", pySetOf(int64(2)), "merge", pySetOf(int64(2)), "range", pySetOf(int64(1), int64(2), int64(3)), "sort_list", pySetOf(int64(1), int64(2)), "sorted_list", pySetOf(int64(1), int64(2))), "get"), pyMakeArgs([]interface{}{v_name, pySetOf(int64(1))}, pyKwDict()))
		_ = pyCall(v_require, pyMakeArgs([]interface{}{v_counts}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((pyIn(v_name, pySetOf("range")))) {
			if pyTruthy(pyCall(pyBuiltinValue("any"), pyMakeArgs([]interface{}{func() interface{} {
				out := &pyList{}
				var v_t interface{}
				_ = v_t
				for _, tmp1 := range pyIter(v_found) {
					v_t = tmp1
					out.items = append(out.items, (!pyIn(v_t, pySetOf("number", "unknown"))))
				}
				return out
			}()}, pyKwDict()))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"range の引数は整数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "list"
		}
		if pyTruthy((pyIn(v_name, pySetOf("enumerate", "sort_list", "sorted_list", "reverse_list", "reversed_list", "unique_list", "unique", "dict_from_entries")))) {
			if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("list", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の引数はリストにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return func() interface{} {
				if pyTruthy((pyEq(v_name, "dict_from_entries"))) {
					return "record"
				}
				return "list"
			}()
		}
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("record", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の1番目は辞書（レコード）にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyIn(v_name, pySetOf("values", "dict_values", "entries", "dict_entries")))) {
			return "list"
		}
		if pyTruthy((pyIn(v_name, pySetOf("dict_has", "has_key")))) {
			return "boolean"
		}
		if pyTruthy((pyIn(v_name, pySetOf("dict_set", "set_value", "dict_merge", "merge_records", "merge")))) {
			return "record"
		}
		return "unknown"
	}
	if pyTruthy((pyIn(v_name, pySetOf("now", "now_text", "today", "current_time", "timestamp", "date_parts", "parse_datetime", "format_datetime", "add_seconds", "add_minutes", "add_hours", "add_days", "seconds_between", "minutes_between", "hours_between", "days_between", "is_before", "is_after", "weekday", "weekday_name", "is_today", "time_until", "duration_text")))) {
		v_counts = pyIndex(pyDictOf("now", pySetOf(int64(0), int64(1)), "now_text", pySetOf(int64(0), int64(1)), "today", pySetOf(int64(0), int64(1)), "current_time", pySetOf(int64(0), int64(1)), "timestamp", pySetOf(int64(0), int64(1)), "date_parts", pySetOf(int64(1), int64(2)), "parse_datetime", pySetOf(int64(1), int64(2)), "format_datetime", pySetOf(int64(2), int64(3)), "add_seconds", pySetOf(int64(2), int64(3)), "add_minutes", pySetOf(int64(2), int64(3)), "add_hours", pySetOf(int64(2), int64(3)), "add_days", pySetOf(int64(2), int64(3)), "seconds_between", pySetOf(int64(2)), "minutes_between", pySetOf(int64(2)), "hours_between", pySetOf(int64(2)), "days_between", pySetOf(int64(2)), "is_before", pySetOf(int64(2)), "is_after", pySetOf(int64(2)), "weekday", pySetOf(int64(1), int64(2)), "weekday_name", pySetOf(int64(1), int64(2)), "is_today", pySetOf(int64(1), int64(2)), "time_until", pySetOf(int64(1)), "duration_text", pySetOf(int64(1))), v_name)
		_ = pyCall(v_require, pyMakeArgs([]interface{}{v_counts}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		v_tz_index = pyCall(pyGetAttr(pyDictOf("now", int64(0), "now_text", int64(0), "today", int64(0), "current_time", int64(0), "date_parts", int64(1), "parse_datetime", int64(1), "format_datetime", int64(2), "add_seconds", int64(2), "add_minutes", int64(2), "add_hours", int64(2), "add_days", int64(2), "weekday", int64(1), "weekday_name", int64(1), "is_today", int64(1)), "get"), pyMakeArgs([]interface{}{v_name}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp48 := (!pyIs(v_tz_index, nil))
			if !pyTruthy(tmp48) {
				return tmp48
			}
			tmp49 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), v_tz_index) > 0)
			return tmp49
		}()) {
			v_tz_value = pyCall(v_literal, pyMakeArgs([]interface{}{v_tz_index}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp50 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_tz_value, &pyType{name: "str"}}, pyKwDict()))
				if !pyTruthy(tmp50) {
					return tmp50
				}
				tmp51 := (pyIs(pyCall(&pyFunc{name: "load_timezone", fn: func(args *pyArgs) interface{} { return pyLoadTimezone(pyStr(args.pos[0])) }}, pyMakeArgs([]interface{}{v_tz_value}, pyKwDict())), nil))
				return tmp51
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", ("知らない timezone "+pyStr(v_tz_value)+" です。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_tz_value, fn_checker__available_timezones(pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))), "例: \"Asia/Tokyo\""), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		if pyTruthy((pyIn(v_name, pySetOf("now", "date_parts", "parse_datetime")))) {
			return "record"
		}
		if pyTruthy((pyIn(v_name, pySetOf("now_text", "today", "current_time", "format_datetime", "add_seconds", "add_minutes", "add_hours", "add_days", "weekday_name", "duration_text")))) {
			return "string"
		}
		if pyTruthy((pyIn(v_name, pySetOf("is_before", "is_after", "is_today")))) {
			return "boolean"
		}
		return "number"
	}
	if pyTruthy((pyIn(v_name, pySetOf("http_get", "http_post", "http_put", "http_patch", "http_delete", "http_head", "http_request")))) {
		return pyCall(pyGetAttr(v_self, "_check_http_builtin"), pyMakeArgs([]interface{}{v_name, v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	}
	if pyTruthy((pyIn(v_name, pySetOf("schedule_reminder", "cancel_reminder", "list_reminders", "reminder_count")))) {
		if pyTruthy((pyEq(v_name, "schedule_reminder"))) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3))}, pyKwDict()))
			v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"schedule_reminder の1番目は reminder 名の文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("number", "unknown")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"schedule_reminder の2番目は遅延秒数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			v_reminder_name = pyCall(v_literal, pyMakeArgs([]interface{}{int64(0)}, pyKwDict()))
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_reminder_name, &pyType{name: "str"}}, pyKwDict()))) {
				v_decl = pyCall(pyBuiltinValue("next"), pyMakeArgs([]interface{}{func() interface{} {
					out := &pyList{}
					var v_d interface{}
					_ = v_d
					for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_self, "program"), "reminders")) {
						v_d = tmp1
						if !pyTruthy((pyEq(pyGetAttr(v_d, "name"), v_reminder_name))) {
							continue
						}
						out.items = append(out.items, v_d)
					}
					return out
				}(), nil}, pyKwDict()))
				if pyTruthy((pyIs(v_decl, nil))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", ("reminder " + pyStr(v_reminder_name) + " が宣言されていません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_reminder_name, pyGetAttr(v_self, "reminder_decls")}, pyKwDict()))), pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
				if pyTruthy(func() interface{} {
					tmp52 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(2)) > 0)
					if !pyTruthy(tmp52) {
						return tmp52
					}
					tmp53 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))
					return tmp53
				}()) {
					v_known = func() interface{} {
						out := &pySet{}
						var v__t interface{}
						_ = v__t
						var v_p interface{}
						_ = v_p
						for _, tmp1 := range pyIter(pyGetAttr(v_decl, "params")) {
							tmp2 := pyUnpack(tmp1, 2)
							v_p = tmp2[0]
							v__t = tmp2[1]
							out.add(v_p)
						}
						return out
					}()
					for _, tmp54 := range pyIter(pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(2)), "items")) {
						tmp55 := pyUnpack(tmp54, 2)
						v_key = tmp55[0]
						v__value = tmp55[1]
						if pyTruthy(func() interface{} {
							tmp56 := v_known
							if !pyTruthy(tmp56) {
								return tmp56
							}
							tmp57 := (!pyIn(v_key, v_known))
							return tmp57
						}()) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", ("reminder " + pyStr(v_reminder_name) + " に引数 " + pyStr(v_key) + " はありません。"), fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{v_key, v_known}, pyKwDict()))), pyGetAttr(v_expr, "line")}, pyKwDict())))
						}
					}
				}
			}
			v_delay = pyCall(v_literal, pyMakeArgs([]interface{}{int64(1)}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp58 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_delay, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
				if !pyTruthy(tmp58) {
					return tmp58
				}
				tmp59 := pyUnaryOp("not", (pyCompare(int64(1), v_delay) <= 0 && pyCompare(v_delay, pyBinOp("*", int64(365), int64(86400))) <= 0))
				return tmp59
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"リマインダーの遅延は1秒〜365日にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			return "record"
		}
		if pyTruthy((pyEq(v_name, "cancel_reminder"))) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1))}, pyKwDict()))
			_ = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			return "boolean"
		}
		if pyTruthy((pyEq(v_name, "list_reminders"))) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(0), int64(1))}, pyKwDict()))
			_ = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
			return "list"
		}
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(0))}, pyKwDict()))
		return "number"
	}
	if pyTruthy((pyIn(v_name, pySetOf("fetch_message", "fetch_messages", "search_messages", "purge_messages")))) {
		return pyCall(pyGetAttr(v_self, "_check_message_builtin"), pyMakeArgs([]interface{}{v_name, v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	}
	if pyTruthy((pyIn(v_name, pySetOf("local_file", "spoiler_file", "download_attachment", "make_image", "process_image", "overlay_image", "frame_image", "image_info", "transcribe_file", "delete_recording", "reaction_users", "list_reaction_users", "guild_emoji", "emoji_mention", "has_permission", "has_any_permission", "has_all_permissions", "member_permissions", "bot_permissions", "has_role", "has_any_role", "has_all_roles", "is_owner", "is_administrator", "is_bot_owner", "bot_owner_ids", "list_channel_overwrites", "channel_overwrite", "first_attachment")))) {
		return pyCall(pyGetAttr(v_self, "_check_media_builtin"), pyMakeArgs([]interface{}{v_name, v_expr, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	}
	return nil
}

func fn_checker_Checker__check_http_builtin(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_name := pyPos(args, 1, "name", pyMissing)
	_ = v_name
	v_expr := pyPos(args, 2, "expr", pyMissing)
	_ = v_expr
	v_scope := pyPos(args, 3, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 4, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 5, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 6, "guild_only", pyMissing)
	_ = v_guild_only
	var v_allow_hosts interface{}
	_ = v_allow_hosts
	var v_allow_local interface{}
	_ = v_allow_local
	var v_arg interface{}
	_ = v_arg
	var v_bot interface{}
	_ = v_bot
	var v_exc interface{}
	_ = v_exc
	var v_key interface{}
	_ = v_key
	var v_method_value interface{}
	_ = v_method_value
	var v_require interface{}
	_ = v_require
	var v_url_arg interface{}
	_ = v_url_arg
	var v_url_index interface{}
	_ = v_url_index
	var v_value interface{}
	_ = v_value
	v_require = &pyFunc{name: "require", fn: func(args *pyArgs) interface{} {
		v_counts := pyPos(args, 0, "counts", pyMissing)
		_ = v_counts
		if pyTruthy((!pyIn(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), v_counts))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の引数の数が正しくありません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return nil
	}}
	v_bot = pyGetAttr(pyGetAttr(v_self, "program"), "bot")
	v_allow_hosts = func() interface{} {
		if pyTruthy(v_bot) {
			return pyCall(&pyType{name: "list"}, pyMakeArgs([]interface{}{pyGetAttr(v_bot, "http_allow_hosts")}, pyKwDict()))
		}
		return pyListOf()
	}()
	v_allow_local = func() interface{} {
		if pyTruthy(v_bot) {
			return pyCall(&pyType{name: "list"}, pyMakeArgs([]interface{}{pyGetAttr(v_bot, "http_allow_local")}, pyKwDict()))
		}
		return pyListOf()
	}()
	if pyTruthy(func() interface{} {
		tmp1 := pyUnaryOp("not", v_allow_hosts)
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyUnaryOp("not", v_allow_local)
		return tmp2
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"外部HTTPを使うには、bot 宣言に http { allow \"api.example.com\" } のように許可先が必要です。同一マシン宛ては allow_local \"127.0.0.1:11434\" と書きます。", pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	if pyTruthy((pyEq(v_name, "http_request"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3))}, pyKwDict()))
		v_url_index = int64(1)
		v_method_value = func() interface{} {
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(0)), pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
				return pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(0)), "value")
			}
			return nil
		}()
		if pyTruthy(func() interface{} {
			tmp3 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_method_value, &pyType{name: "str"}}, pyKwDict()))
			if !pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := (!pyIn(pyCall(pyGetAttr(v_method_value, "upper"), pyMakeArgs([]interface{}{}, pyKwDict())), pySetOf("GET", "POST", "PUT", "PATCH", "DELETE", "HEAD")))
			return tmp4
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http_request のメソッドは GET、POST、PUT、PATCH、DELETE、HEAD のどれかです。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
	} else {
		if pyTruthy((pyIn(v_name, pySetOf("http_get", "http_delete", "http_head")))) {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2))}, pyKwDict()))
			v_url_index = int64(0)
		} else {
			_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2), int64(3))}, pyKwDict()))
			v_url_index = int64(0)
		}
	}
	for _, tmp5 := range pyIter(pyGetAttr(v_expr, "args")) {
		v_arg = tmp5
		_ = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_arg, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	}
	v_url_arg = pyIndex(pyGetAttr(v_expr, "args"), v_url_index)
	if pyTruthy(func() interface{} {
		tmp6 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_url_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
		if !pyTruthy(tmp6) {
			return tmp6
		}
		tmp7 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_url_arg, "value"), &pyType{name: "str"}}, pyKwDict()))
		return tmp7
	}()) {
		tmp8, tmp9 := pyTry(
			func() (string, interface{}) {
				_ = pyCall(&pyFunc{name: "validate_url", fn: pyValidateURL}, pyMakeArgs([]interface{}{pyGetAttr(v_url_arg, "value"), v_allow_hosts, pyCall(&pyType{name: "bool"}, pyMakeArgs([]interface{}{func() interface{} {
					tmp10 := v_bot
					if !pyTruthy(tmp10) {
						return tmp10
					}
					tmp11 := pyGetAttr(v_bot, "http_allow_http")
					return tmp11
				}()}, pyKwDict()))}, pyKwDict("allow_local", v_allow_local)))
				return "", nil
			},
			[]pyHandler{{types: []string{"SabaError"}, fn: func(exc interface{}) (string, interface{}) {
				v__exc := exc
				_ = v__exc
				var v_exc interface{}
				_ = v_exc
				v_exc = v__exc
				return "", pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyGetAttr(v_exc, "message"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}}},
			nil)
		if tmp8 == "return" {
			return tmp9
		}
		_ = tmp9
	}
	for _, tmp12 := range pyIter(pyGetAttr(v_expr, "args")) {
		v_arg = tmp12
		if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict())))) {
			continue
		}
		for _, tmp13 := range pyIter(pyGetAttr(v_arg, "items")) {
			tmp14 := pyUnpack(tmp13, 2)
			v_key = tmp14[0]
			v_value = tmp14[1]
			if pyTruthy(func() interface{} {
				tmp15 := (pyEq(v_key, "timeout"))
				if !pyTruthy(tmp15) {
					return tmp15
				}
				tmp16 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
				if !pyTruthy(tmp16) {
					return tmp16
				}
				tmp17 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_value, "value"), pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
				return tmp17
			}()) {
				if pyTruthy(pyUnaryOp("not", (pyCompare(0.1, pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict()))) <= 0 && pyCompare(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict())), int64(30)) <= 0))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http の timeout は0.1〜30秒にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
			}
			if pyTruthy(func() interface{} {
				tmp18 := (pyEq(v_key, "max_bytes"))
				if !pyTruthy(tmp18) {
					return tmp18
				}
				tmp19 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
				if !pyTruthy(tmp19) {
					return tmp19
				}
				tmp20 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_value, "value"), pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict()))
				return tmp20
			}()) {
				if pyTruthy(pyUnaryOp("not", (pyCompare(int64(1024), pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict()))) <= 0 && pyCompare(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_value, "value")}, pyKwDict())), int64(1048576)) <= 0))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http の max_bytes は1024〜1048576にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
			}
		}
	}
	return "record"
}

func fn_checker_Checker__check_media_builtin(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_name := pyPos(args, 1, "name", pyMissing)
	_ = v_name
	v_expr := pyPos(args, 2, "expr", pyMissing)
	_ = v_expr
	v_scope := pyPos(args, 3, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 4, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 5, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 6, "guild_only", pyMissing)
	_ = v_guild_only
	var v_check_path_literal interface{}
	_ = v_check_path_literal
	var v_check_record interface{}
	_ = v_check_record
	var v_found interface{}
	_ = v_found
	var v_image_exts interface{}
	_ = v_image_exts
	var v_key interface{}
	_ = v_key
	var v_require interface{}
	_ = v_require
	var v_shifted interface{}
	_ = v_shifted
	var v_types interface{}
	_ = v_types
	var v_value interface{}
	_ = v_value
	var v_wanted interface{}
	_ = v_wanted
	v_types = &pyFunc{name: "types", fn: func(args *pyArgs) interface{} {
		return func() interface{} {
			out := &pyList{}
			var v_arg interface{}
			_ = v_arg
			for _, tmp1 := range pyIter(pyGetAttr(v_expr, "args")) {
				v_arg = tmp1
				out.items = append(out.items, pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_arg, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict())))
			}
			return out
		}()
	}}
	v_require = &pyFunc{name: "require", fn: func(args *pyArgs) interface{} {
		v_counts := pyPos(args, 0, "counts", pyMissing)
		_ = v_counts
		v_shape := pyPos(args, 1, "shape", pyMissing)
		_ = v_shape
		if pyTruthy((!pyIn(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), v_counts))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は " + pyStr(v_shape) + " の形で書いてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return nil
	}}
	v_check_record = &pyFunc{name: "check_record", fn: func(args *pyArgs) interface{} {
		v_index := pyPos(args, 0, "index", pyMissing)
		_ = v_index
		v_allowed := pyPos(args, 1, "allowed", pyMissing)
		_ = v_allowed
		var v__value interface{}
		_ = v__value
		var v_arg interface{}
		_ = v_arg
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), v_index) <= 0)) {
			return nil
		}
		v_arg = pyIndex(pyGetAttr(v_expr, "args"), v_index)
		if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " のオプションはレコードにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		for _, tmp1 := range pyIter(pyGetAttr(v_arg, "items")) {
			tmp2 := pyUnpack(tmp1, 2)
			v_key = tmp2[0]
			v__value = tmp2[1]
			if pyTruthy((!pyIn(v_key, v_allowed))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", pyBinOp("+", (pyStr(v_name)+" に "+pyStr(v_key)+" は書けません。使えるのは "), pyCall(pyGetAttr("、", "join"), pyMakeArgs([]interface{}{pyCall(pyBuiltinValue("sorted"), pyMakeArgs([]interface{}{v_allowed}, pyKwDict()))}, pyKwDict()))), " です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		return nil
	}}
	v_check_path_literal = &pyFunc{name: "check_path_literal", fn: func(args *pyArgs) interface{} {
		v_index := pyPos(args, 0, "index", pyMissing)
		_ = v_index
		v_extensions := pyPos(args, 1, "extensions", pyMissing)
		_ = v_extensions
		v_what := pyPos(args, 2, "what", pyMissing)
		_ = v_what
		var v_arg interface{}
		_ = v_arg
		var v_exc interface{}
		_ = v_exc
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), v_index) <= 0)) {
			return nil
		}
		v_arg = pyIndex(pyGetAttr(v_expr, "args"), v_index)
		if pyTruthy(func() interface{} {
			tmp1 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_arg, "value"), &pyType{name: "str"}}, pyKwDict()))
			return tmp2
		}()) {
			tmp3, tmp4 := pyTry(
				func() (string, interface{}) {
					_ = pyCall(&pyFunc{name: "validate_relative_path", fn: pyValidateRelativePath}, pyMakeArgs([]interface{}{pyGetAttr(v_arg, "value"), v_what, v_extensions}, pyKwDict()))
					return "", nil
				},
				[]pyHandler{{types: []string{"Exception"}, fn: func(exc interface{}) (string, interface{}) {
					v__exc := exc
					_ = v__exc
					var v_exc interface{}
					_ = v_exc
					v_exc = v__exc
					return "", pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{v_exc}, pyKwDict())), pyGetAttr(v_expr, "line")}, pyKwDict())))
				}}},
				nil)
			if tmp3 == "return" {
				return tmp4
			}
			_ = tmp4
		}
		return nil
	}}
	v_image_exts = pySetOf(".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp")
	if pyTruthy((pyIn(v_name, pySetOf("local_file", "spoiler_file")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2)), (pyStr(v_name) + "(\"assets/cat.png\")")}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の1番目はパスの文字列にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_path_literal, pyMakeArgs([]interface{}{int64(0), pySendExtensions, v_name}, pyKwDict()))
		_ = pyCall(v_check_record, pyMakeArgs([]interface{}{int64(1), pySetOf("filename", "description", "spoiler", "max_size")}, pyKwDict()))
		return "file"
	}
	if pyTruthy((pyEq(v_name, "download_attachment"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3)), "download_attachment(file, \"downloads/cat.png\")"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("attachment", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"download_attachment の1番目は attachment にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"download_attachment の2番目は保存先のパスにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_path_literal, pyMakeArgs([]interface{}{int64(1), pySendExtensions, v_name}, pyKwDict()))
		_ = pyCall(v_check_record, pyMakeArgs([]interface{}{int64(2), pySetOf("max_size", "extensions", "overwrite")}, pyKwDict()))
		return "file"
	}
	if pyTruthy((pyEq(v_name, "make_image"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2)), "make_image(\"generated/card.png\", {width: 800, height: 450, text: \"hello\"})"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"make_image の1番目は出力先のパスにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_path_literal, pyMakeArgs([]interface{}{int64(0), pySetOf(".png"), v_name}, pyKwDict()))
		_ = pyCall(v_check_record, pyMakeArgs([]interface{}{int64(1), pySetOf("width", "height", "color", "accent", "text", "description", "spoiler", "overwrite")}, pyKwDict()))
		return "file"
	}
	if pyTruthy((pyEq(v_name, "process_image"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3)), "process_image(file, \"generated/small.png\", {width: 400})"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("attachment", "file", "string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"process_image の1番目は画像にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"process_image の2番目は出力先のパスにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_path_literal, pyMakeArgs([]interface{}{int64(1), v_image_exts, v_name}, pyKwDict()))
		_ = pyCall(v_check_record, pyMakeArgs([]interface{}{int64(2), pySetOf("width", "height", "crop_x", "crop_y", "crop_width", "crop_height", "grayscale", "flip", "rotate", "description", "spoiler", "overwrite", "max_size")}, pyKwDict()))
		return "file"
	}
	if pyTruthy((pyEq(v_name, "overlay_image"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(3), int64(4)), "overlay_image(file, \"assets/frame.png\", \"generated/framed.png\")"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp1 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("attachment", "file", "string", "unknown")))
			if pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("attachment", "file", "string", "unknown")))
			return tmp2
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"overlay_image の1・2番目は画像にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyIn(pyIndex(v_found, int64(2)), pySetOf("string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"overlay_image の3番目は出力先のパスにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_path_literal, pyMakeArgs([]interface{}{int64(2), v_image_exts, v_name}, pyKwDict()))
		_ = pyCall(v_check_record, pyMakeArgs([]interface{}{int64(3), pySetOf("x", "y", "width", "height", "description", "spoiler", "overwrite", "max_size")}, pyKwDict()))
		return "file"
	}
	if pyTruthy((pyEq(v_name, "frame_image"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2), int64(3)), "frame_image(file, \"generated/framed.png\", {style: \"gold\", shadow: true, title: \"題名\", author: \"作者\"})"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("attachment", "file", "string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"frame_image の1番目は画像にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"frame_image の2番目は出力先のパスにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_path_literal, pyMakeArgs([]interface{}{int64(1), v_image_exts, v_name}, pyKwDict()))
		_ = pyCall(v_check_record, pyMakeArgs([]interface{}{int64(2), pySetOf("style", "shadow", "title", "author", "width", "frame_width", "description", "spoiler", "overwrite", "max_size")}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp3 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(2)) > 0)
			if !pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))
			return tmp4
		}()) {
			for _, tmp5 := range pyIter(pyGetAttr(pyIndex(pyGetAttr(v_expr, "args"), int64(2)), "items")) {
				tmp6 := pyUnpack(tmp5, 2)
				v_key = tmp6[0]
				v_value = tmp6[1]
				if pyTruthy(func() interface{} {
					tmp7 := (pyEq(v_key, "style"))
					if !pyTruthy(tmp7) {
						return tmp7
					}
					tmp8 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))
					if !pyTruthy(tmp8) {
						return tmp8
					}
					tmp9 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_value, "value"), &pyType{name: "str"}}, pyKwDict()))
					if !pyTruthy(tmp9) {
						return tmp9
					}
					tmp10 := (!pyIn(pyCall(pyGetAttr(pyCall(pyGetAttr(pyGetAttr(v_value, "value"), "strip"), pyMakeArgs([]interface{}{}, pyKwDict())), "lower"), pyMakeArgs([]interface{}{}, pyKwDict())), pySetOf("gold", "wood", "black", "white", "silver", "金", "木", "黒", "白", "銀")))
					return tmp10
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"frame_image の style は gold（金）、wood（木）、black（黒）、white（白）、silver（銀）のどれかです。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
			}
		}
		return "file"
	}
	if pyTruthy((pyEq(v_name, "image_info"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "image_info(file)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("attachment", "file", "string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"image_info の引数は画像にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "record"
	}
	if pyTruthy((pyEq(v_name, "transcribe_file"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2)), "transcribe_file(\"recordings/voice.wav\", {language: \"ja\"})"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "file", "attachment", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"transcribe_file の1番目は音声ファイルにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(v_check_record, pyMakeArgs([]interface{}{int64(1), pySetOf("language", "prompt")}, pyKwDict()))
		return "transcript"
	}
	if pyTruthy((pyEq(v_name, "delete_recording"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "delete_recording(recording)"}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "voice_recording"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"delete_recording には bot 宣言の voice_recording enabled が必要です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("recording", "string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"delete_recording の引数は録音か recordings/ 配下のパスにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "boolean"
	}
	if pyTruthy((pyIn(v_name, pySetOf("reaction_users", "list_reaction_users")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2), int64(3)), "reaction_users(message, \"👍\", 100)"}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "_require_declared"), pyMakeArgs([]interface{}{"read_message_history", v_permissions, pyGetAttr(v_expr, "line"), v_name}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("message", "reaction", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の1番目はメッセージかリアクションにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp11 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_found}, pyKwDict())), int64(1)) > 0)
			if !pyTruthy(tmp11) {
				return tmp11
			}
			tmp12 := (!pyEq(pyIndex(v_found, int64(0)), "reaction"))
			if !pyTruthy(tmp12) {
				return tmp12
			}
			tmp13 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "emoji", "unknown")))
			return tmp13
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の2番目は絵文字にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyEq(v_name, "guild_emoji"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "guild_emoji(\"saba\")"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"guild_emoji の引数は絵文字名にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "emoji"
	}
	if pyTruthy((pyEq(v_name, "emoji_mention"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "emoji_mention(\"saba\")"}, pyKwDict()))
		_ = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		return "string"
	}
	if pyTruthy((pyEq(v_name, "first_attachment"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "first_attachment(message)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("message", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"first_attachment の引数はメッセージにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "attachment"
	}
	if pyTruthy((pyIn(v_name, pySetOf("has_permission", "has_any_permission", "has_all_permissions", "member_permissions")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1), int64(2), int64(3)), (pyStr(v_name) + "(member, ...)")}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("member", "user", "role", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の1番目はメンバーかロールにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp14 := (!pyEq(v_name, "member_permissions"))
			if !pyTruthy(tmp14) {
				return tmp14
			}
			tmp15 := (pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_found}, pyKwDict())), int64(2)) < 0)
			return tmp15
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " には権限名が必要です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((pyCompare(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_found}, pyKwDict())), int64(1)) > 0)) {
			v_wanted = func() interface{} {
				if pyTruthy((pyEq(v_name, "has_permission"))) {
					return pySetOf("string", "unknown")
				}
				return pySetOf("list", "channel", "thread", "unknown")
			}()
			if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), v_wanted))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の2番目が正しくありません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy((pyIn(v_name, pySetOf("has_permission", "has_any_permission", "has_all_permissions")))) {
				v_shifted = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Call"), pyMakeArgs([]interface{}{}, pyKwDict("func", pyGetAttr(v_expr, "func"), "args", pySlice(pyGetAttr(v_expr, "args"), int64(1), nil, nil), "line", pyGetAttr(v_expr, "line"))))
				_ = pyCall(pyGetAttr(v_self, "_check_permission_name_literal"), pyMakeArgs([]interface{}{v_shifted}, pyKwDict()))
			}
		}
		return func() interface{} {
			if pyTruthy((pyEq(v_name, "member_permissions"))) {
				return "list"
			}
			return "boolean"
		}()
	}
	if pyTruthy((pyEq(v_name, "bot_permissions"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(0), int64(1)), "bot_permissions()"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp16 := v_found
			if !pyTruthy(tmp16) {
				return tmp16
			}
			tmp17 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "thread", "unknown")))
			return tmp17
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"bot_permissions の引数はチャンネルにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyIn(v_name, pySetOf("has_role", "has_any_role", "has_all_roles")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2)), (pyStr(v_name) + "(member, role)")}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("member", "user", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の1番目はメンバーにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_wanted = func() interface{} {
			if pyTruthy((pyEq(v_name, "has_role"))) {
				return pySetOf("role", "string", "unknown")
			}
			return pySetOf("list", "unknown")
		}()
		if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), v_wanted))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の2番目が正しくありません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "boolean"
	}
	if pyTruthy((pyIn(v_name, pySetOf("is_owner", "is_administrator")))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), (pyStr(v_name) + "(member)")}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("member", "user", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " の引数はメンバーにしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "boolean"
	}
	if pyTruthy((pyEq(v_name, "is_bot_owner"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "is_bot_owner(member)"}, pyKwDict()))
		tmp18 := true
		pySetAttr(v_self, "_uses_bot_owner", tmp18)
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("member", "user", "string", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"is_bot_owner の引数はメンバーかユーザーIDの文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "boolean"
	}
	if pyTruthy((pyEq(v_name, "bot_owner_ids"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(0)), "bot_owner_ids()"}, pyKwDict()))
		tmp19 := true
		pySetAttr(v_self, "_uses_bot_owner", tmp19)
		return "list"
	}
	if pyTruthy((pyEq(v_name, "list_channel_overwrites"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(1)), "list_channel_overwrites(channel)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "thread", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"list_channel_overwrites の引数はチャンネルにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "list"
	}
	if pyTruthy((pyEq(v_name, "channel_overwrite"))) {
		_ = pyCall(v_require, pyMakeArgs([]interface{}{pySetOf(int64(2)), "channel_overwrite(channel, role)"}, pyKwDict()))
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "thread", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"channel_overwrite の1番目はチャンネルにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("role", "member", "user", "mentionable", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"channel_overwrite の2番目はロールかメンバーにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "record"
	}
	return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " は呼び出せません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
}

func fn_checker_Checker__check_message_builtin(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_name := pyPos(args, 1, "name", pyMissing)
	_ = v_name
	v_expr := pyPos(args, 2, "expr", pyMissing)
	_ = v_expr
	v_scope := pyPos(args, 3, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 4, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 5, "permissions", pyMissing)
	_ = v_permissions
	v_guild_only := pyPos(args, 6, "guild_only", pyMissing)
	_ = v_guild_only
	var v_found interface{}
	_ = v_found
	var v_key interface{}
	_ = v_key
	var v_limit_arg interface{}
	_ = v_limit_arg
	var v_options interface{}
	_ = v_options
	var v_record interface{}
	_ = v_record
	var v_types interface{}
	_ = v_types
	var v_value interface{}
	_ = v_value
	var v_value_expr interface{}
	_ = v_value_expr
	v_types = &pyFunc{name: "types", fn: func(args *pyArgs) interface{} {
		return func() interface{} {
			out := &pyList{}
			var v_arg interface{}
			_ = v_arg
			for _, tmp1 := range pyIter(pyGetAttr(v_expr, "args")) {
				v_arg = tmp1
				out.items = append(out.items, pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{v_arg, v_scope, v_context, v_permissions, v_guild_only}, pyKwDict())))
			}
			return out
		}()
	}}
	if pyTruthy((pyEq(v_name, "purge_messages"))) {
		if pyTruthy((!pyIn(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), pySetOf(int64(2), int64(3))))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages は (channel, 上限) の形で書いてください。上限は必須です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の1番目はチャンネルにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("number", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の上限は整数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_limit_arg = pyIndex(pyGetAttr(v_expr, "args"), int64(1))
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_limit_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
			v_value = pyGetAttr(v_limit_arg, "value")
			if pyTruthy(func() interface{} {
				tmp1 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict())))
				if pyTruthy(tmp1) {
					return tmp1
				}
				tmp2 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict()))
				if pyTruthy(tmp2) {
					return tmp2
				}
				tmp3 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
				if pyTruthy(tmp3) {
					return tmp3
				}
				tmp4 := pyUnaryOp("not", (pyCompare(int64(1), v_value) <= 0 && pyCompare(v_value, int64(100)) <= 0))
				return tmp4
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の上限は1〜100の整数にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		v_options = pyDictOf("limit", v_limit_arg)
		if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(3)))) {
			v_record = pyIndex(pyGetAttr(v_expr, "args"), int64(2))
			if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_record, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict())))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の3番目はレコードにしてください（例: {from: member, contains: \"x\"}）。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			for _, tmp5 := range pyIter(pyGetAttr(v_record, "items")) {
				tmp6 := pyUnpack(tmp5, 2)
				v_key = tmp6[0]
				v_value_expr = tmp6[1]
				if pyTruthy((pyEq(v_key, "limit"))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の上限は2番目に書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
				}
				tmp7 := v_value_expr
				pySetIndex(v_options, v_key, tmp7)
			}
		}
		_ = pyCall(pyGetAttr(v_self, "_require_permission"), pyMakeArgs([]interface{}{"purge_messages", v_permissions, v_guild_only, v_context, pyGetAttr(v_expr, "line")}, pyKwDict()))
		for _, tmp8 := range pyIter(pyCall(pyGetAttr(v_options, "items"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
			tmp9 := pyUnpack(tmp8, 2)
			v_key = tmp9[0]
			v_value_expr = tmp9[1]
			if pyTruthy((pyEq(v_key, "limit"))) {
				continue
			}
			if pyTruthy((!pyIn(v_key, pySetOf("from", "contains", "reason", "before", "after")))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("purge_messages に " + pyStr(v_key) + " は書けません。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
			if pyTruthy(func() interface{} {
				tmp10 := (pyEq(v_key, "contains"))
				if !pyTruthy(tmp10) {
					return tmp10
				}
				tmp11 := func() interface{} {
					tmp12 := (!pyIs(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), nil))
					if !pyTruthy(tmp12) {
						return tmp12
					}
					tmp13 := (!pyIn("message_content", pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "intents")))
					return tmp13
				}()
				return tmp11
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"purge_messages の contains には bot 宣言の intents に message_content が必要です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
			}
		}
		return "number"
	}
	if pyTruthy(func() interface{} {
		tmp14 := (!pyIn("read_message_history", v_permissions))
		if !pyTruthy(tmp14) {
			return tmp14
		}
		tmp15 := (!pyIn("administrator", v_permissions))
		return tmp15
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_name) + " には permission read_message_history（メッセージ履歴の閲覧）か bot_permission read_message_history の宣言が必要です。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	if pyTruthy((pyEq(v_name, "fetch_message"))) {
		if pyTruthy((!pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(2)))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"fetch_message は (channel, メッセージID) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp16 := (!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "unknown")))
			if pyTruthy(tmp16) {
				return tmp16
			}
			tmp17 := (!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))
			return tmp17
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"fetch_message は (channel, メッセージID) の形で書いてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "message"
	}
	if pyTruthy((pyEq(v_name, "fetch_messages"))) {
		if pyTruthy((!pyIn(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), pySetOf(int64(2), int64(3))))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"fetch_messages は (channel, 件数) の形で書いてください。件数は必須です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "unknown")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"fetch_messages の1番目はチャンネルにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_check_history_limit"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(1)), pyIndex(v_found, int64(1)), pyGetAttr(v_expr, "line")}, pyKwDict()))
		if pyTruthy((pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(3)))) {
			_ = pyCall(pyGetAttr(v_self, "_check_history_options"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), pyGetAttr(v_expr, "line")}, pyKwDict()))
		}
		return "list"
	}
	if pyTruthy((!pyEq(pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "args")}, pyKwDict())), int64(3)))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"search_messages は (channel, キーワード, 件数) の形で書いてください。件数は必須です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp18 := (!pyIs(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), nil))
		if !pyTruthy(tmp18) {
			return tmp18
		}
		tmp19 := (!pyIn("message_content", pyGetAttr(pyGetAttr(pyGetAttr(v_self, "program"), "bot"), "intents")))
		return tmp19
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"search_messages には bot 宣言の intents に message_content が必要です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	v_found = pyCall(v_types, pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy((!pyIn(pyIndex(v_found, int64(0)), pySetOf("channel", "unknown")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"search_messages の1番目はチャンネルにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	if pyTruthy((!pyIn(pyIndex(v_found, int64(1)), pySetOf("string", "unknown")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"search_messages のキーワードは文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "_check_history_limit"), pyMakeArgs([]interface{}{pyIndex(pyGetAttr(v_expr, "args"), int64(2)), pyIndex(v_found, int64(2)), pyGetAttr(v_expr, "line")}, pyKwDict()))
	return "list"
}

func fn_checker_Checker__check_history_limit(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_arg := pyPos(args, 1, "arg", pyMissing)
	_ = v_arg
	v_arg_type := pyPos(args, 2, "arg_type", pyMissing)
	_ = v_arg_type
	v_line := pyPos(args, 3, "line", pyMissing)
	_ = v_line
	var v_value interface{}
	_ = v_value
	if pyTruthy((!pyIn(v_arg_type, pySetOf("number", "unknown")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"履歴取得の件数は整数にしてください。", v_line}, pyKwDict())))
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
		v_value = pyGetAttr(v_arg, "value")
		if pyTruthy(func() interface{} {
			tmp1 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict())))
			if pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, &pyType{name: "bool"}}, pyKwDict()))
			if pyTruthy(tmp2) {
				return tmp2
			}
			tmp3 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{v_value}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
			if pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := pyUnaryOp("not", (pyCompare(int64(1), v_value) <= 0 && pyCompare(v_value, int64(100)) <= 0))
			return tmp4
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"履歴取得の件数は1〜100の整数にしてください。", v_line}, pyKwDict())))
		}
	}
	return nil
}

func fn_checker_Checker__check_history_options(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_arg := pyPos(args, 1, "arg", pyMissing)
	_ = v_arg
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	var v__value interface{}
	_ = v__value
	var v_key interface{}
	_ = v_key
	if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_arg, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict())))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"fetch_messages の3番目はレコードにしてください（例: {before: message}）。", v_line}, pyKwDict())))
	}
	for _, tmp1 := range pyIter(pyGetAttr(v_arg, "items")) {
		tmp2 := pyUnpack(tmp1, 2)
		v_key = tmp2[0]
		v__value = tmp2[1]
		if pyTruthy((!pyIn(v_key, pySetOf("before", "after", "from")))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("fetch_messages に " + pyStr(v_key) + " は書けません。before、after、from だけ書けます。"), v_line}, pyKwDict())))
		}
	}
	return nil
}

func fn_checker_Checker__check_binary(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_expr := pyPos(args, 1, "expr", pyMissing)
	_ = v_expr
	v_scope := pyPos(args, 2, "scope", pyMissing)
	_ = v_scope
	v_context := pyPos(args, 3, "context", pyMissing)
	_ = v_context
	v_permissions := pyPos(args, 4, "permissions", pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{}, pyKwDict())))
	_ = v_permissions
	v_guild_only := pyPos(args, 5, "guild_only", false)
	_ = v_guild_only
	var v_left interface{}
	_ = v_left
	var v_op interface{}
	_ = v_op
	var v_right interface{}
	_ = v_right
	v_left = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "left"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	v_right = pyCall(pyGetAttr(v_self, "_check_expr"), pyMakeArgs([]interface{}{pyGetAttr(v_expr, "right"), v_scope, v_context, v_permissions, v_guild_only}, pyKwDict()))
	v_op = pyGetAttr(v_expr, "op")
	if pyTruthy((pyIn(v_op, pySetOf("and", "or")))) {
		if pyTruthy(func() interface{} {
			tmp1 := (!pyIn(v_left, pySetOf("boolean", "unknown")))
			if pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (!pyIn(v_right, pySetOf("boolean", "unknown")))
			return tmp2
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_op) + " の両側は真偽値にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "boolean"
	}
	if pyTruthy((pyEq(v_op, "contains"))) {
		if pyTruthy((pyIn(v_left, pySetOf("list", "record")))) {
			return "boolean"
		}
		if pyTruthy(func() interface{} {
			tmp3 := (!pyIn(v_left, pySetOf("string", "unknown")))
			if pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := (!pyIn(v_right, pySetOf("string", "unknown")))
			return tmp4
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"contains の左は文字列・リスト・レコードにしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "boolean"
	}
	if pyTruthy((pyIn(v_op, pySetOf("==", "!=")))) {
		if pyTruthy(func() interface{} {
			tmp5 := (!pyIn(v_left, pySetOf("unknown", "none")))
			if !pyTruthy(tmp5) {
				return tmp5
			}
			tmp6 := (!pyIn(v_right, pySetOf("unknown", "none")))
			if !pyTruthy(tmp6) {
				return tmp6
			}
			tmp7 := (!pyEq(v_left, v_right))
			if !pyTruthy(tmp7) {
				return tmp7
			}
			tmp8 := (!pyEq(pySetOf(v_left, v_right), pySetOf("member", "user")))
			if !pyTruthy(tmp8) {
				return tmp8
			}
			tmp9 := (!pyIn("mentionable", pySetOf(v_left, v_right)))
			if !pyTruthy(tmp9) {
				return tmp9
			}
			tmp10 := (!pyIn("list", pySetOf(v_left, v_right)))
			if !pyTruthy(tmp10) {
				return tmp10
			}
			tmp11 := (!pyIn("record", pySetOf(v_left, v_right)))
			return tmp11
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"比べる値の型が合っていません。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "boolean"
	}
	if pyTruthy((pyIn(v_op, pySetOf("<", "<=", ">", ">=")))) {
		if pyTruthy(func() interface{} {
			tmp12 := (!pyIn(v_left, pySetOf("number", "string", "unknown")))
			if pyTruthy(tmp12) {
				return tmp12
			}
			tmp13 := (!pyIn(v_right, pySetOf("number", "string", "unknown")))
			return tmp13
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"大小を比べられるのは数値か文字列です。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp14 := (!pyEq(v_left, "unknown"))
			if !pyTruthy(tmp14) {
				return tmp14
			}
			tmp15 := (!pyEq(v_right, "unknown"))
			if !pyTruthy(tmp15) {
				return tmp15
			}
			tmp16 := (!pyEq(v_left, v_right))
			return tmp16
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"比べる値の型が合っていません。", pyGetAttr(v_expr, "line")}, pyKwDict())))
		}
		return "boolean"
	}
	if pyTruthy((pyEq(v_op, "+"))) {
		if pyTruthy(func() interface{} {
			tmp17 := (pyEq(v_left, "record"))
			if !pyTruthy(tmp17) {
				return tmp17
			}
			tmp18 := (pyIn(v_right, pySetOf("record", "unknown")))
			return tmp18
		}()) {
			return "record"
		}
		if pyTruthy(func() interface{} {
			tmp19 := (pyEq(v_right, "record"))
			if !pyTruthy(tmp19) {
				return tmp19
			}
			tmp20 := (pyEq(v_left, "unknown"))
			return tmp20
		}()) {
			return "record"
		}
		if pyTruthy(func() interface{} {
			tmp21 := (pyEq(v_left, "list"))
			if !pyTruthy(tmp21) {
				return tmp21
			}
			tmp22 := (pyIn(v_right, pySetOf("list", "unknown")))
			return tmp22
		}()) {
			return "list"
		}
		if pyTruthy(func() interface{} {
			tmp23 := (pyEq(v_right, "list"))
			if !pyTruthy(tmp23) {
				return tmp23
			}
			tmp24 := (pyEq(v_left, "unknown"))
			return tmp24
		}()) {
			return "list"
		}
		if pyTruthy(func() interface{} {
			tmp25 := (pyEq(v_left, "string"))
			if pyTruthy(tmp25) {
				return tmp25
			}
			tmp26 := (pyEq(v_right, "string"))
			return tmp26
		}()) {
			return "string"
		}
		if pyTruthy(func() interface{} {
			tmp27 := (pyIn(v_left, pySetOf("number", "unknown")))
			if !pyTruthy(tmp27) {
				return tmp27
			}
			tmp28 := (pyIn(v_right, pySetOf("number", "unknown")))
			return tmp28
		}()) {
			return "number"
		}
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"+ の両側は数値か文字列にしてください。", pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	if pyTruthy(func() interface{} {
		tmp29 := (pyEq(v_op, "*"))
		if !pyTruthy(tmp29) {
			return tmp29
		}
		tmp30 := (pyIn(v_left, pySetOf("string", "list")))
		if !pyTruthy(tmp30) {
			return tmp30
		}
		tmp31 := (pyIn(v_right, pySetOf("number", "unknown")))
		return tmp31
	}()) {
		return v_left
	}
	if pyTruthy(func() interface{} {
		tmp32 := (!pyIn(v_left, pySetOf("number", "unknown")))
		if pyTruthy(tmp32) {
			return tmp32
		}
		tmp33 := (!pyIn(v_right, pySetOf("number", "unknown")))
		return tmp33
	}()) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_op) + " の両側は数値にしてください。"), pyGetAttr(v_expr, "line")}, pyKwDict())))
	}
	return "number"
}

func fn_checker_Checker__warn_token_like(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_text := pyPos(args, 1, "text", pyMissing)
	_ = v_text
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	var v_location interface{}
	_ = v_location
	if pyTruthy(pyCall(pyGetAttr(g_checker__TOKEN_LIKE, "search"), pyMakeArgs([]interface{}{v_text}, pyKwDict()))) {
		v_location = func() interface{} {
			if pyTruthy(pyGetAttr(pyGetAttr(v_self, "program"), "filename")) {
				return (pyStr(pyGetAttr(pyGetAttr(v_self, "program"), "filename")) + ":" + pyStr(v_line))
			}
			return (pyStr(v_line) + "行目")
		}()
		_ = pyCall(pyGetAttr(pyGetAttr(v_self, "warnings"), "append"), pyMakeArgs([]interface{}{(pyStr(v_location) + ": トークンらしき文字列があります。トークンはコードへ書かず、環境変数 DISCORD_TOKEN を使ってください。")}, pyKwDict()))
	}
	return nil
}

func fn_checker_check_program(args *pyArgs) interface{} {
	v_program := pyPos(args, 0, "program", pyMissing)
	_ = v_program
	return pyCall(pyGetAttr(pyCall(pyClasses["Checker"], pyMakeArgs([]interface{}{v_program}, pyKwDict())), "check"), pyMakeArgs([]interface{}{}, pyKwDict()))
}

func init() {
	pyClasses["CheckResult"] = &pyClass{name: "CheckResult", methods: map[string]*pyFunc{}}
	pyClasses["Checker"] = &pyClass{name: "Checker", methods: map[string]*pyFunc{"__init__": {name: "__init__", fn: fn_checker_Checker___init__}, "error": {name: "error", fn: fn_checker_Checker_error}, "check": {name: "check", fn: fn_checker_Checker_check}, "_check_declared_body": {name: "_check_declared_body", fn: fn_checker_Checker__check_declared_body}, "_check_stores": {name: "_check_stores", fn: fn_checker_Checker__check_stores}, "_check_histories": {name: "_check_histories", fn: fn_checker_Checker__check_histories}, "_check_functions": {name: "_check_functions", fn: fn_checker_Checker__check_functions}, "_inject_store_scope": {name: "_inject_store_scope", fn: fn_checker_Checker__inject_store_scope}, "_check_schedules": {name: "_check_schedules", fn: fn_checker_Checker__check_schedules}, "_check_reminders": {name: "_check_reminders", fn: fn_checker_Checker__check_reminders}, "_check_modals": {name: "_check_modals", fn: fn_checker_Checker__check_modals}, "_check_modal_field": {name: "_check_modal_field", fn: fn_checker_Checker__check_modal_field}, "_check_component_handlers": {name: "_check_component_handlers", fn: fn_checker_Checker__check_component_handlers}, "_check_bot_settings": {name: "_check_bot_settings", fn: fn_checker_Checker__check_bot_settings}, "_check_presence_values": {name: "_check_presence_values", fn: fn_checker_Checker__check_presence_values}, "_check_prefix_text": {name: "_check_prefix_text", fn: fn_checker_Checker__check_prefix_text}, "_check_all_commands": {name: "_check_all_commands", fn: fn_checker_Checker__check_all_commands}, "_check_command_name": {name: "_check_command_name", fn: fn_checker_Checker__check_command_name}, "_check_group": {name: "_check_group", fn: fn_checker_Checker__check_group}, "_check_command_settings": {name: "_check_command_settings", fn: fn_checker_Checker__check_command_settings}, "_check_localizations": {name: "_check_localizations", fn: fn_checker_Checker__check_localizations}, "_check_command": {name: "_check_command", fn: fn_checker_Checker__check_command}, "_check_option": {name: "_check_option", fn: fn_checker_Checker__check_option}, "_check_default": {name: "_check_default", fn: fn_checker_Checker__check_default}, "_check_declared_permissions": {name: "_check_declared_permissions", fn: fn_checker_Checker__check_declared_permissions}, "_check_permissions": {name: "_check_permissions", fn: fn_checker_Checker__check_permissions}, "_require_permission": {name: "_require_permission", fn: fn_checker_Checker__require_permission}, "_require_voice_intent": {name: "_require_voice_intent", fn: fn_checker_Checker__require_voice_intent}, "_check_body": {name: "_check_body", fn: fn_checker_Checker__check_body}, "_check_statement": {name: "_check_statement", fn: fn_checker_Checker__check_statement}, "_check_assign": {name: "_check_assign", fn: fn_checker_Checker__check_assign}, "_check_permission_list": {name: "_check_permission_list", fn: fn_checker_Checker__check_permission_list}, "_check_leave_guild": {name: "_check_leave_guild", fn: fn_checker_Checker__check_leave_guild}, "_check_action": {name: "_check_action", fn: fn_checker_Checker__check_action}, "_check_datetime_text": {name: "_check_datetime_text", fn: fn_checker_Checker__check_datetime_text}, "_check_asset_path": {name: "_check_asset_path", fn: fn_checker_Checker__check_asset_path}, "_check_string_list_literal": {name: "_check_string_list_literal", fn: fn_checker_Checker__check_string_list_literal}, "_check_audio_path": {name: "_check_audio_path", fn: fn_checker_Checker__check_audio_path}, "_require_declared": {name: "_require_declared", fn: fn_checker_Checker__require_declared}, "_check_media_send": {name: "_check_media_send", fn: fn_checker_Checker__check_media_send}, "_check_media_url": {name: "_check_media_url", fn: fn_checker_Checker__check_media_url}, "_check_send_options": {name: "_check_send_options", fn: fn_checker_Checker__check_send_options}, "_check_purge": {name: "_check_purge", fn: fn_checker_Checker__check_purge}, "_check_payload": {name: "_check_payload", fn: fn_checker_Checker__check_payload}, "_check_button": {name: "_check_button", fn: fn_checker_Checker__check_button}, "_check_select": {name: "_check_select", fn: fn_checker_Checker__check_select}, "_check_select_options": {name: "_check_select_options", fn: fn_checker_Checker__check_select_options}, "_check_poll": {name: "_check_poll", fn: fn_checker_Checker__check_poll}, "_check_layout": {name: "_check_layout", fn: fn_checker_Checker__check_layout}, "_check_url": {name: "_check_url", fn: fn_checker_Checker__check_url}, "_check_embed": {name: "_check_embed", fn: fn_checker_Checker__check_embed}, "_check_text_expr": {name: "_check_text_expr", fn: fn_checker_Checker__check_text_expr}, "_require_literal": {name: "_require_literal", fn: fn_checker_Checker__require_literal}, "_check_expr": {name: "_check_expr", fn: fn_checker_Checker__check_expr}, "_check_call": {name: "_check_call", fn: fn_checker_Checker__check_call}, "_check_permission_name_literal": {name: "_check_permission_name_literal", fn: fn_checker_Checker__check_permission_name_literal}, "_check_community_builtin": {name: "_check_community_builtin", fn: fn_checker_Checker__check_community_builtin}, "_check_builtin": {name: "_check_builtin", fn: fn_checker_Checker__check_builtin}, "_check_http_builtin": {name: "_check_http_builtin", fn: fn_checker_Checker__check_http_builtin}, "_check_media_builtin": {name: "_check_media_builtin", fn: fn_checker_Checker__check_media_builtin}, "_check_message_builtin": {name: "_check_message_builtin", fn: fn_checker_Checker__check_message_builtin}, "_check_history_limit": {name: "_check_history_limit", fn: fn_checker_Checker__check_history_limit}, "_check_history_options": {name: "_check_history_options", fn: fn_checker_Checker__check_history_options}, "_check_binary": {name: "_check_binary", fn: fn_checker_Checker__check_binary}, "_warn_token_like": {name: "_warn_token_like", fn: fn_checker_Checker__warn_token_like}}}
	g_checker__TIMEZONES = nil
	g_checker_KNOWN_INTENTS = pySetOf("guilds", "guild_members", "guild_moderation", "guild_emojis_and_stickers", "guild_integrations", "guild_webhooks", "guild_invites", "guild_voice_states", "guild_presences", "guild_messages", "guild_reactions", "guild_typing", "direct_messages", "direct_reactions", "direct_typing", "message_content", "guild_scheduled_events", "auto_moderation_configuration", "auto_moderation_execution", "guild_polls", "direct_polls")
	g_checker_OPTION_TYPES = pySetOf("string", "number", "integer", "boolean", "member", "channel", "text_channel", "voice_channel", "role", "user", "mentionable", "attachment")
	g_checker_PARAM_TYPES = pySetOf("unknown", "string", "number", "boolean", "list", "record", "dict", "datetime", "member", "user", "channel", "guild", "role", "message", "mentionable", "attachment", "thread", "invite", "emoji", "sticker", "presence", "scheduled_event", "automod_rule", "automod_execution", "audit_log_entry", "webhook", "forum_tag", "stage_instance", "soundboard_sound", "file", "recording", "transcript")
	g_checker_REMINDER_PARAM_TYPES = pySetOf("unknown", "string", "number", "boolean", "list", "record", "dict", "datetime")
	g_checker_STORE_TYPES = pySetOf("string", "number", "boolean", "dict")
	g_checker_OPTION_TYPE_MAP = pyDictOf("string", "string", "number", "number", "integer", "number", "boolean", "boolean", "member", "member", "channel", "channel", "text_channel", "channel", "voice_channel", "channel", "role", "role", "user", "user", "mentionable", "mentionable", "attachment", "attachment")
	g_checker__MEMBER_PROPS = pyDictOf("id", "string", "name", "string", "username", "string", "global_name", "string", "display_name", "string", "nickname", "string", "nick", "string", "mention", "string", "bot", "boolean", "avatar_url", "string", "created_at", "string", "joined_at", "string", "roles", "list", "role_count", "number", "role_names", "list", "top_role", "role", "color", "string", "guild", "guild", "voice_channel", "channel", "status", "string", "activity", "string", "activities", "list", "presence", "presence", "pending", "boolean", "premium_since", "string", "timed_out_until", "string", "is_on_mobile", "boolean", "voice_mute", "boolean", "voice_deaf", "boolean", "permissions", "list")
	g_checker__CHANNEL_PROPS = pyDictOf("id", "string", "name", "string", "mention", "string", "type", "string", "voice", "boolean", "topic", "string", "guild", "guild", "position", "number", "category", "channel", "category_id", "string", "slowmode_delay", "number", "nsfw", "boolean", "created_at", "string", "jump_url", "string", "member_count", "number", "members", "list", "overwrites", "list", "parent", "channel", "available_tags", "list", "applied_tags", "list", "default_sort_order", "string", "default_layout", "string", "require_tag", "boolean", "default_thread_slowmode", "number", "default_reaction_emoji", "string", "stage_instance", "stage_instance")
	g_checker_PROPERTIES = pyDictOf("message", pyDictOf("id", "string", "content", "string", "clean_content", "string", "author", "member", "channel", "channel", "guild", "guild", "pinned", "boolean", "jump_url", "string", "created_at", "string", "edited_at", "string", "edited", "boolean", "reference", "message", "reference_id", "string", "attachments", "list", "attachment_count", "number", "embeds", "list", "embed_count", "number", "reactions", "list", "reaction_count", "number", "mentions", "list", "mention_count", "number", "role_mentions", "list", "channel_mentions", "list", "mention_everyone", "boolean", "type", "string", "system", "boolean", "tts", "boolean", "webhook_id", "string", "poll", "poll", "stickers", "list", "sticker_count", "number"), "poll", pyDictOf("question", "string", "answers", "list", "answer_count", "number", "total_votes", "number", "multiple", "boolean", "expires_at", "string", "finalized", "boolean", "victor", "string"), "member", pyCall(&pyType{name: "dict"}, pyMakeArgs([]interface{}{g_checker__MEMBER_PROPS}, pyKwDict())), "user", pyCall(&pyType{name: "dict"}, pyMakeArgs([]interface{}{g_checker__MEMBER_PROPS}, pyKwDict())), "channel", pyCall(&pyType{name: "dict"}, pyMakeArgs([]interface{}{g_checker__CHANNEL_PROPS}, pyKwDict())), "thread", pyDictOf(&pyStar{value: g_checker__CHANNEL_PROPS}, "parent", "channel", "owner", "member", "archived", "boolean", "locked", "boolean", "private", "boolean", "auto_archive_duration", "number", "message_count", "number", "archived_at", "string", "applied_tags", "list", "tag_names", "list", "pinned", "boolean", "invitable", "boolean"), "guild", pyDictOf("id", "string", "name", "string", "description", "string", "icon_url", "string", "banner_url", "string", "splash_url", "string", "discovery_splash_url", "string", "system_channel_flags", "list", "created_at", "string", "member_count", "number", "owner", "member", "role_count", "number", "channel_count", "number", "emoji_count", "number", "sticker_count", "number", "premium_tier", "number", "boost_count", "number", "members", "list", "roles", "list", "channels", "list", "categories", "list", "text_channels", "list", "voice_channels", "list", "threads", "list", "emojis", "list", "stickers", "list", "scheduled_events", "list", "automod_rules", "list", "soundboard_sounds", "list", "stage_instances", "list", "forums", "list", "stage_channels", "list", "afk_channel", "channel", "afk_timeout", "number", "system_channel", "channel", "rules_channel", "channel", "public_updates_channel", "channel", "verification_level", "string", "default_notifications", "string", "explicit_content_filter", "string", "preferred_locale", "string", "premium_progress_bar_enabled", "boolean", "features", "list"), "role", pyDictOf("id", "string", "name", "string", "mention", "string", "color", "string", "position", "number", "managed", "boolean", "hoist", "boolean", "mentionable", "boolean", "created_at", "string", "member_count", "number", "members", "list", "permissions", "list", "icon_url", "string", "unicode_emoji", "string", "is_default", "boolean", "guild", "guild"), "reaction", pyDictOf("emoji", "string", "emoji_id", "string", "emoji_name", "string", "animated", "boolean", "custom", "boolean", "me", "boolean", "count", "number", "message", "message", "member", "member", "channel", "channel", "guild", "guild"), "voice_state", pyDictOf("channel", "channel", "self_mute", "boolean", "self_deaf", "boolean", "mute", "boolean", "deaf", "boolean", "streaming", "boolean", "video", "boolean", "suppress", "boolean", "requested_to_speak_at", "string"), "mentionable", pyDictOf("id", "string", "name", "string", "mention", "string", "kind", "string"), "attachment", pyDictOf("id", "string", "filename", "string", "size", "number", "content_type", "string", "url", "string", "width", "number", "height", "number", "description", "string", "proxy_url", "string", "extension", "string", "spoiler", "boolean", "ephemeral", "boolean", "duration_seconds", "number", "is_image", "boolean", "is_video", "boolean", "is_audio", "boolean", "is_gif", "boolean"), "file", pyDictOf("path", "string", "filename", "string", "size", "number", "content_type", "string", "extension", "string", "spoiler", "boolean", "description", "string", "width", "number", "height", "number", "is_image", "boolean", "is_video", "boolean", "is_audio", "boolean", "is_gif", "boolean"), "recording", pyDictOf("path", "string", "filename", "string", "size", "number", "duration_seconds", "number", "channel", "channel", "guild", "guild", "member_count", "number", "transcribed", "boolean", "deleted", "boolean"), "transcript", pyDictOf("text", "string", "language", "string", "duration_seconds", "number", "member", "member", "channel", "channel", "guild", "guild", "recording", "recording"), "interaction", pyDictOf("id", "string", "member", "member", "author", "member", "channel", "channel", "guild", "guild"), "bot", pyDictOf("name", "string", "id", "string", "mention", "string", "avatar_url", "string", "status", "string", "activity", "string", "shard_count", "number", "shard_ids", "list", "timezone", "string", "ping", "number", "uptime", "number"), "component", pyDictOf("id", "string"), "voice", pyDictOf("connected", "boolean", "playing", "boolean", "paused", "boolean", "channel", "channel", "queue_count", "number", "current", "string", "recording", "boolean", "transcribing", "boolean", "listening", "boolean"), "track", pyDictOf("title", "string", "kind", "string"), "invite", pyDictOf("code", "string", "url", "string", "channel", "channel", "guild", "guild", "inviter", "member", "uses", "number", "max_uses", "number", "max_age", "number", "temporary", "boolean", "created_at", "string", "expires_at", "string"), "emoji", pyDictOf("id", "string", "name", "string", "mention", "string", "url", "string", "animated", "boolean", "available", "boolean", "managed", "boolean", "require_colons", "boolean", "created_at", "string", "guild", "guild", "roles", "list"), "sticker", pyDictOf("id", "string", "name", "string", "description", "string", "format", "string", "url", "string", "available", "boolean", "tags", "string", "emoji", "string", "guild", "guild"), "presence", pyDictOf("status", "string", "activity", "string", "activities", "list", "member", "member", "guild", "guild", "mobile_status", "string", "desktop_status", "string", "web_status", "string"), "scheduled_event", pyDictOf("id", "string", "name", "string", "description", "string", "location", "string", "channel", "channel", "guild", "guild", "creator", "member", "start_at", "string", "end_at", "string", "status", "string", "entity_type", "string", "user_count", "number", "cover_url", "string", "url", "string", "created_at", "string", "privacy_level", "string"), "automod_rule", pyDictOf("id", "string", "name", "string", "guild", "guild", "enabled", "boolean", "event_type", "string", "trigger_type", "string", "actions", "list", "exempt_role_ids", "list", "exempt_channel_ids", "list", "keywords", "list", "regex_patterns", "list", "presets", "list", "allow_list", "list", "mention_limit", "number", "mention_raid_protection", "boolean", "creator", "member"), "automod_execution", pyDictOf("rule_id", "string", "rule_name", "string", "action_type", "string", "member", "member", "user", "member", "channel", "channel", "guild", "guild", "message_id", "string", "content", "string", "matched_keyword", "string", "matched_content", "string", "alert_message_id", "string"), "audit_log_entry", pyDictOf("id", "string", "action", "string", "category", "string", "user", "member", "member", "member", "target_id", "string", "target_type", "string", "reason", "string", "created_at", "string", "guild", "guild"), "webhook", pyDictOf("id", "string", "name", "string", "channel", "channel", "guild", "guild", "avatar_url", "string", "created_at", "string", "type", "string"), "forum_tag", pyDictOf("id", "string", "name", "string", "emoji", "string", "moderated", "boolean", "channel", "channel", "guild", "guild"), "stage_instance", pyDictOf("id", "string", "topic", "string", "privacy_level", "string", "channel", "channel", "guild", "guild", "scheduled_event", "scheduled_event"), "soundboard_sound", pyDictOf("id", "string", "name", "string", "volume", "number", "emoji", "string", "url", "string", "available", "boolean", "created_at", "string", "guild", "guild", "creator", "member"))
	g_checker_CONTEXTS = pyDictOf("ready", pyDictOf("bot", "bot"), "message", pyDictOf("message", "message", "author", "member", "member", "member", "channel", "channel", "guild", "guild", "bot", "bot"), "command", pyDictOf("interaction", "interaction", "member", "member", "author", "member", "channel", "channel", "guild", "guild", "bot", "bot"), "prefix_command", pyDictOf("message", "message", "author", "member", "member", "member", "channel", "channel", "guild", "guild", "bot", "bot"), "button", pyDictOf("interaction", "interaction", "member", "member", "author", "member", "channel", "channel", "guild", "guild", "bot", "bot", "message", "message", "component", "component"), "select", pyDictOf("interaction", "interaction", "member", "member", "author", "member", "channel", "channel", "guild", "guild", "bot", "bot", "message", "message", "component", "component", "selected", "string", "selected_count", "number", "selected_items", "list", "selected_ids", "list"), "modal", pyDictOf("interaction", "interaction", "member", "member", "author", "member", "channel", "channel", "guild", "guild", "bot", "bot"), "member_join", pyDictOf("member", "member", "guild", "guild", "bot", "bot"), "member_leave", pyDictOf("member", "member", "guild", "guild", "bot", "bot"), "member_update", pyDictOf("member", "member", "before", "member", "after", "member", "guild", "guild", "bot", "bot"), "message_edit", pyDictOf("message", "message", "before", "message", "after", "message", "author", "member", "member", "member", "channel", "channel", "guild", "guild", "bot", "bot"), "message_delete", pyDictOf("message", "message", "author", "member", "member", "member", "channel", "channel", "guild", "guild", "bot", "bot"), "reaction_add", pyDictOf("reaction", "reaction", "message", "message", "member", "member", "author", "member", "channel", "channel", "guild", "guild", "bot", "bot"), "reaction_remove", pyDictOf("reaction", "reaction", "message", "message", "member", "member", "author", "member", "channel", "channel", "guild", "guild", "bot", "bot"), "voice_state", pyDictOf("member", "member", "before", "voice_state", "after", "voice_state", "channel", "channel", "guild", "guild", "bot", "bot"), "channel_create", pyDictOf("channel", "channel", "guild", "guild", "bot", "bot"), "channel_delete", pyDictOf("channel", "channel", "guild", "guild", "bot", "bot"), "channel_update", pyDictOf("channel", "channel", "before", "channel", "after", "channel", "guild", "guild", "bot", "bot"), "role_create", pyDictOf("role", "role", "guild", "guild", "bot", "bot"), "role_delete", pyDictOf("role", "role", "guild", "guild", "bot", "bot"), "role_update", pyDictOf("role", "role", "before", "role", "after", "role", "guild", "guild", "bot", "bot"), "guild_join", pyDictOf("guild", "guild", "bot", "bot"), "guild_leave", pyDictOf("guild", "guild", "bot", "bot"), "playback_end", pyDictOf("guild", "guild", "bot", "bot", "track", "track"), "message_bulk_delete", pyDictOf("messages", "list", "message_count", "number", "channel", "channel", "guild", "guild", "bot", "bot"), "thread_create", pyDictOf("thread", "thread", "channel", "thread", "guild", "guild", "bot", "bot"), "thread_delete", pyDictOf("thread", "thread", "channel", "thread", "guild", "guild", "bot", "bot"), "thread_update", pyDictOf("thread", "thread", "channel", "thread", "before", "thread", "after", "thread", "guild", "guild", "bot", "bot"), "thread_member_join", pyDictOf("thread", "thread", "channel", "thread", "member", "member", "guild", "guild", "bot", "bot"), "thread_member_leave", pyDictOf("thread", "thread", "channel", "thread", "member", "member", "guild", "guild", "bot", "bot"), "invite_create", pyDictOf("invite", "invite", "channel", "channel", "guild", "guild", "bot", "bot"), "invite_delete", pyDictOf("invite", "invite", "channel", "channel", "guild", "guild", "bot", "bot"), "emoji_update", pyDictOf("guild", "guild", "before", "list", "after", "list", "emojis", "list", "bot", "bot"), "sticker_update", pyDictOf("guild", "guild", "before", "list", "after", "list", "stickers", "list", "bot", "bot"), "presence_update", pyDictOf("member", "member", "before", "presence", "after", "presence", "presence", "presence", "guild", "guild", "bot", "bot"), "typing_start", pyDictOf("member", "member", "author", "member", "channel", "channel", "guild", "guild", "bot", "bot", "started_at", "string"), "webhook_update", pyDictOf("channel", "channel", "guild", "guild", "bot", "bot"), "scheduled_event_create", pyDictOf("event", "scheduled_event", "scheduled_event", "scheduled_event", "channel", "channel", "guild", "guild", "bot", "bot"), "scheduled_event_update", pyDictOf("event", "scheduled_event", "scheduled_event", "scheduled_event", "before", "scheduled_event", "after", "scheduled_event", "channel", "channel", "guild", "guild", "bot", "bot"), "scheduled_event_delete", pyDictOf("event", "scheduled_event", "scheduled_event", "scheduled_event", "channel", "channel", "guild", "guild", "bot", "bot"), "scheduled_event_start", pyDictOf("event", "scheduled_event", "scheduled_event", "scheduled_event", "channel", "channel", "guild", "guild", "bot", "bot"), "scheduled_event_end", pyDictOf("event", "scheduled_event", "scheduled_event", "scheduled_event", "channel", "channel", "guild", "guild", "bot", "bot"), "automod_rule_create", pyDictOf("rule", "automod_rule", "guild", "guild", "bot", "bot"), "automod_rule_update", pyDictOf("rule", "automod_rule", "before", "automod_rule", "after", "automod_rule", "guild", "guild", "bot", "bot"), "automod_rule_delete", pyDictOf("rule", "automod_rule", "guild", "guild", "bot", "bot"), "automod_execution", pyDictOf("execution", "automod_execution", "rule", "automod_rule", "member", "member", "author", "member", "channel", "channel", "guild", "guild", "bot", "bot"), "audit_log_create", pyDictOf("entry", "audit_log_entry", "member", "member", "author", "member", "guild", "guild", "bot", "bot"), "transcription", pyDictOf("transcript", "transcript", "member", "member", "author", "member", "channel", "channel", "guild", "guild", "bot", "bot"), "recording_end", pyDictOf("recording", "recording", "channel", "channel", "guild", "guild", "bot", "bot"), "disconnect", pyDictOf("bot", "bot", "disconnect_count", "number"), "reconnect", pyDictOf("bot", "bot", "reconnect_count", "number"))
	for _, tmp1 := range pyIter(pyCall(pyGetAttr(g_checker_CONTEXTS, "values"), pyMakeArgs([]interface{}{}, pyKwDict()))) {
		g_checker__context = tmp1
		if pyTruthy((pyIn("guild", g_checker__context))) {
			tmp2 := "voice"
			pySetIndex(g_checker__context, "voice", tmp2)
		}
	}
	g_checker_PERMISSIONS = g_commands_PERMISSION_NAMES
	g_checker_ACTION_PERMISSIONS = pyDictOf("kick", "kick_members", "ban", "ban_members", "unban", "ban_members", "timeout", "moderate_members", "remove_timeout", "moderate_members", "add_role", "manage_roles", "remove_role", "manage_roles", "delete_role", "manage_roles", "create_role", "manage_roles", "edit_role", "manage_roles", "delete_channel", "manage_channels", "create_channel", "manage_channels", "rename_channel", "manage_channels", "set_topic", "manage_channels", "edit_channel", "manage_channels", "set_channel_overwrite", "manage_roles", "clear_channel_overwrite", "manage_roles", "set_nickname", "manage_nicknames", "create_invite", "create_instant_invite", "delete_invite", "manage_guild", "list_invites", "manage_guild", "create_webhook", "manage_webhooks", "delete_webhook", "manage_webhooks", "edit_webhook", "manage_webhooks", "list_webhooks", "manage_webhooks", "pin", "manage_messages", "unpin", "manage_messages", "delete_message", "manage_messages", "purge_messages", "manage_messages", "end_poll", "manage_messages", "clear_reactions", "manage_messages", "join_thread", "send_messages_in_threads", "leave_thread", "send_messages_in_threads", "add_thread_member", "manage_threads", "remove_thread_member", "manage_threads", "archive_thread", "manage_threads", "unarchive_thread", "manage_threads", "lock_thread", "manage_threads", "unlock_thread", "manage_threads", "edit_thread", "manage_threads", "delete_thread", "manage_threads", "add_thread_tags", "manage_threads", "remove_thread_tags", "manage_threads", "set_thread_tags", "manage_threads", "create_thread", "create_public_threads", "create_private_thread", "create_private_threads", "create_forum_post", "create_public_threads", "create_forum_tag", "manage_channels", "edit_forum_tag", "manage_channels", "delete_forum_tag", "manage_channels", "crosspost", "manage_messages", "start_stage", "manage_channels", "edit_stage", "manage_channels", "end_stage", "manage_channels", "invite_speaker", "mute_members", "move_to_audience", "mute_members", "create_scheduled_event", "manage_events", "edit_scheduled_event", "manage_events", "delete_scheduled_event", "manage_events", "start_scheduled_event", "manage_events", "end_scheduled_event", "manage_events", "cancel_scheduled_event", "manage_events", "fetch_audit_logs", "view_audit_log", "create_automod_rule", "manage_guild", "edit_automod_rule", "manage_guild", "delete_automod_rule", "manage_guild", "list_automod_rules", "manage_guild", "edit_guild", "manage_guild", "create_emoji", "create_expressions", "edit_emoji", "manage_expressions", "delete_emoji", "manage_expressions", "create_sticker", "create_expressions", "edit_sticker", "manage_expressions", "delete_sticker", "manage_expressions", "create_soundboard_sound", "create_expressions", "edit_soundboard_sound", "manage_expressions", "delete_soundboard_sound", "manage_expressions", "play_soundboard_sound", "use_soundboard", "mute_member", "mute_members", "unmute_member", "mute_members", "deafen_member", "deafen_members", "undeafen_member", "deafen_members", "move_member", "move_members", "disconnect_member", "move_members", "remove_user_reaction", "manage_messages", "clear_reaction", "manage_messages", "edit_channel_overwrite", "manage_roles", "sync_channel_permissions", "manage_roles", "lock_channel", "manage_roles", "unlock_channel", "manage_roles", "send_sticker", "use_external_stickers", "start_recording", "connect", "stop_recording", "connect", "join_voice", "connect", "leave_voice", "connect", "play", "speak", "speak", "speak")
	g_checker_EVENT_INTENTS = pyDictOf("member_join", "guild_members", "member_leave", "guild_members", "member_update", "guild_members", "message", "guild_messages", "message_edit", "guild_messages", "message_delete", "guild_messages", "reaction_add", "guild_reactions", "reaction_remove", "guild_reactions", "voice_state", "guild_voice_states", "channel_create", "guilds", "channel_delete", "guilds", "channel_update", "guilds", "role_create", "guilds", "role_delete", "guilds", "role_update", "guilds", "guild_join", "guilds", "guild_leave", "guilds", "playback_end", "guild_voice_states", "message_bulk_delete", "guild_messages", "thread_create", "guilds", "thread_delete", "guilds", "thread_update", "guilds", "thread_member_join", "guild_members", "thread_member_leave", "guild_members", "invite_create", "guild_invites", "invite_delete", "guild_invites", "emoji_update", "guild_emojis_and_stickers", "sticker_update", "guild_emojis_and_stickers", "presence_update", "guild_presences", "typing_start", "guild_typing", "webhook_update", "guild_webhooks", "scheduled_event_create", "guild_scheduled_events", "scheduled_event_update", "guild_scheduled_events", "scheduled_event_delete", "guild_scheduled_events", "scheduled_event_start", "guild_scheduled_events", "scheduled_event_end", "guild_scheduled_events", "automod_rule_create", "auto_moderation_configuration", "automod_rule_update", "auto_moderation_configuration", "automod_rule_delete", "auto_moderation_configuration", "automod_execution", "auto_moderation_execution", "audit_log_create", "guild_moderation", "transcription", "guild_voice_states", "recording_end", "guild_voice_states")
	g_checker_GUILD_CONTEXTS = pySetOf("schedule", "member_join", "member_leave", "member_update", "reaction_add", "reaction_remove", "voice_state", "channel_create", "channel_delete", "channel_update", "role_create", "role_delete", "role_update", "guild_join", "guild_leave", "playback_end", "message_bulk_delete", "thread_create", "thread_delete", "thread_update", "thread_member_join", "thread_member_leave", "invite_create", "invite_delete", "emoji_update", "sticker_update", "presence_update", "webhook_update", "scheduled_event_create", "scheduled_event_update", "scheduled_event_delete", "scheduled_event_start", "scheduled_event_end", "automod_rule_create", "automod_rule_update", "automod_rule_delete", "automod_execution", "audit_log_create", "transcription", "recording_end")
	g_checker_VOICE_ACTIONS = pySetOf("join_voice", "leave_voice", "play", "speak", "pause_playback", "resume_playback", "stop_playback", "start_recording", "stop_recording")
	g_checker_AUDIO_EXTENSIONS = pySetOf(".mp3", ".wav", ".ogg", ".opus", ".m4a", ".flac", ".webm")
	g_checker__COMMAND_NAME = pyCall(pyGetAttr(&pyModule{name: "re"}, "compile"), pyMakeArgs([]interface{}{"^[a-z0-9_-]{1,32}$"}, pyKwDict()))
	g_checker__TOKEN_LIKE = pyCall(pyGetAttr(&pyModule{name: "re"}, "compile"), pyMakeArgs([]interface{}{"(?:[A-Za-z0-9_-]{24,}\\.[A-Za-z0-9_-]{6,}\\.[A-Za-z0-9_-]{27,}|mfa\\.[A-Za-z0-9_-]{20,})"}, pyKwDict()))
	g_checker__TYPE_NAMES_JA = pyDictOf("string", "文字列", "number", "数値", "boolean", "真偽値", "member", "メンバー", "channel", "チャンネル", "guild", "サーバー", "message", "メッセージ", "interaction", "インタラクション", "bot", "Bot", "component", "部品", "role", "ロール", "user", "ユーザー", "mentionable", "メンション対象", "attachment", "添付ファイル", "reaction", "リアクション", "voice_state", "VC状態", "voice", "音声", "track", "再生中の曲", "poll", "投票", "thread", "スレッド", "invite", "招待", "emoji", "絵文字", "sticker", "ステッカー", "presence", "プレゼンス", "scheduled_event", "スケジュールイベント", "automod_rule", "AutoModルール", "automod_execution", "AutoMod実行", "audit_log_entry", "監査ログ", "webhook", "Webhook", "forum_tag", "フォーラムタグ", "stage_instance", "ステージ", "soundboard_sound", "サウンドボード音声", "file", "ファイル", "recording", "録音", "transcript", "文字起こし", "none", "値なし", "unknown", "不明", "list", "リスト", "record", "辞書（レコード）", "dict", "辞書", "datetime", "日時", "store_guild", "サーバーの保存領域", "store_member", "メンバーの保存領域", "store_global", "全体の保存領域")
	g_checker_SELECT_KINDS = pySetOf("string", "user", "role", "channel", "mentionable")
	g_checker_CHANNEL_TYPES = pySetOf("text", "voice", "category", "news", "stage_voice", "forum", "media", "public_thread", "private_thread", "news_thread")
	g_checker_MODAL_FIELD_KINDS = pySetOf("text", "select", "user_select", "role_select", "channel_select", "mentionable_select", "file_upload")
	g_checker_MENTION_KINDS = pySetOf("users", "roles", "everyone", "replied_user")
	g_checker_MODAL_FILE_DEFAULT_MAX_SIZE = int64(10000000)
	g_checker_MODAL_FILE_MAX_SIZE = int64(25000000)
	g_checker_BUILTIN_NAMES = pyCall(&pyType{name: "frozenset"}, pyMakeArgs([]interface{}{pySetOf("random_int", "random_number", "chance", "choice", "random_choice", "shuffle", "count", "append", "push", "join", "first", "last", "sum", "keys", "store_entries", "store_sum", "store_count", "top_members", "append_record", "recent_records", "count_records", "find_channel", "find_role", "create_role", "fetch_message", "fetch_messages", "search_messages", "purge_messages", "create_channel", "member_store_for", "guild_store_for", "find_member", "search_members", "list_members", "fetch_member", "create_dm", "open_dm", "role_members", "list_roles", "search_roles", "list_channels", "search_channels", "list_categories", "create_invite", "list_invites", "create_webhook", "list_webhooks", "create_thread", "create_forum_post", "list_threads", "find_thread", "create_forum_tag", "list_forum_tags", "start_stage", "stage_instance", "create_scheduled_event", "list_scheduled_events", "find_scheduled_event", "fetch_audit_logs", "create_automod_rule", "list_automod_rules", "create_emoji", "list_emojis", "find_emoji", "create_sticker", "list_stickers", "find_sticker", "create_soundboard_sound", "list_soundboard_sounds", "find_soundboard_sound", "local_file", "spoiler_file", "download_attachment", "make_image", "process_image", "overlay_image", "frame_image", "image_info", "transcribe_file", "delete_recording", "reaction_users", "list_reaction_users", "guild_emoji", "emoji_mention", "has_permission", "has_any_permission", "has_all_permissions", "member_permissions", "bot_permissions", "has_role", "has_any_role", "has_all_roles", "is_owner", "is_administrator", "is_bot_owner", "bot_owner_ids", "env", "env_list", "env_set", "env_clear", "env_list_add", "env_list_remove", "env_list_reset", "list_channel_overwrites", "channel_overwrite", "first_attachment", "trim", "strip", "lower", "upper", "title_case", "capitalize", "reverse_text", "lines", "words", "is_blank", "starts_with", "ends_with", "index_of", "find_text", "last_index_of", "remove_prefix", "remove_suffix", "matches", "count_text", "replace", "split", "substring", "slice_text", "repeat_text", "pad_left", "pad_right", "truncate_text", "parse_number", "to_number", "to_text", "to_string", "format_number", "values", "dict_values", "entries", "dict_entries", "dict_get", "get_value", "dict_set", "set_value", "dict_remove", "remove_key", "delete_key", "dict_has", "has_key", "dict_merge", "merge_records", "merge", "dict_from_entries", "range", "enumerate", "sort_list", "sorted_list", "reverse_list", "reversed_list", "unique_list", "unique", "now", "now_text", "today", "current_time", "timestamp", "date_parts", "parse_datetime", "format_datetime", "add_seconds", "add_minutes", "add_hours", "add_days", "seconds_between", "minutes_between", "hours_between", "days_between", "is_before", "is_after", "weekday", "weekday_name", "is_today", "time_until", "duration_text", "http_get", "http_post", "http_put", "http_patch", "http_delete", "http_head", "http_request", "schedule_reminder", "cancel_reminder", "list_reminders", "reminder_count", "session_set", "session_get", "session_exists", "session_delete", "session_keys", "invite_join", "invite_leave", "invite_snapshot", "invite_stats", "invite_stats_for", "tts_speakers", "run_external", "replace_dict", "apply_dictionary", "round_number", "floor_number", "ceil_number", "percent", "format_percent", "clamp_number", "abs_number", "min_number", "max_number")}, pyKwDict()))
}
