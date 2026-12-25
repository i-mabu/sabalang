// 📌 中間表現のGo実行系
// Java方式: .sabaを一度IR（JSON）へコンパイルし、
// この実行系が同じIRを読む。標準ライブラリのみで
// dry-run実行（ハンドラ・コマンド・context_menu・
// prefix_command・store・schedule・modal・reminder・history・
// Embed／ボタンpayload）までを通す。discordgoへの接続は
// 依存の固定と監査を整えたうえで同じ命令表へ足す。
// 安全機構（命令数上限・メンション無効化・
// 未知版拒否）は他実行系と共通。
package main

import (
	"encoding/json"
	"fmt"
	"math"
	"os"
	"sort"
	"strings"
)

const maxSteps = 10000

type IR struct {
	Format    string                   `json:"format"`
	Version   int                      `json:"version"`
	Bot       map[string]interface{}   `json:"bot"`
	Handlers  []map[string]interface{} `json:"handlers"`
	Commands  []map[string]interface{} `json:"commands"`
	Stores    []map[string]interface{} `json:"stores"`
	Schedules []map[string]interface{} `json:"schedules"`
	Modals    []map[string]interface{} `json:"modals"`
	ContextMenus []map[string]interface{} `json:"context_menus"`
	PrefixCommands []map[string]interface{} `json:"prefix_commands"`
	Reminders []map[string]interface{} `json:"reminders"`
	Histories []map[string]interface{} `json:"histories"`
	Functions []map[string]interface{} `json:"functions"`
}

type flow struct {
	kind  string
	value interface{}
}

// 💡 制御の流れをerrorとして運ぶための表示
func (f *flow) Error() string {
	return "flow: " + f.kind
}

type VM struct {
	ir        *IR
	actions   []map[string]interface{}
	steps     int
	functions map[string]map[string]interface{}
	storeData map[string]interface{}
	storePath string
}

func toText(v interface{}) string {
	switch t := v.(type) {
	case nil:
		return ""
	case bool:
		if t {
			return "true"
		}
		return "false"
	case float64:
		if t == math.Trunc(t) && math.Abs(t) < 1e15 {
			return fmt.Sprintf("%d", int64(t))
		}
		return fmt.Sprintf("%v", t)
	case string:
		return t
	default:
		return fmt.Sprintf("%v", t)
	}
}

func neutralize(text string, allow ...[]interface{}) string {
	allowed := map[string]bool{}
	if len(allow) > 0 {
		for _, v := range allow[0] {
			allowed[toText(v)] = true
		}
	}
	if !allowed["everyone"] {
		text = strings.ReplaceAll(text, "@everyone", "@ everyone")
	}
	if !allowed["here"] && !allowed["everyone"] {
		text = strings.ReplaceAll(text, "@here", "@ here")
	}
	return text
}

func truthy(v interface{}) bool {
	switch t := v.(type) {
	case nil:
		return false
	case bool:
		return t
	case float64:
		return t != 0
	case string:
		return t != ""
	default:
		return true
	}
}

func asFloat(v interface{}) float64 {
	if f, ok := v.(float64); ok {
		return f
	}
	return 0
}

func suggestion(name string, candidates []string) string {
	dist := func(a, b string) int {
		ra, rb := []rune(a), []rune(b)
		dp := make([][]int, len(ra)+1)
		for i := range dp {
			dp[i] = make([]int, len(rb)+1)
			dp[i][0] = i
		}
		for j := range dp[0] {
			dp[0][j] = j
		}
		for i := 1; i <= len(ra); i++ {
			for j := 1; j <= len(rb); j++ {
				cost := 1
				if ra[i-1] == rb[j-1] {
					cost = 0
				}
				dp[i][j] = min3(dp[i-1][j]+1, dp[i][j-1]+1,
					dp[i-1][j-1]+cost)
			}
		}
		return dp[len(ra)][len(rb)]
	}
	seen := map[string]bool{}
	var close []string
	for _, c := range candidates {
		if seen[c] {
			continue
		}
		seen[c] = true
		limit := len([]rune(name)) / 3
		if limit < 1 {
			limit = 1
		}
		if dist(name, c) <= limit {
			close = append(close, c)
		}
	}
	if len(close) == 1 {
		return "もしかして " + close[0] + " ですか。"
	}
	return ""
}

func min3(a, b, c int) int {
	m := a
	if b < m {
		m = b
	}
	if c < m {
		m = c
	}
	return m
}

func str(m map[string]interface{}, key string) string {
	if v, ok := m[key].(string); ok {
		return v
	}
	return ""
}

func list(m map[string]interface{}, key string) []interface{} {
	if v, ok := m[key].([]interface{}); ok {
		return v
	}
	return nil
}

func obj(v interface{}) map[string]interface{} {
	if m, ok := v.(map[string]interface{}); ok {
		return m
	}
	return nil
}

func (vm *VM) storeFor(scopeName string,
	context map[string]interface{},
	memberID, guildID interface{}) (map[string]interface{}, error) {
	var decl map[string]interface{}
	for _, st := range vm.ir.Stores {
		if str(st, "scope") == scopeName {
			decl = st
		}
	}
	if decl == nil {
		return nil, fmt.Errorf(
			"%s のstoreが宣言されていません。"+
				"store %s { ... } を追加してください。",
			scopeName, scopeName)
	}
	gid := "dry-run-guild"
	if guildID != nil {
		gid = toText(guildID)
	} else if g := obj(context["guild"]); g != nil && g["id"] != nil {
		gid = toText(g["id"])
	}
	mid := "dry-run-member"
	if memberID != nil {
		mid = toText(memberID)
	} else if m := obj(context["member"]); m != nil && m["id"] != nil {
		mid = toText(m["id"])
	}
	key := "global"
	if scopeName == "guild" {
		key = "guild:" + gid
	} else if scopeName != "global" {
		key = "member:" + gid + ":" + mid
	}
	bucket := obj(vm.storeData[key])
	if bucket == nil {
		bucket = map[string]interface{}{}
		vm.storeData[key] = bucket
	}
	for _, fv := range list(decl, "fields") {
		f := obj(fv)
		if _, exists := bucket[str(f, "name")]; !exists {
			if f["has_default"] == true {
				bucket[str(f, "name")] = f["default"]
			} else {
				bucket[str(f, "name")] = nil
			}
		}
	}
	return bucket, nil
}

func (vm *VM) scope(
	context map[string]interface{}) (map[string]interface{}, error) {
	scope := map[string]interface{}{}
	for k, v := range context {
		scope[k] = v
	}
	scope["__context__"] = context
	for _, st := range vm.ir.Stores {
		bucket, err := vm.storeFor(str(st, "scope"), context,
			nil, nil)
		if err != nil {
			return nil, err
		}
		scope[str(st, "scope")+"_store"] = bucket
	}
	return scope, nil
}

func (vm *VM) saveStore() {
	if vm.storePath == "" {
		return
	}
	data, err := json.Marshal(vm.storeData)
	if err == nil {
		_ = os.WriteFile(vm.storePath, data, 0o600)
	}
}

func (vm *VM) runBody(body []interface{},
	scope map[string]interface{}) error {
	for _, sv := range body {
		if err := vm.stmt(obj(sv), scope); err != nil {
			if f, ok := err.(*flow); ok && f.kind == "stop" {
				return nil
			}
			return err
		}
	}
	return nil
}

func (vm *VM) applyAssign(current, value interface{},
	op string) (interface{}, error) {
	if op == "=" || op == "" {
		return value, nil
	}
	base := current
	if base == nil {
		base = float64(0)
	}
	switch op {
	case "+=":
		if bs, ok := base.(string); ok {
			return bs + toText(value), nil
		}
		return asFloat(base) + asFloat(value), nil
	case "-=":
		return asFloat(base) - asFloat(value), nil
	case "*=":
		return asFloat(base) * asFloat(value), nil
	case "/=":
		return asFloat(base) / asFloat(value), nil
	}
	return nil, fmt.Errorf("代入演算子に対応していません: %s", op)
}


func (vm *VM) histories() map[string]interface{} {
	h := obj(vm.storeData["__histories__"])
	if h == nil {
		h = map[string]interface{}{}
		vm.storeData["__histories__"] = h
	}
	return h
}

func (vm *VM) pendingReminders() []interface{} {
	if v, ok := vm.storeData["__reminders__"].([]interface{}); ok {
		return v
	}
	v := []interface{}{}
	vm.storeData["__reminders__"] = v
	return v
}

func (vm *VM) setPendingReminders(v []interface{}) {
	vm.storeData["__reminders__"] = v
}

func (vm *VM) payload(raw interface{},
	scope map[string]interface{}) (map[string]interface{}, error) {
	payload := obj(raw)
	if payload == nil {
		return nil, nil
	}
	allow := list(payload, "allow_mentions")
	var embeds []interface{}
	for _, ev := range list(payload, "embeds") {
		embed := obj(ev)
		item := map[string]interface{}{}
		for _, iv := range list(embed, "items") {
			parts, _ := iv.([]interface{})
			if len(parts) < 2 {
				continue
			}
			v, err := vm.expr(obj(parts[1]), scope)
			if err != nil {
				return nil, err
			}
			if text, ok := v.(string); ok {
				v = neutralize(text, allow)
			}
			item[toText(parts[0])] = v
		}
		var fields []interface{}
		for _, fv := range list(embed, "fields") {
			f := obj(fv)
			name, err := vm.expr(obj(f["name"]), scope)
			if err != nil {
				return nil, err
			}
			value, err := vm.expr(obj(f["value"]), scope)
			if err != nil {
				return nil, err
			}
			fields = append(fields, map[string]interface{}{
				"name": neutralize(toText(name), allow),
				"value": neutralize(toText(value), allow),
				"inline": f["inline"] == true})
		}
		if fields == nil {
			fields = []interface{}{}
		}
		item["fields"] = fields
		embeds = append(embeds, item)
	}
	if embeds == nil {
		embeds = []interface{}{}
	}
	var buttons []interface{}
	for _, bv := range list(payload, "buttons") {
		b := obj(bv)
		label, err := vm.expr(obj(b["label"]), scope)
		if err != nil {
			return nil, err
		}
		var url, emoji interface{}
		if b["url"] != nil {
			url, err = vm.expr(obj(b["url"]), scope)
			if err != nil {
				return nil, err
			}
		}
		if b["emoji"] != nil {
			emoji, err = vm.expr(obj(b["emoji"]), scope)
			if err != nil {
				return nil, err
			}
		}
		style := str(b, "style")
		if style == "" {
			style = "primary"
		}
		buttons = append(buttons, map[string]interface{}{
			"id": str(b, "id"),
			"label": neutralize(toText(label), allow),
			"style": style, "url": url, "emoji": emoji,
			"disabled": b["disabled"] == true,
			"persistent": b["persistent"] == true})
	}
	if buttons == nil {
		buttons = []interface{}{}
	}
	var content interface{}
	if payload["content"] != nil {
		v, err := vm.expr(obj(payload["content"]), scope)
		if err != nil {
			return nil, err
		}
		content = neutralize(toText(v), allow)
	}
	var targets []interface{}
	for _, tv := range list(payload, "allow_targets") {
		v, err := vm.expr(obj(tv), scope)
		if err != nil {
			return nil, err
		}
		targets = append(targets, v)
	}
	if targets == nil {
		targets = []interface{}{}
	}
	if allow == nil {
		allow = []interface{}{}
	}
	return map[string]interface{}{
		"content": content, "embeds": embeds, "buttons": buttons,
		"timeout": payload["timeout"],
		"owner_only": payload["owner_only"] == true,
		"allow_mentions": allow, "allow_targets": targets}, nil
}

func (vm *VM) messageAction(kind string,
	stmt map[string]interface{},
	scope map[string]interface{}) (map[string]interface{}, error) {
	payload, err := vm.payload(stmt["payload"], scope)
	if err != nil {
		return nil, err
	}
	text := ""
	if payload != nil && payload["content"] != nil {
		text = toText(payload["content"])
	} else if stmt["value"] != nil {
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return nil, err
		}
		var allow []interface{}
		if payload != nil {
			allow, _ = payload["allow_mentions"].([]interface{})
		}
		text = neutralize(toText(v), allow)
	}
	action := map[string]interface{}{"kind": kind, "text": text}
	if payload != nil {
		action["payload"] = payload
		action["embeds"] = payload["embeds"]
		action["buttons"] = payload["buttons"]
	}
	return action, nil
}

func (vm *VM) stmt(stmt map[string]interface{},
	scope map[string]interface{}) error {
	vm.steps++
	if vm.steps > maxSteps {
		return fmt.Errorf(
			"実行が長すぎるため止めました（命令数上限 %d）。"+
				"ループの条件を確認してください。", maxSteps)
	}
	op := str(stmt, "op")
	switch op {
	case "reply", "update", "followup":
		action, err := vm.messageAction(op, stmt, scope)
		if err != nil {
			return err
		}
		action["ephemeral"] = stmt["ephemeral"] == true
		vm.actions = append(vm.actions, action)
	case "remind":
		var args []interface{}
		for _, av := range list(stmt, "args") {
			v, err := vm.expr(obj(av), scope)
			if err != nil {
				return err
			}
			args = append(args, v)
		}
		if args == nil {
			args = []interface{}{}
		}
		var delay, atText interface{}
		if stmt["delay_seconds"] != nil {
			v, err := vm.expr(obj(stmt["delay_seconds"]), scope)
			if err != nil {
				return err
			}
			delay = v
		}
		if stmt["at_text"] != nil {
			v, err := vm.expr(obj(stmt["at_text"]), scope)
			if err != nil {
				return err
			}
			atText = v
		}
		pending := vm.pendingReminders()
		record := map[string]interface{}{
			"id": fmt.Sprintf("%d", len(pending)+1),
			"name": str(stmt, "name"), "args": args,
			"delay_seconds": delay, "at_text": atText}
		vm.setPendingReminders(append(pending, record))
		action := map[string]interface{}{"kind": "remind"}
		for k, v := range record {
			action[k] = v
		}
		vm.actions = append(vm.actions, action)
	case "log":
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return err
		}
		level := str(stmt, "level")
		if level == "" {
			level = "info"
		}
		vm.actions = append(vm.actions, map[string]interface{}{
			"kind": "log", "text": toText(v), "level": level})
	case "send":
		channel, err := vm.expr(obj(stmt["channel"]), scope)
		if err != nil {
			return err
		}
		action, err := vm.messageAction("send", stmt, scope)
		if err != nil {
			return err
		}
		label := toText(channel)
		if cm := obj(channel); cm != nil {
			if cm["id"] != nil {
				label = toText(cm["id"])
			} else {
				label = toText(cm["name"])
			}
		}
		action["channel"] = label
		vm.actions = append(vm.actions, action)
	case "show_modal":
		var modal map[string]interface{}
		var ids []string
		for _, m := range vm.ir.Modals {
			ids = append(ids, str(m, "id"))
			if str(m, "id") == str(stmt, "modal") {
				modal = m
			}
		}
		if modal == nil {
			return fmt.Errorf("モーダルがありません: %s。%s",
				str(stmt, "modal"),
				suggestion(str(stmt, "modal"), ids))
		}
		var defaults interface{}
		if stmt["defaults"] != nil {
			v, err := vm.expr(obj(stmt["defaults"]), scope)
			if err != nil {
				return err
			}
			defaults = v
		}
		vm.actions = append(vm.actions, map[string]interface{}{
			"kind": "show_modal", "modal": str(stmt, "modal"),
			"title": str(modal, "title"),
			"fields": modal["fields"], "defaults": defaults})
	case "defer":
		vm.actions = append(vm.actions, map[string]interface{}{
			"kind": "defer",
			"ephemeral": stmt["ephemeral"] == true,
			"thinking":  stmt["thinking"] == true})
	case "disable_components":
		vm.actions = append(vm.actions,
			map[string]interface{}{"kind": "disable_components"})
	case "if":
		cond, err := vm.expr(obj(stmt["condition"]), scope)
		if err != nil {
			return err
		}
		branch := list(stmt, "else")
		if truthy(cond) {
			branch = list(stmt, "then")
		}
		for _, sv := range branch {
			if err := vm.stmt(obj(sv), scope); err != nil {
				return err
			}
		}
	case "let", "assign":
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return err
		}
		if op == "assign" {
			v, err = vm.applyAssign(scope[str(stmt, "name")], v,
				str(stmt, "assign_op"))
			if err != nil {
				return err
			}
		}
		scope[str(stmt, "name")] = v
	case "assign_property":
		targetV, err := vm.expr(obj(stmt["target"]), scope)
		if err != nil {
			return err
		}
		target := obj(targetV)
		if target == nil {
			return fmt.Errorf(
				"保存先が見つかりません。storeの項目へ代入してください。")
		}
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return err
		}
		nv, err := vm.applyAssign(target[str(stmt, "name")], v,
			str(stmt, "assign_op"))
		if err != nil {
			return err
		}
		target[str(stmt, "name")] = nv
	case "reset":
		targetExpr := obj(stmt["target"])
		targetV, err := vm.expr(obj(targetExpr["target"]), scope)
		if err != nil {
			return err
		}
		var fallback interface{}
		for _, st := range vm.ir.Stores {
			for _, fv := range list(st, "fields") {
				f := obj(fv)
				if str(f, "name") == str(targetExpr, "name") &&
					f["has_default"] == true {
					fallback = f["default"]
				}
			}
		}
		if target := obj(targetV); target != nil {
			target[str(targetExpr, "name")] = fallback
		}
	case "stop":
		return &flow{kind: "stop"}
	case "break":
		return &flow{kind: "break"}
	case "continue":
		return &flow{kind: "continue"}
	case "return":
		var v interface{}
		if stmt["value"] != nil {
			var err error
			v, err = vm.expr(obj(stmt["value"]), scope)
			if err != nil {
				return err
			}
		}
		return &flow{kind: "return", value: v}
	case "throw":
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return err
		}
		return &flow{kind: "throw", value: v}
	case "try":
		err := func() error {
			for _, sv := range list(stmt, "body") {
				if e := vm.stmt(obj(sv), scope); e != nil {
					return e
				}
			}
			return nil
		}()
		if err != nil {
			if f, ok := err.(*flow); ok && f.kind != "throw" {
				return err
			}
			if stmt["has_catch"] != true {
				return err
			}
			if name := str(stmt, "catch_name"); name != "" {
				if f, ok := err.(*flow); ok {
					scope[name] = f.value
				} else {
					scope[name] = err.Error()
				}
			}
			for _, sv := range list(stmt, "catch_body") {
				if e := vm.stmt(obj(sv), scope); e != nil {
					return e
				}
			}
		}
		for _, sv := range list(stmt, "finally_body") {
			if e := vm.stmt(obj(sv), scope); e != nil {
				return e
			}
		}
	case "for":
		iterable, err := vm.expr(obj(stmt["iterable"]), scope)
		if err != nil {
			return err
		}
		type entry struct {
			key, value interface{}
		}
		var entries []entry
		if arr, ok := iterable.([]interface{}); ok {
			for _, item := range arr {
				entries = append(entries, entry{item, nil})
			}
		} else if m := obj(iterable); m != nil {
			keys := make([]string, 0, len(m))
			for k := range m {
				keys = append(keys, k)
			}
			sort.Strings(keys)
			for _, k := range keys {
				entries = append(entries, entry{k, m[k]})
			}
		}
		for _, e := range entries {
			scope[str(stmt, "name")] = e.key
			if vn := str(stmt, "value_name"); vn != "" {
				scope[vn] = e.value
			}
			stop := false
			for _, sv := range list(stmt, "body") {
				if err := vm.stmt(obj(sv), scope); err != nil {
					if f, ok := err.(*flow); ok &&
						f.kind == "break" {
						stop = true
						break
					} else if ok && f.kind == "continue" {
						break
					}
					return err
				}
			}
			if stop {
				break
			}
		}
	case "while":
		for {
			cond, err := vm.expr(obj(stmt["condition"]), scope)
			if err != nil {
				return err
			}
			if !truthy(cond) {
				break
			}
			stop := false
			for _, sv := range list(stmt, "body") {
				if err := vm.stmt(obj(sv), scope); err != nil {
					if f, ok := err.(*flow); ok &&
						f.kind == "break" {
						stop = true
						break
					} else if ok && f.kind == "continue" {
						break
					}
					return err
				}
			}
			if stop {
				break
			}
		}
	case "expr":
		_, err := vm.expr(obj(stmt["value"]), scope)
		return err
	default:
		return fmt.Errorf("中間表現の命令に対応していません: %s", op)
	}
	return nil
}

func (vm *VM) expr(expr map[string]interface{},
	scope map[string]interface{}) (interface{}, error) {
	kind := str(expr, "kind")
	switch kind {
	case "literal":
		return expr["value"], nil
	case "template":
		var b strings.Builder
		for _, part := range list(expr, "parts") {
			if s, ok := part.(string); ok {
				b.WriteString(s)
			} else {
				v, err := vm.expr(obj(part), scope)
				if err != nil {
					return nil, err
				}
				b.WriteString(toText(v))
			}
		}
		return b.String(), nil
	case "var":
		v, ok := scope[str(expr, "name")]
		if !ok {
			var names []string
			for k := range scope {
				if !strings.HasPrefix(k, "__") {
					names = append(names, k)
				}
			}
			return nil, fmt.Errorf("知らない名前です: %s。%s",
				str(expr, "name"),
				suggestion(str(expr, "name"), names))
		}
		return v, nil
	case "record":
		out := map[string]interface{}{}
		for _, item := range list(expr, "items") {
			pair, _ := item.([]interface{})
			if len(pair) == 2 {
				v, err := vm.expr(obj(pair[1]), scope)
				if err != nil {
					return nil, err
				}
				out[toText(pair[0])] = v
			}
		}
		return out, nil
	case "method":
		var args []interface{}
		for _, av := range list(expr, "args") {
			v, err := vm.expr(obj(av), scope)
			if err != nil {
				return nil, err
			}
			args = append(args, v)
		}
		label := str(expr, "name")
		if len(args) > 0 {
			label = toText(args[0])
		}
		return map[string]interface{}{
			"id": label, "name": label,
			"kind": str(expr, "name")}, nil
	case "property":
		target, err := vm.expr(obj(expr["target"]), scope)
		if err != nil {
			return nil, err
		}
		if m := obj(target); m != nil {
			return m[str(expr, "name")], nil
		}
		return nil, nil
	case "unary":
		v, err := vm.expr(obj(expr["operand"]), scope)
		if err != nil {
			return nil, err
		}
		switch str(expr, "op") {
		case "not":
			return !truthy(v), nil
		case "exists":
			return v != nil, nil
		default:
			return -asFloat(v), nil
		}
	case "list":
		var out []interface{}
		for _, item := range list(expr, "items") {
			v, err := vm.expr(obj(item), scope)
			if err != nil {
				return nil, err
			}
			out = append(out, v)
		}
		if out == nil {
			out = []interface{}{}
		}
		return out, nil
	case "index":
		target, err := vm.expr(obj(expr["target"]), scope)
		if err != nil {
			return nil, err
		}
		index, err := vm.expr(obj(expr["index"]), scope)
		if err != nil {
			return nil, err
		}
		if arr, ok := target.([]interface{}); ok {
			i := int(asFloat(index))
			if i < 0 || i >= len(arr) {
				return nil, fmt.Errorf("範囲外です: %d", i)
			}
			return arr[i], nil
		}
		if m := obj(target); m != nil {
			return m[toText(index)], nil
		}
		return nil, nil
	case "binary":
		return vm.binary(expr, scope)
	case "call":
		return vm.call(expr, scope)
	}
	return nil, fmt.Errorf("中間表現の式に対応していません: %s", kind)
}

func contains(left, right interface{}) bool {
	if s, ok := left.(string); ok {
		return strings.Contains(s, toText(right))
	}
	if arr, ok := left.([]interface{}); ok {
		for _, item := range arr {
			if item == right {
				return true
			}
		}
	}
	return false
}

func (vm *VM) binary(expr map[string]interface{},
	scope map[string]interface{}) (interface{}, error) {
	op := str(expr, "op")
	left, err := vm.expr(obj(expr["left"]), scope)
	if err != nil {
		return nil, err
	}
	if op == "and" && !truthy(left) {
		return false, nil
	}
	if op == "or" && truthy(left) {
		return true, nil
	}
	right, err := vm.expr(obj(expr["right"]), scope)
	if err != nil {
		return nil, err
	}
	switch op {
	case "and", "or":
		return truthy(right), nil
	case "==":
		return left == right, nil
	case "!=":
		return left != right, nil
	case "<":
		return asFloat(left) < asFloat(right), nil
	case "<=":
		return asFloat(left) <= asFloat(right), nil
	case ">":
		return asFloat(left) > asFloat(right), nil
	case ">=":
		return asFloat(left) >= asFloat(right), nil
	case "+":
		if ls, ok := left.(string); ok {
			return ls + toText(right), nil
		}
		if rs, ok := right.(string); ok {
			return toText(left) + rs, nil
		}
		return asFloat(left) + asFloat(right), nil
	case "-":
		return asFloat(left) - asFloat(right), nil
	case "*":
		return asFloat(left) * asFloat(right), nil
	case "/":
		return asFloat(left) / asFloat(right), nil
	case "%":
		return math.Mod(asFloat(left), asFloat(right)), nil
	case "contains":
		return contains(left, right), nil
	case "in":
		return contains(right, left), nil
	}
	return nil, fmt.Errorf("中間表現の演算子に対応していません: %s", op)
}

func (vm *VM) call(expr map[string]interface{},
	scope map[string]interface{}) (interface{}, error) {
	name := str(expr, "name")
	var args []interface{}
	for _, av := range list(expr, "args") {
		v, err := vm.expr(obj(av), scope)
		if err != nil {
			return nil, err
		}
		args = append(args, v)
	}
	switch {
	case name == "append" && len(args) == 2:
		if arr, ok := args[0].([]interface{}); ok {
			_ = append(arr, args[1])
		}
		return nil, nil
	case (name == "len" || name == "count") && len(args) == 1:
		switch t := args[0].(type) {
		case string:
			return float64(len([]rune(t))), nil
		case []interface{}:
			return float64(len(t)), nil
		case map[string]interface{}:
			return float64(len(t)), nil
		}
		return float64(0), nil
	case (name == "member_store_for" ||
		name == "guild_store_for") && len(args) == 1:
		var tid interface{}
		if m := obj(args[0]); m != nil {
			tid = m["id"]
		} else {
			tid = args[0]
		}
		context := obj(scope["__context__"])
		if name == "member_store_for" {
			return vm.storeFor("member", context, tid, nil)
		}
		return vm.storeFor("guild", context, nil, tid)
	case name == "text" && len(args) == 1:
		return toText(args[0]), nil
	case name == "number" && len(args) == 1:
		return asFloat(args[0]), nil
	case name == "integer" && len(args) == 1:
		return math.Trunc(asFloat(args[0])), nil
	}

	case name == "append_record" && len(args) == 3:
		historyName := toText(args[0])
		var decl map[string]interface{}
		for _, h := range vm.ir.Histories {
			if str(h, "name") == historyName {
				decl = h
			}
		}
		if decl == nil {
			return nil, fmt.Errorf(
				"履歴 %s が宣言されていません。", historyName)
		}
		histories := vm.histories()
		entries, _ := histories[historyName].([]interface{})
		var memberID interface{}
		if m := obj(args[1]); m != nil {
			memberID = m["id"]
		} else {
			memberID = args[1]
		}
		entries = append(entries, map[string]interface{}{
			"member_id": memberID, "record": args[2]})
		limit := int(asFloat(decl["limit"]))
		if limit <= 0 {
			limit = 10000
		}
		if len(entries) > limit {
			entries = entries[len(entries)-limit:]
		}
		histories[historyName] = entries
		return nil, nil
	case (name == "recent_records" || name == "count_records") &&
		len(args) >= 1:
		historyName := toText(args[0])
		var member interface{}
		if len(args) > 2 {
			member = args[2]
		}
		if name == "count_records" && len(args) == 2 {
			member = args[1]
		}
		var memberID interface{}
		if m := obj(member); m != nil {
			memberID = m["id"]
		} else {
			memberID = member
		}
		var entries []interface{}
		all, _ := vm.histories()[historyName].([]interface{})
		for _, ev := range all {
			e := obj(ev)
			if member == nil || e["member_id"] == memberID {
				entries = append(entries, e)
			}
		}
		if name == "count_records" {
			return float64(len(entries)), nil
		}
		limit := 20
		if len(args) > 1 {
			limit = int(asFloat(args[1]))
		}
		if len(entries) > limit {
			entries = entries[len(entries)-limit:]
		}
		var records []interface{}
		for i := len(entries) - 1; i >= 0; i-- {
			records = append(records, obj(entries[i])["record"])
		}
		if records == nil {
			records = []interface{}{}
		}
		return records, nil
	case name == "reminder_count" && len(args) == 0:
		return float64(len(vm.pendingReminders())), nil
	case name == "schedule_reminder" && len(args) >= 2:
		var decl map[string]interface{}
		for _, r := range vm.ir.Reminders {
			if str(r, "name") == toText(args[0]) {
				decl = r
			}
		}
		if decl == nil {
			return nil, fmt.Errorf(
				"reminder %s が宣言されていません。", toText(args[0]))
		}
		values := obj(nil)
		if len(args) > 2 {
			values = obj(args[2])
		}
		var params []interface{}
		for _, pv := range list(decl, "params") {
			if values != nil {
				params = append(params, values[toText(pv)])
			} else {
				params = append(params, nil)
			}
		}
		if params == nil {
			params = []interface{}{}
		}
		pending := vm.pendingReminders()
		record := map[string]interface{}{
			"id": fmt.Sprintf("%d", len(pending)+1),
			"name": toText(args[0]), "args": params,
			"delay_seconds": args[1], "at_text": nil}
		vm.setPendingReminders(append(pending, record))
		return record["id"], nil
	case name == "cancel_reminder" && len(args) == 1:
		pending := vm.pendingReminders()
		var kept []interface{}
		for _, rv := range pending {
			if str(obj(rv), "id") != toText(args[0]) {
				kept = append(kept, rv)
			}
		}
		if kept == nil {
			kept = []interface{}{}
		}
		vm.setPendingReminders(kept)
		return len(kept) != len(pending), nil
	case name == "list_reminders" && len(args) == 0:
		return vm.pendingReminders(), nil
	if fn, ok := vm.functions[name]; ok {
		inner := map[string]interface{}{}
		for k, v := range scope {
			inner[k] = v
		}
		params := list(fn, "params")
		for i, pv := range params {
			if i < len(args) {
				inner[toText(pv)] = args[i]
			}
		}
		for _, sv := range list(fn, "body") {
			if err := vm.stmt(obj(sv), inner); err != nil {
				if f, ok := err.(*flow); ok &&
					f.kind == "return" {
					return f.value, nil
				}
				if f, ok := err.(*flow); ok &&
					f.kind == "stop" {
					return nil, nil
				}
				return nil, err
			}
		}
		return nil, nil
	}
	known := []string{"append", "len", "count", "text",
		"number", "integer", "member_store_for",
		"guild_store_for", "append_record", "recent_records",
		"count_records", "reminder_count", "schedule_reminder",
		"cancel_reminder", "list_reminders"}
	for fnName := range vm.functions {
		known = append(known, fnName)
	}
	return nil, fmt.Errorf(
		"中間表現の組み込みに対応していません: %s。%s"+
			"Python版ではそのまま実行できます。",
		name, suggestion(name, known))
}

func (vm *VM) runHandler(event string,
	context map[string]interface{}, targetID string) error {
	for _, h := range vm.ir.Handlers {
		if str(h, "event") != event {
			continue
		}
		if targetID != "" && str(h, "target_id") != targetID {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		if err := vm.runBody(list(h, "body"), scope); err != nil {
			return err
		}
	}
	vm.saveStore()
	return nil
}

func (vm *VM) runCommand(name string,
	options, context map[string]interface{}) error {
	var names []string
	for _, cmd := range vm.ir.Commands {
		var path []string
		for _, pv := range list(cmd, "path") {
			path = append(path, toText(pv))
		}
		if len(path) == 0 {
			path = []string{str(cmd, "name")}
		}
		qualified := strings.Join(path, " ")
		names = append(names, qualified)
		if qualified != name && str(cmd, "name") != name {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		for _, ov := range list(cmd, "options") {
			o := obj(ov)
			if v, ok := options[str(o, "name")]; ok {
				scope[str(o, "name")] = v
			} else if o["has_default"] == true {
				scope[str(o, "name")] = o["default"]
			}
		}
		if err := vm.runBody(list(cmd, "body"), scope); err != nil {
			return err
		}
		vm.saveStore()
		return nil
	}
	return fmt.Errorf("コマンドがありません: %s。%s",
		name, suggestion(name, names))
}

func (vm *VM) runSchedule(name string,
	context map[string]interface{}) error {
	var names []string
	for _, sc := range vm.ir.Schedules {
		names = append(names, str(sc, "name"))
		if str(sc, "name") != name {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		if err := vm.runBody(list(sc, "body"), scope); err != nil {
			return err
		}
		vm.saveStore()
		return nil
	}
	return fmt.Errorf("scheduleがありません: %s。%s",
		name, suggestion(name, names))
}


func (vm *VM) runContextMenu(name, kind string,
	context map[string]interface{}) error {
	var names []string
	for _, cmd := range vm.ir.ContextMenus {
		names = append(names, str(cmd, "name"))
		if str(cmd, "name") != name ||
			(kind != "" && str(cmd, "kind") != kind) {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		if err := vm.runBody(list(cmd, "body"), scope); err != nil {
			return err
		}
		vm.saveStore()
		return nil
	}
	return fmt.Errorf("コンテキストメニューがありません: %s。%s",
		name, suggestion(name, names))
}

func (vm *VM) runPrefixCommand(name string,
	options, context map[string]interface{}) error {
	var names []string
	for _, cmd := range vm.ir.PrefixCommands {
		names = append(names, str(cmd, "name"))
		matched := str(cmd, "name") == name
		for _, av := range list(cmd, "aliases") {
			names = append(names, toText(av))
			if toText(av) == name {
				matched = true
			}
		}
		if !matched {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		for _, ov := range list(cmd, "options") {
			o := obj(ov)
			if v, ok := options[str(o, "name")]; ok {
				scope[str(o, "name")] = v
			} else if o["has_default"] == true {
				scope[str(o, "name")] = o["default"]
			}
		}
		if err := vm.runBody(list(cmd, "body"), scope); err != nil {
			return err
		}
		vm.saveStore()
		return nil
	}
	return fmt.Errorf(
		"プレフィックスコマンドがありません: %s。%s",
		name, suggestion(name, names))
}

func (vm *VM) runReminder(name string, args []interface{},
	context map[string]interface{}) error {
	var names []string
	for _, decl := range vm.ir.Reminders {
		names = append(names, str(decl, "name"))
		if str(decl, "name") != name {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		for i, pv := range list(decl, "params") {
			if i < len(args) {
				scope[toText(pv)] = args[i]
			}
		}
		if err := vm.runBody(list(decl, "body"), scope); err != nil {
			return err
		}
		vm.saveStore()
		return nil
	}
	return fmt.Errorf("reminderがありません: %s。%s",
		name, suggestion(name, names))
}

func main() {
	if len(os.Args) < 2 {
		fmt.Fprintln(os.Stderr, "使い方: saba-vm bot.ir.json --dry-run")
		os.Exit(2)
	}
	data, err := os.ReadFile(os.Args[1])
	if err != nil {
		fmt.Fprintln(os.Stderr, "エラー:", err)
		os.Exit(1)
	}
	var ir IR
	if err := json.Unmarshal(data, &ir); err != nil {
		fmt.Fprintln(os.Stderr, "エラー: 中間表現を読めません:", err)
		os.Exit(1)
	}
	if ir.Format != "sabalang-ir" {
		fmt.Fprintln(os.Stderr,
			"エラー: 中間表現の形式が違います:", ir.Format)
		os.Exit(1)
	}
	if ir.Version != 1 && ir.Version != 2 && ir.Version != 3 {
		fmt.Fprintln(os.Stderr,
			"エラー: 中間表現の版に対応していません:", ir.Version,
			"（対応: 1, 2, 3）。saba compile で作り直してください。")
		os.Exit(1)
	}
	vm := &VM{ir: &ir,
		functions: map[string]map[string]interface{}{},
		storeData: map[string]interface{}{},
		storePath: os.Getenv("SABA_IR_STORE_PATH")}
	for _, fn := range ir.Functions {
		vm.functions[str(fn, "name")] = fn
	}
	if vm.storePath != "" {
		if raw, err := os.ReadFile(vm.storePath); err == nil {
			if err := json.Unmarshal(raw, &vm.storeData); err != nil {
				fmt.Fprintln(os.Stderr,
					"エラー: storeの保存ファイルを読めません。"+
						"壊れている場合は退避してから再実行してください。")
				os.Exit(1)
			}
		}
	}
	dryRun := false
	for _, arg := range os.Args[2:] {
		if arg == "--dry-run" {
			dryRun = true
		}
	}
	if !dryRun {
		fmt.Fprintf(os.Stderr,
			"bot: %s（ハンドラ %d 件、コマンド %d 件）\n"+
				"discordgo接続は未実装です。Node.js実行系かPython版で実接続してください。"+
				"--dry-run で動作確認してください。\n",
			str(ir.Bot, "name"), len(ir.Handlers), len(ir.Commands))
		return
	}
	ctx := map[string]interface{}{
		"bot":    map[string]interface{}{"ping": float64(0), "uptime": float64(0)},
		"guild":  map[string]interface{}{"id": "dry-run-guild"},
		"member": map[string]interface{}{"id": "dry-run-member", "mention": "@テスト"},
		"author": map[string]interface{}{"id": "dry-run-member", "mention": "@テスト"},
		"message": map[string]interface{}{
			"content": "おはよう",
			"author":  map[string]interface{}{"bot": false}},
		"channel": map[string]interface{}{"id": "dry-run-channel"},
		"target": map[string]interface{}{
			"id": "dry-run-target", "name": "テスト",
			"display_name": "テスト", "content": "引用元"},
	}
	fail := func(err error) {
		if err != nil {
			fmt.Fprintln(os.Stderr, "エラー:", err)
			os.Exit(1)
		}
	}
	fail(vm.runHandler("ready", ctx, ""))
	fail(vm.runHandler("message", ctx, ""))
	for _, cmd := range ir.Commands {
		options := map[string]interface{}{}
		for _, ov := range list(cmd, "options") {
			o := obj(ov)
			if o["required"] == true {
				options[str(o, "name")] = "テスト"
			}
		}
		var path []string
		for _, pv := range list(cmd, "path") {
			path = append(path, toText(pv))
		}
		if len(path) == 0 {
			path = []string{str(cmd, "name")}
		}
		fail(vm.runCommand(strings.Join(path, " "), options, ctx))
	}
	for _, cmd := range ir.ContextMenus {
		fail(vm.runContextMenu(str(cmd, "name"), str(cmd, "kind"), ctx))
	}
	for _, cmd := range ir.PrefixCommands {
		options := map[string]interface{}{}
		for _, ov := range list(cmd, "options") {
			o := obj(ov)
			if o["required"] == true {
				options[str(o, "name")] = "テスト"
			}
		}
		fail(vm.runPrefixCommand(str(cmd, "name"), options, ctx))
	}
	for _, modal := range ir.Modals {
		values := map[string]interface{}{}
		for k, v := range ctx {
			values[k] = v
		}
		for _, fv := range list(modal, "fields") {
			values[str(obj(fv), "name")] = "テスト"
		}
		fail(vm.runHandler("modal", values, str(modal, "id")))
	}
	for _, sc := range ir.Schedules {
		fail(vm.runSchedule(str(sc, "name"), ctx))
	}
	for _, decl := range ir.Reminders {
		var args []interface{}
		for range list(decl, "params") {
			args = append(args, "テスト")
		}
		fail(vm.runReminder(str(decl, "name"), args, ctx))
	}
	if vm.actions == nil {
		vm.actions = []map[string]interface{}{}
	}
	out, err := json.Marshal(vm.actions)
	fail(err)
	fmt.Println(string(out))
}
