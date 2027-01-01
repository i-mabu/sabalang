// 📌 中間表現（IR）と実行結果の型
// 💡 IRはJSONそのものなので、値はJSONの値として受け渡す。
// 💡 版1〜3で増えた項目は任意項目として持ち、古いIRも読める形にする。

/** IRの形式名。 */
export const IR_FORMAT = 'sabalang-ir';

/** この実行系が読めるIRの版。未知の版は日本語エラーで拒否する。 */
export const SUPPORTED_IR_VERSIONS: readonly number[] = [1, 2, 3, 4, 5];

/** 命令数上限。全実行系で共通の安全機構。 */
export const MAX_STEPS = 10000;

/** JSONとして受け渡せる値。 */
export type IrValue =
  string | number | boolean | null | IrValue[] | {[key: string]: IrValue};

/** 実行時に扱う値。ホストが渡すコンテキストの値も含む。 */
export type Value = unknown;

/** 実行コンテキスト（member・guild・message等）。 */
export interface IrContext {
  [key: string]: Value;
}

// 📌 式
/** 式の共通項目。lineは日本語エラーへつなげる行番号。 */
export interface IrExprBase {
  line?: number;
}

export interface IrLiteralExpr extends IrExprBase {
  kind: 'literal';
  value: IrValue;
}

export interface IrTemplateExpr extends IrExprBase {
  kind: 'template';
  parts: Array<string | IrExpr>;
}

export interface IrVarExpr extends IrExprBase {
  kind: 'var';
  name: string;
}

export interface IrPropertyExpr extends IrExprBase {
  kind: 'property';
  name: string;
  target: IrExpr;
}

export interface IrUnaryExpr extends IrExprBase {
  kind: 'unary';
  op: string;
  operand: IrExpr;
}

export interface IrBinaryExpr extends IrExprBase {
  kind: 'binary';
  op: string;
  left: IrExpr;
  right: IrExpr;
}

export interface IrListExpr extends IrExprBase {
  kind: 'list';
  items: IrExpr[];
}

export interface IrRecordExpr extends IrExprBase {
  kind: 'record';
  items: Array<[string, IrExpr]>;
}

export interface IrIndexExpr extends IrExprBase {
  kind: 'index';
  target: IrExpr;
  index: IrExpr;
}

export interface IrCallExpr extends IrExprBase {
  kind: 'call';
  name: string;
  args: IrExpr[];
}

export interface IrMethodExpr extends IrExprBase {
  kind: 'method';
  target: IrExpr;
  name: string;
  args: IrExpr[];
}

/** send等の戻り値（message_effect）。 */
export interface IrMessageEffectExpr extends IrExprBase {
  kind: 'message_effect';
  stmt: IrStmt;
}

/** IRの式。 */
export type IrExpr =
  | IrLiteralExpr
  | IrTemplateExpr
  | IrVarExpr
  | IrPropertyExpr
  | IrUnaryExpr
  | IrBinaryExpr
  | IrListExpr
  | IrRecordExpr
  | IrIndexExpr
  | IrCallExpr
  | IrMethodExpr
  | IrMessageEffectExpr;

// 📌 Embed・ボタンのpayload
/** Embed 1件。itemsは[項目名, 式, 行番号]の並び。 */
export interface IrEmbed {
  line?: number;
  items?: Array<[string, IrExpr, number?]>;
  fields?: Array<{
    name: IrExpr;
    value: IrExpr;
    inline?: boolean;
    line?: number;
  }>;
}

/** ボタン1件。 */
export interface IrButton {
  id: string;
  label: IrExpr;
  style?: string;
  url?: IrExpr | null;
  emoji?: IrExpr | null;
  disabled?: boolean;
  persistent?: boolean;
  line?: number;
}

/** reply / send等に付くpayload。 */
export interface IrSelect {
  id: string;
  kind?: string;
  placeholder?: IrExpr | null;
  options?: Array<{
    value: IrExpr;
    label: IrExpr;
    description?: IrExpr | null;
    emoji?: IrExpr | null;
    default?: boolean;
    line?: number;
  }>;
  min_values?: number;
  max_values?: number;
  disabled?: boolean;
  persistent?: boolean;
  channel_types?: string[];
  default?: IrExpr | null;
  line?: number;
}

export interface IrPoll {
  question?: IrExpr | null;
  answers?: Array<{text: IrExpr; emoji?: IrExpr | null; line?: number}>;
  duration_hours?: IrExpr | null;
  multiple?: boolean;
  line?: number;
}

/** Components V2レイアウトの部品（IR側）。 */
export interface IrLayoutItem {
  kind: string;
  line?: number;
  value?: IrExpr | null;
  options?: Record<string, IrExpr>;
  children?: IrLayoutItem[];
  accessory?: {button?: IrButton; item?: IrLayoutItem};
  buttons?: IrButton[];
  selects?: IrSelect[];
}

/** Components V2レイアウト（IR側）。 */
export interface IrLayout {
  line?: number;
  items?: IrLayoutItem[];
}

export interface IrPayload {
  line?: number;
  content?: IrExpr | null;
  embeds?: IrEmbed[];
  buttons?: IrButton[];
  selects?: IrSelect[];
  poll?: IrPoll | null;
  reference?: IrExpr | null;
  stickers?: IrExpr[];
  media_urls?: Array<[string, IrExpr]>;
  pages?: Array<{content?: IrExpr | null; embeds?: IrEmbed[]; line?: number}>;
  layout?: IrLayout | null;
  timeout?: number | null;
  owner_only?: boolean;
  silent?: boolean;
  allow_mentions?: string[];
  allow_targets?: IrExpr[];
  /** 添付ファイルの式（local_file等）の並び。 */
  attachments?: IrExpr[];
  clear_attachments?: boolean;
}

// 📌 命令（文）
/** 命令の共通項目。 */
export interface IrStmtBase {
  line?: number;
}

export interface IrReplyStmt extends IrStmtBase {
  op: 'reply';
  value?: IrExpr | null;
  payload?: IrPayload | null;
  ephemeral?: boolean;
}

export interface IrLogStmt extends IrStmtBase {
  op: 'log';
  value: IrExpr;
  level?: string;
}

export interface IrIfStmt extends IrStmtBase {
  op: 'if';
  condition: IrExpr;
  then: IrStmt[];
  else: IrStmt[];
}

export interface IrLetStmt extends IrStmtBase {
  op: 'let';
  name: string;
  value: IrExpr;
}

export interface IrAssignStmt extends IrStmtBase {
  op: 'assign';
  name: string;
  assign_op?: string;
  value: IrExpr;
}

export interface IrAssignPropertyStmt extends IrStmtBase {
  op: 'assign_property';
  target: IrExpr;
  name: string;
  assign_op?: string;
  value: IrExpr;
}

export interface IrResetStmt extends IrStmtBase {
  op: 'reset';
  target: IrPropertyExpr;
}

export interface IrShowModalStmt extends IrStmtBase {
  op: 'show_modal';
  modal: string;
  defaults?: IrExpr | null;
}

export interface IrSendStmt extends IrStmtBase {
  op: 'send';
  channel: IrExpr;
  value?: IrExpr | null;
  payload?: IrPayload | null;
}

export interface IrUpdateStmt extends IrStmtBase {
  op: 'update' | 'followup';
  value?: IrExpr | null;
  payload?: IrPayload | null;
  ephemeral?: boolean;
}

export interface IrDeferStmt extends IrStmtBase {
  op: 'defer';
  ephemeral?: boolean;
  thinking?: boolean;
}

export interface IrDisableComponentsStmt extends IrStmtBase {
  op: 'disable_components';
}

export interface IrBreakStmt extends IrStmtBase {
  op: 'break';
}

export interface IrContinueStmt extends IrStmtBase {
  op: 'continue';
}

export interface IrStopStmt extends IrStmtBase {
  op: 'stop';
}

export interface IrReturnStmt extends IrStmtBase {
  op: 'return';
  value?: IrExpr | null;
}

export interface IrForStmt extends IrStmtBase {
  op: 'for';
  name: string;
  value_name?: string | null;
  iterable: IrExpr;
  body: IrStmt[];
}

export interface IrWhileStmt extends IrStmtBase {
  op: 'while';
  condition: IrExpr;
  body: IrStmt[];
}

export interface IrTryStmt extends IrStmtBase {
  op: 'try';
  body: IrStmt[];
  catch_name?: string | null;
  catch_body: IrStmt[];
  finally_body?: IrStmt[];
  has_catch?: boolean;
}

export interface IrThrowStmt extends IrStmtBase {
  op: 'throw';
  value: IrExpr;
}

export interface IrRemindStmt extends IrStmtBase {
  op: 'remind';
  name: string;
  args?: IrExpr[];
  delay_seconds?: IrExpr | null;
  at_text?: IrExpr | null;
}

export interface IrExprStmt extends IrStmtBase {
  op: 'expr';
  value: IrExpr;
}

export interface IrEditMessageStmt extends IrStmtBase {
  op: 'edit_message';
  target: IrExpr;
  value?: IrExpr | null;
  payload?: IrPayload | null;
}

export interface IrTypingStmt extends IrStmtBase {
  op: 'typing';
  channel?: IrExpr | null;
}

export interface IrActionStmt extends IrStmtBase {
  op: 'action';
  name: string;
  args?: IrExpr[];
  options?: Record<string, IrExpr>;
  payload?: IrPayload | null;
}

export interface IrAssignIndexStmt extends IrStmtBase {
  op: 'assign_index';
  target: IrExpr;
  index: IrExpr;
  assign_op?: string;
  value: IrExpr;
}

/** IRの命令（文単位）。 */
export type IrStmt =
  | IrReplyStmt
  | IrLogStmt
  | IrIfStmt
  | IrLetStmt
  | IrAssignStmt
  | IrAssignPropertyStmt
  | IrResetStmt
  | IrShowModalStmt
  | IrSendStmt
  | IrUpdateStmt
  | IrDeferStmt
  | IrDisableComponentsStmt
  | IrBreakStmt
  | IrContinueStmt
  | IrStopStmt
  | IrReturnStmt
  | IrForStmt
  | IrWhileStmt
  | IrTryStmt
  | IrThrowStmt
  | IrRemindStmt
  | IrExprStmt
  | IrEditMessageStmt
  | IrTypingStmt
  | IrAssignIndexStmt
  | IrActionStmt;

// 📌 宣言
/** bot宣言。 */
export interface IrBot {
  name: string;
  intents?: string[];
  presence_status?: string;
  presence_activity?: string;
  presence_text?: string;
  prefix?: string;
  timezone?: string;
  reminder_restart?: string;
  owner_ids?: string[];
  owner_env?: string;
  /** IR v5: 読める環境変数名。 */
  env_allow?: string[];
  /** IR v5: 上書きできる環境変数名。 */
  env_override?: string[];
  /** IR v5: 外部HTTPの許可ホスト。 */
  http_allow_hosts?: string[];
  http_allow_local?: string[];
  http_allow_http?: boolean;
  http_timeout?: number | null;
  http_max_bytes?: number | null;
  /** IR v5: leave_guildを許可するか。 */
  guild_leave?: boolean;
  /** IR v5: 録音・音声受信を許可するか（既定は無効）。 */
  voice_recording?: boolean | {enabled?: boolean};
  /** IR v5: speakの文字数上限（speech宣言）。 */
  speech_max_chars?: number;
  /** IR v5: speak上限超過時の扱い（error/truncate/split）。 */
  speech_on_exceed?: string;
  /** speech宣言の入れ子形（平坦形とどちらか一方）。 */
  speech?: {max_chars?: number; on_exceed?: string};
}

/** on ready / on message等のハンドラ。 */
export interface IrHandler {
  event: string;
  target_id?: string | null;
  line?: number;
  permissions?: string[];
  guild_only?: boolean;
  body: IrStmt[];
}

/** コマンドのオプション1件。 */
export interface IrOption {
  name: string;
  type?: string;
  description?: string;
  required?: boolean;
  default?: IrValue;
  has_default?: boolean;
  minimum?: number | null;
  maximum?: number | null;
  min_length?: number | null;
  max_length?: number | null;
  choices?: Array<{name: string; value: string | number}>;
  autocomplete?: string | null;
}

/**
 * スラッシュコマンド・コンテキストメニュー・
 * プレフィックスコマンドの共通形。
 */
export interface IrCommand {
  name: string;
  path?: string[];
  description?: string;
  line?: number;
  permissions?: string[];
  bot_permissions?: string[];
  bot_owner_only?: boolean;
  guild_only?: boolean;
  kind?: string;
  aliases?: string[];
  prefix?: string | null;
  contexts?: string[] | null;
  installs?: string[] | null;
  guild_ids?: string[];
  cooldown_seconds?: number | null;
  cooldown_scope?: string | null;
  cooldown_rate?: number | null;
  name_localizations?: Record<string, string>;
  description_localizations?: Record<string, string>;
  channel_ids?: string[];
  channel_env?: string | null;
  options?: IrOption[];
  body: IrStmt[];
}

/** command_groupの入れ子（登録用メタデータ）。 */
export interface IrCommandGroup {
  name: string;
  path?: string[];
  description?: string;
  line?: number;
  permissions?: string[];
  bot_permissions?: string[];
  bot_owner_only?: boolean;
  guild_only?: boolean;
  contexts?: string[] | null;
  installs?: string[] | null;
  guild_ids?: string[];
  channel_ids?: string[];
  channel_env?: string | null;
  commands?: string[];
  groups?: IrCommandGroup[];
}

/** storeの項目1件。 */
export interface IrStoreField {
  name: string;
  type?: string;
  default?: IrValue;
  has_default?: boolean;
  shared?: boolean;
}

/** store宣言（guild / member / global）。 */
export interface IrStore {
  scope: string;
  shared?: boolean;
  line?: number;
  fields: IrStoreField[];
}

/** schedule宣言（daily / interval）。 */
export interface IrSchedule {
  name: string;
  kind?: string;
  time?: string | null;
  timezone?: string | null;
  interval_seconds?: number | null;
  per_guild?: boolean;
  line?: number;
  body: IrStmt[];
}

/** モーダルの入力欄1件。 */
export interface IrModalField {
  name: string;
  label?: string;
  style?: string;
  required?: boolean;
  placeholder?: string;
  default?: string;
  min_length?: number | null;
  max_length?: number | null;
  kind?: string;
  description?: string;
}

/** modal宣言。 */
export interface IrModal {
  id: string;
  title?: string;
  line?: number;
  fields?: IrModalField[];
}

/** reminder宣言（遅延実行）。 */
export interface IrReminder {
  name: string;
  params?: string[];
  param_types?: string[];
  line?: number;
  permissions?: string[];
  bot_permissions?: string[];
  guild_only?: boolean;
  body: IrStmt[];
}

/** history宣言。 */
export interface IrHistory {
  name: string;
  limit?: number;
  shared?: boolean;
  line?: number;
}

/** 関数宣言。 */
export interface IrFunction {
  name: string;
  params: string[];
  line?: number;
  body: IrStmt[];
}

/** IRプログラム全体。 */
export interface IrProgram {
  format: string;
  version: number;
  bot: IrBot;
  handlers?: IrHandler[];
  commands?: IrCommand[];
  command_groups?: IrCommandGroup[];
  stores?: IrStore[];
  schedules?: IrSchedule[];
  modals?: IrModal[];
  context_menus?: IrCommand[];
  prefix_commands?: IrCommand[];
  reminders?: IrReminder[];
  histories?: IrHistory[];
  functions?: IrFunction[];
}

// 📌 実行結果（アクション）
// 💡 dry-runの出力形式はNode.js実行系とそろえる。
/** 評価済みEmbed。項目はIRのitemsの名前をそのまま持つ。 */
export interface EmbedPayload {
  [key: string]: Value;
  fields: Array<{name: string; value: string; inline: boolean}>;
}

/** 評価済みボタン。 */
export interface ButtonPayload {
  id: string;
  label: string;
  style: string;
  url: Value;
  emoji: Value;
  disabled: boolean;
  persistent: boolean;
}

/** 評価済みpayload。メンションは許可宣言がない限り無効化済み。 */
export interface SelectPayload {
  id: string;
  kind: string;
  placeholder: string | null;
  options: Array<{
    value: Value;
    label: string;
    description: string | null;
    emoji: Value;
    default: boolean;
  }>;
  min_values: number;
  max_values: number;
  disabled: boolean;
  persistent: boolean;
  channel_types: string[];
  default: Value;
}

export interface PollPayload {
  question: string | null;
  answers: Array<{text: string; emoji: Value}>;
  duration_hours: Value;
  multiple: boolean;
}

/** 評価済みComponents V2レイアウトの部品。 */
export interface LayoutItemPayload {
  kind: string;
  [key: string]: Value;
}

/** 評価済みComponents V2レイアウト。 */
export interface LayoutPayload {
  kind: 'layout';
  items: LayoutItemPayload[];
}

export interface MessagePayload {
  content: string | null;
  embeds: EmbedPayload[];
  buttons: ButtonPayload[];
  selects: SelectPayload[];
  poll: PollPayload | null;
  reference: Value;
  stickers: Value[];
  media_urls: Array<[string, string]>;
  pages: Array<{content: string | null; embeds: EmbedPayload[]}>;
  layout?: LayoutPayload;
  timeout: number | null;
  owner_only: boolean;
  silent: boolean;
  allow_mentions: string[];
  allow_targets: Value[];
  attachments: Value[];
  clear_attachments: boolean;
}

/** reply / send / update / followupのアクション。 */
export interface MessageAction {
  kind: 'reply' | 'send' | 'update' | 'followup' | 'edit_message';
  text: string;
  payload?: MessagePayload;
  embeds?: EmbedPayload[];
  buttons?: ButtonPayload[];
  selects?: SelectPayload[];
  poll?: PollPayload | null;
  pages?: Array<{content: string | null; embeds: EmbedPayload[]}>;
  layout?: LayoutPayload;
  ephemeral?: boolean;
  channel?: Value;
  target?: Value;
}

export interface HostCallAction {
  kind: 'host_call';
  name: string;
  args: Value[];
  placeholder?: string;
}

export interface DiscordAction {
  kind: 'action';
  name: string;
  args: Value[];
  options: Record<string, Value>;
  payload?: MessagePayload | null;
}

export interface TypingAction {
  kind: 'typing';
  channel: Value;
}

/** logのアクション。 */
export interface LogAction {
  kind: 'log';
  text: string;
  level: string;
}

/** show_modalのアクション。 */
export interface ShowModalAction {
  kind: 'show_modal';
  modal: string;
  title: string;
  fields: IrModalField[];
  defaults: Value;
}

/** 未実行リマインダーの記録。 */
export interface ReminderRecord {
  id: string;
  name: string;
  args: Value[];
  delay_seconds: Value;
  at_text: Value;
}

/** remindのアクション。 */
export interface RemindAction extends ReminderRecord {
  kind: 'remind';
}

/** deferのアクション。 */
export interface DeferAction {
  kind: 'defer';
  ephemeral: boolean;
  thinking: boolean;
}

/** disable_componentsのアクション。 */
export interface DisableComponentsAction {
  kind: 'disable_components';
}

/** 実行系が積むアクション。 */
export type Action =
  | MessageAction
  | LogAction
  | ShowModalAction
  | RemindAction
  | DeferAction
  | DisableComponentsAction
  | TypingAction
  | HostCallAction
  | DiscordAction;

/** 履歴1件。 */
export interface HistoryEntry {
  member_id: Value;
  record: Value;
}
