// 🧪 C#実行系のコマンド制限判定テスト
// 💡 実行は dotnet run --project runtimes/csharp-tests
using System;
using System.Collections.Generic;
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

    // 🧪 制限判定を一通り確かめる
    public static int Main()
    {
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
