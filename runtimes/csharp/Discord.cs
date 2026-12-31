// 📌 Discord実接続（Gateway＋REST API）
// 💡 外部依存を増やさず、.NET標準ライブラリ
// 💡 （ClientWebSocket＋HttpClient＋System.Text.Json）だけで
// 💡 接続する。Discord.Netは使わない（依存の固定・監査の
// 💡 負担を避け、標準ライブラリで安全に配布する判断）。
// 💡 安全機構: 接続先はdiscord.com系に固定し、IRからは
// 💡 任意のURL・ファイル・プロセスへ触れない。トークンは
// 💡 ランタイムだけが環境変数から読み、ログへ出さない。
// 💡 メンションは許可宣言がない限りallowed_mentionsの
// 💡 parse=[]で無効化する。命令数上限はイベントごとに効く。
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Net.WebSockets;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading;
using System.Threading.Tasks;

namespace SabaLang.CSharpRuntime;

// 📌 実接続の入口
internal static class DiscordRuntime
{
    // 💡 トークンを受け取ってBotを起動する
    public static async Task RunAsync(Vm vm, string token)
    {
        await new DiscordBot(vm, token).RunAsync();
    }
}

// 📌 再接続しても直らない致命的な接続エラー
internal sealed class FatalDiscordException : Exception
{
    public FatalDiscordException(string message) : base(message)
    {
    }
}

// 📌 interactionの応答状態
internal sealed class InteractionInfo
{
    public string Id { get; set; } = "";
    public string Token { get; set; } = "";
    public bool Replied { get; set; }
    public bool Deferred { get; set; }
    public string? ChannelId { get; set; }
    public string? GuildId { get; set; }
    public string? UserId { get; set; }
    public string? MessageId { get; set; }
    public bool Component { get; set; }
    public bool DeferredUpdate { get; set; }
    public bool OriginalEdited { get; set; }
}

// 📌 1イベント分の文脈（変数と送信先）
internal sealed class EventContext
{
    public Dictionary<string, Value> Vars { get; set; } =
        new Dictionary<string, Value>();
    public string? ChannelId { get; set; }
    public string? GuildId { get; set; }
    public string? MessageId { get; set; }
    public string? UserId { get; set; }
    public ActorContext? Actor { get; set; }
    public InteractionInfo? Interaction { get; set; }
}

// 📌 Discord Bot本体（Gateway受信とREST送信）
internal sealed partial class DiscordBot : IHost
{
    // 💡 REST接続先はdiscord.comに固定する
    private const string ApiBase = "https://discord.com/api/v10";

    private readonly Vm _vm;
    private readonly string _token;
    private readonly HttpClient _http;
    private readonly SemaphoreSlim _gate = new SemaphoreSlim(1, 1);
    private readonly SemaphoreSlim _sendLock =
        new SemaphoreSlim(1, 1);
    private readonly CancellationTokenSource _shutdown =
        new CancellationTokenSource();
    private readonly HashSet<Value> _scheduledReminders =
        new HashSet<Value>();
    private readonly List<Timer> _timers = new List<Timer>();
    private readonly HashSet<string> _guildIds =
        new HashSet<string>();
    // 💡 制限判定の索引と記録（起動時に事前計算する）
    private readonly Dictionary<string, Value> _slashCommands =
        new Dictionary<string, Value>();
    private readonly Dictionary<string, Value> _contextMenus =
        new Dictionary<string, Value>();
    private readonly HashSet<Value> _restrictedCommands =
        new HashSet<Value>();
    private readonly CooldownTracker _cooldowns =
        new CooldownTracker();
    // 💡 prefix判定用: サーバー→ロールID→権限とBotのロール
    private readonly Dictionary<string,
        Dictionary<string, ulong>> _guildRoles =
        new Dictionary<string, Dictionary<string, ulong>>();
    private readonly Dictionary<string, List<string>> _botRoles =
        new Dictionary<string, List<string>>();
    private readonly DateTimeOffset _startedAt =
        DateTimeOffset.UtcNow;
    private string? _applicationId;
    private string? _botUserId;
    private string? _sessionId;
    private string? _resumeUrl;
    private long? _sequence;
    private int _pingMs;
    private bool _schedulesStarted;
    private bool _firstReadyDone;
    // 💡 IR v5: 文脈拡充とGatewayイベント用のキャッシュ
    private readonly Dictionary<string, JsonElement> _guildCache =
        new Dictionary<string, JsonElement>();
    private readonly Dictionary<string, JsonElement>
        _channelCache = new Dictionary<string, JsonElement>();
    private readonly Dictionary<string, JsonElement>
        _memberCache = new Dictionary<string, JsonElement>();
    private readonly Dictionary<string, JsonElement>
        _messageCache = new Dictionary<string, JsonElement>();
    private readonly HashSet<string> _readyGuildIds =
        new HashSet<string>();
    private bool _readyReceived;
    // 💡 音声参加状態（guild:user→直近のVOICE_STATE_UPDATE）
    private readonly Dictionary<string, JsonElement>
        _voiceStates = new Dictionary<string, JsonElement>();
    private bool? _voiceUsed;
    private bool _voicePolling;
    private EventContext? _currentContext;
    private ActorContext? _currentActor;
    private Connection? _currentConnection;

    public DiscordBot(Vm vm, string token)
    {
        _vm = vm;
        _token = token;
        _http = new HttpClient();
        _http.Timeout = TimeSpan.FromSeconds(30);
        _http.DefaultRequestHeaders.Authorization =
            new AuthenticationHeaderValue("Bot", token);
        _http.DefaultRequestHeaders.UserAgent.ParseAdd(
            "DiscordBot (SabaLang-CSharpRuntime, 1.0)");
        foreach (Value command in Util.ArrField(vm.Ir,
            "commands"))
        {
            List<string> path = new List<string>();
            foreach (Value part in Util.ArrField(command,
                "path"))
            {
                path.Add(Util.ToText(part));
            }
            string qualified = path.Count > 0
                ? string.Join(" ", path)
                : Util.StrField(command, "name");
            _slashCommands[qualified] = command;
            if (CommandRestrictions.IsRestricted(command))
            {
                _restrictedCommands.Add(command);
            }
        }
        foreach (Value command in Util.ArrField(vm.Ir,
            "context_menus"))
        {
            string key = Util.StrField(command, "kind") + ":" +
                Util.StrField(command, "name");
            _contextMenus[key] = command;
            if (CommandRestrictions.IsRestricted(command))
            {
                _restrictedCommands.Add(command);
            }
        }
        foreach (Value command in Util.ArrField(vm.Ir,
            "prefix_commands"))
        {
            if (CommandRestrictions.IsRestricted(command))
            {
                _restrictedCommands.Add(command);
            }
        }
        foreach (string key in new string[]
            { "handlers", "schedules", "reminders" })
        {
            foreach (Value decl in Util.ArrField(vm.Ir, key))
            {
                if (CommandRestrictions.IsRestricted(decl))
                {
                    _restrictedCommands.Add(decl);
                }
            }
        }
        // 💡 実接続ではホスト境界と実環境をVMへ渡す
        vm.Host = this;
        Dictionary<string, string> environ =
            new Dictionary<string, string>();
        foreach (System.Collections.DictionaryEntry entry in
            Environment.GetEnvironmentVariables())
        {
            environ[(string)entry.Key] =
                entry.Value?.ToString() ?? "";
        }
        vm.Environ = environ;
        vm.ValidateSharedStore();
    }

    // 🔐 制限判定。拒否なら案内文、実行できる場合はnull。
    // 🔐 制限なしは事前計算フラグで判定を省略する
    private string? CommandNotice(Value? command,
        ActorContext actor, bool consumeCooldown = true)
    {
        if (command == null)
        {
            return null;
        }
        if (!_restrictedCommands.Contains(command) &&
            !actor.InstallUser)
        {
            return null;
        }
        return CommandRestrictions.Notice(_vm.Ir, command,
            actor, _cooldowns, _guildRoles, consumeCooldown);
    }

    // 💡 案内文のreplyアクション（メンション抑制は送信側で付く）
    private static Value NoticeAction(string text)
    {
        Value action = Value.NewRecord();
        action.Set("kind", Value.FromText("reply"));
        action.Set("text", Value.FromText(text));
        action.Set("ephemeral", Value.FromBool(true));
        return action;
    }

    // 💡 interactionから実行者を取り出す（制限判定用）
    private ActorContext ActorFromInteraction(JsonElement data)
    {
        ActorContext actor = new ActorContext
        {
            GuildId = GetText(data, "guild_id"),
            ChannelId = GetText(data, "channel_id"),
        };
        int? contextValue = GetInt(data, "context");
        actor.Context = contextValue == 0
            ? "guild"
            : contextValue == 2
                ? "private_channel"
                : contextValue == 1
                    ? "bot_dm"
                    : actor.GuildId.Length > 0
                        ? "guild"
                        : "bot_dm";
        JsonElement owners;
        if (data.TryGetProperty(
                "authorizing_integration_owners", out owners))
        {
            JsonElement ignored;
            actor.InstallUser =
                owners.TryGetProperty("1", out ignored) &&
                !owners.TryGetProperty("0", out ignored);
        }
        JsonElement member;
        if (data.TryGetProperty("member", out member))
        {
            ulong bits;
            if (ulong.TryParse(GetText(member, "permissions"),
                    out bits))
            {
                actor.MemberPermissions = bits;
            }
            JsonElement user;
            if (member.TryGetProperty("user", out user))
            {
                actor.UserId = GetText(user, "id");
            }
            actor.MemberRoleIds = RoleIdsOf(member);
        }
        if (actor.UserId.Length == 0)
        {
            JsonElement user;
            if (data.TryGetProperty("user", out user))
            {
                actor.UserId = GetText(user, "id");
            }
        }
        // 💡 app_permissionsはチャンネルでのBotの実効権限
        ulong appBits;
        if (ulong.TryParse(GetText(data, "app_permissions"),
                out appBits))
        {
            actor.BotPermissions = appBits;
        }
        return actor;
    }

    // 💡 メッセージから実行者を取り出す（制限判定用）
    private ActorContext ActorFromMessage(JsonElement data)
    {
        ActorContext actor = new ActorContext
        {
            GuildId = GetText(data, "guild_id"),
            ChannelId = GetText(data, "channel_id"),
        };
        actor.Context = actor.GuildId.Length > 0
            ? "guild"
            : "bot_dm";
        JsonElement author;
        if (data.TryGetProperty("author", out author))
        {
            actor.UserId = GetText(author, "id");
        }
        JsonElement member;
        if (data.TryGetProperty("member", out member))
        {
            ulong bits;
            if (ulong.TryParse(GetText(member, "permissions"),
                    out bits))
            {
                actor.MemberPermissions = bits;
            }
            actor.MemberRoleIds = RoleIdsOf(member);
        }
        actor.BotPermissions = BotPermissionsFor(actor.GuildId);
        return actor;
    }

    // 💡 memberのロールID一覧を読む
    private static List<string> RoleIdsOf(JsonElement member)
    {
        List<string> roles = new List<string>();
        JsonElement roleList;
        if (member.TryGetProperty("roles", out roleList) &&
            roleList.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement role in roleList.EnumerateArray())
            {
                if (role.ValueKind == JsonValueKind.String)
                {
                    roles.Add(role.GetString() ?? "");
                }
            }
        }
        return roles;
    }

    // 💡 サーバー単位のBot権限（覚えていなければnullで通す）
    private ulong? BotPermissionsFor(string guildId)
    {
        Dictionary<string, ulong>? roles;
        List<string>? botRoleIds;
        if (guildId.Length == 0 ||
            !_guildRoles.TryGetValue(guildId, out roles) ||
            roles == null ||
            !_botRoles.TryGetValue(guildId, out botRoleIds) ||
            botRoleIds == null)
        {
            return null;
        }
        ulong bits;
        ulong total = roles.TryGetValue(guildId, out bits)
            ? bits
            : 0UL;
        foreach (string roleId in botRoleIds)
        {
            if (roles.TryGetValue(roleId, out bits))
            {
                total |= bits;
            }
        }
        return total;
    }

    // 💡 GUILD_CREATEのロール表とBotロールを覚える
    private void CacheGuild(JsonElement data)
    {
        string guildId = GetText(data, "id");
        if (guildId.Length == 0)
        {
            return;
        }
        _guildIds.Add(guildId);
        CacheGuildData(data);
        JsonElement roleList;
        if (data.TryGetProperty("roles", out roleList) &&
            roleList.ValueKind == JsonValueKind.Array)
        {
            Dictionary<string, ulong> roles =
                new Dictionary<string, ulong>();
            foreach (JsonElement role in roleList.EnumerateArray())
            {
                ulong bits;
                string roleId = GetText(role, "id");
                if (roleId.Length > 0 && ulong.TryParse(
                        GetText(role, "permissions"), out bits))
                {
                    roles[roleId] = bits;
                }
            }
            if (roles.Count > 0)
            {
                _guildRoles[guildId] = roles;
            }
        }
        JsonElement members;
        if (_botUserId != null &&
            data.TryGetProperty("members", out members) &&
            members.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement member in
                members.EnumerateArray())
            {
                JsonElement user;
                if (member.TryGetProperty("user", out user) &&
                    GetText(user, "id") == _botUserId)
                {
                    _botRoles[guildId] = RoleIdsOf(member);
                }
            }
        }
    }

    // 💡 ロールとBotメンバーの変更を権限キャッシュへ反映する
    private void CacheRoleEvent(string type, JsonElement data)
    {
        string guildId = GetText(data, "guild_id");
        if (guildId.Length == 0)
        {
            return;
        }
        if (type == "GUILD_MEMBER_UPDATE")
        {
            JsonElement user;
            if (_botUserId != null &&
                data.TryGetProperty("user", out user) &&
                GetText(user, "id") == _botUserId)
            {
                _botRoles[guildId] = RoleIdsOf(data);
            }
            return;
        }
        Dictionary<string, ulong>? roles;
        if (!_guildRoles.TryGetValue(guildId, out roles) ||
            roles == null)
        {
            roles = new Dictionary<string, ulong>();
            _guildRoles[guildId] = roles;
        }
        if (type == "GUILD_ROLE_DELETE")
        {
            roles.Remove(GetText(data, "role_id"));
            return;
        }
        JsonElement role;
        if (data.TryGetProperty("role", out role))
        {
            ulong bits;
            string roleId = GetText(role, "id");
            if (roleId.Length > 0 && ulong.TryParse(
                    GetText(role, "permissions"), out bits))
            {
                roles[roleId] = bits;
            }
        }
    }

    // 💡 接続し続け、切れたら待って再接続する
    public async Task RunAsync()
    {
        Console.CancelKeyPress += OnCancelKeyPress;
        try
        {
            JsonNode? gateway = await RestAsync(HttpMethod.Get,
                "/gateway/bot", null, "接続先の取得");
            string gatewayUrl = NodeText(gateway, "url");
            if (gatewayUrl.Length == 0)
            {
                throw new SabaException(
                    "Discordの接続先を取得できませんでした。" +
                    "トークンとネットワークを確認してください。");
            }
            int attempt = 0;
            while (!_shutdown.IsCancellationRequested)
            {
                try
                {
                    await ConnectOnceAsync(gatewayUrl);
                    attempt = 0;
                }
                catch (FatalDiscordException ex)
                {
                    throw new SabaException(ex.Message);
                }
                catch (OperationCanceledException) when (
                    _shutdown.IsCancellationRequested)
                {
                    break;
                }
                catch (Exception ex)
                {
                    if (_shutdown.IsCancellationRequested)
                    {
                        break;
                    }
                    Console.Error.WriteLine(
                        "Discord接続が切れました。再接続します: " +
                        ex.Message);
                }
                if (_shutdown.IsCancellationRequested)
                {
                    break;
                }
                int waitSeconds = Math.Min(60,
                    1 << Math.Min(attempt, 5));
                attempt++;
                try
                {
                    await Task.Delay(
                        TimeSpan.FromSeconds(waitSeconds),
                        _shutdown.Token);
                }
                catch (OperationCanceledException)
                {
                    break;
                }
            }
        }
        finally
        {
            Console.CancelKeyPress -= OnCancelKeyPress;
            _vm.SaveStoreNow();
            Console.Error.WriteLine("Discord接続を終了しました。");
        }
    }

    // 💡 Ctrl+Cで安全に終わる
    private void OnCancelKeyPress(object? sender,
        ConsoleCancelEventArgs args)
    {
        args.Cancel = true;
        _shutdown.Cancel();
    }

    // 📌 1接続分の状態
    private sealed class Connection
    {
        public ClientWebSocket Socket { get; set; } =
            new ClientWebSocket();
        public bool AwaitingAck { get; set; }
        public DateTimeOffset LastHeartbeatSent { get; set; }
        public CancellationTokenSource Stop { get; set; } =
            new CancellationTokenSource();
    }

    // 💡 Gatewayへ1回接続して受信し続ける
    private async Task ConnectOnceAsync(string gatewayUrl)
    {
        bool resume = _sessionId != null && _resumeUrl != null;
        string baseUrl = resume ? _resumeUrl! : gatewayUrl;
        Uri uri = GatewayUri(baseUrl);
        Connection connection = new Connection();
        _currentConnection = connection;
        using CancellationTokenSource linked =
            CancellationTokenSource.CreateLinkedTokenSource(
                _shutdown.Token, connection.Stop.Token);
        try
        {
            await connection.Socket.ConnectAsync(uri, linked.Token);
            byte[] buffer = new byte[65536];
            while (connection.Socket.State ==
                WebSocketState.Open &&
                !_shutdown.IsCancellationRequested)
            {
                string? text = await ReceiveTextAsync(
                    connection.Socket, buffer, linked.Token);
                if (text == null)
                {
                    break;
                }
                await HandleGatewayMessageAsync(connection, text);
            }
            int? closeCode = connection.Socket.CloseStatus == null
                ? null
                : (int)connection.Socket.CloseStatus.Value;
            HandleCloseCode(closeCode);
        }
        catch (OperationCanceledException) when (
            connection.Stop.IsCancellationRequested &&
            !_shutdown.IsCancellationRequested)
        {
            // 💡 再接続指示などによる意図的な切断
        }
        finally
        {
            connection.Stop.Cancel();
            try
            {
                connection.Socket.Abort();
            }
            catch (Exception ex) when (
                ex is WebSocketException ||
                ex is ObjectDisposedException)
            {
                // 💡 終了時の後片付け失敗は無視する
            }
            connection.Socket.Dispose();
            connection.Stop.Dispose();
        }
    }

    // 💡 接続先がDiscordのGatewayであることを確かめる
    private static Uri GatewayUri(string baseUrl)
    {
        Uri? uri;
        if (!Uri.TryCreate(baseUrl, UriKind.Absolute, out uri) ||
            uri == null || uri.Scheme != "wss" ||
            !(uri.Host == "gateway.discord.gg" ||
                uri.Host.EndsWith(".discord.gg",
                    StringComparison.Ordinal) ||
                uri.Host == "discord.com"))
        {
            throw new FatalDiscordException(
                "Discordの接続先が想定と違うため中止しました。");
        }
        return new Uri(uri.GetLeftPart(UriPartial.Path) +
            "?v=10&encoding=json");
    }

    // 💡 閉じられた理由で再接続の仕方を決める
    private void HandleCloseCode(int? closeCode)
    {
        switch (closeCode)
        {
            case 4004:
                throw new FatalDiscordException(
                    "Discordの認証に失敗しました。" +
                    "DISCORD_TOKENがBotトークンか確認してください。");
            case 4013:
                throw new FatalDiscordException(
                    "intentsの指定が正しくありません。" +
                    "bot宣言のintentsを確認してください。");
            case 4014:
                throw new FatalDiscordException(
                    "特権intentが許可されていません。" +
                    "Discord開発者ポータルで" +
                    "Server Members Intent / Presence Intent / " +
                    "Message Content Intentのうち必要なものを" +
                    "有効にしてください。");
            case 4010:
            case 4011:
            case 4012:
                throw new FatalDiscordException(
                    "Discord Gatewayへ接続できませんでした（" +
                    closeCode + "）。");
            case 4007:
            case 4009:
                // 💡 セッションを作り直す
                _sessionId = null;
                _resumeUrl = null;
                _sequence = null;
                break;
        }
    }

    // 💡 WebSocketの1メッセージを受け取る
    private static async Task<string?> ReceiveTextAsync(
        ClientWebSocket socket, byte[] buffer,
        CancellationToken cancellationToken)
    {
        using MemoryStream stream = new MemoryStream();
        while (true)
        {
            WebSocketReceiveResult result = await socket
                .ReceiveAsync(new ArraySegment<byte>(buffer),
                    cancellationToken);
            if (result.MessageType == WebSocketMessageType.Close)
            {
                return null;
            }
            stream.Write(buffer, 0, result.Count);
            if (result.EndOfMessage)
            {
                return Encoding.UTF8.GetString(stream.ToArray());
            }
            if (stream.Length > 16 * 1024 * 1024)
            {
                throw new SabaException(
                    "Discordからのメッセージが大きすぎるため" +
                    "接続を切り直します。");
            }
        }
    }

    // 💡 Gatewayの1メッセージを処理する
    private async Task HandleGatewayMessageAsync(
        Connection connection, string text)
    {
        using JsonDocument document = JsonDocument.Parse(text);
        JsonElement root = document.RootElement;
        int op = GetInt(root, "op") ?? -1;
        JsonElement data;
        bool hasData = root.TryGetProperty("d", out data);
        long? sequence = GetLong(root, "s");
        if (sequence != null)
        {
            _sequence = sequence;
        }
        switch (op)
        {
            case 10:
            {
                int interval = hasData
                    ? GetInt(data, "heartbeat_interval") ?? 41250
                    : 41250;
                _ = HeartbeatLoopAsync(connection, interval);
                if (_sessionId != null)
                {
                    await SendGatewayAsync(connection, 6,
                        new JsonObject
                        {
                            ["token"] = _token,
                            ["session_id"] = _sessionId,
                            ["seq"] = _sequence,
                        });
                }
                else
                {
                    await SendGatewayAsync(connection, 2,
                        IdentifyPayload());
                }
                break;
            }
            case 11:
                connection.AwaitingAck = false;
                _pingMs = (int)Math.Max(0,
                    (DateTimeOffset.UtcNow -
                        connection.LastHeartbeatSent)
                        .TotalMilliseconds);
                break;
            case 1:
                await SendHeartbeatAsync(connection);
                break;
            case 7:
                // 💡 再接続の指示（セッションは引き継ぐ）
                connection.Stop.Cancel();
                break;
            case 9:
            {
                bool resumable = hasData &&
                    data.ValueKind == JsonValueKind.True;
                if (!resumable)
                {
                    _sessionId = null;
                    _resumeUrl = null;
                    _sequence = null;
                }
                await Task.Delay(2000, _shutdown.Token);
                connection.Stop.Cancel();
                break;
            }
            case 0:
                if (hasData)
                {
                    await HandleDispatchAsync(
                        GetText(root, "t"), data);
                }
                break;
        }
    }

    // 💡 Identify（接続開始）の内容を作る
    private JsonObject IdentifyPayload()
    {
        Value? bot = Util.Field(_vm.Ir, "bot");
        JsonObject payload = new JsonObject
        {
            ["token"] = _token,
            ["intents"] = ComputeIntents(bot),
            ["properties"] = new JsonObject
            {
                ["os"] = Environment.OSVersion.Platform
                    .ToString(),
                ["browser"] = "sabalang-csharp",
                ["device"] = "sabalang-csharp",
            },
        };
        string status = Util.StrField(bot, "presence_status");
        string activity = Util.StrField(bot, "presence_activity");
        string presenceText = Util.StrField(bot, "presence_text");
        if (status.Length > 0 || presenceText.Length > 0)
        {
            JsonObject presence = new JsonObject
            {
                ["status"] = status.Length > 0 ? status : "online",
                ["since"] = null,
                ["afk"] = false,
            };
            JsonArray activities = new JsonArray();
            if (presenceText.Length > 0)
            {
                activities.Add(new JsonObject
                {
                    ["name"] = presenceText,
                    ["type"] = activity == "streaming"
                        ? 1
                        : activity == "listening"
                            ? 2
                            : activity == "watching"
                                ? 3
                                : activity == "competing" ? 5 : 0,
                });
            }
            presence["activities"] = activities;
            payload["presence"] = presence;
        }
        return payload;
    }

    // 💡 intents名をビットへ変える
    private static int ComputeIntents(Value? bot)
    {
        Dictionary<string, int> map = new Dictionary<string, int>
        {
            { "guilds", 1 << 0 },
            { "guild_members", 1 << 1 },
            { "guild_moderation", 1 << 2 },
            { "guild_emojis_and_stickers", 1 << 3 },
            { "guild_integrations", 1 << 4 },
            { "guild_webhooks", 1 << 5 },
            { "guild_invites", 1 << 6 },
            { "guild_voice_states", 1 << 7 },
            { "guild_presences", 1 << 8 },
            { "guild_messages", 1 << 9 },
            { "guild_reactions", 1 << 10 },
            { "guild_typing", 1 << 11 },
            { "direct_messages", 1 << 12 },
            { "direct_reactions", 1 << 13 },
            { "direct_typing", 1 << 14 },
            { "message_content", 1 << 15 },
            { "guild_scheduled_events", 1 << 16 },
            { "auto_moderation_configuration", 1 << 20 },
            { "auto_moderation_execution", 1 << 21 },
        };
        int intents = 0;
        foreach (Value name in Util.ArrField(bot, "intents"))
        {
            int bit;
            if (map.TryGetValue(Util.ToText(name), out bit))
            {
                intents |= bit;
            }
        }
        return intents == 0 ? 1 << 0 : intents;
    }

    // 💡 ハートビートを周期で送る（応答がなければ切り直す）
    private async Task HeartbeatLoopAsync(Connection connection,
        int intervalMs)
    {
        try
        {
            // 💡 初回は間隔内のランダムな位置で送る
            await Task.Delay(
                (int)(intervalMs * Random.Shared.NextDouble()),
                connection.Stop.Token);
            while (!connection.Stop.IsCancellationRequested &&
                !_shutdown.IsCancellationRequested)
            {
                if (connection.AwaitingAck)
                {
                    Console.Error.WriteLine(
                        "Discordからの応答がないため" +
                        "接続を切り直します。");
                    connection.Stop.Cancel();
                    connection.Socket.Abort();
                    return;
                }
                await SendHeartbeatAsync(connection);
                await Task.Delay(intervalMs,
                    connection.Stop.Token);
            }
        }
        catch (OperationCanceledException)
        {
            // 💡 接続終了に伴う停止
        }
        catch (Exception ex) when (
            ex is WebSocketException ||
            ex is ObjectDisposedException)
        {
            connection.Stop.Cancel();
        }
    }

    // 💡 ハートビートを1回送る
    private async Task SendHeartbeatAsync(Connection connection)
    {
        connection.AwaitingAck = true;
        connection.LastHeartbeatSent = DateTimeOffset.UtcNow;
        await SendGatewayAsync(connection, 1,
            _sequence == null
                ? null
                : JsonValue.Create(_sequence.Value));
    }

    // 💡 GatewayへJSONを送る
    private async Task SendGatewayAsync(Connection connection,
        int op, JsonNode? data)
    {
        JsonObject payload = new JsonObject
        {
            ["op"] = op,
            ["d"] = data,
        };
        byte[] bytes = Encoding.UTF8.GetBytes(
            Util.CanonicalJsonText(payload));
        await _sendLock.WaitAsync(connection.Stop.Token);
        try
        {
            await connection.Socket.SendAsync(
                new ArraySegment<byte>(bytes),
                WebSocketMessageType.Text, true,
                connection.Stop.Token);
        }
        finally
        {
            _sendLock.Release();
        }
    }

    // 💡 イベントを受け取る
    private async Task HandleDispatchAsync(string type,
        JsonElement data)
    {
        await DispatchGatewayAsync(type, data);
    }

    // 💡 接続完了時の処理（コマンド登録・ready・定時実行）
    private async Task HandleReadyAsync(JsonElement data)
    {
        _sessionId = GetText(data, "session_id");
        string resumeUrl = GetText(data, "resume_gateway_url");
        _resumeUrl = resumeUrl.Length > 0 ? resumeUrl : null;
        JsonElement user;
        string username = "";
        if (data.TryGetProperty("user", out user))
        {
            _botUserId = GetText(user, "id");
            username = GetText(user, "username");
        }
        JsonElement application;
        if (data.TryGetProperty("application", out application))
        {
            _applicationId = GetText(application, "id");
        }
        JsonElement guilds;
        if (data.TryGetProperty("guilds", out guilds) &&
            guilds.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement guild in guilds.EnumerateArray())
            {
                string guildId = GetText(guild, "id");
                if (guildId.Length > 0)
                {
                    _guildIds.Add(guildId);
                    _readyGuildIds.Add(guildId);
                }
            }
        }
        Console.Error.WriteLine(
            "Discordへ接続しました" +
            (username.Length > 0 ? ": " + username : "") + "。");
        _readyReceived = true;
        StartVoiceEventPolling();
        EventContext context = BaseContext(null, null, null);
        context.UserId = _botUserId;
        await FireEventAsync("ready", context);
        try
        {
            await RegisterCommandsAsync();
        }
        catch (SabaException ex)
        {
            Console.Error.WriteLine(
                "コマンド登録に失敗しました: " + ex.Message);
        }
        if (!_schedulesStarted)
        {
            _schedulesStarted = true;
            StartSchedules();
        }
        if (!_firstReadyDone)
        {
            _firstReadyDone = true;
            ArmStoredReminders(context);
        }
        else
        {
            ArmReminders(context);
        }
    }

    // 💡 メッセージ受信時の処理
    private async Task HandleMessageAsync(JsonElement data)
    {
        JsonElement author;
        if (!data.TryGetProperty("author", out author))
        {
            return;
        }
        if (GetText(author, "id") == _botUserId)
        {
            return;
        }
        string channelId = GetText(data, "channel_id");
        string guildId = GetText(data, "guild_id");
        EventContext context = BaseContext(
            guildId.Length > 0 ? guildId : null,
            channelId.Length > 0 ? channelId : null, data);
        context.MessageId = GetText(data, "id");
        context.Actor = ActorFromMessage(data);
        string content = GetText(data, "content");
        bool prefixMatched = PrefixMatched(content);
        List<Value> actions = await RunVmAsync(() =>
        {
            if (prefixMatched)
            {
                RunPrefixCommand(content, context, data);
            }
            else
            {
                foreach (Value handler in Util.ArrField(_vm.Ir,
                    "handlers"))
                {
                    if (Util.StrField(handler, "event") !=
                        "message")
                    {
                        continue;
                    }
                    string? notice = HandlerNotice(handler,
                        context);
                    if (notice != null)
                    {
                        Console.Error.WriteLine(
                            "ハンドラを省略しました: " + notice);
                        continue;
                    }
                    _vm.RunHandlerDecl(handler, context.Vars);
                }
            }
            return _vm.Actions;
        }, context, context.Actor);
        await ExecuteActionsAsync(actions, context);
        ArmReminders(context);
    }

    // 💡 プレフィックスに一致するかだけ確かめる
    private bool PrefixMatched(string content)
    {
        Value? bot = Util.Field(_vm.Ir, "bot");
        foreach (Value command in
            Util.ArrField(_vm.Ir, "prefix_commands"))
        {
            string prefix = Util.StrField(command, "prefix");
            if (prefix.Length == 0)
            {
                prefix = Util.StrField(bot, "prefix");
            }
            if (prefix.Length == 0 ||
                !content.StartsWith(prefix,
                    StringComparison.Ordinal))
            {
                continue;
            }
            string rest = content.Substring(prefix.Length).Trim();
            if (rest.Length == 0)
            {
                continue;
            }
            string name = rest.Split(
                new char[] { ' ', '\t', '\n', '\r' },
                StringSplitOptions.RemoveEmptyEntries)[0];
            if (Util.StrField(command, "name") == name)
            {
                return true;
            }
            foreach (Value alias in Util.ArrField(command,
                "aliases"))
            {
                if (Util.ToText(alias) == name)
                {
                    return true;
                }
            }
        }
        return false;
    }

    // 💡 プレフィックスコマンドを照合して実行する
    private void RunPrefixCommand(string content,
        EventContext context, JsonElement data)
    {
        Value? bot = Util.Field(_vm.Ir, "bot");
        foreach (Value command in
            Util.ArrField(_vm.Ir, "prefix_commands"))
        {
            string prefix = Util.StrField(command, "prefix");
            if (prefix.Length == 0)
            {
                prefix = Util.StrField(bot, "prefix");
            }
            if (prefix.Length == 0 ||
                !content.StartsWith(prefix,
                    StringComparison.Ordinal))
            {
                continue;
            }
            string rest = content.Substring(prefix.Length).Trim();
            if (rest.Length == 0)
            {
                continue;
            }
            string[] parts = rest.Split(
                new char[] { ' ', '\t', '\n', '\r' },
                StringSplitOptions.RemoveEmptyEntries);
            string name = parts[0];
            bool matched = Util.StrField(command, "name") == name;
            foreach (Value alias in Util.ArrField(command,
                "aliases"))
            {
                if (Util.ToText(alias) == name)
                {
                    matched = true;
                }
            }
            if (!matched)
            {
                continue;
            }
            // 🔐 制限・クールダウンに当たれば案内だけ返して終わる
            string? notice = CommandNotice(command,
                ActorFromMessage(data));
            if (notice != null)
            {
                string prefixText = Util.StrField(command,
                    "prefix");
                if (prefixText.Length == 0 && bot != null)
                {
                    prefixText = Util.StrField(bot, "prefix");
                }
                _vm.Actions.Add(NoticeAction(
                    notice + "\n使い方: " + prefixText + name));
                break;
            }
            Dictionary<string, Value> options =
                new Dictionary<string, Value>();
            List<Value> declared = Util.ArrField(command, "options");
            for (int i = 0; i < declared.Count; i++)
            {
                string optionName =
                    Util.StrField(declared[i], "name");
                if (i == declared.Count - 1 &&
                    parts.Length > i + 1)
                {
                    options[optionName] = Value.FromText(
                        string.Join(" ", parts, i + 1,
                            parts.Length - i - 1));
                }
                else if (parts.Length > i + 1)
                {
                    options[optionName] =
                        Value.FromText(parts[i + 1]);
                }
            }
            _vm.RunPrefixCommand(name, options, context.Vars);
            break;
        }
    }

    // 💡 interaction受信時の処理
    private async Task HandleInteractionAsync(JsonElement data)
    {
        int type = GetInt(data, "type") ?? 0;
        string channelId = GetText(data, "channel_id");
        string guildId = GetText(data, "guild_id");
        EventContext context = BaseContext(
            guildId.Length > 0 ? guildId : null,
            channelId.Length > 0 ? channelId : null, data);
        ActorContext actor = ActorFromInteraction(data);
        context.Actor = actor;
        context.UserId = actor.UserId;
        context.Interaction = new InteractionInfo
        {
            Id = GetText(data, "id"),
            Token = GetText(data, "token"),
            ChannelId = channelId.Length > 0 ? channelId : null,
            GuildId = guildId.Length > 0 ? guildId : null,
            UserId = actor.UserId,
            Component = type == 3,
        };
        JsonElement message;
        if (data.TryGetProperty("message", out message))
        {
            context.MessageId = GetText(message, "id");
            context.Interaction.MessageId = context.MessageId;
        }
        JsonElement payload;
        if (!data.TryGetProperty("data", out payload))
        {
            return;
        }
        List<Value> actions;
        switch (type)
        {
            case 2:
                actions = await RunApplicationCommandAsync(
                    payload, context, data);
                break;
            case 3:
                actions = await RunComponentAsync(payload, context);
                break;
            case 5:
                actions = await RunModalSubmitAsync(
                    payload, context);
                break;
            case 4:
                await HandleAutocompleteAsync(data, payload,
                    actor, context);
                return;
            default:
                Console.Error.WriteLine(
                    "対応していないinteractionです: " + type);
                return;
        }
        await ExecuteActionsAsync(actions, context);
        ArmReminders(context);
    }

    // 💡 スラッシュ・コンテキストメニューを実行する
    private async Task<List<Value>> RunApplicationCommandAsync(
        JsonElement payload, EventContext context,
        JsonElement data)
    {
        int commandType = GetInt(payload, "type") ?? 1;
        string name = GetText(payload, "name");
        if (commandType == 2 || commandType == 3)
        {
            context.Vars["target"] =
                ContextMenuTarget(payload, commandType);
            string kind = commandType == 2
                ? "context_user"
                : "context_message";
            Value? menu;
            _contextMenus.TryGetValue(kind + ":" + name,
                out menu);
            string? menuNotice = CommandNotice(menu,
                ActorFromInteraction(data));
            if (menuNotice != null)
            {
                return new List<Value>
                {
                    NoticeAction(menuNotice),
                };
            }
            return await RunVmAsync(() =>
                _vm.RunContextMenu(name, context.Vars, kind),
                context, context.Actor);
        }
        List<string> path = new List<string> { name };
        Dictionary<string, Value> options =
            new Dictionary<string, Value>();
        JsonElement resolved;
        JsonElement? resolvedOrNull =
            payload.TryGetProperty("resolved", out resolved)
                ? resolved
                : (JsonElement?)null;
        CollectOptions(payload, path, options, resolvedOrNull);
        string qualified = string.Join(" ", path);
        Value? command;
        _slashCommands.TryGetValue(qualified, out command);
        string? notice = CommandNotice(command,
            ActorFromInteraction(data));
        if (notice != null)
        {
            return new List<Value> { NoticeAction(notice) };
        }
        return await RunVmAsync(() =>
            _vm.RunCommand(qualified, options, context.Vars),
            context, context.Actor);
    }

    // 💡 コンテキストメニューの対象を作る
    private Value ContextMenuTarget(JsonElement payload,
        int commandType)
    {
        string targetId = GetText(payload, "target_id");
        Value target = Value.NewRecord();
        target.Set("id", Value.FromText(targetId));
        JsonElement resolved;
        if (payload.TryGetProperty("resolved", out resolved))
        {
            if (commandType == 2)
            {
                JsonElement users;
                JsonElement user;
                if (resolved.TryGetProperty("users", out users) &&
                    users.TryGetProperty(targetId, out user))
                {
                    string username = GetText(user, "username");
                    string globalName = GetText(user, "global_name");
                    target.Set("name", Value.FromText(username));
                    target.Set("display_name", Value.FromText(
                        globalName.Length > 0
                            ? globalName
                            : username));
                    target.Set("mention",
                        Value.FromText("<@" + targetId + ">"));
                }
                JsonElement members;
                JsonElement member;
                if (resolved.TryGetProperty("members",
                        out members) &&
                    members.TryGetProperty(targetId, out member))
                {
                    string nick = GetText(member, "nick");
                    if (nick.Length > 0)
                    {
                        target.Set("display_name",
                            Value.FromText(nick));
                    }
                }
            }
            else
            {
                JsonElement messages;
                JsonElement message;
                if (resolved.TryGetProperty("messages",
                        out messages) &&
                    messages.TryGetProperty(targetId, out message))
                {
                    target.Set("content", Value.FromText(
                        GetText(message, "content")));
                    target.Set("channel_id", Value.FromText(
                        GetText(message, "channel_id")));
                    Value embeds = EmbedList(message);
                    target.Set("embeds", embeds);
                    target.Set("embed_count",
                        Value.FromNumber(embeds.Items.Count));
                }
            }
        }
        return target;
    }

    // 💡 コマンドのオプションを集める（サブコマンド含む）
    private void CollectOptions(JsonElement payload,
        List<string> path, Dictionary<string, Value> options,
        JsonElement? resolved)
    {
        JsonElement list;
        if (!payload.TryGetProperty("options", out list) ||
            list.ValueKind != JsonValueKind.Array)
        {
            return;
        }
        foreach (JsonElement option in list.EnumerateArray())
        {
            int optionType = GetInt(option, "type") ?? 3;
            if (optionType == 1 || optionType == 2)
            {
                path.Add(GetText(option, "name"));
                CollectOptions(option, path, options, resolved);
                continue;
            }
            JsonElement value;
            if (!option.TryGetProperty("value", out value))
            {
                continue;
            }
            options[GetText(option, "name")] =
                OptionValue(value, optionType, resolved);
        }
    }

    // 💡 オプション値を実行時の値へ変える
    private Value OptionValue(JsonElement value, int optionType,
        JsonElement? resolved)
    {
        if (value.ValueKind == JsonValueKind.String &&
            resolved != null &&
            (optionType == 6 || optionType == 7 ||
                optionType == 8 || optionType == 9 ||
                optionType == 11))
        {
            string id = value.GetString() ?? "";
            string[] buckets = optionType == 6
                ? new string[] { "users", "members" }
                : optionType == 7
                    ? new string[] { "channels" }
                    : optionType == 8
                        ? new string[] { "roles" }
                        : optionType == 11
                            ? new string[] { "attachments" }
                            : new string[]
                                { "users", "members", "roles" };
            foreach (string bucket in buckets)
            {
                JsonElement group;
                JsonElement found;
                if (resolved.Value.TryGetProperty(bucket,
                        out group) &&
                    group.TryGetProperty(id, out found))
                {
                    return ResolvedRecord(id, bucket, found);
                }
            }
            Value fallback = Value.NewRecord();
            fallback.Set("id", Value.FromText(id));
            fallback.Set("name", Value.FromText(id));
            return fallback;
        }
        return Util.FromJson(value);
    }

    // 💡 resolvedの対象をレコードにする
    private static Value ResolvedRecord(string id, string bucket,
        JsonElement found)
    {
        Value record = Value.NewRecord();
        record.Set("id", Value.FromText(id));
        if (bucket == "users")
        {
            string username = GetText(found, "username");
            string globalName = GetText(found, "global_name");
            record.Set("name", Value.FromText(username));
            record.Set("display_name", Value.FromText(
                globalName.Length > 0 ? globalName : username));
            record.Set("mention", Value.FromText("<@" + id + ">"));
            record.Set("bot",
                Value.FromBool(GetBool(found, "bot")));
        }
        else if (bucket == "members")
        {
            string nick = GetText(found, "nick");
            record.Set("name", Value.FromText(nick));
            record.Set("display_name", Value.FromText(nick));
            record.Set("mention", Value.FromText("<@" + id + ">"));
        }
        else if (bucket == "roles")
        {
            record.Set("name",
                Value.FromText(GetText(found, "name")));
            record.Set("mention",
                Value.FromText("<@&" + id + ">"));
        }
        else if (bucket == "channels")
        {
            record.Set("name",
                Value.FromText(GetText(found, "name")));
            record.Set("mention",
                Value.FromText("<#" + id + ">"));
        }
        else if (bucket == "attachments")
        {
            record.Set("name",
                Value.FromText(GetText(found, "filename")));
            record.Set("url",
                Value.FromText(GetText(found, "url")));
        }
        return record;
    }

    // 💡 ボタン・選択メニューを実行する
    private async Task<List<Value>> RunComponentAsync(
        JsonElement payload, EventContext context)
    {
        string customId = GetText(payload, "custom_id");
        int componentType = GetInt(payload, "component_type") ?? 0;
        string eventName = componentType == 2 ? "button" : "select";
        Value values = Value.NewList();
        JsonElement rawValues;
        if (payload.TryGetProperty("values", out rawValues) &&
            rawValues.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement item in rawValues.EnumerateArray())
            {
                values.Items.Add(Util.FromJson(item));
            }
        }
        context.Vars["values"] = values;
        context.Vars["selected"] = values.Items.Count > 0
            ? values.Items[0]
            : Value.FromText("");
        context.Vars["value"] = context.Vars["selected"];
        Value component = Value.NewRecord();
        component.Set("id", Value.FromText(customId));
        component.Set("custom_id", Value.FromText(customId));
        context.Vars["component"] = component;
        foreach (Value handler in Util.ArrField(_vm.Ir,
            "handlers"))
        {
            if (Util.StrField(handler, "event") != eventName ||
                Util.StrField(handler, "target_id") != customId)
            {
                continue;
            }
            string? notice = HandlerNotice(handler, context);
            if (notice != null)
            {
                return new List<Value> { NoticeAction(notice) };
            }
        }
        return await RunVmAsync(() =>
            _vm.RunHandler(eventName, context.Vars, customId),
            context, context.Actor);
    }

    // 💡 モーダル送信を実行する
    private async Task<List<Value>> RunModalSubmitAsync(
        JsonElement payload, EventContext context)
    {
        string customId = GetText(payload, "custom_id");
        Dictionary<string, Value> values =
            new Dictionary<string, Value>();
        JsonElement components;
        if (payload.TryGetProperty("components", out components) &&
            components.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement row in components.EnumerateArray())
            {
                CollectModalValues(row, values);
            }
        }
        foreach (Value modal in Util.ArrField(_vm.Ir,
            "modals"))
        {
            if (Util.StrField(modal, "id") != customId)
            {
                continue;
            }
            string? notice = HandlerNotice(modal, context);
            if (notice != null)
            {
                return new List<Value> { NoticeAction(notice) };
            }
        }
        return await RunVmAsync(() =>
            _vm.RunModal(customId, values, context.Vars),
            context, context.Actor);
    }

    // 💡 モーダルの入力値を集める
    private static void CollectModalValues(JsonElement node,
        Dictionary<string, Value> values)
    {
        string customId = GetText(node, "custom_id");
        JsonElement value;
        if (customId.Length > 0 &&
            node.TryGetProperty("value", out value))
        {
            values[customId] = Util.FromJson(value);
        }
        JsonElement selectedValues;
        if (customId.Length > 0 &&
            node.TryGetProperty("values", out selectedValues) &&
            selectedValues.ValueKind == JsonValueKind.Array)
        {
            Value list = Value.NewList();
            foreach (JsonElement item in
                selectedValues.EnumerateArray())
            {
                list.Items.Add(Util.FromJson(item));
            }
            values[customId] = list;
        }
        JsonElement children;
        if (node.TryGetProperty("components", out children) &&
            children.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement child in children.EnumerateArray())
            {
                CollectModalValues(child, values);
            }
        }
    }

    // 💡 文脈の土台を作る
    private EventContext BaseContext(string? guildId,
        string? channelId, JsonElement? eventData)
    {
        EventContext context = new EventContext
        {
            GuildId = guildId,
            ChannelId = channelId,
        };
        context.Vars["bot"] = BotState(guildId);
        context.Vars["voice"] = Vm.InitialVoiceStatus();
        context.Vars["guild"] = GuildRecord(guildId);
        JsonElement channelRaw;
        context.Vars["channel"] = channelId != null &&
            _channelCache.TryGetValue(channelId, out channelRaw)
            ? ChannelRecord(channelRaw, guildId)
            : ChannelRecord(null, guildId);
        if (channelId != null)
        {
            context.Vars["channel"].Set("id",
                Value.FromText(channelId));
        }
        if (eventData != null)
        {
            JsonElement data = eventData.Value;
            JsonElement member;
            JsonElement user;
            bool hasMember = data.TryGetProperty("member",
                out member);
            bool hasUser = data.TryGetProperty("user", out user);
            if (!hasUser && hasMember)
            {
                hasUser = member.TryGetProperty("user", out user);
            }
            if (!hasUser)
            {
                hasUser = data.TryGetProperty("author", out user);
            }
            if (hasUser || hasMember)
            {
                Value memberRecord = MemberRecord(guildId,
                    hasMember ? member : (JsonElement?)null,
                    hasUser ? user : (JsonElement?)null);
                context.Vars["author"] = memberRecord;
                context.Vars["member"] = memberRecord;
                context.Vars["user"] = memberRecord;
                context.UserId =
                    Util.ToText(memberRecord.Get("id"));
                if (guildId != null && hasMember)
                {
                    CacheMemberData(guildId, member);
                }
            }
            JsonElement messageElement;
            if (data.TryGetProperty("message", out messageElement))
            {
                CacheMessageData(messageElement);
                Value message = MessageRecord(messageElement);
                context.Vars["message"] = message;
                context.MessageId =
                    Util.ToText(message.Get("id"));
            }
            else if (data.TryGetProperty("author", out user))
            {
                CacheMessageData(data);
                Value message = MessageRecord(data);
                context.Vars["message"] = message;
                Value messages = Value.NewList();
                messages.Items.Add(message);
                context.Vars["messages"] = messages;
            }
        }
        return context;
    }

    // 💡 ユーザーをレコードにする
    private static Value UserRecord(JsonElement user)
    {
        string id = GetText(user, "id");
        string username = GetText(user, "username");
        string globalName = GetText(user, "global_name");
        Value record = Value.NewRecord();
        record.Set("id", Value.FromText(id));
        record.Set("name", Value.FromText(username));
        record.Set("display_name", Value.FromText(
            globalName.Length > 0 ? globalName : username));
        record.Set("mention", Value.FromText("<@" + id + ">"));
        record.Set("bot", Value.FromBool(GetBool(user, "bot")));
        return record;
    }

    // 💡 VMを排他で実行し、アクションを複製して返す
    private async Task<List<Value>> RunVmAsync(
        Func<List<Value>> run, EventContext? context = null,
        ActorContext? actor = null)
    {
        await _gate.WaitAsync(_shutdown.Token);
        try
        {
            _currentContext = context;
            _currentActor = actor ?? context?.Actor;
            // 💡 音声を使うBotだけ状態写しを取り直す
            if (context?.GuildId != null && UsesVoice() &&
                IsNumericId(context.GuildId))
            {
                _vm.TryRefreshVoiceStatus(context.GuildId);
            }
            _vm.BeginRun();
            try
            {
                return new List<Value>(run());
            }
            catch (SabaException ex)
            {
                Console.Error.WriteLine(
                    "実行エラー: " + ex.Message);
                return new List<Value>(_vm.Actions);
            }
            catch (FlowException)
            {
                Console.Error.WriteLine(
                    "実行エラー: ループや関数の外へ出る" +
                    "制御がありました。");
                return new List<Value>(_vm.Actions);
            }
        }
        finally
        {
            _currentContext = null;
            _currentActor = null;
            _gate.Release();
        }
    }

    // 💡 VMの値返し実行（autocomplete用）
    private async Task<Value> RunVmValueAsync(
        Func<Value> run, EventContext? context = null,
        ActorContext? actor = null)
    {
        await _gate.WaitAsync(_shutdown.Token);
        try
        {
            _currentContext = context;
            _currentActor = actor ?? context?.Actor;
            _vm.BeginRun();
            return run();
        }
        finally
        {
            _currentContext = null;
            _currentActor = null;
            _gate.Release();
        }
    }

    // 💡 定時実行を始める
    private void StartSchedules()
    {
        foreach (Value schedule in Util.ArrField(_vm.Ir,
            "schedules"))
        {
            string name = Util.StrField(schedule, "name");
            string kind = Util.StrField(schedule, "kind");
            if (kind == "interval")
            {
                double seconds = NumberField(schedule,
                    "interval_seconds") ?? 0;
                if (seconds > 0)
                {
                    Timer timer = new Timer(
                        _ => FireSchedule(name, schedule),
                        null, TimeSpan.FromSeconds(seconds),
                        TimeSpan.FromSeconds(seconds));
                    KeepTimer(timer);
                }
            }
            else if (kind == "daily")
            {
                ArmDailySchedule(name, schedule);
            }
        }
    }

    // 💡 毎日の定時実行を次の時刻へ仕掛ける
    private void ArmDailySchedule(string name, Value schedule)
    {
        string time = Util.StrField(schedule, "time");
        string[] parts = time.Split(':');
        int hour;
        int minute = 0;
        if (parts.Length < 1 ||
            !int.TryParse(parts[0], out hour) ||
            (parts.Length > 1 &&
                !int.TryParse(parts[1], out minute)))
        {
            Console.Error.WriteLine(
                "schedule " + name + " の時刻を読めません: " +
                time);
            return;
        }
        string zoneName = Util.StrField(schedule, "timezone");
        if (zoneName.Length == 0)
        {
            Value? bot = Util.Field(_vm.Ir, "bot");
            zoneName = Util.StrField(bot, "timezone",
                "Asia/Tokyo");
        }
        TimeZoneInfo zone;
        try
        {
            zone = TimeZoneInfo.FindSystemTimeZoneById(zoneName);
        }
        catch (Exception ex) when (
            ex is TimeZoneNotFoundException ||
            ex is InvalidTimeZoneException)
        {
            Console.Error.WriteLine(
                "schedule " + name + " のタイムゾーンを" +
                "読めません: " + zoneName);
            return;
        }
        DateTimeOffset nowLocal = TimeZoneInfo.ConvertTime(
            DateTimeOffset.UtcNow, zone);
        DateTime nextLocal = new DateTime(nowLocal.Year,
            nowLocal.Month, nowLocal.Day, hour, minute, 0,
            DateTimeKind.Unspecified);
        if (nextLocal <= nowLocal.DateTime)
        {
            nextLocal = nextLocal.AddDays(1);
        }
        DateTimeOffset next = new DateTimeOffset(nextLocal,
            zone.GetUtcOffset(nextLocal));
        TimeSpan delay = next - DateTimeOffset.UtcNow;
        if (delay < TimeSpan.Zero)
        {
            delay = TimeSpan.Zero;
        }
        Timer timer = new Timer(_ =>
        {
            FireSchedule(name, schedule);
            ArmDailySchedule(name, schedule);
        }, null, delay, Timeout.InfiniteTimeSpan);
        KeepTimer(timer);
    }

    // 💡 定時実行を1回行う
    private void FireSchedule(string name, Value schedule)
    {
        _ = Task.Run(async () =>
        {
            try
            {
                bool perGuild = Util.BoolField(schedule,
                    "per_guild");
                List<string?> guildIds = new List<string?>();
                if (perGuild && _guildIds.Count > 0)
                {
                    foreach (string guildId in _guildIds)
                    {
                        guildIds.Add(guildId);
                    }
                }
                else
                {
                    guildIds.Add(null);
                }
                foreach (string? guildId in guildIds)
                {
                    EventContext context =
                        BaseContext(guildId, null, null);
                    if (perGuild && guildId != null)
                    {
                        string? notice = HandlerNotice(schedule,
                            context);
                        if (notice != null)
                        {
                            Console.Error.WriteLine(
                                "scheduleを省略しました: " +
                                notice);
                            continue;
                        }
                    }
                    List<Value> actions = await RunVmAsync(
                        () => _vm.RunSchedule(name, context.Vars),
                        context, context.Actor);
                    await ExecuteActionsAsync(actions, context);
                    ArmReminders(context);
                }
            }
            catch (Exception ex) when (
                !(ex is OperationCanceledException))
            {
                Console.Error.WriteLine(
                    "schedule " + name + " で問題が起きました: " +
                    ex.Message);
            }
        });
    }

    // 💡 起動前から残っていたリマインダーを仕掛ける
    private void ArmStoredReminders(EventContext context)
    {
        Value? bot = Util.Field(_vm.Ir, "bot");
        bool skipOverdue =
            Util.StrField(bot, "reminder_restart") == "skip";
        foreach (Value record in _vm.PendingRemindersSnapshot())
        {
            DateTimeOffset? at = ReminderAt(record);
            if (skipOverdue && at != null &&
                at.Value <= DateTimeOffset.UtcNow)
            {
                _vm.CompleteReminder(record);
                Console.Error.WriteLine(
                    "期限切れリマインダーを実行せずに" +
                    "片付けました（reminder_restart skip）。");
                continue;
            }
            ArmReminder(record, context);
        }
    }

    // 💡 未実行リマインダーを仕掛ける
    private void ArmReminders(EventContext context)
    {
        foreach (Value record in _vm.PendingRemindersSnapshot())
        {
            ArmReminder(record, context);
        }
    }

    // 💡 リマインダー1件を遅延実行へ仕掛ける
    private void ArmReminder(Value record, EventContext context)
    {
        lock (_scheduledReminders)
        {
            if (!_scheduledReminders.Add(record))
            {
                return;
            }
        }
        TimeSpan delay;
        DateTimeOffset? at = ReminderAt(record);
        if (at != null)
        {
            delay = at.Value - DateTimeOffset.UtcNow;
        }
        else
        {
            double seconds =
                NumberField(record, "delay_seconds") ?? 0;
            delay = TimeSpan.FromSeconds(Math.Max(0, seconds));
        }
        if (delay < TimeSpan.Zero)
        {
            delay = TimeSpan.Zero;
        }
        ArmTimer(delay, () => FireReminder(record, context));
    }

    // 💡 リマインダーの実行時刻を読む
    private static DateTimeOffset? ReminderAt(Value record)
    {
        Value? atText = Util.Field(record, "at_text");
        if (atText == null || atText.Kind != ValueKind.Text ||
            atText.Text.Length == 0)
        {
            return null;
        }
        DateTimeOffset parsed;
        return DateTimeOffset.TryParse(atText.Text,
            CultureInfo.InvariantCulture, DateTimeStyles.None,
            out parsed)
            ? parsed
            : (DateTimeOffset?)null;
    }

    // 💡 タイマーを保持する（GCで消えないように）
    private void KeepTimer(Timer timer)
    {
        lock (_timers)
        {
            _timers.Add(timer);
        }
    }

    // 💡 長い遅延も分割して仕掛ける
    private void ArmTimer(TimeSpan delay, Action fire)
    {
        TimeSpan max = TimeSpan.FromDays(30);
        Timer? timer = null;
        timer = new Timer(_ =>
        {
            lock (_timers)
            {
                _timers.Remove(timer!);
            }
            timer!.Dispose();
            if (delay > max)
            {
                ArmTimer(delay - max, fire);
            }
            else
            {
                fire();
            }
        }, null, delay > max ? max : delay,
            Timeout.InfiniteTimeSpan);
        KeepTimer(timer);
    }

    // 💡 リマインダー本体を実行する
    private void FireReminder(Value record, EventContext context)
    {
        _ = Task.Run(async () =>
        {
            try
            {
                string name = Util.StrField(record, "name");
                List<Value> args = new List<Value>(
                    Util.ArrField(record, "args"));
                await _gate.WaitAsync(_shutdown.Token);
                try
                {
                    _vm.CompleteReminder(record);
                }
                finally
                {
                    _gate.Release();
                }
                lock (_scheduledReminders)
                {
                    _scheduledReminders.Remove(record);
                }
                foreach (Value decl in Util.ArrField(_vm.Ir,
                    "reminders"))
                {
                    if (Util.StrField(decl, "name") != name)
                    {
                        continue;
                    }
                    string? notice = context.GuildId == null
                        ? null
                        : HandlerNotice(decl, context);
                    if (notice != null)
                    {
                        Console.Error.WriteLine(
                            "reminderを省略しました: " + notice);
                        return;
                    }
                }
                List<Value> actions = await RunVmAsync(
                    () => _vm.RunReminder(name, args,
                        context.Vars), context, context.Actor);
                await ExecuteActionsAsync(actions, context);
                ArmReminders(context);
            }
            catch (Exception ex) when (
                !(ex is OperationCanceledException))
            {
                Console.Error.WriteLine(
                    "リマインダーで問題が起きました: " +
                    ex.Message);
            }
        });
    }

    // 💡 アクションをDiscordへ反映する
    private async Task ExecuteActionsAsync(List<Value> actions,
        EventContext context)
    {
        foreach (Value action in actions)
        {
            string kind = Util.StrField(action, "kind");
            try
            {
                switch (kind)
                {
                    case "log":
                        Console.WriteLine(
                            Util.StrField(action, "text"));
                        break;
                    case "show_modal":
                        await ShowModalAsync(action, context);
                        break;
                    case "reply":
                    case "followup":
                        await ReplyAsync(action, context);
                        break;
                    case "update":
                        await UpdateAsync(action, context);
                        break;
                    case "defer":
                        await DeferAsync(action, context);
                        break;
                    case "send":
                        await SendAsync(action, context);
                        break;
                    case "edit_message":
                        await EditMessageAsync(action, context);
                        break;
                    case "typing":
                        await TypingAsync(action, context);
                        break;
                    case "disable_components":
                        await DisableComponentsAsync(context);
                        break;
                    case "remind":
                        // 💡 予約はArmRemindersで仕掛ける
                        break;
                    case "action":
                    case "host_call":
                        // 💡 実接続ではホスト経由で実行済みのはず
                        Console.Error.WriteLine(
                            "未実行のアクションです: " + kind);
                        break;
                    default:
                        Console.Error.WriteLine(
                            "対応していないアクションです: " +
                            kind);
                        break;
                }
            }
            catch (SabaException ex)
            {
                Console.Error.WriteLine(
                    "Discordへの送信に失敗しました（" + kind +
                    "）: " + ex.Message);
            }
            catch (Exception ex) when (
                ex is HttpRequestException ||
                ex is TaskCanceledException)
            {
                Console.Error.WriteLine(
                    "Discordへの送信に失敗しました（" + kind +
                    "）: ネットワークを確認してください。");
            }
        }
    }

    // 💡 reply / followupを送る
    private async Task ReplyAsync(Value action,
        EventContext context)
    {
        JsonObject payload = DiscordMessageJson(action, context);
        if (Util.BoolField(action, "ephemeral"))
        {
            // 💡 ephemeralはsilentの通知抑制とビットORで合成する
            AddFlags(payload, 64);
        }
        InteractionInfo? interaction = context.Interaction;
        if (interaction != null)
        {
            if (!interaction.Replied && !interaction.Deferred)
            {
                await InteractionCallbackMessageAsync(context, 4,
                    action, payload);
                interaction.Replied = true;
            }
            else
            {
                await RestMessageAsync(HttpMethod.Post,
                    "/webhooks/" + _applicationId + "/" +
                    interaction.Token, action, context, payload,
                    "返信の送信");
                interaction.Replied = true;
            }
            return;
        }
        if (context.ChannelId != null)
        {
            if (context.MessageId != null &&
                payload["message_reference"] == null)
            {
                payload["message_reference"] = new JsonObject
                {
                    ["message_id"] = context.MessageId,
                    ["fail_if_not_exists"] = false,
                };
            }
            // 💡 チャンネル送信ではephemeralだけ外しsilentは残す
            RemoveFlags(payload, 64);
            await RestMessageAsync(HttpMethod.Post,
                "/channels/" + context.ChannelId + "/messages",
                action, context, payload, "返信の送信");
            return;
        }
        string text = Util.StrField(action, "text");
        if (text.Length > 0)
        {
            Console.WriteLine(text);
        }
    }

    // 💡 update（部品のメッセージ更新）を送る
    private async Task UpdateAsync(Value action,
        EventContext context)
    {
        JsonObject payload = DiscordMessageJson(action, context);
        // 🔕 更新は編集なので通知抑制フラグは付けない
        RemoveFlags(payload, 4096);
        if (Util.Field(action, "layout") != null ||
            Util.Field(Util.Field(action, "payload"),
                "layout") != null)
        {
            // 💡 Components V2はcontent / embedsと併用できない
            payload["content"] = null;
            payload["embeds"] = new JsonArray();
        }
        InteractionInfo? interaction = context.Interaction;
        if (interaction == null)
        {
            string text = Util.StrField(action, "text");
            if (text.Length > 0)
            {
                Console.WriteLine(text);
            }
            return;
        }
        if (!interaction.Replied && !interaction.Deferred)
        {
            await InteractionCallbackMessageAsync(context, 7,
                action, payload);
            interaction.Replied = true;
            interaction.OriginalEdited = true;
        }
        else
        {
            await RestMessageAsync(new HttpMethod("PATCH"),
                "/webhooks/" + _applicationId + "/" +
                interaction.Token + "/messages/@original",
                action, context, payload, "メッセージの更新");
            interaction.OriginalEdited = true;
        }
    }

    // 💡 defer（考え中表示）を送る
    private async Task DeferAsync(Value action,
        EventContext context)
    {
        InteractionInfo? interaction = context.Interaction;
        if (interaction == null || interaction.Replied ||
            interaction.Deferred)
        {
            return;
        }
        JsonObject data = new JsonObject();
        if (Util.BoolField(action, "ephemeral"))
        {
            data["flags"] = 64;
        }
        await InteractionCallbackAsync(context, 5, data);
        interaction.Deferred = true;
    }

    // 💡 send（チャンネルへ送信）を送る
    private async Task SendAsync(Value action,
        EventContext context)
    {
        string channel = Util.StrField(action, "channel");
        string? channelId = IsSnowflake(channel)
            ? channel
            : context.ChannelId;
        if (channelId == null)
        {
            Console.Error.WriteLine(
                "送信先チャンネルIDが分からないため" +
                "送れませんでした: " + channel);
            return;
        }
        JsonObject payload = DiscordMessageJson(action, context);
        await RestMessageAsync(HttpMethod.Post,
            "/channels/" + channelId + "/messages", action,
            context, payload, "メッセージの送信");
    }

    // 💡 edit_messageを送る
    private async Task EditMessageAsync(Value action,
        EventContext context)
    {
        string target = Util.StrField(action, "target");
        if (!IsSnowflake(target) || context.ChannelId == null)
        {
            Console.Error.WriteLine(
                "編集対象のメッセージIDかチャンネルが" +
                "分からないため編集できませんでした: " + target);
            return;
        }
        JsonObject payload = DiscordMessageJson(action, context);
        // 🔕 編集では通知抑制フラグは付けない
        RemoveFlags(payload, 4096);
        if (Util.Field(action, "layout") != null ||
            Util.Field(Util.Field(action, "payload"),
                "layout") != null)
        {
            payload["content"] = null;
            payload["embeds"] = new JsonArray();
        }
        await RestMessageAsync(new HttpMethod("PATCH"),
            "/channels/" + context.ChannelId + "/messages/" +
            target, action, context, payload,
            "メッセージの編集");
    }

    // 💡 typing（入力中表示）を送る
    private async Task TypingAsync(Value action,
        EventContext context)
    {
        Value? channel = Util.Field(action, "channel");
        string channelText = channel == null ||
            channel.Kind == ValueKind.Null
            ? ""
            : Util.ToText(channel);
        string? channelId = IsSnowflake(channelText)
            ? channelText
            : context.ChannelId;
        if (channelId == null)
        {
            return;
        }
        await RestAsync(HttpMethod.Post,
            "/channels/" + channelId + "/typing", null,
            "入力中表示");
    }

    // 💡 部品を無効化する
    private async Task DisableComponentsAsync(
        EventContext context)
    {
        JsonObject payload = new JsonObject
        {
            ["components"] = new JsonArray(),
        };
        InteractionInfo? interaction = context.Interaction;
        if (interaction != null &&
            (interaction.Replied || interaction.Deferred))
        {
            await RestAsync(new HttpMethod("PATCH"),
                "/webhooks/" + _applicationId + "/" +
                interaction.Token + "/messages/@original",
                payload, "部品の無効化");
        }
        else if (interaction != null)
        {
            await InteractionCallbackAsync(context, 7, payload);
            interaction.Replied = true;
        }
    }

    // 💡 モーダルを表示する
    private async Task ShowModalAsync(Value action,
        EventContext context)
    {
        if (context.Interaction == null)
        {
            Console.Error.WriteLine(
                "モーダルはinteractionの応答としてだけ" +
                "表示できます。");
            return;
        }
        JsonArray rows = new JsonArray();
        Value? defaults = Util.Field(action, "defaults");
        foreach (Value field in Util.ArrField(action, "fields"))
        {
            string fieldName = Util.StrField(field, "name");
            JsonObject input = new JsonObject
            {
                ["type"] = 4,
                ["custom_id"] = fieldName,
                ["label"] = Truncate(
                    Util.StrField(field, "label", fieldName), 45),
                ["style"] = Util.StrField(field, "style") ==
                    "paragraph" ? 2 : 1,
                ["required"] = Util.BoolField(field, "required"),
            };
            string placeholder =
                Util.StrField(field, "placeholder");
            if (placeholder.Length > 0)
            {
                input["placeholder"] = Truncate(placeholder, 100);
            }
            Value? preset = Util.Field(defaults, fieldName);
            string presetText = preset != null &&
                preset.Kind != ValueKind.Null
                ? Util.ToText(preset)
                : Util.StrField(field, "default");
            if (presetText.Length > 0)
            {
                input["value"] = Truncate(presetText, 4000);
            }
            double? minLength = NumberField(field, "min_length");
            double? maxLength = NumberField(field, "max_length");
            if (minLength != null)
            {
                input["min_length"] = (int)minLength.Value;
            }
            if (maxLength != null)
            {
                input["max_length"] = (int)maxLength.Value;
            }
            rows.Add(new JsonObject
            {
                ["type"] = 1,
                ["components"] = new JsonArray { input },
            });
        }
        JsonObject data = new JsonObject
        {
            ["custom_id"] = Util.StrField(action, "modal"),
            ["title"] = Truncate(
                Util.StrField(action, "title",
                    Util.StrField(action, "modal")), 45),
            ["components"] = rows,
        };
        await InteractionCallbackAsync(context, 9, data);
        context.Interaction.Replied = true;
    }

    // 💡 interactionへ応答する
    private async Task InteractionCallbackAsync(
        EventContext context, int type, JsonObject data)
    {
        InteractionInfo interaction = context.Interaction!;
        JsonObject body = new JsonObject
        {
            ["type"] = type,
            ["data"] = data,
        };
        await RestAsync(HttpMethod.Post,
            "/interactions/" + interaction.Id + "/" +
            interaction.Token + "/callback", body,
            "interactionへの応答");
    }

    // 💡 アクションをDiscordのメッセージJSONへ変える
    private JsonObject DiscordMessageJson(Value action,
        EventContext context)
    {
        Value? payload = Util.Field(action, "payload");
        Value? layout = Util.Field(action, "layout") ??
            Util.Field(payload, "layout");
        string content = layout != null
            ? ""
            : Util.StrField(action, "text");
        List<Value> embeds = Util.ArrField(action, "embeds");
        // 💡 pagesは最初のページ表示まで（落ちない形）
        List<Value> pages = Util.ArrField(action, "pages");
        if (layout == null && pages.Count > 0 &&
            content.Length == 0 &&
            embeds.Count == 0)
        {
            Value first = pages[0];
            Value? pageContent = Util.Field(first, "content");
            if (pageContent != null &&
                pageContent.Kind == ValueKind.Text)
            {
                content = pageContent.Text;
            }
            embeds = Util.ArrField(first, "embeds");
        }
        List<string> mediaUrls = new List<string>();
        foreach (Value media in layout != null
            ? new List<Value>()
            : Util.ArrField(payload, "media_urls"))
        {
            if (media.Kind == ValueKind.List &&
                media.Items.Count >= 2)
            {
                mediaUrls.Add(Util.ToText(media.Items[1]));
            }
        }
        if (mediaUrls.Count > 0)
        {
            content = content.Length > 0
                ? content + "\n" + string.Join("\n", mediaUrls)
                : string.Join("\n", mediaUrls);
        }
        JsonObject message = new JsonObject();
        JsonArray embedArray = new JsonArray();
        foreach (Value embed in layout != null
            ? new List<Value>()
            : embeds)
        {
            embedArray.Add(EmbedJson(embed));
        }
        JsonArray components = layout != null
            ? LayoutComponentsJson(layout)
            : ComponentsJson(action);
        Value? poll = Util.Field(action, "poll");
        JsonObject? pollJson = poll != null &&
            poll.Kind == ValueKind.Record
            ? PollJson(poll)
            : null;
        JsonArray stickerIds = new JsonArray();
        foreach (Value sticker in Util.ArrField(payload,
            "stickers"))
        {
            string stickerId = sticker.Kind == ValueKind.Record
                ? Util.ToText(sticker.Get("id"))
                : Util.ToText(sticker);
            if (IsSnowflake(stickerId))
            {
                stickerIds.Add(stickerId);
            }
        }
        bool hasAttachments =
            Util.ArrField(payload, "attachments").Count > 0;
        if (content.Length == 0 && embedArray.Count == 0 &&
            components.Count == 0 && pollJson == null &&
            stickerIds.Count == 0 && !hasAttachments)
        {
            content = "（内容がありません）";
        }
        if (Util.BoolField(payload, "clear_attachments"))
        {
            message["attachments"] = new JsonArray();
        }
        if (content.Length > 0)
        {
            message["content"] = Truncate(content, 2000);
        }
        if (embedArray.Count > 0)
        {
            message["embeds"] = embedArray;
        }
        if (components.Count > 0)
        {
            message["components"] = components;
        }
        if (pollJson != null)
        {
            message["poll"] = pollJson;
        }
        if (stickerIds.Count > 0)
        {
            message["sticker_ids"] = stickerIds;
        }
        Value? reference = Util.Field(payload, "reference");
        string referenceId = reference == null
            ? ""
            : reference.Kind == ValueKind.Record
                ? Util.ToText(reference.Get("id"))
                : Util.ToText(reference);
        if (IsSnowflake(referenceId))
        {
            JsonObject referenceJson = new JsonObject
            {
                ["message_id"] = referenceId,
                ["fail_if_not_exists"] = false,
            };
            if (context.ChannelId != null)
            {
                referenceJson["channel_id"] = context.ChannelId;
            }
            if (context.GuildId != null)
            {
                referenceJson["guild_id"] = context.GuildId;
            }
            message["message_reference"] = referenceJson;
        }
        message["allowed_mentions"] =
            AllowedMentionsJson(payload);
        // 🔕 silent送信は通知抑制フラグを立てる（編集時は外す）
        if (Util.BoolField(payload, "silent"))
        {
            AddFlags(message, 4096);
        }
        if (layout != null)
        {
            // 💡 Components V2（IS_COMPONENTS_V2）
            AddFlags(message, 32768);
        }
        return message;
    }

    // 💡 flagsへビットを足す（ephemeral等と合成する）
    private static void AddFlags(JsonObject payload, int flags)
    {
        int current = payload["flags"]?.GetValue<int>() ?? 0;
        payload["flags"] = current | flags;
    }

    // 💡 flagsからビットを外す（0になれば項目自体を消す）
    private static void RemoveFlags(JsonObject payload, int flags)
    {
        int current = payload["flags"]?.GetValue<int>() ?? 0;
        int next = current & ~flags;
        if (next == 0)
        {
            payload.Remove("flags");
        }
        else
        {
            payload["flags"] = next;
        }
    }

    // 💡 メンション許可を組み立てる（既定は全て無効）
    private static JsonObject AllowedMentionsJson(Value? payload)
    {
        JsonArray parse = new JsonArray();
        bool repliedUser = false;
        foreach (Value item in Util.ArrField(payload,
            "allow_mentions"))
        {
            string name = Util.ToText(item);
            if (name == "everyone" || name == "users" ||
                name == "roles")
            {
                parse.Add(name);
            }
            else if (name == "replied_user")
            {
                repliedUser = true;
            }
        }
        JsonObject allowed = new JsonObject
        {
            ["parse"] = parse,
            ["replied_user"] = repliedUser,
        };
        // 💡 個別許可の対象はユーザーとして明示する
        JsonArray users = new JsonArray();
        bool parseUsers = false;
        foreach (JsonNode? node in parse)
        {
            if (node != null && node.GetValue<string>() == "users")
            {
                parseUsers = true;
            }
        }
        if (!parseUsers)
        {
            foreach (Value target in Util.ArrField(payload,
                "allow_targets"))
            {
                string id = target.Kind == ValueKind.Record
                    ? Util.ToText(target.Get("id"))
                    : Util.ToText(target);
                if (IsSnowflake(id) && users.Count < 100)
                {
                    users.Add(id);
                }
            }
            if (users.Count > 0)
            {
                allowed["users"] = users;
            }
        }
        return allowed;
    }

    // 💡 EmbedをJSONへ変える
    private static JsonObject EmbedJson(Value embed)
    {
        JsonObject result = new JsonObject();
        string title = Util.StrField(embed, "title");
        if (title.Length > 0)
        {
            result["title"] = Truncate(title, 256);
        }
        string description = Util.StrField(embed, "description");
        if (description.Length > 0)
        {
            result["description"] = Truncate(description, 4096);
        }
        string url = Util.StrField(embed, "url");
        if (url.Length > 0)
        {
            result["url"] = url;
        }
        Value? color = Util.Field(embed, "color");
        int? colorValue = ParseColor(color);
        if (colorValue != null)
        {
            result["color"] = colorValue.Value;
        }
        string author = Util.StrField(embed, "author");
        if (author.Length > 0)
        {
            JsonObject authorJson = new JsonObject
            {
                ["name"] = Truncate(author, 256),
            };
            string authorUrl = Util.StrField(embed, "author_url");
            string authorIcon =
                Util.StrField(embed, "author_icon");
            if (authorUrl.Length > 0)
            {
                authorJson["url"] = authorUrl;
            }
            if (authorIcon.Length > 0)
            {
                authorJson["icon_url"] = authorIcon;
            }
            result["author"] = authorJson;
        }
        string thumbnail = Util.StrField(embed, "thumbnail");
        if (thumbnail.Length > 0)
        {
            result["thumbnail"] = new JsonObject
            {
                ["url"] = thumbnail,
            };
        }
        string image = Util.StrField(embed, "image");
        if (image.Length > 0)
        {
            result["image"] = new JsonObject
            {
                ["url"] = image,
            };
        }
        string footer = Util.StrField(embed, "footer");
        if (footer.Length > 0)
        {
            JsonObject footerJson = new JsonObject
            {
                ["text"] = Truncate(footer, 2048),
            };
            string footerIcon =
                Util.StrField(embed, "footer_icon");
            if (footerIcon.Length > 0)
            {
                footerJson["icon_url"] = footerIcon;
            }
            result["footer"] = footerJson;
        }
        Value? timestamp = Util.Field(embed, "timestamp");
        if (timestamp != null &&
            timestamp.Kind != ValueKind.Null &&
            Util.Truthy(timestamp))
        {
            result["timestamp"] = timestamp.Kind == ValueKind.Text &&
                timestamp.Text.Length > 4
                ? timestamp.Text
                : DateTimeOffset.UtcNow.ToString(
                    "yyyy-MM-dd'T'HH:mm:ss.fff'Z'",
                    CultureInfo.InvariantCulture);
        }
        JsonArray fields = new JsonArray();
        foreach (Value field in Util.ArrField(embed, "fields"))
        {
            if (fields.Count >= 25)
            {
                break;
            }
            fields.Add(new JsonObject
            {
                ["name"] = Truncate(
                    Util.StrField(field, "name"), 256),
                ["value"] = Truncate(
                    Util.StrField(field, "value"), 1024),
                ["inline"] = Util.BoolField(field, "inline"),
            });
        }
        if (fields.Count > 0)
        {
            result["fields"] = fields;
        }
        return result;
    }

    // 💡 色指定を数値へ変える
    private static int? ParseColor(Value? color)
    {
        if (color == null || color.Kind == ValueKind.Null)
        {
            return null;
        }
        if (color.Kind == ValueKind.Number)
        {
            return (int)color.Number;
        }
        string text = Util.ToText(color).Trim();
        Dictionary<string, int> names =
            new Dictionary<string, int>
            {
                { "blurple", 0x5865F2 },
                { "green", 0x57F287 },
                { "yellow", 0xFEE75C },
                { "fuchsia", 0xEB459E },
                { "red", 0xED4245 },
                { "white", 0xFFFFFF },
                { "black", 0x000000 },
            };
        int named;
        if (names.TryGetValue(text.ToLowerInvariant(), out named))
        {
            return named;
        }
        string hex = text.StartsWith("#", StringComparison.Ordinal)
            ? text.Substring(1)
            : text.StartsWith("0x", StringComparison.Ordinal)
                ? text.Substring(2)
                : text;
        int parsed;
        return int.TryParse(hex, NumberStyles.HexNumber,
            CultureInfo.InvariantCulture, out parsed)
            ? parsed
            : (int?)null;
    }

    // 💡 Components V2レイアウトをDiscordのcomponents JSONにする
    // 💡 種別番号: section 9 / text 10 / thumbnail 11 /
    // 💡 gallery 12 / separator 14 / container 17
    private static JsonArray LayoutComponentsJson(Value layout)
    {
        JsonArray result = new JsonArray();
        foreach (Value item in Util.ArrField(layout, "items"))
        {
            result.Add(LayoutItemJson(item));
        }
        return result;
    }

    private static JsonObject LayoutItemJson(Value item)
    {
        string kind = Util.StrField(item, "kind");
        if (kind == "container")
        {
            JsonArray children = new JsonArray();
            foreach (Value child in Util.ArrField(item, "children"))
            {
                children.Add(LayoutItemJson(child));
            }
            JsonObject result = new JsonObject
            {
                ["type"] = 17,
                ["components"] = children,
                ["spoiler"] = Util.BoolField(item, "spoiler"),
            };
            Value? color = Util.Field(item, "color");
            if (color != null && color.Kind == ValueKind.Number)
            {
                result["accent_color"] = (int)color.Number;
            }
            return result;
        }
        if (kind == "text")
        {
            return new JsonObject
            {
                ["type"] = 10,
                ["content"] = Util.ToText(
                    Util.Field(item, "content")),
            };
        }
        if (kind == "separator")
        {
            Value? visible = Util.Field(item, "visible");
            return new JsonObject
            {
                ["type"] = 14,
                ["divider"] = visible == null ||
                    visible.Kind != ValueKind.Bool || visible.Bool,
                ["spacing"] =
                    Util.StrField(item, "spacing") == "large"
                        ? 2
                        : 1,
            };
        }
        if (kind == "section")
        {
            JsonArray children = new JsonArray();
            foreach (Value child in Util.ArrField(item, "children"))
            {
                children.Add(LayoutItemJson(child));
            }
            Value? accessory = Util.Field(item, "accessory");
            JsonObject accessoryJson =
                accessory != null &&
                Util.StrField(accessory, "kind") == "button"
                    ? ButtonJson(accessory)
                    : accessory != null
                        ? LayoutItemJson(accessory)
                        : new JsonObject();
            return new JsonObject
            {
                ["type"] = 9,
                ["components"] = children,
                ["accessory"] = accessoryJson,
            };
        }
        if (kind == "thumbnail")
        {
            JsonObject result = new JsonObject
            {
                ["type"] = 11,
                ["media"] = new JsonObject
                {
                    ["url"] = Util.ToText(
                        Util.Field(item, "url")),
                },
                ["spoiler"] = Util.BoolField(item, "spoiler"),
            };
            Value? description = Util.Field(item, "description");
            if (description != null &&
                description.Kind != ValueKind.Null)
            {
                result["description"] = Util.ToText(description);
            }
            return result;
        }
        if (kind == "gallery")
        {
            JsonArray items = new JsonArray();
            foreach (Value image in Util.ArrField(item, "children"))
            {
                JsonObject entry = new JsonObject
                {
                    ["media"] = new JsonObject
                    {
                        ["url"] = Util.ToText(
                            Util.Field(image, "url")),
                    },
                    ["spoiler"] =
                        Util.BoolField(image, "spoiler"),
                };
                Value? description =
                    Util.Field(image, "description");
                if (description != null &&
                    description.Kind != ValueKind.Null)
                {
                    entry["description"] =
                        Util.ToText(description);
                }
                items.Add(entry);
            }
            return new JsonObject
            {
                ["type"] = 12,
                ["items"] = items,
            };
        }
        if (kind == "action_row")
        {
            JsonArray components = new JsonArray();
            foreach (Value button in Util.ArrField(item, "buttons"))
            {
                components.Add(ButtonJson(button));
            }
            foreach (Value select in Util.ArrField(item, "selects"))
            {
                components.Add(SelectJson(select));
            }
            return new JsonObject
            {
                ["type"] = 1,
                ["components"] = components,
            };
        }
        throw new SabaException(
            "知らない layout 部品 " + kind + " です。");
    }

    // 💡 ボタン・選択メニューを部品JSONへ変える
    private static JsonArray ComponentsJson(Value action)
    {
        JsonArray rows = new JsonArray();
        List<Value> buttons = Util.ArrField(action, "buttons");
        for (int i = 0; i < buttons.Count && rows.Count < 5;
            i += 5)
        {
            JsonArray row = new JsonArray();
            for (int j = i; j < Math.Min(i + 5, buttons.Count);
                j++)
            {
                row.Add(ButtonJson(buttons[j]));
            }
            rows.Add(new JsonObject
            {
                ["type"] = 1,
                ["components"] = row,
            });
        }
        foreach (Value select in Util.ArrField(action, "selects"))
        {
            if (rows.Count >= 5)
            {
                Console.Error.WriteLine(
                    "部品が多すぎるため5行までに切り詰めました。");
                break;
            }
            rows.Add(new JsonObject
            {
                ["type"] = 1,
                ["components"] = new JsonArray
                {
                    SelectJson(select),
                },
            });
        }
        return rows;
    }

    // 💡 ボタンをJSONへ変える
    private static JsonObject ButtonJson(Value button)
    {
        string style = Util.StrField(button, "style", "primary");
        int styleNumber = style == "secondary"
            ? 2
            : style == "success"
                ? 3
                : style == "danger"
                    ? 4
                    : style == "link" ? 5 : 1;
        JsonObject result = new JsonObject
        {
            ["type"] = 2,
            ["style"] = styleNumber,
            ["label"] = Truncate(Util.StrField(button, "label"),
                80),
            ["disabled"] = Util.BoolField(button, "disabled"),
        };
        Value? url = Util.Field(button, "url");
        if (styleNumber == 5 && url != null &&
            url.Kind != ValueKind.Null)
        {
            result["url"] = Util.ToText(url);
        }
        else
        {
            result["custom_id"] = Truncate(
                Util.StrField(button, "id"), 100);
        }
        JsonObject? emoji = EmojiJson(Util.Field(button, "emoji"));
        if (emoji != null)
        {
            result["emoji"] = emoji;
        }
        return result;
    }

    // 💡 選択メニューをJSONへ変える
    private static JsonObject SelectJson(Value select)
    {
        string kind = Util.StrField(select, "select_kind");
        if (kind.Length == 0)
        {
            kind = Util.StrField(select, "kind", "string");
        }
        int type = kind == "user"
            ? 5
            : kind == "role"
                ? 6
                : kind == "mentionable"
                    ? 7
                    : kind == "channel" ? 8 : 3;
        JsonObject result = new JsonObject
        {
            ["type"] = type,
            ["custom_id"] = Truncate(Util.StrField(select, "id"),
                100),
            ["min_values"] = ClampInt(
                NumberField(select, "min_values") ?? 1, 0, 25),
            ["max_values"] = ClampInt(
                NumberField(select, "max_values") ?? 1, 1, 25),
            ["disabled"] = Util.BoolField(select, "disabled"),
        };
        Value? placeholder = Util.Field(select, "placeholder");
        if (placeholder != null &&
            placeholder.Kind == ValueKind.Text &&
            placeholder.Text.Length > 0)
        {
            result["placeholder"] = Truncate(placeholder.Text,
                150);
        }
        if (type == 3)
        {
            JsonArray options = new JsonArray();
            foreach (Value option in Util.ArrField(select,
                "options"))
            {
                if (options.Count >= 25)
                {
                    break;
                }
                JsonObject entry = new JsonObject
                {
                    ["label"] = Truncate(Util.ToText(
                        Util.Field(option, "label")), 100),
                    ["value"] = Truncate(Util.ToText(
                        Util.Field(option, "value")), 100),
                    ["default"] = Util.BoolField(option,
                        "default"),
                };
                Value? description =
                    Util.Field(option, "description");
                if (description != null &&
                    description.Kind == ValueKind.Text &&
                    description.Text.Length > 0)
                {
                    entry["description"] =
                        Truncate(description.Text, 100);
                }
                JsonObject? emoji =
                    EmojiJson(Util.Field(option, "emoji"));
                if (emoji != null)
                {
                    entry["emoji"] = emoji;
                }
                options.Add(entry);
            }
            result["options"] = options;
        }
        if (type == 8)
        {
            JsonArray channelTypes = new JsonArray();
            foreach (Value channelType in Util.ArrField(select,
                "channel_types"))
            {
                int? mapped = ChannelTypeNumber(
                    Util.ToText(channelType));
                if (mapped != null)
                {
                    channelTypes.Add(mapped.Value);
                }
            }
            if (channelTypes.Count > 0)
            {
                result["channel_types"] = channelTypes;
            }
        }
        Value? defaultValue =
            Util.Field(select, "default_values") ??
            Util.Field(select, "default");
        if (type != 3 && defaultValue != null &&
            defaultValue.Kind != ValueKind.Null)
        {
            JsonArray defaults = new JsonArray();
            List<Value> defaultItems =
                defaultValue.Kind == ValueKind.List
                    ? defaultValue.Items
                    : new List<Value> { defaultValue };
            string defaultType = type == 6
                ? "role"
                : type == 8 ? "channel" : "user";
            foreach (Value item in defaultItems)
            {
                string id = item.Kind == ValueKind.Record
                    ? Util.ToText(item.Get("id"))
                    : Util.ToText(item);
                if (IsSnowflake(id))
                {
                    defaults.Add(new JsonObject
                    {
                        ["id"] = id,
                        ["type"] = defaultType,
                    });
                }
            }
            if (defaults.Count > 0)
            {
                result["default_values"] = defaults;
            }
        }
        return result;
    }

    // 💡 チャンネル種別名を数値へ変える
    private static int? ChannelTypeNumber(string name)
    {
        Dictionary<string, int> map = new Dictionary<string, int>
        {
            { "text", 0 },
            { "dm", 1 },
            { "voice", 2 },
            { "category", 4 },
            { "news", 5 },
            { "announcement", 5 },
            { "thread", 11 },
            { "public_thread", 11 },
            { "private_thread", 12 },
            { "stage", 13 },
            { "forum", 15 },
            { "media", 16 },
        };
        int value;
        return map.TryGetValue(name, out value) ? value : (int?)null;
    }

    // 💡 投票をJSONへ変える
    private static JsonObject PollJson(Value poll)
    {
        JsonArray answers = new JsonArray();
        foreach (Value answer in Util.ArrField(poll, "answers"))
        {
            if (answers.Count >= 10)
            {
                break;
            }
            JsonObject media = new JsonObject
            {
                ["text"] = Truncate(
                    Util.StrField(answer, "text"), 55),
            };
            JsonObject? emoji =
                EmojiJson(Util.Field(answer, "emoji"));
            if (emoji != null)
            {
                media["emoji"] = emoji;
            }
            answers.Add(new JsonObject
            {
                ["poll_media"] = media,
            });
        }
        double duration =
            NumberField(poll, "duration_hours") ?? 24;
        return new JsonObject
        {
            ["question"] = new JsonObject
            {
                ["text"] = Truncate(
                    Util.StrField(poll, "question"), 300),
            },
            ["answers"] = answers,
            ["duration"] = ClampInt(duration, 1, 768),
            ["allow_multiselect"] =
                Util.BoolField(poll, "multiple"),
            ["layout_type"] = 1,
        };
    }

    // 💡 絵文字をJSONへ変える
    private static JsonObject? EmojiJson(Value? emoji)
    {
        if (emoji == null || emoji.Kind == ValueKind.Null)
        {
            return null;
        }
        if (emoji.Kind == ValueKind.Record)
        {
            JsonObject result = new JsonObject();
            string id = Util.ToText(emoji.Get("id"));
            string name = Util.ToText(emoji.Get("name"));
            if (IsSnowflake(id))
            {
                result["id"] = id;
            }
            if (name.Length > 0)
            {
                result["name"] = name;
            }
            return result.Count > 0 ? result : null;
        }
        string text = Util.ToText(emoji).Trim();
        if (text.Length == 0)
        {
            return null;
        }
        // 💡 カスタム絵文字 <:名前:ID> / <a:名前:ID>
        if (text.StartsWith("<", StringComparison.Ordinal) &&
            text.EndsWith(">", StringComparison.Ordinal))
        {
            string[] parts = text
                .Substring(1, text.Length - 2).Split(':');
            if (parts.Length == 3 && IsSnowflake(parts[2]))
            {
                return new JsonObject
                {
                    ["id"] = parts[2],
                    ["name"] = parts[1],
                    ["animated"] = parts[0] == "a",
                };
            }
        }
        return new JsonObject { ["name"] = text };
    }

    // 💡 コマンドをDiscordへ登録する
    private async Task RegisterCommandsAsync()
    {
        if (_applicationId == null)
        {
            return;
        }
        Dictionary<string, JsonArray> guildCommands =
            new Dictionary<string, JsonArray>();
        JsonArray global = CommandJson(guildCommands);
        await RestAsync(HttpMethod.Put,
            "/applications/" + _applicationId + "/commands",
            global, "コマンド登録");
        foreach (KeyValuePair<string, JsonArray> pair in
            guildCommands)
        {
            await RestAsync(HttpMethod.Put,
                "/applications/" + _applicationId + "/guilds/" +
                pair.Key + "/commands", pair.Value,
                "サーバーコマンド登録");
        }
        Console.Error.WriteLine(
            "コマンドを登録しました（全体 " + global.Count +
            " 件）。");
    }

    // 💡 登録用コマンドJSONを作る
    private JsonArray CommandJson(
        Dictionary<string, JsonArray> guildCommands)
    {
        JsonArray top = new JsonArray();
        Dictionary<string, JsonObject> parents =
            new Dictionary<string, JsonObject>();
        Dictionary<string, List<string>> parentGuilds =
            new Dictionary<string, List<string>>();
        foreach (Value command in Util.ArrField(_vm.Ir,
            "commands"))
        {
            List<string> path = new List<string>();
            foreach (Value part in Util.ArrField(command, "path"))
            {
                path.Add(Util.ToText(part));
            }
            if (path.Count == 0)
            {
                path.Add(Util.StrField(command, "name"));
            }
            List<string> guildIds = new List<string>();
            foreach (Value guildId in Util.ArrField(command,
                "guild_ids"))
            {
                string id = Util.ToText(guildId);
                if (IsSnowflake(id))
                {
                    guildIds.Add(id);
                }
            }
            if (path.Count == 1)
            {
                JsonObject entry = new JsonObject
                {
                    ["name"] = path[0],
                    ["description"] = DescriptionOf(command),
                    ["options"] = OptionsJson(command),
                };
                ApplyCommandMeta(entry, command);
                AddCommandEntry(top, guildCommands, entry,
                    guildIds);
                continue;
            }
            JsonObject? parent;
            if (!parents.TryGetValue(path[0], out parent) ||
                parent == null)
            {
                Value? group = GroupDecl(path[0]);
                parent = new JsonObject
                {
                    ["name"] = path[0],
                    ["description"] = group == null
                        ? path[0]
                        : DescriptionOf(group),
                    ["options"] = new JsonArray(),
                };
                if (group != null)
                {
                    ApplyCommandMeta(parent, group);
                }
                parents[path[0]] = parent;
                parentGuilds[path[0]] = new List<string>();
                if (group != null)
                {
                    foreach (Value guildId in
                        Util.ArrField(group, "guild_ids"))
                    {
                        string id = Util.ToText(guildId);
                        if (IsSnowflake(id) &&
                            !parentGuilds[path[0]].Contains(id))
                        {
                            parentGuilds[path[0]].Add(id);
                        }
                    }
                }
            }
            // 💡 グループ宣言にguild_idsが無い旧IRでは
            // 💡 配下コマンドの和集合へ振り分ける
            if (parentGuilds[path[0]].Count == 0)
            {
                foreach (string guildId in guildIds)
                {
                    if (!parentGuilds[path[0]].Contains(guildId))
                    {
                        parentGuilds[path[0]].Add(guildId);
                    }
                }
            }
            JsonObject leaf = new JsonObject
            {
                ["name"] = path[path.Count - 1],
                ["type"] = 1,
                ["description"] = DescriptionOf(command),
                ["options"] = OptionsJson(command),
            };
            JsonArray parentOptions =
                (JsonArray)parent["options"]!;
            if (path.Count == 2)
            {
                parentOptions.Add(leaf);
            }
            else
            {
                JsonObject? subGroup = null;
                foreach (JsonNode? node in parentOptions)
                {
                    JsonObject candidate = (JsonObject)node!;
                    if (candidate["type"]!.GetValue<int>() == 2 &&
                        candidate["name"]!.GetValue<string>() ==
                            path[1])
                    {
                        subGroup = candidate;
                        break;
                    }
                }
                if (subGroup == null)
                {
                    Value? nested = FindCommandGroup(path[0],
                        path[1]);
                    subGroup = new JsonObject
                    {
                        ["name"] = path[1],
                        ["type"] = 2,
                        ["description"] = nested == null
                            ? path[1]
                            : DescriptionOf(nested),
                        ["options"] = new JsonArray(),
                    };
                    parentOptions.Add(subGroup);
                }
                ((JsonArray)subGroup["options"]!).Add(leaf);
            }
        }
        foreach (KeyValuePair<string, JsonObject> pair in parents)
        {
            AddCommandEntry(top, guildCommands, pair.Value,
                parentGuilds[pair.Key]);
        }
        foreach (Value command in Util.ArrField(_vm.Ir,
            "context_menus"))
        {
            JsonObject entry = new JsonObject
            {
                ["name"] = Util.StrField(command, "name"),
                ["type"] = Util.StrField(command, "kind") ==
                    "context_message" ? 3 : 2,
            };
            ApplyCommandMeta(entry, command);
            List<string> guildIds = new List<string>();
            foreach (Value guildId in Util.ArrField(command,
                "guild_ids"))
            {
                string id = Util.ToText(guildId);
                if (IsSnowflake(id))
                {
                    guildIds.Add(id);
                }
            }
            AddCommandEntry(top, guildCommands, entry, guildIds);
        }
        return top;
    }

    // 💡 コマンドを全体／サーバー別へ振り分ける
    private static void AddCommandEntry(JsonArray global,
        Dictionary<string, JsonArray> guildCommands,
        JsonObject entry, List<string> guildIds)
    {
        if (guildIds.Count == 0)
        {
            global.Add(entry);
            return;
        }
        foreach (string guildId in guildIds)
        {
            JsonArray? list;
            if (!guildCommands.TryGetValue(guildId, out list) ||
                list == null)
            {
                list = new JsonArray();
                guildCommands[guildId] = list;
            }
            list.Add(entry.DeepClone());
        }
    }

    // 💡 command_groupの宣言を探す（入れ子は経路で辿る）
    private Value? FindCommandGroup(params string[] path)
    {
        List<Value> groups = Util.ArrField(_vm.Ir,
            "command_groups");
        Value? found = null;
        foreach (string name in path)
        {
            found = null;
            foreach (Value group in groups)
            {
                if (Util.StrField(group, "name") == name)
                {
                    found = group;
                    break;
                }
            }
            if (found == null)
            {
                return null;
            }
            groups = Util.ArrField(found, "groups");
        }
        return found;
    }

    // 💡 旧IR向けに配下コマンドの共通制限をグループへ補う
    private Value? GroupDecl(string name)
    {
        Value? group = FindCommandGroup(name);
        Value decl = group ?? Value.NewRecord();
        if (group != null &&
            Util.Field(decl, "guild_ids") != null &&
            Util.Field(decl, "guild_ids")!.Kind ==
                ValueKind.List)
        {
            return decl;
        }
        List<Value> commands = new List<Value>();
        foreach (Value command in Util.ArrField(_vm.Ir,
            "commands"))
        {
            List<Value> path = Util.ArrField(command, "path");
            if (path.Count > 1 && Util.ToText(path[0]) == name)
            {
                commands.Add(command);
            }
        }
        if (commands.Count == 0)
        {
            return group;
        }
        foreach (string key in new string[]
            { "guild_ids", "contexts", "installs" })
        {
            Value? existing = Util.Field(decl, key);
            if (existing != null &&
                existing.Kind == ValueKind.List)
            {
                continue;
            }
            Value? first = Util.Field(commands[0], key);
            if (first == null || first.Kind != ValueKind.List)
            {
                continue;
            }
            bool same = true;
            foreach (Value command in commands)
            {
                Value? other = Util.Field(command, key);
                if (other == null ||
                    other.Kind != ValueKind.List ||
                    other.Items.Count != first.Items.Count)
                {
                    same = false;
                    break;
                }
                for (int i = 0; i < first.Items.Count; i++)
                {
                    if (Util.ToText(other.Items[i]) !=
                        Util.ToText(first.Items[i]))
                    {
                        same = false;
                    }
                }
            }
            if (same)
            {
                decl.Set(key, first);
            }
        }
        if (Util.Field(decl, "guild_only") == null)
        {
            bool all = true;
            foreach (Value command in commands)
            {
                if (!Util.BoolField(command, "guild_only"))
                {
                    all = false;
                }
            }
            if (all)
            {
                decl.Set("guild_only", Value.FromBool(true));
            }
        }
        return decl;
    }

    // 💡 コマンド説明文（空なら名前）
    private static string DescriptionOf(Value command)
    {
        string description = Util.StrField(command, "description");
        if (description.Length == 0)
        {
            description = Util.StrField(command, "name");
        }
        return Truncate(description, 100);
    }

    // 💡 コマンドの追加情報（権限・文脈・ローカライズ）
    private static void ApplyCommandMeta(JsonObject entry,
        Value command)
    {
        ulong permissions = 0;
        foreach (Value permission in Util.ArrField(command,
            "permissions"))
        {
            ulong bit;
            if (CommandRestrictions.PermissionBits.TryGetValue(
                    Util.ToText(permission), out bit))
            {
                permissions |= bit;
            }
        }
        if (Util.ArrField(command, "permissions").Count > 0)
        {
            entry["default_member_permissions"] =
                permissions.ToString(CultureInfo.InvariantCulture);
        }
        Value? contexts = Util.Field(command, "contexts");
        JsonArray contextArray = new JsonArray();
        if (contexts != null && contexts.Kind == ValueKind.List)
        {
            foreach (Value context in contexts.Items)
            {
                string name = Util.ToText(context);
                if (name == "guild")
                {
                    contextArray.Add(0);
                }
                else if (name == "bot_dm")
                {
                    contextArray.Add(1);
                }
                else if (name == "private_channel")
                {
                    contextArray.Add(2);
                }
            }
        }
        else if (Util.BoolField(command, "guild_only"))
        {
            contextArray.Add(0);
        }
        if ((contexts != null &&
                contexts.Kind == ValueKind.List) ||
            contextArray.Count > 0)
        {
            entry["contexts"] = contextArray;
        }
        Value? installs = Util.Field(command, "installs");
        if (installs != null && installs.Kind == ValueKind.List)
        {
            JsonArray installArray = new JsonArray();
            foreach (Value install in installs.Items)
            {
                string name = Util.ToText(install);
                if (name == "guild")
                {
                    installArray.Add(0);
                }
                else if (name == "user")
                {
                    installArray.Add(1);
                }
            }
            entry["integration_types"] = installArray;
        }
        AddLocalizations(entry, command, "name_localizations");
        AddLocalizations(entry, command,
            "description_localizations");
    }

    // 💡 ローカライズを写す
    private static void AddLocalizations(JsonObject entry,
        Value command, string fieldName)
    {
        Value? localizations = Util.Field(command, fieldName);
        if (localizations == null ||
            localizations.Kind != ValueKind.Record ||
            localizations.Fields.Count == 0)
        {
            return;
        }
        JsonObject result = new JsonObject();
        foreach (KeyValuePair<string, Value> field in
            localizations.Fields)
        {
            result[field.Key] = Util.ToText(field.Value);
        }
        entry[fieldName] = result;
    }

    // 💡 オプション登録JSONを作る
    private static JsonArray OptionsJson(Value command)
    {
        JsonArray options = new JsonArray();
        foreach (Value option in Util.ArrField(command, "options"))
        {
            string typeName = Util.StrField(option, "type",
                "string");
            int type = typeName == "integer"
                ? 4
                : typeName == "boolean"
                    ? 5
                    : typeName == "user" || typeName == "member"
                        ? 6
                        : typeName == "channel" ||
                            typeName.EndsWith("_channel",
                                StringComparison.Ordinal)
                            ? 7
                            : typeName == "role"
                                ? 8
                                : typeName == "mentionable"
                                    ? 9
                                    : typeName == "number"
                                        ? 10
                                        : typeName == "attachment"
                                            ? 11
                                            : 3;
            JsonObject entry = new JsonObject
            {
                ["name"] = Util.StrField(option, "name"),
                ["description"] = Truncate(
                    Util.StrField(option, "description",
                        Util.StrField(option, "name")), 100),
                ["type"] = type,
                ["required"] = Util.BoolField(option, "required"),
            };
            JsonArray choices = new JsonArray();
            foreach (Value choice in Util.ArrField(option,
                "choices"))
            {
                JsonObject choiceJson = new JsonObject
                {
                    ["name"] = Truncate(
                        Util.StrField(choice, "name"), 100),
                };
                Value? choiceValue = Util.Field(choice, "value");
                choiceJson["value"] = choiceValue == null
                    ? null
                    : Util.ToJson(choiceValue);
                choices.Add(choiceJson);
            }
            if (choices.Count > 0)
            {
                entry["choices"] = choices;
            }
            double? minimum = NumberField(option, "minimum");
            double? maximum = NumberField(option, "maximum");
            if (minimum != null)
            {
                entry["min_value"] = minimum.Value;
            }
            if (maximum != null)
            {
                entry["max_value"] = maximum.Value;
            }
            double? minLength = NumberField(option, "min_length");
            double? maxLength = NumberField(option, "max_length");
            if (minLength != null)
            {
                entry["min_length"] = (int)minLength.Value;
            }
            if (maxLength != null)
            {
                entry["max_length"] = (int)maxLength.Value;
            }
            Value? autocomplete = Util.Field(option,
                "autocomplete");
            if (autocomplete != null &&
                autocomplete.Kind != ValueKind.Null)
            {
                entry["autocomplete"] = true;
            }
            if (type == 7)
            {
                int? channelType = ChannelTypeNumber(
                    typeName.Replace("_channel", ""));
                if (channelType != null)
                {
                    entry["channel_types"] = new JsonArray
                    {
                        channelType.Value,
                    };
                }
            }
            options.Add(entry);
        }
        return options;
    }

    // 💡 REST APIを呼ぶ（429は待って再試行する）
    private async Task<JsonNode?> RestAsync(HttpMethod method,
        string path, JsonNode? body, string what)
    {
        for (int attempt = 0; attempt < 4; attempt++)
        {
            using HttpRequestMessage request =
                new HttpRequestMessage(method, ApiBase + path);
            if (body != null)
            {
                request.Content = new StringContent(
                    Util.CanonicalJsonText(body),
                    Encoding.UTF8, "application/json");
            }
            using HttpResponseMessage response =
                await _http.SendAsync(request, _shutdown.Token);
            string text = await response.Content
                .ReadAsStringAsync(_shutdown.Token);
            if (response.StatusCode ==
                (HttpStatusCode)429 && attempt < 3)
            {
                double retryAfter = 1;
                try
                {
                    JsonNode? error = JsonNode.Parse(text);
                    if (error is JsonObject errorObject &&
                        errorObject["retry_after"] != null)
                    {
                        retryAfter = errorObject["retry_after"]!
                            .GetValue<double>();
                    }
                }
                catch (JsonException)
                {
                    // 💡 既定の待ち時間で再試行する
                }
                await Task.Delay(TimeSpan.FromSeconds(
                    Math.Min(30, Math.Max(0.1, retryAfter))),
                    _shutdown.Token);
                continue;
            }
            if (!response.IsSuccessStatusCode)
            {
                string detail = "";
                try
                {
                    JsonNode? error = JsonNode.Parse(text);
                    if (error is JsonObject errorObject &&
                        errorObject["message"] != null)
                    {
                        detail = errorObject["message"]!
                            .GetValue<string>();
                    }
                }
                catch (JsonException)
                {
                    // 💡 詳細なしで知らせる
                }
                throw new SabaException(
                    what + "に失敗しました（HTTP " +
                    (int)response.StatusCode + "）" +
                    (detail.Length > 0 ? ": " + detail : "") +
                    "。");
            }
            if (text.Length == 0)
            {
                return null;
            }
            try
            {
                return JsonNode.Parse(text);
            }
            catch (JsonException)
            {
                return null;
            }
        }
        throw new SabaException(
            what + "に失敗しました（レート制限）。" +
            "しばらく待って再実行してください。");
    }

    // 💡 multipartでREST APIを呼ぶ（添付送信）
    private async Task<JsonNode?> RestMultipartAsync(
        HttpMethod method, string path, JsonObject payload,
        List<AttachmentFile> files, string what)
    {
        for (int attempt = 0; attempt < 4; attempt++)
        {
            using MultipartFormDataContent form =
                new MultipartFormDataContent();
            form.Add(new StringContent(
                Util.CanonicalJsonText(payload),
                Encoding.UTF8, "application/json"),
                "payload_json");
            for (int i = 0; i < files.Count; i++)
            {
                ByteArrayContent content =
                    new ByteArrayContent(files[i].Data);
                content.Headers.ContentType =
                    new MediaTypeHeaderValue(
                        "application/octet-stream");
                form.Add(content, "files[" + i + "]",
                    files[i].Filename);
            }
            using HttpRequestMessage request =
                new HttpRequestMessage(method, ApiBase + path);
            request.Content = form;
            using HttpResponseMessage response =
                await _http.SendAsync(request, _shutdown.Token);
            string text = await response.Content
                .ReadAsStringAsync(_shutdown.Token);
            if (response.StatusCode == (HttpStatusCode)429 &&
                attempt < 3)
            {
                await Task.Delay(TimeSpan.FromSeconds(1),
                    _shutdown.Token);
                continue;
            }
            if (!response.IsSuccessStatusCode)
            {
                throw new SabaException(what +
                    "に失敗しました（HTTP " +
                    (int)response.StatusCode + "）。");
            }
            if (text.Length == 0)
            {
                return null;
            }
            try
            {
                return JsonNode.Parse(text);
            }
            catch (JsonException)
            {
                return null;
            }
        }
        throw new SabaException(what +
            "に失敗しました（レート制限）。");
    }

    // 💡 フォーム項目付きmultipart（スタンプ作成）
    private async Task<JsonNode?> RestFormMultipartAsync(
        string path, JsonObject payload, AttachmentFile file,
        string what)
    {
        using MultipartFormDataContent form =
            new MultipartFormDataContent();
        foreach (KeyValuePair<string, JsonNode?> entry in payload)
        {
            form.Add(new StringContent(
                entry.Value?.GetValue<string>() ?? ""),
                entry.Key);
        }
        ByteArrayContent content =
            new ByteArrayContent(file.Data);
        content.Headers.ContentType = new MediaTypeHeaderValue(
            "application/octet-stream");
        form.Add(content, "file", file.Filename);
        using HttpRequestMessage request =
            new HttpRequestMessage(HttpMethod.Post,
                ApiBase + path);
        request.Content = form;
        using HttpResponseMessage response =
            await _http.SendAsync(request, _shutdown.Token);
        string text = await response.Content
            .ReadAsStringAsync(_shutdown.Token);
        if (!response.IsSuccessStatusCode)
        {
            throw new SabaException(what +
                "に失敗しました（HTTP " +
                (int)response.StatusCode + "）。");
        }
        if (text.Length == 0)
        {
            return null;
        }
        try
        {
            return JsonNode.Parse(text);
        }
        catch (JsonException)
        {
            return null;
        }
    }

    // 💡 JSONノードの文字列項目を読む
    private static string NodeText(JsonNode? node, string name)
    {
        if (node is JsonObject obj && obj[name] != null)
        {
            try
            {
                return obj[name]!.GetValue<string>();
            }
            catch (InvalidOperationException)
            {
                return "";
            }
        }
        return "";
    }

    // 💡 受信した埋め込みを送信時と同じ名前の平らなレコードにする
    private static Value EmbedRecord(JsonElement embed)
    {
        Value record = Value.NewRecord();
        int? color = GetInt(embed, "color");
        JsonElement footer;
        JsonElement author;
        JsonElement thumbnail;
        JsonElement image;
        JsonElement video;
        JsonElement provider;
        embed.TryGetProperty("footer", out footer);
        embed.TryGetProperty("author", out author);
        embed.TryGetProperty("thumbnail", out thumbnail);
        embed.TryGetProperty("image", out image);
        embed.TryGetProperty("video", out video);
        embed.TryGetProperty("provider", out provider);
        Value fields = Value.NewList();
        JsonElement rawFields;
        if (embed.TryGetProperty("fields", out rawFields) &&
            rawFields.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement item in rawFields.EnumerateArray())
            {
                Value field = Value.NewRecord();
                field.Set("name",
                    Value.FromText(GetText(item, "name")));
                field.Set("value",
                    Value.FromText(GetText(item, "value")));
                field.Set("inline",
                    Value.FromBool(GetBool(item, "inline")));
                fields.Items.Add(field);
            }
        }
        record.Set("title", Value.FromText(GetText(embed, "title")));
        record.Set("description",
            Value.FromText(GetText(embed, "description")));
        record.Set("url", Value.FromText(GetText(embed, "url")));
        record.Set("type", Value.FromText(GetText(embed, "type")));
        record.Set("color", Value.FromText(color == null
            ? "" : "#" + (color.Value & 0xffffff).ToString("X6")));
        record.Set("timestamp",
            Value.FromText(GetText(embed, "timestamp")));
        record.Set("footer",
            Value.FromText(GetText(footer, "text")));
        record.Set("footer_icon",
            Value.FromText(GetText(footer, "icon_url")));
        record.Set("author",
            Value.FromText(GetText(author, "name")));
        record.Set("author_url",
            Value.FromText(GetText(author, "url")));
        record.Set("author_icon",
            Value.FromText(GetText(author, "icon_url")));
        record.Set("thumbnail",
            Value.FromText(GetText(thumbnail, "url")));
        record.Set("thumbnail_width", Value.FromNumber(
            GetInt(thumbnail, "width") ?? 0));
        record.Set("thumbnail_height", Value.FromNumber(
            GetInt(thumbnail, "height") ?? 0));
        record.Set("image", Value.FromText(GetText(image, "url")));
        record.Set("image_width",
            Value.FromNumber(GetInt(image, "width") ?? 0));
        record.Set("image_height",
            Value.FromNumber(GetInt(image, "height") ?? 0));
        record.Set("video", Value.FromText(GetText(video, "url")));
        record.Set("provider",
            Value.FromText(GetText(provider, "name")));
        record.Set("provider_url",
            Value.FromText(GetText(provider, "url")));
        record.Set("fields", fields);
        record.Set("field_count",
            Value.FromNumber(fields.Items.Count));
        return record;
    }

    // 💡 メッセージの埋め込み一覧をレコードのリストにする
    private static Value EmbedList(JsonElement message)
    {
        Value embeds = Value.NewList();
        JsonElement raw;
        if (message.ValueKind == JsonValueKind.Object &&
            message.TryGetProperty("embeds", out raw) &&
            raw.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement embed in raw.EnumerateArray())
            {
                embeds.Items.Add(EmbedRecord(embed));
            }
        }
        return embeds;
    }

    // 💡 JSON要素の文字列項目を読む
    private static string GetText(JsonElement element, string name)
    {
        JsonElement value;
        return element.ValueKind == JsonValueKind.Object &&
            element.TryGetProperty(name, out value) &&
            value.ValueKind == JsonValueKind.String
            ? value.GetString() ?? ""
            : "";
    }

    // 💡 JSON要素の整数項目を読む
    private static int? GetInt(JsonElement element, string name)
    {
        JsonElement value;
        int result;
        return element.ValueKind == JsonValueKind.Object &&
            element.TryGetProperty(name, out value) &&
            value.TryGetInt32(out result)
            ? result
            : (int?)null;
    }

    // 💡 JSON要素の大きな整数項目を読む
    private static long? GetLong(JsonElement element, string name)
    {
        JsonElement value;
        long result;
        return element.ValueKind == JsonValueKind.Object &&
            element.TryGetProperty(name, out value) &&
            value.ValueKind == JsonValueKind.Number &&
            value.TryGetInt64(out result)
            ? result
            : (long?)null;
    }

    // 💡 JSON要素の真偽値項目を読む
    private static bool GetBool(JsonElement element, string name)
    {
        JsonElement value;
        return element.ValueKind == JsonValueKind.Object &&
            element.TryGetProperty(name, out value) &&
            value.ValueKind == JsonValueKind.True;
    }

    // 💡 実行時の値の数値項目を読む
    private static double? NumberField(Value? record, string name)
    {
        Value? value = Util.Field(record, name);
        return value != null && value.Kind == ValueKind.Number
            ? value.Number
            : (double?)null;
    }

    // 💡 DiscordのIDらしい文字列か
    private static bool IsSnowflake(string text)
    {
        if (text.Length < 15 || text.Length > 20)
        {
            return false;
        }
        foreach (char ch in text)
        {
            if (ch < '0' || ch > '9')
            {
                return false;
            }
        }
        return true;
    }

    // 💡 文字列を上限で切り詰める
    private static string Truncate(string text, int limit)
    {
        return text.Length <= limit
            ? text
            : text.Substring(0, limit);
    }

    // 💡 数値を範囲へ収める
    private static int ClampInt(double value, int min, int max)
    {
        int number = (int)Math.Truncate(value);
        return Math.Min(max, Math.Max(min, number));
    }
}
