// 📌 コマンド実行制限と登録計画（安全機構）
// 🔐 Python版commands.py / env_config.pyと同じ意味論で、
// 🔐 制限がある場合だけ判定する。discord.jsの値は
// 🔐 読み込まない純粋モジュールにし、dry-runを軽く保つ
import type {ApplicationCommandDataResolvable} from 'discord.js';
import type {IrCommand, IrCommandGroup, IrProgram} from './types.js';

/** 制限判定の入力（実行者と文脈）。 */
export interface ActorContext {
  userId: string;
  guildId: string;
  channelId: string;
  /** 'guild' / 'bot_dm' / 'private_channel'。 */
  context: string;
  installUser: boolean;
  /** 実行者の権限ビット列。不明はnull。 */
  permissions: bigint | null;
  /** Bot側の実効権限。不明はnullで通す。 */
  botPermissions: bigint | null;
}

/** 登録計画（全体用とサーバー限定用）。 */
export interface RegistrationPlan {
  global: ApplicationCommandDataResolvable[];
  guilds: Record<string, ApplicationCommandDataResolvable[]>;
}

// 💡 Discord権限名からビット位置への変換（公式の並び）
const PERMISSION_BITS: Record<string, bigint> = {
  create_instant_invite: 0n,
  kick_members: 1n,
  ban_members: 2n,
  administrator: 3n,
  manage_channels: 4n,
  manage_guild: 5n,
  add_reactions: 6n,
  view_audit_log: 7n,
  priority_speaker: 8n,
  stream: 9n,
  view_channel: 10n,
  send_messages: 11n,
  send_tts_messages: 12n,
  manage_messages: 13n,
  embed_links: 14n,
  attach_files: 15n,
  read_message_history: 16n,
  mention_everyone: 17n,
  use_external_emojis: 18n,
  view_guild_insights: 19n,
  connect: 20n,
  speak: 21n,
  mute_members: 22n,
  deafen_members: 23n,
  move_members: 24n,
  use_voice_activation: 25n,
  change_nickname: 26n,
  manage_nicknames: 27n,
  manage_roles: 28n,
  manage_permissions: 28n,
  manage_webhooks: 29n,
  manage_emojis_and_stickers: 30n,
  manage_expressions: 30n,
  use_application_commands: 31n,
  request_to_speak: 32n,
  manage_events: 33n,
  manage_threads: 34n,
  create_public_threads: 35n,
  create_private_threads: 36n,
  use_external_stickers: 37n,
  send_messages_in_threads: 38n,
  use_embedded_activities: 39n,
  moderate_members: 40n,
  use_soundboard: 42n,
  create_expressions: 43n,
  create_events: 44n,
  use_external_sounds: 45n,
  send_voice_messages: 46n,
  set_voice_channel_status: 48n,
  send_polls: 49n,
  create_polls: 49n,
  use_external_apps: 50n,
  pin_messages: 51n,
  bypass_slowmode: 52n,
};

// 💡 環境変数のカンマ・空白区切りリスト（値は表示しない）
function envList(name: string): string[] {
  return (process.env[name] ?? '')
    .split(/[,\s]+/)
    .filter(Boolean);
}

// 🔐 秘密らしい環境変数名は所有者指定にもenv読み取りにも使わない
/** 秘密らしい環境変数名かどうか（Python版env_configと同じ）。 */
export function isSecretEnvName(name: string): boolean {
  if (
    [
      'DATABASE_URL',
      'REDIS_URL',
      'AMQP_URL',
      'MONGODB_URI',
      'MONGO_URL',
      'MYSQL_URL',
      'POSTGRES_URL',
      'POSTGRESQL_URL',
    ].includes(name.toUpperCase())
  ) {
    return true;
  }
  const parts = new Set([
    'TOKEN',
    'SECRET',
    'PASSWORD',
    'PASSWD',
    'PRIVATE',
    'CREDENTIAL',
    'CREDENTIALS',
    'KEY',
    'AUTH',
    'SESSION',
    'COOKIE',
    'BEARER',
    'DSN',
    'OAUTH',
    'JWT',
  ]);
  return name
    .toUpperCase()
    .split('_')
    .some((part) => parts.has(part));
}

/**
 * Botオーナーかどうか。未設定・形の悪い値は安全側に倒し、
 * 誰もオーナーにならない。
 */
export function isBotOwner(ir: IrProgram, userId: string): boolean {
  if (!/^[0-9]{17,20}$/.test(userId)) return false;
  if ((ir.bot.owner_ids ?? []).includes(userId)) return true;
  const envName = ir.bot.owner_env ?? '';
  if (!envName || isSecretEnvName(envName)) return false;
  return envList(envName).includes(userId);
}

// 💡 クールダウン案内文（Python版と同じ文面）
function cooldownNotice(remaining: number): string {
  const wait = Math.max(1, Math.ceil(remaining));
  const text =
    wait >= 3600
      ? `約${Math.ceil(wait / 3600)}時間`
      : wait >= 60
        ? `約${Math.ceil(wait / 60)}分`
        : `あと${wait}秒`;
  return `クールダウン中です。${text}待ってからもう一度試してください。`;
}

// 💡 権限リストをビット列が満たすか（administratorは全許可）
function hasAll(bits: bigint, required: string[]): boolean {
  if ((bits & (1n << 3n)) !== 0n) return true;
  return required.every((name) => {
    const bit = PERMISSION_BITS[name];
    return bit !== undefined && (bits & (1n << bit)) !== 0n;
  });
}

/**
 * 実行制限の判定。実行できる場合は空文字。
 * 判定順はPython版と同じ: 文脈→チャンネル→権限→
 * 所有者→Bot側権限→クールダウン。
 * 制限なしコマンドは判定を省略する高速経路を通る。
 */
export function commandNotice(
  ir: IrProgram,
  cmd: IrCommand | undefined,
  actor: ActorContext,
  cooldowns: Map<string, number[]>,
): string {
  if (!cmd) return '';
  const restricted =
    actor.installUser ||
    (cmd.guild_ids ?? []).length > 0 ||
    (cmd.channel_ids ?? []).length > 0 ||
    Boolean(cmd.channel_env) ||
    (cmd.permissions ?? []).length > 0 ||
    (cmd.bot_permissions ?? []).length > 0 ||
    Boolean(cmd.bot_owner_only) ||
    Boolean(cmd.guild_only) ||
    cmd.contexts != null ||
    cmd.installs != null ||
    (cmd.cooldown_seconds ?? 0) > 0;
  if (!restricted) return '';
  // 💡 文脈・インストール・サーバー指定
  const installs = cmd.installs ?? ['guild'];
  const install = actor.installUser ? 'user' : 'guild';
  if (!installs.includes(install)) {
    return actor.installUser
      ? 'このコマンドはユーザーインストールでは使えません。'
      : 'このコマンドはサーバーへのインストールでは使えません。';
  }
  if ((cmd.guild_ids ?? []).length > 0) {
    if (
      actor.context !== 'guild' ||
      !(cmd.guild_ids ?? []).includes(actor.guildId)
    ) {
      return 'このコマンドはこのサーバーでは使えません。';
    }
  } else if (cmd.contexts != null) {
    if (!cmd.contexts.includes(actor.context)) {
      return actor.context === 'guild'
        ? 'このコマンドはサーバー内では使えません。'
        : 'このコマンドはサーバー内だけで使えます。';
    }
  } else if (cmd.guild_only && actor.context !== 'guild') {
    return 'このコマンドはサーバー内だけで使えます。';
  }
  // 💡 チャンネル制限（env設定時は上書き、未設定で
  // 💡 宣言側IDがあればそちら、無ければ空＝どこでも不可）
  if ((cmd.channel_ids ?? []).length > 0 || cmd.channel_env) {
    let allowed = (cmd.channel_ids ?? []).map(String);
    if (cmd.channel_env && !isSecretEnvName(cmd.channel_env)) {
      const envIds = envList(cmd.channel_env).filter((id) =>
        /^[0-9]+$/.test(id),
      );
      if (envIds.length > 0) allowed = envIds;
      else if ((process.env[cmd.channel_env] ?? '').trim()) {
        allowed = [];
      }
    }
    if (!allowed.includes(actor.channelId)) {
      return 'このコマンドは決められたチャンネルでだけ使えます。';
    }
  }
  // 🔐 実行者の権限（判定材料が無ければ拒否）
  if ((cmd.permissions ?? []).length > 0) {
    if (
      actor.context !== 'guild' ||
      actor.permissions === null ||
      !hasAll(actor.permissions, cmd.permissions ?? [])
    ) {
      return 'このコマンドを使う権限がありません。';
    }
  }
  // 🔐 Botオーナー限定
  if (cmd.bot_owner_only && !isBotOwner(ir, actor.userId)) {
    return 'この操作はBotのオーナーだけが使えます。';
  }
  // 🔐 Bot側権限（permissionsとbot_permissionsの両方を
  // 🔐 Botが持つこと。DM・判定材料なしは通す）
  const botRequired = [
    ...(cmd.permissions ?? []),
    ...(cmd.bot_permissions ?? []),
  ];
  if (
    actor.guildId &&
    botRequired.length > 0 &&
    actor.botPermissions !== null &&
    !hasAll(actor.botPermissions, botRequired)
  ) {
    return (
      'Botに必要な権限がありません。' +
      'Botの権限とロール順位を確認してください。'
    );
  }
  // 💡 クールダウン（最後に数える）
  const seconds = cmd.cooldown_seconds ?? 0;
  if (seconds > 0) {
    const scope = cmd.cooldown_scope ?? 'user';
    const scopeId =
      scope === 'guild'
        ? actor.guildId || `dm:${actor.userId}`
        : scope === 'channel'
          ? actor.channelId || `dm:${actor.userId}`
          : scope === 'global'
            ? 'global'
            : actor.userId;
    const key =
      `${cmd.kind ?? 'slash'}:` +
      `${(cmd.path ?? [cmd.name]).join(' ')}:${scope}:${scopeId}`;
    const now = Date.now() / 1000;
    const uses = (cooldowns.get(key) ?? []).filter(
      (used) => now - used < seconds,
    );
    if (uses.length >= Math.max(1, cmd.cooldown_rate ?? 1)) {
      cooldowns.set(key, uses);
      return cooldownNotice(seconds - (now - (uses[0] ?? now)));
    }
    uses.push(now);
    cooldowns.set(key, uses);
  }
  return '';
}

// 💡 登録用オプション1件（数値はDiscordの種別番号）
function optionJson(option: NonNullable<IrCommand['options']>[number]) {
  const types: Record<string, number> = {
    string: 3,
    integer: 4,
    boolean: 5,
    number: 10,
    user: 6,
    member: 6,
    channel: 7,
    text_channel: 7,
    voice_channel: 7,
    role: 8,
    mentionable: 9,
    attachment: 11,
  };
  const entry: Record<string, unknown> = {
    name: option.name,
    description: option.description || option.name,
    type: types[option.type ?? 'string'] ?? 3,
    required: Boolean(option.required),
  };
  // 💡 autocompleteとchoicesは併用できない
  if (option.autocomplete) {
    entry['autocomplete'] = true;
  } else {
    entry['choices'] = (option.choices ?? []).map((choice) => ({
      name: choice.name,
      value: choice.value,
    }));
  }
  if (option.minimum != null) entry['minValue'] = option.minimum;
  if (option.maximum != null) entry['maxValue'] = option.maximum;
  if (option.min_length != null) {
    entry['minLength'] = option.min_length;
  }
  if (option.max_length != null) {
    entry['maxLength'] = option.max_length;
  }
  return entry;
}

// 💡 contexts・installs・guild_only・権限を表示制御へ反映する
// 🔐 defaultMemberPermissionsはpermissionsだけで、
// 🔐 bot_permissionsは登録へ出さない（Python版と同じ）
function applyRestrictions(
  entry: Record<string, unknown>,
  decl: IrCommand | IrCommandGroup,
): Record<string, unknown> {
  const contextNumbers: Record<string, number> = {
    guild: 0,
    bot_dm: 1,
    private_channel: 2,
  };
  if (decl.contexts != null) {
    entry['contexts'] = decl.contexts
      .map((name) => contextNumbers[name])
      .filter((num) => num !== undefined);
  } else if (decl.guild_only) {
    entry['contexts'] = [0];
  }
  const installNumbers: Record<string, number> = {guild: 0, user: 1};
  if (decl.installs != null) {
    entry['integrationTypes'] = decl.installs
      .map((name) => installNumbers[name])
      .filter((num) => num !== undefined);
  }
  if ((decl.permissions ?? []).length > 0) {
    let bits = 0n;
    for (const name of decl.permissions ?? []) {
      const bit = PERMISSION_BITS[name];
      if (bit !== undefined) bits |= 1n << bit;
    }
    entry['defaultMemberPermissions'] = bits;
  }
  return entry;
}

// 💡 グループ宣言を探す（入れ子は経路で辿る）
function findGroup(
  ir: IrProgram,
  path: string[],
): IrCommandGroup | undefined {
  let groups = ir.command_groups ?? [];
  let found: IrCommandGroup | undefined;
  for (const name of path) {
    found = groups.find((group) => group.name === name);
    if (!found) return undefined;
    groups = found.groups ?? [];
  }
  return found;
}

// 💡 旧IR向けに配下コマンドの共通制限をグループ宣言へ補う
function groupDecl(ir: IrProgram, name: string): IrCommandGroup {
  const group = findGroup(ir, [name]);
  const decl: IrCommandGroup = group ?? {name};
  if (group && group.guild_ids != null) return decl;
  const commands = (ir.commands ?? []).filter((cmd) => {
    const path = cmd.path ?? [cmd.name];
    return path.length > 1 && path[0] === name;
  });
  if (commands.length === 0) return decl;
  for (const key of ['guild_ids', 'contexts', 'installs'] as const) {
    if (decl[key] != null) continue;
    const first = commands[0]?.[key];
    if (first == null) continue;
    const same = commands.every(
      (cmd) => JSON.stringify(cmd[key] ?? null) === JSON.stringify(first),
    );
    if (same) decl[key] = first;
  }
  if (
    decl.guild_only === undefined &&
    commands.every((cmd) => cmd.guild_only)
  ) {
    decl.guild_only = true;
  }
  return decl;
}

/**
 * コマンド登録計画。guild_ids指定はそのサーバーへだけ
 * 登録し、全体には出さない。
 */
export function registrationPlan(ir: IrProgram): RegistrationPlan {
  const plan: RegistrationPlan = {global: [], guilds: {}};
  const place = (
    entry: Record<string, unknown>,
    decl: IrCommand | IrCommandGroup,
  ): void => {
    const guildIds = decl.guild_ids ?? [];
    if (guildIds.length === 0) {
      plan.global.push(entry as unknown as ApplicationCommandDataResolvable);
      return;
    }
    for (const guildId of guildIds) {
      (plan.guilds[String(guildId)] ??= []).push(
        entry as unknown as ApplicationCommandDataResolvable,
      );
    }
  };
  const byPath = new Map<string, Record<string, unknown>>();
  for (const cmd of ir.commands ?? []) {
    const path = cmd.path ?? [cmd.name];
    if (path.length === 1) {
      place(
        applyRestrictions(
          {
            name: cmd.name,
            description: cmd.description || cmd.name,
            options: (cmd.options ?? []).map(optionJson),
          },
          cmd,
        ),
        cmd,
      );
      continue;
    }
    let parent = byPath.get(path[0]!);
    if (!parent) {
      const decl = groupDecl(ir, path[0]!);
      parent = applyRestrictions(
        {
          name: path[0]!,
          description: decl.description || path[0]!,
          options: [],
        },
        decl,
      );
      byPath.set(path[0]!, parent);
      place(parent, decl);
    }
    const leaf = {
      name: path[path.length - 1]!,
      type: 1,
      description: cmd.description || cmd.name,
      options: (cmd.options ?? []).map(optionJson),
    };
    const parentOptions = parent['options'] as Array<
      Record<string, unknown>
    >;
    if (path.length === 2) {
      parentOptions.push(leaf);
    } else {
      let sub = parentOptions.find(
        (option) => option['type'] === 2 && option['name'] === path[1],
      );
      if (!sub) {
        sub = {
          name: path[1]!,
          type: 2,
          description:
            findGroup(ir, path.slice(0, 2))?.description || path[1]!,
          options: [],
        };
        parentOptions.push(sub);
      }
      (sub['options'] as Array<Record<string, unknown>>).push(leaf);
    }
  }
  for (const cmd of ir.context_menus ?? []) {
    place(
      applyRestrictions(
        {
          name: cmd.name,
          type: cmd.kind === 'context_message' ? 3 : 2,
        },
        cmd,
      ),
      cmd,
    );
  }
  return plan;
}
