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
  PollPayload,
  SelectPayload,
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
// 💡 純粋な組み込み（文字列・数値・レコード・リスト）
const PURE_MISSING = Symbol("pure-missing");
function pureBuiltin(name: string, args: Value[]): Value | typeof PURE_MISSING {
  const t = (v: Value): string => toText(v);
  const n = (v: Value): number => Number(v);
  const roundHalf = (v: number, d: number): number => {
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
    case "keys": return args.length === 1 ? Object.keys(args[0] as Record<string, Value>) : PURE_MISSING;
    case "values": case "dict_values":
      return args.length === 1 ? Object.values(args[0] as Record<string, Value>) : PURE_MISSING;
    case "entries": case "dict_entries":
      return args.length === 1
        ? Object.entries(args[0] as Record<string, Value>).map(([key, value]) => ({key, value}))
        : PURE_MISSING;
    case "dict_get": case "get_value":
      return args.length >= 2 && args.length <= 3
        ? ((args[0] as Record<string, Value>)[t(args[1])] ?? (args.length > 2 ? args[2] : null))
        : PURE_MISSING;
    case "dict_set": case "set_value":
      if (args.length !== 3) return PURE_MISSING;
      (args[0] as Record<string, Value>)[t(args[1])] = args[2];
      return args[0];
    case "dict_remove": case "remove_key": case "delete_key": {
      if (args.length !== 2) return PURE_MISSING;
      const v = (args[0] as Record<string, Value>)[t(args[1])] ?? null;
      delete (args[0] as Record<string, Value>)[t(args[1])];
      return v;
    }
    case "dict_has": case "has_key":
      return args.length === 2 ? Object.hasOwn(args[0] as Record<string, Value>, t(args[1])) : PURE_MISSING;
    case "dict_merge": case "merge_records": case "merge":
      return args.length === 2 ? {...(args[0] as Record<string, Value>), ...(args[1] as Record<string, Value>)} : PURE_MISSING;
    case "dict_from_entries": {
      if (args.length !== 1) return PURE_MISSING;
      const record: Record<string, Value> = {};
      for (const item of args[0] as Value[]) {
        if (item && typeof item === 'object' && !Array.isArray(item) && 'key' in item) {
          record[toText((item as Record<string, Value>).key)] = (item as Record<string, Value>).value ?? null;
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
      const [start = 0, end = 0, step = 1] = nums.length === 1
        ? [0, nums[0], 1]
        : nums.length === 2 ? [nums[0], nums[1], 1] : nums;
      if (step === 0) throw new Error("range の刻みは0にできません。");
      const result: Value[] = [];
      for (let i = start; step > 0 ? i < end : i > end; i += step) {
        result.push(i);
        if (result.length > 10000) throw new Error("range は10000件までです。");
      }
      return result;
    }
    case "enumerate":
      return args.length === 1
        ? (args[0] as Value[]).map((value, index) => ({index, value})) : PURE_MISSING;
    case "sort_list": case "sorted_list": {
      if (args.length < 1 || args.length > 2) return PURE_MISSING;
      const items = [...(args[0] as Value[])];
      items.sort((a, b) => ((a as number) < (b as number) ? -1 : (a as number) > (b as number) ? 1 : 0));
      if (args.length > 1 && args[1]) items.reverse();
      return items;
    }
    case "reverse_list": case "reversed_list":
      return args.length === 1 ? [...(args[0] as Value[])].reverse() : PURE_MISSING;
    case "unique_list": case "unique": {
      if (args.length !== 1) return PURE_MISSING;
      const result: Value[] = [];
      for (const item of args[0] as Value[]) {
        if (!result.some((r) => JSON.stringify(r) === JSON.stringify(item))) {
          result.push(item);
        }
      }
      return result;
    }
    case "join":
      return args.length >= 1 && args.length <= 2
        ? (args[0] as Value[]).map((v) => toText(v))
            .join(args.length > 1 ? t(args[1]) : "、")
        : PURE_MISSING;
    case "first": case "last":
      return args.length === 1
        ? ((args[0] as Value[]).length ? (name === 'first' ? (args[0] as Value[])[0] : (args[0] as Value[])[(args[0] as Value[]).length - 1]) : null)
        : PURE_MISSING;
    case "sum": {
      if (args.length !== 1) return PURE_MISSING;
      const total = (args[0] as Value[]).reduce((acc: number, v: Value) => acc + n(v), 0);
      return Number.isInteger(total) ? Math.trunc(total) : total;
    }

    case "now": case "now_text": case "today": case "current_time": {
      if (args.length > 1) return PURE_MISSING;
      const record = datetimeRecord(new Date(),
        args.length ? t(args[0]) : "Asia/Tokyo");
      if (name === "now") return record;
      if (name === "now_text") return record.iso;
      return name === "today" ? record.date : record.time;
    }
    case "timestamp":
      return args.length === 0
        ? Math.floor(Date.now() / 1000)
        : args.length === 1
          ? Math.floor(parseMoment(args[0]).getTime() / 1000)
          : PURE_MISSING;
    case "date_parts": case "parse_datetime":
      return args.length >= 1 && args.length <= 2
        ? datetimeRecord(parseMoment(args[0],
            args.length > 1 ? t(args[1]) : "Asia/Tokyo"),
            args.length > 1 ? t(args[1]) : "Asia/Tokyo")
        : PURE_MISSING;
    case "format_datetime": {
      if (args.length < 2 || args.length > 3) return PURE_MISSING;
      const zone = args.length > 2 ? t(args[2]) : "Asia/Tokyo";
      const record = datetimeRecord(parseMoment(args[0], zone), zone);
      const pad = (v: Value, w = 2) => String(v).padStart(w, "0");
      return t(args[1])
        .replaceAll("%Y", String(record.year))
        .replaceAll("%y", pad(Number(record.year) % 100))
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
      const zone = args.length > 2 ? t(args[2]) : "Asia/Tokyo";
      const shifted = new Date(parseMoment(args[0], zone).getTime() +
        n(args[1]) * (factor ?? 1) * 1000);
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
      const value = (second.getTime() - first.getTime()) / 1000 / (factor ?? 1);
      return Number.isInteger(value) ? Math.trunc(value) : value;
    }
    case "weekday": case "weekday_name": case "is_today": {
      if (args.length < 1 || args.length > 2) return PURE_MISSING;
      const zone = args.length > 1 ? t(args[1]) : "Asia/Tokyo";
      const record = datetimeRecord(parseMoment(args[0], zone), zone);
      if (name === "weekday") return record.weekday;
      if (name === "weekday_name") return record.weekday_name;
      return record.date === datetimeRecord(new Date(), zone).date;
    }
    case "time_until":
      return args.length === 1
        ? Math.trunc((parseMoment(args[0]).getTime() - Date.now()) / 1000)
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
function datetimeRecord(moment: Date, zone: string): Record<string, Value> {
  const parts: Record<string, string> = {};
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
  const weekdayName = weekdayNames[parts.weekday as keyof typeof weekdayNames];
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
    weekday: weekdayNumbers[weekdayName as keyof typeof weekdayNumbers],
    weekday_name: weekdayName,
    timestamp: Math.floor(moment.getTime() / 1000),
    timezone: zone,
  };
}
function parseMoment(value: Value, zone = 'Asia/Tokyo'): Date {
  if (value && typeof value === "object") {
    value = (value as Record<string, Value>).timestamp ?? (value as Record<string, Value>).iso ?? (value as Record<string, Value>).date ?? value;
  }
  if (typeof value === "number") return new Date(value * 1000);
  const text = toText(value).trim();
  if (/^\d{4}-\d{2}-\d{2}$/.test(text)) {
    return new Date(`${text}T00:00:00+09:00`);
  }
  const parsed = new Date(text);
  if (Number.isNaN(parsed.getTime())) {
    throw new Error(`日時 ${text.slice(0, 60)} を読み取れませんでした。`);
  }
  return parsed;
}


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
    const selects: SelectPayload[] = (payload.selects ?? []).map((sel) => ({
      id: sel.id,
      kind: sel.kind ?? 'string',
      placeholder: sel.placeholder
        ? neutralizeMentions(toText(this.expr(sel.placeholder, scope)), allow)
        : null,
      options: (sel.options ?? []).map((o) => ({
        value: this.expr(o.value, scope),
        label: neutralizeMentions(toText(this.expr(o.label, scope)), allow),
        description: o.description
          ? neutralizeMentions(toText(this.expr(o.description, scope)), allow)
          : null,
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
    const poll: PollPayload | null = payload.poll
      ? {
          question: payload.poll.question
            ? neutralizeMentions(
                toText(this.expr(payload.poll.question, scope)),
                allow,
              )
            : null,
          answers: (payload.poll.answers ?? []).map((a) => ({
            text: neutralizeMentions(toText(this.expr(a.text, scope)), allow),
            emoji: a.emoji ? this.expr(a.emoji, scope) : null,
          })),
          duration_hours: payload.poll.duration_hours
            ? this.expr(payload.poll.duration_hours, scope)
            : null,
          multiple: Boolean(payload.poll.multiple),
        }
      : null;
    return {
      content: payload.content
        ? neutralizeMentions(toText(this.expr(payload.content, scope)), allow)
        : null,
      embeds,
      buttons,
      selects,
      poll,
      reference: payload.reference
        ? this.expr(payload.reference, scope)
        : null,
      stickers: (payload.stickers ?? []).map((st) => this.expr(st, scope)),
      media_urls: (payload.media_urls ?? []).map(
        ([kind, url]): [string, string] => [
          kind,
          toText(this.expr(url, scope)),
        ],
      ),
      pages: (payload.pages ?? []).map((page) => ({
        content: page.content
          ? neutralizeMentions(toText(this.expr(page.content, scope)), allow)
          : null,
        embeds:
          this.payload(
            {embeds: page.embeds ?? [], allow_mentions: allow},
            scope,
          )?.embeds ?? [],
      })),
      timeout: payload.timeout ?? null,
      owner_only: Boolean(payload.owner_only),
      silent: Boolean(payload.silent),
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
      action.selects = payload.selects;
      action.poll = payload.poll;
      action.pages = payload.pages;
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
      case 'assign_index': {
        const target = this.expr(stmt.target, scope);
        const index = this.expr(stmt.index, scope);
        if (!target || typeof target !== 'object') {
          throw new Error(
            '代入先が見つかりません。レコードかリストへ代入してください。',
          );
        }
        const record = target as Record<string, Value>;
        record[String(index)] = this.applyAssign(
          record[String(index)],
          this.expr(stmt.value, scope),
          stmt.assign_op ?? '=',
        );
        break;
      }
      case 'edit_message': {
        const target = this.expr(stmt.target, scope);
        const action = this.messageAction('edit_message', stmt, scope);
        action.target =
          target && typeof target === 'object' && !Array.isArray(target)
            ? ((target as Record<string, Value>).id ??
              (target as Record<string, Value>).name)
            : toText(target);
        this.actions.push(action);
        break;
      }
      case 'typing': {
        const channel = stmt.channel ? this.expr(stmt.channel, scope) : null;
        this.actions.push({
          kind: 'typing',
          channel:
            channel && typeof channel === 'object' && !Array.isArray(channel)
              ? ((channel as Record<string, Value>).id ??
                (channel as Record<string, Value>).name)
              : channel !== null
                ? toText(channel)
                : null,
        });
        break;
      }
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
    if ((expr.name === 'append' || expr.name === 'push') && args.length === 2) {
      (args[0] as Value[]).push(args[1]);
      return args[0];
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
    const pure = pureBuiltin(expr.name, args);
    if (pure !== PURE_MISSING) return pure;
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
