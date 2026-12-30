// 📌 Python版コンパイラの移植（生成コード）
// 💡 src/sabalang/ir.py と同じ手順。手で直さず
// 💡 runtimes/go/gen/compiler_gen.py で再生成すること
package main

var g_ir_IR_FORMAT interface{}
var g_ir_IR_VERSION interface{}
var g_ir_SUPPORTED_IR_VERSIONS interface{}

func fn_ir__unsupported(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_node := pyPos(pos, kw, 0, "node", pyMissing)
	_ = v_node
	var v_label interface{}
	_ = v_label
	var v_line interface{}
	_ = v_line
	var v_names interface{}
	_ = v_names
	v_line = pyGetAttrCall(v_node, "line", int64(1), true)
	v_names = pyDictOf("Reply", "未対応のpayload付きreply", "Send", "未対応のpayload付きsend", "Update", "未対応のpayload付きupdate", "Followup", "未対応のpayload付きfollowup", "ActionStmt", "Discord操作の文", "Call", "メソッド呼び出し")
	v_label = pyDictGet(v_names, pyGetAttr(pyTypeCall(v_node), "__name__"), pyGetAttr(pyTypeCall(v_node), "__name__"))
	return pyCall(pyClasses["SabaError"], []interface{}{("中間表現への変換はまだ対応していません: " + pyStr(v_label) + "（" + pyStr(v_line) + "行目）。Python版ではそのまま実行できます。IRで使える範囲はIR.mdの「現在の対応範囲」を確認してください。"), v_line}, pyKwDict())
}

func fn_ir__option_value(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_value := pyPos(pos, kw, 0, "value", pyMissing)
	_ = v_value
	if pyTruthy(func() interface{} {
		tmp1 := (pyIs(v_value, nil))
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyIsInstance(v_value, pyTupleOf(&pyType{name: "str"}, &pyType{name: "int"}, &pyType{name: "float"}, &pyType{name: "bool"}))
		return tmp2
	}()) {
		return pyDictOf("kind", "literal", "value", v_value, "line", int64(1))
	}
	if pyTruthy(pyIsInstance(v_value, pyTupleOf(&pyType{name: "list"}, &pyType{name: "tuple"}))) {
		return pyDictOf("kind", "list", "line", int64(1), "items", func() interface{} {
			out := &pyList{}
			var v_v interface{}
			_ = v_v
			for _, tmp1 := range pyIter(v_value) {
				v_v = tmp1
				out.items = append(out.items, fn_ir__option_value(nil, []interface{}{v_v}, pyKwDict()))
			}
			return out
		}())
	}
	if pyTruthy(pyIsInstance(v_value, &pyType{name: "dict"})) {
		return pyDictOf("kind", "record", "line", int64(1), "items", func() interface{} {
			out := &pyList{}
			var v_k interface{}
			_ = v_k
			var v_v interface{}
			_ = v_v
			for _, tmp1 := range pyIter(pyItems(v_value)) {
				tmp2 := pyUnpack(tmp1, 2)
				v_k = tmp2[0]
				v_v = tmp2[1]
				out.items = append(out.items, pyListOf(pyStr(v_k), fn_ir__option_value(nil, []interface{}{v_v}, pyKwDict())))
			}
			return out
		}())
	}
	return fn_ir__expr(nil, []interface{}{v_value}, pyKwDict())
}

func fn_ir__options(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_options := pyPos(pos, kw, 0, "options", pyMissing)
	_ = v_options
	return func() interface{} {
		out := newPyDict()
		var v_k interface{}
		_ = v_k
		var v_v interface{}
		_ = v_v
		for _, tmp1 := range pyIter(pyItems(func() interface{} {
			tmp1 := v_options
			if pyTruthy(tmp1) {
				return tmp1
			}
			tmp2 := pyDictOf()
			return tmp2
		}())) {
			tmp2 := pyUnpack(tmp1, 2)
			v_k = tmp2[0]
			v_v = tmp2[1]
			out.set(pyStr(v_k), fn_ir__option_value(nil, []interface{}{v_v}, pyKwDict()))
		}
		return out
	}()
}

func fn_ir__expr(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_expr := pyPos(pos, kw, 0, "expr", pyMissing)
	_ = v_expr
	var v_func interface{}
	_ = v_func
	if pyTruthy(pyIsInstance(v_expr, pyTupleOf(pyModuleAttr("ast_nodes", "Reply"), pyModuleAttr("ast_nodes", "Send"), pyModuleAttr("ast_nodes", "Update"), pyModuleAttr("ast_nodes", "Followup"), pyModuleAttr("ast_nodes", "EditMessage")))) {
		return pyDictOf("kind", "message_effect", "stmt", fn_ir__stmt(nil, []interface{}{v_expr}, pyKwDict()), "line", pyGetAttr(v_expr, "line"))
	}
	if pyTruthy(pyIsInstance(v_expr, pyModuleAttr("ast_nodes", "Literal"))) {
		return pyDictOf("kind", "literal", "value", pyGetAttr(v_expr, "value"), "line", pyGetAttr(v_expr, "line"))
	}
	if pyTruthy(pyIsInstance(v_expr, pyModuleAttr("ast_nodes", "StringTemplate"))) {
		return pyDictOf("kind", "template", "line", pyGetAttr(v_expr, "line"), "parts", func() interface{} {
			out := &pyList{}
			var v_p interface{}
			_ = v_p
			for _, tmp1 := range pyIter(pyGetAttr(v_expr, "parts")) {
				v_p = tmp1
				out.items = append(out.items, func() interface{} {
					if pyTruthy(pyIsInstance(v_p, &pyType{name: "str"})) {
						return v_p
					}
					return fn_ir__expr(nil, []interface{}{v_p}, pyKwDict())
				}())
			}
			return out
		}())
	}
	if pyTruthy(pyIsInstance(v_expr, pyModuleAttr("ast_nodes", "Var"))) {
		return pyDictOf("kind", "var", "name", pyGetAttr(v_expr, "name"), "line", pyGetAttr(v_expr, "line"))
	}
	if pyTruthy(pyIsInstance(v_expr, pyModuleAttr("ast_nodes", "Property"))) {
		return pyDictOf("kind", "property", "name", pyGetAttr(v_expr, "name"), "target", fn_ir__expr(nil, []interface{}{pyGetAttr(v_expr, "target")}, pyKwDict()), "line", pyGetAttr(v_expr, "line"))
	}
	if pyTruthy(pyIsInstance(v_expr, pyModuleAttr("ast_nodes", "Unary"))) {
		return pyDictOf("kind", "unary", "op", pyGetAttr(v_expr, "op"), "operand", fn_ir__expr(nil, []interface{}{pyGetAttr(v_expr, "operand")}, pyKwDict()), "line", pyGetAttr(v_expr, "line"))
	}
	if pyTruthy(pyIsInstance(v_expr, pyModuleAttr("ast_nodes", "Binary"))) {
		return pyDictOf("kind", "binary", "op", pyGetAttr(v_expr, "op"), "left", fn_ir__expr(nil, []interface{}{pyGetAttr(v_expr, "left")}, pyKwDict()), "right", fn_ir__expr(nil, []interface{}{pyGetAttr(v_expr, "right")}, pyKwDict()), "line", pyGetAttr(v_expr, "line"))
	}
	if pyTruthy(pyIsInstance(v_expr, pyModuleAttr("ast_nodes", "ListLiteral"))) {
		return pyDictOf("kind", "list", "line", pyGetAttr(v_expr, "line"), "items", func() interface{} {
			out := &pyList{}
			var v_i interface{}
			_ = v_i
			for _, tmp1 := range pyIter(pyGetAttr(v_expr, "items")) {
				v_i = tmp1
				out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_i}, pyKwDict()))
			}
			return out
		}())
	}
	if pyTruthy(pyIsInstance(v_expr, pyModuleAttr("ast_nodes", "RecordLiteral"))) {
		return pyDictOf("kind", "record", "line", pyGetAttr(v_expr, "line"), "items", func() interface{} {
			out := &pyList{}
			var v_k interface{}
			_ = v_k
			var v_v interface{}
			_ = v_v
			for _, tmp1 := range pyIter(pyGetAttr(v_expr, "items")) {
				tmp2 := pyUnpack(tmp1, 2)
				v_k = tmp2[0]
				v_v = tmp2[1]
				out.items = append(out.items, pyListOf(v_k, fn_ir__expr(nil, []interface{}{v_v}, pyKwDict())))
			}
			return out
		}())
	}
	if pyTruthy(pyIsInstance(v_expr, pyModuleAttr("ast_nodes", "Index"))) {
		return pyDictOf("kind", "index", "target", fn_ir__expr(nil, []interface{}{pyGetAttr(v_expr, "target")}, pyKwDict()), "index", fn_ir__expr(nil, []interface{}{pyGetAttr(v_expr, "index")}, pyKwDict()), "line", pyGetAttr(v_expr, "line"))
	}
	if pyTruthy(pyIsInstance(v_expr, pyModuleAttr("ast_nodes", "Call"))) {
		v_func = pyGetAttr(v_expr, "func")
		if pyTruthy(pyIsInstance(v_func, pyModuleAttr("ast_nodes", "Var"))) {
			return pyDictOf("kind", "call", "name", pyGetAttr(v_func, "name"), "args", func() interface{} {
				out := &pyList{}
				var v_a interface{}
				_ = v_a
				for _, tmp1 := range pyIter(pyGetAttr(v_expr, "args")) {
					v_a = tmp1
					out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_a}, pyKwDict()))
				}
				return out
			}(), "line", pyGetAttr(v_expr, "line"))
		}
		if pyTruthy(pyIsInstance(v_func, pyModuleAttr("ast_nodes", "Property"))) {
			return pyDictOf("kind", "method", "target", fn_ir__expr(nil, []interface{}{pyGetAttr(v_func, "target")}, pyKwDict()), "name", pyGetAttr(v_func, "name"), "args", func() interface{} {
				out := &pyList{}
				var v_a interface{}
				_ = v_a
				for _, tmp1 := range pyIter(pyGetAttr(v_expr, "args")) {
					v_a = tmp1
					out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_a}, pyKwDict()))
				}
				return out
			}(), "line", pyGetAttr(v_expr, "line"))
		}
	}
	return pyRaiseValue(fn_ir__unsupported(nil, []interface{}{v_expr}, pyKwDict()))
}

func fn_ir__embed(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_embed := pyPos(pos, kw, 0, "embed", pyMissing)
	_ = v_embed
	return pyDictOf("line", pyGetAttr(v_embed, "line"), "items", func() interface{} {
		out := &pyList{}
		var v_key interface{}
		_ = v_key
		var v_line interface{}
		_ = v_line
		var v_value interface{}
		_ = v_value
		for _, tmp1 := range pyIter(pyGetAttr(v_embed, "items")) {
			tmp2 := pyUnpack(tmp1, 3)
			v_key = tmp2[0]
			v_value = tmp2[1]
			v_line = tmp2[2]
			out.items = append(out.items, pyListOf(v_key, fn_ir__expr(nil, []interface{}{v_value}, pyKwDict()), v_line))
		}
		return out
	}(), "fields", func() interface{} {
		out := &pyList{}
		var v_f interface{}
		_ = v_f
		for _, tmp1 := range pyIter(pyGetAttr(v_embed, "fields")) {
			v_f = tmp1
			out.items = append(out.items, pyDictOf("name", fn_ir__expr(nil, []interface{}{pyGetAttr(v_f, "name")}, pyKwDict()), "value", fn_ir__expr(nil, []interface{}{pyGetAttr(v_f, "value")}, pyKwDict()), "inline", pyGetAttr(v_f, "inline"), "line", pyGetAttr(v_f, "line")))
		}
		return out
	}())
}

func fn_ir__button(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_button := pyPos(pos, kw, 0, "button", pyMissing)
	_ = v_button
	return pyDictOf("id", pyGetAttr(v_button, "id"), "label", fn_ir__expr(nil, []interface{}{pyGetAttr(v_button, "label")}, pyKwDict()), "style", pyGetAttr(v_button, "style"), "url", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_button, "url"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_button, "url")}, pyKwDict())
		}
		return nil
	}(), "emoji", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_button, "emoji"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_button, "emoji")}, pyKwDict())
		}
		return nil
	}(), "disabled", pyGetAttr(v_button, "disabled"), "persistent", pyGetAttr(v_button, "persistent"), "line", pyGetAttr(v_button, "line"))
}

func fn_ir__select_option(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_o := pyPos(pos, kw, 0, "o", pyMissing)
	_ = v_o
	return pyDictOf("value", fn_ir__expr(nil, []interface{}{pyGetAttr(v_o, "value")}, pyKwDict()), "label", fn_ir__expr(nil, []interface{}{pyGetAttr(v_o, "label")}, pyKwDict()), "description", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_o, "description"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_o, "description")}, pyKwDict())
		}
		return nil
	}(), "emoji", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_o, "emoji"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_o, "emoji")}, pyKwDict())
		}
		return nil
	}(), "default", pyGetAttr(v_o, "default"), "line", pyGetAttr(v_o, "line"))
}

func fn_ir__select(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_select := pyPos(pos, kw, 0, "select", pyMissing)
	_ = v_select
	return pyDictOf("id", pyGetAttr(v_select, "id"), "kind", pyGetAttr(v_select, "kind"), "placeholder", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_select, "placeholder"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_select, "placeholder")}, pyKwDict())
		}
		return nil
	}(), "options", func() interface{} {
		out := &pyList{}
		var v_o interface{}
		_ = v_o
		for _, tmp1 := range pyIter(pyGetAttr(v_select, "options")) {
			v_o = tmp1
			out.items = append(out.items, pyDictOf("value", fn_ir__expr(nil, []interface{}{pyGetAttr(v_o, "value")}, pyKwDict()), "label", fn_ir__expr(nil, []interface{}{pyGetAttr(v_o, "label")}, pyKwDict()), "description", func() interface{} {
				if pyTruthy((!pyIs(pyGetAttr(v_o, "description"), nil))) {
					return fn_ir__expr(nil, []interface{}{pyGetAttr(v_o, "description")}, pyKwDict())
				}
				return nil
			}(), "emoji", func() interface{} {
				if pyTruthy((!pyIs(pyGetAttr(v_o, "emoji"), nil))) {
					return fn_ir__expr(nil, []interface{}{pyGetAttr(v_o, "emoji")}, pyKwDict())
				}
				return nil
			}(), "default", pyGetAttr(v_o, "default"), "line", pyGetAttr(v_o, "line")))
		}
		return out
	}(), "min_values", pyGetAttr(v_select, "min_values"), "max_values", pyGetAttr(v_select, "max_values"), "disabled", pyGetAttr(v_select, "disabled"), "persistent", pyGetAttr(v_select, "persistent"), "channel_types", pyBuiltin("list", []interface{}{pyGetAttr(v_select, "channel_types")}, pyKwDict()), "default", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_select, "default"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_select, "default")}, pyKwDict())
		}
		return nil
	}(), "line", pyGetAttr(v_select, "line"))
}

func fn_ir__layout_item(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_item := pyPos(pos, kw, 0, "item", pyMissing)
	_ = v_item
	var v_accessory interface{}
	_ = v_accessory
	var v_accessory_ir interface{}
	_ = v_accessory_ir
	v_accessory = pyGetAttr(v_item, "accessory")
	if pyTruthy((pyIs(v_accessory, nil))) {
		v_accessory_ir = nil
	} else {
		if pyTruthy(pyIsInstance(v_accessory, pyModuleAttr("ast_nodes", "ButtonDecl"))) {
			v_accessory_ir = pyDictOf("button", fn_ir__button(nil, []interface{}{v_accessory}, pyKwDict()))
		} else {
			v_accessory_ir = pyDictOf("item", fn_ir__layout_item(nil, []interface{}{v_accessory}, pyKwDict()))
		}
	}
	return pyDictOf("kind", pyGetAttr(v_item, "kind"), "line", pyGetAttr(v_item, "line"), "value", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_item, "value"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_item, "value")}, pyKwDict())
		}
		return nil
	}(), "children", func() interface{} {
		out := &pyList{}
		var v_child interface{}
		_ = v_child
		for _, tmp1 := range pyIter(pyGetAttr(v_item, "children")) {
			v_child = tmp1
			out.items = append(out.items, fn_ir__layout_item(nil, []interface{}{v_child}, pyKwDict()))
		}
		return out
	}(), "buttons", func() interface{} {
		out := &pyList{}
		var v_b interface{}
		_ = v_b
		for _, tmp1 := range pyIter(pyGetAttr(v_item, "buttons")) {
			v_b = tmp1
			out.items = append(out.items, fn_ir__button(nil, []interface{}{v_b}, pyKwDict()))
		}
		return out
	}(), "selects", func() interface{} {
		out := &pyList{}
		var v_sel interface{}
		_ = v_sel
		for _, tmp1 := range pyIter(pyGetAttr(v_item, "selects")) {
			v_sel = tmp1
			out.items = append(out.items, fn_ir__select(nil, []interface{}{v_sel}, pyKwDict()))
		}
		return out
	}(), "accessory", v_accessory_ir, "options", fn_ir__options(nil, []interface{}{pyGetAttr(v_item, "options")}, pyKwDict()))
}

func fn_ir__layout(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_layout := pyPos(pos, kw, 0, "layout", pyMissing)
	_ = v_layout
	if pyTruthy((pyIs(v_layout, nil))) {
		return nil
	}
	return pyDictOf("line", pyGetAttr(v_layout, "line"), "items", func() interface{} {
		out := &pyList{}
		var v_item interface{}
		_ = v_item
		for _, tmp1 := range pyIter(pyGetAttr(v_layout, "items")) {
			v_item = tmp1
			out.items = append(out.items, fn_ir__layout_item(nil, []interface{}{v_item}, pyKwDict()))
		}
		return out
	}())
}

func fn_ir__poll(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_poll := pyPos(pos, kw, 0, "poll", pyMissing)
	_ = v_poll
	if pyTruthy((pyIs(v_poll, nil))) {
		return nil
	}
	return pyDictOf("question", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_poll, "question"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_poll, "question")}, pyKwDict())
		}
		return nil
	}(), "answers", func() interface{} {
		out := &pyList{}
		var v_emoji interface{}
		_ = v_emoji
		var v_line interface{}
		_ = v_line
		var v_text interface{}
		_ = v_text
		for _, tmp1 := range pyIter(pyGetAttr(v_poll, "answers")) {
			tmp2 := pyUnpack(tmp1, 3)
			v_text = tmp2[0]
			v_emoji = tmp2[1]
			v_line = tmp2[2]
			out.items = append(out.items, pyDictOf("text", fn_ir__expr(nil, []interface{}{v_text}, pyKwDict()), "emoji", func() interface{} {
				if pyTruthy((!pyIs(v_emoji, nil))) {
					return fn_ir__expr(nil, []interface{}{v_emoji}, pyKwDict())
				}
				return nil
			}(), "line", v_line))
		}
		return out
	}(), "duration_hours", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_poll, "duration_hours"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_poll, "duration_hours")}, pyKwDict())
		}
		return nil
	}(), "multiple", pyGetAttr(v_poll, "multiple"), "line", pyGetAttr(v_poll, "line"))
}

func fn_ir__payload(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_stmt := pyPos(pos, kw, 0, "stmt", pyMissing)
	_ = v_stmt
	var v_options interface{}
	_ = v_options
	var v_payload interface{}
	_ = v_payload
	v_payload = pyGetAttrCall(v_stmt, "payload", nil, true)
	v_options = func() interface{} {
		tmp1 := pyGetAttrCall(v_stmt, "options", pyDictOf(), true)
		if pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyDictOf()
		return tmp2
	}()
	if pyTruthy(func() interface{} {
		tmp3 := (pyIs(v_payload, nil))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := pyUnaryOp("not", v_options)
		return tmp4
	}()) {
		return nil
	}
	if pyTruthy((pyIs(v_payload, nil))) {
		return pyDictOf("line", pyGetAttr(v_stmt, "line"), "content", nil, "embeds", pyListOf(), "buttons", pyListOf(), "timeout", nil, "owner_only", false, "allow_mentions", pyBuiltin("list", []interface{}{pyDictGet(v_options, "allow_mentions", pyListOf())}, pyKwDict()), "allow_targets", func() interface{} {
			out := &pyList{}
			var v_t interface{}
			_ = v_t
			for _, tmp1 := range pyIter(pyDictGet(v_options, "allow_targets", pyListOf())) {
				v_t = tmp1
				out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_t}, pyKwDict()))
			}
			return out
		}(), "selects", pyListOf(), "poll", nil, "reference", func() interface{} {
			if pyTruthy((!pyIs(pyDictGet(v_options, "reference", nil), nil))) {
				return fn_ir__expr(nil, []interface{}{pyIndex(v_options, "reference")}, pyKwDict())
			}
			return nil
		}(), "stickers", func() interface{} {
			out := &pyList{}
			var v_st interface{}
			_ = v_st
			for _, tmp1 := range pyIter(pyDictGet(v_options, "stickers", pyListOf())) {
				v_st = tmp1
				out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_st}, pyKwDict()))
			}
			return out
		}(), "media_urls", func() interface{} {
			out := &pyList{}
			var v_kind interface{}
			_ = v_kind
			var v_url interface{}
			_ = v_url
			for _, tmp1 := range pyIter(pyDictGet(v_options, "media_urls", pyListOf())) {
				tmp2 := pyUnpack(tmp1, 2)
				v_kind = tmp2[0]
				v_url = tmp2[1]
				out.items = append(out.items, pyListOf(v_kind, fn_ir__expr(nil, []interface{}{v_url}, pyKwDict())))
			}
			return out
		}(), "pages", pyListOf(), "layout", nil, "silent", pyTruthy(pyDictGet(v_options, "silent", false)), "attachments", func() interface{} {
			out := &pyList{}
			var v_a interface{}
			_ = v_a
			for _, tmp1 := range pyIter(pyDictGet(v_options, "attachments", pyListOf())) {
				v_a = tmp1
				out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_a}, pyKwDict()))
			}
			return out
		}(), "clear_attachments", pyTruthy(pyDictGet(v_options, "clear_attachments", false)))
	}
	return pyDictOf("line", pyGetAttr(v_payload, "line"), "content", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_payload, "content"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_payload, "content")}, pyKwDict())
		}
		return nil
	}(), "embeds", func() interface{} {
		out := &pyList{}
		var v_e interface{}
		_ = v_e
		for _, tmp1 := range pyIter(pyGetAttr(v_payload, "embeds")) {
			v_e = tmp1
			out.items = append(out.items, fn_ir__embed(nil, []interface{}{v_e}, pyKwDict()))
		}
		return out
	}(), "buttons", func() interface{} {
		out := &pyList{}
		var v_b interface{}
		_ = v_b
		for _, tmp1 := range pyIter(pyGetAttr(v_payload, "buttons")) {
			v_b = tmp1
			out.items = append(out.items, fn_ir__button(nil, []interface{}{v_b}, pyKwDict()))
		}
		return out
	}(), "timeout", pyGetAttr(v_payload, "timeout"), "owner_only", pyGetAttr(v_payload, "owner_only"), "allow_mentions", pyBuiltin("list", []interface{}{pyGetAttr(v_payload, "allow_mentions")}, pyKwDict()), "allow_targets", func() interface{} {
		out := &pyList{}
		var v_t interface{}
		_ = v_t
		for _, tmp1 := range pyIter(pyGetAttr(v_payload, "allow_targets")) {
			v_t = tmp1
			out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_t}, pyKwDict()))
		}
		return out
	}(), "selects", func() interface{} {
		out := &pyList{}
		var v_sel interface{}
		_ = v_sel
		for _, tmp1 := range pyIter(pyGetAttr(v_payload, "selects")) {
			v_sel = tmp1
			out.items = append(out.items, fn_ir__select(nil, []interface{}{v_sel}, pyKwDict()))
		}
		return out
	}(), "poll", fn_ir__poll(nil, []interface{}{pyGetAttr(v_payload, "poll")}, pyKwDict()), "reference", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_payload, "reference"), nil))) {
			return fn_ir__expr(nil, []interface{}{pyGetAttr(v_payload, "reference")}, pyKwDict())
		}
		return nil
	}(), "stickers", func() interface{} {
		out := &pyList{}
		var v_st interface{}
		_ = v_st
		for _, tmp1 := range pyIter(pyGetAttr(v_payload, "stickers")) {
			v_st = tmp1
			out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_st}, pyKwDict()))
		}
		return out
	}(), "media_urls", func() interface{} {
		out := &pyList{}
		var v_kind interface{}
		_ = v_kind
		var v_url interface{}
		_ = v_url
		for _, tmp1 := range pyIter(pyGetAttr(v_payload, "media_urls")) {
			tmp2 := pyUnpack(tmp1, 2)
			v_kind = tmp2[0]
			v_url = tmp2[1]
			out.items = append(out.items, pyListOf(v_kind, fn_ir__expr(nil, []interface{}{v_url}, pyKwDict())))
		}
		return out
	}(), "pages", func() interface{} {
		out := &pyList{}
		var v_page interface{}
		_ = v_page
		for _, tmp1 := range pyIter(pyGetAttr(v_payload, "pages")) {
			v_page = tmp1
			out.items = append(out.items, pyDictOf("content", func() interface{} {
				if pyTruthy((!pyIs(pyGetAttr(v_page, "content"), nil))) {
					return fn_ir__expr(nil, []interface{}{pyGetAttr(v_page, "content")}, pyKwDict())
				}
				return nil
			}(), "embeds", func() interface{} {
				out := &pyList{}
				var v_e interface{}
				_ = v_e
				for _, tmp1 := range pyIter(pyGetAttr(v_page, "embeds")) {
					v_e = tmp1
					out.items = append(out.items, fn_ir__embed(nil, []interface{}{v_e}, pyKwDict()))
				}
				return out
			}(), "line", pyGetAttr(v_page, "line")))
		}
		return out
	}(), "layout", fn_ir__layout(nil, []interface{}{pyGetAttr(v_payload, "layout")}, pyKwDict()), "silent", pyTruthy(pyGetAttr(v_payload, "silent")), "attachments", func() interface{} {
		out := &pyList{}
		var v_a interface{}
		_ = v_a
		for _, tmp1 := range pyIter(pyGetAttr(v_payload, "attachments")) {
			v_a = tmp1
			out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_a}, pyKwDict()))
		}
		return out
	}(), "clear_attachments", pyTruthy(pyGetAttr(v_payload, "clear_attachments")))
}

func fn_ir__stmt(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_stmt := pyPos(pos, kw, 0, "stmt", pyMissing)
	_ = v_stmt
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Reply"))) {
		return pyDictOf("op", "reply", "value", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttr(v_stmt, "value"), nil))) {
				return fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict())
			}
			return nil
		}(), "payload", fn_ir__payload(nil, []interface{}{v_stmt}, pyKwDict()), "ephemeral", pyGetAttr(v_stmt, "ephemeral"), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Log"))) {
		return pyDictOf("op", "log", "value", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict()), "level", pyGetAttr(v_stmt, "level"), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "If"))) {
		return pyDictOf("op", "if", "condition", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "condition")}, pyKwDict()), "then", func() interface{} {
			out := &pyList{}
			var v_s interface{}
			_ = v_s
			for _, tmp1 := range pyIter(pyGetAttr(v_stmt, "then_body")) {
				v_s = tmp1
				out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
			}
			return out
		}(), "else", func() interface{} {
			out := &pyList{}
			var v_s interface{}
			_ = v_s
			for _, tmp1 := range pyIter(pyGetAttr(v_stmt, "else_body")) {
				v_s = tmp1
				out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
			}
			return out
		}(), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Let"))) {
		return pyDictOf("op", "let", "name", pyGetAttr(v_stmt, "name"), "value", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict()), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(func() interface{} {
		tmp1 := pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Assign"))
		if !pyTruthy(tmp1) {
			return tmp1
		}
		tmp2 := pyIsInstance(pyGetAttr(v_stmt, "target"), pyModuleAttr("ast_nodes", "Var"))
		return tmp2
	}()) {
		return pyDictOf("op", "assign", "name", pyGetAttr(pyGetAttr(v_stmt, "target"), "name"), "assign_op", pyGetAttr(v_stmt, "op"), "value", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict()), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Stop"))) {
		return pyDictOf("op", "stop", "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Return"))) {
		return pyDictOf("op", "return", "line", pyGetAttr(v_stmt, "line"), "value", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttr(v_stmt, "value"), nil))) {
				return fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict())
			}
			return nil
		}())
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "For"))) {
		return pyDictOf("op", "for", "name", pyGetAttr(v_stmt, "name"), "value_name", pyGetAttr(v_stmt, "value_name"), "iterable", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "iterable")}, pyKwDict()), "body", func() interface{} {
			out := &pyList{}
			var v_s interface{}
			_ = v_s
			for _, tmp1 := range pyIter(pyGetAttr(v_stmt, "body")) {
				v_s = tmp1
				out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
			}
			return out
		}(), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "While"))) {
		return pyDictOf("op", "while", "condition", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "condition")}, pyKwDict()), "body", func() interface{} {
			out := &pyList{}
			var v_s interface{}
			_ = v_s
			for _, tmp1 := range pyIter(pyGetAttr(v_stmt, "body")) {
				v_s = tmp1
				out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
			}
			return out
		}(), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(func() interface{} {
		tmp3 := pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Assign"))
		if !pyTruthy(tmp3) {
			return tmp3
		}
		tmp4 := pyIsInstance(pyGetAttr(v_stmt, "target"), pyModuleAttr("ast_nodes", "Property"))
		return tmp4
	}()) {
		return pyDictOf("op", "assign_property", "target", fn_ir__expr(nil, []interface{}{pyGetAttr(pyGetAttr(v_stmt, "target"), "target")}, pyKwDict()), "name", pyGetAttr(pyGetAttr(v_stmt, "target"), "name"), "assign_op", pyGetAttr(v_stmt, "op"), "value", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict()), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Reset"))) {
		return pyDictOf("op", "reset", "target", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "target")}, pyKwDict()), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "ShowModal"))) {
		return pyDictOf("op", "show_modal", "modal", pyGetAttr(v_stmt, "modal_id"), "defaults", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttr(v_stmt, "defaults"), nil))) {
				return fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "defaults")}, pyKwDict())
			}
			return nil
		}(), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Send"))) {
		return pyDictOf("op", "send", "channel", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "channel")}, pyKwDict()), "value", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttr(v_stmt, "value"), nil))) {
				return fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict())
			}
			return nil
		}(), "payload", fn_ir__payload(nil, []interface{}{v_stmt}, pyKwDict()), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Update"))) {
		return pyDictOf("op", "update", "value", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttr(v_stmt, "value"), nil))) {
				return fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict())
			}
			return nil
		}(), "payload", fn_ir__payload(nil, []interface{}{v_stmt}, pyKwDict()), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Followup"))) {
		return pyDictOf("op", "followup", "value", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttr(v_stmt, "value"), nil))) {
				return fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict())
			}
			return nil
		}(), "payload", fn_ir__payload(nil, []interface{}{v_stmt}, pyKwDict()), "ephemeral", pyGetAttr(v_stmt, "ephemeral"), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Defer"))) {
		return pyDictOf("op", "defer", "ephemeral", pyGetAttr(v_stmt, "ephemeral"), "thinking", pyGetAttr(v_stmt, "thinking"), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "DisableComponents"))) {
		return pyDictOf("op", "disable_components", "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Break"))) {
		return pyDictOf("op", "break", "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Continue"))) {
		return pyDictOf("op", "continue", "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Try"))) {
		return pyDictOf("op", "try", "body", func() interface{} {
			out := &pyList{}
			var v_s interface{}
			_ = v_s
			for _, tmp1 := range pyIter(pyGetAttr(v_stmt, "body")) {
				v_s = tmp1
				out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
			}
			return out
		}(), "catch_name", pyGetAttr(v_stmt, "catch_name"), "catch_body", func() interface{} {
			out := &pyList{}
			var v_s interface{}
			_ = v_s
			for _, tmp1 := range pyIter(pyGetAttr(v_stmt, "catch_body")) {
				v_s = tmp1
				out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
			}
			return out
		}(), "finally_body", func() interface{} {
			out := &pyList{}
			var v_s interface{}
			_ = v_s
			for _, tmp1 := range pyIter(pyGetAttr(v_stmt, "finally_body")) {
				v_s = tmp1
				out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
			}
			return out
		}(), "has_catch", pyGetAttr(v_stmt, "has_catch"), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Throw"))) {
		return pyDictOf("op", "throw", "value", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict()), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Remind"))) {
		return pyDictOf("op", "remind", "name", pyGetAttr(v_stmt, "name"), "args", func() interface{} {
			out := &pyList{}
			var v_a interface{}
			_ = v_a
			for _, tmp1 := range pyIter(pyGetAttr(v_stmt, "args")) {
				v_a = tmp1
				out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_a}, pyKwDict()))
			}
			return out
		}(), "delay_seconds", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttr(v_stmt, "delay_seconds"), nil))) {
				return fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "delay_seconds")}, pyKwDict())
			}
			return nil
		}(), "at_text", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttr(v_stmt, "at_text"), nil))) {
				return fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "at_text")}, pyKwDict())
			}
			return nil
		}(), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(func() interface{} {
		tmp5 := pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Assign"))
		if !pyTruthy(tmp5) {
			return tmp5
		}
		tmp6 := pyIsInstance(pyGetAttr(v_stmt, "target"), pyModuleAttr("ast_nodes", "Index"))
		return tmp6
	}()) {
		return pyDictOf("op", "assign_index", "target", fn_ir__expr(nil, []interface{}{pyGetAttr(pyGetAttr(v_stmt, "target"), "target")}, pyKwDict()), "index", fn_ir__expr(nil, []interface{}{pyGetAttr(pyGetAttr(v_stmt, "target"), "index")}, pyKwDict()), "assign_op", pyGetAttr(v_stmt, "op"), "value", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict()), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "EditMessage"))) {
		return pyDictOf("op", "edit_message", "target", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "target")}, pyKwDict()), "value", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttr(v_stmt, "value"), nil))) {
				return fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict())
			}
			return nil
		}(), "payload", fn_ir__payload(nil, []interface{}{v_stmt}, pyKwDict()), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "Typing"))) {
		return pyDictOf("op", "typing", "channel", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttr(v_stmt, "channel"), nil))) {
				return fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "channel")}, pyKwDict())
			}
			return nil
		}(), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "ActionStmt"))) {
		return pyDictOf("op", "action", "name", pyGetAttr(v_stmt, "kind"), "args", func() interface{} {
			out := &pyList{}
			var v_a interface{}
			_ = v_a
			for _, tmp1 := range pyIter(pyGetAttr(v_stmt, "args")) {
				v_a = tmp1
				out.items = append(out.items, fn_ir__expr(nil, []interface{}{v_a}, pyKwDict()))
			}
			return out
		}(), "options", fn_ir__options(nil, []interface{}{pyGetAttr(v_stmt, "options")}, pyKwDict()), "payload", func() interface{} {
			if pyTruthy((!pyIs(pyGetAttrCall(v_stmt, "payload", nil, true), nil))) {
				return fn_ir__payload(nil, []interface{}{v_stmt}, pyKwDict())
			}
			return nil
		}(), "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "PurgeMessages"))) {
		return pyDictOf("op", "action", "name", "purge_messages", "args", pyListOf(fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "channel")}, pyKwDict())), "options", fn_ir__options(nil, []interface{}{pyGetAttr(v_stmt, "options")}, pyKwDict()), "payload", nil, "line", pyGetAttr(v_stmt, "line"))
	}
	if pyTruthy(pyIsInstance(v_stmt, pyModuleAttr("ast_nodes", "ExprStmt"))) {
		return pyDictOf("op", "expr", "value", fn_ir__expr(nil, []interface{}{pyGetAttr(v_stmt, "value")}, pyKwDict()), "line", pyGetAttr(v_stmt, "line"))
	}
	return pyRaiseValue(fn_ir__unsupported(nil, []interface{}{v_stmt}, pyKwDict()))
}

func fn_ir__option(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_o := pyPos(pos, kw, 0, "o", pyMissing)
	_ = v_o
	return pyDictOf("name", pyGetAttr(v_o, "name"), "type", pyGetAttr(v_o, "type_name"), "description", pyGetAttr(v_o, "description"), "required", pyGetAttr(v_o, "required"), "default", func() interface{} {
		if pyTruthy(pyGetAttr(v_o, "has_default")) {
			return pyGetAttr(v_o, "default")
		}
		return nil
	}(), "has_default", pyGetAttr(v_o, "has_default"), "minimum", pyGetAttr(v_o, "minimum"), "maximum", pyGetAttr(v_o, "maximum"), "min_length", pyGetAttr(v_o, "min_length"), "max_length", pyGetAttr(v_o, "max_length"), "choices", func() interface{} {
		out := &pyList{}
		var v_c interface{}
		_ = v_c
		for _, tmp1 := range pyIter(pyGetAttr(v_o, "choices")) {
			v_c = tmp1
			out.items = append(out.items, pyDictOf("name", pyGetAttr(v_c, "name"), "value", pyGetAttr(v_c, "value")))
		}
		return out
	}(), "autocomplete", pyGetAttr(v_o, "autocomplete"), "max_size", pyGetAttr(v_o, "max_size"), "extensions", pyBuiltin("list", []interface{}{pyGetAttr(v_o, "extensions")}, pyKwDict()), "name_localizations", pyBuiltin("dict", []interface{}{pyGetAttr(v_o, "name_localizations")}, pyKwDict()), "description_localizations", pyBuiltin("dict", []interface{}{pyGetAttr(v_o, "description_localizations")}, pyKwDict()))
}

func fn_ir__command(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_cmd := pyPos(pos, kw, 0, "cmd", pyMissing)
	_ = v_cmd
	return pyDictOf("name", pyGetAttr(v_cmd, "name"), "path", func() interface{} {
		if pyTruthy(pyGetAttr(v_cmd, "path")) {
			return pyBuiltin("list", []interface{}{pyGetAttr(v_cmd, "path")}, pyKwDict())
		}
		return pyListOf(pyGetAttr(v_cmd, "name"))
	}(), "description", pyGetAttr(v_cmd, "description"), "line", pyGetAttr(v_cmd, "line"), "permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_cmd, "permissions")}, pyKwDict()), "bot_permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_cmd, "bot_permissions")}, pyKwDict()), "bot_owner_only", pyGetAttr(v_cmd, "bot_owner_only"), "guild_only", pyGetAttr(v_cmd, "guild_only"), "kind", pyGetAttr(v_cmd, "kind"), "aliases", pyBuiltin("list", []interface{}{pyGetAttr(v_cmd, "aliases")}, pyKwDict()), "prefix", pyGetAttr(v_cmd, "prefix"), "contexts", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_cmd, "contexts"), nil))) {
			return pyBuiltin("list", []interface{}{pyGetAttr(v_cmd, "contexts")}, pyKwDict())
		}
		return nil
	}(), "installs", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_cmd, "installs"), nil))) {
			return pyBuiltin("list", []interface{}{pyGetAttr(v_cmd, "installs")}, pyKwDict())
		}
		return nil
	}(), "guild_ids", pyBuiltin("list", []interface{}{pyGetAttr(v_cmd, "guild_ids")}, pyKwDict()), "cooldown_seconds", pyGetAttr(v_cmd, "cooldown_seconds"), "cooldown_scope", pyGetAttr(v_cmd, "cooldown_scope"), "cooldown_rate", pyGetAttr(v_cmd, "cooldown_rate"), "name_localizations", pyBuiltin("dict", []interface{}{pyGetAttr(v_cmd, "name_localizations")}, pyKwDict()), "description_localizations", pyBuiltin("dict", []interface{}{pyGetAttr(v_cmd, "description_localizations")}, pyKwDict()), "channel_ids", pyBuiltin("list", []interface{}{pyGetAttr(v_cmd, "channel_ids")}, pyKwDict()), "channel_env", pyGetAttr(v_cmd, "channel_env"), "options", func() interface{} {
		out := &pyList{}
		var v_o interface{}
		_ = v_o
		for _, tmp1 := range pyIter(pyGetAttr(v_cmd, "options")) {
			v_o = tmp1
			out.items = append(out.items, fn_ir__option(nil, []interface{}{v_o}, pyKwDict()))
		}
		return out
	}(), "body", func() interface{} {
		out := &pyList{}
		var v_s interface{}
		_ = v_s
		for _, tmp1 := range pyIter(pyGetAttr(v_cmd, "body")) {
			v_s = tmp1
			out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
		}
		return out
	}())
}

func fn_ir__group(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_group := pyPos(pos, kw, 0, "group", pyMissing)
	_ = v_group
	return pyDictOf("name", pyGetAttr(v_group, "name"), "path", func() interface{} {
		if pyTruthy(pyGetAttr(v_group, "path")) {
			return pyBuiltin("list", []interface{}{pyGetAttr(v_group, "path")}, pyKwDict())
		}
		return pyListOf(pyGetAttr(v_group, "name"))
	}(), "description", pyGetAttr(v_group, "description"), "line", pyGetAttr(v_group, "line"), "permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_group, "permissions")}, pyKwDict()), "bot_permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_group, "bot_permissions")}, pyKwDict()), "bot_owner_only", pyGetAttr(v_group, "bot_owner_only"), "guild_only", pyGetAttr(v_group, "guild_only"), "contexts", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_group, "contexts"), nil))) {
			return pyBuiltin("list", []interface{}{pyGetAttr(v_group, "contexts")}, pyKwDict())
		}
		return nil
	}(), "installs", func() interface{} {
		if pyTruthy((!pyIs(pyGetAttr(v_group, "installs"), nil))) {
			return pyBuiltin("list", []interface{}{pyGetAttr(v_group, "installs")}, pyKwDict())
		}
		return nil
	}(), "guild_ids", pyBuiltin("list", []interface{}{pyGetAttr(v_group, "guild_ids")}, pyKwDict()), "channel_ids", pyBuiltin("list", []interface{}{pyGetAttr(v_group, "channel_ids")}, pyKwDict()), "channel_env", pyGetAttr(v_group, "channel_env"), "cooldown_seconds", pyGetAttr(v_group, "cooldown_seconds"), "cooldown_scope", pyGetAttr(v_group, "cooldown_scope"), "cooldown_rate", pyGetAttr(v_group, "cooldown_rate"), "commands", func() interface{} {
		out := &pyList{}
		var v_c interface{}
		_ = v_c
		for _, tmp1 := range pyIter(pyGetAttr(v_group, "commands")) {
			v_c = tmp1
			out.items = append(out.items, pyGetAttr(v_c, "name"))
		}
		return out
	}(), "groups", func() interface{} {
		out := &pyList{}
		var v_g interface{}
		_ = v_g
		for _, tmp1 := range pyIter(pyGetAttr(v_group, "groups")) {
			v_g = tmp1
			out.items = append(out.items, fn_ir__group(nil, []interface{}{v_g}, pyKwDict()))
		}
		return out
	}())
}

func fn_ir_compile_program(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	v_program := pyPos(pos, kw, 0, "program", pyMissing)
	_ = v_program
	var v_cmd interface{}
	_ = v_cmd
	var v_commands interface{}
	_ = v_commands
	if pyTruthy((pyIs(pyGetAttr(v_program, "bot"), nil))) {
		return pyRaiseValue(pyCall(pyClasses["SabaError"], []interface{}{"bot宣言がありません。", int64(1)}, pyKwDict()))
	}
	v_commands = pyListOf()
	for _, tmp1 := range pyIter(pyCall(pyGetAttr(v_program, "slash_commands"), []interface{}{}, pyKwDict())) {
		v_cmd = tmp1
		if pyTruthy((!pyEq(pyGetAttr(v_cmd, "kind"), "slash"))) {
			return pyRaiseValue(fn_ir__unsupported(nil, []interface{}{v_cmd}, pyKwDict()))
		}
		_ = pyAppend(v_commands, fn_ir__command(nil, []interface{}{v_cmd}, pyKwDict()))
	}
	return pyDictOf("format", g_ir_IR_FORMAT, "version", g_ir_IR_VERSION, "bot", pyDictOf("name", pyGetAttr(pyGetAttr(v_program, "bot"), "name"), "intents", pyBuiltin("list", []interface{}{pyGetAttr(pyGetAttr(v_program, "bot"), "intents")}, pyKwDict()), "presence_status", pyGetAttr(pyGetAttr(v_program, "bot"), "presence_status"), "presence_activity", pyGetAttr(pyGetAttr(v_program, "bot"), "presence_activity"), "presence_text", pyGetAttr(pyGetAttr(v_program, "bot"), "presence_text"), "prefix", pyGetAttr(pyGetAttr(v_program, "bot"), "prefix"), "timezone", pyGetAttr(pyGetAttr(v_program, "bot"), "timezone_name"), "reminder_restart", pyGetAttr(pyGetAttr(v_program, "bot"), "reminder_restart"), "owner_ids", pyBuiltin("list", []interface{}{pyGetAttr(pyGetAttr(v_program, "bot"), "owner_ids")}, pyKwDict()), "owner_env", pyGetAttr(pyGetAttr(v_program, "bot"), "owner_env"), "sync_mode", pyGetAttr(pyGetAttr(v_program, "bot"), "sync_mode"), "sync_guild_ids", pyBuiltin("list", []interface{}{pyGetAttr(pyGetAttr(v_program, "bot"), "sync_guild_ids")}, pyKwDict()), "presence_url", pyGetAttr(pyGetAttr(v_program, "bot"), "presence_url"), "voice_recording", pyGetAttr(pyGetAttr(v_program, "bot"), "voice_recording"), "shard_mode", pyGetAttr(pyGetAttr(v_program, "bot"), "shard_mode"), "shard_count", pyGetAttr(pyGetAttr(v_program, "bot"), "shard_count"), "shard_ids", pyBuiltin("list", []interface{}{pyGetAttr(pyGetAttr(v_program, "bot"), "shard_ids")}, pyKwDict()), "log_level", pyGetAttr(pyGetAttr(v_program, "bot"), "log_level"), "log_format", pyGetAttr(pyGetAttr(v_program, "bot"), "log_format"), "http_allow_hosts", pyBuiltin("list", []interface{}{pyGetAttr(pyGetAttr(v_program, "bot"), "http_allow_hosts")}, pyKwDict()), "http_allow_local", pyBuiltin("list", []interface{}{pyGetAttr(pyGetAttr(v_program, "bot"), "http_allow_local")}, pyKwDict()), "http_allow_http", pyGetAttr(pyGetAttr(v_program, "bot"), "http_allow_http"), "http_timeout", pyGetAttr(pyGetAttr(v_program, "bot"), "http_timeout"), "http_max_bytes", pyGetAttr(pyGetAttr(v_program, "bot"), "http_max_bytes"), "env_allow", pyBuiltin("list", []interface{}{pyGetAttr(pyGetAttr(v_program, "bot"), "env_allow")}, pyKwDict()), "env_override", pyBuiltin("list", []interface{}{pyGetAttr(pyGetAttr(v_program, "bot"), "env_override")}, pyKwDict()), "guild_leave", pyGetAttr(pyGetAttr(v_program, "bot"), "guild_leave"), "speech_max_chars", pyGetAttr(pyGetAttr(v_program, "bot"), "speech_max_chars"), "speech_on_exceed", pyGetAttr(pyGetAttr(v_program, "bot"), "speech_on_exceed"), "execution_log", pyGetAttr(pyGetAttr(v_program, "bot"), "execution_log"), "external_commands", func() interface{} {
		out := &pyList{}
		var v_decl interface{}
		_ = v_decl
		for _, tmp1 := range pyIter(pyGetAttr(pyGetAttr(v_program, "bot"), "external_commands")) {
			v_decl = tmp1
			out.items = append(out.items, pyDictOf("name", pyGetAttr(v_decl, "name"), "command", pyGetAttr(v_decl, "command"), "timeout_seconds", pyGetAttr(v_decl, "timeout_seconds"), "max_output_bytes", pyGetAttr(v_decl, "max_output_bytes"), "max_input_bytes", pyGetAttr(v_decl, "max_input_bytes"), "line", pyGetAttr(v_decl, "line")))
		}
		return out
	}()), "handlers", func() interface{} {
		out := &pyList{}
		var v_h interface{}
		_ = v_h
		for _, tmp1 := range pyIter(pyGetAttr(v_program, "handlers")) {
			v_h = tmp1
			out.items = append(out.items, pyDictOf("event", pyGetAttr(v_h, "event"), "target_id", pyGetAttr(v_h, "target_id"), "line", pyGetAttr(v_h, "line"), "permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_h, "permissions")}, pyKwDict()), "bot_permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_h, "bot_permissions")}, pyKwDict()), "bot_owner_only", pyGetAttr(v_h, "bot_owner_only"), "guild_only", pyGetAttr(v_h, "guild_only"), "body", func() interface{} {
				out := &pyList{}
				var v_s interface{}
				_ = v_s
				for _, tmp1 := range pyIter(pyGetAttr(v_h, "body")) {
					v_s = tmp1
					out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
				}
				return out
			}()))
		}
		return out
	}(), "commands", v_commands, "command_groups", func() interface{} {
		out := &pyList{}
		var v_g interface{}
		_ = v_g
		for _, tmp1 := range pyIter(pyGetAttr(v_program, "command_groups")) {
			v_g = tmp1
			out.items = append(out.items, fn_ir__group(nil, []interface{}{v_g}, pyKwDict()))
		}
		return out
	}(), "stores", func() interface{} {
		out := &pyList{}
		var v_st interface{}
		_ = v_st
		for _, tmp1 := range pyIter(pyGetAttr(v_program, "stores")) {
			v_st = tmp1
			out.items = append(out.items, pyDictOf("scope", pyGetAttr(v_st, "scope"), "shared", pyGetAttr(v_st, "shared"), "line", pyGetAttr(v_st, "line"), "fields", func() interface{} {
				out := &pyList{}
				var v_f interface{}
				_ = v_f
				for _, tmp1 := range pyIter(pyGetAttr(v_st, "fields")) {
					v_f = tmp1
					out.items = append(out.items, pyDictOf("name", pyGetAttr(v_f, "name"), "type", pyGetAttr(v_f, "type_name"), "default", func() interface{} {
						if pyTruthy(pyGetAttr(v_f, "has_default")) {
							return pyGetAttr(v_f, "default")
						}
						return nil
					}(), "has_default", pyGetAttr(v_f, "has_default"), "shared", pyCall(pyGetAttr(v_st, "is_shared"), []interface{}{v_f}, pyKwDict())))
				}
				return out
			}()))
		}
		return out
	}(), "schedules", func() interface{} {
		out := &pyList{}
		var v_sc interface{}
		_ = v_sc
		for _, tmp1 := range pyIter(pyGetAttr(v_program, "schedules")) {
			v_sc = tmp1
			out.items = append(out.items, pyDictOf("name", pyGetAttr(v_sc, "name"), "kind", pyGetAttr(v_sc, "kind"), "time", pyGetAttr(v_sc, "time_text"), "timezone", pyGetAttr(v_sc, "timezone_name"), "interval_seconds", pyGetAttr(v_sc, "interval_seconds"), "per_guild", pyGetAttr(v_sc, "per_guild"), "line", pyGetAttr(v_sc, "line"), "permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_sc, "permissions")}, pyKwDict()), "bot_permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_sc, "bot_permissions")}, pyKwDict()), "bot_owner_only", pyGetAttr(v_sc, "bot_owner_only"), "body", func() interface{} {
				out := &pyList{}
				var v_s interface{}
				_ = v_s
				for _, tmp1 := range pyIter(pyGetAttr(v_sc, "body")) {
					v_s = tmp1
					out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
				}
				return out
			}()))
		}
		return out
	}(), "modals", func() interface{} {
		out := &pyList{}
		var v_m interface{}
		_ = v_m
		for _, tmp1 := range pyIter(pyGetAttr(v_program, "modals")) {
			v_m = tmp1
			out.items = append(out.items, pyDictOf("id", pyGetAttr(v_m, "id"), "title", pyGetAttr(v_m, "title"), "line", pyGetAttr(v_m, "line"), "fields", func() interface{} {
				out := &pyList{}
				var v_f interface{}
				_ = v_f
				for _, tmp1 := range pyIter(pyGetAttr(v_m, "fields")) {
					v_f = tmp1
					out.items = append(out.items, pyDictOf("name", pyGetAttr(v_f, "name"), "label", pyGetAttr(v_f, "label"), "style", pyGetAttr(v_f, "style"), "required", pyGetAttr(v_f, "required"), "placeholder", pyGetAttr(v_f, "placeholder"), "default", pyGetAttr(v_f, "default"), "min_length", pyGetAttr(v_f, "min_length"), "max_length", pyGetAttr(v_f, "max_length"), "kind", pyGetAttr(v_f, "kind"), "description", pyGetAttr(v_f, "description"), "options", func() interface{} {
						out := &pyList{}
						var v_o interface{}
						_ = v_o
						for _, tmp1 := range pyIter(pyGetAttr(v_f, "options")) {
							v_o = tmp1
							out.items = append(out.items, fn_ir__select_option(nil, []interface{}{v_o}, pyKwDict()))
						}
						return out
					}(), "min_values", pyGetAttr(v_f, "min_values"), "max_values", pyGetAttr(v_f, "max_values"), "channel_types", pyBuiltin("list", []interface{}{pyGetAttr(v_f, "channel_types")}, pyKwDict()), "default_expr", func() interface{} {
						if pyTruthy((!pyIs(pyGetAttr(v_f, "default_expr"), nil))) {
							return fn_ir__expr(nil, []interface{}{pyGetAttr(v_f, "default_expr")}, pyKwDict())
						}
						return nil
					}(), "max_size", pyGetAttr(v_f, "max_size"), "extensions", pyBuiltin("list", []interface{}{pyGetAttr(v_f, "extensions")}, pyKwDict())))
				}
				return out
			}()))
		}
		return out
	}(), "context_menus", func() interface{} {
		out := &pyList{}
		var v_c interface{}
		_ = v_c
		for _, tmp1 := range pyIter(pyGetAttr(v_program, "context_menus")) {
			v_c = tmp1
			out.items = append(out.items, fn_ir__command(nil, []interface{}{v_c}, pyKwDict()))
		}
		return out
	}(), "prefix_commands", func() interface{} {
		out := &pyList{}
		var v_c interface{}
		_ = v_c
		for _, tmp1 := range pyIter(pyGetAttr(v_program, "prefix_commands")) {
			v_c = tmp1
			out.items = append(out.items, fn_ir__command(nil, []interface{}{v_c}, pyKwDict()))
		}
		return out
	}(), "reminders", func() interface{} {
		out := &pyList{}
		var v_r interface{}
		_ = v_r
		for _, tmp1 := range pyIter(pyGetAttr(v_program, "reminders")) {
			v_r = tmp1
			out.items = append(out.items, pyDictOf("name", pyGetAttr(v_r, "name"), "params", func() interface{} {
				out := &pyList{}
				var v_p interface{}
				_ = v_p
				for _, tmp1 := range pyIter(pyGetAttr(v_r, "params")) {
					v_p = tmp1
					out.items = append(out.items, pyIndex(v_p, int64(0)))
				}
				return out
			}(), "param_types", func() interface{} {
				out := &pyList{}
				var v_p interface{}
				_ = v_p
				for _, tmp1 := range pyIter(pyGetAttr(v_r, "params")) {
					v_p = tmp1
					out.items = append(out.items, pyIndex(v_p, int64(1)))
				}
				return out
			}(), "line", pyGetAttr(v_r, "line"), "permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_r, "permissions")}, pyKwDict()), "bot_permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_r, "bot_permissions")}, pyKwDict()), "bot_owner_only", pyGetAttr(v_r, "bot_owner_only"), "guild_only", pyGetAttr(v_r, "guild_only"), "body", func() interface{} {
				out := &pyList{}
				var v_s interface{}
				_ = v_s
				for _, tmp1 := range pyIter(pyGetAttr(v_r, "body")) {
					v_s = tmp1
					out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
				}
				return out
			}()))
		}
		return out
	}(), "histories", func() interface{} {
		out := &pyList{}
		var v_h interface{}
		_ = v_h
		for _, tmp1 := range pyIter(pyGetAttr(v_program, "histories")) {
			v_h = tmp1
			out.items = append(out.items, pyDictOf("name", pyGetAttr(v_h, "name"), "limit", pyGetAttr(v_h, "limit"), "shared", pyGetAttr(v_h, "shared"), "line", pyGetAttr(v_h, "line")))
		}
		return out
	}(), "functions", func() interface{} {
		out := &pyList{}
		var v_f interface{}
		_ = v_f
		for _, tmp1 := range pyIter(pyGetAttr(v_program, "functions")) {
			v_f = tmp1
			out.items = append(out.items, pyDictOf("name", pyGetAttr(v_f, "name"), "params", func() interface{} {
				out := &pyList{}
				var v_p interface{}
				_ = v_p
				for _, tmp1 := range pyIter(pyGetAttr(v_f, "params")) {
					v_p = tmp1
					out.items = append(out.items, pyIndex(v_p, int64(0)))
				}
				return out
			}(), "param_types", func() interface{} {
				out := &pyList{}
				var v_p interface{}
				_ = v_p
				for _, tmp1 := range pyIter(pyGetAttr(v_f, "params")) {
					v_p = tmp1
					out.items = append(out.items, pyIndex(v_p, int64(1)))
				}
				return out
			}(), "permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_f, "permissions")}, pyKwDict()), "bot_permissions", pyBuiltin("list", []interface{}{pyGetAttr(v_f, "bot_permissions")}, pyKwDict()), "bot_owner_only", pyGetAttr(v_f, "bot_owner_only"), "guild_only", pyGetAttr(v_f, "guild_only"), "line", pyGetAttr(v_f, "line"), "body", func() interface{} {
				out := &pyList{}
				var v_s interface{}
				_ = v_s
				for _, tmp1 := range pyIter(pyGetAttr(v_f, "body")) {
					v_s = tmp1
					out.items = append(out.items, fn_ir__stmt(nil, []interface{}{v_s}, pyKwDict()))
				}
				return out
			}()))
		}
		return out
	}())
}

func init() {
	g_ir_IR_FORMAT = "sabalang-ir"
	g_ir_IR_VERSION = int64(5)
	g_ir_SUPPORTED_IR_VERSIONS = pyTupleOf(int64(1), int64(2), int64(3), int64(4), int64(5))
}
