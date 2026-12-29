// 📌 コマンド実行制限（安全機構）
// 🔐 Python版commands.py / env_config.pyと同じ意味論で、
// 🔐 制限がある場合だけ判定する。制限なしコマンドは
// 🔐 事前計算したフラグ1回で高速経路を通す
using System;
using System.Collections.Generic;

namespace SabaLang.CSharpRuntime;

// 📌 実行者と文脈（制限判定の入力）
internal sealed class ActorContext
{
    public string UserId { get; set; } = "";
    public string GuildId { get; set; } = "";
    public string ChannelId { get; set; } = "";
    // 💡 "guild" / "bot_dm" / "private_channel"
    public string Context { get; set; } = "bot_dm";
    public bool InstallUser { get; set; }
    // 💡 interactionのmember.permissions（不明はnull）
    public ulong? MemberPermissions { get; set; }
    // 💡 prefix用: メッセージのmember.roles
    public List<string> MemberRoleIds { get; set; } =
        new List<string>();
    // 💡 Bot側の実効権限（app_permissions等、不明はnull）
    public ulong? BotPermissions { get; set; }
}

// 📌 クールダウン記録（Python版CooldownTrackerと同じ意味論）
internal sealed class CooldownTracker
{
    private readonly object _lock = new object();
    private readonly Dictionary<string, List<DateTimeOffset>>
        _uses = new Dictionary<string, List<DateTimeOffset>>();

    // 💡 使える場合は記録して0、待つ場合は残り秒数を返す
    public double Check(Value command, ActorContext actor,
        DateTimeOffset now, bool consume = true)
    {
        Value? secondsValue = Util.Field(command,
            "cooldown_seconds");
        double seconds = secondsValue != null &&
            secondsValue.Kind == ValueKind.Number
            ? secondsValue.Number
            : 0;
        if (seconds <= 0)
        {
            return 0;
        }
        string scope = Util.StrField(command, "cooldown_scope",
            "user");
        string scopeId;
        if (scope == "guild")
        {
            scopeId = actor.GuildId.Length > 0
                ? actor.GuildId
                : "dm:" + actor.UserId;
        }
        else if (scope == "channel")
        {
            scopeId = actor.ChannelId.Length > 0
                ? actor.ChannelId
                : "dm:" + actor.UserId;
        }
        else if (scope == "global")
        {
            scopeId = "global";
        }
        else
        {
            scope = "user";
            scopeId = actor.UserId;
        }
        List<string> path = new List<string>();
        foreach (Value part in Util.ArrField(command, "path"))
        {
            path.Add(Util.ToText(part));
        }
        string qualified = path.Count > 0
            ? string.Join(" ", path)
            : Util.StrField(command, "name");
        string kind = Util.StrField(command, "kind", "slash");
        string key = kind + ":" + qualified + ":" + scope +
            ":" + scopeId;
        Value? rateValue = Util.Field(command, "cooldown_rate");
        int rate = rateValue != null &&
            rateValue.Kind == ValueKind.Number
            ? Math.Max(1, (int)rateValue.Number)
            : 1;
        lock (_lock)
        {
            List<DateTimeOffset> uses;
            if (!_uses.TryGetValue(key, out uses!))
            {
                uses = new List<DateTimeOffset>();
                _uses[key] = uses;
            }
            int drop = 0;
            while (drop < uses.Count &&
                (now - uses[drop]).TotalSeconds >= seconds)
            {
                drop++;
            }
            if (drop > 0)
            {
                uses.RemoveRange(0, drop);
            }
            if (uses.Count >= rate)
            {
                double remaining = seconds -
                    (now - uses[0]).TotalSeconds;
                return Math.Max(remaining, 0);
            }
            if (consume)
            {
                uses.Add(now);
            }
            return 0;
        }
    }
}

// 📌 制限判定の本体
internal static class CommandRestrictions
{
    // 💡 Discord権限名からビット位置への変換（公式の並び）
    internal static readonly Dictionary<string, ulong>
        PermissionBits = new Dictionary<string, ulong>
        {
            { "create_instant_invite", 1UL << 0 },
            { "kick_members", 1UL << 1 },
            { "ban_members", 1UL << 2 },
            { "administrator", 1UL << 3 },
            { "manage_channels", 1UL << 4 },
            { "manage_guild", 1UL << 5 },
            { "add_reactions", 1UL << 6 },
            { "view_audit_log", 1UL << 7 },
            { "priority_speaker", 1UL << 8 },
            { "stream", 1UL << 9 },
            { "view_channel", 1UL << 10 },
            { "send_messages", 1UL << 11 },
            { "send_tts_messages", 1UL << 12 },
            { "manage_messages", 1UL << 13 },
            { "embed_links", 1UL << 14 },
            { "attach_files", 1UL << 15 },
            { "read_message_history", 1UL << 16 },
            { "mention_everyone", 1UL << 17 },
            { "use_external_emojis", 1UL << 18 },
            { "view_guild_insights", 1UL << 19 },
            { "connect", 1UL << 20 },
            { "speak", 1UL << 21 },
            { "mute_members", 1UL << 22 },
            { "deafen_members", 1UL << 23 },
            { "move_members", 1UL << 24 },
            { "use_voice_activation", 1UL << 25 },
            { "change_nickname", 1UL << 26 },
            { "manage_nicknames", 1UL << 27 },
            { "manage_roles", 1UL << 28 },
            { "manage_permissions", 1UL << 28 },
            { "manage_webhooks", 1UL << 29 },
            { "manage_emojis_and_stickers", 1UL << 30 },
            { "manage_expressions", 1UL << 30 },
            { "use_application_commands", 1UL << 31 },
            { "request_to_speak", 1UL << 32 },
            { "manage_events", 1UL << 33 },
            { "manage_threads", 1UL << 34 },
            { "create_public_threads", 1UL << 35 },
            { "create_private_threads", 1UL << 36 },
            { "use_external_stickers", 1UL << 37 },
            { "send_messages_in_threads", 1UL << 38 },
            { "use_embedded_activities", 1UL << 39 },
            { "moderate_members", 1UL << 40 },
            { "use_soundboard", 1UL << 42 },
            { "create_expressions", 1UL << 43 },
            { "create_events", 1UL << 44 },
            { "use_external_sounds", 1UL << 45 },
            { "send_voice_messages", 1UL << 46 },
            { "set_voice_channel_status", 1UL << 48 },
            { "send_polls", 1UL << 49 },
            { "create_polls", 1UL << 49 },
            { "use_external_apps", 1UL << 50 },
            { "pin_messages", 1UL << 51 },
            { "bypass_slowmode", 1UL << 52 },
        };

    // 💡 制限判定が要るコマンドか（起動時に事前計算する）
    internal static bool IsRestricted(Value command)
    {
        Value? contexts = Util.Field(command, "contexts");
        Value? installs = Util.Field(command, "installs");
        Value? cooldown = Util.Field(command,
            "cooldown_seconds");
        return Util.ArrField(command, "guild_ids").Count > 0 ||
            Util.ArrField(command, "channel_ids").Count > 0 ||
            Util.StrField(command, "channel_env").Length > 0 ||
            Util.ArrField(command, "permissions").Count > 0 ||
            Util.ArrField(command, "bot_permissions").Count > 0 ||
            Util.BoolField(command, "bot_owner_only") ||
            Util.BoolField(command, "guild_only") ||
            (contexts != null &&
                contexts.Kind == ValueKind.List) ||
            (installs != null &&
                installs.Kind == ValueKind.List) ||
            (cooldown != null &&
                cooldown.Kind == ValueKind.Number &&
                cooldown.Number > 0);
    }

    // 💡 環境変数のカンマ・空白区切りリスト（値は表示しない）
    internal static List<string> EnvList(string name)
    {
        List<string> result = new List<string>();
        string? raw = Environment.GetEnvironmentVariable(name);
        if (raw == null)
        {
            return result;
        }
        foreach (string part in raw.Split(
            new char[] { ',', ' ', '\t', '\n', '\r' },
            StringSplitOptions.RemoveEmptyEntries))
        {
            result.Add(part.Trim());
        }
        return result;
    }

    // 🔐 秘密らしい環境変数名は所有者指定に使わない
    internal static bool IsSecretEnvName(string name)
    {
        return Vm.IsSecretEnvName(name);
    }

    // 🔐 ハンドラ・schedule・reminderの制限判定
    internal static string? HandlerNotice(Value ir, Value decl,
        string? guildId, string? userId, ulong? botPermissions)
    {
        if (Util.BoolField(decl, "guild_only") &&
            string.IsNullOrEmpty(guildId))
        {
            return "この操作はサーバー内だけで使えます。";
        }
        if (Util.BoolField(decl, "bot_owner_only") &&
            !IsBotOwner(ir, userId ?? ""))
        {
            return "この操作はBotのオーナーだけが使えます。";
        }
        List<Value> required =
            new List<Value>(Util.ArrField(decl, "permissions"));
        required.AddRange(Util.ArrField(decl, "bot_permissions"));
        if (!string.IsNullOrEmpty(guildId) &&
            required.Count > 0 && botPermissions != null &&
            !HasAll(botPermissions.Value, required))
        {
            return "Botに必要な権限がありません。" +
                "Botの権限とロール順位を確認してください。";
        }
        return null;
    }

    // 🔐 Botオーナーかどうか（未設定時は常にfalse、安全側）
    internal static bool IsBotOwner(Value ir, string userId)
    {
        // 💡 ユーザーIDらしい形だけ受ける（Python版と同じ）
        if (userId.Length < 17 || userId.Length > 20)
        {
            return false;
        }
        foreach (char c in userId)
        {
            if (c < '0' || c > '9')
            {
                return false;
            }
        }
        Value? bot = Util.Field(ir, "bot");
        foreach (Value owner in Util.ArrField(bot, "owner_ids"))
        {
            if (Util.ToText(owner) == userId)
            {
                return true;
            }
        }
        string envName = Util.StrField(bot, "owner_env");
        if (envName.Length == 0 || IsSecretEnvName(envName))
        {
            return false;
        }
        return EnvList(envName).Contains(userId);
    }

    // 💡 クールダウン案内文（Python版と同じ文面）
    internal static string CooldownNotice(double remaining)
    {
        int wait = Math.Max(1, (int)Math.Ceiling(remaining));
        string text;
        if (wait >= 3600)
        {
            text = "約" + (int)Math.Ceiling(wait / 3600.0) +
                "時間";
        }
        else if (wait >= 60)
        {
            text = "約" + (int)Math.Ceiling(wait / 60.0) + "分";
        }
        else
        {
            text = "あと" + wait + "秒";
        }
        return "クールダウン中です。" + text +
            "待ってからもう一度試してください。";
    }

    // 💡 権限リストをビット列が満たすか（administratorは全許可）
    private static bool HasAll(ulong bits, List<Value> required)
    {
        if ((bits & (1UL << 3)) != 0)
        {
            return true;
        }
        foreach (Value item in required)
        {
            ulong bit;
            if (!PermissionBits.TryGetValue(Util.ToText(item),
                    out bit) || (bits & bit) == 0)
            {
                return false;
            }
        }
        return true;
    }

    // 📌 実行制限の判定（実行できる場合はnull）
    // 🔐 判定順はPython版と同じ: 文脈→チャンネル→権限→
    // 🔐 所有者→Bot側権限→クールダウン
    internal static string? Notice(
        Value ir, Value command, ActorContext actor,
        CooldownTracker cooldowns,
        Dictionary<string, Dictionary<string, ulong>>?
            guildRoles, bool consumeCooldown = true)
    {
        // 💡 文脈・インストール・サーバー指定
        Value? installs = Util.Field(command, "installs");
        List<string> installNames = new List<string>();
        if (installs != null &&
            installs.Kind == ValueKind.List)
        {
            foreach (Value item in installs.Items)
            {
                installNames.Add(Util.ToText(item));
            }
        }
        else
        {
            installNames.Add("guild");
        }
        string install = actor.InstallUser ? "user" : "guild";
        if (!installNames.Contains(install))
        {
            return actor.InstallUser
                ? "このコマンドはユーザーインストールでは" +
                    "使えません。"
                : "このコマンドはサーバーへのインストールでは" +
                    "使えません。";
        }
        List<Value> guildIds = Util.ArrField(command,
            "guild_ids");
        if (guildIds.Count > 0)
        {
            bool allowed = actor.Context == "guild";
            bool found = false;
            foreach (Value guildId in guildIds)
            {
                if (Util.ToText(guildId) == actor.GuildId)
                {
                    found = true;
                }
            }
            if (!allowed || !found)
            {
                return "このコマンドはこのサーバーでは" +
                    "使えません。";
            }
        }
        else
        {
            Value? contexts = Util.Field(command, "contexts");
            if (contexts != null &&
                contexts.Kind == ValueKind.List)
            {
                bool found = false;
                foreach (Value context in contexts.Items)
                {
                    if (Util.ToText(context) == actor.Context)
                    {
                        found = true;
                    }
                }
                if (!found)
                {
                    return actor.Context == "guild"
                        ? "このコマンドはサーバー内では" +
                            "使えません。"
                        : "このコマンドはサーバー内だけで" +
                            "使えます。";
                }
            }
            else if (Util.BoolField(command, "guild_only") &&
                actor.Context != "guild")
            {
                return "このコマンドはサーバー内だけで使えます。";
            }
        }
        // 💡 チャンネル制限（env設定時は上書き、未設定で
        // 💡 宣言側IDがあればそちら、無ければ空＝どこでも不可）
        List<Value> channelIds = Util.ArrField(command,
            "channel_ids");
        string channelEnv = Util.StrField(command,
            "channel_env");
        if (channelIds.Count > 0 || channelEnv.Length > 0)
        {
            List<string> allowed = new List<string>();
            foreach (Value channelId in channelIds)
            {
                allowed.Add(Util.ToText(channelId));
            }
            if (channelEnv.Length > 0 &&
                !IsSecretEnvName(channelEnv))
            {
                List<string> envIds = new List<string>();
                foreach (string id in EnvList(channelEnv))
                {
                    bool digits = id.Length > 0;
                    foreach (char c in id)
                    {
                        if (c < '0' || c > '9')
                        {
                            digits = false;
                        }
                    }
                    if (digits)
                    {
                        envIds.Add(id);
                    }
                }
                string? raw = Environment.GetEnvironmentVariable(
                    channelEnv);
                if (envIds.Count > 0)
                {
                    allowed = envIds;
                }
                else if (raw != null && raw.Trim().Length > 0)
                {
                    allowed = new List<string>();
                }
            }
            if (!allowed.Contains(actor.ChannelId))
            {
                return "このコマンドは決められたチャンネルで" +
                    "だけ使えます。";
            }
        }
        // 🔐 実行者の権限（判定材料が無ければ拒否）
        List<Value> permissions = Util.ArrField(command,
            "permissions");
        if (permissions.Count > 0)
        {
            if (actor.Context != "guild")
            {
                return "このコマンドを使う権限がありません。";
            }
            ulong? bits = actor.MemberPermissions;
            if (bits == null && guildRoles != null)
            {
                Dictionary<string, ulong>? roles;
                if (guildRoles.TryGetValue(actor.GuildId,
                        out roles) && roles != null)
                {
                    ulong resolved;
                    bits = roles.TryGetValue(actor.GuildId,
                        out resolved) ? resolved : 0UL;
                    foreach (string roleId in
                        actor.MemberRoleIds)
                    {
                        ulong roleBits;
                        if (roles.TryGetValue(roleId,
                                out roleBits))
                        {
                            bits |= roleBits;
                        }
                    }
                }
            }
            if (bits == null || !HasAll(bits.Value, permissions))
            {
                return "このコマンドを使う権限がありません。";
            }
        }
        // 🔐 Botオーナー限定
        if (Util.BoolField(command, "bot_owner_only") &&
            !IsBotOwner(ir, actor.UserId))
        {
            return "この操作はBotのオーナーだけが使えます。";
        }
        // 🔐 Bot側権限（permissionsとbot_permissionsの両方を
        // 🔐 Botが持つこと。DM・判定材料なしは通す）
        List<Value> botRequired = new List<Value>(permissions);
        botRequired.AddRange(Util.ArrField(command,
            "bot_permissions"));
        if (actor.GuildId.Length > 0 && botRequired.Count > 0 &&
            actor.BotPermissions != null &&
            !HasAll(actor.BotPermissions.Value, botRequired))
        {
            return "Botに必要な権限がありません。" +
                "Botの権限とロール順位を確認してください。";
        }
        // 💡 クールダウン（最後に数える）
        double remaining = cooldowns.Check(command, actor,
            DateTimeOffset.UtcNow, consumeCooldown);
        if (remaining > 0)
        {
            return CooldownNotice(remaining);
        }
        return null;
    }
}
