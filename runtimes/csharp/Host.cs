// 📌 IR v5 ホスト境界（env・http・ホスト組み込み・SQLite）
// 🔐 envはbot宣言の許可範囲だけ、秘密名は常に拒否する。
// 🔐 httpは許可ホスト検証とSSRF対策を通った宛先だけへ送る。
// 💡 dry-runでは実環境・実通信・実ファイルを読まない。
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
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

    // 💡 溜まったアクションを先に送る（音声委譲の順序用）
    void FlushActions()
    {
    }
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
        "tts_speakers", "transcribe_file", "delete_recording",
        // 💡 メディア生成・加工と外部コマンド（ホスト境界）
        "make_image", "process_image", "overlay_image",
        "frame_image", "make_quote_image", "image_info", "run_external",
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

    // 📌 音声操作（共通音声サイドカーへ委譲する）
    // 💡 正規形はVOICE_SIDECAR.mdとPython版voice_spec.pyが正本。
    // 💡 dry-run記録はkind,name,guild_id,channel_id,args,optionsの順で、
    // 💡 optionsの省略項目も既定値で必ず出す。実接続の委譲本文は
    // 💡 正規形からkindを除いた形をPOST /v1/voiceへ送る
    private static readonly HashSet<string> VoiceActions =
        new HashSet<string>
        {
            "join_voice", "leave_voice", "play", "speak",
            "pause_playback", "resume_playback", "stop_playback",
            "start_recording", "stop_recording",
            "start_video", "stop_video",
        };

    // 💡 音声系のホスト境界組み込み
    private static readonly HashSet<string> VoiceBuiltins =
        new HashSet<string>
        {
            "tts_speakers", "transcribe_file", "delete_recording",
        };

    // 💡 音声操作かどうか
    internal static bool IsVoiceAction(string name)
    {
        return VoiceActions.Contains(name);
    }

    // 💡 音声系組み込みかどうか
    internal static bool IsVoiceBuiltin(string name)
    {
        return VoiceBuiltins.Contains(name);
    }

    // 💡 宣言値が有効かどうか（真偽・enabled付きレコード・文字列）
    private static bool DeclEnabled(Value? value)
    {
        if (value == null)
        {
            return false;
        }
        if (value.Kind == ValueKind.Bool)
        {
            return value.Bool;
        }
        if (value.Kind == ValueKind.Text)
        {
            string text = value.Text.Trim().ToLowerInvariant();
            return text == "enabled" || text == "true"
                || text == "on" || text == "yes";
        }
        if (value.Kind == ValueKind.Record)
        {
            Value? enabled = value.Get("enabled");
            return enabled == null || Util.Truthy(enabled);
        }
        return false;
    }

    // 💡 voice_recording宣言が有効かどうか
    private bool VoiceRecordingDeclared()
    {
        Value? value = Util.Field(BotDecl, "voice_recording");
        return value != null && DeclEnabled(value);
    }

    // 💡 順序付きレコードを作る
    private static Value VoiceRec(params object?[] pairs)
    {
        Value record = Value.NewRecord();
        for (int i = 0; i + 1 < pairs.Length; i += 2)
        {
            record.Set((string)pairs[i]!, (Value)pairs[i + 1]!);
        }
        return record;
    }

    // 💡 メンバー要約（id、name、botの順）
    private static Value MemberSummary(Value? value)
    {
        if (value == null || value.Kind != ValueKind.Record)
        {
            return Value.Null;
        }
        return VoiceRec(
            "id", Value.FromText(Util.StrField(value, "id")),
            "name", Value.FromText(Util.StrField(value, "name")),
            "bot", Value.FromBool(
                Util.Truthy(Util.Field(value, "bot"))));
    }

    // 💡 チャンネル要約（id、name、type、membersの順）
    private static Value ChannelSummary(Value? value)
    {
        if (value == null || value.Kind != ValueKind.Record)
        {
            return Value.Null;
        }
        Value members = Value.NewList();
        foreach (Value item in Util.ArrField(value, "members"))
        {
            Value summary = MemberSummary(item);
            if (summary.Kind != ValueKind.Null)
            {
                members.Items.Add(summary);
            }
        }
        return VoiceRec(
            "id", Value.FromText(Util.StrField(value, "id")),
            "name", Value.FromText(Util.StrField(value, "name")),
            "type", Value.FromText(Util.StrField(value, "type")),
            "members", members);
    }

    // 💡 voice状態の初期値（項目順は仕様どおり）
    internal static Value InitialVoiceStatus()
    {
        return VoiceRec(
            "connected", Value.FromBool(false),
            "playing", Value.FromBool(false),
            "paused", Value.FromBool(false),
            "channel", Value.Null,
            "queue_count", Value.FromNumber(0),
            "current", Value.FromText(""),
            "recording", Value.FromBool(false),
            "transcribing", Value.FromBool(false),
            "listening", Value.FromBool(false),
            "streaming", Value.FromBool(false),
            "stream", Value.FromText(""));
    }

    // 💡 正規アクションをvoice状態へ反映する
    private static void ApplyVoiceAction(Value status,
        List<string> queue, Value action, Value? channel)
    {
        string name = Util.StrField(action, "name");
        Value? options = Util.Field(action, "options");
        List<Value> args = Util.ArrField(action, "args");
        switch (name)
        {
            case "join_voice":
            {
                bool listen = Util.Truthy(
                    Util.Field(options, "listen"));
                if (Util.Truthy(Util.Field(status, "connected"))
                        && Util.Truthy(
                            Util.Field(status, "listening"))
                            != listen)
                {
                    queue.Clear();
                    status.Set("current", Value.FromText(""));
                    status.Set("paused", Value.FromBool(false));
                }
                status.Set("connected", Value.FromBool(true));
                status.Set("listening", Value.FromBool(listen));
                if (channel != null
                        && channel.Kind == ValueKind.Record)
                {
                    status.Set("channel", ChannelSummary(channel));
                }
                break;
            }
            case "leave_voice":
            {
                queue.Clear();
                Value initial = InitialVoiceStatus();
                foreach (KeyValuePair<string, Value> field
                        in initial.Fields)
                {
                    status.Set(field.Key, field.Value);
                }
                break;
            }
            case "play":
            case "speak":
            {
                string current = args.Count > 0
                    ? Util.ToText(args[0]) : "";
                if (Util.StrField(status, "current").Length == 0)
                {
                    status.Set("current",
                        Value.FromText(current));
                }
                else
                {
                    queue.Add(current);
                }
                break;
            }
            case "pause_playback":
                if (Util.StrField(status, "current").Length > 0)
                {
                    status.Set("paused", Value.FromBool(true));
                }
                break;
            case "resume_playback":
                status.Set("paused", Value.FromBool(false));
                break;
            case "stop_playback":
                queue.Clear();
                status.Set("current", Value.FromText(""));
                status.Set("paused", Value.FromBool(false));
                break;
            case "start_recording":
                status.Set("recording", Value.FromBool(true));
                break;
            case "stop_recording":
                status.Set("recording", Value.FromBool(false));
                status.Set("transcribing", Value.FromBool(false));
                break;
            case "start_video":
                status.Set("streaming", Value.FromBool(true));
                status.Set("stream", Value.FromText(
                    args.Count > 0 ? Util.ToText(args[0]) : ""));
                break;
            case "stop_video":
                status.Set("streaming", Value.FromBool(false));
                status.Set("stream", Value.FromText(""));
                break;
        }
        status.Set("queue_count", Value.FromNumber(queue.Count));
        status.Set("playing", Value.FromBool(
            Util.StrField(status, "current").Length > 0
                && !Util.Truthy(Util.Field(status, "paused"))));
    }

    // 💡 文字数（コードポイント単位）
    private static int CharCount(string text)
    {
        int count = 0;
        foreach (System.Text.Rune rune in text.EnumerateRunes())
        {
            count++;
        }
        return count;
    }

    // 💡 先頭から指定文字数だけ取る（コードポイント単位）
    private static string TakeChars(string text, int limit)
    {
        StringBuilder builder = new StringBuilder();
        int count = 0;
        foreach (System.Text.Rune rune in text.EnumerateRunes())
        {
            if (count >= limit)
            {
                break;
            }
            builder.Append(rune.ToString());
            count++;
        }
        return builder.ToString();
    }

    // 💡 読み上げ用に文章を整える（Python版clean_speech_textと同等）
    private static string CleanSpeechText(string text)
    {
        string outText = Regex.Replace(
            text, "<a?:([A-Za-z0-9_]+):\\d+>", "$1");
        outText = Regex.Replace(
            outText, "<@[!&]?\\d+>|<#\\d+>", "メンション");
        outText = Regex.Replace(
            outText, "https?://\\S+", "リンク");
        outText = outText.Replace("@everyone", "全員")
            .Replace("@here", "ここにいる人");
        StringBuilder joined = new StringBuilder();
        bool pendingSpace = false;
        foreach (System.Text.Rune rune in outText.EnumerateRunes())
        {
            if (System.Text.Rune.IsWhiteSpace(rune))
            {
                pendingSpace = joined.Length > 0;
            }
            else
            {
                if (pendingSpace)
                {
                    joined.Append(' ');
                    pendingSpace = false;
                }
                joined.Append(rune.ToString());
            }
        }
        return joined.ToString();
    }

    // 💡 メンション無効化（Python版sanitize_mentionsと同等）
    private static string SanitizeMentionsText(string text)
    {
        string outText = text.Replace("@everyone", "@\u200beveryone")
            .Replace("@here", "@\u200bhere");
        return Regex.Replace(
            outText, "<@&(\\d+)>", "<@\u200b&$1>");
    }

    // 💡 文章を上限以内へ分ける（Python版split_speechと同等）
    private static List<string> SplitSpeech(string text, int limit)
    {
        List<string> chunks = new List<string>();
        string rest = text;
        if (CharCount(rest) <= limit)
        {
            if (rest.Length > 0)
            {
                chunks.Add(rest);
            }
            return chunks;
        }
        while (CharCount(rest) > limit)
        {
            string window = TakeChars(rest, limit);
            int cut = -1;
            foreach (string mark in new[]
                    { "。", "！", "？", "!", "?", "、", " ", "\n" })
            {
                int found = window.LastIndexOf(
                    mark, StringComparison.Ordinal);
                if (found >= 0)
                {
                    int foundChars =
                        CharCount(window.Substring(0, found));
                    if (foundChars > cut)
                    {
                        cut = foundChars;
                    }
                }
            }
            if (cut < limit / 3)
            {
                cut = limit - 1;
            }
            string head = TakeChars(rest, cut + 1);
            string chunk = head.Trim();
            if (chunk.Length > 0)
            {
                chunks.Add(chunk);
            }
            rest = rest.Substring(head.Length).Trim();
        }
        if (rest.Length > 0)
        {
            chunks.Add(rest);
        }
        chunks.RemoveAll(chunk => chunk.Length == 0);
        return chunks;
    }

    // 💡 数値として読む（数値文字列・真偽もPython版と同じく受ける）
    private static double VoiceNumber(Value? value)
    {
        if (value == null)
        {
            return double.NaN;
        }
        switch (value.Kind)
        {
            case ValueKind.Number:
                return value.Number;
            case ValueKind.Bool:
                return value.Bool ? 1 : 0;
            case ValueKind.Text:
                double parsed;
                return double.TryParse(value.Text.Trim(),
                    NumberStyles.Float,
                    CultureInfo.InvariantCulture, out parsed)
                    ? parsed : double.NaN;
            default:
                return double.NaN;
        }
    }

    // 💡 音声ファイルの相対パスを検査する
    private static string CheckAudioPath(string text, Value stmt)
    {
        string path = text.Trim();
        if (path.Contains("://")
                || path.StartsWith(
                    "http:", StringComparison.Ordinal)
                || path.StartsWith(
                    "https:", StringComparison.Ordinal))
        {
            throw Util.ErrorAt(
                "play ではURLを再生できません。" +
                "Botフォルダへ置いた音声ファイルの" +
                "相対パスを指定してください。", stmt);
        }
        string normalized = path.Replace('\\', '/');
        bool parent = false;
        foreach (string part in normalized.Split('/'))
        {
            if (part == "..")
            {
                parent = true;
            }
        }
        if (normalized.Length == 0
                || normalized.StartsWith(
                    "/", StringComparison.Ordinal)
                || normalized.StartsWith(
                    "~", StringComparison.Ordinal)
                || parent)
        {
            throw Util.ErrorAt(
                "play のパスはBotフォルダ内の" +
                "相対パスにしてください" +
                "（例: audio/chime.mp3）。", stmt);
        }
        string suffix = "";
        int dot = normalized.LastIndexOf('.');
        if (dot >= 0)
        {
            suffix = normalized.Substring(dot).ToLowerInvariant();
        }
        if (suffix != ".mp3" && suffix != ".wav"
                && suffix != ".ogg" && suffix != ".opus"
                && suffix != ".m4a" && suffix != ".flac"
                && suffix != ".webm")
        {
            throw Util.ErrorAt(
                "play できるのは mp3、wav、ogg、opus、" +
                "m4a、flac、webm ファイルです。", stmt);
        }
        return normalized;
    }

    // 💡 動画ファイルの相対パスを検査する（playと同じ決め）
    private static string CheckVideoPath(string text, Value stmt)
    {
        string path = text.Trim();
        if (path.Contains("://")
                || path.StartsWith(
                    "http:", StringComparison.Ordinal)
                || path.StartsWith(
                    "https:", StringComparison.Ordinal))
        {
            throw Util.ErrorAt(
                "start_video ではURLを配信できません。" +
                "Botフォルダへ置いた動画ファイルの" +
                "相対パスを指定してください。", stmt);
        }
        string normalized = path.Replace('\\', '/');
        bool parent = false;
        foreach (string part in normalized.Split('/'))
        {
            if (part == "..")
            {
                parent = true;
            }
        }
        if (normalized.Length == 0
                || normalized.StartsWith(
                    "/", StringComparison.Ordinal)
                || normalized.StartsWith(
                    "~", StringComparison.Ordinal)
                || parent)
        {
            throw Util.ErrorAt(
                "start_video のパスはBotフォルダ内の" +
                "相対パスにしてください" +
                "（例: video/clip.mp4）。", stmt);
        }
        string suffix = "";
        int dot = normalized.LastIndexOf('.');
        if (dot >= 0)
        {
            suffix = normalized.Substring(dot).ToLowerInvariant();
        }
        if (suffix != ".mp4" && suffix != ".mov"
                && suffix != ".webm" && suffix != ".mkv")
        {
            throw Util.ErrorAt(
                "start_video できるのは mp4、mov、webm、mkv " +
                "ファイルです。", stmt);
        }
        return path;
    }

    // 💡 読み上げ上限と超過時の扱い（宣言なしは既定200文字・error）
    private (int Limit, string OnExceed) SpeechLimit(
        Dictionary<string, string>? environ)
    {
        Value? max = Util.Field(BotDecl, "speech_max_chars");
        string onExceed = Util.StrField(BotDecl, "speech_on_exceed");
        Value? speech = Util.Field(BotDecl, "speech");
        if (speech != null && speech.Kind == ValueKind.Record)
        {
            Value? inner = Util.Field(speech, "max_chars")
                ?? Util.Field(speech, "speech_max_chars");
            if (inner != null && inner.Kind == ValueKind.Number)
            {
                max = inner;
            }
            string text = Util.StrField(speech, "on_exceed");
            if (text.Length > 0)
            {
                onExceed = text;
            }
        }
        int limit = 200;
        if (max != null && max.Kind == ValueKind.Number)
        {
            long value = (long)max.Number;
            if (value >= 1 && value <= 2000)
            {
                limit = (int)value;
            }
        }
        // 💡 実接続では環境変数が優先する（dry-runでは読まない）
        string? raw;
        if (environ != null
                && environ.TryGetValue(
                    "SABA_TTS_MAX_CHARS", out raw)
                && raw != null)
        {
            long value;
            if (long.TryParse(raw.Trim(), out value)
                    && value >= 1 && value <= 2000)
            {
                limit = (int)value;
            }
        }
        if (onExceed != "truncate" && onExceed != "split")
        {
            onExceed = "error";
        }
        return (limit, onExceed);
    }

    // 💡 言語コードを検査する（空文字は自動判定）
    private static string CheckLanguage(string text, Value stmt)
    {
        string language = text.Trim();
        if (language.Length == 0)
        {
            return language;
        }
        if (!Regex.IsMatch(language,
                "^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})?$"))
        {
            throw Util.ErrorAt(
                "文字起こしの language は \"ja\" のような" +
                "言語コードにしてください。", stmt);
        }
        return language;
    }

    // 💡 正規アクション1件を作る（フィールド順は仕様どおり）
    private static Value VoiceRecord(string name, string guildId,
        Value channelId, List<Value> args, Value options)
    {
        Value argList = Value.NewList();
        argList.Items.AddRange(args);
        return VoiceRec(
            "kind", Value.FromText("action"),
            "name", Value.FromText(name),
            "guild_id", Value.FromText(guildId),
            "channel_id", channelId,
            "args", argList,
            "options", options);
    }

    // 📌 音声操作を正規形へそろえる
    // 💡 戻り値は（記録、参加先チャンネル）の列。告知sendが先頭
    private List<(Value Record, Value? Channel)>
        NormalizeVoiceAction(Value stmt, string name,
            string guildId, List<Value> args, Value options,
            Value? noticeChannel, int queueCount,
            Dictionary<string, string>? environ)
    {
        if (guildId.Length == 0 || guildId == "dm")
        {
            throw Util.ErrorAt(
                name + " はサーバー内だけで使えます。", stmt);
        }
        if (Util.Field(BotDecl, "intents") != null)
        {
            bool has = false;
            foreach (Value item in
                    Util.ArrField(BotDecl, "intents"))
            {
                if (Util.ToText(item) == "guild_voice_states")
                {
                    has = true;
                }
            }
            if (!has)
            {
                throw Util.ErrorAt(
                    name + " には bot 宣言の intents に " +
                    "guild_voice_states が必要です。", stmt);
            }
        }
        List<string> allowed;
        switch (name)
        {
            case "join_voice":
                allowed = new List<string> { "listen", "reason" };
                break;
            case "play":
                allowed = new List<string> { "volume", "loop" };
                break;
            case "speak":
                allowed = new List<string>
                    { "speaker", "rate", "volume" };
                break;
            case "start_recording":
                allowed = new List<string>
                {
                    "consent_notice", "notice_channel",
                    "max_seconds", "language", "transcribe",
                    "keep_recording",
                };
                break;
            case "stop_recording":
                allowed = new List<string>
                    { "transcribe", "keep_recording" };
                break;
            case "start_video":
                allowed = new List<string> { "loop" };
                break;
            default:
                allowed = new List<string>();
                break;
        }
        foreach (KeyValuePair<string, Value> field
                in options.Fields)
        {
            if (!allowed.Contains(field.Key))
            {
                List<string> names = new List<string>(allowed);
                names.Sort(StringComparer.Ordinal);
                throw Util.ErrorAt(
                    name + " に " + field.Key +
                    " は書けません。使えるのは " +
                    (names.Count == 0
                        ? "なし" : string.Join("、", names)) +
                    " です。", stmt);
            }
        }
        Value arg0 = args.Count > 0 ? args[0] : Value.Null;
        List<(Value, Value?)> output =
            new List<(Value, Value?)>();
        if (name == "join_voice")
        {
            string channelId = arg0.Kind == ValueKind.Record
                ? Util.StrField(arg0, "id") : "";
            if (channelId.Length == 0)
            {
                throw Util.ErrorAt(
                    "参加先のボイスチャンネルがありません。" +
                    "先にVCへ入ってから実行してください。", stmt);
            }
            string kind = Util.StrField(arg0, "type");
            if (!Util.Truthy(Util.Field(arg0, "voice"))
                    && kind != "voice" && kind != "stage_voice")
            {
                throw Util.ErrorAt(
                    "join_voice にはボイスチャンネルが必要です。" +
                    "member.voice_channel や voice_channel 型の" +
                    "オプションを使ってください。", stmt);
            }
            bool listen = Util.Truthy(
                Util.Field(options, "listen"));
            if (listen && !VoiceRecordingDeclared())
            {
                throw Util.ErrorAt(
                    "join_voice listen には bot 宣言の " +
                    "voice_recording enabled が必要です。" +
                    "音声受信は明示opt-inのときだけ" +
                    "有効になります。", stmt);
            }
            output.Add((VoiceRecord(name, guildId,
                Value.FromText(channelId),
                new List<Value> { Value.FromText(channelId) },
                VoiceRec(
                    "listen", Value.FromBool(listen),
                    "reason", Value.FromText(
                        Util.Field(options, "reason") == null
                            ? ""
                            : Util.ToText(Util.Field(
                                options, "reason"))))),
                arg0));
            return output;
        }
        if (name == "start_video")
        {
            string path = CheckVideoPath(
                Util.ToText(arg0), stmt);
            output.Add((VoiceRecord(name, guildId, Value.Null,
                new List<Value> { Value.FromText(path) },
                VoiceRec(
                    "loop", Value.FromBool(Util.Truthy(
                        Util.Field(options, "loop"))))),
                null));
            return output;
        }
        if (name == "play" || name == "speak")
        {
            if (queueCount >= 20)
            {
                throw Util.ErrorAt(
                    "再生キューがいっぱいです（20件まで）。" +
                    "stop_playback で止めるか、終わるまで" +
                    "待ってください。", stmt);
            }
            double volume = 1.0;
            if (Util.Field(options, "volume") != null)
            {
                volume = VoiceNumber(
                    Util.Field(options, "volume"));
                if (!(volume >= 0 && volume <= 2))
                {
                    throw Util.ErrorAt(
                        "volume は0〜2にしてください。", stmt);
                }
            }
            if (name == "play")
            {
                string path = CheckAudioPath(
                    Util.ToText(arg0), stmt);
                output.Add((VoiceRecord(name, guildId, Value.Null,
                    new List<Value> { Value.FromText(path) },
                    VoiceRec(
                        "volume", Value.FromNumber(volume),
                        "loop", Value.FromBool(Util.Truthy(
                            Util.Field(options, "loop"))))),
                    null));
                return output;
            }
            double rate = 1.0;
            if (Util.Field(options, "rate") != null)
            {
                rate = VoiceNumber(Util.Field(options, "rate"));
                if (!(rate >= 0.5 && rate <= 2))
                {
                    throw Util.ErrorAt(
                        "rate は0.5〜2にしてください。", stmt);
                }
            }
            Value speaker = Value.Null;
            Value? speakerValue = Util.Field(options, "speaker");
            if (speakerValue != null
                    && speakerValue.Kind != ValueKind.Null)
            {
                double value = VoiceNumber(speakerValue);
                if (value != Math.Truncate(value)
                        || !(value >= 0 && value <= 10000))
                {
                    throw Util.ErrorAt(
                        "speaker は0〜10000の整数に" +
                        "してください。", stmt);
                }
                speaker = Value.FromNumber(value);
            }
            string speechText = SanitizeMentionsText(
                CleanSpeechText(Util.ToText(arg0)));
            if (speechText.Length == 0)
            {
                throw Util.ErrorAt(
                    "speak の文章が空です。", stmt);
            }
            (int limit, string onExceed) = SpeechLimit(environ);
            int count = CharCount(speechText);
            List<string> chunks;
            if (count > limit && onExceed == "error")
            {
                throw Util.ErrorAt(
                    "speak の文章は" + limit +
                    "文字以内にしてください。上限は bot 宣言の " +
                    "speech { max_chars 数値 } か環境変数 " +
                    "SABA_TTS_MAX_CHARS で変えられ、" +
                    "on_exceed split / truncate も選べます。",
                    stmt);
            }
            else if (onExceed == "truncate")
            {
                chunks = new List<string>
                    { TakeChars(speechText, limit) };
            }
            else if (onExceed == "split")
            {
                chunks = SplitSpeech(speechText, limit);
            }
            else
            {
                chunks = new List<string> { speechText };
            }
            if (queueCount + chunks.Count > 20)
            {
                throw Util.ErrorAt(
                    "再生キューがいっぱいです（20件まで）。" +
                    "stop_playback で止めるか、終わるまで" +
                    "待ってください。", stmt);
            }
            foreach (string chunk in chunks)
            {
                output.Add((VoiceRecord(name, guildId, Value.Null,
                    new List<Value> { Value.FromText(chunk) },
                    VoiceRec(
                        "speaker", speaker,
                        "rate", Value.FromNumber(rate),
                        "volume", Value.FromNumber(volume))),
                    null));
            }
            return output;
        }
        if (name == "start_recording")
        {
            if (!VoiceRecordingDeclared())
            {
                throw Util.ErrorAt(
                    "start_recording には bot 宣言の " +
                    "voice_recording enabled が必要です。" +
                    "録音は既定で無効です。", stmt);
            }
            string rawNotice = Util.ToText(
                Util.Field(options, "consent_notice"));
            if (rawNotice.Trim().Length == 0)
            {
                throw Util.ErrorAt(
                    "start_recording には consent_notice が" +
                    "必要です（例: start_recording " +
                    "consent_notice \"録音を開始します\" " +
                    "max_seconds 60）。参加者への告知なしに" +
                    "録音はできません。", stmt);
            }
            string notice = SanitizeMentionsText(rawNotice.Trim());
            int count = CharCount(notice);
            if (count < 1 || count > 500)
            {
                throw Util.ErrorAt(
                    "consent_notice は1〜500文字にしてください。",
                    stmt);
            }
            string noticeId;
            Value? noticeOption =
                Util.Field(options, "notice_channel");
            if (noticeOption != null)
            {
                noticeId = noticeOption.Kind == ValueKind.Record
                    ? Util.StrField(noticeOption, "id")
                    : Util.ToText(noticeOption).Trim();
            }
            else
            {
                noticeId = noticeChannel != null
                        && noticeChannel.Kind == ValueKind.Record
                    ? Util.StrField(noticeChannel, "id") : "";
            }
            if (noticeId.Length == 0)
            {
                throw Util.ErrorAt(
                    "録音の告知先チャンネルがありません。" +
                    "notice_channel で指定してください。", stmt);
            }
            double maxSeconds = 60;
            if (Util.Field(options, "max_seconds") != null)
            {
                maxSeconds = VoiceNumber(
                    Util.Field(options, "max_seconds"));
                if (maxSeconds != Math.Truncate(maxSeconds)
                        || !(maxSeconds >= 1
                            && maxSeconds <= 600))
                {
                    throw Util.ErrorAt(
                        "max_seconds は1〜600の整数に" +
                        "してください。", stmt);
                }
            }
            string language = CheckLanguage(Util.ToText(
                Util.Field(options, "language")), stmt);
            output.Add((VoiceRec(
                "kind", Value.FromText("send"),
                "text", Value.FromText(notice),
                "channel", Value.FromText(noticeId)), null));
            output.Add((VoiceRecord(name, guildId, Value.Null,
                new List<Value>(), VoiceRec(
                    "consent_notice", Value.FromText(notice),
                    "notice_channel_id",
                        Value.FromText(noticeId),
                    "max_seconds", Value.FromNumber(maxSeconds),
                    "language", Value.FromText(language),
                    "transcribe", Value.FromBool(Util.Truthy(
                        Util.Field(options, "transcribe"))),
                    "keep_recording", Value.FromBool(Util.Truthy(
                        Util.Field(options, "keep_recording"))))),
                null));
            return output;
        }
        if (name == "stop_recording")
        {
            // 💡 止める操作は宣言が無くても許可する
            output.Add((VoiceRecord(name, guildId, Value.Null,
                new List<Value>(), VoiceRec(
                    "transcribe", Value.FromBool(Util.Truthy(
                        Util.Field(options, "transcribe"))),
                    "keep_recording", Value.FromBool(Util.Truthy(
                        Util.Field(options, "keep_recording"))))),
                null));
            return output;
        }
        output.Add((VoiceRecord(name, guildId, Value.Null,
            new List<Value>(), Value.NewRecord()), null));
        return output;
    }

    // 💡 Botフォルダ内相対パスを検査する（Python版mediaと同等）
    private static string ValidateRelativePath(string text,
            string what, Value stmt)
    {
        string raw = text.Trim().Replace('\\', '/');
        if (raw.Contains("://")
                || raw.StartsWith(
                    "http:", StringComparison.Ordinal)
                || raw.StartsWith(
                    "https:", StringComparison.Ordinal))
        {
            throw Util.ErrorAt(
                what + " ではURLを使えません。" +
                "Botフォルダへ置いたファイルの相対パスを" +
                "指定してください。", stmt);
        }
        List<string> parts = new List<string>();
        foreach (string part in raw.Split('/'))
        {
            if (part.Length > 0 && part != ".")
            {
                parts.Add(part);
            }
        }
        if (parts.Count == 0
                || raw.StartsWith("/", StringComparison.Ordinal)
                || raw.StartsWith("~", StringComparison.Ordinal)
                || parts.Contains("..")
                || parts[0].Contains(":"))
        {
            throw Util.ErrorAt(
                what + " のパスはBotフォルダ内の" +
                "相対パスにしてください" +
                "（例: assets/cat.png）。", stmt);
        }
        string path = string.Join("/", parts);
        string suffix = "";
        int dot = path.LastIndexOf('.');
        if (dot >= 0)
        {
            suffix = path.Substring(dot).ToLowerInvariant();
        }
        if (suffix == ".exe" || suffix == ".dll"
                || suffix == ".bat" || suffix == ".cmd"
                || suffix == ".sh" || suffix == ".ps1"
                || suffix == ".msi" || suffix == ".com"
                || suffix == ".scr" || suffix == ".jar"
                || suffix == ".app" || suffix == ".dmg"
                || suffix == ".vbs" || suffix == ".js"
                || suffix == ".html" || suffix == ".htm")
        {
            throw Util.ErrorAt(
                what + " では実行形式のファイル（" + suffix +
                "）を扱えません。", stmt);
        }
        if (suffix != ".flac" && suffix != ".m4a"
                && suffix != ".mp3" && suffix != ".ogg"
                && suffix != ".opus" && suffix != ".wav"
                && suffix != ".webm")
        {
            throw Util.ErrorAt(
                what + " に使えるのは.flac、.m4a、.mp3、.ogg、" +
                ".opus、.wav、.webm ファイルです。", stmt);
        }
        return path;
    }

    // 📌 音声系組み込みを正規化する（host_callの引数列を返す）
    private List<Value> NormalizeVoiceBuiltin(Value stmt,
        string name, List<Value> args)
    {
        List<Value> output = new List<Value>();
        if (name == "tts_speakers")
        {
            return output;
        }
        Value first = args.Count > 0 ? args[0] : Value.Null;
        string raw;
        if (first.Kind == ValueKind.Record)
        {
            raw = Util.StrField(first, "path");
            if (raw.Length == 0)
            {
                raw = Util.StrField(first, "filename");
            }
        }
        else
        {
            raw = Util.ToText(first);
        }
        if (name == "transcribe_file")
        {
            string path = ValidateRelativePath(raw, name, stmt);
            Value? options = args.Count > 1 ? args[1] : null;
            string language = CheckLanguage(
                options != null
                        && options.Kind == ValueKind.Record
                    ? Util.StrField(options, "language") : "",
                stmt);
            string prompt = options != null
                    && options.Kind == ValueKind.Record
                ? Util.StrField(options, "prompt") : "";
            if (CharCount(prompt) > 2000)
            {
                throw Util.ErrorAt(
                    "文字起こしの prompt は2000文字までに" +
                    "してください。", stmt);
            }
            output.Add(Value.FromText(path));
            output.Add(VoiceRec(
                "language", Value.FromText(language),
                "prompt", Value.FromText(prompt)));
            return output;
        }
        // 💡 delete_recording
        if (!VoiceRecordingDeclared())
        {
            throw Util.ErrorAt(
                "delete_recording には bot 宣言の " +
                "voice_recording enabled が必要です。", stmt);
        }
        string deletePath = ValidateRelativePath(raw, name, stmt);
        if (!deletePath.StartsWith(
                "recordings/", StringComparison.Ordinal))
        {
            throw Util.ErrorAt(
                "delete_recording できるのは recordings/ 配下の" +
                "録音だけです。", stmt);
        }
        output.Add(Value.FromText(deletePath));
        return output;
    }

    // 💡 録音レコード（項目順は仕様どおり）
    internal static Value RecordingRecord(string path,
        Value? channel, string guildId, string guildName,
        int memberCount)
    {
        string filename = path.Substring(
            path.LastIndexOf('/') + 1);
        return VoiceRec(
            "path", Value.FromText(path),
            "filename", Value.FromText(filename),
            "size", Value.FromNumber(44),
            "duration_seconds", Value.FromNumber(1),
            "channel", ChannelSummary(channel),
            "guild", VoiceRec(
                "id", Value.FromText(guildId),
                "name", Value.FromText(guildName)),
            "member_count", Value.FromNumber(memberCount),
            "transcribed", Value.FromBool(false),
            "deleted", Value.FromBool(false));
    }

    // 💡 文字起こしレコード（項目順は仕様どおり）
    internal static Value TranscriptRecord(string text,
        string language, double durationSeconds, Value? channel,
        string guildId, string guildName)
    {
        return VoiceRec(
            "text", Value.FromText(text),
            "language", Value.FromText(language),
            "duration_seconds", Value.FromNumber(durationSeconds),
            "member", Value.Null,
            "channel", ChannelSummary(channel),
            "guild", VoiceRec(
                "id", Value.FromText(guildId),
                "name", Value.FromText(guildName)),
            "recording", Value.Null);
    }

    // 💡 サイドカー応答（状態コードと本文）
    internal sealed class VoiceSidecarResponse
    {
        public int Status { get; }
        public string Body { get; }

        public VoiceSidecarResponse(int status, string body)
        {
            Status = status;
            Body = body ?? "";
        }
    }

    // 💡 テスト用の差し替え（nullなら実HTTPで送る）
    internal Func<string, string, string, VoiceSidecarResponse>?
        VoiceTransport { get; set; }

    // 💡 環境変数を読む（Environ優先、無ければ実環境）
    private string? VoiceEnv(string name)
    {
        string? value;
        if (Environ.TryGetValue(name, out value))
        {
            return value;
        }
        return Environment.GetEnvironmentVariable(name);
    }

    // 🔐 サイドカー接続先とトークンを環境変数から読む
    // 💡 接続先の既定は http://127.0.0.1:8791（経路は付けない）
    private (string Url, string Token) VoiceSidecarConfig(
        Value stmt)
    {
        string? rawUrl = VoiceEnv("SABA_VOICE_SIDECAR_URL");
        string url = string.IsNullOrWhiteSpace(rawUrl)
            ? "http://127.0.0.1:8791" : rawUrl.Trim();
        Uri? uri;
        bool parsed = Uri.TryCreate(
            url, UriKind.Absolute, out uri);
        string hostName = parsed && uri != null ? uri.Host : "";
        bool local = hostName.Equals(
                "localhost", StringComparison.OrdinalIgnoreCase)
            || hostName == "127.0.0.1"
            || hostName == "::1"
            || hostName == "[::1]";
        if (!parsed || uri == null || uri.Scheme != "http"
                || !local || uri.UserInfo.Length > 0
                || uri.Fragment.Length > 0
                || uri.Query.Length > 0
                || (uri.AbsolutePath.Length > 0
                    && uri.AbsolutePath != "/")
                || url.EndsWith("/", StringComparison.Ordinal))
        {
            throw Util.ErrorAt(
                "音声サイドカーの接続先は " +
                "http://127.0.0.1:8791 のようなlocalhostのURLに" +
                "してください。", stmt);
        }
        string? token = VoiceEnv("SABA_VOICE_SIDECAR_TOKEN");
        if (string.IsNullOrWhiteSpace(token))
        {
            throw Util.ErrorAt(
                "環境変数 SABA_VOICE_SIDECAR_TOKEN が" +
                "設定されていません。", stmt);
        }
        return (url, token.Trim());
    }

    // 🔐 音声サイドカーへ要求を送る（bearerトークン必須・localhost限定）
    // 💡 エラー応答はサイドカーの日本語文をそのまま返す
    internal Value VoiceSidecarRequest(Value stmt, string method,
        string path, Value? payload)
    {
        (string baseUrl, string token) = VoiceSidecarConfig(stmt);
        string url = baseUrl + path;
        JsonNode? payloadNode = payload == null
            ? null : Util.ToJson(payload);
        string json = payload == null ? ""
            : payloadNode == null ? "{}"
            : Util.CanonicalJsonText(payloadNode);
        VoiceSidecarResponse response;
        try
        {
            if (VoiceTransport != null && method == "POST")
            {
                response = VoiceTransport(url, token, json);
            }
            else
            {
                using SocketsHttpHandler handler =
                    new SocketsHttpHandler
                    {
                        AllowAutoRedirect = false,
                        UseProxy = false,
                        ConnectTimeout =
                            TimeSpan.FromSeconds(5),
                    };
                using HttpClient client = new HttpClient(handler);
                // 💡 文字起こしは最長録音でも終わるまで待つ
                string actionName = payload == null
                    ? "" : Util.StrField(payload, "name");
                client.Timeout = TimeSpan.FromSeconds(
                    actionName == "transcribe_file"
                    || actionName == "stop_recording"
                    ? 660 : 120);
                using HttpRequestMessage request =
                    new HttpRequestMessage(
                        method == "POST"
                            ? HttpMethod.Post : HttpMethod.Get,
                        url);
                request.Headers.TryAddWithoutValidation(
                    "Authorization", "Bearer " + token);
                request.Headers.TryAddWithoutValidation(
                    "User-Agent", "SabaLang/0.40.0");
                if (method == "POST")
                {
                    request.Content = new StringContent(
                        json, Encoding.UTF8, "application/json");
                }
                using HttpResponseMessage sent = client
                    .SendAsync(request).GetAwaiter().GetResult();
                string sentBody = sent.Content
                    .ReadAsStringAsync().GetAwaiter().GetResult();
                response = new VoiceSidecarResponse(
                    (int)sent.StatusCode, sentBody);
            }
        }
        catch (Exception ex) when (
            ex is HttpRequestException
            || ex is TaskCanceledException)
        {
            throw Util.ErrorAt(
                "音声サイドカーへ接続できませんでした。" +
                "saba voice-sidecar が起動しているか、" +
                "SABA_VOICE_SIDECAR_URL が正しいか" +
                "確認してください。", stmt);
        }
        string body = response.Body;
        if (body.Length > 1024 * 1024)
        {
            body = body.Substring(0, 1024 * 1024);
        }
        Value? map = null;
        try
        {
            using JsonDocument document = JsonDocument.Parse(body);
            map = Util.FromJson(document.RootElement);
        }
        catch (Exception)
        {
            // 💡 JSONでない応答は下の状態判定で扱う
        }
        bool ok = map != null
            && Util.Truthy(Util.Field(map, "ok"));
        if (response.Status < 200 || response.Status >= 300
                || !ok)
        {
            string detail = map == null
                ? "" : Util.StrField(map, "error");
            if (detail.Trim().Length > 0)
            {
                throw Util.ErrorAt(
                    detail.Replace(token, "***"), stmt);
            }
            throw Util.ErrorAt(
                "音声サイドカーがエラーを返しました" +
                "（HTTP " + response.Status + "）。", stmt);
        }
        return map ?? Value.NewRecord();
    }

    // 🔐 正規アクションをサイドカーへ委譲する（kindを除いた本文）
    private Value DelegateVoiceAction(Value stmt, Value record)
    {
        Value payload = VoiceRec(
            "name", Util.Field(record, "name") ?? Value.Null,
            "guild_id",
                Util.Field(record, "guild_id") ?? Value.Null,
            "channel_id",
                Util.Field(record, "channel_id") ?? Value.Null,
            "args", Util.Field(record, "args") ?? Value.NewList(),
            "options",
                Util.Field(record, "options")
                    ?? Value.NewRecord());
        return VoiceSidecarRequest(stmt, "POST", "/v1/voice",
            payload);
    }

    // 💡 voice_statusで状態写しを取り直す（失敗時は写しを保つ）
    internal bool TryRefreshVoiceStatus(string guildId)
    {
        try
        {
            Value payload = VoiceRec(
                "name", Value.FromText("voice_status"),
                "guild_id", Value.FromText(guildId),
                "channel_id", Value.Null,
                "args", Value.NewList(),
                "options", Value.NewRecord());
            Value data = VoiceSidecarRequest(Value.Null,
                "POST", "/v1/voice", payload);
            UpdateVoiceStatus(guildId,
                Util.Field(data, "status"));
            return true;
        }
        catch (SabaException)
        {
            // 💡 音声操作の時点で明示エラーにするためここでは保つ
            return false;
        }
    }

    // 💡 音声イベントを取得する（長ポーリング）
    internal Value FetchVoiceEvents(long since, double waitSeconds)
    {
        return VoiceSidecarRequest(Value.Null, "GET",
            "/v1/voice/events?since=" + since +
            "&wait_seconds=" + waitSeconds.ToString(
                CultureInfo.InvariantCulture), null);
    }

    // 💡 サーバーのvoice状態を取り出す（ホスト提供分を採用）
    internal Value VoiceStatusFor(string guildId, Value? provided)
    {
        Value status;
        if (VoiceStatuses.TryGetValue(guildId, out status))
        {
            return status;
        }
        status = InitialVoiceStatus();
        if (provided != null
                && provided.Kind == ValueKind.Record
                && provided.Has("connected"))
        {
            foreach (KeyValuePair<string, Value> field
                    in provided.Fields)
            {
                status.Set(field.Key, field.Value);
            }
            double count = VoiceNumber(
                Util.Field(status, "queue_count"));
            if (count > 0)
            {
                List<string> queue = new List<string>();
                for (int i = 0; i < (int)count; i++)
                {
                    queue.Add("");
                }
                VoiceQueues[guildId] = queue;
            }
        }
        VoiceStatuses[guildId] = status;
        return status;
    }

    // 💡 サイドカー応答の状態で写しを更新する
    internal void UpdateVoiceStatus(string guildId, Value? provided)
    {
        if (provided == null
                || provided.Kind != ValueKind.Record)
        {
            return;
        }
        Value status = VoiceStatusFor(guildId, null);
        foreach (KeyValuePair<string, Value> field
                in provided.Fields)
        {
            status.Set(field.Key, field.Value);
        }
        double count = VoiceNumber(
            Util.Field(status, "queue_count"));
        List<string> queue;
        if (!VoiceQueues.TryGetValue(guildId, out queue))
        {
            queue = new List<string>();
            VoiceQueues[guildId] = queue;
        }
        int target = (int)Math.Max(0, count);
        while (queue.Count > target)
        {
            queue.RemoveAt(queue.Count - 1);
        }
        while (queue.Count < target)
        {
            queue.Add("");
        }
    }

    // 📌 音声操作を実行する（dry-runは記録、実接続はサイドカー委譲）
    private void RunVoiceAction(Value stmt, string name,
        List<Value> args, Value options, Scope scope)
    {
        Value? guild;
        scope.Context.TryGetValue("guild", out guild);
        string guildId = Util.StrField(guild, "id");
        Value? providedVoice;
        scope.Context.TryGetValue("voice", out providedVoice);
        Value status = VoiceStatusFor(guildId, providedVoice);
        List<string> queue;
        if (!VoiceQueues.TryGetValue(guildId, out queue))
        {
            queue = new List<string>();
            VoiceQueues[guildId] = queue;
        }
        bool live = Host != null && !DryRun;
        // 💡 dry-runでは実環境を読まない
        Dictionary<string, string>? speechEnviron = null;
        if (live)
        {
            speechEnviron = new Dictionary<string, string>();
            string? value = VoiceEnv("SABA_TTS_MAX_CHARS");
            if (value != null)
            {
                speechEnviron["SABA_TTS_MAX_CHARS"] = value;
            }
        }
        Value? noticeChannel;
        scope.Context.TryGetValue("channel", out noticeChannel);
        List<(Value Record, Value? Channel)> results =
            NormalizeVoiceAction(stmt, name, guildId, args,
                options, noticeChannel, queue.Count,
                speechEnviron);
        foreach ((Value record, Value? channel) in results)
        {
            if (Util.StrField(record, "kind") == "send")
            {
                // 💡 録音の告知は開始前に通常送信する
                if (live)
                {
                    Value? sent = Host!.HostMessage(
                        record, scope.Context);
                    if (sent == null)
                    {
                        Actions.Add(record);
                    }
                }
                else
                {
                    Actions.Add(record);
                }
                continue;
            }
            if (live)
            {
                Host!.FlushActions();
                Value data = DelegateVoiceAction(stmt, record);
                ApplyVoiceAction(status, queue, record, channel);
                if (data.Has("status"))
                {
                    UpdateVoiceStatus(guildId,
                        Util.Field(data, "status"));
                }
            }
            else
            {
                Actions.Add(record);
                ApplyVoiceAction(status, queue, record, channel);
            }
        }
    }

    // 📌 音声系組み込みを実行する
    // 💡 dry-runはhost_call記録と決定的な戻り値、実接続は委譲
    private Value VoiceBuiltin(Value expr, string name,
        List<Value> args, Dictionary<string, Value> context)
    {
        List<Value> normalized =
            NormalizeVoiceBuiltin(expr, name, args);
        Value? guild;
        context.TryGetValue("guild", out guild);
        string guildId = Util.StrField(guild, "id");
        if (Host != null && !DryRun)
        {
            Host.FlushActions();
            Value argList = Value.NewList();
            argList.Items.AddRange(normalized);
            Value payload = VoiceRec(
                "name", Value.FromText(name),
                "guild_id", name == "tts_speakers"
                        || guildId.Length == 0
                    ? Value.Null : Value.FromText(guildId),
                "channel_id", Value.Null,
                "args", argList,
                "options", Value.NewRecord());
            Value data = VoiceSidecarRequest(
                expr, "POST", "/v1/voice", payload);
            if (name == "tts_speakers")
            {
                return Util.Field(data, "speakers")
                    ?? Value.NewList();
            }
            if (name == "delete_recording")
            {
                return Value.FromBool(Util.Truthy(
                    Util.Field(data, "deleted")));
            }
            return Util.Field(data, "transcript") ?? Value.Null;
        }
        Value hostArgs = Value.NewList();
        hostArgs.Items.AddRange(normalized);
        Actions.Add(VoiceRec(
            "kind", Value.FromText("host_call"),
            "name", Value.FromText(name),
            "args", hostArgs));
        if (name == "tts_speakers")
        {
            return Value.NewList();
        }
        if (name == "delete_recording")
        {
            return Value.FromBool(true);
        }
        Value? options = normalized.Count > 1
            ? normalized[1] : null;
        Value? channel;
        context.TryGetValue("channel", out channel);
        return TranscriptRecord("（偽Discordの文字起こし）",
            options == null
                ? "" : Util.StrField(options, "language"),
            0, channel, guildId, Util.StrField(guild, "name"));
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
        uint state = unchecked((uint)RngState + 0x6D2B79F5u);
        RngState = state;
        uint value = state;
        value = unchecked((value ^ (value >> 15)) *
            (value | 1u));
        value ^= unchecked(value +
            ((value ^ (value >> 7)) * (value | 61u)));
        return (value ^ (value >> 14)) / 4294967296.0;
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
            plan.Headers["User-Agent"] = "SabaLang/0.40.0";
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
                : Util.CanonicalJsonText(node);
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
        Value recordedOptions = options.Kind == ValueKind.Record
            ? options
            : Value.NewRecord();
        // 💡 POST/PUT/PATCHの2番目は本体の略記も受ける
        // 💡 （Python本体runtimeと同じ。dry-run記録は元の形）
        if (!DryRun && name != "http_request" &&
            (method == "POST" || method == "PUT" ||
                method == "PATCH") && args.Count > 1 &&
            args[1].Kind != ValueKind.Null)
        {
            HashSet<string> optionKeys = new HashSet<string>
            {
                "headers", "body", "json", "timeout", "max_bytes",
                "follow_redirects", "bearer_env", "header_env",
                "query",
            };
            Value payload = args[1];
            Value effective = Value.NewRecord();
            if (payload.Kind == ValueKind.Record &&
                payload.Fields.Count > 0 &&
                payload.Fields.All(field =>
                    optionKeys.Contains(field.Key)))
            {
                foreach (KeyValuePair<string, Value> field in
                    payload.Fields)
                {
                    effective.Set(field.Key, field.Value);
                }
            }
            else if (payload.Kind == ValueKind.Record ||
                payload.Kind == ValueKind.List)
            {
                effective.Set("json", payload);
            }
            else
            {
                effective.Set("body",
                    Value.FromText(Util.ToText(payload)));
            }
            if (args.Count > 2 &&
                args[2].Kind != ValueKind.Null)
            {
                if (args[2].Kind != ValueKind.Record)
                {
                    throw HttpError(
                        name + " のオプションはレコードに" +
                        "してください。", line);
                }
                foreach (KeyValuePair<string, Value> field in
                    args[2].Fields)
                {
                    effective.Set(field.Key, field.Value);
                }
            }
            options = effective;
        }
        if (options.Kind != ValueKind.Record)
        {
            options = Value.NewRecord();
        }
        // 🔐 dry-runはURLだけ検証し、本体略記のキーは弾かない
        HttpPlan plan = DryRun
            ? PrepareHttp(method, rawUrl, Value.NewRecord(), line)
            : PrepareHttp(method, rawUrl, options, line);
        if (DryRun)
        {
            Value action = Value.NewRecord();
            action.Set("kind", Value.FromText("host_call"));
            action.Set("name", Value.FromText(name));
            Value summaryArgs = Value.NewList();
            summaryArgs.Items.Add(Value.FromText(rawUrl));
            summaryArgs.Items.Add(HostSummary(recordedOptions));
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
        if (name == "emoji_mention")
        {
            if (args.Count == 0)
            {
                return Value.FromText("");
            }
            Value target = args[0];
            if (target.Kind == ValueKind.Record)
            {
                Value? mention = target.Get("mention");
                if (mention != null &&
                    Util.Truthy(mention))
                {
                    return Value.FromText(Util.ToText(mention));
                }
                string animated = Util.Truthy(
                    target.Get("animated")) ? "a" : "";
                return Value.FromText(
                    "<" + animated + ":" +
                    Util.ToText(target.Get("name")) + ":" +
                    Util.ToText(target.Get("id")) + ">");
            }
            return Value.FromText(Util.ToText(target));
        }
        if (IsMediaBuiltin(name))
        {
            // 💡 実接続（ホストあり）だけ実際に生成・加工し、
            // 💡 dry-run / テストでは決定的な記述子を返す
            if (Host != null && !DryRun)
            {
                return MediaLive(name, args, line);
            }
            return MediaDescriptor(name, args, line);
        }
        if (name == "run_external")
        {
            return RunExternalBuiltin(args, line);
        }
        if (IsVoiceBuiltin(name))
        {
            return VoiceBuiltin(expr, name, args, scope.Context);
        }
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
                // 💡 Python参照実装と同じ対応表だけを使う
                // 💡 （role_members等はdry-runでは空一覧）
                string key = name == "list_channels" ||
                        name == "search_channels" ||
                        name == "list_categories" ? "channels"
                    : name == "list_roles" ||
                        name == "search_roles" ? "roles"
                    : name == "list_members" ||
                        name == "search_members" ? "members"
                    : name == "list_invites" ? "invites"
                    : name == "list_threads" ? "threads"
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
                Value raw = ArgAt(args, 0);
                string path;
                if (raw.Kind == ValueKind.Record)
                {
                    Value? picked = raw.Get("name");
                    if (picked == null ||
                        Util.ToText(picked).Length == 0)
                    {
                        picked = raw.Get("filename");
                    }
                    if (picked == null ||
                        Util.ToText(picked).Length == 0)
                    {
                        picked = raw.Get("url");
                    }
                    path = Util.ToText(picked);
                }
                else
                {
                    path = Util.ToText(raw);
                }
                string filename = path.Replace('\\', '/')
                    .TrimEnd('/');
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
                return StoreBuiltin(name, args, context, line);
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

    // 💡 store列挙・集計。Python実接続と同じ意味論で、範囲・項目・
    // 💡 shared振り分け・現在サーバー絞り込みを行う
    private Value StoreBuiltin(string name, List<Value> args,
        Dictionary<string, Value> context, int line)
    {
        string scopeName;
        string fieldName;
        int limit = 0;
        if (name == "top_members")
        {
            scopeName = "member";
            fieldName = Util.ToText(ArgAt(args, 0));
            Value rawLimit = ArgAt(args, 1);
            if (rawLimit.Kind != ValueKind.Number ||
                rawLimit.Number != Math.Floor(rawLimit.Number) ||
                rawLimit.Number < 1 || rawLimit.Number > 100)
            {
                throw new SabaException(
                    "top_members の件数は1〜100にしてください。（" +
                    line + "行目）");
            }
            limit = (int)rawLimit.Number;
        }
        else
        {
            scopeName = Util.ToText(ArgAt(args, 0));
            fieldName = Util.ToText(ArgAt(args, 1));
        }
        if (scopeName != "guild" && scopeName != "member" &&
            scopeName != "global")
        {
            throw new SabaException(
                "store の範囲は guild、member、global の" +
                "どれかです。（" + line + "行目）");
        }
        Value? decl = null;
        foreach (Value store in Util.ArrField(Ir, "stores"))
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
                "store " + scopeName + " の宣言が必要です。（" +
                line + "行目）");
        }
        Value? fieldDecl = null;
        List<string> fieldNames = new List<string>();
        foreach (Value field in Util.ArrField(decl, "fields"))
        {
            fieldNames.Add(Util.StrField(field, "name"));
            if (Util.StrField(field, "name") == fieldName)
            {
                fieldDecl = field;
            }
        }
        if (fieldDecl == null)
        {
            throw new SabaException(
                scopeName + "_store に項目 " + fieldName +
                " がありません。使えるのは " +
                string.Join("、", fieldNames) + " です。（" +
                line + "行目）");
        }
        Value data = Util.BoolField(fieldDecl, "shared")
            ? _sharedData : _storeData;
        Value? guild;
        context.TryGetValue("guild", out guild);
        string guildId = guild == null
            ? "" : Util.ToText(guild.Get("id"));
        List<Value> rows = new List<Value>();
        foreach (KeyValuePair<string, Value> entry in data.Fields)
        {
            Value bucket = entry.Value;
            if (bucket.Kind != ValueKind.Record ||
                !bucket.Has(fieldName))
            {
                continue;
            }
            string key = entry.Key;
            Value row = Value.NewRecord();
            if (scopeName == "member")
            {
                if (!key.StartsWith("member:",
                        StringComparison.Ordinal))
                {
                    continue;
                }
                string scopeId = key.Substring("member:".Length);
                int splitAt = scopeId.IndexOf(':');
                string savedGuild = splitAt >= 0
                    ? scopeId.Substring(0, splitAt) : scopeId;
                string memberId = splitAt >= 0
                    ? scopeId.Substring(splitAt + 1) : "";
                if (guildId.Length > 0 && savedGuild != guildId)
                {
                    continue;
                }
                row.Set("id", Value.FromText(scopeId));
                row.Set("guild_id", Value.FromText(savedGuild));
                row.Set("member_id", Value.FromText(memberId));
            }
            else if (scopeName == "guild")
            {
                if (!key.StartsWith("guild:",
                        StringComparison.Ordinal))
                {
                    continue;
                }
                string scopeId = key.Substring("guild:".Length);
                row.Set("id", Value.FromText(scopeId));
                row.Set("guild_id", Value.FromText(scopeId));
            }
            else
            {
                if (key != "global")
                {
                    continue;
                }
                row.Set("id", Value.FromText("global"));
            }
            row.Set("value",
                bucket.Get(fieldName)!.DeepClone());
            rows.Add(row);
        }
        if (name == "store_count")
        {
            return Value.FromNumber(rows.Count);
        }
        if (name == "store_sum")
        {
            double total = 0;
            foreach (Value row in rows)
            {
                Value? value = row.Get("value");
                if (value != null &&
                    value.Kind == ValueKind.Number)
                {
                    total += value.Number;
                }
            }
            return Value.FromNumber(total);
        }
        if (name == "store_entries")
        {
            rows.Sort((a, b) => string.CompareOrdinal(
                Util.ToText(a.Get("id")),
                Util.ToText(b.Get("id"))));
            Value entries = Value.NewList();
            entries.Items.AddRange(rows);
            return entries;
        }
        // 💡 top_members: 数値の大きい順、同点はメンバーID順
        if (Util.StrField(fieldDecl, "type") != "number")
        {
            throw new SabaException(
                "top_members は数値の項目だけに使えます。（" +
                line + "行目）");
        }
        if (guildId.Length == 0)
        {
            throw new SabaException(
                "top_members はサーバー内だけで使えます。（" +
                line + "行目）");
        }
        rows.Sort((a, b) =>
        {
            double left = a.Get("value") != null &&
                a.Get("value")!.Kind == ValueKind.Number
                ? a.Get("value")!.Number : 0;
            double right = b.Get("value") != null &&
                b.Get("value")!.Kind == ValueKind.Number
                ? b.Get("value")!.Number : 0;
            int compared = right.CompareTo(left);
            return compared != 0 ? compared
                : string.CompareOrdinal(
                    Util.ToText(a.Get("member_id")),
                    Util.ToText(b.Get("member_id")));
        });
        Value result = Value.NewList();
        int count = Math.Min(limit, rows.Count);
        for (int i = 0; i < count; i++)
        {
            Value row = rows[i];
            string memberId = Util.ToText(row.Get("member_id"));
            Value? member = null;
            if (guild != null)
            {
                foreach (Value candidate in
                    Util.ArrField(guild, "members"))
                {
                    if (candidate.Kind == ValueKind.Record &&
                        Util.ToText(candidate.Get("id")) ==
                            memberId)
                    {
                        member = candidate;
                        break;
                    }
                }
            }
            if (member == null)
            {
                foreach (string key in
                    new string[] { "member", "author" })
                {
                    Value? candidate;
                    if (context.TryGetValue(key, out candidate) &&
                        candidate != null &&
                        candidate.Kind == ValueKind.Record &&
                        Util.ToText(candidate.Get("id")) ==
                            memberId)
                    {
                        member = candidate;
                        break;
                    }
                }
            }
            string display = "";
            string mention = "";
            if (member != null)
            {
                display = Util.ToText(
                    member.Get("display_name"));
                if (display.Length == 0)
                {
                    display = Util.ToText(member.Get("name"));
                }
                mention = Util.ToText(member.Get("mention"));
            }
            Value outRow = Value.NewRecord();
            outRow.Set("rank", Value.FromNumber(i + 1));
            outRow.Set("member_id", Value.FromText(memberId));
            outRow.Set("name", Value.FromText(
                display.Length > 0 ? display : memberId));
            outRow.Set("mention", Value.FromText(
                mention.Length > 0
                    ? mention : "<@" + memberId + ">"));
            outRow.Set("value",
                row.Get("value") ?? Value.Null);
            outRow.Set("member", member == null
                ? Value.Null : member.DeepClone());
            result.Items.Add(outRow);
        }
        return result;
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
            : Util.CanonicalJsonText(node);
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
