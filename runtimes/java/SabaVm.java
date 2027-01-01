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
// 💡 読み書きし、プログラムからは見えない。shared項目とenv overrideは
// 💡 SABA_SHARED_STORE_PATHの共有先へ振り分ける（IR v5ホスト境界）。
// 💡 envはbot宣言のallowにある非秘密名だけ、httpはallow/allow_localの
// 💡 許可先だけへ送る。dry-runでは実環境・実通信を読まない。
import java.awt.Graphics2D;
import java.awt.RenderingHints;
import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.math.BigDecimal;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.Socket;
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
import javax.imageio.ImageIO;
import javax.net.ssl.SNIHostName;
import javax.net.ssl.SSLParameters;
import javax.net.ssl.SSLSocket;
import javax.net.ssl.SSLSocketFactory;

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
    private final Map<String, Object> sharedData;
    private final String storePath;
    private final String sharedStorePath;
    private int steps = 0;
    private int callDepth = 0;
    // 💡 IR v5: dry-runでは乱数の種・現在時刻・envを固定し、
    // 💡 httpは許可ホスト検証だけ行って決定的応答を返す
    boolean dryRun = false;
    private long rngState = new java.security.SecureRandom().nextInt()
        & 0xffffffffL;
    private int hostCounter = 0;
    private int messageCounter = 0;
    private Map<String, Object> lastMessage;
    private boolean inMessageEffect = false;
    // 💡 実接続でだけホスト（Discord層）が入り、実環境を読む。
    // 💡 dry-runでは空のままにして実環境を読まない
    Map<String, String> environ = new LinkedHashMap<String, String>();
    Host host;
    // 💡 メディア生成・加工の基準フォルダ（nullなら現在フォルダ）
    String baseDir;
    // 💡 サーバーごとのvoice状態と再生キュー（写し）
    final Map<String, Map<String, Object>> voiceStatuses =
        new LinkedHashMap<String, Map<String, Object>>();
    final Map<String, List<String>> voiceQueues =
        new LinkedHashMap<String, List<String>>();
    // 💡 storeビューは使い回す（毎イベントの再生成を避ける）
    private final Map<String, Map<String, Object>> storeViews =
        new LinkedHashMap<String, Map<String, Object>>();

    // 📌 ホスト境界（実接続のDiscord層が実装する）
    // 💡 dry-runではhostを持たず、決定的な疑似応答になる
    interface Host {
        // 💡 find/fetch/list/create系の実判定
        Object hostCall(String name, List<Object> args,
            Map<String, Object> context, int line);

        // 💡 Discord操作文の実実行
        void hostAction(String name, List<Object> args,
            Map<String, Object> options,
            Map<String, Object> payload,
            Map<String, Object> context, int line);

        // 💡 send等の戻り値が要る場合の同期送信。
        // 💡 遅延実行でよい場合はnullを返す
        Map<String, Object> hostMessage(
            Map<String, Object> action, Map<String, Object> context);

        // 💡 溜まったアクションを先に送る（音声委譲の順序用）
        default void flushActions() {
        }
    }

    // 💡 shared/専用を項目ごとに振り分けるstoreビュー
    static class StoreBucket extends LinkedHashMap<String, Object> {
        final Map<String, Map<String, Object>> targets =
            new LinkedHashMap<String, Map<String, Object>>();

        @Override
        public Object put(String key, Object value) {
            Map<String, Object> target = targets.get(key);
            if (target != null) {
                target.put(key, value);
            }
            return super.put(key, value);
        }

        @Override
        public Object remove(Object key) {
            Map<String, Object> target = targets.get(key);
            if (target != null) {
                target.remove(key);
            }
            return super.remove(key);
        }

        @Override
        public void clear() {
            for (Map.Entry<String, Map<String, Object>> e
                    : targets.entrySet()) {
                e.getValue().remove(e.getKey());
            }
            super.clear();
        }

        @Override
        public void putAll(Map<? extends String, ?> values) {
            for (Map.Entry<? extends String, ?> e
                    : values.entrySet()) {
                put(e.getKey(), e.getValue());
            }
        }
    }

    // 📌 日本語エラー（catchのlineへ渡すため行番号を別に保持する）
    static class SabaError extends RuntimeException {
        final Integer line;

        SabaError(String message) {
            this(message, null);
        }

        SabaError(String message, Integer line) {
            super(message);
            this.line = line;
        }
    }

    // 📌 制御の流れ（stop／break／continue／return／throw）
    static class Flow extends RuntimeException {
        final String kind;
        final Object value;
        final Integer line;

        Flow(String kind, Object value) {
            this(kind, value, null);
        }

        Flow(String kind, Object value, Integer line) {
            super("flow: " + kind);
            this.kind = kind;
            this.value = value;
            this.line = line;
        }
    }

    SabaVm(Map<String, Object> ir, String storePath) {
        this(ir, storePath, null);
    }

    SabaVm(Map<String, Object> ir, String storePath,
            String sharedStorePath) {
        Object format = ir.get("format");
        if (!IR_FORMAT.equals(format)) {
            throw new SabaError(
                "中間表現の形式が違います: " + toText(format));
        }
        Object version = ir.get("version");
        double v = version instanceof Number
            ? ((Number) version).doubleValue() : Double.NaN;
        if (v != 1 && v != 2 && v != 3 && v != 4 && v != 5) {
            throw new SabaError(
                "中間表現の版に対応していません: " + toText(version)
                    + "（対応: 1, 2, 3, 4, 5）。"
                    + "saba compile で作り直してください。");
        }
        this.ir = ir;
        this.storePath = storePath;
        this.sharedStorePath = sharedStorePath;
        for (Object fnValue : list(ir, "functions")) {
            Map<String, Object> fn = obj(fnValue);
            if (fn != null) {
                functions.put(str(fn, "name"), fn);
            }
        }
        this.storeData = loadStoreData(storePath);
        this.sharedData = loadStoreData(sharedStorePath);
    }

    // 💡 bot宣言（欠けたら空）
    Map<String, Object> bot() {
        Map<String, Object> bot = obj(ir.get("bot"));
        return bot != null ? bot : new LinkedHashMap<String, Object>();
    }

    // 💡 SQLite保存先かどうか（拡張子で判定し、JSONと混ぜない）
    static boolean isSqlitePath(String path) {
        if (path == null) {
            return false;
        }
        String lower = path.toLowerCase(java.util.Locale.ROOT);
        return lower.endsWith(".db") || lower.endsWith(".sqlite")
            || lower.endsWith(".sqlite3");
    }

    // 💡 store保存先を読む（JSON従来互換／SQLiteはPython版と同じ表）
    private Map<String, Object> loadStoreData(String path) {
        if (path == null || path.isEmpty()) {
            return new LinkedHashMap<String, Object>();
        }
        if (isSqlitePath(path)) {
            return Sqlite.load(this, path);
        }
        Path file = Paths.get(path);
        if (!Files.exists(file)) {
            return new LinkedHashMap<String, Object>();
        }
        try {
            String raw = new String(
                Files.readAllBytes(file), StandardCharsets.UTF_8);
            Map<String, Object> parsed = obj(Json.parse(raw));
            if (parsed == null) {
                throw new SabaError("storeの保存ファイルを読めません。"
                    + "壊れている場合は退避してから再実行してください。");
            }
            return parsed;
        } catch (IOException e) {
            throw new SabaError("storeの保存ファイルを読めません。"
                + "壊れている場合は退避してから再実行してください。");
        }
    }

    // 🔐 共有storeが要る宣言なのに共有先が無い実接続は止める
    void validateSharedStore() {
        if (sharedStorePath != null && !sharedStorePath.isEmpty()) {
            return;
        }
        boolean needed = !list(bot(), "env_override").isEmpty();
        for (Object stValue : list(ir, "stores")) {
            Map<String, Object> st = obj(stValue);
            if (st == null) {
                continue;
            }
            for (Object fValue : list(st, "fields")) {
                Map<String, Object> f = obj(fValue);
                if (f != null && Boolean.TRUE.equals(f.get("shared"))) {
                    needed = true;
                }
            }
        }
        for (Object hValue : list(ir, "histories")) {
            Map<String, Object> h = obj(hValue);
            if (h != null && Boolean.TRUE.equals(h.get("shared"))) {
                needed = true;
            }
        }
        if (needed) {
            throw new SabaError(
                "共有storeの保存先が指定されていません。"
                + "SABA_SHARED_STORE_PATH で、共有するBot全員に"
                + "同じSQLiteファイルを指定してください。");
        }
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
            return canonicalNumberText(
                ((Number) value).doubleValue());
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

    // 💡 数値の正準表記（JavaScript String(number) と同じ形）
    // 💡 1.0は1、-0は0、指数表記は絶対値が1e21以上か
    // 💡 0でなく1e-6未満のときだけ使う
    // 💡 Double.toStringの数字列は最短でない場合があるため
    // 💡 （最小の非正規数は4.9E-324）短い候補から順に
    // 💡 往復できるものを探し、最も近い候補を選ぶ
    static String canonicalNumberText(double d) {
        if (Double.isNaN(d)) {
            return "NaN";
        }
        if (Double.isInfinite(d)) {
            return d > 0 ? "Infinity" : "-Infinity";
        }
        if (d == 0) {
            return "0";
        }
        String sign = d < 0 ? "-" : "";
        double abs = Math.abs(d);
        String text = Double.toString(abs);
        int expPart = 0;
        int eIndex = text.indexOf('E');
        if (eIndex >= 0) {
            expPart = Integer.parseInt(text.substring(eIndex + 1));
            text = text.substring(0, eIndex);
        }
        int dot = text.indexOf('.');
        String digits;
        int point;
        if (dot >= 0) {
            digits = text.substring(0, dot)
                + text.substring(dot + 1);
            point = dot + expPart;
        } else {
            digits = text;
            point = text.length() + expPart;
        }
        int lead = 0;
        while (lead < digits.length() - 1
                && digits.charAt(lead) == '0') {
            lead += 1;
        }
        if (lead > 0) {
            digits = digits.substring(lead);
            point -= lead;
        }
        int trail = digits.length();
        while (trail > 1 && digits.charAt(trail - 1) == '0') {
            trail -= 1;
        }
        digits = digits.substring(0, trail);
        // 💡 短い数字列から順に、往復できる候補を探す
        String chosen = digits;
        int chosenPoint = point;
        for (int len = 1; len <= digits.length(); len++) {
            String rounded = roundDigits(digits, len);
            String best = null;
            int bestPoint = point;
            BigDecimal bestDiff = null;
            for (int delta = -1; delta <= 1; delta++) {
                String cand = shiftDigits(rounded, delta);
                if (cand == null) {
                    continue;
                }
                int candPoint = point;
                String candDigits = cand;
                if (candDigits.length() > len) {
                    // 💡 999+1=1000 のような繰り上がり
                    candDigits = candDigits.substring(0, len);
                    candPoint += 1;
                }
                if (candDigits.charAt(0) == '0') {
                    continue;
                }
                double parsed = Double.parseDouble(
                    candDigits + "E" + (candPoint - len));
                if (parsed != abs) {
                    continue;
                }
                BigDecimal value = new BigDecimal(candDigits)
                    .scaleByPowerOfTen(candPoint - len);
                BigDecimal diff = value
                    .subtract(new BigDecimal(abs)).abs();
                boolean better = best == null
                    || diff.compareTo(bestDiff) < 0
                    || (diff.compareTo(bestDiff) == 0
                        && (candDigits.charAt(len - 1) - '0') % 2 == 0
                        && (best.charAt(len - 1) - '0') % 2 != 0);
                if (better) {
                    best = candDigits;
                    bestPoint = candPoint;
                    bestDiff = diff;
                }
            }
            if (best != null) {
                chosen = best;
                chosenPoint = bestPoint;
                break;
            }
        }
        int count = chosen.length();
        int exponent = chosenPoint - 1;
        if (count <= chosenPoint && chosenPoint <= 21) {
            return sign + chosen
                + "0".repeat(chosenPoint - count);
        }
        if (0 < chosenPoint && chosenPoint <= 21) {
            return sign + chosen.substring(0, chosenPoint)
                + "." + chosen.substring(chosenPoint);
        }
        if (-6 < chosenPoint && chosenPoint <= 0) {
            return sign + "0." + "0".repeat(-chosenPoint)
                + chosen;
        }
        String mantissa = count > 1
            ? chosen.charAt(0) + "." + chosen.substring(1)
            : chosen;
        return sign + mantissa + "e"
            + (exponent >= 0 ? "+" : "-")
            + Math.abs(exponent);
    }

    // 💡 数字列を指定桁へ丸める（次の桁が5以上なら繰り上げ）
    private static String roundDigits(String digits, int len) {
        if (digits.length() <= len) {
            return digits;
        }
        String head = digits.substring(0, len);
        if (digits.charAt(len) >= '5') {
            String shifted = shiftDigits(head, 1);
            return shifted == null ? head : shifted;
        }
        return head;
    }

    // 💡 数字列へ -1 / 0 / +1 する（0以下になる場合はnull）
    private static String shiftDigits(String digits, int delta) {
        if (delta == 0) {
            return digits;
        }
        char[] chars = digits.toCharArray();
        int i = chars.length - 1;
        if (delta > 0) {
            while (i >= 0 && chars[i] == '9') {
                chars[i] = '0';
                i -= 1;
            }
            if (i < 0) {
                return "1" + new String(chars);
            }
            chars[i] += 1;
            return new String(chars);
        }
        while (i >= 0 && chars[i] == '0') {
            chars[i] = '9';
            i -= 1;
        }
        if (i < 0) {
            return null;
        }
        chars[i] -= 1;
        String result = new String(chars);
        return result.charAt(0) == '0' && result.length() > 1
            ? null : result;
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

    // 💡 IRの行番号を読む（無ければnull）
    private static Integer lineOrNull(Map<String, Object> node) {
        Object line = node == null ? null : node.get("line");
        return line instanceof Number
            ? Integer.valueOf(((Number) line).intValue()) : null;
    }

    // 💡 catch変数へ入れるエラーレコード（本体と同じ形）
    private static Map<String, Object> catchRecord(
            RuntimeException error, Map<String, Object> tryStmt) {
        String message;
        Integer line = null;
        if (error instanceof Flow
                && "throw".equals(((Flow) error).kind)) {
            Object value = ((Flow) error).value;
            Map<String, Object> record = obj(value);
            // 💡 throwした値もmessageへ寄せる
            message = record != null && record.containsKey("message")
                ? toText(record.get("message")) : toText(value);
            line = ((Flow) error).line;
        } else {
            message = error.getMessage() != null
                ? error.getMessage() : "";
            if (error instanceof SabaError) {
                line = ((SabaError) error).line;
            }
        }
        if (line == null) {
            line = lineOrNull(tryStmt);
        }
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("message", message);
        out.put("line", Double.valueOf(
            line != null ? line.intValue() : 1));
        out.put("filename", "");
        return out;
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
        // 💡 shared項目は共有先、他はBot専用先へ振り分ける
        boolean hasShared = false;
        for (Object fValue : list(decl, "fields")) {
            Map<String, Object> f = obj(fValue);
            if (f != null && Boolean.TRUE.equals(f.get("shared"))) {
                hasShared = true;
            }
        }
        if (hasShared && host != null
                && (sharedStorePath == null
                    || sharedStorePath.isEmpty())) {
            throw new SabaError(
                "共有storeの保存先が指定されていません。"
                + "SABA_SHARED_STORE_PATH で、共有するBot全員に"
                + "同じSQLiteファイルを指定してください。");
        }
        String viewKey = scopeName + ":" + key;
        Map<String, Object> cached = storeViews.get(viewKey);
        if (cached != null) {
            return cached;
        }
        StoreBucket bucket = new StoreBucket();
        for (Object fValue : list(decl, "fields")) {
            Map<String, Object> f = obj(fValue);
            if (f == null) {
                continue;
            }
            String name = str(f, "name");
            Map<String, Object> data =
                Boolean.TRUE.equals(f.get("shared"))
                    ? sharedData : storeData;
            Map<String, Object> target = obj(data.get(key));
            if (target == null) {
                target = new LinkedHashMap<String, Object>();
                data.put(key, target);
            }
            if (!target.containsKey(name)) {
                target.put(name,
                    Boolean.TRUE.equals(f.get("has_default"))
                        ? cloneValue(f.get("default")) : null);
            }
            bucket.targets.put(name, target);
            bucket.put(name, target.get(name));
        }
        storeViews.put(viewKey, bucket);
        return bucket;
    }

    Map<String, Object> scope(Map<String, Object> context) {
        Map<String, Object> scope = new LinkedHashMap<String, Object>();
        scope.putAll(context);
        // 💡 voice状態の写しを差し込む
        Map<String, Object> guild = obj(context.get("guild"));
        scope.put("voice", voiceStatusFor(
            guild == null ? "" : str(guild, "id"),
            context.get("voice")));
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
        if (sharedStorePath != null && !sharedStorePath.isEmpty()) {
            saveStoreData(sharedStorePath, sharedData, true);
        }
        if (storePath != null && !storePath.isEmpty()) {
            saveStoreData(storePath, storeData, false);
        }
    }

    // 💡 保存先が指定されている場合だけstoreを書き戻す
    private void saveStoreData(String path,
            Map<String, Object> data, boolean shared) {
        if (isSqlitePath(path)) {
            Sqlite.save(this, path, data, shared);
            return;
        }
        try {
            Path file = Paths.get(path);
            Path parent = file.toAbsolutePath().getParent();
            if (parent != null) {
                Files.createDirectories(parent);
            }
            Path tmp = Paths.get(path + ".tmp");
            Files.write(tmp,
                Json.write(data).getBytes(StandardCharsets.UTF_8));
            try {
                Files.setPosixFilePermissions(tmp, EnumSet.of(
                    PosixFilePermission.OWNER_READ,
                    PosixFilePermission.OWNER_WRITE));
            } catch (Exception ignored) {
                // 💡 POSIX権限が使えない環境では保存自体を優先する
            }
            try {
                Files.move(tmp, file,
                    java.nio.file.StandardCopyOption.REPLACE_EXISTING,
                    java.nio.file.StandardCopyOption.ATOMIC_MOVE);
            } catch (IOException atomicFailed) {
                Files.move(tmp, file,
                    java.nio.file.StandardCopyOption.REPLACE_EXISTING);
            }
        } catch (IOException e) {
            throw new SabaError("storeの保存ファイルへ書けません: "
                + e.getMessage());
        }
    }

    private Map<String, Object> histories() {
        return historiesIn(storeData);
    }

    // 💡 共有履歴は共有先、他はBot専用先の履歴入れ物を使う
    private Map<String, Object> historiesFor(String historyName) {
        for (Object hValue : list(ir, "histories")) {
            Map<String, Object> h = obj(hValue);
            if (h != null && historyName.equals(str(h, "name"))
                    && Boolean.TRUE.equals(h.get("shared"))) {
                return historiesIn(sharedData);
            }
        }
        return historiesIn(storeData);
    }

    private Map<String, Object> historiesIn(
            Map<String, Object> data) {
        Map<String, Object> h = obj(data.get("__histories__"));
        if (h == null) {
            h = new LinkedHashMap<String, Object>();
            data.put("__histories__", h);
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

    // 💡 layout内のボタンをPython参照実装と同じ形にする
    private Map<String, Object> layoutButton(
            Map<String, Object> button, Map<String, Object> scope,
            List<Object> allow) {
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("kind", "button");
        out.put("id", button == null ? null : button.get("id"));
        out.put("label", neutralize(toText(expr(
            button == null ? null : obj(button.get("label")), scope)),
            allow));
        String style = button == null ? "" : str(button, "style");
        out.put("style", style.isEmpty() ? "primary" : style);
        out.put("url", button != null && button.get("url") != null
            ? expr(obj(button.get("url")), scope) : null);
        out.put("emoji", button != null && button.get("emoji") != null
            ? expr(obj(button.get("emoji")), scope) : null);
        out.put("disabled", Boolean.valueOf(button != null
            && Boolean.TRUE.equals(button.get("disabled"))));
        out.put("persistent", Boolean.valueOf(button != null
            && Boolean.TRUE.equals(button.get("persistent"))));
        return out;
    }

    // 💡 layout内の選択メニューをPython参照実装と同じ形にする
    private Map<String, Object> layoutSelect(
            Map<String, Object> sel, Map<String, Object> scope,
            List<Object> allow) {
        List<Object> options = new ArrayList<Object>();
        for (Object optionValue : list(sel, "options")) {
            Map<String, Object> o = obj(optionValue);
            if (o == null) {
                continue;
            }
            Map<String, Object> option =
                new LinkedHashMap<String, Object>();
            option.put("value",
                toText(expr(obj(o.get("value")), scope)));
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
        String kind = sel == null ? "" : str(sel, "kind");
        if (kind.isEmpty()) {
            kind = "string";
        }
        List<Object> defaultValues = new ArrayList<Object>();
        if (sel != null && sel.get("default") != null) {
            Object raw = expr(obj(sel.get("default")), scope);
            List<Object> rawList = asList(raw);
            if (rawList != null) {
                defaultValues.addAll(rawList);
            } else {
                defaultValues.add(raw);
            }
            if ("string".equals(kind)) {
                List<Object> textValues = new ArrayList<Object>();
                for (Object value : defaultValues) {
                    textValues.add(toText(value));
                }
                defaultValues = textValues;
                for (Object optionValue : options) {
                    Map<String, Object> option = obj(optionValue);
                    option.put("default", Boolean.valueOf(
                        defaultValues.contains(option.get("value"))));
                }
            }
        }
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("kind", "select");
        out.put("select_kind", kind);
        out.put("id", sel == null ? null : sel.get("id"));
        out.put("placeholder", sel != null
                && sel.get("placeholder") != null
            ? neutralize(toText(expr(
                obj(sel.get("placeholder")), scope)), allow) : null);
        out.put("options", options);
        out.put("channel_types", sel != null
                && sel.get("channel_types") != null
            ? sel.get("channel_types") : new ArrayList<Object>());
        out.put("default_values", defaultValues);
        out.put("min_values", sel != null
                && sel.get("min_values") != null
            ? sel.get("min_values") : Double.valueOf(1));
        out.put("max_values", sel != null
                && sel.get("max_values") != null
            ? sel.get("max_values") : Double.valueOf(1));
        out.put("disabled", Boolean.valueOf(sel != null
            && Boolean.TRUE.equals(sel.get("disabled"))));
        out.put("persistent", Boolean.valueOf(sel != null
            && Boolean.TRUE.equals(sel.get("persistent"))));
        return out;
    }

    // 💡 layout評価中の件数・文字数
    private static class LayoutState {
        int count;
        int textTotal;
    }

    private Object layoutOption(Map<String, Object> item, String key,
            Map<String, Object> scope) {
        Map<String, Object> options = obj(item.get("options"));
        Object raw = options == null ? null : options.get(key);
        return raw == null ? null : expr(obj(raw), scope);
    }

    private void checkLayoutUrl(String url, int line, String what) {
        boolean ok = url.startsWith("https://")
            || url.startsWith("http://")
            || url.startsWith("attachment://");
        if (!ok || url.codePointCount(0, url.length()) > 2048) {
            throw errorAt(what
                + " は https:// か http:// で始まるURLに"
                + "してください。", line);
        }
    }

    private Map<String, Object> layoutItem(
            Map<String, Object> item, Map<String, Object> scope,
            List<Object> allow, LayoutState state) {
        state.count += 1;
        String kind = item == null ? "" : str(item, "kind");
        int line = lineOf(item);
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        if ("container".equals(kind)) {
            Object rawColor = layoutOption(item, "color", scope);
            Object color = null;
            if (rawColor != null) {
                String text = toText(rawColor);
                if (!text.matches("#[0-9A-Fa-f]{6}")) {
                    throw errorAt(
                        "color は #RRGGBB の形で書いてください。",
                        line);
                }
                color = Double.valueOf(
                    Integer.parseInt(text.substring(1), 16));
            }
            List<Object> children = new ArrayList<Object>();
            for (Object child : list(item, "children")) {
                children.add(layoutItem(obj(child), scope, allow,
                    state));
            }
            out.put("kind", "container");
            out.put("color", color);
            out.put("spoiler", Boolean.valueOf(
                truthy(layoutOption(item, "spoiler", scope))));
            out.put("children", children);
            return out;
        }
        if ("text".equals(kind)) {
            String text = neutralize(toText(expr(
                obj(item.get("value")), scope)), allow);
            state.textTotal += text.codePointCount(0, text.length());
            if (text.isEmpty()) {
                throw errorAt("layout の text が空です。", line);
            }
            out.put("kind", "text");
            out.put("content", text);
            return out;
        }
        if ("separator".equals(kind)) {
            Object visible = layoutOption(item, "visible", scope);
            Object spacing = layoutOption(item, "spacing", scope);
            out.put("kind", "separator");
            out.put("visible", Boolean.valueOf(
                visible == null || truthy(visible)));
            out.put("spacing", spacing == null
                || toText(spacing).isEmpty()
                ? "small" : spacing);
            return out;
        }
        if ("section".equals(kind)) {
            List<Object> children = new ArrayList<Object>();
            for (Object child : list(item, "children")) {
                children.add(layoutItem(obj(child), scope, allow,
                    state));
            }
            Map<String, Object> accessory =
                obj(item.get("accessory"));
            Object accessoryData;
            if (accessory != null && accessory.get("button") != null) {
                state.count += 1;
                accessoryData = layoutButton(
                    obj(accessory.get("button")), scope, allow);
            } else if (accessory != null
                    && accessory.get("item") != null) {
                accessoryData = layoutItem(
                    obj(accessory.get("item")), scope, allow, state);
            } else {
                throw errorAt(
                    "section のアクセサリがありません。", line);
            }
            out.put("kind", "section");
            out.put("children", children);
            out.put("accessory", accessoryData);
            return out;
        }
        if ("thumbnail".equals(kind) || "image".equals(kind)) {
            String what = "thumbnail".equals(kind)
                ? "thumbnail" : "gallery の image";
            String url = toText(expr(obj(item.get("value")), scope));
            checkLayoutUrl(url, line, what);
            Object rawDescription =
                layoutOption(item, "description", scope);
            String description = null;
            if (rawDescription != null) {
                description = neutralize(
                    toText(rawDescription), allow);
                if (description.codePointCount(
                        0, description.length()) > 1024) {
                    throw errorAt(kind
                        + " の description は1024文字以内に"
                        + "してください。", line);
                }
            }
            out.put("kind", kind);
            out.put("url", url);
            out.put("description", description);
            out.put("spoiler", Boolean.valueOf(
                truthy(layoutOption(item, "spoiler", scope))));
            return out;
        }
        if ("gallery".equals(kind)) {
            List<Object> children = new ArrayList<Object>();
            for (Object child : list(item, "children")) {
                children.add(layoutItem(obj(child), scope, allow,
                    state));
            }
            out.put("kind", "gallery");
            out.put("children", children);
            return out;
        }
        if ("action_row".equals(kind)) {
            List<Object> buttons = new ArrayList<Object>();
            for (Object button : list(item, "buttons")) {
                state.count += 1;
                buttons.add(layoutButton(obj(button), scope, allow));
            }
            List<Object> selects = new ArrayList<Object>();
            for (Object sel : list(item, "selects")) {
                state.count += 1;
                selects.add(layoutSelect(obj(sel), scope, allow));
            }
            out.put("kind", "action_row");
            out.put("buttons", buttons);
            out.put("selects", selects);
            return out;
        }
        throw errorAt("知らない layout 部品です。", line);
    }

    // 💡 Components V2レイアウトをPython参照実装と同じ形で評価する
    Map<String, Object> layoutEval(Map<String, Object> layout,
            Map<String, Object> scope, List<Object> allow) {
        if (layout == null) {
            return null;
        }
        LayoutState state = new LayoutState();
        List<Object> items = new ArrayList<Object>();
        for (Object item : list(layout, "items")) {
            items.add(layoutItem(obj(item), scope, allow, state));
        }
        if (state.count > 40) {
            throw errorAt("layout の部品は合計40件までです。",
                lineOf(layout));
        }
        if (state.textTotal > 4000) {
            throw errorAt(
                "layout の text は合計4000文字以内にしてください。",
                lineOf(layout));
        }
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("kind", "layout");
        out.put("items", items);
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
        // 💡 IR v5: 添付記述子と添付クリアを保持する
        List<Object> attachments = new ArrayList<Object>();
        for (Object attachmentValue : list(payload, "attachments")) {
            attachments.add(hostSummary(
                expr(obj(attachmentValue), scope)));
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
        // 💡 layoutが無いときはキー自体を出さない
        if (payload.get("layout") != null) {
            out.put("layout", layoutEval(
                obj(payload.get("layout")), scope, allow));
        }
        out.put("timeout", payload.get("timeout"));
        out.put("owner_only", Boolean.TRUE.equals(payload.get("owner_only")));
        // 🔕 silentは通知抑制の指定（欠落・falseは通常送信）
        out.put("silent", Boolean.TRUE.equals(payload.get("silent")));
        out.put("allow_mentions", allow);
        out.put("allow_targets", targets);
        out.put("attachments", attachments);
        out.put("clear_attachments",
            Boolean.TRUE.equals(payload.get("clear_attachments")));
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
            if (payload.get("layout") != null) {
                action.put("layout", payload.get("layout"));
            }
        }
        return action;
    }

    // 💡 アクションへ載せる安全な要約（秘密値の垂れ流し防止）
    Object hostSummary(Object value) {
        Map<String, Object> map = obj(value);
        if (map != null) {
            Map<String, Object> out =
                new LinkedHashMap<String, Object>();
            for (Map.Entry<String, Object> e : map.entrySet()) {
                String key = e.getKey();
                if ("token".equals(key) || "authorization".equals(key)
                        || "bearer".equals(key)
                        || "secret".equals(key)) {
                    continue;
                }
                out.put(key, hostSummary(e.getValue()));
            }
            return out;
        }
        List<Object> arr = asList(value);
        if (arr != null) {
            List<Object> out = new ArrayList<Object>();
            for (Object item : arr) {
                out.add(hostSummary(item));
            }
            return out;
        }
        if (value == null || value instanceof String
                || value instanceof Number
                || value instanceof Boolean) {
            return value;
        }
        return toText(value);
    }

    // 💡 send等の戻り値（決定的なメッセージ記録）
    private Map<String, Object> messageRecord(
            Map<String, Object> action) {
        messageCounter += 1;
        Map<String, Object> record =
            new LinkedHashMap<String, Object>();
        record.put("id", "dry-run-message-" + messageCounter);
        record.put("content", action.get("text") != null
            ? action.get("text") : "");
        record.put("channel_id", action.get("channel"));
        record.put("embeds", action.get("embeds") != null
            ? action.get("embeds") : new ArrayList<Object>());
        Map<String, Object> payload = obj(action.get("payload"));
        record.put("attachments", payload != null
                && payload.get("attachments") != null
            ? payload.get("attachments") : new ArrayList<Object>());
        return record;
    }

    // 💡 メッセージ送信文を記録し、戻り値用の記録を残す。
    // 💡 実接続で戻り値が要る場合はホストが同期送信する
    private void recordMessage(Map<String, Object> action,
            Map<String, Object> scope) {
        if (host != null && inMessageEffect) {
            Map<String, Object> sent = host.hostMessage(action,
                obj(scope.get("__context__")));
            if (sent != null) {
                lastMessage = sent;
                return;
            }
        }
        actions.add(action);
        lastMessage = messageRecord(action);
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
                + lineSuffix(node), lineOrNull(node));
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

    // 💡 ブロックスコープ（Python参照実装と同じ）。
    // 💡 ブロック内でletし直した既存の名前は外側の値へ戻し、
    // 💡 初めてletした名前は外でも使える。代入はそのまま残る
    void execBlock(List<Object> body, Map<String, Object> scope) {
        Set<String> names = new LinkedHashSet<String>();
        List<Object> stack = new ArrayList<Object>();
        if (body != null) {
            stack.addAll(body);
        }
        while (!stack.isEmpty()) {
            Map<String, Object> node =
                obj(stack.remove(stack.size() - 1));
            if (node == null) {
                continue;
            }
            if ("let".equals(str(node, "op"))) {
                names.add(str(node, "name"));
            }
            for (String attr : Arrays.asList("then", "else", "body",
                    "catch_body", "finally_body")) {
                stack.addAll(list(node, attr));
            }
        }
        Map<String, Object> shadowed =
            new LinkedHashMap<String, Object>();
        for (String name : names) {
            if (scope.containsKey(name)) {
                shadowed.put(name, scope.get(name));
            }
        }
        try {
            if (body != null) {
                for (Object s : body) {
                    stmt(obj(s), scope);
                }
            }
        } finally {
            scope.putAll(shadowed);
        }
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
            recordMessage(action, scope);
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
            recordMessage(action, scope);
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
            execBlock(list(stmt, cond ? "then" : "else"), scope);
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
            throw new Flow("throw", expr(obj(stmt.get("value")), scope),
                lineOrNull(stmt));
        } else if ("try".equals(op)) {
            RuntimeException pending = null;
            try {
                execBlock(list(stmt, "body"), scope);
            } catch (RuntimeException e) {
                boolean control = e instanceof Flow
                    && !"throw".equals(((Flow) e).kind);
                if (control || !Boolean.TRUE.equals(stmt.get("has_catch"))) {
                    pending = e;
                } else {
                    String catchName = str(stmt, "catch_name");
                    if (!catchName.isEmpty()) {
                        scope.put(catchName, catchRecord(e, stmt));
                    }
                    try {
                        execBlock(list(stmt, "catch_body"), scope);
                    } catch (RuntimeException e2) {
                        pending = e2;
                    }
                }
            }
            try {
                execBlock(list(stmt, "finally_body"), scope);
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
            } else if (iterable instanceof String) {
                String text = (String) iterable;
                for (int i = 0; i < text.length();) {
                    int cp = text.codePointAt(i);
                    entries.add(new Object[] {
                        new String(Character.toChars(cp)), null});
                    i += Character.charCount(cp);
                }
            }
            String loopName = str(stmt, "name");
            String valueName = str(stmt, "value_name");
            boolean hadPrevious = scope.containsKey(loopName);
            Object previous = scope.get(loopName);
            boolean hadPreviousValue = !valueName.isEmpty()
                && scope.containsKey(valueName);
            Object previousValue = valueName.isEmpty()
                ? null : scope.get(valueName);
            try {
                for (Object[] entry : entries) {
                    checkStep(stmt);
                    scope.put(loopName, entry[0]);
                    if (!valueName.isEmpty()) {
                        scope.put(valueName, entry[1]);
                    }
                    try {
                        execBlock(list(stmt, "body"), scope);
                    } catch (Flow f) {
                        if ("break".equals(f.kind)) {
                            break;
                        }
                        if (!"continue".equals(f.kind)) {
                            throw f;
                        }
                    }
                }
            } finally {
                if (hadPrevious) {
                    scope.put(loopName, previous);
                } else {
                    scope.remove(loopName);
                }
                if (!valueName.isEmpty()) {
                    if (hadPreviousValue) {
                        scope.put(valueName, previousValue);
                    } else {
                        scope.remove(valueName);
                    }
                }
            }
        } else if ("while".equals(op)) {
            while (truthy(expr(obj(stmt.get("condition")), scope))) {
                checkStep(stmt);
                try {
                    execBlock(list(stmt, "body"), scope);
                } catch (Flow f) {
                    if ("break".equals(f.kind)) {
                        break;
                    }
                    if (!"continue".equals(f.kind)) {
                        throw f;
                    }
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
                        "範囲外です: " + toText(index) + lineSuffix(stmt),
                        lineOrNull(stmt));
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
        } else if ("action".equals(op)) {
            runAction(stmt, scope);
        } else if ("expr".equals(op)) {
            expr(obj(stmt.get("value")), scope);
        } else {
            throw new SabaError(
                "中間表現の命令に対応していません: " + op + lineSuffix(stmt),
                lineOrNull(stmt));
        }
    }

    // 📌 式の評価
    Object expr(Map<String, Object> expr, Map<String, Object> scope) {
        if (expr == null) {
            return null;
        }
        String kind = str(expr, "kind");
        if ("message_effect".equals(kind)) {
            boolean previous = inMessageEffect;
            inMessageEffect = true;
            try {
                stmt(obj(expr.get("stmt")), scope);
            } finally {
                inMessageEffect = previous;
            }
            return lastMessage;
        }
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
                    + suggestion(name, names) + lineSuffix(expr),
                    lineOrNull(expr));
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
            Object target = expr(obj(expr.get("target")), scope);
            List<Object> args = new ArrayList<Object>();
            for (Object argValue : list(expr, "args")) {
                args.add(expr(obj(argValue), scope));
            }
            String methodName = str(expr, "name");
            if ("has_role".equals(methodName)
                    || "has_any_role".equals(methodName)
                    || "has_all_roles".equals(methodName)) {
                return Boolean.valueOf(
                    hasRole(target, args, methodName));
            }
            if ("has_permission".equals(methodName)
                    || "has_any_permission".equals(methodName)
                    || "has_all_permissions".equals(methodName)) {
                return Boolean.valueOf(
                    hasPermission(target, args, methodName));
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
            String propName = str(expr, "name");
            Map<String, Object> m = obj(target);
            // 💡 実フィールド（voice.queue_count・attachment.size等）を
            // 💡 優先し、無いときだけ要素数や *_count を件数として補う
            if (m != null && m.containsKey(propName)) {
                return m.get(propName);
            }
            if (m != null && ("length".equals(propName)
                    || "count".equals(propName)
                    || "size".equals(propName))) {
                return Double.valueOf(m.size());
            }
            if (m != null && propName.endsWith("_count")) {
                List<Object> rows = asList(m.get(
                    propName.substring(0, propName.length() - 6)
                        + "s"));
                return Double.valueOf(rows != null ? rows.size() : 0);
            }
            if (("length".equals(propName) || "count".equals(propName)
                    || "size".equals(propName))
                    && (target instanceof String
                        || target instanceof List)) {
                int size = target instanceof String
                    ? ((String) target).codePointCount(
                        0, ((String) target).length())
                    : ((List<?>) target).size();
                return Double.valueOf(size);
            }
            return m != null ? m.get(propName) : null;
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
            // 💡 添字エラーは本体と同じ文面で、行番号は別に保持する
            Map<String, Object> m = obj(target);
            if (m != null) {
                if (!(index instanceof String)) {
                    throw new SabaError(
                        "レコードのキーは文字列にしてください。",
                        lineOrNull(expr));
                }
                if (!m.containsKey(index)) {
                    throw new SabaError(
                        "レコードにキー " + index + " がありません。",
                        lineOrNull(expr));
                }
                return m.get(index);
            }
            List<Object> arr = asList(target);
            if (arr != null || target instanceof String) {
                // 💡 真偽値は添字に使えない（数値型だけ受ける）
                if (!(index instanceof Number)) {
                    throw new SabaError("添字は整数にしてください。",
                        lineOrNull(expr));
                }
                double number = ((Number) index).doubleValue();
                if (Double.isNaN(number) || Double.isInfinite(number)
                        || number != Math.rint(number)) {
                    throw new SabaError("添字は整数にしてください。",
                        lineOrNull(expr));
                }
                // 💡 文字列はコードポイント単位で数える
                String s = target instanceof String ? (String) target : null;
                int length = arr != null ? arr.size()
                    : s.codePointCount(0, s.length());
                if (number < -length || number >= length) {
                    throw new SabaError(
                        "添字 " + toText(index) + " は範囲外です（"
                            + length + "件）。",
                        lineOrNull(expr));
                }
                int i = (int) number;
                if (i < 0) {
                    i += length;
                }
                if (arr != null) {
                    return arr.get(i);
                }
                int offset = s.offsetByCodePoints(0, i);
                return new String(Character.toChars(s.codePointAt(offset)));
            }
            throw new SabaError(
                "添字を使えるのはリスト・文字列・レコードです。",
                lineOrNull(expr));
        }
        if ("binary".equals(kind)) {
            return binary(expr, scope);
        }
        if ("call".equals(kind)) {
            return call(expr, scope);
        }
        throw new SabaError(
            "中間表現の式に対応していません: " + kind + lineSuffix(expr),
            lineOrNull(expr));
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
            "中間表現の演算子に対応していません: " + op + lineSuffix(expr),
            lineOrNull(expr));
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
                    + lineSuffix(expr), lineOrNull(expr));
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
            // 💡 nullも0として数える（Python版と同じ）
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
            List<Object> entries = asList(
                historiesFor(historyName).get(historyName));
            if (entries == null) {
                entries = new ArrayList<Object>();
                historiesFor(historyName).put(historyName, entries);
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
            List<Object> all = asList(
                historiesFor(historyName).get(historyName));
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
        if (HOST_BUILTINS.contains(name)) {
            return hostBuiltin(name, args, scope, expr);
        }
        Object pure = pureBuiltin(name, args);
        if (pure != PURE_MISSING) {
            return pure;
        }
        Map<String, Object> fn = functions.get(name);
        if (fn != null) {
            if (callDepth >= MAX_CALL_DEPTH) {
                throw new SabaError("関数の呼び出しが深すぎるため止めました。"
                    + "再帰の条件を確認してください。" + lineSuffix(expr),
                    lineOrNull(expr));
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
            "to_text", "to_string", "format_number", "replace_dict",
            "apply_dictionary", "round_number",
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
            "is_today", "time_until", "duration_text",
            "random_int", "random_number", "chance", "choice",
            "random_choice", "shuffle"));
        known.addAll(HOST_BUILTINS);
        known.addAll(functions.keySet());
        throw new SabaError("中間表現の組み込みに対応していません: " + name
            + "。" + suggestion(name, known)
            + "Python版ではそのまま実行できます。" + lineSuffix(expr),
            lineOrNull(expr));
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

    // 💡 現在時刻。dry-runでは固定し、実行系同士でそろえる
    Instant nowInstant() {
        return dryRun
            ? Instant.parse("2026-01-01T00:00:00Z") : Instant.now();
    }

    // 💡 bot宣言のタイムゾーン（既定はAsia/Tokyo）
    String botTimezone() {
        String zone = str(bot(), "timezone");
        return zone.isEmpty() ? "Asia/Tokyo" : zone;
    }

    // 💡 乱数。Python版と同じ手順で0以上1未満を返す
    double nextRandom() {
        long mask = 0xffffffffL;
        rngState = (rngState + 0x6D2B79F5L) & mask;
        long value = rngState;
        value = ((value ^ (value >> 15)) * (value | 1)) & mask;
        value ^= (value + (((value ^ (value >> 7))
            * (value | 61)) & mask)) & mask;
        value &= mask;
        return ((value ^ (value >> 14)) & mask) / 4294967296.0;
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
        if ("replace_dict".equals(name)
                || "apply_dictionary".equals(name)) {
            if (argc != 2) {
                return PURE_MISSING;
            }
            // 💡 最長一致で置換し、置換結果は再置換しない
            String source = toText(args.get(0));
            Map<String, Object> mapping = obj(args.get(1));
            List<String[]> entries = new ArrayList<String[]>();
            if (mapping != null) {
                for (Map.Entry<String, Object> e
                        : mapping.entrySet()) {
                    if (!e.getKey().isEmpty()) {
                        entries.add(new String[] {
                            e.getKey(), toText(e.getValue())});
                    }
                }
            }
            if (entries.size() > 1000) {
                throw new SabaError(
                    "replace_dict の辞書は1000件までです。");
            }
            entries.sort((a, b) -> Integer.compare(
                b[0].codePointCount(0, b[0].length()),
                a[0].codePointCount(0, a[0].length())));
            StringBuilder result = new StringBuilder();
            int index = 0;
            while (index < source.length()) {
                String[] hit = null;
                for (String[] entry : entries) {
                    if (source.startsWith(entry[0], index)) {
                        hit = entry;
                        break;
                    }
                }
                if (hit != null) {
                    result.append(hit[1]);
                    index += hit[0].length();
                } else {
                    int cp = source.codePointAt(index);
                    result.appendCodePoint(cp);
                    index += Character.charCount(cp);
                }
            }
            return result.toString();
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
            List<Object> items = asList(args.get(0));
            if (items == null && args.get(0) != null) {
                throw new SabaError("join の引数が正しくありません。");
            }
            StringBuilder b = new StringBuilder();
            boolean first = true;
            for (Object item : items == null
                    ? new ArrayList<Object>() : items) {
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
        // 📌 乱数の組み込み（dry-runでは種を固定する）
        if ("random_int".equals(name) && argc == 2) {
            double low = num(args.get(0));
            double high = num(args.get(1));
            if (low != Math.rint(low) || high != Math.rint(high)) {
                throw new SabaError(
                    "random_int の引数は整数にしてください。");
            }
            if (low > high) {
                throw new SabaError(
                    "random_int は小さい順に書いてください"
                        + "（例: random_int(1, 6)）。");
            }
            return Double.valueOf(
                (long) (low + nextRandom() * (high - low + 1)));
        }
        if ("random_number".equals(name) && (argc == 0 || argc == 2)) {
            if (argc == 0) {
                return Double.valueOf(nextRandom());
            }
            double low = num(args.get(0));
            double high = num(args.get(1));
            if (low > high) {
                throw new SabaError(
                    "random_number は小さい順に書いてください。");
            }
            return Double.valueOf(low + nextRandom() * (high - low));
        }
        if ("chance".equals(name) && argc == 1) {
            double probability = num(args.get(0));
            if (probability < 0 || probability > 1) {
                throw new SabaError(
                    "chance は0〜1の割合で書いてください"
                        + "（例: chance(0.05)）。");
            }
            return Boolean.valueOf(nextRandom() < probability);
        }
        if (("choice".equals(name) || "random_choice".equals(name))
                && argc == 1) {
            List<Object> items = asList(args.get(0));
            if (items == null) {
                throw new SabaError(
                    name + " の引数はリストにしてください。");
            }
            if (items.isEmpty()) {
                throw new SabaError(name + " のリストが空です。");
            }
            return items.get(
                (int) (nextRandom() * items.size()));
        }
        if ("shuffle".equals(name) && argc == 1) {
            List<Object> items = asList(args.get(0));
            if (items == null) {
                throw new SabaError(
                    "shuffle の引数はリストにしてください。");
            }
            List<Object> out = new ArrayList<Object>(items);
            for (int i = out.size() - 1; i > 0; i--) {
                int other = (int) (nextRandom() * (i + 1));
                Object tmp = out.get(i);
                out.set(i, out.get(other));
                out.set(other, tmp);
            }
            return out;
        }
        // 📌 日時の組み込み
        if ("now".equals(name) || "now_text".equals(name)
                || "today".equals(name) || "current_time".equals(name)) {
            if (argc > 1) {
                return PURE_MISSING;
            }
            Map<String, Object> record = datetimeRecord(nowInstant(),
                argc > 0 ? toText(args.get(0)) : botTimezone());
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
                return Double.valueOf(Math.floorDiv(
                    nowInstant().toEpochMilli(), 1000L));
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
                datetimeRecord(nowInstant(), zone).get("date")));
        }
        if ("time_until".equals(name)) {
            return argc == 1 ? Double.valueOf((long) (
                (parseMoment(args.get(0), "Asia/Tokyo").toEpochMilli()
                    - nowInstant().toEpochMilli()) / 1000.0))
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

    // 💡 制限判定を挟めるようハンドラ宣言1件だけ実行する
    void runHandlerDecl(Map<String, Object> handler,
            Map<String, Object> context) {
        runBody(list(handler, "body"), scope(context));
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
            applyOptions(cmd, options, scope, true);
            runBody(list(cmd, "body"), scope);
            saveStore();
            return;
        }
        throw new SabaError(
            "コマンドがありません: " + name + "。" + suggestion(name, names));
    }

    private void applyOptions(Map<String, Object> cmd,
            Map<String, Object> options, Map<String, Object> scope,
            boolean nullOptional) {
        for (Object oValue : list(cmd, "options")) {
            Map<String, Object> o = obj(oValue);
            if (o == null) {
                continue;
            }
            if (options.containsKey(str(o, "name"))) {
                scope.put(str(o, "name"), options.get(str(o, "name")));
            } else if (Boolean.TRUE.equals(o.get("has_default"))) {
                scope.put(str(o, "name"), cloneValue(o.get("default")));
            } else if (nullOptional) {
                // 💡 slashは任意オプションをnullで渡す（Python版と同じ）
                scope.put(str(o, "name"), null);
            }
            // 💡 prefixはdefaultなし任意オプションを入れない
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
            applyOptions(cmd, options, scope, false);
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

    // 💡 オートコンプリート候補（関数を実評価する）
    List<Object> runAutocomplete(String functionName,
            List<Object> args, Map<String, Object> context) {
        Map<String, Object> fn = functions.get(functionName);
        if (fn == null) {
            throw new SabaError(
                "オートコンプリート関数がありません: " + functionName);
        }
        Map<String, Object> scope = scope(context);
        List<Object> params = list(fn, "params");
        for (int i = 0; i < params.size(); i++) {
            scope.put(toText(params.get(i)),
                i < args.size() ? args.get(i) : null);
        }
        try {
            for (Object stmtValue : list(fn, "body")) {
                stmt(obj(stmtValue), scope);
            }
        } catch (Flow f) {
            if ("return".equals(f.kind)) {
                List<Object> values = asList(f.value);
                return values != null ? values
                    : new ArrayList<Object>();
            }
            throw f;
        }
        return new ArrayList<Object>();
    }

    // 💡 per_guild scheduleを参加ギルドごとに実行する
    void runSchedulePerGuild(String name,
            List<Map<String, Object>> guilds,
            Map<String, Object> baseContext) {
        Map<String, Object> decl = null;
        for (Object scValue : list(ir, "schedules")) {
            Map<String, Object> sc = obj(scValue);
            if (sc != null && name.equals(str(sc, "name"))) {
                decl = sc;
            }
        }
        if (decl == null) {
            throw new SabaError("scheduleがありません: " + name);
        }
        if (!Boolean.TRUE.equals(decl.get("per_guild"))) {
            runSchedule(name, baseContext);
            return;
        }
        for (Map<String, Object> guild : guilds) {
            Map<String, Object> ctx =
                new LinkedHashMap<String, Object>(baseContext);
            ctx.put("guild", guild);
            runBody(list(decl, "body"), scope(ctx));
        }
        saveStore();
    }

    // 📌 IR v5ホスト境界（env・http・Discord操作・検索系）
    // 💡 Python版HOST_BUILTINSと同じ名前集合にする
    static final Set<String> HOST_BUILTINS =
        new LinkedHashSet<String>(Arrays.asList(
            "env", "env_list", "env_set", "env_clear",
            "env_list_add", "env_list_remove", "env_list_reset",
            "http_get", "http_post", "http_put", "http_patch",
            "http_delete", "http_head", "http_request",
            "find_channel", "find_role", "find_member",
            "fetch_member", "search_members", "list_members",
            "role_members", "list_roles", "search_roles",
            "list_channels", "search_channels", "list_categories",
            "fetch_message", "fetch_messages", "search_messages",
            "purge_messages", "create_channel", "create_role",
            "create_dm", "open_dm", "create_invite", "list_invites",
            "create_webhook", "list_webhooks", "create_thread",
            "create_forum_post", "list_threads", "find_thread",
            "create_forum_tag", "list_forum_tags", "start_stage",
            "stage_instance", "create_scheduled_event",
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
            "is_bot_owner", "bot_owner_ids",
            "list_channel_overwrites", "channel_overwrite",
            "session_set", "session_get", "session_exists",
            "session_delete", "session_keys", "invite_join",
            "invite_leave", "invite_snapshot", "invite_stats",
            "invite_stats_for", "store_entries", "store_sum",
            "store_count", "top_members",
            "tts_speakers", "transcribe_file",
            "delete_recording", "make_image", "process_image",
            "overlay_image", "frame_image", "make_quote_image", "make_quote_image", "image_info",
            "run_external"));

    private static int lineOf(Map<String, Object> node) {
        Object line = node == null ? null : node.get("line");
        return line instanceof Number
            ? ((Number) line).intValue() : 1;
    }

    private static SabaError errorAt(String message, int line) {
        return new SabaError(message + "（" + line + "行目）",
            Integer.valueOf(line));
    }

    private List<String> botStringList(String key) {
        List<String> out = new ArrayList<String>();
        for (Object value : list(bot(), key)) {
            out.add(toText(value));
        }
        return out;
    }

    // 🔐 秘密情報らしい環境変数名かどうか
    static boolean isSecretEnvName(String name) {
        Set<String> names = new LinkedHashSet<String>(Arrays.asList(
            "DATABASE_URL", "REDIS_URL", "AMQP_URL", "MONGODB_URI",
            "MONGO_URL", "MYSQL_URL", "POSTGRES_URL",
            "POSTGRESQL_URL"));
        String upper = name.toUpperCase(java.util.Locale.ROOT);
        if (names.contains(upper)) {
            return true;
        }
        Set<String> parts = new LinkedHashSet<String>(Arrays.asList(
            "TOKEN", "SECRET", "PASSWORD", "PASSWD", "PRIVATE",
            "CREDENTIAL", "CREDENTIALS", "KEY", "AUTH", "SESSION",
            "COOKIE", "BEARER", "DSN", "OAUTH", "JWT"));
        for (String part : upper.split("_")) {
            if (parts.contains(part)) {
                return true;
            }
        }
        return false;
    }

    private static List<String> parseEnvList(String value) {
        List<String> out = new ArrayList<String>();
        if (value == null) {
            return out;
        }
        for (String part : value.trim().split("[,\\s]+")) {
            if (!part.isEmpty()) {
                out.add(part);
            }
        }
        return out;
    }

    private static Map<String, Object> emptyEnvOverride() {
        Map<String, Object> state =
            new LinkedHashMap<String, Object>();
        state.put("has_set", Boolean.FALSE);
        state.put("set", "");
        state.put("add", new ArrayList<Object>());
        state.put("remove", new ArrayList<Object>());
        return state;
    }

    // 💡 上書き状態を検査してそろえる。壊れていればエラーにする
    private Map<String, Object> normalizeEnvOverride(Object raw,
            String envName, int line) {
        if (raw == null) {
            return emptyEnvOverride();
        }
        Map<String, Object> map = obj(raw);
        Object hasSet = map == null ? null : map.get("has_set");
        Object value = map == null ? null : map.get("set");
        if (map == null
                || (hasSet != null && !(hasSet instanceof Boolean))
                || (value != null && !(value instanceof String))
                || (value instanceof String
                    && ((String) value).length() > 4000)) {
            throw errorAt("環境変数 " + envName
                + " の上書き状態が壊れています。", line);
        }
        Map<String, Object> state = emptyEnvOverride();
        state.put("has_set", Boolean.TRUE.equals(hasSet));
        state.put("set", value instanceof String ? value : "");
        List<Object> add = new ArrayList<Object>();
        for (Object item : list(map, "add")) {
            if (!(item instanceof String)
                    || ((String) item).isEmpty()
                    || ((String) item).length() > 200) {
                throw errorAt("環境変数 " + envName
                    + " の上書き状態が壊れています。", line);
            }
            if (!add.contains(item)) {
                add.add(item);
            }
        }
        List<Object> remove = new ArrayList<Object>();
        for (Object item : list(map, "remove")) {
            if (!(item instanceof String)
                    || ((String) item).isEmpty()
                    || ((String) item).length() > 200) {
                throw errorAt("環境変数 " + envName
                    + " の上書き状態が壊れています。", line);
            }
            if (!remove.contains(item) && !add.contains(item)) {
                remove.add(item);
            }
        }
        if (list(map, "add").size() > 1000
                || list(map, "remove").size() > 1000
                || (map.get("add") != null
                    && asList(map.get("add")) == null)
                || (map.get("remove") != null
                    && asList(map.get("remove")) == null)) {
            throw errorAt("環境変数 " + envName
                + " の上書き状態が壊れています。", line);
        }
        state.put("add", add);
        state.put("remove", remove);
        return state;
    }

    private String envName(String name, List<Object> args, int line) {
        Object raw = args.isEmpty() ? null : args.get(0);
        if (!(raw instanceof String) || ((String) raw).isEmpty()) {
            throw errorAt(name
                + " の1番目は環境変数名の固定文字列にしてください。",
                line);
        }
        String envName = (String) raw;
        if (isSecretEnvName(envName)) {
            throw errorAt("環境変数 " + envName
                + " は秘密情報らしい名前のため読めません。", line);
        }
        if (!botStringList("env_allow").contains(envName)) {
            throw errorAt("環境変数 " + envName
                + " は bot 宣言の env allow にありません。", line);
        }
        return envName;
    }

    private Map<String, Object> envState(String envName, int line) {
        if (!botStringList("env_override").contains(envName)) {
            return null;
        }
        if ((sharedStorePath == null || sharedStorePath.isEmpty())
                && !dryRun) {
            throw errorAt("環境変数 " + envName
                + " の上書き保存先が指定されていません。"
                + "SABA_SHARED_STORE_PATH で共有先を指定してください。",
                line);
        }
        Map<String, Object> all =
            obj(sharedData.get("__env_override__"));
        return normalizeEnvOverride(
            all == null ? null : all.get(envName), envName, line);
    }

    private static List<Object> effectiveEnvList(
            List<String> base, Map<String, Object> state) {
        Set<String> removed = new LinkedHashSet<String>();
        for (Object item : list(state, "remove")) {
            removed.add(toText(item));
        }
        List<Object> out = new ArrayList<Object>();
        for (String item : base) {
            if (!removed.contains(item) && !out.contains(item)) {
                out.add(item);
            }
        }
        for (Object item : list(state, "add")) {
            if (!out.contains(item)) {
                out.add(item);
            }
        }
        return out;
    }

    // 💡 ロール保持判定（文脈のroles/role_idsを実判定する）
    boolean hasRole(Object target, List<Object> args, String name) {
        Map<String, Object> map = obj(target);
        if (map == null) {
            return false;
        }
        Set<String> held = new LinkedHashSet<String>();
        for (Object role : list(map, "roles")) {
            Map<String, Object> roleMap = obj(role);
            held.add(toText(roleMap != null
                ? roleMap.get("id") : role));
        }
        for (Object role : list(map, "role_ids")) {
            held.add(toText(role));
        }
        List<String> wanted = new ArrayList<String>();
        for (Object arg : args) {
            Map<String, Object> argMap = obj(arg);
            wanted.add(toText(argMap != null
                ? argMap.get("id") : arg));
        }
        if ("has_all_roles".equals(name)) {
            return held.containsAll(wanted);
        }
        for (String item : wanted) {
            if (held.contains(item)) {
                return true;
            }
        }
        return false;
    }

    // 💡 権限判定（administratorは全権限として扱う）
    boolean hasPermission(Object target, List<Object> args,
            String name) {
        Map<String, Object> map = obj(target);
        if (map == null) {
            return false;
        }
        Set<String> held = new LinkedHashSet<String>();
        for (Object value : list(map, "permissions")) {
            held.add(toText(value));
        }
        if (held.contains("administrator")) {
            return true;
        }
        List<String> wanted = new ArrayList<String>();
        for (Object arg : args) {
            wanted.add(toText(arg));
        }
        if ("has_all_permissions".equals(name)) {
            return held.containsAll(wanted);
        }
        for (String item : wanted) {
            if (held.contains(item)) {
                return true;
            }
        }
        return false;
    }

    // 💡 Discord操作文。実接続はホスト、dry-runはaction記録
    private void runAction(Map<String, Object> stmt,
            Map<String, Object> scope) {
        String name = str(stmt, "name");
        int line = lineOf(stmt);
        if ("leave_guild".equals(name)
                && !truthy(bot().get("guild_leave"))) {
            throw errorAt("leave_guild には bot 宣言の "
                + "guild_leave enabled が必要です。", line);
        }
        List<Object> args = new ArrayList<Object>();
        for (Object argValue : list(stmt, "args")) {
            args.add(expr(obj(argValue), scope));
        }
        Map<String, Object> options =
            new LinkedHashMap<String, Object>();
        Map<String, Object> rawOptions = obj(stmt.get("options"));
        if (rawOptions != null) {
            for (Map.Entry<String, Object> e
                    : rawOptions.entrySet()) {
                options.put(e.getKey(),
                    expr(obj(e.getValue()), scope));
            }
        }
        Map<String, Object> payload = stmt.get("payload") != null
            ? payload(stmt.get("payload"), scope) : null;
        if (isVoiceAction(name)) {
            runVoiceAction(name, args, options, scope, line);
            return;
        }
        if (host != null) {
            host.hostAction(name, args, options, payload,
                obj(scope.get("__context__")), line);
            return;
        }
        Map<String, Object> action =
            new LinkedHashMap<String, Object>();
        action.put("kind", "action");
        action.put("name", name);
        action.put("args", hostSummary(args));
        action.put("options", hostSummary(options));
        actions.add(action);
    }

    // 📌 音声操作（共通音声サイドカーへ委譲する）
    // 💡 正規形はVOICE_SIDECAR.mdとPython版voice_spec.pyが正本。
    // 💡 dry-run記録はkind,name,guild_id,channel_id,args,optionsの順で、
    // 💡 optionsの省略項目も既定値で必ず出す。実接続の委譲本文は
    // 💡 正規形からkindを除いた形をPOST /v1/voiceへ送る
    private static final Set<String> VOICE_ACTIONS =
        new LinkedHashSet<String>(Arrays.asList(
            "join_voice", "leave_voice", "play", "speak",
            "pause_playback", "resume_playback", "stop_playback",
            "start_recording", "stop_recording",
            "start_video", "stop_video"));

    // 💡 音声系のホスト境界組み込み
    private static final Set<String> VOICE_BUILTINS =
        new LinkedHashSet<String>(Arrays.asList(
            "tts_speakers", "transcribe_file", "delete_recording"));

    // 💡 音声操作かどうか
    static boolean isVoiceAction(String name) {
        return VOICE_ACTIONS.contains(name);
    }

    // 💡 音声系組み込みかどうか
    static boolean isVoiceBuiltin(String name) {
        return VOICE_BUILTINS.contains(name);
    }

    // 💡 宣言値が有効かどうか（真偽・enabled付きレコード・文字列）
    private static boolean declEnabled(Object value) {
        if (value instanceof Boolean) {
            return ((Boolean) value).booleanValue();
        }
        if (value instanceof String) {
            String text = ((String) value).trim()
                .toLowerCase(java.util.Locale.ROOT);
            return "enabled".equals(text) || "true".equals(text)
                || "on".equals(text) || "yes".equals(text);
        }
        Map<String, Object> map = obj(value);
        if (map != null) {
            return !map.containsKey("enabled")
                || truthy(map.get("enabled"));
        }
        return false;
    }

    // 💡 voice_recording宣言が有効かどうか
    private boolean voiceRecordingDeclared() {
        Map<String, Object> bot = bot();
        return bot.containsKey("voice_recording")
            && declEnabled(bot.get("voice_recording"));
    }

    // 💡 順序付きレコードを作る
    private static Map<String, Object> voiceMap(Object... pairs) {
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        for (int i = 0; i + 1 < pairs.length; i += 2) {
            out.put(toText(pairs[i]), pairs[i + 1]);
        }
        return out;
    }

    // 💡 メンバー要約（id、name、botの順）
    private static Map<String, Object> memberSummary(Object value) {
        Map<String, Object> member = obj(value);
        if (member == null) {
            return null;
        }
        return voiceMap("id", str(member, "id"),
            "name", str(member, "name"),
            "bot", Boolean.valueOf(truthy(member.get("bot"))));
    }

    // 💡 チャンネル要約（id、name、type、membersの順）
    private static Map<String, Object> channelSummary(Object value) {
        Map<String, Object> channel = obj(value);
        if (channel == null) {
            return null;
        }
        List<Object> members = new ArrayList<Object>();
        for (Object item : list(channel, "members")) {
            Map<String, Object> summary = memberSummary(item);
            if (summary != null) {
                members.add(summary);
            }
        }
        return voiceMap("id", str(channel, "id"),
            "name", str(channel, "name"),
            "type", str(channel, "type"),
            "members", members);
    }

    // 💡 voice状態の初期値（項目順は仕様どおり）
    static Map<String, Object> initialVoiceStatus() {
        return voiceMap(
            "connected", Boolean.FALSE,
            "playing", Boolean.FALSE,
            "paused", Boolean.FALSE,
            "channel", null,
            "queue_count", Double.valueOf(0),
            "current", "",
            "recording", Boolean.FALSE,
            "transcribing", Boolean.FALSE,
            "listening", Boolean.FALSE,
            "streaming", Boolean.FALSE,
            "stream", "");
    }

    // 💡 正規アクションをvoice状態へ反映する
    private static void applyVoiceAction(
            Map<String, Object> status, List<String> queue,
            Map<String, Object> action, Object channel) {
        String name = str(action, "name");
        Map<String, Object> options = obj(action.get("options"));
        List<Object> args = list(action, "args");
        if ("join_voice".equals(name)) {
            boolean listen = options != null
                && truthy(options.get("listen"));
            if (truthy(status.get("connected"))
                    && truthy(status.get("listening")) != listen) {
                queue.clear();
                status.put("current", "");
                status.put("paused", Boolean.FALSE);
            }
            status.put("connected", Boolean.TRUE);
            status.put("listening", Boolean.valueOf(listen));
            if (obj(channel) != null) {
                status.put("channel", channelSummary(channel));
            }
        } else if ("leave_voice".equals(name)) {
            queue.clear();
            status.putAll(initialVoiceStatus());
        } else if ("play".equals(name) || "speak".equals(name)) {
            String current = args.isEmpty() ? ""
                : toText(args.get(0));
            if (str(status, "current").isEmpty()) {
                status.put("current", current);
            } else {
                queue.add(current);
            }
        } else if ("pause_playback".equals(name)) {
            if (!str(status, "current").isEmpty()) {
                status.put("paused", Boolean.TRUE);
            }
        } else if ("resume_playback".equals(name)) {
            status.put("paused", Boolean.FALSE);
        } else if ("stop_playback".equals(name)) {
            queue.clear();
            status.put("current", "");
            status.put("paused", Boolean.FALSE);
        } else if ("start_recording".equals(name)) {
            status.put("recording", Boolean.TRUE);
        } else if ("stop_recording".equals(name)) {
            status.put("recording", Boolean.FALSE);
            status.put("transcribing", Boolean.FALSE);
        } else if ("start_video".equals(name)) {
            status.put("streaming", Boolean.TRUE);
            status.put("stream", args.isEmpty() ? ""
                : toText(args.get(0)));
        } else if ("stop_video".equals(name)) {
            status.put("streaming", Boolean.FALSE);
            status.put("stream", "");
        }
        status.put("queue_count", Double.valueOf(queue.size()));
        status.put("playing", Boolean.valueOf(
            !str(status, "current").isEmpty()
                && !truthy(status.get("paused"))));
    }

    // 💡 読み上げ用に文章を整える（Python版clean_speech_textと同等）
    private static String cleanSpeechText(String text) {
        String out = Pattern.compile("<a?:([A-Za-z0-9_]+):\\d+>")
            .matcher(text).replaceAll("$1");
        out = Pattern.compile("<@[!&]?\\d+>|<#\\d+>")
            .matcher(out).replaceAll("メンション");
        out = Pattern.compile("https?://\\S+")
            .matcher(out).replaceAll("リンク");
        out = out.replace("@everyone", "全員")
            .replace("@here", "ここにいる人");
        StringBuilder joined = new StringBuilder();
        boolean pendingSpace = false;
        for (int i = 0; i < out.length();) {
            int cp = out.codePointAt(i);
            i += Character.charCount(cp);
            if (Character.isWhitespace(cp)
                    || Character.isSpaceChar(cp)) {
                pendingSpace = joined.length() > 0;
            } else {
                if (pendingSpace) {
                    joined.append(' ');
                    pendingSpace = false;
                }
                joined.appendCodePoint(cp);
            }
        }
        return joined.toString();
    }

    // 💡 メンション無効化（Python版sanitize_mentionsと同等）
    private static String sanitizeMentionsText(String text) {
        String out = text.replace("@everyone", "@\u200beveryone")
            .replace("@here", "@\u200bhere");
        return Pattern.compile("<@&(\\d+)>").matcher(out)
            .replaceAll("<@\u200b&$1>");
    }

    // 💡 文章を上限以内へ分ける（Python版split_speechと同等）
    private static List<String> splitSpeech(String text, int limit) {
        List<String> chunks = new ArrayList<String>();
        String rest = text;
        if (rest.codePointCount(0, rest.length()) <= limit) {
            if (!rest.isEmpty()) {
                chunks.add(rest);
            }
            return chunks;
        }
        while (rest.codePointCount(0, rest.length()) > limit) {
            int windowEnd = rest.offsetByCodePoints(0, limit);
            String window = rest.substring(0, windowEnd);
            int cut = -1;
            for (String mark : Arrays.asList(
                    "。", "！", "？", "!", "?", "、", " ", "\n")) {
                int found = window.lastIndexOf(mark);
                if (found >= 0) {
                    int foundCp = window.codePointCount(0, found);
                    if (foundCp > cut) {
                        cut = foundCp;
                    }
                }
            }
            if (cut < limit / 3) {
                cut = limit - 1;
            }
            int cutEnd = rest.offsetByCodePoints(0, cut + 1);
            String chunk = rest.substring(0, cutEnd).trim();
            if (!chunk.isEmpty()) {
                chunks.add(chunk);
            }
            rest = rest.substring(cutEnd).trim();
        }
        if (!rest.isEmpty()) {
            chunks.add(rest);
        }
        chunks.removeIf(String::isEmpty);
        return chunks;
    }

    // 💡 数値として読む（数値文字列・真偽もPython版と同じく受ける）
    private static double voiceNumber(Object value) {
        if (value == null || obj(value) != null
                || asList(value) != null) {
            return Double.NaN;
        }
        return asFloat(value);
    }

    // 💡 音声ファイルの相対パスを検査する
    private static String checkAudioPath(String text, int line) {
        String path = text.trim();
        if (path.contains("://") || path.startsWith("http:")
                || path.startsWith("https:")) {
            throw errorAt("play ではURLを再生できません。"
                + "Botフォルダへ置いた音声ファイルの"
                + "相対パスを指定してください。", line);
        }
        String normalized = path.replace('\\', '/');
        boolean parent = false;
        for (String part : normalized.split("/")) {
            if ("..".equals(part)) {
                parent = true;
            }
        }
        if (normalized.isEmpty() || normalized.startsWith("/")
                || normalized.startsWith("~") || parent) {
            throw errorAt("play のパスはBotフォルダ内の"
                + "相対パスにしてください"
                + "（例: audio/chime.mp3）。", line);
        }
        String suffix = "";
        int dot = normalized.lastIndexOf('.');
        if (dot >= 0) {
            suffix = normalized.substring(dot)
                .toLowerCase(java.util.Locale.ROOT);
        }
        if (!Arrays.asList(".mp3", ".wav", ".ogg", ".opus",
                ".m4a", ".flac", ".webm").contains(suffix)) {
            throw errorAt("play できるのは mp3、wav、ogg、"
                + "opus、m4a、flac、webm ファイルです。", line);
        }
        return normalized;
    }

    // 💡 動画ファイルの相対パスを検査する（playと同じ決め）
    private static String checkVideoPath(String text, int line) {
        String path = text.trim();
        if (path.contains("://") || path.startsWith("http:")
                || path.startsWith("https:")) {
            throw errorAt("start_video ではURLを配信できません。"
                + "Botフォルダへ置いた動画ファイルの"
                + "相対パスを指定してください。", line);
        }
        String normalized = path.replace('\\', '/');
        boolean parent = false;
        for (String part : normalized.split("/")) {
            if ("..".equals(part)) {
                parent = true;
            }
        }
        if (normalized.isEmpty() || normalized.startsWith("/")
                || normalized.startsWith("~") || parent) {
            throw errorAt("start_video のパスはBotフォルダ内の"
                + "相対パスにしてください"
                + "（例: video/clip.mp4）。", line);
        }
        String suffix = "";
        int dot = normalized.lastIndexOf('.');
        if (dot >= 0) {
            suffix = normalized.substring(dot)
                .toLowerCase(java.util.Locale.ROOT);
        }
        if (!Arrays.asList(".mp4", ".mov", ".webm", ".mkv")
                .contains(suffix)) {
            throw errorAt("start_video できるのは mp4、mov、"
                + "webm、mkv ファイルです。", line);
        }
        return path;
    }

    // 💡 読み上げ上限と超過時の扱い（宣言なしは既定200文字・error）
    private Object[] speechLimit(Map<String, String> environ) {
        Map<String, Object> bot = bot();
        Object max = bot.get("speech_max_chars");
        String onExceed = str(bot, "speech_on_exceed");
        Map<String, Object> speech = obj(bot.get("speech"));
        if (speech != null) {
            Object inner = speech.get("max_chars") != null
                ? speech.get("max_chars")
                : speech.get("speech_max_chars");
            if (inner instanceof Number) {
                max = inner;
            }
            if (!str(speech, "on_exceed").isEmpty()) {
                onExceed = str(speech, "on_exceed");
            }
        }
        int limit = 200;
        if (max instanceof Number) {
            long value = ((Number) max).longValue();
            if (value >= 1 && value <= 2000) {
                limit = (int) value;
            }
        }
        // 💡 実接続では環境変数が優先する（dry-runでは読まない）
        if (environ != null) {
            String raw = environ.get("SABA_TTS_MAX_CHARS");
            if (raw != null) {
                try {
                    long value = Long.parseLong(raw.trim());
                    if (value >= 1 && value <= 2000) {
                        limit = (int) value;
                    }
                } catch (NumberFormatException ignored) {
                    // 💡 読めない値は宣言側の上限を使う
                }
            }
        }
        if (!"truncate".equals(onExceed)
                && !"split".equals(onExceed)) {
            onExceed = "error";
        }
        return new Object[] {Integer.valueOf(limit), onExceed};
    }

    // 💡 言語コードを検査する（空文字は自動判定）
    private static String checkLanguage(String text, int line) {
        String language = text.trim();
        if (language.isEmpty()) {
            return language;
        }
        if (!language.matches(
                "[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})?")) {
            throw errorAt("文字起こしの language は \"ja\" のような"
                + "言語コードにしてください。", line);
        }
        return language;
    }

    // 💡 正規アクション1件を作る（フィールド順は仕様どおり）
    private static Map<String, Object> voiceRecord(String name,
            String guildId, Object channelId, List<Object> args,
            Map<String, Object> options) {
        return voiceMap("kind", "action", "name", name,
            "guild_id", guildId, "channel_id", channelId,
            "args", args, "options", options);
    }

    // 📌 音声操作を正規形へそろえる
    // 💡 戻り値は（記録、参加先チャンネル）の列。告知sendが先頭
    private List<Object[]> normalizeVoiceAction(String name,
            String guildId, List<Object> args,
            Map<String, Object> options, Object noticeChannel,
            int queueCount, Map<String, String> environ, int line) {
        if (guildId == null || guildId.isEmpty()
                || "dm".equals(guildId)) {
            throw errorAt(name + " はサーバー内だけで使えます。",
                line);
        }
        Map<String, Object> bot = bot();
        if (bot.containsKey("intents")) {
            boolean has = false;
            for (Object item : list(bot, "intents")) {
                if ("guild_voice_states".equals(toText(item))) {
                    has = true;
                }
            }
            if (!has) {
                throw errorAt(name + " には bot 宣言の intents に "
                    + "guild_voice_states が必要です。", line);
            }
        }
        List<String> allowed;
        if ("join_voice".equals(name)) {
            allowed = Arrays.asList("listen", "reason");
        } else if ("play".equals(name)) {
            allowed = Arrays.asList("volume", "loop");
        } else if ("speak".equals(name)) {
            allowed = Arrays.asList("speaker", "rate", "volume");
        } else if ("start_recording".equals(name)) {
            allowed = Arrays.asList("consent_notice",
                "notice_channel", "max_seconds", "language",
                "transcribe", "keep_recording");
        } else if ("stop_recording".equals(name)) {
            allowed = Arrays.asList("transcribe", "keep_recording");
        } else if ("start_video".equals(name)) {
            allowed = Arrays.asList("loop");
        } else {
            allowed = new ArrayList<String>();
        }
        for (String key : options.keySet()) {
            if (!allowed.contains(key)) {
                List<String> names =
                    new ArrayList<String>(allowed);
                Collections.sort(names);
                throw errorAt(name + " に " + key
                    + " は書けません。使えるのは "
                    + (names.isEmpty() ? "なし"
                        : String.join("、", names))
                    + " です。", line);
            }
        }
        Object arg0 = args.isEmpty() ? null : args.get(0);
        List<Object[]> out = new ArrayList<Object[]>();
        if ("join_voice".equals(name)) {
            Map<String, Object> channel = obj(arg0);
            String channelId = channel == null ? ""
                : str(channel, "id");
            if (channelId.isEmpty()) {
                throw errorAt("参加先のボイスチャンネルが"
                    + "ありません。先にVCへ入ってから"
                    + "実行してください。", line);
            }
            String kind = str(channel, "type");
            if (!truthy(channel.get("voice"))
                    && !"voice".equals(kind)
                    && !"stage_voice".equals(kind)) {
                throw errorAt("join_voice にはボイスチャンネルが"
                    + "必要です。member.voice_channel や "
                    + "voice_channel 型のオプションを"
                    + "使ってください。", line);
            }
            boolean listen = truthy(options.get("listen"));
            if (listen && !voiceRecordingDeclared()) {
                throw errorAt("join_voice listen には bot 宣言の "
                    + "voice_recording enabled が必要です。"
                    + "音声受信は明示opt-inのときだけ"
                    + "有効になります。", line);
            }
            List<Object> recordArgs = new ArrayList<Object>();
            recordArgs.add(channelId);
            out.add(new Object[] {voiceRecord(name, guildId,
                channelId, recordArgs, voiceMap(
                    "listen", Boolean.valueOf(listen),
                    "reason", options.containsKey("reason")
                        ? toText(options.get("reason")) : "")),
                channel});
            return out;
        }
        if ("start_video".equals(name)) {
            String path = checkVideoPath(toText(arg0), line);
            List<Object> recordArgs = new ArrayList<Object>();
            recordArgs.add(path);
            out.add(new Object[] {voiceRecord(name, guildId,
                null, recordArgs, voiceMap(
                    "loop", Boolean.valueOf(
                        truthy(options.get("loop"))))),
                null});
            return out;
        }
        if ("play".equals(name) || "speak".equals(name)) {
            if (queueCount >= 20) {
                throw errorAt("再生キューがいっぱいです（20件まで）。"
                    + "stop_playback で止めるか、終わるまで"
                    + "待ってください。", line);
            }
            double volume = 1.0;
            if (options.containsKey("volume")) {
                volume = voiceNumber(options.get("volume"));
                if (!(volume >= 0 && volume <= 2)) {
                    throw errorAt("volume は0〜2にしてください。",
                        line);
                }
            }
            if ("play".equals(name)) {
                String path = checkAudioPath(toText(arg0), line);
                List<Object> recordArgs = new ArrayList<Object>();
                recordArgs.add(path);
                out.add(new Object[] {voiceRecord(name, guildId,
                    null, recordArgs, voiceMap(
                        "volume", Double.valueOf(volume),
                        "loop", Boolean.valueOf(
                            truthy(options.get("loop"))))),
                    null});
                return out;
            }
            double rate = 1.0;
            if (options.containsKey("rate")) {
                rate = voiceNumber(options.get("rate"));
                if (!(rate >= 0.5 && rate <= 2)) {
                    throw errorAt("rate は0.5〜2にしてください。",
                        line);
                }
            }
            Object speaker = null;
            if (options.containsKey("speaker")
                    && options.get("speaker") != null) {
                double value = voiceNumber(options.get("speaker"));
                if (value != Math.rint(value)
                        || !(value >= 0 && value <= 10000)) {
                    throw errorAt("speaker は0〜10000の整数に"
                        + "してください。", line);
                }
                speaker = Double.valueOf(value);
            }
            String text = sanitizeMentionsText(
                cleanSpeechText(toText(arg0)));
            if (text.isEmpty()) {
                throw errorAt("speak の文章が空です。", line);
            }
            Object[] limitInfo = speechLimit(environ);
            int limit = ((Integer) limitInfo[0]).intValue();
            String onExceed = (String) limitInfo[1];
            int count = text.codePointCount(0, text.length());
            List<String> chunks;
            if (count > limit && "error".equals(onExceed)) {
                throw errorAt("speak の文章は" + limit
                    + "文字以内にしてください。上限は bot 宣言の "
                    + "speech { max_chars 数値 } か環境変数 "
                    + "SABA_TTS_MAX_CHARS で変えられ、"
                    + "on_exceed split / truncate も選べます。",
                    line);
            } else if ("truncate".equals(onExceed)) {
                chunks = Arrays.asList(count > limit
                    ? text.substring(
                        0, text.offsetByCodePoints(0, limit))
                    : text);
            } else if ("split".equals(onExceed)) {
                chunks = splitSpeech(text, limit);
            } else {
                chunks = Arrays.asList(text);
            }
            if (queueCount + chunks.size() > 20) {
                throw errorAt("再生キューがいっぱいです（20件まで）。"
                    + "stop_playback で止めるか、終わるまで"
                    + "待ってください。", line);
            }
            for (String chunk : chunks) {
                List<Object> recordArgs = new ArrayList<Object>();
                recordArgs.add(chunk);
                out.add(new Object[] {voiceRecord(name, guildId,
                    null, recordArgs, voiceMap(
                        "speaker", speaker,
                        "rate", Double.valueOf(rate),
                        "volume", Double.valueOf(volume))),
                    null});
            }
            return out;
        }
        if ("start_recording".equals(name)) {
            if (!voiceRecordingDeclared()) {
                throw errorAt("start_recording には bot 宣言の "
                    + "voice_recording enabled が必要です。"
                    + "録音は既定で無効です。", line);
            }
            String rawNotice = options.containsKey("consent_notice")
                ? toText(options.get("consent_notice")) : "";
            if (rawNotice.trim().isEmpty()) {
                throw errorAt("start_recording には consent_notice が"
                    + "必要です（例: start_recording "
                    + "consent_notice \"録音を開始します\" "
                    + "max_seconds 60）。参加者への告知なしに"
                    + "録音はできません。", line);
            }
            String notice = sanitizeMentionsText(rawNotice.trim());
            int count = notice.codePointCount(0, notice.length());
            if (count < 1 || count > 500) {
                throw errorAt("consent_notice は1〜500文字に"
                    + "してください。", line);
            }
            String noticeId;
            if (options.containsKey("notice_channel")) {
                Map<String, Object> noticeMap =
                    obj(options.get("notice_channel"));
                noticeId = noticeMap != null
                    ? str(noticeMap, "id")
                    : toText(options.get("notice_channel")).trim();
            } else {
                Map<String, Object> noticeMap = obj(noticeChannel);
                noticeId = noticeMap == null ? ""
                    : str(noticeMap, "id");
            }
            if (noticeId.isEmpty()) {
                throw errorAt("録音の告知先チャンネルがありません。"
                    + "notice_channel で指定してください。", line);
            }
            double maxSeconds = 60;
            if (options.containsKey("max_seconds")) {
                maxSeconds = voiceNumber(options.get("max_seconds"));
                if (maxSeconds != Math.rint(maxSeconds)
                        || !(maxSeconds >= 1
                            && maxSeconds <= 600)) {
                    throw errorAt("max_seconds は1〜600の整数に"
                        + "してください。", line);
                }
            }
            String language = checkLanguage(
                options.containsKey("language")
                    ? toText(options.get("language")) : "", line);
            out.add(new Object[] {voiceMap("kind", "send",
                "text", notice, "channel", noticeId), null});
            out.add(new Object[] {voiceRecord(name, guildId, null,
                new ArrayList<Object>(), voiceMap(
                    "consent_notice", notice,
                    "notice_channel_id", noticeId,
                    "max_seconds", Double.valueOf(maxSeconds),
                    "language", language,
                    "transcribe", Boolean.valueOf(
                        truthy(options.get("transcribe"))),
                    "keep_recording", Boolean.valueOf(
                        truthy(options.get("keep_recording"))))),
                null});
            return out;
        }
        if ("stop_recording".equals(name)) {
            // 💡 止める操作は宣言が無くても許可する
            out.add(new Object[] {voiceRecord(name, guildId, null,
                new ArrayList<Object>(), voiceMap(
                    "transcribe", Boolean.valueOf(
                        truthy(options.get("transcribe"))),
                    "keep_recording", Boolean.valueOf(
                        truthy(options.get("keep_recording"))))),
                null});
            return out;
        }
        out.add(new Object[] {voiceRecord(name, guildId, null,
            new ArrayList<Object>(),
            new LinkedHashMap<String, Object>()), null});
        return out;
    }

    // 💡 Botフォルダ内相対パスを検査する（Python版mediaと同等）
    private static String validateRelativePath(String text,
            String what, int line) {
        String raw = text.trim().replace('\\', '/');
        if (raw.contains("://") || raw.startsWith("http:")
                || raw.startsWith("https:")) {
            throw errorAt(what + " ではURLを使えません。"
                + "Botフォルダへ置いたファイルの相対パスを"
                + "指定してください。", line);
        }
        List<String> parts = new ArrayList<String>();
        for (String part : raw.split("/")) {
            if (!part.isEmpty() && !".".equals(part)) {
                parts.add(part);
            }
        }
        if (parts.isEmpty() || raw.startsWith("/")
                || raw.startsWith("~") || parts.contains("..")
                || parts.get(0).contains(":")) {
            throw errorAt(what + " のパスはBotフォルダ内の"
                + "相対パスにしてください"
                + "（例: assets/cat.png）。", line);
        }
        String path = String.join("/", parts);
        String suffix = "";
        int dot = path.lastIndexOf('.');
        if (dot >= 0) {
            suffix = path.substring(dot)
                .toLowerCase(java.util.Locale.ROOT);
        }
        if (Arrays.asList(".exe", ".dll", ".bat", ".cmd", ".sh",
                ".ps1", ".msi", ".com", ".scr", ".jar", ".app",
                ".dmg", ".vbs", ".js", ".html", ".htm")
                .contains(suffix)) {
            throw errorAt(what + " では実行形式のファイル（"
                + suffix + "）を扱えません。", line);
        }
        if (!Arrays.asList(".flac", ".m4a", ".mp3", ".ogg",
                ".opus", ".wav", ".webm").contains(suffix)) {
            throw errorAt(what + " に使えるのは.flac、.m4a、"
                + ".mp3、.ogg、.opus、.wav、.webm ファイルです。",
                line);
        }
        return path;
    }

    // 📌 音声系組み込みを正規化する（host_callの引数列を返す）
    private List<Object> normalizeVoiceBuiltin(String name,
            List<Object> args, int line) {
        List<Object> out = new ArrayList<Object>();
        if ("tts_speakers".equals(name)) {
            return out;
        }
        Object first = args.isEmpty() ? null : args.get(0);
        Map<String, Object> firstMap = obj(first);
        String raw;
        if (firstMap != null) {
            raw = str(firstMap, "path");
            if (raw.isEmpty()) {
                raw = str(firstMap, "filename");
            }
        } else {
            raw = toText(first);
        }
        if ("transcribe_file".equals(name)) {
            String path = validateRelativePath(raw, name, line);
            Map<String, Object> options = args.size() > 1
                ? obj(args.get(1)) : null;
            String language = checkLanguage(options == null ? ""
                : str(options, "language"), line);
            String prompt = options == null ? ""
                : str(options, "prompt");
            if (prompt.codePointCount(0, prompt.length()) > 2000) {
                throw errorAt("文字起こしの prompt は2000文字までに"
                    + "してください。", line);
            }
            out.add(path);
            out.add(voiceMap("language", language,
                "prompt", prompt));
            return out;
        }
        // 💡 delete_recording
        if (!voiceRecordingDeclared()) {
            throw errorAt("delete_recording には bot 宣言の "
                + "voice_recording enabled が必要です。", line);
        }
        String path = validateRelativePath(raw, name, line);
        if (!path.startsWith("recordings/")) {
            throw errorAt("delete_recording できるのは recordings/ "
                + "配下の録音だけです。", line);
        }
        out.add(path);
        return out;
    }

    // 💡 録音レコード（項目順は仕様どおり）
    private static Map<String, Object> recordingRecord(String path,
            Object channel, String guildId, String guildName,
            int memberCount) {
        String filename = path.substring(
            path.lastIndexOf('/') + 1);
        return voiceMap("path", path, "filename", filename,
            "size", Double.valueOf(44),
            "duration_seconds", Double.valueOf(1),
            "channel", channelSummary(channel),
            "guild", voiceMap("id", guildId, "name", guildName),
            "member_count", Double.valueOf(memberCount),
            "transcribed", Boolean.FALSE,
            "deleted", Boolean.FALSE);
    }

    // 💡 文字起こしレコード（項目順は仕様どおり）
    private static Map<String, Object> transcriptRecord(String text,
            String language, double durationSeconds, Object channel,
            String guildId, String guildName) {
        return voiceMap("text", text, "language", language,
            "duration_seconds", Double.valueOf(durationSeconds),
            "member", null,
            "channel", channelSummary(channel),
            "guild", voiceMap("id", guildId, "name", guildName),
            "recording", null);
    }

    // 💡 サイドカー応答（状態コードと本文）
    static class VoiceSidecarResponse {
        final int status;
        final String body;

        VoiceSidecarResponse(int status, String body) {
            this.status = status;
            this.body = body == null ? "" : body;
        }
    }

    // 💡 サイドカー通信の差し替え口（通常は実HTTP、テストで差し替える）
    interface VoiceSidecarTransport {
        VoiceSidecarResponse post(String url, String token,
            String json) throws IOException, InterruptedException;
    }

    // 💡 テスト用の差し替え（nullなら実HTTPで送る）
    VoiceSidecarTransport voiceTransport;

    // 💡 環境変数を読む（environ優先、無ければ実環境）
    private String voiceEnv(String name) {
        if (environ.containsKey(name)) {
            return environ.get(name);
        }
        return System.getenv(name);
    }

    // 🔐 サイドカー接続先とトークンを環境変数から読む
    // 💡 接続先の既定は http://127.0.0.1:8791（経路は付けない）
    private String[] voiceSidecarConfig(int line) {
        String rawUrl = voiceEnv("SABA_VOICE_SIDECAR_URL");
        String url = rawUrl == null || rawUrl.trim().isEmpty()
            ? "http://127.0.0.1:8791" : rawUrl.trim();
        URI uri;
        try {
            uri = URI.create(url);
        } catch (IllegalArgumentException e) {
            uri = null;
        }
        String hostName = uri == null ? null : uri.getHost();
        boolean local = "localhost".equalsIgnoreCase(
                hostName == null ? "" : hostName)
            || "127.0.0.1".equals(hostName)
            || "::1".equals(hostName)
            || "[::1]".equals(hostName);
        String path = uri == null ? null : uri.getPath();
        if (uri == null || !"http".equals(uri.getScheme()) || !local
                || uri.getUserInfo() != null
                || uri.getFragment() != null
                || uri.getQuery() != null
                || (path != null && !path.isEmpty())) {
            throw errorAt("音声サイドカーの接続先は "
                + "http://127.0.0.1:8791 のようなlocalhostのURLに"
                + "してください。", line);
        }
        String token = voiceEnv("SABA_VOICE_SIDECAR_TOKEN");
        if (token == null || token.trim().isEmpty()) {
            throw errorAt("環境変数 SABA_VOICE_SIDECAR_TOKEN が"
                + "設定されていません。", line);
        }
        return new String[] {url, token.trim()};
    }

    // 🔐 音声サイドカーへ要求を送る（bearerトークン必須・localhost限定）
    // 💡 エラー応答はサイドカーの日本語文をそのまま返す
    private Map<String, Object> voiceSidecarRequest(String method,
            String path, Map<String, Object> payload, int line) {
        String[] config = voiceSidecarConfig(line);
        String url = config[0] + path;
        String token = config[1];
        String json = payload == null ? "" : Json.write(payload);
        VoiceSidecarResponse response;
        try {
            if (voiceTransport != null
                    && "POST".equals(method)) {
                response = voiceTransport.post(url, token, json);
            } else {
                HttpClient client = HttpClient.newBuilder()
                    .version(HttpClient.Version.HTTP_1_1)
                    .proxy(HttpClient.Builder.NO_PROXY)
                    .connectTimeout(Duration.ofSeconds(5))
                    .followRedirects(HttpClient.Redirect.NEVER)
                    .build();
                // 💡 文字起こしは最長録音でも終わるまで待つ
                Object actionName = payload == null
                    ? null : payload.get("name");
                long timeoutSeconds = "transcribe_file"
                        .equals(actionName)
                    || "stop_recording".equals(actionName)
                    ? 660 : 120;
                HttpRequest.Builder builder = HttpRequest
                    .newBuilder(URI.create(url))
                    .timeout(Duration.ofSeconds(timeoutSeconds))
                    .header("Authorization", "Bearer " + token)
                    .header("User-Agent", "SabaLang/0.40.0")
                    .header("Content-Type", "application/json");
                if ("POST".equals(method)) {
                    builder.POST(HttpRequest.BodyPublishers
                        .ofString(json, StandardCharsets.UTF_8));
                } else {
                    builder.GET();
                }
                HttpResponse<String> sent = client.send(
                    builder.build(),
                    HttpResponse.BodyHandlers.ofString(
                        StandardCharsets.UTF_8));
                response = new VoiceSidecarResponse(
                    sent.statusCode(), sent.body());
            }
        } catch (IOException e) {
            throw errorAt("音声サイドカーへ接続できませんでした。"
                + "saba voice-sidecar が起動しているか、"
                + "SABA_VOICE_SIDECAR_URL が正しいか"
                + "確認してください。", line);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            throw errorAt("音声サイドカーへ接続できませんでした。"
                + "saba voice-sidecar が起動しているか、"
                + "SABA_VOICE_SIDECAR_URL が正しいか"
                + "確認してください。", line);
        }
        String body = response.body;
        if (body.length() > 1024 * 1024) {
            body = body.substring(0, 1024 * 1024);
        }
        Map<String, Object> map = null;
        try {
            map = obj(Json.parse(body));
        } catch (RuntimeException ignored) {
            // 💡 JSONでない応答は下の状態判定で扱う
        }
        boolean ok = map != null
            && Boolean.TRUE.equals(map.get("ok"));
        if (response.status < 200 || response.status >= 300
                || !ok) {
            String detail = map == null ? "" : str(map, "error");
            if (!detail.trim().isEmpty()) {
                throw errorAt(detail.replace(token, "***"), line);
            }
            throw errorAt("音声サイドカーがエラーを返しました"
                + "（HTTP " + response.status + "）。", line);
        }
        return map;
    }

    // 🔐 正規アクションをサイドカーへ委譲する（kindを除いた本文）
    private Map<String, Object> delegateVoiceAction(
            Map<String, Object> record, int line) {
        Map<String, Object> payload = voiceMap(
            "name", record.get("name"),
            "guild_id", record.get("guild_id"),
            "channel_id", record.get("channel_id"),
            "args", record.get("args"),
            "options", record.get("options"));
        return voiceSidecarRequest("POST", "/v1/voice", payload,
            line);
    }

    // 💡 音声イベントを取得する（長ポーリング）
    Map<String, Object> fetchVoiceEvents(long since,
            double waitSeconds) {
        return voiceSidecarRequest("GET",
            "/v1/voice/events?since=" + since
                + "&wait_seconds=" + waitSeconds, null, 0);
    }

    // 💡 サーバーのvoice状態を取り出す（ホスト提供分を採用）
    Map<String, Object> voiceStatusFor(String guildId,
            Object provided) {
        Map<String, Object> status = voiceStatuses.get(guildId);
        if (status != null) {
            return status;
        }
        status = initialVoiceStatus();
        Map<String, Object> providedMap = obj(provided);
        if (providedMap != null
                && providedMap.containsKey("connected")) {
            status.putAll(providedMap);
            double count = asFloat(status.get("queue_count"));
            if (count > 0) {
                List<String> queue = new ArrayList<String>();
                for (int i = 0; i < (int) count; i++) {
                    queue.add("");
                }
                voiceQueues.put(guildId, queue);
            }
        }
        voiceStatuses.put(guildId, status);
        return status;
    }

    // 💡 サイドカー応答の状態で写しを更新する
    void updateVoiceStatus(String guildId, Object provided) {
        Map<String, Object> providedMap = obj(provided);
        if (providedMap == null) {
            return;
        }
        Map<String, Object> status = voiceStatusFor(guildId, null);
        status.putAll(providedMap);
        double count = asFloat(status.get("queue_count"));
        List<String> queue = voiceQueues.get(guildId);
        if (queue == null) {
            queue = new ArrayList<String>();
            voiceQueues.put(guildId, queue);
        }
        while (queue.size() > (int) Math.max(0, count)) {
            queue.remove(queue.size() - 1);
        }
        while (queue.size() < (int) Math.max(0, count)) {
            queue.add("");
        }
    }

    // 📌 音声操作を実行する（dry-runは記録、実接続はサイドカー委譲）
    private void runVoiceAction(String name, List<Object> args,
            Map<String, Object> options,
            Map<String, Object> scope, int line) {
        Map<String, Object> context = obj(scope.get("__context__"));
        if (context == null) {
            context = new LinkedHashMap<String, Object>();
        }
        Map<String, Object> guild = obj(context.get("guild"));
        String guildId = guild == null ? "" : str(guild, "id");
        Map<String, Object> status =
            voiceStatusFor(guildId, context.get("voice"));
        List<String> queue = voiceQueues.get(guildId);
        if (queue == null) {
            queue = new ArrayList<String>();
            voiceQueues.put(guildId, queue);
        }
        boolean live = host != null && !dryRun;
        // 💡 dry-runでは実環境を読まない
        Map<String, String> speechEnviron = null;
        if (live) {
            speechEnviron = new LinkedHashMap<String, String>();
            String value = voiceEnv("SABA_TTS_MAX_CHARS");
            if (value != null) {
                speechEnviron.put("SABA_TTS_MAX_CHARS", value);
            }
        }
        List<Object[]> results = normalizeVoiceAction(name,
            guildId, args, options, context.get("channel"),
            queue.size(), speechEnviron, line);
        for (Object[] result : results) {
            @SuppressWarnings("unchecked")
            Map<String, Object> record =
                (Map<String, Object>) result[0];
            if ("send".equals(str(record, "kind"))) {
                // 💡 録音の告知は開始前に通常送信する
                if (live) {
                    Map<String, Object> sent =
                        host.hostMessage(record, context);
                    if (sent == null) {
                        actions.add(record);
                    }
                } else {
                    actions.add(record);
                }
                continue;
            }
            if (live) {
                host.flushActions();
                Map<String, Object> data =
                    delegateVoiceAction(record, line);
                applyVoiceAction(status, queue, record, result[1]);
                if (data != null && data.containsKey("status")) {
                    updateVoiceStatus(guildId, data.get("status"));
                }
            } else {
                actions.add(record);
                applyVoiceAction(status, queue, record, result[1]);
            }
        }
    }

    // 📌 音声系組み込みを実行する
    // 💡 dry-runはhost_call記録と決定的な戻り値、実接続は委譲
    private Object voiceBuiltin(String name, List<Object> args,
            Map<String, Object> context, int line) {
        List<Object> normalized =
            normalizeVoiceBuiltin(name, args, line);
        Map<String, Object> guild = obj(context.get("guild"));
        String guildId = guild == null ? "" : str(guild, "id");
        if (host != null && !dryRun) {
            host.flushActions();
            Map<String, Object> payload = voiceMap(
                "name", name,
                "guild_id", "tts_speakers".equals(name)
                        || guildId.isEmpty() ? null : guildId,
                "channel_id", null,
                "args", normalized,
                "options", new LinkedHashMap<String, Object>());
            Map<String, Object> data = voiceSidecarRequest(
                "POST", "/v1/voice", payload, line);
            if ("tts_speakers".equals(name)) {
                Object speakers = data == null ? null
                    : data.get("speakers");
                return speakers == null
                    ? new ArrayList<Object>() : speakers;
            }
            if ("delete_recording".equals(name)) {
                return Boolean.valueOf(data != null
                    && truthy(data.get("deleted")));
            }
            return data == null ? null : data.get("transcript");
        }
        actions.add(voiceMap("kind", "host_call", "name", name,
            "args", normalized));
        if ("tts_speakers".equals(name)) {
            return new ArrayList<Object>();
        }
        if ("delete_recording".equals(name)) {
            return Boolean.TRUE;
        }
        Map<String, Object> options = normalized.size() > 1
            ? obj(normalized.get(1)) : null;
        return transcriptRecord("（偽Discordの文字起こし）",
            options == null ? "" : str(options, "language"), 0,
            context.get("channel"), guildId,
            guild == null ? "" : str(guild, "name"));
    }

    private Map<String, Object> internalMap(String key) {
        Map<String, Object> map = obj(storeData.get(key));
        if (map == null) {
            map = new LinkedHashMap<String, Object>();
            storeData.put(key, map);
        }
        return map;
    }

    private List<String> botOwnerIds() {
        List<String> owners = new ArrayList<String>();
        for (Object value : list(bot(), "owner_ids")) {
            owners.add(toText(value));
        }
        String ownerEnv = str(bot(), "owner_env");
        if (!ownerEnv.isEmpty() && !isSecretEnvName(ownerEnv)) {
            owners.addAll(parseEnvList(environ.get(ownerEnv)));
        }
        return owners;
    }

    // 📌 ホスト組み込みの共通入口
    // 💡 store列挙・集計。Python実接続と同じ意味論で、範囲・項目・
    // 💡 shared振り分け・現在サーバー絞り込みを行う
    Object storeAggregate(String name, List<Object> args,
            Map<String, Object> ctx, int line) {
        String scopeName;
        String fieldName;
        int limit = 0;
        if ("top_members".equals(name)) {
            scopeName = "member";
            fieldName = args.isEmpty() ? "" : toText(args.get(0));
            Object rawLimit = args.size() > 1 ? args.get(1) : null;
            if (!(rawLimit instanceof Number)
                    || ((Number) rawLimit).doubleValue()
                        != Math.floor(
                            ((Number) rawLimit).doubleValue())
                    || ((Number) rawLimit).doubleValue() < 1
                    || ((Number) rawLimit).doubleValue() > 100) {
                throw errorAt(
                    "top_members の件数は1〜100にしてください。",
                    line);
            }
            limit = ((Number) rawLimit).intValue();
        } else {
            scopeName = args.isEmpty() ? "" : toText(args.get(0));
            fieldName = args.size() > 1
                ? toText(args.get(1)) : "";
        }
        if (!"guild".equals(scopeName)
                && !"member".equals(scopeName)
                && !"global".equals(scopeName)) {
            throw errorAt(
                "store の範囲は guild、member、global の"
                    + "どれかです。", line);
        }
        Map<String, Object> decl = null;
        for (Object stValue : list(ir, "stores")) {
            Map<String, Object> st = obj(stValue);
            if (st != null && scopeName.equals(str(st, "scope"))) {
                decl = st;
                break;
            }
        }
        if (decl == null) {
            throw errorAt(
                "store " + scopeName + " の宣言が必要です。", line);
        }
        Map<String, Object> fieldDecl = null;
        List<String> fieldNames = new ArrayList<String>();
        for (Object fValue : list(decl, "fields")) {
            Map<String, Object> field = obj(fValue);
            if (field == null) {
                continue;
            }
            fieldNames.add(str(field, "name"));
            if (fieldName.equals(str(field, "name"))) {
                fieldDecl = field;
            }
        }
        if (fieldDecl == null) {
            throw errorAt(scopeName + "_store に項目 " + fieldName
                + " がありません。使えるのは "
                + String.join("、", fieldNames) + " です。", line);
        }
        Map<String, Object> data = truthy(fieldDecl.get("shared"))
            ? sharedData : storeData;
        Map<String, Object> guild = obj(ctx.get("guild"));
        String guildId = guild == null
            ? "" : toText(guild.get("id"));
        List<Map<String, Object>> rows =
            new ArrayList<Map<String, Object>>();
        for (Map.Entry<String, Object> entry : data.entrySet()) {
            Map<String, Object> bucket = obj(entry.getValue());
            if (bucket == null || !bucket.containsKey(fieldName)) {
                continue;
            }
            String key = entry.getKey();
            Map<String, Object> row =
                new LinkedHashMap<String, Object>();
            if ("member".equals(scopeName)) {
                if (!key.startsWith("member:")) {
                    continue;
                }
                String scopeId = key.substring("member:".length());
                int splitAt = scopeId.indexOf(':');
                String savedGuild = splitAt >= 0
                    ? scopeId.substring(0, splitAt) : scopeId;
                String memberId = splitAt >= 0
                    ? scopeId.substring(splitAt + 1) : "";
                if (!guildId.isEmpty()
                        && !savedGuild.equals(guildId)) {
                    continue;
                }
                row.put("id", scopeId);
                row.put("guild_id", savedGuild);
                row.put("member_id", memberId);
            } else if ("guild".equals(scopeName)) {
                if (!key.startsWith("guild:")) {
                    continue;
                }
                String scopeId = key.substring("guild:".length());
                row.put("id", scopeId);
                row.put("guild_id", scopeId);
            } else {
                if (!"global".equals(key)) {
                    continue;
                }
                row.put("id", "global");
            }
            row.put("value", cloneValue(bucket.get(fieldName)));
            rows.add(row);
        }
        if ("store_count".equals(name)) {
            return Double.valueOf(rows.size());
        }
        if ("store_sum".equals(name)) {
            double total = 0;
            for (Map<String, Object> row : rows) {
                Object value = row.get("value");
                if (value != null) {
                    total += asFloat(value);
                }
            }
            return Double.valueOf(total);
        }
        if ("store_entries".equals(name)) {
            rows.sort((a, b) -> toText(a.get("id"))
                .compareTo(toText(b.get("id"))));
            return new ArrayList<Object>(rows);
        }
        // 💡 top_members: 数値の大きい順、同点はメンバーID順
        if (!"number".equals(str(fieldDecl, "type"))) {
            throw errorAt(
                "top_members は数値の項目だけに使えます。", line);
        }
        if (guildId.isEmpty()) {
            throw errorAt(
                "top_members はサーバー内だけで使えます。", line);
        }
        rows.sort((a, b) -> {
            double left = asFloat(a.get("value"));
            double right = asFloat(b.get("value"));
            if (left != right) {
                return Double.compare(right, left);
            }
            return toText(a.get("member_id"))
                .compareTo(toText(b.get("member_id")));
        });
        List<Object> result = new ArrayList<Object>();
        int count = Math.min(limit, rows.size());
        for (int i = 0; i < count; i++) {
            Map<String, Object> row = rows.get(i);
            String memberId = toText(row.get("member_id"));
            Map<String, Object> member = null;
            if (guild != null) {
                for (Object mValue : list(guild, "members")) {
                    Map<String, Object> candidate = obj(mValue);
                    if (candidate != null && memberId.equals(
                            toText(candidate.get("id")))) {
                        member = candidate;
                        break;
                    }
                }
            }
            if (member == null) {
                for (String key : new String[] {"member", "author"}) {
                    Map<String, Object> candidate =
                        obj(ctx.get(key));
                    if (candidate != null && memberId.equals(
                            toText(candidate.get("id")))) {
                        member = candidate;
                        break;
                    }
                }
            }
            String display = "";
            String mention = "";
            if (member != null) {
                display = toText(member.get("display_name"));
                if (display.isEmpty()) {
                    display = toText(member.get("name"));
                }
                mention = toText(member.get("mention"));
            }
            Map<String, Object> out =
                new LinkedHashMap<String, Object>();
            out.put("rank", Double.valueOf(i + 1));
            out.put("member_id", memberId);
            out.put("name", display.isEmpty() ? memberId : display);
            out.put("mention", mention.isEmpty()
                ? "<@" + memberId + ">" : mention);
            out.put("value", row.get("value"));
            out.put("member", member == null
                ? null : cloneValue(member));
            result.add(out);
        }
        return result;
    }

    // 📌 メディア組み込み（make_image等）と外部コマンド
    // 💡 dry-runではPython参照実装と同じ決定的な記述子を返し、
    // 💡 実接続ではBotフォルダ内の画像をImageIOで生成・加工する。
    // 💡 WebP出力などImageIOで扱えない形式は明示エラーにする
    static final Set<String> MEDIA_BUILTINS =
        new LinkedHashSet<String>(Arrays.asList(
            "make_image", "process_image", "overlay_image",
            "frame_image", "make_quote_image", "image_info"));
    private static final Set<String> IMAGE_EXTENSIONS =
        new LinkedHashSet<String>(Arrays.asList(
            "png", "jpg", "jpeg", "gif", "webp", "bmp"));
    private static final int MAX_IMAGE_PIXELS = 16000000;

    private static Map<String, Object> mediaOptions(
            List<Object> args, int index) {
        Map<String, Object> options = args.size() > index
            ? obj(args.get(index)) : null;
        return options == null
            ? new LinkedHashMap<String, Object>() : options;
    }

    private static int mediaInt(Object value) {
        return mediaInt(value, 0);
    }

    private static int mediaInt(Object value, int fallback) {
        double number = asFloat(value);
        if (Double.isNaN(number) || Double.isInfinite(number)) {
            return fallback;
        }
        if (number > Integer.MAX_VALUE) {
            return Integer.MAX_VALUE;
        }
        if (number < Integer.MIN_VALUE) {
            return Integer.MIN_VALUE;
        }
        return (int) number;
    }

    // 💡 Pythonのround（偶数丸め）にそろえる
    private static int mediaRound(double value) {
        return (int) Math.rint(value);
    }

    private static int[] mediaSourceDims(Object source) {
        String label;
        Map<String, Object> map = obj(source);
        if (map != null) {
            int width = mediaInt(map.get("width"));
            int height = mediaInt(map.get("height"));
            if (width != 0 && height != 0) {
                return new int[] {width, height};
            }
            Object picked = truthy(map.get("filename"))
                ? map.get("filename") : map.get("path");
            label = toText(picked);
        } else {
            label = toText(source);
        }
        // 💡 偽Discordの合成PNGは64x64
        return label.toLowerCase(java.util.Locale.ROOT)
                .endsWith(".png")
            ? new int[] {64, 64} : new int[] {0, 0};
    }

    private static String mediaExtension(String label) {
        String name = label == null ? ""
            : label.replace('\\', '/');
        int slash = name.lastIndexOf('/');
        if (slash >= 0) {
            name = name.substring(slash + 1);
        }
        int dot = name.lastIndexOf('.');
        return dot >= 0 ? name.substring(dot + 1)
            .toLowerCase(java.util.Locale.ROOT) : "";
    }

    private static Map<String, Object> mediaDescriptorRecord(
            String path, int width, int height,
            Map<String, Object> options) {
        String normalized = path == null ? ""
            : path.replace('\\', '/');
        while (normalized.endsWith("/")) {
            normalized = normalized.substring(
                0, normalized.length() - 1);
        }
        String filename = normalized.contains("/")
            ? normalized.substring(normalized.lastIndexOf('/') + 1)
            : normalized;
        if (filename.isEmpty()) {
            filename = "file";
        }
        boolean spoiler = options != null
            && truthy(options.get("spoiler"));
        if (spoiler && !filename.startsWith("SPOILER_")) {
            filename = "SPOILER_" + filename;
        }
        String extension = mediaExtension(filename);
        Map<String, String> types =
            new LinkedHashMap<String, String>();
        types.put("png", "image/png");
        types.put("jpg", "image/jpeg");
        types.put("jpeg", "image/jpeg");
        types.put("gif", "image/gif");
        types.put("webp", "image/webp");
        types.put("bmp", "image/bmp");
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("id", "dry-run-attachment");
        out.put("name", filename);
        out.put("filename", filename);
        out.put("url", path == null ? "" : path);
        out.put("size", Double.valueOf(0));
        out.put("spoiler", Boolean.valueOf(spoiler));
        out.put("path", path == null ? "" : path);
        out.put("width", Double.valueOf(width));
        out.put("height", Double.valueOf(height));
        out.put("content_type", types.containsKey(extension)
            ? types.get(extension) : "application/octet-stream");
        return out;
    }

    private static class FrameDims {
        String style;
        int innerW;
        int innerH;
        int totalW;
        int totalH;
    }

    // 💡 frame_imageの寸法計算（Python参照実装と同じ）
    private static FrameDims frameDims(int innerW, int innerH,
            Map<String, Object> options, int line) {
        String style = toText(options.get("style") == null
            || !truthy(options.get("style"))
            ? "gold" : options.get("style"))
            .toLowerCase(java.util.Locale.ROOT);
        if (!Arrays.asList("gold", "wood", "black", "white",
                "silver", "金", "木", "黒", "白", "銀")
                .contains(style)) {
            throw errorAt("frame_image の style は gold（金）、"
                + "wood（木）、black（黒）、white（白）、"
                + "silver（銀）のどれかです。", line);
        }
        int width = innerW;
        int height = innerH;
        int targetW = mediaInt(options.get("width"));
        if (targetW != 0 && width != 0 && targetW != width) {
            height = Math.max(1,
                mediaRound((double) height * targetW / width));
            width = targetW;
        }
        int frameW = mediaInt(options.get("frame_width"));
        if (frameW == 0) {
            frameW = Math.max(20,
                Math.min(76, mediaRound(width * 0.062)));
        }
        int mat = Math.max(10, mediaRound(frameW * 0.55));
        double scale = Math.max(0.5, width / 800.0);
        int plateLines = 0;
        if (truthy(options.get("title"))) {
            plateLines += 1;
        }
        if (truthy(options.get("author"))) {
            plateLines += 1;
        }
        int bottomW = frameW;
        if (plateLines > 0) {
            bottomW = Math.max(frameW, mediaRound(
                (plateLines > 1 ? 64 : 52) * scale));
        }
        Object shadowValue = options.get("shadow");
        boolean shadow = shadowValue == null || truthy(shadowValue);
        int pad = shadow ? mediaRound(frameW * 0.95) : 0;
        FrameDims dims = new FrameDims();
        dims.style = style;
        dims.innerW = width;
        dims.innerH = height;
        dims.totalW = pad * 2 + frameW * 2 + mat * 2 + width;
        dims.totalH = pad * 2 + frameW + bottomW + mat * 2 + height;
        return dims;
    }

    // 💡 dry-runの決定的な記述子（Python参照実装と同じ）
    Map<String, Object> mediaDescriptor(String name,
            List<Object> args, int line) {
        if ("make_image".equals(name)) {
            Map<String, Object> options = mediaOptions(args, 1);
            int width = mediaInt(options.get("width"), 800);
            if (width == 0) {
                width = 800;
            }
            int height = mediaInt(options.get("height"), 450);
            if (height == 0) {
                height = 450;
            }
            if (width < 16 || width > 4000
                    || height < 16 || height > 4000) {
                throw errorAt(
                    "画像の幅と高さは16〜4000にしてください。", line);
            }
            return mediaDescriptorRecord(
                args.isEmpty() ? "" : toText(args.get(0)),
                width, height, options);
        }
        if ("image_info".equals(name)) {
            Object source = args.isEmpty() ? "" : args.get(0);
            int[] dims = mediaSourceDims(source);
            Map<String, Object> map = obj(source);
            String label;
            if (map != null) {
                Object picked = truthy(map.get("filename"))
                    ? map.get("filename") : map.get("path");
                label = toText(picked);
            } else {
                label = toText(source);
            }
            Map<String, Object> record = mediaDescriptorRecord(
                label, dims[0], dims[1],
                new LinkedHashMap<String, Object>());
            String extension =
                mediaExtension(toText(record.get("filename")));
            Map<String, Object> out =
                new LinkedHashMap<String, Object>();
            out.put("filename", record.get("filename"));
            out.put("extension", extension);
            out.put("format", extension);
            out.put("size", Double.valueOf(0));
            out.put("width", Double.valueOf(dims[0]));
            out.put("height", Double.valueOf(dims[1]));
            out.put("content_type", record.get("content_type"));
            return out;
        }
        if ("process_image".equals(name)) {
            Map<String, Object> options = mediaOptions(args, 2);
            int[] dims = mediaSourceDims(
                args.isEmpty() ? null : args.get(0));
            int width = dims[0];
            int height = dims[1];
            int cropW = mediaInt(options.get("crop_width"));
            int cropH = mediaInt(options.get("crop_height"));
            if (cropW != 0 || cropH != 0) {
                width = cropW != 0 ? cropW
                    : width - mediaInt(options.get("crop_x"));
                height = cropH != 0 ? cropH
                    : height - mediaInt(options.get("crop_y"));
            }
            int rotate = ((mediaInt(options.get("rotate")) % 360)
                + 360) % 360;
            if (rotate == 90 || rotate == 270) {
                int tmp = width;
                width = height;
                height = tmp;
            }
            int targetW = mediaInt(options.get("width"));
            int targetH = mediaInt(options.get("height"));
            if (targetW != 0 || targetH != 0) {
                if (targetW == 0) {
                    targetW = height != 0 ? Math.max(1,
                        mediaRound((double) width * targetH
                            / height)) : 1;
                }
                if (targetH == 0) {
                    targetH = width != 0 ? Math.max(1,
                        mediaRound((double) height * targetW
                            / width)) : 1;
                }
                width = targetW;
                height = targetH;
            }
            return mediaDescriptorRecord(
                args.size() > 1 ? toText(args.get(1)) : "",
                width, height, options);
        }
        if ("overlay_image".equals(name)) {
            Map<String, Object> options = mediaOptions(args, 3);
            int[] dims = mediaSourceDims(
                args.isEmpty() ? null : args.get(0));
            return mediaDescriptorRecord(
                args.size() > 2 ? toText(args.get(2)) : "",
                dims[0], dims[1], options);
        }
        if ("make_quote_image".equals(name)) {
            Map<String, Object> options = mediaOptions(args, 2);
            return mediaDescriptorRecord(
                args.size() > 1 ? toText(args.get(1)) : "",
                1200, 675, options);
        }
        Map<String, Object> options = mediaOptions(args, 2);
        int[] dims = mediaSourceDims(
            args.isEmpty() ? null : args.get(0));
        FrameDims frame = frameDims(dims[0], dims[1], options, line);
        return mediaDescriptorRecord(
            args.size() > 1 ? toText(args.get(1)) : "",
            frame.totalW, frame.totalH, options);
    }

    private static class MediaPath {
        Path path;
        String clean;
        String filename;
    }

    // 🔐 メディアのパスはBotフォルダ内の相対パスだけ許可する
    private MediaPath resolveMediaPath(String label, int line) {
        String text = label == null ? "" : label;
        if (text.isEmpty()
                || text.matches("^[A-Za-z][A-Za-z0-9+.-]*:.*")
                || text.startsWith("/") || text.startsWith("\\")) {
            throw errorAt("メディアのパスはBotフォルダ内の"
                + "相対パスで指定してください。", line);
        }
        List<String> parts = new ArrayList<String>();
        for (String part : text.replace('\\', '/').split("/")) {
            if (!part.isEmpty() && !".".equals(part)) {
                parts.add(part);
            }
        }
        if (parts.isEmpty() || parts.contains("..")) {
            throw errorAt("メディアのパスはBotフォルダの外を"
                + "指せません。", line);
        }
        Path root = Paths.get(baseDir == null || baseDir.isEmpty()
            ? "" : baseDir).toAbsolutePath().normalize();
        Path full = root;
        for (String part : parts) {
            full = full.resolve(part);
        }
        full = full.normalize();
        if (!full.equals(root) && !full.startsWith(root)) {
            throw errorAt("メディアのパスはBotフォルダの外を"
                + "指せません。", line);
        }
        MediaPath out = new MediaPath();
        out.path = full;
        out.clean = String.join("/", parts);
        out.filename = parts.get(parts.size() - 1);
        return out;
    }

    private static String mediaSourceLabel(Object source) {
        Map<String, Object> map = obj(source);
        if (map != null) {
            for (String key : Arrays.asList("path", "local_path",
                    "filename", "name")) {
                if (truthy(map.get(key))) {
                    return toText(map.get(key));
                }
            }
            return "";
        }
        return toText(source);
    }

    // 💡 #RRGGBBを色にする（不正なら既定色、Go実行系と同じ）
    private static int mediaParseColor(Object text, String fallback) {
        String value = toText(text);
        if (!value.matches("#[0-9A-Fa-f]{6}")) {
            value = fallback;
        }
        return 0xFF000000 | Integer.parseInt(value.substring(1), 16);
    }

    // 💡 画像ヘッダから寸法だけ読む（image_info用）
    private static int[] imageHeaderDims(byte[] data) {
        if (data.length >= 24 && data[1] == 'P'
                && data[2] == 'N' && data[3] == 'G') {
            return new int[] {readIntBE(data, 16),
                readIntBE(data, 20)};
        }
        if (data.length >= 10 && data[0] == 'G'
                && data[1] == 'I' && data[2] == 'F') {
            return new int[] {readShortLE(data, 6),
                readShortLE(data, 8)};
        }
        if (data.length >= 26 && data[0] == 0x42
                && data[1] == 0x4D) {
            return new int[] {Math.abs(readIntLE(data, 18)),
                Math.abs(readIntLE(data, 22))};
        }
        if (data.length >= 4 && (data[0] & 255) == 0xFF
                && (data[1] & 255) == 0xD8) {
            int pos = 2;
            while (pos + 9 < data.length) {
                if ((data[pos] & 255) != 0xFF) {
                    break;
                }
                int marker = data[pos + 1] & 255;
                int length = readShortBE(data, pos + 2);
                if (marker == 0xC0 || marker == 0xC1
                        || marker == 0xC2) {
                    return new int[] {readShortBE(data, pos + 7),
                        readShortBE(data, pos + 5)};
                }
                if (length < 2) {
                    break;
                }
                pos += 2 + length;
            }
        }
        if (data.length >= 30 && data[0] == 'R' && data[1] == 'I'
                && data[2] == 'F' && data[3] == 'F'
                && data[8] == 'W' && data[9] == 'E'
                && data[10] == 'B' && data[11] == 'P') {
            String kind = new String(data, 12, 4,
                StandardCharsets.US_ASCII);
            if ("VP8X".equals(kind)) {
                return new int[] {
                    1 + ((data[24] & 255)
                        | ((data[25] & 255) << 8)
                        | ((data[26] & 255) << 16)),
                    1 + ((data[27] & 255)
                        | ((data[28] & 255) << 8)
                        | ((data[29] & 255) << 16))};
            }
            if ("VP8L".equals(kind) && data.length >= 25) {
                int bits = readIntLE(data, 21);
                return new int[] {1 + (bits & 0x3FFF),
                    1 + ((bits >> 14) & 0x3FFF)};
            }
            if ("VP8 ".equals(kind)) {
                return new int[] {readShortLE(data, 26) & 0x3FFF,
                    readShortLE(data, 28) & 0x3FFF};
            }
        }
        return new int[] {0, 0};
    }

    private static int readShortBE(byte[] data, int at) {
        return ((data[at] & 255) << 8) | (data[at + 1] & 255);
    }

    private static int readShortLE(byte[] data, int at) {
        return (data[at] & 255) | ((data[at + 1] & 255) << 8);
    }

    private static int readIntBE(byte[] data, int at) {
        return ((data[at] & 255) << 24)
            | ((data[at + 1] & 255) << 16)
            | ((data[at + 2] & 255) << 8)
            | (data[at + 3] & 255);
    }

    private static int readIntLE(byte[] data, int at) {
        return (data[at] & 255)
            | ((data[at + 1] & 255) << 8)
            | ((data[at + 2] & 255) << 16)
            | ((data[at + 3] & 255) << 24);
    }

    private static BufferedImage toArgb(BufferedImage source) {
        if (source.getType() == BufferedImage.TYPE_INT_ARGB) {
            return source;
        }
        BufferedImage out = new BufferedImage(source.getWidth(),
            source.getHeight(), BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = out.createGraphics();
        g.drawImage(source, 0, 0, null);
        g.dispose();
        return out;
    }

    private BufferedImage mediaLoadImage(Object source, int line) {
        String label = mediaSourceLabel(source);
        String extension = mediaExtension(label);
        if (!IMAGE_EXTENSIONS.contains(extension)) {
            throw errorAt("加工できるのは画像ファイルです。", line);
        }
        MediaPath resolved = resolveMediaPath(label, line);
        File file = resolved.path.toFile();
        if (!Files.isRegularFile(resolved.path)) {
            throw errorAt("ファイルが見つかりません: " + label, line);
        }
        javax.imageio.stream.ImageInputStream input = null;
        javax.imageio.ImageReader reader = null;
        try {
            input = ImageIO.createImageInputStream(file);
            if (input == null) {
                throw errorAt("画像ファイルを読めません: " + label,
                    line);
            }
            java.util.Iterator<javax.imageio.ImageReader> readers =
                ImageIO.getImageReaders(input);
            if (!readers.hasNext()) {
                throw errorAt("この実行系ではこの画像形式を"
                    + "加工できません。PNGなどに変換してから"
                    + "使ってください。", line);
            }
            reader = readers.next();
            reader.setInput(input);
            int width = reader.getWidth(0);
            int height = reader.getHeight(0);
            if (width <= 0 || height <= 0
                    || (long) width * height > MAX_IMAGE_PIXELS) {
                throw errorAt("画像の大きさが上限を超えています。",
                    line);
            }
            BufferedImage image = reader.read(0);
            if (image == null) {
                throw errorAt("画像ファイルを読めません: " + label,
                    line);
            }
            return toArgb(image);
        } catch (IOException e) {
            throw errorAt("画像ファイルを読めません: " + label, line);
        } finally {
            if (reader != null) {
                reader.dispose();
            }
            if (input != null) {
                try {
                    input.close();
                } catch (IOException ignored) {
                    // 💡 読んだ後の後片付け失敗は結果へ影響させない
                }
            }
        }
    }

    private Map<String, Object> mediaSaveImage(BufferedImage image,
            String dest, Map<String, Object> options, int line) {
        String extension = mediaExtension(dest);
        if (!IMAGE_EXTENSIONS.contains(extension)) {
            throw errorAt("出力先は画像ファイルにしてください。", line);
        }
        String format = "jpg".equals(extension) ? "jpeg" : extension;
        if ("webp".equals(format)) {
            throw errorAt("この実行系ではWebP画像出力はできません。"
                + "出力先を .png などにしてください。", line);
        }
        MediaPath resolved = resolveMediaPath(dest, line);
        if (Files.exists(resolved.path)
                && !truthy(options.get("overwrite"))) {
            throw errorAt(dest + " はすでにあります。"
                + "overwrite: true で上書きできます。", line);
        }
        BufferedImage output = image;
        if ("jpeg".equals(format) || "bmp".equals(format)) {
            output = new BufferedImage(image.getWidth(),
                image.getHeight(), BufferedImage.TYPE_INT_RGB);
            Graphics2D g = output.createGraphics();
            g.setColor(java.awt.Color.WHITE);
            g.fillRect(0, 0, output.getWidth(), output.getHeight());
            g.drawImage(image, 0, 0, null);
            g.dispose();
        }
        try {
            Path parent = resolved.path.getParent();
            if (parent != null) {
                Files.createDirectories(parent);
            }
            if (!ImageIO.write(output, format,
                    resolved.path.toFile())) {
                throw errorAt("この実行系ではこの画像形式へ"
                    + "出力できません。出力先を .png などに"
                    + "してください。", line);
            }
            Map<String, Object> record = mediaDescriptorRecord(
                resolved.clean, image.getWidth(), image.getHeight(),
                options);
            record.put("id", resolved.clean);
            record.put("size",
                Double.valueOf(Files.size(resolved.path)));
            record.put("local_path", resolved.clean);
            return record;
        } catch (IOException e) {
            throw errorAt("画像を書き出せません: " + dest, line);
        }
    }

    private static BufferedImage mediaResize(BufferedImage image,
            int width, int height) {
        BufferedImage out = new BufferedImage(width, height,
            BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = out.createGraphics();
        g.setRenderingHint(RenderingHints.KEY_INTERPOLATION,
            RenderingHints.VALUE_INTERPOLATION_NEAREST_NEIGHBOR);
        g.drawImage(image, 0, 0, width, height, null);
        g.dispose();
        return out;
    }

    // 💡 実接続のメディア処理（Go実行系と同じ簡易描画）
    Map<String, Object> mediaLive(String name, List<Object> args,
            int line) {
        if ("make_image".equals(name)) {
            if (args.isEmpty()) {
                throw errorAt(
                    "make_image には出力先のパスが必要です。", line);
            }
            Map<String, Object> options = mediaOptions(args, 1);
            int width = mediaInt(options.get("width"));
            if (width == 0) {
                width = 800;
            }
            int height = mediaInt(options.get("height"));
            if (height == 0) {
                height = 450;
            }
            if (width < 16 || width > 4000
                    || height < 16 || height > 4000) {
                throw errorAt(
                    "画像の幅と高さは16〜4000にしてください。", line);
            }
            if ((long) width * height > MAX_IMAGE_PIXELS) {
                throw errorAt("画像の大きさが上限を超えています。",
                    line);
            }
            int base = mediaParseColor(options.get("color"),
                "#5865F2");
            int accent;
            if (truthy(options.get("accent"))) {
                accent = mediaParseColor(options.get("accent"),
                    "#5865F2");
            } else {
                accent = 0xFF000000
                    | ((255 - ((base >> 16) & 255) / 2) << 16)
                    | ((255 - ((base >> 8) & 255) / 2) << 8)
                    | (255 - (base & 255) / 2);
            }
            BufferedImage image = new BufferedImage(width, height,
                BufferedImage.TYPE_INT_ARGB);
            int band = Math.max(8, height / 8);
            int top = Math.max(4, height / 40);
            for (int y = 0; y < height; y++) {
                int color = y >= height - band || y < top
                    ? accent : base;
                for (int x = 0; x < width; x++) {
                    image.setRGB(x, y, color);
                }
            }
            return mediaSaveImage(image, toText(args.get(0)),
                options, line);
        }
        if ("image_info".equals(name)) {
            Object source = args.isEmpty() ? "" : args.get(0);
            String label = mediaSourceLabel(source);
            MediaPath resolved = resolveMediaPath(label, line);
            try {
                byte[] data = Files.readAllBytes(resolved.path);
                int[] dims = imageHeaderDims(data);
                if (dims[0] == 0 || dims[1] == 0) {
                    return mediaDescriptor(name, args, line);
                }
                Map<String, Object> record = mediaDescriptorRecord(
                    label, dims[0], dims[1],
                    new LinkedHashMap<String, Object>());
                String extension =
                    mediaExtension(toText(record.get("filename")));
                Map<String, Object> out =
                    new LinkedHashMap<String, Object>();
                out.put("filename", record.get("filename"));
                out.put("extension", extension);
                out.put("format", extension);
                out.put("size", Double.valueOf(data.length));
                out.put("width", Double.valueOf(dims[0]));
                out.put("height", Double.valueOf(dims[1]));
                out.put("content_type", record.get("content_type"));
                return out;
            } catch (IOException e) {
                // 💡 読めない対象は記述子の寸法で返す（Go実行系と同じ）
                return mediaDescriptor(name, args, line);
            }
        }
        if ("process_image".equals(name)) {
            if (args.size() < 2) {
                throw errorAt(
                    "process_image には対象と出力先が必要です。", line);
            }
            Map<String, Object> options = mediaOptions(args, 2);
            BufferedImage image = mediaLoadImage(args.get(0), line);
            int cropX = mediaInt(options.get("crop_x"));
            int cropY = mediaInt(options.get("crop_y"));
            int cropW = mediaInt(options.get("crop_width"));
            int cropH = mediaInt(options.get("crop_height"));
            if (cropW != 0 || cropH != 0) {
                cropW = cropW != 0 ? cropW
                    : image.getWidth() - cropX;
                cropH = cropH != 0 ? cropH
                    : image.getHeight() - cropY;
                if (cropX < 0 || cropY < 0 || cropW <= 0
                        || cropH <= 0
                        || cropX + cropW > image.getWidth()
                        || cropY + cropH > image.getHeight()) {
                    throw errorAt("切り抜き範囲が画像の外です。", line);
                }
                image = toArgb(image.getSubimage(
                    cropX, cropY, cropW, cropH));
            }
            if (truthy(options.get("grayscale"))) {
                for (int y = 0; y < image.getHeight(); y++) {
                    for (int x = 0; x < image.getWidth(); x++) {
                        int rgb = image.getRGB(x, y);
                        int gray = (299 * ((rgb >> 16) & 255)
                            + 587 * ((rgb >> 8) & 255)
                            + 114 * (rgb & 255)) / 1000;
                        image.setRGB(x, y, (rgb & 0xFF000000)
                            | (gray << 16) | (gray << 8) | gray);
                    }
                }
            }
            String flip = toText(options.get("flip"));
            if ("horizontal".equals(flip)
                    || "vertical".equals(flip)) {
                BufferedImage flipped = new BufferedImage(
                    image.getWidth(), image.getHeight(),
                    BufferedImage.TYPE_INT_ARGB);
                for (int y = 0; y < image.getHeight(); y++) {
                    for (int x = 0; x < image.getWidth(); x++) {
                        int sx = "horizontal".equals(flip)
                            ? image.getWidth() - 1 - x : x;
                        int sy = "vertical".equals(flip)
                            ? image.getHeight() - 1 - y : y;
                        flipped.setRGB(x, y, image.getRGB(sx, sy));
                    }
                }
                image = flipped;
            } else if (!flip.isEmpty()) {
                throw errorAt(
                    "flip は horizontal か vertical です。", line);
            }
            int rotate = ((mediaInt(options.get("rotate")) % 360)
                + 360) % 360;
            if (rotate != 0 && rotate != 90 && rotate != 180
                    && rotate != 270) {
                throw errorAt(
                    "rotate は0、90、180、270のどれかです。", line);
            }
            for (int turn = 0; turn < rotate / 90; turn++) {
                BufferedImage rotated = new BufferedImage(
                    image.getHeight(), image.getWidth(),
                    BufferedImage.TYPE_INT_ARGB);
                for (int y = 0; y < rotated.getHeight(); y++) {
                    for (int x = 0; x < rotated.getWidth(); x++) {
                        rotated.setRGB(x, y, image.getRGB(y,
                            image.getHeight() - 1 - x));
                    }
                }
                image = rotated;
            }
            int targetW = mediaInt(options.get("width"));
            int targetH = mediaInt(options.get("height"));
            if (targetW != 0 || targetH != 0) {
                if (targetW == 0) {
                    targetW = Math.max(1, mediaRound(
                        (double) image.getWidth() * targetH
                            / image.getHeight()));
                }
                if (targetH == 0) {
                    targetH = Math.max(1, mediaRound(
                        (double) image.getHeight() * targetW
                            / image.getWidth()));
                }
                if (targetW < 1 || targetW > 4000
                        || targetH < 1 || targetH > 4000) {
                    throw errorAt(
                        "画像の幅と高さは1〜4000にしてください。",
                        line);
                }
                image = mediaResize(image, targetW, targetH);
            }
            return mediaSaveImage(image, toText(args.get(1)),
                options, line);
        }
        if ("overlay_image".equals(name)) {
            if (args.size() < 3) {
                throw errorAt("overlay_image には対象・重ね画像・"
                    + "出力先が必要です。", line);
            }
            Map<String, Object> options = mediaOptions(args, 3);
            BufferedImage base = mediaLoadImage(args.get(0), line);
            BufferedImage over = mediaLoadImage(args.get(1), line);
            int targetW = mediaInt(options.get("width"));
            int targetH = mediaInt(options.get("height"));
            if (targetW != 0 || targetH != 0) {
                over = mediaResize(over,
                    targetW != 0 ? targetW : base.getWidth(),
                    targetH != 0 ? targetH : base.getHeight());
            }
            int posX = mediaInt(options.get("x"));
            int posY = mediaInt(options.get("y"));
            for (int y = 0; y < over.getHeight(); y++) {
                for (int x = 0; x < over.getWidth(); x++) {
                    int dx = posX + x;
                    int dy = posY + y;
                    if (dx < 0 || dy < 0 || dx >= base.getWidth()
                            || dy >= base.getHeight()) {
                        continue;
                    }
                    int src = over.getRGB(x, y);
                    int alpha = (src >>> 24) & 255;
                    if (alpha == 0) {
                        continue;
                    }
                    if (alpha == 255) {
                        base.setRGB(dx, dy, src);
                        continue;
                    }
                    int dst = base.getRGB(dx, dy);
                    double ratio = alpha / 255.0;
                    int r = (int) (((src >> 16) & 255) * ratio
                        + ((dst >> 16) & 255) * (1 - ratio));
                    int g = (int) (((src >> 8) & 255) * ratio
                        + ((dst >> 8) & 255) * (1 - ratio));
                    int b = (int) ((src & 255) * ratio
                        + (dst & 255) * (1 - ratio));
                    base.setRGB(dx, dy, 0xFF000000
                        | (r << 16) | (g << 8) | b);
                }
            }
            return mediaSaveImage(base, toText(args.get(2)),
                options, line);
        }
        if (args.size() < 2) {
            throw errorAt(
                "frame_image には対象と出力先が必要です。", line);
        }
        Map<String, Object> options = mediaOptions(args, 2);
        BufferedImage image = mediaLoadImage(args.get(0), line);
        FrameDims dims = frameDims(image.getWidth(),
            image.getHeight(), options, line);
        if (dims.innerW != image.getWidth()
                || dims.innerH != image.getHeight()) {
            image = mediaResize(image, dims.innerW, dims.innerH);
        }
        Map<String, int[]> palettes =
            new LinkedHashMap<String, int[]>();
        palettes.put("gold", new int[] {0xFF926E20, 0xFFD4AF37,
            0xFFFAE696});
        palettes.put("wood", new int[] {0xFF5A3C23, 0xFF8B5E3C,
            0xFFBE9164});
        palettes.put("black", new int[] {0xFF0A0A0A, 0xFF232323,
            0xFF5A5A5A});
        palettes.put("white", new int[] {0xFFC8C8C8, 0xFFF5F5F5,
            0xFFFFFFFF});
        palettes.put("silver", new int[] {0xFF828791, 0xFFC0C0C0,
            0xFFF0F2F5});
        Map<String, String> aliases =
            new LinkedHashMap<String, String>();
        aliases.put("金", "gold");
        aliases.put("木", "wood");
        aliases.put("黒", "black");
        aliases.put("白", "white");
        aliases.put("銀", "silver");
        String paletteName = aliases.containsKey(dims.style)
            ? aliases.get(dims.style) : dims.style;
        int[] palette = palettes.containsKey(paletteName)
            ? palettes.get(paletteName) : palettes.get("gold");
        BufferedImage framed = new BufferedImage(dims.totalW,
            dims.totalH, BufferedImage.TYPE_INT_ARGB);
        int offsetX = (dims.totalW - dims.innerW) / 2;
        int offsetY = (dims.totalH - dims.innerH) / 2;
        for (int y = 0; y < dims.totalH; y++) {
            for (int x = 0; x < dims.totalW; x++) {
                if (x >= offsetX && x < offsetX + dims.innerW
                        && y >= offsetY
                        && y < offsetY + dims.innerH) {
                    framed.setRGB(x, y,
                        image.getRGB(x - offsetX, y - offsetY));
                    continue;
                }
                int edge = Math.min(Math.min(x, y),
                    Math.min(dims.totalW - 1 - x,
                        dims.totalH - 1 - y));
                int color = edge < 3 ? palette[0]
                    : edge < offsetX - 8 ? palette[1] : palette[2];
                framed.setRGB(x, y, color);
            }
        }
        return mediaSaveImage(framed, toText(args.get(1)),
            options, line);
    }

    // 🔐 外部コマンド実行（run_external）
    // 🔐 bot宣言のexternal_commands許可リストだけを、シェルなし・
    // 🔐 入出力上限・タイムアウト・最小環境変数で実行する
    private static class CappedOutput {
        byte[] bytes = new byte[0];
        boolean truncated;
    }

    private static CappedOutput readCapped(InputStream input,
            int maxOutput) {
        CappedOutput out = new CappedOutput();
        ByteArrayOutputStream kept = new ByteArrayOutputStream();
        byte[] buffer = new byte[8192];
        try {
            int read;
            while ((read = input.read(buffer)) >= 0) {
                if (kept.size() < maxOutput) {
                    int take = Math.min(read,
                        maxOutput - kept.size());
                    kept.write(buffer, 0, take);
                    if (take < read) {
                        out.truncated = true;
                    }
                } else if (read > 0) {
                    out.truncated = true;
                }
            }
        } catch (IOException ignored) {
            // 💡 プロセス終了で閉じた出力は読めた分まで使う
        }
        out.bytes = kept.toByteArray();
        return out;
    }

    private Map<String, Object> runExternalLive(
            Map<String, Object> decl, String name,
            List<String> argv, String inputText,
            Map<String, Object> options, int line) {
        double timeout = asFloat(decl.get("timeout_seconds"));
        if (timeout == 0 || Double.isNaN(timeout)) {
            timeout = 10;
        }
        if (options.get("timeout_seconds") != null) {
            double requested =
                asFloat(options.get("timeout_seconds"));
            if (requested < timeout) {
                timeout = requested;
            }
        }
        if (!(timeout > 0)) {
            throw errorAt(
                "run_external の timeout が正しくありません。", line);
        }
        int maxOutput = mediaInt(decl.get("max_output_bytes"));
        if (maxOutput <= 0) {
            maxOutput = 65536;
        }
        List<String> command = new ArrayList<String>();
        command.add(toText(decl.get("command")));
        command.addAll(argv);
        ProcessBuilder builder = new ProcessBuilder(command);
        builder.redirectErrorStream(false);
        Map<String, String> env = builder.environment();
        env.clear();
        for (String key : Arrays.asList("PATH", "LANG", "LC_ALL",
                "TZ", "SYSTEMROOT", "WINDIR", "TEMP", "TMP")) {
            String value = System.getenv(key);
            if (value != null) {
                env.put(key, value);
            }
        }
        Process process;
        try {
            process = builder.start();
        } catch (IOException e) {
            String message = e.getMessage() == null
                ? "" : e.getMessage();
            if (message.contains("error=2")
                    || message.contains("No such file")
                    || message.contains("Cannot run program")) {
                throw errorAt("外部コマンド " + name
                    + " の実行ファイルが見つかりません。"
                    + "bot 宣言の command の場所を確認してください。",
                    line);
            }
            throw errorAt("外部コマンド " + name
                + " を実行できませんでした。", line);
        }
        final int cap = maxOutput;
        CompletableFuture<CappedOutput> stdoutFuture =
            CompletableFuture.supplyAsync(
                () -> readCapped(process.getInputStream(), cap));
        CompletableFuture<CappedOutput> stderrFuture =
            CompletableFuture.supplyAsync(
                () -> readCapped(process.getErrorStream(), cap));
        CompletableFuture<Void> stdinFuture =
            CompletableFuture.runAsync(() -> {
                try {
                    OutputStream stdin = process.getOutputStream();
                    stdin.write(inputText.getBytes(
                        StandardCharsets.UTF_8));
                    stdin.close();
                } catch (IOException ignored) {
                    // 💡 相手が先に終わった場合の入力破棄は正常
                }
            });
        boolean finished;
        try {
            finished = process.waitFor(
                Math.max(1L, Math.round(timeout * 1000)),
                TimeUnit.MILLISECONDS);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            process.destroyForcibly();
            throw errorAt("外部コマンド " + name
                + " の実行を中断しました。", line);
        }
        if (!finished) {
            process.destroyForcibly();
            try {
                process.waitFor(5, TimeUnit.SECONDS);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            }
            throw errorAt("外部コマンド " + name
                + " が時間内に終わりませんでした。", line);
        }
        CappedOutput stdout = stdoutFuture.join();
        CappedOutput stderr = stderrFuture.join();
        stdinFuture.join();
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("exit_code", Double.valueOf(process.exitValue()));
        out.put("stdout", new String(stdout.bytes,
            StandardCharsets.UTF_8));
        out.put("stderr", new String(stderr.bytes,
            StandardCharsets.UTF_8));
        out.put("truncated", Boolean.valueOf(
            stdout.truncated || stderr.truncated));
        return out;
    }

    private Object runExternalBuiltin(List<Object> args, int line) {
        String declName = args.isEmpty() ? "" : toText(args.get(0));
        Map<String, Object> decl = null;
        for (Object value : list(bot(), "external_commands")) {
            Map<String, Object> entry = obj(value);
            if (entry != null
                    && declName.equals(str(entry, "name"))) {
                decl = entry;
            }
        }
        if (decl == null) {
            throw errorAt("外部コマンド " + declName
                + " は bot 宣言の external_commands で"
                + "許可されていません。明示opt-inが必要です。", line);
        }
        List<String> argv = new ArrayList<String>();
        if (args.size() > 1 && args.get(1) != null) {
            List<Object> rawArgs = asList(args.get(1));
            if (rawArgs == null) {
                throw errorAt("run_external の2番目は引数のリストに"
                    + "してください。", line);
            }
            if (rawArgs.size() > 32) {
                throw errorAt(
                    "run_external の引数は32件までです。", line);
            }
            for (Object item : rawArgs) {
                if (!(item instanceof String)
                        && !(item instanceof Number)) {
                    throw errorAt("run_external の引数は文字列か"
                        + "数値のリストにしてください。", line);
                }
                String text = toText(item);
                if (text.codePointCount(0, text.length()) > 4000
                        || text.indexOf('\0') >= 0) {
                    throw errorAt("run_external の引数が長すぎるか、"
                        + "使えない文字が入っています。", line);
                }
                argv.add(text);
            }
        }
        Map<String, Object> options = mediaOptions(args, 2);
        String inputText = toText(options.get("input"));
        int maxInput = mediaInt(decl.get("max_input_bytes"));
        if (maxInput <= 0) {
            maxInput = 65536;
        }
        if (inputText.getBytes(StandardCharsets.UTF_8).length
                > maxInput) {
            throw errorAt("run_external の入力は" + maxInput
                + "バイト以内にしてください。", line);
        }
        if (host == null || dryRun) {
            // 💡 偽Discordと同じくdry-run / テストでは実実行しない
            throw errorAt("外部コマンド " + declName
                + " は dry-run / テストでは実行しません。"
                + "偽Discordの external_stubs へ結果を"
                + "用意してください。", line);
        }
        return runExternalLive(decl, declName, argv, inputText,
            options, line);
    }

    Object hostBuiltin(String name, List<Object> args,
            Map<String, Object> scope, Map<String, Object> expr) {
        int line = lineOf(expr);
        Map<String, Object> ctx = obj(scope.get("__context__"));
        if (ctx == null) {
            ctx = new LinkedHashMap<String, Object>();
        }
        if ("emoji_mention".equals(name)) {
            if (args.isEmpty()) {
                return "";
            }
            Map<String, Object> target = obj(args.get(0));
            if (target != null) {
                if (truthy(target.get("mention"))) {
                    return toText(target.get("mention"));
                }
                return "<" + (truthy(target.get("animated"))
                    ? "a" : "") + ":" + toText(target.get("name"))
                    + ":" + toText(target.get("id")) + ">";
            }
            return toText(args.get(0));
        }
        if (MEDIA_BUILTINS.contains(name)) {
            // 💡 実接続（ホストあり）だけ実際に生成・加工し、
            // 💡 dry-run / テストでは決定的な記述子を返す
            if (host != null && !dryRun) {
                return mediaLive(name, args, line);
            }
            return mediaDescriptor(name, args, line);
        }
        if ("run_external".equals(name)) {
            return runExternalBuiltin(args, line);
        }
        if (isVoiceBuiltin(name)) {
            return voiceBuiltin(name, args, ctx, line);
        }
        if ("env".equals(name) || "env_list".equals(name)) {
            String envName = envName(name, args, line);
            String fallback = args.size() > 1
                ? toText(args.get(1)) : "";
            Map<String, Object> state = envState(envName, line);
            String value;
            if (state != null
                    && Boolean.TRUE.equals(state.get("has_set"))) {
                value = toText(state.get("set"));
            } else {
                value = environ.containsKey(envName)
                    ? environ.get(envName) : fallback;
            }
            if ("env".equals(name)) {
                return value;
            }
            List<String> base = parseEnvList(value);
            if (state == null) {
                List<Object> out = new ArrayList<Object>();
                out.addAll(base);
                return out;
            }
            return effectiveEnvList(base, state);
        }
        if ("env_set".equals(name) || "env_clear".equals(name)
                || "env_list_add".equals(name)
                || "env_list_remove".equals(name)
                || "env_list_reset".equals(name)) {
            String envName = envName(name, args, line);
            Map<String, Object> state = envState(envName, line);
            if (state == null) {
                throw errorAt("環境変数 " + envName
                    + " は上書きが許可されていません。", line);
            }
            String value = args.size() > 1
                ? toText(args.get(1)) : "";
            if ("env_set".equals(name)) {
                state.put("has_set", Boolean.TRUE);
                state.put("set", value);
            } else if ("env_clear".equals(name)) {
                state.put("has_set", Boolean.FALSE);
                state.put("set", "");
            } else if ("env_list_reset".equals(name)) {
                state = emptyEnvOverride();
            } else if ("env_list_add".equals(name)) {
                List<Object> add = list(state, "add");
                if (!add.contains(value)) {
                    add.add(value);
                }
                list(state, "remove").remove(value);
            } else {
                List<Object> remove = list(state, "remove");
                if (!remove.contains(value)) {
                    remove.add(value);
                }
                list(state, "add").remove(value);
            }
            state = normalizeEnvOverride(state, envName, line);
            Map<String, Object> all =
                obj(sharedData.get("__env_override__"));
            if (all == null) {
                all = new LinkedHashMap<String, Object>();
                sharedData.put("__env_override__", all);
            }
            all.put(envName, state);
            return null;
        }
        if (name.startsWith("http_")) {
            return httpBuiltin(name, args, line);
        }
        if (name.startsWith("session_")) {
            Map<String, Object> sessions =
                internalMap("__sessions__");
            String key = args.isEmpty() ? "" : toText(args.get(0));
            if ("session_set".equals(name)) {
                sessions.put(key, cloneValue(
                    args.size() > 1 ? args.get(1) : null));
                return null;
            }
            if ("session_get".equals(name)) {
                return cloneValue(sessions.containsKey(key)
                    ? sessions.get(key)
                    : args.size() > 1 ? args.get(1) : null);
            }
            if ("session_exists".equals(name)) {
                return Boolean.valueOf(sessions.containsKey(key));
            }
            if ("session_delete".equals(name)) {
                return Boolean.valueOf(sessions.remove(key) != null);
            }
            List<String> keys =
                new ArrayList<String>(sessions.keySet());
            Collections.sort(keys);
            List<Object> out = new ArrayList<Object>();
            out.addAll(keys);
            return out;
        }
        if (name.startsWith("invite_")) {
            Map<String, Object> invites = internalMap("__invites__");
            if ("invite_snapshot".equals(name)) {
                Object guildValue = args.isEmpty()
                    ? ctx.get("guild") : args.get(0);
                Map<String, Object> guild = obj(guildValue);
                List<Object> rows = guild == null
                    ? new ArrayList<Object>() : list(guild, "invites");
                invites.put(guild == null
                    ? "" : toText(guild.get("id")),
                    cloneValue(rows));
                return cloneValue(rows);
            }
            if ("invite_join".equals(name)
                    || "invite_leave".equals(name)) {
                Map<String, Object> record =
                    new LinkedHashMap<String, Object>();
                record.put("member", hostSummary(
                    args.isEmpty() ? null : args.get(0)));
                record.put("invite", hostSummary(
                    args.size() > 1 ? args.get(1) : null));
                List<Object> rows = asList(invites.get(name));
                if (rows == null) {
                    rows = new ArrayList<Object>();
                    invites.put(name, rows);
                }
                rows.add(record);
                return record;
            }
            List<Object> joins = asList(invites.get("invite_join"));
            List<Object> leaves =
                asList(invites.get("invite_leave"));
            Map<String, Object> stats =
                new LinkedHashMap<String, Object>();
            stats.put("joins", Double.valueOf(
                joins == null ? 0 : joins.size()));
            stats.put("leaves", Double.valueOf(
                leaves == null ? 0 : leaves.size()));
            stats.put("records", joins == null
                ? new ArrayList<Object>() : cloneValue(joins));
            return stats;
        }
        if ("has_permission".equals(name)
                || "has_any_permission".equals(name)
                || "has_all_permissions".equals(name)) {
            return Boolean.valueOf(hasPermission(
                args.isEmpty() ? null : args.get(0),
                args.size() > 1
                    ? args.subList(1, args.size())
                    : new ArrayList<Object>(), name));
        }
        if ("has_role".equals(name) || "has_any_role".equals(name)
                || "has_all_roles".equals(name)) {
            return Boolean.valueOf(hasRole(
                args.isEmpty() ? null : args.get(0),
                args.size() > 1
                    ? args.subList(1, args.size())
                    : new ArrayList<Object>(), name));
        }
        if ("member_permissions".equals(name)) {
            Map<String, Object> target =
                args.isEmpty() ? null : obj(args.get(0));
            return target == null ? new ArrayList<Object>()
                : cloneValue(list(target, "permissions"));
        }
        if ("bot_permissions".equals(name)) {
            Map<String, Object> bot = obj(ctx.get("bot"));
            return bot == null ? new ArrayList<Object>()
                : cloneValue(list(bot, "permissions"));
        }
        if ("is_owner".equals(name)) {
            Map<String, Object> guild = obj(ctx.get("guild"));
            Object target = args.isEmpty()
                ? ctx.get("author") : args.get(0);
            Map<String, Object> targetMap = obj(target);
            return Boolean.valueOf(toText(targetMap != null
                ? targetMap.get("id") : target).equals(toText(
                    guild == null ? null : guild.get("owner_id"))));
        }
        if ("is_administrator".equals(name)) {
            return Boolean.valueOf(hasPermission(
                args.isEmpty() ? ctx.get("author") : args.get(0),
                Arrays.asList((Object) "administrator"),
                "has_permission"));
        }
        if ("is_bot_owner".equals(name)
                || "bot_owner_ids".equals(name)) {
            List<String> owners = botOwnerIds();
            if ("bot_owner_ids".equals(name)) {
                List<Object> out = new ArrayList<Object>();
                out.addAll(owners);
                return out;
            }
            Object target = args.isEmpty()
                ? ctx.get("author") : args.get(0);
            Map<String, Object> targetMap = obj(target);
            return Boolean.valueOf(owners.contains(toText(
                targetMap != null ? targetMap.get("id") : target)));
        }
        if ("find_channel".equals(name) || "find_role".equals(name)
                || "find_member".equals(name)
                || "fetch_member".equals(name)
                || "find_thread".equals(name)
                || "find_emoji".equals(name)
                || "find_sticker".equals(name)
                || "find_scheduled_event".equals(name)
                || "find_soundboard_sound".equals(name)) {
            Map<String, Object> guild = !args.isEmpty()
                    && obj(args.get(0)) != null
                ? obj(args.get(0)) : obj(ctx.get("guild"));
            String wanted = args.size() > 1
                ? toText(args.get(1)) : "";
            if (wanted.isEmpty()) {
                return null;
            }
            String key = "find_role".equals(name) ? "roles"
                : "find_member".equals(name)
                    || "fetch_member".equals(name) ? "members"
                : "find_thread".equals(name) ? "threads"
                : "channels";
            for (Object rowValue : list(guild, key)) {
                Map<String, Object> row = obj(rowValue);
                if (row != null && (wanted.equals(
                        toText(row.get("id")))
                        || wanted.equals(toText(row.get("name"))))) {
                    return row;
                }
            }
            return host != null
                ? host.hostCall(name, args, ctx, line) : null;
        }
        if (name.startsWith("list_") || name.startsWith("search_")
                || "role_members".equals(name)
                || "reaction_users".equals(name)) {
            if (host != null) {
                return host.hostCall(name, args, ctx, line);
            }
            if ("list_channel_overwrites".equals(name)) {
                Map<String, Object> channel =
                    args.isEmpty() ? null : obj(args.get(0));
                return channel == null ? new ArrayList<Object>()
                    : cloneValue(list(channel, "overwrites"));
            }
            Map<String, String> keys =
                new LinkedHashMap<String, String>();
            keys.put("list_channels", "channels");
            keys.put("search_channels", "channels");
            keys.put("list_categories", "channels");
            keys.put("list_roles", "roles");
            keys.put("search_roles", "roles");
            keys.put("list_members", "members");
            keys.put("search_members", "members");
            keys.put("list_invites", "invites");
            keys.put("list_threads", "threads");
            String key = keys.get(name);
            Map<String, Object> guild = obj(ctx.get("guild"));
            return key == null || guild == null
                ? new ArrayList<Object>()
                : cloneValue(list(guild, key));
        }
        if ("channel_overwrite".equals(name)) {
            Map<String, Object> channel =
                args.isEmpty() ? null : obj(args.get(0));
            String wanted = args.size() > 1
                ? toText(args.get(1)) : "";
            for (Object rowValue : list(channel, "overwrites")) {
                Map<String, Object> row = obj(rowValue);
                if (row != null
                        && wanted.equals(toText(row.get("id")))) {
                    return row;
                }
            }
            return null;
        }
        if ("fetch_message".equals(name)
                || "fetch_messages".equals(name)
                || "search_messages".equals(name)
                || "first_attachment".equals(name)) {
            if (host != null) {
                return host.hostCall(name, args, ctx, line);
            }
            Map<String, Object> message = obj(ctx.get("message"));
            if (message == null) {
                message = new LinkedHashMap<String, Object>();
            }
            if ("fetch_messages".equals(name)
                    || "search_messages".equals(name)) {
                List<Object> out = new ArrayList<Object>();
                out.add(message);
                return out;
            }
            if ("first_attachment".equals(name)) {
                List<Object> rows = list(message, "attachments");
                return rows.isEmpty() ? null : rows.get(0);
            }
            return message;
        }
        if ("local_file".equals(name)
                || "spoiler_file".equals(name)
                || "download_attachment".equals(name)) {
            if (host != null) {
                return host.hostCall(name, args, ctx, line);
            }
            Object raw = args.isEmpty() ? "" : args.get(0);
            Map<String, Object> rawMap = obj(raw);
            String label;
            if (rawMap != null) {
                Object picked = truthy(rawMap.get("name"))
                    ? rawMap.get("name")
                    : truthy(rawMap.get("filename"))
                        ? rawMap.get("filename") : rawMap.get("url");
                label = toText(picked);
            } else {
                label = toText(raw);
            }
            String normalized = label.replace('\\', '/');
            while (normalized.endsWith("/")) {
                normalized = normalized.substring(
                    0, normalized.length() - 1);
            }
            String filename = normalized.contains("/")
                ? normalized.substring(
                    normalized.lastIndexOf('/') + 1) : normalized;
            if (filename.isEmpty()) {
                filename = "file";
            }
            Map<String, Object> descriptor =
                new LinkedHashMap<String, Object>();
            descriptor.put("id", "dry-run-attachment");
            descriptor.put("name", filename);
            descriptor.put("filename", filename);
            descriptor.put("url", label);
            descriptor.put("size", Double.valueOf(0));
            descriptor.put("spoiler",
                Boolean.valueOf("spoiler_file".equals(name)));
            return descriptor;
        }
        if ("store_entries".equals(name)
                || "store_sum".equals(name)
                || "store_count".equals(name)
                || "top_members".equals(name)) {
            return storeAggregate(name, args, ctx, line);
        }
        // 💡 create_*等の残りホスト効果
        if (host != null) {
            return host.hostCall(name, args, ctx, line);
        }
        hostCounter += 1;
        Map<String, Object> action =
            new LinkedHashMap<String, Object>();
        action.put("kind", "host_call");
        action.put("name", name);
        action.put("args", hostSummary(args));
        actions.add(action);
        Map<String, Object> result =
            new LinkedHashMap<String, Object>();
        result.put("id", "dry-run-" + name + "-" + hostCounter);
        result.put("name", args.isEmpty()
            ? name : toText(args.get(args.size() - 1)));
        result.put("code", "dry-run-" + hostCounter);
        result.put("url", "https://discord.com/dry-run/" + name);
        return result;
    }

    // 📌 外部HTTP通信（許可先・SSRF・上限をPython版とそろえる）
    private static class HttpTarget {
        String url;
        String scheme;
        String host;
        int port;
        String path;
        boolean local;
    }

    private static class PreparedHttp {
        String method;
        String url;
        String scheme;
        String host;
        int port;
        String target;
        Map<String, String> headers =
            new LinkedHashMap<String, String>();
        byte[] body;
        double timeout;
        int maxBytes;
        boolean followRedirects;
        boolean local;
    }

    private static class HttpResponseData {
        int status;
        Map<String, Object> headers =
            new LinkedHashMap<String, Object>();
        byte[] body = new byte[0];
        String url;
    }

    private static boolean pythonTruthy(Object value) {
        if (value == null) {
            return false;
        }
        if (value instanceof Boolean) {
            return ((Boolean) value).booleanValue();
        }
        if (value instanceof Number) {
            return ((Number) value).doubleValue() != 0;
        }
        if (value instanceof String) {
            return !((String) value).isEmpty();
        }
        if (value instanceof List) {
            return !((List<?>) value).isEmpty();
        }
        if (value instanceof Map) {
            return !((Map<?, ?>) value).isEmpty();
        }
        return true;
    }

    private static String pythonStr(Object value) {
        if (value == null) {
            return "None";
        }
        if (value instanceof Boolean) {
            return ((Boolean) value).booleanValue()
                ? "True" : "False";
        }
        if (value instanceof Number) {
            // 💡 数値は正準表記（HTTPヘッダー・クエリ等）
            return canonicalNumberText(
                ((Number) value).doubleValue());
        }
        return toText(value);
    }

    private Object httpBuiltin(String name, List<Object> args,
            int line) {
        String method;
        String url;
        Map<String, Object> options;
        if ("http_request".equals(name)) {
            method = args.isEmpty() ? "GET"
                : toText(args.get(0)).toUpperCase(
                    java.util.Locale.ROOT);
            url = args.size() > 1 ? toText(args.get(1)) : "";
            options = args.size() > 2 ? obj(args.get(2)) : null;
        } else {
            method = name.substring(5).toUpperCase(
                java.util.Locale.ROOT);
            url = args.isEmpty() ? "" : toText(args.get(0));
            options = args.size() > 1 ? obj(args.get(1)) : null;
        }
        if (options == null) {
            options = new LinkedHashMap<String, Object>();
        }
        Map<String, Object> recordedOptions = options;
        if (!dryRun && !"http_request".equals(name)
                && ("POST".equals(method) || "PUT".equals(method)
                    || "PATCH".equals(method))
                && args.size() > 1 && args.get(1) != null) {
            // 💡 POST/PUT/PATCHの2番目は本体の略記も受ける
            // 💡 （Python本体runtimeと同じ。dry-run記録は元の形）
            Set<String> optionKeys = new LinkedHashSet<String>(
                Arrays.asList("headers", "body", "json", "timeout",
                    "max_bytes", "follow_redirects", "bearer_env",
                    "header_env", "query"));
            Object payload = args.get(1);
            Map<String, Object> payloadMap = obj(payload);
            Map<String, Object> effective =
                new LinkedHashMap<String, Object>();
            if (payloadMap != null && !payloadMap.isEmpty()
                    && optionKeys.containsAll(payloadMap.keySet())) {
                effective.putAll(payloadMap);
            } else if (payloadMap != null
                    || asList(payload) != null) {
                effective.put("json", payload);
            } else {
                effective.put("body", toText(payload));
            }
            if (args.size() > 2 && args.get(2) != null) {
                Map<String, Object> extra = obj(args.get(2));
                if (extra == null) {
                    throw errorAt(name
                        + " のオプションはレコードにしてください。",
                        line);
                }
                effective.putAll(extra);
            }
            options = effective;
        }
        // 💡 許可ホスト検証はdry-runでも必ず行う
        validateHttpUrl(url, line);
        if (dryRun) {
            Map<String, Object> action =
                new LinkedHashMap<String, Object>();
            action.put("kind", "host_call");
            action.put("name", name);
            List<Object> actionArgs = new ArrayList<Object>();
            actionArgs.add(url);
            actionArgs.add(hostSummary(recordedOptions));
            action.put("args", actionArgs);
            actions.add(action);
            Map<String, Object> result =
                new LinkedHashMap<String, Object>();
            result.put("ok", Boolean.TRUE);
            result.put("status", Double.valueOf(200));
            result.put("json", new LinkedHashMap<String, Object>());
            result.put("text", "");
            result.put("headers",
                new LinkedHashMap<String, Object>());
            result.put("url", url);
            result.put("bytes", Double.valueOf(0));
            return result;
        }
        PreparedHttp prepared =
            prepareHttp(method, url, options, line);
        return performHttp(prepared, line);
    }

    private static boolean isIpv4Literal(String host) {
        String[] parts = host.split("\\.", -1);
        if (parts.length != 4) {
            return false;
        }
        for (String part : parts) {
            if (part.isEmpty() || part.length() > 3) {
                return false;
            }
            for (int i = 0; i < part.length(); i++) {
                if (!Character.isDigit(part.charAt(i))) {
                    return false;
                }
            }
            if (Integer.parseInt(part) > 255) {
                return false;
            }
        }
        return true;
    }

    private static boolean isIpLiteral(String host) {
        return isIpv4Literal(host)
            || (host.contains(":")
                && host.matches("[0-9a-fA-F:.]+"));
    }

    private static String canonicalIp(String host) {
        if (isIpv4Literal(host)) {
            String[] parts = host.split("\\.");
            StringBuilder out = new StringBuilder();
            for (int i = 0; i < parts.length; i++) {
                if (i > 0) {
                    out.append('.');
                }
                out.append(Integer.parseInt(parts[i]));
            }
            return out.toString();
        }
        try {
            return InetAddress.getByName(host).getHostAddress()
                .toLowerCase(java.util.Locale.ROOT);
        } catch (IOException e) {
            return host.toLowerCase(java.util.Locale.ROOT);
        }
    }

    private static boolean isLoopbackHost(String host) {
        if ("localhost".equals(host)
                || host.endsWith(".localhost")) {
            return true;
        }
        if (isIpv4Literal(host)) {
            return Integer.parseInt(host.split("\\.")[0]) == 127;
        }
        if (host.contains(":")) {
            String canonical = canonicalIp(host);
            return "::1".equals(canonical)
                || "0:0:0:0:0:0:0:1".equals(canonical);
        }
        return false;
    }

    private static Object[] parseAllowLocal(String entry) {
        String text = entry == null ? ""
            : entry.trim().toLowerCase(java.util.Locale.ROOT);
        if (text.isEmpty() || text.contains("*")
                || text.contains("/") || text.contains("@")) {
            return null;
        }
        String host;
        String portText;
        if (text.startsWith("[")) {
            int closing = text.indexOf(']');
            if (closing < 0 || closing + 1 >= text.length()
                    || text.charAt(closing + 1) != ':') {
                return null;
            }
            host = text.substring(1, closing);
            portText = text.substring(closing + 2);
        } else {
            int colon = text.lastIndexOf(':');
            if (colon < 0) {
                return null;
            }
            host = text.substring(0, colon);
            portText = text.substring(colon + 1);
        }
        if (!portText.matches("[0-9]+")) {
            return null;
        }
        int port;
        try {
            port = Integer.parseInt(portText);
        } catch (NumberFormatException e) {
            return null;
        }
        if (port < 1 || port > 65535) {
            return null;
        }
        while (host.endsWith(".")) {
            host = host.substring(0, host.length() - 1);
        }
        if ("localhost".equals(host)) {
            return new Object[] {host, Integer.valueOf(port)};
        }
        if (!isIpLiteral(host) || !isLoopbackHost(host)) {
            return null;
        }
        return new Object[] {canonicalIp(host),
            Integer.valueOf(port)};
    }

    private boolean localAllowed(String host, int port) {
        String lowered = host.toLowerCase(java.util.Locale.ROOT);
        while (lowered.endsWith(".")) {
            lowered = lowered.substring(0, lowered.length() - 1);
        }
        if (isIpLiteral(lowered)) {
            lowered = canonicalIp(lowered);
        }
        for (String entry : botStringList("http_allow_local")) {
            Object[] parsed = parseAllowLocal(entry);
            if (parsed != null && lowered.equals(parsed[0])
                    && port == ((Integer) parsed[1]).intValue()) {
                return true;
            }
        }
        return false;
    }

    private boolean hostAllowed(String host) {
        String lowered = host.toLowerCase(java.util.Locale.ROOT);
        while (lowered.endsWith(".")) {
            lowered = lowered.substring(0, lowered.length() - 1);
        }
        for (String pattern : botStringList("http_allow_hosts")) {
            String entry = pattern.trim().toLowerCase(
                java.util.Locale.ROOT);
            if (entry.startsWith("*.")) {
                String suffix = entry.substring(1);
                if (lowered.endsWith(suffix)
                        && !lowered.equals(entry.substring(2))) {
                    return true;
                }
            } else if (lowered.equals(entry)) {
                return true;
            }
        }
        return false;
    }

    private HttpTarget validateHttpUrl(String url, int line) {
        if (url == null || url.trim().isEmpty()
                || url.length() > 2048) {
            throw errorAt(
                "http のURLは2048文字以内の文字列にしてください。",
                line);
        }
        for (int i = 0; i < url.length(); i++) {
            if (url.charAt(i) < 0x20) {
                throw errorAt(
                    "http のURLに制御文字は使えません。", line);
            }
        }
        URI uri;
        try {
            uri = URI.create(url.trim());
        } catch (RuntimeException e) {
            throw errorAt("http のURLが正しくありません。", line);
        }
        String scheme = uri.getScheme() == null ? ""
            : uri.getScheme().toLowerCase(java.util.Locale.ROOT);
        if (!"https".equals(scheme) && !"http".equals(scheme)) {
            throw errorAt(
                "http のURLは https:// で始めてください。", line);
        }
        if (uri.getRawUserInfo() != null) {
            throw errorAt(
                "http のURLに認証情報を埋め込めません。", line);
        }
        String authority = uri.getRawAuthority();
        if (authority == null || authority.isEmpty()) {
            throw errorAt("http のURLにホストがありません。", line);
        }
        String host;
        Integer port = null;
        if (authority.startsWith("[")) {
            int closing = authority.indexOf(']');
            if (closing < 0) {
                throw errorAt(
                    "http のホスト名が正しくありません。", line);
            }
            host = authority.substring(1, closing);
            String rest = authority.substring(closing + 1);
            if (!rest.isEmpty()) {
                if (!rest.startsWith(":")
                        || !rest.substring(1).matches("[0-9]+")) {
                    throw errorAt(
                        "http のURLのポートが正しくありません。",
                        line);
                }
                try {
                    port = Integer.valueOf(rest.substring(1));
                } catch (NumberFormatException e) {
                    throw errorAt(
                        "http のURLのポートが正しくありません。",
                        line);
                }
            }
        } else {
            int colon = authority.lastIndexOf(':');
            if (colon >= 0
                    && authority.indexOf(':') == colon) {
                host = authority.substring(0, colon);
                String portText = authority.substring(colon + 1);
                if (!portText.matches("[0-9]+")) {
                    throw errorAt(
                        "http のURLのポートが正しくありません。",
                        line);
                }
                try {
                    port = Integer.valueOf(portText);
                } catch (NumberFormatException e) {
                    throw errorAt(
                        "http のURLのポートが正しくありません。",
                        line);
                }
            } else {
                host = authority;
            }
        }
        host = host.toLowerCase(java.util.Locale.ROOT);
        while (host.endsWith(".")) {
            host = host.substring(0, host.length() - 1);
        }
        if (host.isEmpty()) {
            throw errorAt("http のURLにホストがありません。", line);
        }
        int expectedPort = "https".equals(scheme) ? 443 : 80;
        int effectivePort = port == null
            ? expectedPort : port.intValue();
        HttpTarget target = new HttpTarget();
        target.url = url.trim();
        target.scheme = scheme;
        target.host = host;
        target.port = effectivePort;
        String path = uri.getRawPath();
        if (path == null || path.isEmpty()) {
            path = "/";
        }
        if (uri.getRawQuery() != null) {
            path += "?" + uri.getRawQuery();
        }
        target.path = path;
        if (isLoopbackHost(host)) {
            if (localAllowed(host, effectivePort)) {
                target.local = true;
                return target;
            }
            throw errorAt(
                "http の送信先にローカルなホストは使えません。"
                + "同一マシンのサービスへつなぐ場合は、bot 宣言の "
                + "http に allow_local \"127.0.0.1:11434\" のように"
                + "ホスト:ポートを明示してください"
                + "（許可したポート以外へは送れません）。", line);
        }
        if ("http".equals(scheme)
                && !truthy(bot().get("http_allow_http"))) {
            throw errorAt(
                "http:// は既定で使えません。bot 宣言の http に "
                + "allow_http を書いた場合だけ使えます。", line);
        }
        if (host.endsWith(".local") || host.endsWith(".internal")
                || host.endsWith(".home")
                || host.endsWith(".lan")) {
            throw errorAt(
                "http の送信先にローカルなホストは使えません。",
                line);
        }
        if (isIpLiteral(host)) {
            throw errorAt(
                "http の送信先はIPアドレスではなく、許可した"
                + "ホスト名で書いてください。同一マシンへは "
                + "allow_local でループバックを指定してください。",
                line);
        }
        Pattern hostPattern = Pattern.compile(
            "^(?=.{1,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)"
            + "(\\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)+$");
        if (!hostPattern.matcher(host).matches()) {
            throw errorAt("http のホスト名が正しくありません。", line);
        }
        if (botStringList("http_allow_hosts").isEmpty()) {
            throw errorAt(
                "外部HTTPを使うには、bot 宣言に http { allow "
                + "\"api.example.com\" } のように許可先が必要です。",
                line);
        }
        if (!hostAllowed(host)) {
            throw errorAt("http の送信先 " + host
                + " は許可されていません。"
                + "bot 宣言の http allow へ追加してください。", line);
        }
        if (port != null && port.intValue() != expectedPort) {
            throw errorAt("http のポートは " + expectedPort
                + " だけ使えます。", line);
        }
        return target;
    }

    private Map<String, String> cleanHttpHeaders(Object raw,
            int line) {
        Map<String, String> headers =
            new LinkedHashMap<String, String>();
        if (raw == null) {
            return headers;
        }
        Map<String, Object> map = obj(raw);
        if (map == null) {
            throw errorAt(
                "http の headers はレコードにしてください。", line);
        }
        if (map.size() > 20) {
            throw errorAt("http の headers は20件までです。", line);
        }
        Set<String> forbidden =
            new LinkedHashSet<String>(Arrays.asList(
                "host", "content-length", "connection",
                "transfer-encoding", "proxy-authorization",
                "proxy-connection", "te", "trailer", "upgrade",
                "expect"));
        Pattern namePattern = Pattern.compile(
            "[!#$%&'*+\\-.^_`|~0-9A-Za-z]+");
        for (Map.Entry<String, Object> e : map.entrySet()) {
            String name = e.getKey().trim();
            String value = pythonStr(e.getValue());
            if (!namePattern.matcher(name).matches()) {
                throw errorAt("http のヘッダー名 " + name
                    + " が正しくありません。", line);
            }
            if (forbidden.contains(name.toLowerCase(
                    java.util.Locale.ROOT))) {
                throw errorAt("http のヘッダー " + name
                    + " は指定できません。", line);
            }
            boolean control = false;
            for (int i = 0; i < value.length(); i++) {
                if (value.charAt(i) < 0x20) {
                    control = true;
                }
            }
            if (value.length() > 4096 || control) {
                throw errorAt(
                    "http のヘッダー値が長すぎるか、制御文字を"
                    + "含んでいます。", line);
            }
            headers.put(name, value);
        }
        return headers;
    }

    private String httpEnvValue(String envName, int line) {
        String value = environ.containsKey(envName)
            ? environ.get(envName) : System.getenv(envName);
        if (value == null || value.isEmpty()) {
            throw errorAt("環境変数 " + envName
                + " が設定されていません。", line);
        }
        return value;
    }

    private Map<String, String> httpEnvHeaders(
            Map<String, Object> options, int line) {
        Map<String, String> headers =
            new LinkedHashMap<String, String>();
        Pattern envPattern =
            Pattern.compile("^[A-Z][A-Z0-9_]{0,63}$");
        Object bearerEnv = options.get("bearer_env");
        if (bearerEnv != null) {
            String envName = pythonStr(bearerEnv);
            if (!envPattern.matcher(envName).matches()) {
                throw errorAt(
                    "bearer_env には環境変数名（大文字・数字・_）を"
                    + "書いてください。", line);
            }
            headers.put("Authorization",
                "Bearer " + httpEnvValue(envName, line));
        }
        Object headerEnv = options.get("header_env");
        if (headerEnv != null) {
            Map<String, Object> map = obj(headerEnv);
            if (map == null || map.size() > 5) {
                throw errorAt(
                    "header_env は {\"X-Api-Key\": \"ENV_NAME\"} の"
                    + "レコードにしてください。", line);
            }
            for (Map.Entry<String, Object> e : map.entrySet()) {
                String envName = pythonStr(e.getValue());
                if (!envPattern.matcher(envName).matches()) {
                    throw errorAt(
                        "header_env の値には環境変数名を"
                        + "書いてください。", line);
                }
                Map<String, Object> single =
                    new LinkedHashMap<String, Object>();
                single.put(e.getKey(), httpEnvValue(envName, line));
                headers.putAll(cleanHttpHeaders(single, line));
            }
        }
        return headers;
    }

    private static boolean jsonSafe(Object value) {
        if (value == null || value instanceof String
                || value instanceof Boolean) {
            return true;
        }
        if (value instanceof Number) {
            double d = ((Number) value).doubleValue();
            return !Double.isNaN(d) && !Double.isInfinite(d);
        }
        if (value instanceof List) {
            for (Object item : (List<?>) value) {
                if (!jsonSafe(item)) {
                    return false;
                }
            }
            return true;
        }
        if (value instanceof Map) {
            for (Map.Entry<?, ?> e
                    : ((Map<?, ?>) value).entrySet()) {
                if (!(e.getKey() instanceof String)
                        || !jsonSafe(e.getValue())) {
                    return false;
                }
            }
            return true;
        }
        return false;
    }

    private PreparedHttp prepareHttp(String method, String url,
            Map<String, Object> options, int line) {
        Set<String> allowedKeys =
            new LinkedHashSet<String>(Arrays.asList(
                "headers", "body", "json", "timeout", "max_bytes",
                "follow_redirects", "bearer_env", "header_env",
                "query"));
        for (String key : options.keySet()) {
            if (!allowedKeys.contains(key)) {
                throw errorAt("http のオプションに " + key
                    + " は書けません。使えるのは bearer_env、body、"
                    + "follow_redirects、header_env、headers、json、"
                    + "max_bytes、query、timeout です。", line);
            }
        }
        String verb = method.toUpperCase(java.util.Locale.ROOT);
        if (!Arrays.asList("GET", "POST", "PUT", "PATCH",
                "DELETE", "HEAD").contains(verb)) {
            throw errorAt(
                "http のメソッドは GET、POST、PUT、PATCH、DELETE、"
                + "HEAD のどれかです。", line);
        }
        HttpTarget target = validateHttpUrl(url, line);
        Object timeoutRaw = options.containsKey("timeout")
            ? options.get("timeout") : bot().get("http_timeout");
        double timeout = timeoutRaw instanceof Number
            ? ((Number) timeoutRaw).doubleValue() : 5.0;
        if (timeoutRaw != null
                && (!(timeoutRaw instanceof Number)
                    || timeout < 0.1 || timeout > 30.0)) {
            throw errorAt(
                "http の timeout は0.1〜30秒にしてください。", line);
        }
        Object maxRaw = options.containsKey("max_bytes")
            ? options.get("max_bytes") : bot().get("http_max_bytes");
        double maxValue = maxRaw instanceof Number
            ? ((Number) maxRaw).doubleValue() : 262144;
        if (maxRaw != null
                && (!(maxRaw instanceof Number)
                    || maxValue != Math.rint(maxValue)
                    || maxValue < 1024 || maxValue > 1048576)) {
            throw errorAt(
                "http の max_bytes は1024〜1048576にしてください。",
                line);
        }
        Map<String, String> headers =
            cleanHttpHeaders(options.get("headers"), line);
        headers.putAll(httpEnvHeaders(options, line));
        if (!headers.containsKey("User-Agent")) {
            headers.put("User-Agent", "SabaLang/0.40.0");
        }
        if (!headers.containsKey("Accept")) {
            headers.put("Accept",
                "application/json, text/plain, */*");
        }
        byte[] body = null;
        if (options.containsKey("json")
                && options.containsKey("body")) {
            throw errorAt(
                "http の body と json はどちらか1つだけ書けます。",
                line);
        }
        if (options.containsKey("json")) {
            if (!jsonSafe(options.get("json"))) {
                throw errorAt(
                    "http の json には文字列・数値・真偽値・リスト・"
                    + "レコードだけ入れられます。", line);
            }
            body = Json.write(options.get("json"))
                .getBytes(StandardCharsets.UTF_8);
            if (!headers.containsKey("Content-Type")) {
                headers.put("Content-Type", "application/json");
            }
        } else if (options.containsKey("body")
                && options.get("body") != null) {
            if (!(options.get("body") instanceof String)) {
                throw errorAt(
                    "http の body は文字列にしてください。レコードは "
                    + "json に書いてください。", line);
            }
            body = ((String) options.get("body"))
                .getBytes(StandardCharsets.UTF_8);
        }
        if (body != null && body.length > 65536) {
            throw errorAt(
                "http の送信内容は65536バイトまでにしてください。",
                line);
        }
        if (("GET".equals(verb) || "HEAD".equals(verb))
                && body != null) {
            throw errorAt("http の " + verb
                + " には body / json を書けません。", line);
        }
        String path = target.path;
        Object queryRaw = options.get("query");
        if (queryRaw != null) {
            Map<String, Object> query = obj(queryRaw);
            if (query == null || query.size() > 20) {
                throw errorAt(
                    "http の query はレコードにしてください。", line);
            }
            List<String> pairs = new ArrayList<String>();
            for (Map.Entry<String, Object> e : query.entrySet()) {
                if (e.getValue() == null) {
                    continue;
                }
                try {
                    pairs.add(URLEncoder.encode(e.getKey(), "UTF-8")
                        .replace("*", "%2A").replace("%7E", "~")
                        + "=" + URLEncoder.encode(
                            pythonStr(e.getValue()), "UTF-8")
                            .replace("*", "%2A")
                            .replace("%7E", "~"));
                } catch (IOException ex) {
                    throw errorAt(
                        "http の query を組み立てられませんでした。",
                        line);
                }
            }
            if (!pairs.isEmpty()) {
                path += (path.contains("?") ? "&" : "?")
                    + String.join("&", pairs);
            }
        }
        PreparedHttp prepared = new PreparedHttp();
        prepared.method = verb;
        prepared.url = target.url;
        prepared.scheme = target.scheme;
        prepared.host = target.host;
        prepared.port = target.port;
        prepared.target = path;
        prepared.headers = headers;
        prepared.body = body;
        prepared.timeout = timeout;
        prepared.maxBytes = (int) maxValue;
        prepared.followRedirects =
            pythonTruthy(options.get("follow_redirects"));
        prepared.local = target.local;
        return prepared;
    }

    private static boolean isPublicAddress(InetAddress address) {
        byte[] bytes = address.getAddress();
        if (bytes.length == 4) {
            int a = bytes[0] & 0xff;
            int b = bytes[1] & 0xff;
            int c = bytes[2] & 0xff;
            if (a == 0 || a == 10 || a == 127 || a >= 224) {
                return false;
            }
            if (a == 100 && b >= 64 && b <= 127) {
                return false;
            }
            if (a == 169 && b == 254) {
                return false;
            }
            if (a == 172 && b >= 16 && b <= 31) {
                return false;
            }
            if (a == 192 && (b == 168 || (b == 0 && c == 0)
                    || (b == 0 && c == 2)
                    || (b == 88 && c == 99))) {
                return false;
            }
            if (a == 198 && (b == 18 || b == 19
                    || (b == 51 && c == 100))) {
                return false;
            }
            if (a == 203 && b == 0 && c == 113) {
                return false;
            }
            return true;
        }
        if (bytes.length == 16) {
            int a = bytes[0] & 0xff;
            int b = bytes[1] & 0xff;
            int c = bytes[2] & 0xff;
            int d = bytes[3] & 0xff;
            // 💡 公開IPv6は2000::/3だけを対象にする
            if (a < 0x20 || a > 0x3f) {
                return false;
            }
            if (a == 0x20 && b == 0x01
                    && ((c == 0x0d && d == 0xb8)
                        || (c == 0x00 && (d == 0x00 || d == 0x02
                            || (d & 0xf0) == 0x20)))) {
                return false;
            }
            return true;
        }
        return false;
    }

    private InetAddress[] resolveHttpAddresses(
            PreparedHttp request, int line) {
        InetAddress[] addresses;
        try {
            addresses = InetAddress.getAllByName(request.host);
        } catch (IOException e) {
            throw errorAt("http の送信先 " + request.host
                + " を解決できませんでした。", line);
        }
        if (addresses.length == 0) {
            throw errorAt("http の送信先 " + request.host
                + " を解決できませんでした。", line);
        }
        for (InetAddress address : addresses) {
            if (request.local) {
                if (!address.isLoopbackAddress()) {
                    throw errorAt(
                        "http の送信先がループバック以外へ解決された"
                        + "ため送りませんでした（SSRF対策）。", line);
                }
            } else if (!isPublicAddress(address)) {
                throw errorAt(
                    "http の送信先がプライベート・ループバック等の"
                    + "アドレスのため送りませんでした（SSRF対策）。",
                    line);
            }
        }
        return addresses;
    }

    private static int remainingMillis(long deadline, int line) {
        long remaining = (deadline - System.nanoTime()) / 1000000L;
        if (remaining <= 0) {
            throw errorAt(
                "http の通信がタイムアウトしました。", line);
        }
        return (int) Math.max(1L, Math.min(remaining, 30000L));
    }

    private static String readHttpLine(InputStream in, Socket socket,
            long deadline, int line) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        while (true) {
            socket.setSoTimeout(remainingMillis(deadline, line));
            int value = in.read();
            if (value < 0) {
                break;
            }
            if (value == '\n') {
                break;
            }
            if (value != '\r') {
                out.write(value);
            }
            if (out.size() > 65536) {
                throw errorAt(
                    "http の応答ヘッダーが大きすぎます。", line);
            }
        }
        return new String(out.toByteArray(),
            StandardCharsets.ISO_8859_1);
    }

    private static byte[] readHttpBytes(InputStream in,
            Socket socket, long count, int maxBytes,
            long deadline, int line) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buffer = new byte[8192];
        long remaining = count;
        while (remaining > 0) {
            socket.setSoTimeout(remainingMillis(deadline, line));
            int read = in.read(buffer, 0,
                (int) Math.min(buffer.length, remaining));
            if (read < 0) {
                break;
            }
            out.write(buffer, 0, read);
            remaining -= read;
            if (out.size() > maxBytes) {
                throw errorAt("http の応答が上限（" + maxBytes
                    + "バイト）を超えました。max_bytes を上げるか、"
                    + "取得範囲を絞ってください。", line);
            }
        }
        return out.toByteArray();
    }

    private HttpResponseData sendHttpOnce(PreparedHttp request,
            long deadline, int line) {
        InetAddress[] addresses =
            resolveHttpAddresses(request, line);
        Exception lastError = null;
        for (InetAddress address : addresses) {
            Socket socket = new Socket();
            try {
                socket.connect(new InetSocketAddress(
                    address, request.port),
                    remainingMillis(deadline, line));
                socket.setSoTimeout(
                    remainingMillis(deadline, line));
                Socket transport = socket;
                if ("https".equals(request.scheme)) {
                    SSLSocketFactory sslFactory = (SSLSocketFactory)
                        SSLSocketFactory.getDefault();
                    SSLSocket ssl = (SSLSocket)
                        sslFactory.createSocket(
                            socket, request.host, request.port,
                            true);
                    SSLParameters params = ssl.getSSLParameters();
                    params.setEndpointIdentificationAlgorithm(
                        "HTTPS");
                    if (!isIpLiteral(request.host)) {
                        params.setServerNames(Arrays.asList(
                            new SNIHostName(request.host)));
                    }
                    ssl.setSSLParameters(params);
                    ssl.setSoTimeout(
                        remainingMillis(deadline, line));
                    ssl.startHandshake();
                    transport = ssl;
                }
                StringBuilder head = new StringBuilder();
                head.append(request.method).append(' ')
                    .append(request.target)
                    .append(" HTTP/1.1\r\n");
                String hostHeader = request.host.contains(":")
                    ? "[" + request.host + "]" : request.host;
                int defaultPort = "https".equals(request.scheme)
                    ? 443 : 80;
                if (request.port != defaultPort) {
                    hostHeader += ":" + request.port;
                }
                head.append("Host: ").append(hostHeader)
                    .append("\r\n");
                head.append("Connection: close\r\n");
                for (Map.Entry<String, String> e
                        : request.headers.entrySet()) {
                    String lower = e.getKey().toLowerCase(
                        java.util.Locale.ROOT);
                    if ("host".equals(lower)
                            || "connection".equals(lower)
                            || "content-length".equals(lower)) {
                        continue;
                    }
                    head.append(e.getKey()).append(": ")
                        .append(e.getValue()).append("\r\n");
                }
                if (request.body != null) {
                    head.append("Content-Length: ")
                        .append(request.body.length).append("\r\n");
                }
                head.append("\r\n");
                OutputStream out = transport.getOutputStream();
                out.write(head.toString().getBytes(
                    StandardCharsets.UTF_8));
                if (request.body != null) {
                    out.write(request.body);
                }
                out.flush();
                InputStream in = transport.getInputStream();
                String statusLine = readHttpLine(
                    in, transport, deadline, line);
                String[] statusParts = statusLine.split(" ", 3);
                if (statusParts.length < 2
                        || !statusParts[0].startsWith("HTTP/")) {
                    throw new IOException("応答形式が不正です");
                }
                int status = Integer.parseInt(statusParts[1]);
                Map<String, Object> headers =
                    new LinkedHashMap<String, Object>();
                while (true) {
                    String headerLine = readHttpLine(
                        in, transport, deadline, line);
                    if (headerLine.isEmpty()) {
                        break;
                    }
                    int colon = headerLine.indexOf(':');
                    if (colon > 0) {
                        headers.put(headerLine.substring(0, colon)
                            .trim().toLowerCase(
                                java.util.Locale.ROOT),
                            headerLine.substring(colon + 1).trim());
                    }
                }
                byte[] body;
                String transfer = toText(
                    headers.get("transfer-encoding"))
                    .toLowerCase(java.util.Locale.ROOT);
                if ("HEAD".equals(request.method)
                        || status == 204 || status == 304
                        || (status >= 100 && status < 200)) {
                    body = new byte[0];
                } else if (transfer.contains("chunked")) {
                    ByteArrayOutputStream all =
                        new ByteArrayOutputStream();
                    while (true) {
                        String sizeLine = readHttpLine(
                            in, transport, deadline, line).trim();
                        int semi = sizeLine.indexOf(';');
                        if (semi >= 0) {
                            sizeLine = sizeLine.substring(0, semi);
                        }
                        long size = Long.parseLong(
                            sizeLine.trim(), 16);
                        if (size == 0) {
                            while (!readHttpLine(in, transport,
                                    deadline, line).isEmpty()) {
                                // 💡 トレーラーを読み捨てる
                            }
                            break;
                        }
                        byte[] chunk = readHttpBytes(in, transport,
                            size, request.maxBytes, deadline, line);
                        all.write(chunk);
                        if (all.size() > request.maxBytes) {
                            throw errorAt("http の応答が上限（"
                                + request.maxBytes
                                + "バイト）を超えました。"
                                + "max_bytes を上げるか、"
                                + "取得範囲を絞ってください。", line);
                        }
                        readHttpLine(in, transport, deadline, line);
                    }
                    body = all.toByteArray();
                } else if (headers.containsKey("content-length")) {
                    long length = Long.parseLong(toText(
                        headers.get("content-length")).trim());
                    if (length > request.maxBytes) {
                        throw errorAt("http の応答が上限（"
                            + request.maxBytes
                            + "バイト）を超えました。"
                            + "max_bytes を上げるか、"
                            + "取得範囲を絞ってください。", line);
                    }
                    body = readHttpBytes(in, transport, length,
                        request.maxBytes, deadline, line);
                } else {
                    ByteArrayOutputStream all =
                        new ByteArrayOutputStream();
                    byte[] buffer = new byte[8192];
                    while (true) {
                        transport.setSoTimeout(
                            remainingMillis(deadline, line));
                        int read = in.read(buffer);
                        if (read < 0) {
                            break;
                        }
                        all.write(buffer, 0, read);
                        if (all.size() > request.maxBytes) {
                            throw errorAt("http の応答が上限（"
                                + request.maxBytes
                                + "バイト）を超えました。"
                                + "max_bytes を上げるか、"
                                + "取得範囲を絞ってください。", line);
                        }
                    }
                    body = all.toByteArray();
                }
                HttpResponseData response = new HttpResponseData();
                response.status = status;
                response.headers = headers;
                response.body = body;
                response.url = request.url;
                transport.close();
                return response;
            } catch (SabaError e) {
                try {
                    socket.close();
                } catch (IOException ignored) {
                    // 💡 閉じられなくても元のエラーを優先する
                }
                throw e;
            } catch (Exception e) {
                lastError = e;
                try {
                    socket.close();
                } catch (IOException ignored) {
                    // 💡 次のアドレスへ進む
                }
                if (System.nanoTime() >= deadline) {
                    throw errorAt(
                        "http の通信がタイムアウトしました。", line);
                }
            }
        }
        throw errorAt("http の通信に失敗しました（"
            + (lastError == null ? "不明"
                : lastError.getClass().getSimpleName())
            + "）。送信先とネットワークを確認してください。", line);
    }

    private Map<String, Object> httpResponseRecord(
            HttpResponseData response) {
        String text = new String(response.body,
            StandardCharsets.UTF_8);
        Object parsed = null;
        String contentType = toText(
            response.headers.get("content-type"));
        String trimmed = text.trim();
        if ((contentType.contains("json")
                || trimmed.startsWith("{")
                || trimmed.startsWith("["))
                && !trimmed.isEmpty()) {
            try {
                parsed = Json.parse(text);
            } catch (RuntimeException ignored) {
                parsed = null;
            }
        }
        Map<String, Object> record =
            new LinkedHashMap<String, Object>();
        record.put("status", Double.valueOf(response.status));
        record.put("ok", Boolean.valueOf(
            response.status >= 200 && response.status < 300));
        record.put("headers", response.headers);
        record.put("text", text);
        record.put("json", parsed);
        record.put("url", response.url);
        record.put("bytes", Double.valueOf(response.body.length));
        return record;
    }

    private Map<String, Object> performHttp(
            PreparedHttp request, int line) {
        long deadline = System.nanoTime()
            + (long) (request.timeout * 1000000000.0);
        PreparedHttp current = request;
        for (int redirect = 0; redirect <= 3; redirect++) {
            HttpResponseData response =
                sendHttpOnce(current, deadline, line);
            String location = toText(
                response.headers.get("location"));
            boolean redirectStatus = response.status == 301
                || response.status == 302
                || response.status == 303
                || response.status == 307
                || response.status == 308;
            if (!redirectStatus || location.isEmpty()
                    || !current.followRedirects) {
                return httpResponseRecord(response);
            }
            if (redirect >= 3) {
                throw errorAt(
                    "http のリダイレクトが3回を超えました。", line);
            }
            String nextUrl;
            try {
                nextUrl = URI.create(current.url)
                    .resolve(location).toString();
            } catch (RuntimeException e) {
                throw errorAt(
                    "http のリダイレクト先が正しくありません。",
                    line);
            }
            HttpTarget target = validateHttpUrl(nextUrl, line);
            PreparedHttp next = new PreparedHttp();
            next.method = current.method;
            next.body = current.body;
            if (response.status == 303
                    || ((response.status == 301
                        || response.status == 302)
                        && !"GET".equals(current.method)
                        && !"HEAD".equals(current.method))) {
                next.method = "GET";
                next.body = null;
            }
            next.url = target.url;
            next.scheme = target.scheme;
            next.host = target.host;
            next.port = target.port;
            next.target = target.path;
            next.local = target.local;
            next.timeout = current.timeout;
            next.maxBytes = current.maxBytes;
            next.followRedirects = true;
            for (Map.Entry<String, String> e
                    : current.headers.entrySet()) {
                String lower = e.getKey().toLowerCase(
                    java.util.Locale.ROOT);
                if (!"authorization".equals(lower)
                        && !"cookie".equals(lower)) {
                    next.headers.put(e.getKey(), e.getValue());
                }
            }
            current = next;
        }
        throw errorAt("http のリダイレクトが多すぎます。", line);
    }

    // 📌 SQLite保存先（Python版と同じ表・依存追加なし）
    // 💡 JDK 21以降のFFMでシステムのlibsqlite3を呼ぶ。使えない
    // 💡 環境ではJSONへ黙って落とさず明示エラーにする
    static class Sqlite {
        private static class Native {
            Object arena;
            Object nullSegment;
            Object transientSegment;
            Class<?> segmentClass;
            java.lang.invoke.MethodHandle open;
            java.lang.invoke.MethodHandle close;
            java.lang.invoke.MethodHandle exec;
            java.lang.invoke.MethodHandle prepare;
            java.lang.invoke.MethodHandle bindText;
            java.lang.invoke.MethodHandle step;
            java.lang.invoke.MethodHandle columnText;
            java.lang.invoke.MethodHandle finalizeStmt;
            java.lang.invoke.MethodHandle errmsg;
            java.lang.reflect.Method allocateFrom;
            java.lang.reflect.Method allocate;
            java.lang.reflect.Method getAddress;
            java.lang.reflect.Method reinterpret;
            java.lang.reflect.Method getString;
            java.lang.reflect.Method address;
        }

        private static Native nativeLib;

        private static Object descriptor(Class<?> valueLayoutClass,
                Object result, Object... params) throws Exception {
            Class<?> descriptorClass = Class.forName(
                "java.lang.foreign.FunctionDescriptor");
            Class<?> memoryLayoutClass = Class.forName(
                "java.lang.foreign.MemoryLayout");
            Object array = java.lang.reflect.Array.newInstance(
                memoryLayoutClass, params.length);
            for (int i = 0; i < params.length; i++) {
                java.lang.reflect.Array.set(array, i, params[i]);
            }
            return descriptorClass.getMethod("of",
                memoryLayoutClass, array.getClass())
                .invoke(null, result, array);
        }

        private static synchronized Native loadNative() {
            if (nativeLib != null) {
                return nativeLib;
            }
            try {
                Native n = new Native();
                Class<?> arenaClass = Class.forName(
                    "java.lang.foreign.Arena");
                n.arena = arenaClass.getMethod("global")
                    .invoke(null);
                Class<?> linkerClass = Class.forName(
                    "java.lang.foreign.Linker");
                Object linker = linkerClass.getMethod("nativeLinker")
                    .invoke(null);
                Class<?> lookupClass = Class.forName(
                    "java.lang.foreign.SymbolLookup");
                Object lookup = null;
                String[] candidates = {"sqlite3",
                    "libsqlite3.so.0", "libsqlite3.so",
                    "winsqlite3.dll", "libsqlite3.dylib",
                    "/usr/lib/x86_64-linux-gnu/libsqlite3.so.0",
                    "/usr/lib/libsqlite3.so.0",
                    "/opt/homebrew/lib/libsqlite3.dylib"};
                for (String candidate : candidates) {
                    try {
                        lookup = lookupClass.getMethod(
                            "libraryLookup", String.class, arenaClass)
                            .invoke(null, candidate, n.arena);
                        break;
                    } catch (Exception ignored) {
                        // 💡 次の候補を試す
                    }
                }
                if (lookup == null) {
                    throw new SabaError(
                        "SQLite保存先を使うにはlibsqlite3が必要です。"
                        + "JSONへは自動で切り替えません。");
                }
                n.segmentClass = Class.forName(
                    "java.lang.foreign.MemorySegment");
                n.nullSegment = n.segmentClass.getField("NULL")
                    .get(null);
                n.transientSegment = n.segmentClass.getMethod(
                    "ofAddress", long.class).invoke(null, -1L);
                Class<?> valueLayoutClass = Class.forName(
                    "java.lang.foreign.ValueLayout");
                Object addressLayout = valueLayoutClass
                    .getField("ADDRESS").get(null);
                Object intLayout = valueLayoutClass
                    .getField("JAVA_INT").get(null);
                Class<?> descriptorClass = Class.forName(
                    "java.lang.foreign.FunctionDescriptor");
                java.lang.reflect.Method find = lookupClass
                    .getMethod("find", String.class);
                Class<?> linkerOptionClass = Class.forName(
                    "java.lang.foreign.Linker$Option");
                Object emptyOptions = java.lang.reflect.Array
                    .newInstance(linkerOptionClass, 0);
                java.lang.reflect.Method downcallMethod =
                    linkerClass.getMethod("downcallHandle",
                        n.segmentClass, descriptorClass,
                        emptyOptions.getClass());
                // 💡 JDK 21の可変長引数を反射で渡す
                java.util.function.BiFunction<Object, Object,
                    Object> downcall = (symbol, descriptor) -> {
                    try {
                        return downcallMethod.invoke(linker, symbol,
                            descriptor, emptyOptions);
                    } catch (Exception e) {
                        throw new RuntimeException(e);
                    }
                };
                java.util.Map<String, Object> symbols =
                    new LinkedHashMap<String, Object>();
                for (String name : Arrays.asList("sqlite3_open",
                        "sqlite3_close", "sqlite3_exec",
                        "sqlite3_prepare_v2", "sqlite3_bind_text",
                        "sqlite3_step", "sqlite3_column_text",
                        "sqlite3_finalize", "sqlite3_errmsg")) {
                    Object optional = find.invoke(lookup, name);
                    java.util.Optional<?> found =
                        (java.util.Optional<?>) optional;
                    if (!found.isPresent()) {
                        throw new SabaError(
                            "libsqlite3に必要な関数がありません: "
                            + name);
                    }
                    symbols.put(name, found.get());
                }
                n.open = (java.lang.invoke.MethodHandle)
                    downcall.apply(symbols.get("sqlite3_open"),
                        descriptor(valueLayoutClass, intLayout,
                            addressLayout, addressLayout));
                n.close = (java.lang.invoke.MethodHandle)
                    downcall.apply(
                        symbols.get("sqlite3_close"),
                        descriptor(valueLayoutClass, intLayout,
                            addressLayout));
                n.exec = (java.lang.invoke.MethodHandle)
                    downcall.apply(symbols.get("sqlite3_exec"),
                        descriptor(valueLayoutClass, intLayout,
                            addressLayout, addressLayout,
                            addressLayout, addressLayout,
                            addressLayout));
                n.prepare = (java.lang.invoke.MethodHandle)
                    downcall.apply(
                        symbols.get("sqlite3_prepare_v2"),
                        descriptor(valueLayoutClass, intLayout,
                            addressLayout, addressLayout, intLayout,
                            addressLayout, addressLayout));
                n.bindText = (java.lang.invoke.MethodHandle)
                    downcall.apply(
                        symbols.get("sqlite3_bind_text"),
                        descriptor(valueLayoutClass, intLayout,
                            addressLayout, intLayout, addressLayout,
                            intLayout, addressLayout));
                n.step = (java.lang.invoke.MethodHandle)
                    downcall.apply(symbols.get("sqlite3_step"),
                        descriptor(valueLayoutClass, intLayout,
                            addressLayout));
                n.columnText = (java.lang.invoke.MethodHandle)
                    downcall.apply(
                        symbols.get("sqlite3_column_text"),
                        descriptor(valueLayoutClass, addressLayout,
                            addressLayout, intLayout));
                n.finalizeStmt = (java.lang.invoke.MethodHandle)
                    downcall.apply(
                        symbols.get("sqlite3_finalize"),
                        descriptor(valueLayoutClass, intLayout,
                            addressLayout));
                n.errmsg = (java.lang.invoke.MethodHandle)
                    downcall.apply(
                        symbols.get("sqlite3_errmsg"),
                        descriptor(valueLayoutClass, addressLayout,
                            addressLayout));
                try {
                    n.allocateFrom = arenaClass.getMethod(
                        "allocateFrom", String.class);
                } catch (NoSuchMethodException e) {
                    // 💡 JDK 21ではallocateUtf8String
                    n.allocateFrom = arenaClass.getMethod(
                        "allocateUtf8String", String.class);
                }
                n.allocate = arenaClass.getMethod(
                    "allocate", long.class);
                Class<?> addressLayoutClass = Class.forName(
                    "java.lang.foreign.AddressLayout");
                n.getAddress = n.segmentClass.getMethod("get",
                    addressLayoutClass, long.class);
                n.reinterpret = n.segmentClass.getMethod(
                    "reinterpret", long.class);
                try {
                    n.getString = n.segmentClass.getMethod(
                        "getString", long.class);
                } catch (NoSuchMethodException e) {
                    // 💡 JDK 21ではgetUtf8String
                    n.getString = n.segmentClass.getMethod(
                        "getUtf8String", long.class);
                }
                n.address = n.segmentClass.getMethod("address");
                nativeLib = n;
                return n;
            } catch (SabaError e) {
                throw e;
            } catch (Exception e) {
                throw new SabaError(
                    "SQLite保存先を使うにはJDK 21以降（FFM）と"
                    + "libsqlite3が必要です。JSONへは自動で"
                    + "切り替えません（"
                    + e.getClass().getSimpleName() + "）。");
            }
        }

        private static class Connection implements AutoCloseable {
            final Native n;
            final String path;
            Object db;

            Connection(String path) {
                this.n = loadNative();
                this.path = path;
                try {
                    Path file = Paths.get(path);
                    Path parent = file.toAbsolutePath().getParent();
                    if (parent != null) {
                        Files.createDirectories(parent);
                    }
                    Object out = n.allocate.invoke(n.arena, 8L);
                    int rc = ((Integer) n.open.invokeWithArguments(
                        n.allocateFrom.invoke(n.arena, path), out))
                        .intValue();
                    db = n.getAddress.invoke(out,
                        valueAddressLayout(), 0L);
                    if (rc != 0) {
                        String message = errorMessage();
                        close();
                        throw new SabaError(
                            "store の保存先 " + path
                            + " を開けませんでした。"
                            + "書き込める場所を指定してください。"
                            + (message.isEmpty()
                                ? "" : "（" + message + "）"));
                    }
                } catch (SabaError e) {
                    throw e;
                } catch (Throwable e) {
                    throw new SabaError(
                        "store の保存先 " + path
                        + " を開けませんでした。"
                        + "書き込める場所を指定してください。");
                }
            }

            private Object valueAddressLayout() throws Exception {
                return Class.forName(
                    "java.lang.foreign.ValueLayout")
                    .getField("ADDRESS").get(null);
            }

            String errorMessage() {
                try {
                    Object segment = n.errmsg
                        .invokeWithArguments(db);
                    return segmentText(segment);
                } catch (Throwable ignored) {
                    return "";
                }
            }

            String segmentText(Object segment) throws Exception {
                if (segment == null) {
                    return null;
                }
                long address = ((Number) n.address.invoke(segment))
                    .longValue();
                if (address == 0) {
                    return null;
                }
                Object wide = n.reinterpret.invoke(segment,
                    Long.MAX_VALUE);
                return (String) n.getString.invoke(wide, 0L);
            }

            void exec(String sql) {
                try {
                    int rc = ((Integer) n.exec.invokeWithArguments(
                        db, n.allocateFrom.invoke(n.arena, sql),
                        n.nullSegment, n.nullSegment,
                        n.nullSegment)).intValue();
                    if (rc != 0) {
                        throw new SabaError(
                            "store への書き込みに失敗しました。（"
                            + path + "）" + errorMessage());
                    }
                } catch (SabaError e) {
                    throw e;
                } catch (Throwable e) {
                    throw new SabaError(
                        "store への書き込みに失敗しました。（"
                        + path + "）");
                }
            }

            List<List<String>> query(String sql, int columns,
                    String... binds) {
                Object stmt = null;
                try {
                    Object out = n.allocate.invoke(n.arena, 8L);
                    int rc = ((Integer) n.prepare
                        .invokeWithArguments(db,
                            n.allocateFrom.invoke(n.arena, sql),
                            Integer.valueOf(-1), out,
                            n.nullSegment)).intValue();
                    stmt = n.getAddress.invoke(out,
                        valueAddressLayout(), 0L);
                    if (rc != 0) {
                        throw new SabaError(
                            "store の読み取りに失敗しました。（"
                            + path + "）" + errorMessage());
                    }
                    for (int i = 0; i < binds.length; i++) {
                        rc = ((Integer) n.bindText
                            .invokeWithArguments(stmt,
                                Integer.valueOf(i + 1),
                                n.allocateFrom.invoke(
                                    n.arena, binds[i]),
                                Integer.valueOf(-1),
                                n.transientSegment)).intValue();
                        if (rc != 0) {
                            throw new SabaError(
                                "store への書き込みに失敗しました。（"
                                + path + "）" + errorMessage());
                        }
                    }
                    List<List<String>> rows =
                        new ArrayList<List<String>>();
                    while (true) {
                        rc = ((Integer) n.step
                            .invokeWithArguments(stmt)).intValue();
                        if (rc == 101) {
                            break;
                        }
                        if (rc != 100) {
                            throw new SabaError(
                                "store の読み取りに失敗しました。（"
                                + path + "）" + errorMessage());
                        }
                        List<String> row = new ArrayList<String>();
                        for (int i = 0; i < columns; i++) {
                            Object segment = n.columnText
                                .invokeWithArguments(stmt,
                                    Integer.valueOf(i));
                            row.add(segmentText(segment));
                        }
                        rows.add(row);
                    }
                    return rows;
                } catch (SabaError e) {
                    throw e;
                } catch (Throwable e) {
                    throw new SabaError(
                        "store の読み取りに失敗しました。（"
                        + path + "）");
                } finally {
                    if (stmt != null) {
                        try {
                            n.finalizeStmt.invokeWithArguments(stmt);
                        } catch (Throwable ignored) {
                            // 💡 終了処理の失敗は元の結果を優先する
                        }
                    }
                }
            }

            void execute(String sql, String... binds) {
                query(sql, 0, binds);
            }

            @Override
            public void close() {
                if (db != null) {
                    try {
                        n.close.invokeWithArguments(db);
                    } catch (Throwable ignored) {
                        // 💡 閉じられなくても処理を続ける
                    }
                    db = null;
                }
                chmod600(path);
            }
        }

        private static void chmod600(String path) {
            for (String suffix : Arrays.asList("", "-wal", "-shm")) {
                try {
                    Files.setPosixFilePermissions(
                        Paths.get(path + suffix), EnumSet.of(
                            PosixFilePermission.OWNER_READ,
                            PosixFilePermission.OWNER_WRITE));
                } catch (Exception ignored) {
                    // 💡 POSIX権限が使えない環境では保存を優先する
                }
            }
        }

        private static void createTables(Connection conn) {
            conn.exec("PRAGMA journal_mode=WAL");
            conn.exec("PRAGMA busy_timeout=5000");
            conn.exec("BEGIN IMMEDIATE");
            try {
                conn.exec("CREATE TABLE IF NOT EXISTS "
                    + "sabalang_store (scope TEXT NOT NULL, "
                    + "scope_id TEXT NOT NULL, field TEXT NOT NULL, "
                    + "value TEXT NOT NULL, updated_at TEXT NOT NULL "
                    + "DEFAULT CURRENT_TIMESTAMP, "
                    + "PRIMARY KEY (scope, scope_id, field))");
                conn.exec("CREATE TABLE IF NOT EXISTS "
                    + "sabalang_history (id INTEGER PRIMARY KEY "
                    + "AUTOINCREMENT, name TEXT NOT NULL, "
                    + "guild_id TEXT NOT NULL, "
                    + "member_id TEXT NOT NULL, data TEXT NOT NULL, "
                    + "created_at TEXT NOT NULL "
                    + "DEFAULT CURRENT_TIMESTAMP)");
                conn.exec("CREATE TABLE IF NOT EXISTS "
                    + "sabalang_reminders (id INTEGER PRIMARY KEY "
                    + "AUTOINCREMENT, name TEXT NOT NULL, "
                    + "due_at REAL NOT NULL, "
                    + "guild_id TEXT NOT NULL DEFAULT '', "
                    + "channel_id TEXT NOT NULL DEFAULT '', "
                    + "member_id TEXT NOT NULL DEFAULT '', "
                    + "guild_name TEXT NOT NULL DEFAULT '', "
                    + "channel_name TEXT NOT NULL DEFAULT '', "
                    + "member_name TEXT NOT NULL DEFAULT '', "
                    + "payload TEXT NOT NULL DEFAULT '{}', "
                    + "status TEXT NOT NULL DEFAULT 'pending', "
                    + "created_at TEXT NOT NULL "
                    + "DEFAULT CURRENT_TIMESTAMP)");
                conn.exec("CREATE TABLE IF NOT EXISTS "
                    + "sabalang_shared_schema (scope TEXT NOT NULL, "
                    + "field TEXT NOT NULL, type_name TEXT NOT NULL, "
                    + "default_value TEXT NOT NULL, "
                    + "PRIMARY KEY (scope, field))");
                ensureColumns(conn);
                conn.exec("CREATE INDEX IF NOT EXISTS "
                    + "sabalang_history_lookup ON sabalang_history "
                    + "(name, guild_id, member_id, id)");
                conn.exec("CREATE INDEX IF NOT EXISTS "
                    + "sabalang_reminders_due ON sabalang_reminders "
                    + "(status, due_at, id)");
                conn.exec("COMMIT");
            } catch (RuntimeException e) {
                try {
                    conn.exec("ROLLBACK");
                } catch (RuntimeException ignored) {
                    // 💡 元のエラーを優先する
                }
                throw e;
            }
            chmod600(conn.path);
        }

        private static void ensureColumns(Connection conn) {
            Map<String, Map<String, String>> wanted =
                new LinkedHashMap<String, Map<String, String>>();
            Map<String, String> store =
                new LinkedHashMap<String, String>();
            store.put("updated_at", "TEXT NOT NULL DEFAULT ''");
            wanted.put("sabalang_store", store);
            Map<String, String> history =
                new LinkedHashMap<String, String>();
            history.put("created_at", "TEXT NOT NULL DEFAULT ''");
            wanted.put("sabalang_history", history);
            Map<String, String> reminders =
                new LinkedHashMap<String, String>();
            reminders.put("guild_id", "TEXT NOT NULL DEFAULT ''");
            reminders.put("channel_id", "TEXT NOT NULL DEFAULT ''");
            reminders.put("member_id", "TEXT NOT NULL DEFAULT ''");
            reminders.put("guild_name", "TEXT NOT NULL DEFAULT ''");
            reminders.put("channel_name",
                "TEXT NOT NULL DEFAULT ''");
            reminders.put("member_name", "TEXT NOT NULL DEFAULT ''");
            reminders.put("payload",
                "TEXT NOT NULL DEFAULT '{}'");
            reminders.put("status",
                "TEXT NOT NULL DEFAULT 'pending'");
            reminders.put("created_at", "TEXT NOT NULL DEFAULT ''");
            wanted.put("sabalang_reminders", reminders);
            for (Map.Entry<String, Map<String, String>> table
                    : wanted.entrySet()) {
                Set<String> existing = new LinkedHashSet<String>();
                for (List<String> row : conn.query(
                        "PRAGMA table_info(" + table.getKey() + ")",
                        2)) {
                    if (row.size() > 1) {
                        existing.add(row.get(1));
                    }
                }
                for (Map.Entry<String, String> column
                        : table.getValue().entrySet()) {
                    if (!existing.contains(column.getKey())) {
                        conn.exec("ALTER TABLE " + table.getKey()
                            + " ADD COLUMN " + column.getKey()
                            + " " + column.getValue());
                    }
                }
            }
        }

        private static boolean isLocked(SabaError e) {
            String message = e.getMessage().toLowerCase(
                java.util.Locale.ROOT);
            return message.contains("locked")
                || message.contains("busy");
        }

        private static void sleepRetry(long millis) {
            try {
                Thread.sleep(millis);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
                throw new SabaError(
                    "store の保存を中断しました。");
            }
        }

        static Map<String, Object> load(SabaVm vm, String path) {
            long delay = 20;
            for (int attempt = 0; attempt < 12; attempt++) {
                try {
                    return loadOnce(vm, path);
                } catch (SabaError e) {
                    if (!isLocked(e) || attempt == 11) {
                        throw e;
                    }
                    sleepRetry(delay);
                    delay = Math.min(delay * 2, 500);
                }
            }
            throw new SabaError("store の読み取りに失敗しました。");
        }

        private static Map<String, Object> loadOnce(SabaVm vm,
                String path) {
            Map<String, Object> data =
                new LinkedHashMap<String, Object>();
            Connection conn = new Connection(path);
            try {
                createTables(conn);
                for (Object declValue : list(vm.ir, "stores")) {
                    Map<String, Object> decl = obj(declValue);
                    if (decl == null) {
                        continue;
                    }
                    String scope = str(decl, "scope");
                    for (Object fieldValue
                            : list(decl, "fields")) {
                        Map<String, Object> field = obj(fieldValue);
                        if (field == null) {
                            continue;
                        }
                        String fieldName = str(field, "name");
                        for (List<String> row : conn.query(
                                "SELECT scope_id, value FROM "
                                + "sabalang_store WHERE scope=? "
                                + "AND field=?", 2, scope,
                                fieldName)) {
                            String key = "global".equals(scope)
                                ? "global" : scope + ":" + row.get(0);
                            Map<String, Object> bucket =
                                obj(data.get(key));
                            if (bucket == null) {
                                bucket =
                                    new LinkedHashMap<String, Object>();
                                data.put(key, bucket);
                            }
                            try {
                                bucket.put(fieldName,
                                    Json.parse(row.get(1)));
                            } catch (RuntimeException e) {
                                throw new SabaError(
                                    "store の保存内容が壊れています。（"
                                    + scope + "." + fieldName + "）");
                            }
                        }
                    }
                }
                Map<String, Object> overrides =
                    new LinkedHashMap<String, Object>();
                for (String envName
                        : vm.botStringList("env_override")) {
                    List<List<String>> rows = conn.query(
                        "SELECT value FROM sabalang_store "
                        + "WHERE scope=? AND scope_id=? AND field=?",
                        1, "env_override", envName, "state");
                    Object raw = null;
                    if (!rows.isEmpty()) {
                        try {
                            raw = Json.parse(rows.get(0).get(0));
                        } catch (RuntimeException e) {
                            throw new SabaError("環境変数 " + envName
                                + " の上書き状態が壊れています。"
                                + "共有storeの内容を確認してください"
                                + "（値は表示しません）。");
                        }
                    }
                    overrides.put(envName,
                        vm.normalizeEnvOverride(raw, envName, 1));
                }
                if (!overrides.isEmpty()) {
                    data.put("__env_override__", overrides);
                }
                Map<String, Object> histories =
                    new LinkedHashMap<String, Object>();
                for (Object historyValue
                        : list(vm.ir, "histories")) {
                    Map<String, Object> decl = obj(historyValue);
                    if (decl == null) {
                        continue;
                    }
                    String name = str(decl, "name");
                    List<Object> entries = new ArrayList<Object>();
                    for (List<String> row : conn.query(
                            "SELECT guild_id, member_id, data FROM "
                            + "sabalang_history WHERE name=? "
                            + "ORDER BY id", 3, name)) {
                        Map<String, Object> entry =
                            new LinkedHashMap<String, Object>();
                        entry.put("member_id", row.get(1));
                        entry.put("guild_id", row.get(0));
                        try {
                            entry.put("record",
                                Json.parse(row.get(2)));
                        } catch (RuntimeException e) {
                            throw new SabaError("履歴 " + name
                                + " の保存内容が壊れています。");
                        }
                        entries.add(entry);
                    }
                    histories.put(name, entries);
                }
                if (!histories.isEmpty()) {
                    data.put("__histories__", histories);
                }
                return data;
            } finally {
                conn.close();
            }
        }

        static void save(SabaVm vm, String path,
                Map<String, Object> data, boolean shared) {
            long delay = 20;
            for (int attempt = 0; attempt < 12; attempt++) {
                try {
                    saveOnce(vm, path, data, shared);
                    return;
                } catch (SabaError e) {
                    if (!isLocked(e) || attempt == 11) {
                        throw e;
                    }
                    sleepRetry(delay);
                    delay = Math.min(delay * 2, 500);
                }
            }
        }

        private static void upsert(Connection conn, String scope,
                String scopeId, String field, Object value) {
            conn.execute("INSERT INTO sabalang_store "
                + "(scope, scope_id, field, value) VALUES (?, ?, ?, ?) "
                + "ON CONFLICT(scope, scope_id, field) "
                + "DO UPDATE SET value=excluded.value, "
                + "updated_at=CURRENT_TIMESTAMP",
                scope, scopeId, field, Json.write(value));
        }

        private static void registerSharedSchema(SabaVm vm,
                Connection conn) {
            for (Object historyValue : list(vm.ir, "histories")) {
                Map<String, Object> decl = obj(historyValue);
                if (decl == null
                        || !Boolean.TRUE.equals(decl.get("shared"))) {
                    continue;
                }
                String name = str(decl, "name");
                List<List<String>> rows = conn.query(
                    "SELECT type_name, default_value FROM "
                    + "sabalang_shared_schema WHERE scope=? "
                    + "AND field=?", 2, "history", name);
                if (rows.isEmpty()) {
                    conn.execute("INSERT INTO "
                        + "sabalang_shared_schema "
                        + "(scope, field, type_name, default_value) "
                        + "VALUES (?, ?, ?, ?)", "history", name,
                        "history", Json.write(decl.get("limit")));
                } else {
                    Object registered;
                    try {
                        registered = Json.parse(rows.get(0).get(1));
                    } catch (RuntimeException e) {
                        throw new SabaError(
                            "共有履歴の登録済み定義が壊れています。（"
                            + name + "）");
                    }
                    if (!"history".equals(rows.get(0).get(0))
                            || !deepEqual(registered,
                                decl.get("limit"))) {
                        throw new SabaError("共有履歴 " + name
                            + " の limit が、共有先に登録済みの"
                            + "定義と合いません（登録済み: limit "
                            + toText(registered) + " / このBot: limit "
                            + toText(decl.get("limit")) + "）。"
                            + "共有するBot同士で limit を"
                            + "そろえてください。");
                    }
                }
            }
            for (Object declValue : list(vm.ir, "stores")) {
                Map<String, Object> decl = obj(declValue);
                if (decl == null) {
                    continue;
                }
                String scope = str(decl, "scope");
                for (Object fieldValue : list(decl, "fields")) {
                    Map<String, Object> field = obj(fieldValue);
                    if (field == null || !Boolean.TRUE.equals(
                            field.get("shared"))) {
                        continue;
                    }
                    String fieldName = str(field, "name");
                    List<List<String>> rows = conn.query(
                        "SELECT type_name, default_value FROM "
                        + "sabalang_shared_schema WHERE scope=? "
                        + "AND field=?", 2, scope, fieldName);
                    if (rows.isEmpty()) {
                        conn.execute("INSERT INTO "
                            + "sabalang_shared_schema "
                            + "(scope, field, type_name, "
                            + "default_value) VALUES (?, ?, ?, ?)",
                            scope, fieldName,
                            str(field, "type_name"),
                            Json.write(field.get("default")));
                    } else {
                        Object registered;
                        try {
                            registered = Json.parse(rows.get(0).get(1));
                        } catch (RuntimeException e) {
                            throw new SabaError(
                                "共有storeの登録済み定義が"
                                + "壊れています。（" + scope + "."
                                + fieldName + "）");
                        }
                        if (!str(field, "type_name").equals(
                                rows.get(0).get(0))
                                || !deepEqual(registered,
                                    field.get("default"))) {
                            throw new SabaError("共有store " + scope
                                + "." + fieldName
                                + " の定義が、共有先に登録済みの"
                                + "定義と合いません（登録済み: "
                                + rows.get(0).get(0) + " default "
                                + Json.write(registered)
                                + " / このBot: "
                                + str(field, "type_name")
                                + " default "
                                + Json.write(field.get("default"))
                                + "）。共有するBot同士で型と "
                                + "default をそろえてください。");
                        }
                    }
                }
            }
        }

        private static void saveOnce(SabaVm vm, String path,
                Map<String, Object> data, boolean shared) {
            Connection conn = new Connection(path);
            try {
                createTables(conn);
                conn.exec("BEGIN IMMEDIATE");
                try {
                    if (shared) {
                        registerSharedSchema(vm, conn);
                    }
                    for (Object declValue : list(vm.ir, "stores")) {
                        Map<String, Object> decl = obj(declValue);
                        if (decl == null) {
                            continue;
                        }
                        String scope = str(decl, "scope");
                        for (Object fieldValue
                                : list(decl, "fields")) {
                            Map<String, Object> field =
                                obj(fieldValue);
                            if (field == null
                                    || Boolean.TRUE.equals(
                                        field.get("shared"))
                                        != shared) {
                                continue;
                            }
                            String fieldName = str(field, "name");
                            String prefix = scope + ":";
                            for (Map.Entry<String, Object> e
                                    : data.entrySet()) {
                                Map<String, Object> bucket =
                                    obj(e.getValue());
                                if (bucket == null) {
                                    continue;
                                }
                                String scopeId;
                                if ("global".equals(scope)) {
                                    if (!"global".equals(e.getKey())) {
                                        continue;
                                    }
                                    scopeId = "global";
                                } else if (e.getKey()
                                        .startsWith(prefix)) {
                                    scopeId = e.getKey().substring(
                                        prefix.length());
                                } else {
                                    continue;
                                }
                                if (bucket.containsKey(fieldName)) {
                                    upsert(conn, scope, scopeId,
                                        fieldName,
                                        bucket.get(fieldName));
                                }
                            }
                        }
                    }
                    if (shared) {
                        Map<String, Object> overrides =
                            obj(data.get("__env_override__"));
                        if (overrides != null) {
                            for (Map.Entry<String, Object> e
                                    : overrides.entrySet()) {
                                Map<String, Object> state =
                                    vm.normalizeEnvOverride(
                                        e.getValue(), e.getKey(), 1);
                                upsert(conn, "env_override",
                                    e.getKey(), "state", state);
                            }
                        }
                    }
                    Map<String, Object> histories =
                        obj(data.get("__histories__"));
                    for (Object historyValue
                            : list(vm.ir, "histories")) {
                        Map<String, Object> decl = obj(historyValue);
                        if (decl == null
                                || Boolean.TRUE.equals(
                                    decl.get("shared")) != shared) {
                            continue;
                        }
                        String name = str(decl, "name");
                        conn.execute("DELETE FROM sabalang_history "
                            + "WHERE name=?", name);
                        List<Object> entries = histories == null
                            ? new ArrayList<Object>()
                            : list(histories, name);
                        for (Object entryValue : entries) {
                            Map<String, Object> entry =
                                obj(entryValue);
                            if (entry == null) {
                                continue;
                            }
                            conn.execute("INSERT INTO "
                                + "sabalang_history "
                                + "(name, guild_id, member_id, data, "
                                + "created_at) VALUES "
                                + "(?, ?, ?, ?, ?)", name,
                                toText(entry.get("guild_id")),
                                toText(entry.get("member_id")),
                                Json.write(entry.get("record")),
                                Instant.now().toString());
                        }
                    }
                    conn.exec("COMMIT");
                } catch (RuntimeException e) {
                    try {
                        conn.exec("ROLLBACK");
                    } catch (RuntimeException ignored) {
                        // 💡 元のエラーを優先する
                    }
                    throw e;
                }
            } finally {
                conn.close();
            }
        }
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
            // 💡 エスケープが無い文字列は切り出しだけで済ませる
            int start = pos + 1;
            int end = text.indexOf('"', start);
            if (end >= 0) {
                boolean escaped = false;
                for (int i = start; i < end; i++) {
                    if (text.charAt(i) == '\\') {
                        escaped = true;
                        break;
                    }
                }
                if (!escaped) {
                    pos = end + 1;
                    return text.substring(start, end);
                }
            }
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
                } else {
                    b.append(canonicalNumberText(d));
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
                } else if (c < 0x20
                        || (Character.isHighSurrogate(c)
                            && (i + 1 >= s.length()
                                || !Character.isLowSurrogate(
                                    s.charAt(i + 1))))
                        || (Character.isLowSurrogate(c)
                            && (i == 0
                                || !Character.isHighSurrogate(
                                    s.charAt(i - 1))))) {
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
    static class DiscordRuntime implements WebSocket.Listener, Host {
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
        // 💡 heartbeat用連番。受信した時点で進める
        private volatile Long receivedSequence;
        // 💡 resume用連番。イベント処理を終えた時点でだけ進める
        // 💡 （受信しただけの分まで進めると、切断時にキューへ
        // 💡 残った未処理イベントが再送されず失われる）
        private volatile Long processedSequence;
        // 💡 Gatewayの世代とセッション状態の直列化用
        private final Object gatewayLock = new Object();
        // 💡 接続の世代。切断のたびに進め、旧接続のキュー残りを
        // 💡 破棄してresumeの再送に任せる（二重処理を避けるため）
        private long gatewayGeneration;
        // 💡 セッションの世代。無効化のたびに進め、処理中の旧
        // 💡 セッション分で連番やセッションを復活させない
        private long sessionEpoch;
        // 💡 この接続でイベントを受け付けているか（再接続指示や
        // 💡 無効セッションの後は受け付けず、再送に任せる）
        private boolean gatewayAccepting;
        // 💡 処理中のGatewayイベントの完了待ち（再接続はこれを
        // 💡 待ってからresume地点を決め、二重処理を避ける）
        private volatile java.util.concurrent.CountDownLatch
            gatewayInFlightDone;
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
        // 💡 IR v5: 文脈拡充とGatewayイベント用のキャッシュ
        private final Map<String, Map<String, Object>> guildCache =
            new ConcurrentHashMap<String, Map<String, Object>>();
        private final Map<String, Map<String, Object>> channelCache =
            new ConcurrentHashMap<String, Map<String, Object>>();
        private final Map<String, Map<String, Object>> memberCache =
            new ConcurrentHashMap<String, Map<String, Object>>();
        private final Map<String, Map<String, Object>> messageCache =
            new ConcurrentHashMap<String, Map<String, Object>>();
        private final Set<String> readyGuildIds =
            ConcurrentHashMap.newKeySet();
        private volatile boolean readyReceived;
        private EventContext currentHolder;
        private InteractionState currentState;
        private ActorContext currentActor;

        DiscordRuntime(SabaVm vm, String token) {
            this.vm = vm;
            this.token = token;
            // 💡 実接続ではホスト境界と実環境をVMへ渡す
            vm.host = this;
            vm.environ = new LinkedHashMap<String, String>(
                System.getenv());
            vm.validateSharedStore();
            // 💡 制限なしコマンドの高速経路用に起動時へ事前計算する
            for (String key : Arrays.asList("commands",
                    "context_menus", "prefix_commands", "handlers",
                    "schedules", "reminders")) {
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

        // 📌 添付ファイルとmultipart送信
        private static class AttachmentFile {
            String filename;
            byte[] bytes;
            String contentType;
            String description;
        }

        private static String fileExtension(String filename) {
            int dot = filename == null ? -1
                : filename.lastIndexOf('.');
            return dot < 0 ? "" : filename.substring(dot + 1)
                .toLowerCase(java.util.Locale.ROOT);
        }

        private static String contentTypeFor(String filename) {
            String ext = fileExtension(filename);
            Map<String, String> types =
                new LinkedHashMap<String, String>();
            types.put("png", "image/png");
            types.put("jpg", "image/jpeg");
            types.put("jpeg", "image/jpeg");
            types.put("gif", "image/gif");
            types.put("webp", "image/webp");
            types.put("bmp", "image/bmp");
            types.put("mp4", "video/mp4");
            types.put("webm", "video/webm");
            types.put("mov", "video/quicktime");
            types.put("m4v", "video/x-m4v");
            types.put("mp3", "audio/mpeg");
            types.put("wav", "audio/wav");
            types.put("ogg", "audio/ogg");
            types.put("opus", "audio/opus");
            types.put("m4a", "audio/mp4");
            types.put("flac", "audio/flac");
            types.put("pdf", "application/pdf");
            types.put("txt", "text/plain");
            types.put("md", "text/markdown");
            types.put("csv", "text/csv");
            types.put("json", "application/json");
            types.put("zip", "application/zip");
            types.put("log", "text/plain");
            String type = types.get(ext);
            return type == null ? "application/octet-stream" : type;
        }

        private static void validateAttachmentExtension(
                String filename, int line) {
            String ext = fileExtension(filename);
            Set<String> denied = new LinkedHashSet<String>(
                Arrays.asList("exe", "dll", "bat", "cmd", "sh",
                    "ps1", "msi", "com", "scr", "jar", "app", "dmg",
                    "vbs", "js", "html", "htm"));
            Set<String> allowed = new LinkedHashSet<String>(
                Arrays.asList("png", "jpg", "jpeg", "gif", "webp",
                    "bmp", "mp4", "webm", "mov", "m4v", "mp3",
                    "wav", "ogg", "opus", "m4a", "flac", "pdf",
                    "txt", "md", "csv", "json", "zip", "log"));
            if (denied.contains(ext) || !allowed.contains(ext)) {
                throw errorAt("添付できるファイル形式ではありません: "
                    + filename, line);
            }
        }

        private Path validateLocalPath(String rawPath,
                int line) {
            if (rawPath == null || rawPath.trim().isEmpty()) {
                throw errorAt(
                    "local_file のパスを指定してください。", line);
            }
            String text = rawPath.trim();
            if (text.contains("://") || text.startsWith("~")
                    || text.matches("^[A-Za-z]:.*")) {
                throw errorAt(
                    "local_file はBotフォルダ内の相対パスだけ"
                    + "使えます。", line);
            }
            Path relative = Paths.get(text);
            if (relative.isAbsolute()) {
                throw errorAt(
                    "local_file はBotフォルダ内の相対パスだけ"
                    + "使えます。", line);
            }
            for (Path part : relative) {
                if ("..".equals(part.toString())) {
                    throw errorAt(
                        "local_file はBotフォルダ内の相対パスだけ"
                        + "使えます。", line);
                }
            }
            Path base = Paths.get(vm.baseDir == null
                || vm.baseDir.isEmpty() ? "" : vm.baseDir)
                .toAbsolutePath().normalize();
            Path resolved = base.resolve(relative).normalize();
            if (!resolved.startsWith(base)) {
                throw errorAt(
                    "local_file はBotフォルダ内の相対パスだけ"
                    + "使えます。", line);
            }
            return resolved;
        }

        private Map<String, Object> localFileDescriptor(
                String rawPath, boolean spoiler, int line) {
            Path resolved = validateLocalPath(rawPath, line);
            String filename = resolved.getFileName() == null
                ? "file" : resolved.getFileName().toString();
            validateAttachmentExtension(filename, line);
            if (!Files.isRegularFile(resolved)) {
                throw errorAt("添付ファイルがありません: "
                    + rawPath, line);
            }
            long size;
            try {
                size = Files.size(resolved);
            } catch (IOException e) {
                throw errorAt("添付ファイルを読めません: "
                    + rawPath, line);
            }
            if (size > 25000000L) {
                throw errorAt(
                    "添付ファイルは25000000バイトまでです。", line);
            }
            String shown = spoiler
                    && !filename.startsWith("SPOILER_")
                ? "SPOILER_" + filename : filename;
            Map<String, Object> descriptor =
                new LinkedHashMap<String, Object>();
            descriptor.put("id", "local-file");
            descriptor.put("name", shown);
            descriptor.put("filename", shown);
            descriptor.put("path", rawPath.trim());
            descriptor.put("url", rawPath.trim());
            descriptor.put("size", Double.valueOf(size));
            descriptor.put("content_type", contentTypeFor(filename));
            descriptor.put("spoiler", Boolean.valueOf(spoiler));
            return descriptor;
        }

        private AttachmentFile resolveAttachment(Object descriptor,
                int line) {
            Map<String, Object> map = obj(descriptor);
            String path = map == null ? toText(descriptor)
                : !str(map, "local_path").isEmpty()
                    ? str(map, "local_path") : str(map, "path");
            String url = map == null ? "" : str(map, "url");
            String filename = map == null ? ""
                : !str(map, "filename").isEmpty()
                    ? str(map, "filename") : str(map, "name");
            boolean spoiler = map != null
                && Boolean.TRUE.equals(map.get("spoiler"));
            AttachmentFile file = new AttachmentFile();
            file.description = map == null ? ""
                : str(map, "description");
            if (!path.isEmpty()) {
                Path resolved = validateLocalPath(path, line);
                String baseName = resolved.getFileName() == null
                    ? "file" : resolved.getFileName().toString();
                validateAttachmentExtension(baseName, line);
                if (!Files.isRegularFile(resolved)) {
                    throw errorAt("添付ファイルがありません: "
                        + path, line);
                }
                try {
                    if (Files.size(resolved) > 25000000L) {
                        throw errorAt(
                            "添付ファイルは25000000バイトまでです。",
                            line);
                    }
                    file.bytes = Files.readAllBytes(resolved);
                } catch (IOException e) {
                    throw errorAt("添付ファイルを読めません: "
                        + path, line);
                }
                file.filename = filename.isEmpty()
                    ? baseName : Paths.get(filename).getFileName()
                        .toString();
            } else if (url.startsWith("https://")
                    || url.startsWith("http://")) {
                URI uri;
                try {
                    uri = URI.create(url);
                } catch (RuntimeException e) {
                    throw errorAt(
                        "添付ファイルのURLが正しくありません。", line);
                }
                String host = uri.getHost() == null ? ""
                    : uri.getHost().toLowerCase(
                        java.util.Locale.ROOT);
                if (!"cdn.discordapp.com".equals(host)
                        && !"media.discordapp.net".equals(host)) {
                    throw errorAt(
                        "添付ファイルの再アップロードはDiscord CDNの"
                        + "URLだけ使えます。", line);
                }
                if (filename.isEmpty()) {
                    String uriPath = uri.getPath() == null
                        ? "" : uri.getPath();
                    filename = uriPath.contains("/")
                        ? uriPath.substring(
                            uriPath.lastIndexOf('/') + 1)
                        : uriPath;
                    if (filename.isEmpty()) {
                        filename = "file.txt";
                    }
                }
                file.filename = Paths.get(filename).getFileName()
                    .toString();
                validateAttachmentExtension(file.filename, line);
                try {
                    HttpRequest request = HttpRequest.newBuilder()
                        .uri(uri).timeout(Duration.ofSeconds(30))
                        .GET().build();
                    HttpResponse<byte[]> response = http.send(
                        request,
                        HttpResponse.BodyHandlers.ofByteArray());
                    if (response.statusCode() < 200
                            || response.statusCode() >= 300) {
                        throw errorAt(
                            "添付ファイルを取得できませんでした（HTTP "
                            + response.statusCode() + "）。", line);
                    }
                    file.bytes = response.body();
                } catch (IOException e) {
                    throw errorAt(
                        "添付ファイルを取得できませんでした。", line);
                } catch (InterruptedException e) {
                    Thread.currentThread().interrupt();
                    throw errorAt(
                        "添付ファイルの取得を中断しました。", line);
                }
                if (file.bytes.length > 25000000) {
                    throw errorAt(
                        "添付ファイルは25000000バイトまでです。",
                        line);
                }
            } else {
                throw errorAt(
                    "添付ファイルの場所を確認できませんでした。"
                    + "local_file で指定してください。", line);
            }
            if (spoiler && !file.filename.startsWith("SPOILER_")) {
                file.filename = "SPOILER_" + file.filename;
            }
            String declaredType = map == null ? ""
                : str(map, "content_type");
            file.contentType = declaredType.isEmpty()
                ? contentTypeFor(file.filename) : declaredType;
            return file;
        }

        private List<AttachmentFile> attachmentFiles(
                Map<String, Object> action) {
            List<AttachmentFile> files =
                new ArrayList<AttachmentFile>();
            Map<String, Object> payload = obj(action.get("payload"));
            for (Object descriptor : list(payload, "attachments")) {
                files.add(resolveAttachment(descriptor, 1));
            }
            return files;
        }

        private Object restMultipart(String method, String path,
                Map<String, Object> data,
                List<AttachmentFile> files) {
            String boundary = "sabalang-"
                + java.util.UUID.randomUUID().toString();
            ByteArrayOutputStream body = new ByteArrayOutputStream();
            try {
                body.write(("--" + boundary + "\r\n"
                    + "Content-Disposition: form-data; "
                    + "name=\"payload_json\"\r\n"
                    + "Content-Type: application/json\r\n\r\n")
                    .getBytes(StandardCharsets.UTF_8));
                body.write(Json.write(data)
                    .getBytes(StandardCharsets.UTF_8));
                for (int i = 0; i < files.size(); i++) {
                    AttachmentFile file = files.get(i);
                    String safeName = file.filename
                        .replace("\\", "_").replace("\"", "_")
                        .replace("\r", "_").replace("\n", "_");
                    body.write(("\r\n--" + boundary + "\r\n"
                        + "Content-Disposition: form-data; "
                        + "name=\"files[" + i + "]\"; filename=\""
                        + safeName + "\"\r\n"
                        + "Content-Type: " + file.contentType
                        + "\r\n\r\n").getBytes(
                            StandardCharsets.UTF_8));
                    body.write(file.bytes);
                }
                body.write(("\r\n--" + boundary + "--\r\n")
                    .getBytes(StandardCharsets.UTF_8));
            } catch (IOException e) {
                throw new SabaError(
                    "添付ファイルの送信内容を組み立てられませんでした。");
            }
            byte[] bytes = body.toByteArray();
            for (int attempt = 0; attempt < 4; attempt++) {
                HttpRequest request = HttpRequest.newBuilder()
                    .uri(URI.create(API_BASE + path))
                    .timeout(Duration.ofSeconds(60))
                    .header("Authorization", "Bot " + token)
                    .header("User-Agent",
                        "DiscordBot (sabalang-java, 1.0)")
                    .header("Content-Type",
                        "multipart/form-data; boundary=" + boundary)
                    .method(method, HttpRequest.BodyPublishers
                        .ofByteArray(bytes))
                    .build();
                HttpResponse<String> response;
                try {
                    response = http.send(request,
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
                    try {
                        Map<String, Object> parsed =
                            obj(Json.parse(text));
                        if (parsed != null
                                && parsed.get("retry_after") != null) {
                            waitSeconds = asFloat(
                                parsed.get("retry_after"));
                        }
                    } catch (RuntimeException ignored) {
                        // 💡 読めない場合は既定の待ち時間を使う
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
                        Map<String, Object> parsed =
                            obj(Json.parse(text));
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
                return Json.parse(text);
            }
            throw new SabaError("Discord APIのレート制限が続いています。"
                + "少し待ってから再実行してください。");
        }

        private Object restMessage(String method, String path,
                Map<String, Object> data,
                Map<String, Object> action) {
            List<AttachmentFile> files = attachmentFiles(action);
            if (files.isEmpty()) {
                return rest(method, path, data);
            }
            List<Object> metadata = new ArrayList<Object>();
            for (int i = 0; i < files.size(); i++) {
                Map<String, Object> item =
                    new LinkedHashMap<String, Object>();
                item.put("id", Double.valueOf(i));
                item.put("filename", files.get(i).filename);
                if (!files.get(i).description.isEmpty()) {
                    item.put("description",
                        files.get(i).description);
                }
                metadata.add(item);
            }
            data.put("attachments", metadata);
            return restMultipart(method, path, data, files);
        }

        private Object restMessageQuiet(String method, String path,
                Map<String, Object> data,
                Map<String, Object> action) {
            try {
                return restMessage(method, path, data, action);
            } catch (SabaError e) {
                logError("エラー: " + e.getMessage());
                return null;
            }
        }

        private Map<String, Object> presencePayload(String status,
                String activity, String text, String url) {
            if ((status == null || status.isEmpty())
                    && (text == null || text.isEmpty())) {
                return null;
            }
            Map<String, Object> presence =
                new LinkedHashMap<String, Object>();
            presence.put("status", status == null
                || status.isEmpty() ? "online" : status);
            presence.put("since", null);
            presence.put("afk", Boolean.FALSE);
            List<Object> activities = new ArrayList<Object>();
            if (text != null && !text.isEmpty()) {
                Map<String, Object> item =
                    new LinkedHashMap<String, Object>();
                item.put("name", text);
                item.put("type", Double.valueOf(
                    "streaming".equals(activity) ? 1
                    : "listening".equals(activity) ? 2
                    : "watching".equals(activity) ? 3
                    : "custom".equals(activity) ? 4
                    : "competing".equals(activity) ? 5 : 0));
                if (url != null && !url.isEmpty()) {
                    item.put("url", url);
                }
                activities.add(item);
            }
            presence.put("activities", activities);
            return presence;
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
            if (resume && canResume(sessionId, processedSequence)
                    && resumeUrl != null && isDiscordHost(resumeUrl)) {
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
                    scheduleReconnect(canResume(sessionId,
                        processedSequence));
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
            // 💡 処理中のイベントが終わるまで再接続を待つ。終わる前に
            // 💡 resumeすると、その分が再送されて二重処理になるため
            java.util.concurrent.CountDownLatch inFlight =
                gatewayInFlightDone;
            scheduler.schedule(() -> {
                if (inFlight != null) {
                    try {
                        inFlight.await(60, TimeUnit.SECONDS);
                    } catch (InterruptedException e) {
                        Thread.currentThread().interrupt();
                    }
                }
                // 💡 待ちの間にREADY処理が終わって新しいセッションが
                // 💡 確定している場合もresumeできるよう、ここで決める
                connect(resume || canResume(sessionId,
                    processedSequence));
            }, delay, TimeUnit.SECONDS);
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
            Map<String, Object> presence = presencePayload(
                str(vm.bot(), "presence_status"),
                str(vm.bot(), "presence_activity"),
                str(vm.bot(), "presence_text"), null);
            if (presence != null) {
                data.put("presence", presence);
            }
            sendGateway(gatewayPayload(2, data));
        }

        // 💡 resumeは処理済み連番から（未処理分は再送してもらう）
        private void resumeSession(String resumeSessionId,
                Long resumeSequence) {
            Map<String, Object> data = new LinkedHashMap<String, Object>();
            data.put("token", token);
            data.put("session_id", resumeSessionId);
            data.put("seq", resumeSequence == null
                ? null : Double.valueOf(resumeSequence.longValue()));
            sendGateway(gatewayPayload(6, data));
        }

        // 💡 heartbeatは受信済み連番を使う（resume用とは別物）
        private void sendHeartbeat() {
            heartbeatSentAt = System.currentTimeMillis();
            heartbeatAcked = false;
            Long current = receivedSequence;
            sendGateway(gatewayPayload(1, current == null
                ? null : Double.valueOf(current.longValue())));
        }

        // 💡 処理済み連番を進める（処理を終えた分だけ渡す。後退は
        // 💡 させない。再送の重なりでresume地点を戻さないため）
        static Long advanceProcessedSequence(Long processed,
                Long packetSequence) {
            if (packetSequence == null) {
                return processed;
            }
            if (processed == null
                    || packetSequence.longValue()
                        > processed.longValue()) {
                return packetSequence;
            }
            return processed;
        }

        // 🔐 resumeできない切断コードか（4007: 連番不正、4009: 失効）
        // 💡 この場合はセッションを捨ててidentifyからやり直す
        static boolean sessionInvalidatedByClose(int statusCode) {
            return statusCode == 4007 || statusCode == 4009;
        }

        // 💡 resumeできる状態か（READY処理前はセッションも処理済み
        // 💡 連番も無いので、identifyからやり直す）
        static boolean canResume(String resumeSessionId,
                Long resumeSequence) {
            return resumeSessionId != null && resumeSequence != null;
        }

        // 💡 接続を終わらせる（旧接続のキュー残りは世代で破棄し、
        // 💡 resumeの再送かidentify後の再構築に任せる）
        private void endGatewayConnection(boolean invalidateSession) {
            synchronized (gatewayLock) {
                gatewayAccepting = false;
                gatewayGeneration += 1;
                if (invalidateSession) {
                    sessionEpoch += 1;
                    sessionId = null;
                    resumeUrl = null;
                    receivedSequence = null;
                    processedSequence = null;
                }
            }
        }

        private void startHeartbeat(long intervalMs) {
            stopHeartbeat();
            heartbeatAcked = true;
            heartbeatTask = scheduler.scheduleAtFixedRate(() -> {
                if (!heartbeatAcked) {
                    logError("Discord Gatewayの応答が途切れたため"
                        + "再接続します。");
                    endGatewayConnection(false);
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
            partialText.setLength(0);
            synchronized (gatewayLock) {
                gatewayGeneration += 1;
                gatewayAccepting = true;
            }
            webSocket.request(1);
        }

        @Override
        public CompletionStage<?> onText(WebSocket webSocket,
                CharSequence data, boolean last) {
            if (socket != null && webSocket != socket) {
                return CompletableFuture.completedFuture(null);
            }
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
            endGatewayConnection(
                sessionInvalidatedByClose(statusCode));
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
                logError("Discord Gatewayが切断されました（コード "
                    + statusCode + "）。再接続します。");
                scheduleReconnect(canResume(sessionId,
                    processedSequence));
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
            endGatewayConnection(false);
            if (!shuttingDown) {
                logError("Discord Gatewayでエラーが起きました。"
                    + "再接続します。");
                scheduleReconnect(canResume(sessionId,
                    processedSequence));
            }
        }

        private void handleGateway(Map<String, Object> message) {
            int op = (int) asFloat(message.get("op"));
            Long packetSequence = message.get("s") instanceof Number
                ? Long.valueOf(
                    ((Number) message.get("s")).longValue()) : null;
            Object data = message.get("d");
            if (packetSequence != null) {
                synchronized (gatewayLock) {
                    if (gatewayAccepting) {
                        receivedSequence = packetSequence;
                    }
                }
            }
            if (op == 10) {
                Map<String, Object> hello = obj(data);
                long interval = hello == null ? 41250
                    : (long) asFloat(hello.get("heartbeat_interval"));
                startHeartbeat(Math.max(interval, 1000));
                // 💡 resumeできる時だけ処理済み地点から再開する。
                // 💡 できない時は中途半端なセッションを捨てて
                // 💡 identifyし直し、連番も前セッションと混ぜない
                String resumeId;
                Long resumeSequence;
                synchronized (gatewayLock) {
                    if (canResume(sessionId, processedSequence)) {
                        resumeId = sessionId;
                        resumeSequence = processedSequence;
                        receivedSequence = processedSequence;
                    } else {
                        resumeId = null;
                        resumeSequence = null;
                        sessionId = null;
                        resumeUrl = null;
                        receivedSequence = null;
                        processedSequence = null;
                    }
                }
                if (resumeId != null) {
                    resumeSession(resumeId, resumeSequence);
                } else {
                    identify();
                }
            } else if (op == 11) {
                heartbeatAcked = true;
                pingMs = System.currentTimeMillis() - heartbeatSentAt;
            } else if (op == 1) {
                sendHeartbeat();
            } else if (op == 7) {
                // 💡 再接続指示。キュー残りは破棄してresumeの再送に
                // 💡 任せ、この接続ではもうイベントを受け付けない
                endGatewayConnection(false);
                WebSocket ws = socket;
                if (ws != null) {
                    ws.sendClose(1000, "reconnect")
                        .exceptionally(e -> null);
                }
            } else if (op == 9) {
                // 💡 resume不可ならセッションを捨ててidentifyし直す。
                // 💡 旧セッションのキュー残りは世代で破棄され、
                // 💡 新セッション確立後に処理されることはない
                endGatewayConnection(!Boolean.TRUE.equals(data));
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
                enqueueGateway(event, payload, packetSequence);
            }
            // 💡 resume用連番はここでは進めない。処理完了時
            // 💡 （runGatewayEvent）にだけ進める
        }

        // 💡 イベントを単一スレッドのキューへ積む。切断・再接続指示・
        // 💡 無効セッションの後は積まず、resumeの再送に任せる
        private void enqueueGateway(String event,
                Map<String, Object> payload, Long packetSequence) {
            long generation;
            synchronized (gatewayLock) {
                if (!gatewayAccepting) {
                    return;
                }
                generation = gatewayGeneration;
            }
            events.execute(() -> runGatewayEvent(generation, event,
                payload, packetSequence));
        }

        // 💡 キューから取り出したイベントを処理する。旧接続の残りは
        // 💡 処理せず破棄する（resumeで再送されるため二重処理に
        // 💡 ならない。無効セッション時はidentify後のGUILD_CREATEで
        // 💡 キャッシュを作り直す）
        private void runGatewayEvent(long generation, String event,
                Map<String, Object> payload, Long packetSequence) {
            long epoch;
            java.util.concurrent.CountDownLatch done =
                new java.util.concurrent.CountDownLatch(1);
            synchronized (gatewayLock) {
                if (generation != gatewayGeneration) {
                    return;
                }
                epoch = sessionEpoch;
                gatewayInFlightDone = done;
            }
            try {
                dispatchGateway(event, payload, epoch);
                reconnectAttempts = 0;
                // 💡 処理を終えたこのパケットの分だけresume用連番を
                // 💡 進める。処理中にセッションが無効化されていたら
                // 💡 進めない（旧セッションの連番を復活させない）
                synchronized (gatewayLock) {
                    if (epoch == sessionEpoch) {
                        if ("READY".equals(event)) {
                            // 💡 新セッションの連番は前セッションと
                            // 💡 混ぜず、このパケット分へ置き換える
                            String readySessionId =
                                toText(payload.get("session_id"));
                            if (readySessionId != null
                                    && readySessionId.equals(
                                        sessionId)) {
                                processedSequence = packetSequence;
                            }
                        } else {
                            processedSequence =
                                advanceProcessedSequence(
                                    processedSequence, packetSequence);
                        }
                    }
                }
            } finally {
                done.countDown();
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
            List<Object> roles = member != null
                    && asList(member.get("roles")) != null
                ? asList(member.get("roles"))
                : member != null
                    && asList(member.get("role_ids")) != null
                    ? asList(member.get("role_ids"))
                    : new ArrayList<Object>();
            out.put("roles", new ArrayList<Object>(roles));
            out.put("role_ids", new ArrayList<Object>(roles));
            Object permissions = member == null ? null
                : member.get("permissions");
            out.put("permissions",
                asList(permissions) != null
                    ? new ArrayList<Object>(asList(permissions))
                    : new ArrayList<Object>());
            Object voiceChannel = member == null ? null
                : member.get("voice_channel");
            if (voiceChannel instanceof String
                    && !((String) voiceChannel).isEmpty()) {
                Map<String, Object> rawChannel =
                    channelCache.get((String) voiceChannel);
                voiceChannel = rawChannel != null
                    ? channelRecord(rawChannel, null)
                    : voiceMap("id", voiceChannel, "name", "",
                        "type", "voice", "voice", Boolean.TRUE,
                        "members", new ArrayList<Object>());
            }
            out.put("voice_channel", voiceChannel);
            if (member != null) {
                out.put("nick", member.get("nick"));
            }
            return out;
        }

        private static List<Object> permissionNames(Long bits) {
            List<Object> out = new ArrayList<Object>();
            if (bits == null) {
                return out;
            }
            for (Map.Entry<String, Long> entry
                    : permissionBits().entrySet()) {
                if ((bits.longValue() & entry.getValue().longValue())
                        != 0 && !out.contains(entry.getKey())) {
                    out.add(entry.getKey());
                }
            }
            return out;
        }

        private static String channelTypeName(Object value) {
            if (value instanceof String) {
                return (String) value;
            }
            int type = (int) asFloat(value);
            switch (type) {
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
                case 14: return "directory";
                case 15: return "forum";
                case 16: return "media";
                default: return "text";
            }
        }

        private Map<String, Object> channelRecord(
                Map<String, Object> raw, String guildId) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            if (raw == null) {
                out.put("id", "");
                out.put("name", "");
                out.put("type", "text");
                out.put("kind", "channel");
                out.put("overwrites", new ArrayList<Object>());
                return out;
            }
            String id = toText(raw.get("id"));
            String name = toText(raw.get("name"));
            out.put("id", id);
            out.put("name", name);
            out.put("type", channelTypeName(raw.get("type")));
            out.put("voice", Boolean.valueOf(
                "voice".equals(out.get("type"))
                    || "stage".equals(out.get("type"))
                    || "stage_voice".equals(out.get("type"))));
            out.put("kind", "channel");
            out.put("guild_id", raw.get("guild_id") != null
                ? toText(raw.get("guild_id")) : guildId);
            out.put("parent_id", raw.get("parent_id"));
            out.put("category_id", raw.get("parent_id"));
            out.put("topic", raw.get("topic") == null
                ? "" : toText(raw.get("topic")));
            out.put("position", raw.get("position") == null
                ? Double.valueOf(0) : raw.get("position"));
            out.put("mention", "<#" + id + ">");
            out.put("nsfw", Boolean.TRUE.equals(raw.get("nsfw")));
            out.put("slowmode", raw.get("rate_limit_per_user") == null
                ? Double.valueOf(0)
                : raw.get("rate_limit_per_user"));
            out.put("owner_id", raw.get("owner_id"));
            List<Object> overwrites = new ArrayList<Object>();
            for (Object value : list(raw, "permission_overwrites")) {
                Map<String, Object> item = obj(value);
                if (item == null) {
                    continue;
                }
                Map<String, Object> row =
                    new LinkedHashMap<String, Object>();
                row.put("id", toText(item.get("id")));
                row.put("type", asFloat(item.get("type")) == 1
                    ? "member" : "role");
                row.put("allow", toText(item.get("allow")));
                row.put("deny", toText(item.get("deny")));
                row.put("allow_permissions",
                    permissionNames(parseBits(item.get("allow"))));
                row.put("deny_permissions",
                    permissionNames(parseBits(item.get("deny"))));
                overwrites.add(row);
            }
            if (asList(raw.get("overwrites")) != null) {
                overwrites = new ArrayList<Object>(
                    asList(raw.get("overwrites")));
            }
            out.put("overwrites", overwrites);
            Map<String, Object> metadata =
                obj(raw.get("thread_metadata"));
            if (metadata != null) {
                out.put("archived",
                    Boolean.TRUE.equals(metadata.get("archived")));
                out.put("locked",
                    Boolean.TRUE.equals(metadata.get("locked")));
                out.put("auto_archive_minutes",
                    metadata.get("auto_archive_duration"));
            }
            out.put("applied_tags",
                asList(raw.get("applied_tags")) != null
                    ? raw.get("applied_tags")
                    : new ArrayList<Object>());
            return out;
        }

        private Map<String, Object> roleRecord(
                Map<String, Object> raw) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            if (raw == null) {
                out.put("id", "");
                out.put("name", "");
                out.put("kind", "role");
                return out;
            }
            String id = toText(raw.get("id"));
            out.put("id", id);
            out.put("name", toText(raw.get("name")));
            out.put("mention", "<@&" + id + ">");
            out.put("kind", "role");
            out.put("position", raw.get("position") == null
                ? Double.valueOf(0) : raw.get("position"));
            long color = (long) asFloat(raw.get("color"));
            out.put("color", String.format("#%06x", color));
            out.put("permissions",
                permissionNames(parseBits(raw.get("permissions"))));
            out.put("hoist", Boolean.TRUE.equals(raw.get("hoist")));
            out.put("mentionable",
                Boolean.TRUE.equals(raw.get("mentionable")));
            out.put("managed",
                Boolean.TRUE.equals(raw.get("managed")));
            return out;
        }

        private Map<String, Object> memberRecord(String guildId,
                Map<String, Object> member,
                Map<String, Object> user) {
            Map<String, Object> rawUser = user;
            if (rawUser == null && member != null) {
                rawUser = obj(member.get("user"));
            }
            Map<String, Object> out = userMap(rawUser, member);
            if (guildId != null && !guildId.isEmpty()) {
                Long bits = null;
                if (member != null
                        && asList(member.get("permissions")) == null
                        && member.get("permissions") != null) {
                    bits = parseBits(member.get("permissions"));
                }
                if (bits == null) {
                    bits = permissionsFor(guildId,
                        roleIdsOf(member));
                }
                Map<String, Object> guild = guildCache.get(guildId);
                if (guild != null && rawUser != null
                        && toText(guild.get("owner_id")).equals(
                            toText(rawUser.get("id")))) {
                    List<Object> names = permissionNames(bits);
                    if (!names.contains("administrator")) {
                        names.add("administrator");
                    }
                    out.put("permissions", names);
                } else if (bits != null) {
                    out.put("permissions", permissionNames(bits));
                }
            }
            return out;
        }

        private Map<String, Object> guildRecord(String guildId) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            if (guildId == null || guildId.isEmpty()) {
                out.put("id", "dm");
                out.put("name", "");
                out.put("kind", "guild");
                out.put("channels", new ArrayList<Object>());
                out.put("roles", new ArrayList<Object>());
                out.put("members", new ArrayList<Object>());
                out.put("owner_id", null);
                return out;
            }
            Map<String, Object> raw = guildCache.get(guildId);
            out.put("id", guildId);
            out.put("name", raw == null ? ""
                : toText(raw.get("name")));
            out.put("kind", "guild");
            out.put("owner_id", raw == null ? null
                : raw.get("owner_id"));
            out.put("description", raw == null ? null
                : raw.get("description"));
            out.put("member_count", raw == null ? null
                : raw.get("member_count"));
            List<Object> channels = new ArrayList<Object>();
            for (Map<String, Object> channel
                    : channelCache.values()) {
                if (guildId.equals(toText(channel.get("guild_id")))) {
                    channels.add(channelRecord(channel, guildId));
                }
            }
            if (channels.isEmpty() && raw != null) {
                for (Object value : list(raw, "channels")) {
                    Map<String, Object> channel = obj(value);
                    if (channel != null) {
                        channels.add(channelRecord(channel, guildId));
                    }
                }
            }
            out.put("channels", channels);
            List<Object> roles = new ArrayList<Object>();
            if (raw != null) {
                for (Object value : list(raw, "roles")) {
                    Map<String, Object> role = obj(value);
                    if (role != null) {
                        roles.add(roleRecord(role));
                    }
                }
            }
            out.put("roles", roles);
            List<Object> members = new ArrayList<Object>();
            for (Map.Entry<String, Map<String, Object>> entry
                    : memberCache.entrySet()) {
                if (entry.getKey().startsWith(guildId + ":")) {
                    members.add(memberRecord(guildId,
                        entry.getValue(), null));
                }
            }
            out.put("members", members);
            List<Object> emojis = new ArrayList<Object>();
            if (raw != null) {
                for (Object value : list(raw, "emojis")) {
                    Map<String, Object> emoji = obj(value);
                    if (emoji != null) {
                        emojis.add(emojiRecord(emoji));
                    }
                }
            }
            out.put("emojis", emojis);
            List<Object> stickers = new ArrayList<Object>();
            if (raw != null) {
                for (Object value : list(raw, "stickers")) {
                    Map<String, Object> sticker = obj(value);
                    if (sticker != null) {
                        stickers.add(stickerRecord(sticker));
                    }
                }
            }
            out.put("stickers", stickers);
            return out;
        }

        private Map<String, Object> emojiRecord(
                Map<String, Object> raw) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            if (raw == null) {
                return out;
            }
            String id = toText(raw.get("id"));
            String name = toText(raw.get("name"));
            out.put("id", id);
            out.put("name", name);
            out.put("kind", "emoji");
            out.put("animated",
                Boolean.TRUE.equals(raw.get("animated")));
            out.put("mention", id.isEmpty() ? name
                : "<" + (Boolean.TRUE.equals(raw.get("animated"))
                    ? "a" : "") + ":" + name + ":" + id + ">");
            return out;
        }

        private Map<String, Object> stickerRecord(
                Map<String, Object> raw) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            if (raw == null) {
                return out;
            }
            out.put("id", toText(raw.get("id")));
            out.put("name", toText(raw.get("name")));
            out.put("kind", "sticker");
            out.put("description", raw.get("description"));
            out.put("tags", raw.get("tags"));
            return out;
        }

        private Map<String, Object> attachmentRecord(
                Map<String, Object> raw) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            if (raw == null) {
                return out;
            }
            String filename = toText(raw.get("filename"));
            out.put("id", toText(raw.get("id")));
            out.put("name", filename);
            out.put("filename", filename);
            out.put("url", raw.get("url"));
            out.put("size", raw.get("size"));
            out.put("content_type", raw.get("content_type"));
            out.put("description", raw.get("description"));
            out.put("spoiler", filename.startsWith("SPOILER_"));
            out.put("kind", "attachment");
            return out;
        }

        private Map<String, Object> messageRecord(
                Map<String, Object> raw) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            if (raw == null) {
                out.put("id", "");
                out.put("content", "");
                out.put("attachments", new ArrayList<Object>());
                out.put("embeds", new ArrayList<Object>());
                return out;
            }
            String guildId = raw.get("guild_id") == null ? null
                : toText(raw.get("guild_id"));
            String channelId = toText(raw.get("channel_id"));
            Map<String, Object> author = obj(raw.get("author"));
            Map<String, Object> member = obj(raw.get("member"));
            Map<String, Object> authorRecord =
                memberRecord(guildId, member, author);
            out.put("id", toText(raw.get("id")));
            out.put("content", toText(raw.get("content")));
            out.put("author", authorRecord);
            out.put("member", authorRecord);
            Map<String, Object> channelRaw =
                channelCache.get(channelId);
            out.put("channel", channelRaw == null
                ? channelRecord(singletonMap("id", channelId),
                    guildId)
                : channelRecord(channelRaw, guildId));
            out.put("channel_id", channelId);
            out.put("guild_id", guildId);
            List<Object> attachments = new ArrayList<Object>();
            for (Object value : list(raw, "attachments")) {
                Map<String, Object> item = obj(value);
                if (item != null) {
                    attachments.add(attachmentRecord(item));
                }
            }
            out.put("attachments", attachments);
            out.put("embeds", asList(raw.get("embeds")) != null
                ? cloneValue(raw.get("embeds"))
                : new ArrayList<Object>());
            out.put("created_at", raw.get("timestamp"));
            out.put("pinned",
                Boolean.TRUE.equals(raw.get("pinned")));
            out.put("mention", "<@" + toText(authorRecord.get("id"))
                + ">");
            out.put("name", authorRecord.get("name"));
            out.put("display_name",
                authorRecord.get("display_name"));
            out.put("roles", authorRecord.get("roles"));
            out.put("role_ids", authorRecord.get("role_ids"));
            out.put("permissions",
                authorRecord.get("permissions"));
            return out;
        }

        private static Map<String, Object> singletonMap(
                String key, Object value) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            out.put(key, value);
            return out;
        }

        private Map<String, Object> inviteRecord(
                Map<String, Object> raw) {
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            if (raw == null) {
                return out;
            }
            out.put("code", toText(raw.get("code")));
            out.put("id", toText(raw.get("code")));
            out.put("uses", raw.get("uses") == null
                ? Double.valueOf(0) : raw.get("uses"));
            out.put("max_uses", raw.get("max_uses"));
            out.put("max_age", raw.get("max_age"));
            out.put("temporary",
                Boolean.TRUE.equals(raw.get("temporary")));
            out.put("expires_at", raw.get("expires_at"));
            Map<String, Object> channel = obj(raw.get("channel"));
            out.put("channel", channel == null ? null
                : channelRecord(channel,
                    raw.get("guild_id") == null ? null
                        : toText(raw.get("guild_id"))));
            Map<String, Object> inviter = obj(raw.get("inviter"));
            out.put("inviter", inviter == null ? null
                : userMap(inviter, null));
            out.put("guild_id", raw.get("guild_id"));
            out.put("url", "https://discord.gg/"
                + toText(raw.get("code")));
            return out;
        }

        private EventContext baseContext(String guildId,
                String channelId, Map<String, Object> user,
                Map<String, Object> member) {
            EventContext holder = new EventContext();
            holder.guildId = guildId;
            holder.channelId = channelId;
            holder.userId = user == null ? null
                : toText(user.get("id"));
            Map<String, Object> context =
                new LinkedHashMap<String, Object>();
            Map<String, Object> bot = new LinkedHashMap<String, Object>();
            bot.put("id", botUserId == null ? "" : botUserId);
            bot.put("ping", Double.valueOf(pingMs));
            bot.put("uptime", Double.valueOf(
                (System.currentTimeMillis() - startedAt) / 1000));
            Long botBits = guildId == null ? null
                : botPermissionsFor(guildId);
            bot.put("permissions", permissionNames(botBits));
            context.put("bot", bot);
            context.put("voice", initialVoiceStatus());
            context.put("guild", guildRecord(guildId));
            Map<String, Object> channelRaw = channelId == null
                ? null : channelCache.get(channelId);
            Map<String, Object> channel = channelRaw == null
                ? channelRecord(singletonMap("id",
                    channelId == null ? "" : channelId), guildId)
                : channelRecord(channelRaw, guildId);
            context.put("channel", channel);
            Map<String, Object> memberRecord =
                memberRecord(guildId, member, user);
            context.put("member", memberRecord);
            context.put("author", memberRecord);
            context.put("user", memberRecord);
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
                String kind = str(select, "select_kind");
                if (kind.isEmpty()) {
                    kind = str(select, "kind");
                }
                if (kind.isEmpty()) {
                    kind = "string";
                }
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
                        && (select.get("default_values") != null
                            || select.get("default") != null)) {
                    List<Object> defaults = new ArrayList<Object>();
                    Object fallback = select.get("default_values") != null
                        ? select.get("default_values")
                        : select.get("default");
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

        // 💡 ボタン1件をDiscord形式にする
        private Map<String, Object> buttonComponent(
                Map<String, Object> button) {
            Map<String, Integer> styles =
                new LinkedHashMap<String, Integer>();
            styles.put("primary", 1);
            styles.put("secondary", 2);
            styles.put("success", 3);
            styles.put("danger", 4);
            styles.put("link", 5);
            Map<String, Object> item =
                new LinkedHashMap<String, Object>();
            item.put("type", Double.valueOf(2));
            String style = button == null ? "" : str(button, "style");
            item.put("style", Double.valueOf(
                styles.containsKey(style) ? styles.get(style) : 1));
            String label = button == null
                ? "" : toText(button.get("label"));
            if (!label.isEmpty()) {
                item.put("label", label);
            }
            if ("link".equals(style) && button.get("url") != null) {
                item.put("url", toText(button.get("url")));
            } else {
                item.put("custom_id",
                    button == null ? "" : str(button, "id"));
            }
            Map<String, Object> emoji = button == null
                ? null : emojiObject(button.get("emoji"));
            if (emoji != null) {
                item.put("emoji", emoji);
            }
            if (button != null
                    && Boolean.TRUE.equals(button.get("disabled"))) {
                item.put("disabled", Boolean.TRUE);
            }
            return item;
        }

        // 💡 選択メニュー1件をDiscord形式にする
        private Map<String, Object> selectComponent(
                Map<String, Object> select) {
            Map<String, Object> action =
                new LinkedHashMap<String, Object>();
            List<Object> selects = new ArrayList<Object>();
            selects.add(select);
            action.put("selects", selects);
            List<Object> rows = componentRows(action);
            if (rows.isEmpty()) {
                return new LinkedHashMap<String, Object>();
            }
            Map<String, Object> row = obj(rows.get(0));
            List<Object> components = list(row, "components");
            return components.isEmpty()
                ? new LinkedHashMap<String, Object>()
                : obj(components.get(0));
        }

        // 💡 Components V2レイアウトをDiscordのcomponents JSONにする
        // 💡 種別番号: section 9 / text 10 / thumbnail 11 /
        // 💡 gallery 12 / separator 14 / container 17
        List<Object> layoutComponents(Map<String, Object> layout) {
            List<Object> out = new ArrayList<Object>();
            for (Object item : list(layout, "items")) {
                out.add(layoutComponent(obj(item)));
            }
            return out;
        }

        private Map<String, Object> layoutComponent(
                Map<String, Object> item) {
            String kind = item == null ? "" : str(item, "kind");
            Map<String, Object> out =
                new LinkedHashMap<String, Object>();
            if ("container".equals(kind)) {
                List<Object> children = new ArrayList<Object>();
                for (Object child : list(item, "children")) {
                    children.add(layoutComponent(obj(child)));
                }
                out.put("type", Double.valueOf(17));
                out.put("components", children);
                out.put("spoiler", Boolean.valueOf(
                    Boolean.TRUE.equals(item.get("spoiler"))));
                if (item.get("color") != null) {
                    out.put("accent_color", Double.valueOf(
                        (int) asFloat(item.get("color"))));
                }
                return out;
            }
            if ("text".equals(kind)) {
                out.put("type", Double.valueOf(10));
                out.put("content", toText(item.get("content")));
                return out;
            }
            if ("separator".equals(kind)) {
                out.put("type", Double.valueOf(14));
                out.put("divider", Boolean.valueOf(
                    !Boolean.FALSE.equals(item.get("visible"))));
                out.put("spacing", Double.valueOf(
                    "large".equals(toText(item.get("spacing")))
                        ? 2 : 1));
                return out;
            }
            if ("section".equals(kind)) {
                List<Object> children = new ArrayList<Object>();
                for (Object child : list(item, "children")) {
                    children.add(layoutComponent(obj(child)));
                }
                Map<String, Object> accessory =
                    obj(item.get("accessory"));
                out.put("type", Double.valueOf(9));
                out.put("components", children);
                out.put("accessory", accessory != null
                        && "button".equals(str(accessory, "kind"))
                    ? buttonComponent(accessory)
                    : layoutComponent(accessory));
                return out;
            }
            if ("thumbnail".equals(kind)) {
                Map<String, Object> media =
                    new LinkedHashMap<String, Object>();
                media.put("url", toText(item.get("url")));
                out.put("type", Double.valueOf(11));
                out.put("media", media);
                out.put("spoiler", Boolean.valueOf(
                    Boolean.TRUE.equals(item.get("spoiler"))));
                if (item.get("description") != null) {
                    out.put("description",
                        toText(item.get("description")));
                }
                return out;
            }
            if ("gallery".equals(kind)) {
                List<Object> items = new ArrayList<Object>();
                for (Object childValue : list(item, "children")) {
                    Map<String, Object> child = obj(childValue);
                    Map<String, Object> media =
                        new LinkedHashMap<String, Object>();
                    media.put("url", child == null
                        ? "" : toText(child.get("url")));
                    Map<String, Object> entry =
                        new LinkedHashMap<String, Object>();
                    entry.put("media", media);
                    entry.put("spoiler", Boolean.valueOf(child != null
                        && Boolean.TRUE.equals(child.get("spoiler"))));
                    if (child != null
                            && child.get("description") != null) {
                        entry.put("description",
                            toText(child.get("description")));
                    }
                    items.add(entry);
                }
                out.put("type", Double.valueOf(12));
                out.put("items", items);
                return out;
            }
            if ("action_row".equals(kind)) {
                List<Object> components = new ArrayList<Object>();
                for (Object button : list(item, "buttons")) {
                    components.add(buttonComponent(obj(button)));
                }
                for (Object sel : list(item, "selects")) {
                    components.add(selectComponent(obj(sel)));
                }
                out.put("type", Double.valueOf(1));
                out.put("components", components);
                return out;
            }
            throw new SabaError("知らない layout 部品 " + kind
                + " です。");
        }

        private Map<String, Object> actionLayout(
                Map<String, Object> action) {
            Map<String, Object> layout = obj(action.get("layout"));
            if (layout != null) {
                return layout;
            }
            Map<String, Object> payload = obj(action.get("payload"));
            return payload == null ? null : obj(payload.get("layout"));
        }

        private Map<String, Object> discordPayload(
                Map<String, Object> action) {
            Map<String, Object> payload = obj(action.get("payload"));
            Map<String, Object> layout = actionLayout(action);
            Map<String, Object> data = new LinkedHashMap<String, Object>();
            String content = layout == null
                ? toText(action.get("text")) : "";
            List<Object> embeds = layout == null
                ? list(action, "embeds") : new ArrayList<Object>();
            // 💡 pagesは最初のページを表示する
            List<Object> pages = layout == null
                ? list(action, "pages") : new ArrayList<Object>();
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
            if (payload != null && layout == null) {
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
            List<Object> rows = layout == null
                ? componentRows(action) : layoutComponents(layout);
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
            if (layout != null) {
                // 💡 IS_COMPONENTS_V2
                addFlags(data, 32768);
            }
            boolean hasAttachments = payload != null
                && !list(payload, "attachments").isEmpty();
            if (payload != null && Boolean.TRUE.equals(
                    payload.get("clear_attachments"))) {
                data.put("attachments", new ArrayList<Object>());
            }
            if (layout == null && !data.containsKey("content")
                    && !data.containsKey("embeds")
                    && !data.containsKey("components")
                    && !data.containsKey("poll")
                    && !data.containsKey("sticker_ids")
                    && !hasAttachments) {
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
            return SabaVm.isSecretEnvName(name);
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
            guildCache.put(guildId, data);
            for (Object value : list(data, "channels")) {
                Map<String, Object> channel = obj(value);
                if (channel != null
                        && !toText(channel.get("id")).isEmpty()) {
                    Map<String, Object> copy =
                        new LinkedHashMap<String, Object>(channel);
                    copy.put("guild_id", guildId);
                    channelCache.put(toText(channel.get("id")), copy);
                }
            }
            for (Object value : list(data, "threads")) {
                Map<String, Object> channel = obj(value);
                if (channel != null
                        && !toText(channel.get("id")).isEmpty()) {
                    Map<String, Object> copy =
                        new LinkedHashMap<String, Object>(channel);
                    copy.put("guild_id", guildId);
                    channelCache.put(toText(channel.get("id")), copy);
                }
            }
            for (Object value : list(data, "members")) {
                Map<String, Object> member = obj(value);
                Map<String, Object> user = member == null
                    ? null : obj(member.get("user"));
                if (member != null && user != null
                        && !toText(user.get("id")).isEmpty()) {
                    memberCache.put(guildId + ":"
                        + toText(user.get("id")), member);
                    if (botUserId != null
                            && botUserId.equals(
                                toText(user.get("id")))) {
                        botRoles.put(guildId, roleIdsOf(member));
                    }
                }
            }
            for (Object value : list(data, "voice_states")) {
                Map<String, Object> voice = obj(value);
                if (voice == null) {
                    continue;
                }
                String userId = toText(voice.get("user_id"));
                Map<String, Object> member =
                    memberCache.get(guildId + ":" + userId);
                if (member != null) {
                    Map<String, Object> copy =
                        new LinkedHashMap<String, Object>(member);
                    copy.put("voice_channel",
                        voice.get("channel_id"));
                    memberCache.put(guildId + ":" + userId, copy);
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
                if (user != null
                        && !toText(user.get("id")).isEmpty()) {
                    Map<String, Object> member =
                        new LinkedHashMap<String, Object>(data);
                    memberCache.put(guildId + ":"
                        + toText(user.get("id")), member);
                    if (botUserId != null
                            && botUserId.equals(
                                toText(user.get("id")))) {
                        botRoles.put(guildId, roleIdsOf(data));
                    }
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
                Map<String, Object> guild = guildCache.get(guildId);
                if (guild != null) {
                    List<Object> kept = new ArrayList<Object>();
                    for (Object value : list(guild, "roles")) {
                        Map<String, Object> item = obj(value);
                        if (item == null || !toText(data.get("role_id"))
                                .equals(toText(item.get("id")))) {
                            kept.add(value);
                        }
                    }
                    Map<String, Object> copy =
                        new LinkedHashMap<String, Object>(guild);
                    copy.put("roles", kept);
                    guildCache.put(guildId, copy);
                }
                return;
            }
            Map<String, Object> role = obj(data.get("role"));
            Long bits = role == null ? null
                : parseBits(role.get("permissions"));
            if (role != null && bits != null
                    && !toText(role.get("id")).isEmpty()) {
                roles.put(toText(role.get("id")), bits);
                Map<String, Object> guild = guildCache.get(guildId);
                if (guild != null) {
                    List<Object> updated = new ArrayList<Object>();
                    boolean replaced = false;
                    for (Object value : list(guild, "roles")) {
                        Map<String, Object> item = obj(value);
                        if (item != null && toText(role.get("id"))
                                .equals(toText(item.get("id")))) {
                            updated.add(role);
                            replaced = true;
                        } else {
                            updated.add(value);
                        }
                    }
                    if (!replaced) {
                        updated.add(role);
                    }
                    Map<String, Object> copy =
                        new LinkedHashMap<String, Object>(guild);
                    copy.put("roles", updated);
                    guildCache.put(guildId, copy);
                }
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
            return commandNotice(cmd, actor, true);
        }

        String commandNotice(Map<String, Object> cmd,
                ActorContext actor, boolean consumeCooldown) {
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
                    if (consumeCooldown) {
                        uses.add(Long.valueOf(now));
                    }
                }
            }
            return null;
        }

        // 🔐 ハンドラ・schedule・reminderの制限判定
        private String handlerNotice(Map<String, Object> decl,
                String guildId, String userId, boolean interactive) {
            if (decl == null) {
                return null;
            }
            if (Boolean.TRUE.equals(decl.get("guild_only"))
                    && (guildId == null || guildId.isEmpty())) {
                return "この操作はサーバー内だけで使えます。";
            }
            if (Boolean.TRUE.equals(decl.get("bot_owner_only"))
                    && !isBotOwner(userId)) {
                return "この操作はBotのオーナーだけが使えます。";
            }
            List<Object> required =
                new ArrayList<Object>(list(decl, "permissions"));
            required.addAll(list(decl, "bot_permissions"));
            if (guildId != null && !guildId.isEmpty()
                    && !required.isEmpty()) {
                Long bits = botPermissionsFor(guildId);
                if (bits != null
                        && !hasAll(bits.longValue(), required)) {
                    return "Botに必要な権限がありません。"
                        + "Botの権限とロール順位を確認してください。";
                }
            }
            return null;
        }

        private boolean handlerAllowed(Map<String, Object> decl,
                String guildId, String userId, String label) {
            String notice = handlerNotice(decl, guildId, userId,
                false);
            if (notice != null) {
                logError(label + " を実行しませんでした: " + notice);
                return false;
            }
            return true;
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

        // 🔕 編集では通知抑制・ephemeralを外し、V2だけ残す
        private void keepLayoutFlags(Map<String, Object> data) {
            Object flags = data.get("flags");
            if (flags instanceof Number) {
                int kept = ((Number) flags).intValue() & 32768;
                if (kept == 0) {
                    data.remove("flags");
                } else {
                    data.put("flags", Double.valueOf(kept));
                }
            }
        }

        // 💡 編集・更新では投票・返信参照・ステッカー・通知抑制を送れない
        private Map<String, Object> editPayload(
                Map<String, Object> action) {
            Map<String, Object> data = discordPayload(action);
            data.remove("poll");
            data.remove("message_reference");
            data.remove("sticker_ids");
            keepLayoutFlags(data);
            if (actionLayout(action) != null) {
                data.put("content", null);
                data.put("embeds", new ArrayList<Object>());
            }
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
                Map<String, Object> layout = actionLayout(action);
                List<Object> rows = layout == null
                    ? componentRows(action) : layoutComponents(layout);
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
            Map<String, Object> sent = obj(restMessageQuiet("POST",
                "/channels/" + segment(channelId) + "/messages",
                discordPayload(action), action));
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
                            Map<String, Object> sent =
                                obj(restMessageQuiet(
                                "POST", "/channels/"
                                    + segment(holder.channelId)
                                    + "/messages", data, action));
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
                            restMessageQuiet("PATCH", "/channels/"
                                + segment(holder.channelId) + "/messages/"
                                + segment(target),
                                editPayload(action), action);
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
                    } else if (!"remind".equals(kind)) {
                        logError("未対応のアクションです: " + kind);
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

        private void interactionCallbackMessage(
                InteractionState state, int type,
                Map<String, Object> data,
                Map<String, Object> action) {
            if (attachmentFiles(action).isEmpty()) {
                interactionCallback(state, type, data);
                return;
            }
            Map<String, Object> body = new LinkedHashMap<String, Object>();
            body.put("type", Double.valueOf(type));
            body.put("data", data);
            restMessage("POST", "/interactions/" + segment(state.id)
                + "/" + segment(state.token) + "/callback",
                body, action);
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
                            interactionCallbackMessage(state, 4, data,
                                action);
                            registerFromOriginal(state, action, holder);
                        } else if (state.deferred
                                && !state.deferredUpdate
                                && !state.originalEdited) {
                            keepLayoutFlags(data);
                            if (actionLayout(action) != null) {
                                data.put("content", null);
                                data.put("embeds",
                                    new ArrayList<Object>());
                            }
                            restMessageQuiet("PATCH", "/webhooks/"
                                + segment(appId) + "/"
                                + segment(state.token)
                                + "/messages/@original", data,
                                action);
                            state.originalEdited = true;
                            registerFromOriginal(state, action, holder);
                        } else {
                            Map<String, Object> sent =
                                obj(restMessageQuiet(
                                "POST", "/webhooks/" + segment(appId)
                                    + "/" + segment(state.token)
                                    + "?wait=true", data, action));
                            registerComponentMessage(action,
                                state.channelId, sent == null ? null
                                    : toText(sent.get("id")),
                                holder.userId);
                        }
                    } else if ("update".equals(kind)) {
                        Map<String, Object> data = editPayload(action);
                        if (!state.responded) {
                            interactionCallbackMessage(state, 7, data,
                                action);
                            registerComponentMessage(action,
                                state.channelId, state.messageId,
                                holder.userId);
                        } else if (isSnowflake(state.channelId)
                                && isSnowflake(state.messageId)) {
                            restMessageQuiet("PATCH", "/channels/"
                                + segment(state.channelId) + "/messages/"
                                + segment(state.messageId), data,
                                action);
                        } else {
                            restMessageQuiet("PATCH", "/webhooks/"
                                + segment(appId) + "/"
                                + segment(state.token)
                                + "/messages/@original", data,
                                action);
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
                            restMessageQuiet("PATCH", "/channels/"
                                + segment(state.channelId) + "/messages/"
                                + segment(target),
                                editPayload(action), action);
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

        // 📌 IR v5 ホスト境界（実接続REST）
        private static Object argAt(List<Object> args, int index) {
            return args == null || index < 0 || index >= args.size()
                ? null : args.get(index);
        }

        private static Map<String, Object> optionsAt(
                List<Object> args, int index) {
            Map<String, Object> map = obj(argAt(args, index));
            return map == null
                ? new LinkedHashMap<String, Object>() : map;
        }

        private static String idOf(Object value) {
            Map<String, Object> map = obj(value);
            if (map != null) {
                if (map.get("id") != null) {
                    return toText(map.get("id"));
                }
                if (map.get("code") != null) {
                    return toText(map.get("code"));
                }
                return "";
            }
            String text = toText(value).trim();
            java.util.regex.Matcher matcher =
                java.util.regex.Pattern.compile("[0-9]{17,20}")
                    .matcher(text);
            return matcher.find() ? matcher.group() : text;
        }

        private String contextId(Map<String, Object> context,
                String key) {
            Map<String, Object> map = context == null ? null
                : obj(context.get(key));
            return map == null ? "" : idOf(map);
        }

        private String guildIdFor(List<Object> args,
                Map<String, Object> context, int index) {
            String id = idOf(argAt(args, index));
            if (isSnowflake(id)) {
                return id;
            }
            id = contextId(context, "guild");
            if (isSnowflake(id)) {
                return id;
            }
            return currentHolder == null
                    || currentHolder.guildId == null
                ? "" : currentHolder.guildId;
        }

        private String channelIdFor(List<Object> args,
                Map<String, Object> context, int index) {
            String id = idOf(argAt(args, index));
            if (isSnowflake(id)) {
                return id;
            }
            id = contextId(context, "channel");
            if (isSnowflake(id)) {
                return id;
            }
            return currentHolder == null
                    || currentHolder.channelId == null
                ? "" : currentHolder.channelId;
        }

        private String requireId(String id, String label, int line) {
            if (!isSnowflake(id)) {
                throw errorAt(label + "を確認できませんでした。", line);
            }
            return id;
        }

        private static String queryString(
                Map<String, Object> params) {
            StringBuilder out = new StringBuilder();
            for (Map.Entry<String, Object> entry : params.entrySet()) {
                if (entry.getValue() == null) {
                    continue;
                }
                out.append(out.length() == 0 ? '?' : '&');
                out.append(java.net.URLEncoder.encode(entry.getKey(),
                    StandardCharsets.UTF_8));
                out.append('=');
                out.append(java.net.URLEncoder.encode(
                    toText(entry.getValue()), StandardCharsets.UTF_8));
            }
            return out.toString();
        }

        private List<Object> restList(String path) {
            List<Object> list = asList(rest("GET", path, null));
            return list == null ? new ArrayList<Object>() : list;
        }

        private List<Object> recordList(List<Object> rawList,
                String kind, String guildId) {
            List<Object> out = new ArrayList<Object>();
            for (Object value : rawList) {
                Map<String, Object> raw = obj(value);
                if (raw == null) {
                    continue;
                }
                if ("channel".equals(kind) || "thread".equals(kind)) {
                    out.add(channelRecord(raw, guildId));
                } else if ("role".equals(kind)) {
                    out.add(roleRecord(raw));
                } else if ("member".equals(kind)) {
                    out.add(memberRecord(guildId, raw, null));
                } else if ("message".equals(kind)) {
                    out.add(messageRecord(raw));
                } else if ("invite".equals(kind)) {
                    out.add(inviteRecord(raw));
                } else if ("emoji".equals(kind)) {
                    out.add(emojiRecord(raw));
                } else if ("sticker".equals(kind)) {
                    out.add(stickerRecord(raw));
                } else {
                    out.add(cloneValue(raw));
                }
            }
            return out;
        }

        private static List<Object> filterSearch(
                List<Object> records, Object query) {
            String text = toText(query).trim()
                .toLowerCase(java.util.Locale.ROOT);
            if (text.isEmpty()) {
                return records;
            }
            List<Object> out = new ArrayList<Object>();
            for (Object value : records) {
                Map<String, Object> record = obj(value);
                if (record == null) {
                    continue;
                }
                String haystack = (toText(record.get("name")) + " "
                    + toText(record.get("display_name")) + " "
                    + toText(record.get("id")) + " "
                    + toText(record.get("content")))
                    .toLowerCase(java.util.Locale.ROOT);
                if (haystack.contains(text)) {
                    out.add(record);
                }
            }
            return out;
        }

        private static String permissionBitsValue(Object value,
                int line) {
            if (value == null) {
                return null;
            }
            if (value instanceof Number
                    || toText(value).matches("[0-9]+")) {
                return toText(value).replaceAll("\\.0$", "");
            }
            long bits = 0;
            Map<String, Long> table = permissionBits();
            for (Object item : asList(value) == null
                    ? Arrays.asList(value) : asList(value)) {
                Long bit = table.get(toText(item));
                if (bit == null) {
                    throw errorAt("知らない権限名です: "
                        + toText(item), line);
                }
                bits |= bit.longValue();
            }
            return String.valueOf(bits);
        }

        private static Double colorValue(Object value, int line) {
            if (value == null) {
                return null;
            }
            if (value instanceof Number) {
                return Double.valueOf(
                    ((Number) value).longValue() & 0xffffffL);
            }
            String text = toText(value).trim();
            if (!text.matches("#[0-9a-fA-F]{6}")) {
                throw errorAt("色は #RRGGBB で指定してください。", line);
            }
            return Double.valueOf(
                Long.parseLong(text.substring(1), 16));
        }

        private static String emojiSegment(Object value) {
            Map<String, Object> map = obj(value);
            String text;
            if (map != null) {
                String id = toText(map.get("id"));
                String name = toText(map.get("name"));
                text = id.isEmpty() ? name : name + ":" + id;
            } else {
                text = toText(value).trim()
                    .replaceAll("^<a?:", "").replaceAll(">$", "");
            }
            return java.net.URLEncoder.encode(text,
                StandardCharsets.UTF_8).replace("+", "%20");
        }

        private String dataUriFor(Map<String, Object> options,
                int line, String... keys) {
            Object value = null;
            for (String key : keys) {
                if (options.get(key) != null) {
                    value = options.get(key);
                    break;
                }
            }
            Map<String, Object> map = obj(value);
            String text = map == null ? toText(value).trim()
                : !str(map, "path").isEmpty() ? str(map, "path")
                : str(map, "url");
            if (text.startsWith("data:")) {
                return text;
            }
            byte[] bytes;
            String filename;
            if (text.startsWith("https://")) {
                AttachmentFile file = resolveAttachment(
                    singletonMap("url", text), line);
                bytes = file.bytes;
                filename = file.filename;
            } else if (!text.isEmpty()) {
                Path resolved = validateLocalPath(text, line);
                filename = resolved.getFileName() == null
                    ? "file" : resolved.getFileName().toString();
                validateAttachmentExtension(filename, line);
                try {
                    bytes = Files.readAllBytes(resolved);
                } catch (IOException e) {
                    throw errorAt("ファイルを読めません: " + text,
                        line);
                }
            } else {
                throw errorAt("画像または音声ファイルを指定してください。",
                    line);
            }
            if (bytes.length > 1048576) {
                throw errorAt("ファイルは1048576バイトまでです。", line);
            }
            return "data:" + contentTypeFor(filename) + ";base64,"
                + java.util.Base64.getEncoder().encodeToString(bytes);
        }

        private Object restFormMultipart(String path,
                Map<String, Object> fields, String fileField,
                AttachmentFile file) {
            String boundary = "sabalang-"
                + java.util.UUID.randomUUID().toString();
            ByteArrayOutputStream body = new ByteArrayOutputStream();
            try {
                for (Map.Entry<String, Object> entry
                        : fields.entrySet()) {
                    if (entry.getValue() == null) {
                        continue;
                    }
                    body.write(("--" + boundary + "\r\n"
                        + "Content-Disposition: form-data; name=\""
                        + entry.getKey() + "\"\r\n\r\n"
                        + toText(entry.getValue()) + "\r\n")
                        .getBytes(StandardCharsets.UTF_8));
                }
                String safeName = file.filename.replace("\\", "_")
                    .replace("\"", "_").replace("\r", "_")
                    .replace("\n", "_");
                body.write(("--" + boundary + "\r\n"
                    + "Content-Disposition: form-data; name=\""
                    + fileField + "\"; filename=\"" + safeName
                    + "\"\r\nContent-Type: " + file.contentType
                    + "\r\n\r\n").getBytes(StandardCharsets.UTF_8));
                body.write(file.bytes);
                body.write(("\r\n--" + boundary + "--\r\n")
                    .getBytes(StandardCharsets.UTF_8));
            } catch (IOException e) {
                throw new SabaError(
                    "送信内容を組み立てられませんでした。");
            }
            HttpRequest request = HttpRequest.newBuilder()
                .uri(URI.create(API_BASE + path))
                .timeout(Duration.ofSeconds(60))
                .header("Authorization", "Bot " + token)
                .header("User-Agent",
                    "DiscordBot (sabalang-java, 1.0)")
                .header("Content-Type",
                    "multipart/form-data; boundary=" + boundary)
                .POST(HttpRequest.BodyPublishers.ofByteArray(
                    body.toByteArray()))
                .build();
            try {
                HttpResponse<String> response = http.send(request,
                    HttpResponse.BodyHandlers.ofString(
                        StandardCharsets.UTF_8));
                int status = response.statusCode();
                String text = response.body() == null
                    ? "" : response.body();
                if (status < 200 || status >= 300) {
                    throw new SabaError("Discord APIエラー（HTTP "
                        + status + "）");
                }
                return text.trim().isEmpty()
                    ? null : Json.parse(text);
            } catch (IOException e) {
                throw new SabaError("Discord APIへ接続できません: "
                    + e.getMessage());
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
                throw new SabaError(
                    "Discord APIの呼び出しを中断しました。");
            }
        }

        private Map<String, Object> syntheticAction(
                Map<String, Object> options) {
            Map<String, Object> action =
                new LinkedHashMap<String, Object>();
            action.put("kind", "send");
            String text = !str(options, "content").isEmpty()
                ? str(options, "content") : str(options, "text");
            action.put("text", text);
            for (String key : Arrays.asList("embeds", "buttons",
                    "selects", "poll", "layout")) {
                if (options.get(key) != null) {
                    action.put(key, options.get(key));
                }
            }
            Map<String, Object> payload =
                new LinkedHashMap<String, Object>();
            for (String key : Arrays.asList("attachments",
                    "clear_attachments", "stickers", "media_urls",
                    "reference", "silent", "allow_mentions",
                    "allow_targets", "pages", "layout", "timeout",
                    "owner_only")) {
                if (options.get(key) != null) {
                    payload.put(key, options.get(key));
                }
            }
            action.put("payload", payload);
            return action;
        }

        private Map<String, Object> sentRecord(
                Map<String, Object> raw, Map<String, Object> action,
                String channelId) {
            if (raw != null && !toText(raw.get("id")).isEmpty()) {
                Map<String, Object> record = messageRecord(raw);
                cacheMessage(raw);
                return record;
            }
            Map<String, Object> record =
                new LinkedHashMap<String, Object>();
            record.put("id", "");
            record.put("content", toText(action.get("text")));
            record.put("channel_id", channelId == null
                ? "" : channelId);
            record.put("embeds", list(action, "embeds"));
            Map<String, Object> payload = obj(action.get("payload"));
            record.put("attachments", payload == null
                ? new ArrayList<Object>()
                : list(payload, "attachments"));
            return record;
        }

        private void cacheMessage(Map<String, Object> raw) {
            if (raw != null && !toText(raw.get("id")).isEmpty()) {
                messageCache.put(toText(raw.get("id")), raw);
                if (messageCache.size() > 2000) {
                    messageCache.clear();
                    messageCache.put(toText(raw.get("id")), raw);
                }
            }
        }

        @Override
        public void flushActions() {
            if (currentHolder != null) {
                executeChannelActions(currentHolder,
                    vm.drainActions());
            }
        }

        @Override
        public Map<String, Object> hostMessage(
                Map<String, Object> action,
                Map<String, Object> context) {
            String kind = str(action, "kind");
            try {
                if (currentState != null
                        && ("reply".equals(kind)
                            || "followup".equals(kind)
                            || "update".equals(kind))) {
                    InteractionState state = currentState;
                    EventContext holder = currentHolder;
                    Map<String, Object> data = "update".equals(kind)
                        ? editPayload(action) : discordPayload(action);
                    if (Boolean.TRUE.equals(action.get("ephemeral"))
                            && !"update".equals(kind)) {
                        addFlags(data, 64);
                    }
                    if (!state.responded) {
                        interactionCallbackMessage(state,
                            "update".equals(kind) ? 7 : 4, data,
                            action);
                        Map<String, Object> original = obj(restQuiet(
                            "GET", "/webhooks/" + segment(appId)
                                + "/" + segment(state.token)
                                + "/messages/@original", null));
                        registerComponentMessage(action,
                            state.channelId, original == null ? null
                                : toText(original.get("id")),
                            holder == null ? state.userId
                                : holder.userId);
                        return sentRecord(original, action,
                            state.channelId);
                    }
                    if (state.deferred && !state.deferredUpdate
                            && !state.originalEdited
                            && !"update".equals(kind)) {
                        keepLayoutFlags(data);
                        if (actionLayout(action) != null) {
                            data.put("content", null);
                            data.put("embeds",
                                new ArrayList<Object>());
                        }
                        Map<String, Object> sent = obj(restMessage(
                            "PATCH", "/webhooks/" + segment(appId)
                                + "/" + segment(state.token)
                                + "/messages/@original", data,
                            action));
                        state.originalEdited = true;
                        return sentRecord(sent, action,
                            state.channelId);
                    }
                    if ("update".equals(kind)
                            && isSnowflake(state.channelId)
                            && isSnowflake(state.messageId)) {
                        Map<String, Object> sent = obj(restMessage(
                            "PATCH", "/channels/"
                                + segment(state.channelId)
                                + "/messages/"
                                + segment(state.messageId), data,
                            action));
                        return sentRecord(sent, action,
                            state.channelId);
                    }
                    Map<String, Object> sent = obj(restMessage(
                        "POST", "/webhooks/" + segment(appId) + "/"
                            + segment(state.token) + "?wait=true",
                        data, action));
                    registerComponentMessage(action, state.channelId,
                        sent == null ? null : toText(sent.get("id")),
                        holder == null ? state.userId : holder.userId);
                    return sentRecord(sent, action, state.channelId);
                }
                if (currentHolder != null) {
                    String channelId = toText(action.get("channel"));
                    if (!isSnowflake(channelId)) {
                        channelId = currentHolder.channelId;
                    }
                    if (!isSnowflake(channelId)) {
                        return null;
                    }
                    Map<String, Object> data = discordPayload(action);
                    if ("reply".equals(kind)
                            && currentHolder.messageId != null
                            && !data.containsKey("message_reference")) {
                        Map<String, Object> reference =
                            new LinkedHashMap<String, Object>();
                        reference.put("message_id",
                            currentHolder.messageId);
                        reference.put("fail_if_not_exists",
                            Boolean.FALSE);
                        data.put("message_reference", reference);
                    }
                    Map<String, Object> sent = obj(restMessage(
                        "POST", "/channels/" + segment(channelId)
                            + "/messages", data, action));
                    registerComponentMessage(action, channelId,
                        sent == null ? null : toText(sent.get("id")),
                        currentHolder.userId);
                    return sentRecord(sent, action, channelId);
                }
            } catch (RuntimeException e) {
                logError("エラー: " + e.getMessage());
                return sentRecord(null, action,
                    currentHolder == null ? null
                        : currentHolder.channelId);
            }
            return null;
        }

        @Override
        public Object hostCall(String name, List<Object> args,
                Map<String, Object> context, int line) {
            String guildId = guildIdFor(args, context, 0);
            String channelId = channelIdFor(args, context, 0);
            Map<String, Object> options = optionsAt(args,
                args == null ? 0 : args.size() - 1);
            switch (name) {
                case "local_file":
                    return localFileDescriptor(
                        toText(argAt(args, 0)), false, line);
                case "spoiler_file":
                    return localFileDescriptor(
                        toText(argAt(args, 0)), true, line);
                case "download_attachment":
                    return downloadAttachment(args, line);
                case "find_channel":
                case "find_thread": {
                    String wanted = toText(argAt(args, 1));
                    if (isSnowflake(idOf(argAt(args, 1)))) {
                        Map<String, Object> raw = obj(restQuiet("GET",
                            "/channels/" + segment(idOf(
                                argAt(args, 1))), null));
                        return raw == null ? null
                            : channelRecord(raw, guildId);
                    }
                    List<Object> channels = recordList(restList(
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/channels"),
                        "channel", guildId);
                    List<Object> found = filterSearch(channels,
                        wanted);
                    return found.isEmpty() ? null : found.get(0);
                }
                case "find_role": {
                    List<Object> roles = recordList(restList(
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/roles"),
                        "role", guildId);
                    List<Object> found = filterSearch(roles,
                        toText(argAt(args, 1)));
                    return found.isEmpty() ? null : found.get(0);
                }
                case "find_member":
                case "fetch_member": {
                    String wanted = idOf(argAt(args, 1));
                    if (isSnowflake(wanted)) {
                        Map<String, Object> raw = obj(restQuiet("GET",
                            "/guilds/" + segment(requireId(guildId,
                                "サーバー", line)) + "/members/"
                                + segment(wanted), null));
                        return raw == null ? null
                            : memberRecord(guildId, raw, null);
                    }
                    List<Object> members = searchMembers(guildId,
                        toText(argAt(args, 1)), 1, line);
                    return members.isEmpty() ? null : members.get(0);
                }
                case "search_members":
                    return searchMembers(guildId,
                        toText(argAt(args, 1)), 100, line);
                case "list_members": {
                    Map<String, Object> params =
                        new LinkedHashMap<String, Object>();
                    params.put("limit", Double.valueOf(1000));
                    return recordList(restList("/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/members" + queryString(params)),
                        "member", guildId);
                }
                case "role_members": {
                    String roleId = requireId(idOf(argAt(args, 1)),
                        "ロール", line);
                    List<Object> members = recordList(restList(
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line))
                            + "/members?limit=1000"),
                        "member", guildId);
                    List<Object> out = new ArrayList<Object>();
                    for (Object value : members) {
                        Map<String, Object> member = obj(value);
                        if (member != null && list(member, "role_ids")
                                .contains(roleId)) {
                            out.add(member);
                        }
                    }
                    return out;
                }
                case "list_roles":
                    return recordList(restList("/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/roles"), "role", guildId);
                case "search_roles":
                    return filterSearch(recordList(restList(
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/roles"),
                        "role", guildId), argAt(args, 1));
                case "list_channels":
                    return recordList(restList("/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/channels"), "channel", guildId);
                case "search_channels":
                    return filterSearch(recordList(restList(
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/channels"),
                        "channel", guildId), argAt(args, 1));
                case "list_categories": {
                    List<Object> channels = recordList(restList(
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/channels"),
                        "channel", guildId);
                    List<Object> out = new ArrayList<Object>();
                    for (Object value : channels) {
                        Map<String, Object> channel = obj(value);
                        if (channel != null && "category".equals(
                                str(channel, "type"))) {
                            out.add(channel);
                        }
                    }
                    return out;
                }
                case "fetch_message": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    String messageId = requireId(idOf(argAt(args, 1)),
                        "メッセージ", line);
                    Map<String, Object> raw = obj(rest("GET",
                        "/channels/" + segment(requireId(
                            targetChannel, "チャンネル", line))
                            + "/messages/" + segment(messageId),
                        null));
                    cacheMessage(raw);
                    return messageRecord(raw);
                }
                case "fetch_messages":
                case "search_messages": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    int limit = (int) Math.min(Math.max(
                        asFloat(options.get("limit")) == 0 ? 50
                            : asFloat(options.get("limit")), 1), 100);
                    List<Object> messages = recordList(restList(
                        "/channels/" + segment(requireId(
                            targetChannel, "チャンネル", line))
                            + "/messages?limit=" + limit),
                        "message", guildId);
                    return "search_messages".equals(name)
                        ? filterSearch(messages, argAt(args, 1))
                        : messages;
                }
                case "first_attachment": {
                    Map<String, Object> message = obj(argAt(args, 0));
                    List<Object> attachments = list(message,
                        "attachments");
                    return attachments.isEmpty() ? null
                        : attachments.get(0);
                }
                case "purge_messages":
                    return purgeMessages(args, context, line);
                case "create_channel":
                    return createChannel(args, context, line);
                case "create_role": {
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("name", toText(argAt(args, 1)));
                    if (options.get("permissions") != null) {
                        body.put("permissions", permissionBitsValue(
                            options.get("permissions"), line));
                    }
                    if (options.get("color") != null) {
                        body.put("color", colorValue(
                            options.get("color"), line));
                    }
                    body.put("hoist", Boolean.TRUE.equals(
                        options.get("hoist")));
                    body.put("mentionable", Boolean.TRUE.equals(
                        options.get("mentionable")));
                    Map<String, Object> raw = obj(rest("POST",
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/roles", body));
                    return roleRecord(raw);
                }
                case "create_dm":
                case "open_dm": {
                    String userId = requireId(idOf(argAt(args, 0)),
                        "ユーザー", line);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("recipient_id", userId);
                    Map<String, Object> raw = obj(rest("POST",
                        "/users/@me/channels", body));
                    return channelRecord(raw, null);
                }
                case "create_invite": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    for (String key : Arrays.asList("max_age",
                            "max_uses", "temporary", "unique",
                            "target_type", "target_user_id",
                            "target_application_id")) {
                        if (options.get(key) != null) {
                            body.put(key, options.get(key));
                        }
                    }
                    Map<String, Object> raw = obj(rest("POST",
                        "/channels/" + segment(requireId(
                            targetChannel, "チャンネル", line))
                            + "/invites", body));
                    return inviteRecord(raw);
                }
                case "list_invites": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    String path = isSnowflake(targetChannel)
                            && obj(argAt(args, 0)) != null
                            && "channel".equals(str(obj(argAt(args, 0)),
                                "kind"))
                        ? "/channels/" + segment(targetChannel)
                            + "/invites"
                        : "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/invites";
                    return recordList(restList(path), "invite",
                        guildId);
                }
                case "create_webhook": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("name", toText(argAt(args, 1)));
                    if (options.get("avatar") != null) {
                        body.put("avatar", dataUriFor(options, line,
                            "avatar", "image", "url", "path"));
                    }
                    return cloneValue(rest("POST", "/channels/"
                        + segment(requireId(targetChannel,
                            "チャンネル", line)) + "/webhooks",
                        body));
                }
                case "list_webhooks": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    String path = isSnowflake(guildId)
                            && !isSnowflake(targetChannel)
                        ? "/guilds/" + segment(guildId) + "/webhooks"
                        : "/channels/" + segment(requireId(
                            targetChannel, "チャンネル", line))
                            + "/webhooks";
                    return cloneValue(restList(path));
                }
                case "create_thread": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("name", toText(argAt(args, 1)));
                    body.put("auto_archive_duration",
                        options.get("auto_archive_minutes") != null
                            ? options.get("auto_archive_minutes")
                            : Double.valueOf(1440));
                    if (options.get("type") != null) {
                        body.put("type", options.get("type"));
                    }
                    if (options.get("invitable") != null) {
                        body.put("invitable",
                            options.get("invitable"));
                    }
                    if (options.get("slowmode") != null) {
                        body.put("rate_limit_per_user",
                            options.get("slowmode"));
                    }
                    String messageId = idOf(options.get("message"));
                    String path = isSnowflake(messageId)
                        ? "/channels/" + segment(requireId(
                            targetChannel, "チャンネル", line))
                            + "/messages/" + segment(messageId)
                            + "/threads"
                        : "/channels/" + segment(requireId(
                            targetChannel, "チャンネル", line))
                            + "/threads";
                    Map<String, Object> raw = obj(rest("POST", path,
                        body));
                    return channelRecord(raw, guildId);
                }
                case "create_forum_post": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    Map<String, Object> action =
                        syntheticAction(options);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("name", toText(argAt(args, 1)));
                    body.put("auto_archive_duration",
                        options.get("auto_archive_minutes") != null
                            ? options.get("auto_archive_minutes")
                            : Double.valueOf(1440));
                    if (options.get("tags") != null) {
                        body.put("applied_tags", options.get("tags"));
                    }
                    body.put("message", discordPayload(action));
                    Map<String, Object> raw = obj(restMessage(
                        "POST", "/channels/" + segment(requireId(
                            targetChannel, "チャンネル", line))
                            + "/threads", body, action));
                    return channelRecord(raw, guildId);
                }
                case "list_threads": {
                    Map<String, Object> raw = obj(rest("GET",
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/threads/active",
                        null));
                    return recordList(list(raw, "threads"),
                        "thread", guildId);
                }
                case "create_forum_tag":
                case "list_forum_tags": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    Map<String, Object> raw = obj(rest("GET",
                        "/channels/" + segment(requireId(
                            targetChannel, "チャンネル", line)),
                        null));
                    List<Object> tags = list(raw, "available_tags");
                    if ("list_forum_tags".equals(name)) {
                        return cloneValue(tags);
                    }
                    Map<String, Object> tag =
                        new LinkedHashMap<String, Object>();
                    tag.put("name", toText(argAt(args, 1)));
                    if (options.get("emoji") != null) {
                        Map<String, Object> emoji =
                            obj(options.get("emoji"));
                        if (emoji != null
                                && isSnowflake(idOf(emoji))) {
                            tag.put("emoji_id", idOf(emoji));
                        } else {
                            tag.put("emoji_name",
                                toText(options.get("emoji")));
                        }
                    }
                    tag.put("moderated", Boolean.TRUE.equals(
                        options.get("moderated")));
                    List<Object> updated = new ArrayList<Object>(tags);
                    updated.add(tag);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("available_tags", updated);
                    Map<String, Object> changed = obj(rest("PATCH",
                        "/channels/" + segment(targetChannel), body));
                    List<Object> changedTags = list(changed,
                        "available_tags");
                    return changedTags.isEmpty() ? tag
                        : changedTags.get(changedTags.size() - 1);
                }
                case "start_stage": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("channel_id", requireId(targetChannel,
                        "チャンネル", line));
                    body.put("topic", toText(argAt(args, 1)));
                    body.put("privacy_level",
                        options.get("privacy_level") != null
                            ? options.get("privacy_level")
                            : Double.valueOf(2));
                    return cloneValue(rest("POST", "/stage-instances",
                        body));
                }
                case "stage_instance": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    return cloneValue(restQuiet("GET",
                        "/stage-instances/" + segment(requireId(
                            targetChannel, "チャンネル", line)),
                        null));
                }
                case "create_scheduled_event": {
                    Map<String, Object> body =
                        scheduledEventBody(options, line);
                    if (body.get("name") == null) {
                        body.put("name", toText(argAt(args, 1)));
                    }
                    return cloneValue(rest("POST", "/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/scheduled-events", body));
                }
                case "list_scheduled_events":
                    return cloneValue(restList("/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/scheduled-events"));
                case "find_scheduled_event": {
                    String eventId = requireId(idOf(argAt(args, 1)),
                        "イベント", line);
                    return cloneValue(restQuiet("GET", "/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/scheduled-events/" + segment(eventId),
                        null));
                }
                case "fetch_audit_logs": {
                    Map<String, Object> params =
                        new LinkedHashMap<String, Object>();
                    params.put("limit", options.get("limit") == null
                        ? Double.valueOf(50) : options.get("limit"));
                    if (options.get("action_type") != null) {
                        params.put("action_type",
                            options.get("action_type"));
                    }
                    if (options.get("user") != null) {
                        params.put("user_id",
                            idOf(options.get("user")));
                    }
                    return cloneValue(rest("GET", "/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/audit-logs" + queryString(params),
                        null));
                }
                case "create_automod_rule": {
                    Map<String, Object> body =
                        automodRuleBody(options, line);
                    if (body.get("name") == null) {
                        body.put("name", toText(argAt(args, 1)));
                    }
                    return cloneValue(rest("POST", "/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/auto-moderation/rules", body));
                }
                case "list_automod_rules":
                    return cloneValue(restList("/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/auto-moderation/rules"));
                case "create_emoji": {
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("name", toText(argAt(args, 1)));
                    body.put("image", dataUriFor(options, line,
                        "image", "url", "path", "file"));
                    if (options.get("roles") != null) {
                        body.put("roles", options.get("roles"));
                    }
                    Map<String, Object> raw = obj(rest("POST",
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/emojis", body));
                    return emojiRecord(raw);
                }
                case "list_emojis":
                    return recordList(restList("/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/emojis"), "emoji", guildId);
                case "find_emoji": {
                    String emojiId = idOf(argAt(args, 1));
                    if (isSnowflake(emojiId)) {
                        Map<String, Object> raw = obj(restQuiet("GET",
                            "/guilds/" + segment(requireId(guildId,
                                "サーバー", line)) + "/emojis/"
                                + segment(emojiId), null));
                        return raw == null ? null : emojiRecord(raw);
                    }
                    List<Object> found = filterSearch(recordList(
                        restList("/guilds/" + segment(guildId)
                            + "/emojis"), "emoji", guildId),
                        argAt(args, 1));
                    return found.isEmpty() ? null : found.get(0);
                }
                case "create_sticker": {
                    Object fileValue = options.get("file") != null
                        ? options.get("file") : options.get("path");
                    AttachmentFile file = resolveAttachment(
                        fileValue, line);
                    Map<String, Object> fields =
                        new LinkedHashMap<String, Object>();
                    fields.put("name", toText(argAt(args, 1)));
                    fields.put("description",
                        toText(options.get("description")));
                    fields.put("tags", toText(options.get("tags")));
                    Map<String, Object> raw = obj(restFormMultipart(
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/stickers",
                        fields, "file", file));
                    return stickerRecord(raw);
                }
                case "list_stickers":
                    return recordList(restList("/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/stickers"), "sticker", guildId);
                case "find_sticker": {
                    String stickerId = idOf(argAt(args, 1));
                    if (isSnowflake(stickerId)) {
                        Map<String, Object> raw = obj(restQuiet("GET",
                            "/guilds/" + segment(requireId(guildId,
                                "サーバー", line)) + "/stickers/"
                                + segment(stickerId), null));
                        return raw == null ? null
                            : stickerRecord(raw);
                    }
                    List<Object> found = filterSearch(recordList(
                        restList("/guilds/" + segment(guildId)
                            + "/stickers"), "sticker", guildId),
                        argAt(args, 1));
                    return found.isEmpty() ? null : found.get(0);
                }
                case "create_soundboard_sound": {
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("name", toText(argAt(args, 1)));
                    body.put("sound", dataUriFor(options, line,
                        "sound", "file", "path", "url"));
                    if (options.get("volume") != null) {
                        body.put("volume", options.get("volume"));
                    }
                    if (options.get("emoji") != null) {
                        String emojiId = idOf(options.get("emoji"));
                        if (isSnowflake(emojiId)) {
                            body.put("emoji_id", emojiId);
                        } else {
                            body.put("emoji_name",
                                toText(options.get("emoji")));
                        }
                    }
                    return cloneValue(rest("POST", "/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/soundboard-sounds", body));
                }
                case "list_soundboard_sounds":
                    return cloneValue(restList("/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/soundboard-sounds"));
                case "find_soundboard_sound": {
                    String soundId = requireId(idOf(argAt(args, 1)),
                        "サウンド", line);
                    return cloneValue(restQuiet("GET", "/guilds/"
                        + segment(requireId(guildId, "サーバー", line))
                        + "/soundboard-sounds/" + segment(soundId),
                        null));
                }
                case "reaction_users":
                case "list_reaction_users": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    String messageId = requireId(idOf(argAt(args, 1)),
                        "メッセージ", line);
                    Object emoji = argAt(args, 2);
                    List<Object> users = restList("/channels/"
                        + segment(requireId(targetChannel,
                            "チャンネル", line)) + "/messages/"
                        + segment(messageId) + "/reactions/"
                        + emojiSegment(emoji) + "?limit=100");
                    List<Object> out = new ArrayList<Object>();
                    for (Object value : users) {
                        Map<String, Object> user = obj(value);
                        if (user != null) {
                            out.add(userMap(user, null));
                        }
                    }
                    return out;
                }
                case "list_channel_overwrites": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    Map<String, Object> raw = obj(rest("GET",
                        "/channels/" + segment(requireId(
                            targetChannel, "チャンネル", line)),
                        null));
                    return channelRecord(raw, guildId)
                        .get("overwrites");
                }
                case "guild_emoji":
                case "emoji_mention": {
                    Object value = argAt(args, 0);
                    Map<String, Object> map = obj(value);
                    if (map != null) {
                        return emojiRecord(map).get("mention");
                    }
                    return toText(value);
                }
                default:
                    throw errorAt("未対応のホスト組み込みです: "
                        + name, line);
            }
        }

        private List<Object> searchMembers(String guildId,
                String query, int limit, int line) {
            Map<String, Object> params =
                new LinkedHashMap<String, Object>();
            params.put("query", query);
            params.put("limit", Double.valueOf(limit));
            return recordList(restList("/guilds/"
                + segment(requireId(guildId, "サーバー", line))
                + "/members/search" + queryString(params)),
                "member", guildId);
        }

        private Object downloadAttachment(List<Object> args,
                int line) {
            Object source = argAt(args, 0);
            String dest = toText(argAt(args, 1));
            Map<String, Object> options = optionsAt(args, 2);
            Path resolved = validateLocalPath(dest, line);
            String filename = resolved.getFileName() == null
                ? "file" : resolved.getFileName().toString();
            validateAttachmentExtension(filename, line);
            List<Object> extensions = list(options, "extensions");
            if (!extensions.isEmpty()) {
                boolean ok = false;
                for (Object item : extensions) {
                    if (fileExtension(filename).equals(toText(item)
                            .replace(".", "").toLowerCase(
                                java.util.Locale.ROOT))) {
                        ok = true;
                    }
                }
                if (!ok) {
                    throw errorAt("保存できる拡張子ではありません: "
                        + filename, line);
                }
            }
            if (Files.exists(resolved)
                    && !Boolean.TRUE.equals(
                        options.get("overwrite"))) {
                throw errorAt("保存先ファイルが既にあります: "
                    + dest, line);
            }
            AttachmentFile file = resolveAttachment(source, line);
            long maxSize = options.get("max_size") == null
                ? 10000000L : (long) asFloat(options.get("max_size"));
            if (file.bytes.length > maxSize) {
                throw errorAt("添付ファイルが上限を超えています。",
                    line);
            }
            try {
                if (resolved.getParent() != null) {
                    Files.createDirectories(resolved.getParent());
                }
                Files.write(resolved, file.bytes);
            } catch (IOException e) {
                throw errorAt("添付ファイルを保存できませんでした。",
                    line);
            }
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            out.put("path", dest);
            out.put("filename", filename);
            out.put("size", Double.valueOf(file.bytes.length));
            return out;
        }

        private Object purgeMessages(List<Object> args,
                Map<String, Object> context, int line) {
            String channelId = channelIdFor(args, context, 0);
            Map<String, Object> options = optionsAt(args,
                args == null ? 0 : args.size() - 1);
            int limit = (int) Math.min(Math.max(
                asFloat(argAt(args, 1)) == 0
                    ? asFloat(options.get("limit")) == 0 ? 50
                        : asFloat(options.get("limit"))
                    : asFloat(argAt(args, 1)), 1), 100);
            List<Object> rawList = restList("/channels/"
                + segment(requireId(channelId, "チャンネル", line))
                + "/messages?limit=" + limit);
            List<Object> ids = new ArrayList<Object>();
            long cutoff = System.currentTimeMillis()
                - 14L * 24 * 3600 * 1000;
            for (Object value : rawList) {
                Map<String, Object> raw = obj(value);
                if (raw == null) {
                    continue;
                }
                long snowflake;
                try {
                    snowflake = Long.parseUnsignedLong(
                        toText(raw.get("id")));
                } catch (NumberFormatException e) {
                    continue;
                }
                long created = (snowflake >> 22) + 1420070400000L;
                if (created >= cutoff) {
                    ids.add(toText(raw.get("id")));
                }
            }
            if (ids.size() == 1) {
                rest("DELETE", "/channels/" + segment(channelId)
                    + "/messages/" + segment(toText(ids.get(0))),
                    null);
            } else if (ids.size() > 1) {
                Map<String, Object> body =
                    new LinkedHashMap<String, Object>();
                body.put("messages", ids);
                rest("POST", "/channels/" + segment(channelId)
                    + "/messages/bulk-delete", body);
            }
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            out.put("deleted", Double.valueOf(ids.size()));
            out.put("count", Double.valueOf(ids.size()));
            return out;
        }

        private Object createChannel(List<Object> args,
                Map<String, Object> context, int line) {
            String guildId = guildIdFor(args, context, 0);
            Map<String, Object> options = optionsAt(args, 2);
            Map<String, Object> body = new LinkedHashMap<String, Object>();
            body.put("name", toText(argAt(args, 1)));
            String type = str(options, "type");
            Map<String, Integer> types =
                new LinkedHashMap<String, Integer>();
            types.put("text", 0);
            types.put("voice", 2);
            types.put("category", 4);
            types.put("announcement", 5);
            types.put("stage", 13);
            types.put("forum", 15);
            types.put("media", 16);
            body.put("type", Double.valueOf(types.containsKey(type)
                ? types.get(type) : 0));
            if (options.get("topic") != null) {
                body.put("topic", toText(options.get("topic")));
            }
            String parent = idOf(options.get("category") != null
                ? options.get("category") : options.get("parent"));
            if (isSnowflake(parent)) {
                body.put("parent_id", parent);
            }
            if (options.get("position") != null) {
                body.put("position", options.get("position"));
            }
            if (options.get("slowmode") != null) {
                body.put("rate_limit_per_user",
                    options.get("slowmode"));
            }
            if (options.get("nsfw") != null) {
                body.put("nsfw", options.get("nsfw"));
            }
            if (options.get("bitrate") != null) {
                body.put("bitrate", options.get("bitrate"));
            }
            if (options.get("user_limit") != null) {
                body.put("user_limit", options.get("user_limit"));
            }
            Map<String, Object> raw = obj(rest("POST", "/guilds/"
                + segment(requireId(guildId, "サーバー", line))
                + "/channels", body));
            if (raw != null && !toText(raw.get("id")).isEmpty()) {
                Map<String, Object> copy =
                    new LinkedHashMap<String, Object>(raw);
                copy.put("guild_id", guildId);
                channelCache.put(toText(raw.get("id")), copy);
            }
            return channelRecord(raw, guildId);
        }

        private Map<String, Object> scheduledEventBody(
                Map<String, Object> options, int line) {
            Map<String, Object> body = new LinkedHashMap<String, Object>();
            for (String key : Arrays.asList("name", "description",
                    "privacy_level", "scheduled_start_time",
                    "scheduled_end_time", "start_at", "end_at",
                    "entity_type", "channel_id", "image")) {
                if (options.get(key) != null) {
                    body.put(key, options.get(key));
                }
            }
            if (body.containsKey("start_at")) {
                body.put("scheduled_start_time",
                    body.remove("start_at"));
            }
            if (body.containsKey("end_at")) {
                body.put("scheduled_end_time", body.remove("end_at"));
            }
            if (options.get("channel") != null) {
                body.put("channel_id", idOf(options.get("channel")));
            }
            if (options.get("location") != null) {
                Map<String, Object> metadata =
                    new LinkedHashMap<String, Object>();
                metadata.put("location",
                    toText(options.get("location")));
                body.put("entity_metadata", metadata);
                if (body.get("entity_type") == null) {
                    body.put("entity_type", Double.valueOf(3));
                }
            }
            if (body.get("privacy_level") == null) {
                body.put("privacy_level", Double.valueOf(2));
            }
            if (body.get("entity_type") == null) {
                body.put("entity_type", Double.valueOf(2));
            }
            return body;
        }

        private Map<String, Object> automodRuleBody(
                Map<String, Object> options, int line) {
            Map<String, Object> body = new LinkedHashMap<String, Object>();
            for (String key : Arrays.asList("name", "event_type",
                    "trigger_type", "trigger_metadata", "actions",
                    "enabled", "exempt_roles", "exempt_channels")) {
                if (options.get(key) != null) {
                    body.put(key, cloneValue(options.get(key)));
                }
            }
            if (body.get("event_type") == null) {
                body.put("event_type", Double.valueOf(1));
            }
            if (body.get("trigger_type") == null) {
                body.put("trigger_type", Double.valueOf(1));
            }
            if (body.get("actions") == null) {
                Map<String, Object> action =
                    new LinkedHashMap<String, Object>();
                action.put("type", Double.valueOf(1));
                Map<String, Object> metadata =
                    new LinkedHashMap<String, Object>();
                metadata.put("custom_message",
                    str(options, "custom_message").isEmpty()
                        ? "AutoModによりブロックされました。"
                        : str(options, "custom_message"));
                action.put("metadata", metadata);
                body.put("actions", Arrays.asList(action));
            }
            return body;
        }

        @Override
        public void hostAction(String name, List<Object> args,
                Map<String, Object> options,
                Map<String, Object> payload,
                Map<String, Object> context, int line) {
            if (options == null) {
                options = new LinkedHashMap<String, Object>();
            }
            if (payload == null) {
                payload = new LinkedHashMap<String, Object>();
            }
            String guildId = guildIdFor(args, context, 0);
            String channelId = channelIdFor(args, context, 0);
            String reason = str(options, "reason");
            Map<String, Object> reasonBody =
                new LinkedHashMap<String, Object>();
            if (!reason.isEmpty()) {
                reasonBody.put("reason", reason);
            }
            switch (name) {
                case "leave_guild": {
                    String target = idOf(argAt(args, 0));
                    if (!isSnowflake(target)) {
                        target = guildId;
                    }
                    requireId(target, "サーバー", line);
                    if (currentHolder != null
                            && currentHolder.guildId != null
                            && !target.equals(currentHolder.guildId)) {
                        throw errorAt(
                            "leave_guild は現在処理中のサーバーだけ"
                            + "退出できます。", line);
                    }
                    if (reason.isEmpty() || reason.length() > 512) {
                        throw errorAt(
                            "leave_guild には1〜512文字の reason が"
                            + "必要です。", line);
                    }
                    rest("DELETE", "/users/@me/guilds/"
                        + segment(target), null);
                    guildIds.remove(target);
                    guildCache.remove(target);
                    guildRoles.remove(target);
                    botRoles.remove(target);
                    readyGuildIds.remove(target);
                    return;
                }
                case "kick": {
                    String userId = requireId(idOf(argAt(args, 1)),
                        "ユーザー", line);
                    rest("DELETE", "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/members/"
                        + segment(userId), reasonBody);
                    return;
                }
                case "ban": {
                    String userId = requireId(idOf(argAt(args, 1)),
                        "ユーザー", line);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>(reasonBody);
                    double days = asFloat(options.get("delete_days"));
                    if (days < 0 || days > 7 || days != Math.floor(days)) {
                        throw errorAt(
                            "delete_days は0〜7の整数です。", line);
                    }
                    body.put("delete_message_seconds",
                        Double.valueOf(days * 86400));
                    rest("PUT", "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/bans/"
                        + segment(userId), body);
                    return;
                }
                case "unban": {
                    String userId = requireId(idOf(argAt(args, 1)),
                        "ユーザー", line);
                    rest("DELETE", "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/bans/"
                        + segment(userId), reasonBody);
                    return;
                }
                case "timeout":
                case "remove_timeout": {
                    String userId = requireId(idOf(argAt(args, 1)),
                        "ユーザー", line);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>(reasonBody);
                    if ("remove_timeout".equals(name)) {
                        body.put("communication_disabled_until", null);
                    } else {
                        double minutes = asFloat(
                            options.get("minutes"))
                            + asFloat(options.get("hours")) * 60
                            + asFloat(options.get("days")) * 1440;
                        if (minutes < 1 || minutes > 28 * 1440) {
                            throw errorAt(
                                "timeout は1分〜28日です。", line);
                        }
                        body.put("communication_disabled_until",
                            Instant.now().plusSeconds(
                                (long) (minutes * 60)).toString());
                    }
                    rest("PATCH", "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/members/"
                        + segment(userId), body);
                    return;
                }
                case "add_role":
                case "remove_role": {
                    String userId = requireId(idOf(argAt(args, 1)),
                        "ユーザー", line);
                    String roleId = requireId(idOf(argAt(args, 2)),
                        "ロール", line);
                    rest("add_role".equals(name) ? "PUT" : "DELETE",
                        "/guilds/" + segment(requireId(guildId,
                            "サーバー", line)) + "/members/"
                            + segment(userId) + "/roles/"
                            + segment(roleId), reasonBody);
                    return;
                }
                case "delete_role": {
                    String roleId = requireId(idOf(argAt(args, 1)),
                        "ロール", line);
                    rest("DELETE", "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/roles/"
                        + segment(roleId), reasonBody);
                    return;
                }
                case "edit_role": {
                    String roleId = requireId(idOf(argAt(args, 1)),
                        "ロール", line);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>(reasonBody);
                    if (options.get("name") != null) {
                        String text = toText(options.get("name"));
                        if (text.isEmpty() || text.length() > 100) {
                            throw errorAt(
                                "ロール名は1〜100文字です。", line);
                        }
                        body.put("name", text);
                    }
                    if (options.get("color") != null) {
                        body.put("color", colorValue(
                            options.get("color"), line));
                    }
                    if (options.get("position") != null) {
                        double position = asFloat(
                            options.get("position"));
                        if (position < 0 || position > 1000) {
                            throw errorAt(
                                "position は0〜1000です。", line);
                        }
                        body.put("position", Double.valueOf(position));
                    }
                    for (String key : Arrays.asList("hoist",
                            "mentionable")) {
                        if (options.get(key) != null) {
                            body.put(key, options.get(key));
                        }
                    }
                    if (options.get("permissions") != null) {
                        body.put("permissions", permissionBitsValue(
                            options.get("permissions"), line));
                    }
                    rest("PATCH", "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/roles/"
                        + segment(roleId), body);
                    return;
                }
                case "delete_channel":
                case "delete_thread": {
                    String target = requireId(idOf(argAt(args, 0)),
                        "チャンネル", line);
                    rest("DELETE", "/channels/" + segment(target),
                        reasonBody);
                    channelCache.remove(target);
                    return;
                }
                case "rename_channel":
                case "set_topic":
                case "edit_channel":
                case "edit_thread": {
                    String target = requireId(idOf(argAt(args, 0)),
                        "チャンネル", line);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>(reasonBody);
                    if ("rename_channel".equals(name)) {
                        String text = toText(argAt(args, 1));
                        if (text.isEmpty() || text.length() > 100) {
                            throw errorAt(
                                "チャンネル名は1〜100文字です。", line);
                        }
                        body.put("name", text);
                    } else if ("set_topic".equals(name)) {
                        String text = toText(argAt(args, 1));
                        if (text.length() > 1024) {
                            throw errorAt(
                                "トピックは1024文字までです。", line);
                        }
                        body.put("topic", text);
                    } else {
                        if (options.get("name") != null) {
                            body.put("name",
                                toText(options.get("name")));
                        }
                        if (options.get("topic") != null) {
                            body.put("topic",
                                toText(options.get("topic")));
                        }
                        if (options.get("position") != null) {
                            body.put("position",
                                options.get("position"));
                        }
                        if (options.get("slowmode") != null) {
                            double slow = asFloat(
                                options.get("slowmode"));
                            if (slow < 0 || slow > 21600) {
                                throw errorAt(
                                    "slowmode は0〜21600秒です。",
                                    line);
                            }
                            body.put("rate_limit_per_user",
                                Double.valueOf(slow));
                        }
                        for (String key : Arrays.asList("nsfw",
                                "archived", "locked", "invitable",
                                "pinned", "require_tag")) {
                            if (options.get(key) != null) {
                                body.put(key, options.get(key));
                            }
                        }
                        String category = idOf(
                            options.get("category"));
                        if (isSnowflake(category)) {
                            body.put("parent_id", category);
                        }
                        if (options.get("auto_archive_minutes")
                                != null) {
                            double minutes = asFloat(options.get(
                                "auto_archive_minutes"));
                            if (!Arrays.asList(60.0, 1440.0, 4320.0,
                                    10080.0).contains(minutes)) {
                                throw errorAt(
                                    "auto_archive_minutes が"
                                    + "正しくありません。", line);
                            }
                            body.put("auto_archive_duration",
                                Double.valueOf(minutes));
                        }
                        if (options.get("tags") != null) {
                            body.put("applied_tags",
                                options.get("tags"));
                        }
                    }
                    Map<String, Object> raw = obj(rest("PATCH",
                        "/channels/" + segment(target), body));
                    if (raw != null) {
                        channelCache.put(target, raw);
                    }
                    return;
                }
                case "pin":
                case "unpin": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    String messageId = requireId(idOf(argAt(args, 1)),
                        "メッセージ", line);
                    rest("pin".equals(name) ? "PUT" : "DELETE",
                        "/channels/" + segment(requireId(
                            targetChannel, "チャンネル", line))
                            + "/pins/" + segment(messageId),
                        reasonBody);
                    return;
                }
                case "delete_message": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    String messageId = requireId(idOf(argAt(args, 1)),
                        "メッセージ", line);
                    double delay = asFloat(options.get("delay"));
                    if (delay < 0 || delay > 3600) {
                        throw errorAt("delay は0〜3600秒です。", line);
                    }
                    Runnable task = () -> restQuiet("DELETE",
                        "/channels/" + segment(targetChannel)
                            + "/messages/" + segment(messageId),
                        reasonBody);
                    if (delay > 0) {
                        scheduler.schedule(() -> events.execute(task),
                            (long) delay, TimeUnit.SECONDS);
                    } else {
                        task.run();
                    }
                    messageCache.remove(messageId);
                    return;
                }
                case "end_poll": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    String messageId = requireId(idOf(argAt(args, 1)),
                        "メッセージ", line);
                    rest("POST", "/channels/" + segment(requireId(
                        targetChannel, "チャンネル", line))
                        + "/polls/" + segment(messageId) + "/expire",
                        null);
                    return;
                }
                case "add_reaction":
                case "remove_reaction":
                case "remove_user_reaction": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    String messageId = requireId(idOf(argAt(args, 1)),
                        "メッセージ", line);
                    String path = "/channels/" + segment(requireId(
                        targetChannel, "チャンネル", line))
                        + "/messages/" + segment(messageId)
                        + "/reactions/" + emojiSegment(argAt(args, 2));
                    if ("add_reaction".equals(name)) {
                        rest("PUT", path + "/@me", null);
                    } else if ("remove_reaction".equals(name)) {
                        rest("DELETE", path + "/@me", null);
                    } else {
                        String userId = requireId(
                            idOf(argAt(args, 3)), "ユーザー", line);
                        rest("DELETE", path + "/" + segment(userId),
                            null);
                    }
                    return;
                }
                case "clear_reactions":
                case "clear_reaction": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    String messageId = requireId(idOf(argAt(args, 1)),
                        "メッセージ", line);
                    String path = "/channels/" + segment(requireId(
                        targetChannel, "チャンネル", line))
                        + "/messages/" + segment(messageId)
                        + "/reactions";
                    if ("clear_reaction".equals(name)) {
                        path += "/" + emojiSegment(argAt(args, 2));
                    }
                    rest("DELETE", path, null);
                    return;
                }
                case "send_dm": {
                    String userId = requireId(idOf(argAt(args, 0)),
                        "ユーザー", line);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("recipient_id", userId);
                    Map<String, Object> channel = obj(rest("POST",
                        "/users/@me/channels", body));
                    String dmId = requireId(toText(channel == null
                        ? null : channel.get("id")), "DM", line);
                    Map<String, Object> action =
                        syntheticAction(payload);
                    if (str(action, "text").isEmpty()
                            && argAt(args, 1) != null) {
                        action.put("text", toText(argAt(args, 1)));
                    }
                    restMessage("POST", "/channels/" + segment(dmId)
                        + "/messages", discordPayload(action), action);
                    return;
                }
                case "send_sticker": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    Map<String, Object> action =
                        syntheticAction(payload);
                    Map<String, Object> actionPayload =
                        obj(action.get("payload"));
                    List<Object> stickers = new ArrayList<Object>();
                    stickers.add(argAt(args, 1));
                    actionPayload.put("stickers", stickers);
                    restMessage("POST", "/channels/"
                        + segment(requireId(targetChannel,
                            "チャンネル", line)) + "/messages",
                        discordPayload(action), action);
                    return;
                }
                case "set_nickname": {
                    String userId = requireId(idOf(argAt(args, 1)),
                        "ユーザー", line);
                    String nick = toText(argAt(args, 2));
                    if (nick.length() > 32) {
                        throw errorAt(
                            "ニックネームは32文字までです。", line);
                    }
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>(reasonBody);
                    body.put("nick", nick.isEmpty() ? null : nick);
                    rest("PATCH", "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/members/"
                        + segment(userId), body);
                    return;
                }
                case "set_channel_overwrite":
                case "edit_channel_overwrite": {
                    String targetChannel = requireId(
                        idOf(argAt(args, 0)), "チャンネル", line);
                    String targetId = requireId(idOf(argAt(args, 1)),
                        "対象", line);
                    Object allow = options.get("allow");
                    Object deny = options.get("deny");
                    if (allow == null && deny == null) {
                        throw errorAt(
                            "allow か deny のどちらかが必要です。",
                            line);
                    }
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("type", "member".equals(str(options,
                        "type")) ? Double.valueOf(1)
                        : Double.valueOf(0));
                    body.put("allow", allow == null ? "0"
                        : permissionBitsValue(allow, line));
                    body.put("deny", deny == null ? "0"
                        : permissionBitsValue(deny, line));
                    rest("PUT", "/channels/" + segment(targetChannel)
                        + "/permissions/" + segment(targetId), body);
                    return;
                }
                case "clear_channel_overwrite": {
                    String targetChannel = requireId(
                        idOf(argAt(args, 0)), "チャンネル", line);
                    String targetId = requireId(idOf(argAt(args, 1)),
                        "対象", line);
                    rest("DELETE", "/channels/"
                        + segment(targetChannel) + "/permissions/"
                        + segment(targetId), reasonBody);
                    return;
                }
                case "sync_channel_permissions":
                case "lock_channel":
                case "unlock_channel": {
                    String targetChannel = requireId(
                        idOf(argAt(args, 0)), "チャンネル", line);
                    Map<String, Object> channel = obj(rest("GET",
                        "/channels/" + segment(targetChannel), null));
                    String parentId = channel == null ? ""
                        : toText(channel.get("parent_id"));
                    if ("sync_channel_permissions".equals(name)) {
                        if (!isSnowflake(parentId)) {
                            throw errorAt(
                                "親カテゴリーを確認できませんでした。",
                                line);
                        }
                        Map<String, Object> parent = obj(rest("GET",
                            "/channels/" + segment(parentId), null));
                        Map<String, Object> body =
                            new LinkedHashMap<String, Object>();
                        body.put("permission_overwrites",
                            list(parent, "permission_overwrites"));
                        rest("PATCH", "/channels/"
                            + segment(targetChannel), body);
                    } else {
                        String everyone = guildIdFor(args, context, 1);
                        if (!isSnowflake(everyone)) {
                            everyone = channel == null ? ""
                                : toText(channel.get("guild_id"));
                        }
                        requireId(everyone, "サーバー", line);
                        Map<String, Object> body =
                            new LinkedHashMap<String, Object>();
                        body.put("type", Double.valueOf(0));
                        long send = permissionBits()
                            .get("send_messages").longValue();
                        body.put("allow", "unlock_channel".equals(name)
                            ? String.valueOf(send) : "0");
                        body.put("deny", "lock_channel".equals(name)
                            ? String.valueOf(send) : "0");
                        rest("PUT", "/channels/"
                            + segment(targetChannel) + "/permissions/"
                            + segment(everyone), body);
                    }
                    return;
                }
                case "delete_invite": {
                    String code = idOf(argAt(args, 0));
                    if (code.contains("/")) {
                        code = code.substring(
                            code.lastIndexOf('/') + 1);
                    }
                    rest("DELETE", "/invites/" + segment(code),
                        reasonBody);
                    return;
                }
                case "delete_webhook":
                case "edit_webhook": {
                    String webhookId = requireId(idOf(argAt(args, 0)),
                        "Webhook", line);
                    if ("delete_webhook".equals(name)) {
                        rest("DELETE", "/webhooks/"
                            + segment(webhookId), reasonBody);
                    } else {
                        Map<String, Object> body =
                            new LinkedHashMap<String, Object>();
                        if (options.get("name") != null) {
                            body.put("name",
                                toText(options.get("name")));
                        }
                        String channel = idOf(options.get("channel"));
                        if (isSnowflake(channel)) {
                            body.put("channel_id", channel);
                        }
                        if (options.get("avatar") != null) {
                            body.put("avatar", dataUriFor(options,
                                line, "avatar", "image", "url",
                                "path"));
                        }
                        rest("PATCH", "/webhooks/"
                            + segment(webhookId), body);
                    }
                    return;
                }
                case "send_webhook": {
                    Map<String, Object> webhook = obj(argAt(args, 0));
                    String webhookId = requireId(idOf(argAt(args, 0)),
                        "Webhook", line);
                    String tokenValue = webhook == null ? ""
                        : str(webhook, "token");
                    if (tokenValue.isEmpty()) {
                        tokenValue = str(options, "token");
                    }
                    if (tokenValue.isEmpty()) {
                        throw errorAt(
                            "Webhookトークンを確認できませんでした。",
                            line);
                    }
                    Map<String, Object> action =
                        syntheticAction(payload);
                    if (str(action, "text").isEmpty()
                            && argAt(args, 1) != null) {
                        action.put("text", toText(argAt(args, 1)));
                    }
                    Map<String, Object> data = discordPayload(action);
                    String username = str(options, "username");
                    if (username.length() > 80) {
                        throw errorAt(
                            "username は80文字までです。", line);
                    }
                    if (!username.isEmpty()) {
                        data.put("username", username);
                    }
                    String avatarUrl = str(options, "avatar_url");
                    if (!avatarUrl.isEmpty()) {
                        if (!avatarUrl.startsWith("https://")) {
                            throw errorAt(
                                "avatar_url は https が必要です。",
                                line);
                        }
                        data.put("avatar_url", avatarUrl);
                    }
                    restMessage("POST", "/webhooks/"
                        + segment(webhookId) + "/"
                        + segment(tokenValue) + "?wait=true",
                        data, action);
                    return;
                }
                case "set_presence": {
                    String status = str(options, "status");
                    if (status.isEmpty()) {
                        status = toText(argAt(args, 0));
                    }
                    if (!Arrays.asList("online", "idle", "dnd",
                            "invisible", "offline").contains(status)) {
                        throw errorAt("status が正しくありません。",
                            line);
                    }
                    String activity = str(options, "activity");
                    String text = str(options, "text");
                    String url = str(options, "url");
                    if (!url.isEmpty()
                            && !"streaming".equals(activity)) {
                        throw errorAt(
                            "url は streaming のときだけ使えます。",
                            line);
                    }
                    if ("streaming".equals(activity)
                            && !url.startsWith("https://")) {
                        throw errorAt(
                            "streaming の url は https が必要です。",
                            line);
                    }
                    Map<String, Object> presence = presencePayload(
                        status, activity, text, url);
                    sendGateway(gatewayPayload(3, presence));
                    return;
                }
                case "join_thread":
                case "leave_thread": {
                    String threadId = requireId(idOf(argAt(args, 0)),
                        "スレッド", line);
                    rest("join_thread".equals(name) ? "PUT" : "DELETE",
                        "/channels/" + segment(threadId)
                            + "/thread-members/@me", null);
                    return;
                }
                case "add_thread_member":
                case "remove_thread_member": {
                    String threadId = requireId(idOf(argAt(args, 0)),
                        "スレッド", line);
                    String userId = requireId(idOf(argAt(args, 1)),
                        "ユーザー", line);
                    rest("add_thread_member".equals(name)
                            ? "PUT" : "DELETE",
                        "/channels/" + segment(threadId)
                            + "/thread-members/" + segment(userId),
                        null);
                    return;
                }
                case "archive_thread":
                case "unarchive_thread":
                case "lock_thread":
                case "unlock_thread": {
                    String threadId = requireId(idOf(argAt(args, 0)),
                        "スレッド", line);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    if (name.startsWith("archive")
                            || name.startsWith("unarchive")) {
                        body.put("archived",
                            "archive_thread".equals(name));
                    } else {
                        body.put("locked",
                            "lock_thread".equals(name));
                    }
                    rest("PATCH", "/channels/" + segment(threadId),
                        body);
                    return;
                }
                case "add_thread_tags":
                case "remove_thread_tags":
                case "set_thread_tags": {
                    String threadId = requireId(idOf(argAt(args, 0)),
                        "スレッド", line);
                    List<Object> tags = new ArrayList<Object>();
                    Object rawTags = argAt(args, 1);
                    if (asList(rawTags) != null) {
                        tags.addAll(asList(rawTags));
                    } else if (rawTags != null) {
                        tags.add(idOf(rawTags));
                    }
                    if (!"set_thread_tags".equals(name)) {
                        Map<String, Object> channel = obj(rest("GET",
                            "/channels/" + segment(threadId), null));
                        List<Object> current = new ArrayList<Object>(
                            list(channel, "applied_tags"));
                        if ("add_thread_tags".equals(name)) {
                            for (Object tag : tags) {
                                if (!current.contains(tag)) {
                                    current.add(tag);
                                }
                            }
                        } else {
                            current.removeAll(tags);
                        }
                        tags = current;
                    }
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("applied_tags", tags);
                    rest("PATCH", "/channels/" + segment(threadId),
                        body);
                    return;
                }
                case "crosspost": {
                    String targetChannel = channelIdFor(args, context,
                        0);
                    String messageId = requireId(idOf(argAt(args, 1)),
                        "メッセージ", line);
                    rest("POST", "/channels/" + segment(requireId(
                        targetChannel, "チャンネル", line))
                        + "/messages/" + segment(messageId)
                        + "/crosspost", null);
                    return;
                }
                case "edit_stage":
                case "end_stage": {
                    String targetChannel = requireId(
                        idOf(argAt(args, 0)), "チャンネル", line);
                    if ("end_stage".equals(name)) {
                        rest("DELETE", "/stage-instances/"
                            + segment(targetChannel), null);
                    } else {
                        Map<String, Object> body =
                            new LinkedHashMap<String, Object>();
                        String topic = str(options, "topic");
                        if (topic.isEmpty()) {
                            topic = toText(argAt(args, 1));
                        }
                        if (topic.isEmpty() || topic.length() > 120) {
                            throw errorAt(
                                "topic は1〜120文字です。", line);
                        }
                        body.put("topic", topic);
                        if (options.get("privacy_level") != null) {
                            body.put("privacy_level",
                                options.get("privacy_level"));
                        }
                        rest("PATCH", "/stage-instances/"
                            + segment(targetChannel), body);
                    }
                    return;
                }
                case "invite_speaker":
                case "move_to_audience": {
                    String userId = requireId(idOf(argAt(args, 1)),
                        "ユーザー", line);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("channel_id", requireId(
                        idOf(argAt(args, 0)), "チャンネル", line));
                    body.put("suppress",
                        "move_to_audience".equals(name));
                    rest("PATCH", "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/voice-states/"
                        + segment(userId), body);
                    return;
                }
                case "edit_scheduled_event":
                case "delete_scheduled_event":
                case "start_scheduled_event":
                case "end_scheduled_event":
                case "cancel_scheduled_event": {
                    String eventId = requireId(idOf(argAt(args, 1)),
                        "イベント", line);
                    String path = "/guilds/" + segment(requireId(
                        guildId, "サーバー", line))
                        + "/scheduled-events/" + segment(eventId);
                    if ("delete_scheduled_event".equals(name)
                            || "cancel_scheduled_event".equals(name)) {
                        rest("DELETE", path, null);
                    } else {
                        Map<String, Object> body =
                            scheduledEventBody(options, line);
                        if ("start_scheduled_event".equals(name)) {
                            body.put("status", Double.valueOf(2));
                        } else if ("end_scheduled_event"
                                .equals(name)) {
                            body.put("status", Double.valueOf(3));
                        }
                        rest("PATCH", path, body);
                    }
                    return;
                }
                case "edit_automod_rule":
                case "delete_automod_rule": {
                    String ruleId = requireId(idOf(argAt(args, 1)),
                        "ルール", line);
                    String path = "/guilds/" + segment(requireId(
                        guildId, "サーバー", line))
                        + "/auto-moderation/rules/" + segment(ruleId);
                    if ("delete_automod_rule".equals(name)) {
                        rest("DELETE", path, null);
                    } else {
                        rest("PATCH", path,
                            automodRuleBody(options, line));
                    }
                    return;
                }
                case "edit_guild": {
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>(reasonBody);
                    for (String key : Arrays.asList("name",
                            "description", "verification_level",
                            "default_message_notifications",
                            "explicit_content_filter",
                            "preferred_locale", "afk_timeout",
                            "system_channel_flags")) {
                        if (options.get(key) != null) {
                            body.put(key, options.get(key));
                        }
                    }
                    if (body.get("name") != null) {
                        String text = toText(body.get("name"));
                        if (text.length() < 2 || text.length() > 100) {
                            throw errorAt(
                                "サーバー名は2〜100文字です。", line);
                        }
                    }
                    rest("PATCH", "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)), body);
                    return;
                }
                case "edit_emoji":
                case "delete_emoji": {
                    String emojiId = requireId(idOf(argAt(args, 1)),
                        "絵文字", line);
                    String path = "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/emojis/"
                        + segment(emojiId);
                    if ("delete_emoji".equals(name)) {
                        rest("DELETE", path, reasonBody);
                    } else {
                        Map<String, Object> body =
                            new LinkedHashMap<String, Object>();
                        if (options.get("name") != null) {
                            body.put("name",
                                toText(options.get("name")));
                        }
                        if (options.get("roles") != null) {
                            body.put("roles", options.get("roles"));
                        }
                        rest("PATCH", path, body);
                    }
                    return;
                }
                case "edit_forum_tag":
                case "delete_forum_tag": {
                    String targetChannel = requireId(
                        idOf(argAt(args, 0)), "チャンネル", line);
                    String tagId = idOf(argAt(args, 1));
                    Map<String, Object> channel = obj(rest("GET",
                        "/channels/" + segment(targetChannel), null));
                    List<Object> updated = new ArrayList<Object>();
                    for (Object value : list(channel,
                            "available_tags")) {
                        Map<String, Object> tag = obj(value);
                        if (tag == null) {
                            continue;
                        }
                        if (tagId.equals(toText(tag.get("id")))) {
                            if ("delete_forum_tag".equals(name)) {
                                continue;
                            }
                            Map<String, Object> copy =
                                new LinkedHashMap<String, Object>(tag);
                            if (options.get("name") != null) {
                                copy.put("name",
                                    toText(options.get("name")));
                            }
                            if (options.get("moderated") != null) {
                                copy.put("moderated",
                                    options.get("moderated"));
                            }
                            updated.add(copy);
                        } else {
                            updated.add(tag);
                        }
                    }
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>();
                    body.put("available_tags", updated);
                    rest("PATCH", "/channels/" + segment(targetChannel),
                        body);
                    return;
                }
                case "edit_sticker":
                case "delete_sticker": {
                    String stickerId = requireId(idOf(argAt(args, 1)),
                        "スタンプ", line);
                    String path = "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/stickers/"
                        + segment(stickerId);
                    if ("delete_sticker".equals(name)) {
                        rest("DELETE", path, reasonBody);
                    } else {
                        Map<String, Object> body =
                            new LinkedHashMap<String, Object>();
                        for (String key : Arrays.asList("name",
                                "description", "tags")) {
                            if (options.get(key) != null) {
                                body.put(key,
                                    toText(options.get(key)));
                            }
                        }
                        rest("PATCH", path, body);
                    }
                    return;
                }
                case "edit_soundboard_sound":
                case "delete_soundboard_sound":
                case "play_soundboard_sound": {
                    String soundId = requireId(idOf(argAt(args, 1)),
                        "サウンド", line);
                    if ("play_soundboard_sound".equals(name)) {
                        String targetChannel = channelIdFor(args,
                            context, 2);
                        Map<String, Object> body =
                            new LinkedHashMap<String, Object>();
                        body.put("sound_id", soundId);
                        if (isSnowflake(guildId)) {
                            body.put("source_guild_id", guildId);
                        }
                        rest("POST", "/channels/"
                            + segment(requireId(targetChannel,
                                "チャンネル", line))
                            + "/send-soundboard-sound", body);
                        return;
                    }
                    String path = "/guilds/" + segment(requireId(
                        guildId, "サーバー", line))
                        + "/soundboard-sounds/" + segment(soundId);
                    if ("delete_soundboard_sound".equals(name)) {
                        rest("DELETE", path, reasonBody);
                    } else {
                        Map<String, Object> body =
                            new LinkedHashMap<String, Object>();
                        for (String key : Arrays.asList("name",
                                "volume", "emoji_id", "emoji_name")) {
                            if (options.get(key) != null) {
                                body.put(key, options.get(key));
                            }
                        }
                        rest("PATCH", path, body);
                    }
                    return;
                }
                case "mute_member":
                case "unmute_member":
                case "deafen_member":
                case "undeafen_member":
                case "move_member":
                case "disconnect_member": {
                    String userId = requireId(idOf(argAt(args, 1)),
                        "ユーザー", line);
                    Map<String, Object> body =
                        new LinkedHashMap<String, Object>(reasonBody);
                    if (name.startsWith("mute")
                            || name.startsWith("unmute")) {
                        body.put("mute",
                            "mute_member".equals(name));
                    } else if (name.startsWith("deafen")
                            || name.startsWith("undeafen")) {
                        body.put("deaf",
                            "deafen_member".equals(name));
                    } else if ("move_member".equals(name)) {
                        body.put("channel_id", requireId(
                            idOf(argAt(args, 2)), "チャンネル", line));
                    } else {
                        body.put("channel_id", null);
                    }
                    rest("PATCH", "/guilds/" + segment(requireId(
                        guildId, "サーバー", line)) + "/members/"
                        + segment(userId), body);
                    return;
                }
                case "purge_messages":
                    purgeMessages(args, context, line);
                    return;
                default:
                    throw errorAt("未対応のアクションです: " + name,
                        line);
            }
        }

        // 💡 音声を使うBotかどうか（IR全体を一度だけ走査する）
        private Boolean voiceUsed;
        private boolean voicePolling;

        private boolean usesVoice() {
            if (voiceUsed != null) {
                return voiceUsed.booleanValue();
            }
            String text = Json.write(vm.ir);
            boolean used = false;
            for (String name : Arrays.asList("join_voice",
                    "leave_voice", "play", "speak",
                    "pause_playback", "resume_playback",
                    "stop_playback", "start_recording",
                    "stop_recording", "tts_speakers",
                    "transcribe_file", "delete_recording",
                    "playback_end", "recording_end",
                    "transcription")) {
                if (text.contains("\"" + name + "\"")) {
                    used = true;
                }
            }
            voiceUsed = Boolean.valueOf(used);
            return used;
        }

        private boolean hasHandler(String event) {
            for (Object value : list(vm.ir, "handlers")) {
                Map<String, Object> handler = obj(value);
                if (handler != null
                        && event.equals(str(handler, "event"))) {
                    return true;
                }
            }
            return false;
        }

        // 💡 イベント開始時に音声状態を取り直す
        // 💡 取得できない場合は写しを保ち、操作時点で明示する
        private void refreshVoiceStatus(String guildId) {
            if (!usesVoice() || guildId == null
                    || !guildId.matches("[0-9]+")) {
                return;
            }
            try {
                Map<String, Object> data = vm.voiceSidecarRequest(
                    "POST", "/v1/voice", voiceMap(
                        "name", "voice_status",
                        "guild_id", guildId,
                        "channel_id", null,
                        "args", new ArrayList<Object>(),
                        "options",
                        new LinkedHashMap<String, Object>()), 0);
                if (data != null && data.containsKey("status")) {
                    synchronized (vm) {
                        vm.updateVoiceStatus(guildId,
                            data.get("status"));
                    }
                }
            } catch (RuntimeException ignored) {
                // 💡 写しを保つ
            }
        }

        // 💡 音声イベント取得スレッドを始める
        private void startVoiceEventPolling() {
            if (voicePolling
                    || (!hasHandler("playback_end")
                        && !hasHandler("recording_end")
                        && !hasHandler("transcription"))) {
                return;
            }
            voicePolling = true;
            Thread thread = new Thread(() -> {
                long since = 0;
                while (!shuttingDown) {
                    try {
                        Map<String, Object> data =
                            vm.fetchVoiceEvents(since, 20);
                        if (data != null) {
                            since = (long) asFloat(
                                data.get("next_seq"));
                            for (Object value
                                    : list(data, "events")) {
                                Map<String, Object> event =
                                    obj(value);
                                if (event == null) {
                                    continue;
                                }
                                String name = str(event, "event");
                                if (!hasHandler(name)) {
                                    continue;
                                }
                                String guildId = toText(
                                    event.get("guild_id"));
                                String channelId = toText(
                                    event.get("channel_id"));
                                EventContext holder = baseContext(
                                    guildId.isEmpty() ? null
                                        : guildId,
                                    channelId.isEmpty() ? null
                                        : channelId,
                                    null, null);
                                if (event.containsKey("track")) {
                                    holder.context.put("track",
                                        event.get("track"));
                                }
                                if (event.containsKey("recording")) {
                                    holder.context.put("recording",
                                        event.get("recording"));
                                }
                                if (event.containsKey(
                                        "transcript")) {
                                    holder.context.put("transcript",
                                        event.get("transcript"));
                                }
                                fireEvent(name, holder);
                            }
                        }
                    } catch (RuntimeException e) {
                        logError("音声イベント取得に失敗しました: "
                            + e.getMessage());
                        try {
                            Thread.sleep(5000);
                        } catch (InterruptedException interrupted) {
                            Thread.currentThread().interrupt();
                            return;
                        }
                    }
                }
            });
            thread.setDaemon(true);
            thread.start();
        }

        // 📌 Gatewayイベント配線
        private void fireEvent(String event, EventContext holder) {
            boolean any = false;
            for (Object value : list(vm.ir, "handlers")) {
                Map<String, Object> handler = obj(value);
                if (handler != null
                        && event.equals(str(handler, "event"))) {
                    any = true;
                }
            }
            if (!any) {
                return;
            }
            refreshVoiceStatus(holder.guildId);
            List<Object> actions;
            synchronized (vm) {
                currentHolder = holder;
                currentState = null;
                currentActor = null;
                vm.beginInvocation();
                try {
                    for (Object value : list(vm.ir, "handlers")) {
                        Map<String, Object> handler = obj(value);
                        if (handler == null
                                || !event.equals(
                                    str(handler, "event"))) {
                            continue;
                        }
                        if (!handlerAllowed(handler, holder.guildId,
                                holder.userId, event)) {
                            continue;
                        }
                        vm.runHandlerDecl(handler, holder.context);
                    }
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                }
                actions = vm.drainActions();
                currentHolder = null;
            }
            executeChannelActions(holder, actions);
            armReminders(holder);
        }

        private EventContext eventHolder(String guildId,
                String channelId, Map<String, Object> user,
                Map<String, Object> member) {
            return baseContext(guildId, channelId, user, member);
        }

        private void dispatchGateway(String event,
                Map<String, Object> payload, long epoch) {
            try {
                switch (event) {
                    case "READY":
                        onReady(payload, epoch);
                        return;
                    case "RESUMED": {
                        log("Discordへ再接続しました。");
                        EventContext holder = eventHolder(null, null,
                            botUserId == null ? null
                                : idOnlyUserMap(botUserId), null);
                        fireEvent("reconnect", holder);
                        return;
                    }
                    case "GUILD_CREATE": {
                        String guildId = toText(payload.get("id"));
                        boolean known = readyGuildIds.contains(guildId)
                            || guildCache.containsKey(guildId);
                        cacheGuild(payload);
                        readyGuildIds.add(guildId);
                        if (readyReceived && !known) {
                            EventContext holder = eventHolder(guildId,
                                null, null, null);
                            holder.context.put("guild",
                                guildRecord(guildId));
                            fireEvent("guild_join", holder);
                        }
                        return;
                    }
                    case "GUILD_DELETE": {
                        if (Boolean.TRUE.equals(
                                payload.get("unavailable"))) {
                            return;
                        }
                        String guildId = toText(payload.get("id"));
                        EventContext holder = eventHolder(guildId,
                            null, null, null);
                        holder.context.put("guild",
                            guildRecord(guildId));
                        fireEvent("guild_leave", holder);
                        guildIds.remove(guildId);
                        guildCache.remove(guildId);
                        guildRoles.remove(guildId);
                        botRoles.remove(guildId);
                        readyGuildIds.remove(guildId);
                        return;
                    }
                    case "GUILD_MEMBER_ADD": {
                        String guildId = toText(payload.get("guild_id"));
                        Map<String, Object> user = obj(payload.get("user"));
                        if (user != null) {
                            memberCache.put(guildId + ":"
                                + toText(user.get("id")), payload);
                        }
                        EventContext holder = eventHolder(guildId,
                            null, user, payload);
                        fireEvent("member_join", holder);
                        return;
                    }
                    case "GUILD_MEMBER_REMOVE": {
                        String guildId = toText(payload.get("guild_id"));
                        Map<String, Object> user = obj(payload.get("user"));
                        Map<String, Object> member = user == null
                            ? null : memberCache.get(guildId + ":"
                                + toText(user.get("id")));
                        EventContext holder = eventHolder(guildId,
                            null, user, member);
                        fireEvent("member_leave", holder);
                        if (user != null) {
                            memberCache.remove(guildId + ":"
                                + toText(user.get("id")));
                        }
                        return;
                    }
                    case "GUILD_MEMBER_UPDATE": {
                        String guildId = toText(payload.get("guild_id"));
                        Map<String, Object> user = obj(payload.get("user"));
                        Map<String, Object> beforeRaw = user == null
                            ? null : memberCache.get(guildId + ":"
                                + toText(user.get("id")));
                        Map<String, Object> before = memberRecord(
                            guildId, beforeRaw, user);
                        cacheRoleEvent(event, payload);
                        EventContext holder = eventHolder(guildId,
                            null, user, payload);
                        holder.context.put("before", before);
                        holder.context.put("after",
                            holder.context.get("member"));
                        fireEvent("member_update", holder);
                        return;
                    }
                    case "MESSAGE_CREATE":
                        cacheMessage(payload);
                        onMessage(payload);
                        return;
                    case "MESSAGE_UPDATE": {
                        String messageId = toText(payload.get("id"));
                        Map<String, Object> beforeRaw =
                            messageCache.get(messageId);
                        Map<String, Object> merged =
                            new LinkedHashMap<String, Object>();
                        if (beforeRaw != null) {
                            merged.putAll(beforeRaw);
                        }
                        merged.putAll(payload);
                        cacheMessage(merged);
                        Map<String, Object> author =
                            obj(merged.get("author"));
                        if (author != null && botUserId != null
                                && botUserId.equals(
                                    toText(author.get("id")))) {
                            return;
                        }
                        String guildId = merged.get("guild_id") == null
                            ? null : toText(merged.get("guild_id"));
                        String channelId =
                            toText(merged.get("channel_id"));
                        EventContext holder = eventHolder(guildId,
                            channelId, author,
                            obj(merged.get("member")));
                        holder.messageId = messageId;
                        Map<String, Object> after =
                            messageRecord(merged);
                        holder.context.put("message", after);
                        holder.context.put("before", beforeRaw == null
                            ? messageRecord(null)
                            : messageRecord(beforeRaw));
                        holder.context.put("after", after);
                        fireEvent("message_edit", holder);
                        return;
                    }
                    case "MESSAGE_DELETE": {
                        String messageId = toText(payload.get("id"));
                        Map<String, Object> beforeRaw =
                            messageCache.remove(messageId);
                        String guildId = payload.get("guild_id") == null
                            ? beforeRaw == null
                                || beforeRaw.get("guild_id") == null
                                ? null
                                : toText(beforeRaw.get("guild_id"))
                            : toText(payload.get("guild_id"));
                        String channelId =
                            toText(payload.get("channel_id"));
                        Map<String, Object> author = beforeRaw == null
                            ? null : obj(beforeRaw.get("author"));
                        EventContext holder = eventHolder(guildId,
                            channelId, author, null);
                        holder.messageId = messageId;
                        holder.context.put("message",
                            beforeRaw == null
                                ? messageRecord(payload)
                                : messageRecord(beforeRaw));
                        fireEvent("message_delete", holder);
                        return;
                    }
                    case "MESSAGE_DELETE_BULK": {
                        String guildId = payload.get("guild_id") == null
                            ? null : toText(payload.get("guild_id"));
                        String channelId =
                            toText(payload.get("channel_id"));
                        List<Object> messages =
                            new ArrayList<Object>();
                        for (Object idValue : list(payload, "ids")) {
                            Map<String, Object> raw = messageCache
                                .remove(toText(idValue));
                            messages.add(raw == null
                                ? messageRecord(singletonMap("id",
                                    toText(idValue)))
                                : messageRecord(raw));
                        }
                        EventContext holder = eventHolder(guildId,
                            channelId, null, null);
                        holder.context.put("messages", messages);
                        holder.context.put("message_count",
                            Double.valueOf(messages.size()));
                        fireEvent("message_bulk_delete", holder);
                        return;
                    }
                    case "VOICE_STATE_UPDATE": {
                        String guildId = payload.get("guild_id") == null
                            ? null : toText(payload.get("guild_id"));
                        String userId = toText(payload.get("user_id"));
                        Map<String, Object> memberRaw = guildId == null
                            ? null : memberCache.get(
                                guildId + ":" + userId);
                        Object beforeChannel = memberRaw == null
                            ? null : memberRaw.get("voice_channel");
                        Map<String, Object> member =
                            obj(payload.get("member"));
                        if (member == null) {
                            member = memberRaw;
                        }
                        if (guildId != null && member != null) {
                            Map<String, Object> copy =
                                new LinkedHashMap<String, Object>(
                                    member);
                            copy.put("voice_channel",
                                payload.get("channel_id"));
                            memberCache.put(guildId + ":" + userId,
                                copy);
                            member = copy;
                        }
                        Map<String, Object> user = member == null
                            ? singletonMap("id", userId)
                            : obj(member.get("user"));
                        String channelId = payload.get("channel_id")
                                == null
                            ? beforeChannel == null ? null
                                : toText(beforeChannel)
                            : toText(payload.get("channel_id"));
                        EventContext holder = eventHolder(guildId,
                            channelId, user, member);
                        // 💡 before/afterは音声状態の形（仕様どおり）
                        java.util.function.Function<Object,
                            Map<String, Object>> stateOf = channelIdValue -> {
                            Map<String, Object> state =
                                new LinkedHashMap<String, Object>();
                            String cid = channelIdValue == null
                                ? "" : toText(channelIdValue);
                            Object channelValue = null;
                            if (!cid.isEmpty()) {
                                Map<String, Object> rawChannel =
                                    channelCache.get(cid);
                                channelValue = rawChannel != null
                                    ? channelRecord(rawChannel,
                                        guildId)
                                    : voiceMap("id", cid,
                                        "name", "", "type", "voice",
                                        "voice", Boolean.TRUE,
                                        "members",
                                        new ArrayList<Object>());
                            }
                            state.put("channel", channelValue);
                            return state;
                        };
                        Map<String, Object> before =
                            stateOf.apply(beforeChannel);
                        before.put("self_mute", Boolean.FALSE);
                        before.put("self_deaf", Boolean.FALSE);
                        before.put("mute", Boolean.FALSE);
                        before.put("deaf", Boolean.FALSE);
                        before.put("streaming", Boolean.FALSE);
                        before.put("video", Boolean.FALSE);
                        before.put("suppress", Boolean.FALSE);
                        before.put("requested_to_speak_at", "");
                        Map<String, Object> after =
                            stateOf.apply(payload.get("channel_id"));
                        after.put("self_mute", Boolean.TRUE.equals(
                            payload.get("self_mute")));
                        after.put("self_deaf", Boolean.TRUE.equals(
                            payload.get("self_deaf")));
                        after.put("mute",
                            Boolean.TRUE.equals(payload.get("mute")));
                        after.put("deaf",
                            Boolean.TRUE.equals(payload.get("deaf")));
                        after.put("streaming", Boolean.TRUE.equals(
                            payload.get("self_stream")));
                        after.put("video", Boolean.TRUE.equals(
                            payload.get("self_video")));
                        after.put("suppress", Boolean.TRUE.equals(
                            payload.get("suppress")));
                        after.put("requested_to_speak_at",
                            payload.get("request_to_speak_timestamp")
                                == null ? ""
                                : toText(payload.get(
                                    "request_to_speak_timestamp")));
                        holder.context.put("before", before);
                        holder.context.put("after", after);
                        holder.context.put("channel",
                            after.get("channel"));
                        fireEvent("voice_state", holder);
                        return;
                    }
                    case "THREAD_CREATE":
                    case "THREAD_UPDATE":
                    case "THREAD_DELETE": {
                        String guildId = payload.get("guild_id") == null
                            ? null : toText(payload.get("guild_id"));
                        String threadId = toText(payload.get("id"));
                        Map<String, Object> beforeRaw =
                            channelCache.get(threadId);
                        if ("THREAD_DELETE".equals(event)) {
                            channelCache.remove(threadId);
                        } else {
                            Map<String, Object> copy =
                                new LinkedHashMap<String, Object>(
                                    payload);
                            if (guildId != null) {
                                copy.put("guild_id", guildId);
                            }
                            channelCache.put(threadId, copy);
                        }
                        EventContext holder = eventHolder(guildId,
                            threadId, null, null);
                        Map<String, Object> thread =
                            channelRecord(payload, guildId);
                        holder.context.put("thread", thread);
                        holder.context.put("channel", thread);
                        if ("THREAD_UPDATE".equals(event)) {
                            holder.context.put("before",
                                beforeRaw == null
                                    ? channelRecord(null, guildId)
                                    : channelRecord(beforeRaw,
                                        guildId));
                            holder.context.put("after", thread);
                        }
                        fireEvent("THREAD_CREATE".equals(event)
                            ? "thread_create"
                            : "THREAD_UPDATE".equals(event)
                                ? "thread_update" : "thread_delete",
                            holder);
                        return;
                    }
                    case "THREAD_MEMBERS_UPDATE": {
                        String guildId = payload.get("guild_id") == null
                            ? null : toText(payload.get("guild_id"));
                        String threadId = toText(payload.get("id"));
                        Map<String, Object> threadRaw =
                            channelCache.get(threadId);
                        for (Object value : list(payload,
                                "added_members")) {
                            Map<String, Object> added = obj(value);
                            Map<String, Object> member = added == null
                                ? null : obj(added.get("member"));
                            Map<String, Object> user = member == null
                                ? null : obj(member.get("user"));
                            EventContext holder = eventHolder(guildId,
                                threadId, user, member);
                            holder.context.put("thread",
                                threadRaw == null
                                    ? channelRecord(singletonMap(
                                        "id", threadId), guildId)
                                    : channelRecord(threadRaw,
                                        guildId));
                            fireEvent("thread_member_join", holder);
                        }
                        for (Object value : list(payload,
                                "removed_member_ids")) {
                            EventContext holder = eventHolder(guildId,
                                threadId,
                                singletonMap("id", toText(value)),
                                null);
                            holder.context.put("thread",
                                threadRaw == null
                                    ? channelRecord(singletonMap(
                                        "id", threadId), guildId)
                                    : channelRecord(threadRaw,
                                        guildId));
                            fireEvent("thread_member_leave", holder);
                        }
                        return;
                    }
                    case "INVITE_CREATE":
                    case "INVITE_DELETE": {
                        String guildId = payload.get("guild_id") == null
                            ? null : toText(payload.get("guild_id"));
                        String channelId =
                            toText(payload.get("channel_id"));
                        EventContext holder = eventHolder(guildId,
                            channelId, obj(payload.get("inviter")),
                            null);
                        holder.context.put("invite",
                            inviteRecord(payload));
                        fireEvent("INVITE_CREATE".equals(event)
                            ? "invite_create" : "invite_delete",
                            holder);
                        return;
                    }
                    case "CHANNEL_CREATE":
                    case "CHANNEL_UPDATE":
                    case "CHANNEL_DELETE": {
                        String guildId = payload.get("guild_id") == null
                            ? null : toText(payload.get("guild_id"));
                        String channelId = toText(payload.get("id"));
                        Map<String, Object> beforeRaw =
                            channelCache.get(channelId);
                        if ("CHANNEL_DELETE".equals(event)) {
                            channelCache.remove(channelId);
                        } else {
                            Map<String, Object> copy =
                                new LinkedHashMap<String, Object>(
                                    payload);
                            if (guildId != null) {
                                copy.put("guild_id", guildId);
                            }
                            channelCache.put(channelId, copy);
                        }
                        EventContext holder = eventHolder(guildId,
                            channelId, null, null);
                        Map<String, Object> channel =
                            channelRecord(payload, guildId);
                        holder.context.put("channel", channel);
                        if ("CHANNEL_UPDATE".equals(event)) {
                            holder.context.put("before",
                                beforeRaw == null
                                    ? channelRecord(null, guildId)
                                    : channelRecord(beforeRaw,
                                        guildId));
                            holder.context.put("after", channel);
                        }
                        fireEvent("CHANNEL_CREATE".equals(event)
                            ? "channel_create"
                            : "CHANNEL_UPDATE".equals(event)
                                ? "channel_update" : "channel_delete",
                            holder);
                        return;
                    }
                    case "GUILD_ROLE_CREATE":
                    case "GUILD_ROLE_UPDATE":
                    case "GUILD_ROLE_DELETE": {
                        String guildId = toText(payload.get("guild_id"));
                        Map<String, Object> roleRaw =
                            obj(payload.get("role"));
                        String roleId = roleRaw == null
                            ? toText(payload.get("role_id"))
                            : toText(roleRaw.get("id"));
                        Map<String, Object> beforeRaw = null;
                        Map<String, Object> guildRaw =
                            guildCache.get(guildId);
                        if (guildRaw != null) {
                            for (Object value : list(guildRaw,
                                    "roles")) {
                                Map<String, Object> item = obj(value);
                                if (item != null && roleId.equals(
                                        toText(item.get("id")))) {
                                    beforeRaw = item;
                                }
                            }
                        }
                        cacheRoleEvent(event, payload);
                        EventContext holder = eventHolder(guildId,
                            null, null, null);
                        Map<String, Object> role = roleRaw == null
                            ? roleRecord(beforeRaw)
                            : roleRecord(roleRaw);
                        holder.context.put("role", role);
                        if ("GUILD_ROLE_UPDATE".equals(event)) {
                            holder.context.put("before",
                                roleRecord(beforeRaw));
                            holder.context.put("after", role);
                        }
                        fireEvent("GUILD_ROLE_CREATE".equals(event)
                            ? "role_create"
                            : "GUILD_ROLE_UPDATE".equals(event)
                                ? "role_update" : "role_delete",
                            holder);
                        return;
                    }
                    case "MESSAGE_REACTION_ADD":
                    case "MESSAGE_REACTION_REMOVE": {
                        String guildId = payload.get("guild_id") == null
                            ? null : toText(payload.get("guild_id"));
                        String channelId =
                            toText(payload.get("channel_id"));
                        String messageId =
                            toText(payload.get("message_id"));
                        Map<String, Object> member =
                            obj(payload.get("member"));
                        Map<String, Object> user = member == null
                            ? singletonMap("id",
                                toText(payload.get("user_id")))
                            : obj(member.get("user"));
                        EventContext holder = eventHolder(guildId,
                            channelId, user, member);
                        holder.messageId = messageId;
                        Map<String, Object> messageRaw =
                            messageCache.get(messageId);
                        holder.context.put("message",
                            messageRaw == null
                                ? messageRecord(singletonMap("id",
                                    messageId))
                                : messageRecord(messageRaw));
                        Map<String, Object> emoji =
                            emojiRecord(obj(payload.get("emoji")));
                        holder.context.put("emoji", emoji);
                        Map<String, Object> reaction =
                            new LinkedHashMap<String, Object>();
                        reaction.put("emoji", emoji);
                        reaction.put("count", Double.valueOf(1));
                        holder.context.put("reaction", reaction);
                        fireEvent("MESSAGE_REACTION_ADD".equals(event)
                            ? "reaction_add" : "reaction_remove",
                            holder);
                        return;
                    }
                    case "GUILD_EMOJIS_UPDATE":
                    case "GUILD_STICKERS_UPDATE": {
                        String guildId = toText(payload.get("guild_id"));
                        boolean emojiEvent =
                            "GUILD_EMOJIS_UPDATE".equals(event);
                        String key = emojiEvent ? "emojis" : "stickers";
                        Map<String, Object> guildRaw =
                            guildCache.get(guildId);
                        List<Object> before = guildRaw == null
                            ? new ArrayList<Object>()
                            : list(guildRaw, key);
                        if (guildRaw != null) {
                            Map<String, Object> copy =
                                new LinkedHashMap<String, Object>(
                                    guildRaw);
                            copy.put(key, payload.get(key));
                            guildCache.put(guildId, copy);
                        }
                        EventContext holder = eventHolder(guildId,
                            null, null, null);
                        holder.context.put("before",
                            recordList(before,
                                emojiEvent ? "emoji" : "sticker",
                                guildId));
                        List<Object> after = recordList(
                            list(payload, key),
                            emojiEvent ? "emoji" : "sticker", guildId);
                        holder.context.put("after", after);
                        holder.context.put(key, after);
                        fireEvent(emojiEvent ? "emoji_update"
                            : "sticker_update", holder);
                        return;
                    }
                    case "PRESENCE_UPDATE": {
                        String guildId = payload.get("guild_id") == null
                            ? null : toText(payload.get("guild_id"));
                        Map<String, Object> user = obj(payload.get("user"));
                        Map<String, Object> memberRaw = guildId == null
                                || user == null ? null
                            : memberCache.get(guildId + ":"
                                + toText(user.get("id")));
                        EventContext holder = eventHolder(guildId,
                            null, user, memberRaw);
                        holder.context.put("before",
                            holder.context.get("member"));
                        holder.context.put("after",
                            holder.context.get("member"));
                        Map<String, Object> presence =
                            new LinkedHashMap<String, Object>();
                        presence.put("status", payload.get("status"));
                        presence.put("activities",
                            payload.get("activities"));
                        holder.context.put("presence", presence);
                        fireEvent("presence_update", holder);
                        return;
                    }
                    case "TYPING_START": {
                        String guildId = payload.get("guild_id") == null
                            ? null : toText(payload.get("guild_id"));
                        String channelId =
                            toText(payload.get("channel_id"));
                        Map<String, Object> member =
                            obj(payload.get("member"));
                        Map<String, Object> user = member == null
                            ? singletonMap("id",
                                toText(payload.get("user_id")))
                            : obj(member.get("user"));
                        EventContext holder = eventHolder(guildId,
                            channelId, user, member);
                        holder.context.put("started_at",
                            payload.get("timestamp"));
                        fireEvent("typing_start", holder);
                        return;
                    }
                    case "WEBHOOKS_UPDATE": {
                        String guildId = toText(payload.get("guild_id"));
                        String channelId =
                            toText(payload.get("channel_id"));
                        fireEvent("webhook_update",
                            eventHolder(guildId, channelId, null,
                                null));
                        return;
                    }
                    case "GUILD_SCHEDULED_EVENT_CREATE":
                    case "GUILD_SCHEDULED_EVENT_UPDATE":
                    case "GUILD_SCHEDULED_EVENT_DELETE": {
                        String guildId = toText(payload.get("guild_id"));
                        String channelId = payload.get("channel_id")
                                == null ? null
                            : toText(payload.get("channel_id"));
                        EventContext holder = eventHolder(guildId,
                            channelId, null, null);
                        holder.context.put("event",
                            cloneValue(payload));
                        holder.context.put("scheduled_event",
                            cloneValue(payload));
                        holder.context.put("after",
                            cloneValue(payload));
                        fireEvent(
                            "GUILD_SCHEDULED_EVENT_CREATE".equals(event)
                                ? "scheduled_event_create"
                            : "GUILD_SCHEDULED_EVENT_UPDATE"
                                    .equals(event)
                                ? "scheduled_event_update"
                                : "scheduled_event_delete", holder);
                        return;
                    }
                    case "AUTO_MODERATION_RULE_CREATE":
                    case "AUTO_MODERATION_RULE_UPDATE":
                    case "AUTO_MODERATION_RULE_DELETE": {
                        String guildId = toText(payload.get("guild_id"));
                        EventContext holder = eventHolder(guildId,
                            null, null, null);
                        holder.context.put("rule",
                            cloneValue(payload));
                        holder.context.put("after",
                            cloneValue(payload));
                        fireEvent(
                            "AUTO_MODERATION_RULE_CREATE".equals(event)
                                ? "automod_rule_create"
                            : "AUTO_MODERATION_RULE_UPDATE".equals(event)
                                ? "automod_rule_update"
                                : "automod_rule_delete", holder);
                        return;
                    }
                    case "AUTO_MODERATION_ACTION_EXECUTION": {
                        String guildId = toText(payload.get("guild_id"));
                        String channelId = payload.get("channel_id")
                                == null ? null
                            : toText(payload.get("channel_id"));
                        EventContext holder = eventHolder(guildId,
                            channelId, singletonMap("id",
                                toText(payload.get("user_id"))), null);
                        holder.context.put("execution",
                            cloneValue(payload));
                        holder.context.put("rule",
                            cloneValue(payload));
                        fireEvent("automod_execution", holder);
                        return;
                    }
                    case "GUILD_AUDIT_LOG_ENTRY_CREATE": {
                        String guildId = toText(payload.get("guild_id"));
                        EventContext holder = eventHolder(guildId,
                            null, singletonMap("id",
                                toText(payload.get("user_id"))), null);
                        holder.context.put("entry",
                            cloneValue(payload));
                        fireEvent("audit_log_create", holder);
                        return;
                    }
                    case "GUILD_BAN_ADD":
                    case "GUILD_BAN_REMOVE": {
                        String guildId = toText(payload.get("guild_id"));
                        EventContext holder = eventHolder(guildId,
                            null, obj(payload.get("user")), null);
                        fireEvent("GUILD_BAN_ADD".equals(event)
                            ? "member_ban" : "member_unban", holder);
                        return;
                    }
                    case "INTERACTION_CREATE":
                        onInteraction(payload);
                        return;
                    default:
                        return;
                }
            } catch (RuntimeException e) {
                logError("エラー: " + e.getMessage());
            }
        }

        // 📌 ready・message・interactionの受け付け
        private void onReady(Map<String, Object> data, long epoch) {
            // 💡 処理中にセッションが無効化されていたら、このREADYの
            // 💡 セッションを復活させない（identifyし直しに任せる）
            synchronized (gatewayLock) {
                if (epoch == sessionEpoch) {
                    sessionId = toText(data.get("session_id"));
                    resumeUrl = toText(data.get("resume_gateway_url"));
                }
            }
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
                    readyGuildIds.add(toText(guild.get("id")));
                }
            }
            readyReceived = true;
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
                currentHolder = holder;
                currentState = null;
                currentActor = null;
                vm.beginInvocation();
                try {
                    for (Object value : list(vm.ir, "handlers")) {
                        Map<String, Object> handler = obj(value);
                        if (handler != null && "ready".equals(
                                str(handler, "event"))
                                && handlerAllowed(handler, null,
                                    holder.userId, "ready")) {
                            vm.runHandlerDecl(handler, holder.context);
                        }
                    }
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                }
                actions = vm.drainActions();
            }
            executeChannelActions(holder, actions);
            startVoiceEventPolling();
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
            if (author != null && botUserId != null
                    && botUserId.equals(toText(author.get("id")))) {
                return;
            }
            String guildId = data.get("guild_id") == null
                ? null : toText(data.get("guild_id"));
            String channelId = toText(data.get("channel_id"));
            EventContext holder = baseContext(guildId, channelId, author,
                obj(data.get("member")));
            holder.messageId = toText(data.get("id"));
            Map<String, Object> message = messageRecord(data);
            message.put("channel", holder.context.get("channel"));
            message.put("guild", holder.context.get("guild"));
            List<Object> embeds = embedList(data);
            message.put("embeds", embeds);
            message.put("embed_count",
                Double.valueOf(embeds.size()));
            holder.context.put("message", message);
            holder.context.put("messages", Arrays.asList(message));
            String content = toText(data.get("content"));
            List<Object> actions;
            synchronized (vm) {
                currentHolder = holder;
                currentState = null;
                currentActor = actorFromMessage(data);
                vm.beginInvocation();
                try {
                    boolean prefixMatched = false;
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
                        prefixMatched = true;
                        String notice = commandNotice(cmd,
                            currentActor);
                        if (notice != null) {
                            vm.actions.add(noticeAction(notice
                                + "\n使い方: " + prefix + parts[0]));
                            break;
                        }
                        vm.runPrefixCommand(parts[0], options,
                            holder.context);
                        break;
                    }
                    if (!prefixMatched) {
                        for (Object value : list(vm.ir, "handlers")) {
                            Map<String, Object> handler = obj(value);
                            if (handler != null && "message".equals(
                                    str(handler, "event"))
                                    && handlerAllowed(handler,
                                        holder.guildId, holder.userId,
                                        "message")) {
                                vm.runHandlerDecl(handler,
                                    holder.context);
                            }
                        }
                    }
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                }
                actions = vm.drainActions();
                currentHolder = null;
                currentActor = null;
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
                List<Object> choices = autocompleteChoices(data,
                    state, user, member);
                Map<String, Object> body =
                    new LinkedHashMap<String, Object>();
                body.put("type", Double.valueOf(8));
                Map<String, Object> choicesData =
                    new LinkedHashMap<String, Object>();
                choicesData.put("choices", choices);
                body.put("data", choicesData);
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
            if (message != null) {
                holder.context.put("message", messageRecord(message));
                cacheMessage(message);
            }
            List<Object> actions = new ArrayList<Object>();
            String failure = null;
            synchronized (vm) {
                currentHolder = holder;
                currentState = state;
                currentActor = actorFromInteraction(data);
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
                currentHolder = null;
                currentState = null;
                currentActor = null;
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

        private Map<String, Object> findSlashCommand(
                List<String> path) {
            String qualified = String.join(" ", path);
            for (Object value : list(vm.ir, "commands")) {
                Map<String, Object> candidate = obj(value);
                if (candidate == null) {
                    continue;
                }
                List<String> candidatePath = new ArrayList<String>();
                for (Object part : list(candidate, "path")) {
                    candidatePath.add(toText(part));
                }
                if (candidatePath.isEmpty()) {
                    candidatePath.add(str(candidate, "name"));
                }
                if (qualified.equals(String.join(" ", candidatePath))) {
                    return candidate;
                }
            }
            return null;
        }

        private Map<String, Object> focusedOption(
                List<Object> options) {
            for (Object value : options) {
                Map<String, Object> option = obj(value);
                if (option == null) {
                    continue;
                }
                int type = (int) asFloat(option.get("type"));
                if (type == 1 || type == 2) {
                    Map<String, Object> found =
                        focusedOption(list(option, "options"));
                    if (found != null) {
                        return found;
                    }
                } else if (Boolean.TRUE.equals(
                        option.get("focused"))) {
                    return option;
                }
            }
            return null;
        }

        private List<Object> autocompleteChoices(
                Map<String, Object> data, InteractionState state,
                Map<String, Object> user,
                Map<String, Object> member) {
            List<Object> empty = new ArrayList<Object>();
            Map<String, Object> inner = obj(data.get("data"));
            if (inner == null) {
                return empty;
            }
            Map<String, Object> command =
                findSlashCommand(commandPath(inner));
            Map<String, Object> focused =
                focusedOption(list(inner, "options"));
            if (command == null || focused == null) {
                return empty;
            }
            Map<String, Object> declared = null;
            for (Object value : list(command, "options")) {
                Map<String, Object> option = obj(value);
                if (option != null && str(focused, "name").equals(
                        str(option, "name"))) {
                    declared = option;
                }
            }
            if (declared == null
                    || str(declared, "autocomplete").isEmpty()) {
                return empty;
            }
            ActorContext actor = actorFromInteraction(data);
            if (commandNotice(command, actor, false) != null) {
                return empty;
            }
            EventContext holder = baseContext(state.guildId,
                state.channelId, user, member);
            Map<String, Object> options =
                new LinkedHashMap<String, Object>();
            collectOptions(list(inner, "options"),
                obj(inner.get("resolved")), options);
            holder.context.put("options", options);
            holder.context.put("focused", str(focused, "name"));
            holder.context.put("value", focused.get("value"));
            List<Object> args = new ArrayList<Object>();
            args.add(focused.get("value") == null
                ? "" : focused.get("value"));
            Object result;
            synchronized (vm) {
                currentHolder = holder;
                currentState = state;
                currentActor = actor;
                vm.beginInvocation();
                try {
                    result = vm.runAutocomplete(
                        str(declared, "autocomplete"), args,
                        holder.context);
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                    result = empty;
                }
                vm.drainActions();
                currentHolder = null;
                currentState = null;
                currentActor = null;
            }
            return normalizeAutocomplete(result,
                str(declared, "type"));
        }

        private List<Object> normalizeAutocomplete(Object result,
                String optionType) {
            List<Object> out = new ArrayList<Object>();
            List<Object> items = asList(result);
            if (items == null) {
                return out;
            }
            for (Object item : items) {
                if (out.size() >= 25) {
                    break;
                }
                Object nameValue;
                Object value;
                Map<String, Object> map = obj(item);
                if (map != null) {
                    nameValue = map.get("name") != null
                        ? map.get("name") : map.get("label");
                    value = map.get("value");
                } else {
                    nameValue = item;
                    value = item;
                }
                if (nameValue == null || value == null) {
                    continue;
                }
                String label = toText(nameValue);
                if (label.isEmpty()) {
                    continue;
                }
                if (label.length() > 100) {
                    label = label.substring(0, 100);
                }
                Object normalized;
                if ("integer".equals(optionType)) {
                    if (!(value instanceof Number)) {
                        continue;
                    }
                    normalized = Double.valueOf(
                        ((Number) value).longValue());
                } else if ("number".equals(optionType)) {
                    if (!(value instanceof Number)) {
                        continue;
                    }
                    normalized = value;
                } else {
                    String text = toText(value);
                    if (text.length() > 100) {
                        continue;
                    }
                    normalized = text;
                }
                Map<String, Object> choice =
                    new LinkedHashMap<String, Object>();
                choice.put("name", label);
                choice.put("value", normalized);
                out.add(choice);
            }
            return out;
        }

        private boolean runHandlersWithRestrictions(String event,
                String targetId, EventContext holder,
                Map<String, Object> context) {
            boolean ran = false;
            for (Object value : list(vm.ir, "handlers")) {
                Map<String, Object> handler = obj(value);
                if (handler == null
                        || !event.equals(str(handler, "event"))) {
                    continue;
                }
                if (targetId != null
                        && !targetId.equals(str(handler, "target_id"))) {
                    continue;
                }
                String notice = handlerNotice(handler, holder.guildId,
                    holder.userId, true);
                if (notice != null) {
                    vm.actions.add(noticeAction(notice));
                    return true;
                }
                vm.runHandlerDecl(handler, context);
                ran = true;
            }
            return ran;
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
            holder.context.put("component",
                singletonMap("id", customId));
            if (componentType == 2) {
                runHandlersWithRestrictions("button", customId,
                    holder, holder.context);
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
            holder.context.put("values", values);
            runHandlersWithRestrictions("select", customId, holder,
                holder.context);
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
            if (decl != null) {
                String notice = handlerNotice(decl, holder.guildId,
                    holder.userId, true);
                if (notice != null) {
                    vm.actions.add(noticeAction(notice));
                    return;
                }
            }
            runHandlersWithRestrictions("modal", modalId, holder,
                values);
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
                if (guildId != null && !handlerAllowed(schedule,
                        guildId, botUserId, "schedule "
                            + str(schedule, "name"))) {
                    continue;
                }
                EventContext holder = baseContext(guildId, null,
                    botUserId == null ? null
                        : idOnlyUserMap(botUserId), null);
                List<Object> actions;
                synchronized (vm) {
                    currentHolder = holder;
                    currentState = null;
                    currentActor = null;
                    vm.beginInvocation();
                    try {
                        vm.runSchedule(str(schedule, "name"),
                            holder.context);
                    } catch (RuntimeException e) {
                        logError("エラー: " + e.getMessage());
                    }
                    actions = vm.drainActions();
                    currentHolder = null;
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
            Map<String, Object> decl = null;
            for (Object value : list(vm.ir, "reminders")) {
                Map<String, Object> candidate = obj(value);
                if (candidate != null && str(record, "name").equals(
                        str(candidate, "name"))) {
                    decl = candidate;
                }
            }
            if (decl != null && holder.guildId != null
                    && !handlerAllowed(decl, holder.guildId,
                        holder.userId, "reminder "
                            + str(record, "name"))) {
                return;
            }
            List<Object> actions;
            synchronized (vm) {
                currentHolder = holder;
                currentState = null;
                currentActor = null;
                vm.beginInvocation();
                try {
                    vm.runReminder(str(record, "name"),
                        list(record, "args"), holder.context);
                } catch (RuntimeException e) {
                    logError("エラー: " + e.getMessage());
                }
                actions = vm.drainActions();
                currentHolder = null;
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

    // 💡 dry-runの添付ダミー（Python参照実装と同じ形）
    static Map<String, Object> dryRunAttachment(
            List<Object> extensions, Object size) {
        String ext = "png";
        if (extensions != null) {
            for (Object value : extensions) {
                if (truthy(value)) {
                    ext = toText(value);
                    break;
                }
            }
        }
        String filename = "test." + ext;
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("id", "dry-run-attachment");
        out.put("name", filename);
        out.put("filename", filename);
        out.put("url", "");
        out.put("size", size == null ? Double.valueOf(1024) : size);
        out.put("spoiler", Boolean.FALSE);
        return out;
    }

    // 💡 dry-runのmentionableダミー（文脈のメンバーを指す）
    static Map<String, Object> dryRunMentionable(
            Map<String, Object> member) {
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("id", member == null ? null : member.get("id"));
        out.put("name", member == null ? null : member.get("name"));
        out.put("mention",
            member == null ? null : member.get("mention"));
        out.put("kind", "member");
        out.put("target", member);
        return out;
    }

    // 💡 必須オプションへ宣言した型どおりのダミー値を入れる
    static Map<String, Object> dryRunOptions(
            Map<String, Object> command, Map<String, Object> ctx) {
        Map<String, Object> options =
            new LinkedHashMap<String, Object>();
        Map<String, Object> member = obj(ctx.get("member"));
        Map<String, Object> guild = obj(ctx.get("guild"));
        List<Object> roles = list(guild, "roles");
        for (Object optionValue : list(command, "options")) {
            Map<String, Object> option = obj(optionValue);
            if (option == null
                    || !Boolean.TRUE.equals(option.get("required"))) {
                continue;
            }
            String name = str(option, "name");
            List<Object> choices = list(option, "choices");
            if (!choices.isEmpty()) {
                Map<String, Object> first = obj(choices.get(0));
                options.put(name,
                    first == null ? null : first.get("value"));
                continue;
            }
            String type = str(option, "type");
            if ("string".equals(type)) {
                String value = "テスト";
                if (option.get("min_length") != null) {
                    int min = (int) asFloat(option.get("min_length"));
                    while (value.codePointCount(0, value.length())
                            < min) {
                        value += "あ";
                    }
                }
                if (option.get("max_length") != null) {
                    int max = Math.max(0,
                        (int) asFloat(option.get("max_length")));
                    if (value.codePointCount(0, value.length())
                            > max) {
                        value = value.substring(0,
                            value.offsetByCodePoints(0, max));
                    }
                }
                options.put(name, value);
            } else if ("number".equals(type)
                    || "integer".equals(type)) {
                double value = option.get("minimum") == null
                    ? 1 : asFloat(option.get("minimum"));
                if (option.get("maximum") != null
                        && value > asFloat(option.get("maximum"))) {
                    value = asFloat(option.get("maximum"));
                }
                if ("integer".equals(type)) {
                    value = value < 0 ? Math.ceil(value)
                        : Math.floor(value);
                }
                options.put(name, Double.valueOf(value));
            } else if ("boolean".equals(type)) {
                options.put(name, Boolean.FALSE);
            } else if ("channel".equals(type)
                    || "text_channel".equals(type)) {
                options.put(name, ctx.get("channel"));
            } else if ("voice_channel".equals(type)) {
                options.put(name, member == null
                    ? null : member.get("voice_channel"));
            } else if ("role".equals(type)) {
                options.put(name,
                    roles.isEmpty() ? null : roles.get(0));
            } else if ("mentionable".equals(type)) {
                options.put(name, dryRunMentionable(member));
            } else if ("attachment".equals(type)) {
                Object size = Double.valueOf(1024);
                if (option.get("max_size") != null
                        && 1024 > asFloat(option.get("max_size"))) {
                    size = option.get("max_size");
                }
                options.put(name, dryRunAttachment(
                    list(option, "extensions"), size));
            } else {
                // 💡 member / user は文脈のメンバーを渡す
                options.put(name, member);
            }
        }
        return options;
    }

    // 💡 モーダル送信のdry-run値を項目の種類どおりに作る
    static Map<String, Object> dryRunModalValues(
            Map<String, Object> modal, Map<String, Object> ctx) {
        Map<String, Object> values =
            new LinkedHashMap<String, Object>();
        Map<String, Object> member = obj(ctx.get("member"));
        Map<String, Object> guild = obj(ctx.get("guild"));
        List<Object> roles = list(guild, "roles");
        for (Object fieldValue : list(modal, "fields")) {
            Map<String, Object> field = obj(fieldValue);
            if (field == null) {
                continue;
            }
            String fieldName = str(field, "name");
            String kind = str(field, "kind");
            if (kind.isEmpty() || "text".equals(kind)) {
                values.put(fieldName,
                    fieldName.endsWith("capacity")
                        || fieldName.endsWith("count")
                        || fieldName.endsWith("number")
                        || fieldName.endsWith("amount")
                        ? "1" : "テスト");
                continue;
            }
            Object item;
            if ("select".equals(kind)) {
                item = "テスト";
                List<Object> fieldOptions = list(field, "options");
                if (!fieldOptions.isEmpty()) {
                    Map<String, Object> first =
                        obj(fieldOptions.get(0));
                    Map<String, Object> literal = first == null
                        ? null : obj(first.get("value"));
                    if (literal != null
                            && literal.get("value") != null) {
                        item = literal.get("value");
                    }
                }
            } else if ("user_select".equals(kind)) {
                item = member;
            } else if ("role_select".equals(kind)) {
                item = roles.isEmpty() ? null : roles.get(0);
            } else if ("channel_select".equals(kind)) {
                item = ctx.get("channel");
            } else if ("mentionable_select".equals(kind)) {
                item = dryRunMentionable(member);
            } else if ("file_upload".equals(kind)) {
                item = dryRunAttachment(
                    list(field, "extensions"), null);
            } else {
                item = "テスト";
            }
            List<Object> itemList = new ArrayList<Object>();
            itemList.add(item);
            values.put(fieldName + "_values", itemList);
            double maxValues = field.get("max_values") == null
                ? 1 : asFloat(field.get("max_values"));
            values.put(fieldName,
                maxValues == 1 ? item : itemList);
        }
        return values;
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
                System.getenv("SABA_IR_STORE_PATH"),
                System.getenv("SABA_SHARED_STORE_PATH"));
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
            // 💡 dry-runでは実環境を読まず、乱数と時刻を固定する
            vm.dryRun = true;
            vm.rngState = 42L;
            vm.environ = new LinkedHashMap<String, String>();
            Map<String, Object> channel = mapOf(
                "id", "dry-run-channel", "name", "テスト",
                "type", "text", "parent_id", null,
                "mention", "#テスト", "position", Double.valueOf(0),
                "topic", "", "overwrites", new ArrayList<Object>());
            Map<String, Object> role = mapOf(
                "id", "dry-run-role", "name", "テスト",
                "mention", "@テスト", "position", Double.valueOf(0),
                "color", "#000000");
            // 💡 音声の決定的文脈。実行者はVC参加済み、Botは未参加
            List<Object> voiceMembers = new ArrayList<Object>();
            voiceMembers.add(mapOf(
                "id", "dry-run-member", "name", "テスト",
                "display_name", "テスト", "mention", "@テスト",
                "bot", Boolean.FALSE, "roles", new ArrayList<Object>(),
                "role_ids", new ArrayList<Object>(),
                "permissions", new ArrayList<Object>()));
            Map<String, Object> voiceChannel = mapOf(
                "id", "dry-run-voice-channel", "name", "テスト",
                "type", "voice", "voice", Boolean.TRUE,
                "parent_id", null, "mention", "#テスト",
                "position", Double.valueOf(1), "topic", "",
                "overwrites", new ArrayList<Object>(),
                "members", voiceMembers);
            Map<String, Object> member = mapOf(
                "id", "dry-run-member", "name", "テスト",
                "display_name", "テスト", "mention", "@テスト",
                "bot", Boolean.FALSE, "roles", new ArrayList<Object>(),
                "role_ids", new ArrayList<Object>(),
                "permissions", new ArrayList<Object>(),
                "voice_channel", voiceChannel, "content", "おはよう");
            List<Object> guildChannels = new ArrayList<Object>();
            guildChannels.add(channel);
            guildChannels.add(voiceChannel);
            List<Object> guildRoles = new ArrayList<Object>();
            guildRoles.add(role);
            List<Object> guildMembers = new ArrayList<Object>();
            guildMembers.add(member);
            Map<String, Object> guild = mapOf(
                "id", "dry-run-guild", "name", "テスト",
                "channels", guildChannels, "roles", guildRoles,
                "members", guildMembers,
                "owner_id", "dry-run-member");
            Map<String, Object> message = mapOf(
                "id", "dry-run-message", "content", "おはよう",
                "author", member, "channel", channel,
                "channel_id", "dry-run-channel",
                "guild_id", "dry-run-guild",
                "attachments", new ArrayList<Object>(),
                "embeds", new ArrayList<Object>(),
                "roles", new ArrayList<Object>(),
                "role_ids", new ArrayList<Object>(),
                "permissions", new ArrayList<Object>(),
                "display_name", "テスト", "name", "テスト",
                "mention", "@テスト",
                "embed_count", Double.valueOf(0),
                "attachment_count", Double.valueOf(0),
                "position", Double.valueOf(0),
                "created_at", "2026-01-01");
            List<Object> messages = new ArrayList<Object>();
            messages.add(message);
            List<Object> values = new ArrayList<Object>();
            values.add("テスト");
            Map<String, Object> ctx = mapOf(
                "bot", mapOf("id", "dry-run-bot",
                    "ping", Double.valueOf(0),
                    "uptime", Double.valueOf(0),
                    "permissions", new ArrayList<Object>()),
                "guild", guild, "member", member, "author", member,
                "user", member, "message", message,
                "messages", messages, "selected", "テスト",
                "values", values,
                "message_count", Double.valueOf(1),
                "emoji", mapOf("id", "dry-run-emoji",
                    "name", "テスト"),
                "reaction", mapOf("emoji", "テスト",
                    "count", Double.valueOf(1)),
                "before", message, "after", message,
                "channel", channel, "thread", channel,
                "invite", mapOf("code", "dry-run",
                    "uses", Double.valueOf(0), "channel", channel,
                    "inviter", member),
                "voice", initialVoiceStatus(),
                "track", mapOf("title", "テスト", "kind", "speak"),
                "recording", recordingRecord(
                    "recordings/recording-1.wav", voiceChannel,
                    "dry-run-guild", "テスト", 1),
                "transcript", transcriptRecord(
                    "（偽Discordの文字起こし）", "ja", 1, channel,
                    "dry-run-guild", "テスト"),
                "target", mapOf("id", "dry-run-target",
                    "name", "テスト", "display_name", "テスト",
                    "content", "引用元"));
            // 💡 dry-runの実行順はPython版run_dry_runと共通に固定する
            vm.runHandler("ready", ctx, null);
            vm.runHandler("message", ctx, null);
            for (String event : Arrays.asList("guild_join",
                    "member_join", "member_leave", "member_update",
                    "message_edit", "message_delete",
                    "message_bulk_delete", "voice_state",
                    "thread_create", "invite_create",
                    "channel_delete", "channel_create",
                    "channel_update", "role_create", "role_delete",
                    "role_update", "reaction_add",
                    "reaction_remove", "playback_end",
                    "recording_end", "transcription")) {
                Map<String, Object> eventCtx = ctx;
                if ("voice_state".equals(event)) {
                    eventCtx =
                        new LinkedHashMap<String, Object>(ctx);
                    eventCtx.put("before", voiceMap(
                        "channel", null,
                        "self_mute", Boolean.FALSE,
                        "self_deaf", Boolean.FALSE,
                        "mute", Boolean.FALSE,
                        "deaf", Boolean.FALSE,
                        "streaming", Boolean.FALSE,
                        "video", Boolean.FALSE,
                        "suppress", Boolean.FALSE,
                        "requested_to_speak_at", ""));
                    eventCtx.put("after", voiceMap(
                        "channel", voiceChannel,
                        "self_mute", Boolean.FALSE,
                        "self_deaf", Boolean.FALSE,
                        "mute", Boolean.FALSE,
                        "deaf", Boolean.FALSE,
                        "streaming", Boolean.FALSE,
                        "video", Boolean.FALSE,
                        "suppress", Boolean.FALSE,
                        "requested_to_speak_at", ""));
                }
                vm.runHandler(event, eventCtx, null);
            }
            for (Object cmdValue : list(ir, "commands")) {
                Map<String, Object> cmd = obj(cmdValue);
                if (cmd == null) {
                    continue;
                }
                Map<String, Object> options =
                    dryRunOptions(cmd, ctx);
                List<String> path = new ArrayList<String>();
                for (Object part : list(cmd, "path")) {
                    path.add(toText(part));
                }
                if (path.isEmpty()) {
                    path.add(str(cmd, "name"));
                }
                vm.runCommand(String.join(" ", path), options, ctx);
            }
            for (Object cmdValue : list(ir, "context_menus")) {
                Map<String, Object> cmd = obj(cmdValue);
                if (cmd != null) {
                    vm.runContextMenu(str(cmd, "name"),
                        str(cmd, "kind"), ctx);
                }
            }
            for (Object cmdValue : list(ir, "prefix_commands")) {
                Map<String, Object> cmd = obj(cmdValue);
                if (cmd == null) {
                    continue;
                }
                vm.runPrefixCommand(str(cmd, "name"),
                    dryRunOptions(cmd, ctx), ctx);
            }
            for (Object handlerValue : list(ir, "handlers")) {
                Map<String, Object> handler = obj(handlerValue);
                if (handler == null
                        || (!"button".equals(str(handler, "event"))
                            && !"select".equals(
                                str(handler, "event")))) {
                    continue;
                }
                Map<String, Object> componentCtx =
                    new LinkedHashMap<String, Object>(ctx);
                componentCtx.put("selected", "テスト");
                // 💡 選択件数・一覧・IDも偽Discordと同じ形で渡す
                componentCtx.put("selected_count",
                    Double.valueOf(1));
                List<Object> selectedItems =
                    new ArrayList<Object>();
                selectedItems.add("テスト");
                componentCtx.put("selected_items", selectedItems);
                List<Object> selectedIds = new ArrayList<Object>();
                selectedIds.add("テスト");
                componentCtx.put("selected_ids", selectedIds);
                List<Object> componentValues =
                    new ArrayList<Object>();
                componentValues.add("テスト");
                componentCtx.put("values", componentValues);
                componentCtx.put("component",
                    mapOf("id", handler.get("target_id")));
                vm.runHandler(str(handler, "event"), componentCtx,
                    str(handler, "target_id"));
            }
            for (Object modalValue : list(ir, "modals")) {
                Map<String, Object> modal = obj(modalValue);
                if (modal == null) {
                    continue;
                }
                Map<String, Object> modalValues =
                    new LinkedHashMap<String, Object>();
                modalValues.putAll(ctx);
                modalValues.putAll(dryRunModalValues(modal, ctx));
                vm.runHandler("modal", modalValues,
                    str(modal, "id"));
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
