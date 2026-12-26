// 📌 SabaLang VS Code拡張
// 💡 依存パッケージなしで、`saba lsp` とJSON-RPCで話す
"use strict";

const { spawn } = require("node:child_process");
const vscode = require("vscode");

// 📌 言語サーバーとの接続
class LanguageClient {
  constructor(output) {
    this.output = output;
    this.process = null;
    this.buffer = Buffer.alloc(0);
    this.nextId = 1;
    this.pending = new Map();
    this.diagnostics = vscode.languages.createDiagnosticCollection(
      "sabalang");
  }

  // 📌 起動する
  start() {
    const config = vscode.workspace.getConfiguration("sabalang");
    if (!config.get("enableLanguageServer", true)) {
      this.output.appendLine(
        "言語サーバーは設定で無効です。ハイライトとスニペットだけ使えます。");
      return;
    }
    const command = config.get("serverCommand", "saba");
    const args = config.get("serverArgs", ["lsp"]);
    this.process = spawn(command, args, {
      cwd: vscode.workspace.workspaceFolders?.[0]?.uri.fsPath,
      shell: process.platform === "win32",
    });
    this.process.stdout.on("data", (chunk) => this.onData(chunk));
    this.process.stderr.on("data", (chunk) => {
      this.output.append(chunk.toString());
    });
    this.process.on("error", (error) => {
      this.output.appendLine(
        `言語サーバーを起動できませんでした: ${error.message}`);
      this.output.appendLine(
        "saba が導入され、PATHから実行できるか確認してください。" +
        "設定 sabalang.serverCommand でも指定できます。");
    });
    this.process.on("exit", (code) => {
      this.output.appendLine(`言語サーバーが終了しました（${code}）。`);
      for (const { reject } of this.pending.values()) {
        reject(new Error("言語サーバーが終了しました"));
      }
      this.pending.clear();
      this.process = null;
    });
    this.request("initialize", {
      processId: process.pid,
      rootUri: vscode.workspace.workspaceFolders?.[0]?.uri.toString()
        ?? null,
      capabilities: {},
    }).then(() => {
      this.notify("initialized", {});
      for (const document of vscode.workspace.textDocuments) {
        this.open(document);
      }
    }).catch((error) => {
      this.output.appendLine(`初期化に失敗しました: ${error.message}`);
    });
  }

  // 📌 停止する
  async stop() {
    if (!this.process) {
      return;
    }
    try {
      await this.request("shutdown", null);
      this.notify("exit", null);
    } catch {
      this.process.kill();
    }
    this.process = null;
  }

  // 📌 再起動する
  async restart() {
    await this.stop();
    this.start();
  }

  // 📌 要求を送る
  request(method, params) {
    if (!this.process) {
      return Promise.reject(new Error("言語サーバーが起動していません"));
    }
    const id = this.nextId++;
    const payload = { jsonrpc: "2.0", id, method, params };
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.write(payload);
    });
  }

  // 📌 通知を送る
  notify(method, params) {
    if (this.process) {
      this.write({ jsonrpc: "2.0", method, params });
    }
  }

  // 📌 1件書き込む
  write(payload) {
    const body = Buffer.from(JSON.stringify(payload), "utf8");
    this.process.stdin.write(
      `Content-Length: ${body.length}\r\n\r\n`);
    this.process.stdin.write(body);
  }

  // 📌 受信データを組み立てる
  onData(chunk) {
    this.buffer = Buffer.concat([this.buffer, chunk]);
    for (;;) {
      const headerEnd = this.buffer.indexOf("\r\n\r\n");
      if (headerEnd < 0) {
        return;
      }
      const header = this.buffer.subarray(0, headerEnd).toString();
      const match = /Content-Length:\s*(\d+)/i.exec(header);
      if (!match) {
        this.buffer = this.buffer.subarray(headerEnd + 4);
        continue;
      }
      const length = Number(match[1]);
      const start = headerEnd + 4;
      if (this.buffer.length < start + length) {
        return;
      }
      const body = this.buffer.subarray(start, start + length);
      this.buffer = this.buffer.subarray(start + length);
      this.onMessage(JSON.parse(body.toString("utf8")));
    }
  }

  // 📌 受信メッセージを処理する
  onMessage(message) {
    if (message.id !== undefined && this.pending.has(message.id)) {
      const { resolve, reject } = this.pending.get(message.id);
      this.pending.delete(message.id);
      if (message.error) {
        reject(new Error(message.error.message));
      } else {
        resolve(message.result);
      }
      return;
    }
    if (message.method === "textDocument/publishDiagnostics") {
      const uri = vscode.Uri.parse(message.params.uri);
      const diagnostics = (message.params.diagnostics || []).map(
        (item) => {
          const range = new vscode.Range(
            item.range.start.line, item.range.start.character,
            item.range.end.line, item.range.end.character);
          const severity = item.severity === 2
            ? vscode.DiagnosticSeverity.Warning
            : vscode.DiagnosticSeverity.Error;
          const diagnostic = new vscode.Diagnostic(
            range, item.message, severity);
          diagnostic.source = item.source || "sabalang";
          return diagnostic;
        });
      this.diagnostics.set(uri, diagnostics);
    }
  }

  // 📌 文書を開いたことを伝える
  open(document) {
    if (document.languageId !== "sabalang") {
      return;
    }
    this.notify("textDocument/didOpen", {
      textDocument: {
        uri: document.uri.toString(),
        languageId: "sabalang",
        version: document.version,
        text: document.getText(),
      },
    });
  }

  // 📌 文書の変更を伝える
  change(document) {
    if (document.languageId !== "sabalang") {
      return;
    }
    this.notify("textDocument/didChange", {
      textDocument: {
        uri: document.uri.toString(),
        version: document.version,
      },
      contentChanges: [{ text: document.getText() }],
    });
  }

  // 📌 文書を閉じたことを伝える
  close(document) {
    if (document.languageId !== "sabalang") {
      return;
    }
    this.notify("textDocument/didClose", {
      textDocument: { uri: document.uri.toString() },
    });
    this.diagnostics.delete(document.uri);
  }
}

// 📌 有効化
function activate(context) {
  const output = vscode.window.createOutputChannel("SabaLang");
  const client = new LanguageClient(output);
  context.subscriptions.push(output, client.diagnostics);
  client.start();

  context.subscriptions.push(
    vscode.workspace.onDidOpenTextDocument((document) => {
      client.open(document);
    }),
    vscode.workspace.onDidChangeTextDocument((event) => {
      client.change(event.document);
    }),
    vscode.workspace.onDidSaveTextDocument((document) => {
      if (document.languageId === "sabalang") {
        client.notify("textDocument/didSave", {
          textDocument: { uri: document.uri.toString() },
          text: document.getText(),
        });
      }
    }),
    vscode.workspace.onDidCloseTextDocument((document) => {
      client.close(document);
    }),
    vscode.commands.registerCommand(
      "sabalang.restartLanguageServer", async () => {
        await client.restart();
        vscode.window.showInformationMessage(
          "SabaLang言語サーバーを再起動しました。");
      }),
    vscode.commands.registerCommand(
      "sabalang.checkCurrentFile", async () => {
        const editor = vscode.window.activeTextEditor;
        if (!editor || editor.document.languageId !== "sabalang") {
          vscode.window.showWarningMessage(
            ".saba ファイルを開いてから実行してください。");
          return;
        }
        await editor.document.save();
        const terminal = vscode.window.createTerminal("SabaLang check");
        terminal.show();
        terminal.sendText(
          `saba check "${editor.document.uri.fsPath}"`);
      }),
    vscode.languages.registerCompletionItemProvider(
      { language: "sabalang" },
      {
        async provideCompletionItems(document, position) {
          try {
            const result = await client.request(
              "textDocument/completion", {
                textDocument: { uri: document.uri.toString() },
                position: {
                  line: position.line,
                  character: position.character,
                },
              });
            return (result?.items || []).map((item) => {
              const completion = new vscode.CompletionItem(
                item.label, item.kind);
              completion.detail = item.detail;
              if (item.documentation?.value) {
                completion.documentation = new vscode.MarkdownString(
                  item.documentation.value);
              }
              return completion;
            });
          } catch {
            return [];
          }
        },
      },
      ".", " "),
    vscode.languages.registerHoverProvider(
      { language: "sabalang" },
      {
        async provideHover(document, position) {
          try {
            const result = await client.request(
              "textDocument/hover", {
                textDocument: { uri: document.uri.toString() },
                position: {
                  line: position.line,
                  character: position.character,
                },
              });
            if (!result?.contents?.value) {
              return null;
            }
            return new vscode.Hover(new vscode.MarkdownString(
              result.contents.value));
          } catch {
            return null;
          }
        },
      }),
    vscode.languages.registerDocumentFormattingEditProvider(
      { language: "sabalang" },
      {
        async provideDocumentFormattingEdits(document, options) {
          try {
            const result = await client.request(
              "textDocument/formatting", {
                textDocument: { uri: document.uri.toString() },
                options: {
                  tabSize: options.tabSize,
                  insertSpaces: options.insertSpaces,
                },
              });
            return (result || []).map((edit) => vscode.TextEdit.replace(
              new vscode.Range(
                edit.range.start.line, edit.range.start.character,
                edit.range.end.line, edit.range.end.character),
              edit.newText));
          } catch {
            return [];
          }
        },
      }),
    vscode.languages.registerDocumentSymbolProvider(
      { language: "sabalang" },
      {
        async provideDocumentSymbols(document) {
          try {
            const result = await client.request(
              "textDocument/documentSymbol", {
                textDocument: { uri: document.uri.toString() },
              });
            return (result || []).map((symbol) => {
              const range = new vscode.Range(
                symbol.range.start.line, symbol.range.start.character,
                symbol.range.end.line, symbol.range.end.character);
              const selection = new vscode.Range(
                symbol.selectionRange.start.line,
                symbol.selectionRange.start.character,
                symbol.selectionRange.end.line,
                symbol.selectionRange.end.character);
              return new vscode.DocumentSymbol(
                symbol.name, "", symbol.kind, range, selection);
            });
          } catch {
            return [];
          }
        },
      }),
  );
  context.subscriptions.push({ dispose: () => client.stop() });
}

// 📌 無効化
function deactivate() {}

module.exports = { activate, deactivate };
