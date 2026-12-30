// 📌 Components V2レイアウトの評価
// 💡 Python版 runtime._layout / ir_vm._layout と同じ形・検証にする
package main

import (
	"fmt"
	"strconv"
	"strings"
	"unicode/utf8"
)

// 💡 layout内のボタンをruntime._buttonと同じ形にする
func (vm *VM) layoutButton(button map[string]interface{},
	scope map[string]interface{},
	allow []interface{}) (*ordered, error) {
	label, err := vm.textExpr(button["label"], scope, allow)
	if err != nil {
		return nil, err
	}
	url, err := vm.exprOrNil(button["url"], scope)
	if err != nil {
		return nil, err
	}
	emoji, err := vm.exprOrNil(button["emoji"], scope)
	if err != nil {
		return nil, err
	}
	style := str(button, "style")
	if style == "" {
		style = "primary"
	}
	return newOrdered(
		"kind", "button", "id", str(button, "id"),
		"label", label, "style", style,
		"url", url, "emoji", emoji,
		"disabled", button["disabled"] == true,
		"persistent", button["persistent"] == true), nil
}

// 💡 layout内の選択メニューをruntime._selectと同じ形にする
func (vm *VM) layoutSelect(sel map[string]interface{},
	scope map[string]interface{},
	allow []interface{}) (*ordered, error) {
	kind := str(sel, "kind")
	if kind == "" {
		kind = "string"
	}
	options := []interface{}{}
	for _, ov := range list(sel, "options") {
		o := obj(ov)
		value, err := vm.exprOrNil(o["value"], scope)
		if err != nil {
			return nil, err
		}
		label, err := vm.textExpr(o["label"], scope, allow)
		if err != nil {
			return nil, err
		}
		description, err := vm.textExpr(
			o["description"], scope, allow)
		if err != nil {
			return nil, err
		}
		emoji, err := vm.exprOrNil(o["emoji"], scope)
		if err != nil {
			return nil, err
		}
		options = append(options, newOrdered(
			"value", toText(value), "label", label,
			"description", description, "emoji", emoji,
			"default", o["default"] == true))
	}
	defaultValues := []interface{}{}
	if sel["default"] != nil {
		raw, err := vm.expr(obj(sel["default"]), scope)
		if err != nil {
			return nil, err
		}
		if items, ok := listItems(raw); ok {
			defaultValues = append(defaultValues, items...)
		} else {
			defaultValues = append(defaultValues, raw)
		}
		if kind == "string" {
			for i, value := range defaultValues {
				defaultValues[i] = toText(value)
			}
			for _, ov := range options {
				option := ov.(*ordered)
				found := false
				for _, value := range defaultValues {
					if toText(option.get("value")) ==
						toText(value) {
						found = true
					}
				}
				option.set("default", found)
			}
		}
	}
	placeholder, err := vm.textExpr(
		sel["placeholder"], scope, allow)
	if err != nil {
		return nil, err
	}
	channelTypes := list(sel, "channel_types")
	if channelTypes == nil {
		channelTypes = []interface{}{}
	}
	minValues := sel["min_values"]
	if minValues == nil {
		minValues = float64(1)
	}
	maxValues := sel["max_values"]
	if maxValues == nil {
		maxValues = float64(1)
	}
	return newOrdered(
		"kind", "select", "select_kind", kind,
		"id", str(sel, "id"), "placeholder", placeholder,
		"options", options, "channel_types", channelTypes,
		"default_values", defaultValues,
		"min_values", minValues, "max_values", maxValues,
		"disabled", sel["disabled"] == true,
		"persistent", sel["persistent"] == true), nil
}

// 💡 Components V2レイアウトを評価する（無ければnil）
func (vm *VM) layoutEval(raw interface{},
	scope map[string]interface{},
	allow []interface{}) (interface{}, error) {
	layout := obj(raw)
	if layout == nil {
		return nil, nil
	}
	count := 0
	textTotal := 0
	option := func(item map[string]interface{},
		key string) (interface{}, error) {
		options := obj(item["options"])
		if options == nil || options[key] == nil {
			return nil, nil
		}
		return vm.expr(obj(options[key]), scope)
	}
	var walk func(item map[string]interface{}) (interface{}, error)
	walk = func(item map[string]interface{}) (interface{}, error) {
		count++
		kind := str(item, "kind")
		line := int(asFloat(item["line"]))
		switch kind {
		case "container":
			var color interface{}
			rawColor, err := option(item, "color")
			if err != nil {
				return nil, err
			}
			if rawColor != nil {
				text := toText(rawColor)
				if len(text) != 7 || text[0] != '#' {
					return nil, fmt.Errorf(
						"color は #RRGGBB の形で書いてください。")
				}
				value, err := strconv.ParseInt(text[1:], 16, 64)
				if err != nil {
					return nil, fmt.Errorf(
						"color は #RRGGBB の形で書いてください。")
				}
				color = float64(value)
			}
			spoiler, err := option(item, "spoiler")
			if err != nil {
				return nil, err
			}
			children := []interface{}{}
			for _, child := range list(item, "children") {
				evaluated, err := walk(obj(child))
				if err != nil {
					return nil, err
				}
				children = append(children, evaluated)
			}
			return newOrdered(
				"kind", "container", "color", color,
				"spoiler", spoiler == true,
				"children", children), nil
		case "text":
			value, err := vm.textExpr(item["value"], scope, allow)
			if err != nil {
				return nil, err
			}
			text := toText(value)
			textTotal += utf8.RuneCountInString(text)
			if text == "" {
				return nil, fmt.Errorf(
					"layout の text が空です。")
			}
			_ = line
			return newOrdered(
				"kind", "text", "content", text), nil
		case "separator":
			visibleRaw, err := option(item, "visible")
			if err != nil {
				return nil, err
			}
			visible := true
			if visibleRaw != nil {
				visible = visibleRaw == true
			}
			spacingRaw, err := option(item, "spacing")
			if err != nil {
				return nil, err
			}
			spacing := toText(spacingRaw)
			if spacing == "" {
				spacing = "small"
			}
			return newOrdered(
				"kind", "separator", "visible", visible,
				"spacing", spacing), nil
		case "section":
			children := []interface{}{}
			for _, child := range list(item, "children") {
				evaluated, err := walk(obj(child))
				if err != nil {
					return nil, err
				}
				children = append(children, evaluated)
			}
			accessory := obj(item["accessory"])
			var accessoryData interface{}
			if accessory != nil && accessory["button"] != nil {
				count++
				button, err := vm.layoutButton(
					obj(accessory["button"]), scope, allow)
				if err != nil {
					return nil, err
				}
				accessoryData = button
			} else if accessory != nil &&
				accessory["item"] != nil {
				evaluated, err := walk(obj(accessory["item"]))
				if err != nil {
					return nil, err
				}
				accessoryData = evaluated
			} else {
				return nil, fmt.Errorf(
					"section のアクセサリがありません。")
			}
			return newOrdered(
				"kind", "section", "children", children,
				"accessory", accessoryData), nil
		case "thumbnail", "image":
			what := "thumbnail"
			if kind == "image" {
				what = "gallery の image"
			}
			value, err := vm.exprOrNil(item["value"], scope)
			if err != nil {
				return nil, err
			}
			url := toText(value)
			if !(strings.HasPrefix(url, "https://") ||
				strings.HasPrefix(url, "http://") ||
				strings.HasPrefix(url, "attachment://")) ||
				utf8.RuneCountInString(url) > 2048 {
				return nil, fmt.Errorf(
					"%s は https:// か http:// で始まるURLに"+
						"してください。", what)
			}
			var description interface{}
			rawDescription, err := option(item, "description")
			if err != nil {
				return nil, err
			}
			if rawDescription != nil {
				text := neutralize(
					toText(rawDescription), allow)
				if utf8.RuneCountInString(text) > 1024 {
					return nil, fmt.Errorf(
						"%s の description は1024文字以内に"+
							"してください。", kind)
				}
				description = text
			}
			spoiler, err := option(item, "spoiler")
			if err != nil {
				return nil, err
			}
			return newOrdered(
				"kind", kind, "url", url,
				"description", description,
				"spoiler", spoiler == true), nil
		case "gallery":
			children := []interface{}{}
			for _, child := range list(item, "children") {
				evaluated, err := walk(obj(child))
				if err != nil {
					return nil, err
				}
				children = append(children, evaluated)
			}
			return newOrdered(
				"kind", "gallery", "children", children), nil
		case "action_row":
			buttons := []interface{}{}
			for _, bv := range list(item, "buttons") {
				count++
				button, err := vm.layoutButton(
					obj(bv), scope, allow)
				if err != nil {
					return nil, err
				}
				buttons = append(buttons, button)
			}
			selects := []interface{}{}
			for _, sv := range list(item, "selects") {
				count++
				sel, err := vm.layoutSelect(
					obj(sv), scope, allow)
				if err != nil {
					return nil, err
				}
				selects = append(selects, sel)
			}
			return newOrdered(
				"kind", "action_row", "buttons", buttons,
				"selects", selects), nil
		}
		return nil, fmt.Errorf("知らない layout 部品です。")
	}
	items := []interface{}{}
	for _, iv := range list(layout, "items") {
		evaluated, err := walk(obj(iv))
		if err != nil {
			return nil, err
		}
		items = append(items, evaluated)
	}
	if count > 40 {
		return nil, fmt.Errorf("layout の部品は合計40件までです。")
	}
	if textTotal > 4000 {
		return nil, fmt.Errorf(
			"layout の text は合計4000文字以内にしてください。")
	}
	return newOrdered("kind", "layout", "items", items), nil
}
