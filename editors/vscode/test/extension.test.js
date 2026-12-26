// 📌 VS Code拡張の素性テスト
"use strict";

const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");

const root = path.join(__dirname, "..");

// 💡 JSONが読めて、参照先ファイルがそろっていること
const pkg = JSON.parse(
  fs.readFileSync(path.join(root, "package.json"), "utf8"));
assert.strictEqual(pkg.name, "sabalang");
assert.ok(pkg.contributes.languages[0].extensions.includes(".saba"));
for (const relative of [
  pkg.main,
  pkg.icon,
  pkg.contributes.languages[0].configuration,
  pkg.contributes.grammars[0].path,
  pkg.contributes.snippets[0].path,
  "README.md",
  "CHANGELOG.md",
  "LICENSE",
]) {
  assert.ok(fs.existsSync(path.join(root, relative)), relative);
}

// 💡 文法とスニペットがJSONとして読めること
const grammar = JSON.parse(fs.readFileSync(
  path.join(root, "syntaxes/sabalang.tmLanguage.json"), "utf8"));
assert.strictEqual(grammar.scopeName, "source.sabalang");
const snippets = JSON.parse(fs.readFileSync(
  path.join(root, "snippets/sabalang.json"), "utf8"));
assert.ok(Object.keys(snippets).length >= 8);

// 💡 言語サーバー起動と設定の入口があること
const source = fs.readFileSync(
  path.join(root, "src/extension.js"), "utf8");
for (const needle of [
  "sabalang.restartLanguageServer",
  "sabalang.checkCurrentFile",
  "textDocument/publishDiagnostics",
  "registerCompletionItemProvider",
  "registerHoverProvider",
  "registerDocumentFormattingEditProvider",
  "registerDocumentSymbolProvider",
]) {
  assert.ok(source.includes(needle), needle);
}
assert.ok(pkg.contributes.configuration.properties[
  "sabalang.serverCommand"]);

console.log("vscode extension tests passed");
