// 🧪 数値の正準表記（実行系間一致）の回帰テスト
package main

import (
	"math"
	"testing"
)

// 🧪 正準表記のベクタ（Python/Rustのテストと同じ値）
func TestCanonicalNumberText(t *testing.T) {
	vectors := []struct {
		value    float64
		expected string
	}{
		{1.0, "1"},
		{math.Copysign(0, -1), "0"},
		{0.5, "0.5"},
		{0.0001, "0.0001"},
		{0.00001, "0.00001"},
		{0.000001, "0.000001"},
		{1e-7, "1e-7"},
		{1.5e-7, "1.5e-7"},
		{-1.5e-7, "-1.5e-7"},
		{123456789.123, "123456789.123"},
		{1e15, "1000000000000000"},
		{1e16, "10000000000000000"},
		{1e20, "100000000000000000000"},
		{1e21, "1e+21"},
		{1.23e21, "1.23e+21"},
		{5e-324, "5e-324"},
		{0.30000000000000004, "0.30000000000000004"},
		{math.NaN(), "NaN"},
		{math.Inf(1), "Infinity"},
		{math.Inf(-1), "-Infinity"},
	}
	for _, vector := range vectors {
		if got := jsNumberText(vector.value); got != vector.expected {
			t.Errorf("jsNumberText(%v) = %q, want %q",
				vector.value, got, vector.expected)
		}
		if got := toText(vector.value); got != vector.expected {
			t.Errorf("toText(%v) = %q, want %q",
				vector.value, got, vector.expected)
		}
	}
}

// 🧪 JSON書き出しは数値だけ正準表記で有限でなければnull
func TestCanonicalJSONValue(t *testing.T) {
	value := newOrdered(
		"rate", 1.0,
		"volume", math.Copysign(0, -1),
		"items", &listValue{items: []interface{}{
			2.0, 1e-7, math.NaN(), math.Inf(1)}},
	)
	out, err := marshalJSONValue(value)
	if err != nil {
		t.Fatalf("JSON化エラー: %v", err)
	}
	expected := `{"rate":1,"volume":0,` +
		`"items":[2,1e-7,null,null]}`
	if string(out) != expected {
		t.Errorf("marshalJSONValue = %s, want %s", out, expected)
	}
	// 💡 import-store保存値も区切りはPython既定で数値は正準表記
	if got := importJSONText(mapValueForImport()); got !=
		`{"score": 2, "tiny": 1e-7}` {
		t.Errorf("importJSONText = %s", got)
	}
}

// 💡 import-storeテスト用の辞書値
func mapValueForImport() interface{} {
	dict := newPyDict()
	dict.set("score", 2.0)
	dict.set("tiny", 1e-7)
	return dict
}
