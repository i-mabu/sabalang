// 🧪 C#実行系のコマンド制限判定テスト
// 💡 実行は dotnet run --project runtimes/csharp-tests
using System;
using System.Collections.Generic;
using System.IO;
using System.Text.Json;

namespace SabaLang.CSharpRuntime.Tests;

// 🧪 制限判定の回帰テスト（失敗したら終了コード1）
public static class Program
{
    private static int _failures;

    // 💡 JSON文字列からIR値を作る
    private static Value Json(string text)
    {
        using JsonDocument document = JsonDocument.Parse(text);
        return Util.FromJson(document.RootElement);
    }

    // 💡 条件を確かめる
    private static void Check(bool condition, string name)
    {
        if (!condition)
        {
            _failures++;
            Console.Error.WriteLine("失敗: " + name);
        }
    }

    // 🧪 添字・catchテスト用のIR断片を作る
    private static string Lit(string value)
    {
        return "{\"kind\":\"literal\",\"value\":" + value +
            ",\"line\":3}";
    }

    private static string ListExpr(params string[] items)
    {
        return "{\"kind\":\"list\",\"line\":3,\"items\":[" +
            string.Join(",", items) + "]}";
    }

    private static string RecordExpr(string key, string value)
    {
        return "{\"kind\":\"record\",\"line\":3,\"items\":[[\"" +
            key + "\"," + value + "]]}";
    }

    private static string IndexExpr(string target, string index)
    {
        return "{\"kind\":\"index\",\"line\":3,\"target\":" +
            target + ",\"index\":" + index + "}";
    }

    private static string LetStmt(string name, string value)
    {
        return "{\"op\":\"let\",\"name\":\"" + name +
            "\",\"line\":3,\"value\":" + value + "}";
    }

    private static string PropertyExpr(string name)
    {
        return "{\"kind\":\"property\",\"name\":\"" + name +
            "\",\"line\":4,\"target\":{\"kind\":\"var\"," +
            "\"name\":\"error\",\"line\":4}}";
    }

    private static Dictionary<string, Value> RunBody(
        Vm vm, string bodyJson)
    {
        Scope scope = new Scope(
            new Dictionary<string, Value>(),
            new Dictionary<string, Value>());
        vm.RunBody(Json(bodyJson).Items, scope);
        return scope.Vars;
    }

    // 🧪 try（2行目）で受け、errorの各項目を変数へ写す
    private static Dictionary<string, Value> RunTry(
        Vm vm, string innerStmt)
    {
        return RunBody(vm,
            "[{\"op\":\"try\",\"line\":2,\"body\":[" + innerStmt +
            "],\"catch_name\":\"error\",\"has_catch\":true," +
            "\"catch_body\":[" +
            LetStmt("msg", PropertyExpr("message")) + "," +
            LetStmt("ln", PropertyExpr("line")) + "," +
            LetStmt("fn", PropertyExpr("filename")) +
            "],\"finally_body\":[]}]");
    }

    private static string TextOf(
        Dictionary<string, Value> vars, string name)
    {
        return vars.TryGetValue(name, out Value? value)
            ? Util.ToText(value) : "<なし>";
    }

    // 🧪 音声操作テスト用のVMを作る
    private static Vm VoiceVm(string botJson)
    {
        return new Vm(Json(
            "{\"format\":\"sabalang-ir\",\"version\":5," +
            "\"bot\":{" + botJson + "},\"functions\":[]}"));
    }

    // 🧪 音声操作を文脈付きで実行する
    private static void RunVoice(Vm vm, string bodyJson)
    {
        Dictionary<string, Value> context =
            new Dictionary<string, Value>
            {
                ["guild"] = Json("{\"id\":\"222\"}"),
                ["channel"] = Json("{\"id\":\"444\"}"),
            };
        Scope scope = new Scope(
            new Dictionary<string, Value>(), context);
        vm.RunBody(Json(bodyJson).Items, scope);
    }

    // 🧪 音声action文のIR断片を作る
    private static string VoiceAction(string name, string args,
        string options)
    {
        return "{\"op\":\"action\",\"name\":\"" + name +
            "\",\"line\":3,\"args\":[" + args +
            "],\"options\":{" + options + "}}";
    }

    // 🧪 音声操作が日本語エラーになることを確かめる
    private static string VoiceError(Vm vm, string bodyJson)
    {
        try
        {
            RunVoice(vm, bodyJson);
        }
        catch (SabaException error)
        {
            return error.Message;
        }
        return "";
    }

    // 🧪 実接続ホストの代わり（音声はホストへ来ないはず）
    private sealed class StubHost : IHost
    {
        public Value? HostMessage(Value action,
            Dictionary<string, Value> context)
        {
            return null;
        }

        public Value HostCall(string name, List<Value> args,
            Dictionary<string, Value> context, int line)
        {
            return Value.Null;
        }

        public void HostAction(string name, List<Value> args,
            Value options, Value payload,
            Dictionary<string, Value> context, int line)
        {
            throw new InvalidOperationException(
                "ホストへ来てはいけない: " + name);
        }
    }

    // 🧪 制限判定を一通り確かめる
    public static int Main()
    {
        // 🧪 数値の正準表記（他実行系と同じベクタ）
        (double, string)[] numVectors =
        {
            (1.0, "1"), (-0.0, "0"), (0.5, "0.5"),
            (0.0001, "0.0001"), (0.00001, "0.00001"),
            (0.000001, "0.000001"), (1e-7, "1e-7"),
            (1.5e-7, "1.5e-7"), (-1.5e-7, "-1.5e-7"),
            (123456789.123, "123456789.123"),
            (1e15, "1000000000000000"),
            (1e16, "10000000000000000"),
            (1e20, "100000000000000000000"),
            (1e21, "1e+21"), (1.23e21, "1.23e+21"),
            (5e-324, "5e-324"),
            (0.1 + 0.2, "0.30000000000000004"),
            (double.NaN, "NaN"),
            (double.PositiveInfinity, "Infinity"),
            (double.NegativeInfinity, "-Infinity"),
        };
        foreach ((double value, string expected) in numVectors)
        {
            Check(Util.NumberToText(value) == expected,
                "数値表記: " + value);
            Check(Util.ToText(Value.FromNumber(value)) == expected,
                "ToText数値表記: " + value);
        }
        Value numRecord = Value.NewRecord();
        numRecord.Set("rate", Value.FromNumber(1.0));
        numRecord.Set("tiny", Value.FromNumber(0.000001));
        numRecord.Set("bad", Value.FromNumber(double.NaN));
        Check(Util.CanonicalJsonText(Util.ToJson(numRecord)) ==
            "{\"rate\":1,\"tiny\":0.000001,\"bad\":null}",
            "JSON数値表記");
        Value ir = Json(
            "{\"bot\":{\"owner_ids\":[\"111111111111111111\"]," +
            "\"owner_env\":\"SABA_TEST_OWNER_IDS\"}}");
        CooldownTracker cooldowns = new CooldownTracker();
        ActorContext actor = new ActorContext
        {
            UserId = "999999999999999999",
            GuildId = "222",
            ChannelId = "444",
            Context = "guild",
            MemberPermissions = 8192UL,
            BotPermissions = 8192UL,
        };
        string? Notice(string commandJson, ActorContext who)
        {
            return CommandRestrictions.Notice(ir,
                Json(commandJson), who, cooldowns, null);
        }

        // 💡 制限なし・サーバー指定・チャンネル制限
        Check(Notice("{\"name\":\"ping\",\"kind\":\"slash\"}",
            actor) == null, "制限なし");
        Check(Notice("{\"name\":\"x\",\"kind\":\"slash\"," +
            "\"guild_ids\":[\"333\"]}", actor) != null,
            "指定外サーバー");
        Check(Notice("{\"name\":\"x\",\"kind\":\"slash\"," +
            "\"channel_ids\":[\"555\"]}", actor) != null,
            "指定外チャンネル");
        // 💡 channel_env未設定で宣言側IDがあればそちらを使う
        Environment.SetEnvironmentVariable(
            "SABA_TEST_CHANNEL_IDS", null);
        Check(Notice("{\"name\":\"x\",\"kind\":\"slash\"," +
            "\"channel_ids\":[\"444\"]," +
            "\"channel_env\":\"SABA_TEST_CHANNEL_IDS\"}",
            actor) == null, "channel_env未設定は宣言側");
        Check(Notice("{\"name\":\"x\",\"kind\":\"slash\"," +
            "\"channel_env\":\"SABA_TEST_CHANNEL_IDS\"}",
            actor) != null, "channel_envだけ未設定は不可");
        Environment.SetEnvironmentVariable(
            "SABA_TEST_CHANNEL_IDS", "555");
        Check(Notice("{\"name\":\"x\",\"kind\":\"slash\"," +
            "\"channel_ids\":[\"444\"]," +
            "\"channel_env\":\"SABA_TEST_CHANNEL_IDS\"}",
            actor) != null, "channel_env上書き");
        Environment.SetEnvironmentVariable(
            "SABA_TEST_CHANNEL_IDS", null);

        // 🔐 実行者権限とBotオーナー
        Check(Notice("{\"name\":\"mod\",\"kind\":\"slash\"," +
            "\"permissions\":[\"manage_messages\"]}",
            actor) == null, "権限あり");
        ActorContext noPerms = new ActorContext
        {
            UserId = actor.UserId, GuildId = "222",
            ChannelId = "444", Context = "guild",
            MemberPermissions = 0UL, BotPermissions = 8192UL,
        };
        Check(Notice("{\"name\":\"mod\",\"kind\":\"slash\"," +
            "\"permissions\":[\"manage_messages\"]}",
            noPerms) != null, "権限なし");
        Check(Notice("{\"name\":\"own\",\"kind\":\"slash\"," +
            "\"bot_owner_only\":true}", actor) != null,
            "オーナー以外");
        ActorContext owner = new ActorContext
        {
            UserId = "111111111111111111", GuildId = "222",
            ChannelId = "444", Context = "guild",
        };
        Check(Notice("{\"name\":\"own\",\"kind\":\"slash\"," +
            "\"bot_owner_only\":true}", owner) == null,
            "オーナー");

        // 🔐 Bot側権限（permissionsとbot_permissionsの両方）
        string modJson = "{\"name\":\"mod\",\"kind\":\"slash\"," +
            "\"permissions\":[\"manage_messages\"]," +
            "\"bot_permissions\":[\"ban_members\"]}";
        Check(Notice(modJson, actor) ==
            "Botに必要な権限がありません。" +
            "Botの権限とロール順位を確認してください。",
            "Bot権限不足の案内文");
        actor.BotPermissions = 8196UL;
        Check(Notice(modJson, actor) == null, "Bot権限あり");
        actor.BotPermissions = 8UL;
        Check(Notice(modJson, actor) == null,
            "Botがadministrator");
        actor.BotPermissions = null;
        Check(Notice(modJson, actor) == null,
            "Bot権限不明は通す");
        ActorContext dm = new ActorContext
        {
            UserId = actor.UserId, GuildId = "",
            ChannelId = "444", Context = "bot_dm",
            BotPermissions = 0UL,
        };
        Check(Notice("{\"name\":\"only\",\"kind\":\"slash\"," +
            "\"bot_permissions\":[\"ban_members\"]}",
            dm) == null, "DMではBot権限判定なし");

        // 💡 installs・private_channel・クールダウン
        ActorContext userInstall = new ActorContext
        {
            UserId = actor.UserId, GuildId = "222",
            ChannelId = "444", Context = "guild",
            InstallUser = true,
        };
        Check(Notice("{\"name\":\"ping\",\"kind\":\"slash\"}",
            userInstall) != null, "userインストール既定拒否");
        ActorContext privateChannel = new ActorContext
        {
            UserId = actor.UserId, GuildId = "",
            ChannelId = "444", Context = "private_channel",
        };
        Check(Notice("{\"name\":\"x\",\"kind\":\"slash\"," +
            "\"contexts\":[\"private_channel\"]}",
            privateChannel) == null, "private_channel");
        string slowJson = "{\"name\":\"slow\",\"kind\":\"slash\"," +
            "\"cooldown_seconds\":60," +
            "\"cooldown_scope\":\"user\",\"cooldown_rate\":1}";
        Check(Notice(slowJson, actor) == null,
            "クールダウン初回");
        Check(Notice(slowJson, actor) != null,
            "クールダウン中");

        // 🔐 IR v5: 秘密名・ハンドラ制限・cooldown非消費
        Check(CommandRestrictions.IsSecretEnvName(
            "SABA_API_TOKEN"), "TOKEN秘密判定");
        Check(CommandRestrictions.IsSecretEnvName(
            "DATABASE_URL"), "DATABASE_URL秘密判定");
        Check(!CommandRestrictions.IsSecretEnvName(
            "SABA_ALLOWED_GUILD_IDS"), "通常名は秘密でない");
        Check(CommandRestrictions.HandlerNotice(ir,
            Json("{\"bot_owner_only\":true}"), "222",
            actor.UserId, 8192UL) != null,
            "ハンドラbot_owner_only");
        Check(CommandRestrictions.HandlerNotice(ir,
            Json("{\"bot_owner_only\":true}"), "222",
            "111111111111111111", 8192UL) == null,
            "ハンドラオーナー可");
        Check(CommandRestrictions.HandlerNotice(ir,
            Json("{\"guild_only\":true}"), null,
            actor.UserId, null) != null,
            "ハンドラguild_only");
        Check(CommandRestrictions.HandlerNotice(ir,
            Json("{\"bot_permissions\":" +
                "[\"ban_members\"]}"), "222",
            actor.UserId, 8192UL) != null,
            "ハンドラBot権限不足");
        CooldownTracker acCooldowns = new CooldownTracker();
        Value slowCommand = Json(slowJson);
        Check(CommandRestrictions.Notice(ir, slowCommand, actor,
            acCooldowns, null, false) == null,
            "autocomplete判定1回目");
        Check(CommandRestrictions.Notice(ir, slowCommand, actor,
            acCooldowns, null, false) == null,
            "autocomplete判定はcooldownを消費しない");
        Check(CommandRestrictions.Notice(ir, slowCommand, actor,
            acCooldowns, null, true) == null,
            "通常実行でcooldown消費");
        Check(CommandRestrictions.Notice(ir, slowCommand, actor,
            acCooldowns, null, false) != null,
            "消費後はautocompleteも拒否");

        // 🧪 添字・catchの意味論（他実行系とそろえる）
        Vm vm = new Vm(Json(
            "{\"format\":\"sabalang-ir\",\"version\":5," +
            "\"bot\":{},\"functions\":[]}"));
        Dictionary<string, Value> negative = RunBody(vm, "[" +
            LetStmt("last", IndexExpr(
                ListExpr(Lit("10"), Lit("20")), Lit("-1"))) + "," +
            LetStmt("emoji", IndexExpr(
                Lit("\"a\\ud83d\\ude00b\""), Lit("-2"))) + "]");
        Check(TextOf(negative, "last") == "20", "負添字の巻き戻し");
        Check(TextOf(negative, "emoji") == "\ud83d\ude00",
            "文字列の負添字（コードポイント）");
        Dictionary<string, Value> outOfRange = RunTry(vm,
            LetStmt("x", IndexExpr(
                ListExpr(Lit("10"), Lit("20")), Lit("5"))));
        Check(TextOf(outOfRange, "msg") ==
            "添字 5 は範囲外です（2件）。", "範囲外の文面");
        Check(TextOf(outOfRange, "ln") == "3",
            "範囲外のlineは添字式の行");
        Check(TextOf(outOfRange, "fn") == "", "filenameは空");
        Dictionary<string, Value> missingKey = RunTry(vm,
            LetStmt("x", IndexExpr(
                RecordExpr("a", Lit("1")), Lit("\"b\""))));
        Check(TextOf(missingKey, "msg") ==
            "レコードにキー b がありません。", "欠けたキーの文面");
        Dictionary<string, Value> nullTarget = RunTry(vm,
            LetStmt("x", IndexExpr(Lit("null"), Lit("0"))));
        Check(TextOf(nullTarget, "msg") ==
            "添字を使えるのはリスト・文字列・レコードです。",
            "null対象の文面");
        Dictionary<string, Value> badKey = RunTry(vm,
            LetStmt("x", IndexExpr(
                RecordExpr("a", Lit("1")), Lit("0"))));
        Check(TextOf(badKey, "msg") ==
            "レコードのキーは文字列にしてください。",
            "レコードの非文字列キーの文面");
        Dictionary<string, Value> boolIndex = RunTry(vm,
            LetStmt("x", IndexExpr(
                ListExpr(Lit("10")), Lit("true"))));
        Check(TextOf(boolIndex, "msg") ==
            "添字は整数にしてください。", "真偽値添字の文面");
        Dictionary<string, Value> thrown = RunTry(vm,
            "{\"op\":\"throw\",\"line\":3,\"value\":" +
            Lit("\"だめ\"") + "}");
        Check(TextOf(thrown, "msg") == "だめ",
            "throw文字列のerror.message");
        Check(TextOf(thrown, "ln") == "3",
            "throwのlineはthrow文の行");
        Dictionary<string, Value> thrownRecord = RunTry(vm,
            "{\"op\":\"throw\",\"line\":3,\"value\":" +
            RecordExpr("message", Lit("\"記録\"")) + "}");
        Check(TextOf(thrownRecord, "msg") == "記録",
            "throwレコードのerror.message");

        // 🧪 音声操作のdry-run記録・宣言検査・サイドカー委譲
        string channelArg = Lit(
            "{\"id\":\"555\",\"name\":\"vc\",\"type\":\"voice\"," +
            "\"voice\":true,\"members\":[]}");
        string voiceBot = "\"intents\":[\"guild_voice_states\"]," +
            "\"voice_recording\":true," +
            "\"speech_max_chars\":200," +
            "\"speech_on_exceed\":\"error\"";
        string voiceBody = "[" +
            VoiceAction("join_voice", channelArg,
                "\"listen\":" + Lit("true")) + "," +
            VoiceAction("speak", Lit(
                "\"こんにちは <@123> https://example.com/x" +
                " @everyone\""), "") + "," +
            VoiceAction("play", Lit("\"audio/chime.mp3\""), "") +
            "," +
            VoiceAction("pause_playback", "", "") + "," +
            VoiceAction("resume_playback", "", "") + "," +
            VoiceAction("stop_playback", "", "") + "," +
            VoiceAction("start_recording", "",
                "\"consent_notice\":" +
                    Lit("\"録音を開始します\"") +
                    ",\"max_seconds\":" + Lit("30")) + "," +
            VoiceAction("stop_recording", "", "") + "," +
            VoiceAction("leave_voice", "", "") + "]";
        Vm voice = VoiceVm(voiceBot);
        RunVoice(voice, voiceBody);
        Value recordedList = Value.NewList();
        foreach (Value action in voice.Actions)
        {
            recordedList.Items.Add(action);
        }
        string recorded = Util.ToJson(recordedList)
            ?.ToJsonString(Vm.JsonOptions()) ?? "";
        // 💡 正規形（kind,name,guild_id,channel_id,args,options）と
        // 💡 既定値補完・告知send前置きをそのまま確かめる
        Check(recorded.Contains(
            "{\"kind\":\"action\",\"name\":\"join_voice\"," +
            "\"guild_id\":\"222\",\"channel_id\":\"555\"," +
            "\"args\":[\"555\"],\"options\":{\"listen\":true," +
            "\"reason\":\"\"}}"),
            "join_voice正規形が違う: " + recorded);
        Check(recorded.Contains(
            "\"name\":\"speak\",\"guild_id\":\"222\"," +
            "\"channel_id\":null," +
            "\"args\":[\"こんにちは メンション リンク 全員\"]," +
            "\"options\":{\"speaker\":null,\"rate\":1," +
            "\"volume\":1}"),
            "speak正規形・整形・既定値が違う: " + recorded);
        Check(recorded.Contains(
            "\"name\":\"play\",\"guild_id\":\"222\"," +
            "\"channel_id\":null,\"args\":[\"audio/chime.mp3\"]," +
            "\"options\":{\"volume\":1,\"loop\":false}"),
            "play正規形が違う: " + recorded);
        int noticeAt = recorded.IndexOf(
            "{\"kind\":\"send\",\"text\":\"録音を開始します\"," +
            "\"channel\":\"444\"}",
            StringComparison.Ordinal);
        int recordAt = recorded.IndexOf(
            "\"name\":\"start_recording\"",
            StringComparison.Ordinal);
        Check(noticeAt >= 0 && recordAt > noticeAt,
            "告知sendがstart_recordingの前にない: " + recorded);
        Check(recorded.Contains(
            "\"options\":{\"consent_notice\":\"録音を開始します\"," +
            "\"notice_channel_id\":\"444\",\"max_seconds\":30," +
            "\"language\":\"\",\"transcribe\":false," +
            "\"keep_recording\":false}"),
            "start_recording既定値が違う: " + recorded);
        Check(recorded.Contains(
            "\"name\":\"stop_recording\",\"guild_id\":\"222\"," +
            "\"channel_id\":null,\"args\":[]," +
            "\"options\":{\"transcribe\":false," +
            "\"keep_recording\":false}"),
            "stop_recording正規形が違う: " + recorded);
        // 💡 speech宣言なしは既定200・errorで進む
        Vm noSpeech = VoiceVm(
            "\"intents\":[\"guild_voice_states\"]");
        RunVoice(noSpeech, "[" +
            VoiceAction("speak", Lit("\"こんにちは\""), "") + "]");
        Check(noSpeech.Actions.Count == 1,
            "speech宣言なしでspeakできない");
        // 💡 stop_recordingは録音宣言なしでも可
        Vm stopOnly = VoiceVm(
            "\"intents\":[\"guild_voice_states\"]");
        RunVoice(stopOnly, "[" +
            VoiceAction("stop_recording", "", "") + "]");
        Check(stopOnly.Actions.Count == 1,
            "宣言なしでstop_recordingできない");
        // 🔐 intents不足・録音宣言なし・未知オプションは明示エラー
        Check(VoiceError(
            VoiceVm("\"intents\":[\"guilds\"]"), "[" +
            VoiceAction("join_voice", channelArg, "") + "]")
            .Contains("guild_voice_states"),
            "intents不足でエラーにならない");
        Check(VoiceError(VoiceVm(
            "\"intents\":[\"guild_voice_states\"]"), "[" +
            VoiceAction("start_recording", "",
                "\"consent_notice\":" +
                    Lit("\"録音を開始します\"")) +
            "]").Contains("voice_recording"),
            "voice_recording宣言なしでエラーにならない");
        Check(VoiceError(VoiceVm(voiceBot), "[" +
            VoiceAction("speak", Lit("\"こんにちは\""),
                "\"speed\":" + Lit("2")) + "]")
            .Contains("speak に speed は書けません"),
            "未知オプションでエラーにならない");
        Check(VoiceError(VoiceVm(voiceBot), "[" +
            VoiceAction("join_voice",
                Lit("{\"id\":\"444\",\"type\":\"text\"}"), "") +
            "]").Contains("ボイスチャンネルが必要です"),
            "テキストチャンネルjoinでエラーにならない");
        // 💡 on_exceed split/truncate
        Vm split = VoiceVm(
            "\"intents\":[\"guild_voice_states\"]," +
            "\"speech_max_chars\":5,\"speech_on_exceed\":\"split\"");
        RunVoice(split, "[" +
            VoiceAction("speak", Lit("\"あい。うえおかき\""), "") +
            "]");
        Check(split.Actions.Count == 2, "speak分割の記録件数が違う");
        Vm truncate = VoiceVm(
            "\"intents\":[\"guild_voice_states\"]," +
            "\"speech_max_chars\":3," +
            "\"speech_on_exceed\":\"truncate\"");
        RunVoice(truncate, "[" +
            VoiceAction("speak", Lit("\"あいうえお\""), "") + "]");
        Check(truncate.Actions.Count == 1 &&
            Util.ToText(truncate.Actions[0].Get("args")
                ?.Items[0]) == "あいう",
            "speak切り詰めが違う");
        // 💡 実接続はlocalhostサイドカーへ正規形で委譲する
        // 💡 通信は差し替え口で受け、URL・トークン・本文を確かめる
        List<string> requests = new List<string>();
        string liveBody = "[" +
            VoiceAction("join_voice", channelArg, "") + "," +
            VoiceAction("speak", Lit("\"こんにちは\""), "") + "]";
        Vm live = VoiceVm(voiceBot);
        live.Host = new StubHost();
        live.DryRun = false;
        live.VoiceTransport = (url, token, json) =>
        {
            requests.Add(url + "\n" + token + "\n" + json);
            bool fail = json.Contains("stop_playback");
            return new Vm.VoiceSidecarResponse(
                fail ? 409 : 200,
                fail
                    ? "{\"ok\":false,\"error\":" +
                        "\"まだVCに参加していません。\"}"
                    : "{\"ok\":true}");
        };
        live.Environ["SABA_VOICE_SIDECAR_URL"] =
            "http://127.0.0.1:8791";
        live.Environ["SABA_VOICE_SIDECAR_TOKEN"] = "test-token";
        RunVoice(live, liveBody);
        Check(live.Actions.Count == 0,
            "実接続でdry-run記録が残った");
        string error = VoiceError(live, "[" +
            VoiceAction("stop_playback", "", "") + "]");
        Check(error.Contains("まだVCに参加していません。"),
            "サイドカーエラー文がそのまま出ない: " + error);
        Check(!error.Contains("test-token"),
            "エラーにトークンが出た");
        string joined = string.Join("\n", requests);
        Check(joined.Contains("http://127.0.0.1:8791/v1/voice"),
            "委譲先URLが違う: " + joined);
        Check(joined.Contains("test-token"),
            "bearerトークンが渡っていない");
        Check(joined.Contains(
            "{\"name\":\"join_voice\",\"guild_id\":\"222\"," +
            "\"channel_id\":\"555\",\"args\":[\"555\"]," +
            "\"options\":{\"listen\":false,\"reason\":\"\"}}"),
            "join_voice委譲本文が正規形でない: " + joined);
        Check(joined.Contains(
            "{\"name\":\"speak\",\"guild_id\":\"222\"," +
            "\"channel_id\":null,\"args\":[\"こんにちは\"]," +
            "\"options\":{\"speaker\":null,\"rate\":1," +
            "\"volume\":1}}"),
            "speak委譲本文が正規形でない: " + joined);
        // 💡 未設定・localhost以外・経路付きは明示エラー
        live.Environ["SABA_VOICE_SIDECAR_TOKEN"] = "";
        Check(VoiceError(live, liveBody)
            .Contains("SABA_VOICE_SIDECAR_TOKEN"),
            "トークン未設定でエラーにならない");
        live.Environ["SABA_VOICE_SIDECAR_TOKEN"] = "test-token";
        live.Environ["SABA_VOICE_SIDECAR_URL"] =
            "https://example.com";
        Check(VoiceError(live, liveBody).Contains("localhost"),
            "localhost以外でエラーにならない");
        live.Environ["SABA_VOICE_SIDECAR_URL"] =
            "http://127.0.0.1:8791/voice";
        Check(VoiceError(live, liveBody).Contains("localhost"),
            "経路付きURLでエラーにならない");

        // 🧪 監査: 新IR残差（辞書・join・文字化・スコープ・絵文字）
        string CallExpr(string name, params string[] args)
        {
            return "{\"kind\":\"call\",\"name\":\"" + name +
                "\",\"line\":3,\"args\":[" +
                string.Join(",", args) + "]}";
        }
        string PropExpr(string target, string name)
        {
            return "{\"kind\":\"property\",\"name\":\"" + name +
                "\",\"line\":3,\"target\":" + target + "}";
        }
        string VarExpr(string name)
        {
            return "{\"kind\":\"var\",\"name\":\"" + name +
                "\",\"line\":3}";
        }
        Vm auditVm = VoiceVm("\"name\":\"test\"");
        Dictionary<string, Value> auditVars = RunBody(auditVm,
            "[" + LetStmt("replaced", CallExpr("replace_dict",
                Lit("\"abcab\""),
                "{\"kind\":\"record\",\"line\":3,\"items\":[" +
                "[\"ab\"," + Lit("\"X\"") + "],[\"a\"," +
                Lit("\"Y\"") + "],[\"X\"," + Lit("\"Z\"") + "]]}")) +
            "," + LetStmt("joined", CallExpr("join",
                Lit("null"), Lit("\",\""))) +
            "," + LetStmt("listed", CallExpr("to_text",
                ListExpr(Lit("1"), Lit("null"), Lit("true"),
                    RecordExpr("a", Lit("1"))))) +
            "," + LetStmt("x", Lit("\"外\"")) +
            ",{\"op\":\"if\",\"line\":3,\"condition\":" +
            Lit("true") + ",\"then\":[" +
            LetStmt("x", Lit("\"内\"")) + "," +
            LetStmt("y", Lit("\"新規\"")) + "],\"else\":[]}" +
            "," + LetStmt("emoji", CallExpr("emoji_mention",
                "{\"kind\":\"record\",\"line\":3,\"items\":[" +
                "[\"name\"," + Lit("\"saba\"") + "],[\"id\"," +
                Lit("\"2\"") + "],[\"animated\"," + Lit("true") +
                "]]}")) +
            "," + LetStmt("made", CallExpr("make_image",
                Lit("\"out/card.png\""),
                RecordExpr("width", Lit("64")))) +
            "," + LetStmt("made_name",
                PropExpr(VarExpr("made"), "filename")) + "]");
        Check(TextOf(auditVars, "replaced") == "XcX",
            "replace_dictの最長一致・再走査なしが違う");
        Check(TextOf(auditVars, "joined") == "",
            "join(null)が空でない");
        Check(TextOf(auditVars, "listed") ==
            "1,,true,[object Object]",
            "to_textのリスト・レコード表記が違う");
        Check(TextOf(auditVars, "x") == "外" &&
            TextOf(auditVars, "y") == "新規",
            "ブロックスコープが違う");
        Check(TextOf(auditVars, "emoji") == "<a:saba:2>",
            "emoji_mentionが違う");
        Check(TextOf(auditVars, "made_name") == "card.png",
            "make_image dry-run記述子が違う");
        Check(Util.CanonicalJsonText(
            System.Text.Json.Nodes.JsonNode.Parse(
                "{\"x\":\"🎋\"}")).Contains("🎋"),
            "正準JSONで非BMP絵文字が逃がされた");
        Check(Util.CanonicalJsonText(
            System.Text.Json.Nodes.JsonNode.Parse(
                "{\"x\":\"\\ud83c\"}")).Contains("\\ud83c"),
            "正準JSONで孤立サロゲートが逃がされない");
        // 🧪 監査: layout評価をactionへ残す
        Vm layoutVm = VoiceVm("\"name\":\"test\"");
        RunBody(layoutVm,
            "[{\"op\":\"reply\",\"line\":3,\"value\":null," +
            "\"ephemeral\":false,\"payload\":{\"content\":" +
            Lit("\"本文\"") +
            ",\"embeds\":[],\"buttons\":[],\"selects\":[]," +
            "\"poll\":null,\"reference\":null,\"stickers\":[]," +
            "\"media_urls\":[],\"pages\":[],\"layout\":{\"kind\":" +
            "\"layout\",\"line\":3,\"items\":[{\"kind\":\"container\"," +
            "\"line\":3,\"options\":{\"color\":" +
            Lit("\"#112233\"") +
            "},\"children\":[{\"kind\":\"text\",\"line\":3," +
            "\"value\":" + Lit("\"見出し\"") + "}]}]}," +
            "\"timeout\":null,\"owner_only\":false,\"silent\":true," +
            "\"allow_mentions\":[],\"allow_targets\":[]," +
            "\"attachments\":[],\"clear_attachments\":false}}]");
        Check(layoutVm.Actions.Count == 1 &&
            layoutVm.Actions[0].Get("layout")?.Get("items")?
                .Items[0].Get("color")?.Number == 0x112233,
            "layout評価がactionへ残らない");
        // 🧪 監査: メディア実処理とrun_external
        string auditDir = Directory.CreateTempSubdirectory(
            "saba-audit-").FullName;
        Vm liveVm = VoiceVm(
            "\"name\":\"test\",\"external_commands\":[{" +
            "\"name\":\"echo\",\"command\":\"printf\"," +
            "\"timeout_seconds\":5,\"max_output_bytes\":1024," +
            "\"max_input_bytes\":1024,\"line\":3}]");
        liveVm.Host = new StubHost();
        liveVm.DryRun = false;
        liveVm.BaseDir = auditDir;
        Dictionary<string, Value> liveVars = RunBody(liveVm,
            "[" + LetStmt("made", CallExpr("make_image",
                Lit("\"a.png\""),
                "{\"kind\":\"record\",\"line\":3,\"items\":[" +
                "[\"width\"," + Lit("64") + "],[\"height\"," +
                Lit("32") + "]]}")) +
            "," + LetStmt("info", CallExpr("image_info",
                Lit("\"a.png\""))) +
            "," + LetStmt("info_width",
                PropExpr(VarExpr("info"), "width")) +
            "," + LetStmt("echo", CallExpr("run_external",
                Lit("\"echo\""),
                ListExpr(Lit("\"hi\"")))) +
            "," + LetStmt("echo_out",
                PropExpr(VarExpr("echo"), "stdout")) + "]");
        Check(File.Exists(Path.Combine(auditDir, "a.png")),
            "make_image実処理でファイルができない");
        Check(TextOf(liveVars, "info_width") == "64",
            "image_info実処理の幅が違う");
        Check(TextOf(liveVars, "echo_out") == "hi",
            "run_external実処理のstdoutが違う");
        string externalError = "";
        try
        {
            RunBody(liveVm, "[" + LetStmt("x",
                CallExpr("run_external", Lit("\"undeclared\""))) +
                "]");
        }
        catch (SabaException auditError)
        {
            externalError = auditError.Message;
        }
        Check(externalError.Contains("external_commands"),
            "未宣言外部コマンドが明示エラーにならない");

        if (_failures > 0)
        {
            Console.Error.WriteLine(
                _failures + " 件失敗しました。");
            return 1;
        }
        Console.WriteLine("C#制限判定テスト成功");
        return 0;
    }
}
