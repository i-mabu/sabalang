// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/lexer.py と同じ手順。手で直さず
// 💡 runtimes/go/gen/compiler_gen.py で再生成すること
package main

var g_lexer__ONE_CHAR interface{}
var g_lexer__TWO_CHAR interface{}

func fn_lexer_tokenize(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_source := pyPos(pos, kw, 0, "source", pyMissing)
	_ = v_source
	v_filename := pyPos(pos, kw, 1, "filename", nil)
	_ = v_filename
	var v_buf interface{}
	_ = v_buf
	var v_c interface{}
	_ = v_c
	var v_ch interface{}
	_ = v_ch
	var v_closed interface{}
	_ = v_closed
	var v_error interface{}
	_ = v_error
	var v_escapes interface{}
	_ = v_escapes
	var v_i interface{}
	_ = v_i
	var v_line interface{}
	_ = v_line
	var v_n interface{}
	_ = v_n
	var v_nxt interface{}
	_ = v_nxt
	var v_seen_dot interface{}
	_ = v_seen_dot
	var v_start interface{}
	_ = v_start
	var v_start_line interface{}
	_ = v_start_line
	var v_text interface{}
	_ = v_text
	var v_tokens interface{}
	_ = v_tokens
	var v_two interface{}
	_ = v_two
	var v_value interface{}
	_ = v_value
	v_tokens = pyListOf()
	v_i = int64(0)
	v_line = int64(1)
	v_n = pyLen(v_source)
	v_error = &pyFunc{name: "error", fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
		v_message := pyPos(pos, kw, 0, "message", pyMissing)
		_ = v_message
		v_at_line := pyPos(pos, kw, 1, "at_line", nil)
		_ = v_at_line
		return pyCall(pyClasses["SabaError"], []interface{}{v_message, func() interface{} {
			if pyTruthy((pyIs(v_at_line, nil))) {
				return v_line
			}
			return v_at_line
		}(), v_filename}, pyKwDict())
	}}
	for pyTruthy((pyCompare(v_i, v_n) < 0)) {
		v_ch = pyIndex(v_source, v_i)
		if pyTruthy((pyEq(v_ch, "\n"))) {
			_ = pyAppend(v_tokens, pyCall(pyClasses["Token"], []interface{}{"NEWLINE", "\n", v_line}, pyKwDict()))
			v_line = pyAugOp("+=", v_line, int64(1))
			v_i = pyAugOp("+=", v_i, int64(1))
			continue
		}
		if pyTruthy((pyIn(v_ch, " \t\r"))) {
			v_i = pyAugOp("+=", v_i, int64(1))
			continue
		}
		if pyTruthy((pyEq(v_ch, "#"))) {
			for pyTruthy(func() interface{} {
				tmp1 := (pyCompare(v_i, v_n) < 0)
				if !pyTruthy(tmp1) {
					return tmp1
				}
				tmp2 := (!pyEq(pyIndex(v_source, v_i), "\n"))
				return tmp2
			}()) {
				v_i = pyAugOp("+=", v_i, int64(1))
			}
			continue
		}
		if pyTruthy((pyEq(v_ch, "\""))) {
			v_start_line = v_line
			v_i = pyAugOp("+=", v_i, int64(1))
			v_buf = pyListOf()
			v_closed = false
			for pyTruthy((pyCompare(v_i, v_n) < 0)) {
				v_c = pyIndex(v_source, v_i)
				if pyTruthy((pyEq(v_c, "\n"))) {
					return pyRaiseValue(pyCall(v_error, []interface{}{"文字列が閉じていません。", v_start_line}, pyKwDict()))
				}
				if pyTruthy((pyEq(v_c, "\""))) {
					v_closed = true
					v_i = pyAugOp("+=", v_i, int64(1))
					break
				}
				if pyTruthy(func() interface{} {
					tmp3 := (pyEq(v_c, "\\"))
					if !pyTruthy(tmp3) {
						return tmp3
					}
					tmp4 := (pyCompare(pyBinOp("+", v_i, int64(1)), v_n) < 0)
					return tmp4
				}()) {
					v_nxt = pyIndex(v_source, pyBinOp("+", v_i, int64(1)))
					v_escapes = pyDictOf("n", "\n", "t", "\t", "\"", "\"", "\\", "\\", "{", "\u0000{", "}", "\u0000}")
					if pyTruthy((!pyIn(v_nxt, v_escapes))) {
						return pyRaiseValue(pyCall(v_error, []interface{}{("使えないエスケープ \\" + pyStr(v_nxt) + " です。"), v_start_line}, pyKwDict()))
					}
					_ = pyAppend(v_buf, pyIndex(v_escapes, v_nxt))
					v_i = pyAugOp("+=", v_i, int64(2))
					continue
				}
				_ = pyAppend(v_buf, v_c)
				v_i = pyAugOp("+=", v_i, int64(1))
			}
			if pyTruthy(pyUnaryOp("not", v_closed)) {
				return pyRaiseValue(pyCall(v_error, []interface{}{"文字列が閉じていません。", v_start_line}, pyKwDict()))
			}
			_ = pyAppend(v_tokens, pyCall(pyClasses["Token"], []interface{}{"STRING", pyJoin("", v_buf), v_start_line}, pyKwDict()))
			continue
		}
		if pyTruthy(pyStrPred(v_ch, 0)) {
			v_start = v_i
			v_seen_dot = false
			for pyTruthy(func() interface{} {
				tmp5 := (pyCompare(v_i, v_n) < 0)
				if !pyTruthy(tmp5) {
					return tmp5
				}
				tmp6 := func() interface{} {
					tmp7 := pyStrPred(pyIndex(v_source, v_i), 0)
					if pyTruthy(tmp7) {
						return tmp7
					}
					tmp8 := (pyEq(pyIndex(v_source, v_i), "."))
					return tmp8
				}()
				return tmp6
			}()) {
				if pyTruthy((pyEq(pyIndex(v_source, v_i), "."))) {
					if pyTruthy(v_seen_dot) {
						break
					}
					if pyTruthy(func() interface{} {
						tmp9 := (pyCompare(pyBinOp("+", v_i, int64(1)), v_n) >= 0)
						if pyTruthy(tmp9) {
							return tmp9
						}
						tmp10 := pyUnaryOp("not", pyStrPred(pyIndex(v_source, pyBinOp("+", v_i, int64(1))), 0))
						return tmp10
					}()) {
						break
					}
					v_seen_dot = true
				}
				v_i = pyAugOp("+=", v_i, int64(1))
			}
			v_text = pySlice(v_source, v_start, v_i, nil)
			v_value = func() interface{} {
				if pyTruthy(v_seen_dot) {
					return pyBuiltin("float", []interface{}{v_text}, pyKwDict())
				}
				return pyBuiltin("int", []interface{}{v_text}, pyKwDict())
			}()
			_ = pyAppend(v_tokens, pyCall(pyClasses["Token"], []interface{}{"NUMBER", v_value, v_line}, pyKwDict()))
			continue
		}
		if pyTruthy(func() interface{} {
			tmp11 := pyStrPred(v_ch, 1)
			if pyTruthy(tmp11) {
				return tmp11
			}
			tmp12 := (pyEq(v_ch, "_"))
			return tmp12
		}()) {
			v_start = v_i
			for pyTruthy(func() interface{} {
				tmp13 := (pyCompare(v_i, v_n) < 0)
				if !pyTruthy(tmp13) {
					return tmp13
				}
				tmp14 := func() interface{} {
					tmp15 := pyStrPred(pyIndex(v_source, v_i), 2)
					if pyTruthy(tmp15) {
						return tmp15
					}
					tmp16 := (pyEq(pyIndex(v_source, v_i), "_"))
					return tmp16
				}()
				return tmp14
			}()) {
				v_i = pyAugOp("+=", v_i, int64(1))
			}
			_ = pyAppend(v_tokens, pyCall(pyClasses["Token"], []interface{}{"IDENT", pySlice(v_source, v_start, v_i, nil), v_line}, pyKwDict()))
			continue
		}
		v_two = pySlice(v_source, v_i, pyBinOp("+", v_i, int64(2)), nil)
		if pyTruthy((pyIn(v_two, g_lexer__TWO_CHAR))) {
			_ = pyAppend(v_tokens, pyCall(pyClasses["Token"], []interface{}{"SYMBOL", v_two, v_line}, pyKwDict()))
			v_i = pyAugOp("+=", v_i, int64(2))
			continue
		}
		if pyTruthy((pyIn(v_ch, g_lexer__ONE_CHAR))) {
			_ = pyAppend(v_tokens, pyCall(pyClasses["Token"], []interface{}{"SYMBOL", v_ch, v_line}, pyKwDict()))
			v_i = pyAugOp("+=", v_i, int64(1))
			continue
		}
		return pyRaiseValue(pyCall(v_error, []interface{}{("使えない文字 " + pyRepr(v_ch) + " です。")}, pyKwDict()))
	}
	_ = pyAppend(v_tokens, pyCall(pyClasses["Token"], []interface{}{"EOF", nil, v_line}, pyKwDict()))
	return v_tokens
}

func init() {
	pyClasses["Token"] = &pyClass{name: "Token", methods: map[string]*pyFunc{}}
	g_lexer__TWO_CHAR = pySetOf("==", "!=", "<=", ">=", "+=", "-=")
	g_lexer__ONE_CHAR = pyBuiltin("set", []interface{}{pyReplace("{}()[]:, .=<>+-*/%;", " ", "", nil)}, pyKwDict())
}
