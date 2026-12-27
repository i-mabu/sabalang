// 📌 discord.js接続（実接続）
// 💡 トークンはランタイムだけが環境変数DISCORD_TOKENから読み、
// プログラムからは見えない。依存はpackage.jsonで固定する。
// 実Discordでの接続確認は未実施のため、dry-runと型検査で
// 確かめた範囲をREADMEに明記する。
import {
  ActionRowBuilder,
  ApplicationCommandOptionType,
  ApplicationCommandType,
  ButtonBuilder,
  ButtonStyle,
  ChannelSelectMenuBuilder,
  ChannelType,
  Client,
  EmbedBuilder,
  Events,
  GatewayIntentBits,
  MentionableSelectMenuBuilder,
  MessageFlags,
  ModalBuilder,
  RoleSelectMenuBuilder,
  StringSelectMenuBuilder,
  TextInputBuilder,
  TextInputStyle,
  UserSelectMenuBuilder,
} from 'discord.js';
import type {
  ApplicationCommandDataResolvable,
  ApplicationCommandOptionData,
  BaseMessageOptions,
  ChatInputApplicationCommandData,
  ColorResolvable,
  CommandInteractionOption,
  Embed,
  Interaction,
  InteractionReplyOptions,
  Message,
  MessageMentionTypes,
  ModalSubmitInteraction,
  RepliableInteraction,
} from 'discord.js';
import {IrVm} from './vm.js';
import type {IrVmOptions} from './vm.js';
import type {
  Action,
  IrContext,
  IrOption,
  IrProgram,
  MessageAction,
  ShowModalAction,
  Value,
} from './types.js';

// 💡 受信した埋め込みを送信時と同じ名前の平らなレコードにする
function embedRecord(embed: Embed): Record<string, Value> {
  const text = (value: unknown): string =>
    value == null ? '' : String(value);
  const fields = (embed.fields ?? []).map((field) => ({
    name: text(field.name),
    value: text(field.value),
    inline: Boolean(field.inline),
  }));
  return {
    title: text(embed.title),
    description: text(embed.description),
    url: text(embed.url),
    type: text(embed.data.type),
    color:
      typeof embed.color === 'number'
        ? '#' +
          (embed.color & 0xffffff)
            .toString(16)
            .padStart(6, '0')
            .toUpperCase()
        : '',
    timestamp: text(embed.timestamp),
    footer: text(embed.footer?.text),
    footer_icon: text(embed.footer?.iconURL),
    author: text(embed.author?.name),
    author_url: text(embed.author?.url),
    author_icon: text(embed.author?.iconURL),
    thumbnail: text(embed.thumbnail?.url),
    thumbnail_width: Number(embed.thumbnail?.width ?? 0),
    thumbnail_height: Number(embed.thumbnail?.height ?? 0),
    image: text(embed.image?.url),
    image_width: Number(embed.image?.width ?? 0),
    image_height: Number(embed.image?.height ?? 0),
    video: text(embed.video?.url),
    provider: text(embed.provider?.name),
    provider_url: text(embed.provider?.url),
    fields,
    field_count: fields.length,
  };
}

/** runDiscordのホスト向け設定。トークンは環境変数からのみ読む。 */
export interface RunDiscordOptions extends IrVmOptions {}

// 🔕 送信flagsを合成する（silentは通知抑制4096、編集では付けない）
// 💡 ephemeral（64）等の既存flagsとはビットORで合わせる
/** silent・ephemeralから送信flagsを合成する。無ければundefined。 */
export function messageSendFlags(
  action: MessageAction,
  options: {forEdit?: boolean; ephemeral?: boolean} = {},
): number | undefined {
  let flags = 0;
  if (!options.forEdit && action.payload?.silent) {
    flags |= MessageFlags.SuppressNotifications;
  }
  if (options.ephemeral) flags |= MessageFlags.Ephemeral;
  return flags || undefined;
}

/**
 * IRをdiscord.jsで実接続する。
 * トークンは環境変数DISCORD_TOKENからランタイムだけが読む。
 */
export async function runDiscord(
  ir: IrProgram,
  options: RunDiscordOptions = {},
): Promise<Client> {
  const intentMap: Record<string, GatewayIntentBits> = {
    guilds: GatewayIntentBits.Guilds,
    guild_messages: GatewayIntentBits.GuildMessages,
    direct_messages: GatewayIntentBits.DirectMessages,
    message_content: GatewayIntentBits.MessageContent,
    guild_members: GatewayIntentBits.GuildMembers,
    guild_presences: GatewayIntentBits.GuildPresences,
    guild_reactions: GatewayIntentBits.GuildMessageReactions,
    guild_voice_states: GatewayIntentBits.GuildVoiceStates,
    guild_invites: GatewayIntentBits.GuildInvites,
    guild_emojis_and_stickers: GatewayIntentBits.GuildEmojisAndStickers,
    guild_typing: GatewayIntentBits.GuildMessageTyping,
    guild_webhooks: GatewayIntentBits.GuildWebhooks,
    guild_scheduled_events: GatewayIntentBits.GuildScheduledEvents,
    auto_moderation_configuration:
      GatewayIntentBits.AutoModerationConfiguration,
    auto_moderation_execution: GatewayIntentBits.AutoModerationExecution,
    guild_moderation: GatewayIntentBits.GuildModeration,
  };
  const intents = (ir.bot.intents ?? [])
    .map((name) => intentMap[name])
    .filter((intent): intent is GatewayIntentBits => intent !== undefined);
  const client = new Client({intents});
  // 💡 storeを保持するため実行系は1つを使い回す
  const vm = new IrVm(ir, options);
  const context = (extra: IrContext): IrContext => ({
    bot: {ping: Math.round(client.ws.ping), uptime: 0},
    ...extra,
  });
  const optionTypes: Record<string, ApplicationCommandOptionType> = {
    string: ApplicationCommandOptionType.String,
    integer: ApplicationCommandOptionType.Integer,
    boolean: ApplicationCommandOptionType.Boolean,
    number: ApplicationCommandOptionType.Number,
    user: ApplicationCommandOptionType.User,
    channel: ApplicationCommandOptionType.Channel,
    role: ApplicationCommandOptionType.Role,
    mentionable: ApplicationCommandOptionType.Mentionable,
    attachment: ApplicationCommandOptionType.Attachment,
  };
  const optionJson = (o: IrOption): ApplicationCommandOptionData =>
    ({
      name: o.name,
      description: o.description || o.name,
      type:
        optionTypes[o.type ?? 'string'] ?? ApplicationCommandOptionType.String,
      required: Boolean(o.required),
      choices: (o.choices ?? []).map((c) => ({
        name: c.name,
        value: c.value,
      })),
    }) as ApplicationCommandOptionData;
  // 💡 command_groupは入れ子のオプションとして登録する
  const commandJson = (): ApplicationCommandDataResolvable[] => {
    const top: ApplicationCommandDataResolvable[] = [];
    const byPath = new Map<
      string,
      ChatInputApplicationCommandData & {
        options: ApplicationCommandOptionData[];
      }
    >();
    for (const cmd of ir.commands ?? []) {
      const path = cmd.path ?? [cmd.name];
      if (path.length === 1) {
        top.push({
          name: cmd.name,
          description: cmd.description || cmd.name,
          options: (cmd.options ?? []).map(optionJson),
        });
        continue;
      }
      let parent = byPath.get(path[0]!);
      if (!parent) {
        const group = (ir.command_groups ?? []).find((g) => g.name === path[0]);
        parent = {
          name: path[0]!,
          description: group?.description || path[0]!,
          options: [],
        };
        byPath.set(path[0]!, parent);
        top.push(parent);
      }
      const leaf = {
        name: path[path.length - 1]!,
        type: ApplicationCommandOptionType.Subcommand,
        description: cmd.description || cmd.name,
        options: (cmd.options ?? []).map(optionJson),
      } as ApplicationCommandOptionData;
      if (path.length === 2) {
        parent.options.push(leaf);
      } else {
        let sub = parent.options.find(
          (o) =>
            o.type === ApplicationCommandOptionType.SubcommandGroup &&
            o.name === path[1],
        ) as
          | (ApplicationCommandOptionData & {
              options: ApplicationCommandOptionData[];
            })
          | undefined;
        if (!sub) {
          sub = {
            name: path[1]!,
            type: ApplicationCommandOptionType.SubcommandGroup,
            description: path[1]!,
            options: [],
          } as ApplicationCommandOptionData & {
            options: ApplicationCommandOptionData[];
          };
          parent.options.push(sub);
        }
        sub.options.push(leaf);
      }
    }
    for (const cmd of ir.context_menus ?? []) {
      top.push({
        name: cmd.name,
        type:
          cmd.kind === 'context_message'
            ? ApplicationCommandType.Message
            : ApplicationCommandType.User,
      });
    }
    return top;
  };
  const showModal = async (
    interaction: Exclude<RepliableInteraction, ModalSubmitInteraction>,
    action: ShowModalAction,
  ): Promise<void> => {
    const modal = new ModalBuilder()
      .setCustomId(action.modal)
      .setTitle(action.title || action.modal);
    const defaults =
      typeof action.defaults === 'object' && action.defaults !== null
        ? (action.defaults as Record<string, Value>)
        : {};
    for (const f of action.fields ?? []) {
      const input = new TextInputBuilder()
        .setCustomId(f.name)
        .setLabel(f.label || f.name)
        .setStyle(
          f.style === 'paragraph'
            ? TextInputStyle.Paragraph
            : TextInputStyle.Short,
        )
        .setRequired(Boolean(f.required));
      if (f.placeholder) input.setPlaceholder(f.placeholder);
      const preset = defaults[f.name] ?? f.default;
      if (preset) input.setValue(String(preset));
      if (f.min_length) input.setMinLength(f.min_length);
      if (f.max_length) input.setMaxLength(f.max_length);
      modal.addComponents(
        new ActionRowBuilder<TextInputBuilder>().addComponents(input),
      );
    }
    await interaction.showModal(modal);
  };
  const discordPayload = (
    action: MessageAction,
    forEdit = false,
  ): BaseMessageOptions & {
    flags?: number;
    poll?: {
      question: {text: string};
      answers: Array<{text: string; emoji?: string}>;
      duration: number;
      allowMultiselect: boolean;
    };
    messageReference?: string;
    stickers?: string[];
  } => {
    const parse: MessageMentionTypes[] = [];
    const allow = action.payload?.allow_mentions ?? [];
    if (allow.includes('everyone')) parse.push('everyone');
    if (allow.includes('users')) parse.push('users');
    if (allow.includes('roles')) parse.push('roles');
    const payload: ReturnType<typeof discordPayload> = {
      content: action.text || undefined,
      allowedMentions: {
        parse,
        repliedUser: allow.includes('replied_user'),
      },
    };
    // 🔕 silent送信だけ通知抑制flagsを付ける（編集では付けない）
    const flags = messageSendFlags(action, {forEdit});
    if (flags) payload.flags = flags;
    if (action.embeds?.length) {
      payload.embeds = action.embeds.map((embed) => {
        const builder = new EmbedBuilder();
        const text = (key: string): string =>
          typeof embed[key] === 'string' ? embed[key] : '';
        if (text('title')) builder.setTitle(text('title'));
        if (text('description')) {
          builder.setDescription(text('description'));
        }
        if (text('url')) builder.setURL(text('url'));
        if (text('color')) {
          builder.setColor(text('color') as ColorResolvable);
        }
        if (text('author')) {
          builder.setAuthor({
            name: text('author'),
            url: text('author_url') || undefined,
            iconURL: text('author_icon') || undefined,
          });
        }
        if (text('thumbnail')) builder.setThumbnail(text('thumbnail'));
        if (text('image')) builder.setImage(text('image'));
        if (text('footer')) {
          builder.setFooter({
            text: text('footer'),
            iconURL: text('footer_icon') || undefined,
          });
        }
        if (embed['timestamp']) builder.setTimestamp(new Date());
        for (const f of embed.fields ?? []) {
          builder.addFields({
            name: f.name,
            value: f.value,
            inline: Boolean(f.inline),
          });
        }
        return builder;
      });
    }
    if (action.buttons?.length) {
      const styles: Record<string, ButtonStyle> = {
        primary: ButtonStyle.Primary,
        secondary: ButtonStyle.Secondary,
        success: ButtonStyle.Success,
        danger: ButtonStyle.Danger,
        link: ButtonStyle.Link,
      };
      const components: Array<ActionRowBuilder<ButtonBuilder>> = [];
      for (let i = 0; i < action.buttons.length; i += 5) {
        const row = new ActionRowBuilder<ButtonBuilder>();
        for (const button of action.buttons.slice(i, i + 5)) {
          const builder = new ButtonBuilder()
            .setLabel(button.label)
            .setStyle(styles[button.style] ?? ButtonStyle.Primary)
            .setDisabled(Boolean(button.disabled));
          if (button.style === 'link' && button.url) {
            builder.setURL(String(button.url));
          } else {
            builder.setCustomId(button.id);
          }
          if (button.emoji) builder.setEmoji(String(button.emoji));
          row.addComponents(builder);
        }
        components.push(row);
      }
      payload.components = components;
    }
    if (action.selects?.length) {
      const rows: Array<ActionRowBuilder<
        | StringSelectMenuBuilder
        | UserSelectMenuBuilder
        | RoleSelectMenuBuilder
        | ChannelSelectMenuBuilder
        | MentionableSelectMenuBuilder
      >> = [];
      const channelTypes: Record<string, ChannelType> = {
        text: ChannelType.GuildText,
        voice: ChannelType.GuildVoice,
        category: ChannelType.GuildCategory,
        news: ChannelType.GuildAnnouncement,
        announcement: ChannelType.GuildAnnouncement,
        thread: ChannelType.PublicThread,
        forum: ChannelType.GuildForum,
        stage: ChannelType.GuildStageVoice,
      };
      for (const sel of action.selects) {
        const builders = {
          string: StringSelectMenuBuilder,
          user: UserSelectMenuBuilder,
          role: RoleSelectMenuBuilder,
          channel: ChannelSelectMenuBuilder,
          mentionable: MentionableSelectMenuBuilder,
        } as const;
        const Builder =
          builders[sel.kind as keyof typeof builders] ??
          StringSelectMenuBuilder;
        const builder = new Builder()
          .setCustomId(sel.id)
          .setMinValues(sel.min_values ?? 1)
          .setMaxValues(sel.max_values ?? 1)
          .setDisabled(Boolean(sel.disabled));
        if (sel.placeholder) builder.setPlaceholder(sel.placeholder);
        if (sel.kind === 'string' && builder instanceof StringSelectMenuBuilder) {
          builder.addOptions(
            sel.options.map((o) => ({
              label: String(o.label),
              value: String(o.value),
              description: o.description || undefined,
              emoji: o.emoji ? String(o.emoji) : undefined,
              default: Boolean(o.default),
            })),
          );
        }
        if (sel.kind === 'channel' && builder instanceof ChannelSelectMenuBuilder) {
          builder.setChannelTypes(
            sel.channel_types
              .map((t) => channelTypes[t])
              .filter((t): t is ChannelType => t !== undefined),
          );
        }
        rows.push(
          new ActionRowBuilder<typeof builder>().addComponents(builder),
        );
      }
      payload.components = [...(payload.components ?? []), ...rows];
    }
    if (action.poll) {
      payload.poll = {
        question: {text: action.poll.question ?? ''},
        answers: action.poll.answers.map((a) => ({
          text: a.text,
          emoji: a.emoji ? String(a.emoji) : undefined,
        })),
        duration: Number(action.poll.duration_hours ?? 24),
        allowMultiselect: Boolean(action.poll.multiple),
      };
    }
    const reference = action.payload?.reference;
    if (reference) {
      const id =
        typeof reference === 'object' && !Array.isArray(reference)
          ? (reference as Record<string, Value>).id
          : reference;
      if (id) payload.messageReference = String(id);
    }
    const media = action.payload?.media_urls ?? [];
    if (media.length) {
      payload.content = [payload.content, ...media.map(([, url]) => url)]
        .filter(Boolean)
        .join('\n');
    }
    const stickers = action.payload?.stickers ?? [];
    if (stickers.length) {
      payload.stickers = stickers.map((st) =>
        String(
          typeof st === 'object' && !Array.isArray(st)
            ? (st as Record<string, Value>).id
            : st,
        ),
      );
    }
    return payload;
  };
  // 🔕 ephemeralとsilentはflagsへビットORで合成する
  const replyPayload = (action: MessageAction): InteractionReplyOptions => ({
    ...discordPayload(action),
    flags: messageSendFlags(action, {ephemeral: action.ephemeral}),
  });
  const scheduledReminders = new Set<string>();
  const armReminders = (base: IrContext): void => {
    for (const record of vm.pendingReminders) {
      if (scheduledReminders.has(record.id)) continue;
      scheduledReminders.add(record.id);
      let delay = Number(record.delay_seconds ?? 0) * 1000;
      if (record.at_text) {
        delay = Math.max(
          0,
          new Date(String(record.at_text)).getTime() - Date.now(),
        );
      }
      setTimeout(
        () => {
          void (async () => {
            vm.pendingReminders = vm.pendingReminders.filter(
              (r) => r.id !== record.id,
            );
            vm.storeData['__reminders__'] = vm.pendingReminders;
            vm.actions = [];
            try {
              vm.runReminder(record.name, record.args ?? [], base);
              for (const a of vm.actions) {
                const channelObject = base['channelObject'] as
                  | {send: (payload: BaseMessageOptions) => Promise<unknown>}
                  | undefined;
                if (a.kind === 'send' && channelObject) {
                  await channelObject.send(discordPayload(a));
                } else if ('text' in a && a.text) {
                  console.log(a.text);
                }
              }
            } catch (e) {
              console.error(e instanceof Error ? e.message : String(e));
            }
          })();
        },
        Math.min(delay, 2147483647),
      );
    }
  };
  const runActions = async (
    interaction: RepliableInteraction,
    actions: Action[],
    base: IrContext,
  ): Promise<void> => {
    for (const a of actions) {
      if (a.kind === 'show_modal') {
        if (!interaction.isModalSubmit()) {
          await showModal(interaction, a);
        }
      } else if (a.kind === 'reply' || a.kind === 'followup') {
        if (interaction.replied || interaction.deferred) {
          await interaction.followUp(replyPayload(a));
        } else {
          await interaction.reply(replyPayload(a));
        }
      } else if (a.kind === 'update') {
        if (interaction.isMessageComponent()) {
          await interaction.update(discordPayload(a, true));
        }
      } else if (
        a.kind === 'typing' &&
        interaction.channel &&
        'sendTyping' in interaction.channel
      ) {
        await interaction.channel.sendTyping();
      } else if (
        a.kind === 'edit_message' &&
        interaction.channel &&
        'messages' in interaction.channel &&
        a.target
      ) {
        const message = await interaction.channel.messages.fetch(
          String(a.target),
        );
        await message.edit(discordPayload(a, true));
      } else if (
        a.kind === 'send' &&
        interaction.channel &&
        'send' in interaction.channel
      ) {
        await interaction.channel.send(discordPayload(a));
      } else if (a.kind === 'defer') {
        await interaction.deferReply({
          flags: a.ephemeral ? MessageFlags.Ephemeral : undefined,
        });
      } else if ('text' in a && a.text) {
        console.log(a.text);
      }
    }
    armReminders(base);
  };
  client.once(Events.ClientReady, () => {
    void (async () => {
      vm.actions = [];
      vm.runHandler('ready', context({}));
      for (const a of vm.actions) {
        if ('text' in a && a.text) console.log(a.text);
      }
      await client.application?.commands.set(commandJson());
      // 💡 定時実行: intervalは周期、dailyは次の時刻まで待って周期化
      for (const sc of ir.schedules ?? []) {
        const fire = (): void => {
          vm.actions = [];
          try {
            vm.runSchedule(sc.name, context({}));
            for (const a of vm.actions) {
              if ('text' in a && a.text) console.log(a.text);
            }
          } catch (e) {
            console.error(e instanceof Error ? e.message : String(e));
          }
        };
        if (sc.kind === 'interval' && (sc.interval_seconds ?? 0) > 0) {
          setInterval(fire, (sc.interval_seconds ?? 0) * 1000);
        } else if (sc.kind === 'daily' && sc.time) {
          const [hh, mm] = sc.time.split(':').map(Number);
          const arm = (): void => {
            const now = new Date();
            const next = new Date(now);
            next.setHours(hh ?? 0, mm || 0, 0, 0);
            if (next <= now) next.setDate(next.getDate() + 1);
            setTimeout(() => {
              fire();
              arm();
            }, next.getTime() - now.getTime());
          };
          arm();
        }
      }
    })();
  });
  client.on(Events.MessageCreate, (message: Message) => {
    void (async () => {
      if (message.author.bot) return;
      const base = context({
        message: {
          id: message.id,
          content: message.content,
          author: {bot: message.author.bot},
          embeds: message.embeds.map(embedRecord),
          embed_count: message.embeds.length,
        },
        channel: {id: message.channelId},
        channelObject: message.channel,
        guild: {id: message.guildId ?? 'dm'},
        member: {
          id: message.author.id,
          mention: `<@${message.author.id}>`,
        },
        author: {
          id: message.author.id,
          mention: `<@${message.author.id}>`,
        },
      });
      vm.actions = [];
      vm.runHandler('message', base);
      // 💡 プレフィックスコマンドは宣言した接頭辞と名前・別名だけ受ける
      for (const cmd of ir.prefix_commands ?? []) {
        const prefix = cmd.prefix ?? ir.bot.prefix ?? '';
        if (!prefix || !message.content.startsWith(prefix)) continue;
        const rest = message.content.slice(prefix.length).trim();
        const [name, ...parts] = rest.split(/\s+/);
        if (name !== cmd.name && !(cmd.aliases ?? []).includes(name ?? '')) {
          continue;
        }
        const optionsForCommand: Record<string, Value> = {};
        (cmd.options ?? []).forEach((opt, i) => {
          optionsForCommand[opt.name] =
            i === (cmd.options ?? []).length - 1
              ? parts.slice(i).join(' ')
              : parts[i];
        });
        vm.runPrefixCommand(name ?? '', optionsForCommand, base);
        break;
      }
      for (const a of vm.actions) {
        if (a.kind === 'reply') {
          await message.reply(discordPayload(a));
        } else if (a.kind === 'send' && 'send' in message.channel) {
          await message.channel.send(discordPayload(a));
        } else if ('text' in a && a.text) {
          console.log(a.text);
        }
      }
      armReminders(base);
    })();
  });
  client.on(Events.InteractionCreate, (interaction: Interaction) => {
    void (async () => {
      if (!interaction.isRepliable()) return;
      const base = context({
        channel: {id: interaction.channelId},
        channelObject: interaction.channel,
        guild: {id: interaction.guildId ?? 'dm'},
        member: {
          id: interaction.user.id,
          mention: `<@${interaction.user.id}>`,
        },
        author: {
          id: interaction.user.id,
          mention: `<@${interaction.user.id}>`,
        },
      });
      vm.actions = [];
      if (interaction.isModalSubmit()) {
        const modal = (ir.modals ?? []).find(
          (m) => m.id === interaction.customId,
        );
        const values: Record<string, Value> = {};
        for (const field of modal?.fields ?? []) {
          values[field.name] = interaction.fields.getTextInputValue(field.name);
        }
        vm.runModal(interaction.customId, values, base);
        await runActions(interaction, vm.actions, base);
        return;
      }
      if (
        interaction.isStringSelectMenu() ||
        interaction.isUserSelectMenu() ||
        interaction.isRoleSelectMenu() ||
        interaction.isChannelSelectMenu() ||
        interaction.isMentionableSelectMenu()
      ) {
        const selected = interaction.values ?? [];
        vm.runHandler(
          'select',
          {...base, selected, value: selected[0] ?? null},
          interaction.customId,
        );
        await runActions(interaction, vm.actions, base);
        return;
      }
      if (interaction.isButton()) {
        vm.runHandler('button', base, interaction.customId);
        await runActions(interaction, vm.actions, base);
        return;
      }
      if (interaction.isContextMenuCommand()) {
        const target = interaction.isUserContextMenuCommand()
          ? {
              id: interaction.targetUser.id,
              name: interaction.targetUser.username,
              display_name:
                interaction.targetMember &&
                'displayName' in interaction.targetMember
                  ? interaction.targetMember.displayName
                  : interaction.targetUser.username,
            }
          : {
              id: interaction.targetMessage.id,
              content: interaction.targetMessage.content,
              embeds:
                interaction.targetMessage.embeds.map(embedRecord),
              embed_count: interaction.targetMessage.embeds.length,
            };
        vm.runContextMenu(
          interaction.commandName,
          {...base, target},
          interaction.isUserContextMenuCommand()
            ? 'context_user'
            : 'context_message',
        );
        await runActions(interaction, vm.actions, base);
        return;
      }
      if (!interaction.isChatInputCommand()) return;
      const optionsForCommand: Record<string, Value> = {};
      const collect = (data: readonly CommandInteractionOption[]): void => {
        for (const o of data) {
          if (o.options) collect(o.options);
          else optionsForCommand[o.name] = o.value;
        }
      };
      collect(interaction.options.data);
      const path = [
        interaction.commandName,
        interaction.options.getSubcommandGroup(false),
        interaction.options.getSubcommand(false),
      ]
        .filter(Boolean)
        .join(' ');
      vm.runCommand(path, optionsForCommand, base);
      await runActions(interaction, vm.actions, base);
    })();
  });
  // 💡 トークンはここでだけ環境から読む
  const token = process.env['DISCORD_TOKEN'];
  if (!token) {
    throw new Error(
      'DISCORD_TOKENが設定されていません。' +
        '実接続する場合は環境変数で渡してください。',
    );
  }
  await client.login(token);
  return client;
}
