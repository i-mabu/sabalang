// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/errors.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors__normalize(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	return py_replace(py_replace(py_lower(py_strip(v_name.get(), py_nil(), 0)), py_str("-"), py_str("_"), py_nil()), py_str(" "), py_str("_"), py_nil());
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors__singular(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_part = PyCell::new(py_nil());
	let v_parts = PyCell::new(py_nil());
	v_parts.set(py_list_of(vec![]));
	for tmp1 in py_iter(&py_split(v_name.get(), py_str("_"), py_nil(), "split")) {
		v_part.set(tmp1);
		if py_truthy(&{ let tmp2 = py_bool(py_compare(py_len(v_part.get()), py_int(3)) > 0); if !py_truthy(&tmp2) { tmp2 } else { py_ends_with(v_part.get(), py_str("ies")) } }) {
			v_part.set(py_bin_op("+", py_slice(v_part.get(), py_nil(), py_unary_op("-", py_int(3)), py_nil()), py_str("y")));
		} else {
			if py_truthy(&{ let tmp3 = py_bool(py_compare(py_len(v_part.get()), py_int(3)) > 0); if !py_truthy(&tmp3) { tmp3 } else { py_ends_with(v_part.get(), py_tuple_of(vec![py_str("ses"), py_str("xes"), py_str("zes"), py_str("ches"), py_str("shes")])) } }) {
				v_part.set(py_slice(v_part.get(), py_nil(), py_unary_op("-", py_int(2)), py_nil()));
			} else {
				if py_truthy(&{ let tmp4 = py_bool(py_compare(py_len(v_part.get()), py_int(1)) > 0); if !py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_ends_with(v_part.get(), py_str("s")); if !py_truthy(&tmp5) { tmp5 } else { py_unary_op("not", py_ends_with(v_part.get(), py_str("ss"))) } } } }) {
					v_part.set(py_slice(v_part.get(), py_nil(), py_unary_op("-", py_int(1)), py_nil()));
				}
			}
		}
		let _ = py_append(v_parts.get(), v_part.get());
	}
	return py_join(py_str("_"), v_parts.get());
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors__edit_distance(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_left = PyCell::new(py_pos(pos, kw, 0, "left", py_missing()));
	let v_right = PyCell::new(py_pos(pos, kw, 1, "right", py_missing()));
	let v_cols = PyCell::new(py_nil());
	let v_cost = PyCell::new(py_nil());
	let v_dist = PyCell::new(py_nil());
	let v_i = PyCell::new(py_nil());
	let v_j = PyCell::new(py_nil());
	let v_rows = PyCell::new(py_nil());
	v_rows.set(py_bin_op("+", py_len(v_left.get()), py_int(1)));
	v_cols.set(py_bin_op("+", py_len(v_right.get()), py_int(1)));
	v_dist.set({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v__ = PyCell::new(py_nil());
for tmp2 in py_iter(&py_builtin("range", &[v_rows.get()], &py_kw_dict(vec![]))) {
	v__.set(tmp2);
	tmp1_out.push(py_bin_op("*", py_list_of(vec![py_int(0)]), v_cols.get()));
}
py_list_of(tmp1_out)
});
	for tmp1 in py_iter(&py_builtin("range", &[v_rows.get()], &py_kw_dict(vec![]))) {
		v_i.set(tmp1);
		let _ = py_set_index(py_index(v_dist.get(), v_i.get()), py_int(0), v_i.get());
	}
	for tmp2 in py_iter(&py_builtin("range", &[v_cols.get()], &py_kw_dict(vec![]))) {
		v_j.set(tmp2);
		let _ = py_set_index(py_index(v_dist.get(), py_int(0)), v_j.get(), v_j.get());
	}
	for tmp3 in py_iter(&py_builtin("range", &[py_int(1), v_rows.get()], &py_kw_dict(vec![]))) {
		v_i.set(tmp3);
		for tmp4 in py_iter(&py_builtin("range", &[py_int(1), v_cols.get()], &py_kw_dict(vec![]))) {
			v_j.set(tmp4);
			v_cost.set({ if py_truthy(&py_bool(py_eq(py_index(v_left.get(), py_bin_op("-", v_i.get(), py_int(1))), py_index(v_right.get(), py_bin_op("-", v_j.get(), py_int(1)))))) { py_int(0) } else { py_int(1) } });
			let _ = py_set_index(py_index(v_dist.get(), v_i.get()), v_j.get(), py_builtin("min", &[py_bin_op("+", py_index(py_index(v_dist.get(), py_bin_op("-", v_i.get(), py_int(1))), v_j.get()), py_int(1)), py_bin_op("+", py_index(py_index(v_dist.get(), v_i.get()), py_bin_op("-", v_j.get(), py_int(1))), py_int(1)), py_bin_op("+", py_index(py_index(v_dist.get(), py_bin_op("-", v_i.get(), py_int(1))), py_bin_op("-", v_j.get(), py_int(1))), v_cost.get())], &py_kw_dict(vec![])));
			if py_truthy(&{ let tmp5 = py_bool(py_compare(v_i.get(), py_int(1)) > 0); if !py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_bool(py_compare(v_j.get(), py_int(1)) > 0); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(py_eq(py_index(v_left.get(), py_bin_op("-", v_i.get(), py_int(1))), py_index(v_right.get(), py_bin_op("-", v_j.get(), py_int(2))))); if !py_truthy(&tmp7) { tmp7 } else { py_bool(py_eq(py_index(v_left.get(), py_bin_op("-", v_i.get(), py_int(2))), py_index(v_right.get(), py_bin_op("-", v_j.get(), py_int(1))))) } } } } } }) {
				let _ = py_set_index(py_index(v_dist.get(), v_i.get()), v_j.get(), py_builtin("min", &[py_index(py_index(v_dist.get(), v_i.get()), v_j.get()), py_bin_op("+", py_index(py_index(v_dist.get(), py_bin_op("-", v_i.get(), py_int(2))), py_bin_op("-", v_j.get(), py_int(2))), py_int(1))], &py_kw_dict(vec![])));
			}
		}
	}
	return py_index(py_index(v_dist.get(), py_unary_op("-", py_int(1))), py_unary_op("-", py_int(1)));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors__score(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_candidate = PyCell::new(py_pos(pos, kw, 1, "candidate", py_missing()));
	let v_coverage = PyCell::new(py_nil());
	let v_distance = PyCell::new(py_nil());
	let v_longer = PyCell::new(py_nil());
	let v_normalized = PyCell::new(py_nil());
	let v_score = PyCell::new(py_nil());
	let v_shorter = PyCell::new(py_nil());
	let v_target = PyCell::new(py_nil());
	v_normalized.set(fn_errors__normalize(py_nil(), &[v_name.get()], &py_kw_dict(vec![])));
	v_target.set(fn_errors__normalize(py_nil(), &[v_candidate.get()], &py_kw_dict(vec![])));
	if py_truthy(&{ let tmp1 = py_unary_op("not", v_normalized.get()); if py_truthy(&tmp1) { tmp1 } else { py_unary_op("not", v_target.get()) } }) {
		return py_float(0.0);
	}
	if py_truthy(&py_bool(py_eq(v_normalized.get(), v_target.get()))) {
		return py_float(1.0);
	}
	if py_truthy(&py_bool(py_eq(fn_errors__singular(py_nil(), &[v_normalized.get()], &py_kw_dict(vec![])), fn_errors__singular(py_nil(), &[v_target.get()], &py_kw_dict(vec![]))))) {
		return py_float(0.98);
	}
	v_score.set(py_call(py_get_attr(py_call(py_module_attr("difflib", "SequenceMatcher"), &[py_nil(), v_normalized.get(), v_target.get()], &py_kw_dict(vec![])), "ratio"), &[], &py_kw_dict(vec![])));
	let tmp2 = py_unpack(py_call(py_builtin_value("sorted"), &[py_tuple_of(vec![v_normalized.get(), v_target.get()])], &py_kw_dict(vec![py_str("key"), py_builtin_value("len")])), 2);
	v_shorter.set(tmp2[0].clone());
	v_longer.set(tmp2[1].clone());
	if py_truthy(&{ let tmp3 = py_bool(py_compare(py_len(v_shorter.get()), py_int(3)) >= 0); if !py_truthy(&tmp3) { tmp3 } else { py_starts_with(v_longer.get(), v_shorter.get()) } }) {
		v_coverage.set(py_bin_op("/", py_len(v_shorter.get()), py_len(v_longer.get())));
		if py_truthy(&py_bool(py_compare(v_coverage.get(), py_float(0.55)) >= 0)) {
			v_score.set(py_builtin("max", &[v_score.get(), py_bin_op("+", py_float(0.75), py_bin_op("*", py_float(0.2), v_coverage.get()))], &py_kw_dict(vec![])));
		}
	}
	v_distance.set(fn_errors__edit_distance(py_nil(), &[v_normalized.get(), v_target.get()], &py_kw_dict(vec![])));
	if py_truthy(&{ let tmp4 = py_bool(py_eq(v_distance.get(), py_int(1))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(py_index(v_normalized.get(), py_int(0)), py_index(v_target.get(), py_int(0)))) } }) {
		v_score.set(py_builtin("max", &[v_score.get(), py_float(0.92)], &py_kw_dict(vec![])));
	} else {
		if py_truthy(&{ let tmp5 = py_bool(py_eq(v_distance.get(), py_int(2))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_compare(py_len(v_normalized.get()), py_int(6)) >= 0) } }) {
			v_score.set(py_builtin("max", &[v_score.get(), py_float(0.85)], &py_kw_dict(vec![])));
		} else {
			if py_truthy(&{ let tmp6 = py_bool(py_eq(v_distance.get(), py_int(3))); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_compare(py_len(v_normalized.get()), py_int(12)) >= 0) } }) {
				v_score.set(py_builtin("max", &[v_score.get(), py_float(0.8)], &py_kw_dict(vec![])));
			}
		}
	}
	if py_truthy(&{ let tmp7 = py_bool(py_compare(py_len(v_target.get()), py_int(2)) >= 0); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_starts_with(v_normalized.get(), py_bin_op("+", v_target.get(), py_str("_"))); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_compare(py_bin_op("-", py_bin_op("-", py_len(v_normalized.get()), py_len(v_target.get())), py_int(1)), py_int(3)) <= 0) } } } }) {
		v_score.set(py_builtin("max", &[v_score.get(), py_float(0.9)], &py_kw_dict(vec![])));
	}
	if py_truthy(&py_bool(!py_eq(py_count(v_normalized.get(), py_str("_")), py_count(v_target.get(), py_str("_"))))) {
		v_score.set(py_aug_op("-=", v_score.get(), py_float(0.15)));
	}
	return v_score.get();
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors_suggestion_suffix(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_name = PyCell::new(py_pos(pos, kw, 0, "name", py_missing()));
	let v_candidates = PyCell::new(py_pos(pos, kw, 1, "candidates", py_missing()));
	let v_best = PyCell::new(py_nil());
	let v_candidate = PyCell::new(py_nil());
	let v_cutoff = PyCell::new(py_nil());
	let v_margin = PyCell::new(py_nil());
	let v_matches = PyCell::new(py_nil());
	let v_score = PyCell::new(py_nil());
	let v_scored = PyCell::new(py_nil());
	v_cutoff.set({ if py_truthy(&py_bool(py_compare(py_len(v_name.get()), py_int(5)) < 0)) { py_float(0.75) } else { py_float(0.72) } });
	v_scored.set(py_list_of(vec![]));
	for tmp1 in py_iter(&py_builtin("sorted", &[py_builtin("set", &[v_candidates.get()], &py_kw_dict(vec![]))], &py_kw_dict(vec![]))) {
		v_candidate.set(tmp1);
		if py_truthy(&py_bool(py_eq(v_candidate.get(), v_name.get()))) {
			continue;
		}
		v_score.set(fn_errors__score(py_nil(), &[v_name.get(), v_candidate.get()], &py_kw_dict(vec![])));
		if py_truthy(&py_bool(py_compare(v_score.get(), v_cutoff.get()) >= 0)) {
			let _ = py_append(v_scored.get(), py_tuple_of(vec![v_score.get(), v_candidate.get()]));
		}
	}
	if py_truthy(&py_unary_op("not", v_scored.get())) {
		return py_str("");
	}
	let _ = py_call(py_get_attr(v_scored.get(), "sort"), &[], &py_kw_dict(vec![py_str("key"), {
py_func_closure("<lambda>", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let v_item = PyCell::new(py_pos(pos, kw, 0, "item", py_missing()));
py_tuple_of(vec![py_unary_op("-", py_index(v_item.get(), py_int(0))), py_index(v_item.get(), py_int(1))])
}))
}]));
	v_best.set(py_index(py_index(v_scored.get(), py_int(0)), py_int(0)));
	v_margin.set({ if py_truthy(&py_bool(py_compare(v_best.get(), py_float(0.98)) >= 0)) { py_float(0.02) } else { py_float(0.07) } });
	v_matches.set(py_slice({
let mut tmp1_out: Vec<PyValue> = Vec::new();
let v_candidate = PyCell::new(py_nil());
let v_score = PyCell::new(py_nil());
for tmp2 in py_iter(&v_scored.get()) {
	let tmp3 = py_unpack(tmp2, 2);
	v_score.set(tmp3[0].clone());
	v_candidate.set(tmp3[1].clone());
	if !py_truthy(&py_bool(py_compare(v_score.get(), py_bin_op("-", v_best.get(), v_margin.get())) >= 0)) { continue; }
	tmp1_out.push(v_candidate.get());
}
py_list_of(tmp1_out)
}, py_nil(), py_int(3), py_nil()));
	return py_string(["もしかして ".to_string(), py_str_of(py_join(py_str(" / "), v_matches.get())), " ですか。".to_string()].concat());
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors_SabaError___init__(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	let v_message = PyCell::new(py_pos(pos, kw, 0, "message", py_missing()));
	let v_line = PyCell::new(py_pos(pos, kw, 1, "line", py_nil()));
	let v_filename = PyCell::new(py_pos(pos, kw, 2, "filename", py_nil()));
	let _ = py_call(py_get_attr(py_builtin("super", &[], &py_kw_dict(vec![])), "__init__"), &[v_message.get()], &py_kw_dict(vec![]));
	let _ = py_set_attr(v_self.get(), "message", v_message.get());
	let _ = py_set_attr(v_self.get(), "line", v_line.get());
	let _ = py_set_attr(v_self.get(), "filename", v_filename.get());
	py_nil()
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors_SabaError_format(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	if py_truthy(&{ let tmp1 = py_get_attr(v_self.get(), "filename"); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_is(py_get_attr(v_self.get(), "line"), py_nil())) } }) {
		return py_string([py_str_of(py_get_attr(v_self.get(), "filename")), ":".to_string(), py_str_of(py_get_attr(v_self.get(), "line")), ": ".to_string(), py_str_of(py_get_attr(v_self.get(), "message"))].concat());
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_self.get(), "line"), py_nil()))) {
		return py_string([py_str_of(py_get_attr(v_self.get(), "line")), "行目: ".to_string(), py_str_of(py_get_attr(v_self.get(), "message"))].concat());
	}
	if py_truthy(&py_get_attr(v_self.get(), "filename")) {
		return py_string([py_str_of(py_get_attr(v_self.get(), "filename")), ": ".to_string(), py_str_of(py_get_attr(v_self.get(), "message"))].concat());
	}
	return py_get_attr(v_self.get(), "message");
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors_SabaError___str__(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let v_self = PyCell::new(self_.clone());
	return py_call(py_get_attr(v_self.get(), "format"), &[], &py_kw_dict(vec![]));
}

#[allow(unused_variables, unused_mut, dead_code, non_snake_case, unused_braces)]
pub fn py_init_errors() {
	let _ = py_register_class("SabaError", py_class("SabaError", vec![("__init__", py_func("__init__", fn_errors_SabaError___init__)), ("format", py_func("format", fn_errors_SabaError_format)), ("__str__", py_func("__str__", fn_errors_SabaError___str__))]));
}
