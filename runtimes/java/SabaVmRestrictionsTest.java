// 📌 Java実行系のコマンド制限テスト
// 🧪 Discordへ接続せず、制限判定と登録計画だけを確かめる
import java.io.File;
import java.nio.file.Files;
import java.util.ArrayList;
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

    // 🧪 音声操作テスト用のVMを作る
    private static SabaVm voiceVm(String botJson) {
        String raw = "{\"format\":\"sabalang-ir\",\"version\":5,"
            + "\"bot\":{" + botJson + "},\"handlers\":[],"
            + "\"commands\":[],\"stores\":[],\"schedules\":[],"
            + "\"modals\":[],\"reminders\":[],\"histories\":[],"
            + "\"functions\":[],\"command_groups\":[],"
            + "\"context_menus\":[],\"prefix_commands\":[]}";
        return new SabaVm(map(SabaVm.Json.parse(raw)), null);
    }

    // 🧪 音声操作を文脈付きで実行する
    @SuppressWarnings("unchecked")
    private static void runVoice(SabaVm vm, String bodyJson) {
        Map<String, Object> guild =
            new LinkedHashMap<String, Object>();
        guild.put("id", "222");
        Map<String, Object> channel =
            new LinkedHashMap<String, Object>();
        channel.put("id", "444");
        Map<String, Object> context =
            new LinkedHashMap<String, Object>();
        context.put("guild", guild);
        context.put("channel", channel);
        Map<String, Object> scope =
            new LinkedHashMap<String, Object>();
        scope.put("__context__", context);
        vm.runBody((List<Object>) SabaVm.Json.parse(bodyJson), scope);
    }

    // 🧪 音声action文のIR断片を作る
    private static String voiceAction(String name, String args,
            String options) {
        return "{\"op\":\"action\",\"name\":\"" + name
            + "\",\"line\":3,\"args\":[" + args
            + "],\"options\":{" + options + "}}";
    }

    // 🧪 音声操作が日本語エラーになることを確かめる
    private static String voiceError(SabaVm vm, String bodyJson) {
        try {
            runVoice(vm, bodyJson);
        } catch (SabaVm.SabaError e) {
            return e.getMessage();
        }
        throw new AssertionError("音声操作がエラーにならなかった");
    }


    private static String callExpr(String name, String... args) {
        return "{\"kind\":\"call\",\"name\":\"" + name
            + "\",\"line\":3,\"args\":["
            + String.join(",", args) + "]}";
    }

    private static String varExpr(String name) {
        return "{\"kind\":\"var\",\"name\":\"" + name
            + "\",\"line\":3}";
    }

    private static String propExpr(String target, String name) {
        return "{\"kind\":\"property\",\"name\":\"" + name
            + "\",\"line\":3,\"target\":" + target + "}";
    }

    private static final class StubHost implements SabaVm.Host {
        public Object hostCall(String name, List<Object> args,
                Map<String, Object> context, int line) {
            return null;
        }

        public void hostAction(String name, List<Object> args,
                Map<String, Object> options,
                Map<String, Object> payload,
                Map<String, Object> context, int line) {
            throw new AssertionError("ホストへ来てはいけない: " + name);
        }

        public Map<String, Object> hostMessage(
                Map<String, Object> action,
                Map<String, Object> context) {
            return null;
        }
    }

    public static void main(String[] args) throws Exception {
        // 🧪 数値の正準表記（他実行系と同じベクタ）
        double[] numValues = {
            1.0, -0.0, 0.5, 0.0001, 0.00001, 0.000001,
            1e-7, 1.5e-7, -1.5e-7, 123456789.123,
            1e15, 1e16, 1e20, 1e21, 1.23e21, 5e-324,
            0.1 + 0.2, Double.NaN, Double.POSITIVE_INFINITY,
            Double.NEGATIVE_INFINITY,
        };
        String[] numExpected = {
            "1", "0", "0.5", "0.0001", "0.00001", "0.000001",
            "1e-7", "1.5e-7", "-1.5e-7", "123456789.123",
            "1000000000000000", "10000000000000000",
            "100000000000000000000", "1e+21", "1.23e+21",
            "5e-324", "0.30000000000000004", "NaN",
            "Infinity", "-Infinity",
        };
        for (int i = 0; i < numValues.length; i++) {
            check(numExpected[i].equals(
                SabaVm.canonicalNumberText(numValues[i])),
                "数値表記が違う: " + numValues[i]);
            check(numExpected[i].equals(
                SabaVm.toText(numValues[i])),
                "toTextの数値表記が違う: " + numValues[i]);
        }
        Map<String, Object> numJson =
            new LinkedHashMap<String, Object>();
        numJson.put("rate", 1.0);
        numJson.put("tiny", 0.000001);
        numJson.put("bad", Double.NaN);
        check("{\"rate\":1,\"tiny\":0.000001,\"bad\":null}"
            .equals(SabaVm.Json.write(numJson)),
            "JSONの数値表記が違う");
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
        // 🧪 音声操作のdry-run記録・宣言検査・サイドカー委譲
        String channelArg = lit(
            "{\"id\":\"555\",\"name\":\"vc\",\"type\":\"voice\"}");
        String voiceBot = "\"intents\":[\"guilds\","
            + "\"guild_voice_states\"],\"voice_recording\":true,"
            + "\"speech_max_chars\":200,"
            + "\"speech_on_exceed\":\"error\"";
        String voiceBody = "["
            + voiceAction("join_voice", channelArg,
                "\"listen\":" + lit("true")) + ","
            + voiceAction("speak", lit(
                "\"こんにちは <@123> https://example.com/x"
                    + " @everyone\""), "") + ","
            + voiceAction("play", lit("\"audio/chime.mp3\""), "")
            + ","
            + voiceAction("pause_playback", "", "") + ","
            + voiceAction("resume_playback", "", "") + ","
            + voiceAction("stop_playback", "", "") + ","
            + voiceAction("start_recording", "",
                "\"consent_notice\":"
                    + lit("\"録音を開始します\"")
                    + ",\"max_seconds\":" + lit("30")) + ","
            + voiceAction("stop_recording", "", "") + ","
            + voiceAction("leave_voice", "", "") + "]";
        SabaVm voice = voiceVm(voiceBot);
        runVoice(voice, voiceBody);
        String recorded = SabaVm.Json.write(voice.drainActions());
        for (String name : new String[] {
                "join_voice", "speak", "play", "pause_playback",
                "resume_playback", "stop_playback",
                "start_recording", "stop_recording",
                "leave_voice" }) {
            check(recorded.contains(
                "\"kind\":\"action\",\"name\":\"" + name + "\""),
                name + " のdry-run記録がない: " + recorded);
        }
        check(recorded.contains("こんにちは メンション リンク 全員"),
            "speak本文の整形が違う: " + recorded);
        // 💡 正規形: guild_id・channel_id・既定値補完・告知前置き
        check(recorded.contains(
            "\"name\":\"join_voice\",\"guild_id\":\"222\","
                + "\"channel_id\":\"555\",\"args\":[\"555\"],"
                + "\"options\":{\"listen\":true,\"reason\":\"\"}"),
            "join_voice正規形が違う: " + recorded);
        check(recorded.contains(
            "\"options\":{\"speaker\":null,\"rate\":1,"
                + "\"volume\":1}"),
            "speak既定値が違う: " + recorded);
        check(recorded.indexOf(
                "\"kind\":\"send\",\"text\":\"録音を開始します\"")
                < recorded.indexOf("\"name\":\"start_recording\""),
            "告知sendが前置きされていない: " + recorded);
        check(recorded.contains(
            "\"notice_channel_id\":\"444\""),
            "告知先が違う: " + recorded);
        // 💡 speech宣言が無ければ既定200文字で進む
        SabaVm noSpeech = voiceVm(
            "\"intents\":[\"guild_voice_states\"]");
        runVoice(noSpeech, "["
            + voiceAction("speak", lit("\"こんにちは\""), "")
            + "]");
        check(noSpeech.drainActions().size() == 1,
            "speech宣言なしで進めない");
        // 💡 intents不足はエラー（黙って成功にしない）
        check(voiceError(voiceVm("\"intents\":[\"guilds\"]"), "["
            + voiceAction("speak", lit("\"こんにちは\""), "")
            + "]").contains("guild_voice_states"),
            "intents不足でエラーにならない");
        check(voiceError(voiceVm(
                "\"intents\":[\"guild_voice_states\"],"
                    + "\"speech_max_chars\":200"), "["
            + voiceAction("start_recording", "",
                "\"consent_notice\":"
                    + lit("\"録音を開始します\""))
            + "]").contains("voice_recording"),
            "voice_recording宣言なしでエラーにならない");
        // 💡 on_exceed splitは分割して記録する
        SabaVm split = voiceVm(
            "\"intents\":[\"guild_voice_states\"],"
                + "\"speech_max_chars\":5,"
                + "\"speech_on_exceed\":\"split\"");
        runVoice(split, "["
            + voiceAction("speak", lit("\"あい。うえおかき\""), "")
            + "]");
        check(split.drainActions().size() == 2,
            "speak分割の記録件数が違う");
        // 💡 実接続はlocalhostサイドカーへ委譲する
        // 💡 通信は差し替え口で受け、URL・トークン・本文を確かめる
        List<String> requests = new ArrayList<String>();
        SabaVm.Host stub = new SabaVm.Host() {
            public Object hostCall(String name,
                    List<Object> args,
                    Map<String, Object> context, int line) {
                return null;
            }

            public void hostAction(String name,
                    List<Object> args,
                    Map<String, Object> options,
                    Map<String, Object> payload,
                    Map<String, Object> context, int line) {
                throw new AssertionError(
                    "ホストへ来てはいけない: " + name);
            }

            public Map<String, Object> hostMessage(
                    Map<String, Object> action,
                    Map<String, Object> context) {
                return null;
            }
        };
        String liveBody = "["
            + voiceAction("join_voice", channelArg, "") + ","
            + voiceAction("speak", lit("\"こんにちは\""), "")
            + "]";
        SabaVm live = voiceVm(voiceBot);
        live.host = stub;
        live.dryRun = false;
        live.voiceTransport = (url, token, json) -> {
            requests.add(url + "\n" + token + "\n" + json);
            boolean fail = json.contains("stop_playback");
            return new SabaVm.VoiceSidecarResponse(
                fail ? 409 : 200,
                fail ? "{\"ok\":false,"
                    + "\"error\":\"まだVCに参加していません。\"}"
                    : "{\"ok\":true}");
        };
        live.environ.put("SABA_VOICE_SIDECAR_URL",
            "http://127.0.0.1:8791");
        live.environ.put("SABA_VOICE_SIDECAR_TOKEN", "test-token");
        runVoice(live, liveBody);
        check(live.drainActions().isEmpty(),
            "実接続でdry-run記録が残った");
        String joined = String.join("\n", requests);
        check(joined.contains("http://127.0.0.1:8791/v1/voice"),
            "委譲先URLが違う");
        check(joined.contains("test-token"),
            "bearerトークンが渡っていない");
        // 💡 委譲本文は正規形からkindを除いた形
        check(joined.contains(
            "{\"name\":\"join_voice\",\"guild_id\":\"222\","
                + "\"channel_id\":\"555\",\"args\":[\"555\"]"),
            "join_voice委譲本文が違う: " + joined);
        check(!joined.contains("\"kind\":\"action\""),
            "委譲本文にkindが残っている");
        check(joined.contains("\"guild_id\":\"222\""),
            "guild_idがない");
        // 💡 サイドカーのエラーは日本語エラーでトークンは出ない
        String error = voiceError(live, "["
            + voiceAction("stop_playback", "", "") + "]");
        check(error.contains("まだVCに参加していません。"),
            "サイドカーエラー文面が違う: " + error);
        check(!error.contains("test-token"),
            "エラーにトークンが出た");
        // 💡 未設定・localhost以外は明示エラー
        live.environ.put("SABA_VOICE_SIDECAR_TOKEN", "");
        check(voiceError(live, liveBody)
            .contains("SABA_VOICE_SIDECAR_TOKEN"),
            "トークン未設定でエラーにならない");
        live.environ.put("SABA_VOICE_SIDECAR_TOKEN", "test-token");
        live.environ.put("SABA_VOICE_SIDECAR_URL",
            "https://example.com");
        check(voiceError(live, liveBody).contains("localhost"),
            "localhost以外でエラーにならない");
        // 🧪 Gateway連番: resume用は処理済み分だけで進む
        // 💡 処理を終えた分だけ進む
        Long processed = SabaVm.DiscordRuntime
            .advanceProcessedSequence(null, Long.valueOf(10L));
        check(Long.valueOf(10L).equals(processed),
            "処理済み連番が進まない");
        // 💡 受信してキューへ積んだだけの11〜13では進まない
        // 💡 （切断時はresumeが10からで、11〜13が再送される。
        // 💡 heartbeat用の受信済み連番とは別に持つ）
        check(Long.valueOf(10L).equals(processed),
            "未処理分でresume用連番が進んだ");
        // 💡 再送分を処理し終えるたびに進む
        for (long seq : new long[] {11L, 12L, 13L}) {
            processed = SabaVm.DiscordRuntime
                .advanceProcessedSequence(processed,
                    Long.valueOf(seq));
        }
        check(Long.valueOf(13L).equals(processed),
            "再送分の処理で連番が進まない");
        // 💡 連番なしパケット（HELLO等）では進まない
        check(Long.valueOf(13L).equals(SabaVm.DiscordRuntime
                .advanceProcessedSequence(processed, null)),
            "連番なしで処理済み連番が変わった");
        // 💡 後退はしない（再送の重なりで戻さない）
        check(Long.valueOf(13L).equals(SabaVm.DiscordRuntime
                .advanceProcessedSequence(processed,
                    Long.valueOf(12L))),
            "処理済み連番が後退した");
        // 🧪 resumeできる状態か（READY処理前はidentifyし直す）
        check(SabaVm.DiscordRuntime.canResume("session",
                Long.valueOf(13L)),
            "resumeできる状態を判定できない");
        check(!SabaVm.DiscordRuntime.canResume(null,
                Long.valueOf(13L)),
            "セッションなしでresumeできることになった");
        check(!SabaVm.DiscordRuntime.canResume("session", null),
            "処理済み連番なしでresumeできることになった");
        check(!SabaVm.DiscordRuntime.canResume(null, null),
            "初期状態でresumeできることになった");
        // 🧪 resumeできない切断コード（4007: 連番不正、4009: 失効）
        check(SabaVm.DiscordRuntime.sessionInvalidatedByClose(4007),
            "4007でセッションを捨てない");
        check(SabaVm.DiscordRuntime.sessionInvalidatedByClose(4009),
            "4009でセッションを捨てない");
        for (int code : new int[] {0, 1000, 1006, 4000, 4001, 4014}) {
            check(!SabaVm.DiscordRuntime
                    .sessionInvalidatedByClose(code),
                code + "でセッションを捨ててしまう");
        }

        // 🧪 監査: 新IR残差（辞書・join・文字化・スコープ・絵文字）
        SabaVm auditVm = voiceVm("\"name\":\"test\"");
        Map<String, Object> auditVars = runBody(auditVm,
            "[" + letStmt("replaced", callExpr("replace_dict",
                lit("\"abcab\""),
                "{\"kind\":\"record\",\"line\":3,\"items\":["
                + "[\"ab\"," + lit("\"X\"") + "],[\"a\","
                + lit("\"Y\"") + "],[\"X\"," + lit("\"Z\"")
                + "]]}"))
            + "," + letStmt("joined", callExpr("join",
                lit("null"), lit("\",\"")))
            + "," + letStmt("listed", callExpr("to_text",
                listExpr(lit("1"), lit("null"), lit("true"),
                    recordExpr("a", lit("1")))))
            + "," + letStmt("x", lit("\"外\""))
            + ",{\"op\":\"if\",\"line\":3,\"condition\":"
            + lit("true") + ",\"then\":["
            + letStmt("x", lit("\"内\"")) + ","
            + letStmt("y", lit("\"新規\"")) + "],\"else\":[]}"
            + "," + letStmt("emoji", callExpr("emoji_mention",
                "{\"kind\":\"record\",\"line\":3,\"items\":["
                + "[\"name\"," + lit("\"saba\"") + "],[\"id\","
                + lit("\"2\"") + "],[\"animated\"," + lit("true")
                + "]]}"))
            + "," + letStmt("made", callExpr("make_image",
                lit("\"out/card.png\""),
                recordExpr("width", lit("64"))))
            + "," + letStmt("made_name",
                propExpr(varExpr("made"), "filename")) + "]");
        check("XcX".equals(auditVars.get("replaced")),
            "replace_dictの最長一致・再走査なしが違う");
        check("".equals(auditVars.get("joined")),
            "join(null)が空でない");
        check("1,,true,[object Object]".equals(
            auditVars.get("listed")),
            "to_textのリスト・レコード表記が違う");
        check("外".equals(auditVars.get("x"))
            && "新規".equals(auditVars.get("y")),
            "ブロックスコープが違う");
        check("<a:saba:2>".equals(auditVars.get("emoji")),
            "emoji_mentionが違う");
        check("card.png".equals(auditVars.get("made_name")),
            "make_image dry-run記述子が違う");
        check(SabaVm.Json.write("🎋").contains("🎋"),
            "正準JSONで非BMP絵文字が逃がされた");
        check(SabaVm.Json.write("\ud83c").contains("\\ud83c"),
            "正準JSONで孤立サロゲートが逃がされない");
        // 🧪 監査: layout評価をactionへ残す
        SabaVm layoutVm = voiceVm("\"name\":\"test\"");
        runBody(layoutVm,
            "[{\"op\":\"reply\",\"line\":3,\"value\":null,"
            + "\"ephemeral\":false,\"payload\":{\"content\":"
            + lit("\"本文\"")
            + ",\"embeds\":[],\"buttons\":[],\"selects\":[],"
            + "\"poll\":null,\"reference\":null,\"stickers\":[],"
            + "\"media_urls\":[],\"pages\":[],\"layout\":{\"kind\":"
            + "\"layout\",\"line\":3,\"items\":[{\"kind\":\"container\","
            + "\"line\":3,\"options\":{\"color\":"
            + lit("\"#112233\"")
            + "},\"children\":[{\"kind\":\"text\",\"line\":3,"
            + "\"value\":" + lit("\"見出し\"") + "}]}]},"
            + "\"timeout\":null,\"owner_only\":false,\"silent\":true,"
            + "\"allow_mentions\":[],\"allow_targets\":[],"
            + "\"attachments\":[],\"clear_attachments\":false}}]");
        check(SabaVm.Json.write(layoutVm.drainActions())
            .contains("\"color\":1122867"),
            "layout評価がactionへ残らない");
        // 🧪 監査: メディア実処理とrun_external
        File auditDir = Files.createTempDirectory(
            "saba-audit-").toFile();
        SabaVm liveVm = voiceVm(
            "\"name\":\"test\",\"external_commands\":[{"
            + "\"name\":\"echo\",\"command\":\"printf\","
            + "\"timeout_seconds\":5,\"max_output_bytes\":1024,"
            + "\"max_input_bytes\":1024,\"line\":3}]");
        liveVm.host = new StubHost();
        liveVm.dryRun = false;
        liveVm.baseDir = auditDir.getAbsolutePath();
        Map<String, Object> liveVars = runBody(liveVm,
            "[" + letStmt("made", callExpr("make_image",
                lit("\"a.png\""),
                "{\"kind\":\"record\",\"line\":3,\"items\":["
                + "[\"width\"," + lit("64") + "],[\"height\","
                + lit("32") + "]]}"))
            + "," + letStmt("info", callExpr("image_info",
                lit("\"a.png\"")))
            + "," + letStmt("info_width",
                propExpr(varExpr("info"), "width"))
            + "," + letStmt("echo", callExpr("run_external",
                lit("\"echo\""), listExpr(lit("\"hi\""))))
            + "," + letStmt("echo_out",
                propExpr(varExpr("echo"), "stdout")) + "]");
        check(new File(auditDir, "a.png").isFile(),
            "make_image実処理でファイルができない");
        check(Double.valueOf(64.0).equals(
            liveVars.get("info_width")),
            "image_info実処理の幅が違う");
        check("hi".equals(liveVars.get("echo_out")),
            "run_external実処理のstdoutが違う");
        String externalError = "";
        try {
            runBody(liveVm, "[" + letStmt("x",
                callExpr("run_external", lit("\"undeclared\"")))
                + "]");
        } catch (SabaVm.SabaError e) {
            externalError = e.getMessage();
        }
        check(externalError.contains("external_commands"),
            "未宣言外部コマンドが明示エラーにならない");
        System.out.println("Java restrictions: " + checks + " checks");
    }
}
