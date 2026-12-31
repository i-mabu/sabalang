// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/parser.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること
// 💡 Pythonのローカルは冒頭で全てnil宣言するため、
// 💡 未使用代入等の警告は生成関数ごとに許可している

thread_local! { static G_PARSER_BOT_SETTING_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_PARSER_DECLARATION_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_PARSER_OPERATOR_WORDS: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_PARSER_RESERVED: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_PARSER_STATEMENT_NAMES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_PARSER__PRIMITIVES: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser___init__(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_tokens: PyValue = py_pos(pos, kw, 0, "tokens", py_missing());
	let mut v_filename: PyValue = py_pos(pos, kw, 1, "filename", py_nil());
	let _ = py_set_attr(v_self.clone(), "tokens", v_tokens.clone());
	let _ = py_set_attr(v_self.clone(), "pos", py_int(0));
	let _ = py_set_attr(v_self.clone(), "filename", v_filename.clone());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_peek(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	return py_index(py_get_attr(v_self.clone(), "tokens"), py_get_attr(v_self.clone(), "pos"));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_advance(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_token: PyValue = py_nil();
	v_token = py_index(py_get_attr(v_self.clone(), "tokens"), py_get_attr(v_self.clone(), "pos"));
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("EOF")))) {
		let tmp1 = v_self.clone();
		let _ = py_set_attr(tmp1.clone(), "pos", py_aug_op(0, py_get_attr(tmp1, "pos"), py_int(1)));
	}
	return v_token.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_error(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_message: PyValue = py_pos(pos, kw, 0, "message", py_missing());
	let mut v_token: PyValue = py_pos(pos, kw, 1, "token", py_nil());
	v_token = { let tmp1 = v_token.clone(); if py_truthy(&tmp1) { tmp1 } else { fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()) } };
	return py_construct_named("SabaError", &[v_message.clone(), py_get_attr(v_token.clone(), "line"), py_get_attr(v_self.clone(), "filename")], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_skip_separators(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("NEWLINE"))); if py_truthy(&tmp1) { tmp1 } else { fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(";")], &py_nil()) } }) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__is_symbol(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_value: PyValue = py_pos(pos, kw, 0, "value", py_missing());
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	return { let tmp1 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(v_token.clone(), "value"), v_value.clone())) } };
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__is_ident(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_value: PyValue = py_pos(pos, kw, 0, "value", py_missing());
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	return { let tmp1 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(v_token.clone(), "value"), v_value.clone())) } };
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__peek_at(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_offset: PyValue = py_pos(pos, kw, 0, "offset", py_missing());
	let mut v_index: PyValue = py_nil();
	v_index = py_builtin("min", &[py_bin_op(0, py_get_attr(v_self.clone(), "pos"), v_offset.clone()), py_bin_op(1, py_len(py_get_attr(v_self.clone(), "tokens")), py_int(1))], &py_nil());
	return py_index(py_get_attr(v_self.clone(), "tokens"), v_index.clone());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__next_is_symbol(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_value: PyValue = py_pos(pos, kw, 0, "value", py_missing());
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil());
	return { let tmp1 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(v_token.clone(), "value"), v_value.clone())) } };
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_expect_symbol(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_value: PyValue = py_pos(pos, kw, 0, "value", py_missing());
	let mut v_what: PyValue = py_pos(pos, kw, 1, "what", py_missing());
	if py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[v_value.clone()], &py_nil()))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_what.clone());
tmp2.push_str("には ");
py_push_str_of(&mut tmp2, &v_value.clone());
tmp2.push_str(" が必要です。");
py_string(tmp2)
}], &py_nil()));
	}
	return fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_expect_ident(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_what: PyValue = py_pos(pos, kw, 0, "what", py_missing());
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT")))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_what.clone());
tmp2.push_str("には名前が必要です。");
py_string(tmp2)
}], &py_nil()));
	}
	return fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_expect_new_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_what: PyValue = py_pos(pos, kw, 0, "what", py_missing());
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser_expect_ident(v_self.clone(), &[v_what.clone()], &py_nil());
	if py_truthy(&py_bool(py_in(py_get_attr(v_token.clone(), "value"), G_PARSER_RESERVED.with(|c| c.borrow().clone())))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &py_get_attr(v_token.clone(), "value"));
tmp2.push_str(" は予約語のため");
py_push_str_of(&mut tmp2, &v_what.clone());
tmp2.push_str("に使えません。");
py_string(tmp2)
}, v_token.clone()], &py_nil()));
	}
	return v_token.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_program(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_program: PyValue = py_nil();
	v_program = py_construct_named("Program", &[], &py_kw_pairs(&[("bot", py_nil()), ("filename", py_get_attr(v_self.clone(), "filename"))]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_bool(!py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
		let _ = fn_parser_Parser__parse_top_level(v_self.clone(), &[v_program.clone()], &py_kw_pairs(&[("in_extension", py_bool(false))]));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_commands_resolve_commands(py_nil(), &[v_program.clone()], &py_nil());
	return v_program.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_top_level(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_in_extension: PyValue = py_pos(pos, kw, 1, "in_extension", py_missing());
	let mut v_extension_name: PyValue = py_pos(pos, kw, 2, "extension_name", py_str_lit(""));
	let mut v_decl: PyValue = py_nil();
	let mut v_relative: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_suggestion: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	v_decl = py_nil();
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("bot")], &py_nil())) {
		if py_truthy(&v_in_extension.clone()) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("extension の中に bot 宣言は書けません。")], &py_nil()));
		}
		if py_truthy(&py_bool(!py_is(py_get_attr(v_program.clone(), "bot"), py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("bot 宣言は1つだけ書けます。")], &py_nil()));
		}
		let _ = py_set_attr(v_program.clone(), "bot", fn_parser_Parser_parse_bot(v_self.clone(), &[], &py_nil()));
		v_decl = py_get_attr(v_program.clone(), "bot");
	} else {
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("import")], &py_nil())) {
			if py_truthy(&v_in_extension.clone()) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("extension の中に import は書けません。ファイルの先頭付近へ書いてください。")], &py_nil()));
			}
			v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_relative = fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("import")], &py_nil())], &py_nil());
			let _ = py_append(py_get_attr(v_program.clone(), "imports"), py_tuple_of(vec![v_relative.clone(), py_get_attr(v_start.clone(), "line")]));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("extension")], &py_nil())) {
				if py_truthy(&v_in_extension.clone()) {
					return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("extension の入れ子はできません。")], &py_nil()));
				}
				let _ = fn_parser_Parser__parse_extension(v_self.clone(), &[v_program.clone()], &py_nil());
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("on")], &py_nil())) {
					v_decl = fn_parser_Parser_parse_handler(v_self.clone(), &[], &py_nil());
					let _ = py_append(py_get_attr(v_program.clone(), "handlers"), v_decl.clone());
				} else {
					if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("command")], &py_nil())) {
						v_decl = fn_parser_Parser_parse_command(v_self.clone(), &[], &py_nil());
						let _ = py_append(py_get_attr(v_program.clone(), "commands"), v_decl.clone());
					} else {
						if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("command_group")], &py_nil())) {
							v_decl = fn_parser_Parser_parse_command_group(v_self.clone(), &[], &py_nil());
							let _ = py_append(py_get_attr(v_program.clone(), "command_groups"), v_decl.clone());
						} else {
							if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("context_menu")], &py_nil())) {
								v_decl = fn_parser_Parser_parse_context_menu(v_self.clone(), &[], &py_nil());
								let _ = py_append(py_get_attr(v_program.clone(), "context_menus"), v_decl.clone());
							} else {
								if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("prefix_command")], &py_nil())) {
									v_decl = fn_parser_Parser_parse_prefix_command(v_self.clone(), &[], &py_nil());
									let _ = py_append(py_get_attr(v_program.clone(), "prefix_commands"), v_decl.clone());
								} else {
									if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("modal")], &py_nil())) {
										v_decl = fn_parser_Parser_parse_modal(v_self.clone(), &[], &py_nil());
										let _ = py_append(py_get_attr(v_program.clone(), "modals"), v_decl.clone());
									} else {
										if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("store")], &py_nil())) {
											v_decl = fn_parser_Parser_parse_store(v_self.clone(), &[], &py_nil());
											let _ = py_append(py_get_attr(v_program.clone(), "stores"), v_decl.clone());
										} else {
											if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("schedule")], &py_nil())) {
												v_decl = fn_parser_Parser_parse_schedule(v_self.clone(), &[], &py_nil());
												let _ = py_append(py_get_attr(v_program.clone(), "schedules"), v_decl.clone());
											} else {
												if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("reminder")], &py_nil())) {
													v_decl = fn_parser_Parser_parse_reminder(v_self.clone(), &[], &py_nil());
													let _ = py_append(py_get_attr(v_program.clone(), "reminders"), v_decl.clone());
												} else {
													if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("fn")], &py_nil())) {
														v_decl = fn_parser_Parser_parse_function(v_self.clone(), &[], &py_nil());
														let _ = py_append(py_get_attr(v_program.clone(), "functions"), v_decl.clone());
													} else {
														if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("history")], &py_nil())) {
															v_decl = fn_parser_Parser_parse_history(v_self.clone(), &[], &py_nil());
															let _ = py_append(py_get_attr(v_program.clone(), "histories"), v_decl.clone());
														} else {
															v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
															v_suggestion = py_str_lit("");
															if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT")))) {
																v_suggestion = fn_errors_suggestion_suffix(py_nil(), &[py_to_str_value(py_get_attr(v_token.clone(), "value")), G_PARSER_DECLARATION_NAMES.with(|c| c.borrow().clone())], &py_nil());
															}
															return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_bin_op(0, py_str_lit("ここには bot、import、extension、on、command、command_group、context_menu、prefix_command、modal、store、schedule、reminder、fn、history のどれかが必要です。"), v_suggestion.clone()), v_token.clone()], &py_nil()));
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
	if py_truthy(&{ let tmp1 = py_bool(!py_is(v_decl.clone(), py_nil())); if !py_truthy(&tmp1) { tmp1 } else { v_extension_name.clone() } }) {
		let _ = py_set_attr(v_decl.clone(), "extension_name", v_extension_name.clone());
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_extension(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_program: PyValue = py_pos(pos, kw, 0, "program", py_missing());
	let mut v_extension_name: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("extension 名")], &py_nil());
	v_extension_name = py_to_str_value(py_get_attr(v_name.clone(), "value"));
	if py_truthy(&py_bool(py_in(v_extension_name.clone(), py_get_attr(v_program.clone(), "extensions")))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp2 = String::new();
tmp2.push_str("extension ");
py_push_str_of(&mut tmp2, &v_extension_name.clone());
tmp2.push_str(" が重なっています。");
py_string(tmp2)
}, v_start.clone()], &py_nil()));
	}
	let _ = py_append(py_get_attr(v_program.clone(), "extensions"), v_extension_name.clone());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("extension 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("extension 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		let _ = fn_parser_Parser__parse_top_level(v_self.clone(), &[v_program.clone()], &py_kw_pairs(&[("in_extension", py_bool(true)), ("extension_name", v_extension_name.clone())]));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_bot(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_activity: PyValue = py_nil();
	let mut v_decl: PyValue = py_nil();
	let mut v_mode: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_name_token: PyValue = py_nil();
	let mut v_seen_guild_leave: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_status: PyValue = py_nil();
	let mut v_suggestion: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	let mut v_url: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_name_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_name_token.clone(), "kind"), py_str_lit("STRING")))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("bot の後ろには名前の文字列が必要です。")], &py_nil()));
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_name = fn_parser_Parser__plain_string(v_self.clone(), &[v_name_token.clone()], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("bot 宣言")], &py_nil());
	v_decl = py_construct_named("BotDecl", &[], &py_kw_pairs(&[("name", v_name.clone()), ("intents", py_list_of(vec![])), ("line", py_get_attr(v_start.clone(), "line"))]));
	v_seen_guild_leave = py_bool(false);
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("bot 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("intents")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			while py_truthy(&py_bool(true)) {
				let _ = py_append(py_get_attr(v_decl.clone(), "intents"), fn_parser_Parser__expect_enum_name(v_self.clone(), &[py_str_lit("intent")], &py_nil()));
				if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					continue;
				}
				break;
			}
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("prefix")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				if py_truthy(&py_bool(!py_is(py_get_attr(v_decl.clone(), "prefix"), py_nil()))) {
					return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("prefix は1つだけ書けます。"), v_start.clone()], &py_nil()));
				}
				let _ = py_set_attr(v_decl.clone(), "prefix", fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("prefix")], &py_nil())], &py_nil()));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("presence")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					if py_truthy(&py_get_attr(v_decl.clone(), "presence_status")) {
						return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("presence は1つだけ書けます。"), v_start.clone()], &py_nil()));
					}
					let tmp1 = py_unpack(fn_parser_Parser__parse_presence_tail(v_self.clone(), &[v_start.clone()], &py_nil()), 4);
					v_status = tmp1[0].clone();
					v_activity = tmp1[1].clone();
					v_text = tmp1[2].clone();
					v_url = tmp1[3].clone();
					let _ = py_set_attr(v_decl.clone(), "presence_status", v_status.clone());
					let _ = py_set_attr(v_decl.clone(), "presence_activity", v_activity.clone());
					let _ = py_set_attr(v_decl.clone(), "presence_text", v_text.clone());
					let _ = py_set_attr(v_decl.clone(), "presence_url", v_url.clone());
				} else {
					if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("voice_recording")], &py_nil())) {
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						v_mode = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("voice_recording の有効・無効")], &py_nil()), "value"));
						if py_truthy(&py_bool(!py_in_strs(v_mode.clone(), &["enabled", "disabled"]))) {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("voice_recording は enabled か disabled です。"), v_start.clone()], &py_nil()));
						}
						let _ = py_set_attr(v_decl.clone(), "voice_recording", py_bool(py_eq(v_mode.clone(), py_str_lit("enabled"))));
					} else {
						if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("command_sync")], &py_nil())) {
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							v_mode = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("command_sync の方式")], &py_nil()), "value"));
							if py_truthy(&py_bool(!py_in_strs(v_mode.clone(), &["global", "guilds", "manual"]))) {
								return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("command_sync は global、guilds、manual のどれかです。"), v_start.clone()], &py_nil()));
							}
							let _ = py_set_attr(v_decl.clone(), "sync_mode", v_mode.clone());
							if py_truthy(&py_bool(py_eq(v_mode.clone(), py_str_lit("guilds")))) {
								let _ = py_set_attr(v_decl.clone(), "sync_guild_ids", fn_parser_Parser__parse_string_list(v_self.clone(), &[py_str_lit("command_sync guilds")], &py_nil()));
							}
						} else {
							if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("timezone")], &py_nil())) {
								let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
								let _ = py_set_attr(v_decl.clone(), "timezone_name", fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("timezone")], &py_nil())], &py_nil()));
							} else {
								if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("sharding")], &py_nil())) {
									let _ = fn_parser_Parser__parse_sharding(v_self.clone(), &[v_decl.clone(), v_start.clone()], &py_nil());
								} else {
									if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("logging")], &py_nil())) {
										let _ = fn_parser_Parser__parse_logging(v_self.clone(), &[v_decl.clone(), v_start.clone()], &py_nil());
									} else {
										if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("http")], &py_nil())) {
											let _ = fn_parser_Parser__parse_http_settings(v_self.clone(), &[v_decl.clone(), v_start.clone()], &py_nil());
										} else {
											if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("reminder_restart")], &py_nil())) {
												let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
												v_mode = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("reminder_restart の方式")], &py_nil()), "value"));
												if py_truthy(&py_bool(!py_in_strs(v_mode.clone(), &["fire", "skip"]))) {
													return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("reminder_restart は fire か skip です。"), v_start.clone()], &py_nil()));
												}
												let _ = py_set_attr(v_decl.clone(), "reminder_restart", v_mode.clone());
											} else {
												if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("env")], &py_nil())) {
													let _ = fn_parser_Parser__parse_env_settings(v_self.clone(), &[v_decl.clone(), v_start.clone()], &py_nil());
												} else {
													if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("owner_id")], &py_nil())) {
														let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
														let _ = py_extend(py_get_attr(v_decl.clone(), "owner_ids"), fn_parser_Parser__parse_string_list(v_self.clone(), &[py_str_lit("owner_id")], &py_nil()));
													} else {
														if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("guild_leave")], &py_nil())) {
															let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
															if py_truthy(&v_seen_guild_leave.clone()) {
																return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("guild_leave は1つだけ書けます。"), v_start.clone()], &py_nil()));
															}
															v_seen_guild_leave = py_bool(true);
															v_mode = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("guild_leave の有効・無効")], &py_nil()), "value"));
															if py_truthy(&py_bool(!py_in_strs(v_mode.clone(), &["enabled", "disabled"]))) {
																return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("guild_leave は enabled か disabled です。誤退出を防ぐため、退出を使うBotだけenabled と明示してください。"), v_start.clone()], &py_nil()));
															}
															let _ = py_set_attr(v_decl.clone(), "guild_leave", py_bool(py_eq(v_mode.clone(), py_str_lit("enabled"))));
														} else {
															if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("speech")], &py_nil())) {
																let _ = fn_parser_Parser__parse_speech_settings(v_self.clone(), &[v_decl.clone(), v_start.clone()], &py_nil());
															} else {
																if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("execution_log")], &py_nil())) {
																	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
																	v_mode = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("execution_log の有効・無効")], &py_nil()), "value"));
																	if py_truthy(&py_bool(!py_in_strs(v_mode.clone(), &["enabled", "disabled"]))) {
																		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("execution_log は enabled か disabled です。実行ログは明示opt-inのため、必要なBotだけenabled と書いてください。"), v_start.clone()], &py_nil()));
																	}
																	let _ = py_set_attr(v_decl.clone(), "execution_log", py_bool(py_eq(v_mode.clone(), py_str_lit("enabled"))));
																} else {
																	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("external_commands")], &py_nil())) {
																		let _ = fn_parser_Parser__parse_external_commands(v_self.clone(), &[v_decl.clone(), v_start.clone()], &py_nil());
																	} else {
																		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("owner_env")], &py_nil())) {
																			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
																			if py_truthy(&py_get_attr(v_decl.clone(), "owner_env")) {
																				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("owner_env は1つだけ書けます。"), v_start.clone()], &py_nil()));
																			}
																			let _ = py_set_attr(v_decl.clone(), "owner_env", fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("owner_env")], &py_nil())], &py_nil()));
																		} else {
																			v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
																			v_suggestion = py_str_lit("");
																			if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT")))) {
																				v_suggestion = fn_errors_suggestion_suffix(py_nil(), &[py_to_str_value(py_get_attr(v_token.clone(), "value")), G_PARSER_BOT_SETTING_NAMES.with(|c| c.borrow().clone())], &py_nil());
																			}
																			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_bin_op(0, py_str_lit("bot 宣言の中には intents、prefix、presence、voice_recording、command_sync、timezone、sharding、logging、http、reminder_restart、env、owner_id、owner_env、guild_leave、speech、execution_log、external_commands だけ書けます。"), v_suggestion.clone()), v_token.clone()], &py_nil()));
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
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_decl.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_sharding(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_pos(pos, kw, 0, "decl", py_missing());
	let mut v_start: PyValue = py_pos(pos, kw, 1, "start", py_missing());
	let mut v_ids: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_mode: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	if py_truthy(&py_get_attr(v_decl.clone(), "shard_mode")) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("sharding は1つだけ書けます。"), v_start.clone()], &py_nil()));
	}
	v_mode = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("sharding の方式")], &py_nil()), "value"));
	if py_truthy(&py_bool(!py_in_strs(v_mode.clone(), &["auto", "manual", "off"]))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("sharding は auto、manual、off のどれかです。"), v_start.clone()], &py_nil()));
	}
	let _ = py_set_attr(v_decl.clone(), "shard_mode", { if py_truthy(&py_bool(py_eq(v_mode.clone(), py_str_lit("off")))) { py_str_lit("") } else { v_mode.clone() } });
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["count", "ids"])) } }) {
		v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
		if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("count")))) {
			v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
			if py_truthy(&{ let tmp2 = py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp2) { tmp2 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()))) } }) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("sharding count の後ろには整数が必要です。"), v_start.clone()], &py_nil()));
			}
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_set_attr(v_decl.clone(), "shard_count", py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
		} else {
			v_ids = py_list_of(vec![]);
			while py_truthy(&py_bool(true)) {
				v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
				if py_truthy(&{ let tmp3 = py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp3) { tmp3 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()))) } }) {
					return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("sharding ids には整数の並びが必要です。"), v_start.clone()], &py_nil()));
				}
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_append(v_ids.clone(), py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
				if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					continue;
				}
				break;
			}
			let _ = py_set_attr(v_decl.clone(), "shard_ids", v_ids.clone());
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_logging(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_pos(pos, kw, 0, "decl", py_missing());
	let mut v_start: PyValue = py_pos(pos, kw, 1, "start", py_missing());
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("logging 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("logging 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("level")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_set_attr(v_decl.clone(), "log_level", py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("logging level")], &py_nil()), "value")));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("format")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_set_attr(v_decl.clone(), "log_format", py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("logging format")], &py_nil()), "value")));
			} else {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("logging の中には level と format だけ書けます。")], &py_nil()));
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_http_settings(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_pos(pos, kw, 0, "decl", py_missing());
	let mut v_start: PyValue = py_pos(pos, kw, 1, "start", py_missing());
	let mut v_token: PyValue = py_nil();
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("http 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("http 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("allow_local")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_extend(py_get_attr(v_decl.clone(), "http_allow_local"), fn_parser_Parser__parse_string_list(v_self.clone(), &[py_str_lit("http allow_local")], &py_nil()));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("allow")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_extend(py_get_attr(v_decl.clone(), "http_allow_hosts"), fn_parser_Parser__parse_string_list(v_self.clone(), &[py_str_lit("http allow")], &py_nil()));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("allow_http")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					let _ = py_set_attr(v_decl.clone(), "http_allow_http", py_bool(true));
				} else {
					if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("timeout")], &py_nil())) {
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
						if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER")))) {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("http timeout の後ろには数値が必要です。"), v_start.clone()], &py_nil()));
						}
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						let _ = py_set_attr(v_decl.clone(), "http_timeout", py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
					} else {
						if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("max_bytes")], &py_nil())) {
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
							if py_truthy(&{ let tmp1 = py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()))) } }) {
								return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("http max_bytes の後ろには整数が必要です。"), v_start.clone()], &py_nil()));
							}
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							let _ = py_set_attr(v_decl.clone(), "http_max_bytes", py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
						} else {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("http の中には allow、allow_local、allow_http、timeout、max_bytes だけ書けます。")], &py_nil()));
						}
					}
				}
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_env_settings(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_pos(pos, kw, 0, "decl", py_missing());
	let mut v_start: PyValue = py_pos(pos, kw, 1, "start", py_missing());
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("env 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("env 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("allow")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_extend(py_get_attr(v_decl.clone(), "env_allow"), fn_parser_Parser__parse_string_list(v_self.clone(), &[py_str_lit("env allow")], &py_nil()));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("override")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_extend(py_get_attr(v_decl.clone(), "env_override"), fn_parser_Parser__parse_string_list(v_self.clone(), &[py_str_lit("env override")], &py_nil()));
			} else {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("env の中には allow と override だけ書けます。")], &py_nil()));
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_speech_settings(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_pos(pos, kw, 0, "decl", py_missing());
	let mut v_start: PyValue = py_pos(pos, kw, 1, "start", py_missing());
	let mut v_token: PyValue = py_nil();
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("speech 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("speech 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("max_chars")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
			if py_truthy(&{ let tmp1 = py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()))) } }) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("speech max_chars の後ろには整数が必要です。"), v_start.clone()], &py_nil()));
			}
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_set_attr(v_decl.clone(), "speech_max_chars", py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("on_exceed")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_set_attr(v_decl.clone(), "speech_on_exceed", py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("speech on_exceed")], &py_nil()), "value")));
			} else {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("speech の中には max_chars と on_exceed だけ書けます。")], &py_nil()));
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_external_commands(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_pos(pos, kw, 0, "decl", py_missing());
	let mut v_start: PyValue = py_pos(pos, kw, 1, "start", py_missing());
	let mut v_allow_token: PyValue = py_nil();
	let mut v_command: PyValue = py_nil();
	let mut v_entry: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("external_commands 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("external_commands 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("allow")], &py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("external_commands の中には allow \"名前\" command \"実行ファイル\" の形だけ書けます。")], &py_nil()));
		}
		v_allow_token = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_name = fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("external_commands allow")], &py_nil())], &py_nil());
		if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("command")], &py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("external_commands allow の後ろには command \"実行ファイル\" が必要です。"), v_allow_token.clone()], &py_nil()));
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_command = fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("external_commands command")], &py_nil())], &py_nil());
		v_entry = py_construct_named("ExternalCommandDecl", &[], &py_kw_pairs(&[("name", v_name.clone()), ("command", v_command.clone()), ("line", py_get_attr(v_allow_token.clone(), "line"))]));
		while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["timeout", "max_output_bytes", "max_input_bytes"])) } }) {
			v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
			v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
			if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER")))) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp3 = String::new();
tmp3.push_str("external_commands ");
py_push_str_of(&mut tmp3, &v_key.clone());
tmp3.push_str(" の後ろには数値が必要です。");
py_string(tmp3)
}, v_allow_token.clone()], &py_nil()));
			}
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("timeout")))) {
				let _ = py_set_attr(v_entry.clone(), "timeout_seconds", py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
			} else {
				if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("max_output_bytes")))) {
					let _ = py_set_attr(v_entry.clone(), "max_output_bytes", py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
				} else {
					let _ = py_set_attr(v_entry.clone(), "max_input_bytes", py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
				}
			}
		}
		let _ = py_append(py_get_attr(v_decl.clone(), "external_commands"), v_entry.clone());
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__fixed_value(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_value: PyValue = py_pos(pos, kw, 0, "value", py_missing());
	let mut v_sign: PyValue = py_pos(pos, kw, 1, "sign", py_int(1));
	let mut v_item: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_result: PyValue = py_nil();
	if py_truthy(&py_bool(py_is_instance_named(v_value.clone(), &["Literal"]))) {
		if py_truthy(&py_bool(py_compare(v_sign.clone(), py_int(0)) < 0)) {
			if py_truthy(&{ let tmp1 = py_unary_op(0, py_bool(py_is_instance_named(py_get_attr(v_value.clone(), "value"), &["int", "float"]))); if py_truthy(&tmp1) { tmp1 } else { py_bool(py_is_instance_named(py_get_attr(v_value.clone(), "value"), &["bool"])) } }) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("default の - は数値にだけ付けられます。")], &py_nil()));
			}
			return py_unary_op(1, py_get_attr(v_value.clone(), "value"));
		}
		return py_get_attr(v_value.clone(), "value");
	}
	if py_truthy(&py_bool(py_compare(v_sign.clone(), py_int(0)) < 0)) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("default の - は数値にだけ付けられます。")], &py_nil()));
	}
	if py_truthy(&py_bool(py_is_instance_named(v_value.clone(), &["RecordLiteral"]))) {
		v_result = py_dict_of(vec![]);
		for tmp2 in py_iter_of(&py_get_attr(v_value.clone(), "items")) {
			let tmp3 = py_unpack(tmp2, 2);
			v_key = tmp3[0].clone();
			v_item = tmp3[1].clone();
			if py_truthy(&py_bool(py_in(v_key.clone(), v_result.clone()))) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp5 = String::new();
tmp5.push_str("default の辞書のキー ");
py_push_str_of(&mut tmp5, &v_key.clone());
tmp5.push_str(" が重なっています。");
py_string(tmp5)
}], &py_nil()));
			}
			let _ = py_set_index(v_result.clone(), v_key.clone(), fn_parser_Parser__fixed_value(v_self.clone(), &[v_item.clone()], &py_nil()));
		}
		return v_result.clone();
	}
	if py_truthy(&py_bool(py_is_instance_named(v_value.clone(), &["ListLiteral"]))) {
		return {
let tmp2 = py_get_attr(v_value.clone(), "items");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_item = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_item.set(tmp3);
	tmp1_out.push(fn_parser_Parser__fixed_value(v_self.clone(), &[v_item.get()], &py_nil()));
}
py_list_of(tmp1_out)
};
	}
	if py_truthy(&{ let tmp6 = py_bool(py_is_instance_named(v_value.clone(), &["Unary"])); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_eq(py_get_attr(v_value.clone(), "op"), py_str_lit("-"))) } }) {
		return fn_parser_Parser__fixed_value(v_self.clone(), &[py_get_attr(v_value.clone(), "operand"), py_unary_op(1, py_int(1))], &py_nil());
	}
	return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("default には固定の値が必要です（例: default 0、default {}、default {a: 1}）。")], &py_nil()));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_string_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_what: PyValue = py_pos(pos, kw, 0, "what", py_missing());
	let mut v_values: PyValue = py_nil();
	v_values = py_list_of(vec![fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[v_what.clone()], &py_nil())], &py_nil())]);
	while py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		let _ = py_append(v_values.clone(), fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[v_what.clone()], &py_nil())], &py_nil()));
	}
	return v_values.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__expect_enum_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_what: PyValue = py_pos(pos, kw, 0, "what", py_missing());
	let mut v_name: PyValue = py_nil();
	v_name = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[v_what.clone()], &py_nil()), "value"));
	while py_truthy(&{ let tmp1 = fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("-")], &py_nil()); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("IDENT"))) } }) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_name = py_aug_op(0, v_name.clone(), py_bin_op(0, py_str_lit("-"), py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"))));
	}
	return v_name.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_ident_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_what: PyValue = py_pos(pos, kw, 0, "what", py_missing());
	let mut v_values: PyValue = py_nil();
	v_values = py_list_of(vec![fn_parser_Parser__expect_enum_name(v_self.clone(), &[v_what.clone()], &py_nil())]);
	while py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		let _ = py_append(v_values.clone(), fn_parser_Parser__expect_enum_name(v_self.clone(), &[v_what.clone()], &py_nil()));
	}
	return v_values.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_presence_tail(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_start: PyValue = py_pos(pos, kw, 0, "start", py_missing());
	let mut v_activity: PyValue = py_nil();
	let mut v_status: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	let mut v_url: PyValue = py_nil();
	v_status = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("プレゼンスの状態")], &py_nil()), "value"));
	v_activity = py_str_lit("");
	v_text = py_str_lit("");
	v_url = py_str_lit("");
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(v_token.clone(), "value"), &["playing", "streaming", "listening", "watching", "competing", "custom"])) } }) {
		v_activity = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
		v_text = fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("アクティビティの文章")], &py_nil())], &py_nil());
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("url")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_url = fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("url")], &py_nil())], &py_nil());
		}
	}
	return py_tuple_of(vec![v_status.clone(), v_activity.clone(), v_text.clone(), v_url.clone()]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_handler(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_declared: PyValue = py_nil();
	let mut v_event_name: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_target: PyValue = py_nil();
	let mut v_target_id: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_event_name = fn_parser_Parser__expect_enum_name(v_self.clone(), &[py_str_lit("イベント名")], &py_nil());
	v_target_id = py_nil();
	if py_truthy(&py_bool(py_in_strs(v_event_name.clone(), &["button", "select", "modal"]))) {
		v_target = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("部品ID")], &py_nil());
		v_target_id = py_to_str_value(py_get_attr(v_target.clone(), "value"));
	}
	v_declared = fn_parser_Parser_parse_declared_block(v_self.clone(), &[], &py_nil());
	return py_construct_named("Handler", &[], &py_kw_pairs(&[("event", v_event_name.clone()), ("body", py_index(v_declared.clone(), py_int(4))), ("line", py_get_attr(v_start.clone(), "line")), ("target_id", v_target_id.clone()), ("permissions", py_index(v_declared.clone(), py_int(0))), ("bot_permissions", py_index(v_declared.clone(), py_int(1))), ("guild_only", py_index(v_declared.clone(), py_int(2))), ("bot_owner_only", py_index(v_declared.clone(), py_int(3)))]));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_declared_block(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_body: PyValue = py_nil();
	let mut v_bot_owner_only: PyValue = py_nil();
	let mut v_bot_permissions: PyValue = py_nil();
	let mut v_guild_only: PyValue = py_nil();
	let mut v_permissions: PyValue = py_nil();
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("ブロック")], &py_nil());
	v_permissions = py_list_of(vec![]);
	v_bot_permissions = py_list_of(vec![]);
	v_guild_only = py_bool(false);
	v_bot_owner_only = py_bool(false);
	v_body = py_list_of(vec![]);
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("ブロックが閉じていません。")], &py_nil()));
		}
		if py_truthy(&{ let tmp1 = py_unary_op(0, v_body.clone()); if !py_truthy(&tmp1) { tmp1 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("permission")], &py_nil()) } }) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_extend(v_permissions.clone(), fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("権限名")], &py_nil()));
		} else {
			if py_truthy(&{ let tmp2 = py_unary_op(0, v_body.clone()); if !py_truthy(&tmp2) { tmp2 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("bot_permission")], &py_nil()) } }) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_extend(v_bot_permissions.clone(), fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("権限名")], &py_nil()));
			} else {
				if py_truthy(&{ let tmp3 = py_unary_op(0, v_body.clone()); if !py_truthy(&tmp3) { tmp3 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("guild_only")], &py_nil()) } }) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					v_guild_only = py_bool(true);
				} else {
					if py_truthy(&{ let tmp4 = py_unary_op(0, v_body.clone()); if !py_truthy(&tmp4) { tmp4 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("bot_owner_only")], &py_nil()) } }) {
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						v_bot_owner_only = py_bool(true);
					} else {
						let _ = py_append(v_body.clone(), fn_parser_Parser_parse_statement(v_self.clone(), &[], &py_nil()));
					}
				}
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return py_tuple_of(vec![v_permissions.clone(), v_bot_permissions.clone(), v_guild_only.clone(), v_bot_owner_only.clone(), v_body.clone()]);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_modal(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_modal: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_suggestion: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("モーダルID")], &py_nil());
	v_modal = py_construct_named("ModalDecl", &[], &py_kw_pairs(&[("id", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("line", py_get_attr(v_start.clone(), "line"))]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("modal 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("modal 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("title")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_set_attr(v_modal.clone(), "title", fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("title")], &py_nil())], &py_nil()));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("field")], &py_nil())) {
				let _ = py_append(py_get_attr(v_modal.clone(), "fields"), fn_parser_Parser_parse_modal_field(v_self.clone(), &[], &py_nil()));
			} else {
				v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
				v_suggestion = py_str_lit("");
				if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT")))) {
					v_suggestion = fn_errors_suggestion_suffix(py_nil(), &[py_to_str_value(py_get_attr(v_token.clone(), "value")), py_tuple_of(vec![py_str_lit("title"), py_str_lit("field")])], &py_nil());
				}
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_bin_op(0, py_str_lit("modal の中には title と field だけ書けます。"), v_suggestion.clone()), v_token.clone()], &py_nil()));
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_modal.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_modal_field(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let v_field_decl = PyCell::new(py_nil());
	let mut v_key: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let v_token = PyCell::new(py_nil());
	v_start = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
	v_name = fn_parser_Parser_expect_new_name(v_self.get(), &[py_str_lit("フィールド名")], &py_nil());
	v_field_decl.set(py_construct_named("ModalField", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("line", py_get_attr(v_start.clone(), "line"))])));
	let _ = fn_parser_Parser_skip_separators(v_self.get(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.get(), &[py_str_lit("{"), py_str_lit("field 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.get(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.get(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.get(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.get(), &[py_str_lit("field 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.get(), &[py_str_lit("label")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
			let _ = py_set_attr(v_field_decl.get(), "label", fn_parser_Parser__plain_string(v_self.get(), &[fn_parser_Parser__expect_string(v_self.get(), &[py_str_lit("label")], &py_nil())], &py_nil()));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.get(), &[py_str_lit("description")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
				let _ = py_set_attr(v_field_decl.get(), "description", fn_parser_Parser__plain_string(v_self.get(), &[fn_parser_Parser__expect_string(v_self.get(), &[py_str_lit("description")], &py_nil())], &py_nil()));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.get(), &[py_str_lit("type")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
					let _ = py_set_attr(v_field_decl.get(), "kind", py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.get(), &[py_str_lit("type")], &py_nil()), "value")));
				} else {
					if py_truthy(&fn_parser_Parser__is_ident(v_self.get(), &[py_str_lit("style")], &py_nil())) {
						let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
						let _ = py_set_attr(v_field_decl.get(), "style", py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.get(), &[py_str_lit("style")], &py_nil()), "value")));
					} else {
						if py_truthy(&fn_parser_Parser__is_ident(v_self.get(), &[py_str_lit("required")], &py_nil())) {
							let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
							let _ = py_set_attr(v_field_decl.get(), "required", py_bool(true));
						} else {
							if py_truthy(&fn_parser_Parser__is_ident(v_self.get(), &[py_str_lit("placeholder")], &py_nil())) {
								let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
								let _ = py_set_attr(v_field_decl.get(), "placeholder", fn_parser_Parser__plain_string(v_self.get(), &[fn_parser_Parser__expect_string(v_self.get(), &[py_str_lit("placeholder")], &py_nil())], &py_nil()));
							} else {
								if py_truthy(&fn_parser_Parser__is_ident(v_self.get(), &[py_str_lit("default")], &py_nil())) {
									let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
									if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.get(), &[], &py_nil()), "kind"), py_str_lit("STRING")))) {
										v_token.set(fn_parser_Parser_advance(v_self.get(), &[], &py_nil()));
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
	let _ = py_set_attr(v_field_decl.get(), "default", fn_parser_Parser__plain_string(v_self.get(), &[v_token.get()], &py_nil()));
	("".to_string(), py_nil())
},
											vec![PyHandler { types: vec!["SabaError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_field_decl = tmp4_v_field_decl.clone();
	let v_self = tmp5_v_self.clone();
	let v_token = tmp6_v_token.clone();
	let v__exc = PyCell::new(v__exc);
	let _ = py_set_attr(v_field_decl.get(), "default_expr", fn_parser_Parser__string_template(v_self.get(), &[v_token.get()], &py_nil()));
	("".to_string(), py_nil())
}) }],
											None);
										if tmp7 == "return" { return tmp8; }
										if tmp7 == "break" { break; }
										if tmp7 == "continue" { continue; }
										let _ = tmp8;
									} else {
										let _ = py_set_attr(v_field_decl.get(), "default_expr", fn_parser_Parser_parse_expression(v_self.get(), &[], &py_nil()));
									}
								} else {
									if py_truthy(&fn_parser_Parser__is_ident(v_self.get(), &[py_str_lit("option")], &py_nil())) {
										let _ = py_append(py_get_attr(v_field_decl.get(), "options"), fn_parser_Parser__parse_select_option(v_self.get(), &[], &py_nil()));
									} else {
										if py_truthy(&fn_parser_Parser__is_ident(v_self.get(), &[py_str_lit("channel_types")], &py_nil())) {
											let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
											let _ = py_set_attr(v_field_decl.get(), "channel_types", fn_parser_Parser__parse_ident_list(v_self.get(), &[py_str_lit("チャンネルの種類")], &py_nil()));
										} else {
											if py_truthy(&fn_parser_Parser__is_ident(v_self.get(), &[py_str_lit("extensions")], &py_nil())) {
												let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
												let _ = py_set_attr(v_field_decl.get(), "extensions", fn_parser_Parser__parse_ident_list(v_self.get(), &[py_str_lit("拡張子")], &py_nil()));
											} else {
												if py_truthy(&{ let tmp9 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.get(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp9) { tmp9 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.get(), &[], &py_nil()), "value"), &["min_length", "max_length", "min_values", "max_values", "max_size"])) } }) {
													v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.get(), &[], &py_nil()), "value"));
													v_token.set(fn_parser_Parser_peek(v_self.get(), &[], &py_nil()));
													if py_truthy(&{ let tmp10 = py_bool(!py_eq(py_get_attr(v_token.get(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp10) { tmp10 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_token.get(), "value")], &py_nil()))) } }) {
														return py_raise_value(fn_parser_Parser_error(v_self.get(), &[{
let mut tmp12 = String::new();
py_push_str_of(&mut tmp12, &v_key.clone());
tmp12.push_str(" の後ろには整数が必要です。");
py_string(tmp12)
}], &py_nil()));
													}
													let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
													let _ = py_set_attr_call(v_field_decl.get(), v_key.clone(), py_builtin("int", &[py_get_attr(v_token.get(), "value")], &py_nil()));
												} else {
													return py_raise_value(fn_parser_Parser_error(v_self.get(), &[py_str_lit("field の中には label、description、type、style、required、placeholder、default、option、channel_types、extensions、min_length、max_length、min_values、max_values、max_size だけ書けます。")], &py_nil()));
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
		let _ = fn_parser_Parser_skip_separators(v_self.get(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.get(), &[], &py_nil());
	return v_field_decl.get();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__expect_string(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_what: PyValue = py_pos(pos, kw, 0, "what", py_missing());
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("STRING")))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_what.clone());
tmp2.push_str(" の後ろには文字列が必要です。");
py_string(tmp2)
}], &py_nil()));
	}
	return fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_store(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v__: PyValue = py_nil();
	let mut v_decl: PyValue = py_nil();
	let mut v_field_decl: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_scope: PyValue = py_nil();
	let mut v_shared: PyValue = py_nil();
	let mut v_sign: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_type_token: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_shared = py_bool(false);
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("shared")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_shared = py_bool(true);
	}
	v_scope = fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("store の範囲")], &py_nil());
	if py_truthy(&py_bool(!py_in_strs(py_to_str_value(py_get_attr(v_scope.clone(), "value")), &["guild", "member", "global"]))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("store の範囲は guild、member、global のどれかです。共有する場合は store shared member のように書いてください。"), v_scope.clone()], &py_nil()));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("shared")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_shared = py_bool(true);
	}
	v_decl = py_construct_named("StoreDecl", &[], &py_kw_pairs(&[("scope", py_to_str_value(py_get_attr(v_scope.clone(), "value"))), ("line", py_get_attr(v_start.clone(), "line")), ("shared", v_shared.clone())]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("store 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("store 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("store の項目名")], &py_nil());
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit(":"), py_str_lit("store の項目")], &py_nil());
		v_type_token = fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("store の型")], &py_nil());
		v_field_decl = py_construct_named("StoreField", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("type_name", py_to_str_value(py_get_attr(v_type_token.clone(), "value"))), ("line", py_get_attr(v_name.clone(), "line"))]));
		for tmp1 in py_iter_of(&py_builtin("range", &[py_int(2)], &py_nil())) {
			v__ = tmp1;
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("shared")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_set_attr(v_field_decl.clone(), "shared", py_bool(true));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("default")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					v_sign = py_int(1);
					if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("-")], &py_nil())) {
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						v_sign = py_unary_op(1, py_int(1));
					}
					v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
					let _ = py_set_attr(v_field_decl.clone(), "default", fn_parser_Parser__fixed_value(v_self.clone(), &[v_value.clone(), v_sign.clone()], &py_nil()));
					let _ = py_set_attr(v_field_decl.clone(), "has_default", py_bool(true));
				} else {
					break;
				}
			}
		}
		let _ = py_append(py_get_attr(v_decl.clone(), "fields"), v_field_decl.clone());
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_decl.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_schedule(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_nil();
	let mut v_factors: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_seen_scope: PyValue = py_nil();
	let mut v_seen_timing: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	let mut v_unit: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("schedule 名")], &py_nil());
	v_decl = py_construct_named("ScheduleDecl", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("line", py_get_attr(v_start.clone(), "line"))]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("schedule 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	v_seen_timing = py_bool(false);
	v_seen_scope = py_bool(false);
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("schedule 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp1 = py_unary_op(0, py_get_attr(v_decl.clone(), "body")); if !py_truthy(&tmp1) { tmp1 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("permission")], &py_nil()) } }) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_extend(py_get_attr(v_decl.clone(), "permissions"), fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("権限名")], &py_nil()));
		} else {
			if py_truthy(&{ let tmp2 = py_unary_op(0, py_get_attr(v_decl.clone(), "body")); if !py_truthy(&tmp2) { tmp2 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("bot_permission")], &py_nil()) } }) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_extend(py_get_attr(v_decl.clone(), "bot_permissions"), fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("権限名")], &py_nil()));
			} else {
				if py_truthy(&{ let tmp3 = py_unary_op(0, py_get_attr(v_decl.clone(), "body")); if !py_truthy(&tmp3) { tmp3 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("bot_owner_only")], &py_nil()) } }) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					let _ = py_set_attr(v_decl.clone(), "bot_owner_only", py_bool(true));
				} else {
					if py_truthy(&{ let tmp4 = py_unary_op(0, py_get_attr(v_decl.clone(), "body")); if !py_truthy(&tmp4) { tmp4 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("daily")], &py_nil()) } }) {
						if py_truthy(&v_seen_timing.clone()) {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("daily と every はどちらか1つだけ書けます。"), v_start.clone()], &py_nil()));
						}
						v_seen_timing = py_bool(true);
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("at")], &py_nil()))) {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("daily の後ろには at \"HH:MM\" が必要です。")], &py_nil()));
						}
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						let _ = py_set_attr(v_decl.clone(), "kind", py_str_lit("daily"));
						let _ = py_set_attr(v_decl.clone(), "time_text", fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("daily at")], &py_nil())], &py_nil()));
						if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("timezone")], &py_nil())) {
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							let _ = py_set_attr(v_decl.clone(), "timezone_name", fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("timezone")], &py_nil())], &py_nil()));
						}
					} else {
						if py_truthy(&{ let tmp5 = py_unary_op(0, py_get_attr(v_decl.clone(), "body")); if !py_truthy(&tmp5) { tmp5 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("every")], &py_nil()) } }) {
							if py_truthy(&v_seen_timing.clone()) {
								return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("daily と every はどちらか1つだけ書けます。"), v_start.clone()], &py_nil()));
							}
							v_seen_timing = py_bool(true);
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
							if py_truthy(&{ let tmp6 = py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp6) { tmp6 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()))) } }) {
								return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("every の後ろには整数が必要です。")], &py_nil()));
							}
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							v_unit = fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("every の単位")], &py_nil());
							v_factors = py_dict_of(vec![py_str_lit("seconds"), py_int(1), py_str_lit("minutes"), py_int(60), py_str_lit("hours"), py_int(3600), py_str_lit("days"), py_int(86400)]);
							if py_truthy(&py_bool(!py_in(py_to_str_value(py_get_attr(v_unit.clone(), "value")), v_factors.clone()))) {
								return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("every の単位は seconds、minutes、hours、days のどれかです。"), v_unit.clone()], &py_nil()));
							}
							let _ = py_set_attr(v_decl.clone(), "kind", py_str_lit("interval"));
							let _ = py_set_attr(v_decl.clone(), "interval_seconds", py_bin_op(2, py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()), py_index(v_factors.clone(), py_to_str_value(py_get_attr(v_unit.clone(), "value")))));
						} else {
							if py_truthy(&{ let tmp7 = py_unary_op(0, py_get_attr(v_decl.clone(), "body")); if !py_truthy(&tmp7) { tmp7 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("global")], &py_nil()) } }) {
								if py_truthy(&v_seen_scope.clone()) {
									return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("実行範囲が重なっています。"), v_start.clone()], &py_nil()));
								}
								v_seen_scope = py_bool(true);
								let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
								let _ = py_set_attr(v_decl.clone(), "per_guild", py_bool(false));
							} else {
								if py_truthy(&{ let tmp8 = py_unary_op(0, py_get_attr(v_decl.clone(), "body")); if !py_truthy(&tmp8) { tmp8 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("per")], &py_nil()) } }) {
									if py_truthy(&v_seen_scope.clone()) {
										return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("実行範囲が重なっています。"), v_start.clone()], &py_nil()));
									}
									v_seen_scope = py_bool(true);
									let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
									if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("guild")], &py_nil()))) {
										return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("per の後ろには guild が必要です。")], &py_nil()));
									}
									let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
									let _ = py_set_attr(v_decl.clone(), "per_guild", py_bool(true));
								} else {
									let _ = py_append(py_get_attr(v_decl.clone(), "body"), fn_parser_Parser_parse_statement(v_self.clone(), &[], &py_nil()));
								}
							}
						}
					}
				}
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	if py_truthy(&py_unary_op(0, v_seen_timing.clone())) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("schedule には daily at \"HH:MM\" か every のどちらかが必要です。"), v_start.clone()], &py_nil()));
	}
	return v_decl.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_params(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_what: PyValue = py_pos(pos, kw, 0, "what", py_missing());
	let mut v_param: PyValue = py_nil();
	let mut v_params: PyValue = py_nil();
	let mut v_type_name: PyValue = py_nil();
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("("), v_what.clone()], &py_nil());
	v_params = py_list_of(vec![]);
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	if py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(")")], &py_nil()))) {
		while py_truthy(&py_bool(true)) {
			v_param = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("引数名")], &py_nil());
			v_type_name = py_str_lit("unknown");
			if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(":")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				v_type_name = fn_parser_Parser__expect_enum_name(v_self.clone(), &[py_str_lit("引数の型")], &py_nil());
			}
			let _ = py_append(v_params.clone(), py_tuple_of(vec![py_to_str_value(py_get_attr(v_param.clone(), "value")), v_type_name.clone()]));
			let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
			if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
				continue;
			}
			break;
		}
	}
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit(")"), v_what.clone()], &py_nil());
	return v_params.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_function(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_declared: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_params: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("関数名")], &py_nil());
	v_params = fn_parser_Parser__parse_params(v_self.clone(), &[py_str_lit("関数宣言")], &py_nil());
	v_declared = fn_parser_Parser_parse_declared_block(v_self.clone(), &[], &py_nil());
	return py_construct_named("FunctionDecl", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("params", v_params.clone()), ("body", py_index(v_declared.clone(), py_int(4))), ("line", py_get_attr(v_start.clone(), "line")), ("permissions", py_index(v_declared.clone(), py_int(0))), ("bot_permissions", py_index(v_declared.clone(), py_int(1))), ("guild_only", py_index(v_declared.clone(), py_int(2))), ("bot_owner_only", py_index(v_declared.clone(), py_int(3)))]));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_reminder(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_declared: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_params: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("reminder 名")], &py_nil());
	v_params = py_list_of(vec![]);
	if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("(")], &py_nil())) {
		v_params = fn_parser_Parser__parse_params(v_self.clone(), &[py_str_lit("reminder 宣言")], &py_nil());
	}
	v_declared = fn_parser_Parser_parse_declared_block(v_self.clone(), &[], &py_nil());
	return py_construct_named("ReminderDecl", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("params", v_params.clone()), ("body", py_index(v_declared.clone(), py_int(4))), ("line", py_get_attr(v_start.clone(), "line")), ("permissions", py_index(v_declared.clone(), py_int(0))), ("bot_permissions", py_index(v_declared.clone(), py_int(1))), ("guild_only", py_index(v_declared.clone(), py_int(2))), ("bot_owner_only", py_index(v_declared.clone(), py_int(3)))]));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_history(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_decl: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_seen_limit: PyValue = py_nil();
	let mut v_shared: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_suggestion: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_shared = py_bool(false);
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("shared")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_shared = py_bool(true);
	}
	v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("履歴名")], &py_nil());
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("shared")], &py_nil())) {
		if py_truthy(&v_shared.clone()) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("shared が重なっています。"), v_start.clone()], &py_nil()));
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_shared = py_bool(true);
	}
	v_decl = py_construct_named("HistoryDecl", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("line", py_get_attr(v_start.clone(), "line")), ("shared", v_shared.clone())]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("history 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	v_seen_limit = py_bool(false);
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("history 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("shared")], &py_nil())) {
			if py_truthy(&py_get_attr(v_decl.clone(), "shared")) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("shared が重なっています。"), v_start.clone()], &py_nil()));
			}
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_set_attr(v_decl.clone(), "shared", py_bool(true));
			let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
			continue;
		}
		if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("limit")], &py_nil()))) {
			v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
			v_suggestion = py_str_lit("");
			if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT")))) {
				v_suggestion = fn_errors_suggestion_suffix(py_nil(), &[py_to_str_value(py_get_attr(v_token.clone(), "value")), py_tuple_of(vec![py_str_lit("limit"), py_str_lit("shared")])], &py_nil());
			}
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_bin_op(0, py_str_lit("history の中には limit と shared だけ書けます。"), v_suggestion.clone()), v_token.clone()], &py_nil()));
		}
		if py_truthy(&v_seen_limit.clone()) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("limit が重なっています。"), v_start.clone()], &py_nil()));
		}
		v_seen_limit = py_bool(true);
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
		if py_truthy(&{ let tmp1 = py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()))) } }) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("limit の後ろには整数が必要です。")], &py_nil()));
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		let _ = py_set_attr(v_decl.clone(), "limit", py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_decl.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_command_name(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_what: PyValue = py_pos(pos, kw, 0, "what", py_missing());
	let mut v_command_name: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_part: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("STRING")))) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return fn_parser_Parser__plain_string(v_self.clone(), &[v_token.clone()], &py_nil());
	}
	v_name = fn_parser_Parser_expect_ident(v_self.clone(), &[v_what.clone()], &py_nil());
	v_command_name = py_to_str_value(py_get_attr(v_name.clone(), "value"));
	while py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("-")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_part = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_bool(py_eq(py_get_attr(v_part.clone(), "kind"), py_str_lit("IDENT")))) {
			v_command_name = py_aug_op(0, v_command_name.clone(), py_bin_op(0, py_str_lit("-"), py_to_str_value(py_get_attr(v_part.clone(), "value"))));
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		} else {
			if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_part.clone(), "kind"), py_str_lit("NUMBER"))); if !py_truthy(&tmp1) { tmp1 } else { py_is_integer(py_builtin("float", &[py_get_attr(v_part.clone(), "value")], &py_nil())) } }) {
				v_command_name = py_aug_op(0, v_command_name.clone(), py_bin_op(0, py_str_lit("-"), py_to_str_value(py_builtin("int", &[py_get_attr(v_part.clone(), "value")], &py_nil()))));
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			} else {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("コマンド名の - の後ろには名前が必要です。"), v_part.clone()], &py_nil()));
			}
		}
	}
	return v_command_name.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_locale(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_locale: PyValue = py_nil();
	let mut v_part: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("ロケール")], &py_nil());
	v_locale = py_to_str_value(py_get_attr(v_token.clone(), "value"));
	while py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("-")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_part = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_bool(py_eq(py_get_attr(v_part.clone(), "kind"), py_str_lit("IDENT")))) {
			v_locale = py_aug_op(0, v_locale.clone(), py_bin_op(0, py_str_lit("-"), py_to_str_value(py_get_attr(v_part.clone(), "value"))));
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		} else {
			if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_part.clone(), "kind"), py_str_lit("NUMBER"))); if !py_truthy(&tmp1) { tmp1 } else { py_is_integer(py_builtin("float", &[py_get_attr(v_part.clone(), "value")], &py_nil())) } }) {
				v_locale = py_aug_op(0, v_locale.clone(), py_bin_op(0, py_str_lit("-"), py_to_str_value(py_builtin("int", &[py_get_attr(v_part.clone(), "value")], &py_nil()))));
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			} else {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("ロケールの - の後ろには名前が必要です。"), v_part.clone()], &py_nil()));
			}
		}
	}
	return v_locale.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_localization(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_target: PyValue = py_pos(pos, kw, 0, "target", py_missing());
	let mut v_kind: PyValue = py_pos(pos, kw, 1, "kind", py_missing());
	let mut v_locale: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_table: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_locale = fn_parser_Parser__parse_locale(v_self.clone(), &[], &py_nil());
	v_text = fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[{
let mut tmp4 = String::new();
py_push_str_of(&mut tmp4, &v_kind.clone());
tmp4.push_str("_localization");
py_string(tmp4)
}], &py_nil())], &py_nil());
	v_table = py_get_attr_call(v_target.clone(), {
let mut tmp5 = String::new();
py_push_str_of(&mut tmp5, &v_kind.clone());
tmp5.push_str("_localizations");
py_string(tmp5)
}, py_nil(), false);
	if py_truthy(&py_bool(py_in(v_locale.clone(), v_table.clone()))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp7 = String::new();
py_push_str_of(&mut tmp7, &v_kind.clone());
tmp7.push_str("_localization ");
py_push_str_of(&mut tmp7, &v_locale.clone());
tmp7.push_str(" が重なっています。");
py_string(tmp7)
}, v_start.clone()], &py_nil()));
	}
	let _ = py_set_index(v_table.clone(), v_locale.clone(), v_text.clone());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_cooldown(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_target: PyValue = py_pos(pos, kw, 0, "target", py_missing());
	let mut v_factors: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_rate: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	let mut v_unit: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER")))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("cooldown の後ろには数値が必要です。")], &py_nil()));
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_unit = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("cooldown の単位")], &py_nil()), "value"));
	v_factors = py_dict_of(vec![py_str_lit("seconds"), py_int(1), py_str_lit("minutes"), py_int(60), py_str_lit("hours"), py_int(3600)]);
	if py_truthy(&py_bool(!py_in(v_unit.clone(), v_factors.clone()))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("cooldown の単位は seconds、minutes、hours のどれかです。"), v_start.clone()], &py_nil()));
	}
	let _ = py_set_attr(v_target.clone(), "cooldown_seconds", py_bin_op(2, py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()), py_index(v_factors.clone(), v_unit.clone())));
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["per", "rate"])) } }) {
		v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
		if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("per")))) {
			let _ = py_set_attr(v_target.clone(), "cooldown_scope", py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("cooldown の範囲")], &py_nil()), "value")));
		} else {
			v_rate = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
			if py_truthy(&{ let tmp2 = py_bool(!py_eq(py_get_attr(v_rate.clone(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp2) { tmp2 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_rate.clone(), "value")], &py_nil()))) } }) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("rate の後ろには整数が必要です。")], &py_nil()));
			}
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_set_attr(v_target.clone(), "cooldown_rate", py_builtin("int", &[py_get_attr(v_rate.clone(), "value")], &py_nil()));
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_command_header(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_target: PyValue = py_pos(pos, kw, 0, "target", py_missing());
	let mut v_in_group: PyValue = py_kw(kw, "in_group", py_bool(false));
	let mut v_allow_description: PyValue = py_kw(kw, "allow_description", py_bool(true));
	let mut v_text: PyValue = py_nil();
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "value"), &["=", "+=", "-="])) } }) {
		return py_bool(false);
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("permission")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		let _ = py_extend(py_get_attr(v_target.clone(), "permissions"), fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("権限名")], &py_nil()));
		return py_bool(true);
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("bot_permission")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		let _ = py_extend(py_get_attr(v_target.clone(), "bot_permissions"), fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("権限名")], &py_nil()));
		return py_bool(true);
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("bot_owner_only")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		let _ = py_set_attr(v_target.clone(), "bot_owner_only", py_bool(true));
		return py_bool(true);
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("guild_only")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		let _ = py_set_attr(v_target.clone(), "guild_only", py_bool(true));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp2 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("description")], &py_nil()); if !py_truthy(&tmp2) { tmp2 } else { v_allow_description.clone() } }) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_text = fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("description")], &py_nil())], &py_nil());
		if py_truthy(&py_get_attr(v_target.clone(), "description")) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("description は1つだけ書けます。")], &py_nil()));
		}
		let _ = py_set_attr(v_target.clone(), "description", v_text.clone());
		return py_bool(true);
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("name_localization")], &py_nil())) {
		let _ = fn_parser_Parser__parse_localization(v_self.clone(), &[v_target.clone(), py_str_lit("name")], &py_nil());
		return py_bool(true);
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("description_localization")], &py_nil())) {
		if py_truthy(&py_unary_op(0, v_allow_description.clone())) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("ここには description_localization を書けません。")], &py_nil()));
		}
		let _ = fn_parser_Parser__parse_localization(v_self.clone(), &[v_target.clone(), py_str_lit("description")], &py_nil());
		return py_bool(true);
	}
	if py_truthy(&{ let tmp3 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("contexts")], &py_nil()); if !py_truthy(&tmp3) { tmp3 } else { py_unary_op(0, fn_parser_Parser__next_is_symbol(v_self.clone(), &[py_str_lit("=")], &py_nil())) } }) {
		if py_truthy(&v_in_group.clone()) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("グループ内のコマンドには contexts を書けません。command_group へ書いてください。")], &py_nil()));
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_bool(!py_is(py_get_attr(v_target.clone(), "contexts"), py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("contexts は1つだけ書けます。")], &py_nil()));
		}
		let _ = py_set_attr(v_target.clone(), "contexts", fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("実行文脈")], &py_nil()));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp4 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("installs")], &py_nil()); if !py_truthy(&tmp4) { tmp4 } else { py_unary_op(0, fn_parser_Parser__next_is_symbol(v_self.clone(), &[py_str_lit("=")], &py_nil())) } }) {
		if py_truthy(&v_in_group.clone()) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("グループ内のコマンドには installs を書けません。command_group へ書いてください。")], &py_nil()));
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_bool(!py_is(py_get_attr(v_target.clone(), "installs"), py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("installs は1つだけ書けます。")], &py_nil()));
		}
		let _ = py_set_attr(v_target.clone(), "installs", fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("インストール種別")], &py_nil()));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp5 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("guilds")], &py_nil()); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("STRING"))) } }) {
		if py_truthy(&v_in_group.clone()) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("グループ内のコマンドには guilds を書けません。command_group へ書いてください。")], &py_nil()));
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_get_attr(v_target.clone(), "guild_ids")) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("guilds は1つだけ書けます。")], &py_nil()));
		}
		let _ = py_set_attr(v_target.clone(), "guild_ids", fn_parser_Parser__parse_string_list(v_self.clone(), &[py_str_lit("guilds")], &py_nil()));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp6 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("only_in_channels")], &py_nil()); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("STRING"))) } }) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_get_attr(v_target.clone(), "channel_ids")) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("only_in_channels は1つだけ書けます。")], &py_nil()));
		}
		let _ = py_set_attr(v_target.clone(), "channel_ids", fn_parser_Parser__parse_string_list(v_self.clone(), &[py_str_lit("only_in_channels")], &py_nil()));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp7 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("only_in_channel_env")], &py_nil()); if !py_truthy(&tmp7) { tmp7 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("STRING"))) } }) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_get_attr(v_target.clone(), "channel_env")) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("only_in_channel_env は1つだけ書けます。")], &py_nil()));
		}
		let _ = py_set_attr(v_target.clone(), "channel_env", fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("only_in_channel_env")], &py_nil())], &py_nil()));
		return py_bool(true);
	}
	if py_truthy(&{ let tmp8 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("cooldown")], &py_nil()); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("NUMBER"))) } }) {
		if py_truthy(&py_bool(!py_is(py_get_attr(v_target.clone(), "cooldown_seconds"), py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("cooldown は1つだけ書けます。")], &py_nil()));
		}
		let _ = fn_parser_Parser__parse_cooldown(v_self.clone(), &[v_target.clone()], &py_nil());
		return py_bool(true);
	}
	return py_bool(false);
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_command(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_in_group: PyValue = py_pos(pos, kw, 0, "in_group", py_bool(false));
	let mut v_command: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_command = py_construct_named("Command", &[], &py_kw_pairs(&[("name", fn_parser_Parser__parse_command_name(v_self.clone(), &[py_str_lit("コマンド名")], &py_nil())), ("line", py_get_attr(v_start.clone(), "line"))]));
	let _ = fn_parser_Parser__parse_command_body(v_self.clone(), &[v_command.clone(), v_start.clone()], &py_kw_pairs(&[("in_group", v_in_group.clone())]));
	return v_command.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_command_body(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_command: PyValue = py_pos(pos, kw, 0, "command", py_missing());
	let mut v_start: PyValue = py_pos(pos, kw, 1, "start", py_missing());
	let mut v_in_group: PyValue = py_kw(kw, "in_group", py_bool(false));
	let mut v_allow_options: PyValue = py_kw(kw, "allow_options", py_bool(true));
	let mut v_allow_description: PyValue = py_kw(kw, "allow_description", py_bool(true));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("command 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("command 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&{ let tmp1 = py_unary_op(0, py_get_attr(v_command.clone(), "body")); if !py_truthy(&tmp1) { tmp1 } else { fn_parser_Parser__parse_command_header(v_self.clone(), &[v_command.clone()], &py_kw_pairs(&[("in_group", v_in_group.clone()), ("allow_description", v_allow_description.clone())])) } }) {
		} else {
			if py_truthy(&{ let tmp2 = py_unary_op(0, py_get_attr(v_command.clone(), "body")); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("option")], &py_nil()); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = v_allow_options.clone(); if !py_truthy(&tmp4) { tmp4 } else { py_unary_op(0, { let tmp5 = py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "value"), &["=", "+=", "-="])) } }) } } } } } }) {
				let _ = py_append(py_get_attr(v_command.clone(), "options"), fn_parser_Parser_parse_option(v_self.clone(), &[], &py_nil()));
			} else {
				if py_truthy(&{ let tmp6 = py_unary_op(0, py_get_attr(v_command.clone(), "body")); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("prefix"))); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("aliases")], &py_nil()); if !py_truthy(&tmp8) { tmp8 } else { py_unary_op(0, fn_parser_Parser__next_is_symbol(v_self.clone(), &[py_str_lit("=")], &py_nil())) } } } } } }) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					while py_truthy(&py_bool(true)) {
						let _ = py_append(py_get_attr(v_command.clone(), "aliases"), fn_parser_Parser__parse_command_name(v_self.clone(), &[py_str_lit("別名")], &py_nil()));
						if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							continue;
						}
						break;
					}
				} else {
					if py_truthy(&{ let tmp9 = py_unary_op(0, py_get_attr(v_command.clone(), "body")); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_bool(py_eq(py_get_attr(v_command.clone(), "kind"), py_str_lit("prefix"))); if !py_truthy(&tmp10) { tmp10 } else { { let tmp11 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("prefix")], &py_nil()); if !py_truthy(&tmp11) { tmp11 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("STRING"))) } } } } } }) {
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						if py_truthy(&py_bool(!py_is(py_get_attr(v_command.clone(), "prefix"), py_nil()))) {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("prefix は1つだけ書けます。"), v_start.clone()], &py_nil()));
						}
						let _ = py_set_attr(v_command.clone(), "prefix", fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("prefix")], &py_nil())], &py_nil()));
					} else {
						if py_truthy(&{ let tmp12 = py_unary_op(0, py_get_attr(v_command.clone(), "body")); if !py_truthy(&tmp12) { tmp12 } else { { let tmp13 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("option")], &py_nil()); if !py_truthy(&tmp13) { tmp13 } else { py_unary_op(0, { let tmp14 = py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp14) { tmp14 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "value"), &["=", "+=", "-="])) } }) } } } }) {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("ここには option を書けません。"), v_start.clone()], &py_nil()));
						} else {
							if py_truthy(&{ let tmp15 = py_unary_op(0, py_get_attr(v_command.clone(), "body")); if !py_truthy(&tmp15) { tmp15 } else { { let tmp16 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("description")], &py_nil()); if !py_truthy(&tmp16) { tmp16 } else { py_unary_op(0, { let tmp17 = py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp17) { tmp17 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "value"), &["=", "+=", "-="])) } }) } } } }) {
								return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("ここには description を書けません。"), v_start.clone()], &py_nil()));
							} else {
								let _ = py_append(py_get_attr(v_command.clone(), "body"), fn_parser_Parser_parse_statement(v_self.clone(), &[], &py_nil()));
							}
						}
					}
				}
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_command_group(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_depth: PyValue = py_pos(pos, kw, 0, "depth", py_int(1));
	let mut v_group: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_group = py_construct_named("CommandGroup", &[], &py_kw_pairs(&[("name", fn_parser_Parser__parse_command_name(v_self.clone(), &[py_str_lit("グループ名")], &py_nil())), ("line", py_get_attr(v_start.clone(), "line"))]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("command_group 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("command_group 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("command")], &py_nil())) {
			let _ = py_append(py_get_attr(v_group.clone(), "commands"), fn_parser_Parser_parse_command(v_self.clone(), &[], &py_kw_pairs(&[("in_group", py_bool(true))])));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("command_group")], &py_nil())) {
				if py_truthy(&py_bool(py_compare(v_depth.clone(), py_int(2)) >= 0)) {
					return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("command_group は2階層までです（例: /config admin reset）。"), v_start.clone()], &py_nil()));
				}
				let _ = py_append(py_get_attr(v_group.clone(), "groups"), fn_parser_Parser_parse_command_group(v_self.clone(), &[], &py_kw_pairs(&[("depth", py_bin_op(0, v_depth.clone(), py_int(1)))])));
			} else {
				if py_truthy(&py_unary_op(0, fn_parser_Parser__parse_command_header(v_self.clone(), &[v_group.clone()], &py_kw_pairs(&[("in_group", py_bool(py_compare(v_depth.clone(), py_int(1)) > 0))])))) {
					return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("command_group の中には description、permission、bot_permission、bot_owner_only、guild_only、contexts、installs、guilds、cooldown、only_in_channels、only_in_channel_env、command、command_group だけ書けます。")], &py_nil()));
				}
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_group.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_context_menu(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_command: PyValue = py_nil();
	let mut v_kind: PyValue = py_nil();
	let mut v_kind_token: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_kind_token = fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("context_menu の種類")], &py_nil());
	v_kind = py_to_str_value(py_get_attr(v_kind_token.clone(), "value"));
	if py_truthy(&py_bool(!py_in_strs(v_kind.clone(), &["user", "message"]))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("context_menu の種類は user か message です。"), v_kind_token.clone()], &py_nil()));
	}
	v_name = fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("context_menu 名")], &py_nil())], &py_nil());
	v_command = py_construct_named("Command", &[], &py_kw_pairs(&[("name", v_name.clone()), ("line", py_get_attr(v_start.clone(), "line")), ("kind", {
let mut tmp1 = String::new();
tmp1.push_str("context_");
py_push_str_of(&mut tmp1, &v_kind.clone());
py_string(tmp1)
})]));
	let _ = fn_parser_Parser__parse_command_body(v_self.clone(), &[v_command.clone(), v_start.clone()], &py_kw_pairs(&[("allow_options", py_bool(false)), ("allow_description", py_bool(false))]));
	return v_command.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_prefix_command(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_command: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_command = py_construct_named("Command", &[], &py_kw_pairs(&[("name", fn_parser_Parser__parse_command_name(v_self.clone(), &[py_str_lit("コマンド名")], &py_nil())), ("line", py_get_attr(v_start.clone(), "line")), ("kind", py_str_lit("prefix"))]));
	let _ = fn_parser_Parser__parse_command_body(v_self.clone(), &[v_command.clone(), v_start.clone()], &py_nil());
	return v_command.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_option(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_key: PyValue = py_nil();
	let mut v_option: PyValue = py_nil();
	let mut v_option_name: PyValue = py_nil();
	let mut v_sign: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	let mut v_type_name: PyValue = py_nil();
	let mut v_type_token: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("STRING")))) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_option_name = fn_parser_Parser__plain_string(v_self.clone(), &[v_token.clone()], &py_nil());
		if py_truthy(&py_unary_op(0, py_call(py_module_attr_lit("re", "fullmatch"), &[py_str_lit("[A-Za-z_][A-Za-z0-9_]*"), v_option_name.clone()], &py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("引用符で書くオプション名は、英字か _ で始まる英数字と _ だけにしてください（本文でそのまま参照するため）。"), v_token.clone()], &py_nil()));
		}
	} else {
		v_option_name = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("オプション名")], &py_nil()), "value"));
	}
	if py_truthy(&py_bool(py_in(v_option_name.clone(), G_PARSER_OPERATOR_WORDS.with(|c| c.borrow().clone())))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &v_option_name.clone());
tmp2.push_str(" は演算子・固定値のためオプション名に使えません。");
py_string(tmp2)
}, v_token.clone()], &py_nil()));
	}
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit(":"), py_str_lit("option 宣言")], &py_nil());
	v_type_token = fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("オプションの型")], &py_nil());
	v_type_name = py_to_str_value(py_get_attr(v_type_token.clone(), "value"));
	while py_truthy(&{ let tmp3 = fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("-")], &py_nil()); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("IDENT"))) } }) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_type_name = py_aug_op(0, v_type_name.clone(), py_bin_op(0, py_str_lit("-"), py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"))));
	}
	v_option = py_construct_named("Option", &[], &py_kw_pairs(&[("name", v_option_name.clone()), ("type_name", v_type_name.clone()), ("line", py_get_attr(v_start.clone(), "line"))]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("option 宣言")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("option 宣言が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("description")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_set_attr(v_option.clone(), "description", fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("description")], &py_nil())], &py_nil()));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("name_localization")], &py_nil())) {
				let _ = fn_parser_Parser__parse_localization(v_self.clone(), &[v_option.clone(), py_str_lit("name")], &py_nil());
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("description_localization")], &py_nil())) {
					let _ = fn_parser_Parser__parse_localization(v_self.clone(), &[v_option.clone(), py_str_lit("description")], &py_nil());
				} else {
					if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("required")], &py_nil())) {
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						let _ = py_set_attr(v_option.clone(), "required", py_bool(true));
					} else {
						if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("default")], &py_nil())) {
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							v_sign = py_int(1);
							if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("-")], &py_nil())) {
								let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
								v_sign = py_unary_op(1, py_int(1));
							}
							v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
							if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["Literal"])))) {
								return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("default には固定の値が必要です。")], &py_nil()));
							}
							let _ = py_set_attr(v_option.clone(), "default", { if py_truthy(&py_bool(py_compare(v_sign.clone(), py_int(0)) < 0)) { py_bin_op(2, v_sign.clone(), py_get_attr(v_value.clone(), "value")) } else { py_get_attr(v_value.clone(), "value") } });
							let _ = py_set_attr(v_option.clone(), "has_default", py_bool(true));
						} else {
							if py_truthy(&{ let tmp4 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("min")], &py_nil()); if py_truthy(&tmp4) { tmp4 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("max")], &py_nil()) } }) {
								v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
								v_sign = py_int(1);
								if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("-")], &py_nil())) {
									let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
									v_sign = py_unary_op(1, py_int(1));
								}
								v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
								if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER")))) {
									return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp6 = String::new();
py_push_str_of(&mut tmp6, &v_key.clone());
tmp6.push_str(" の後ろには数値が必要です。");
py_string(tmp6)
}], &py_nil()));
								}
								let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
								if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("min")))) {
									let _ = py_set_attr(v_option.clone(), "minimum", py_bin_op(2, v_sign.clone(), py_get_attr(v_token.clone(), "value")));
								} else {
									let _ = py_set_attr(v_option.clone(), "maximum", py_bin_op(2, v_sign.clone(), py_get_attr(v_token.clone(), "value")));
								}
							} else {
								if py_truthy(&{ let tmp7 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("min_length")], &py_nil()); if py_truthy(&tmp7) { tmp7 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("max_length")], &py_nil()) } }) {
									v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
									v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
									if py_truthy(&{ let tmp8 = py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp8) { tmp8 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()))) } }) {
										return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp10 = String::new();
py_push_str_of(&mut tmp10, &v_key.clone());
tmp10.push_str(" の後ろには整数が必要です。");
py_string(tmp10)
}], &py_nil()));
									}
									let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
									let _ = py_set_attr_call(v_option.clone(), v_key.clone(), py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
								} else {
									if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("choices")], &py_nil())) {
										let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
										if py_truthy(&py_get_attr(v_option.clone(), "choices")) {
											return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("choices は1つだけ書けます。"), v_start.clone()], &py_nil()));
										}
										let _ = py_set_attr(v_option.clone(), "choices", fn_parser_Parser__parse_choices(v_self.clone(), &[], &py_nil()));
									} else {
										if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("autocomplete")], &py_nil())) {
											let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
											if py_truthy(&py_bool(!py_is(py_get_attr(v_option.clone(), "autocomplete"), py_nil()))) {
												return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("autocomplete は1つだけ書けます。"), v_start.clone()], &py_nil()));
											}
											let _ = py_set_attr(v_option.clone(), "autocomplete", py_to_str_value(py_get_attr(fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("候補を返す関数名")], &py_nil()), "value")));
										} else {
											if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("max_size")], &py_nil())) {
												let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
												v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
												if py_truthy(&{ let tmp11 = py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp11) { tmp11 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()))) } }) {
													return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("max_size の後ろには整数が必要です。")], &py_nil()));
												}
												let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
												let _ = py_set_attr(v_option.clone(), "max_size", py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
											} else {
												if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("extensions")], &py_nil())) {
													let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
													if py_truthy(&py_get_attr(v_option.clone(), "extensions")) {
														return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("extensions は1つだけ書けます。"), v_start.clone()], &py_nil()));
													}
													let _ = py_set_attr(v_option.clone(), "extensions", fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("拡張子")], &py_nil()));
												} else {
													return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("option の中には description、required、default、min、max、min_length、max_length、choices、autocomplete、max_size、extensions、name_localization、description_localization だけ書けます。")], &py_nil()));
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
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_option.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_choices(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_choice: PyValue = py_nil();
	let mut v_choices: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_sign: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("choices")], &py_nil());
	v_choices = py_list_of(vec![]);
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("choices が閉じていません。")], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("choice")], &py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("choices の中には choice だけ書けます。")], &py_nil()));
		}
		v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_name = fn_parser_Parser__plain_string(v_self.clone(), &[fn_parser_Parser__expect_string(v_self.clone(), &[py_str_lit("choice の表示名")], &py_nil())], &py_nil());
		v_sign = py_int(1);
		if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("-")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_sign = py_unary_op(1, py_int(1));
		}
		v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_value.clone(), &["Literal"])))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("choice の値には固定の値が必要です。")], &py_nil()));
		}
		v_choice = py_construct_named("ChoiceDecl", &[], &py_kw_pairs(&[("name", v_name.clone()), ("value", { if py_truthy(&py_bool(py_compare(v_sign.clone(), py_int(0)) < 0)) { py_bin_op(2, v_sign.clone(), py_get_attr(v_value.clone(), "value")) } else { py_get_attr(v_value.clone(), "value") } }), ("line", py_get_attr(v_start.clone(), "line"))]));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("{")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
			while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
				if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("name_localization")], &py_nil()))) {
					return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("choice の中には name_localization だけ書けます。")], &py_nil()));
				}
				let _ = fn_parser_Parser__parse_localization(v_self.clone(), &[v_choice.clone(), py_str_lit("name")], &py_nil());
				let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
			}
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		}
		let _ = py_append(v_choices.clone(), v_choice.clone());
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_choices.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_allow_mentions(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("メンション種別")], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_trailing_options(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_key: PyValue = py_nil();
	let mut v_options: PyValue = py_nil();
	v_options = py_dict_of(vec![]);
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["allow_mentions", "allow_mention", "reply_to", "attach", "sticker", "video", "gif", "silent"])) } }) {
		v_key = py_to_str_value(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"));
		if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("silent")))) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_set_index(v_options.clone(), py_str_lit("silent"), py_bool(true));
		} else {
			if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("allow_mentions")))) {
				let _ = py_extend(py_set_default_or(v_options.clone(), py_str_lit("allow_mentions"), || py_list_of(vec![])), fn_parser_Parser__parse_allow_mentions(v_self.clone(), &[], &py_nil()));
			} else {
				if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("allow_mention")))) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					let _ = py_append(py_set_default_or(v_options.clone(), py_str_lit("allow_targets"), || py_list_of(vec![])), fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil()));
				} else {
					if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("attach")))) {
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						let _ = py_append(py_set_default_or(v_options.clone(), py_str_lit("attachments"), || py_list_of(vec![])), fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil()));
					} else {
						if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("sticker")))) {
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							let _ = py_append(py_set_default_or(v_options.clone(), py_str_lit("stickers"), || py_list_of(vec![])), fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil()));
						} else {
							if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["video", "gif"]))) {
								let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
								let _ = py_append(py_set_default_or(v_options.clone(), py_str_lit("media_urls"), || py_list_of(vec![])), py_tuple_of(vec![v_key.clone(), fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil())]));
							} else {
								let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
								if py_truthy(&py_bool(py_in(py_str_lit("reference"), v_options.clone()))) {
									return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("reply_to は1つだけ書けます。")], &py_nil()));
								}
								let _ = py_set_index(v_options.clone(), py_str_lit("reference"), fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil()));
							}
						}
					}
				}
			}
		}
	}
	return v_options.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_payload(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_kind: PyValue = py_nil();
	let mut v_payload: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	v_start = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("返信ブロック")], &py_nil());
	v_payload = py_construct_named("PayloadDecl", &[], &py_kw_pairs(&[("line", py_get_attr(v_start.clone(), "line"))]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("返信ブロックが閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("content")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			let _ = py_set_attr(v_payload.clone(), "content", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("embed")], &py_nil())) {
				let _ = py_append(py_get_attr(v_payload.clone(), "embeds"), fn_parser_Parser_parse_embed(v_self.clone(), &[], &py_nil()));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("buttons")], &py_nil())) {
					let _ = py_extend(py_get_attr(v_payload.clone(), "buttons"), fn_parser_Parser_parse_buttons(v_self.clone(), &[], &py_nil()));
				} else {
					if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("select")], &py_nil())) {
						let _ = py_append(py_get_attr(v_payload.clone(), "selects"), fn_parser_Parser_parse_select(v_self.clone(), &[], &py_nil()));
					} else {
						if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("pages")], &py_nil())) {
							let _ = py_extend(py_get_attr(v_payload.clone(), "pages"), fn_parser_Parser_parse_pages(v_self.clone(), &[], &py_nil()));
						} else {
							if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("layout")], &py_nil())) {
								if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.clone(), "layout"), py_nil()))) {
									return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("layout は1つだけ書けます。"), v_start.clone()], &py_nil()));
								}
								let _ = py_set_attr(v_payload.clone(), "layout", fn_parser_Parser_parse_layout(v_self.clone(), &[], &py_nil()));
							} else {
								if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("poll")], &py_nil())) {
									if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.clone(), "poll"), py_nil()))) {
										return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("poll は1つだけ書けます。"), v_start.clone()], &py_nil()));
									}
									let _ = py_set_attr(v_payload.clone(), "poll", fn_parser_Parser_parse_poll(v_self.clone(), &[], &py_nil()));
								} else {
									if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("allow_mentions")], &py_nil())) {
										let _ = py_extend(py_get_attr(v_payload.clone(), "allow_mentions"), fn_parser_Parser__parse_allow_mentions(v_self.clone(), &[], &py_nil()));
									} else {
										if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("allow_mention")], &py_nil())) {
											let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
											let _ = py_append(py_get_attr(v_payload.clone(), "allow_targets"), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
										} else {
											if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("reply_to")], &py_nil())) {
												let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
												if py_truthy(&py_bool(!py_is(py_get_attr(v_payload.clone(), "reference"), py_nil()))) {
													return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("reply_to は1つだけ書けます。"), v_start.clone()], &py_nil()));
												}
												let _ = py_set_attr(v_payload.clone(), "reference", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
											} else {
												if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("attach")], &py_nil())) {
													let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
													let _ = py_append(py_get_attr(v_payload.clone(), "attachments"), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
												} else {
													if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("sticker")], &py_nil())) {
														let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
														let _ = py_append(py_get_attr(v_payload.clone(), "stickers"), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
													} else {
														if py_truthy(&{ let tmp1 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("video")], &py_nil()); if py_truthy(&tmp1) { tmp1 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("gif")], &py_nil()) } }) {
															v_kind = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
															let _ = py_append(py_get_attr(v_payload.clone(), "media_urls"), py_tuple_of(vec![v_kind.clone(), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil())]));
														} else {
															if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("clear_attachments")], &py_nil())) {
																let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
																let _ = py_set_attr(v_payload.clone(), "clear_attachments", py_bool(true));
															} else {
																if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("timeout")], &py_nil())) {
																	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
																	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
																	if py_truthy(&py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER")))) {
																		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("timeout の後ろには秒数が必要です。")], &py_nil()));
																	}
																	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
																	let _ = py_set_attr(v_payload.clone(), "timeout", py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
																} else {
																	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("owner_only")], &py_nil())) {
																		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
																		let _ = py_set_attr(v_payload.clone(), "owner_only", py_bool(true));
																	} else {
																		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("silent")], &py_nil())) {
																			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
																			let _ = py_set_attr(v_payload.clone(), "silent", py_bool(true));
																		} else {
																			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("返信ブロックには content、embed、buttons、select、pages、layout、poll、attach、sticker、video、gif、clear_attachments、allow_mentions、allow_mention、reply_to、timeout、owner_only、silent だけ書けます。")], &py_nil()));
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
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_payload.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_poll(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_answer_start: PyValue = py_nil();
	let mut v_emoji: PyValue = py_nil();
	let mut v_poll: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	let mut v_unit: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_poll = py_construct_named("PollDecl", &[], &py_kw_pairs(&[("line", py_get_attr(v_start.clone(), "line"))]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("poll")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("poll が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("question")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			if py_truthy(&py_bool(!py_is(py_get_attr(v_poll.clone(), "question"), py_nil()))) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("poll の question は1つだけ書けます。"), v_start.clone()], &py_nil()));
			}
			let _ = py_set_attr(v_poll.clone(), "question", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("answer")], &py_nil())) {
				v_answer_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				v_text = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
				v_emoji = py_nil();
				if py_truthy(&{ let tmp1 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("emoji")], &py_nil()); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "line"), py_get_attr(v_answer_start.clone(), "line"))) } }) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					v_emoji = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
				}
				let _ = py_append(py_get_attr(v_poll.clone(), "answers"), py_tuple_of(vec![v_text.clone(), v_emoji.clone(), py_get_attr(v_answer_start.clone(), "line")]));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("duration_hours")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					let _ = py_set_attr(v_poll.clone(), "duration_hours", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
				} else {
					if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("duration")], &py_nil())) {
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						let _ = py_set_attr(v_poll.clone(), "duration_hours", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
						v_unit = fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("duration の単位")], &py_nil());
						if py_truthy(&py_bool(!py_in_strs(py_to_str_value(py_get_attr(v_unit.clone(), "value")), &["hours", "days"]))) {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("poll の duration の単位は hours か days です。"), v_unit.clone()], &py_nil()));
						}
						if py_truthy(&py_bool(py_eq(py_to_str_value(py_get_attr(v_unit.clone(), "value")), py_str_lit("days")))) {
							let _ = py_set_attr(v_poll.clone(), "duration_hours", py_construct_named("Binary", &[], &py_kw_pairs(&[("op", py_str_lit("*")), ("left", py_get_attr(v_poll.clone(), "duration_hours")), ("right", py_construct_named("Literal", &[], &py_kw_pairs(&[("value", py_int(24)), ("line", py_get_attr(v_unit.clone(), "line"))]))), ("line", py_get_attr(v_unit.clone(), "line"))])));
						}
					} else {
						if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("multiple")], &py_nil())) {
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							let _ = py_set_attr(v_poll.clone(), "multiple", py_bool(true));
						} else {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("poll の中には question、answer、duration_hours、duration、multiple だけ書けます。")], &py_nil()));
						}
					}
				}
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_poll.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_layout(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_layout: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_layout = py_construct_named("LayoutDecl", &[], &py_kw_pairs(&[("line", py_get_attr(v_start.clone(), "line"))]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("layout")], &py_nil());
	let _ = py_set_attr(v_layout.clone(), "items", fn_parser_Parser__parse_layout_items(v_self.clone(), &[v_start.clone()], &py_kw_pairs(&[("top", py_bool(true))])));
	return v_layout.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_layout_items(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_start: PyValue = py_pos(pos, kw, 0, "start", py_missing());
	let mut v_top: PyValue = py_kw(kw, "top", py_bool(false));
	let mut v_items: PyValue = py_nil();
	v_items = py_list_of(vec![]);
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("layout が閉じていません。"), v_start.clone()], &py_nil()));
		}
		let _ = py_append(v_items.clone(), fn_parser_Parser__parse_layout_item(v_self.clone(), &[], &py_nil()));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_items.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_layout_item(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_image: PyValue = py_nil();
	let mut v_image_start: PyValue = py_nil();
	let mut v_item: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_text_start: PyValue = py_nil();
	let mut v_thumb: PyValue = py_nil();
	let mut v_thumb_start: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("container")], &py_nil())) {
		v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_item = py_construct_named("LayoutItem", &[], &py_kw_pairs(&[("kind", py_str_lit("container")), ("line", py_get_attr(v_start.clone(), "line"))]));
		while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["color", "spoiler"])); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "line"), py_get_attr(v_start.clone(), "line"))) } } } }) {
			v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
			if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("color")))) {
				let _ = py_set_index(py_get_attr(v_item.clone(), "options"), py_str_lit("color"), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
			} else {
				let _ = py_set_index(py_get_attr(v_item.clone(), "options"), py_str_lit("spoiler"), py_bool(true));
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("container")], &py_nil());
		let _ = py_set_attr(v_item.clone(), "children", fn_parser_Parser__parse_layout_items(v_self.clone(), &[v_start.clone()], &py_nil()));
		return v_item.clone();
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("text")], &py_nil())) {
		v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("LayoutItem", &[], &py_kw_pairs(&[("kind", py_str_lit("text")), ("line", py_get_attr(v_start.clone(), "line")), ("value", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("separator")], &py_nil())) {
		v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_item = py_construct_named("LayoutItem", &[], &py_kw_pairs(&[("kind", py_str_lit("separator")), ("line", py_get_attr(v_start.clone(), "line"))]));
		while py_truthy(&{ let tmp3 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["large", "small", "hidden"])) } }) {
			v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
			if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("hidden")))) {
				let _ = py_set_index(py_get_attr(v_item.clone(), "options"), py_str_lit("visible"), py_bool(false));
			} else {
				let _ = py_set_index(py_get_attr(v_item.clone(), "options"), py_str_lit("spacing"), v_key.clone());
			}
		}
		return v_item.clone();
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("section")], &py_nil())) {
		v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_item = py_construct_named("LayoutItem", &[], &py_kw_pairs(&[("kind", py_str_lit("section")), ("line", py_get_attr(v_start.clone(), "line"))]));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("section")], &py_nil());
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
			if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("section が閉じていません。"), v_start.clone()], &py_nil()));
			}
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("text")], &py_nil())) {
				v_text_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_append(py_get_attr(v_item.clone(), "children"), py_construct_named("LayoutItem", &[], &py_kw_pairs(&[("kind", py_str_lit("text")), ("line", py_get_attr(v_text_start.clone(), "line")), ("value", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()))])));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("thumbnail")], &py_nil())) {
					v_thumb_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					if py_truthy(&py_bool(!py_is(py_get_attr(v_item.clone(), "accessory"), py_nil()))) {
						return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("section のアクセサリは1つだけです。"), v_start.clone()], &py_nil()));
					}
					v_thumb = py_construct_named("LayoutItem", &[], &py_kw_pairs(&[("kind", py_str_lit("thumbnail")), ("line", py_get_attr(v_thumb_start.clone(), "line")), ("value", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()))]));
					while py_truthy(&{ let tmp4 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["description", "spoiler"])); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "line"), py_get_attr(v_thumb_start.clone(), "line"))) } } } }) {
						v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
						if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("description")))) {
							let _ = py_set_index(py_get_attr(v_thumb.clone(), "options"), py_str_lit("description"), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
						} else {
							let _ = py_set_index(py_get_attr(v_thumb.clone(), "options"), py_str_lit("spoiler"), py_bool(true));
						}
					}
					let _ = py_set_attr(v_item.clone(), "accessory", v_thumb.clone());
				} else {
					if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("button")], &py_nil())) {
						if py_truthy(&py_bool(!py_is(py_get_attr(v_item.clone(), "accessory"), py_nil()))) {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("section のアクセサリは1つだけです。"), v_start.clone()], &py_nil()));
						}
						let _ = py_set_attr(v_item.clone(), "accessory", fn_parser_Parser__parse_button(v_self.clone(), &[], &py_nil()));
					} else {
						return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("section の中には text、thumbnail、button だけ書けます。")], &py_nil()));
					}
				}
			}
			let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return v_item.clone();
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("gallery")], &py_nil())) {
		v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_item = py_construct_named("LayoutItem", &[], &py_kw_pairs(&[("kind", py_str_lit("gallery")), ("line", py_get_attr(v_start.clone(), "line"))]));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("gallery")], &py_nil());
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
			if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("gallery が閉じていません。"), v_start.clone()], &py_nil()));
			}
			if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("image")], &py_nil()))) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("gallery の中には image だけ書けます。")], &py_nil()));
			}
			v_image_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_image = py_construct_named("LayoutItem", &[], &py_kw_pairs(&[("kind", py_str_lit("image")), ("line", py_get_attr(v_image_start.clone(), "line")), ("value", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()))]));
			while py_truthy(&{ let tmp6 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["description", "spoiler"])); if !py_truthy(&tmp7) { tmp7 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "line"), py_get_attr(v_image_start.clone(), "line"))) } } } }) {
				v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
				if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("description")))) {
					let _ = py_set_index(py_get_attr(v_image.clone(), "options"), py_str_lit("description"), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
				} else {
					let _ = py_set_index(py_get_attr(v_image.clone(), "options"), py_str_lit("spoiler"), py_bool(true));
				}
			}
			let _ = py_append(py_get_attr(v_item.clone(), "children"), v_image.clone());
			let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return v_item.clone();
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("action_row")], &py_nil())) {
		v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_item = py_construct_named("LayoutItem", &[], &py_kw_pairs(&[("kind", py_str_lit("action_row")), ("line", py_get_attr(v_start.clone(), "line"))]));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("action_row")], &py_nil());
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
			if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("action_row が閉じていません。"), v_start.clone()], &py_nil()));
			}
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("buttons")], &py_nil())) {
				let _ = py_extend(py_get_attr(v_item.clone(), "buttons"), fn_parser_Parser_parse_buttons(v_self.clone(), &[], &py_nil()));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("button")], &py_nil())) {
					let _ = py_append(py_get_attr(v_item.clone(), "buttons"), fn_parser_Parser__parse_button(v_self.clone(), &[], &py_nil()));
				} else {
					if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("select")], &py_nil())) {
						let _ = py_append(py_get_attr(v_item.clone(), "selects"), fn_parser_Parser_parse_select(v_self.clone(), &[], &py_nil()));
					} else {
						return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("action_row の中には buttons、button、select だけ書けます。")], &py_nil()));
					}
				}
			}
			let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return v_item.clone();
	}
	return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("layout の中には container、text、separator、section、gallery、action_row だけ書けます。"), v_token.clone()], &py_nil()));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_embed(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_embed: PyValue = py_nil();
	let mut v_field_start: PyValue = py_nil();
	let mut v_inline: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_key_token: PyValue = py_nil();
	let mut v_keys: PyValue = py_nil();
	let mut v_mod: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_embed = py_construct_named("EmbedDecl", &[], &py_kw_pairs(&[("line", py_get_attr(v_start.clone(), "line"))]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("embed")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	v_keys = py_set_of(vec![py_str_lit("title"), py_str_lit("description"), py_str_lit("color"), py_str_lit("url"), py_str_lit("footer"), py_str_lit("thumbnail"), py_str_lit("image"), py_str_lit("author"), py_str_lit("timestamp")]);
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("embed が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("field")], &py_nil())) {
			v_field_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_name = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
			v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
			v_inline = py_bool(false);
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("inline")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				v_inline = py_bool(true);
			}
			let _ = py_append(py_get_attr(v_embed.clone(), "fields"), py_construct_named("EmbedField", &[], &py_kw_pairs(&[("name", v_name.clone()), ("value", v_value.clone()), ("line", py_get_attr(v_field_start.clone(), "line")), ("inline", v_inline.clone())])));
		} else {
			if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), v_keys.clone())) } }) {
				v_key_token = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				v_key = py_to_str_value(py_get_attr(v_key_token.clone(), "value"));
				if py_truthy(&{ let tmp2 = py_bool(py_eq(v_key.clone(), py_str_lit("timestamp"))); if !py_truthy(&tmp2) { tmp2 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("now")], &py_nil()) } }) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					let _ = py_append(py_get_attr(v_embed.clone(), "items"), py_tuple_of(vec![v_key.clone(), py_construct_named("Literal", &[], &py_kw_pairs(&[("value", py_str_lit("now")), ("line", py_get_attr(v_key_token.clone(), "line"))])), py_get_attr(v_key_token.clone(), "line")]));
					let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
					continue;
				}
				let _ = py_append(py_get_attr(v_embed.clone(), "items"), py_tuple_of(vec![v_key.clone(), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()), py_get_attr(v_key_token.clone(), "line")]));
				if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["author", "footer"]))) {
					while py_truthy(&{ let tmp3 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["url", "icon"])); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "line"), py_get_attr(v_key_token.clone(), "line"))) } } } }) {
						v_mod = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
						if py_truthy(&{ let tmp5 = py_bool(py_eq(v_key.clone(), py_str_lit("footer"))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_eq(v_mod.clone(), py_str_lit("url"))) } }) {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("footer に url は書けません。"), v_key_token.clone()], &py_nil()));
						}
						let _ = py_append(py_get_attr(v_embed.clone(), "items"), py_tuple_of(vec![{
let mut tmp6 = String::new();
py_push_str_of(&mut tmp6, &v_key.clone());
tmp6.push_str("_");
py_push_str_of(&mut tmp6, &v_mod.clone());
py_string(tmp6)
}, fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()), py_get_attr(v_key_token.clone(), "line")]));
					}
				}
			} else {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("embed の中には title、description、color、url、footer、thumbnail、image、author、timestamp、field だけ書けます。")], &py_nil()));
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_embed.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_button(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_button: PyValue = py_nil();
	let mut v_button_start: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	v_button_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("ボタンID")], &py_nil());
	v_button = py_construct_named("ButtonDecl", &[], &py_kw_pairs(&[("id", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("label", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil())), ("line", py_get_attr(v_button_start.clone(), "line"))]));
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["style", "url", "emoji", "disabled", "persistent"])) } }) {
		v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
		if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("style")))) {
			let _ = py_set_attr(v_button.clone(), "style", py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("style")], &py_nil()), "value")));
		} else {
			if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("url")))) {
				let _ = py_set_attr(v_button.clone(), "url", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
			} else {
				if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("emoji")))) {
					let _ = py_set_attr(v_button.clone(), "emoji", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
				} else {
					if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("disabled")))) {
						let _ = py_set_attr(v_button.clone(), "disabled", py_bool(true));
					} else {
						if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("persistent")))) {
							let _ = py_set_attr(v_button.clone(), "persistent", py_bool(true));
						}
					}
				}
			}
		}
	}
	return v_button.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_buttons(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_buttons: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("buttons")], &py_nil());
	v_buttons = py_list_of(vec![]);
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("buttons が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("button")], &py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("buttons の中には button だけ書けます。")], &py_nil()));
		}
		let _ = py_append(v_buttons.clone(), fn_parser_Parser__parse_button(v_self.clone(), &[], &py_nil()));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_buttons.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_select_option(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_default: PyValue = py_nil();
	let mut v_description: PyValue = py_nil();
	let mut v_emoji: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_label: PyValue = py_nil();
	let mut v_option_start: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_option_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
	v_label = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
	v_description = py_nil();
	v_emoji = py_nil();
	v_default = py_bool(false);
	if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("STRING")))) {
		v_description = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
	}
	while py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["emoji", "default"])) } }) {
		v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
		if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("emoji")))) {
			v_emoji = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		} else {
			v_default = py_bool(true);
		}
	}
	return py_construct_named("SelectOptionDecl", &[], &py_kw_pairs(&[("value", v_value.clone()), ("label", v_label.clone()), ("line", py_get_attr(v_option_start.clone(), "line")), ("description", v_description.clone()), ("emoji", v_emoji.clone()), ("default", v_default.clone())]));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_select(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_key: PyValue = py_nil();
	let mut v_kind: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_select: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_kind = py_str_lit("string");
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["user", "role", "channel", "mentionable"])); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_bool(!py_in(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "value"), G_PARSER_RESERVED.with(|c| c.borrow().clone()))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(2)], &py_nil()), "kind"), py_str_lit("STRING"))) } } } } } } } }) {
		v_kind = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
	}
	v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("選択メニューID")], &py_nil());
	v_select = py_construct_named("SelectDecl", &[], &py_kw_pairs(&[("id", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("placeholder", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil())), ("line", py_get_attr(v_start.clone(), "line")), ("kind", v_kind.clone())]));
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("select")], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("select が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("option")], &py_nil())) {
			let _ = py_append(py_get_attr(v_select.clone(), "options"), fn_parser_Parser__parse_select_option(v_self.clone(), &[], &py_nil()));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("channel_types")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_set_attr(v_select.clone(), "channel_types", fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("チャンネルの種類")], &py_nil()));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("default")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					let _ = py_set_attr(v_select.clone(), "default", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
				} else {
					if py_truthy(&{ let tmp5 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("min_values")], &py_nil()); if py_truthy(&tmp5) { tmp5 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("max_values")], &py_nil()) } }) {
						v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
						v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
						if py_truthy(&{ let tmp6 = py_bool(!py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER"))); if py_truthy(&tmp6) { tmp6 } else { py_unary_op(0, py_is_integer(py_builtin("float", &[py_get_attr(v_token.clone(), "value")], &py_nil()))) } }) {
							return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp8 = String::new();
py_push_str_of(&mut tmp8, &v_key.clone());
tmp8.push_str(" の後ろには整数が必要です。");
py_string(tmp8)
}], &py_nil()));
						}
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
						let _ = py_set_attr_call(v_select.clone(), v_key.clone(), py_builtin("int", &[py_get_attr(v_token.clone(), "value")], &py_nil()));
					} else {
						if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("persistent")], &py_nil())) {
							let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
							let _ = py_set_attr(v_select.clone(), "persistent", py_bool(true));
						} else {
							if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("disabled")], &py_nil())) {
								let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
								let _ = py_set_attr(v_select.clone(), "disabled", py_bool(true));
							} else {
								return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("select の中には option、channel_types、default、min_values、max_values、persistent、disabled だけ書けます。")], &py_nil()));
							}
						}
					}
				}
			}
		}
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_select.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_pages(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_page: PyValue = py_nil();
	let mut v_page_start: PyValue = py_nil();
	let mut v_pages: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("pages")], &py_nil());
	v_pages = py_list_of(vec![]);
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("pages が閉じていません。"), v_start.clone()], &py_nil()));
		}
		if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("page")], &py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("pages の中には page だけ書けます。")], &py_nil()));
		}
		v_page_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_page = py_construct_named("PageDecl", &[], &py_kw_pairs(&[("line", py_get_attr(v_page_start.clone(), "line"))]));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("page")], &py_nil());
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("content")], &py_nil())) {
				let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = py_set_attr(v_page.clone(), "content", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("embed")], &py_nil())) {
					let _ = py_append(py_get_attr(v_page.clone(), "embeds"), fn_parser_Parser_parse_embed(v_self.clone(), &[], &py_nil()));
				} else {
					return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("page の中には content と embed だけ書けます。")], &py_nil()));
				}
			}
			let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		let _ = py_append(v_pages.clone(), v_page.clone());
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_pages.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_block(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_body: PyValue = py_nil();
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("{"), py_str_lit("ブロック")], &py_nil());
	v_body = py_list_of(vec![]);
	let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("ブロックが閉じていません。")], &py_nil()));
		}
		let _ = py_append(v_body.clone(), fn_parser_Parser_parse_statement(v_self.clone(), &[], &py_nil()));
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
	}
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	return v_body.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_statement(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_body: PyValue = py_nil();
	let mut v_catch_body: PyValue = py_nil();
	let mut v_catch_name: PyValue = py_nil();
	let mut v_channel: PyValue = py_nil();
	let mut v_cls: PyValue = py_nil();
	let mut v_condition: PyValue = py_nil();
	let mut v_defaults: PyValue = py_nil();
	let mut v_else_body: PyValue = py_nil();
	let mut v_ephemeral: PyValue = py_nil();
	let mut v_expr: PyValue = py_nil();
	let mut v_finally_body: PyValue = py_nil();
	let mut v_has_catch: PyValue = py_nil();
	let mut v_iterable: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_kind: PyValue = py_nil();
	let mut v_level: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_op: PyValue = py_nil();
	let mut v_options: PyValue = py_nil();
	let mut v_saved: PyValue = py_nil();
	let mut v_suggestion: PyValue = py_nil();
	let mut v_target: PyValue = py_nil();
	let mut v_then_body: PyValue = py_nil();
	let mut v_thinking: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	let mut v_value_name: PyValue = py_nil();
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { { let tmp2 = py_bool(!py_in(py_get_attr(v_token.clone(), "value"), G_PARSER_OPERATOR_WORDS.with(|c| c.borrow().clone()))); if !py_truthy(&tmp2) { tmp2 } else { { let tmp3 = py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "value"), &["=", "+=", "-="])) } } } } } }) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_op = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
		return py_construct_named("Assign", &[], &py_kw_pairs(&[("target", py_construct_named("Var", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_token.clone(), "value"))), ("line", py_get_attr(v_token.clone(), "line"))]))), ("value", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil())), ("line", py_get_attr(v_token.clone(), "line")), ("op", v_op.clone())]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("let")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("変数名")], &py_nil());
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("="), py_str_lit("let 文")], &py_nil());
		v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		return py_construct_named("Let", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("value", v_value.clone()), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("if")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_condition = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		v_then_body = fn_parser_Parser_parse_block(v_self.clone(), &[], &py_nil());
		v_else_body = py_list_of(vec![]);
		v_saved = py_get_attr(v_self.clone(), "pos");
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("else")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_else_body = fn_parser_Parser_parse_block(v_self.clone(), &[], &py_nil());
		} else {
			let _ = py_set_attr(v_self.clone(), "pos", v_saved.clone());
		}
		return py_construct_named("If", &[], &py_kw_pairs(&[("condition", v_condition.clone()), ("then_body", v_then_body.clone()), ("else_body", v_else_body.clone()), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&{ let tmp4 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("reply")], &py_nil()); if py_truthy(&tmp4) { tmp4 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("followup")], &py_nil()) } }) {
		v_kind = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
		v_ephemeral = py_bool(false);
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("ephemeral")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_ephemeral = py_bool(true);
		}
		v_cls = { if py_truthy(&py_bool(py_eq(v_kind.clone(), py_str_lit("reply")))) { py_module_attr_lit("ast_nodes", "Reply") } else { py_module_attr_lit("ast_nodes", "Followup") } };
		if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("{")], &py_nil())) {
			return py_call(v_cls.clone(), &[], &py_kw_pairs(&[("value", py_nil()), ("ephemeral", v_ephemeral.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("payload", fn_parser_Parser_parse_payload(v_self.clone(), &[], &py_nil()))]));
		}
		v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		return py_call(v_cls.clone(), &[], &py_kw_pairs(&[("value", v_value.clone()), ("ephemeral", v_ephemeral.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("options", fn_parser_Parser__parse_trailing_options(v_self.clone(), &[], &py_nil()))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("defer")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_ephemeral = py_bool(false);
		v_thinking = py_bool(false);
		while py_truthy(&{ let tmp5 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["ephemeral", "thinking"])) } }) {
			v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
			if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("ephemeral")))) {
				v_ephemeral = py_bool(true);
			} else {
				v_thinking = py_bool(true);
			}
		}
		return py_construct_named("Defer", &[], &py_kw_pairs(&[("line", py_get_attr(v_token.clone(), "line")), ("ephemeral", v_ephemeral.clone()), ("thinking", v_thinking.clone())]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("send")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_channel = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("{")], &py_nil())) {
			return py_construct_named("Send", &[], &py_kw_pairs(&[("channel", v_channel.clone()), ("value", py_nil()), ("line", py_get_attr(v_token.clone(), "line")), ("payload", fn_parser_Parser_parse_payload(v_self.clone(), &[], &py_nil()))]));
		}
		v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		return py_construct_named("Send", &[], &py_kw_pairs(&[("channel", v_channel.clone()), ("value", v_value.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("options", fn_parser_Parser__parse_trailing_options(v_self.clone(), &[], &py_nil()))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("update")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("{")], &py_nil())) {
			return py_construct_named("Update", &[], &py_kw_pairs(&[("value", py_nil()), ("line", py_get_attr(v_token.clone(), "line")), ("payload", fn_parser_Parser_parse_payload(v_self.clone(), &[], &py_nil()))]));
		}
		v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		return py_construct_named("Update", &[], &py_kw_pairs(&[("value", v_value.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("options", fn_parser_Parser__parse_trailing_options(v_self.clone(), &[], &py_nil()))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("edit_message")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_target = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("{")], &py_nil())) {
			return py_construct_named("EditMessage", &[], &py_kw_pairs(&[("target", v_target.clone()), ("value", py_nil()), ("line", py_get_attr(v_token.clone(), "line")), ("payload", fn_parser_Parser_parse_payload(v_self.clone(), &[], &py_nil()))]));
		}
		v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		return py_construct_named("EditMessage", &[], &py_kw_pairs(&[("target", v_target.clone()), ("value", v_value.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("options", fn_parser_Parser__parse_trailing_options(v_self.clone(), &[], &py_nil()))]));
	}
	if py_truthy(&{ let tmp6 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("typing")], &py_nil()); if !py_truthy(&tmp6) { tmp6 } else { py_unary_op(0, { let tmp7 = py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp7) { tmp7 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "value"), &["=", "+=", "-=", "(", "."])) } }) } }) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		if py_truthy(&{ let tmp8 = py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), &["NEWLINE", "EOF"])); if py_truthy(&tmp8) { tmp8 } else { { let tmp9 = fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()); if py_truthy(&tmp9) { tmp9 } else { fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(";")], &py_nil()) } } } }) {
			return py_construct_named("Typing", &[], &py_kw_pairs(&[("line", py_get_attr(v_token.clone(), "line"))]));
		}
		return py_construct_named("Typing", &[], &py_kw_pairs(&[("line", py_get_attr(v_token.clone(), "line")), ("channel", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("purge_messages")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_channel = fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil());
		v_options = py_dict_of(vec![]);
		while py_truthy(&{ let tmp10 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp10) { tmp10 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["limit", "from", "contains", "reason", "before", "after"])) } }) {
			v_key = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
			if py_truthy(&py_bool(py_in(v_key.clone(), v_options.clone()))) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp12 = String::new();
py_push_str_of(&mut tmp12, &v_key.clone());
tmp12.push_str(" が重なっています。");
py_string(tmp12)
}, v_token.clone()], &py_nil()));
			}
			if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["contains", "reason"]))) {
				let _ = py_set_index(v_options.clone(), v_key.clone(), fn_parser_Parser_parse_additive(v_self.clone(), &[], &py_nil()));
			} else {
				let _ = py_set_index(v_options.clone(), v_key.clone(), fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil()));
			}
		}
		return py_construct_named("PurgeMessages", &[], &py_kw_pairs(&[("channel", v_channel.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("options", v_options.clone())]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("show_modal")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("モーダルID")], &py_nil());
		v_defaults = py_nil();
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("with")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_defaults = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		}
		return py_construct_named("ShowModal", &[], &py_kw_pairs(&[("modal_id", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("line", py_get_attr(v_token.clone(), "line")), ("defaults", v_defaults.clone())]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("disable")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_unary_op(0, { let tmp13 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("buttons")], &py_nil()); if py_truthy(&tmp13) { tmp13 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("components")], &py_nil()) } })) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("disable の後ろには buttons が必要です。")], &py_nil()));
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("DisableComponents", &[], &py_kw_pairs(&[("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("reset")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_target = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_target.clone(), &["Property"])))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("reset の後ろには store の項目（例: reset member_store.points）が必要です。"), v_token.clone()], &py_nil()));
		}
		return py_construct_named("Reset", &[], &py_kw_pairs(&[("target", v_target.clone()), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&{ let tmp14 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp14) { tmp14 } else { { let tmp15 = py_bool(!py_in(py_get_attr(v_token.clone(), "value"), G_PARSER_RESERVED.with(|c| c.borrow().clone()))); if py_truthy(&tmp15) { tmp15 } else { py_bool(py_in_strs(py_get_attr(v_token.clone(), "value"), &["guild_store", "member_store", "global_store"])) } } } }) {
		v_saved = py_get_attr(v_self.clone(), "pos");
		v_target = fn_parser_Parser_parse_postfix(v_self.clone(), &[], &py_nil());
		if py_truthy(&{ let tmp16 = py_bool(py_is_instance_named(v_target.clone(), &["Var", "Property", "Index"])); if !py_truthy(&tmp16) { tmp16 } else { { let tmp17 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp17) { tmp17 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["=", "+=", "-="])) } } } }) {
			v_op = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
			return py_construct_named("Assign", &[], &py_kw_pairs(&[("target", v_target.clone()), ("value", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil())), ("line", py_get_attr(v_token.clone(), "line")), ("op", v_op.clone())]));
		}
		let _ = py_set_attr(v_self.clone(), "pos", v_saved.clone());
	}
	if py_truthy(&{ let tmp18 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp18) { tmp18 } else { py_bool(py_in_strs(py_get_attr(v_token.clone(), "value"), &["kick", "ban", "unban", "timeout", "remove_timeout", "add_role", "remove_role", "delete_role", "delete_channel", "rename_channel", "set_topic", "pin", "unpin", "delete_message", "end_poll", "add_reaction", "remove_reaction", "clear_reactions", "send_dm", "join_voice", "leave_voice", "play", "speak", "pause_playback", "resume_playback", "stop_playback", "set_nickname", "clear_nickname", "edit_role", "rename_role", "set_role_color", "set_role_position", "edit_channel", "set_slowmode", "set_nsfw", "set_channel_category", "set_channel_position", "set_channel_overwrite", "clear_channel_overwrite", "delete_invite", "delete_webhook", "edit_webhook", "send_webhook", "set_presence", "join_thread", "leave_thread", "add_thread_member", "remove_thread_member", "archive_thread", "unarchive_thread", "lock_thread", "unlock_thread", "edit_thread", "delete_thread", "add_thread_tags", "remove_thread_tags", "set_thread_tags", "crosspost", "publish_message", "edit_stage", "end_stage", "invite_speaker", "move_to_audience", "edit_scheduled_event", "delete_scheduled_event", "start_scheduled_event", "end_scheduled_event", "cancel_scheduled_event", "edit_automod_rule", "delete_automod_rule", "edit_guild", "edit_emoji", "delete_emoji", "edit_forum_tag", "delete_forum_tag", "edit_sticker", "delete_sticker", "edit_soundboard_sound", "delete_soundboard_sound", "play_soundboard_sound", "send_soundboard_sound", "mute_member", "unmute_member", "deafen_member", "undeafen_member", "move_member", "disconnect_member", "remove_user_reaction", "clear_reaction", "edit_channel_overwrite", "sync_channel_permissions", "lock_channel", "unlock_channel", "send_sticker", "start_recording", "stop_recording", "start_video", "stop_video", "leave_guild"])) } }) {
		return fn_parser_Parser_parse_action_statement(v_self.clone(), &[], &py_nil());
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("return")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		if py_truthy(&{ let tmp19 = py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), &["NEWLINE", "EOF"])); if py_truthy(&tmp19) { tmp19 } else { { let tmp20 = fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()); if py_truthy(&tmp20) { tmp20 } else { fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(";")], &py_nil()) } } } }) {
			return py_construct_named("Return", &[], &py_kw_pairs(&[("value", py_nil()), ("line", py_get_attr(v_token.clone(), "line"))]));
		}
		return py_construct_named("Return", &[], &py_kw_pairs(&[("value", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil())), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("break")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("Break", &[], &py_kw_pairs(&[("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("continue")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("Continue", &[], &py_kw_pairs(&[("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("for")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("繰り返しの変数名")], &py_nil());
		v_value_name = py_nil();
		if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_value_name = py_to_str_value(py_get_attr(fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("繰り返しの変数名")], &py_nil()), "value"));
		}
		if py_truthy(&py_unary_op(0, fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("in")], &py_nil()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("for の変数の後ろには in が必要です。")], &py_nil()));
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_iterable = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		v_body = fn_parser_Parser_parse_block(v_self.clone(), &[], &py_nil());
		return py_construct_named("For", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("iterable", v_iterable.clone()), ("body", v_body.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("value_name", v_value_name.clone())]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("while")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_condition = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		v_body = fn_parser_Parser_parse_block(v_self.clone(), &[], &py_nil());
		return py_construct_named("While", &[], &py_kw_pairs(&[("condition", v_condition.clone()), ("body", v_body.clone()), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("try")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_body = fn_parser_Parser_parse_block(v_self.clone(), &[], &py_nil());
		v_catch_name = py_nil();
		v_catch_body = py_list_of(vec![]);
		v_finally_body = py_list_of(vec![]);
		v_has_catch = py_bool(false);
		v_saved = py_get_attr(v_self.clone(), "pos");
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("catch")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_has_catch = py_bool(true);
			if py_truthy(&py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT")))) {
				v_catch_name = py_to_str_value(py_get_attr(fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("catch の変数名")], &py_nil()), "value"));
			}
			v_catch_body = fn_parser_Parser_parse_block(v_self.clone(), &[], &py_nil());
			v_saved = py_get_attr(v_self.clone(), "pos");
			let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		}
		if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("finally")], &py_nil())) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_finally_body = fn_parser_Parser_parse_block(v_self.clone(), &[], &py_nil());
		} else {
			let _ = py_set_attr(v_self.clone(), "pos", v_saved.clone());
		}
		if py_truthy(&{ let tmp21 = py_unary_op(0, v_has_catch.clone()); if !py_truthy(&tmp21) { tmp21 } else { py_unary_op(0, v_finally_body.clone()) } }) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("try の後ろには catch か finally が必要です。"), v_token.clone()], &py_nil()));
		}
		return py_construct_named("Try", &[], &py_kw_pairs(&[("body", v_body.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("catch_name", v_catch_name.clone()), ("catch_body", v_catch_body.clone()), ("finally_body", v_finally_body.clone()), ("has_catch", v_has_catch.clone())]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("throw")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("Throw", &[], &py_kw_pairs(&[("value", fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil())), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("remind")], &py_nil())) {
		return fn_parser_Parser__parse_remind(v_self.clone(), &[v_token.clone()], &py_nil());
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("log")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_level = py_str_lit("info");
		if py_truthy(&{ let tmp22 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp22) { tmp22 } else { { let tmp23 = py_bool(py_in_strs(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), &["debug", "info", "warn", "warning", "error"])); if !py_truthy(&tmp23) { tmp23 } else { { let tmp24 = py_bool(!py_in_strs(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), &["NEWLINE", "EOF"])); if !py_truthy(&tmp24) { tmp24 } else { py_unary_op(0, { let tmp25 = py_bool(py_eq(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp25) { tmp25 } else { py_bool(py_in_strs(py_get_attr(fn_parser_Parser__peek_at(v_self.clone(), &[py_int(1)], &py_nil()), "value"), &["}", ";", "=", "+=", "-=", "(", ".", "[", "+", "-", "*", "/", "%", "==", "!=", "<", "<=", ">", ">="])) } }) } } } } } }) {
			v_level = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
			if py_truthy(&py_bool(py_eq(v_level.clone(), py_str_lit("warning")))) {
				v_level = py_str_lit("warn");
			}
		}
		v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		return py_construct_named("Log", &[], &py_kw_pairs(&[("value", v_value.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("level", v_level.clone())]));
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("stop")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("Stop", &[], &py_kw_pairs(&[("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&{ let tmp26 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp26) { tmp26 } else { py_bool(!py_in(py_get_attr(v_token.clone(), "value"), G_PARSER_RESERVED.with(|c| c.borrow().clone()))) } }) {
		v_expr = fn_parser_Parser_parse_postfix(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_bool(py_is_instance_named(v_expr.clone(), &["Call"]))) {
			return py_construct_named("ExprStmt", &[], &py_kw_pairs(&[("value", v_expr.clone()), ("line", py_get_attr(v_token.clone(), "line"))]));
		}
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_bin_op(0, py_str_lit("文として書けるのは呼び出しだけです（例: do_thing()）。"), fn_errors_suggestion_suffix(py_nil(), &[py_to_str_value(py_get_attr(v_token.clone(), "value")), G_PARSER_STATEMENT_NAMES.with(|c| c.borrow().clone())], &py_nil())), v_token.clone()], &py_nil()));
	}
	v_suggestion = py_str_lit("");
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT")))) {
		v_suggestion = fn_errors_suggestion_suffix(py_nil(), &[py_to_str_value(py_get_attr(v_token.clone(), "value")), G_PARSER_STATEMENT_NAMES.with(|c| c.borrow().clone())], &py_nil());
	}
	return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_bin_op(0, py_str_lit("文の先頭では let、if、reply、followup、defer、send、update、edit_message、typing、purge_messages、show_modal、disable、log、stop、reset、return、for、while、try、throw、remind、管理操作、音声操作、呼び出し、または代入が必要です。"), v_suggestion.clone()), v_token.clone()], &py_nil()));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_remind(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_start: PyValue = py_pos(pos, kw, 0, "start", py_missing());
	let mut v_amount: PyValue = py_nil();
	let mut v_args: PyValue = py_nil();
	let mut v_delay: PyValue = py_nil();
	let mut v_factors: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_unit: PyValue = py_nil();
	let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_name = fn_parser_Parser_expect_new_name(v_self.clone(), &[py_str_lit("reminder 名")], &py_nil());
	v_args = py_list_of(vec![]);
	if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("(")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(")")], &py_nil()))) {
			while py_truthy(&py_bool(true)) {
				let _ = py_append(v_args.clone(), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
				let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
				if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
					continue;
				}
				break;
			}
		}
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit(")"), py_str_lit("remind の引数")], &py_nil());
	}
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("at")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("Remind", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("args", v_args.clone()), ("line", py_get_attr(v_start.clone(), "line")), ("at_text", fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil()))]));
	}
	if py_truthy(&{ let tmp1 = fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("in")], &py_nil()); if py_truthy(&tmp1) { tmp1 } else { fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("after")], &py_nil()) } }) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_amount = fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil());
		v_unit = fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("remind の単位")], &py_nil());
		v_factors = py_dict_of(vec![py_str_lit("seconds"), py_int(1), py_str_lit("second"), py_int(1), py_str_lit("minutes"), py_int(60), py_str_lit("minute"), py_int(60), py_str_lit("hours"), py_int(3600), py_str_lit("hour"), py_int(3600), py_str_lit("days"), py_int(86400), py_str_lit("day"), py_int(86400)]);
		if py_truthy(&py_bool(!py_in(py_to_str_value(py_get_attr(v_unit.clone(), "value")), v_factors.clone()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_bin_op(0, py_str_lit("remind の単位は seconds、minutes、hours、days のどれかです。"), fn_errors_suggestion_suffix(py_nil(), &[py_to_str_value(py_get_attr(v_unit.clone(), "value")), v_factors.clone()], &py_nil())), v_unit.clone()], &py_nil()));
		}
		v_delay = py_construct_named("Binary", &[], &py_kw_pairs(&[("op", py_str_lit("*")), ("left", v_amount.clone()), ("right", py_construct_named("Literal", &[], &py_kw_pairs(&[("value", py_index(v_factors.clone(), py_to_str_value(py_get_attr(v_unit.clone(), "value")))), ("line", py_get_attr(v_unit.clone(), "line"))]))), ("line", py_get_attr(v_start.clone(), "line"))]));
		return py_construct_named("Remind", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("args", v_args.clone()), ("line", py_get_attr(v_start.clone(), "line")), ("delay_seconds", v_delay.clone())]));
	}
	return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("remind の後ろには in 数値 単位 か at 日時が必要です（例: remind water in 10 minutes）。"), v_start.clone()], &py_nil()));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_action_statement(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_activity: PyValue = py_nil();
	let mut v_aliases: PyValue = py_nil();
	let mut v_args: PyValue = py_nil();
	let mut v_arity: PyValue = py_nil();
	let mut v_dot: PyValue = py_nil();
	let mut v_index: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_key_token: PyValue = py_nil();
	let mut v_kind: PyValue = py_nil();
	let mut v_modifiers: PyValue = py_nil();
	let mut v_option_key: PyValue = py_nil();
	let mut v_options: PyValue = py_nil();
	let mut v_payload: PyValue = py_nil();
	let mut v_prop: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_status: PyValue = py_nil();
	let mut v_target: PyValue = py_nil();
	let mut v_target_kind: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	let mut v_unary_first: PyValue = py_nil();
	v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_kind = py_to_str_value(py_get_attr(v_start.clone(), "value"));
	v_args = py_list_of(vec![]);
	v_options = py_dict_of(vec![]);
	v_payload = py_nil();
	if py_truthy(&py_bool(py_eq(v_kind.clone(), py_str_lit("set_presence")))) {
		v_status = py_to_str_value(py_get_attr(fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("プレゼンスの状態")], &py_nil()), "value"));
		let _ = py_append(v_args.clone(), py_construct_named("Literal", &[], &py_kw_pairs(&[("value", v_status.clone()), ("line", py_get_attr(v_start.clone(), "line"))])));
		v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
		if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(v_token.clone(), "value"), &["playing", "streaming", "listening", "watching", "competing", "custom", "none"])) } }) {
			v_activity = py_to_str_value(py_get_attr(fn_parser_Parser_advance(v_self.clone(), &[], &py_nil()), "value"));
			let _ = py_append(v_args.clone(), py_construct_named("Literal", &[], &py_kw_pairs(&[("value", v_activity.clone()), ("line", py_get_attr(v_start.clone(), "line"))])));
			if py_truthy(&py_bool(!py_eq(v_activity.clone(), py_str_lit("none")))) {
				let _ = py_append(v_args.clone(), fn_parser_Parser_parse_additive(v_self.clone(), &[], &py_nil()));
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("url")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					let _ = py_set_index(v_options.clone(), py_str_lit("url"), fn_parser_Parser_parse_additive(v_self.clone(), &[], &py_nil()));
				}
			}
		}
		return py_construct_named("ActionStmt", &[], &py_kw_pairs(&[("kind", v_kind.clone()), ("args", v_args.clone()), ("line", py_get_attr(v_start.clone(), "line")), ("options", v_options.clone())]));
	}
	v_arity = py_index(py_dict_of(vec![py_str_lit("kick"), py_int(1), py_str_lit("ban"), py_int(1), py_str_lit("unban"), py_int(1), py_str_lit("timeout"), py_int(1), py_str_lit("remove_timeout"), py_int(1), py_str_lit("add_role"), py_int(2), py_str_lit("remove_role"), py_int(2), py_str_lit("delete_role"), py_int(1), py_str_lit("delete_channel"), py_int(1), py_str_lit("rename_channel"), py_int(2), py_str_lit("set_topic"), py_int(2), py_str_lit("pin"), py_int(1), py_str_lit("unpin"), py_int(1), py_str_lit("delete_message"), py_int(1), py_str_lit("end_poll"), py_int(1), py_str_lit("add_reaction"), py_int(2), py_str_lit("remove_reaction"), py_int(2), py_str_lit("clear_reactions"), py_int(1), py_str_lit("send_dm"), py_int(1), py_str_lit("join_voice"), py_int(1), py_str_lit("leave_voice"), py_int(0), py_str_lit("play"), py_int(1), py_str_lit("speak"), py_int(1), py_str_lit("pause_playback"), py_int(0), py_str_lit("resume_playback"), py_int(0), py_str_lit("stop_playback"), py_int(0), py_str_lit("set_nickname"), py_int(2), py_str_lit("clear_nickname"), py_int(1), py_str_lit("edit_role"), py_int(1), py_str_lit("rename_role"), py_int(2), py_str_lit("set_role_color"), py_int(2), py_str_lit("set_role_position"), py_int(2), py_str_lit("edit_channel"), py_int(1), py_str_lit("set_slowmode"), py_int(2), py_str_lit("set_nsfw"), py_int(2), py_str_lit("set_channel_category"), py_int(2), py_str_lit("set_channel_position"), py_int(2), py_str_lit("set_channel_overwrite"), py_int(2), py_str_lit("clear_channel_overwrite"), py_int(2), py_str_lit("delete_invite"), py_int(1), py_str_lit("delete_webhook"), py_int(1), py_str_lit("edit_webhook"), py_int(1), py_str_lit("send_webhook"), py_int(1), py_str_lit("join_thread"), py_int(1), py_str_lit("leave_thread"), py_int(1), py_str_lit("add_thread_member"), py_int(2), py_str_lit("remove_thread_member"), py_int(2), py_str_lit("archive_thread"), py_int(1), py_str_lit("unarchive_thread"), py_int(1), py_str_lit("lock_thread"), py_int(1), py_str_lit("unlock_thread"), py_int(1), py_str_lit("edit_thread"), py_int(1), py_str_lit("delete_thread"), py_int(1), py_str_lit("add_thread_tags"), py_int(2), py_str_lit("remove_thread_tags"), py_int(2), py_str_lit("set_thread_tags"), py_int(2), py_str_lit("crosspost"), py_int(1), py_str_lit("publish_message"), py_int(1), py_str_lit("edit_stage"), py_int(1), py_str_lit("end_stage"), py_int(1), py_str_lit("invite_speaker"), py_int(1), py_str_lit("move_to_audience"), py_int(1), py_str_lit("edit_scheduled_event"), py_int(1), py_str_lit("delete_scheduled_event"), py_int(1), py_str_lit("start_scheduled_event"), py_int(1), py_str_lit("end_scheduled_event"), py_int(1), py_str_lit("cancel_scheduled_event"), py_int(1), py_str_lit("edit_automod_rule"), py_int(1), py_str_lit("delete_automod_rule"), py_int(1), py_str_lit("edit_guild"), py_int(1), py_str_lit("edit_emoji"), py_int(1), py_str_lit("delete_emoji"), py_int(1), py_str_lit("edit_forum_tag"), py_int(1), py_str_lit("delete_forum_tag"), py_int(1), py_str_lit("edit_sticker"), py_int(1), py_str_lit("delete_sticker"), py_int(1), py_str_lit("edit_soundboard_sound"), py_int(1), py_str_lit("delete_soundboard_sound"), py_int(1), py_str_lit("play_soundboard_sound"), py_int(2), py_str_lit("send_soundboard_sound"), py_int(2), py_str_lit("mute_member"), py_int(1), py_str_lit("unmute_member"), py_int(1), py_str_lit("deafen_member"), py_int(1), py_str_lit("undeafen_member"), py_int(1), py_str_lit("move_member"), py_int(2), py_str_lit("disconnect_member"), py_int(1), py_str_lit("remove_user_reaction"), py_int(3), py_str_lit("clear_reaction"), py_int(2), py_str_lit("edit_channel_overwrite"), py_int(2), py_str_lit("sync_channel_permissions"), py_int(1), py_str_lit("lock_channel"), py_int(1), py_str_lit("unlock_channel"), py_int(1), py_str_lit("send_sticker"), py_int(2), py_str_lit("start_recording"), py_int(0), py_str_lit("stop_recording"), py_int(0), py_str_lit("start_video"), py_int(1), py_str_lit("stop_video"), py_int(0), py_str_lit("leave_guild"), py_int(1)]), v_kind.clone());
	v_unary_first = py_bool(py_in_strs(v_kind.clone(), &["edit_role", "edit_channel", "edit_webhook", "set_channel_overwrite", "clear_channel_overwrite", "edit_thread", "edit_stage", "edit_scheduled_event", "edit_automod_rule", "edit_guild", "edit_emoji", "edit_sticker", "edit_soundboard_sound", "edit_forum_tag", "add_thread_member", "remove_thread_member", "add_thread_tags", "remove_thread_tags", "set_thread_tags", "play_soundboard_sound", "send_soundboard_sound", "edit_channel_overwrite", "send_sticker", "move_member"]));
	for tmp2 in py_iter_of(&py_builtin("range", &[v_arity.clone()], &py_nil())) {
		v_index = tmp2;
		if py_truthy(&{ let tmp3 = py_bool(py_in_strs(v_kind.clone(), &["add_thread_tags", "remove_thread_tags", "set_thread_tags"])); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_eq(v_index.clone(), py_int(0))) } }) {
			v_target = fn_parser_Parser_parse_primary(v_self.clone(), &[], &py_nil());
			while py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(".")], &py_nil())) {
				v_dot = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				v_prop = fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("プロパティ名")], &py_nil());
				v_target = py_construct_named("Property", &[], &py_kw_pairs(&[("target", v_target.clone()), ("name", py_to_str_value(py_get_attr(v_prop.clone(), "value"))), ("line", py_get_attr(v_dot.clone(), "line"))]));
			}
			let _ = py_append(v_args.clone(), v_target.clone());
		} else {
			if py_truthy(&{ let tmp4 = v_unary_first.clone(); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_compare(v_index.clone(), py_int(2)) < 0) } }) {
				let _ = py_append(v_args.clone(), fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil()));
			} else {
				let _ = py_append(v_args.clone(), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
			}
		}
	}
	if py_truthy(&{ let tmp5 = py_bool(py_in_strs(v_kind.clone(), &["send_dm", "send_webhook"])); if !py_truthy(&tmp5) { tmp5 } else { fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("{")], &py_nil()) } }) {
		v_payload = fn_parser_Parser_parse_payload(v_self.clone(), &[], &py_nil());
	} else {
		if py_truthy(&py_bool(py_in_strs(v_kind.clone(), &["send_dm", "send_webhook"]))) {
			let _ = py_append(v_args.clone(), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
			let _ = py_update(v_options.clone(), fn_parser_Parser__parse_trailing_options(v_self.clone(), &[], &py_nil()));
		}
	}
	v_modifiers = py_set_of(vec![py_str_lit("reason"), py_str_lit("delete_days"), py_str_lit("minutes"), py_str_lit("hours"), py_str_lit("days"), py_str_lit("volume"), py_str_lit("rate"), py_str_lit("speaker"), py_str_lit("loop"), py_str_lit("delay"), py_str_lit("name"), py_str_lit("color"), py_str_lit("position"), py_str_lit("hoist"), py_str_lit("mentionable"), py_str_lit("permissions"), py_str_lit("category"), py_str_lit("topic"), py_str_lit("slowmode"), py_str_lit("nsfw"), py_str_lit("allow"), py_str_lit("deny"), py_str_lit("username"), py_str_lit("avatar_url"), py_str_lit("archived"), py_str_lit("locked"), py_str_lit("invitable"), py_str_lit("pinned"), py_str_lit("auto_archive_minutes"), py_str_lit("tags"), py_str_lit("description"), py_str_lit("location"), py_str_lit("channel"), py_str_lit("start_at"), py_str_lit("end_at"), py_str_lit("entity_type"), py_str_lit("privacy"), py_str_lit("enabled"), py_str_lit("keywords"), py_str_lit("regex_patterns"), py_str_lit("presets"), py_str_lit("allow_list"), py_str_lit("mention_limit"), py_str_lit("mention_raid_protection"), py_str_lit("actions"), py_str_lit("alert_channel"), py_str_lit("timeout_minutes"), py_str_lit("custom_message"), py_str_lit("exempt_roles"), py_str_lit("exempt_channels"), py_str_lit("event_type"), py_str_lit("trigger_type"), py_str_lit("icon"), py_str_lit("banner"), py_str_lit("afk_channel"), py_str_lit("afk_timeout"), py_str_lit("system_channel"), py_str_lit("rules_channel"), py_str_lit("public_updates_channel"), py_str_lit("preferred_locale"), py_str_lit("verification_level"), py_str_lit("default_notifications"), py_str_lit("explicit_content_filter"), py_str_lit("premium_progress_bar"), py_str_lit("clear_icon"), py_str_lit("clear_banner"), py_str_lit("image"), py_str_lit("clear_image"), py_str_lit("splash"), py_str_lit("discovery_splash"), py_str_lit("clear_splash"), py_str_lit("clear_discovery_splash"), py_str_lit("system_channel_flags"), py_str_lit("default_sort_order"), py_str_lit("default_layout"), py_str_lit("require_tag"), py_str_lit("default_thread_slowmode"), py_str_lit("default_reaction_emoji"), py_str_lit("moderated"), py_str_lit("roles"), py_str_lit("emoji"), py_str_lit("volume"), py_str_lit("listen"), py_str_lit("consent_notice"), py_str_lit("notice_channel"), py_str_lit("max_seconds"), py_str_lit("language"), py_str_lit("transcribe"), py_str_lit("keep_recording"), py_str_lit("neutral"), py_str_lit("silent")]);
	while py_truthy(&{ let tmp6 = py_bool(py_eq(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_in(py_get_attr(fn_parser_Parser_peek(v_self.clone(), &[], &py_nil()), "value"), v_modifiers.clone())) } }) {
		v_key_token = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_key = py_to_str_value(py_get_attr(v_key_token.clone(), "value"));
		if py_truthy(&py_bool(py_in(v_key.clone(), v_options.clone()))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp8 = String::new();
py_push_str_of(&mut tmp8, &v_key.clone());
tmp8.push_str(" が重なっています。");
py_string(tmp8)
}, v_start.clone()], &py_nil()));
		}
		if py_truthy(&py_bool(py_eq(v_key.clone(), py_str_lit("silent")))) {
			let _ = py_set_index(v_options.clone(), v_key.clone(), py_bool(true));
		} else {
			if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["loop", "clear_icon", "clear_banner", "clear_image", "clear_splash", "clear_discovery_splash", "listen", "transcribe", "keep_recording"]))) {
				let _ = py_set_index(v_options.clone(), v_key.clone(), py_construct_named("Literal", &[], &py_kw_pairs(&[("value", py_bool(true)), ("line", py_get_attr(v_key_token.clone(), "line"))])));
			} else {
				if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["permissions", "allow", "deny", "neutral"]))) {
					let _ = py_set_index(v_options.clone(), v_key.clone(), fn_parser_Parser__parse_permission_list(v_self.clone(), &[v_key_token.clone()], &py_nil()));
				} else {
					if py_truthy(&py_bool(py_in_strs(v_key.clone(), &["category", "position", "slowmode", "hoist", "mentionable", "nsfw", "archived", "locked", "invitable", "pinned", "auto_archive_minutes", "tags", "channel", "enabled", "keywords", "regex_patterns", "presets", "allow_list", "mention_limit", "mention_raid_protection", "actions", "alert_channel", "timeout_minutes", "exempt_roles", "exempt_channels", "afk_channel", "afk_timeout", "system_channel", "rules_channel", "public_updates_channel", "premium_progress_bar", "roles", "volume", "notice_channel", "max_seconds", "system_channel_flags", "require_tag", "default_thread_slowmode", "moderated"]))) {
						let _ = py_set_index(v_options.clone(), v_key.clone(), fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil()));
					} else {
						let _ = py_set_index(v_options.clone(), v_key.clone(), fn_parser_Parser_parse_additive(v_self.clone(), &[], &py_nil()));
					}
				}
			}
		}
	}
	v_aliases = py_dict_of(vec![py_str_lit("clear_nickname"), py_tuple_of(vec![py_str_lit("set_nickname"), py_nil()]), py_str_lit("rename_role"), py_tuple_of(vec![py_str_lit("edit_role"), py_str_lit("name")]), py_str_lit("set_role_color"), py_tuple_of(vec![py_str_lit("edit_role"), py_str_lit("color")]), py_str_lit("set_role_position"), py_tuple_of(vec![py_str_lit("edit_role"), py_str_lit("position")]), py_str_lit("set_slowmode"), py_tuple_of(vec![py_str_lit("edit_channel"), py_str_lit("slowmode")]), py_str_lit("set_nsfw"), py_tuple_of(vec![py_str_lit("edit_channel"), py_str_lit("nsfw")]), py_str_lit("set_channel_category"), py_tuple_of(vec![py_str_lit("edit_channel"), py_str_lit("category")]), py_str_lit("set_channel_position"), py_tuple_of(vec![py_str_lit("edit_channel"), py_str_lit("position")]), py_str_lit("publish_message"), py_tuple_of(vec![py_str_lit("crosspost"), py_nil()]), py_str_lit("send_soundboard_sound"), py_tuple_of(vec![py_str_lit("play_soundboard_sound"), py_nil()])]);
	if py_truthy(&py_bool(py_in(v_kind.clone(), v_aliases.clone()))) {
		let tmp9 = py_unpack(py_index(v_aliases.clone(), v_kind.clone()), 2);
		v_target_kind = tmp9[0].clone();
		v_option_key = tmp9[1].clone();
		if py_truthy(&py_bool(py_is(v_option_key.clone(), py_nil()))) {
			if py_truthy(&py_bool(py_eq(v_kind.clone(), py_str_lit("clear_nickname")))) {
				let _ = py_append(v_args.clone(), py_construct_named("Literal", &[], &py_kw_pairs(&[("value", py_str_lit("")), ("line", py_get_attr(v_start.clone(), "line"))])));
			}
		} else {
			if py_truthy(&py_bool(py_in(v_option_key.clone(), v_options.clone()))) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp11 = String::new();
py_push_str_of(&mut tmp11, &v_option_key.clone());
tmp11.push_str(" が重なっています。");
py_string(tmp11)
}, v_start.clone()], &py_nil()));
			}
			let _ = py_set_index(v_options.clone(), v_option_key.clone(), py_pop(v_args.clone(), 0, py_nil(), py_nil()));
		}
		v_kind = v_target_kind.clone();
	}
	return py_construct_named("ActionStmt", &[], &py_kw_pairs(&[("kind", v_kind.clone()), ("args", v_args.clone()), ("line", py_get_attr(v_start.clone(), "line")), ("options", v_options.clone()), ("payload", v_payload.clone())]));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_permission_list(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_start: PyValue = py_pos(pos, kw, 0, "start", py_missing());
	let mut v_names: PyValue = py_nil();
	if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("[")], &py_nil())) {
		return fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil());
	}
	v_names = fn_parser_Parser__parse_ident_list(v_self.clone(), &[py_str_lit("権限名")], &py_nil());
	return py_construct_named("ListLiteral", &[], &py_kw_pairs(&[("items", {
let tmp2 = v_names.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_name = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_name.set(tmp3);
	tmp1_out.push(py_construct_named("Literal", &[], &py_kw_pairs(&[("value", v_name.get()), ("line", py_get_attr(v_start.clone(), "line"))])));
}
py_list_of(tmp1_out)
}), ("line", py_get_attr(v_start.clone(), "line"))]));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_expression(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	return fn_parser_Parser_parse_or(v_self.clone(), &[], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_or(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_left: PyValue = py_nil();
	let mut v_op: PyValue = py_nil();
	let mut v_right: PyValue = py_nil();
	v_left = fn_parser_Parser_parse_and(v_self.clone(), &[], &py_nil());
	while py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("or")], &py_nil())) {
		v_op = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_right = fn_parser_Parser_parse_and(v_self.clone(), &[], &py_nil());
		v_left = py_construct_named("Binary", &[], &py_kw_pairs(&[("op", py_str_lit("or")), ("left", v_left.clone()), ("right", v_right.clone()), ("line", py_get_attr(v_op.clone(), "line"))]));
	}
	return v_left.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_and(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_left: PyValue = py_nil();
	let mut v_op: PyValue = py_nil();
	let mut v_right: PyValue = py_nil();
	v_left = fn_parser_Parser_parse_comparison(v_self.clone(), &[], &py_nil());
	while py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("and")], &py_nil())) {
		v_op = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_right = fn_parser_Parser_parse_comparison(v_self.clone(), &[], &py_nil());
		v_left = py_construct_named("Binary", &[], &py_kw_pairs(&[("op", py_str_lit("and")), ("left", v_left.clone()), ("right", v_right.clone()), ("line", py_get_attr(v_op.clone(), "line"))]));
	}
	return v_left.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_comparison(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_left: PyValue = py_nil();
	let mut v_op_token: PyValue = py_nil();
	let mut v_right: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	v_left = fn_parser_Parser_parse_additive(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_bool(true)) {
		v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
		if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("SYMBOL"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(v_token.clone(), "value"), &["==", "!=", "<", "<=", ">", ">="])) } }) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_right = fn_parser_Parser_parse_additive(v_self.clone(), &[], &py_nil());
			v_left = py_construct_named("Binary", &[], &py_kw_pairs(&[("op", py_to_str_value(py_get_attr(v_token.clone(), "value"))), ("left", v_left.clone()), ("right", v_right.clone()), ("line", py_get_attr(v_token.clone(), "line"))]));
		} else {
			if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("exists")], &py_nil())) {
				v_op_token = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				v_left = py_construct_named("Unary", &[], &py_kw_pairs(&[("op", py_str_lit("exists")), ("operand", v_left.clone()), ("line", py_get_attr(v_op_token.clone(), "line"))]));
			} else {
				if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("contains")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					v_right = fn_parser_Parser_parse_additive(v_self.clone(), &[], &py_nil());
					v_left = py_construct_named("Binary", &[], &py_kw_pairs(&[("op", py_str_lit("contains")), ("left", v_left.clone()), ("right", v_right.clone()), ("line", py_get_attr(v_token.clone(), "line"))]));
				} else {
					return v_left.clone();
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_additive(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_left: PyValue = py_nil();
	let mut v_op: PyValue = py_nil();
	let mut v_right: PyValue = py_nil();
	v_left = fn_parser_Parser_parse_multiplicative(v_self.clone(), &[], &py_nil());
	while py_truthy(&{ let tmp1 = fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("+")], &py_nil()); if py_truthy(&tmp1) { tmp1 } else { fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("-")], &py_nil()) } }) {
		v_op = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_right = fn_parser_Parser_parse_multiplicative(v_self.clone(), &[], &py_nil());
		v_left = py_construct_named("Binary", &[], &py_kw_pairs(&[("op", py_to_str_value(py_get_attr(v_op.clone(), "value"))), ("left", v_left.clone()), ("right", v_right.clone()), ("line", py_get_attr(v_op.clone(), "line"))]));
	}
	return v_left.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_multiplicative(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_left: PyValue = py_nil();
	let mut v_op: PyValue = py_nil();
	let mut v_right: PyValue = py_nil();
	v_left = fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil());
	while py_truthy(&{ let tmp1 = fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("*")], &py_nil()); if py_truthy(&tmp1) { tmp1 } else { { let tmp2 = fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("/")], &py_nil()); if py_truthy(&tmp2) { tmp2 } else { fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("%")], &py_nil()) } } } }) {
		v_op = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_right = fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil());
		v_left = py_construct_named("Binary", &[], &py_kw_pairs(&[("op", py_to_str_value(py_get_attr(v_op.clone(), "value"))), ("left", v_left.clone()), ("right", v_right.clone()), ("line", py_get_attr(v_op.clone(), "line"))]));
	}
	return v_left.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_unary(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("not")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("Unary", &[], &py_kw_pairs(&[("op", py_str_lit("not")), ("operand", fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil())), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("-")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("Unary", &[], &py_kw_pairs(&[("op", py_str_lit("-")), ("operand", fn_parser_Parser_parse_unary(v_self.clone(), &[], &py_nil())), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	return fn_parser_Parser_parse_postfix(v_self.clone(), &[], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_postfix(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_args: PyValue = py_nil();
	let mut v_bracket: PyValue = py_nil();
	let mut v_dot: PyValue = py_nil();
	let mut v_expr: PyValue = py_nil();
	let mut v_index: PyValue = py_nil();
	let mut v_name: PyValue = py_nil();
	let mut v_paren: PyValue = py_nil();
	v_expr = fn_parser_Parser_parse_primary(v_self.clone(), &[], &py_nil());
	while py_truthy(&py_bool(true)) {
		if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(".")], &py_nil())) {
			v_dot = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			v_name = fn_parser_Parser_expect_ident(v_self.clone(), &[py_str_lit("プロパティ名")], &py_nil());
			v_expr = py_construct_named("Property", &[], &py_kw_pairs(&[("target", v_expr.clone()), ("name", py_to_str_value(py_get_attr(v_name.clone(), "value"))), ("line", py_get_attr(v_dot.clone(), "line"))]));
		} else {
			if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("[")], &py_nil())) {
				v_bracket = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
				v_index = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
				let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
				let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("]"), py_str_lit("添字")], &py_nil());
				v_expr = py_construct_named("Index", &[], &py_kw_pairs(&[("target", v_expr.clone()), ("index", v_index.clone()), ("line", py_get_attr(v_bracket.clone(), "line"))]));
			} else {
				if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("(")], &py_nil())) {
					v_paren = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					v_args = py_list_of(vec![]);
					let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
					if py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(")")], &py_nil()))) {
						while py_truthy(&py_bool(true)) {
							let _ = py_append(v_args.clone(), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
							let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
							if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
								let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
								let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
								continue;
							}
							break;
						}
					}
					let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit(")"), py_str_lit("呼び出し")], &py_nil());
					v_expr = py_construct_named("Call", &[], &py_kw_pairs(&[("func", v_expr.clone()), ("args", v_args.clone()), ("line", py_get_attr(v_paren.clone(), "line"))]));
				} else {
					return v_expr.clone();
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser_parse_primary(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_expr: PyValue = py_nil();
	let mut v_items: PyValue = py_nil();
	let mut v_key: PyValue = py_nil();
	let mut v_key_token: PyValue = py_nil();
	let mut v_record_items: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	v_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("NUMBER")))) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("Literal", &[], &py_kw_pairs(&[("value", py_get_attr(v_token.clone(), "value")), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("STRING")))) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return fn_parser_Parser__string_template(v_self.clone(), &[v_token.clone()], &py_nil());
	}
	if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("(")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_expr = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit(")"), py_str_lit("括弧")], &py_nil());
		return v_expr.clone();
	}
	if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("[")], &py_nil())) {
		v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_items = py_list_of(vec![]);
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("]")], &py_nil()))) {
			while py_truthy(&py_bool(true)) {
				let _ = py_append(v_items.clone(), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil()));
				let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
				if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
					if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("]")], &py_nil())) {
						break;
					}
					continue;
				}
				break;
			}
		}
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("]"), py_str_lit("リスト")], &py_nil());
		return py_construct_named("ListLiteral", &[], &py_kw_pairs(&[("items", v_items.clone()), ("line", py_get_attr(v_start.clone(), "line"))]));
	}
	if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("{")], &py_nil())) {
		v_start = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_record_items = py_list_of(vec![]);
		let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
		if py_truthy(&py_unary_op(0, fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil()))) {
			while py_truthy(&py_bool(true)) {
				v_key_token = fn_parser_Parser_peek(v_self.clone(), &[], &py_nil());
				if py_truthy(&py_bool(py_eq(py_get_attr(v_key_token.clone(), "kind"), py_str_lit("IDENT")))) {
					v_key = py_to_str_value(py_get_attr(v_key_token.clone(), "value"));
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
				} else {
					if py_truthy(&py_bool(py_eq(py_get_attr(v_key_token.clone(), "kind"), py_str_lit("STRING")))) {
						v_key = fn_parser_Parser__plain_string(v_self.clone(), &[v_key_token.clone()], &py_nil());
						let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					} else {
						return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("レコードのキーには名前が必要です。"), v_key_token.clone()], &py_nil()));
					}
				}
				let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit(":"), py_str_lit("レコード")], &py_nil());
				let _ = py_append(v_record_items.clone(), py_tuple_of(vec![v_key.clone(), fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil())]));
				let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
				if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit(",")], &py_nil())) {
					let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
					let _ = fn_parser_Parser_skip_separators(v_self.clone(), &[], &py_nil());
					if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("}")], &py_nil())) {
						break;
					}
					continue;
				}
				break;
			}
		}
		let _ = fn_parser_Parser_expect_symbol(v_self.clone(), &[py_str_lit("}"), py_str_lit("レコード")], &py_nil());
		return py_construct_named("RecordLiteral", &[], &py_kw_pairs(&[("items", v_record_items.clone()), ("line", py_get_attr(v_start.clone(), "line"))]));
	}
	if py_truthy(&{ let tmp1 = py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_in_strs(py_get_attr(v_token.clone(), "value"), &["send", "reply", "followup"])) } }) {
		return fn_parser_Parser__parse_send_expression(v_self.clone(), &[], &py_nil());
	}
	if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "kind"), py_str_lit("IDENT")))) {
		if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "value"), py_str_lit("true")))) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			return py_construct_named("Literal", &[], &py_kw_pairs(&[("value", py_bool(true)), ("line", py_get_attr(v_token.clone(), "line"))]));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "value"), py_str_lit("false")))) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			return py_construct_named("Literal", &[], &py_kw_pairs(&[("value", py_bool(false)), ("line", py_get_attr(v_token.clone(), "line"))]));
		}
		if py_truthy(&py_bool(py_eq(py_get_attr(v_token.clone(), "value"), py_str_lit("none")))) {
			let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
			return py_construct_named("Literal", &[], &py_kw_pairs(&[("value", py_nil()), ("line", py_get_attr(v_token.clone(), "line"))]));
		}
		if py_truthy(&py_bool(py_in(py_get_attr(v_token.clone(), "value"), G_PARSER_OPERATOR_WORDS.with(|c| c.borrow().clone())))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[{
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &py_get_attr(v_token.clone(), "value"));
tmp3.push_str(" は演算子・固定値のためここでは使えません。");
py_string(tmp3)
}, v_token.clone()], &py_nil()));
		}
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		return py_construct_named("Var", &[], &py_kw_pairs(&[("name", py_to_str_value(py_get_attr(v_token.clone(), "value"))), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("値が必要です。"), v_token.clone()], &py_nil()));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_send_expression(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_channel: PyValue = py_nil();
	let mut v_cls: PyValue = py_nil();
	let mut v_ephemeral: PyValue = py_nil();
	let mut v_kind: PyValue = py_nil();
	let mut v_token: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_token = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
	v_kind = py_to_str_value(py_get_attr(v_token.clone(), "value"));
	if py_truthy(&py_bool(py_eq(v_kind.clone(), py_str_lit("send")))) {
		v_channel = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("{")], &py_nil())) {
			return py_construct_named("Send", &[], &py_kw_pairs(&[("channel", v_channel.clone()), ("value", py_nil()), ("line", py_get_attr(v_token.clone(), "line")), ("payload", fn_parser_Parser_parse_payload(v_self.clone(), &[], &py_nil()))]));
		}
		v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
		return py_construct_named("Send", &[], &py_kw_pairs(&[("channel", v_channel.clone()), ("value", v_value.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("options", fn_parser_Parser__parse_trailing_options(v_self.clone(), &[], &py_nil()))]));
	}
	v_ephemeral = py_bool(false);
	if py_truthy(&fn_parser_Parser__is_ident(v_self.clone(), &[py_str_lit("ephemeral")], &py_nil())) {
		let _ = fn_parser_Parser_advance(v_self.clone(), &[], &py_nil());
		v_ephemeral = py_bool(true);
	}
	v_cls = { if py_truthy(&py_bool(py_eq(v_kind.clone(), py_str_lit("reply")))) { py_module_attr_lit("ast_nodes", "Reply") } else { py_module_attr_lit("ast_nodes", "Followup") } };
	if py_truthy(&fn_parser_Parser__is_symbol(v_self.clone(), &[py_str_lit("{")], &py_nil())) {
		return py_call(v_cls.clone(), &[], &py_kw_pairs(&[("value", py_nil()), ("ephemeral", v_ephemeral.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("payload", fn_parser_Parser_parse_payload(v_self.clone(), &[], &py_nil()))]));
	}
	v_value = fn_parser_Parser_parse_expression(v_self.clone(), &[], &py_nil());
	return py_call(v_cls.clone(), &[], &py_kw_pairs(&[("value", v_value.clone()), ("ephemeral", v_ephemeral.clone()), ("line", py_get_attr(v_token.clone(), "line")), ("options", fn_parser_Parser__parse_trailing_options(v_self.clone(), &[], &py_nil()))]));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__plain_string(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_token: PyValue = py_pos(pos, kw, 0, "token", py_missing());
	let mut v_text: PyValue = py_nil();
	v_text = py_to_str_value(py_get_attr(v_token.clone(), "value"));
	if py_truthy(&py_bool(py_in(py_str_lit("{"), py_replace(v_text.clone(), py_str_lit("\u{0}{"), py_str_lit(""), py_nil())))) {
		return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("ここでは文字列補間を使えません。"), v_token.clone()], &py_nil()));
	}
	return py_replace(py_replace(v_text.clone(), py_str_lit("\u{0}{"), py_str_lit("{"), py_nil()), py_str_lit("\u{0}}"), py_str_lit("}"), py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__string_template(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_token: PyValue = py_pos(pos, kw, 0, "token", py_missing());
	let mut v_buf: PyValue = py_nil();
	let mut v_ch: PyValue = py_nil();
	let mut v_cj: PyValue = py_nil();
	let mut v_depth: PyValue = py_nil();
	let mut v_end: PyValue = py_nil();
	let mut v_i: PyValue = py_nil();
	let mut v_in_string: PyValue = py_nil();
	let mut v_inner: PyValue = py_nil();
	let mut v_j: PyValue = py_nil();
	let mut v_parts: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	v_text = py_to_str_value(py_get_attr(v_token.clone(), "value"));
	v_parts = py_list_of(vec![]);
	v_buf = py_list_of(vec![]);
	v_i = py_int(0);
	while py_truthy(&py_bool(py_compare(v_i.clone(), py_len(v_text.clone())) < 0)) {
		v_ch = py_index(v_text.clone(), v_i.clone());
		if py_truthy(&{ let tmp1 = py_bool(py_eq(v_ch.clone(), py_str_lit("\u{0}"))); if !py_truthy(&tmp1) { tmp1 } else { py_bool(py_compare(py_bin_op(0, v_i.clone(), py_int(1)), py_len(v_text.clone())) < 0) } }) {
			let _ = py_append(v_buf.clone(), py_index(v_text.clone(), py_bin_op(0, v_i.clone(), py_int(1))));
			v_i = py_aug_op(0, v_i.clone(), py_int(2));
			continue;
		}
		if py_truthy(&py_bool(py_eq(v_ch.clone(), py_str_lit("{")))) {
			v_depth = py_int(0);
			v_end = py_unary_op(1, py_int(1));
			v_in_string = py_bool(false);
			for tmp2 in py_iter_of(&py_builtin("range", &[v_i.clone(), py_len(v_text.clone())], &py_nil())) {
				v_j = tmp2;
				v_cj = py_index(v_text.clone(), v_j.clone());
				if py_truthy(&py_bool(py_eq(v_cj.clone(), py_str_lit("\u{0}")))) {
					continue;
				}
				if py_truthy(&py_bool(py_eq(v_cj.clone(), py_str_lit("\"")))) {
					v_in_string = py_unary_op(0, v_in_string.clone());
				} else {
					if py_truthy(&{ let tmp3 = py_unary_op(0, v_in_string.clone()); if !py_truthy(&tmp3) { tmp3 } else { py_bool(py_eq(v_cj.clone(), py_str_lit("{"))) } }) {
						v_depth = py_aug_op(0, v_depth.clone(), py_int(1));
					} else {
						if py_truthy(&{ let tmp4 = py_unary_op(0, v_in_string.clone()); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(v_cj.clone(), py_str_lit("}"))) } }) {
							v_depth = py_aug_op(1, v_depth.clone(), py_int(1));
							if py_truthy(&py_bool(py_eq(v_depth.clone(), py_int(0)))) {
								v_end = v_j.clone();
								break;
							}
						}
					}
				}
			}
			if py_truthy(&py_bool(py_compare(v_end.clone(), py_int(0)) < 0)) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("文字列補間が閉じていません。"), v_token.clone()], &py_nil()));
			}
			v_inner = py_strip(py_slice(v_text.clone(), py_bin_op(0, v_i.clone(), py_int(1)), v_end.clone(), py_nil()), py_nil(), 0);
			if py_truthy(&py_unary_op(0, v_inner.clone())) {
				return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("文字列補間の中身が空です。"), v_token.clone()], &py_nil()));
			}
			if py_truthy(&v_buf.clone()) {
				let _ = py_append(v_parts.clone(), py_join(py_str_lit(""), v_buf.clone()));
				v_buf = py_list_of(vec![]);
			}
			let _ = py_append(v_parts.clone(), fn_parser_Parser__parse_inner_expression(v_self.clone(), &[v_inner.clone(), v_token.clone()], &py_nil()));
			v_i = py_bin_op(0, v_end.clone(), py_int(1));
			continue;
		}
		if py_truthy(&py_bool(py_eq(v_ch.clone(), py_str_lit("}")))) {
			return py_raise_value(fn_parser_Parser_error(v_self.clone(), &[py_str_lit("文字列の中の } は \\} と書いてください。"), v_token.clone()], &py_nil()));
		}
		let _ = py_append(v_buf.clone(), v_ch.clone());
		v_i = py_aug_op(0, v_i.clone(), py_int(1));
	}
	if py_truthy(&v_buf.clone()) {
		let _ = py_append(v_parts.clone(), py_join(py_str_lit(""), v_buf.clone()));
	}
	if py_truthy(&py_builtin("all", &[{
let tmp2 = v_parts.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_part = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_part.set(tmp3);
	tmp1_out.push(py_bool(py_is_instance_named(v_part.get(), &["str"])));
}
py_list_of(tmp1_out)
}], &py_nil())) {
		return py_construct_named("Literal", &[], &py_kw_pairs(&[("value", py_join(py_str_lit(""), v_parts.clone())), ("line", py_get_attr(v_token.clone(), "line"))]));
	}
	return py_construct_named("StringTemplate", &[], &py_kw_pairs(&[("parts", v_parts.clone()), ("line", py_get_attr(v_token.clone(), "line"))]));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__parse_inner_expression(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_);
	let mut v_inner: PyValue = py_pos(pos, kw, 0, "inner", py_missing());
	let v_token = PyCell::new(py_pos(pos, kw, 1, "token", py_missing()));
	let v_exc = PyCell::new(py_nil());
	let v_expr = PyCell::new(py_nil());
	let v_sub = PyCell::new(py_nil());
	v_sub.set(py_construct_named("Parser", &[fn_lexer_tokenize(py_nil(), &[v_inner.clone(), py_get_attr(v_self.get(), "filename")], &py_nil()), py_get_attr(v_self.get(), "filename")], &py_nil()));
	let tmp1_v_expr = v_expr.clone();
	let tmp2_v_sub = v_sub.clone();
	let tmp3_v_exc = v_exc.clone();
	let tmp4_v_self = v_self.clone();
	let tmp5_v_token = v_token.clone();
	let (tmp6, tmp7) = py_try(
		move || -> (String, PyValue) {
	let v_expr = tmp1_v_expr;
	let v_sub = tmp2_v_sub;
	v_expr.set(py_call(py_get_attr(v_sub.get(), "parse_expression"), &[], &py_nil()));
	let _ = py_call(py_get_attr(v_sub.get(), "skip_separators"), &[], &py_nil());
	if py_truthy(&py_bool(!py_eq(py_get_attr(py_call(py_get_attr(v_sub.get(), "peek"), &[], &py_nil()), "kind"), py_str_lit("EOF")))) {
		return ("".to_string(), py_raise_value(py_call(py_get_attr(v_sub.get(), "error"), &[py_str_lit("文字列補間の中身が正しくありません。")], &py_nil())));
	}
	("".to_string(), py_nil())
},
		vec![PyHandler { types: vec!["SabaError".to_string()], body: Rc::new(move |v__exc: PyValue| -> (String, PyValue) {
	let v_exc = tmp3_v_exc.clone();
	let v_self = tmp4_v_self.clone();
	let v_token = tmp5_v_token.clone();
	let v__exc = PyCell::new(v__exc);
	v_exc.set(v__exc.get());
	return ("".to_string(), py_raise_value(py_construct_named("SabaError", &[py_get_attr(v_exc.get(), "message"), py_get_attr(v_token.get(), "line"), py_get_attr(v_self.get(), "filename")], &py_nil())));
}) }],
		None);
	if tmp6 == "return" { return tmp7; }
	let _ = tmp7;
	let _ = fn_parser_Parser__fix_lines(v_self.get(), &[v_expr.get(), py_get_attr(v_token.get(), "line")], &py_nil());
	return v_expr.get();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_Parser__fix_lines(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_node: PyValue = py_pos(pos, kw, 0, "node", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_missing());
	let mut v__key: PyValue = py_nil();
	let mut v_arg: PyValue = py_nil();
	let mut v_attr: PyValue = py_nil();
	let mut v_child: PyValue = py_nil();
	let mut v_item: PyValue = py_nil();
	let mut v_part: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	if py_truthy(&py_bool(py_has_attr(&v_node.clone(), "line"))) {
		let _ = py_set_attr(v_node.clone(), "line", v_line.clone());
	}
	for tmp1 in py_iter_of(&py_tuple_of(vec![py_str_lit("target"), py_str_lit("operand"), py_str_lit("left"), py_str_lit("right"), py_str_lit("func"), py_str_lit("index")])) {
		v_attr = tmp1;
		v_child = py_get_attr_call(v_node.clone(), v_attr.clone(), py_nil(), true);
		if py_truthy(&py_bool(!py_is(v_child.clone(), py_nil()))) {
			let _ = fn_parser_Parser__fix_lines(v_self.clone(), &[v_child.clone(), v_line.clone()], &py_nil());
		}
	}
	if py_truthy(&py_bool(py_is_instance_named(v_node.clone(), &["Call"]))) {
		for tmp2 in py_iter_of(&py_get_attr(v_node.clone(), "args")) {
			v_arg = tmp2;
			let _ = fn_parser_Parser__fix_lines(v_self.clone(), &[v_arg.clone(), v_line.clone()], &py_nil());
		}
	}
	if py_truthy(&py_bool(py_is_instance_named(v_node.clone(), &["ListLiteral"]))) {
		for tmp3 in py_iter_of(&py_get_attr(v_node.clone(), "items")) {
			v_item = tmp3;
			let _ = fn_parser_Parser__fix_lines(v_self.clone(), &[v_item.clone(), v_line.clone()], &py_nil());
		}
	}
	if py_truthy(&py_bool(py_is_instance_named(v_node.clone(), &["RecordLiteral"]))) {
		for tmp4 in py_iter_of(&py_get_attr(v_node.clone(), "items")) {
			let tmp5 = py_unpack(tmp4, 2);
			v__key = tmp5[0].clone();
			v_value = tmp5[1].clone();
			let _ = fn_parser_Parser__fix_lines(v_self.clone(), &[v_value.clone(), v_line.clone()], &py_nil());
		}
	}
	if py_truthy(&py_bool(py_is_instance_named(v_node.clone(), &["StringTemplate"]))) {
		for tmp6 in py_iter_of(&py_get_attr(v_node.clone(), "parts")) {
			v_part = tmp6;
			if py_truthy(&py_unary_op(0, py_bool(py_is_instance_named(v_part.clone(), &["str"])))) {
				let _ = fn_parser_Parser__fix_lines(v_self.clone(), &[v_part.clone(), v_line.clone()], &py_nil());
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser__tag_filename(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_node: PyValue = py_pos(pos, kw, 0, "node", py_missing());
	let mut v_filename: PyValue = py_pos(pos, kw, 1, "filename", py_missing());
	let mut v_seen: PyValue = py_pos(pos, kw, 2, "seen", py_nil());
	let mut v_current: PyValue = py_nil();
	let mut v_marker: PyValue = py_nil();
	let mut v_stack: PyValue = py_nil();
	let mut v_values: PyValue = py_nil();
	let mut v_visited: PyValue = py_nil();
	v_visited = { if py_truthy(&py_bool(!py_is(v_seen.clone(), py_nil()))) { v_seen.clone() } else { py_builtin("set", &[], &py_nil()) } };
	v_stack = py_list_of(vec![v_node.clone()]);
	while py_truthy(&v_stack.clone()) {
		v_current = py_pop(v_stack.clone(), 0, py_nil(), py_nil());
		if py_truthy(&py_bool(py_is_instance(v_current.clone(), G_PARSER__PRIMITIVES.with(|c| c.borrow().clone())))) {
			continue;
		}
		v_marker = py_id(v_current.clone());
		if py_truthy(&py_bool(py_in(v_marker.clone(), v_visited.clone()))) {
			continue;
		}
		let _ = py_add(v_visited.clone(), v_marker.clone());
		if py_truthy(&py_bool(py_is_instance_named(v_current.clone(), &["list", "tuple"]))) {
			let _ = py_extend(v_stack.clone(), v_current.clone());
		} else {
			if py_truthy(&py_bool(py_is_instance_named(v_current.clone(), &["dict"]))) {
				let _ = py_extend(v_stack.clone(), py_values(v_current.clone()));
			} else {
				if py_truthy(&py_bool(py_is_instance_named(v_current.clone(), &["Node"]))) {
					let _ = py_set_attr(v_current.clone(), "filename", v_filename.clone());
					let _ = py_extend(v_stack.clone(), {
let tmp2 = py_get_attr(py_type_call(v_current.clone()), "_fields");
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_name = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v_name.set(tmp3);
	tmp1_out.push(py_get_attr_call(v_current.clone(), v_name.get(), py_nil(), false));
}
py_list_of(tmp1_out)
});
				} else {
					v_values = py_get_attr_or(v_current.clone(), "__dict__", || py_nil());
					if py_truthy(&py_bool(!py_is(v_values.clone(), py_nil()))) {
						let _ = py_extend(v_stack.clone(), py_values(v_values.clone()));
					}
				}
			}
		}
	}
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_parser_parse_source(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_source: PyValue = py_pos(pos, kw, 0, "source", py_missing());
	let mut v_filename: PyValue = py_pos(pos, kw, 1, "filename", py_nil());
	let mut v_program: PyValue = py_nil();
	v_program = py_call(py_get_attr(py_construct_named("Parser", &[fn_lexer_tokenize(py_nil(), &[v_source.clone(), v_filename.clone()], &py_nil()), v_filename.clone()], &py_nil()), "parse_program"), &[], &py_nil());
	let _ = fn_parser__tag_filename(py_nil(), &[v_program.clone(), v_filename.clone()], &py_nil());
	let _ = py_set_attr(v_program.clone(), "filename", v_filename.clone());
	if py_truthy(&v_filename.clone()) {
		let _ = py_set_attr(v_program.clone(), "source_files", py_list_of(vec![v_filename.clone()]));
		let _ = py_set_attr(v_program.clone(), "entry_file", v_filename.clone());
	}
	return v_program.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn py_init_parser() {
	let _ = py_register_class("Parser", py_class("Parser", vec![("__init__", py_func("__init__", fn_parser_Parser___init__)), ("peek", py_func("peek", fn_parser_Parser_peek)), ("advance", py_func("advance", fn_parser_Parser_advance)), ("error", py_func("error", fn_parser_Parser_error)), ("skip_separators", py_func("skip_separators", fn_parser_Parser_skip_separators)), ("_is_symbol", py_func("_is_symbol", fn_parser_Parser__is_symbol)), ("_is_ident", py_func("_is_ident", fn_parser_Parser__is_ident)), ("_peek_at", py_func("_peek_at", fn_parser_Parser__peek_at)), ("_next_is_symbol", py_func("_next_is_symbol", fn_parser_Parser__next_is_symbol)), ("expect_symbol", py_func("expect_symbol", fn_parser_Parser_expect_symbol)), ("expect_ident", py_func("expect_ident", fn_parser_Parser_expect_ident)), ("expect_new_name", py_func("expect_new_name", fn_parser_Parser_expect_new_name)), ("parse_program", py_func("parse_program", fn_parser_Parser_parse_program)), ("_parse_top_level", py_func("_parse_top_level", fn_parser_Parser__parse_top_level)), ("_parse_extension", py_func("_parse_extension", fn_parser_Parser__parse_extension)), ("parse_bot", py_func("parse_bot", fn_parser_Parser_parse_bot)), ("_parse_sharding", py_func("_parse_sharding", fn_parser_Parser__parse_sharding)), ("_parse_logging", py_func("_parse_logging", fn_parser_Parser__parse_logging)), ("_parse_http_settings", py_func("_parse_http_settings", fn_parser_Parser__parse_http_settings)), ("_parse_env_settings", py_func("_parse_env_settings", fn_parser_Parser__parse_env_settings)), ("_parse_speech_settings", py_func("_parse_speech_settings", fn_parser_Parser__parse_speech_settings)), ("_parse_external_commands", py_func("_parse_external_commands", fn_parser_Parser__parse_external_commands)), ("_fixed_value", py_func("_fixed_value", fn_parser_Parser__fixed_value)), ("_parse_string_list", py_func("_parse_string_list", fn_parser_Parser__parse_string_list)), ("_expect_enum_name", py_func("_expect_enum_name", fn_parser_Parser__expect_enum_name)), ("_parse_ident_list", py_func("_parse_ident_list", fn_parser_Parser__parse_ident_list)), ("_parse_presence_tail", py_func("_parse_presence_tail", fn_parser_Parser__parse_presence_tail)), ("parse_handler", py_func("parse_handler", fn_parser_Parser_parse_handler)), ("parse_declared_block", py_func("parse_declared_block", fn_parser_Parser_parse_declared_block)), ("parse_modal", py_func("parse_modal", fn_parser_Parser_parse_modal)), ("parse_modal_field", py_func("parse_modal_field", fn_parser_Parser_parse_modal_field)), ("_expect_string", py_func("_expect_string", fn_parser_Parser__expect_string)), ("parse_store", py_func("parse_store", fn_parser_Parser_parse_store)), ("parse_schedule", py_func("parse_schedule", fn_parser_Parser_parse_schedule)), ("_parse_params", py_func("_parse_params", fn_parser_Parser__parse_params)), ("parse_function", py_func("parse_function", fn_parser_Parser_parse_function)), ("parse_reminder", py_func("parse_reminder", fn_parser_Parser_parse_reminder)), ("parse_history", py_func("parse_history", fn_parser_Parser_parse_history)), ("_parse_command_name", py_func("_parse_command_name", fn_parser_Parser__parse_command_name)), ("_parse_locale", py_func("_parse_locale", fn_parser_Parser__parse_locale)), ("_parse_localization", py_func("_parse_localization", fn_parser_Parser__parse_localization)), ("_parse_cooldown", py_func("_parse_cooldown", fn_parser_Parser__parse_cooldown)), ("_parse_command_header", py_func("_parse_command_header", fn_parser_Parser__parse_command_header)), ("parse_command", py_func("parse_command", fn_parser_Parser_parse_command)), ("_parse_command_body", py_func("_parse_command_body", fn_parser_Parser__parse_command_body)), ("parse_command_group", py_func("parse_command_group", fn_parser_Parser_parse_command_group)), ("parse_context_menu", py_func("parse_context_menu", fn_parser_Parser_parse_context_menu)), ("parse_prefix_command", py_func("parse_prefix_command", fn_parser_Parser_parse_prefix_command)), ("parse_option", py_func("parse_option", fn_parser_Parser_parse_option)), ("_parse_choices", py_func("_parse_choices", fn_parser_Parser__parse_choices)), ("_parse_allow_mentions", py_func("_parse_allow_mentions", fn_parser_Parser__parse_allow_mentions)), ("_parse_trailing_options", py_func("_parse_trailing_options", fn_parser_Parser__parse_trailing_options)), ("parse_payload", py_func("parse_payload", fn_parser_Parser_parse_payload)), ("parse_poll", py_func("parse_poll", fn_parser_Parser_parse_poll)), ("parse_layout", py_func("parse_layout", fn_parser_Parser_parse_layout)), ("_parse_layout_items", py_func("_parse_layout_items", fn_parser_Parser__parse_layout_items)), ("_parse_layout_item", py_func("_parse_layout_item", fn_parser_Parser__parse_layout_item)), ("parse_embed", py_func("parse_embed", fn_parser_Parser_parse_embed)), ("_parse_button", py_func("_parse_button", fn_parser_Parser__parse_button)), ("parse_buttons", py_func("parse_buttons", fn_parser_Parser_parse_buttons)), ("_parse_select_option", py_func("_parse_select_option", fn_parser_Parser__parse_select_option)), ("parse_select", py_func("parse_select", fn_parser_Parser_parse_select)), ("parse_pages", py_func("parse_pages", fn_parser_Parser_parse_pages)), ("parse_block", py_func("parse_block", fn_parser_Parser_parse_block)), ("parse_statement", py_func("parse_statement", fn_parser_Parser_parse_statement)), ("_parse_remind", py_func("_parse_remind", fn_parser_Parser__parse_remind)), ("parse_action_statement", py_func("parse_action_statement", fn_parser_Parser_parse_action_statement)), ("_parse_permission_list", py_func("_parse_permission_list", fn_parser_Parser__parse_permission_list)), ("parse_expression", py_func("parse_expression", fn_parser_Parser_parse_expression)), ("parse_or", py_func("parse_or", fn_parser_Parser_parse_or)), ("parse_and", py_func("parse_and", fn_parser_Parser_parse_and)), ("parse_comparison", py_func("parse_comparison", fn_parser_Parser_parse_comparison)), ("parse_additive", py_func("parse_additive", fn_parser_Parser_parse_additive)), ("parse_multiplicative", py_func("parse_multiplicative", fn_parser_Parser_parse_multiplicative)), ("parse_unary", py_func("parse_unary", fn_parser_Parser_parse_unary)), ("parse_postfix", py_func("parse_postfix", fn_parser_Parser_parse_postfix)), ("parse_primary", py_func("parse_primary", fn_parser_Parser_parse_primary)), ("_parse_send_expression", py_func("_parse_send_expression", fn_parser_Parser__parse_send_expression)), ("_plain_string", py_func("_plain_string", fn_parser_Parser__plain_string)), ("_string_template", py_func("_string_template", fn_parser_Parser__string_template)), ("_parse_inner_expression", py_func("_parse_inner_expression", fn_parser_Parser__parse_inner_expression)), ("_fix_lines", py_func("_fix_lines", fn_parser_Parser__fix_lines))]));
	G_PARSER_RESERVED.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("bot"), py_str_lit("intents"), py_str_lit("on"), py_str_lit("command"), py_str_lit("description"), py_str_lit("option"), py_str_lit("required"), py_str_lit("default"), py_str_lit("min"), py_str_lit("max"), py_str_lit("let"), py_str_lit("if"), py_str_lit("else"), py_str_lit("reply"), py_str_lit("send"), py_str_lit("log"), py_str_lit("stop"), py_str_lit("ephemeral"), py_str_lit("true"), py_str_lit("false"), py_str_lit("and"), py_str_lit("or"), py_str_lit("not"), py_str_lit("contains"), py_str_lit("embed"), py_str_lit("buttons"), py_str_lit("button"), py_str_lit("select"), py_str_lit("modal"), py_str_lit("field"), py_str_lit("content"), py_str_lit("title"), py_str_lit("update"), py_str_lit("show_modal"), py_str_lit("disable"), py_str_lit("pages"), py_str_lit("page"), py_str_lit("persistent"), py_str_lit("owner_only"), py_str_lit("style"), py_str_lit("url"), py_str_lit("emoji"), py_str_lit("disabled"), py_str_lit("placeholder"), py_str_lit("label"), py_str_lit("paragraph"), py_str_lit("short"), py_str_lit("min_length"), py_str_lit("max_length"), py_str_lit("footer"), py_str_lit("color"), py_str_lit("thumbnail"), py_str_lit("image"), py_str_lit("inline"), py_str_lit("min_values"), py_str_lit("max_values"), py_str_lit("permission"), py_str_lit("bot_permission"), py_str_lit("bot_owner_only"), py_str_lit("guild_only"), py_str_lit("none"), py_str_lit("exists"), py_str_lit("components"), py_str_lit("store"), py_str_lit("schedule"), py_str_lit("reset"), py_str_lit("fn"), py_str_lit("return"), py_str_lit("for"), py_str_lit("in"), py_str_lit("break"), py_str_lit("continue"), py_str_lit("history"), py_str_lit("limit"), py_str_lit("guild_store"), py_str_lit("member_store"), py_str_lit("global_store"), py_str_lit("command_group"), py_str_lit("context_menu"), py_str_lit("prefix_command"), py_str_lit("defer"), py_str_lit("followup"), py_str_lit("edit_message"), py_str_lit("while"), py_str_lit("try"), py_str_lit("catch"), py_str_lit("finally"), py_str_lit("throw"), py_str_lit("import"), py_str_lit("extension"), py_str_lit("reminder"), py_str_lit("remind")]));
	G_PARSER_OPERATOR_WORDS.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("true"), py_str_lit("false"), py_str_lit("none"), py_str_lit("and"), py_str_lit("or"), py_str_lit("not"), py_str_lit("contains"), py_str_lit("exists"), py_str_lit("in"), py_str_lit("else")]));
	G_PARSER_DECLARATION_NAMES.with(|c| *c.borrow_mut() = py_tuple_of(vec![py_str_lit("bot"), py_str_lit("import"), py_str_lit("extension"), py_str_lit("on"), py_str_lit("command"), py_str_lit("command_group"), py_str_lit("context_menu"), py_str_lit("prefix_command"), py_str_lit("modal"), py_str_lit("store"), py_str_lit("schedule"), py_str_lit("reminder"), py_str_lit("fn"), py_str_lit("history")]));
	G_PARSER_BOT_SETTING_NAMES.with(|c| *c.borrow_mut() = py_tuple_of(vec![py_str_lit("intents"), py_str_lit("prefix"), py_str_lit("presence"), py_str_lit("voice_recording"), py_str_lit("command_sync"), py_str_lit("timezone"), py_str_lit("sharding"), py_str_lit("logging"), py_str_lit("http"), py_str_lit("reminder_restart"), py_str_lit("env"), py_str_lit("owner_id"), py_str_lit("owner_env"), py_str_lit("guild_leave"), py_str_lit("speech"), py_str_lit("execution_log"), py_str_lit("external_commands")]));
	G_PARSER_STATEMENT_NAMES.with(|c| *c.borrow_mut() = py_tuple_of(vec![py_str_lit("let"), py_str_lit("if"), py_str_lit("else"), py_str_lit("reply"), py_str_lit("followup"), py_str_lit("defer"), py_str_lit("send"), py_str_lit("update"), py_str_lit("edit_message"), py_str_lit("typing"), py_str_lit("purge_messages"), py_str_lit("show_modal"), py_str_lit("disable"), py_str_lit("log"), py_str_lit("stop"), py_str_lit("reset"), py_str_lit("return"), py_str_lit("break"), py_str_lit("continue"), py_str_lit("for"), py_str_lit("while"), py_str_lit("try"), py_str_lit("catch"), py_str_lit("finally"), py_str_lit("throw"), py_str_lit("remind")]));
	G_PARSER__PRIMITIVES.with(|c| *c.borrow_mut() = py_tuple_of(vec![py_type_value("str"), py_type_value("int"), py_type_value("float"), py_type_value("bool"), py_type_call(py_nil())]));
}
