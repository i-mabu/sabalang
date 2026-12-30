// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/parser.py と同じ手順。手で直さず
// 💡 runtimes/go/gen/compiler_gen.py で再生成すること
package main

var g_parser_BOT_SETTING_NAMES interface{}
var g_parser_DECLARATION_NAMES interface{}
var g_parser_OPERATOR_WORDS interface{}
var g_parser_RESERVED interface{}
var g_parser_STATEMENT_NAMES interface{}
var g_parser__PRIMITIVES interface{}

func fn_parser_Parser___init__(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_tokens := pyPos(args, 1, "tokens", pyMissing)
	_ = v_tokens
	v_filename := pyPos(args, 2, "filename", nil)
	_ = v_filename
	tmp1 := v_tokens
	pySetAttr(v_self, "tokens", tmp1)
	tmp2 := int64(0)
	pySetAttr(v_self, "pos", tmp2)
	tmp3 := v_filename
	pySetAttr(v_self, "filename", tmp3)
	return nil
}

func fn_parser_Parser_peek(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	return pyIndex(pyGetAttr(v_self, "tokens"), pyGetAttr(v_self, "pos"))
}

func fn_parser_Parser_advance(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_token interface{}
	_ = v_token
	v_token = pyIndex(pyGetAttr(v_self, "tokens"), pyGetAttr(v_self, "pos"))
	if pyTruthy((!pyEq(pyGetAttr(v_token, "kind"), "EOF"))) {
		tmp1 := v_self
		pySetAttr(tmp1, "pos", pyAugOp("+=", pyGetAttr(tmp1, "pos"), int64(1)))
	}
	return v_token
}

func fn_parser_Parser_error(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_message := pyPos(args, 1, "message", pyMissing)
	_ = v_message
	v_token := pyPos(args, 2, "token", nil)
	_ = v_token
	v_token = func() interface{} {
		tmp1 := v_token
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return tmp2
	}()
	return pyCall(pyClasses["SabaError"], pyMakeArgs([]interface{}{v_message, pyGetAttr(v_token, "line"), pyGetAttr(v_self, "filename")}, pyKwDict()))
}

func fn_parser_Parser_skip_separators(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	for pyTruthy(func() interface{} {
		tmp1 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "NEWLINE"))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{";"}, pyKwDict()))
		return tmp2
	}()) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	return nil
}

func fn_parser_Parser__is_symbol(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_value := pyPos(args, 1, "value", pyMissing)
	_ = v_value
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return func() interface{} {
		tmp1 := (pyEq(pyGetAttr(v_token, "kind"), "SYMBOL"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyEq(pyGetAttr(v_token, "value"), v_value))
		return tmp2
	}()
}

func fn_parser_Parser__is_ident(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_value := pyPos(args, 1, "value", pyMissing)
	_ = v_value
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return func() interface{} {
		tmp1 := (pyEq(pyGetAttr(v_token, "kind"), "IDENT"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyEq(pyGetAttr(v_token, "value"), v_value))
		return tmp2
	}()
}

func fn_parser_Parser__peek_at(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_offset := pyPos(args, 1, "offset", pyMissing)
	_ = v_offset
	var v_index interface{}
	_ = v_index
	v_index = pyCall(pyBuiltinValue("min"), pyMakeArgs([]interface{}{pyBinOp("+", pyGetAttr(v_self, "pos"), v_offset), pyBinOp("-", pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{pyGetAttr(v_self, "tokens")}, pyKwDict())), int64(1))}, pyKwDict()))
	return pyIndex(pyGetAttr(v_self, "tokens"), v_index)
}

func fn_parser_Parser__next_is_symbol(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_value := pyPos(args, 1, "value", pyMissing)
	_ = v_value
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict()))
	return func() interface{} {
		tmp1 := (pyEq(pyGetAttr(v_token, "kind"), "SYMBOL"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyEq(pyGetAttr(v_token, "value"), v_value))
		return tmp2
	}()
}

func fn_parser_Parser_expect_symbol(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_value := pyPos(args, 1, "value", pyMissing)
	_ = v_value
	v_what := pyPos(args, 2, "what", pyMissing)
	_ = v_what
	if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{v_value}, pyKwDict())))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + "には " + pyStr(v_value) + " が必要です。")}, pyKwDict())))
	}
	return pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
}

func fn_parser_Parser_expect_ident(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_what := pyPos(args, 1, "what", pyMissing)
	_ = v_what
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy((!pyEq(pyGetAttr(v_token, "kind"), "IDENT"))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + "には名前が必要です。")}, pyKwDict())))
	}
	return pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
}

func fn_parser_Parser_expect_new_name(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_what := pyPos(args, 1, "what", pyMissing)
	_ = v_what
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{v_what}, pyKwDict()))
	if pyTruthy((pyIn(pyGetAttr(v_token, "value"), g_parser_RESERVED))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(pyGetAttr(v_token, "value")) + " は予約語のため" + pyStr(v_what) + "に使えません。"), v_token}, pyKwDict())))
	}
	return v_token
}

func fn_parser_Parser_parse_program(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_program interface{}
	_ = v_program
	v_program = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Program"), pyMakeArgs([]interface{}{}, pyKwDict("bot", nil, "filename", pyGetAttr(v_self, "filename"))))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy((!pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
		_ = pyCall(pyGetAttr(v_self, "_parse_top_level"), pyMakeArgs([]interface{}{v_program}, pyKwDict("in_extension", false)))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = fn_commands_resolve_commands(pyMakeArgs([]interface{}{v_program}, pyKwDict()))
	return v_program
}

func fn_parser_Parser__parse_top_level(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_program := pyPos(args, 1, "program", pyMissing)
	_ = v_program
	v_in_extension := pyPos(args, 2, "in_extension", pyMissing)
	_ = v_in_extension
	v_extension_name := pyPos(args, 3, "extension_name", "")
	_ = v_extension_name
	var v_decl interface{}
	_ = v_decl
	var v_relative interface{}
	_ = v_relative
	var v_start interface{}
	_ = v_start
	var v_suggestion interface{}
	_ = v_suggestion
	var v_token interface{}
	_ = v_token
	v_decl = nil
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"bot"}, pyKwDict()))) {
		if pyTruthy(v_in_extension) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"extension の中に bot 宣言は書けません。"}, pyKwDict())))
		}
		if pyTruthy((!pyIs(pyGetAttr(v_program, "bot"), nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"bot 宣言は1つだけ書けます。"}, pyKwDict())))
		}
		tmp1 := pyCall(pyGetAttr(v_self, "parse_bot"), pyMakeArgs([]interface{}{}, pyKwDict()))
		pySetAttr(v_program, "bot", tmp1)
		v_decl = pyGetAttr(v_program, "bot")
	} else {
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"import"}, pyKwDict()))) {
			if pyTruthy(v_in_extension) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"extension の中に import は書けません。ファイルの先頭付近へ書いてください。"}, pyKwDict())))
			}
			v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_relative = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"import"}, pyKwDict()))}, pyKwDict()))
			_ = pyCall(pyGetAttr(pyGetAttr(v_program, "imports"), "append"), pyMakeArgs([]interface{}{pyTupleOf(v_relative, pyGetAttr(v_start, "line"))}, pyKwDict()))
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"extension"}, pyKwDict()))) {
				if pyTruthy(v_in_extension) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"extension の入れ子はできません。"}, pyKwDict())))
				}
				_ = pyCall(pyGetAttr(v_self, "_parse_extension"), pyMakeArgs([]interface{}{v_program}, pyKwDict()))
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"on"}, pyKwDict()))) {
					v_decl = pyCall(pyGetAttr(v_self, "parse_handler"), pyMakeArgs([]interface{}{}, pyKwDict()))
					_ = pyCall(pyGetAttr(pyGetAttr(v_program, "handlers"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
				} else {
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"command"}, pyKwDict()))) {
						v_decl = pyCall(pyGetAttr(v_self, "parse_command"), pyMakeArgs([]interface{}{}, pyKwDict()))
						_ = pyCall(pyGetAttr(pyGetAttr(v_program, "commands"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
					} else {
						if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"command_group"}, pyKwDict()))) {
							v_decl = pyCall(pyGetAttr(v_self, "parse_command_group"), pyMakeArgs([]interface{}{}, pyKwDict()))
							_ = pyCall(pyGetAttr(pyGetAttr(v_program, "command_groups"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
						} else {
							if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"context_menu"}, pyKwDict()))) {
								v_decl = pyCall(pyGetAttr(v_self, "parse_context_menu"), pyMakeArgs([]interface{}{}, pyKwDict()))
								_ = pyCall(pyGetAttr(pyGetAttr(v_program, "context_menus"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
							} else {
								if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"prefix_command"}, pyKwDict()))) {
									v_decl = pyCall(pyGetAttr(v_self, "parse_prefix_command"), pyMakeArgs([]interface{}{}, pyKwDict()))
									_ = pyCall(pyGetAttr(pyGetAttr(v_program, "prefix_commands"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
								} else {
									if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"modal"}, pyKwDict()))) {
										v_decl = pyCall(pyGetAttr(v_self, "parse_modal"), pyMakeArgs([]interface{}{}, pyKwDict()))
										_ = pyCall(pyGetAttr(pyGetAttr(v_program, "modals"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
									} else {
										if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"store"}, pyKwDict()))) {
											v_decl = pyCall(pyGetAttr(v_self, "parse_store"), pyMakeArgs([]interface{}{}, pyKwDict()))
											_ = pyCall(pyGetAttr(pyGetAttr(v_program, "stores"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
										} else {
											if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"schedule"}, pyKwDict()))) {
												v_decl = pyCall(pyGetAttr(v_self, "parse_schedule"), pyMakeArgs([]interface{}{}, pyKwDict()))
												_ = pyCall(pyGetAttr(pyGetAttr(v_program, "schedules"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
											} else {
												if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"reminder"}, pyKwDict()))) {
													v_decl = pyCall(pyGetAttr(v_self, "parse_reminder"), pyMakeArgs([]interface{}{}, pyKwDict()))
													_ = pyCall(pyGetAttr(pyGetAttr(v_program, "reminders"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
												} else {
													if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"fn"}, pyKwDict()))) {
														v_decl = pyCall(pyGetAttr(v_self, "parse_function"), pyMakeArgs([]interface{}{}, pyKwDict()))
														_ = pyCall(pyGetAttr(pyGetAttr(v_program, "functions"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
													} else {
														if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"history"}, pyKwDict()))) {
															v_decl = pyCall(pyGetAttr(v_self, "parse_history"), pyMakeArgs([]interface{}{}, pyKwDict()))
															_ = pyCall(pyGetAttr(pyGetAttr(v_program, "histories"), "append"), pyMakeArgs([]interface{}{v_decl}, pyKwDict()))
														} else {
															v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
															v_suggestion = ""
															if pyTruthy((pyEq(pyGetAttr(v_token, "kind"), "IDENT"))) {
																v_suggestion = fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), g_parser_DECLARATION_NAMES}, pyKwDict()))
															}
															return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", "ここには bot、import、extension、on、command、command_group、context_menu、prefix_command、modal、store、schedule、reminder、fn、history のどれかが必要です。", v_suggestion), v_token}, pyKwDict())))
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
	if pyTruthy(func() interface{} {
		tmp2 := (!pyIs(v_decl, nil))
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := v_extension_name
		return tmp3
	}()) {
		tmp4 := v_extension_name
		pySetAttr(v_decl, "extension_name", tmp4)
	}
	return nil
}

func fn_parser_Parser__parse_extension(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_program := pyPos(args, 1, "program", pyMissing)
	_ = v_program
	var v_extension_name interface{}
	_ = v_extension_name
	var v_name interface{}
	_ = v_name
	var v_start interface{}
	_ = v_start
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"extension 名"}, pyKwDict()))
	v_extension_name = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict()))
	if pyTruthy((pyIn(v_extension_name, pyGetAttr(v_program, "extensions")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("extension " + pyStr(v_extension_name) + " が重なっています。"), v_start}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(pyGetAttr(v_program, "extensions"), "append"), pyMakeArgs([]interface{}{v_extension_name}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "extension 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"extension 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_parse_top_level"), pyMakeArgs([]interface{}{v_program}, pyKwDict("in_extension", true, "extension_name", v_extension_name)))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return nil
}

func fn_parser_Parser_parse_bot(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_activity interface{}
	_ = v_activity
	var v_decl interface{}
	_ = v_decl
	var v_mode interface{}
	_ = v_mode
	var v_name interface{}
	_ = v_name
	var v_name_token interface{}
	_ = v_name_token
	var v_seen_guild_leave interface{}
	_ = v_seen_guild_leave
	var v_start interface{}
	_ = v_start
	var v_status interface{}
	_ = v_status
	var v_suggestion interface{}
	_ = v_suggestion
	var v_text interface{}
	_ = v_text
	var v_token interface{}
	_ = v_token
	var v_url interface{}
	_ = v_url
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_name_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy((!pyEq(pyGetAttr(v_name_token, "kind"), "STRING"))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"bot の後ろには名前の文字列が必要です。"}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_name = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{v_name_token}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "bot 宣言"}, pyKwDict()))
	v_decl = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "BotDecl"), pyMakeArgs([]interface{}{}, pyKwDict("name", v_name, "intents", pyListOf(), "line", pyGetAttr(v_start, "line"))))
	v_seen_guild_leave = false
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"bot 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"intents"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			for pyTruthy(true) {
				_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "intents"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_enum_name"), pyMakeArgs([]interface{}{"intent"}, pyKwDict()))}, pyKwDict()))
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					continue
				}
				break
			}
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"prefix"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				if pyTruthy((!pyIs(pyGetAttr(v_decl, "prefix"), nil))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix は1つだけ書けます。", v_start}, pyKwDict())))
				}
				tmp1 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"prefix"}, pyKwDict()))}, pyKwDict()))
				pySetAttr(v_decl, "prefix", tmp1)
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"presence"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					if pyTruthy(pyGetAttr(v_decl, "presence_status")) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"presence は1つだけ書けます。", v_start}, pyKwDict())))
					}
					tmp2 := pyCall(pyGetAttr(v_self, "_parse_presence_tail"), pyMakeArgs([]interface{}{v_start}, pyKwDict()))
					tmp3 := pyUnpack(tmp2, 4)
					v_status = tmp3[0]
					v_activity = tmp3[1]
					v_text = tmp3[2]
					v_url = tmp3[3]
					tmp4 := v_status
					pySetAttr(v_decl, "presence_status", tmp4)
					tmp5 := v_activity
					pySetAttr(v_decl, "presence_activity", tmp5)
					tmp6 := v_text
					pySetAttr(v_decl, "presence_text", tmp6)
					tmp7 := v_url
					pySetAttr(v_decl, "presence_url", tmp7)
				} else {
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"voice_recording"}, pyKwDict()))) {
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						v_mode = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"voice_recording の有効・無効"}, pyKwDict())), "value")}, pyKwDict()))
						if pyTruthy((!pyIn(v_mode, pySetOf("enabled", "disabled")))) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"voice_recording は enabled か disabled です。", v_start}, pyKwDict())))
						}
						tmp8 := (pyEq(v_mode, "enabled"))
						pySetAttr(v_decl, "voice_recording", tmp8)
					} else {
						if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"command_sync"}, pyKwDict()))) {
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							v_mode = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"command_sync の方式"}, pyKwDict())), "value")}, pyKwDict()))
							if pyTruthy((!pyIn(v_mode, pySetOf("global", "guilds", "manual")))) {
								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"command_sync は global、guilds、manual のどれかです。", v_start}, pyKwDict())))
							}
							tmp9 := v_mode
							pySetAttr(v_decl, "sync_mode", tmp9)
							if pyTruthy((pyEq(v_mode, "guilds"))) {
								tmp10 := pyCall(pyGetAttr(v_self, "_parse_string_list"), pyMakeArgs([]interface{}{"command_sync guilds"}, pyKwDict()))
								pySetAttr(v_decl, "sync_guild_ids", tmp10)
							}
						} else {
							if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"timezone"}, pyKwDict()))) {
								_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
								tmp11 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"timezone"}, pyKwDict()))}, pyKwDict()))
								pySetAttr(v_decl, "timezone_name", tmp11)
							} else {
								if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"sharding"}, pyKwDict()))) {
									_ = pyCall(pyGetAttr(v_self, "_parse_sharding"), pyMakeArgs([]interface{}{v_decl, v_start}, pyKwDict()))
								} else {
									if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"logging"}, pyKwDict()))) {
										_ = pyCall(pyGetAttr(v_self, "_parse_logging"), pyMakeArgs([]interface{}{v_decl, v_start}, pyKwDict()))
									} else {
										if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"http"}, pyKwDict()))) {
											_ = pyCall(pyGetAttr(v_self, "_parse_http_settings"), pyMakeArgs([]interface{}{v_decl, v_start}, pyKwDict()))
										} else {
											if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"reminder_restart"}, pyKwDict()))) {
												_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
												v_mode = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"reminder_restart の方式"}, pyKwDict())), "value")}, pyKwDict()))
												if pyTruthy((!pyIn(v_mode, pySetOf("fire", "skip")))) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reminder_restart は fire か skip です。", v_start}, pyKwDict())))
												}
												tmp12 := v_mode
												pySetAttr(v_decl, "reminder_restart", tmp12)
											} else {
												if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"env"}, pyKwDict()))) {
													_ = pyCall(pyGetAttr(v_self, "_parse_env_settings"), pyMakeArgs([]interface{}{v_decl, v_start}, pyKwDict()))
												} else {
													if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"owner_id"}, pyKwDict()))) {
														_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
														_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "owner_ids"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_string_list"), pyMakeArgs([]interface{}{"owner_id"}, pyKwDict()))}, pyKwDict()))
													} else {
														if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"guild_leave"}, pyKwDict()))) {
															_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
															if pyTruthy(v_seen_guild_leave) {
																return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"guild_leave は1つだけ書けます。", v_start}, pyKwDict())))
															}
															v_seen_guild_leave = true
															v_mode = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"guild_leave の有効・無効"}, pyKwDict())), "value")}, pyKwDict()))
															if pyTruthy((!pyIn(v_mode, pySetOf("enabled", "disabled")))) {
																return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"guild_leave は enabled か disabled です。誤退出を防ぐため、退出を使うBotだけenabled と明示してください。", v_start}, pyKwDict())))
															}
															tmp13 := (pyEq(v_mode, "enabled"))
															pySetAttr(v_decl, "guild_leave", tmp13)
														} else {
															if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"speech"}, pyKwDict()))) {
																_ = pyCall(pyGetAttr(v_self, "_parse_speech_settings"), pyMakeArgs([]interface{}{v_decl, v_start}, pyKwDict()))
															} else {
																if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"execution_log"}, pyKwDict()))) {
																	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
																	v_mode = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"execution_log の有効・無効"}, pyKwDict())), "value")}, pyKwDict()))
																	if pyTruthy((!pyIn(v_mode, pySetOf("enabled", "disabled")))) {
																		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"execution_log は enabled か disabled です。実行ログは明示opt-inのため、必要なBotだけenabled と書いてください。", v_start}, pyKwDict())))
																	}
																	tmp14 := (pyEq(v_mode, "enabled"))
																	pySetAttr(v_decl, "execution_log", tmp14)
																} else {
																	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"external_commands"}, pyKwDict()))) {
																		_ = pyCall(pyGetAttr(v_self, "_parse_external_commands"), pyMakeArgs([]interface{}{v_decl, v_start}, pyKwDict()))
																	} else {
																		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"owner_env"}, pyKwDict()))) {
																			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
																			if pyTruthy(pyGetAttr(v_decl, "owner_env")) {
																				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"owner_env は1つだけ書けます。", v_start}, pyKwDict())))
																			}
																			tmp15 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"owner_env"}, pyKwDict()))}, pyKwDict()))
																			pySetAttr(v_decl, "owner_env", tmp15)
																		} else {
																			v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
																			v_suggestion = ""
																			if pyTruthy((pyEq(pyGetAttr(v_token, "kind"), "IDENT"))) {
																				v_suggestion = fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), g_parser_BOT_SETTING_NAMES}, pyKwDict()))
																			}
																			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", "bot 宣言の中には intents、prefix、presence、voice_recording、command_sync、timezone、sharding、logging、http、reminder_restart、env、owner_id、owner_env、guild_leave、speech、execution_log、external_commands だけ書けます。", v_suggestion), v_token}, pyKwDict())))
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
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_decl
}

func fn_parser_Parser__parse_sharding(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_decl := pyPos(args, 1, "decl", pyMissing)
	_ = v_decl
	v_start := pyPos(args, 2, "start", pyMissing)
	_ = v_start
	var v_ids interface{}
	_ = v_ids
	var v_key interface{}
	_ = v_key
	var v_mode interface{}
	_ = v_mode
	var v_token interface{}
	_ = v_token
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy(pyGetAttr(v_decl, "shard_mode")) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sharding は1つだけ書けます。", v_start}, pyKwDict())))
	}
	v_mode = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"sharding の方式"}, pyKwDict())), "value")}, pyKwDict()))
	if pyTruthy((!pyIn(v_mode, pySetOf("auto", "manual", "off")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sharding は auto、manual、off のどれかです。", v_start}, pyKwDict())))
	}
	tmp1 := func() interface{} {
		if pyTruthy((pyEq(v_mode, "off"))) {
			return ""
		}
		return v_mode
	}()
	pySetAttr(v_decl, "shard_mode", tmp1)
	for pyTruthy(func() interface{} {
		tmp2 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("count", "ids")))
		return tmp3
	}()) {
		v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
		if pyTruthy((pyEq(v_key, "count"))) {
			v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp4 := (!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))
				if pyTruthy(tmp4) {
					return tmp4
				}
				tmp5 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
				return tmp5
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sharding count の後ろには整数が必要です。", v_start}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			tmp6 := pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
			pySetAttr(v_decl, "shard_count", tmp6)
		} else {
			v_ids = pyListOf()
			for pyTruthy(true) {
				v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
				if pyTruthy(func() interface{} {
					tmp7 := (!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))
					if pyTruthy(tmp7) {
						return tmp7
					}
					tmp8 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
					return tmp8
				}()) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"sharding ids には整数の並びが必要です。", v_start}, pyKwDict())))
				}
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_ids, "append"), pyMakeArgs([]interface{}{pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))}, pyKwDict()))
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					continue
				}
				break
			}
			tmp9 := v_ids
			pySetAttr(v_decl, "shard_ids", tmp9)
		}
	}
	return nil
}

func fn_parser_Parser__parse_logging(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_decl := pyPos(args, 1, "decl", pyMissing)
	_ = v_decl
	v_start := pyPos(args, 2, "start", pyMissing)
	_ = v_start
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "logging 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"logging 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"level"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			tmp1 := pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"logging level"}, pyKwDict())), "value")}, pyKwDict()))
			pySetAttr(v_decl, "log_level", tmp1)
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"format"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				tmp2 := pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"logging format"}, pyKwDict())), "value")}, pyKwDict()))
				pySetAttr(v_decl, "log_format", tmp2)
			} else {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"logging の中には level と format だけ書けます。"}, pyKwDict())))
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return nil
}

func fn_parser_Parser__parse_http_settings(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_decl := pyPos(args, 1, "decl", pyMissing)
	_ = v_decl
	v_start := pyPos(args, 2, "start", pyMissing)
	_ = v_start
	var v_token interface{}
	_ = v_token
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "http 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"allow_local"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "http_allow_local"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_string_list"), pyMakeArgs([]interface{}{"http allow_local"}, pyKwDict()))}, pyKwDict()))
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"allow"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "http_allow_hosts"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_string_list"), pyMakeArgs([]interface{}{"http allow"}, pyKwDict()))}, pyKwDict()))
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"allow_http"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					tmp1 := true
					pySetAttr(v_decl, "http_allow_http", tmp1)
				} else {
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"timeout"}, pyKwDict()))) {
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
						if pyTruthy((!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http timeout の後ろには数値が必要です。", v_start}, pyKwDict())))
						}
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						tmp2 := pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
						pySetAttr(v_decl, "http_timeout", tmp2)
					} else {
						if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"max_bytes"}, pyKwDict()))) {
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
							if pyTruthy(func() interface{} {
								tmp3 := (!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))
								if pyTruthy(tmp3) {
									return tmp3
								}
								tmp4 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
								return tmp4
							}()) {
								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http max_bytes の後ろには整数が必要です。", v_start}, pyKwDict())))
							}
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							tmp5 := pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
							pySetAttr(v_decl, "http_max_bytes", tmp5)
						} else {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"http の中には allow、allow_local、allow_http、timeout、max_bytes だけ書けます。"}, pyKwDict())))
						}
					}
				}
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return nil
}

func fn_parser_Parser__parse_env_settings(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_decl := pyPos(args, 1, "decl", pyMissing)
	_ = v_decl
	v_start := pyPos(args, 2, "start", pyMissing)
	_ = v_start
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "env 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"env 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"allow"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "env_allow"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_string_list"), pyMakeArgs([]interface{}{"env allow"}, pyKwDict()))}, pyKwDict()))
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"override"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "env_override"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_string_list"), pyMakeArgs([]interface{}{"env override"}, pyKwDict()))}, pyKwDict()))
			} else {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"env の中には allow と override だけ書けます。"}, pyKwDict())))
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return nil
}

func fn_parser_Parser__parse_speech_settings(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_decl := pyPos(args, 1, "decl", pyMissing)
	_ = v_decl
	v_start := pyPos(args, 2, "start", pyMissing)
	_ = v_start
	var v_token interface{}
	_ = v_token
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "speech 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"speech 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"max_chars"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp1 := (!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))
				if pyTruthy(tmp1) {
					return tmp1
				}
				tmp2 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
				return tmp2
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"speech max_chars の後ろには整数が必要です。", v_start}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			tmp3 := pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
			pySetAttr(v_decl, "speech_max_chars", tmp3)
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"on_exceed"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				tmp4 := pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"speech on_exceed"}, pyKwDict())), "value")}, pyKwDict()))
				pySetAttr(v_decl, "speech_on_exceed", tmp4)
			} else {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"speech の中には max_chars と on_exceed だけ書けます。"}, pyKwDict())))
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return nil
}

func fn_parser_Parser__parse_external_commands(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_decl := pyPos(args, 1, "decl", pyMissing)
	_ = v_decl
	v_start := pyPos(args, 2, "start", pyMissing)
	_ = v_start
	var v_allow_token interface{}
	_ = v_allow_token
	var v_command interface{}
	_ = v_command
	var v_entry interface{}
	_ = v_entry
	var v_key interface{}
	_ = v_key
	var v_name interface{}
	_ = v_name
	var v_token interface{}
	_ = v_token
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "external_commands 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"external_commands 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"allow"}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"external_commands の中には allow \"名前\" command \"実行ファイル\" の形だけ書けます。"}, pyKwDict())))
		}
		v_allow_token = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_name = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"external_commands allow"}, pyKwDict()))}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"command"}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"external_commands allow の後ろには command \"実行ファイル\" が必要です。", v_allow_token}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_command = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"external_commands command"}, pyKwDict()))}, pyKwDict()))
		v_entry = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ExternalCommandDecl"), pyMakeArgs([]interface{}{}, pyKwDict("name", v_name, "command", v_command, "line", pyGetAttr(v_allow_token, "line"))))
		for pyTruthy(func() interface{} {
			tmp1 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("timeout", "max_output_bytes", "max_input_bytes")))
			return tmp2
		}()) {
			v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
			v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy((!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("external_commands " + pyStr(v_key) + " の後ろには数値が必要です。"), v_allow_token}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy((pyEq(v_key, "timeout"))) {
				tmp3 := pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
				pySetAttr(v_entry, "timeout_seconds", tmp3)
			} else {
				if pyTruthy((pyEq(v_key, "max_output_bytes"))) {
					tmp4 := pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
					pySetAttr(v_entry, "max_output_bytes", tmp4)
				} else {
					tmp5 := pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
					pySetAttr(v_entry, "max_input_bytes", tmp5)
				}
			}
		}
		_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "external_commands"), "append"), pyMakeArgs([]interface{}{v_entry}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return nil
}

func fn_parser_Parser__fixed_value(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_value := pyPos(args, 1, "value", pyMissing)
	_ = v_value
	v_sign := pyPos(args, 2, "sign", int64(1))
	_ = v_sign
	var v_item interface{}
	_ = v_item
	var v_key interface{}
	_ = v_key
	var v_result interface{}
	_ = v_result
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict()))) {
		if pyTruthy((pyCompare(v_sign, int64(0)) < 0)) {
			if pyTruthy(func() interface{} {
				tmp1 := pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_value, "value"), pyTupleOf(&pyType{name: "int"}, &pyType{name: "float"})}, pyKwDict())))
				if pyTruthy(tmp1) {
					return tmp1
				}
				tmp2 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{pyGetAttr(v_value, "value"), &pyType{name: "bool"}}, pyKwDict()))
				return tmp2
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default の - は数値にだけ付けられます。"}, pyKwDict())))
			}
			return pyUnaryOp("-", pyGetAttr(v_value, "value"))
		}
		return pyGetAttr(v_value, "value")
	}
	if pyTruthy((pyCompare(v_sign, int64(0)) < 0)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default の - は数値にだけ付けられます。"}, pyKwDict())))
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
		v_result = pyDictOf()
		for _, tmp3 := range pyIter(pyGetAttr(v_value, "items")) {
			tmp4 := pyUnpack(tmp3, 2)
			v_key = tmp4[0]
			v_item = tmp4[1]
			if pyTruthy((pyIn(v_key, v_result))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{("default の辞書のキー " + pyStr(v_key) + " が重なっています。")}, pyKwDict())))
			}
			tmp5 := pyCall(pyGetAttr(v_self, "_fixed_value"), pyMakeArgs([]interface{}{v_item}, pyKwDict()))
			pySetIndex(v_result, v_key, tmp5)
		}
		return v_result
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "ListLiteral")}, pyKwDict()))) {
		return func() interface{} {
			out := &pyList{}
			var v_item interface{}
			_ = v_item
			for _, tmp1 := range pyIter(pyGetAttr(v_value, "items")) {
				v_item = tmp1
				out.items = append(out.items, pyCall(pyGetAttr(v_self, "_fixed_value"), pyMakeArgs([]interface{}{v_item}, pyKwDict())))
			}
			return out
		}()
	}
	if pyTruthy(func() interface{} {
		tmp6 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Unary")}, pyKwDict()))
		if !pyTruthy(tmp6) {
			return tmp6
		}
		tmp7 := (pyEq(pyGetAttr(v_value, "op"), "-"))
		return tmp7
	}()) {
		return pyCall(pyGetAttr(v_self, "_fixed_value"), pyMakeArgs([]interface{}{pyGetAttr(v_value, "operand"), pyUnaryOp("-", int64(1))}, pyKwDict()))
	}
	return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default には固定の値が必要です（例: default 0、default {}、default {a: 1}）。"}, pyKwDict())))
}

func fn_parser_Parser__parse_string_list(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_what := pyPos(args, 1, "what", pyMissing)
	_ = v_what
	var v_values interface{}
	_ = v_values
	v_values = pyListOf(pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{v_what}, pyKwDict()))}, pyKwDict())))
	for pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_values, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{v_what}, pyKwDict()))}, pyKwDict()))}, pyKwDict()))
	}
	return v_values
}

func fn_parser_Parser__expect_enum_name(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_what := pyPos(args, 1, "what", pyMissing)
	_ = v_what
	var v_name interface{}
	_ = v_name
	v_name = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{v_what}, pyKwDict())), "value")}, pyKwDict()))
	for pyTruthy(func() interface{} {
		tmp1 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"-"}, pyKwDict()))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "IDENT"))
		return tmp2
	}()) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_name = pyAugOp("+=", v_name, pyBinOp("+", "-", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))))
	}
	return v_name
}

func fn_parser_Parser__parse_ident_list(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_what := pyPos(args, 1, "what", pyMissing)
	_ = v_what
	var v_values interface{}
	_ = v_values
	v_values = pyListOf(pyCall(pyGetAttr(v_self, "_expect_enum_name"), pyMakeArgs([]interface{}{v_what}, pyKwDict())))
	for pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_values, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_enum_name"), pyMakeArgs([]interface{}{v_what}, pyKwDict()))}, pyKwDict()))
	}
	return v_values
}

func fn_parser_Parser__parse_presence_tail(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_start := pyPos(args, 1, "start", pyMissing)
	_ = v_start
	var v_activity interface{}
	_ = v_activity
	var v_status interface{}
	_ = v_status
	var v_text interface{}
	_ = v_text
	var v_token interface{}
	_ = v_token
	var v_url interface{}
	_ = v_url
	v_status = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"プレゼンスの状態"}, pyKwDict())), "value")}, pyKwDict()))
	v_activity = ""
	v_text = ""
	v_url = ""
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy(func() interface{} {
		tmp1 := (pyEq(pyGetAttr(v_token, "kind"), "IDENT"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyIn(pyGetAttr(v_token, "value"), pySetOf("playing", "streaming", "listening", "watching", "competing", "custom")))
		return tmp2
	}()) {
		v_activity = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
		v_text = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"アクティビティの文章"}, pyKwDict()))}, pyKwDict()))
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"url"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_url = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"url"}, pyKwDict()))}, pyKwDict()))
		}
	}
	return pyTupleOf(v_status, v_activity, v_text, v_url)
}

func fn_parser_Parser_parse_handler(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_declared interface{}
	_ = v_declared
	var v_event_name interface{}
	_ = v_event_name
	var v_start interface{}
	_ = v_start
	var v_target interface{}
	_ = v_target
	var v_target_id interface{}
	_ = v_target_id
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_event_name = pyCall(pyGetAttr(v_self, "_expect_enum_name"), pyMakeArgs([]interface{}{"イベント名"}, pyKwDict()))
	v_target_id = nil
	if pyTruthy((pyIn(v_event_name, pySetOf("button", "select", "modal")))) {
		v_target = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"部品ID"}, pyKwDict()))
		v_target_id = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_target, "value")}, pyKwDict()))
	}
	v_declared = pyCall(pyGetAttr(v_self, "parse_declared_block"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Handler"), pyMakeArgs([]interface{}{}, pyKwDict("event", v_event_name, "body", pyIndex(v_declared, int64(4)), "line", pyGetAttr(v_start, "line"), "target_id", v_target_id, "permissions", pyIndex(v_declared, int64(0)), "bot_permissions", pyIndex(v_declared, int64(1)), "guild_only", pyIndex(v_declared, int64(2)), "bot_owner_only", pyIndex(v_declared, int64(3)))))
}

func fn_parser_Parser_parse_declared_block(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_body interface{}
	_ = v_body
	var v_bot_owner_only interface{}
	_ = v_bot_owner_only
	var v_bot_permissions interface{}
	_ = v_bot_permissions
	var v_guild_only interface{}
	_ = v_guild_only
	var v_permissions interface{}
	_ = v_permissions
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "ブロック"}, pyKwDict()))
	v_permissions = pyListOf()
	v_bot_permissions = pyListOf()
	v_guild_only = false
	v_bot_owner_only = false
	v_body = pyListOf()
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ブロックが閉じていません。"}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp1 := pyUnaryOp("not", v_body)
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"permission"}, pyKwDict()))
			return tmp2
		}()) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_permissions, "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"権限名"}, pyKwDict()))}, pyKwDict()))
		} else {
			if pyTruthy(func() interface{} {
				tmp3 := pyUnaryOp("not", v_body)
				if !pyTruthy(tmp3) {
					return tmp3
				}
				tmp4 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"bot_permission"}, pyKwDict()))
				return tmp4
			}()) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_bot_permissions, "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"権限名"}, pyKwDict()))}, pyKwDict()))
			} else {
				if pyTruthy(func() interface{} {
					tmp5 := pyUnaryOp("not", v_body)
					if !pyTruthy(tmp5) {
						return tmp5
					}
					tmp6 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"guild_only"}, pyKwDict()))
					return tmp6
				}()) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					v_guild_only = true
				} else {
					if pyTruthy(func() interface{} {
						tmp7 := pyUnaryOp("not", v_body)
						if !pyTruthy(tmp7) {
							return tmp7
						}
						tmp8 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"bot_owner_only"}, pyKwDict()))
						return tmp8
					}()) {
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						v_bot_owner_only = true
					} else {
						_ = pyCall(pyGetAttr(v_body, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_statement"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
					}
				}
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return pyTupleOf(v_permissions, v_bot_permissions, v_guild_only, v_bot_owner_only, v_body)
}

func fn_parser_Parser_parse_modal(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_modal interface{}
	_ = v_modal
	var v_name interface{}
	_ = v_name
	var v_start interface{}
	_ = v_start
	var v_suggestion interface{}
	_ = v_suggestion
	var v_token interface{}
	_ = v_token
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"モーダルID"}, pyKwDict()))
	v_modal = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ModalDecl"), pyMakeArgs([]interface{}{}, pyKwDict("id", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "line", pyGetAttr(v_start, "line"))))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "modal 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"modal 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"title"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			tmp1 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"title"}, pyKwDict()))}, pyKwDict()))
			pySetAttr(v_modal, "title", tmp1)
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"field"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(pyGetAttr(v_modal, "fields"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_modal_field"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
			} else {
				v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
				v_suggestion = ""
				if pyTruthy((pyEq(pyGetAttr(v_token, "kind"), "IDENT"))) {
					v_suggestion = fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), pyTupleOf("title", "field")}, pyKwDict()))
				}
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", "modal の中には title と field だけ書けます。", v_suggestion), v_token}, pyKwDict())))
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_modal
}

func fn_parser_Parser_parse_modal_field(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_field_decl interface{}
	_ = v_field_decl
	var v_key interface{}
	_ = v_key
	var v_name interface{}
	_ = v_name
	var v_start interface{}
	_ = v_start
	var v_token interface{}
	_ = v_token
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"フィールド名"}, pyKwDict()))
	v_field_decl = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ModalField"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "line", pyGetAttr(v_start, "line"))))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "field 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"field 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"label"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			tmp1 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"label"}, pyKwDict()))}, pyKwDict()))
			pySetAttr(v_field_decl, "label", tmp1)
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"description"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				tmp2 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"description"}, pyKwDict()))}, pyKwDict()))
				pySetAttr(v_field_decl, "description", tmp2)
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"type"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					tmp3 := pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"type"}, pyKwDict())), "value")}, pyKwDict()))
					pySetAttr(v_field_decl, "kind", tmp3)
				} else {
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"style"}, pyKwDict()))) {
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						tmp4 := pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"style"}, pyKwDict())), "value")}, pyKwDict()))
						pySetAttr(v_field_decl, "style", tmp4)
					} else {
						if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"required"}, pyKwDict()))) {
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							tmp5 := true
							pySetAttr(v_field_decl, "required", tmp5)
						} else {
							if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"placeholder"}, pyKwDict()))) {
								_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
								tmp6 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"placeholder"}, pyKwDict()))}, pyKwDict()))
								pySetAttr(v_field_decl, "placeholder", tmp6)
							} else {
								if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"default"}, pyKwDict()))) {
									_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
									if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "STRING"))) {
										v_token = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
										tmp8, tmp9 := pyTry(
											func() (string, interface{}) {
												tmp10 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{v_token}, pyKwDict()))
												pySetAttr(v_field_decl, "default", tmp10)
												return "", nil
											},
											[]pyHandler{{types: []string{"SabaError"}, fn: func(exc interface{}) (string, interface{}) {
												v__exc := exc
												_ = v__exc
												tmp7 := pyCall(pyGetAttr(v_self, "_string_template"), pyMakeArgs([]interface{}{v_token}, pyKwDict()))
												pySetAttr(v_field_decl, "default_expr", tmp7)
												return "", nil
											}}},
											nil)
										if tmp8 == "return" {
											return tmp9
										}
										if tmp8 == "break" {
											break
										}
										if tmp8 == "continue" {
											continue
										}
										_ = tmp9
									} else {
										tmp11 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
										pySetAttr(v_field_decl, "default_expr", tmp11)
									}
								} else {
									if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"option"}, pyKwDict()))) {
										_ = pyCall(pyGetAttr(pyGetAttr(v_field_decl, "options"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_select_option"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
									} else {
										if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"channel_types"}, pyKwDict()))) {
											_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
											tmp12 := pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"チャンネルの種類"}, pyKwDict()))
											pySetAttr(v_field_decl, "channel_types", tmp12)
										} else {
											if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"extensions"}, pyKwDict()))) {
												_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
												tmp13 := pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"拡張子"}, pyKwDict()))
												pySetAttr(v_field_decl, "extensions", tmp13)
											} else {
												if pyTruthy(func() interface{} {
													tmp14 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
													if !pyTruthy(tmp14) {
														return tmp14
													}
													tmp15 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("min_length", "max_length", "min_values", "max_values", "max_size")))
													return tmp15
												}()) {
													v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
													v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
													if pyTruthy(func() interface{} {
														tmp16 := (!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))
														if pyTruthy(tmp16) {
															return tmp16
														}
														tmp17 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
														return tmp17
													}()) {
														return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " の後ろには整数が必要です。")}, pyKwDict())))
													}
													_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
													_ = pyCall(pyBuiltinValue("setattr"), pyMakeArgs([]interface{}{v_field_decl, v_key, pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))}, pyKwDict()))
												} else {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"field の中には label、description、type、style、required、placeholder、default、option、channel_types、extensions、min_length、max_length、min_values、max_values、max_size だけ書けます。"}, pyKwDict())))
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
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_field_decl
}

func fn_parser_Parser__expect_string(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_what := pyPos(args, 1, "what", pyMissing)
	_ = v_what
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy((!pyEq(pyGetAttr(v_token, "kind"), "STRING"))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_what) + " の後ろには文字列が必要です。")}, pyKwDict())))
	}
	return pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
}

func fn_parser_Parser_parse_store(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v__ interface{}
	_ = v__
	var v_decl interface{}
	_ = v_decl
	var v_field_decl interface{}
	_ = v_field_decl
	var v_name interface{}
	_ = v_name
	var v_scope interface{}
	_ = v_scope
	var v_shared interface{}
	_ = v_shared
	var v_sign interface{}
	_ = v_sign
	var v_start interface{}
	_ = v_start
	var v_type_token interface{}
	_ = v_type_token
	var v_value interface{}
	_ = v_value
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_shared = false
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"shared"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_shared = true
	}
	v_scope = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"store の範囲"}, pyKwDict()))
	if pyTruthy((!pyIn(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_scope, "value")}, pyKwDict())), pySetOf("guild", "member", "global")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"store の範囲は guild、member、global のどれかです。共有する場合は store shared member のように書いてください。", v_scope}, pyKwDict())))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"shared"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_shared = true
	}
	v_decl = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "StoreDecl"), pyMakeArgs([]interface{}{}, pyKwDict("scope", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_scope, "value")}, pyKwDict())), "line", pyGetAttr(v_start, "line"), "shared", v_shared)))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "store 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"store 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"store の項目名"}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{":", "store の項目"}, pyKwDict()))
		v_type_token = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"store の型"}, pyKwDict()))
		v_field_decl = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "StoreField"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "type_name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_type_token, "value")}, pyKwDict())), "line", pyGetAttr(v_name, "line"))))
		for _, tmp1 := range pyIter(pyCall(pyBuiltinValue("range"), pyMakeArgs([]interface{}{int64(2)}, pyKwDict()))) {
			v__ = tmp1
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"shared"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				tmp2 := true
				pySetAttr(v_field_decl, "shared", tmp2)
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"default"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					v_sign = int64(1)
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"-"}, pyKwDict()))) {
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						v_sign = pyUnaryOp("-", int64(1))
					}
					v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
					tmp3 := pyCall(pyGetAttr(v_self, "_fixed_value"), pyMakeArgs([]interface{}{v_value, v_sign}, pyKwDict()))
					pySetAttr(v_field_decl, "default", tmp3)
					tmp4 := true
					pySetAttr(v_field_decl, "has_default", tmp4)
				} else {
					break
				}
			}
		}
		_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "fields"), "append"), pyMakeArgs([]interface{}{v_field_decl}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_decl
}

func fn_parser_Parser_parse_schedule(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_decl interface{}
	_ = v_decl
	var v_factors interface{}
	_ = v_factors
	var v_name interface{}
	_ = v_name
	var v_seen_scope interface{}
	_ = v_seen_scope
	var v_seen_timing interface{}
	_ = v_seen_timing
	var v_start interface{}
	_ = v_start
	var v_token interface{}
	_ = v_token
	var v_unit interface{}
	_ = v_unit
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"schedule 名"}, pyKwDict()))
	v_decl = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ScheduleDecl"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "line", pyGetAttr(v_start, "line"))))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "schedule 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_seen_timing = false
	v_seen_scope = false
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"schedule 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp1 := pyUnaryOp("not", pyGetAttr(v_decl, "body"))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"permission"}, pyKwDict()))
			return tmp2
		}()) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "permissions"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"権限名"}, pyKwDict()))}, pyKwDict()))
		} else {
			if pyTruthy(func() interface{} {
				tmp3 := pyUnaryOp("not", pyGetAttr(v_decl, "body"))
				if !pyTruthy(tmp3) {
					return tmp3
				}
				tmp4 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"bot_permission"}, pyKwDict()))
				return tmp4
			}()) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "bot_permissions"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"権限名"}, pyKwDict()))}, pyKwDict()))
			} else {
				if pyTruthy(func() interface{} {
					tmp5 := pyUnaryOp("not", pyGetAttr(v_decl, "body"))
					if !pyTruthy(tmp5) {
						return tmp5
					}
					tmp6 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"bot_owner_only"}, pyKwDict()))
					return tmp6
				}()) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					tmp7 := true
					pySetAttr(v_decl, "bot_owner_only", tmp7)
				} else {
					if pyTruthy(func() interface{} {
						tmp8 := pyUnaryOp("not", pyGetAttr(v_decl, "body"))
						if !pyTruthy(tmp8) {
							return tmp8
						}
						tmp9 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"daily"}, pyKwDict()))
						return tmp9
					}()) {
						if pyTruthy(v_seen_timing) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"daily と every はどちらか1つだけ書けます。", v_start}, pyKwDict())))
						}
						v_seen_timing = true
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"at"}, pyKwDict())))) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"daily の後ろには at \"HH:MM\" が必要です。"}, pyKwDict())))
						}
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						tmp10 := "daily"
						pySetAttr(v_decl, "kind", tmp10)
						tmp11 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"daily at"}, pyKwDict()))}, pyKwDict()))
						pySetAttr(v_decl, "time_text", tmp11)
						if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"timezone"}, pyKwDict()))) {
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							tmp12 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"timezone"}, pyKwDict()))}, pyKwDict()))
							pySetAttr(v_decl, "timezone_name", tmp12)
						}
					} else {
						if pyTruthy(func() interface{} {
							tmp13 := pyUnaryOp("not", pyGetAttr(v_decl, "body"))
							if !pyTruthy(tmp13) {
								return tmp13
							}
							tmp14 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"every"}, pyKwDict()))
							return tmp14
						}()) {
							if pyTruthy(v_seen_timing) {
								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"daily と every はどちらか1つだけ書けます。", v_start}, pyKwDict())))
							}
							v_seen_timing = true
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
							if pyTruthy(func() interface{} {
								tmp15 := (!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))
								if pyTruthy(tmp15) {
									return tmp15
								}
								tmp16 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
								return tmp16
							}()) {
								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"every の後ろには整数が必要です。"}, pyKwDict())))
							}
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							v_unit = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"every の単位"}, pyKwDict()))
							v_factors = pyDictOf("seconds", int64(1), "minutes", int64(60), "hours", int64(3600), "days", int64(86400))
							if pyTruthy((!pyIn(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_unit, "value")}, pyKwDict())), v_factors))) {
								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"every の単位は seconds、minutes、hours、days のどれかです。", v_unit}, pyKwDict())))
							}
							tmp17 := "interval"
							pySetAttr(v_decl, "kind", tmp17)
							tmp18 := pyBinOp("*", pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), pyIndex(v_factors, pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_unit, "value")}, pyKwDict()))))
							pySetAttr(v_decl, "interval_seconds", tmp18)
						} else {
							if pyTruthy(func() interface{} {
								tmp19 := pyUnaryOp("not", pyGetAttr(v_decl, "body"))
								if !pyTruthy(tmp19) {
									return tmp19
								}
								tmp20 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"global"}, pyKwDict()))
								return tmp20
							}()) {
								if pyTruthy(v_seen_scope) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"実行範囲が重なっています。", v_start}, pyKwDict())))
								}
								v_seen_scope = true
								_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
								tmp21 := false
								pySetAttr(v_decl, "per_guild", tmp21)
							} else {
								if pyTruthy(func() interface{} {
									tmp22 := pyUnaryOp("not", pyGetAttr(v_decl, "body"))
									if !pyTruthy(tmp22) {
										return tmp22
									}
									tmp23 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"per"}, pyKwDict()))
									return tmp23
								}()) {
									if pyTruthy(v_seen_scope) {
										return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"実行範囲が重なっています。", v_start}, pyKwDict())))
									}
									v_seen_scope = true
									_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
									if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"guild"}, pyKwDict())))) {
										return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"per の後ろには guild が必要です。"}, pyKwDict())))
									}
									_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
									tmp24 := true
									pySetAttr(v_decl, "per_guild", tmp24)
								} else {
									_ = pyCall(pyGetAttr(pyGetAttr(v_decl, "body"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_statement"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
								}
							}
						}
					}
				}
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy(pyUnaryOp("not", v_seen_timing)) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"schedule には daily at \"HH:MM\" か every のどちらかが必要です。", v_start}, pyKwDict())))
	}
	return v_decl
}

func fn_parser_Parser__parse_params(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_what := pyPos(args, 1, "what", pyMissing)
	_ = v_what
	var v_param interface{}
	_ = v_param
	var v_params interface{}
	_ = v_params
	var v_type_name interface{}
	_ = v_type_name
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"(", v_what}, pyKwDict()))
	v_params = pyListOf()
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{")"}, pyKwDict())))) {
		for pyTruthy(true) {
			v_param = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"引数名"}, pyKwDict()))
			v_type_name = "unknown"
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{":"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				v_type_name = pyCall(pyGetAttr(v_self, "_expect_enum_name"), pyMakeArgs([]interface{}{"引数の型"}, pyKwDict()))
			}
			_ = pyCall(pyGetAttr(v_params, "append"), pyMakeArgs([]interface{}{pyTupleOf(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_param, "value")}, pyKwDict())), v_type_name)}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
				continue
			}
			break
		}
	}
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{")", v_what}, pyKwDict()))
	return v_params
}

func fn_parser_Parser_parse_function(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_declared interface{}
	_ = v_declared
	var v_name interface{}
	_ = v_name
	var v_params interface{}
	_ = v_params
	var v_start interface{}
	_ = v_start
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"関数名"}, pyKwDict()))
	v_params = pyCall(pyGetAttr(v_self, "_parse_params"), pyMakeArgs([]interface{}{"関数宣言"}, pyKwDict()))
	v_declared = pyCall(pyGetAttr(v_self, "parse_declared_block"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "FunctionDecl"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "params", v_params, "body", pyIndex(v_declared, int64(4)), "line", pyGetAttr(v_start, "line"), "permissions", pyIndex(v_declared, int64(0)), "bot_permissions", pyIndex(v_declared, int64(1)), "guild_only", pyIndex(v_declared, int64(2)), "bot_owner_only", pyIndex(v_declared, int64(3)))))
}

func fn_parser_Parser_parse_reminder(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_declared interface{}
	_ = v_declared
	var v_name interface{}
	_ = v_name
	var v_params interface{}
	_ = v_params
	var v_start interface{}
	_ = v_start
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"reminder 名"}, pyKwDict()))
	v_params = pyListOf()
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"("}, pyKwDict()))) {
		v_params = pyCall(pyGetAttr(v_self, "_parse_params"), pyMakeArgs([]interface{}{"reminder 宣言"}, pyKwDict()))
	}
	v_declared = pyCall(pyGetAttr(v_self, "parse_declared_block"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ReminderDecl"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "params", v_params, "body", pyIndex(v_declared, int64(4)), "line", pyGetAttr(v_start, "line"), "permissions", pyIndex(v_declared, int64(0)), "bot_permissions", pyIndex(v_declared, int64(1)), "guild_only", pyIndex(v_declared, int64(2)), "bot_owner_only", pyIndex(v_declared, int64(3)))))
}

func fn_parser_Parser_parse_history(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_decl interface{}
	_ = v_decl
	var v_name interface{}
	_ = v_name
	var v_seen_limit interface{}
	_ = v_seen_limit
	var v_shared interface{}
	_ = v_shared
	var v_start interface{}
	_ = v_start
	var v_suggestion interface{}
	_ = v_suggestion
	var v_token interface{}
	_ = v_token
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_shared = false
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"shared"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_shared = true
	}
	v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"履歴名"}, pyKwDict()))
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"shared"}, pyKwDict()))) {
		if pyTruthy(v_shared) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"shared が重なっています。", v_start}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_shared = true
	}
	v_decl = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "HistoryDecl"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "line", pyGetAttr(v_start, "line"), "shared", v_shared)))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "history 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_seen_limit = false
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"history 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"shared"}, pyKwDict()))) {
			if pyTruthy(pyGetAttr(v_decl, "shared")) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"shared が重なっています。", v_start}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			tmp1 := true
			pySetAttr(v_decl, "shared", tmp1)
			_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
			continue
		}
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"limit"}, pyKwDict())))) {
			v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_suggestion = ""
			if pyTruthy((pyEq(pyGetAttr(v_token, "kind"), "IDENT"))) {
				v_suggestion = fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), pyTupleOf("limit", "shared")}, pyKwDict()))
			}
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", "history の中には limit と shared だけ書けます。", v_suggestion), v_token}, pyKwDict())))
		}
		if pyTruthy(v_seen_limit) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"limit が重なっています。", v_start}, pyKwDict())))
		}
		v_seen_limit = true
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp2 := (!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))
			if pyTruthy(tmp2) {
				return tmp2
			}
			tmp3 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
			return tmp3
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"limit の後ろには整数が必要です。"}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		tmp4 := pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
		pySetAttr(v_decl, "limit", tmp4)
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_decl
}

func fn_parser_Parser__parse_command_name(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_what := pyPos(args, 1, "what", pyMissing)
	_ = v_what
	var v_command_name interface{}
	_ = v_command_name
	var v_name interface{}
	_ = v_name
	var v_part interface{}
	_ = v_part
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy((pyEq(pyGetAttr(v_token, "kind"), "STRING"))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{v_token}, pyKwDict()))
	}
	v_name = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{v_what}, pyKwDict()))
	v_command_name = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict()))
	for pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"-"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_part = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((pyEq(pyGetAttr(v_part, "kind"), "IDENT"))) {
			v_command_name = pyAugOp("+=", v_command_name, pyBinOp("+", "-", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_part, "value")}, pyKwDict()))))
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		} else {
			if pyTruthy(func() interface{} {
				tmp1 := (pyEq(pyGetAttr(v_part, "kind"), "NUMBER"))
				if !pyTruthy(tmp1) {
					return tmp1
				}
				tmp2 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_part, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
				return tmp2
			}()) {
				v_command_name = pyAugOp("+=", v_command_name, pyBinOp("+", "-", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_part, "value")}, pyKwDict()))}, pyKwDict()))))
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			} else {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"コマンド名の - の後ろには名前が必要です。", v_part}, pyKwDict())))
			}
		}
	}
	return v_command_name
}

func fn_parser_Parser__parse_locale(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_locale interface{}
	_ = v_locale
	var v_part interface{}
	_ = v_part
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"ロケール"}, pyKwDict()))
	v_locale = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
	for pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"-"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_part = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((pyEq(pyGetAttr(v_part, "kind"), "IDENT"))) {
			v_locale = pyAugOp("+=", v_locale, pyBinOp("+", "-", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_part, "value")}, pyKwDict()))))
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		} else {
			if pyTruthy(func() interface{} {
				tmp1 := (pyEq(pyGetAttr(v_part, "kind"), "NUMBER"))
				if !pyTruthy(tmp1) {
					return tmp1
				}
				tmp2 := pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_part, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict()))
				return tmp2
			}()) {
				v_locale = pyAugOp("+=", v_locale, pyBinOp("+", "-", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_part, "value")}, pyKwDict()))}, pyKwDict()))))
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			} else {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ロケールの - の後ろには名前が必要です。", v_part}, pyKwDict())))
			}
		}
	}
	return v_locale
}

func fn_parser_Parser__parse_localization(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_target := pyPos(args, 1, "target", pyMissing)
	_ = v_target
	v_kind := pyPos(args, 2, "kind", pyMissing)
	_ = v_kind
	var v_locale interface{}
	_ = v_locale
	var v_start interface{}
	_ = v_start
	var v_table interface{}
	_ = v_table
	var v_text interface{}
	_ = v_text
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_locale = pyCall(pyGetAttr(v_self, "_parse_locale"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_text = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{(pyStr(v_kind) + "_localization")}, pyKwDict()))}, pyKwDict()))
	v_table = pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_target, (pyStr(v_kind) + "_localizations")}, pyKwDict()))
	if pyTruthy((pyIn(v_locale, v_table))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_kind) + "_localization " + pyStr(v_locale) + " が重なっています。"), v_start}, pyKwDict())))
	}
	tmp1 := v_text
	pySetIndex(v_table, v_locale, tmp1)
	return nil
}

func fn_parser_Parser__parse_cooldown(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_target := pyPos(args, 1, "target", pyMissing)
	_ = v_target
	var v_factors interface{}
	_ = v_factors
	var v_key interface{}
	_ = v_key
	var v_rate interface{}
	_ = v_rate
	var v_start interface{}
	_ = v_start
	var v_token interface{}
	_ = v_token
	var v_unit interface{}
	_ = v_unit
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy((!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"cooldown の後ろには数値が必要です。"}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_unit = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"cooldown の単位"}, pyKwDict())), "value")}, pyKwDict()))
	v_factors = pyDictOf("seconds", int64(1), "minutes", int64(60), "hours", int64(3600))
	if pyTruthy((!pyIn(v_unit, v_factors))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"cooldown の単位は seconds、minutes、hours のどれかです。", v_start}, pyKwDict())))
	}
	tmp1 := pyBinOp("*", pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), pyIndex(v_factors, v_unit))
	pySetAttr(v_target, "cooldown_seconds", tmp1)
	for pyTruthy(func() interface{} {
		tmp2 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("per", "rate")))
		return tmp3
	}()) {
		v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
		if pyTruthy((pyEq(v_key, "per"))) {
			tmp4 := pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"cooldown の範囲"}, pyKwDict())), "value")}, pyKwDict()))
			pySetAttr(v_target, "cooldown_scope", tmp4)
		} else {
			v_rate = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy(func() interface{} {
				tmp5 := (!pyEq(pyGetAttr(v_rate, "kind"), "NUMBER"))
				if pyTruthy(tmp5) {
					return tmp5
				}
				tmp6 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_rate, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
				return tmp6
			}()) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"rate の後ろには整数が必要です。"}, pyKwDict())))
			}
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			tmp7 := pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_rate, "value")}, pyKwDict()))
			pySetAttr(v_target, "cooldown_rate", tmp7)
		}
	}
	return nil
}

func fn_parser_Parser__parse_command_header(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_target := pyPos(args, 1, "target", pyMissing)
	_ = v_target
	v_in_group := pyKw(args, "in_group", false)
	_ = v_in_group
	v_allow_description := pyKw(args, "allow_description", true)
	_ = v_allow_description
	var v_text interface{}
	_ = v_text
	if pyTruthy(func() interface{} {
		tmp1 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "SYMBOL"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "value"), pySetOf("=", "+=", "-=")))
		return tmp2
	}()) {
		return false
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"permission"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(pyGetAttr(v_target, "permissions"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"権限名"}, pyKwDict()))}, pyKwDict()))
		return true
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"bot_permission"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(pyGetAttr(v_target, "bot_permissions"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"権限名"}, pyKwDict()))}, pyKwDict()))
		return true
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"bot_owner_only"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		tmp3 := true
		pySetAttr(v_target, "bot_owner_only", tmp3)
		return true
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"guild_only"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		tmp4 := true
		pySetAttr(v_target, "guild_only", tmp4)
		return true
	}
	if pyTruthy(func() interface{} {
		tmp5 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"description"}, pyKwDict()))
		if !pyTruthy(tmp5) {
			return tmp5
		}
		tmp6 := v_allow_description
		return tmp6
	}()) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_text = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"description"}, pyKwDict()))}, pyKwDict()))
		if pyTruthy(pyGetAttr(v_target, "description")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"description は1つだけ書けます。"}, pyKwDict())))
		}
		tmp7 := v_text
		pySetAttr(v_target, "description", tmp7)
		return true
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"name_localization"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "_parse_localization"), pyMakeArgs([]interface{}{v_target, "name"}, pyKwDict()))
		return true
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"description_localization"}, pyKwDict()))) {
		if pyTruthy(pyUnaryOp("not", v_allow_description)) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ここには description_localization を書けません。"}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_parse_localization"), pyMakeArgs([]interface{}{v_target, "description"}, pyKwDict()))
		return true
	}
	if pyTruthy(func() interface{} {
		tmp8 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"contexts"}, pyKwDict()))
		if !pyTruthy(tmp8) {
			return tmp8
		}
		tmp9 := pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_next_is_symbol"), pyMakeArgs([]interface{}{"="}, pyKwDict())))
		return tmp9
	}()) {
		if pyTruthy(v_in_group) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"グループ内のコマンドには contexts を書けません。command_group へ書いてください。"}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIs(pyGetAttr(v_target, "contexts"), nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"contexts は1つだけ書けます。"}, pyKwDict())))
		}
		tmp10 := pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"実行文脈"}, pyKwDict()))
		pySetAttr(v_target, "contexts", tmp10)
		return true
	}
	if pyTruthy(func() interface{} {
		tmp11 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"installs"}, pyKwDict()))
		if !pyTruthy(tmp11) {
			return tmp11
		}
		tmp12 := pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_next_is_symbol"), pyMakeArgs([]interface{}{"="}, pyKwDict())))
		return tmp12
	}()) {
		if pyTruthy(v_in_group) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"グループ内のコマンドには installs を書けません。command_group へ書いてください。"}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy((!pyIs(pyGetAttr(v_target, "installs"), nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"installs は1つだけ書けます。"}, pyKwDict())))
		}
		tmp13 := pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"インストール種別"}, pyKwDict()))
		pySetAttr(v_target, "installs", tmp13)
		return true
	}
	if pyTruthy(func() interface{} {
		tmp14 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"guilds"}, pyKwDict()))
		if !pyTruthy(tmp14) {
			return tmp14
		}
		tmp15 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "STRING"))
		return tmp15
	}()) {
		if pyTruthy(v_in_group) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"グループ内のコマンドには guilds を書けません。command_group へ書いてください。"}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyGetAttr(v_target, "guild_ids")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"guilds は1つだけ書けます。"}, pyKwDict())))
		}
		tmp16 := pyCall(pyGetAttr(v_self, "_parse_string_list"), pyMakeArgs([]interface{}{"guilds"}, pyKwDict()))
		pySetAttr(v_target, "guild_ids", tmp16)
		return true
	}
	if pyTruthy(func() interface{} {
		tmp17 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"only_in_channels"}, pyKwDict()))
		if !pyTruthy(tmp17) {
			return tmp17
		}
		tmp18 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "STRING"))
		return tmp18
	}()) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyGetAttr(v_target, "channel_ids")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"only_in_channels は1つだけ書けます。"}, pyKwDict())))
		}
		tmp19 := pyCall(pyGetAttr(v_self, "_parse_string_list"), pyMakeArgs([]interface{}{"only_in_channels"}, pyKwDict()))
		pySetAttr(v_target, "channel_ids", tmp19)
		return true
	}
	if pyTruthy(func() interface{} {
		tmp20 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"only_in_channel_env"}, pyKwDict()))
		if !pyTruthy(tmp20) {
			return tmp20
		}
		tmp21 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "STRING"))
		return tmp21
	}()) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyGetAttr(v_target, "channel_env")) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"only_in_channel_env は1つだけ書けます。"}, pyKwDict())))
		}
		tmp22 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"only_in_channel_env"}, pyKwDict()))}, pyKwDict()))
		pySetAttr(v_target, "channel_env", tmp22)
		return true
	}
	if pyTruthy(func() interface{} {
		tmp23 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"cooldown"}, pyKwDict()))
		if !pyTruthy(tmp23) {
			return tmp23
		}
		tmp24 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "NUMBER"))
		return tmp24
	}()) {
		if pyTruthy((!pyIs(pyGetAttr(v_target, "cooldown_seconds"), nil))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"cooldown は1つだけ書けます。"}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "_parse_cooldown"), pyMakeArgs([]interface{}{v_target}, pyKwDict()))
		return true
	}
	return false
}

func fn_parser_Parser_parse_command(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_in_group := pyPos(args, 1, "in_group", false)
	_ = v_in_group
	var v_command interface{}
	_ = v_command
	var v_start interface{}
	_ = v_start
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_command = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Command"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(pyGetAttr(v_self, "_parse_command_name"), pyMakeArgs([]interface{}{"コマンド名"}, pyKwDict())), "line", pyGetAttr(v_start, "line"))))
	_ = pyCall(pyGetAttr(v_self, "_parse_command_body"), pyMakeArgs([]interface{}{v_command, v_start}, pyKwDict("in_group", v_in_group)))
	return v_command
}

func fn_parser_Parser__parse_command_body(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_command := pyPos(args, 1, "command", pyMissing)
	_ = v_command
	v_start := pyPos(args, 2, "start", pyMissing)
	_ = v_start
	v_in_group := pyKw(args, "in_group", false)
	_ = v_in_group
	v_allow_options := pyKw(args, "allow_options", true)
	_ = v_allow_options
	v_allow_description := pyKw(args, "allow_description", true)
	_ = v_allow_description
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "command 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"command 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(func() interface{} {
			tmp1 := pyUnaryOp("not", pyGetAttr(v_command, "body"))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := pyCall(pyGetAttr(v_self, "_parse_command_header"), pyMakeArgs([]interface{}{v_command}, pyKwDict("in_group", v_in_group, "allow_description", v_allow_description)))
			return tmp2
		}()) {
		} else {
			if pyTruthy(func() interface{} {
				tmp3 := pyUnaryOp("not", pyGetAttr(v_command, "body"))
				if !pyTruthy(tmp3) {
					return tmp3
				}
				tmp4 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"option"}, pyKwDict()))
				if !pyTruthy(tmp4) {
					return tmp4
				}
				tmp5 := v_allow_options
				if !pyTruthy(tmp5) {
					return tmp5
				}
				tmp6 := pyUnaryOp("not", func() interface{} {
					tmp7 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "SYMBOL"))
					if !pyTruthy(tmp7) {
						return tmp7
					}
					tmp8 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "value"), pySetOf("=", "+=", "-=")))
					return tmp8
				}())
				return tmp6
			}()) {
				_ = pyCall(pyGetAttr(pyGetAttr(v_command, "options"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_option"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
			} else {
				if pyTruthy(func() interface{} {
					tmp9 := pyUnaryOp("not", pyGetAttr(v_command, "body"))
					if !pyTruthy(tmp9) {
						return tmp9
					}
					tmp10 := (pyEq(pyGetAttr(v_command, "kind"), "prefix"))
					if !pyTruthy(tmp10) {
						return tmp10
					}
					tmp11 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"aliases"}, pyKwDict()))
					if !pyTruthy(tmp11) {
						return tmp11
					}
					tmp12 := pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_next_is_symbol"), pyMakeArgs([]interface{}{"="}, pyKwDict())))
					return tmp12
				}()) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					for pyTruthy(true) {
						_ = pyCall(pyGetAttr(pyGetAttr(v_command, "aliases"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_command_name"), pyMakeArgs([]interface{}{"別名"}, pyKwDict()))}, pyKwDict()))
						if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							continue
						}
						break
					}
				} else {
					if pyTruthy(func() interface{} {
						tmp13 := pyUnaryOp("not", pyGetAttr(v_command, "body"))
						if !pyTruthy(tmp13) {
							return tmp13
						}
						tmp14 := (pyEq(pyGetAttr(v_command, "kind"), "prefix"))
						if !pyTruthy(tmp14) {
							return tmp14
						}
						tmp15 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"prefix"}, pyKwDict()))
						if !pyTruthy(tmp15) {
							return tmp15
						}
						tmp16 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "STRING"))
						return tmp16
					}()) {
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						if pyTruthy((!pyIs(pyGetAttr(v_command, "prefix"), nil))) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"prefix は1つだけ書けます。", v_start}, pyKwDict())))
						}
						tmp17 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"prefix"}, pyKwDict()))}, pyKwDict()))
						pySetAttr(v_command, "prefix", tmp17)
					} else {
						if pyTruthy(func() interface{} {
							tmp18 := pyUnaryOp("not", pyGetAttr(v_command, "body"))
							if !pyTruthy(tmp18) {
								return tmp18
							}
							tmp19 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"option"}, pyKwDict()))
							if !pyTruthy(tmp19) {
								return tmp19
							}
							tmp20 := pyUnaryOp("not", func() interface{} {
								tmp21 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "SYMBOL"))
								if !pyTruthy(tmp21) {
									return tmp21
								}
								tmp22 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "value"), pySetOf("=", "+=", "-=")))
								return tmp22
							}())
							return tmp20
						}()) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ここには option を書けません。", v_start}, pyKwDict())))
						} else {
							if pyTruthy(func() interface{} {
								tmp23 := pyUnaryOp("not", pyGetAttr(v_command, "body"))
								if !pyTruthy(tmp23) {
									return tmp23
								}
								tmp24 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"description"}, pyKwDict()))
								if !pyTruthy(tmp24) {
									return tmp24
								}
								tmp25 := pyUnaryOp("not", func() interface{} {
									tmp26 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "SYMBOL"))
									if !pyTruthy(tmp26) {
										return tmp26
									}
									tmp27 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "value"), pySetOf("=", "+=", "-=")))
									return tmp27
								}())
								return tmp25
							}()) {
								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ここには description を書けません。", v_start}, pyKwDict())))
							} else {
								_ = pyCall(pyGetAttr(pyGetAttr(v_command, "body"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_statement"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
							}
						}
					}
				}
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return nil
}

func fn_parser_Parser_parse_command_group(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_depth := pyPos(args, 1, "depth", int64(1))
	_ = v_depth
	var v_group interface{}
	_ = v_group
	var v_start interface{}
	_ = v_start
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_group = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "CommandGroup"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(pyGetAttr(v_self, "_parse_command_name"), pyMakeArgs([]interface{}{"グループ名"}, pyKwDict())), "line", pyGetAttr(v_start, "line"))))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "command_group 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"command_group 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"command"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(pyGetAttr(v_group, "commands"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_command"), pyMakeArgs([]interface{}{}, pyKwDict("in_group", true)))}, pyKwDict()))
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"command_group"}, pyKwDict()))) {
				if pyTruthy((pyCompare(v_depth, int64(2)) >= 0)) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"command_group は2階層までです（例: /config admin reset）。", v_start}, pyKwDict())))
				}
				_ = pyCall(pyGetAttr(pyGetAttr(v_group, "groups"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_command_group"), pyMakeArgs([]interface{}{}, pyKwDict("depth", pyBinOp("+", v_depth, int64(1)))))}, pyKwDict()))
			} else {
				if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_parse_command_header"), pyMakeArgs([]interface{}{v_group}, pyKwDict("in_group", (pyCompare(v_depth, int64(1)) > 0)))))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"command_group の中には description、permission、bot_permission、bot_owner_only、guild_only、contexts、installs、guilds、cooldown、only_in_channels、only_in_channel_env、command、command_group だけ書けます。"}, pyKwDict())))
				}
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_group
}

func fn_parser_Parser_parse_context_menu(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_command interface{}
	_ = v_command
	var v_kind interface{}
	_ = v_kind
	var v_kind_token interface{}
	_ = v_kind_token
	var v_name interface{}
	_ = v_name
	var v_start interface{}
	_ = v_start
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_kind_token = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"context_menu の種類"}, pyKwDict()))
	v_kind = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_kind_token, "value")}, pyKwDict()))
	if pyTruthy((!pyIn(v_kind, pySetOf("user", "message")))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"context_menu の種類は user か message です。", v_kind_token}, pyKwDict())))
	}
	v_name = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"context_menu 名"}, pyKwDict()))}, pyKwDict()))
	v_command = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Command"), pyMakeArgs([]interface{}{}, pyKwDict("name", v_name, "line", pyGetAttr(v_start, "line"), "kind", ("context_"+pyStr(v_kind)))))
	_ = pyCall(pyGetAttr(v_self, "_parse_command_body"), pyMakeArgs([]interface{}{v_command, v_start}, pyKwDict("allow_options", false, "allow_description", false)))
	return v_command
}

func fn_parser_Parser_parse_prefix_command(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_command interface{}
	_ = v_command
	var v_start interface{}
	_ = v_start
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_command = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Command"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(pyGetAttr(v_self, "_parse_command_name"), pyMakeArgs([]interface{}{"コマンド名"}, pyKwDict())), "line", pyGetAttr(v_start, "line"), "kind", "prefix")))
	_ = pyCall(pyGetAttr(v_self, "_parse_command_body"), pyMakeArgs([]interface{}{v_command, v_start}, pyKwDict()))
	return v_command
}

func fn_parser_Parser_parse_option(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_key interface{}
	_ = v_key
	var v_option interface{}
	_ = v_option
	var v_option_name interface{}
	_ = v_option_name
	var v_sign interface{}
	_ = v_sign
	var v_start interface{}
	_ = v_start
	var v_token interface{}
	_ = v_token
	var v_type_name interface{}
	_ = v_type_name
	var v_type_token interface{}
	_ = v_type_token
	var v_value interface{}
	_ = v_value
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy((pyEq(pyGetAttr(v_token, "kind"), "STRING"))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_option_name = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{v_token}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(&pyModule{name: "re"}, "fullmatch"), pyMakeArgs([]interface{}{"[A-Za-z_][A-Za-z0-9_]*", v_option_name}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"引用符で書くオプション名は、英字か _ で始まる英数字と _ だけにしてください（本文でそのまま参照するため）。", v_token}, pyKwDict())))
		}
	} else {
		v_option_name = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"オプション名"}, pyKwDict())), "value")}, pyKwDict()))
	}
	if pyTruthy((pyIn(v_option_name, g_parser_OPERATOR_WORDS))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_option_name) + " は演算子・固定値のためオプション名に使えません。"), v_token}, pyKwDict())))
	}
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{":", "option 宣言"}, pyKwDict()))
	v_type_token = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"オプションの型"}, pyKwDict()))
	v_type_name = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_type_token, "value")}, pyKwDict()))
	for pyTruthy(func() interface{} {
		tmp1 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"-"}, pyKwDict()))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "IDENT"))
		return tmp2
	}()) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_type_name = pyAugOp("+=", v_type_name, pyBinOp("+", "-", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))))
	}
	v_option = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Option"), pyMakeArgs([]interface{}{}, pyKwDict("name", v_option_name, "type_name", v_type_name, "line", pyGetAttr(v_start, "line"))))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "option 宣言"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"option 宣言が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"description"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			tmp3 := pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"description"}, pyKwDict()))}, pyKwDict()))
			pySetAttr(v_option, "description", tmp3)
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"name_localization"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "_parse_localization"), pyMakeArgs([]interface{}{v_option, "name"}, pyKwDict()))
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"description_localization"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "_parse_localization"), pyMakeArgs([]interface{}{v_option, "description"}, pyKwDict()))
				} else {
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"required"}, pyKwDict()))) {
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						tmp4 := true
						pySetAttr(v_option, "required", tmp4)
					} else {
						if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"default"}, pyKwDict()))) {
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							v_sign = int64(1)
							if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"-"}, pyKwDict()))) {
								_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
								v_sign = pyUnaryOp("-", int64(1))
							}
							v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
							if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict())))) {
								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"default には固定の値が必要です。"}, pyKwDict())))
							}
							tmp5 := func() interface{} {
								if pyTruthy((pyCompare(v_sign, int64(0)) < 0)) {
									return pyBinOp("*", v_sign, pyGetAttr(v_value, "value"))
								}
								return pyGetAttr(v_value, "value")
							}()
							pySetAttr(v_option, "default", tmp5)
							tmp6 := true
							pySetAttr(v_option, "has_default", tmp6)
						} else {
							if pyTruthy(func() interface{} {
								tmp7 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"min"}, pyKwDict()))
								if pyTruthy(tmp7) {
									return tmp7
								}
								tmp8 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"max"}, pyKwDict()))
								return tmp8
							}()) {
								v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
								v_sign = int64(1)
								if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"-"}, pyKwDict()))) {
									_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
									v_sign = pyUnaryOp("-", int64(1))
								}
								v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
								if pyTruthy((!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " の後ろには数値が必要です。")}, pyKwDict())))
								}
								_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
								if pyTruthy((pyEq(v_key, "min"))) {
									tmp9 := pyBinOp("*", v_sign, pyGetAttr(v_token, "value"))
									pySetAttr(v_option, "minimum", tmp9)
								} else {
									tmp10 := pyBinOp("*", v_sign, pyGetAttr(v_token, "value"))
									pySetAttr(v_option, "maximum", tmp10)
								}
							} else {
								if pyTruthy(func() interface{} {
									tmp11 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"min_length"}, pyKwDict()))
									if pyTruthy(tmp11) {
										return tmp11
									}
									tmp12 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"max_length"}, pyKwDict()))
									return tmp12
								}()) {
									v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
									v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
									if pyTruthy(func() interface{} {
										tmp13 := (!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))
										if pyTruthy(tmp13) {
											return tmp13
										}
										tmp14 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
										return tmp14
									}()) {
										return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " の後ろには整数が必要です。")}, pyKwDict())))
									}
									_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
									_ = pyCall(pyBuiltinValue("setattr"), pyMakeArgs([]interface{}{v_option, v_key, pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))}, pyKwDict()))
								} else {
									if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"choices"}, pyKwDict()))) {
										_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
										if pyTruthy(pyGetAttr(v_option, "choices")) {
											return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choices は1つだけ書けます。", v_start}, pyKwDict())))
										}
										tmp15 := pyCall(pyGetAttr(v_self, "_parse_choices"), pyMakeArgs([]interface{}{}, pyKwDict()))
										pySetAttr(v_option, "choices", tmp15)
									} else {
										if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"autocomplete"}, pyKwDict()))) {
											_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
											if pyTruthy((!pyIs(pyGetAttr(v_option, "autocomplete"), nil))) {
												return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"autocomplete は1つだけ書けます。", v_start}, pyKwDict())))
											}
											tmp16 := pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"候補を返す関数名"}, pyKwDict())), "value")}, pyKwDict()))
											pySetAttr(v_option, "autocomplete", tmp16)
										} else {
											if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"max_size"}, pyKwDict()))) {
												_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
												v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
												if pyTruthy(func() interface{} {
													tmp17 := (!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))
													if pyTruthy(tmp17) {
														return tmp17
													}
													tmp18 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
													return tmp18
												}()) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"max_size の後ろには整数が必要です。"}, pyKwDict())))
												}
												_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
												tmp19 := pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
												pySetAttr(v_option, "max_size", tmp19)
											} else {
												if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"extensions"}, pyKwDict()))) {
													_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
													if pyTruthy(pyGetAttr(v_option, "extensions")) {
														return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"extensions は1つだけ書けます。", v_start}, pyKwDict())))
													}
													tmp20 := pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"拡張子"}, pyKwDict()))
													pySetAttr(v_option, "extensions", tmp20)
												} else {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"option の中には description、required、default、min、max、min_length、max_length、choices、autocomplete、max_size、extensions、name_localization、description_localization だけ書けます。"}, pyKwDict())))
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
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_option
}

func fn_parser_Parser__parse_choices(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_choice interface{}
	_ = v_choice
	var v_choices interface{}
	_ = v_choices
	var v_name interface{}
	_ = v_name
	var v_sign interface{}
	_ = v_sign
	var v_start interface{}
	_ = v_start
	var v_value interface{}
	_ = v_value
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "choices"}, pyKwDict()))
	v_choices = pyListOf()
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choices が閉じていません。"}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"choice"}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choices の中には choice だけ書けます。"}, pyKwDict())))
		}
		v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_name = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_expect_string"), pyMakeArgs([]interface{}{"choice の表示名"}, pyKwDict()))}, pyKwDict()))
		v_sign = int64(1)
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"-"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_sign = pyUnaryOp("-", int64(1))
		}
		v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_value, pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal")}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の値には固定の値が必要です。"}, pyKwDict())))
		}
		v_choice = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ChoiceDecl"), pyMakeArgs([]interface{}{}, pyKwDict("name", v_name, "value", func() interface{} {
			if pyTruthy((pyCompare(v_sign, int64(0)) < 0)) {
				return pyBinOp("*", v_sign, pyGetAttr(v_value, "value"))
			}
			return pyGetAttr(v_value, "value")
		}(), "line", pyGetAttr(v_start, "line"))))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"{"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
			for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
				if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"name_localization"}, pyKwDict())))) {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"choice の中には name_localization だけ書けます。"}, pyKwDict())))
				}
				_ = pyCall(pyGetAttr(v_self, "_parse_localization"), pyMakeArgs([]interface{}{v_choice, "name"}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
			}
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		}
		_ = pyCall(pyGetAttr(v_choices, "append"), pyMakeArgs([]interface{}{v_choice}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_choices
}

func fn_parser_Parser__parse_allow_mentions(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"メンション種別"}, pyKwDict()))
}

func fn_parser_Parser__parse_trailing_options(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_key interface{}
	_ = v_key
	var v_options interface{}
	_ = v_options
	v_options = pyDictOf()
	for pyTruthy(func() interface{} {
		tmp1 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("allow_mentions", "allow_mention", "reply_to", "attach", "sticker", "video", "gif", "silent")))
		return tmp2
	}()) {
		v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
		if pyTruthy((pyEq(v_key, "silent"))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			tmp3 := true
			pySetIndex(v_options, "silent", tmp3)
		} else {
			if pyTruthy((pyEq(v_key, "allow_mentions"))) {
				_ = pyCall(pyGetAttr(pyCall(pyGetAttr(v_options, "setdefault"), pyMakeArgs([]interface{}{"allow_mentions", pyListOf()}, pyKwDict())), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_allow_mentions"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
			} else {
				if pyTruthy((pyEq(v_key, "allow_mention"))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					_ = pyCall(pyGetAttr(pyCall(pyGetAttr(v_options, "setdefault"), pyMakeArgs([]interface{}{"allow_targets", pyListOf()}, pyKwDict())), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
				} else {
					if pyTruthy((pyEq(v_key, "attach"))) {
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						_ = pyCall(pyGetAttr(pyCall(pyGetAttr(v_options, "setdefault"), pyMakeArgs([]interface{}{"attachments", pyListOf()}, pyKwDict())), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
					} else {
						if pyTruthy((pyEq(v_key, "sticker"))) {
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							_ = pyCall(pyGetAttr(pyCall(pyGetAttr(v_options, "setdefault"), pyMakeArgs([]interface{}{"stickers", pyListOf()}, pyKwDict())), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
						} else {
							if pyTruthy((pyIn(v_key, pySetOf("video", "gif")))) {
								_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
								_ = pyCall(pyGetAttr(pyCall(pyGetAttr(v_options, "setdefault"), pyMakeArgs([]interface{}{"media_urls", pyListOf()}, pyKwDict())), "append"), pyMakeArgs([]interface{}{pyTupleOf(v_key, pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict())))}, pyKwDict()))
							} else {
								_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
								if pyTruthy((pyIn("reference", v_options))) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reply_to は1つだけ書けます。"}, pyKwDict())))
								}
								tmp4 := pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))
								pySetIndex(v_options, "reference", tmp4)
							}
						}
					}
				}
			}
		}
	}
	return v_options
}

func fn_parser_Parser_parse_payload(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_kind interface{}
	_ = v_kind
	var v_payload interface{}
	_ = v_payload
	var v_start interface{}
	_ = v_start
	var v_token interface{}
	_ = v_token
	v_start = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "返信ブロック"}, pyKwDict()))
	v_payload = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "PayloadDecl"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_start, "line"))))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"返信ブロックが閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"content"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			tmp1 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
			pySetAttr(v_payload, "content", tmp1)
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"embed"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(pyGetAttr(v_payload, "embeds"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_embed"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"buttons"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(pyGetAttr(v_payload, "buttons"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_buttons"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
				} else {
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"select"}, pyKwDict()))) {
						_ = pyCall(pyGetAttr(pyGetAttr(v_payload, "selects"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_select"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
					} else {
						if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"pages"}, pyKwDict()))) {
							_ = pyCall(pyGetAttr(pyGetAttr(v_payload, "pages"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_pages"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
						} else {
							if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"layout"}, pyKwDict()))) {
								if pyTruthy((!pyIs(pyGetAttr(v_payload, "layout"), nil))) {
									return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"layout は1つだけ書けます。", v_start}, pyKwDict())))
								}
								tmp2 := pyCall(pyGetAttr(v_self, "parse_layout"), pyMakeArgs([]interface{}{}, pyKwDict()))
								pySetAttr(v_payload, "layout", tmp2)
							} else {
								if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"poll"}, pyKwDict()))) {
									if pyTruthy((!pyIs(pyGetAttr(v_payload, "poll"), nil))) {
										return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll は1つだけ書けます。", v_start}, pyKwDict())))
									}
									tmp3 := pyCall(pyGetAttr(v_self, "parse_poll"), pyMakeArgs([]interface{}{}, pyKwDict()))
									pySetAttr(v_payload, "poll", tmp3)
								} else {
									if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"allow_mentions"}, pyKwDict()))) {
										_ = pyCall(pyGetAttr(pyGetAttr(v_payload, "allow_mentions"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_allow_mentions"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
									} else {
										if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"allow_mention"}, pyKwDict()))) {
											_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
											_ = pyCall(pyGetAttr(pyGetAttr(v_payload, "allow_targets"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
										} else {
											if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"reply_to"}, pyKwDict()))) {
												_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
												if pyTruthy((!pyIs(pyGetAttr(v_payload, "reference"), nil))) {
													return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reply_to は1つだけ書けます。", v_start}, pyKwDict())))
												}
												tmp4 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
												pySetAttr(v_payload, "reference", tmp4)
											} else {
												if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"attach"}, pyKwDict()))) {
													_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
													_ = pyCall(pyGetAttr(pyGetAttr(v_payload, "attachments"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
												} else {
													if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"sticker"}, pyKwDict()))) {
														_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
														_ = pyCall(pyGetAttr(pyGetAttr(v_payload, "stickers"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
													} else {
														if pyTruthy(func() interface{} {
															tmp5 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"video"}, pyKwDict()))
															if pyTruthy(tmp5) {
																return tmp5
															}
															tmp6 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"gif"}, pyKwDict()))
															return tmp6
														}()) {
															v_kind = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
															_ = pyCall(pyGetAttr(pyGetAttr(v_payload, "media_urls"), "append"), pyMakeArgs([]interface{}{pyTupleOf(v_kind, pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())))}, pyKwDict()))
														} else {
															if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"clear_attachments"}, pyKwDict()))) {
																_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
																tmp7 := true
																pySetAttr(v_payload, "clear_attachments", tmp7)
															} else {
																if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"timeout"}, pyKwDict()))) {
																	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
																	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
																	if pyTruthy((!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))) {
																		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"timeout の後ろには秒数が必要です。"}, pyKwDict())))
																	}
																	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
																	tmp8 := pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
																	pySetAttr(v_payload, "timeout", tmp8)
																} else {
																	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"owner_only"}, pyKwDict()))) {
																		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
																		tmp9 := true
																		pySetAttr(v_payload, "owner_only", tmp9)
																	} else {
																		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"silent"}, pyKwDict()))) {
																			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
																			tmp10 := true
																			pySetAttr(v_payload, "silent", tmp10)
																		} else {
																			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"返信ブロックには content、embed、buttons、select、pages、layout、poll、attach、sticker、video、gif、clear_attachments、allow_mentions、allow_mention、reply_to、timeout、owner_only、silent だけ書けます。"}, pyKwDict())))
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
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_payload
}

func fn_parser_Parser_parse_poll(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_answer_start interface{}
	_ = v_answer_start
	var v_emoji interface{}
	_ = v_emoji
	var v_poll interface{}
	_ = v_poll
	var v_start interface{}
	_ = v_start
	var v_text interface{}
	_ = v_text
	var v_unit interface{}
	_ = v_unit
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_poll = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "PollDecl"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_start, "line"))))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "poll"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"question"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy((!pyIs(pyGetAttr(v_poll, "question"), nil))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll の question は1つだけ書けます。", v_start}, pyKwDict())))
			}
			tmp1 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
			pySetAttr(v_poll, "question", tmp1)
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"answer"}, pyKwDict()))) {
				v_answer_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				v_text = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
				v_emoji = nil
				if pyTruthy(func() interface{} {
					tmp2 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"emoji"}, pyKwDict()))
					if !pyTruthy(tmp2) {
						return tmp2
					}
					tmp3 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "line"), pyGetAttr(v_answer_start, "line")))
					return tmp3
				}()) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					v_emoji = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
				}
				_ = pyCall(pyGetAttr(pyGetAttr(v_poll, "answers"), "append"), pyMakeArgs([]interface{}{pyTupleOf(v_text, v_emoji, pyGetAttr(v_answer_start, "line"))}, pyKwDict()))
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"duration_hours"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					tmp4 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
					pySetAttr(v_poll, "duration_hours", tmp4)
				} else {
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"duration"}, pyKwDict()))) {
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						tmp5 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
						pySetAttr(v_poll, "duration_hours", tmp5)
						v_unit = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"duration の単位"}, pyKwDict()))
						if pyTruthy((!pyIn(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_unit, "value")}, pyKwDict())), pySetOf("hours", "days")))) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll の duration の単位は hours か days です。", v_unit}, pyKwDict())))
						}
						if pyTruthy((pyEq(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_unit, "value")}, pyKwDict())), "days"))) {
							tmp6 := pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Binary"), pyMakeArgs([]interface{}{}, pyKwDict("op", "*", "left", pyGetAttr(v_poll, "duration_hours"), "right", pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", int64(24), "line", pyGetAttr(v_unit, "line")))), "line", pyGetAttr(v_unit, "line"))))
							pySetAttr(v_poll, "duration_hours", tmp6)
						}
					} else {
						if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"multiple"}, pyKwDict()))) {
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							tmp7 := true
							pySetAttr(v_poll, "multiple", tmp7)
						} else {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"poll の中には question、answer、duration_hours、duration、multiple だけ書けます。"}, pyKwDict())))
						}
					}
				}
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_poll
}

func fn_parser_Parser_parse_layout(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_layout interface{}
	_ = v_layout
	var v_start interface{}
	_ = v_start
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_layout = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "LayoutDecl"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_start, "line"))))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "layout"}, pyKwDict()))
	tmp1 := pyCall(pyGetAttr(v_self, "_parse_layout_items"), pyMakeArgs([]interface{}{v_start}, pyKwDict("top", true)))
	pySetAttr(v_layout, "items", tmp1)
	return v_layout
}

func fn_parser_Parser__parse_layout_items(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_start := pyPos(args, 1, "start", pyMissing)
	_ = v_start
	v_top := pyKw(args, "top", false)
	_ = v_top
	var v_items interface{}
	_ = v_items
	v_items = pyListOf()
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"layout が閉じていません。", v_start}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_items, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_layout_item"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_items
}

func fn_parser_Parser__parse_layout_item(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_image interface{}
	_ = v_image
	var v_image_start interface{}
	_ = v_image_start
	var v_item interface{}
	_ = v_item
	var v_key interface{}
	_ = v_key
	var v_start interface{}
	_ = v_start
	var v_text_start interface{}
	_ = v_text_start
	var v_thumb interface{}
	_ = v_thumb
	var v_thumb_start interface{}
	_ = v_thumb_start
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"container"}, pyKwDict()))) {
		v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_item = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "LayoutItem"), pyMakeArgs([]interface{}{}, pyKwDict("kind", "container", "line", pyGetAttr(v_start, "line"))))
		for pyTruthy(func() interface{} {
			tmp1 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("color", "spoiler")))
			if !pyTruthy(tmp2) {
				return tmp2
			}
			tmp3 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "line"), pyGetAttr(v_start, "line")))
			return tmp3
		}()) {
			v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
			if pyTruthy((pyEq(v_key, "color"))) {
				tmp4 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
				pySetIndex(pyGetAttr(v_item, "options"), "color", tmp4)
			} else {
				tmp5 := true
				pySetIndex(pyGetAttr(v_item, "options"), "spoiler", tmp5)
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "container"}, pyKwDict()))
		tmp6 := pyCall(pyGetAttr(v_self, "_parse_layout_items"), pyMakeArgs([]interface{}{v_start}, pyKwDict()))
		pySetAttr(v_item, "children", tmp6)
		return v_item
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"text"}, pyKwDict()))) {
		v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "LayoutItem"), pyMakeArgs([]interface{}{}, pyKwDict("kind", "text", "line", pyGetAttr(v_start, "line"), "value", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"separator"}, pyKwDict()))) {
		v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_item = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "LayoutItem"), pyMakeArgs([]interface{}{}, pyKwDict("kind", "separator", "line", pyGetAttr(v_start, "line"))))
		for pyTruthy(func() interface{} {
			tmp7 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
			if !pyTruthy(tmp7) {
				return tmp7
			}
			tmp8 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("large", "small", "hidden")))
			return tmp8
		}()) {
			v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
			if pyTruthy((pyEq(v_key, "hidden"))) {
				tmp9 := false
				pySetIndex(pyGetAttr(v_item, "options"), "visible", tmp9)
			} else {
				tmp10 := v_key
				pySetIndex(pyGetAttr(v_item, "options"), "spacing", tmp10)
			}
		}
		return v_item
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"section"}, pyKwDict()))) {
		v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_item = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "LayoutItem"), pyMakeArgs([]interface{}{}, pyKwDict("kind", "section", "line", pyGetAttr(v_start, "line"))))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "section"}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
			if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"section が閉じていません。", v_start}, pyKwDict())))
			}
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"text"}, pyKwDict()))) {
				v_text_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				_ = pyCall(pyGetAttr(pyGetAttr(v_item, "children"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "LayoutItem"), pyMakeArgs([]interface{}{}, pyKwDict("kind", "text", "line", pyGetAttr(v_text_start, "line"), "value", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())))))}, pyKwDict()))
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"thumbnail"}, pyKwDict()))) {
					v_thumb_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					if pyTruthy((!pyIs(pyGetAttr(v_item, "accessory"), nil))) {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"section のアクセサリは1つだけです。", v_start}, pyKwDict())))
					}
					v_thumb = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "LayoutItem"), pyMakeArgs([]interface{}{}, pyKwDict("kind", "thumbnail", "line", pyGetAttr(v_thumb_start, "line"), "value", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())))))
					for pyTruthy(func() interface{} {
						tmp11 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
						if !pyTruthy(tmp11) {
							return tmp11
						}
						tmp12 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("description", "spoiler")))
						if !pyTruthy(tmp12) {
							return tmp12
						}
						tmp13 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "line"), pyGetAttr(v_thumb_start, "line")))
						return tmp13
					}()) {
						v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
						if pyTruthy((pyEq(v_key, "description"))) {
							tmp14 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
							pySetIndex(pyGetAttr(v_thumb, "options"), "description", tmp14)
						} else {
							tmp15 := true
							pySetIndex(pyGetAttr(v_thumb, "options"), "spoiler", tmp15)
						}
					}
					tmp16 := v_thumb
					pySetAttr(v_item, "accessory", tmp16)
				} else {
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"button"}, pyKwDict()))) {
						if pyTruthy((!pyIs(pyGetAttr(v_item, "accessory"), nil))) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"section のアクセサリは1つだけです。", v_start}, pyKwDict())))
						}
						tmp17 := pyCall(pyGetAttr(v_self, "_parse_button"), pyMakeArgs([]interface{}{}, pyKwDict()))
						pySetAttr(v_item, "accessory", tmp17)
					} else {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"section の中には text、thumbnail、button だけ書けます。"}, pyKwDict())))
					}
				}
			}
			_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return v_item
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"gallery"}, pyKwDict()))) {
		v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_item = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "LayoutItem"), pyMakeArgs([]interface{}{}, pyKwDict("kind", "gallery", "line", pyGetAttr(v_start, "line"))))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "gallery"}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
			if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"gallery が閉じていません。", v_start}, pyKwDict())))
			}
			if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"image"}, pyKwDict())))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"gallery の中には image だけ書けます。"}, pyKwDict())))
			}
			v_image_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_image = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "LayoutItem"), pyMakeArgs([]interface{}{}, pyKwDict("kind", "image", "line", pyGetAttr(v_image_start, "line"), "value", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())))))
			for pyTruthy(func() interface{} {
				tmp18 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
				if !pyTruthy(tmp18) {
					return tmp18
				}
				tmp19 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("description", "spoiler")))
				if !pyTruthy(tmp19) {
					return tmp19
				}
				tmp20 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "line"), pyGetAttr(v_image_start, "line")))
				return tmp20
			}()) {
				v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
				if pyTruthy((pyEq(v_key, "description"))) {
					tmp21 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
					pySetIndex(pyGetAttr(v_image, "options"), "description", tmp21)
				} else {
					tmp22 := true
					pySetIndex(pyGetAttr(v_image, "options"), "spoiler", tmp22)
				}
			}
			_ = pyCall(pyGetAttr(pyGetAttr(v_item, "children"), "append"), pyMakeArgs([]interface{}{v_image}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return v_item
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"action_row"}, pyKwDict()))) {
		v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_item = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "LayoutItem"), pyMakeArgs([]interface{}{}, pyKwDict("kind", "action_row", "line", pyGetAttr(v_start, "line"))))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "action_row"}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
			if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"action_row が閉じていません。", v_start}, pyKwDict())))
			}
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"buttons"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(pyGetAttr(v_item, "buttons"), "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_buttons"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"button"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(pyGetAttr(v_item, "buttons"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_button"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
				} else {
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"select"}, pyKwDict()))) {
						_ = pyCall(pyGetAttr(pyGetAttr(v_item, "selects"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_select"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
					} else {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"action_row の中には buttons、button、select だけ書けます。"}, pyKwDict())))
					}
				}
			}
			_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return v_item
	}
	return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"layout の中には container、text、separator、section、gallery、action_row だけ書けます。", v_token}, pyKwDict())))
}

func fn_parser_Parser_parse_embed(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_embed interface{}
	_ = v_embed
	var v_field_start interface{}
	_ = v_field_start
	var v_inline interface{}
	_ = v_inline
	var v_key interface{}
	_ = v_key
	var v_key_token interface{}
	_ = v_key_token
	var v_keys interface{}
	_ = v_keys
	var v_mod interface{}
	_ = v_mod
	var v_name interface{}
	_ = v_name
	var v_start interface{}
	_ = v_start
	var v_value interface{}
	_ = v_value
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_embed = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "EmbedDecl"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_start, "line"))))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "embed"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_keys = pySetOf("title", "description", "color", "url", "footer", "thumbnail", "image", "author", "timestamp")
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"embed が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"field"}, pyKwDict()))) {
			v_field_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_name = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_inline = false
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"inline"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				v_inline = true
			}
			_ = pyCall(pyGetAttr(pyGetAttr(v_embed, "fields"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "EmbedField"), pyMakeArgs([]interface{}{}, pyKwDict("name", v_name, "value", v_value, "line", pyGetAttr(v_field_start, "line"), "inline", v_inline)))}, pyKwDict()))
		} else {
			if pyTruthy(func() interface{} {
				tmp1 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
				if !pyTruthy(tmp1) {
					return tmp1
				}
				tmp2 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), v_keys))
				return tmp2
			}()) {
				v_key_token = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_key_token, "value")}, pyKwDict()))
				if pyTruthy(func() interface{} {
					tmp3 := (pyEq(v_key, "timestamp"))
					if !pyTruthy(tmp3) {
						return tmp3
					}
					tmp4 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"now"}, pyKwDict()))
					return tmp4
				}()) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					_ = pyCall(pyGetAttr(pyGetAttr(v_embed, "items"), "append"), pyMakeArgs([]interface{}{pyTupleOf(v_key, pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", "now", "line", pyGetAttr(v_key_token, "line")))), pyGetAttr(v_key_token, "line"))}, pyKwDict()))
					_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
					continue
				}
				_ = pyCall(pyGetAttr(pyGetAttr(v_embed, "items"), "append"), pyMakeArgs([]interface{}{pyTupleOf(v_key, pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())), pyGetAttr(v_key_token, "line"))}, pyKwDict()))
				if pyTruthy((pyIn(v_key, pySetOf("author", "footer")))) {
					for pyTruthy(func() interface{} {
						tmp5 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
						if !pyTruthy(tmp5) {
							return tmp5
						}
						tmp6 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("url", "icon")))
						if !pyTruthy(tmp6) {
							return tmp6
						}
						tmp7 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "line"), pyGetAttr(v_key_token, "line")))
						return tmp7
					}()) {
						v_mod = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
						if pyTruthy(func() interface{} {
							tmp8 := (pyEq(v_key, "footer"))
							if !pyTruthy(tmp8) {
								return tmp8
							}
							tmp9 := (pyEq(v_mod, "url"))
							return tmp9
						}()) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"footer に url は書けません。", v_key_token}, pyKwDict())))
						}
						_ = pyCall(pyGetAttr(pyGetAttr(v_embed, "items"), "append"), pyMakeArgs([]interface{}{pyTupleOf((pyStr(v_key) + "_" + pyStr(v_mod)), pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())), pyGetAttr(v_key_token, "line"))}, pyKwDict()))
					}
				}
			} else {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"embed の中には title、description、color、url、footer、thumbnail、image、author、timestamp、field だけ書けます。"}, pyKwDict())))
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_embed
}

func fn_parser_Parser__parse_button(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_button interface{}
	_ = v_button
	var v_button_start interface{}
	_ = v_button_start
	var v_key interface{}
	_ = v_key
	var v_name interface{}
	_ = v_name
	v_button_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"ボタンID"}, pyKwDict()))
	v_button = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ButtonDecl"), pyMakeArgs([]interface{}{}, pyKwDict("id", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "label", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())), "line", pyGetAttr(v_button_start, "line"))))
	for pyTruthy(func() interface{} {
		tmp1 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("style", "url", "emoji", "disabled", "persistent")))
		return tmp2
	}()) {
		v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
		if pyTruthy((pyEq(v_key, "style"))) {
			tmp3 := pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"style"}, pyKwDict())), "value")}, pyKwDict()))
			pySetAttr(v_button, "style", tmp3)
		} else {
			if pyTruthy((pyEq(v_key, "url"))) {
				tmp4 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
				pySetAttr(v_button, "url", tmp4)
			} else {
				if pyTruthy((pyEq(v_key, "emoji"))) {
					tmp5 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
					pySetAttr(v_button, "emoji", tmp5)
				} else {
					if pyTruthy((pyEq(v_key, "disabled"))) {
						tmp6 := true
						pySetAttr(v_button, "disabled", tmp6)
					} else {
						if pyTruthy((pyEq(v_key, "persistent"))) {
							tmp7 := true
							pySetAttr(v_button, "persistent", tmp7)
						}
					}
				}
			}
		}
	}
	return v_button
}

func fn_parser_Parser_parse_buttons(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_buttons interface{}
	_ = v_buttons
	var v_start interface{}
	_ = v_start
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "buttons"}, pyKwDict()))
	v_buttons = pyListOf()
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"buttons が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"button"}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"buttons の中には button だけ書けます。"}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_buttons, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_button"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_buttons
}

func fn_parser_Parser__parse_select_option(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_default interface{}
	_ = v_default
	var v_description interface{}
	_ = v_description
	var v_emoji interface{}
	_ = v_emoji
	var v_key interface{}
	_ = v_key
	var v_label interface{}
	_ = v_label
	var v_option_start interface{}
	_ = v_option_start
	var v_value interface{}
	_ = v_value
	v_option_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_label = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_description = nil
	v_emoji = nil
	v_default = false
	if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "STRING"))) {
		v_description = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	for pyTruthy(func() interface{} {
		tmp1 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("emoji", "default")))
		return tmp2
	}()) {
		v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
		if pyTruthy((pyEq(v_key, "emoji"))) {
			v_emoji = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		} else {
			v_default = true
		}
	}
	return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "SelectOptionDecl"), pyMakeArgs([]interface{}{}, pyKwDict("value", v_value, "label", v_label, "line", pyGetAttr(v_option_start, "line"), "description", v_description, "emoji", v_emoji, "default", v_default)))
}

func fn_parser_Parser_parse_select(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_key interface{}
	_ = v_key
	var v_kind interface{}
	_ = v_kind
	var v_name interface{}
	_ = v_name
	var v_select interface{}
	_ = v_select
	var v_start interface{}
	_ = v_start
	var v_token interface{}
	_ = v_token
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_kind = "string"
	if pyTruthy(func() interface{} {
		tmp1 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("user", "role", "channel", "mentionable")))
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "IDENT"))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := (!pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "value"), g_parser_RESERVED))
		if !pyTruthy(tmp4) {
			return tmp4
		}
		tmp5 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(2)}, pyKwDict())), "kind"), "STRING"))
		return tmp5
	}()) {
		v_kind = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
	}
	v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"選択メニューID"}, pyKwDict()))
	v_select = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "SelectDecl"), pyMakeArgs([]interface{}{}, pyKwDict("id", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "placeholder", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())), "line", pyGetAttr(v_start, "line"), "kind", v_kind)))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "select"}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"select が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"option"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(pyGetAttr(v_select, "options"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_select_option"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"channel_types"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				tmp6 := pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"チャンネルの種類"}, pyKwDict()))
				pySetAttr(v_select, "channel_types", tmp6)
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"default"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					tmp7 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
					pySetAttr(v_select, "default", tmp7)
				} else {
					if pyTruthy(func() interface{} {
						tmp8 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"min_values"}, pyKwDict()))
						if pyTruthy(tmp8) {
							return tmp8
						}
						tmp9 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"max_values"}, pyKwDict()))
						return tmp9
					}()) {
						v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
						v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
						if pyTruthy(func() interface{} {
							tmp10 := (!pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))
							if pyTruthy(tmp10) {
								return tmp10
							}
							tmp11 := pyUnaryOp("not", pyCall(pyGetAttr(pyCall(&pyType{name: "float"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "is_integer"), pyMakeArgs([]interface{}{}, pyKwDict())))
							return tmp11
						}()) {
							return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " の後ろには整数が必要です。")}, pyKwDict())))
						}
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
						_ = pyCall(pyBuiltinValue("setattr"), pyMakeArgs([]interface{}{v_select, v_key, pyCall(&pyType{name: "int"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))}, pyKwDict()))
					} else {
						if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"persistent"}, pyKwDict()))) {
							_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
							tmp12 := true
							pySetAttr(v_select, "persistent", tmp12)
						} else {
							if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"disabled"}, pyKwDict()))) {
								_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
								tmp13 := true
								pySetAttr(v_select, "disabled", tmp13)
							} else {
								return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"select の中には option、channel_types、default、min_values、max_values、persistent、disabled だけ書けます。"}, pyKwDict())))
							}
						}
					}
				}
			}
		}
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_select
}

func fn_parser_Parser_parse_pages(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_page interface{}
	_ = v_page
	var v_page_start interface{}
	_ = v_page_start
	var v_pages interface{}
	_ = v_pages
	var v_start interface{}
	_ = v_start
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "pages"}, pyKwDict()))
	v_pages = pyListOf()
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"pages が閉じていません。", v_start}, pyKwDict())))
		}
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"page"}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"pages の中には page だけ書けます。"}, pyKwDict())))
		}
		v_page_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_page = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "PageDecl"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_page_start, "line"))))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "page"}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"content"}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				tmp1 := pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
				pySetAttr(v_page, "content", tmp1)
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"embed"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(pyGetAttr(v_page, "embeds"), "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_embed"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
				} else {
					return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"page の中には content と embed だけ書けます。"}, pyKwDict())))
				}
			}
			_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_pages, "append"), pyMakeArgs([]interface{}{v_page}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_pages
}

func fn_parser_Parser_parse_block(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_body interface{}
	_ = v_body
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"{", "ブロック"}, pyKwDict()))
	v_body = pyListOf()
	_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
		if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ブロックが閉じていません。"}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_body, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_statement"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return v_body
}

func fn_parser_Parser_parse_statement(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_body interface{}
	_ = v_body
	var v_catch_body interface{}
	_ = v_catch_body
	var v_catch_name interface{}
	_ = v_catch_name
	var v_channel interface{}
	_ = v_channel
	var v_cls interface{}
	_ = v_cls
	var v_condition interface{}
	_ = v_condition
	var v_defaults interface{}
	_ = v_defaults
	var v_else_body interface{}
	_ = v_else_body
	var v_ephemeral interface{}
	_ = v_ephemeral
	var v_expr interface{}
	_ = v_expr
	var v_finally_body interface{}
	_ = v_finally_body
	var v_has_catch interface{}
	_ = v_has_catch
	var v_iterable interface{}
	_ = v_iterable
	var v_key interface{}
	_ = v_key
	var v_kind interface{}
	_ = v_kind
	var v_level interface{}
	_ = v_level
	var v_name interface{}
	_ = v_name
	var v_op interface{}
	_ = v_op
	var v_options interface{}
	_ = v_options
	var v_saved interface{}
	_ = v_saved
	var v_suggestion interface{}
	_ = v_suggestion
	var v_target interface{}
	_ = v_target
	var v_then_body interface{}
	_ = v_then_body
	var v_thinking interface{}
	_ = v_thinking
	var v_token interface{}
	_ = v_token
	var v_value interface{}
	_ = v_value
	var v_value_name interface{}
	_ = v_value_name
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy(func() interface{} {
		tmp1 := (pyEq(pyGetAttr(v_token, "kind"), "IDENT"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (!pyIn(pyGetAttr(v_token, "value"), g_parser_OPERATOR_WORDS))
		if !pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "SYMBOL"))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "value"), pySetOf("=", "+=", "-=")))
		return tmp4
	}()) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_op = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Assign"), pyMakeArgs([]interface{}{}, pyKwDict("target", pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Var"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "line", pyGetAttr(v_token, "line")))), "value", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())), "line", pyGetAttr(v_token, "line"), "op", v_op)))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"let"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"変数名"}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"=", "let 文"}, pyKwDict()))
		v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Let"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "value", v_value, "line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"if"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_condition = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_then_body = pyCall(pyGetAttr(v_self, "parse_block"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_else_body = pyListOf()
		v_saved = pyGetAttr(v_self, "pos")
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"else"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_else_body = pyCall(pyGetAttr(v_self, "parse_block"), pyMakeArgs([]interface{}{}, pyKwDict()))
		} else {
			tmp5 := v_saved
			pySetAttr(v_self, "pos", tmp5)
		}
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "If"), pyMakeArgs([]interface{}{}, pyKwDict("condition", v_condition, "then_body", v_then_body, "else_body", v_else_body, "line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(func() interface{} {
		tmp6 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"reply"}, pyKwDict()))
		if pyTruthy(tmp6) {
			return tmp6
		}
		tmp7 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"followup"}, pyKwDict()))
		return tmp7
	}()) {
		v_kind = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
		v_ephemeral = false
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"ephemeral"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_ephemeral = true
		}
		v_cls = func() interface{} {
			if pyTruthy((pyEq(v_kind, "reply"))) {
				return pyGetAttr(&pyModule{name: "ast_nodes"}, "Reply")
			}
			return pyGetAttr(&pyModule{name: "ast_nodes"}, "Followup")
		}()
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"{"}, pyKwDict()))) {
			return pyCall(v_cls, pyMakeArgs([]interface{}{}, pyKwDict("value", nil, "ephemeral", v_ephemeral, "line", pyGetAttr(v_token, "line"), "payload", pyCall(pyGetAttr(v_self, "parse_payload"), pyMakeArgs([]interface{}{}, pyKwDict())))))
		}
		v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(v_cls, pyMakeArgs([]interface{}{}, pyKwDict("value", v_value, "ephemeral", v_ephemeral, "line", pyGetAttr(v_token, "line"), "options", pyCall(pyGetAttr(v_self, "_parse_trailing_options"), pyMakeArgs([]interface{}{}, pyKwDict())))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"defer"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_ephemeral = false
		v_thinking = false
		for pyTruthy(func() interface{} {
			tmp8 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
			if !pyTruthy(tmp8) {
				return tmp8
			}
			tmp9 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("ephemeral", "thinking")))
			return tmp9
		}()) {
			v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
			if pyTruthy((pyEq(v_key, "ephemeral"))) {
				v_ephemeral = true
			} else {
				v_thinking = true
			}
		}
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Defer"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_token, "line"), "ephemeral", v_ephemeral, "thinking", v_thinking)))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"send"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_channel = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"{"}, pyKwDict()))) {
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Send"), pyMakeArgs([]interface{}{}, pyKwDict("channel", v_channel, "value", nil, "line", pyGetAttr(v_token, "line"), "payload", pyCall(pyGetAttr(v_self, "parse_payload"), pyMakeArgs([]interface{}{}, pyKwDict())))))
		}
		v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Send"), pyMakeArgs([]interface{}{}, pyKwDict("channel", v_channel, "value", v_value, "line", pyGetAttr(v_token, "line"), "options", pyCall(pyGetAttr(v_self, "_parse_trailing_options"), pyMakeArgs([]interface{}{}, pyKwDict())))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"update"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"{"}, pyKwDict()))) {
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Update"), pyMakeArgs([]interface{}{}, pyKwDict("value", nil, "line", pyGetAttr(v_token, "line"), "payload", pyCall(pyGetAttr(v_self, "parse_payload"), pyMakeArgs([]interface{}{}, pyKwDict())))))
		}
		v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Update"), pyMakeArgs([]interface{}{}, pyKwDict("value", v_value, "line", pyGetAttr(v_token, "line"), "options", pyCall(pyGetAttr(v_self, "_parse_trailing_options"), pyMakeArgs([]interface{}{}, pyKwDict())))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"edit_message"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_target = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"{"}, pyKwDict()))) {
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "EditMessage"), pyMakeArgs([]interface{}{}, pyKwDict("target", v_target, "value", nil, "line", pyGetAttr(v_token, "line"), "payload", pyCall(pyGetAttr(v_self, "parse_payload"), pyMakeArgs([]interface{}{}, pyKwDict())))))
		}
		v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "EditMessage"), pyMakeArgs([]interface{}{}, pyKwDict("target", v_target, "value", v_value, "line", pyGetAttr(v_token, "line"), "options", pyCall(pyGetAttr(v_self, "_parse_trailing_options"), pyMakeArgs([]interface{}{}, pyKwDict())))))
	}
	if pyTruthy(func() interface{} {
		tmp10 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"typing"}, pyKwDict()))
		if !pyTruthy(tmp10) {
			return tmp10
		}
		tmp11 := pyUnaryOp("not", func() interface{} {
			tmp12 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "SYMBOL"))
			if !pyTruthy(tmp12) {
				return tmp12
			}
			tmp13 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "value"), pySetOf("=", "+=", "-=", "(", ".")))
			return tmp13
		}())
		return tmp11
	}()) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp14 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), pySetOf("NEWLINE", "EOF")))
			if pyTruthy(tmp14) {
				return tmp14
			}
			tmp15 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict()))
			if pyTruthy(tmp15) {
				return tmp15
			}
			tmp16 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{";"}, pyKwDict()))
			return tmp16
		}()) {
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Typing"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_token, "line"))))
		}
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Typing"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_token, "line"), "channel", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"purge_messages"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_channel = pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_options = pyDictOf()
		for pyTruthy(func() interface{} {
			tmp17 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
			if !pyTruthy(tmp17) {
				return tmp17
			}
			tmp18 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("limit", "from", "contains", "reason", "before", "after")))
			return tmp18
		}()) {
			v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
			if pyTruthy((pyIn(v_key, v_options))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " が重なっています。"), v_token}, pyKwDict())))
			}
			if pyTruthy((pyIn(v_key, pySetOf("contains", "reason")))) {
				tmp19 := pyCall(pyGetAttr(v_self, "parse_additive"), pyMakeArgs([]interface{}{}, pyKwDict()))
				pySetIndex(v_options, v_key, tmp19)
			} else {
				tmp20 := pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))
				pySetIndex(v_options, v_key, tmp20)
			}
		}
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "PurgeMessages"), pyMakeArgs([]interface{}{}, pyKwDict("channel", v_channel, "line", pyGetAttr(v_token, "line"), "options", v_options)))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"show_modal"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"モーダルID"}, pyKwDict()))
		v_defaults = nil
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"with"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_defaults = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		}
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ShowModal"), pyMakeArgs([]interface{}{}, pyKwDict("modal_id", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "line", pyGetAttr(v_token, "line"), "defaults", v_defaults)))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"disable"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", func() interface{} {
			tmp21 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"buttons"}, pyKwDict()))
			if pyTruthy(tmp21) {
				return tmp21
			}
			tmp22 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"components"}, pyKwDict()))
			return tmp22
		}())) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"disable の後ろには buttons が必要です。"}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "DisableComponents"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"reset"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_target = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_target, pyGetAttr(&pyModule{name: "ast_nodes"}, "Property")}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"reset の後ろには store の項目（例: reset member_store.points）が必要です。", v_token}, pyKwDict())))
		}
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Reset"), pyMakeArgs([]interface{}{}, pyKwDict("target", v_target, "line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(func() interface{} {
		tmp23 := (pyEq(pyGetAttr(v_token, "kind"), "IDENT"))
		if !pyTruthy(tmp23) {
			return tmp23
		}
		tmp24 := func() interface{} {
			tmp25 := (!pyIn(pyGetAttr(v_token, "value"), g_parser_RESERVED))
			if pyTruthy(tmp25) {
				return tmp25
			}
			tmp26 := (pyIn(pyGetAttr(v_token, "value"), pySetOf("guild_store", "member_store", "global_store")))
			return tmp26
		}()
		return tmp24
	}()) {
		v_saved = pyGetAttr(v_self, "pos")
		v_target = pyCall(pyGetAttr(v_self, "parse_postfix"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp27 := pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_target, pyTupleOf(pyGetAttr(&pyModule{name: "ast_nodes"}, "Var"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Property"), pyGetAttr(&pyModule{name: "ast_nodes"}, "Index"))}, pyKwDict()))
			if !pyTruthy(tmp27) {
				return tmp27
			}
			tmp28 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "SYMBOL"))
			if !pyTruthy(tmp28) {
				return tmp28
			}
			tmp29 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("=", "+=", "-=")))
			return tmp29
		}()) {
			v_op = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Assign"), pyMakeArgs([]interface{}{}, pyKwDict("target", v_target, "value", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())), "line", pyGetAttr(v_token, "line"), "op", v_op)))
		}
		tmp30 := v_saved
		pySetAttr(v_self, "pos", tmp30)
	}
	if pyTruthy(func() interface{} {
		tmp31 := (pyEq(pyGetAttr(v_token, "kind"), "IDENT"))
		if !pyTruthy(tmp31) {
			return tmp31
		}
		tmp32 := (pyIn(pyGetAttr(v_token, "value"), pySetOf("kick", "ban", "unban", "timeout", "remove_timeout", "add_role", "remove_role", "delete_role", "delete_channel", "rename_channel", "set_topic", "pin", "unpin", "delete_message", "end_poll", "add_reaction", "remove_reaction", "clear_reactions", "send_dm", "join_voice", "leave_voice", "play", "speak", "pause_playback", "resume_playback", "stop_playback", "set_nickname", "clear_nickname", "edit_role", "rename_role", "set_role_color", "set_role_position", "edit_channel", "set_slowmode", "set_nsfw", "set_channel_category", "set_channel_position", "set_channel_overwrite", "clear_channel_overwrite", "delete_invite", "delete_webhook", "edit_webhook", "send_webhook", "set_presence", "join_thread", "leave_thread", "add_thread_member", "remove_thread_member", "archive_thread", "unarchive_thread", "lock_thread", "unlock_thread", "edit_thread", "delete_thread", "add_thread_tags", "remove_thread_tags", "set_thread_tags", "crosspost", "publish_message", "edit_stage", "end_stage", "invite_speaker", "move_to_audience", "edit_scheduled_event", "delete_scheduled_event", "start_scheduled_event", "end_scheduled_event", "cancel_scheduled_event", "edit_automod_rule", "delete_automod_rule", "edit_guild", "edit_emoji", "delete_emoji", "edit_forum_tag", "delete_forum_tag", "edit_sticker", "delete_sticker", "edit_soundboard_sound", "delete_soundboard_sound", "play_soundboard_sound", "send_soundboard_sound", "mute_member", "unmute_member", "deafen_member", "undeafen_member", "move_member", "disconnect_member", "remove_user_reaction", "clear_reaction", "edit_channel_overwrite", "sync_channel_permissions", "lock_channel", "unlock_channel", "send_sticker", "start_recording", "stop_recording", "leave_guild")))
		return tmp32
	}()) {
		return pyCall(pyGetAttr(v_self, "parse_action_statement"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"return"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp33 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), pySetOf("NEWLINE", "EOF")))
			if pyTruthy(tmp33) {
				return tmp33
			}
			tmp34 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict()))
			if pyTruthy(tmp34) {
				return tmp34
			}
			tmp35 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{";"}, pyKwDict()))
			return tmp35
		}()) {
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Return"), pyMakeArgs([]interface{}{}, pyKwDict("value", nil, "line", pyGetAttr(v_token, "line"))))
		}
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Return"), pyMakeArgs([]interface{}{}, pyKwDict("value", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())), "line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"break"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Break"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"continue"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Continue"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"for"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"繰り返しの変数名"}, pyKwDict()))
		v_value_name = nil
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_value_name = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"繰り返しの変数名"}, pyKwDict())), "value")}, pyKwDict()))
		}
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"in"}, pyKwDict())))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"for の変数の後ろには in が必要です。"}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_iterable = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_body = pyCall(pyGetAttr(v_self, "parse_block"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "For"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "iterable", v_iterable, "body", v_body, "line", pyGetAttr(v_token, "line"), "value_name", v_value_name)))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"while"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_condition = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_body = pyCall(pyGetAttr(v_self, "parse_block"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "While"), pyMakeArgs([]interface{}{}, pyKwDict("condition", v_condition, "body", v_body, "line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"try"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_body = pyCall(pyGetAttr(v_self, "parse_block"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_catch_name = nil
		v_catch_body = pyListOf()
		v_finally_body = pyListOf()
		v_has_catch = false
		v_saved = pyGetAttr(v_self, "pos")
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"catch"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_has_catch = true
			if pyTruthy((pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))) {
				v_catch_name = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"catch の変数名"}, pyKwDict())), "value")}, pyKwDict()))
			}
			v_catch_body = pyCall(pyGetAttr(v_self, "parse_block"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_saved = pyGetAttr(v_self, "pos")
			_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		}
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"finally"}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_finally_body = pyCall(pyGetAttr(v_self, "parse_block"), pyMakeArgs([]interface{}{}, pyKwDict()))
		} else {
			tmp36 := v_saved
			pySetAttr(v_self, "pos", tmp36)
		}
		if pyTruthy(func() interface{} {
			tmp37 := pyUnaryOp("not", v_has_catch)
			if !pyTruthy(tmp37) {
				return tmp37
			}
			tmp38 := pyUnaryOp("not", v_finally_body)
			return tmp38
		}()) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"try の後ろには catch か finally が必要です。", v_token}, pyKwDict())))
		}
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Try"), pyMakeArgs([]interface{}{}, pyKwDict("body", v_body, "line", pyGetAttr(v_token, "line"), "catch_name", v_catch_name, "catch_body", v_catch_body, "finally_body", v_finally_body, "has_catch", v_has_catch)))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"throw"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Throw"), pyMakeArgs([]interface{}{}, pyKwDict("value", pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())), "line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"remind"}, pyKwDict()))) {
		return pyCall(pyGetAttr(v_self, "_parse_remind"), pyMakeArgs([]interface{}{v_token}, pyKwDict()))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"log"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_level = "info"
		if pyTruthy(func() interface{} {
			tmp39 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
			if !pyTruthy(tmp39) {
				return tmp39
			}
			tmp40 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), pySetOf("debug", "info", "warn", "warning", "error")))
			if !pyTruthy(tmp40) {
				return tmp40
			}
			tmp41 := (!pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), pySetOf("NEWLINE", "EOF")))
			if !pyTruthy(tmp41) {
				return tmp41
			}
			tmp42 := pyUnaryOp("not", func() interface{} {
				tmp43 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "kind"), "SYMBOL"))
				if !pyTruthy(tmp43) {
					return tmp43
				}
				tmp44 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "_peek_at"), pyMakeArgs([]interface{}{int64(1)}, pyKwDict())), "value"), pySetOf("}", ";", "=", "+=", "-=", "(", ".", "[", "+", "-", "*", "/", "%", "==", "!=", "<", "<=", ">", ">=")))
				return tmp44
			}())
			return tmp42
		}()) {
			v_level = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
			if pyTruthy((pyEq(v_level, "warning"))) {
				v_level = "warn"
			}
		}
		v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Log"), pyMakeArgs([]interface{}{}, pyKwDict("value", v_value, "line", pyGetAttr(v_token, "line"), "level", v_level)))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"stop"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Stop"), pyMakeArgs([]interface{}{}, pyKwDict("line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(func() interface{} {
		tmp45 := (pyEq(pyGetAttr(v_token, "kind"), "IDENT"))
		if !pyTruthy(tmp45) {
			return tmp45
		}
		tmp46 := (!pyIn(pyGetAttr(v_token, "value"), g_parser_RESERVED))
		return tmp46
	}()) {
		v_expr = pyCall(pyGetAttr(v_self, "parse_postfix"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(&pyModule{name: "ast_nodes"}, "Call")}, pyKwDict()))) {
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ExprStmt"), pyMakeArgs([]interface{}{}, pyKwDict("value", v_expr, "line", pyGetAttr(v_token, "line"))))
		}
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", "文として書けるのは呼び出しだけです（例: do_thing()）。", fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), g_parser_STATEMENT_NAMES}, pyKwDict()))), v_token}, pyKwDict())))
	}
	v_suggestion = ""
	if pyTruthy((pyEq(pyGetAttr(v_token, "kind"), "IDENT"))) {
		v_suggestion = fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), g_parser_STATEMENT_NAMES}, pyKwDict()))
	}
	return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", "文の先頭では let、if、reply、followup、defer、send、update、edit_message、typing、purge_messages、show_modal、disable、log、stop、reset、return、for、while、try、throw、remind、管理操作、音声操作、呼び出し、または代入が必要です。", v_suggestion), v_token}, pyKwDict())))
}

func fn_parser_Parser__parse_remind(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_start := pyPos(args, 1, "start", pyMissing)
	_ = v_start
	var v_amount interface{}
	_ = v_amount
	var v_args interface{}
	_ = v_args
	var v_delay interface{}
	_ = v_delay
	var v_factors interface{}
	_ = v_factors
	var v_name interface{}
	_ = v_name
	var v_unit interface{}
	_ = v_unit
	_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_name = pyCall(pyGetAttr(v_self, "expect_new_name"), pyMakeArgs([]interface{}{"reminder 名"}, pyKwDict()))
	v_args = pyListOf()
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"("}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{")"}, pyKwDict())))) {
			for pyTruthy(true) {
				_ = pyCall(pyGetAttr(v_args, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
					continue
				}
				break
			}
		}
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{")", "remind の引数"}, pyKwDict()))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"at"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Remind"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "args", v_args, "line", pyGetAttr(v_start, "line"), "at_text", pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict())))))
	}
	if pyTruthy(func() interface{} {
		tmp1 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"in"}, pyKwDict()))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"after"}, pyKwDict()))
		return tmp2
	}()) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_amount = pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_unit = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"remind の単位"}, pyKwDict()))
		v_factors = pyDictOf("seconds", int64(1), "second", int64(1), "minutes", int64(60), "minute", int64(60), "hours", int64(3600), "hour", int64(3600), "days", int64(86400), "day", int64(86400))
		if pyTruthy((!pyIn(pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_unit, "value")}, pyKwDict())), v_factors))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{pyBinOp("+", "remind の単位は seconds、minutes、hours、days のどれかです。", fn_errors_suggestion_suffix(pyMakeArgs([]interface{}{pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_unit, "value")}, pyKwDict())), v_factors}, pyKwDict()))), v_unit}, pyKwDict())))
		}
		v_delay = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Binary"), pyMakeArgs([]interface{}{}, pyKwDict("op", "*", "left", v_amount, "right", pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", pyIndex(v_factors, pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_unit, "value")}, pyKwDict()))), "line", pyGetAttr(v_unit, "line")))), "line", pyGetAttr(v_start, "line"))))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Remind"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "args", v_args, "line", pyGetAttr(v_start, "line"), "delay_seconds", v_delay)))
	}
	return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"remind の後ろには in 数値 単位 か at 日時が必要です（例: remind water in 10 minutes）。", v_start}, pyKwDict())))
}

func fn_parser_Parser_parse_action_statement(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_activity interface{}
	_ = v_activity
	var v_aliases interface{}
	_ = v_aliases
	var v_args interface{}
	_ = v_args
	var v_arity interface{}
	_ = v_arity
	var v_dot interface{}
	_ = v_dot
	var v_index interface{}
	_ = v_index
	var v_key interface{}
	_ = v_key
	var v_key_token interface{}
	_ = v_key_token
	var v_kind interface{}
	_ = v_kind
	var v_modifiers interface{}
	_ = v_modifiers
	var v_option_key interface{}
	_ = v_option_key
	var v_options interface{}
	_ = v_options
	var v_payload interface{}
	_ = v_payload
	var v_prop interface{}
	_ = v_prop
	var v_start interface{}
	_ = v_start
	var v_status interface{}
	_ = v_status
	var v_target interface{}
	_ = v_target
	var v_target_kind interface{}
	_ = v_target_kind
	var v_token interface{}
	_ = v_token
	var v_unary_first interface{}
	_ = v_unary_first
	v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_kind = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_start, "value")}, pyKwDict()))
	v_args = pyListOf()
	v_options = pyDictOf()
	v_payload = nil
	if pyTruthy((pyEq(v_kind, "set_presence"))) {
		v_status = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"プレゼンスの状態"}, pyKwDict())), "value")}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_args, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", v_status, "line", pyGetAttr(v_start, "line"))))}, pyKwDict()))
		v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp1 := (pyEq(pyGetAttr(v_token, "kind"), "IDENT"))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (pyIn(pyGetAttr(v_token, "value"), pySetOf("playing", "streaming", "listening", "watching", "competing", "custom", "none")))
			return tmp2
		}()) {
			v_activity = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict())), "value")}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_args, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", v_activity, "line", pyGetAttr(v_start, "line"))))}, pyKwDict()))
			if pyTruthy((!pyEq(v_activity, "none"))) {
				_ = pyCall(pyGetAttr(v_args, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_additive"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"url"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					tmp3 := pyCall(pyGetAttr(v_self, "parse_additive"), pyMakeArgs([]interface{}{}, pyKwDict()))
					pySetIndex(v_options, "url", tmp3)
				}
			}
		}
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ActionStmt"), pyMakeArgs([]interface{}{}, pyKwDict("kind", v_kind, "args", v_args, "line", pyGetAttr(v_start, "line"), "options", v_options)))
	}
	v_arity = pyIndex(pyDictOf("kick", int64(1), "ban", int64(1), "unban", int64(1), "timeout", int64(1), "remove_timeout", int64(1), "add_role", int64(2), "remove_role", int64(2), "delete_role", int64(1), "delete_channel", int64(1), "rename_channel", int64(2), "set_topic", int64(2), "pin", int64(1), "unpin", int64(1), "delete_message", int64(1), "end_poll", int64(1), "add_reaction", int64(2), "remove_reaction", int64(2), "clear_reactions", int64(1), "send_dm", int64(1), "join_voice", int64(1), "leave_voice", int64(0), "play", int64(1), "speak", int64(1), "pause_playback", int64(0), "resume_playback", int64(0), "stop_playback", int64(0), "set_nickname", int64(2), "clear_nickname", int64(1), "edit_role", int64(1), "rename_role", int64(2), "set_role_color", int64(2), "set_role_position", int64(2), "edit_channel", int64(1), "set_slowmode", int64(2), "set_nsfw", int64(2), "set_channel_category", int64(2), "set_channel_position", int64(2), "set_channel_overwrite", int64(2), "clear_channel_overwrite", int64(2), "delete_invite", int64(1), "delete_webhook", int64(1), "edit_webhook", int64(1), "send_webhook", int64(1), "join_thread", int64(1), "leave_thread", int64(1), "add_thread_member", int64(2), "remove_thread_member", int64(2), "archive_thread", int64(1), "unarchive_thread", int64(1), "lock_thread", int64(1), "unlock_thread", int64(1), "edit_thread", int64(1), "delete_thread", int64(1), "add_thread_tags", int64(2), "remove_thread_tags", int64(2), "set_thread_tags", int64(2), "crosspost", int64(1), "publish_message", int64(1), "edit_stage", int64(1), "end_stage", int64(1), "invite_speaker", int64(1), "move_to_audience", int64(1), "edit_scheduled_event", int64(1), "delete_scheduled_event", int64(1), "start_scheduled_event", int64(1), "end_scheduled_event", int64(1), "cancel_scheduled_event", int64(1), "edit_automod_rule", int64(1), "delete_automod_rule", int64(1), "edit_guild", int64(1), "edit_emoji", int64(1), "delete_emoji", int64(1), "edit_forum_tag", int64(1), "delete_forum_tag", int64(1), "edit_sticker", int64(1), "delete_sticker", int64(1), "edit_soundboard_sound", int64(1), "delete_soundboard_sound", int64(1), "play_soundboard_sound", int64(2), "send_soundboard_sound", int64(2), "mute_member", int64(1), "unmute_member", int64(1), "deafen_member", int64(1), "undeafen_member", int64(1), "move_member", int64(2), "disconnect_member", int64(1), "remove_user_reaction", int64(3), "clear_reaction", int64(2), "edit_channel_overwrite", int64(2), "sync_channel_permissions", int64(1), "lock_channel", int64(1), "unlock_channel", int64(1), "send_sticker", int64(2), "start_recording", int64(0), "stop_recording", int64(0), "leave_guild", int64(1)), v_kind)
	v_unary_first = (pyIn(v_kind, pySetOf("edit_role", "edit_channel", "edit_webhook", "set_channel_overwrite", "clear_channel_overwrite", "edit_thread", "edit_stage", "edit_scheduled_event", "edit_automod_rule", "edit_guild", "edit_emoji", "edit_sticker", "edit_soundboard_sound", "edit_forum_tag", "add_thread_member", "remove_thread_member", "add_thread_tags", "remove_thread_tags", "set_thread_tags", "play_soundboard_sound", "send_soundboard_sound", "edit_channel_overwrite", "send_sticker", "move_member")))
	for _, tmp4 := range pyIter(pyCall(pyBuiltinValue("range"), pyMakeArgs([]interface{}{v_arity}, pyKwDict()))) {
		v_index = tmp4
		if pyTruthy(func() interface{} {
			tmp5 := (pyIn(v_kind, pySetOf("add_thread_tags", "remove_thread_tags", "set_thread_tags")))
			if !pyTruthy(tmp5) {
				return tmp5
			}
			tmp6 := (pyEq(v_index, int64(0)))
			return tmp6
		}()) {
			v_target = pyCall(pyGetAttr(v_self, "parse_primary"), pyMakeArgs([]interface{}{}, pyKwDict()))
			for pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"."}, pyKwDict()))) {
				v_dot = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				v_prop = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"プロパティ名"}, pyKwDict()))
				v_target = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Property"), pyMakeArgs([]interface{}{}, pyKwDict("target", v_target, "name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_prop, "value")}, pyKwDict())), "line", pyGetAttr(v_dot, "line"))))
			}
			_ = pyCall(pyGetAttr(v_args, "append"), pyMakeArgs([]interface{}{v_target}, pyKwDict()))
		} else {
			if pyTruthy(func() interface{} {
				tmp7 := v_unary_first
				if !pyTruthy(tmp7) {
					return tmp7
				}
				tmp8 := (pyCompare(v_index, int64(2)) < 0)
				return tmp8
			}()) {
				_ = pyCall(pyGetAttr(v_args, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
			} else {
				_ = pyCall(pyGetAttr(v_args, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
			}
		}
	}
	if pyTruthy(func() interface{} {
		tmp9 := (pyIn(v_kind, pySetOf("send_dm", "send_webhook")))
		if !pyTruthy(tmp9) {
			return tmp9
		}
		tmp10 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"{"}, pyKwDict()))
		return tmp10
	}()) {
		v_payload = pyCall(pyGetAttr(v_self, "parse_payload"), pyMakeArgs([]interface{}{}, pyKwDict()))
	} else {
		if pyTruthy((pyIn(v_kind, pySetOf("send_dm", "send_webhook")))) {
			_ = pyCall(pyGetAttr(v_args, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_options, "update"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_trailing_options"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
		}
	}
	v_modifiers = pySetOf("reason", "delete_days", "minutes", "hours", "days", "volume", "rate", "speaker", "loop", "delay", "name", "color", "position", "hoist", "mentionable", "permissions", "category", "topic", "slowmode", "nsfw", "allow", "deny", "username", "avatar_url", "archived", "locked", "invitable", "pinned", "auto_archive_minutes", "tags", "description", "location", "channel", "start_at", "end_at", "entity_type", "privacy", "enabled", "keywords", "regex_patterns", "presets", "allow_list", "mention_limit", "mention_raid_protection", "actions", "alert_channel", "timeout_minutes", "custom_message", "exempt_roles", "exempt_channels", "event_type", "trigger_type", "icon", "banner", "afk_channel", "afk_timeout", "system_channel", "rules_channel", "public_updates_channel", "preferred_locale", "verification_level", "default_notifications", "explicit_content_filter", "premium_progress_bar", "clear_icon", "clear_banner", "image", "clear_image", "splash", "discovery_splash", "clear_splash", "clear_discovery_splash", "system_channel_flags", "default_sort_order", "default_layout", "require_tag", "default_thread_slowmode", "default_reaction_emoji", "moderated", "roles", "emoji", "volume", "listen", "consent_notice", "notice_channel", "max_seconds", "language", "transcribe", "keep_recording", "neutral", "silent")
	for pyTruthy(func() interface{} {
		tmp11 := (pyEq(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "IDENT"))
		if !pyTruthy(tmp11) {
			return tmp11
		}
		tmp12 := (pyIn(pyGetAttr(pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "value"), v_modifiers))
		return tmp12
	}()) {
		v_key_token = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_key_token, "value")}, pyKwDict()))
		if pyTruthy((pyIn(v_key, v_options))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_key) + " が重なっています。"), v_start}, pyKwDict())))
		}
		if pyTruthy((pyEq(v_key, "silent"))) {
			tmp13 := true
			pySetIndex(v_options, v_key, tmp13)
		} else {
			if pyTruthy((pyIn(v_key, pySetOf("loop", "clear_icon", "clear_banner", "clear_image", "clear_splash", "clear_discovery_splash", "listen", "transcribe", "keep_recording")))) {
				tmp14 := pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", true, "line", pyGetAttr(v_key_token, "line"))))
				pySetIndex(v_options, v_key, tmp14)
			} else {
				if pyTruthy((pyIn(v_key, pySetOf("permissions", "allow", "deny", "neutral")))) {
					tmp15 := pyCall(pyGetAttr(v_self, "_parse_permission_list"), pyMakeArgs([]interface{}{v_key_token}, pyKwDict()))
					pySetIndex(v_options, v_key, tmp15)
				} else {
					if pyTruthy((pyIn(v_key, pySetOf("category", "position", "slowmode", "hoist", "mentionable", "nsfw", "archived", "locked", "invitable", "pinned", "auto_archive_minutes", "tags", "channel", "enabled", "keywords", "regex_patterns", "presets", "allow_list", "mention_limit", "mention_raid_protection", "actions", "alert_channel", "timeout_minutes", "exempt_roles", "exempt_channels", "afk_channel", "afk_timeout", "system_channel", "rules_channel", "public_updates_channel", "premium_progress_bar", "roles", "volume", "notice_channel", "max_seconds", "system_channel_flags", "require_tag", "default_thread_slowmode", "moderated")))) {
						tmp16 := pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))
						pySetIndex(v_options, v_key, tmp16)
					} else {
						tmp17 := pyCall(pyGetAttr(v_self, "parse_additive"), pyMakeArgs([]interface{}{}, pyKwDict()))
						pySetIndex(v_options, v_key, tmp17)
					}
				}
			}
		}
	}
	v_aliases = pyDictOf("clear_nickname", pyTupleOf("set_nickname", nil), "rename_role", pyTupleOf("edit_role", "name"), "set_role_color", pyTupleOf("edit_role", "color"), "set_role_position", pyTupleOf("edit_role", "position"), "set_slowmode", pyTupleOf("edit_channel", "slowmode"), "set_nsfw", pyTupleOf("edit_channel", "nsfw"), "set_channel_category", pyTupleOf("edit_channel", "category"), "set_channel_position", pyTupleOf("edit_channel", "position"), "publish_message", pyTupleOf("crosspost", nil), "send_soundboard_sound", pyTupleOf("play_soundboard_sound", nil))
	if pyTruthy((pyIn(v_kind, v_aliases))) {
		tmp18 := pyIndex(v_aliases, v_kind)
		tmp19 := pyUnpack(tmp18, 2)
		v_target_kind = tmp19[0]
		v_option_key = tmp19[1]
		if pyTruthy((pyIs(v_option_key, nil))) {
			if pyTruthy((pyEq(v_kind, "clear_nickname"))) {
				_ = pyCall(pyGetAttr(v_args, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", "", "line", pyGetAttr(v_start, "line"))))}, pyKwDict()))
			}
		} else {
			if pyTruthy((pyIn(v_option_key, v_options))) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(v_option_key) + " が重なっています。"), v_start}, pyKwDict())))
			}
			tmp20 := pyCall(pyGetAttr(v_args, "pop"), pyMakeArgs([]interface{}{}, pyKwDict()))
			pySetIndex(v_options, v_option_key, tmp20)
		}
		v_kind = v_target_kind
	}
	return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ActionStmt"), pyMakeArgs([]interface{}{}, pyKwDict("kind", v_kind, "args", v_args, "line", pyGetAttr(v_start, "line"), "options", v_options, "payload", v_payload)))
}

func fn_parser_Parser__parse_permission_list(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_start := pyPos(args, 1, "start", pyMissing)
	_ = v_start
	var v_names interface{}
	_ = v_names
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"["}, pyKwDict()))) {
		return pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	v_names = pyCall(pyGetAttr(v_self, "_parse_ident_list"), pyMakeArgs([]interface{}{"権限名"}, pyKwDict()))
	return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ListLiteral"), pyMakeArgs([]interface{}{}, pyKwDict("items", func() interface{} {
		out := &pyList{}
		var v_name interface{}
		_ = v_name
		for _, tmp1 := range pyIter(v_names) {
			v_name = tmp1
			out.items = append(out.items, pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", v_name, "line", pyGetAttr(v_start, "line")))))
		}
		return out
	}(), "line", pyGetAttr(v_start, "line"))))
}

func fn_parser_Parser_parse_expression(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	return pyCall(pyGetAttr(v_self, "parse_or"), pyMakeArgs([]interface{}{}, pyKwDict()))
}

func fn_parser_Parser_parse_or(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_left interface{}
	_ = v_left
	var v_op interface{}
	_ = v_op
	var v_right interface{}
	_ = v_right
	v_left = pyCall(pyGetAttr(v_self, "parse_and"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"or"}, pyKwDict()))) {
		v_op = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_right = pyCall(pyGetAttr(v_self, "parse_and"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_left = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Binary"), pyMakeArgs([]interface{}{}, pyKwDict("op", "or", "left", v_left, "right", v_right, "line", pyGetAttr(v_op, "line"))))
	}
	return v_left
}

func fn_parser_Parser_parse_and(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_left interface{}
	_ = v_left
	var v_op interface{}
	_ = v_op
	var v_right interface{}
	_ = v_right
	v_left = pyCall(pyGetAttr(v_self, "parse_comparison"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"and"}, pyKwDict()))) {
		v_op = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_right = pyCall(pyGetAttr(v_self, "parse_comparison"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_left = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Binary"), pyMakeArgs([]interface{}{}, pyKwDict("op", "and", "left", v_left, "right", v_right, "line", pyGetAttr(v_op, "line"))))
	}
	return v_left
}

func fn_parser_Parser_parse_comparison(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_left interface{}
	_ = v_left
	var v_op_token interface{}
	_ = v_op_token
	var v_right interface{}
	_ = v_right
	var v_token interface{}
	_ = v_token
	v_left = pyCall(pyGetAttr(v_self, "parse_additive"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(true) {
		v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(func() interface{} {
			tmp1 := (pyEq(pyGetAttr(v_token, "kind"), "SYMBOL"))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (pyIn(pyGetAttr(v_token, "value"), pySetOf("==", "!=", "<", "<=", ">", ">=")))
			return tmp2
		}()) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_right = pyCall(pyGetAttr(v_self, "parse_additive"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_left = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Binary"), pyMakeArgs([]interface{}{}, pyKwDict("op", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "left", v_left, "right", v_right, "line", pyGetAttr(v_token, "line"))))
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"exists"}, pyKwDict()))) {
				v_op_token = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				v_left = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Unary"), pyMakeArgs([]interface{}{}, pyKwDict("op", "exists", "operand", v_left, "line", pyGetAttr(v_op_token, "line"))))
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"contains"}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					v_right = pyCall(pyGetAttr(v_self, "parse_additive"), pyMakeArgs([]interface{}{}, pyKwDict()))
					v_left = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Binary"), pyMakeArgs([]interface{}{}, pyKwDict("op", "contains", "left", v_left, "right", v_right, "line", pyGetAttr(v_token, "line"))))
				} else {
					return v_left
				}
			}
		}
	}
	return nil
}

func fn_parser_Parser_parse_additive(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_left interface{}
	_ = v_left
	var v_op interface{}
	_ = v_op
	var v_right interface{}
	_ = v_right
	v_left = pyCall(pyGetAttr(v_self, "parse_multiplicative"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(func() interface{} {
		tmp1 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"+"}, pyKwDict()))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"-"}, pyKwDict()))
		return tmp2
	}()) {
		v_op = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_right = pyCall(pyGetAttr(v_self, "parse_multiplicative"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_left = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Binary"), pyMakeArgs([]interface{}{}, pyKwDict("op", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_op, "value")}, pyKwDict())), "left", v_left, "right", v_right, "line", pyGetAttr(v_op, "line"))))
	}
	return v_left
}

func fn_parser_Parser_parse_multiplicative(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_left interface{}
	_ = v_left
	var v_op interface{}
	_ = v_op
	var v_right interface{}
	_ = v_right
	v_left = pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(func() interface{} {
		tmp1 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"*"}, pyKwDict()))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"/"}, pyKwDict()))
		if pyTruthy(tmp2) {
			return tmp2
		}
		tmp3 := pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"%"}, pyKwDict()))
		return tmp3
	}()) {
		v_op = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_right = pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_left = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Binary"), pyMakeArgs([]interface{}{}, pyKwDict("op", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_op, "value")}, pyKwDict())), "left", v_left, "right", v_right, "line", pyGetAttr(v_op, "line"))))
	}
	return v_left
}

func fn_parser_Parser_parse_unary(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"not"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Unary"), pyMakeArgs([]interface{}{}, pyKwDict("op", "not", "operand", pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict())), "line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"-"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Unary"), pyMakeArgs([]interface{}{}, pyKwDict("op", "-", "operand", pyCall(pyGetAttr(v_self, "parse_unary"), pyMakeArgs([]interface{}{}, pyKwDict())), "line", pyGetAttr(v_token, "line"))))
	}
	return pyCall(pyGetAttr(v_self, "parse_postfix"), pyMakeArgs([]interface{}{}, pyKwDict()))
}

func fn_parser_Parser_parse_postfix(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_args interface{}
	_ = v_args
	var v_bracket interface{}
	_ = v_bracket
	var v_dot interface{}
	_ = v_dot
	var v_expr interface{}
	_ = v_expr
	var v_index interface{}
	_ = v_index
	var v_name interface{}
	_ = v_name
	var v_paren interface{}
	_ = v_paren
	v_expr = pyCall(pyGetAttr(v_self, "parse_primary"), pyMakeArgs([]interface{}{}, pyKwDict()))
	for pyTruthy(true) {
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"."}, pyKwDict()))) {
			v_dot = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			v_name = pyCall(pyGetAttr(v_self, "expect_ident"), pyMakeArgs([]interface{}{"プロパティ名"}, pyKwDict()))
			v_expr = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Property"), pyMakeArgs([]interface{}{}, pyKwDict("target", v_expr, "name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_name, "value")}, pyKwDict())), "line", pyGetAttr(v_dot, "line"))))
		} else {
			if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"["}, pyKwDict()))) {
				v_bracket = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
				v_index = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"]", "添字"}, pyKwDict()))
				v_expr = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Index"), pyMakeArgs([]interface{}{}, pyKwDict("target", v_expr, "index", v_index, "line", pyGetAttr(v_bracket, "line"))))
			} else {
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"("}, pyKwDict()))) {
					v_paren = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					v_args = pyListOf()
					_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
					if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{")"}, pyKwDict())))) {
						for pyTruthy(true) {
							_ = pyCall(pyGetAttr(v_args, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
							_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
							if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
								_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
								_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
								continue
							}
							break
						}
					}
					_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{")", "呼び出し"}, pyKwDict()))
					v_expr = pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Call"), pyMakeArgs([]interface{}{}, pyKwDict("func", v_expr, "args", v_args, "line", pyGetAttr(v_paren, "line"))))
				} else {
					return v_expr
				}
			}
		}
	}
	return nil
}

func fn_parser_Parser_parse_primary(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_expr interface{}
	_ = v_expr
	var v_items interface{}
	_ = v_items
	var v_key interface{}
	_ = v_key
	var v_key_token interface{}
	_ = v_key_token
	var v_record_items interface{}
	_ = v_record_items
	var v_start interface{}
	_ = v_start
	var v_token interface{}
	_ = v_token
	v_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
	if pyTruthy((pyEq(pyGetAttr(v_token, "kind"), "NUMBER"))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", pyGetAttr(v_token, "value"), "line", pyGetAttr(v_token, "line"))))
	}
	if pyTruthy((pyEq(pyGetAttr(v_token, "kind"), "STRING"))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(v_self, "_string_template"), pyMakeArgs([]interface{}{v_token}, pyKwDict()))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"("}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_expr = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{")", "括弧"}, pyKwDict()))
		return v_expr
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"["}, pyKwDict()))) {
		v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_items = pyListOf()
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"]"}, pyKwDict())))) {
			for pyTruthy(true) {
				_ = pyCall(pyGetAttr(v_items, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"]"}, pyKwDict()))) {
						break
					}
					continue
				}
				break
			}
		}
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"]", "リスト"}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "ListLiteral"), pyMakeArgs([]interface{}{}, pyKwDict("items", v_items, "line", pyGetAttr(v_start, "line"))))
	}
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"{"}, pyKwDict()))) {
		v_start = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_record_items = pyListOf()
		_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyUnaryOp("not", pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict())))) {
			for pyTruthy(true) {
				v_key_token = pyCall(pyGetAttr(v_self, "peek"), pyMakeArgs([]interface{}{}, pyKwDict()))
				if pyTruthy((pyEq(pyGetAttr(v_key_token, "kind"), "IDENT"))) {
					v_key = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_key_token, "value")}, pyKwDict()))
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
				} else {
					if pyTruthy((pyEq(pyGetAttr(v_key_token, "kind"), "STRING"))) {
						v_key = pyCall(pyGetAttr(v_self, "_plain_string"), pyMakeArgs([]interface{}{v_key_token}, pyKwDict()))
						_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					} else {
						return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"レコードのキーには名前が必要です。", v_key_token}, pyKwDict())))
					}
				}
				_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{":", "レコード"}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_record_items, "append"), pyMakeArgs([]interface{}{pyTupleOf(v_key, pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict())))}, pyKwDict()))
				_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
				if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{","}, pyKwDict()))) {
					_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
					_ = pyCall(pyGetAttr(v_self, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
					if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"}"}, pyKwDict()))) {
						break
					}
					continue
				}
				break
			}
		}
		_ = pyCall(pyGetAttr(v_self, "expect_symbol"), pyMakeArgs([]interface{}{"}", "レコード"}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral"), pyMakeArgs([]interface{}{}, pyKwDict("items", v_record_items, "line", pyGetAttr(v_start, "line"))))
	}
	if pyTruthy(func() interface{} {
		tmp1 := (pyEq(pyGetAttr(v_token, "kind"), "IDENT"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (pyIn(pyGetAttr(v_token, "value"), pySetOf("send", "reply", "followup")))
		return tmp2
	}()) {
		return pyCall(pyGetAttr(v_self, "_parse_send_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
	}
	if pyTruthy((pyEq(pyGetAttr(v_token, "kind"), "IDENT"))) {
		if pyTruthy((pyEq(pyGetAttr(v_token, "value"), "true"))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", true, "line", pyGetAttr(v_token, "line"))))
		}
		if pyTruthy((pyEq(pyGetAttr(v_token, "value"), "false"))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", false, "line", pyGetAttr(v_token, "line"))))
		}
		if pyTruthy((pyEq(pyGetAttr(v_token, "value"), "none"))) {
			_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", nil, "line", pyGetAttr(v_token, "line"))))
		}
		if pyTruthy((pyIn(pyGetAttr(v_token, "value"), g_parser_OPERATOR_WORDS))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{(pyStr(pyGetAttr(v_token, "value")) + " は演算子・固定値のためここでは使えません。"), v_token}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Var"), pyMakeArgs([]interface{}{}, pyKwDict("name", pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict())), "line", pyGetAttr(v_token, "line"))))
	}
	return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"値が必要です。", v_token}, pyKwDict())))
}

func fn_parser_Parser__parse_send_expression(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	var v_channel interface{}
	_ = v_channel
	var v_cls interface{}
	_ = v_cls
	var v_ephemeral interface{}
	_ = v_ephemeral
	var v_kind interface{}
	_ = v_kind
	var v_token interface{}
	_ = v_token
	var v_value interface{}
	_ = v_value
	v_token = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
	v_kind = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
	if pyTruthy((pyEq(v_kind, "send"))) {
		v_channel = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"{"}, pyKwDict()))) {
			return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Send"), pyMakeArgs([]interface{}{}, pyKwDict("channel", v_channel, "value", nil, "line", pyGetAttr(v_token, "line"), "payload", pyCall(pyGetAttr(v_self, "parse_payload"), pyMakeArgs([]interface{}{}, pyKwDict())))))
		}
		v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Send"), pyMakeArgs([]interface{}{}, pyKwDict("channel", v_channel, "value", v_value, "line", pyGetAttr(v_token, "line"), "options", pyCall(pyGetAttr(v_self, "_parse_trailing_options"), pyMakeArgs([]interface{}{}, pyKwDict())))))
	}
	v_ephemeral = false
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_ident"), pyMakeArgs([]interface{}{"ephemeral"}, pyKwDict()))) {
		_ = pyCall(pyGetAttr(v_self, "advance"), pyMakeArgs([]interface{}{}, pyKwDict()))
		v_ephemeral = true
	}
	v_cls = func() interface{} {
		if pyTruthy((pyEq(v_kind, "reply"))) {
			return pyGetAttr(&pyModule{name: "ast_nodes"}, "Reply")
		}
		return pyGetAttr(&pyModule{name: "ast_nodes"}, "Followup")
	}()
	if pyTruthy(pyCall(pyGetAttr(v_self, "_is_symbol"), pyMakeArgs([]interface{}{"{"}, pyKwDict()))) {
		return pyCall(v_cls, pyMakeArgs([]interface{}{}, pyKwDict("value", nil, "ephemeral", v_ephemeral, "line", pyGetAttr(v_token, "line"), "payload", pyCall(pyGetAttr(v_self, "parse_payload"), pyMakeArgs([]interface{}{}, pyKwDict())))))
	}
	v_value = pyCall(pyGetAttr(v_self, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
	return pyCall(v_cls, pyMakeArgs([]interface{}{}, pyKwDict("value", v_value, "ephemeral", v_ephemeral, "line", pyGetAttr(v_token, "line"), "options", pyCall(pyGetAttr(v_self, "_parse_trailing_options"), pyMakeArgs([]interface{}{}, pyKwDict())))))
}

func fn_parser_Parser__plain_string(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_token := pyPos(args, 1, "token", pyMissing)
	_ = v_token
	var v_text interface{}
	_ = v_text
	v_text = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
	if pyTruthy((pyIn("{", pyCall(pyGetAttr(v_text, "replace"), pyMakeArgs([]interface{}{"\u0000{", ""}, pyKwDict()))))) {
		return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"ここでは文字列補間を使えません。", v_token}, pyKwDict())))
	}
	return pyCall(pyGetAttr(pyCall(pyGetAttr(v_text, "replace"), pyMakeArgs([]interface{}{"\u0000{", "{"}, pyKwDict())), "replace"), pyMakeArgs([]interface{}{"\u0000}", "}"}, pyKwDict()))
}

func fn_parser_Parser__string_template(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_token := pyPos(args, 1, "token", pyMissing)
	_ = v_token
	var v_buf interface{}
	_ = v_buf
	var v_ch interface{}
	_ = v_ch
	var v_cj interface{}
	_ = v_cj
	var v_depth interface{}
	_ = v_depth
	var v_end interface{}
	_ = v_end
	var v_i interface{}
	_ = v_i
	var v_in_string interface{}
	_ = v_in_string
	var v_inner interface{}
	_ = v_inner
	var v_j interface{}
	_ = v_j
	var v_parts interface{}
	_ = v_parts
	var v_text interface{}
	_ = v_text
	v_text = pyCall(&pyType{name: "str"}, pyMakeArgs([]interface{}{pyGetAttr(v_token, "value")}, pyKwDict()))
	v_parts = pyListOf()
	v_buf = pyListOf()
	v_i = int64(0)
	for pyTruthy((pyCompare(v_i, pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict()))) < 0)) {
		v_ch = pyIndex(v_text, v_i)
		if pyTruthy(func() interface{} {
			tmp1 := (pyEq(v_ch, "\u0000"))
			if !pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := (pyCompare(pyBinOp("+", v_i, int64(1)), pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict()))) < 0)
			return tmp2
		}()) {
			_ = pyCall(pyGetAttr(v_buf, "append"), pyMakeArgs([]interface{}{pyIndex(v_text, pyBinOp("+", v_i, int64(1)))}, pyKwDict()))
			v_i = pyAugOp("+=", v_i, int64(2))
			continue
		}
		if pyTruthy((pyEq(v_ch, "{"))) {
			v_depth = int64(0)
			v_end = pyUnaryOp("-", int64(1))
			v_in_string = false
			for _, tmp3 := range pyIter(pyCall(pyBuiltinValue("range"), pyMakeArgs([]interface{}{v_i, pyCall(pyBuiltinValue("len"), pyMakeArgs([]interface{}{v_text}, pyKwDict()))}, pyKwDict()))) {
				v_j = tmp3
				v_cj = pyIndex(v_text, v_j)
				if pyTruthy((pyEq(v_cj, "\u0000"))) {
					continue
				}
				if pyTruthy((pyEq(v_cj, "\""))) {
					v_in_string = pyUnaryOp("not", v_in_string)
				} else {
					if pyTruthy(func() interface{} {
						tmp4 := pyUnaryOp("not", v_in_string)
						if !pyTruthy(tmp4) {
							return tmp4
						}
						tmp5 := (pyEq(v_cj, "{"))
						return tmp5
					}()) {
						v_depth = pyAugOp("+=", v_depth, int64(1))
					} else {
						if pyTruthy(func() interface{} {
							tmp6 := pyUnaryOp("not", v_in_string)
							if !pyTruthy(tmp6) {
								return tmp6
							}
							tmp7 := (pyEq(v_cj, "}"))
							return tmp7
						}()) {
							v_depth = pyAugOp("-=", v_depth, int64(1))
							if pyTruthy((pyEq(v_depth, int64(0)))) {
								v_end = v_j
								break
							}
						}
					}
				}
			}
			if pyTruthy((pyCompare(v_end, int64(0)) < 0)) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"文字列補間が閉じていません。", v_token}, pyKwDict())))
			}
			v_inner = pyCall(pyGetAttr(pySlice(v_text, pyBinOp("+", v_i, int64(1)), v_end, nil), "strip"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy(pyUnaryOp("not", v_inner)) {
				return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"文字列補間の中身が空です。", v_token}, pyKwDict())))
			}
			if pyTruthy(v_buf) {
				_ = pyCall(pyGetAttr(v_parts, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr("", "join"), pyMakeArgs([]interface{}{v_buf}, pyKwDict()))}, pyKwDict()))
				v_buf = pyListOf()
			}
			_ = pyCall(pyGetAttr(v_parts, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_self, "_parse_inner_expression"), pyMakeArgs([]interface{}{v_inner, v_token}, pyKwDict()))}, pyKwDict()))
			v_i = pyBinOp("+", v_end, int64(1))
			continue
		}
		if pyTruthy((pyEq(v_ch, "}"))) {
			return pyRaiseValue(pyCall(pyGetAttr(v_self, "error"), pyMakeArgs([]interface{}{"文字列の中の } は \\} と書いてください。", v_token}, pyKwDict())))
		}
		_ = pyCall(pyGetAttr(v_buf, "append"), pyMakeArgs([]interface{}{v_ch}, pyKwDict()))
		v_i = pyAugOp("+=", v_i, int64(1))
	}
	if pyTruthy(v_buf) {
		_ = pyCall(pyGetAttr(v_parts, "append"), pyMakeArgs([]interface{}{pyCall(pyGetAttr("", "join"), pyMakeArgs([]interface{}{v_buf}, pyKwDict()))}, pyKwDict()))
	}
	if pyTruthy(pyCall(pyBuiltinValue("all"), pyMakeArgs([]interface{}{func() interface{} {
		out := &pyList{}
		var v_part interface{}
		_ = v_part
		for _, tmp1 := range pyIter(v_parts) {
			v_part = tmp1
			out.items = append(out.items, pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_part, &pyType{name: "str"}}, pyKwDict())))
		}
		return out
	}()}, pyKwDict()))) {
		return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "Literal"), pyMakeArgs([]interface{}{}, pyKwDict("value", pyCall(pyGetAttr("", "join"), pyMakeArgs([]interface{}{v_parts}, pyKwDict())), "line", pyGetAttr(v_token, "line"))))
	}
	return pyCall(pyGetAttr(&pyModule{name: "ast_nodes"}, "StringTemplate"), pyMakeArgs([]interface{}{}, pyKwDict("parts", v_parts, "line", pyGetAttr(v_token, "line"))))
}

func fn_parser_Parser__parse_inner_expression(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_inner := pyPos(args, 1, "inner", pyMissing)
	_ = v_inner
	v_token := pyPos(args, 2, "token", pyMissing)
	_ = v_token
	var v_exc interface{}
	_ = v_exc
	var v_expr interface{}
	_ = v_expr
	var v_sub interface{}
	_ = v_sub
	v_sub = pyCall(pyClasses["Parser"], pyMakeArgs([]interface{}{fn_lexer_tokenize(pyMakeArgs([]interface{}{v_inner, pyGetAttr(v_self, "filename")}, pyKwDict())), pyGetAttr(v_self, "filename")}, pyKwDict()))
	tmp1, tmp2 := pyTry(
		func() (string, interface{}) {
			v_expr = pyCall(pyGetAttr(v_sub, "parse_expression"), pyMakeArgs([]interface{}{}, pyKwDict()))
			_ = pyCall(pyGetAttr(v_sub, "skip_separators"), pyMakeArgs([]interface{}{}, pyKwDict()))
			if pyTruthy((!pyEq(pyGetAttr(pyCall(pyGetAttr(v_sub, "peek"), pyMakeArgs([]interface{}{}, pyKwDict())), "kind"), "EOF"))) {
				return "", pyRaiseValue(pyCall(pyGetAttr(v_sub, "error"), pyMakeArgs([]interface{}{"文字列補間の中身が正しくありません。"}, pyKwDict())))
			}
			return "", nil
		},
		[]pyHandler{{types: []string{"SabaError"}, fn: func(exc interface{}) (string, interface{}) {
			v__exc := exc
			_ = v__exc
			var v_exc interface{}
			_ = v_exc
			v_exc = v__exc
			return "", pyRaiseValue(pyCall(pyClasses["SabaError"], pyMakeArgs([]interface{}{pyGetAttr(v_exc, "message"), pyGetAttr(v_token, "line"), pyGetAttr(v_self, "filename")}, pyKwDict())))
		}}},
		nil)
	if tmp1 == "return" {
		return tmp2
	}
	_ = tmp2
	_ = pyCall(pyGetAttr(v_self, "_fix_lines"), pyMakeArgs([]interface{}{v_expr, pyGetAttr(v_token, "line")}, pyKwDict()))
	return v_expr
}

func fn_parser_Parser__fix_lines(args *pyArgs) interface{} {
	v_self := pyPos(args, 0, "self", pyMissing)
	_ = v_self
	v_node := pyPos(args, 1, "node", pyMissing)
	_ = v_node
	v_line := pyPos(args, 2, "line", pyMissing)
	_ = v_line
	var v__key interface{}
	_ = v__key
	var v_arg interface{}
	_ = v_arg
	var v_attr interface{}
	_ = v_attr
	var v_child interface{}
	_ = v_child
	var v_item interface{}
	_ = v_item
	var v_part interface{}
	_ = v_part
	var v_value interface{}
	_ = v_value
	if pyTruthy(pyCall(pyBuiltinValue("hasattr"), pyMakeArgs([]interface{}{v_node, "line"}, pyKwDict()))) {
		tmp1 := v_line
		pySetAttr(v_node, "line", tmp1)
	}
	for _, tmp2 := range pyIter(pyTupleOf("target", "operand", "left", "right", "func", "index")) {
		v_attr = tmp2
		v_child = pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_node, v_attr, nil}, pyKwDict()))
		if pyTruthy((!pyIs(v_child, nil))) {
			_ = pyCall(pyGetAttr(v_self, "_fix_lines"), pyMakeArgs([]interface{}{v_child, v_line}, pyKwDict()))
		}
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_node, pyGetAttr(&pyModule{name: "ast_nodes"}, "Call")}, pyKwDict()))) {
		for _, tmp3 := range pyIter(pyGetAttr(v_node, "args")) {
			v_arg = tmp3
			_ = pyCall(pyGetAttr(v_self, "_fix_lines"), pyMakeArgs([]interface{}{v_arg, v_line}, pyKwDict()))
		}
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_node, pyGetAttr(&pyModule{name: "ast_nodes"}, "ListLiteral")}, pyKwDict()))) {
		for _, tmp4 := range pyIter(pyGetAttr(v_node, "items")) {
			v_item = tmp4
			_ = pyCall(pyGetAttr(v_self, "_fix_lines"), pyMakeArgs([]interface{}{v_item, v_line}, pyKwDict()))
		}
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_node, pyGetAttr(&pyModule{name: "ast_nodes"}, "RecordLiteral")}, pyKwDict()))) {
		for _, tmp5 := range pyIter(pyGetAttr(v_node, "items")) {
			tmp6 := pyUnpack(tmp5, 2)
			v__key = tmp6[0]
			v_value = tmp6[1]
			_ = pyCall(pyGetAttr(v_self, "_fix_lines"), pyMakeArgs([]interface{}{v_value, v_line}, pyKwDict()))
		}
	}
	if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_node, pyGetAttr(&pyModule{name: "ast_nodes"}, "StringTemplate")}, pyKwDict()))) {
		for _, tmp7 := range pyIter(pyGetAttr(v_node, "parts")) {
			v_part = tmp7
			if pyTruthy(pyUnaryOp("not", pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_part, &pyType{name: "str"}}, pyKwDict())))) {
				_ = pyCall(pyGetAttr(v_self, "_fix_lines"), pyMakeArgs([]interface{}{v_part, v_line}, pyKwDict()))
			}
		}
	}
	return nil
}

func fn_parser__tag_filename(args *pyArgs) interface{} {
	v_node := pyPos(args, 0, "node", pyMissing)
	_ = v_node
	v_filename := pyPos(args, 1, "filename", pyMissing)
	_ = v_filename
	v_seen := pyPos(args, 2, "seen", nil)
	_ = v_seen
	var v_current interface{}
	_ = v_current
	var v_marker interface{}
	_ = v_marker
	var v_stack interface{}
	_ = v_stack
	var v_values interface{}
	_ = v_values
	var v_visited interface{}
	_ = v_visited
	v_visited = func() interface{} {
		if pyTruthy((!pyIs(v_seen, nil))) {
			return v_seen
		}
		return pyCall(&pyType{name: "set"}, pyMakeArgs([]interface{}{}, pyKwDict()))
	}()
	v_stack = pyListOf(v_node)
	for pyTruthy(v_stack) {
		v_current = pyCall(pyGetAttr(v_stack, "pop"), pyMakeArgs([]interface{}{}, pyKwDict()))
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_current, g_parser__PRIMITIVES}, pyKwDict()))) {
			continue
		}
		v_marker = pyCall(pyBuiltinValue("id"), pyMakeArgs([]interface{}{v_current}, pyKwDict()))
		if pyTruthy((pyIn(v_marker, v_visited))) {
			continue
		}
		_ = pyCall(pyGetAttr(v_visited, "add"), pyMakeArgs([]interface{}{v_marker}, pyKwDict()))
		if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_current, pyTupleOf(&pyType{name: "list"}, &pyType{name: "tuple"})}, pyKwDict()))) {
			_ = pyCall(pyGetAttr(v_stack, "extend"), pyMakeArgs([]interface{}{v_current}, pyKwDict()))
		} else {
			if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_current, &pyType{name: "dict"}}, pyKwDict()))) {
				_ = pyCall(pyGetAttr(v_stack, "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_current, "values"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
			} else {
				if pyTruthy(pyCall(pyBuiltinValue("isinstance"), pyMakeArgs([]interface{}{v_current, pyGetAttr(&pyModule{name: "ast_nodes"}, "Node")}, pyKwDict()))) {
					tmp1 := v_filename
					pySetAttr(v_current, "filename", tmp1)
					_ = pyCall(pyGetAttr(v_stack, "extend"), pyMakeArgs([]interface{}{func() interface{} {
						out := &pyList{}
						var v_name interface{}
						_ = v_name
						for _, tmp1 := range pyIter(pyGetAttr(pyCall(pyBuiltinValue("type"), pyMakeArgs([]interface{}{v_current}, pyKwDict())), "_fields")) {
							v_name = tmp1
							out.items = append(out.items, pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_current, v_name}, pyKwDict())))
						}
						return out
					}()}, pyKwDict()))
				} else {
					v_values = pyCall(pyBuiltinValue("getattr"), pyMakeArgs([]interface{}{v_current, "__dict__", nil}, pyKwDict()))
					if pyTruthy((!pyIs(v_values, nil))) {
						_ = pyCall(pyGetAttr(v_stack, "extend"), pyMakeArgs([]interface{}{pyCall(pyGetAttr(v_values, "values"), pyMakeArgs([]interface{}{}, pyKwDict()))}, pyKwDict()))
					}
				}
			}
		}
	}
	return nil
}

func fn_parser_parse_source(args *pyArgs) interface{} {
	v_source := pyPos(args, 0, "source", pyMissing)
	_ = v_source
	v_filename := pyPos(args, 1, "filename", nil)
	_ = v_filename
	var v_program interface{}
	_ = v_program
	v_program = pyCall(pyGetAttr(pyCall(pyClasses["Parser"], pyMakeArgs([]interface{}{fn_lexer_tokenize(pyMakeArgs([]interface{}{v_source, v_filename}, pyKwDict())), v_filename}, pyKwDict())), "parse_program"), pyMakeArgs([]interface{}{}, pyKwDict()))
	_ = fn_parser__tag_filename(pyMakeArgs([]interface{}{v_program, v_filename}, pyKwDict()))
	tmp1 := v_filename
	pySetAttr(v_program, "filename", tmp1)
	if pyTruthy(v_filename) {
		tmp2 := pyListOf(v_filename)
		pySetAttr(v_program, "source_files", tmp2)
		tmp3 := v_filename
		pySetAttr(v_program, "entry_file", tmp3)
	}
	return v_program
}

func init() {
	pyClasses["Parser"] = &pyClass{name: "Parser", methods: map[string]*pyFunc{"__init__": {name: "__init__", fn: fn_parser_Parser___init__}, "peek": {name: "peek", fn: fn_parser_Parser_peek}, "advance": {name: "advance", fn: fn_parser_Parser_advance}, "error": {name: "error", fn: fn_parser_Parser_error}, "skip_separators": {name: "skip_separators", fn: fn_parser_Parser_skip_separators}, "_is_symbol": {name: "_is_symbol", fn: fn_parser_Parser__is_symbol}, "_is_ident": {name: "_is_ident", fn: fn_parser_Parser__is_ident}, "_peek_at": {name: "_peek_at", fn: fn_parser_Parser__peek_at}, "_next_is_symbol": {name: "_next_is_symbol", fn: fn_parser_Parser__next_is_symbol}, "expect_symbol": {name: "expect_symbol", fn: fn_parser_Parser_expect_symbol}, "expect_ident": {name: "expect_ident", fn: fn_parser_Parser_expect_ident}, "expect_new_name": {name: "expect_new_name", fn: fn_parser_Parser_expect_new_name}, "parse_program": {name: "parse_program", fn: fn_parser_Parser_parse_program}, "_parse_top_level": {name: "_parse_top_level", fn: fn_parser_Parser__parse_top_level}, "_parse_extension": {name: "_parse_extension", fn: fn_parser_Parser__parse_extension}, "parse_bot": {name: "parse_bot", fn: fn_parser_Parser_parse_bot}, "_parse_sharding": {name: "_parse_sharding", fn: fn_parser_Parser__parse_sharding}, "_parse_logging": {name: "_parse_logging", fn: fn_parser_Parser__parse_logging}, "_parse_http_settings": {name: "_parse_http_settings", fn: fn_parser_Parser__parse_http_settings}, "_parse_env_settings": {name: "_parse_env_settings", fn: fn_parser_Parser__parse_env_settings}, "_parse_speech_settings": {name: "_parse_speech_settings", fn: fn_parser_Parser__parse_speech_settings}, "_parse_external_commands": {name: "_parse_external_commands", fn: fn_parser_Parser__parse_external_commands}, "_fixed_value": {name: "_fixed_value", fn: fn_parser_Parser__fixed_value}, "_parse_string_list": {name: "_parse_string_list", fn: fn_parser_Parser__parse_string_list}, "_expect_enum_name": {name: "_expect_enum_name", fn: fn_parser_Parser__expect_enum_name}, "_parse_ident_list": {name: "_parse_ident_list", fn: fn_parser_Parser__parse_ident_list}, "_parse_presence_tail": {name: "_parse_presence_tail", fn: fn_parser_Parser__parse_presence_tail}, "parse_handler": {name: "parse_handler", fn: fn_parser_Parser_parse_handler}, "parse_declared_block": {name: "parse_declared_block", fn: fn_parser_Parser_parse_declared_block}, "parse_modal": {name: "parse_modal", fn: fn_parser_Parser_parse_modal}, "parse_modal_field": {name: "parse_modal_field", fn: fn_parser_Parser_parse_modal_field}, "_expect_string": {name: "_expect_string", fn: fn_parser_Parser__expect_string}, "parse_store": {name: "parse_store", fn: fn_parser_Parser_parse_store}, "parse_schedule": {name: "parse_schedule", fn: fn_parser_Parser_parse_schedule}, "_parse_params": {name: "_parse_params", fn: fn_parser_Parser__parse_params}, "parse_function": {name: "parse_function", fn: fn_parser_Parser_parse_function}, "parse_reminder": {name: "parse_reminder", fn: fn_parser_Parser_parse_reminder}, "parse_history": {name: "parse_history", fn: fn_parser_Parser_parse_history}, "_parse_command_name": {name: "_parse_command_name", fn: fn_parser_Parser__parse_command_name}, "_parse_locale": {name: "_parse_locale", fn: fn_parser_Parser__parse_locale}, "_parse_localization": {name: "_parse_localization", fn: fn_parser_Parser__parse_localization}, "_parse_cooldown": {name: "_parse_cooldown", fn: fn_parser_Parser__parse_cooldown}, "_parse_command_header": {name: "_parse_command_header", fn: fn_parser_Parser__parse_command_header}, "parse_command": {name: "parse_command", fn: fn_parser_Parser_parse_command}, "_parse_command_body": {name: "_parse_command_body", fn: fn_parser_Parser__parse_command_body}, "parse_command_group": {name: "parse_command_group", fn: fn_parser_Parser_parse_command_group}, "parse_context_menu": {name: "parse_context_menu", fn: fn_parser_Parser_parse_context_menu}, "parse_prefix_command": {name: "parse_prefix_command", fn: fn_parser_Parser_parse_prefix_command}, "parse_option": {name: "parse_option", fn: fn_parser_Parser_parse_option}, "_parse_choices": {name: "_parse_choices", fn: fn_parser_Parser__parse_choices}, "_parse_allow_mentions": {name: "_parse_allow_mentions", fn: fn_parser_Parser__parse_allow_mentions}, "_parse_trailing_options": {name: "_parse_trailing_options", fn: fn_parser_Parser__parse_trailing_options}, "parse_payload": {name: "parse_payload", fn: fn_parser_Parser_parse_payload}, "parse_poll": {name: "parse_poll", fn: fn_parser_Parser_parse_poll}, "parse_layout": {name: "parse_layout", fn: fn_parser_Parser_parse_layout}, "_parse_layout_items": {name: "_parse_layout_items", fn: fn_parser_Parser__parse_layout_items}, "_parse_layout_item": {name: "_parse_layout_item", fn: fn_parser_Parser__parse_layout_item}, "parse_embed": {name: "parse_embed", fn: fn_parser_Parser_parse_embed}, "_parse_button": {name: "_parse_button", fn: fn_parser_Parser__parse_button}, "parse_buttons": {name: "parse_buttons", fn: fn_parser_Parser_parse_buttons}, "_parse_select_option": {name: "_parse_select_option", fn: fn_parser_Parser__parse_select_option}, "parse_select": {name: "parse_select", fn: fn_parser_Parser_parse_select}, "parse_pages": {name: "parse_pages", fn: fn_parser_Parser_parse_pages}, "parse_block": {name: "parse_block", fn: fn_parser_Parser_parse_block}, "parse_statement": {name: "parse_statement", fn: fn_parser_Parser_parse_statement}, "_parse_remind": {name: "_parse_remind", fn: fn_parser_Parser__parse_remind}, "parse_action_statement": {name: "parse_action_statement", fn: fn_parser_Parser_parse_action_statement}, "_parse_permission_list": {name: "_parse_permission_list", fn: fn_parser_Parser__parse_permission_list}, "parse_expression": {name: "parse_expression", fn: fn_parser_Parser_parse_expression}, "parse_or": {name: "parse_or", fn: fn_parser_Parser_parse_or}, "parse_and": {name: "parse_and", fn: fn_parser_Parser_parse_and}, "parse_comparison": {name: "parse_comparison", fn: fn_parser_Parser_parse_comparison}, "parse_additive": {name: "parse_additive", fn: fn_parser_Parser_parse_additive}, "parse_multiplicative": {name: "parse_multiplicative", fn: fn_parser_Parser_parse_multiplicative}, "parse_unary": {name: "parse_unary", fn: fn_parser_Parser_parse_unary}, "parse_postfix": {name: "parse_postfix", fn: fn_parser_Parser_parse_postfix}, "parse_primary": {name: "parse_primary", fn: fn_parser_Parser_parse_primary}, "_parse_send_expression": {name: "_parse_send_expression", fn: fn_parser_Parser__parse_send_expression}, "_plain_string": {name: "_plain_string", fn: fn_parser_Parser__plain_string}, "_string_template": {name: "_string_template", fn: fn_parser_Parser__string_template}, "_parse_inner_expression": {name: "_parse_inner_expression", fn: fn_parser_Parser__parse_inner_expression}, "_fix_lines": {name: "_fix_lines", fn: fn_parser_Parser__fix_lines}}}
	g_parser_RESERVED = pySetOf("bot", "intents", "on", "command", "description", "option", "required", "default", "min", "max", "let", "if", "else", "reply", "send", "log", "stop", "ephemeral", "true", "false", "and", "or", "not", "contains", "embed", "buttons", "button", "select", "modal", "field", "content", "title", "update", "show_modal", "disable", "pages", "page", "persistent", "owner_only", "style", "url", "emoji", "disabled", "placeholder", "label", "paragraph", "short", "min_length", "max_length", "footer", "color", "thumbnail", "image", "inline", "min_values", "max_values", "permission", "bot_permission", "bot_owner_only", "guild_only", "none", "exists", "components", "store", "schedule", "reset", "fn", "return", "for", "in", "break", "continue", "history", "limit", "guild_store", "member_store", "global_store", "command_group", "context_menu", "prefix_command", "defer", "followup", "edit_message", "while", "try", "catch", "finally", "throw", "import", "extension", "reminder", "remind")
	g_parser_OPERATOR_WORDS = pySetOf("true", "false", "none", "and", "or", "not", "contains", "exists", "in", "else")
	g_parser_DECLARATION_NAMES = pyTupleOf("bot", "import", "extension", "on", "command", "command_group", "context_menu", "prefix_command", "modal", "store", "schedule", "reminder", "fn", "history")
	g_parser_BOT_SETTING_NAMES = pyTupleOf("intents", "prefix", "presence", "voice_recording", "command_sync", "timezone", "sharding", "logging", "http", "reminder_restart", "env", "owner_id", "owner_env", "guild_leave", "speech", "execution_log", "external_commands")
	g_parser_STATEMENT_NAMES = pyTupleOf("let", "if", "else", "reply", "followup", "defer", "send", "update", "edit_message", "typing", "purge_messages", "show_modal", "disable", "log", "stop", "reset", "return", "break", "continue", "for", "while", "try", "catch", "finally", "throw", "remind")
	g_parser__PRIMITIVES = pyTupleOf(&pyType{name: "str"}, &pyType{name: "int"}, &pyType{name: "float"}, &pyType{name: "bool"}, pyCall(pyBuiltinValue("type"), pyMakeArgs([]interface{}{nil}, pyKwDict())))
}
