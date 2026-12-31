// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/env_config.py と同じ手順。手で直さず
// 💡 runtimes/go/gen/compiler_gen.py で再生成すること
package main

var g_env_config_BOT_OWNER_NOTICE interface{}
var g_env_config_BOT_PERMISSION_NOTICE interface{}
var g_env_config_ENV_OVERRIDE_ITEM_LIMIT interface{}
var g_env_config_ENV_OVERRIDE_LIST_LIMIT interface{}
var g_env_config_ENV_OVERRIDE_VALUE_LIMIT interface{}
var g_env_config__ENV_NAME interface{}
var g_env_config__SECRET_NAMES interface{}
var g_env_config__SECRET_PARTS interface{}
var g_env_config__USER_ID interface{}

func fn_env_config_valid_env_name(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_name := pyPos(pos, kw, 0, "name", pyMissing)
	_ = v_name
	return pyTruthy(pyCall(pyGetAttr(g_env_config__ENV_NAME, "match"), []interface{}{v_name}, pyKwDict()))
}

func fn_env_config_is_secret_env_name(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_name := pyPos(pos, kw, 0, "name", pyMissing)
	_ = v_name
	var v_parts interface{}
	_ = v_parts
	if pyTruthy((pyIn(pyUpper(v_name), g_env_config__SECRET_NAMES))) {
		return true
	}
	v_parts = pyBuiltin("set", []interface{}{pySplit(pyUpper(v_name), "_", nil, "split")}, pyKwDict())
	return pyTruthy(pyBinOp("&", v_parts, g_env_config__SECRET_PARTS))
}

func fn_env_config_env_name_problem(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_name := pyPos(pos, kw, 0, "name", pyMissing)
	_ = v_name
	if pyTruthy(pyUnaryOp("not", fn_env_config_valid_env_name(nil, []interface{}{v_name}, pyKwDict()))) {
		return ("環境変数名 " + pyStr(v_name) + " の形が正しくありません。大文字の英字・数字・_ で書いてください（例: \"ALLOWED_GUILD_IDS\"）。")
	}
	if pyTruthy(fn_env_config_is_secret_env_name(nil, []interface{}{v_name}, pyKwDict())) {
		return ("環境変数 " + pyStr(v_name) + " は秘密情報らしい名前のため読めません。トークンや鍵は env では読めません。")
	}
	return nil
}

func fn_env_config_allowed_env_names(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_program := pyPos(pos, kw, 0, "program", pyMissing)
	_ = v_program
	var v_bot interface{}
	_ = v_bot
	v_bot = pyGetAttr(v_program, "bot")
	if pyTruthy((pyIs(v_bot, nil))) {
		return pyBuiltin("set", []interface{}{}, pyKwDict())
	}
	return pyBuiltin("set", []interface{}{pyGetAttr(v_bot, "env_allow")}, pyKwDict())
}

func fn_env_config_env_value(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_program := pyPos(pos, kw, 0, "program", pyMissing)
	_ = v_program
	v_name := pyPos(pos, kw, 1, "name", pyMissing)
	_ = v_name
	v_environ := pyPos(pos, kw, 2, "environ", pyMissing)
	_ = v_environ
	var v_value interface{}
	_ = v_value
	if pyTruthy((!pyIn(v_name, fn_env_config_allowed_env_names(nil, []interface{}{v_program}, pyKwDict())))) {
		return nil
	}
	if pyTruthy(fn_env_config_is_secret_env_name(nil, []interface{}{v_name}, pyKwDict())) {
		return nil
	}
	v_value = pyDictGet(v_environ, v_name, nil)
	return func() interface{} {
		if pyTruthy((pyIs(v_value, nil))) {
			return nil
		}
		return pyStr(v_value)
	}()
}

func fn_env_config_parse_env_list(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_value := pyPos(pos, kw, 0, "value", pyMissing)
	_ = v_value
	return func() interface{} {
		out := &pyList{}
		var v_part interface{}
		_ = v_part
		for _, tmp1 := range pyIter(pySplit(&pyModule{name: "re"}, "[,\\s]+", pyStrip(v_value, nil, 0), "split")) {
			v_part = tmp1
			if !pyTruthy(v_part) {
				continue
			}
			out.items = append(out.items, v_part)
		}
		return out
	}()
}

func fn_env_config_owner_configured(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_program := pyPos(pos, kw, 0, "program", pyMissing)
	_ = v_program
	var v_bot interface{}
	_ = v_bot
	v_bot = pyGetAttr(v_program, "bot")
	return pyTruthy(func() interface{} {
		tmp1 := v_bot
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := func() interface{} {
			tmp3 := pyGetAttr(v_bot, "owner_ids")
			if pyTruthy(tmp3) {
				return tmp3
			}
			tmp4 := pyGetAttr(v_bot, "owner_env")
			return tmp4
		}()
		return tmp2
	}())
}

func fn_env_config_resolve_owner_ids(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_program := pyPos(pos, kw, 0, "program", pyMissing)
	_ = v_program
	v_environ := pyPos(pos, kw, 1, "environ", pyMissing)
	_ = v_environ
	var v_bot interface{}
	_ = v_bot
	var v_found interface{}
	_ = v_found
	var v_part interface{}
	_ = v_part
	var v_raw interface{}
	_ = v_raw
	v_bot = pyGetAttr(v_program, "bot")
	if pyTruthy((pyIs(v_bot, nil))) {
		return pyBuiltin("set", []interface{}{}, pyKwDict())
	}
	v_found = func() interface{} {
		out := &pySet{}
		var v_owner_id interface{}
		_ = v_owner_id
		for _, tmp1 := range pyIter(pyGetAttr(v_bot, "owner_ids")) {
			v_owner_id = tmp1
			if !pyTruthy(pyCall(pyGetAttr(g_env_config__USER_ID, "match"), []interface{}{v_owner_id}, pyKwDict())) {
				continue
			}
			out.add(v_owner_id)
		}
		return out
	}()
	if pyTruthy(func() interface{} {
		tmp1 := pyGetAttr(v_bot, "owner_env")
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyUnaryOp("not", fn_env_config_is_secret_env_name(nil, []interface{}{pyGetAttr(v_bot, "owner_env")}, pyKwDict()))
		return tmp2
	}()) {
		v_raw = pyDictGet(v_environ, pyGetAttr(v_bot, "owner_env"), "")
		for _, tmp3 := range pyIter(fn_env_config_parse_env_list(nil, []interface{}{pyStr(v_raw)}, pyKwDict())) {
			v_part = tmp3
			if pyTruthy(pyCall(pyGetAttr(g_env_config__USER_ID, "match"), []interface{}{v_part}, pyKwDict())) {
				_ = pyAdd(v_found, v_part)
			}
		}
	}
	return v_found
}

func fn_env_config_is_bot_owner_id(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_program := pyPos(pos, kw, 0, "program", pyMissing)
	_ = v_program
	v_user_id := pyPos(pos, kw, 1, "user_id", pyMissing)
	_ = v_user_id
	v_environ := pyPos(pos, kw, 2, "environ", pyMissing)
	_ = v_environ
	var v_text interface{}
	_ = v_text
	v_text = pyStr(func() interface{} {
		tmp1 := v_user_id
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := ""
		return tmp2
	}())
	if pyTruthy(pyUnaryOp("not", v_text)) {
		return false
	}
	return (pyIn(v_text, fn_env_config_resolve_owner_ids(nil, []interface{}{v_program, v_environ}, pyKwDict())))
}

func fn_env_config_override_env_names(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_program := pyPos(pos, kw, 0, "program", pyMissing)
	_ = v_program
	var v_bot interface{}
	_ = v_bot
	v_bot = pyGetAttr(v_program, "bot")
	if pyTruthy((pyIs(v_bot, nil))) {
		return pyBuiltin("set", []interface{}{}, pyKwDict())
	}
	return pyBuiltin("set", []interface{}{pyGetAttr(v_bot, "env_override")}, pyKwDict())
}

func fn_env_config_empty_env_override(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	return pyDictOf("has_set", false, "set", "", "add", pyListOf(), "remove", pyListOf())
}

func fn_env_config_normalize_env_override(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_raw := pyPos(pos, kw, 0, "raw", pyMissing)
	_ = v_raw
	var v_add interface{}
	_ = v_add
	var v_has_set interface{}
	_ = v_has_set
	var v_items interface{}
	_ = v_items
	var v_remove interface{}
	_ = v_remove
	var v_value interface{}
	_ = v_value
	if pyTruthy((pyIs(v_raw, nil))) {
		return fn_env_config_empty_env_override(nil, []interface{}{}, pyKwDict())
	}
	if pyTruthy(pyUnaryOp("not", pyIsInstance(v_raw, &pyType{name: "dict"}))) {
		return nil
	}
	v_has_set = pyDictGet(v_raw, "has_set", false)
	v_value = pyDictGet(v_raw, "set", "")
	v_add = pyDictGet(v_raw, "add", pyListOf())
	v_remove = pyDictGet(v_raw, "remove", pyListOf())
	if pyTruthy(func() interface{} {
		tmp1 := pyUnaryOp("not", pyIsInstance(v_has_set, &pyType{name: "bool"}))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyUnaryOp("not", pyIsInstance(v_value, &pyType{name: "str"}))
		return tmp2
	}()) {
		return nil
	}
	if pyTruthy((pyCompare(pyLen(v_value), g_env_config_ENV_OVERRIDE_VALUE_LIMIT) > 0)) {
		return nil
	}
	for _, tmp3 := range pyIter(pyTupleOf(v_add, v_remove)) {
		v_items = tmp3
		if pyTruthy(pyUnaryOp("not", pyIsInstance(v_items, &pyType{name: "list"}))) {
			return nil
		}
		if pyTruthy((pyCompare(pyLen(v_items), g_env_config_ENV_OVERRIDE_LIST_LIMIT) > 0)) {
			return nil
		}
		if pyTruthy(pyBuiltin("any", []interface{}{func() interface{} {
			out := &pyList{}
			var v_item interface{}
			_ = v_item
			for _, tmp1 := range pyIter(v_items) {
				v_item = tmp1
				out.items = append(out.items, func() interface{} {
					tmp2 := pyUnaryOp("not", pyIsInstance(v_item, &pyType{name: "str"}))
					if pyTruthy(tmp2) {
						return tmp2
					}
					tmp3 := pyUnaryOp("not", v_item)
					if pyTruthy(tmp3) {
						return tmp3
					}
					tmp4 := (pyCompare(pyLen(v_item), g_env_config_ENV_OVERRIDE_ITEM_LIMIT) > 0)
					return tmp4
				}())
			}
			return out
		}()}, pyKwDict())) {
			return nil
		}
	}
	v_add = pyBuiltin("list", []interface{}{pyCall(pyGetAttr(&pyType{name: "dict"}, "fromkeys"), []interface{}{v_add}, pyKwDict())}, pyKwDict())
	v_remove = func() interface{} {
		out := &pyList{}
		var v_item interface{}
		_ = v_item
		for _, tmp1 := range pyIter(pyCall(pyGetAttr(&pyType{name: "dict"}, "fromkeys"), []interface{}{v_remove}, pyKwDict())) {
			v_item = tmp1
			if !pyTruthy((!pyIn(v_item, v_add))) {
				continue
			}
			out.items = append(out.items, v_item)
		}
		return out
	}()
	return pyDictOf("has_set", v_has_set, "set", v_value, "add", v_add, "remove", v_remove)
}

func fn_env_config_effective_env_list(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_base := pyPos(pos, kw, 0, "base", pyMissing)
	_ = v_base
	v_state := pyPos(pos, kw, 1, "state", pyMissing)
	_ = v_state
	var v_item interface{}
	_ = v_item
	var v_removed interface{}
	_ = v_removed
	var v_result interface{}
	_ = v_result
	v_removed = pyBuiltin("set", []interface{}{pyDictGet(v_state, "remove", pyListOf())}, pyKwDict())
	v_result = func() interface{} {
		out := &pyList{}
		var v_item interface{}
		_ = v_item
		for _, tmp1 := range pyIter(pyCall(pyGetAttr(&pyType{name: "dict"}, "fromkeys"), []interface{}{v_base}, pyKwDict())) {
			v_item = tmp1
			if !pyTruthy((!pyIn(v_item, v_removed))) {
				continue
			}
			out.items = append(out.items, v_item)
		}
		return out
	}()
	for _, tmp1 := range pyIter(pyDictGet(v_state, "add", pyListOf())) {
		v_item = tmp1
		if pyTruthy((!pyIn(v_item, v_result))) {
			_ = pyAppend(v_result, v_item)
		}
	}
	return v_result
}

func init() {
	g_env_config__ENV_NAME = pyCall(pyModuleAttr("re", "compile"), []interface{}{"^[A-Z_][A-Z0-9_]*$"}, pyKwDict())
	g_env_config__USER_ID = pyCall(pyModuleAttr("re", "compile"), []interface{}{"^[0-9]{17,20}$"}, pyKwDict())
	g_env_config__SECRET_PARTS = pySetOf("TOKEN", "SECRET", "PASSWORD", "PASSWD", "PRIVATE", "CREDENTIAL", "CREDENTIALS", "KEY", "AUTH", "SESSION", "COOKIE", "BEARER", "DSN", "OAUTH", "JWT")
	g_env_config__SECRET_NAMES = pySetOf("DATABASE_URL", "REDIS_URL", "AMQP_URL", "MONGODB_URI", "MONGO_URL", "MYSQL_URL", "POSTGRES_URL", "POSTGRESQL_URL")
	g_env_config_BOT_OWNER_NOTICE = "この操作はBotのオーナーだけが使えます。"
	g_env_config_BOT_PERMISSION_NOTICE = "Botに必要な権限がありません。Botの権限とロール順位を確認してください。"
	g_env_config_ENV_OVERRIDE_VALUE_LIMIT = int64(4000)
	g_env_config_ENV_OVERRIDE_ITEM_LIMIT = int64(200)
	g_env_config_ENV_OVERRIDE_LIST_LIMIT = int64(1000)
}
