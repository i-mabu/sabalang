# 📌 公開手順（PyPI / VS Codeマーケットプレイス）

SabaLang本体とVS Code拡張を公開するための手順です。
公開そのものにはアカウントと認証が要るため、その部分は
リポジトリ管理者の手作業です。秘密値はコード・イシュー・
チャットへ書かず、GitHub Secretsと各サービスの画面だけで
扱います。

次版のリリースノート下書きと公開前チェックは
[docs/release-notes-next.md](docs/release-notes-next.md) にあります。
下書きの時点ではタグ付け・公開を行いません。

## PyPI（本体）

公開後は導入が1コマンドになります。

```bash
pipx install "sabalang[discord]"
saba --version
```

### 初回だけの手作業

1. [PyPI](https://pypi.org/) のアカウントを作り、2要素認証を
   有効にする
2. PyPIの「Publishing」から Trusted Publisher を登録する
   - PyPI Project Name: `sabalang`
   - Owner: `sabalang`
   - Repository name: `sabalang`
   - Workflow name: `publish-pypi.yml`
   - Environment name: `pypi`
3. GitHubリポジトリの Settings → Environments に `pypi` を作る
   （必要なら Required reviewers を付けて承認制にする）

### 公開のしかた

- 版タグ `vX.Y.Z` をpushすると
  `.github/workflows/publish-pypi.yml` がテスト→wheel/sdist
  作成→OIDC（Trusted Publishing）で公開まで行います。
  APIトークンは不要です
- 手動でも Actions →「Publish to PyPI」→ Run workflow で
  実行できます。その場合は公開する版タグ（`vX.Y.Z`）の入力が
  必須で、タグと `pyproject.toml` の版が一致しないと止まります
- 順序に注意: Trusted Publisher登録と `pypi` Environment作成が
  済む前に版タグをpushすると、このワークフローは公開段階で
  失敗します。初回は手作業を済ませてからタグを打ってください
- 公開済みの版は上書きできません。直す場合は版を上げます

## VS Codeマーケットプレイス（拡張）

公開後はVS Codeの拡張検索、または次で導入できます。
先に本体（`saba`）の導入が必要です。

```bash
code --install-extension i-mabu.sabalang
```

### 初回だけの手作業

1. [Visual Studio Marketplace](https://marketplace.visualstudio.com/manage)
   で publisher `i-mabu` を作る
   （拡張リポジトリ `sabalang/vscode-sabalang` の `package.json` の
   `publisher` と同じ名前）
2. Marketplaceのpublisher管理画面で Trusted Publishing
   ポリシーを登録する
   - Owner: `sabalang`
   - Repository name: `vscode-sabalang`
   - Workflow name: `publish-vscode.yml`
   - PAT・Azure DevOps組織・`VSCE_PAT` Secretは不要

### 公開のしかた

- 拡張リポジトリの Actions →「Publish VS Code extension」→
  Run workflow で実行します。拡張テスト→VSIX作成→
  `npx @vscode/vsce publish --oidc`（OIDC、Trusted
  Publishing）の順です
- 拡張の版を上げる場合は拡張リポジトリの `package.json` の
  `version` と `CHANGELOG.md` を更新します

## 公開後の確認

- PyPI: `pipx install "sabalang[discord]"` で入り、
  `saba --version` と `saba check` が動くこと
- 拡張: VS Codeで `.saba` を開き、ハイライト・補完・診断が
  出ること（本体未導入時は案内が出ること）
- 公式サイトとREADMEの導入案内を、公開済みの形へ更新すること
