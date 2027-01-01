// 📌 中間表現のC#実行系
// 💡 Java方式: .sabaを一度IR（JSON）へコンパイルし、
// 💡 この実行系が同じIRを読む。外部依存はなく、
// 💡 .NET標準ライブラリ（System.Text.Json、ClientWebSocket、
// 💡 HttpClient）だけでdry-run実行とDiscord実接続
// 💡 （Gateway＋REST API）までを通す。Discord.Netは使わない
// 💡 （依存の固定・監査の負担を避ける判断。README参照）。
// 💡 安全機構（命令数上限・メンション無効化・未知版拒否）は
// 💡 他実行系と共通。任意コード実行、無制限のファイル／
// 💡 ネットワーク、プロセス起動、環境変数の読み取りへの
// 💡 逃げ道は作らない。読む環境変数はホスト指定の
// 💡 SABA_IR_STORE_PATH／SABA_SHARED_STORE_PATHと、実接続時のみ
// 💡 ランタイムだけが読むDISCORD_TOKENだけ。IR v5のenv/httpは
// 💡 bot宣言の許可範囲だけで扱い、秘密名は拒否する。
// 💡 使い方:
// 💡   dotnet run --project runtimes/csharp -- bot.ir.json --dry-run
// 💡   DISCORD_TOKEN=... dotnet run --project runtimes/csharp -- bot.ir.json
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Runtime.ExceptionServices;
using System.Text;
using System.Text.Encodings.Web;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading.Tasks;

namespace SabaLang.CSharpRuntime;

// 📌 実行時の値の種類
internal enum ValueKind
{
    Null,
    Bool,
    Number,
    Text,
    List,
    Record,
}

// 📌 実行時の値（JSONの値そのまま。リストとレコードは参照共有）
internal sealed class Value
{
    public ValueKind Kind { get; }
    public bool Bool { get; }
    public double Number { get; }
    public string Text { get; }
    public List<Value> Items { get; }
    public List<KeyValuePair<string, Value>> Fields { get; }
    // 💡 shared storeの書き戻し用フック（複製には引き継がない）
    internal Action<string, Value>? OnSet { get; set; }

    private Value(ValueKind kind, bool boolValue, double number,
        string text, List<Value>? items,
        List<KeyValuePair<string, Value>>? fields)
    {
        Kind = kind;
        Bool = boolValue;
        Number = number;
        Text = text;
        Items = items ?? new List<Value>();
        Fields = fields ?? new List<KeyValuePair<string, Value>>();
    }

    public static readonly Value Null = new Value(
        ValueKind.Null, false, 0, "", null, null);

    // 💡 真偽値を作る
    public static Value FromBool(bool value)
    {
        return new Value(ValueKind.Bool, value, 0, "", null, null);
    }

    // 💡 数値を作る
    public static Value FromNumber(double value)
    {
        return new Value(
            ValueKind.Number, false, value, "", null, null);
    }

    // 💡 文字列を作る
    public static Value FromText(string value)
    {
        return new Value(
            ValueKind.Text, false, 0, value, null, null);
    }

    // 💡 空のリストを作る
    public static Value NewList()
    {
        return new Value(ValueKind.List, false, 0, "",
            new List<Value>(), null);
    }

    // 💡 空のレコードを作る
    public static Value NewRecord()
    {
        return new Value(ValueKind.Record, false, 0, "", null,
            new List<KeyValuePair<string, Value>>());
    }

    // 💡 レコードの項目を読む（なければnull）
    public Value? Get(string name)
    {
        if (Kind != ValueKind.Record)
        {
            return null;
        }
        foreach (KeyValuePair<string, Value> field in Fields)
        {
            if (field.Key == name)
            {
                return field.Value;
            }
        }
        return null;
    }

    // 💡 レコードに項目があるか
    public bool Has(string name)
    {
        return Get(name) != null;
    }

    // 💡 レコードの項目を書く（既存の項目は位置を保つ）
    public void Set(string name, Value value)
    {
        if (Kind != ValueKind.Record)
        {
            throw new SabaException(
                "保存先が見つかりません。" +
                "storeの項目へ代入してください。");
        }
        for (int i = 0; i < Fields.Count; i++)
        {
            if (Fields[i].Key == name)
            {
                Fields[i] =
                    new KeyValuePair<string, Value>(name, value);
                OnSet?.Invoke(name, value);
                return;
            }
        }
        Fields.Add(new KeyValuePair<string, Value>(name, value));
        OnSet?.Invoke(name, value);
    }

    // 💡 深い複製（自己参照などの深すぎる値はエラーにする）
    public Value DeepClone(int depth = 0)
    {
        if (depth > 100)
        {
            throw new SabaException(
                "値が深すぎるため処理できません。" +
                "リストやレコードの入れ子を確認してください。");
        }
        if (Kind == ValueKind.List)
        {
            Value copy = NewList();
            foreach (Value item in Items)
            {
                copy.Items.Add(item.DeepClone(depth + 1));
            }
            return copy;
        }
        if (Kind == ValueKind.Record)
        {
            Value copy = NewRecord();
            foreach (KeyValuePair<string, Value> field in Fields)
            {
                copy.Fields.Add(new KeyValuePair<string, Value>(
                    field.Key, field.Value.DeepClone(depth + 1)));
            }
            return copy;
        }
        return this;
    }
}

// 📌 利用者へそのまま見せられる日本語エラー
// 💡 catchのlineへ渡すため行番号を別に保持する
internal sealed class SabaException : Exception
{
    public int? Line { get; }

    public SabaException(string message, int? line = null)
        : base(message)
    {
        Line = line;
    }
}

// 📌 制御の流れの種類
internal enum FlowKind
{
    Stop,
    Break,
    Continue,
    Return,
    Throw,
}

// 📌 制御の流れを例外として運ぶ
internal sealed class FlowException : Exception
{
    public FlowKind Kind { get; }
    public Value FlowValue { get; }
    public int? Line { get; }

    public FlowException(FlowKind kind, Value? value = null,
        int? line = null)
        : base("flow: " + kind)
    {
        Kind = kind;
        FlowValue = value ?? Value.Null;
        Line = line;
    }
}

// 📌 値とIRの読み取りを助ける共通処理
internal static class Util
{
    // 💡 JSONの値を実行時の値へ変える
    public static Value FromJson(JsonElement element)
    {
        switch (element.ValueKind)
        {
            case JsonValueKind.True:
                return Value.FromBool(true);
            case JsonValueKind.False:
                return Value.FromBool(false);
            case JsonValueKind.Number:
                return Value.FromNumber(element.GetDouble());
            case JsonValueKind.String:
                return Value.FromText(element.GetString() ?? "");
            case JsonValueKind.Array:
                Value list = Value.NewList();
                foreach (JsonElement item in element.EnumerateArray())
                {
                    list.Items.Add(FromJson(item));
                }
                return list;
            case JsonValueKind.Object:
                Value record = Value.NewRecord();
                foreach (JsonProperty property in
                    element.EnumerateObject())
                {
                    record.Set(property.Name, FromJson(property.Value));
                }
                return record;
            default:
                return Value.Null;
        }
    }

    // 💡 実行時の値をJSONへ変える（深すぎる値はエラーにする）
    public static JsonNode? ToJson(Value value, int depth = 0)
    {
        if (depth > 100)
        {
            throw new SabaException(
                "値が深すぎるため書き出せません。" +
                "リストやレコードの入れ子を確認してください。");
        }
        switch (value.Kind)
        {
            case ValueKind.Bool:
                return JsonValue.Create(value.Bool);
            case ValueKind.Number:
                if (!double.IsFinite(value.Number))
                {
                    // 💡 JSONではnull（他実行系と同じ）
                    return null;
                }
                if (value.Number == Math.Truncate(value.Number) &&
                    Math.Abs(value.Number) <= 9007199254740991.0)
                {
                    return JsonValue.Create((long)value.Number);
                }
                return JsonValue.Create(value.Number);
            case ValueKind.Text:
                return JsonValue.Create(value.Text);
            case ValueKind.List:
                JsonArray array = new JsonArray();
                foreach (Value item in value.Items)
                {
                    array.Add(ToJson(item, depth + 1));
                }
                return array;
            case ValueKind.Record:
                JsonObject obj = new JsonObject();
                foreach (KeyValuePair<string, Value> field in
                    value.Fields)
                {
                    obj[field.Key] = ToJson(field.Value, depth + 1);
                }
                return obj;
            default:
                return null;
        }
    }

    // 💡 値の文字列化（各実行系でそろえる）
    public static string ToText(Value? value, int depth = 0)
    {
        if (value == null || value.Kind == ValueKind.Null)
        {
            return "";
        }
        if (depth > 100)
        {
            throw new SabaException(
                "値が深すぎるため文字列にできません。" +
                "リストやレコードの入れ子を確認してください。");
        }
        switch (value.Kind)
        {
            case ValueKind.Bool:
                return value.Bool ? "true" : "false";
            case ValueKind.Number:
                return NumberToText(value.Number);
            case ValueKind.Text:
                return value.Text;
            case ValueKind.List:
                // 💡 リスト・レコードはPython参照実装
                // 💡 （JSのString()）と同じ表記
                List<string> parts = new List<string>();
                foreach (Value item in value.Items)
                {
                    parts.Add(item.Kind == ValueKind.Null
                        ? ""
                        : ToText(item, depth + 1));
                }
                return string.Join(",", parts);
            case ValueKind.Record:
                return "[object Object]";
            default:
                return "";
        }
    }

    // 💡 リストやレコードの中の文字列は引用符付きで出す
    private static string QuoteForText(Value value, int depth)
    {
        if (value.Kind == ValueKind.Text)
        {
            return "'" + value.Text + "'";
        }
        return ToText(value, depth);
    }

    // 💡 数値の正準表記（JavaScript String(number) と同じ形）
    // 💡 1.0は1、-0は0、指数表記は絶対値が1e21以上か
    // 💡 0でなく1e-6未満のときだけ使う
    public static string NumberToText(double number)
    {
        if (double.IsNaN(number))
        {
            return "NaN";
        }
        if (double.IsInfinity(number))
        {
            return number > 0 ? "Infinity" : "-Infinity";
        }
        if (number == 0)
        {
            return "0";
        }
        string sign = number < 0 ? "-" : "";
        string text = Math.Abs(number)
            .ToString(CultureInfo.InvariantCulture);
        int expPart = 0;
        int eIndex = text.IndexOf('E');
        if (eIndex >= 0)
        {
            expPart = int.Parse(
                text.Substring(eIndex + 1),
                CultureInfo.InvariantCulture);
            text = text.Substring(0, eIndex);
        }
        int dot = text.IndexOf('.');
        string digits;
        int point;
        if (dot >= 0)
        {
            digits = text.Substring(0, dot) +
                text.Substring(dot + 1);
            point = dot + expPart;
        }
        else
        {
            digits = text;
            point = text.Length + expPart;
        }
        int lead = 0;
        while (lead < digits.Length - 1 && digits[lead] == '0')
        {
            lead += 1;
        }
        if (lead > 0)
        {
            digits = digits.Substring(lead);
            point -= lead;
        }
        int trail = digits.Length;
        while (trail > 1 && digits[trail - 1] == '0')
        {
            trail -= 1;
        }
        digits = digits.Substring(0, trail);
        int count = digits.Length;
        int exponent = point - 1;
        if (count <= point && point <= 21)
        {
            return sign + digits +
                new string('0', point - count);
        }
        if (0 < point && point <= 21)
        {
            return sign + digits.Substring(0, point) + "." +
                digits.Substring(point);
        }
        if (-6 < point && point <= 0)
        {
            return sign + "0." + new string('0', -point) +
                digits;
        }
        string mantissa = count > 1
            ? digits[0] + "." + digits.Substring(1)
            : digits;
        return sign + mantissa + "e" +
            (exponent >= 0 ? "+" : "-") + Math.Abs(exponent)
                .ToString(CultureInfo.InvariantCulture);
    }

    // 💡 JSONを数値の正準表記で書き出す（キー順はそのまま）
    // 💡 整数のJsonNodeは原文のまま、有限でない数値はnull
    public static string CanonicalJsonText(JsonNode? node)
    {
        StringBuilder builder = new StringBuilder();
        WriteCanonicalJson(builder, node);
        return builder.ToString();
    }

    // 💡 正準表記のJSONを書き足す
    private static void WriteCanonicalJson(
        StringBuilder builder, JsonNode? node)
    {
        switch (node)
        {
            case null:
                builder.Append("null");
                return;
            case JsonObject obj:
                builder.Append('{');
                bool firstField = true;
                foreach (KeyValuePair<string, JsonNode?> field
                    in obj)
                {
                    if (!firstField)
                    {
                        builder.Append(',');
                    }
                    firstField = false;
                    WriteCanonicalJsonString(builder, field.Key);
                    builder.Append(':');
                    WriteCanonicalJson(builder, field.Value);
                }
                builder.Append('}');
                return;
            case JsonArray array:
                builder.Append('[');
                bool firstItem = true;
                foreach (JsonNode? item in array)
                {
                    if (!firstItem)
                    {
                        builder.Append(',');
                    }
                    firstItem = false;
                    WriteCanonicalJson(builder, item);
                }
                builder.Append(']');
                return;
            case JsonValue value:
                WriteCanonicalJsonValue(builder, value);
                return;
            default:
                builder.Append("null");
                return;
        }
    }

    // 💡 JSON文字列を正準表記で書き出す
    // 💡 非BMP文字は生のまま、孤立サロゲートだけ逃がす
    private static void WriteCanonicalJsonString(
        StringBuilder builder, string text)
    {
        builder.Append('"');
        for (int i = 0; i < text.Length; i++)
        {
            char c = text[i];
            switch (c)
            {
                case '"':
                    builder.Append("\\\"");
                    break;
                case '\\':
                    builder.Append("\\\\");
                    break;
                case '\b':
                    builder.Append("\\b");
                    break;
                case '\f':
                    builder.Append("\\f");
                    break;
                case '\n':
                    builder.Append("\\n");
                    break;
                case '\r':
                    builder.Append("\\r");
                    break;
                case '\t':
                    builder.Append("\\t");
                    break;
                default:
                    if (c < 0x20 ||
                        (char.IsHighSurrogate(c) &&
                            (i + 1 >= text.Length ||
                                !char.IsLowSurrogate(text[i + 1]))) ||
                        (char.IsLowSurrogate(c) &&
                            (i == 0 ||
                                !char.IsHighSurrogate(text[i - 1]))))
                    {
                        builder.Append("\\u");
                        builder.Append(((int)c).ToString("x4",
                            CultureInfo.InvariantCulture));
                    }
                    else
                    {
                        builder.Append(c);
                    }
                    break;
            }
        }
        builder.Append('"');
    }

    // 💡 JSON文字列を読む（孤立サロゲートも落とさない）
    private static string JsonElementString(JsonElement element)
    {
        try
        {
            return element.GetString() ?? "";
        }
        catch (InvalidOperationException)
        {
            string raw = element.GetRawText();
            StringBuilder builder = new StringBuilder();
            for (int i = 1; i < raw.Length - 1; i++)
            {
                char c = raw[i];
                if (c != '\\' || i + 1 >= raw.Length - 1)
                {
                    builder.Append(c);
                    continue;
                }
                char escaped = raw[++i];
                switch (escaped)
                {
                    case '"': builder.Append('"'); break;
                    case '\\': builder.Append('\\'); break;
                    case '/': builder.Append('/'); break;
                    case 'b': builder.Append('\b'); break;
                    case 'f': builder.Append('\f'); break;
                    case 'n': builder.Append('\n'); break;
                    case 'r': builder.Append('\r'); break;
                    case 't': builder.Append('\t'); break;
                    case 'u':
                        builder.Append((char)int.Parse(
                            raw.Substring(i + 1, 4),
                            NumberStyles.HexNumber,
                            CultureInfo.InvariantCulture));
                        i += 4;
                        break;
                    default: builder.Append(escaped); break;
                }
            }
            return builder.ToString();
        }
    }

    // 💡 JSONの単一値を正準表記で書き出す
    private static void WriteCanonicalJsonValue(
        StringBuilder builder, JsonValue value)
    {
        if (value.TryGetValue<JsonElement>(out JsonElement element))
        {
            switch (element.ValueKind)
            {
                case JsonValueKind.Number:
                    if (element.TryGetInt64(out long integer))
                    {
                        builder.Append(integer.ToString(
                            CultureInfo.InvariantCulture));
                    }
                    else if (element.TryGetUInt64(
                        out ulong unsigned))
                    {
                        builder.Append(unsigned.ToString(
                            CultureInfo.InvariantCulture));
                    }
                    else
                    {
                        builder.Append(NumberToText(
                            element.GetDouble()));
                    }
                    return;
                case JsonValueKind.String:
                    WriteCanonicalJsonString(builder,
                        JsonElementString(element));
                    return;
                case JsonValueKind.True:
                    builder.Append("true");
                    return;
                case JsonValueKind.False:
                    builder.Append("false");
                    return;
                default:
                    builder.Append("null");
                    return;
            }
        }
        if (value.TryGetValue<string>(out string? text))
        {
            WriteCanonicalJsonString(builder, text);
        }
        else if (value.TryGetValue<bool>(out bool flag))
        {
            builder.Append(flag ? "true" : "false");
        }
        else if (value.TryGetValue<long>(out long integer) &&
            value.GetValueKind() == JsonValueKind.Number &&
            IsIntegralNode(value))
        {
            builder.Append(integer.ToString(
                CultureInfo.InvariantCulture));
        }
        else if (value.TryGetValue<double>(out double number))
        {
            builder.Append(double.IsFinite(number)
                ? NumberToText(number)
                : "null");
        }
        else
        {
            builder.Append("null");
        }
    }

    // 💡 JsonValueが整数として作られたかどうか
    // 💡 小数で作られた1.0を整数と取り違えないための判定
    private static bool IsIntegralNode(JsonValue value)
    {
        string raw = value.ToJsonString();
        return raw.IndexOf('.') < 0 &&
            raw.IndexOf('E') < 0 && raw.IndexOf('e') < 0;
    }

    // 💡 条件として真かどうか
    public static bool Truthy(Value? value)
    {
        if (value == null)
        {
            return false;
        }
        switch (value.Kind)
        {
            case ValueKind.Null:
                return false;
            case ValueKind.Bool:
                return value.Bool;
            case ValueKind.Number:
                return value.Number != 0;
            case ValueKind.Text:
                return value.Text.Length > 0;
            case ValueKind.List:
                return value.Items.Count > 0;
            case ValueKind.Record:
                return value.Fields.Count > 0;
            default:
                return false;
        }
    }

    // 💡 値の深い等しさ
    public static bool DeepEquals(Value? left, Value? right,
        int depth = 0)
    {
        Value a = left ?? Value.Null;
        Value b = right ?? Value.Null;
        if (a.Kind != b.Kind)
        {
            return false;
        }
        if (depth > 100)
        {
            throw new SabaException(
                "値が深すぎるため比べられません。" +
                "リストやレコードの入れ子を確認してください。");
        }
        switch (a.Kind)
        {
            case ValueKind.Null:
                return true;
            case ValueKind.Bool:
                return a.Bool == b.Bool;
            case ValueKind.Number:
                return a.Number == b.Number;
            case ValueKind.Text:
                return a.Text == b.Text;
            case ValueKind.List:
                if (a.Items.Count != b.Items.Count)
                {
                    return false;
                }
                for (int i = 0; i < a.Items.Count; i++)
                {
                    if (!DeepEquals(a.Items[i], b.Items[i],
                        depth + 1))
                    {
                        return false;
                    }
                }
                return true;
            case ValueKind.Record:
                if (a.Fields.Count != b.Fields.Count)
                {
                    return false;
                }
                foreach (KeyValuePair<string, Value> field in
                    a.Fields)
                {
                    Value? other = b.Get(field.Key);
                    if (other == null ||
                        !DeepEquals(field.Value, other, depth + 1))
                    {
                        return false;
                    }
                }
                return true;
            default:
                return false;
        }
    }

    // 💡 文字列を文字（コードポイント）単位で比べる
    public static int CompareText(string left, string right)
    {
        using IEnumerator<Rune> a = left.EnumerateRunes()
            .GetEnumerator();
        using IEnumerator<Rune> b = right.EnumerateRunes()
            .GetEnumerator();
        while (true)
        {
            bool hasA = a.MoveNext();
            bool hasB = b.MoveNext();
            if (!hasA && !hasB)
            {
                return 0;
            }
            if (!hasA)
            {
                return -1;
            }
            if (!hasB)
            {
                return 1;
            }
            if (a.Current.Value != b.Current.Value)
            {
                return a.Current.Value < b.Current.Value ? -1 : 1;
            }
        }
    }

    // 💡 文字列の長さ（文字単位）
    public static int RuneCount(string text)
    {
        int count = 0;
        foreach (Rune rune in text.EnumerateRunes())
        {
            count++;
        }
        return count;
    }

    // 💡 メンション無効化（許可宣言がない限り既定で無効）
    public static string NeutralizeMentions(string text,
        List<string>? allow = null)
    {
        List<string> allowed = allow ?? new List<string>();
        if (!allowed.Contains("everyone"))
        {
            text = text.Replace("@everyone", "@ everyone");
        }
        if (!allowed.Contains("here") &&
            !allowed.Contains("everyone"))
        {
            text = text.Replace("@here", "@ here");
        }
        return text;
    }

    // 💡 打ち間違いの候補（近い名前が1件だけある場合）
    public static string Suggestion(string name,
        IEnumerable<string> candidates)
    {
        HashSet<string> seen = new HashSet<string>();
        List<string> close = new List<string>();
        int limit = Math.Max(1, RuneCount(name) / 3);
        foreach (string candidate in candidates)
        {
            if (!seen.Add(candidate))
            {
                continue;
            }
            if (Distance(name, candidate) <= limit)
            {
                close.Add(candidate);
            }
        }
        return close.Count == 1
            ? "もしかして " + close[0] + " ですか。"
            : "";
    }

    // 💡 編集距離（文字単位）
    private static int Distance(string a, string b)
    {
        List<int> ra = RuneValues(a);
        List<int> rb = RuneValues(b);
        int[,] dp = new int[ra.Count + 1, rb.Count + 1];
        for (int i = 0; i <= ra.Count; i++)
        {
            dp[i, 0] = i;
        }
        for (int j = 0; j <= rb.Count; j++)
        {
            dp[0, j] = j;
        }
        for (int i = 1; i <= ra.Count; i++)
        {
            for (int j = 1; j <= rb.Count; j++)
            {
                int cost = ra[i - 1] == rb[j - 1] ? 0 : 1;
                dp[i, j] = Math.Min(
                    Math.Min(dp[i - 1, j] + 1, dp[i, j - 1] + 1),
                    dp[i - 1, j - 1] + cost);
            }
        }
        return dp[ra.Count, rb.Count];
    }

    // 💡 文字列をコードポイントの列にする
    private static List<int> RuneValues(string text)
    {
        List<int> values = new List<int>();
        foreach (Rune rune in text.EnumerateRunes())
        {
            values.Add(rune.Value);
        }
        return values;
    }

    // 💡 IRの項目を読む（なければnull）
    public static Value? Field(Value? obj, string name)
    {
        return obj?.Get(name);
    }

    // 💡 IRの文字列項目を読む
    public static string StrField(Value? obj, string name,
        string fallback = "")
    {
        Value? value = Field(obj, name);
        return value != null && value.Kind == ValueKind.Text
            ? value.Text
            : fallback;
    }

    // 💡 IRのリスト項目を読む
    public static List<Value> ArrField(Value? obj, string name)
    {
        Value? value = Field(obj, name);
        return value != null && value.Kind == ValueKind.List
            ? value.Items
            : new List<Value>();
    }

    // 💡 IRの真偽値項目を読む
    public static bool BoolField(Value? obj, string name)
    {
        Value? value = Field(obj, name);
        return value != null && value.Kind == ValueKind.Bool &&
            value.Bool;
    }

    // 💡 IRの行番号を読む
    public static int LineOf(Value? obj)
    {
        Value? value = Field(obj, "line");
        if (value != null && value.Kind == ValueKind.Number)
        {
            int line = (int)Math.Truncate(value.Number);
            return line >= 1 ? line : 1;
        }
        return 1;
    }

    // 💡 IRの行番号を読む（無ければnull）
    public static int? LineOrNull(Value? obj)
    {
        Value? value = Field(obj, "line");
        if (value != null && value.Kind == ValueKind.Number)
        {
            return (int)Math.Truncate(value.Number);
        }
        return null;
    }

    // 💡 行番号付きの日本語エラーを作る
    public static SabaException ErrorAt(string message, Value? node)
    {
        return new SabaException(
            message + "（" + LineOf(node) + "行目）", LineOf(node));
    }

    // 💡 catch変数へ入れるエラーレコード（本体と同じ形）
    public static Value CatchRecord(Exception error, Value tryStmt)
    {
        string message;
        int? line = null;
        if (error is FlowException flow &&
            flow.Kind == FlowKind.Throw)
        {
            Value value = flow.FlowValue;
            // 💡 throwした値もmessageへ寄せる
            message = value.Kind == ValueKind.Record &&
                value.Has("message")
                ? ToText(value.Get("message")) : ToText(value);
            line = flow.Line;
        }
        else
        {
            message = error.Message;
            if (error is SabaException saba)
            {
                line = saba.Line;
            }
        }
        Value record = Value.NewRecord();
        record.Set("message", Value.FromText(message));
        record.Set("line", Value.FromNumber(
            line ?? LineOrNull(tryStmt) ?? 1));
        record.Set("filename", Value.FromText(""));
        return record;
    }
}

// 📌 実行範囲（変数と文脈）
internal sealed class Scope
{
    public Dictionary<string, Value> Vars { get; }
    public Dictionary<string, Value> Context { get; }

    public Scope(Dictionary<string, Value> vars,
        Dictionary<string, Value> context)
    {
        Vars = vars;
        Context = context;
    }
}

// 📌 中間表現の実行系本体
internal sealed partial class Vm
{
    // 💡 安全機構: 命令数上限は全実行系で共通
    private const int MaxSteps = 10000;
    // 💡 安全機構: ユーザー関数の再帰の深さ上限
    private const int MaxCallDepth = 256;
    private static readonly int[] SupportedVersions =
        new int[] { 1, 2, 3, 4, 5 };

    private readonly Value _ir;
    private readonly Dictionary<string, Value> _functions;
    internal readonly Value _storeData;
    internal readonly Value _sharedData;
    private readonly string? _storePath;
    private readonly string? _sharedStorePath;
    private readonly Value _pendingReminders;
    private int _steps;
    private int _callDepth;
    // 💡 IR v5: dry-run・ホスト境界・乱数・現在時刻
    internal bool DryRun { get; set; }
    internal IHost? Host { get; set; }
    // 💡 Botフォルダ。メディア・外部コマンドの相対パス基準
    internal string? BaseDir { get; set; }
    internal Dictionary<string, string> Environ { get; set; } =
        new Dictionary<string, string>();
    internal long RngState { get; set; } =
        (long)System.Security.Cryptography.RandomNumberGenerator
            .GetInt32(int.MaxValue);
    internal int HostCounter { get; set; }
    internal int MessageCounter { get; set; }
    internal Value? LastMessage { get; set; }
    internal bool InMessageEffect { get; set; }
    // 💡 サーバーごとのvoice状態と再生キュー（写し）
    internal Dictionary<string, Value> VoiceStatuses { get; } =
        new Dictionary<string, Value>();
    internal Dictionary<string, List<string>> VoiceQueues { get; } =
        new Dictionary<string, List<string>>();
    // 💡 storeビューは使い回す（毎イベントの再生成を避ける）
    private readonly Dictionary<string, Value> _storeViews =
        new Dictionary<string, Value>();
    internal string? StorePath { get { return _storePath; } }
    internal string? SharedStorePath
    {
        get { return _sharedStorePath; }
    }
    internal Value BotDecl
    {
        get { return Util.Field(_ir, "bot") ?? Value.NewRecord(); }
    }

    public List<Value> Actions { get; } = new List<Value>();
    public Value Ir
    {
        get { return _ir; }
    }

    // 💡 実接続で1イベント分の実行を始める（命令数上限は
    // 💡 イベントごとに数え直す。dry-runは全体で数える）
    public void BeginRun()
    {
        Actions.Clear();
        _steps = 0;
    }

    // 💡 未実行リマインダーの一覧（実接続の遅延実行用）
    public List<Value> PendingRemindersSnapshot()
    {
        return new List<Value>(_pendingReminders.Items);
    }

    // 💡 リマインダーを実行済みにして保存し直す
    public void CompleteReminder(Value record)
    {
        _pendingReminders.Items.Remove(record);
        SaveStore();
    }

    // 💡 storeを今すぐ保存する（実接続の終了・予約時）
    public void SaveStoreNow()
    {
        SaveStore();
    }

    public Vm(Value ir, string? storePath = null,
        string? sharedStorePath = null)
    {
        Value? format = Util.Field(ir, "format");
        if (format == null || format.Kind != ValueKind.Text ||
            format.Text != "sabalang-ir")
        {
            throw new SabaException(
                "中間表現の形式が違います: " +
                Display(format) + "（期待: sabalang-ir）");
        }
        Value? version = Util.Field(ir, "version");
        bool supported = false;
        if (version != null && version.Kind == ValueKind.Number &&
            version.Number == Math.Truncate(version.Number))
        {
            foreach (int candidate in SupportedVersions)
            {
                if ((int)version.Number == candidate)
                {
                    supported = true;
                }
            }
        }
        if (!supported)
        {
            throw new SabaException(
                "中間表現の版に対応していません: " +
                Display(version) + "（対応: 1, 2, 3, 4, 5）。" +
                "saba compile で作り直してください。");
        }
        _ir = ir;
        _functions = new Dictionary<string, Value>();
        foreach (Value fn in Util.ArrField(ir, "functions"))
        {
            string name = Util.StrField(fn, "name");
            if (name.Length > 0)
            {
                _functions[name] = fn;
            }
        }
        // 💡 storeは実行系が保持する。保存先はホストが
        // 💡 環境変数で指定した場合だけで、プログラムからは
        // 💡 場所が見えない
        _storePath = string.IsNullOrEmpty(storePath)
            ? null
            : storePath;
        _sharedStorePath = string.IsNullOrEmpty(sharedStorePath)
            ? null
            : sharedStorePath;
        _storeData = LoadStoreData(_storePath, false);
        _sharedData = LoadStoreData(_sharedStorePath, true);
        EnsureBucket(_storeData, "__histories__",
            ValueKind.Record);
        EnsureBucket(_sharedData, "__histories__",
            ValueKind.Record);
        _pendingReminders = EnsureBucket(_storeData,
            "__reminders__", ValueKind.List);
    }

    // 💡 エラー表示用の値
    private static string Display(Value? value)
    {
        return value == null ? "（なし）" : Util.ToText(value);
    }

    // 💡 storeの保存ファイルを読む（壊れていたら止める）
    private Value LoadStoreData(string? path, bool shared)
    {
        if (path == null)
        {
            return Value.NewRecord();
        }
        if (IsSqlitePath(path))
        {
            return SqliteStore.Load(this, path, shared);
        }
        if (!File.Exists(path))
        {
            return Value.NewRecord();
        }
        try
        {
            string text = File.ReadAllText(path, Encoding.UTF8);
            using JsonDocument document = JsonDocument.Parse(text);
            Value loaded = Util.FromJson(document.RootElement);
            if (loaded.Kind != ValueKind.Record)
            {
                throw new SabaException(StoreReadError());
            }
            return loaded;
        }
        catch (SabaException)
        {
            throw;
        }
        catch (Exception ex) when (
            ex is IOException || ex is UnauthorizedAccessException ||
            ex is JsonException || ex is FormatException)
        {
            throw new SabaException(StoreReadError());
        }
    }

    internal static bool IsSqlitePath(string? path)
    {
        if (path == null)
        {
            return false;
        }
        string lower = path.ToLowerInvariant();
        return lower.EndsWith(".db", StringComparison.Ordinal) ||
            lower.EndsWith(".sqlite", StringComparison.Ordinal) ||
            lower.EndsWith(".sqlite3", StringComparison.Ordinal);
    }

    // 💡 storeが読めないときの案内
    internal static string StoreReadError()
    {
        return "storeの保存ファイルを読めません。" +
            "壊れている場合は退避してから再実行してください。";
    }

    // 💡 store内の履歴・リマインダーの入れ物を用意する
    private static Value EnsureBucket(Value data, string name,
        ValueKind kind)
    {
        Value? existing = data.Get(name);
        if (existing == null)
        {
            Value created = kind == ValueKind.List
                ? Value.NewList()
                : Value.NewRecord();
            data.Set(name, created);
            return created;
        }
        if (existing.Kind != kind)
        {
            throw new SabaException(StoreReadError());
        }
        return existing;
    }

    internal Value HistoriesFor(string historyName)
    {
        bool shared = false;
        foreach (Value history in Util.ArrField(_ir, "histories"))
        {
            if (Util.StrField(history, "name") == historyName)
            {
                shared = Util.BoolField(history, "shared");
            }
        }
        return EnsureBucket(shared ? _sharedData : _storeData,
            "__histories__", ValueKind.Record);
    }

    internal bool HasSharedState()
    {
        if (Util.ArrField(BotDecl, "env_override").Count > 0)
        {
            return true;
        }
        foreach (Value store in Util.ArrField(_ir, "stores"))
        {
            foreach (Value field in Util.ArrField(store, "fields"))
            {
                if (Util.BoolField(field, "shared"))
                {
                    return true;
                }
            }
        }
        foreach (Value history in Util.ArrField(_ir, "histories"))
        {
            if (Util.BoolField(history, "shared"))
            {
                return true;
            }
        }
        return false;
    }

    internal void ValidateSharedStore()
    {
        if (!DryRun && Host != null && HasSharedState() &&
            _sharedStorePath == null)
        {
            throw new SabaException(
                "shared項目・共有履歴・env overrideには" +
                "SABA_SHARED_STORE_PATHの指定が必要です。" +
                "共有storeの保存先を設定してください。");
        }
    }

    // 💡 storeの実体を文脈（サーバー・メンバー）ごとに用意する
    private Value StoreFor(string scopeName,
        Dictionary<string, Value> context,
        Value? memberId = null, Value? guildId = null)
    {
        Value? decl = null;
        foreach (Value store in Util.ArrField(_ir, "stores"))
        {
            if (Util.StrField(store, "scope") == scopeName)
            {
                decl = store;
                break;
            }
        }
        if (decl == null)
        {
            throw new SabaException(
                scopeName + " のstoreが宣言されていません。" +
                "store " + scopeName +
                " { ... } を追加してください。");
        }
        string gid = guildId != null
            ? Util.ToText(guildId)
            : ContextId(context, "guild", "dry-run-guild");
        string mid = memberId != null
            ? Util.ToText(memberId)
            : ContextId(context, "member", "dry-run-member",
                "author");
        string key = scopeName == "global"
            ? "global"
            : scopeName == "guild"
                ? "guild:" + gid
                : "member:" + gid + ":" + mid;
        Value privateBucket = EnsureBucket(_storeData, key,
            ValueKind.Record);
        Value sharedBucket = EnsureBucket(_sharedData, key,
            ValueKind.Record);
        HashSet<string> sharedFields = new HashSet<string>();
        foreach (Value field in Util.ArrField(decl, "fields"))
        {
            if (Util.BoolField(field, "shared"))
            {
                sharedFields.Add(Util.StrField(field, "name"));
            }
        }
        if (sharedFields.Count > 0 && Host != null && !DryRun &&
            _sharedStorePath == null)
        {
            throw new SabaException(
                "shared項目にはSABA_SHARED_STORE_PATHの" +
                "指定が必要です。共有storeの保存先を" +
                "設定してください。");
        }
        string viewKey = scopeName + ":" + key;
        Value? cached;
        if (_storeViews.TryGetValue(viewKey, out cached))
        {
            return cached;
        }
        Value view = Value.NewRecord();
        foreach (Value field in Util.ArrField(decl, "fields"))
        {
            string name = Util.StrField(field, "name");
            if (name.Length == 0)
            {
                continue;
            }
            Value bucket = sharedFields.Contains(name)
                ? sharedBucket
                : privateBucket;
            if (!bucket.Has(name))
            {
                Value? fallback = Util.BoolField(field,
                        "has_default")
                    ? Util.Field(field, "default")
                    : null;
                bucket.Set(name, fallback == null
                    ? Value.Null
                    : fallback.DeepClone());
            }
            view.Fields.Add(new KeyValuePair<string, Value>(
                name, bucket.Get(name)!));
        }
        view.OnSet = (name, value) =>
        {
            Value bucket = sharedFields.Contains(name)
                ? sharedBucket
                : privateBucket;
            bucket.Set(name, value);
        };
        _storeViews[viewKey] = view;
        return view;
    }

    // 💡 文脈からサーバー・メンバーのIDを読む
    private static string ContextId(
        Dictionary<string, Value> context, string name,
        string fallback, string? alternate = null)
    {
        string[] names = alternate == null
            ? new string[] { name }
            : new string[] { name, alternate };
        foreach (string candidate in names)
        {
            Value target;
            if (!context.TryGetValue(candidate, out target))
            {
                continue;
            }
            Value? id = Util.Field(target, "id");
            if (id != null && id.Kind != ValueKind.Null)
            {
                return Util.ToText(id);
            }
        }
        return fallback;
    }

    // 💡 文脈へstoreを差し込んだ実行範囲を作る
    private Scope MakeScope(Dictionary<string, Value> context)
    {
        Dictionary<string, Value> vars =
            new Dictionary<string, Value>(context);
        // 💡 voice状態の写しを差し込む
        Value? guild;
        context.TryGetValue("guild", out guild);
        Value? providedVoice;
        context.TryGetValue("voice", out providedVoice);
        vars["voice"] = VoiceStatusFor(
            Util.StrField(guild, "id"), providedVoice);
        foreach (Value store in Util.ArrField(_ir, "stores"))
        {
            string scopeName = Util.StrField(store, "scope");
            if (scopeName.Length > 0)
            {
                vars[scopeName + "_store"] =
                    StoreFor(scopeName, context);
            }
        }
        return new Scope(vars, context);
    }

    // 💡 保存先が指定されている場合だけstoreを書き戻す
    private void SaveStore()
    {
        SaveStoreData(_storePath, _storeData, false);
        SaveStoreData(_sharedStorePath, _sharedData, true);
    }

    private void SaveStoreData(string? path, Value data,
        bool shared)
    {
        if (path == null)
        {
            return;
        }
        if (IsSqlitePath(path))
        {
            SqliteStore.Save(this, path, data, shared);
            return;
        }
        string tmpPath = path + ".tmp";
        try
        {
            string? directory = Path.GetDirectoryName(
                Path.GetFullPath(path));
            if (!string.IsNullOrEmpty(directory))
            {
                Directory.CreateDirectory(directory);
            }
            JsonNode? json = Util.ToJson(data);
            string text = json == null
                ? "{}"
                : Util.CanonicalJsonText(json);
            File.WriteAllText(tmpPath, text, new UTF8Encoding(false));
            if (!OperatingSystem.IsWindows())
            {
                File.SetUnixFileMode(tmpPath,
                    UnixFileMode.UserRead | UnixFileMode.UserWrite);
            }
            File.Move(tmpPath, path, true);
        }
        catch (Exception ex) when (
            ex is IOException || ex is UnauthorizedAccessException)
        {
            try
            {
                if (File.Exists(tmpPath))
                {
                    File.Delete(tmpPath);
                }
            }
            catch (Exception cleanupEx) when (
                cleanupEx is IOException ||
                cleanupEx is UnauthorizedAccessException)
            {
                // 💡 後片付けの失敗は元のエラーを優先する
            }
            throw new SabaException(
                "storeの保存ファイルへ書けません。" +
                "保存先を確認してください。");
        }
    }

    // 💡 JSON出力の形式（日本語をそのまま出す）
    public static JsonSerializerOptions JsonOptions()
    {
        return new JsonSerializerOptions
        {
            Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping,
        };
    }

    // 💡 イベントハンドラを実行する
    public List<Value> RunHandler(string eventName,
        Dictionary<string, Value> context, string? targetId = null)
    {
        foreach (Value handler in Util.ArrField(_ir, "handlers"))
        {
            if (Util.StrField(handler, "event") != eventName)
            {
                continue;
            }
            if (targetId != null)
            {
                Value? target = Util.Field(handler, "target_id");
                if (target == null ||
                    target.Kind != ValueKind.Text ||
                    target.Text != targetId)
                {
                    continue;
                }
            }
            RunBody(Util.ArrField(handler, "body"),
                MakeScope(context));
        }
        SaveStore();
        return Actions;
    }

    // 💡 制限判定を挟めるようハンドラ宣言1件だけ実行する
    public List<Value> RunHandlerDecl(Value handler,
        Dictionary<string, Value> context)
    {
        RunBody(Util.ArrField(handler, "body"), MakeScope(context));
        SaveStore();
        return Actions;
    }

    // 💡 autocomplete関数を評価する
    public Value RunAutocomplete(string functionName,
        List<Value> args, Dictionary<string, Value> context)
    {
        Value function;
        if (!_functions.TryGetValue(functionName, out function))
        {
            throw new SabaException(
                "autocomplete関数がありません: " + functionName);
        }
        Scope scope = MakeScope(context);
        Value result = CallFunction(functionName, function, args,
            scope, function);
        SaveStore();
        return result;
    }

    // 💡 per_guild scheduleをギルドごとに実行する
    public List<Value> RunSchedulePerGuild(string name,
        List<Value> guilds, Dictionary<string, Value> context)
    {
        Value? schedule = null;
        foreach (Value candidate in Util.ArrField(_ir, "schedules"))
        {
            if (Util.StrField(candidate, "name") == name)
            {
                schedule = candidate;
            }
        }
        if (schedule == null || !Util.BoolField(schedule,
                "per_guild") || guilds.Count == 0)
        {
            return RunSchedule(name, context);
        }
        foreach (Value guild in guilds)
        {
            Dictionary<string, Value> copy =
                new Dictionary<string, Value>(context);
            copy["guild"] = guild;
            RunBody(Util.ArrField(schedule, "body"),
                MakeScope(copy));
        }
        SaveStore();
        return Actions;
    }

    // 💡 モーダル送信を実行する（入力値は名前で参照できる）
    public List<Value> RunModal(string modalId,
        Dictionary<string, Value> values,
        Dictionary<string, Value> context)
    {
        Dictionary<string, Value> merged =
            new Dictionary<string, Value>(context);
        foreach (KeyValuePair<string, Value> pair in values)
        {
            merged[pair.Key] = pair.Value;
        }
        return RunHandler("modal", merged, modalId);
    }

    // 💡 定時実行を1件実行する
    public List<Value> RunSchedule(string name,
        Dictionary<string, Value> context)
    {
        List<string> names = new List<string>();
        foreach (Value schedule in Util.ArrField(_ir, "schedules"))
        {
            names.Add(Util.StrField(schedule, "name"));
            if (Util.StrField(schedule, "name") == name)
            {
                RunBody(Util.ArrField(schedule, "body"),
                    MakeScope(context));
                SaveStore();
                return Actions;
            }
        }
        throw new SabaException(
            "scheduleがありません: " + name + "。" +
            Util.Suggestion(name, names));
    }

    // 💡 スラッシュコマンドを1件実行する（サブコマンドは空白区切り）
    public List<Value> RunCommand(string name,
        Dictionary<string, Value> options,
        Dictionary<string, Value> context)
    {
        List<string> names = new List<string>();
        foreach (Value command in Util.ArrField(_ir, "commands"))
        {
            string qualified = QualifiedName(command);
            names.Add(qualified);
            if (qualified != name &&
                Util.StrField(command, "name") != name)
            {
                continue;
            }
            Scope scope = MakeScope(context);
            ApplyOptions(command, options, scope, true);
            RunBody(Util.ArrField(command, "body"), scope);
            SaveStore();
            return Actions;
        }
        throw new SabaException(
            "コマンドがありません: " + name + "。" +
            Util.Suggestion(name, names));
    }

    // 💡 コマンドの修飾名（pathを空白でつないだ形）
    private static string QualifiedName(Value command)
    {
        List<string> path = new List<string>();
        foreach (Value part in Util.ArrField(command, "path"))
        {
            path.Add(Util.ToText(part));
        }
        return path.Count > 0
            ? string.Join(" ", path)
            : Util.StrField(command, "name");
    }

    // 💡 オプション値を実行範囲へ入れる
    private static void ApplyOptions(Value command,
        Dictionary<string, Value> options, Scope scope,
        bool slash = false)
    {
        foreach (Value option in Util.ArrField(command, "options"))
        {
            string name = Util.StrField(option, "name");
            if (name.Length == 0)
            {
                continue;
            }
            Value given;
            if (options.TryGetValue(name, out given))
            {
                scope.Vars[name] = given;
            }
            else if (Util.BoolField(option, "has_default"))
            {
                Value? fallback = Util.Field(option, "default");
                scope.Vars[name] = fallback == null
                    ? Value.Null
                    : fallback.DeepClone();
            }
            else if (slash)
            {
                scope.Vars[name] = Value.Null;
            }
        }
    }

    // 💡 コンテキストメニューを1件実行する
    public List<Value> RunContextMenu(string name,
        Dictionary<string, Value> context, string? kind = null)
    {
        List<string> names = new List<string>();
        foreach (Value command in
            Util.ArrField(_ir, "context_menus"))
        {
            names.Add(Util.StrField(command, "name"));
            if (Util.StrField(command, "name") != name ||
                (kind != null &&
                    Util.StrField(command, "kind") != kind))
            {
                continue;
            }
            RunBody(Util.ArrField(command, "body"),
                MakeScope(context));
            SaveStore();
            return Actions;
        }
        throw new SabaException(
            "コンテキストメニューがありません: " + name + "。" +
            Util.Suggestion(name, names));
    }

    // 💡 プレフィックスコマンドを名前か別名で1件実行する
    public List<Value> RunPrefixCommand(string name,
        Dictionary<string, Value> options,
        Dictionary<string, Value> context)
    {
        List<string> names = new List<string>();
        foreach (Value command in
            Util.ArrField(_ir, "prefix_commands"))
        {
            names.Add(Util.StrField(command, "name"));
            bool matched = Util.StrField(command, "name") == name;
            foreach (Value alias in Util.ArrField(command, "aliases"))
            {
                names.Add(Util.ToText(alias));
                if (Util.ToText(alias) == name)
                {
                    matched = true;
                }
            }
            if (!matched)
            {
                continue;
            }
            Scope scope = MakeScope(context);
            ApplyOptions(command, options, scope);
            RunBody(Util.ArrField(command, "body"), scope);
            SaveStore();
            return Actions;
        }
        throw new SabaException(
            "プレフィックスコマンドがありません: " + name + "。" +
            Util.Suggestion(name, names));
    }

    // 💡 リマインダー本体を1件実行する
    public List<Value> RunReminder(string name, List<Value> args,
        Dictionary<string, Value> context)
    {
        List<string> names = new List<string>();
        foreach (Value decl in Util.ArrField(_ir, "reminders"))
        {
            names.Add(Util.StrField(decl, "name"));
            if (Util.StrField(decl, "name") != name)
            {
                continue;
            }
            Scope scope = MakeScope(context);
            List<Value> parameters = Util.ArrField(decl, "params");
            for (int i = 0; i < parameters.Count; i++)
            {
                scope.Vars[Util.ToText(parameters[i])] =
                    i < args.Count ? args[i] : Value.Null;
            }
            RunBody(Util.ArrField(decl, "body"), scope);
            SaveStore();
            return Actions;
        }
        throw new SabaException(
            "reminderがありません: " + name + "。" +
            Util.Suggestion(name, names));
    }

    // 💡 任意項目の式を評価する（なければnull）
    private Value ExprOrNull(Value? expr, Scope scope)
    {
        return expr == null || expr.Kind == ValueKind.Null
            ? Value.Null
            : Expr(expr, scope);
    }

    // 💡 任意項目の式をメンション無効化付き文字列にする
    private Value NeutralizedOrNull(Value? expr, Scope scope,
        List<string> allow)
    {
        return expr == null || expr.Kind == ValueKind.Null
            ? Value.Null
            : Value.FromText(Util.NeutralizeMentions(
                Util.ToText(Expr(expr, scope)), allow));
    }

    // 💡 数値項目を読む（なければ既定値）
    private static Value NumberOrDefault(Value? value, double fallback)
    {
        return value != null && value.Kind == ValueKind.Number
            ? value.DeepClone()
            : Value.FromNumber(fallback);
    }

    // 💡 layout内のボタンをPython参照実装と同じ形にする
    private Value LayoutButton(Value button, Scope scope,
        List<string> allow)
    {
        Value entry = Value.NewRecord();
        entry.Set("kind", Value.FromText("button"));
        entry.Set("id", Value.FromText(Util.StrField(button, "id")));
        entry.Set("label", Value.FromText(
            Util.NeutralizeMentions(Util.ToText(
                ExprOrNull(Util.Field(button, "label"), scope)),
                allow)));
        string style = Util.StrField(button, "style", "primary");
        entry.Set("style", Value.FromText(
            style.Length > 0 ? style : "primary"));
        entry.Set("url",
            ExprOrNull(Util.Field(button, "url"), scope));
        entry.Set("emoji",
            ExprOrNull(Util.Field(button, "emoji"), scope));
        entry.Set("disabled", Value.FromBool(
            Util.BoolField(button, "disabled")));
        entry.Set("persistent", Value.FromBool(
            Util.BoolField(button, "persistent")));
        return entry;
    }

    // 💡 layout内の選択メニューをPython参照実装と同じ形にする
    private Value LayoutSelect(Value select, Scope scope,
        List<string> allow)
    {
        Value options = Value.NewList();
        foreach (Value option in Util.ArrField(select, "options"))
        {
            Value entry = Value.NewRecord();
            entry.Set("value", Value.FromText(Util.ToText(
                ExprOrNull(Util.Field(option, "value"), scope))));
            entry.Set("label", Value.FromText(
                Util.NeutralizeMentions(Util.ToText(
                    ExprOrNull(Util.Field(option, "label"), scope)),
                    allow)));
            entry.Set("description", NeutralizedOrNull(
                Util.Field(option, "description"), scope, allow));
            entry.Set("emoji",
                ExprOrNull(Util.Field(option, "emoji"), scope));
            entry.Set("default", Value.FromBool(
                Util.BoolField(option, "default")));
            options.Items.Add(entry);
        }
        string kind = Util.StrField(select, "kind", "string");
        if (kind.Length == 0)
        {
            kind = "string";
        }
        Value defaultValues = Value.NewList();
        Value? defaultExpr = Util.Field(select, "default");
        if (defaultExpr != null &&
            defaultExpr.Kind != ValueKind.Null)
        {
            Value raw = Expr(defaultExpr, scope);
            if (raw.Kind == ValueKind.List)
            {
                defaultValues.Items.AddRange(raw.Items);
            }
            else
            {
                defaultValues.Items.Add(raw);
            }
            if (kind == "string")
            {
                List<string> texts = new List<string>();
                Value converted = Value.NewList();
                foreach (Value item in defaultValues.Items)
                {
                    string text = Util.ToText(item);
                    texts.Add(text);
                    converted.Items.Add(Value.FromText(text));
                }
                defaultValues = converted;
                foreach (Value option in options.Items)
                {
                    option.Set("default", Value.FromBool(
                        texts.Contains(Util.ToText(
                            option.Get("value")))));
                }
            }
        }
        Value channelTypes = Value.NewList();
        foreach (Value channelType in
            Util.ArrField(select, "channel_types"))
        {
            channelTypes.Items.Add(channelType.DeepClone());
        }
        Value entry2 = Value.NewRecord();
        entry2.Set("kind", Value.FromText("select"));
        entry2.Set("select_kind", Value.FromText(kind));
        entry2.Set("id", Value.FromText(Util.StrField(select, "id")));
        entry2.Set("placeholder", NeutralizedOrNull(
            Util.Field(select, "placeholder"), scope, allow));
        entry2.Set("options", options);
        entry2.Set("channel_types", channelTypes);
        entry2.Set("default_values", defaultValues);
        entry2.Set("min_values", NumberOrDefault(
            Util.Field(select, "min_values"), 1));
        entry2.Set("max_values", NumberOrDefault(
            Util.Field(select, "max_values"), 1));
        entry2.Set("disabled", Value.FromBool(
            Util.BoolField(select, "disabled")));
        entry2.Set("persistent", Value.FromBool(
            Util.BoolField(select, "persistent")));
        return entry2;
    }

    // 💡 Components V2レイアウトをPython参照実装と同じ形で評価する
    private Value LayoutEval(Value layout, Scope scope,
        List<string> allow)
    {
        int count = 0;
        int textTotal = 0;
        Value Option(Value item, string key)
        {
            Value? options = Util.Field(item, "options");
            Value? raw = Util.Field(options, key);
            return raw == null || raw.Kind == ValueKind.Null
                ? Value.Null
                : Expr(raw, scope);
        }
        void CheckUrl(string url, Value item, string what)
        {
            bool ok = url.StartsWith("https://",
                    StringComparison.Ordinal) ||
                url.StartsWith("http://",
                    StringComparison.Ordinal) ||
                url.StartsWith("attachment://",
                    StringComparison.Ordinal);
            if (!ok || Util.RuneCount(url) > 2048)
            {
                throw Util.ErrorAt(
                    what + " は https:// か http:// で始まるURLに" +
                    "してください。", item);
            }
        }
        Value Walk(Value item)
        {
            count++;
            string kind = Util.StrField(item, "kind");
            if (kind == "container")
            {
                Value rawColor = Option(item, "color");
                Value color = Value.Null;
                if (rawColor.Kind != ValueKind.Null)
                {
                    string text = Util.ToText(rawColor);
                    bool valid = text.Length == 7 && text[0] == '#';
                    if (valid)
                    {
                        foreach (char c in text.Substring(1))
                        {
                            if (!Uri.IsHexDigit(c))
                            {
                                valid = false;
                            }
                        }
                    }
                    if (!valid)
                    {
                        throw Util.ErrorAt(
                            "color は #RRGGBB の形で書いてください。",
                            item);
                    }
                    color = Value.FromNumber(Convert.ToInt32(
                        text.Substring(1), 16));
                }
                Value children = Value.NewList();
                foreach (Value child in
                    Util.ArrField(item, "children"))
                {
                    children.Items.Add(Walk(child));
                }
                Value entry = Value.NewRecord();
                entry.Set("kind", Value.FromText("container"));
                entry.Set("color", color);
                entry.Set("spoiler", Value.FromBool(
                    Util.Truthy(Option(item, "spoiler"))));
                entry.Set("children", children);
                return entry;
            }
            if (kind == "text")
            {
                string text = Util.NeutralizeMentions(
                    Util.ToText(ExprOrNull(
                        Util.Field(item, "value"), scope)), allow);
                textTotal += Util.RuneCount(text);
                if (text.Length == 0)
                {
                    throw Util.ErrorAt(
                        "layout の text が空です。", item);
                }
                Value entry = Value.NewRecord();
                entry.Set("kind", Value.FromText("text"));
                entry.Set("content", Value.FromText(text));
                return entry;
            }
            if (kind == "separator")
            {
                Value visible = Option(item, "visible");
                Value spacing = Option(item, "spacing");
                Value entry = Value.NewRecord();
                entry.Set("kind", Value.FromText("separator"));
                entry.Set("visible", Value.FromBool(
                    visible.Kind == ValueKind.Null ||
                    Util.Truthy(visible)));
                entry.Set("spacing", Value.FromText(
                    Util.Truthy(spacing)
                        ? Util.ToText(spacing)
                        : "small"));
                return entry;
            }
            if (kind == "section")
            {
                Value children = Value.NewList();
                foreach (Value child in
                    Util.ArrField(item, "children"))
                {
                    children.Items.Add(Walk(child));
                }
                Value? accessory = Util.Field(item, "accessory");
                Value? button = Util.Field(accessory, "button");
                Value? accessoryItem = Util.Field(accessory, "item");
                Value accessoryData;
                if (button != null &&
                    button.Kind == ValueKind.Record)
                {
                    count++;
                    accessoryData = LayoutButton(button, scope, allow);
                }
                else if (accessoryItem != null &&
                    accessoryItem.Kind == ValueKind.Record)
                {
                    accessoryData = Walk(accessoryItem);
                }
                else
                {
                    throw Util.ErrorAt(
                        "section のアクセサリがありません。", item);
                }
                Value entry = Value.NewRecord();
                entry.Set("kind", Value.FromText("section"));
                entry.Set("children", children);
                entry.Set("accessory", accessoryData);
                return entry;
            }
            if (kind == "thumbnail" || kind == "image")
            {
                string what = kind == "thumbnail"
                    ? "thumbnail"
                    : "gallery の image";
                string url = Util.ToText(ExprOrNull(
                    Util.Field(item, "value"), scope));
                CheckUrl(url, item, what);
                Value rawDescription = Option(item, "description");
                Value description = Value.Null;
                if (rawDescription.Kind != ValueKind.Null)
                {
                    string text = Util.NeutralizeMentions(
                        Util.ToText(rawDescription), allow);
                    if (Util.RuneCount(text) > 1024)
                    {
                        throw Util.ErrorAt(
                            kind + " の description は1024文字以内に" +
                            "してください。", item);
                    }
                    description = Value.FromText(text);
                }
                Value entry = Value.NewRecord();
                entry.Set("kind", Value.FromText(kind));
                entry.Set("url", Value.FromText(url));
                entry.Set("description", description);
                entry.Set("spoiler", Value.FromBool(
                    Util.Truthy(Option(item, "spoiler"))));
                return entry;
            }
            if (kind == "gallery")
            {
                Value children = Value.NewList();
                foreach (Value child in
                    Util.ArrField(item, "children"))
                {
                    children.Items.Add(Walk(child));
                }
                Value entry = Value.NewRecord();
                entry.Set("kind", Value.FromText("gallery"));
                entry.Set("children", children);
                return entry;
            }
            if (kind == "action_row")
            {
                Value buttons = Value.NewList();
                foreach (Value button in
                    Util.ArrField(item, "buttons"))
                {
                    count++;
                    buttons.Items.Add(
                        LayoutButton(button, scope, allow));
                }
                Value selects = Value.NewList();
                foreach (Value select in
                    Util.ArrField(item, "selects"))
                {
                    count++;
                    selects.Items.Add(
                        LayoutSelect(select, scope, allow));
                }
                Value entry = Value.NewRecord();
                entry.Set("kind", Value.FromText("action_row"));
                entry.Set("buttons", buttons);
                entry.Set("selects", selects);
                return entry;
            }
            throw Util.ErrorAt("知らない layout 部品です。", item);
        }
        Value items = Value.NewList();
        foreach (Value item in Util.ArrField(layout, "items"))
        {
            items.Items.Add(Walk(item));
        }
        if (count > 40)
        {
            throw Util.ErrorAt(
                "layout の部品は合計40件までです。", layout);
        }
        if (textTotal > 4000)
        {
            throw Util.ErrorAt(
                "layout の text は合計4000文字以内にしてください。",
                layout);
        }
        Value result = Value.NewRecord();
        result.Set("kind", Value.FromText("layout"));
        result.Set("items", items);
        return result;
    }

    // 💡 payloadを評価してアクションへ載せる形にする
    private Value? Payload(Value? raw, Scope scope)
    {
        if (raw == null || raw.Kind != ValueKind.Record)
        {
            return null;
        }
        List<string> allow = new List<string>();
        Value allowValues = Value.NewList();
        foreach (Value item in Util.ArrField(raw, "allow_mentions"))
        {
            allow.Add(Util.ToText(item));
            allowValues.Items.Add(Value.FromText(Util.ToText(item)));
        }
        Value embeds = Value.NewList();
        foreach (Value embed in Util.ArrField(raw, "embeds"))
        {
            Value item = Value.NewRecord();
            foreach (Value pair in Util.ArrField(embed, "items"))
            {
                if (pair.Kind != ValueKind.List ||
                    pair.Items.Count < 2)
                {
                    continue;
                }
                Value evaluated = Expr(pair.Items[1], scope);
                if (evaluated.Kind == ValueKind.Text)
                {
                    evaluated = Value.FromText(
                        Util.NeutralizeMentions(
                            evaluated.Text, allow));
                }
                item.Set(Util.ToText(pair.Items[0]), evaluated);
            }
            Value fields = Value.NewList();
            foreach (Value field in Util.ArrField(embed, "fields"))
            {
                Value nameExpr = Util.Field(field, "name")
                    ?? Value.Null;
                Value valueExpr = Util.Field(field, "value")
                    ?? Value.Null;
                Value entry = Value.NewRecord();
                entry.Set("name", Value.FromText(
                    Util.NeutralizeMentions(
                        Util.ToText(Expr(nameExpr, scope)), allow)));
                entry.Set("value", Value.FromText(
                    Util.NeutralizeMentions(
                        Util.ToText(Expr(valueExpr, scope)), allow)));
                entry.Set("inline", Value.FromBool(
                    Util.BoolField(field, "inline")));
                fields.Items.Add(entry);
            }
            item.Set("fields", fields);
            embeds.Items.Add(item);
        }
        Value buttons = Value.NewList();
        foreach (Value button in Util.ArrField(raw, "buttons"))
        {
            Value labelExpr = Util.Field(button, "label")
                ?? Value.Null;
            Value? urlExpr = Util.Field(button, "url");
            Value? emojiExpr = Util.Field(button, "emoji");
            string style = Util.StrField(button, "style", "primary");
            Value entry = Value.NewRecord();
            entry.Set("id",
                Value.FromText(Util.StrField(button, "id")));
            entry.Set("label", Value.FromText(
                Util.NeutralizeMentions(
                    Util.ToText(Expr(labelExpr, scope)), allow)));
            entry.Set("style", Value.FromText(
                style.Length > 0 ? style : "primary"));
            entry.Set("url", urlExpr == null ||
                urlExpr.Kind == ValueKind.Null
                ? Value.Null
                : Expr(urlExpr, scope));
            entry.Set("emoji", emojiExpr == null ||
                emojiExpr.Kind == ValueKind.Null
                ? Value.Null
                : Expr(emojiExpr, scope));
            entry.Set("disabled", Value.FromBool(
                Util.BoolField(button, "disabled")));
            entry.Set("persistent", Value.FromBool(
                Util.BoolField(button, "persistent")));
            buttons.Items.Add(entry);
        }
        // 💡 IR v4: 選択メニュー（Node.js実行系とキー順をそろえる）
        Value selects = Value.NewList();
        foreach (Value select in Util.ArrField(raw, "selects"))
        {
            Value options = Value.NewList();
            foreach (Value option in Util.ArrField(select, "options"))
            {
                Value entry = Value.NewRecord();
                entry.Set("value",
                    ExprOrNull(Util.Field(option, "value"), scope));
                entry.Set("label", Value.FromText(
                    Util.NeutralizeMentions(Util.ToText(
                        ExprOrNull(Util.Field(option, "label"),
                            scope)), allow)));
                entry.Set("description", NeutralizedOrNull(
                    Util.Field(option, "description"), scope, allow));
                entry.Set("emoji",
                    ExprOrNull(Util.Field(option, "emoji"), scope));
                entry.Set("default", Value.FromBool(
                    Util.BoolField(option, "default")));
                options.Items.Add(entry);
            }
            Value channelTypes = Value.NewList();
            foreach (Value channelType in
                Util.ArrField(select, "channel_types"))
            {
                channelTypes.Items.Add(channelType.DeepClone());
            }
            string selectKind = Util.StrField(select, "kind",
                "string");
            Value selectEntry = Value.NewRecord();
            selectEntry.Set("id",
                Value.FromText(Util.StrField(select, "id")));
            selectEntry.Set("kind", Value.FromText(
                selectKind.Length > 0 ? selectKind : "string"));
            selectEntry.Set("placeholder", NeutralizedOrNull(
                Util.Field(select, "placeholder"), scope, allow));
            selectEntry.Set("options", options);
            selectEntry.Set("min_values", NumberOrDefault(
                Util.Field(select, "min_values"), 1));
            selectEntry.Set("max_values", NumberOrDefault(
                Util.Field(select, "max_values"), 1));
            selectEntry.Set("disabled", Value.FromBool(
                Util.BoolField(select, "disabled")));
            selectEntry.Set("persistent", Value.FromBool(
                Util.BoolField(select, "persistent")));
            selectEntry.Set("channel_types", channelTypes);
            selectEntry.Set("default",
                ExprOrNull(Util.Field(select, "default"), scope));
            selects.Items.Add(selectEntry);
        }
        // 💡 IR v4: 投票
        Value poll = Value.Null;
        Value? rawPoll = Util.Field(raw, "poll");
        if (rawPoll != null && rawPoll.Kind == ValueKind.Record)
        {
            Value answers = Value.NewList();
            foreach (Value answer in Util.ArrField(rawPoll,
                "answers"))
            {
                Value entry = Value.NewRecord();
                entry.Set("text", Value.FromText(
                    Util.NeutralizeMentions(Util.ToText(
                        ExprOrNull(Util.Field(answer, "text"),
                            scope)), allow)));
                entry.Set("emoji",
                    ExprOrNull(Util.Field(answer, "emoji"), scope));
                answers.Items.Add(entry);
            }
            poll = Value.NewRecord();
            poll.Set("question", NeutralizedOrNull(
                Util.Field(rawPoll, "question"), scope, allow));
            poll.Set("answers", answers);
            poll.Set("duration_hours", ExprOrNull(
                Util.Field(rawPoll, "duration_hours"), scope));
            poll.Set("multiple", Value.FromBool(
                Util.BoolField(rawPoll, "multiple")));
        }
        // 💡 IR v4: 返信参照・ステッカー・メディアURL
        Value reference =
            ExprOrNull(Util.Field(raw, "reference"), scope);
        Value stickers = Value.NewList();
        foreach (Value stickerExpr in Util.ArrField(raw, "stickers"))
        {
            stickers.Items.Add(Expr(stickerExpr, scope));
        }
        Value mediaUrls = Value.NewList();
        foreach (Value media in Util.ArrField(raw, "media_urls"))
        {
            Value pair = Value.NewList();
            if (media.Kind == ValueKind.List &&
                media.Items.Count >= 2)
            {
                pair.Items.Add(media.Items[0].DeepClone());
                pair.Items.Add(Value.FromText(
                    Util.ToText(Expr(media.Items[1], scope))));
            }
            mediaUrls.Items.Add(pair);
        }
        // 💡 IR v4: ページ送り（各ページはcontentとembeds）
        Value pages = Value.NewList();
        foreach (Value page in Util.ArrField(raw, "pages"))
        {
            Value synthetic = Value.NewRecord();
            Value? pageEmbeds = Util.Field(page, "embeds");
            synthetic.Set("embeds", pageEmbeds == null
                ? Value.NewList()
                : pageEmbeds);
            Value? rawAllow = Util.Field(raw, "allow_mentions");
            synthetic.Set("allow_mentions", rawAllow == null
                ? Value.NewList()
                : rawAllow);
            Value pageContent = NeutralizedOrNull(
                Util.Field(page, "content"), scope, allow);
            Value? evaluatedPage = Payload(synthetic, scope);
            Value entry = Value.NewRecord();
            entry.Set("content", pageContent);
            Value? evaluatedEmbeds =
                Util.Field(evaluatedPage, "embeds");
            entry.Set("embeds", evaluatedEmbeds == null
                ? Value.NewList()
                : evaluatedEmbeds);
            pages.Items.Add(entry);
        }
        Value? contentExpr = Util.Field(raw, "content");
        Value content = contentExpr == null ||
            contentExpr.Kind == ValueKind.Null
            ? Value.Null
            : Value.FromText(Util.NeutralizeMentions(
                Util.ToText(Expr(contentExpr, scope)), allow));
        Value targets = Value.NewList();
        foreach (Value target in Util.ArrField(raw, "allow_targets"))
        {
            targets.Items.Add(Expr(target, scope));
        }
        Value? timeout = Util.Field(raw, "timeout");
        Value payload = Value.NewRecord();
        payload.Set("content", content);
        payload.Set("embeds", embeds);
        payload.Set("buttons", buttons);
        payload.Set("selects", selects);
        payload.Set("poll", poll);
        payload.Set("reference", reference);
        payload.Set("stickers", stickers);
        payload.Set("media_urls", mediaUrls);
        payload.Set("pages", pages);
        // 💡 layoutが無いときはキー自体を出さない
        Value? rawLayout = Util.Field(raw, "layout");
        if (rawLayout != null && rawLayout.Kind == ValueKind.Record)
        {
            payload.Set("layout", LayoutEval(rawLayout, scope, allow));
        }
        payload.Set("timeout", timeout == null
            ? Value.Null
            : timeout.DeepClone());
        payload.Set("owner_only", Value.FromBool(
            Util.BoolField(raw, "owner_only")));
        // 🔕 silentは通知抑制の指定（欠落・falseは通常送信）
        payload.Set("silent", Value.FromBool(
            Util.BoolField(raw, "silent")));
        payload.Set("allow_mentions", allowValues);
        payload.Set("allow_targets", targets);
        Value attachments = Value.NewList();
        foreach (Value attachmentExpr in
            Util.ArrField(raw, "attachments"))
        {
            attachments.Items.Add(
                HostSummary(Expr(attachmentExpr, scope)));
        }
        payload.Set("attachments", attachments);
        payload.Set("clear_attachments", Value.FromBool(
            Util.BoolField(raw, "clear_attachments")));
        return payload;
    }

    // 💡 対象の表示名（レコードはid、なければname、それ以外は文字列化）
    private static string TargetLabel(Value target)
    {
        if (target.Kind == ValueKind.Record)
        {
            Value? id = target.Get("id");
            if (id != null && id.Kind != ValueKind.Null)
            {
                return Util.ToText(id);
            }
            return Util.ToText(target.Get("name"));
        }
        return Util.ToText(target);
    }

    // 💡 アクション本文とpayloadをそろえる
    private Value MessageAction(string kind, Value stmt, Scope scope)
    {
        Value? payload = Payload(Util.Field(stmt, "payload"), scope);
        string text = "";
        Value? payloadContent = Util.Field(payload, "content");
        Value? valueExpr = Util.Field(stmt, "value");
        if (payloadContent != null &&
            payloadContent.Kind == ValueKind.Text)
        {
            text = payloadContent.Text;
        }
        else if (valueExpr != null &&
            valueExpr.Kind != ValueKind.Null)
        {
            List<string> allow = new List<string>();
            foreach (Value item in
                Util.ArrField(payload, "allow_mentions"))
            {
                allow.Add(Util.ToText(item));
            }
            text = Util.NeutralizeMentions(
                Util.ToText(Expr(valueExpr, scope)), allow);
        }
        Value action = Value.NewRecord();
        action.Set("kind", Value.FromText(kind));
        action.Set("text", Value.FromText(text));
        if (payload != null)
        {
            action.Set("payload", payload);
            Value? embeds = Util.Field(payload, "embeds");
            Value? buttons = Util.Field(payload, "buttons");
            action.Set("embeds", embeds == null
                ? Value.NewList()
                : embeds.DeepClone());
            action.Set("buttons", buttons == null
                ? Value.NewList()
                : buttons.DeepClone());
            Value? selects = Util.Field(payload, "selects");
            Value? poll = Util.Field(payload, "poll");
            action.Set("selects", selects == null
                ? Value.NewList()
                : selects.DeepClone());
            action.Set("poll", poll == null
                ? Value.Null
                : poll.DeepClone());
            Value? pages = Util.Field(payload, "pages");
            action.Set("pages", pages == null
                ? Value.NewList()
                : pages.DeepClone());
            Value? layout = Util.Field(payload, "layout");
            if (layout != null)
            {
                action.Set("layout", layout.DeepClone());
            }
        }
        return action;
    }

    // 💡 ホストへ渡す要約（秘密らしいキーは落とす）
    internal static Value HostSummary(Value value)
    {
        if (value.Kind == ValueKind.Record)
        {
            Value outRecord = Value.NewRecord();
            foreach (KeyValuePair<string, Value> field in
                value.Fields)
            {
                if (field.Key == "token" ||
                    field.Key == "authorization" ||
                    field.Key == "bearer" ||
                    field.Key == "secret")
                {
                    continue;
                }
                outRecord.Set(field.Key, HostSummary(field.Value));
            }
            return outRecord;
        }
        if (value.Kind == ValueKind.List)
        {
            Value outList = Value.NewList();
            foreach (Value item in value.Items)
            {
                outList.Items.Add(HostSummary(item));
            }
            return outList;
        }
        if (value.Kind == ValueKind.Null ||
            value.Kind == ValueKind.Bool ||
            value.Kind == ValueKind.Number ||
            value.Kind == ValueKind.Text)
        {
            return value;
        }
        return Value.FromText(Util.ToText(value));
    }

    private Value MessageRecord(Value action)
    {
        MessageCounter++;
        Value record = Value.NewRecord();
        record.Set("id", Value.FromText(
            "dry-run-message-" + MessageCounter));
        record.Set("content",
            Value.FromText(Util.StrField(action, "text")));
        Value? channel = Util.Field(action, "channel");
        record.Set("channel_id", channel == null
            ? Value.FromText("dry-run-channel")
            : Value.FromText(Util.ToText(channel)));
        Value? embeds = Util.Field(action, "embeds");
        record.Set("embeds", embeds == null
            ? Value.NewList()
            : embeds.DeepClone());
        Value? payload = Util.Field(action, "payload");
        Value? attachments = Util.Field(payload, "attachments");
        record.Set("attachments", attachments == null
            ? Value.NewList()
            : attachments.DeepClone());
        return record;
    }

    private void RecordMessage(Value action, Scope scope)
    {
        if (Host != null && !DryRun && InMessageEffect)
        {
            Value? sent = Host.HostMessage(action, scope.Context);
            if (sent != null)
            {
                LastMessage = sent;
                return;
            }
        }
        Actions.Add(action);
        LastMessage = MessageRecord(action);
    }

    // 💡 本体を実行する（stopで終わる）
    internal void RunBody(List<Value> body, Scope scope)
    {
        try
        {
            foreach (Value stmt in body)
            {
                Stmt(stmt, scope);
            }
        }
        catch (FlowException flow) when (flow.Kind == FlowKind.Stop)
        {
            // 💡 stopは正常な終了
        }
    }

    // 💡 命令数上限を数える
    private void CountStep(Value stmt)
    {
        _steps++;
        if (_steps > MaxSteps)
        {
            throw Util.ErrorAt(
                "実行が長すぎるため止めました" +
                "（命令数上限 " + MaxSteps + "）。" +
                "ループの条件を確認してください。", stmt);
        }
    }

    // 💡 ブロックスコープ（Python参照実装と同じ）。
    // 💡 ブロック内でletし直した既存の名前は外側の値へ戻し、
    // 💡 初めてletした名前は外でも使える。代入はそのまま残る
    private void ExecBlock(List<Value> body, Scope scope)
    {
        HashSet<string> names = new HashSet<string>();
        List<Value> stack = new List<Value>(body);
        while (stack.Count > 0)
        {
            Value stmt = stack[stack.Count - 1];
            stack.RemoveAt(stack.Count - 1);
            if (stmt.Kind != ValueKind.Record)
            {
                continue;
            }
            if (Util.StrField(stmt, "op") == "let")
            {
                names.Add(Util.StrField(stmt, "name"));
            }
            foreach (string attr in new[]
                { "then", "else", "body", "catch_body",
                  "finally_body" })
            {
                stack.AddRange(Util.ArrField(stmt, attr));
            }
        }
        Dictionary<string, Value> shadowed =
            new Dictionary<string, Value>();
        foreach (string name in names)
        {
            Value existing;
            if (scope.Vars.TryGetValue(name, out existing))
            {
                shadowed[name] = existing;
            }
        }
        try
        {
            foreach (Value stmt in body)
            {
                Stmt(stmt, scope);
            }
        }
        finally
        {
            foreach (KeyValuePair<string, Value> pair in shadowed)
            {
                scope.Vars[pair.Key] = pair.Value;
            }
        }
    }

    // 💡 文を1件実行する
    private void Stmt(Value stmt, Scope scope)
    {
        CountStep(stmt);
        string op = Util.StrField(stmt, "op");
        switch (op)
        {
            case "reply":
            case "update":
            case "followup":
            {
                Value action = MessageAction(op, stmt, scope);
                action.Set("ephemeral", Value.FromBool(
                    Util.BoolField(stmt, "ephemeral")));
                RecordMessage(action, scope);
                break;
            }
            case "log":
            {
                Value valueExpr = Util.Field(stmt, "value")
                    ?? Value.Null;
                string level = Util.StrField(stmt, "level", "info");
                Value action = Value.NewRecord();
                action.Set("kind", Value.FromText("log"));
                action.Set("text", Value.FromText(
                    Util.ToText(Expr(valueExpr, scope))));
                action.Set("level", Value.FromText(
                    level.Length > 0 ? level : "info"));
                Actions.Add(action);
                break;
            }
            case "send":
            {
                Value channelExpr = Util.Field(stmt, "channel")
                    ?? Value.Null;
                Value channel = Expr(channelExpr, scope);
                Value action = MessageAction("send", stmt, scope);
                action.Set("channel",
                    Value.FromText(TargetLabel(channel)));
                RecordMessage(action, scope);
                break;
            }
            case "show_modal":
            {
                string modalId = Util.StrField(stmt, "modal");
                Value? modal = null;
                List<string> ids = new List<string>();
                foreach (Value candidate in
                    Util.ArrField(_ir, "modals"))
                {
                    ids.Add(Util.StrField(candidate, "id"));
                    if (Util.StrField(candidate, "id") == modalId)
                    {
                        modal = candidate;
                    }
                }
                if (modal == null)
                {
                    throw new SabaException(
                        "モーダルがありません: " + modalId + "。" +
                        Util.Suggestion(modalId, ids));
                }
                Value? defaultsExpr = Util.Field(stmt, "defaults");
                Value? fields = Util.Field(modal, "fields");
                Value action = Value.NewRecord();
                action.Set("kind", Value.FromText("show_modal"));
                action.Set("modal", Value.FromText(modalId));
                action.Set("title", Value.FromText(
                    Util.StrField(modal, "title")));
                action.Set("fields", fields == null
                    ? Value.NewList()
                    : fields.DeepClone());
                action.Set("defaults", defaultsExpr == null ||
                    defaultsExpr.Kind == ValueKind.Null
                    ? Value.Null
                    : Expr(defaultsExpr, scope));
                Actions.Add(action);
                break;
            }
            case "remind":
            {
                Value args = Value.NewList();
                foreach (Value argExpr in Util.ArrField(stmt, "args"))
                {
                    args.Items.Add(Expr(argExpr, scope));
                }
                Value? delayExpr = Util.Field(stmt, "delay_seconds");
                Value? atExpr = Util.Field(stmt, "at_text");
                Value record = Value.NewRecord();
                record.Set("id", Value.FromText(
                    (_pendingReminders.Items.Count + 1).ToString(
                        CultureInfo.InvariantCulture)));
                record.Set("name", Value.FromText(
                    Util.StrField(stmt, "name")));
                record.Set("args", args);
                record.Set("delay_seconds", delayExpr == null ||
                    delayExpr.Kind == ValueKind.Null
                    ? Value.Null
                    : Expr(delayExpr, scope));
                record.Set("at_text", atExpr == null ||
                    atExpr.Kind == ValueKind.Null
                    ? Value.Null
                    : Expr(atExpr, scope));
                _pendingReminders.Items.Add(record);
                Value action = Value.NewRecord();
                action.Set("kind", Value.FromText("remind"));
                foreach (KeyValuePair<string, Value> field in
                    record.Fields)
                {
                    action.Set(field.Key, field.Value);
                }
                Actions.Add(action);
                break;
            }
            case "defer":
            {
                Value action = Value.NewRecord();
                action.Set("kind", Value.FromText("defer"));
                action.Set("ephemeral", Value.FromBool(
                    Util.BoolField(stmt, "ephemeral")));
                action.Set("thinking", Value.FromBool(
                    Util.BoolField(stmt, "thinking")));
                Actions.Add(action);
                break;
            }
            case "disable_components":
            {
                Value action = Value.NewRecord();
                action.Set("kind",
                    Value.FromText("disable_components"));
                Actions.Add(action);
                break;
            }
            case "if":
            {
                Value conditionExpr = Util.Field(stmt, "condition")
                    ?? Value.Null;
                List<Value> branch = Util.Truthy(
                    Expr(conditionExpr, scope))
                    ? Util.ArrField(stmt, "then")
                    : Util.ArrField(stmt, "else");
                ExecBlock(branch, scope);
                break;
            }
            case "let":
            case "assign":
            {
                Value valueExpr = Util.Field(stmt, "value")
                    ?? Value.Null;
                Value value = Expr(valueExpr, scope);
                string name = Util.StrField(stmt, "name");
                if (op == "assign")
                {
                    Value? current = null;
                    Value found;
                    if (scope.Vars.TryGetValue(name, out found))
                    {
                        current = found;
                    }
                    value = ApplyAssign(current, value,
                        Util.StrField(stmt, "assign_op", "="), stmt);
                }
                scope.Vars[name] = value;
                break;
            }
            case "assign_property":
            {
                Value targetExpr = Util.Field(stmt, "target")
                    ?? Value.Null;
                Value target = Expr(targetExpr, scope);
                if (target.Kind != ValueKind.Record)
                {
                    throw Util.ErrorAt(
                        "保存先が見つかりません。" +
                        "storeの項目へ代入してください。", stmt);
                }
                Value valueExpr = Util.Field(stmt, "value")
                    ?? Value.Null;
                string name = Util.StrField(stmt, "name");
                target.Set(name, ApplyAssign(target.Get(name),
                    Expr(valueExpr, scope),
                    Util.StrField(stmt, "assign_op", "="), stmt));
                break;
            }
            case "reset":
            {
                Value? targetExpr = Util.Field(stmt, "target");
                Value innerExpr = Util.Field(targetExpr, "target")
                    ?? Value.Null;
                string fieldName =
                    Util.StrField(targetExpr, "name");
                Value target = Expr(innerExpr, scope);
                Value fallback = Value.Null;
                foreach (Value store in Util.ArrField(_ir, "stores"))
                {
                    foreach (Value field in
                        Util.ArrField(store, "fields"))
                    {
                        if (Util.StrField(field, "name") ==
                                fieldName &&
                            Util.BoolField(field, "has_default"))
                        {
                            Value? declared =
                                Util.Field(field, "default");
                            fallback = declared == null
                                ? Value.Null
                                : declared.DeepClone();
                        }
                    }
                }
                if (target.Kind == ValueKind.Record)
                {
                    target.Set(fieldName, fallback);
                }
                break;
            }
            case "stop":
                throw new FlowException(FlowKind.Stop);
            case "break":
                throw new FlowException(FlowKind.Break);
            case "continue":
                throw new FlowException(FlowKind.Continue);
            case "return":
            {
                Value? valueExpr = Util.Field(stmt, "value");
                throw new FlowException(FlowKind.Return,
                    valueExpr == null ||
                    valueExpr.Kind == ValueKind.Null
                    ? Value.Null
                    : Expr(valueExpr, scope));
            }
            case "throw":
            {
                Value valueExpr = Util.Field(stmt, "value")
                    ?? Value.Null;
                throw new FlowException(
                    FlowKind.Throw, Expr(valueExpr, scope),
                    Util.LineOrNull(stmt));
            }
            case "try":
                StmtTry(stmt, scope);
                break;
            case "for":
                StmtFor(stmt, scope);
                break;
            case "while":
            {
                Value conditionExpr = Util.Field(stmt, "condition")
                    ?? Value.Null;
                List<Value> body = Util.ArrField(stmt, "body");
                while (Util.Truthy(Expr(conditionExpr, scope)))
                {
                    if (body.Count == 0)
                    {
                        // 💡 空のループも命令数上限で止める
                        CountStep(stmt);
                        continue;
                    }
                    try
                    {
                        ExecBlock(body, scope);
                    }
                    catch (FlowException flow) when (
                        flow.Kind == FlowKind.Break)
                    {
                        break;
                    }
                    catch (FlowException flow) when (
                        flow.Kind == FlowKind.Continue)
                    {
                        // 💡 次の反復へ進む
                    }
                }
                break;
            }
            case "assign_index":
            {
                // 💡 IR v4: レコード／リストへの添字代入
                Value targetExpr = Util.Field(stmt, "target")
                    ?? Value.Null;
                Value target = Expr(targetExpr, scope);
                Value indexExpr = Util.Field(stmt, "index")
                    ?? Value.Null;
                Value index = Expr(indexExpr, scope);
                if (target.Kind != ValueKind.Record &&
                    target.Kind != ValueKind.List)
                {
                    throw Util.ErrorAt(
                        "代入先が見つかりません。" +
                        "レコードかリストへ代入してください。", stmt);
                }
                Value valueExpr = Util.Field(stmt, "value")
                    ?? Value.Null;
                string assignOp =
                    Util.StrField(stmt, "assign_op", "=");
                if (target.Kind == ValueKind.Record)
                {
                    string key = Util.ToText(index);
                    target.Set(key, ApplyAssign(target.Get(key),
                        Expr(valueExpr, scope), assignOp, stmt));
                }
                else
                {
                    int position = IndexPosition(
                        ToNumber(index, stmt), target.Items.Count,
                        stmt);
                    target.Items[position] = ApplyAssign(
                        target.Items[position],
                        Expr(valueExpr, scope), assignOp, stmt);
                }
                break;
            }
            case "edit_message":
            {
                // 💡 IR v4: 対象はid・name・文字列化の順で載せる
                Value targetExpr = Util.Field(stmt, "target")
                    ?? Value.Null;
                Value target = Expr(targetExpr, scope);
                Value action =
                    MessageAction("edit_message", stmt, scope);
                action.Set("target",
                    Value.FromText(TargetLabel(target)));
                Actions.Add(action);
                break;
            }
            case "typing":
            {
                // 💡 IR v4: チャンネル省略時はnull（文脈の既定先）
                Value? channelExpr = Util.Field(stmt, "channel");
                Value action = Value.NewRecord();
                action.Set("kind", Value.FromText("typing"));
                if (channelExpr == null ||
                    channelExpr.Kind == ValueKind.Null)
                {
                    action.Set("channel", Value.Null);
                }
                else
                {
                    Value channel = Expr(channelExpr, scope);
                    action.Set("channel",
                        channel.Kind == ValueKind.Null
                            ? Value.Null
                            : Value.FromText(TargetLabel(channel)));
                }
                Actions.Add(action);
                break;
            }
            case "expr":
            {
                Value valueExpr = Util.Field(stmt, "value")
                    ?? Value.Null;
                Expr(valueExpr, scope);
                break;
            }
            case "action":
            {
                string actionName = Util.StrField(stmt, "name");
                if (actionName == "leave_guild" &&
                    !Util.BoolField(BotDecl, "guild_leave"))
                {
                    throw Util.ErrorAt(
                        "leave_guild には bot 宣言の " +
                        "guild_leave enabled が必要です。", stmt);
                }
                List<Value> args = new List<Value>();
                foreach (Value argExpr in
                    Util.ArrField(stmt, "args"))
                {
                    args.Add(Expr(argExpr, scope));
                }
                Value options = Value.NewRecord();
                Value? rawOptions = Util.Field(stmt, "options");
                if (rawOptions != null &&
                    rawOptions.Kind == ValueKind.Record)
                {
                    foreach (KeyValuePair<string, Value> field in
                        rawOptions.Fields)
                    {
                        options.Set(field.Key,
                            Expr(field.Value, scope));
                    }
                }
                Value? actionPayload =
                    Payload(Util.Field(stmt, "payload"), scope);
                if (IsVoiceAction(actionName))
                {
                    RunVoiceAction(stmt, actionName, args, options,
                        scope);
                }
                else if (Host != null && !DryRun)
                {
                    Host.HostAction(actionName, args, options,
                        actionPayload ?? Value.NewRecord(),
                        scope.Context, Util.LineOf(stmt));
                }
                else
                {
                    Value action = Value.NewRecord();
                    action.Set("kind", Value.FromText("action"));
                    action.Set("name",
                        Value.FromText(actionName));
                    Value summaryArgs = Value.NewList();
                    foreach (Value arg in args)
                    {
                        summaryArgs.Items.Add(HostSummary(arg));
                    }
                    action.Set("args", summaryArgs);
                    action.Set("options", HostSummary(options));
                    Actions.Add(action);
                }
                break;
            }
            default:
                throw Util.ErrorAt(
                    "中間表現の命令に対応していません: " + op, stmt);
        }
    }

    // 💡 try文（catchとfinallyを含む）
    private void StmtTry(Value stmt, Scope scope)
    {
        Exception? pending = null;
        try
        {
            ExecBlock(Util.ArrField(stmt, "body"), scope);
        }
        catch (Exception ex)
        {
            bool isFlow = ex is FlowException flow &&
                flow.Kind != FlowKind.Throw;
            if (isFlow || !Util.BoolField(stmt, "has_catch"))
            {
                pending = ex;
            }
            else
            {
                string catchName = Util.StrField(stmt, "catch_name");
                if (catchName.Length > 0)
                {
                    scope.Vars[catchName] =
                        Util.CatchRecord(ex, stmt);
                }
                try
                {
                    ExecBlock(Util.ArrField(stmt, "catch_body"),
                        scope);
                }
                catch (Exception catchEx)
                {
                    pending = catchEx;
                }
            }
        }
        ExecBlock(Util.ArrField(stmt, "finally_body"), scope);
        if (pending != null)
        {
            ExceptionDispatchInfo.Capture(pending).Throw();
        }
    }

    // 💡 for文（リスト・レコード・文字列）
    private void StmtFor(Value stmt, Scope scope)
    {
        Value iterableExpr = Util.Field(stmt, "iterable")
            ?? Value.Null;
        Value iterable = Expr(iterableExpr, scope);
        List<KeyValuePair<Value, Value?>> entries =
            new List<KeyValuePair<Value, Value?>>();
        bool isRecord = iterable.Kind == ValueKind.Record;
        if (iterable.Kind == ValueKind.List)
        {
            foreach (Value item in
                new List<Value>(iterable.Items))
            {
                entries.Add(
                    new KeyValuePair<Value, Value?>(item, null));
            }
        }
        else if (isRecord)
        {
            foreach (KeyValuePair<string, Value> field in
                new List<KeyValuePair<string, Value>>(
                    iterable.Fields))
            {
                entries.Add(new KeyValuePair<Value, Value?>(
                    Value.FromText(field.Key), field.Value));
            }
        }
        else if (iterable.Kind == ValueKind.Text)
        {
            foreach (Rune rune in iterable.Text.EnumerateRunes())
            {
                entries.Add(new KeyValuePair<Value, Value?>(
                    Value.FromText(rune.ToString()), null));
            }
        }
        else
        {
            throw Util.ErrorAt(
                "繰り返せない値です。リストやレコードを" +
                "指定してください。", stmt);
        }
        string name = Util.StrField(stmt, "name");
        string valueName = Util.StrField(stmt, "value_name");
        List<Value> body = Util.ArrField(stmt, "body");
        Value previous;
        bool hadPrevious = scope.Vars.TryGetValue(name,
            out previous);
        Value previousValue = Value.Null;
        bool hadPreviousValue = valueName.Length > 0 &&
            scope.Vars.TryGetValue(valueName, out previousValue);
        try
        {
            foreach (KeyValuePair<Value, Value?> entry in entries)
            {
                scope.Vars[name] = entry.Key;
                if (isRecord && valueName.Length > 0)
                {
                    scope.Vars[valueName] =
                        entry.Value ?? Value.Null;
                }
                try
                {
                    ExecBlock(body, scope);
                }
                catch (FlowException flow) when (
                    flow.Kind == FlowKind.Break)
                {
                    break;
                }
                catch (FlowException flow) when (
                    flow.Kind == FlowKind.Continue)
                {
                    // 💡 次の反復へ進む
                }
            }
        }
        finally
        {
            if (hadPrevious)
            {
                scope.Vars[name] = previous;
            }
            else
            {
                scope.Vars.Remove(name);
            }
            if (valueName.Length > 0)
            {
                if (hadPreviousValue)
                {
                    scope.Vars[valueName] = previousValue;
                }
                else
                {
                    scope.Vars.Remove(valueName);
                }
            }
        }
    }

    // 💡 代入演算子（= / += / -= / *= / /=）を共通で処理する
    private Value ApplyAssign(Value? current, Value value, string op,
        Value stmt)
    {
        if (op == "=" || op.Length == 0)
        {
            return value;
        }
        Value baseValue = current ?? Value.Null;
        if (op == "+=")
        {
            if (baseValue.Kind == ValueKind.List &&
                value.Kind == ValueKind.List)
            {
                baseValue.Items.AddRange(value.Items);
                return baseValue;
            }
            if (baseValue.Kind == ValueKind.Text ||
                value.Kind == ValueKind.Text)
            {
                return Value.FromText(
                    Util.ToText(baseValue) + Util.ToText(value));
            }
            return Value.FromNumber(CheckedNumber(
                ToNumber(baseValue, stmt) + ToNumber(value, stmt),
                stmt));
        }
        if (op == "-=" || op == "*=" || op == "/=")
        {
            double left = ToNumber(baseValue, stmt);
            double right = ToNumber(value, stmt);
            if (op == "/=" && right == 0)
            {
                throw Util.ErrorAt("0では割れません。", stmt);
            }
            double result = op == "-="
                ? left - right
                : op == "*="
                    ? left * right
                    : left / right;
            return Value.FromNumber(CheckedNumber(result, stmt));
        }
        throw Util.ErrorAt(
            "代入演算子に対応していません: " + op, stmt);
    }

    // 💡 数値として読む（数値文字列と真偽値も受ける）
    private double ToNumber(Value value, Value node)
    {
        switch (value.Kind)
        {
            case ValueKind.Number:
                return CheckedNumber(value.Number, node);
            case ValueKind.Bool:
                return value.Bool ? 1 : 0;
            case ValueKind.Null:
                return 0;
            case ValueKind.Text:
                double parsed;
                if (double.TryParse(value.Text.Trim(),
                    NumberStyles.Float, CultureInfo.InvariantCulture,
                    out parsed))
                {
                    return CheckedNumber(parsed, node);
                }
                throw Util.ErrorAt(
                    "数値にできません: " + value.Text, node);
            default:
                throw Util.ErrorAt(
                    "数値にできません: " + Util.ToText(value), node);
        }
    }

    // 💡 有限でない計算結果はエラーにする
    private double CheckedNumber(double number, Value node)
    {
        if (!double.IsFinite(number))
        {
            throw Util.ErrorAt(
                "計算結果が大きすぎます。数値を確認してください。",
                node);
        }
        return number;
    }

    // 💡 式を評価する
    private Value Expr(Value expr, Scope scope)
    {
        string kind = Util.StrField(expr, "kind");
        switch (kind)
        {
            case "literal":
            {
                Value? literal = Util.Field(expr, "value");
                return literal == null
                    ? Value.Null
                    : literal.DeepClone();
            }
            case "template":
            {
                StringBuilder builder = new StringBuilder();
                foreach (Value part in Util.ArrField(expr, "parts"))
                {
                    if (part.Kind == ValueKind.Text)
                    {
                        builder.Append(part.Text);
                    }
                    else
                    {
                        builder.Append(
                            Util.ToText(Expr(part, scope)));
                    }
                }
                return Value.FromText(builder.ToString());
            }
            case "var":
            {
                string name = Util.StrField(expr, "name");
                Value value;
                if (!scope.Vars.TryGetValue(name, out value))
                {
                    List<string> names = new List<string>();
                    foreach (string candidate in scope.Vars.Keys)
                    {
                        if (!candidate.StartsWith("__",
                            StringComparison.Ordinal))
                        {
                            names.Add(candidate);
                        }
                    }
                    throw Util.ErrorAt(
                        "知らない名前です: " + name + "。" +
                        Util.Suggestion(name, names), expr);
                }
                return value;
            }
            case "record":
            {
                Value record = Value.NewRecord();
                foreach (Value pair in Util.ArrField(expr, "items"))
                {
                    if (pair.Kind == ValueKind.List &&
                        pair.Items.Count >= 2)
                    {
                        record.Set(Util.ToText(pair.Items[0]),
                            Expr(pair.Items[1], scope));
                    }
                }
                return record;
            }
            case "method":
            {
                Value targetExpr = Util.Field(expr, "target")
                    ?? Value.Null;
                Value target = Expr(targetExpr, scope);
                List<Value> args = EvalArgs(expr, scope);
                string methodName = Util.StrField(expr, "name");
                if (methodName == "has_role" ||
                    methodName == "has_any_role" ||
                    methodName == "has_all_roles")
                {
                    return Value.FromBool(HasRole(target, args,
                        methodName));
                }
                if (methodName == "has_permission" ||
                    methodName == "has_any_permission" ||
                    methodName == "has_all_permissions")
                {
                    return Value.FromBool(HasPermission(target,
                        args, methodName));
                }
                string label = args.Count > 0
                    ? Util.ToText(args[0])
                    : methodName;
                Value result = Value.NewRecord();
                result.Set("id", Value.FromText(label));
                result.Set("name", Value.FromText(label));
                result.Set("kind", Value.FromText(methodName));
                return result;
            }
            case "property":
            {
                Value targetExpr = Util.Field(expr, "target")
                    ?? Value.Null;
                Value target = Expr(targetExpr, scope);
                string name = Util.StrField(expr, "name");
                if (target.Kind == ValueKind.Record)
                {
                    // 💡 実フィールド（voice.queue_count・attachment.size等）を
                    // 💡 優先し、無いときだけ要素数や *_count を件数として補う
                    Value? found = target.Get(name);
                    if (found != null)
                    {
                        return found;
                    }
                    if (name == "length" || name == "count" ||
                        name == "size")
                    {
                        return Value.FromNumber(
                            target.Fields.Count);
                    }
                    if (name.EndsWith("_count",
                            StringComparison.Ordinal))
                    {
                        string listName = name.Substring(0,
                            name.Length - "_count".Length) + "s";
                        Value? list = target.Get(listName);
                        return Value.FromNumber(
                            list != null &&
                            list.Kind == ValueKind.List
                                ? list.Items.Count
                                : 0);
                    }
                    return Value.Null;
                }
                if (name == "length" || name == "count" ||
                    name == "size")
                {
                    if (target.Kind == ValueKind.List)
                    {
                        return Value.FromNumber(target.Items.Count);
                    }
                    if (target.Kind == ValueKind.Text)
                    {
                        return Value.FromNumber(
                            Util.RuneCount(target.Text));
                    }
                }
                return Value.Null;
            }
            case "message_effect":
            {
                Value inner = Util.Field(expr, "stmt") ??
                    Util.Field(expr, "value") ?? Value.Null;
                bool previous = InMessageEffect;
                InMessageEffect = true;
                try
                {
                    if (inner.Kind == ValueKind.Record &&
                        Util.Field(inner, "op") != null)
                    {
                        Stmt(inner, scope);
                    }
                    else
                    {
                        Expr(inner, scope);
                    }
                }
                finally
                {
                    InMessageEffect = previous;
                }
                return LastMessage ?? Value.Null;
            }
            case "unary":
            {
                Value operandExpr = Util.Field(expr, "operand")
                    ?? Value.Null;
                Value operand = Expr(operandExpr, scope);
                string op = Util.StrField(expr, "op");
                if (op == "not")
                {
                    return Value.FromBool(!Util.Truthy(operand));
                }
                if (op == "exists")
                {
                    return Value.FromBool(
                        operand.Kind != ValueKind.Null);
                }
                if (op == "-" || op == "negate")
                {
                    return Value.FromNumber(
                        -ToNumber(operand, expr));
                }
                throw Util.ErrorAt(
                    "中間表現の演算子に対応していません: " + op,
                    expr);
            }
            case "binary":
                return Binary(expr, scope);
            case "list":
            {
                Value list = Value.NewList();
                foreach (Value item in Util.ArrField(expr, "items"))
                {
                    list.Items.Add(Expr(item, scope));
                }
                return list;
            }
            case "index":
            {
                Value targetExpr = Util.Field(expr, "target")
                    ?? Value.Null;
                Value indexExpr = Util.Field(expr, "index")
                    ?? Value.Null;
                Value target = Expr(targetExpr, scope);
                Value index = Expr(indexExpr, scope);
                // 💡 添字エラーは本体と同じ文面で、行番号は別に保持する
                if (target.Kind == ValueKind.Record)
                {
                    if (index.Kind != ValueKind.Text)
                    {
                        throw new SabaException(
                            "レコードのキーは文字列にしてください。",
                            Util.LineOrNull(expr));
                    }
                    if (!target.Has(index.Text))
                    {
                        throw new SabaException(
                            "レコードにキー " + index.Text +
                            " がありません。",
                            Util.LineOrNull(expr));
                    }
                    return target.Get(index.Text) ?? Value.Null;
                }
                if (target.Kind == ValueKind.List)
                {
                    int position = ExprIndexPosition(
                        index, target.Items.Count, expr);
                    return target.Items[position];
                }
                if (target.Kind == ValueKind.Text)
                {
                    // 💡 文字列はコードポイント（Rune）単位で数える
                    List<string> chars = new List<string>();
                    foreach (Rune rune in
                        target.Text.EnumerateRunes())
                    {
                        chars.Add(rune.ToString());
                    }
                    int position = ExprIndexPosition(
                        index, chars.Count, expr);
                    return Value.FromText(chars[position]);
                }
                throw new SabaException(
                    "添字を使えるのはリスト・文字列・レコードです。",
                    Util.LineOrNull(expr));
            }
            case "call":
                return Call(expr, scope);
            default:
                throw Util.ErrorAt(
                    "中間表現の式に対応していません: " + kind, expr);
        }
    }

    // 💡 添字式の位置（整数だけ受け、負の値は末尾から数える）
    private int ExprIndexPosition(Value index, int count, Value expr)
    {
        // 💡 真偽値は添字に使えない（数値型だけ受ける）
        if (index.Kind != ValueKind.Number ||
            !double.IsFinite(index.Number) ||
            index.Number != Math.Truncate(index.Number))
        {
            throw new SabaException(
                "添字は整数にしてください。", Util.LineOrNull(expr));
        }
        if (index.Number < -count || index.Number >= count)
        {
            throw new SabaException(
                "添字 " + Util.NumberToText(index.Number) +
                " は範囲外です（" + count + "件）。",
                Util.LineOrNull(expr));
        }
        int position = (int)index.Number;
        if (position < 0)
        {
            position += count;
        }
        return position;
    }

    // 💡 添字代入の位置（負の値は末尾から数える）
    private int IndexPosition(double index, int count, Value expr)
    {
        int position = (int)Math.Truncate(index);
        if (position < 0)
        {
            position += count;
        }
        if (position < 0 || position >= count)
        {
            throw Util.ErrorAt(
                "範囲外です: " +
                Util.NumberToText(Math.Truncate(index)), expr);
        }
        return position;
    }

    // 💡 引数を評価する
    private List<Value> EvalArgs(Value expr, Scope scope)
    {
        List<Value> args = new List<Value>();
        foreach (Value argExpr in Util.ArrField(expr, "args"))
        {
            args.Add(Expr(argExpr, scope));
        }
        return args;
    }

    // 💡 二項演算を評価する
    private Value Binary(Value expr, Scope scope)
    {
        string op = Util.StrField(expr, "op");
        Value leftExpr = Util.Field(expr, "left") ?? Value.Null;
        Value rightExpr = Util.Field(expr, "right") ?? Value.Null;
        if (op == "and")
        {
            return Value.FromBool(
                Util.Truthy(Expr(leftExpr, scope)) &&
                Util.Truthy(Expr(rightExpr, scope)));
        }
        if (op == "or")
        {
            return Value.FromBool(
                Util.Truthy(Expr(leftExpr, scope)) ||
                Util.Truthy(Expr(rightExpr, scope)));
        }
        Value left = Expr(leftExpr, scope);
        Value right = Expr(rightExpr, scope);
        switch (op)
        {
            case "==":
                return Value.FromBool(Util.DeepEquals(left, right));
            case "!=":
                return Value.FromBool(!Util.DeepEquals(left, right));
            case "<":
            case "<=":
            case ">":
            case ">=":
            {
                int compared = CompareValues(left, right, expr);
                bool result = op == "<"
                    ? compared < 0
                    : op == "<="
                        ? compared <= 0
                        : op == ">"
                            ? compared > 0
                            : compared >= 0;
                return Value.FromBool(result);
            }
            case "+":
            {
                if (left.Kind == ValueKind.Text ||
                    right.Kind == ValueKind.Text)
                {
                    return Value.FromText(
                        Util.ToText(left) + Util.ToText(right));
                }
                if (left.Kind == ValueKind.List &&
                    right.Kind == ValueKind.List)
                {
                    Value joined = Value.NewList();
                    joined.Items.AddRange(left.Items);
                    joined.Items.AddRange(right.Items);
                    return joined;
                }
                return Value.FromNumber(CheckedNumber(
                    ToNumber(left, expr) + ToNumber(right, expr),
                    expr));
            }
            case "-":
            case "*":
            case "/":
            case "%":
            {
                double a = ToNumber(left, expr);
                double b = ToNumber(right, expr);
                if ((op == "/" || op == "%") && b == 0)
                {
                    throw Util.ErrorAt("0では割れません。", expr);
                }
                double result = op == "-"
                    ? a - b
                    : op == "*"
                        ? a * b
                        : op == "/"
                            ? a / b
                            : a % b;
                return Value.FromNumber(
                    CheckedNumber(result, expr));
            }
            case "contains":
                return Value.FromBool(Contains(left, right, expr));
            case "in":
                return Value.FromBool(Contains(right, left, expr));
            default:
                throw Util.ErrorAt(
                    "中間表現の演算子に対応していません: " + op,
                    expr);
        }
    }

    // 💡 大小比較（数値・文字列・真偽値）
    private int CompareValues(Value left, Value right, Value expr)
    {
        if (left.Kind == ValueKind.Number &&
            right.Kind == ValueKind.Number)
        {
            return left.Number.CompareTo(right.Number);
        }
        if (left.Kind == ValueKind.Text &&
            right.Kind == ValueKind.Text)
        {
            return Util.CompareText(left.Text, right.Text);
        }
        if (left.Kind == ValueKind.Bool &&
            right.Kind == ValueKind.Bool)
        {
            return left.Bool.CompareTo(right.Bool);
        }
        throw Util.ErrorAt(
            "比べられません: " + Util.ToText(left) + " と " +
            Util.ToText(right), expr);
    }

    // 💡 contains / in の判定
    private bool Contains(Value container, Value item, Value expr)
    {
        if (container.Kind == ValueKind.Text)
        {
            return container.Text.Contains(
                Util.ToText(item), StringComparison.Ordinal);
        }
        if (container.Kind == ValueKind.List)
        {
            foreach (Value candidate in container.Items)
            {
                if (Util.DeepEquals(candidate, item))
                {
                    return true;
                }
            }
            return false;
        }
        if (container.Kind == ValueKind.Record)
        {
            return container.Has(Util.ToText(item));
        }
        throw Util.ErrorAt(
            "含むかどうかを調べられない値です。" +
            "文字列やリストを指定してください。", expr);
    }

    // 💡 組み込みとユーザー関数の呼び出し
    private Value Call(Value expr, Scope scope)
    {
        string name = Util.StrField(expr, "name");
        List<Value> args = EvalArgs(expr, scope);
        if ((name == "append" || name == "push") &&
            args.Count == 2)
        {
            if (args[0].Kind != ValueKind.List)
            {
                throw Util.ErrorAt(
                    name + "の対象はリストにしてください。", expr);
            }
            args[0].Items.Add(args[1]);
            // 💡 append/pushはリスト自体を返す（全実行系共通）
            return args[0];
        }
        if ((name == "len" || name == "count") && args.Count == 1)
        {
            switch (args[0].Kind)
            {
                case ValueKind.Null:
                    // 💡 nullの長さは0（Python版・他実行系とそろえる）
                    return Value.FromNumber(0);
                case ValueKind.Text:
                    return Value.FromNumber(
                        Util.RuneCount(args[0].Text));
                case ValueKind.List:
                    return Value.FromNumber(args[0].Items.Count);
                case ValueKind.Record:
                    return Value.FromNumber(args[0].Fields.Count);
                default:
                    throw Util.ErrorAt(
                        "長さを数えられない値です。" +
                        "文字列やリストを指定してください。", expr);
            }
        }
        if ((name == "member_store_for" ||
            name == "guild_store_for") && args.Count == 1)
        {
            Value target = args[0];
            Value tid = target.Kind == ValueKind.Record
                ? target.Get("id") ?? Value.Null
                : target;
            return name == "member_store_for"
                ? StoreFor("member", scope.Context, tid)
                : StoreFor("guild", scope.Context, null, tid);
        }
        if (name == "text" && args.Count == 1)
        {
            return Value.FromText(Util.ToText(args[0]));
        }
        if (name == "number" && args.Count == 1)
        {
            return Value.FromNumber(ToNumber(args[0], expr));
        }
        if (name == "integer" && args.Count == 1)
        {
            return Value.FromNumber(
                Math.Truncate(ToNumber(args[0], expr)));
        }
        if (name == "append_record" && args.Count == 3)
        {
            return AppendRecord(args, expr);
        }
        if ((name == "recent_records" ||
            name == "count_records") && args.Count >= 1)
        {
            return RecentRecords(name, args);
        }
        if (name == "reminder_count" && args.Count == 0)
        {
            return Value.FromNumber(
                _pendingReminders.Items.Count);
        }
        if (name == "schedule_reminder" && args.Count >= 2)
        {
            return ScheduleReminder(args, expr);
        }
        if (name == "cancel_reminder" && args.Count == 1)
        {
            string id = Util.ToText(args[0]);
            int before = _pendingReminders.Items.Count;
            _pendingReminders.Items.RemoveAll(record =>
                Util.ToText(Util.Field(record, "id")) == id);
            return Value.FromBool(
                _pendingReminders.Items.Count != before);
        }
        if (name == "list_reminders" && args.Count == 0)
        {
            return _pendingReminders.DeepClone();
        }
        if (IsHostBuiltin(name) || IsHttpBuiltin(name) ||
            IsEnvBuiltin(name))
        {
            return HostBuiltin(name, args, scope, expr);
        }
        Value? random = RandomBuiltin(name, args, expr);
        if (random != null)
        {
            return random;
        }
        // 💡 純粋組み込み（文字列・数値・レコード・リスト・日時）
        Value? pure = PureBuiltins.TryCall(name, args,
            NowInstant(), BotTimezone());
        if (pure != null)
        {
            return pure;
        }
        Value function;
        if (_functions.TryGetValue(name, out function))
        {
            return CallFunction(name, function, args, scope, expr);
        }
        List<string> known = new List<string>
        {
            "append", "len", "count", "text", "number", "integer",
            "member_store_for", "guild_store_for", "append_record",
            "recent_records", "count_records", "reminder_count",
            "schedule_reminder", "cancel_reminder",
            "list_reminders", "trim", "strip", "lower", "upper",
            "title_case", "capitalize", "reverse_text", "lines",
            "words", "is_blank", "starts_with", "ends_with",
            "index_of", "find_text", "last_index_of",
            "remove_prefix", "remove_suffix", "count_text",
            "replace", "split", "substring", "slice_text",
            "repeat_text", "pad_left", "pad_right",
            "truncate_text", "parse_number", "to_number",
            "to_text", "to_string", "format_number",
            "round_number", "floor_number", "ceil_number",
            "abs_number", "percent", "format_percent",
            "clamp_number", "min_number", "max_number", "keys",
            "values", "dict_values", "entries", "dict_entries",
            "dict_get", "get_value", "dict_set", "set_value",
            "dict_remove", "remove_key", "delete_key", "dict_has",
            "has_key", "dict_merge", "merge_records", "merge",
            "dict_from_entries", "range", "enumerate",
            "sort_list", "sorted_list", "reverse_list",
            "reversed_list", "unique_list", "unique", "join",
            "first", "last", "sum", "now", "now_text", "today",
            "current_time", "timestamp", "date_parts",
            "parse_datetime", "format_datetime", "add_seconds",
            "add_minutes", "add_hours", "add_days",
            "seconds_between", "minutes_between", "hours_between",
            "days_between", "is_before", "is_after", "weekday",
            "weekday_name", "is_today", "time_until",
            "duration_text", "random_int", "random_number",
            "chance", "choice", "random_choice", "shuffle",
        };
        known.AddRange(HostBuiltinNames);
        known.AddRange(_functions.Keys);
        throw new SabaException(
            "中間表現の組み込みに対応していません: " + name + "。" +
            Util.Suggestion(name, known) +
            "Python版ではそのまま実行できます。");
    }

    // 💡 履歴へ1件追加する（上限を超えた分は古い順に落とす）
    private Value AppendRecord(List<Value> args, Value expr)
    {
        string historyName = Util.ToText(args[0]);
        Value? decl = null;
        foreach (Value history in Util.ArrField(_ir, "histories"))
        {
            if (Util.StrField(history, "name") == historyName)
            {
                decl = history;
                break;
            }
        }
        if (decl == null)
        {
            throw Util.ErrorAt(
                "履歴 " + historyName +
                " が宣言されていません。", expr);
        }
        Value histories = HistoriesFor(historyName);
        Value? entries = histories.Get(historyName);
        if (entries == null)
        {
            entries = Value.NewList();
            histories.Set(historyName, entries);
        }
        else if (entries.Kind != ValueKind.List)
        {
            throw new SabaException(StoreReadError());
        }
        Value member = args[1];
        Value memberId = member.Kind == ValueKind.Record
            ? (member.Get("id") ?? Value.Null).DeepClone()
            : member.DeepClone();
        Value entry = Value.NewRecord();
        entry.Set("member_id", memberId);
        entry.Set("record", args[2].DeepClone());
        entries.Items.Add(entry);
        Value? limitValue = Util.Field(decl, "limit");
        int limit = limitValue != null &&
            limitValue.Kind == ValueKind.Number
            ? (int)Math.Truncate(limitValue.Number)
            : 10000;
        if (limit <= 0)
        {
            limit = 10000;
        }
        while (entries.Items.Count > limit)
        {
            entries.Items.RemoveAt(0);
        }
        return Value.Null;
    }

    // 💡 履歴の取得と件数
    private Value RecentRecords(string name, List<Value> args)
    {
        string historyName = Util.ToText(args[0]);
        Value? member = args.Count > 2 ? args[2] : null;
        if (name == "count_records" && args.Count == 2)
        {
            member = args[1];
        }
        Value? memberId = member == null
            ? null
            : member.Kind == ValueKind.Record
                ? member.Get("id") ?? Value.Null
                : member;
        List<Value> entries = new List<Value>();
        Value? all = HistoriesFor(historyName).Get(historyName);
        if (all != null && all.Kind == ValueKind.List)
        {
            foreach (Value entry in all.Items)
            {
                if (member == null || Util.DeepEquals(
                    Util.Field(entry, "member_id"), memberId))
                {
                    entries.Add(entry);
                }
            }
        }
        if (name == "count_records")
        {
            return Value.FromNumber(entries.Count);
        }
        int limit = 20;
        if (args.Count > 1 &&
            args[1].Kind == ValueKind.Number)
        {
            limit = (int)Math.Truncate(args[1].Number);
        }
        Value records = Value.NewList();
        if (limit <= 0)
        {
            return records;
        }
        int start = Math.Max(0, entries.Count - limit);
        for (int i = entries.Count - 1; i >= start; i--)
        {
            Value? record = Util.Field(entries[i], "record");
            records.Items.Add(record == null
                ? Value.Null
                : record.DeepClone());
        }
        return records;
    }

    // 💡 リマインダーを予約する（dry-runでは記録だけ）
    private Value ScheduleReminder(List<Value> args, Value expr)
    {
        string reminderName = Util.ToText(args[0]);
        Value? decl = null;
        foreach (Value reminder in Util.ArrField(_ir, "reminders"))
        {
            if (Util.StrField(reminder, "name") == reminderName)
            {
                decl = reminder;
                break;
            }
        }
        if (decl == null)
        {
            throw Util.ErrorAt(
                "reminder " + reminderName +
                " が宣言されていません。", expr);
        }
        Value? values = args.Count > 2 ? args[2] : null;
        Value parameters = Value.NewList();
        foreach (Value parameter in Util.ArrField(decl, "params"))
        {
            Value? given = Util.Field(values, Util.ToText(parameter));
            parameters.Items.Add(given ?? Value.Null);
        }
        Value record = Value.NewRecord();
        string id = (_pendingReminders.Items.Count + 1).ToString(
            CultureInfo.InvariantCulture);
        record.Set("id", Value.FromText(id));
        record.Set("name", Value.FromText(reminderName));
        record.Set("args", parameters);
        record.Set("delay_seconds", args[1]);
        record.Set("at_text", Value.Null);
        _pendingReminders.Items.Add(record);
        return Value.FromText(id);
    }

    // 💡 ユーザー関数を呼ぶ
    private Value CallFunction(string name, Value function,
        List<Value> args, Scope scope, Value expr)
    {
        if (_callDepth >= MaxCallDepth)
        {
            throw Util.ErrorAt(
                "関数の呼び出しが深すぎるため止めました" +
                "（深さ上限 " + MaxCallDepth + "）: " + name +
                "。再帰の終わる条件を確認してください。", expr);
        }
        Dictionary<string, Value> vars =
            new Dictionary<string, Value>(scope.Vars);
        List<Value> parameters = Util.ArrField(function, "params");
        for (int i = 0; i < parameters.Count; i++)
        {
            vars[Util.ToText(parameters[i])] =
                i < args.Count ? args[i] : Value.Null;
        }
        Scope inner = new Scope(vars, scope.Context);
        _callDepth++;
        try
        {
            foreach (Value stmt in Util.ArrField(function, "body"))
            {
                Stmt(stmt, inner);
            }
            return Value.Null;
        }
        catch (FlowException flow) when (
            flow.Kind == FlowKind.Return)
        {
            return flow.FlowValue;
        }
        finally
        {
            _callDepth--;
        }
    }
}

// 📌 入口
internal static partial class Program
{
    private static async Task<int> Main(string[] args)
    {
        Console.OutputEncoding = new UTF8Encoding(false);
        // 💡 再コンパイル生成物: 引数なし／--dry-runだけなら
        // 💡 埋め込みプログラムを使う
        bool embedded = EmbeddedIr.Length > 0 &&
            (args.Length == 0 ||
             (args.Length == 1 && args[0] == "--dry-run"));
        bool dryRun = embedded
            ? args.Length == 1
            : args.Length == 2 && args[1] == "--dry-run";
        if (!embedded && (args.Length < 1 || args.Length > 2 ||
            (args.Length == 2 && !dryRun) ||
            args[0] == "--dry-run"))
        {
            Console.Error.WriteLine(
                "使い方: saba-vm bot.ir.json [--dry-run]");
            return 2;
        }
        string text;
        if (embedded)
        {
            text = EmbeddedIr;
        }
        else
        {
            string irPath = args[0];
            try
            {
                text = File.ReadAllText(irPath, Encoding.UTF8);
            }
            catch (Exception ex) when (
                ex is IOException ||
                ex is UnauthorizedAccessException)
            {
                Console.Error.WriteLine(
                    "エラー: 中間表現ファイルを読めません: " +
                    irPath +
                    "。パスと読み取り権限を確認してください。");
                return 1;
            }
        }
        Value ir;
        try
        {
            using JsonDocument document = JsonDocument.Parse(text);
            ir = Util.FromJson(document.RootElement);
        }
        catch (Exception ex) when (
            ex is JsonException || ex is FormatException)
        {
            Console.Error.WriteLine(
                "エラー: 中間表現を読めません。" +
                "saba compile で作り直してください。");
            return 1;
        }
        Vm vm;
        try
        {
            // 💡 保存先はホスト指定のみ
            string? storePath = Environment.GetEnvironmentVariable(
                "SABA_IR_STORE_PATH");
            string? sharedStorePath =
                Environment.GetEnvironmentVariable(
                    "SABA_SHARED_STORE_PATH");
            vm = new Vm(ir, storePath, sharedStorePath);
            vm.DryRun = dryRun;
            if (dryRun)
            {
                vm.RngState = 42;
                vm.Environ = new Dictionary<string, string>();
            }
        }
        catch (SabaException ex)
        {
            Console.Error.WriteLine("エラー: " + ex.Message);
            return 1;
        }
        if (!dryRun)
        {
            // 💡 トークンはランタイムだけが環境変数から読む。
            // 💡 プログラム（IR）からは見えず、ログにも出さない
            string? token = Environment.GetEnvironmentVariable(
                "DISCORD_TOKEN");
            if (string.IsNullOrWhiteSpace(token))
            {
                Console.Error.WriteLine(
                    "エラー: 環境変数 DISCORD_TOKEN が" +
                    "設定されていません。Discord開発者ポータルで" +
                    "発行したBotトークンを DISCORD_TOKEN に" +
                    "設定して再実行してください。" +
                    "動作確認だけなら --dry-run を付けてください。");
                return 1;
            }
            try
            {
                await DiscordRuntime.RunAsync(vm, token.Trim());
                return 0;
            }
            catch (SabaException ex)
            {
                Console.Error.WriteLine("エラー: " + ex.Message);
                return 1;
            }
            catch (Exception ex)
            {
                Console.Error.WriteLine(
                    "エラー: Discord接続で問題が起きました: " +
                    ex.Message);
                return 1;
            }
        }
        try
        {
            RunDryRun(vm);
            JsonArray output = new JsonArray();
            foreach (Value action in vm.Actions)
            {
                output.Add(Util.ToJson(action));
            }
            // 💡 標準出力はUTF-8のJSON1行に固定する
            Console.Out.Write(
                Util.CanonicalJsonText(output) + "\n");
            return 0;
        }
        catch (SabaException ex)
        {
            Console.Error.WriteLine("エラー: " + ex.Message);
            return 1;
        }
        catch (FlowException flow)
        {
            Console.Error.WriteLine(
                "エラー: " + FlowMessage(flow.Kind));
            return 1;
        }
        catch (Exception ex)
        {
            Console.Error.WriteLine(
                "エラー: 実行中に問題が起きました: " + ex.Message);
            return 1;
        }
    }

    // 💡 ループや関数の外へ出た制御の案内
    private static string FlowMessage(FlowKind kind)
    {
        switch (kind)
        {
            case FlowKind.Break:
                return "breakはループの中で使ってください。";
            case FlowKind.Continue:
                return "continueはループの中で使ってください。";
            case FlowKind.Return:
                return "returnは関数の中で使ってください。";
            case FlowKind.Throw:
                return "throwされた値を受け取るtryがありません。";
            default:
                return "実行を止めました。";
        }
    }

    // 💡 dry-run: Python版run_dry_runと同じ順序で実行する
    private static void RunDryRun(Vm vm)
    {
        Dictionary<string, Value> context = DryRunContext();
        vm.RunHandler("ready", context);
        vm.RunHandler("message", context);
        string[] events =
        {
            "guild_join", "member_join", "member_leave",
            "member_update", "message_edit", "message_delete",
            "message_bulk_delete", "voice_state", "thread_create",
            "invite_create", "channel_delete", "channel_create",
            "channel_update", "role_create", "role_delete",
            "role_update", "reaction_add", "reaction_remove",
            "playback_end", "recording_end", "transcription",
        };
        foreach (string eventName in events)
        {
            Dictionary<string, Value> eventContext = context;
            if (eventName == "voice_state")
            {
                eventContext =
                    new Dictionary<string, Value>(context);
                Value memberValue = context["member"];
                Value voiceChannel =
                    Util.Field(memberValue, "voice_channel")
                        ?? Value.Null;
                eventContext["before"] = RecordOf(
                    "channel", Value.Null,
                    "self_mute", Value.FromBool(false),
                    "self_deaf", Value.FromBool(false),
                    "mute", Value.FromBool(false),
                    "deaf", Value.FromBool(false),
                    "streaming", Value.FromBool(false),
                    "video", Value.FromBool(false),
                    "suppress", Value.FromBool(false),
                    "requested_to_speak_at", Value.FromText(""));
                eventContext["after"] = RecordOf(
                    "channel", voiceChannel,
                    "self_mute", Value.FromBool(false),
                    "self_deaf", Value.FromBool(false),
                    "mute", Value.FromBool(false),
                    "deaf", Value.FromBool(false),
                    "streaming", Value.FromBool(false),
                    "video", Value.FromBool(false),
                    "suppress", Value.FromBool(false),
                    "requested_to_speak_at", Value.FromText(""));
            }
            vm.RunHandler(eventName, eventContext);
        }
        foreach (Value command in Util.ArrField(vm.Ir, "commands"))
        {
            List<string> path = new List<string>();
            foreach (Value part in Util.ArrField(command, "path"))
            {
                path.Add(Util.ToText(part));
            }
            string name = path.Count > 0
                ? string.Join(" ", path)
                : Util.StrField(command, "name");
            vm.RunCommand(name,
                RequiredOptions(command, context), context);
        }
        foreach (Value command in
            Util.ArrField(vm.Ir, "context_menus"))
        {
            vm.RunContextMenu(Util.StrField(command, "name"),
                context, Util.StrField(command, "kind"));
        }
        foreach (Value command in
            Util.ArrField(vm.Ir, "prefix_commands"))
        {
            vm.RunPrefixCommand(Util.StrField(command, "name"),
                RequiredOptions(command, context), context);
        }
        foreach (Value handler in Util.ArrField(vm.Ir, "handlers"))
        {
            string eventName = Util.StrField(handler, "event");
            if (eventName != "button" && eventName != "select")
            {
                continue;
            }
            Dictionary<string, Value> componentContext =
                new Dictionary<string, Value>(context);
            Value selected = Value.FromText("テスト");
            Value values = Value.NewList();
            values.Items.Add(Value.FromText("テスト"));
            componentContext["selected"] = selected;
            // 💡 選択件数・一覧・IDも偽Discordと同じ形で渡す
            componentContext["selected_count"] =
                Value.FromNumber(1);
            Value selectedItems = Value.NewList();
            selectedItems.Items.Add(Value.FromText("テスト"));
            componentContext["selected_items"] = selectedItems;
            Value selectedIds = Value.NewList();
            selectedIds.Items.Add(Value.FromText("テスト"));
            componentContext["selected_ids"] = selectedIds;
            componentContext["values"] = values;
            Value component = Value.NewRecord();
            component.Set("id", Value.FromText(
                Util.StrField(handler, "target_id")));
            componentContext["component"] = component;
            vm.RunHandlerDecl(handler, componentContext);
        }
        foreach (Value modal in Util.ArrField(vm.Ir, "modals"))
        {
            vm.RunModal(Util.StrField(modal, "id"),
                DryRunModalValues(modal, context), context);
        }
        foreach (Value schedule in Util.ArrField(vm.Ir, "schedules"))
        {
            vm.RunSchedule(Util.StrField(schedule, "name"), context);
        }
        foreach (Value reminder in Util.ArrField(vm.Ir, "reminders"))
        {
            List<Value> args = new List<Value>();
            foreach (Value parameter in
                Util.ArrField(reminder, "params"))
            {
                args.Add(Value.FromText("テスト"));
            }
            vm.RunReminder(Util.StrField(reminder, "name"),
                args, context);
        }
    }

    // 💡 dry-runの添付ダミー（Python参照実装と同じ形）
    private static Value DryRunAttachment(Value? extensions,
        double size = 1024)
    {
        string ext = "png";
        if (extensions != null && extensions.Kind == ValueKind.List)
        {
            foreach (Value item in extensions.Items)
            {
                string text = Util.ToText(item);
                if (text.Length > 0)
                {
                    ext = text;
                    break;
                }
            }
        }
        string filename = "test." + ext;
        return RecordOf(
            "id", Value.FromText("dry-run-attachment"),
            "name", Value.FromText(filename),
            "filename", Value.FromText(filename),
            "url", Value.FromText(""),
            "size", Value.FromNumber(size),
            "spoiler", Value.FromBool(false));
    }

    // 💡 dry-runのmentionableダミー（文脈のメンバーを指す）
    private static Value DryRunMentionable(Value member)
    {
        return RecordOf(
            "id", member.Get("id") ?? Value.Null,
            "name", member.Get("name") ?? Value.Null,
            "mention", member.Get("mention") ?? Value.Null,
            "kind", Value.FromText("member"),
            "target", member);
    }

    // 💡 dry-runで必須オプションへ宣言した型どおりのダミーを渡す
    private static Dictionary<string, Value> RequiredOptions(
        Value command, Dictionary<string, Value> context)
    {
        Dictionary<string, Value> options =
            new Dictionary<string, Value>();
        Value member = context["member"];
        foreach (Value option in Util.ArrField(command, "options"))
        {
            if (!Util.BoolField(option, "required"))
            {
                continue;
            }
            string name = Util.StrField(option, "name");
            List<Value> choices = Util.ArrField(option, "choices");
            if (choices.Count > 0)
            {
                options[name] =
                    choices[0].Get("value") ?? Value.Null;
                continue;
            }
            string type = Util.StrField(option, "type");
            if (type == "string")
            {
                string value = "テスト";
                Value? minLength = Util.Field(option, "min_length");
                if (minLength != null &&
                    minLength.Kind == ValueKind.Number)
                {
                    while (Util.RuneCount(value) < minLength.Number)
                    {
                        value += "あ";
                    }
                }
                Value? maxLength = Util.Field(option, "max_length");
                if (maxLength != null &&
                    maxLength.Kind == ValueKind.Number)
                {
                    int limit = Math.Max(
                        (int)Math.Truncate(maxLength.Number), 0);
                    List<string> chars = new List<string>();
                    foreach (Rune rune in value.EnumerateRunes())
                    {
                        chars.Add(rune.ToString());
                    }
                    value = string.Join("",
                        chars.GetRange(0,
                            Math.Min(limit, chars.Count)));
                }
                options[name] = Value.FromText(value);
            }
            else if (type == "number" || type == "integer")
            {
                Value? minimum = Util.Field(option, "minimum");
                double value = minimum != null &&
                    minimum.Kind == ValueKind.Number
                    ? minimum.Number
                    : 1;
                Value? maximum = Util.Field(option, "maximum");
                if (maximum != null &&
                    maximum.Kind == ValueKind.Number &&
                    value > maximum.Number)
                {
                    value = maximum.Number;
                }
                options[name] = Value.FromNumber(
                    type == "integer"
                        ? Math.Truncate(value)
                        : value);
            }
            else if (type == "boolean")
            {
                options[name] = Value.FromBool(false);
            }
            else if (type == "channel" || type == "text_channel")
            {
                options[name] = context["channel"];
            }
            else if (type == "voice_channel")
            {
                options[name] = Util.Field(member, "voice_channel")
                    ?? Value.Null;
            }
            else if (type == "role")
            {
                List<Value> roles =
                    Util.ArrField(context["guild"], "roles");
                options[name] = roles.Count > 0
                    ? roles[0]
                    : Value.Null;
            }
            else if (type == "mentionable")
            {
                options[name] = DryRunMentionable(member);
            }
            else if (type == "attachment")
            {
                double size = 1024;
                Value? maxSize = Util.Field(option, "max_size");
                if (maxSize != null &&
                    maxSize.Kind == ValueKind.Number &&
                    size > maxSize.Number)
                {
                    size = maxSize.Number;
                }
                options[name] = DryRunAttachment(
                    Util.Field(option, "extensions"), size);
            }
            else
            {
                // 💡 member / user は文脈のメンバーを渡す
                options[name] = member;
            }
        }
        return options;
    }

    // 💡 モーダル送信のdry-run値を項目の種類どおりに作る
    private static Dictionary<string, Value> DryRunModalValues(
        Value modal, Dictionary<string, Value> context)
    {
        Dictionary<string, Value> values =
            new Dictionary<string, Value>();
        Value member = context["member"];
        foreach (Value field in Util.ArrField(modal, "fields"))
        {
            string fieldName = Util.StrField(field, "name");
            string kind = Util.StrField(field, "kind");
            if (kind.Length == 0 || kind == "text")
            {
                bool numeric = fieldName.EndsWith("capacity",
                        StringComparison.Ordinal) ||
                    fieldName.EndsWith("count",
                        StringComparison.Ordinal) ||
                    fieldName.EndsWith("number",
                        StringComparison.Ordinal) ||
                    fieldName.EndsWith("amount",
                        StringComparison.Ordinal);
                values[fieldName] = Value.FromText(
                    numeric ? "1" : "テスト");
                continue;
            }
            Value item;
            if (kind == "select")
            {
                item = Value.FromText("テスト");
                List<Value> fieldOptions =
                    Util.ArrField(field, "options");
                if (fieldOptions.Count > 0)
                {
                    Value? valueExpr =
                        Util.Field(fieldOptions[0], "value");
                    Value? raw = Util.Field(valueExpr, "value");
                    if (raw != null && raw.Kind != ValueKind.Null)
                    {
                        item = raw.DeepClone();
                    }
                }
            }
            else if (kind == "user_select")
            {
                item = member;
            }
            else if (kind == "role_select")
            {
                List<Value> roles =
                    Util.ArrField(context["guild"], "roles");
                item = roles.Count > 0 ? roles[0] : Value.Null;
            }
            else if (kind == "channel_select")
            {
                item = context["channel"];
            }
            else if (kind == "mentionable_select")
            {
                item = DryRunMentionable(member);
            }
            else if (kind == "file_upload")
            {
                item = DryRunAttachment(
                    Util.Field(field, "extensions"));
            }
            else
            {
                item = Value.FromText("テスト");
            }
            Value itemList = Value.NewList();
            itemList.Items.Add(item);
            values[fieldName + "_values"] = itemList;
            Value? maxValues = Util.Field(field, "max_values");
            double max = maxValues != null &&
                maxValues.Kind == ValueKind.Number
                ? maxValues.Number
                : 1;
            if (max == 1)
            {
                values[fieldName] = item;
            }
            else
            {
                Value single = Value.NewList();
                single.Items.Add(item);
                values[fieldName] = single;
            }
        }
        return values;
    }

    private static Value RecordOf(params object?[] pairs)
    {
        Value record = Value.NewRecord();
        for (int i = 0; i + 1 < pairs.Length; i += 2)
        {
            record.Set((string)pairs[i]!, (Value)pairs[i + 1]!);
        }
        return record;
    }

    private static Value ListOf(params Value[] items)
    {
        Value list = Value.NewList();
        list.Items.AddRange(items);
        return list;
    }

    // 💡 dry-runの文脈（Python版run_dry_runとそろえる）
    private static Dictionary<string, Value> DryRunContext()
    {
        Value channel = RecordOf(
            "id", Value.FromText("dry-run-channel"),
            "name", Value.FromText("テスト"),
            "type", Value.FromText("text"),
            "parent_id", Value.Null,
            "mention", Value.FromText("#テスト"),
            "position", Value.FromNumber(0),
            "topic", Value.FromText(""),
            "overwrites", Value.NewList());
        Value role = RecordOf(
            "id", Value.FromText("dry-run-role"),
            "name", Value.FromText("テスト"),
            "mention", Value.FromText("@テスト"),
            "position", Value.FromNumber(0),
            "color", Value.FromText("#000000"));
        // 💡 音声の決定的文脈。実行者はVC参加済み、Botは未参加
        Value voiceChannel = RecordOf(
            "id", Value.FromText("dry-run-voice-channel"),
            "name", Value.FromText("テスト"),
            "type", Value.FromText("voice"),
            "voice", Value.FromBool(true),
            "parent_id", Value.Null,
            "mention", Value.FromText("#テスト"),
            "position", Value.FromNumber(1),
            "topic", Value.FromText(""),
            "overwrites", Value.NewList(),
            "members", ListOf(RecordOf(
                "id", Value.FromText("dry-run-member"),
                "name", Value.FromText("テスト"),
                "display_name", Value.FromText("テスト"),
                "mention", Value.FromText("@テスト"),
                "bot", Value.FromBool(false),
                "roles", Value.NewList(),
                "role_ids", Value.NewList(),
                "permissions", Value.NewList())));
        Value member = RecordOf(
            "id", Value.FromText("dry-run-member"),
            "name", Value.FromText("テスト"),
            "display_name", Value.FromText("テスト"),
            "mention", Value.FromText("@テスト"),
            "bot", Value.FromBool(false),
            "roles", Value.NewList(),
            "role_ids", Value.NewList(),
            "permissions", Value.NewList(),
            "voice_channel", voiceChannel,
            "content", Value.FromText("おはよう"));
        Value guild = RecordOf(
            "id", Value.FromText("dry-run-guild"),
            "name", Value.FromText("テスト"),
            "channels", ListOf(channel, voiceChannel),
            "roles", ListOf(role),
            "members", ListOf(member),
            "owner_id", Value.FromText("dry-run-member"));
        Value message = RecordOf(
            "id", Value.FromText("dry-run-message"),
            "content", Value.FromText("おはよう"),
            "author", member,
            "channel", channel,
            "channel_id", Value.FromText("dry-run-channel"),
            "guild_id", Value.FromText("dry-run-guild"),
            "attachments", Value.NewList(),
            "embeds", Value.NewList(),
            "roles", Value.NewList(),
            "role_ids", Value.NewList(),
            "permissions", Value.NewList(),
            "display_name", Value.FromText("テスト"),
            "name", Value.FromText("テスト"),
            "mention", Value.FromText("@テスト"),
            "embed_count", Value.FromNumber(0),
            "attachment_count", Value.FromNumber(0),
            "position", Value.FromNumber(0),
            "created_at", Value.FromText("2026-01-01"));
        Value bot = RecordOf(
            "id", Value.FromText("dry-run-bot"),
            "ping", Value.FromNumber(0),
            "uptime", Value.FromNumber(0),
            "permissions", Value.NewList());
        Value emoji = RecordOf(
            "id", Value.FromText("dry-run-emoji"),
            "name", Value.FromText("テスト"));
        Value reaction = RecordOf(
            "emoji", Value.FromText("テスト"),
            "count", Value.FromNumber(1));
        Value invite = RecordOf(
            "code", Value.FromText("dry-run"),
            "uses", Value.FromNumber(0),
            "channel", channel,
            "inviter", member);
        Value voice = Vm.InitialVoiceStatus();
        Value track = RecordOf(
            "title", Value.FromText("テスト"),
            "kind", Value.FromText("speak"));
        Value recording = Vm.RecordingRecord(
            "recordings/recording-1.wav", voiceChannel,
            "dry-run-guild", "テスト", 1);
        Value transcript = Vm.TranscriptRecord(
            "（偽Discordの文字起こし）", "ja", 1, channel,
            "dry-run-guild", "テスト");
        Value target = RecordOf(
            "id", Value.FromText("dry-run-target"),
            "name", Value.FromText("テスト"),
            "display_name", Value.FromText("テスト"),
            "content", Value.FromText("引用元"));
        Value values = ListOf(Value.FromText("テスト"));
        return new Dictionary<string, Value>
        {
            { "bot", bot },
            { "guild", guild },
            { "member", member },
            { "author", member },
            { "user", member },
            { "message", message },
            { "messages", ListOf(message) },
            { "selected", Value.FromText("テスト") },
            { "values", values },
            { "message_count", Value.FromNumber(1) },
            { "emoji", emoji },
            { "reaction", reaction },
            { "before", message },
            { "after", message },
            { "channel", channel },
            { "thread", channel },
            { "invite", invite },
            { "voice", voice },
            { "track", track },
            { "recording", recording },
            { "transcript", transcript },
            { "target", target },
            { "role", role },
        };
    }
}
