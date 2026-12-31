// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/errors.py と同じ手順。手で直さず
// 💡 runtimes/go/gen/compiler_gen.py で再生成すること
package main

func fn_errors__normalize(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_name := pyPos(pos, kw, 0, "name", pyMissing)
	_ = v_name
	return pyReplace(pyReplace(pyLower(pyStrip(v_name, nil, 0)), "-", "_", nil), " ", "_", nil)
}

func fn_errors__singular(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_name := pyPos(pos, kw, 0, "name", pyMissing)
	_ = v_name
	var v_part interface{}
	_ = v_part
	var v_parts interface{}
	_ = v_parts
	v_parts = pyListOf()
	for _, tmp1 := range pyIter(pySplit(v_name, "_", nil, "split")) {
		v_part = tmp1
		if pyTruthy(func() interface{} {
			tmp2 := (pyCompare(pyLen(v_part), int64(3)) > 0)
			if !pyTruthy(tmp2) {
				return tmp2
			}
			tmp3 := pyEndsWith(v_part, "ies")
			return tmp3
		}()) {
			v_part = pyBinOp("+", pySlice(v_part, nil, pyUnaryOp("-", int64(3)), nil), "y")
		} else {
			if pyTruthy(func() interface{} {
				tmp4 := (pyCompare(pyLen(v_part), int64(3)) > 0)
				if !pyTruthy(tmp4) {
					return tmp4
				}
				tmp5 := pyEndsWith(v_part, pyTupleOf("ses", "xes", "zes", "ches", "shes"))
				return tmp5
			}()) {
				v_part = pySlice(v_part, nil, pyUnaryOp("-", int64(2)), nil)
			} else {
				if pyTruthy(func() interface{} {
					tmp6 := (pyCompare(pyLen(v_part), int64(1)) > 0)
					if !pyTruthy(tmp6) {
						return tmp6
					}
					tmp7 := pyEndsWith(v_part, "s")
					if !pyTruthy(tmp7) {
						return tmp7
					}
					tmp8 := pyUnaryOp("not", pyEndsWith(v_part, "ss"))
					return tmp8
				}()) {
					v_part = pySlice(v_part, nil, pyUnaryOp("-", int64(1)), nil)
				}
			}
		}
		_ = pyAppend(v_parts, v_part)
	}
	return pyJoin("_", v_parts)
}

func fn_errors__edit_distance(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_left := pyPos(pos, kw, 0, "left", pyMissing)
	_ = v_left
	v_right := pyPos(pos, kw, 1, "right", pyMissing)
	_ = v_right
	var v_cols interface{}
	_ = v_cols
	var v_cost interface{}
	_ = v_cost
	var v_dist interface{}
	_ = v_dist
	var v_i interface{}
	_ = v_i
	var v_j interface{}
	_ = v_j
	var v_rows interface{}
	_ = v_rows
	v_rows = pyBinOp("+", pyLen(v_left), int64(1))
	v_cols = pyBinOp("+", pyLen(v_right), int64(1))
	v_dist = func() interface{} {
		out := &pyList{}
		var v__ interface{}
		_ = v__
		for _, tmp1 := range pyIter(pyBuiltin("range", []interface{}{v_rows}, pyKwDict())) {
			v__ = tmp1
			out.items = append(out.items, pyBinOp("*", pyListOf(int64(0)), v_cols))
		}
		return out
	}()
	for _, tmp1 := range pyIter(pyBuiltin("range", []interface{}{v_rows}, pyKwDict())) {
		v_i = tmp1
		tmp2 := v_i
		pySetIndex(pyIndex(v_dist, v_i), int64(0), tmp2)
	}
	for _, tmp3 := range pyIter(pyBuiltin("range", []interface{}{v_cols}, pyKwDict())) {
		v_j = tmp3
		tmp4 := v_j
		pySetIndex(pyIndex(v_dist, int64(0)), v_j, tmp4)
	}
	for _, tmp5 := range pyIter(pyBuiltin("range", []interface{}{int64(1), v_rows}, pyKwDict())) {
		v_i = tmp5
		for _, tmp6 := range pyIter(pyBuiltin("range", []interface{}{int64(1), v_cols}, pyKwDict())) {
			v_j = tmp6
			v_cost = func() interface{} {
				if pyTruthy((pyEq(pyIndex(v_left, pyBinOp("-", v_i, int64(1))), pyIndex(v_right, pyBinOp("-", v_j, int64(1)))))) {
					return int64(0)
				}
				return int64(1)
			}()
			tmp7 := pyBuiltin("min", []interface{}{pyBinOp("+", pyIndex(pyIndex(v_dist, pyBinOp("-", v_i, int64(1))), v_j), int64(1)), pyBinOp("+", pyIndex(pyIndex(v_dist, v_i), pyBinOp("-", v_j, int64(1))), int64(1)), pyBinOp("+", pyIndex(pyIndex(v_dist, pyBinOp("-", v_i, int64(1))), pyBinOp("-", v_j, int64(1))), v_cost)}, pyKwDict())
			pySetIndex(pyIndex(v_dist, v_i), v_j, tmp7)
			if pyTruthy(func() interface{} {
				tmp8 := (pyCompare(v_i, int64(1)) > 0)
				if !pyTruthy(tmp8) {
					return tmp8
				}
				tmp9 := (pyCompare(v_j, int64(1)) > 0)
				if !pyTruthy(tmp9) {
					return tmp9
				}
				tmp10 := (pyEq(pyIndex(v_left, pyBinOp("-", v_i, int64(1))), pyIndex(v_right, pyBinOp("-", v_j, int64(2)))))
				if !pyTruthy(tmp10) {
					return tmp10
				}
				tmp11 := (pyEq(pyIndex(v_left, pyBinOp("-", v_i, int64(2))), pyIndex(v_right, pyBinOp("-", v_j, int64(1)))))
				return tmp11
			}()) {
				tmp12 := pyBuiltin("min", []interface{}{pyIndex(pyIndex(v_dist, v_i), v_j), pyBinOp("+", pyIndex(pyIndex(v_dist, pyBinOp("-", v_i, int64(2))), pyBinOp("-", v_j, int64(2))), int64(1))}, pyKwDict())
				pySetIndex(pyIndex(v_dist, v_i), v_j, tmp12)
			}
		}
	}
	return pyIndex(pyIndex(v_dist, pyUnaryOp("-", int64(1))), pyUnaryOp("-", int64(1)))
}

func fn_errors__score(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_name := pyPos(pos, kw, 0, "name", pyMissing)
	_ = v_name
	v_candidate := pyPos(pos, kw, 1, "candidate", pyMissing)
	_ = v_candidate
	var v_coverage interface{}
	_ = v_coverage
	var v_distance interface{}
	_ = v_distance
	var v_longer interface{}
	_ = v_longer
	var v_normalized interface{}
	_ = v_normalized
	var v_score interface{}
	_ = v_score
	var v_shorter interface{}
	_ = v_shorter
	var v_target interface{}
	_ = v_target
	v_normalized = fn_errors__normalize(nil, []interface{}{v_name}, pyKwDict())
	v_target = fn_errors__normalize(nil, []interface{}{v_candidate}, pyKwDict())
	if pyTruthy(func() interface{} {
		tmp1 := pyUnaryOp("not", v_normalized)
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyUnaryOp("not", v_target)
		return tmp2
	}()) {
		return 0.0
	}
	if pyTruthy((pyEq(v_normalized, v_target))) {
		return 1.0
	}
	if pyTruthy((pyEq(fn_errors__singular(nil, []interface{}{v_normalized}, pyKwDict()), fn_errors__singular(nil, []interface{}{v_target}, pyKwDict())))) {
		return 0.98
	}
	v_score = pyCall(pyGetAttr(pyCall(pyModuleAttr("difflib", "SequenceMatcher"), []interface{}{nil, v_normalized, v_target}, pyKwDict()), "ratio"), []interface{}{}, pyKwDict())
	tmp3 := pyCall(pyBuiltinValue("sorted"), []interface{}{pyTupleOf(v_normalized, v_target)}, pyKwDict("key", pyBuiltinValue("len")))
	tmp4 := pyUnpack(tmp3, 2)
	v_shorter = tmp4[0]
	v_longer = tmp4[1]
	if pyTruthy(func() interface{} {
		tmp5 := (pyCompare(pyLen(v_shorter), int64(3)) >= 0)
		if !pyTruthy(tmp5) {
			return tmp5
		}
		tmp6 := pyStartsWith(v_longer, v_shorter)
		return tmp6
	}()) {
		v_coverage = pyBinOp("/", pyLen(v_shorter), pyLen(v_longer))
		if pyTruthy((pyCompare(v_coverage, 0.55) >= 0)) {
			v_score = pyBuiltin("max", []interface{}{v_score, pyBinOp("+", 0.75, pyBinOp("*", 0.2, v_coverage))}, pyKwDict())
		}
	}
	v_distance = fn_errors__edit_distance(nil, []interface{}{v_normalized, v_target}, pyKwDict())
	if pyTruthy(func() interface{} {
		tmp7 := (pyEq(v_distance, int64(1)))
		if !pyTruthy(tmp7) {
			return tmp7
		}
		tmp8 := (pyEq(pyIndex(v_normalized, int64(0)), pyIndex(v_target, int64(0))))
		return tmp8
	}()) {
		v_score = pyBuiltin("max", []interface{}{v_score, 0.92}, pyKwDict())
	} else {
		if pyTruthy(func() interface{} {
			tmp9 := (pyEq(v_distance, int64(2)))
			if !pyTruthy(tmp9) {
				return tmp9
			}
			tmp10 := (pyCompare(pyLen(v_normalized), int64(6)) >= 0)
			return tmp10
		}()) {
			v_score = pyBuiltin("max", []interface{}{v_score, 0.85}, pyKwDict())
		} else {
			if pyTruthy(func() interface{} {
				tmp11 := (pyEq(v_distance, int64(3)))
				if !pyTruthy(tmp11) {
					return tmp11
				}
				tmp12 := (pyCompare(pyLen(v_normalized), int64(12)) >= 0)
				return tmp12
			}()) {
				v_score = pyBuiltin("max", []interface{}{v_score, 0.8}, pyKwDict())
			}
		}
	}
	if pyTruthy(func() interface{} {
		tmp13 := (pyCompare(pyLen(v_target), int64(2)) >= 0)
		if !pyTruthy(tmp13) {
			return tmp13
		}
		tmp14 := pyStartsWith(v_normalized, pyBinOp("+", v_target, "_"))
		if !pyTruthy(tmp14) {
			return tmp14
		}
		tmp15 := (pyCompare(pyBinOp("-", pyBinOp("-", pyLen(v_normalized), pyLen(v_target)), int64(1)), int64(3)) <= 0)
		return tmp15
	}()) {
		v_score = pyBuiltin("max", []interface{}{v_score, 0.9}, pyKwDict())
	}
	if pyTruthy((!pyEq(pyCount(v_normalized, "_"), pyCount(v_target, "_")))) {
		v_score = pyAugOp("-=", v_score, 0.15)
	}
	return v_score
}

func fn_errors_suggestion_suffix(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_name := pyPos(pos, kw, 0, "name", pyMissing)
	_ = v_name
	v_candidates := pyPos(pos, kw, 1, "candidates", pyMissing)
	_ = v_candidates
	var v_best interface{}
	_ = v_best
	var v_candidate interface{}
	_ = v_candidate
	var v_cutoff interface{}
	_ = v_cutoff
	var v_margin interface{}
	_ = v_margin
	var v_matches interface{}
	_ = v_matches
	var v_score interface{}
	_ = v_score
	var v_scored interface{}
	_ = v_scored
	v_cutoff = func() interface{} {
		if pyTruthy((pyCompare(pyLen(v_name), int64(5)) < 0)) {
			return 0.75
		}
		return 0.72
	}()
	v_scored = pyListOf()
	for _, tmp1 := range pyIter(pyBuiltin("sorted", []interface{}{pyBuiltin("set", []interface{}{v_candidates}, pyKwDict())}, pyKwDict())) {
		v_candidate = tmp1
		if pyTruthy((pyEq(v_candidate, v_name))) {
			continue
		}
		v_score = fn_errors__score(nil, []interface{}{v_name, v_candidate}, pyKwDict())
		if pyTruthy((pyCompare(v_score, v_cutoff) >= 0)) {
			_ = pyAppend(v_scored, pyTupleOf(v_score, v_candidate))
		}
	}
	if pyTruthy(pyUnaryOp("not", v_scored)) {
		return ""
	}
	_ = pyCall(pyGetAttr(v_scored, "sort"), []interface{}{}, pyKwDict("key", &pyFunc{name: "<lambda>", fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
		v_item := pyPos(pos, kw, 0, "item", pyMissing)
		_ = v_item
		return pyTupleOf(pyUnaryOp("-", pyIndex(v_item, int64(0))), pyIndex(v_item, int64(1)))
	}}))
	v_best = pyIndex(pyIndex(v_scored, int64(0)), int64(0))
	v_margin = func() interface{} {
		if pyTruthy((pyCompare(v_best, 0.98) >= 0)) {
			return 0.02
		}
		return 0.07
	}()
	v_matches = pySlice(func() interface{} {
		out := &pyList{}
		var v_candidate interface{}
		_ = v_candidate
		var v_score interface{}
		_ = v_score
		for _, tmp1 := range pyIter(v_scored) {
			tmp2 := pyUnpack(tmp1, 2)
			v_score = tmp2[0]
			v_candidate = tmp2[1]
			if !pyTruthy((pyCompare(v_score, pyBinOp("-", v_best, v_margin)) >= 0)) {
				continue
			}
			out.items = append(out.items, v_candidate)
		}
		return out
	}(), nil, int64(3), nil)
	return ("もしかして " + pyStr(pyJoin(" / ", v_matches)) + " ですか。")
}

func fn_errors_SabaError___init__(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_self := self
	_ = v_self
	v_message := pyPos(pos, kw, 0, "message", pyMissing)
	_ = v_message
	v_line := pyPos(pos, kw, 1, "line", nil)
	_ = v_line
	v_filename := pyPos(pos, kw, 2, "filename", nil)
	_ = v_filename
	_ = pyCall(pyGetAttr(pyBuiltin("super", []interface{}{}, pyKwDict()), "__init__"), []interface{}{v_message}, pyKwDict())
	tmp1 := v_message
	pySetAttr(v_self, "message", tmp1)
	tmp2 := v_line
	pySetAttr(v_self, "line", tmp2)
	tmp3 := v_filename
	pySetAttr(v_self, "filename", tmp3)
	return nil
}

func fn_errors_SabaError_format(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_self := self
	_ = v_self
	if pyTruthy(func() interface{} {
		tmp1 := pyGetAttr(v_self, "filename")
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := (!pyIs(pyGetAttr(v_self, "line"), nil))
		return tmp2
	}()) {
		return (pyStr(pyGetAttr(v_self, "filename")) + ":" + pyStr(pyGetAttr(v_self, "line")) + ": " + pyStr(pyGetAttr(v_self, "message")))
	}
	if pyTruthy((!pyIs(pyGetAttr(v_self, "line"), nil))) {
		return (pyStr(pyGetAttr(v_self, "line")) + "行目: " + pyStr(pyGetAttr(v_self, "message")))
	}
	if pyTruthy(pyGetAttr(v_self, "filename")) {
		return (pyStr(pyGetAttr(v_self, "filename")) + ": " + pyStr(pyGetAttr(v_self, "message")))
	}
	return pyGetAttr(v_self, "message")
}

func fn_errors_SabaError___str__(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_self := self
	_ = v_self
	return pyCall(pyGetAttr(v_self, "format"), []interface{}{}, pyKwDict())
}

func init() {
	pyClasses["SabaError"] = &pyClass{name: "SabaError", methods: map[string]*pyFunc{"__init__": {name: "__init__", fn: fn_errors_SabaError___init__}, "format": {name: "format", fn: fn_errors_SabaError_format}, "__str__": {name: "__str__", fn: fn_errors_SabaError___str__}}}
}
