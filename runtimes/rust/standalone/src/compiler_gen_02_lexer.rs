// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/lexer.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること

thread_local! { static G_LEXER__ONE_CHAR: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_LEXER__TWO_CHAR: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_lexer_tokenize(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_source = PyCell::new(py_pos(pos, kw, 0, "source", py_missing()));
	let v_filename = PyCell::new(py_pos(pos, kw, 1, "filename", py_nil()));
	let v_buf = PyCell::new(py_nil());
	let v_c = PyCell::new(py_nil());
	let v_ch = PyCell::new(py_nil());
	let v_closed = PyCell::new(py_nil());
	let v_error = PyCell::new(py_nil());
	let v_escapes = PyCell::new(py_nil());
	let v_i = PyCell::new(py_nil());
	let v_line = PyCell::new(py_nil());
	let v_n = PyCell::new(py_nil());
	let v_nxt = PyCell::new(py_nil());
	let v_seen_dot = PyCell::new(py_nil());
	let v_start = PyCell::new(py_nil());
	let v_start_line = PyCell::new(py_nil());
	let v_text = PyCell::new(py_nil());
	let v_tokens = PyCell::new(py_nil());
	let v_two = PyCell::new(py_nil());
	let v_value = PyCell::new(py_nil());
	v_tokens.set(py_list_of(vec![]));
	v_i.set(py_int(0));
	v_line.set(py_int(1));
	v_n.set(py_len(v_source.get()));
	v_error.set({
let v_filename = v_filename.clone();
let v_line = v_line.clone();
py_func_closure("error", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let v_message = PyCell::new(py_pos(pos, kw, 0, "message", py_missing()));
let v_at_line = PyCell::new(py_pos(pos, kw, 1, "at_line", py_nil()));
return py_call(py_class_value("SabaError"), &[v_message.get(), { if py_truthy(&py_bool(py_is(v_at_line.get(), py_nil()))) { v_line.get() } else { v_at_line.get() } }, v_filename.get()], &py_kw_dict(vec![]));
}))
});
	while py_truthy(&py_bool(py_compare(v_i.get(), v_n.get()) < 0)) {
		v_ch.set(py_index(v_source.get(), v_i.get()));
		if py_truthy(&py_bool(py_eq(v_ch.get(), py_str("\n")))) {
			let _ = py_append(v_tokens.get(), py_call(py_class_value("Token"), &[py_str("NEWLINE"), py_str("\n"), v_line.get()], &py_kw_dict(vec![])));
			v_line.set(py_aug_op("+=", v_line.get(), py_int(1)));
			v_i.set(py_aug_op("+=", v_i.get(), py_int(1)));
			continue;
		}
		if py_truthy(&py_bool(py_in(v_ch.get(), py_str(" \t\r")))) {
			v_i.set(py_aug_op("+=", v_i.get(), py_int(1)));
			continue;
		}
		if py_truthy(&py_bool(py_eq(v_ch.get(), py_str("#")))) {
			while py_truthy(&{ let tmp1 = py_bool(py_compare(v_i.get(), v_n.get()) < 0); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_eq(py_index(v_source.get(), v_i.get()), py_str("\n"))) } }) {
				v_i.set(py_aug_op("+=", v_i.get(), py_int(1)));
			}
			continue;
		}
		if py_truthy(&py_bool(py_eq(v_ch.get(), py_str("\"")))) {
			v_start_line.set(v_line.get());
			v_i.set(py_aug_op("+=", v_i.get(), py_int(1)));
			v_buf.set(py_list_of(vec![]));
			v_closed.set(py_bool(false));
			while py_truthy(&py_bool(py_compare(v_i.get(), v_n.get()) < 0)) {
				v_c.set(py_index(v_source.get(), v_i.get()));
				if py_truthy(&py_bool(py_eq(v_c.get(), py_str("\n")))) {
					return py_raise_value(py_call(v_error.get(), &[py_str("文字列が閉じていません。"), v_start_line.get()], &py_kw_dict(vec![])));
				}
				if py_truthy(&py_bool(py_eq(v_c.get(), py_str("\"")))) {
					v_closed.set(py_bool(true));
					v_i.set(py_aug_op("+=", v_i.get(), py_int(1)));
					break;
				}
				if py_truthy(&{ let tmp2 = py_bool(py_eq(v_c.get(), py_str("\\"))); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_compare(py_bin_op("+", v_i.get(), py_int(1)), v_n.get()) < 0) } }) {
					v_nxt.set(py_index(v_source.get(), py_bin_op("+", v_i.get(), py_int(1))));
					v_escapes.set(py_dict_of(vec![py_str("n"), py_str("\n"), py_str("t"), py_str("\t"), py_str("\""), py_str("\""), py_str("\\"), py_str("\\"), py_str("{"), py_str("\u{0}{"), py_str("}"), py_str("\u{0}}")]));
					if py_truthy(&py_bool(!py_in(v_nxt.get(), v_escapes.get()))) {
						return py_raise_value(py_call(v_error.get(), &[py_string(["使えないエスケープ \\".to_string(), py_str_of(v_nxt.get()), " です。".to_string()].concat()), v_start_line.get()], &py_kw_dict(vec![])));
					}
					let _ = py_append(v_buf.get(), py_index(v_escapes.get(), v_nxt.get()));
					v_i.set(py_aug_op("+=", v_i.get(), py_int(2)));
					continue;
				}
				let _ = py_append(v_buf.get(), v_c.get());
				v_i.set(py_aug_op("+=", v_i.get(), py_int(1)));
			}
			if py_truthy(&py_unary_op("not", v_closed.get())) {
				return py_raise_value(py_call(v_error.get(), &[py_str("文字列が閉じていません。"), v_start_line.get()], &py_kw_dict(vec![])));
			}
			let _ = py_append(v_tokens.get(), py_call(py_class_value("Token"), &[py_str("STRING"), py_join(py_str(""), v_buf.get()), v_start_line.get()], &py_kw_dict(vec![])));
			continue;
		}
		if py_truthy(&py_str_pred(v_ch.get(), 0)) {
			v_start.set(v_i.get());
			v_seen_dot.set(py_bool(false));
			while py_truthy(&{ let tmp3 = py_bool(py_compare(v_i.get(), v_n.get()) < 0); if !py_truthy(&tmp3) { tmp3 } else { { let tmp4 = py_str_pred(py_index(v_source.get(), v_i.get()), 0); if py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(py_index(v_source.get(), v_i.get()), py_str("."))) } } } }) {
				if py_truthy(&py_bool(py_eq(py_index(v_source.get(), v_i.get()), py_str(".")))) {
					if py_truthy(&v_seen_dot.get()) {
						break;
					}
					if py_truthy(&{ let tmp5 = py_bool(py_compare(py_bin_op("+", v_i.get(), py_int(1)), v_n.get()) >= 0); if py_truthy(&tmp5) { tmp5 } else { py_unary_op("not", py_str_pred(py_index(v_source.get(), py_bin_op("+", v_i.get(), py_int(1))), 0)) } }) {
						break;
					}
					v_seen_dot.set(py_bool(true));
				}
				v_i.set(py_aug_op("+=", v_i.get(), py_int(1)));
			}
			v_text.set(py_slice(v_source.get(), v_start.get(), v_i.get(), py_nil()));
			v_value.set({ if py_truthy(&v_seen_dot.get()) { py_builtin("float", &[v_text.get()], &py_kw_dict(vec![])) } else { py_builtin("int", &[v_text.get()], &py_kw_dict(vec![])) } });
			let _ = py_append(v_tokens.get(), py_call(py_class_value("Token"), &[py_str("NUMBER"), v_value.get(), v_line.get()], &py_kw_dict(vec![])));
			continue;
		}
		if py_truthy(&{ let tmp6 = py_str_pred(v_ch.get(), 1); if py_truthy(&tmp6) { tmp6 } else { py_bool(py_eq(v_ch.get(), py_str("_"))) } }) {
			v_start.set(v_i.get());
			while py_truthy(&{ let tmp7 = py_bool(py_compare(v_i.get(), v_n.get()) < 0); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_str_pred(py_index(v_source.get(), v_i.get()), 2); if py_truthy(&tmp8) { tmp8 } else { py_bool(py_eq(py_index(v_source.get(), v_i.get()), py_str("_"))) } } } }) {
				v_i.set(py_aug_op("+=", v_i.get(), py_int(1)));
			}
			let _ = py_append(v_tokens.get(), py_call(py_class_value("Token"), &[py_str("IDENT"), py_slice(v_source.get(), v_start.get(), v_i.get(), py_nil()), v_line.get()], &py_kw_dict(vec![])));
			continue;
		}
		v_two.set(py_slice(v_source.get(), v_i.get(), py_bin_op("+", v_i.get(), py_int(2)), py_nil()));
		if py_truthy(&py_bool(py_in(v_two.get(), G_LEXER__TWO_CHAR.with(|c| c.borrow().clone())))) {
			let _ = py_append(v_tokens.get(), py_call(py_class_value("Token"), &[py_str("SYMBOL"), v_two.get(), v_line.get()], &py_kw_dict(vec![])));
			v_i.set(py_aug_op("+=", v_i.get(), py_int(2)));
			continue;
		}
		if py_truthy(&py_bool(py_in(v_ch.get(), G_LEXER__ONE_CHAR.with(|c| c.borrow().clone())))) {
			let _ = py_append(v_tokens.get(), py_call(py_class_value("Token"), &[py_str("SYMBOL"), v_ch.get(), v_line.get()], &py_kw_dict(vec![])));
			v_i.set(py_aug_op("+=", v_i.get(), py_int(1)));
			continue;
		}
		return py_raise_value(py_call(v_error.get(), &[py_string(["使えない文字 ".to_string(), py_repr(v_ch.get()), " です。".to_string()].concat())], &py_kw_dict(vec![])));
	}
	let _ = py_append(v_tokens.get(), py_call(py_class_value("Token"), &[py_str("EOF"), py_nil(), v_line.get()], &py_kw_dict(vec![])));
	return v_tokens.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn py_init_lexer() {
	let _ = py_register_class("Token", py_class("Token", vec![]));
	G_LEXER__TWO_CHAR.with(|c| *c.borrow_mut() = py_set_of(vec![py_str("=="), py_str("!="), py_str("<="), py_str(">="), py_str("+="), py_str("-=")]));
	G_LEXER__ONE_CHAR.with(|c| *c.borrow_mut() = py_builtin("set", &[py_replace(py_str("{}()[]:, .=<>+-*/%;"), py_str(" "), py_str(""), py_nil())], &py_kw_dict(vec![])));
}
