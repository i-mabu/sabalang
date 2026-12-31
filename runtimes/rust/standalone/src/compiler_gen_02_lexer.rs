// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/lexer.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること
// 💡 Pythonのローカルは冒頭で全てnil宣言するため、
// 💡 未使用代入等の警告は生成関数ごとに許可している

thread_local! { static G_LEXER__ONE_CHAR: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }
thread_local! { static G_LEXER__TWO_CHAR: std::cell::RefCell<PyValue> = std::cell::RefCell::new(py_nil()); }

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_lexer_tokenize(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_source: PyValue = py_pos(pos, kw, 0, "source", py_missing());
	let v_filename = PyCell::new(py_pos(pos, kw, 1, "filename", py_nil()));
	let mut v_buf: PyValue = py_nil();
	let mut v_c: PyValue = py_nil();
	let mut v_ch: PyValue = py_nil();
	let mut v_closed: PyValue = py_nil();
	let v_error = PyCell::new(py_nil());
	let mut v_escapes: PyValue = py_nil();
	let mut v_i: PyValue = py_nil();
	let v_line = PyCell::new(py_nil());
	let mut v_n: PyValue = py_nil();
	let mut v_nxt: PyValue = py_nil();
	let mut v_seen_dot: PyValue = py_nil();
	let mut v_start: PyValue = py_nil();
	let mut v_start_line: PyValue = py_nil();
	let mut v_text: PyValue = py_nil();
	let mut v_tokens: PyValue = py_nil();
	let mut v_two: PyValue = py_nil();
	let mut v_value: PyValue = py_nil();
	v_tokens = py_list_of(vec![]);
	v_i = py_int(0);
	v_line.set(py_int(1));
	v_n = py_len(v_source.clone());
	v_error.set({
let v_filename = v_filename.clone();
let v_line = v_line.clone();
py_func_closure("error", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_message: PyValue = py_pos(pos, kw, 0, "message", py_missing());
let mut v_at_line: PyValue = py_pos(pos, kw, 1, "at_line", py_nil());
return py_construct_named("SabaError", &[v_message.clone(), { if py_truthy(&py_bool(py_is(v_at_line.clone(), py_nil()))) { v_line.get() } else { v_at_line.clone() } }, v_filename.get()], &py_nil());
}))
});
	while py_truthy(&py_bool(py_compare(v_i.clone(), v_n.clone()) < 0)) {
		v_ch = py_index(v_source.clone(), v_i.clone());
		if py_truthy(&py_bool(py_eq(v_ch.clone(), py_str_lit("\n")))) {
			let _ = py_append(v_tokens.clone(), py_construct_named("Token", &[py_str_lit("NEWLINE"), py_str_lit("\n"), v_line.get()], &py_nil()));
			v_line.set(py_aug_op(0, v_line.get(), py_int(1)));
			v_i = py_aug_op(0, v_i.clone(), py_int(1));
			continue;
		}
		if py_truthy(&py_bool(py_in(v_ch.clone(), py_str_lit(" \t\r")))) {
			v_i = py_aug_op(0, v_i.clone(), py_int(1));
			continue;
		}
		if py_truthy(&py_bool(py_eq(v_ch.clone(), py_str_lit("#")))) {
			while py_truthy(&{ let tmp1 = py_bool(py_compare(v_i.clone(), v_n.clone()) < 0); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_eq(py_index(v_source.clone(), v_i.clone()), py_str_lit("\n"))) } }) {
				v_i = py_aug_op(0, v_i.clone(), py_int(1));
			}
			continue;
		}
		if py_truthy(&py_bool(py_eq(v_ch.clone(), py_str_lit("\"")))) {
			v_start_line = v_line.get();
			v_i = py_aug_op(0, v_i.clone(), py_int(1));
			v_buf = py_list_of(vec![]);
			v_closed = py_bool(false);
			while py_truthy(&py_bool(py_compare(v_i.clone(), v_n.clone()) < 0)) {
				v_c = py_index(v_source.clone(), v_i.clone());
				if py_truthy(&py_bool(py_eq(v_c.clone(), py_str_lit("\n")))) {
					return py_raise_value(py_call(v_error.get(), &[py_str_lit("文字列が閉じていません。"), v_start_line.clone()], &py_nil()));
				}
				if py_truthy(&py_bool(py_eq(v_c.clone(), py_str_lit("\"")))) {
					v_closed = py_bool(true);
					v_i = py_aug_op(0, v_i.clone(), py_int(1));
					break;
				}
				if py_truthy(&{ let tmp2 = py_bool(py_eq(v_c.clone(), py_str_lit("\\"))); if !py_truthy(&tmp2) { tmp2 } else { py_bool(py_compare(py_bin_op(0, v_i.clone(), py_int(1)), v_n.clone()) < 0) } }) {
					v_nxt = py_index(v_source.clone(), py_bin_op(0, v_i.clone(), py_int(1)));
					v_escapes = py_dict_of(vec![py_str_lit("n"), py_str_lit("\n"), py_str_lit("t"), py_str_lit("\t"), py_str_lit("\""), py_str_lit("\""), py_str_lit("\\"), py_str_lit("\\"), py_str_lit("{"), py_str_lit("\u{0}{"), py_str_lit("}"), py_str_lit("\u{0}}")]);
					if py_truthy(&py_bool(!py_in(v_nxt.clone(), v_escapes.clone()))) {
						return py_raise_value(py_call(v_error.get(), &[{
let mut tmp4 = String::new();
tmp4.push_str("使えないエスケープ \\");
py_push_str_of(&mut tmp4, &v_nxt.clone());
tmp4.push_str(" です。");
py_string(tmp4)
}, v_start_line.clone()], &py_nil()));
					}
					let _ = py_append(v_buf.clone(), py_index(v_escapes.clone(), v_nxt.clone()));
					v_i = py_aug_op(0, v_i.clone(), py_int(2));
					continue;
				}
				let _ = py_append(v_buf.clone(), v_c.clone());
				v_i = py_aug_op(0, v_i.clone(), py_int(1));
			}
			if py_truthy(&py_unary_op(0, v_closed.clone())) {
				return py_raise_value(py_call(v_error.get(), &[py_str_lit("文字列が閉じていません。"), v_start_line.clone()], &py_nil()));
			}
			let _ = py_append(v_tokens.clone(), py_construct_named("Token", &[py_str_lit("STRING"), py_join(py_str_lit(""), v_buf.clone()), v_start_line.clone()], &py_nil()));
			continue;
		}
		if py_truthy(&py_str_pred(v_ch.clone(), 0)) {
			v_start = v_i.clone();
			v_seen_dot = py_bool(false);
			while py_truthy(&{ let tmp5 = py_bool(py_compare(v_i.clone(), v_n.clone()) < 0); if !py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_str_pred(py_index(v_source.clone(), v_i.clone()), 0); if py_truthy(&tmp6) { tmp6 } else { py_bool(py_eq(py_index(v_source.clone(), v_i.clone()), py_str_lit("."))) } } } }) {
				if py_truthy(&py_bool(py_eq(py_index(v_source.clone(), v_i.clone()), py_str_lit(".")))) {
					if py_truthy(&v_seen_dot.clone()) {
						break;
					}
					if py_truthy(&{ let tmp7 = py_bool(py_compare(py_bin_op(0, v_i.clone(), py_int(1)), v_n.clone()) >= 0); if py_truthy(&tmp7) { tmp7 } else { py_unary_op(0, py_str_pred(py_index(v_source.clone(), py_bin_op(0, v_i.clone(), py_int(1))), 0)) } }) {
						break;
					}
					v_seen_dot = py_bool(true);
				}
				v_i = py_aug_op(0, v_i.clone(), py_int(1));
			}
			v_text = py_slice(v_source.clone(), v_start.clone(), v_i.clone(), py_nil());
			v_value = { if py_truthy(&v_seen_dot.clone()) { py_builtin("float", &[v_text.clone()], &py_nil()) } else { py_builtin("int", &[v_text.clone()], &py_nil()) } };
			let _ = py_append(v_tokens.clone(), py_construct_named("Token", &[py_str_lit("NUMBER"), v_value.clone(), v_line.get()], &py_nil()));
			continue;
		}
		if py_truthy(&{ let tmp8 = py_str_pred(v_ch.clone(), 1); if py_truthy(&tmp8) { tmp8 } else { py_bool(py_eq(v_ch.clone(), py_str_lit("_"))) } }) {
			v_start = v_i.clone();
			while py_truthy(&{ let tmp9 = py_bool(py_compare(v_i.clone(), v_n.clone()) < 0); if !py_truthy(&tmp9) { tmp9 } else { { let tmp10 = py_str_pred(py_index(v_source.clone(), v_i.clone()), 2); if py_truthy(&tmp10) { tmp10 } else { py_bool(py_eq(py_index(v_source.clone(), v_i.clone()), py_str_lit("_"))) } } } }) {
				v_i = py_aug_op(0, v_i.clone(), py_int(1));
			}
			let _ = py_append(v_tokens.clone(), py_construct_named("Token", &[py_str_lit("IDENT"), py_slice(v_source.clone(), v_start.clone(), v_i.clone(), py_nil()), v_line.get()], &py_nil()));
			continue;
		}
		v_two = py_slice(v_source.clone(), v_i.clone(), py_bin_op(0, v_i.clone(), py_int(2)), py_nil());
		if py_truthy(&py_bool(py_in(v_two.clone(), G_LEXER__TWO_CHAR.with(|c| c.borrow().clone())))) {
			let _ = py_append(v_tokens.clone(), py_construct_named("Token", &[py_str_lit("SYMBOL"), v_two.clone(), v_line.get()], &py_nil()));
			v_i = py_aug_op(0, v_i.clone(), py_int(2));
			continue;
		}
		if py_truthy(&py_bool(py_in(v_ch.clone(), G_LEXER__ONE_CHAR.with(|c| c.borrow().clone())))) {
			let _ = py_append(v_tokens.clone(), py_construct_named("Token", &[py_str_lit("SYMBOL"), v_ch.clone(), v_line.get()], &py_nil()));
			v_i = py_aug_op(0, v_i.clone(), py_int(1));
			continue;
		}
		return py_raise_value(py_call(v_error.get(), &[{
let mut tmp12 = String::new();
tmp12.push_str("使えない文字 ");
tmp12.push_str(&py_repr(v_ch.clone()));
tmp12.push_str(" です。");
py_string(tmp12)
}], &py_nil()));
	}
	let _ = py_append(v_tokens.clone(), py_construct_named("Token", &[py_str_lit("EOF"), py_nil(), v_line.get()], &py_nil()));
	return v_tokens.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn py_init_lexer() {
	let _ = py_register_class("Token", py_class("Token", vec![]));
	G_LEXER__TWO_CHAR.with(|c| *c.borrow_mut() = py_set_of(vec![py_str_lit("=="), py_str_lit("!="), py_str_lit("<="), py_str_lit(">="), py_str_lit("+="), py_str_lit("-=")]));
	G_LEXER__ONE_CHAR.with(|c| *c.borrow_mut() = py_builtin("set", &[py_replace(py_str_lit("{}()[]:, .=<>+-*/%;"), py_str_lit(" "), py_str_lit(""), py_nil())], &py_nil()));
}
