// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/parser.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること

thread_local! { static G_PARSER_BOT_SETTING_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_PARSER_DECLARATION_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_PARSER_OPERATOR_WORDS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_PARSER_RESERVED: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_PARSER_STATEMENT_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_PARSER__PRIMITIVES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser___init__(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_tokens = PyCell::new(py_pos(pos, kw, 0, "tokens", py_missing()));
	let v_filename = PyCell::new(py_pos(pos, kw, 1, "filename", py_nil()));
	let _ = py_set_attr(v_self.get(), "tokens", v_tokens.get());
	let _ = py_set_attr(v_self.get(), "pos", py_int(0));
	let _ = py_set_attr(v_self.get(), "filename", v_filename.get());
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_peek(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	return py_index(py_get_attr(v_self.get(), "tokens"), py_get_attr(v_self.get(), "pos"));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_advance(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_token = PyCell::new(py_nil());
	v_token.set(py_index(py_get_attr(v_self.get(), "tokens"), py_get_attr(v_self.get(), "pos")));
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("EOF")))) {
		let tmp1 = v_self.get();
		let _ = py_set_attr(tmp1.clone(), "pos", py_aug_op("+=", py_get_attr(tmp1, "pos"), py_int(1)));
	}
	return v_token.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_error(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_message = PyCell::new(py_pos(pos, kw, 0, "message", py_missing()));
	let v_token = PyCell::new(py_pos(pos, kw, 1, "token", py_nil()));
	v_token.set({ let tmp1 = v_token.get(); if py_truthy(&tmp1) { tmp1 } else { py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])) } });
	return py_call(py_class_value("SabaError"), &[v_message.get(), py_get_attr(v_token.get(), "line"), py_get_attr(v_self.get(), "filename")], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_skip_separators(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("NEWLINE"))); if py_truthy(&tmp1) { tmp1 } else { py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(";")], &py_kw_dict(vec![])) } }) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__is_symbol(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_value = PyCell::new(py_pos(pos, kw, 0, "value", py_missing()));
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	return { let tmp1 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(v_token.get(), "value"), v_value.get())) } };
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__is_ident(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_value = PyCell::new(py_pos(pos, kw, 0, "value", py_missing()));
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	return { let tmp1 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(v_token.get(), "value"), v_value.get())) } };
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__peek_at(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_offset = PyCell::new(py_pos(pos, kw, 0, "offset", py_missing()));
	let v_index = PyCell::new(py_nil());
	v_index.set(py_builtin("min", &[py_bin_op("+", py_get_attr(v_self.get(), "pos"), v_offset.get()), py_bin_op("-", py_len(py_get_attr(v_self.get(), "tokens")), py_int(1))], &py_kw_dict(vec![])));
	return py_index(py_get_attr(v_self.get(), "tokens"), v_index.get());
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__next_is_symbol(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_value = PyCell::new(py_pos(pos, kw, 0, "value", py_missing()));
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])));
	return { let tmp1 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(v_token.get(), "value"), v_value.get())) } };
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_expect_symbol(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_value = PyCell::new(py_pos(pos, kw, 0, "value", py_missing()));
	let v_what = PyCell::new(py_pos(pos, kw, 1, "what", py_missing()));
	if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[v_value.get()], &py_kw_dict(vec![])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), "には ".to_string(), py_str_of(v_value.get()), " が必要です。".to_string()].concat())], &py_kw_dict(vec![])));
	}
	return py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_expect_ident(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_what = PyCell::new(py_pos(pos, kw, 0, "what", py_missing()));
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT")))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), "には名前が必要です。".to_string()].concat())], &py_kw_dict(vec![])));
	}
	return py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_expect_new_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_what = PyCell::new(py_pos(pos, kw, 0, "what", py_missing()));
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[v_what.get()], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(py_in(py_get_attr(v_token.get(), "value"), G_PARSER_RESERVED.with(|c| c.borrow().clone())))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(py_get_attr(v_token.get(), "value")), " は予約語のため".to_string(), py_str_of(v_what.get()), "に使えません。".to_string()].concat()), v_token.get()], &py_kw_dict(vec![])));
	}
	return v_token.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_program(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_program = PyCell::new(py_nil());
	v_program.set(py_call(py_module_attr("ast_nodes", "Program"), &[], &py_kw_dict(vec![py_str("bot"), py_nil(), py_str("filename"), py_get_attr(v_self.get(), "filename")])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_bool(!py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
		let _ = py_call(py_get_attr(v_self.get(), "_parse_top_level"), &[v_program.get()], &py_kw_dict(vec![py_str("in_extension"), py_bool(false)]));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = fn_commands_resolve_commands(py_nil(), &[v_program.get()], &py_kw_dict(vec![]));
	return v_program.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_top_level(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_in_extension = PyCell::new(py_pos(pos, kw, 1, "in_extension", py_missing()));
	let v_extension_name = PyCell::new(py_pos(pos, kw, 2, "extension_name", py_str("")));
	let v_decl = PyCell::new(py_nil());
	let v_relative = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_suggestion = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_decl.set(py_nil());
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("bot")], &py_kw_dict(vec![]))) {
		if py_truthy(&v_in_extension.get()) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("extension の中に bot 宣言は書けません。")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(!py_is(py_get_attr(v_program.get(), "bot"), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("bot 宣言は1つだけ書けます。")], &py_kw_dict(vec![])));
		}
		let _ = py_set_attr(v_program.get(), "bot", py_call(py_get_attr(v_self.get(), "parse_bot"), &[], &py_kw_dict(vec![])));
		v_decl.set(py_get_attr(v_program.get(), "bot"));
	} else {
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("import")], &py_kw_dict(vec![]))) {
			if py_truthy(&v_in_extension.get()) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("extension の中に import は書けません。ファイルの先頭付近へ書いてください。")], &py_kw_dict(vec![])));
			}
			v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
			v_relative.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("import")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
			let _ = py_append(py_get_attr(v_program.get(), "imports"), py_tuple_of(vec![v_relative.get(), py_get_attr(v_start.get(), "line")]));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("extension")], &py_kw_dict(vec![]))) {
				if py_truthy(&v_in_extension.get()) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("extension の入れ子はできません。")], &py_kw_dict(vec![])));
				}
				let _ = py_call(py_get_attr(v_self.get(), "_parse_extension"), &[v_program.get()], &py_kw_dict(vec![]));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("on")], &py_kw_dict(vec![]))) {
					v_decl.set(py_call(py_get_attr(v_self.get(), "parse_handler"), &[], &py_kw_dict(vec![])));
					let _ = py_append(py_get_attr(v_program.get(), "handlers"), v_decl.get());
				} else {
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("command")], &py_kw_dict(vec![]))) {
						v_decl.set(py_call(py_get_attr(v_self.get(), "parse_command"), &[], &py_kw_dict(vec![])));
						let _ = py_append(py_get_attr(v_program.get(), "commands"), v_decl.get());
					} else {
						if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("command_group")], &py_kw_dict(vec![]))) {
							v_decl.set(py_call(py_get_attr(v_self.get(), "parse_command_group"), &[], &py_kw_dict(vec![])));
							let _ = py_append(py_get_attr(v_program.get(), "command_groups"), v_decl.get());
						} else {
							if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("context_menu")], &py_kw_dict(vec![]))) {
								v_decl.set(py_call(py_get_attr(v_self.get(), "parse_context_menu"), &[], &py_kw_dict(vec![])));
								let _ = py_append(py_get_attr(v_program.get(), "context_menus"), v_decl.get());
							} else {
								if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("prefix_command")], &py_kw_dict(vec![]))) {
									v_decl.set(py_call(py_get_attr(v_self.get(), "parse_prefix_command"), &[], &py_kw_dict(vec![])));
									let _ = py_append(py_get_attr(v_program.get(), "prefix_commands"), v_decl.get());
								} else {
									if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("modal")], &py_kw_dict(vec![]))) {
										v_decl.set(py_call(py_get_attr(v_self.get(), "parse_modal"), &[], &py_kw_dict(vec![])));
										let _ = py_append(py_get_attr(v_program.get(), "modals"), v_decl.get());
									} else {
										if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("store")], &py_kw_dict(vec![]))) {
											v_decl.set(py_call(py_get_attr(v_self.get(), "parse_store"), &[], &py_kw_dict(vec![])));
											let _ = py_append(py_get_attr(v_program.get(), "stores"), v_decl.get());
										} else {
											if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("schedule")], &py_kw_dict(vec![]))) {
												v_decl.set(py_call(py_get_attr(v_self.get(), "parse_schedule"), &[], &py_kw_dict(vec![])));
												let _ = py_append(py_get_attr(v_program.get(), "schedules"), v_decl.get());
											} else {
												if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("reminder")], &py_kw_dict(vec![]))) {
													v_decl.set(py_call(py_get_attr(v_self.get(), "parse_reminder"), &[], &py_kw_dict(vec![])));
													let _ = py_append(py_get_attr(v_program.get(), "reminders"), v_decl.get());
												} else {
													if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("fn")], &py_kw_dict(vec![]))) {
														v_decl.set(py_call(py_get_attr(v_self.get(), "parse_function"), &[], &py_kw_dict(vec![])));
														let _ = py_append(py_get_attr(v_program.get(), "functions"), v_decl.get());
													} else {
														if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("history")], &py_kw_dict(vec![]))) {
															v_decl.set(py_call(py_get_attr(v_self.get(), "parse_history"), &[], &py_kw_dict(vec![])));
															let _ = py_append(py_get_attr(v_program.get(), "histories"), v_decl.get());
														} else {
															v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
															v_suggestion.set(py_str(""));
															if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT")))) {
																v_suggestion.set(fn_errors_suggestion_suffix(py_nil(), &[py_string(py_str_of(py_get_attr(v_token.get(), "value"))), G_PARSER_DECLARATION_NAMES.with(|c| c.borrow().clone())], &py_kw_dict(vec![])));
															}
															return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_str("ここには bot、import、extension、on、command、command_group、context_menu、prefix_command、modal、store、schedule、reminder、fn、history のどれかが必要です。"), v_suggestion.get()), v_token.get()], &py_kw_dict(vec![])));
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
	if py_truthy(&{ let tmp1 = py_bool(!py_is(v_decl.get(), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { v_extension_name.get() } }) {
		let _ = py_set_attr(v_decl.get(), "extension_name", v_extension_name.get());
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_extension(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_program = PyCell::new(py_pos(pos, kw, 0, "program", py_missing()));
	let v_extension_name = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("extension 名")], &py_kw_dict(vec![])));
	v_extension_name.set(py_string(py_str_of(py_get_attr(v_name.get(), "value"))));
	if py_truthy(&py_bool(py_in(v_extension_name.get(), py_get_attr(v_program.get(), "extensions")))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["extension ".to_string(), py_str_of(v_extension_name.get()), " が重なっています。".to_string()].concat()), v_start.get()], &py_kw_dict(vec![])));
	}
	let _ = py_append(py_get_attr(v_program.get(), "extensions"), v_extension_name.get());
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("extension 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("extension 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_parse_top_level"), &[v_program.get()], &py_kw_dict(vec![py_str("in_extension"), py_bool(true), py_str("extension_name"), v_extension_name.get()]));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_bot(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_activity = PyCell::new(py_nil());
	let v_decl = PyCell::new(py_nil());
	let v_mode = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_name_token = PyCell::new(py_nil());
	let v_seen_guild_leave = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_status = PyCell::new(py_nil());
	let v_suggestion = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	let v_url = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_name_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_name_token.get(), "kind"), py_str("STRING")))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("bot の後ろには名前の文字列が必要です。")], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	v_name.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[v_name_token.get()], &py_kw_dict(vec![])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("bot 宣言")], &py_kw_dict(vec![]));
	v_decl.set(py_call(py_module_attr("ast_nodes", "BotDecl"), &[], &py_kw_dict(vec![py_str("name"), v_name.get(), py_str("intents"), py_list_of(vec![]), py_str("line"), py_get_attr(v_start.get(), "line")])));
	v_seen_guild_leave.set(py_bool(false));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("bot 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("intents")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			while py_truthy(&py_bool(true)) {
				let _ = py_append(py_get_attr(v_decl.get(), "intents"), py_call(py_get_attr(v_self.get(), "_expect_enum_name"), &[py_str("intent")], &py_kw_dict(vec![])));
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					continue;
				}
				break;
			}
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("prefix")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				if py_truthy(&py_bool(!py_is(py_get_attr(v_decl.get(), "prefix"), py_nil()))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
				}
				let _ = py_set_attr(v_decl.get(), "prefix", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("prefix")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("presence")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					if py_truthy(&py_get_attr(v_decl.get(), "presence_status")) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("presence は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
					}
					let tmp1 = py_unpack(py_call(py_get_attr(v_self.get(), "_parse_presence_tail"), &[v_start.get()], &py_kw_dict(vec![])), 4);
					v_status.set(tmp1[0].clone());
					v_activity.set(tmp1[1].clone());
					v_text.set(tmp1[2].clone());
					v_url.set(tmp1[3].clone());
					let _ = py_set_attr(v_decl.get(), "presence_status", v_status.get());
					let _ = py_set_attr(v_decl.get(), "presence_activity", v_activity.get());
					let _ = py_set_attr(v_decl.get(), "presence_text", v_text.get());
					let _ = py_set_attr(v_decl.get(), "presence_url", v_url.get());
				} else {
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("voice_recording")], &py_kw_dict(vec![]))) {
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						v_mode.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("voice_recording の有効・無効")], &py_kw_dict(vec![])), "value"))));
						if py_truthy(&py_bool(!py_in(v_mode.get(), py_set_of(vec![py_str("enabled"), py_str("disabled")])))) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("voice_recording は enabled か disabled です。"), v_start.get()], &py_kw_dict(vec![])));
						}
						let _ = py_set_attr(v_decl.get(), "voice_recording", py_bool(py_eq(v_mode.get(), py_str("enabled"))));
					} else {
						if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("command_sync")], &py_kw_dict(vec![]))) {
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							v_mode.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("command_sync の方式")], &py_kw_dict(vec![])), "value"))));
							if py_truthy(&py_bool(!py_in(v_mode.get(), py_set_of(vec![py_str("global"), py_str("guilds"), py_str("manual")])))) {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("command_sync は global、guilds、manual のどれかです。"), v_start.get()], &py_kw_dict(vec![])));
							}
							let _ = py_set_attr(v_decl.get(), "sync_mode", v_mode.get());
							if py_truthy(&py_bool(py_eq(v_mode.get(), py_str("guilds")))) {
								let _ = py_set_attr(v_decl.get(), "sync_guild_ids", py_call(py_get_attr(v_self.get(), "_parse_string_list"), &[py_str("command_sync guilds")], &py_kw_dict(vec![])));
							}
						} else {
							if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("timezone")], &py_kw_dict(vec![]))) {
								let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
								let _ = py_set_attr(v_decl.get(), "timezone_name", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("timezone")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
							} else {
								if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("sharding")], &py_kw_dict(vec![]))) {
									let _ = py_call(py_get_attr(v_self.get(), "_parse_sharding"), &[v_decl.get(), v_start.get()], &py_kw_dict(vec![]));
								} else {
									if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("logging")], &py_kw_dict(vec![]))) {
										let _ = py_call(py_get_attr(v_self.get(), "_parse_logging"), &[v_decl.get(), v_start.get()], &py_kw_dict(vec![]));
									} else {
										if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("http")], &py_kw_dict(vec![]))) {
											let _ = py_call(py_get_attr(v_self.get(), "_parse_http_settings"), &[v_decl.get(), v_start.get()], &py_kw_dict(vec![]));
										} else {
											if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("reminder_restart")], &py_kw_dict(vec![]))) {
												let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
												v_mode.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("reminder_restart の方式")], &py_kw_dict(vec![])), "value"))));
												if py_truthy(&py_bool(!py_in(v_mode.get(), py_set_of(vec![py_str("fire"), py_str("skip")])))) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reminder_restart は fire か skip です。"), v_start.get()], &py_kw_dict(vec![])));
												}
												let _ = py_set_attr(v_decl.get(), "reminder_restart", v_mode.get());
											} else {
												if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("env")], &py_kw_dict(vec![]))) {
													let _ = py_call(py_get_attr(v_self.get(), "_parse_env_settings"), &[v_decl.get(), v_start.get()], &py_kw_dict(vec![]));
												} else {
													if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("owner_id")], &py_kw_dict(vec![]))) {
														let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
														let _ = py_extend(py_get_attr(v_decl.get(), "owner_ids"), py_call(py_get_attr(v_self.get(), "_parse_string_list"), &[py_str("owner_id")], &py_kw_dict(vec![])));
													} else {
														if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("guild_leave")], &py_kw_dict(vec![]))) {
															let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
															if py_truthy(&v_seen_guild_leave.get()) {
																return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("guild_leave は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
															}
															v_seen_guild_leave.set(py_bool(true));
															v_mode.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("guild_leave の有効・無効")], &py_kw_dict(vec![])), "value"))));
															if py_truthy(&py_bool(!py_in(v_mode.get(), py_set_of(vec![py_str("enabled"), py_str("disabled")])))) {
																return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("guild_leave は enabled か disabled です。誤退出を防ぐため、退出を使うBotだけenabled と明示してください。"), v_start.get()], &py_kw_dict(vec![])));
															}
															let _ = py_set_attr(v_decl.get(), "guild_leave", py_bool(py_eq(v_mode.get(), py_str("enabled"))));
														} else {
															if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("speech")], &py_kw_dict(vec![]))) {
																let _ = py_call(py_get_attr(v_self.get(), "_parse_speech_settings"), &[v_decl.get(), v_start.get()], &py_kw_dict(vec![]));
															} else {
																if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("execution_log")], &py_kw_dict(vec![]))) {
																	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
																	v_mode.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("execution_log の有効・無効")], &py_kw_dict(vec![])), "value"))));
																	if py_truthy(&py_bool(!py_in(v_mode.get(), py_set_of(vec![py_str("enabled"), py_str("disabled")])))) {
																		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("execution_log は enabled か disabled です。実行ログは明示opt-inのため、必要なBotだけenabled と書いてください。"), v_start.get()], &py_kw_dict(vec![])));
																	}
																	let _ = py_set_attr(v_decl.get(), "execution_log", py_bool(py_eq(v_mode.get(), py_str("enabled"))));
																} else {
																	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("external_commands")], &py_kw_dict(vec![]))) {
																		let _ = py_call(py_get_attr(v_self.get(), "_parse_external_commands"), &[v_decl.get(), v_start.get()], &py_kw_dict(vec![]));
																	} else {
																		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("owner_env")], &py_kw_dict(vec![]))) {
																			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
																			if py_truthy(&py_get_attr(v_decl.get(), "owner_env")) {
																				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("owner_env は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
																			}
																			let _ = py_set_attr(v_decl.get(), "owner_env", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("owner_env")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
																		} else {
																			v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
																			v_suggestion.set(py_str(""));
																			if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT")))) {
																				v_suggestion.set(fn_errors_suggestion_suffix(py_nil(), &[py_string(py_str_of(py_get_attr(v_token.get(), "value"))), G_PARSER_BOT_SETTING_NAMES.with(|c| c.borrow().clone())], &py_kw_dict(vec![])));
																			}
																			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_str("bot 宣言の中には intents、prefix、presence、voice_recording、command_sync、timezone、sharding、logging、http、reminder_restart、env、owner_id、owner_env、guild_leave、speech、execution_log、external_commands だけ書けます。"), v_suggestion.get()), v_token.get()], &py_kw_dict(vec![])));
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
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_decl.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_sharding(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_pos(pos, kw, 0, "decl", py_missing()));
	let v_start = PyCell::new(py_pos(pos, kw, 1, "start", py_missing()));
	let v_ids = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_mode = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	if py_truthy(&py_get_attr(v_decl.get(), "shard_mode")) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sharding は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
	}
	v_mode.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("sharding の方式")], &py_kw_dict(vec![])), "value"))));
	if py_truthy(&py_bool(!py_in(v_mode.get(), py_set_of(vec![py_str("auto"), py_str("manual"), py_str("off")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sharding は auto、manual、off のどれかです。"), v_start.get()], &py_kw_dict(vec![])));
	}
	let _ = py_set_attr(v_decl.get(), "shard_mode", { if py_truthy(&py_bool(py_eq(v_mode.get(), py_str("off")))) { py_str("") } else { v_mode.get() } });
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("count"), py_str("ids")]))) } }) {
		v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
		if py_truthy(&py_bool(py_eq(v_key.get(), py_str("count")))) {
			v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
			if py_truthy(&{ let tmp2 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sharding count の後ろには整数が必要です。"), v_start.get()], &py_kw_dict(vec![])));
			}
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_set_attr(v_decl.get(), "shard_count", py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
		} else {
			v_ids.set(py_list_of(vec![]));
			while py_truthy(&py_bool(true)) {
				v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
				if py_truthy(&{ let tmp3 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp3) { tmp3 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])))) } }) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("sharding ids には整数の並びが必要です。"), v_start.get()], &py_kw_dict(vec![])));
				}
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_append(v_ids.get(), py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					continue;
				}
				break;
			}
			let _ = py_set_attr(v_decl.get(), "shard_ids", v_ids.get());
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_logging(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_pos(pos, kw, 0, "decl", py_missing()));
	let v_start = PyCell::new(py_pos(pos, kw, 1, "start", py_missing()));
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("logging 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("logging 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("level")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_set_attr(v_decl.get(), "log_level", py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("logging level")], &py_kw_dict(vec![])), "value"))));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("format")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_set_attr(v_decl.get(), "log_format", py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("logging format")], &py_kw_dict(vec![])), "value"))));
			} else {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("logging の中には level と format だけ書けます。")], &py_kw_dict(vec![])));
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_http_settings(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_pos(pos, kw, 0, "decl", py_missing()));
	let v_start = PyCell::new(py_pos(pos, kw, 1, "start", py_missing()));
	let v_token = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("http 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("allow_local")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_extend(py_get_attr(v_decl.get(), "http_allow_local"), py_call(py_get_attr(v_self.get(), "_parse_string_list"), &[py_str("http allow_local")], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("allow")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_extend(py_get_attr(v_decl.get(), "http_allow_hosts"), py_call(py_get_attr(v_self.get(), "_parse_string_list"), &[py_str("http allow")], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("allow_http")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_set_attr(v_decl.get(), "http_allow_http", py_bool(true));
				} else {
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("timeout")], &py_kw_dict(vec![]))) {
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
						if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER")))) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http timeout の後ろには数値が必要です。"), v_start.get()], &py_kw_dict(vec![])));
						}
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						let _ = py_set_attr(v_decl.get(), "http_timeout", py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
					} else {
						if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("max_bytes")], &py_kw_dict(vec![]))) {
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
							if py_truthy(&{ let tmp1 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])))) } }) {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http max_bytes の後ろには整数が必要です。"), v_start.get()], &py_kw_dict(vec![])));
							}
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							let _ = py_set_attr(v_decl.get(), "http_max_bytes", py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
						} else {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("http の中には allow、allow_local、allow_http、timeout、max_bytes だけ書けます。")], &py_kw_dict(vec![])));
						}
					}
				}
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_env_settings(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_pos(pos, kw, 0, "decl", py_missing()));
	let v_start = PyCell::new(py_pos(pos, kw, 1, "start", py_missing()));
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("env 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("env 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("allow")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_extend(py_get_attr(v_decl.get(), "env_allow"), py_call(py_get_attr(v_self.get(), "_parse_string_list"), &[py_str("env allow")], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("override")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_extend(py_get_attr(v_decl.get(), "env_override"), py_call(py_get_attr(v_self.get(), "_parse_string_list"), &[py_str("env override")], &py_kw_dict(vec![])));
			} else {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("env の中には allow と override だけ書けます。")], &py_kw_dict(vec![])));
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_speech_settings(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_pos(pos, kw, 0, "decl", py_missing()));
	let v_start = PyCell::new(py_pos(pos, kw, 1, "start", py_missing()));
	let v_token = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("speech 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("speech 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("max_chars")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
			if py_truthy(&{ let tmp1 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("speech max_chars の後ろには整数が必要です。"), v_start.get()], &py_kw_dict(vec![])));
			}
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_set_attr(v_decl.get(), "speech_max_chars", py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("on_exceed")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_set_attr(v_decl.get(), "speech_on_exceed", py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("speech on_exceed")], &py_kw_dict(vec![])), "value"))));
			} else {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("speech の中には max_chars と on_exceed だけ書けます。")], &py_kw_dict(vec![])));
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_external_commands(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_pos(pos, kw, 0, "decl", py_missing()));
	let v_start = PyCell::new(py_pos(pos, kw, 1, "start", py_missing()));
	let v_allow_token = PyCell::new(py_nil());
	let v_command = PyCell::new(py_nil());
	let v_entry = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("external_commands 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("external_commands 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("allow")], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("external_commands の中には allow \"名前\" command \"実行ファイル\" の形だけ書けます。")], &py_kw_dict(vec![])));
		}
		v_allow_token.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_name.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("external_commands allow")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
		if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("command")], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("external_commands allow の後ろには command \"実行ファイル\" が必要です。"), v_allow_token.get()], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_command.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("external_commands command")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
		v_entry.set(py_call(py_module_attr("ast_nodes", "ExternalCommandDecl"), &[], &py_kw_dict(vec![py_str("name"), v_name.get(), py_str("command"), v_command.get(), py_str("line"), py_get_attr(v_allow_token.get(), "line")])));
		while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("timeout"), py_str("max_output_bytes"), py_str("max_input_bytes")]))) } }) {
			v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
			v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
			if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER")))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["external_commands ".to_string(), py_str_of(v_key.get()), " の後ろには数値が必要です。".to_string()].concat()), v_allow_token.get()], &py_kw_dict(vec![])));
			}
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			if py_truthy(&py_bool(py_eq(v_key.get(), py_str("timeout")))) {
				let _ = py_set_attr(v_entry.get(), "timeout_seconds", py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&py_bool(py_eq(v_key.get(), py_str("max_output_bytes")))) {
					let _ = py_set_attr(v_entry.get(), "max_output_bytes", py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
				} else {
					let _ = py_set_attr(v_entry.get(), "max_input_bytes", py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
				}
			}
		}
		let _ = py_append(py_get_attr(v_decl.get(), "external_commands"), v_entry.get());
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__fixed_value(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_value = PyCell::new(py_pos(pos, kw, 0, "value", py_missing()));
	let v_sign = PyCell::new(py_pos(pos, kw, 1, "sign", py_int(1)));
	let v_item = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_result = PyCell::new(py_nil());
	if py_truthy(&py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal")))) {
		if py_truthy(&py_bool(py_compare(v_sign.get(), py_int(0)) < 0)) {
			if py_truthy(&{ let tmp1 = py_unary_op("not", py_bool(py_is_instance(py_get_attr(v_value.get(), "value"), py_tuple_of(vec![py_type_value("int"), py_type_value("float")])))); if py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance(py_get_attr(v_value.get(), "value"), py_type_value("bool"))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default の - は数値にだけ付けられます。")], &py_kw_dict(vec![])));
			}
			return py_unary_op("-", py_get_attr(v_value.get(), "value"));
		}
		return py_get_attr(v_value.get(), "value");
	}
	if py_truthy(&py_bool(py_compare(v_sign.get(), py_int(0)) < 0)) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default の - は数値にだけ付けられます。")], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
		v_result.set(py_dict_of(vec![]));
		for tmp2 in py_iter(&py_get_attr(v_value.get(), "items")) {
			let tmp3 = py_unpack(tmp2, 2);
			v_key.set(tmp3[0].clone());
			v_item.set(tmp3[1].clone());
			if py_truthy(&py_bool(py_in(v_key.get(), v_result.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string(["default の辞書のキー ".to_string(), py_str_of(v_key.get()), " が重なっています。".to_string()].concat())], &py_kw_dict(vec![])));
			}
			let _ = py_set_index(v_result.get(), v_key.get(), py_call(py_get_attr(v_self.get(), "_fixed_value"), &[v_item.get()], &py_kw_dict(vec![])));
		}
		return v_result.get();
	}
	if py_truthy(&py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "ListLiteral")))) {
		return {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_item = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(v_value.get(), "items")) {
	v_item.set(tmp2);
	tmp1_out.push(py_call(py_get_attr(v_self.get(), "_fixed_value"), &[v_item.get()], &py_kw_dict(vec![])));
}
py_list_of(tmp1_out)
};
	}
	if py_truthy(&{ let tmp4 = py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Unary"))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(py_get_attr(v_value.get(), "op"), py_str("-"))) } }) {
		return py_call(py_get_attr(v_self.get(), "_fixed_value"), &[py_get_attr(v_value.get(), "operand"), py_unary_op("-", py_int(1))], &py_kw_dict(vec![]));
	}
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default には固定の値が必要です（例: default 0、default {}、default {a: 1}）。")], &py_kw_dict(vec![])));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_string_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_what = PyCell::new(py_pos(pos, kw, 0, "what", py_missing()));
	let v_values = PyCell::new(py_nil());
	v_values.set(py_list_of(vec![py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[v_what.get()], &py_kw_dict(vec![]))], &py_kw_dict(vec![]))]));
	while py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		let _ = py_append(v_values.get(), py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[v_what.get()], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
	}
	return v_values.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__expect_enum_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_what = PyCell::new(py_pos(pos, kw, 0, "what", py_missing()));
	let v_name = PyCell::new(py_nil());
	v_name.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[v_what.get()], &py_kw_dict(vec![])), "value"))));
	while py_truthy(&{ let tmp1 = py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("-")], &py_kw_dict(vec![])); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))) } }) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_name.set(py_aug_op("+=", v_name.get(), py_bin_op("+", py_str("-"), py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))))));
	}
	return v_name.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_ident_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_what = PyCell::new(py_pos(pos, kw, 0, "what", py_missing()));
	let v_values = PyCell::new(py_nil());
	v_values.set(py_list_of(vec![py_call(py_get_attr(v_self.get(), "_expect_enum_name"), &[v_what.get()], &py_kw_dict(vec![]))]));
	while py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		let _ = py_append(v_values.get(), py_call(py_get_attr(v_self.get(), "_expect_enum_name"), &[v_what.get()], &py_kw_dict(vec![])));
	}
	return v_values.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_presence_tail(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_start = PyCell::new(py_pos(pos, kw, 0, "start", py_missing()));
	let v_activity = PyCell::new(py_nil());
	let v_status = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	let v_url = PyCell::new(py_nil());
	v_status.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("プレゼンスの状態")], &py_kw_dict(vec![])), "value"))));
	v_activity.set(py_str(""));
	v_text.set(py_str(""));
	v_url.set(py_str(""));
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(v_token.get(), "value"), py_set_of(vec![py_str("playing"), py_str("streaming"), py_str("listening"), py_str("watching"), py_str("competing"), py_str("custom")]))) } }) {
		v_activity.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
		v_text.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("アクティビティの文章")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("url")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			v_url.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("url")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
		}
	}
	return py_tuple_of(vec![v_status.get(), v_activity.get(), v_text.get(), v_url.get()]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_handler(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_declared = PyCell::new(py_nil());
	let v_event_name = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_target = PyCell::new(py_nil());
	let v_target_id = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_event_name.set(py_call(py_get_attr(v_self.get(), "_expect_enum_name"), &[py_str("イベント名")], &py_kw_dict(vec![])));
	v_target_id.set(py_nil());
	if py_truthy(&py_bool(py_in(v_event_name.get(), py_set_of(vec![py_str("button"), py_str("select"), py_str("modal")])))) {
		v_target.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("部品ID")], &py_kw_dict(vec![])));
		v_target_id.set(py_string(py_str_of(py_get_attr(v_target.get(), "value"))));
	}
	v_declared.set(py_call(py_get_attr(v_self.get(), "parse_declared_block"), &[], &py_kw_dict(vec![])));
	return py_call(py_module_attr("ast_nodes", "Handler"), &[], &py_kw_dict(vec![py_str("event"), v_event_name.get(), py_str("body"), py_index(v_declared.get(), py_int(4)), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("target_id"), v_target_id.get(), py_str("permissions"), py_index(v_declared.get(), py_int(0)), py_str("bot_permissions"), py_index(v_declared.get(), py_int(1)), py_str("guild_only"), py_index(v_declared.get(), py_int(2)), py_str("bot_owner_only"), py_index(v_declared.get(), py_int(3))]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_declared_block(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_body = PyCell::new(py_nil());
	let v_bot_owner_only = PyCell::new(py_nil());
	let v_bot_permissions = PyCell::new(py_nil());
	let v_guild_only = PyCell::new(py_nil());
	let v_permissions = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("ブロック")], &py_kw_dict(vec![]));
	v_permissions.set(py_list_of(vec![]));
	v_bot_permissions.set(py_list_of(vec![]));
	v_guild_only.set(py_bool(false));
	v_bot_owner_only.set(py_bool(false));
	v_body.set(py_list_of(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ブロックが閉じていません。")], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp1 = py_unary_op("not", v_body.get()); if !py_truthy(&tmp1) { tmp1 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("permission")], &py_kw_dict(vec![])) } }) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_extend(v_permissions.get(), py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("権限名")], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&{ let tmp2 = py_unary_op("not", v_body.get()); if !py_truthy(&tmp2) { tmp2 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("bot_permission")], &py_kw_dict(vec![])) } }) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_extend(v_bot_permissions.get(), py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("権限名")], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&{ let tmp3 = py_unary_op("not", v_body.get()); if !py_truthy(&tmp3) { tmp3 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("guild_only")], &py_kw_dict(vec![])) } }) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					v_guild_only.set(py_bool(true));
				} else {
					if py_truthy(&{ let tmp4 = py_unary_op("not", v_body.get()); if !py_truthy(&tmp4) { tmp4 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("bot_owner_only")], &py_kw_dict(vec![])) } }) {
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						v_bot_owner_only.set(py_bool(true));
					} else {
						let _ = py_append(v_body.get(), py_call(py_get_attr(v_self.get(), "parse_statement"), &[], &py_kw_dict(vec![])));
					}
				}
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return py_tuple_of(vec![v_permissions.get(), v_bot_permissions.get(), v_guild_only.get(), v_bot_owner_only.get(), v_body.get()]);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_modal(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_modal = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_suggestion = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("モーダルID")], &py_kw_dict(vec![])));
	v_modal.set(py_call(py_module_attr("ast_nodes", "ModalDecl"), &[], &py_kw_dict(vec![py_str("id"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("line"), py_get_attr(v_start.get(), "line")])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("modal 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("modal 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("title")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_set_attr(v_modal.get(), "title", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("title")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("field")], &py_kw_dict(vec![]))) {
				let _ = py_append(py_get_attr(v_modal.get(), "fields"), py_call(py_get_attr(v_self.get(), "parse_modal_field"), &[], &py_kw_dict(vec![])));
			} else {
				v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
				v_suggestion.set(py_str(""));
				if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT")))) {
					v_suggestion.set(fn_errors_suggestion_suffix(py_nil(), &[py_string(py_str_of(py_get_attr(v_token.get(), "value"))), py_tuple_of(vec![py_str("title"), py_str("field")])], &py_kw_dict(vec![])));
				}
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_str("modal の中には title と field だけ書けます。"), v_suggestion.get()), v_token.get()], &py_kw_dict(vec![])));
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_modal.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_modal_field(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_field_decl = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("フィールド名")], &py_kw_dict(vec![])));
	v_field_decl.set(py_call(py_module_attr("ast_nodes", "ModalField"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("line"), py_get_attr(v_start.get(), "line")])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("field 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("field 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("label")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_set_attr(v_field_decl.get(), "label", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("label")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("description")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_set_attr(v_field_decl.get(), "description", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("description")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("type")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_set_attr(v_field_decl.get(), "kind", py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("type")], &py_kw_dict(vec![])), "value"))));
				} else {
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("style")], &py_kw_dict(vec![]))) {
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						let _ = py_set_attr(v_field_decl.get(), "style", py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("style")], &py_kw_dict(vec![])), "value"))));
					} else {
						if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("required")], &py_kw_dict(vec![]))) {
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							let _ = py_set_attr(v_field_decl.get(), "required", py_bool(true));
						} else {
							if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("placeholder")], &py_kw_dict(vec![]))) {
								let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
								let _ = py_set_attr(v_field_decl.get(), "placeholder", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("placeholder")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
							} else {
								if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("default")], &py_kw_dict(vec![]))) {
									let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
									if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("STRING")))) {
										v_token.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
										let tmp1_v_field_decl = v_field_decl.clone();
										let tmp2_v_self = v_self.clone();
										let tmp3_v_token = v_token.clone();
										let tmp4_v_field_decl = v_field_decl.clone();
										let tmp5_v_self = v_self.clone();
										let tmp6_v_token = v_token.clone();
										let (tmp7, tmp8) = py_try(
											move || -> (String, PyValue) {
	let v_field_decl = tmp1_v_field_decl;
	let v_self = tmp2_v_self;
	let v_token = tmp3_v_token;
	let _ = py_set_attr(v_field_decl.get(), "default", py_call(py_get_attr(v_self.get(), "_plain_string"), &[v_token.get()], &py_kw_dict(vec![])));
	("".to_string(), py_nil())
},
											vec![PyHandler { types: vec!["SabaError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_field_decl = tmp4_v_field_decl.clone();
	let v_self = tmp5_v_self.clone();
	let v_token = tmp6_v_token.clone();
	let v__exc = PyCell::new(v__exc);
	let _ = py_set_attr(v_field_decl.get(), "default_expr", py_call(py_get_attr(v_self.get(), "_string_template"), &[v_token.get()], &py_kw_dict(vec![])));
	("".to_string(), py_nil())
}) }],
											None);
										if tmp7 == "return" { return tmp8; }
										if tmp7 == "break" { break; }
										if tmp7 == "continue" { continue; }
										let _ = tmp8;
									} else {
										let _ = py_set_attr(v_field_decl.get(), "default_expr", py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
									}
								} else {
									if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("option")], &py_kw_dict(vec![]))) {
										let _ = py_append(py_get_attr(v_field_decl.get(), "options"), py_call(py_get_attr(v_self.get(), "_parse_select_option"), &[], &py_kw_dict(vec![])));
									} else {
										if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("channel_types")], &py_kw_dict(vec![]))) {
											let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
											let _ = py_set_attr(v_field_decl.get(), "channel_types", py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("チャンネルの種類")], &py_kw_dict(vec![])));
										} else {
											if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("extensions")], &py_kw_dict(vec![]))) {
												let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
												let _ = py_set_attr(v_field_decl.get(), "extensions", py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("拡張子")], &py_kw_dict(vec![])));
											} else {
												if py_truthy(&{ let tmp9 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp9) { tmp9 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("min_length"), py_str("max_length"), py_str("min_values"), py_str("max_values"), py_str("max_size")]))) } }) {
													v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
													v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
													if py_truthy(&{ let tmp10 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp10) { tmp10 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])))) } }) {
														return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " の後ろには整数が必要です。".to_string()].concat())], &py_kw_dict(vec![])));
													}
													let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
													let _ = py_set_attr_call(v_field_decl.get(), v_key.get(), py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
												} else {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("field の中には label、description、type、style、required、placeholder、default、option、channel_types、extensions、min_length、max_length、min_values、max_values、max_size だけ書けます。")], &py_kw_dict(vec![])));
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
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_field_decl.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__expect_string(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_what = PyCell::new(py_pos(pos, kw, 0, "what", py_missing()));
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("STRING")))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_what.get()), " の後ろには文字列が必要です。".to_string()].concat())], &py_kw_dict(vec![])));
	}
	return py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_store(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v__ = PyCell::new(py_nil());
	let v_decl = PyCell::new(py_nil());
	let v_field_decl = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_scope = PyCell::new(py_nil());
	let v_shared = PyCell::new(py_nil());
	let v_sign = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_type_token = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_shared.set(py_bool(false));
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("shared")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_shared.set(py_bool(true));
	}
	v_scope.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("store の範囲")], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_in(py_string(py_str_of(py_get_attr(v_scope.get(), "value"))), py_set_of(vec![py_str("guild"), py_str("member"), py_str("global")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("store の範囲は guild、member、global のどれかです。共有する場合は store shared member のように書いてください。"), v_scope.get()], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("shared")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_shared.set(py_bool(true));
	}
	v_decl.set(py_call(py_module_attr("ast_nodes", "StoreDecl"), &[], &py_kw_dict(vec![py_str("scope"), py_string(py_str_of(py_get_attr(v_scope.get(), "value"))), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("shared"), v_shared.get()])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("store 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("store 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("store の項目名")], &py_kw_dict(vec![])));
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str(":"), py_str("store の項目")], &py_kw_dict(vec![]));
		v_type_token.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("store の型")], &py_kw_dict(vec![])));
		v_field_decl.set(py_call(py_module_attr("ast_nodes", "StoreField"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("type_name"), py_string(py_str_of(py_get_attr(v_type_token.get(), "value"))), py_str("line"), py_get_attr(v_name.get(), "line")])));
		for tmp1 in py_iter(&py_builtin("range", &[py_int(2)], &py_kw_dict(vec![]))) {
			v__.set(tmp1);
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("shared")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_set_attr(v_field_decl.get(), "shared", py_bool(true));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("default")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					v_sign.set(py_int(1));
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("-")], &py_kw_dict(vec![]))) {
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						v_sign.set(py_unary_op("-", py_int(1)));
					}
					v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
					let _ = py_set_attr(v_field_decl.get(), "default", py_call(py_get_attr(v_self.get(), "_fixed_value"), &[v_value.get(), v_sign.get()], &py_kw_dict(vec![])));
					let _ = py_set_attr(v_field_decl.get(), "has_default", py_bool(true));
				} else {
					break;
				}
			}
		}
		let _ = py_append(py_get_attr(v_decl.get(), "fields"), v_field_decl.get());
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_decl.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_schedule(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_nil());
	let v_factors = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_seen_scope = PyCell::new(py_nil());
	let v_seen_timing = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	let v_unit = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("schedule 名")], &py_kw_dict(vec![])));
	v_decl.set(py_call(py_module_attr("ast_nodes", "ScheduleDecl"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("line"), py_get_attr(v_start.get(), "line")])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("schedule 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	v_seen_timing.set(py_bool(false));
	v_seen_scope.set(py_bool(false));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("schedule 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp1 = py_unary_op("not", py_get_attr(v_decl.get(), "body")); if !py_truthy(&tmp1) { tmp1 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("permission")], &py_kw_dict(vec![])) } }) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_extend(py_get_attr(v_decl.get(), "permissions"), py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("権限名")], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&{ let tmp2 = py_unary_op("not", py_get_attr(v_decl.get(), "body")); if !py_truthy(&tmp2) { tmp2 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("bot_permission")], &py_kw_dict(vec![])) } }) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_extend(py_get_attr(v_decl.get(), "bot_permissions"), py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("権限名")], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&{ let tmp3 = py_unary_op("not", py_get_attr(v_decl.get(), "body")); if !py_truthy(&tmp3) { tmp3 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("bot_owner_only")], &py_kw_dict(vec![])) } }) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_set_attr(v_decl.get(), "bot_owner_only", py_bool(true));
				} else {
					if py_truthy(&{ let tmp4 = py_unary_op("not", py_get_attr(v_decl.get(), "body")); if !py_truthy(&tmp4) { tmp4 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("daily")], &py_kw_dict(vec![])) } }) {
						if py_truthy(&v_seen_timing.get()) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("daily と every はどちらか1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
						}
						v_seen_timing.set(py_bool(true));
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("at")], &py_kw_dict(vec![])))) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("daily の後ろには at \"HH:MM\" が必要です。")], &py_kw_dict(vec![])));
						}
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						let _ = py_set_attr(v_decl.get(), "kind", py_str("daily"));
						let _ = py_set_attr(v_decl.get(), "time_text", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("daily at")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
						if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("timezone")], &py_kw_dict(vec![]))) {
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							let _ = py_set_attr(v_decl.get(), "timezone_name", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("timezone")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
						}
					} else {
						if py_truthy(&{ let tmp5 = py_unary_op("not", py_get_attr(v_decl.get(), "body")); if !py_truthy(&tmp5) { tmp5 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("every")], &py_kw_dict(vec![])) } }) {
							if py_truthy(&v_seen_timing.get()) {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("daily と every はどちらか1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
							}
							v_seen_timing.set(py_bool(true));
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
							if py_truthy(&{ let tmp6 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp6) { tmp6 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])))) } }) {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("every の後ろには整数が必要です。")], &py_kw_dict(vec![])));
							}
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							v_unit.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("every の単位")], &py_kw_dict(vec![])));
							v_factors.set(py_dict_of(vec![py_str("seconds"), py_int(1), py_str("minutes"), py_int(60), py_str("hours"), py_int(3600), py_str("days"), py_int(86400)]));
							if py_truthy(&py_bool(!py_in(py_string(py_str_of(py_get_attr(v_unit.get(), "value"))), v_factors.get()))) {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("every の単位は seconds、minutes、hours、days のどれかです。"), v_unit.get()], &py_kw_dict(vec![])));
							}
							let _ = py_set_attr(v_decl.get(), "kind", py_str("interval"));
							let _ = py_set_attr(v_decl.get(), "interval_seconds", py_bin_op("*", py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])), py_index(v_factors.get(), py_string(py_str_of(py_get_attr(v_unit.get(), "value"))))));
						} else {
							if py_truthy(&{ let tmp7 = py_unary_op("not", py_get_attr(v_decl.get(), "body")); if !py_truthy(&tmp7) { tmp7 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("global")], &py_kw_dict(vec![])) } }) {
								if py_truthy(&v_seen_scope.get()) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("実行範囲が重なっています。"), v_start.get()], &py_kw_dict(vec![])));
								}
								v_seen_scope.set(py_bool(true));
								let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
								let _ = py_set_attr(v_decl.get(), "per_guild", py_bool(false));
							} else {
								if py_truthy(&{ let tmp8 = py_unary_op("not", py_get_attr(v_decl.get(), "body")); if !py_truthy(&tmp8) { tmp8 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("per")], &py_kw_dict(vec![])) } }) {
									if py_truthy(&v_seen_scope.get()) {
										return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("実行範囲が重なっています。"), v_start.get()], &py_kw_dict(vec![])));
									}
									v_seen_scope.set(py_bool(true));
									let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
									if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("guild")], &py_kw_dict(vec![])))) {
										return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("per の後ろには guild が必要です。")], &py_kw_dict(vec![])));
									}
									let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
									let _ = py_set_attr(v_decl.get(), "per_guild", py_bool(true));
								} else {
									let _ = py_append(py_get_attr(v_decl.get(), "body"), py_call(py_get_attr(v_self.get(), "parse_statement"), &[], &py_kw_dict(vec![])));
								}
							}
						}
					}
				}
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	if py_truthy(&py_unary_op("not", v_seen_timing.get())) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("schedule には daily at \"HH:MM\" か every のどちらかが必要です。"), v_start.get()], &py_kw_dict(vec![])));
	}
	return v_decl.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_params(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_what = PyCell::new(py_pos(pos, kw, 0, "what", py_missing()));
	let v_param = PyCell::new(py_nil());
	let v_params = PyCell::new(py_nil());
	let v_type_name = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("("), v_what.get()], &py_kw_dict(vec![]));
	v_params.set(py_list_of(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(")")], &py_kw_dict(vec![])))) {
		while py_truthy(&py_bool(true)) {
			v_param.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("引数名")], &py_kw_dict(vec![])));
			v_type_name.set(py_str("unknown"));
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(":")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				v_type_name.set(py_call(py_get_attr(v_self.get(), "_expect_enum_name"), &[py_str("引数の型")], &py_kw_dict(vec![])));
			}
			let _ = py_append(v_params.get(), py_tuple_of(vec![py_string(py_str_of(py_get_attr(v_param.get(), "value"))), v_type_name.get()]));
			let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
				continue;
			}
			break;
		}
	}
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str(")"), v_what.get()], &py_kw_dict(vec![]));
	return v_params.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_function(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_declared = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_params = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("関数名")], &py_kw_dict(vec![])));
	v_params.set(py_call(py_get_attr(v_self.get(), "_parse_params"), &[py_str("関数宣言")], &py_kw_dict(vec![])));
	v_declared.set(py_call(py_get_attr(v_self.get(), "parse_declared_block"), &[], &py_kw_dict(vec![])));
	return py_call(py_module_attr("ast_nodes", "FunctionDecl"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("params"), v_params.get(), py_str("body"), py_index(v_declared.get(), py_int(4)), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("permissions"), py_index(v_declared.get(), py_int(0)), py_str("bot_permissions"), py_index(v_declared.get(), py_int(1)), py_str("guild_only"), py_index(v_declared.get(), py_int(2)), py_str("bot_owner_only"), py_index(v_declared.get(), py_int(3))]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_reminder(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_declared = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_params = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("reminder 名")], &py_kw_dict(vec![])));
	v_params.set(py_list_of(vec![]));
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("(")], &py_kw_dict(vec![]))) {
		v_params.set(py_call(py_get_attr(v_self.get(), "_parse_params"), &[py_str("reminder 宣言")], &py_kw_dict(vec![])));
	}
	v_declared.set(py_call(py_get_attr(v_self.get(), "parse_declared_block"), &[], &py_kw_dict(vec![])));
	return py_call(py_module_attr("ast_nodes", "ReminderDecl"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("params"), v_params.get(), py_str("body"), py_index(v_declared.get(), py_int(4)), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("permissions"), py_index(v_declared.get(), py_int(0)), py_str("bot_permissions"), py_index(v_declared.get(), py_int(1)), py_str("guild_only"), py_index(v_declared.get(), py_int(2)), py_str("bot_owner_only"), py_index(v_declared.get(), py_int(3))]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_history(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_decl = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_seen_limit = PyCell::new(py_nil());
	let v_shared = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_suggestion = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_shared.set(py_bool(false));
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("shared")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_shared.set(py_bool(true));
	}
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("履歴名")], &py_kw_dict(vec![])));
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("shared")], &py_kw_dict(vec![]))) {
		if py_truthy(&v_shared.get()) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("shared が重なっています。"), v_start.get()], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_shared.set(py_bool(true));
	}
	v_decl.set(py_call(py_module_attr("ast_nodes", "HistoryDecl"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("shared"), v_shared.get()])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("history 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	v_seen_limit.set(py_bool(false));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("history 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("shared")], &py_kw_dict(vec![]))) {
			if py_truthy(&py_get_attr(v_decl.get(), "shared")) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("shared が重なっています。"), v_start.get()], &py_kw_dict(vec![])));
			}
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_set_attr(v_decl.get(), "shared", py_bool(true));
			let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
			continue;
		}
		if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("limit")], &py_kw_dict(vec![])))) {
			v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
			v_suggestion.set(py_str(""));
			if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT")))) {
				v_suggestion.set(fn_errors_suggestion_suffix(py_nil(), &[py_string(py_str_of(py_get_attr(v_token.get(), "value"))), py_tuple_of(vec![py_str("limit"), py_str("shared")])], &py_kw_dict(vec![])));
			}
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_str("history の中には limit と shared だけ書けます。"), v_suggestion.get()), v_token.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&v_seen_limit.get()) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("limit が重なっています。"), v_start.get()], &py_kw_dict(vec![])));
		}
		v_seen_limit.set(py_bool(true));
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp1 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])))) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("limit の後ろには整数が必要です。")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		let _ = py_set_attr(v_decl.get(), "limit", py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_decl.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_command_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_what = PyCell::new(py_pos(pos, kw, 0, "what", py_missing()));
	let v_command_name = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_part = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("STRING")))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_get_attr(v_self.get(), "_plain_string"), &[v_token.get()], &py_kw_dict(vec![]));
	}
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[v_what.get()], &py_kw_dict(vec![])));
	v_command_name.set(py_string(py_str_of(py_get_attr(v_name.get(), "value"))));
	while py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("-")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_part.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_eq(py_get_attr(v_part.get(), "kind"), py_str("IDENT")))) {
			v_command_name.set(py_aug_op("+=", v_command_name.get(), py_bin_op("+", py_str("-"), py_string(py_str_of(py_get_attr(v_part.get(), "value"))))));
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		} else {
			if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_part.get(), "kind"), py_str("NUMBER"))); if !py_truthy(&tmp1) { tmp1 } else { py_is_integer(py_builtin("float", &[py_get_attr(v_part.get(), "value")], &py_kw_dict(vec![]))) } }) {
				v_command_name.set(py_aug_op("+=", v_command_name.get(), py_bin_op("+", py_str("-"), py_string(py_str_of(py_builtin("int", &[py_get_attr(v_part.get(), "value")], &py_kw_dict(vec![])))))));
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			} else {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("コマンド名の - の後ろには名前が必要です。"), v_part.get()], &py_kw_dict(vec![])));
			}
		}
	}
	return v_command_name.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_locale(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_locale = PyCell::new(py_nil());
	let v_part = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("ロケール")], &py_kw_dict(vec![])));
	v_locale.set(py_string(py_str_of(py_get_attr(v_token.get(), "value"))));
	while py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("-")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_part.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_eq(py_get_attr(v_part.get(), "kind"), py_str("IDENT")))) {
			v_locale.set(py_aug_op("+=", v_locale.get(), py_bin_op("+", py_str("-"), py_string(py_str_of(py_get_attr(v_part.get(), "value"))))));
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		} else {
			if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_part.get(), "kind"), py_str("NUMBER"))); if !py_truthy(&tmp1) { tmp1 } else { py_is_integer(py_builtin("float", &[py_get_attr(v_part.get(), "value")], &py_kw_dict(vec![]))) } }) {
				v_locale.set(py_aug_op("+=", v_locale.get(), py_bin_op("+", py_str("-"), py_string(py_str_of(py_builtin("int", &[py_get_attr(v_part.get(), "value")], &py_kw_dict(vec![])))))));
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			} else {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ロケールの - の後ろには名前が必要です。"), v_part.get()], &py_kw_dict(vec![])));
			}
		}
	}
	return v_locale.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_localization(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_target = PyCell::new(py_pos(pos, kw, 0, "target", py_missing()));
	let v_kind = PyCell::new(py_pos(pos, kw, 1, "kind", py_missing()));
	let v_locale = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_table = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_locale.set(py_call(py_get_attr(v_self.get(), "_parse_locale"), &[], &py_kw_dict(vec![])));
	v_text.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_string([py_str_of(v_kind.get()), "_localization".to_string()].concat())], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
	v_table.set(py_get_attr_call(v_target.get(), py_string([py_str_of(v_kind.get()), "_localizations".to_string()].concat()), py_nil(), false));
	if py_truthy(&py_bool(py_in(v_locale.get(), v_table.get()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_kind.get()), "_localization ".to_string(), py_str_of(v_locale.get()), " が重なっています。".to_string()].concat()), v_start.get()], &py_kw_dict(vec![])));
	}
	let _ = py_set_index(v_table.get(), v_locale.get(), v_text.get());
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_cooldown(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_target = PyCell::new(py_pos(pos, kw, 0, "target", py_missing()));
	let v_factors = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_rate = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	let v_unit = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER")))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("cooldown の後ろには数値が必要です。")], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	v_unit.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("cooldown の単位")], &py_kw_dict(vec![])), "value"))));
	v_factors.set(py_dict_of(vec![py_str("seconds"), py_int(1), py_str("minutes"), py_int(60), py_str("hours"), py_int(3600)]));
	if py_truthy(&py_bool(!py_in(v_unit.get(), v_factors.get()))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("cooldown の単位は seconds、minutes、hours のどれかです。"), v_start.get()], &py_kw_dict(vec![])));
	}
	let _ = py_set_attr(v_target.get(), "cooldown_seconds", py_bin_op("*", py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])), py_index(v_factors.get(), v_unit.get())));
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("per"), py_str("rate")]))) } }) {
		v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
		if py_truthy(&py_bool(py_eq(v_key.get(), py_str("per")))) {
			let _ = py_set_attr(v_target.get(), "cooldown_scope", py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("cooldown の範囲")], &py_kw_dict(vec![])), "value"))));
		} else {
			v_rate.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
			if py_truthy(&{ let tmp2 = py_bool(!py_eq(py_get_attr(v_rate.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp2) { tmp2 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_rate.get(), "value")], &py_kw_dict(vec![])))) } }) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("rate の後ろには整数が必要です。")], &py_kw_dict(vec![])));
			}
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_set_attr(v_target.get(), "cooldown_rate", py_builtin("int", &[py_get_attr(v_rate.get(), "value")], &py_kw_dict(vec![])));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_command_header(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_target = PyCell::new(py_pos(pos, kw, 0, "target", py_missing()));
	let v_in_group = PyCell::new(py_kw(kw, "in_group", py_bool(false)));
	let v_allow_description = PyCell::new(py_kw(kw, "allow_description", py_bool(true)));
	let v_text = PyCell::new(py_nil());
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("="), py_str("+="), py_str("-=")]))) } }) {
		return py_bool(false);
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("permission")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		let _ = py_extend(py_get_attr(v_target.get(), "permissions"), py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("権限名")], &py_kw_dict(vec![])));
		return py_bool(true);
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("bot_permission")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		let _ = py_extend(py_get_attr(v_target.get(), "bot_permissions"), py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("権限名")], &py_kw_dict(vec![])));
		return py_bool(true);
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("bot_owner_only")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		let _ = py_set_attr(v_target.get(), "bot_owner_only", py_bool(true));
		return py_bool(true);
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("guild_only")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		let _ = py_set_attr(v_target.get(), "guild_only", py_bool(true));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp2 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("description")], &py_kw_dict(vec![])); if !py_truthy(&tmp2) { tmp2 } else { v_allow_description.get() } }) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_text.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("description")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
		if py_truthy(&py_get_attr(v_target.get(), "description")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("description は1つだけ書けます。")], &py_kw_dict(vec![])));
		}
		let _ = py_set_attr(v_target.get(), "description", v_text.get());
		return py_bool(true);
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("name_localization")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "_parse_localization"), &[v_target.get(), py_str("name")], &py_kw_dict(vec![]));
		return py_bool(true);
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("description_localization")], &py_kw_dict(vec![]))) {
		if py_truthy(&py_unary_op("not", v_allow_description.get())) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ここには description_localization を書けません。")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_parse_localization"), &[v_target.get(), py_str("description")], &py_kw_dict(vec![]));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp3 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("contexts")], &py_kw_dict(vec![])); if !py_truthy(&tmp3) { tmp3 } else { py_unary_op("not", py_call(py_get_attr(v_self.get(), "_next_is_symbol"), &[py_str("=")], &py_kw_dict(vec![]))) } }) {
		if py_truthy(&v_in_group.get()) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("グループ内のコマンドには contexts を書けません。command_group へ書いてください。")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(!py_is(py_get_attr(v_target.get(), "contexts"), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("contexts は1つだけ書けます。")], &py_kw_dict(vec![])));
		}
		let _ = py_set_attr(v_target.get(), "contexts", py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("実行文脈")], &py_kw_dict(vec![])));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp4 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("installs")], &py_kw_dict(vec![])); if !py_truthy(&tmp4) { tmp4 } else { py_unary_op("not", py_call(py_get_attr(v_self.get(), "_next_is_symbol"), &[py_str("=")], &py_kw_dict(vec![]))) } }) {
		if py_truthy(&v_in_group.get()) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("グループ内のコマンドには installs を書けません。command_group へ書いてください。")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_bool(!py_is(py_get_attr(v_target.get(), "installs"), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("installs は1つだけ書けます。")], &py_kw_dict(vec![])));
		}
		let _ = py_set_attr(v_target.get(), "installs", py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("インストール種別")], &py_kw_dict(vec![])));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp5 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("guilds")], &py_kw_dict(vec![])); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("STRING"))) } }) {
		if py_truthy(&v_in_group.get()) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("グループ内のコマンドには guilds を書けません。command_group へ書いてください。")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_get_attr(v_target.get(), "guild_ids")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("guilds は1つだけ書けます。")], &py_kw_dict(vec![])));
		}
		let _ = py_set_attr(v_target.get(), "guild_ids", py_call(py_get_attr(v_self.get(), "_parse_string_list"), &[py_str("guilds")], &py_kw_dict(vec![])));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp6 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("only_in_channels")], &py_kw_dict(vec![])); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("STRING"))) } }) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_get_attr(v_target.get(), "channel_ids")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("only_in_channels は1つだけ書けます。")], &py_kw_dict(vec![])));
		}
		let _ = py_set_attr(v_target.get(), "channel_ids", py_call(py_get_attr(v_self.get(), "_parse_string_list"), &[py_str("only_in_channels")], &py_kw_dict(vec![])));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp7 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("only_in_channel_env")], &py_kw_dict(vec![])); if !py_truthy(&tmp7) { tmp7 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("STRING"))) } }) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_get_attr(v_target.get(), "channel_env")) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("only_in_channel_env は1つだけ書けます。")], &py_kw_dict(vec![])));
		}
		let _ = py_set_attr(v_target.get(), "channel_env", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("only_in_channel_env")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp8 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("cooldown")], &py_kw_dict(vec![])); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("NUMBER"))) } }) {
		if py_truthy(&py_bool(!py_is(py_get_attr(v_target.get(), "cooldown_seconds"), py_nil()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("cooldown は1つだけ書けます。")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "_parse_cooldown"), &[v_target.get()], &py_kw_dict(vec![]));
		return py_bool(true);
	}
	return py_bool(false);
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_command(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_in_group = PyCell::new(py_pos(pos, kw, 0, "in_group", py_bool(false)));
	let v_command = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_command.set(py_call(py_module_attr("ast_nodes", "Command"), &[], &py_kw_dict(vec![py_str("name"), py_call(py_get_attr(v_self.get(), "_parse_command_name"), &[py_str("コマンド名")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_start.get(), "line")])));
	let _ = py_call(py_get_attr(v_self.get(), "_parse_command_body"), &[v_command.get(), v_start.get()], &py_kw_dict(vec![py_str("in_group"), v_in_group.get()]));
	return v_command.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_command_body(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_command = PyCell::new(py_pos(pos, kw, 0, "command", py_missing()));
	let v_start = PyCell::new(py_pos(pos, kw, 1, "start", py_missing()));
	let v_in_group = PyCell::new(py_kw(kw, "in_group", py_bool(false)));
	let v_allow_options = PyCell::new(py_kw(kw, "allow_options", py_bool(true)));
	let v_allow_description = PyCell::new(py_kw(kw, "allow_description", py_bool(true)));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("command 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("command 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&{ let tmp1 = py_unary_op("not", py_get_attr(v_command.get(), "body")); if !py_truthy(&tmp1) { tmp1 } else { py_call(py_get_attr(v_self.get(), "_parse_command_header"), &[v_command.get()], &py_kw_dict(vec![py_str("in_group"), v_in_group.get(), py_str("allow_description"), v_allow_description.get()])) } }) {
		} else {
			if py_truthy(&{ let tmp2 = py_unary_op("not", py_get_attr(v_command.get(), "body")); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("option")], &py_kw_dict(vec![])); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = v_allow_options.get(); if !py_truthy(&tmp4) { tmp4 } else { py_unary_op("not", { let tmp5 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("="), py_str("+="), py_str("-=")]))) } }) } } } } } }) {
				let _ = py_append(py_get_attr(v_command.get(), "options"), py_call(py_get_attr(v_self.get(), "parse_option"), &[], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&{ let tmp6 = py_unary_op("not", py_get_attr(v_command.get(), "body")); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("prefix"))); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("aliases")], &py_kw_dict(vec![])); if !py_truthy(&tmp8) { tmp8 } else { py_unary_op("not", py_call(py_get_attr(v_self.get(), "_next_is_symbol"), &[py_str("=")], &py_kw_dict(vec![]))) } } } } } }) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					while py_truthy(&py_bool(true)) {
						let _ = py_append(py_get_attr(v_command.get(), "aliases"), py_call(py_get_attr(v_self.get(), "_parse_command_name"), &[py_str("別名")], &py_kw_dict(vec![])));
						if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							continue;
						}
						break;
					}
				} else {
					if py_truthy(&{ let tmp9 = py_unary_op("not", py_get_attr(v_command.get(), "body")); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_bool(py_eq(py_get_attr(v_command.get(), "kind"), py_str("prefix"))); if !py_truthy(&tmp10) { tmp10 } else { { let tmp11 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("prefix")], &py_kw_dict(vec![])); if !py_truthy(&tmp11) { tmp11 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("STRING"))) } } } } } }) {
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						if py_truthy(&py_bool(!py_is(py_get_attr(v_command.get(), "prefix"), py_nil()))) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("prefix は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
						}
						let _ = py_set_attr(v_command.get(), "prefix", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("prefix")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
					} else {
						if py_truthy(&{ let tmp12 = py_unary_op("not", py_get_attr(v_command.get(), "body")); if !py_truthy(&tmp12) { tmp12 } else { { let tmp13 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("option")], &py_kw_dict(vec![])); if !py_truthy(&tmp13) { tmp13 } else { py_unary_op("not", { let tmp14 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp14) { tmp14 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("="), py_str("+="), py_str("-=")]))) } }) } } } }) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ここには option を書けません。"), v_start.get()], &py_kw_dict(vec![])));
						} else {
							if py_truthy(&{ let tmp15 = py_unary_op("not", py_get_attr(v_command.get(), "body")); if !py_truthy(&tmp15) { tmp15 } else { { let tmp16 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("description")], &py_kw_dict(vec![])); if !py_truthy(&tmp16) { tmp16 } else { py_unary_op("not", { let tmp17 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp17) { tmp17 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("="), py_str("+="), py_str("-=")]))) } }) } } } }) {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ここには description を書けません。"), v_start.get()], &py_kw_dict(vec![])));
							} else {
								let _ = py_append(py_get_attr(v_command.get(), "body"), py_call(py_get_attr(v_self.get(), "parse_statement"), &[], &py_kw_dict(vec![])));
							}
						}
					}
				}
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_command_group(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_depth = PyCell::new(py_pos(pos, kw, 0, "depth", py_int(1)));
	let v_group = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_group.set(py_call(py_module_attr("ast_nodes", "CommandGroup"), &[], &py_kw_dict(vec![py_str("name"), py_call(py_get_attr(v_self.get(), "_parse_command_name"), &[py_str("グループ名")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_start.get(), "line")])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("command_group 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("command_group 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("command")], &py_kw_dict(vec![]))) {
			let _ = py_append(py_get_attr(v_group.get(), "commands"), py_call(py_get_attr(v_self.get(), "parse_command"), &[], &py_kw_dict(vec![py_str("in_group"), py_bool(true)])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("command_group")], &py_kw_dict(vec![]))) {
				if py_truthy(&py_bool(py_compare(v_depth.get(), py_int(2)) >= 0)) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("command_group は2階層までです（例: /config admin reset）。"), v_start.get()], &py_kw_dict(vec![])));
				}
				let _ = py_append(py_get_attr(v_group.get(), "groups"), py_call(py_get_attr(v_self.get(), "parse_command_group"), &[], &py_kw_dict(vec![py_str("depth"), py_bin_op("+", v_depth.get(), py_int(1))])));
			} else {
				if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_parse_command_header"), &[v_group.get()], &py_kw_dict(vec![py_str("in_group"), py_bool(py_compare(v_depth.get(), py_int(1)) > 0)])))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("command_group の中には description、permission、bot_permission、bot_owner_only、guild_only、contexts、installs、guilds、cooldown、only_in_channels、only_in_channel_env、command、command_group だけ書けます。")], &py_kw_dict(vec![])));
				}
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_group.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_context_menu(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_command = PyCell::new(py_nil());
	let v_kind = PyCell::new(py_nil());
	let v_kind_token = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_kind_token.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("context_menu の種類")], &py_kw_dict(vec![])));
	v_kind.set(py_string(py_str_of(py_get_attr(v_kind_token.get(), "value"))));
	if py_truthy(&py_bool(!py_in(v_kind.get(), py_set_of(vec![py_str("user"), py_str("message")])))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("context_menu の種類は user か message です。"), v_kind_token.get()], &py_kw_dict(vec![])));
	}
	v_name.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("context_menu 名")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
	v_command.set(py_call(py_module_attr("ast_nodes", "Command"), &[], &py_kw_dict(vec![py_str("name"), v_name.get(), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("kind"), py_string(["context_".to_string(), py_str_of(v_kind.get())].concat())])));
	let _ = py_call(py_get_attr(v_self.get(), "_parse_command_body"), &[v_command.get(), v_start.get()], &py_kw_dict(vec![py_str("allow_options"), py_bool(false), py_str("allow_description"), py_bool(false)]));
	return v_command.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_prefix_command(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_command = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_command.set(py_call(py_module_attr("ast_nodes", "Command"), &[], &py_kw_dict(vec![py_str("name"), py_call(py_get_attr(v_self.get(), "_parse_command_name"), &[py_str("コマンド名")], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("kind"), py_str("prefix")])));
	let _ = py_call(py_get_attr(v_self.get(), "_parse_command_body"), &[v_command.get(), v_start.get()], &py_kw_dict(vec![]));
	return v_command.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_option(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_key = PyCell::new(py_nil());
	let v_option = PyCell::new(py_nil());
	let v_option_name = PyCell::new(py_nil());
	let v_sign = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	let v_type_name = PyCell::new(py_nil());
	let v_type_token = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("STRING")))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_option_name.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[v_token.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_unary_op("not", py_call(py_module_attr("re", "fullmatch"), &[py_str("[A-Za-z_][A-Za-z0-9_]*"), v_option_name.get()], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("引用符で書くオプション名は、英字か _ で始まる英数字と _ だけにしてください（本文でそのまま参照するため）。"), v_token.get()], &py_kw_dict(vec![])));
		}
	} else {
		v_option_name.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("オプション名")], &py_kw_dict(vec![])), "value"))));
	}
	if py_truthy(&py_bool(py_in(v_option_name.get(), G_PARSER_OPERATOR_WORDS.with(|c| c.borrow().clone())))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_option_name.get()), " は演算子・固定値のためオプション名に使えません。".to_string()].concat()), v_token.get()], &py_kw_dict(vec![])));
	}
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str(":"), py_str("option 宣言")], &py_kw_dict(vec![]));
	v_type_token.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("オプションの型")], &py_kw_dict(vec![])));
	v_type_name.set(py_string(py_str_of(py_get_attr(v_type_token.get(), "value"))));
	while py_truthy(&{ let tmp1 = py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("-")], &py_kw_dict(vec![])); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))) } }) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_type_name.set(py_aug_op("+=", v_type_name.get(), py_bin_op("+", py_str("-"), py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))))));
	}
	v_option.set(py_call(py_module_attr("ast_nodes", "Option"), &[], &py_kw_dict(vec![py_str("name"), v_option_name.get(), py_str("type_name"), v_type_name.get(), py_str("line"), py_get_attr(v_start.get(), "line")])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("option 宣言")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("option 宣言が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("description")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_set_attr(v_option.get(), "description", py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("description")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("name_localization")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "_parse_localization"), &[v_option.get(), py_str("name")], &py_kw_dict(vec![]));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("description_localization")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "_parse_localization"), &[v_option.get(), py_str("description")], &py_kw_dict(vec![]));
				} else {
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("required")], &py_kw_dict(vec![]))) {
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						let _ = py_set_attr(v_option.get(), "required", py_bool(true));
					} else {
						if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("default")], &py_kw_dict(vec![]))) {
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							v_sign.set(py_int(1));
							if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("-")], &py_kw_dict(vec![]))) {
								let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
								v_sign.set(py_unary_op("-", py_int(1)));
							}
							v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
							if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))))) {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("default には固定の値が必要です。")], &py_kw_dict(vec![])));
							}
							let _ = py_set_attr(v_option.get(), "default", { if py_truthy(&py_bool(py_compare(v_sign.get(), py_int(0)) < 0)) { py_bin_op("*", v_sign.get(), py_get_attr(v_value.get(), "value")) } else { py_get_attr(v_value.get(), "value") } });
							let _ = py_set_attr(v_option.get(), "has_default", py_bool(true));
						} else {
							if py_truthy(&{ let tmp2 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("min")], &py_kw_dict(vec![])); if py_truthy(&tmp2) { tmp2 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("max")], &py_kw_dict(vec![])) } }) {
								v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
								v_sign.set(py_int(1));
								if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("-")], &py_kw_dict(vec![]))) {
									let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
									v_sign.set(py_unary_op("-", py_int(1)));
								}
								v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
								if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER")))) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " の後ろには数値が必要です。".to_string()].concat())], &py_kw_dict(vec![])));
								}
								let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
								if py_truthy(&py_bool(py_eq(v_key.get(), py_str("min")))) {
									let _ = py_set_attr(v_option.get(), "minimum", py_bin_op("*", v_sign.get(), py_get_attr(v_token.get(), "value")));
								} else {
									let _ = py_set_attr(v_option.get(), "maximum", py_bin_op("*", v_sign.get(), py_get_attr(v_token.get(), "value")));
								}
							} else {
								if py_truthy(&{ let tmp3 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("min_length")], &py_kw_dict(vec![])); if py_truthy(&tmp3) { tmp3 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("max_length")], &py_kw_dict(vec![])) } }) {
									v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
									v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
									if py_truthy(&{ let tmp4 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp4) { tmp4 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])))) } }) {
										return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " の後ろには整数が必要です。".to_string()].concat())], &py_kw_dict(vec![])));
									}
									let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
									let _ = py_set_attr_call(v_option.get(), v_key.get(), py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
								} else {
									if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("choices")], &py_kw_dict(vec![]))) {
										let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
										if py_truthy(&py_get_attr(v_option.get(), "choices")) {
											return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choices は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
										}
										let _ = py_set_attr(v_option.get(), "choices", py_call(py_get_attr(v_self.get(), "_parse_choices"), &[], &py_kw_dict(vec![])));
									} else {
										if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("autocomplete")], &py_kw_dict(vec![]))) {
											let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
											if py_truthy(&py_bool(!py_is(py_get_attr(v_option.get(), "autocomplete"), py_nil()))) {
												return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("autocomplete は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
											}
											let _ = py_set_attr(v_option.get(), "autocomplete", py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("候補を返す関数名")], &py_kw_dict(vec![])), "value"))));
										} else {
											if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("max_size")], &py_kw_dict(vec![]))) {
												let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
												v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
												if py_truthy(&{ let tmp5 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp5) { tmp5 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])))) } }) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("max_size の後ろには整数が必要です。")], &py_kw_dict(vec![])));
												}
												let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
												let _ = py_set_attr(v_option.get(), "max_size", py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
											} else {
												if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("extensions")], &py_kw_dict(vec![]))) {
													let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
													if py_truthy(&py_get_attr(v_option.get(), "extensions")) {
														return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("extensions は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
													}
													let _ = py_set_attr(v_option.get(), "extensions", py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("拡張子")], &py_kw_dict(vec![])));
												} else {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("option の中には description、required、default、min、max、min_length、max_length、choices、autocomplete、max_size、extensions、name_localization、description_localization だけ書けます。")], &py_kw_dict(vec![])));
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
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_option.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_choices(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_choice = PyCell::new(py_nil());
	let v_choices = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_sign = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("choices")], &py_kw_dict(vec![]));
	v_choices.set(py_list_of(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choices が閉じていません。")], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("choice")], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choices の中には choice だけ書けます。")], &py_kw_dict(vec![])));
		}
		v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_name.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[py_call(py_get_attr(v_self.get(), "_expect_string"), &[py_str("choice の表示名")], &py_kw_dict(vec![]))], &py_kw_dict(vec![])));
		v_sign.set(py_int(1));
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("-")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			v_sign.set(py_unary_op("-", py_int(1)));
		}
		v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_value.get(), py_module_attr("ast_nodes", "Literal"))))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の値には固定の値が必要です。")], &py_kw_dict(vec![])));
		}
		v_choice.set(py_call(py_module_attr("ast_nodes", "ChoiceDecl"), &[], &py_kw_dict(vec![py_str("name"), v_name.get(), py_str("value"), { if py_truthy(&py_bool(py_compare(v_sign.get(), py_int(0)) < 0)) { py_bin_op("*", v_sign.get(), py_get_attr(v_value.get(), "value")) } else { py_get_attr(v_value.get(), "value") } }, py_str("line"), py_get_attr(v_start.get(), "line")])));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("{")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
			while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
				if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("name_localization")], &py_kw_dict(vec![])))) {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("choice の中には name_localization だけ書けます。")], &py_kw_dict(vec![])));
				}
				let _ = py_call(py_get_attr(v_self.get(), "_parse_localization"), &[v_choice.get(), py_str("name")], &py_kw_dict(vec![]));
				let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
			}
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		}
		let _ = py_append(v_choices.get(), v_choice.get());
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_choices.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_allow_mentions(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("メンション種別")], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_trailing_options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_key = PyCell::new(py_nil());
	let v_options = PyCell::new(py_nil());
	v_options.set(py_dict_of(vec![]));
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("allow_mentions"), py_str("allow_mention"), py_str("reply_to"), py_str("attach"), py_str("sticker"), py_str("video"), py_str("gif"), py_str("silent")]))) } }) {
		v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"))));
		if py_truthy(&py_bool(py_eq(v_key.get(), py_str("silent")))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_set_index(v_options.get(), py_str("silent"), py_bool(true));
		} else {
			if py_truthy(&py_bool(py_eq(v_key.get(), py_str("allow_mentions")))) {
				let _ = py_extend(py_set_default(v_options.get(), py_str("allow_mentions"), py_list_of(vec![])), py_call(py_get_attr(v_self.get(), "_parse_allow_mentions"), &[], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&py_bool(py_eq(v_key.get(), py_str("allow_mention")))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_append(py_set_default(v_options.get(), py_str("allow_targets"), py_list_of(vec![])), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
				} else {
					if py_truthy(&py_bool(py_eq(v_key.get(), py_str("attach")))) {
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						let _ = py_append(py_set_default(v_options.get(), py_str("attachments"), py_list_of(vec![])), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
					} else {
						if py_truthy(&py_bool(py_eq(v_key.get(), py_str("sticker")))) {
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							let _ = py_append(py_set_default(v_options.get(), py_str("stickers"), py_list_of(vec![])), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
						} else {
							if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("video"), py_str("gif")])))) {
								let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
								let _ = py_append(py_set_default(v_options.get(), py_str("media_urls"), py_list_of(vec![])), py_tuple_of(vec![v_key.get(), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![]))]));
							} else {
								let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
								if py_truthy(&py_bool(py_in(py_str("reference"), v_options.get()))) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reply_to は1つだけ書けます。")], &py_kw_dict(vec![])));
								}
								let _ = py_set_index(v_options.get(), py_str("reference"), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
							}
						}
					}
				}
			}
		}
	}
	return v_options.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_payload(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_kind = PyCell::new(py_nil());
	let v_payload = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("返信ブロック")], &py_kw_dict(vec![])));
	v_payload.set(py_call(py_module_attr("ast_nodes", "PayloadDecl"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_start.get(), "line")])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("返信ブロックが閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("content")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			let _ = py_set_attr(v_payload.get(), "content", py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("embed")], &py_kw_dict(vec![]))) {
				let _ = py_append(py_get_attr(v_payload.get(), "embeds"), py_call(py_get_attr(v_self.get(), "parse_embed"), &[], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("buttons")], &py_kw_dict(vec![]))) {
					let _ = py_extend(py_get_attr(v_payload.get(), "buttons"), py_call(py_get_attr(v_self.get(), "parse_buttons"), &[], &py_kw_dict(vec![])));
				} else {
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("select")], &py_kw_dict(vec![]))) {
						let _ = py_append(py_get_attr(v_payload.get(), "selects"), py_call(py_get_attr(v_self.get(), "parse_select"), &[], &py_kw_dict(vec![])));
					} else {
						if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("pages")], &py_kw_dict(vec![]))) {
							let _ = py_extend(py_get_attr(v_payload.get(), "pages"), py_call(py_get_attr(v_self.get(), "parse_pages"), &[], &py_kw_dict(vec![])));
						} else {
							if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("layout")], &py_kw_dict(vec![]))) {
								if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.get(), "layout"), py_nil()))) {
									return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("layout は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
								}
								let _ = py_set_attr(v_payload.get(), "layout", py_call(py_get_attr(v_self.get(), "parse_layout"), &[], &py_kw_dict(vec![])));
							} else {
								if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("poll")], &py_kw_dict(vec![]))) {
									if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.get(), "poll"), py_nil()))) {
										return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
									}
									let _ = py_set_attr(v_payload.get(), "poll", py_call(py_get_attr(v_self.get(), "parse_poll"), &[], &py_kw_dict(vec![])));
								} else {
									if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("allow_mentions")], &py_kw_dict(vec![]))) {
										let _ = py_extend(py_get_attr(v_payload.get(), "allow_mentions"), py_call(py_get_attr(v_self.get(), "_parse_allow_mentions"), &[], &py_kw_dict(vec![])));
									} else {
										if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("allow_mention")], &py_kw_dict(vec![]))) {
											let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
											let _ = py_append(py_get_attr(v_payload.get(), "allow_targets"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
										} else {
											if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("reply_to")], &py_kw_dict(vec![]))) {
												let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
												if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.get(), "reference"), py_nil()))) {
													return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reply_to は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
												}
												let _ = py_set_attr(v_payload.get(), "reference", py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
											} else {
												if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("attach")], &py_kw_dict(vec![]))) {
													let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
													let _ = py_append(py_get_attr(v_payload.get(), "attachments"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
												} else {
													if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("sticker")], &py_kw_dict(vec![]))) {
														let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
														let _ = py_append(py_get_attr(v_payload.get(), "stickers"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
													} else {
														if py_truthy(&{ let tmp1 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("video")], &py_kw_dict(vec![])); if py_truthy(&tmp1) { tmp1 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("gif")], &py_kw_dict(vec![])) } }) {
															v_kind.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
															let _ = py_append(py_get_attr(v_payload.get(), "media_urls"), py_tuple_of(vec![v_kind.get(), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![]))]));
														} else {
															if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("clear_attachments")], &py_kw_dict(vec![]))) {
																let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
																let _ = py_set_attr(v_payload.get(), "clear_attachments", py_bool(true));
															} else {
																if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("timeout")], &py_kw_dict(vec![]))) {
																	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
																	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
																	if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER")))) {
																		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("timeout の後ろには秒数が必要です。")], &py_kw_dict(vec![])));
																	}
																	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
																	let _ = py_set_attr(v_payload.get(), "timeout", py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
																} else {
																	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("owner_only")], &py_kw_dict(vec![]))) {
																		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
																		let _ = py_set_attr(v_payload.get(), "owner_only", py_bool(true));
																	} else {
																		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("silent")], &py_kw_dict(vec![]))) {
																			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
																			let _ = py_set_attr(v_payload.get(), "silent", py_bool(true));
																		} else {
																			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("返信ブロックには content、embed、buttons、select、pages、layout、poll、attach、sticker、video、gif、clear_attachments、allow_mentions、allow_mention、reply_to、timeout、owner_only、silent だけ書けます。")], &py_kw_dict(vec![])));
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
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_payload.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_poll(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_answer_start = PyCell::new(py_nil());
	let v_emoji = PyCell::new(py_nil());
	let v_poll = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	let v_unit = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_poll.set(py_call(py_module_attr("ast_nodes", "PollDecl"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_start.get(), "line")])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("poll")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("question")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			if py_truthy(&py_bool(!py_is(py_get_attr(v_poll.get(), "question"), py_nil()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll の question は1つだけ書けます。"), v_start.get()], &py_kw_dict(vec![])));
			}
			let _ = py_set_attr(v_poll.get(), "question", py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("answer")], &py_kw_dict(vec![]))) {
				v_answer_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
				v_text.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
				v_emoji.set(py_nil());
				if py_truthy(&{ let tmp1 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("emoji")], &py_kw_dict(vec![])); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "line"), py_get_attr(v_answer_start.get(), "line"))) } }) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					v_emoji.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
				}
				let _ = py_append(py_get_attr(v_poll.get(), "answers"), py_tuple_of(vec![v_text.get(), v_emoji.get(), py_get_attr(v_answer_start.get(), "line")]));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("duration_hours")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_set_attr(v_poll.get(), "duration_hours", py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
				} else {
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("duration")], &py_kw_dict(vec![]))) {
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						let _ = py_set_attr(v_poll.get(), "duration_hours", py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
						v_unit.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("duration の単位")], &py_kw_dict(vec![])));
						if py_truthy(&py_bool(!py_in(py_string(py_str_of(py_get_attr(v_unit.get(), "value"))), py_set_of(vec![py_str("hours"), py_str("days")])))) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll の duration の単位は hours か days です。"), v_unit.get()], &py_kw_dict(vec![])));
						}
						if py_truthy(&py_bool(py_eq(py_string(py_str_of(py_get_attr(v_unit.get(), "value"))), py_str("days")))) {
							let _ = py_set_attr(v_poll.get(), "duration_hours", py_call(py_module_attr("ast_nodes", "Binary"), &[], &py_kw_dict(vec![py_str("op"), py_str("*"), py_str("left"), py_get_attr(v_poll.get(), "duration_hours"), py_str("right"), py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), py_int(24), py_str("line"), py_get_attr(v_unit.get(), "line")])), py_str("line"), py_get_attr(v_unit.get(), "line")])));
						}
					} else {
						if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("multiple")], &py_kw_dict(vec![]))) {
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							let _ = py_set_attr(v_poll.get(), "multiple", py_bool(true));
						} else {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("poll の中には question、answer、duration_hours、duration、multiple だけ書けます。")], &py_kw_dict(vec![])));
						}
					}
				}
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_poll.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_layout(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_layout = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_layout.set(py_call(py_module_attr("ast_nodes", "LayoutDecl"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_start.get(), "line")])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("layout")], &py_kw_dict(vec![]));
	let _ = py_set_attr(v_layout.get(), "items", py_call(py_get_attr(v_self.get(), "_parse_layout_items"), &[v_start.get()], &py_kw_dict(vec![py_str("top"), py_bool(true)])));
	return v_layout.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_layout_items(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_start = PyCell::new(py_pos(pos, kw, 0, "start", py_missing()));
	let v_top = PyCell::new(py_kw(kw, "top", py_bool(false)));
	let v_items = PyCell::new(py_nil());
	v_items.set(py_list_of(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("layout が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		let _ = py_append(v_items.get(), py_call(py_get_attr(v_self.get(), "_parse_layout_item"), &[], &py_kw_dict(vec![])));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_items.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_layout_item(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_image = PyCell::new(py_nil());
	let v_image_start = PyCell::new(py_nil());
	let v_item = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_text_start = PyCell::new(py_nil());
	let v_thumb = PyCell::new(py_nil());
	let v_thumb_start = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("container")], &py_kw_dict(vec![]))) {
		v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_item.set(py_call(py_module_attr("ast_nodes", "LayoutItem"), &[], &py_kw_dict(vec![py_str("kind"), py_str("container"), py_str("line"), py_get_attr(v_start.get(), "line")])));
		while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("color"), py_str("spoiler")]))); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "line"), py_get_attr(v_start.get(), "line"))) } } } }) {
			v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
			if py_truthy(&py_bool(py_eq(v_key.get(), py_str("color")))) {
				let _ = py_set_index(py_get_attr(v_item.get(), "options"), py_str("color"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
			} else {
				let _ = py_set_index(py_get_attr(v_item.get(), "options"), py_str("spoiler"), py_bool(true));
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("container")], &py_kw_dict(vec![]));
		let _ = py_set_attr(v_item.get(), "children", py_call(py_get_attr(v_self.get(), "_parse_layout_items"), &[v_start.get()], &py_kw_dict(vec![])));
		return v_item.get();
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("text")], &py_kw_dict(vec![]))) {
		v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		return py_call(py_module_attr("ast_nodes", "LayoutItem"), &[], &py_kw_dict(vec![py_str("kind"), py_str("text"), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("value"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![]))]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("separator")], &py_kw_dict(vec![]))) {
		v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_item.set(py_call(py_module_attr("ast_nodes", "LayoutItem"), &[], &py_kw_dict(vec![py_str("kind"), py_str("separator"), py_str("line"), py_get_attr(v_start.get(), "line")])));
		while py_truthy(&{ let tmp3 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("large"), py_str("small"), py_str("hidden")]))) } }) {
			v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
			if py_truthy(&py_bool(py_eq(v_key.get(), py_str("hidden")))) {
				let _ = py_set_index(py_get_attr(v_item.get(), "options"), py_str("visible"), py_bool(false));
			} else {
				let _ = py_set_index(py_get_attr(v_item.get(), "options"), py_str("spacing"), v_key.get());
			}
		}
		return v_item.get();
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("section")], &py_kw_dict(vec![]))) {
		v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_item.set(py_call(py_module_attr("ast_nodes", "LayoutItem"), &[], &py_kw_dict(vec![py_str("kind"), py_str("section"), py_str("line"), py_get_attr(v_start.get(), "line")])));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("section")], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
			if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("section が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("text")], &py_kw_dict(vec![]))) {
				v_text_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
				let _ = py_append(py_get_attr(v_item.get(), "children"), py_call(py_module_attr("ast_nodes", "LayoutItem"), &[], &py_kw_dict(vec![py_str("kind"), py_str("text"), py_str("line"), py_get_attr(v_text_start.get(), "line"), py_str("value"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![]))])));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("thumbnail")], &py_kw_dict(vec![]))) {
					v_thumb_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
					if py_truthy(&py_bool(!py_is(py_get_attr(v_item.get(), "accessory"), py_nil()))) {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("section のアクセサリは1つだけです。"), v_start.get()], &py_kw_dict(vec![])));
					}
					v_thumb.set(py_call(py_module_attr("ast_nodes", "LayoutItem"), &[], &py_kw_dict(vec![py_str("kind"), py_str("thumbnail"), py_str("line"), py_get_attr(v_thumb_start.get(), "line"), py_str("value"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![]))])));
					while py_truthy(&{ let tmp4 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("description"), py_str("spoiler")]))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "line"), py_get_attr(v_thumb_start.get(), "line"))) } } } }) {
						v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
						if py_truthy(&py_bool(py_eq(v_key.get(), py_str("description")))) {
							let _ = py_set_index(py_get_attr(v_thumb.get(), "options"), py_str("description"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
						} else {
							let _ = py_set_index(py_get_attr(v_thumb.get(), "options"), py_str("spoiler"), py_bool(true));
						}
					}
					let _ = py_set_attr(v_item.get(), "accessory", v_thumb.get());
				} else {
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("button")], &py_kw_dict(vec![]))) {
						if py_truthy(&py_bool(!py_is(py_get_attr(v_item.get(), "accessory"), py_nil()))) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("section のアクセサリは1つだけです。"), v_start.get()], &py_kw_dict(vec![])));
						}
						let _ = py_set_attr(v_item.get(), "accessory", py_call(py_get_attr(v_self.get(), "_parse_button"), &[], &py_kw_dict(vec![])));
					} else {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("section の中には text、thumbnail、button だけ書けます。")], &py_kw_dict(vec![])));
					}
				}
			}
			let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return v_item.get();
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("gallery")], &py_kw_dict(vec![]))) {
		v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_item.set(py_call(py_module_attr("ast_nodes", "LayoutItem"), &[], &py_kw_dict(vec![py_str("kind"), py_str("gallery"), py_str("line"), py_get_attr(v_start.get(), "line")])));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("gallery")], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
			if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("gallery が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("image")], &py_kw_dict(vec![])))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("gallery の中には image だけ書けます。")], &py_kw_dict(vec![])));
			}
			v_image_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
			v_image.set(py_call(py_module_attr("ast_nodes", "LayoutItem"), &[], &py_kw_dict(vec![py_str("kind"), py_str("image"), py_str("line"), py_get_attr(v_image_start.get(), "line"), py_str("value"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![]))])));
			while py_truthy(&{ let tmp6 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("description"), py_str("spoiler")]))); if !py_truthy(&tmp7) { tmp7 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "line"), py_get_attr(v_image_start.get(), "line"))) } } } }) {
				v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
				if py_truthy(&py_bool(py_eq(v_key.get(), py_str("description")))) {
					let _ = py_set_index(py_get_attr(v_image.get(), "options"), py_str("description"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
				} else {
					let _ = py_set_index(py_get_attr(v_image.get(), "options"), py_str("spoiler"), py_bool(true));
				}
			}
			let _ = py_append(py_get_attr(v_item.get(), "children"), v_image.get());
			let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return v_item.get();
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("action_row")], &py_kw_dict(vec![]))) {
		v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_item.set(py_call(py_module_attr("ast_nodes", "LayoutItem"), &[], &py_kw_dict(vec![py_str("kind"), py_str("action_row"), py_str("line"), py_get_attr(v_start.get(), "line")])));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("action_row")], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
			if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("action_row が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("buttons")], &py_kw_dict(vec![]))) {
				let _ = py_extend(py_get_attr(v_item.get(), "buttons"), py_call(py_get_attr(v_self.get(), "parse_buttons"), &[], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("button")], &py_kw_dict(vec![]))) {
					let _ = py_append(py_get_attr(v_item.get(), "buttons"), py_call(py_get_attr(v_self.get(), "_parse_button"), &[], &py_kw_dict(vec![])));
				} else {
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("select")], &py_kw_dict(vec![]))) {
						let _ = py_append(py_get_attr(v_item.get(), "selects"), py_call(py_get_attr(v_self.get(), "parse_select"), &[], &py_kw_dict(vec![])));
					} else {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("action_row の中には buttons、button、select だけ書けます。")], &py_kw_dict(vec![])));
					}
				}
			}
			let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return v_item.get();
	}
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("layout の中には container、text、separator、section、gallery、action_row だけ書けます。"), v_token.get()], &py_kw_dict(vec![])));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_embed(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_embed = PyCell::new(py_nil());
	let v_field_start = PyCell::new(py_nil());
	let v_inline = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_key_token = PyCell::new(py_nil());
	let v_keys = PyCell::new(py_nil());
	let v_mod = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_embed.set(py_call(py_module_attr("ast_nodes", "EmbedDecl"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_start.get(), "line")])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("embed")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	v_keys.set(py_set_of(vec![py_str("title"), py_str("description"), py_str("color"), py_str("url"), py_str("footer"), py_str("thumbnail"), py_str("image"), py_str("author"), py_str("timestamp")]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("embed が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("field")], &py_kw_dict(vec![]))) {
			v_field_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
			v_name.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
			v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
			v_inline.set(py_bool(false));
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("inline")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				v_inline.set(py_bool(true));
			}
			let _ = py_append(py_get_attr(v_embed.get(), "fields"), py_call(py_module_attr("ast_nodes", "EmbedField"), &[], &py_kw_dict(vec![py_str("name"), v_name.get(), py_str("value"), v_value.get(), py_str("line"), py_get_attr(v_field_start.get(), "line"), py_str("inline"), v_inline.get()])));
		} else {
			if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), v_keys.get())) } }) {
				v_key_token.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
				v_key.set(py_string(py_str_of(py_get_attr(v_key_token.get(), "value"))));
				if py_truthy(&{ let tmp2 = py_bool(py_eq(v_key.get(), py_str("timestamp"))); if !py_truthy(&tmp2) { tmp2 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("now")], &py_kw_dict(vec![])) } }) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_append(py_get_attr(v_embed.get(), "items"), py_tuple_of(vec![v_key.get(), py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), py_str("now"), py_str("line"), py_get_attr(v_key_token.get(), "line")])), py_get_attr(v_key_token.get(), "line")]));
					let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
					continue;
				}
				let _ = py_append(py_get_attr(v_embed.get(), "items"), py_tuple_of(vec![v_key.get(), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])), py_get_attr(v_key_token.get(), "line")]));
				if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("author"), py_str("footer")])))) {
					while py_truthy(&{ let tmp3 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("url"), py_str("icon")]))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "line"), py_get_attr(v_key_token.get(), "line"))) } } } }) {
						v_mod.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
						if py_truthy(&{ let tmp5 = py_bool(py_eq(v_key.get(), py_str("footer"))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_eq(v_mod.get(), py_str("url"))) } }) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("footer に url は書けません。"), v_key_token.get()], &py_kw_dict(vec![])));
						}
						let _ = py_append(py_get_attr(v_embed.get(), "items"), py_tuple_of(vec![py_string([py_str_of(v_key.get()), "_".to_string(), py_str_of(v_mod.get())].concat()), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])), py_get_attr(v_key_token.get(), "line")]));
					}
				}
			} else {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("embed の中には title、description、color、url、footer、thumbnail、image、author、timestamp、field だけ書けます。")], &py_kw_dict(vec![])));
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_embed.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_button(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_button = PyCell::new(py_nil());
	let v_button_start = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	v_button_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("ボタンID")], &py_kw_dict(vec![])));
	v_button.set(py_call(py_module_attr("ast_nodes", "ButtonDecl"), &[], &py_kw_dict(vec![py_str("id"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("label"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_button_start.get(), "line")])));
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("style"), py_str("url"), py_str("emoji"), py_str("disabled"), py_str("persistent")]))) } }) {
		v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
		if py_truthy(&py_bool(py_eq(v_key.get(), py_str("style")))) {
			let _ = py_set_attr(v_button.get(), "style", py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("style")], &py_kw_dict(vec![])), "value"))));
		} else {
			if py_truthy(&py_bool(py_eq(v_key.get(), py_str("url")))) {
				let _ = py_set_attr(v_button.get(), "url", py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&py_bool(py_eq(v_key.get(), py_str("emoji")))) {
					let _ = py_set_attr(v_button.get(), "emoji", py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
				} else {
					if py_truthy(&py_bool(py_eq(v_key.get(), py_str("disabled")))) {
						let _ = py_set_attr(v_button.get(), "disabled", py_bool(true));
					} else {
						if py_truthy(&py_bool(py_eq(v_key.get(), py_str("persistent")))) {
							let _ = py_set_attr(v_button.get(), "persistent", py_bool(true));
						}
					}
				}
			}
		}
	}
	return v_button.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_buttons(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_buttons = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("buttons")], &py_kw_dict(vec![]));
	v_buttons.set(py_list_of(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("buttons が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("button")], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("buttons の中には button だけ書けます。")], &py_kw_dict(vec![])));
		}
		let _ = py_append(v_buttons.get(), py_call(py_get_attr(v_self.get(), "_parse_button"), &[], &py_kw_dict(vec![])));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_buttons.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_select_option(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_default = PyCell::new(py_nil());
	let v_description = PyCell::new(py_nil());
	let v_emoji = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_label = PyCell::new(py_nil());
	let v_option_start = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_option_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
	v_label.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
	v_description.set(py_nil());
	v_emoji.set(py_nil());
	v_default.set(py_bool(false));
	if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("STRING")))) {
		v_description.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
	}
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("emoji"), py_str("default")]))) } }) {
		v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
		if py_truthy(&py_bool(py_eq(v_key.get(), py_str("emoji")))) {
			v_emoji.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		} else {
			v_default.set(py_bool(true));
		}
	}
	return py_call(py_module_attr("ast_nodes", "SelectOptionDecl"), &[], &py_kw_dict(vec![py_str("value"), v_value.get(), py_str("label"), v_label.get(), py_str("line"), py_get_attr(v_option_start.get(), "line"), py_str("description"), v_description.get(), py_str("emoji"), v_emoji.get(), py_str("default"), v_default.get()]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_select(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_key = PyCell::new(py_nil());
	let v_kind = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_select = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_kind.set(py_str("string"));
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("user"), py_str("role"), py_str("channel"), py_str("mentionable")]))); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(!py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "value"), G_PARSER_RESERVED.with(|c| c.borrow().clone()))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(2)], &py_kw_dict(vec![])), "kind"), py_str("STRING"))) } } } } } } } }) {
		v_kind.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
	}
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("選択メニューID")], &py_kw_dict(vec![])));
	v_select.set(py_call(py_module_attr("ast_nodes", "SelectDecl"), &[], &py_kw_dict(vec![py_str("id"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("placeholder"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("kind"), v_kind.get()])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("select")], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("select が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("option")], &py_kw_dict(vec![]))) {
			let _ = py_append(py_get_attr(v_select.get(), "options"), py_call(py_get_attr(v_self.get(), "_parse_select_option"), &[], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("channel_types")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_set_attr(v_select.get(), "channel_types", py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("チャンネルの種類")], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("default")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_set_attr(v_select.get(), "default", py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
				} else {
					if py_truthy(&{ let tmp5 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("min_values")], &py_kw_dict(vec![])); if py_truthy(&tmp5) { tmp5 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("max_values")], &py_kw_dict(vec![])) } }) {
						v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
						v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
						if py_truthy(&{ let tmp6 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER"))); if py_truthy(&tmp6) { tmp6 } else { py_unary_op("not", py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])))) } }) {
							return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " の後ろには整数が必要です。".to_string()].concat())], &py_kw_dict(vec![])));
						}
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
						let _ = py_set_attr_call(v_select.get(), v_key.get(), py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_kw_dict(vec![])));
					} else {
						if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("persistent")], &py_kw_dict(vec![]))) {
							let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
							let _ = py_set_attr(v_select.get(), "persistent", py_bool(true));
						} else {
							if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("disabled")], &py_kw_dict(vec![]))) {
								let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
								let _ = py_set_attr(v_select.get(), "disabled", py_bool(true));
							} else {
								return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("select の中には option、channel_types、default、min_values、max_values、persistent、disabled だけ書けます。")], &py_kw_dict(vec![])));
							}
						}
					}
				}
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_select.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_pages(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_page = PyCell::new(py_nil());
	let v_page_start = PyCell::new(py_nil());
	let v_pages = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("pages")], &py_kw_dict(vec![]));
	v_pages.set(py_list_of(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("pages が閉じていません。"), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("page")], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("pages の中には page だけ書けます。")], &py_kw_dict(vec![])));
		}
		v_page_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_page.set(py_call(py_module_attr("ast_nodes", "PageDecl"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_page_start.get(), "line")])));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("page")], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("content")], &py_kw_dict(vec![]))) {
				let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				let _ = py_set_attr(v_page.get(), "content", py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("embed")], &py_kw_dict(vec![]))) {
					let _ = py_append(py_get_attr(v_page.get(), "embeds"), py_call(py_get_attr(v_self.get(), "parse_embed"), &[], &py_kw_dict(vec![])));
				} else {
					return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("page の中には content と embed だけ書けます。")], &py_kw_dict(vec![])));
				}
			}
			let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		let _ = py_append(v_pages.get(), v_page.get());
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_pages.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_block(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_body = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("{"), py_str("ブロック")], &py_kw_dict(vec![]));
	v_body.set(py_list_of(vec![]));
	let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	while py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ブロックが閉じていません。")], &py_kw_dict(vec![])));
		}
		let _ = py_append(v_body.get(), py_call(py_get_attr(v_self.get(), "parse_statement"), &[], &py_kw_dict(vec![])));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	}
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	return v_body.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_statement(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_body = PyCell::new(py_nil());
	let v_catch_body = PyCell::new(py_nil());
	let v_catch_name = PyCell::new(py_nil());
	let v_channel = PyCell::new(py_nil());
	let v_cls = PyCell::new(py_nil());
	let v_condition = PyCell::new(py_nil());
	let v_defaults = PyCell::new(py_nil());
	let v_else_body = PyCell::new(py_nil());
	let v_ephemeral = PyCell::new(py_nil());
	let v_expr = PyCell::new(py_nil());
	let v_finally_body = PyCell::new(py_nil());
	let v_has_catch = PyCell::new(py_nil());
	let v_iterable = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_kind = PyCell::new(py_nil());
	let v_level = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_op = PyCell::new(py_nil());
	let v_options = PyCell::new(py_nil());
	let v_saved = PyCell::new(py_nil());
	let v_suggestion = PyCell::new(py_nil());
	let v_target = PyCell::new(py_nil());
	let v_then_body = PyCell::new(py_nil());
	let v_thinking = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	let v_value_name = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(!py_in(py_get_attr(v_token.get(), "value"), G_PARSER_OPERATOR_WORDS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("="), py_str("+="), py_str("-=")]))) } } } } } }) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_op.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
		return py_call(py_module_attr("ast_nodes", "Assign"), &[], &py_kw_dict(vec![py_str("target"), py_call(py_module_attr("ast_nodes", "Var"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_token.get(), "value"))), py_str("line"), py_get_attr(v_token.get(), "line")])), py_str("value"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("op"), v_op.get()]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("let")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("変数名")], &py_kw_dict(vec![])));
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("="), py_str("let 文")], &py_kw_dict(vec![]));
		v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		return py_call(py_module_attr("ast_nodes", "Let"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("value"), v_value.get(), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("if")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_condition.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		v_then_body.set(py_call(py_get_attr(v_self.get(), "parse_block"), &[], &py_kw_dict(vec![])));
		v_else_body.set(py_list_of(vec![]));
		v_saved.set(py_get_attr(v_self.get(), "pos"));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("else")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			v_else_body.set(py_call(py_get_attr(v_self.get(), "parse_block"), &[], &py_kw_dict(vec![])));
		} else {
			let _ = py_set_attr(v_self.get(), "pos", v_saved.get());
		}
		return py_call(py_module_attr("ast_nodes", "If"), &[], &py_kw_dict(vec![py_str("condition"), v_condition.get(), py_str("then_body"), v_then_body.get(), py_str("else_body"), v_else_body.get(), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&{ let tmp4 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("reply")], &py_kw_dict(vec![])); if py_truthy(&tmp4) { tmp4 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("followup")], &py_kw_dict(vec![])) } }) {
		v_kind.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
		v_ephemeral.set(py_bool(false));
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("ephemeral")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			v_ephemeral.set(py_bool(true));
		}
		v_cls.set({ if py_truthy(&py_bool(py_eq(v_kind.get(), py_str("reply")))) { py_module_attr("ast_nodes", "Reply") } else { py_module_attr("ast_nodes", "Followup") } });
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("{")], &py_kw_dict(vec![]))) {
			return py_call(v_cls.get(), &[], &py_kw_dict(vec![py_str("value"), py_nil(), py_str("ephemeral"), v_ephemeral.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("payload"), py_call(py_get_attr(v_self.get(), "parse_payload"), &[], &py_kw_dict(vec![]))]));
		}
		v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		return py_call(v_cls.get(), &[], &py_kw_dict(vec![py_str("value"), v_value.get(), py_str("ephemeral"), v_ephemeral.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("options"), py_call(py_get_attr(v_self.get(), "_parse_trailing_options"), &[], &py_kw_dict(vec![]))]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("defer")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_ephemeral.set(py_bool(false));
		v_thinking.set(py_bool(false));
		while py_truthy(&{ let tmp5 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("ephemeral"), py_str("thinking")]))) } }) {
			v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
			if py_truthy(&py_bool(py_eq(v_key.get(), py_str("ephemeral")))) {
				v_ephemeral.set(py_bool(true));
			} else {
				v_thinking.set(py_bool(true));
			}
		}
		return py_call(py_module_attr("ast_nodes", "Defer"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_token.get(), "line"), py_str("ephemeral"), v_ephemeral.get(), py_str("thinking"), v_thinking.get()]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("send")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_channel.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("{")], &py_kw_dict(vec![]))) {
			return py_call(py_module_attr("ast_nodes", "Send"), &[], &py_kw_dict(vec![py_str("channel"), v_channel.get(), py_str("value"), py_nil(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("payload"), py_call(py_get_attr(v_self.get(), "parse_payload"), &[], &py_kw_dict(vec![]))]));
		}
		v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		return py_call(py_module_attr("ast_nodes", "Send"), &[], &py_kw_dict(vec![py_str("channel"), v_channel.get(), py_str("value"), v_value.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("options"), py_call(py_get_attr(v_self.get(), "_parse_trailing_options"), &[], &py_kw_dict(vec![]))]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("update")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("{")], &py_kw_dict(vec![]))) {
			return py_call(py_module_attr("ast_nodes", "Update"), &[], &py_kw_dict(vec![py_str("value"), py_nil(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("payload"), py_call(py_get_attr(v_self.get(), "parse_payload"), &[], &py_kw_dict(vec![]))]));
		}
		v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		return py_call(py_module_attr("ast_nodes", "Update"), &[], &py_kw_dict(vec![py_str("value"), v_value.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("options"), py_call(py_get_attr(v_self.get(), "_parse_trailing_options"), &[], &py_kw_dict(vec![]))]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("edit_message")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_target.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("{")], &py_kw_dict(vec![]))) {
			return py_call(py_module_attr("ast_nodes", "EditMessage"), &[], &py_kw_dict(vec![py_str("target"), v_target.get(), py_str("value"), py_nil(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("payload"), py_call(py_get_attr(v_self.get(), "parse_payload"), &[], &py_kw_dict(vec![]))]));
		}
		v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		return py_call(py_module_attr("ast_nodes", "EditMessage"), &[], &py_kw_dict(vec![py_str("target"), v_target.get(), py_str("value"), v_value.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("options"), py_call(py_get_attr(v_self.get(), "_parse_trailing_options"), &[], &py_kw_dict(vec![]))]));
	}
	if py_truthy(&{ let tmp6 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("typing")], &py_kw_dict(vec![])); if !py_truthy(&tmp6) { tmp6 } else { py_unary_op("not", { let tmp7 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp7) { tmp7 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("="), py_str("+="), py_str("-="), py_str("("), py_str(".")]))) } }) } }) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		if py_truthy(&{ let tmp8 = py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_set_of(vec![py_str("NEWLINE"), py_str("EOF")]))); if py_truthy(&tmp8) { tmp8 } else { { let tmp9 = py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])); if py_truthy(&tmp9) { tmp9 } else { py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(";")], &py_kw_dict(vec![])) } } } }) {
			return py_call(py_module_attr("ast_nodes", "Typing"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_token.get(), "line")]));
		}
		return py_call(py_module_attr("ast_nodes", "Typing"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_token.get(), "line"), py_str("channel"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![]))]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("purge_messages")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_channel.set(py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
		v_options.set(py_dict_of(vec![]));
		while py_truthy(&{ let tmp10 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp10) { tmp10 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("limit"), py_str("from"), py_str("contains"), py_str("reason"), py_str("before"), py_str("after")]))) } }) {
			v_key.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
			if py_truthy(&py_bool(py_in(v_key.get(), v_options.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " が重なっています。".to_string()].concat()), v_token.get()], &py_kw_dict(vec![])));
			}
			if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("contains"), py_str("reason")])))) {
				let _ = py_set_index(v_options.get(), v_key.get(), py_call(py_get_attr(v_self.get(), "parse_additive"), &[], &py_kw_dict(vec![])));
			} else {
				let _ = py_set_index(v_options.get(), v_key.get(), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
			}
		}
		return py_call(py_module_attr("ast_nodes", "PurgeMessages"), &[], &py_kw_dict(vec![py_str("channel"), v_channel.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("options"), v_options.get()]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("show_modal")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("モーダルID")], &py_kw_dict(vec![])));
		v_defaults.set(py_nil());
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("with")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			v_defaults.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		}
		return py_call(py_module_attr("ast_nodes", "ShowModal"), &[], &py_kw_dict(vec![py_str("modal_id"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("defaults"), v_defaults.get()]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("disable")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_unary_op("not", { let tmp11 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("buttons")], &py_kw_dict(vec![])); if py_truthy(&tmp11) { tmp11 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("components")], &py_kw_dict(vec![])) } })) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("disable の後ろには buttons が必要です。")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "DisableComponents"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("reset")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_target.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_target.get(), py_module_attr("ast_nodes", "Property"))))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("reset の後ろには store の項目（例: reset member_store.points）が必要です。"), v_token.get()], &py_kw_dict(vec![])));
		}
		return py_call(py_module_attr("ast_nodes", "Reset"), &[], &py_kw_dict(vec![py_str("target"), v_target.get(), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&{ let tmp12 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT"))); if !py_truthy(&tmp12) { tmp12 } else { { let tmp13 = py_bool(!py_in(py_get_attr(v_token.get(), "value"), G_PARSER_RESERVED.with(|c| c.borrow().clone()))); if py_truthy(&tmp13) { tmp13 } else { py_bool(py_in(py_get_attr(v_token.get(), "value"), py_set_of(vec![py_str("guild_store"), py_str("member_store"), py_str("global_store")]))) } } } }) {
		v_saved.set(py_get_attr(v_self.get(), "pos"));
		v_target.set(py_call(py_get_attr(v_self.get(), "parse_postfix"), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp14 = py_bool(py_is_instance(v_target.get(), py_tuple_of(vec![py_module_attr("ast_nodes", "Var"), py_module_attr("ast_nodes", "Property"), py_module_attr("ast_nodes", "Index")]))); if !py_truthy(&tmp14) { tmp14 } else { { let tmp15 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp15) { tmp15 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("="), py_str("+="), py_str("-=")]))) } } } }) {
			v_op.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
			return py_call(py_module_attr("ast_nodes", "Assign"), &[], &py_kw_dict(vec![py_str("target"), v_target.get(), py_str("value"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("op"), v_op.get()]));
		}
		let _ = py_set_attr(v_self.get(), "pos", v_saved.get());
	}
	if py_truthy(&{ let tmp16 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT"))); if !py_truthy(&tmp16) { tmp16 } else { py_bool(py_in(py_get_attr(v_token.get(), "value"), py_set_of(vec![py_str("kick"), py_str("ban"), py_str("unban"), py_str("timeout"), py_str("remove_timeout"), py_str("add_role"), py_str("remove_role"), py_str("delete_role"), py_str("delete_channel"), py_str("rename_channel"), py_str("set_topic"), py_str("pin"), py_str("unpin"), py_str("delete_message"), py_str("end_poll"), py_str("add_reaction"), py_str("remove_reaction"), py_str("clear_reactions"), py_str("send_dm"), py_str("join_voice"), py_str("leave_voice"), py_str("play"), py_str("speak"), py_str("pause_playback"), py_str("resume_playback"), py_str("stop_playback"), py_str("set_nickname"), py_str("clear_nickname"), py_str("edit_role"), py_str("rename_role"), py_str("set_role_color"), py_str("set_role_position"), py_str("edit_channel"), py_str("set_slowmode"), py_str("set_nsfw"), py_str("set_channel_category"), py_str("set_channel_position"), py_str("set_channel_overwrite"), py_str("clear_channel_overwrite"), py_str("delete_invite"), py_str("delete_webhook"), py_str("edit_webhook"), py_str("send_webhook"), py_str("set_presence"), py_str("join_thread"), py_str("leave_thread"), py_str("add_thread_member"), py_str("remove_thread_member"), py_str("archive_thread"), py_str("unarchive_thread"), py_str("lock_thread"), py_str("unlock_thread"), py_str("edit_thread"), py_str("delete_thread"), py_str("add_thread_tags"), py_str("remove_thread_tags"), py_str("set_thread_tags"), py_str("crosspost"), py_str("publish_message"), py_str("edit_stage"), py_str("end_stage"), py_str("invite_speaker"), py_str("move_to_audience"), py_str("edit_scheduled_event"), py_str("delete_scheduled_event"), py_str("start_scheduled_event"), py_str("end_scheduled_event"), py_str("cancel_scheduled_event"), py_str("edit_automod_rule"), py_str("delete_automod_rule"), py_str("edit_guild"), py_str("edit_emoji"), py_str("delete_emoji"), py_str("edit_forum_tag"), py_str("delete_forum_tag"), py_str("edit_sticker"), py_str("delete_sticker"), py_str("edit_soundboard_sound"), py_str("delete_soundboard_sound"), py_str("play_soundboard_sound"), py_str("send_soundboard_sound"), py_str("mute_member"), py_str("unmute_member"), py_str("deafen_member"), py_str("undeafen_member"), py_str("move_member"), py_str("disconnect_member"), py_str("remove_user_reaction"), py_str("clear_reaction"), py_str("edit_channel_overwrite"), py_str("sync_channel_permissions"), py_str("lock_channel"), py_str("unlock_channel"), py_str("send_sticker"), py_str("start_recording"), py_str("stop_recording"), py_str("leave_guild")]))) } }) {
		return py_call(py_get_attr(v_self.get(), "parse_action_statement"), &[], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("return")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		if py_truthy(&{ let tmp17 = py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_set_of(vec![py_str("NEWLINE"), py_str("EOF")]))); if py_truthy(&tmp17) { tmp17 } else { { let tmp18 = py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])); if py_truthy(&tmp18) { tmp18 } else { py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(";")], &py_kw_dict(vec![])) } } } }) {
			return py_call(py_module_attr("ast_nodes", "Return"), &[], &py_kw_dict(vec![py_str("value"), py_nil(), py_str("line"), py_get_attr(v_token.get(), "line")]));
		}
		return py_call(py_module_attr("ast_nodes", "Return"), &[], &py_kw_dict(vec![py_str("value"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("break")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "Break"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("continue")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "Continue"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("for")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("繰り返しの変数名")], &py_kw_dict(vec![])));
		v_value_name.set(py_nil());
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			v_value_name.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("繰り返しの変数名")], &py_kw_dict(vec![])), "value"))));
		}
		if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("in")], &py_kw_dict(vec![])))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("for の変数の後ろには in が必要です。")], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_iterable.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		v_body.set(py_call(py_get_attr(v_self.get(), "parse_block"), &[], &py_kw_dict(vec![])));
		return py_call(py_module_attr("ast_nodes", "For"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("iterable"), v_iterable.get(), py_str("body"), v_body.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("value_name"), v_value_name.get()]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("while")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_condition.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		v_body.set(py_call(py_get_attr(v_self.get(), "parse_block"), &[], &py_kw_dict(vec![])));
		return py_call(py_module_attr("ast_nodes", "While"), &[], &py_kw_dict(vec![py_str("condition"), v_condition.get(), py_str("body"), v_body.get(), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("try")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_body.set(py_call(py_get_attr(v_self.get(), "parse_block"), &[], &py_kw_dict(vec![])));
		v_catch_name.set(py_nil());
		v_catch_body.set(py_list_of(vec![]));
		v_finally_body.set(py_list_of(vec![]));
		v_has_catch.set(py_bool(false));
		v_saved.set(py_get_attr(v_self.get(), "pos"));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("catch")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			v_has_catch.set(py_bool(true));
			if py_truthy(&py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT")))) {
				v_catch_name.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("catch の変数名")], &py_kw_dict(vec![])), "value"))));
			}
			v_catch_body.set(py_call(py_get_attr(v_self.get(), "parse_block"), &[], &py_kw_dict(vec![])));
			v_saved.set(py_get_attr(v_self.get(), "pos"));
			let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		}
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("finally")], &py_kw_dict(vec![]))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			v_finally_body.set(py_call(py_get_attr(v_self.get(), "parse_block"), &[], &py_kw_dict(vec![])));
		} else {
			let _ = py_set_attr(v_self.get(), "pos", v_saved.get());
		}
		if py_truthy(&{ let tmp19 = py_unary_op("not", v_has_catch.get()); if !py_truthy(&tmp19) { tmp19 } else { py_unary_op("not", v_finally_body.get()) } }) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("try の後ろには catch か finally が必要です。"), v_token.get()], &py_kw_dict(vec![])));
		}
		return py_call(py_module_attr("ast_nodes", "Try"), &[], &py_kw_dict(vec![py_str("body"), v_body.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("catch_name"), v_catch_name.get(), py_str("catch_body"), v_catch_body.get(), py_str("finally_body"), v_finally_body.get(), py_str("has_catch"), v_has_catch.get()]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("throw")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "Throw"), &[], &py_kw_dict(vec![py_str("value"), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("remind")], &py_kw_dict(vec![]))) {
		return py_call(py_get_attr(v_self.get(), "_parse_remind"), &[v_token.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("log")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_level.set(py_str("info"));
		if py_truthy(&{ let tmp20 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp20) { tmp20 } else { { let tmp21 = py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("debug"), py_str("info"), py_str("warn"), py_str("warning"), py_str("error")]))); if !py_truthy(&tmp21) { tmp21 } else { { let tmp22 = py_bool(!py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_set_of(vec![py_str("NEWLINE"), py_str("EOF")]))); if !py_truthy(&tmp22) { tmp22 } else { py_unary_op("not", { let tmp23 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp23) { tmp23 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "_peek_at"), &[py_int(1)], &py_kw_dict(vec![])), "value"), py_set_of(vec![py_str("}"), py_str(";"), py_str("="), py_str("+="), py_str("-="), py_str("("), py_str("."), py_str("["), py_str("+"), py_str("-"), py_str("*"), py_str("/"), py_str("%"), py_str("=="), py_str("!="), py_str("<"), py_str("<="), py_str(">"), py_str(">=")]))) } }) } } } } } }) {
			v_level.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
			if py_truthy(&py_bool(py_eq(v_level.get(), py_str("warning")))) {
				v_level.set(py_str("warn"));
			}
		}
		v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		return py_call(py_module_attr("ast_nodes", "Log"), &[], &py_kw_dict(vec![py_str("value"), v_value.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("level"), v_level.get()]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("stop")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "Stop"), &[], &py_kw_dict(vec![py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&{ let tmp24 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT"))); if !py_truthy(&tmp24) { tmp24 } else { py_bool(!py_in(py_get_attr(v_token.get(), "value"), G_PARSER_RESERVED.with(|c| c.borrow().clone()))) } }) {
		v_expr.set(py_call(py_get_attr(v_self.get(), "parse_postfix"), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_is_instance(v_expr.get(), py_module_attr("ast_nodes", "Call")))) {
			return py_call(py_module_attr("ast_nodes", "ExprStmt"), &[], &py_kw_dict(vec![py_str("value"), v_expr.get(), py_str("line"), py_get_attr(v_token.get(), "line")]));
		}
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_str("文として書けるのは呼び出しだけです（例: do_thing()）。"), fn_errors_suggestion_suffix(py_nil(), &[py_string(py_str_of(py_get_attr(v_token.get(), "value"))), G_PARSER_STATEMENT_NAMES.with(|c| c.borrow().clone())], &py_kw_dict(vec![]))), v_token.get()], &py_kw_dict(vec![])));
	}
	v_suggestion.set(py_str(""));
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT")))) {
		v_suggestion.set(fn_errors_suggestion_suffix(py_nil(), &[py_string(py_str_of(py_get_attr(v_token.get(), "value"))), G_PARSER_STATEMENT_NAMES.with(|c| c.borrow().clone())], &py_kw_dict(vec![])));
	}
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_str("文の先頭では let、if、reply、followup、defer、send、update、edit_message、typing、purge_messages、show_modal、disable、log、stop、reset、return、for、while、try、throw、remind、管理操作、音声操作、呼び出し、または代入が必要です。"), v_suggestion.get()), v_token.get()], &py_kw_dict(vec![])));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_remind(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_start = PyCell::new(py_pos(pos, kw, 0, "start", py_missing()));
	let v_amount = PyCell::new(py_nil());
	let v_args = PyCell::new(py_nil());
	let v_delay = PyCell::new(py_nil());
	let v_factors = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_unit = PyCell::new(py_nil());
	let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
	v_name.set(py_call(py_get_attr(v_self.get(), "expect_new_name"), &[py_str("reminder 名")], &py_kw_dict(vec![])));
	v_args.set(py_list_of(vec![]));
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("(")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(")")], &py_kw_dict(vec![])))) {
			while py_truthy(&py_bool(true)) {
				let _ = py_append(v_args.get(), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
				let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
					continue;
				}
				break;
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str(")"), py_str("remind の引数")], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("at")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "Remind"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("args"), v_args.get(), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("at_text"), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![]))]));
	}
	if py_truthy(&{ let tmp1 = py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("in")], &py_kw_dict(vec![])); if py_truthy(&tmp1) { tmp1 } else { py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("after")], &py_kw_dict(vec![])) } }) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_amount.set(py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
		v_unit.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("remind の単位")], &py_kw_dict(vec![])));
		v_factors.set(py_dict_of(vec![py_str("seconds"), py_int(1), py_str("second"), py_int(1), py_str("minutes"), py_int(60), py_str("minute"), py_int(60), py_str("hours"), py_int(3600), py_str("hour"), py_int(3600), py_str("days"), py_int(86400), py_str("day"), py_int(86400)]));
		if py_truthy(&py_bool(!py_in(py_string(py_str_of(py_get_attr(v_unit.get(), "value"))), v_factors.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_bin_op("+", py_str("remind の単位は seconds、minutes、hours、days のどれかです。"), fn_errors_suggestion_suffix(py_nil(), &[py_string(py_str_of(py_get_attr(v_unit.get(), "value"))), v_factors.get()], &py_kw_dict(vec![]))), v_unit.get()], &py_kw_dict(vec![])));
		}
		v_delay.set(py_call(py_module_attr("ast_nodes", "Binary"), &[], &py_kw_dict(vec![py_str("op"), py_str("*"), py_str("left"), v_amount.get(), py_str("right"), py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), py_index(v_factors.get(), py_string(py_str_of(py_get_attr(v_unit.get(), "value")))), py_str("line"), py_get_attr(v_unit.get(), "line")])), py_str("line"), py_get_attr(v_start.get(), "line")])));
		return py_call(py_module_attr("ast_nodes", "Remind"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("args"), v_args.get(), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("delay_seconds"), v_delay.get()]));
	}
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("remind の後ろには in 数値 単位 か at 日時が必要です（例: remind water in 10 minutes）。"), v_start.get()], &py_kw_dict(vec![])));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_action_statement(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_activity = PyCell::new(py_nil());
	let v_aliases = PyCell::new(py_nil());
	let v_args = PyCell::new(py_nil());
	let v_arity = PyCell::new(py_nil());
	let v_dot = PyCell::new(py_nil());
	let v_index = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_key_token = PyCell::new(py_nil());
	let v_kind = PyCell::new(py_nil());
	let v_modifiers = PyCell::new(py_nil());
	let v_option_key = PyCell::new(py_nil());
	let v_options = PyCell::new(py_nil());
	let v_payload = PyCell::new(py_nil());
	let v_prop = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_status = PyCell::new(py_nil());
	let v_target = PyCell::new(py_nil());
	let v_target_kind = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	let v_unary_first = PyCell::new(py_nil());
	v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_kind.set(py_string(py_str_of(py_get_attr(v_start.get(), "value"))));
	v_args.set(py_list_of(vec![]));
	v_options.set(py_dict_of(vec![]));
	v_payload.set(py_nil());
	if py_truthy(&py_bool(py_eq(v_kind.get(), py_str("set_presence")))) {
		v_status.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("プレゼンスの状態")], &py_kw_dict(vec![])), "value"))));
		let _ = py_append(v_args.get(), py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), v_status.get(), py_str("line"), py_get_attr(v_start.get(), "line")])));
		v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(v_token.get(), "value"), py_set_of(vec![py_str("playing"), py_str("streaming"), py_str("listening"), py_str("watching"), py_str("competing"), py_str("custom"), py_str("none")]))) } }) {
			v_activity.set(py_string(py_str_of(py_get_attr(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])), "value"))));
			let _ = py_append(v_args.get(), py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), v_activity.get(), py_str("line"), py_get_attr(v_start.get(), "line")])));
			if py_truthy(&py_bool(!py_eq(v_activity.get(), py_str("none")))) {
				let _ = py_append(v_args.get(), py_call(py_get_attr(v_self.get(), "parse_additive"), &[], &py_kw_dict(vec![])));
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("url")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_set_index(v_options.get(), py_str("url"), py_call(py_get_attr(v_self.get(), "parse_additive"), &[], &py_kw_dict(vec![])));
				}
			}
		}
		return py_call(py_module_attr("ast_nodes", "ActionStmt"), &[], &py_kw_dict(vec![py_str("kind"), v_kind.get(), py_str("args"), v_args.get(), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("options"), v_options.get()]));
	}
	v_arity.set(py_index(py_dict_of(vec![py_str("kick"), py_int(1), py_str("ban"), py_int(1), py_str("unban"), py_int(1), py_str("timeout"), py_int(1), py_str("remove_timeout"), py_int(1), py_str("add_role"), py_int(2), py_str("remove_role"), py_int(2), py_str("delete_role"), py_int(1), py_str("delete_channel"), py_int(1), py_str("rename_channel"), py_int(2), py_str("set_topic"), py_int(2), py_str("pin"), py_int(1), py_str("unpin"), py_int(1), py_str("delete_message"), py_int(1), py_str("end_poll"), py_int(1), py_str("add_reaction"), py_int(2), py_str("remove_reaction"), py_int(2), py_str("clear_reactions"), py_int(1), py_str("send_dm"), py_int(1), py_str("join_voice"), py_int(1), py_str("leave_voice"), py_int(0), py_str("play"), py_int(1), py_str("speak"), py_int(1), py_str("pause_playback"), py_int(0), py_str("resume_playback"), py_int(0), py_str("stop_playback"), py_int(0), py_str("set_nickname"), py_int(2), py_str("clear_nickname"), py_int(1), py_str("edit_role"), py_int(1), py_str("rename_role"), py_int(2), py_str("set_role_color"), py_int(2), py_str("set_role_position"), py_int(2), py_str("edit_channel"), py_int(1), py_str("set_slowmode"), py_int(2), py_str("set_nsfw"), py_int(2), py_str("set_channel_category"), py_int(2), py_str("set_channel_position"), py_int(2), py_str("set_channel_overwrite"), py_int(2), py_str("clear_channel_overwrite"), py_int(2), py_str("delete_invite"), py_int(1), py_str("delete_webhook"), py_int(1), py_str("edit_webhook"), py_int(1), py_str("send_webhook"), py_int(1), py_str("join_thread"), py_int(1), py_str("leave_thread"), py_int(1), py_str("add_thread_member"), py_int(2), py_str("remove_thread_member"), py_int(2), py_str("archive_thread"), py_int(1), py_str("unarchive_thread"), py_int(1), py_str("lock_thread"), py_int(1), py_str("unlock_thread"), py_int(1), py_str("edit_thread"), py_int(1), py_str("delete_thread"), py_int(1), py_str("add_thread_tags"), py_int(2), py_str("remove_thread_tags"), py_int(2), py_str("set_thread_tags"), py_int(2), py_str("crosspost"), py_int(1), py_str("publish_message"), py_int(1), py_str("edit_stage"), py_int(1), py_str("end_stage"), py_int(1), py_str("invite_speaker"), py_int(1), py_str("move_to_audience"), py_int(1), py_str("edit_scheduled_event"), py_int(1), py_str("delete_scheduled_event"), py_int(1), py_str("start_scheduled_event"), py_int(1), py_str("end_scheduled_event"), py_int(1), py_str("cancel_scheduled_event"), py_int(1), py_str("edit_automod_rule"), py_int(1), py_str("delete_automod_rule"), py_int(1), py_str("edit_guild"), py_int(1), py_str("edit_emoji"), py_int(1), py_str("delete_emoji"), py_int(1), py_str("edit_forum_tag"), py_int(1), py_str("delete_forum_tag"), py_int(1), py_str("edit_sticker"), py_int(1), py_str("delete_sticker"), py_int(1), py_str("edit_soundboard_sound"), py_int(1), py_str("delete_soundboard_sound"), py_int(1), py_str("play_soundboard_sound"), py_int(2), py_str("send_soundboard_sound"), py_int(2), py_str("mute_member"), py_int(1), py_str("unmute_member"), py_int(1), py_str("deafen_member"), py_int(1), py_str("undeafen_member"), py_int(1), py_str("move_member"), py_int(2), py_str("disconnect_member"), py_int(1), py_str("remove_user_reaction"), py_int(3), py_str("clear_reaction"), py_int(2), py_str("edit_channel_overwrite"), py_int(2), py_str("sync_channel_permissions"), py_int(1), py_str("lock_channel"), py_int(1), py_str("unlock_channel"), py_int(1), py_str("send_sticker"), py_int(2), py_str("start_recording"), py_int(0), py_str("stop_recording"), py_int(0), py_str("leave_guild"), py_int(1)]), v_kind.get()));
	v_unary_first.set(py_bool(py_in(v_kind.get(), py_set_of(vec![py_str("edit_role"), py_str("edit_channel"), py_str("edit_webhook"), py_str("set_channel_overwrite"), py_str("clear_channel_overwrite"), py_str("edit_thread"), py_str("edit_stage"), py_str("edit_scheduled_event"), py_str("edit_automod_rule"), py_str("edit_guild"), py_str("edit_emoji"), py_str("edit_sticker"), py_str("edit_soundboard_sound"), py_str("edit_forum_tag"), py_str("add_thread_member"), py_str("remove_thread_member"), py_str("add_thread_tags"), py_str("remove_thread_tags"), py_str("set_thread_tags"), py_str("play_soundboard_sound"), py_str("send_soundboard_sound"), py_str("edit_channel_overwrite"), py_str("send_sticker"), py_str("move_member")]))));
	for tmp2 in py_iter(&py_builtin("range", &[v_arity.get()], &py_kw_dict(vec![]))) {
		v_index.set(tmp2);
		if py_truthy(&{ let tmp3 = py_bool(py_in(v_kind.get(), py_set_of(vec![py_str("add_thread_tags"), py_str("remove_thread_tags"), py_str("set_thread_tags")]))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_eq(v_index.get(), py_int(0))) } }) {
			v_target.set(py_call(py_get_attr(v_self.get(), "parse_primary"), &[], &py_kw_dict(vec![])));
			while py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(".")], &py_kw_dict(vec![]))) {
				v_dot.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
				v_prop.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("プロパティ名")], &py_kw_dict(vec![])));
				v_target.set(py_call(py_module_attr("ast_nodes", "Property"), &[], &py_kw_dict(vec![py_str("target"), v_target.get(), py_str("name"), py_string(py_str_of(py_get_attr(v_prop.get(), "value"))), py_str("line"), py_get_attr(v_dot.get(), "line")])));
			}
			let _ = py_append(v_args.get(), v_target.get());
		} else {
			if py_truthy(&{ let tmp4 = v_unary_first.get(); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_compare(v_index.get(), py_int(2)) < 0) } }) {
				let _ = py_append(v_args.get(), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
			} else {
				let _ = py_append(v_args.get(), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
			}
		}
	}
	if py_truthy(&{ let tmp5 = py_bool(py_in(v_kind.get(), py_set_of(vec![py_str("send_dm"), py_str("send_webhook")]))); if !py_truthy(&tmp5) { tmp5 } else { py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("{")], &py_kw_dict(vec![])) } }) {
		v_payload.set(py_call(py_get_attr(v_self.get(), "parse_payload"), &[], &py_kw_dict(vec![])));
	} else {
		if py_truthy(&py_bool(py_in(v_kind.get(), py_set_of(vec![py_str("send_dm"), py_str("send_webhook")])))) {
			let _ = py_append(v_args.get(), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
			let _ = py_update(v_options.get(), py_call(py_get_attr(v_self.get(), "_parse_trailing_options"), &[], &py_kw_dict(vec![])));
		}
	}
	v_modifiers.set(py_set_of(vec![py_str("reason"), py_str("delete_days"), py_str("minutes"), py_str("hours"), py_str("days"), py_str("volume"), py_str("rate"), py_str("speaker"), py_str("loop"), py_str("delay"), py_str("name"), py_str("color"), py_str("position"), py_str("hoist"), py_str("mentionable"), py_str("permissions"), py_str("category"), py_str("topic"), py_str("slowmode"), py_str("nsfw"), py_str("allow"), py_str("deny"), py_str("username"), py_str("avatar_url"), py_str("archived"), py_str("locked"), py_str("invitable"), py_str("pinned"), py_str("auto_archive_minutes"), py_str("tags"), py_str("description"), py_str("location"), py_str("channel"), py_str("start_at"), py_str("end_at"), py_str("entity_type"), py_str("privacy"), py_str("enabled"), py_str("keywords"), py_str("regex_patterns"), py_str("presets"), py_str("allow_list"), py_str("mention_limit"), py_str("mention_raid_protection"), py_str("actions"), py_str("alert_channel"), py_str("timeout_minutes"), py_str("custom_message"), py_str("exempt_roles"), py_str("exempt_channels"), py_str("event_type"), py_str("trigger_type"), py_str("icon"), py_str("banner"), py_str("afk_channel"), py_str("afk_timeout"), py_str("system_channel"), py_str("rules_channel"), py_str("public_updates_channel"), py_str("preferred_locale"), py_str("verification_level"), py_str("default_notifications"), py_str("explicit_content_filter"), py_str("premium_progress_bar"), py_str("clear_icon"), py_str("clear_banner"), py_str("image"), py_str("clear_image"), py_str("splash"), py_str("discovery_splash"), py_str("clear_splash"), py_str("clear_discovery_splash"), py_str("system_channel_flags"), py_str("default_sort_order"), py_str("default_layout"), py_str("require_tag"), py_str("default_thread_slowmode"), py_str("default_reaction_emoji"), py_str("moderated"), py_str("roles"), py_str("emoji"), py_str("volume"), py_str("listen"), py_str("consent_notice"), py_str("notice_channel"), py_str("max_seconds"), py_str("language"), py_str("transcribe"), py_str("keep_recording"), py_str("neutral"), py_str("silent")]));
	while py_truthy(&{ let tmp6 = py_bool(py_eq(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("IDENT"))); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_in(py_get_attr(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])), "value"), v_modifiers.get())) } }) {
		v_key_token.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_key.set(py_string(py_str_of(py_get_attr(v_key_token.get(), "value"))));
		if py_truthy(&py_bool(py_in(v_key.get(), v_options.get()))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_key.get()), " が重なっています。".to_string()].concat()), v_start.get()], &py_kw_dict(vec![])));
		}
		if py_truthy(&py_bool(py_eq(v_key.get(), py_str("silent")))) {
			let _ = py_set_index(v_options.get(), v_key.get(), py_bool(true));
		} else {
			if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("loop"), py_str("clear_icon"), py_str("clear_banner"), py_str("clear_image"), py_str("clear_splash"), py_str("clear_discovery_splash"), py_str("listen"), py_str("transcribe"), py_str("keep_recording")])))) {
				let _ = py_set_index(v_options.get(), v_key.get(), py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), py_bool(true), py_str("line"), py_get_attr(v_key_token.get(), "line")])));
			} else {
				if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("permissions"), py_str("allow"), py_str("deny"), py_str("neutral")])))) {
					let _ = py_set_index(v_options.get(), v_key.get(), py_call(py_get_attr(v_self.get(), "_parse_permission_list"), &[v_key_token.get()], &py_kw_dict(vec![])));
				} else {
					if py_truthy(&py_bool(py_in(v_key.get(), py_set_of(vec![py_str("category"), py_str("position"), py_str("slowmode"), py_str("hoist"), py_str("mentionable"), py_str("nsfw"), py_str("archived"), py_str("locked"), py_str("invitable"), py_str("pinned"), py_str("auto_archive_minutes"), py_str("tags"), py_str("channel"), py_str("enabled"), py_str("keywords"), py_str("regex_patterns"), py_str("presets"), py_str("allow_list"), py_str("mention_limit"), py_str("mention_raid_protection"), py_str("actions"), py_str("alert_channel"), py_str("timeout_minutes"), py_str("exempt_roles"), py_str("exempt_channels"), py_str("afk_channel"), py_str("afk_timeout"), py_str("system_channel"), py_str("rules_channel"), py_str("public_updates_channel"), py_str("premium_progress_bar"), py_str("roles"), py_str("volume"), py_str("notice_channel"), py_str("max_seconds"), py_str("system_channel_flags"), py_str("require_tag"), py_str("default_thread_slowmode"), py_str("moderated")])))) {
						let _ = py_set_index(v_options.get(), v_key.get(), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
					} else {
						let _ = py_set_index(v_options.get(), v_key.get(), py_call(py_get_attr(v_self.get(), "parse_additive"), &[], &py_kw_dict(vec![])));
					}
				}
			}
		}
	}
	v_aliases.set(py_dict_of(vec![py_str("clear_nickname"), py_tuple_of(vec![py_str("set_nickname"), py_nil()]), py_str("rename_role"), py_tuple_of(vec![py_str("edit_role"), py_str("name")]), py_str("set_role_color"), py_tuple_of(vec![py_str("edit_role"), py_str("color")]), py_str("set_role_position"), py_tuple_of(vec![py_str("edit_role"), py_str("position")]), py_str("set_slowmode"), py_tuple_of(vec![py_str("edit_channel"), py_str("slowmode")]), py_str("set_nsfw"), py_tuple_of(vec![py_str("edit_channel"), py_str("nsfw")]), py_str("set_channel_category"), py_tuple_of(vec![py_str("edit_channel"), py_str("category")]), py_str("set_channel_position"), py_tuple_of(vec![py_str("edit_channel"), py_str("position")]), py_str("publish_message"), py_tuple_of(vec![py_str("crosspost"), py_nil()]), py_str("send_soundboard_sound"), py_tuple_of(vec![py_str("play_soundboard_sound"), py_nil()])]));
	if py_truthy(&py_bool(py_in(v_kind.get(), v_aliases.get()))) {
		let tmp7 = py_unpack(py_index(v_aliases.get(), v_kind.get()), 2);
		v_target_kind.set(tmp7[0].clone());
		v_option_key.set(tmp7[1].clone());
		if py_truthy(&py_bool(py_is(v_option_key.get(), py_nil()))) {
			if py_truthy(&py_bool(py_eq(v_kind.get(), py_str("clear_nickname")))) {
				let _ = py_append(v_args.get(), py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), py_str(""), py_str("line"), py_get_attr(v_start.get(), "line")])));
			}
		} else {
			if py_truthy(&py_bool(py_in(v_option_key.get(), v_options.get()))) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(v_option_key.get()), " が重なっています。".to_string()].concat()), v_start.get()], &py_kw_dict(vec![])));
			}
			let _ = py_set_index(v_options.get(), v_option_key.get(), py_pop(v_args.get(), 0, py_nil(), py_nil()));
		}
		v_kind.set(v_target_kind.get());
	}
	return py_call(py_module_attr("ast_nodes", "ActionStmt"), &[], &py_kw_dict(vec![py_str("kind"), v_kind.get(), py_str("args"), v_args.get(), py_str("line"), py_get_attr(v_start.get(), "line"), py_str("options"), v_options.get(), py_str("payload"), v_payload.get()]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_permission_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_start = PyCell::new(py_pos(pos, kw, 0, "start", py_missing()));
	let v_names = PyCell::new(py_nil());
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("[")], &py_kw_dict(vec![]))) {
		return py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![]));
	}
	v_names.set(py_call(py_get_attr(v_self.get(), "_parse_ident_list"), &[py_str("権限名")], &py_kw_dict(vec![])));
	return py_call(py_module_attr("ast_nodes", "ListLiteral"), &[], &py_kw_dict(vec![py_str("items"), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_name = PyCell::new(py_nil());
for tmp2 in py_iter(&v_names.get()) {
	v_name.set(tmp2);
	tmp1_out.push(py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), v_name.get(), py_str("line"), py_get_attr(v_start.get(), "line")])));
}
py_list_of(tmp1_out)
}, py_str("line"), py_get_attr(v_start.get(), "line")]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_expression(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	return py_call(py_get_attr(v_self.get(), "parse_or"), &[], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_or(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_left = PyCell::new(py_nil());
	let v_op = PyCell::new(py_nil());
	let v_right = PyCell::new(py_nil());
	v_left.set(py_call(py_get_attr(v_self.get(), "parse_and"), &[], &py_kw_dict(vec![])));
	while py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("or")], &py_kw_dict(vec![]))) {
		v_op.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_right.set(py_call(py_get_attr(v_self.get(), "parse_and"), &[], &py_kw_dict(vec![])));
		v_left.set(py_call(py_module_attr("ast_nodes", "Binary"), &[], &py_kw_dict(vec![py_str("op"), py_str("or"), py_str("left"), v_left.get(), py_str("right"), v_right.get(), py_str("line"), py_get_attr(v_op.get(), "line")])));
	}
	return v_left.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_and(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_left = PyCell::new(py_nil());
	let v_op = PyCell::new(py_nil());
	let v_right = PyCell::new(py_nil());
	v_left.set(py_call(py_get_attr(v_self.get(), "parse_comparison"), &[], &py_kw_dict(vec![])));
	while py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("and")], &py_kw_dict(vec![]))) {
		v_op.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_right.set(py_call(py_get_attr(v_self.get(), "parse_comparison"), &[], &py_kw_dict(vec![])));
		v_left.set(py_call(py_module_attr("ast_nodes", "Binary"), &[], &py_kw_dict(vec![py_str("op"), py_str("and"), py_str("left"), v_left.get(), py_str("right"), v_right.get(), py_str("line"), py_get_attr(v_op.get(), "line")])));
	}
	return v_left.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_comparison(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_left = PyCell::new(py_nil());
	let v_op_token = PyCell::new(py_nil());
	let v_right = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_left.set(py_call(py_get_attr(v_self.get(), "parse_additive"), &[], &py_kw_dict(vec![])));
	while py_truthy(&py_bool(true)) {
		v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
		if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("SYMBOL"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(v_token.get(), "value"), py_set_of(vec![py_str("=="), py_str("!="), py_str("<"), py_str("<="), py_str(">"), py_str(">=")]))) } }) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			v_right.set(py_call(py_get_attr(v_self.get(), "parse_additive"), &[], &py_kw_dict(vec![])));
			v_left.set(py_call(py_module_attr("ast_nodes", "Binary"), &[], &py_kw_dict(vec![py_str("op"), py_string(py_str_of(py_get_attr(v_token.get(), "value"))), py_str("left"), v_left.get(), py_str("right"), v_right.get(), py_str("line"), py_get_attr(v_token.get(), "line")])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("exists")], &py_kw_dict(vec![]))) {
				v_op_token.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
				v_left.set(py_call(py_module_attr("ast_nodes", "Unary"), &[], &py_kw_dict(vec![py_str("op"), py_str("exists"), py_str("operand"), v_left.get(), py_str("line"), py_get_attr(v_op_token.get(), "line")])));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("contains")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					v_right.set(py_call(py_get_attr(v_self.get(), "parse_additive"), &[], &py_kw_dict(vec![])));
					v_left.set(py_call(py_module_attr("ast_nodes", "Binary"), &[], &py_kw_dict(vec![py_str("op"), py_str("contains"), py_str("left"), v_left.get(), py_str("right"), v_right.get(), py_str("line"), py_get_attr(v_token.get(), "line")])));
				} else {
					return v_left.get();
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_additive(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_left = PyCell::new(py_nil());
	let v_op = PyCell::new(py_nil());
	let v_right = PyCell::new(py_nil());
	v_left.set(py_call(py_get_attr(v_self.get(), "parse_multiplicative"), &[], &py_kw_dict(vec![])));
	while py_truthy(&{ let tmp1 = py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("+")], &py_kw_dict(vec![])); if py_truthy(&tmp1) { tmp1 } else { py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("-")], &py_kw_dict(vec![])) } }) {
		v_op.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_right.set(py_call(py_get_attr(v_self.get(), "parse_multiplicative"), &[], &py_kw_dict(vec![])));
		v_left.set(py_call(py_module_attr("ast_nodes", "Binary"), &[], &py_kw_dict(vec![py_str("op"), py_string(py_str_of(py_get_attr(v_op.get(), "value"))), py_str("left"), v_left.get(), py_str("right"), v_right.get(), py_str("line"), py_get_attr(v_op.get(), "line")])));
	}
	return v_left.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_multiplicative(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_left = PyCell::new(py_nil());
	let v_op = PyCell::new(py_nil());
	let v_right = PyCell::new(py_nil());
	v_left.set(py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
	while py_truthy(&{ let tmp1 = py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("*")], &py_kw_dict(vec![])); if py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("/")], &py_kw_dict(vec![])); if py_truthy(&tmp2) { tmp2 } else { py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("%")], &py_kw_dict(vec![])) } } } }) {
		v_op.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_right.set(py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])));
		v_left.set(py_call(py_module_attr("ast_nodes", "Binary"), &[], &py_kw_dict(vec![py_str("op"), py_string(py_str_of(py_get_attr(v_op.get(), "value"))), py_str("left"), v_left.get(), py_str("right"), v_right.get(), py_str("line"), py_get_attr(v_op.get(), "line")])));
	}
	return v_left.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_unary(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("not")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "Unary"), &[], &py_kw_dict(vec![py_str("op"), py_str("not"), py_str("operand"), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("-")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "Unary"), &[], &py_kw_dict(vec![py_str("op"), py_str("-"), py_str("operand"), py_call(py_get_attr(v_self.get(), "parse_unary"), &[], &py_kw_dict(vec![])), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	return py_call(py_get_attr(v_self.get(), "parse_postfix"), &[], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_postfix(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_args = PyCell::new(py_nil());
	let v_bracket = PyCell::new(py_nil());
	let v_dot = PyCell::new(py_nil());
	let v_expr = PyCell::new(py_nil());
	let v_index = PyCell::new(py_nil());
	let v_name = PyCell::new(py_nil());
	let v_paren = PyCell::new(py_nil());
	v_expr.set(py_call(py_get_attr(v_self.get(), "parse_primary"), &[], &py_kw_dict(vec![])));
	while py_truthy(&py_bool(true)) {
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(".")], &py_kw_dict(vec![]))) {
			v_dot.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
			v_name.set(py_call(py_get_attr(v_self.get(), "expect_ident"), &[py_str("プロパティ名")], &py_kw_dict(vec![])));
			v_expr.set(py_call(py_module_attr("ast_nodes", "Property"), &[], &py_kw_dict(vec![py_str("target"), v_expr.get(), py_str("name"), py_string(py_str_of(py_get_attr(v_name.get(), "value"))), py_str("line"), py_get_attr(v_dot.get(), "line")])));
		} else {
			if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("[")], &py_kw_dict(vec![]))) {
				v_bracket.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
				let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
				v_index.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
				let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
				let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("]"), py_str("添字")], &py_kw_dict(vec![]));
				v_expr.set(py_call(py_module_attr("ast_nodes", "Index"), &[], &py_kw_dict(vec![py_str("target"), v_expr.get(), py_str("index"), v_index.get(), py_str("line"), py_get_attr(v_bracket.get(), "line")])));
			} else {
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("(")], &py_kw_dict(vec![]))) {
					v_paren.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
					v_args.set(py_list_of(vec![]));
					let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
					if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(")")], &py_kw_dict(vec![])))) {
						while py_truthy(&py_bool(true)) {
							let _ = py_append(v_args.get(), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
							let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
							if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
								let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
								let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
								continue;
							}
							break;
						}
					}
					let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str(")"), py_str("呼び出し")], &py_kw_dict(vec![]));
					v_expr.set(py_call(py_module_attr("ast_nodes", "Call"), &[], &py_kw_dict(vec![py_str("func"), v_expr.get(), py_str("args"), v_args.get(), py_str("line"), py_get_attr(v_paren.get(), "line")])));
				} else {
					return v_expr.get();
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_primary(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_expr = PyCell::new(py_nil());
	let v_items = PyCell::new(py_nil());
	let v_key = PyCell::new(py_nil());
	let v_key_token = PyCell::new(py_nil());
	let v_record_items = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("NUMBER")))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), py_get_attr(v_token.get(), "value"), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("STRING")))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_get_attr(v_self.get(), "_string_template"), &[v_token.get()], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("(")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_expr.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str(")"), py_str("括弧")], &py_kw_dict(vec![]));
		return v_expr.get();
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("[")], &py_kw_dict(vec![]))) {
		v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_items.set(py_list_of(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("]")], &py_kw_dict(vec![])))) {
			while py_truthy(&py_bool(true)) {
				let _ = py_append(v_items.get(), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
				let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("]")], &py_kw_dict(vec![]))) {
						break;
					}
					continue;
				}
				break;
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("]"), py_str("リスト")], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "ListLiteral"), &[], &py_kw_dict(vec![py_str("items"), v_items.get(), py_str("line"), py_get_attr(v_start.get(), "line")]));
	}
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("{")], &py_kw_dict(vec![]))) {
		v_start.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
		v_record_items.set(py_list_of(vec![]));
		let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
		if py_truthy(&py_unary_op("not", py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![])))) {
			while py_truthy(&py_bool(true)) {
				v_key_token.set(py_call(py_get_attr(v_self.get(), "peek"), &[], &py_kw_dict(vec![])));
				if py_truthy(&py_bool(py_eq(py_get_attr(v_key_token.get(), "kind"), py_str("IDENT")))) {
					v_key.set(py_string(py_str_of(py_get_attr(v_key_token.get(), "value"))));
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
				} else {
					if py_truthy(&py_bool(py_eq(py_get_attr(v_key_token.get(), "kind"), py_str("STRING")))) {
						v_key.set(py_call(py_get_attr(v_self.get(), "_plain_string"), &[v_key_token.get()], &py_kw_dict(vec![])));
						let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					} else {
						return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("レコードのキーには名前が必要です。"), v_key_token.get()], &py_kw_dict(vec![])));
					}
				}
				let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str(":"), py_str("レコード")], &py_kw_dict(vec![]));
				let _ = py_append(v_record_items.get(), py_tuple_of(vec![v_key.get(), py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![]))]));
				let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
				if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str(",")], &py_kw_dict(vec![]))) {
					let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
					let _ = py_call(py_get_attr(v_self.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
					if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("}")], &py_kw_dict(vec![]))) {
						break;
					}
					continue;
				}
				break;
			}
		}
		let _ = py_call(py_get_attr(v_self.get(), "expect_symbol"), &[py_str("}"), py_str("レコード")], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "RecordLiteral"), &[], &py_kw_dict(vec![py_str("items"), v_record_items.get(), py_str("line"), py_get_attr(v_start.get(), "line")]));
	}
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(v_token.get(), "value"), py_set_of(vec![py_str("send"), py_str("reply"), py_str("followup")]))) } }) {
		return py_call(py_get_attr(v_self.get(), "_parse_send_expression"), &[], &py_kw_dict(vec![]));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "kind"), py_str("IDENT")))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "value"), py_str("true")))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			return py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), py_bool(true), py_str("line"), py_get_attr(v_token.get(), "line")]));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "value"), py_str("false")))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			return py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), py_bool(false), py_str("line"), py_get_attr(v_token.get(), "line")]));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_token.get(), "value"), py_str("none")))) {
			let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
			return py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), py_nil(), py_str("line"), py_get_attr(v_token.get(), "line")]));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_token.get(), "value"), G_PARSER_OPERATOR_WORDS.with(|c| c.borrow().clone())))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_string([py_str_of(py_get_attr(v_token.get(), "value")), " は演算子・固定値のためここでは使えません。".to_string()].concat()), v_token.get()], &py_kw_dict(vec![])));
		}
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		return py_call(py_module_attr("ast_nodes", "Var"), &[], &py_kw_dict(vec![py_str("name"), py_string(py_str_of(py_get_attr(v_token.get(), "value"))), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("値が必要です。"), v_token.get()], &py_kw_dict(vec![])));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_send_expression(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_channel = PyCell::new(py_nil());
	let v_cls = PyCell::new(py_nil());
	let v_ephemeral = PyCell::new(py_nil());
	let v_kind = PyCell::new(py_nil());
	let v_token = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_token.set(py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![])));
	v_kind.set(py_string(py_str_of(py_get_attr(v_token.get(), "value"))));
	if py_truthy(&py_bool(py_eq(v_kind.get(), py_str("send")))) {
		v_channel.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("{")], &py_kw_dict(vec![]))) {
			return py_call(py_module_attr("ast_nodes", "Send"), &[], &py_kw_dict(vec![py_str("channel"), v_channel.get(), py_str("value"), py_nil(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("payload"), py_call(py_get_attr(v_self.get(), "parse_payload"), &[], &py_kw_dict(vec![]))]));
		}
		v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
		return py_call(py_module_attr("ast_nodes", "Send"), &[], &py_kw_dict(vec![py_str("channel"), v_channel.get(), py_str("value"), v_value.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("options"), py_call(py_get_attr(v_self.get(), "_parse_trailing_options"), &[], &py_kw_dict(vec![]))]));
	}
	v_ephemeral.set(py_bool(false));
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_ident"), &[py_str("ephemeral")], &py_kw_dict(vec![]))) {
		let _ = py_call(py_get_attr(v_self.get(), "advance"), &[], &py_kw_dict(vec![]));
		v_ephemeral.set(py_bool(true));
	}
	v_cls.set({ if py_truthy(&py_bool(py_eq(v_kind.get(), py_str("reply")))) { py_module_attr("ast_nodes", "Reply") } else { py_module_attr("ast_nodes", "Followup") } });
	if py_truthy(&py_call(py_get_attr(v_self.get(), "_is_symbol"), &[py_str("{")], &py_kw_dict(vec![]))) {
		return py_call(v_cls.get(), &[], &py_kw_dict(vec![py_str("value"), py_nil(), py_str("ephemeral"), v_ephemeral.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("payload"), py_call(py_get_attr(v_self.get(), "parse_payload"), &[], &py_kw_dict(vec![]))]));
	}
	v_value.set(py_call(py_get_attr(v_self.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
	return py_call(v_cls.get(), &[], &py_kw_dict(vec![py_str("value"), v_value.get(), py_str("ephemeral"), v_ephemeral.get(), py_str("line"), py_get_attr(v_token.get(), "line"), py_str("options"), py_call(py_get_attr(v_self.get(), "_parse_trailing_options"), &[], &py_kw_dict(vec![]))]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__plain_string(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_token = PyCell::new(py_pos(pos, kw, 0, "token", py_missing()));
	let v_text = PyCell::new(py_nil());
	v_text.set(py_string(py_str_of(py_get_attr(v_token.get(), "value"))));
	if py_truthy(&py_bool(py_in(py_str("{"), py_replace(v_text.get(), py_str("\u{0}{"), py_str(""), py_nil())))) {
		return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("ここでは文字列補間を使えません。"), v_token.get()], &py_kw_dict(vec![])));
	}
	return py_replace(py_replace(v_text.get(), py_str("\u{0}{"), py_str("{"), py_nil()), py_str("\u{0}}"), py_str("}"), py_nil());
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__string_template(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_token = PyCell::new(py_pos(pos, kw, 0, "token", py_missing()));
	let v_buf = PyCell::new(py_nil());
	let v_ch = PyCell::new(py_nil());
	let v_cj = PyCell::new(py_nil());
	let v_depth = PyCell::new(py_nil());
	let v_end = PyCell::new(py_nil());
	let v_i = PyCell::new(py_nil());
	let v_in_string = PyCell::new(py_nil());
	let v_inner = PyCell::new(py_nil());
	let v_j = PyCell::new(py_nil());
	let v_parts = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	v_text.set(py_string(py_str_of(py_get_attr(v_token.get(), "value"))));
	v_parts.set(py_list_of(vec![]));
	v_buf.set(py_list_of(vec![]));
	v_i.set(py_int(0));
	while py_truthy(&py_bool(py_compare(v_i.get(), py_len(v_text.get())) < 0)) {
		v_ch.set(py_index(v_text.get(), v_i.get()));
		if py_truthy(&{ let tmp1 = py_bool(py_eq(v_ch.get(), py_str("\u{0}"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_compare(py_bin_op("+", v_i.get(), py_int(1)), py_len(v_text.get())) < 0) } }) {
			let _ = py_append(v_buf.get(), py_index(v_text.get(), py_bin_op("+", v_i.get(), py_int(1))));
			v_i.set(py_aug_op("+=", v_i.get(), py_int(2)));
			continue;
		}
		if py_truthy(&py_bool(py_eq(v_ch.get(), py_str("{")))) {
			v_depth.set(py_int(0));
			v_end.set(py_unary_op("-", py_int(1)));
			v_in_string.set(py_bool(false));
			for tmp2 in py_iter(&py_builtin("range", &[v_i.get(), py_len(v_text.get())], &py_kw_dict(vec![]))) {
				v_j.set(tmp2);
				v_cj.set(py_index(v_text.get(), v_j.get()));
				if py_truthy(&py_bool(py_eq(v_cj.get(), py_str("\u{0}")))) {
					continue;
				}
				if py_truthy(&py_bool(py_eq(v_cj.get(), py_str("\"")))) {
					v_in_string.set(py_unary_op("not", v_in_string.get()));
				} else {
					if py_truthy(&{ let tmp3 = py_unary_op("not", v_in_string.get()); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_eq(v_cj.get(), py_str("{"))) } }) {
						v_depth.set(py_aug_op("+=", v_depth.get(), py_int(1)));
					} else {
						if py_truthy(&{ let tmp4 = py_unary_op("not", v_in_string.get()); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(v_cj.get(), py_str("}"))) } }) {
							v_depth.set(py_aug_op("-=", v_depth.get(), py_int(1)));
							if py_truthy(&py_bool(py_eq(v_depth.get(), py_int(0)))) {
								v_end.set(v_j.get());
								break;
							}
						}
					}
				}
			}
			if py_truthy(&py_bool(py_compare(v_end.get(), py_int(0)) < 0)) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("文字列補間が閉じていません。"), v_token.get()], &py_kw_dict(vec![])));
			}
			v_inner.set(py_strip(py_slice(v_text.get(), py_bin_op("+", v_i.get(), py_int(1)), v_end.get(), py_nil()), py_nil(), 0));
			if py_truthy(&py_unary_op("not", v_inner.get())) {
				return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("文字列補間の中身が空です。"), v_token.get()], &py_kw_dict(vec![])));
			}
			if py_truthy(&v_buf.get()) {
				let _ = py_append(v_parts.get(), py_join(py_str(""), v_buf.get()));
				v_buf.set(py_list_of(vec![]));
			}
			let _ = py_append(v_parts.get(), py_call(py_get_attr(v_self.get(), "_parse_inner_expression"), &[v_inner.get(), v_token.get()], &py_kw_dict(vec![])));
			v_i.set(py_bin_op("+", v_end.get(), py_int(1)));
			continue;
		}
		if py_truthy(&py_bool(py_eq(v_ch.get(), py_str("}")))) {
			return py_raise_value(py_call(py_get_attr(v_self.get(), "error"), &[py_str("文字列の中の } は \\} と書いてください。"), v_token.get()], &py_kw_dict(vec![])));
		}
		let _ = py_append(v_buf.get(), v_ch.get());
		v_i.set(py_aug_op("+=", v_i.get(), py_int(1)));
	}
	if py_truthy(&v_buf.get()) {
		let _ = py_append(v_parts.get(), py_join(py_str(""), v_buf.get()));
	}
	if py_truthy(&py_builtin("all", &[{
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_part = PyCell::new(py_nil());
for tmp2 in py_iter(&v_parts.get()) {
	v_part.set(tmp2);
	tmp1_out.push(py_bool(py_is_instance(v_part.get(), py_type_value("str"))));
}
py_list_of(tmp1_out)
}], &py_kw_dict(vec![]))) {
		return py_call(py_module_attr("ast_nodes", "Literal"), &[], &py_kw_dict(vec![py_str("value"), py_join(py_str(""), v_parts.get()), py_str("line"), py_get_attr(v_token.get(), "line")]));
	}
	return py_call(py_module_attr("ast_nodes", "StringTemplate"), &[], &py_kw_dict(vec![py_str("parts"), v_parts.get(), py_str("line"), py_get_attr(v_token.get(), "line")]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_inner_expression(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_inner = PyCell::new(py_pos(pos, kw, 0, "inner", py_missing()));
	let v_token = PyCell::new(py_pos(pos, kw, 1, "token", py_missing()));
	let v_exc = PyCell::new(py_nil());
	let v_expr = PyCell::new(py_nil());
	let v_sub = PyCell::new(py_nil());
	v_sub.set(py_call(py_class_value("Parser"), &[fn_lexer_tokenize(py_nil(), &[v_inner.get(), py_get_attr(v_self.get(), "filename")], &py_kw_dict(vec![])), py_get_attr(v_self.get(), "filename")], &py_kw_dict(vec![])));
	let tmp1_v_expr = v_expr.clone();
	let tmp2_v_sub = v_sub.clone();
	let tmp3_v_exc = v_exc.clone();
	let tmp4_v_self = v_self.clone();
	let tmp5_v_token = v_token.clone();
	let (tmp6, tmp7) = py_try(
		move || -> (String, PyValue) {
	let v_expr = tmp1_v_expr;
	let v_sub = tmp2_v_sub;
	v_expr.set(py_call(py_get_attr(v_sub.get(), "parse_expression"), &[], &py_kw_dict(vec![])));
	let _ = py_call(py_get_attr(v_sub.get(), "skip_separators"), &[], &py_kw_dict(vec![]));
	if py_truthy(&py_bool(!py_eq(py_get_attr(py_call(py_get_attr(v_sub.get(), "peek"), &[], &py_kw_dict(vec![])), "kind"), py_str("EOF")))) {
		return ("".to_string(), py_raise_value(py_call(py_get_attr(v_sub.get(), "error"), &[py_str("文字列補間の中身が正しくありません。")], &py_kw_dict(vec![]))));
	}
	("".to_string(), py_nil())
},
		vec![PyHandler { types: vec!["SabaError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_exc = tmp3_v_exc.clone();
	let v_self = tmp4_v_self.clone();
	let v_token = tmp5_v_token.clone();
	let v__exc = PyCell::new(v__exc);
	v_exc.set(v__exc.get());
	return ("".to_string(), py_raise_value(py_call(py_class_value("SabaError"), &[py_get_attr(v_exc.get(), "message"), py_get_attr(v_token.get(), "line"), py_get_attr(v_self.get(), "filename")], &py_kw_dict(vec![]))));
}) }],
		None);
	if tmp6 == "return" { return tmp7; }
	let _ = tmp7;
	let _ = py_call(py_get_attr(v_self.get(), "_fix_lines"), &[v_expr.get(), py_get_attr(v_token.get(), "line")], &py_kw_dict(vec![]));
	return v_expr.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__fix_lines(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_node = PyCell::new(py_pos(pos, kw, 0, "node", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_missing()));
	let v__key = PyCell::new(py_nil());
	let v_arg = PyCell::new(py_nil());
	let v_attr = PyCell::new(py_nil());
	let v_child = PyCell::new(py_nil());
	let v_item = PyCell::new(py_nil());
	let v_part = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	if py_truthy(&py_has_attr_call(v_node.get(), py_str("line"))) {
		let _ = py_set_attr(v_node.get(), "line", v_line.get());
	}
	for tmp1 in py_iter(&py_tuple_of(vec![py_str("target"), py_str("operand"), py_str("left"), py_str("right"), py_str("func"), py_str("index")])) {
		v_attr.set(tmp1);
		v_child.set(py_get_attr_call(v_node.get(), v_attr.get(), py_nil(), true));
		if py_truthy(&py_bool(!py_is(v_child.get(), py_nil()))) {
			let _ = py_call(py_get_attr(v_self.get(), "_fix_lines"), &[v_child.get(), v_line.get()], &py_kw_dict(vec![]));
		}
	}
	if py_truthy(&py_bool(py_is_instance(v_node.get(), py_module_attr("ast_nodes", "Call")))) {
		for tmp2 in py_iter(&py_get_attr(v_node.get(), "args")) {
			v_arg.set(tmp2);
			let _ = py_call(py_get_attr(v_self.get(), "_fix_lines"), &[v_arg.get(), v_line.get()], &py_kw_dict(vec![]));
		}
	}
	if py_truthy(&py_bool(py_is_instance(v_node.get(), py_module_attr("ast_nodes", "ListLiteral")))) {
		for tmp3 in py_iter(&py_get_attr(v_node.get(), "items")) {
			v_item.set(tmp3);
			let _ = py_call(py_get_attr(v_self.get(), "_fix_lines"), &[v_item.get(), v_line.get()], &py_kw_dict(vec![]));
		}
	}
	if py_truthy(&py_bool(py_is_instance(v_node.get(), py_module_attr("ast_nodes", "RecordLiteral")))) {
		for tmp4 in py_iter(&py_get_attr(v_node.get(), "items")) {
			let tmp5 = py_unpack(tmp4, 2);
			v__key.set(tmp5[0].clone());
			v_value.set(tmp5[1].clone());
			let _ = py_call(py_get_attr(v_self.get(), "_fix_lines"), &[v_value.get(), v_line.get()], &py_kw_dict(vec![]));
		}
	}
	if py_truthy(&py_bool(py_is_instance(v_node.get(), py_module_attr("ast_nodes", "StringTemplate")))) {
		for tmp6 in py_iter(&py_get_attr(v_node.get(), "parts")) {
			v_part.set(tmp6);
			if py_truthy(&py_unary_op("not", py_bool(py_is_instance(v_part.get(), py_type_value("str"))))) {
				let _ = py_call(py_get_attr(v_self.get(), "_fix_lines"), &[v_part.get(), v_line.get()], &py_kw_dict(vec![]));
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser__tag_filename(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_node = PyCell::new(py_pos(pos, kw, 0, "node", py_missing()));
	let v_filename = PyCell::new(py_pos(pos, kw, 1, "filename", py_missing()));
	let v_seen = PyCell::new(py_pos(pos, kw, 2, "seen", py_nil()));
	let v_current = PyCell::new(py_nil());
	let v_marker = PyCell::new(py_nil());
	let v_stack = PyCell::new(py_nil());
	let v_values = PyCell::new(py_nil());
	let v_visited = PyCell::new(py_nil());
	v_visited.set({ if py_truthy(&py_bool(!py_is(v_seen.get(), py_nil()))) { v_seen.get() } else { py_builtin("set", &[], &py_kw_dict(vec![])) } });
	v_stack.set(py_list_of(vec![v_node.get()]));
	while py_truthy(&v_stack.get()) {
		v_current.set(py_pop(v_stack.get(), 0, py_nil(), py_nil()));
		if py_truthy(&py_bool(py_is_instance(v_current.get(), G_PARSER__PRIMITIVES.with(|c| c.borrow().clone())))) {
			continue;
		}
		v_marker.set(py_id(v_current.get()));
		if py_truthy(&py_bool(py_in(v_marker.get(), v_visited.get()))) {
			continue;
		}
		let _ = py_add(v_visited.get(), v_marker.get());
		if py_truthy(&py_bool(py_is_instance(v_current.get(), py_tuple_of(vec![py_type_value("list"), py_type_value("tuple")])))) {
			let _ = py_extend(v_stack.get(), v_current.get());
		} else {
			if py_truthy(&py_bool(py_is_instance(v_current.get(), py_type_value("dict")))) {
				let _ = py_extend(v_stack.get(), py_values(v_current.get()));
			} else {
				if py_truthy(&py_bool(py_is_instance(v_current.get(), py_module_attr("ast_nodes", "Node")))) {
					let _ = py_set_attr(v_current.get(), "filename", v_filename.get());
					let _ = py_extend(v_stack.get(), {
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_name = PyCell::new(py_nil());
for tmp2 in py_iter(&py_get_attr(py_type_call(v_current.get()), "_fields")) {
	v_name.set(tmp2);
	tmp1_out.push(py_get_attr_call(v_current.get(), v_name.get(), py_nil(), false));
}
py_list_of(tmp1_out)
});
				} else {
					v_values.set(py_get_attr_call(v_current.get(), py_str("__dict__"), py_nil(), true));
					if py_truthy(&py_bool(!py_is(v_values.get(), py_nil()))) {
						let _ = py_extend(v_stack.get(), py_values(v_values.get()));
					}
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_parse_source(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_source = PyCell::new(py_pos(pos, kw, 0, "source", py_missing()));
	let v_filename = PyCell::new(py_pos(pos, kw, 1, "filename", py_nil()));
	let v_program = PyCell::new(py_nil());
	v_program.set(py_call(py_get_attr(py_call(py_class_value("Parser"), &[fn_lexer_tokenize(py_nil(), &[v_source.get(), v_filename.get()], &py_kw_dict(vec![])), v_filename.get()], &py_kw_dict(vec![])), "parse_program"), &[], &py_kw_dict(vec![])));
	let _ = fn_parser__tag_filename(py_nil(), &[v_program.get(), v_filename.get()], &py_kw_dict(vec![]));
	let _ = py_set_attr(v_program.get(), "filename", v_filename.get());
	if py_truthy(&v_filename.get()) {
		let _ = py_set_attr(v_program.get(), "source_files", py_list_of(vec![v_filename.get()]));
		let _ = py_set_attr(v_program.get(), "entry_file", v_filename.get());
	}
	return v_program.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn py_init_parser() {
	let _ = py_register_class("Parser", py_class("Parser", vec![("__init__", py_func("__init__", fn_parser_Parser___init__)), ("peek", py_func("peek", fn_parser_Parser_peek)), ("advance", py_func("advance", fn_parser_Parser_advance)), ("error", py_func("error", fn_parser_Parser_error)), ("skip_separators", py_func("skip_separators", fn_parser_Parser_skip_separators)), ("_is_symbol", py_func("_is_symbol", fn_parser_Parser__is_symbol)), ("_is_ident", py_func("_is_ident", fn_parser_Parser__is_ident)), ("_peek_at", py_func("_peek_at", fn_parser_Parser__peek_at)), ("_next_is_symbol", py_func("_next_is_symbol", fn_parser_Parser__next_is_symbol)), ("expect_symbol", py_func("expect_symbol", fn_parser_Parser_expect_symbol)), ("expect_ident", py_func("expect_ident", fn_parser_Parser_expect_ident)), ("expect_new_name", py_func("expect_new_name", fn_parser_Parser_expect_new_name)), ("parse_program", py_func("parse_program", fn_parser_Parser_parse_program)), ("_parse_top_level", py_func("_parse_top_level", fn_parser_Parser__parse_top_level)), ("_parse_extension", py_func("_parse_extension", fn_parser_Parser__parse_extension)), ("parse_bot", py_func("parse_bot", fn_parser_Parser_parse_bot)), ("_parse_sharding", py_func("_parse_sharding", fn_parser_Parser__parse_sharding)), ("_parse_logging", py_func("_parse_logging", fn_parser_Parser__parse_logging)), ("_parse_http_settings", py_func("_parse_http_settings", fn_parser_Parser__parse_http_settings)), ("_parse_env_settings", py_func("_parse_env_settings", fn_parser_Parser__parse_env_settings)), ("_parse_speech_settings", py_func("_parse_speech_settings", fn_parser_Parser__parse_speech_settings)), ("_parse_external_commands", py_func("_parse_external_commands", fn_parser_Parser__parse_external_commands)), ("_fixed_value", py_func("_fixed_value", fn_parser_Parser__fixed_value)), ("_parse_string_list", py_func("_parse_string_list", fn_parser_Parser__parse_string_list)), ("_expect_enum_name", py_func("_expect_enum_name", fn_parser_Parser__expect_enum_name)), ("_parse_ident_list", py_func("_parse_ident_list", fn_parser_Parser__parse_ident_list)), ("_parse_presence_tail", py_func("_parse_presence_tail", fn_parser_Parser__parse_presence_tail)), ("parse_handler", py_func("parse_handler", fn_parser_Parser_parse_handler)), ("parse_declared_block", py_func("parse_declared_block", fn_parser_Parser_parse_declared_block)), ("parse_modal", py_func("parse_modal", fn_parser_Parser_parse_modal)), ("parse_modal_field", py_func("parse_modal_field", fn_parser_Parser_parse_modal_field)), ("_expect_string", py_func("_expect_string", fn_parser_Parser__expect_string)), ("parse_store", py_func("parse_store", fn_parser_Parser_parse_store)), ("parse_schedule", py_func("parse_schedule", fn_parser_Parser_parse_schedule)), ("_parse_params", py_func("_parse_params", fn_parser_Parser__parse_params)), ("parse_function", py_func("parse_function", fn_parser_Parser_parse_function)), ("parse_reminder", py_func("parse_reminder", fn_parser_Parser_parse_reminder)), ("parse_history", py_func("parse_history", fn_parser_Parser_parse_history)), ("_parse_command_name", py_func("_parse_command_name", fn_parser_Parser__parse_command_name)), ("_parse_locale", py_func("_parse_locale", fn_parser_Parser__parse_locale)), ("_parse_localization", py_func("_parse_localization", fn_parser_Parser__parse_localization)), ("_parse_cooldown", py_func("_parse_cooldown", fn_parser_Parser__parse_cooldown)), ("_parse_command_header", py_func("_parse_command_header", fn_parser_Parser__parse_command_header)), ("parse_command", py_func("parse_command", fn_parser_Parser_parse_command)), ("_parse_command_body", py_func("_parse_command_body", fn_parser_Parser__parse_command_body)), ("parse_command_group", py_func("parse_command_group", fn_parser_Parser_parse_command_group)), ("parse_context_menu", py_func("parse_context_menu", fn_parser_Parser_parse_context_menu)), ("parse_prefix_command", py_func("parse_prefix_command", fn_parser_Parser_parse_prefix_command)), ("parse_option", py_func("parse_option", fn_parser_Parser_parse_option)), ("_parse_choices", py_func("_parse_choices", fn_parser_Parser__parse_choices)), ("_parse_allow_mentions", py_func("_parse_allow_mentions", fn_parser_Parser__parse_allow_mentions)), ("_parse_trailing_options", py_func("_parse_trailing_options", fn_parser_Parser__parse_trailing_options)), ("parse_payload", py_func("parse_payload", fn_parser_Parser_parse_payload)), ("parse_poll", py_func("parse_poll", fn_parser_Parser_parse_poll)), ("parse_layout", py_func("parse_layout", fn_parser_Parser_parse_layout)), ("_parse_layout_items", py_func("_parse_layout_items", fn_parser_Parser__parse_layout_items)), ("_parse_layout_item", py_func("_parse_layout_item", fn_parser_Parser__parse_layout_item)), ("parse_embed", py_func("parse_embed", fn_parser_Parser_parse_embed)), ("_parse_button", py_func("_parse_button", fn_parser_Parser__parse_button)), ("parse_buttons", py_func("parse_buttons", fn_parser_Parser_parse_buttons)), ("_parse_select_option", py_func("_parse_select_option", fn_parser_Parser__parse_select_option)), ("parse_select", py_func("parse_select", fn_parser_Parser_parse_select)), ("parse_pages", py_func("parse_pages", fn_parser_Parser_parse_pages)), ("parse_block", py_func("parse_block", fn_parser_Parser_parse_block)), ("parse_statement", py_func("parse_statement", fn_parser_Parser_parse_statement)), ("_parse_remind", py_func("_parse_remind", fn_parser_Parser__parse_remind)), ("parse_action_statement", py_func("parse_action_statement", fn_parser_Parser_parse_action_statement)), ("_parse_permission_list", py_func("_parse_permission_list", fn_parser_Parser__parse_permission_list)), ("parse_expression", py_func("parse_expression", fn_parser_Parser_parse_expression)), ("parse_or", py_func("parse_or", fn_parser_Parser_parse_or)), ("parse_and", py_func("parse_and", fn_parser_Parser_parse_and)), ("parse_comparison", py_func("parse_comparison", fn_parser_Parser_parse_comparison)), ("parse_additive", py_func("parse_additive", fn_parser_Parser_parse_additive)), ("parse_multiplicative", py_func("parse_multiplicative", fn_parser_Parser_parse_multiplicative)), ("parse_unary", py_func("parse_unary", fn_parser_Parser_parse_unary)), ("parse_postfix", py_func("parse_postfix", fn_parser_Parser_parse_postfix)), ("parse_primary", py_func("parse_primary", fn_parser_Parser_parse_primary)), ("_parse_send_expression", py_func("_parse_send_expression", fn_parser_Parser__parse_send_expression)), ("_plain_string", py_func("_plain_string", fn_parser_Parser__plain_string)), ("_string_template", py_func("_string_template", fn_parser_Parser__string_template)), ("_parse_inner_expression", py_func("_parse_inner_expression", fn_parser_Parser__parse_inner_expression)), ("_fix_lines", py_func("_fix_lines", fn_parser_Parser__fix_lines))]));
	G_PARSER_RESERVED.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("bot"), py_str("intents"), py_str("on"), py_str("command"), py_str("description"), py_str("option"), py_str("required"), py_str("default"), py_str("min"), py_str("max"), py_str("let"), py_str("if"), py_str("else"), py_str("reply"), py_str("send"), py_str("log"), py_str("stop"), py_str("ephemeral"), py_str("true"), py_str("false"), py_str("and"), py_str("or"), py_str("not"), py_str("contains"), py_str("embed"), py_str("buttons"), py_str("button"), py_str("select"), py_str("modal"), py_str("field"), py_str("content"), py_str("title"), py_str("update"), py_str("show_modal"), py_str("disable"), py_str("pages"), py_str("page"), py_str("persistent"), py_str("owner_only"), py_str("style"), py_str("url"), py_str("emoji"), py_str("disabled"), py_str("placeholder"), py_str("label"), py_str("paragraph"), py_str("short"), py_str("min_length"), py_str("max_length"), py_str("footer"), py_str("color"), py_str("thumbnail"), py_str("image"), py_str("inline"), py_str("min_values"), py_str("max_values"), py_str("permission"), py_str("bot_permission"), py_str("bot_owner_only"), py_str("guild_only"), py_str("none"), py_str("exists"), py_str("components"), py_str("store"), py_str("schedule"), py_str("reset"), py_str("fn"), py_str("return"), py_str("for"), py_str("in"), py_str("break"), py_str("continue"), py_str("history"), py_str("limit"), py_str("guild_store"), py_str("member_store"), py_str("global_store"), py_str("command_group"), py_str("context_menu"), py_str("prefix_command"), py_str("defer"), py_str("followup"), py_str("edit_message"), py_str("while"), py_str("try"), py_str("catch"), py_str("finally"), py_str("throw"), py_str("import"), py_str("extension"), py_str("reminder"), py_str("remind")]));
	G_PARSER_OPERATOR_WORDS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("true"), py_str("false"), py_str("none"), py_str("and"), py_str("or"), py_str("not"), py_str("contains"), py_str("exists"), py_str("in"), py_str("else")]));
	G_PARSER_DECLARATION_NAMES.with(|c| *c.borrow_mut() = py_tuple_of(vec![py_str("bot"), py_str("import"), py_str("extension"), py_str("on"), py_str("command"), py_str("command_group"), py_str("context_menu"), py_str("prefix_command"), py_str("modal"), py_str("store"), py_str("schedule"), py_str("reminder"), py_str("fn"), py_str("history")]));
	G_PARSER_BOT_SETTING_NAMES.with(|c| *c.borrow_mut() = py_tuple_of(vec![py_str("intents"), py_str("prefix"), py_str("presence"), py_str("voice_recording"), py_str("command_sync"), py_str("timezone"), py_str("sharding"), py_str("logging"), py_str("http"), py_str("reminder_restart"), py_str("env"), py_str("owner_id"), py_str("owner_env"), py_str("guild_leave"), py_str("speech"), py_str("execution_log"), py_str("external_commands")]));
	G_PARSER_STATEMENT_NAMES.with(|c| *c.borrow_mut() = py_tuple_of(vec![py_str("let"), py_str("if"), py_str("else"), py_str("reply"), py_str("followup"), py_str("defer"), py_str("send"), py_str("update"), py_str("edit_message"), py_str("typing"), py_str("purge_messages"), py_str("show_modal"), py_str("disable"), py_str("log"), py_str("stop"), py_str("reset"), py_str("return"), py_str("break"), py_str("continue"), py_str("for"), py_str("while"), py_str("try"), py_str("catch"), py_str("finally"), py_str("throw"), py_str("remind")]));
	G_PARSER__PRIMITIVES.with(|c| *c.borrow_mut() = py_tuple_of(vec![py_type_value("str"), py_type_value("int"), py_type_value("float"), py_type_value("bool"), py_type_call(py_nil())]));
}
