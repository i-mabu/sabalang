# 📌 主要言語への再コンパイル
"""`.saba` から主要言語のプロジェクトを生成する。

方式は、`.saba` を中間表現（IR）へコンパイルし、その IR を
対象言語のソースへ埋め込んだうえで、同梱する実行系（ランタイム）
で動かす形である。意味論と安全機構は実行系側に一本化されている
ため、生成物でも命令数上限・メンション無効化・トークンの
環境変数読み取りだけが維持される。生成コードの冒頭には元の
`.saba` の宣言（コマンド・ハンドラ・store 等）を見出しとして
並べ、構造が追えるようにする。

変換できない構文は IR 変換の段階で、原因と次の手順を含む
日本語エラーで止める。黙って落とすことはしない。
"""

import json
import os
import shutil
from pathlib import Path
from typing import Any

from . import __version__
from .errors import SabaError, suggestion_suffix
from .ir import compile_program

# 💡 対象言語と別名
TARGETS = ("python", "node", "typescript", "go", "csharp", "java",
           "rust")
ALIASES = {
    "py": "python",
    "nodejs": "node",
    "js": "node",
    "ts": "typescript",
    "golang": "go",
    "cs": "csharp",
    "c#": "csharp",
    "rs": "rust",
}

# 💡 言語ごとの表示名と実行手順（生成README用）
_LABELS = {
    "python": "Python",
    "node": "Node.js",
    "typescript": "TypeScript",
    "go": "Go",
    "csharp": "C#",
    "java": "Java",
    "rust": "Rust",
}

_RUN_STEPS = {
    "python": (
        "pip install -r requirements.txt\n"
        "python bot.py --dry-run\n"
        "# 実接続（トークンは環境変数で渡す）\n"
        "DISCORD_TOKEN=<トークン> python bot.py"
    ),
    "node": (
        "npm install\n"
        "node bot.mjs --dry-run\n"
        "# 実接続（トークンは環境変数で渡す）\n"
        "DISCORD_TOKEN=<トークン> node bot.mjs"
    ),
    "typescript": (
        "npm ci\n"
        "npm run build\n"
        "node dist/bot.js --dry-run\n"
        "# 実接続（トークンは環境変数で渡す）\n"
        "DISCORD_TOKEN=<トークン> node dist/bot.js"
    ),
    "go": (
        "go run . --dry-run\n"
        "# 実接続（トークンは環境変数で渡す）\n"
        "DISCORD_TOKEN=<トークン> go run ."
    ),
    "csharp": (
        "dotnet run -- --dry-run\n"
        "# 実接続（トークンは環境変数で渡す）\n"
        "DISCORD_TOKEN=<トークン> dotnet run"
    ),
    "java": (
        "javac -encoding UTF-8 Bot.java SabaVm.java\n"
        "java Bot --dry-run\n"
        "# 実接続（トークンは環境変数で渡す）\n"
        "DISCORD_TOKEN=<トークン> java Bot"
    ),
    "rust": (
        "cargo run --locked -- --dry-run\n"
        "# 実接続（トークンは環境変数で渡す）\n"
        "DISCORD_TOKEN=<トークン> cargo run --locked --release"
    ),
}


def normalize_target(text: str) -> str:
    # 💡 別名を正規の対象名へ寄せる
    target = ALIASES.get(text.lower(), text.lower())
    if target not in TARGETS:
        raise SabaError(
            f"再コンパイル先 {text} は対応していません。"
            + suggestion_suffix(text.lower(), TARGETS)
            + f"対応言語は {'、'.join(TARGETS)} です。"
            f"--to にこのどれかを指定してください。")
    return target


def _runtimes_dir() -> Path:
    # 💡 実行系テンプレートの場所。環境変数、リポジトリ配置、
    # 💡 カレントディレクトリの順に探す
    candidates = []
    env = os.environ.get("SABA_RUNTIMES_DIR")
    if env:
        candidates.append(Path(env))
    candidates.append(Path(__file__).resolve().parents[2] / "runtimes")
    candidates.append(Path.cwd() / "runtimes")
    for candidate in candidates:
        if (candidate / "node" / "saba-vm.mjs").is_file():
            return candidate
    raise SabaError(
        "実行系テンプレート（runtimes/）が見つかりません。"
        "SabaLangのリポジトリから実行するか、環境変数 "
        "SABA_RUNTIMES_DIR に runtimes フォルダの場所を"
        "指定してください。")


def _outline(ir: dict[str, Any]) -> list[str]:
    # 💡 元の .saba の宣言を見出しとして並べる
    lines = [f"Bot: {ir['bot']['name']}"]
    intents = ", ".join(ir["bot"].get("intents") or [])
    if intents:
        lines.append(f"intents: {intents}")
    for handler in ir.get("handlers") or []:
        suffix = f" {handler['target_id']}" \
            if handler.get("target_id") else ""
        lines.append(f"on {handler['event']}{suffix}"
                     f"（{handler.get('line', '?')}行目）")
    for command in ir.get("commands") or []:
        path = " ".join(command.get("path") or [command["name"]])
        lines.append(f"command /{path}: "
                     f"{command.get('description', '')}"
                     f"（{command.get('line', '?')}行目）")
    for command in ir.get("context_menus") or []:
        lines.append(f"context_menu {command['name']}"
                     f"（{command.get('line', '?')}行目）")
    for command in ir.get("prefix_commands") or []:
        lines.append(f"prefix_command {command['name']}: "
                     f"{command.get('description', '')}"
                     f"（{command.get('line', '?')}行目）")
    for modal in ir.get("modals") or []:
        lines.append(f"modal {modal['id']}: {modal.get('title', '')}"
                     f"（{modal.get('line', '?')}行目）")
    for store in ir.get("stores") or []:
        fields = ", ".join(f["name"] for f in store.get("fields") or [])
        lines.append(f"store {store['scope']}: {fields}"
                     f"（{store.get('line', '?')}行目）")
    for schedule in ir.get("schedules") or []:
        lines.append(f"schedule {schedule['name']}"
                     f"（{schedule.get('line', '?')}行目）")
    for reminder in ir.get("reminders") or []:
        lines.append(f"reminder {reminder['name']}"
                     f"（{reminder.get('line', '?')}行目）")
    for history in ir.get("histories") or []:
        lines.append(f"history {history['name']}: "
                     f"limit {history.get('limit')}"
                     f"（{history.get('line', '?')}行目）")
    for function in ir.get("functions") or []:
        lines.append(f"function {function['name']}"
                     f"（{function.get('line', '?')}行目）")
    return lines


def _header(comment: str, source_name: str, target: str,
            ir: dict[str, Any]) -> str:
    # 💡 生成ファイル共通の冒頭コメント
    lines = [
        f"{comment} 📌 {source_name} の再コンパイル生成物"
        f"（{_LABELS[target]}）",
        f"{comment} saba recompile（SabaLang v{__version__}）で"
        f"生成しました。手で直す場合は元の .saba を直して"
        f"再生成してください。",
        f"{comment} 安全機構: トークンは環境変数 DISCORD_TOKEN "
        f"から実行系だけが読み、メンションは既定で無効、",
        f"{comment} 命令数上限10000、任意コード実行・無制限"
        f"ファイル／ネットワーク／プロセス起動はできません。",
        f"{comment}",
        f"{comment} 元の .saba の宣言:",
    ]
    lines.extend(f"{comment} - {line}" for line in _outline(ir))
    return "\n".join(lines) + "\n"


def _readme(source_name: str, target: str,
            ir: dict[str, Any]) -> str:
    outline = "\n".join(f"- {line}" for line in _outline(ir))
    return f"""# {ir['bot']['name']}（{_LABELS[target]}再コンパイル生成物）

`{source_name}` を `saba recompile --to {target}` で
{_LABELS[target]} へ再コンパイルしたプロジェクトです
（SabaLang v{__version__}、中間表現 IR 版{ir['version']}）。

## 実行

```bash
{_RUN_STEPS[target]}
```

`--dry-run` は Discord へ接続せず、送信予定のアクションを
JSON 1行で出します。実接続のトークンは環境変数
`DISCORD_TOKEN` で渡してください。コードへは書きません。

store をファイルへ残す場合は、ホスト側で環境変数
`SABA_IR_STORE_PATH` に保存先を指定してください。
プログラムからは場所が見えません。

## 構成

- 生成された入口ソースに、元の `.saba` をコンパイルした
  中間表現（IR）が埋め込まれています
- 同梱の実行系（ランタイム）が IR を読み、意味論と
  安全機構（命令数上限10000、メンション既定無効、
  任意コード実行・無制限ファイル／ネットワーク／
  プロセス起動の禁止）を維持します
- 直したい場合は元の `.saba` を直して再生成してください

## 元の宣言

{outline}
"""


def _copy(source: Path, dest: Path) -> None:
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, dest)


def _write(dest: Path, text: str) -> None:
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(text, encoding="utf-8")


def _quoted_chunks(text: str) -> list[str]:
    # 💡 大きな文字列リテラルを行単位で分割する（Java / C# 用）。
    # 💡 文字の途中で切るとエスケープやサロゲートペアが壊れる
    lines = text.split("\n")
    return [line + "\n" for line in lines[:-1]] + lines[-1:]


def _gen_python(out: Path, source_name: str, ir: dict[str, Any],
                program: Any) -> list[str]:
    # 💡 Python版は sabalang パッケージを依存として使い、
    # 💡 元ソースを埋め込んで実接続、IRで dry-run する
    ir_json = json.dumps(ir, ensure_ascii=False, indent=2)
    sources = {}
    for path_text in program.source_files or []:
        path = Path(path_text)
        if path.is_file():
            sources[path.name] = path.read_text(encoding="utf-8")
    if not sources:
        raise SabaError(
            "元の .saba ソースを読めませんでした。"
            "ファイルの場所と読み取り権限を確認してください。")
    entry = Path(program.entry_file or source_name).name
    header = _header("#", source_name, "python", ir)
    bot = f'''{header}"""再コンパイル生成物。元の .saba は SOURCE_FILES に入っています。"""

import json
import os
import sys
import tempfile
from pathlib import Path

# 💡 元の .saba ソース（import 先を含む）
SOURCE_FILES = {sources!r}
ENTRY_FILE = {entry!r}

# 💡 中間表現（IR）。dry-run の意味論確認に使う
PROGRAM_IR_JSON = {ir_json!r}


def main() -> int:
    if "--dry-run" in sys.argv[1:]:
        from sabalang.ir_vm import IrVm
        from sabalang.numfmt import canonical_json_dumps

        vm = IrVm(json.loads(PROGRAM_IR_JSON),
                  os.environ.get("SABA_IR_STORE_PATH") or None)
        actions = vm.run_dry_run()
        # 💡 Windowsの改行変換を避けてUTF-8のまま出す
        # 💡 数値は正準表記（1.0は1）で他実行系とそろえる
        sys.stdout.buffer.write(
            (canonical_json_dumps(actions,
                                  separators=(",", ":")) + "\\n")
            .encode("utf-8"))
        return 0
    # 🔐 トークンは環境変数からだけ読む。コードへは書かない
    token = os.environ.get("DISCORD_TOKEN", "")
    if not token:
        print("エラー: 環境変数 DISCORD_TOKEN が設定されて"
              "いません。Discord開発者ポータルで発行した"
              "Botトークンを DISCORD_TOKEN に設定して"
              "再実行してください（--dry-run では不要です）。",
              file=sys.stderr)
        return 1
    from sabalang.discord_adapter import run_bot
    from sabalang.loader import load_program

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for name, text in SOURCE_FILES.items():
            (root / name).write_text(text, encoding="utf-8")
        program = load_program(str(root / ENTRY_FILE))
        store_path = os.environ.get("SABA_IR_STORE_PATH") or str(
            Path(__file__).with_suffix(".store.db"))
        run_bot(program, token, store_path=store_path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
'''
    _write(out / "bot.py", bot)
    _write(out / "requirements.txt",
           f"sabalang[discord]=={__version__}\n")
    return ["bot.py", "requirements.txt"]


def _gen_node(out: Path, runtimes: Path, source_name: str,
              ir: dict[str, Any]) -> list[str]:
    ir_json = json.dumps(ir, ensure_ascii=False, indent=2)
    header = _header("//", source_name, "node", ir)
    bot = f'''{header}import {{ runDiscord, runDryRun }} from "./saba-vm.mjs";

// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています
const programIr = {ir_json};

if (process.argv.includes("--dry-run")) {{
  const actions = runDryRun(programIr,
    process.env.SABA_IR_STORE_PATH || null);
  process.stdout.write(`${{JSON.stringify(actions)}}\\n`, "utf-8");
}} else {{
  // 🔐 トークンは実行系が環境変数 DISCORD_TOKEN からだけ読む
  await runDiscord(programIr);
}}
'''
    _write(out / "bot.mjs", bot)
    _copy(runtimes / "node" / "saba-vm.mjs", out / "saba-vm.mjs")
    package = {
        "name": f"{ir['bot']['name']}-bot",
        "private": True,
        "type": "module",
        "engines": {"node": ">=18"},
        "scripts": {
            "start": "node bot.mjs",
            "dry-run": "node bot.mjs --dry-run",
        },
        "dependencies": {"discord.js": "14.29.0"},
    }
    _write(out / "package.json",
           json.dumps(package, ensure_ascii=False, indent=2) + "\n")
    return ["bot.mjs", "saba-vm.mjs", "package.json"]


def _gen_typescript(out: Path, runtimes: Path, source_name: str,
                    ir: dict[str, Any]) -> list[str]:
    src = runtimes / "typescript"
    written = []
    for name in ("vm.ts", "discord.ts", "dry-run.ts", "types.ts",
                 "index.ts", "cli.ts", "restrictions.ts"):
        _copy(src / "src" / name, out / "src" / name)
        written.append(f"src/{name}")
    for name in ("package.json", "package-lock.json", "tsconfig.json"):
        _copy(src / name, out / name)
        written.append(name)
    ir_json = json.dumps(ir, ensure_ascii=False, indent=2)
    header = _header("//", source_name, "typescript", ir)
    bot = f'''{header}import {{runDiscord}} from './discord.js';
import {{runDryRun}} from './dry-run.js';
import {{parseIr}} from './vm.js';

// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています
const programIrJson: unknown = {ir_json};

const ir = parseIr(programIrJson);
const storePath = process.env['SABA_IR_STORE_PATH'] || null;
if (process.argv.includes('--dry-run')) {{
  const actions = runDryRun(ir, {{storePath}});
  process.stdout.write(`${{JSON.stringify(actions)}}\\n`, 'utf-8');
}} else {{
  // 🔐 トークンは実行系が環境変数 DISCORD_TOKEN からだけ読む
  await runDiscord(ir, {{storePath}});
}}
'''
    _write(out / "src" / "bot.ts", bot)
    written.append("src/bot.ts")
    return written


def _gen_go(out: Path, runtimes: Path, source_name: str,
            ir: dict[str, Any]) -> list[str]:
    src = runtimes / "go"
    written = []
    for path in sorted(src.glob("*.go")):
        if path.name.endswith("_test.go") or \
                path.name == "embedded.go":
            continue
        _copy(path, out / path.name)
        written.append(path.name)
    _copy(src / "go.mod", out / "go.mod")
    written.append("go.mod")
    ir_json = json.dumps(ir, ensure_ascii=False, indent=2)
    header = _header("//", source_name, "go", ir)
    program = f'''{header}package main

// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています
const embeddedIR = {json.dumps(ir_json, ensure_ascii=False)}
'''
    _write(out / "program.go", program)
    written.append("program.go")
    return written


def _gen_csharp(out: Path, runtimes: Path, source_name: str,
                ir: dict[str, Any]) -> list[str]:
    src = runtimes / "csharp"
    written = []
    for path in sorted(src.glob("*.cs")):
        if path.name == "Embedded.cs":
            continue
        _copy(path, out / path.name)
        written.append(path.name)
    _copy(src / "SabaVm.csproj", out / "SabaVm.csproj")
    written.append("SabaVm.csproj")
    ir_json = json.dumps(ir, ensure_ascii=False, indent=2)
    chunks = " +\n        ".join(
        json.dumps(chunk, ensure_ascii=False)
        for chunk in _quoted_chunks(ir_json))
    header = _header("//", source_name, "csharp", ir)
    embedded = f'''{header}namespace SabaLang.CSharpRuntime;

// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています
internal static partial class Program
{{
    private const string EmbeddedIr =
        {chunks};
}}
'''
    _write(out / "Embedded.cs", embedded)
    written.append("Embedded.cs")
    return written


def _gen_java(out: Path, runtimes: Path, source_name: str,
              ir: dict[str, Any]) -> list[str]:
    _copy(runtimes / "java" / "SabaVm.java", out / "SabaVm.java")
    ir_json = json.dumps(ir, ensure_ascii=False, indent=2)
    # 💡 定数プールの上限（64KB）を避けるため実行時に組み立てる
    appends = "\n        ".join(
        "builder.append("
        + json.dumps(chunk, ensure_ascii=False) + ");"
        for chunk in _quoted_chunks(ir_json))
    header = _header("//", source_name, "java", ir)
    bot = f'''{header}// 💡 中間表現（IR）は PROGRAM_IR に、元の .saba の
// 💡 宣言順のまま入っています
public class Bot {{
    private static final String PROGRAM_IR = buildProgramIr();

    private static String buildProgramIr() {{
        StringBuilder builder = new StringBuilder();
        {appends}
        return builder.toString();
    }}

    public static void main(String[] args) {{
        // 🔐 トークンは実行系が環境変数 DISCORD_TOKEN からだけ読む
        SabaVm.runEmbedded(PROGRAM_IR, args);
    }}
}}
'''
    _write(out / "Bot.java", bot)
    return ["Bot.java", "SabaVm.java"]


def _gen_rust(out: Path, runtimes: Path, source_name: str,
              ir: dict[str, Any]) -> list[str]:
    src = runtimes / "rust"
    written = []
    _copy(src / "main.rs", out / "main.rs")
    written.append("main.rs")
    for name in ("Cargo.toml", "Cargo.lock"):
        _copy(src / "discord" / name, out / name)
        written.append(name)
    # 💡 生成物では VM 本体が1つ上の階層にある
    main_rs = (src / "discord" / "src" / "main.rs").read_text(
        encoding="utf-8").replace(
            'include!("../../main.rs");', 'include!("../main.rs");')
    _write(out / "src" / "main.rs", main_rs)
    written.append("src/main.rs")
    # 💡 ホスト境界の実装も生成物へ含める（include!先）
    _copy(src / "discord" / "src" / "host.rs",
          out / "src" / "host.rs")
    written.append("src/host.rs")
    # 💡 host.rs が include! するメディア実装と埋め込みフォント
    _copy(src / "discord" / "src" / "host_extras.rs",
          out / "src" / "host_extras.rs")
    written.append("src/host_extras.rs")
    _copy(src / "discord" / "src" / "host_font.bin",
          out / "src" / "host_font.bin")
    written.append("src/host_font.bin")
    _copy(src / "discord" / "FONT_LICENSE.txt",
          out / "FONT_LICENSE.txt")
    written.append("FONT_LICENSE.txt")
    ir_json = json.dumps(ir, ensure_ascii=False, indent=2)
    header = _header("//", source_name, "rust", ir)
    program = f'''{header}// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています
pub const PROGRAM_IR: &str = {json.dumps(ir_json, ensure_ascii=False)};
'''
    _write(out / "src" / "program.rs", program)
    written.append("src/program.rs")
    return written


def recompile(program: Any, source_name: str, target: str,
              out_dir: str, force: bool = False) -> list[str]:
    """検査済みプログラムを対象言語のプロジェクトへ生成する。

    戻り値は生成した相対パスの一覧。変換できない構文は
    IR 変換の日本語エラーで止める。
    """
    target = normalize_target(target)
    # 💡 変換できない構文はここで日本語エラーになる
    ir = compile_program(program)
    out = Path(out_dir)
    if out.exists() and any(out.iterdir()) and not force:
        raise SabaError(
            f"出力先 {out_dir} は空ではありません。"
            f"中身を確認して、空のフォルダを指定するか、"
            f"--force を付けて上書きしてください。")
    out.mkdir(parents=True, exist_ok=True)
    if target == "python":
        written = _gen_python(out, source_name, ir, program)
    else:
        runtimes = _runtimes_dir()
        generators = {
            "node": _gen_node,
            "typescript": _gen_typescript,
            "go": _gen_go,
            "csharp": _gen_csharp,
            "java": _gen_java,
            "rust": _gen_rust,
        }
        written = generators[target](out, runtimes, source_name, ir)
    _write(out / "README.md", _readme(source_name, target, ir))
    written.append("README.md")
    return written
