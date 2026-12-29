// 📌 IR v5 ホスト境界（env・http・ホスト組み込み・SQLite）
// 🔐 envはbot宣言の許可範囲だけ、秘密名は常に拒否する。
// 🔐 httpは許可ホスト検証とSSRF対策を通った宛先だけへ送る。
// 💡 dry-runでは実環境・実通信・実ファイルを読まない。
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;

namespace SabaLang.CSharpRuntime;

// 📌 実接続ホスト（Discord側が実装する）
internal interface IHost
{
    Value? HostMessage(Value action,
        Dictionary<string, Value> context);
    Value HostCall(string name, List<Value> args,
        Dictionary<string, Value> context, int line);
    void HostAction(string name, List<Value> args, Value options,
        Value payload, Dictionary<string, Value> context, int line);
}

internal sealed partial class Vm
{
    internal static readonly string[] HostBuiltinNames =
    {
        "env", "env_list", "env_set", "env_clear", "env_list_add",
        "env_list_remove", "env_list_reset", "http_get",
        "http_post", "http_put", "http_patch", "http_delete",
        "http_head", "http_request", "find_channel", "find_role",
        "find_member", "fetch_member", "search_members",
        "list_members", "role_members", "list_roles",
        "search_roles", "list_channels", "search_channels",
        "list_categories", "fetch_message", "fetch_messages",
        "search_messages", "purge_messages", "create_channel",
        "create_role", "create_dm", "open_dm", "create_invite",
        "list_invites", "create_webhook", "list_webhooks",
        "create_thread", "create_forum_post", "list_threads",
        "find_thread", "create_forum_tag", "list_forum_tags",
        "start_stage", "stage_instance", "create_scheduled_event",
        "list_scheduled_events", "find_scheduled_event",
        "fetch_audit_logs", "create_automod_rule",
        "list_automod_rules", "create_emoji", "list_emojis",
        "find_emoji", "create_sticker", "list_stickers",
        "find_sticker", "create_soundboard_sound",
        "list_soundboard_sounds", "find_soundboard_sound",
        "local_file", "spoiler_file", "download_attachment",
        "first_attachment", "reaction_users",
        "list_reaction_users", "guild_emoji", "emoji_mention",
        "has_permission", "has_any_permission",
        "has_all_permissions", "member_permissions",
        "bot_permissions", "has_role", "has_any_role",
        "has_all_roles", "is_owner", "is_administrator",
        "is_bot_owner", "bot_owner_ids", "list_channel_overwrites",
        "channel_overwrite", "session_set", "session_get",
        "session_exists", "session_delete", "session_keys",
        "invite_join", "invite_leave", "invite_snapshot",
        "invite_stats", "invite_stats_for", "store_entries",
        "store_sum", "store_count", "top_members",
    };

    private static readonly HashSet<string> HostBuiltinSet =
        new HashSet<string>(HostBuiltinNames);

    internal static bool IsHostBuiltin(string name)
    {
        return HostBuiltinSet.Contains(name);
    }

    internal static bool IsHttpBuiltin(string name)
    {
        return name.StartsWith("http_", StringComparison.Ordinal);
    }

    internal static bool IsEnvBuiltin(string name)
    {
        return name == "env" || name.StartsWith("env_",
            StringComparison.Ordinal);
    }

    internal DateTimeOffset NowInstant()
    {
        return DryRun
            ? new DateTimeOffset(2026, 1, 1, 0, 0, 0,
                TimeSpan.Zero)
            : DateTimeOffset.UtcNow;
    }

    internal string BotTimezone()
    {
        string zone = Util.StrField(BotDecl, "timezone");
        return zone.Length > 0 ? zone : "Asia/Tokyo";
    }

    // 💡 Python版と同じ手順の疑似乱数（dry-run決定性用）
    private double NextRandom()
    {
        long state = RngState;
        state ^= state << 13;
        state ^= (long)((ulong)state >> 7);
        state ^= state << 17;
        RngState = state;
        return (ulong)state / (double)ulong.MaxValue;
    }

    private Value? RandomBuiltin(string name, List<Value> args,
        Value expr)
    {
        switch (name)
        {
            case "random_int":
            {
                if (args.Count != 2)
                {
                    return null;
                }
                double min = Math.Ceiling(ToNumber(args[0], expr));
                double max = Math.Floor(ToNumber(args[1], expr));
                if (max < min)
                {
                    throw Util.ErrorAt(
                        "random_int の範囲が正しくありません。", expr);
                }
                return Value.FromNumber(min + Math.Floor(
                    NextRandom() * (max - min + 1)));
            }
            case "random_number":
                return args.Count == 0
                    ? Value.FromNumber(NextRandom())
                    : null;
            case "chance":
                return args.Count == 1
                    ? Value.FromBool(NextRandom() * 100 <
                        ToNumber(args[0], expr))
                    : null;
            case "choice":
            case "random_choice":
            {
                if (args.Count != 1 ||
                    args[0].Kind != ValueKind.List)
                {
                    return null;
                }
                if (args[0].Items.Count == 0)
                {
                    throw Util.ErrorAt(
                        "空のリストからは選べません。", expr);
                }
                int index = (int)Math.Floor(NextRandom() *
                    args[0].Items.Count);
                return args[0].Items[Math.Min(index,
                    args[0].Items.Count - 1)];
            }
            case "shuffle":
            {
                if (args.Count != 1 ||
                    args[0].Kind != ValueKind.List)
                {
                    return null;
                }
                Value copy = args[0].DeepClone();
                for (int i = copy.Items.Count - 1; i > 0; i--)
                {
                    int j = (int)Math.Floor(NextRandom() * (i + 1));
                    Value tmp = copy.Items[i];
                    copy.Items[i] = copy.Items[j];
                    copy.Items[j] = tmp;
                }
                return copy;
            }
            default:
                return null;
        }
    }

    internal static bool HasRole(Value target, List<Value> args,
        string mode)
    {
        HashSet<string> owned = new HashSet<string>();
        if (target.Kind == ValueKind.Record)
        {
            foreach (string key in new string[]
                { "roles", "role_ids" })
            {
                Value? list = target.Get(key);
                if (list != null && list.Kind == ValueKind.List)
                {
                    foreach (Value item in list.Items)
                    {
                        owned.Add(item.Kind == ValueKind.Record
                            ? Util.ToText(item.Get("id"))
                            : Util.ToText(item));
                    }
                }
            }
        }
        List<string> wanted = new List<string>();
        foreach (Value arg in args)
        {
            if (arg.Kind == ValueKind.List)
            {
                foreach (Value item in arg.Items)
                {
                    wanted.Add(item.Kind == ValueKind.Record
                        ? Util.ToText(item.Get("id"))
                        : Util.ToText(item));
                }
            }
            else
            {
                wanted.Add(arg.Kind == ValueKind.Record
                    ? Util.ToText(arg.Get("id"))
                    : Util.ToText(arg));
            }
        }
        if (mode == "has_all_roles")
        {
            foreach (string item in wanted)
            {
                if (!owned.Contains(item))
                {
                    return false;
                }
            }
            return true;
        }
        foreach (string item in wanted)
        {
            if (owned.Contains(item))
            {
                return true;
            }
        }
        return wanted.Count == 0 && mode == "has_role"
            ? false
            : wanted.Count == 0;
    }

    internal static bool HasPermission(Value target,
        List<Value> args, string mode)
    {
        HashSet<string> owned = new HashSet<string>();
        if (target.Kind == ValueKind.Record)
        {
            Value? list = target.Get("permissions");
            if (list != null && list.Kind == ValueKind.List)
            {
                foreach (Value item in list.Items)
                {
                    owned.Add(Util.ToText(item));
                }
            }
        }
        if (owned.Contains("administrator"))
        {
            return true;
        }
        List<string> wanted = new List<string>();
        foreach (Value arg in args)
        {
            if (arg.Kind == ValueKind.List)
            {
                foreach (Value item in arg.Items)
                {
                    wanted.Add(Util.ToText(item));
                }
            }
            else
            {
                wanted.Add(Util.ToText(arg));
            }
        }
        if (mode == "has_all_permissions")
        {
            foreach (string item in wanted)
            {
                if (!owned.Contains(item))
                {
                    return false;
                }
            }
            return true;
        }
        foreach (string item in wanted)
        {
            if (owned.Contains(item))
            {
                return true;
            }
        }
        return false;
    }

    private static Value ArgAt(List<Value> args, int index)
    {
        return index >= 0 && index < args.Count
            ? args[index]
            : Value.Null;
    }

    private Value ContextValue(Dictionary<string, Value> context,
        string key)
    {
        Value value;
        return context.TryGetValue(key, out value)
            ? value
            : Value.Null;
    }

    private Value GuildFor(List<Value> args,
        Dictionary<string, Value> context)
    {
        Value first = ArgAt(args, 0);
        if (first.Kind == ValueKind.Record &&
            (first.Get("channels") != null ||
                first.Get("roles") != null ||
                first.Get("members") != null ||
                Util.ToText(first.Get("kind")) == "guild"))
        {
            return first;
        }
        return ContextValue(context, "guild");
    }

    private static Value RecordOfPairs(params object?[] pairs)
    {
        Value record = Value.NewRecord();
        for (int i = 0; i + 1 < pairs.Length; i += 2)
        {
            record.Set((string)pairs[i]!, (Value)pairs[i + 1]!);
        }
        return record;
    }

    // 📌 env（許可範囲と秘密名の判定）
    internal static bool IsSecretEnvName(string name)
    {
        HashSet<string> connectionNames = new HashSet<string>
        {
            "DATABASE_URL", "REDIS_URL", "AMQP_URL",
            "MONGODB_URI", "MONGO_URL", "MYSQL_URL",
            "POSTGRES_URL", "POSTGRESQL_URL",
        };
        string upper = name.ToUpperInvariant();
        if (connectionNames.Contains(upper))
        {
            return true;
        }
        HashSet<string> parts = new HashSet<string>
        {
            "TOKEN", "SECRET", "PASSWORD", "PASSWD", "PRIVATE",
            "CREDENTIAL", "CREDENTIALS", "KEY", "AUTH",
            "SESSION", "COOKIE", "BEARER", "DSN", "OAUTH", "JWT",
        };
        foreach (string part in upper.Split('_'))
        {
            if (parts.Contains(part))
            {
                return true;
            }
        }
        return false;
    }

    private string EnvName(Value value, int line)
    {
        if (value.Kind != ValueKind.Text)
        {
            throw new SabaException(
                "環境変数名は文字列で指定してください。（" +
                line + "行目）");
        }
        string name = value.Text;
        if (IsSecretEnvName(name))
        {
            throw new SabaException(
                "秘密らしい環境変数は読めません: " + name +
                "。（" + line + "行目）");
        }
        bool allowed = false;
        foreach (Value item in Util.ArrField(BotDecl, "env_allow"))
        {
            if (Util.ToText(item) == name)
            {
                allowed = true;
            }
        }
        if (!allowed)
        {
            throw new SabaException(
                "bot宣言のenv_allowにない環境変数は読めません: " +
                name + "。（" + line + "行目）");
        }
        return name;
    }

    private bool EnvOverrideDeclared(string name)
    {
        foreach (Value item in
            Util.ArrField(BotDecl, "env_override"))
        {
            if (Util.ToText(item) == name)
            {
                return true;
            }
        }
        return false;
    }

    private Value EnvState(string name, int line, bool create)
    {
        if (!EnvOverrideDeclared(name))
        {
            return Value.Null;
        }
        if (!DryRun && Host != null && SharedStorePath == null)
        {
            throw new SabaException(
                "env overrideにはSABA_SHARED_STORE_PATHの" +
                "指定が必要です。（" + line + "行目）");
        }
        Value? bucket = _sharedData.Get("__env_override__");
        if (bucket == null)
        {
            bucket = Value.NewRecord();
            _sharedData.Set("__env_override__", bucket);
        }
        Value? state = bucket.Get(name);
        if (state == null || state.Kind != ValueKind.Record)
        {
            state = RecordOfPairs(
                "has_set", Value.FromBool(false),
                "set", Value.FromText(""),
                "add", Value.NewList(),
                "remove", Value.NewList());
            if (create)
            {
                bucket.Set(name, state);
            }
            return state;
        }
        // 💡 壊れた状態は空として扱う（Python版と同じ）
        Value? setValue = state.Get("set");
        Value? add = state.Get("add");
        Value? remove = state.Get("remove");
        bool valid = setValue != null &&
            setValue.Kind == ValueKind.Text &&
            setValue.Text.Length <= 4000 &&
            add != null && add.Kind == ValueKind.List &&
            add.Items.Count <= 1000 &&
            remove != null && remove.Kind == ValueKind.List &&
            remove.Items.Count <= 1000;
        if (valid)
        {
            foreach (Value item in add!.Items)
            {
                if (item.Kind != ValueKind.Text ||
                    item.Text.Length == 0 ||
                    item.Text.Length > 200)
                {
                    valid = false;
                }
            }
            foreach (Value item in remove!.Items)
            {
                if (item.Kind != ValueKind.Text ||
                    item.Text.Length == 0 ||
                    item.Text.Length > 200)
                {
                    valid = false;
                }
            }
        }
        if (!valid)
        {
            Value fresh = RecordOfPairs(
                "has_set", Value.FromBool(false),
                "set", Value.FromText(""),
                "add", Value.NewList(),
                "remove", Value.NewList());
            if (create)
            {
                bucket.Set(name, fresh);
            }
            return fresh;
        }
        return state;
    }

    private static List<string> SplitEnvList(string raw)
    {
        List<string> outList = new List<string>();
        foreach (string part in Regex.Split(raw, "[,\\s]+"))
        {
            if (part.Length > 0 && !outList.Contains(part))
            {
                outList.Add(part);
            }
        }
        return outList;
    }

    private Value EnvBuiltin(string name, List<Value> args,
        int line)
    {
        string envName = EnvName(ArgAt(args, 0), line);
        if (name == "env" || name == "env_list")
        {
            Value state = EnvState(envName, line, false);
            bool hasSet = state.Kind == ValueKind.Record &&
                Util.BoolField(state, "has_set");
            string raw;
            if (hasSet)
            {
                raw = Util.StrField(state, "set");
            }
            else if (DryRun)
            {
                raw = args.Count > 1
                    ? Util.ToText(args[1])
                    : "";
            }
            else
            {
                string? found;
                raw = Environ.TryGetValue(envName, out found)
                    ? found
                    : args.Count > 1 ? Util.ToText(args[1]) : "";
            }
            if (name == "env")
            {
                return Value.FromText(raw);
            }
            List<string> items = SplitEnvList(raw);
            if (state.Kind == ValueKind.Record)
            {
                HashSet<string> removed = new HashSet<string>();
                foreach (Value item in Util.ArrField(state,
                    "remove"))
                {
                    removed.Add(Util.ToText(item));
                }
                items.RemoveAll(item => removed.Contains(item));
                foreach (Value item in Util.ArrField(state, "add"))
                {
                    string text = Util.ToText(item);
                    if (!items.Contains(text))
                    {
                        items.Add(text);
                    }
                }
            }
            Value list = Value.NewList();
            foreach (string item in items)
            {
                list.Items.Add(Value.FromText(item));
            }
            return list;
        }
        if (!EnvOverrideDeclared(envName))
        {
            throw new SabaException(
                "環境変数の上書きが許可されていません: " +
                envName + "。（" + line + "行目）");
        }
        Value state2 = EnvState(envName, line, true);
        Value addList = state2.Get("add") ?? Value.NewList();
        Value removeList = state2.Get("remove") ?? Value.NewList();
        state2.Set("add", addList);
        state2.Set("remove", removeList);
        switch (name)
        {
            case "env_set":
                state2.Set("has_set", Value.FromBool(true));
                state2.Set("set",
                    Value.FromText(Util.ToText(ArgAt(args, 1))));
                break;
            case "env_clear":
                state2.Set("has_set", Value.FromBool(false));
                state2.Set("set", Value.FromText(""));
                break;
            case "env_list_reset":
                state2.Set("has_set", Value.FromBool(false));
                state2.Set("set", Value.FromText(""));
                state2.Set("add", Value.NewList());
                state2.Set("remove", Value.NewList());
                break;
            case "env_list_add":
            {
                string item = Util.ToText(ArgAt(args, 1));
                removeList.Items.RemoveAll(
                    value => Util.ToText(value) == item);
                bool exists = false;
                foreach (Value value in addList.Items)
                {
                    if (Util.ToText(value) == item)
                    {
                        exists = true;
                    }
                }
                if (!exists && item.Length > 0)
                {
                    addList.Items.Add(Value.FromText(item));
                }
                break;
            }
            case "env_list_remove":
            {
                string item = Util.ToText(ArgAt(args, 1));
                addList.Items.RemoveAll(
                    value => Util.ToText(value) == item);
                bool exists = false;
                foreach (Value value in removeList.Items)
                {
                    if (Util.ToText(value) == item)
                    {
                        exists = true;
                    }
                }
                if (!exists && item.Length > 0)
                {
                    removeList.Items.Add(Value.FromText(item));
                }
                break;
            }
            default:
                throw new SabaException(
                    "未対応の組み込みです: " + name +
                    "。（" + line + "行目）");
        }
        SaveStore();
        return Value.Null;
    }

    // 📌 http（許可ホスト検証とSSRF対策）
    private sealed class HttpPlan
    {
        public string Method = "GET";
        public Uri Url = new Uri("https://example.com/");
        public Dictionary<string, string> Headers =
            new Dictionary<string, string>();
        public byte[]? Body;
        public double TimeoutSeconds = 5;
        public int MaxBytes = 262144;
        public bool FollowRedirects;
        public bool AllowLocal;
    }

    private static SabaException HttpError(string message, int line)
    {
        return new SabaException(
            message + "（" + line + "行目）", line);
    }

    private bool HostAllowed(string host)
    {
        foreach (Value item in
            Util.ArrField(BotDecl, "http_allow_hosts"))
        {
            string pattern = Util.ToText(item)
                .ToLowerInvariant();
            if (pattern.StartsWith("*.", StringComparison.Ordinal))
            {
                string suffix = pattern.Substring(1);
                if (host.EndsWith(suffix,
                        StringComparison.Ordinal) &&
                    host.Length > suffix.Length)
                {
                    return true;
                }
            }
            else if (pattern == host)
            {
                return true;
            }
        }
        return false;
    }

    private bool LocalAllowed(string host, int port)
    {
        string target = host + ":" + port;
        foreach (Value item in
            Util.ArrField(BotDecl, "http_allow_local"))
        {
            if (Util.ToText(item).ToLowerInvariant() == target)
            {
                return true;
            }
        }
        return false;
    }

    private static bool IsIpLiteral(string host)
    {
        IPAddress address;
        return IPAddress.TryParse(host, out address);
    }

    private static bool IsLoopbackHost(string host)
    {
        if (host == "localhost" ||
            host.EndsWith(".localhost", StringComparison.Ordinal))
        {
            return true;
        }
        IPAddress address;
        return IPAddress.TryParse(host, out address) &&
            IPAddress.IsLoopback(address);
    }

    private Uri ValidateHttpUrl(string raw, int line,
        out bool allowLocal)
    {
        allowLocal = false;
        if (raw.Length == 0 || raw.Length > 2048)
        {
            throw HttpError("httpのURLが正しくありません。", line);
        }
        foreach (char ch in raw)
        {
            if (ch < 0x20 || ch == 0x7f)
            {
                throw HttpError(
                    "httpのURLに制御文字は使えません。", line);
            }
        }
        Uri uri;
        if (!Uri.TryCreate(raw, UriKind.Absolute, out uri) ||
            (uri.Scheme != "https" && uri.Scheme != "http"))
        {
            throw HttpError(
                "httpのURLは https:// から始めてください。", line);
        }
        if (uri.UserInfo.Length > 0)
        {
            throw HttpError(
                "httpのURLへ認証情報を埋め込めません。", line);
        }
        string host = uri.Host.ToLowerInvariant();
        if (host.Length == 0)
        {
            throw HttpError("httpのURLにホストがありません。", line);
        }
        int port = uri.Port;
        allowLocal = LocalAllowed(host, port) &&
            IsLoopbackHost(host);
        if (IsLoopbackHost(host) && !allowLocal)
        {
            throw HttpError(
                "ローカル宛てのhttpは許可されていません。", line);
        }
        if (!allowLocal)
        {
            if (uri.Scheme == "http" &&
                !Util.BoolField(BotDecl, "http_allow_http"))
            {
                throw HttpError(
                    "平文httpは許可されていません。" +
                    "httpsを使ってください。", line);
            }
            if (IsIpLiteral(host))
            {
                throw HttpError(
                    "IPアドレス直接指定のhttpは使えません。", line);
            }
            if (!host.Contains(".") ||
                host.EndsWith(".local", StringComparison.Ordinal) ||
                host.EndsWith(".internal",
                    StringComparison.Ordinal) ||
                host.EndsWith(".home", StringComparison.Ordinal) ||
                host.EndsWith(".lan", StringComparison.Ordinal))
            {
                throw HttpError(
                    "httpのホスト名が正しくありません。", line);
            }
            if (!HostAllowed(host))
            {
                throw HttpError(
                    "許可されていないhttpホストです: " + host,
                    line);
            }
            int defaultPort = uri.Scheme == "https" ? 443 : 80;
            if (port != defaultPort)
            {
                throw HttpError(
                    "httpのポートは既定ポートだけ使えます。", line);
            }
        }
        return uri;
    }

    private static string HeaderValueText(Value value)
    {
        if (value.Kind == ValueKind.Number &&
            value.Number == Math.Truncate(value.Number))
        {
            return value.Number.ToString("F1",
                CultureInfo.InvariantCulture);
        }
        return Util.ToText(value);
    }

    private HttpPlan PrepareHttp(string method, string rawUrl,
        Value options, int line)
    {
        bool allowLocal;
        Uri uri = ValidateHttpUrl(rawUrl, line, out allowLocal);
        HttpPlan plan = new HttpPlan
        {
            Method = method,
            Url = uri,
            AllowLocal = allowLocal,
        };
        Value? timeoutDecl = Util.Field(BotDecl, "http_timeout");
        if (timeoutDecl != null &&
            timeoutDecl.Kind == ValueKind.Number)
        {
            plan.TimeoutSeconds = timeoutDecl.Number;
        }
        Value? maxDecl = Util.Field(BotDecl, "http_max_bytes");
        if (maxDecl != null && maxDecl.Kind == ValueKind.Number)
        {
            plan.MaxBytes = (int)maxDecl.Number;
        }
        HashSet<string> allowedKeys = new HashSet<string>
        {
            "headers", "body", "json", "timeout", "max_bytes",
            "follow_redirects", "bearer_env", "header_env",
            "query",
        };
        if (options.Kind == ValueKind.Record)
        {
            foreach (KeyValuePair<string, Value> field in
                options.Fields)
            {
                if (!allowedKeys.Contains(field.Key))
                {
                    throw HttpError(
                        "httpのoptionsに知らない項目があります: " +
                        field.Key, line);
                }
            }
        }
        Value? timeout = Util.Field(options, "timeout");
        if (timeout != null && timeout.Kind == ValueKind.Number)
        {
            plan.TimeoutSeconds = timeout.Number;
        }
        if (plan.TimeoutSeconds < 0.1 ||
            plan.TimeoutSeconds > 30)
        {
            throw HttpError(
                "httpのtimeoutは0.1〜30秒です。", line);
        }
        Value? maxBytes = Util.Field(options, "max_bytes");
        if (maxBytes != null && maxBytes.Kind == ValueKind.Number)
        {
            plan.MaxBytes = (int)maxBytes.Number;
        }
        if (plan.MaxBytes < 1024 || plan.MaxBytes > 1048576)
        {
            throw HttpError(
                "httpのmax_bytesは1024〜1048576です。", line);
        }
        plan.FollowRedirects = Util.BoolField(options,
            "follow_redirects");
        HashSet<string> forbidden = new HashSet<string>
        {
            "host", "content-length", "connection",
            "transfer-encoding", "proxy-authorization",
            "proxy-connection", "te", "trailer", "upgrade",
            "expect",
        };
        Value? headers = Util.Field(options, "headers");
        if (headers != null && headers.Kind == ValueKind.Record)
        {
            if (headers.Fields.Count > 20)
            {
                throw HttpError(
                    "httpのheadersは20件までです。", line);
            }
            foreach (KeyValuePair<string, Value> field in
                headers.Fields)
            {
                string name = field.Key;
                if (!Regex.IsMatch(name,
                        "^[A-Za-z0-9!#$%&'*+.^_`|~-]+$") ||
                    forbidden.Contains(name.ToLowerInvariant()))
                {
                    throw HttpError(
                        "httpのヘッダー名が正しくありません: " +
                        name, line);
                }
                string value = HeaderValueText(field.Value);
                if (value.Length > 4096 ||
                    Regex.IsMatch(value, "[\\x00-\\x1f\\x7f]"))
                {
                    throw HttpError(
                        "httpのヘッダー値が正しくありません。",
                        line);
                }
                plan.Headers[name] = value;
            }
        }
        if (!plan.Headers.ContainsKey("User-Agent"))
        {
            plan.Headers["User-Agent"] = "SabaLang/0.36.0";
        }
        if (!plan.Headers.ContainsKey("Accept"))
        {
            plan.Headers["Accept"] = "application/json, */*";
        }
        string bearerEnv = Util.StrField(options, "bearer_env");
        if (bearerEnv.Length > 0)
        {
            if (!Regex.IsMatch(bearerEnv,
                    "^[A-Z][A-Z0-9_]{0,63}$"))
            {
                throw HttpError(
                    "bearer_envの名前が正しくありません。", line);
            }
            string? secret;
            if (!Environ.TryGetValue(bearerEnv, out secret) ||
                string.IsNullOrEmpty(secret))
            {
                throw HttpError(
                    "bearer_envの環境変数が設定されていません。",
                    line);
            }
            plan.Headers["Authorization"] = "Bearer " + secret;
        }
        Value? headerEnv = Util.Field(options, "header_env");
        if (headerEnv != null &&
            headerEnv.Kind == ValueKind.Record)
        {
            if (headerEnv.Fields.Count > 5)
            {
                throw HttpError(
                    "header_envは5件までです。", line);
            }
            foreach (KeyValuePair<string, Value> field in
                headerEnv.Fields)
            {
                string envName = Util.ToText(field.Value);
                if (!Regex.IsMatch(envName,
                        "^[A-Z][A-Z0-9_]{0,63}$"))
                {
                    throw HttpError(
                        "header_envの名前が正しくありません。",
                        line);
                }
                string? secret;
                if (!Environ.TryGetValue(envName, out secret) ||
                    string.IsNullOrEmpty(secret))
                {
                    throw HttpError(
                        "header_envの環境変数が" +
                        "設定されていません。", line);
                }
                plan.Headers[field.Key] = secret;
            }
        }
        Value? body = Util.Field(options, "body");
        Value? json = Util.Field(options, "json");
        bool hasBody = body != null &&
            body.Kind != ValueKind.Null;
        bool hasJson = json != null &&
            json.Kind != ValueKind.Null;
        if (hasBody && hasJson)
        {
            throw HttpError(
                "httpのbodyとjsonは同時に指定できません。", line);
        }
        if ((method == "GET" || method == "HEAD") &&
            (hasBody || hasJson))
        {
            throw HttpError(
                "GET/HEADへbodyは付けられません。", line);
        }
        if (hasJson)
        {
            JsonNode? node = Util.ToJson(json!);
            string text = node == null
                ? "null"
                : node.ToJsonString(JsonOptions());
            plan.Body = Encoding.UTF8.GetBytes(text);
            if (!plan.Headers.ContainsKey("Content-Type"))
            {
                plan.Headers["Content-Type"] = "application/json";
            }
        }
        else if (hasBody)
        {
            if (body!.Kind != ValueKind.Text)
            {
                throw HttpError(
                    "httpのbodyは文字列で指定してください。", line);
            }
            plan.Body = Encoding.UTF8.GetBytes(body.Text);
        }
        if (plan.Body != null && plan.Body.Length > 65536)
        {
            throw HttpError(
                "httpの送信内容は65536バイトまでです。", line);
        }
        Value? query = Util.Field(options, "query");
        if (query != null && query.Kind == ValueKind.Record)
        {
            if (query.Fields.Count > 20)
            {
                throw HttpError("httpのqueryは20件までです。",
                    line);
            }
            List<string> pairs = new List<string>();
            foreach (KeyValuePair<string, Value> field in
                query.Fields)
            {
                if (field.Value.Kind == ValueKind.Null)
                {
                    continue;
                }
                pairs.Add(Uri.EscapeDataString(field.Key) + "=" +
                    Uri.EscapeDataString(
                        HeaderValueText(field.Value)));
            }
            if (pairs.Count > 0)
            {
                string separator = uri.Query.Length > 0 ? "&" : "?";
                plan.Url = new Uri(uri.ToString() + separator +
                    string.Join("&", pairs));
            }
        }
        return plan;
    }

    private static bool IsPublicAddress(IPAddress address)
    {
        if (IPAddress.IsLoopback(address))
        {
            return false;
        }
        byte[] bytes = address.GetAddressBytes();
        if (address.AddressFamily == AddressFamily.InterNetwork)
        {
            int a = bytes[0];
            int b = bytes[1];
            if (a == 0 || a == 10 || a == 127 || a >= 224)
            {
                return false;
            }
            if (a == 100 && b >= 64 && b <= 127)
            {
                return false;
            }
            if (a == 169 && b == 254)
            {
                return false;
            }
            if (a == 172 && b >= 16 && b <= 31)
            {
                return false;
            }
            if (a == 192 && (b == 0 || b == 88 || b == 168))
            {
                return false;
            }
            if (a == 198 && (b == 18 || b == 19 || b == 51))
            {
                return false;
            }
            if (a == 203 && b == 0)
            {
                return false;
            }
            return true;
        }
        if (address.AddressFamily ==
            AddressFamily.InterNetworkV6)
        {
            if (address.IsIPv6LinkLocal ||
                address.IsIPv6SiteLocal ||
                address.IsIPv6Multicast)
            {
                return false;
            }
            // 💡 グローバルユニキャスト 2000::/3 のみ
            if ((bytes[0] & 0xe0) != 0x20)
            {
                return false;
            }
            // 💡 文書用 2001:db8::/32 を除く
            if (bytes[0] == 0x20 && bytes[1] == 0x01 &&
                bytes[2] == 0x0d && bytes[3] == 0xb8)
            {
                return false;
            }
            return true;
        }
        return false;
    }

    private Value HttpBuiltin(string name, List<Value> args,
        Scope scope, int line)
    {
        string method;
        string rawUrl;
        Value options;
        if (name == "http_request")
        {
            method = Util.ToText(ArgAt(args, 0))
                .ToUpperInvariant();
            rawUrl = Util.ToText(ArgAt(args, 1));
            options = ArgAt(args, 2);
        }
        else
        {
            method = name.Substring("http_".Length)
                .ToUpperInvariant();
            rawUrl = Util.ToText(ArgAt(args, 0));
            options = ArgAt(args, 1);
        }
        if (!new HashSet<string>
            { "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD" }
            .Contains(method))
        {
            throw HttpError("httpのメソッドが正しくありません。",
                line);
        }
        if (options.Kind != ValueKind.Record)
        {
            options = Value.NewRecord();
        }
        HttpPlan plan = PrepareHttp(method, rawUrl, options, line);
        if (DryRun)
        {
            Value action = Value.NewRecord();
            action.Set("kind", Value.FromText("host_call"));
            action.Set("name", Value.FromText(name));
            Value summaryArgs = Value.NewList();
            summaryArgs.Items.Add(Value.FromText(rawUrl));
            summaryArgs.Items.Add(HostSummary(options));
            action.Set("args", summaryArgs);
            Actions.Add(action);
            return RecordOfPairs(
                "ok", Value.FromBool(true),
                "status", Value.FromNumber(200),
                "json", Value.NewRecord(),
                "text", Value.FromText(""),
                "headers", Value.NewRecord(),
                "url", Value.FromText(plan.Url.ToString()),
                "bytes", Value.FromNumber(0));
        }
        return PerformHttp(plan, line);
    }

    private Value PerformHttp(HttpPlan plan, int line)
    {
        DateTimeOffset deadline = DateTimeOffset.UtcNow
            .AddSeconds(plan.TimeoutSeconds);
        HttpPlan current = plan;
        for (int redirect = 0; redirect <= 3; redirect++)
        {
            Value result;
            int status;
            string location;
            SendHttpOnce(current, deadline, line, out result,
                out status, out location);
            bool isRedirect = status == 301 || status == 302 ||
                status == 303 || status == 307 || status == 308;
            if (!isRedirect || location.Length == 0 ||
                !current.FollowRedirects)
            {
                return result;
            }
            if (redirect == 3)
            {
                throw HttpError(
                    "httpのリダイレクトが多すぎます。", line);
            }
            Uri next = new Uri(current.Url, location);
            bool allowLocal;
            ValidateHttpUrl(next.ToString(), line, out allowLocal);
            HttpPlan nextPlan = new HttpPlan
            {
                Method = status == 303 ||
                    ((status == 301 || status == 302) &&
                        current.Method != "GET" &&
                        current.Method != "HEAD")
                    ? "GET"
                    : current.Method,
                Url = next,
                TimeoutSeconds = current.TimeoutSeconds,
                MaxBytes = current.MaxBytes,
                FollowRedirects = current.FollowRedirects,
                AllowLocal = allowLocal,
                Body = status == 303 ? null : current.Body,
            };
            foreach (KeyValuePair<string, string> header in
                current.Headers)
            {
                if (header.Key.Equals("Authorization",
                        StringComparison.OrdinalIgnoreCase) ||
                    header.Key.Equals("Cookie",
                        StringComparison.OrdinalIgnoreCase))
                {
                    continue;
                }
                nextPlan.Headers[header.Key] = header.Value;
            }
            current = nextPlan;
        }
        throw HttpError("httpのリダイレクトが多すぎます。", line);
    }

    private void SendHttpOnce(HttpPlan plan,
        DateTimeOffset deadline, int line, out Value result,
        out int status, out string location)
    {
        IPAddress[] addresses;
        try
        {
            addresses = Dns.GetHostAddresses(plan.Url.Host);
        }
        catch (Exception ex) when (
            ex is SocketException || ex is ArgumentException)
        {
            throw HttpError("httpのホストを解決できませんでした。",
                line);
        }
        if (addresses.Length == 0)
        {
            throw HttpError("httpのホストを解決できませんでした。",
                line);
        }
        foreach (IPAddress address in addresses)
        {
            bool ok = plan.AllowLocal
                ? IPAddress.IsLoopback(address)
                : IsPublicAddress(address);
            if (!ok)
            {
                throw HttpError(
                    "httpの宛先が公開アドレスではありません。",
                    line);
            }
        }
        IPAddress pinned = addresses[0];
        SocketsHttpHandler handler = new SocketsHttpHandler
        {
            AllowAutoRedirect = false,
            ConnectCallback = async (context, cancellation) =>
            {
                Socket socket = new Socket(pinned.AddressFamily,
                    SocketType.Stream, ProtocolType.Tcp);
                try
                {
                    await socket.ConnectAsync(
                        new IPEndPoint(pinned, plan.Url.Port),
                        cancellation);
                    return new NetworkStream(socket, true);
                }
                catch
                {
                    socket.Dispose();
                    throw;
                }
            },
        };
        using HttpClient client = new HttpClient(handler);
        client.Timeout = Timeout.InfiniteTimeSpan;
        using HttpRequestMessage request =
            new HttpRequestMessage(new HttpMethod(plan.Method),
                plan.Url);
        foreach (KeyValuePair<string, string> header in
            plan.Headers)
        {
            if (header.Key.Equals("Content-Type",
                    StringComparison.OrdinalIgnoreCase))
            {
                continue;
            }
            request.Headers.TryAddWithoutValidation(header.Key,
                header.Value);
        }
        if (plan.Body != null)
        {
            request.Content = new ByteArrayContent(plan.Body);
            string contentType;
            if (plan.Headers.TryGetValue("Content-Type",
                    out contentType))
            {
                request.Content.Headers.TryAddWithoutValidation(
                    "Content-Type", contentType);
            }
        }
        TimeSpan remaining = deadline - DateTimeOffset.UtcNow;
        if (remaining <= TimeSpan.Zero)
        {
            throw HttpError("httpがタイムアウトしました。", line);
        }
        using CancellationTokenSource cts =
            new CancellationTokenSource(remaining);
        HttpResponseMessage response;
        byte[] bodyBytes;
        try
        {
            response = client.SendAsync(request,
                HttpCompletionOption.ResponseHeadersRead, cts.Token)
                .GetAwaiter().GetResult();
            using Stream stream = response.Content
                .ReadAsStreamAsync(cts.Token).GetAwaiter()
                .GetResult();
            using MemoryStream memory = new MemoryStream();
            byte[] buffer = new byte[8192];
            int read;
            while ((read = stream.ReadAsync(buffer, 0,
                    buffer.Length, cts.Token).GetAwaiter()
                    .GetResult()) > 0)
            {
                if (memory.Length + read > plan.MaxBytes)
                {
                    throw HttpError(
                        "httpの応答がmax_bytesを超えました。",
                        line);
                }
                memory.Write(buffer, 0, read);
            }
            bodyBytes = memory.ToArray();
        }
        catch (OperationCanceledException)
        {
            throw HttpError("httpがタイムアウトしました。", line);
        }
        catch (HttpRequestException)
        {
            throw HttpError("httpの通信に失敗しました。", line);
        }
        using (response)
        {
            status = (int)response.StatusCode;
            location = response.Headers.Location == null
                ? ""
                : response.Headers.Location.ToString();
            Value headers = Value.NewRecord();
            foreach (KeyValuePair<string, IEnumerable<string>>
                header in response.Headers)
            {
                headers.Set(header.Key.ToLowerInvariant(),
                    Value.FromText(string.Join(", ",
                        header.Value)));
            }
            foreach (KeyValuePair<string, IEnumerable<string>>
                header in response.Content.Headers)
            {
                headers.Set(header.Key.ToLowerInvariant(),
                    Value.FromText(string.Join(", ",
                        header.Value)));
            }
            string text = Encoding.UTF8.GetString(bodyBytes);
            Value json = Value.Null;
            string contentTypeText = response.Content.Headers
                .ContentType == null
                ? ""
                : response.Content.Headers.ContentType.ToString();
            string trimmed = text.TrimStart();
            if (contentTypeText.Contains("json") ||
                trimmed.StartsWith("{", StringComparison.Ordinal) ||
                trimmed.StartsWith("[", StringComparison.Ordinal))
            {
                try
                {
                    using JsonDocument document =
                        JsonDocument.Parse(text);
                    json = Util.FromJson(document.RootElement);
                }
                catch (JsonException)
                {
                    json = Value.Null;
                }
            }
            result = RecordOfPairs(
                "status", Value.FromNumber(status),
                "ok", Value.FromBool(status >= 200 && status < 300),
                "headers", headers,
                "text", Value.FromText(text),
                "json", json,
                "url", Value.FromText(plan.Url.ToString()),
                "bytes", Value.FromNumber(bodyBytes.Length));
        }
    }

    // 📌 ホスト組み込み（dry-run戻り値はPython版とそろえる）
    private Value HostBuiltin(string name, List<Value> args,
        Scope scope, Value expr)
    {
        int line = Util.LineOf(expr);
        if (IsEnvBuiltin(name))
        {
            return EnvBuiltin(name, args, line);
        }
        if (IsHttpBuiltin(name))
        {
            return HttpBuiltin(name, args, scope, line);
        }
        Dictionary<string, Value> context = scope.Context;
        Value guild = GuildFor(args, context);
        switch (name)
        {
            case "has_permission":
            case "has_any_permission":
            case "has_all_permissions":
                return Value.FromBool(HasPermission(ArgAt(args, 0),
                    args.GetRange(1, Math.Max(0, args.Count - 1)),
                    name));
            case "has_role":
            case "has_any_role":
            case "has_all_roles":
                return Value.FromBool(HasRole(ArgAt(args, 0),
                    args.GetRange(1, Math.Max(0, args.Count - 1)),
                    name));
            case "member_permissions":
            case "bot_permissions":
            {
                Value target = name == "bot_permissions"
                    ? ContextValue(context, "bot")
                    : ArgAt(args, 0);
                Value? permissions = target.Kind ==
                        ValueKind.Record
                    ? target.Get("permissions")
                    : null;
                return permissions == null
                    ? Value.NewList()
                    : permissions.DeepClone();
            }
            case "is_owner":
            {
                Value target = ArgAt(args, 0);
                string targetId = target.Kind == ValueKind.Record
                    ? Util.ToText(target.Get("id"))
                    : Util.ToText(target);
                string ownerId = guild.Kind == ValueKind.Record
                    ? Util.ToText(guild.Get("owner_id"))
                    : "";
                return Value.FromBool(targetId.Length > 0 &&
                    targetId == ownerId);
            }
            case "is_administrator":
                return Value.FromBool(HasPermission(ArgAt(args, 0),
                    new List<Value>
                    {
                        Value.FromText("administrator"),
                    }, "has_permission"));
            case "is_bot_owner":
            {
                Value target = ArgAt(args, 0);
                string targetId = target.Kind == ValueKind.Record
                    ? Util.ToText(target.Get("id"))
                    : Util.ToText(target);
                return Value.FromBool(
                    BotOwnerIds().Contains(targetId));
            }
            case "bot_owner_ids":
            {
                Value list = Value.NewList();
                foreach (string id in BotOwnerIds())
                {
                    list.Items.Add(Value.FromText(id));
                }
                return list;
            }
            case "find_channel":
            case "find_role":
            case "find_member":
            case "fetch_member":
            case "find_thread":
            case "find_emoji":
            case "find_sticker":
            case "find_scheduled_event":
            case "find_soundboard_sound":
            {
                string key = name == "find_channel" ||
                        name == "find_thread"
                    ? "channels"
                    : name == "find_role" ? "roles"
                    : name == "find_emoji" ? "emojis"
                    : name == "find_sticker" ? "stickers"
                    : "members";
                string wanted = Util.ToText(ArgAt(args, 1));
                if (wanted.Length > 0 &&
                    guild.Kind == ValueKind.Record)
                {
                    Value? rows = guild.Get(key);
                    if (rows != null &&
                        rows.Kind == ValueKind.List)
                    {
                        foreach (Value row in rows.Items)
                        {
                            if (row.Kind == ValueKind.Record &&
                                (Util.ToText(row.Get("id")) ==
                                    wanted ||
                                 Util.ToText(row.Get("name")) ==
                                    wanted))
                            {
                                return row;
                            }
                        }
                    }
                }
                if (Host != null && !DryRun)
                {
                    return Host.HostCall(name, args, context, line);
                }
                return Value.Null;
            }
            case "list_members":
            case "search_members":
            case "role_members":
            case "list_roles":
            case "search_roles":
            case "list_channels":
            case "search_channels":
            case "list_categories":
            case "list_invites":
            case "list_threads":
            case "list_emojis":
            case "list_stickers":
            case "list_scheduled_events":
            case "list_automod_rules":
            case "list_webhooks":
            case "list_forum_tags":
            case "list_soundboard_sounds":
            case "reaction_users":
            case "list_reaction_users":
            case "list_channel_overwrites":
            {
                if (Host != null && !DryRun)
                {
                    return Host.HostCall(name, args, context, line);
                }
                if (name == "list_channel_overwrites")
                {
                    Value channel = ArgAt(args, 0);
                    Value? overwrites = channel.Kind ==
                            ValueKind.Record
                        ? channel.Get("overwrites")
                        : null;
                    return overwrites == null
                        ? Value.NewList()
                        : overwrites.DeepClone();
                }
                string key = name.Contains("member") ||
                        name == "role_members"
                    ? "members"
                    : name.Contains("role") ? "roles"
                    : name.Contains("channel") ||
                        name == "list_categories" ? "channels"
                    : name.Contains("invite") ? "invites"
                    : name.Contains("thread") ? "threads"
                    : "";
                if (key.Length > 0 &&
                    guild.Kind == ValueKind.Record)
                {
                    Value? rows = guild.Get(key);
                    if (rows != null &&
                        rows.Kind == ValueKind.List)
                    {
                        return rows.DeepClone();
                    }
                }
                return Value.NewList();
            }
            case "channel_overwrite":
            {
                Value channel = ArgAt(args, 0);
                string wanted = Util.ToText(ArgAt(args, 1));
                Value? overwrites = channel.Kind ==
                        ValueKind.Record
                    ? channel.Get("overwrites")
                    : null;
                if (overwrites != null &&
                    overwrites.Kind == ValueKind.List)
                {
                    foreach (Value row in overwrites.Items)
                    {
                        if (row.Kind == ValueKind.Record &&
                            Util.ToText(row.Get("id")) == wanted)
                        {
                            return row;
                        }
                    }
                }
                return Value.Null;
            }
            case "fetch_message":
            case "fetch_messages":
            case "search_messages":
            case "first_attachment":
            {
                if (Host != null && !DryRun)
                {
                    return Host.HostCall(name, args, context, line);
                }
                Value message = ContextValue(context, "message");
                if (name == "fetch_message")
                {
                    return message;
                }
                if (name == "first_attachment")
                {
                    Value? attachments = message.Kind ==
                            ValueKind.Record
                        ? message.Get("attachments")
                        : null;
                    return attachments != null &&
                        attachments.Kind == ValueKind.List &&
                        attachments.Items.Count > 0
                        ? attachments.Items[0]
                        : Value.Null;
                }
                Value list = Value.NewList();
                if (message.Kind != ValueKind.Null)
                {
                    list.Items.Add(message);
                }
                return list;
            }
            case "local_file":
            case "spoiler_file":
            case "download_attachment":
            {
                if (Host != null && !DryRun)
                {
                    return Host.HostCall(name, args, context, line);
                }
                string path = name == "download_attachment"
                    ? Util.ToText(ArgAt(args, 1))
                    : Util.ToText(ArgAt(args, 0));
                string filename = path.Replace('\\', '/');
                int slash = filename.LastIndexOf('/');
                if (slash >= 0)
                {
                    filename = filename.Substring(slash + 1);
                }
                if (filename.Length == 0)
                {
                    filename = "file";
                }
                return RecordOfPairs(
                    "id", Value.FromText("dry-run-attachment"),
                    "name", Value.FromText(filename),
                    "filename", Value.FromText(filename),
                    "url", Value.FromText(path),
                    "size", Value.FromNumber(0),
                    "spoiler", Value.FromBool(
                        name == "spoiler_file"));
            }
            case "session_set":
            case "session_get":
            case "session_exists":
            case "session_delete":
            case "session_keys":
                return SessionBuiltin(name, args);
            case "invite_join":
            case "invite_leave":
            case "invite_snapshot":
            case "invite_stats":
            case "invite_stats_for":
                return InviteBuiltin(name, args, context);
            case "store_entries":
            case "store_sum":
            case "store_count":
            case "top_members":
                return StoreBuiltin(name, args, line);
            default:
            {
                if (Host != null && !DryRun)
                {
                    return Host.HostCall(name, args, context, line);
                }
                HostCounter++;
                Value action = Value.NewRecord();
                action.Set("kind", Value.FromText("host_call"));
                action.Set("name", Value.FromText(name));
                Value summaryArgs = Value.NewList();
                foreach (Value arg in args)
                {
                    summaryArgs.Items.Add(HostSummary(arg));
                }
                action.Set("args", summaryArgs);
                Actions.Add(action);
                string label = args.Count > 0
                    ? Util.ToText(args[args.Count - 1])
                    : name;
                if (label.Length == 0)
                {
                    label = name;
                }
                return RecordOfPairs(
                    "id", Value.FromText(
                        "dry-run-" + name + "-" + HostCounter),
                    "name", Value.FromText(label),
                    "code", Value.FromText(
                        "dry-run-" + HostCounter),
                    "url", Value.FromText(
                        "https://discord.com/dry-run/" + name));
            }
        }
    }

    private List<string> BotOwnerIds()
    {
        List<string> ids = new List<string>();
        foreach (Value item in Util.ArrField(BotDecl, "owner_ids"))
        {
            ids.Add(Util.ToText(item));
        }
        string ownerEnv = Util.StrField(BotDecl, "owner_env");
        if (ownerEnv.Length > 0 && !IsSecretEnvName(ownerEnv) &&
            !DryRun)
        {
            string? raw;
            if (Environ.TryGetValue(ownerEnv, out raw) &&
                raw != null)
            {
                foreach (string id in SplitEnvList(raw))
                {
                    if (!ids.Contains(id))
                    {
                        ids.Add(id);
                    }
                }
            }
        }
        return ids;
    }

    private Value SessionBucket()
    {
        Value? bucket = _storeData.Get("__sessions__");
        if (bucket == null || bucket.Kind != ValueKind.Record)
        {
            bucket = Value.NewRecord();
            _storeData.Set("__sessions__", bucket);
        }
        return bucket;
    }

    private Value SessionBuiltin(string name, List<Value> args)
    {
        Value bucket = SessionBucket();
        string key = Util.ToText(ArgAt(args, 0));
        switch (name)
        {
            case "session_set":
                bucket.Set(key, ArgAt(args, 1).DeepClone());
                SaveStore();
                return Value.Null;
            case "session_get":
            {
                Value? found = bucket.Get(key);
                return found == null
                    ? ArgAt(args, 1).DeepClone()
                    : found.DeepClone();
            }
            case "session_exists":
                return Value.FromBool(bucket.Has(key));
            case "session_delete":
            {
                bool existed = bucket.Has(key);
                bucket.Fields.RemoveAll(
                    field => field.Key == key);
                SaveStore();
                return Value.FromBool(existed);
            }
            case "session_keys":
            {
                List<string> keys = new List<string>();
                foreach (KeyValuePair<string, Value> field in
                    bucket.Fields)
                {
                    keys.Add(field.Key);
                }
                keys.Sort(StringComparer.Ordinal);
                Value list = Value.NewList();
                foreach (string item in keys)
                {
                    list.Items.Add(Value.FromText(item));
                }
                return list;
            }
            default:
                return Value.Null;
        }
    }

    private Value InviteBucket()
    {
        Value? bucket = _storeData.Get("__invites__");
        if (bucket == null || bucket.Kind != ValueKind.Record)
        {
            bucket = Value.NewRecord();
            _storeData.Set("__invites__", bucket);
        }
        return bucket;
    }

    private Value InviteBuiltin(string name, List<Value> args,
        Dictionary<string, Value> context)
    {
        Value bucket = InviteBucket();
        if (name == "invite_snapshot")
        {
            Value guild = GuildFor(args, context);
            Value snapshot = Value.NewRecord();
            Value? invites = guild.Kind == ValueKind.Record
                ? guild.Get("invites")
                : null;
            if (invites != null && invites.Kind == ValueKind.List)
            {
                foreach (Value invite in invites.Items)
                {
                    string id = invite.Kind == ValueKind.Record
                        ? Util.ToText(invite.Get("code"))
                        : Util.ToText(invite);
                    if (id.Length == 0 &&
                        invite.Kind == ValueKind.Record)
                    {
                        id = Util.ToText(invite.Get("id"));
                    }
                    snapshot.Set(id, invite.DeepClone());
                }
            }
            bucket.Set("snapshot", snapshot.DeepClone());
            SaveStore();
            return snapshot;
        }
        if (name == "invite_join" || name == "invite_leave")
        {
            string key = name == "invite_join"
                ? "joins"
                : "leaves";
            Value? records = bucket.Get(key);
            if (records == null || records.Kind != ValueKind.List)
            {
                records = Value.NewList();
                bucket.Set(key, records);
            }
            Value record = RecordOfPairs(
                "member", HostSummary(ArgAt(args, 0)),
                "invite", HostSummary(ArgAt(args, 1)));
            records.Items.Add(record.DeepClone());
            SaveStore();
            return record;
        }
        Value? joins = bucket.Get("joins");
        Value? leaves = bucket.Get("leaves");
        int joinCount = joins != null &&
            joins.Kind == ValueKind.List ? joins.Items.Count : 0;
        int leaveCount = leaves != null &&
            leaves.Kind == ValueKind.List ? leaves.Items.Count : 0;
        return RecordOfPairs(
            "joins", Value.FromNumber(joinCount),
            "leaves", Value.FromNumber(leaveCount),
            "records", joins == null
                ? Value.NewList()
                : joins.DeepClone());
    }

    private Value StoreBuiltin(string name, List<Value> args,
        int line)
    {
        string fieldName = Util.ToText(ArgAt(args, 0));
        Value entries = Value.NewList();
        foreach (KeyValuePair<string, Value> bucketField in
            _storeData.Fields)
        {
            if (bucketField.Key.StartsWith("__",
                    StringComparison.Ordinal) ||
                bucketField.Value.Kind != ValueKind.Record)
            {
                continue;
            }
            Value row = Value.NewRecord();
            row.Set("id", Value.FromText(bucketField.Key));
            foreach (KeyValuePair<string, Value> field in
                bucketField.Value.Fields)
            {
                row.Set(field.Key, field.Value.DeepClone());
            }
            entries.Items.Add(row);
        }
        if (name == "store_entries")
        {
            return entries;
        }
        if (name == "store_count")
        {
            return Value.FromNumber(entries.Items.Count);
        }
        if (name == "store_sum")
        {
            double total = 0;
            foreach (Value row in entries.Items)
            {
                Value? value = row.Get(fieldName);
                if (value == null ||
                    value.Kind == ValueKind.Null)
                {
                    continue;
                }
                if (value.Kind != ValueKind.Number)
                {
                    throw new SabaException(
                        "store_sumの対象が数値ではありません: " +
                        fieldName + "。（" + line + "行目）");
                }
                total += value.Number;
            }
            return Value.FromNumber(total);
        }
        // 💡 top_members: 数値項目の降順
        List<Value> rows = new List<Value>(entries.Items);
        rows.Sort((a, b) =>
        {
            double av = a.Get(fieldName) != null &&
                a.Get(fieldName)!.Kind == ValueKind.Number
                ? a.Get(fieldName)!.Number
                : 0;
            double bv = b.Get(fieldName) != null &&
                b.Get(fieldName)!.Kind == ValueKind.Number
                ? b.Get(fieldName)!.Number
                : 0;
            return bv.CompareTo(av);
        });
        int limit = args.Count > 1 &&
            args[1].Kind == ValueKind.Number
            ? (int)args[1].Number
            : 10;
        Value outList = Value.NewList();
        for (int i = 0; i < Math.Min(limit, rows.Count); i++)
        {
            outList.Items.Add(rows[i]);
        }
        return outList;
    }
}

// 📌 SQLite store（依存追加なしでlibsqlite3を直接呼ぶ）
// 💡 表はPython版SqliteStoreと同じ。ライブラリが無い環境では
// 💡 JSONへ黙って落とさず明示エラーにする。
internal static class SqliteStore
{
    private static bool _resolverSet;

    private static void EnsureResolver()
    {
        if (_resolverSet)
        {
            return;
        }
        _resolverSet = true;
        NativeLibrary.SetDllImportResolver(
            typeof(SqliteStore).Assembly, (name, assembly, path) =>
            {
                if (name != "sqlite3")
                {
                    return IntPtr.Zero;
                }
                string[] candidates =
                {
                    "sqlite3", "libsqlite3.so.0", "libsqlite3.so",
                    "winsqlite3.dll", "libsqlite3.dylib",
                    "/usr/lib/x86_64-linux-gnu/libsqlite3.so.0",
                    "/usr/lib/libsqlite3.so.0",
                    "/opt/homebrew/lib/libsqlite3.dylib",
                };
                foreach (string candidate in candidates)
                {
                    IntPtr handle;
                    if (NativeLibrary.TryLoad(candidate,
                            out handle))
                    {
                        return handle;
                    }
                }
                return IntPtr.Zero;
            });
    }

    [DllImport("sqlite3", CallingConvention =
        CallingConvention.Cdecl)]
    private static extern int sqlite3_open(byte[] filename,
        out IntPtr db);

    [DllImport("sqlite3", CallingConvention =
        CallingConvention.Cdecl)]
    private static extern int sqlite3_close(IntPtr db);

    [DllImport("sqlite3", CallingConvention =
        CallingConvention.Cdecl)]
    private static extern int sqlite3_exec(IntPtr db, byte[] sql,
        IntPtr callback, IntPtr arg, out IntPtr errmsg);

    [DllImport("sqlite3", CallingConvention =
        CallingConvention.Cdecl)]
    private static extern int sqlite3_prepare_v2(IntPtr db,
        byte[] sql, int nbyte, out IntPtr stmt, IntPtr tail);

    [DllImport("sqlite3", CallingConvention =
        CallingConvention.Cdecl)]
    private static extern int sqlite3_bind_text(IntPtr stmt,
        int index, byte[] text, int n, IntPtr destructor);

    [DllImport("sqlite3", CallingConvention =
        CallingConvention.Cdecl)]
    private static extern int sqlite3_step(IntPtr stmt);

    [DllImport("sqlite3", CallingConvention =
        CallingConvention.Cdecl)]
    private static extern IntPtr sqlite3_column_text(IntPtr stmt,
        int index);

    [DllImport("sqlite3", CallingConvention =
        CallingConvention.Cdecl)]
    private static extern int sqlite3_finalize(IntPtr stmt);

    [DllImport("sqlite3", CallingConvention =
        CallingConvention.Cdecl)]
    private static extern IntPtr sqlite3_errmsg(IntPtr db);

    private static byte[] Utf8(string text)
    {
        byte[] bytes = Encoding.UTF8.GetBytes(text);
        byte[] terminated = new byte[bytes.Length + 1];
        Array.Copy(bytes, terminated, bytes.Length);
        return terminated;
    }

    private sealed class Db : IDisposable
    {
        public IntPtr Handle;

        public void Dispose()
        {
            if (Handle != IntPtr.Zero)
            {
                sqlite3_close(Handle);
                Handle = IntPtr.Zero;
            }
        }
    }

    private static Db Open(string path)
    {
        EnsureResolver();
        string? directory = Path.GetDirectoryName(
            Path.GetFullPath(path));
        if (!string.IsNullOrEmpty(directory))
        {
            Directory.CreateDirectory(directory);
        }
        IntPtr handle;
        int rc;
        try
        {
            rc = sqlite3_open(Utf8(path), out handle);
        }
        catch (DllNotFoundException)
        {
            throw new SabaException(
                "SQLiteライブラリ（libsqlite3）が見つかりません。" +
                ".db/.sqliteのstoreにはlibsqlite3が必要です。" +
                "JSON保存先を使うかlibsqlite3を入れてください。");
        }
        if (rc != 0 || handle == IntPtr.Zero)
        {
            string message = handle == IntPtr.Zero
                ? ""
                : Marshal.PtrToStringUTF8(
                    sqlite3_errmsg(handle)) ?? "";
            if (handle != IntPtr.Zero)
            {
                sqlite3_close(handle);
            }
            throw new SabaException(
                "SQLite storeを開けません" +
                (message.Length > 0 ? ": " + message : "") + "。");
        }
        Db db = new Db { Handle = handle };
        Exec(db, "PRAGMA journal_mode=WAL;");
        Exec(db, "PRAGMA busy_timeout=5000;");
        Exec(db,
            "CREATE TABLE IF NOT EXISTS sabalang_store (" +
            "scope TEXT NOT NULL, scope_id TEXT NOT NULL, " +
            "field TEXT NOT NULL, value TEXT NOT NULL, " +
            "updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, " +
            "PRIMARY KEY (scope, scope_id, field));" +
            "CREATE TABLE IF NOT EXISTS sabalang_history (" +
            "id INTEGER PRIMARY KEY AUTOINCREMENT, " +
            "name TEXT NOT NULL, guild_id TEXT NOT NULL, " +
            "member_id TEXT NOT NULL, data TEXT NOT NULL, " +
            "created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);" +
            "CREATE TABLE IF NOT EXISTS sabalang_reminders (" +
            "id INTEGER PRIMARY KEY AUTOINCREMENT, " +
            "name TEXT NOT NULL, due_at TEXT NOT NULL, " +
            "guild_id TEXT NOT NULL DEFAULT '', " +
            "channel_id TEXT NOT NULL DEFAULT '', " +
            "member_id TEXT NOT NULL DEFAULT '', " +
            "guild_name TEXT NOT NULL DEFAULT '', " +
            "channel_name TEXT NOT NULL DEFAULT '', " +
            "member_name TEXT NOT NULL DEFAULT '', " +
            "payload TEXT NOT NULL DEFAULT '{}', " +
            "status TEXT NOT NULL DEFAULT 'pending', " +
            "created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);" +
            "CREATE TABLE IF NOT EXISTS sabalang_shared_schema (" +
            "scope TEXT NOT NULL, field TEXT NOT NULL, " +
            "type_name TEXT NOT NULL DEFAULT '', " +
            "default_value TEXT NOT NULL DEFAULT 'null', " +
            "PRIMARY KEY (scope, field));" +
            "CREATE INDEX IF NOT EXISTS sabalang_history_lookup " +
            "ON sabalang_history (name, guild_id, member_id, id);" +
            "CREATE INDEX IF NOT EXISTS sabalang_reminders_due " +
            "ON sabalang_reminders (status, due_at);");
        return db;
    }

    private static void Exec(Db db, string sql)
    {
        IntPtr errmsg;
        int rc = sqlite3_exec(db.Handle, Utf8(sql), IntPtr.Zero,
            IntPtr.Zero, out errmsg);
        if (rc != 0)
        {
            string message = Marshal.PtrToStringUTF8(
                sqlite3_errmsg(db.Handle)) ?? "";
            throw new SabaException(
                "SQLite storeの操作に失敗しました" +
                (message.Length > 0 ? ": " + message : "") + "。");
        }
    }

    private static List<string?[]> Query(Db db, string sql,
        params string[] parameters)
    {
        IntPtr stmt;
        int rc = sqlite3_prepare_v2(db.Handle, Utf8(sql), -1,
            out stmt, IntPtr.Zero);
        if (rc != 0)
        {
            throw new SabaException(
                "SQLite storeの読み取りに失敗しました。");
        }
        try
        {
            for (int i = 0; i < parameters.Length; i++)
            {
                byte[] bytes = Encoding.UTF8.GetBytes(
                    parameters[i]);
                sqlite3_bind_text(stmt, i + 1, bytes, bytes.Length,
                    new IntPtr(-1));
            }
            List<string?[]> rows = new List<string?[]>();
            while (true)
            {
                rc = sqlite3_step(stmt);
                if (rc == 101)
                {
                    break;
                }
                if (rc != 100)
                {
                    throw new SabaException(
                        "SQLite storeの読み取りに失敗しました。");
                }
                List<string?> row = new List<string?>();
                for (int i = 0; i < 8; i++)
                {
                    IntPtr text = sqlite3_column_text(stmt, i);
                    if (text == IntPtr.Zero)
                    {
                        if (i == 0)
                        {
                            row.Add(null);
                            continue;
                        }
                        break;
                    }
                    row.Add(Marshal.PtrToStringUTF8(text));
                }
                rows.Add(row.ToArray());
            }
            return rows;
        }
        finally
        {
            sqlite3_finalize(stmt);
        }
    }

    private static void Run(Db db, string sql,
        params string[] parameters)
    {
        Query(db, sql, parameters);
    }

    private static Value ParseJson(string text)
    {
        try
        {
            using JsonDocument document = JsonDocument.Parse(text);
            return Util.FromJson(document.RootElement);
        }
        catch (JsonException)
        {
            throw new SabaException(Vm.StoreReadError());
        }
    }

    private static string ToJsonText(Value value)
    {
        JsonNode? node = Util.ToJson(value);
        return node == null
            ? "null"
            : node.ToJsonString(Vm.JsonOptions());
    }

    private static void SetPermissions(string path)
    {
        if (OperatingSystem.IsWindows())
        {
            return;
        }
        foreach (string candidate in new string[]
            { path, path + "-wal", path + "-shm" })
        {
            try
            {
                if (File.Exists(candidate))
                {
                    File.SetUnixFileMode(candidate,
                        UnixFileMode.UserRead |
                        UnixFileMode.UserWrite);
                }
            }
            catch (Exception ex) when (
                ex is IOException ||
                ex is UnauthorizedAccessException)
            {
                // 💡 権限設定の失敗で保存自体は止めない
            }
        }
    }

    public static Value Load(Vm vm, string path, bool shared)
    {
        Value data = Value.NewRecord();
        using Db db = Open(path);
        foreach (Value store in Util.ArrField(vm.Ir, "stores"))
        {
            string scope = Util.StrField(store, "scope");
            foreach (Value field in Util.ArrField(store, "fields"))
            {
                if (Util.BoolField(field, "shared") != shared)
                {
                    continue;
                }
                string fieldName = Util.StrField(field, "name");
                List<string?[]> rows = Query(db,
                    "SELECT scope_id, value FROM sabalang_store " +
                    "WHERE scope = ? AND field = ?",
                    scope, fieldName);
                foreach (string?[] row in rows)
                {
                    string scopeId = row[0] ?? "";
                    string key = scope == "global"
                        ? "global"
                        : scope + ":" + scopeId;
                    Value? bucket = data.Get(key);
                    if (bucket == null)
                    {
                        bucket = Value.NewRecord();
                        data.Set(key, bucket);
                    }
                    bucket.Set(fieldName,
                        ParseJson(row[1] ?? "null"));
                }
            }
        }
        if (shared)
        {
            List<string?[]> rows = Query(db,
                "SELECT scope_id, value FROM sabalang_store " +
                "WHERE scope = 'env_override' AND field = 'state'");
            Value bucket = Value.NewRecord();
            foreach (string?[] row in rows)
            {
                bucket.Set(row[0] ?? "",
                    ParseJson(row[1] ?? "null"));
            }
            data.Set("__env_override__", bucket);
        }
        Value histories = Value.NewRecord();
        foreach (Value history in Util.ArrField(vm.Ir,
            "histories"))
        {
            if (Util.BoolField(history, "shared") != shared)
            {
                continue;
            }
            string name = Util.StrField(history, "name");
            List<string?[]> rows = Query(db,
                "SELECT member_id, data FROM sabalang_history " +
                "WHERE name = ? ORDER BY id", name);
            Value entries = Value.NewList();
            foreach (string?[] row in rows)
            {
                Value entry = Value.NewRecord();
                entry.Set("member_id",
                    Value.FromText(row[0] ?? ""));
                entry.Set("record", ParseJson(row[1] ?? "null"));
                entries.Items.Add(entry);
            }
            histories.Set(name, entries);
        }
        data.Set("__histories__", histories);
        SetPermissions(path);
        return data;
    }

    public static void Save(Vm vm, string path, Value data,
        bool shared)
    {
        using Db db = Open(path);
        for (int attempt = 0; ; attempt++)
        {
            try
            {
                Exec(db, "BEGIN IMMEDIATE;");
                break;
            }
            catch (SabaException) when (attempt < 12)
            {
                Thread.Sleep(50 * (attempt + 1));
            }
        }
        try
        {
            if (shared)
            {
                RegisterSharedSchema(vm, db);
            }
            foreach (Value store in Util.ArrField(vm.Ir, "stores"))
            {
                string scope = Util.StrField(store, "scope");
                foreach (Value field in
                    Util.ArrField(store, "fields"))
                {
                    if (Util.BoolField(field, "shared") != shared)
                    {
                        continue;
                    }
                    string fieldName = Util.StrField(field, "name");
                    foreach (KeyValuePair<string, Value> bucketField
                        in data.Fields)
                    {
                        string key = bucketField.Key;
                        string scopeId;
                        if (scope == "global")
                        {
                            if (key != "global")
                            {
                                continue;
                            }
                            scopeId = "global";
                        }
                        else if (key.StartsWith(scope + ":",
                                StringComparison.Ordinal))
                        {
                            scopeId = key.Substring(
                                scope.Length + 1);
                        }
                        else
                        {
                            continue;
                        }
                        if (bucketField.Value.Kind !=
                            ValueKind.Record)
                        {
                            continue;
                        }
                        Value? value =
                            bucketField.Value.Get(fieldName);
                        if (value == null)
                        {
                            continue;
                        }
                        Run(db,
                            "INSERT INTO sabalang_store " +
                            "(scope, scope_id, field, value, " +
                            "updated_at) VALUES (?, ?, ?, ?, " +
                            "CURRENT_TIMESTAMP) " +
                            "ON CONFLICT(scope, scope_id, field) " +
                            "DO UPDATE SET value = excluded.value, " +
                            "updated_at = CURRENT_TIMESTAMP",
                            scope, scopeId, fieldName,
                            ToJsonText(value));
                    }
                }
            }
            if (shared)
            {
                Value? bucket = data.Get("__env_override__");
                if (bucket != null &&
                    bucket.Kind == ValueKind.Record)
                {
                    foreach (KeyValuePair<string, Value> field in
                        bucket.Fields)
                    {
                        Run(db,
                            "INSERT INTO sabalang_store " +
                            "(scope, scope_id, field, value, " +
                            "updated_at) VALUES ('env_override', " +
                            "?, 'state', ?, CURRENT_TIMESTAMP) " +
                            "ON CONFLICT(scope, scope_id, field) " +
                            "DO UPDATE SET value = excluded.value, " +
                            "updated_at = CURRENT_TIMESTAMP",
                            field.Key, ToJsonText(field.Value));
                    }
                }
            }
            SaveHistories(vm, db, data, shared);
            Exec(db, "COMMIT;");
        }
        catch
        {
            try
            {
                Exec(db, "ROLLBACK;");
            }
            catch (SabaException)
            {
                // 💡 ロールバック失敗は元のエラーを優先する
            }
            throw;
        }
        SetPermissions(path);
    }

    private static void RegisterSharedSchema(Vm vm, Db db)
    {
        List<Value> declarations = new List<Value>();
        foreach (Value store in Util.ArrField(vm.Ir, "stores"))
        {
            string scope = Util.StrField(store, "scope");
            foreach (Value field in Util.ArrField(store, "fields"))
            {
                if (!Util.BoolField(field, "shared"))
                {
                    continue;
                }
                Value decl = Value.NewRecord();
                decl.Set("scope", Value.FromText(scope));
                decl.Set("field", Value.FromText(
                    Util.StrField(field, "name")));
                decl.Set("type_name", Value.FromText(
                    Util.StrField(field, "type")));
                Value? fallback = Util.BoolField(field,
                        "has_default")
                    ? Util.Field(field, "default")
                    : null;
                decl.Set("default_value", Value.FromText(
                    ToJsonText(fallback ?? Value.Null)));
                declarations.Add(decl);
            }
        }
        foreach (Value history in Util.ArrField(vm.Ir,
            "histories"))
        {
            if (!Util.BoolField(history, "shared"))
            {
                continue;
            }
            Value decl = Value.NewRecord();
            decl.Set("scope", Value.FromText("history"));
            decl.Set("field", Value.FromText(
                Util.StrField(history, "name")));
            decl.Set("type_name", Value.FromText("history"));
            decl.Set("default_value", Value.FromText("[]"));
            declarations.Add(decl);
        }
        foreach (Value decl in declarations)
        {
            string scope = Util.StrField(decl, "scope");
            string fieldName = Util.StrField(decl, "field");
            string typeName = Util.StrField(decl, "type_name");
            string defaultValue =
                Util.StrField(decl, "default_value");
            List<string?[]> rows = Query(db,
                "SELECT type_name, default_value FROM " +
                "sabalang_shared_schema WHERE scope = ? " +
                "AND field = ?", scope, fieldName);
            if (rows.Count > 0)
            {
                if ((rows[0][0] ?? "") != typeName ||
                    (rows[0][1] ?? "") != defaultValue)
                {
                    throw new SabaException(
                        "shared項目の定義が共有storeと" +
                        "食い違っています: " + scope + "." +
                        fieldName + "。定義をそろえてください。");
                }
                continue;
            }
            Run(db,
                "INSERT INTO sabalang_shared_schema " +
                "(scope, field, type_name, default_value) " +
                "VALUES (?, ?, ?, ?)",
                scope, fieldName, typeName, defaultValue);
        }
    }

    private static void SaveHistories(Vm vm, Db db, Value data,
        bool shared)
    {
        Value? histories = data.Get("__histories__");
        foreach (Value history in Util.ArrField(vm.Ir,
            "histories"))
        {
            if (Util.BoolField(history, "shared") != shared)
            {
                continue;
            }
            string name = Util.StrField(history, "name");
            Run(db, "DELETE FROM sabalang_history WHERE name = ?",
                name);
            Value? entries = histories == null
                ? null
                : histories.Get(name);
            if (entries == null ||
                entries.Kind != ValueKind.List)
            {
                continue;
            }
            foreach (Value entry in entries.Items)
            {
                string memberId = Util.ToText(
                    Util.Field(entry, "member_id"));
                Value? record = Util.Field(entry, "record");
                Run(db,
                    "INSERT INTO sabalang_history " +
                    "(name, guild_id, member_id, data) " +
                    "VALUES (?, '', ?, ?)",
                    name, memberId,
                    ToJsonText(record ?? Value.Null));
            }
        }
    }
}
