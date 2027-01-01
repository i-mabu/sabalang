# 📦 パッケージマネージャ用テンプレート

Homebrew Formula（macOS / Linux）および Scoop manifest（Windows）を、
リリース時の `SHA256SUMS` から自動生成するためのテンプレートです。

> 本ディレクトリは**リポジトリ内で完結する土台**です。
> 外部の Homebrew Tap・Scoop Bucket への登録や公開はまだ行っていません。

## 構成

| ファイル | 対象 | 実行系 | 対応環境 |
|---|---|---|---|
| `homebrew/saba.rb.template` | Homebrew | Go単体バイナリ | macOS arm64 / Linux amd64・arm64 |
| `homebrew/saba-rust.rb.template` | Homebrew | Rust単体バイナリ | macOS arm64 / Linux amd64・arm64 |
| `scoop/saba.json.template` | Scoop | Go単体バイナリ | Windows amd64 |
| `scoop/saba-rust.json.template` | Scoop | Rust単体バイナリ | Windows amd64 |

## リリース時の自動生成

`.github/workflows/release.yml` が `SHA256SUMS` を作成した直後に、
次のスクリプトを実行して GitHub Release 資産へ生成物を添付します。

```bash
python3 scripts/generate_package_manifests.py \
  --version vX.Y.Z \
  --checksums dist/SHA256SUMS \
  --out dist/manifests
```

| 出力ファイル | 説明 |
|---|---|
| `saba.rb` | Homebrew Formula（Go版） |
| `saba-rust.rb` | Homebrew Formula（Rust版） |
| `saba.json` | Scoop manifest（Go版） |
| `saba-rust.json` | Scoop manifest（Rust版） |

## ローカル検証

| 環境 | 確認コマンド |
|---|---|
| Homebrew（macOS / Linux） | `brew install --build-from-source ./dist/manifests/saba.rb` または `brew audit --formula ./dist/manifests/saba.rb` |
| Scoop（Windows） | `scoop install .\dist\manifests\saba.json` |

必須アセットのハッシュが `SHA256SUMS` に欠けている場合、
`scripts/generate_package_manifests.py` はエラーで停止します。
また、`saba.rb` と `saba-rust.rb` はどちらも `saba` コマンドを配置するため、
`conflicts_with` を記載しています。

## 将来の外部公開手順（未実施）

| パッケージマネージャ | 公開時に必要な作業 |
|---|---|
| Homebrew | 専用 tap リポジトリへ `saba.rb` / `saba-rust.rb` を配置し、`brew tap` で案内 |
| Scoop | 専用 bucket リポジトリの `bucket/` へ `saba.json` / `saba-rust.json` を配置し、`scoop bucket add` で案内 |
