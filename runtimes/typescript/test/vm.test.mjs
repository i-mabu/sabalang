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
    /中間表現の版に対応していません: 99（対応: 1, 2, 3, 4, 5）/,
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

// 🧪 IR v5: ホスト境界・dry-run順序・store・実接続配線
import {writeFileSync} from 'node:fs';
import {spawn} from 'node:child_process';
import {
  autocompleteChoices,
  discordMessagePayload,
  resolveLocalAttachmentPath,
  runDiscord,
  validateHttpUrl,
} from '../dist/index.js';

const vr = (name) => ({kind: 'var', name, line: 1});
const call = (name, ...args) => ({kind: 'call', name, args, line: 1});
const logStmt = (value) => ({op: 'log', value, level: 'info', line: 1});
const v5Ir = (extra = {}) =>
  baseIr({
    version: 5,
    bot: {
      name: 'test',
      intents: [],
      prefix: '!',
      guild_leave: true,
      env_allow: ['SABA_ALLOWED_GUILD_IDS', 'SABA_API_BASE_URL'],
      env_override: ['SABA_ALLOWED_GUILD_IDS'],
      http_allow_hosts: ['api.example.com'],
      http_timeout: 5,
      http_max_bytes: 262144,
    },
    ...extra,
  });
const handler = (event, body, extra = {}) => ({event, body, ...extra});

test('IR v5受理とenv境界', () => {
  assert.deepEqual(runDryRun(v5Ir()), []);
  const ir = v5Ir({
    handlers: [
      handler('ready', [
        logStmt(call('env', literal('SABA_API_BASE_URL'), literal('既定'))),
        {
          op: 'expr',
          line: 1,
          value: call(
            'env_list_add',
            literal('SABA_ALLOWED_GUILD_IDS'),
            literal('111'),
          ),
        },
        logStmt(
          call(
            'join',
            call('env_list', literal('SABA_ALLOWED_GUILD_IDS')),
            literal(','),
          ),
        ),
      ]),
    ],
  });
  const actions = runDryRun(ir);
  assert.equal(actions[0].text, '既定');
  assert.equal(actions[1].text, '111');
  for (const name of ['HOME', 'DISCORD_TOKEN', 'DATABASE_URL']) {
    const bad = v5Ir({
      handlers: [handler('ready', [logStmt(call('env', literal(name)))])],
    });
    assert.throws(() => runDryRun(bad), /環境変数/);
  }
});

test('http境界とdry-run決定的応答', () => {
  const ir = v5Ir({
    commands: [
      {
        name: 'check',
        path: ['check'],
        options: [],
        body: [
          logStmt({
            kind: 'property',
            name: 'status',
            line: 1,
            target: call(
              'http_get',
              literal('https://api.example.com/status'),
              literal({}),
            ),
          }),
        ],
      },
    ],
  });
  const actions = runDryRun(ir);
  assert.equal(actions[0].kind, 'host_call');
  assert.equal(actions[1].text, '200');
  assert.throws(
    () =>
      validateHttpUrl('https://evil.example.com/', ['api.example.com'], false, 1),
    /許可/,
  );
  assert.throws(
    () => validateHttpUrl('https://8.8.8.8/', ['8.8.8.8'], false, 1),
    /IP/,
  );
  assert.doesNotThrow(() =>
    validateHttpUrl('http://127.0.0.1:8080/', [], false, 1, [
      '127.0.0.1:8080',
    ]),
  );
});

test('actionとmessage_effectと添付', () => {
  const payload = {
    content: literal('添付です'),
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
    silent: false,
    allow_mentions: [],
    allow_targets: [],
    attachments: [call('local_file', literal('note.txt'))],
    clear_attachments: false,
  };
  const ir = v5Ir({
    commands: [
      {
        name: 'go',
        path: ['go'],
        options: [],
        body: [
          {
            op: 'action',
            name: 'leave_guild',
            line: 1,
            args: [vr('guild')],
            options: {reason: literal('許可サーバーではありません')},
            payload: null,
          },
          {
            op: 'let',
            name: 'sent',
            line: 1,
            value: {
              kind: 'message_effect',
              line: 1,
              stmt: {
                op: 'send',
                channel: vr('channel'),
                line: 1,
                payload: {...payload, content: literal('本文'), attachments: []},
              },
            },
          },
          logStmt({kind: 'property', name: 'id', line: 1, target: vr('sent')}),
          {op: 'reply', value: null, ephemeral: true, line: 1, payload},
        ],
      },
    ],
  });
  const actions = runDryRun(ir);
  assert.equal(actions[0].kind, 'action');
  assert.equal(actions[0].name, 'leave_guild');
  assert.deepEqual(actions[1].payload.attachments, []);
  assert.equal(actions[1].payload.clear_attachments, false);
  assert.equal(actions[2].text, 'dry-run-message-1');
  assert.equal(actions[3].payload.attachments[0].filename, 'note.txt');
  const denied = v5Ir({
    bot: {...v5Ir().bot, guild_leave: false},
    commands: ir.commands,
  });
  assert.throws(() => runDryRun(denied), /guild_leave/);
});

test('ホスト組み込みとdry-run順序', () => {
  const ir = v5Ir({
    handlers: [
      handler('ready', [logStmt(literal('ready'))]),
      handler('message', [logStmt(literal('message'))]),
      handler('member_join', [
        {op: 'expr', line: 1, value: call('session_set', literal('k'), literal('値'))},
        logStmt(call('session_get', literal('k'))),
        logStmt(call('has_permission', vr('author'), literal('administrator'))),
        logStmt(call('len', call('list_channels', vr('guild')))),
      ]),
      handler('button', [logStmt(vr('selected'))], {target_id: 'btn'}),
      handler(
        'modal',
        [
          logStmt({
            kind: 'template',
            line: 1,
            parts: [vr('capacity'), '/', vr('note')],
          }),
        ],
        {target_id: 'm'},
      ),
    ],
    commands: [
      {
        name: 'cmd',
        path: ['cmd'],
        options: [
          {name: 'need', required: true},
          {name: 'maybe', required: false},
        ],
        body: [
          logStmt({
            kind: 'template',
            line: 1,
            parts: [
              vr('need'),
              '/',
              {
                kind: 'binary',
                op: '==',
                line: 1,
                left: vr('maybe'),
                right: literal(null),
              },
            ],
          }),
        ],
      },
    ],
    modals: [{id: 'm', title: 'm', fields: [{name: 'capacity'}, {name: 'note'}]}],
  });
  assert.deepEqual(
    runDryRun(ir).map((a) => a.text),
    ['ready', 'message', '値', 'false', '1', 'テスト/true', 'テスト', '1/テスト'],
  );
});

test('store保存先（JSON・SQLite・共有）', () => {
  const dir = mkdtempSync(join(tmpdir(), 'saba-ts-store-'));
  const ir = v5Ir({
    stores: [
      {
        scope: 'guild',
        fields: [{name: 'count', has_default: true, default: 0}],
      },
      {
        scope: 'member',
        fields: [
          {name: 'total', has_default: true, default: 0, shared: true},
        ],
      },
    ],
    handlers: [
      handler('ready', [
        {
          op: 'assign_property',
          name: 'count',
          line: 1,
          assign_op: '=',
          target: vr('guild_store'),
          value: literal(3),
        },
        {
          op: 'assign_property',
          name: 'total',
          line: 1,
          assign_op: '=',
          target: vr('member_store'),
          value: literal(7),
        },
        {
          op: 'expr',
          line: 1,
          value: call(
            'env_list_add',
            literal('SABA_ALLOWED_GUILD_IDS'),
            literal('222'),
          ),
        },
      ]),
    ],
  });
  const ctx = {guild: {id: 'g1'}, author: {id: 'u1'}, member: {id: 'u1'}};
  const jsonPath = join(dir, 'store.json');
  const sharedJson = join(dir, 'shared.json');
  new IrVm(ir, {storePath: jsonPath, sharedStorePath: sharedJson}).runHandler(
    'ready',
    ctx,
  );
  assert.equal(JSON.parse(readFileSync(jsonPath, 'utf-8'))['guild:g1'].count, 3);
  const shared = JSON.parse(readFileSync(sharedJson, 'utf-8'));
  assert.equal(shared['member:g1:u1'].total, 7);
  assert.deepEqual(shared.__env_override__.SABA_ALLOWED_GUILD_IDS.add, ['222']);
  const dbPath = join(dir, 'store.db');
  const sharedDb = join(dir, 'shared.db');
  new IrVm(ir, {storePath: dbPath, sharedStorePath: sharedDb}).runHandler(
    'ready',
    ctx,
  );
  const vm = new IrVm(ir, {storePath: dbPath, sharedStorePath: sharedDb});
  assert.equal(vm.storeFor('guild', ctx).count, 3);
  assert.equal(vm.storeFor('member', ctx).total, 7);
});

test('autocompleteとper_guildと添付パス', () => {
  const ir = v5Ir({
    functions: [
      {
        name: 'suggest',
        params: ['value'],
        body: [
          {
            op: 'return',
            line: 1,
            value: {
              kind: 'list',
              line: 1,
              items: [
                vr('value'),
                {
                  kind: 'record',
                  line: 1,
                  items: [
                    ['name', literal('候補')],
                    ['value', literal('v')],
                  ],
                },
              ],
            },
          },
        ],
      },
    ],
    schedules: [
      {
        name: 'tick',
        kind: 'interval',
        interval_seconds: 60,
        per_guild: true,
        body: [
          logStmt({kind: 'property', name: 'name', line: 1, target: vr('guild')}),
        ],
      },
    ],
  });
  const vm = new IrVm(ir);
  assert.deepEqual(autocompleteChoices(vm.runAutocomplete('suggest', ['あ'], {})), [
    {name: 'あ', value: 'あ'},
    {name: '候補', value: 'v'},
  ]);
  vm.runSchedulePerGuild(
    'tick',
    [
      {id: '1', name: '一'},
      {id: '2', name: '二'},
    ],
    {},
  );
  assert.deepEqual(
    vm.actions.map((a) => a.text),
    ['一', '二'],
  );
  const dir = mkdtempSync(join(tmpdir(), 'saba-ts-files-'));
  writeFileSync(join(dir, 'note.txt'), 'hi');
  assert.equal(resolveLocalAttachmentPath('note.txt', dir).filename, 'note.txt');
  for (const bad of ['../note.txt', '/etc/passwd', 'run.exe']) {
    assert.throws(() => resolveLocalAttachmentPath(bad, dir));
  }
  const payload = discordMessagePayload(
    {
      text: 'x',
      payload: {
        attachments: [
          {local_path: 'note.txt', filename: 'note.txt', spoiler: true},
        ],
        clear_attachments: false,
      },
    },
    {baseDir: dir},
  );
  assert.equal(payload.files[0].name, 'SPOILER_note.txt');
});

test('実HTTP（allow_local・上限・timeout）', async () => {
  const child = spawn(
    'node',
    [
      '-e',
      `
    const http = require("node:http");
    const server = http.createServer((req, res) => {
      if (req.url === "/big") res.end("x".repeat(5000));
      else if (req.url === "/slow") {
        setTimeout(() => res.end("{}"), 3000);
      } else {
        res.writeHead(200, {"content-type": "application/json"});
        res.end(JSON.stringify({hello: "world"}));
      }
    });
    server.listen(0, "127.0.0.1", () =>
      console.log(server.address().port));
  `,
    ],
    {stdio: ['ignore', 'pipe', 'inherit']},
  );
  try {
    const port = await new Promise((resolve) => {
      child.stdout.once('data', (data) =>
        resolve(Number(String(data).trim())),
      );
    });
    const base = `http://127.0.0.1:${port}`;
    const ir = v5Ir({
      bot: {
        ...v5Ir().bot,
        http_allow_hosts: [],
        http_allow_local: [`127.0.0.1:${port}`],
      },
      functions: [
        {
          name: 'probe',
          params: ['url', 'options'],
          body: [
            {
              op: 'return',
              line: 1,
              value: {
                kind: 'list',
                line: 1,
                items: [call('http_get', vr('url'), vr('options'))],
              },
            },
          ],
        },
      ],
    });
    const vm = new IrVm(ir, {environ: {}});
    const [ok] = vm.runAutocomplete('probe', [`${base}/`, {}], {});
    assert.equal(ok.status, 200);
    assert.equal(ok.json.hello, 'world');
    assert.throws(
      () => vm.runAutocomplete('probe', [`${base}/big`, {max_bytes: 1024}], {}),
      /上限/,
    );
    assert.throws(
      () => vm.runAutocomplete('probe', [`${base}/slow`, {timeout: 0.5}], {}),
      /タイムアウト/,
    );
  } finally {
    child.kill();
  }
});

test('Gatewayとaction実行（モックclient）', async () => {
  const calls = [];
  const channel = {
    id: 'c1',
    name: 'general',
    type: 0,
    permissionOverwrites: {cache: new Map()},
    messages: {cache: new Map()},
    send: async (payload) => {
      calls.push(['send', payload.content]);
      return {id: 'm9'};
    },
  };
  const guild = {
    id: 'g1',
    name: 'guild',
    ownerId: 'u1',
    channels: {cache: new Map([['c1', channel]])},
    roles: {cache: new Map(), everyone: {id: 'g1'}},
    members: {cache: new Map(), me: null},
    systemChannel: channel,
    leave: async () => {
      calls.push(['leave']);
    },
  };
  const listeners = new Map();
  const client = {
    user: {id: 'bot1'},
    ws: {ping: 1},
    uptime: 1000,
    guilds: {cache: new Map([['g1', guild]])},
    channels: {cache: new Map([['c1', channel]])},
    users: {cache: new Map()},
    application: {commands: {set: async () => {}}},
    once: (event, fn) => listeners.set(event, fn),
    on: (event, fn) => listeners.set(event, fn),
  };
  const emptyPayload = {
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
    silent: false,
    allow_mentions: [],
    allow_targets: [],
    attachments: [],
    clear_attachments: false,
  };
  const ir = v5Ir({
    handlers: [
      handler('member_join', [
        {
          op: 'send',
          channel: literal('c1'),
          line: 1,
          payload: {...emptyPayload, content: literal('ようこそ')},
        },
      ]),
      handler('guild_join', [
        {
          op: 'action',
          name: 'leave_guild',
          line: 1,
          args: [vr('guild')],
          options: {reason: literal('x')},
          payload: null,
        },
      ]),
    ],
  });
  await runDiscord(ir, {
    client,
    login: false,
    log: {log: () => {}, error: (m) => calls.push(['error', m])},
  });
  const member = {
    id: 'u2',
    guild,
    user: {id: 'u2', username: 'new', bot: false},
    roles: {cache: new Map()},
    permissions: {bitfield: 0n},
  };
  await listeners.get('guildMemberAdd')(member);
  await listeners.get('guildCreate')(guild);
  assert.deepEqual(calls, [
    ['send', 'ようこそ'],
    ['leave'],
  ]);
});

// 🧪 添字とcatchの意味論（本体・Python参照実装とそろえる）
test('添字とcatch', () => {
  const lit = literal;
  const idx = (target, index, line) =>
    ({kind: 'index', target, index, line});
  const list = (...items) =>
    ({kind: 'list', items: items.map(lit), line: 1});
  const record = (items) => ({kind: 'record', items, line: 1});
  const prop = (name) =>
    ({kind: 'property', name, target: vr('error'), line: 1});
  const caught = (body) => ({
    op: 'try', line: 1, body, has_catch: true,
    catch_name: 'error',
    catch_body: [logStmt({kind: 'template', line: 1,
      parts: [prop('message'), '/', prop('line')]})],
    finally_body: [],
  });
  const exprStmt = (value, line) => ({op: 'expr', value, line});
  const ir = baseIr({handlers: [handler('ready', [
    // 💡 範囲外・欠けたキー・null対象は日本語エラーで受けられる
    caught([exprStmt(idx(list(10, 20), lit(5), 11), 11)]),
    caught([exprStmt(
      idx(record([['a', lit(1)]]), lit('b'), 12), 12)]),
    caught([exprStmt(idx(lit(null), lit(0), 13), 13)]),
    // 💡 throw文字列・throwレコードはerror.messageへ入る
    caught([{op: 'throw', value: lit('やばい'), line: 14}]),
    caught([{op: 'throw', line: 15,
      value: record([['message', lit('内側')]])}]),
    caught([exprStmt(idx(list(1), lit(0.5), 16), 16)]),
    caught([exprStmt(
      idx(record([['a', lit(1)]]), lit(0), 17), 17)]),
    caught([exprStmt(idx(lit('あい'), lit(-3), 18), 18)]),
    // 💡 負の添字は巻き戻し、文字列はコードポイント単位
    logStmt(idx(list(10, 20), lit(-1), 1)),
    logStmt(idx(lit('あ𐮷い'), lit(1), 1)),
  ])]});
  assert.deepEqual(runDryRun(ir).map((a) => a.text), [
    '添字 5 は範囲外です（2件）。/11',
    'レコードにキー b がありません。/12',
    '添字を使えるのはリスト・文字列・レコードです。/13',
    'やばい/14',
    '内側/15',
    '添字は整数にしてください。/16',
    'レコードのキーは文字列にしてください。/17',
    '添字 -3 は範囲外です（2件）。/18',
    '20',
    '𐮷',
  ]);
});
