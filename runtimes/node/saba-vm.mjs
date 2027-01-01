// 📌 中間表現のNode.js実行系
// Java方式: .sabaを一度IR（JSON）へコンパイルし、
// この実行系がIRを読んで discord.js へ接続する。
// IR v5のホスト境界（env・http・Discord操作・session・招待・
// 添付・共有store）も、Python参照実装と同じ意味論で扱う。
// 使い方:
//   node saba-vm.mjs bot.ir.json --dry-run
//   DISCORD_TOKEN=... node saba-vm.mjs bot.ir.json
import {
  chmodSync, existsSync, mkdirSync, readFileSync, realpathSync,
  renameSync, statSync, writeFileSync,
} from "node:fs";
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { dirname, resolve, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { Worker } from "node:worker_threads";
import { deflateSync, inflateSync } from "node:zlib";

const IR_FORMAT = "sabalang-ir";
const SUPPORTED_IR_VERSIONS = [1, 2, 3, 4, 5];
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
export function isSecretEnvName(name) {
  const secretNames = new Set([
    "DATABASE_URL", "REDIS_URL", "AMQP_URL", "MONGODB_URI",
    "MONGO_URL", "MYSQL_URL", "POSTGRES_URL", "POSTGRESQL_URL"]);
  if (secretNames.has(String(name).toUpperCase())) return true;
  const parts = new Set([
    "TOKEN", "SECRET", "PASSWORD", "PASSWD", "PRIVATE",
    "CREDENTIAL", "CREDENTIALS", "KEY", "AUTH", "SESSION",
    "COOKIE", "BEARER", "DSN", "OAUTH", "JWT"]);
  return String(name).toUpperCase().split("_")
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
  const optionJson = (o) => {
    const entry = {
      name: o.name, description: o.description || o.name,
      type: { string: 3, integer: 4, boolean: 5, number: 10,
              user: 6, channel: 7, role: 8, mentionable: 9,
              attachment: 11 }[o.type] ?? 3,
      required: Boolean(o.required),
    };
    // 💡 autocompleteとchoicesは併用できないため片方だけ出す
    if (o.autocomplete) entry.autocomplete = true;
    else {
      entry.choices = (o.choices ?? []).map((c) => ({
        name: c.name, value: c.value }));
    }
    if (o.minimum != null) entry.min_value = o.minimum;
    if (o.maximum != null) entry.max_value = o.maximum;
    if (o.min_length != null) entry.min_length = o.min_length;
    if (o.max_length != null) entry.max_length = o.max_length;
    return entry;
  };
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
export function embedRecord(embed) {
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
  constructor(value, line = null) {
    super("throw");
    this.value = value;
    this.line = line;
  }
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

// 💡 日本語エラー（純粋組み込みの汎用エラーと区別する印付き）
function sabaError(message, line = null) {
  const error = new Error(
    line == null ? message : `${message}（${line}行目）`);
  error.saba = true;
  // 💡 catchのlineへ渡すため行番号を別に保持する
  error.line = line;
  return error;
}

// 💡 catch変数へ入れるエラーレコード（本体と同じ形）
function catchRecord(error, tryLine) {
  if (error instanceof ThrowValue) {
    const value = error.value;
    const message = value && typeof value === "object" &&
        !Array.isArray(value) && Object.hasOwn(value, "message")
      ? toText(value.message) : toText(value);
    return {message, line: error.line ?? tryLine ?? 1,
      filename: ""};
  }
  return {
    message: String(error?.message ?? error),
    line: error?.line ?? tryLine ?? 1,
    filename: "",
  };
}

// 💡 値の文字列化（Python実行系とそろえる）
function pyRepr(value) {
  if (value === null || value === undefined) return "None";
  if (value === true) return "True";
  if (value === false) return "False";
  if (typeof value === "string") {
    return `'${value.replaceAll("\\", "\\\\")
      .replaceAll("'", "\\'").replaceAll("\n", "\\n")
      .replaceAll("\r", "\\r").replaceAll("\t", "\\t")}'`;
  }
  if (Array.isArray(value)) {
    return `[${value.map(pyRepr).join(", ")}]`;
  }
  if (typeof value === "object") {
    const items = Object.entries(value)
      .map(([k, v]) => `${pyRepr(k)}: ${pyRepr(v)}`);
    return `{${items.join(", ")}}`;
  }
  return String(value);
}
function toText(value) {
  if (value === null || value === undefined) return "";
  if (value === true) return "true";
  if (value === false) return "false";
  // 💡 リスト・レコードはPython参照実装（JSのString()）と同じ表記
  if (Array.isArray(value)) {
    return value.map((item) =>
      item === null || item === undefined ? "" : toText(item))
      .join(",");
  }
  if (typeof value === "object") return "[object Object]";
  return String(value);
}

// 💡 Pythonの真偽判定（空リスト・空レコードも偽）
function pyTruthy(value) {
  if (value === null || value === undefined || value === false) {
    return false;
  }
  if (typeof value === "number") return value !== 0;
  if (typeof value === "string" || Array.isArray(value)) {
    return value.length > 0;
  }
  if (typeof value === "object") {
    return Object.keys(value).length > 0;
  }
  return Boolean(value);
}

// 💡 Pythonの型名（型エラーの文面用）
function pyType(value) {
  if (value === null || value === undefined) return "NoneType";
  if (typeof value === "boolean") return "bool";
  if (typeof value === "number") {
    return Number.isInteger(value) ? "int" : "float";
  }
  if (typeof value === "string") return "str";
  if (Array.isArray(value)) return "list";
  return "dict";
}
function isNumberLike(value) {
  return typeof value === "number" || typeof value === "boolean";
}
function numValue(value) {
  return typeof value === "boolean" ? (value ? 1 : 0) : value;
}

// 💡 Pythonの等値（リスト・レコードは中身で比べる）
function pyEqual(left, right) {
  if (isNumberLike(left) && isNumberLike(right)) {
    return numValue(left) === numValue(right);
  }
  if (Array.isArray(left) && Array.isArray(right)) {
    return left.length === right.length &&
      left.every((v, i) => pyEqual(v, right[i]));
  }
  if (left && right && typeof left === "object" &&
      typeof right === "object" &&
      !Array.isArray(left) && !Array.isArray(right)) {
    const keys = Object.keys(left);
    return keys.length === Object.keys(right).length &&
      keys.every((k) => Object.hasOwn(right, k) &&
        pyEqual(left[k], right[k]));
  }
  return left === right;
}

// 💡 Pythonの比較（型が合わない組み合わせはエラー）
function pyCompare(op, left, right) {
  const comparable = (isNumberLike(left) && isNumberLike(right)) ||
    (typeof left === "string" && typeof right === "string") ||
    (Array.isArray(left) && Array.isArray(right));
  if (!comparable) {
    throw new Error(
      `'${op}' not supported between instances of ` +
      `'${pyType(left)}' and '${pyType(right)}'`);
  }
  if (Array.isArray(left)) {
    for (let i = 0; i < Math.min(left.length, right.length);
        i += 1) {
      if (!pyEqual(left[i], right[i])) {
        return pyCompare(op, left[i], right[i]);
      }
    }
    return pyCompare(op, left.length, right.length);
  }
  const a = numValue(left);
  const b = numValue(right);
  if (op === "<") return a < b;
  if (op === "<=") return a <= b;
  if (op === ">") return a > b;
  return a >= b;
}

// 💡 Pythonの算術（文字列・リストの連結と繰り返しを含む）
function pyBinary(op, left, right) {
  const fail = () => {
    throw new Error(
      `unsupported operand type(s) for ${op}: ` +
      `'${pyType(left)}' and '${pyType(right)}'`);
  };
  if (op === "+") {
    if (isNumberLike(left) && isNumberLike(right)) {
      return numValue(left) + numValue(right);
    }
    if (typeof left === "string" && typeof right === "string") {
      return left + right;
    }
    if (Array.isArray(left) && Array.isArray(right)) {
      return [...left, ...right];
    }
    fail();
  }
  if (op === "*") {
    if (isNumberLike(left) && isNumberLike(right)) {
      return numValue(left) * numValue(right);
    }
    const repeat = (items, count) => {
      if (!Number.isInteger(numValue(count))) fail();
      const n = Math.max(0, numValue(count));
      if (typeof items === "string") return items.repeat(n);
      return Array.from({length: n}, () => items).flat();
    };
    if ((typeof left === "string" || Array.isArray(left)) &&
        isNumberLike(right)) return repeat(left, right);
    if (isNumberLike(left) &&
        (typeof right === "string" || Array.isArray(right))) {
      return repeat(right, left);
    }
    fail();
  }
  if (!isNumberLike(left) || !isNumberLike(right)) fail();
  const a = numValue(left);
  const b = numValue(right);
  if (op === "-") return a - b;
  if (op === "/") {
    if (b === 0) throw new Error("division by zero");
    return a / b;
  }
  if (op === "%") {
    if (b === 0) throw new Error("integer division or modulo by zero");
    return ((a % b) + b) % b;
  }
  throw sabaError(`中間表現の演算子に対応していません: ${op}`);
}

// 💡 プロトタイプ汚染を避けて自前の項目として書く
function setKey(target, key, value) {
  if (key === "__proto__" || key === "constructor" ||
      key === "prototype") {
    Object.defineProperty(target, key, {
      value, writable: true, enumerable: true, configurable: true});
  } else {
    target[key] = value;
  }
}
function getKey(target, key) {
  if (target === null || target === undefined) return null;
  if (typeof target === "object" &&
      (key === "__proto__" || key === "constructor" ||
       key === "prototype") &&
      !Object.hasOwn(target, key)) {
    return null;
  }
  const value = target[key];
  return value === undefined ? null : value;
}

// 📌 IR v5のホスト境界（Python版HOST_BUILTINSと同じ一覧）
export const HOST_BUILTINS = new Set([
  "env", "env_list", "env_set", "env_clear", "env_list_add",
  "env_list_remove", "env_list_reset",
  "http_get", "http_post", "http_put", "http_patch",
  "http_delete", "http_head", "http_request",
  "find_channel", "find_role", "find_member", "fetch_member",
  "search_members", "list_members", "role_members", "list_roles",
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
  "first_attachment", "reaction_users", "list_reaction_users",
  "guild_emoji", "emoji_mention", "has_permission",
  "has_any_permission", "has_all_permissions",
  "member_permissions", "bot_permissions", "has_role",
  "has_any_role", "has_all_roles", "is_owner",
  "is_administrator", "is_bot_owner", "bot_owner_ids",
  "list_channel_overwrites", "channel_overwrite",
  "session_set", "session_get", "session_exists",
  "session_delete", "session_keys", "invite_join",
  "invite_leave", "invite_snapshot", "invite_stats",
  "invite_stats_for", "store_entries", "store_sum",
  "store_count", "top_members",
  "tts_speakers", "transcribe_file", "delete_recording",
  // 💡 メディア生成・加工と外部コマンド（ホスト境界）
  "make_image", "process_image", "overlay_image", "frame_image", "make_quote_image",
  "image_info", "run_external",
]);

// 💡 アクションへ載せる安全な要約（秘密値の垂れ流し防止）
function hostSummary(value) {
  if (Array.isArray(value)) return value.map(hostSummary);
  if (value && typeof value === "object") {
    const out = {};
    for (const [k, v] of Object.entries(value)) {
      if (["token", "authorization", "bearer", "secret"]
          .includes(k)) continue;
      setKey(out, k, hostSummary(v));
    }
    return out;
  }
  if (value === null || ["string", "number", "boolean"]
      .includes(typeof value)) return value;
  return toText(value);
}


// 📌 メディア組み込み（make_image等）と外部コマンド
// 💡 dry-runではPython参照実装と同じ決定的な記述子を返し、
// 💡 実接続ではBotフォルダ内のPNGを実際に生成・加工する。
// 💡 PNG以外の加工は明示エラーにする（黙って落とさない）
const MEDIA_BUILTINS = new Set([
  "make_image", "process_image", "overlay_image", "frame_image", "make_quote_image",
  "image_info",
]);
const IMAGE_EXTENSIONS = new Set([
  "png", "jpg", "jpeg", "gif", "webp", "bmp",
]);
const MAX_IMAGE_PIXELS = 16000000;

function mediaOptions(args, index) {
  const value = args.length > index ? args[index] : null;
  return value && typeof value === "object" &&
      !Array.isArray(value) ? value : {};
}
function mediaInt(value, fallback = 0) {
  const number = Number(value);
  return Number.isFinite(number) ? Math.trunc(number) : fallback;
}
// 💡 Pythonのround（偶数丸め）にそろえる
function mediaRound(value) {
  const floor = Math.floor(value);
  const diff = value - floor;
  if (diff > 0.5) return floor + 1;
  if (diff < 0.5) return floor;
  return floor % 2 === 0 ? floor : floor + 1;
}
function mediaSourceDims(source) {
  let label = "";
  if (source && typeof source === "object" &&
      !Array.isArray(source)) {
    const width = mediaInt(source.width);
    const height = mediaInt(source.height);
    if (width && height) return [width, height];
    label = toText(source.filename || source.path || "");
  } else {
    label = toText(source);
  }
  // 💡 偽Discordの合成PNGは64x64
  return label.toLowerCase().endsWith(".png") ? [64, 64] : [0, 0];
}
function mediaDescriptorRecord(path, width, height, options) {
  const filename0 = path.replaceAll("\\", "/")
    .replace(/\/+$/, "").split("/").pop() || "file";
  const spoiler = Boolean(options.spoiler);
  const filename = spoiler && !filename0.startsWith("SPOILER_")
    ? `SPOILER_${filename0}` : filename0;
  const extension = filename.includes(".")
    ? filename.split(".").pop().toLowerCase() : "";
  const contentTypes = {
    png: "image/png", jpg: "image/jpeg", jpeg: "image/jpeg",
    gif: "image/gif", webp: "image/webp", bmp: "image/bmp",
  };
  return {
    id: "dry-run-attachment", name: filename, filename,
    url: path, size: 0, spoiler, path, width, height,
    content_type: contentTypes[extension] ??
      "application/octet-stream",
  };
}
// 💡 frame_imageの寸法計算（Python参照実装と同じ）
function frameDims(innerW, innerH, options, line) {
  const style = toText(options.style || "gold").toLowerCase();
  if (!["gold", "wood", "black", "white", "silver",
        "金", "木", "黒", "白", "銀"].includes(style)) {
    throw sabaError(
      "frame_image の style は gold（金）、wood（木）、" +
      "black（黒）、white（白）、silver（銀）の" +
      "どれかです。", line);
  }
  let width = innerW;
  let height = innerH;
  const targetW = mediaInt(options.width);
  if (targetW && width && targetW !== width) {
    height = Math.max(1, mediaRound(height * targetW / width));
    width = targetW;
  }
  let frameW = mediaInt(options.frame_width);
  if (!frameW) {
    frameW = Math.max(20, Math.min(76, mediaRound(width * 0.062)));
  }
  const mat = Math.max(10, mediaRound(frameW * 0.55));
  const scale = Math.max(0.5, width / 800);
  const plateLines = [options.title, options.author]
    .filter((value) => value);
  let bottomW = frameW;
  if (plateLines.length) {
    bottomW = Math.max(frameW, mediaRound(
      (plateLines.length > 1 ? 64 : 52) * scale));
  }
  const shadow = options.shadow ?? true;
  const pad = shadow ? mediaRound(frameW * 0.95) : 0;
  return {
    style, innerW: width, innerH: height,
    totalW: pad * 2 + frameW * 2 + mat * 2 + width,
    totalH: pad * 2 + frameW + bottomW + mat * 2 + height,
  };
}
// 💡 dry-runの決定的な記述子（Python参照実装と同じ）
function mediaDescriptor(name, args, line) {
  if (name === "make_image") {
    const options = mediaOptions(args, 1);
    const width = mediaInt(options.width, 800) || 800;
    const height = mediaInt(options.height, 450) || 450;
    if (width < 16 || width > 4000 ||
        height < 16 || height > 4000) {
      throw sabaError(
        "画像の幅と高さは16〜4000にしてください。", line);
    }
    return mediaDescriptorRecord(
      toText(args[0] ?? ""), width, height, options);
  }
  if (name === "image_info") {
    const source = args.length ? args[0] : "";
    const [width, height] = mediaSourceDims(source);
    const label = source && typeof source === "object" &&
        !Array.isArray(source)
      ? toText(source.filename || source.path || "")
      : toText(source);
    const record = mediaDescriptorRecord(label, width, height, {});
    const extension = record.filename.includes(".")
      ? record.filename.split(".").pop().toLowerCase() : "";
    return {
      filename: record.filename, extension, format: extension,
      size: 0, width, height,
      content_type: record.content_type,
    };
  }
  if (name === "process_image") {
    const options = mediaOptions(args, 2);
    let [width, height] = mediaSourceDims(args[0]);
    const cropW = mediaInt(options.crop_width);
    const cropH = mediaInt(options.crop_height);
    if (cropW || cropH) {
      width = cropW || width - mediaInt(options.crop_x);
      height = cropH || height - mediaInt(options.crop_y);
    }
    const rotate = ((mediaInt(options.rotate) % 360) + 360) % 360;
    if (rotate === 90 || rotate === 270) {
      [width, height] = [height, width];
    }
    let targetW = mediaInt(options.width);
    let targetH = mediaInt(options.height);
    if (targetW || targetH) {
      if (!targetW) {
        targetW = height
          ? Math.max(1, mediaRound(width * targetH / height)) : 1;
      }
      if (!targetH) {
        targetH = width
          ? Math.max(1, mediaRound(height * targetW / width)) : 1;
      }
      width = targetW;
      height = targetH;
    }
    return mediaDescriptorRecord(
      toText(args[1] ?? ""), width, height, options);
  }
  if (name === "overlay_image") {
    const options = mediaOptions(args, 3);
    const [width, height] = mediaSourceDims(args[0]);
    return mediaDescriptorRecord(
      toText(args[2] ?? ""), width, height, options);
  }
  if (name === "make_quote_image") {
    const options = mediaOptions(args, 2);
    return mediaDescriptorRecord(
      toText(args[1] ?? ""), 1200, 675, options);
  }
  // 💡 frame_image
  const options = mediaOptions(args, 2);
  const [innerW, innerH] = mediaSourceDims(args[0]);
  const dims = frameDims(innerW, innerH, options, line);
  return mediaDescriptorRecord(
    toText(args[1] ?? ""), dims.totalW, dims.totalH, options);
}

// 🔐 メディアのパスはBotフォルダ内の相対パスだけ許可する
function resolveMediaPath(label, baseDir, line) {
  const text = toText(label ?? "");
  if (!text || /^[a-z][a-z0-9+.-]*:/i.test(text) ||
      text.startsWith("/") || text.startsWith("\\")) {
    throw sabaError(
      "メディアのパスはBotフォルダ内の相対パスで" +
      "指定してください。", line);
  }
  const parts = text.replaceAll("\\", "/").split("/")
    .filter((part) => part && part !== ".");
  if (!parts.length || parts.includes("..")) {
    throw sabaError(
      "メディアのパスはBotフォルダの外を指せません。", line);
  }
  const root = resolve(baseDir ?? process.cwd());
  const full = resolve(root, ...parts);
  if (full !== root && !full.startsWith(root + sep)) {
    throw sabaError(
      "メディアのパスはBotフォルダの外を指せません。", line);
  }
  return {path: full, clean: parts.join("/"),
    filename: parts[parts.length - 1]};
}
function mediaExtension(label) {
  const name = toText(label ?? "").replaceAll("\\", "/")
    .split("/").pop() ?? "";
  return name.includes(".")
    ? name.split(".").pop().toLowerCase() : "";
}
function mediaSourceLabel(source) {
  if (source && typeof source === "object" &&
      !Array.isArray(source)) {
    return toText(source.path || source.local_path ||
      source.filename || source.name || "");
  }
  return toText(source ?? "");
}
// 💡 #RRGGBBを色にする（不正なら既定色、Go実行系と同じ）
function mediaParseColor(text, fallback) {
  let value = toText(text ?? "");
  if (!/^#[0-9A-Fa-f]{6}$/.test(value)) value = fallback;
  const parsed = Number.parseInt(value.slice(1), 16);
  return [(parsed >> 16) & 255, (parsed >> 8) & 255,
    parsed & 255, 255];
}
// 💡 PNGのCRC32
const CRC_TABLE = (() => {
  const table = new Int32Array(256);
  for (let n = 0; n < 256; n += 1) {
    let c = n;
    for (let k = 0; k < 8; k += 1) {
      c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
    table[n] = c;
  }
  return table;
})();
function crc32(buffer) {
  let crc = -1;
  for (const byte of buffer) {
    crc = (crc >>> 8) ^ CRC_TABLE[(crc ^ byte) & 255];
  }
  return (crc ^ -1) >>> 0;
}
// 💡 RGBA画素列をPNGへ符号化する
function encodePng(width, height, pixels) {
  const raw = Buffer.alloc(height * (1 + width * 4));
  for (let y = 0; y < height; y += 1) {
    const rowStart = y * (1 + width * 4);
    raw[rowStart] = 0;
    pixels.copy(raw, rowStart + 1, y * width * 4,
      (y + 1) * width * 4);
  }
  const chunk = (kind, data) => {
    const head = Buffer.alloc(8);
    head.writeUInt32BE(data.length, 0);
    head.write(kind, 4, "ascii");
    const crc = Buffer.alloc(4);
    crc.writeUInt32BE(
      crc32(Buffer.concat([head.subarray(4), data])), 0);
    return Buffer.concat([head, data, crc]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header[8] = 8;
  header[9] = 6;
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", header),
    chunk("IDAT", deflateSync(raw, {level: 6})),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}
// 💡 8/16ビット・非インタレースPNGをRGBAへ復号する
function decodePng(data, line) {
  const signature = [137, 80, 78, 71, 13, 10, 26, 10];
  if (data.length < 8 ||
      signature.some((byte, i) => data[i] !== byte)) {
    throw sabaError("PNG ファイルではありません。", line);
  }
  let pos = 8;
  let width = 0;
  let height = 0;
  let bitDepth = 0;
  let colorType = 0;
  let palette = [];
  let transparency = Buffer.alloc(0);
  const compressed = [];
  while (pos + 8 <= data.length) {
    const length = data.readUInt32BE(pos);
    const kind = data.toString("ascii", pos + 4, pos + 8);
    const body = data.subarray(pos + 8, pos + 8 + length);
    pos += 12 + length;
    if (kind === "IHDR") {
      width = body.readUInt32BE(0);
      height = body.readUInt32BE(4);
      bitDepth = body[8];
      colorType = body[9];
      if (body[12]) {
        throw sabaError(
          "インタレースPNGは加工できません。" +
          "別の画像を使ってください。", line);
      }
      if (![8, 16].includes(bitDepth)) {
        throw sabaError(
          "このPNGは加工できません（ビット深度）。" +
          "別の画像を使ってください。", line);
      }
    } else if (kind === "PLTE") {
      palette = [];
      for (let i = 0; i + 2 < body.length; i += 3) {
        palette.push([body[i], body[i + 1], body[i + 2]]);
      }
    } else if (kind === "tRNS") {
      transparency = Buffer.from(body);
    } else if (kind === "IDAT") {
      compressed.push(body);
    } else if (kind === "IEND") {
      break;
    }
  }
  if (!width || !height || width * height > MAX_IMAGE_PIXELS) {
    throw sabaError("画像の大きさが上限を超えています。", line);
  }
  const channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[colorType];
  if (!channels) {
    throw sabaError("このPNGは加工できません（色形式）。", line);
  }
  const step = bitDepth === 16 ? 2 : 1;
  const stride = width * channels * step;
  const expected = height * (1 + stride);
  let raw;
  try {
    raw = inflateSync(Buffer.concat(compressed),
      {maxOutputLength: expected + 1});
  } catch {
    throw sabaError("PNG ファイルが壊れています。", line);
  }
  if (raw.length > expected) {
    throw sabaError("画像の大きさが上限を超えています。", line);
  }
  const bytesPerPixel = channels * step;
  const pixels = Buffer.alloc(width * height * 4);
  let previous = Buffer.alloc(stride);
  let offset = 0;
  for (let y = 0; y < height; y += 1) {
    if (offset + 1 + stride > raw.length) {
      throw sabaError("PNG ファイルが壊れています。", line);
    }
    const filterKind = raw[offset];
    const row = Buffer.from(
      raw.subarray(offset + 1, offset + 1 + stride));
    offset += 1 + stride;
    for (let i = 0; i < stride; i += 1) {
      const left = i >= bytesPerPixel ? row[i - bytesPerPixel] : 0;
      const up = previous[i];
      const upLeft = i >= bytesPerPixel
        ? previous[i - bytesPerPixel] : 0;
      if (filterKind === 1) {
        row[i] = (row[i] + left) & 255;
      } else if (filterKind === 2) {
        row[i] = (row[i] + up) & 255;
      } else if (filterKind === 3) {
        row[i] = (row[i] + Math.floor((left + up) / 2)) & 255;
      } else if (filterKind === 4) {
        const guess = left + up - upLeft;
        const distances = [Math.abs(guess - left),
          Math.abs(guess - up), Math.abs(guess - upLeft)];
        const predictor = [left, up, upLeft][
          distances.indexOf(Math.min(...distances))];
        row[i] = (row[i] + predictor) & 255;
      } else if (filterKind !== 0) {
        throw sabaError("PNG ファイルが壊れています。", line);
      }
    }
    for (let x = 0; x < width; x += 1) {
      const base = x * channels * step;
      const values = [];
      for (let c = 0; c < channels; c += 1) {
        values.push(row[base + c * step]);
      }
      const out = (y * width + x) * 4;
      if (colorType === 0) {
        pixels.set([values[0], values[0], values[0], 255], out);
      } else if (colorType === 2) {
        pixels.set([values[0], values[1], values[2], 255], out);
      } else if (colorType === 3) {
        const rgb = palette[values[0]] ?? [0, 0, 0];
        const alpha = values[0] < transparency.length
          ? transparency[values[0]] : 255;
        pixels.set([rgb[0], rgb[1], rgb[2], alpha], out);
      } else if (colorType === 4) {
        pixels.set([values[0], values[0], values[0], values[1]],
          out);
      } else {
        pixels.set(values, out);
      }
    }
    previous = row;
  }
  return {width, height, pixels};
}
// 💡 画像ヘッダから寸法だけ読む（image_info用）
function imageHeaderDims(data) {
  if (data.length >= 24 &&
      data.toString("ascii", 1, 4) === "PNG") {
    return [data.readUInt32BE(16), data.readUInt32BE(20)];
  }
  if (data.length >= 10 &&
      ["GIF87a", "GIF89a"].includes(
        data.toString("ascii", 0, 6))) {
    return [data.readUInt16LE(6), data.readUInt16LE(8)];
  }
  if (data.length >= 26 && data[0] === 0x42 && data[1] === 0x4d) {
    return [Math.abs(data.readInt32LE(18)),
      Math.abs(data.readInt32LE(22))];
  }
  if (data.length >= 4 && data[0] === 0xff && data[1] === 0xd8) {
    let pos = 2;
    while (pos + 9 < data.length) {
      if (data[pos] !== 0xff) break;
      const marker = data[pos + 1];
      const length = data.readUInt16BE(pos + 2);
      if ([0xc0, 0xc1, 0xc2].includes(marker)) {
        return [data.readUInt16BE(pos + 7),
          data.readUInt16BE(pos + 5)];
      }
      pos += 2 + length;
    }
  }
  if (data.length >= 30 &&
      data.toString("ascii", 0, 4) === "RIFF" &&
      data.toString("ascii", 8, 12) === "WEBP") {
    const kind = data.toString("ascii", 12, 16);
    if (kind === "VP8X") {
      return [1 + (data[24] | (data[25] << 8) | (data[26] << 16)),
        1 + (data[27] | (data[28] << 8) | (data[29] << 16))];
    }
    if (kind === "VP8L" && data.length >= 25) {
      const bits = data.readUInt32LE(21);
      return [1 + (bits & 0x3fff), 1 + ((bits >> 14) & 0x3fff)];
    }
    if (kind === "VP8 " && data.length >= 30) {
      return [data.readUInt16LE(26) & 0x3fff,
        data.readUInt16LE(28) & 0x3fff];
    }
  }
  return [0, 0];
}
function mediaLoadPng(source, baseDir, line) {
  const label = mediaSourceLabel(source);
  const extension = mediaExtension(label);
  if (!IMAGE_EXTENSIONS.has(extension)) {
    throw sabaError("加工できるのは画像ファイルです。", line);
  }
  if (extension !== "png") {
    throw sabaError(
      "この実行系ではPNG以外の画像加工はできません。" +
      "PNGに変換してから使ってください。", line);
  }
  const resolved = resolveMediaPath(label, baseDir, line);
  let data;
  try {
    data = readFileSync(resolved.path);
  } catch {
    throw sabaError(`ファイルが見つかりません: ${label}`, line);
  }
  return decodePng(data, line);
}
function mediaSavePng(image, dest, options, baseDir, line) {
  const extension = mediaExtension(dest);
  if (!IMAGE_EXTENSIONS.has(extension)) {
    throw sabaError("出力先は画像ファイルにしてください。", line);
  }
  if (extension !== "png") {
    throw sabaError(
      "この実行系ではPNG以外の画像出力はできません。" +
      "出力先を .png にしてください。", line);
  }
  const resolved = resolveMediaPath(dest, baseDir, line);
  if (existsSync(resolved.path) && !options.overwrite) {
    throw sabaError(
      `${dest} はすでにあります。overwrite: true で` +
      "上書きできます。", line);
  }
  mkdirSync(dirname(resolved.path),
    {recursive: true, mode: 0o700});
  const data = encodePng(image.width, image.height, image.pixels);
  writeFileSync(resolved.path, data);
  const record = mediaDescriptorRecord(
    resolved.clean, image.width, image.height, options);
  record.id = resolved.clean;
  record.size = data.length;
  record.local_path = resolved.clean;
  return record;
}
function mediaResize(image, width, height) {
  const out = Buffer.alloc(width * height * 4);
  for (let y = 0; y < height; y += 1) {
    const sy = Math.min(image.height - 1,
      Math.floor(y * image.height / height));
    for (let x = 0; x < width; x += 1) {
      const sx = Math.min(image.width - 1,
        Math.floor(x * image.width / width));
      image.pixels.copy(out, (y * width + x) * 4,
        (sy * image.width + sx) * 4,
        (sy * image.width + sx) * 4 + 4);
    }
  }
  return {width, height, pixels: out};
}
// 💡 実接続のメディア処理（Go実行系と同じ簡易描画）
function mediaLive(name, args, baseDir, line) {
  if (name === "make_image") {
    if (!args.length) {
      throw sabaError(
        "make_image には出力先のパスが必要です。", line);
    }
    const options = mediaOptions(args, 1);
    const width = mediaInt(options.width) || 800;
    const height = mediaInt(options.height) || 450;
    if (width < 16 || width > 4000 ||
        height < 16 || height > 4000) {
      throw sabaError(
        "画像の幅と高さは16〜4000にしてください。", line);
    }
    if (width * height > MAX_IMAGE_PIXELS) {
      throw sabaError("画像の大きさが上限を超えています。", line);
    }
    const base = mediaParseColor(options.color, "#5865F2");
    const accent = toText(options.accent ?? "")
      ? mediaParseColor(options.accent, "#5865F2")
      : [255 - Math.floor(base[0] / 2),
         255 - Math.floor(base[1] / 2),
         255 - Math.floor(base[2] / 2), 255];
    const pixels = Buffer.alloc(width * height * 4);
    const band = Math.max(8, Math.floor(height / 8));
    const top = Math.max(4, Math.floor(height / 40));
    for (let y = 0; y < height; y += 1) {
      const color = y >= height - band || y < top ? accent : base;
      for (let x = 0; x < width; x += 1) {
        pixels.set(color, (y * width + x) * 4);
      }
    }
    return mediaSavePng({width, height, pixels},
      toText(args[0]), options, baseDir, line);
  }
  if (name === "image_info") {
    const source = args.length ? args[0] : "";
    const label = mediaSourceLabel(source);
    try {
      const resolved = resolveMediaPath(label, baseDir, line);
      const data = readFileSync(resolved.path);
      const [width, height] = imageHeaderDims(data);
      if (!width || !height) {
        return mediaDescriptor(name, args, line);
      }
      const record = mediaDescriptorRecord(
        label, width, height, {});
      const extension = mediaExtension(record.filename);
      return {
        filename: record.filename, extension,
        format: extension, size: data.length, width, height,
        content_type: record.content_type,
      };
    } catch (error) {
      if (error.saba && /相対パス|外を指/.test(error.message)) {
        throw error;
      }
      // 💡 読めない対象は記述子の寸法で返す（Go実行系と同じ）
      return mediaDescriptor(name, args, line);
    }
  }
  if (name === "process_image") {
    if (args.length < 2) {
      throw sabaError(
        "process_image には対象と出力先が必要です。", line);
    }
    const options = mediaOptions(args, 2);
    let image = mediaLoadPng(args[0], baseDir, line);
    let {width, height} = image;
    const cropX = mediaInt(options.crop_x);
    const cropY = mediaInt(options.crop_y);
    let cropW = mediaInt(options.crop_width);
    let cropH = mediaInt(options.crop_height);
    if (cropW || cropH) {
      cropW = cropW || width - cropX;
      cropH = cropH || height - cropY;
      if (cropX < 0 || cropY < 0 || cropW <= 0 || cropH <= 0 ||
          cropX + cropW > width || cropY + cropH > height) {
        throw sabaError("切り抜き範囲が画像の外です。", line);
      }
      const pixels = Buffer.alloc(cropW * cropH * 4);
      for (let y = 0; y < cropH; y += 1) {
        image.pixels.copy(pixels, y * cropW * 4,
          ((cropY + y) * width + cropX) * 4,
          ((cropY + y) * width + cropX + cropW) * 4);
      }
      image = {width: cropW, height: cropH, pixels};
      width = cropW;
      height = cropH;
    }
    if (options.grayscale) {
      const pixels = Buffer.from(image.pixels);
      for (let i = 0; i < pixels.length; i += 4) {
        const gray = Math.trunc(
          (299 * pixels[i] + 587 * pixels[i + 1] +
           114 * pixels[i + 2]) / 1000);
        pixels[i] = gray;
        pixels[i + 1] = gray;
        pixels[i + 2] = gray;
      }
      image = {...image, pixels};
    }
    const flip = toText(options.flip ?? "");
    if (flip === "horizontal" || flip === "vertical") {
      const pixels = Buffer.alloc(width * height * 4);
      for (let y = 0; y < height; y += 1) {
        for (let x = 0; x < width; x += 1) {
          const sx = flip === "horizontal" ? width - 1 - x : x;
          const sy = flip === "vertical" ? height - 1 - y : y;
          image.pixels.copy(pixels, (y * width + x) * 4,
            (sy * width + sx) * 4, (sy * width + sx) * 4 + 4);
        }
      }
      image = {...image, pixels};
    } else if (flip) {
      throw sabaError(
        "flip は horizontal か vertical です。", line);
    }
    const rotate = ((mediaInt(options.rotate) % 360) + 360) % 360;
    if (![0, 90, 180, 270].includes(rotate)) {
      throw sabaError(
        "rotate は0、90、180、270のどれかです。", line);
    }
    for (let turn = 0; turn < rotate / 90; turn += 1) {
      const pixels = Buffer.alloc(width * height * 4);
      for (let y = 0; y < width; y += 1) {
        for (let x = 0; x < height; x += 1) {
          image.pixels.copy(pixels, (y * height + x) * 4,
            ((height - 1 - x) * width + y) * 4,
            ((height - 1 - x) * width + y) * 4 + 4);
        }
      }
      image = {width: height, height: width, pixels};
      [width, height] = [height, width];
    }
    let targetW = mediaInt(options.width);
    let targetH = mediaInt(options.height);
    if (targetW || targetH) {
      if (!targetW) {
        targetW = Math.max(1,
          mediaRound(width * targetH / height));
      }
      if (!targetH) {
        targetH = Math.max(1,
          mediaRound(height * targetW / width));
      }
      if (targetW < 1 || targetW > 4000 ||
          targetH < 1 || targetH > 4000) {
        throw sabaError(
          "画像の幅と高さは1〜4000にしてください。", line);
      }
      image = mediaResize(image, targetW, targetH);
    }
    return mediaSavePng(image, toText(args[1]), options,
      baseDir, line);
  }
  if (name === "overlay_image") {
    if (args.length < 3) {
      throw sabaError(
        "overlay_image には対象・重ね画像・出力先が必要です。",
        line);
    }
    const options = mediaOptions(args, 3);
    const base = mediaLoadPng(args[0], baseDir, line);
    let over = mediaLoadPng(args[1], baseDir, line);
    const targetW = mediaInt(options.width);
    const targetH = mediaInt(options.height);
    if (targetW || targetH) {
      over = mediaResize(over, targetW || base.width,
        targetH || base.height);
    }
    const pixels = Buffer.from(base.pixels);
    const posX = mediaInt(options.x);
    const posY = mediaInt(options.y);
    for (let y = 0; y < over.height; y += 1) {
      for (let x = 0; x < over.width; x += 1) {
        const dx = posX + x;
        const dy = posY + y;
        if (dx < 0 || dy < 0 || dx >= base.width ||
            dy >= base.height) continue;
        const src = (y * over.width + x) * 4;
        const alpha = over.pixels[src + 3];
        if (!alpha) continue;
        const dst = (dy * base.width + dx) * 4;
        if (alpha === 255) {
          over.pixels.copy(pixels, dst, src, src + 4);
          continue;
        }
        const ratio = alpha / 255;
        for (let c = 0; c < 3; c += 1) {
          pixels[dst + c] = Math.trunc(
            over.pixels[src + c] * ratio +
            pixels[dst + c] * (1 - ratio));
        }
        pixels[dst + 3] = 255;
      }
    }
    return mediaSavePng(
      {width: base.width, height: base.height, pixels},
      toText(args[2]), options, baseDir, line);
  }
  // 💡 frame_image
  if (args.length < 2) {
    throw sabaError(
      "frame_image には対象と出力先が必要です。", line);
  }
  const options = mediaOptions(args, 2);
  let image = mediaLoadPng(args[0], baseDir, line);
  const dims = frameDims(image.width, image.height, options, line);
  if (dims.innerW !== image.width ||
      dims.innerH !== image.height) {
    image = mediaResize(image, dims.innerW, dims.innerH);
  }
  const palettes = {
    gold: [[146, 110, 32, 255], [212, 175, 55, 255],
      [250, 230, 150, 255]],
    wood: [[90, 60, 35, 255], [139, 94, 60, 255],
      [190, 145, 100, 255]],
    black: [[10, 10, 10, 255], [35, 35, 35, 255],
      [90, 90, 90, 255]],
    white: [[200, 200, 200, 255], [245, 245, 245, 255],
      [255, 255, 255, 255]],
    silver: [[130, 135, 145, 255], [192, 192, 192, 255],
      [240, 242, 245, 255]],
  };
  const aliases = {"金": "gold", "木": "wood", "黒": "black",
    "白": "white", "銀": "silver"};
  const palette = palettes[aliases[dims.style] ?? dims.style] ??
    palettes.gold;
  const {totalW, totalH} = dims;
  const pixels = Buffer.alloc(totalW * totalH * 4);
  const offsetX = Math.floor((totalW - dims.innerW) / 2);
  const offsetY = Math.floor((totalH - dims.innerH) / 2);
  for (let y = 0; y < totalH; y += 1) {
    for (let x = 0; x < totalW; x += 1) {
      const out = (y * totalW + x) * 4;
      if (x >= offsetX && x < offsetX + dims.innerW &&
          y >= offsetY && y < offsetY + dims.innerH) {
        image.pixels.copy(pixels, out,
          ((y - offsetY) * dims.innerW + (x - offsetX)) * 4,
          ((y - offsetY) * dims.innerW + (x - offsetX)) * 4 + 4);
        continue;
      }
      const edge = Math.min(x, y, totalW - 1 - x, totalH - 1 - y);
      const color = edge < 3 ? palette[0]
        : edge < offsetX - 8 ? palette[1] : palette[2];
      pixels.set(color, out);
    }
  }
  return mediaSavePng({width: totalW, height: totalH, pixels},
    toText(args[1]), options, baseDir, line);
}

// 🔐 外部コマンド実行（run_external）
// 🔐 bot宣言のexternal_commands許可リストだけを、シェルなし・
// 🔐 入出力上限・タイムアウト・最小環境変数で実行する
function runExternalLive(decl, name, argv, inputText, options, line) {
  let timeout = Number(decl.timeout_seconds) || 10;
  if (options.timeout_seconds !== null &&
      options.timeout_seconds !== undefined) {
    const requested = Number(options.timeout_seconds);
    if (requested < timeout) timeout = requested;
  }
  if (!(timeout > 0)) {
    throw sabaError(
      "run_external の timeout が正しくありません。", line);
  }
  const maxOutput = mediaInt(decl.max_output_bytes) || 65536;
  const env = {};
  for (const key of ["PATH", "LANG", "LC_ALL", "TZ", "SYSTEMROOT",
                     "WINDIR", "TEMP", "TMP"]) {
    if (key in process.env) env[key] = process.env[key];
  }
  const result = spawnSync(toText(decl.command), argv, {
    shell: false,
    input: Buffer.from(inputText, "utf-8"),
    timeout: Math.max(1, Math.round(timeout * 1000)),
    // 💡 宣言上限（最大1MiB）までは受けて切り詰める
    maxBuffer: 1048576 + 1,
    env,
  });
  if (result.error?.code === "ETIMEDOUT") {
    throw sabaError(
      `外部コマンド ${name} が時間内に終わりませんでした。`,
      line);
  }
  if (result.error?.code === "ENOENT") {
    throw sabaError(
      `外部コマンド ${name} の実行ファイルが見つかりません。` +
      "bot 宣言の command の場所を確認してください。", line);
  }
  const stdout = result.stdout ?? Buffer.alloc(0);
  const stderr = result.stderr ?? Buffer.alloc(0);
  const truncated = result.error?.code === "ENOBUFS" ||
    stdout.length > maxOutput || stderr.length > maxOutput;
  if (result.error && result.error.code !== "ENOBUFS") {
    throw sabaError(
      `外部コマンド ${name} を実行できませんでした。`, line);
  }
  return {
    exit_code: result.status ?? -1,
    stdout: stdout.subarray(0, maxOutput).toString("utf-8"),
    stderr: stderr.subarray(0, maxOutput).toString("utf-8"),
    truncated,
  };
}

// 📌 音声操作（共通音声サイドカーへ委譲する）
// 💡 正規形の正本は VOICE_SIDECAR.md と Python参照実装
// src/sabalang/voice_spec.py。dry-run記録は
// {kind,name,guild_id,channel_id,args,options}、実接続の
// 委譲本文は kind を除いた同じ形を POST /v1/voice へ送る
export const VOICE_ACTIONS = [
  "join_voice", "leave_voice", "play", "speak",
  "pause_playback", "resume_playback", "stop_playback",
  "start_recording", "stop_recording",
  "start_video", "stop_video",
];
export const VOICE_BUILTINS = [
  "tts_speakers", "transcribe_file", "delete_recording",
];
const VOICE_OPTION_ORDER = {
  join_voice: ["listen", "reason"],
  leave_voice: [],
  play: ["volume", "loop"],
  speak: ["speaker", "rate", "volume"],
  pause_playback: [],
  resume_playback: [],
  stop_playback: [],
  start_recording: [
    "consent_notice", "notice_channel_id", "max_seconds",
    "language", "transcribe", "keep_recording"],
  stop_recording: ["transcribe", "keep_recording"],
  start_video: ["loop"],
  stop_video: [],
};
const AUDIO_EXTENSIONS = [
  ".mp3", ".wav", ".ogg", ".opus", ".m4a", ".flac", ".webm"];
const VIDEO_EXTENSIONS = [".mp4", ".mov", ".webm", ".mkv"];
const BLOCKED_EXTENSIONS = [
  ".exe", ".dll", ".bat", ".cmd", ".sh", ".ps1", ".msi", ".com",
  ".scr", ".jar", ".app", ".dmg", ".vbs", ".js", ".html", ".htm"];
const VOICE_QUEUE_LIMIT = 20;

// 💡 音声操作かどうかを判定する
export function isVoiceAction(name) {
  return VOICE_ACTIONS.includes(name);
}

// 💡 bot宣言のvoice_recordingが有効かどうか
function voiceRecordingEnabled(bot) {
  const value = bot?.voice_recording;
  if (value === true) return true;
  return Boolean(value && typeof value === "object" &&
    !Array.isArray(value) && value.enabled === true);
}

// 💡 文字数（Pythonのlenと同じコードポイント数）
function charLength(text) {
  return [...text].length;
}
function charSlice(text, start, end = undefined) {
  return [...text].slice(start, end).join("");
}

// 💡 チャンネル値からIDを取り出す
function channelIdOf(value) {
  if (value && typeof value === "object" &&
      !Array.isArray(value)) {
    return toText(value.id ?? "");
  }
  if (typeof value === "string") return value;
  return toText(value?.id ?? "");
}

// 💡 メンバーの要約（VC参加者一覧用）
function memberSummary(value) {
  const row = value && typeof value === "object" ? value : {};
  return {
    id: toText(row.id ?? ""),
    name: toText(row.name || row.display_name || ""),
    bot: Boolean(row.bot),
  };
}

// 💡 チャンネルの要約（状態表示用）
export function channelSummary(value) {
  if (value === null || value === undefined) return null;
  const row = typeof value === "object" ? value : {};
  return {
    id: toText(row.id ?? ""),
    name: toText(row.name ?? ""),
    type: toText(row.type || "voice"),
    members: (Array.isArray(row.members) ? row.members : [])
      .map(memberSummary),
  };
}

// 📌 音声状態の初期値（voice.connected 等の正規形）
export function initialVoiceStatus() {
  return {
    connected: false, playing: false, paused: false,
    channel: null, queue_count: 0, current: "",
    recording: false, transcribing: false, listening: false,
    streaming: false, stream: "",
  };
}

// 💡 正規アクション1件を音声状態の写しへ反映する
export function applyVoiceAction(status, queue, action) {
  const name = action.name;
  const options = action.options ?? {};
  if (name === "join_voice") {
    const listen = Boolean(options.listen);
    if (status.connected &&
        Boolean(status.listening) !== listen) {
      // 💡 受信有無の切替は入り直しになるため再生は破棄する
      queue.length = 0;
      status.current = "";
      status.paused = false;
    }
    status.connected = true;
    status.listening = listen;
    if (action._channel !== null &&
        action._channel !== undefined) {
      status.channel = channelSummary(action._channel);
    } else if (!status.channel) {
      status.channel = {
        id: toText(action.channel_id ?? ""), name: "",
        type: "voice", members: []};
    } else {
      status.channel.id = toText(action.channel_id ?? "");
    }
  } else if (name === "leave_voice") {
    queue.length = 0;
    Object.assign(status, initialVoiceStatus());
  } else if (name === "play" || name === "speak") {
    const title = toText((action.args ?? [""])[0] ?? "");
    if (!status.current) status.current = title;
    else queue.push(title);
  } else if (name === "pause_playback") {
    if (status.current) status.paused = true;
  } else if (name === "resume_playback") {
    status.paused = false;
  } else if (name === "stop_playback") {
    queue.length = 0;
    status.current = "";
    status.paused = false;
  } else if (name === "start_recording") {
    status.recording = true;
  } else if (name === "stop_recording") {
    status.recording = false;
    status.transcribing = false;
  } else if (name === "start_video") {
    status.streaming = true;
    status.stream = toText((action.args ?? [""])[0] ?? "");
  } else if (name === "stop_video") {
    status.streaming = false;
    status.stream = "";
  }
  status.queue_count = queue.length;
  status.playing = Boolean(status.current) &&
    !Boolean(status.paused);
}

// 💡 読み上げ用テキスト整形（本体実行系と共通）
export function cleanSpeechText(text) {
  return text
    .replace(/<a?:([A-Za-z0-9_]+):\d+>/g, "$1")
    .replace(/<@[!&]?\d+>|<#\d+>/g, "メンション")
    .replace(/https?:\/\/\S+/g, "リンク")
    .replaceAll("@everyone", "全員")
    .replaceAll("@here", "ここにいる人")
    .split(/\s+/u).filter(Boolean).join(" ");
}

// 💡 メンション無効化（ゼロ幅文字を挿入する）
export function sanitizeMentions(text) {
  if (!text.includes("@")) return text;
  return text
    .replaceAll("@everyone", "@\u200beveryone")
    .replaceAll("@here", "@\u200bhere")
    .replace(/<@&(\d+)>/g, "<@\u200b&$1>");
}

// 💡 読み上げの分割（句読点・空白の位置を優先する）
export function splitSpeech(text, limit) {
  if (charLength(text) <= limit) return text ? [text] : [];
  const chunks = [];
  let rest = text;
  while (charLength(rest) > limit) {
    const window = charSlice(rest, 0, limit);
    let cut = -1;
    for (const mark of ["。", "！", "？", "!", "?", "、", " ",
        "\n"]) {
      const found = [...window].lastIndexOf(mark);
      if (found > cut) cut = found;
    }
    if (cut < Math.floor(limit / 3)) cut = limit - 1;
    chunks.push(charSlice(rest, 0, cut + 1).trim());
    rest = charSlice(rest, cut + 1).trim();
  }
  if (rest) chunks.push(rest);
  return chunks.filter(Boolean);
}

// 💡 play のパス検査（本体実行系と同じエラー文）
function checkAudioPath(text, line) {
  if (text.includes("://") ||
      text.startsWith("http:") || text.startsWith("https:")) {
    throw sabaError(
      "play ではURLを再生できません。Botフォルダへ置いた" +
      "音声ファイルの相対パスを指定してください。", line);
  }
  if (!text || text.startsWith("/") || text.startsWith("~") ||
      text.replaceAll("\\", "/").split("/").includes("..")) {
    throw sabaError(
      "play のパスはBotフォルダ内の相対パスにしてください" +
      "（例: audio/chime.mp3）。", line);
  }
  const suffix = text.includes(".")
    ? "." + text.split(".").at(-1).toLowerCase() : "";
  if (!AUDIO_EXTENSIONS.includes(suffix)) {
    throw sabaError(
      "play できるのは mp3、wav、ogg、opus、m4a、flac、" +
      "webm ファイルです。", line);
  }
}

// 💡 start_video のパス検査（playと同じ安全側の決め）
function checkVideoPath(text, line) {
  if (text.includes("://") ||
      text.startsWith("http:") || text.startsWith("https:")) {
    throw sabaError(
      "start_video ではURLを配信できません。Botフォルダへ置いた" +
      "動画ファイルの相対パスを指定してください。", line);
  }
  if (!text || text.startsWith("/") || text.startsWith("~") ||
      text.replaceAll("\\", "/").split("/").includes("..")) {
    throw sabaError(
      "start_video のパスはBotフォルダ内の相対パスにしてください" +
      "（例: video/clip.mp4）。", line);
  }
  const suffix = text.includes(".")
    ? "." + text.split(".").at(-1).toLowerCase() : "";
  if (!VIDEO_EXTENSIONS.includes(suffix)) {
    throw sabaError(
      "start_video できるのは mp4、mov、webm、mkv " +
      "ファイルです。", line);
  }
}

// 💡 speak の上限（bot宣言 speech と SABA_TTS_MAX_CHARS）
function speechLimit(bot, environ, line) {
  let limit = bot?.speech_max_chars ?? 200;
  if (typeof limit !== "number" ||
      !(1 <= Math.trunc(limit) && Math.trunc(limit) <= 2000)) {
    limit = 200;
  }
  limit = Math.trunc(limit);
  const raw = String(environ?.SABA_TTS_MAX_CHARS ?? "").trim();
  if (raw) {
    if (!/^[+-]?\d+$/.test(raw)) {
      throw sabaError(
        "環境変数 SABA_TTS_MAX_CHARS は整数に" +
        "してください。", line);
    }
    const value = Number(raw);
    if (!(1 <= value && value <= 2000)) {
      throw sabaError(
        "環境変数 SABA_TTS_MAX_CHARS は1〜2000に" +
        "してください。", line);
    }
    limit = value;
  }
  return limit;
}

// 💡 言語コードの検査
function checkLanguage(language, line) {
  if (language &&
      !/^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})?$/.test(language)) {
    throw sabaError(
      "文字起こしの language は \"ja\" のような" +
      "言語コードにしてください。", line);
  }
}

// 📌 音声操作を正規アクション列へそろえる
// 💡 speak分割と告知送信は複数アクションへ展開する。
// 💡 join_voice の _channel は状態更新用で、記録・送信前に除く
export function normalizeVoiceAction(name, guildId, args, options, {
  bot = {}, environ = null, noticeChannel = null,
  queueCount = 0, line = 1,
} = {}) {
  const fail = (message) => {
    throw sabaError(message, line);
  };
  const opts = options && typeof options === "object" &&
      !Array.isArray(options) ? options : {};
  if (!isVoiceAction(name)) {
    fail(`音声操作に対応していません: ${name}`);
  }
  const allowed = VOICE_OPTION_ORDER[name];
  const inputAllowed = new Set(allowed);
  if (name === "start_recording") {
    inputAllowed.add("notice_channel");
  }
  for (const key of Object.keys(opts)) {
    if (!inputAllowed.has(key)) {
      fail(`${name} に ${key} は書けません。使えるのは ` +
        (inputAllowed.size
          ? [...inputAllowed].sort().join("、") : "なし") +
        " です。");
    }
  }
  if (!guildId) fail(`${name} はサーバー内だけで使えます。`);
  const intents = bot?.intents;
  if (intents !== null && intents !== undefined &&
      !intents.includes("guild_voice_states")) {
    fail(`${name} には bot 宣言の intents に ` +
      "guild_voice_states が必要です。");
  }
  const action = (channelId, actionArgs, actionOptions) => ({
    kind: "action", name, guild_id: guildId,
    channel_id: channelId, args: actionArgs,
    options: actionOptions,
  });
  if (name === "join_voice") {
    const channel = args?.length ? args[0] : null;
    if (channel === null || channel === undefined) {
      fail("参加先のボイスチャンネルがありません。" +
        "先にVCへ入ってから実行してください。");
    }
    const row = channel && typeof channel === "object" &&
        !Array.isArray(channel) ? channel : {};
    const type = toText(row.type ?? "");
    const isVoice = Boolean(row.voice) ||
      ["voice", "stage_voice"].includes(type);
    if (!isVoice) {
      fail("join_voice にはボイスチャンネルが必要です。" +
        "member.voice_channel や voice_channel 型の" +
        "オプションを使ってください。");
    }
    const listen = Boolean(opts.listen ?? false);
    if (listen && !voiceRecordingEnabled(bot)) {
      fail("join_voice listen には bot 宣言の " +
        "voice_recording enabled が必要です。" +
        "音声受信は明示opt-inのときだけ有効になります。");
    }
    const result = action(channelIdOf(channel),
      [channelIdOf(channel)],
      {listen, reason: toText(opts.reason ?? "")});
    result._channel = channel;
    return [result];
  }
  if (["leave_voice", "pause_playback", "resume_playback",
      "stop_playback", "stop_video"].includes(name)) {
    return [action(null, [], {})];
  }
  if (name === "start_video") {
    const text = toText(args?.length ? args[0] : "").trim();
    checkVideoPath(text, line);
    return [action(null, [text],
      {loop: Boolean(opts.loop ?? false)})];
  }
  if (name === "play" || name === "speak") {
    if (queueCount >= VOICE_QUEUE_LIMIT) {
      fail(`再生キューがいっぱいです（${VOICE_QUEUE_LIMIT}件まで）。` +
        "stop_playback で止めるか、終わるまで" +
        "待ってください。");
    }
    const volume = opts.volume ?? 1;
    if (typeof volume !== "number" || !(0 <= volume && volume <= 2)) {
      fail("volume は0〜2にしてください。");
    }
    if (name === "play") {
      const text = toText(args?.length ? args[0] : "").trim();
      checkAudioPath(text, line);
      return [action(null, [text],
        {volume: Number(volume), loop: Boolean(opts.loop ?? false)})];
    }
    const text = sanitizeMentions(cleanSpeechText(
      toText(args?.length ? args[0] : "")));
    if (!text) fail("speak の文章が空です。");
    const rate = opts.rate ?? 1;
    if (typeof rate !== "number" || !(0.5 <= rate && rate <= 2)) {
      fail("rate は0.5〜2にしてください。");
    }
    let speaker = opts.speaker ?? null;
    if (speaker !== null) {
      if (typeof speaker !== "number" ||
          !Number.isInteger(speaker) ||
          !(0 <= speaker && speaker <= 10000)) {
        fail("speaker は0〜10000の整数にしてください。");
      }
      speaker = Math.trunc(speaker);
    }
    const limit = speechLimit(bot, environ, line);
    const onExceed = toText(bot?.speech_on_exceed || "error");
    if (charLength(text) > limit && onExceed === "error") {
      fail(`speak の文章は${limit}文字以内にしてください。` +
        "上限は bot 宣言の speech { max_chars 数値 } か" +
        "環境変数 SABA_TTS_MAX_CHARS で変えられ、" +
        "on_exceed split / truncate も選べます。");
    }
    const chunks = onExceed === "truncate"
      ? [charSlice(text, 0, limit)]
      : onExceed === "split" ? splitSpeech(text, limit) : [text];
    if (queueCount + chunks.length > VOICE_QUEUE_LIMIT) {
      fail(`再生キューがいっぱいです（${VOICE_QUEUE_LIMIT}件まで）。` +
        "stop_playback で止めるか、終わるまで" +
        "待ってください。");
    }
    return chunks.map((chunk) => action(null, [chunk], {
      speaker, rate: Number(rate), volume: Number(volume)}));
  }
  if (name === "start_recording") {
    if (!voiceRecordingEnabled(bot)) {
      fail("start_recording には bot 宣言の " +
        "voice_recording enabled が必要です。" +
        "録音は既定で無効です。");
    }
    if (!Object.hasOwn(opts, "consent_notice")) {
      fail("start_recording には consent_notice が必要です" +
        "（例: start_recording consent_notice " +
        "\"録音を開始します\" max_seconds 60）。" +
        "参加者への告知なしに録音はできません。");
    }
    const notice = sanitizeMentions(
      toText(opts.consent_notice ?? "").trim());
    if (!(1 <= charLength(notice) &&
        charLength(notice) <= 500)) {
      fail("consent_notice は1〜500文字にしてください。");
    }
    const maxSeconds = opts.max_seconds ?? 60;
    if (typeof maxSeconds !== "number" ||
        !Number.isInteger(maxSeconds) ||
        !(1 <= maxSeconds && maxSeconds <= 600)) {
      fail("max_seconds は1〜600の整数にしてください。");
    }
    const language = toText(opts.language ?? "").trim();
    checkLanguage(language, line);
    const target = Object.hasOwn(opts, "notice_channel")
      ? opts.notice_channel : noticeChannel;
    const targetId = target === null || target === undefined
      ? toText(opts.notice_channel_id ?? "")
      : channelIdOf(target);
    if (!targetId) {
      fail("録音の告知先チャンネルがありません。" +
        "notice_channel で指定してください。");
    }
    // 💡 告知してから録音を始める。告知は通常送信で送る
    return [
      {kind: "send", text: notice, channel: targetId},
      action(null, [], {
        consent_notice: notice,
        notice_channel_id: targetId,
        max_seconds: Math.trunc(maxSeconds),
        language,
        transcribe: Boolean(opts.transcribe ?? false),
        keep_recording: Boolean(opts.keep_recording ?? false),
      }),
    ];
  }
  // 💡 stop_recording
  return [action(null, [], {
    transcribe: Boolean(opts.transcribe ?? false),
    keep_recording: Boolean(opts.keep_recording ?? false),
  })];
}

// 💡 Botフォルダ内の相対パスだけを受け付ける
function validateRelativePath(text, what, line) {
  const cleaned = toText(text ?? "").trim().replaceAll("\\", "/");
  if (cleaned.includes("://") ||
      cleaned.startsWith("http:") ||
      cleaned.startsWith("https:")) {
    throw sabaError(
      `${what} ではURLを使えません。Botフォルダへ置いた` +
      "ファイルの相対パスを指定してください。", line);
  }
  const parts = cleaned.split("/")
    .filter((part) => part !== "" && part !== ".");
  if (!parts.length || cleaned.startsWith("/") ||
      cleaned.startsWith("~") || parts.includes("..") ||
      cleaned.includes(":") ||
      parts.some((part) => part.endsWith(".") ||
        part.endsWith(" "))) {
    throw sabaError(
      `${what} のパスはBotフォルダ内の相対パスにしてください` +
      "（例: assets/cat.png）。", line);
  }
  const normalized = parts.join("/");
  const base = normalized.split("/").at(-1);
  const suffix = base.includes(".")
    ? "." + base.split(".").at(-1).toLowerCase() : "";
  if (BLOCKED_EXTENSIONS.includes(suffix)) {
    throw sabaError(
      `${what} では実行形式のファイル（${suffix}）を` +
      "扱えません。", line);
  }
  if (!AUDIO_EXTENSIONS.includes(suffix)) {
    throw sabaError(
      `${what} に使えるのは ` +
      [...AUDIO_EXTENSIONS].sort().join("、") +
      " ファイルです。", line);
  }
  return normalized;
}

// 📌 音声系組み込みの引数を正規形へそろえる
export function normalizeVoiceBuiltin(name, args, {
  bot = {}, line = 1,
} = {}) {
  const fail = (message) => {
    throw sabaError(message, line);
  };
  if (name === "tts_speakers") {
    if (args.length) {
      fail("tts_speakers の引数の数が正しくありません。");
    }
    return [];
  }
  if (name === "transcribe_file") {
    if (![1, 2].includes(args.length)) {
      fail("transcribe_file の引数の数が正しくありません。");
    }
    const source = args[0];
    const path = source && typeof source === "object" &&
        !Array.isArray(source)
      ? toText(source.path || source.filename || "")
      : typeof source === "string" ? source
      : toText(source?.path || source?.filename || "");
    const normalized = validateRelativePath(
      path, "transcribe_file", line);
    let options = args.length > 1 ? args[1] : {};
    if (options === null || options === undefined) options = {};
    if (typeof options !== "object" || Array.isArray(options)) {
      fail("transcribe_file のオプションはレコードに" +
        "してください。");
    }
    for (const key of Object.keys(options)) {
      if (!["language", "prompt"].includes(key)) {
        fail(`transcribe_file に ${key} は書けません。` +
          "使えるのは language、prompt です。");
      }
    }
    const language = toText(options.language ?? "").trim();
    checkLanguage(language, line);
    const prompt = toText(options.prompt ?? "");
    if (charLength(prompt) > 2000) {
      fail("文字起こしの prompt は2000文字までに" +
        "してください。");
    }
    return [normalized, {language, prompt}];
  }
  if (name === "delete_recording") {
    if (args.length !== 1) {
      fail("delete_recording の引数の数が正しくありません。");
    }
    if (!voiceRecordingEnabled(bot)) {
      fail("delete_recording には bot 宣言の " +
        "voice_recording enabled が必要です。");
    }
    const source = args[0];
    const path = source && typeof source === "object" &&
        !Array.isArray(source)
      ? toText(source.path ?? "")
      : typeof source === "string" ? source
      : toText(source?.path ?? "");
    const normalized = validateRelativePath(
      path, "delete_recording", line);
    if (!normalized.startsWith("recordings/")) {
      fail("delete_recording できるのは recordings/ 配下の" +
        "録音だけです。");
    }
    return [normalized];
  }
  fail(`音声系の組み込みに対応していません: ${name}`);
}

// 📌 録音・文字起こし結果の正規レコード
export function recordingRecord(path, {
  size = 44, durationSeconds = 1, channel = null,
  guildId = "", guildName = "", memberCount = 0,
  transcribed = false, deleted = false,
} = {}) {
  return {
    path,
    filename: path.replaceAll("\\", "/").split("/").at(-1),
    size,
    duration_seconds: durationSeconds,
    channel: channelSummary(channel),
    guild: guildId ? {id: guildId, name: guildName} : null,
    member_count: memberCount,
    transcribed,
    deleted,
  };
}
export function transcriptRecord(text, {
  language = "", durationSeconds = 0, channel = null,
  guildId = "", guildName = "", recording = null,
} = {}) {
  return {
    text,
    language,
    duration_seconds: durationSeconds,
    member: null,
    channel: channelSummary(channel),
    guild: guildId ? {id: guildId, name: guildName} : null,
    recording,
  };
}

// 🔐 音声サイドカー設定（localhost限定・トークン必須）
// 💡 接続先の既定は http://127.0.0.1:8791 で、経路は付けない。
// 💡 トークンの値とURLそのものはエラー文へ出さない
export function voiceSidecarConfig(environ, line = 1) {
  const env = environ ?? {};
  const urlText = String(
    env.SABA_VOICE_SIDECAR_URL ?? "http://127.0.0.1:8791")
    .trim().replace(/\/+$/, "");
  const token = String(
    env.SABA_VOICE_SIDECAR_TOKEN ?? "");
  let url;
  try {
    url = new URL(urlText);
  } catch {
    url = null;
  }
  const hostname = url
    ? url.hostname.toLowerCase().replace(/^\[(.*)\]$/, "$1")
    : "";
  if (!url || url.protocol !== "http:" ||
      url.username || url.password || url.search || url.hash ||
      (url.pathname !== "" && url.pathname !== "/") ||
      !["127.0.0.1", "::1", "localhost"].includes(hostname)) {
    throw sabaError(
      "音声サイドカーの接続先は " +
      "http://127.0.0.1:8791 のようなlocalhostの" +
      "URLにしてください。", line);
  }
  if (!token) {
    throw sabaError(
      "環境変数 SABA_VOICE_SIDECAR_TOKEN が" +
      "設定されていません。", line);
  }
  return {url: urlText, token};
}

// 📌 正規アクションを共通音声サイドカーへ委譲する（実接続時）
// 💡 本文は正規形から kind を除いた形。失敗はサイドカーの
// 💡 エラー文をそのまま出し、トークンは出さない
export async function delegateVoiceAction(action, {
  environ = process.env, fetchImpl = globalThis.fetch,
  line = 1,
} = {}) {
  const config = voiceSidecarConfig(environ, line);
  if (typeof fetchImpl !== "function") {
    throw sabaError(
      "音声サイドカーへ接続できませんでした。" +
      "saba voice-sidecar が起動しているか、" +
      "SABA_VOICE_SIDECAR_URL が正しいか" +
      "確認してください。", line);
  }
  const payload = {
    name: action.name,
    guild_id: action.guild_id ?? null,
    channel_id: action.channel_id ?? null,
    args: action.args ?? [],
    options: action.options ?? {},
  };
  let response;
  try {
    response = await fetchImpl(`${config.url}/v1/voice`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
        Authorization: `Bearer ${config.token}`,
        "User-Agent": "SabaLang/0.40.0",
      },
      body: JSON.stringify(payload),
      redirect: "error",
      // 💡 文字起こしは最長録音でも終わるまで待つ
      signal: typeof AbortSignal !== "undefined" &&
          AbortSignal.timeout
        ? AbortSignal.timeout(
            ["transcribe_file", "stop_recording"]
              .includes(action.name) ? 660000 : 120000)
        : undefined,
    });
  } catch {
    throw sabaError(
      "音声サイドカーへ接続できませんでした。" +
      "saba voice-sidecar が起動しているか、" +
      "SABA_VOICE_SIDECAR_URL が正しいか" +
      "確認してください。", line);
  }
  const text = await response.text().catch(() => "");
  let data = null;
  try {
    data = JSON.parse(text);
  } catch {
    data = null;
  }
  if (!response.ok || !data || data.ok !== true) {
    const detail = data && typeof data.error === "string"
      ? data.error.replaceAll(config.token, "***")
      : `音声サイドカーでエラーが発生しました` +
        `（HTTP ${response.status}）。`;
    throw sabaError(detail, line);
  }
  return data;
}

// 📌 音声イベント取得（playback_end 等のハンドラ起動用）
export async function fetchVoiceEvents(since = 0, {
  environ = process.env, fetchImpl = globalThis.fetch,
  waitSeconds = 0, line = 1,
} = {}) {
  const config = voiceSidecarConfig(environ, line);
  let response;
  try {
    response = await fetchImpl(
      `${config.url}/v1/voice/events?since=${since}` +
      `&wait_seconds=${waitSeconds}`, {
        method: "GET",
        headers: {
          Accept: "application/json",
          Authorization: `Bearer ${config.token}`,
          "User-Agent": "SabaLang/0.40.0",
        },
        redirect: "error",
      });
  } catch {
    throw sabaError(
      "音声サイドカーへ接続できませんでした。" +
      "saba voice-sidecar が起動しているか、" +
      "SABA_VOICE_SIDECAR_URL が正しいか" +
      "確認してください。", line);
  }
  const text = await response.text().catch(() => "");
  let data = null;
  try {
    data = JSON.parse(text);
  } catch {
    data = null;
  }
  if (!response.ok || !data || data.ok !== true) {
    const detail = data && typeof data.error === "string"
      ? data.error.replaceAll(config.token, "***")
      : `音声サイドカーでエラーが発生しました` +
        `（HTTP ${response.status}）。`;
    throw sabaError(detail, line);
  }
  return data;
}

// 📌 同期VMからサイドカーへ送る（音声系組み込みの戻り値用）
// 💡 既存の同期HTTPワーカーを再利用し、リダイレクトは追わない
export function syncVoiceSidecarRequest(action, environ, line = 1) {
  const config = voiceSidecarConfig(environ, line);
  const url = new URL(`${config.url}/v1/voice`);
  const payload = {
    name: action.name,
    guild_id: action.guild_id ?? null,
    channel_id: action.channel_id ?? null,
    args: action.args ?? [],
    options: action.options ?? {},
  };
  let result;
  try {
    result = httpSendOnce({
      method: "POST",
      url: url.toString(),
      scheme: "http",
      host: url.hostname.replace(/^\[(.*)\]$/, "$1"),
      port: url.port === "" ? 80 : Number(url.port),
      target: "/v1/voice",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
        Authorization: `Bearer ${config.token}`,
        "User-Agent": "SabaLang/0.40.0",
      },
      body: JSON.stringify(payload),
      // 💡 文字起こしは最長録音でも終わるまで待つ
      timeout: ["transcribe_file", "stop_recording"]
        .includes(action.name) ? 660 : 120,
      maxBytes: 1048576,
      followRedirects: false,
      local: true,
    }, line);
  } catch {
    throw sabaError(
      "音声サイドカーへ接続できませんでした。" +
      "saba voice-sidecar が起動しているか、" +
      "SABA_VOICE_SIDECAR_URL が正しいか" +
      "確認してください。", line);
  }
  let data = null;
  try {
    data = JSON.parse(result.body.toString("utf-8"));
  } catch {
    data = null;
  }
  if (result.status < 200 || result.status >= 300 ||
      !data || data.ok !== true) {
    const detail = data && typeof data.error === "string"
      ? data.error.replaceAll(config.token, "***")
      : "音声サイドカーでエラーが発生しました" +
        `（HTTP ${result.status}）。`;
    throw sabaError(detail, line);
  }
  return data;
}

// 📌 環境変数の上書き状態（Python版env_configと同じ形）
function emptyEnvOverride() {
  return {has_set: false, set: "", add: [], remove: []};
}
function normalizeEnvOverride(raw) {
  if (raw === null || raw === undefined) return emptyEnvOverride();
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) {
    return null;
  }
  const hasSet = raw.has_set ?? false;
  const value = raw.set ?? "";
  const add = raw.add ?? [];
  const remove = raw.remove ?? [];
  if (typeof hasSet !== "boolean" || typeof value !== "string" ||
      value.length > 4000) return null;
  for (const items of [add, remove]) {
    if (!Array.isArray(items) || items.length > 1000 ||
        items.some((item) => typeof item !== "string" || !item ||
          item.length > 200)) return null;
  }
  const uniqueAdd = [...new Set(add)];
  const uniqueRemove = [...new Set(remove)]
    .filter((item) => !uniqueAdd.includes(item));
  return {has_set: hasSet, set: value,
    add: uniqueAdd, remove: uniqueRemove};
}
function parseEnvList(value) {
  return String(value ?? "").trim().split(/[,\s]+/).filter(Boolean);
}
function effectiveEnvList(base, state) {
  const removed = new Set(state.remove ?? []);
  const result = [...new Set(base)]
    .filter((item) => !removed.has(item));
  for (const item of state.add ?? []) {
    if (!result.includes(item)) result.push(item);
  }
  return result;
}

// 📌 外部HTTP通信（Python版http_clientと同じ安全側の既定値）
// 🔐 https既定・許可ホストだけ・IP直接指定とローカル宛先は拒否。
// 🔐 allow_localのループバック完全一致だけが例外
const HTTP_METHODS = new Set(
  ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD"]);
const HTTP_HOST_NAME =
  /^(?=.{1,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)(\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)+$/;
const HTTP_FORBIDDEN_HEADERS = new Set([
  "host", "content-length", "connection", "transfer-encoding",
  "proxy-authorization", "proxy-connection", "te", "trailer",
  "upgrade", "expect"]);

function hostAllowed(host, patterns) {
  const lowered = host.trim().toLowerCase().replace(/\.$/, "");
  for (const pattern of patterns ?? []) {
    const entry = String(pattern).trim().toLowerCase();
    if (entry.startsWith("*.")) {
      if (lowered.endsWith(entry.slice(1)) &&
          lowered !== entry.slice(2)) return true;
    } else if (lowered === entry) return true;
  }
  return false;
}

// 💡 IPアドレスかどうかと種類（IPv4・IPv6の簡易判定）
function parseIp(host) {
  const v4 = host.match(/^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/);
  if (v4) {
    const parts = v4.slice(1).map(Number);
    if (parts.some((p) => p > 255)) return null;
    return {version: 4, parts, text: parts.join(".")};
  }
  if (host.includes(":")) {
    // 💡 IPv6は圧縮形を展開して判定する
    let text = host.toLowerCase();
    const zone = text.indexOf("%");
    if (zone >= 0) text = text.slice(0, zone);
    const halves = text.split("::");
    if (halves.length > 2) return null;
    const expand = (part) => part === "" ? [] : part.split(":");
    let groups;
    if (halves.length === 2) {
      const left = expand(halves[0]);
      const right = expand(halves[1]);
      if (left.length + right.length > 7) return null;
      groups = [...left,
        ...Array(8 - left.length - right.length).fill("0"),
        ...right];
    } else {
      groups = expand(text);
      if (groups.length !== 8) return null;
    }
    const values = [];
    for (const group of groups) {
      if (group.includes(".")) {
        const tail = parseIp(group);
        if (!tail || tail.version !== 4) return null;
        values.push((tail.parts[0] << 8) | tail.parts[1],
          (tail.parts[2] << 8) | tail.parts[3]);
      } else {
        if (!/^[0-9a-f]{1,4}$/.test(group)) return null;
        values.push(Number.parseInt(group, 16));
      }
    }
    if (values.length !== 8) return null;
    return {version: 6, parts: values, text: host.toLowerCase()};
  }
  return null;
}
function isLoopbackIp(ip) {
  if (!ip) return false;
  if (ip.version === 4) return ip.parts[0] === 127;
  return ip.parts.every((p, i) => p === (i === 7 ? 1 : 0));
}
function isPublicIp(ip) {
  if (!ip) return false;
  if (ip.version === 6) {
    const [a, b] = ip.parts;
    // 🔐 グローバルユニキャスト2000::/3だけ。文書用2001:db8::/32と
    // 🔐 IPv4埋め込み形は公開先として扱わない
    if ((a & 0xe000) !== 0x2000) return false;
    if (a === 0x2001 && b === 0x0db8) return false;
    return true;
  }
  const [a, b, c] = ip.parts;
  if (a === 0 || a === 10 || a === 127) return false;
  if (a === 100 && b >= 64 && b <= 127) return false;
  if (a === 169 && b === 254) return false;
  if (a === 172 && b >= 16 && b <= 31) return false;
  if (a === 192 && b === 0 && c === 0) return false;
  if (a === 192 && b === 0 && c === 2) return false;
  if (a === 192 && b === 88 && c === 99) return false;
  if (a === 192 && b === 168) return false;
  if (a === 198 && (b === 18 || b === 19)) return false;
  if (a === 198 && b === 51 && c === 100) return false;
  if (a === 203 && b === 0 && c === 113) return false;
  if (a >= 224) return false;
  return true;
}
function parseAllowLocal(entry) {
  const text = String(entry).trim().toLowerCase();
  if (!text || text.includes("*") || text.includes("/") ||
      text.includes("@")) return null;
  let host;
  let portText;
  if (text.startsWith("[")) {
    const closing = text.indexOf("]");
    if (closing < 0 || text[closing + 1] !== ":") return null;
    host = text.slice(1, closing);
    portText = text.slice(closing + 2);
  } else {
    const at = text.lastIndexOf(":");
    if (at < 0) return null;
    host = text.slice(0, at);
    portText = text.slice(at + 1);
  }
  if (!/^\d+$/.test(portText)) return null;
  const port = Number(portText);
  if (port < 1 || port > 65535) return null;
  host = host.replace(/\.$/, "");
  if (host === "localhost") return [host, port];
  const ip = parseIp(host);
  if (!ip || !isLoopbackIp(ip)) return null;
  return [ip.version === 6 ? "::1" : ip.text, port];
}
function localAllowed(host, port, entries) {
  let lowered = host.trim().toLowerCase().replace(/\.$/, "");
  const ip = parseIp(lowered);
  if (ip && ip.version === 6 && isLoopbackIp(ip)) lowered = "::1";
  else if (ip) lowered = ip.text;
  return (entries ?? []).some((entry) => {
    const parsed = parseAllowLocal(entry);
    return parsed && parsed[0] === lowered && parsed[1] === port;
  });
}
function isLocalHost(host) {
  if (host === "localhost" || host.endsWith(".localhost")) {
    return true;
  }
  return isLoopbackIp(parseIp(host));
}

// 💡 URLの形と送信先を検査する（dry-runでも必ず行う）
export function validateHttpUrl(url, allowHosts, allowHttp = false,
    line = null, allowLocal = []) {
  const fail = (message) => {
    throw sabaError(message, line);
  };
  if (typeof url !== "string" || !url.trim() || url.length > 2048) {
    fail("http のURLは2048文字以内の文字列にしてください。");
  }
  if (/[\x00-\x1f]/.test(url)) {
    fail("http のURLに制御文字は使えません。");
  }
  let parts;
  try {
    parts = new URL(url.trim());
  } catch {
    fail("http のURLは https:// で始めてください。");
  }
  const scheme = parts.protocol.replace(/:$/, "").toLowerCase();
  if (!["https", "http"].includes(scheme)) {
    fail("http のURLは https:// で始めてください。");
  }
  if (parts.username || parts.password) {
    fail("http のURLに認証情報を埋め込めません。");
  }
  const host = parts.hostname.toLowerCase().replace(/\.$/, "")
    .replace(/^\[(.*)\]$/, "$1");
  if (!host) fail("http のURLにホストがありません。");
  const port = parts.port === "" ? null : Number(parts.port);
  if (port !== null && (!Number.isInteger(port) ||
      port < 0 || port > 65535)) {
    fail("http のURLのポートが正しくありません。");
  }
  const expectedPort = scheme === "https" ? 443 : 80;
  const effectivePort = port ?? expectedPort;
  if (isLocalHost(host)) {
    if (localAllowed(host, effectivePort, allowLocal)) return parts;
    fail("http の送信先にローカルなホストは使えません。" +
      "同一マシンのサービスへつなぐ場合は、bot 宣言の " +
      "http に allow_local \"127.0.0.1:11434\" のように" +
      "ホスト:ポートを明示してください" +
      "（許可したポート以外へは送れません）。");
  }
  if (scheme === "http" && !allowHttp) {
    fail("http:// は既定で使えません。bot 宣言の http に " +
      "allow_http を書いた場合だけ使えます。");
  }
  if ([".local", ".internal", ".home", ".lan"]
      .some((suffix) => host.endsWith(suffix))) {
    fail("http の送信先にローカルなホストは使えません。");
  }
  if (parseIp(host)) {
    fail("http の送信先はIPアドレスではなく、許可した" +
      "ホスト名で書いてください。同一マシンへは " +
      "allow_local でループバックを指定してください。");
  }
  if (!HTTP_HOST_NAME.test(host)) {
    fail("http のホスト名が正しくありません。");
  }
  if (!(allowHosts ?? []).length) {
    fail("外部HTTPを使うには、bot 宣言に http { allow " +
      "\"api.example.com\" } のように許可先が必要です。");
  }
  if (!hostAllowed(host, allowHosts)) {
    fail(`http の送信先 ${host} は許可されていません。` +
      "bot 宣言の http allow へ追加してください。");
  }
  if (port !== null && port !== expectedPort) {
    fail(`http のポートは ${expectedPort} だけ使えます。`);
  }
  return parts;
}

function cleanHttpHeaders(raw, line) {
  const headers = {};
  if (raw === null || raw === undefined) return headers;
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) {
    throw sabaError("http の headers はレコードにしてください。", line);
  }
  if (Object.keys(raw).length > 20) {
    throw sabaError("http の headers は20件までです。", line);
  }
  for (const [key, value] of Object.entries(raw)) {
    const name = String(key).trim();
    const text = toText(value);
    if (!/^[!#$%&'*+\-.^_`|~0-9A-Za-z]+$/.test(name)) {
      throw sabaError(
        `http のヘッダー名 ${name} が正しくありません。`, line);
    }
    if (HTTP_FORBIDDEN_HEADERS.has(name.toLowerCase())) {
      throw sabaError(`http のヘッダー ${name} は指定できません。`, line);
    }
    if (text.length > 4096 || /[\x00-\x1f]/.test(text)) {
      throw sabaError(
        "http のヘッダー値が長すぎるか、制御文字を" +
        "含んでいます。", line);
    }
    headers[name] = text;
  }
  return headers;
}

// 🔐 認証ヘッダーは環境変数からだけ作り、値は外へ出さない
function envHttpHeaders(options, environ, line) {
  const headers = {};
  const namePattern = /^[A-Z][A-Z0-9_]{0,63}$/;
  if (options.bearer_env !== null &&
      options.bearer_env !== undefined) {
    const name = String(options.bearer_env);
    if (!namePattern.test(name)) {
      throw sabaError(
        "bearer_env には環境変数名（大文字・数字・_）を" +
        "書いてください。", line);
    }
    const value = environ[name] ?? "";
    if (!value) {
      throw sabaError(`環境変数 ${name} が設定されていません。`, line);
    }
    headers.Authorization = `Bearer ${value}`;
  }
  if (options.header_env !== null &&
      options.header_env !== undefined) {
    const raw = options.header_env;
    if (!raw || typeof raw !== "object" || Array.isArray(raw) ||
        Object.keys(raw).length > 5) {
      throw sabaError(
        "header_env は {\"X-Api-Key\": \"ENV_NAME\"} の" +
        "レコードにしてください。", line);
    }
    for (const [headerName, envName] of Object.entries(raw)) {
      const envText = String(envName);
      if (!namePattern.test(envText)) {
        throw sabaError(
          "header_env の値には環境変数名を書いてください。", line);
      }
      const value = environ[envText] ?? "";
      if (!value) {
        throw sabaError(
          `環境変数 ${envText} が設定されていません。`, line);
      }
      Object.assign(headers,
        cleanHttpHeaders({[headerName]: value}, line));
    }
  }
  return headers;
}

// 💡 送信前の検査を済ませたリクエスト記述を返す
function prepareHttpRequest(method, url, options, bot, environ, line) {
  const opts = {...(options ?? {})};
  const allowedKeys = new Set([
    "headers", "body", "json", "timeout", "max_bytes",
    "follow_redirects", "bearer_env", "header_env", "query"]);
  for (const key of Object.keys(opts)) {
    if (!allowedKeys.has(key)) {
      throw sabaError(
        `http のオプションに ${key} は書けません。使えるのは ` +
        [...allowedKeys].sort().join("、") + " です。", line);
    }
  }
  const verb = String(method).toUpperCase();
  if (!HTTP_METHODS.has(verb)) {
    throw sabaError(
      "http のメソッドは GET、POST、PUT、PATCH、DELETE、" +
      "HEAD のどれかです。", line);
  }
  const parts = validateHttpUrl(url, bot.http_allow_hosts ?? [],
    Boolean(bot.http_allow_http), line, bot.http_allow_local ?? []);
  const timeout = opts.timeout ?? bot.http_timeout ?? 5.0;
  if (typeof timeout !== "number" || !(timeout >= 0.1 &&
      timeout <= 30)) {
    throw sabaError("http の timeout は0.1〜30秒にしてください。", line);
  }
  const maxBytes = opts.max_bytes ?? bot.http_max_bytes ?? 262144;
  if (typeof maxBytes !== "number" ||
      !Number.isInteger(maxBytes) ||
      maxBytes < 1024 || maxBytes > 1048576) {
    throw sabaError(
      "http の max_bytes は1024〜1048576にしてください。", line);
  }
  const headers = cleanHttpHeaders(opts.headers, line);
  Object.assign(headers, envHttpHeaders(opts, environ, line));
  headers["User-Agent"] ??= "SabaLang/0.40.0";
  headers.Accept ??= "application/json, text/plain, */*";
  let body = null;
  if ("json" in opts && "body" in opts) {
    throw sabaError(
      "http の body と json はどちらか1つだけ書けます。", line);
  }
  if ("json" in opts) {
    body = JSON.stringify(opts.json ?? null);
    headers["Content-Type"] ??= "application/json";
  } else if ("body" in opts && opts.body !== null &&
      opts.body !== undefined) {
    if (typeof opts.body !== "string") {
      throw sabaError(
        "http の body は文字列にしてください。レコードは " +
        "json に書いてください。", line);
    }
    body = opts.body;
  }
  if (body !== null &&
      Buffer.byteLength(body, "utf-8") > 65536) {
    throw sabaError(
      "http の送信内容は65536バイトまでにしてください。", line);
  }
  if (["GET", "HEAD"].includes(verb) && body !== null) {
    throw sabaError(
      `http の ${verb} には body / json を書けません。`, line);
  }
  let target = parts.pathname || "/";
  let queryText = parts.search.replace(/^\?/, "");
  if (opts.query !== null && opts.query !== undefined) {
    if (!opts.query || typeof opts.query !== "object" ||
        Array.isArray(opts.query) ||
        Object.keys(opts.query).length > 20) {
      throw sabaError("http の query はレコードにしてください。", line);
    }
    const extra = new URLSearchParams();
    for (const [k, v] of Object.entries(opts.query)) {
      if (v !== null && v !== undefined) extra.set(k, toText(v));
    }
    queryText = [queryText, extra.toString()].filter(Boolean).join("&");
  }
  if (queryText) target = `${target}?${queryText}`;
  const host = parts.hostname.toLowerCase().replace(/\.$/, "")
    .replace(/^\[(.*)\]$/, "$1");
  return {
    method: verb,
    url: String(url).trim(),
    scheme: parts.protocol.replace(/:$/, ""),
    host,
    port: parts.port === "" ?
      (parts.protocol === "https:" ? 443 : 80) : Number(parts.port),
    target,
    headers,
    body,
    timeout,
    maxBytes,
    followRedirects: Boolean(opts.follow_redirects),
    local: isLocalHost(host),
  };
}

// 💡 同期VMから実通信するためのワーカー（解決済みIPへ直接つなぐ）
// 🔐 名前解決したIPが公開先でなければ送らず、TLS検証は元の名前で行う
const HTTP_WORKER_SOURCE = `
const {workerData} = require("node:worker_threads");
const dns = require("node:dns");
const http = require("node:http");
const https = require("node:https");
const req = workerData.request;
const view = new Int32Array(workerData.buffer);
const bytes = new Uint8Array(workerData.buffer);
function finish(payload) {
  const text = Buffer.from(JSON.stringify(payload), "utf-8");
  bytes.set(text.subarray(0, bytes.length - 8), 8);
  Atomics.store(view, 1, Math.min(text.length, bytes.length - 8));
  Atomics.store(view, 0, 1);
  Atomics.notify(view, 0);
}
function fail(message) { finish({error: message}); }
function isPublic(text) {
  if (text.includes(":")) {
    const head = text.toLowerCase().split(":")[0];
    const value = head === "" ? 0 : Number.parseInt(head, 16);
    if ((value & 0xe000) !== 0x2000) return false;
    if (value === 0x2001 &&
        text.toLowerCase().startsWith("2001:db8")) return false;
    return true;
  }
  const p = text.split(".").map(Number);
  const a = p[0], b = p[1], c = p[2];
  if (a === 0 || a === 10 || a === 127) return false;
  if (a === 100 && b >= 64 && b <= 127) return false;
  if (a === 169 && b === 254) return false;
  if (a === 172 && b >= 16 && b <= 31) return false;
  if (a === 192 && b === 0 && (c === 0 || c === 2)) return false;
  if (a === 192 && b === 88 && c === 99) return false;
  if (a === 192 && b === 168) return false;
  if (a === 198 && (b === 18 || b === 19)) return false;
  if (a === 198 && b === 51 && c === 100) return false;
  if (a === 203 && b === 0 && c === 113) return false;
  return a < 224;
}
function isLoopback(text) {
  return text === "::1" || text.startsWith("127.");
}
const deadline = Date.now() + req.timeout * 1000;
function send(address, family) {
  const remaining = Math.max(100, deadline - Date.now());
  const headers = {...req.headers};
  let hostHeader = req.host.includes(":") &&
    !req.host.startsWith("[") ? "[" + req.host + "]" : req.host;
  const defaultPort = req.scheme === "https" ? 443 : 80;
  if (req.port !== defaultPort) hostHeader += ":" + req.port;
  headers.Host = hostHeader;
  headers.Connection = "close";
  const body = req.body === null ? null :
    Buffer.from(req.body, "utf-8");
  if (body !== null) headers["Content-Length"] = String(body.length);
  const transport = req.scheme === "https" ? https : http;
  const request = transport.request({
    hostname: req.host,
    port: req.port,
    path: req.target,
    method: req.method,
    headers,
    servername: req.host,
    lookup: (hostname, options, callback) => {
      if (options && options.all) {
        callback(null, [{address, family}]);
      } else callback(null, address, family);
    },
    timeout: remaining,
  }, (response) => {
    const chunks = [];
    let total = 0;
    response.on("data", (chunk) => {
      total += chunk.length;
      if (total > req.maxBytes) {
        request.destroy();
        fail("http の応答が上限（" + req.maxBytes +
          "バイト）を超えました。max_bytes を上げるか、" +
          "取得範囲を絞ってください。");
        return;
      }
      chunks.push(chunk);
    });
    response.on("end", () => {
      const responseHeaders = {};
      for (const [k, v] of Object.entries(response.headers)) {
        responseHeaders[k.toLowerCase()] =
          Array.isArray(v) ? v.join(", ") : String(v ?? "");
      }
      finish({
        status: response.statusCode,
        headers: responseHeaders,
        body: Buffer.concat(chunks).toString("base64"),
      });
    });
  });
  request.on("timeout", () => {
    request.destroy();
    fail("http の通信がタイムアウトしました。");
  });
  request.on("error", (error) => {
    if (Date.now() >= deadline) {
      fail("http の通信がタイムアウトしました。");
    } else {
      fail("http の通信に失敗しました（" +
        (error && error.name ? error.name : "不明") +
        "）。送信先とネットワークを確認してください。");
    }
  });
  if (body !== null) request.write(body);
  request.end();
}
if (/^[0-9.]+$/.test(req.host) || req.host.includes(":")) {
  send(req.host, req.host.includes(":") ? 6 : 4);
} else {
  dns.lookup(req.host, {all: true, verbatim: true},
    (error, addresses) => {
      if (error || !addresses || addresses.length === 0) {
        fail("http の送信先 " + req.host +
          " を解決できませんでした。");
        return;
      }
      for (const entry of addresses) {
        const ok = req.local ? isLoopback(entry.address)
          : isPublic(entry.address);
        if (!ok) {
          fail(req.local
            ? "http の送信先がループバック以外へ解決された" +
              "ため送りませんでした（SSRF対策）。"
            : "http の送信先がプライベート・ループバック等の" +
              "アドレスのため送りませんでした（SSRF対策）。");
          return;
        }
      }
      send(addresses[0].address, addresses[0].family);
    });
}
`;

function httpSendOnce(request, line) {
  const capacity = request.maxBytes * 2 + 262144;
  const buffer = new SharedArrayBuffer(capacity);
  const view = new Int32Array(buffer);
  const worker = new Worker(HTTP_WORKER_SOURCE, {
    eval: true,
    workerData: {request, buffer},
  });
  worker.unref();
  const waitMs = Math.ceil(request.timeout * 1000) + 2000;
  const result = Atomics.wait(view, 0, 0, waitMs);
  if (result === "timed-out") {
    void worker.terminate();
    throw sabaError("http の通信がタイムアウトしました。", line);
  }
  const length = Atomics.load(view, 1);
  const text = Buffer.from(
    new Uint8Array(buffer, 8, length)).toString("utf-8");
  void worker.terminate();
  let payload;
  try {
    payload = JSON.parse(text);
  } catch {
    throw sabaError(
      "http の通信に失敗しました（不明）。" +
      "送信先とネットワークを確認してください。", line);
  }
  if (payload.error) throw sabaError(payload.error, line);
  return {
    status: payload.status,
    headers: payload.headers ?? {},
    body: Buffer.from(payload.body ?? "", "base64"),
  };
}

function httpResponseRecord(status, headers, body, url) {
  const text = body.toString("utf-8");
  let parsed = null;
  const contentType = headers["content-type"] ?? "";
  if (contentType.includes("json") ||
      ["{", "["].includes(text.trimStart().charAt(0))) {
    try {
      parsed = text.trim() ? JSON.parse(text) : null;
    } catch {
      parsed = null;
    }
  }
  return {
    status,
    ok: status >= 200 && status < 300,
    headers,
    text,
    json: parsed,
    url,
    bytes: body.length,
  };
}

// 💡 検査して送信し、応答レコードを返す（リダイレクト先も再検査）
function performHttpRequest(method, url, options, bot, environ, line) {
  let request = prepareHttpRequest(
    method, url, options, bot, environ, line);
  const deadline = Date.now() + request.timeout * 1000;
  for (let redirects = 0; redirects <= 3; redirects += 1) {
    const {status, headers, body} = httpSendOnce(request, line);
    const location = headers.location ?? "";
    if (![301, 302, 303, 307, 308].includes(status) ||
        !location || !request.followRedirects) {
      return httpResponseRecord(status, headers, body, request.url);
    }
    if (redirects >= 3) {
      throw sabaError(
        "http のリダイレクトが3回を超えました。", line);
    }
    const nextUrl = new URL(location, request.url).toString();
    let nextMethod = request.method;
    const nextOptions = {
      headers: Object.fromEntries(
        Object.entries(request.headers).filter(([k]) =>
          !["authorization", "cookie"].includes(k.toLowerCase()))),
      timeout: Math.max((deadline - Date.now()) / 1000, 0.1),
      max_bytes: request.maxBytes,
      follow_redirects: true,
    };
    if (status === 303 ||
        ([301, 302].includes(status) &&
         !["GET", "HEAD"].includes(nextMethod))) {
      nextMethod = "GET";
    } else if (request.body !== null) {
      nextOptions.body = request.body;
    }
    request = prepareHttpRequest(
      nextMethod, nextUrl, nextOptions, bot, {}, line);
  }
  throw sabaError("http のリダイレクトが多すぎます。", line);
}

// 💡 純粋な組み込み（文字列・数値・レコード・リスト）
const PURE_MISSING = Symbol("pure-missing");
function pureBuiltin(name, args, state) {
  const t = (v) => toText(v);
  // 💡 数値化はPythonのfloat()に寄せ、nullやレコードは弾く
  const n = (v) => {
    if (typeof v === "boolean") return v ? 1 : 0;
    if (typeof v === "number") return v;
    if (typeof v === "string" && v.trim() !== "") {
      const parsed = Number(v.trim().replaceAll("_", ""));
      if (!Number.isNaN(parsed)) return parsed;
    }
    throw new Error("number conversion failed");
  };
  const rec = (v) => {
    if (!v || typeof v !== "object" || Array.isArray(v)) {
      throw new Error("record required");
    }
    return v;
  };
  const seq = (v) => {
    if (Array.isArray(v)) return v;
    if (typeof v === "string") return [...v];
    throw new Error("sequence required");
  };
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
    case "lines": {
      if (args.length !== 1) return PURE_MISSING;
      const text = t(args[0]);
      if (text === "") return [];
      const rows = text.split(
        /\r\n|[\n\r\v\f\x1c-\x1e\x85\u2028\u2029]/);
      if (/[\n\r\v\f\x1c-\x1e\x85\u2028\u2029]$/.test(text)) {
        rows.pop();
      }
      return rows.slice(0, 10000);
    }
    case "words":
      return args.length === 1 ? t(args[0]).split(/\s+/).filter(Boolean).slice(0, 10000) : PURE_MISSING;
    case "is_blank": return args.length === 1 ? !t(args[0]).trim() : PURE_MISSING;
    case "starts_with": return args.length === 2 ? t(args[0]).startsWith(t(args[1])) : PURE_MISSING;
    case "ends_with": return args.length === 2 ? t(args[0]).endsWith(t(args[1])) : PURE_MISSING;
    case "index_of": case "find_text": {
      if (args.length !== 2) return PURE_MISSING;
      const at = t(args[0]).indexOf(t(args[1]));
      return at < 0 ? -1 : [...t(args[0]).slice(0, at)].length;
    }
    case "last_index_of": {
      if (args.length !== 2) return PURE_MISSING;
      const at = t(args[0]).lastIndexOf(t(args[1]));
      return at < 0 ? -1 : [...t(args[0]).slice(0, at)].length;
    }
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
      if (!t(args[1])) throw sabaError("count_text の2番目が空です。");
      return t(args[0]).split(t(args[1])).length - 1;
    }
    case "replace": {
      if (args.length !== 3) return PURE_MISSING;
      if (!t(args[1])) throw sabaError("replace の2番目が空です。");
      const r = t(args[0]).split(t(args[1])).join(t(args[2]));
      if (r.length > 100000) throw sabaError("replace の結果が長すぎます。");
      return r;
    }
    case "split": {
      if (args.length === 1) return t(args[0]).split(/\s+/).filter(Boolean).slice(0, 10000);
      if (args.length !== 2) return PURE_MISSING;
      if (!t(args[1])) throw sabaError("split の区切りが空です。");
      const parts = t(args[0]).split(t(args[1]));
      if (parts.length > 10000) throw sabaError("split の結果は10000件までです。");
      return parts;
    }
    case "substring": case "slice_text": {
      if (args.length < 2 || args.length > 3) return PURE_MISSING;
      const chars = [...t(args[0])];
      let start = Math.trunc(n(args[1]));
      let end = args.length > 2 ? Math.trunc(n(args[2]))
        : chars.length;
      if (start < 0) start += chars.length;
      if (end < 0) end += chars.length;
      start = Math.min(Math.max(start, 0), chars.length);
      end = Math.min(Math.max(end, 0), chars.length);
      return end >= start ? chars.slice(start, end).join("") : "";
    }
    case "repeat_text": {
      if (args.length !== 2) return PURE_MISSING;
      const c = Math.trunc(n(args[1]));
      if (c < 0 || c > 10000 ||
          [...t(args[0])].length * c > 100000) {
        throw sabaError("repeat_text の結果は100000文字までです。");
      }
      return t(args[0]).repeat(c);
    }
    case "pad_left": case "pad_right": {
      if (args.length < 2 || args.length > 3) return PURE_MISSING;
      const width = Math.trunc(n(args[1]));
      const fill = args.length > 2 ? t(args[2]) : " ";
      if (width < 0 || width > 10000 || [...fill].length !== 1) {
        throw sabaError(`${name} の幅は0〜10000、埋める文字は1文字にしてください。`);
      }
      const text = t(args[0]);
      const missing = Math.max(0, width - [...text].length);
      return name === "pad_left"
        ? fill.repeat(missing) + text
        : text + fill.repeat(missing);
    }
    case "truncate_text": {
      if (args.length < 2 || args.length > 3) return PURE_MISSING;
      const chars = [...t(args[0])];
      const limit = Math.trunc(n(args[1]));
      const suffix = args.length > 2 ? t(args[2]) : "…";
      const suffixChars = [...suffix];
      if (chars.length <= limit) return t(args[0]);
      if (limit <= suffixChars.length) {
        return suffixChars.slice(0, limit).join("");
      }
      return chars.slice(0, limit - suffixChars.length).join("") +
        suffix;
    }
    case "parse_number": case "to_number": {
      if (args.length !== 1) return PURE_MISSING;
      if (typeof args[0] === "number") return args[0];
      const v = n(t(args[0]).trim().replaceAll(",", ""));
      if (!Number.isFinite(v)) {
        throw sabaError(
          `${name} の結果が有限の数値ではありません。`);
      }
      return Number.isInteger(v) ? Math.trunc(v) : v;
    }
    case "to_text": case "to_string":
      return args.length === 1 ? toText(args[0]) : PURE_MISSING;
    case "format_number": {
      if (args.length < 1 || args.length > 2) return PURE_MISSING;
      const d = args.length > 1 ? Math.trunc(n(args[1])) : 0;
      // 💡 Pythonの書式と同じ偶数丸めにする
      return new Intl.NumberFormat("en-US", {
        minimumFractionDigits: d, maximumFractionDigits: d,
        roundingMode: "halfEven"}).format(n(args[0]));
    }
    case "replace_dict": case "apply_dictionary": {
      if (args.length !== 2) return PURE_MISSING;
      // 💡 最長一致で置換し、置換結果は再置換しない
      const source = t(args[0]);
      const mapping = args[1] && typeof args[1] === "object" &&
          !Array.isArray(args[1]) ? args[1] : {};
      const entries = Object.entries(mapping)
        .filter(([key]) => key)
        .map(([key, value]) => [key, toText(value)]);
      if (entries.length > 1000) {
        throw sabaError("replace_dict の辞書は1000件までです。");
      }
      entries.sort((a, b) => [...b[0]].length - [...a[0]].length);
      let result = "";
      let index = 0;
      const chars = [...source];
      while (index < chars.length) {
        const rest = chars.slice(index).join("");
        const hit = entries.find(([key]) => rest.startsWith(key));
        if (hit) {
          result += hit[1];
          index += [...hit[0]].length;
        } else {
          result += chars[index];
          index += 1;
        }
      }
      return result;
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
      const v = new Intl.NumberFormat("en-US", {
        minimumFractionDigits: Math.max(d, 0),
        maximumFractionDigits: Math.max(d, 0),
        useGrouping: false, roundingMode: "halfEven",
      }).format(n(args[0]) * 100);
      return `${v}%`;
    }
    case "clamp_number":
      return args.length === 3
        ? Math.min(Math.max(n(args[0]), n(args[1])), n(args[2])) : PURE_MISSING;
    case "min_number":
      return args.length === 2 ? Math.min(n(args[0]), n(args[1])) : PURE_MISSING;
    case "max_number":
      return args.length === 2 ? Math.max(n(args[0]), n(args[1])) : PURE_MISSING;
    case "keys": return args.length === 1 ? Object.keys(rec(args[0])) : PURE_MISSING;
    case "values": case "dict_values":
      return args.length === 1 ? Object.values(rec(args[0])) : PURE_MISSING;
    case "entries": case "dict_entries":
      return args.length === 1
        ? Object.entries(rec(args[0]))
            .map(([key, value]) => ({key, value}))
        : PURE_MISSING;
    case "dict_get": case "get_value":
      return args.length >= 2 && args.length <= 3
        ? (getKey(rec(args[0]), t(args[1])) ??
            (args.length > 2 ? args[2] : null))
        : PURE_MISSING;
    case "dict_set": case "set_value":
      if (args.length !== 3) return PURE_MISSING;
      setKey(rec(args[0]), t(args[1]), args[2]);
      return args[0];
    case "dict_remove": case "remove_key": case "delete_key": {
      if (args.length !== 2) return PURE_MISSING;
      const v = getKey(rec(args[0]), t(args[1]));
      delete args[0][t(args[1])];
      return v;
    }
    case "dict_has": case "has_key":
      return args.length === 2
        ? Object.hasOwn(rec(args[0]), t(args[1])) : PURE_MISSING;
    case "dict_merge": case "merge_records": case "merge":
      return args.length === 2
        ? {...rec(args[0]), ...rec(args[1])} : PURE_MISSING;
    case "dict_from_entries": {
      if (args.length !== 1) return PURE_MISSING;
      const record = {};
      for (const item of args[0]) {
        if (item && typeof item === "object" && "key" in item) {
          setKey(record, toText(item.key), item.value ?? null);
        } else if (Array.isArray(item) && item.length === 2) {
          setKey(record, toText(item[0]), item[1]);
        } else {
          throw sabaError("dict_from_entries には key と value を持つレコードのリストが必要です。");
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
      if (step === 0) throw sabaError("range の刻みは0にできません。");
      const result = [];
      for (let i = start; step > 0 ? i < end : i > end; i += step) {
        result.push(i);
        if (result.length > 10000) throw sabaError("range は10000件までです。");
      }
      return result;
    }
    case "enumerate": {
      if (args.length !== 1) return PURE_MISSING;
      const items = Array.isArray(args[0]) ? args[0]
        : typeof args[0] === "string" ? [...args[0]]
        : Object.keys(rec(args[0]));
      return items.map((value, index) => ({index, value}));
    }
    case "sort_list": case "sorted_list": {
      if (args.length < 1 || args.length > 2) return PURE_MISSING;
      const items = [...seq(args[0])];
      items.sort((a, b) => pyCompare("<", a, b) ? -1
        : pyCompare(">", a, b) ? 1 : 0);
      if (args.length > 1 && pyTruthy(args[1])) items.reverse();
      return items;
    }
    case "reverse_list": case "reversed_list":
      return args.length === 1 ? [...seq(args[0])].reverse() : PURE_MISSING;
    case "unique_list": case "unique": {
      if (args.length !== 1) return PURE_MISSING;
      const result = [];
      for (const item of seq(args[0])) {
        if (!result.some((r) => pyEqual(r, item))) {
          result.push(item);
        }
      }
      return result;
    }
    case "join": {
      if (args.length < 1 || args.length > 2) return PURE_MISSING;
      // 💡 欠けた一覧プロパティ（null）は空として扱う
      if (args[0] !== null && args[0] !== undefined &&
          !Array.isArray(args[0])) {
        throw sabaError("join の引数が正しくありません。");
      }
      return (args[0] ?? []).map((v) => toText(v))
        .join(args.length > 1 ? t(args[1]) : "、");
    }
    case "first": case "last":
      if (args.length !== 1) return PURE_MISSING;
      const items = seq(args[0]);
      return items.length
        ? (name === "first" ? items[0] : items[items.length - 1])
        : null;
    case "sum": {
      if (args.length !== 1) return PURE_MISSING;
      const total = seq(args[0]).reduce(
        (acc, v) => pyBinary("+", acc, v), 0);
      return Number.isInteger(total) ? Math.trunc(total) : total;
    }

    case "random_int": {
      if (args.length !== 2) return PURE_MISSING;
      const low = n(args[0]);
      const high = n(args[1]);
      if (!Number.isInteger(low) || !Number.isInteger(high)) {
        throw sabaError("random_int の引数は整数にしてください。");
      }
      if (low > high) {
        throw sabaError(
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
        throw sabaError(
          "random_number は小さい順に書いてください。");
      }
      return low + nextRandom() * (high - low);
    }
    case "chance": {
      if (args.length !== 1) return PURE_MISSING;
      const probability = n(args[0]);
      if (!(probability >= 0 && probability <= 1)) {
        throw sabaError(
          "chance は0〜1の割合で書いてください" +
          "（例: chance(0.05)）。");
      }
      return nextRandom() < probability;
    }
    case "choice": case "random_choice": {
      if (args.length !== 1) return PURE_MISSING;
      if (!Array.isArray(args[0])) {
        throw sabaError(`${name} の引数はリストにしてください。`);
      }
      if (!args[0].length) {
        throw sabaError(`${name} のリストが空です。`);
      }
      return args[0][Math.floor(nextRandom() * args[0].length)];
    }
    case "shuffle": {
      if (args.length !== 1) return PURE_MISSING;
      if (!Array.isArray(args[0])) {
        throw sabaError("shuffle の引数はリストにしてください。");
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
          ? Math.floor(parseMoment(args[0], defaultZone).getTime() / 1000)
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
      const pattern = t(args[1]);
      if ([...pattern].length > 100) {
        throw sabaError(
          "format_datetime の形式は100文字までです。");
      }
      const allowed = new Set("YymdHMSjUWwAaBbBpPzZ%");
      for (const match of pattern.matchAll(/%(.)/gs)) {
        if (!allowed.has(match[1])) {
          throw sabaError(
            `format_datetime で %${match[1]} は使えません。`);
        }
      }
      const moment = parseMoment(args[0], zone);
      const record = datetimeRecord(moment, zone);
      const pad = (v, w = 2) => String(v).padStart(w, "0");
      const dayOfYear = Math.floor(
        (Date.UTC(record.year, record.month - 1, record.day) -
         Date.UTC(record.year, 0, 0)) / 86400000);
      const weekdaySunday = record.weekday % 7;
      const weekNumber = (firstDay) => {
        // 💡 %Uは日曜始まり、%Wは月曜始まりの週番号
        const jan1 = new Date(Date.UTC(record.year, 0, 1));
        const jan1Weekday = firstDay === 0
          ? jan1.getUTCDay() : (jan1.getUTCDay() + 6) % 7;
        return Math.floor((dayOfYear + jan1Weekday - 1) / 7);
      };
      const monthNames = ["January", "February", "March", "April",
        "May", "June", "July", "August", "September", "October",
        "November", "December"];
      const weekdayNames = ["Monday", "Tuesday", "Wednesday",
        "Thursday", "Friday", "Saturday", "Sunday"];
      const hour12 = record.hour % 12 === 0 ? 12 : record.hour % 12;
      const offset = record.iso.slice(-6);
      const values = {
        Y: String(record.year), y: pad(record.year % 100),
        m: pad(record.month), d: pad(record.day),
        H: pad(record.hour), M: pad(record.minute),
        S: pad(record.second), j: pad(dayOfYear, 3),
        U: pad(weekNumber(0)), W: pad(weekNumber(1)),
        w: String(weekdaySunday),
        A: weekdayNames[record.weekday - 1],
        a: weekdayNames[record.weekday - 1].slice(0, 3),
        B: monthNames[record.month - 1],
        b: monthNames[record.month - 1].slice(0, 3),
        p: record.hour < 12 ? "AM" : "PM",
        P: record.hour < 12 ? "am" : "pm",
        I: pad(hour12),
        z: offset.replace(":", ""), Z: zone, "%": "%",
      };
      return pattern.replace(/%(.)/gs,
        (_, code) => values[code] ?? `%${code}`);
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
      const first = parseMoment(args[0], defaultZone);
      const second = parseMoment(args[1], defaultZone);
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
        ? Math.trunc((parseMoment(args[0], defaultZone) - currentMoment().getTime()) / 1000)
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


// 💡 日時フォーマッタはゾーンごとに使い回す（生成が高価）
const datetimeFormatters = new Map();
function datetimeFormatter(zone) {
  let formatter = datetimeFormatters.get(zone);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat("en-CA", {
      timeZone: zone, year: "numeric", month: "2-digit",
      day: "2-digit", hour: "2-digit", minute: "2-digit",
      second: "2-digit", hourCycle: "h23", weekday: "short",
    });
    datetimeFormatters.set(zone, formatter);
  }
  return formatter;
}

// 💡 日時レコード（Python版と同じ項目）
function datetimeRecord(moment, zone) {
  const parts = {};
  for (const part of datetimeFormatter(zone)
      .formatToParts(moment)) {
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

// 📌 storeの保存先（JSONとSQLite、共有先への振り分け）
// 💡 .db / .sqlite / .sqlite3指定時はPython版と同じ表を使う
function isSqlitePath(path) {
  return /\.(db|sqlite|sqlite3)$/i.test(String(path));
}
function openSqlite(path) {
  let DatabaseSync;
  try {
    ({DatabaseSync} = createRequire(import.meta.url)("node:sqlite"));
  } catch {
    throw sabaError(
      "SQLite storeには node:sqlite が使えるNode.jsが" +
      "必要です。Node.jsを更新するか、JSONの保存先を" +
      "指定してください。", 1);
  }
  try {
    mkdirSync(dirname(resolve(path)), {recursive: true});
    const db = new DatabaseSync(path);
    db.exec("PRAGMA journal_mode=WAL");
    db.exec("PRAGMA busy_timeout=5000");
    // 💡 Python版SqliteStoreと同じ表・索引を用意する
    db.exec(
      "CREATE TABLE IF NOT EXISTS sabalang_store (" +
      "scope TEXT NOT NULL, scope_id TEXT NOT NULL, " +
      "field TEXT NOT NULL, value TEXT NOT NULL, " +
      "updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, " +
      "PRIMARY KEY (scope, scope_id, field))");
    db.exec(
      "CREATE TABLE IF NOT EXISTS sabalang_history (" +
      "id INTEGER PRIMARY KEY AUTOINCREMENT, " +
      "name TEXT NOT NULL, guild_id TEXT NOT NULL, " +
      "member_id TEXT NOT NULL, data TEXT NOT NULL, " +
      "created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)");
    db.exec(
      "CREATE TABLE IF NOT EXISTS sabalang_reminders (" +
      "id INTEGER PRIMARY KEY AUTOINCREMENT, " +
      "name TEXT NOT NULL, due_at REAL NOT NULL, " +
      "guild_id TEXT NOT NULL DEFAULT '', " +
      "channel_id TEXT NOT NULL DEFAULT '', " +
      "member_id TEXT NOT NULL DEFAULT '', " +
      "guild_name TEXT NOT NULL DEFAULT '', " +
      "channel_name TEXT NOT NULL DEFAULT '', " +
      "member_name TEXT NOT NULL DEFAULT '', " +
      "payload TEXT NOT NULL DEFAULT '{}', " +
      "status TEXT NOT NULL DEFAULT 'pending', " +
      "created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)");
    db.exec(
      "CREATE TABLE IF NOT EXISTS sabalang_shared_schema (" +
      "scope TEXT NOT NULL, field TEXT NOT NULL, " +
      "type_name TEXT NOT NULL, default_value TEXT NOT NULL, " +
      "PRIMARY KEY (scope, field))");
    db.exec(
      "CREATE INDEX IF NOT EXISTS sabalang_history_lookup " +
      "ON sabalang_history (name, guild_id, member_id, id)");
    db.exec(
      "CREATE INDEX IF NOT EXISTS sabalang_reminders_due " +
      "ON sabalang_reminders (status, due_at, id)");
    for (const suffix of ["", "-wal", "-shm"]) {
      try {
        chmodSync(path + suffix, 0o600);
      } catch {
        // 💡 権限を絞れない環境ではそのまま進める
      }
    }
    return db;
  } catch (error) {
    if (error.saba) throw error;
    throw sabaError(
      `store の保存先 ${path} を開けませんでした。` +
      "書き込める場所を指定してください。", 1);
  }
}
function sqliteEntries(db, scope, field) {
  const rows = db.prepare(
    "SELECT scope_id, value FROM sabalang_store " +
    "WHERE scope=? AND field=?").all(scope, field);
  return rows.map((row) => {
    try {
      return [row.scope_id, JSON.parse(row.value)];
    } catch {
      throw sabaError(
        `store の保存内容が壊れています。（${scope}.${field}）`, 1);
    }
  });
}
function sqliteSet(db, scope, scopeId, field, value) {
  db.prepare(
    "INSERT INTO sabalang_store (scope, scope_id, field, value) " +
    "VALUES (?, ?, ?, ?) " +
    "ON CONFLICT(scope, scope_id, field) " +
    "DO UPDATE SET value=excluded.value, " +
    "updated_at=CURRENT_TIMESTAMP")
    .run(scope, scopeId, field, JSON.stringify(value ?? null));
}
function loadJsonStore(path) {
  if (!path || !existsSync(path)) return {};
  let loaded;
  try {
    loaded = JSON.parse(readFileSync(path, "utf-8"));
  } catch {
    throw sabaError(
      "storeの保存ファイルを読めません。" +
      "壊れている場合は退避してから再実行してください。", 1);
  }
  return loaded && typeof loaded === "object" &&
    !Array.isArray(loaded) ? loaded : {};
}
function saveJsonStore(path, data) {
  mkdirSync(dirname(resolve(path)), {recursive: true});
  const tmp = `${path}.tmp`;
  writeFileSync(tmp, JSON.stringify(data), "utf-8");
  renameSync(tmp, path);
}

export class IrVm {
  // 💡 第2引数は保存先パスか、ホスト向け設定レコード
  constructor(ir, options = null) {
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
    // 💡 ホスト向け設定。プログラムからは場所も値も見えない
    const opts = typeof options === "string" || options === null
      ? {storePath: options} : options;
    this.storePath = opts.storePath ?? null;
    this.sharedStorePath = opts.sharedStorePath ?? null;
    this.host = opts.host ?? null;
    this.baseDir = opts.baseDir ?? null;
    // 💡 dry-runの既定は空。実環境はホストが明示した場合だけ読む
    this.environ = {...(opts.environ ?? {})};
    this.hostCounter = 0;
    this.messageCounter = 0;
    // 💡 音声状態はサーバーごとに保持し、voice.* へ反映する
    this.voiceStatuses = new Map();
    this.voiceQueues = new Map();
    // 💡 storeビューは使い回す（毎イベントの再生成を避ける）
    this.storeViews = new Map();
    this.lastMessage = null;
    // 💡 storeは実行系が保持する。保存先はホスト指定時のみ
    this.storeData = this.storePath &&
        isSqlitePath(this.storePath)
      ? this.loadSqlite(this.storePath)
      : loadJsonStore(this.storePath);
    // 💡 履歴と未実行リマインダーもホスト指定ファイルへ残す
    if (!this.storeData.__histories__ ||
        typeof this.storeData.__histories__ !== "object") {
      this.storeData.__histories__ = {};
    }
    this.histories = this.storeData.__histories__;
    if (!Array.isArray(this.storeData.__reminders__)) {
      this.storeData.__reminders__ = [];
    }
    this.pendingReminders = this.storeData.__reminders__;
    this.sharedData = this.sharedStorePath &&
        isSqlitePath(this.sharedStorePath)
      ? this.loadSqlite(this.sharedStorePath)
      : loadJsonStore(this.sharedStorePath);
  }

  // 💡 Python版storeと同じ sabalang_store 表を読む
  loadSqlite(path) {
    const db = openSqlite(path);
    try {
      const data = {};
      // 💡 宣言済み項目と内部領域だけを読み、他Botの項目は壊さない
      for (const decl of this.ir.stores ?? []) {
        for (const field of decl.fields ?? []) {
          for (const [scopeId, value] of
              sqliteEntries(db, decl.scope, field.name)) {
            const key = decl.scope === "global" ? "global"
              : `${decl.scope}:${scopeId}`;
            (data[key] ??= {})[field.name] = value;
          }
        }
      }
      for (const name of this.ir.bot?.env_override ?? []) {
        const rows = sqliteEntries(db, "env_override", "state")
          .filter(([scopeId]) => scopeId === name);
        const state = normalizeEnvOverride(
          rows.length ? rows[0][1] : null);
        if (state === null) {
          throw sabaError(
            `環境変数 ${name} の上書き状態が壊れています。`, 1);
        }
        (data.__env_override__ ??= {})[name] = state;
      }
      return data;
    } finally {
      db.close();
    }
  }

  // 💡 Python版storeと同じ表へ書き戻す（共有項目は共有先へ）
  saveSqlite(path, data, shared) {
    const db = openSqlite(path);
    try {
      db.exec("BEGIN IMMEDIATE");
      try {
        for (const decl of this.ir.stores ?? []) {
          for (const field of decl.fields ?? []) {
            if (Boolean(field.shared) !== shared) continue;
            const prefix = `${decl.scope}:`;
            for (const [key, bucket] of Object.entries(data)) {
              if (!bucket || typeof bucket !== "object" ||
                  Array.isArray(bucket)) continue;
              let scopeId;
              if (decl.scope === "global") {
                if (key !== "global") continue;
                scopeId = "global";
              } else if (key.startsWith(prefix)) {
                scopeId = key.slice(prefix.length);
              } else continue;
              if (field.name in bucket) {
                sqliteSet(db, decl.scope, scopeId, field.name,
                  bucket[field.name]);
              }
            }
          }
        }
        if (shared) {
          for (const [name, state] of Object.entries(
              data.__env_override__ ?? {})) {
            const normalized = normalizeEnvOverride(state);
            if (normalized === null) {
              throw sabaError(
                `環境変数 ${name} の上書き状態が壊れています。`, 1);
            }
            sqliteSet(db, "env_override", name, "state", normalized);
          }
        }
        db.exec("COMMIT");
      } catch (error) {
        try {
          db.exec("ROLLBACK");
        } catch {
          // 💡 取引が既に終わっている場合はそのまま伝える
        }
        throw error;
      }
    } finally {
      db.close();
    }
  }

  storeFor(scopeName, context, memberId = null, guildId = null) {
    const decl = (this.ir.stores ?? [])
      .find((st) => st.scope === scopeName);
    if (!decl) {
      throw sabaError(
        `${scopeName} のstoreが宣言されていません。` +
        `store ${scopeName} { ... } を追加してください。`, 1);
    }
    const guild = context.guild && typeof context.guild === "object"
      ? context.guild : {};
    const member = (context.member &&
        typeof context.member === "object" ? context.member : null) ??
      (context.author && typeof context.author === "object"
        ? context.author : {});
    const gid = guildId ?? guild.id ?? "dry-run-guild";
    const mid = memberId ?? member.id ?? "dry-run-member";
    const key = scopeName === "global" ? "global"
      : scopeName === "guild" ? `guild:${gid}`
      : `member:${gid}:${mid}`;
    // 💡 shared項目は共有先、他はBot専用先へ振り分ける。
    // 💡 実接続で共有先が無い場合は黙って分断せず止める
    if ((decl.fields ?? []).some((f) => f.shared) &&
        !this.sharedStorePath && this.host !== null) {
      throw sabaError(
        "共有storeの保存先が指定されていません。" +
        "SABA_SHARED_STORE_PATH で、共有するBot全員に" +
        "同じSQLiteファイルを指定してください。", 1);
    }
    const viewKey = `${scopeName}:${key}`;
    const cached = this.storeViews.get(viewKey);
    if (cached) return cached;
    // 💡 項目ごとに振り分けるビュー（代入は実体へ書き戻す）
    const bucket = {};
    for (const f of decl.fields ?? []) {
      const data = f.shared ? this.sharedData : this.storeData;
      const target = data[key] ??= {};
      if (!(f.name in target)) {
        target[f.name] = f.has_default
          ? structuredClone(f.default ?? null) : null;
      }
      Object.defineProperty(bucket, f.name, {
        enumerable: true,
        configurable: true,
        get: () => target[f.name],
        set: (value) => {
          target[f.name] = value;
        },
      });
    }
    this.storeViews.set(viewKey, bucket);
    return bucket;
  }

  // 💡 サーバーごとの音声状態（voice.connected 等の実体）
  voiceStatusFor(guildId, provided = null) {
    let status = this.voiceStatuses.get(guildId);
    if (status) return status;
    if (provided && typeof provided === "object" &&
        "connected" in provided) {
      // 💡 ホストが渡した実状態の写しを初期値として採用する
      status = initialVoiceStatus();
      for (const key of Object.keys(status)) {
        if (key in provided) status[key] = provided[key];
      }
      this.voiceQueues.set(guildId,
        Array.from({length: Number(status.queue_count) || 0},
          () => ""));
    } else {
      status = initialVoiceStatus();
      this.voiceQueues.set(guildId, []);
    }
    this.voiceStatuses.set(guildId, status);
    return status;
  }

  // 💡 サイドカー応答のstatusで写しを更新する
  updateVoiceStatus(guildId, provided) {
    if (!provided || typeof provided !== "object") return;
    const status = this.voiceStatusFor(guildId);
    for (const key of Object.keys(initialVoiceStatus())) {
      if (key in provided) status[key] = provided[key];
    }
    const queue = this.voiceQueues.get(guildId) ?? [];
    const wanted = Number(status.queue_count) || 0;
    while (queue.length > wanted) queue.pop();
    while (queue.length < wanted) queue.push("");
    this.voiceQueues.set(guildId, queue);
  }

  scope(context) {
    const scope = { ...context, __context__: context };
    for (const st of this.ir.stores ?? []) {
      scope[`${st.scope}_store`] = this.storeFor(st.scope, context);
    }
    const guild = context.guild;
    const guildId = guild && typeof guild === "object"
      ? toText(guild.id ?? "") : "";
    scope.voice = this.voiceStatusFor(guildId, context.voice);
    return scope;
  }

  saveStore() {
    if (this.sharedStorePath) {
      if (isSqlitePath(this.sharedStorePath)) {
        this.saveSqlite(this.sharedStorePath, this.sharedData, true);
      } else {
        saveJsonStore(this.sharedStorePath, this.sharedData);
      }
    }
    if (!this.storePath) return;
    if (isSqlitePath(this.storePath)) {
      this.saveSqlite(this.storePath, this.storeData, false);
    } else {
      saveJsonStore(this.storePath, this.storeData);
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
    for (const opt of cmd.options ?? []) {
      if (opt.name in options) scope[opt.name] = options[opt.name];
      else if (opt.has_default) scope[opt.name] = opt.default;
      // 💡 任意オプションはnullとして参照できる（Python版と同じ）
      else scope[opt.name] = null;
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

  // 💡 layout内のボタンをPython参照実装と同じ形にする
  layoutButton(button, scope, allow) {
    return {
      kind: "button", id: button.id,
      label: neutralizeMentions(
        toText(this.expr(button.label, scope)), allow),
      style: button.style ?? "primary",
      url: button.url ? this.expr(button.url, scope) : null,
      emoji: button.emoji ? this.expr(button.emoji, scope) : null,
      disabled: Boolean(button.disabled),
      persistent: Boolean(button.persistent),
    };
  }

  // 💡 layout内の選択メニューをPython参照実装と同じ形にする
  layoutSelect(sel, scope, allow) {
    const options = (sel.options ?? []).map((o) => ({
      value: toText(this.expr(o.value, scope)),
      label: neutralizeMentions(
        toText(this.expr(o.label, scope)), allow),
      description: o.description ? neutralizeMentions(
        toText(this.expr(o.description, scope)), allow) : null,
      emoji: o.emoji ? this.expr(o.emoji, scope) : null,
      default: Boolean(o.default),
    }));
    let defaultValues = [];
    if (sel.default) {
      const raw = this.expr(sel.default, scope);
      defaultValues = Array.isArray(raw) ? [...raw] : [raw];
      if ((sel.kind ?? "string") === "string") {
        defaultValues = defaultValues.map(toText);
        for (const option of options) {
          option.default = defaultValues.includes(option.value);
        }
      }
    }
    return {
      kind: "select",
      select_kind: sel.kind ?? "string",
      id: sel.id,
      placeholder: sel.placeholder ? neutralizeMentions(
        toText(this.expr(sel.placeholder, scope)), allow) : null,
      options,
      channel_types: sel.channel_types ?? [],
      default_values: defaultValues,
      min_values: sel.min_values ?? 1,
      max_values: sel.max_values ?? 1,
      disabled: Boolean(sel.disabled),
      persistent: Boolean(sel.persistent),
    };
  }

  // 💡 Components V2レイアウトをPython参照実装と同じ形で評価する
  layoutEval(layout, scope, allow) {
    if (!layout) return null;
    let count = 0;
    let textTotal = 0;
    const option = (item, key) => {
      const raw = item.options?.[key];
      return raw ? this.expr(raw, scope) : null;
    };
    const checkUrl = (url, line, what) => {
      if (!(/^(https?:\/\/|attachment:\/\/)/.test(url)) ||
          [...url].length > 2048) {
        throw sabaError(
          `${what} は https:// か http:// で始まるURLに` +
          "してください。", line);
      }
    };
    const walk = (item) => {
      count += 1;
      const kind = item.kind;
      const line = item.line ?? 1;
      if (kind === "container") {
        let color = null;
        const rawColor = option(item, "color");
        if (rawColor !== null && rawColor !== undefined) {
          const text = toText(rawColor);
          if (!/^#[0-9A-Fa-f]{6}$/.test(text)) {
            throw sabaError(
              "color は #RRGGBB の形で書いてください。", line);
          }
          color = Number.parseInt(text.slice(1), 16);
        }
        return {kind: "container", color,
          spoiler: Boolean(option(item, "spoiler")),
          children: (item.children ?? []).map(walk)};
      }
      if (kind === "text") {
        const text = neutralizeMentions(
          toText(this.expr(item.value, scope)), allow);
        textTotal += [...text].length;
        if (!text) {
          throw sabaError("layout の text が空です。", line);
        }
        return {kind: "text", content: text};
      }
      if (kind === "separator") {
        const visible = option(item, "visible");
        return {kind: "separator",
          visible: visible === null || visible === undefined
            ? true : Boolean(visible),
          spacing: option(item, "spacing") || "small"};
      }
      if (kind === "section") {
        const children = (item.children ?? []).map(walk);
        const accessory = item.accessory ?? {};
        let accessoryData;
        if (accessory.button) {
          count += 1;
          accessoryData = this.layoutButton(
            accessory.button, scope, allow);
        } else if (accessory.item) {
          accessoryData = walk(accessory.item);
        } else {
          throw sabaError(
            "section のアクセサリがありません。", line);
        }
        return {kind: "section", children,
          accessory: accessoryData};
      }
      if (kind === "thumbnail" || kind === "image") {
        const what = kind === "thumbnail"
          ? "thumbnail" : "gallery の image";
        const url = toText(this.expr(item.value, scope));
        checkUrl(url, line, what);
        let description = null;
        const rawDescription = option(item, "description");
        if (rawDescription !== null &&
            rawDescription !== undefined) {
          description = neutralizeMentions(
            toText(rawDescription), allow);
          if ([...description].length > 1024) {
            throw sabaError(
              `${kind} の description は1024文字以内に` +
              "してください。", line);
          }
        }
        return {kind, url, description,
          spoiler: Boolean(option(item, "spoiler"))};
      }
      if (kind === "gallery") {
        return {kind: "gallery",
          children: (item.children ?? []).map(walk)};
      }
      if (kind === "action_row") {
        const buttons = (item.buttons ?? []).map((button) => {
          count += 1;
          return this.layoutButton(button, scope, allow);
        });
        const selects = (item.selects ?? []).map((sel) => {
          count += 1;
          return this.layoutSelect(sel, scope, allow);
        });
        return {kind: "action_row", buttons, selects};
      }
      throw sabaError("知らない layout 部品です。", line);
    };
    const items = (layout.items ?? []).map(walk);
    if (count > 40) {
      throw sabaError(
        "layout の部品は合計40件までです。", layout.line ?? 1);
    }
    if (textTotal > 4000) {
      throw sabaError(
        "layout の text は合計4000文字以内にしてください。",
        layout.line ?? 1);
    }
    return {kind: "layout", items};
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
      // 💡 layoutが無いときはキー自体を出さない
      ...(payload.layout
        ? {layout: this.layoutEval(payload.layout, scope, allow)}
        : {}),
      timeout: payload.timeout ?? null,
      owner_only: Boolean(payload.owner_only),
      silent: Boolean(payload.silent),
      allow_mentions: allow,
      allow_targets: (payload.allow_targets ?? [])
        .map((t) => this.expr(t, scope)),
      // 💡 添付はホスト境界の記述子だけを載せる
      attachments: (payload.attachments ?? [])
        .map((a) => hostSummary(this.expr(a, scope))),
      clear_attachments: Boolean(payload.clear_attachments),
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
      if (payload.layout) action.layout = payload.layout;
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

  // 💡 ブロックスコープ（Python参照実装と同じ）。
  // 💡 ブロック内でletし直した既存の名前は外側の値へ戻し、
  // 💡 初めてletした名前は外でも使える。代入はそのまま残る
  execBlock(body, scope) {
    const names = new Set();
    const stack = [...(body ?? [])];
    while (stack.length) {
      const stmt = stack.pop();
      if (!stmt || typeof stmt !== "object") continue;
      if (stmt.op === "let") names.add(stmt.name);
      for (const attr of ["then", "else", "body",
                          "catch_body", "finally_body"]) {
        if (Array.isArray(stmt[attr])) stack.push(...stmt[attr]);
      }
    }
    const shadowed = new Map();
    for (const name of names) {
      if (Object.hasOwn(scope, name)) {
        shadowed.set(name, scope[name]);
      }
    }
    try {
      for (const stmt of body ?? []) this.stmt(stmt, scope);
    } finally {
      for (const [name, value] of shadowed) {
        setKey(scope, name, value);
      }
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
        this.lastMessage = this.messageRecord(action);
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
        const branch = pyTruthy(this.expr(stmt.condition, scope))
          ? stmt.then : stmt.else;
        this.execBlock(branch, scope);
        break;
      }
      case "let":
        setKey(scope, stmt.name, this.expr(stmt.value, scope));
        break;
      case "assign":
        setKey(scope, stmt.name, this.applyAssign(
          getKey(scope, stmt.name),
          this.expr(stmt.value, scope), stmt.assign_op ?? "="));
        break;
      case "assign_property": {
        const target = this.expr(stmt.target, scope);
        if (!target || typeof target !== "object" ||
            Array.isArray(target) ||
            ["__proto__", "constructor", "prototype"]
              .includes(stmt.name)) {
          throw sabaError("保存先が見つかりません。" +
            "storeの項目へ代入してください。", stmt.line ?? 1);
        }
        setKey(target, stmt.name, this.applyAssign(
          getKey(target, stmt.name),
          this.expr(stmt.value, scope), stmt.assign_op ?? "="));
        break;
      }
      case "reset": {
        const target = this.expr(stmt.target.target, scope);
        let fallback = null;
        for (const st of this.ir.stores ?? []) {
          for (const f of st.fields) {
            if (f.name === stmt.target.name && f.has_default) {
              fallback = structuredClone(f.default ?? null);
            }
          }
        }
        if (target && typeof target === "object" &&
            !Array.isArray(target)) {
          setKey(target, stmt.target.name, fallback);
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
        action.channel = channel && typeof channel === "object" &&
            !Array.isArray(channel)
          ? (channel.id ?? channel.name) : toText(channel);
        this.actions.push(action);
        this.lastMessage = this.messageRecord(action);
        break;
      }
      case "update":
      case "followup": {
        const action = this.messageAction(stmt.op, stmt, scope);
        action.ephemeral = Boolean(stmt.ephemeral);
        this.actions.push(action);
        this.lastMessage = this.messageRecord(action);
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
        throw new ThrowValue(
          this.expr(stmt.value, scope), stmt.line ?? null);
      case "try":
        try {
          this.execBlock(stmt.body, scope);
        } catch (e) {
          if (e instanceof Stop || e instanceof ReturnValue ||
              e instanceof Break || e instanceof Continue ||
              !stmt.has_catch) throw e;
          if (stmt.catch_name) {
            setKey(scope, stmt.catch_name,
              catchRecord(e, stmt.line ?? null));
          }
          this.execBlock(stmt.catch_body, scope);
        } finally {
          this.execBlock(stmt.finally_body ?? [], scope);
        }
        break;
      case "stop": throw new Stop();
      case "return":
        throw new ReturnValue(
          stmt.value ? this.expr(stmt.value, scope) : null);
      case "for": {
        const iterable = this.expr(stmt.iterable, scope);
        const isDict = iterable && typeof iterable === "object" &&
          !Array.isArray(iterable);
        const entries = Array.isArray(iterable) ? iterable
          : typeof iterable === "string" ? [...iterable]
          : isDict ? Object.entries(iterable)
          : (() => {
              throw new Error(
                `'${pyType(iterable)}' object is not iterable`);
            })();
        const hadPrevious = Object.hasOwn(scope, stmt.name);
        const previous = scope[stmt.name];
        const hadPreviousValue = stmt.value_name
          ? Object.hasOwn(scope, stmt.value_name) : false;
        const previousValue = stmt.value_name
          ? scope[stmt.value_name] : undefined;
        try {
          for (const item of entries) {
            if (isDict) {
              setKey(scope, stmt.name, item[0]);
              if (stmt.value_name) {
                setKey(scope, stmt.value_name, item[1]);
              }
            } else {
              setKey(scope, stmt.name, item);
            }
            // 💡 空の本体でも命令数上限で止まるように数える
            if ((stmt.body ?? []).length === 0) {
              this.countStep(stmt.line);
            }
            try {
              this.execBlock(stmt.body, scope);
            } catch (e) {
              if (e instanceof Break) break;
              if (!(e instanceof Continue)) throw e;
            }
          }
        } finally {
          if (hadPrevious) setKey(scope, stmt.name, previous);
          else delete scope[stmt.name];
          if (stmt.value_name) {
            if (hadPreviousValue) {
              setKey(scope, stmt.value_name, previousValue);
            } else {
              delete scope[stmt.value_name];
            }
          }
        }
        break;
      }
      case "while":
        while (pyTruthy(this.expr(stmt.condition, scope))) {
          if ((stmt.body ?? []).length === 0) {
            this.countStep(stmt.line);
          }
          try {
            this.execBlock(stmt.body, scope);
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
          throw sabaError("代入先が見つかりません。" +
            "レコードかリストへ代入してください。", stmt.line ?? 1);
        }
        const value = this.expr(stmt.value, scope);
        if (Array.isArray(target)) {
          const at = typeof index === "number" && index < 0
            ? target.length + index : index;
          const current = Number.isInteger(at) &&
              at >= 0 && at < target.length ? target[at] : null;
          const next = this.applyAssign(
            current, value, stmt.assign_op ?? "=");
          if (!Number.isInteger(at) || at < 0 ||
              at >= target.length) {
            throw new Error("list assignment index out of range");
          }
          target[at] = next;
        } else if (["__proto__", "constructor", "prototype"]
            .includes(String(index))) {
          throw sabaError("代入先が見つかりません。" +
            "レコードかリストへ代入してください。", stmt.line ?? 1);
        } else {
          setKey(target, String(index), this.applyAssign(
            getKey(target, String(index)), value,
            stmt.assign_op ?? "="));
        }
        break;
      }
      case "edit_message": {
        const target = this.expr(stmt.target, scope);
        const action = this.messageAction("edit_message", stmt, scope);
        action.target = target && typeof target === "object" &&
            !Array.isArray(target)
          ? (target.id ?? target.name) : toText(target);
        this.actions.push(action);
        break;
      }
      case "typing": {
        const channel = stmt.channel
          ? this.expr(stmt.channel, scope) : null;
        this.actions.push({
          kind: "typing",
          channel: channel && typeof channel === "object" &&
              !Array.isArray(channel)
            ? (channel.id ?? channel.name)
            : channel !== null ? toText(channel) : null,
        });
        break;
      }
      case "action":
        this.runAction(stmt, scope);
        break;
      case "expr":
        this.expr(stmt.value, scope);
        break;
      default:
        throw new Error(
          `中間表現の命令に対応していません: ${stmt.op}` +
          `（${stmt.line ?? 1}行目）`);
    }
  }

  // 💡 命令数上限。空ループの周回も数えて止める
  countStep(line) {
    this.steps += 1;
    if (this.steps > MAX_STEPS) {
      throw sabaError(
        `実行が長すぎるため止めました（命令数上限 ${MAX_STEPS}）。` +
        "ループの条件を確認してください。", line ?? 1);
    }
  }

  applyAssign(current, value, op) {
    if (op === "=") return value;
    const base = current ?? 0;
    if (op === "+=") return pyBinary("+", base, value);
    if (op === "-=") return pyBinary("-", base, value);
    if (op === "*=") return pyBinary("*", base, value);
    if (op === "/=") return pyBinary("/", base, value);
    throw sabaError(`代入演算子に対応していません: ${op}`, 1);
  }

  // 💡 send等の戻り値（決定的なメッセージ記録）
  messageRecord(action) {
    this.messageCounter += 1;
    return {
      id: `dry-run-message-${this.messageCounter}`,
      content: action.text ?? "",
      channel_id: action.channel ?? null,
      embeds: action.embeds ?? [],
      attachments: action.payload?.attachments ?? [],
    };
  }

  // 💡 ロール保持判定（文脈のroles/role_idsを実判定する）
  hasRole(target, args, name = "has_role") {
    if (!target || typeof target !== "object" ||
        Array.isArray(target)) return false;
    const held = new Set();
    for (const role of Array.isArray(target.roles)
        ? target.roles : []) {
      held.add(toText(role && typeof role === "object" &&
        !Array.isArray(role) ? role.id : role));
    }
    for (const role of Array.isArray(target.role_ids)
        ? target.role_ids : []) held.add(toText(role));
    const wanted = args.map((a) => toText(
      a && typeof a === "object" && !Array.isArray(a) ? a.id : a));
    return name === "has_all_roles"
      ? wanted.every((w) => held.has(w))
      : wanted.some((w) => held.has(w));
  }

  // 💡 権限判定（administratorは全権限として扱う）
  hasPermission(target, args, name = "has_permission") {
    if (!target || typeof target !== "object" ||
        Array.isArray(target)) return false;
    const held = new Set(
      (Array.isArray(target.permissions) ? target.permissions : [])
        .map(toText));
    if (held.has("administrator")) return true;
    const wanted = args.map(toText);
    return name === "has_all_permissions"
      ? wanted.every((w) => held.has(w))
      : wanted.some((w) => held.has(w));
  }

  // 💡 Discord操作文。実接続はホスト、dry-runはaction記録
  runAction(stmt, scope) {
    const name = stmt.name;
    const line = stmt.line ?? 1;
    if (name === "leave_guild" && !this.ir.bot?.guild_leave) {
      throw sabaError(
        "leave_guild には bot 宣言の guild_leave enabled " +
        "が必要です。", line);
    }
    const args = (stmt.args ?? [])
      .map((a) => this.expr(a, scope));
    const options = Object.fromEntries(
      Object.entries(stmt.options ?? {})
        .map(([k, v]) => [k, this.expr(v, scope)]));
    if (isVoiceAction(name)) {
      this.runVoiceAction(name, args, options, scope, line);
      return;
    }
    const payload = stmt.payload
      ? this.payload(stmt.payload, scope) : null;
    if (this.host !== null) {
      const context = scope.__context__ ?? {};
      this.host(`action:${name}`, args, {
        options, payload,
        // 💡 実接続の委譲先判定用。dry-run記録には載せない
        context: {
          guild_id: channelIdOf(context.guild),
          channel_id: channelIdOf(context.channel),
        },
      }, line);
      return;
    }
    this.actions.push({
      kind: "action", name,
      args: hostSummary(args),
      options: hostSummary(options),
    });
  }

  // 💡 音声操作文。正規形へそろえ、実接続はホスト経由で
  // 💡 音声サイドカーへ委譲し、dry-runはアクション記録だけにする
  runVoiceAction(name, args, options, scope, line) {
    const context = scope.__context__ ?? {};
    const guild = scope.guild ?? context.guild;
    const guildId = guild && typeof guild === "object"
      ? toText(guild.id ?? "") : "";
    const status = this.voiceStatusFor(guildId, context.voice);
    const queue = this.voiceQueues.get(guildId) ?? [];
    this.voiceQueues.set(guildId, queue);
    const actions = normalizeVoiceAction(
      name, guildId, args, options, {
        bot: this.ir.bot ?? {}, environ: this.environ,
        noticeChannel: scope.channel ?? context.channel ?? null,
        queueCount: queue.length, line,
      });
    for (const action of actions) {
      if (action.kind === "send") {
        // 💡 録音告知は通常送信。メンションは無効化済み
        if (this.host !== null) {
          this.host("action:send", [action.text], {
            options: {}, payload: null,
            channel_id: action.channel,
            context: {guild_id: guildId,
              channel_id: action.channel},
          }, line);
        } else {
          this.actions.push(action);
        }
        continue;
      }
      const publicAction = {...action};
      delete publicAction._channel;
      if (this.host !== null) {
        // 💡 ホストは正規アクションをそのままサイドカーへ送る
        this.host("voice_action", [publicAction], {}, line);
      } else {
        this.actions.push(publicAction);
      }
      applyVoiceAction(status, queue, action);
    }
  }

  expr(expr, scope) {
    switch (expr.kind) {
      case "message_effect":
        this.stmt(expr.stmt, scope);
        return this.lastMessage;
      case "literal": return expr.value;
      case "template":
        return expr.parts.map((p) =>
          typeof p === "string" ? p : toText(this.expr(p, scope))
        ).join("");
      case "var":
        if (!Object.hasOwn(scope, expr.name)) {
          throw sabaError(`知らない名前です: ${expr.name}。` +
            suggestion(expr.name, Object.keys(scope)
              .filter((k) => !k.startsWith("__"))),
            expr.line ?? 1);
        }
        return scope[expr.name];
      case "record":
        return Object.fromEntries(expr.items.map(
          ([k, v]) => [k, this.expr(v, scope)]));
      case "method": {
        const target = this.expr(expr.target, scope);
        const args = expr.args.map((a) => this.expr(a, scope));
        if (["has_role", "has_any_role", "has_all_roles"]
            .includes(expr.name)) {
          return this.hasRole(target, args, expr.name);
        }
        if (["has_permission", "has_any_permission",
             "has_all_permissions"].includes(expr.name)) {
          return this.hasPermission(target, args, expr.name);
        }
        // 💡 ホストが明示的に渡した自前の関数だけ呼ぶ。
        // guild.channel("名前")等はdry-runでは名前を保持する
        if (target && typeof target === "object" &&
            !Array.isArray(target) &&
            Object.hasOwn(target, expr.name) &&
            typeof target[expr.name] === "function") {
          return target[expr.name](...args);
        }
        const label = args.length ? toText(args[0]) : expr.name;
        return { id: label, name: label, kind: expr.name };
      }
      case "property": {
        const target = this.expr(expr.target, scope);
        if (target && typeof target === "object" &&
            !Array.isArray(target)) {
          // 💡 実フィールド（voice.queue_count・attachment.size等）を
          // 優先し、無いときだけ要素数や *_count を件数として補う
          if (Object.hasOwn(target, expr.name)) {
            return getKey(target, expr.name);
          }
          if (["length", "count", "size"].includes(expr.name)) {
            return Object.keys(target).length;
          }
          if (expr.name.endsWith("_count")) {
            const rows = getKey(
              target, `${expr.name.slice(0, -6)}s`);
            return Array.isArray(rows) ? rows.length : 0;
          }
          return getKey(target, expr.name);
        }
        if (["length", "count", "size"].includes(expr.name) &&
            (typeof target === "string" || Array.isArray(target))) {
          return typeof target === "string"
            ? [...target].length
            : target.length;
        }
        return null;
      }
      case "unary": {
        const value = this.expr(expr.operand, scope);
        if (expr.op === "not") return !pyTruthy(value);
        if (expr.op === "exists") {
          return value !== null && value !== undefined;
        }
        if (!isNumberLike(value)) {
          throw new Error(
            `bad operand type for unary -: '${pyType(value)}'`);
        }
        return -numValue(value);
      }
      case "binary": return this.binary(expr, scope);
      case "list":
        return expr.items.map((i) => this.expr(i, scope));
      case "index": {
        const target = this.expr(expr.target, scope);
        const index = this.expr(expr.index, scope);
        // 💡 添字エラーは本体と同じ文面で、行番号は別に保持する
        const failIndex = (message) => {
          const error = new Error(message);
          error.line = expr.line ?? null;
          throw error;
        };
        if (target && typeof target === "object" &&
            !Array.isArray(target)) {
          if (typeof index !== "string") {
            failIndex("レコードのキーは文字列にしてください。");
          }
          if (!Object.hasOwn(target, index)) {
            failIndex(`レコードにキー ${index} がありません。`);
          }
          return getKey(target, index);
        }
        if (Array.isArray(target) || typeof target === "string") {
          if (typeof index !== "number" ||
              !Number.isInteger(index)) {
            failIndex("添字は整数にしてください。");
          }
          // 💡 文字列はコードポイント単位で数える
          const items = Array.isArray(target)
            ? target : [...target];
          const at = index < 0 ? items.length + index : index;
          if (at < 0 || at >= items.length) {
            failIndex(
              `添字 ${index} は範囲外です（${items.length}件）。`);
          }
          return items[at];
        }
        failIndex("添字を使えるのはリスト・文字列・レコードです。");
        break;
      }
      case "call": return this.call(expr, scope);
      default:
        throw sabaError(
          `中間表現の式に対応していません: ${expr.kind}`,
          expr.line ?? 1);
    }
  }

  binary(expr, scope) {
    if (expr.op === "and") {
      return pyTruthy(this.expr(expr.left, scope)) &&
        pyTruthy(this.expr(expr.right, scope));
    }
    if (expr.op === "or") {
      return pyTruthy(this.expr(expr.left, scope)) ||
        pyTruthy(this.expr(expr.right, scope));
    }
    const left = this.expr(expr.left, scope);
    const right = this.expr(expr.right, scope);
    switch (expr.op) {
      case "==": return pyEqual(left, right);
      case "!=": return !pyEqual(left, right);
      case "<": case "<=": case ">": case ">=":
        return pyCompare(expr.op, left, right);
      case "+": case "-": case "*": case "/": case "%":
        return pyBinary(expr.op, left, right);
      case "contains": return this.contains(left, right);
      case "in": return this.contains(right, left);
      default:
        throw sabaError(
          `中間表現の演算子に対応していません: ${expr.op}`,
          expr.line ?? 1);
    }
  }

  // 💡 contains / in（文字列・リスト・レコードで意味が変わる）
  contains(container, item) {
    if (typeof container === "string") {
      if (typeof item !== "string") {
        throw new Error(
          "'in <string>' requires string as left operand, " +
          `not ${pyType(item)}`);
      }
      return container.includes(item);
    }
    if (Array.isArray(container)) {
      return container.some((v) => pyEqual(v, item));
    }
    if (container && typeof container === "object") {
      return Object.hasOwn(container, String(item));
    }
    throw new Error(
      `argument of type '${pyType(container)}' is not iterable`);
  }

  call(expr, scope) {
    const args = expr.args.map((a) => this.expr(a, scope));
    if ((expr.name === "append" || expr.name === "push") &&
        args.length === 2) {
      if (!Array.isArray(args[0])) {
        throw new Error(
          `'${pyType(args[0])}' object has no attribute 'append'`);
      }
      args[0].push(args[1]);
      return args[0];
    }
    if ((expr.name === "len" || expr.name === "count") &&
        args.length === 1) {
      if (args[0] === null || args[0] === undefined) return 0;
      if (typeof args[0] === "string") return [...args[0]].length;
      if (Array.isArray(args[0])) return args[0].length;
      if (typeof args[0] === "object") {
        return Object.keys(args[0]).length;
      }
      throw new Error(
        `object of type '${pyType(args[0])}' has no len()`);
    }
    if ((expr.name === "member_store_for" ||
         expr.name === "guild_store_for") && args.length === 1) {
      const target = args[0];
      const tid = target && typeof target === "object" &&
          !Array.isArray(target) ? target.id : target;
      const context = scope.__context__ ?? {};
      return expr.name === "member_store_for"
        ? this.storeFor("member", context, tid)
        : this.storeFor("guild", context, null, tid);
    }
    if (expr.name === "text" && args.length === 1) {
      return toText(args[0]);
    }
    if (expr.name === "number" && args.length === 1) {
      return this.toNumber(args[0]);
    }
    if (expr.name === "integer" && args.length === 1) {
      return Math.trunc(this.toNumber(args[0]));
    }

    if (expr.name === "append_record" && args.length === 3) {
      const [historyName, member, record] = args;
      const decl = (this.ir.histories ?? [])
        .find((h) => h.name === historyName);
      if (!decl) {
        throw sabaError(
          `履歴 ${historyName} が宣言されていません。`,
          expr.line ?? 1);
      }
      const entries = this.histories[historyName] ??= [];
      entries.push({
        member_id: member && typeof member === "object" &&
            !Array.isArray(member) ? member.id : member,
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
      const memberId = member && typeof member === "object" &&
          !Array.isArray(member) ? member.id : member;
      const entries = (this.histories[historyName] ?? [])
        .filter((e) => member === null ||
          e.member_id === memberId);
      if (expr.name === "count_records") return entries.length;
      const limit = Math.trunc(Number(args[1] ?? 20));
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
        throw sabaError(
          `reminder ${args[0]} が宣言されていません。`,
          expr.line ?? 1);
      }
      const values = args[2] && typeof args[2] === "object" &&
          !Array.isArray(args[2]) ? args[2] : {};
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
    if (HOST_BUILTINS.has(expr.name)) {
      return this.hostBuiltin(
        expr.name, args, scope, expr.line ?? 1);
    }
    let pure;
    try {
      pure = pureBuiltin(expr.name, args, this);
    } catch (error) {
      // 💡 特定エラー以外はPython版と同じ汎用文面へそろえる
      if (error.saba) {
        throw sabaError(error.message.replace(/（\d+行目）$/, ""),
          expr.line ?? 1);
      }
      throw sabaError(
        `${expr.name} の引数が正しくありません。`,
        expr.line ?? 1);
    }
    if (pure !== PURE_MISSING) return pure;
    const fn = this.functions.get(expr.name);
    if (fn) {
      const inner = { ...scope };
      fn.params.forEach((p, i) => {
        setKey(inner, p, args[i] ?? null);
      });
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
        "cancel_reminder", "list_reminders", "trim", "strip", "lower", "upper", "title_case", "capitalize", "reverse_text", "lines", "words", "is_blank", "starts_with", "ends_with", "index_of", "find_text", "last_index_of", "remove_prefix", "remove_suffix", "count_text", "replace", "split", "substring", "slice_text", "repeat_text", "pad_left", "pad_right", "truncate_text", "parse_number", "to_number", "to_text", "to_string", "format_number", "replace_dict", "apply_dictionary", "round_number", "floor_number", "ceil_number", "abs_number", "percent", "format_percent", "clamp_number", "min_number", "max_number", "keys", "values", "dict_values", "entries", "dict_entries", "dict_get", "get_value", "dict_set", "set_value", "dict_remove", "remove_key", "delete_key", "dict_has", "has_key", "dict_merge", "merge_records", "merge", "dict_from_entries", "range", "enumerate", "sort_list", "sorted_list", "reverse_list", "reversed_list", "unique_list", "unique", "join", "first", "last", "sum",
        "random_int", "random_number", "chance", "choice",
        "random_choice", "shuffle",
        ...HOST_BUILTINS, ...this.functions.keys()]) +
      "Python版ではそのまま実行できます。");
  }

  // 💡 number() / integer() の数値化（Pythonのfloat()に寄せる）
  toNumber(value) {
    if (typeof value === "boolean") return value ? 1 : 0;
    if (typeof value === "number") return value;
    if (typeof value === "string" && value.trim() !== "") {
      const parsed = Number(value.trim().replaceAll("_", ""));
      if (!Number.isNaN(parsed)) return parsed;
    }
    throw new Error(
      `could not convert string to float: ${pyRepr(toText(value))}`);
  }

  // 🔐 env許可・秘密名検査
  envName(name, args, line) {
    const envName = args[0];
    if (typeof envName !== "string" || !envName) {
      throw sabaError(
        `${name} の1番目は環境変数名の固定文字列に` +
        "してください。", line);
    }
    if (isSecretEnvName(envName)) {
      throw sabaError(
        `環境変数 ${envName} は秘密情報らしい名前のため` +
        "読めません。", line);
    }
    if (!(this.ir.bot?.env_allow ?? []).includes(envName)) {
      throw sabaError(
        `環境変数 ${envName} は bot 宣言の env allow に` +
        "ありません。", line);
    }
    return envName;
  }

  // 💡 env上書き状態。共有先が無い実接続では止める
  envState(envName, line) {
    if (!(this.ir.bot?.env_override ?? []).includes(envName)) {
      return null;
    }
    if (!this.sharedStorePath && !this.dryRun) {
      throw sabaError(
        `環境変数 ${envName} の上書き保存先が指定されて` +
        "いません。SABA_SHARED_STORE_PATH で共有先を" +
        "指定してください。", line);
    }
    const raw = (this.sharedData.__env_override__ ??= {})[envName];
    const state = normalizeEnvOverride(raw);
    if (state === null) {
      throw sabaError(
        `環境変数 ${envName} の上書き状態が壊れています。`, line);
    }
    return state;
  }

  // 📌 ホスト組み込みの共通入口（Python参照実装と同じ順序・戻り値）
  // 💡 store列挙・集計。Python実接続と同じ意味論で、範囲・項目・
  // shared振り分け・現在サーバー絞り込みを行う
  storeAggregate(name, args, ctx, line) {
    let scopeName;
    let fieldName;
    let limit = 0;
    if (name === "top_members") {
      scopeName = "member";
      fieldName = args.length ? toText(args[0]) : "";
      const rawLimit = args.length > 1 ? args[1] : 0;
      if (typeof rawLimit !== "number" ||
          !Number.isInteger(rawLimit) ||
          rawLimit < 1 || rawLimit > 100) {
        throw sabaError(
          "top_members の件数は1〜100にしてください。", line);
      }
      limit = rawLimit;
    } else {
      scopeName = args.length ? toText(args[0]) : "";
      fieldName = args.length > 1 ? toText(args[1]) : "";
    }
    if (!["guild", "member", "global"].includes(scopeName)) {
      throw sabaError(
        "store の範囲は guild、member、global の" +
        "どれかです。", line);
    }
    const decl = (this.ir.stores ?? []).find(
      (st) => st.scope === scopeName);
    if (!decl) {
      throw sabaError(
        `store ${scopeName} の宣言が必要です。`, line);
    }
    const fieldDecl = (decl.fields ?? []).find(
      (f) => f.name === fieldName);
    if (!fieldDecl) {
      throw sabaError(
        `${scopeName}_store に項目 ${fieldName} が` +
        "ありません。使えるのは " +
        (decl.fields ?? []).map((f) => f.name).join("、") +
        " です。", line);
    }
    const data = fieldDecl.shared
      ? this.sharedData : this.storeData;
    const guild = ctx.guild ?? {};
    const guildId = guild && typeof guild === "object"
      ? toText(guild.id ?? "") : "";
    const rows = [];
    for (const [key, bucket] of Object.entries(data)) {
      if (!bucket || typeof bucket !== "object" ||
          Array.isArray(bucket) ||
          !Object.hasOwn(bucket, fieldName)) {
        continue;
      }
      const value = structuredClone(bucket[fieldName]);
      if (scopeName === "member") {
        if (!key.startsWith("member:")) continue;
        const scopeId = key.slice("member:".length);
        const splitAt = scopeId.indexOf(":");
        const savedGuild = splitAt >= 0
          ? scopeId.slice(0, splitAt) : scopeId;
        const memberId = splitAt >= 0
          ? scopeId.slice(splitAt + 1) : "";
        if (guildId && savedGuild !== guildId) continue;
        rows.push({id: scopeId, guild_id: savedGuild,
          member_id: memberId, value});
      } else if (scopeName === "guild") {
        if (!key.startsWith("guild:")) continue;
        const scopeId = key.slice("guild:".length);
        rows.push({id: scopeId, guild_id: scopeId, value});
      } else {
        if (key !== "global") continue;
        rows.push({id: "global", value});
      }
    }
    if (name === "store_count") return rows.length;
    if (name === "store_sum") {
      return rows.reduce(
        (total, row) => total + Number(row.value || 0), 0);
    }
    if (name === "store_entries") {
      rows.sort((a, b) =>
        String(a.id) < String(b.id) ? -1
          : String(a.id) > String(b.id) ? 1 : 0);
      return rows;
    }
    // 💡 top_members: 数値の大きい順、同点はメンバーID順
    if (fieldDecl.type !== "number") {
      throw sabaError(
        "top_members は数値の項目だけに使えます。", line);
    }
    if (!guildId) {
      throw sabaError(
        "top_members はサーバー内だけで使えます。", line);
    }
    rows.sort((a, b) =>
      Number(b.value || 0) - Number(a.value || 0) ||
      (String(a.member_id) < String(b.member_id) ? -1
        : String(a.member_id) > String(b.member_id) ? 1 : 0));
    const members = guild && Array.isArray(guild.members)
      ? guild.members : [];
    return rows.slice(0, limit).map((row, index) => {
      const memberId = String(row.member_id);
      let member = members.find((m) => m &&
        typeof m === "object" &&
        toText(m.id ?? "") === memberId) ?? null;
      if (!member) {
        for (const key of ["member", "author"]) {
          const person = ctx[key];
          if (person && typeof person === "object" &&
              toText(person.id ?? "") === memberId) {
            member = person;
            break;
          }
        }
      }
      const display = member
        ? toText(member.display_name || member.name || "")
        : "";
      const mention = member
        ? toText(member.mention || "") : "";
      return {
        rank: index + 1, member_id: memberId,
        name: display || memberId,
        mention: mention || `<@${memberId}>`,
        value: row.value,
        member: member ? structuredClone(member) : null,
      };
    });
  }

  hostBuiltin(name, args, scope, line) {
    const bot = this.ir.bot ?? {};
    const ctx = scope.__context__ ?? {};
    if (name === "emoji_mention") {
      if (!args.length) return "";
      const target = args[0];
      if (target && typeof target === "object" &&
          !Array.isArray(target)) {
        if (target.mention) return toText(target.mention);
        const animated = target.animated ? "a" : "";
        return `<${animated}:${toText(target.name)}:` +
          `${toText(target.id)}>`;
      }
      return toText(target);
    }
    if (MEDIA_BUILTINS.has(name)) {
      // 💡 実接続（ホストあり）だけ実際に生成・加工し、
      // 💡 dry-run / テストでは決定的な記述子を返す
      if (this.host !== null && !this.dryRun) {
        return mediaLive(name, args, this.baseDir, line);
      }
      return mediaDescriptor(name, args, line);
    }
    if (name === "run_external") {
      const declName = args.length ? toText(args[0]) : "";
      const decl = (bot.external_commands ?? [])
        .find((entry) => entry?.name === declName);
      if (!decl) {
        throw sabaError(
          `外部コマンド ${declName} は bot 宣言の ` +
          "external_commands で許可されていません。" +
          "明示opt-inが必要です。", line);
      }
      let argv = [];
      if (args.length > 1 && args[1] !== null &&
          args[1] !== undefined) {
        if (!Array.isArray(args[1])) {
          throw sabaError(
            "run_external の2番目は引数のリストに" +
            "してください。", line);
        }
        if (args[1].length > 32) {
          throw sabaError(
            "run_external の引数は32件までです。", line);
        }
        argv = args[1].map((item) => {
          if (typeof item !== "string" &&
              typeof item !== "number") {
            throw sabaError(
              "run_external の引数は文字列か数値の" +
              "リストにしてください。", line);
          }
          const text = toText(item);
          if ([...text].length > 4000 || text.includes("\0")) {
            throw sabaError(
              "run_external の引数が長すぎるか、" +
              "使えない文字が入っています。", line);
          }
          return text;
        });
      }
      const options = mediaOptions(args, 2);
      const inputText = toText(options.input ?? "");
      const maxInput = mediaInt(decl.max_input_bytes) || 65536;
      if (Buffer.byteLength(inputText, "utf-8") > maxInput) {
        throw sabaError(
          `run_external の入力は${maxInput}バイト以内に` +
          "してください。", line);
      }
      if (this.host === null || this.dryRun) {
        // 💡 偽Discordと同じくdry-run / テストでは実実行しない
        throw sabaError(
          `外部コマンド ${declName} は dry-run / テストでは` +
          "実行しません。偽Discordの external_stubs へ" +
          "結果を用意してください。", line);
      }
      return runExternalLive(
        decl, declName, argv, inputText, options, line);
    }
    if (VOICE_BUILTINS.includes(name)) {
      const normalized = normalizeVoiceBuiltin(
        name, args, {bot, line});
      if (this.host !== null) {
        // 💡 実接続はサイドカーへ委譲し、応答を戻り値にする
        const guild = ctx.guild;
        const guildId = name === "tts_speakers" ? null
          : guild && typeof guild === "object"
            ? toText(guild.id ?? "") : "";
        const data = syncVoiceSidecarRequest({
          name, guild_id: guildId, channel_id: null,
          args: normalized, options: {},
        }, this.environ, line);
        if (name === "tts_speakers") return data.speakers ?? [];
        if (name === "delete_recording") {
          return Boolean(data.deleted);
        }
        return data.transcript ?? null;
      }
      this.actions.push({
        kind: "host_call", name, args: normalized});
      // 💡 dry-runの決定的な戻り値（偽Discordとそろえる）
      if (name === "tts_speakers") return [];
      if (name === "delete_recording") return true;
      const guild = ctx.guild ?? {};
      return transcriptRecord("（偽Discordの文字起こし）", {
        language: normalized[1].language,
        channel: ctx.channel ?? null,
        guildId: guild && typeof guild === "object"
          ? toText(guild.id ?? "") : "",
        guildName: guild && typeof guild === "object"
          ? toText(guild.name ?? "") : "",
      });
    }
    if (name === "env" || name === "env_list") {
      const envName = this.envName(name, args, line);
      const fallback = args.length > 1 ? toText(args[1]) : "";
      const state = this.envState(envName, line);
      const value = state !== null && state.has_set
        ? String(state.set ?? "")
        : (this.environ[envName] ?? fallback);
      if (name === "env") return value;
      const base = parseEnvList(value);
      return state !== null ? effectiveEnvList(base, state) : base;
    }
    if (["env_set", "env_clear", "env_list_add",
         "env_list_remove", "env_list_reset"].includes(name)) {
      const envName = this.envName(name, args, line);
      const state = this.envState(envName, line);
      if (state === null) {
        throw sabaError(
          `環境変数 ${envName} は上書きが許可されて` +
          "いません。", line);
      }
      const value = args.length > 1 ? toText(args[1]) : "";
      if (name === "env_set") {
        state.has_set = true;
        state.set = value;
      } else if (name === "env_clear") {
        state.has_set = false;
        state.set = "";
      } else if (name === "env_list_reset") {
        Object.assign(state, emptyEnvOverride());
      } else if (name === "env_list_add") {
        if (!state.add.includes(value)) state.add.push(value);
        state.remove = state.remove.filter((v) => v !== value);
      } else {
        if (!state.remove.includes(value)) state.remove.push(value);
        state.add = state.add.filter((v) => v !== value);
      }
      (this.sharedData.__env_override__ ??= {})[envName] = state;
      return null;
    }
    if (name.startsWith("http_")) {
      let method = name === "http_get" ? "GET"
        : name === "http_post" ? "POST"
        : name.slice(5).toUpperCase();
      let url = args.length ? toText(args[0]) : "";
      let options = args.length > 1 && args[1] &&
          typeof args[1] === "object" && !Array.isArray(args[1])
        ? args[1] : {};
      if (name === "http_request") {
        method = args.length ? toText(args[0]).toUpperCase() : "GET";
        url = args.length > 1 ? toText(args[1]) : "";
        options = args.length > 2 && args[2] &&
            typeof args[2] === "object" && !Array.isArray(args[2])
          ? args[2] : {};
      }
      // 🔐 許可ホスト検証はdry-runでも必ず行う
      validateHttpUrl(url, bot.http_allow_hosts ?? [],
        Boolean(bot.http_allow_http), line,
        bot.http_allow_local ?? []);
      if (this.host !== null) {
        const handled = this.host(name, args, {}, line);
        if (handled !== undefined) return handled;
      }
      if (!this.dryRun) {
        // 💡 POST/PUT/PATCHの2番目は本体の略記も受ける
        // 💡 （Python本体runtimeと同じ。dry-run記録は元の形）
        let effective = options;
        if (["POST", "PUT", "PATCH"].includes(method) &&
            name !== "http_request" && args.length > 1 &&
            args[1] !== null && args[1] !== undefined) {
          const optionKeys = new Set([
            "headers", "body", "json", "timeout", "max_bytes",
            "follow_redirects", "bearer_env", "header_env",
            "query"]);
          const payload = args[1];
          if (payload && typeof payload === "object" &&
              !Array.isArray(payload) &&
              Object.keys(payload).length &&
              Object.keys(payload).every(
                (key) => optionKeys.has(key))) {
            effective = {...payload};
          } else if (payload && typeof payload === "object") {
            effective = {json: payload};
          } else {
            effective = {body: toText(payload)};
          }
          if (args.length > 2 && args[2] !== null &&
              args[2] !== undefined) {
            if (!args[2] || typeof args[2] !== "object" ||
                Array.isArray(args[2])) {
              throw sabaError(
                `${name} のオプションはレコードに` +
                "してください。", line);
            }
            effective = {...effective, ...args[2]};
          }
        }
        return performHttpRequest(
          method, url, effective, bot, this.environ, line);
      }
      this.actions.push({
        kind: "host_call", name,
        args: [url, hostSummary(options)],
      });
      return {ok: true, status: 200, json: {}, text: "",
        headers: {}, url, bytes: 0};
    }
    if (["session_set", "session_get", "session_exists",
         "session_delete", "session_keys"].includes(name)) {
      const sessions = this.storeData.__sessions__ ??= {};
      const key = args.length ? toText(args[0]) : "";
      if (name === "session_set") {
        setKey(sessions, key,
          structuredClone(args.length > 1 ? args[1] : null));
        return null;
      }
      if (name === "session_get") {
        return structuredClone(Object.hasOwn(sessions, key)
          ? sessions[key]
          : (args.length > 1 ? args[1] : null));
      }
      if (name === "session_exists") {
        return Object.hasOwn(sessions, key);
      }
      if (name === "session_delete") {
        if (!Object.hasOwn(sessions, key)) return false;
        delete sessions[key];
        return true;
      }
      return Object.keys(sessions).sort();
    }
    if (name.startsWith("invite_")) {
      const invites = this.storeData.__invites__ ??= {};
      if (name === "invite_snapshot") {
        const guild = args.length ? args[0] : (ctx.guild ?? {});
        const rows = guild && typeof guild === "object" &&
            !Array.isArray(guild) && Array.isArray(guild.invites)
          ? guild.invites : [];
        const guildId = guild && typeof guild === "object"
          ? guild.id : null;
        setKey(invites, toText(guildId), structuredClone(rows));
        return rows;
      }
      if (name === "invite_join" || name === "invite_leave") {
        const record = {
          member: hostSummary(args.length ? args[0] : null),
          invite: hostSummary(args.length > 1 ? args[1] : null),
        };
        (invites[name] ??= []).push(record);
        return record;
      }
      const rows = invites.invite_join ?? [];
      return {joins: rows.length,
        leaves: (invites.invite_leave ?? []).length,
        records: rows};
    }
    if (["has_permission", "has_any_permission",
         "has_all_permissions"].includes(name)) {
      return this.hasPermission(
        args.length ? args[0] : null, args.slice(1), name);
    }
    if (["has_role", "has_any_role", "has_all_roles"]
        .includes(name)) {
      return this.hasRole(
        args.length ? args[0] : null, args.slice(1), name);
    }
    if (name === "member_permissions") {
      const target = args.length ? args[0] : {};
      return target && typeof target === "object" &&
          !Array.isArray(target) &&
          Array.isArray(target.permissions)
        ? [...target.permissions] : [];
    }
    if (name === "bot_permissions") {
      return [...(ctx.bot?.permissions ?? [])];
    }
    if (name === "is_owner") {
      const guild = ctx.guild ?? {};
      const target = args.length ? args[0] : (ctx.author ?? {});
      return toText(target && typeof target === "object" &&
        !Array.isArray(target) ? target.id : target) ===
        toText(guild.owner_id);
    }
    if (name === "is_administrator") {
      return this.hasPermission(
        args.length ? args[0] : ctx.author, ["administrator"]);
    }
    if (name === "is_bot_owner" || name === "bot_owner_ids") {
      const owners = (bot.owner_ids ?? []).map(toText);
      const ownerEnv = bot.owner_env ?? "";
      if (ownerEnv && !isSecretEnvName(ownerEnv)) {
        owners.push(...parseEnvList(this.environ[ownerEnv] ?? ""));
      }
      if (name === "bot_owner_ids") return owners;
      const target = args.length ? args[0] : (ctx.author ?? {});
      return owners.includes(toText(
        target && typeof target === "object" &&
        !Array.isArray(target) ? target.id : target));
    }
    if (["find_channel", "find_role", "find_member",
         "fetch_member", "find_thread", "find_emoji",
         "find_sticker", "find_scheduled_event",
         "find_soundboard_sound"].includes(name)) {
      const guild = args.length && args[0] &&
          typeof args[0] === "object" && !Array.isArray(args[0])
        ? args[0] : (ctx.guild ?? {});
      const wanted = args.length > 1 ? toText(args[1]) : "";
      if (!wanted) return null;
      const key = {find_channel: "channels", find_role: "roles",
        find_member: "members", fetch_member: "members",
        find_thread: "threads"}[name] ?? "channels";
      const rows = guild && typeof guild === "object" &&
          Array.isArray(guild[key]) ? guild[key] : [];
      for (const row of rows) {
        if (row && typeof row === "object" &&
            !Array.isArray(row) &&
            [toText(row.id), toText(row.name)].includes(wanted)) {
          return row;
        }
      }
      if (this.host !== null) {
        return this.host(name, args, {}, line) ?? null;
      }
      return null;
    }
    if (name.startsWith("list_") || name.startsWith("search_") ||
        name === "role_members" || name === "reaction_users") {
      if (this.host !== null) {
        const handled = this.host(name, args, {}, line);
        if (handled !== undefined) return handled;
      }
      const guild = ctx.guild ?? {};
      const key = {list_channels: "channels",
        search_channels: "channels", list_categories: "channels",
        list_roles: "roles", search_roles: "roles",
        list_members: "members", search_members: "members",
        list_invites: "invites", list_threads: "threads"}[name];
      const rows = key && guild && typeof guild === "object" &&
          Array.isArray(guild[key]) ? [...guild[key]] : [];
      if (name === "list_channel_overwrites") {
        const channel = args.length ? args[0] : {};
        return channel && typeof channel === "object" &&
            !Array.isArray(channel) &&
            Array.isArray(channel.overwrites)
          ? [...channel.overwrites] : [];
      }
      return rows;
    }
    if (name === "channel_overwrite") {
      const channel = args.length ? args[0] : {};
      const wanted = args.length > 1 ? toText(args[1]) : "";
      const rows = channel && typeof channel === "object" &&
          !Array.isArray(channel) &&
          Array.isArray(channel.overwrites)
        ? channel.overwrites : [];
      for (const row of rows) {
        if (row && typeof row === "object" &&
            toText(row.id) === wanted) return row;
      }
      return null;
    }
    if (["fetch_message", "fetch_messages", "search_messages",
         "first_attachment"].includes(name)) {
      if (this.host !== null) {
        const handled = this.host(name, args, {}, line);
        if (handled !== undefined) return handled;
      }
      const message = ctx.message ?? {};
      if (name === "fetch_messages" ||
          name === "search_messages") return [message];
      if (name === "first_attachment") {
        const rows = Array.isArray(message.attachments)
          ? message.attachments : [];
        return rows.length ? rows[0] : null;
      }
      return message;
    }
    if (["local_file", "spoiler_file", "download_attachment"]
        .includes(name)) {
      if (this.host !== null) {
        const handled = this.host(name, args, {}, line);
        if (handled !== undefined) return handled;
      }
      const raw = args.length ? args[0] : "";
      const label = raw && typeof raw === "object" &&
          !Array.isArray(raw)
        ? toText(raw.name || raw.filename || raw.url)
        : toText(raw);
      const filename = label.replaceAll("\\", "/")
        .replace(/\/+$/, "").split("/").pop() || "file";
      return {id: "dry-run-attachment", name: filename,
        filename, url: label, size: 0,
        spoiler: name === "spoiler_file"};
    }
    if (["store_entries", "store_sum", "store_count",
         "top_members"].includes(name)) {
      return this.storeAggregate(name, args, ctx, line);
    }
    // 💡 create_*等の残りホスト効果
    if (this.host !== null) {
      const handled = this.host(name, args, {}, line);
      if (handled !== undefined) return handled;
    }
    this.hostCounter += 1;
    this.actions.push({
      kind: "host_call", name, args: hostSummary(args)});
    return {
      id: `dry-run-${name}-${this.hostCounter}`,
      name: args.length ? toText(args[args.length - 1]) : name,
      code: `dry-run-${this.hostCounter}`,
      url: `https://discord.com/dry-run/${name}`,
    };
  }

  // 💡 オートコンプリート候補（関数を実評価する）
  runAutocomplete(functionName, args, context) {
    const fn = this.functions.get(functionName);
    if (!fn) {
      throw sabaError(
        `オートコンプリート関数がありません: ${functionName}`, 1);
    }
    const scope = this.scope(context);
    fn.params.forEach((param, i) => {
      setKey(scope, param, args[i] ?? null);
    });
    try {
      for (const stmt of fn.body) this.stmt(stmt, scope);
    } catch (error) {
      if (error instanceof ReturnValue) {
        return Array.isArray(error.value) ? [...error.value] : [];
      }
      throw error;
    }
    return [];
  }

  // 💡 per_guild scheduleを参加ギルドごとに実行する
  runSchedulePerGuild(name, guilds, baseContext) {
    const decl = (this.ir.schedules ?? [])
      .find((sc) => sc.name === name);
    if (!decl) {
      throw sabaError(`scheduleがありません: ${name}`, 1);
    }
    if (!decl.per_guild) {
      return this.runSchedule(name, baseContext);
    }
    for (const guild of guilds) {
      const ctx = {...baseContext, guild};
      this.runBody(decl.body, this.scope(ctx));
    }
    this.saveStore();
    return this.actions;
  }

  // 💡 dry-runの添付ダミー（Python参照実装と同じ形）
  dryRunAttachment(extensions, size = 1024) {
    const ext = (extensions ?? []).map(toText).find(Boolean) ??
      "png";
    const filename = `test.${ext}`;
    return {id: "dry-run-attachment", name: filename,
      filename, url: "", size, spoiler: false};
  }

  // 💡 dry-runのmentionableダミー（文脈のメンバーを指す）
  dryRunMentionable(member) {
    return {id: member.id, name: member.name,
      mention: member.mention, kind: "member", target: member};
  }

  // 💡 必須オプションへ宣言した型どおりのダミー値を入れる
  dryRunOptions(command, ctx) {
    const options = {};
    const member = ctx.member;
    for (const option of command.options ?? []) {
      if (!option.required) continue;
      const choices = option.choices ?? [];
      if (choices.length) {
        options[option.name] = choices[0].value ?? null;
        continue;
      }
      const type = option.type;
      if (type === "string") {
        let value = "テスト";
        if (option.min_length !== null &&
            option.min_length !== undefined) {
          while ([...value].length < option.min_length) {
            value += "あ";
          }
        }
        if (option.max_length !== null &&
            option.max_length !== undefined) {
          value = [...value]
            .slice(0, Math.max(Math.trunc(option.max_length), 0))
            .join("");
        }
        options[option.name] = value;
      } else if (type === "number" || type === "integer") {
        let value = option.minimum ?? 1;
        if (option.maximum !== null &&
            option.maximum !== undefined &&
            value > option.maximum) {
          value = option.maximum;
        }
        options[option.name] = type === "integer"
          ? Math.trunc(value) : value;
      } else if (type === "boolean") {
        options[option.name] = false;
      } else if (type === "channel" || type === "text_channel") {
        options[option.name] = ctx.channel;
      } else if (type === "voice_channel") {
        options[option.name] = member.voice_channel;
      } else if (type === "role") {
        options[option.name] = ctx.guild.roles?.[0] ?? null;
      } else if (type === "mentionable") {
        options[option.name] = this.dryRunMentionable(member);
      } else if (type === "attachment") {
        let size = 1024;
        if (option.max_size !== null &&
            option.max_size !== undefined && size > option.max_size) {
          size = option.max_size;
        }
        options[option.name] = this.dryRunAttachment(
          option.extensions ?? [], size);
      } else {
        // 💡 member / user は文脈のメンバーを渡す
        options[option.name] = member;
      }
    }
    return options;
  }

  // 💡 モーダル送信のdry-run値を項目の種類どおりに作る
  dryRunModalValues(modal, ctx) {
    const values = {};
    const member = ctx.member;
    for (const field of modal.fields ?? []) {
      const kind = field.kind ?? "";
      if (kind === "" || kind === "text") {
        values[field.name] = ["capacity", "count", "number",
          "amount"].some((suffix) => field.name.endsWith(suffix))
          ? "1" : "テスト";
        continue;
      }
      let item;
      if (kind === "select") {
        item = "テスト";
        const raw = field.options?.[0]?.value?.value;
        if (raw !== null && raw !== undefined) item = raw;
      } else if (kind === "user_select") {
        item = member;
      } else if (kind === "role_select") {
        item = ctx.guild.roles?.[0] ?? null;
      } else if (kind === "channel_select") {
        item = ctx.channel;
      } else if (kind === "mentionable_select") {
        item = this.dryRunMentionable(member);
      } else if (kind === "file_upload") {
        item = this.dryRunAttachment(field.extensions ?? []);
      } else {
        item = "テスト";
      }
      values[`${field.name}_values`] = [item];
      const maxValues = field.max_values ?? 1;
      values[field.name] = maxValues === 1 ? item : [item];
    }
    return values;
  }

  // 💡 dry-run: 他実行系と同じ順序・文脈で一通り実行する
  runDryRun() {
    this.dryRun = true;
    this.rngState = 42;
    // 🔐 dry-runでは実環境を読まない
    this.environ = {};
    const ctx = dryRunContext();
    this.runHandler("ready", ctx);
    this.runHandler("message", ctx);
    // 💡 IR v5: イベント系ハンドラも決定的文脈で一通り実行する
    for (const event of ["guild_join", "member_join",
        "member_leave", "member_update", "message_edit",
        "message_delete", "message_bulk_delete", "voice_state",
        "thread_create", "invite_create", "channel_delete",
        "channel_create", "channel_update", "role_create",
        "role_delete", "role_update", "reaction_add",
        "reaction_remove", "playback_end", "recording_end",
        "transcription"]) {
      const eventCtx = {...ctx};
      if (event === "voice_state") {
        const voiceState = {
          channel: null, self_mute: false, self_deaf: false,
          mute: false, deaf: false, streaming: false,
          video: false, suppress: false,
          requested_to_speak_at: ""};
        eventCtx.before = voiceState;
        eventCtx.after = {
          ...voiceState, channel: ctx.voice_channel};
      }
      this.runHandler(event, eventCtx);
    }
    for (const cmd of this.ir.commands ?? []) {
      this.runCommand((cmd.path ?? [cmd.name]).join(" "),
        this.dryRunOptions(cmd, ctx), ctx);
    }
    for (const cmd of this.ir.context_menus ?? []) {
      this.runContextMenu(cmd.name, ctx, cmd.kind ?? null);
    }
    for (const cmd of this.ir.prefix_commands ?? []) {
      this.runPrefixCommand(cmd.name,
        this.dryRunOptions(cmd, ctx), ctx);
    }
    for (const handler of this.ir.handlers ?? []) {
      if (handler.event === "button" ||
          handler.event === "select") {
        const componentCtx = {
          ...ctx,
          selected: "テスト",
          // 💡 選択件数・一覧・IDも偽Discordと同じ形で渡す
          selected_count: 1,
          selected_items: ["テスト"],
          selected_ids: ["テスト"],
          values: ["テスト"],
          component: {id: handler.target_id ?? null},
        };
        this.runHandler(handler.event, componentCtx,
          handler.target_id ?? null);
      }
    }
    for (const modal of this.ir.modals ?? []) {
      this.runModal(modal.id,
        this.dryRunModalValues(modal, ctx), ctx);
    }
    for (const sc of this.ir.schedules ?? []) {
      this.runSchedule(sc.name, ctx);
    }
    for (const decl of this.ir.reminders ?? []) {
      this.runReminder(decl.name,
        (decl.params ?? []).map(() => "テスト"), ctx);
    }
    return this.actions;
  }
}

// 💡 dry-runで使う固定コンテキスト（Python参照実装と同じ）
export function dryRunContext() {
  const channel = {id: "dry-run-channel", name: "テスト",
    type: "text", parent_id: null, mention: "#テスト",
    position: 0, topic: "", overwrites: []};
  const role = {id: "dry-run-role", name: "テスト",
    mention: "@テスト", position: 0, color: "#000000"};
  // 💡 音声の決定的文脈。実行者はVC参加済み、Botは未参加から始める
  const voiceChannel = {
    id: "dry-run-voice-channel", name: "テスト",
    type: "voice", voice: true, parent_id: null,
    mention: "#テスト", position: 1, topic: "",
    overwrites: [],
    members: [{id: "dry-run-member", name: "テスト",
      display_name: "テスト", mention: "@テスト", bot: false,
      roles: [], role_ids: [], permissions: []}]};
  const member = {id: "dry-run-member", name: "テスト",
    display_name: "テスト", mention: "@テスト", bot: false,
    roles: [], role_ids: [], permissions: [],
    voice_channel: voiceChannel, content: "おはよう"};
  const guild = {id: "dry-run-guild", name: "テスト",
    channels: [channel, voiceChannel], roles: [role],
    members: [member], owner_id: "dry-run-member"};
  const message = {id: "dry-run-message", content: "おはよう",
    author: member, channel, channel_id: channel.id,
    guild_id: guild.id, attachments: [], embeds: [], roles: [],
    role_ids: [], permissions: [], display_name: "テスト",
    name: "テスト", mention: "@テスト", embed_count: 0,
    attachment_count: 0, position: 0, created_at: "2026-01-01"};
  return {
    bot: {id: "dry-run-bot", ping: 0, uptime: 0, permissions: []},
    guild, member, author: member, user: member, message,
    messages: [message], selected: "テスト", values: ["テスト"],
    message_count: 1,
    emoji: {id: "dry-run-emoji", name: "テスト"},
    reaction: {emoji: "テスト", count: 1},
    before: message, after: message,
    channel, thread: channel,
    invite: {code: "dry-run", uses: 0, channel, inviter: member},
    voice: initialVoiceStatus(),
    voice_channel: voiceChannel,
    track: {title: "テスト", kind: "speak"},
    recording: recordingRecord("recordings/recording-1.wav", {
      channel: voiceChannel, guildId: guild.id,
      guildName: guild.name, memberCount: 1}),
    transcript: transcriptRecord("（偽Discordの文字起こし）", {
      language: "ja", durationSeconds: 1, channel,
      guildId: guild.id, guildName: guild.name}),
    target: {id: "dry-run-target", name: "テスト",
      display_name: "テスト", content: "引用元"},
  };
}

// 🔕 送信flagsを合成する（silentは通知抑制4096、編集では付けない）
// 💡 ephemeral（64）等の既存flagsとはビットORで合わせる
export function messageSendFlags(action,
  {forEdit = false, ephemeral = false} = {}) {
  let flags = 0;
  if (!forEdit && action?.payload?.silent) flags |= 4096;
  if (ephemeral) flags |= 64;
  // 💡 Components V2（IS_COMPONENTS_V2）
  if (action?.layout || action?.payload?.layout) flags |= 32768;
  return flags || undefined;
}

// 📌 discord.js接続まわり（文脈レコード・ホスト・実行器）
// 💡 権限ビットと名前の対応（discord.jsのPermissionFlagsBits準拠）
const PERMISSION_FLAGS = [
  ["create_instant_invite", 0], ["kick_members", 1],
  ["ban_members", 2], ["administrator", 3],
  ["manage_channels", 4], ["manage_guild", 5],
  ["add_reactions", 6], ["view_audit_log", 7],
  ["priority_speaker", 8], ["stream", 9],
  ["view_channel", 10], ["send_messages", 11],
  ["send_tts_messages", 12], ["manage_messages", 13],
  ["embed_links", 14], ["attach_files", 15],
  ["read_message_history", 16], ["mention_everyone", 17],
  ["use_external_emojis", 18], ["view_guild_insights", 19],
  ["connect", 20], ["speak", 21], ["mute_members", 22],
  ["deafen_members", 23], ["move_members", 24],
  ["use_vad", 25], ["change_nickname", 26],
  ["manage_nicknames", 27], ["manage_roles", 28],
  ["manage_webhooks", 29], ["manage_guild_expressions", 30],
  ["use_application_commands", 31], ["request_to_speak", 32],
  ["manage_events", 33], ["manage_threads", 34],
  ["create_public_threads", 35], ["create_private_threads", 36],
  ["use_external_stickers", 37],
  ["send_messages_in_threads", 38],
  ["use_embedded_activities", 39], ["moderate_members", 40],
  ["view_creator_monetization_analytics", 41],
  ["use_soundboard", 42], ["create_guild_expressions", 43],
  ["create_events", 44], ["use_external_sounds", 45],
  ["send_voice_messages", 46], ["send_polls", 47],
  ["use_external_apps", 48],
];

// 💡 権限ビット列を名前一覧へ変換する
export function permissionNames(bitfield) {
  if (bitfield === null || bitfield === undefined) return [];
  let bits;
  try {
    bits = BigInt(bitfield);
  } catch {
    return [];
  }
  return PERMISSION_FLAGS
    .filter(([, bit]) => (bits & (1n << BigInt(bit))) !== 0n)
    .map(([name]) => name);
}

// 💡 discord.jsのCollection/Map/配列を配列へそろえる
function cacheValues(cache) {
  if (!cache) return [];
  if (Array.isArray(cache)) return cache;
  if (typeof cache.values === "function") {
    return [...cache.values()];
  }
  return [];
}

const CHANNEL_TYPE_NAMES = {
  0: "text", 1: "dm", 2: "voice", 3: "group_dm", 4: "category",
  5: "announcement", 10: "announcement_thread",
  11: "public_thread", 12: "private_thread", 13: "stage",
  14: "directory", 15: "forum", 16: "media",
};

// 💡 チャンネルをSabaLangのレコードへ変換する
export function channelRecordOf(channel) {
  if (!channel) return null;
  const overwrites = cacheValues(channel.permissionOverwrites?.cache)
    .map((row) => ({
      id: String(row.id),
      type: row.type === 1 ? "member" : "role",
      allow: permissionNames(row.allow?.bitfield ?? row.allow),
      deny: permissionNames(row.deny?.bitfield ?? row.deny),
    }));
  return {
    id: String(channel.id),
    name: channel.name ?? "",
    type: CHANNEL_TYPE_NAMES[channel.type] ??
      String(channel.type ?? "text"),
    parent_id: channel.parentId ?? null,
    mention: `<#${channel.id}>`,
    position: channel.position ?? channel.rawPosition ?? 0,
    topic: channel.topic ?? "",
    nsfw: Boolean(channel.nsfw),
    slowmode: channel.rateLimitPerUser ?? 0,
    archived: Boolean(channel.archived),
    locked: Boolean(channel.locked),
    overwrites,
  };
}

// 💡 ロールをSabaLangのレコードへ変換する
export function roleRecordOf(role) {
  if (!role) return null;
  return {
    id: String(role.id),
    name: role.name ?? "",
    mention: `<@&${role.id}>`,
    position: role.position ?? role.rawPosition ?? 0,
    color: role.hexColor ?? "#000000",
    permissions: permissionNames(
      role.permissions?.bitfield ?? role.permissions),
    mentionable: Boolean(role.mentionable),
    hoist: Boolean(role.hoist),
    managed: Boolean(role.managed),
  };
}

// 💡 ユーザーをSabaLangのレコードへ変換する
export function userRecordOf(user) {
  if (!user) return null;
  return {
    id: String(user.id),
    name: user.username ?? user.name ?? "",
    display_name: user.displayName ?? user.username ??
      user.name ?? "",
    mention: `<@${user.id}>`,
    bot: Boolean(user.bot),
    roles: [], role_ids: [], permissions: [],
    voice_channel: null, content: "",
  };
}

// 💡 メンバーをSabaLangのレコードへ変換する
export function memberRecordOf(member, user = null) {
  const account = user ?? member?.user ?? member;
  if (!account) return null;
  const roles = cacheValues(member?.roles?.cache)
    .filter((role) => role.id !== member?.guild?.id)
    .map(roleRecordOf);
  return {
    id: String(account.id),
    name: account.username ?? account.name ?? "",
    display_name: member?.displayName ?? account.displayName ??
      account.username ?? account.name ?? "",
    mention: `<@${account.id}>`,
    bot: Boolean(account.bot),
    roles,
    role_ids: roles.map((role) => role.id),
    permissions: permissionNames(
      member?.permissions?.bitfield ?? member?.permissions),
    voice_channel: member?.voice?.channel
      ? channelRecordOf(member.voice.channel)
      : member?.voice?.channelId
        ? {id: String(member.voice.channelId), name: "",
            type: "voice", voice: true, members: []}
        : null,
    content: "",
    nickname: member?.nickname ?? null,
    joined_at: member?.joinedAt?.toISOString?.() ?? null,
  };
}

// 💡 サーバーをSabaLangのレコードへ変換する（一覧は上限付き）
export function guildRecordOf(guild, withLists = true) {
  if (!guild) return {id: "dm", name: "", channels: [],
    roles: [], members: [], owner_id: null};
  const cap = (rows) => rows.slice(0, 1000);
  return {
    id: String(guild.id),
    name: guild.name ?? "",
    channels: withLists
      ? cap(cacheValues(guild.channels?.cache))
        .map(channelRecordOf) : [],
    roles: withLists
      ? cap(cacheValues(guild.roles?.cache)).map(roleRecordOf)
      : [],
    members: withLists
      ? cap(cacheValues(guild.members?.cache))
        .map((member) => memberRecordOf(member)) : [],
    owner_id: guild.ownerId ? String(guild.ownerId) : null,
    member_count: guild.memberCount ?? null,
    icon_url: guild.iconURL?.() ?? null,
  };
}

// 💡 メッセージをSabaLangのレコードへ変換する
export function messageRecordOf(message) {
  if (!message) return null;
  const attachments = cacheValues(message.attachments)
    .map((file) => ({
      id: String(file.id), name: file.name ?? "",
      filename: file.name ?? "", url: file.url ?? "",
      size: file.size ?? 0, spoiler: Boolean(file.spoiler),
    }));
  const embeds = (message.embeds ?? []).map(embedRecord);
  const author = memberRecordOf(message.member, message.author) ??
    userRecordOf(message.author);
  return {
    id: String(message.id),
    content: message.content ?? "",
    author,
    channel: channelRecordOf(message.channel) ??
      {id: String(message.channelId ?? "")},
    channel_id: String(message.channelId ??
      message.channel?.id ?? ""),
    guild_id: message.guildId ? String(message.guildId) : null,
    attachments,
    embeds,
    roles: author?.roles ?? [],
    role_ids: author?.role_ids ?? [],
    permissions: author?.permissions ?? [],
    display_name: author?.display_name ?? "",
    name: author?.name ?? "",
    mention: author?.mention ?? "",
    embed_count: embeds.length,
    attachment_count: attachments.length,
    position: 0,
    created_at: message.createdAt?.toISOString?.() ?? null,
    pinned: Boolean(message.pinned),
  };
}

// 💡 招待をSabaLangのレコードへ変換する
export function inviteRecordOf(invite) {
  if (!invite) return null;
  return {
    code: invite.code ?? "",
    uses: invite.uses ?? 0,
    max_uses: invite.maxUses ?? 0,
    channel: channelRecordOf(invite.channel),
    inviter: userRecordOf(invite.inviter),
    guild_id: invite.guild?.id ? String(invite.guild.id) : null,
    url: invite.url ?? (invite.code
      ? `https://discord.gg/${invite.code}` : ""),
  };
}

// 💡 絵文字をSabaLangのレコードへ変換する
export function emojiRecordOf(emoji) {
  if (!emoji) return null;
  return {
    id: emoji.id ? String(emoji.id) : null,
    name: emoji.name ?? "",
    mention: emoji.id
      ? `<${emoji.animated ? "a" : ""}:${emoji.name}:${emoji.id}>`
      : (emoji.name ?? ""),
    animated: Boolean(emoji.animated),
  };
}

// 🔐 送信できるローカル添付の拡張子（Python版media.pyと同じ）
const SEND_EXTENSIONS = new Set([
  "png", "jpg", "jpeg", "gif", "webp", "bmp",
  "mp4", "webm", "mov", "m4v",
  "mp3", "wav", "ogg", "opus", "m4a", "flac",
  "pdf", "txt", "md", "csv", "json", "zip", "log",
]);
const MAX_ATTACHMENT_SIZE = 25_000_000;

// 🔐 ローカル添付はBotフォルダ内の相対パスだけ許可する
export function resolveLocalAttachmentPath(label, baseDir) {
  const text = String(label ?? "");
  if (!text || /^[a-z][a-z0-9+.-]*:/i.test(text) ||
      text.startsWith("/") || text.startsWith("\\")) {
    throw sabaError(
      "添付ファイルはBotフォルダ内の相対パスで" +
      "指定してください。", 1);
  }
  const parts = text.replaceAll("\\", "/").split("/")
    .filter((part) => part && part !== ".");
  if (!parts.length || parts.includes("..")) {
    throw sabaError(
      "添付ファイルはBotフォルダの外を指せません。", 1);
  }
  const filename = parts[parts.length - 1];
  const ext = filename.includes(".")
    ? filename.split(".").pop().toLowerCase() : "";
  if (!SEND_EXTENSIONS.has(ext)) {
    throw sabaError(
      `添付できない種類のファイルです: ${filename}`, 1);
  }
  const root = resolve(baseDir ?? process.cwd());
  const full = resolve(root, ...parts);
  if (full !== root && !full.startsWith(root + sep)) {
    throw sabaError(
      "添付ファイルはBotフォルダの外を指せません。", 1);
  }
  return {path: full, filename};
}

// 💡 オートコンプリート候補をDiscord形式へ整える（最大25件）
export function autocompleteChoices(rows) {
  const choices = [];
  for (const row of Array.isArray(rows) ? rows : []) {
    let name;
    let value;
    if (row && typeof row === "object" && !Array.isArray(row)) {
      name = toText(row.name ?? row.label ?? row.value);
      value = row.value ?? row.name ?? row.label;
    } else {
      name = toText(row);
      value = row;
    }
    if (!name) continue;
    choices.push({
      name: [...name].slice(0, 100).join(""),
      value: typeof value === "number" ? value
        : [...toText(value)].slice(0, 100).join(""),
    });
    if (choices.length >= 25) break;
  }
  return choices;
}

// 💡 絵文字指定をDiscord形式へ整える
function emojiData(emoji) {
  if (!emoji) return undefined;
  const text = String(emoji);
  const match = text.match(/^<(a)?:([^:>]+):(\d+)>$/);
  if (match) {
    return {animated: Boolean(match[1]), name: match[2],
      id: match[3]};
  }
  return {name: text};
}

// 💡 埋め込み色を整数へそろえる
function embedColor(color) {
  if (typeof color === "number") return color;
  if (typeof color === "string" &&
      /^#[0-9a-f]{6}$/i.test(color)) {
    return Number.parseInt(color.slice(1), 16);
  }
  return undefined;
}


// 💡 ボタン1件をDiscord形式にする
function buttonComponent(button) {
  const styles = {primary: 1, secondary: 2, success: 3,
    danger: 4, link: 5};
  return {
    type: 2,
    label: button.label,
    style: styles[button.style] ?? 1,
    disabled: Boolean(button.disabled),
    ...(button.style === "link" && button.url
      ? {url: button.url} : {custom_id: button.id}),
    emoji: emojiData(button.emoji),
  };
}
// 💡 選択メニュー1件をDiscord形式にする
function selectComponent(sel) {
  const types = {string: 3, user: 5, role: 6, mentionable: 7,
    channel: 8};
  const channelTypes = {text: 0, voice: 2, category: 4,
    news: 5, announcement: 5, thread: 11, forum: 15,
    stage: 13};
  const kind = sel.select_kind ?? sel.kind ?? "string";
  const component = {
    type: types[kind] ?? 3,
    custom_id: sel.id,
    placeholder: sel.placeholder || undefined,
    min_values: sel.min_values ?? 1,
    max_values: sel.max_values ?? 1,
    disabled: Boolean(sel.disabled),
    options: kind === "string" && sel.options?.length
      ? sel.options.map((option) => ({
          label: String(option.label),
          value: String(option.value),
          description: option.description || undefined,
          emoji: emojiData(option.emoji),
          default: Boolean(option.default),
        })) : undefined,
    channel_types: kind === "channel" &&
        sel.channel_types?.length
      ? sel.channel_types.map((t) => channelTypes[t])
        .filter((t) => t !== undefined) : undefined,
  };
  const defaults = sel.default_values ?? sel.default;
  if (defaults !== null && defaults !== undefined &&
      kind !== "string") {
    const rows = Array.isArray(defaults) ? defaults : [defaults];
    const type = {user: "user", role: "role",
      channel: "channel", mentionable: "user"}[kind] ?? "user";
    component.default_values = rows.map((value) => ({
      id: String(value && typeof value === "object"
        ? value.id : value),
      type,
    })).filter((row) => row.id && row.id !== "null" &&
      row.id !== "undefined");
    if (!component.default_values.length) {
      delete component.default_values;
    }
  }
  return component;
}
// 💡 Components V2レイアウトをDiscordのcomponents JSONにする
// 💡 種別番号: section 9 / text 10 / thumbnail 11 / gallery 12 /
// 💡 separator 14 / container 17（Go実行系と同じ）
export function layoutComponents(layout) {
  const walk = (item) => {
    switch (item.kind) {
      case "container": {
        const out = {type: 17,
          components: (item.children ?? []).map(walk),
          spoiler: Boolean(item.spoiler)};
        if (item.color !== null && item.color !== undefined) {
          out.accent_color = Math.trunc(item.color);
        }
        return out;
      }
      case "text":
        return {type: 10, content: toText(item.content)};
      case "separator":
        return {type: 14, divider: item.visible !== false,
          spacing: item.spacing === "large" ? 2 : 1};
      case "section": {
        const accessory = item.accessory ?? {};
        return {type: 9,
          components: (item.children ?? []).map(walk),
          accessory: accessory.kind === "button"
            ? buttonComponent(accessory) : walk(accessory)};
      }
      case "thumbnail": {
        const out = {type: 11, media: {url: toText(item.url)},
          spoiler: Boolean(item.spoiler)};
        if (item.description !== null &&
            item.description !== undefined) {
          out.description = toText(item.description);
        }
        return out;
      }
      case "gallery":
        return {type: 12, items: (item.children ?? []).map(
          (image) => {
            const entry = {media: {url: toText(image.url)},
              spoiler: Boolean(image.spoiler)};
            if (image.description !== null &&
                image.description !== undefined) {
              entry.description = toText(image.description);
            }
            return entry;
          })};
      case "action_row":
        return {type: 1, components: [
          ...(item.buttons ?? []).map(buttonComponent),
          ...(item.selects ?? []).map(selectComponent),
        ]};
      default:
        throw sabaError(
          `知らない layout 部品 ${item.kind} です。`, 1);
    }
  };
  return (layout?.items ?? []).map(walk);
}

// 📌 アクションをdiscord.jsの送信データへ変換する
export function discordMessagePayload(action, {
  forEdit = false, ephemeral = false, baseDir = null,
} = {}) {
  const layout = action.layout ?? action.payload?.layout ?? null;
  // 💡 Components V2はcontent / embedsと併用できない
  const payload = {
    content: layout ? (forEdit ? null : undefined)
      : action.text || undefined,
    allowedMentions: {parse: []}};
  const flags = messageSendFlags(action, {forEdit, ephemeral});
  if (flags) payload.flags = flags;
  const allow = action.payload?.allow_mentions ?? [];
  for (const kind of ["everyone", "users", "roles"]) {
    if (allow.includes(kind)) payload.allowedMentions.parse.push(kind);
  }
  if (allow.includes("replied_user")) {
    payload.allowedMentions.repliedUser = true;
  }
  if (!layout && action.embeds?.length) {
    payload.embeds = action.embeds.map((embed) => ({
      title: embed.title || undefined,
      description: embed.description || undefined,
      url: embed.url || undefined,
      color: embedColor(embed.color),
      author: embed.author ? {name: embed.author,
        url: embed.author_url || undefined,
        icon_url: embed.author_icon || undefined} : undefined,
      thumbnail: embed.thumbnail
        ? {url: embed.thumbnail} : undefined,
      image: embed.image ? {url: embed.image} : undefined,
      footer: embed.footer ? {text: embed.footer,
        icon_url: embed.footer_icon || undefined} : undefined,
      timestamp: embed.timestamp
        ? new Date().toISOString() : undefined,
      fields: (embed.fields ?? []).map((field) => ({
        name: field.name, value: field.value,
        inline: Boolean(field.inline)})),
    }));
  }
  let components = [];
  if (layout) {
    components = layoutComponents(layout);
    if (forEdit) payload.embeds = [];
  } else {
    if (action.buttons?.length) {
      for (let i = 0; i < action.buttons.length; i += 5) {
        components.push({type: 1, components:
          action.buttons.slice(i, i + 5).map(buttonComponent)});
      }
    }
    if (action.selects?.length) {
      for (const sel of action.selects) {
        components.push(
          {type: 1, components: [selectComponent(sel)]});
      }
    }
  }
  if (components.length) payload.components = components;
  else if (forEdit) payload.components = [];
  if (action.poll) {
    payload.poll = {
      question: {text: action.poll.question ?? ""},
      answers: (action.poll.answers ?? []).map((answer) => ({
        text: answer.text, emoji: emojiData(answer.emoji)})),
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
  const media = layout ? [] : action.payload?.media_urls ?? [];
  if (media.length) {
    payload.content = [payload.content,
      ...media.map(([, url]) => url)].filter(Boolean).join("\n");
  }
  const stickers = action.payload?.stickers ?? [];
  if (stickers.length) {
    payload.stickers = stickers.map((sticker) =>
      String(typeof sticker === "object" ? sticker.id : sticker));
  }
  // 📎 添付ファイル（ローカル相対パスとDiscord CDNだけ）
  const attachments = action.payload?.attachments ?? [];
  if (attachments.length) {
    payload.files = attachments.map((file) => {
      const record = file && typeof file === "object" ? file : {};
      const name = record.filename || record.name || "file";
      const spoilerName = record.spoiler &&
          !String(name).startsWith("SPOILER_")
        ? `SPOILER_${name}` : String(name);
      if (record.local_path) {
        const resolved = resolveLocalAttachmentPath(
          record.local_path, baseDir);
        return {attachment: resolved.path, name: spoilerName};
      }
      const url = String(record.url ?? "");
      if (!/^https:\/\/(cdn\.discordapp\.com|media\.discordapp\.net|media\.discordcdn\.net|images-ext-\d+\.discordapp\.net)\//.test(url)) {
        throw sabaError(
          "添付できるのはlocal_fileかDiscordの添付だけです。", 1);
      }
      return {attachment: url, name: spoilerName};
    });
  }
  // 📎 編集で添付を消す指定
  if (forEdit && action.payload?.clear_attachments) {
    payload.attachments = [];
    delete payload.files;
  }
  return payload;
}

// 💡 実接続ホスト。操作はアクション列へ積み、実行器が順に実行する
export function createDiscordHost({client, vm, state, baseDir}) {
  const guildObject = () => state.current?.guildObject ?? null;
  const findInGuild = (kind, wanted) => {
    const guild = guildObject();
    if (!guild || !wanted) return null;
    const cache = {channel: guild.channels?.cache,
      role: guild.roles?.cache, member: guild.members?.cache,
      thread: guild.channels?.cache,
      emoji: guild.emojis?.cache,
      sticker: guild.stickers?.cache,
      scheduled_event: guild.scheduledEvents?.cache}[kind];
    const rows = cacheValues(cache);
    return rows.find((row) => String(row.id) === wanted ||
      row.name === wanted) ?? null;
  };
  return (name, args, extra = {}) => {
    // 🌐 HTTPはVM自身の実通信へ任せる
    if (name.startsWith("http_")) return undefined;
    if (name === "voice_action") {
      // 🔐 音声操作はサイドカー未設定なら文の時点で止める
      voiceSidecarConfig(vm.environ);
      vm.actions.push({...args[0]});
      return null;
    }
    if (name.startsWith("action:")) {
      const actionName = name.slice("action:".length);
      if (actionName === "send" && extra.channel_id) {
        // 💡 録音告知は通常送信として先に実行する
        vm.actions.push({kind: "send", text: args[0],
          channel: extra.channel_id});
        return null;
      }
      vm.actions.push({kind: "action",
        name: actionName, args,
        options: extra.options ?? {}, payload: extra.payload,
        context: extra.context ?? null});
      return null;
    }
    if (name === "local_file" || name === "spoiler_file") {
      const label = toText(args[0]);
      const resolved = resolveLocalAttachmentPath(label, baseDir);
      let size = 0;
      try {
        size = statSync(resolved.path).size;
      } catch {
        throw sabaError(
          `添付ファイルが見つかりません: ${label}`, 1);
      }
      if (size > MAX_ATTACHMENT_SIZE) {
        throw sabaError(
          `添付ファイルが大きすぎます: ${label}`, 1);
      }
      state.counter += 1;
      return {id: `local-file-${state.counter}`,
        name: resolved.filename, filename: resolved.filename,
        url: label, local_path: label, size,
        spoiler: name === "spoiler_file"};
    }
    const guild = guildObject();
    const wanted = args.length > 1 ? toText(args[1]) : "";
    if (["find_channel", "find_thread"].includes(name)) {
      const found = findInGuild("channel", wanted);
      return found ? channelRecordOf(found) : null;
    }
    if (name === "find_role") {
      const found = findInGuild("role", wanted);
      return found ? roleRecordOf(found) : null;
    }
    if (name === "find_member") {
      const found = findInGuild("member", wanted);
      return found ? memberRecordOf(found) : null;
    }
    if (name === "fetch_member") {
      const found = findInGuild("member", wanted);
      // 💡 同期VMのため、キャッシュ外はID保持の記録を返す
      return found ? memberRecordOf(found)
        : {id: wanted, name: wanted, display_name: wanted,
            mention: `<@${wanted}>`, bot: false, roles: [],
            role_ids: [], permissions: [], voice_channel: null,
            content: ""};
    }
    if (name === "find_emoji") {
      const found = findInGuild("emoji", wanted);
      return found ? emojiRecordOf(found) : null;
    }
    if (name === "find_sticker") {
      const found = findInGuild("sticker", wanted);
      return found ? {id: String(found.id),
        name: found.name ?? ""} : null;
    }
    if (name === "find_scheduled_event") {
      const found = findInGuild("scheduled_event", wanted);
      return found ? {id: String(found.id),
        name: found.name ?? ""} : null;
    }
    if (name.startsWith("list_") || name.startsWith("search_") ||
        name === "role_members" || name === "reaction_users") {
      const query = toText(args[args.length - 1] ?? "")
        .toLowerCase();
      const filter = (rows) => name.startsWith("search_") && query
        ? rows.filter((row) => toText(row.name ?? row.content)
            .toLowerCase().includes(query)) : rows;
      if (!guild) return [];
      if (name.includes("channel") || name === "list_categories" ||
          name === "list_threads") {
        let rows = cacheValues(guild.channels?.cache);
        if (name === "list_categories") {
          rows = rows.filter((row) => row.type === 4);
        }
        if (name === "list_threads") {
          rows = rows.filter((row) => [10, 11, 12]
            .includes(row.type));
        }
        return filter(rows.map(channelRecordOf));
      }
      if (name.includes("role") && name !== "role_members") {
        return filter(cacheValues(guild.roles?.cache)
          .map(roleRecordOf));
      }
      if (name.includes("member") || name === "role_members") {
        let rows = cacheValues(guild.members?.cache);
        if (name === "role_members") {
          const roleId = toText(args[0] && typeof args[0] ===
              "object" ? args[0].id : args[0]);
          rows = rows.filter((member) =>
            cacheValues(member.roles?.cache)
              .some((role) => String(role.id) === roleId));
        }
        return filter(rows.map((member) =>
          memberRecordOf(member)));
      }
      if (name === "list_invites") {
        return cacheValues(guild.invites?.cache)
          .map(inviteRecordOf);
      }
      if (name === "list_emojis") {
        return cacheValues(guild.emojis?.cache).map(emojiRecordOf);
      }
      if (name === "list_stickers") {
        return cacheValues(guild.stickers?.cache)
          .map((row) => ({id: String(row.id),
            name: row.name ?? ""}));
      }
      if (name === "list_scheduled_events") {
        return cacheValues(guild.scheduledEvents?.cache)
          .map((row) => ({id: String(row.id),
            name: row.name ?? ""}));
      }
      if (name === "list_webhooks") {
        return cacheValues(guild.channels?.cache)
          .flatMap((channel) =>
            cacheValues(channel.webhooks?.cache))
          .map((row) => ({id: String(row.id),
            name: row.name ?? ""}));
      }
      return [];
    }
    if (["fetch_message", "fetch_messages", "search_messages",
         "first_attachment"].includes(name)) {
      const message = state.current?.messageObject ?? null;
      const channel = state.current?.channelObject ?? null;
      if (name === "fetch_messages" ||
          name === "search_messages") {
        const rows = cacheValues(channel?.messages?.cache)
          .map(messageRecordOf);
        const query = toText(args[args.length - 1] ?? "")
          .toLowerCase();
        return name === "search_messages" && query
          ? rows.filter((row) => row.content.toLowerCase()
              .includes(query)) : rows;
      }
      if (name === "first_attachment") {
        const record = messageRecordOf(message);
        return record?.attachments[0] ?? null;
      }
      return messageRecordOf(message);
    }
    // 💡 create_*等は実行器へ積み、仮IDの記録を返す
    state.counter += 1;
    const placeholder = `pending-${name}-${state.counter}`;
    vm.actions.push({kind: "host_call", name, args,
      placeholder});
    return {id: placeholder,
      name: args.length ? toText(args[args.length - 1]) : name,
      code: `pending-${state.counter}`, url: ""};
  };
}

// 📌 アクション実行器（interaction有無どちらでも同じ列を実行する）
export async function executeDiscordActions({
  client, vm, actions, base = {}, objects = {},
  interaction = null, message = null, state, baseDir = null,
  showModal = null, log = console,
  environ = process.env, fetchImpl = globalThis.fetch,
}) {
  const idMap = state.idMap;
  const resolveId = (value) => {
    const text = value && typeof value === "object" &&
        !Array.isArray(value) ? value.id : value;
    if (text === null || text === undefined) return null;
    return idMap.get(String(text)) ?? String(text);
  };
  const guildOf = (value) => {
    if (value && typeof value === "object" &&
        typeof value.leave === "function") return value;
    const id = resolveId(value);
    return (id && client.guilds?.cache?.get?.(id)) ||
      cacheValues(client.guilds?.cache)
        .find((guild) => guild.name === id) ||
      objects.guildObject || null;
  };
  const channelOf = (value) => {
    if (value && typeof value === "object" &&
        typeof value.send === "function") return value;
    const id = resolveId(value);
    if (!id) return objects.channelObject ?? null;
    const direct = client.channels?.cache?.get?.(id);
    if (direct) return direct;
    const guild = objects.guildObject;
    return cacheValues(guild?.channels?.cache)
      .find((channel) => channel.name === id) ??
      objects.channelObject ?? null;
  };
  const memberOf = async (value, guild) => {
    if (value && typeof value === "object" &&
        typeof value.kick === "function") return value;
    const id = resolveId(value);
    if (!id || !guild) return null;
    return guild.members?.cache?.get?.(id) ??
      await guild.members?.fetch?.(id).catch(() => null) ?? null;
  };
  const roleOf = (value, guild) => {
    const id = resolveId(value);
    if (!id || !guild) return null;
    return guild.roles?.cache?.get?.(id) ??
      cacheValues(guild.roles?.cache)
        .find((role) => role.name === id) ?? null;
  };
  const userOf = async (value) => {
    const id = resolveId(value);
    if (!id) return null;
    return client.users?.cache?.get?.(id) ??
      await client.users?.fetch?.(id).catch(() => null) ?? null;
  };
  const messageOf = async (value) => {
    if (value && typeof value === "object" &&
        typeof value.edit === "function") return value;
    const id = resolveId(value);
    if (!id) return message;
    if (message && String(message.id) === id) return message;
    const channelId = value && typeof value === "object"
      ? value.channel_id : null;
    const channel = channelId
      ? channelOf(channelId) : objects.channelObject;
    return await channel?.messages?.fetch?.(id)
      .catch(() => null) ?? null;
  };
  const reason = (options) => options?.reason
    ? String(options.reason) : undefined;
  const payloadFor = (action, options = {}) => {
    const copy = structuredClone(action);
    const reference = copy.payload?.reference;
    if (reference) {
      const id = resolveId(reference);
      copy.payload.reference = {id};
    }
    return discordMessagePayload(copy, {baseDir, ...options});
  };
  // 💡 message_effectの仮IDと実メッセージIDを対応付ける
  const messageKinds = ["reply", "send", "update", "followup"];
  let messageSeq = vm.messageCounter -
    actions.filter((a) => messageKinds.includes(a.kind)).length;
  const rememberMessage = (result) => {
    messageSeq += 1;
    if (result?.id) {
      idMap.set(`dry-run-message-${messageSeq}`,
        String(result.id));
    }
  };

  const runHostCall = async (action) => {
    const {name, args} = action;
    const guild = guildOf(args[0]);
    let result = null;
    if (name === "create_channel" ||
        name === "create_category") {
      result = await guild.channels.create({
        name: String(args[1] ?? "channel"),
        type: name === "create_category" ? 4 : 0,
      });
    } else if (name === "create_role") {
      result = await guild.roles.create({
        name: String(args[1] ?? "role")});
    } else if (name === "create_thread" ||
        name === "create_private_thread") {
      const channel = channelOf(args[0]);
      result = await channel.threads.create({
        name: String(args[1] ?? "thread"),
        type: name === "create_private_thread" ? 12 : 11,
      });
    } else if (name === "create_forum_post") {
      const channel = channelOf(args[0]);
      result = await channel.threads.create({
        name: String(args[1] ?? "post"),
        message: {content: String(args[2] ?? "本文")},
      });
    } else if (name === "create_invite") {
      result = await channelOf(args[0]).createInvite({
        maxAge: Number(args[1]?.max_age ?? 0),
        maxUses: Number(args[1]?.max_uses ?? 0),
      });
    } else if (name === "create_webhook") {
      result = await channelOf(args[0]).createWebhook({
        name: String(args[1] ?? "webhook")});
    } else if (name === "create_emoji") {
      result = await guild.emojis.create({
        attachment: String(args[1] ?? ""),
        name: String(args[2] ?? "emoji")});
    } else if (name === "create_sticker") {
      result = await guild.stickers.create({
        file: String(args[1] ?? ""),
        name: String(args[2] ?? "sticker"),
        tags: String(args[3] ?? "sticker")});
    } else if (name === "create_scheduled_event") {
      const options = args[1] && typeof args[1] === "object"
        ? args[1] : {};
      result = await guild.scheduledEvents.create({
        name: String(options.name ?? args[1] ?? "event"),
        scheduledStartTime: options.start_at ??
          new Date(Date.now() + 3600_000),
        privacyLevel: 2,
        entityType: options.channel_id ? 2 : 3,
        channel: options.channel_id ?? undefined,
        entityMetadata: options.location
          ? {location: String(options.location)} : undefined,
        description: options.description ?? undefined,
      });
    } else if (name === "purge_messages") {
      const channel = channelOf(args[0]);
      const count = Math.min(100,
        Math.max(1, Number(args[1] ?? 1)));
      result = await channel.bulkDelete(count, true);
    } else if (name === "download_attachment") {
      result = await downloadAttachment(args, baseDir);
    } else if (name === "send_dm") {
      const user = await userOf(args[0]);
      result = await user?.send(String(args[1] ?? ""));
    } else {
      log.error?.(`対応していないホスト操作です: ${name}`);
      return;
    }
    if (result?.id) idMap.set(action.placeholder, String(result.id));
    if (result?.code) {
      idMap.set(action.placeholder, String(result.code));
    }
  };

  const runAction = async (action) => {
    const {name, args, options = {}} = action;
    const guild = guildOf(args[0]);
    const targetChannel = () => channelOf(args[0]);
    const targetMember = () => memberOf(args[0], guild);
    const targetMessage = () => messageOf(args[0]);
    switch (name) {
      case "leave_guild":
        await guild?.leave();
        break;
      case "kick":
        await (await targetMember())?.kick(reason(options));
        break;
      case "ban": {
        const member = await targetMember();
        if (member) {
          await member.ban({reason: reason(options),
            deleteMessageSeconds:
              Number(options.delete_seconds ?? 0)});
        } else {
          await guild?.members?.ban?.(resolveId(args[0]),
            {reason: reason(options)});
        }
        break;
      }
      case "unban":
        await guild?.members?.unban?.(resolveId(args[0]),
          reason(options));
        break;
      case "timeout":
        await (await targetMember())?.timeout(
          Number(options.seconds ?? args[1] ?? 60) * 1000,
          reason(options));
        break;
      case "remove_timeout":
        await (await targetMember())?.timeout(null,
          reason(options));
        break;
      case "add_role":
      case "remove_role": {
        const member = await targetMember();
        const role = roleOf(args[1], guild);
        if (member && role) {
          await member.roles[name === "add_role" ? "add" : "remove"]
            (role, reason(options));
        }
        break;
      }
      case "set_nickname":
        await (await targetMember())?.setNickname(
          options.name ?? args[1] ?? null, reason(options));
        break;
      case "mute_member":
      case "unmute_member":
        await (await targetMember())?.voice?.setMute(
          name === "mute_member", reason(options));
        break;
      case "deafen_member":
      case "undeafen_member":
        await (await targetMember())?.voice?.setDeaf(
          name === "deafen_member", reason(options));
        break;
      case "move_member":
        await (await targetMember())?.voice?.setChannel(
          channelOf(args[1]), reason(options));
        break;
      case "disconnect_member":
        await (await targetMember())?.voice?.disconnect(
          reason(options));
        break;
      case "delete_role":
        await roleOf(args[0], guild)?.delete(reason(options));
        break;
      case "edit_role":
        await roleOf(args[0], guild)?.edit({
          name: options.name ?? undefined,
          color: options.color ?? undefined,
          mentionable: options.mentionable ?? undefined,
          hoist: options.hoist ?? undefined,
          reason: reason(options)});
        break;
      case "delete_channel":
      case "delete_thread":
        await targetChannel()?.delete(reason(options));
        break;
      case "rename_channel":
        await targetChannel()?.setName(
          String(options.name ?? args[1] ?? ""), reason(options));
        break;
      case "set_topic":
        await targetChannel()?.setTopic(
          String(options.topic ?? args[1] ?? ""),
          reason(options));
        break;
      case "edit_channel":
        await targetChannel()?.edit({
          name: options.name ?? undefined,
          topic: options.topic ?? undefined,
          nsfw: options.nsfw ?? undefined,
          rateLimitPerUser: options.slowmode ?? undefined,
          parent: options.parent_id ?? undefined,
          reason: reason(options)});
        break;
      case "set_channel_overwrite":
      case "edit_channel_overwrite": {
        const channel = targetChannel();
        const who = resolveId(args[1]);
        const allow = options.allow ?? [];
        const deny = options.deny ?? [];
        const toBits = (names) => (Array.isArray(names)
          ? names : [names]).reduce((bits, permission) => {
            const found = PERMISSION_FLAGS
              .find(([flag]) => flag === permission);
            return found ? bits | (1n << BigInt(found[1])) : bits;
          }, 0n);
        await channel?.permissionOverwrites?.edit?.(who,
          {allow: toBits(allow), deny: toBits(deny)},
          {reason: reason(options)});
        break;
      }
      case "clear_channel_overwrite":
        await targetChannel()?.permissionOverwrites?.delete?.(
          resolveId(args[1]), reason(options));
        break;
      case "sync_channel_permissions":
        await targetChannel()?.lockPermissions?.();
        break;
      case "lock_channel":
      case "unlock_channel": {
        const channel = targetChannel();
        const everyone = guild?.roles?.everyone;
        if (channel && everyone) {
          await channel.permissionOverwrites.edit(everyone, {
            SendMessages: name === "unlock_channel" ? null : false,
          }, {reason: reason(options)});
        }
        break;
      }
      case "create_invite": {
        const invite = await targetChannel()?.createInvite({
          maxAge: Number(options.max_age ?? 0),
          maxUses: Number(options.max_uses ?? 0),
          reason: reason(options)});
        if (invite?.code) log.log?.(invite.url ?? invite.code);
        break;
      }
      case "delete_invite":
        await client.rest?.delete?.(
          `/invites/${resolveId(args[0])}`);
        break;
      case "create_webhook":
        await targetChannel()?.createWebhook({
          name: String(options.name ?? args[1] ?? "webhook"),
          reason: reason(options)});
        break;
      case "delete_webhook":
      case "edit_webhook": {
        const webhook = await client.fetchWebhook?.(
          resolveId(args[0])).catch(() => null);
        if (name === "delete_webhook") await webhook?.delete();
        else await webhook?.edit({name: options.name});
        break;
      }
      case "send_webhook": {
        const webhook = await client.fetchWebhook?.(
          resolveId(args[0])).catch(() => null);
        await webhook?.send(payloadFor({
          text: String(options.content ?? args[1] ?? ""),
          payload: action.payload ?? {}}));
        break;
      }
      case "pin":
        await (await targetMessage())?.pin(reason(options));
        break;
      case "unpin":
        await (await targetMessage())?.unpin(reason(options));
        break;
      case "delete_message":
        await (await targetMessage())?.delete();
        break;
      case "purge_messages": {
        const channel = targetChannel();
        await channel?.bulkDelete?.(Math.min(100,
          Math.max(1, Number(options.count ?? args[1] ?? 1))),
          true);
        break;
      }
      case "end_poll":
        await (await targetMessage())?.poll?.end?.();
        break;
      case "clear_reactions":
        await (await targetMessage())?.reactions?.removeAll?.();
        break;
      case "clear_reaction":
      case "remove_user_reaction": {
        const target = await targetMessage();
        const emoji = String(options.emoji ?? args[1] ?? "");
        const reaction = target?.reactions?.cache?.find?.(
          (row) => row.emoji?.name === emoji ||
            String(row.emoji?.id) === emoji);
        if (name === "clear_reaction") await reaction?.remove?.();
        else {
          await reaction?.users?.remove?.(resolveId(args[2]));
        }
        break;
      }
      case "add_reaction":
        await (await targetMessage())?.react(
          String(options.emoji ?? args[1] ?? ""));
        break;
      case "remove_reaction": {
        const target = await targetMessage();
        const emoji = String(options.emoji ?? args[1] ?? "");
        const reaction = target?.reactions?.cache?.find?.(
          (row) => row.emoji?.name === emoji);
        await reaction?.users?.remove?.(client.user?.id);
        break;
      }
      case "crosspost":
        await (await targetMessage())?.crosspost?.();
        break;
      case "join_thread":
        await targetChannel()?.join?.();
        break;
      case "leave_thread":
        await targetChannel()?.leave?.();
        break;
      case "add_thread_member":
        await targetChannel()?.members?.add?.(resolveId(args[1]));
        break;
      case "remove_thread_member":
        await targetChannel()?.members?.remove?.(
          resolveId(args[1]));
        break;
      case "archive_thread":
        await targetChannel()?.setArchived?.(true,
          reason(options));
        break;
      case "unarchive_thread":
        await targetChannel()?.setArchived?.(false,
          reason(options));
        break;
      case "lock_thread":
        await targetChannel()?.setLocked?.(true, reason(options));
        break;
      case "unlock_thread":
        await targetChannel()?.setLocked?.(false,
          reason(options));
        break;
      case "edit_thread":
        await targetChannel()?.edit?.({
          name: options.name ?? undefined,
          archived: options.archived ?? undefined,
          locked: options.locked ?? undefined,
          reason: reason(options)});
        break;
      case "set_thread_tags":
      case "add_thread_tags":
      case "remove_thread_tags": {
        const channel = targetChannel();
        const wanted = (Array.isArray(args[1]) ? args[1]
          : [args[1]]).map((tag) => resolveId(tag));
        const current = channel?.appliedTags ?? [];
        const next = name === "set_thread_tags" ? wanted
          : name === "add_thread_tags"
            ? [...new Set([...current, ...wanted])]
            : current.filter((tag) => !wanted.includes(tag));
        await channel?.setAppliedTags?.(next, reason(options));
        break;
      }
      case "create_forum_tag":
        await targetChannel()?.availableTags?.push?.({
          name: String(options.name ?? args[1] ?? "tag")});
        break;
      case "edit_forum_tag":
      case "delete_forum_tag":
        log.error?.(`対応していない操作です: ${name}`);
        break;
      case "start_stage":
        await targetChannel()?.createStageInstance?.({
          topic: String(options.topic ?? args[1] ?? "ステージ")});
        break;
      case "edit_stage":
        await targetChannel()?.stageInstance?.edit?.({
          topic: options.topic ?? undefined});
        break;
      case "end_stage":
        await targetChannel()?.stageInstance?.delete?.();
        break;
      case "invite_speaker":
        await (await targetMember())?.voice?.setRequestToSpeak?.(
          true);
        break;
      case "move_to_audience":
        await (await targetMember())?.voice?.setSuppressed?.(
          true);
        break;
      case "create_scheduled_event":
      case "edit_scheduled_event":
      case "delete_scheduled_event":
      case "start_scheduled_event":
      case "end_scheduled_event":
      case "cancel_scheduled_event": {
        if (name === "create_scheduled_event") {
          await runHostCall({name, args, placeholder: ""});
          break;
        }
        const event = guild?.scheduledEvents?.cache?.get?.(
          resolveId(args[0]));
        if (name === "delete_scheduled_event" ||
            name === "cancel_scheduled_event") {
          await event?.delete?.();
        } else if (name === "start_scheduled_event") {
          await event?.setStatus?.(2);
        } else if (name === "end_scheduled_event") {
          await event?.setStatus?.(3);
        } else {
          await event?.edit?.({name: options.name ?? undefined,
            description: options.description ?? undefined});
        }
        break;
      }
      case "create_automod_rule":
      case "edit_automod_rule":
      case "delete_automod_rule": {
        if (name === "delete_automod_rule") {
          await guild?.autoModerationRules?.delete?.(
            resolveId(args[0]));
        } else if (name === "create_automod_rule") {
          await guild?.autoModerationRules?.create?.({
            name: String(options.name ?? "rule"),
            eventType: 1, triggerType: 4,
            triggerMetadata: {keywordFilter:
              options.keywords ?? []},
            actions: [{type: 1}], enabled: true});
        } else {
          log.error?.(`対応していない操作です: ${name}`);
        }
        break;
      }
      case "edit_guild":
        await guild?.edit?.({name: options.name ?? undefined,
          description: options.description ?? undefined,
          reason: reason(options)});
        break;
      case "create_emoji":
      case "create_sticker":
        await runHostCall({name, args, placeholder: ""});
        break;
      case "edit_emoji":
      case "delete_emoji": {
        const emoji = guild?.emojis?.cache?.get?.(
          resolveId(args[0]));
        if (name === "delete_emoji") await emoji?.delete?.();
        else await emoji?.edit?.({name: options.name});
        break;
      }
      case "edit_sticker":
      case "delete_sticker": {
        const sticker = guild?.stickers?.cache?.get?.(
          resolveId(args[0]));
        if (name === "delete_sticker") await sticker?.delete?.();
        else await sticker?.edit?.({name: options.name});
        break;
      }
      case "create_soundboard_sound":
      case "edit_soundboard_sound":
      case "delete_soundboard_sound":
      case "play_soundboard_sound":
        log.error?.(`対応していない操作です: ${name}`);
        break;
      case "set_presence":
        client.user?.setPresence?.({
          status: options.status ?? "online",
          activities: options.activity
            ? [{name: String(options.activity)}] : []});
        break;
      case "join_voice":
      case "leave_voice":
      case "play":
      case "speak":
      case "pause_playback":
      case "resume_playback":
      case "stop_playback":
      case "start_recording":
      case "stop_recording": {
        // 💡 音声接続は共通音声サイドカーへ委譲する
        const data = await delegateVoiceAction(action, {
          environ, fetchImpl});
        // 💡 応答のstatusで音声状態の写しを更新する
        vm.updateVoiceStatus?.(
          toText(action.guild_id ?? ""), data.status);
        break;
      }
      default:
        log.error?.(`対応していない操作です: ${name}`);
    }
  };

  for (const action of actions) {
    try {
      if (action.kind === "log") {
        log.log?.(action.text);
      } else if (action.kind === "show_modal") {
        if (interaction && showModal) {
          await showModal(interaction, action);
        }
      } else if (action.kind === "reply" ||
          action.kind === "followup") {
        let result = null;
        if (interaction) {
          const payload = payloadFor(action,
            {ephemeral: action.ephemeral});
          result = interaction.replied || interaction.deferred
            ? await interaction.followUp(payload)
            : await interaction.reply(payload);
        } else if (message) {
          result = await message.reply(payloadFor(action));
        } else {
          const channel = objects.channelObject;
          result = await channel?.send?.(payloadFor(action));
        }
        rememberMessage(result);
      } else if (action.kind === "update") {
        let result = null;
        if (interaction?.update) {
          result = await interaction.update(
            payloadFor(action, {forEdit: true}));
        }
        rememberMessage(result);
      } else if (action.kind === "send") {
        const channel = channelOf(action.channel);
        const result = await channel?.send?.(payloadFor(action));
        rememberMessage(result);
      } else if (action.kind === "typing") {
        const channel = action.channel
          ? channelOf(action.channel) : objects.channelObject;
        await channel?.sendTyping?.();
      } else if (action.kind === "edit_message") {
        const target = await messageOf(action.target);
        await target?.edit?.(payloadFor(action, {forEdit: true}));
      } else if (action.kind === "defer") {
        await interaction?.deferReply?.(
          {ephemeral: action.ephemeral});
      } else if (action.kind === "disable_components") {
        const target = message ??
          await interaction?.fetchReply?.().catch(() => null);
        await target?.edit?.({components: []});
      } else if (action.kind === "action") {
        await runAction(action);
      } else if (action.kind === "host_call") {
        await runHostCall(action);
      } else if (action.kind === "remind") {
        // 💡 リマインダー登録は呼び出し側が予約する
      } else if (action.text) {
        log.log?.(action.text);
      }
    } catch (error) {
      log.error?.(
        `アクション ${action.kind} の実行に失敗しました: ` +
        `${error.message}`);
      // 🔐 音声操作の失敗後は成功前提の後続を実行しない
      if (action.kind === "action" &&
          isVoiceAction(action.name)) {
        break;
      }
    }
  }
}

// 🔐 添付ダウンロードはDiscord CDNからBotフォルダ内へだけ
async function downloadAttachment(args, baseDir) {
  const raw = args[0];
  const url = String(raw && typeof raw === "object"
    ? raw.url : raw ?? "");
  const dest = String(args[1] ?? "");
  if (!/^https:\/\/(cdn\.discordapp\.com|media\.discordapp\.net|media\.discordcdn\.net|images-ext-\d+\.discordapp\.net)\//.test(url)) {
    throw sabaError(
      "ダウンロードできるのはDiscordの添付だけです。", 1);
  }
  const resolved = resolveLocalAttachmentPath(dest, baseDir);
  const response = await fetch(url);
  if (!response.ok) {
    throw sabaError(
      `添付の取得に失敗しました（${response.status}）。`, 1);
  }
  const bytes = Buffer.from(await response.arrayBuffer());
  if (bytes.length > MAX_ATTACHMENT_SIZE) {
    throw sabaError("添付ファイルが大きすぎます。", 1);
  }
  mkdirSync(dirname(resolved.path), {recursive: true});
  writeFileSync(resolved.path, bytes, {mode: 0o600});
  return {id: dest, name: resolved.filename,
    filename: resolved.filename, url: dest,
    local_path: dest, size: bytes.length, spoiler: false};
}

// 📌 discord.js接続（実接続時のみ読み込む）
// 💡 depsでモックclient等を注入でき、実ネットワークなしで検証できる
export async function runDiscord(ir, deps = {}) {
  const cooldowns = new Map();
  const log = deps.log ?? console;
  const baseDir = deps.baseDir ?? process.cwd();
  let discord = deps.discord ?? null;
  if (!discord) {
    try {
      discord = await import("discord.js");
    } catch (error) {
      if (!deps.client) throw error;
      discord = {};
    }
  }
  const intentBits = {
    guilds: 1, guild_members: 2, guild_moderation: 4,
    guild_emojis_and_stickers: 8, guild_webhooks: 32,
    guild_invites: 64, guild_voice_states: 128,
    guild_presences: 256, guild_messages: 512,
    guild_reactions: 1024, guild_typing: 2048,
    direct_messages: 4096, message_content: 32768,
    guild_scheduled_events: 65536,
    auto_moderation_configuration: 1048576,
    auto_moderation_execution: 2097152,
  };
  const intentMap = {};
  for (const [name, bit] of Object.entries(intentBits)) {
    const key = {
      guilds: "Guilds", guild_members: "GuildMembers",
      guild_moderation: "GuildModeration",
      guild_emojis_and_stickers: "GuildEmojisAndStickers",
      guild_webhooks: "GuildWebhooks",
      guild_invites: "GuildInvites",
      guild_voice_states: "GuildVoiceStates",
      guild_presences: "GuildPresences",
      guild_messages: "GuildMessages",
      guild_reactions: "GuildMessageReactions",
      guild_typing: "GuildMessageTyping",
      direct_messages: "DirectMessages",
      message_content: "MessageContent",
      guild_scheduled_events: "GuildScheduledEvents",
      auto_moderation_configuration:
        "AutoModerationConfiguration",
      auto_moderation_execution: "AutoModerationExecution",
    }[name];
    intentMap[name] = discord.GatewayIntentBits?.[key] ?? bit;
  }
  const intents = [...new Set([
    intentMap.guilds,
    ...(ir.bot.intents ?? []).map((name) => intentMap[name])
      .filter(Boolean),
  ])];
  const partials = discord.Partials
    ? [discord.Partials.Channel, discord.Partials.Message,
       discord.Partials.Reaction, discord.Partials.User,
       discord.Partials.GuildMember].filter((v) => v !== undefined)
    : [1, 3, 4, 0, 2];
  const client = deps.client ?? new discord.Client(
    {intents, partials});
  const state = {current: null, counter: 0, idMap: new Map()};
  // 💡 storeを保持するため実行系は1つを使い回す
  const vm = new IrVm(ir, {
    storePath: deps.storePath ??
      process.env.SABA_IR_STORE_PATH ?? null,
    sharedStorePath: deps.sharedStorePath ??
      process.env.SABA_SHARED_STORE_PATH ?? null,
    environ: deps.environ ?? process.env,
    baseDir,
  });
  vm.host = createDiscordHost({client, vm, state, baseDir});

  const botRecord = (guildObject = null) => ({
    id: client.user?.id ? String(client.user.id) : null,
    ping: Math.round(client.ws?.ping ?? 0),
    uptime: Math.round((client.uptime ?? 0) / 1000),
    permissions: permissionNames(
      guildObject?.members?.me?.permissions?.bitfield),
  });
  const baseContext = ({
    guildObject = null, channelObject = null,
    memberObject = null, userObject = null,
    messageObject = null, extra = {},
  } = {}) => {
    const member = memberRecordOf(memberObject, userObject) ??
      userRecordOf(userObject) ?? userRecordOf(client.user);
    const channel = channelRecordOf(channelObject);
    const message = messageRecordOf(messageObject);
    return {
      bot: botRecord(guildObject),
      guild: guildRecordOf(guildObject),
      member, author: member, user: member,
      channel,
      thread: channel,
      message,
      messages: message ? [message] : [],
      message_count: message ? 1 : 0,
      selected: "", values: [], selected_count: 0,
      selected_items: [], selected_ids: [],
      emoji: {id: null, name: ""},
      reaction: {emoji: "", count: 0},
      before: message, after: message,
      invite: null,
      voice: initialVoiceStatus(),
      target: null,
      ...extra,
    };
  };
  const showModal = async (interaction, action) => {
    const components = (action.fields ?? []).map((field) => {
      const preset = action.defaults?.[field.name] ??
        field.default;
      return {type: 1, components: [{
        type: 4,
        custom_id: field.name,
        label: field.label || field.name,
        style: field.style === "paragraph" ? 2 : 1,
        required: Boolean(field.required),
        placeholder: field.placeholder || undefined,
        value: preset ? String(preset) : undefined,
        min_length: field.min_length || undefined,
        max_length: field.max_length || undefined,
      }]};
    });
    await interaction.showModal({
      custom_id: action.modal,
      title: action.title || action.modal,
      components,
    });
  };
  const scheduledReminders = new Set();
  const armReminders = (base, objects) => {
    for (const record of vm.pendingReminders) {
      if (scheduledReminders.has(record.id)) continue;
      scheduledReminders.add(record.id);
      let delay = Number(record.delay_seconds ?? 0) * 1000;
      if (record.at_text) {
        delay = Math.max(0,
          new Date(record.at_text).getTime() - Date.now());
      }
      const timer = setTimeout(async () => {
        vm.pendingReminders = vm.pendingReminders
          .filter((r) => r.id !== record.id);
        vm.storeData.__reminders__ = vm.pendingReminders;
        await execute(base, objects, () => {
          vm.runReminder(record.name, record.args ?? [], base);
        });
      }, Math.min(Math.max(delay, 0), 2147483647));
      timer.unref?.();
    }
  };
  // 💡 音声を使うBotだけ、イベント開始時に状態を取り直す
  const usesVoice = /"(join_voice|leave_voice|play|speak|pause_playback|resume_playback|stop_playback|start_recording|stop_recording|tts_speakers|transcribe_file|delete_recording|playback_end|recording_end|transcription)"/.test(
    JSON.stringify(ir));
  const refreshVoiceStatus = async (base) => {
    if (!usesVoice) return;
    const guildId = base.guild?.id;
    if (!guildId || !/^\d+$/.test(String(guildId))) return;
    try {
      const data = await delegateVoiceAction({
        name: "voice_status", guild_id: String(guildId),
        channel_id: null, args: [], options: {},
      }, {environ: deps.environ ?? process.env,
        fetchImpl: deps.fetchImpl ?? globalThis.fetch});
      vm.updateVoiceStatus(String(guildId), data.status);
    } catch {
      // 💡 取得できない場合は写しを保つ。音声操作の時点で
      // 💡 サイドカーのエラーとして明示する
    }
  };
  const execute = async (base, objects, run,
      interaction = null, message = null) => {
    await refreshVoiceStatus(base);
    vm.actions = [];
    state.current = {...objects, base};
    try {
      run();
    } catch (error) {
      log.error?.(error.message);
    }
    await executeDiscordActions({
      client, vm, actions: vm.actions, base, objects,
      interaction, message, state, baseDir, showModal, log,
      environ: deps.environ ?? process.env,
      fetchImpl: deps.fetchImpl ?? globalThis.fetch,
    });
    armReminders(base, objects);
  };
  const hasHandler = (event) =>
    (ir.handlers ?? []).some((handler) => handler.event === event);
  const noticeFor = (cmd, actor) =>
    commandNotice(ir, cmd, actor, cooldowns);
  const interactionActor = (interaction) => ({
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
    botPermissions: interaction.appPermissions?.bitfield ?? null,
  });

  client.once("ready", async () => {
    const guildObject = cacheValues(client.guilds?.cache)[0] ??
      null;
    const channelObject = guildObject?.systemChannel ??
      cacheValues(guildObject?.channels?.cache)
        .find((channel) => channel.type === 0) ?? null;
    const base = baseContext({guildObject, channelObject});
    await execute(base, {guildObject, channelObject}, () => {
      vm.runHandler("ready", base);
    });
    const plan = registrationPlan(ir);
    try {
      await client.application?.commands?.set?.(plan.global);
    } catch (error) {
      log.error?.(`コマンド登録に失敗しました: ${error.message}`);
    }
    // 💡 サーバー限定コマンドは指定サーバーへだけ登録する
    for (const [guildId, commands] of
        Object.entries(plan.guilds)) {
      try {
        await client.application?.commands?.set?.(
          commands, guildId);
      } catch (error) {
        log.error?.(
          `サーバー ${guildId} へのコマンド登録に` +
          `失敗しました: ${error.message}`);
      }
    }
    // 💡 音声イベント取得。再生・録音・文字起こしの完了で
    // 💡 ハンドラを起動する（stop_recording応答では起動しない）
    if (["playback_end", "recording_end", "transcription"]
        .some((event) => hasHandler(event))) {
      let since = 0;
      const poll = async () => {
        try {
          const data = await fetchVoiceEvents(since, {
            environ: deps.environ ?? process.env,
            fetchImpl: deps.fetchImpl ?? globalThis.fetch,
            waitSeconds: 20,
          });
          since = data.next_seq ?? since;
          for (const event of data.events ?? []) {
            if (!hasHandler(event.event)) continue;
            const guildObject = client.guilds?.cache?.get?.(
              String(event.guild_id)) ?? null;
            const channelObject = event.channel_id
              ? client.channels?.cache?.get?.(
                  String(event.channel_id)) ?? null
              : null;
            const extra = {};
            if (event.track) extra.track = event.track;
            if (event.recording) {
              extra.recording = event.recording;
            }
            if (event.transcript) {
              extra.transcript = event.transcript;
            }
            const ctx = baseContext(
              {guildObject, channelObject, extra});
            await execute(ctx, {guildObject, channelObject},
              () => vm.runHandler(event.event, ctx));
          }
        } catch (error) {
          log.error?.(error.message);
          await new Promise((resolve) =>
            setTimeout(resolve, 5000));
        }
        const timer = setTimeout(poll, 0);
        timer.unref?.();
      };
      const timer = setTimeout(poll, 0);
      timer.unref?.();
    }
    // 💡 定時実行。per_guildは参加サーバーごとに文脈を作る
    for (const sc of ir.schedules ?? []) {
      const fire = async () => {
        const guilds = sc.per_guild
          ? cacheValues(client.guilds?.cache)
          : [cacheValues(client.guilds?.cache)[0] ?? null];
        for (const guild of guilds) {
          const channel = guild?.systemChannel ??
            cacheValues(guild?.channels?.cache)
              .find((row) => row.type === 0) ?? null;
          const ctx = baseContext(
            {guildObject: guild, channelObject: channel});
          await execute(ctx,
            {guildObject: guild, channelObject: channel},
            () => vm.runSchedule(sc.name, ctx));
        }
      };
      if (sc.kind === "interval" && sc.interval_seconds > 0) {
        const timer = setInterval(fire,
          sc.interval_seconds * 1000);
        timer.unref?.();
      } else if (sc.kind === "daily" && sc.time) {
        const [hh, mm] = sc.time.split(":").map(Number);
        const arm = () => {
          const now = new Date();
          const next = new Date(now);
          next.setHours(hh, mm || 0, 0, 0);
          if (next <= now) next.setDate(next.getDate() + 1);
          const timer = setTimeout(() => { fire(); arm(); },
            next - now);
          timer.unref?.();
        };
        arm();
      }
    }
  });

  client.on("messageCreate", async (message) => {
    if (message.author?.bot) return;
    const objects = {guildObject: message.guild ?? null,
      channelObject: message.channel ?? null,
      messageObject: message};
    const base = baseContext({...objects,
      memberObject: message.member ?? null,
      userObject: message.author});
    await execute(base, objects, () => {
      vm.runHandler("message", base);
      // 💡 プレフィックスコマンドは宣言した接頭辞と名前・別名だけ受ける
      for (const cmd of ir.prefix_commands ?? []) {
        const prefix = cmd.prefix ?? ir.bot.prefix ?? "";
        if (!prefix || !message.content?.startsWith(prefix)) {
          continue;
        }
        const rest = message.content.slice(prefix.length).trim();
        const [name, ...parts] = rest.split(/\s+/);
        if (name !== cmd.name &&
            !(cmd.aliases ?? []).includes(name)) continue;
        const options = {};
        (cmd.options ?? []).forEach((opt, i) => {
          options[opt.name] = i === cmd.options.length - 1
            ? parts.slice(i).join(" ") : parts[i];
        });
        const notice = noticeFor(cmd, {
          userId: message.author.id,
          guildId: message.guildId ?? "",
          channelId: message.channelId,
          context: message.guildId ? "guild" : "bot_dm",
          installUser: false,
          permissions:
            message.member?.permissions?.bitfield ?? null,
          botPermissions:
            message.guild?.members?.me?.permissions?.bitfield ??
            null,
        });
        if (notice) {
          vm.actions.push({kind: "reply", text: notice,
            ephemeral: true, payload: {}});
          break;
        }
        vm.runPrefixCommand(name, options, base);
        break;
      }
    }, null, message);
  });

  // 📌 Gatewayイベント配線
  const eventContext = (guildObject, extra = {},
      channelObject = null, memberObject = null,
      userObject = null, messageObject = null) => {
    const objects = {guildObject: guildObject ?? null,
      channelObject, messageObject};
    const base = baseContext({guildObject, channelObject,
      memberObject, userObject, messageObject, extra});
    return {base, objects};
  };
  const onEvent = (discordEvent, sabaEvent, build) => {
    client.on(discordEvent, async (...args) => {
      if (!hasHandler(sabaEvent)) return;
      try {
        const {base, objects, message = null} =
          await build(...args);
        await execute(base, objects, () => {
          vm.runHandler(sabaEvent, base);
        }, null, message);
      } catch (error) {
        log.error?.(error.message);
      }
    });
  };
  onEvent("guildCreate", "guild_join", (guild) =>
    eventContext(guild));
  onEvent("guildDelete", "guild_leave", (guild) =>
    eventContext(guild));
  onEvent("guildMemberAdd", "member_join", (member) =>
    eventContext(member.guild, {}, null, member, member.user));
  onEvent("guildMemberRemove", "member_leave", (member) =>
    eventContext(member.guild, {}, null, member, member.user));
  onEvent("guildMemberUpdate", "member_update",
    (before, after) => eventContext(after.guild, {
      before: memberRecordOf(before),
      after: memberRecordOf(after),
    }, null, after, after.user));
  onEvent("messageUpdate", "message_edit",
    async (before, after) => {
      const full = after.partial
        ? await after.fetch?.().catch(() => after) : after;
      return {...eventContext(full.guild, {
        before: messageRecordOf(before),
        after: messageRecordOf(full),
      }, full.channel, full.member, full.author, full),
      message: full};
    });
  onEvent("messageDelete", "message_delete", (message) => ({
    ...eventContext(message.guild, {}, message.channel,
      message.member, message.author, message),
    message}));
  onEvent("messageDeleteBulk", "message_bulk_delete",
    (messages, channel) => {
      const rows = cacheValues(messages).map(messageRecordOf);
      return eventContext(channel.guild, {
        messages: rows, message_count: rows.length,
        message: rows[0] ?? null,
      }, channel);
    });
  onEvent("voiceStateUpdate", "voice_state", (before, after) => {
    const stateOf = (stateRow) => ({
      channel: stateRow?.channel
        ? channelRecordOf(stateRow.channel) : null,
      self_mute: Boolean(stateRow?.selfMute),
      self_deaf: Boolean(stateRow?.selfDeaf),
      mute: Boolean(stateRow?.mute),
      deaf: Boolean(stateRow?.deaf),
      streaming: Boolean(stateRow?.streaming),
      video: Boolean(stateRow?.selfVideo),
      suppress: Boolean(stateRow?.suppress),
      requested_to_speak_at:
        stateRow?.requestToSpeakTimestamp
          ? new Date(stateRow.requestToSpeakTimestamp)
            .toISOString() : "",
    });
    return eventContext(after.guild, {
      before: stateOf(before),
      after: stateOf(after),
      channel: stateOf(after).channel,
    }, after.channel ?? before.channel, after.member,
    after.member?.user);
  });
  onEvent("threadCreate", "thread_create", (thread) =>
    eventContext(thread.guild, {}, thread));
  onEvent("threadDelete", "thread_delete", (thread) =>
    eventContext(thread.guild, {}, thread));
  onEvent("threadUpdate", "thread_update", (before, after) =>
    eventContext(after.guild, {
      before: channelRecordOf(before),
      after: channelRecordOf(after),
    }, after));
  onEvent("threadMembersUpdate", "thread_member_join",
    (added, removed, thread) => eventContext(thread.guild, {
      member: memberRecordOf(cacheValues(added)[0]),
    }, thread));
  onEvent("inviteCreate", "invite_create", (invite) =>
    eventContext(invite.guild,
      {invite: inviteRecordOf(invite)}, invite.channel,
      null, invite.inviter));
  onEvent("inviteDelete", "invite_delete", (invite) =>
    eventContext(invite.guild,
      {invite: inviteRecordOf(invite)}, invite.channel));
  onEvent("channelCreate", "channel_create", (channel) =>
    eventContext(channel.guild, {}, channel));
  onEvent("channelDelete", "channel_delete", (channel) =>
    eventContext(channel.guild, {}, channel));
  onEvent("channelUpdate", "channel_update", (before, after) =>
    eventContext(after.guild, {
      before: channelRecordOf(before),
      after: channelRecordOf(after),
    }, after));
  onEvent("guildRoleCreate", "role_create", (role) =>
    eventContext(role.guild, {role: roleRecordOf(role)}));
  onEvent("guildRoleDelete", "role_delete", (role) =>
    eventContext(role.guild, {role: roleRecordOf(role)}));
  onEvent("guildRoleUpdate", "role_update", (before, after) =>
    eventContext(after.guild, {
      role: roleRecordOf(after),
      before: roleRecordOf(before),
      after: roleRecordOf(after),
    }));
  const reactionBuild = async (reaction, user) => {
    const full = reaction.partial
      ? await reaction.fetch?.().catch(() => reaction) : reaction;
    const message = full.message;
    const guild = message?.guild ?? null;
    const member = guild?.members?.cache?.get?.(user.id) ?? null;
    return {...eventContext(guild, {
      emoji: emojiRecordOf(full.emoji),
      reaction: {emoji: full.emoji?.name ?? "",
        count: full.count ?? 0},
    }, message?.channel ?? null, member, user, message),
    message};
  };
  onEvent("messageReactionAdd", "reaction_add", reactionBuild);
  onEvent("messageReactionRemove", "reaction_remove",
    reactionBuild);
  onEvent("guildEmojiCreate", "emoji_update", (emoji) =>
    eventContext(emoji.guild, {emoji: emojiRecordOf(emoji)}));
  onEvent("guildEmojiDelete", "emoji_update", (emoji) =>
    eventContext(emoji.guild, {emoji: emojiRecordOf(emoji)}));
  onEvent("guildEmojiUpdate", "emoji_update", (before, after) =>
    eventContext(after.guild, {emoji: emojiRecordOf(after),
      before: emojiRecordOf(before),
      after: emojiRecordOf(after)}));
  onEvent("guildStickerCreate", "sticker_update", (sticker) =>
    eventContext(sticker.guild, {sticker: {
      id: String(sticker.id), name: sticker.name ?? ""}}));
  onEvent("guildStickerDelete", "sticker_update", (sticker) =>
    eventContext(sticker.guild, {sticker: {
      id: String(sticker.id), name: sticker.name ?? ""}}));
  onEvent("guildStickerUpdate", "sticker_update",
    (before, after) => eventContext(after.guild, {sticker: {
      id: String(after.id), name: after.name ?? ""}}));
  onEvent("presenceUpdate", "presence_update",
    (before, after) => eventContext(after?.guild, {
      presence: {status: after?.status ?? "offline"},
    }, null, after?.member, after?.user));
  onEvent("typingStart", "typing_start", (typing) =>
    eventContext(typing.guild, {}, typing.channel,
      typing.member, typing.user));
  onEvent("webhookUpdate", "webhook_update", (channel) =>
    eventContext(channel.guild, {}, channel));
  onEvent("guildScheduledEventCreate", "scheduled_event_create",
    (event) => eventContext(event.guild, {scheduled_event: {
      id: String(event.id), name: event.name ?? ""}}));
  onEvent("guildScheduledEventUpdate", "scheduled_event_update",
    (before, after) => eventContext(after.guild,
      {scheduled_event: {id: String(after.id),
        name: after.name ?? ""}}));
  onEvent("guildScheduledEventDelete", "scheduled_event_delete",
    (event) => eventContext(event.guild, {scheduled_event: {
      id: String(event.id), name: event.name ?? ""}}));
  onEvent("autoModerationRuleCreate", "automod_rule_create",
    (rule) => eventContext(rule.guild, {automod_rule: {
      id: String(rule.id), name: rule.name ?? ""}}));
  onEvent("autoModerationRuleUpdate", "automod_rule_update",
    (before, after) => eventContext(after.guild,
      {automod_rule: {id: String(after.id),
        name: after.name ?? ""}}));
  onEvent("autoModerationRuleDelete", "automod_rule_delete",
    (rule) => eventContext(rule.guild, {automod_rule: {
      id: String(rule.id), name: rule.name ?? ""}}));
  onEvent("autoModerationActionExecution", "automod_execution",
    (execution) => eventContext(execution.guild, {
      automod_execution: {
        rule_id: String(execution.ruleId ?? ""),
        content: execution.content ?? "",
      },
    }, execution.channel ?? null, null, execution.user));
  onEvent("guildAuditLogEntryCreate", "audit_log_create",
    (entry, guild) => eventContext(guild, {audit_log_entry: {
      id: String(entry.id), action: entry.action ?? null,
      target_id: entry.targetId ? String(entry.targetId) : null,
    }}));

  client.on("interactionCreate", async (interaction) => {
    const objects = {guildObject: interaction.guild ?? null,
      channelObject: interaction.channel ?? null,
      messageObject: interaction.message ?? null};
    const base = baseContext({...objects,
      memberObject: interaction.member ?? null,
      userObject: interaction.user,
      messageObject: interaction.message ?? null});
    try {
      if (interaction.isAutocomplete?.()) {
        const path = [interaction.commandName,
          interaction.options.getSubcommandGroup?.(false),
          interaction.options.getSubcommand?.(false)]
          .filter(Boolean).join(" ");
        const cmd = (ir.commands ?? []).find((row) =>
          (row.path ?? [row.name]).join(" ") === path);
        const focused = interaction.options.getFocused?.(true) ??
          {name: "", value: ""};
        const option = (cmd?.options ?? [])
          .find((row) => row.name === focused.name);
        if (!cmd || !option?.autocomplete ||
            noticeFor(cmd, interactionActor(interaction))) {
          await interaction.respond([]);
          return;
        }
        state.current = {...objects, base};
        const rows = vm.runAutocomplete(option.autocomplete,
          [focused.value], base);
        await interaction.respond(autocompleteChoices(rows));
        return;
      }
      if (interaction.isModalSubmit?.()) {
        const values = {};
        for (const [name, field] of
            interaction.fields.fields) {
          values[name] = field.value;
        }
        await execute(base, objects, () => {
          vm.runModal(interaction.customId, values, base);
        }, interaction);
        return;
      }
      const selectKinds = ["isStringSelectMenu",
        "isUserSelectMenu", "isRoleSelectMenu",
        "isChannelSelectMenu", "isMentionableSelectMenu"];
      if (selectKinds.some((kind) => interaction[kind]?.())) {
        const values = (interaction.values ?? []).map(String);
        const items = values.map((value) => {
          const member = interaction.members?.get?.(value);
          if (member) return memberRecordOf(member);
          const user = interaction.users?.get?.(value);
          if (user) return userRecordOf(user);
          const role = interaction.roles?.get?.(value);
          if (role) return roleRecordOf(role);
          const channel = interaction.channels?.get?.(value);
          if (channel) return channelRecordOf(channel);
          return value;
        });
        const first = items[0];
        const selected = first && typeof first === "object"
          ? (first.mention ?? first.id) : (first ?? "");
        const selectBase = {...base, selected, values,
          value: selected, selected_count: items.length,
          selected_items: items, selected_ids: values,
          component: {id: interaction.customId}};
        await execute(selectBase, objects, () => {
          vm.runHandler("select", selectBase,
            interaction.customId);
        }, interaction);
        return;
      }
      if (interaction.isButton?.()) {
        const buttonBase = {...base,
          component: {id: interaction.customId}};
        await execute(buttonBase, objects, () => {
          vm.runHandler("button", buttonBase,
            interaction.customId);
        }, interaction);
        return;
      }
      if (interaction.isContextMenuCommand?.()) {
        const target = interaction.isUserContextMenuCommand()
          ? memberRecordOf(interaction.targetMember,
              interaction.targetUser)
          : messageRecordOf(interaction.targetMessage);
        const menuKind = interaction.isUserContextMenuCommand()
          ? "context_user" : "context_message";
        const menuCmd = (ir.context_menus ?? []).find((row) =>
          row.name === interaction.commandName &&
          row.kind === menuKind);
        const notice = noticeFor(menuCmd,
          interactionActor(interaction));
        if (notice) {
          await interaction.reply({content: notice, flags: 64,
            allowedMentions: {parse: []}});
          return;
        }
        await execute(base, objects, () => {
          vm.runContextMenu(interaction.commandName,
            {...base, target}, menuKind);
        }, interaction);
        return;
      }
      if (!interaction.isChatInputCommand?.()) return;
      const options = {};
      const collect = (data) => {
        for (const option of data ?? []) {
          if (option.options) {
            collect(option.options);
          } else if (option.member || option.user) {
            options[option.name] = memberRecordOf(
              option.member, option.user);
          } else if (option.channel) {
            options[option.name] =
              channelRecordOf(option.channel);
          } else if (option.role) {
            options[option.name] = roleRecordOf(option.role);
          } else if (option.attachment) {
            const file = option.attachment;
            options[option.name] = {id: String(file.id),
              name: file.name ?? "", filename: file.name ?? "",
              url: file.url ?? "", size: file.size ?? 0,
              spoiler: Boolean(file.spoiler)};
          } else {
            options[option.name] = option.value;
          }
        }
      };
      collect(interaction.options.data);
      const path = [interaction.commandName,
        interaction.options.getSubcommandGroup(false),
        interaction.options.getSubcommand(false)]
        .filter(Boolean).join(" ");
      const slashCmd = (ir.commands ?? []).find((row) =>
        (row.path ?? [row.name]).join(" ") === path);
      const notice = noticeFor(slashCmd,
        interactionActor(interaction));
      if (notice) {
        await interaction.reply({content: notice, flags: 64,
          allowedMentions: {parse: []}});
        return;
      }
      await execute(base, objects, () => {
        vm.runCommand(path, options, base);
      }, interaction);
    } catch (error) {
      log.error?.(error.message);
    }
  });
  if (deps.login !== false) {
    await client.login(deps.token ?? process.env.DISCORD_TOKEN);
  }
  return {client, vm, state};
}

// 📌 dry-run入口（再コンパイル生成物からも使う）
// 💡 第2引数は保存先パス文字列、または設定レコード
export function runDryRun(ir, storePath = null) {
  return new IrVm(ir, storePath).runDryRun();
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
    const actions = runDryRun(ir, {
      storePath: process.env.SABA_IR_STORE_PATH || null,
      sharedStorePath:
        process.env.SABA_SHARED_STORE_PATH || null,
    });
    // 💡 標準出力はUTF-8のJSON1行に固定する
    process.stdout.write(`${JSON.stringify(actions)}\n`, "utf-8");
  } else {
    await runDiscord(ir);
  }
}
