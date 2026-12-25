// 📌 中間表現のNode.js実行系
// Java方式: .sabaを一度IR（JSON）へコンパイルし、
// この実行系がIRを読んで discord.js へ接続する。
// 使い方:
//   node saba-vm.mjs bot.ir.json --dry-run
//   DISCORD_TOKEN=... node saba-vm.mjs bot.ir.json
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const IR_FORMAT = "sabalang-ir";
const IR_VERSION = 1;
// 💡 安全機構: 命令数上限とメンション無効化は全実行系で共通
const MAX_STEPS = 10000;
function neutralizeMentions(text) {
  return text.replaceAll("@everyone", "@ everyone")
    .replaceAll("@here", "@ here");
}

class Stop extends Error {}
class ReturnValue extends Error {
  constructor(value) { super("return"); this.value = value; }
}

// 💡 値の文字列化（Python実行系とそろえる）
function toText(value) {
  if (value === null || value === undefined) return "";
  return String(value);
}

export class IrVm {
  constructor(ir) {
    if (ir.format !== IR_FORMAT) {
      throw new Error(`中間表現の形式が違います: ${ir.format}`);
    }
    if (ir.version !== IR_VERSION) {
      throw new Error(`中間表現の版に対応していません: ${ir.version}`);
    }
    this.ir = ir;
    this.actions = [];
    this.steps = 0;
    this.functions = new Map(
      (ir.functions ?? []).map((f) => [f.name, f]));
  }

  runHandler(event, context) {
    for (const handler of this.ir.handlers ?? []) {
      if (handler.event === event) {
        this.runBody(handler.body, { ...context });
      }
    }
    return this.actions;
  }

  runCommand(name, options, context) {
    const cmd = (this.ir.commands ?? []).find((c) => c.name === name);
    if (!cmd) throw new Error(`コマンドがありません: ${name}`);
    const scope = { ...context };
    for (const opt of cmd.options) {
      if (opt.name in options) scope[opt.name] = options[opt.name];
      else if (opt.has_default) scope[opt.name] = opt.default;
    }
    this.runBody(cmd.body, scope);
    return this.actions;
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
      case "reply":
        this.actions.push({
          kind: "reply",
          text: neutralizeMentions(toText(this.expr(stmt.value, scope))),
          ephemeral: Boolean(stmt.ephemeral),
        });
        break;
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
      case "assign": {
        const value = this.expr(stmt.value, scope);
        scope[stmt.name] = stmt.assign_op === "+="
          ? (scope[stmt.name] ?? 0) + value : value;
        break;
      }
      case "stop": throw new Stop();
      case "return":
        throw new ReturnValue(
          stmt.value ? this.expr(stmt.value, scope) : null);
      case "for":
        for (const item of this.expr(stmt.iterable, scope)) {
          scope[stmt.name] = item;
          for (const s of stmt.body) this.stmt(s, scope);
        }
        break;
      case "while":
        while (this.expr(stmt.condition, scope)) {
          for (const s of stmt.body) this.stmt(s, scope);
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

  expr(expr, scope) {
    switch (expr.kind) {
      case "literal": return expr.value;
      case "template":
        return expr.parts.map((p) =>
          typeof p === "string" ? p : toText(this.expr(p, scope))
        ).join("");
      case "var":
        if (!(expr.name in scope)) {
          throw new Error(`知らない名前です: ${expr.name}` +
            `（${expr.line ?? 1}行目）`);
        }
        return scope[expr.name];
      case "property": {
        const target = this.expr(expr.target, scope);
        return target?.[expr.name] ?? null;
      }
      case "unary": {
        const value = this.expr(expr.operand, scope);
        return expr.op === "not" ? !value : -value;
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
    if (expr.name === "len" && args.length === 1) {
      return args[0].length;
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
      `中間表現の組み込みに対応していません: ${expr.name}`);
  }
}

// 📌 discord.js接続（実接続時のみ読み込む）
async function runDiscord(ir) {
  const { Client, GatewayIntentBits } = await import("discord.js");
  const intentMap = {
    guilds: GatewayIntentBits.Guilds,
    guild_messages: GatewayIntentBits.GuildMessages,
    direct_messages: GatewayIntentBits.DirectMessages,
    message_content: GatewayIntentBits.MessageContent,
    guild_members: GatewayIntentBits.GuildMembers,
  };
  const intents = (ir.bot.intents ?? [])
    .map((name) => intentMap[name]).filter(Boolean);
  const client = new Client({ intents });
  const context = (extra) => ({
    bot: { ping: Math.round(client.ws.ping), uptime: 0 },
    ...extra,
  });
  client.once("ready", async () => {
    const vm = new IrVm(ir);
    vm.runHandler("ready", context({}));
    for (const a of vm.actions) console.log(a.text);
    // 💡 スラッシュコマンドを登録する
    await client.application.commands.set(
      (ir.commands ?? []).map((c) => ({
        name: c.name, description: c.description || c.name,
        options: c.options.map((o) => ({
          name: o.name, description: o.description || o.name,
          type: { string: 3, integer: 4, boolean: 5,
                  number: 10 }[o.type] ?? 3,
          required: Boolean(o.required),
        })),
      })));
  });
  client.on("messageCreate", async (message) => {
    const vm = new IrVm(ir);
    vm.runHandler("message", context({
      message: {
        content: message.content,
        author: { bot: message.author.bot },
      },
      member: { mention: `<@${message.author.id}>` },
      author: { mention: `<@${message.author.id}>` },
    }));
    for (const a of vm.actions) {
      if (a.kind === "reply") await message.reply(a.text);
      else console.log(a.text);
    }
  });
  client.on("interactionCreate", async (interaction) => {
    if (!interaction.isChatInputCommand()) return;
    const options = {};
    for (const o of interaction.options.data) {
      options[o.name] = o.value;
    }
    const vm = new IrVm(ir);
    vm.runCommand(interaction.commandName, options, context({
      member: { mention: `<@${interaction.user.id}>` },
      author: { mention: `<@${interaction.user.id}>` },
    }));
    for (const a of vm.actions) {
      if (a.kind === "reply") {
        await interaction.reply({
          content: a.text, ephemeral: a.ephemeral });
      } else console.log(a.text);
    }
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
    const vm = new IrVm(ir);
    vm.runHandler("ready", { bot: { ping: 0, uptime: 0 } });
    for (const cmd of ir.commands ?? []) {
      const options = {};
      for (const o of cmd.options) {
        if (o.required) options[o.name] = "テスト";
      }
      vm.runCommand(cmd.name, options, {
        bot: { ping: 0, uptime: 0 },
        member: { mention: "@テスト" },
        author: { mention: "@テスト" },
      });
    }
    // 💡 標準出力はUTF-8のJSON1行に固定する
    process.stdout.write(`${JSON.stringify(vm.actions)}\n`, "utf-8");
  } else {
    await runDiscord(ir);
  }
}
