# 📌 SabaLang 単体バイナリ 1行インストーラー（Windows / PowerShell）
# 💡 SHA256SUMSを検証してから配置し、明示しない限りユーザーPATHへ追記する
# 💡 Go版（既定）とRust版を -Runtime または $env:SABA_RUNTIME で選べる
[CmdletBinding()]
param(
  [ValidateSet("go", "rust")]
  [string]$Runtime = $(if ($env:SABA_RUNTIME) { $env:SABA_RUNTIME } else { "go" }),
  [string]$Version = $(if ($env:SABA_VERSION) { $env:SABA_VERSION } else { "latest" }),
  [string]$InstallDir = $(if ($env:SABA_INSTALL_DIR) { $env:SABA_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Programs\SabaLang\bin" }),
  [switch]$NoModifyPath,
  [switch]$DryRun,
  [switch]$Help
)

$ErrorActionPreference = "Stop"

# 💡 使い方を表示する
if ($Help) {
  @"
使い方: install.ps1 [オプション]

SabaLang 単体バイナリ（saba.exe）を GitHub Releases から取得し、
SHA256SUMS を検証してインストールします。

オプション:
  -Runtime <go|rust>         導入する実行系（既定: go / 環境変数 SABA_RUNTIME）
  -Version <vX.Y.Z|latest>   導入する版（既定: latest / 環境変数 SABA_VERSION）
  -InstallDir <dir>          配置先ディレクトリ（既定: %LOCALAPPDATA%\Programs\SabaLang\bin）
  -NoModifyPath              ユーザー PATH を変更しない（環境変数 SABA_NO_MODIFY_PATH=1 でも可）
  -DryRun                    ダウンロード・配置せず実行予定だけ表示する
  -Help                      このヘルプを表示する

例:
  irm https://raw.githubusercontent.com/sabalang/sabalang/main/install.ps1 | iex
  `$env:SABA_RUNTIME = "rust"; irm https://raw.githubusercontent.com/sabalang/sabalang/main/install.ps1 | iex
"@
  exit 0
}

if (-not $NoModifyPath -and $env:SABA_NO_MODIFY_PATH -eq "1") {
  $NoModifyPath = $true
}

# 💡 PowerShell 5.1 向けに TLS 1.2 を有効化する
try {
  [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
} catch {
  # 💡 既にTLS 1.2以上のみ許可された環境では変更不要
}

# 💡 ベースURLの安全確認（通常は HTTPS 必須）
$Repo = "sabalang/sabalang"
$BaseUrl = if ($env:SABA_RELEASE_BASE_URL) { $env:SABA_RELEASE_BASE_URL.TrimEnd("/") } else { "https://github.com/$Repo/releases" }
$AllowHttp = ($env:SABA_ALLOW_INSECURE_HTTP -eq "1")
if ($BaseUrl.StartsWith("https://")) {
  # OK
} elseif ($AllowHttp -and ($BaseUrl -match "^http://(127\.0\.0\.1|localhost|\[::1\])(:[0-9]+)?(/|$)")) {
  # 💡 ローカル検証用のみ許可
} else {
  throw "エラー: SABA_RELEASE_BASE_URL には HTTPS URL を指定してください。"
}

# 💡 版番号の正規化と妥当性確認
if ($Version -ne "latest") {
  if (-not $Version.StartsWith("v")) {
    $Version = "v$Version"
  }
  if ($Version -notmatch "^v[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.]+)?$") {
    throw "エラー: 版番号の形式が不正です: $Version（例: v0.1.0 または latest）"
  }
}

# 💡 アーキテクチャ確認
$Arch = $env:PROCESSOR_ARCHITECTURE
if ($env:PROCESSOR_ARCHITEW6432) {
  $Arch = $env:PROCESSOR_ARCHITEW6432
}
if ($Arch -notin @("AMD64", "x64")) {
  throw "エラー: このCPU（$Arch）向けの Windows 単体バイナリはありません。pipx install `"sabalang[discord]`" を使ってください。"
}

$Asset = if ($Runtime -eq "rust") { "saba-rust-windows-amd64.exe" } else { "saba-windows-amd64.exe" }
$ReleasePrefix = if ($Version -eq "latest") { "$BaseUrl/latest/download" } else { "$BaseUrl/download/$Version" }
$AssetUrl = "$ReleasePrefix/$Asset"
$SumsUrl = "$ReleasePrefix/SHA256SUMS"
$Dest = Join-Path $InstallDir "saba.exe"

if ($DryRun) {
  Write-Host "dry-run: ダウンロードや配置は行いません。"
  Write-Host "  実行系: $Runtime"
  Write-Host "  対象版: $Version"
  Write-Host "  アセット: $Asset"
  Write-Host "  取得元: $AssetUrl"
  Write-Host "  検証ファイル: $SumsUrl"
  Write-Host "  配置先: $Dest"
  exit 0
}

$TempDir = Join-Path ([IO.Path]::GetTempPath()) ("saba-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

try {
  $SumsFile = Join-Path $TempDir "SHA256SUMS"
  $BinFile = Join-Path $TempDir $Asset

  Write-Host "SabaLang（${Runtime}版 / $Version）を取得しています..."
  Invoke-WebRequest -Uri $SumsUrl -OutFile $SumsFile -UseBasicParsing

  # 💡 対象アセット名と完全一致する行だけを抽出する
  $ExpectedHash = $null
  foreach ($Line in Get-Content -Path $SumsFile -Encoding UTF8) {
    $Trimmed = $Line.Trim()
    if (-not $Trimmed) { continue }
    $Parts = $Trimmed -split "\s+", 2
    if ($Parts.Count -lt 2) { continue }
    $Name = $Parts[1].TrimStart("*")
    if ($Name -eq $Asset) {
      $ExpectedHash = $Parts[0].ToLowerInvariant()
      break
    }
  }
  if (-not $ExpectedHash -or $ExpectedHash -notmatch "^[0-9a-f]{64}$") {
    throw "エラー: SHA256SUMS に有効な $Asset のハッシュがありません。"
  }

  Invoke-WebRequest -Uri $AssetUrl -OutFile $BinFile -UseBasicParsing
  $ActualHash = (Get-FileHash -Path $BinFile -Algorithm SHA256).Hash.ToLowerInvariant()
  if ($ActualHash -ne $ExpectedHash) {
    throw "エラー: SHA-256 が一致しません（期待: $ExpectedHash / 実際: $ActualHash）。配置を中止しました。"
  }
  Write-Host "SHA-256 検証OK: $Asset"

  if (-not (Test-Path -Path $InstallDir)) {
    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
  }

  $StageFile = Join-Path $InstallDir ".saba.install.$PID.exe"
  $OldFile = "$Dest.old"
  Copy-Item -Path $BinFile -Destination $StageFile -Force

  # 💡 Windowsでは実行中バイナリを直接上書きできないため .old 退避を使う
  if (Test-Path -Path $OldFile) {
    try { Remove-Item -Path $OldFile -Force } catch { }
  }
  if (Test-Path -Path $Dest) {
    try {
      Move-Item -Path $StageFile -Destination $Dest -Force
    } catch {
      Move-Item -Path $Dest -Destination $OldFile -Force
      try {
        Move-Item -Path $StageFile -Destination $Dest -Force
      } catch {
        Move-Item -Path $OldFile -Destination $Dest -Force
        throw
      }
      Write-Host "旧バイナリを $OldFile へ退避しました（不要になったら削除できます）。"
    }
  } else {
    Move-Item -Path $StageFile -Destination $Dest -Force
  }

  Write-Host "配置しました: $Dest"

  try {
    $VersionOut = & $Dest --version 2>&1
    Write-Host "動作確認: $VersionOut"
  } catch {
    Write-Warning "導入後の --version 確認に失敗しました: $($_.Exception.Message)"
  }

  # 💡 ユーザー環境変数 PATH への追記（重複なし）
  $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
  $Entries = @()
  if ($UserPath) {
    $Entries = $UserPath -split ";" | Where-Object { $_ -ne "" }
  }
  $NormInstall = $InstallDir.TrimEnd("\")
  $ExistsInUserPath = $false
  foreach ($Entry in $Entries) {
    if ($Entry.TrimEnd("\") -ieq $NormInstall) {
      $ExistsInUserPath = $true
      break
    }
  }

  if (-not $ExistsInUserPath) {
    if ($NoModifyPath) {
      Write-Host ""
      Write-Host "ユーザー PATH に $InstallDir が含まれていません。"
      Write-Host "次のディレクトリをユーザー環境変数 PATH へ追加してください: $InstallDir"
    } else {
      $NewUserPath = if ($UserPath) { "$UserPath;$InstallDir" } else { $InstallDir }
      [Environment]::SetEnvironmentVariable("Path", $NewUserPath, "User")
      Write-Host ""
      Write-Host "ユーザー PATH に $InstallDir を追加しました（新しいターミナルで有効になります）。"
    }
  }

  if (-not (($env:Path -split ";") | Where-Object { $_.TrimEnd("\") -ieq $NormInstall })) {
    $env:Path = "$InstallDir;$env:Path"
  }

  Write-Host ""
  Write-Host "今後の更新確認は次を実行してください:"
  Write-Host "  saba self-update --check"
} finally {
  if (Test-Path -Path $TempDir) {
    Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
  }
}
