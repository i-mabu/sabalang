# 📌 実行系の共通テストデータ

Python参照実装と6言語実行系（Node.js／TypeScript／Go／
C#／Java／Rust）で、同じIR入力に対して同じdry-run
アクション列が出ることを確認するための共通ケースです。
実行系の正式／実験的の区分は [IR.md](../../IR.md) を
参照してください。

## ケース一覧

| ケース | 内容 |
|---|---|
| `basic-command` | ready／messageハンドラ、オプションと既定値、if／else |
| `expressions` | 関数、リスト・レコード、組み込み、数値表記（割合・大きな数・指数表記） |
| `store-schedule` | member／guild store、schedule、reminder |
| `components` | Embed、ボタン、選択メニュー、モーダルと各ハンドラ |
| `control-flow` | for／while、try／throw／catch |
| `property-size` | オブジェクトの実フィールド（`size` / `length` / `count`）優先と要素数フォールバック |

各ケースは3点セットです。

- `<ケース>.saba`: 原稿
- `<ケース>.ir.json`: `saba compile` の出力（IR v5）
- `<ケース>.actions.json`: dry-runアクション列の期待値
  （正準JSON 1行＋改行。数値表記とキー順まで含めて
  厳密に比較します）

## 確認方法

Python参照実装との一致はテストで確認します
（原稿からIRを再生成して `.ir.json` と比べ、dry-run
アクション列を `.actions.json` と比べます）。

```bash
PYTHONPATH=src python3 -m unittest tests.test_runtime_testdata
```

各言語実行系は、CIの各ジョブで全ケースを回して
期待値とdiffします。手元では例えば次の形です
（他の言語も `<ケース>.ir.json --dry-run` の出力を
`<ケース>.actions.json` とdiffします）。

```bash
for f in runtimes/testdata/*.ir.json; do
  n=$(basename "$f" .ir.json)
  node runtimes/node/saba-vm.mjs "$f" --dry-run > /tmp/actions.json
  diff "runtimes/testdata/$n.actions.json" /tmp/actions.json
done
```

## ケースの追加・更新

1. `<ケース>.saba` を書き、`saba check` を通します
2. IRを生成します:
   `PYTHONPATH=src python3 -m sabalang.cli compile runtimes/testdata/<ケース>.saba --out runtimes/testdata/<ケース>.ir.json`
3. 期待値をPython参照実装から生成します
   （`IrVm(ir).run_dry_run()` の結果を
   `canonical_json_dumps(..., separators=(",", ":"))`
   で1行にして改行を付けます）
4. 全実行系でdry-run出力が期待値と一致することを
   確認します。意味論を変える変更で期待値が変わる
   場合は、理由をCHANGELOGへ書きます
