// 📌 discord.js接続（実接続）
// 💡 トークンはランタイムだけが環境変数DISCORD_TOKENから読み、
// 💡 プログラムからは見えない。Gatewayイベント、
// 💡 オートコンプリート、per_guild schedule、添付、
// 💡 action/host_call実行まで配線する。
// 💡 内部はdiscord.jsの動的な形を扱うため型検査を止め、
// 💡 公開APIの型は各export署名で示す。
// @ts-nocheck
import {mkdirSync, statSync, writeFileSync} from 'node:fs';
import {dirname, resolve, sep} from 'node:path';
import {
  IrVm, delegateVoiceAction, fetchVoiceEvents, initialVoiceStatus,
  isVoiceAction, sabaError, toText, voiceSidecarConfig,
} from './vm.js';
import {commandNotice, registrationPlan} from './restrictions.js';
import type {IrVmOptions} from './vm.js';
import type {
  IrProgram, MessageAction, Value,
} from './types.js';

/** runDiscordのホスト向け設定。トークンは環境変数からのみ読む。 */
export interface RunDiscordOptions extends IrVmOptions {
  /** 検証用に注入するモックclient。 */
  client?: unknown;
  /** falseでログインしない（検証用）。 */
  login?: boolean;
  token?: string;
  baseDir?: string;
  log?: {log?: (...args: unknown[]) => void;
    error?: (...args: unknown[]) => void};
  discord?: unknown;
  /** 音声サイドカー委譲の検証用fetch。既定はglobalThis.fetch。 */
  fetchImpl?: typeof fetch;
}

// 🔕 送信flagsを合成する（silentは通知抑制4096、編集では付けない）
// 💡 ephemeral（64）等の既存flagsとはビットORで合わせる
export function messageSendFlags(
  action: MessageAction,
  options: {forEdit?: boolean; ephemeral?: boolean} = {},
): number | undefined {
  const {forEdit = false, ephemeral = false} = options;
  let flags = 0;
  if (!forEdit && action?.payload?.silent) flags |= 4096;
  if (ephemeral) flags |= 64;
  // 💡 Components V2（IS_COMPONENTS_V2）
  if (action?.layout || action?.payload?.layout) flags |= 32768;
  return flags || undefined;
}

// 🔐 Discord CDN由来の添付URLかを判定する正規表現
const DISCORD_CDN_URL_RE = new RegExp(
  "^https://(cdn\\.discordapp\\.com|media\\.discordapp\\.net" +
  "|media\\.discordcdn\\.net|images-ext-\\d+\\.discordapp\\.net)/",
);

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
export function permissionNames(
  bitfield: bigint | number | string | null | undefined,
): string[] {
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
export function resolveLocalAttachmentPath(
  label: Value,
  baseDir?: string | null,
): {path: string; filename: string} {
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
export function autocompleteChoices(
  rows: Value[],
): Array<{name: string; value: string | number}> {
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
      if (!DISCORD_CDN_URL_RE.test(url)) {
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
  if (!DISCORD_CDN_URL_RE.test(url)) {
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
export async function runDiscord(
  ir: IrProgram,
  options: RunDiscordOptions = {},
): Promise<unknown> {
  const deps = options;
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
  const voiceActionPattern = [
    "join_voice", "leave_voice", "play", "speak",
    "pause_playback", "resume_playback", "stop_playback",
    "start_recording", "stop_recording", "tts_speakers",
    "transcribe_file", "delete_recording",
    "playback_end", "recording_end", "transcription",
  ].join("|");
  const usesVoice = new RegExp(`"(${voiceActionPattern})"`).test(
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
