// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/errors.py と同じ手順。手で直さず
// 💡 runtimes/rust/standalone/gen/compiler_gen.py で再生成すること
// 💡 Pythonのローカルは冒頭で全てnil宣言するため、
// 💡 未使用代入等の警告は生成関数ごとに許可している

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors__normalize(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_name: PyValue = py_pos(pos, kw, 0, "name", py_missing());
	return py_replace(py_replace(py_lower(py_strip(v_name.clone(), py_nil(), 0)), py_str_lit("-"), py_str_lit("_"), py_nil()), py_str_lit(" "), py_str_lit("_"), py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors__singular(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_name: PyValue = py_pos(pos, kw, 0, "name", py_missing());
	let mut v_part: PyValue = py_nil();
	let mut v_parts: PyValue = py_nil();
	v_parts = py_list_of(vec![]);
	for tmp1 in py_iter_of(&py_split(v_name.clone(), py_str_lit("_"), py_nil(), "split")) {
		v_part = tmp1;
		if py_truthy(&{ let tmp2 = py_bool(py_compare(py_len(v_part.clone()), py_int(3)) > 0); if !py_truthy(&tmp2) { tmp2 } else { py_ends_with(v_part.clone(), py_str_lit("ies")) } }) {
			v_part = py_bin_op(0, py_slice(v_part.clone(), py_nil(), py_unary_op(1, py_int(3)), py_nil()), py_str_lit("y"));
		} else {
			if py_truthy(&{ let tmp3 = py_bool(py_compare(py_len(v_part.clone()), py_int(3)) > 0); if !py_truthy(&tmp3) { tmp3 } else { py_ends_with(v_part.clone(), py_tuple_of(vec![py_str_lit("ses"), py_str_lit("xes"), py_str_lit("zes"), py_str_lit("ches"), py_str_lit("shes")])) } }) {
				v_part = py_slice(v_part.clone(), py_nil(), py_unary_op(1, py_int(2)), py_nil());
			} else {
				if py_truthy(&{ let tmp4 = py_bool(py_compare(py_len(v_part.clone()), py_int(1)) > 0); if !py_truthy(&tmp4) { tmp4 } else { { let tmp5 = py_ends_with(v_part.clone(), py_str_lit("s")); if !py_truthy(&tmp5) { tmp5 } else { py_unary_op(0, py_ends_with(v_part.clone(), py_str_lit("ss"))) } } } }) {
					v_part = py_slice(v_part.clone(), py_nil(), py_unary_op(1, py_int(1)), py_nil());
				}
			}
		}
		let _ = py_append(v_parts.clone(), v_part.clone());
	}
	return py_join(py_str_lit("_"), v_parts.clone());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors__edit_distance(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_left: PyValue = py_pos(pos, kw, 0, "left", py_missing());
	let mut v_right: PyValue = py_pos(pos, kw, 1, "right", py_missing());
	let mut v_cols: PyValue = py_nil();
	let mut v_cost: PyValue = py_nil();
	let mut v_dist: PyValue = py_nil();
	let mut v_i: PyValue = py_nil();
	let mut v_j: PyValue = py_nil();
	let mut v_rows: PyValue = py_nil();
	v_rows = py_bin_op(0, py_len(v_left.clone()), py_int(1));
	v_cols = py_bin_op(0, py_len(v_right.clone()), py_int(1));
	v_dist = {
let tmp2 = py_builtin("range", &[v_rows.clone()], &py_nil());
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v__ = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	v__.set(tmp3);
	tmp1_out.push(py_bin_op(2, py_list_of(vec![py_int(0)]), v_cols.clone()));
}
py_list_of(tmp1_out)
};
	for tmp1 in py_iter_of(&py_builtin("range", &[v_rows.clone()], &py_nil())) {
		v_i = tmp1;
		let _ = py_set_index(py_index(v_dist.clone(), v_i.clone()), py_int(0), v_i.clone());
	}
	for tmp2 in py_iter_of(&py_builtin("range", &[v_cols.clone()], &py_nil())) {
		v_j = tmp2;
		let _ = py_set_index(py_index(v_dist.clone(), py_int(0)), v_j.clone(), v_j.clone());
	}
	for tmp3 in py_iter_of(&py_builtin("range", &[py_int(1), v_rows.clone()], &py_nil())) {
		v_i = tmp3;
		for tmp4 in py_iter_of(&py_builtin("range", &[py_int(1), v_cols.clone()], &py_nil())) {
			v_j = tmp4;
			v_cost = { if py_truthy(&py_bool(py_eq(py_index(v_left.clone(), py_bin_op(1, v_i.clone(), py_int(1))), py_index(v_right.clone(), py_bin_op(1, v_j.clone(), py_int(1)))))) { py_int(0) } else { py_int(1) } };
			let _ = py_set_index(py_index(v_dist.clone(), v_i.clone()), v_j.clone(), py_builtin("min", &[py_bin_op(0, py_index(py_index(v_dist.clone(), py_bin_op(1, v_i.clone(), py_int(1))), v_j.clone()), py_int(1)), py_bin_op(0, py_index(py_index(v_dist.clone(), v_i.clone()), py_bin_op(1, v_j.clone(), py_int(1))), py_int(1)), py_bin_op(0, py_index(py_index(v_dist.clone(), py_bin_op(1, v_i.clone(), py_int(1))), py_bin_op(1, v_j.clone(), py_int(1))), v_cost.clone())], &py_nil()));
			if py_truthy(&{ let tmp5 = py_bool(py_compare(v_i.clone(), py_int(1)) > 0); if !py_truthy(&tmp5) { tmp5 } else { { let tmp6 = py_bool(py_compare(v_j.clone(), py_int(1)) > 0); if !py_truthy(&tmp6) { tmp6 } else { { let tmp7 = py_bool(py_eq(py_index(v_left.clone(), py_bin_op(1, v_i.clone(), py_int(1))), py_index(v_right.clone(), py_bin_op(1, v_j.clone(), py_int(2))))); if !py_truthy(&tmp7) { tmp7 } else { py_bool(py_eq(py_index(v_left.clone(), py_bin_op(1, v_i.clone(), py_int(2))), py_index(v_right.clone(), py_bin_op(1, v_j.clone(), py_int(1))))) } } } } } }) {
				let _ = py_set_index(py_index(v_dist.clone(), v_i.clone()), v_j.clone(), py_builtin("min", &[py_index(py_index(v_dist.clone(), v_i.clone()), v_j.clone()), py_bin_op(0, py_index(py_index(v_dist.clone(), py_bin_op(1, v_i.clone(), py_int(2))), py_bin_op(1, v_j.clone(), py_int(2))), py_int(1))], &py_nil()));
			}
		}
	}
	return py_index(py_index(v_dist.clone(), py_unary_op(1, py_int(1))), py_unary_op(1, py_int(1)));
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors__score(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_name: PyValue = py_pos(pos, kw, 0, "name", py_missing());
	let mut v_candidate: PyValue = py_pos(pos, kw, 1, "candidate", py_missing());
	let mut v_coverage: PyValue = py_nil();
	let mut v_distance: PyValue = py_nil();
	let mut v_longer: PyValue = py_nil();
	let mut v_normalized: PyValue = py_nil();
	let mut v_score: PyValue = py_nil();
	let mut v_shorter: PyValue = py_nil();
	let mut v_target: PyValue = py_nil();
	v_normalized = fn_errors__normalize(py_nil(), &[v_name.clone()], &py_nil());
	v_target = fn_errors__normalize(py_nil(), &[v_candidate.clone()], &py_nil());
	if py_truthy(&{ let tmp1 = py_unary_op(0, v_normalized.clone()); if py_truthy(&tmp1) { tmp1 } else { py_unary_op(0, v_target.clone()) } }) {
		return py_float(0.0);
	}
	if py_truthy(&py_bool(py_eq(v_normalized.clone(), v_target.clone()))) {
		return py_float(1.0);
	}
	if py_truthy(&py_bool(py_eq(fn_errors__singular(py_nil(), &[v_normalized.clone()], &py_nil()), fn_errors__singular(py_nil(), &[v_target.clone()], &py_nil())))) {
		return py_float(0.98);
	}
	v_score = py_call(py_get_attr(py_call(py_module_attr_lit("difflib", "SequenceMatcher"), &[py_nil(), v_normalized.clone(), v_target.clone()], &py_nil()), "ratio"), &[], &py_nil());
	let tmp2 = py_unpack(py_call(py_builtin_value("sorted"), &[py_tuple_of(vec![v_normalized.clone(), v_target.clone()])], &py_kw_pairs(&[("key", py_builtin_value("len"))])), 2);
	v_shorter = tmp2[0].clone();
	v_longer = tmp2[1].clone();
	if py_truthy(&{ let tmp3 = py_bool(py_compare(py_len(v_shorter.clone()), py_int(3)) >= 0); if !py_truthy(&tmp3) { tmp3 } else { py_starts_with(v_longer.clone(), v_shorter.clone()) } }) {
		v_coverage = py_bin_op(3, py_len(v_shorter.clone()), py_len(v_longer.clone()));
		if py_truthy(&py_bool(py_compare(v_coverage.clone(), py_float(0.55)) >= 0)) {
			v_score = py_builtin("max", &[v_score.clone(), py_bin_op(0, py_float(0.75), py_bin_op(2, py_float(0.2), v_coverage.clone()))], &py_nil());
		}
	}
	v_distance = fn_errors__edit_distance(py_nil(), &[v_normalized.clone(), v_target.clone()], &py_nil());
	if py_truthy(&{ let tmp4 = py_bool(py_eq(v_distance.clone(), py_int(1))); if !py_truthy(&tmp4) { tmp4 } else { py_bool(py_eq(py_index(v_normalized.clone(), py_int(0)), py_index(v_target.clone(), py_int(0)))) } }) {
		v_score = py_builtin("max", &[v_score.clone(), py_float(0.92)], &py_nil());
	} else {
		if py_truthy(&{ let tmp5 = py_bool(py_eq(v_distance.clone(), py_int(2))); if !py_truthy(&tmp5) { tmp5 } else { py_bool(py_compare(py_len(v_normalized.clone()), py_int(6)) >= 0) } }) {
			v_score = py_builtin("max", &[v_score.clone(), py_float(0.85)], &py_nil());
		} else {
			if py_truthy(&{ let tmp6 = py_bool(py_eq(v_distance.clone(), py_int(3))); if !py_truthy(&tmp6) { tmp6 } else { py_bool(py_compare(py_len(v_normalized.clone()), py_int(12)) >= 0) } }) {
				v_score = py_builtin("max", &[v_score.clone(), py_float(0.8)], &py_nil());
			}
		}
	}
	if py_truthy(&{ let tmp7 = py_bool(py_compare(py_len(v_target.clone()), py_int(2)) >= 0); if !py_truthy(&tmp7) { tmp7 } else { { let tmp8 = py_starts_with(v_normalized.clone(), py_bin_op(0, v_target.clone(), py_str_lit("_"))); if !py_truthy(&tmp8) { tmp8 } else { py_bool(py_compare(py_bin_op(1, py_bin_op(1, py_len(v_normalized.clone()), py_len(v_target.clone())), py_int(1)), py_int(3)) <= 0) } } } }) {
		v_score = py_builtin("max", &[v_score.clone(), py_float(0.9)], &py_nil());
	}
	if py_truthy(&py_bool(!py_eq(py_count(v_normalized.clone(), py_str_lit("_")), py_count(v_target.clone(), py_str_lit("_"))))) {
		v_score = py_aug_op(1, v_score.clone(), py_float(0.15));
	}
	return v_score.clone();
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors_suggestion_suffix(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_name: PyValue = py_pos(pos, kw, 0, "name", py_missing());
	let mut v_candidates: PyValue = py_pos(pos, kw, 1, "candidates", py_missing());
	let mut v_best: PyValue = py_nil();
	let mut v_candidate: PyValue = py_nil();
	let mut v_cutoff: PyValue = py_nil();
	let mut v_margin: PyValue = py_nil();
	let mut v_matches: PyValue = py_nil();
	let mut v_score: PyValue = py_nil();
	let mut v_scored: PyValue = py_nil();
	v_cutoff = { if py_truthy(&py_bool(py_compare(py_len(v_name.clone()), py_int(5)) < 0)) { py_float(0.75) } else { py_float(0.72) } };
	v_scored = py_list_of(vec![]);
	for tmp1 in py_iter_of(&py_builtin("sorted", &[py_builtin("set", &[v_candidates.clone()], &py_nil())], &py_nil())) {
		v_candidate = tmp1;
		if py_truthy(&py_bool(py_eq(v_candidate.clone(), v_name.clone()))) {
			continue;
		}
		v_score = fn_errors__score(py_nil(), &[v_name.clone(), v_candidate.clone()], &py_nil());
		if py_truthy(&py_bool(py_compare(v_score.clone(), v_cutoff.clone()) >= 0)) {
			let _ = py_append(v_scored.clone(), py_tuple_of(vec![v_score.clone(), v_candidate.clone()]));
		}
	}
	if py_truthy(&py_unary_op(0, v_scored.clone())) {
		return py_str_lit("");
	}
	let _ = py_call(py_get_attr(v_scored.clone(), "sort"), &[], &py_kw_pairs(&[("key", {
py_func_closure("<lambda>", Rc::new(move |self_: PyValue, pos: &[PyValue], kw: &PyValue| -> PyValue {
let mut v_item: PyValue = py_pos(pos, kw, 0, "item", py_missing());
py_tuple_of(vec![py_unary_op(1, py_index(v_item.clone(), py_int(0))), py_index(v_item.clone(), py_int(1))])
}))
})]));
	v_best = py_index(py_index(v_scored.clone(), py_int(0)), py_int(0));
	v_margin = { if py_truthy(&py_bool(py_compare(v_best.clone(), py_float(0.98)) >= 0)) { py_float(0.02) } else { py_float(0.07) } };
	v_matches = py_slice({
let tmp2 = v_scored.clone();
let mut tmp1_out: Vec<PyValue> = Vec::with_capacity(py_len_hint(&tmp2));
let v_candidate = PyCell::new(py_nil());
let v_score = PyCell::new(py_nil());
for tmp3 in py_iter_of(&tmp2) {
	let tmp4 = py_unpack(tmp3, 2);
	v_score.set(tmp4[0].clone());
	v_candidate.set(tmp4[1].clone());
	if !py_truthy(&py_bool(py_compare(v_score.get(), py_bin_op(1, v_best.clone(), v_margin.clone())) >= 0)) { continue; }
	tmp1_out.push(v_candidate.get());
}
py_list_of(tmp1_out)
}, py_nil(), py_int(3), py_nil());
	return {
let mut tmp2 = String::new();
tmp2.push_str("もしかして ");
py_push_str_of(&mut tmp2, &py_join(py_str_lit(" / "), v_matches.clone()));
tmp2.push_str(" ですか。");
py_string(tmp2)
};
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors_SabaError___init__(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	let mut v_message: PyValue = py_pos(pos, kw, 0, "message", py_missing());
	let mut v_line: PyValue = py_pos(pos, kw, 1, "line", py_nil());
	let mut v_filename: PyValue = py_pos(pos, kw, 2, "filename", py_nil());
	let _ = py_call(py_get_attr(py_builtin("super", &[], &py_nil()), "__init__"), &[v_message.clone()], &py_nil());
	let _ = py_set_attr(v_self.clone(), "message", v_message.clone());
	let _ = py_set_attr(v_self.clone(), "line", v_line.clone());
	let _ = py_set_attr(v_self.clone(), "filename", v_filename.clone());
	py_nil()
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors_SabaError_format(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	if py_truthy(&{ let tmp1 = py_get_attr(v_self.clone(), "filename"); if !py_truthy(&tmp1) { tmp1 } else { py_bool(!py_is(py_get_attr(v_self.clone(), "line"), py_nil())) } }) {
		return {
let mut tmp2 = String::new();
py_push_str_of(&mut tmp2, &py_get_attr(v_self.clone(), "filename"));
tmp2.push_str(":");
py_push_str_of(&mut tmp2, &py_get_attr(v_self.clone(), "line"));
tmp2.push_str(": ");
py_push_str_of(&mut tmp2, &py_get_attr(v_self.clone(), "message"));
py_string(tmp2)
};
	}
	if py_truthy(&py_bool(!py_is(py_get_attr(v_self.clone(), "line"), py_nil()))) {
		return {
let mut tmp3 = String::new();
py_push_str_of(&mut tmp3, &py_get_attr(v_self.clone(), "line"));
tmp3.push_str("行目: ");
py_push_str_of(&mut tmp3, &py_get_attr(v_self.clone(), "message"));
py_string(tmp3)
};
	}
	if py_truthy(&py_get_attr(v_self.clone(), "filename")) {
		return {
let mut tmp4 = String::new();
py_push_str_of(&mut tmp4, &py_get_attr(v_self.clone(), "filename"));
tmp4.push_str(": ");
py_push_str_of(&mut tmp4, &py_get_attr(v_self.clone(), "message"));
py_string(tmp4)
};
	}
	return py_get_attr(v_self.clone(), "message");
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn fn_errors_SabaError___str__(self_: PyValue, pos: &[PyValue], kw: &PyValue) -> PyValue {
	let mut v_self: PyValue = self_;
	return fn_errors_SabaError_format(v_self.clone(), &[], &py_nil());
}

#[allow(unused_variables, unused_mut, unused_assignments, dead_code, non_snake_case, unused_braces)]
pub fn py_init_errors() {
	let _ = py_register_class("SabaError", py_class("SabaError", vec![("__init__", py_func("__init__", fn_errors_SabaError___init__)), ("format", py_func("format", fn_errors_SabaError_format)), ("__str__", py_func("__str__", fn_errors_SabaError___str__))]));
}
