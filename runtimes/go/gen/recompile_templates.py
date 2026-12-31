# 📌 再コンパイル用テンプレートの埋め込み生成
"""他言語実行系のテンプレートをGo単体バイナリへ埋め込む。

対象は saba recompile が生成物へそのまま写すファイル
（node / typescript / csharp / java / rust）で、
gzip＋base64にして runtimes/go/cli_recompile_templates.go
へ書き出す。Go対象のテンプレートはバイナリ自身の
ソースを //go:embed で持つため、ここには入れない。

テンプレート側を変更したら再生成して差分を確認する:

    python3 runtimes/go/gen/recompile_templates.py

再生成忘れは cli_recompile_test.go の照合テストで検出する。
"""

import base64
import gzip
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[3]
RUNTIMES = ROOT / "runtimes"
OUT = RUNTIMES / "go" / "cli_recompile_templates.go"

# 💡 recompile.py の生成関数が写すファイルと1対1で対応させる
FILES = [
    "node/saba-vm.mjs",
    "typescript/src/vm.ts",
    "typescript/src/discord.ts",
    "typescript/src/dry-run.ts",
    "typescript/src/types.ts",
    "typescript/src/index.ts",
    "typescript/src/cli.ts",
    "typescript/src/restrictions.ts",
    "typescript/package.json",
    "typescript/package-lock.json",
    "typescript/tsconfig.json",
    # 💡 csharp は Embedded.cs を除く *.cs 全部（名前順）
    *sorted(
        f"csharp/{path.name}"
        for path in (RUNTIMES / "csharp").glob("*.cs")
        if path.name != "Embedded.cs"),
    "csharp/SabaVm.csproj",
    "java/SabaVm.java",
    "rust/main.rs",
    "rust/discord/Cargo.toml",
    "rust/discord/Cargo.lock",
    "rust/discord/src/main.rs",
    "rust/discord/src/host.rs",
    "rust/discord/src/host_extras.rs",
    "rust/discord/src/host_font.bin",
    "rust/discord/FONT_LICENSE.txt",
]


def main() -> None:
    lines = [
        "// 📌 再コンパイル用テンプレート（生成物・手で直さない）",
        "// 💡 gen/recompile_templates.py が他言語実行系の",
        "// 💡 テンプレートを gzip＋base64 で埋め込む。",
        "// 💡 テンプレートを変えたら再生成すること",
        "package main",
        "",
        "// 💡 キーは runtimes/ からの相対パス",
        "var recompileTemplates = map[string]string{",
    ]
    for name in FILES:
        raw = (RUNTIMES / name).read_bytes()
        encoded = base64.b64encode(
            gzip.compress(raw, compresslevel=9, mtime=0)
        ).decode("ascii")
        lines.append(f'\t"{name}":')
        # 💡 1行を短く保ち、差分を見やすくする
        chunks = [encoded[i:i + 100]
                  for i in range(0, len(encoded), 100)]
        for index, chunk in enumerate(chunks):
            suffix = " +" if index < len(chunks) - 1 else ","
            lines.append(f'\t\t"{chunk}"{suffix}')
    lines.append("}")
    lines.append("")
    OUT.write_text("\n".join(lines), encoding="utf-8")
    print(f"書き出しました: {OUT}（{len(FILES)}件）")


if __name__ == "__main__":
    main()
