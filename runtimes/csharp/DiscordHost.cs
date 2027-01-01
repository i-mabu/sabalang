// 📌 IR v5 実接続ホスト（REST・Gatewayイベント・添付）
// 🔐 接続先はdiscord.com系とDiscord CDNだけに固定する。
// 💡 VM実行中（_gate保持中）から同期でRESTを呼ぶ。
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading.Tasks;

namespace SabaLang.CSharpRuntime;

internal sealed partial class DiscordBot
{
    // 📌 キャッシュとレコード変換
    private void CacheGuildData(JsonElement data)
    {
        string guildId = GetText(data, "id");
        if (guildId.Length == 0)
        {
            return;
        }
        _guildCache[guildId] = data.Clone();
        foreach (string key in new string[]
            { "channels", "threads" })
        {
            JsonElement list;
            if (data.TryGetProperty(key, out list) &&
                list.ValueKind == JsonValueKind.Array)
            {
                foreach (JsonElement channel in
                    list.EnumerateArray())
                {
                    string channelId = GetText(channel, "id");
                    if (channelId.Length > 0)
                    {
                        _channelCache[channelId] =
                            channel.Clone();
                    }
                }
            }
        }
        JsonElement voiceStates;
        if (data.TryGetProperty("voice_states",
                out voiceStates) &&
            voiceStates.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement state in
                voiceStates.EnumerateArray())
            {
                string userId = GetText(state, "user_id");
                if (userId.Length > 0)
                {
                    _voiceStates[guildId + ":" + userId] =
                        state.Clone();
                }
            }
        }
        JsonElement members;
        if (data.TryGetProperty("members", out members) &&
            members.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement member in
                members.EnumerateArray())
            {
                JsonElement user;
                if (member.TryGetProperty("user", out user))
                {
                    string userId = GetText(user, "id");
                    if (userId.Length > 0)
                    {
                        _memberCache[guildId + ":" + userId] =
                            member.Clone();
                    }
                }
            }
        }
    }

    private void CacheChannelData(JsonElement data,
        string? guildId)
    {
        string channelId = GetText(data, "id");
        if (channelId.Length > 0)
        {
            _channelCache[channelId] = data.Clone();
        }
    }

    private void CacheMemberData(string guildId,
        JsonElement member)
    {
        JsonElement user;
        if (member.TryGetProperty("user", out user))
        {
            string userId = GetText(user, "id");
            if (userId.Length > 0)
            {
                _memberCache[guildId + ":" + userId] =
                    member.Clone();
            }
        }
    }

    private void CacheMessageData(JsonElement data)
    {
        string messageId = GetText(data, "id");
        if (messageId.Length > 0)
        {
            if (_messageCache.Count > 2000)
            {
                _messageCache.Clear();
            }
            _messageCache[messageId] = data.Clone();
        }
    }

    private static Value Rec(params object?[] pairs)
    {
        Value record = Value.NewRecord();
        for (int i = 0; i + 1 < pairs.Length; i += 2)
        {
            record.Set((string)pairs[i]!, (Value)pairs[i + 1]!);
        }
        return record;
    }

    private static Value TextOrNull(string text)
    {
        return text.Length > 0
            ? Value.FromText(text)
            : Value.Null;
    }

    private static List<string> PermissionNames(ulong? bits)
    {
        List<string> names = new List<string>();
        if (bits == null)
        {
            return names;
        }
        foreach (KeyValuePair<string, ulong> entry in
            CommandRestrictions.PermissionBits)
        {
            if ((bits.Value & entry.Value) != 0 &&
                !names.Contains(entry.Key))
            {
                names.Add(entry.Key);
            }
        }
        return names;
    }

    private static Value PermissionList(ulong? bits)
    {
        Value list = Value.NewList();
        foreach (string name in PermissionNames(bits))
        {
            list.Items.Add(Value.FromText(name));
        }
        return list;
    }

    private static string ChannelTypeName(JsonElement channel)
    {
        JsonElement type;
        if (!channel.TryGetProperty("type", out type))
        {
            return "text";
        }
        if (type.ValueKind == JsonValueKind.String)
        {
            return type.GetString() ?? "text";
        }
        int value = GetInt(channel, "type") ?? 0;
        switch (value)
        {
            case 0: return "text";
            case 1: return "dm";
            case 2: return "voice";
            case 3: return "group_dm";
            case 4: return "category";
            case 5: return "announcement";
            case 10: return "announcement_thread";
            case 11: return "public_thread";
            case 12: return "private_thread";
            case 13: return "stage";
            case 15: return "forum";
            case 16: return "media";
            default: return "text";
        }
    }

    private Value ChannelRecord(JsonElement? raw, string? guildId)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Rec(
                "id", Value.FromText(""),
                "name", Value.FromText(""),
                "type", Value.FromText("text"),
                "voice", Value.FromBool(false),
                "members", Value.NewList(),
                "kind", Value.FromText("channel"),
                "overwrites", Value.NewList());
        }
        JsonElement channel = raw.Value;
        string id = GetText(channel, "id");
        Value overwrites = Value.NewList();
        JsonElement rawOverwrites;
        if (channel.TryGetProperty("permission_overwrites",
                out rawOverwrites) &&
            rawOverwrites.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement item in
                rawOverwrites.EnumerateArray())
            {
                ulong allowBits;
                ulong denyBits;
                ulong.TryParse(GetText(item, "allow"),
                    out allowBits);
                ulong.TryParse(GetText(item, "deny"),
                    out denyBits);
                overwrites.Items.Add(Rec(
                    "id", Value.FromText(GetText(item, "id")),
                    "type", Value.FromText(
                        (GetInt(item, "type") ?? 0) == 1
                            ? "member"
                            : "role"),
                    "allow", Value.FromText(
                        GetText(item, "allow")),
                    "deny", Value.FromText(
                        GetText(item, "deny")),
                    "allow_permissions",
                        PermissionList(allowBits),
                    "deny_permissions",
                        PermissionList(denyBits)));
            }
        }
        string parentId = GetText(channel, "parent_id");
        string typeName = ChannelTypeName(channel);
        bool isVoice = typeName == "voice" ||
            typeName == "stage";
        Value record = Rec(
            "id", Value.FromText(id),
            "name", Value.FromText(GetText(channel, "name")),
            "type", Value.FromText(typeName),
            "voice", Value.FromBool(isVoice),
            "members", isVoice
                ? VoiceMembers(id, guildId)
                : Value.NewList(),
            "kind", Value.FromText("channel"),
            "guild_id", TextOrNull(
                GetText(channel, "guild_id").Length > 0
                    ? GetText(channel, "guild_id")
                    : guildId ?? ""),
            "parent_id", TextOrNull(parentId),
            "category_id", TextOrNull(parentId),
            "topic", Value.FromText(GetText(channel, "topic")),
            "position", Value.FromNumber(
                GetInt(channel, "position") ?? 0),
            "mention", Value.FromText("<#" + id + ">"),
            "nsfw", Value.FromBool(GetBool(channel, "nsfw")),
            "slowmode", Value.FromNumber(
                GetInt(channel, "rate_limit_per_user") ?? 0),
            "owner_id", TextOrNull(GetText(channel, "owner_id")),
            "overwrites", overwrites);
        JsonElement metadata;
        if (channel.TryGetProperty("thread_metadata",
                out metadata))
        {
            record.Set("archived",
                Value.FromBool(GetBool(metadata, "archived")));
            record.Set("locked",
                Value.FromBool(GetBool(metadata, "locked")));
            record.Set("auto_archive_minutes",
                Value.FromNumber(
                    GetInt(metadata, "auto_archive_duration") ?? 0));
        }
        JsonElement tags;
        Value tagList = Value.NewList();
        if (channel.TryGetProperty("applied_tags", out tags) &&
            tags.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement tag in tags.EnumerateArray())
            {
                tagList.Items.Add(Util.FromJson(tag));
            }
        }
        record.Set("applied_tags", tagList);
        return record;
    }

    private Value RoleRecord(JsonElement? raw)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Rec(
                "id", Value.FromText(""),
                "name", Value.FromText(""),
                "kind", Value.FromText("role"));
        }
        JsonElement role = raw.Value;
        string id = GetText(role, "id");
        ulong bits;
        ulong.TryParse(GetText(role, "permissions"), out bits);
        int color = GetInt(role, "color") ?? 0;
        return Rec(
            "id", Value.FromText(id),
            "name", Value.FromText(GetText(role, "name")),
            "mention", Value.FromText("<@&" + id + ">"),
            "kind", Value.FromText("role"),
            "position", Value.FromNumber(
                GetInt(role, "position") ?? 0),
            "color", Value.FromText(
                "#" + (color & 0xffffff).ToString("x6")),
            "permissions", PermissionList(bits),
            "hoist", Value.FromBool(GetBool(role, "hoist")),
            "mentionable",
                Value.FromBool(GetBool(role, "mentionable")),
            "managed", Value.FromBool(GetBool(role, "managed")));
    }

    private Value MemberRecord(string? guildId,
        JsonElement? member, JsonElement? user)
    {
        JsonElement? rawUser = user;
        if (rawUser == null && member != null)
        {
            JsonElement nested;
            if (member.Value.TryGetProperty("user", out nested))
            {
                rawUser = nested;
            }
        }
        Value record = rawUser == null
            ? Rec(
                "id", Value.FromText(""),
                "name", Value.FromText(""),
                "display_name", Value.FromText(""),
                "mention", Value.FromText("<@>"),
                "bot", Value.FromBool(false),
                "kind", Value.FromText("user"))
            : UserRecord(rawUser.Value);
        record.Set("kind", Value.FromText("user"));
        List<string> roleIds = member == null
            ? new List<string>()
            : RoleIdsOf(member.Value);
        Value roles = Value.NewList();
        foreach (string roleId in roleIds)
        {
            roles.Items.Add(Value.FromText(roleId));
        }
        record.Set("roles", roles.DeepClone());
        record.Set("role_ids", roles);
        ulong? bits = null;
        if (member != null)
        {
            ulong parsed;
            if (ulong.TryParse(
                    GetText(member.Value, "permissions"),
                    out parsed))
            {
                bits = parsed;
            }
        }
        if (bits == null && guildId != null)
        {
            Dictionary<string, ulong>? guildRoles;
            if (_guildRoles.TryGetValue(guildId,
                    out guildRoles) && guildRoles != null)
            {
                ulong total;
                bits = guildRoles.TryGetValue(guildId, out total)
                    ? total
                    : 0UL;
                foreach (string roleId in roleIds)
                {
                    ulong roleBits;
                    if (guildRoles.TryGetValue(roleId,
                            out roleBits))
                    {
                        bits |= roleBits;
                    }
                }
            }
        }
        List<string> names = PermissionNames(bits);
        if (guildId != null && _guildCache.ContainsKey(guildId) &&
            GetText(_guildCache[guildId], "owner_id") ==
                Util.ToText(record.Get("id")) &&
            !names.Contains("administrator"))
        {
            names.Add("administrator");
        }
        Value permissionList = Value.NewList();
        foreach (string name in names)
        {
            permissionList.Items.Add(Value.FromText(name));
        }
        record.Set("permissions", permissionList);
        string nick = member == null
            ? ""
            : GetText(member.Value, "nick");
        record.Set("nick", TextOrNull(nick));
        if (nick.Length > 0)
        {
            record.Set("display_name", Value.FromText(nick));
        }
        record.Set("voice_channel",
            VoiceChannelOf(guildId,
                Util.ToText(record.Get("id"))));
        return record;
    }

    private Value GuildRecord(string? guildId)
    {
        if (string.IsNullOrEmpty(guildId))
        {
            return Rec(
                "id", Value.FromText("dm"),
                "name", Value.FromText(""),
                "kind", Value.FromText("guild"),
                "channels", Value.NewList(),
                "roles", Value.NewList(),
                "members", Value.NewList(),
                "owner_id", Value.Null);
        }
        JsonElement raw;
        bool hasRaw = _guildCache.TryGetValue(guildId, out raw);
        Value channels = Value.NewList();
        foreach (KeyValuePair<string, JsonElement> entry in
            _channelCache)
        {
            if (GetText(entry.Value, "guild_id") == guildId)
            {
                channels.Items.Add(
                    ChannelRecord(entry.Value, guildId));
            }
        }
        if (channels.Items.Count == 0 && hasRaw)
        {
            JsonElement list;
            if (raw.TryGetProperty("channels", out list) &&
                list.ValueKind == JsonValueKind.Array)
            {
                foreach (JsonElement channel in
                    list.EnumerateArray())
                {
                    channels.Items.Add(
                        ChannelRecord(channel, guildId));
                }
            }
        }
        Value roles = Value.NewList();
        Value emojis = Value.NewList();
        Value stickers = Value.NewList();
        if (hasRaw)
        {
            JsonElement list;
            if (raw.TryGetProperty("roles", out list) &&
                list.ValueKind == JsonValueKind.Array)
            {
                foreach (JsonElement role in list.EnumerateArray())
                {
                    roles.Items.Add(RoleRecord(role));
                }
            }
            if (raw.TryGetProperty("emojis", out list) &&
                list.ValueKind == JsonValueKind.Array)
            {
                foreach (JsonElement emoji in
                    list.EnumerateArray())
                {
                    emojis.Items.Add(EmojiRecord(emoji));
                }
            }
            if (raw.TryGetProperty("stickers", out list) &&
                list.ValueKind == JsonValueKind.Array)
            {
                foreach (JsonElement sticker in
                    list.EnumerateArray())
                {
                    stickers.Items.Add(StickerRecord(sticker));
                }
            }
        }
        Value members = Value.NewList();
        foreach (KeyValuePair<string, JsonElement> entry in
            _memberCache)
        {
            if (entry.Key.StartsWith(guildId + ":",
                    StringComparison.Ordinal))
            {
                members.Items.Add(MemberRecord(guildId,
                    entry.Value, null));
            }
        }
        return Rec(
            "id", Value.FromText(guildId),
            "name", Value.FromText(hasRaw
                ? GetText(raw, "name")
                : ""),
            "kind", Value.FromText("guild"),
            "owner_id", TextOrNull(hasRaw
                ? GetText(raw, "owner_id")
                : ""),
            "description", TextOrNull(hasRaw
                ? GetText(raw, "description")
                : ""),
            "channels", channels,
            "roles", roles,
            "members", members,
            "emojis", emojis,
            "stickers", stickers);
    }

    private static Value EmojiRecord(JsonElement? raw)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Value.NewRecord();
        }
        JsonElement emoji = raw.Value;
        string id = GetText(emoji, "id");
        string name = GetText(emoji, "name");
        bool animated = GetBool(emoji, "animated");
        return Rec(
            "id", Value.FromText(id),
            "name", Value.FromText(name),
            "kind", Value.FromText("emoji"),
            "animated", Value.FromBool(animated),
            "mention", Value.FromText(id.Length == 0
                ? name
                : "<" + (animated ? "a" : "") + ":" + name +
                    ":" + id + ">"));
    }

    private static Value StickerRecord(JsonElement? raw)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Value.NewRecord();
        }
        JsonElement sticker = raw.Value;
        return Rec(
            "id", Value.FromText(GetText(sticker, "id")),
            "name", Value.FromText(GetText(sticker, "name")),
            "kind", Value.FromText("sticker"),
            "description",
                TextOrNull(GetText(sticker, "description")),
            "tags", TextOrNull(GetText(sticker, "tags")));
    }

    private static Value AttachmentRecord(JsonElement raw)
    {
        string filename = GetText(raw, "filename");
        long size = GetLong(raw, "size") ?? 0;
        return Rec(
            "id", Value.FromText(GetText(raw, "id")),
            "name", Value.FromText(filename),
            "filename", Value.FromText(filename),
            "url", TextOrNull(GetText(raw, "url")),
            "size", Value.FromNumber(size),
            "content_type",
                TextOrNull(GetText(raw, "content_type")),
            "description",
                TextOrNull(GetText(raw, "description")),
            "spoiler", Value.FromBool(filename.StartsWith(
                "SPOILER_", StringComparison.Ordinal)),
            "kind", Value.FromText("attachment"));
    }

    private Value MessageRecord(JsonElement? raw)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Rec(
                "id", Value.FromText(""),
                "content", Value.FromText(""),
                "attachments", Value.NewList(),
                "embeds", Value.NewList());
        }
        JsonElement message = raw.Value;
        string guildId = GetText(message, "guild_id");
        string channelId = GetText(message, "channel_id");
        JsonElement author;
        JsonElement member;
        bool hasAuthor = message.TryGetProperty("author",
            out author);
        bool hasMember = message.TryGetProperty("member",
            out member);
        Value authorRecord = MemberRecord(
            guildId.Length > 0 ? guildId : null,
            hasMember ? member : (JsonElement?)null,
            hasAuthor ? author : (JsonElement?)null);
        Value attachments = Value.NewList();
        JsonElement rawAttachments;
        if (message.TryGetProperty("attachments",
                out rawAttachments) &&
            rawAttachments.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement item in
                rawAttachments.EnumerateArray())
            {
                attachments.Items.Add(AttachmentRecord(item));
            }
        }
        JsonElement channelRaw;
        Value channel = _channelCache.TryGetValue(channelId,
                out channelRaw)
            ? ChannelRecord(channelRaw,
                guildId.Length > 0 ? guildId : null)
            : ChannelRecord(null, guildId);
        channel.Set("id", Value.FromText(channelId));
        Value embeds = EmbedList(message);
        Value record = Rec(
            "id", Value.FromText(GetText(message, "id")),
            "content", Value.FromText(GetText(message, "content")),
            "author", authorRecord,
            "member", authorRecord,
            "channel", channel,
            "channel_id", Value.FromText(channelId),
            "guild_id", TextOrNull(guildId),
            "attachments", attachments,
            "embeds", embeds,
            "embed_count", Value.FromNumber(embeds.Items.Count),
            "attachment_count",
                Value.FromNumber(attachments.Items.Count),
            "created_at",
                TextOrNull(GetText(message, "timestamp")),
            "pinned", Value.FromBool(GetBool(message, "pinned")),
            "mention", Value.FromText("<@" +
                Util.ToText(authorRecord.Get("id")) + ">"),
            "name", authorRecord.Get("name") ?? Value.FromText(""),
            "display_name", authorRecord.Get("display_name") ??
                Value.FromText(""),
            "roles", authorRecord.Get("roles") ?? Value.NewList(),
            "role_ids",
                authorRecord.Get("role_ids") ?? Value.NewList(),
            "permissions",
                authorRecord.Get("permissions") ?? Value.NewList());
        return record;
    }

    private Value InviteRecord(JsonElement? raw)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Value.NewRecord();
        }
        JsonElement invite = raw.Value;
        string code = GetText(invite, "code");
        JsonElement channel;
        JsonElement inviter;
        return Rec(
            "code", Value.FromText(code),
            "id", Value.FromText(code),
            "uses", Value.FromNumber(GetInt(invite, "uses") ?? 0),
            "max_uses",
                Value.FromNumber(GetInt(invite, "max_uses") ?? 0),
            "max_age",
                Value.FromNumber(GetInt(invite, "max_age") ?? 0),
            "temporary",
                Value.FromBool(GetBool(invite, "temporary")),
            "expires_at",
                TextOrNull(GetText(invite, "expires_at")),
            "channel", invite.TryGetProperty("channel",
                    out channel)
                ? ChannelRecord(channel,
                    GetText(invite, "guild_id"))
                : Value.Null,
            "inviter", invite.TryGetProperty("inviter",
                    out inviter)
                ? UserRecord(inviter)
                : Value.Null,
            "guild_id", TextOrNull(GetText(invite, "guild_id")),
            "url", Value.FromText("https://discord.gg/" + code));
    }

    // 📌 添付ファイルとmultipart送信
    private sealed class AttachmentFile
    {
        public string Filename { get; set; } = "";
        public string Description { get; set; } = "";
        public byte[] Data { get; set; } = new byte[0];
    }

    private static readonly HashSet<string> DeniedExtensions =
        new HashSet<string>
        {
            ".exe", ".dll", ".bat", ".cmd", ".sh", ".ps1",
            ".msi", ".com", ".scr", ".jar", ".app", ".dmg",
            ".vbs", ".js", ".html", ".htm",
        };

    private static readonly HashSet<string> AllowedExtensions =
        new HashSet<string>
        {
            ".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp",
            ".mp4", ".webm", ".mov", ".m4v", ".mp3", ".wav",
            ".ogg", ".opus", ".m4a", ".flac", ".pdf", ".txt",
            ".md", ".csv", ".json", ".zip", ".log",
        };

    private static string ValidateLocalPath(string path,
        int line, string label)
    {
        if (path.Length == 0 ||
            path.Contains("://") ||
            path.StartsWith("/", StringComparison.Ordinal) ||
            path.StartsWith("\\", StringComparison.Ordinal) ||
            path.StartsWith("~", StringComparison.Ordinal) ||
            (path.Length > 1 && path[1] == ':'))
        {
            throw new SabaException(line + "行目: " + label +
                "にはBotフォルダ内の相対パスを指定してください。");
        }
        string baseDir = Path.GetFullPath(
            Directory.GetCurrentDirectory());
        string full = Path.GetFullPath(
            Path.Combine(baseDir, path));
        if (!full.StartsWith(baseDir + Path.DirectorySeparatorChar,
                StringComparison.Ordinal) && full != baseDir)
        {
            throw new SabaException(line + "行目: " + label +
                "にはBotフォルダ内の相対パスを指定してください。");
        }
        return full;
    }

    private static string CheckExtension(string filename, int line,
        string label)
    {
        string ext = Path.GetExtension(filename)
            .ToLowerInvariant();
        if (DeniedExtensions.Contains(ext) ||
            !AllowedExtensions.Contains(ext))
        {
            throw new SabaException(line + "行目: " + label +
                "の拡張子「" + ext + "」は送信できません。");
        }
        return ext;
    }

    private Value LocalFileDescriptor(string path, bool spoiler,
        Value? options, int line)
    {
        string full = ValidateLocalPath(path, line,
            spoiler ? "spoiler_file" : "local_file");
        string filename = Path.GetFileName(full);
        CheckExtension(filename, line,
            spoiler ? "spoiler_file" : "local_file");
        if (!File.Exists(full))
        {
            throw new SabaException(line +
                "行目: ファイルが見つかりません: " + path);
        }
        long size = new FileInfo(full).Length;
        if (size > 25000000)
        {
            throw new SabaException(line +
                "行目: ファイルが大きすぎます（25MBまで）。");
        }
        string name = spoiler &&
            !filename.StartsWith("SPOILER_",
                StringComparison.Ordinal)
            ? "SPOILER_" + filename
            : filename;
        Value record = Rec(
            "kind", Value.FromText("attachment"),
            "id", Value.FromText(path),
            "path", Value.FromText(path),
            "name", Value.FromText(name),
            "filename", Value.FromText(name),
            "url", Value.Null,
            "size", Value.FromNumber(size),
            "spoiler", Value.FromBool(spoiler));
        string description = options == null
            ? ""
            : Util.ToText(options.Get("description"));
        if (description.Length > 0)
        {
            record.Set("description",
                Value.FromText(description.Length > 1024
                    ? description.Substring(0, 1024)
                    : description));
        }
        return record;
    }

    private List<AttachmentFile> ResolveAttachments(
        Value? payload, int line)
    {
        List<AttachmentFile> files = new List<AttachmentFile>();
        Value? attachments = payload?.Get("attachments");
        if (attachments == null ||
            attachments.Kind != ValueKind.List)
        {
            return files;
        }
        foreach (Value rawItem in attachments.Items)
        {
            Value item = rawItem;
            if (item.Kind == ValueKind.Text)
            {
                item = LocalFileDescriptor(Util.ToText(item),
                    false, null, line);
            }
            if (item.Kind != ValueKind.Record)
            {
                throw new SabaException(line +
                    "行目: 添付の指定が正しくありません。");
            }
            string path = Util.ToText(item.Get("path"));
            string url = Util.ToText(item.Get("url"));
            string filename = Util.ToText(item.Get("filename"));
            if (filename.Length == 0)
            {
                filename = Util.ToText(item.Get("name"));
            }
            bool spoiler = Util.Truthy(item.Get("spoiler"));
            byte[] data;
            if (path.Length > 0)
            {
                string full = ValidateLocalPath(path, line,
                    "添付");
                if (filename.Length == 0)
                {
                    filename = Path.GetFileName(full);
                }
                CheckExtension(filename, line, "添付");
                if (!File.Exists(full))
                {
                    throw new SabaException(line +
                        "行目: ファイルが見つかりません: " + path);
                }
                data = File.ReadAllBytes(full);
            }
            else if (url.Length > 0)
            {
                Uri? uri;
                if (!Uri.TryCreate(url, UriKind.Absolute,
                        out uri) || uri == null ||
                    uri.Scheme != "https" ||
                    !(uri.Host == "cdn.discordapp.com" ||
                        uri.Host == "media.discordapp.net"))
                {
                    throw new SabaException(line +
                        "行目: 添付URLはDiscordのCDNだけ" +
                        "再アップロードできます。");
                }
                if (filename.Length == 0)
                {
                    filename = Path.GetFileName(uri.AbsolutePath);
                }
                CheckExtension(filename, line, "添付");
                data = DownloadBytesSync(url, 25000000, line);
            }
            else
            {
                throw new SabaException(line +
                    "行目: 添付にはlocal_file等の指定が" +
                    "必要です。");
            }
            if (data.Length > 25000000)
            {
                throw new SabaException(line +
                    "行目: ファイルが大きすぎます（25MBまで）。");
            }
            if (spoiler && !filename.StartsWith("SPOILER_",
                    StringComparison.Ordinal))
            {
                filename = "SPOILER_" + filename;
            }
            files.Add(new AttachmentFile
            {
                Filename = filename,
                Description =
                    Util.ToText(item.Get("description")),
                Data = data,
            });
        }
        return files;
    }

    private byte[] DownloadBytesSync(string url, long maxBytes,
        int line)
    {
        using HttpRequestMessage request =
            new HttpRequestMessage(HttpMethod.Get, url);
        using HttpResponseMessage response = _http.Send(request,
            HttpCompletionOption.ResponseHeadersRead,
            _shutdown.Token);
        if (!response.IsSuccessStatusCode)
        {
            throw new SabaException(line +
                "行目: 添付の取得に失敗しました（" +
                (int)response.StatusCode + "）。");
        }
        using Stream stream = response.Content
            .ReadAsStream(_shutdown.Token);
        using MemoryStream memory = new MemoryStream();
        byte[] buffer = new byte[81920];
        int read;
        while ((read = stream.Read(buffer, 0, buffer.Length)) > 0)
        {
            memory.Write(buffer, 0, read);
            if (memory.Length > maxBytes)
            {
                throw new SabaException(line +
                    "行目: ファイルが大きすぎます。");
            }
        }
        return memory.ToArray();
    }

    // 📌 同期REST（VM実行中から呼ぶ）
    private JsonElement? RestSync(string method, string path,
        JsonNode? body, string what)
    {
        JsonNode? node = RestAsync(new HttpMethod(method), path,
            body, what).GetAwaiter().GetResult();
        if (node == null)
        {
            return null;
        }
        using JsonDocument document = JsonDocument.Parse(
            Util.CanonicalJsonText(node));
        return document.RootElement.Clone();
    }

    private JsonElement? RestMultipartSync(string method,
        string path, JsonObject payload,
        List<AttachmentFile> files, string what)
    {
        JsonNode? node = RestMultipartAsync(
            new HttpMethod(method), path, payload, files, what)
            .GetAwaiter().GetResult();
        if (node == null)
        {
            return null;
        }
        using JsonDocument document = JsonDocument.Parse(
            Util.CanonicalJsonText(node));
        return document.RootElement.Clone();
    }

    private JsonElement? RestMessageSync(string method,
        string path, Value? payload, JsonObject body,
        string what, int line)
    {
        List<AttachmentFile> files =
            ResolveAttachments(payload, line);
        if (files.Count == 0)
        {
            return RestSync(method, path, body, what);
        }
        JsonArray metadata = new JsonArray();
        for (int i = 0; i < files.Count; i++)
        {
            JsonObject entry = new JsonObject
            {
                ["id"] = i,
                ["filename"] = files[i].Filename,
            };
            if (files[i].Description.Length > 0)
            {
                entry["description"] =
                    files[i].Description.Length > 1024
                        ? files[i].Description.Substring(0, 1024)
                        : files[i].Description;
            }
            metadata.Add(entry);
        }
        body["attachments"] = metadata;
        return RestMultipartSync(method, path, body, files,
            what);
    }

    private Value SentRecord(JsonElement? sent, Value action)
    {
        if (sent != null &&
            sent.Value.ValueKind == JsonValueKind.Object)
        {
            CacheMessageData(sent.Value);
            return MessageRecord(sent.Value);
        }
        return Rec(
            "id", Value.FromText(""),
            "content", action.Get("text") ?? Value.FromText(""),
            "channel_id",
                action.Get("channel") ?? Value.FromText(""),
            "embeds", Value.NewList(),
            "attachments", Value.NewList());
    }

    // 💡 message_effect: 実送信して実レコードを返す
    public Value? HostMessage(Value action,
        Dictionary<string, Value> context)
    {
        EventContext? holder = _currentContext;
        if (holder == null)
        {
            return null;
        }
        string kind = Util.ToText(action.Get("kind"));
        try
        {
            Value? payload = action.Get("payload");
            JsonObject body = DiscordMessageJson(action, holder);
            if (kind == "reply" || kind == "followup" ||
                kind == "update")
            {
                InteractionInfo? interaction = holder.Interaction;
                if (interaction != null)
                {
                    if (kind == "update" &&
                        !interaction.Replied)
                    {
                        JsonObject callback = new JsonObject
                        {
                            ["type"] = 7,
                            ["data"] = body,
                        };
                        List<AttachmentFile> files =
                            ResolveAttachments(payload, 0);
                        if (files.Count > 0)
                        {
                            JsonArray metadata = new JsonArray();
                            for (int i = 0; i < files.Count; i++)
                            {
                                metadata.Add(new JsonObject
                                {
                                    ["id"] = i,
                                    ["filename"] =
                                        files[i].Filename,
                                });
                            }
                            body["attachments"] = metadata;
                            RestMultipartSync("POST",
                                "/interactions/" + interaction.Id +
                                "/" + interaction.Token +
                                "/callback",
                                callback, files, "更新");
                        }
                        else
                        {
                            RestSync("POST",
                                "/interactions/" + interaction.Id +
                                "/" + interaction.Token +
                                "/callback",
                                callback, "更新");
                        }
                        interaction.Replied = true;
                        interaction.OriginalEdited = true;
                        return Rec(
                            "id", Value.FromText(
                                interaction.MessageId ?? ""),
                            "content",
                                action.Get("text") ??
                                    Value.FromText(""),
                            "channel_id",
                                action.Get("channel") ??
                                    Value.FromText(""),
                            "embeds", Value.NewList(),
                            "attachments", Value.NewList());
                    }
                    if (kind == "reply" && !interaction.Replied)
                    {
                        JsonObject callback = new JsonObject
                        {
                            ["type"] = 4,
                            ["data"] = body,
                        };
                        List<AttachmentFile> files =
                            ResolveAttachments(payload, 0);
                        if (files.Count > 0)
                        {
                            JsonArray metadata = new JsonArray();
                            for (int i = 0; i < files.Count; i++)
                            {
                                metadata.Add(new JsonObject
                                {
                                    ["id"] = i,
                                    ["filename"] =
                                        files[i].Filename,
                                });
                            }
                            body["attachments"] = metadata;
                            RestMultipartSync("POST",
                                "/interactions/" + interaction.Id +
                                "/" + interaction.Token +
                                "/callback",
                                callback, files, "返信");
                        }
                        else
                        {
                            RestSync("POST",
                                "/interactions/" + interaction.Id +
                                "/" + interaction.Token +
                                "/callback",
                                callback, "返信");
                        }
                        interaction.Replied = true;
                        JsonElement? original = RestSync("GET",
                            "/webhooks/" + _applicationId + "/" +
                            interaction.Token +
                            "/messages/@original",
                            null, "返信の取得");
                        return SentRecord(original, action);
                    }
                    string messagePath = kind == "update"
                        ? "/webhooks/" + _applicationId + "/" +
                            interaction.Token +
                            "/messages/@original"
                        : "/webhooks/" + _applicationId + "/" +
                            interaction.Token;
                    JsonElement? sent = RestMessageSync(
                        kind == "update" ? "PATCH" : "POST",
                        messagePath, payload, body,
                        kind == "update" ? "更新" : "追加送信",
                        0);
                    if (kind == "update")
                    {
                        interaction.OriginalEdited = true;
                    }
                    return SentRecord(sent, action);
                }
                if (kind == "update")
                {
                    string channelId = holder.ChannelId ?? "";
                    string messageId = holder.MessageId ?? "";
                    if (channelId.Length == 0 ||
                        messageId.Length == 0)
                    {
                        return null;
                    }
                    JsonElement? sent = RestMessageSync("PATCH",
                        "/channels/" + channelId + "/messages/" +
                        messageId,
                        payload, body, "更新", 0);
                    return SentRecord(sent, action);
                }
            }
            string targetChannel = Util.ToText(
                action.Get("channel"));
            if (targetChannel.Length == 0 ||
                targetChannel == "dry-run-channel")
            {
                targetChannel = holder.ChannelId ?? "";
            }
            if (targetChannel.Length == 0)
            {
                return null;
            }
            if (kind == "reply" && holder.MessageId != null &&
                holder.Interaction == null)
            {
                body["message_reference"] = new JsonObject
                {
                    ["message_id"] = holder.MessageId,
                    ["fail_if_not_exists"] = false,
                };
            }
            JsonElement? sentMessage = RestMessageSync("POST",
                "/channels/" + targetChannel + "/messages",
                payload, body, "送信", 0);
            return SentRecord(sentMessage, action);
        }
        catch (Exception ex)
        {
            Console.Error.WriteLine("送信に失敗しました: " +
                ex.Message);
            return Rec(
                "id", Value.FromText(""),
                "content",
                    action.Get("text") ?? Value.FromText(""),
                "channel_id",
                    action.Get("channel") ?? Value.FromText(""),
                "embeds", Value.NewList(),
                "attachments", Value.NewList());
        }
    }

    // 📌 ホスト呼び出しの補助
    private static Value ArgAt(List<Value> args, int index)
    {
        return index < args.Count ? args[index] : Value.Null;
    }

    private static Value OptionsAt(List<Value> args, int index)
    {
        Value value = ArgAt(args, index);
        return value.Kind == ValueKind.Record
            ? value
            : Value.NewRecord();
    }

    private static string IdOf(Value value)
    {
        if (value.Kind == ValueKind.Record)
        {
            string id = Util.ToText(value.Get("id"));
            if (id.Length > 0)
            {
                return id;
            }
            return Util.ToText(value.Get("code"));
        }
        return Util.ToText(value);
    }

    private string ContextId(Dictionary<string, Value> context,
        string key)
    {
        Value? value;
        context.TryGetValue(key, out value);
        return value == null ? "" : IdOf(value);
    }

    private string GuildIdFor(List<Value> args,
        Dictionary<string, Value> context,
        int index)
    {
        string id = IdOf(ArgAt(args, index));
        if (id.Length > 0 && id != "dm")
        {
            return id;
        }
        string guildId = ContextId(context, "guild");
        if (guildId.Length > 0 && guildId != "dm")
        {
            return guildId;
        }
        return _currentContext?.GuildId ?? "";
    }

    private string ChannelIdFor(List<Value> args,
        Dictionary<string, Value> context,
        int index)
    {
        string id = IdOf(ArgAt(args, index));
        if (id.Length > 0)
        {
            return id;
        }
        string channelId = ContextId(context, "channel");
        if (channelId.Length > 0)
        {
            return channelId;
        }
        return _currentContext?.ChannelId ?? "";
    }

    private static string RequireId(string id, string label,
        int line)
    {
        if (id.Length == 0)
        {
            throw new SabaException(line + "行目: " + label +
                "が指定されていません。");
        }
        return id;
    }

    private static string QueryString(
        Dictionary<string, string> parameters)
    {
        List<string> parts = new List<string>();
        foreach (KeyValuePair<string, string> entry in
            parameters)
        {
            parts.Add(Uri.EscapeDataString(entry.Key) + "=" +
                Uri.EscapeDataString(entry.Value));
        }
        return parts.Count == 0
            ? ""
            : "?" + string.Join("&", parts);
    }

    private List<JsonElement> RestList(string path, string what)
    {
        JsonElement? result = RestSync("GET", path, null, what);
        List<JsonElement> list = new List<JsonElement>();
        if (result != null &&
            result.Value.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement item in
                result.Value.EnumerateArray())
            {
                list.Add(item.Clone());
            }
        }
        return list;
    }

    private Value RecordList(List<JsonElement> items,
        Func<JsonElement, Value> convert)
    {
        Value list = Value.NewList();
        foreach (JsonElement item in items)
        {
            list.Items.Add(convert(item));
        }
        return list;
    }

    private static Value FilterSearch(Value list, string query)
    {
        if (query.Length == 0)
        {
            return list;
        }
        Value result = Value.NewList();
        foreach (Value item in list.Items)
        {
            string name = Util.ToText(item.Get("name"));
            string id = Util.ToText(item.Get("id"));
            if (name.Contains(query,
                    StringComparison.OrdinalIgnoreCase) ||
                id == query)
            {
                result.Items.Add(item);
            }
        }
        return result;
    }

    private static ulong PermissionBitsValue(Value value,
        int line)
    {
        ulong bits = 0;
        List<Value> items = value.Kind == ValueKind.List
            ? value.Items
            : new List<Value> { value };
        foreach (Value item in items)
        {
            string name = Util.ToText(item);
            ulong bit;
            if (!CommandRestrictions.PermissionBits.TryGetValue(
                    name, out bit))
            {
                throw new SabaException(line +
                    "行目: 権限名「" + name +
                    "」は使えません。");
            }
            bits |= bit;
        }
        return bits;
    }

    private static int ColorValue(Value value, int line)
    {
        if (value.Kind == ValueKind.Number)
        {
            return (int)value.Number;
        }
        string text = Util.ToText(value).Trim();
        if (text.StartsWith("#", StringComparison.Ordinal))
        {
            text = text.Substring(1);
        }
        int color;
        if (text.Length == 6 && int.TryParse(text,
                NumberStyles.HexNumber,
                CultureInfo.InvariantCulture, out color))
        {
            return color;
        }
        throw new SabaException(line +
            "行目: 色は #RRGGBB 形式で指定してください。");
    }

    private static string EmojiSegment(Value value)
    {
        if (value.Kind == ValueKind.Record)
        {
            string name = Util.ToText(value.Get("name"));
            string id = Util.ToText(value.Get("id"));
            return id.Length > 0 && name.Length > 0
                ? name + ":" + id
                : name.Length > 0 ? name : id;
        }
        string text = Util.ToText(value);
        if (text.StartsWith("<", StringComparison.Ordinal) &&
            text.EndsWith(">", StringComparison.Ordinal))
        {
            string inner = text.Substring(1, text.Length - 2);
            if (inner.StartsWith("a:",
                    StringComparison.Ordinal))
            {
                inner = inner.Substring(2);
            }
            else if (inner.StartsWith(":",
                    StringComparison.Ordinal))
            {
                inner = inner.Substring(1);
            }
            return inner;
        }
        return text;
    }

    private string DataUriFor(string path, int line,
        string label, string[] extensions)
    {
        string full = ValidateLocalPath(path, line, label);
        string ext = Path.GetExtension(full).ToLowerInvariant();
        bool allowed = false;
        foreach (string candidate in extensions)
        {
            if (candidate == ext)
            {
                allowed = true;
            }
        }
        if (!allowed)
        {
            throw new SabaException(line + "行目: " + label +
                "の拡張子「" + ext + "」は使えません。");
        }
        if (!File.Exists(full))
        {
            throw new SabaException(line +
                "行目: ファイルが見つかりません: " + path);
        }
        byte[] data = File.ReadAllBytes(full);
        if (data.Length > 8000000)
        {
            throw new SabaException(line + "行目: " + label +
                "が大きすぎます。");
        }
        string mime = ext == ".png"
            ? "image/png"
            : ext == ".gif"
                ? "image/gif"
                : ext == ".webp"
                    ? "image/webp"
                    : ext == ".mp3"
                        ? "audio/mpeg"
                        : ext == ".ogg"
                            ? "audio/ogg"
                            : "image/jpeg";
        return "data:" + mime + ";base64," +
            Convert.ToBase64String(data);
    }

    private JsonElement? RestFormMultipartSync(string path,
        JsonObject payload, AttachmentFile file, string what)
    {
        JsonNode? node = RestFormMultipartAsync(path, payload,
            file, what).GetAwaiter().GetResult();
        if (node == null)
        {
            return null;
        }
        using JsonDocument document = JsonDocument.Parse(
            Util.CanonicalJsonText(node));
        return document.RootElement.Clone();
    }

    private Value SyntheticAction(string name, List<Value> args)
    {
        Value list = Value.NewList();
        foreach (Value arg in args)
        {
            list.Items.Add(Vm.HostSummary(arg));
        }
        return Rec(
            "kind", Value.FromText("action"),
            "name", Value.FromText(name),
            "args", list,
            "options", Value.NewRecord());
    }

    private Value DownloadAttachment(List<Value> args,
        Dictionary<string, Value> context, int line)
    {
        Value source = ArgAt(args, 0);
        string dest = Util.ToText(ArgAt(args, 1));
        Value options = OptionsAt(args, 2);
        string url = source.Kind == ValueKind.Record
            ? Util.ToText(source.Get("url"))
            : Util.ToText(source);
        if (url.Length == 0 && source.Kind == ValueKind.Record)
        {
            Value? messageValue;
            context.TryGetValue("message", out messageValue);
            Value? attachments = messageValue?.Get("attachments");
            if (attachments != null &&
                attachments.Kind == ValueKind.List &&
                attachments.Items.Count > 0)
            {
                url = Util.ToText(
                    attachments.Items[0].Get("url"));
            }
        }
        Uri? uri;
        if (!Uri.TryCreate(url, UriKind.Absolute, out uri) ||
            uri == null || uri.Scheme != "https" ||
            !(uri.Host == "cdn.discordapp.com" ||
                uri.Host == "media.discordapp.net"))
        {
            throw new SabaException(line +
                "行目: download_attachmentはDiscordの添付" +
                "だけ保存できます。");
        }
        if (dest.Length == 0)
        {
            dest = Path.GetFileName(uri.AbsolutePath);
        }
        string full = ValidateLocalPath(dest, line,
            "download_attachment");
        CheckExtension(Path.GetFileName(full), line,
            "download_attachment");
        Value? extensions = options.Get("extensions");
        if (extensions != null &&
            extensions.Kind == ValueKind.List &&
            extensions.Items.Count > 0)
        {
            string ext = Path.GetExtension(full)
                .ToLowerInvariant();
            bool allowed = false;
            foreach (Value item in extensions.Items)
            {
                string candidate = Util.ToText(item)
                    .ToLowerInvariant();
                if (!candidate.StartsWith(".",
                        StringComparison.Ordinal))
                {
                    candidate = "." + candidate;
                }
                if (candidate == ext)
                {
                    allowed = true;
                }
            }
            if (!allowed)
            {
                throw new SabaException(line +
                    "行目: 保存先の拡張子が許可されていません。");
            }
        }
        if (File.Exists(full) &&
            !Util.Truthy(options.Get("overwrite")))
        {
            throw new SabaException(line +
                "行目: 保存先が既にあります。" +
                "上書きする場合はoverwriteを指定してください。");
        }
        long maxSize = 10000000;
        Value? maxValue = options.Get("max_size");
        if (maxValue != null &&
            maxValue.Kind == ValueKind.Number)
        {
            maxSize = (long)maxValue.Number;
        }
        if (maxSize <= 0 || maxSize > 25000000)
        {
            throw new SabaException(line +
                "行目: max_sizeが正しくありません。");
        }
        byte[] data = DownloadBytesSync(url, maxSize, line);
        string? directory = Path.GetDirectoryName(full);
        if (!string.IsNullOrEmpty(directory))
        {
            Directory.CreateDirectory(directory);
        }
        File.WriteAllBytes(full, data);
        return Rec(
            "kind", Value.FromText("attachment"),
            "id", Value.FromText(dest),
            "path", Value.FromText(dest),
            "name", Value.FromText(Path.GetFileName(full)),
            "filename", Value.FromText(Path.GetFileName(full)),
            "url", Value.FromText(url),
            "size", Value.FromNumber(data.Length),
            "spoiler", Value.FromBool(false));
    }

    private Value PurgeMessages(List<Value> args,
        Dictionary<string, Value> context, int line)
    {
        string channelId = RequireId(
            ChannelIdFor(args, context, 0), "チャンネル", line);
        Value options = ArgAt(args, 1).Kind == ValueKind.Record
            ? ArgAt(args, 1)
            : Value.NewRecord();
        int limit = 100;
        Value? limitValue = options.Get("limit");
        if (limitValue == null)
        {
            limitValue = ArgAt(args, 1).Kind == ValueKind.Number
                ? ArgAt(args, 1)
                : null;
        }
        if (limitValue != null &&
            limitValue.Kind == ValueKind.Number)
        {
            limit = (int)limitValue.Number;
        }
        if (limit < 1 || limit > 100)
        {
            throw new SabaException(line +
                "行目: limitは1〜100で指定してください。");
        }
        Dictionary<string, string> parameters =
            new Dictionary<string, string>
            {
                { "limit", limit.ToString() },
            };
        string before = IdOf(options.Get("before") ??
            Value.Null);
        if (before.Length > 0)
        {
            parameters["before"] = before;
        }
        List<JsonElement> messages = RestList(
            "/channels/" + channelId + "/messages" +
            QueryString(parameters), "メッセージの取得");
        DateTimeOffset cutoff =
            DateTimeOffset.UtcNow.AddDays(-14);
        JsonArray ids = new JsonArray();
        int deleted = 0;
        foreach (JsonElement message in messages)
        {
            DateTimeOffset created;
            if (DateTimeOffset.TryParse(
                    GetText(message, "timestamp"),
                    CultureInfo.InvariantCulture,
                    DateTimeStyles.RoundtripKind, out created) &&
                created < cutoff)
            {
                continue;
            }
            ids.Add(GetText(message, "id"));
            deleted++;
        }
        if (ids.Count == 1)
        {
            RestSync("DELETE", "/channels/" + channelId +
                "/messages/" + ids[0]!.GetValue<string>(),
                null, "メッセージの削除");
        }
        else if (ids.Count > 1)
        {
            RestSync("POST", "/channels/" + channelId +
                "/messages/bulk-delete",
                new JsonObject { ["messages"] = ids },
                "メッセージの一括削除");
        }
        return Rec(
            "deleted", Value.FromNumber(deleted),
            "count", Value.FromNumber(deleted),
            "channel_id", Value.FromText(channelId));
    }

    private JsonObject ScheduledEventBody(Value options,
        int line)
    {
        JsonObject body = new JsonObject();
        string name = Util.ToText(options.Get("name"));
        if (name.Length > 0)
        {
            body["name"] = name;
        }
        string description =
            Util.ToText(options.Get("description"));
        if (description.Length > 0)
        {
            body["description"] = description;
        }
        string channelId = IdOf(options.Get("channel") ??
            Value.Null);
        if (channelId.Length > 0)
        {
            body["channel_id"] = channelId;
        }
        string entityType = Util.ToText(
            options.Get("entity_type"));
        if (entityType.Length > 0)
        {
            body["entity_type"] = entityType == "stage"
                ? 1
                : entityType == "voice" ? 2 : 3;
        }
        string startAt = Util.ToText(options.Get("start_at"));
        if (startAt.Length > 0)
        {
            body["scheduled_start_time"] = startAt;
        }
        string endAt = Util.ToText(options.Get("end_at"));
        if (endAt.Length > 0)
        {
            body["scheduled_end_time"] = endAt;
        }
        string location = Util.ToText(options.Get("location"));
        if (location.Length > 0)
        {
            body["entity_metadata"] = new JsonObject
            {
                ["location"] = location,
            };
        }
        string privacy = Util.ToText(options.Get("privacy"));
        if (privacy.Length > 0)
        {
            body["privacy_level"] = 2;
        }
        return body;
    }

    private JsonObject AutomodRuleBody(Value options, int line)
    {
        JsonObject body = new JsonObject();
        string name = Util.ToText(options.Get("name"));
        if (name.Length > 0)
        {
            body["name"] = name;
        }
        Value? enabled = options.Get("enabled");
        if (enabled != null)
        {
            body["enabled"] = Util.Truthy(enabled);
        }
        string eventType = Util.ToText(
            options.Get("event_type"));
        if (eventType.Length > 0)
        {
            body["event_type"] = eventType == "member_update"
                ? 2
                : 1;
        }
        string trigger = Util.ToText(options.Get("trigger"));
        if (trigger.Length > 0)
        {
            body["trigger_type"] = trigger == "spam"
                ? 3
                : trigger == "mention_spam"
                    ? 5
                    : trigger == "member_profile" ? 6 : 1;
        }
        JsonObject metadata = new JsonObject();
        foreach (string key in new string[]
            { "keywords", "keyword_filter", "regex_patterns",
                "presets", "allow_list" })
        {
            Value? value = options.Get(key);
            if (value != null && value.Kind == ValueKind.List)
            {
                JsonArray array = new JsonArray();
                foreach (Value item in value.Items)
                {
                    array.Add(Util.ToText(item));
                }
                metadata[key == "keywords"
                    ? "keyword_filter"
                    : key] = array;
            }
        }
        Value? mentionLimit = options.Get("mention_limit");
        if (mentionLimit != null &&
            mentionLimit.Kind == ValueKind.Number)
        {
            metadata["mention_total_limit"] =
                (int)mentionLimit.Number;
        }
        if (metadata.Count > 0)
        {
            body["trigger_metadata"] = metadata;
        }
        Value? actions = options.Get("actions");
        if (actions != null && actions.Kind == ValueKind.List)
        {
            JsonArray array = new JsonArray();
            foreach (Value item in actions.Items)
            {
                string type = item.Kind == ValueKind.Record
                    ? Util.ToText(item.Get("type"))
                    : Util.ToText(item);
                JsonObject action = new JsonObject
                {
                    ["type"] = type == "alert"
                        ? 2
                        : type == "timeout" ? 3 : 1,
                };
                if (item.Kind == ValueKind.Record)
                {
                    JsonObject actionMetadata = new JsonObject();
                    string channelId = IdOf(
                        item.Get("channel") ?? Value.Null);
                    if (channelId.Length > 0)
                    {
                        actionMetadata["channel_id"] = channelId;
                    }
                    string custom = Util.ToText(
                        item.Get("custom_message"));
                    if (custom.Length > 0)
                    {
                        actionMetadata["custom_message"] = custom;
                    }
                    Value? duration = item.Get("duration_seconds");
                    if (duration == null)
                    {
                        Value? minutes =
                            item.Get("timeout_minutes");
                        if (minutes != null &&
                            minutes.Kind == ValueKind.Number)
                        {
                            actionMetadata["duration_seconds"] =
                                (int)(minutes.Number * 60);
                        }
                    }
                    else if (duration.Kind == ValueKind.Number)
                    {
                        actionMetadata["duration_seconds"] =
                            (int)duration.Number;
                    }
                    if (actionMetadata.Count > 0)
                    {
                        action["metadata"] = actionMetadata;
                    }
                }
                array.Add(action);
            }
            body["actions"] = array;
        }
        foreach (string key in new string[]
            { "exempt_roles", "exempt_channels" })
        {
            Value? value = options.Get(key);
            if (value != null && value.Kind == ValueKind.List)
            {
                JsonArray array = new JsonArray();
                foreach (Value item in value.Items)
                {
                    array.Add(IdOf(item));
                }
                body[key] = array;
            }
        }
        return body;
    }

    // 📌 ホスト組み込みの実接続
    public Value HostCall(string name, List<Value> args,
        Dictionary<string, Value> context, int line)
    {
        switch (name)
        {
            case "local_file":
            case "spoiler_file":
            {
                Value options = OptionsAt(args, 1);
                return LocalFileDescriptor(
                    Util.ToText(ArgAt(args, 0)),
                    name == "spoiler_file", options, line);
            }
            case "download_attachment":
                return DownloadAttachment(args, context, line);
            case "find_channel":
            case "find_thread":
            {
                string guildId = GuildIdFor(args, context, 0);
                string wanted = IdOf(ArgAt(args, 1));
                if (wanted.Length == 0)
                {
                    wanted = IdOf(ArgAt(args, 0));
                }
                if (guildId.Length > 0)
                {
                    foreach (JsonElement channel in RestList(
                        "/guilds/" + guildId + "/channels",
                        "チャンネルの取得"))
                    {
                        CacheChannelData(channel, guildId);
                        if (GetText(channel, "id") == wanted ||
                            GetText(channel, "name") == wanted)
                        {
                            return ChannelRecord(channel, guildId);
                        }
                    }
                }
                JsonElement cached;
                if (_channelCache.TryGetValue(wanted, out cached))
                {
                    return ChannelRecord(cached, guildId);
                }
                return Value.Null;
            }
            case "find_role":
            {
                string guildId = GuildIdFor(args, context, 0);
                string wanted = IdOf(ArgAt(args, 1));
                if (wanted.Length == 0)
                {
                    wanted = IdOf(ArgAt(args, 0));
                }
                foreach (JsonElement role in RestList(
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/roles",
                    "ロールの取得"))
                {
                    if (GetText(role, "id") == wanted ||
                        GetText(role, "name") == wanted)
                    {
                        return RoleRecord(role);
                    }
                }
                return Value.Null;
            }
            case "find_member":
            case "fetch_member":
            {
                string guildId = GuildIdFor(args, context, 0);
                string wanted = IdOf(ArgAt(args, 1));
                if (wanted.Length == 0)
                {
                    wanted = IdOf(ArgAt(args, 0));
                }
                if (guildId.Length > 0 && wanted.Length > 0 &&
                    wanted.All(char.IsDigit))
                {
                    try
                    {
                        JsonElement? member = RestSync("GET",
                            "/guilds/" + guildId + "/members/" +
                            wanted, null, "メンバーの取得");
                        if (member != null)
                        {
                            CacheMemberData(guildId,
                                member.Value);
                            return MemberRecord(guildId,
                                member.Value, null);
                        }
                    }
                    catch (SabaException)
                    {
                        return Value.Null;
                    }
                }
                foreach (JsonElement member in RestList(
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) +
                    "/members?limit=1000", "メンバーの取得"))
                {
                    CacheMemberData(guildId, member);
                    Value record = MemberRecord(guildId, member,
                        null);
                    if (Util.ToText(record.Get("id")) == wanted ||
                        Util.ToText(record.Get("name")) ==
                            wanted ||
                        Util.ToText(record.Get("display_name")) ==
                            wanted)
                    {
                        return record;
                    }
                }
                return Value.Null;
            }
            case "search_members":
            case "list_members":
            case "role_members":
            {
                string guildId = GuildIdFor(args, context, 0);
                Value list = Value.NewList();
                foreach (JsonElement member in RestList(
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) +
                    "/members?limit=1000", "メンバーの取得"))
                {
                    CacheMemberData(guildId, member);
                    list.Items.Add(MemberRecord(guildId, member,
                        null));
                }
                if (name == "role_members")
                {
                    string roleId = IdOf(ArgAt(args, 1));
                    if (roleId.Length == 0)
                    {
                        roleId = IdOf(ArgAt(args, 0));
                    }
                    Value filtered = Value.NewList();
                    foreach (Value member in list.Items)
                    {
                        Value? roles = member.Get("role_ids");
                        if (roles != null &&
                            roles.Kind == ValueKind.List)
                        {
                            foreach (Value role in roles.Items)
                            {
                                if (Util.ToText(role) == roleId)
                                {
                                    filtered.Items.Add(member);
                                }
                            }
                        }
                    }
                    return filtered;
                }
                return name == "search_members"
                    ? FilterSearch(list,
                        Util.ToText(ArgAt(args, 1)))
                    : list;
            }
            case "list_roles":
            case "search_roles":
            {
                string guildId = GuildIdFor(args, context, 0);
                Value list = RecordList(RestList(
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/roles",
                    "ロールの取得"),
                    item => RoleRecord(item));
                return name == "search_roles"
                    ? FilterSearch(list,
                        Util.ToText(ArgAt(args, 1)))
                    : list;
            }
            case "list_channels":
            case "search_channels":
            case "list_categories":
            {
                string guildId = GuildIdFor(args, context, 0);
                Value list = Value.NewList();
                foreach (JsonElement channel in RestList(
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/channels",
                    "チャンネルの取得"))
                {
                    CacheChannelData(channel, guildId);
                    Value record = ChannelRecord(channel, guildId);
                    if (name == "list_categories" &&
                        Util.ToText(record.Get("type")) !=
                            "category")
                    {
                        continue;
                    }
                    list.Items.Add(record);
                }
                return name == "search_channels"
                    ? FilterSearch(list,
                        Util.ToText(ArgAt(args, 1)))
                    : list;
            }
            case "fetch_message":
            case "first_attachment":
            {
                string channelId = ChannelIdFor(args, context, 0);
                string messageId = IdOf(ArgAt(args, 1));
                if (messageId.Length == 0)
                {
                    messageId = ContextId(context, "message");
                }
                JsonElement? message = RestSync("GET",
                    "/channels/" + RequireId(channelId,
                        "チャンネル", line) + "/messages/" +
                    RequireId(messageId, "メッセージ", line),
                    null, "メッセージの取得");
                if (message == null)
                {
                    return Value.Null;
                }
                CacheMessageData(message.Value);
                Value record = MessageRecord(message.Value);
                if (name == "first_attachment")
                {
                    Value? attachments =
                        record.Get("attachments");
                    return attachments != null &&
                        attachments.Kind == ValueKind.List &&
                        attachments.Items.Count > 0
                        ? attachments.Items[0]
                        : Value.Null;
                }
                return record;
            }
            case "fetch_messages":
            case "search_messages":
            {
                string channelId = ChannelIdFor(args, context, 0);
                Value options = OptionsAt(args, 1);
                int limit = 50;
                Value? limitValue = options.Get("limit");
                if (limitValue != null &&
                    limitValue.Kind == ValueKind.Number)
                {
                    limit = (int)limitValue.Number;
                }
                limit = Math.Max(1, Math.Min(100, limit));
                Dictionary<string, string> parameters =
                    new Dictionary<string, string>
                    {
                        { "limit", limit.ToString() },
                    };
                string before = IdOf(options.Get("before") ??
                    Value.Null);
                if (before.Length > 0)
                {
                    parameters["before"] = before;
                }
                Value list = Value.NewList();
                foreach (JsonElement message in RestList(
                    "/channels/" + RequireId(channelId,
                        "チャンネル", line) + "/messages" +
                    QueryString(parameters),
                    "メッセージの取得"))
                {
                    CacheMessageData(message);
                    list.Items.Add(MessageRecord(message));
                }
                if (name == "search_messages")
                {
                    string query = Util.ToText(ArgAt(args, 1));
                    if (query.Length == 0)
                    {
                        query = Util.ToText(
                            options.Get("query"));
                    }
                    Value filtered = Value.NewList();
                    foreach (Value message in list.Items)
                    {
                        if (Util.ToText(message.Get("content"))
                            .Contains(query,
                                StringComparison
                                    .OrdinalIgnoreCase))
                        {
                            filtered.Items.Add(message);
                        }
                    }
                    return filtered;
                }
                return list;
            }
            case "purge_messages":
                return PurgeMessages(args, context, line);
            case "create_channel":
            {
                string guildId = GuildIdFor(args, context, 0);
                Value options = OptionsAt(args, 1);
                string channelName = Util.ToText(
                    options.Get("name"));
                if (channelName.Length == 0)
                {
                    channelName = Util.ToText(ArgAt(args, 1));
                }
                if (channelName.Length == 0)
                {
                    channelName = Util.ToText(ArgAt(args, 0));
                }
                string type = Util.ToText(options.Get("type"));
                JsonObject body = new JsonObject
                {
                    ["name"] = channelName,
                    ["type"] = type == "voice"
                        ? 2
                        : type == "category"
                            ? 4
                            : type == "announcement"
                                ? 5
                                : type == "stage"
                                    ? 13
                                    : type == "forum"
                                        ? 15
                                        : type == "media" ? 16 : 0,
                };
                string topic = Util.ToText(options.Get("topic"));
                if (topic.Length > 0)
                {
                    body["topic"] = topic;
                }
                string parentId = IdOf(
                    options.Get("parent") ?? Value.Null);
                if (parentId.Length == 0)
                {
                    parentId = IdOf(options.Get("category") ??
                        Value.Null);
                }
                if (parentId.Length > 0)
                {
                    body["parent_id"] = parentId;
                }
                Value? position = options.Get("position");
                if (position != null &&
                    position.Kind == ValueKind.Number)
                {
                    body["position"] = (int)position.Number;
                }
                Value? slowmode = options.Get("slowmode");
                if (slowmode != null &&
                    slowmode.Kind == ValueKind.Number)
                {
                    body["rate_limit_per_user"] =
                        (int)slowmode.Number;
                }
                Value? nsfw = options.Get("nsfw");
                if (nsfw != null)
                {
                    body["nsfw"] = Util.Truthy(nsfw);
                }
                JsonElement? created = RestSync("POST",
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/channels",
                    body, "チャンネルの作成");
                if (created != null)
                {
                    CacheChannelData(created.Value, guildId);
                }
                return ChannelRecord(created, guildId);
            }
            case "create_role":
            {
                string guildId = GuildIdFor(args, context, 0);
                Value options = OptionsAt(args, 1);
                string roleName = Util.ToText(options.Get("name"));
                if (roleName.Length == 0)
                {
                    roleName = Util.ToText(ArgAt(args, 1));
                }
                JsonObject body = new JsonObject
                {
                    ["name"] = roleName,
                };
                Value? color = options.Get("color");
                if (color != null)
                {
                    body["color"] = ColorValue(color, line);
                }
                Value? permissions = options.Get("permissions");
                if (permissions != null)
                {
                    body["permissions"] =
                        PermissionBitsValue(permissions, line)
                            .ToString();
                }
                Value? hoist = options.Get("hoist");
                if (hoist != null)
                {
                    body["hoist"] = Util.Truthy(hoist);
                }
                Value? mentionable = options.Get("mentionable");
                if (mentionable != null)
                {
                    body["mentionable"] =
                        Util.Truthy(mentionable);
                }
                JsonElement? created = RestSync("POST",
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/roles",
                    body, "ロールの作成");
                return RoleRecord(created);
            }
            case "create_dm":
            case "open_dm":
            {
                string userId = IdOf(ArgAt(args, 0));
                JsonElement? channel = RestSync("POST",
                    "/users/@me/channels",
                    new JsonObject
                    {
                        ["recipient_id"] = RequireId(userId,
                            "ユーザー", line),
                    }, "DMの作成");
                if (channel != null)
                {
                    CacheChannelData(channel.Value, null);
                }
                return ChannelRecord(channel, null);
            }
            case "create_invite":
            {
                string channelId = ChannelIdFor(args, context, 0);
                Value options = OptionsAt(args, 1);
                JsonObject body = new JsonObject();
                foreach (string key in new string[]
                    { "max_age", "max_uses" })
                {
                    Value? value = options.Get(key);
                    if (value != null &&
                        value.Kind == ValueKind.Number)
                    {
                        body[key] = (int)value.Number;
                    }
                }
                Value? temporary = options.Get("temporary");
                if (temporary != null)
                {
                    body["temporary"] = Util.Truthy(temporary);
                }
                Value? unique = options.Get("unique");
                if (unique != null)
                {
                    body["unique"] = Util.Truthy(unique);
                }
                JsonElement? invite = RestSync("POST",
                    "/channels/" + RequireId(channelId,
                        "チャンネル", line) + "/invites",
                    body, "招待の作成");
                return InviteRecord(invite);
            }
            case "list_invites":
            {
                string guildId = GuildIdFor(args, context, 0);
                string channelId = IdOf(ArgAt(args, 0));
                string path = channelId.Length > 0 &&
                    _channelCache.ContainsKey(channelId)
                    ? "/channels/" + channelId + "/invites"
                    : "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/invites";
                return RecordList(RestList(path, "招待の取得"),
                    item => InviteRecord(item));
            }
            case "create_webhook":
            {
                string channelId = ChannelIdFor(args, context, 0);
                Value options = OptionsAt(args, 1);
                string webhookName = Util.ToText(
                    options.Get("name"));
                if (webhookName.Length == 0)
                {
                    webhookName = Util.ToText(ArgAt(args, 1));
                }
                JsonElement? webhook = RestSync("POST",
                    "/channels/" + RequireId(channelId,
                        "チャンネル", line) + "/webhooks",
                    new JsonObject
                    {
                        ["name"] = webhookName,
                    }, "Webhookの作成");
                return WebhookRecord(webhook);
            }
            case "list_webhooks":
            {
                string guildId = GuildIdFor(args, context, 0);
                string channelId = IdOf(ArgAt(args, 0));
                string path = channelId.Length > 0 &&
                    _channelCache.ContainsKey(channelId)
                    ? "/channels/" + channelId + "/webhooks"
                    : "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/webhooks";
                return RecordList(
                    RestList(path, "Webhookの取得"),
                    item => WebhookRecord(item));
            }
            case "create_thread":
            case "create_forum_post":
            {
                string channelId = ChannelIdFor(args, context, 0);
                Value options = OptionsAt(args, 1);
                string threadName = Util.ToText(
                    options.Get("name"));
                if (threadName.Length == 0)
                {
                    threadName = Util.ToText(ArgAt(args, 1));
                }
                JsonObject body = new JsonObject
                {
                    ["name"] = threadName,
                };
                Value? archive = options.Get(
                    "auto_archive_minutes");
                if (archive != null &&
                    archive.Kind == ValueKind.Number)
                {
                    body["auto_archive_duration"] =
                        (int)archive.Number;
                }
                Value? slowmode = options.Get("slowmode");
                if (slowmode != null &&
                    slowmode.Kind == ValueKind.Number)
                {
                    body["rate_limit_per_user"] =
                        (int)slowmode.Number;
                }
                string messageId = IdOf(
                    options.Get("message") ?? Value.Null);
                string path;
                if (name == "create_forum_post")
                {
                    Value payload = Value.NewRecord();
                    Value? attachments =
                        options.Get("attachments");
                    if (attachments != null)
                    {
                        payload.Set("attachments", attachments);
                    }
                    Value synthetic = Rec(
                        "kind", Value.FromText("send"),
                        "text", Value.FromText(
                            Util.ToText(options.Get("content"))),
                        "payload", payload);
                    body["message"] =
                        DiscordMessageJson(
                            synthetic,
                            _currentContext ?? new EventContext());
                    Value? tags = options.Get("tags");
                    if (tags != null &&
                        tags.Kind == ValueKind.List)
                    {
                        JsonArray array = new JsonArray();
                        foreach (Value tag in tags.Items)
                        {
                            array.Add(IdOf(tag));
                        }
                        body["applied_tags"] = array;
                    }
                    JsonElement? created = RestMessageSync(
                        "POST",
                        "/channels/" + RequireId(channelId,
                            "チャンネル", line) + "/threads",
                        payload, body, "投稿の作成", line);
                    if (created != null)
                    {
                        CacheChannelData(created.Value,
                            _currentContext?.GuildId);
                    }
                    return ChannelRecord(created,
                        _currentContext?.GuildId);
                }
                string type = Util.ToText(options.Get("type"));
                if (type.Length > 0)
                {
                    body["type"] = type == "private" ? 12 : 11;
                }
                Value? invitable = options.Get("invitable");
                if (invitable != null)
                {
                    body["invitable"] = Util.Truthy(invitable);
                }
                path = messageId.Length > 0
                    ? "/channels/" + RequireId(channelId,
                        "チャンネル", line) + "/messages/" +
                        messageId + "/threads"
                    : "/channels/" + RequireId(channelId,
                        "チャンネル", line) + "/threads";
                JsonElement? thread = RestSync("POST", path,
                    body, "スレッドの作成");
                if (thread != null)
                {
                    CacheChannelData(thread.Value,
                        _currentContext?.GuildId);
                }
                return ChannelRecord(thread,
                    _currentContext?.GuildId);
            }
            case "list_threads":
            {
                string guildId = GuildIdFor(args, context, 0);
                JsonElement? result = RestSync("GET",
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) +
                    "/threads/active", null,
                    "スレッドの取得");
                Value list = Value.NewList();
                JsonElement threads;
                if (result != null &&
                    result.Value.TryGetProperty("threads",
                        out threads) &&
                    threads.ValueKind == JsonValueKind.Array)
                {
                    foreach (JsonElement thread in
                        threads.EnumerateArray())
                    {
                        CacheChannelData(thread, guildId);
                        list.Items.Add(
                            ChannelRecord(thread, guildId));
                    }
                }
                return list;
            }
            case "create_forum_tag":
            case "list_forum_tags":
            {
                string channelId = ChannelIdFor(args, context, 0);
                JsonElement? channel = RestSync("GET",
                    "/channels/" + RequireId(channelId,
                        "チャンネル", line), null,
                    "チャンネルの取得");
                JsonArray tags = new JsonArray();
                JsonElement rawTags;
                if (channel != null &&
                    channel.Value.TryGetProperty("available_tags",
                        out rawTags) &&
                    rawTags.ValueKind == JsonValueKind.Array)
                {
                    foreach (JsonElement tag in
                        rawTags.EnumerateArray())
                    {
                        tags.Add(JsonNode.Parse(tag.GetRawText()));
                    }
                }
                if (name == "list_forum_tags")
                {
                    Value list = Value.NewList();
                    foreach (JsonNode? tag in tags)
                    {
                        list.Items.Add(ForumTagRecord(tag));
                    }
                    return list;
                }
                Value options = OptionsAt(args, 1);
                string tagName = Util.ToText(options.Get("name"));
                if (tagName.Length == 0)
                {
                    tagName = Util.ToText(ArgAt(args, 1));
                }
                JsonObject newTag = new JsonObject
                {
                    ["name"] = tagName,
                };
                Value? moderated = options.Get("moderated");
                if (moderated != null)
                {
                    newTag["moderated"] = Util.Truthy(moderated);
                }
                string emojiId = IdOf(options.Get("emoji") ??
                    Value.Null);
                if (emojiId.Length > 0 &&
                    emojiId.All(char.IsDigit))
                {
                    newTag["emoji_id"] = emojiId;
                }
                else if (emojiId.Length > 0)
                {
                    newTag["emoji_name"] = emojiId;
                }
                tags.Add(newTag);
                JsonElement? updated = RestSync("PATCH",
                    "/channels/" + channelId,
                    new JsonObject
                    {
                        ["available_tags"] = tags,
                    }, "タグの作成");
                JsonElement updatedTags;
                if (updated != null &&
                    updated.Value.TryGetProperty("available_tags",
                        out updatedTags) &&
                    updatedTags.ValueKind == JsonValueKind.Array)
                {
                    foreach (JsonElement tag in
                        updatedTags.EnumerateArray())
                    {
                        if (GetText(tag, "name") == tagName)
                        {
                            return ForumTagRecord(
                                JsonNode.Parse(tag.GetRawText()));
                        }
                    }
                }
                return Rec("name", Value.FromText(tagName));
            }
            case "start_stage":
            case "stage_instance":
            {
                string channelId = ChannelIdFor(args, context, 0);
                if (name == "stage_instance")
                {
                    try
                    {
                        JsonElement? stage = RestSync("GET",
                            "/stage-instances/" + RequireId(
                                channelId, "チャンネル", line),
                            null, "ステージの取得");
                        return StageRecord(stage);
                    }
                    catch (SabaException)
                    {
                        return Value.Null;
                    }
                }
                Value options = OptionsAt(args, 1);
                string topic = Util.ToText(options.Get("topic"));
                if (topic.Length == 0)
                {
                    topic = Util.ToText(ArgAt(args, 1));
                }
                JsonElement? created = RestSync("POST",
                    "/stage-instances",
                    new JsonObject
                    {
                        ["channel_id"] = RequireId(channelId,
                            "チャンネル", line),
                        ["topic"] = topic,
                        ["privacy_level"] = 2,
                    }, "ステージの開始");
                return StageRecord(created);
            }
            case "create_scheduled_event":
            case "list_scheduled_events":
            case "find_scheduled_event":
            {
                string guildId = GuildIdFor(args, context, 0);
                string basePath = "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/scheduled-events";
                if (name == "create_scheduled_event")
                {
                    Value options = OptionsAt(args, 1);
                    JsonObject body = ScheduledEventBody(options,
                        line);
                    if (!body.ContainsKey("privacy_level"))
                    {
                        body["privacy_level"] = 2;
                    }
                    JsonElement? created = RestSync("POST",
                        basePath, body, "イベントの作成");
                    return ScheduledEventRecord(created);
                }
                Value list = RecordList(
                    RestList(basePath + "?with_user_count=true",
                        "イベントの取得"),
                    item => ScheduledEventRecord(item));
                if (name == "find_scheduled_event")
                {
                    string wanted = IdOf(ArgAt(args, 1));
                    foreach (Value item in list.Items)
                    {
                        if (Util.ToText(item.Get("id")) == wanted ||
                            Util.ToText(item.Get("name")) ==
                                wanted)
                        {
                            return item;
                        }
                    }
                    return Value.Null;
                }
                return list;
            }
            case "fetch_audit_logs":
            {
                string guildId = GuildIdFor(args, context, 0);
                Value options = OptionsAt(args, 1);
                Dictionary<string, string> parameters =
                    new Dictionary<string, string>();
                Value? limit = options.Get("limit");
                parameters["limit"] = limit != null &&
                    limit.Kind == ValueKind.Number
                    ? ((int)limit.Number).ToString()
                    : "50";
                string userId = IdOf(options.Get("user") ??
                    Value.Null);
                if (userId.Length > 0)
                {
                    parameters["user_id"] = userId;
                }
                Value? actionType = options.Get("action_type");
                if (actionType != null &&
                    actionType.Kind == ValueKind.Number)
                {
                    parameters["action_type"] =
                        ((int)actionType.Number).ToString();
                }
                JsonElement? result = RestSync("GET",
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/audit-logs" +
                    QueryString(parameters), null,
                    "監査ログの取得");
                Value list = Value.NewList();
                JsonElement entries;
                if (result != null &&
                    result.Value.TryGetProperty("audit_log_entries",
                        out entries) &&
                    entries.ValueKind == JsonValueKind.Array)
                {
                    foreach (JsonElement entry in
                        entries.EnumerateArray())
                    {
                        list.Items.Add(AuditEntryRecord(entry));
                    }
                }
                return list;
            }
            case "create_automod_rule":
            case "list_automod_rules":
            {
                string guildId = GuildIdFor(args, context, 0);
                string basePath = "/guilds/" + RequireId(guildId,
                    "サーバー", line) +
                    "/auto-moderation/rules";
                if (name == "create_automod_rule")
                {
                    JsonElement? created = RestSync("POST",
                        basePath,
                        AutomodRuleBody(OptionsAt(args, 1), line),
                        "AutoModルールの作成");
                    return AutomodRuleRecord(created);
                }
                return RecordList(
                    RestList(basePath, "AutoModルールの取得"),
                    item => AutomodRuleRecord(item));
            }
            case "create_emoji":
            case "list_emojis":
            case "find_emoji":
            case "guild_emoji":
            case "emoji_mention":
            {
                string guildId = GuildIdFor(args, context, 0);
                if (name == "create_emoji")
                {
                    Value options = OptionsAt(args, 1);
                    string emojiName = Util.ToText(
                        options.Get("name"));
                    if (emojiName.Length == 0)
                    {
                        emojiName = Util.ToText(ArgAt(args, 1));
                    }
                    string image = Util.ToText(
                        options.Get("image"));
                    if (image.Length == 0)
                    {
                        image = Util.ToText(options.Get("path"));
                    }
                    if (image.Length == 0)
                    {
                        image = Util.ToText(ArgAt(args, 2));
                    }
                    JsonElement? created = RestSync("POST",
                        "/guilds/" + RequireId(guildId,
                            "サーバー", line) + "/emojis",
                        new JsonObject
                        {
                            ["name"] = emojiName,
                            ["image"] = image.StartsWith("data:",
                                    StringComparison.Ordinal)
                                ? image
                                : DataUriFor(image, line,
                                    "絵文字",
                                    new string[]
                                    {
                                        ".png", ".jpg", ".jpeg",
                                        ".gif", ".webp",
                                    }),
                        }, "絵文字の作成");
                    return EmojiRecord(created);
                }
                Value list = RecordList(RestList(
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/emojis",
                    "絵文字の取得"),
                    item => EmojiRecord(item));
                if (name == "list_emojis")
                {
                    return list;
                }
                string wanted = IdOf(ArgAt(args, 1));
                if (wanted.Length == 0)
                {
                    wanted = IdOf(ArgAt(args, 0));
                }
                foreach (Value item in list.Items)
                {
                    if (Util.ToText(item.Get("id")) == wanted ||
                        Util.ToText(item.Get("name")) == wanted)
                    {
                        return name == "emoji_mention"
                            ? item.Get("mention") ??
                                Value.FromText(wanted)
                            : item;
                    }
                }
                return name == "emoji_mention"
                    ? Value.FromText(wanted)
                    : Value.Null;
            }
            case "create_sticker":
            case "list_stickers":
            case "find_sticker":
            {
                string guildId = GuildIdFor(args, context, 0);
                if (name == "create_sticker")
                {
                    Value options = OptionsAt(args, 1);
                    string stickerName = Util.ToText(
                        options.Get("name"));
                    if (stickerName.Length == 0)
                    {
                        stickerName = Util.ToText(ArgAt(args, 1));
                    }
                    string path = Util.ToText(options.Get("path"));
                    if (path.Length == 0)
                    {
                        path = Util.ToText(options.Get("file"));
                    }
                    if (path.Length == 0)
                    {
                        path = Util.ToText(ArgAt(args, 2));
                    }
                    string full = ValidateLocalPath(path, line,
                        "スタンプ");
                    string ext = Path.GetExtension(full)
                        .ToLowerInvariant();
                    if (ext != ".png" && ext != ".apng" &&
                        ext != ".gif" && ext != ".json")
                    {
                        throw new SabaException(line +
                            "行目: スタンプの拡張子「" + ext +
                            "」は使えません。");
                    }
                    byte[] data = File.ReadAllBytes(full);
                    if (data.Length > 512000)
                    {
                        throw new SabaException(line +
                            "行目: スタンプが大きすぎます" +
                            "（512KBまで）。");
                    }
                    JsonObject payload = new JsonObject
                    {
                        ["name"] = stickerName,
                        ["description"] = Util.ToText(
                            options.Get("description")),
                        ["tags"] = Util.ToText(
                            options.Get("tags")),
                    };
                    JsonElement? created = RestFormMultipartSync(
                        "/guilds/" + RequireId(guildId,
                            "サーバー", line) + "/stickers",
                        payload,
                        new AttachmentFile
                        {
                            Filename = Path.GetFileName(full),
                            Data = data,
                        }, "スタンプの作成");
                    return StickerRecord(created);
                }
                Value list = RecordList(RestList(
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/stickers",
                    "スタンプの取得"),
                    item => StickerRecord(item));
                if (name == "list_stickers")
                {
                    return list;
                }
                string wanted = IdOf(ArgAt(args, 1));
                foreach (Value item in list.Items)
                {
                    if (Util.ToText(item.Get("id")) == wanted ||
                        Util.ToText(item.Get("name")) == wanted)
                    {
                        return item;
                    }
                }
                return Value.Null;
            }
            case "create_soundboard_sound":
            case "list_soundboard_sounds":
            case "find_soundboard_sound":
            {
                string guildId = GuildIdFor(args, context, 0);
                string basePath = "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/soundboard-sounds";
                if (name == "create_soundboard_sound")
                {
                    Value options = OptionsAt(args, 1);
                    string soundName = Util.ToText(
                        options.Get("name"));
                    if (soundName.Length == 0)
                    {
                        soundName = Util.ToText(ArgAt(args, 1));
                    }
                    string path = Util.ToText(options.Get("path"));
                    if (path.Length == 0)
                    {
                        path = Util.ToText(options.Get("file"));
                    }
                    if (path.Length == 0)
                    {
                        path = Util.ToText(ArgAt(args, 2));
                    }
                    JsonObject body = new JsonObject
                    {
                        ["name"] = soundName,
                        ["sound"] = DataUriFor(path, line,
                            "サウンド",
                            new string[] { ".mp3", ".ogg" }),
                    };
                    Value? volume = options.Get("volume");
                    if (volume != null &&
                        volume.Kind == ValueKind.Number)
                    {
                        body["volume"] = volume.Number;
                    }
                    string emojiId = IdOf(
                        options.Get("emoji") ?? Value.Null);
                    if (emojiId.Length > 0 &&
                        emojiId.All(char.IsDigit))
                    {
                        body["emoji_id"] = emojiId;
                    }
                    else if (emojiId.Length > 0)
                    {
                        body["emoji_name"] = emojiId;
                    }
                    JsonElement? created = RestSync("POST",
                        basePath, body, "サウンドの作成");
                    return SoundboardRecord(created);
                }
                JsonElement? result = RestSync("GET", basePath,
                    null, "サウンドの取得");
                Value list = Value.NewList();
                JsonElement items;
                if (result != null &&
                    result.Value.ValueKind == JsonValueKind.Array)
                {
                    foreach (JsonElement item in
                        result.Value.EnumerateArray())
                    {
                        list.Items.Add(SoundboardRecord(item));
                    }
                }
                else if (result != null &&
                    result.Value.TryGetProperty("items",
                        out items) &&
                    items.ValueKind == JsonValueKind.Array)
                {
                    foreach (JsonElement item in
                        items.EnumerateArray())
                    {
                        list.Items.Add(SoundboardRecord(item));
                    }
                }
                if (name == "list_soundboard_sounds")
                {
                    return list;
                }
                string wanted = IdOf(ArgAt(args, 1));
                foreach (Value item in list.Items)
                {
                    if (Util.ToText(item.Get("id")) == wanted ||
                        Util.ToText(item.Get("name")) == wanted)
                    {
                        return item;
                    }
                }
                return Value.Null;
            }
            case "reaction_users":
            case "list_reaction_users":
            {
                string channelId = ChannelIdFor(args, context, 0);
                string messageId = IdOf(ArgAt(args, 1));
                if (messageId.Length == 0)
                {
                    messageId = ContextId(context, "message");
                }
                Value emoji = ArgAt(args, 2);
                if (emoji.Kind == ValueKind.Null)
                {
                    Value? reactionValue;
                    context.TryGetValue("reaction",
                        out reactionValue);
                    emoji = reactionValue?.Get("emoji") ??
                        Value.FromText("");
                }
                string segment = EmojiSegment(emoji);
                List<JsonElement> users = RestList(
                    "/channels/" + RequireId(channelId,
                        "チャンネル", line) + "/messages/" +
                    RequireId(messageId, "メッセージ", line) +
                    "/reactions/" +
                    Uri.EscapeDataString(segment) +
                    "?limit=100", "リアクションの取得");
                return RecordList(users,
                    item => UserRecord(item));
            }
            case "list_channel_overwrites":
            {
                string channelId = ChannelIdFor(args, context, 0);
                JsonElement? channel = RestSync("GET",
                    "/channels/" + RequireId(channelId,
                        "チャンネル", line), null,
                    "チャンネルの取得");
                Value record = ChannelRecord(channel,
                    _currentContext?.GuildId);
                return record.Get("overwrites") ??
                    Value.NewList();
            }
            default:
                throw new SabaException(line + "行目: 組み込み「" +
                    name + "」は実接続で未対応です。");
        }
    }

    private static Value WebhookRecord(JsonElement? raw)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Value.NewRecord();
        }
        JsonElement webhook = raw.Value;
        string id = GetText(webhook, "id");
        string token = GetText(webhook, "token");
        return Rec(
            "id", Value.FromText(id),
            "name", Value.FromText(GetText(webhook, "name")),
            "kind", Value.FromText("webhook"),
            "channel_id",
                TextOrNull(GetText(webhook, "channel_id")),
            "guild_id", TextOrNull(GetText(webhook, "guild_id")),
            "token", TextOrNull(token),
            "url", Value.FromText(token.Length > 0
                ? "https://discord.com/api/webhooks/" + id +
                    "/" + token
                : ""));
    }

    private static Value ForumTagRecord(JsonNode? raw)
    {
        if (raw is not JsonObject tag)
        {
            return Value.NewRecord();
        }
        bool moderated = false;
        try
        {
            moderated = tag["moderated"]?.GetValue<bool>() ??
                false;
        }
        catch (Exception)
        {
            moderated = false;
        }
        return Rec(
            "id", Value.FromText(NodeText(tag, "id")),
            "name", Value.FromText(NodeText(tag, "name")),
            "kind", Value.FromText("forum_tag"),
            "moderated", Value.FromBool(moderated),
            "emoji_id", TextOrNull(NodeText(tag, "emoji_id")),
            "emoji_name",
                TextOrNull(NodeText(tag, "emoji_name")));
    }

    private static Value StageRecord(JsonElement? raw)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Value.NewRecord();
        }
        JsonElement stage = raw.Value;
        return Rec(
            "id", Value.FromText(GetText(stage, "id")),
            "channel_id",
                TextOrNull(GetText(stage, "channel_id")),
            "topic", Value.FromText(GetText(stage, "topic")),
            "kind", Value.FromText("stage"));
    }

    private static Value ScheduledEventRecord(JsonElement? raw)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Value.NewRecord();
        }
        JsonElement item = raw.Value;
        int status = GetInt(item, "status") ?? 1;
        int entityType = GetInt(item, "entity_type") ?? 3;
        JsonElement metadata;
        string location = item.TryGetProperty("entity_metadata",
                out metadata)
            ? GetText(metadata, "location")
            : "";
        return Rec(
            "id", Value.FromText(GetText(item, "id")),
            "name", Value.FromText(GetText(item, "name")),
            "kind", Value.FromText("scheduled_event"),
            "description",
                TextOrNull(GetText(item, "description")),
            "channel_id", TextOrNull(GetText(item, "channel_id")),
            "guild_id", TextOrNull(GetText(item, "guild_id")),
            "entity_type", Value.FromText(entityType == 1
                ? "stage"
                : entityType == 2 ? "voice" : "external"),
            "status", Value.FromText(status == 2
                ? "active"
                : status == 3
                    ? "completed"
                    : status == 4 ? "canceled" : "scheduled"),
            "start_at",
                TextOrNull(GetText(item, "scheduled_start_time")),
            "end_at",
                TextOrNull(GetText(item, "scheduled_end_time")),
            "location", TextOrNull(location),
            "user_count",
                Value.FromNumber(GetInt(item, "user_count") ?? 0));
    }

    private static Value AuditEntryRecord(JsonElement raw)
    {
        return Rec(
            "id", Value.FromText(GetText(raw, "id")),
            "kind", Value.FromText("audit_log_entry"),
            "action_type",
                Value.FromNumber(GetInt(raw, "action_type") ?? 0),
            "user_id", TextOrNull(GetText(raw, "user_id")),
            "target_id", TextOrNull(GetText(raw, "target_id")),
            "reason", TextOrNull(GetText(raw, "reason")));
    }

    private static Value AutomodRuleRecord(JsonElement? raw)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Value.NewRecord();
        }
        JsonElement rule = raw.Value;
        int trigger = GetInt(rule, "trigger_type") ?? 1;
        return Rec(
            "id", Value.FromText(GetText(rule, "id")),
            "name", Value.FromText(GetText(rule, "name")),
            "kind", Value.FromText("automod_rule"),
            "guild_id", TextOrNull(GetText(rule, "guild_id")),
            "enabled", Value.FromBool(GetBool(rule, "enabled")),
            "event_type", Value.FromText(
                (GetInt(rule, "event_type") ?? 1) == 2
                    ? "member_update"
                    : "message_send"),
            "trigger", Value.FromText(trigger == 3
                ? "spam"
                : trigger == 5
                    ? "mention_spam"
                    : trigger == 6
                        ? "member_profile"
                        : "keyword"));
    }

    private static Value SoundboardRecord(JsonElement? raw)
    {
        if (raw == null ||
            raw.Value.ValueKind != JsonValueKind.Object)
        {
            return Value.NewRecord();
        }
        JsonElement sound = raw.Value;
        JsonElement volume;
        double volumeValue = sound.TryGetProperty("volume",
                out volume) &&
            volume.ValueKind == JsonValueKind.Number
            ? volume.GetDouble()
            : 1.0;
        return Rec(
            "id", Value.FromText(GetText(sound, "sound_id")),
            "name", Value.FromText(GetText(sound, "name")),
            "kind", Value.FromText("soundboard_sound"),
            "guild_id", TextOrNull(GetText(sound, "guild_id")),
            "volume", Value.FromNumber(volumeValue),
            "emoji_id", TextOrNull(GetText(sound, "emoji_id")),
            "emoji_name",
                TextOrNull(GetText(sound, "emoji_name")));
    }

    // 📌 action文の実接続
    public void HostAction(string name, List<Value> args,
        Value options, Value payload,
        Dictionary<string, Value> context, int line)
    {
        string guildId = _currentContext?.GuildId ??
            ContextId(context, "guild");
        string channelId = _currentContext?.ChannelId ??
            ContextId(context, "channel");
        string reason = Util.ToText(options.Get("reason"));
        JsonObject ReasonBody()
        {
            JsonObject body = new JsonObject();
            if (reason.Length > 0)
            {
                body["reason"] = reason;
            }
            return body;
        }
        string TargetId(int index)
        {
            return IdOf(ArgAt(args, index));
        }
        switch (name)
        {
            case "leave_guild":
            {
                string target = TargetId(0);
                if (target.Length == 0)
                {
                    target = guildId;
                }
                if (target != guildId || guildId.Length == 0)
                {
                    throw new SabaException(line +
                        "行目: leave_guildは現在処理中の" +
                        "サーバーだけ退出できます。");
                }
                if (reason.Length < 1 || reason.Length > 512)
                {
                    throw new SabaException(line +
                        "行目: leave_guildにはreason" +
                        "（1〜512文字）が必要です。");
                }
                RestSync("DELETE", "/users/@me/guilds/" + target,
                    null, "サーバーからの退出");
                _guildIds.Remove(target);
                _guildCache.Remove(target);
                _readyGuildIds.Remove(target);
                return;
            }
            case "kick":
            case "ban":
            case "unban":
            {
                string userId = RequireId(TargetId(0),
                    "ユーザー", line);
                string path = "/guilds/" + RequireId(guildId,
                    "サーバー", line) +
                    (name == "kick"
                        ? "/members/"
                        : "/bans/") + userId;
                if (name == "ban")
                {
                    JsonObject body = ReasonBody();
                    Value? days = options.Get("delete_days");
                    if (days == null)
                    {
                        days = options.Get("delete_message_days");
                    }
                    if (days != null &&
                        days.Kind == ValueKind.Number)
                    {
                        int value = (int)days.Number;
                        if (value < 0 || value > 7)
                        {
                            throw new SabaException(line +
                                "行目: delete_daysは0〜7で" +
                                "指定してください。");
                        }
                        body["delete_message_seconds"] =
                            value * 86400;
                    }
                    RestSync("PUT", path, body, "BAN");
                }
                else
                {
                    RestSync("DELETE", path, null,
                        name == "kick" ? "キック" : "BAN解除");
                }
                return;
            }
            case "timeout":
            case "remove_timeout":
            {
                string userId = RequireId(TargetId(0),
                    "ユーザー", line);
                JsonObject body = new JsonObject();
                if (name == "timeout")
                {
                    double minutes = 0;
                    foreach (KeyValuePair<string, double> entry in
                        new Dictionary<string, double>
                        {
                            { "minutes", 1 },
                            { "hours", 60 },
                            { "days", 1440 },
                            { "duration_minutes", 1 },
                        })
                    {
                        Value? value = options.Get(entry.Key);
                        if (value != null &&
                            value.Kind == ValueKind.Number)
                        {
                            minutes += value.Number * entry.Value;
                        }
                    }
                    if (minutes < 1 || minutes > 40320)
                    {
                        throw new SabaException(line +
                            "行目: timeoutは1分〜28日で" +
                            "指定してください。");
                    }
                    body["communication_disabled_until"] =
                        DateTimeOffset.UtcNow
                            .AddMinutes(minutes)
                            .ToString("o");
                }
                else
                {
                    body["communication_disabled_until"] = null;
                }
                RestSync("PATCH", "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/members/" + userId,
                    body, "タイムアウト");
                return;
            }
            case "add_role":
            case "remove_role":
            {
                string userId = RequireId(TargetId(0),
                    "ユーザー", line);
                string roleId = RequireId(TargetId(1),
                    "ロール", line);
                RestSync(name == "add_role" ? "PUT" : "DELETE",
                    "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/members/" + userId +
                    "/roles/" + roleId, null, "ロールの変更");
                return;
            }
            case "delete_role":
                RestSync("DELETE", "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/roles/" +
                    RequireId(TargetId(0), "ロール", line),
                    null, "ロールの削除");
                return;
            case "edit_role":
            {
                JsonObject body = new JsonObject();
                string roleName = Util.ToText(
                    options.Get("name"));
                if (roleName.Length > 0)
                {
                    if (roleName.Length > 100)
                    {
                        throw new SabaException(line +
                            "行目: ロール名は100文字までです。");
                    }
                    body["name"] = roleName;
                }
                Value? color = options.Get("color");
                if (color != null)
                {
                    body["color"] = ColorValue(color, line);
                }
                Value? position = options.Get("position");
                if (position != null &&
                    position.Kind == ValueKind.Number)
                {
                    int value = (int)position.Number;
                    if (value < 0 || value > 1000)
                    {
                        throw new SabaException(line +
                            "行目: positionは0〜1000で" +
                            "指定してください。");
                    }
                    body["position"] = value;
                }
                foreach (string key in new string[]
                    { "hoist", "mentionable" })
                {
                    Value? value = options.Get(key);
                    if (value != null)
                    {
                        body[key] = Util.Truthy(value);
                    }
                }
                Value? permissions = options.Get("permissions");
                if (permissions != null)
                {
                    body["permissions"] =
                        PermissionBitsValue(permissions, line)
                            .ToString();
                }
                RestSync("PATCH", "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/roles/" +
                    RequireId(TargetId(0), "ロール", line),
                    body, "ロールの編集");
                return;
            }
            case "delete_channel":
            case "delete_thread":
            {
                string target = TargetId(0);
                if (target.Length == 0)
                {
                    target = channelId;
                }
                RestSync("DELETE", "/channels/" + RequireId(
                    target, "チャンネル", line), null,
                    "チャンネルの削除");
                _channelCache.Remove(target);
                return;
            }
            case "rename_channel":
            case "set_topic":
            case "edit_channel":
            case "edit_thread":
            {
                string target = TargetId(0);
                if (target.Length == 0)
                {
                    target = channelId;
                }
                JsonObject body = new JsonObject();
                string channelName = name == "rename_channel"
                    ? Util.ToText(ArgAt(args, 1))
                    : Util.ToText(options.Get("name"));
                if (channelName.Length > 0)
                {
                    if (channelName.Length > 100)
                    {
                        throw new SabaException(line +
                            "行目: チャンネル名は100文字までです。");
                    }
                    body["name"] = channelName;
                }
                string topic = name == "set_topic"
                    ? Util.ToText(ArgAt(args, 1))
                    : Util.ToText(options.Get("topic"));
                if (topic.Length > 0 ||
                    options.Get("topic") != null)
                {
                    if (topic.Length > 1024)
                    {
                        throw new SabaException(line +
                            "行目: トピックは1024文字までです。");
                    }
                    body["topic"] = topic;
                }
                Value? slowmode = options.Get("slowmode");
                if (slowmode != null &&
                    slowmode.Kind == ValueKind.Number)
                {
                    int value = (int)slowmode.Number;
                    if (value < 0 || value > 21600)
                    {
                        throw new SabaException(line +
                            "行目: slowmodeは0〜21600秒で" +
                            "指定してください。");
                    }
                    body["rate_limit_per_user"] = value;
                }
                Value? position = options.Get("position");
                if (position != null &&
                    position.Kind == ValueKind.Number)
                {
                    body["position"] = (int)position.Number;
                }
                string category = IdOf(options.Get("category") ??
                    Value.Null);
                if (category.Length > 0)
                {
                    body["parent_id"] = category;
                }
                foreach (string key in new string[]
                    { "nsfw", "archived", "locked", "invitable",
                        "pinned", "require_tag" })
                {
                    Value? value = options.Get(key);
                    if (value != null)
                    {
                        body[key] = Util.Truthy(value);
                    }
                }
                Value? archive = options.Get(
                    "auto_archive_minutes");
                if (archive != null &&
                    archive.Kind == ValueKind.Number)
                {
                    int value = (int)archive.Number;
                    if (value != 60 && value != 1440 &&
                        value != 4320 && value != 10080)
                    {
                        throw new SabaException(line +
                            "行目: auto_archive_minutesは" +
                            "60/1440/4320/10080のいずれかです。");
                    }
                    body["auto_archive_duration"] = value;
                }
                Value? tags = options.Get("tags");
                if (tags != null && tags.Kind == ValueKind.List)
                {
                    JsonArray array = new JsonArray();
                    foreach (Value tag in tags.Items)
                    {
                        array.Add(IdOf(tag));
                    }
                    body["applied_tags"] = array;
                }
                RestSync("PATCH", "/channels/" + RequireId(
                    target, "チャンネル", line), body,
                    "チャンネルの編集");
                return;
            }
            case "pin":
            case "unpin":
            {
                string targetChannel = TargetId(0);
                string messageId = TargetId(1);
                if (messageId.Length == 0)
                {
                    messageId = targetChannel;
                    targetChannel = channelId;
                }
                RestSync(name == "pin" ? "PUT" : "DELETE",
                    "/channels/" + RequireId(targetChannel,
                        "チャンネル", line) + "/pins/" +
                    RequireId(messageId, "メッセージ", line),
                    null, "ピン留め");
                return;
            }
            case "delete_message":
            {
                string targetChannel = TargetId(0);
                string messageId = TargetId(1);
                if (messageId.Length == 0)
                {
                    messageId = targetChannel;
                    targetChannel = channelId;
                }
                double delay = 0;
                Value? delayValue = options.Get("delay");
                if (delayValue != null &&
                    delayValue.Kind == ValueKind.Number)
                {
                    delay = delayValue.Number;
                }
                if (delay < 0 || delay > 3600)
                {
                    throw new SabaException(line +
                        "行目: delayは0〜3600秒で" +
                        "指定してください。");
                }
                string path = "/channels/" + RequireId(
                    targetChannel, "チャンネル", line) +
                    "/messages/" + RequireId(messageId,
                        "メッセージ", line);
                if (delay > 0)
                {
                    _ = Task.Run(async () =>
                    {
                        await Task.Delay(
                            TimeSpan.FromSeconds(delay));
                        try
                        {
                            await RestAsync(HttpMethod.Delete, path, null,
                                "メッセージの削除");
                        }
                        catch (Exception ex)
                        {
                            Console.Error.WriteLine(
                                "メッセージの削除に失敗しました: " +
                                ex.Message);
                        }
                    });
                }
                else
                {
                    RestSync("DELETE", path, null,
                        "メッセージの削除");
                }
                return;
            }
            case "end_poll":
            {
                string targetChannel = TargetId(0);
                string messageId = TargetId(1);
                if (messageId.Length == 0)
                {
                    messageId = targetChannel;
                    targetChannel = channelId;
                }
                RestSync("POST", "/channels/" + RequireId(
                    targetChannel, "チャンネル", line) +
                    "/polls/" + RequireId(messageId,
                        "メッセージ", line) + "/expire",
                    new JsonObject(), "投票の終了");
                return;
            }
            case "add_reaction":
            case "remove_reaction":
            case "remove_user_reaction":
            {
                string targetChannel = TargetId(0);
                string messageId = TargetId(1);
                Value emoji = ArgAt(args, 2);
                string userId = "@me";
                if (name == "remove_user_reaction")
                {
                    userId = RequireId(TargetId(3), "ユーザー",
                        line);
                }
                if (messageId.Length == 0 ||
                    emoji.Kind == ValueKind.Null)
                {
                    messageId = targetChannel;
                    targetChannel = channelId;
                    emoji = ArgAt(args, 1);
                }
                RestSync(name == "add_reaction" ? "PUT" : "DELETE",
                    "/channels/" + RequireId(targetChannel,
                        "チャンネル", line) + "/messages/" +
                    RequireId(messageId, "メッセージ", line) +
                    "/reactions/" + Uri.EscapeDataString(
                        EmojiSegment(emoji)) + "/" + userId,
                    null, "リアクション");
                return;
            }
            case "clear_reactions":
            case "clear_reaction":
            {
                string targetChannel = TargetId(0);
                string messageId = TargetId(1);
                Value emoji = ArgAt(args, 2);
                if (messageId.Length == 0)
                {
                    messageId = targetChannel;
                    targetChannel = channelId;
                    emoji = ArgAt(args, 1);
                }
                string path = "/channels/" + RequireId(
                    targetChannel, "チャンネル", line) +
                    "/messages/" + RequireId(messageId,
                        "メッセージ", line) + "/reactions";
                if (name == "clear_reaction" &&
                    emoji.Kind != ValueKind.Null)
                {
                    path += "/" + Uri.EscapeDataString(
                        EmojiSegment(emoji));
                }
                RestSync("DELETE", path, null,
                    "リアクションの削除");
                return;
            }
            case "send_dm":
            {
                string userId = RequireId(TargetId(0),
                    "ユーザー", line);
                JsonElement? channel = RestSync("POST",
                    "/users/@me/channels",
                    new JsonObject
                    {
                        ["recipient_id"] = userId,
                    }, "DMの作成");
                string dmChannel = channel == null
                    ? ""
                    : GetText(channel.Value, "id");
                Value synthetic = Rec(
                    "kind", Value.FromText("send"),
                    "text", ArgAt(args, 1),
                    "payload", payload);
                RestMessageSync("POST", "/channels/" + RequireId(
                    dmChannel, "DMチャンネル", line) +
                    "/messages", payload,
                    DiscordMessageJson(
                        synthetic,
                        _currentContext ?? new EventContext()),
                    "DMの送信",
                    line);
                return;
            }
            case "send_sticker":
            {
                string targetChannel = TargetId(0);
                string stickerId = TargetId(1);
                if (stickerId.Length == 0)
                {
                    stickerId = targetChannel;
                    targetChannel = channelId;
                }
                RestSync("POST", "/channels/" + RequireId(
                    targetChannel, "チャンネル", line) +
                    "/messages",
                    new JsonObject
                    {
                        ["sticker_ids"] = new JsonArray
                        {
                            RequireId(stickerId, "スタンプ",
                                line),
                        },
                    }, "スタンプの送信");
                return;
            }
            case "set_nickname":
            {
                string userId = TargetId(0);
                string nick = Util.ToText(ArgAt(args, 1));
                if (args.Count < 2)
                {
                    nick = userId;
                    userId = _currentContext?.UserId ?? "";
                }
                if (nick.Length > 32)
                {
                    throw new SabaException(line +
                        "行目: ニックネームは32文字までです。");
                }
                string path = userId == _botUserId
                    ? "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/members/@me"
                    : "/guilds/" + RequireId(guildId,
                        "サーバー", line) + "/members/" +
                        RequireId(userId, "ユーザー", line);
                RestSync("PATCH", path,
                    new JsonObject { ["nick"] = nick },
                    "ニックネームの変更");
                return;
            }
            case "set_channel_overwrite":
            case "edit_channel_overwrite":
            case "clear_channel_overwrite":
            {
                string targetChannel = TargetId(0);
                string targetId = TargetId(1);
                if (targetId.Length == 0)
                {
                    targetId = targetChannel;
                    targetChannel = channelId;
                }
                string path = "/channels/" + RequireId(
                    targetChannel, "チャンネル", line) +
                    "/permissions/" + RequireId(targetId,
                        "対象", line);
                if (name == "clear_channel_overwrite")
                {
                    RestSync("DELETE", path, null,
                        "権限上書きの削除");
                    return;
                }
                Value? allow = options.Get("allow");
                Value? deny = options.Get("deny");
                if (allow == null && deny == null)
                {
                    throw new SabaException(line +
                        "行目: allowかdenyのどちらかが必要です。");
                }
                ulong allowBits = allow == null
                    ? 0
                    : PermissionBitsValue(allow, line);
                ulong denyBits = deny == null
                    ? 0
                    : PermissionBitsValue(deny, line);
                if ((allowBits & denyBits) != 0)
                {
                    throw new SabaException(line +
                        "行目: allowとdenyに同じ権限は" +
                        "指定できません。");
                }
                string type = Util.ToText(options.Get("type"));
                RestSync("PUT", path,
                    new JsonObject
                    {
                        ["allow"] = allowBits.ToString(),
                        ["deny"] = denyBits.ToString(),
                        ["type"] = type == "member" ? 1 : 0,
                    }, "権限上書き");
                return;
            }
            case "sync_channel_permissions":
            {
                string target = TargetId(0);
                if (target.Length == 0)
                {
                    target = channelId;
                }
                JsonElement? channel = RestSync("GET",
                    "/channels/" + RequireId(target,
                        "チャンネル", line), null,
                    "チャンネルの取得");
                string parentId = channel == null
                    ? ""
                    : GetText(channel.Value, "parent_id");
                if (parentId.Length == 0)
                {
                    throw new SabaException(line +
                        "行目: 親カテゴリーがありません。");
                }
                JsonElement? parent = RestSync("GET",
                    "/channels/" + parentId, null,
                    "カテゴリーの取得");
                JsonArray overwrites = new JsonArray();
                JsonElement raw;
                if (parent != null &&
                    parent.Value.TryGetProperty(
                        "permission_overwrites", out raw) &&
                    raw.ValueKind == JsonValueKind.Array)
                {
                    foreach (JsonElement item in
                        raw.EnumerateArray())
                    {
                        overwrites.Add(
                            JsonNode.Parse(item.GetRawText()));
                    }
                }
                RestSync("PATCH", "/channels/" + target,
                    new JsonObject
                    {
                        ["permission_overwrites"] = overwrites,
                    }, "権限の同期");
                return;
            }
            case "lock_channel":
            case "unlock_channel":
            {
                string target = TargetId(0);
                if (target.Length == 0)
                {
                    target = channelId;
                }
                JsonElement? channel = RestSync("GET",
                    "/channels/" + RequireId(target,
                        "チャンネル", line), null,
                    "チャンネルの取得");
                string channelGuild = channel == null
                    ? guildId
                    : GetText(channel.Value, "guild_id");
                if (channelGuild.Length == 0)
                {
                    channelGuild = guildId;
                }
                ulong sendMessages = 1UL << 11;
                ulong allow = 0;
                ulong deny = 0;
                JsonElement raw;
                if (channel != null &&
                    channel.Value.TryGetProperty(
                        "permission_overwrites", out raw) &&
                    raw.ValueKind == JsonValueKind.Array)
                {
                    foreach (JsonElement item in
                        raw.EnumerateArray())
                    {
                        if (GetText(item, "id") == channelGuild)
                        {
                            ulong.TryParse(GetText(item, "allow"),
                                out allow);
                            ulong.TryParse(GetText(item, "deny"),
                                out deny);
                        }
                    }
                }
                if (name == "lock_channel")
                {
                    allow &= ~sendMessages;
                    deny |= sendMessages;
                }
                else
                {
                    deny &= ~sendMessages;
                }
                RestSync("PUT", "/channels/" + target +
                    "/permissions/" + RequireId(channelGuild,
                        "サーバー", line),
                    new JsonObject
                    {
                        ["allow"] = allow.ToString(),
                        ["deny"] = deny.ToString(),
                        ["type"] = 0,
                    }, "チャンネルのロック");
                return;
            }
            case "delete_invite":
            {
                string code = TargetId(0);
                if (code.Contains("/"))
                {
                    code = code.Substring(
                        code.LastIndexOf('/') + 1);
                }
                RestSync("DELETE", "/invites/" + RequireId(code,
                    "招待", line), null, "招待の削除");
                return;
            }
            case "delete_webhook":
            case "edit_webhook":
            case "send_webhook":
            {
                string webhookId = TargetId(0);
                string token = Util.ToText(options.Get("token"));
                Value first = ArgAt(args, 0);
                if (first.Kind == ValueKind.Record)
                {
                    token = Util.ToText(first.Get("token"));
                }
                if (name == "send_webhook")
                {
                    string text = Util.ToText(ArgAt(args, 1));
                    string username = Util.ToText(
                        options.Get("username"));
                    if (username.Length > 80)
                    {
                        throw new SabaException(line +
                            "行目: usernameは80文字までです。");
                    }
                    string avatarUrl = Util.ToText(
                        options.Get("avatar_url"));
                    if (avatarUrl.Length > 0 &&
                        !avatarUrl.StartsWith("https://",
                            StringComparison.Ordinal))
                    {
                        throw new SabaException(line +
                            "行目: avatar_urlはhttpsで" +
                            "指定してください。");
                    }
                    Value synthetic = Rec(
                        "kind", Value.FromText("send"),
                        "text", Value.FromText(text),
                        "payload", payload);
                    JsonObject body =
                        DiscordMessageJson(
                            synthetic,
                            _currentContext ?? new EventContext());
                    if (username.Length > 0)
                    {
                        body["username"] = username;
                    }
                    if (avatarUrl.Length > 0)
                    {
                        body["avatar_url"] = avatarUrl;
                    }
                    RestMessageSync("POST", "/webhooks/" +
                        RequireId(webhookId, "Webhook", line) +
                        "/" + RequireId(token,
                            "Webhookトークン", line),
                        payload, body, "Webhookの送信", line);
                    return;
                }
                string path = "/webhooks/" + RequireId(webhookId,
                    "Webhook", line) +
                    (token.Length > 0 ? "/" + token : "");
                if (name == "delete_webhook")
                {
                    RestSync("DELETE", path, null,
                        "Webhookの削除");
                    return;
                }
                JsonObject editBody = new JsonObject();
                string webhookName = Util.ToText(
                    options.Get("name"));
                if (webhookName.Length > 0)
                {
                    if (webhookName.Length > 80)
                    {
                        throw new SabaException(line +
                            "行目: Webhook名は80文字までです。");
                    }
                    editBody["name"] = webhookName;
                }
                string editChannel = IdOf(
                    options.Get("channel") ?? Value.Null);
                if (editChannel.Length > 0)
                {
                    editBody["channel_id"] = editChannel;
                }
                RestSync("PATCH", path, editBody,
                    "Webhookの編集");
                return;
            }
            case "set_presence":
            {
                string status = Util.ToText(
                    options.Get("status"));
                if (status.Length == 0)
                {
                    status = Util.ToText(ArgAt(args, 0));
                }
                if (status.Length == 0)
                {
                    status = "online";
                }
                if (status != "online" && status != "idle" &&
                    status != "dnd" && status != "invisible" &&
                    status != "offline")
                {
                    throw new SabaException(line +
                        "行目: statusが正しくありません。");
                }
                string activity = Util.ToText(
                    options.Get("activity"));
                string text = Util.ToText(options.Get("text"));
                if (text.Length == 0)
                {
                    text = Util.ToText(ArgAt(args, 1));
                }
                string url = Util.ToText(options.Get("url"));
                if (activity == "streaming" &&
                    !url.StartsWith("https://",
                        StringComparison.Ordinal))
                {
                    throw new SabaException(line +
                        "行目: streamingにはhttpsのurlが" +
                        "必要です。");
                }
                if (url.Length > 0 && activity != "streaming")
                {
                    throw new SabaException(line +
                        "行目: urlはstreamingのときだけ" +
                        "指定できます。");
                }
                JsonArray activities = new JsonArray();
                if (text.Length > 0 || activity.Length > 0)
                {
                    JsonObject entry = new JsonObject
                    {
                        ["name"] = text,
                        ["type"] = activity == "streaming"
                            ? 1
                            : activity == "listening"
                                ? 2
                                : activity == "watching"
                                    ? 3
                                    : activity == "competing"
                                        ? 5
                                        : 0,
                    };
                    if (url.Length > 0)
                    {
                        entry["url"] = url;
                    }
                    activities.Add(entry);
                }
                Connection? connection = _currentConnection;
                if (connection == null)
                {
                    throw new SabaException(line +
                        "行目: Gateway接続がありません。");
                }
                SendGatewayAsync(connection, 3,
                    new JsonObject
                    {
                        ["since"] = null,
                        ["activities"] = activities,
                        ["status"] = status,
                        ["afk"] = false,
                    }).GetAwaiter().GetResult();
                return;
            }
            case "join_thread":
            case "leave_thread":
            {
                string target = TargetId(0);
                if (target.Length == 0)
                {
                    target = channelId;
                }
                RestSync(name == "join_thread" ? "PUT" : "DELETE",
                    "/channels/" + RequireId(target,
                        "スレッド", line) + "/thread-members/@me",
                    null, "スレッド参加");
                return;
            }
            case "add_thread_member":
            case "remove_thread_member":
            {
                string target = TargetId(0);
                string userId = TargetId(1);
                if (userId.Length == 0)
                {
                    userId = target;
                    target = channelId;
                }
                RestSync(name == "add_thread_member"
                        ? "PUT"
                        : "DELETE",
                    "/channels/" + RequireId(target,
                        "スレッド", line) + "/thread-members/" +
                    RequireId(userId, "ユーザー", line), null,
                    "スレッドメンバー");
                return;
            }
            case "archive_thread":
            case "unarchive_thread":
            case "lock_thread":
            case "unlock_thread":
            {
                string target = TargetId(0);
                if (target.Length == 0)
                {
                    target = channelId;
                }
                JsonObject body = new JsonObject();
                if (name == "archive_thread")
                {
                    body["archived"] = true;
                }
                else if (name == "unarchive_thread")
                {
                    body["archived"] = false;
                }
                else if (name == "lock_thread")
                {
                    body["locked"] = true;
                }
                else
                {
                    body["locked"] = false;
                }
                RestSync("PATCH", "/channels/" + RequireId(
                    target, "スレッド", line), body,
                    "スレッドの編集");
                return;
            }
            case "add_thread_tags":
            case "remove_thread_tags":
            case "set_thread_tags":
            {
                string target = TargetId(0);
                Value tagsValue = ArgAt(args, 1);
                if (tagsValue.Kind == ValueKind.Null)
                {
                    tagsValue = ArgAt(args, 0);
                    target = channelId;
                }
                List<string> wanted = new List<string>();
                if (tagsValue.Kind == ValueKind.List)
                {
                    foreach (Value tag in tagsValue.Items)
                    {
                        wanted.Add(IdOf(tag));
                    }
                }
                else if (tagsValue.Kind != ValueKind.Null)
                {
                    wanted.Add(IdOf(tagsValue));
                }
                List<string> next = new List<string>();
                if (name != "set_thread_tags")
                {
                    JsonElement? channel = RestSync("GET",
                        "/channels/" + RequireId(target,
                            "スレッド", line), null,
                        "スレッドの取得");
                    JsonElement applied;
                    if (channel != null &&
                        channel.Value.TryGetProperty(
                            "applied_tags", out applied) &&
                        applied.ValueKind == JsonValueKind.Array)
                    {
                        foreach (JsonElement tag in
                            applied.EnumerateArray())
                        {
                            next.Add(tag.ValueKind ==
                                    JsonValueKind.String
                                ? tag.GetString() ?? ""
                                : tag.ToString());
                        }
                    }
                }
                if (name == "add_thread_tags")
                {
                    foreach (string tag in wanted)
                    {
                        if (!next.Contains(tag))
                        {
                            next.Add(tag);
                        }
                    }
                }
                else if (name == "remove_thread_tags")
                {
                    next.RemoveAll(tag => wanted.Contains(tag));
                }
                else
                {
                    next = wanted;
                }
                JsonArray array = new JsonArray();
                foreach (string tag in next)
                {
                    array.Add(tag);
                }
                RestSync("PATCH", "/channels/" + RequireId(
                    target, "スレッド", line),
                    new JsonObject
                    {
                        ["applied_tags"] = array,
                    }, "スレッドタグ");
                return;
            }
            case "crosspost":
            {
                string targetChannel = TargetId(0);
                string messageId = TargetId(1);
                if (messageId.Length == 0)
                {
                    messageId = targetChannel;
                    targetChannel = channelId;
                }
                RestSync("POST", "/channels/" + RequireId(
                    targetChannel, "チャンネル", line) +
                    "/messages/" + RequireId(messageId,
                        "メッセージ", line) + "/crosspost",
                    new JsonObject(), "公開");
                return;
            }
            case "edit_stage":
            case "end_stage":
            {
                string target = TargetId(0);
                if (target.Length == 0)
                {
                    target = channelId;
                }
                if (name == "end_stage")
                {
                    RestSync("DELETE", "/stage-instances/" +
                        RequireId(target, "ステージ", line),
                        null, "ステージの終了");
                    return;
                }
                JsonObject body = new JsonObject();
                string topic = Util.ToText(options.Get("topic"));
                if (topic.Length > 0)
                {
                    if (topic.Length > 120)
                    {
                        throw new SabaException(line +
                            "行目: topicは120文字までです。");
                    }
                    body["topic"] = topic;
                }
                string privacy = Util.ToText(
                    options.Get("privacy"));
                if (privacy.Length > 0)
                {
                    body["privacy_level"] = 2;
                }
                RestSync("PATCH", "/stage-instances/" +
                    RequireId(target, "ステージ", line), body,
                    "ステージの編集");
                return;
            }
            case "invite_speaker":
            case "move_to_audience":
            {
                string userId = RequireId(TargetId(0),
                    "ユーザー", line);
                JsonObject body = new JsonObject
                {
                    ["channel_id"] = RequireId(channelId,
                        "チャンネル", line),
                    ["suppress"] = name == "move_to_audience",
                };
                RestSync("PATCH", "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/voice-states/" +
                    userId, body, "ステージ参加者");
                return;
            }
            case "edit_scheduled_event":
            case "delete_scheduled_event":
            case "start_scheduled_event":
            case "end_scheduled_event":
            case "cancel_scheduled_event":
            {
                string eventId = RequireId(TargetId(0),
                    "イベント", line);
                string path = "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/scheduled-events/" +
                    eventId;
                if (name == "delete_scheduled_event")
                {
                    RestSync("DELETE", path, null,
                        "イベントの削除");
                    return;
                }
                JsonObject body;
                if (name == "edit_scheduled_event")
                {
                    body = ScheduledEventBody(options, line);
                }
                else
                {
                    body = new JsonObject
                    {
                        ["status"] = name ==
                                "start_scheduled_event"
                            ? 2
                            : name == "end_scheduled_event"
                                ? 3
                                : 4,
                    };
                }
                RestSync("PATCH", path, body, "イベントの編集");
                return;
            }
            case "edit_automod_rule":
            case "delete_automod_rule":
            {
                string ruleId = RequireId(TargetId(0),
                    "ルール", line);
                string path = "/guilds/" + RequireId(guildId,
                    "サーバー", line) +
                    "/auto-moderation/rules/" + ruleId;
                if (name == "delete_automod_rule")
                {
                    RestSync("DELETE", path, null,
                        "AutoModルールの削除");
                    return;
                }
                RestSync("PATCH", path,
                    AutomodRuleBody(options, line),
                    "AutoModルールの編集");
                return;
            }
            case "edit_guild":
            {
                JsonObject body = new JsonObject();
                string guildName = Util.ToText(
                    options.Get("name"));
                if (guildName.Length > 0)
                {
                    if (guildName.Length < 2 ||
                        guildName.Length > 100)
                    {
                        throw new SabaException(line +
                            "行目: サーバー名は2〜100文字です。");
                    }
                    body["name"] = guildName;
                }
                string description = Util.ToText(
                    options.Get("description"));
                if (description.Length > 0 ||
                    options.Get("description") != null)
                {
                    body["description"] = description;
                }
                foreach (string key in new string[]
                    { "verification_level",
                        "default_notifications",
                        "explicit_content_filter" })
                {
                    Value? value = options.Get(key);
                    if (value != null &&
                        value.Kind == ValueKind.Number)
                    {
                        body[key == "default_notifications"
                            ? "default_message_notifications"
                            : key] = (int)value.Number;
                    }
                }
                string locale = Util.ToText(
                    options.Get("preferred_locale"));
                if (locale.Length > 0)
                {
                    body["preferred_locale"] = locale;
                }
                RestSync("PATCH", "/guilds/" + RequireId(guildId,
                    "サーバー", line), body, "サーバーの編集");
                return;
            }
            case "edit_emoji":
            case "delete_emoji":
            {
                string emojiId = RequireId(TargetId(0),
                    "絵文字", line);
                string path = "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/emojis/" + emojiId;
                if (name == "delete_emoji")
                {
                    RestSync("DELETE", path, null,
                        "絵文字の削除");
                    return;
                }
                JsonObject body = new JsonObject();
                string emojiName = Util.ToText(
                    options.Get("name"));
                if (emojiName.Length > 0)
                {
                    body["name"] = emojiName;
                }
                RestSync("PATCH", path, body, "絵文字の編集");
                return;
            }
            case "edit_forum_tag":
            case "delete_forum_tag":
            {
                string targetChannel = TargetId(0);
                string tagId = TargetId(1);
                if (tagId.Length == 0)
                {
                    tagId = targetChannel;
                    targetChannel = channelId;
                }
                JsonElement? channel = RestSync("GET",
                    "/channels/" + RequireId(targetChannel,
                        "チャンネル", line), null,
                    "チャンネルの取得");
                JsonArray tags = new JsonArray();
                JsonElement rawTags;
                if (channel != null &&
                    channel.Value.TryGetProperty("available_tags",
                        out rawTags) &&
                    rawTags.ValueKind == JsonValueKind.Array)
                {
                    foreach (JsonElement tag in
                        rawTags.EnumerateArray())
                    {
                        if (GetText(tag, "id") == tagId)
                        {
                            if (name == "delete_forum_tag")
                            {
                                continue;
                            }
                            JsonObject edited =
                                JsonNode.Parse(tag.GetRawText())
                                    as JsonObject ?? new JsonObject();
                            string tagName = Util.ToText(
                                options.Get("name"));
                            if (tagName.Length > 0)
                            {
                                edited["name"] = tagName;
                            }
                            Value? moderated = options.Get(
                                "moderated");
                            if (moderated != null)
                            {
                                edited["moderated"] =
                                    Util.Truthy(moderated);
                            }
                            tags.Add(edited);
                        }
                        else
                        {
                            tags.Add(JsonNode.Parse(
                                tag.GetRawText()));
                        }
                    }
                }
                RestSync("PATCH", "/channels/" + targetChannel,
                    new JsonObject
                    {
                        ["available_tags"] = tags,
                    }, "タグの編集");
                return;
            }
            case "edit_sticker":
            case "delete_sticker":
            {
                string stickerId = RequireId(TargetId(0),
                    "スタンプ", line);
                string path = "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/stickers/" + stickerId;
                if (name == "delete_sticker")
                {
                    RestSync("DELETE", path, null,
                        "スタンプの削除");
                    return;
                }
                JsonObject body = new JsonObject();
                foreach (string key in new string[]
                    { "name", "description", "tags" })
                {
                    string value = Util.ToText(options.Get(key));
                    if (value.Length > 0)
                    {
                        body[key] = value;
                    }
                }
                RestSync("PATCH", path, body,
                    "スタンプの編集");
                return;
            }
            case "edit_soundboard_sound":
            case "delete_soundboard_sound":
            case "play_soundboard_sound":
            {
                if (name == "play_soundboard_sound")
                {
                    string soundId = RequireId(TargetId(0),
                        "サウンド", line);
                    string targetChannel = TargetId(1);
                    if (targetChannel.Length == 0)
                    {
                        targetChannel = channelId;
                    }
                    RestSync("POST", "/channels/" + RequireId(
                        targetChannel, "チャンネル", line) +
                        "/send-soundboard-sound",
                        new JsonObject
                        {
                            ["sound_id"] = soundId,
                        }, "サウンドの再生");
                    return;
                }
                string soundId2 = RequireId(TargetId(0),
                    "サウンド", line);
                string path = "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/soundboard-sounds/" +
                    soundId2;
                if (name == "delete_soundboard_sound")
                {
                    RestSync("DELETE", path, null,
                        "サウンドの削除");
                    return;
                }
                JsonObject body = new JsonObject();
                string soundName = Util.ToText(
                    options.Get("name"));
                if (soundName.Length > 0)
                {
                    body["name"] = soundName;
                }
                Value? volume = options.Get("volume");
                if (volume != null &&
                    volume.Kind == ValueKind.Number)
                {
                    body["volume"] = volume.Number;
                }
                RestSync("PATCH", path, body, "サウンドの編集");
                return;
            }
            case "mute_member":
            case "unmute_member":
            case "deafen_member":
            case "undeafen_member":
            case "move_member":
            case "disconnect_member":
            {
                string userId = RequireId(TargetId(0),
                    "ユーザー", line);
                JsonObject body = new JsonObject();
                if (name == "mute_member")
                {
                    body["mute"] = true;
                }
                else if (name == "unmute_member")
                {
                    body["mute"] = false;
                }
                else if (name == "deafen_member")
                {
                    body["deaf"] = true;
                }
                else if (name == "undeafen_member")
                {
                    body["deaf"] = false;
                }
                else if (name == "move_member")
                {
                    body["channel_id"] = RequireId(TargetId(1),
                        "チャンネル", line);
                }
                else
                {
                    body["channel_id"] = null;
                }
                RestSync("PATCH", "/guilds/" + RequireId(guildId,
                    "サーバー", line) + "/members/" + userId,
                    body, "メンバーの編集");
                return;
            }
            case "purge_messages":
                PurgeMessages(args, context, line);
                return;
            default:
                throw new SabaException(line + "行目: action「" +
                    name + "」は実接続で未対応です。");
        }
    }

    // 📌 音声サイドカー連携（状態取得・イベント取得・順序保証）

    // 💡 数字だけのDiscord IDか確かめる
    private static bool IsNumericId(string text)
    {
        if (text.Length == 0)
        {
            return false;
        }
        foreach (char c in text)
        {
            if (c < '0' || c > '9')
            {
                return false;
            }
        }
        return true;
    }

    // 💡 音声操作・組み込みを使うBotかIRを一度だけ走査する
    private bool UsesVoice()
    {
        if (_voiceUsed != null)
        {
            return _voiceUsed.Value;
        }
        HashSet<string> names = new HashSet<string>
        {
            "join_voice", "leave_voice", "play", "speak",
            "pause_playback", "resume_playback",
            "stop_playback", "start_recording",
            "stop_recording", "tts_speakers",
            "transcribe_file", "delete_recording",
        };
        bool found = false;
        Stack<Value> stack = new Stack<Value>();
        stack.Push(_vm.Ir);
        while (stack.Count > 0 && !found)
        {
            Value current = stack.Pop();
            if (current.Kind == ValueKind.Record)
            {
                string op = Util.StrField(current, "op");
                string kind = Util.StrField(current, "kind");
                string name = Util.StrField(current, "name");
                if ((op == "action" || kind == "call") &&
                    names.Contains(name))
                {
                    found = true;
                    break;
                }
                foreach (KeyValuePair<string, Value> field in
                    current.Fields)
                {
                    stack.Push(field.Value);
                }
            }
            else if (current.Kind == ValueKind.List)
            {
                foreach (Value item in current.Items)
                {
                    stack.Push(item);
                }
            }
        }
        _voiceUsed = found;
        return found;
    }

    // 💡 音声イベントハンドラがあるか確かめる
    private bool HasHandler(string eventName)
    {
        foreach (Value handler in Util.ArrField(_vm.Ir,
            "handlers"))
        {
            if (Util.StrField(handler, "event") == eventName)
            {
                return true;
            }
        }
        return false;
    }

    // 💡 VC参加者の要約（id・name・bot）を作る
    private Value VoiceMembers(string channelId,
        string? guildId)
    {
        Value members = Value.NewList();
        foreach (KeyValuePair<string, JsonElement> entry in
            _voiceStates)
        {
            if (GetText(entry.Value, "channel_id") != channelId)
            {
                continue;
            }
            string userId = GetText(entry.Value, "user_id");
            string name = "";
            bool bot = false;
            JsonElement member;
            if (guildId != null && _memberCache.TryGetValue(
                    guildId + ":" + userId, out member))
            {
                JsonElement user;
                if (member.TryGetProperty("user", out user))
                {
                    name = GetText(user, "username");
                    bot = GetBool(user, "bot");
                }
            }
            members.Items.Add(Rec(
                "id", Value.FromText(userId),
                "name", Value.FromText(name),
                "bot", Value.FromBool(bot)));
        }
        return members;
    }

    // 💡 参加中VCのレコード（無ければnull）を作る
    private Value VoiceChannelOf(string? guildId, string userId)
    {
        JsonElement state;
        if (guildId == null || userId.Length == 0 ||
            !_voiceStates.TryGetValue(
                guildId + ":" + userId, out state))
        {
            return Value.Null;
        }
        string channelId = GetText(state, "channel_id");
        if (channelId.Length == 0)
        {
            return Value.Null;
        }
        JsonElement raw;
        if (_channelCache.TryGetValue(channelId, out raw))
        {
            return ChannelRecord(raw, guildId);
        }
        return Rec(
            "id", Value.FromText(channelId),
            "name", Value.FromText(""),
            "type", Value.FromText("voice"),
            "voice", Value.FromBool(true),
            "members", VoiceMembers(channelId, guildId),
            "kind", Value.FromText("channel"),
            "guild_id", Value.FromText(guildId));
    }

    // 💡 VOICE_STATE_UPDATEを仕様形の音声状態にする
    private Value VoiceStateRecord(JsonElement? data,
        string? guildId)
    {
        Value channel = Value.Null;
        bool selfMute = false;
        bool selfDeaf = false;
        bool mute = false;
        bool deaf = false;
        bool streaming = false;
        bool video = false;
        bool suppress = false;
        string requested = "";
        if (data != null)
        {
            JsonElement state = data.Value;
            string channelId = GetText(state, "channel_id");
            if (channelId.Length > 0)
            {
                JsonElement raw;
                channel = _channelCache.TryGetValue(
                        channelId, out raw)
                    ? ChannelRecord(raw, guildId)
                    : Rec(
                        "id", Value.FromText(channelId),
                        "name", Value.FromText(""),
                        "type", Value.FromText("voice"),
                        "voice", Value.FromBool(true),
                        "members", VoiceMembers(
                            channelId, guildId),
                        "kind", Value.FromText("channel"),
                        "guild_id",
                            Value.FromText(guildId ?? ""));
            }
            selfMute = GetBool(state, "self_mute");
            selfDeaf = GetBool(state, "self_deaf");
            mute = GetBool(state, "mute");
            deaf = GetBool(state, "deaf");
            streaming = GetBool(state, "self_stream");
            video = GetBool(state, "self_video");
            suppress = GetBool(state, "suppress");
            requested = GetText(state,
                "request_to_speak_timestamp");
        }
        return Rec(
            "channel", channel,
            "self_mute", Value.FromBool(selfMute),
            "self_deaf", Value.FromBool(selfDeaf),
            "mute", Value.FromBool(mute),
            "deaf", Value.FromBool(deaf),
            "streaming", Value.FromBool(streaming),
            "video", Value.FromBool(video),
            "suppress", Value.FromBool(suppress),
            "requested_to_speak_at", Value.FromText(requested));
    }

    // 💡 溜まったアクションを音声委譲より先に送る
    public void FlushActions()
    {
        EventContext? holder = _currentContext;
        if (holder == null || _vm.Actions.Count == 0)
        {
            return;
        }
        List<Value> pending = new List<Value>(_vm.Actions);
        _vm.Actions.Clear();
        ExecuteActionsAsync(pending, holder)
            .GetAwaiter().GetResult();
    }

    // 💡 再生・録音・文字起こしイベントを長ポーリングで受ける
    private void StartVoiceEventPolling()
    {
        if (_voicePolling)
        {
            return;
        }
        if (!HasHandler("playback_end") &&
            !HasHandler("recording_end") &&
            !HasHandler("transcription"))
        {
            return;
        }
        _voicePolling = true;
        _ = Task.Run(async () =>
        {
            long since = 0;
            while (!_shutdown.IsCancellationRequested)
            {
                try
                {
                    Value data = _vm.FetchVoiceEvents(since, 20);
                    Value? next = Util.Field(data, "next_seq");
                    if (next != null &&
                        next.Kind == ValueKind.Number)
                    {
                        since = (long)next.Number;
                    }
                    Value? events = Util.Field(data, "events");
                    if (events != null &&
                        events.Kind == ValueKind.List)
                    {
                        foreach (Value item in events.Items)
                        {
                            await FireVoiceEventAsync(item);
                        }
                    }
                }
                catch (Exception ex)
                {
                    Console.Error.WriteLine(
                        "音声イベント取得に失敗しました: " +
                        ex.Message);
                    try
                    {
                        await Task.Delay(5000, _shutdown.Token);
                    }
                    catch (TaskCanceledException)
                    {
                        return;
                    }
                }
            }
        });
    }

    // 💡 音声イベント1件をハンドラへ渡す
    private async Task FireVoiceEventAsync(Value item)
    {
        string eventName = Util.StrField(item, "event");
        string guildId = Util.StrField(item, "guild_id");
        string channelId = Util.StrField(item, "channel_id");
        Dictionary<string, Value> state = WithBot(NewState(),
            guildId.Length > 0 ? guildId : null);
        state["guild"] = GuildRecord(
            guildId.Length > 0 ? guildId : null);
        JsonElement raw;
        state["channel"] = channelId.Length > 0 &&
            _channelCache.TryGetValue(channelId, out raw)
            ? ChannelRecord(raw, guildId)
            : ChannelRecord(null, guildId);
        foreach (string key in new string[]
            { "track", "recording", "transcript" })
        {
            Value? payload = Util.Field(item, key);
            if (payload != null)
            {
                state[key] = payload;
            }
        }
        await FireEventAsync(eventName, EventHolder(
            guildId.Length > 0 ? guildId : null,
            channelId.Length > 0 ? channelId : null,
            null, state));
    }

    // 📌 ハンドラ制限とイベント発火
    private string? HandlerNotice(Value decl, EventContext holder)
    {
        ulong? botPermissions = holder.GuildId == null
            ? null
            : BotPermissionsFor(holder.GuildId ?? "");
        return CommandRestrictions.HandlerNotice(_vm.Ir, decl,
            holder.GuildId, holder.UserId, botPermissions);
    }

    private async Task FireEventAsync(string eventName,
        EventContext holder)
    {
        bool any = false;
        foreach (Value handler in Util.ArrField(_vm.Ir,
            "handlers"))
        {
            if (Util.StrField(handler, "event") == eventName)
            {
                any = true;
                break;
            }
        }
        if (!any)
        {
            return;
        }
        foreach (Value handler in Util.ArrField(_vm.Ir,
            "handlers"))
        {
            if (Util.StrField(handler, "event") != eventName)
            {
                continue;
            }
            string? notice = HandlerNotice(handler, holder);
            if (notice != null)
            {
                Console.Error.WriteLine("ハンドラを省略しました: " +
                    notice);
                continue;
            }
            Value captured = handler;
            List<Value> actions = await RunVmAsync(() =>
                _vm.RunHandlerDecl(captured, holder.Vars),
                holder, holder.Actor);
            await ExecuteActionsAsync(actions, holder);
            ArmReminders(holder);
        }
    }

    private EventContext EventHolder(string? guildId,
        string? channelId, string? userId,
        Dictionary<string, Value> state)
    {
        EventContext holder = new EventContext
        {
            GuildId = guildId,
            ChannelId = channelId,
            UserId = userId,
            Vars = state,
        };
        holder.Actor = new ActorContext
        {
            UserId = userId ?? "",
            GuildId = guildId ?? "",
            ChannelId = channelId ?? "",
            Context = guildId == null ? "bot_dm" : "guild",
            BotPermissions = guildId == null
                ? null
                : BotPermissionsFor(guildId),
        };
        return holder;
    }

    private Value BotState(string? guildId)
    {
        Value bot = Value.NewRecord();
        bot.Set("id", Value.FromText(_botUserId ?? ""));
        bot.Set("ping", Value.FromNumber(_pingMs));
        bot.Set("uptime", Value.FromNumber(
            (long)(DateTimeOffset.UtcNow - _startedAt)
                .TotalSeconds));
        ulong? bits = guildId == null
            ? null
            : BotPermissionsFor(guildId ?? "");
        bot.Set("permissions", PermissionList(bits));
        return bot;
    }

    private Dictionary<string, Value> WithBot(
        Dictionary<string, Value> state, string? guildId)
    {
        state["bot"] = BotState(guildId);
        if (!state.ContainsKey("voice"))
        {
            state["voice"] = Vm.InitialVoiceStatus();
        }
        return state;
    }

    private static Dictionary<string, Value> NewState()
    {
        return new Dictionary<string, Value>();
    }

    // 📌 Gatewayイベント配線
    private async Task DispatchGatewayAsync(string type,
        JsonElement data)
    {
        switch (type)
        {
            case "READY":
                await HandleReadyAsync(data);
                return;
            case "RESUMED":
            {
                EventContext holder = EventHolder(null, null,
                    _botUserId, WithBot(NewState(), null));
                await FireEventAsync("reconnect", holder);
                return;
            }
            case "GUILD_CREATE":
            {
                CacheGuild(data);
                string guildId = GetText(data, "id");
                if (_readyReceived &&
                    !_readyGuildIds.Contains(guildId))
                {
                    _readyGuildIds.Add(guildId);
                    Dictionary<string, Value> state = WithBot(NewState(),
                        guildId);
                    state["guild"] = GuildRecord(guildId);
                    await FireEventAsync("guild_join",
                        EventHolder(guildId, null, null, state));
                }
                return;
            }
            case "GUILD_DELETE":
            {
                string guildId = GetText(data, "id");
                if (!GetBool(data, "unavailable"))
                {
                    Dictionary<string, Value> state = WithBot(NewState(),
                        guildId);
                    state["guild"] = GuildRecord(guildId);
                    await FireEventAsync("guild_leave",
                        EventHolder(guildId, null, null, state));
                }
                _guildIds.Remove(guildId);
                _guildCache.Remove(guildId);
                _readyGuildIds.Remove(guildId);
                return;
            }
            case "GUILD_MEMBER_ADD":
            case "GUILD_MEMBER_REMOVE":
            case "GUILD_MEMBER_UPDATE":
            {
                string guildId = GetText(data, "guild_id");
                JsonElement user;
                string userId = data.TryGetProperty("user",
                        out user)
                    ? GetText(user, "id")
                    : "";
                Value before = Value.NewRecord();
                JsonElement cachedMember;
                if (_memberCache.TryGetValue(
                        guildId + ":" + userId, out cachedMember))
                {
                    before = MemberRecord(guildId, cachedMember,
                        null);
                }
                Value member = MemberRecord(guildId, data, null);
                if (type != "GUILD_MEMBER_REMOVE")
                {
                    CacheMemberData(guildId, data);
                }
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                state["member"] = member;
                state["user"] = member;
                state["author"] = member;
                if (type == "GUILD_MEMBER_UPDATE")
                {
                    state["before"] = before;
                    state["after"] = member;
                }
                string eventName = type == "GUILD_MEMBER_ADD"
                    ? "member_join"
                    : type == "GUILD_MEMBER_REMOVE"
                        ? "member_leave"
                        : "member_update";
                await FireEventAsync(eventName,
                    EventHolder(guildId, null, userId, state));
                if (type == "GUILD_MEMBER_REMOVE")
                {
                    _memberCache.Remove(guildId + ":" + userId);
                }
                return;
            }
            case "MESSAGE_CREATE":
                await HandleMessageAsync(data);
                return;
            case "MESSAGE_UPDATE":
            {
                JsonElement author;
                if (data.TryGetProperty("author", out author) &&
                    GetText(author, "id") == _botUserId)
                {
                    return;
                }
                string messageId = GetText(data, "id");
                JsonElement cached;
                Value before = _messageCache.TryGetValue(
                        messageId, out cached)
                    ? MessageRecord(cached)
                    : MessageRecord(data);
                JsonElement merged = data;
                if (_messageCache.TryGetValue(messageId,
                        out cached))
                {
                    JsonObject mergedObject = JsonNode.Parse(
                        cached.GetRawText()) as JsonObject ??
                        new JsonObject();
                    JsonObject updateObject = JsonNode.Parse(
                        data.GetRawText()) as JsonObject ??
                        new JsonObject();
                    foreach (KeyValuePair<string, JsonNode?>
                        entry in updateObject)
                    {
                        mergedObject[entry.Key] =
                            entry.Value?.DeepClone();
                    }
                    using JsonDocument document = JsonDocument
                        .Parse(Util.CanonicalJsonText(mergedObject));
                    merged = document.RootElement.Clone();
                }
                CacheMessageData(merged);
                Value message = MessageRecord(merged);
                string guildId = GetText(merged, "guild_id");
                string channelId = GetText(merged, "channel_id");
                Value authorRecord = message.Get("author") ??
                    Value.NewRecord();
                Dictionary<string, Value> state = WithBot(NewState(),
                    guildId.Length > 0 ? guildId : null);
                state["guild"] = GuildRecord(
                    guildId.Length > 0 ? guildId : null);
                state["channel"] = message.Get("channel") ??
                    ChannelRecord(null, guildId);
                state["message"] = message;
                state["before"] = before;
                state["after"] = message;
                state["author"] = authorRecord;
                state["member"] = authorRecord;
                state["user"] = authorRecord;
                EventContext holder = EventHolder(
                    guildId.Length > 0 ? guildId : null,
                    channelId,
                    Util.ToText(authorRecord.Get("id")), state);
                holder.MessageId = messageId;
                await FireEventAsync("message_edit", holder);
                return;
            }
            case "MESSAGE_DELETE":
            case "MESSAGE_DELETE_BULK":
            {
                string guildId = GetText(data, "guild_id");
                string channelId = GetText(data, "channel_id");
                Dictionary<string, Value> state = WithBot(NewState(),
                    guildId.Length > 0 ? guildId : null);
                state["guild"] = GuildRecord(
                    guildId.Length > 0 ? guildId : null);
                JsonElement channelRaw;
                state["channel"] = _channelCache.TryGetValue(
                        channelId, out channelRaw)
                    ? ChannelRecord(channelRaw, guildId)
                    : ChannelRecord(null, guildId);
                if (type == "MESSAGE_DELETE")
                {
                    string messageId = GetText(data, "id");
                    JsonElement cached;
                    Value message = _messageCache.TryGetValue(
                            messageId, out cached)
                        ? MessageRecord(cached)
                        : Rec(
                            "id", Value.FromText(messageId),
                            "content", Value.FromText(""),
                            "channel_id",
                                Value.FromText(channelId),
                            "attachments", Value.NewList(),
                            "embeds", Value.NewList());
                    state["message"] = message;
                    Value authorRecord = message.Get("author") ??
                        Value.NewRecord();
                    state["author"] = authorRecord;
                    state["member"] = authorRecord;
                    state["user"] = authorRecord;
                    EventContext holder = EventHolder(
                        guildId.Length > 0 ? guildId : null,
                        channelId,
                        Util.ToText(authorRecord.Get("id")),
                        state);
                    holder.MessageId = messageId;
                    await FireEventAsync("message_delete",
                        holder);
                    _messageCache.Remove(messageId);
                }
                else
                {
                    Value messages = Value.NewList();
                    JsonElement ids;
                    if (data.TryGetProperty("ids", out ids) &&
                        ids.ValueKind == JsonValueKind.Array)
                    {
                        foreach (JsonElement id in
                            ids.EnumerateArray())
                        {
                            string messageId = id.ValueKind ==
                                    JsonValueKind.String
                                ? id.GetString() ?? ""
                                : id.ToString();
                            JsonElement cached;
                            messages.Items.Add(
                                _messageCache.TryGetValue(
                                        messageId, out cached)
                                    ? MessageRecord(cached)
                                    : Rec(
                                        "id",
                                            Value.FromText(
                                                messageId),
                                        "content",
                                            Value.FromText(""),
                                        "channel_id",
                                            Value.FromText(
                                                channelId),
                                        "attachments",
                                            Value.NewList(),
                                        "embeds",
                                            Value.NewList()));
                        }
                    }
                    state["messages"] = messages;
                    state["message_count"] =
                        Value.FromNumber(messages.Items.Count);
                    await FireEventAsync("message_bulk_delete",
                        EventHolder(
                            guildId.Length > 0 ? guildId : null,
                            channelId, null, state));
                }
                return;
            }
            case "VOICE_STATE_UPDATE":
            {
                string guildId = GetText(data, "guild_id");
                string userId = GetText(data, "user_id");
                string channelId = GetText(data, "channel_id");
                string key = guildId + ":" + userId;
                JsonElement previous;
                Value before = _voiceStates.TryGetValue(
                        key, out previous)
                    ? VoiceStateRecord(previous, guildId)
                    : VoiceStateRecord(null, guildId);
                _voiceStates[key] = data.Clone();
                Value after = VoiceStateRecord(data, guildId);
                JsonElement member;
                Value memberRecord = data.TryGetProperty(
                        "member", out member)
                    ? MemberRecord(guildId, member, null)
                    : MemberRecord(guildId, null, null);
                memberRecord.Set("id", Value.FromText(userId));
                memberRecord.Set("voice_channel",
                    after.Get("channel") ?? Value.Null);
                Dictionary<string, Value> state =
                    WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                state["member"] = memberRecord;
                state["user"] = memberRecord;
                state["author"] = memberRecord;
                Value afterChannel =
                    after.Get("channel") ?? Value.Null;
                state["channel"] = afterChannel.Kind ==
                        ValueKind.Record
                    ? afterChannel
                    : ChannelRecord(null, guildId);
                state["before"] = before;
                state["after"] = after;
                await FireEventAsync("voice_state",
                    EventHolder(guildId,
                        channelId.Length > 0 ? channelId : null,
                        userId, state));
                return;
            }
            case "THREAD_CREATE":
            case "THREAD_UPDATE":
            case "THREAD_DELETE":
            {
                string guildId = GetText(data, "guild_id");
                string channelId = GetText(data, "id");
                JsonElement cached;
                Value before = _channelCache.TryGetValue(
                        channelId, out cached)
                    ? ChannelRecord(cached, guildId)
                    : ChannelRecord(data, guildId);
                if (type != "THREAD_DELETE")
                {
                    CacheChannelData(data, guildId);
                }
                Value thread = ChannelRecord(data, guildId);
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                state["thread"] = thread;
                state["channel"] = thread;
                if (type == "THREAD_UPDATE")
                {
                    state["before"] = before;
                    state["after"] = thread;
                }
                string eventName = type == "THREAD_CREATE"
                    ? "thread_create"
                    : type == "THREAD_UPDATE"
                        ? "thread_update"
                        : "thread_delete";
                await FireEventAsync(eventName,
                    EventHolder(guildId, channelId, null, state));
                if (type == "THREAD_DELETE")
                {
                    _channelCache.Remove(channelId);
                }
                return;
            }
            case "THREAD_MEMBERS_UPDATE":
            {
                string guildId = GetText(data, "guild_id");
                string channelId = GetText(data, "id");
                JsonElement channelRaw;
                Value thread = _channelCache.TryGetValue(
                        channelId, out channelRaw)
                    ? ChannelRecord(channelRaw, guildId)
                    : ChannelRecord(null, guildId);
                foreach (string key in new string[]
                    { "added_members", "removed_member_ids" })
                {
                    JsonElement list;
                    if (!data.TryGetProperty(key, out list) ||
                        list.ValueKind != JsonValueKind.Array)
                    {
                        continue;
                    }
                    foreach (JsonElement item in
                        list.EnumerateArray())
                    {
                        string userId = item.ValueKind ==
                                JsonValueKind.String
                            ? item.GetString() ?? ""
                            : GetText(item, "user_id");
                        Value member = MemberRecord(guildId,
                            item.ValueKind == JsonValueKind.Object
                                ? item
                                : (JsonElement?)null, null);
                        member.Set("id", Value.FromText(userId));
                        Dictionary<string, Value> state = WithBot(NewState(),
                            guildId);
                        state["guild"] = GuildRecord(guildId);
                        state["thread"] = thread;
                        state["channel"] = thread;
                        state["member"] = member;
                        state["user"] = member;
                        await FireEventAsync(
                            key == "added_members"
                                ? "thread_member_join"
                                : "thread_member_leave",
                            EventHolder(guildId, channelId,
                                userId, state));
                    }
                }
                return;
            }
            case "INVITE_CREATE":
            case "INVITE_DELETE":
            {
                string guildId = GetText(data, "guild_id");
                string channelId = GetText(data, "channel_id");
                Value invite = InviteRecord(data);
                if (channelId.Length > 0)
                {
                    JsonElement channelRaw;
                    invite.Set("channel", _channelCache
                        .TryGetValue(channelId, out channelRaw)
                        ? ChannelRecord(channelRaw, guildId)
                        : ChannelRecord(null, guildId));
                }
                Dictionary<string, Value> state = WithBot(NewState(),
                    guildId.Length > 0 ? guildId : null);
                state["guild"] = GuildRecord(
                    guildId.Length > 0 ? guildId : null);
                state["invite"] = invite;
                JsonElement channelCached;
                state["channel"] = _channelCache.TryGetValue(
                        channelId, out channelCached)
                    ? ChannelRecord(channelCached, guildId)
                    : ChannelRecord(null, guildId);
                JsonElement inviter;
                string userId = data.TryGetProperty("inviter",
                        out inviter)
                    ? GetText(inviter, "id")
                    : "";
                await FireEventAsync(
                    type == "INVITE_CREATE"
                        ? "invite_create"
                        : "invite_delete",
                    EventHolder(
                        guildId.Length > 0 ? guildId : null,
                        channelId.Length > 0 ? channelId : null,
                        userId.Length > 0 ? userId : null,
                        state));
                return;
            }
            case "CHANNEL_CREATE":
            case "CHANNEL_UPDATE":
            case "CHANNEL_DELETE":
            {
                string guildId = GetText(data, "guild_id");
                string channelId = GetText(data, "id");
                JsonElement cached;
                Value before = _channelCache.TryGetValue(
                        channelId, out cached)
                    ? ChannelRecord(cached, guildId)
                    : ChannelRecord(data, guildId);
                if (type != "CHANNEL_DELETE")
                {
                    CacheChannelData(data, guildId);
                }
                Value channel = ChannelRecord(data, guildId);
                Dictionary<string, Value> state = WithBot(NewState(),
                    guildId.Length > 0 ? guildId : null);
                state["guild"] = GuildRecord(
                    guildId.Length > 0 ? guildId : null);
                state["channel"] = channel;
                if (type == "CHANNEL_UPDATE")
                {
                    state["before"] = before;
                    state["after"] = channel;
                }
                string eventName = type == "CHANNEL_CREATE"
                    ? "channel_create"
                    : type == "CHANNEL_UPDATE"
                        ? "channel_update"
                        : "channel_delete";
                await FireEventAsync(eventName,
                    EventHolder(
                        guildId.Length > 0 ? guildId : null,
                        channelId, null, state));
                if (type == "CHANNEL_DELETE")
                {
                    _channelCache.Remove(channelId);
                }
                return;
            }
            case "GUILD_ROLE_CREATE":
            case "GUILD_ROLE_UPDATE":
            case "GUILD_ROLE_DELETE":
            {
                CacheRoleEvent(type, data);
                string guildId = GetText(data, "guild_id");
                JsonElement role;
                Value roleRecord;
                if (data.TryGetProperty("role", out role))
                {
                    roleRecord = RoleRecord(role);
                }
                else
                {
                    roleRecord = Rec(
                        "id", Value.FromText(
                            GetText(data, "role_id")),
                        "name", Value.FromText(""),
                        "kind", Value.FromText("role"));
                }
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                state["role"] = roleRecord;
                if (type == "GUILD_ROLE_UPDATE")
                {
                    state["before"] = roleRecord;
                    state["after"] = roleRecord;
                }
                string eventName = type == "GUILD_ROLE_CREATE"
                    ? "role_create"
                    : type == "GUILD_ROLE_UPDATE"
                        ? "role_update"
                        : "role_delete";
                await FireEventAsync(eventName,
                    EventHolder(guildId, null, null, state));
                return;
            }
            case "MESSAGE_REACTION_ADD":
            case "MESSAGE_REACTION_REMOVE":
            {
                string guildId = GetText(data, "guild_id");
                string channelId = GetText(data, "channel_id");
                string messageId = GetText(data, "message_id");
                string userId = GetText(data, "user_id");
                JsonElement emoji;
                Value emojiRecord = data.TryGetProperty("emoji",
                        out emoji)
                    ? EmojiRecord(emoji)
                    : Rec("id", Value.FromText(""),
                        "name", Value.FromText(""));
                JsonElement member;
                Value memberRecord = data.TryGetProperty(
                        "member", out member)
                    ? MemberRecord(guildId, member, null)
                    : MemberRecord(guildId, null, null);
                memberRecord.Set("id", Value.FromText(userId));
                JsonElement cachedMessage;
                Value message = _messageCache.TryGetValue(
                        messageId, out cachedMessage)
                    ? MessageRecord(cachedMessage)
                    : Rec(
                        "id", Value.FromText(messageId),
                        "content", Value.FromText(""),
                        "channel_id", Value.FromText(channelId),
                        "attachments", Value.NewList(),
                        "embeds", Value.NewList());
                Dictionary<string, Value> state = WithBot(NewState(),
                    guildId.Length > 0 ? guildId : null);
                state["guild"] = GuildRecord(
                    guildId.Length > 0 ? guildId : null);
                JsonElement channelRaw;
                state["channel"] = _channelCache.TryGetValue(
                        channelId, out channelRaw)
                    ? ChannelRecord(channelRaw, guildId)
                    : ChannelRecord(null, guildId);
                state["message"] = message;
                state["member"] = memberRecord;
                state["author"] = memberRecord;
                state["user"] = memberRecord;
                state["emoji"] = emojiRecord;
                state["reaction"] = Rec(
                    "emoji", emojiRecord.Get("name") ??
                        Value.FromText(""),
                    "emoji_id", emojiRecord.Get("id") ??
                        Value.FromText(""),
                    "count", Value.FromNumber(1));
                EventContext holder = EventHolder(
                    guildId.Length > 0 ? guildId : null,
                    channelId, userId, state);
                holder.MessageId = messageId;
                await FireEventAsync(
                    type == "MESSAGE_REACTION_ADD"
                        ? "reaction_add"
                        : "reaction_remove", holder);
                return;
            }
            case "GUILD_EMOJIS_UPDATE":
            case "GUILD_STICKERS_UPDATE":
            {
                string guildId = GetText(data, "guild_id");
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                JsonElement list;
                string key = type == "GUILD_EMOJIS_UPDATE"
                    ? "emojis"
                    : "stickers";
                Value records = Value.NewList();
                if (data.TryGetProperty(key, out list) &&
                    list.ValueKind == JsonValueKind.Array)
                {
                    foreach (JsonElement item in
                        list.EnumerateArray())
                    {
                        records.Items.Add(
                            key == "emojis"
                                ? EmojiRecord(item)
                                : StickerRecord(item));
                    }
                }
                state[key] = records;
                state["after"] = records;
                await FireEventAsync(
                    key == "emojis"
                        ? "emoji_update"
                        : "sticker_update",
                    EventHolder(guildId, null, null, state));
                return;
            }
            case "PRESENCE_UPDATE":
            {
                string guildId = GetText(data, "guild_id");
                JsonElement user;
                string userId = data.TryGetProperty("user",
                        out user)
                    ? GetText(user, "id")
                    : "";
                Value member = MemberRecord(guildId, null,
                    data.TryGetProperty("user", out user)
                        ? user
                        : (JsonElement?)null);
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                state["member"] = member;
                state["user"] = member;
                state["presence"] = Rec(
                    "status", Value.FromText(
                        GetText(data, "status")));
                state["after"] = Rec(
                    "status", Value.FromText(
                        GetText(data, "status")));
                await FireEventAsync("presence_update",
                    EventHolder(guildId, null, userId, state));
                return;
            }
            case "TYPING_START":
            {
                string guildId = GetText(data, "guild_id");
                string channelId = GetText(data, "channel_id");
                string userId = GetText(data, "user_id");
                JsonElement member;
                Value memberRecord = data.TryGetProperty(
                        "member", out member)
                    ? MemberRecord(guildId, member, null)
                    : MemberRecord(guildId, null, null);
                memberRecord.Set("id", Value.FromText(userId));
                Dictionary<string, Value> state = WithBot(NewState(),
                    guildId.Length > 0 ? guildId : null);
                state["guild"] = GuildRecord(
                    guildId.Length > 0 ? guildId : null);
                JsonElement channelRaw;
                state["channel"] = _channelCache.TryGetValue(
                        channelId, out channelRaw)
                    ? ChannelRecord(channelRaw, guildId)
                    : ChannelRecord(null, guildId);
                state["member"] = memberRecord;
                state["author"] = memberRecord;
                state["user"] = memberRecord;
                await FireEventAsync("typing_start",
                    EventHolder(
                        guildId.Length > 0 ? guildId : null,
                        channelId, userId, state));
                return;
            }
            case "WEBHOOKS_UPDATE":
            {
                string guildId = GetText(data, "guild_id");
                string channelId = GetText(data, "channel_id");
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                JsonElement channelRaw;
                state["channel"] = _channelCache.TryGetValue(
                        channelId, out channelRaw)
                    ? ChannelRecord(channelRaw, guildId)
                    : ChannelRecord(null, guildId);
                await FireEventAsync("webhook_update",
                    EventHolder(guildId, channelId, null, state));
                return;
            }
            case "GUILD_SCHEDULED_EVENT_CREATE":
            case "GUILD_SCHEDULED_EVENT_UPDATE":
            case "GUILD_SCHEDULED_EVENT_DELETE":
            {
                string guildId = GetText(data, "guild_id");
                Value item = ScheduledEventRecord(data);
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                state["event"] = item;
                state["scheduled_event"] = item;
                string channelId = Util.ToText(
                    item.Get("channel_id"));
                JsonElement channelRaw;
                state["channel"] = _channelCache.TryGetValue(
                        channelId, out channelRaw)
                    ? ChannelRecord(channelRaw, guildId)
                    : ChannelRecord(null, guildId);
                int status = GetInt(data, "status") ?? 1;
                string eventName =
                    type.EndsWith("CREATE",
                        StringComparison.Ordinal)
                        ? "scheduled_event_create"
                        : type.EndsWith("DELETE",
                                StringComparison.Ordinal)
                            ? "scheduled_event_delete"
                            : status == 2
                                ? "scheduled_event_start"
                                : status == 3
                                    ? "scheduled_event_end"
                                    : "scheduled_event_update";
                await FireEventAsync(eventName,
                    EventHolder(guildId,
                        channelId.Length > 0 ? channelId : null,
                        null, state));
                return;
            }
            case "AUTO_MODERATION_RULE_CREATE":
            case "AUTO_MODERATION_RULE_UPDATE":
            case "AUTO_MODERATION_RULE_DELETE":
            {
                string guildId = GetText(data, "guild_id");
                Value rule = AutomodRuleRecord(data);
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                state["rule"] = rule;
                string eventName =
                    type.EndsWith("CREATE",
                        StringComparison.Ordinal)
                        ? "automod_rule_create"
                        : type.EndsWith("DELETE",
                                StringComparison.Ordinal)
                            ? "automod_rule_delete"
                            : "automod_rule_update";
                await FireEventAsync(eventName,
                    EventHolder(guildId, null, null, state));
                return;
            }
            case "AUTO_MODERATION_ACTION_EXECUTION":
            {
                string guildId = GetText(data, "guild_id");
                string channelId = GetText(data, "channel_id");
                string userId = GetText(data, "user_id");
                Value member = MemberRecord(guildId, null, null);
                member.Set("id", Value.FromText(userId));
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                JsonElement channelRaw;
                state["channel"] = _channelCache.TryGetValue(
                        channelId, out channelRaw)
                    ? ChannelRecord(channelRaw, guildId)
                    : ChannelRecord(null, guildId);
                state["member"] = member;
                state["author"] = member;
                state["user"] = member;
                state["execution"] = Rec(
                    "rule_id",
                        TextOrNull(GetText(data, "rule_id")),
                    "content",
                        Value.FromText(GetText(data, "content")),
                    "message_id",
                        TextOrNull(GetText(data, "message_id")));
                state["rule"] = Rec(
                    "id", TextOrNull(GetText(data, "rule_id")));
                await FireEventAsync("automod_execution",
                    EventHolder(guildId,
                        channelId.Length > 0 ? channelId : null,
                        userId, state));
                return;
            }
            case "GUILD_AUDIT_LOG_ENTRY_CREATE":
            {
                string guildId = GetText(data, "guild_id");
                string userId = GetText(data, "user_id");
                Value member = MemberRecord(guildId, null, null);
                member.Set("id", Value.FromText(userId));
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                state["entry"] = AuditEntryRecord(data);
                state["member"] = member;
                state["author"] = member;
                state["user"] = member;
                await FireEventAsync("audit_log_create",
                    EventHolder(guildId, null, userId, state));
                return;
            }
            case "GUILD_BAN_ADD":
            case "GUILD_BAN_REMOVE":
            {
                string guildId = GetText(data, "guild_id");
                JsonElement user;
                Value member = data.TryGetProperty("user",
                        out user)
                    ? MemberRecord(guildId, null, user)
                    : MemberRecord(guildId, null, null);
                Dictionary<string, Value> state = WithBot(NewState(), guildId);
                state["guild"] = GuildRecord(guildId);
                state["member"] = member;
                state["user"] = member;
                state["author"] = member;
                await FireEventAsync(
                    type == "GUILD_BAN_ADD"
                        ? "member_ban"
                        : "member_unban",
                    EventHolder(guildId, null,
                        Util.ToText(member.Get("id")), state));
                return;
            }
            case "INTERACTION_CREATE":
                await HandleInteractionAsync(data);
                return;
            default:
                return;
        }
    }

    // 📌 autocomplete関数評価
    private async Task HandleAutocompleteAsync(JsonElement data,
        JsonElement interactionData, ActorContext actor,
        EventContext holder)
    {
        JsonArray choices = new JsonArray();
        try
        {
            string commandName = GetText(interactionData, "name");
            Value? command = FindSlashCommand(commandName,
                interactionData);
            JsonElement? focused = FocusedOption(interactionData);
            if (command != null && focused != null)
            {
                string focusedName = GetText(focused.Value,
                    "name");
                string functionName = "";
                string optionType = "string";
                foreach (Value option in Util.ArrField(command,
                    "options"))
                {
                    if (Util.StrField(option, "name") ==
                        focusedName)
                    {
                        functionName = Util.StrField(option,
                            "autocomplete");
                        optionType = Util.StrField(option,
                            "type");
                        break;
                    }
                }
                string? notice = CommandNotice(command, actor,
                    false);
                if (functionName.Length > 0 && notice == null)
                {
                    Dictionary<string, Value> optionValues =
                        new Dictionary<string, Value>();
                    List<string> optionPath =
                        new List<string> { commandName };
                    JsonElement resolved;
                    JsonElement? resolvedOrNull =
                        interactionData.TryGetProperty("resolved",
                            out resolved)
                            ? resolved
                            : (JsonElement?)null;
                    CollectOptions(interactionData, optionPath,
                        optionValues, resolvedOrNull);
                    Value options = Value.NewRecord();
                    foreach (KeyValuePair<string, Value> entry in
                        optionValues)
                    {
                        options.Set(entry.Key, entry.Value);
                    }
                    Dictionary<string, Value> state =
                        new Dictionary<string, Value>(holder.Vars);
                    state["options"] = options;
                    JsonElement focusedRaw;
                    Value focusedValue = focused.Value
                        .TryGetProperty("value", out focusedRaw)
                        ? Util.FromJson(focusedRaw)
                        : Value.FromText("");
                    state["focused"] = Rec(
                        "name", Value.FromText(focusedName),
                        "value", focusedValue);
                    state["value"] = focusedValue;
                    List<Value> args = new List<Value>
                    {
                        focusedValue,
                    };
                    Value result = await RunVmValueAsync(() =>
                        _vm.RunAutocomplete(functionName, args,
                            state), holder, actor);
                    choices = NormalizeAutocomplete(result,
                        optionType);
                }
            }
        }
        catch (Exception ex)
        {
            Console.Error.WriteLine(
                "autocompleteに失敗しました: " + ex.Message);
            choices = new JsonArray();
        }
        string interactionId = GetText(data, "id");
        string token = GetText(data, "token");
        await RestAsync(HttpMethod.Post, "/interactions/" +
            interactionId + "/" + token + "/callback",
            new JsonObject
            {
                ["type"] = 8,
                ["data"] = new JsonObject
                {
                    ["choices"] = choices,
                },
            }, "autocomplete");
    }

    private Value? FindSlashCommand(string name,
        JsonElement interactionData)
    {
        List<string> path = new List<string> { name };
        JsonElement options;
        if (interactionData.TryGetProperty("options",
                out options) &&
            options.ValueKind == JsonValueKind.Array)
        {
            foreach (JsonElement option in
                options.EnumerateArray())
            {
                int type = GetInt(option, "type") ?? 0;
                if (type == 1 || type == 2)
                {
                    path.Add(GetText(option, "name"));
                    JsonElement nested;
                    if (option.TryGetProperty("options",
                            out nested) &&
                        nested.ValueKind == JsonValueKind.Array)
                    {
                        foreach (JsonElement child in
                            nested.EnumerateArray())
                        {
                            if ((GetInt(child, "type") ?? 0) == 1)
                            {
                                path.Add(GetText(child, "name"));
                            }
                        }
                    }
                }
            }
        }
        string joined = string.Join(" ", path);
        Value? command;
        return _slashCommands.TryGetValue(joined, out command)
            ? command
            : null;
    }

    private static JsonElement? FocusedOption(
        JsonElement interactionData)
    {
        JsonElement options;
        if (!interactionData.TryGetProperty("options",
                out options) ||
            options.ValueKind != JsonValueKind.Array)
        {
            return null;
        }
        foreach (JsonElement option in options.EnumerateArray())
        {
            if (GetBool(option, "focused"))
            {
                return option.Clone();
            }
            JsonElement nested;
            if (option.TryGetProperty("options", out nested) &&
                nested.ValueKind == JsonValueKind.Array)
            {
                foreach (JsonElement child in
                    nested.EnumerateArray())
                {
                    if (GetBool(child, "focused"))
                    {
                        return child.Clone();
                    }
                    JsonElement deep;
                    if (child.TryGetProperty("options", out deep) &&
                        deep.ValueKind == JsonValueKind.Array)
                    {
                        foreach (JsonElement leaf in
                            deep.EnumerateArray())
                        {
                            if (GetBool(leaf, "focused"))
                            {
                                return leaf.Clone();
                            }
                        }
                    }
                }
            }
        }
        return null;
    }

    private static JsonArray NormalizeAutocomplete(Value result,
        string optionType)
    {
        if (result.Kind != ValueKind.List)
        {
            throw new SabaException(
                "autocomplete関数はリストを返してください。");
        }
        JsonArray choices = new JsonArray();
        foreach (Value item in result.Items)
        {
            if (choices.Count >= 25)
            {
                break;
            }
            string choiceName;
            Value choiceValue;
            if (item.Kind == ValueKind.Record)
            {
                choiceName = Util.ToText(item.Get("name"));
                choiceValue = item.Get("value") ?? Value.Null;
            }
            else
            {
                choiceName = Util.ToText(item);
                choiceValue = item;
            }
            if (choiceName.Length == 0)
            {
                continue;
            }
            if (choiceName.Length > 100)
            {
                choiceName = choiceName.Substring(0, 100);
            }
            JsonObject choice = new JsonObject
            {
                ["name"] = choiceName,
            };
            if (optionType == "integer")
            {
                if (choiceValue.Kind != ValueKind.Number ||
                    choiceValue.Number !=
                        Math.Floor(choiceValue.Number))
                {
                    continue;
                }
                choice["value"] = (long)choiceValue.Number;
            }
            else if (optionType == "number")
            {
                if (choiceValue.Kind != ValueKind.Number)
                {
                    continue;
                }
                choice["value"] = choiceValue.Number;
            }
            else
            {
                string text = Util.ToText(choiceValue);
                if (text.Length > 100)
                {
                    continue;
                }
                choice["value"] = text;
            }
            choices.Add(choice);
        }
        return choices;
    }

    // 💡 添付付きメッセージ送信（通常アクション用）
    private async Task RestMessageAsync(HttpMethod method,
        string path, Value action, EventContext context,
        JsonObject body, string what)
    {
        Value? payload = Util.Field(action, "payload");
        List<AttachmentFile> files = ResolveAttachments(payload,
            0);
        if (files.Count == 0)
        {
            await RestAsync(method, path, body, what);
            return;
        }
        JsonArray metadata = new JsonArray();
        for (int i = 0; i < files.Count; i++)
        {
            JsonObject entry = new JsonObject
            {
                ["id"] = i,
                ["filename"] = files[i].Filename,
            };
            if (files[i].Description.Length > 0)
            {
                entry["description"] =
                    files[i].Description.Length > 1024
                        ? files[i].Description.Substring(0, 1024)
                        : files[i].Description;
            }
            metadata.Add(entry);
        }
        body["attachments"] = metadata;
        await RestMultipartAsync(method, path, body, files, what);
    }

    // 💡 添付付きinteraction応答
    private async Task InteractionCallbackMessageAsync(
        EventContext context, int type, Value action,
        JsonObject data)
    {
        InteractionInfo interaction = context.Interaction!;
        Value? payload = Util.Field(action, "payload");
        List<AttachmentFile> files = ResolveAttachments(payload,
            0);
        JsonObject body = new JsonObject
        {
            ["type"] = type,
            ["data"] = data,
        };
        if (files.Count == 0)
        {
            await RestAsync(HttpMethod.Post,
                "/interactions/" + interaction.Id + "/" +
                interaction.Token + "/callback", body,
                "interactionへの応答");
            return;
        }
        JsonArray metadata = new JsonArray();
        for (int i = 0; i < files.Count; i++)
        {
            metadata.Add(new JsonObject
            {
                ["id"] = i,
                ["filename"] = files[i].Filename,
            });
        }
        data["attachments"] = metadata;
        await RestMultipartAsync(HttpMethod.Post,
            "/interactions/" + interaction.Id + "/" +
            interaction.Token + "/callback", body, files,
            "interactionへの応答");
    }
}
