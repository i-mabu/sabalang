// 📌 中間表現のNode.js実行系
// Java方式: .sabaを一度IR（JSON）へコンパイルし、
// この実行系がIRを読んで discord.js へ接続する。
// 使い方:
//   node saba-vm.mjs bot.ir.json --dry-run
//   DISCORD_TOKEN=... node saba-vm.mjs bot.ir.json
import {
  existsSync, readFileSync, realpathSync, writeFileSync,
} from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";

const IR_FORMAT = "sabalang-ir";
const SUPPORTED_IR_VERSIONS = [1, 2, 3, 4];
// 💡 安全機構: 命令数上限とメンション無効化は全実行系で共通
const MAX_STEPS = 10000;
function neutralizeMentions(text, allow = []) {
  if (!allow.includes("everyone")) {
    text = text.replaceAll("@everyone", "@ everyone");
  }
  if (!allow.includes("here") && !allow.includes("everyone")) {
    text = text.replaceAll("@here", "@ here");
  }
  return text;
}


// 📌 コマンド実行制限（安全機構、Python版commands.pyと同じ意味論）
// 🔐 制限なしコマンドは判定を省略する高速経路を通す
const PERMISSION_BITS = {
  create_instant_invite: 0n, kick_members: 1n, ban_members: 2n,
  administrator: 3n, manage_channels: 4n, manage_guild: 5n,
  add_reactions: 6n, view_audit_log: 7n, priority_speaker: 8n,
  stream: 9n, view_channel: 10n, send_messages: 11n,
  send_tts_messages: 12n, manage_messages: 13n, embed_links: 14n,
  attach_files: 15n, read_message_history: 16n,
  mention_everyone: 17n, use_external_emojis: 18n,
  view_guild_insights: 19n, connect: 20n, speak: 21n,
  mute_members: 22n, deafen_members: 23n, move_members: 24n,
  use_voice_activation: 25n, change_nickname: 26n,
  manage_nicknames: 27n, manage_roles: 28n, manage_webhooks: 29n,
  manage_emojis_and_stickers: 30n, use_application_commands: 31n,
  request_to_speak: 32n, manage_events: 33n, manage_threads: 34n,
  create_public_threads: 35n, create_private_threads: 36n,
  use_external_stickers: 37n, send_messages_in_threads: 38n,
  use_embedded_activities: 39n, moderate_members: 40n,
  use_soundboard: 42n, create_events: 44n,
  send_voice_messages: 46n, send_polls: 49n,
  use_external_apps: 50n, create_expressions: 43n,
  manage_expressions: 30n, use_external_sounds: 45n,
  pin_messages: 51n, bypass_slowmode: 52n,
  manage_permissions: 28n, set_voice_channel_status: 48n,
  create_polls: 49n,
};

// 💡 環境変数のカンマ区切りリスト（値は表示しない）
function envList(name) {
  return (process.env[name] ?? "").split(/[,\s]+/)
    .filter(Boolean);
}

// 🔐 秘密らしい環境変数名か（Python版env_configと同じ部品）
function isSecretEnvName(name) {
  const parts = new Set([
    "TOKEN", "SECRET", "PASSWORD", "PASSWD", "PRIVATE",
    "CREDENTIAL", "CREDENTIALS", "KEY", "AUTH", "SESSION",
    "COOKIE", "BEARER", "DSN", "OAUTH", "JWT"]);
  return name.toUpperCase().split("_")
    .some((part) => parts.has(part));
}

// 🔐 Botオーナーかどうか（未設定時は常にfalse、安全側）
export function isBotOwner(ir, userId) {
  if (!/^[0-9]{17,20}$/.test(String(userId ?? ""))) return false;
  if ((ir.bot.owner_ids ?? []).includes(String(userId))) return true;
  const envName = ir.bot.owner_env ?? "";
  if (!envName || isSecretEnvName(envName)) return false;
  return envList(envName).includes(String(userId));
}

// 💡 クールダウン案内文（Python版と同じ文面）
function cooldownNotice(remaining) {
  const wait = Math.max(1, Math.ceil(remaining));
  const text = wait >= 3600 ? `約${Math.ceil(wait / 3600)}時間`
    : wait >= 60 ? `約${Math.ceil(wait / 60)}分`
    : `あと${wait}秒`;
  return `クールダウン中です。${text}待ってからもう一度試してください。`;
}

// 📌 実行制限の判定（実行できる場合は空文字）
// 💡 actor: {userId, guildId, channelId,
// 💡 permissions(BigInt|null), botPermissions(BigInt|null)}
// 💡 cooldowns: Map（呼び出し側が保持する）
export function commandNotice(ir, cmd, actor, cooldowns) {
  if (!cmd) return "";
  const restricted = actor.installUser ||
    (cmd.guild_ids ?? []).length > 0 ||
    (cmd.channel_ids ?? []).length > 0 || cmd.channel_env ||
    (cmd.permissions ?? []).length > 0 ||
    (cmd.bot_permissions ?? []).length > 0 || cmd.bot_owner_only ||
    cmd.guild_only || cmd.contexts != null ||
    cmd.installs != null ||
    (cmd.cooldown_seconds ?? 0) > 0;
  if (!restricted) return "";
  // 💡 文脈・インストール・サーバー指定
  const installs = cmd.installs ?? ["guild"];
  const install = actor.installUser ? "user" : "guild";
  if (!installs.includes(install)) {
    return actor.installUser
      ? "このコマンドはユーザーインストールでは使えません。"
      : "このコマンドはサーバーへのインストールでは使えません。";
  }
  const context = actor.context ??
    (actor.guildId ? "guild" : "bot_dm");
  if ((cmd.guild_ids ?? []).length > 0) {
    if (context !== "guild" ||
        !cmd.guild_ids.includes(String(actor.guildId))) {
      return "このコマンドはこのサーバーでは使えません。";
    }
  } else if (cmd.contexts != null) {
    if (!cmd.contexts.includes(context)) {
      return context === "guild"
        ? "このコマンドはサーバー内では使えません。"
        : "このコマンドはサーバー内だけで使えます。";
    }
  } else if (cmd.guild_only && context !== "guild") {
    return "このコマンドはサーバー内だけで使えます。";
  }
  if ((cmd.channel_ids ?? []).length > 0 || cmd.channel_env) {
    // 💡 env設定時は上書き、未設定で宣言側IDがあればそちら、
    // 💡 無ければ空＝どこでも不可（Python版と同じ）
    let allowed = (cmd.channel_ids ?? []).map(String);
    if (cmd.channel_env && !isSecretEnvName(cmd.channel_env)) {
      const envIds = envList(cmd.channel_env)
        .filter((id) => /^[0-9]+$/.test(id));
      if (envIds.length > 0) allowed = envIds;
      else if ((process.env[cmd.channel_env] ?? "").trim()) {
        allowed = [];
      }
    }
    if (!allowed.includes(String(actor.channelId ?? ""))) {
      return "このコマンドは決められたチャンネルでだけ使えます。";
    }
  }
  if ((cmd.permissions ?? []).length > 0) {
    if (context !== "guild" || actor.permissions == null) {
      return "このコマンドを使う権限がありません。";
    }
    const bits = BigInt(actor.permissions);
    if ((bits & (1n << 3n)) === 0n) {
      for (const name of cmd.permissions) {
        const bit = PERMISSION_BITS[name];
        if (bit === undefined || (bits & (1n << bit)) === 0n) {
          return "このコマンドを使う権限がありません。";
        }
      }
    }
  }
  if (cmd.bot_owner_only && !isBotOwner(ir, actor.userId)) {
    return "この操作はBotのオーナーだけが使えます。";
  }
  // 🔐 Bot側権限（Python版と同じくpermissionsと
  // 🔐 bot_permissionsの両方をBotが持つこと。
  // 🔐 DM・判定材料なしは通す。administratorは全許可）
  const botRequired = [...(cmd.permissions ?? []),
    ...(cmd.bot_permissions ?? [])];
  if (actor.guildId && botRequired.length > 0 &&
      actor.botPermissions != null) {
    let bits;
    try {
      bits = BigInt(actor.botPermissions);
    } catch {
      return "Botに必要な権限がありません。" +
        "Botの権限とロール順位を確認してください。";
    }
    if ((bits & (1n << 3n)) === 0n) {
      for (const name of botRequired) {
        const bit = PERMISSION_BITS[name];
        if (bit === undefined || (bits & (1n << bit)) === 0n) {
          return "Botに必要な権限がありません。" +
            "Botの権限とロール順位を確認してください。";
        }
      }
    }
  }
  const seconds = cmd.cooldown_seconds ?? 0;
  if (seconds > 0 && cooldowns) {
    const scope = cmd.cooldown_scope ?? "user";
    const scopeId = scope === "guild"
      ? (actor.guildId || `dm:${actor.userId}`)
      : scope === "channel"
        ? (actor.channelId || `dm:${actor.userId}`)
        : scope === "global" ? "global" : actor.userId;
    const key = `${cmd.kind}:${(cmd.path ?? [cmd.name]).join(" ")}` +
      `:${scope}:${scopeId}`;
    const now = Date.now() / 1000;
    const uses = (cooldowns.get(key) ?? [])
      .filter((used) => now - used < seconds);
    if (uses.length >= Math.max(1, cmd.cooldown_rate ?? 1)) {
      cooldowns.set(key, uses);
      return cooldownNotice(seconds - (now - uses[0]));
    }
    uses.push(now);
    cooldowns.set(key, uses);
  }
  return "";
}

// 📌 コマンド登録計画（全体用とサーバー限定用）
// 💡 guild_ids指定はそのサーバーへだけ登録し全体には出さない。
// 🔐 default_member_permissionsはpermissionsだけで、
// 🔐 bot_permissionsは登録へ出さない（Python版と同じ）
export function registrationPlan(ir) {
  const optionJson = (o) => ({
    name: o.name, description: o.description || o.name,
    type: { string: 3, integer: 4, boolean: 5, number: 10,
            user: 6, channel: 7, role: 8, mentionable: 9,
            attachment: 11 }[o.type] ?? 3,
    required: Boolean(o.required),
    choices: (o.choices ?? []).map((c) => ({
      name: c.name, value: c.value })),
  });
  // 💡 contexts・installs・guild_only・権限を表示制御へ反映する
  const applyRestrictions = (entry, decl) => {
    const contextNumbers = {
      guild: 0, bot_dm: 1, private_channel: 2};
    if (decl.contexts != null) {
      entry.contexts = decl.contexts
        .map((name) => contextNumbers[name])
        .filter((num) => num !== undefined);
    } else if (decl.guild_only) {
      entry.contexts = [0];
    }
    const installNumbers = {guild: 0, user: 1};
    if (decl.installs != null) {
      entry.integration_types = decl.installs
        .map((name) => installNumbers[name])
        .filter((num) => num !== undefined);
    }
    if ((decl.permissions ?? []).length > 0) {
      let bits = 0n;
      for (const name of decl.permissions) {
        const bit = PERMISSION_BITS[name];
        if (bit !== undefined) bits |= 1n << bit;
      }
      entry.default_member_permissions = bits.toString();
    }
    return entry;
  };
  // 💡 グループ宣言を探す（入れ子は経路で辿る）
  const findGroup = (path) => {
    let groups = ir.command_groups ?? [];
    let found = null;
    for (const name of path) {
      found = groups.find((g) => g.name === name) ?? null;
      if (!found) return null;
      groups = found.groups ?? [];
    }
    return found;
  };
  // 💡 旧IR（グループに制限情報なし）向けに配下の共通制限を導く
  const derivedGroup = (name) => {
    const cmds = (ir.commands ?? []).filter((cmd) => {
      const path = cmd.path ?? [cmd.name];
      return path.length > 1 && path[0] === name;
    });
    const out = {};
    if (cmds.length === 0) return out;
    for (const key of ["guild_ids", "contexts", "installs"]) {
      const first = JSON.stringify(cmds[0][key] ?? null);
      if (cmds.every((cmd) =>
          JSON.stringify(cmd[key] ?? null) === first) &&
          cmds[0][key] != null) {
        out[key] = cmds[0][key];
      }
    }
    if (cmds.every((cmd) => cmd.guild_only)) {
      out.guild_only = true;
    }
    return out;
  };
  const plan = {global: [], guilds: {}};
  const place = (entry, decl) => {
    const guildIds = decl.guild_ids ?? [];
    if (guildIds.length === 0) {
      plan.global.push(entry);
      return;
    }
    for (const guildId of guildIds) {
      (plan.guilds[String(guildId)] ??= []).push(entry);
    }
  };
  const byPath = new Map();
  for (const cmd of ir.commands ?? []) {
    const path = cmd.path ?? [cmd.name];
    if (path.length === 1) {
      place(applyRestrictions({
        name: cmd.name,
        description: cmd.description || cmd.name,
        options: (cmd.options ?? []).map(optionJson)}, cmd), cmd);
      continue;
    }
    let parent = byPath.get(path[0]);
    if (!parent) {
      const group = findGroup([path[0]]);
      const derived = derivedGroup(path[0]);
      const decl = group
        ? {...derived, ...group,
           guild_ids: group.guild_ids ?? derived.guild_ids,
           contexts: group.contexts ?? derived.contexts,
           installs: group.installs ?? derived.installs}
        : derived;
      parent = applyRestrictions({
        name: path[0],
        description: group?.description || path[0],
        options: []}, decl);
      byPath.set(path[0], parent);
      place(parent, decl);
    }
    const leaf = {
      name: path[path.length - 1], type: 1,
      description: cmd.description || cmd.name,
      options: (cmd.options ?? []).map(optionJson)};
    if (path.length === 2) {
      parent.options.push(leaf);
    } else {
      let sub = parent.options.find(
        (o) => o.type === 2 && o.name === path[1]);
      if (!sub) {
        sub = {name: path[1], type: 2,
          description: findGroup(path.slice(0, 2))?.description ||
            path[1],
          options: []};
        parent.options.push(sub);
      }
      sub.options.push(leaf);
    }
  }
  for (const cmd of ir.context_menus ?? []) {
    place(applyRestrictions({
      name: cmd.name,
      type: cmd.kind === "context_message" ? 3 : 2}, cmd), cmd);
  }
  return plan;
}

// 💡 受信した埋め込みを送信時と同じ名前の平らなレコードにする
function embedRecord(embed) {
  const text = (value) => value == null ? "" : String(value);
  const color = typeof embed?.color === "number"
    ? "#" + (embed.color & 0xffffff).toString(16)
      .padStart(6, "0").toUpperCase() : "";
  const fields = (embed?.fields ?? []).map((field) => ({
    name: text(field.name), value: text(field.value),
    inline: Boolean(field.inline),
  }));
  const stamp = embed?.timestamp;
  return {
    title: text(embed?.title),
    description: text(embed?.description),
    url: text(embed?.url),
    type: text(embed?.data?.type ?? embed?.type),
    color,
    timestamp: stamp instanceof Date ? stamp.toISOString()
      : text(stamp),
    footer: text(embed?.footer?.text),
    footer_icon: text(embed?.footer?.iconURL ??
      embed?.footer?.icon_url),
    author: text(embed?.author?.name),
    author_url: text(embed?.author?.url),
    author_icon: text(embed?.author?.iconURL ??
      embed?.author?.icon_url),
    thumbnail: text(embed?.thumbnail?.url),
    thumbnail_width: Number(embed?.thumbnail?.width ?? 0),
    thumbnail_height: Number(embed?.thumbnail?.height ?? 0),
    image: text(embed?.image?.url),
    image_width: Number(embed?.image?.width ?? 0),
    image_height: Number(embed?.image?.height ?? 0),
    video: text(embed?.video?.url),
    provider: text(embed?.provider?.name),
    provider_url: text(embed?.provider?.url),
    fields,
    field_count: fields.length,
  };
}

class Stop extends Error {}
class Break extends Error {}
class Continue extends Error {}
class ThrowValue extends Error {
  constructor(value) { super("throw"); this.value = value; }
}
// 💡 打ち間違いの候補（近い名前が1件だけある場合）
function suggestion(name, candidates) {
  const dist = (a, b) => {
    const dp = Array.from({ length: a.length + 1 },
      (_, i) => [i, ...Array(b.length).fill(0)]);
    for (let j = 0; j <= b.length; j += 1) dp[0][j] = j;
    for (let i = 1; i <= a.length; i += 1) {
      for (let j = 1; j <= b.length; j += 1) {
        dp[i][j] = Math.min(dp[i - 1][j] + 1, dp[i][j - 1] + 1,
          dp[i - 1][j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
      }
    }
    return dp[a.length][b.length];
  };
  const close = [...new Set(candidates)]
    .filter((c) => dist(name, c) <= Math.max(1, name.length / 3));
  return close.length === 1 ? `もしかして ${close[0]} ですか。` : "";
}
class ReturnValue extends Error {
  constructor(value) { super("return"); this.value = value; }
}

// 💡 値の文字列化（Python実行系とそろえる）
function toText(value) {
  if (value === null || value === undefined) return "";
  return String(value);
}

// 💡 純粋な組み込み（文字列・数値・レコード・リスト）
const PURE_MISSING = Symbol("pure-missing");
function pureBuiltin(name, args, state) {
  const t = (v) => toText(v);
  const n = (v) => Number(v);
  // 💡 dry-runでは乱数の種と現在時刻を固定し、実行系や
  // 実行時刻でアクション列がぶれないようにする
  const nextRandom = () => {
    state.rngState = (state.rngState + 0x6D2B79F5) >>> 0;
    let value = state.rngState;
    value = Math.imul(value ^ (value >>> 15), value | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
    return ((value ^ (value >>> 14)) >>> 0) / 4294967296;
  };
  const currentMoment = () => state.dryRun
    ? new Date(Date.UTC(2026, 0, 1)) : new Date();
  const defaultZone = state.ir?.bot?.timezone || "Asia/Tokyo";
  const roundHalf = (v, d) => {
    const f = 10 ** d;
    const r = Math.floor(Math.abs(v) * f + 0.5) / f;
    const signed = v < 0 ? -r : r;
    return d <= 0 ? Math.trunc(signed) : signed;
  };
  switch (name) {
    case "trim": case "strip":
      return args.length === 1 ? t(args[0]).trim() : PURE_MISSING;
    case "lower": return args.length === 1 ? t(args[0]).toLowerCase() : PURE_MISSING;
    case "upper": return args.length === 1 ? t(args[0]).toUpperCase() : PURE_MISSING;
    case "title_case":
      return args.length === 1
        ? t(args[0]).toLowerCase().replace(/(^|[^A-Za-z])([a-z])/g,
            (_, p, c) => p + c.toUpperCase()) : PURE_MISSING;
    case "capitalize":
      return args.length === 1
        ? t(args[0]).charAt(0).toUpperCase() +
          t(args[0]).slice(1).toLowerCase() : PURE_MISSING;
    case "reverse_text":
      return args.length === 1 ? [...t(args[0])].reverse().join("") : PURE_MISSING;
    case "lines":
      return args.length === 1 ? t(args[0]).split(/\r\n|\r|\n/).slice(0, 10000) : PURE_MISSING;
    case "words":
      return args.length === 1 ? t(args[0]).split(/\s+/).filter(Boolean).slice(0, 10000) : PURE_MISSING;
    case "is_blank": return args.length === 1 ? !t(args[0]).trim() : PURE_MISSING;
    case "starts_with": return args.length === 2 ? t(args[0]).startsWith(t(args[1])) : PURE_MISSING;
    case "ends_with": return args.length === 2 ? t(args[0]).endsWith(t(args[1])) : PURE_MISSING;
    case "index_of": case "find_text":
      return args.length === 2 ? t(args[0]).indexOf(t(args[1])) : PURE_MISSING;
    case "last_index_of":
      return args.length === 2 ? t(args[0]).lastIndexOf(t(args[1])) : PURE_MISSING;
    case "remove_prefix": {
      if (args.length !== 2) return PURE_MISSING;
      const [a, b] = [t(args[0]), t(args[1])];
      return b && a.startsWith(b) ? a.slice(b.length) : a;
    }
    case "remove_suffix": {
      if (args.length !== 2) return PURE_MISSING;
      const [a, b] = [t(args[0]), t(args[1])];
      return b && a.endsWith(b) ? a.slice(0, -b.length) : a;
    }
    case "count_text": {
      if (args.length !== 2) return PURE_MISSING;
      if (!t(args[1])) throw new Error("count_text の2番目が空です。");
      return t(args[0]).split(t(args[1])).length - 1;
    }
    case "replace": {
      if (args.length !== 3) return PURE_MISSING;
      if (!t(args[1])) throw new Error("replace の2番目が空です。");
      const r = t(args[0]).split(t(args[1])).join(t(args[2]));
      if (r.length > 100000) throw new Error("replace の結果が長すぎます。");
      return r;
    }
    case "split": {
      if (args.length === 1) return t(args[0]).split(/\s+/).filter(Boolean).slice(0, 10000);
      if (args.length !== 2) return PURE_MISSING;
      if (!t(args[1])) throw new Error("split の区切りが空です。");
      const parts = t(args[0]).split(t(args[1]));
      if (parts.length > 10000) throw new Error("split の結果は10000件までです。");
      return parts;
    }
    case "substring": case "slice_text": {
      if (args.length < 2 || args.length > 3) return PURE_MISSING;
      const s = t(args[0]);
      let start = Math.trunc(n(args[1]));
      let end = args.length > 2 ? Math.trunc(n(args[2])) : s.length;
      if (start < 0) start += s.length;
      if (end < 0) end += s.length;
      start = Math.min(Math.max(start, 0), s.length);
      end = Math.min(Math.max(end, 0), s.length);
      return end >= start ? s.slice(start, end) : "";
    }
    case "repeat_text": {
      if (args.length !== 2) return PURE_MISSING;
      const c = Math.trunc(n(args[1]));
      if (c < 0 || c > 10000 || t(args[0]).length * c > 100000) {
        throw new Error("repeat_text の結果は100000文字までです。");
      }
      return t(args[0]).repeat(c);
    }
    case "pad_left": case "pad_right": {
      if (args.length < 2 || args.length > 3) return PURE_MISSING;
      const width = Math.trunc(n(args[1]));
      const fill = args.length > 2 ? t(args[2]) : " ";
      if (width < 0 || width > 10000 || fill.length !== 1) {
        throw new Error(`${name} の幅は0〜10000、埋める文字は1文字にしてください。`);
      }
      return name === "pad_left"
        ? t(args[0]).padStart(width, fill)
        : t(args[0]).padEnd(width, fill);
    }
    case "truncate_text": {
      if (args.length < 2 || args.length > 3) return PURE_MISSING;
      const s = t(args[0]); const limit = Math.trunc(n(args[1]));
      const suffix = args.length > 2 ? t(args[2]) : "…";
      if (s.length <= limit) return s;
      if (limit <= suffix.length) return suffix.slice(0, limit);
      return s.slice(0, limit - suffix.length) + suffix;
    }
    case "parse_number": case "to_number": {
      if (args.length !== 1) return PURE_MISSING;
      if (typeof args[0] === "number") return args[0];
      const v = Number(t(args[0]).trim().replaceAll(",", ""));
      if (!Number.isFinite(v)) {
        throw new Error(`${name} で数値にできませんでした: ${t(args[0]).slice(0, 50)}`);
      }
      return Number.isInteger(v) ? Math.trunc(v) : v;
    }
    case "to_text": case "to_string":
      return args.length === 1 ? toText(args[0]) : PURE_MISSING;
    case "format_number": {
      if (args.length < 1 || args.length > 2) return PURE_MISSING;
      const d = args.length > 1 ? Math.trunc(n(args[1])) : 0;
      return n(args[0]).toLocaleString("en-US",
        {minimumFractionDigits: d, maximumFractionDigits: d});
    }
    case "abs_number": return args.length === 1 ? Math.abs(n(args[0])) : PURE_MISSING;
    case "floor_number": return args.length === 1 ? Math.floor(n(args[0])) : PURE_MISSING;
    case "ceil_number": return args.length === 1 ? Math.ceil(n(args[0])) : PURE_MISSING;
    case "round_number":
      return args.length >= 1 && args.length <= 2
        ? roundHalf(n(args[0]), args.length > 1 ? Math.trunc(n(args[1])) : 0)
        : PURE_MISSING;
    case "percent": case "format_percent": {
      if (args.length < 1 || args.length > 2) return PURE_MISSING;
      const d = args.length > 1 ? Math.trunc(n(args[1])) : 1;
      const v = roundHalf(n(args[0]) * 100, d);
      return d <= 0 ? `${Math.trunc(v)}%` : `${v.toFixed(d)}%`;
    }
    case "clamp_number":
      return args.length === 3
        ? Math.min(Math.max(n(args[0]), n(args[1])), n(args[2])) : PURE_MISSING;
    case "min_number":
      return args.length === 2 ? Math.min(n(args[0]), n(args[1])) : PURE_MISSING;
    case "max_number":
      return args.length === 2 ? Math.max(n(args[0]), n(args[1])) : PURE_MISSING;
    case "keys": return args.length === 1 ? Object.keys(args[0]) : PURE_MISSING;
    case "values": case "dict_values":
      return args.length === 1 ? Object.values(args[0]) : PURE_MISSING;
    case "entries": case "dict_entries":
      return args.length === 1
        ? Object.entries(args[0]).map(([key, value]) => ({key, value}))
        : PURE_MISSING;
    case "dict_get": case "get_value":
      return args.length >= 2 && args.length <= 3
        ? (args[0][t(args[1])] ?? (args.length > 2 ? args[2] : null))
        : PURE_MISSING;
    case "dict_set": case "set_value":
      if (args.length !== 3) return PURE_MISSING;
      args[0][t(args[1])] = args[2];
      return args[0];
    case "dict_remove": case "remove_key": case "delete_key": {
      if (args.length !== 2) return PURE_MISSING;
      const v = args[0][t(args[1])] ?? null;
      delete args[0][t(args[1])];
      return v;
    }
    case "dict_has": case "has_key":
      return args.length === 2 ? Object.hasOwn(args[0], t(args[1])) : PURE_MISSING;
    case "dict_merge": case "merge_records": case "merge":
      return args.length === 2 ? {...args[0], ...args[1]} : PURE_MISSING;
    case "dict_from_entries": {
      if (args.length !== 1) return PURE_MISSING;
      const record = {};
      for (const item of args[0]) {
        if (item && typeof item === "object" && "key" in item) {
          record[toText(item.key)] = item.value ?? null;
        } else if (Array.isArray(item) && item.length === 2) {
          record[toText(item[0])] = item[1];
        } else {
          throw new Error("dict_from_entries には key と value を持つレコードのリストが必要です。");
        }
      }
      return record;
    }
    case "range": {
      if (args.length < 1 || args.length > 3) return PURE_MISSING;
      const nums = args.map((a) => Math.trunc(n(a)));
      const [start, end, step] = nums.length === 1
        ? [0, nums[0], 1]
        : nums.length === 2 ? [nums[0], nums[1], 1] : nums;
      if (step === 0) throw new Error("range の刻みは0にできません。");
      const result = [];
      for (let i = start; step > 0 ? i < end : i > end; i += step) {
        result.push(i);
        if (result.length > 10000) throw new Error("range は10000件までです。");
      }
      return result;
    }
    case "enumerate":
      return args.length === 1
        ? args[0].map((value, index) => ({index, value})) : PURE_MISSING;
    case "sort_list": case "sorted_list": {
      if (args.length < 1 || args.length > 2) return PURE_MISSING;
      const items = [...args[0]];
      items.sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
      if (args.length > 1 && args[1]) items.reverse();
      return items;
    }
    case "reverse_list": case "reversed_list":
      return args.length === 1 ? [...args[0]].reverse() : PURE_MISSING;
    case "unique_list": case "unique": {
      if (args.length !== 1) return PURE_MISSING;
      const result = [];
      for (const item of args[0]) {
        if (!result.some((r) => JSON.stringify(r) === JSON.stringify(item))) {
          result.push(item);
        }
      }
      return result;
    }
    case "join":
      return args.length >= 1 && args.length <= 2
        ? args[0].map((v) => toText(v))
            .join(args.length > 1 ? t(args[1]) : "、")
        : PURE_MISSING;
    case "first": case "last":
      return args.length === 1
        ? (args[0].length ? (name === "first" ? args[0][0] : args[0][args[0].length - 1]) : null)
        : PURE_MISSING;
    case "sum": {
      if (args.length !== 1) return PURE_MISSING;
      const total = args[0].reduce((acc, v) => acc + n(v), 0);
      return Number.isInteger(total) ? Math.trunc(total) : total;
    }

    case "random_int": {
      if (args.length !== 2) return PURE_MISSING;
      const low = n(args[0]);
      const high = n(args[1]);
      if (!Number.isInteger(low) || !Number.isInteger(high)) {
        throw new Error("random_int の引数は整数にしてください。");
      }
      if (low > high) {
        throw new Error(
          "random_int は小さい順に書いてください" +
          "（例: random_int(1, 6)）。");
      }
      return Math.floor(low + nextRandom() * (high - low + 1));
    }
    case "random_number": {
      if (args.length !== 0 && args.length !== 2) {
        return PURE_MISSING;
      }
      if (!args.length) return nextRandom();
      const low = n(args[0]);
      const high = n(args[1]);
      if (low > high) {
        throw new Error(
          "random_number は小さい順に書いてください。");
      }
      return low + nextRandom() * (high - low);
    }
    case "chance": {
      if (args.length !== 1) return PURE_MISSING;
      const probability = n(args[0]);
      if (!(probability >= 0 && probability <= 1)) {
        throw new Error(
          "chance は0〜1の割合で書いてください" +
          "（例: chance(0.05)）。");
      }
      return nextRandom() < probability;
    }
    case "choice": case "random_choice": {
      if (args.length !== 1) return PURE_MISSING;
      if (!Array.isArray(args[0])) {
        throw new Error(`${name} の引数はリストにしてください。`);
      }
      if (!args[0].length) {
        throw new Error(`${name} のリストが空です。`);
      }
      return args[0][Math.floor(nextRandom() * args[0].length)];
    }
    case "shuffle": {
      if (args.length !== 1) return PURE_MISSING;
      if (!Array.isArray(args[0])) {
        throw new Error("shuffle の引数はリストにしてください。");
      }
      const items = [...args[0]];
      for (let index = items.length - 1; index > 0; index -= 1) {
        const other = Math.floor(nextRandom() * (index + 1));
        [items[index], items[other]] = [items[other], items[index]];
      }
      return items;
    }
    case "now": case "now_text": case "today": case "current_time": {
      if (args.length > 1) return PURE_MISSING;
      const record = datetimeRecord(currentMoment(),
        args.length ? t(args[0]) : defaultZone);
      if (name === "now") return record;
      if (name === "now_text") return record.iso;
      return name === "today" ? record.date : record.time;
    }
    case "timestamp":
      return args.length === 0
        ? Math.floor(currentMoment().getTime() / 1000)
        : args.length === 1
          ? Math.floor(parseMoment(args[0]).getTime() / 1000)
          : PURE_MISSING;
    case "date_parts": case "parse_datetime":
      return args.length >= 1 && args.length <= 2
        ? datetimeRecord(parseMoment(args[0],
            args.length > 1 ? t(args[1]) : defaultZone),
            args.length > 1 ? t(args[1]) : defaultZone)
        : PURE_MISSING;
    case "format_datetime": {
      if (args.length < 2 || args.length > 3) return PURE_MISSING;
      const zone = args.length > 2 ? t(args[2]) : defaultZone;
      const record = datetimeRecord(parseMoment(args[0], zone), zone);
      const pad = (v, w = 2) => String(v).padStart(w, "0");
      return t(args[1])
        .replaceAll("%Y", String(record.year))
        .replaceAll("%y", pad(record.year % 100))
        .replaceAll("%m", pad(record.month))
        .replaceAll("%d", pad(record.day))
        .replaceAll("%H", pad(record.hour))
        .replaceAll("%M", pad(record.minute))
        .replaceAll("%S", pad(record.second))
        .replaceAll("%%", "%");
    }
    case "add_seconds": case "add_minutes":
    case "add_hours": case "add_days": {
      if (args.length < 2 || args.length > 3) return PURE_MISSING;
      const factor = {add_seconds: 1, add_minutes: 60,
        add_hours: 3600, add_days: 86400}[name];
      const zone = args.length > 2 ? t(args[2]) : defaultZone;
      const shifted = new Date(parseMoment(args[0], zone).getTime() +
        n(args[1]) * factor * 1000);
      return datetimeRecord(shifted, zone).iso;
    }
    case "seconds_between": case "minutes_between":
    case "hours_between": case "days_between":
    case "is_before": case "is_after": {
      if (args.length !== 2) return PURE_MISSING;
      const first = parseMoment(args[0]);
      const second = parseMoment(args[1]);
      if (name === "is_before") return first < second;
      if (name === "is_after") return first > second;
      const factor = {seconds_between: 1, minutes_between: 60,
        hours_between: 3600, days_between: 86400}[name];
      const value = (second - first) / 1000 / factor;
      return Number.isInteger(value) ? Math.trunc(value) : value;
    }
    case "weekday": case "weekday_name": case "is_today": {
      if (args.length < 1 || args.length > 2) return PURE_MISSING;
      const zone = args.length > 1 ? t(args[1]) : defaultZone;
      const record = datetimeRecord(parseMoment(args[0], zone), zone);
      if (name === "weekday") return record.weekday;
      if (name === "weekday_name") return record.weekday_name;
      return record.date === datetimeRecord(currentMoment(), zone).date;
    }
    case "time_until":
      return args.length === 1
        ? Math.trunc((parseMoment(args[0]) - currentMoment().getTime()) / 1000)
        : PURE_MISSING;
    case "duration_text": {
      if (args.length !== 1) return PURE_MISSING;
      let seconds = Math.trunc(n(args[0]));
      const sign = seconds < 0 ? "-" : "";
      let rest = Math.abs(seconds);
      const days = Math.floor(rest / 86400); rest %= 86400;
      const hours = Math.floor(rest / 3600); rest %= 3600;
      const minutes = Math.floor(rest / 60);
      const secs = rest % 60;
      const parts = [];
      if (days) parts.push(`${days}日`);
      if (hours) parts.push(`${hours}時間`);
      if (minutes) parts.push(`${minutes}分`);
      if (secs || !parts.length) parts.push(`${secs}秒`);
      return sign + parts.join("");
    }
    default:
      return PURE_MISSING;
  }
}


// 💡 日時レコード（Python版と同じ項目）
function datetimeRecord(moment, zone) {
  const parts = {};
  for (const part of new Intl.DateTimeFormat("en-CA", {
    timeZone: zone, year: "numeric", month: "2-digit",
    day: "2-digit", hour: "2-digit", minute: "2-digit",
    second: "2-digit", hourCycle: "h23", weekday: "short",
  }).formatToParts(moment)) {
    parts[part.type] = part.value;
  }
  const weekdayNames = {Mon: "monday", Tue: "tuesday",
    Wed: "wednesday", Thu: "thursday", Fri: "friday",
    Sat: "saturday", Sun: "sunday"};
  const weekdayNumbers = {monday: 1, tuesday: 2, wednesday: 3,
    thursday: 4, friday: 5, saturday: 6, sunday: 7};
  const weekdayName = weekdayNames[parts.weekday];
  const date = `${parts.year}-${parts.month}-${parts.day}`;
  const time = `${parts.hour}:${parts.minute}:${parts.second}`;
  // 💡 isoのオフセットはUTCとの差から求める
  const asUtc = Date.UTC(Number(parts.year), Number(parts.month) - 1,
    Number(parts.day), Number(parts.hour), Number(parts.minute),
    Number(parts.second));
  const offsetMinutes = Math.round((asUtc - moment.getTime()) / 60000);
  const sign = offsetMinutes < 0 ? "-" : "+";
  const abs = Math.abs(offsetMinutes);
  const offset = `${sign}${String(Math.floor(abs / 60)).padStart(2, "0")}:` +
    `${String(abs % 60).padStart(2, "0")}`;
  return {
    iso: `${date}T${time}${offset}`, date, time,
    year: Number(parts.year), month: Number(parts.month),
    day: Number(parts.day), hour: Number(parts.hour),
    minute: Number(parts.minute), second: Number(parts.second),
    weekday: weekdayNumbers[weekdayName],
    weekday_name: weekdayName,
    timestamp: Math.floor(moment.getTime() / 1000),
    timezone: zone,
  };
}
function parseMoment(value, zone = "Asia/Tokyo") {
  if (value && typeof value === "object") {
    value = value.timestamp ?? value.iso ?? value.date ?? value;
  }
  if (typeof value === "number") return new Date(value * 1000);
  const text = toText(value).trim();
  // 💡 日付だけ・オフセットなし日時は、実行環境のタイムゾーン
  // ではなく指定タイムゾーンで解釈してPython実行系とそろえる
  const local = text.match(
    /^(\d{4})-(\d{2})-(\d{2})(?:[T ](\d{2}):(\d{2})(?::(\d{2}))?)?$/);
  if (local) {
    const wanted = Date.UTC(
      Number(local[1]), Number(local[2]) - 1, Number(local[3]),
      Number(local[4] ?? 0), Number(local[5] ?? 0),
      Number(local[6] ?? 0));
    let moment = wanted;
    for (let attempt = 0; attempt < 2; attempt += 1) {
      const record = datetimeRecord(new Date(moment), zone);
      const shown = Date.UTC(
        record.year, record.month - 1, record.day,
        record.hour, record.minute, record.second);
      const adjusted = wanted - (shown - moment);
      if (adjusted === moment) break;
      moment = adjusted;
    }
    return new Date(moment);
  }
  const parsed = new Date(text);
  if (Number.isNaN(parsed.getTime())) {
    throw new Error(`日時 ${text.slice(0, 60)} を読み取れませんでした。`);
  }
  return parsed;
}

export class IrVm {
  constructor(ir, storePath = null) {
    if (ir.format !== IR_FORMAT) {
      throw new Error(`中間表現の形式が違います: ${ir.format}`);
    }
    if (!SUPPORTED_IR_VERSIONS.includes(ir.version)) {
      throw new Error(
        `中間表現の版に対応していません: ${ir.version}` +
        `（対応: ${SUPPORTED_IR_VERSIONS.join(", ")}）。` +
        "saba compile で作り直してください。");
    }
    this.ir = ir;
    this.actions = [];
    this.steps = 0;
    this.dryRun = false;
    this.rngState = Math.floor(Math.random() * 4294967296) >>> 0;
    this.functions = new Map(
      (ir.functions ?? []).map((f) => [f.name, f]));
    // 💡 storeは実行系が保持する。保存先はホスト指定時のみ
    this.storePath = storePath;
    this.storeData = {};
    if (storePath && existsSync(storePath)) {
      try {
        this.storeData = JSON.parse(readFileSync(storePath, "utf-8"));
      } catch {
        throw new Error(
          "storeの保存ファイルを読めません。" +
          "壊れている場合は退避してから再実行してください。");
      }
    }
    // 💡 履歴と未実行リマインダーもホスト指定ファイルへ残す
    this.histories = this.storeData.__histories__ ??= {};
    this.pendingReminders = this.storeData.__reminders__ ??= [];
  }

  storeFor(scopeName, context, memberId = null, guildId = null) {
    const decl = (this.ir.stores ?? [])
      .find((st) => st.scope === scopeName);
    if (!decl) {
      throw new Error(
        `${scopeName} のstoreが宣言されていません。` +
        `store ${scopeName} { ... } を追加してください。`);
    }
    const gid = guildId ?? context.guild?.id ?? "dry-run-guild";
    const mid = memberId ?? context.member?.id ??
      context.author?.id ?? "dry-run-member";
    const key = scopeName === "global" ? "global"
      : scopeName === "guild" ? `guild:${gid}`
      : `member:${gid}:${mid}`;
    const bucket = this.storeData[key] ??= {};
    for (const f of decl.fields) {
      if (!(f.name in bucket)) {
        bucket[f.name] = f.has_default
          ? structuredClone(f.default) : null;
      }
    }
    return bucket;
  }

  scope(context) {
    const scope = { ...context, __context__: context };
    for (const st of this.ir.stores ?? []) {
      scope[`${st.scope}_store`] = this.storeFor(st.scope, context);
    }
    return scope;
  }

  saveStore() {
    if (this.storePath) {
      writeFileSync(this.storePath,
        JSON.stringify(this.storeData), "utf-8");
    }
  }

  runHandler(event, context, targetId = null) {
    for (const handler of this.ir.handlers ?? []) {
      if (handler.event !== event) continue;
      if (targetId !== null && handler.target_id !== targetId) {
        continue;
      }
      this.runBody(handler.body, this.scope(context));
    }
    this.saveStore();
    return this.actions;
  }

  runModal(modalId, values, context) {
    return this.runHandler("modal", { ...context, ...values },
      modalId);
  }

  runSchedule(name, context) {
    const sc = (this.ir.schedules ?? []).find((x) => x.name === name);
    if (!sc) {
      throw new Error(`scheduleがありません: ${name}。` +
        suggestion(name,
          (this.ir.schedules ?? []).map((x) => x.name)));
    }
    this.runBody(sc.body, this.scope(context));
    this.saveStore();
    return this.actions;
  }

  runCommand(name, options, context) {
    const cmd = (this.ir.commands ?? []).find((c) =>
      (c.path ?? [c.name]).join(" ") === name || c.name === name);
    if (!cmd) {
      throw new Error(`コマンドがありません: ${name}。` +
        suggestion(name, (this.ir.commands ?? [])
          .map((c) => (c.path ?? [c.name]).join(" "))));
    }
    const scope = this.scope(context);
    for (const opt of cmd.options) {
      if (opt.name in options) scope[opt.name] = options[opt.name];
      else if (opt.has_default) scope[opt.name] = opt.default;
    }
    this.runBody(cmd.body, scope);
    this.saveStore();
    return this.actions;
  }


  runContextMenu(name, context, kind = null) {
    const cmd = (this.ir.context_menus ?? []).find((c) =>
      c.name === name && (kind === null || c.kind === kind));
    if (!cmd) {
      throw new Error(`コンテキストメニューがありません: ${name}。` +
        suggestion(name,
          (this.ir.context_menus ?? []).map((c) => c.name)));
    }
    this.runBody(cmd.body, this.scope(context));
    this.saveStore();
    return this.actions;
  }

  runPrefixCommand(name, options, context) {
    const cmd = (this.ir.prefix_commands ?? []).find((c) =>
      c.name === name || (c.aliases ?? []).includes(name));
    if (!cmd) {
      const names = [];
      for (const c of this.ir.prefix_commands ?? []) {
        names.push(c.name, ...(c.aliases ?? []));
      }
      throw new Error(
        `プレフィックスコマンドがありません: ${name}。` +
        suggestion(name, names));
    }
    const scope = this.scope(context);
    for (const opt of cmd.options) {
      if (opt.name in options) scope[opt.name] = options[opt.name];
      else if (opt.has_default) scope[opt.name] = opt.default;
    }
    this.runBody(cmd.body, scope);
    this.saveStore();
    return this.actions;
  }

  runReminder(name, args, context) {
    const decl = (this.ir.reminders ?? [])
      .find((r) => r.name === name);
    if (!decl) {
      throw new Error(`reminderがありません: ${name}。` +
        suggestion(name,
          (this.ir.reminders ?? []).map((r) => r.name)));
    }
    const scope = this.scope(context);
    (decl.params ?? []).forEach((param, i) => {
      scope[param] = args[i];
    });
    this.runBody(decl.body, scope);
    this.saveStore();
    return this.actions;
  }

  payload(payload, scope) {
    if (!payload) return null;
    const allow = payload.allow_mentions ?? [];
    const embeds = (payload.embeds ?? []).map((embed) => {
      const item = {};
      for (const [key, value] of embed.items ?? []) {
        const evaluated = this.expr(value, scope);
        item[key] = typeof evaluated === "string"
          ? neutralizeMentions(evaluated, allow) : evaluated;
      }
      item.fields = (embed.fields ?? []).map((f) => ({
        name: neutralizeMentions(
          toText(this.expr(f.name, scope)), allow),
        value: neutralizeMentions(
          toText(this.expr(f.value, scope)), allow),
        inline: Boolean(f.inline),
      }));
      return item;
    });
    const buttons = (payload.buttons ?? []).map((button) => ({
      id: button.id,
      label: neutralizeMentions(
        toText(this.expr(button.label, scope)), allow),
      style: button.style ?? "primary",
      url: button.url ? this.expr(button.url, scope) : null,
      emoji: button.emoji ? this.expr(button.emoji, scope) : null,
      disabled: Boolean(button.disabled),
      persistent: Boolean(button.persistent),
    }));
    const selects = (payload.selects ?? []).map((sel) => ({
      id: sel.id, kind: sel.kind ?? "string",
      placeholder: sel.placeholder
        ? neutralizeMentions(
          toText(this.expr(sel.placeholder, scope)), allow) : null,
      options: (sel.options ?? []).map((o) => ({
        value: this.expr(o.value, scope),
        label: neutralizeMentions(
          toText(this.expr(o.label, scope)), allow),
        description: o.description
          ? neutralizeMentions(
            toText(this.expr(o.description, scope)), allow) : null,
        emoji: o.emoji ? this.expr(o.emoji, scope) : null,
        default: Boolean(o.default),
      })),
      min_values: sel.min_values ?? 1,
      max_values: sel.max_values ?? 1,
      disabled: Boolean(sel.disabled),
      persistent: Boolean(sel.persistent),
      channel_types: sel.channel_types ?? [],
      default: sel.default ? this.expr(sel.default, scope) : null,
    }));
    const poll = payload.poll ? {
      question: payload.poll.question
        ? neutralizeMentions(
          toText(this.expr(payload.poll.question, scope)), allow)
        : null,
      answers: (payload.poll.answers ?? []).map((a) => ({
        text: neutralizeMentions(
          toText(this.expr(a.text, scope)), allow),
        emoji: a.emoji ? this.expr(a.emoji, scope) : null,
      })),
      duration_hours: payload.poll.duration_hours
        ? this.expr(payload.poll.duration_hours, scope) : null,
      multiple: Boolean(payload.poll.multiple),
    } : null;
    return {
      content: payload.content
        ? neutralizeMentions(
          toText(this.expr(payload.content, scope)), allow) : null,
      embeds, buttons, selects, poll,
      reference: payload.reference
        ? this.expr(payload.reference, scope) : null,
      stickers: (payload.stickers ?? [])
        .map((st) => this.expr(st, scope)),
      media_urls: (payload.media_urls ?? [])
        .map(([kind, url]) => [kind, toText(this.expr(url, scope))]),
      pages: (payload.pages ?? []).map((page) => ({
        content: page.content
          ? neutralizeMentions(
            toText(this.expr(page.content, scope)), allow) : null,
        embeds: this.payload(
          {embeds: page.embeds ?? [], allow_mentions: allow},
          scope).embeds,
      })),
      timeout: payload.timeout ?? null,
      owner_only: Boolean(payload.owner_only),
      silent: Boolean(payload.silent),
      allow_mentions: allow,
      allow_targets: (payload.allow_targets ?? [])
        .map((t) => this.expr(t, scope)),
    };
  }

  messageAction(kind, stmt, scope) {
    const payload = this.payload(stmt.payload, scope);
    const text = payload?.content ??
      (stmt.value
        ? neutralizeMentions(toText(this.expr(stmt.value, scope)),
          payload?.allow_mentions ?? []) : "");
    const action = { kind, text };
    if (payload) {
      action.payload = payload;
      action.embeds = payload.embeds;
      action.buttons = payload.buttons;
      action.selects = payload.selects;
      action.poll = payload.poll;
      action.pages = payload.pages;
    }
    return action;
  }

  runBody(body, scope) {
    try {
      for (const stmt of body) this.stmt(stmt, scope);
    } catch (e) {
      if (!(e instanceof Stop)) throw e;
    }
  }

  stmt(stmt, scope) {
    this.steps += 1;
    if (this.steps > MAX_STEPS) {
      throw new Error(
        `実行が長すぎるため止めました（命令数上限 ${MAX_STEPS}）。` +
        `ループの条件を確認してください。（${stmt.line ?? 1}行目）`);
    }
    switch (stmt.op) {
      case "reply": {
        const action = this.messageAction("reply", stmt, scope);
        action.ephemeral = Boolean(stmt.ephemeral);
        this.actions.push(action);
        break;
      }
      case "log":
        this.actions.push({
          kind: "log",
          text: toText(this.expr(stmt.value, scope)),
          level: stmt.level ?? "info",
        });
        break;
      case "if": {
        const branch = this.expr(stmt.condition, scope)
          ? stmt.then : stmt.else;
        for (const s of branch) this.stmt(s, scope);
        break;
      }
      case "let":
        scope[stmt.name] = this.expr(stmt.value, scope);
        break;
      case "assign":
        scope[stmt.name] = this.applyAssign(scope[stmt.name],
          this.expr(stmt.value, scope), stmt.assign_op ?? "=");
        break;
      case "assign_property": {
        const target = this.expr(stmt.target, scope);
        if (!target || typeof target !== "object") {
          throw new Error("保存先が見つかりません。" +
            "storeの項目へ代入してください。");
        }
        target[stmt.name] = this.applyAssign(target[stmt.name],
          this.expr(stmt.value, scope), stmt.assign_op ?? "=");
        break;
      }
      case "reset": {
        const target = this.expr(stmt.target.target, scope);
        let fallback = null;
        for (const st of this.ir.stores ?? []) {
          for (const f of st.fields) {
            if (f.name === stmt.target.name && f.has_default) {
              fallback = structuredClone(f.default);
            }
          }
        }
        if (target && typeof target === "object") {
          target[stmt.target.name] = fallback;
        }
        break;
      }
      case "show_modal": {
        const modal = (this.ir.modals ?? [])
          .find((m) => m.id === stmt.modal);
        if (!modal) {
          throw new Error(`モーダルがありません: ${stmt.modal}。` +
            suggestion(stmt.modal,
              (this.ir.modals ?? []).map((m) => m.id)));
        }
        this.actions.push({
          kind: "show_modal", modal: stmt.modal,
          title: modal.title ?? "", fields: modal.fields ?? [],
          defaults: stmt.defaults
            ? this.expr(stmt.defaults, scope) : null,
        });
        break;
      }
      case "send": {
        const channel = this.expr(stmt.channel, scope);
        const action = this.messageAction("send", stmt, scope);
        action.channel = channel && typeof channel === "object"
          ? (channel.id ?? channel.name) : toText(channel);
        this.actions.push(action);
        break;
      }
      case "update":
      case "followup": {
        const action = this.messageAction(stmt.op, stmt, scope);
        action.ephemeral = Boolean(stmt.ephemeral);
        this.actions.push(action);
        break;
      }
      case "remind": {
        const record = {
          id: String(this.pendingReminders.length + 1),
          name: stmt.name,
          args: (stmt.args ?? []).map((a) => this.expr(a, scope)),
          delay_seconds: stmt.delay_seconds
            ? this.expr(stmt.delay_seconds, scope) : null,
          at_text: stmt.at_text
            ? this.expr(stmt.at_text, scope) : null,
        };
        this.pendingReminders.push(record);
        this.actions.push({ kind: "remind", ...record });
        break;
      }
      case "defer":
        this.actions.push({
          kind: "defer", ephemeral: Boolean(stmt.ephemeral),
          thinking: Boolean(stmt.thinking),
        });
        break;
      case "disable_components":
        this.actions.push({ kind: "disable_components" });
        break;
      case "break": throw new Break();
      case "continue": throw new Continue();
      case "throw":
        throw new ThrowValue(this.expr(stmt.value, scope));
      case "try":
        try {
          for (const st of stmt.body) this.stmt(st, scope);
        } catch (e) {
          if (e instanceof Stop || e instanceof ReturnValue ||
              e instanceof Break || e instanceof Continue ||
              !stmt.has_catch) throw e;
          if (stmt.catch_name) {
            scope[stmt.catch_name] = e instanceof ThrowValue
              ? e.value : String(e.message ?? e);
          }
          for (const st of stmt.catch_body) this.stmt(st, scope);
        } finally {
          for (const st of stmt.finally_body ?? []) {
            this.stmt(st, scope);
          }
        }
        break;
      case "stop": throw new Stop();
      case "return":
        throw new ReturnValue(
          stmt.value ? this.expr(stmt.value, scope) : null);
      case "for": {
        const iterable = this.expr(stmt.iterable, scope);
        const entries = Array.isArray(iterable) ? iterable
          : Object.entries(iterable ?? {});
        for (const item of entries) {
          if (Array.isArray(iterable)) scope[stmt.name] = item;
          else {
            scope[stmt.name] = item[0];
            if (stmt.value_name) scope[stmt.value_name] = item[1];
          }
          try {
            for (const st of stmt.body) this.stmt(st, scope);
          } catch (e) {
            if (e instanceof Break) break;
            if (!(e instanceof Continue)) throw e;
          }
        }
        break;
      }
      case "while":
        while (this.expr(stmt.condition, scope)) {
          try {
            for (const st of stmt.body) this.stmt(st, scope);
          } catch (e) {
            if (e instanceof Break) break;
            if (!(e instanceof Continue)) throw e;
          }
        }
        break;
      case "assign_index": {
        const target = this.expr(stmt.target, scope);
        const index = this.expr(stmt.index, scope);
        if (!target || typeof target !== "object") {
          throw new Error("代入先が見つかりません。" +
            "レコードかリストへ代入してください。");
        }
        target[index] = this.applyAssign(target[index],
          this.expr(stmt.value, scope), stmt.assign_op ?? "=");
        break;
      }
      case "edit_message": {
        const target = this.expr(stmt.target, scope);
        const action = this.messageAction("edit_message", stmt, scope);
        action.target = target && typeof target === "object"
          ? (target.id ?? target.name) : toText(target);
        this.actions.push(action);
        break;
      }
      case "typing": {
        const channel = stmt.channel
          ? this.expr(stmt.channel, scope) : null;
        this.actions.push({
          kind: "typing",
          channel: channel && typeof channel === "object"
            ? (channel.id ?? channel.name)
            : channel !== null ? toText(channel) : null,
        });
        break;
      }
      case "expr":
        this.expr(stmt.value, scope);
        break;
      default:
        throw new Error(
          `中間表現の命令に対応していません: ${stmt.op}` +
          `（${stmt.line ?? 1}行目）`);
    }
  }

  applyAssign(current, value, op) {
    if (op === "=") return value;
    const base = current ?? 0;
    if (op === "+=") return base + value;
    if (op === "-=") return base - value;
    if (op === "*=") return base * value;
    if (op === "/=") return base / value;
    throw new Error(`代入演算子に対応していません: ${op}`);
  }

  expr(expr, scope) {
    switch (expr.kind) {
      case "literal": return expr.value;
      case "template":
        return expr.parts.map((p) =>
          typeof p === "string" ? p : toText(this.expr(p, scope))
        ).join("");
      case "var":
        if (!(expr.name in scope)) {
          throw new Error(`知らない名前です: ${expr.name}。` +
            suggestion(expr.name, Object.keys(scope)
              .filter((k) => !k.startsWith("__"))) +
            `（${expr.line ?? 1}行目）`);
        }
        return scope[expr.name];
      case "record":
        return Object.fromEntries(expr.items.map(
          ([k, v]) => [k, this.expr(v, scope)]));
      case "method": {
        const target = this.expr(expr.target, scope);
        const args = expr.args.map((a) => this.expr(a, scope));
        if (target && typeof target[expr.name] === "function") {
          return target[expr.name](...args);
        }
        const label = args.length ? toText(args[0]) : expr.name;
        return { id: label, name: label, kind: expr.name };
      }
      case "property": {
        const target = this.expr(expr.target, scope);
        return target?.[expr.name] ?? null;
      }
      case "unary": {
        const value = this.expr(expr.operand, scope);
        if (expr.op === "not") return !value;
        if (expr.op === "exists") {
          return value !== null && value !== undefined;
        }
        return -value;
      }
      case "binary": return this.binary(expr, scope);
      case "list":
        return expr.items.map((i) => this.expr(i, scope));
      case "index":
        return this.expr(expr.target, scope)[
          this.expr(expr.index, scope)];
      case "call": return this.call(expr, scope);
      default:
        throw new Error(
          `中間表現の式に対応していません: ${expr.kind}` +
          `（${expr.line ?? 1}行目）`);
    }
  }

  binary(expr, scope) {
    if (expr.op === "and") {
      return Boolean(this.expr(expr.left, scope)) &&
        Boolean(this.expr(expr.right, scope));
    }
    if (expr.op === "or") {
      return Boolean(this.expr(expr.left, scope)) ||
        Boolean(this.expr(expr.right, scope));
    }
    const left = this.expr(expr.left, scope);
    const right = this.expr(expr.right, scope);
    switch (expr.op) {
      case "==": return left === right;
      case "!=": return left !== right;
      case "<": return left < right;
      case "<=": return left <= right;
      case ">": return left > right;
      case ">=": return left >= right;
      case "+": return left + right;
      case "-": return left - right;
      case "*": return left * right;
      case "/": return left / right;
      case "%": return left % right;
      case "contains": return left.includes(right);
      case "in": return right.includes?.(left) ??
        Object.hasOwn(right ?? {}, left);
      default:
        throw new Error(
          `中間表現の演算子に対応していません: ${expr.op}`);
    }
  }

  call(expr, scope) {
    const args = expr.args.map((a) => this.expr(a, scope));
    if ((expr.name === "append" || expr.name === "push") &&
        args.length === 2) {
      args[0].push(args[1]);
      return args[0];
    }
    if ((expr.name === "len" || expr.name === "count") &&
        args.length === 1) {
      return args[0].length ?? Object.keys(args[0]).length;
    }
    if ((expr.name === "member_store_for" ||
         expr.name === "guild_store_for") && args.length === 1) {
      const target = args[0];
      const tid = target && typeof target === "object"
        ? target.id : target;
      const context = scope.__context__ ?? {};
      return expr.name === "member_store_for"
        ? this.storeFor("member", context, tid)
        : this.storeFor("guild", context, null, tid);
    }
    if (expr.name === "text" && args.length === 1) {
      return toText(args[0]);
    }
    if (expr.name === "number" && args.length === 1) {
      return Number(args[0]);
    }
    if (expr.name === "integer" && args.length === 1) {
      return Math.trunc(Number(args[0]));
    }

    if (expr.name === "append_record" && args.length === 3) {
      const [historyName, member, record] = args;
      const decl = (this.ir.histories ?? [])
        .find((h) => h.name === historyName);
      if (!decl) {
        throw new Error(`履歴 ${historyName} が宣言されていません。`);
      }
      const entries = this.histories[historyName] ??= [];
      entries.push({
        member_id: member && typeof member === "object"
          ? member.id : member,
        record: structuredClone(record),
      });
      const limit = decl.limit || 10000;
      entries.splice(0, Math.max(0, entries.length - limit));
      return null;
    }
    if ((expr.name === "recent_records" ||
         expr.name === "count_records") && args.length >= 1) {
      const historyName = args[0];
      let member = args[2] ?? null;
      if (expr.name === "count_records" && args.length === 2) {
        member = args[1];
      }
      const memberId = member && typeof member === "object"
        ? member.id : member;
      const entries = (this.histories[historyName] ?? [])
        .filter((e) => member === null ||
          e.member_id === memberId);
      if (expr.name === "count_records") return entries.length;
      const limit = args[1] ?? 20;
      return entries.slice(-limit).reverse()
        .map((e) => structuredClone(e.record));
    }
    if (expr.name === "reminder_count" && args.length === 0) {
      return this.pendingReminders.length;
    }
    if (expr.name === "schedule_reminder" && args.length >= 2) {
      const decl = (this.ir.reminders ?? [])
        .find((r) => r.name === args[0]);
      if (!decl) {
        throw new Error(`reminder ${args[0]} が宣言されていません。`);
      }
      const values = args[2] ?? {};
      const record = {
        id: String(this.pendingReminders.length + 1),
        name: args[0],
        args: (decl.params ?? []).map((p) => values[p] ?? null),
        delay_seconds: args[1], at_text: null,
      };
      this.pendingReminders.push(record);
      return record.id;
    }
    if (expr.name === "cancel_reminder" && args.length === 1) {
      const before = this.pendingReminders.length;
      this.pendingReminders = this.pendingReminders
        .filter((r) => String(r.id) !== String(args[0]));
      this.storeData.__reminders__ = this.pendingReminders;
      return this.pendingReminders.length !== before;
    }
    if (expr.name === "list_reminders" && args.length === 0) {
      return structuredClone(this.pendingReminders);
    }
    const pure = pureBuiltin(expr.name, args, this);
    if (pure !== PURE_MISSING) return pure;
    const fn = this.functions.get(expr.name);
    if (fn) {
      const inner = { ...scope };
      fn.params.forEach((p, i) => { inner[p] = args[i]; });
      try {
        for (const s of fn.body) this.stmt(s, inner);
      } catch (e) {
        if (e instanceof ReturnValue) return e.value;
        throw e;
      }
      return null;
    }
    throw new Error(
      `中間表現の組み込みに対応していません: ${expr.name}。` +
      suggestion(expr.name, ["append", "len", "count", "text",
        "number", "integer", "member_store_for",
        "guild_store_for", "append_record", "recent_records",
        "count_records", "reminder_count", "schedule_reminder",
        "cancel_reminder", "list_reminders", "trim", "strip", "lower", "upper", "title_case", "capitalize", "reverse_text", "lines", "words", "is_blank", "starts_with", "ends_with", "index_of", "find_text", "last_index_of", "remove_prefix", "remove_suffix", "count_text", "replace", "split", "substring", "slice_text", "repeat_text", "pad_left", "pad_right", "truncate_text", "parse_number", "to_number", "to_text", "to_string", "format_number", "round_number", "floor_number", "ceil_number", "abs_number", "percent", "format_percent", "clamp_number", "min_number", "max_number", "keys", "values", "dict_values", "entries", "dict_entries", "dict_get", "get_value", "dict_set", "set_value", "dict_remove", "remove_key", "delete_key", "dict_has", "has_key", "dict_merge", "merge_records", "merge", "dict_from_entries", "range", "enumerate", "sort_list", "sorted_list", "reverse_list", "reversed_list", "unique_list", "unique", "join", "first", "last", "sum",
        "random_int", "random_number", "chance", "choice",
        "random_choice", "shuffle",
        ...this.functions.keys()]) +
      "Python版ではそのまま実行できます。");
  }
}

// 🔕 送信flagsを合成する（silentは通知抑制4096、編集では付けない）
// 💡 ephemeral（64）等の既存flagsとはビットORで合わせる
export function messageSendFlags(action,
  {forEdit = false, ephemeral = false} = {}) {
  let flags = 0;
  if (!forEdit && action?.payload?.silent) flags |= 4096;
  if (ephemeral) flags |= 64;
  return flags || undefined;
}

// 📌 discord.js接続（実接続時のみ読み込む）
export async function runDiscord(ir) {
  const cooldowns = new Map();
  const { Client, GatewayIntentBits, ModalBuilder,
    TextInputBuilder, TextInputStyle, ActionRowBuilder,
    EmbedBuilder, ButtonBuilder, ButtonStyle,
    StringSelectMenuBuilder, UserSelectMenuBuilder,
    RoleSelectMenuBuilder, ChannelSelectMenuBuilder,
    MentionableSelectMenuBuilder, ChannelType } =
    await import("discord.js");
  const intentMap = {
    guilds: GatewayIntentBits.Guilds,
    guild_messages: GatewayIntentBits.GuildMessages,
    direct_messages: GatewayIntentBits.DirectMessages,
    message_content: GatewayIntentBits.MessageContent,
    guild_members: GatewayIntentBits.GuildMembers,
    guild_presences: GatewayIntentBits.GuildPresences,
    guild_reactions: GatewayIntentBits.GuildMessageReactions,
    guild_voice_states: GatewayIntentBits.GuildVoiceStates,
    guild_invites: GatewayIntentBits.GuildInvites,
    guild_emojis_and_stickers:
      GatewayIntentBits.GuildEmojisAndStickers,
    guild_typing: GatewayIntentBits.GuildMessageTyping,
    guild_webhooks: GatewayIntentBits.GuildWebhooks,
    guild_scheduled_events: GatewayIntentBits.GuildScheduledEvents,
    auto_moderation_configuration:
      GatewayIntentBits.AutoModerationConfiguration,
    auto_moderation_execution:
      GatewayIntentBits.AutoModerationExecution,
    guild_moderation: GatewayIntentBits.GuildModeration,
  };
  const intents = (ir.bot.intents ?? [])
    .map((name) => intentMap[name]).filter(Boolean);
  const client = new Client({ intents });
  // 💡 storeを保持するため実行系は1つを使い回す
  const vm = new IrVm(ir, process.env.SABA_IR_STORE_PATH || null);
  const context = (extra) => ({
    bot: { ping: Math.round(client.ws.ping), uptime: 0 },
    ...extra,
  });
  // 💡 登録は全体用とサーバー限定用に分ける
  const showModal = async (interaction, action) => {
    const modal = new ModalBuilder()
      .setCustomId(action.modal)
      .setTitle(action.title || action.modal);
    for (const f of action.fields ?? []) {
      const input = new TextInputBuilder()
        .setCustomId(f.name)
        .setLabel(f.label || f.name)
        .setStyle(f.style === "paragraph"
          ? TextInputStyle.Paragraph : TextInputStyle.Short)
        .setRequired(Boolean(f.required));
      if (f.placeholder) input.setPlaceholder(f.placeholder);
      const preset = action.defaults?.[f.name] ?? f.default;
      if (preset) input.setValue(String(preset));
      if (f.min_length) input.setMinLength(f.min_length);
      if (f.max_length) input.setMaxLength(f.max_length);
      modal.addComponents(new ActionRowBuilder()
        .addComponents(input));
    }
    await interaction.showModal(modal);
  };
  const discordPayload = (action, forEdit = false) => {
    const payload = { content: action.text || undefined,
      allowedMentions: { parse: [] } };
    // 🔕 silent送信だけ通知抑制flagsを付ける（編集では付けない）
    const flags = messageSendFlags(action, {forEdit});
    if (flags) payload.flags = flags;
    const allow = action.payload?.allow_mentions ?? [];
    if (allow.includes("everyone")) {
      payload.allowedMentions.parse.push("everyone");
    }
    if (allow.includes("users")) {
      payload.allowedMentions.parse.push("users");
    }
    if (allow.includes("roles")) {
      payload.allowedMentions.parse.push("roles");
    }
    if (allow.includes("replied_user")) {
      payload.allowedMentions.repliedUser = true;
    }
    if (action.embeds?.length) {
      payload.embeds = action.embeds.map((embed) => {
        const builder = new EmbedBuilder();
        if (embed.title) builder.setTitle(embed.title);
        if (embed.description) {
          builder.setDescription(embed.description);
        }
        if (embed.url) builder.setURL(embed.url);
        if (embed.color) builder.setColor(embed.color);
        if (embed.author) {
          builder.setAuthor({ name: embed.author,
            url: embed.author_url || undefined,
            iconURL: embed.author_icon || undefined });
        }
        if (embed.thumbnail) builder.setThumbnail(embed.thumbnail);
        if (embed.image) builder.setImage(embed.image);
        if (embed.footer) {
          builder.setFooter({ text: embed.footer,
            iconURL: embed.footer_icon || undefined });
        }
        if (embed.timestamp) builder.setTimestamp(new Date());
        for (const f of embed.fields ?? []) {
          builder.addFields({ name: f.name, value: f.value,
            inline: Boolean(f.inline) });
        }
        return builder;
      });
    }
    if (action.buttons?.length) {
      const styles = { primary: ButtonStyle.Primary,
        secondary: ButtonStyle.Secondary,
        success: ButtonStyle.Success,
        danger: ButtonStyle.Danger, link: ButtonStyle.Link };
      payload.components = [];
      for (let i = 0; i < action.buttons.length; i += 5) {
        const row = new ActionRowBuilder();
        for (const button of action.buttons.slice(i, i + 5)) {
          const builder = new ButtonBuilder()
            .setLabel(button.label)
            .setStyle(styles[button.style] ?? ButtonStyle.Primary)
            .setDisabled(Boolean(button.disabled));
          if (button.style === "link" && button.url) {
            builder.setURL(button.url);
          } else builder.setCustomId(button.id);
          if (button.emoji) builder.setEmoji(button.emoji);
          row.addComponents(builder);
        }
        payload.components.push(row);
      }
    }
    if (action.selects?.length) {
      payload.components = payload.components ?? [];
      const builders = {
        string: StringSelectMenuBuilder,
        user: UserSelectMenuBuilder,
        role: RoleSelectMenuBuilder,
        channel: ChannelSelectMenuBuilder,
        mentionable: MentionableSelectMenuBuilder,
      };
      const channelTypes = { text: ChannelType.GuildText,
        voice: ChannelType.GuildVoice,
        category: ChannelType.GuildCategory,
        news: ChannelType.GuildAnnouncement,
        announcement: ChannelType.GuildAnnouncement,
        thread: ChannelType.PublicThread,
        forum: ChannelType.GuildForum,
        stage: ChannelType.GuildStageVoice };
      for (const sel of action.selects) {
        const builder = new (builders[sel.kind] ??
          StringSelectMenuBuilder)()
          .setCustomId(sel.id)
          .setMinValues(sel.min_values ?? 1)
          .setMaxValues(sel.max_values ?? 1)
          .setDisabled(Boolean(sel.disabled));
        if (sel.placeholder) builder.setPlaceholder(sel.placeholder);
        if (sel.kind === "string" && sel.options?.length) {
          builder.addOptions(sel.options.map((o) => ({
            label: String(o.label), value: String(o.value),
            description: o.description || undefined,
            emoji: o.emoji || undefined,
            default: Boolean(o.default),
          })));
        }
        if (sel.kind === "channel" && sel.channel_types?.length) {
          builder.setChannelTypes(sel.channel_types
            .map((t) => channelTypes[t]).filter((t) => t !== undefined));
        }
        payload.components.push(
          new ActionRowBuilder().addComponents(builder));
      }
    }
    if (action.poll) {
      payload.poll = {
        question: { text: action.poll.question ?? "" },
        answers: action.poll.answers.map((a) => ({
          text: a.text, emoji: a.emoji || undefined })),
        duration: action.poll.duration_hours ?? 24,
        allowMultiselect: Boolean(action.poll.multiple),
      };
    }
    const reference = action.payload?.reference;
    if (reference) {
      const id = typeof reference === "object"
        ? reference.id : reference;
      if (id) payload.messageReference = String(id);
    }
    const media = action.payload?.media_urls ?? [];
    if (media.length) {
      payload.content = [payload.content,
        ...media.map(([, url]) => url)].filter(Boolean).join("\n");
    }
    const stickers = action.payload?.stickers ?? [];
    if (stickers.length) {
      payload.stickers = stickers.map((st) =>
        String(typeof st === "object" ? st.id : st));
    }
    return payload;
  };
  const scheduledReminders = new Set();
  const armReminders = (base) => {
    for (const record of vm.pendingReminders) {
      if (scheduledReminders.has(record.id)) continue;
      scheduledReminders.add(record.id);
      let delay = Number(record.delay_seconds ?? 0) * 1000;
      if (record.at_text) {
        delay = Math.max(0,
          new Date(record.at_text).getTime() - Date.now());
      }
      setTimeout(async () => {
        vm.pendingReminders = vm.pendingReminders
          .filter((r) => r.id !== record.id);
        vm.storeData.__reminders__ = vm.pendingReminders;
        vm.actions = [];
        try {
          vm.runReminder(record.name, record.args ?? [], base);
          for (const a of vm.actions) {
            if (a.kind === "send" && base.channelObject) {
              await base.channelObject.send(discordPayload(a));
            } else if (a.text) console.log(a.text);
          }
        } catch (e) { console.error(e.message); }
      }, Math.min(delay, 2147483647));
    }
  };
  const runActions = async (interaction, actions, base) => {
    for (const a of actions) {
      if (a.kind === "show_modal") await showModal(interaction, a);
      else if (a.kind === "reply" || a.kind === "followup") {
        // 🔕 ephemeralとsilentはflagsへビットORで合成する
        const payload = { ...discordPayload(a),
          flags: messageSendFlags(a, {ephemeral: a.ephemeral}) };
        if (interaction.replied || interaction.deferred) {
          await interaction.followUp(payload);
        } else await interaction.reply(payload);
      } else if (a.kind === "update") {
        await interaction.update(discordPayload(a, true));
      } else if (a.kind === "typing" && interaction.channel) {
        await interaction.channel.sendTyping();
      } else if (a.kind === "edit_message" && interaction.channel &&
          a.target) {
        const message = await interaction.channel.messages
          .fetch(String(a.target));
        await message.edit(discordPayload(a, true));
      } else if (a.kind === "send" && interaction.channel) {
        await interaction.channel.send(discordPayload(a));
      } else if (a.kind === "defer") {
        await interaction.deferReply(
          { ephemeral: a.ephemeral });
      } else if (a.text) console.log(a.text);
    }
    armReminders(base);
  };
  client.once("ready", async () => {
    vm.actions = [];
    vm.runHandler("ready", context({}));
    for (const a of vm.actions) if (a.text) console.log(a.text);
    const plan = registrationPlan(ir);
    try {
      await client.application.commands.set(plan.global);
    } catch (e) {
      console.error(
        `コマンド登録に失敗しました: ${e.message}`);
    }
    // 💡 サーバー限定コマンドは指定サーバーへだけ登録する
    for (const [guildId, commands] of
        Object.entries(plan.guilds)) {
      try {
        await client.application.commands.set(commands, guildId);
      } catch (e) {
        console.error(
          `サーバー ${guildId} へのコマンド登録に` +
          `失敗しました: ${e.message}`);
      }
    }
    // 💡 定時実行: intervalは周期、dailyは次の時刻まで待って周期化
    for (const sc of ir.schedules ?? []) {
      const fire = () => {
        vm.actions = [];
        try {
          vm.runSchedule(sc.name, context({}));
          for (const a of vm.actions) {
            if (a.text) console.log(a.text);
          }
        } catch (e) { console.error(e.message); }
      };
      if (sc.kind === "interval" && sc.interval_seconds > 0) {
        setInterval(fire, sc.interval_seconds * 1000);
      } else if (sc.kind === "daily" && sc.time) {
        const [hh, mm] = sc.time.split(":").map(Number);
        const arm = () => {
          const now = new Date();
          const next = new Date(now);
          next.setHours(hh, mm || 0, 0, 0);
          if (next <= now) next.setDate(next.getDate() + 1);
          setTimeout(() => { fire(); arm(); }, next - now);
        };
        arm();
      }
    }
  });
  client.on("messageCreate", async (message) => {
    if (message.author.bot) return;
    const base = context({
      message: {
        id: message.id,
        content: message.content,
        author: { bot: message.author.bot },
        embeds: (message.embeds ?? []).map(embedRecord),
        embed_count: (message.embeds ?? []).length,
      },
      channel: { id: message.channelId },
      channelObject: message.channel,
      guild: { id: message.guildId ?? "dm" },
      member: { id: message.author.id,
        mention: `<@${message.author.id}>` },
      author: { id: message.author.id,
        mention: `<@${message.author.id}>` },
    });
    vm.actions = [];
    vm.runHandler("message", base);
    // 💡 プレフィックスコマンドは宣言した接頭辞と名前・別名だけ受ける
    for (const cmd of ir.prefix_commands ?? []) {
      const prefix = cmd.prefix ?? ir.bot.prefix ?? "";
      if (!prefix || !message.content.startsWith(prefix)) continue;
      const rest = message.content.slice(prefix.length).trim();
      const [name, ...parts] = rest.split(/\s+/);
      if (name !== cmd.name &&
          !(cmd.aliases ?? []).includes(name)) continue;
      const options = {};
      (cmd.options ?? []).forEach((opt, i) => {
        options[opt.name] = i === cmd.options.length - 1
          ? parts.slice(i).join(" ") : parts[i];
      });
      const notice = commandNotice(ir, cmd, {
        userId: message.author.id,
        guildId: message.guildId ?? "",
        channelId: message.channelId,
        context: message.guildId ? "guild" : "bot_dm",
        installUser: false,
        permissions: message.member?.permissions?.bitfield ?? null,
        // 💡 prefixはサーバー単位のBot権限で判定する
        botPermissions:
          message.guild?.members?.me?.permissions?.bitfield ??
          null,
      }, cooldowns);
      if (notice) {
        await message.reply({
          content: notice, allowedMentions: {parse: []}});
        break;
      }
      vm.runPrefixCommand(name, options, base);
      break;
    }
    for (const a of vm.actions) {
      if (a.kind === "reply") {
        await message.reply(discordPayload(a));
      } else if (a.kind === "send") {
        await message.channel.send(discordPayload(a));
      } else if (a.text) console.log(a.text);
    }
    armReminders(base);
  });
  client.on("interactionCreate", async (interaction) => {
    const base = context({
      channel: { id: interaction.channelId },
      channelObject: interaction.channel,
      guild: { id: interaction.guildId ?? "dm" },
      member: { id: interaction.user.id,
        mention: `<@${interaction.user.id}>` },
      author: { id: interaction.user.id,
        mention: `<@${interaction.user.id}>` },
    });
    vm.actions = [];
    if (interaction.isModalSubmit()) {
      const values = {};
      for (const [name, field] of
          interaction.fields.fields) {
        values[name] = field.value;
      }
      vm.runModal(interaction.customId, values, base);
      await runActions(interaction, vm.actions, base);
      return;
    }
    if (interaction.isStringSelectMenu() ||
        interaction.isUserSelectMenu() ||
        interaction.isRoleSelectMenu() ||
        interaction.isChannelSelectMenu() ||
        interaction.isMentionableSelectMenu()) {
      const selected = interaction.values ?? [];
      vm.runHandler("select",
        { ...base, selected, value: selected[0] ?? null },
        interaction.customId);
      await runActions(interaction, vm.actions, base);
      return;
    }
    if (interaction.isButton()) {
      vm.runHandler("button", base, interaction.customId);
      await runActions(interaction, vm.actions, base);
      return;
    }
    if (interaction.isContextMenuCommand()) {
      const target = interaction.isUserContextMenuCommand()
        ? { id: interaction.targetUser.id,
            name: interaction.targetUser.username,
            display_name: interaction.targetMember?.displayName ??
              interaction.targetUser.username }
        : { id: interaction.targetMessage.id,
            content: interaction.targetMessage.content,
            embeds: (interaction.targetMessage.embeds ?? [])
              .map(embedRecord),
            embed_count:
              (interaction.targetMessage.embeds ?? []).length };
      const menuKind = interaction.isUserContextMenuCommand()
        ? "context_user" : "context_message";
      const menuCmd = (ir.context_menus ?? []).find((c) =>
        c.name === interaction.commandName &&
        c.kind === menuKind);
      const menuNotice = commandNotice(ir, menuCmd, {
        userId: interaction.user.id,
        guildId: interaction.guildId ?? "",
        channelId: interaction.channelId,
        context: interaction.context === 0 ? "guild"
          : interaction.context === 2 ? "private_channel"
          : interaction.context === 1 ? "bot_dm"
          : interaction.guildId ? "guild"
          : interaction.channel?.type === 3
            ? "private_channel" : "bot_dm",
        installUser: Boolean(
          interaction.authorizingIntegrationOwners?.userId &&
          !interaction.authorizingIntegrationOwners?.guildId),
        permissions: interaction.memberPermissions?.bitfield ?? null,
        // 💡 appPermissionsはそのチャンネルでのBotの実効権限
        botPermissions:
          interaction.appPermissions?.bitfield ?? null,
      }, cooldowns);
      if (menuNotice) {
        await interaction.reply({
          content: menuNotice, flags: 64,
          allowedMentions: {parse: []}});
        return;
      }
      vm.runContextMenu(interaction.commandName,
        { ...base, target },
        interaction.isUserContextMenuCommand()
          ? "context_user" : "context_message");
      await runActions(interaction, vm.actions, base);
      return;
    }
    if (!interaction.isChatInputCommand()) return;
    const options = {};
    const collect = (data) => {
      for (const o of data ?? []) {
        if (o.options) collect(o.options);
        else options[o.name] = o.value;
      }
    };
    collect(interaction.options.data);
    const path = [interaction.commandName,
      interaction.options.getSubcommandGroup(false),
      interaction.options.getSubcommand(false)]
      .filter(Boolean).join(" ");
    const slashCmd = (ir.commands ?? []).find((c) =>
      (c.path ?? [c.name]).join(" ") === path);
    const slashNotice = commandNotice(ir, slashCmd, {
      userId: interaction.user.id,
      guildId: interaction.guildId ?? "",
      channelId: interaction.channelId,
      context: interaction.context === 0 ? "guild"
        : interaction.context === 2 ? "private_channel"
        : interaction.context === 1 ? "bot_dm"
        : interaction.guildId ? "guild"
        : interaction.channel?.type === 3
          ? "private_channel" : "bot_dm",
      installUser: Boolean(
        interaction.authorizingIntegrationOwners?.userId &&
        !interaction.authorizingIntegrationOwners?.guildId),
      permissions: interaction.memberPermissions?.bitfield ?? null,
      botPermissions:
        interaction.appPermissions?.bitfield ?? null,
    }, cooldowns);
    if (slashNotice) {
      await interaction.reply({
        content: slashNotice, flags: 64,
        allowedMentions: {parse: []}});
      return;
    }
    vm.runCommand(path, options, base);
    await runActions(interaction, vm.actions, base);
  });
  await client.login(process.env.DISCORD_TOKEN);
}

// 📌 dry-run入口（再コンパイル生成物からも使う）
export function runDryRun(ir, storePath = null) {
    const vm = new IrVm(ir, storePath);
    vm.dryRun = true;
    vm.rngState = 42;
    const ctx = {
      bot: { ping: 0, uptime: 0 },
      guild: { id: "dry-run-guild" },
      member: { id: "dry-run-member", mention: "@テスト" },
      author: { id: "dry-run-member", mention: "@テスト" },
      message: { content: "おはよう",
        author: { bot: false } },
      channel: { id: "dry-run-channel" },
      target: { id: "dry-run-target", name: "テスト",
        display_name: "テスト", content: "引用元" },
    };
    vm.runHandler("ready", ctx);
    vm.runHandler("message", ctx);
    for (const cmd of ir.commands ?? []) {
      const options = {};
      for (const o of cmd.options) {
        if (o.required) options[o.name] = "テスト";
      }
      vm.runCommand((cmd.path ?? [cmd.name]).join(" "),
        options, ctx);
    }
    for (const cmd of ir.context_menus ?? []) {
      vm.runContextMenu(cmd.name, ctx, cmd.kind);
    }
    for (const cmd of ir.prefix_commands ?? []) {
      const options = {};
      for (const o of cmd.options) {
        if (o.required) options[o.name] = "テスト";
      }
      vm.runPrefixCommand(cmd.name, options, ctx);
    }
    for (const modal of ir.modals ?? []) {
      const values = {};
      for (const f of modal.fields ?? []) values[f.name] = "テスト";
      vm.runModal(modal.id, values, ctx);
    }
    for (const sc of ir.schedules ?? []) {
      vm.runSchedule(sc.name, ctx);
    }
    for (const decl of ir.reminders ?? []) {
      vm.runReminder(decl.name,
        (decl.params ?? []).map(() => "テスト"), ctx);
    }
    return vm.actions;
}

// 📌 入口
// 💡 パス文字列の単純比較はWindowsのドライブ文字・区切り文字や
// 空白のURL符号化で一致しないため、URLへ変換して比べる。
// macOSの一時フォルダ（/var → /private/var）のように
// シンボリックリンク経由でも一致するよう実パスでも比べる
function isMainModule() {
  if (!process.argv[1]) return false;
  if (import.meta.url === pathToFileURL(process.argv[1]).href) {
    return true;
  }
  try {
    return realpathSync(process.argv[1]) ===
      realpathSync(fileURLToPath(import.meta.url));
  } catch {
    return false;
  }
}
if (isMainModule()) {
  const ir = JSON.parse(readFileSync(process.argv[2], "utf-8"));
  if (process.argv.includes("--dry-run")) {
    const actions = runDryRun(ir,
      process.env.SABA_IR_STORE_PATH || null);
    // 💡 標準出力はUTF-8のJSON1行に固定する
    process.stdout.write(`${JSON.stringify(actions)}\n`, "utf-8");
  } else {
    await runDiscord(ir);
  }
}
