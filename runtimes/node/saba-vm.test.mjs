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
