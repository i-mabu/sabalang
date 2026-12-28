// 📌 TypeScript実行系のテスト
// 💡 ビルド済みdistを読み、意味論と安全機構を確かめる。
import assert from 'node:assert/strict';
import {mkdtempSync, readFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {
  IrVm,
  messageSendFlags,
  parseIr,
  runDryRun,
} from '../dist/index.js';

const literal = (value) => ({kind: 'literal', value, line: 1});
const reply = (text) => ({
  op: 'reply',
  value: literal(text),
  payload: null,
  ephemeral: false,
  line: 1,
});
const baseIr = (extra = {}) => ({
  format: 'sabalang-ir',
  version: 4,
  bot: {name: 'test', intents: [], prefix: '!'},
  handlers: [],
  commands: [],
  command_groups: [],
  stores: [],
  schedules: [],
  modals: [],
  context_menus: [],
  prefix_commands: [],
  reminders: [],
  histories: [],
  functions: [],
  ...extra,
});

test('未知の版と違う形式は日本語エラーで拒否する', () => {
  assert.throws(
    () => parseIr(baseIr({version: 99})),
    /中間表現の版に対応していません: 99（対応: 1, 2, 3, 4）/,
  );
  assert.throws(
    () => parseIr(baseIr({format: 'other'})),
    /中間表現の形式が違います: other/,
  );
  for (const version of [1, 2, 3, 4]) {
    assert.equal(parseIr(baseIr({version})).version, version);
  }
});

test('dry-runは決まった順で実行する', () => {
  const ir = baseIr({
    handlers: [
      {event: 'message', target_id: null, body: [reply('message')]},
      {event: 'ready', target_id: null, body: [reply('ready')]},
      {
        event: 'modal',
        target_id: 'm',
        body: [reply('modal')],
      },
    ],
    commands: [
      {name: 'cmd', path: ['cmd'], options: [], body: [reply('command')]},
    ],
    context_menus: [
      {
        name: 'menu',
        kind: 'context_user',
        options: [],
        body: [reply('context')],
      },
    ],
    prefix_commands: [
      {name: 'pre', aliases: [], options: [], body: [reply('prefix')]},
    ],
    modals: [{id: 'm', title: '題', fields: []}],
    schedules: [{name: 's', kind: 'interval', body: [reply('schedule')]}],
    reminders: [{name: 'r', params: [], body: [reply('reminder')]}],
  });
  const texts = runDryRun(ir).map((a) => a.text);
  assert.deepEqual(texts, [
    'ready',
    'message',
    'command',
    'context',
    'prefix',
    'modal',
    'schedule',
    'reminder',
  ]);
});

test('メンションは許可宣言がない限り無効化する', () => {
  const ir = baseIr({
    commands: [
      {
        name: 'cmd',
        path: ['cmd'],
        options: [],
        body: [reply('@everyone @here')],
      },
    ],
  });
  assert.equal(runDryRun(ir)[0].text, '@ everyone @ here');
});

test('命令数上限は空のwhileでも止める', () => {
  const ir = baseIr({
    commands: [
      {
        name: 'cmd',
        path: ['cmd'],
        options: [],
        body: [
          {
            op: 'while',
            condition: literal(true),
            body: [],
            line: 1,
          },
        ],
      },
    ],
  });
  assert.throws(() => runDryRun(ir), /命令数上限 10000/);
});

test('store・history・reminderを保存先へ残す', () => {
  const dir = mkdtempSync(join(tmpdir(), 'saba-ts-'));
  const storePath = join(dir, 'store.json');
  const ir = baseIr({
    stores: [
      {
        scope: 'member',
        fields: [{name: 'points', has_default: true, default: 0}],
      },
    ],
    histories: [{name: 'logs', limit: 10}],
    reminders: [{name: 'water', params: ['text'], body: []}],
    commands: [
      {
        name: 'cmd',
        path: ['cmd'],
        options: [],
        body: [
          {
            op: 'assign_property',
            target: {kind: 'var', name: 'member_store', line: 1},
            name: 'points',
            assign_op: '+=',
            value: literal(3),
            line: 1,
          },
          {
            op: 'expr',
            value: {
              kind: 'call',
              name: 'append_record',
              args: [
                literal('logs'),
                {kind: 'var', name: 'member', line: 1},
                {kind: 'record', items: [['event', literal('x')]], line: 1},
              ],
              line: 1,
            },
            line: 1,
          },
          {
            op: 'remind',
            name: 'water',
            args: [literal('飲んで')],
            delay_seconds: literal(60),
            at_text: null,
            line: 1,
          },
        ],
      },
    ],
  });
  const vm = new IrVm(ir, {storePath});
  vm.runCommand('cmd', {}, {member: {id: 'm1'}, guild: {id: 'g1'}});
  const saved = JSON.parse(readFileSync(storePath, 'utf-8'));
  assert.equal(saved['member:g1:m1'].points, 3);
  assert.equal(saved['__histories__'].logs[0].record.event, 'x');
  assert.equal(saved['__reminders__'][0].name, 'water');
  // 💡 次の実行系でも読み戻せる
  const vm2 = new IrVm(ir, {storePath});
  assert.equal(vm2.pendingReminders.length, 1);
});

test('Embedとボタンのpayloadを評価する', () => {
  const ir = baseIr({
    commands: [
      {
        name: 'panel',
        path: ['panel'],
        options: [],
        body: [
          {
            op: 'reply',
            value: null,
            ephemeral: false,
            line: 1,
            payload: {
              content: literal('選んで'),
              embeds: [
                {
                  items: [['title', literal('題 @everyone'), 1]],
                  fields: [
                    {
                      name: literal('状態'),
                      value: literal('稼働中'),
                      inline: true,
                    },
                  ],
                },
              ],
              buttons: [
                {
                  id: 'yes',
                  label: literal('はい'),
                  style: 'success',
                  url: null,
                  emoji: null,
                  disabled: false,
                  persistent: false,
                },
              ],
              timeout: null,
              owner_only: false,
              allow_mentions: [],
              allow_targets: [],
            },
          },
        ],
      },
    ],
  });
  const [action] = runDryRun(ir);
  assert.equal(action.text, '選んで');
  assert.equal(action.embeds[0].title, '題 @ everyone');
  assert.deepEqual(action.embeds[0].fields, [
    {name: '状態', value: '稼働中', inline: true},
  ]);
  assert.equal(action.buttons[0].id, 'yes');
  assert.equal(action.payload.allow_mentions.length, 0);
});

test('プロトタイプ経由の逃げ道を塞ぐ', () => {
  const ir = baseIr({
    stores: [
      {
        scope: 'member',
        fields: [{name: 'points', has_default: true, default: 0}],
      },
    ],
    commands: [
      {
        name: 'cmd',
        path: ['cmd'],
        options: [],
        body: [
          {
            op: 'assign_property',
            target: {kind: 'var', name: 'member_store', line: 1},
            name: '__proto__',
            assign_op: '=',
            value: {
              kind: 'record',
              items: [['polluted', literal(true)]],
              line: 1,
            },
            line: 1,
          },
        ],
      },
    ],
  });
  assert.throws(() => runDryRun(ir), /保存先が見つかりません/);
  assert.equal({}.polluted, undefined);
});

// 🧪 silent送信は通知抑制flags（4096）になり、既定と編集では立たない
test('silent送信のflags', () => {
  const payloadIr = (silent) =>
    baseIr({
      commands: [
        {
          name: 'cmd',
          path: ['cmd'],
          options: [],
          body: [
            {
              op: 'reply',
              value: null,
              ephemeral: false,
              line: 1,
              payload: {
                content: literal('静かに送る'),
                embeds: [],
                buttons: [],
                selects: [],
                poll: null,
                reference: null,
                stickers: [],
                media_urls: [],
                pages: [],
                timeout: null,
                owner_only: false,
                ...(silent === undefined ? {} : {silent}),
                allow_mentions: [],
                allow_targets: [],
              },
            },
          ],
        },
      ],
    });
  // 🔕 silent=trueは評価後payloadへ残りflags 4096になる
  const [silentAction] = runDryRun(payloadIr(true));
  assert.equal(silentAction.payload.silent, true);
  assert.equal(messageSendFlags(silentAction), 4096);
  // 💡 ephemeral（64）とはビットORで合成する
  assert.equal(
    messageSendFlags(silentAction, {ephemeral: true}),
    4096 | 64,
  );
  // 💡 既定（欠落・false）と編集ではflagsを付けない
  for (const silent of [undefined, false]) {
    const [action] = runDryRun(payloadIr(silent));
    assert.equal(action.payload.silent, false);
    assert.equal(messageSendFlags(action), undefined);
  }
  assert.equal(
    messageSendFlags(silentAction, {forEdit: true}),
    undefined,
  );
});

// 🧪 コマンド実行制限と登録反映
import {commandNotice, registrationPlan} from '../dist/index.js';
test('コマンド実行制限と登録反映', () => {
  const ir = baseIr({
    bot: {name: 'test', intents: [], prefix: '!',
      owner_ids: ['111111111111111111'], owner_env: ''},
  });
  const cooldowns = new Map();
  const actor = {
    userId: '999999999999999999', guildId: '222',
    channelId: '444', context: 'guild', installUser: false,
    permissions: 8192n, botPermissions: 8192n,
  };
  assert.equal(commandNotice(ir,
    {name: 'ping', kind: 'slash', body: []}, actor, cooldowns), '');
  const mod = {name: 'mod', kind: 'slash', body: [],
    permissions: ['manage_messages'],
    bot_permissions: ['ban_members']};
  // 🔐 Botにban_membersが無ければ案内文で拒否する
  assert.equal(commandNotice(ir, mod, actor, cooldowns),
    'Botに必要な権限がありません。' +
    'Botの権限とロール順位を確認してください。');
  assert.equal(commandNotice(ir, mod,
    {...actor, botPermissions: 8196n}, cooldowns), '');
  assert.equal(commandNotice(ir, mod,
    {...actor, botPermissions: 8n}, cooldowns), '');
  assert.equal(commandNotice(ir, mod,
    {...actor, botPermissions: null}, cooldowns), '');
  const only = {name: 'only', kind: 'slash', body: [],
    bot_permissions: ['ban_members']};
  assert.equal(commandNotice(ir, only,
    {...actor, guildId: '', context: 'bot_dm',
     botPermissions: 0n}, cooldowns), '');
  assert.notEqual(commandNotice(ir, only,
    {...actor, botPermissions: 0n}, cooldowns), '');
  // 🔐 オーナー・チャンネル・installs・クールダウン
  const own = {name: 'own', kind: 'slash', body: [],
    bot_owner_only: true};
  assert.notEqual(commandNotice(ir, own, actor, cooldowns), '');
  assert.equal(commandNotice(ir, own,
    {...actor, userId: '111111111111111111'}, cooldowns), '');
  assert.notEqual(commandNotice(ir,
    {name: 'x', kind: 'slash', body: [], channel_ids: ['555']},
    actor, cooldowns), '');
  assert.notEqual(commandNotice(ir,
    {name: 'ping', kind: 'slash', body: []},
    {...actor, installUser: true}, cooldowns), '');
  const slow = {name: 'slow', kind: 'slash', body: [],
    cooldown_seconds: 60, cooldown_scope: 'user',
    cooldown_rate: 1};
  assert.equal(commandNotice(ir, slow, actor, cooldowns), '');
  assert.notEqual(commandNotice(ir, slow, actor, cooldowns), '');
  // 💡 登録: 表示制御とサーバー限定登録
  const plan = registrationPlan(baseIr({
    commands: [
      {...mod, path: ['mod'], description: 'mod', options: [],
       contexts: ['guild'], installs: ['guild', 'user']},
      {name: 'local', path: ['local'], description: 'local',
       guild_ids: ['222'], options: [], body: []},
      {name: 'show', path: ['point', 'show'],
       description: 'show', options: [], body: []},
    ],
    command_groups: [{
      name: 'point', description: 'point',
      permissions: ['manage_guild'],
      contexts: ['guild', 'bot_dm'], guild_ids: ['333'],
      groups: []}],
  }));
  assert.equal(plan.global.length, 1);
  assert.equal(plan.global[0].defaultMemberPermissions, 8192n);
  assert.deepEqual(plan.global[0].contexts, [0]);
  assert.deepEqual(plan.global[0].integrationTypes, [0, 1]);
  assert.equal(plan.guilds['222'].length, 1);
  assert.equal(plan.guilds['333'].length, 1);
  assert.equal(plan.guilds['333'][0].defaultMemberPermissions, 32n);
});
