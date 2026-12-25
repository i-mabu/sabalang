// 📌 中間表現のNode.js実行系
// Java方式: .sabaを一度IR（JSON）へコンパイルし、
// この実行系がIRを読んで discord.js へ接続する。
// 使い方:
//   node saba-vm.mjs bot.ir.json --dry-run
//   DISCORD_TOKEN=... node saba-vm.mjs bot.ir.json
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const IR_FORMAT = "sabalang-ir";
const SUPPORTED_IR_VERSIONS = [1, 2, 3];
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
    return {
      content: payload.content
        ? neutralizeMentions(
          toText(this.expr(payload.content, scope)), allow) : null,
      embeds, buttons,
      timeout: payload.timeout ?? null,
      owner_only: Boolean(payload.owner_only),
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
    if (expr.name === "append" && args.length === 2) {
      args[0].push(args[1]);
      return null;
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
        "cancel_reminder", "list_reminders",
        ...this.functions.keys()]) +
      "Python版ではそのまま実行できます。");
  }
}

// 📌 discord.js接続（実接続時のみ読み込む）
async function runDiscord(ir) {
  const { Client, GatewayIntentBits, ModalBuilder,
    TextInputBuilder, TextInputStyle, ActionRowBuilder,
    EmbedBuilder, ButtonBuilder, ButtonStyle } =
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
  const optionJson = (o) => ({
    name: o.name, description: o.description || o.name,
    type: { string: 3, integer: 4, boolean: 5, number: 10,
            user: 6, channel: 7, role: 8, mentionable: 9,
            attachment: 11 }[o.type] ?? 3,
    required: Boolean(o.required),
    choices: (o.choices ?? []).map((c) => ({
      name: c.name, value: c.value })),
  });
  // 💡 command_groupは入れ子のオプションとして登録する
  const commandJson = () => {
    const top = [];
    const byPath = new Map();
    for (const cmd of ir.commands ?? []) {
      const path = cmd.path ?? [cmd.name];
      if (path.length === 1) {
        top.push({ name: cmd.name,
          description: cmd.description || cmd.name,
          options: cmd.options.map(optionJson) });
        continue;
      }
      let parent = byPath.get(path[0]);
      if (!parent) {
        const group = (ir.command_groups ?? [])
          .find((g) => g.name === path[0]);
        parent = { name: path[0],
          description: group?.description || path[0], options: [] };
        byPath.set(path[0], parent);
        top.push(parent);
      }
      const leaf = { name: path[path.length - 1], type: 1,
        description: cmd.description || cmd.name,
        options: cmd.options.map(optionJson) };
      if (path.length === 2) {
        parent.options.push(leaf);
      } else {
        let sub = parent.options.find(
          (o) => o.type === 2 && o.name === path[1]);
        if (!sub) {
          sub = { name: path[1], type: 2,
            description: path[1], options: [] };
          parent.options.push(sub);
        }
        sub.options.push(leaf);
      }
    }
    for (const cmd of ir.context_menus ?? []) {
      top.push({
        name: cmd.name,
        type: cmd.kind === "context_message" ? 3 : 2,
      });
    }
    return top;
  };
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
  const discordPayload = (action) => {
    const payload = { content: action.text || undefined,
      allowedMentions: { parse: [] } };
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
        const payload = { ...discordPayload(a),
          ephemeral: a.ephemeral };
        if (interaction.replied || interaction.deferred) {
          await interaction.followUp(payload);
        } else await interaction.reply(payload);
      } else if (a.kind === "update") {
        await interaction.update(discordPayload(a));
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
    await client.application.commands.set(commandJson());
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
        content: message.content,
        author: { bot: message.author.bot },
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
            content: interaction.targetMessage.content };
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
    vm.runCommand(path, options, base);
    await runActions(interaction, vm.actions, base);
  });
  await client.login(process.env.DISCORD_TOKEN);
}

// 📌 入口
// 💡 パス文字列の単純比較はWindowsのドライブ文字・区切り文字や
// 空白のURL符号化で一致しないため、URLへ変換して比べる
if (process.argv[1] &&
    import.meta.url === pathToFileURL(process.argv[1]).href) {
  const ir = JSON.parse(readFileSync(process.argv[2], "utf-8"));
  if (process.argv.includes("--dry-run")) {
    const vm = new IrVm(ir,
      process.env.SABA_IR_STORE_PATH || null);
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
    // 💡 標準出力はUTF-8のJSON1行に固定する
    process.stdout.write(`${JSON.stringify(vm.actions)}\n`, "utf-8");
  } else {
    await runDiscord(ir);
  }
}
