// 📌 単体バイナリの自己更新（saba self-update）
// 💡 自動でのサイレント上書きはせず、明示実行時だけ差し替える
// 💡 SHA256SUMSで検証し、Unixは原子的rename・Windowsは.old退避を行う

const SU_DEFAULT_API_BASE: &str =
    "https://api.github.com/repos/sabalang/sabalang/releases";
const SU_DEFAULT_DOWNLOAD_BASE: &str =
    "https://github.com/sabalang/sabalang/releases/download";
const SU_MAX_API_BYTES: usize = 2 * 1024 * 1024;
const SU_MAX_SUMS_BYTES: usize = 1024 * 1024;
const SU_MAX_BINARY_BYTES: usize = 200 * 1024 * 1024;

// 💡 SemVer の解析結果
#[derive(Debug, Clone, PartialEq, Eq)]
struct SuSemVer {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<String>,
}

impl SuSemVer {
    fn as_text(&self) -> String {
        let base = format!("{}.{}.{}", self.major, self.minor, self.patch);
        if self.pre.is_empty() {
            base
        } else {
            format!("{}-{}", base, self.pre.join("."))
        }
    }
}

// 💡 版番号を解析・検証する
fn su_parse_version(raw: &str) -> Result<SuSemVer, String> {
    let trimmed = raw.trim();
    let body = trimmed.strip_prefix('v').unwrap_or(trimmed);
    let body = body.split('+').next().unwrap_or(body);
    let (core, pre_opt) = match body.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (body, None),
    };
    let mut parts = core.split('.');
    let major_s = parts
        .next()
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
    let minor_s = parts
        .next()
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
    let patch_s = parts
        .next()
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
    if parts.next().is_some() {
        return Err(format!(
            "版番号の形式が不正です: {}（例: v0.1.0）",
            raw
        ));
    }
    let (major, minor, patch) = match (major_s, minor_s, patch_s) {
        (Some(a), Some(b), Some(c)) => (
            a.parse::<u64>()
                .map_err(|_| format!("版番号が範囲外です: {}", raw))?,
            b.parse::<u64>()
                .map_err(|_| format!("版番号が範囲外です: {}", raw))?,
            c.parse::<u64>()
                .map_err(|_| format!("版番号が範囲外です: {}", raw))?,
        ),
        _ => {
            return Err(format!(
                "版番号の形式が不正です: {}（例: v0.1.0）",
                raw
            ));
        }
    };
    let pre = match pre_opt {
        Some(p) => {
            if p.is_empty()
                || !p
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
            {
                return Err(format!(
                    "版番号の形式が不正です: {}（例: v0.1.0）",
                    raw
                ));
            }
            let items: Vec<String> =
                p.split('.').map(|s| s.to_string()).collect();
            if items.iter().any(|s| s.is_empty()) {
                return Err(format!(
                    "版番号の形式が不正です: {}（例: v0.1.0）",
                    raw
                ));
            }
            items
        }
        None => Vec::new(),
    };
    Ok(SuSemVer {
        major,
        minor,
        patch,
        pre,
    })
}

// 💡 SemVer の大小比較（a < b なら Less）
fn su_compare_versions(
    left: &str,
    right: &str,
) -> Result<std::cmp::Ordering, String> {
    let a = su_parse_version(left)?;
    let b = su_parse_version(right)?;
    let ord = (a.major, a.minor, a.patch).cmp(&(b.major, b.minor, b.patch));
    if ord != std::cmp::Ordering::Equal {
        return Ok(ord);
    }
    match (a.pre.is_empty(), b.pre.is_empty()) {
        (true, true) => Ok(std::cmp::Ordering::Equal),
        (true, false) => Ok(std::cmp::Ordering::Greater),
        (false, true) => Ok(std::cmp::Ordering::Less),
        (false, false) => {
            for (pa, pb) in a.pre.iter().zip(b.pre.iter()) {
                if pa == pb {
                    continue;
                }
                let na = pa.parse::<u64>();
                let nb = pb.parse::<u64>();
                return Ok(match (na, nb) {
                    (Ok(x), Ok(y)) => x.cmp(&y),
                    (Ok(_), Err(_)) => std::cmp::Ordering::Less,
                    (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
                    (Err(_), Err(_)) => pa.cmp(pb),
                });
            }
            Ok(a.pre.len().cmp(&b.pre.len()))
        }
    }
}

// 💡 OS/ARCHと実行系から配布アセット名を返す
fn su_asset_name(
    os: &str,
    arch: &str,
    kind: &str,
) -> Result<String, String> {
    if kind != "go" && kind != "rust" {
        return Err("--runtime は go または rust を指定してください。".into());
    }
    let (os_name, arch_name, ext) = match (os, arch) {
        ("linux", "x86_64") | ("linux", "amd64") => ("linux", "amd64", ""),
        ("linux", "aarch64") | ("linux", "arm64") => ("linux", "arm64", ""),
        ("macos", "aarch64") | ("macos", "arm64") => ("darwin", "arm64", ""),
        ("windows", "x86_64") | ("windows", "amd64") => {
            ("windows", "amd64", ".exe")
        }
        _ => {
            return Err(format!(
                "この環境（{}/{}）向けの配布バイナリはありません。pipx install \"sabalang[discord]\" を使ってください。",
                os, arch
            ));
        }
    };
    let prefix = if kind == "rust" { "saba-rust-" } else { "saba-" };
    Ok(format!("{}{}-{}{}", prefix, os_name, arch_name, ext))
}

// 💡 URL のホスト部分を小文字で取り出す
fn su_url_host(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host_port = authority.rsplit('@').next()?;
    if let Some(after_open) = host_port.strip_prefix('[') {
        let host = after_open.split(']').next()?;
        return Some(host.to_ascii_lowercase());
    }
    let host = host_port.split(':').next()?;
    if host.is_empty() {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

// 💡 更新用URLのスキーム安全確認（通常は HTTPS 必須）
fn su_validate_url(url: &str, env_name: &str) -> Result<String, String> {
    let cleaned = url.trim().trim_end_matches('/');
    let host = su_url_host(cleaned)
        .ok_or_else(|| format!("{} のURLが不正です。", env_name))?;
    let allow_http = env::var("SABA_UPDATE_ALLOW_HTTP").as_deref() == Ok("1");
    let is_loopback =
        host == "127.0.0.1" || host == "localhost" || host == "::1";
    if cleaned.starts_with("https://")
        || (cleaned.starts_with("http://") && allow_http && is_loopback)
    {
        Ok(cleaned.to_string())
    } else {
        Err(format!("{} には HTTPS URL を指定してください。", env_name))
    }
}

// 💡 上限付きで URL の内容を取得する（手動リダイレクトでスキーム検査）
fn su_http_get(
    target_url: &str,
    accept: &str,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    // 💡 ureq の rustls-no-provider 構成で ring を使う
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(60)))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let mut current = su_validate_url(target_url, "更新URL")?;
    let ua = format!("sabalang/{} self-update", SABA_VERSION);

    for _ in 0..=5 {
        let mut response = agent
            .get(&current)
            .header("User-Agent", &ua)
            .header("Accept", accept)
            .call()
            .map_err(|e| format!("取得先へ接続できませんでした: {}", e))?;
        let status = response.status().as_u16();
        if matches!(status, 301 | 302 | 303 | 307 | 308) {
            let loc = response
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| {
                    "リダイレクト先ヘッダがありません。".to_string()
                })?;
            current = su_validate_url(loc, "リダイレクト先URL")?;
            continue;
        }
        if status == 403 || status == 429 {
            return Err(
                "取得先の回数制限に達しました。少し時間を置いてから再実行してください。"
                    .into(),
            );
        }
        if status == 404 {
            return Err(format!(
                "対象ファイルまたはリリースが見つかりませんでした: {}",
                current
            ));
        }
        if !(200..300).contains(&status) {
            return Err(format!("取得に失敗しました（HTTP {}）。", status));
        }
        let body = response
            .body_mut()
            .with_config()
            .limit((max_bytes + 1) as u64)
            .read_to_vec()
            .map_err(|e| format!("応答の読み込みに失敗しました: {}", e))?;
        if body.len() > max_bytes {
            return Err(format!(
                "取得ファイルのサイズが上限（{} バイト）を超えています。",
                max_bytes
            ));
        }
        return Ok(body);
    }
    Err("リダイレクト回数が上限を超えました。".into())
}

// 💡 SHA256SUMS からアセット名と完全一致するハッシュを取り出す
fn su_lookup_sha256(sums_text: &str, asset: &str) -> Result<String, String> {
    for raw_line in sums_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let mut fields = line.split_whitespace();
        let hash = match fields.next() {
            Some(h) => h.to_ascii_lowercase(),
            None => continue,
        };
        let name = match fields.next() {
            Some(n) => n.strip_prefix('*').unwrap_or(n),
            None => continue,
        };
        if name != asset {
            continue;
        }
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!(
                "SHA256SUMS のハッシュ形式が不正です: {}",
                asset
            ));
        }
        return Ok(hash);
    }
    Err(format!("SHA256SUMS に {} の記載がありません。", asset))
}

// 💡 SHA-256 ダイジェストを小文字hexで返す
fn su_sha256_hex(data: &[u8]) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, data);
    let mut out = String::with_capacity(digest.as_ref().len() * 2);
    for byte in digest.as_ref() {
        out.push_str(&format!("{:02x}", byte));
    }
    out
}

// 💡 バイナリ差し替え（Unix: 原子的rename、Windows: .old退避＋ロールバック）
fn su_replace_binary(
    dest_path: &Path,
    stage_path: &Path,
    is_windows: bool,
) -> Result<Option<PathBuf>, String> {
    if is_windows {
        let old_path = PathBuf::from(format!("{}.old", dest_path.display()));
        let _ = fs::remove_file(&old_path);
        if dest_path.exists() {
            fs::rename(dest_path, &old_path).map_err(|e| {
                format!(
                    "旧バイナリの退避に失敗しました（{}）: {}",
                    old_path.display(),
                    e
                )
            })?;
            if let Err(e) = fs::rename(stage_path, dest_path) {
                let _ = fs::rename(&old_path, dest_path);
                return Err(format!(
                    "新バイナリの配置に失敗しました（旧バイナリへ復元済み）: {}",
                    e
                ));
            }
            return Ok(Some(old_path));
        }
        fs::rename(stage_path, dest_path)
            .map_err(|e| format!("新バイナリの配置に失敗しました: {}", e))?;
        return Ok(None);
    }
    fs::rename(stage_path, dest_path)
        .map_err(|e| format!("新バイナリの配置に失敗しました: {}", e))?;
    Ok(None)
}

// 💡 引数解析
struct SuArgs {
    check_only: bool,
    target_version: Option<String>,
    runtime_kind: String,
    show_help: bool,
}

fn su_parse_args(args: &[String]) -> Result<SuArgs, String> {
    let mut parsed = SuArgs {
        check_only: false,
        target_version: None,
        runtime_kind: "rust".to_string(),
        show_help: false,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--check" {
            parsed.check_only = true;
        } else if arg == "--version" && i + 1 < args.len() {
            parsed.target_version = Some(args[i + 1].clone());
            i += 1;
        } else if let Some(val) = arg.strip_prefix("--version=") {
            parsed.target_version = Some(val.to_string());
        } else if arg == "--runtime" && i + 1 < args.len() {
            parsed.runtime_kind = args[i + 1].clone();
            i += 1;
        } else if let Some(val) = arg.strip_prefix("--runtime=") {
            parsed.runtime_kind = val.to_string();
        } else if arg == "--help" || arg == "-h" {
            parsed.show_help = true;
            return Ok(parsed);
        } else {
            return Err(format!("知らない引数です: {}", arg));
        }
        i += 1;
    }
    if parsed.runtime_kind != "go" && parsed.runtime_kind != "rust" {
        return Err("--runtime は go または rust を指定してください。".into());
    }
    if let Some(ref v) = parsed.target_version {
        su_parse_version(v)?;
    }
    Ok(parsed)
}

// 📌 self-update サブコマンドの入口
fn cli_self_update(args: &[String]) -> i32 {
    let opts = match su_parse_args(args) {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("エラー: {}", msg);
            eprintln!(
                "使い方: saba self-update [--check] [--version <vX.Y.Z>] [--runtime go|rust]"
            );
            return 2;
        }
    };
    if opts.show_help {
        println!(
            "使い方: saba self-update [--check] [--version <vX.Y.Z>] [--runtime go|rust]"
        );
        println!();
        println!(
            "GitHub Releases の SHA256SUMS を検証して単体バイナリを更新します。"
        );
        println!("自動でのサイレント上書きは行いません。");
        return 0;
    }

    let asset = match su_asset_name(
        env::consts::OS,
        env::consts::ARCH,
        &opts.runtime_kind,
    ) {
        Ok(name) => name,
        Err(msg) => {
            eprintln!("エラー: {}", msg);
            return 1;
        }
    };

    let api_raw = env::var("SABA_UPDATE_API_URL")
        .unwrap_or_else(|_| SU_DEFAULT_API_BASE.to_string());
    let api_base = match su_validate_url(&api_raw, "SABA_UPDATE_API_URL") {
        Ok(u) => u,
        Err(msg) => {
            eprintln!("エラー: {}", msg);
            return 1;
        }
    };
    let dl_raw = env::var("SABA_UPDATE_DOWNLOAD_URL")
        .unwrap_or_else(|_| SU_DEFAULT_DOWNLOAD_BASE.to_string());
    let dl_base =
        match su_validate_url(&dl_raw, "SABA_UPDATE_DOWNLOAD_URL") {
            Ok(u) => u,
            Err(msg) => {
                eprintln!("エラー: {}", msg);
                return 1;
            }
        };

    let endpoint = match opts.target_version {
        Some(ref v) => match su_parse_version(v) {
            Ok(sv) => format!("{}/tags/v{}", api_base, sv.as_text()),
            Err(msg) => {
                eprintln!("エラー: {}", msg);
                return 1;
            }
        },
        None => format!("{}/latest", api_base),
    };
    let release_raw = match su_http_get(
        &endpoint,
        "application/vnd.github+json",
        SU_MAX_API_BYTES,
    ) {
        Ok(b) => b,
        Err(msg) => {
            eprintln!("エラー: {}", msg);
            return 1;
        }
    };
    let release_json: serde_json::Value =
        match serde_json::from_slice(&release_raw) {
            Ok(v) => v,
            Err(_) => {
                eprintln!("エラー: リリース情報のJSONを解釈できませんでした。");
                return 1;
            }
        };
    let tag_raw = match release_json.get("tag_name").and_then(|v| v.as_str()) {
        Some(t) if !t.trim().is_empty() => t.trim(),
        _ => {
            eprintln!("エラー: リリース情報に tag_name がありません。");
            return 1;
        }
    };
    let html_url = release_json
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let parsed_target = match su_parse_version(tag_raw) {
        Ok(v) => v,
        Err(msg) => {
            eprintln!("エラー: {}", msg);
            return 1;
        }
    };
    let target_tag = format!("v{}", parsed_target.as_text());
    let order = match su_compare_versions(SABA_VERSION, &target_tag) {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("エラー: {}", msg);
            return 1;
        }
    };

    println!("現在の版: v{}（Rust単体バイナリ）", SABA_VERSION);
    println!(
        "対象の版: {}（実行系: {} / アセット: {}）",
        target_tag, opts.runtime_kind, asset
    );
    if !html_url.is_empty() {
        println!("リリース: {}", html_url);
    }

    let switching_runtime = opts.runtime_kind != "rust";
    if order == std::cmp::Ordering::Equal && !switching_runtime {
        println!("最新です。更新の必要はありません。");
        return 0;
    }
    if order == std::cmp::Ordering::Greater
        && opts.target_version.is_none()
        && !switching_runtime
    {
        println!(
            "現在の版はリリース版より新しい状態です。更新の必要はありません。"
        );
        return 0;
    }
    if opts.check_only {
        if switching_runtime {
            println!(
                "{}版 {} へ切り替えるには次を実行してください:",
                opts.runtime_kind, target_tag
            );
            println!(
                "  saba self-update --runtime {} --version {}",
                opts.runtime_kind, target_tag
            );
        } else if order == std::cmp::Ordering::Less {
            println!(
                "新しい版（{}）があります。更新するには次を実行してください:",
                target_tag
            );
            println!("  saba self-update");
        } else {
            println!(
                "指定した版（{}）へ変更するには次を実行してください:",
                target_tag
            );
            println!("  saba self-update --version {}", target_tag);
        }
        return 0;
    }

    let exe_path = match env::current_exe().and_then(|p| {
        fs::canonicalize(&p).or(Ok(p))
    }) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("エラー: 実行ファイルの場所を取得できませんでした: {}", e);
            return 1;
        }
    };
    let exe_dir = match exe_path.parent() {
        Some(p) => p,
        None => {
            eprintln!("エラー: 実行ファイルの親フォルダを取得できませんでした。");
            return 1;
        }
    };

    let prefix = format!("{}/{}", dl_base, target_tag);
    let sums_bytes = match su_http_get(
        &format!("{}/SHA256SUMS", prefix),
        "text/plain",
        SU_MAX_SUMS_BYTES,
    ) {
        Ok(b) => b,
        Err(msg) => {
            eprintln!("エラー: {}", msg);
            return 1;
        }
    };
    let sums_text = match std::str::from_utf8(&sums_bytes) {
        Ok(t) => t,
        Err(_) => {
            eprintln!("エラー: SHA256SUMS をUTF-8として読めませんでした。");
            return 1;
        }
    };
    let expected_hash = match su_lookup_sha256(sums_text, &asset) {
        Ok(h) => h,
        Err(msg) => {
            eprintln!("エラー: {}", msg);
            return 1;
        }
    };

    println!("ダウンロード中: {}", asset);
    let binary_bytes = match su_http_get(
        &format!("{}/{}", prefix, asset),
        "application/octet-stream",
        SU_MAX_BINARY_BYTES,
    ) {
        Ok(b) => b,
        Err(msg) => {
            eprintln!("エラー: {}", msg);
            return 1;
        }
    };
    let actual_hash = su_sha256_hex(&binary_bytes);
    if actual_hash != expected_hash {
        eprintln!(
            "エラー: SHA-256 が一致しません（期待: {} / 実際: {}）。更新を中止しました。",
            expected_hash, actual_hash
        );
        return 1;
    }
    println!("SHA-256 検証OK: {}", asset);

    let stage_path = exe_dir.join(format!(".saba-update-{}", process::id()));
    if let Err(e) = fs::write(&stage_path, &binary_bytes) {
        eprintln!(
            "エラー: 更新先フォルダへ書き込めません（{}）。権限を確認するか、install.sh / install.ps1 で導入し直してください: {}",
            exe_dir.display(),
            e
        );
        return 1;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Err(e) =
            fs::set_permissions(&stage_path, fs::Permissions::from_mode(0o755))
        {
            let _ = fs::remove_file(&stage_path);
            eprintln!("エラー: 実行権限の付与に失敗しました: {}", e);
            return 1;
        }
    }

    match su_replace_binary(&exe_path, &stage_path, cfg!(windows)) {
        Ok(backup_opt) => {
            println!(
                "更新しました: {}（{} / {}版）",
                exe_path.display(),
                target_tag,
                opts.runtime_kind
            );
            if let Some(backup) = backup_opt {
                println!(
                    "旧バイナリを {} へ退避しました（不要になったら削除できます）。",
                    backup.display()
                );
            }
            println!(
                "再接続の前に saba check bot.saba と saba test . を通してください。"
            );
            0
        }
        Err(msg) => {
            let _ = fs::remove_file(&stage_path);
            eprintln!("エラー: {}", msg);
            1
        }
    }
}

#[cfg(test)]
mod self_update_tests {
    use super::*;

    // 🧪 SemVer 解析と大小比較
    #[test]
    fn version_compare_works() {
        assert_eq!(
            su_compare_versions("0.39.4", "v0.39.4").unwrap(),
            std::cmp::Ordering::Equal
        );
        assert_eq!(
            su_compare_versions("0.39.4", "v0.40.0").unwrap(),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            su_compare_versions("1.0.0", "v0.99.9").unwrap(),
            std::cmp::Ordering::Greater
        );
        assert_eq!(
            su_compare_versions("1.0.0-alpha.1", "1.0.0-alpha.2").unwrap(),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            su_compare_versions("1.0.0-alpha.1", "1.0.0").unwrap(),
            std::cmp::Ordering::Less
        );
        assert!(su_parse_version("invalid").is_err());
    }

    // 🧪 アセット名判定
    #[test]
    fn asset_name_works() {
        assert_eq!(
            su_asset_name("linux", "x86_64", "rust").unwrap(),
            "saba-rust-linux-amd64"
        );
        assert_eq!(
            su_asset_name("windows", "x86_64", "go").unwrap(),
            "saba-windows-amd64.exe"
        );
        assert!(su_asset_name("macos", "x86_64", "rust").is_err());
    }

    // 🧪 SHA256SUMS の完全一致パースと計算
    #[test]
    fn sha256_lookup_and_digest_work() {
        let digest = su_sha256_hex(b"hello");
        assert_eq!(
            digest,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        let other = "b".repeat(64);
        let sums = format!(
            "{}  saba-rust-linux-amd64.bak\n{} *saba-rust-linux-amd64\n",
            other, digest
        );
        assert_eq!(
            su_lookup_sha256(&sums, "saba-rust-linux-amd64").unwrap(),
            digest
        );
        assert!(su_lookup_sha256(&sums, "saba-rust-darwin-arm64").is_err());
    }

    // 🧪 Unix差し替えとWindows .old退避
    #[test]
    fn replace_binary_works() {
        let base = env::temp_dir()
            .join(format!("saba-su-test-{}", process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let dest = base.join("saba");
        let stage = base.join("stage");
        fs::write(&dest, b"old").unwrap();
        fs::write(&stage, b"new").unwrap();
        let backup = su_replace_binary(&dest, &stage, false).unwrap();
        assert!(backup.is_none());
        assert_eq!(fs::read(&dest).unwrap(), b"new");

        let win_dest = base.join("saba.exe");
        let win_stage = base.join("stage.exe");
        fs::write(&win_dest, b"win-old").unwrap();
        fs::write(&win_stage, b"win-new").unwrap();
        let win_backup =
            su_replace_binary(&win_dest, &win_stage, true).unwrap();
        let win_backup = win_backup.unwrap();
        assert_eq!(fs::read(&win_dest).unwrap(), b"win-new");
        assert_eq!(fs::read(&win_backup).unwrap(), b"win-old");

        let _ = fs::remove_dir_all(&base);
    }
}
