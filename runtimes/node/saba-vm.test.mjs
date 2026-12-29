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

// 🧪 IR v5: ホスト境界・dry-run順序・store・実接続配線
import {mkdtempSync, readFileSync, writeFileSync}
  from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawn} from "node:child_process";
import {
  IrVm, autocompleteChoices, discordMessagePayload,
  resolveLocalAttachmentPath, runDiscord, validateHttpUrl,
} from "./saba-vm.mjs";

const lit = (value) => ({kind: "literal", value, line: 1});
const vr = (name) => ({kind: "var", name, line: 1});
const call = (name, ...args) => ({kind: "call", name, args, line: 1});
const logStmt = (value) => ({op: "log", value, level: "info", line: 1});
const baseIr = (overrides = {}) => ({
  format: "sabalang-ir", version: 5,
  bot: {name: "test", intents: [], prefix: "!",
    guild_leave: true,
    env_allow: ["SABA_ALLOWED_GUILD_IDS", "SABA_API_BASE_URL"],
    env_override: ["SABA_ALLOWED_GUILD_IDS"],
    http_allow_hosts: ["api.example.com"],
    http_timeout: 5, http_max_bytes: 262144},
  handlers: [], commands: [], context_menus: [],
  prefix_commands: [], modals: [], schedules: [],
  reminders: [], stores: [], histories: [], functions: [],
  ...overrides,
});
const handler = (event, body, extra = {}) =>
  ({event, body, ...extra});

// 🧪 IR v5受理と未知版拒否
test("IR v5受理と未知版拒否", () => {
  assert.deepEqual(runDryRun(baseIr()), []);
  assert.throws(() => new IrVm(baseIr({version: 6})),
    /対応: 1, 2, 3, 4, 5/);
});

// 🧪 env許可・秘密名・上書き・dry-runで実環境を読まない
test("env境界", () => {
  const ir = baseIr({handlers: [handler("ready", [
    logStmt(call("env", lit("SABA_API_BASE_URL"),
      lit("既定"))),
    {op: "expr", line: 1, value: call("env_list_add",
      lit("SABA_ALLOWED_GUILD_IDS"), lit("111"))},
    logStmt(call("join", call("env_list",
      lit("SABA_ALLOWED_GUILD_IDS")), lit(","))),
  ])]});
  const actions = runDryRun(ir);
  assert.equal(actions[0].text, "既定");
  assert.equal(actions[1].text, "111");
  // 🔐 allow外と秘密名はエラー
  for (const name of ["HOME", "DISCORD_TOKEN", "MY_SECRET_KEY"]) {
    const bad = baseIr({handlers: [handler("ready", [
      logStmt(call("env", lit(name)))])]});
    assert.throws(() => runDryRun(bad), /環境変数/);
  }
  // 🔐 上書き未許可はエラー
  const noOverride = baseIr({handlers: [handler("ready", [
    {op: "expr", line: 1, value: call("env_set",
      lit("SABA_API_BASE_URL"), lit("x"))}])]});
  assert.throws(() => runDryRun(noOverride), /上書きが許可/);
});

// 🧪 http許可ホスト検証とdry-run決定的応答
test("http境界", () => {
  const ir = baseIr({commands: [{
    name: "check", path: ["check"], options: [],
    body: [
      logStmt({kind: "property", name: "status", line: 1,
        target: call("http_get",
          lit("https://api.example.com/status"), lit({}))}),
    ]}]});
  const actions = runDryRun(ir);
  assert.equal(actions[0].kind, "host_call");
  assert.equal(actions[0].name, "http_get");
  assert.equal(actions[1].text, "200");
  // 🔐 許可外・IP直接・平文httpはdry-runでも拒否
  assert.throws(() => validateHttpUrl(
    "https://evil.example.com/", ["api.example.com"], false, 1),
    /許可/);
  assert.throws(() => validateHttpUrl(
    "https://8.8.8.8/", ["8.8.8.8"], false, 1), /IP/);
  assert.throws(() => validateHttpUrl(
    "http://api.example.com/", ["api.example.com"], false, 1),
    /allow_http/);
  assert.doesNotThrow(() => validateHttpUrl(
    "http://127.0.0.1:8080/", [], false, 1, ["127.0.0.1:8080"]));
});

// 🧪 action文・message_effect・payload添付
test("actionとmessage_effectと添付", () => {
  const payload = {
    content: lit("添付です"), embeds: [], buttons: [],
    selects: [], poll: null, reference: null, stickers: [],
    media_urls: [], pages: [], timeout: null, owner_only: false,
    silent: false, allow_mentions: [], allow_targets: [],
    attachments: [call("local_file", lit("note.txt"))],
    clear_attachments: false,
  };
  const ir = baseIr({commands: [{
    name: "go", path: ["go"], options: [],
    body: [
      {op: "action", name: "leave_guild", line: 1,
        args: [vr("guild")],
        options: {reason: lit("許可サーバーではありません")},
        payload: null},
      {op: "let", name: "sent", line: 1, value: {
        kind: "message_effect", line: 1,
        stmt: {op: "send", channel: vr("channel"), line: 1,
          payload: {...payload, content: lit("本文"),
            attachments: []}}}},
      logStmt({kind: "property", name: "id", line: 1,
        target: vr("sent")}),
      {op: "reply", value: null, ephemeral: true, line: 1,
        payload},
    ]}]});
  const actions = runDryRun(ir);
  assert.equal(actions[0].kind, "action");
  assert.equal(actions[0].name, "leave_guild");
  assert.equal(actions[0].options.reason,
    "許可サーバーではありません");
  assert.equal(actions[1].kind, "send");
  assert.deepEqual(actions[1].payload.attachments, []);
  assert.equal(actions[1].payload.clear_attachments, false);
  assert.equal(actions[2].text, "dry-run-message-1");
  assert.equal(actions[3].payload.attachments[0].filename,
    "note.txt");
  // 🔐 guild_leave未宣言ではleave_guild不可
  const denied = baseIr({
    bot: {...baseIr().bot, guild_leave: false},
    commands: ir.commands});
  assert.throws(() => runDryRun(denied), /guild_leave/);
});

// 🧪 ホスト組み込み（session/招待/権限/ロール/store集計）
test("ホスト組み込み", () => {
  const ir = baseIr({
    stores: [{name: "points", scope: "member", fields: [
      {name: "total", has_default: true, default: 0}]}],
    handlers: [handler("ready", [
      {op: "expr", line: 1, value: call("session_set",
        lit("key"), lit("値"))},
      logStmt(call("session_get", lit("key"))),
      logStmt(call("has_permission", vr("author"),
        lit("administrator"))),
      logStmt(call("has_role", vr("author"), lit("dry-run-role"))),
      logStmt(call("is_bot_owner", vr("author"))),
      logStmt(call("store_sum", lit("total"))),
      logStmt(call("len", call("list_channels", vr("guild")))),
      logStmt({kind: "property", name: "name", line: 1,
        target: call("find_channel", vr("guild"),
          lit("dry-run-channel"))}),
    ])]});
  const texts = runDryRun(ir).map((a) => a.text);
  assert.deepEqual(texts,
    ["値", "false", "false", "false", "0", "1", "テスト"]);
});

// 🧪 dry-run順序・任意オプションnull・modal数値・文脈
test("dry-run順序と文脈", () => {
  const ir = baseIr({
    handlers: [
      handler("ready", [logStmt(lit("ready"))]),
      handler("message", [logStmt(lit("message"))]),
      handler("member_join", [logStmt(lit("member_join"))]),
      handler("message_edit", [logStmt({
        kind: "template", line: 1, parts: ["編集 ",
          {kind: "property", name: "content", line: 1,
            target: vr("before")}]} )]),
      handler("button", [logStmt(vr("selected"))],
        {target_id: "btn"}),
      handler("select", [logStmt(vr("selected"))],
        {target_id: "sel"}),
      handler("modal", [logStmt({kind: "template", line: 1,
        parts: [vr("capacity"), "/", vr("note")]})],
        {target_id: "m"}),
    ],
    commands: [{name: "cmd", path: ["cmd"], options: [
      {name: "need", required: true},
      {name: "maybe", required: false}],
      body: [logStmt({kind: "template", line: 1, parts: [
        vr("need"), "/",
        {kind: "binary", op: "==", line: 1,
          left: vr("maybe"), right: lit(null)}]} )]}],
    modals: [{id: "m", title: "m", fields: [
      {name: "capacity"}, {name: "note"}]}],
    schedules: [{name: "s", kind: "interval",
      interval_seconds: 60, body: [logStmt(lit("schedule"))]}],
    reminders: [{name: "r", params: ["who"],
      body: [logStmt(vr("who"))]}],
  });
  const texts = runDryRun(ir).map((a) => a.text);
  assert.deepEqual(texts, ["ready", "message", "member_join",
    "編集 おはよう", "テスト/true", "テスト", "テスト",
    "1/テスト", "schedule", "テスト"]);
});

// 🧪 store: JSON互換・SQLite・共有振り分け・env上書き永続化
test("store保存先", () => {
  const dir = mkdtempSync(join(tmpdir(), "saba-store-"));
  const ir = baseIr({
    stores: [
      {name: "local", scope: "guild", fields: [
        {name: "count", has_default: true, default: 0}]},
      {name: "shared", scope: "member", fields: [
        {name: "total", has_default: true, default: 0,
         shared: true}]},
    ],
    handlers: [handler("ready", [
      {op: "assign_property", name: "count", line: 1,
        assign_op: "=", target: vr("guild_store"), value: lit(3)},
      {op: "assign_property", name: "total", line: 1,
        assign_op: "=", target: vr("member_store"), value: lit(7)},
      {op: "expr", line: 1, value: call("env_list_add",
        lit("SABA_ALLOWED_GUILD_IDS"), lit("222"))},
    ])],
  });
  const ctx = {guild: {id: "g1"}, author: {id: "u1"},
    member: {id: "u1"}};
  // 💡 JSON: 共有側へshared項目とenv上書きが入る
  const jsonPath = join(dir, "store.json");
  const sharedJson = join(dir, "shared.json");
  const vm1 = new IrVm(ir, {storePath: jsonPath,
    sharedStorePath: sharedJson, environ: {}});
  vm1.runHandler("ready", ctx);
  const local = JSON.parse(readFileSync(jsonPath, "utf-8"));
  const shared = JSON.parse(readFileSync(sharedJson, "utf-8"));
  assert.equal(local["guild:g1"].count, 3);
  assert.equal(shared["member:g1:u1"].total, 7);
  assert.deepEqual(
    shared.__env_override__.SABA_ALLOWED_GUILD_IDS.add, ["222"]);
  // 💡 SQLite: Python版と同じ表へ入り、読み戻せる
  const dbPath = join(dir, "store.db");
  const sharedDb = join(dir, "shared.db");
  const vm2 = new IrVm(ir, {storePath: dbPath,
    sharedStorePath: sharedDb, environ: {}});
  vm2.runHandler("ready", ctx);
  const vm3 = new IrVm(ir, {storePath: dbPath,
    sharedStorePath: sharedDb, environ: {}});
  assert.equal(vm3.storeFor("guild", ctx).count, 3);
  assert.equal(vm3.storeFor("member", ctx).total, 7);
  assert.deepEqual(
    vm3.sharedData.__env_override__.SABA_ALLOWED_GUILD_IDS.add,
    ["222"]);
});

// 🧪 autocomplete関数評価と候補整形・per_guild schedule
test("autocompleteとper_guild", () => {
  const ir = baseIr({
    functions: [{name: "suggest", params: ["value"], body: [
      {op: "return", line: 1, value: {kind: "list", line: 1,
        items: [vr("value"),
          {kind: "record", line: 1, items: [
            ["name", lit("候補")], ["value", lit("v")]]}]}}]}],
    schedules: [{name: "tick", kind: "interval",
      interval_seconds: 60, per_guild: true,
      body: [logStmt({kind: "property", name: "name", line: 1,
        target: vr("guild")})]}],
  });
  const vm = new IrVm(ir);
  assert.deepEqual(
    autocompleteChoices(vm.runAutocomplete("suggest", ["あ"], {})),
    [{name: "あ", value: "あ"}, {name: "候補", value: "v"}]);
  vm.runSchedulePerGuild("tick",
    [{id: "1", name: "一"}, {id: "2", name: "二"}], {});
  assert.deepEqual(vm.actions.map((a) => a.text), ["一", "二"]);
});

// 🧪 添付パス検証と送信データ
test("添付パス検証", () => {
  const dir = mkdtempSync(join(tmpdir(), "saba-files-"));
  writeFileSync(join(dir, "note.txt"), "hi");
  assert.equal(
    resolveLocalAttachmentPath("note.txt", dir).filename,
    "note.txt");
  for (const bad of ["../note.txt", "/etc/passwd",
      "https://example.com/note.txt", "run.exe"]) {
    assert.throws(() => resolveLocalAttachmentPath(bad, dir));
  }
  const payload = discordMessagePayload({
    text: "x", payload: {attachments: [
      {local_path: "note.txt", filename: "note.txt",
       spoiler: true}], clear_attachments: false}},
    {baseDir: dir});
  assert.equal(payload.files[0].name, "SPOILER_note.txt");
  const cleared = discordMessagePayload({
    text: "x", payload: {attachments: [],
      clear_attachments: true}}, {forEdit: true, baseDir: dir});
  assert.deepEqual(cleared.attachments, []);
});

// 🧪 実HTTP（allow_local・上限・timeout・bearer非露出）
test("実HTTP", async () => {
  const child = spawn("node", ["-e", `
    const http = require("node:http");
    const server = http.createServer((req, res) => {
      if (req.url === "/big") res.end("x".repeat(5000));
      else if (req.url === "/slow") {
        setTimeout(() => res.end("{}"), 3000);
      } else if (req.url === "/auth") {
        res.writeHead(200, {"content-type": "application/json"});
        res.end(JSON.stringify(
          {auth: req.headers.authorization ?? null}));
      } else {
        res.writeHead(200, {"content-type": "application/json"});
        res.end(JSON.stringify({hello: "world"}));
      }
    });
    server.listen(0, "127.0.0.1", () =>
      console.log(server.address().port));
  `], {stdio: ["ignore", "pipe", "inherit"]});
  try {
    const port = await new Promise((resolve) => {
      child.stdout.once("data",
        (data) => resolve(Number(String(data).trim())));
    });
    const base = `http://127.0.0.1:${port}`;
    const ir = baseIr({
      bot: {...baseIr().bot, http_allow_hosts: [],
        http_allow_local: [`127.0.0.1:${port}`]},
      functions: [{name: "probe", params: ["url", "options"],
        body: [{op: "return", line: 1,
          value: {kind: "list", line: 1, items: [
            call("http_get", vr("url"), vr("options"))]}}]}],
    });
    const vm = new IrVm(ir,
      {environ: {TEST_BEARER: "dummy-value"}});
    const [ok] = vm.runAutocomplete("probe", [`${base}/`, {}], {});
    assert.equal(ok.status, 200);
    assert.equal(ok.json.hello, "world");
    assert.throws(() => vm.runAutocomplete("probe",
      [`${base}/big`, {max_bytes: 1024}], {}), /上限/);
    assert.throws(() => vm.runAutocomplete("probe",
      [`${base}/slow`, {timeout: 0.5}], {}), /タイムアウト/);
    const [auth] = vm.runAutocomplete("probe",
      [`${base}/auth`, {bearer_env: "TEST_BEARER"}], {});
    assert.equal(auth.json.auth, "Bearer dummy-value");
    // 🔐 bearer値はアクションや応答へ残らない
    assert.equal(JSON.stringify(vm.actions)
      .includes("dummy-value"), false);
  } finally {
    child.kill();
  }
});

// 🧪 Gateway配線とaction実行（モックclient・実接続なし）
test("Gatewayとaction実行", async () => {
  const calls = [];
  const channel = {id: "c1", name: "general", type: 0,
    permissionOverwrites: {cache: new Map()},
    messages: {cache: new Map()},
    send: async (payload) => {
      calls.push(["send", payload.content]);
      return {id: "m9"};
    }};
  const guild = {id: "g1", name: "guild", ownerId: "u1",
    channels: {cache: new Map([["c1", channel]])},
    roles: {cache: new Map(), everyone: {id: "g1"}},
    members: {cache: new Map(), me: null},
    systemChannel: channel,
    leave: async () => { calls.push(["leave"]); }};
  const listeners = new Map();
  const client = {
    user: {id: "bot1"}, ws: {ping: 1}, uptime: 1000,
    guilds: {cache: new Map([["g1", guild]])},
    channels: {cache: new Map([["c1", channel]])},
    users: {cache: new Map()},
    application: {commands: {set: async () => {}}},
    once: (event, fn) => listeners.set(event, fn),
    on: (event, fn) => listeners.set(event, fn),
  };
  const ir = baseIr({
    handlers: [
      handler("member_join", [
        {op: "send", channel: lit("c1"), line: 1,
          payload: {content: lit("ようこそ"), embeds: [],
            buttons: [], selects: [], poll: null,
            reference: null, stickers: [], media_urls: [],
            pages: [], timeout: null, owner_only: false,
            silent: false, allow_mentions: [], allow_targets: [],
            attachments: [], clear_attachments: false}},
      ]),
      handler("guild_join", [
        {op: "action", name: "leave_guild", line: 1,
          args: [vr("guild")], options: {reason: lit("x")},
          payload: null},
      ]),
    ],
  });
  await runDiscord(ir, {client, login: false,
    log: {log: () => {},
      error: (m) => calls.push(["error", m])}});
  const member = {id: "u2", guild,
    user: {id: "u2", username: "new", bot: false},
    roles: {cache: new Map()}, permissions: {bitfield: 0n}};
  await listeners.get("guildMemberAdd")(member);
  await listeners.get("guildCreate")(guild);
  assert.deepEqual(calls, [["send", "ようこそ"], ["leave"]]);
});

// 🧪 添字とcatchの意味論（本体・Python参照実装とそろえる）
test("添字とcatch", () => {
  const idx = (target, index, line) =>
    ({kind: "index", target, index, line});
  const list = (...items) =>
    ({kind: "list", items: items.map(lit), line: 1});
  const record = (items) => ({kind: "record", items, line: 1});
  const prop = (name) =>
    ({kind: "property", name, target: vr("error"), line: 1});
  const caught = (body) => ({
    op: "try", line: 1, body, has_catch: true,
    catch_name: "error",
    catch_body: [logStmt({kind: "template", line: 1,
      parts: [prop("message"), "/", prop("line")]})],
    finally_body: [],
  });
  const exprStmt = (value, line) => ({op: "expr", value, line});
  const ir = baseIr({handlers: [handler("ready", [
    // 💡 範囲外・欠けたキー・null対象は日本語エラーで受けられる
    caught([exprStmt(idx(list(10, 20), lit(5), 11), 11)]),
    caught([exprStmt(
      idx(record([["a", lit(1)]]), lit("b"), 12), 12)]),
    caught([exprStmt(idx(lit(null), lit(0), 13), 13)]),
    // 💡 throw文字列・throwレコードはerror.messageへ入る
    caught([{op: "throw", value: lit("やばい"), line: 14}]),
    caught([{op: "throw", line: 15,
      value: record([["message", lit("内側")]])}]),
    caught([exprStmt(idx(list(1), lit(0.5), 16), 16)]),
    caught([exprStmt(
      idx(record([["a", lit(1)]]), lit(0), 17), 17)]),
    caught([exprStmt(idx(lit("あい"), lit(-3), 18), 18)]),
    // 💡 負の添字は巻き戻し、文字列はコードポイント単位
    logStmt(idx(list(10, 20), lit(-1), 1)),
    logStmt(idx(lit("あ𐮷い"), lit(1), 1)),
  ])]});
  assert.deepEqual(runDryRun(ir).map((a) => a.text), [
    "添字 5 は範囲外です（2件）。/11",
    "レコードにキー b がありません。/12",
    "添字を使えるのはリスト・文字列・レコードです。/13",
    "やばい/14",
    "内側/15",
    "添字は整数にしてください。/16",
    "レコードのキーは文字列にしてください。/17",
    "添字 -3 は範囲外です（2件）。/18",
    "20",
    "𐮷",
  ]);
});
