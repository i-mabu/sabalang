// 📌 純粋組み込み（文字列・数値・レコード・リスト・日時）
// 💡 Node.js実行系のpureBuiltinと意味論・上限・エラー文を
// 💡 そろえる。対応しない名前・引数の数ではnullを返し、
// 💡 呼び出し側がユーザー関数・未知組み込みとして扱う。
// 💡 逃げ道は作らない: ファイル・ネットワーク・プロセス・
// 💡 環境変数へは触れず、結果の大きさにも上限を付ける。
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace SabaLang.CSharpRuntime;

// 📌 純粋組み込みの実装
internal static class PureBuiltins
{
    // 💡 文字列化（他実行系と共通）
    private static string T(Value value)
    {
        return Util.ToText(value);
    }

    // 💡 数値化（JavaScriptのNumberに寄せる）
    private static double N(Value value)
    {
        switch (value.Kind)
        {
            case ValueKind.Number:
                return value.Number;
            case ValueKind.Bool:
                return value.Bool ? 1 : 0;
            case ValueKind.Null:
                return 0;
            case ValueKind.Text:
                string text = value.Text.Trim();
                if (text.Length == 0)
                {
                    return 0;
                }
                double parsed;
                return double.TryParse(text, NumberStyles.Float,
                    CultureInfo.InvariantCulture, out parsed)
                    ? parsed
                    : double.NaN;
            default:
                return double.NaN;
        }
    }

    // 💡 数値の結果（有限でない値はnullとして返す）
    private static Value Num(double number)
    {
        return double.IsFinite(number)
            ? Value.FromNumber(number)
            : Value.Null;
    }

    // 💡 文字列の結果
    private static Value Str(string text)
    {
        return Value.FromText(text);
    }

    // 💡 リストの結果
    private static Value ListOf(IEnumerable<Value> items)
    {
        Value list = Value.NewList();
        list.Items.AddRange(items);
        return list;
    }

    // 💡 四捨五入（0から遠い側へ。Node.js版と同式）
    private static double RoundHalf(double value, int digits)
    {
        double factor = Math.Pow(10, digits);
        double rounded =
            Math.Floor(Math.Abs(value) * factor + 0.5) / factor;
        double signed = value < 0 ? -rounded : rounded;
        return digits <= 0 ? Math.Truncate(signed) : signed;
    }

    // 💡 純粋組み込みを呼ぶ（対応外はnull）
    public static Value? TryCall(string name, List<Value> args)
    {
        return TryCall(name, args, DateTimeOffset.UtcNow,
            "Asia/Tokyo");
    }

    // 💡 現在時刻を注入できる版（dry-run固定時刻用）
    public static Value? TryCall(string name, List<Value> args,
        DateTimeOffset now, string defaultZone)
    {
        switch (name)
        {
            case "trim":
            case "strip":
                return args.Count == 1 ? Str(T(args[0]).Trim()) : null;
            case "lower":
                return args.Count == 1
                    ? Str(T(args[0]).ToLowerInvariant())
                    : null;
            case "upper":
                return args.Count == 1
                    ? Str(T(args[0]).ToUpperInvariant())
                    : null;
            case "title_case":
                return args.Count == 1 ? Str(TitleCase(T(args[0]))) : null;
            case "capitalize":
                if (args.Count != 1)
                {
                    return null;
                }
                string capText = T(args[0]);
                return Str(capText.Length == 0
                    ? ""
                    : char.ToUpperInvariant(capText[0]) +
                        capText.Substring(1).ToLowerInvariant());
            case "reverse_text":
                if (args.Count != 1)
                {
                    return null;
                }
                List<string> runes = new List<string>();
                foreach (Rune rune in T(args[0]).EnumerateRunes())
                {
                    runes.Add(rune.ToString());
                }
                runes.Reverse();
                return Str(string.Join("", runes));
            case "lines":
                return args.Count == 1
                    ? ListOf(Regex.Split(T(args[0]),
                            "\r\n|\r|\n")
                        .Take(10000).Select(Str))
                    : null;
            case "words":
                return args.Count == 1
                    ? ListOf(Regex.Split(T(args[0]), "\\s+")
                        .Where(word => word.Length > 0)
                        .Take(10000).Select(Str))
                    : null;
            case "is_blank":
                return args.Count == 1
                    ? Value.FromBool(T(args[0]).Trim().Length == 0)
                    : null;
            case "starts_with":
                return args.Count == 2
                    ? Value.FromBool(T(args[0]).StartsWith(
                        T(args[1]), StringComparison.Ordinal))
                    : null;
            case "ends_with":
                return args.Count == 2
                    ? Value.FromBool(T(args[0]).EndsWith(
                        T(args[1]), StringComparison.Ordinal))
                    : null;
            case "index_of":
            case "find_text":
                return args.Count == 2
                    ? Num(T(args[0]).IndexOf(T(args[1]),
                        StringComparison.Ordinal))
                    : null;
            case "last_index_of":
                if (args.Count != 2)
                {
                    return null;
                }
                string haystack = T(args[0]);
                string needle = T(args[1]);
                return Num(needle.Length == 0
                    ? haystack.Length
                    : haystack.LastIndexOf(needle,
                        StringComparison.Ordinal));
            case "remove_prefix":
                if (args.Count != 2)
                {
                    return null;
                }
                string prefixText = T(args[0]);
                string prefix = T(args[1]);
                return Str(prefix.Length > 0 &&
                    prefixText.StartsWith(prefix,
                        StringComparison.Ordinal)
                    ? prefixText.Substring(prefix.Length)
                    : prefixText);
            case "remove_suffix":
                if (args.Count != 2)
                {
                    return null;
                }
                string suffixText = T(args[0]);
                string suffix = T(args[1]);
                return Str(suffix.Length > 0 &&
                    suffixText.EndsWith(suffix,
                        StringComparison.Ordinal)
                    ? suffixText.Substring(0,
                        suffixText.Length - suffix.Length)
                    : suffixText);
            case "count_text":
                if (args.Count != 2)
                {
                    return null;
                }
                if (T(args[1]).Length == 0)
                {
                    throw new SabaException(
                        "count_text の2番目が空です。");
                }
                return Num(SplitLiteral(T(args[0]), T(args[1]))
                    .Count - 1);
            case "replace":
                if (args.Count != 3)
                {
                    return null;
                }
                if (T(args[1]).Length == 0)
                {
                    throw new SabaException(
                        "replace の2番目が空です。");
                }
                string replaced = string.Join(T(args[2]),
                    SplitLiteral(T(args[0]), T(args[1])));
                if (replaced.Length > 100000)
                {
                    throw new SabaException(
                        "replace の結果が長すぎます。");
                }
                return Str(replaced);
            case "split":
                if (args.Count == 1)
                {
                    return ListOf(Regex.Split(T(args[0]), "\\s+")
                        .Where(word => word.Length > 0)
                        .Take(10000).Select(Str));
                }
                if (args.Count != 2)
                {
                    return null;
                }
                if (T(args[1]).Length == 0)
                {
                    throw new SabaException(
                        "split の区切りが空です。");
                }
                List<string> parts =
                    SplitLiteral(T(args[0]), T(args[1]));
                if (parts.Count > 10000)
                {
                    throw new SabaException(
                        "split の結果は10000件までです。");
                }
                return ListOf(parts.Select(Str));
            case "substring":
            case "slice_text":
                if (args.Count < 2 || args.Count > 3)
                {
                    return null;
                }
                string sliceText = T(args[0]);
                int start = (int)Math.Truncate(N(args[1]));
                int end = args.Count > 2
                    ? (int)Math.Truncate(N(args[2]))
                    : sliceText.Length;
                if (start < 0)
                {
                    start += sliceText.Length;
                }
                if (end < 0)
                {
                    end += sliceText.Length;
                }
                start = Math.Min(Math.Max(start, 0),
                    sliceText.Length);
                end = Math.Min(Math.Max(end, 0), sliceText.Length);
                return Str(end >= start
                    ? sliceText.Substring(start, end - start)
                    : "");
            case "repeat_text":
                if (args.Count != 2)
                {
                    return null;
                }
                int repeatCount = (int)Math.Truncate(N(args[1]));
                if (repeatCount < 0 || repeatCount > 10000 ||
                    (long)T(args[0]).Length * repeatCount > 100000)
                {
                    throw new SabaException(
                        "repeat_text の結果は100000文字までです。");
                }
                StringBuilder repeated = new StringBuilder();
                for (int i = 0; i < repeatCount; i++)
                {
                    repeated.Append(T(args[0]));
                }
                return Str(repeated.ToString());
            case "pad_left":
            case "pad_right":
                if (args.Count < 2 || args.Count > 3)
                {
                    return null;
                }
                int width = (int)Math.Truncate(N(args[1]));
                string fill = args.Count > 2 ? T(args[2]) : " ";
                if (width < 0 || width > 10000 || fill.Length != 1)
                {
                    throw new SabaException(
                        name + " の幅は0〜10000、" +
                        "埋める文字は1文字にしてください。");
                }
                return Str(name == "pad_left"
                    ? T(args[0]).PadLeft(width, fill[0])
                    : T(args[0]).PadRight(width, fill[0]));
            case "truncate_text":
                if (args.Count < 2 || args.Count > 3)
                {
                    return null;
                }
                string truncText = T(args[0]);
                int limit = (int)Math.Truncate(N(args[1]));
                string truncSuffix = args.Count > 2 ? T(args[2]) : "…";
                if (truncText.Length <= limit)
                {
                    return Str(truncText);
                }
                if (limit <= truncSuffix.Length)
                {
                    return Str(truncSuffix.Substring(0,
                        Math.Max(0, limit)));
                }
                return Str(truncText.Substring(0,
                    limit - truncSuffix.Length) + truncSuffix);
            case "parse_number":
            case "to_number":
                if (args.Count != 1)
                {
                    return null;
                }
                if (args[0].Kind == ValueKind.Number)
                {
                    return Num(args[0].Number);
                }
                string numberText = T(args[0]).Trim()
                    .Replace(",", "");
                double numberValue = numberText.Length == 0
                    ? 0
                    : N(Value.FromText(numberText));
                if (!double.IsFinite(numberValue))
                {
                    string shown = T(args[0]);
                    throw new SabaException(
                        name + " で数値にできませんでした: " +
                        shown.Substring(0,
                            Math.Min(50, shown.Length)));
                }
                return Num(numberValue == Math.Truncate(numberValue)
                    ? Math.Truncate(numberValue)
                    : numberValue);
            case "to_text":
            case "to_string":
                return args.Count == 1 ? Str(T(args[0])) : null;
            case "format_number":
                if (args.Count < 1 || args.Count > 2)
                {
                    return null;
                }
                int fractionDigits = args.Count > 1
                    ? (int)Math.Truncate(N(args[1]))
                    : 0;
                if (fractionDigits < 0 || fractionDigits > 100)
                {
                    throw new SabaException(
                        "format_number の小数桁は" +
                        "0〜100にしてください。");
                }
                // 💡 四捨五入してから整形する（.NETの銀行丸め回避）
                return Str(RoundHalf(N(args[0]), fractionDigits)
                    .ToString(
                        "N" + fractionDigits.ToString(
                            CultureInfo.InvariantCulture),
                        CultureInfo.GetCultureInfo("en-US")));
            case "replace_dict":
            case "apply_dictionary":
                if (args.Count != 2)
                {
                    return null;
                }
                // 💡 最長一致で置換し、置換結果は再置換しない
                string dictSource = T(args[0]);
                List<KeyValuePair<string, string>> dictEntries =
                    new List<KeyValuePair<string, string>>();
                if (args[1].Kind == ValueKind.Record)
                {
                    foreach (KeyValuePair<string, Value> field in
                        args[1].Fields)
                    {
                        if (field.Key.Length > 0)
                        {
                            dictEntries.Add(
                                new KeyValuePair<string, string>(
                                    field.Key, T(field.Value)));
                        }
                    }
                }
                if (dictEntries.Count > 1000)
                {
                    throw new SabaException(
                        "replace_dict の辞書は1000件までです。");
                }
                dictEntries = dictEntries
                    .OrderByDescending(entry =>
                        Util.RuneCount(entry.Key))
                    .ToList();
                StringBuilder dictReplaced = new StringBuilder();
                int index = 0;
                while (index < dictSource.Length)
                {
                    KeyValuePair<string, string>? hit = null;
                    foreach (KeyValuePair<string, string> entry in
                        dictEntries)
                    {
                        if (dictSource.Substring(index).StartsWith(
                                entry.Key,
                                StringComparison.Ordinal))
                        {
                            hit = entry;
                            break;
                        }
                    }
                    if (hit != null)
                    {
                        dictReplaced.Append(hit.Value.Value);
                        index += hit.Value.Key.Length;
                    }
                    else
                    {
                        int length = char.IsHighSurrogate(
                                dictSource[index]) &&
                            index + 1 < dictSource.Length &&
                            char.IsLowSurrogate(dictSource[index + 1])
                            ? 2
                            : 1;
                        dictReplaced.Append(dictSource.Substring(index,
                            length));
                        index += length;
                    }
                }
                return Str(dictReplaced.ToString());
            case "abs_number":
                return args.Count == 1
                    ? Num(Math.Abs(N(args[0])))
                    : null;
            case "floor_number":
                return args.Count == 1
                    ? Num(Math.Floor(N(args[0])))
                    : null;
            case "ceil_number":
                return args.Count == 1
                    ? Num(Math.Ceiling(N(args[0])))
                    : null;
            case "round_number":
                return args.Count >= 1 && args.Count <= 2
                    ? Num(RoundHalf(N(args[0]), args.Count > 1
                        ? (int)Math.Truncate(N(args[1]))
                        : 0))
                    : null;
            case "percent":
            case "format_percent":
                if (args.Count < 1 || args.Count > 2)
                {
                    return null;
                }
                int percentDigits = args.Count > 1
                    ? (int)Math.Truncate(N(args[1]))
                    : 1;
                double percentValue =
                    RoundHalf(N(args[0]) * 100, percentDigits);
                return Str(percentDigits <= 0
                    ? Math.Truncate(percentValue).ToString(
                        CultureInfo.InvariantCulture) + "%"
                    : percentValue.ToString(
                        "F" + percentDigits.ToString(
                            CultureInfo.InvariantCulture),
                        CultureInfo.InvariantCulture) + "%");
            case "clamp_number":
                return args.Count == 3
                    ? Num(Math.Min(Math.Max(N(args[0]), N(args[1])),
                        N(args[2])))
                    : null;
            case "min_number":
                return args.Count == 2
                    ? Num(Math.Min(N(args[0]), N(args[1])))
                    : null;
            case "max_number":
                return args.Count == 2
                    ? Num(Math.Max(N(args[0]), N(args[1])))
                    : null;
            case "keys":
                return args.Count == 1
                    ? ListOf(KeysOf(args[0]).Select(Str))
                    : null;
            case "values":
            case "dict_values":
                return args.Count == 1
                    ? ListOf(ValuesOf(args[0]))
                    : null;
            case "entries":
            case "dict_entries":
                if (args.Count != 1)
                {
                    return null;
                }
                List<string> entryKeys = KeysOf(args[0]);
                List<Value> entryValues = ValuesOf(args[0]);
                Value entries = Value.NewList();
                for (int i = 0; i < entryKeys.Count; i++)
                {
                    Value entry = Value.NewRecord();
                    entry.Set("key", Str(entryKeys[i]));
                    entry.Set("value", entryValues[i]);
                    entries.Items.Add(entry);
                }
                return entries;
            case "dict_get":
            case "get_value":
                if (args.Count < 2 || args.Count > 3)
                {
                    return null;
                }
                Value? found = GetByKey(args[0], T(args[1]));
                return found == null || found.Kind == ValueKind.Null
                    ? args.Count > 2 ? args[2] : Value.Null
                    : found;
            case "dict_set":
            case "set_value":
                if (args.Count != 3)
                {
                    return null;
                }
                SetByKey(args[0], T(args[1]), args[2]);
                return args[0];
            case "dict_remove":
            case "remove_key":
            case "delete_key":
                if (args.Count != 2)
                {
                    return null;
                }
                return RemoveByKey(args[0], T(args[1]));
            case "dict_has":
            case "has_key":
                return args.Count == 2
                    ? Value.FromBool(HasKey(args[0], T(args[1])))
                    : null;
            case "dict_merge":
            case "merge_records":
            case "merge":
                if (args.Count != 2)
                {
                    return null;
                }
                Value merged = Value.NewRecord();
                foreach (Value source in args)
                {
                    List<string> mergeKeys = KeysOf(source);
                    List<Value> mergeValues = ValuesOf(source);
                    for (int i = 0; i < mergeKeys.Count; i++)
                    {
                        merged.Set(mergeKeys[i], mergeValues[i]);
                    }
                }
                return merged;
            case "dict_from_entries":
                if (args.Count != 1)
                {
                    return null;
                }
                if (args[0].Kind != ValueKind.List)
                {
                    throw new SabaException(
                        "dict_from_entries には key と value を持つ" +
                        "レコードのリストが必要です。");
                }
                Value fromEntries = Value.NewRecord();
                foreach (Value item in args[0].Items)
                {
                    if (item.Kind == ValueKind.Record &&
                        item.Has("key"))
                    {
                        fromEntries.Set(T(item.Get("key")!),
                            item.Get("value") ?? Value.Null);
                    }
                    else if (item.Kind == ValueKind.List &&
                        item.Items.Count == 2)
                    {
                        fromEntries.Set(T(item.Items[0]),
                            item.Items[1]);
                    }
                    else
                    {
                        throw new SabaException(
                            "dict_from_entries には key と value を" +
                            "持つレコードのリストが必要です。");
                    }
                }
                return fromEntries;
            case "range":
                if (args.Count < 1 || args.Count > 3)
                {
                    return null;
                }
                long[] rangeNums = args
                    .Select(arg => (long)Math.Truncate(N(arg)))
                    .ToArray();
                long rangeStart = rangeNums.Length == 1
                    ? 0
                    : rangeNums[0];
                long rangeEnd = rangeNums.Length == 1
                    ? rangeNums[0]
                    : rangeNums[1];
                long rangeStep = rangeNums.Length == 3
                    ? rangeNums[2]
                    : 1;
                if (rangeStep == 0)
                {
                    throw new SabaException(
                        "range の刻みは0にできません。");
                }
                Value range = Value.NewList();
                for (long i = rangeStart;
                    rangeStep > 0 ? i < rangeEnd : i > rangeEnd;
                    i += rangeStep)
                {
                    range.Items.Add(Value.FromNumber(i));
                    if (range.Items.Count > 10000)
                    {
                        throw new SabaException(
                            "range は10000件までです。");
                    }
                }
                return range;
            case "enumerate":
                if (args.Count != 1)
                {
                    return null;
                }
                if (args[0].Kind != ValueKind.List)
                {
                    throw new SabaException(
                        "enumerate の対象はリストにしてください。");
                }
                Value enumerated = Value.NewList();
                for (int i = 0; i < args[0].Items.Count; i++)
                {
                    Value entry = Value.NewRecord();
                    entry.Set("index", Value.FromNumber(i));
                    entry.Set("value", args[0].Items[i]);
                    enumerated.Items.Add(entry);
                }
                return enumerated;
            case "sort_list":
            case "sorted_list":
                if (args.Count < 1 || args.Count > 2)
                {
                    return null;
                }
                List<Value> sorted = RequireList(args[0], name)
                    .OrderBy(item => item, ValueComparer.Instance)
                    .ToList();
                if (args.Count > 1 && Util.Truthy(args[1]))
                {
                    sorted.Reverse();
                }
                return ListOf(sorted);
            case "reverse_list":
            case "reversed_list":
                if (args.Count != 1)
                {
                    return null;
                }
                List<Value> reversed =
                    new List<Value>(RequireList(args[0], name));
                reversed.Reverse();
                return ListOf(reversed);
            case "unique_list":
            case "unique":
                if (args.Count != 1)
                {
                    return null;
                }
                Value unique = Value.NewList();
                foreach (Value item in RequireList(args[0], name))
                {
                    bool exists = false;
                    foreach (Value kept in unique.Items)
                    {
                        if (Util.DeepEquals(kept, item))
                        {
                            exists = true;
                            break;
                        }
                    }
                    if (!exists)
                    {
                        unique.Items.Add(item);
                    }
                }
                return unique;
            case "join":
                if (args.Count < 1 || args.Count > 2)
                {
                    return null;
                }
                // 💡 欠けた一覧プロパティ（null）は空として扱う
                if (args[0].Kind != ValueKind.Null &&
                    args[0].Kind != ValueKind.List)
                {
                    throw new SabaException(
                        "join の引数が正しくありません。");
                }
                return Str(string.Join(
                    args.Count > 1 ? T(args[1]) : "、",
                    args[0].Kind == ValueKind.List
                        ? args[0].Items.Select(T)
                        : new List<string>()));
            case "first":
            case "last":
                if (args.Count != 1)
                {
                    return null;
                }
                if (args[0].Kind == ValueKind.List)
                {
                    return args[0].Items.Count == 0
                        ? Value.Null
                        : name == "first"
                            ? args[0].Items[0]
                            : args[0].Items[args[0].Items.Count - 1];
                }
                string firstText = T(args[0]);
                return firstText.Length == 0
                    ? Value.Null
                    : Str(name == "first"
                        ? firstText.Substring(0, 1)
                        : firstText.Substring(firstText.Length - 1));
            case "sum":
                if (args.Count != 1)
                {
                    return null;
                }
                double total = 0;
                foreach (Value item in RequireList(args[0], name))
                {
                    total += N(item);
                }
                return Num(total == Math.Truncate(total)
                    ? Math.Truncate(total)
                    : total);
            default:
                return TryCallDateTime(name, args, now, defaultZone);
        }
    }

    // 💡 単語の先頭を大文字にする
    private static string TitleCase(string text)
    {
        string lowered = text.ToLowerInvariant();
        StringBuilder builder = new StringBuilder();
        for (int i = 0; i < lowered.Length; i++)
        {
            char current = lowered[i];
            bool atBoundary = i == 0 ||
                !(lowered[i - 1] >= 'A' && lowered[i - 1] <= 'Z' ||
                    lowered[i - 1] >= 'a' && lowered[i - 1] <= 'z');
            builder.Append(atBoundary &&
                current >= 'a' && current <= 'z'
                ? char.ToUpperInvariant(current)
                : current);
        }
        return builder.ToString();
    }

    // 💡 文字列を区切りで分ける（空の区切りは呼び出し側で拒否）
    private static List<string> SplitLiteral(string text,
        string separator)
    {
        return new List<string>(text.Split(
            new string[] { separator }, StringSplitOptions.None));
    }

    // 💡 リストであることを確かめる
    private static List<Value> RequireList(Value value, string name)
    {
        if (value.Kind != ValueKind.List)
        {
            throw new SabaException(
                name + " の対象はリストにしてください。");
        }
        return value.Items;
    }

    // 💡 レコード・リスト・文字列のキー一覧
    private static List<string> KeysOf(Value value)
    {
        switch (value.Kind)
        {
            case ValueKind.Record:
                return value.Fields.Select(field => field.Key)
                    .ToList();
            case ValueKind.List:
                return Enumerable.Range(0, value.Items.Count)
                    .Select(i => i.ToString(
                        CultureInfo.InvariantCulture))
                    .ToList();
            case ValueKind.Text:
                return Enumerable.Range(0, value.Text.Length)
                    .Select(i => i.ToString(
                        CultureInfo.InvariantCulture))
                    .ToList();
            case ValueKind.Null:
                throw new SabaException(
                    "対象が見つかりません。" +
                    "レコードかリストを指定してください。");
            default:
                return new List<string>();
        }
    }

    // 💡 レコード・リスト・文字列の値一覧
    private static List<Value> ValuesOf(Value value)
    {
        switch (value.Kind)
        {
            case ValueKind.Record:
                return value.Fields.Select(field => field.Value)
                    .ToList();
            case ValueKind.List:
                return new List<Value>(value.Items);
            case ValueKind.Text:
                return value.Text.Select(ch => Str(ch.ToString()))
                    .ToList();
            case ValueKind.Null:
                throw new SabaException(
                    "対象が見つかりません。" +
                    "レコードかリストを指定してください。");
            default:
                return new List<Value>();
        }
    }

    // 💡 キーで値を読む（なければnull）
    private static Value? GetByKey(Value target, string key)
    {
        if (target.Kind == ValueKind.Record)
        {
            return target.Get(key);
        }
        int index;
        if (target.Kind == ValueKind.List &&
            int.TryParse(key, NumberStyles.Integer,
                CultureInfo.InvariantCulture, out index) &&
            index >= 0 && index < target.Items.Count)
        {
            return target.Items[index];
        }
        if (target.Kind == ValueKind.Text &&
            int.TryParse(key, NumberStyles.Integer,
                CultureInfo.InvariantCulture, out index) &&
            index >= 0 && index < target.Text.Length)
        {
            return Str(target.Text.Substring(index, 1));
        }
        return null;
    }

    // 💡 キーで値を書く
    private static void SetByKey(Value target, string key,
        Value value)
    {
        if (target.Kind == ValueKind.Record)
        {
            target.Set(key, value);
            return;
        }
        int index;
        if (target.Kind == ValueKind.List &&
            int.TryParse(key, NumberStyles.Integer,
                CultureInfo.InvariantCulture, out index) &&
            index >= 0 && index <= 10000)
        {
            while (target.Items.Count <= index)
            {
                target.Items.Add(Value.Null);
            }
            target.Items[index] = value;
            return;
        }
        throw new SabaException(
            "代入先が見つかりません。" +
            "レコードかリストへ代入してください。");
    }

    // 💡 キーを消して元の値を返す
    private static Value RemoveByKey(Value target, string key)
    {
        if (target.Kind == ValueKind.Record)
        {
            Value? existing = target.Get(key);
            target.Fields.RemoveAll(field => field.Key == key);
            return existing ?? Value.Null;
        }
        int index;
        if (target.Kind == ValueKind.List &&
            int.TryParse(key, NumberStyles.Integer,
                CultureInfo.InvariantCulture, out index) &&
            index >= 0 && index < target.Items.Count)
        {
            Value existing = target.Items[index];
            target.Items[index] = Value.Null;
            return existing;
        }
        return Value.Null;
    }

    // 💡 キーがあるか
    private static bool HasKey(Value target, string key)
    {
        if (target.Kind == ValueKind.Record)
        {
            return target.Has(key);
        }
        int index;
        return target.Kind == ValueKind.List &&
            int.TryParse(key, NumberStyles.Integer,
                CultureInfo.InvariantCulture, out index) &&
            index >= 0 && index < target.Items.Count;
    }

    // 📌 並び替えの比較（数値・文字列・真偽値）
    private sealed class ValueComparer : IComparer<Value>
    {
        public static readonly ValueComparer Instance =
            new ValueComparer();

        // 💡 2値を比べる
        public int Compare(Value? left, Value? right)
        {
            Value a = left ?? Value.Null;
            Value b = right ?? Value.Null;
            if (a.Kind == ValueKind.Number &&
                b.Kind == ValueKind.Number)
            {
                return a.Number.CompareTo(b.Number);
            }
            if (a.Kind == ValueKind.Text &&
                b.Kind == ValueKind.Text)
            {
                return string.CompareOrdinal(a.Text, b.Text);
            }
            if (a.Kind == ValueKind.Bool &&
                b.Kind == ValueKind.Bool)
            {
                return a.Bool.CompareTo(b.Bool);
            }
            return string.CompareOrdinal(T(a), T(b));
        }
    }

    // 💡 日時の組み込み（対応外はnull）
    private static Value? TryCallDateTime(string name,
        List<Value> args, DateTimeOffset now,
        string defaultZone)
    {
        switch (name)
        {
            case "now":
            case "now_text":
            case "today":
            case "current_time":
                if (args.Count > 1)
                {
                    return null;
                }
                Value nowRecord = DateTimeRecord(
                    now,
                    args.Count > 0 ? T(args[0]) : defaultZone);
                if (name == "now")
                {
                    return nowRecord;
                }
                if (name == "now_text")
                {
                    return nowRecord.Get("iso")!;
                }
                return nowRecord.Get(
                    name == "today" ? "date" : "time")!;
            case "timestamp":
                if (args.Count == 0)
                {
                    return Num(Math.Floor(
                        now.ToUnixTimeMilliseconds() / 1000.0));
                }
                return args.Count == 1
                    ? Num(Math.Floor(ParseMoment(args[0])
                        .ToUnixTimeMilliseconds() / 1000.0))
                    : null;
            case "date_parts":
            case "parse_datetime":
                if (args.Count < 1 || args.Count > 2)
                {
                    return null;
                }
                string partsZone = args.Count > 1
                    ? T(args[1])
                    : defaultZone;
                return DateTimeRecord(
                    ParseMoment(args[0], partsZone), partsZone);
            case "format_datetime":
                if (args.Count < 2 || args.Count > 3)
                {
                    return null;
                }
                string formatZone = args.Count > 2
                    ? T(args[2])
                    : defaultZone;
                Value formatRecord = DateTimeRecord(
                    ParseMoment(args[0], formatZone), formatZone);
                return Str(FormatDateTime(T(args[1]), formatRecord));
            case "add_seconds":
            case "add_minutes":
            case "add_hours":
            case "add_days":
                if (args.Count < 2 || args.Count > 3)
                {
                    return null;
                }
                double factor = name == "add_seconds"
                    ? 1
                    : name == "add_minutes"
                        ? 60
                        : name == "add_hours" ? 3600 : 86400;
                string addZone = args.Count > 2
                    ? T(args[2])
                    : defaultZone;
                DateTimeOffset shifted = ParseMoment(args[0], addZone)
                    .AddSeconds(N(args[1]) * factor);
                return DateTimeRecord(shifted, addZone).Get("iso")!;
            case "seconds_between":
            case "minutes_between":
            case "hours_between":
            case "days_between":
            case "is_before":
            case "is_after":
                if (args.Count != 2)
                {
                    return null;
                }
                DateTimeOffset first = ParseMoment(args[0]);
                DateTimeOffset second = ParseMoment(args[1]);
                if (name == "is_before")
                {
                    return Value.FromBool(first < second);
                }
                if (name == "is_after")
                {
                    return Value.FromBool(first > second);
                }
                double betweenFactor = name == "seconds_between"
                    ? 1
                    : name == "minutes_between"
                        ? 60
                        : name == "hours_between" ? 3600 : 86400;
                double between = (second - first).TotalSeconds /
                    betweenFactor;
                return Num(between == Math.Truncate(between)
                    ? Math.Truncate(between)
                    : between);
            case "weekday":
            case "weekday_name":
            case "is_today":
                if (args.Count < 1 || args.Count > 2)
                {
                    return null;
                }
                string weekdayZone = args.Count > 1
                    ? T(args[1])
                    : defaultZone;
                Value weekdayRecord = DateTimeRecord(
                    ParseMoment(args[0], weekdayZone), weekdayZone);
                if (name == "weekday")
                {
                    return weekdayRecord.Get("weekday")!;
                }
                if (name == "weekday_name")
                {
                    return weekdayRecord.Get("weekday_name")!;
                }
                Value todayRecord = DateTimeRecord(
                    now, weekdayZone);
                return Value.FromBool(
                    T(weekdayRecord.Get("date")!) ==
                    T(todayRecord.Get("date")!));
            case "time_until":
                return args.Count == 1
                    ? Num(Math.Truncate(
                        (ParseMoment(args[0]) -
                            now).TotalSeconds))
                    : null;
            case "duration_text":
                if (args.Count != 1)
                {
                    return null;
                }
                long seconds = (long)Math.Truncate(N(args[0]));
                string sign = seconds < 0 ? "-" : "";
                long rest = Math.Abs(seconds);
                long days = rest / 86400;
                rest %= 86400;
                long hours = rest / 3600;
                rest %= 3600;
                long minutes = rest / 60;
                long secs = rest % 60;
                List<string> durationParts = new List<string>();
                if (days > 0)
                {
                    durationParts.Add(days + "日");
                }
                if (hours > 0)
                {
                    durationParts.Add(hours + "時間");
                }
                if (minutes > 0)
                {
                    durationParts.Add(minutes + "分");
                }
                if (secs > 0 || durationParts.Count == 0)
                {
                    durationParts.Add(secs + "秒");
                }
                return Str(sign + string.Join("", durationParts));
            default:
                return null;
        }
    }

    // 💡 日時レコード（Python版と同じ項目と順序）
    private static Value DateTimeRecord(DateTimeOffset moment,
        string zone)
    {
        TimeZoneInfo timeZone;
        try
        {
            timeZone = TimeZoneInfo.FindSystemTimeZoneById(zone);
        }
        catch (Exception ex) when (
            ex is TimeZoneNotFoundException ||
            ex is InvalidTimeZoneException)
        {
            throw new SabaException(
                "タイムゾーン " + zone +
                " を読み取れませんでした。");
        }
        DateTimeOffset local =
            TimeZoneInfo.ConvertTime(moment, timeZone);
        string[] weekdayNames =
        {
            "monday", "tuesday", "wednesday", "thursday",
            "friday", "saturday", "sunday",
        };
        int weekday = ((int)local.DayOfWeek + 6) % 7 + 1;
        string date = local.ToString("yyyy-MM-dd",
            CultureInfo.InvariantCulture);
        string time = local.ToString("HH:mm:ss",
            CultureInfo.InvariantCulture);
        TimeSpan offset = local.Offset;
        string offsetText =
            (offset < TimeSpan.Zero ? "-" : "+") +
            Math.Abs(offset.Hours).ToString("D2",
                CultureInfo.InvariantCulture) + ":" +
            Math.Abs(offset.Minutes).ToString("D2",
                CultureInfo.InvariantCulture);
        Value record = Value.NewRecord();
        record.Set("iso", Str(date + "T" + time + offsetText));
        record.Set("date", Str(date));
        record.Set("time", Str(time));
        record.Set("year", Value.FromNumber(local.Year));
        record.Set("month", Value.FromNumber(local.Month));
        record.Set("day", Value.FromNumber(local.Day));
        record.Set("hour", Value.FromNumber(local.Hour));
        record.Set("minute", Value.FromNumber(local.Minute));
        record.Set("second", Value.FromNumber(local.Second));
        record.Set("weekday", Value.FromNumber(weekday));
        record.Set("weekday_name", Str(weekdayNames[weekday - 1]));
        record.Set("timestamp", Value.FromNumber(Math.Floor(
            moment.ToUnixTimeMilliseconds() / 1000.0)));
        record.Set("timezone", Str(zone));
        return record;
    }

    // 💡 日時文字列・数値・レコードを瞬間へ変える
    // 💡 （Node.js版parseMomentに合わせ、日付だけの文字列は
    // 💡 日本時間の0時として読む）
    private static DateTimeOffset ParseMoment(Value value,
        string zone = "Asia/Tokyo")
    {
        if (value.Kind == ValueKind.Record)
        {
            Value? inner = value.Get("timestamp") ??
                value.Get("iso") ?? value.Get("date");
            if (inner != null && inner.Kind != ValueKind.Null)
            {
                return ParseMoment(inner, zone);
            }
        }
        if (value.Kind == ValueKind.Number)
        {
            return DateTimeOffset.FromUnixTimeMilliseconds(
                (long)Math.Round(value.Number * 1000));
        }
        string text = T(value).Trim();
        DateTimeOffset parsed;
        if (Regex.IsMatch(text, "^\\d{4}-\\d{2}-\\d{2}$"))
        {
            if (DateTimeOffset.TryParseExact(
                text + "T00:00:00+09:00",
                "yyyy-MM-dd'T'HH:mm:sszzz",
                CultureInfo.InvariantCulture,
                DateTimeStyles.None, out parsed))
            {
                return parsed;
            }
        }
        else if (DateTimeOffset.TryParse(text,
            CultureInfo.InvariantCulture, DateTimeStyles.None,
            out parsed))
        {
            return parsed;
        }
        string shown = text.Length > 60
            ? text.Substring(0, 60)
            : text;
        throw new SabaException(
            "日時 " + shown + " を読み取れませんでした。");
    }

    // 💡 日時の書式（%Yなどの置き換え。Node.js版と同順）
    private static string FormatDateTime(string format, Value record)
    {
        string Pad(string key, int width = 2)
        {
            return ((long)N(record.Get(key)!)).ToString(
                "D" + width.ToString(CultureInfo.InvariantCulture),
                CultureInfo.InvariantCulture);
        }
        return format
            .Replace("%Y", ((long)N(record.Get("year")!)).ToString(
                CultureInfo.InvariantCulture))
            .Replace("%y", Pad("year").Substring(
                Pad("year").Length - 2))
            .Replace("%m", Pad("month"))
            .Replace("%d", Pad("day"))
            .Replace("%H", Pad("hour"))
            .Replace("%M", Pad("minute"))
            .Replace("%S", Pad("second"))
            .Replace("%%", "%");
    }
}
