// 📌 中間表現のJava実行系
// 💡 Java方式: .sabaを一度IR（JSON）へコンパイルし、この実行系が同じIRを読む。
// 💡 外部依存なしでjavac/javaだけで動く。JSONの読み書きも自前で、標準ライブラリのみを使う。
// 💡 現在はdry-run実行（ハンドラ・コマンド・context_menu・prefix_command・store・
// 💡 schedule・modal・reminder・history・Embed／ボタンpayload）までを通す。
// 💡 JDA実接続は依存の固定と検証ができないため入れていない。理由と代替はREADME.mdを見る。
// 💡 安全機構（命令数上限・メンション無効化・未知版拒否）は他実行系と共通で、
// 💡 任意コード実行・無制限ファイル／ネットワーク・プロセス起動・
// 💡 環境変数／トークン読み取りの逃げ道は中間表現の命令にも実行系にも入れない。
// 💡 実接続しないためトークンは読まない。storeの保存先だけはホストが
// 💡 SABA_IR_STORE_PATHで指定した場合に限り読み書きし、プログラムからは見えない。
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.nio.file.attribute.PosixFilePermission;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.EnumSet;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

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
        if (v != 1 && v != 2 && v != 3) {
            throw new SabaError(
                "中間表現の版に対応していません: " + toText(version)
                    + "（対応: 1, 2, 3）。"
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

    // 📌 Embed・ボタンpayload
    Map<String, Object> payload(Object raw, Map<String, Object> scope) {
        Map<String, Object> payload = obj(raw);
        if (payload == null) {
            return null;
        }
        List<Object> allow = list(payload, "allow_mentions");
        List<Object> embeds = new ArrayList<Object>();
        for (Object embedValue : list(payload, "embeds")) {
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
            embeds.add(item);
        }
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
        Object content = null;
        if (payload.get("content") != null) {
            content = neutralize(
                toText(expr(obj(payload.get("content")), scope)), allow);
        }
        List<Object> targets = new ArrayList<Object>();
        for (Object targetValue : list(payload, "allow_targets")) {
            targets.add(expr(obj(targetValue), scope));
        }
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("content", content);
        out.put("embeds", embeds);
        out.put("buttons", buttons);
        out.put("timeout", payload.get("timeout"));
        out.put("owner_only", Boolean.TRUE.equals(payload.get("owner_only")));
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
        if ("append".equals(name) && args.size() == 2) {
            List<Object> arr = asList(args.get(0));
            if (arr == null) {
                throw new SabaError(
                    "append の対象はリストにしてください。" + lineSuffix(expr));
            }
            arr.add(args.get(1));
            return null;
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
            "append", "len", "count", "text", "number", "integer",
            "member_store_for", "guild_store_for", "append_record",
            "recent_records", "count_records", "reminder_count",
            "schedule_reminder", "cancel_reminder", "list_reminders"));
        known.addAll(functions.keySet());
        throw new SabaError("中間表現の組み込みに対応していません: " + name
            + "。" + suggestion(name, known)
            + "Python版ではそのまま実行できます。" + lineSuffix(expr));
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
            writeLine(true, "使い方: java SabaVm bot.ir.json --dry-run");
            System.exit(2);
        }
        boolean dryRun = false;
        for (int i = 1; i < args.length; i++) {
            if ("--dry-run".equals(args[i])) {
                dryRun = true;
            }
        }
        try {
            String raw = new String(Files.readAllBytes(Paths.get(args[0])),
                StandardCharsets.UTF_8);
            Map<String, Object> ir = obj(Json.parse(raw));
            if (ir == null) {
                throw new SabaError("中間表現を読めません。");
            }
            // 💡 実接続しないためトークンは読まない。store保存先は
            // 💡 dry-run時にホストが指定した場合だけ渡す
            SabaVm vm = new SabaVm(ir,
                dryRun ? System.getenv("SABA_IR_STORE_PATH") : null);
            if (!dryRun) {
                Map<String, Object> bot = obj(ir.get("bot"));
                writeLine(true, "bot: " + str(bot, "name")
                    + "（ハンドラ " + list(ir, "handlers").size()
                    + " 件、コマンド " + list(ir, "commands").size() + " 件）");
                writeLine(true, "JDA接続は未実装です。"
                    + "Node.js実行系かPython版で実接続してください。"
                    + "--dry-run で動作確認してください。");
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
        } catch (IOException e) {
            writeLine(true, "エラー: " + e.getMessage());
            System.exit(1);
        } catch (StackOverflowError e) {
            writeLine(true, "エラー: 実行が深すぎるため止めました。"
                + "再帰や入れ子の深さを確認してください。");
            System.exit(1);
        }
    }
}
