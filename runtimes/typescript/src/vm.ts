// 📌 中間表現のTypeScript実行系（VM）
// 💡 意味論とdry-runアクション形式はNode.js実行系
// （runtimes/node/saba-vm.mjs）とそろえる。
// 安全機構: 任意コード実行・無制限ファイル/ネットワーク・
// プロセス起動・環境変数/トークン読み取りの逃げ道は入れない。
// トークンは実接続時にランタイムだけが環境から読む（discord.ts）。
import {existsSync, readFileSync, writeFileSync} from 'node:fs';
import {IR_FORMAT, MAX_STEPS, SUPPORTED_IR_VERSIONS} from './types.js';
import type {
  Action,
  ButtonPayload,
  EmbedPayload,
  HistoryEntry,
  IrContext,
  IrExpr,
  IrPayload,
  IrProgram,
  IrStmt,
  MessageAction,
  MessagePayload,
  ReminderRecord,
  Value,
} from './types.js';

/** IrVmのホスト向け設定。プログラムからは見えない。 */
export interface IrVmOptions {
  /**
   * store・history・未実行リマインダーの保存先ファイル。
   * ホストが指定した場合だけ実行系が読み書きする。
   */
  storePath?: string | null;
}

// 💡 メンション無効化は全実行系で共通の安全側既定値
function neutralizeMentions(text: string, allow: string[] = []): string {
  if (!allow.includes('everyone')) {
    text = text.replaceAll('@everyone', '@ everyone');
  }
  if (!allow.includes('here') && !allow.includes('everyone')) {
    text = text.replaceAll('@here', '@ here');
  }
  return text;
}

class Stop extends Error {}
class Break extends Error {}
class Continue extends Error {}
class ThrowValue extends Error {
  readonly value: Value;
  constructor(value: Value) {
    super('throw');
    this.value = value;
  }
}
class ReturnValue extends Error {
  readonly value: Value;
  constructor(value: Value) {
    super('return');
    this.value = value;
  }
}

// 💡 打ち間違いの候補（近い名前が1件だけある場合）
function suggestion(name: string, candidates: string[]): string {
  const dist = (a: string, b: string): number => {
    const dp: number[][] = Array.from({length: a.length + 1}, (_, i) => [
      i,
      ...Array<number>(b.length).fill(0),
    ]);
    for (let j = 0; j <= b.length; j += 1) dp[0]![j] = j;
    for (let i = 1; i <= a.length; i += 1) {
      for (let j = 1; j <= b.length; j += 1) {
        dp[i]![j] = Math.min(
          dp[i - 1]![j]! + 1,
          dp[i]![j - 1]! + 1,
          dp[i - 1]![j - 1]! + (a[i - 1] === b[j - 1] ? 0 : 1),
        );
      }
    }
    return dp[a.length]![b.length]!;
  };
  const close = [...new Set(candidates)].filter(
    (c) => dist(name, c) <= Math.max(1, name.length / 3),
  );
  return close.length === 1 ? `もしかして ${close[0]} ですか。` : '';
}

// 💡 値の文字列化（Python実行系とそろえる）
function toText(value: Value): string {
  if (value === null || value === undefined) return '';
  return String(value);
}

// 💡 プロトタイプ汚染とコンストラクタ経由の逃げ道を塞ぐ
const FORBIDDEN_KEYS = new Set(['__proto__', 'constructor', 'prototype']);

function isRecord(value: Value): value is Record<string, Value> {
  return typeof value === 'object' && value !== null;
}

function readKey(target: Value, name: string): Value {
  if (target === null || target === undefined) return null;
  if (FORBIDDEN_KEYS.has(name)) return null;
  const value = (target as Record<string, Value>)[name];
  return value ?? null;
}

/**
 * IRの形式と版を確かめる。未知の版は日本語エラーで拒否し、
 * 古い実行系が新しいIRを黙って誤実行しないようにする。
 */
export function parseIr(data: unknown): IrProgram {
  if (!isRecord(data)) {
    throw new Error(
      '中間表現を読めません。saba compile で作り直してください。',
    );
  }
  const ir = data as unknown as IrProgram;
  if (ir.format !== IR_FORMAT) {
    throw new Error(`中間表現の形式が違います: ${String(ir.format)}`);
  }
  if (!SUPPORTED_IR_VERSIONS.includes(ir.version)) {
    throw new Error(
      `中間表現の版に対応していません: ${String(ir.version)}` +
        `（対応: ${SUPPORTED_IR_VERSIONS.join(', ')}）。` +
        'saba compile で作り直してください。',
    );
  }
  return ir;
}

/** IRを実行するVM。アクションを積み、ホストがDiscordへ反映する。 */
export class IrVm {
  readonly ir: IrProgram;
  actions: Action[] = [];
  steps = 0;
  pendingReminders: ReminderRecord[];
  storeData: Record<string, Value>;

  private readonly functions: Map<string, {params: string[]; body: IrStmt[]}>;
  private readonly storePath: string | null;
  private readonly histories: Record<string, HistoryEntry[]>;

  constructor(ir: IrProgram, options: IrVmOptions = {}) {
    this.ir = parseIr(ir);
    this.functions = new Map((this.ir.functions ?? []).map((f) => [f.name, f]));
    // 💡 storeは実行系が保持する。保存先はホスト指定時のみ
    this.storePath = options.storePath ?? null;
    this.storeData = {};
    if (this.storePath && existsSync(this.storePath)) {
      try {
        const parsed: unknown = JSON.parse(
          readFileSync(this.storePath, 'utf-8'),
        );
        if (!isRecord(parsed)) throw new Error('not an object');
        this.storeData = parsed;
      } catch {
        throw new Error(
          'storeの保存ファイルを読めません。' +
            '壊れている場合は退避してから再実行してください。',
        );
      }
    }
    // 💡 履歴と未実行リマインダーもホスト指定ファイルへ残す
    if (!isRecord(this.storeData['__histories__'])) {
      this.storeData['__histories__'] = {};
    }
    this.histories = this.storeData['__histories__'] as Record<
      string,
      HistoryEntry[]
    >;
    if (!Array.isArray(this.storeData['__reminders__'])) {
      this.storeData['__reminders__'] = [];
    }
    this.pendingReminders = this.storeData['__reminders__'] as ReminderRecord[];
  }

  private storeFor(
    scopeName: string,
    context: IrContext,
    memberId: Value = null,
    guildId: Value = null,
  ): Record<string, Value> {
    const decl = (this.ir.stores ?? []).find((st) => st.scope === scopeName);
    if (!decl) {
      throw new Error(
        `${scopeName} のstoreが宣言されていません。` +
          `store ${scopeName} { ... } を追加してください。`,
      );
    }
    const guild = isRecord(context['guild']) ? context['guild'] : null;
    const member = isRecord(context['member']) ? context['member'] : null;
    const author = isRecord(context['author']) ? context['author'] : null;
    const gid = guildId ?? guild?.['id'] ?? 'dry-run-guild';
    const mid =
      memberId ?? member?.['id'] ?? author?.['id'] ?? 'dry-run-member';
    const key =
      scopeName === 'global'
        ? 'global'
        : scopeName === 'guild'
          ? `guild:${String(gid)}`
          : `member:${String(gid)}:${String(mid)}`;
    if (!isRecord(this.storeData[key])) this.storeData[key] = {};
    const bucket = this.storeData[key] as Record<string, Value>;
    for (const f of decl.fields) {
      if (!(f.name in bucket)) {
        bucket[f.name] = f.has_default
          ? structuredClone(f.default ?? null)
          : null;
      }
    }
    return bucket;
  }

  private scope(context: IrContext): Record<string, Value> {
    const scope: Record<string, Value> = {
      ...context,
      __context__: context,
    };
    for (const st of this.ir.stores ?? []) {
      scope[`${st.scope}_store`] = this.storeFor(st.scope, context);
    }
    return scope;
  }

  private saveStore(): void {
    if (this.storePath) {
      writeFileSync(this.storePath, JSON.stringify(this.storeData), 'utf-8');
    }
  }

  /** ready / message / button等のハンドラを実行する。 */
  runHandler(
    event: string,
    context: IrContext,
    targetId: string | null = null,
  ): Action[] {
    for (const handler of this.ir.handlers ?? []) {
      if (handler.event !== event) continue;
      if (targetId !== null && handler.target_id !== targetId) continue;
      this.runBody(handler.body, this.scope(context));
    }
    this.saveStore();
    return this.actions;
  }

  /** モーダル送信ハンドラを実行する。valuesは入力欄の値。 */
  runModal(
    modalId: string,
    values: Record<string, Value>,
    context: IrContext,
  ): Action[] {
    return this.runHandler('modal', {...context, ...values}, modalId);
  }

  /** scheduleを1件実行する。周期実行はホスト側の責務。 */
  runSchedule(name: string, context: IrContext): Action[] {
    const sc = (this.ir.schedules ?? []).find((x) => x.name === name);
    if (!sc) {
      throw new Error(
        `scheduleがありません: ${name}。` +
          suggestion(
            name,
            (this.ir.schedules ?? []).map((x) => x.name),
          ),
      );
    }
    this.runBody(sc.body, this.scope(context));
    this.saveStore();
    return this.actions;
  }

  /** スラッシュコマンドを実行する。nameは"point show"形式も可。 */
  runCommand(
    name: string,
    options: Record<string, Value>,
    context: IrContext,
  ): Action[] {
    const cmd = (this.ir.commands ?? []).find(
      (c) => (c.path ?? [c.name]).join(' ') === name || c.name === name,
    );
    if (!cmd) {
      throw new Error(
        `コマンドがありません: ${name}。` +
          suggestion(
            name,
            (this.ir.commands ?? []).map((c) => (c.path ?? [c.name]).join(' ')),
          ),
      );
    }
    const scope = this.scope(context);
    for (const opt of cmd.options ?? []) {
      if (opt.name in options) scope[opt.name] = options[opt.name];
      else if (opt.has_default) scope[opt.name] = opt.default ?? null;
    }
    this.runBody(cmd.body, scope);
    this.saveStore();
    return this.actions;
  }

  /** コンテキストメニューを実行する。kindはcontext_user等。 */
  runContextMenu(
    name: string,
    context: IrContext,
    kind: string | null = null,
  ): Action[] {
    const cmd = (this.ir.context_menus ?? []).find(
      (c) => c.name === name && (kind === null || c.kind === kind),
    );
    if (!cmd) {
      throw new Error(
        `コンテキストメニューがありません: ${name}。` +
          suggestion(
            name,
            (this.ir.context_menus ?? []).map((c) => c.name),
          ),
      );
    }
    this.runBody(cmd.body, this.scope(context));
    this.saveStore();
    return this.actions;
  }

  /** プレフィックスコマンドを実行する。別名でも引ける。 */
  runPrefixCommand(
    name: string,
    options: Record<string, Value>,
    context: IrContext,
  ): Action[] {
    const cmd = (this.ir.prefix_commands ?? []).find(
      (c) => c.name === name || (c.aliases ?? []).includes(name),
    );
    if (!cmd) {
      const names: string[] = [];
      for (const c of this.ir.prefix_commands ?? []) {
        names.push(c.name, ...(c.aliases ?? []));
      }
      throw new Error(
        `プレフィックスコマンドがありません: ${name}。` +
          suggestion(name, names),
      );
    }
    const scope = this.scope(context);
    for (const opt of cmd.options ?? []) {
      if (opt.name in options) scope[opt.name] = options[opt.name];
      else if (opt.has_default) scope[opt.name] = opt.default ?? null;
    }
    this.runBody(cmd.body, scope);
    this.saveStore();
    return this.actions;
  }

  /** reminder本体を実行する。遅延の管理はホスト側の責務。 */
  runReminder(name: string, args: Value[], context: IrContext): Action[] {
    const decl = (this.ir.reminders ?? []).find((r) => r.name === name);
    if (!decl) {
      throw new Error(
        `reminderがありません: ${name}。` +
          suggestion(
            name,
            (this.ir.reminders ?? []).map((r) => r.name),
          ),
      );
    }
    const scope = this.scope(context);
    (decl.params ?? []).forEach((param, i) => {
      scope[param] = args[i] ?? null;
    });
    this.runBody(decl.body, scope);
    this.saveStore();
    return this.actions;
  }

  private payload(
    payload: IrPayload | null | undefined,
    scope: Record<string, Value>,
  ): MessagePayload | null {
    if (!payload) return null;
    const allow = payload.allow_mentions ?? [];
    const embeds: EmbedPayload[] = (payload.embeds ?? []).map((embed) => {
      const item: Record<string, Value> = {};
      for (const [key, value] of embed.items ?? []) {
        const evaluated = this.expr(value, scope);
        item[key] =
          typeof evaluated === 'string'
            ? neutralizeMentions(evaluated, allow)
            : evaluated;
      }
      // 💡 fieldsはitemsの後に置き、JSONの項目順をNode.js版とそろえる
      (item as EmbedPayload).fields = (embed.fields ?? []).map((f) => ({
        name: neutralizeMentions(toText(this.expr(f.name, scope)), allow),
        value: neutralizeMentions(toText(this.expr(f.value, scope)), allow),
        inline: Boolean(f.inline),
      }));
      return item as EmbedPayload;
    });
    const buttons: ButtonPayload[] = (payload.buttons ?? []).map((button) => ({
      id: button.id,
      label: neutralizeMentions(toText(this.expr(button.label, scope)), allow),
      style: button.style ?? 'primary',
      url: button.url ? this.expr(button.url, scope) : null,
      emoji: button.emoji ? this.expr(button.emoji, scope) : null,
      disabled: Boolean(button.disabled),
      persistent: Boolean(button.persistent),
    }));
    return {
      content: payload.content
        ? neutralizeMentions(toText(this.expr(payload.content, scope)), allow)
        : null,
      embeds,
      buttons,
      timeout: payload.timeout ?? null,
      owner_only: Boolean(payload.owner_only),
      allow_mentions: allow,
      allow_targets: (payload.allow_targets ?? []).map((t) =>
        this.expr(t, scope),
      ),
    };
  }

  private messageAction(
    kind: MessageAction['kind'],
    stmt: {value?: IrExpr | null; payload?: IrPayload | null},
    scope: Record<string, Value>,
  ): MessageAction {
    const payload = this.payload(stmt.payload, scope);
    const text =
      payload?.content ??
      (stmt.value
        ? neutralizeMentions(
            toText(this.expr(stmt.value, scope)),
            payload?.allow_mentions ?? [],
          )
        : '');
    const action: MessageAction = {kind, text};
    if (payload) {
      action.payload = payload;
      action.embeds = payload.embeds;
      action.buttons = payload.buttons;
    }
    return action;
  }

  private runBody(body: IrStmt[], scope: Record<string, Value>): void {
    try {
      for (const stmt of body) this.stmt(stmt, scope);
    } catch (e) {
      if (!(e instanceof Stop)) throw e;
    }
  }

  // 💡 命令数上限。ループの周回も数え、空のwhileでも止める
  private countStep(line: number | undefined): void {
    this.steps += 1;
    if (this.steps > MAX_STEPS) {
      throw new Error(
        `実行が長すぎるため止めました（命令数上限 ${MAX_STEPS}）。` +
          `ループの条件を確認してください。（${line ?? 1}行目）`,
      );
    }
  }

  private stmt(stmt: IrStmt, scope: Record<string, Value>): void {
    this.countStep(stmt.line);
    switch (stmt.op) {
      case 'reply': {
        const action = this.messageAction('reply', stmt, scope);
        action.ephemeral = Boolean(stmt.ephemeral);
        this.actions.push(action);
        break;
      }
      case 'log':
        this.actions.push({
          kind: 'log',
          text: toText(this.expr(stmt.value, scope)),
          level: stmt.level ?? 'info',
        });
        break;
      case 'if': {
        const branch = this.expr(stmt.condition, scope) ? stmt.then : stmt.else;
        for (const s of branch) this.stmt(s, scope);
        break;
      }
      case 'let':
        scope[stmt.name] = this.expr(stmt.value, scope);
        break;
      case 'assign':
        scope[stmt.name] = this.applyAssign(
          scope[stmt.name],
          this.expr(stmt.value, scope),
          stmt.assign_op ?? '=',
        );
        break;
      case 'assign_property': {
        const target = this.expr(stmt.target, scope);
        if (!isRecord(target) || FORBIDDEN_KEYS.has(stmt.name)) {
          throw new Error(
            '保存先が見つかりません。storeの項目へ代入してください。',
          );
        }
        target[stmt.name] = this.applyAssign(
          target[stmt.name],
          this.expr(stmt.value, scope),
          stmt.assign_op ?? '=',
        );
        break;
      }
      case 'reset': {
        const target = this.expr(stmt.target.target, scope);
        let fallback: Value = null;
        for (const st of this.ir.stores ?? []) {
          for (const f of st.fields) {
            if (f.name === stmt.target.name && f.has_default) {
              fallback = structuredClone(f.default ?? null);
            }
          }
        }
        if (isRecord(target) && !FORBIDDEN_KEYS.has(stmt.target.name)) {
          target[stmt.target.name] = fallback;
        }
        break;
      }
      case 'show_modal': {
        const modal = (this.ir.modals ?? []).find((m) => m.id === stmt.modal);
        if (!modal) {
          throw new Error(
            `モーダルがありません: ${stmt.modal}。` +
              suggestion(
                stmt.modal,
                (this.ir.modals ?? []).map((m) => m.id),
              ),
          );
        }
        this.actions.push({
          kind: 'show_modal',
          modal: stmt.modal,
          title: modal.title ?? '',
          fields: modal.fields ?? [],
          defaults: stmt.defaults ? this.expr(stmt.defaults, scope) : null,
        });
        break;
      }
      case 'send': {
        const channel = this.expr(stmt.channel, scope);
        const action = this.messageAction('send', stmt, scope);
        action.channel = isRecord(channel)
          ? (channel['id'] ?? channel['name'])
          : toText(channel);
        this.actions.push(action);
        break;
      }
      case 'update':
      case 'followup': {
        const action = this.messageAction(stmt.op, stmt, scope);
        action.ephemeral = Boolean(stmt.ephemeral);
        this.actions.push(action);
        break;
      }
      case 'remind': {
        const record: ReminderRecord = {
          id: String(this.pendingReminders.length + 1),
          name: stmt.name,
          args: (stmt.args ?? []).map((a) => this.expr(a, scope)),
          delay_seconds: stmt.delay_seconds
            ? this.expr(stmt.delay_seconds, scope)
            : null,
          at_text: stmt.at_text ? this.expr(stmt.at_text, scope) : null,
        };
        this.pendingReminders.push(record);
        this.actions.push({kind: 'remind', ...record});
        break;
      }
      case 'defer':
        this.actions.push({
          kind: 'defer',
          ephemeral: Boolean(stmt.ephemeral),
          thinking: Boolean(stmt.thinking),
        });
        break;
      case 'disable_components':
        this.actions.push({kind: 'disable_components'});
        break;
      case 'break':
        throw new Break();
      case 'continue':
        throw new Continue();
      case 'throw':
        throw new ThrowValue(this.expr(stmt.value, scope));
      case 'try':
        try {
          for (const st of stmt.body) this.stmt(st, scope);
        } catch (e) {
          if (
            e instanceof Stop ||
            e instanceof ReturnValue ||
            e instanceof Break ||
            e instanceof Continue ||
            !stmt.has_catch
          ) {
            throw e;
          }
          if (stmt.catch_name) {
            scope[stmt.catch_name] =
              e instanceof ThrowValue
                ? e.value
                : String(e instanceof Error ? e.message : e);
          }
          for (const st of stmt.catch_body) this.stmt(st, scope);
        } finally {
          for (const st of stmt.finally_body ?? []) {
            this.stmt(st, scope);
          }
        }
        break;
      case 'stop':
        throw new Stop();
      case 'return':
        throw new ReturnValue(stmt.value ? this.expr(stmt.value, scope) : null);
      case 'for': {
        const iterable = this.expr(stmt.iterable, scope);
        const entries: Array<[string, Value]> | Value[] = Array.isArray(
          iterable,
        )
          ? iterable
          : Object.entries(isRecord(iterable) ? iterable : {});
        for (const item of entries) {
          this.countStep(stmt.line);
          if (Array.isArray(iterable)) {
            scope[stmt.name] = item;
          } else {
            const [key, value] = item as [string, Value];
            scope[stmt.name] = key;
            if (stmt.value_name) scope[stmt.value_name] = value;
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
      case 'while':
        while (this.expr(stmt.condition, scope)) {
          this.countStep(stmt.line);
          try {
            for (const st of stmt.body) this.stmt(st, scope);
          } catch (e) {
            if (e instanceof Break) break;
            if (!(e instanceof Continue)) throw e;
          }
        }
        break;
      case 'expr':
        this.expr(stmt.value, scope);
        break;
      default: {
        const unknown = stmt as {op: string; line?: number};
        throw new Error(
          `中間表現の命令に対応していません: ${unknown.op}` +
            `（${unknown.line ?? 1}行目）`,
        );
      }
    }
  }

  private applyAssign(current: Value, value: Value, op: string): Value {
    if (op === '=') return value;
    const base = (current ?? 0) as number;
    const operand = value as number;
    if (op === '+=') return base + operand;
    if (op === '-=') return base - operand;
    if (op === '*=') return base * operand;
    if (op === '/=') return base / operand;
    throw new Error(`代入演算子に対応していません: ${op}`);
  }

  private expr(expr: IrExpr, scope: Record<string, Value>): Value {
    switch (expr.kind) {
      case 'literal':
        return expr.value;
      case 'template':
        return expr.parts
          .map((p) => (typeof p === 'string' ? p : toText(this.expr(p, scope))))
          .join('');
      case 'var':
        if (!(expr.name in scope)) {
          throw new Error(
            `知らない名前です: ${expr.name}。` +
              suggestion(
                expr.name,
                Object.keys(scope).filter((k) => !k.startsWith('__')),
              ) +
              `（${expr.line ?? 1}行目）`,
          );
        }
        return scope[expr.name];
      case 'record':
        return Object.fromEntries(
          expr.items.map(([k, v]) => [k, this.expr(v, scope)]),
        );
      case 'method': {
        const target = this.expr(expr.target, scope);
        const args = expr.args.map((a) => this.expr(a, scope));
        // 💡 ホストが明示的に渡した自前の関数だけ呼ぶ。
        // guild.channel("名前")等はdry-runでは名前を保持する
        if (
          isRecord(target) &&
          !FORBIDDEN_KEYS.has(expr.name) &&
          Object.hasOwn(target, expr.name) &&
          typeof target[expr.name] === 'function'
        ) {
          const fn = target[expr.name] as (...args: Value[]) => Value;
          return fn(...args);
        }
        const label = args.length ? toText(args[0]) : expr.name;
        return {id: label, name: label, kind: expr.name};
      }
      case 'property': {
        const target = this.expr(expr.target, scope);
        return readKey(target, expr.name);
      }
      case 'unary': {
        const value = this.expr(expr.operand, scope);
        if (expr.op === 'not') return !value;
        if (expr.op === 'exists') {
          return value !== null && value !== undefined;
        }
        return -(value as number);
      }
      case 'binary':
        return this.binary(expr, scope);
      case 'list':
        return expr.items.map((i) => this.expr(i, scope));
      case 'index': {
        const target = this.expr(expr.target, scope);
        const index = this.expr(expr.index, scope);
        if (target === null || target === undefined) return null;
        if (typeof index === 'string' && FORBIDDEN_KEYS.has(index)) {
          return null;
        }
        return (target as Record<string, Value>)[String(index)] ?? null;
      }
      case 'call':
        return this.call(expr, scope);
      default: {
        const unknown = expr as {kind: string; line?: number};
        throw new Error(
          `中間表現の式に対応していません: ${unknown.kind}` +
            `（${unknown.line ?? 1}行目）`,
        );
      }
    }
  }

  private binary(
    expr: {op: string; left: IrExpr; right: IrExpr},
    scope: Record<string, Value>,
  ): Value {
    if (expr.op === 'and') {
      return (
        Boolean(this.expr(expr.left, scope)) &&
        Boolean(this.expr(expr.right, scope))
      );
    }
    if (expr.op === 'or') {
      return (
        Boolean(this.expr(expr.left, scope)) ||
        Boolean(this.expr(expr.right, scope))
      );
    }
    const left = this.expr(expr.left, scope);
    const right = this.expr(expr.right, scope);
    const l = left as number;
    const r = right as number;
    switch (expr.op) {
      case '==':
        return left === right;
      case '!=':
        return left !== right;
      case '<':
        return l < r;
      case '<=':
        return l <= r;
      case '>':
        return l > r;
      case '>=':
        return l >= r;
      case '+':
        return l + r;
      case '-':
        return l - r;
      case '*':
        return l * r;
      case '/':
        return l / r;
      case '%':
        return l % r;
      case 'contains':
        return (left as {includes: (v: Value) => boolean}).includes(right);
      case 'in': {
        const container = right as {
          includes?: (v: Value) => boolean;
        } | null;
        return (
          container?.includes?.(left) ??
          Object.hasOwn(isRecord(right) ? right : {}, String(left))
        );
      }
      default:
        throw new Error(`中間表現の演算子に対応していません: ${expr.op}`);
    }
  }

  private call(
    expr: {name: string; args: IrExpr[]},
    scope: Record<string, Value>,
  ): Value {
    const args = expr.args.map((a) => this.expr(a, scope));
    if (expr.name === 'append' && args.length === 2) {
      (args[0] as Value[]).push(args[1]);
      return null;
    }
    if ((expr.name === 'len' || expr.name === 'count') && args.length === 1) {
      const target = args[0] as {length?: number};
      return target.length ?? Object.keys(args[0] as object).length;
    }
    if (
      (expr.name === 'member_store_for' || expr.name === 'guild_store_for') &&
      args.length === 1
    ) {
      const target = args[0];
      const tid = isRecord(target) ? target['id'] : target;
      const context = isRecord(scope['__context__'])
        ? (scope['__context__'] as IrContext)
        : {};
      return expr.name === 'member_store_for'
        ? this.storeFor('member', context, tid)
        : this.storeFor('guild', context, null, tid);
    }
    if (expr.name === 'text' && args.length === 1) {
      return toText(args[0]);
    }
    if (expr.name === 'number' && args.length === 1) {
      return Number(args[0]);
    }
    if (expr.name === 'integer' && args.length === 1) {
      return Math.trunc(Number(args[0]));
    }
    if (expr.name === 'append_record' && args.length === 3) {
      const [historyName, member, record] = args;
      const decl = (this.ir.histories ?? []).find(
        (h) => h.name === historyName,
      );
      if (!decl) {
        throw new Error(`履歴 ${String(historyName)} が宣言されていません。`);
      }
      const key = String(historyName);
      const entries = (this.histories[key] ??= []);
      entries.push({
        member_id: isRecord(member) ? member['id'] : member,
        record: structuredClone(record),
      });
      const limit = decl.limit || 10000;
      entries.splice(0, Math.max(0, entries.length - limit));
      return null;
    }
    if (
      (expr.name === 'recent_records' || expr.name === 'count_records') &&
      args.length >= 1
    ) {
      const historyName = String(args[0]);
      let member: Value = args[2] ?? null;
      if (expr.name === 'count_records' && args.length === 2) {
        member = args[1];
      }
      const memberId = isRecord(member) ? member['id'] : member;
      const entries = (this.histories[historyName] ?? []).filter(
        (e) => member === null || e.member_id === memberId,
      );
      if (expr.name === 'count_records') return entries.length;
      const limit = Number(args[1] ?? 20);
      return entries
        .slice(-limit)
        .reverse()
        .map((e) => structuredClone(e.record));
    }
    if (expr.name === 'reminder_count' && args.length === 0) {
      return this.pendingReminders.length;
    }
    if (expr.name === 'schedule_reminder' && args.length >= 2) {
      const decl = (this.ir.reminders ?? []).find((r) => r.name === args[0]);
      if (!decl) {
        throw new Error(`reminder ${String(args[0])} が宣言されていません。`);
      }
      const values = isRecord(args[2]) ? args[2] : {};
      const record: ReminderRecord = {
        id: String(this.pendingReminders.length + 1),
        name: String(args[0]),
        args: (decl.params ?? []).map((p) => values[p] ?? null),
        delay_seconds: args[1],
        at_text: null,
      };
      this.pendingReminders.push(record);
      return record.id;
    }
    if (expr.name === 'cancel_reminder' && args.length === 1) {
      const before = this.pendingReminders.length;
      this.pendingReminders = this.pendingReminders.filter(
        (r) => String(r.id) !== String(args[0]),
      );
      this.storeData['__reminders__'] = this.pendingReminders;
      return this.pendingReminders.length !== before;
    }
    if (expr.name === 'list_reminders' && args.length === 0) {
      return structuredClone(this.pendingReminders);
    }
    const fn = this.functions.get(expr.name);
    if (fn) {
      const inner: Record<string, Value> = {...scope};
      fn.params.forEach((p, i) => {
        inner[p] = args[i] ?? null;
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
        suggestion(expr.name, [
          'append',
          'len',
          'count',
          'text',
          'number',
          'integer',
          'member_store_for',
          'guild_store_for',
          'append_record',
          'recent_records',
          'count_records',
          'reminder_count',
          'schedule_reminder',
          'cancel_reminder',
          'list_reminders',
          ...this.functions.keys(),
        ]) +
        'Python版ではそのまま実行できます。',
    );
  }
}
