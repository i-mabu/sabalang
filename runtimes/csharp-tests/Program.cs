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
