// 📌 Node.js実行系のテスト（silent送信のflags）
// 💡 実行は node --test runtimes/node/saba-vm.test.mjs
import assert from "node:assert/strict";
import {test} from "node:test";
import {messageSendFlags, runDryRun} from "./saba-vm.mjs";

const literal = (value) => ({kind: "literal", value, line: 1});
const payloadIr = (silent) => ({
  format: "sabalang-ir",
  version: 4,
  bot: {name: "test", intents: [], prefix: "!"},
  handlers: [],
  commands: [{
    name: "cmd",
    path: ["cmd"],
    options: [],
    body: [{
      op: "reply",
      value: null,
      ephemeral: false,
      line: 1,
      payload: {
        content: literal("静かに送る"),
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
    }],
  }],
  command_groups: [],
  stores: [],
  schedules: [],
  modals: [],
  context_menus: [],
  prefix_commands: [],
  reminders: [],
  histories: [],
  functions: [],
});

// 🧪 silent送信は通知抑制flags（4096）になり、既定と編集では立たない
test("silent送信のflags", () => {
  // 🔕 silent=trueは評価後payloadへ残りflags 4096になる
  const [silentAction] = runDryRun(payloadIr(true));
  assert.equal(silentAction.payload.silent, true);
  assert.equal(messageSendFlags(silentAction), 4096);
  // 💡 ephemeral（64）とはビットORで合成する
  assert.equal(
    messageSendFlags(silentAction, {ephemeral: true}), 4096 | 64);
  // 💡 既定（欠落・false）と編集ではflagsを付けない
  for (const silent of [undefined, false]) {
    const [action] = runDryRun(payloadIr(silent));
    assert.equal(action.payload.silent, false);
    assert.equal(messageSendFlags(action), undefined);
  }
  assert.equal(
    messageSendFlags(silentAction, {forEdit: true}), undefined);
});

// 🧪 コマンド実行制限（安全機構）
import {commandNotice} from "./saba-vm.mjs";
test("コマンド実行制限", () => {
  const ir = {bot: {owner_ids: ["111111111111111111"], owner_env: ""}};
  const cooldowns = new Map();
  const actor = {userId: "999", guildId: "222",
    channelId: "444", permissions: 0n};
  // 💡 制限なしは通る
  assert.equal(commandNotice(ir,
    {name: "ping", kind: "slash"}, actor, cooldowns), "");
  // 🔐 チャンネル制限
  const omikuji = {name: "omikuji", kind: "slash",
    channel_ids: ["555"]};
  assert.notEqual(commandNotice(
    ir, omikuji, actor, cooldowns), "");
  assert.equal(commandNotice(ir, omikuji,
    {...actor, channelId: "555"}, cooldowns), "");
  // 🔐 権限とオーナー
  const mod = {name: "mod", kind: "slash",
    permissions: ["manage_messages"]};
  assert.notEqual(commandNotice(ir, mod, actor, cooldowns), "");
  assert.equal(commandNotice(ir, mod,
    {...actor, permissions: 8192n}, cooldowns), "");
  const own = {name: "own", kind: "slash", bot_owner_only: true};
  assert.notEqual(commandNotice(ir, own, actor, cooldowns), "");
  assert.equal(commandNotice(ir, own,
    {...actor, userId: "111111111111111111"}, cooldowns), "");
  // 💡 クールダウン
  const slow = {name: "slow", kind: "slash",
    cooldown_seconds: 60, cooldown_scope: "user",
    cooldown_rate: 1};
  assert.equal(commandNotice(ir, slow, actor, cooldowns), "");
  assert.notEqual(commandNotice(ir, slow, actor, cooldowns), "");
});

// 🧪 Bot側権限と登録反映
import {registrationPlan} from "./saba-vm.mjs";
test("Bot側権限と登録反映", () => {
  const ir = {bot: {owner_ids: [], owner_env: ""}};
  const cooldowns = new Map();
  const cmd = {name: "mod", kind: "slash",
    permissions: ["manage_messages"],
    bot_permissions: ["ban_members"]};
  const actor = {userId: "999", guildId: "222",
    channelId: "444", permissions: 8192n,
    botPermissions: 8192n};
  // 🔐 Botにban_membersが無ければ案内文で拒否する
  assert.equal(commandNotice(ir, cmd, actor, cooldowns),
    "Botに必要な権限がありません。" +
    "Botの権限とロール順位を確認してください。");
  assert.equal(commandNotice(ir, cmd,
    {...actor, botPermissions: 8196n}, cooldowns), "");
  assert.equal(commandNotice(ir, cmd,
    {...actor, botPermissions: 8n}, cooldowns), "");
  // 💡 判定材料なし・DMは通す（Python版と同じ）
  assert.equal(commandNotice(ir, cmd,
    {...actor, botPermissions: null}, cooldowns), "");
  const only = {name: "only", kind: "slash",
    bot_permissions: ["ban_members"]};
  assert.equal(commandNotice(ir, only,
    {userId: "999", guildId: "", channelId: "444",
     permissions: null, botPermissions: 0n}, cooldowns), "");
  assert.notEqual(commandNotice(ir, only,
    {...actor, botPermissions: 0n}, cooldowns), "");
  // 💡 登録: 表示制御とサーバー限定登録
  const plan = registrationPlan({
    commands: [
      {...cmd, path: ["mod"], description: "mod", options: [],
       contexts: ["guild"], installs: ["guild", "user"]},
      {name: "local", path: ["local"], description: "local",
       guild_ids: ["222"], options: []},
      {name: "show", path: ["point", "show"],
       description: "show", options: []},
    ],
    command_groups: [{
      name: "point", description: "point",
      permissions: ["manage_guild"],
      contexts: ["guild", "bot_dm"], guild_ids: ["333"],
      groups: []}],
    context_menus: [],
  });
  assert.equal(plan.global.length, 1);
  // 🔐 default_member_permissionsはpermissionsだけ
  assert.equal(
    plan.global[0].default_member_permissions, "8192");
  assert.deepEqual(plan.global[0].contexts, [0]);
  assert.deepEqual(plan.global[0].integration_types, [0, 1]);
  assert.equal(plan.guilds["222"].length, 1);
  assert.equal(plan.guilds["333"].length, 1);
  assert.equal(
    plan.guilds["333"][0].default_member_permissions, "32");
});
