// 📌 Java実行系のコマンド制限テスト
// 🧪 Discordへ接続せず、制限判定と登録計画だけを確かめる
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class SabaVmRestrictionsTest {
    private static int checks;

    private static void check(boolean condition, String label) {
        checks += 1;
        if (!condition) {
            throw new AssertionError(label);
        }
    }

    @SuppressWarnings("unchecked")
    private static Map<String, Object> map(Object value) {
        return (Map<String, Object>) value;
    }

    // 🧪 添字・catchテスト用のIR断片を作る
    private static String lit(String value) {
        return "{\"kind\":\"literal\",\"value\":" + value
            + ",\"line\":3}";
    }

    private static String listExpr(String... items) {
        return "{\"kind\":\"list\",\"line\":3,\"items\":["
            + String.join(",", items) + "]}";
    }

    private static String recordExpr(String key, String value) {
        return "{\"kind\":\"record\",\"line\":3,\"items\":[[\""
            + key + "\"," + value + "]]}";
    }

    private static String indexExpr(String target, String index) {
        return "{\"kind\":\"index\",\"line\":3,\"target\":" + target
            + ",\"index\":" + index + "}";
    }

    private static String letStmt(String name, String value) {
        return "{\"op\":\"let\",\"name\":\"" + name
            + "\",\"line\":3,\"value\":" + value + "}";
    }

    private static String propertyExpr(String name) {
        return "{\"kind\":\"property\",\"name\":\"" + name
            + "\",\"line\":4,\"target\":{\"kind\":\"var\","
            + "\"name\":\"error\",\"line\":4}}";
    }

    @SuppressWarnings("unchecked")
    private static Map<String, Object> runBody(
            SabaVm vm, String bodyJson) {
        Map<String, Object> scope = new LinkedHashMap<String, Object>();
        vm.runBody((List<Object>) SabaVm.Json.parse(bodyJson), scope);
        return scope;
    }

    // 🧪 try（2行目）で受け、errorの各項目を変数へ写す
    private static Map<String, Object> runTry(
            SabaVm vm, String innerStmt) {
        return runBody(vm, "[{\"op\":\"try\",\"line\":2,\"body\":["
            + innerStmt + "],\"catch_name\":\"error\",\"has_catch\":true,"
            + "\"catch_body\":[" + letStmt("msg", propertyExpr("message"))
            + "," + letStmt("ln", propertyExpr("line"))
            + "," + letStmt("fn", propertyExpr("filename"))
            + "],\"finally_body\":[]}]");
    }

    private static SabaVm.DiscordRuntime.ActorContext actor() {
        SabaVm.DiscordRuntime.ActorContext actor =
            new SabaVm.DiscordRuntime.ActorContext();
        actor.userId = "999999999999999999";
        actor.guildId = "222";
        actor.channelId = "444";
        actor.context = "guild";
        actor.permissions = Long.valueOf(8192L);
        actor.botPermissions = Long.valueOf(8192L);
        return actor;
    }

    public static void main(String[] args) {
        String raw = "{"
            + "\"format\":\"sabalang-ir\",\"version\":5,"
            + "\"bot\":{\"name\":\"test\",\"intents\":[],"
            + "\"owner_ids\":[\"111111111111111111\"]},"
            + "\"handlers\":[],\"stores\":[],\"schedules\":[],"
            + "\"modals\":[],\"reminders\":[],\"histories\":[],"
            + "\"functions\":[],"
            + "\"commands\":["
            + "{\"name\":\"ping\",\"path\":[\"ping\"],\"options\":[],"
            + "\"body\":[]},"
            + "{\"name\":\"mod\",\"path\":[\"mod\"],\"options\":[],"
            + "\"body\":[],\"permissions\":[\"manage_messages\"],"
            + "\"bot_permissions\":[\"ban_members\"],"
            + "\"contexts\":[\"guild\"],"
            + "\"installs\":[\"guild\",\"user\"]},"
            + "{\"name\":\"local\",\"path\":[\"local\"],"
            + "\"options\":[],\"body\":[],"
            + "\"guild_ids\":[\"222\"]},"
            + "{\"name\":\"show\",\"path\":[\"point\",\"show\"],"
            + "\"options\":[],\"body\":[]}],"
            + "\"command_groups\":[{\"name\":\"point\","
            + "\"description\":\"point\","
            + "\"permissions\":[\"manage_guild\"],"
            + "\"contexts\":[\"guild\",\"bot_dm\"],"
            + "\"guild_ids\":[\"333\"],\"groups\":[]}],"
            + "\"context_menus\":[],"
            + "\"prefix_commands\":[{\"name\":\"own\",\"aliases\":[],"
            + "\"options\":[],\"body\":[],"
            + "\"bot_owner_only\":true},"
            + "{\"name\":\"slow\",\"aliases\":[],\"options\":[],"
            + "\"body\":[],\"cooldown_seconds\":60,"
            + "\"cooldown_scope\":\"user\",\"cooldown_rate\":1}]}";
        Map<String, Object> ir = map(SabaVm.Json.parse(raw));
        SabaVm vm = new SabaVm(ir, null);
        SabaVm.DiscordRuntime runtime =
            new SabaVm.DiscordRuntime(vm, "test-token");
        List<Object> commands = SabaVm.list(ir, "commands");
        Map<String, Object> ping = map(commands.get(0));
        Map<String, Object> mod = map(commands.get(1));
        List<Object> prefix = SabaVm.list(ir, "prefix_commands");
        Map<String, Object> own = map(prefix.get(0));
        Map<String, Object> slow = map(prefix.get(1));

        check(runtime.commandNotice(ping, actor()) == null,
            "制限なしコマンドが拒否された");
        SabaVm.DiscordRuntime.ActorContext userInstall = actor();
        userInstall.installUser = true;
        check(runtime.commandNotice(ping, userInstall) != null,
            "user installが通った");
        check(("Botに必要な権限がありません。"
                + "Botの権限とロール順位を確認してください。")
                .equals(runtime.commandNotice(mod, actor())),
            "Bot権限不足の案内文が違う");
        SabaVm.DiscordRuntime.ActorContext enough = actor();
        enough.botPermissions = Long.valueOf(8196L);
        check(runtime.commandNotice(mod, enough) == null,
            "Bot権限ありで拒否された");
        SabaVm.DiscordRuntime.ActorContext admin = actor();
        admin.botPermissions = Long.valueOf(8L);
        check(runtime.commandNotice(mod, admin) == null,
            "administratorで拒否された");
        SabaVm.DiscordRuntime.ActorContext unknown = actor();
        unknown.botPermissions = null;
        check(runtime.commandNotice(mod, unknown) == null,
            "Bot権限不明で拒否された");
        check(runtime.commandNotice(own, actor()) != null,
            "オーナー以外が通った");
        SabaVm.DiscordRuntime.ActorContext owner = actor();
        owner.userId = "111111111111111111";
        check(runtime.commandNotice(own, owner) == null,
            "オーナーが拒否された");
        check(runtime.commandNotice(slow, actor()) == null,
            "クールダウン初回が拒否された");
        check(runtime.commandNotice(slow, actor()) != null,
            "クールダウン2回目が通った");

        SabaVm.DiscordRuntime.RegistrationPlan plan =
            runtime.registrationPlan();
        check(plan.global.size() == 2, "全体登録件数が違う");
        check(plan.guilds.get("222").size() == 1,
            "guild限定登録がない");
        check(plan.guilds.get("333").size() == 1,
            "group guild限定登録がない");
        Map<String, Object> modEntry = map(plan.global.get(1));
        check("8192".equals(
                modEntry.get("default_member_permissions")),
            "default_member_permissionsが違う");
        check(!modEntry.containsKey("bot_permissions"),
            "bot_permissionsが登録へ出た");
        Map<String, Object> groupEntry =
            map(plan.guilds.get("333").get(0));
        check("32".equals(
                groupEntry.get("default_member_permissions")),
            "group権限が登録へ反映されていない");
        // 🔐 IR v5: 秘密らしい環境変数名の判定
        check(SabaVm.isSecretEnvName("SABA_API_TOKEN"),
            "TOKENを含む名前が秘密判定でない");
        check(SabaVm.isSecretEnvName("DATABASE_URL"),
            "DATABASE_URLが秘密判定でない");
        check(!SabaVm.isSecretEnvName("SABA_ALLOWED_GUILD_IDS"),
            "通常の名前が秘密判定された");
        // 🧪 添字・catchの意味論（他実行系とそろえる）
        Map<String, Object> negative = runBody(vm, "["
            + letStmt("last", indexExpr(
                listExpr(lit("10"), lit("20")), lit("-1")))
            + "," + letStmt("emoji", indexExpr(
                lit("\"a\\ud83d\\ude00b\""), lit("-2"))) + "]");
        check(Double.valueOf(20).equals(negative.get("last")),
            "負添字の巻き戻しが違う");
        check("\ud83d\ude00".equals(negative.get("emoji")),
            "文字列の負添字（コードポイント）が違う");
        Map<String, Object> outOfRange = runTry(vm, letStmt("x",
            indexExpr(listExpr(lit("10"), lit("20")), lit("5"))));
        check("添字 5 は範囲外です（2件）。".equals(outOfRange.get("msg")),
            "範囲外の文面が違う: " + outOfRange.get("msg"));
        check(Double.valueOf(3).equals(outOfRange.get("ln")),
            "範囲外のlineが添字式の行でない");
        check("".equals(outOfRange.get("fn")), "filenameが空でない");
        Map<String, Object> missingKey = runTry(vm, letStmt("x",
            indexExpr(recordExpr("a", lit("1")), lit("\"b\""))));
        check("レコードにキー b がありません。"
                .equals(missingKey.get("msg")),
            "欠けたキーの文面が違う: " + missingKey.get("msg"));
        Map<String, Object> nullTarget = runTry(vm, letStmt("x",
            indexExpr(lit("null"), lit("0"))));
        check("添字を使えるのはリスト・文字列・レコードです。"
                .equals(nullTarget.get("msg")),
            "null対象の文面が違う: " + nullTarget.get("msg"));
        Map<String, Object> badKey = runTry(vm, letStmt("x",
            indexExpr(recordExpr("a", lit("1")), lit("0"))));
        check("レコードのキーは文字列にしてください。"
                .equals(badKey.get("msg")),
            "レコードの非文字列キーの文面が違う");
        Map<String, Object> boolIndex = runTry(vm, letStmt("x",
            indexExpr(listExpr(lit("10")), lit("true"))));
        check("添字は整数にしてください。".equals(boolIndex.get("msg")),
            "真偽値添字の文面が違う");
        Map<String, Object> thrown = runTry(vm,
            "{\"op\":\"throw\",\"line\":3,\"value\":"
                + lit("\"だめ\"") + "}");
        check("だめ".equals(thrown.get("msg")),
            "throw文字列のerror.messageが違う");
        check(Double.valueOf(3).equals(thrown.get("ln")),
            "throwのlineがthrow文の行でない");
        Map<String, Object> thrownRecord = runTry(vm,
            "{\"op\":\"throw\",\"line\":3,\"value\":"
                + recordExpr("message", lit("\"記録\"")) + "}");
        check("記録".equals(thrownRecord.get("msg")),
            "throwレコードのerror.messageが違う");
        System.out.println("Java restrictions: " + checks + " checks");
    }
}
