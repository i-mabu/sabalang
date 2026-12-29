// 📌 中間表現のJava実行系
// 💡 Java方式: .sabaを一度IR（JSON）へコンパイルし、この実行系が同じIRを読む。
// 💡 外部依存なしでjavac/javaだけで動く。JSONの読み書きも自前で、標準ライブラリのみを使う。
// 💡 dry-run実行（ハンドラ・コマンド・context_menu・prefix_command・store・
// 💡 schedule・modal・reminder・history・Embed／ボタン／選択メニュー／投票payload）と、
// 💡 --dry-runなしでのDiscord実接続の両方を通す。
// 💡 実接続は外部依存を増やさずJDK標準ライブラリのみ（java.net.httpの
// 💡 HttpClientとWebSocket）でGatewayとREST APIへ接続する。JDAは使わない。
// 💡 依存固定・監査の負担を避け、標準ライブラリで安全に配布するための判断で、
// 💡 理由と対応範囲はREADME.mdを見る。JDK 11以降を前提にする。
// 💡 安全機構（命令数上限・メンション無効化・未知版拒否）は他実行系と共通で、
// 💡 任意コード実行・無制限ファイル／ネットワーク・プロセス起動・
// 💡 環境変数読み取りの逃げ道は中間表現の命令にも実行系にも入れない。
// 💡 トークンは実接続時にランタイムだけが環境変数DISCORD_TOKENから読み、
// 💡 プログラムからは見えない。接続先はDiscordの固定ホストだけに限る。
// 💡 storeの保存先だけはホストがSABA_IR_STORE_PATHで指定した場合に限り
// 💡 読み書きし、プログラムからは見えない。
import java.io.IOException;
import java.net.URI;
import java.net.URLEncoder;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.net.http.WebSocket;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.nio.file.attribute.PosixFilePermission;
import java.time.Duration;
import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.OffsetDateTime;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.time.ZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.Collections;
import java.util.IdentityHashMap;
import java.util.Arrays;
import java.util.EnumSet;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.CompletionStage;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.ScheduledFuture;
import java.util.concurrent.TimeUnit;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class SabaVm {
    // 💡 安全機構: 命令数上限と対応IR版は全実行系で共通
    private static final int MAX_STEPS = 10000;
    private static final int MAX_CALL_DEPTH = 500;
    private static final String IR_FORMAT = "sabalang-ir";

    private final Map<String, Object> ir;
    private final List<Object> actions = new ArrayList<Object>();
    private final Map<String, Map<String, Object>> functions =
        new LinkedHashMap<String, Map<String, Object>>();
    private final Map<String, Object> storeData;
    private final String storePath;
    private int steps = 0;
    private int callDepth = 0;

    // 📌 日本語エラー
    static class SabaError extends RuntimeException {
        SabaError(String message) {
            super(message);
        }
    }

    // 📌 制御の流れ（stop／break／continue／return／throw）
    static class Flow extends RuntimeException {
        final String kind;
        final Object value;

        Flow(String kind, Object value) {
            super("flow: " + kind);
            this.kind = kind;
            this.value = value;
        }
    }

    SabaVm(Map<String, Object> ir, String storePath) {
        Object format = ir.get("format");
        if (!IR_FORMAT.equals(format)) {
            throw new SabaError(
                "中間表現の形式が違います: " + toText(format));
        }
        Object version = ir.get("version");
        double v = version instanceof Number
            ? ((Number) version).doubleValue() : Double.NaN;
        if (v != 1 && v != 2 && v != 3 && v != 4) {
            throw new SabaError(
                "中間表現の版に対応していません: " + toText(version)
                    + "（対応: 1, 2, 3, 4）。"
                    + "saba compile で作り直してください。");
        }
        this.ir = ir;
        this.storePath = storePath;
        for (Object fnValue : list(ir, "functions")) {
            Map<String, Object> fn = obj(fnValue);
            if (fn != null) {
                functions.put(str(fn, "name"), fn);
            }
        }
        Map<String, Object> loaded = new LinkedHashMap<String, Object>();
        if (storePath != null && !storePath.isEmpty()) {
            Path path = Paths.get(storePath);
            if (Files.exists(path)) {
                try {
                    String raw = new String(
                        Files.readAllBytes(path), StandardCharsets.UTF_8);
                    Map<String, Object> parsed = obj(Json.parse(raw));
                    if (parsed == null) {
                        throw new SabaError("storeの保存ファイルを読めません。"
                            + "壊れている場合は退避してから再実行してください。");
                    }
                    loaded = parsed;
                } catch (IOException | SabaError e) {
                    if (e instanceof SabaError
                            && e.getMessage().startsWith("store")) {
                        throw (SabaError) e;
                    }
                    throw new SabaError("storeの保存ファイルを読めません。"
                        + "壊れている場合は退避してから再実行してください。");
                }
            }
        }
        this.storeData = loaded;
    }

    // 📌 値の変換まわり
    static String toText(Object value) {
        if (value == null) {
            return "";
        }
        if (value instanceof Boolean) {
            return ((Boolean) value).booleanValue() ? "true" : "false";
        }
        if (value instanceof Number) {
            double d = ((Number) value).doubleValue();
            if (d == Math.rint(d) && Math.abs(d) < 1e15) {
                return Long.toString((long) d);
            }
            return Double.toString(d);
        }
        if (value instanceof String) {
            return (String) value;
        }
        if (value instanceof List) {
            StringBuilder b = new StringBuilder();
            boolean first = true;
            for (Object item : (List<?>) value) {
                if (!first) {
                    b.append(",");
                }
                first = false;
                if (item != null) {
                    b.append(toText(item));
                }
            }
            return b.toString();
        }
        return "[object Object]";
    }

    static boolean truthy(Object value) {
        if (value == null) {
            return false;
        }
        if (value instanceof Boolean) {
            return ((Boolean) value).booleanValue();
        }
        if (value instanceof Number) {
            double d = ((Number) value).doubleValue();
            return d != 0 && !Double.isNaN(d);
        }
        if (value instanceof String) {
            return !((String) value).isEmpty();
        }
        return true;
    }

    static double asFloat(Object value) {
        if (value instanceof Number) {
            return ((Number) value).doubleValue();
        }
        if (value instanceof Boolean) {
            return ((Boolean) value).booleanValue() ? 1 : 0;
        }
        if (value == null) {
            return 0;
        }
        if (value instanceof String) {
            String s = ((String) value).trim();
            if (s.isEmpty()) {
                return 0;
            }
            try {
                return Double.parseDouble(s);
            } catch (NumberFormatException e) {
                return Double.NaN;
            }
        }
        return Double.NaN;
    }

    // 💡 メンション無効化（許可宣言がない限り全実行系で既定）
    static String neutralize(String text, List<Object> allow) {
        Set<String> allowed = new LinkedHashSet<String>();
        if (allow != null) {
            for (Object v : allow) {
                allowed.add(toText(v));
            }
        }
        if (!allowed.contains("everyone")) {
            text = text.replace("@everyone", "@ everyone");
        }
        if (!allowed.contains("here") && !allowed.contains("everyone")) {
            text = text.replace("@here", "@ here");
        }
        return text;
    }

    // 💡 打ち間違いの候補（近い名前が1件だけある場合）
    static String suggestion(String name, List<String> candidates) {
        List<String> close = new ArrayList<String>();
        for (String c : new LinkedHashSet<String>(candidates)) {
            int limit = Math.max(1, name.length() / 3);
            if (distance(name, c) <= limit) {
                close.add(c);
            }
        }
        if (close.size() == 1) {
            return "もしかして " + close.get(0) + " ですか。";
        }
        return "";
    }

    private static int distance(String a, String b) {
        int[][] dp = new int[a.length() + 1][b.length() + 1];
        for (int i = 0; i <= a.length(); i++) {
            dp[i][0] = i;
        }
        for (int j = 0; j <= b.length(); j++) {
            dp[0][j] = j;
        }
        for (int i = 1; i <= a.length(); i++) {
            for (int j = 1; j <= b.length(); j++) {
                int cost = a.charAt(i - 1) == b.charAt(j - 1) ? 0 : 1;
                dp[i][j] = Math.min(
                    Math.min(dp[i - 1][j] + 1, dp[i][j - 1] + 1),
                    dp[i - 1][j - 1] + cost);
            }
        }
        return dp[a.length()][b.length()];
    }

    @SuppressWarnings("unchecked")
    static Map<String, Object> obj(Object value) {
        if (value instanceof Map) {
            return (Map<String, Object>) value;
        }
        return null;
    }

    @SuppressWarnings("unchecked")
    static List<Object> asList(Object value) {
        if (value instanceof List) {
            return (List<Object>) value;
        }
        return null;
    }

    static List<Object> list(Map<String, Object> map, String key) {
        if (map == null) {
            return new ArrayList<Object>();
        }
        List<Object> v = asList(map.get(key));
        return v != null ? v : new ArrayList<Object>();
    }

    static String str(Map<String, Object> map, String key) {
        if (map == null) {
            return "";
        }
        Object v = map.get(key);
        return v instanceof String ? (String) v : "";
    }

    static Object cloneValue(Object value) {
        if (value instanceof Map) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            for (Map.Entry<?, ?> e : ((Map<?, ?>) value).entrySet()) {
                out.put(toText(e.getKey()), cloneValue(e.getValue()));
            }
            return out;
        }
        if (value instanceof List) {
            List<Object> out = new ArrayList<Object>();
            for (Object item : (List<?>) value) {
                out.add(cloneValue(item));
            }
            return out;
        }
        return value;
    }

    static boolean deepEqual(Object a, Object b) {
        if (a == null || b == null) {
            return a == b;
        }
        if (a instanceof Number && b instanceof Number) {
            return ((Number) a).doubleValue()
                == ((Number) b).doubleValue();
        }
        if (a instanceof List && b instanceof List) {
            List<?> la = (List<?>) a;
            List<?> lb = (List<?>) b;
            if (la.size() != lb.size()) {
                return false;
            }
            for (int i = 0; i < la.size(); i++) {
                if (!deepEqual(la.get(i), lb.get(i))) {
                    return false;
                }
            }
            return true;
        }
        if (a instanceof Map && b instanceof Map) {
            Map<?, ?> ma = (Map<?, ?>) a;
            Map<?, ?> mb = (Map<?, ?>) b;
            if (ma.size() != mb.size()) {
                return false;
            }
            for (Map.Entry<?, ?> e : ma.entrySet()) {
                if (!mb.containsKey(e.getKey())
                        || !deepEqual(e.getValue(), mb.get(e.getKey()))) {
                    return false;
                }
            }
            return true;
        }
        return a.equals(b);
    }

    private static String lineSuffix(Map<String, Object> node) {
        Object line = node == null ? null : node.get("line");
        if (line instanceof Number) {
            return "（" + toText(line) + "行目）";
        }
        return "";
    }

    // 📌 store・履歴・リマインダー
    Map<String, Object> storeFor(String scopeName,
            Map<String, Object> context, Object memberId, Object guildId) {
        Map<String, Object> decl = null;
        for (Object stValue : list(ir, "stores")) {
            Map<String, Object> st = obj(stValue);
            if (st != null && scopeName.equals(str(st, "scope"))) {
                decl = st;
                break;
            }
        }
        if (decl == null) {
            throw new SabaError(scopeName + " のstoreが宣言されていません。"
                + "store " + scopeName + " { ... } を追加してください。");
        }
        String gid = "dry-run-guild";
        if (guildId != null) {
            gid = toText(guildId);
        } else if (context != null && obj(context.get("guild")) != null
                && obj(context.get("guild")).get("id") != null) {
            gid = toText(obj(context.get("guild")).get("id"));
        }
        String mid = "dry-run-member";
        if (memberId != null) {
            mid = toText(memberId);
        } else if (context != null && obj(context.get("member")) != null
                && obj(context.get("member")).get("id") != null) {
            mid = toText(obj(context.get("member")).get("id"));
        } else if (context != null && obj(context.get("author")) != null
                && obj(context.get("author")).get("id") != null) {
            mid = toText(obj(context.get("author")).get("id"));
        }
        String key = "global";
        if ("guild".equals(scopeName)) {
            key = "guild:" + gid;
        } else if (!"global".equals(scopeName)) {
            key = "member:" + gid + ":" + mid;
        }
        Map<String, Object> bucket = obj(storeData.get(key));
        if (bucket == null) {
            bucket = new LinkedHashMap<String, Object>();
            storeData.put(key, bucket);
        }
        for (Object fValue : list(decl, "fields")) {
            Map<String, Object> f = obj(fValue);
            if (f == null) {
                continue;
            }
            String name = str(f, "name");
            if (!bucket.containsKey(name)) {
                bucket.put(name, Boolean.TRUE.equals(f.get("has_default"))
                    ? cloneValue(f.get("default")) : null);
            }
        }
        return bucket;
    }

    Map<String, Object> scope(Map<String, Object> context) {
        Map<String, Object> scope = new LinkedHashMap<String, Object>();
        scope.putAll(context);
        scope.put("__context__", context);
        for (Object stValue : list(ir, "stores")) {
            Map<String, Object> st = obj(stValue);
            if (st == null) {
                continue;
            }
            String scopeName = str(st, "scope");
            scope.put(scopeName + "_store",
                storeFor(scopeName, context, null, null));
        }
        return scope;
    }

    void saveStore() {
        if (storePath == null || storePath.isEmpty()) {
            return;
        }
        try {
            Path path = Paths.get(storePath);
            Files.write(path,
                Json.write(storeData).getBytes(StandardCharsets.UTF_8));
            try {
                Files.setPosixFilePermissions(path, EnumSet.of(
                    PosixFilePermission.OWNER_READ,
                    PosixFilePermission.OWNER_WRITE));
            } catch (Exception ignored) {
                // 💡 POSIX権限が使えない環境では保存自体を優先する
            }
        } catch (IOException e) {
            throw new SabaError("storeの保存ファイルへ書けません: "
                + e.getMessage());
        }
    }

    private Map<String, Object> histories() {
        Map<String, Object> h = obj(storeData.get("__histories__"));
        if (h == null) {
            h = new LinkedHashMap<String, Object>();
            storeData.put("__histories__", h);
        }
        return h;
    }

    private List<Object> pendingReminders() {
        List<Object> v = asList(storeData.get("__reminders__"));
        if (v == null) {
            v = new ArrayList<Object>();
            storeData.put("__reminders__", v);
        }
        return v;
    }

    // 📌 Embed・ボタン・選択メニュー・投票payload
    // 💡 評価済みpayloadのキー順はNode.js実行系のpayload()に合わせる
    private List<Object> evalEmbeds(List<Object> embeds,
            List<Object> allow, Map<String, Object> scope) {
        List<Object> out = new ArrayList<Object>();
        for (Object embedValue : embeds) {
            Map<String, Object> embed = obj(embedValue);
            Map<String, Object> item = new LinkedHashMap<String, Object>();
            if (embed != null) {
                for (Object itemValue : list(embed, "items")) {
                    List<Object> parts = asList(itemValue);
                    if (parts == null || parts.size() < 2) {
                        continue;
                    }
                    Object v = expr(obj(parts.get(1)), scope);
                    if (v instanceof String) {
                        v = neutralize((String) v, allow);
                    }
                    item.put(toText(parts.get(0)), v);
                }
                List<Object> fields = new ArrayList<Object>();
                for (Object fieldValue : list(embed, "fields")) {
                    Map<String, Object> f = obj(fieldValue);
                    if (f == null) {
                        continue;
                    }
                    Map<String, Object> field =
                        new LinkedHashMap<String, Object>();
                    field.put("name", neutralize(
                        toText(expr(obj(f.get("name")), scope)), allow));
                    field.put("value", neutralize(
                        toText(expr(obj(f.get("value")), scope)), allow));
                    field.put("inline",
                        Boolean.TRUE.equals(f.get("inline")));
                    fields.add(field);
                }
                item.put("fields", fields);
            }
            out.add(item);
        }
        return out;
    }

    Map<String, Object> payload(Object raw, Map<String, Object> scope) {
        Map<String, Object> payload = obj(raw);
        if (payload == null) {
            return null;
        }
        List<Object> allow = list(payload, "allow_mentions");
        List<Object> embeds = evalEmbeds(list(payload, "embeds"),
            allow, scope);
        List<Object> buttons = new ArrayList<Object>();
        for (Object buttonValue : list(payload, "buttons")) {
            Map<String, Object> b = obj(buttonValue);
            if (b == null) {
                continue;
            }
            Map<String, Object> button = new LinkedHashMap<String, Object>();
            button.put("id", str(b, "id"));
            button.put("label", neutralize(
                toText(expr(obj(b.get("label")), scope)), allow));
            String style = str(b, "style");
            button.put("style", style.isEmpty() ? "primary" : style);
            button.put("url", b.get("url") != null
                ? expr(obj(b.get("url")), scope) : null);
            button.put("emoji", b.get("emoji") != null
                ? expr(obj(b.get("emoji")), scope) : null);
            button.put("disabled", Boolean.TRUE.equals(b.get("disabled")));
            button.put("persistent",
                Boolean.TRUE.equals(b.get("persistent")));
            buttons.add(button);
        }
        List<Object> selects = new ArrayList<Object>();
        for (Object selectValue : list(payload, "selects")) {
            Map<String, Object> sel = obj(selectValue);
            if (sel == null) {
                continue;
            }
            List<Object> options = new ArrayList<Object>();
            for (Object optionValue : list(sel, "options")) {
                Map<String, Object> o = obj(optionValue);
                if (o == null) {
                    continue;
                }
                Map<String, Object> option =
                    new LinkedHashMap<String, Object>();
                option.put("value", expr(obj(o.get("value")), scope));
                option.put("label", neutralize(
                    toText(expr(obj(o.get("label")), scope)), allow));
                option.put("description", o.get("description") != null
                    ? neutralize(toText(expr(
                        obj(o.get("description")), scope)), allow) : null);
                option.put("emoji", o.get("emoji") != null
                    ? expr(obj(o.get("emoji")), scope) : null);
                option.put("default",
                    Boolean.TRUE.equals(o.get("default")));
                options.add(option);
            }
            Map<String, Object> select = new LinkedHashMap<String, Object>();
            select.put("id", str(sel, "id"));
            String kind = str(sel, "kind");
            select.put("kind", kind.isEmpty() ? "string" : kind);
            select.put("placeholder", sel.get("placeholder") != null
                ? neutralize(toText(expr(
                    obj(sel.get("placeholder")), scope)), allow) : null);
            select.put("options", options);
            select.put("min_values", sel.get("min_values") != null
                ? sel.get("min_values") : Double.valueOf(1));
            select.put("max_values", sel.get("max_values") != null
                ? sel.get("max_values") : Double.valueOf(1));
            select.put("disabled", Boolean.TRUE.equals(sel.get("disabled")));
            select.put("persistent",
                Boolean.TRUE.equals(sel.get("persistent")));
            select.put("channel_types", sel.get("channel_types") != null
                ? sel.get("channel_types") : new ArrayList<Object>());
            select.put("default", sel.get("default") != null
                ? expr(obj(sel.get("default")), scope) : null);
            selects.add(select);
        }
        Map<String, Object> poll = null;
        Map<String, Object> pollRaw = obj(payload.get("poll"));
        if (pollRaw != null) {
            List<Object> answers = new ArrayList<Object>();
            for (Object answerValue : list(pollRaw, "answers")) {
                Map<String, Object> a = obj(answerValue);
                if (a == null) {
                    continue;
                }
                Map<String, Object> answer =
                    new LinkedHashMap<String, Object>();
                answer.put("text", neutralize(
                    toText(expr(obj(a.get("text")), scope)), allow));
                answer.put("emoji", a.get("emoji") != null
                    ? expr(obj(a.get("emoji")), scope) : null);
                answers.add(answer);
            }
            poll = new LinkedHashMap<String, Object>();
            poll.put("question", pollRaw.get("question") != null
                ? neutralize(toText(expr(
                    obj(pollRaw.get("question")), scope)), allow) : null);
            poll.put("answers", answers);
            poll.put("duration_hours",
                pollRaw.get("duration_hours") != null
                    ? expr(obj(pollRaw.get("duration_hours")), scope)
                    : null);
            poll.put("multiple",
                Boolean.TRUE.equals(pollRaw.get("multiple")));
        }
        Object content = null;
        if (payload.get("content") != null) {
            content = neutralize(
                toText(expr(obj(payload.get("content")), scope)), allow);
        }
        List<Object> stickers = new ArrayList<Object>();
        for (Object stickerValue : list(payload, "stickers")) {
            stickers.add(expr(obj(stickerValue), scope));
        }
        List<Object> mediaUrls = new ArrayList<Object>();
        for (Object mediaValue : list(payload, "media_urls")) {
            List<Object> pair = asList(mediaValue);
            if (pair == null || pair.size() < 2) {
                continue;
            }
            List<Object> item = new ArrayList<Object>();
            item.add(pair.get(0));
            item.add(toText(expr(obj(pair.get(1)), scope)));
            mediaUrls.add(item);
        }
        List<Object> pages = new ArrayList<Object>();
        for (Object pageValue : list(payload, "pages")) {
            Map<String, Object> page = obj(pageValue);
            Map<String, Object> item = new LinkedHashMap<String, Object>();
            item.put("content", page != null
                    && page.get("content") != null
                ? neutralize(toText(expr(
                    obj(page.get("content")), scope)), allow) : null);
            item.put("embeds", evalEmbeds(
                page != null ? list(page, "embeds")
                    : new ArrayList<Object>(), allow, scope));
            pages.add(item);
        }
        List<Object> targets = new ArrayList<Object>();
        for (Object targetValue : list(payload, "allow_targets")) {
            targets.add(expr(obj(targetValue), scope));
        }
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("content", content);
        out.put("embeds", embeds);
        out.put("buttons", buttons);
        out.put("selects", selects);
        out.put("poll", poll);
        out.put("reference", payload.get("reference") != null
            ? expr(obj(payload.get("reference")), scope) : null);
        out.put("stickers", stickers);
        out.put("media_urls", mediaUrls);
        out.put("pages", pages);
        out.put("timeout", payload.get("timeout"));
        out.put("owner_only", Boolean.TRUE.equals(payload.get("owner_only")));
        // 🔕 silentは通知抑制の指定（欠落・falseは通常送信）
        out.put("silent", Boolean.TRUE.equals(payload.get("silent")));
        out.put("allow_mentions", allow);
        out.put("allow_targets", targets);
        return out;
    }

    Map<String, Object> messageAction(String kind,
            Map<String, Object> stmt, Map<String, Object> scope) {
        Map<String, Object> payload = payload(stmt.get("payload"), scope);
        String text = "";
        if (payload != null && payload.get("content") != null) {
            text = toText(payload.get("content"));
        } else if (stmt.get("value") != null) {
            List<Object> allow = payload != null
                ? asList(payload.get("allow_mentions")) : null;
            text = neutralize(
                toText(expr(obj(stmt.get("value")), scope)), allow);
        }
        Map<String, Object> action = new LinkedHashMap<String, Object>();
        action.put("kind", kind);
        action.put("text", text);
        if (payload != null) {
            action.put("payload", payload);
            action.put("embeds", payload.get("embeds"));
            action.put("buttons", payload.get("buttons"));
            action.put("selects", payload.get("selects"));
            action.put("poll", payload.get("poll"));
            action.put("pages", payload.get("pages"));
        }
        return action;
    }

    // 📌 文の実行
    void runBody(List<Object> body, Map<String, Object> scope) {
        try {
            for (Object stmtValue : body) {
                stmt(obj(stmtValue), scope);
            }
        } catch (Flow f) {
            if (!"stop".equals(f.kind)) {
                throw f;
            }
        }
    }

    private void checkStep(Map<String, Object> node) {
        steps += 1;
        if (steps > MAX_STEPS) {
            throw new SabaError("実行が長すぎるため止めました（命令数上限 "
                + MAX_STEPS + "）。ループの条件を確認してください。"
                + lineSuffix(node));
        }
    }

    private Object applyAssign(Object current, Object value, String op) {
        if (op == null || op.isEmpty() || "=".equals(op)) {
            return value;
        }
        Object base = current != null ? current : Double.valueOf(0);
        if ("+=".equals(op)) {
            if (base instanceof String || value instanceof String) {
                return toText(base) + toText(value);
            }
            return Double.valueOf(asFloat(base) + asFloat(value));
        }
        if ("-=".equals(op)) {
            return Double.valueOf(asFloat(base) - asFloat(value));
        }
        if ("*=".equals(op)) {
            return Double.valueOf(asFloat(base) * asFloat(value));
        }
        if ("/=".equals(op)) {
            return Double.valueOf(asFloat(base) / asFloat(value));
        }
        throw new SabaError("代入演算子に対応していません: " + op);
    }

    void stmt(Map<String, Object> stmt, Map<String, Object> scope) {
        if (stmt == null) {
            throw new SabaError("中間表現の命令に対応していません: ");
        }
        checkStep(stmt);
        String op = str(stmt, "op");
        if ("reply".equals(op) || "update".equals(op)
                || "followup".equals(op)) {
            Map<String, Object> action = messageAction(op, stmt, scope);
            action.put("ephemeral",
                Boolean.TRUE.equals(stmt.get("ephemeral")));
            actions.add(action);
        } else if ("remind".equals(op)) {
            List<Object> args = new ArrayList<Object>();
            for (Object argValue : list(stmt, "args")) {
                args.add(expr(obj(argValue), scope));
            }
            Map<String, Object> record = new LinkedHashMap<String, Object>();
            record.put("id",
                Integer.toString(pendingReminders().size() + 1));
            record.put("name", str(stmt, "name"));
            record.put("args", args);
            record.put("delay_seconds", stmt.get("delay_seconds") != null
                ? expr(obj(stmt.get("delay_seconds")), scope) : null);
            record.put("at_text", stmt.get("at_text") != null
                ? expr(obj(stmt.get("at_text")), scope) : null);
            pendingReminders().add(record);
            Map<String, Object> action = new LinkedHashMap<String, Object>();
            action.put("kind", "remind");
            action.putAll(record);
            actions.add(action);
        } else if ("log".equals(op)) {
            String level = str(stmt, "level");
            Map<String, Object> action = new LinkedHashMap<String, Object>();
            action.put("kind", "log");
            action.put("text", toText(expr(obj(stmt.get("value")), scope)));
            action.put("level", level.isEmpty() ? "info" : level);
            actions.add(action);
        } else if ("send".equals(op)) {
            Object channel = expr(obj(stmt.get("channel")), scope);
            Map<String, Object> action = messageAction("send", stmt, scope);
            String label = toText(channel);
            Map<String, Object> cm = obj(channel);
            if (cm != null) {
                label = cm.get("id") != null
                    ? toText(cm.get("id")) : toText(cm.get("name"));
            }
            action.put("channel", label);
            actions.add(action);
        } else if ("show_modal".equals(op)) {
            Map<String, Object> modal = null;
            List<String> ids = new ArrayList<String>();
            for (Object modalValue : list(ir, "modals")) {
                Map<String, Object> m = obj(modalValue);
                if (m == null) {
                    continue;
                }
                ids.add(str(m, "id"));
                if (str(m, "id").equals(str(stmt, "modal"))) {
                    modal = m;
                }
            }
            if (modal == null) {
                throw new SabaError("モーダルがありません: "
                    + str(stmt, "modal") + "。"
                    + suggestion(str(stmt, "modal"), ids));
            }
            Map<String, Object> action = new LinkedHashMap<String, Object>();
            action.put("kind", "show_modal");
            action.put("modal", str(stmt, "modal"));
            action.put("title", str(modal, "title"));
            action.put("fields", modal.get("fields") != null
                ? modal.get("fields") : new ArrayList<Object>());
            action.put("defaults", stmt.get("defaults") != null
                ? expr(obj(stmt.get("defaults")), scope) : null);
            actions.add(action);
        } else if ("defer".equals(op)) {
            Map<String, Object> action = new LinkedHashMap<String, Object>();
            action.put("kind", "defer");
            action.put("ephemeral",
                Boolean.TRUE.equals(stmt.get("ephemeral")));
            action.put("thinking",
                Boolean.TRUE.equals(stmt.get("thinking")));
            actions.add(action);
        } else if ("disable_components".equals(op)) {
            Map<String, Object> action = new LinkedHashMap<String, Object>();
            action.put("kind", "disable_components");
            actions.add(action);
        } else if ("if".equals(op)) {
            boolean cond = truthy(expr(obj(stmt.get("condition")), scope));
            for (Object s : list(stmt, cond ? "then" : "else")) {
                stmt(obj(s), scope);
            }
        } else if ("let".equals(op) || "assign".equals(op)) {
            Object v = expr(obj(stmt.get("value")), scope);
            if ("assign".equals(op)) {
                v = applyAssign(scope.get(str(stmt, "name")), v,
                    str(stmt, "assign_op"));
            }
            scope.put(str(stmt, "name"), v);
        } else if ("assign_property".equals(op)) {
            Map<String, Object> target =
                obj(expr(obj(stmt.get("target")), scope));
            if (target == null) {
                throw new SabaError("保存先が見つかりません。"
                    + "storeの項目へ代入してください。");
            }
            Object v = expr(obj(stmt.get("value")), scope);
            target.put(str(stmt, "name"), applyAssign(
                target.get(str(stmt, "name")), v, str(stmt, "assign_op")));
        } else if ("reset".equals(op)) {
            Map<String, Object> targetExpr = obj(stmt.get("target"));
            Object targetValue = targetExpr == null ? null
                : expr(obj(targetExpr.get("target")), scope);
            Object fallback = null;
            for (Object stValue : list(ir, "stores")) {
                Map<String, Object> st = obj(stValue);
                if (st == null) {
                    continue;
                }
                for (Object fValue : list(st, "fields")) {
                    Map<String, Object> f = obj(fValue);
                    if (f != null && targetExpr != null
                            && str(f, "name").equals(str(targetExpr, "name"))
                            && Boolean.TRUE.equals(f.get("has_default"))) {
                        fallback = cloneValue(f.get("default"));
                    }
                }
            }
            Map<String, Object> target = obj(targetValue);
            if (target != null && targetExpr != null) {
                target.put(str(targetExpr, "name"), fallback);
            }
        } else if ("stop".equals(op)) {
            throw new Flow("stop", null);
        } else if ("break".equals(op)) {
            throw new Flow("break", null);
        } else if ("continue".equals(op)) {
            throw new Flow("continue", null);
        } else if ("return".equals(op)) {
            throw new Flow("return", stmt.get("value") != null
                ? expr(obj(stmt.get("value")), scope) : null);
        } else if ("throw".equals(op)) {
            throw new Flow("throw", expr(obj(stmt.get("value")), scope));
        } else if ("try".equals(op)) {
            RuntimeException pending = null;
            try {
                for (Object s : list(stmt, "body")) {
                    stmt(obj(s), scope);
                }
            } catch (RuntimeException e) {
                boolean control = e instanceof Flow
                    && !"throw".equals(((Flow) e).kind);
                if (control || !Boolean.TRUE.equals(stmt.get("has_catch"))) {
                    pending = e;
                } else {
                    String catchName = str(stmt, "catch_name");
                    if (!catchName.isEmpty()) {
                        scope.put(catchName, e instanceof Flow
                            ? ((Flow) e).value : e.getMessage());
                    }
                    try {
                        for (Object s : list(stmt, "catch_body")) {
                            stmt(obj(s), scope);
                        }
                    } catch (RuntimeException e2) {
                        pending = e2;
                    }
                }
            }
            try {
                for (Object s : list(stmt, "finally_body")) {
                    stmt(obj(s), scope);
                }
            } catch (RuntimeException e) {
                pending = e;
            }
            if (pending != null) {
                throw pending;
            }
        } else if ("for".equals(op)) {
            Object iterable = expr(obj(stmt.get("iterable")), scope);
            List<Object[]> entries = new ArrayList<Object[]>();
            List<Object> arr = asList(iterable);
            Map<String, Object> map = obj(iterable);
            if (arr != null) {
                for (Object item : arr) {
                    entries.add(new Object[] {item, null});
                }
            } else if (map != null) {
                for (Map.Entry<String, Object> e : map.entrySet()) {
                    entries.add(new Object[] {e.getKey(), e.getValue()});
                }
            }
            for (Object[] entry : entries) {
                checkStep(stmt);
                scope.put(str(stmt, "name"), entry[0]);
                String valueName = str(stmt, "value_name");
                if (!valueName.isEmpty()) {
                    scope.put(valueName, entry[1]);
                }
                boolean stop = false;
                for (Object s : list(stmt, "body")) {
                    try {
                        stmt(obj(s), scope);
                    } catch (Flow f) {
                        if ("break".equals(f.kind)) {
                            stop = true;
                            break;
                        }
                        if ("continue".equals(f.kind)) {
                            break;
                        }
                        throw f;
                    }
                }
                if (stop) {
                    break;
                }
            }
        } else if ("while".equals(op)) {
            while (truthy(expr(obj(stmt.get("condition")), scope))) {
                checkStep(stmt);
                boolean stop = false;
                for (Object s : list(stmt, "body")) {
                    try {
                        stmt(obj(s), scope);
                    } catch (Flow f) {
                        if ("break".equals(f.kind)) {
                            stop = true;
                            break;
                        }
                        if ("continue".equals(f.kind)) {
                            break;
                        }
                        throw f;
                    }
                }
                if (stop) {
                    break;
                }
            }
        } else if ("assign_index".equals(op)) {
            Object target = expr(obj(stmt.get("target")), scope);
            Object index = expr(obj(stmt.get("index")), scope);
            Map<String, Object> record = obj(target);
            List<Object> array = asList(target);
            if (record == null && array == null) {
                throw new SabaError("代入先が見つかりません。"
                    + "レコードかリストへ代入してください。");
            }
            Object value = expr(obj(stmt.get("value")), scope);
            if (record != null) {
                String key = toText(index);
                record.put(key, applyAssign(record.get(key), value,
                    str(stmt, "assign_op")));
            } else {
                int i = (int) asFloat(index);
                if (i < 0) {
                    i += array.size();
                }
                if (i < 0) {
                    throw new SabaError(
                        "範囲外です: " + toText(index) + lineSuffix(stmt));
                }
                while (array.size() <= i) {
                    array.add(null);
                }
                array.set(i, applyAssign(array.get(i), value,
                    str(stmt, "assign_op")));
            }
        } else if ("edit_message".equals(op)) {
            Object target = expr(obj(stmt.get("target")), scope);
            Map<String, Object> action =
                messageAction("edit_message", stmt, scope);
            Map<String, Object> targetMap = obj(target);
            if (targetMap != null) {
                Object label = targetMap.get("id") != null
                    ? targetMap.get("id") : targetMap.get("name");
                if (label != null) {
                    action.put("target", label);
                }
            } else {
                action.put("target", toText(target));
            }
            actions.add(action);
        } else if ("typing".equals(op)) {
            Object channel = stmt.get("channel") != null
                ? expr(obj(stmt.get("channel")), scope) : null;
            Map<String, Object> action = new LinkedHashMap<String, Object>();
            action.put("kind", "typing");
            Map<String, Object> channelMap = obj(channel);
            if (channelMap != null) {
                Object label = channelMap.get("id") != null
                    ? channelMap.get("id") : channelMap.get("name");
                if (label != null) {
                    action.put("channel", label);
                }
            } else {
                action.put("channel",
                    channel != null ? toText(channel) : null);
            }
            actions.add(action);
        } else if ("expr".equals(op)) {
            expr(obj(stmt.get("value")), scope);
        } else {
            throw new SabaError(
                "中間表現の命令に対応していません: " + op + lineSuffix(stmt));
        }
    }

    // 📌 式の評価
    Object expr(Map<String, Object> expr, Map<String, Object> scope) {
        if (expr == null) {
            return null;
        }
        String kind = str(expr, "kind");
        if ("literal".equals(kind)) {
            return expr.get("value");
        }
        if ("template".equals(kind)) {
            StringBuilder b = new StringBuilder();
            for (Object part : list(expr, "parts")) {
                if (part instanceof String) {
                    b.append((String) part);
                } else {
                    b.append(toText(expr(obj(part), scope)));
                }
            }
            return b.toString();
        }
        if ("var".equals(kind)) {
            String name = str(expr, "name");
            if (!scope.containsKey(name)) {
                List<String> names = new ArrayList<String>();
                for (String k : scope.keySet()) {
                    if (!k.startsWith("__")) {
                        names.add(k);
                    }
                }
                throw new SabaError("知らない名前です: " + name + "。"
                    + suggestion(name, names) + lineSuffix(expr));
            }
            return scope.get(name);
        }
        if ("record".equals(kind)) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            for (Object item : list(expr, "items")) {
                List<Object> pair = asList(item);
                if (pair != null && pair.size() == 2) {
                    out.put(toText(pair.get(0)),
                        expr(obj(pair.get(1)), scope));
                }
            }
            return out;
        }
        if ("method".equals(kind)) {
            expr(obj(expr.get("target")), scope);
            List<Object> args = new ArrayList<Object>();
            for (Object argValue : list(expr, "args")) {
                args.add(expr(obj(argValue), scope));
            }
            String label = args.isEmpty()
                ? str(expr, "name") : toText(args.get(0));
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            out.put("id", label);
            out.put("name", label);
            out.put("kind", str(expr, "name"));
            return out;
        }
        if ("property".equals(kind)) {
            Object target = expr(obj(expr.get("target")), scope);
            Map<String, Object> m = obj(target);
            return m != null ? m.get(str(expr, "name")) : null;
        }
        if ("unary".equals(kind)) {
            Object v = expr(obj(expr.get("operand")), scope);
            if ("not".equals(str(expr, "op"))) {
                return Boolean.valueOf(!truthy(v));
            }
            if ("exists".equals(str(expr, "op"))) {
                return Boolean.valueOf(v != null);
            }
            return Double.valueOf(-asFloat(v));
        }
        if ("list".equals(kind)) {
            List<Object> out = new ArrayList<Object>();
            for (Object item : list(expr, "items")) {
                out.add(expr(obj(item), scope));
            }
            return out;
        }
        if ("index".equals(kind)) {
            Object target = expr(obj(expr.get("target")), scope);
            Object index = expr(obj(expr.get("index")), scope);
            List<Object> arr = asList(target);
            if (arr != null) {
                int i = (int) asFloat(index);
                if (i < 0 || i >= arr.size()) {
                    throw new SabaError(
                        "範囲外です: " + i + lineSuffix(expr));
                }
                return arr.get(i);
            }
            Map<String, Object> m = obj(target);
            if (m != null) {
                return m.get(toText(index));
            }
            if (target instanceof String) {
                String s = (String) target;
                int i = (int) asFloat(index);
                int count = s.codePointCount(0, s.length());
                if (i < 0 || i >= count) {
                    throw new SabaError(
                        "範囲外です: " + i + lineSuffix(expr));
                }
                int offset = s.offsetByCodePoints(0, i);
                return new String(Character.toChars(s.codePointAt(offset)));
            }
            return null;
        }
        if ("binary".equals(kind)) {
            return binary(expr, scope);
        }
        if ("call".equals(kind)) {
            return call(expr, scope);
        }
        throw new SabaError(
            "中間表現の式に対応していません: " + kind + lineSuffix(expr));
    }

    private static boolean contains(Object left, Object right) {
        if (left instanceof String) {
            return ((String) left).contains(toText(right));
        }
        List<Object> arr = asList(left);
        if (arr != null) {
            for (Object item : arr) {
                if (deepEqual(item, right)) {
                    return true;
                }
            }
            return false;
        }
        Map<String, Object> m = obj(left);
        return m != null && m.containsKey(toText(right));
    }

    Object binary(Map<String, Object> expr, Map<String, Object> scope) {
        String op = str(expr, "op");
        Object left = expr(obj(expr.get("left")), scope);
        if ("and".equals(op)) {
            return Boolean.valueOf(truthy(left)
                && truthy(expr(obj(expr.get("right")), scope)));
        }
        if ("or".equals(op)) {
            return Boolean.valueOf(truthy(left)
                || truthy(expr(obj(expr.get("right")), scope)));
        }
        Object right = expr(obj(expr.get("right")), scope);
        if ("==".equals(op)) {
            return Boolean.valueOf(deepEqual(left, right));
        }
        if ("!=".equals(op)) {
            return Boolean.valueOf(!deepEqual(left, right));
        }
        if ("<".equals(op) || "<=".equals(op)
                || ">".equals(op) || ">=".equals(op)) {
            int cmp;
            if (left instanceof String && right instanceof String) {
                cmp = ((String) left).compareTo((String) right);
            } else {
                cmp = Double.compare(asFloat(left), asFloat(right));
            }
            if ("<".equals(op)) {
                return Boolean.valueOf(cmp < 0);
            }
            if ("<=".equals(op)) {
                return Boolean.valueOf(cmp <= 0);
            }
            if (">".equals(op)) {
                return Boolean.valueOf(cmp > 0);
            }
            return Boolean.valueOf(cmp >= 0);
        }
        if ("+".equals(op)) {
            if (left instanceof String || right instanceof String) {
                return toText(left) + toText(right);
            }
            return Double.valueOf(asFloat(left) + asFloat(right));
        }
        if ("-".equals(op)) {
            return Double.valueOf(asFloat(left) - asFloat(right));
        }
        if ("*".equals(op)) {
            return Double.valueOf(asFloat(left) * asFloat(right));
        }
        if ("/".equals(op)) {
            return Double.valueOf(asFloat(left) / asFloat(right));
        }
        if ("%".equals(op)) {
            return Double.valueOf(asFloat(left) % asFloat(right));
        }
        if ("contains".equals(op)) {
            return Boolean.valueOf(contains(left, right));
        }
        if ("in".equals(op)) {
            return Boolean.valueOf(contains(right, left));
        }
        throw new SabaError(
            "中間表現の演算子に対応していません: " + op + lineSuffix(expr));
    }

    // 📌 組み込みとユーザー関数
    Object call(Map<String, Object> expr, Map<String, Object> scope) {
        String name = str(expr, "name");
        List<Object> args = new ArrayList<Object>();
        for (Object argValue : list(expr, "args")) {
            args.add(expr(obj(argValue), scope));
        }
        if (("append".equals(name) || "push".equals(name))
                && args.size() == 2) {
            List<Object> arr = asList(args.get(0));
            if (arr == null) {
                throw new SabaError(
                    name + " の対象はリストにしてください。"
                    + lineSuffix(expr));
            }
            arr.add(args.get(1));
            return arr;
        }
        if (("len".equals(name) || "count".equals(name))
                && args.size() == 1) {
            Object a = args.get(0);
            if (a instanceof String) {
                String s = (String) a;
                return Double.valueOf(s.codePointCount(0, s.length()));
            }
            List<Object> arr = asList(a);
            if (arr != null) {
                return Double.valueOf(arr.size());
            }
            Map<String, Object> m = obj(a);
            return Double.valueOf(m != null ? m.size() : 0);
        }
        if (("member_store_for".equals(name)
                || "guild_store_for".equals(name)) && args.size() == 1) {
            Map<String, Object> target = obj(args.get(0));
            Object tid = target != null ? target.get("id") : args.get(0);
            Map<String, Object> context = obj(scope.get("__context__"));
            if (context == null) {
                context = new LinkedHashMap<String, Object>();
            }
            return "member_store_for".equals(name)
                ? storeFor("member", context, tid, null)
                : storeFor("guild", context, null, tid);
        }
        if ("text".equals(name) && args.size() == 1) {
            return toText(args.get(0));
        }
        if ("number".equals(name) && args.size() == 1) {
            return Double.valueOf(asFloat(args.get(0)));
        }
        if ("integer".equals(name) && args.size() == 1) {
            double d = asFloat(args.get(0));
            return Double.valueOf(d < 0 ? Math.ceil(d) : Math.floor(d));
        }
        if ("append_record".equals(name) && args.size() == 3) {
            String historyName = toText(args.get(0));
            Map<String, Object> decl = null;
            for (Object hValue : list(ir, "histories")) {
                Map<String, Object> h = obj(hValue);
                if (h != null && historyName.equals(str(h, "name"))) {
                    decl = h;
                    break;
                }
            }
            if (decl == null) {
                throw new SabaError(
                    "履歴 " + historyName + " が宣言されていません。");
            }
            List<Object> entries = asList(histories().get(historyName));
            if (entries == null) {
                entries = new ArrayList<Object>();
                histories().put(historyName, entries);
            }
            Map<String, Object> member = obj(args.get(1));
            Map<String, Object> entry = new LinkedHashMap<String, Object>();
            entry.put("member_id",
                member != null ? member.get("id") : args.get(1));
            entry.put("record", cloneValue(args.get(2)));
            entries.add(entry);
            int limit = (int) asFloat(decl.get("limit"));
            if (limit <= 0) {
                limit = 10000;
            }
            while (entries.size() > limit) {
                entries.remove(0);
            }
            return null;
        }
        if (("recent_records".equals(name)
                || "count_records".equals(name)) && !args.isEmpty()) {
            String historyName = toText(args.get(0));
            Object member = args.size() > 2 ? args.get(2) : null;
            if ("count_records".equals(name) && args.size() == 2) {
                member = args.get(1);
            }
            Map<String, Object> memberMap = obj(member);
            Object memberId = memberMap != null
                ? memberMap.get("id") : member;
            List<Object> entries = new ArrayList<Object>();
            List<Object> all = asList(histories().get(historyName));
            if (all != null) {
                for (Object entryValue : all) {
                    Map<String, Object> e = obj(entryValue);
                    if (e != null && (member == null
                            || deepEqual(e.get("member_id"), memberId))) {
                        entries.add(e);
                    }
                }
            }
            if ("count_records".equals(name)) {
                return Double.valueOf(entries.size());
            }
            int limit = args.size() > 1 ? (int) asFloat(args.get(1)) : 20;
            if (limit < 0) {
                limit = 0;
            }
            int from = Math.max(0, entries.size() - limit);
            List<Object> records = new ArrayList<Object>();
            for (int i = entries.size() - 1; i >= from; i--) {
                records.add(cloneValue(obj(entries.get(i)).get("record")));
            }
            return records;
        }
        if ("reminder_count".equals(name) && args.isEmpty()) {
            return Double.valueOf(pendingReminders().size());
        }
        if ("schedule_reminder".equals(name) && args.size() >= 2) {
            Map<String, Object> decl = null;
            for (Object rValue : list(ir, "reminders")) {
                Map<String, Object> r = obj(rValue);
                if (r != null && toText(args.get(0)).equals(str(r, "name"))) {
                    decl = r;
                    break;
                }
            }
            if (decl == null) {
                throw new SabaError("reminder " + toText(args.get(0))
                    + " が宣言されていません。");
            }
            Map<String, Object> values =
                args.size() > 2 ? obj(args.get(2)) : null;
            List<Object> params = new ArrayList<Object>();
            for (Object p : list(decl, "params")) {
                params.add(values != null ? values.get(toText(p)) : null);
            }
            Map<String, Object> record = new LinkedHashMap<String, Object>();
            record.put("id",
                Integer.toString(pendingReminders().size() + 1));
            record.put("name", toText(args.get(0)));
            record.put("args", params);
            record.put("delay_seconds", args.get(1));
            record.put("at_text", null);
            pendingReminders().add(record);
            return record.get("id");
        }
        if ("cancel_reminder".equals(name) && args.size() == 1) {
            List<Object> pending = pendingReminders();
            int before = pending.size();
            List<Object> kept = new ArrayList<Object>();
            for (Object rValue : pending) {
                Map<String, Object> r = obj(rValue);
                if (r == null
                        || !toText(r.get("id")).equals(toText(args.get(0)))) {
                    kept.add(rValue);
                }
            }
            storeData.put("__reminders__", kept);
            return Boolean.valueOf(kept.size() != before);
        }
        if ("list_reminders".equals(name) && args.isEmpty()) {
            return cloneValue(pendingReminders());
        }
        Object pure = pureBuiltin(name, args);
        if (pure != PURE_MISSING) {
            return pure;
        }
        Map<String, Object> fn = functions.get(name);
        if (fn != null) {
            if (callDepth >= MAX_CALL_DEPTH) {
                throw new SabaError("関数の呼び出しが深すぎるため止めました。"
                    + "再帰の条件を確認してください。" + lineSuffix(expr));
            }
            Map<String, Object> inner = new LinkedHashMap<String, Object>();
            inner.putAll(scope);
            List<Object> params = list(fn, "params");
            for (int i = 0; i < params.size(); i++) {
                inner.put(toText(params.get(i)),
                    i < args.size() ? args.get(i) : null);
            }
            callDepth += 1;
            try {
                for (Object s : list(fn, "body")) {
                    stmt(obj(s), inner);
                }
            } catch (Flow f) {
                if ("return".equals(f.kind)) {
                    return f.value;
                }
                throw f;
            } finally {
                callDepth -= 1;
            }
            return null;
        }
        List<String> known = new ArrayList<String>(Arrays.asList(
            "append", "push", "len", "count", "text", "number",
            "integer", "member_store_for", "guild_store_for",
            "append_record", "recent_records", "count_records",
            "reminder_count", "schedule_reminder", "cancel_reminder",
            "list_reminders", "trim", "strip", "lower", "upper",
            "title_case", "capitalize", "reverse_text", "lines",
            "words", "is_blank", "starts_with", "ends_with",
            "index_of", "find_text", "last_index_of", "remove_prefix",
            "remove_suffix", "count_text", "replace", "split",
            "substring", "slice_text", "repeat_text", "pad_left",
            "pad_right", "truncate_text", "parse_number", "to_number",
            "to_text", "to_string", "format_number", "round_number",
            "floor_number", "ceil_number", "abs_number", "percent",
            "format_percent", "clamp_number", "min_number",
            "max_number", "keys", "values", "dict_values", "entries",
            "dict_entries", "dict_get", "get_value", "dict_set",
            "set_value", "dict_remove", "remove_key", "delete_key",
            "dict_has", "has_key", "dict_merge", "merge_records",
            "merge", "dict_from_entries", "range", "enumerate",
            "sort_list", "sorted_list", "reverse_list",
            "reversed_list", "unique_list", "unique", "join", "first",
            "last", "sum", "now", "now_text", "today", "current_time",
            "timestamp", "date_parts", "parse_datetime",
            "format_datetime", "add_seconds", "add_minutes",
            "add_hours", "add_days", "seconds_between",
            "minutes_between", "hours_between", "days_between",
            "is_before", "is_after", "weekday", "weekday_name",
            "is_today", "time_until", "duration_text"));
        known.addAll(functions.keySet());
        throw new SabaError("中間表現の組み込みに対応していません: " + name
            + "。" + suggestion(name, known)
            + "Python版ではそのまま実行できます。" + lineSuffix(expr));
    }

    // 📌 純粋な組み込み（文字列・数値・レコード・リスト・日時）
    // 💡 Node.js実行系のpureBuiltinと意味論をそろえる。
    // 💡 対応しない名前・引数の個数はPURE_MISSINGを返して次へ回す
    private static final Object PURE_MISSING = new Object();

    private static double num(Object value) {
        return asFloat(value);
    }

    private static int truncInt(Object value) {
        double d = asFloat(value);
        if (Double.isNaN(d)) {
            return 0;
        }
        if (d > Integer.MAX_VALUE) {
            return Integer.MAX_VALUE;
        }
        if (d < Integer.MIN_VALUE) {
            return Integer.MIN_VALUE;
        }
        return (int) d;
    }

    private static double roundHalf(double value, int digits) {
        double factor = Math.pow(10, digits);
        double rounded = Math.floor(Math.abs(value) * factor + 0.5)
            / factor;
        double signed = value < 0 ? -rounded : rounded;
        return digits <= 0 ? (double) (long) signed : signed;
    }

    // 💡 JavaScriptのsliceと同じ範囲の丸め方
    private static String jsSlice(String s, int start, int end) {
        int from = start < 0 ? Math.max(s.length() + start, 0)
            : Math.min(start, s.length());
        int to = end < 0 ? Math.max(s.length() + end, 0)
            : Math.min(end, s.length());
        return to >= from ? s.substring(from, to) : "";
    }

    private static List<Object> stringList(List<String> items) {
        List<Object> out = new ArrayList<Object>();
        out.addAll(items);
        return out;
    }

    private static Map<String, Object> requireRecord(Object value,
            String name) {
        Map<String, Object> record = obj(value);
        if (record == null) {
            throw new SabaError(name + " の対象はレコードにしてください。");
        }
        return record;
    }

    private static List<Object> requireList(Object value, String name) {
        List<Object> list = asList(value);
        if (list == null) {
            throw new SabaError(name + " の対象はリストにしてください。");
        }
        return list;
    }

    Object pureBuiltin(String name, List<Object> args) {
        int argc = args.size();
        // 📌 文字列の組み込み
        if ("trim".equals(name) || "strip".equals(name)) {
            return argc == 1 ? toText(args.get(0)).trim() : PURE_MISSING;
        }
        if ("lower".equals(name)) {
            return argc == 1
                ? toText(args.get(0)).toLowerCase(java.util.Locale.ROOT)
                : PURE_MISSING;
        }
        if ("upper".equals(name)) {
            return argc == 1
                ? toText(args.get(0)).toUpperCase(java.util.Locale.ROOT)
                : PURE_MISSING;
        }
        if ("title_case".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            String lowered =
                toText(args.get(0)).toLowerCase(java.util.Locale.ROOT);
            Matcher m = Pattern.compile("(^|[^A-Za-z])([a-z])")
                .matcher(lowered);
            StringBuffer b = new StringBuffer();
            while (m.find()) {
                m.appendReplacement(b, Matcher.quoteReplacement(
                    m.group(1) + m.group(2).toUpperCase(
                        java.util.Locale.ROOT)));
            }
            m.appendTail(b);
            return b.toString();
        }
        if ("capitalize".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            String s = toText(args.get(0));
            if (s.isEmpty()) {
                return s;
            }
            return s.substring(0, 1).toUpperCase(java.util.Locale.ROOT)
                + s.substring(1).toLowerCase(java.util.Locale.ROOT);
        }
        if ("reverse_text".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            int[] points = toText(args.get(0)).codePoints().toArray();
            StringBuilder b = new StringBuilder();
            for (int i = points.length - 1; i >= 0; i--) {
                b.appendCodePoint(points[i]);
            }
            return b.toString();
        }
        if ("lines".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            String[] parts = toText(args.get(0)).split("\r\n|\r|\n", -1);
            List<String> out = new ArrayList<String>();
            for (int i = 0; i < parts.length && i < 10000; i++) {
                out.add(parts[i]);
            }
            return stringList(out);
        }
        if ("words".equals(name) || ("split".equals(name) && argc == 1)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            List<String> out = new ArrayList<String>();
            for (String part : Pattern.compile("\\s+",
                    Pattern.UNICODE_CHARACTER_CLASS)
                    .split(toText(args.get(0)))) {
                if (!part.isEmpty() && out.size() < 10000) {
                    out.add(part);
                }
            }
            return stringList(out);
        }
        if ("is_blank".equals(name)) {
            return argc == 1
                ? Boolean.valueOf(toText(args.get(0)).trim().isEmpty())
                : PURE_MISSING;
        }
        if ("starts_with".equals(name)) {
            return argc == 2 ? Boolean.valueOf(
                toText(args.get(0)).startsWith(toText(args.get(1))))
                : PURE_MISSING;
        }
        if ("ends_with".equals(name)) {
            return argc == 2 ? Boolean.valueOf(
                toText(args.get(0)).endsWith(toText(args.get(1))))
                : PURE_MISSING;
        }
        if ("index_of".equals(name) || "find_text".equals(name)) {
            return argc == 2 ? Double.valueOf(
                toText(args.get(0)).indexOf(toText(args.get(1))))
                : PURE_MISSING;
        }
        if ("last_index_of".equals(name)) {
            return argc == 2 ? Double.valueOf(
                toText(args.get(0)).lastIndexOf(toText(args.get(1))))
                : PURE_MISSING;
        }
        if ("remove_prefix".equals(name)) {
            if (argc != 2) {
                return PURE_MISSING;
            }
            String a = toText(args.get(0));
            String b = toText(args.get(1));
            return !b.isEmpty() && a.startsWith(b)
                ? a.substring(b.length()) : a;
        }
        if ("remove_suffix".equals(name)) {
            if (argc != 2) {
                return PURE_MISSING;
            }
            String a = toText(args.get(0));
            String b = toText(args.get(1));
            return !b.isEmpty() && a.endsWith(b)
                ? a.substring(0, a.length() - b.length()) : a;
        }
        if ("count_text".equals(name)) {
            if (argc != 2) {
                return PURE_MISSING;
            }
            String needle = toText(args.get(1));
            if (needle.isEmpty()) {
                throw new SabaError("count_text の2番目が空です。");
            }
            String haystack = toText(args.get(0));
            int count = 0;
            int at = haystack.indexOf(needle);
            while (at >= 0) {
                count += 1;
                at = haystack.indexOf(needle, at + needle.length());
            }
            return Double.valueOf(count);
        }
        if ("replace".equals(name)) {
            if (argc != 3) {
                return PURE_MISSING;
            }
            String from = toText(args.get(1));
            if (from.isEmpty()) {
                throw new SabaError("replace の2番目が空です。");
            }
            String result = toText(args.get(0))
                .replace(from, toText(args.get(2)));
            if (result.length() > 100000) {
                throw new SabaError("replace の結果が長すぎます。");
            }
            return result;
        }
        if ("split".equals(name)) {
            if (argc != 2) {
                return PURE_MISSING;
            }
            String separator = toText(args.get(1));
            if (separator.isEmpty()) {
                throw new SabaError("split の区切りが空です。");
            }
            String text = toText(args.get(0));
            List<String> out = new ArrayList<String>();
            int from = 0;
            int at = text.indexOf(separator, from);
            while (at >= 0) {
                out.add(text.substring(from, at));
                from = at + separator.length();
                at = text.indexOf(separator, from);
            }
            out.add(text.substring(from));
            if (out.size() > 10000) {
                throw new SabaError("split の結果は10000件までです。");
            }
            return stringList(out);
        }
        if ("substring".equals(name) || "slice_text".equals(name)) {
            if (argc < 2 || argc > 3) {
                return PURE_MISSING;
            }
            String s = toText(args.get(0));
            int start = truncInt(args.get(1));
            int end = argc > 2 ? truncInt(args.get(2)) : s.length();
            if (start < 0) {
                start += s.length();
            }
            if (end < 0) {
                end += s.length();
            }
            start = Math.min(Math.max(start, 0), s.length());
            end = Math.min(Math.max(end, 0), s.length());
            return end >= start ? s.substring(start, end) : "";
        }
        if ("repeat_text".equals(name)) {
            if (argc != 2) {
                return PURE_MISSING;
            }
            int count = truncInt(args.get(1));
            String s = toText(args.get(0));
            if (count < 0 || count > 10000
                    || (long) s.length() * count > 100000) {
                throw new SabaError(
                    "repeat_text の結果は100000文字までです。");
            }
            StringBuilder b = new StringBuilder();
            for (int i = 0; i < count; i++) {
                b.append(s);
            }
            return b.toString();
        }
        if ("pad_left".equals(name) || "pad_right".equals(name)) {
            if (argc < 2 || argc > 3) {
                return PURE_MISSING;
            }
            int width = truncInt(args.get(1));
            String fill = argc > 2 ? toText(args.get(2)) : " ";
            if (width < 0 || width > 10000 || fill.length() != 1) {
                throw new SabaError(name
                    + " の幅は0〜10000、埋める文字は1文字にしてください。");
            }
            String s = toText(args.get(0));
            StringBuilder pad = new StringBuilder();
            while (pad.length() + s.length() < width) {
                pad.append(fill);
            }
            return "pad_left".equals(name)
                ? pad.toString() + s : s + pad.toString();
        }
        if ("truncate_text".equals(name)) {
            if (argc < 2 || argc > 3) {
                return PURE_MISSING;
            }
            String s = toText(args.get(0));
            int limit = truncInt(args.get(1));
            String suffix = argc > 2 ? toText(args.get(2)) : "…";
            if (s.length() <= limit) {
                return s;
            }
            if (limit <= suffix.length()) {
                return jsSlice(suffix, 0, limit);
            }
            return s.substring(0, limit - suffix.length()) + suffix;
        }
        // 📌 数値の組み込み
        if ("parse_number".equals(name) || "to_number".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            if (args.get(0) instanceof Number) {
                return args.get(0);
            }
            String text = toText(args.get(0)).trim().replace(",", "");
            double value;
            if (text.isEmpty()) {
                value = 0;
            } else {
                try {
                    value = Double.parseDouble(text);
                } catch (NumberFormatException e) {
                    value = Double.NaN;
                }
            }
            if (Double.isNaN(value) || Double.isInfinite(value)) {
                String shown = toText(args.get(0));
                throw new SabaError(name + " で数値にできませんでした: "
                    + shown.substring(0, Math.min(50, shown.length())));
            }
            return Double.valueOf(value == Math.rint(value)
                ? (double) (long) value : value);
        }
        if ("to_text".equals(name) || "to_string".equals(name)) {
            return argc == 1 ? toText(args.get(0)) : PURE_MISSING;
        }
        if ("format_number".equals(name)) {
            if (argc < 1 || argc > 2) {
                return PURE_MISSING;
            }
            int digits = argc > 1 ? truncInt(args.get(1)) : 0;
            if (digits < 0 || digits > 100) {
                throw new SabaError(
                    "format_number の小数桁は0〜100にしてください。");
            }
            java.text.DecimalFormat format = new java.text.DecimalFormat(
                "#,##0", java.text.DecimalFormatSymbols.getInstance(
                    java.util.Locale.US));
            format.setMinimumFractionDigits(digits);
            format.setMaximumFractionDigits(digits);
            format.setRoundingMode(java.math.RoundingMode.HALF_UP);
            return format.format(num(args.get(0)));
        }
        if ("abs_number".equals(name)) {
            return argc == 1 ? Double.valueOf(Math.abs(num(args.get(0))))
                : PURE_MISSING;
        }
        if ("floor_number".equals(name)) {
            return argc == 1
                ? Double.valueOf(Math.floor(num(args.get(0))))
                : PURE_MISSING;
        }
        if ("ceil_number".equals(name)) {
            return argc == 1 ? Double.valueOf(Math.ceil(num(args.get(0))))
                : PURE_MISSING;
        }
        if ("round_number".equals(name)) {
            return argc >= 1 && argc <= 2
                ? Double.valueOf(roundHalf(num(args.get(0)),
                    argc > 1 ? truncInt(args.get(1)) : 0))
                : PURE_MISSING;
        }
        if ("percent".equals(name) || "format_percent".equals(name)) {
            if (argc < 1 || argc > 2) {
                return PURE_MISSING;
            }
            int digits = argc > 1 ? truncInt(args.get(1)) : 1;
            double value = roundHalf(num(args.get(0)) * 100, digits);
            if (digits <= 0) {
                return (long) value + "%";
            }
            return String.format(java.util.Locale.US,
                "%." + digits + "f%%", value);
        }
        if ("clamp_number".equals(name)) {
            return argc == 3 ? Double.valueOf(Math.min(
                Math.max(num(args.get(0)), num(args.get(1))),
                num(args.get(2)))) : PURE_MISSING;
        }
        if ("min_number".equals(name)) {
            return argc == 2 ? Double.valueOf(
                Math.min(num(args.get(0)), num(args.get(1))))
                : PURE_MISSING;
        }
        if ("max_number".equals(name)) {
            return argc == 2 ? Double.valueOf(
                Math.max(num(args.get(0)), num(args.get(1))))
                : PURE_MISSING;
        }
        // 📌 レコードの組み込み
        if ("keys".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            return stringList(new ArrayList<String>(
                requireRecord(args.get(0), name).keySet()));
        }
        if ("values".equals(name) || "dict_values".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            return new ArrayList<Object>(
                requireRecord(args.get(0), name).values());
        }
        if ("entries".equals(name) || "dict_entries".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            List<Object> out = new ArrayList<Object>();
            for (Map.Entry<String, Object> e
                    : requireRecord(args.get(0), name).entrySet()) {
                Map<String, Object> entry =
                    new LinkedHashMap<String, Object>();
                entry.put("key", e.getKey());
                entry.put("value", e.getValue());
                out.add(entry);
            }
            return out;
        }
        if ("dict_get".equals(name) || "get_value".equals(name)) {
            if (argc < 2 || argc > 3) {
                return PURE_MISSING;
            }
            Object value = requireRecord(args.get(0), name)
                .get(toText(args.get(1)));
            return value != null ? value
                : argc > 2 ? args.get(2) : null;
        }
        if ("dict_set".equals(name) || "set_value".equals(name)) {
            if (argc != 3) {
                return PURE_MISSING;
            }
            Map<String, Object> record = requireRecord(args.get(0), name);
            record.put(toText(args.get(1)), args.get(2));
            return record;
        }
        if ("dict_remove".equals(name) || "remove_key".equals(name)
                || "delete_key".equals(name)) {
            if (argc != 2) {
                return PURE_MISSING;
            }
            Object value = requireRecord(args.get(0), name)
                .remove(toText(args.get(1)));
            return value;
        }
        if ("dict_has".equals(name) || "has_key".equals(name)) {
            return argc == 2 ? Boolean.valueOf(
                requireRecord(args.get(0), name)
                    .containsKey(toText(args.get(1)))) : PURE_MISSING;
        }
        if ("dict_merge".equals(name) || "merge_records".equals(name)
                || "merge".equals(name)) {
            if (argc != 2) {
                return PURE_MISSING;
            }
            Map<String, Object> out = new LinkedHashMap<String, Object>(
                requireRecord(args.get(0), name));
            out.putAll(requireRecord(args.get(1), name));
            return out;
        }
        if ("dict_from_entries".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            Map<String, Object> record = new LinkedHashMap<String, Object>();
            for (Object item : requireList(args.get(0), name)) {
                Map<String, Object> entry = obj(item);
                List<Object> pair = asList(item);
                if (entry != null && entry.containsKey("key")) {
                    record.put(toText(entry.get("key")),
                        entry.get("value"));
                } else if (pair != null && pair.size() == 2) {
                    record.put(toText(pair.get(0)), pair.get(1));
                } else {
                    throw new SabaError("dict_from_entries には key と"
                        + " value を持つレコードのリストが必要です。");
                }
            }
            return record;
        }
        // 📌 リストの組み込み
        if ("range".equals(name)) {
            if (argc < 1 || argc > 3) {
                return PURE_MISSING;
            }
            int start;
            int end;
            int step;
            if (argc == 1) {
                start = 0;
                end = truncInt(args.get(0));
                step = 1;
            } else if (argc == 2) {
                start = truncInt(args.get(0));
                end = truncInt(args.get(1));
                step = 1;
            } else {
                start = truncInt(args.get(0));
                end = truncInt(args.get(1));
                step = truncInt(args.get(2));
            }
            if (step == 0) {
                throw new SabaError("range の刻みは0にできません。");
            }
            List<Object> out = new ArrayList<Object>();
            for (long i = start; step > 0 ? i < end : i > end;
                    i += step) {
                out.add(Double.valueOf(i));
                if (out.size() > 10000) {
                    throw new SabaError("range は10000件までです。");
                }
            }
            return out;
        }
        if ("enumerate".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            List<Object> items = requireList(args.get(0), name);
            List<Object> out = new ArrayList<Object>();
            for (int i = 0; i < items.size(); i++) {
                Map<String, Object> entry =
                    new LinkedHashMap<String, Object>();
                entry.put("index", Double.valueOf(i));
                entry.put("value", items.get(i));
                out.add(entry);
            }
            return out;
        }
        if ("sort_list".equals(name) || "sorted_list".equals(name)) {
            if (argc < 1 || argc > 2) {
                return PURE_MISSING;
            }
            List<Object> items = new ArrayList<Object>(
                requireList(args.get(0), name));
            items.sort((a, b) -> {
                if (a instanceof Number && b instanceof Number) {
                    return Double.compare(num(a), num(b));
                }
                if (a instanceof String && b instanceof String) {
                    return ((String) a).compareTo((String) b);
                }
                if (a instanceof Boolean && b instanceof Boolean) {
                    return Boolean.compare((Boolean) a, (Boolean) b);
                }
                return toText(a).compareTo(toText(b));
            });
            if (argc > 1 && truthy(args.get(1))) {
                java.util.Collections.reverse(items);
            }
            return items;
        }
        if ("reverse_list".equals(name)
                || "reversed_list".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            List<Object> items = new ArrayList<Object>(
                requireList(args.get(0), name));
            java.util.Collections.reverse(items);
            return items;
        }
        if ("unique_list".equals(name) || "unique".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            List<Object> out = new ArrayList<Object>();
            Set<String> seen = new LinkedHashSet<String>();
            for (Object item : requireList(args.get(0), name)) {
                if (seen.add(Json.write(item))) {
                    out.add(item);
                }
            }
            return out;
        }
        if ("join".equals(name)) {
            if (argc < 1 || argc > 2) {
                return PURE_MISSING;
            }
            String separator = argc > 1 ? toText(args.get(1)) : "、";
            StringBuilder b = new StringBuilder();
            boolean first = true;
            for (Object item : requireList(args.get(0), name)) {
                if (!first) {
                    b.append(separator);
                }
                first = false;
                b.append(toText(item));
            }
            return b.toString();
        }
        if ("first".equals(name) || "last".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            List<Object> items = requireList(args.get(0), name);
            if (items.isEmpty()) {
                return null;
            }
            return "first".equals(name)
                ? items.get(0) : items.get(items.size() - 1);
        }
        if ("sum".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            double total = 0;
            for (Object item : requireList(args.get(0), name)) {
                total += num(item);
            }
            return Double.valueOf(total == Math.rint(total)
                ? (double) (long) total : total);
        }
        // 📌 日時の組み込み
        if ("now".equals(name) || "now_text".equals(name)
                || "today".equals(name) || "current_time".equals(name)) {
            if (argc > 1) {
                return PURE_MISSING;
            }
            Map<String, Object> record = datetimeRecord(Instant.now(),
                argc > 0 ? toText(args.get(0)) : "Asia/Tokyo");
            if ("now".equals(name)) {
                return record;
            }
            if ("now_text".equals(name)) {
                return record.get("iso");
            }
            return "today".equals(name)
                ? record.get("date") : record.get("time");
        }
        if ("timestamp".equals(name)) {
            if (argc == 0) {
                return Double.valueOf(
                    Math.floorDiv(System.currentTimeMillis(), 1000L));
            }
            return argc == 1 ? Double.valueOf(Math.floorDiv(
                parseMoment(args.get(0), "Asia/Tokyo").toEpochMilli(),
                1000L)) : PURE_MISSING;
        }
        if ("date_parts".equals(name)
                || "parse_datetime".equals(name)) {
            if (argc < 1 || argc > 2) {
                return PURE_MISSING;
            }
            String zone = argc > 1 ? toText(args.get(1)) : "Asia/Tokyo";
            return datetimeRecord(parseMoment(args.get(0), zone), zone);
        }
        if ("format_datetime".equals(name)) {
            if (argc < 2 || argc > 3) {
                return PURE_MISSING;
            }
            String zone = argc > 2 ? toText(args.get(2)) : "Asia/Tokyo";
            Map<String, Object> record =
                datetimeRecord(parseMoment(args.get(0), zone), zone);
            return toText(args.get(1))
                .replace("%Y", toText(record.get("year")))
                .replace("%y", pad2(truncInt(record.get("year")) % 100))
                .replace("%m", pad2(truncInt(record.get("month"))))
                .replace("%d", pad2(truncInt(record.get("day"))))
                .replace("%H", pad2(truncInt(record.get("hour"))))
                .replace("%M", pad2(truncInt(record.get("minute"))))
                .replace("%S", pad2(truncInt(record.get("second"))))
                .replace("%%", "%");
        }
        if ("add_seconds".equals(name) || "add_minutes".equals(name)
                || "add_hours".equals(name) || "add_days".equals(name)) {
            if (argc < 2 || argc > 3) {
                return PURE_MISSING;
            }
            long factor = "add_seconds".equals(name) ? 1
                : "add_minutes".equals(name) ? 60
                : "add_hours".equals(name) ? 3600 : 86400;
            String zone = argc > 2 ? toText(args.get(2)) : "Asia/Tokyo";
            Instant shifted = parseMoment(args.get(0), zone)
                .plusMillis((long) (num(args.get(1)) * factor * 1000));
            return datetimeRecord(shifted, zone).get("iso");
        }
        if ("seconds_between".equals(name)
                || "minutes_between".equals(name)
                || "hours_between".equals(name)
                || "days_between".equals(name)
                || "is_before".equals(name) || "is_after".equals(name)) {
            if (argc != 2) {
                return PURE_MISSING;
            }
            Instant first = parseMoment(args.get(0), "Asia/Tokyo");
            Instant second = parseMoment(args.get(1), "Asia/Tokyo");
            if ("is_before".equals(name)) {
                return Boolean.valueOf(first.isBefore(second));
            }
            if ("is_after".equals(name)) {
                return Boolean.valueOf(first.isAfter(second));
            }
            long factor = "seconds_between".equals(name) ? 1
                : "minutes_between".equals(name) ? 60
                : "hours_between".equals(name) ? 3600 : 86400;
            double value = (second.toEpochMilli()
                - first.toEpochMilli()) / 1000.0 / factor;
            return Double.valueOf(value == Math.rint(value)
                ? (double) (long) value : value);
        }
        if ("weekday".equals(name) || "weekday_name".equals(name)
                || "is_today".equals(name)) {
            if (argc < 1 || argc > 2) {
                return PURE_MISSING;
            }
            String zone = argc > 1 ? toText(args.get(1)) : "Asia/Tokyo";
            Map<String, Object> record =
                datetimeRecord(parseMoment(args.get(0), zone), zone);
            if ("weekday".equals(name)) {
                return record.get("weekday");
            }
            if ("weekday_name".equals(name)) {
                return record.get("weekday_name");
            }
            return Boolean.valueOf(record.get("date").equals(
                datetimeRecord(Instant.now(), zone).get("date")));
        }
        if ("time_until".equals(name)) {
            return argc == 1 ? Double.valueOf((long) (
                (parseMoment(args.get(0), "Asia/Tokyo").toEpochMilli()
                    - System.currentTimeMillis()) / 1000.0))
                : PURE_MISSING;
        }
        if ("duration_text".equals(name)) {
            if (argc != 1) {
                return PURE_MISSING;
            }
            long seconds = (long) num(args.get(0));
            String sign = seconds < 0 ? "-" : "";
            long rest = Math.abs(seconds);
            long days = rest / 86400;
            rest %= 86400;
            long hours = rest / 3600;
            rest %= 3600;
            long minutes = rest / 60;
            long secs = rest % 60;
            StringBuilder b = new StringBuilder(sign);
            if (days > 0) {
                b.append(days).append("日");
            }
            if (hours > 0) {
                b.append(hours).append("時間");
            }
            if (minutes > 0) {
                b.append(minutes).append("分");
            }
            if (secs > 0 || b.length() == sign.length()) {
                b.append(secs).append("秒");
            }
            return b.toString();
        }
        return PURE_MISSING;
    }

    private static String pad2(int value) {
        return value < 10 ? "0" + value : Integer.toString(value);
    }

    // 💡 日時レコード（Python版・Node.js版と同じ項目とキー順）
    static Map<String, Object> datetimeRecord(Instant moment,
            String zone) {
        ZoneId zoneId;
        try {
            zoneId = ZoneId.of(zone);
        } catch (RuntimeException e) {
            throw new SabaError(
                "タイムゾーン " + zone + " を読み取れませんでした。");
        }
        ZonedDateTime local = moment.atZone(zoneId);
        String[] weekdayNames = {"monday", "tuesday", "wednesday",
            "thursday", "friday", "saturday", "sunday"};
        int weekday = local.getDayOfWeek().getValue();
        String date = String.format(java.util.Locale.ROOT,
            "%04d-%02d-%02d", local.getYear(), local.getMonthValue(),
            local.getDayOfMonth());
        String time = String.format(java.util.Locale.ROOT,
            "%02d:%02d:%02d", local.getHour(), local.getMinute(),
            local.getSecond());
        ZoneOffset offset = local.getOffset();
        int offsetMinutes = offset.getTotalSeconds() / 60;
        String offsetText = String.format(java.util.Locale.ROOT,
            "%s%02d:%02d", offsetMinutes < 0 ? "-" : "+",
            Math.abs(offsetMinutes) / 60, Math.abs(offsetMinutes) % 60);
        Map<String, Object> record = new LinkedHashMap<String, Object>();
        record.put("iso", date + "T" + time + offsetText);
        record.put("date", date);
        record.put("time", time);
        record.put("year", Double.valueOf(local.getYear()));
        record.put("month", Double.valueOf(local.getMonthValue()));
        record.put("day", Double.valueOf(local.getDayOfMonth()));
        record.put("hour", Double.valueOf(local.getHour()));
        record.put("minute", Double.valueOf(local.getMinute()));
        record.put("second", Double.valueOf(local.getSecond()));
        record.put("weekday", Double.valueOf(weekday));
        record.put("weekday_name", weekdayNames[weekday - 1]);
        record.put("timestamp",
            Double.valueOf(Math.floorDiv(moment.toEpochMilli(), 1000L)));
        record.put("timezone", zone);
        return record;
    }

    // 💡 日時文字列・epoch秒・レコードをInstantへ（Node.js版に合わせる）
    static Instant parseMoment(Object value, String zone) {
        Object current = value;
        Map<String, Object> record = obj(current);
        if (record != null) {
            if (record.get("timestamp") != null) {
                current = record.get("timestamp");
            } else if (record.get("iso") != null) {
                current = record.get("iso");
            } else if (record.get("date") != null) {
                current = record.get("date");
            }
        }
        if (current instanceof Number) {
            return Instant.ofEpochMilli(
                (long) (((Number) current).doubleValue() * 1000));
        }
        String text = toText(current).trim();
        try {
            if (text.matches("\\d{4}-\\d{2}-\\d{2}")) {
                return LocalDate.parse(text).atStartOfDay(
                    ZoneOffset.ofHours(9)).toInstant();
            }
            try {
                return OffsetDateTime.parse(text).toInstant();
            } catch (RuntimeException ignored) {
                // 💡 オフセットなしは下のローカル日時として読む
            }
            try {
                return Instant.parse(text);
            } catch (RuntimeException ignored) {
                // 💡 Z付きでなければ下へ進む
            }
            String normalized = text.replace(' ', 'T');
            return LocalDateTime.parse(normalized)
                .atZone(ZoneId.systemDefault()).toInstant();
        } catch (RuntimeException e) {
            String shown = text.substring(
                0, Math.min(60, text.length()));
            throw new SabaError(
                "日時 " + shown + " を読み取れませんでした。");
        }
    }

    // 📌 実接続用の入口
    // 💡 命令数上限は1回の呼び出しごとに数える。dry-runは全体を通して数える
    void beginInvocation() {
        steps = 0;
        actions.clear();
    }

    List<Object> drainActions() {
        List<Object> out = new ArrayList<Object>(actions);
        actions.clear();
        return out;
    }

    // 📌 ハンドラ・コマンド等の入口
    void runHandler(String event, Map<String, Object> context,
            String targetId) {
        for (Object hValue : list(ir, "handlers")) {
            Map<String, Object> h = obj(hValue);
            if (h == null || !event.equals(str(h, "event"))) {
                continue;
            }
            if (targetId != null
                    && !targetId.equals(str(h, "target_id"))) {
                continue;
            }
            runBody(list(h, "body"), scope(context));
        }
        saveStore();
    }

    void runCommand(String name, Map<String, Object> options,
            Map<String, Object> context) {
        List<String> names = new ArrayList<String>();
        for (Object cmdValue : list(ir, "commands")) {
            Map<String, Object> cmd = obj(cmdValue);
            if (cmd == null) {
                continue;
            }
            List<String> path = new ArrayList<String>();
            for (Object p : list(cmd, "path")) {
                path.add(toText(p));
            }
            if (path.isEmpty()) {
                path.add(str(cmd, "name"));
            }
            String qualified = String.join(" ", path);
            names.add(qualified);
            if (!qualified.equals(name) && !str(cmd, "name").equals(name)) {
                continue;
            }
            Map<String, Object> scope = scope(context);
            applyOptions(cmd, options, scope);
            runBody(list(cmd, "body"), scope);
            saveStore();
            return;
        }
        throw new SabaError(
            "コマンドがありません: " + name + "。" + suggestion(name, names));
    }

    private void applyOptions(Map<String, Object> cmd,
            Map<String, Object> options, Map<String, Object> scope) {
        for (Object oValue : list(cmd, "options")) {
            Map<String, Object> o = obj(oValue);
            if (o == null) {
                continue;
            }
            if (options.containsKey(str(o, "name"))) {
                scope.put(str(o, "name"), options.get(str(o, "name")));
            } else if (Boolean.TRUE.equals(o.get("has_default"))) {
                scope.put(str(o, "name"), cloneValue(o.get("default")));
            }
        }
    }

    void runContextMenu(String name, String kind,
            Map<String, Object> context) {
        List<String> names = new ArrayList<String>();
        for (Object cmdValue : list(ir, "context_menus")) {
            Map<String, Object> cmd = obj(cmdValue);
            if (cmd == null) {
                continue;
            }
            names.add(str(cmd, "name"));
            if (!str(cmd, "name").equals(name)
                    || (kind != null && !kind.isEmpty()
                        && !str(cmd, "kind").equals(kind))) {
                continue;
            }
            runBody(list(cmd, "body"), scope(context));
            saveStore();
            return;
        }
        throw new SabaError("コンテキストメニューがありません: " + name
            + "。" + suggestion(name, names));
    }

    void runPrefixCommand(String name, Map<String, Object> options,
            Map<String, Object> context) {
        List<String> names = new ArrayList<String>();
        for (Object cmdValue : list(ir, "prefix_commands")) {
            Map<String, Object> cmd = obj(cmdValue);
            if (cmd == null) {
                continue;
            }
            names.add(str(cmd, "name"));
            boolean matched = str(cmd, "name").equals(name);
            for (Object alias : list(cmd, "aliases")) {
                names.add(toText(alias));
                if (toText(alias).equals(name)) {
                    matched = true;
                }
            }
            if (!matched) {
                continue;
            }
            Map<String, Object> scope = scope(context);
            applyOptions(cmd, options, scope);
            runBody(list(cmd, "body"), scope);
            saveStore();
            return;
        }
        throw new SabaError("プレフィックスコマンドがありません: " + name
            + "。" + suggestion(name, names));
    }

    void runSchedule(String name, Map<String, Object> context) {
        List<String> names = new ArrayList<String>();
        for (Object scValue : list(ir, "schedules")) {
            Map<String, Object> sc = obj(scValue);
            if (sc == null) {
                continue;
            }
            names.add(str(sc, "name"));
            if (!str(sc, "name").equals(name)) {
                continue;
            }
            runBody(list(sc, "body"), scope(context));
            saveStore();
            return;
        }
        throw new SabaError(
            "scheduleがありません: " + name + "。" + suggestion(name, names));
    }

    void runReminder(String name, List<Object> args,
            Map<String, Object> context) {
        List<String> names = new ArrayList<String>();
        for (Object declValue : list(ir, "reminders")) {
            Map<String, Object> decl = obj(declValue);
            if (decl == null) {
                continue;
            }
            names.add(str(decl, "name"));
            if (!str(decl, "name").equals(name)) {
                continue;
            }
            Map<String, Object> scope = scope(context);
            List<Object> params = list(decl, "params");
            for (int i = 0; i < params.size(); i++) {
                scope.put(toText(params.get(i)),
                    i < args.size() ? args.get(i) : null);
            }
            runBody(list(decl, "body"), scope);
            saveStore();
            return;
        }
        throw new SabaError(
            "reminderがありません: " + name + "。" + suggestion(name, names));
    }

    // 📌 自前のJSON読み書き（外部依存なし）
    static class Json {
        private final String text;
        private int pos = 0;
        private int depth = 0;

        private Json(String text) {
            this.text = text;
        }

        static Object parse(String text) {
            Json parser = new Json(text);
            parser.skipWhitespace();
            Object value = parser.parseValue();
            parser.skipWhitespace();
            if (parser.pos != parser.text.length()) {
                throw parser.error();
            }
            return value;
        }

        private SabaError error() {
            return new SabaError(
                "中間表現を読めません（" + (pos + 1) + "文字目）。");
        }

        private void skipWhitespace() {
            while (pos < text.length()) {
                char c = text.charAt(pos);
                if (c == ' ' || c == '\t' || c == '\n' || c == '\r') {
                    pos += 1;
                } else {
                    break;
                }
            }
        }

        private char peek() {
            if (pos >= text.length()) {
                throw error();
            }
            return text.charAt(pos);
        }

        private Object parseValue() {
            depth += 1;
            if (depth > 512) {
                throw new SabaError("中間表現の入れ子が深すぎます。");
            }
            try {
                char c = peek();
                if (c == '{') {
                    return parseObject();
                }
                if (c == '[') {
                    return parseArray();
                }
                if (c == '"') {
                    return parseString();
                }
                if (c == 't') {
                    expect("true");
                    return Boolean.TRUE;
                }
                if (c == 'f') {
                    expect("false");
                    return Boolean.FALSE;
                }
                if (c == 'n') {
                    expect("null");
                    return null;
                }
                return parseNumber();
            } finally {
                depth -= 1;
            }
        }

        private void expect(String literal) {
            if (!text.startsWith(literal, pos)) {
                throw error();
            }
            pos += literal.length();
        }

        private Map<String, Object> parseObject() {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            pos += 1;
            skipWhitespace();
            if (peek() == '}') {
                pos += 1;
                return out;
            }
            while (true) {
                skipWhitespace();
                if (peek() != '"') {
                    throw error();
                }
                String key = parseString();
                skipWhitespace();
                if (peek() != ':') {
                    throw error();
                }
                pos += 1;
                skipWhitespace();
                out.put(key, parseValue());
                skipWhitespace();
                char c = peek();
                pos += 1;
                if (c == '}') {
                    return out;
                }
                if (c != ',') {
                    throw error();
                }
            }
        }

        private List<Object> parseArray() {
            List<Object> out = new ArrayList<Object>();
            pos += 1;
            skipWhitespace();
            if (peek() == ']') {
                pos += 1;
                return out;
            }
            while (true) {
                skipWhitespace();
                out.add(parseValue());
                skipWhitespace();
                char c = peek();
                pos += 1;
                if (c == ']') {
                    return out;
                }
                if (c != ',') {
                    throw error();
                }
            }
        }

        private String parseString() {
            StringBuilder b = new StringBuilder();
            pos += 1;
            while (pos < text.length()) {
                char c = text.charAt(pos);
                pos += 1;
                if (c == '"') {
                    return b.toString();
                }
                if (c != '\\') {
                    b.append(c);
                    continue;
                }
                if (pos >= text.length()) {
                    throw error();
                }
                char esc = text.charAt(pos);
                pos += 1;
                if (esc == '"') {
                    b.append('"');
                } else if (esc == '\\') {
                    b.append('\\');
                } else if (esc == '/') {
                    b.append('/');
                } else if (esc == 'b') {
                    b.append('\b');
                } else if (esc == 'f') {
                    b.append('\f');
                } else if (esc == 'n') {
                    b.append('\n');
                } else if (esc == 'r') {
                    b.append('\r');
                } else if (esc == 't') {
                    b.append('\t');
                } else if (esc == 'u') {
                    if (pos + 4 > text.length()) {
                        throw error();
                    }
                    try {
                        b.append((char) Integer.parseInt(
                            text.substring(pos, pos + 4), 16));
                    } catch (NumberFormatException e) {
                        throw error();
                    }
                    pos += 4;
                } else {
                    throw error();
                }
            }
            throw error();
        }

        private Double parseNumber() {
            int start = pos;
            if (pos < text.length() && text.charAt(pos) == '-') {
                pos += 1;
            }
            while (pos < text.length()) {
                char c = text.charAt(pos);
                if ((c >= '0' && c <= '9') || c == '.' || c == 'e'
                        || c == 'E' || c == '+' || c == '-') {
                    pos += 1;
                } else {
                    break;
                }
            }
            if (start == pos) {
                throw error();
            }
            try {
                return Double.valueOf(text.substring(start, pos));
            } catch (NumberFormatException e) {
                throw error();
            }
        }

        static String write(Object value) {
            StringBuilder b = new StringBuilder();
            writeValue(b, value);
            return b.toString();
        }

        private static void writeValue(StringBuilder b, Object value) {
            if (value == null) {
                b.append("null");
            } else if (value instanceof Boolean) {
                b.append(((Boolean) value).booleanValue()
                    ? "true" : "false");
            } else if (value instanceof Number) {
                double d = ((Number) value).doubleValue();
                if (Double.isNaN(d) || Double.isInfinite(d)) {
                    b.append("null");
                } else if (d == Math.rint(d) && Math.abs(d) < 1e15) {
                    b.append(Long.toString((long) d));
                } else {
                    b.append(Double.toString(d));
                }
            } else if (value instanceof String) {
                writeString(b, (String) value);
            } else if (value instanceof List) {
                b.append('[');
                boolean first = true;
                for (Object item : (List<?>) value) {
                    if (!first) {
                        b.append(',');
                    }
                    first = false;
                    writeValue(b, item);
                }
                b.append(']');
            } else if (value instanceof Map) {
                b.append('{');
                boolean first = true;
                for (Map.Entry<?, ?> e : ((Map<?, ?>) value).entrySet()) {
                    if (!first) {
                        b.append(',');
                    }
                    first = false;
                    writeString(b, toText(e.getKey()));
                    b.append(':');
                    writeValue(b, e.getValue());
                }
                b.append('}');
            } else {
                writeString(b, toText(value));
            }
        }

        private static void writeString(StringBuilder b, String s) {
            b.append('"');
            for (int i = 0; i < s.length(); i++) {
                char c = s.charAt(i);
                if (c == '"') {
                    b.append("\\\"");
                } else if (c == '\\') {
                    b.append("\\\\");
                } else if (c == '\b') {
                    b.append("\\b");
                } else if (c == '\f') {
                    b.append("\\f");
                } else if (c == '\n') {
                    b.append("\\n");
                } else if (c == '\r') {
                    b.append("\\r");
                } else if (c == '\t') {
                    b.append("\\t");
                } else if (c < 0x20) {
                    b.append(String.format("\\u%04x", (int) c));
                } else {
                    b.append(c);
                }
            }
            b.append('"');
        }
    }

    // 📌 Discord実接続（JDK標準ライブラリのみ）
    // 💡 JDA等の外部依存は使わず、java.net.httpのHttpClientとWebSocketで
    // 💡 GatewayとREST APIへ接続する。接続先はDiscordの固定ホストだけに限る。
    // 💡 トークンはこのランタイムだけが保持し、プログラムからは見えない。
    // 💡 VMの実行とREST送信は単一スレッドへ寄せ、storeと命令数上限を守る
    static class DiscordRuntime implements WebSocket.Listener {
        private static final String API_BASE =
            "https://discord.com/api/v10";
        private final SabaVm vm;
        private final String token;
        private final HttpClient http = HttpClient.newBuilder()
            .connectTimeout(Duration.ofSeconds(20)).build();
        private final ScheduledExecutorService scheduler =
            Executors.newScheduledThreadPool(2);
        private final java.util.concurrent.ExecutorService events =
            Executors.newSingleThreadExecutor();
        private final Object sendLock = new Object();
        private final Set<String> guildIds =
            ConcurrentHashMap.newKeySet();
        private final Map<String, ScheduledFuture<?>> reminderTasks =
            new ConcurrentHashMap<String, ScheduledFuture<?>>();
        private final Map<String, EventContext> reminderContexts =
            new ConcurrentHashMap<String, EventContext>();
        private final Map<String, String> componentOwners =
            new ConcurrentHashMap<String, String>();
        // 💡 制限判定用: クールダウン・ロール表・Botロール
        private final Map<String, List<Long>> cooldowns =
            new ConcurrentHashMap<String, List<Long>>();
        private final Map<String, Map<String, Long>> guildRoles =
            new ConcurrentHashMap<String, Map<String, Long>>();
        private final Map<String, List<String>> botRoles =
            new ConcurrentHashMap<String, List<String>>();
        private final Set<Map<String, Object>> restrictedCommands =
            Collections.newSetFromMap(
                new IdentityHashMap<Map<String, Object>, Boolean>());
        private final long startedAt = System.currentTimeMillis();
        private final java.util.concurrent.CountDownLatch done =
            new java.util.concurrent.CountDownLatch(1);
        private volatile WebSocket socket;
        private volatile String sessionId;
        private volatile String resumeUrl;
        private volatile Long sequence;
        private volatile String appId;
        private volatile String botUserId;
        private volatile boolean readyOnce;
        private volatile boolean shuttingDown;
        private volatile String fatalError;
        private volatile long pingMs;
        private volatile long heartbeatSentAt;
        private volatile boolean heartbeatAcked = true;
        private ScheduledFuture<?> heartbeatTask;
        private int reconnectAttempts;
        private final java.util.concurrent.atomic.AtomicBoolean
            reconnectPending =
                new java.util.concurrent.atomic.AtomicBoolean();
        private final StringBuilder partialText = new StringBuilder();

        DiscordRuntime(SabaVm vm, String token) {
            this.vm = vm;
            this.token = token;
            // 💡 制限なしコマンドの高速経路用に起動時へ事前計算する
            for (String key : Arrays.asList("commands",
                    "context_menus", "prefix_commands")) {
                for (Object value : list(vm.ir, key)) {
                    Map<String, Object> cmd = obj(value);
                    if (cmd != null && isRestricted(cmd)) {
                        restrictedCommands.add(cmd);
                    }
                }
            }
        }

        // 📌 イベントの文脈（チャンネル・ギルド・実行者）
        static class EventContext {
            String guildId;
            String channelId;
            String userId;
            String messageId;
            Map<String, Object> context;
        }

        // 📌 制限判定の入力（実行者と文脈）
        static class ActorContext {
            String userId = "";
            String guildId = "";
            String channelId = "";
            String context = "bot_dm";
            boolean installUser;
            Long permissions;
            List<String> memberRoleIds = new ArrayList<String>();
            Long botPermissions;
            boolean botPermissionsInvalid;
        }

        // 📌 登録計画（全体用とサーバー限定用）
        static class RegistrationPlan {
            final List<Object> global = new ArrayList<Object>();
            final Map<String, List<Object>> guilds =
                new LinkedHashMap<String, List<Object>>();
        }

        // 📌 interactionの応答状態
        static class InteractionState {
            String id;
            String token;
            String channelId;
            String guildId;
            String userId;
            String messageId;
            List<Object> messageComponents;
            boolean component;
            boolean responded;
            boolean deferred;
            boolean deferredUpdate;
            boolean originalEdited;
        }

        void run() {
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                shuttingDown = true;
                synchronized (vm) {
                    vm.saveStore();
                }
                WebSocket ws = socket;
                if (ws != null) {
                    ws.sendClose(WebSocket.NORMAL_CLOSURE, "")
                        .exceptionally(e -> null);
                }
            }));
            connect(false);
            try {
                done.await();
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
                throw new SabaError("Discord接続を中断しました。");
            } finally {
                scheduler.shutdownNow();
                events.shutdownNow();
            }
            if (fatalError != null) {
                throw new SabaError(fatalError);
            }
        }

        private void log(String text) {
            writeLine(false, text);
        }

        private void logError(String text) {
            writeLine(true, text);
        }

        // 📌 REST API（接続先はdiscord.com固定）
        private Object rest(String method, String path, Object body) {
            for (int attempt = 0; attempt < 4; attempt++) {
                HttpRequest.Builder builder = HttpRequest.newBuilder()
                    .uri(URI.create(API_BASE + path))
                    .timeout(Duration.ofSeconds(30))
                    .header("Authorization", "Bot " + token)
                    .header("User-Agent",
                        "DiscordBot (sabalang-java, 1.0)");
                if (body != null) {
                    builder.header("Content-Type", "application/json")
                        .method(method, HttpRequest.BodyPublishers
                            .ofString(Json.write(body),
                                StandardCharsets.UTF_8));
                } else {
                    builder.method(method,
                        HttpRequest.BodyPublishers.noBody());
                }
                HttpResponse<String> response;
                try {
                    response = http.send(builder.build(),
                        HttpResponse.BodyHandlers.ofString(
                            StandardCharsets.UTF_8));
                } catch (IOException e) {
                    throw new SabaError("Discord APIへ接続できません: "
                        + e.getMessage());
                } catch (InterruptedException e) {
                    Thread.currentThread().interrupt();
                    throw new SabaError("Discord APIの呼び出しを"
                        + "中断しました。");
                }
                int status = response.statusCode();
                String text = response.body() == null
                    ? "" : response.body();
                if (status == 429 && attempt < 3) {
                    double waitSeconds = 1;
                    Map<String, Object> parsed = null;
                    try {
                        parsed = obj(Json.parse(text));
                    } catch (RuntimeException ignored) {
                        // 💡 読めない場合は既定の待ち時間を使う
                    }
                    if (parsed != null
                            && parsed.get("retry_after") != null) {
                        waitSeconds = asFloat(parsed.get("retry_after"));
                    }
                    try {
                        Thread.sleep((long) Math.min(
                            Math.max(waitSeconds, 0.1), 60) * 1000L);
                    } catch (InterruptedException e) {
                        Thread.currentThread().interrupt();
                        throw new SabaError("Discord APIの呼び出しを"
                            + "中断しました。");
                    }
                    continue;
                }
                if (status < 200 || status >= 300) {
                    String message = "";
                    try {
                        Map<String, Object> parsed = obj(Json.parse(text));
                        if (parsed != null) {
                            message = toText(parsed.get("message"));
                        }
                    } catch (RuntimeException ignored) {
                        // 💡 エラー本文がJSONでない場合は状態だけ出す
                    }
                    throw new SabaError("Discord APIエラー（HTTP "
                        + status + "）"
                        + (message.isEmpty() ? "" : ": " + message));
                }
                if (text.trim().isEmpty()) {
                    return null;
                }
                try {
                    return Json.parse(text);
                } catch (RuntimeException e) {
                    throw new SabaError(
                        "Discord APIの応答を読めませんでした。");
                }
            }
            throw new SabaError("Discord APIのレート制限が続いています。"
                + "少し待ってから再実行してください。");
        }

        private Object restQuiet(String method, String path,
                Object body) {
            try {
                return rest(method, path, body);
            } catch (SabaError e) {
                logError("エラー: " + e.getMessage());
                return null;
            }
        }

        private static String segment(String value) {
            try {
                return URLEncoder.encode(value, "UTF-8")
                    .replace("+", "%20");
            } catch (IOException e) {
                return value;
            }
        }

        private static boolean isSnowflake(String value) {
            return value != null && value.matches("\\d{5,25}");
        }

        // 📌 Gateway接続
        private boolean isDiscordHost(String url) {
            try {
                URI uri = URI.create(url);
                String host = uri.getHost();
                return "wss".equals(uri.getScheme()) && host != null
                    && (host.equals("discord.com")
                        || host.endsWith(".discord.com")
                        || host.equals("discord.gg")
                        || host.endsWith(".discord.gg"));
            } catch (RuntimeException e) {
                return false;
            }
        }

        private void connect(boolean resume) {
            reconnectPending.set(false);
            if (shuttingDown) {
                return;
            }
            String url = null;
            if (resume && resumeUrl != null && isDiscordHost(resumeUrl)) {
                url = resumeUrl;
            } else {
                try {
                    Map<String, Object> gateway = obj(
                        rest("GET", "/gateway/bot", null));
                    if (gateway != null) {
                        url = toText(gateway.get("url"));
                    }
                } catch (SabaError e) {
                    if (e.getMessage().contains("HTTP 401")) {
                        fatal("Discordへログインできませんでした。"
                            + "DISCORD_TOKEN が正しいBotトークンか"
                            + "確認してください。");
                        return;
                    }
                    logError("エラー: " + e.getMessage());
                    scheduleReconnect(false);
                    return;
                }
            }
            if (url == null || !isDiscordHost(url)) {
                fatal("Discord Gatewayの接続先を確認できませんでした。");
                return;
            }
            String target = url + (url.contains("?") ? "&" : "?")
                + "v=10&encoding=json";
            http.newWebSocketBuilder()
                .connectTimeout(Duration.ofSeconds(20))
                .buildAsync(URI.create(target), this)
                .thenAccept(ws -> socket = ws)
                .exceptionally(e -> {
                    logError("Discord Gatewayへ接続できませんでした。"
                        + "再接続します。");
                    scheduleReconnect(sessionId != null);
                    return null;
                });
        }

        private void fatal(String message) {
            fatalError = message;
            shuttingDown = true;
            done.countDown();
        }

        private void scheduleReconnect(boolean resume) {
            if (shuttingDown
                    || !reconnectPending.compareAndSet(false, true)) {
                return;
            }
            reconnectAttempts += 1;
            long delay = Math.min(60L,
                1L << Math.min(reconnectAttempts, 6));
            scheduler.schedule(() -> connect(resume && sessionId != null),
                delay, TimeUnit.SECONDS);
        }

        private void sendGateway(Map<String, Object> payload) {
            WebSocket ws = socket;
            if (ws == null) {
                return;
            }
            synchronized (sendLock) {
                ws.sendText(Json.write(payload), true)
                    .exceptionally(e -> null);
            }
        }

        private Map<String, Object> gatewayPayload(int op, Object data) {
            Map<String, Object> payload =
                new LinkedHashMap<String, Object>();
            payload.put("op", Double.valueOf(op));
            payload.put("d", data);
            return payload;
        }

        private int intentsBits() {
            Map<String, Integer> bits =
                new LinkedHashMap<String, Integer>();
            bits.put("guilds", 0);
            bits.put("guild_members", 1);
            bits.put("guild_moderation", 2);
            bits.put("guild_emojis_and_stickers", 3);
            bits.put("guild_integrations", 4);
            bits.put("guild_webhooks", 5);
            bits.put("guild_invites", 6);
            bits.put("guild_voice_states", 7);
            bits.put("guild_presences", 8);
            bits.put("guild_messages", 9);
            bits.put("guild_reactions", 10);
            bits.put("guild_message_reactions", 10);
            bits.put("guild_typing", 11);
            bits.put("guild_message_typing", 11);
            bits.put("direct_messages", 12);
            bits.put("direct_reactions", 13);
            bits.put("direct_message_reactions", 13);
            bits.put("direct_typing", 14);
            bits.put("direct_message_typing", 14);
            bits.put("message_content", 15);
            bits.put("guild_scheduled_events", 16);
            bits.put("auto_moderation_configuration", 20);
            bits.put("auto_moderation_execution", 21);
            bits.put("guild_polls", 24);
            bits.put("guild_message_polls", 24);
            bits.put("direct_polls", 25);
            bits.put("direct_message_polls", 25);
            Map<String, Object> bot = obj(vm.ir.get("bot"));
            int result = 0;
            for (Object name : list(bot, "intents")) {
                Integer bit = bits.get(toText(name));
                if (bit != null) {
                    result |= 1 << bit.intValue();
                }
            }
            return result == 0 ? 1 : result;
        }

        private void identify() {
            Map<String, Object> properties =
                new LinkedHashMap<String, Object>();
            properties.put("os", System.getProperty("os.name", ""));
            properties.put("browser", "sabalang-java");
            properties.put("device", "sabalang-java");
            Map<String, Object> data = new LinkedHashMap<String, Object>();
            data.put("token", token);
            data.put("intents", Double.valueOf(intentsBits()));
            data.put("properties", properties);
            sendGateway(gatewayPayload(2, data));
        }

        private void resumeSession() {
            Map<String, Object> data = new LinkedHashMap<String, Object>();
            data.put("token", token);
            data.put("session_id", sessionId);
            data.put("seq", sequence == null
                ? null : Double.valueOf(sequence.longValue()));
            sendGateway(gatewayPayload(6, data));
        }

        private void sendHeartbeat() {
            heartbeatSentAt = System.currentTimeMillis();
            heartbeatAcked = false;
            sendGateway(gatewayPayload(1, sequence == null
                ? null : Double.valueOf(sequence.longValue())));
        }

        private void startHeartbeat(long intervalMs) {
            stopHeartbeat();
            heartbeatAcked = true;
            heartbeatTask = scheduler.scheduleAtFixedRate(() -> {
                if (!heartbeatAcked) {
                    logError("Discord Gatewayの応答が途切れたため"
                        + "再接続します。");
                    WebSocket ws = socket;
                    if (ws != null) {
                        ws.abort();
                    }
                    return;
                }
                sendHeartbeat();
            }, intervalMs, intervalMs, TimeUnit.MILLISECONDS);
        }

        private void stopHeartbeat() {
            if (heartbeatTask != null) {
                heartbeatTask.cancel(false);
                heartbeatTask = null;
            }
        }

        @Override
        public void onOpen(WebSocket webSocket) {
            socket = webSocket;
            webSocket.request(1);
        }

        @Override
        public CompletionStage<?> onText(WebSocket webSocket,
                CharSequence data, boolean last) {
            partialText.append(data);
            webSocket.request(1);
            if (!last) {
                return CompletableFuture.completedFuture(null);
            }
            String text = partialText.toString();
            partialText.setLength(0);
            Map<String, Object> message;
            try {
                message = obj(Json.parse(text));
            } catch (RuntimeException e) {
                return CompletableFuture.completedFuture(null);
            }
            if (message != null) {
                handleGateway(message);
            }
            return CompletableFuture.completedFuture(null);
        }

        @Override
        public CompletionStage<?> onClose(WebSocket webSocket,
                int statusCode, String reason) {
            if (socket != null && webSocket != socket) {
                return CompletableFuture.completedFuture(null);
            }
            stopHeartbeat();
            socket = null;
            if (shuttingDown) {
                return CompletableFuture.completedFuture(null);
            }
            if (statusCode == 4004) {
                fatal("Discordへログインできませんでした。"
                    + "DISCORD_TOKEN が正しいBotトークンか"
                    + "確認してください。");
            } else if (statusCode == 4013 || statusCode == 4014) {
                fatal("Discordのintentが許可されていません。"
                    + "開発者ポータルで特権intent"
                    + "（guild_members／guild_presences／"
                    + "message_content）の有効化を確認してください。");
            } else if (statusCode == 4010 || statusCode == 4011
                    || statusCode == 4012) {
                fatal("Discord Gatewayの設定に対応していません"
                    + "（コード " + statusCode + "）。");
            } else {
                if (statusCode == 4007 || statusCode == 4009) {
                    sessionId = null;
                    sequence = null;
                }
                logError("Discord Gatewayが切断されました（コード "
                    + statusCode + "）。再接続します。");
                scheduleReconnect(sessionId != null);
            }
            return CompletableFuture.completedFuture(null);
        }

        @Override
        public void onError(WebSocket webSocket, Throwable error) {
            if (socket != null && webSocket != socket) {
                return;
            }
            socket = null;
            stopHeartbeat();
            if (!shuttingDown) {
                logError("Discord Gatewayでエラーが起きました。"
                    + "再接続します。");
                scheduleReconnect(sessionId != null);
            }
        }

        private void handleGateway(Map<String, Object> message) {
            int op = (int) asFloat(message.get("op"));
            if (message.get("s") instanceof Number) {
                sequence = Long.valueOf(
                    ((Number) message.get("s")).longValue());
            }
            Object data = message.get("d");
            if (op == 10) {
                Map<String, Object> hello = obj(data);
                long interval = hello == null ? 41250
                    : (long) asFloat(hello.get("heartbeat_interval"));
                startHeartbeat(Math.max(interval, 1000));
                if (sessionId != null) {
                    resumeSession();
                } else {
                    identify();
                }
            } else if (op == 11) {
                heartbeatAcked = true;
                pingMs = System.currentTimeMillis() - heartbeatSentAt;
            } else if (op == 1) {
                sendHeartbeat();
            } else if (op == 7) {
                WebSocket ws = socket;
                if (ws != null) {
                    ws.sendClose(1000, "reconnect")
                        .exceptionally(e -> null);
                }
            } else if (op == 9) {
                if (!Boolean.TRUE.equals(data)) {
                    sessionId = null;
                    sequence = null;
                }
                WebSocket ws = socket;
                if (ws != null) {
                    ws.sendClose(1000, "invalid session")
                        .exceptionally(e -> null);
                }
            } else if (op == 0) {
                String event = toText(message.get("t"));
                Map<String, Object> payload = obj(data);
                if (payload == null) {
                    return;
                }
                reconnectAttempts = 0;
                if ("READY".equals(event)) {
                    events.execute(() -> onReady(payload));
                } else if ("RESUMED".equals(event)) {
                    log("Discordへ再接続しました。");
                } else if ("GUILD_CREATE".equals(event)) {
                    cacheGuild(payload);
                } else if ("GUILD_DELETE".equals(event)) {
                    if (!Boolean.TRUE.equals(payload.get("unavailable"))) {
                        String guildId = toText(payload.get("id"));
                        guildIds.remove(guildId);
                        guildRoles.remove(guildId);
                        botRoles.remove(guildId);
                    }
                } else if ("GUILD_ROLE_CREATE".equals(event)
                        || "GUILD_ROLE_UPDATE".equals(event)
                        || "GUILD_ROLE_DELETE".equals(event)
                        || "GUILD_MEMBER_UPDATE".equals(event)) {
                    cacheRoleEvent(event, payload);
                } else if ("MESSAGE_CREATE".equals(event)) {
                    events.execute(() -> onMessage(payload));
                } else if ("INTERACTION_CREATE".equals(event)) {
                    events.execute(() -> onInteraction(payload));
                }
            }
        }

        // 📌 文脈の組み立て
        // 💡 受信した埋め込みを送信時と同じ名前の平らなレコードにする
        private Map<String, Object> embedRecord(
                Map<String, Object> embed) {
            Map<String, Object> out =
                new LinkedHashMap<String, Object>();
            Object rawColor = embed == null ? null
                : embed.get("color");
            String color = rawColor instanceof Number
                ? String.format("#%06X",
                    ((Number) rawColor).intValue() & 0xffffff) : "";
            Map<String, Object> footer = embed == null ? null
                : obj(embed.get("footer"));
            Map<String, Object> author = embed == null ? null
                : obj(embed.get("author"));
            Map<String, Object> thumbnail = embed == null ? null
                : obj(embed.get("thumbnail"));
            Map<String, Object> image = embed == null ? null
                : obj(embed.get("image"));
            Map<String, Object> video = embed == null ? null
                : obj(embed.get("video"));
            Map<String, Object> provider = embed == null ? null
                : obj(embed.get("provider"));
            List<Object> fields = new ArrayList<Object>();
            for (Object item : list(embed, "fields")) {
                Map<String, Object> field = obj(item);
                Map<String, Object> entry =
                    new LinkedHashMap<String, Object>();
                entry.put("name", str(field, "name"));
                entry.put("value", str(field, "value"));
                entry.put("inline", Boolean.valueOf(field != null
                    && Boolean.TRUE.equals(field.get("inline"))));
                fields.add(entry);
            }
            out.put("title", str(embed, "title"));
            out.put("description", str(embed, "description"));
            out.put("url", str(embed, "url"));
            out.put("type", str(embed, "type"));
            out.put("color", color);
            out.put("timestamp", str(embed, "timestamp"));
            out.put("footer", str(footer, "text"));
            out.put("footer_icon", str(footer, "icon_url"));
            out.put("author", str(author, "name"));
            out.put("author_url", str(author, "url"));
            out.put("author_icon", str(author, "icon_url"));
            out.put("thumbnail", str(thumbnail, "url"));
            out.put("thumbnail_width", Double.valueOf(
                asFloat(thumbnail == null ? null
                    : thumbnail.get("width"))));
            out.put("thumbnail_height", Double.valueOf(
                asFloat(thumbnail == null ? null
                    : thumbnail.get("height"))));
            out.put("image", str(image, "url"));
            out.put("image_width", Double.valueOf(
                asFloat(image == null ? null : image.get("width"))));
            out.put("image_height", Double.valueOf(
                asFloat(image == null ? null : image.get("height"))));
            out.put("video", str(video, "url"));
            out.put("provider", str(provider, "name"));
            out.put("provider_url", str(provider, "url"));
            out.put("fields", fields);
            out.put("field_count",
                Double.valueOf(fields.size()));
            return out;
        }

        // 💡 メッセージの埋め込み一覧をレコードのリストにする
        private List<Object> embedList(Map<String, Object> message) {
            List<Object> embeds = new ArrayList<Object>();
            for (Object item : list(message, "embeds")) {
                embeds.add(embedRecord(obj(item)));
            }
            return embeds;
        }

        private Map<String, Object> userMap(Map<String, Object> user,
                Map<String, Object> member) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            String id = user == null ? "" : toText(user.get("id"));
            String name = user == null ? "" : toText(user.get("username"));
            String display = member != null
                    && member.get("nick") != null
                ? toText(member.get("nick"))
                : user != null && user.get("global_name") != null
                    ? toText(user.get("global_name")) : name;
            out.put("id", id);
            out.put("name", name);
            out.put("display_name", display);
            out.put("mention", "<@" + id + ">");
            out.put("bot", Boolean.valueOf(user != null
                && Boolean.TRUE.equals(user.get("bot"))));
            out.put("kind", "user");
            if (member != null) {
                out.put("nick", member.get("nick"));
                out.put("roles", member.get("roles") != null
                    ? member.get("roles") : new ArrayList<Object>());
            }
            return out;
        }

        private EventContext baseContext(String guildId, String channelId,
                Map<String, Object> user, Map<String, Object> member) {
            EventContext holder = new EventContext();
            holder.guildId = guildId;
            holder.channelId = channelId;
            holder.userId = user == null ? null : toText(user.get("id"));
            Map<String, Object> context =
                new LinkedHashMap<String, Object>();
            Map<String, Object> bot = new LinkedHashMap<String, Object>();
            bot.put("ping", Double.valueOf(pingMs));
            bot.put("uptime", Double.valueOf(
                (System.currentTimeMillis() - startedAt) / 1000));
            context.put("bot", bot);
            Map<String, Object> guild =
                new LinkedHashMap<String, Object>();
            guild.put("id", guildId == null ? "dm" : guildId);
            guild.put("kind", "guild");
            context.put("guild", guild);
            Map<String, Object> channel =
                new LinkedHashMap<String, Object>();
            channel.put("id", channelId == null ? "" : channelId);
            channel.put("kind", "channel");
            if (channelId != null) {
                channel.put("mention", "<#" + channelId + ">");
            }
            context.put("channel", channel);
            context.put("member", userMap(user, member));
            context.put("author", userMap(user, null));
            holder.context = context;
            return holder;
        }

        private Map<String, Object> entityMap(String kind, String id,
                Map<String, Object> resolved) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            Map<String, Object> users = resolved == null ? null
                : obj(resolved.get("users"));
            Map<String, Object> members = resolved == null ? null
                : obj(resolved.get("members"));
            Map<String, Object> roles = resolved == null ? null
                : obj(resolved.get("roles"));
            Map<String, Object> channels = resolved == null ? null
                : obj(resolved.get("channels"));
            Map<String, Object> attachments = resolved == null ? null
                : obj(resolved.get("attachments"));
            if ("user".equals(kind) || "member".equals(kind)
                    || ("mentionable".equals(kind) && users != null
                        && users.containsKey(id))) {
                Map<String, Object> user = users == null ? null
                    : obj(users.get(id));
                if (user == null) {
                    user = new LinkedHashMap<String, Object>();
                    user.put("id", id);
                }
                return userMap(user, members == null ? null
                    : obj(members.get(id)));
            }
            if ("role".equals(kind) || "mentionable".equals(kind)) {
                Map<String, Object> role = roles == null ? null
                    : obj(roles.get(id));
                out.put("id", id);
                out.put("name", role == null ? "" : toText(role.get("name")));
                out.put("mention", "<@&" + id + ">");
                out.put("kind", "role");
                if (role != null) {
                    out.put("color", role.get("color"));
                }
                return out;
            }
            if ("channel".equals(kind)) {
                Map<String, Object> channel = channels == null ? null
                    : obj(channels.get(id));
                out.put("id", id);
                out.put("name", channel == null
                    ? "" : toText(channel.get("name")));
                out.put("mention", "<#" + id + ">");
                out.put("kind", "channel");
                if (channel != null) {
                    out.put("type", channel.get("type"));
                }
                return out;
            }
            if ("attachment".equals(kind)) {
                Map<String, Object> attachment = attachments == null
                    ? null : obj(attachments.get(id));
                out.put("id", id);
                out.put("kind", "attachment");
                if (attachment != null) {
                    out.put("url", attachment.get("url"));
                    out.put("filename", attachment.get("filename"));
                    out.put("size", attachment.get("size"));
                    out.put("content_type",
                        attachment.get("content_type"));
                }
                return out;
            }
            out.put("id", id);
            out.put("kind", kind);
            return out;
        }

        // 📌 payloadからDiscordのメッセージ形式へ
        private Map<String, Object> emojiObject(Object emoji) {
            if (emoji == null) {
                return null;
            }
            String text = toText(emoji).trim();
            if (text.isEmpty()) {
                return null;
            }
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            Matcher custom = Pattern.compile(
                "<(a?):([^:>]+):(\\d+)>").matcher(text);
            if (custom.matches()) {
                out.put("name", custom.group(2));
                out.put("id", custom.group(3));
                if ("a".equals(custom.group(1))) {
                    out.put("animated", Boolean.TRUE);
                }
            } else if (isSnowflake(text)) {
                out.put("id", text);
            } else {
                out.put("name", text);
            }
            return out;
        }

        private Object colorValue(Object color) {
            if (color instanceof Number) {
                return Double.valueOf(
                    ((Number) color).intValue() & 0xFFFFFF);
            }
            String text = toText(color).trim();
            try {
                if (text.startsWith("#")) {
                    return Double.valueOf(
                        Integer.parseInt(text.substring(1), 16));
                }
                if (!text.isEmpty()) {
                    return Double.valueOf(Integer.parseInt(text));
                }
            } catch (NumberFormatException ignored) {
                // 💡 読めない色は付けない
            }
            return null;
        }

        private Map<String, Object> embedObject(
                Map<String, Object> embed) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            for (String key : new String[] {"title", "description",
                    "url"}) {
                if (embed.get(key) != null
                        && !toText(embed.get(key)).isEmpty()) {
                    out.put(key, toText(embed.get(key)));
                }
            }
            Object color = colorValue(embed.get("color"));
            if (color != null) {
                out.put("color", color);
            }
            if (embed.get("author") != null) {
                Map<String, Object> author =
                    new LinkedHashMap<String, Object>();
                author.put("name", toText(embed.get("author")));
                if (embed.get("author_url") != null) {
                    author.put("url", toText(embed.get("author_url")));
                }
                if (embed.get("author_icon") != null) {
                    author.put("icon_url",
                        toText(embed.get("author_icon")));
                }
                out.put("author", author);
            }
            if (embed.get("thumbnail") != null) {
                Map<String, Object> thumbnail =
                    new LinkedHashMap<String, Object>();
                thumbnail.put("url", toText(embed.get("thumbnail")));
                out.put("thumbnail", thumbnail);
            }
            if (embed.get("image") != null) {
                Map<String, Object> image =
                    new LinkedHashMap<String, Object>();
                image.put("url", toText(embed.get("image")));
                out.put("image", image);
            }
            if (embed.get("footer") != null) {
                Map<String, Object> footer =
                    new LinkedHashMap<String, Object>();
                footer.put("text", toText(embed.get("footer")));
                if (embed.get("footer_icon") != null) {
                    footer.put("icon_url",
                        toText(embed.get("footer_icon")));
                }
                out.put("footer", footer);
            }
            Object timestamp = embed.get("timestamp");
            if (timestamp != null && !Boolean.FALSE.equals(timestamp)
                    && !"".equals(toText(timestamp))) {
                String text = toText(timestamp);
                out.put("timestamp", text.contains("T")
                    ? text : Instant.now().toString());
            }
            List<Object> fields = new ArrayList<Object>();
            for (Object fieldValue : list(embed, "fields")) {
                Map<String, Object> field = obj(fieldValue);
                if (field == null) {
                    continue;
                }
                Map<String, Object> item =
                    new LinkedHashMap<String, Object>();
                item.put("name", toText(field.get("name")));
                item.put("value", toText(field.get("value")));
                item.put("inline",
                    Boolean.TRUE.equals(field.get("inline")));
                fields.add(item);
            }
            if (!fields.isEmpty()) {
                out.put("fields", fields);
            }
            return out;
        }

        private List<Object> componentRows(Map<String, Object> action) {
            List<Object> rows = new ArrayList<Object>();
            List<Object> buttons = list(action, "buttons");
            Map<String, Integer> styles =
                new LinkedHashMap<String, Integer>();
            styles.put("primary", 1);
            styles.put("secondary", 2);
            styles.put("success", 3);
            styles.put("danger", 4);
            styles.put("link", 5);
            for (int i = 0; i < buttons.size(); i += 5) {
                List<Object> rowItems = new ArrayList<Object>();
                for (int j = i; j < Math.min(i + 5, buttons.size());
                        j++) {
                    Map<String, Object> button = obj(buttons.get(j));
                    if (button == null) {
                        continue;
                    }
                    Map<String, Object> item =
                        new LinkedHashMap<String, Object>();
                    item.put("type", Double.valueOf(2));
                    String style = str(button, "style");
                    item.put("style", Double.valueOf(
                        styles.containsKey(style) ? styles.get(style) : 1));
                    String label = toText(button.get("label"));
                    if (!label.isEmpty()) {
                        item.put("label", label);
                    }
                    if ("link".equals(style)
                            && button.get("url") != null) {
                        item.put("url", toText(button.get("url")));
                    } else {
                        item.put("custom_id", str(button, "id"));
                    }
                    Map<String, Object> emoji =
                        emojiObject(button.get("emoji"));
                    if (emoji != null) {
                        item.put("emoji", emoji);
                    }
                    if (Boolean.TRUE.equals(button.get("disabled"))) {
                        item.put("disabled", Boolean.TRUE);
                    }
                    rowItems.add(item);
                }
                if (!rowItems.isEmpty()) {
                    Map<String, Object> row =
                        new LinkedHashMap<String, Object>();
                    row.put("type", Double.valueOf(1));
                    row.put("components", rowItems);
                    rows.add(row);
                }
            }
            Map<String, Integer> selectTypes =
                new LinkedHashMap<String, Integer>();
            selectTypes.put("string", 3);
            selectTypes.put("user", 5);
            selectTypes.put("role", 6);
            selectTypes.put("mentionable", 7);
            selectTypes.put("channel", 8);
            Map<String, Integer> channelTypes =
                new LinkedHashMap<String, Integer>();
            channelTypes.put("text", 0);
            channelTypes.put("dm", 1);
            channelTypes.put("voice", 2);
            channelTypes.put("group", 3);
            channelTypes.put("category", 4);
            channelTypes.put("news", 5);
            channelTypes.put("announcement", 5);
            channelTypes.put("thread", 11);
            channelTypes.put("public_thread", 11);
            channelTypes.put("private_thread", 12);
            channelTypes.put("stage", 13);
            channelTypes.put("forum", 15);
            channelTypes.put("media", 16);
            for (Object selectValue : list(action, "selects")) {
                Map<String, Object> select = obj(selectValue);
                if (select == null) {
                    continue;
                }
                String kind = str(select, "kind");
                Map<String, Object> item =
                    new LinkedHashMap<String, Object>();
                item.put("type", Double.valueOf(selectTypes.containsKey(kind)
                    ? selectTypes.get(kind) : 3));
                item.put("custom_id", str(select, "id"));
                if (select.get("placeholder") != null) {
                    item.put("placeholder",
                        toText(select.get("placeholder")));
                }
                item.put("min_values", select.get("min_values") != null
                    ? select.get("min_values") : Double.valueOf(1));
                item.put("max_values", select.get("max_values") != null
                    ? select.get("max_values") : Double.valueOf(1));
                if (Boolean.TRUE.equals(select.get("disabled"))) {
                    item.put("disabled", Boolean.TRUE);
                }
                if ("string".equals(kind)) {
                    List<Object> options = new ArrayList<Object>();
                    for (Object optionValue : list(select, "options")) {
                        Map<String, Object> option = obj(optionValue);
                        if (option == null) {
                            continue;
                        }
                        Map<String, Object> itemOption =
                            new LinkedHashMap<String, Object>();
                        itemOption.put("label",
                            toText(option.get("label")));
                        itemOption.put("value",
                            toText(option.get("value")));
                        if (option.get("description") != null) {
                            itemOption.put("description",
                                toText(option.get("description")));
                        }
                        Map<String, Object> emoji =
                            emojiObject(option.get("emoji"));
                        if (emoji != null) {
                            itemOption.put("emoji", emoji);
                        }
                        if (Boolean.TRUE.equals(option.get("default"))) {
                            itemOption.put("default", Boolean.TRUE);
                        }
                        options.add(itemOption);
                    }
                    if (options.size() > 25) {
                        options = new ArrayList<Object>(
                            options.subList(0, 25));
                    }
                    item.put("options", options);
                }
                if ("channel".equals(kind)) {
                    List<Object> types = new ArrayList<Object>();
                    for (Object typeValue
                            : list(select, "channel_types")) {
                        Integer type = channelTypes.get(toText(typeValue));
                        if (type != null) {
                            types.add(Double.valueOf(type.intValue()));
                        }
                    }
                    if (!types.isEmpty()) {
                        item.put("channel_types", types);
                    }
                }
                if (!"string".equals(kind)
                        && select.get("default") != null) {
                    List<Object> defaults = new ArrayList<Object>();
                    Object fallback = select.get("default");
                    List<Object> values = asList(fallback);
                    if (values == null) {
                        values = new ArrayList<Object>();
                        values.add(fallback);
                    }
                    for (Object value : values) {
                        Map<String, Object> valueMap = obj(value);
                        String id = valueMap != null
                            ? toText(valueMap.get("id")) : toText(value);
                        if (!isSnowflake(id)) {
                            continue;
                        }
                        Map<String, Object> entry =
                            new LinkedHashMap<String, Object>();
                        entry.put("id", id);
                        entry.put("type", "mentionable".equals(kind)
                            ? "user" : kind);
                        defaults.add(entry);
                    }
                    if (!defaults.isEmpty()) {
                        item.put("default_values", defaults);
                    }
                }
                Map<String, Object> row =
                    new LinkedHashMap<String, Object>();
                row.put("type", Double.valueOf(1));
                List<Object> rowItems = new ArrayList<Object>();
                rowItems.add(item);
                row.put("components", rowItems);
                rows.add(row);
            }
            if (rows.size() > 5) {
                logError("部品の行が5行を超えたため、"
                    + "超えた分を表示しませんでした。");
                return new ArrayList<Object>(rows.subList(0, 5));
            }
            return rows;
        }

        // 💡 flagsへビットを足す（ephemeral等と合成する）
        private void addFlags(Map<String, Object> data, int flags) {
            Object current = data.get("flags");
            int value = current instanceof Number
                ? ((Number) current).intValue() : 0;
            data.put("flags", Double.valueOf(value | flags));
        }

        private Map<String, Object> discordPayload(
                Map<String, Object> action) {
            Map<String, Object> payload = obj(action.get("payload"));
            Map<String, Object> data = new LinkedHashMap<String, Object>();
            String content = toText(action.get("text"));
            List<Object> embeds = list(action, "embeds");
            // 💡 pagesは最初のページを表示する
            List<Object> pages = list(action, "pages");
            if (!pages.isEmpty()) {
                Map<String, Object> first = obj(pages.get(0));
                if (first != null) {
                    if (content.isEmpty()
                            && first.get("content") != null) {
                        content = toText(first.get("content"));
                    }
                    if (embeds.isEmpty()) {
                        embeds = list(first, "embeds");
                    }
                }
            }
            if (payload != null) {
                for (Object mediaValue : list(payload, "media_urls")) {
                    List<Object> pair = asList(mediaValue);
                    if (pair != null && pair.size() >= 2) {
                        String url = toText(pair.get(1));
                        if (!url.isEmpty()) {
                            content = content.isEmpty()
                                ? url : content + "\n" + url;
                        }
                    }
                }
            }
            if (content.length() > 2000) {
                content = content.substring(0, 1999) + "…";
            }
            if (!content.isEmpty()) {
                data.put("content", content);
            }
            List<Object> embedItems = new ArrayList<Object>();
            for (Object embedValue : embeds) {
                Map<String, Object> embed = obj(embedValue);
                if (embed != null) {
                    embedItems.add(embedObject(embed));
                }
            }
            if (embedItems.size() > 10) {
                embedItems = new ArrayList<Object>(
                    embedItems.subList(0, 10));
            }
            if (!embedItems.isEmpty()) {
                data.put("embeds", embedItems);
            }
            List<Object> rows = componentRows(action);
            if (!rows.isEmpty()) {
                data.put("components", rows);
            }
            Map<String, Object> poll = obj(action.get("poll"));
            if (poll != null) {
                Map<String, Object> pollData =
                    new LinkedHashMap<String, Object>();
                Map<String, Object> question =
                    new LinkedHashMap<String, Object>();
                question.put("text", toText(poll.get("question")));
                pollData.put("question", question);
                List<Object> answers = new ArrayList<Object>();
                for (Object answerValue : list(poll, "answers")) {
                    Map<String, Object> answer = obj(answerValue);
                    if (answer == null) {
                        continue;
                    }
                    Map<String, Object> media =
                        new LinkedHashMap<String, Object>();
                    media.put("text", toText(answer.get("text")));
                    Map<String, Object> emoji =
                        emojiObject(answer.get("emoji"));
                    if (emoji != null) {
                        media.put("emoji", emoji);
                    }
                    Map<String, Object> entry =
                        new LinkedHashMap<String, Object>();
                    entry.put("poll_media", media);
                    answers.add(entry);
                }
                if (answers.size() > 10) {
                    answers = new ArrayList<Object>(
                        answers.subList(0, 10));
                }
                pollData.put("answers", answers);
                double hours = poll.get("duration_hours") == null
                    ? 24 : asFloat(poll.get("duration_hours"));
                pollData.put("duration", Double.valueOf(
                    Math.min(Math.max((long) hours, 1), 768)));
                pollData.put("allow_multiselect",
                    Boolean.TRUE.equals(poll.get("multiple")));
                data.put("poll", pollData);
            }
            if (payload != null && payload.get("reference") != null) {
                Object reference = payload.get("reference");
                Map<String, Object> referenceMap = obj(reference);
                String id = referenceMap != null
                    ? toText(referenceMap.get("id")) : toText(reference);
                if (isSnowflake(id)) {
                    Map<String, Object> messageReference =
                        new LinkedHashMap<String, Object>();
                    messageReference.put("message_id", id);
                    messageReference.put("fail_if_not_exists",
                        Boolean.FALSE);
                    data.put("message_reference", messageReference);
                }
            }
            if (payload != null) {
                List<Object> stickerIds = new ArrayList<Object>();
                for (Object stickerValue : list(payload, "stickers")) {
                    Map<String, Object> stickerMap = obj(stickerValue);
                    String id = stickerMap != null
                        ? toText(stickerMap.get("id"))
                        : toText(stickerValue);
                    if (isSnowflake(id) && stickerIds.size() < 3) {
                        stickerIds.add(id);
                    }
                }
                if (!stickerIds.isEmpty()) {
                    data.put("sticker_ids", stickerIds);
                }
            }
            // 🔐 メンションは許可宣言がない限り無効化する
            Map<String, Object> allowed =
                new LinkedHashMap<String, Object>();
            List<Object> parse = new ArrayList<Object>();
            List<Object> allow = payload == null
                ? new ArrayList<Object>() : list(payload, "allow_mentions");
            Set<String> allowSet = new LinkedHashSet<String>();
            for (Object value : allow) {
                allowSet.add(toText(value));
            }
            if (allowSet.contains("everyone")) {
                parse.add("everyone");
            }
            if (allowSet.contains("users")) {
                parse.add("users");
            }
            if (allowSet.contains("roles")) {
                parse.add("roles");
            }
            allowed.put("parse", parse);
            if (allowSet.contains("replied_user")) {
                allowed.put("replied_user", Boolean.TRUE);
            }
            if (payload != null) {
                List<Object> users = new ArrayList<Object>();
                List<Object> roles = new ArrayList<Object>();
                for (Object targetValue : list(payload, "allow_targets")) {
                    Map<String, Object> target = obj(targetValue);
                    String id = target != null
                        ? toText(target.get("id")) : toText(targetValue);
                    if (!isSnowflake(id)) {
                        continue;
                    }
                    if (target != null
                            && "role".equals(str(target, "kind"))) {
                        roles.add(id);
                    } else {
                        users.add(id);
                    }
                }
                if (!users.isEmpty() && !allowSet.contains("users")) {
                    allowed.put("users", users);
                }
                if (!roles.isEmpty() && !allowSet.contains("roles")) {
                    allowed.put("roles", roles);
                }
            }
            data.put("allowed_mentions", allowed);
            // 🔕 silent送信は通知抑制フラグを立てる（編集時は外す）
            if (payload != null
                    && Boolean.TRUE.equals(payload.get("silent"))) {
                addFlags(data, 4096);
            }
            if (!data.containsKey("content")
                    && !data.containsKey("embeds")
                    && !data.containsKey("components")
                    && !data.containsKey("poll")
                    && !data.containsKey("sticker_ids")) {
                data.put("content", "​");
            }
            return data;
        }


        // 📌 コマンド実行制限（安全機構）
        // 🔐 Python版commands.py / env_config.pyと同じ意味論で、
        // 🔐 制限がある場合だけ判定する
        private static Map<String, Long> permissionBits() {
            Map<String, Long> bits =
                new LinkedHashMap<String, Long>();
            bits.put("create_instant_invite", 1L << 0);
            bits.put("kick_members", 1L << 1);
            bits.put("ban_members", 1L << 2);
            bits.put("administrator", 1L << 3);
            bits.put("manage_channels", 1L << 4);
            bits.put("manage_guild", 1L << 5);
            bits.put("add_reactions", 1L << 6);
            bits.put("view_audit_log", 1L << 7);
            bits.put("priority_speaker", 1L << 8);
            bits.put("stream", 1L << 9);
            bits.put("view_channel", 1L << 10);
            bits.put("send_messages", 1L << 11);
            bits.put("send_tts_messages", 1L << 12);
            bits.put("manage_messages", 1L << 13);
            bits.put("embed_links", 1L << 14);
            bits.put("attach_files", 1L << 15);
            bits.put("read_message_history", 1L << 16);
            bits.put("mention_everyone", 1L << 17);
            bits.put("use_external_emojis", 1L << 18);
            bits.put("view_guild_insights", 1L << 19);
            bits.put("connect", 1L << 20);
            bits.put("speak", 1L << 21);
            bits.put("mute_members", 1L << 22);
            bits.put("deafen_members", 1L << 23);
            bits.put("move_members", 1L << 24);
            bits.put("use_voice_activation", 1L << 25);
            bits.put("change_nickname", 1L << 26);
            bits.put("manage_nicknames", 1L << 27);
            bits.put("manage_roles", 1L << 28);
            bits.put("manage_permissions", 1L << 28);
            bits.put("manage_webhooks", 1L << 29);
            bits.put("manage_emojis_and_stickers", 1L << 30);
            bits.put("manage_expressions", 1L << 30);
            bits.put("use_application_commands", 1L << 31);
            bits.put("request_to_speak", 1L << 32);
            bits.put("manage_events", 1L << 33);
            bits.put("manage_threads", 1L << 34);
            bits.put("create_public_threads", 1L << 35);
            bits.put("create_private_threads", 1L << 36);
            bits.put("use_external_stickers", 1L << 37);
            bits.put("send_messages_in_threads", 1L << 38);
            bits.put("use_embedded_activities", 1L << 39);
            bits.put("moderate_members", 1L << 40);
            bits.put("use_soundboard", 1L << 42);
            bits.put("create_expressions", 1L << 43);
            bits.put("create_events", 1L << 44);
            bits.put("use_external_sounds", 1L << 45);
            bits.put("send_voice_messages", 1L << 46);
            bits.put("set_voice_channel_status", 1L << 48);
            bits.put("send_polls", 1L << 49);
            bits.put("create_polls", 1L << 49);
            bits.put("use_external_apps", 1L << 50);
            bits.put("pin_messages", 1L << 51);
            bits.put("bypass_slowmode", 1L << 52);
            return bits;
        }

        private static boolean isRestricted(Map<String, Object> cmd) {
            return !list(cmd, "guild_ids").isEmpty()
                || !list(cmd, "channel_ids").isEmpty()
                || !str(cmd, "channel_env").isEmpty()
                || !list(cmd, "permissions").isEmpty()
                || !list(cmd, "bot_permissions").isEmpty()
                || Boolean.TRUE.equals(cmd.get("bot_owner_only"))
                || Boolean.TRUE.equals(cmd.get("guild_only"))
                || asList(cmd.get("contexts")) != null
                || asList(cmd.get("installs")) != null
                || asFloat(cmd.get("cooldown_seconds")) > 0;
        }

        private static List<String> envList(String name) {
            List<String> out = new ArrayList<String>();
            String raw = System.getenv(name);
            if (raw == null) {
                return out;
            }
            for (String part : raw.split("[,\\s]+")) {
                if (!part.isEmpty()) {
                    out.add(part);
                }
            }
            return out;
        }

        private static boolean isSecretEnvName(String name) {
            Set<String> parts = new LinkedHashSet<String>(
                Arrays.asList("TOKEN", "SECRET", "PASSWORD",
                    "PASSWD", "PRIVATE", "CREDENTIAL",
                    "CREDENTIALS", "KEY", "AUTH", "SESSION",
                    "COOKIE", "BEARER", "DSN", "OAUTH", "JWT"));
            for (String part : name.toUpperCase().split("_")) {
                if (parts.contains(part)) {
                    return true;
                }
            }
            return false;
        }

        private boolean isBotOwner(String userId) {
            if (userId == null
                    || !userId.matches("[0-9]{17,20}")) {
                return false;
            }
            Map<String, Object> bot = obj(vm.ir.get("bot"));
            for (Object owner : list(bot, "owner_ids")) {
                if (userId.equals(toText(owner))) {
                    return true;
                }
            }
            String envName = str(bot, "owner_env");
            return !envName.isEmpty()
                && !isSecretEnvName(envName)
                && envList(envName).contains(userId);
        }

        private static String cooldownNotice(double remaining) {
            long wait = Math.max(1L,
                (long) Math.ceil(remaining));
            String text = wait >= 3600
                ? "約" + (long) Math.ceil(wait / 3600.0) + "時間"
                : wait >= 60
                    ? "約" + (long) Math.ceil(wait / 60.0) + "分"
                    : "あと" + wait + "秒";
            return "クールダウン中です。" + text
                + "待ってからもう一度試してください。";
        }

        private static boolean hasAll(long bits,
                List<Object> required) {
            if ((bits & (1L << 3)) != 0) {
                return true;
            }
            Map<String, Long> table = permissionBits();
            for (Object item : required) {
                Long bit = table.get(toText(item));
                if (bit == null || (bits & bit.longValue()) == 0) {
                    return false;
                }
            }
            return true;
        }

        private static Long parseBits(Object value) {
            if (value == null) {
                return null;
            }
            try {
                return Long.valueOf(
                    Long.parseUnsignedLong(toText(value).trim()));
            } catch (NumberFormatException e) {
                return null;
            }
        }

        private static List<String> roleIdsOf(
                Map<String, Object> member) {
            List<String> out = new ArrayList<String>();
            for (Object role : list(member, "roles")) {
                out.add(toText(role));
            }
            return out;
        }

        private Long permissionsFor(String guildId,
                List<String> roleIds) {
            Map<String, Long> roles = guildRoles.get(guildId);
            if (roles == null) {
                return null;
            }
            long bits = roles.containsKey(guildId)
                ? roles.get(guildId).longValue() : 0L;
            for (String roleId : roleIds) {
                Long roleBits = roles.get(roleId);
                if (roleBits != null) {
                    bits |= roleBits.longValue();
                }
            }
            return Long.valueOf(bits);
        }

        private Long botPermissionsFor(String guildId) {
            List<String> roles = botRoles.get(guildId);
            return roles == null ? null
                : permissionsFor(guildId, roles);
        }

        private void cacheGuild(Map<String, Object> data) {
            String guildId = toText(data.get("id"));
            if (guildId.isEmpty()) {
                return;
            }
            guildIds.add(guildId);
            Map<String, Long> roles =
                new ConcurrentHashMap<String, Long>();
            for (Object value : list(data, "roles")) {
                Map<String, Object> role = obj(value);
                Long bits = role == null ? null
                    : parseBits(role.get("permissions"));
                if (role != null && bits != null
                        && !toText(role.get("id")).isEmpty()) {
                    roles.put(toText(role.get("id")), bits);
                }
            }
            if (!roles.isEmpty()) {
                guildRoles.put(guildId, roles);
            }
            if (botUserId != null) {
                for (Object value : list(data, "members")) {
                    Map<String, Object> member = obj(value);
                    Map<String, Object> user = member == null
                        ? null : obj(member.get("user"));
                    if (user != null
                            && botUserId.equals(toText(user.get("id")))) {
                        botRoles.put(guildId, roleIdsOf(member));
                    }
                }
            }
        }

        private void cacheRoleEvent(String event,
                Map<String, Object> data) {
            String guildId = toText(data.get("guild_id"));
            if (guildId.isEmpty()) {
                return;
            }
            if ("GUILD_MEMBER_UPDATE".equals(event)) {
                Map<String, Object> user = obj(data.get("user"));
                if (botUserId != null && user != null
                        && botUserId.equals(toText(user.get("id")))) {
                    botRoles.put(guildId, roleIdsOf(data));
                }
                return;
            }
            Map<String, Long> roles = guildRoles.get(guildId);
            if (roles == null) {
                roles = new ConcurrentHashMap<String, Long>();
                guildRoles.put(guildId, roles);
            }
            if ("GUILD_ROLE_DELETE".equals(event)) {
                roles.remove(toText(data.get("role_id")));
                return;
            }
            Map<String, Object> role = obj(data.get("role"));
            Long bits = role == null ? null
                : parseBits(role.get("permissions"));
            if (role != null && bits != null
                    && !toText(role.get("id")).isEmpty()) {
                roles.put(toText(role.get("id")), bits);
            }
        }

        private ActorContext actorFromMessage(
                Map<String, Object> data) {
            ActorContext actor = new ActorContext();
            Map<String, Object> author = obj(data.get("author"));
            actor.userId = author == null ? ""
                : toText(author.get("id"));
            actor.guildId = data.get("guild_id") == null ? ""
                : toText(data.get("guild_id"));
            actor.channelId = toText(data.get("channel_id"));
            actor.context = actor.guildId.isEmpty()
                ? "bot_dm" : "guild";
            Map<String, Object> member = obj(data.get("member"));
            actor.memberRoleIds = roleIdsOf(member);
            if (member != null && member.containsKey("permissions")) {
                actor.permissions = parseBits(
                    member.get("permissions"));
            }
            if (actor.permissions == null
                    && !actor.guildId.isEmpty()) {
                actor.permissions = permissionsFor(actor.guildId,
                    actor.memberRoleIds);
            }
            if (!actor.guildId.isEmpty()) {
                actor.botPermissions =
                    botPermissionsFor(actor.guildId);
            }
            return actor;
        }

        private ActorContext actorFromInteraction(
                Map<String, Object> data) {
            ActorContext actor = new ActorContext();
            actor.guildId = data.get("guild_id") == null ? ""
                : toText(data.get("guild_id"));
            actor.channelId = data.get("channel_id") == null ? ""
                : toText(data.get("channel_id"));
            Map<String, Object> member = obj(data.get("member"));
            Map<String, Object> user = member != null
                    && obj(member.get("user")) != null
                ? obj(member.get("user")) : obj(data.get("user"));
            actor.userId = user == null ? ""
                : toText(user.get("id"));
            actor.memberRoleIds = roleIdsOf(member);
            if (member != null && member.containsKey("permissions")) {
                actor.permissions = parseBits(
                    member.get("permissions"));
            }
            if (data.get("context") instanceof Number) {
                int context = (int) asFloat(data.get("context"));
                actor.context = context == 0 ? "guild"
                    : context == 2 ? "private_channel" : "bot_dm";
            } else if (!actor.guildId.isEmpty()) {
                actor.context = "guild";
            } else {
                Map<String, Object> channel = obj(data.get("channel"));
                actor.context = channel != null
                        && (int) asFloat(channel.get("type")) == 3
                    ? "private_channel" : "bot_dm";
            }
            Map<String, Object> owners =
                obj(data.get("authorizing_integration_owners"));
            actor.installUser = owners != null
                && owners.containsKey("1")
                && !owners.containsKey("0");
            if (data.containsKey("app_permissions")) {
                actor.botPermissions = parseBits(
                    data.get("app_permissions"));
                actor.botPermissionsInvalid =
                    actor.botPermissions == null;
            }
            return actor;
        }

        // 🔐 実行制限の判定。実行できる場合はnull
        String commandNotice(Map<String, Object> cmd,
                ActorContext actor) {
            if (cmd == null || (!restrictedCommands.contains(cmd)
                    && !actor.installUser)) {
                return null;
            }
            List<Object> installs = asList(cmd.get("installs"));
            String install = actor.installUser ? "user" : "guild";
            boolean installAllowed = installs == null
                ? !actor.installUser : false;
            if (installs != null) {
                for (Object value : installs) {
                    if (install.equals(toText(value))) {
                        installAllowed = true;
                    }
                }
            }
            if (!installAllowed) {
                return actor.installUser
                    ? "このコマンドはユーザーインストールでは使えません。"
                    : "このコマンドはサーバーへのインストールでは使えません。";
            }
            List<Object> guildIds = list(cmd, "guild_ids");
            if (!guildIds.isEmpty()) {
                boolean found = false;
                for (Object value : guildIds) {
                    if (actor.guildId.equals(toText(value))) {
                        found = true;
                    }
                }
                if (!"guild".equals(actor.context) || !found) {
                    return "このコマンドはこのサーバーでは使えません。";
                }
            } else if (asList(cmd.get("contexts")) != null) {
                boolean found = false;
                for (Object value : list(cmd, "contexts")) {
                    if (actor.context.equals(toText(value))) {
                        found = true;
                    }
                }
                if (!found) {
                    return "guild".equals(actor.context)
                        ? "このコマンドはサーバー内では使えません。"
                        : "このコマンドはサーバー内だけで使えます。";
                }
            } else if (Boolean.TRUE.equals(cmd.get("guild_only"))
                    && !"guild".equals(actor.context)) {
                return "このコマンドはサーバー内だけで使えます。";
            }
            List<Object> channelIds = list(cmd, "channel_ids");
            String channelEnv = str(cmd, "channel_env");
            if (!channelIds.isEmpty() || !channelEnv.isEmpty()) {
                Set<String> allowed =
                    new LinkedHashSet<String>();
                for (Object value : channelIds) {
                    allowed.add(toText(value));
                }
                if (!channelEnv.isEmpty()
                        && !isSecretEnvName(channelEnv)) {
                    List<String> envIds = new ArrayList<String>();
                    for (String id : envList(channelEnv)) {
                        if (id.matches("[0-9]+")) {
                            envIds.add(id);
                        }
                    }
                    String raw = System.getenv(channelEnv);
                    if (!envIds.isEmpty()) {
                        allowed = new LinkedHashSet<String>(envIds);
                    } else if (raw != null
                            && !raw.trim().isEmpty()) {
                        allowed = new LinkedHashSet<String>();
                    }
                }
                if (!allowed.contains(actor.channelId)) {
                    return "このコマンドは決められたチャンネルでだけ使えます。";
                }
            }
            List<Object> permissions = list(cmd, "permissions");
            if (!permissions.isEmpty()
                    && (!"guild".equals(actor.context)
                        || actor.permissions == null
                        || !hasAll(actor.permissions.longValue(),
                            permissions))) {
                return "このコマンドを使う権限がありません。";
            }
            if (Boolean.TRUE.equals(cmd.get("bot_owner_only"))
                    && !isBotOwner(actor.userId)) {
                return "この操作はBotのオーナーだけが使えます。";
            }
            List<Object> botRequired =
                new ArrayList<Object>(permissions);
            botRequired.addAll(list(cmd, "bot_permissions"));
            if (!actor.guildId.isEmpty() && !botRequired.isEmpty()
                    && (actor.botPermissionsInvalid
                        || (actor.botPermissions != null
                            && !hasAll(
                                actor.botPermissions.longValue(),
                                botRequired)))) {
                return "Botに必要な権限がありません。"
                    + "Botの権限とロール順位を確認してください。";
            }
            double seconds = asFloat(cmd.get("cooldown_seconds"));
            if (seconds > 0) {
                String scope = str(cmd, "cooldown_scope");
                if (scope.isEmpty()) {
                    scope = "user";
                }
                String scopeId;
                if ("guild".equals(scope)) {
                    scopeId = actor.guildId.isEmpty()
                        ? "dm:" + actor.userId : actor.guildId;
                } else if ("channel".equals(scope)) {
                    scopeId = actor.channelId.isEmpty()
                        ? "dm:" + actor.userId : actor.channelId;
                } else if ("global".equals(scope)) {
                    scopeId = "global";
                } else {
                    scope = "user";
                    scopeId = actor.userId;
                }
                List<String> path = new ArrayList<String>();
                for (Object part : list(cmd, "path")) {
                    path.add(toText(part));
                }
                String qualified = path.isEmpty()
                    ? str(cmd, "name") : String.join(" ", path);
                String kind = str(cmd, "kind");
                String key = (kind.isEmpty() ? "slash" : kind)
                    + ":" + qualified + ":" + scope + ":" + scopeId;
                long now = System.currentTimeMillis();
                List<Long> uses = cooldowns.get(key);
                if (uses == null) {
                    uses = Collections.synchronizedList(
                        new ArrayList<Long>());
                    cooldowns.put(key, uses);
                }
                synchronized (uses) {
                    while (!uses.isEmpty()
                            && now - uses.get(0).longValue()
                                >= seconds * 1000.0) {
                        uses.remove(0);
                    }
                    int rate = Math.max(1,
                        (int) asFloat(cmd.get("cooldown_rate")));
                    if (uses.size() >= rate) {
                        double remaining = seconds
                            - (now - uses.get(0).longValue())
                                / 1000.0;
                        return cooldownNotice(
                            Math.max(remaining, 0));
                    }
                    uses.add(Long.valueOf(now));
                }
            }
            return null;
        }

        private static Map<String, Object> noticeAction(String text) {
            Map<String, Object> action =
                new LinkedHashMap<String, Object>();
            action.put("kind", "reply");
            action.put("text", text);
            action.put("ephemeral", Boolean.TRUE);
            return action;
        }

        // 📌 コマンド登録
        private String truncateText(String text, int limit) {
            return text.length() <= limit
                ? text : text.substring(0, limit);
        }

        private Map<String, Object> optionJson(
                Map<String, Object> option) {
            Map<String, Integer> types =
                new LinkedHashMap<String, Integer>();
            types.put("string", 3);
            types.put("integer", 4);
            types.put("boolean", 5);
            types.put("user", 6);
            types.put("member", 6);
            types.put("channel", 7);
            types.put("text_channel", 7);
            types.put("voice_channel", 7);
            types.put("role", 8);
            types.put("mentionable", 9);
            types.put("number", 10);
            types.put("attachment", 11);
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            out.put("name", str(option, "name"));
            String description = str(option, "description");
            out.put("description", truncateText(description.isEmpty()
                ? str(option, "name") : description, 100));
            String type = str(option, "type");
            out.put("type", Double.valueOf(
                types.containsKey(type) ? types.get(type) : 3));
            out.put("required",
                Boolean.TRUE.equals(option.get("required")));
            if ("text_channel".equals(type)) {
                out.put("channel_types", Arrays.asList(
                    Double.valueOf(0), Double.valueOf(5)));
            } else if ("voice_channel".equals(type)) {
                out.put("channel_types",
                    Arrays.asList(Double.valueOf(2)));
            }
            List<Object> choices = new ArrayList<Object>();
            for (Object choiceValue : list(option, "choices")) {
                Map<String, Object> choice = obj(choiceValue);
                if (choice == null) {
                    continue;
                }
                Map<String, Object> item =
                    new LinkedHashMap<String, Object>();
                item.put("name", toText(choice.get("name")));
                item.put("value", choice.get("value"));
                choices.add(item);
            }
            if (!choices.isEmpty()) {
                out.put("choices", choices);
            }
            if (option.get("minimum") != null) {
                out.put("min_value", option.get("minimum"));
            }
            if (option.get("maximum") != null) {
                out.put("max_value", option.get("maximum"));
            }
            if (option.get("min_length") != null) {
                out.put("min_length", option.get("min_length"));
            }
            if (option.get("max_length") != null) {
                out.put("max_length", option.get("max_length"));
            }
            if (option.get("autocomplete") != null
                    && !Boolean.FALSE.equals(option.get("autocomplete"))
                    && !"".equals(toText(option.get("autocomplete")))) {
                out.put("autocomplete", Boolean.TRUE);
            }
            return out;
        }

        // 💡 contexts・installs・guild_only・権限を表示制御へ反映する
        // 🔐 default_member_permissionsはpermissionsだけで、
        // 🔐 bot_permissionsは登録へ出さない（Python版と同じ）
        private void applyRegistrationRestrictions(
                Map<String, Object> out, Map<String, Object> decl) {
            List<Object> contexts = asList(decl.get("contexts"));
            if (contexts != null) {
                Map<String, Integer> map =
                    new LinkedHashMap<String, Integer>();
                map.put("guild", 0);
                map.put("bot_dm", 1);
                map.put("private_channel", 2);
                List<Object> values = new ArrayList<Object>();
                for (Object value : contexts) {
                    Integer mapped = map.get(toText(value));
                    if (mapped != null) {
                        values.add(Double.valueOf(mapped.intValue()));
                    }
                }
                out.put("contexts", values);
            } else if (Boolean.TRUE.equals(decl.get("guild_only"))) {
                out.put("contexts", Arrays.asList(Double.valueOf(0)));
            }
            List<Object> installs = asList(decl.get("installs"));
            if (installs != null) {
                List<Object> values = new ArrayList<Object>();
                for (Object value : installs) {
                    if ("guild".equals(toText(value))) {
                        values.add(Double.valueOf(0));
                    } else if ("user".equals(toText(value))) {
                        values.add(Double.valueOf(1));
                    }
                }
                out.put("integration_types", values);
            }
            List<Object> permissions = list(decl, "permissions");
            if (!permissions.isEmpty()) {
                long bits = 0L;
                Map<String, Long> table = permissionBits();
                for (Object value : permissions) {
                    Long bit = table.get(toText(value));
                    if (bit != null) {
                        bits |= bit.longValue();
                    }
                }
                out.put("default_member_permissions",
                    Long.toUnsignedString(bits));
            }
            Map<String, Object> nameLocalizations =
                obj(decl.get("name_localizations"));
            if (nameLocalizations != null
                    && !nameLocalizations.isEmpty()) {
                out.put("name_localizations", nameLocalizations);
            }
            Map<String, Object> descriptionLocalizations =
                obj(decl.get("description_localizations"));
            if (descriptionLocalizations != null
                    && !descriptionLocalizations.isEmpty()) {
                out.put("description_localizations",
                    descriptionLocalizations);
            }
        }

        private Map<String, Object> findGroup(List<String> path) {
            List<Object> groups = list(vm.ir, "command_groups");
            Map<String, Object> found = null;
            for (String name : path) {
                found = null;
                for (Object value : groups) {
                    Map<String, Object> group = obj(value);
                    if (group != null
                            && name.equals(str(group, "name"))) {
                        found = group;
                    }
                }
                if (found == null) {
                    return null;
                }
                groups = list(found, "groups");
            }
            return found;
        }

        // 💡 旧IR向けに配下コマンドの共通制限を補う
        private Map<String, Object> groupDecl(String name) {
            Map<String, Object> group =
                findGroup(Arrays.asList(name));
            Map<String, Object> decl = group == null
                ? new LinkedHashMap<String, Object>()
                : new LinkedHashMap<String, Object>(group);
            if (group != null && group.get("guild_ids") != null) {
                return decl;
            }
            List<Map<String, Object>> commands =
                new ArrayList<Map<String, Object>>();
            for (Object value : list(vm.ir, "commands")) {
                Map<String, Object> cmd = obj(value);
                if (cmd == null) {
                    continue;
                }
                List<Object> path = list(cmd, "path");
                if (path.size() > 1
                        && name.equals(toText(path.get(0)))) {
                    commands.add(cmd);
                }
            }
            if (commands.isEmpty()) {
                return decl;
            }
            for (String key : Arrays.asList("guild_ids",
                    "contexts", "installs")) {
                if (decl.get(key) != null
                        || commands.get(0).get(key) == null) {
                    continue;
                }
                boolean same = true;
                for (Map<String, Object> cmd : commands) {
                    if (!deepEqual(cmd.get(key),
                            commands.get(0).get(key))) {
                        same = false;
                    }
                }
                if (same) {
                    decl.put(key, commands.get(0).get(key));
                }
            }
            if (decl.get("guild_only") == null) {
                boolean all = true;
                for (Map<String, Object> cmd : commands) {
                    if (!Boolean.TRUE.equals(cmd.get("guild_only"))) {
                        all = false;
                    }
                }
                if (all) {
                    decl.put("guild_only", Boolean.TRUE);
                }
            }
            return decl;
        }

        private void placeRegistration(RegistrationPlan plan,
                Map<String, Object> entry,
                Map<String, Object> decl) {
            List<Object> guildIds = list(decl, "guild_ids");
            if (guildIds.isEmpty()) {
                plan.global.add(entry);
                return;
            }
            for (Object value : guildIds) {
                String guildId = toText(value);
                List<Object> entries = plan.guilds.get(guildId);
                if (entries == null) {
                    entries = new ArrayList<Object>();
                    plan.guilds.put(guildId, entries);
                }
                entries.add(entry);
            }
        }

        RegistrationPlan registrationPlan() {
            RegistrationPlan plan = new RegistrationPlan();
            Map<String, Map<String, Object>> byPath =
                new LinkedHashMap<String, Map<String, Object>>();
            for (Object cmdValue : list(vm.ir, "commands")) {
                Map<String, Object> cmd = obj(cmdValue);
                if (cmd == null) {
                    continue;
                }
                List<String> path = new ArrayList<String>();
                for (Object part : list(cmd, "path")) {
                    path.add(toText(part));
                }
                if (path.isEmpty()) {
                    path.add(str(cmd, "name"));
                }
                List<Object> declaredOptions =
                    new ArrayList<Object>(list(cmd, "options"));
                declaredOptions.sort((a, b) -> {
                    Map<String, Object> left = obj(a);
                    Map<String, Object> right = obj(b);
                    boolean leftRequired = left != null
                        && Boolean.TRUE.equals(left.get("required"));
                    boolean rightRequired = right != null
                        && Boolean.TRUE.equals(right.get("required"));
                    return Boolean.compare(rightRequired, leftRequired);
                });
                List<Object> options = new ArrayList<Object>();
                for (Object optionValue : declaredOptions) {
                    Map<String, Object> option = obj(optionValue);
                    if (option != null) {
                        options.add(optionJson(option));
                    }
                }
                String description = str(cmd, "description");
                if (path.size() == 1) {
                    Map<String, Object> item =
                        new LinkedHashMap<String, Object>();
                    item.put("name", str(cmd, "name"));
                    item.put("description", truncateText(
                        description.isEmpty() ? str(cmd, "name")
                            : description, 100));
                    item.put("options", options);
                    applyRegistrationRestrictions(item, cmd);
                    placeRegistration(plan, item, cmd);
                    continue;
                }
                Map<String, Object> parent = byPath.get(path.get(0));
                if (parent == null) {
                    Map<String, Object> decl = groupDecl(path.get(0));
                    String groupDescription = str(decl, "description");
                    parent = new LinkedHashMap<String, Object>();
                    parent.put("name", path.get(0));
                    parent.put("description", truncateText(
                        groupDescription.isEmpty() ? path.get(0)
                            : groupDescription, 100));
                    parent.put("options", new ArrayList<Object>());
                    applyRegistrationRestrictions(parent, decl);
                    byPath.put(path.get(0), parent);
                    placeRegistration(plan, parent, decl);
                }
                Map<String, Object> leaf =
                    new LinkedHashMap<String, Object>();
                leaf.put("name", path.get(path.size() - 1));
                leaf.put("type", Double.valueOf(1));
                leaf.put("description", truncateText(
                    description.isEmpty() ? str(cmd, "name")
                        : description, 100));
                leaf.put("options", options);
                List<Object> parentOptions = list(parent, "options");
                if (path.size() == 2) {
                    parentOptions.add(leaf);
                } else {
                    Map<String, Object> sub = null;
                    for (Object optionValue : parentOptions) {
                        Map<String, Object> option = obj(optionValue);
                        if (option != null
                                && asFloat(option.get("type")) == 2
                                && path.get(1).equals(
                                    str(option, "name"))) {
                            sub = option;
                        }
                    }
                    if (sub == null) {
                        Map<String, Object> subGroup = findGroup(
                            path.subList(0, 2));
                        String subDescription = subGroup == null
                            ? "" : str(subGroup, "description");
                        sub = new LinkedHashMap<String, Object>();
                        sub.put("name", path.get(1));
                        sub.put("type", Double.valueOf(2));
                        sub.put("description", truncateText(
                            subDescription.isEmpty() ? path.get(1)
                                : subDescription, 100));
                        sub.put("options", new ArrayList<Object>());
                        parentOptions.add(sub);
                    }
                    list(sub, "options").add(leaf);
                }
            }
            for (Object cmdValue : list(vm.ir, "context_menus")) {
                Map<String, Object> cmd = obj(cmdValue);
                if (cmd == null) {
                    continue;
                }
                Map<String, Object> item =
                    new LinkedHashMap<String, Object>();
                item.put("name", str(cmd, "name"));
                item.put("type", Double.valueOf(
                    "context_message".equals(str(cmd, "kind"))
                        ? 3 : 2));
                applyRegistrationRestrictions(item, cmd);
                placeRegistration(plan, item, cmd);
            }
            return plan;
        }

        // 📌 モーダル表示
        private Map<String, Object> modalData(
                Map<String, Object> action) {
            Map<String, Object> data = new LinkedHashMap<String, Object>();
            data.put("custom_id", str(action, "modal"));
            String title = str(action, "title");
            data.put("title", truncateText(
                title.isEmpty() ? str(action, "modal") : title, 45));
            Map<String, Object> defaults = obj(action.get("defaults"));
            List<Object> components = new ArrayList<Object>();
            Map<String, Integer> selectTypes =
                new LinkedHashMap<String, Integer>();
            selectTypes.put("select", 3);
            selectTypes.put("user_select", 5);
            selectTypes.put("role_select", 6);
            selectTypes.put("mentionable_select", 7);
            selectTypes.put("channel_select", 8);
            for (Object fieldValue : list(action, "fields")) {
                Map<String, Object> field = obj(fieldValue);
                if (field == null) {
                    continue;
                }
                String kind = str(field, "kind");
                if (kind.isEmpty()) {
                    kind = "text";
                }
                Map<String, Object> item =
                    new LinkedHashMap<String, Object>();
                item.put("custom_id", str(field, "name"));
                item.put("required",
                    Boolean.TRUE.equals(field.get("required")));
                if ("text".equals(kind)) {
                    item.put("type", Double.valueOf(4));
                    item.put("style", Double.valueOf(
                        "paragraph".equals(str(field, "style")) ? 2 : 1));
                    String label = str(field, "label");
                    item.put("label", truncateText(label.isEmpty()
                        ? str(field, "name") : label, 45));
                    if (!str(field, "placeholder").isEmpty()) {
                        item.put("placeholder",
                            truncateText(str(field, "placeholder"), 100));
                    }
                    Object preset = defaults != null
                            && defaults.get(str(field, "name")) != null
                        ? defaults.get(str(field, "name"))
                        : field.get("default");
                    if (preset != null && !"".equals(toText(preset))) {
                        item.put("value", toText(preset));
                    }
                    if (field.get("min_length") != null) {
                        item.put("min_length", field.get("min_length"));
                    }
                    if (field.get("max_length") != null) {
                        item.put("max_length", field.get("max_length"));
                    }
                    Map<String, Object> row =
                        new LinkedHashMap<String, Object>();
                    row.put("type", Double.valueOf(1));
                    List<Object> rowItems = new ArrayList<Object>();
                    rowItems.add(item);
                    row.put("components", rowItems);
                    components.add(row);
                } else {
                    if ("file_upload".equals(kind)) {
                        item.put("type", Double.valueOf(19));
                    } else {
                        item.put("type", Double.valueOf(
                            selectTypes.containsKey(kind)
                                ? selectTypes.get(kind) : 3));
                    }
                    if (!str(field, "placeholder").isEmpty()) {
                        item.put("placeholder",
                            truncateText(str(field, "placeholder"), 150));
                    }
                    if (field.get("min_values") != null) {
                        item.put("min_values", field.get("min_values"));
                    }
                    if (field.get("max_values") != null) {
                        item.put("max_values", field.get("max_values"));
                    }
                    if ("select".equals(kind)) {
                        List<Object> options = new ArrayList<Object>();
                        for (Object optionValue : list(field, "options")) {
                            Map<String, Object> option = obj(optionValue);
                            if (option == null) {
                                continue;
                            }
                            Map<String, Object> entry =
                                new LinkedHashMap<String, Object>();
                            entry.put("label",
                                toText(option.get("label")));
                            entry.put("value",
                                toText(option.get("value")));
                            if (option.get("description") != null) {
                                entry.put("description",
                                    toText(option.get("description")));
                            }
                            Map<String, Object> emoji =
                                emojiObject(option.get("emoji"));
                            if (emoji != null) {
                                entry.put("emoji", emoji);
                            }
                            if (Boolean.TRUE.equals(
                                    option.get("default"))) {
                                entry.put("default", Boolean.TRUE);
                            }
                            options.add(entry);
                        }
                        item.put("options", options);
                    }
                    Map<String, Object> label =
                        new LinkedHashMap<String, Object>();
                    label.put("type", Double.valueOf(18));
                    String labelText = str(field, "label");
                    label.put("label", truncateText(labelText.isEmpty()
                        ? str(field, "name") : labelText, 45));
                    if (!str(field, "description").isEmpty()) {
                        label.put("description",
                            truncateText(str(field, "description"), 100));
                    }
                    label.put("component", item);
                    components.add(label);
                }
            }
            if (components.size() > 5) {
                logError("モーダルの項目が5件を超えたため、"
                    + "超えた分を表示しませんでした。");
                components = new ArrayList<Object>(
                    components.subList(0, 5));
            }
            data.put("components", components);
            return data;
        }

        // 💡 編集・更新では投票・返信参照・ステッカー・通知抑制を送れない
        private Map<String, Object> editPayload(
                Map<String, Object> action) {
            Map<String, Object> data = discordPayload(action);
            data.remove("poll");
            data.remove("message_reference");
            data.remove("sticker_ids");
            // 🔕 編集では通知抑制フラグは付けない
            data.remove("flags");
            return data;
        }

        // 📌 アクションの実行
        private void registerComponentMessage(
                Map<String, Object> action, String channelId,
                String messageId, String ownerId) {
            Map<String, Object> payload = obj(action.get("payload"));
            if (payload == null || channelId == null
                    || messageId == null) {
                return;
            }
            if (Boolean.TRUE.equals(payload.get("owner_only"))
                    && ownerId != null) {
                componentOwners.put(messageId, ownerId);
            }
            Object timeout = payload.get("timeout");
            if (timeout instanceof Number
                    && ((Number) timeout).doubleValue() > 0) {
                List<Object> rows = componentRows(action);
                if (rows.isEmpty()) {
                    return;
                }
                long delay = (long) ((Number) timeout).doubleValue();
                scheduler.schedule(() -> events.execute(() -> {
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("components", disabledRows(rows));
                    restQuiet("PATCH", "/channels/"
                        + segment(channelId) + "/messages/"
                        + segment(messageId), body);
                    componentOwners.remove(messageId);
                }), delay, TimeUnit.SECONDS);
            }
        }

        private List<Object> disabledRows(List<Object> rows) {
            List<Object> copy = asList(cloneValue(rows));
            disableInPlace(copy);
            return copy;
        }

        private void disableInPlace(Object node) {
            Map<String, Object> map = obj(node);
            if (map != null) {
                double type = asFloat(map.get("type"));
                if (type == 2 || type == 3 || type == 5 || type == 6
                        || type == 7 || type == 8) {
                    map.put("disabled", Boolean.TRUE);
                }
                for (Object value : map.values()) {
                    disableInPlace(value);
                }
                return;
            }
            List<Object> list = asList(node);
            if (list != null) {
                for (Object value : list) {
                    disableInPlace(value);
                }
            }
        }

        private String sendToChannel(String channelId,
                Map<String, Object> action, String ownerId) {
            if (!isSnowflake(channelId)) {
                logError("送信先チャンネルを確認できませんでした。");
                return null;
            }
            Map<String, Object> sent = obj(restQuiet("POST",
                "/channels/" + segment(channelId) + "/messages",
                discordPayload(action)));
            String messageId = sent == null
                ? null : toText(sent.get("id"));
            registerComponentMessage(action, channelId, messageId,
                ownerId);
            return messageId;
        }

        private void executeChannelActions(EventContext holder,
                List<Object> actions) {
            for (Object actionValue : actions) {
                Map<String, Object> action = obj(actionValue);
                if (action == null) {
                    continue;
                }
                String kind = str(action, "kind");
                try {
                    if ("log".equals(kind)) {
                        log(toText(action.get("text")));
                    } else if ("reply".equals(kind)
                            || "followup".equals(kind)
                            || "update".equals(kind)) {
                        Map<String, Object> data = discordPayload(action);
                        if ("reply".equals(kind)
                                && holder.messageId != null
                                && !data.containsKey("message_reference")) {
                            Map<String, Object> reference =
                                new LinkedHashMap<String, Object>();
                            reference.put("message_id", holder.messageId);
                            reference.put("fail_if_not_exists",
                                Boolean.FALSE);
                            data.put("message_reference", reference);
                        }
                        if (isSnowflake(holder.channelId)) {
                            Map<String, Object> sent = obj(restQuiet(
                                "POST", "/channels/"
                                    + segment(holder.channelId)
                                    + "/messages", data));
                            registerComponentMessage(action,
                                holder.channelId, sent == null ? null
                                    : toText(sent.get("id")),
                                holder.userId);
                        } else if (!toText(action.get("text")).isEmpty()) {
                            log(toText(action.get("text")));
                        }
                    } else if ("send".equals(kind)) {
                        String channelId = toText(action.get("channel"));
                        if (!isSnowflake(channelId)) {
                            channelId = holder.channelId;
                        }
                        sendToChannel(channelId, action, holder.userId);
                    } else if ("edit_message".equals(kind)) {
                        String target = toText(action.get("target"));
                        if (isSnowflake(holder.channelId)
                                && isSnowflake(target)) {
                            restQuiet("PATCH", "/channels/"
                                + segment(holder.channelId) + "/messages/"
                                + segment(target),
                                editPayload(action));
                        } else {
                            logError("編集するメッセージを"
                                + "確認できませんでした。");
                        }
                    } else if ("typing".equals(kind)) {
                        String channelId = toText(action.get("channel"));
                        if (!isSnowflake(channelId)) {
                            channelId = holder.channelId;
                        }
                        if (isSnowflake(channelId)) {
                            restQuiet("POST", "/channels/"
                                + segment(channelId) + "/typing", null);
                        }
                    } else if ("show_modal".equals(kind)
                            || "defer".equals(kind)
                            || "disable_components".equals(kind)) {
                        logError(kind
                            + " はコマンドや部品の操作からだけ使えます。");
                    }
                    // 💡 remindは予約だけなのでここでは何もしない
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                }
            }
        }

        private void interactionCallback(InteractionState state,
                int type, Map<String, Object> data) {
            Map<String, Object> body = new LinkedHashMap<String, Object>();
            body.put("type", Double.valueOf(type));
            if (data != null) {
                body.put("data", data);
            }
            rest("POST", "/interactions/" + segment(state.id) + "/"
                + segment(state.token) + "/callback", body);
            state.responded = true;
        }

        private void executeInteractionActions(InteractionState state,
                EventContext holder, List<Object> actions) {
            for (Object actionValue : actions) {
                Map<String, Object> action = obj(actionValue);
                if (action == null) {
                    continue;
                }
                String kind = str(action, "kind");
                try {
                    if ("log".equals(kind)) {
                        log(toText(action.get("text")));
                    } else if ("show_modal".equals(kind)) {
                        if (state.responded) {
                            logError("モーダルは最初の応答でだけ"
                                + "表示できます。");
                        } else {
                            interactionCallback(state, 9,
                                modalData(action));
                        }
                    } else if ("defer".equals(kind)) {
                        if (!state.responded) {
                            if (state.component
                                    && !Boolean.TRUE.equals(
                                        action.get("thinking"))) {
                                interactionCallback(state, 6, null);
                                state.deferredUpdate = true;
                            } else {
                                Map<String, Object> data =
                                    new LinkedHashMap<String, Object>();
                                if (Boolean.TRUE.equals(
                                        action.get("ephemeral"))) {
                                    data.put("flags", Double.valueOf(64));
                                }
                                interactionCallback(state, 5, data);
                            }
                            state.deferred = true;
                        }
                    } else if ("reply".equals(kind)
                            || "followup".equals(kind)) {
                        Map<String, Object> data = discordPayload(action);
                        if (Boolean.TRUE.equals(action.get("ephemeral"))) {
                            // 💡 ephemeralはsilentの通知抑制と合成する
                            addFlags(data, 64);
                        }
                        if (!state.responded) {
                            interactionCallback(state, 4, data);
                            registerFromOriginal(state, action, holder);
                        } else if (state.deferred
                                && !state.deferredUpdate
                                && !state.originalEdited) {
                            // 🔕 元メッセージの編集ではflagsを付けない
                            data.remove("flags");
                            restQuiet("PATCH", "/webhooks/"
                                + segment(appId) + "/"
                                + segment(state.token)
                                + "/messages/@original", data);
                            state.originalEdited = true;
                            registerFromOriginal(state, action, holder);
                        } else {
                            Map<String, Object> sent = obj(restQuiet(
                                "POST", "/webhooks/" + segment(appId)
                                    + "/" + segment(state.token)
                                    + "?wait=true", data));
                            registerComponentMessage(action,
                                state.channelId, sent == null ? null
                                    : toText(sent.get("id")),
                                holder.userId);
                        }
                    } else if ("update".equals(kind)) {
                        Map<String, Object> data = editPayload(action);
                        if (!state.responded) {
                            interactionCallback(state, 7, data);
                            registerComponentMessage(action,
                                state.channelId, state.messageId,
                                holder.userId);
                        } else if (isSnowflake(state.channelId)
                                && isSnowflake(state.messageId)) {
                            restQuiet("PATCH", "/channels/"
                                + segment(state.channelId) + "/messages/"
                                + segment(state.messageId), data);
                        } else {
                            restQuiet("PATCH", "/webhooks/"
                                + segment(appId) + "/"
                                + segment(state.token)
                                + "/messages/@original", data);
                        }
                    } else if ("disable_components".equals(kind)) {
                        List<Object> rows = state.messageComponents == null
                            ? new ArrayList<Object>()
                            : disabledRows(state.messageComponents);
                        Map<String, Object> body =
                            new LinkedHashMap<String, Object>();
                        body.put("components", rows);
                        if (isSnowflake(state.channelId)
                                && isSnowflake(state.messageId)) {
                            restQuiet("PATCH", "/channels/"
                                + segment(state.channelId) + "/messages/"
                                + segment(state.messageId), body);
                        } else if (state.responded) {
                            restQuiet("PATCH", "/webhooks/"
                                + segment(appId) + "/"
                                + segment(state.token)
                                + "/messages/@original", body);
                        }
                    } else if ("send".equals(kind)) {
                        String channelId = toText(action.get("channel"));
                        if (!isSnowflake(channelId)) {
                            channelId = state.channelId;
                        }
                        sendToChannel(channelId, action, holder.userId);
                    } else if ("edit_message".equals(kind)) {
                        String target = toText(action.get("target"));
                        if (isSnowflake(state.channelId)
                                && isSnowflake(target)) {
                            restQuiet("PATCH", "/channels/"
                                + segment(state.channelId) + "/messages/"
                                + segment(target),
                                editPayload(action));
                        } else {
                            logError("編集するメッセージを"
                                + "確認できませんでした。");
                        }
                    } else if ("typing".equals(kind)) {
                        String channelId = toText(action.get("channel"));
                        if (!isSnowflake(channelId)) {
                            channelId = state.channelId;
                        }
                        if (isSnowflake(channelId)) {
                            restQuiet("POST", "/channels/"
                                + segment(channelId) + "/typing", null);
                        }
                    }
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                }
            }
        }

        private void registerFromOriginal(InteractionState state,
                Map<String, Object> action, EventContext holder) {
            Map<String, Object> payload = obj(action.get("payload"));
            if (payload == null || appId == null) {
                return;
            }
            if (!Boolean.TRUE.equals(payload.get("owner_only"))
                    && !(payload.get("timeout") instanceof Number)) {
                return;
            }
            Map<String, Object> original = obj(restQuiet("GET",
                "/webhooks/" + segment(appId) + "/"
                    + segment(state.token) + "/messages/@original",
                null));
            if (original != null) {
                registerComponentMessage(action, state.channelId,
                    toText(original.get("id")), holder.userId);
            }
        }

        // 📌 ready・message・interactionの受け付け
        private void onReady(Map<String, Object> data) {
            sessionId = toText(data.get("session_id"));
            resumeUrl = toText(data.get("resume_gateway_url"));
            Map<String, Object> user = obj(data.get("user"));
            if (user != null) {
                botUserId = toText(user.get("id"));
            }
            Map<String, Object> application = obj(data.get("application"));
            if (application != null) {
                appId = toText(application.get("id"));
            }
            for (Object guildValue : list(data, "guilds")) {
                Map<String, Object> guild = obj(guildValue);
                if (guild != null) {
                    guildIds.add(toText(guild.get("id")));
                }
            }
            if (readyOnce) {
                log("Discordへ接続しました。");
                return;
            }
            readyOnce = true;
            log("Discordへ接続しました"
                + (user == null ? "" : ": " + toText(user.get("username")))
                + "。");
            if (appId != null && !appId.isEmpty()) {
                RegistrationPlan plan = registrationPlan();
                try {
                    rest("PUT", "/applications/" + segment(appId)
                        + "/commands", plan.global);
                    log("スラッシュコマンドを登録しました。");
                } catch (SabaError e) {
                    logError("コマンド登録に失敗しました: "
                        + e.getMessage());
                }
                // 💡 サーバー限定コマンドは指定サーバーへだけ登録する
                for (Map.Entry<String, List<Object>> entry
                        : plan.guilds.entrySet()) {
                    try {
                        rest("PUT", "/applications/"
                            + segment(appId) + "/guilds/"
                            + segment(entry.getKey()) + "/commands",
                            entry.getValue());
                    } catch (SabaError e) {
                        logError("サーバー " + entry.getKey()
                            + " へのコマンド登録に失敗しました: "
                            + e.getMessage());
                    }
                }
            }
            EventContext holder = baseContext(null, null, user, null);
            List<Object> actions;
            synchronized (vm) {
                vm.beginInvocation();
                try {
                    vm.runHandler("ready", holder.context, null);
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                }
                actions = vm.drainActions();
            }
            executeChannelActions(holder, actions);
            startSchedules();
            armReminders(null);
        }

        private Object convertPrefixValue(String type, String raw) {
            if (raw == null) {
                return null;
            }
            if ("number".equals(type) || "integer".equals(type)) {
                try {
                    return Double.valueOf(Double.parseDouble(raw));
                } catch (NumberFormatException e) {
                    return raw;
                }
            }
            if ("boolean".equals(type)) {
                if ("true".equals(raw)) {
                    return Boolean.TRUE;
                }
                if ("false".equals(raw)) {
                    return Boolean.FALSE;
                }
            }
            return raw;
        }

        private void onMessage(Map<String, Object> data) {
            Map<String, Object> author = obj(data.get("author"));
            if (author != null
                    && Boolean.TRUE.equals(author.get("bot"))) {
                return;
            }
            String guildId = data.get("guild_id") == null
                ? null : toText(data.get("guild_id"));
            String channelId = toText(data.get("channel_id"));
            EventContext holder = baseContext(guildId, channelId, author,
                obj(data.get("member")));
            holder.messageId = toText(data.get("id"));
            Map<String, Object> message =
                new LinkedHashMap<String, Object>();
            message.put("id", holder.messageId);
            message.put("content", toText(data.get("content")));
            message.put("author", userMap(author, null));
            message.put("channel", holder.context.get("channel"));
            message.put("guild", holder.context.get("guild"));
            List<Object> embeds = embedList(data);
            message.put("embeds", embeds);
            message.put("embed_count",
                Double.valueOf(embeds.size()));
            holder.context.put("message", message);
            String content = toText(data.get("content"));
            List<Object> actions;
            synchronized (vm) {
                vm.beginInvocation();
                try {
                    vm.runHandler("message", holder.context, null);
                    // 💡 プレフィックスコマンドは宣言した接頭辞と
                    // 💡 名前・別名だけ受ける
                    for (Object cmdValue
                            : list(vm.ir, "prefix_commands")) {
                        Map<String, Object> cmd = obj(cmdValue);
                        if (cmd == null) {
                            continue;
                        }
                        Map<String, Object> bot = obj(vm.ir.get("bot"));
                        String prefix = cmd.get("prefix") != null
                            ? toText(cmd.get("prefix"))
                            : bot == null ? "" : str(bot, "prefix");
                        if (prefix.isEmpty()
                                || !content.startsWith(prefix)) {
                            continue;
                        }
                        String rest = content.substring(prefix.length())
                            .trim();
                        if (rest.isEmpty()) {
                            continue;
                        }
                        String[] parts = rest.split("\\s+");
                        boolean matched = parts[0].equals(str(cmd, "name"));
                        for (Object alias : list(cmd, "aliases")) {
                            if (parts[0].equals(toText(alias))) {
                                matched = true;
                            }
                        }
                        if (!matched) {
                            continue;
                        }
                        Map<String, Object> options =
                            new LinkedHashMap<String, Object>();
                        List<Object> declared = list(cmd, "options");
                        for (int i = 0; i < declared.size(); i++) {
                            Map<String, Object> option =
                                obj(declared.get(i));
                            if (option == null) {
                                continue;
                            }
                            String raw = null;
                            if (i + 1 < parts.length) {
                                if (i == declared.size() - 1) {
                                    StringBuilder joined =
                                        new StringBuilder();
                                    for (int j = i + 1; j < parts.length;
                                            j++) {
                                        if (joined.length() > 0) {
                                            joined.append(' ');
                                        }
                                        joined.append(parts[j]);
                                    }
                                    raw = joined.toString();
                                } else {
                                    raw = parts[i + 1];
                                }
                            }
                            if (raw != null) {
                                options.put(str(option, "name"),
                                    convertPrefixValue(
                                        str(option, "type"), raw));
                            }
                        }
                        String notice = commandNotice(cmd,
                            actorFromMessage(data));
                        if (notice != null) {
                            vm.actions.add(noticeAction(notice
                                + "\n使い方: " + prefix + parts[0]));
                            break;
                        }
                        vm.runPrefixCommand(parts[0], options,
                            holder.context);
                        break;
                    }
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                }
                actions = vm.drainActions();
            }
            executeChannelActions(holder, actions);
            armReminders(holder);
        }

        private void collectOptions(List<Object> options,
                Map<String, Object> resolved,
                Map<String, Object> out) {
            for (Object optionValue : options) {
                Map<String, Object> option = obj(optionValue);
                if (option == null) {
                    continue;
                }
                int type = (int) asFloat(option.get("type"));
                if (type == 1 || type == 2) {
                    collectOptions(list(option, "options"), resolved, out);
                    continue;
                }
                Object value = option.get("value");
                String kind = null;
                if (type == 6) {
                    kind = "user";
                } else if (type == 7) {
                    kind = "channel";
                } else if (type == 8) {
                    kind = "role";
                } else if (type == 9) {
                    kind = "mentionable";
                } else if (type == 11) {
                    kind = "attachment";
                }
                out.put(str(option, "name"), kind == null ? value
                    : entityMap(kind, toText(value), resolved));
            }
        }

        private List<String> commandPath(Map<String, Object> data) {
            List<String> path = new ArrayList<String>();
            path.add(str(data, "name"));
            List<Object> options = list(data, "options");
            for (int depth = 0; depth < 2; depth++) {
                Map<String, Object> next = null;
                for (Object optionValue : options) {
                    Map<String, Object> option = obj(optionValue);
                    if (option == null) {
                        continue;
                    }
                    int type = (int) asFloat(option.get("type"));
                    if (type == 1 || type == 2) {
                        next = option;
                        break;
                    }
                }
                if (next == null) {
                    break;
                }
                path.add(str(next, "name"));
                options = list(next, "options");
            }
            return path;
        }

        private void collectModalFields(Object node,
                Map<String, Object> out) {
            Map<String, Object> map = obj(node);
            if (map != null) {
                if (map.get("custom_id") != null
                        && (map.containsKey("value")
                            || map.containsKey("values"))) {
                    out.put(toText(map.get("custom_id")), map);
                }
                for (Object value : map.values()) {
                    collectModalFields(value, out);
                }
                return;
            }
            List<Object> list = asList(node);
            if (list != null) {
                for (Object value : list) {
                    collectModalFields(value, out);
                }
            }
        }

        private void onInteraction(Map<String, Object> data) {
            int type = (int) asFloat(data.get("type"));
            InteractionState state = new InteractionState();
            state.id = toText(data.get("id"));
            state.token = toText(data.get("token"));
            state.channelId = data.get("channel_id") == null
                ? null : toText(data.get("channel_id"));
            state.guildId = data.get("guild_id") == null
                ? null : toText(data.get("guild_id"));
            Map<String, Object> member = obj(data.get("member"));
            Map<String, Object> user = member != null
                    && obj(member.get("user")) != null
                ? obj(member.get("user")) : obj(data.get("user"));
            state.userId = user == null ? null : toText(user.get("id"));
            Map<String, Object> message = obj(data.get("message"));
            if (message != null) {
                state.messageId = toText(message.get("id"));
                state.messageComponents = list(message, "components");
            }
            state.component = type == 3;
            if (type == 1) {
                Map<String, Object> pong =
                    new LinkedHashMap<String, Object>();
                pong.put("type", Double.valueOf(1));
                restQuiet("POST", "/interactions/" + segment(state.id)
                    + "/" + segment(state.token) + "/callback", pong);
                return;
            }
            if (type == 4) {
                Map<String, Object> body =
                    new LinkedHashMap<String, Object>();
                body.put("type", Double.valueOf(8));
                Map<String, Object> choices =
                    new LinkedHashMap<String, Object>();
                choices.put("choices", new ArrayList<Object>());
                body.put("data", choices);
                restQuiet("POST", "/interactions/" + segment(state.id)
                    + "/" + segment(state.token) + "/callback", body);
                return;
            }
            EventContext holder = baseContext(state.guildId,
                state.channelId, user, member);
            holder.messageId = state.messageId;
            Map<String, Object> inner = obj(data.get("data"));
            if (inner == null) {
                return;
            }
            // 💡 本人だけ操作できる部品は実行者を確認する
            if (state.component && state.messageId != null) {
                String owner = componentOwners.get(state.messageId);
                if (owner != null && !owner.equals(state.userId)) {
                    Map<String, Object> replyData =
                        new LinkedHashMap<String, Object>();
                    replyData.put("content",
                        "この操作は実行した人だけが使えます。");
                    replyData.put("flags", Double.valueOf(64));
                    Map<String, Object> allowed =
                        new LinkedHashMap<String, Object>();
                    allowed.put("parse", new ArrayList<Object>());
                    replyData.put("allowed_mentions", allowed);
                    try {
                        interactionCallback(state, 4, replyData);
                    } catch (RuntimeException e) {
                        logError("エラー: " + e.getMessage());
                    }
                    return;
                }
            }
            List<Object> actions = new ArrayList<Object>();
            String failure = null;
            synchronized (vm) {
                vm.beginInvocation();
                try {
                    if (type == 5) {
                        runModalSubmit(inner, holder);
                    } else if (type == 3) {
                        runComponent(inner, holder);
                    } else if (type == 2) {
                        runAppCommand(inner, holder, data);
                    }
                } catch (RuntimeException e) {
                    failure = e.getMessage();
                    logError("エラー: " + failure);
                }
                actions = vm.drainActions();
            }
            executeInteractionActions(state, holder, actions);
            if (failure != null && !state.responded) {
                Map<String, Object> replyData =
                    new LinkedHashMap<String, Object>();
                replyData.put("content",
                    "エラーが発生しました: " + failure);
                replyData.put("flags", Double.valueOf(64));
                Map<String, Object> allowed =
                    new LinkedHashMap<String, Object>();
                allowed.put("parse", new ArrayList<Object>());
                replyData.put("allowed_mentions", allowed);
                try {
                    interactionCallback(state, 4, replyData);
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                }
            }
            armReminders(holder);
        }

        private void runAppCommand(Map<String, Object> inner,
                EventContext holder, Map<String, Object> data) {
            int commandType = (int) asFloat(inner.get("type"));
            Map<String, Object> resolved = obj(inner.get("resolved"));
            if (commandType == 2 || commandType == 3) {
                String targetId = toText(inner.get("target_id"));
                Map<String, Object> target;
                if (commandType == 2) {
                    target = entityMap("user", targetId, resolved);
                } else {
                    target = new LinkedHashMap<String, Object>();
                    target.put("id", targetId);
                    Map<String, Object> messages = resolved == null
                        ? null : obj(resolved.get("messages"));
                    Map<String, Object> message = messages == null
                        ? null : obj(messages.get(targetId));
                    target.put("content", message == null
                        ? "" : toText(message.get("content")));
                    List<Object> embeds = embedList(message);
                    target.put("embeds", embeds);
                    target.put("embed_count",
                        Double.valueOf(embeds.size()));
                    target.put("kind", "message");
                }
                holder.context.put("target", target);
                String kind = commandType == 2
                    ? "context_user" : "context_message";
                Map<String, Object> menu = null;
                for (Object value : list(vm.ir, "context_menus")) {
                    Map<String, Object> candidate = obj(value);
                    if (candidate != null
                            && str(inner, "name").equals(
                                str(candidate, "name"))
                            && kind.equals(str(candidate, "kind"))) {
                        menu = candidate;
                    }
                }
                String notice = commandNotice(menu,
                    actorFromInteraction(data));
                if (notice != null) {
                    vm.actions.add(noticeAction(notice));
                    return;
                }
                vm.runContextMenu(str(inner, "name"), kind,
                    holder.context);
                return;
            }
            Map<String, Object> options =
                new LinkedHashMap<String, Object>();
            collectOptions(list(inner, "options"), resolved, options);
            String qualified = String.join(" ", commandPath(inner));
            Map<String, Object> slash = null;
            for (Object value : list(vm.ir, "commands")) {
                Map<String, Object> candidate = obj(value);
                if (candidate == null) {
                    continue;
                }
                List<String> path = new ArrayList<String>();
                for (Object part : list(candidate, "path")) {
                    path.add(toText(part));
                }
                if (path.isEmpty()) {
                    path.add(str(candidate, "name"));
                }
                if (qualified.equals(String.join(" ", path))) {
                    slash = candidate;
                }
            }
            String notice = commandNotice(slash,
                actorFromInteraction(data));
            if (notice != null) {
                vm.actions.add(noticeAction(notice));
                return;
            }
            vm.runCommand(qualified, options, holder.context);
        }

        private void runComponent(Map<String, Object> inner,
                EventContext holder) {
            int componentType = (int) asFloat(inner.get("component_type"));
            String customId = str(inner, "custom_id");
            if (componentType == 2) {
                vm.runHandler("button", holder.context, customId);
                return;
            }
            List<Object> values = list(inner, "values");
            Map<String, Object> resolved = obj(inner.get("resolved"));
            String kind = componentType == 5 ? "user"
                : componentType == 6 ? "role"
                : componentType == 7 ? "mentionable"
                : componentType == 8 ? "channel" : "string";
            List<Object> items = new ArrayList<Object>();
            List<Object> ids = new ArrayList<Object>();
            for (Object value : values) {
                ids.add(toText(value));
                items.add("string".equals(kind) ? toText(value)
                    : entityMap(kind, toText(value), resolved));
            }
            Object selected;
            if (items.isEmpty()) {
                selected = "";
            } else if ("string".equals(kind)) {
                selected = items.get(0);
            } else {
                Map<String, Object> first = obj(items.get(0));
                selected = first != null
                        && first.get("mention") != null
                    ? toText(first.get("mention"))
                    : first == null ? "" : toText(first.get("name"));
            }
            holder.context.put("selected", selected);
            holder.context.put("selected_count",
                Double.valueOf(items.size()));
            holder.context.put("selected_items", items);
            holder.context.put("selected_ids", ids);
            holder.context.put("value",
                values.isEmpty() ? null : values.get(0));
            vm.runHandler("select", holder.context, customId);
        }

        private void runModalSubmit(Map<String, Object> inner,
                EventContext holder) {
            String modalId = str(inner, "custom_id");
            if (modalId.startsWith("sabalang:")) {
                modalId = modalId.substring("sabalang:".length());
            }
            Map<String, Object> submitted =
                new LinkedHashMap<String, Object>();
            collectModalFields(inner.get("components"), submitted);
            Map<String, Object> resolved = obj(inner.get("resolved"));
            Map<String, Object> decl = null;
            for (Object modalValue : list(vm.ir, "modals")) {
                Map<String, Object> modal = obj(modalValue);
                if (modal != null && modalId.equals(str(modal, "id"))) {
                    decl = modal;
                }
            }
            Map<String, Object> values =
                new LinkedHashMap<String, Object>(holder.context);
            if (decl != null) {
                for (Object fieldValue : list(decl, "fields")) {
                    Map<String, Object> field = obj(fieldValue);
                    if (field == null) {
                        continue;
                    }
                    String fieldName = str(field, "name");
                    String kind = str(field, "kind");
                    Map<String, Object> item =
                        obj(submitted.get(fieldName));
                    if (kind.isEmpty() || "text".equals(kind)) {
                        values.put(fieldName, item == null
                            ? "" : toText(item.get("value")));
                        continue;
                    }
                    List<Object> rawValues = item == null
                        ? new ArrayList<Object>() : list(item, "values");
                    String entityKind = "user_select".equals(kind)
                        ? "user" : "role_select".equals(kind) ? "role"
                        : "channel_select".equals(kind) ? "channel"
                        : "mentionable_select".equals(kind)
                            ? "mentionable"
                        : "file_upload".equals(kind) ? "attachment"
                        : "string";
                    List<Object> items = new ArrayList<Object>();
                    for (Object raw : rawValues) {
                        items.add("string".equals(entityKind)
                            ? toText(raw)
                            : entityMap(entityKind, toText(raw),
                                resolved));
                    }
                    int maxValues = field.get("max_values") == null
                        ? 1 : (int) asFloat(field.get("max_values"));
                    values.put(fieldName + "_values", items);
                    values.put(fieldName, maxValues == 1
                        ? items.isEmpty()
                            ? "file_upload".equals(kind) ? null : ""
                            : items.get(0)
                        : items);
                }
            } else {
                for (Map.Entry<String, Object> entry
                        : submitted.entrySet()) {
                    Map<String, Object> item = obj(entry.getValue());
                    values.put(entry.getKey(), item == null ? ""
                        : item.get("value") != null
                            ? toText(item.get("value"))
                            : item.get("values"));
                }
            }
            vm.runHandler("modal", values, modalId);
        }

        // 📌 scheduleの周期実行
        private void startSchedules() {
            for (Object scheduleValue : list(vm.ir, "schedules")) {
                Map<String, Object> schedule = obj(scheduleValue);
                if (schedule == null) {
                    continue;
                }
                String name = str(schedule, "name");
                if ("interval".equals(str(schedule, "kind"))
                        && asFloat(schedule.get("interval_seconds")) > 0) {
                    long interval =
                        (long) asFloat(schedule.get("interval_seconds"));
                    scheduler.scheduleAtFixedRate(
                        () -> events.execute(() -> fireSchedule(schedule)),
                        interval, interval, TimeUnit.SECONDS);
                } else if ("daily".equals(str(schedule, "kind"))) {
                    armDaily(schedule);
                }
            }
        }

        private void armDaily(Map<String, Object> schedule) {
            String zoneName = str(schedule, "timezone");
            if (zoneName.isEmpty()) {
                Map<String, Object> bot = obj(vm.ir.get("bot"));
                zoneName = bot == null ? "Asia/Tokyo"
                    : str(bot, "timezone");
            }
            ZoneId zone;
            try {
                zone = ZoneId.of(zoneName.isEmpty()
                    ? "Asia/Tokyo" : zoneName);
            } catch (RuntimeException e) {
                zone = ZoneId.of("Asia/Tokyo");
            }
            String[] parts = str(schedule, "time").split(":");
            int hour = parts.length > 0 ? parseIntOr(parts[0], 0) : 0;
            int minute = parts.length > 1 ? parseIntOr(parts[1], 0) : 0;
            ZonedDateTime now = ZonedDateTime.now(zone);
            ZonedDateTime next = now.with(LocalTime.of(
                Math.min(Math.max(hour, 0), 23),
                Math.min(Math.max(minute, 0), 59)));
            if (!next.isAfter(now)) {
                next = next.plusDays(1);
            }
            long delay = Duration.between(now, next).getSeconds();
            scheduler.schedule(() -> {
                events.execute(() -> fireSchedule(schedule));
                armDaily(schedule);
            }, Math.max(delay, 1), TimeUnit.SECONDS);
        }

        private int parseIntOr(String text, int fallback) {
            try {
                return Integer.parseInt(text.trim());
            } catch (NumberFormatException e) {
                return fallback;
            }
        }

        private void fireSchedule(Map<String, Object> schedule) {
            List<String> guilds = new ArrayList<String>();
            if (Boolean.TRUE.equals(schedule.get("per_guild"))
                    && !guildIds.isEmpty()) {
                guilds.addAll(guildIds);
            } else {
                guilds.add(null);
            }
            for (String guildId : guilds) {
                EventContext holder = baseContext(guildId, null,
                    botUserId == null ? null
                        : idOnlyUserMap(botUserId), null);
                List<Object> actions;
                synchronized (vm) {
                    vm.beginInvocation();
                    try {
                        vm.runSchedule(str(schedule, "name"),
                            holder.context);
                    } catch (RuntimeException e) {
                        logError("エラー: " + e.getMessage());
                    }
                    actions = vm.drainActions();
                }
                executeChannelActions(holder, actions);
                armReminders(holder);
            }
        }

        private Map<String, Object> idOnlyUserMap(String id) {
            Map<String, Object> user = new LinkedHashMap<String, Object>();
            user.put("id", id);
            user.put("bot", Boolean.TRUE);
            return user;
        }

        // 📌 reminderの遅延実行
        private Map<String, Object> reminderSideContexts() {
            Map<String, Object> side = obj(
                vm.storeData.get("__reminder_contexts__"));
            if (side == null) {
                side = new LinkedHashMap<String, Object>();
                vm.storeData.put("__reminder_contexts__", side);
            }
            return side;
        }

        private void armReminders(EventContext holder) {
            synchronized (vm) {
                List<Object> pending = vm.pendingReminders();
                if (holder == null) {
                    Map<String, Object> bot = obj(vm.ir.get("bot"));
                    if (bot != null && "skip".equals(
                            str(bot, "reminder_restart"))) {
                        int dropped = 0;
                        for (Object recordValue
                                : new ArrayList<Object>(pending)) {
                            Map<String, Object> record = obj(recordValue);
                            if (record == null) {
                                continue;
                            }
                            Map<String, Object> side = obj(
                                reminderSideContexts().get(
                                    toText(record.get("id"))));
                            if (side != null
                                    && side.get("fire_at") != null
                                    && asFloat(side.get("fire_at"))
                                        < System.currentTimeMillis()) {
                                pending.remove(recordValue);
                                reminderSideContexts().remove(
                                    toText(record.get("id")));
                                dropped += 1;
                            }
                        }
                        if (dropped > 0) {
                            logError("期限切れリマインダー " + dropped
                                + " 件を reminder_restart skip のため"
                                + "実行しませんでした。");
                            vm.saveStore();
                        }
                    }
                }
                Set<String> pendingIds = new LinkedHashSet<String>();
                for (Object recordValue : pending) {
                    Map<String, Object> record = obj(recordValue);
                    if (record != null) {
                        pendingIds.add(toText(record.get("id")));
                    }
                }
                for (String id : new ArrayList<String>(
                        reminderTasks.keySet())) {
                    if (!pendingIds.contains(id)) {
                        ScheduledFuture<?> task = reminderTasks.remove(id);
                        if (task != null) {
                            task.cancel(false);
                        }
                        reminderContexts.remove(id);
                    }
                }
                boolean sideChanged = false;
                for (Object recordValue : pending) {
                    Map<String, Object> record = obj(recordValue);
                    if (record == null) {
                        continue;
                    }
                    String id = toText(record.get("id"));
                    if (reminderTasks.containsKey(id)) {
                        continue;
                    }
                    Map<String, Object> side =
                        obj(reminderSideContexts().get(id));
                    EventContext context = holder;
                    long fireAt;
                    if (context == null && side != null) {
                        context = baseContext(
                            side.get("guild_id") == null ? null
                                : toText(side.get("guild_id")),
                            side.get("channel_id") == null ? null
                                : toText(side.get("channel_id")),
                            side.get("member_id") == null ? null
                                : idOnlyUserMap(
                                    toText(side.get("member_id"))),
                            null);
                    }
                    if (context == null) {
                        context = baseContext(null, null, null, null);
                    }
                    if (side != null && side.get("fire_at") != null
                            && holder == null) {
                        fireAt = (long) asFloat(side.get("fire_at"));
                    } else if (record.get("at_text") != null) {
                        try {
                            fireAt = parseMoment(record.get("at_text"),
                                "Asia/Tokyo").toEpochMilli();
                        } catch (RuntimeException e) {
                            logError("エラー: " + e.getMessage());
                            fireAt = System.currentTimeMillis();
                        }
                    } else {
                        double delay = record.get("delay_seconds") == null
                            ? 0 : asFloat(record.get("delay_seconds"));
                        fireAt = System.currentTimeMillis()
                            + (long) (Math.max(delay, 0) * 1000);
                    }
                    if (holder != null && holder.channelId != null) {
                        Map<String, Object> entry =
                            new LinkedHashMap<String, Object>();
                        entry.put("channel_id", holder.channelId);
                        entry.put("guild_id", holder.guildId);
                        entry.put("member_id", holder.userId);
                        entry.put("fire_at", Double.valueOf(fireAt));
                        reminderSideContexts().put(id, entry);
                        sideChanged = true;
                    }
                    reminderContexts.put(id, context);
                    long delayMs = Math.max(0,
                        fireAt - System.currentTimeMillis());
                    reminderTasks.put(id, scheduler.schedule(
                        () -> events.execute(() -> fireReminder(id)),
                        delayMs, TimeUnit.MILLISECONDS));
                }
                if (sideChanged) {
                    vm.saveStore();
                }
            }
        }

        private void fireReminder(String id) {
            Map<String, Object> record = null;
            EventContext holder = reminderContexts.remove(id);
            reminderTasks.remove(id);
            synchronized (vm) {
                List<Object> pending = vm.pendingReminders();
                for (Object recordValue : new ArrayList<Object>(pending)) {
                    Map<String, Object> candidate = obj(recordValue);
                    if (candidate != null
                            && id.equals(toText(candidate.get("id")))) {
                        record = candidate;
                        pending.remove(recordValue);
                        break;
                    }
                }
                reminderSideContexts().remove(id);
                vm.saveStore();
            }
            if (record == null) {
                return;
            }
            if (holder == null) {
                holder = baseContext(null, null, null, null);
            }
            List<Object> actions;
            synchronized (vm) {
                vm.beginInvocation();
                try {
                    vm.runReminder(str(record, "name"),
                        list(record, "args"), holder.context);
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                }
                actions = vm.drainActions();
            }
            executeChannelActions(holder, actions);
            armReminders(holder);
        }
    }

    // 📌 入口
    private static Map<String, Object> mapOf(Object... pairs) {
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        for (int i = 0; i + 1 < pairs.length; i += 2) {
            out.put(toText(pairs[i]), pairs[i + 1]);
        }
        return out;
    }

    private static void writeLine(boolean error, String text) {
        try {
            byte[] bytes = (text + "\n").getBytes(StandardCharsets.UTF_8);
            if (error) {
                System.err.write(bytes);
                System.err.flush();
            } else {
                System.out.write(bytes);
                System.out.flush();
            }
        } catch (IOException ignored) {
            // 💡 出力先が閉じている場合は何もできない
        }
    }

    public static void main(String[] args) {
        if (args.length < 1) {
            writeLine(true, "使い方: java SabaVm bot.ir.json [--dry-run]");
            System.exit(2);
        }
        boolean dryRun = false;
        for (int i = 1; i < args.length; i++) {
            if ("--dry-run".equals(args[i])) {
                dryRun = true;
            }
        }
        String raw;
        try {
            raw = new String(Files.readAllBytes(Paths.get(args[0])),
                StandardCharsets.UTF_8);
        } catch (IOException e) {
            writeLine(true, "エラー: " + e.getMessage());
            System.exit(1);
            return;
        }
        runProgram(raw, dryRun);
    }

    // 💡 再コンパイル生成物用: 埋め込みプログラムを実行する
    public static void runEmbedded(String raw, String[] args) {
        boolean dryRun = false;
        for (String arg : args) {
            if ("--dry-run".equals(arg)) {
                dryRun = true;
            }
        }
        runProgram(raw, dryRun);
    }

    private static void runProgram(String raw, boolean dryRun) {
        try {
            Map<String, Object> ir = obj(Json.parse(raw));
            if (ir == null) {
                throw new SabaError("中間表現を読めません。");
            }
            // 💡 store保存先はホストが指定した場合だけ渡す
            SabaVm vm = new SabaVm(ir,
                System.getenv("SABA_IR_STORE_PATH"));
            if (!dryRun) {
                // 🔐 トークンはランタイムだけが環境変数から読む
                String token = System.getenv("DISCORD_TOKEN");
                if (token == null || token.trim().isEmpty()) {
                    throw new SabaError("DISCORD_TOKEN が設定されて"
                        + "いません。環境変数 DISCORD_TOKEN にBot"
                        + "トークンを設定してください"
                        + "（--dry-run では不要です）。");
                }
                new DiscordRuntime(vm, token.trim()).run();
                return;
            }
            Map<String, Object> ctx = mapOf(
                "bot", mapOf("ping", Double.valueOf(0),
                    "uptime", Double.valueOf(0)),
                "guild", mapOf("id", "dry-run-guild"),
                "member", mapOf("id", "dry-run-member",
                    "mention", "@テスト"),
                "author", mapOf("id", "dry-run-member",
                    "mention", "@テスト"),
                "message", mapOf("content", "おはよう",
                    "author", mapOf("bot", Boolean.FALSE)),
                "channel", mapOf("id", "dry-run-channel"),
                "target", mapOf("id", "dry-run-target", "name", "テスト",
                    "display_name", "テスト", "content", "引用元"));
            // 💡 dry-runの実行順は他実行系と共通に固定する
            vm.runHandler("ready", ctx, null);
            vm.runHandler("message", ctx, null);
            for (Object cmdValue : list(ir, "commands")) {
                Map<String, Object> cmd = obj(cmdValue);
                if (cmd == null) {
                    continue;
                }
                Map<String, Object> options =
                    new LinkedHashMap<String, Object>();
                for (Object oValue : list(cmd, "options")) {
                    Map<String, Object> o = obj(oValue);
                    if (o != null
                            && Boolean.TRUE.equals(o.get("required"))) {
                        options.put(str(o, "name"), "テスト");
                    }
                }
                List<String> path = new ArrayList<String>();
                for (Object p : list(cmd, "path")) {
                    path.add(toText(p));
                }
                if (path.isEmpty()) {
                    path.add(str(cmd, "name"));
                }
                vm.runCommand(String.join(" ", path), options, ctx);
            }
            for (Object cmdValue : list(ir, "context_menus")) {
                Map<String, Object> cmd = obj(cmdValue);
                if (cmd != null) {
                    vm.runContextMenu(str(cmd, "name"), str(cmd, "kind"), ctx);
                }
            }
            for (Object cmdValue : list(ir, "prefix_commands")) {
                Map<String, Object> cmd = obj(cmdValue);
                if (cmd == null) {
                    continue;
                }
                Map<String, Object> options =
                    new LinkedHashMap<String, Object>();
                for (Object oValue : list(cmd, "options")) {
                    Map<String, Object> o = obj(oValue);
                    if (o != null
                            && Boolean.TRUE.equals(o.get("required"))) {
                        options.put(str(o, "name"), "テスト");
                    }
                }
                vm.runPrefixCommand(str(cmd, "name"), options, ctx);
            }
            for (Object modalValue : list(ir, "modals")) {
                Map<String, Object> modal = obj(modalValue);
                if (modal == null) {
                    continue;
                }
                Map<String, Object> values =
                    new LinkedHashMap<String, Object>();
                values.putAll(ctx);
                for (Object fValue : list(modal, "fields")) {
                    Map<String, Object> f = obj(fValue);
                    if (f != null) {
                        values.put(str(f, "name"), "テスト");
                    }
                }
                vm.runHandler("modal", values, str(modal, "id"));
            }
            for (Object scValue : list(ir, "schedules")) {
                Map<String, Object> sc = obj(scValue);
                if (sc != null) {
                    vm.runSchedule(str(sc, "name"), ctx);
                }
            }
            for (Object declValue : list(ir, "reminders")) {
                Map<String, Object> decl = obj(declValue);
                if (decl == null) {
                    continue;
                }
                List<Object> reminderArgs = new ArrayList<Object>();
                for (int i = 0; i < list(decl, "params").size(); i++) {
                    reminderArgs.add("テスト");
                }
                vm.runReminder(str(decl, "name"), reminderArgs, ctx);
            }
            // 💡 標準出力はUTF-8のJSON1行に固定する
            writeLine(false, Json.write(vm.actions));
        } catch (SabaError e) {
            writeLine(true, "エラー: " + e.getMessage());
            System.exit(1);
        } catch (StackOverflowError e) {
            writeLine(true, "エラー: 実行が深すぎるため止めました。"
                + "再帰や入れ子の深さを確認してください。");
            System.exit(1);
        }
    }
}
