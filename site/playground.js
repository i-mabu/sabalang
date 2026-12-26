// 🐟 プレイグラウンド: ブラウザ内だけで完結する簡易検査とdry-run相当
// 💡 Discordへ接続せず、入力を外部へ送らない。本体の saba check /
//    saba run --dry-run の代わりではなく、基本形を試すための入口
(function (global) {
  'use strict';

  // 📌 本体の checker.py とそろえた既知の名前
  var KNOWN_INTENTS = [
    'guilds', 'guild_members', 'guild_moderation',
    'guild_emojis_and_stickers', 'guild_integrations', 'guild_webhooks',
    'guild_invites', 'guild_voice_states', 'guild_presences',
    'guild_messages', 'guild_reactions', 'guild_typing',
    'direct_messages', 'direct_reactions', 'direct_typing',
    'message_content', 'guild_scheduled_events',
    'auto_moderation_configuration', 'auto_moderation_execution',
    'guild_polls', 'direct_polls'
  ];
  // 💡 イベントごとに必須のintent（本体の EVENT_INTENTS と同じ）
  var EVENT_INTENTS = {
    member_join: 'guild_members', member_leave: 'guild_members',
    member_update: 'guild_members', message: 'guild_messages',
    message_edit: 'guild_messages', message_delete: 'guild_messages',
    reaction_add: 'guild_reactions', reaction_remove: 'guild_reactions',
    voice_state: 'guild_voice_states', channel_create: 'guilds',
    channel_delete: 'guilds', channel_update: 'guilds',
    role_create: 'guilds', role_delete: 'guilds', role_update: 'guilds',
    guild_join: 'guilds', guild_leave: 'guilds',
    playback_end: 'guild_voice_states',
    message_bulk_delete: 'guild_messages', thread_create: 'guilds',
    thread_delete: 'guilds', thread_update: 'guilds',
    thread_member_join: 'guild_members',
    thread_member_leave: 'guild_members', invite_create: 'guild_invites',
    invite_delete: 'guild_invites',
    emoji_update: 'guild_emojis_and_stickers',
    sticker_update: 'guild_emojis_and_stickers',
    presence_update: 'guild_presences', typing_start: 'guild_typing',
    webhook_update: 'guild_webhooks',
    scheduled_event_create: 'guild_scheduled_events',
    scheduled_event_update: 'guild_scheduled_events',
    scheduled_event_delete: 'guild_scheduled_events',
    scheduled_event_start: 'guild_scheduled_events',
    scheduled_event_end: 'guild_scheduled_events',
    automod_rule_create: 'auto_moderation_configuration',
    automod_rule_update: 'auto_moderation_configuration',
    automod_rule_delete: 'auto_moderation_configuration',
    automod_execution: 'auto_moderation_execution',
    audit_log_create: 'guild_moderation',
    transcription: 'guild_voice_states', recording_end: 'guild_voice_states'
  };
  // 💡 on で書けるイベント（本体の CONTEXTS から command 系を除いたもの）
  var KNOWN_EVENTS = [
    'ready', 'message', 'button', 'select', 'modal', 'member_join',
    'member_leave', 'member_update', 'message_edit', 'message_delete',
    'reaction_add', 'reaction_remove', 'voice_state', 'channel_create',
    'channel_delete', 'channel_update', 'role_create', 'role_delete',
    'role_update', 'guild_join', 'guild_leave', 'disconnect', 'reconnect',
    'playback_end', 'message_bulk_delete', 'thread_create', 'thread_delete',
    'thread_update', 'thread_member_join', 'thread_member_leave',
    'invite_create', 'invite_delete', 'emoji_update', 'sticker_update',
    'presence_update', 'typing_start', 'webhook_update',
    'scheduled_event_create', 'scheduled_event_update',
    'scheduled_event_delete', 'scheduled_event_start',
    'scheduled_event_end', 'automod_rule_create', 'automod_rule_update',
    'automod_rule_delete', 'automod_execution', 'audit_log_create',
    'transcription', 'recording_end'
  ];
  var OPTION_TYPES = [
    'string', 'number', 'integer', 'boolean', 'member', 'channel',
    'text_channel', 'voice_channel', 'role', 'user', 'mentionable',
    'attachment'
  ];
  // 🔐 本体と同じ形のトークンらしき文字列。値は表示も送信もしない
  var TOKEN_LIKE = /(?:[A-Za-z0-9_-]{24,}\.[A-Za-z0-9_-]{6,}\.[A-Za-z0-9_-]{27,}|mfa\.[A-Za-z0-9_-]{20,})/;
  var COMMAND_NAME = /^[a-z0-9_-]{1,32}$/;
  var UNSUPPORTED_HINT =
    'プレイグラウンド未対応です。本体では saba check で確認してください。';

  // 📌 埋め込みサンプル（本体の saba check を通る短い例）
  var SAMPLES = {
    ping: {
      label: 'ping（コマンドと返信）',
      command: 'ping',
      message: '',
      code: `bot "pingbot" {
  intents guilds
}

on ready {
  log "ログインしました"
}

command ping {
  description "応答速度を確認します"
  reply "pong（{bot.ping}ms、稼働 {bot.uptime} 秒）"
}
`
    },
    greeting: {
      label: 'greeting（メッセージへの反応）',
      command: 'hello',
      message: 'おはよう',
      code: `bot "greetingbot" {
  intents guilds, guild_messages, message_content
}

on ready {
  log "挨拶Botが起動しました"
}

on message {
  if message.author.bot {
    stop
  }
  if message.content contains "おはよう" {
    reply "おはようございます、{member.mention} さん"
  }
  if message.content contains "こんばんは" {
    reply "こんばんは、{member.mention} さん"
  }
}

command hello {
  description "挨拶します"
  reply "こんにちは、{member.mention} さん"
}
`
    },
    points: {
      label: 'points（保存とポイント）',
      command: 'points',
      message: 'おはよう',
      code: `bot "pointsbot" {
  intents guilds, guild_messages, message_content
}

store member {
  points: number default 0
  rank: string default "見習い"
}

store guild {
  greetings: number default 0
}

on message {
  if message.content contains "おはよう" {
    guild_store.greetings += 1
    member_store.points += 1
    reply "おはようございます。{member.name} さんのポイントは {member_store.points}、このサーバーのあいさつは {guild_store.greetings} 回目です"
  }
}

command points {
  description "自分のポイントを確認します"
  reply ephemeral "ポイント: {member_store.points}（称号: {member_store.rank}）"
}
`
    }
  };

  // 📌 打ち間違いの「もしかして」候補
  function editDistance(a, b) {
    // 💡 隣同士の入れ替え（pign → ping）も1回の打ち間違いとして数える
    var rows = [];
    var i;
    var j;
    for (i = 0; i <= a.length; i += 1) {
      rows.push([i]);
      for (j = 1; j <= b.length; j += 1) {
        rows[i][j] = i === 0 ? j : 0;
      }
    }
    for (i = 1; i <= a.length; i += 1) {
      for (j = 1; j <= b.length; j += 1) {
        var cost = a[i - 1] === b[j - 1] ? 0 : 1;
        rows[i][j] = Math.min(
          rows[i - 1][j] + 1, rows[i][j - 1] + 1,
          rows[i - 1][j - 1] + cost);
        if (i > 1 && j > 1 && a[i - 1] === b[j - 2] &&
            a[i - 2] === b[j - 1]) {
          rows[i][j] = Math.min(rows[i][j], rows[i - 2][j - 2] + 1);
        }
      }
    }
    return rows[a.length][b.length];
  }

  // 💡 本体と同じく、短い名前ほど近い候補だけを出す
  function suggestion(name, candidates) {
    var cutoff = name.length >= 5 ? 0.6 : 0.75;
    var best = null;
    var bestScore = 0;
    candidates.forEach(function (candidate) {
      var score = 1 - editDistance(name, candidate) /
        Math.max(name.length, candidate.length);
      if (score > bestScore) {
        bestScore = score;
        best = candidate;
      }
    });
    return bestScore >= cutoff ? best : null;
  }

  function suggestionSuffix(name, candidates) {
    var found = suggestion(name, candidates);
    return found ? 'もしかして ' + found + ' ですか。' : '';
  }

  // 📌 字句解析（本体の lexer.py と同じ区切り方）
  function tokenize(source) {
    var tokens = [];
    var errors = [];
    var i = 0;
    var line = 1;
    var n = source.length;
    while (i < n) {
      var ch = source[i];
      if (ch === '\n') {
        tokens.push({ kind: 'newline', value: '\n', line: line });
        line += 1;
        i += 1;
        continue;
      }
      if (ch === ' ' || ch === '\t' || ch === '\r') {
        i += 1;
        continue;
      }
      if (ch === '#') {
        while (i < n && source[i] !== '\n') i += 1;
        continue;
      }
      if (ch === '"') {
        var startLine = line;
        i += 1;
        var buf = '';
        var closed = false;
        while (i < n) {
          var c = source[i];
          if (c === '\n') break;
          if (c === '"') {
            closed = true;
            i += 1;
            break;
          }
          if (c === '\\' && i + 1 < n) {
            var nxt = source[i + 1];
            var escapes = {
              n: '\n', t: '\t', '"': '"', '\\': '\\',
              '{': '\u0000{', '}': '\u0000}'
            };
            if (!(nxt in escapes)) {
              errors.push({
                line: startLine,
                message: '使えないエスケープ \\' + nxt + ' です。'
              });
              buf += nxt;
            } else {
              buf += escapes[nxt];
            }
            i += 2;
            continue;
          }
          buf += c;
          i += 1;
        }
        if (!closed) {
          errors.push({
            line: startLine, message: '文字列が閉じていません。'
          });
        }
        tokens.push({ kind: 'string', value: buf, line: startLine });
        continue;
      }
      if (/[0-9]/.test(ch)) {
        var numStart = i;
        var seenDot = false;
        while (i < n && /[0-9.]/.test(source[i])) {
          if (source[i] === '.') {
            if (seenDot) break;
            if (i + 1 >= n || !/[0-9]/.test(source[i + 1])) break;
            seenDot = true;
          }
          i += 1;
        }
        tokens.push({
          kind: 'number',
          value: Number(source.slice(numStart, i)),
          line: line
        });
        continue;
      }
      if (/[A-Za-z_\u0080-\uffff]/.test(ch)) {
        var idStart = i;
        while (i < n && /[A-Za-z0-9_\u0080-\uffff]/.test(source[i])) i += 1;
        tokens.push({
          kind: 'ident', value: source.slice(idStart, i), line: line
        });
        continue;
      }
      var two = source.slice(i, i + 2);
      if (['==', '!=', '<=', '>=', '+=', '-='].indexOf(two) >= 0) {
        tokens.push({ kind: 'symbol', value: two, line: line });
        i += 2;
        continue;
      }
      if ('{}()[]:,.=<>+-*/%;'.indexOf(ch) >= 0) {
        tokens.push({ kind: 'symbol', value: ch, line: line });
        i += 1;
        continue;
      }
      errors.push({
        line: line, message: '使えない文字 ' + ch + ' です。'
      });
      i += 1;
    }
    tokens.push({ kind: 'eof', value: null, line: line });
    return { tokens: tokens, errors: errors };
  }

  // 📌 簡易パーサ: bot・command・on・store の基本形だけを読む
  function parseProgram(source) {
    var lexed = tokenize(source);
    var tokens = lexed.tokens;
    var pos = 0;
    var program = {
      bot: null, commands: [], handlers: [], stores: [],
      errors: lexed.errors.slice(), unsupported: [], otherDecls: 0,
      usesMessageContent: false
    };

    function peek() { return tokens[pos]; }
    function advance() { return tokens[pos++]; }
    function isSymbol(value) {
      return peek().kind === 'symbol' && peek().value === value;
    }
    function isIdent(value) {
      return peek().kind === 'ident' &&
        (value === undefined || peek().value === value);
    }
    function skipSeparators() {
      while (peek().kind === 'newline' || isSymbol(';')) advance();
    }
    function error(line, message) {
      program.errors.push({ line: line, message: message });
    }
    function unsupported(line, what) {
      program.unsupported.push({ line: line, what: what });
    }
    // 💡 対応範囲外の宣言・文は、波括弧の対応を見て丸ごと読み飛ばす
    function skipConstruct() {
      var depth = 0;
      var sawBrace = false;
      while (peek().kind !== 'eof') {
        if (isSymbol('{')) {
          depth += 1;
          sawBrace = true;
          advance();
          continue;
        }
        if (isSymbol('}')) {
          if (depth === 0) return;
          depth -= 1;
          advance();
          if (sawBrace && depth === 0) return;
          continue;
        }
        if (!sawBrace && peek().kind === 'newline') return;
        advance();
      }
    }
    function skipLine() {
      while (peek().kind !== 'eof' && peek().kind !== 'newline' &&
             !isSymbol('}')) {
        advance();
      }
    }
    // 💡 行末までのトークンを式として集める（波括弧の手前で止める）
    function collectExpr(stopAtBrace) {
      var collected = [];
      var depth = 0;
      while (peek().kind !== 'eof' && peek().kind !== 'newline') {
        if (isSymbol('(') || isSymbol('[')) depth += 1;
        if (isSymbol(')') || isSymbol(']')) depth -= 1;
        if (depth === 0 && isSymbol('}')) break;
        if (stopAtBrace && depth === 0 && isSymbol('{')) break;
        collected.push(advance());
      }
      return collected;
    }
    function noteMessageContent(collected) {
      for (var k = 0; k + 2 < collected.length; k += 1) {
        if (collected[k].kind === 'ident' &&
            collected[k].value === 'message' &&
            collected[k + 1].value === '.' &&
            collected[k + 2].value === 'content') {
          program.usesMessageContent = true;
        }
      }
    }

    // 📌 文の並び（command / on の中身）
    function parseBlock(holder) {
      var statements = [];
      skipSeparators();
      if (!isSymbol('{')) {
        error(peek().line, 'ブロックの { が必要です。');
        return statements;
      }
      advance();
      while (true) {
        skipSeparators();
        if (peek().kind === 'eof') {
          error(peek().line, 'ブロックが閉じていません。');
          return statements;
        }
        if (isSymbol('}')) {
          advance();
          return statements;
        }
        var stmt = parseStatement(holder);
        if (stmt) statements.push(stmt);
      }
    }

    function parseStatement(holder) {
      var token = peek();
      if (token.kind !== 'ident') {
        error(token.line, 'ここには文を書いてください。');
        skipLine();
        return null;
      }
      var name = token.value;
      // 💡 コマンドの説明とオプションは宣言として読む
      if (holder && holder.kind === 'command' && name === 'description') {
        advance();
        if (peek().kind === 'string') {
          holder.description = advance().value;
        } else {
          error(token.line, 'description には文字列が必要です。');
          skipLine();
        }
        return null;
      }
      if (holder && holder.kind === 'command' && name === 'option') {
        parseOption(holder);
        return null;
      }
      if (name === 'guild_only' || name === 'bot_owner_only') {
        advance();
        return null;
      }
      if (name === 'permission' || name === 'bot_permission') {
        // 💡 権限名の検査は本体に任せ、宣言があることだけ読む
        advance();
        skipLine();
        return null;
      }
      if (name === 'reply') {
        advance();
        var ephemeral = false;
        if (isIdent('ephemeral')) {
          advance();
          ephemeral = true;
        }
        var replyExpr = collectExpr(false);
        noteMessageContent(replyExpr);
        if (!replyExpr.length) {
          error(token.line, 'reply には返す内容が必要です。');
        }
        return {
          kind: 'reply', ephemeral: ephemeral,
          expr: replyExpr, line: token.line
        };
      }
      if (name === 'log') {
        advance();
        var logExpr = collectExpr(false);
        noteMessageContent(logExpr);
        return { kind: 'log', expr: logExpr, line: token.line };
      }
      if (name === 'send') {
        advance();
        var sendExpr = collectExpr(false);
        noteMessageContent(sendExpr);
        return { kind: 'send', expr: sendExpr, line: token.line };
      }
      if (name === 'if') {
        advance();
        var cond = collectExpr(true);
        noteMessageContent(cond);
        var thenBody = parseBlock(holder);
        var elseBody = [];
        skipSeparators();
        if (isIdent('else')) {
          advance();
          if (isIdent('if')) {
            elseBody = [parseStatement(holder)];
          } else {
            elseBody = parseBlock(holder);
          }
        }
        return {
          kind: 'if', cond: cond, thenBody: thenBody,
          elseBody: elseBody, line: token.line
        };
      }
      if (name === 'let') {
        advance();
        var varName = isIdent() ? advance().value : null;
        if (!varName || !isSymbol('=')) {
          error(token.line, 'let は「let 名前 = 値」の形で書いてください。');
          skipLine();
          return null;
        }
        advance();
        var letExpr = collectExpr(false);
        noteMessageContent(letExpr);
        return {
          kind: 'let', name: varName, expr: letExpr, line: token.line
        };
      }
      if (name === 'stop' || name === 'return') {
        advance();
        skipLine();
        return { kind: 'stop', line: token.line };
      }
      if (name === 'reset') {
        advance();
        var resetExpr = collectExpr(false);
        return { kind: 'reset', expr: resetExpr, line: token.line };
      }
      // 💡 代入（member_store.points += 1 など）
      var lookahead = pos + 1;
      while (tokens[lookahead] && tokens[lookahead].value === '.' &&
             tokens[lookahead + 1] &&
             tokens[lookahead + 1].kind === 'ident') {
        lookahead += 2;
      }
      var op = tokens[lookahead] && tokens[lookahead].value;
      if (op === '=' || op === '+=' || op === '-=') {
        var target = [];
        while (pos < lookahead) target.push(advance());
        advance();
        var assignExpr = collectExpr(false);
        noteMessageContent(assignExpr);
        return {
          kind: 'assign', target: target, op: op,
          expr: assignExpr, line: token.line
        };
      }
      // 💡 それ以外は未対応として読み飛ばし、正直に知らせる
      unsupported(token.line, name);
      advance();
      skipConstruct();
      return { kind: 'unsupported', what: name, line: token.line };
    }

    function parseOption(command) {
      var start = advance();
      var option = {
        name: null, type: null, required: false, defaultValue: undefined,
        line: start.line
      };
      if (isIdent()) option.name = advance().value;
      if (isSymbol(':')) advance();
      if (isIdent()) option.type = advance().value;
      if (!option.name || !option.type) {
        error(start.line,
          'option は「option 名前: 型 { ... }」の形で書いてください。');
      }
      skipSeparators();
      if (isSymbol('{')) {
        advance();
        while (true) {
          skipSeparators();
          if (peek().kind === 'eof' || isSymbol('}')) {
            if (isSymbol('}')) advance();
            break;
          }
          if (isIdent('required')) {
            advance();
            option.required = true;
          } else if (isIdent('default')) {
            advance();
            var value = advance();
            option.defaultValue = value.kind === 'ident'
              ? value.value === 'true' : value.value;
            skipLine();
          } else {
            skipLine();
          }
        }
      }
      command.options.push(option);
    }

    function parseBot() {
      var start = advance();
      var bot = { name: '', intents: [], line: start.line };
      if (peek().kind === 'string') {
        bot.name = advance().value;
      } else {
        error(start.line, 'bot 宣言には名前の文字列が必要です。' +
          '例: bot "pingbot" { intents guilds }');
      }
      skipSeparators();
      if (!isSymbol('{')) {
        error(start.line, 'bot 宣言の { が必要です。');
        return bot;
      }
      advance();
      while (true) {
        skipSeparators();
        if (peek().kind === 'eof') {
          error(start.line, 'bot 宣言が閉じていません。');
          break;
        }
        if (isSymbol('}')) {
          advance();
          break;
        }
        if (isIdent('intents')) {
          advance();
          while (isIdent()) {
            var intent = advance();
            bot.intents.push({ name: intent.value, line: intent.line });
            if (isSymbol(',')) advance();
            else break;
          }
        } else if (isIdent()) {
          // 💡 prefix や presence などは未対応として読み飛ばす
          unsupported(peek().line, 'bot 宣言の ' + peek().value);
          advance();
          skipConstruct();
        } else {
          error(peek().line, 'bot 宣言の中身が読めません。');
          skipLine();
        }
      }
      return bot;
    }

    function parseStore() {
      var start = advance();
      var store = { scope: null, fields: [], line: start.line };
      if (isIdent()) store.scope = advance().value;
      if (['member', 'guild', 'global'].indexOf(store.scope) < 0) {
        unsupported(start.line, 'store ' + (store.scope || ''));
      }
      skipSeparators();
      if (!isSymbol('{')) {
        error(start.line, 'store 宣言の { が必要です。');
        return store;
      }
      advance();
      while (true) {
        skipSeparators();
        if (peek().kind === 'eof' || isSymbol('}')) {
          if (isSymbol('}')) advance();
          break;
        }
        if (isIdent()) {
          var field = { name: advance().value, defaultValue: undefined };
          if (isSymbol(':')) advance();
          if (isIdent()) advance();
          if (isIdent('default')) {
            advance();
            var value = advance();
            field.defaultValue = value.kind === 'ident'
              ? value.value === 'true' : value.value;
          }
          skipLine();
          store.fields.push(field);
        } else {
          skipLine();
        }
      }
      return store;
    }

    // 📌 トップレベルの宣言を順に読む
    while (true) {
      skipSeparators();
      if (peek().kind === 'eof') break;
      var token = peek();
      if (token.kind !== 'ident') {
        error(token.line,
          'トップレベルには bot / command / on などの宣言を書いてください。');
        advance();
        continue;
      }
      if (token.value === 'bot') {
        var bot = parseBot();
        if (program.bot) {
          error(bot.line, 'bot 宣言が重なっています。');
        } else {
          program.bot = bot;
        }
      } else if (token.value === 'command') {
        advance();
        var command = {
          kind: 'command', name: null, description: '', options: [],
          body: [], line: token.line
        };
        if (isIdent()) command.name = advance().value;
        else error(token.line, 'command には名前が必要です。');
        command.body = parseBlock(command);
        program.commands.push(command);
      } else if (token.value === 'on') {
        advance();
        var handler = {
          kind: 'handler', event: null, body: [], line: token.line
        };
        if (isIdent()) handler.event = advance().value;
        else error(token.line, 'on にはイベント名が必要です。');
        // 💡 button / select / modal は部品IDが続く形だが未対応とする
        if (['button', 'select', 'modal'].indexOf(handler.event) >= 0) {
          unsupported(token.line, 'on ' + handler.event);
          if (isIdent()) advance();
        }
        handler.body = parseBlock(handler);
        program.handlers.push(handler);
      } else if (token.value === 'store') {
        program.stores.push(parseStore());
      } else {
        unsupported(token.line, token.value);
        program.otherDecls += 1;
        advance();
        skipConstruct();
      }
    }
    return program;
  }

  // 📌 検査: 本体の基本検査のうち、プレイグラウンドで確かめる範囲
  function checkProgram(program) {
    var errors = program.errors.slice();
    var warnings = [];
    function error(line, message) {
      errors.push({ line: line, message: message });
    }
    if (!program.bot) {
      error(1, 'bot 宣言が必要です。例: bot "pingbot" { intents guilds }');
    } else {
      if (!program.bot.name.trim()) {
        error(program.bot.line, 'bot の名前が空です。');
      }
      var seenIntents = {};
      program.bot.intents.forEach(function (intent) {
        if (KNOWN_INTENTS.indexOf(intent.name) < 0) {
          error(intent.line, '知らない intent ' + intent.name + ' です。' +
            suggestionSuffix(intent.name, KNOWN_INTENTS));
        }
        if (seenIntents[intent.name]) {
          error(intent.line,
            'intent ' + intent.name + ' が重なっています。');
        }
        seenIntents[intent.name] = true;
      });
    }
    if (!program.handlers.length && !program.commands.length &&
        !program.otherDecls) {
      error(program.bot ? program.bot.line : 1,
        'on ハンドラ、command、schedule、reminder の' +
        'どれかが1つ以上必要です。');
    }
    var seenCommands = {};
    program.commands.forEach(function (command) {
      if (command.name && !COMMAND_NAME.test(command.name)) {
        error(command.line,
          'コマンド名は小文字の英数字、-、_ の1〜32文字にしてください。');
      }
      if (command.name && seenCommands[command.name]) {
        error(command.line,
          'コマンド ' + command.name + ' が重なっています。');
      }
      seenCommands[command.name] = true;
      if (!command.description.trim()) {
        error(command.line, 'コマンド ' + (command.name || '') +
          ' には description が必要です。');
      }
      if (command.description.length > 100) {
        error(command.line,
          'コマンドの description は100文字以内にしてください。');
      }
      var seenOptions = {};
      command.options.forEach(function (option) {
        if (option.type && OPTION_TYPES.indexOf(option.type) < 0) {
          error(option.line, '知らないオプション型 ' + option.type +
            ' です。' + suggestionSuffix(option.type, OPTION_TYPES));
        }
        if (option.name && seenOptions[option.name]) {
          error(option.line,
            'オプション ' + option.name + ' が重なっています。');
        }
        seenOptions[option.name] = true;
      });
    });
    var intents = program.bot
      ? program.bot.intents.map(function (intent) { return intent.name; })
      : [];
    var seenHandlers = {};
    program.handlers.forEach(function (handler) {
      if (handler.event && KNOWN_EVENTS.indexOf(handler.event) < 0) {
        error(handler.line, 'on ' + handler.event + ' は使えません。' +
          suggestionSuffix(handler.event, KNOWN_EVENTS) +
          '使えるイベントは on ready、on message などです。');
      }
      if (handler.event && seenHandlers[handler.event]) {
        error(handler.line, '同じハンドラが重なっています。');
      }
      seenHandlers[handler.event] = true;
      var required = EVENT_INTENTS[handler.event];
      if (required && intents.indexOf(required) < 0) {
        error(handler.line, 'on ' + handler.event +
          ' には bot 宣言の intents に ' + required + ' が必要です。');
      }
    });
    if (program.usesMessageContent &&
        intents.indexOf('message_content') < 0) {
      error(1, 'message.content を読むには、bot 宣言の intents に ' +
        'message_content が必要です。');
    }
    errors.sort(function (a, b) { return a.line - b.line; });
    return { errors: errors, warnings: warnings };
  }

  function summarize(program) {
    return {
      botName: program.bot ? program.bot.name : '',
      intents: program.bot
        ? program.bot.intents.map(function (intent) { return intent.name; })
        : [],
      commands: program.commands.map(function (command) {
        return { name: command.name, description: command.description };
      }),
      handlers: program.handlers.map(function (handler) {
        return handler.event;
      }),
      stores: program.stores.map(function (store) { return store.scope; })
    };
  }

  // 🔐 トークンらしき文字列があれば、値を出さずに止める
  function tokenLikeError() {
    return {
      line: 1,
      message: 'トークンらしき文字列が含まれています。コードに書かず、' +
        '環境変数 DISCORD_TOKEN で渡してください。漏れた可能性がある' +
        '場合は Developer Portal で再発行してください。' +
        'プレイグラウンドでは実行しません。'
    };
  }

  function checkSource(source) {
    var text = String(source == null ? '' : source);
    if (TOKEN_LIKE.test(text)) {
      return {
        ok: false, tokenLike: true, errors: [tokenLikeError()],
        warnings: [], unsupported: [], summary: null
      };
    }
    var program = parseProgram(text);
    var checked = checkProgram(program);
    return {
      ok: checked.errors.length === 0, tokenLike: false,
      errors: checked.errors, warnings: checked.warnings,
      unsupported: program.unsupported, summary: summarize(program)
    };
  }

  // 📌 dry-run相当の実行環境（ダミー値。実在のIDではない）
  function dummyMember() {
    return {
      id: '100000000000000001', name: 'テストユーザー',
      username: 'testuser', display_name: 'テストユーザー',
      mention: '<@100000000000000001>', bot: false
    };
  }

  function makeEnv(program, messageText) {
    var member = dummyMember();
    var env = {
      member: member,
      author: member,
      channel: {
        id: '100000000000000002', name: 'general',
        mention: '<#100000000000000002>'
      },
      guild: { id: '100000000000000003', name: 'テストサーバー' },
      bot: {
        name: program.bot ? program.bot.name : '',
        ping: 42, uptime: 0, mention: '<@100000000000000004>'
      },
      message: {
        content: messageText || '',
        author: { name: 'テストユーザー', bot: false }
      }
    };
    program.stores.forEach(function (store) {
      var values = {};
      store.fields.forEach(function (field) {
        values[field.name] = field.defaultValue === undefined
          ? 0 : field.defaultValue;
      });
      env[store.scope + '_store'] = values;
    });
    return env;
  }

  function dummyOptionValue(option) {
    if (option.defaultValue !== undefined) return option.defaultValue;
    switch (option.type) {
      case 'number':
      case 'integer': return 1;
      case 'boolean': return false;
      case 'member':
      case 'user':
      case 'mentionable': return dummyMember();
      case 'channel':
      case 'text_channel':
      case 'voice_channel':
        return {
          id: '100000000000000002', name: 'general',
          mention: '<#100000000000000002>'
        };
      case 'role':
        return { name: 'テストロール', mention: '<@&100000000000000005>' };
      default: return 'テスト';
    }
  }

  // 📌 式の評価（文字列・数値・真偽・比較・contains・補間まで）
  function evaluate(tokens, env, notes) {
    var pos = 0;
    function peek() { return tokens[pos]; }
    function advance() { return tokens[pos++]; }
    function isSymbol(value) {
      return peek() && peek().kind === 'symbol' && peek().value === value;
    }
    function isIdent(value) {
      return peek() && peek().kind === 'ident' && peek().value === value;
    }
    function fail(what) {
      var err = new Error(what);
      err.unsupported = what;
      throw err;
    }
    function interpolate(text) {
      return text.replace(/\{([^{}]+)\}/g, function (whole, inner) {
        var path = inner.trim().split('.');
        var value = env[path[0]];
        for (var k = 1; k < path.length; k += 1) {
          value = value == null ? undefined : value[path[k]];
        }
        if (value === undefined || value === null ||
            typeof value === 'object') {
          notes.push('{' + inner.trim() + '} はダミー値で置き換え' +
            'られなかったため、そのまま表示しています。');
          return whole;
        }
        return String(value);
      }).replace(/\u0000([{}])/g, '$1');
    }
    function parseOr() {
      var left = parseAnd();
      while (isIdent('or')) {
        advance();
        var right = parseAnd();
        left = Boolean(left || right);
      }
      return left;
    }
    function parseAnd() {
      var left = parseComparison();
      while (isIdent('and')) {
        advance();
        var right = parseComparison();
        left = Boolean(left && right);
      }
      return left;
    }
    function parseComparison() {
      var left = parseAdditive();
      while (peek()) {
        if (isIdent('contains')) {
          advance();
          var right = parseAdditive();
          left = String(left).indexOf(String(right)) >= 0;
        } else if (isIdent('exists')) {
          advance();
          left = left !== undefined && left !== null;
        } else if (['==', '!=', '<', '<=', '>', '>='].indexOf(
            peek().value) >= 0 && peek().kind === 'symbol') {
          var op = advance().value;
          var rhs = parseAdditive();
          if (op === '==') left = left === rhs;
          else if (op === '!=') left = left !== rhs;
          else if (op === '<') left = left < rhs;
          else if (op === '<=') left = left <= rhs;
          else if (op === '>') left = left > rhs;
          else left = left >= rhs;
        } else {
          break;
        }
      }
      return left;
    }
    function parseAdditive() {
      var left = parseMultiplicative();
      while (isSymbol('+') || isSymbol('-')) {
        var op = advance().value;
        var right = parseMultiplicative();
        left = op === '+' ? left + right : left - right;
      }
      return left;
    }
    function parseMultiplicative() {
      var left = parseUnary();
      while (isSymbol('*') || isSymbol('/') || isSymbol('%')) {
        var op = advance().value;
        var right = parseUnary();
        if (op === '*') left = left * right;
        else if (op === '/') left = right === 0 ? 0 : left / right;
        else left = right === 0 ? 0 : left % right;
      }
      return left;
    }
    function parseUnary() {
      if (isIdent('not')) {
        advance();
        return !parseUnary();
      }
      if (isSymbol('-')) {
        advance();
        return -parseUnary();
      }
      return parsePostfix();
    }
    function parsePostfix() {
      var value = parsePrimary();
      while (isSymbol('.')) {
        advance();
        var prop = advance();
        value = value == null ? undefined : value[prop.value];
      }
      return value;
    }
    function parsePrimary() {
      var token = advance();
      if (!token) fail('式');
      if (token.kind === 'string') return interpolate(token.value);
      if (token.kind === 'number') return token.value;
      if (token.kind === 'symbol' && token.value === '(') {
        var inner = parseOr();
        if (isSymbol(')')) advance();
        return inner;
      }
      if (token.kind === 'ident') {
        if (token.value === 'true') return true;
        if (token.value === 'false') return false;
        if (isSymbol('(')) {
          // 💡 呼び出しは member_store_for だけ近似し、他は未対応
          var depth = 0;
          while (peek()) {
            if (isSymbol('(')) depth += 1;
            if (isSymbol(')')) {
              depth -= 1;
              advance();
              if (depth === 0) break;
              continue;
            }
            advance();
          }
          if (token.value === 'member_store_for' && env.member_store) {
            return env.member_store;
          }
          fail(token.value + '()');
        }
        if (!(token.value in env)) fail(token.value);
        return env[token.value];
      }
      fail('式');
      return undefined;
    }
    var result = parseOr();
    if (pos < tokens.length) fail('式の続き');
    return result;
  }

  function displayValue(value) {
    if (value === undefined || value === null) return '';
    if (typeof value === 'object') {
      return value.mention || value.name || '';
    }
    return String(value);
  }

  // 📌 文の実行。出力は行の配列へ集める
  function runBlock(statements, env, label, out, notes) {
    for (var i = 0; i < statements.length; i += 1) {
      var stmt = statements[i];
      try {
        if (stmt.kind === 'reply') {
          var text = displayValue(evaluate(stmt.expr, env, notes));
          out.push('[' + label + ':reply] ' + text +
            (stmt.ephemeral ? '（ephemeral: 自分だけに見えます）' : ''));
        } else if (stmt.kind === 'log') {
          out.push('[' + label + ':log] ' +
            displayValue(evaluate(stmt.expr, env, notes)));
        } else if (stmt.kind === 'send') {
          // 💡 send チャンネル "本文" の形だけ近似する
          var rest = stmt.expr.slice();
          if (rest.length > 1 && rest[0].kind === 'ident') {
            rest = rest.slice(1);
          }
          out.push('[' + label + ':send] ' +
            displayValue(evaluate(rest, env, notes)));
        } else if (stmt.kind === 'if') {
          var cond = evaluate(stmt.cond, env, notes);
          var branch = cond ? stmt.thenBody : stmt.elseBody;
          if (runBlock(branch, env, label, out, notes) === 'stop') {
            return 'stop';
          }
        } else if (stmt.kind === 'let') {
          env[stmt.name] = evaluate(stmt.expr, env, notes);
        } else if (stmt.kind === 'assign') {
          var value = evaluate(stmt.expr, env, notes);
          var path = stmt.target.filter(function (t) {
            return t.kind === 'ident';
          }).map(function (t) { return t.value; });
          var owner = env;
          for (var k = 0; k < path.length - 1; k += 1) {
            owner = owner[path[k]];
            if (owner == null) break;
          }
          if (owner == null) {
            out.push('[未対応] ' + stmt.line + '行目: ' +
              path.join('.') + ' への代入は' + UNSUPPORTED_HINT);
          } else if (stmt.op === '+=') {
            owner[path[path.length - 1]] += value;
          } else if (stmt.op === '-=') {
            owner[path[path.length - 1]] -= value;
          } else {
            owner[path[path.length - 1]] = value;
          }
        } else if (stmt.kind === 'reset') {
          var resetPath = stmt.expr.filter(function (t) {
            return t.kind === 'ident';
          }).map(function (t) { return t.value; });
          var resetOwner = env;
          for (var r = 0; r < resetPath.length - 1; r += 1) {
            resetOwner = resetOwner[resetPath[r]];
            if (resetOwner == null) break;
          }
          if (resetOwner != null && resetPath.length) {
            resetOwner[resetPath[resetPath.length - 1]] = 0;
          }
        } else if (stmt.kind === 'stop') {
          return 'stop';
        } else if (stmt.kind === 'unsupported') {
          out.push('[未対応] ' + stmt.line + '行目: ' + stmt.what +
            ' は' + UNSUPPORTED_HINT);
        }
      } catch (err) {
        out.push('[未対応] ' + stmt.line + '行目: ' +
          (err.unsupported || 'この文') + ' は' + UNSUPPORTED_HINT);
      }
    }
    return null;
  }

  // 📌 dry-run相当: ready → message → command の順に試す
  function dryRun(source, options) {
    var opts = options || {};
    var text = String(source == null ? '' : source);
    if (TOKEN_LIKE.test(text)) {
      return {
        ok: false, tokenLike: true, errors: [tokenLikeError()],
        unsupported: [], lines: [], notes: []
      };
    }
    var program = parseProgram(text);
    var checked = checkProgram(program);
    if (checked.errors.length) {
      return {
        ok: false, tokenLike: false, errors: checked.errors,
        unsupported: program.unsupported, lines: [], notes: []
      };
    }
    var summary = summarize(program);
    var lines = [
      'dry-run相当: Discordへ接続しません。' +
        '入力はブラウザの外へ送りません。',
      'Bot: ' + summary.botName,
      'intents: ' + (summary.intents.join(', ') || 'なし')
    ];
    summary.commands.forEach(function (command) {
      lines.push('command /' + command.name + ': ' + command.description);
    });
    summary.handlers.forEach(function (event) {
      lines.push('on ' + event);
    });
    var notes = [];
    var env = makeEnv(program, opts.message || '');
    var ready = program.handlers.filter(function (handler) {
      return handler.event === 'ready';
    })[0];
    if (ready) runBlock(ready.body, env, 'ready', lines, notes);
    var messageHandler = program.handlers.filter(function (handler) {
      return handler.event === 'message';
    })[0];
    if (opts.message) {
      if (messageHandler) {
        runBlock(messageHandler.body, env, 'message', lines, notes);
      } else {
        notes.push('on message がないため、メッセージへの反応は' +
          'ありませんでした。');
      }
    } else if (messageHandler) {
      notes.push('メッセージを入力すると on message も試せます。');
    }
    if (opts.command) {
      var wanted = String(opts.command).replace(/^\//, '');
      var command = program.commands.filter(function (candidate) {
        return candidate.name === wanted;
      })[0];
      if (!command) {
        var names = program.commands.map(function (candidate) {
          return candidate.name;
        });
        lines.push('エラー: コマンド ' + wanted + ' はありません。' +
          suggestionSuffix(wanted, names) +
          '使えるコマンドは ' +
          (names.join(', ') || '（なし）') + ' です。');
      } else {
        command.options.forEach(function (option) {
          env[option.name] = dummyOptionValue(option);
          notes.push('オプション ' + option.name + ' には' +
            (option.defaultValue !== undefined
              ? '既定値' : 'ダミー値') + 'を使いました。');
        });
        runBlock(command.body, env, 'command', lines, notes);
      }
    }
    program.unsupported.forEach(function (item) {
      notes.push(item.line + '行目: ' + item.what + ' は' +
        UNSUPPORTED_HINT);
    });
    return {
      ok: true, tokenLike: false, errors: [],
      unsupported: program.unsupported, lines: lines, notes: notes,
      summary: summary
    };
  }

  // 📌 結果を画面へ出す文面に整える
  function formatCheck(result) {
    var lines = [];
    if (result.errors.length) {
      result.errors.forEach(function (err) {
        lines.push('エラー: ' + err.line + '行目: ' + err.message);
      });
    } else {
      lines.push('OK: ' + result.summary.botName + '（コマンド ' +
        result.summary.commands.length + ' 件、ハンドラ ' +
        result.summary.handlers.length + ' 件、store ' +
        result.summary.stores.length + ' 件）');
      lines.push('intents: ' +
        (result.summary.intents.join(', ') || 'なし'));
      result.summary.commands.forEach(function (command) {
        lines.push('command /' + command.name + ': ' +
          command.description);
      });
      result.summary.handlers.forEach(function (event) {
        lines.push('on ' + event);
      });
    }
    result.unsupported.forEach(function (item) {
      lines.push('未対応: ' + item.line + '行目: ' + item.what + ' は' +
        UNSUPPORTED_HINT);
    });
    if (!result.errors.length && result.unsupported.length) {
      lines.push('未対応の部分は検査できていません。' +
        '全体の確認は本体の saba check で行ってください。');
    }
    return lines.join('\n');
  }

  function formatDryRun(result) {
    if (result.errors.length) {
      return result.errors.map(function (err) {
        return 'エラー: ' + err.line + '行目: ' + err.message;
      }).join('\n');
    }
    var lines = result.lines.slice();
    result.notes.forEach(function (note) {
      lines.push('メモ: ' + note);
    });
    return lines.join('\n');
  }

  var api = {
    SAMPLES: SAMPLES,
    KNOWN_INTENTS: KNOWN_INTENTS,
    KNOWN_EVENTS: KNOWN_EVENTS,
    checkSource: checkSource,
    dryRun: dryRun,
    formatCheck: formatCheck,
    formatDryRun: formatDryRun,
    suggestion: suggestion
  };
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = api;
  }
  global.SabaPlayground = api;

  // 📌 画面との接続（ブラウザで開いたときだけ）
  if (typeof document === 'undefined') return;
  var codeEl = document.getElementById('pg-code');
  if (!codeEl) return;
  var sampleEl = document.getElementById('pg-sample');
  var commandEl = document.getElementById('pg-command');
  var messageEl = document.getElementById('pg-message');
  var outputEl = document.getElementById('pg-output');
  var listEl = document.getElementById('pg-commands');

  function show(text) {
    // 💡 入力をHTMLとして解釈させない
    outputEl.textContent = text;
  }
  function refreshCommandList() {
    if (!listEl) return;
    var result = checkSource(codeEl.value);
    listEl.textContent = '';
    if (!result.summary) return;
    result.summary.commands.forEach(function (command) {
      var option = document.createElement('option');
      option.value = command.name;
      listEl.appendChild(option);
    });
  }
  function loadSample(key) {
    var sample = SAMPLES[key];
    if (!sample) return;
    codeEl.value = sample.code;
    commandEl.value = sample.command;
    messageEl.value = sample.message;
    refreshCommandList();
    show('サンプル「' + sample.label + '」を読み込みました。' +
      '「検査する」か「dry-run相当を実行」を押してください。');
  }
  Object.keys(SAMPLES).forEach(function (key) {
    var option = document.createElement('option');
    option.value = key;
    option.textContent = SAMPLES[key].label;
    sampleEl.appendChild(option);
  });
  sampleEl.addEventListener('change', function () {
    loadSample(sampleEl.value);
  });
  document.getElementById('pg-check').addEventListener('click', function () {
    show(formatCheck(checkSource(codeEl.value)));
    refreshCommandList();
  });
  document.getElementById('pg-run').addEventListener('click', function () {
    show(formatDryRun(dryRun(codeEl.value, {
      command: commandEl.value.trim(),
      message: messageEl.value
    })));
    refreshCommandList();
  });
  // 💡 Tabキーで字下げできるようにする
  codeEl.addEventListener('keydown', function (event) {
    if (event.key !== 'Tab') return;
    event.preventDefault();
    var start = codeEl.selectionStart;
    codeEl.setRangeText('  ', start, codeEl.selectionEnd, 'end');
  });
  loadSample('ping');
})(typeof window !== 'undefined' ? window : globalThis);
