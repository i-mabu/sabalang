// 📌 Discord音声接続（Rust単体バイナリ版サイドカー）
// 💡 本体Gateway（op4 Voice State Update）と音声Gateway
// 💡 （v8、Identify / Ready / Select Protocol / Session
// 💡 Description / Heartbeat / Speaking / DAVE op 21〜31）、
// 💡 UDP IP discovery、RTP＋転送暗号化
// 💡 （aead_aes256_gcm_rtpsize 優先、
// 💡 aead_xchacha20_poly1305_rtpsize 必須対応）を実装し、
// 💡 DAVEコア（dave/、MLS・フレーム暗号化・セッション状態
// 💡 機械）と配線する。Go単体版 cli_sidecar_voice.go の
// 💡 転送層を土台に、DAVE必須の通話へも参加できるようにした
// 💡 もの。XChaCha20-Poly1305は依存を増やさず自前実装し、
// 💡 公式テストベクタで単体テストする。
// 💡 実Discordとの相互運用は未確認（モックGateway/UDPで検証）

// 💡 音声Gatewayの版（公式推奨は8）
const VOICE_GATEWAY_VERSION: u64 = 8;
// 💡 転送暗号化モード（廃止済みxsalsa系は選ばない）
const VOICE_MODE_AES256_GCM: &str = "aead_aes256_gcm_rtpsize";
const VOICE_MODE_XCHACHA: &str = "aead_xchacha20_poly1305_rtpsize";
// 💡 Opusフレーム長（20ms・48kHz）と無音フレーム
const VOICE_FRAME_SAMPLES: u32 = 960;
const VOICE_FRAME_MILLIS: u64 = 20;
const VOICE_SILENCE_FRAME: [u8; 3] = [0xf8, 0xff, 0xfe];
// 💡 再生キューの上限（Python版・Go版と同じ）
const VOICE_QUEUE_LIMIT: usize = 20;

// 💡 参加待ちの上限（VOICE_STATE/SERVER_UPDATEと音声接続）
fn voice_join_timeout() -> Duration {
    Duration::from_secs(30)
}

// 💡 参加失敗の共通文面（Python版の案内へ寄せる）
fn voice_connect_failed_error() -> String {
    "ボイスチャンネルへ参加できませんでした。\
     Botの接続権限と、チャンネルの定員を確認してください。"
        .to_string()
}

// 💡 Gateway未接続の案内（503）
fn sidecar_gateway_unavailable_error() -> String {
    "単体バイナリ版の音声サイドカーがDiscordのGatewayへ\
     接続できていません。少し待ってから再試行してください。"
        .to_string()
}

// 💡 音声Gatewayの接続先URLを作る（endpointはホスト名のみ）
// 🔐 Discordのホスト以外は受け付けない（テスト用の
// 🔐 ループバック許可は allow_loopback）
fn voice_gateway_url(
    endpoint: &str,
    allow_loopback: bool,
) -> Result<String, String> {
    let host = endpoint
        .trim()
        .strip_prefix("wss://")
        .unwrap_or_else(|| {
            endpoint.trim().strip_prefix("ws://").unwrap_or(endpoint.trim())
        })
        .trim_end_matches('/');
    if host.is_empty()
        || host.contains(['/', '?', '#', '@'])
    {
        return Err(
            "音声サーバーの接続先が正しくありません。".to_string()
        );
    }
    let hostname = match host.rsplit_once(':') {
        Some((name, port))
            if !port.is_empty()
                && port.chars().all(|ch| ch.is_ascii_digit()) =>
        {
            name
        }
        _ => host,
    };
    let lower = hostname.to_ascii_lowercase();
    let is_discord = lower == "discord.gg"
        || lower.ends_with(".discord.gg")
        || lower == "discord.com"
        || lower.ends_with(".discord.com")
        || lower == "discord.media"
        || lower.ends_with(".discord.media");
    if is_discord {
        return Ok(format!(
            "wss://{}/?v={}",
            host, VOICE_GATEWAY_VERSION
        ));
    }
    if allow_loopback
        && matches!(lower.as_str(), "127.0.0.1" | "localhost" | "::1")
    {
        return Ok(format!(
            "ws://{}/?v={}",
            host, VOICE_GATEWAY_VERSION
        ));
    }
    Err(format!(
        "音声サーバーの接続先がDiscordではないため止めました: {}",
        hostname
    ))
}

// 💡 転送暗号化モードを選ぶ（AES256-GCM優先、XChaCha必須）
fn choose_voice_mode(modes: &[String]) -> Result<String, String> {
    if modes.iter().any(|mode| mode == VOICE_MODE_AES256_GCM) {
        return Ok(VOICE_MODE_AES256_GCM.to_string());
    }
    if modes.iter().any(|mode| mode == VOICE_MODE_XCHACHA) {
        return Ok(VOICE_MODE_XCHACHA.to_string());
    }
    Err(
        "音声サーバーの暗号化方式に対応していません。\
         実行系を更新するか、Python版の saba voice-sidecar \
         を起動してください。"
            .to_string(),
    )
}

// 📌 転送暗号化（モード別）
// 💡 nonceは32bitカウンタ。AES256-GCMは12バイトnonceの
// 💡 先頭4バイトへ、XChaCha20-Poly1305は24バイトnonceの
// 💡 先頭4バイトへ置く（discord.py / @discordjs/voice互換）
fn voice_transport_encrypt(
    mode: &str,
    key: &[u8],
    nonce: u32,
    header: &[u8],
    opus: &[u8],
) -> Result<Vec<u8>, String> {
    match mode {
        VOICE_MODE_AES256_GCM => {
            let mut full_nonce = [0u8; 12];
            full_nonce[..4].copy_from_slice(&nonce.to_be_bytes());
            aes256_gcm_seal(key, &full_nonce, header, opus)
        }
        VOICE_MODE_XCHACHA => {
            let mut full_nonce = [0u8; 24];
            full_nonce[..4].copy_from_slice(&nonce.to_be_bytes());
            xchacha20_poly1305_seal(key, &full_nonce, opus, header)
        }
        _ => Err(format!("unknown voice mode: {}", mode)),
    }
}

fn voice_transport_decrypt(
    mode: &str,
    key: &[u8],
    nonce: u32,
    header: &[u8],
    ciphertext: &[u8],
) -> Result<Vec<u8>, String> {
    match mode {
        VOICE_MODE_AES256_GCM => {
            let mut full_nonce = [0u8; 12];
            full_nonce[..4].copy_from_slice(&nonce.to_be_bytes());
            aes256_gcm_open(key, &full_nonce, header, ciphertext)
        }
        VOICE_MODE_XCHACHA => {
            let mut full_nonce = [0u8; 24];
            full_nonce[..4].copy_from_slice(&nonce.to_be_bytes());
            xchacha20_poly1305_open(
                key,
                &full_nonce,
                ciphertext,
                header,
            )
        }
        _ => Err(format!("unknown voice mode: {}", mode)),
    }
}

// 💡 AES-256-GCM暗号化（ring、タグ16バイトを末尾へ）
fn aes256_gcm_seal(
    key: &[u8],
    nonce: &[u8; 12],
    aad: &[u8],
    plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    use ring::aead::{
        Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM,
    };
    let unbound = UnboundKey::new(&AES_256_GCM, key)
        .map_err(|_| "音声の暗号鍵が不正です。".to_string())?;
    let key = LessSafeKey::new(unbound);
    let mut in_out = plaintext.to_vec();
    key.seal_in_place_append_tag(
        Nonce::assume_unique_for_key(*nonce),
        Aad::from(aad),
        &mut in_out,
    )
    .map_err(|_| "音声パケットを暗号化できませんでした。".to_string())?;
    Ok(in_out)
}

// 💡 AES-256-GCM復号
fn aes256_gcm_open(
    key: &[u8],
    nonce: &[u8; 12],
    aad: &[u8],
    ciphertext: &[u8],
) -> Result<Vec<u8>, String> {
    use ring::aead::{
        Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM,
    };
    let unbound = UnboundKey::new(&AES_256_GCM, key)
        .map_err(|_| "音声の暗号鍵が不正です。".to_string())?;
    let key = LessSafeKey::new(unbound);
    let mut in_out = ciphertext.to_vec();
    let plain = key
        .open_in_place(
            Nonce::assume_unique_for_key(*nonce),
            Aad::from(aad),
            &mut in_out,
        )
        .map_err(|_| {
            "音声パケットを復号できませんでした。".to_string()
        })?;
    Ok(plain.to_vec())
}

// 📌 XChaCha20-Poly1305（RFC 8439＋XChaChaドラフト）
// 💡 依存を増やさないため自前実装する。公式テストベクタ
// 💡 （XChaChaドラフトA.1等）で単体テストし、改変しないこと

// 💡 ChaCha20ブロック関数（64バイトのキーストリーム）
fn chacha20_block(key: &[u8], counter: u32, nonce: &[u8]) -> [u8; 64] {
    let constants = b"expand 32-byte k";
    let mut state = [0u32; 16];
    for i in 0..4 {
        state[i] = u32::from_le_bytes([
            constants[i * 4],
            constants[i * 4 + 1],
            constants[i * 4 + 2],
            constants[i * 4 + 3],
        ]);
    }
    for i in 0..8 {
        state[4 + i] = u32::from_le_bytes([
            key[i * 4],
            key[i * 4 + 1],
            key[i * 4 + 2],
            key[i * 4 + 3],
        ]);
    }
    state[12] = counter;
    for i in 0..3 {
        state[13 + i] = u32::from_le_bytes([
            nonce[i * 4],
            nonce[i * 4 + 1],
            nonce[i * 4 + 2],
            nonce[i * 4 + 3],
        ]);
    }
    let mut working = state;
    let quarter = |working: &mut [u32; 16],
                   a: usize,
                   b: usize,
                   c: usize,
                   d: usize| {
        working[a] = working[a].wrapping_add(working[b]);
        working[d] ^= working[a];
        working[d] = working[d].rotate_left(16);
        working[c] = working[c].wrapping_add(working[d]);
        working[b] ^= working[c];
        working[b] = working[b].rotate_left(12);
        working[a] = working[a].wrapping_add(working[b]);
        working[d] ^= working[a];
        working[d] = working[d].rotate_left(8);
        working[c] = working[c].wrapping_add(working[d]);
        working[b] ^= working[c];
        working[b] = working[b].rotate_left(7);
    };
    for _ in 0..10 {
        quarter(&mut working, 0, 4, 8, 12);
        quarter(&mut working, 1, 5, 9, 13);
        quarter(&mut working, 2, 6, 10, 14);
        quarter(&mut working, 3, 7, 11, 15);
        quarter(&mut working, 0, 5, 10, 15);
        quarter(&mut working, 1, 6, 11, 12);
        quarter(&mut working, 2, 7, 8, 13);
        quarter(&mut working, 3, 4, 9, 14);
    }
    let mut out = [0u8; 64];
    for i in 0..16 {
        let value = working[i].wrapping_add(state[i]);
        out[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    out
}

// 💡 ChaCha20暗号化・復号（同じ処理）
fn chacha20_xor(
    key: &[u8],
    mut counter: u32,
    nonce: &[u8],
    input: &[u8],
) -> Vec<u8> {
    let mut out = vec![0u8; input.len()];
    let mut offset = 0usize;
    while offset < input.len() {
        let block = chacha20_block(key, counter, nonce);
        counter = counter.wrapping_add(1);
        let end = (offset + 64).min(input.len());
        for i in offset..end {
            out[i] = input[i] ^ block[i - offset];
        }
        offset = end;
    }
    out
}

// 💡 HChaCha20（XChaChaのサブキー導出）
fn hchacha20(key: &[u8], nonce16: &[u8]) -> Vec<u8> {
    let constants = b"expand 32-byte k";
    let mut state = [0u32; 16];
    for i in 0..4 {
        state[i] = u32::from_le_bytes([
            constants[i * 4],
            constants[i * 4 + 1],
            constants[i * 4 + 2],
            constants[i * 4 + 3],
        ]);
    }
    for i in 0..8 {
        state[4 + i] = u32::from_le_bytes([
            key[i * 4],
            key[i * 4 + 1],
            key[i * 4 + 2],
            key[i * 4 + 3],
        ]);
    }
    for i in 0..4 {
        state[12 + i] = u32::from_le_bytes([
            nonce16[i * 4],
            nonce16[i * 4 + 1],
            nonce16[i * 4 + 2],
            nonce16[i * 4 + 3],
        ]);
    }
    let quarter = |state: &mut [u32; 16],
                   a: usize,
                   b: usize,
                   c: usize,
                   d: usize| {
        state[a] = state[a].wrapping_add(state[b]);
        state[d] ^= state[a];
        state[d] = state[d].rotate_left(16);
        state[c] = state[c].wrapping_add(state[d]);
        state[b] ^= state[c];
        state[b] = state[b].rotate_left(12);
        state[a] = state[a].wrapping_add(state[b]);
        state[d] ^= state[a];
        state[d] = state[d].rotate_left(8);
        state[c] = state[c].wrapping_add(state[d]);
        state[b] ^= state[c];
        state[b] = state[b].rotate_left(7);
    };
    for _ in 0..10 {
        quarter(&mut state, 0, 4, 8, 12);
        quarter(&mut state, 1, 5, 9, 13);
        quarter(&mut state, 2, 6, 10, 14);
        quarter(&mut state, 3, 7, 11, 15);
        quarter(&mut state, 0, 5, 10, 15);
        quarter(&mut state, 1, 6, 11, 12);
        quarter(&mut state, 2, 7, 8, 13);
        quarter(&mut state, 3, 4, 9, 14);
    }
    let mut out = vec![0u8; 32];
    for (i, index) in [0usize, 1, 2, 3, 12, 13, 14, 15]
        .iter()
        .enumerate()
    {
        out[i * 4..i * 4 + 4]
            .copy_from_slice(&state[*index].to_le_bytes());
    }
    out
}

// 💡 Poly1305 MAC（RFC 8439、26bitリムの素朴実装）
// 💡 入力は音声パケット程度の大きさに限る
fn poly1305_mac(message: &[u8], key: &[u8]) -> Vec<u8> {
    // 💡 r はクランプする
    let mut r_bytes = key[..16].to_vec();
    r_bytes[3] &= 15;
    r_bytes[7] &= 15;
    r_bytes[11] &= 15;
    r_bytes[15] &= 15;
    r_bytes[4] &= 252;
    r_bytes[8] &= 252;
    r_bytes[12] &= 252;
    // 💡 26bitリムへ分解する
    let load26 = |data: &[u8], offset: usize| -> u64 {
        let mut value = 0u64;
        for i in 0..8 {
            if offset + i < data.len() {
                value |= (data[offset + i] as u64) << (8 * i);
            }
        }
        value
    };
    let mut r = [0u64; 5];
    r[0] = load26(&r_bytes, 0) & ((1 << 26) - 1);
    r[1] = (load26(&r_bytes, 3) >> 2) & ((1 << 26) - 1);
    r[2] = (load26(&r_bytes, 6) >> 4) & ((1 << 26) - 1);
    r[3] = (load26(&r_bytes, 9) >> 6) & ((1 << 26) - 1);
    r[4] = (load26(&r_bytes, 12) >> 8) & ((1 << 26) - 1);
    let mut s = [0u64; 5];
    for i in 1..5 {
        s[i] = r[i] * 5;
    }
    let mut h = [0u64; 5];
    let mut offset = 0usize;
    while offset < message.len() {
        let end = (offset + 16).min(message.len());
        let mut block = vec![0u8; 17];
        block[..end - offset]
            .copy_from_slice(&message[offset..end]);
        block[end - offset] = 1;
        h[0] += load26(&block, 0) & ((1 << 26) - 1);
        h[1] += (load26(&block, 3) >> 2) & ((1 << 26) - 1);
        h[2] += (load26(&block, 6) >> 4) & ((1 << 26) - 1);
        h[3] += (load26(&block, 9) >> 6) & ((1 << 26) - 1);
        h[4] += (load26(&block, 12) >> 8) & ((1 << 26) - 1);
        // 💡 h = h * r mod (2^130 - 5)
        let mut d = [0u64; 5];
        d[0] = h[0] * r[0]
            + h[1] * s[4]
            + h[2] * s[3]
            + h[3] * s[2]
            + h[4] * s[1];
        d[1] = h[0] * r[1]
            + h[1] * r[0]
            + h[2] * s[4]
            + h[3] * s[3]
            + h[4] * s[2];
        d[2] = h[0] * r[2]
            + h[1] * r[1]
            + h[2] * r[0]
            + h[3] * s[4]
            + h[4] * s[3];
        d[3] = h[0] * r[3]
            + h[1] * r[2]
            + h[2] * r[1]
            + h[3] * r[0]
            + h[4] * s[4];
        d[4] = h[0] * r[4]
            + h[1] * r[3]
            + h[2] * r[2]
            + h[3] * r[1]
            + h[4] * r[0];
        // 💡 桁上がりを伝播する
        let mut carry = d[0] >> 26;
        h[0] = d[0] & ((1 << 26) - 1);
        d[1] += carry;
        carry = d[1] >> 26;
        h[1] = d[1] & ((1 << 26) - 1);
        d[2] += carry;
        carry = d[2] >> 26;
        h[2] = d[2] & ((1 << 26) - 1);
        d[3] += carry;
        carry = d[3] >> 26;
        h[3] = d[3] & ((1 << 26) - 1);
        d[4] += carry;
        carry = d[4] >> 26;
        h[4] = d[4] & ((1 << 26) - 1);
        h[0] += carry * 5;
        carry = h[0] >> 26;
        h[0] &= (1 << 26) - 1;
        h[1] += carry;
        offset = end;
    }
    // 💡 完全な桁上がり伝播
    for i in 0..4 {
        let carry = h[i] >> 26;
        h[i] &= (1 << 26) - 1;
        h[i + 1] += carry;
    }
    let mut carry = h[4] >> 26;
    h[4] &= (1 << 26) - 1;
    h[0] += carry * 5;
    carry = h[0] >> 26;
    h[0] &= (1 << 26) - 1;
    h[1] += carry;
    // 💡 h + -p を計算し、h >= p ならそちらを選ぶ
    let mut g = [0u64; 5];
    g[0] = h[0] + 5;
    carry = g[0] >> 26;
    g[0] &= (1 << 26) - 1;
    g[1] = h[1] + carry;
    carry = g[1] >> 26;
    g[1] &= (1 << 26) - 1;
    g[2] = h[2] + carry;
    carry = g[2] >> 26;
    g[2] &= (1 << 26) - 1;
    g[3] = h[3] + carry;
    carry = g[3] >> 26;
    g[3] &= (1 << 26) - 1;
    g[4] = (h[4] + carry).wrapping_sub(1 << 26);
    // 💡 g[4]の符号で選択する（借りがあればhのまま）
    let negative = (g[4] as i64) >> 63;
    let mask = negative as u64; // 💡 h<p なら全ビット1
    let not_mask = !mask;
    for i in 0..5 {
        h[i] = (h[i] & mask) | (g[i] & not_mask);
    }
    // 💡 26bitリムを16バイトへ詰め、sを足す
    // 💡 リムが26bitを超える場合があるためORでなく加算で詰める
    let mut f = [0u64; 4];
    f[0] = h[0] + (h[1] << 26);
    f[1] = (h[1] >> 6) + (h[2] << 20);
    f[2] = (h[2] >> 12) + (h[3] << 14);
    f[3] = (h[3] >> 18) + (h[4] << 8);
    let mut out = vec![0u8; 16];
    let mut carry_add = 0u64;
    for i in 0..4 {
        // 💡 f[i]の32bit超え分は次のワードへ既に入っている
        // 💡 ため、ここでは32bitへ落としてからsを足す
        let value = (f[i] & 0xffffffff)
            + u32::from_le_bytes([
                key[16 + i * 4],
                key[17 + i * 4],
                key[18 + i * 4],
                key[19 + i * 4],
            ]) as u64
            + carry_add;
        out[i * 4..i * 4 + 4]
            .copy_from_slice(&(value as u32).to_le_bytes());
        carry_add = value >> 32;
    }
    out
}

// 💡 AEADのMAC入力（RFC 8439 2.8）
fn aead_mac_data(additional: &[u8], ciphertext: &[u8]) -> Vec<u8> {
    let mut buffer = Vec::new();
    buffer.extend_from_slice(additional);
    for _ in 0..(16 - additional.len() % 16) % 16 {
        buffer.push(0);
    }
    buffer.extend_from_slice(ciphertext);
    for _ in 0..(16 - ciphertext.len() % 16) % 16 {
        buffer.push(0);
    }
    buffer.extend_from_slice(
        &(additional.len() as u64).to_le_bytes(),
    );
    buffer.extend_from_slice(
        &(ciphertext.len() as u64).to_le_bytes(),
    );
    buffer
}

// 💡 XChaCha20-Poly1305暗号化（タグ16バイトを末尾へ）
fn xchacha20_poly1305_seal(
    key: &[u8],
    nonce24: &[u8],
    plaintext: &[u8],
    additional: &[u8],
) -> Result<Vec<u8>, String> {
    if key.len() != 32 || nonce24.len() != 24 {
        return Err("invalid key or nonce".to_string());
    }
    let subkey = hchacha20(key, &nonce24[..16]);
    let mut nonce = vec![0u8; 4];
    nonce.extend_from_slice(&nonce24[16..]);
    let one_time_key = chacha20_block(&subkey, 0, &nonce);
    let ciphertext = chacha20_xor(&subkey, 1, &nonce, plaintext);
    let tag = poly1305_mac(
        &aead_mac_data(additional, &ciphertext),
        &one_time_key[..32],
    );
    let mut out = ciphertext;
    out.extend_from_slice(&tag);
    Ok(out)
}

// 💡 XChaCha20-Poly1305復号（タグ照合は定数時間）
fn xchacha20_poly1305_open(
    key: &[u8],
    nonce24: &[u8],
    sealed: &[u8],
    additional: &[u8],
) -> Result<Vec<u8>, String> {
    if key.len() != 32 || nonce24.len() != 24 || sealed.len() < 16 {
        return Err("invalid ciphertext".to_string());
    }
    let ciphertext = &sealed[..sealed.len() - 16];
    let tag = &sealed[sealed.len() - 16..];
    let subkey = hchacha20(key, &nonce24[..16]);
    let mut nonce = vec![0u8; 4];
    nonce.extend_from_slice(&nonce24[16..]);
    let one_time_key = chacha20_block(&subkey, 0, &nonce);
    let expected = poly1305_mac(
        &aead_mac_data(additional, ciphertext),
        &one_time_key[..32],
    );
    let mut diff = 0u8;
    for i in 0..16 {
        diff |= expected[i] ^ tag[i];
    }
    if diff != 0 {
        return Err("authentication failed".to_string());
    }
    Ok(chacha20_xor(&subkey, 1, &nonce, ciphertext))
}

// 💡 DAVEフレームかどうか（末尾マジック0xFAFA）
fn is_dave_frame(opus: &[u8]) -> bool {
    opus.len() >= 2
        && opus[opus.len() - 2] == 0xfa
        && opus[opus.len() - 1] == 0xfa
}

// 💡 RTPヘッダ長（CSRCと拡張ヘッダを数える、rtpsize方式）
fn rtp_header_size(packet: &[u8]) -> Result<usize, String> {
    if packet.len() < 12 {
        return Err("short packet".to_string());
    }
    if packet[0] >> 6 != 2 {
        return Err("not rtp".to_string());
    }
    let mut size = 12 + 4 * (packet[0] & 0x0f) as usize;
    if packet[0] & 0x10 != 0 {
        // 💡 拡張ヘッダ: profile(2)+length(2)+length*4
        if packet.len() < size + 4 {
            return Err("short packet".to_string());
        }
        let words =
            u16::from_be_bytes([packet[size + 2], packet[size + 3]])
                as usize;
        size += 4 + 4 * words;
    }
    if size > packet.len() {
        return Err("short packet".to_string());
    }
    Ok(size)
}

// 📌 WebSocket接続1件（送受信スレッド付き）
// 💡 tungsteniteのソケットは1スレッドで持ち、送信は
// 💡 チャネル経由、受信はチャネルへ流す。読み取りは
// 💡 50msで区切り、送信要求とheartbeatを回す
enum WsOut {
    Text(String),
    Binary(Vec<u8>),
    Close(u16),
}

enum WsIn {
    Text(String),
    Binary(Vec<u8>),
    Closed(u16),
    Failed(String),
}

struct WsHandle {
    outbound: std::sync::mpsc::Sender<WsOut>,
    inbound: std::sync::Mutex<std::sync::mpsc::Receiver<WsIn>>,
}

impl WsHandle {
    // 💡 接続する（wssはrustls、wsはテスト用ループバック）
    fn connect(url: &str) -> Result<WsHandle, String> {
        let (mut socket, _response) = tungstenite::connect(url)
            .map_err(|error| format!("{}", error))?;
        match socket.get_mut() {
            tungstenite::stream::MaybeTlsStream::Plain(stream) => {
                let _ = stream.set_read_timeout(Some(
                    Duration::from_millis(50),
                ));
                let _ =
                    stream.set_write_timeout(Some(Duration::from_secs(5)));
            }
            tungstenite::stream::MaybeTlsStream::Rustls(stream) => {
                let _ = stream.get_ref().set_read_timeout(Some(
                    Duration::from_millis(50),
                ));
                let _ = stream
                    .get_ref()
                    .set_write_timeout(Some(Duration::from_secs(5)));
            }
            _ => {}
        }
        let (outbound_tx, outbound_rx) =
            std::sync::mpsc::channel::<WsOut>();
        let (inbound_tx, inbound_rx) =
            std::sync::mpsc::channel::<WsIn>();
        let stop = Arc::new(AtomicBool::new(false));
        let io_stop = stop.clone();
        std::thread::spawn(move || {
            ws_io_loop(socket, outbound_rx, inbound_tx, io_stop);
        });
        Ok(WsHandle {
            outbound: outbound_tx,
            inbound: std::sync::Mutex::new(inbound_rx),
        })
    }

    // 💡 テキストを送る
    fn send_text(&self, text: String) -> Result<(), String> {
        self.outbound
            .send(WsOut::Text(text))
            .map_err(|_| "WebSocketへ送信できません。".to_string())
    }

    // 💡 バイナリを送る（DAVEのop 26・28等）
    fn send_binary(&self, payload: Vec<u8>) -> Result<(), String> {
        self.outbound
            .send(WsOut::Binary(payload))
            .map_err(|_| "WebSocketへ送信できません。".to_string())
    }

    // 💡 受信を待つ（読み手は同時に1つだけ）
    fn recv_timeout(
        &self,
        timeout: Duration,
    ) -> Result<WsIn, std::sync::mpsc::RecvTimeoutError> {
        self.inbound.lock().unwrap().recv_timeout(timeout)
    }

    // 💡 閉じる（Closeフレームを送ってからIOスレッドが終わる）
    fn close(&self, code: u16) {
        let _ = self.outbound.send(WsOut::Close(code));
    }
}

// 💡 WebSocket送受信の本体（専用スレッド）
fn ws_io_loop(
    mut socket: tungstenite::WebSocket<
        tungstenite::stream::MaybeTlsStream<std::net::TcpStream>,
    >,
    outbound_rx: std::sync::mpsc::Receiver<WsOut>,
    inbound_tx: std::sync::mpsc::Sender<WsIn>,
    stop: Arc<AtomicBool>,
) {
    while !stop.load(Ordering::SeqCst) {
        loop {
            match outbound_rx.try_recv() {
                Ok(WsOut::Text(text)) => {
                    if socket
                        .send(tungstenite::Message::Text(text.into()))
                        .is_err()
                    {
                        let _ = inbound_tx.send(WsIn::Failed(
                            "WebSocketへ送信できません。".to_string(),
                        ));
                        return;
                    }
                }
                Ok(WsOut::Binary(payload)) => {
                    if socket
                        .send(tungstenite::Message::Binary(
                            payload.into(),
                        ))
                        .is_err()
                    {
                        let _ = inbound_tx.send(WsIn::Failed(
                            "WebSocketへ送信できません。".to_string(),
                        ));
                        return;
                    }
                }
                Ok(WsOut::Close(code)) => {
                    let _ = socket.close(Some(
                        tungstenite::protocol::CloseFrame {
                            code:
                                tungstenite::protocol::frame::coding::CloseCode::Library(
                                    code,
                                ),
                            reason: "".into(),
                        },
                    ));
                    return;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    let _ = socket.close(None);
                    return;
                }
            }
        }
        let message = match socket.read() {
            Ok(message) => message,
            Err(tungstenite::Error::Io(error))
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.kind() == io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(tungstenite::Error::ConnectionClosed) => {
                let _ = inbound_tx.send(WsIn::Closed(0));
                return;
            }
            Err(error) => {
                let _ = inbound_tx
                    .send(WsIn::Failed(format!("{}", error)));
                return;
            }
        };
        match message {
            tungstenite::Message::Ping(data) => {
                let _ = socket.send(tungstenite::Message::Pong(data));
            }
            tungstenite::Message::Close(frame) => {
                let code = frame
                    .as_ref()
                    .map(|frame| u16::from(frame.code))
                    .unwrap_or(0);
                let _ = inbound_tx.send(WsIn::Closed(code));
                return;
            }
            tungstenite::Message::Text(text) => {
                if inbound_tx
                    .send(WsIn::Text(text.to_string()))
                    .is_err()
                {
                    return;
                }
            }
            tungstenite::Message::Binary(payload) => {
                if inbound_tx
                    .send(WsIn::Binary(payload.to_vec()))
                    .is_err()
                {
                    return;
                }
            }
            _ => {}
        }
    }
    let _ = socket.close(None);
}

// 📌 音声サーバー情報（2イベントの合流結果）
#[derive(Clone, Default)]
struct VoiceServerInfo {
    session_id: String,
    token: String,
    endpoint: String,
    channel_id: String,
    error: Option<String>,
}

// 📌 本体Gatewayの音声用セッション
// 💡 サイドカー専用のGateway接続を1本持ち、音声参加の
// 💡 op4送信と VOICE_STATE_UPDATE / VOICE_SERVER_UPDATE の
// 💡 受信だけを担う。intentsは guilds＋guild_voice_states
struct SidecarGateway {
    token: String,
    rest: Rest,
    ready_flag: Arc<AtomicBool>,
    // 🔐 テスト専用: 本体Gatewayの接続先上書き。
    // 🔐 本番では常に空で、RESTが返すDiscordのURLだけへ繋ぐ
    gateway_url_override: String,
    state: std::sync::Mutex<SidecarGatewayState>,
    done: Arc<AtomicBool>,
}

#[derive(Default)]
struct SidecarGatewayState {
    outbound: Option<std::sync::mpsc::Sender<WsOut>>,
    bot_id: String,
    connected: bool,
    // 💡 本体Gateway resume用のセッション情報
    session_id: String,
    resume_gateway_url: String,
    sequence: Option<i64>,
    // 💡 参加待ち（guild_id→結果チャネル）
    waiters:
        HashMap<String, std::sync::mpsc::Sender<VoiceServerInfo>>,
    // 💡 受信済みの参加情報（guild_idごと、片方ずつ届く）
    pending: HashMap<String, VoiceServerInfo>,
    // 💡 参加中チャンネル（guild_id→user_id→参加者情報）
    voice_states:
        HashMap<String, HashMap<String, VoiceMemberRecord>>,
    // 💡 Gateway再接続不能エラー（startup失敗検知用）
    fatal_error: String,
}

// 💡 チャンネル参加者1件（表示用、スレッド間で渡せる形）
#[derive(Clone, Default)]
struct VoiceMemberRecord {
    channel_id: String,
    name: String,
    bot: bool,
}

// 💡 voice_stateから参加者情報を取り出す
fn voice_member_record(state: &Value) -> VoiceMemberRecord {
    let member = field(state, "member");
    let user = field(&member, "user");
    let mut name = str_field(&user, "global_name");
    if name.is_empty() {
        name = str_field(&user, "username");
    }
    let nick = str_field(&member, "nick");
    if !nick.is_empty() {
        name = nick;
    }
    VoiceMemberRecord {
        channel_id: str_field(state, "channel_id"),
        name,
        bot: bool_field(&user, "bot"),
    }
}

impl SidecarGateway {
    // 💡 Gatewayセッションを作る
    fn new(
        token: String,
        rest: Rest,
        ready_flag: Arc<AtomicBool>,
    ) -> SidecarGateway {
        SidecarGateway {
            token,
            rest,
            ready_flag,
            gateway_url_override: String::new(),
            state: std::sync::Mutex::new(
                SidecarGatewayState::default(),
            ),
            done: Arc::new(AtomicBool::new(false)),
        }
    }

    // 💡 接続状態
    fn is_connected(&self) -> bool {
        let state = self.state.lock().unwrap();
        state.connected && state.outbound.is_some()
    }

    // 💡 Bot自身のユーザーID（READYで確定）
    fn self_id(&self) -> String {
        self.state.lock().unwrap().bot_id.clone()
    }

    // 💡 Gatewayの致命エラー（再接続不能時のみ設定）
    fn fatal_error(&self) -> String {
        self.state.lock().unwrap().fatal_error.clone()
    }

    // 💡 終了する
    fn close(&self) {
        self.done.store(true, Ordering::SeqCst);
        let outbound = {
            let mut state = self.state.lock().unwrap();
            state.connected = false;
            state.outbound.take()
        };
        if let Some(outbound) = outbound {
            let _ = outbound.send(WsOut::Close(1000));
        }
    }

    // 💡 接続ループ（切断時は指数バックオフで再接続する）
    fn run(&self) {
        let mut backoff = Duration::from_secs(1);
        while !self.done.load(Ordering::SeqCst) {
            let (connected, fatal, error) = self.once();
            if self.done.load(Ordering::SeqCst) {
                return;
            }
            if fatal {
                eprintln!(
                    "音声サイドカーのGateway接続に失敗しました: {}",
                    error
                );
                self.state.lock().unwrap().fatal_error = error;
                self.ready_flag.store(false, Ordering::SeqCst);
                return;
            }
            if connected {
                backoff = Duration::from_secs(1);
            }
            if !error.is_empty() {
                eprintln!(
                    "音声サイドカーのGatewayから切断されました: {}。{:?}後に再接続します。",
                    error, backoff
                );
            }
            // 💡 同時再接続を避けるため最大250msずらす
            let jitter = dave::crypto::random_bytes(2)
                .map(|bytes| {
                    u16::from_be_bytes([bytes[0], bytes[1]]) as u64
                        % 251
                })
                .unwrap_or(0);
            let deadline = Instant::now()
                + backoff
                + Duration::from_millis(jitter);
            while Instant::now() < deadline
                && !self.done.load(Ordering::SeqCst)
            {
                std::thread::sleep(Duration::from_millis(50));
            }
            backoff = (backoff * 2).min(Duration::from_secs(60));
        }
    }

    // 💡 Gatewayへ1回接続し、切断までイベントを受ける
    // 💡 戻り値は (接続成立, 再接続不可, 理由)
    fn once(&self) -> (bool, bool, String) {
        let resume_url = {
            let state = self.state.lock().unwrap();
            if !state.session_id.is_empty()
                && state.sequence.is_some()
                && valid_gateway_url(&state.resume_gateway_url)
            {
                Some(format!(
                    "{}/?v=10&encoding=json",
                    state
                        .resume_gateway_url
                        .trim_end_matches('/')
                ))
            } else {
                None
            }
        };
        let raw_url = if !self.gateway_url_override.is_empty() {
            self.gateway_url_override.clone()
        } else if let Some(resume_url) = resume_url {
            resume_url
        } else {
            match self
                .rest
                .clone_client()
                .request("GET", "/gateway/bot", None)
            {
                Ok(gateway) => {
                    let url = field_text(&gateway, "url");
                    if !valid_gateway_url(&url) {
                        return (
                            false,
                            false,
                            format!(
                                "Gatewayの接続先が想定と違います: {}",
                                url
                            ),
                        );
                    }
                    format!("{}/?v=10&encoding=json", url)
                }
                Err(error) => return (false, false, error),
            }
        };
        self.once_url(&raw_url)
    }

    // 💡 指定URLのGatewayへ1回接続する（テストでも使う）
    fn once_url(&self, raw_url: &str) -> (bool, bool, String) {
        let ws = match WsHandle::connect(raw_url) {
            Ok(ws) => ws,
            Err(error) => return (false, false, error),
        };
        {
            let mut state = self.state.lock().unwrap();
            state.outbound = Some(ws.outbound.clone());
        }
        let result = self.gateway_session(&ws);
        {
            let mut state = self.state.lock().unwrap();
            state.outbound = None;
            state.connected = false;
        }
        self.ready_flag.store(false, Ordering::SeqCst);
        ws.close(1000);
        result
    }

    // 💡 Hello→Identify→イベント受信（heartbeat付き）
    fn gateway_session(
        &self,
        ws: &WsHandle,
    ) -> (bool, bool, String) {
        // 💡 Helloを待つ
        let hello_deadline = Instant::now() + Duration::from_secs(30);
        let interval = loop {
            if Instant::now() >= hello_deadline {
                return (
                    false,
                    false,
                    "Gatewayの最初の応答が想定と違いました。"
                        .to_string(),
                );
            }
            match ws.recv_timeout(Duration::from_millis(200)) {
                Ok(WsIn::Text(text)) => {
                    let packet: serde_json::Value =
                        match serde_json::from_str(&text) {
                            Ok(packet) => packet,
                            Err(_) => continue,
                        };
                    if packet.get("op").and_then(|op| op.as_i64())
                        != Some(10)
                    {
                        return (
                            false,
                            false,
                            "Gatewayの最初の応答が想定と違いました。"
                                .to_string(),
                        );
                    }
                    let millis = packet
                        .get("d")
                        .and_then(|data| {
                            data.get("heartbeat_interval")
                        })
                        .and_then(|value| value.as_f64())
                        .unwrap_or(41000.0);
                    break Duration::from_millis(
                        (millis as u64).max(1000),
                    );
                }
                Ok(WsIn::Closed(code)) => {
                    return self.close_result(false, code);
                }
                Ok(WsIn::Failed(error)) => {
                    return (false, false, error);
                }
                Ok(WsIn::Binary(_)) => continue,
                Err(_) => {
                    if self.done.load(Ordering::SeqCst) {
                        return (false, false, String::new());
                    }
                }
            }
        };
        let (session_id, mut sequence) = {
            let state = self.state.lock().unwrap();
            (state.session_id.clone(), state.sequence)
        };
        let auth = if !session_id.is_empty() && sequence.is_some() {
            serde_json::json!({
                "op": 6,
                "d": {
                    "token": self.token,
                    "session_id": session_id,
                    "seq": sequence,
                },
            })
        } else {
            // 💡 新規Identifyでは古い参加者・参加待ちを捨てる
            self.clear_gateway_session();
            sequence = None;
            serde_json::json!({
                "op": 2,
                "d": {
                    "token": self.token,
                    // 💡 guilds(1)＋guild_voice_states(128)
                    "intents": (1 << 0) | (1 << 7),
                    "properties": {
                        "os": std::env::consts::OS,
                        "browser": "sabalang-rust",
                        "device": "sabalang-rust",
                    },
                },
            })
        };
        if ws.send_text(auth.to_string()).is_err() {
            return (
                false,
                false,
                "Gatewayへ送信できません。".to_string(),
            );
        }
        let mut connected = false;
        let mut last_ack = Instant::now();
        let mut awaiting_ack = false;
        let mut next_heartbeat = Instant::now() + interval / 2;
        loop {
            if self.done.load(Ordering::SeqCst) {
                return (connected, false, String::new());
            }
            if Instant::now() >= next_heartbeat {
                if awaiting_ack
                    || last_ack.elapsed()
                        > interval * 2 + Duration::from_secs(10)
                {
                    return (
                        connected,
                        false,
                        "heartbeatのackがありませんでした。"
                            .to_string(),
                    );
                }
                let payload = serde_json::json!({
                    "op": 1,
                    "d": sequence,
                });
                if ws.send_text(payload.to_string()).is_err() {
                    return (
                        connected,
                        false,
                        "Gatewayへ送信できません。".to_string(),
                    );
                }
                awaiting_ack = true;
                next_heartbeat = Instant::now() + interval;
            }
            let message = match ws
                .recv_timeout(Duration::from_millis(100))
            {
                Ok(message) => message,
                Err(_) => continue,
            };
            let text = match message {
                WsIn::Text(text) => text,
                WsIn::Binary(_) => continue,
                WsIn::Closed(code) => {
                    return self.close_result(connected, code);
                }
                WsIn::Failed(error) => {
                    return (connected, false, error);
                }
            };
            let packet: serde_json::Value =
                match serde_json::from_str(&text) {
                    Ok(packet) => packet,
                    Err(_) => continue,
                };
            if let Some(seq) =
                packet.get("s").and_then(|seq| seq.as_i64())
            {
                sequence = Some(match sequence {
                    Some(current) => current.max(seq),
                    None => seq,
                });
                self.state.lock().unwrap().sequence = sequence;
            }
            match packet.get("op").and_then(|op| op.as_i64()) {
                Some(11) => {
                    last_ack = Instant::now();
                    awaiting_ack = false;
                }
                Some(1) => {
                    let payload = serde_json::json!({
                        "op": 1,
                        "d": sequence,
                    });
                    if ws.send_text(payload.to_string()).is_ok() {
                        awaiting_ack = true;
                    }
                }
                Some(7) => {
                    return (
                        connected,
                        false,
                        "Discordから再接続の指示がありました"
                            .to_string(),
                    );
                }
                Some(9) => {
                    let resumable = packet
                        .get("d")
                        .and_then(|value| value.as_bool())
                        .unwrap_or(false);
                    if !resumable {
                        self.clear_gateway_session();
                    }
                    return (
                        connected,
                        false,
                        "Gatewayのセッションが無効になりました"
                            .to_string(),
                    );
                }
                Some(0) => {
                    let event = packet
                        .get("t")
                        .and_then(|value| value.as_str())
                        .unwrap_or_default();
                    let data = packet
                        .get("d")
                        .map(from_serde)
                        .unwrap_or(Value::Null);
                    match event {
                        "READY" => {
                            connected = true;
                            {
                                let mut state =
                                    self.state.lock().unwrap();
                                state.connected = true;
                                state.session_id =
                                    str_field(&data, "session_id");
                                let resume_url = str_field(
                                    &data,
                                    "resume_gateway_url",
                                );
                                if valid_gateway_url(&resume_url) {
                                    state.resume_gateway_url =
                                        resume_url;
                                } else {
                                    state.resume_gateway_url.clear();
                                }
                                let user = field(&data, "user");
                                state.bot_id =
                                    str_field(&user, "id");
                            }
                            self.ready_flag
                                .store(true, Ordering::SeqCst);
                        }
                        "RESUMED" => {
                            connected = true;
                            self.state
                                .lock()
                                .unwrap()
                                .connected = true;
                            self.ready_flag
                                .store(true, Ordering::SeqCst);
                        }
                        "VOICE_STATE_UPDATE" => {
                            self.on_voice_state(&data);
                        }
                        "VOICE_SERVER_UPDATE" => {
                            self.on_voice_server(&data);
                        }
                        "GUILD_CREATE" => {
                            self.on_guild_create(&data);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    // 💡 切断コードから再接続可否を決める
    fn close_result(
        &self,
        connected: bool,
        code: u16,
    ) -> (bool, bool, String) {
        if matches!(code, 4007 | 4009) {
            self.clear_gateway_session();
        }
        match code {
            4004 => (
                connected,
                true,
                "DISCORD_TOKENが正しくありません。\
                 Discord Developer PortalでBotトークンを確認してください。"
                    .to_string(),
            ),
            4010 | 4011 => (
                connected,
                true,
                "Gatewayのシャード設定が合いません。\
                 Botの規模に対してシャーディングが必要です。"
                    .to_string(),
            ),
            4012 => (
                connected,
                true,
                "GatewayのAPI版が合いません。実行系を更新してください。"
                    .to_string(),
            ),
            4013 => (
                connected,
                true,
                "intentsの指定が正しくありません。\
                 bot宣言のintentsを確認してください。"
                    .to_string(),
            ),
            4014 => (
                connected,
                true,
                "許可されていないintentsが含まれています。\
                 Discord Developer Portalで特権intents\
                 （message_content等）を有効化してください。"
                    .to_string(),
            ),
            _ => (
                connected,
                false,
                format!("Gatewayが閉じました（コード {}）", code),
            ),
        }
    }

    // 💡 GUILD_CREATEの初期voice_statesを取り込む
    fn on_guild_create(&self, data: &Value) {
        let guild_id = str_field(data, "id");
        if guild_id.is_empty() {
            return;
        }
        let mut states: HashMap<String, VoiceMemberRecord> =
            HashMap::new();
        for state in list_field(data, "voice_states") {
            let user_id = str_field(&state, "user_id");
            if !user_id.is_empty() {
                states.insert(user_id, voice_member_record(&state));
            }
        }
        self.state
            .lock()
            .unwrap()
            .voice_states
            .insert(guild_id, states);
    }

    // 💡 VOICE_STATE_UPDATE（自分のは参加情報、他人は一覧用）
    fn on_voice_state(&self, data: &Value) {
        let guild_id = str_field(data, "guild_id");
        let user_id = str_field(data, "user_id");
        if guild_id.is_empty() || user_id.is_empty() {
            return;
        }
        let channel_id = str_field(data, "channel_id");
        let self_id = {
            let mut state = self.state.lock().unwrap();
            let states =
                state.voice_states.entry(guild_id.clone()).or_default();
            if channel_id.is_empty() {
                states.remove(&user_id);
            } else {
                states.insert(
                    user_id.clone(),
                    voice_member_record(data),
                );
            }
            state.bot_id.clone()
        };
        if user_id != self_id {
            return;
        }
        if channel_id.is_empty() {
            // 💡 退出（channel_id=null）。待ちがあれば失敗にする
            self.deliver(
                &guild_id,
                VoiceServerInfo {
                    error: Some(
                        "ボイスチャンネルへ参加できませんでした。\
                         Botの接続権限と、チャンネルの定員を\
                         確認してください。"
                            .to_string(),
                    ),
                    ..Default::default()
                },
            );
            return;
        }
        let complete = {
            let mut state = self.state.lock().unwrap();
            let pending =
                state.pending.entry(guild_id.clone()).or_default();
            pending.session_id = str_field(data, "session_id");
            pending.channel_id = channel_id;
            pending.clone()
        };
        if !complete.token.is_empty() && !complete.endpoint.is_empty()
        {
            self.deliver(&guild_id, complete);
        }
    }

    // 💡 VOICE_SERVER_UPDATE（tokenとendpoint）
    fn on_voice_server(&self, data: &Value) {
        let guild_id = str_field(data, "guild_id");
        if guild_id.is_empty() {
            return;
        }
        let complete = {
            let mut state = self.state.lock().unwrap();
            let pending =
                state.pending.entry(guild_id.clone()).or_default();
            pending.token = str_field(data, "token");
            pending.endpoint = str_field(data, "endpoint");
            pending.clone()
        };
        if !complete.session_id.is_empty() {
            self.deliver(&guild_id, complete);
        }
    }

    // 💡 参加待ちへ結果を渡す（待ちが無ければ捨てる）
    fn deliver(&self, guild_id: &str, info: VoiceServerInfo) {
        let waiter = {
            let mut state = self.state.lock().unwrap();
            state.pending.remove(guild_id);
            state.waiters.remove(guild_id)
        };
        if let Some(waiter) = waiter {
            let _ = waiter.send(info);
        }
    }

    // 💡 resumeできないセッションと古い参加状態を捨てる
    fn clear_gateway_session(&self) {
        let waiters: Vec<_> = {
            let mut state = self.state.lock().unwrap();
            state.session_id.clear();
            state.resume_gateway_url.clear();
            state.sequence = None;
            state.pending.clear();
            state.voice_states.clear();
            state.waiters.drain().map(|(_, waiter)| waiter).collect()
        };
        for waiter in waiters {
            let _ = waiter.send(VoiceServerInfo {
                error: Some(sidecar_gateway_unavailable_error()),
                ..Default::default()
            });
        }
    }

    // 💡 op4 Voice State Updateを送る（channel_id空で退出）
    fn send_voice_state(
        &self,
        guild_id: &str,
        channel_id: &str,
        self_deaf: bool,
    ) -> Result<(), String> {
        self.send_voice_state_with_video(
            guild_id,
            channel_id,
            self_deaf,
            false,
        )
    }

    // 💡 映像の有無付きでop4を送る（通常VCのカメラ映像用）
    fn send_voice_state_with_video(
        &self,
        guild_id: &str,
        channel_id: &str,
        self_deaf: bool,
        self_video: bool,
    ) -> Result<(), String> {
        let outbound = {
            let state = self.state.lock().unwrap();
            if !state.connected {
                return Err(sidecar_gateway_unavailable_error());
            }
            state.outbound.clone()
        };
        let outbound = match outbound {
            Some(outbound) => outbound,
            None => return Err(sidecar_gateway_unavailable_error()),
        };
        let channel = if channel_id.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::Value::String(channel_id.to_string())
        };
        let payload = serde_json::json!({
            "op": 4,
            "d": {
                "guild_id": guild_id,
                "channel_id": channel,
                "self_mute": false,
                "self_deaf": self_deaf,
                "self_video": self_video,
            },
        });
        outbound
            .send(WsOut::Text(payload.to_string()))
            .map_err(|_| sidecar_gateway_unavailable_error())
    }

    // 💡 VC参加を要求し、2イベントがそろうまで待つ
    fn request_voice(
        &self,
        guild_id: &str,
        channel_id: &str,
        self_deaf: bool,
    ) -> Result<VoiceServerInfo, String> {
        let (sender, receiver) = std::sync::mpsc::channel();
        {
            let mut state = self.state.lock().unwrap();
            state.waiters.insert(guild_id.to_string(), sender);
            state.pending.remove(guild_id);
        }
        let result = (|| {
            self.send_voice_state(guild_id, channel_id, self_deaf)?;
            let deadline = Instant::now() + voice_join_timeout();
            loop {
                if self.done.load(Ordering::SeqCst) {
                    return Err(sidecar_gateway_unavailable_error());
                }
                let remain =
                    deadline.saturating_duration_since(Instant::now());
                if remain.is_zero() {
                    return Err(
                        "ボイスチャンネルへの参加が時間内に\
                         終わりませんでした。Botの接続権限と、\
                         チャンネルの定員を確認してください。"
                            .to_string(),
                    );
                }
                match receiver.recv_timeout(
                    remain.min(Duration::from_millis(200)),
                ) {
                    Ok(info) => {
                        if let Some(error) = info.error {
                            return Err(error);
                        }
                        if info.session_id.is_empty()
                            || info.token.is_empty()
                            || info.endpoint.is_empty()
                        {
                            return Err(
                                voice_connect_failed_error()
                            );
                        }
                        return Ok(info);
                    }
                    Err(_) => continue,
                }
            }
        })();
        self.state.lock().unwrap().waiters.remove(guild_id);
        result
    }

    // 💡 チャンネル参加者一覧（状態表示用、Bot自身を含む）
    fn channel_members(
        &self,
        guild_id: &str,
        channel_id: &str,
    ) -> Vec<JVal> {
        let state = self.state.lock().unwrap();
        let mut members: Vec<JVal> = Vec::new();
        if let Some(states) = state.voice_states.get(guild_id) {
            // 💡 表示順を安定させるためユーザーID順に並べる
            let mut user_ids: Vec<&String> = states.keys().collect();
            user_ids.sort();
            for user_id in user_ids {
                let record = &states[user_id];
                if record.channel_id != channel_id {
                    continue;
                }
                let bot = record.bot || *user_id == state.bot_id;
                members.push(JVal::obj(vec![
                    ("id", JVal::Str(user_id.clone())),
                    ("name", JVal::Str(record.name.clone())),
                    ("bot", JVal::Bool(bot)),
                ]));
            }
        }
        members
    }
}

// 📌 音声Gateway接続1件（ギルドごと）
// 💡 DAVEセッションを保持し、送信フレームはDAVE暗号化→
// 💡 RTP＋転送暗号化、受信は逆順で復号する。予期しない
// 💡 切断では音声Gatewayへresume（op 7）を試み、だめなら
// 💡 切断として通知する（参加し直しはjoin_voiceでできる）
struct VoiceConnection {
    guild_id: String,
    channel_id: String,
    ssrc: std::sync::atomic::AtomicU32,
    endpoint: String,
    session_id: String,
    voice_token: String,
    allow_loopback: bool,
    ws: std::sync::Mutex<Arc<WsHandle>>,
    udp: Arc<std::net::UdpSocket>,
    inner: std::sync::Mutex<VoiceConnInner>,
    closed: Arc<AtomicBool>,
    // 💡 音声Gatewayの受信連番（heartbeatのseq_ack用）
    last_seq: AtomicI64,
    // 💡 受信フレームの受け口（録音中だけ設定）
    on_frame: std::sync::Mutex<
        Option<Arc<dyn Fn(String, Vec<u8>) + Send + Sync>>,
    >,
    // 💡 予期しない切断時の通知
    on_disconnect:
        std::sync::Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
}

struct VoiceConnInner {
    mode: String,
    secret_key: Vec<u8>,
    seq: u16,
    ts: u32,
    nonce: u32,
    video_seq: u16,
    video_ssrc: u32,
    video_rtx_ssrc: u32,
    video_codec: String,
    video_payload_type: u8,
    video_rtx_payload_type: u8,
    video_timestamp: u32,
    speaking: bool,
    // 💡 SSRC→user_id（Speakingイベントで対応付ける）
    users: HashMap<u32, String>,
    // 💡 DAVEセッション（E2EE通話のときだけ）
    dave: Option<dave::session::DaveSession>,
    dave_required: bool,
}

// 💡 音声Gatewayの1パケット（JSONかバイナリ）
enum VoicePacket {
    Json(serde_json::Value),
    Binary(u8, Vec<u8>),
}

impl VoiceConnection {
    // 📌 音声Gatewayへ接続し、UDPとDAVEまで確立する
    // 💡 Identifyは max_dave_protocol_version=1 を申告する。
    // 💡 Session DescriptionでDAVE版が0・省略の通話は
    // 💡 従来どおり平文Opus（転送暗号化のみ）で参加する
    fn dial(
        guild_id: &str,
        channel_id: &str,
        self_user_id: &str,
        info: &VoiceServerInfo,
        allow_loopback: bool,
    ) -> Result<Arc<VoiceConnection>, String> {
        let url = voice_gateway_url(&info.endpoint, allow_loopback)?;
        let ws = WsHandle::connect(&url).map_err(|_| {
            "音声サーバーへ接続できませんでした。\
             少し待ってから再試行してください。"
                .to_string()
        })?;
        // 💡 DAVEセッション（通話ごとの使い捨て署名鍵）
        let user_id_num: u64 = self_user_id.parse().unwrap_or(0);
        let channel_id_num: u64 = channel_id.parse().unwrap_or(0);
        let dave = if user_id_num != 0 && channel_id_num != 0 {
            let secret = dave::crypto::p256_random_secret()
                .map_err(|error| error.to_string())?;
            Some(dave::session::DaveSession::new(
                user_id_num,
                channel_id_num,
                secret,
            )?)
        } else {
            None
        };
        // 💡 乱数でRTPの初期値を散らす（仕様上の推奨）
        let seed = dave::crypto::random_bytes(6)
            .unwrap_or_else(|_| vec![0u8; 6]);
        let conn = Arc::new(VoiceConnection {
            guild_id: guild_id.to_string(),
            channel_id: channel_id.to_string(),
            ssrc: std::sync::atomic::AtomicU32::new(0),
            endpoint: info.endpoint.clone(),
            session_id: info.session_id.clone(),
            voice_token: info.token.clone(),
            allow_loopback,
            ws: std::sync::Mutex::new(Arc::new(ws)),
            udp: Arc::new(
                std::net::UdpSocket::bind("0.0.0.0:0")
                    .map_err(|_| voice_connect_failed_error())?,
            ),
            inner: std::sync::Mutex::new(VoiceConnInner {
                mode: String::new(),
                secret_key: Vec::new(),
                seq: u16::from_be_bytes([seed[0], seed[1]]),
                ts: u32::from_be_bytes([
                    seed[2], seed[3], seed[4], seed[5],
                ]),
                nonce: 0,
                video_seq: u16::from_be_bytes([seed[0], seed[1]]),
                video_ssrc: 0,
                video_rtx_ssrc: 0,
                video_codec: String::new(),
                video_payload_type: 103,
                video_rtx_payload_type: 104,
                video_timestamp: u32::from_be_bytes([
                    seed[2], seed[3], seed[4], seed[5],
                ]),
                speaking: false,
                users: HashMap::new(),
                dave,
                dave_required: false,
            }),
            closed: Arc::new(AtomicBool::new(false)),
            last_seq: AtomicI64::new(-1),
            on_frame: std::sync::Mutex::new(None),
            on_disconnect: std::sync::Mutex::new(None),
        });
        // 💡 SSRCはReadyで確定する
        match conn.handshake(self_user_id, info) {
            Ok(ssrc) => {
                conn.ssrc.store(ssrc, Ordering::SeqCst);
                conn.inner.lock().unwrap().users.insert(
                    ssrc,
                    self_user_id.to_string(),
                );
            }
            Err(error) => {
                conn.closed.store(true, Ordering::SeqCst);
                conn.ws.lock().unwrap().close(1000);
                return Err(error);
            }
        }
        // 💡 受信ループ（Gateway・UDP）を開始する
        {
            let conn = conn.clone();
            std::thread::spawn(move || conn.read_loop());
        }
        {
            let conn = conn.clone();
            std::thread::spawn(move || conn.udp_read_loop());
        }
        Ok(conn)
    }

    // 💡 自分のSSRC
    fn own_ssrc(&self) -> u32 {
        self.ssrc.load(Ordering::SeqCst)
    }

    // 💡 Identify→Ready→IP discovery→Select Protocol→
    // 💡 Session Description（＋DAVE確立待ち）までを進める
    fn handshake(
        &self,
        self_user_id: &str,
        info: &VoiceServerInfo,
    ) -> Result<u32, String> {
        let identify = serde_json::json!({
            "op": 0,
            "d": {
                "server_id": self.guild_id,
                "user_id": self_user_id,
                "session_id": info.session_id,
                "token": info.token,
                "video": true,
                "streams": [{
                    "type": "video",
                    "rid": "100",
                    "quality": 100,
                }],
                "max_dave_protocol_version":
                    dave::session::DAVE_PROTOCOL_VERSION,
            },
        });
        self.ws
            .lock()
            .unwrap()
            .send_text(identify.to_string())
            .map_err(|_| voice_connect_failed_error())?;
        let deadline = Instant::now() + voice_join_timeout();
        let mut ssrc = 0u32;
        let mut heartbeat_interval = Duration::from_secs(5);
        let mut next_heartbeat = Instant::now() + heartbeat_interval;
        let mut described_at: Option<Instant> = None;
        loop {
            // 💡 Session Description後はDAVE epochの確立を
            // 💡 最大5秒待つ（単独参加ならexternal senderで
            // 💡 すぐ確立する）。待てなくても参加自体は成功
            // 💡 とし、フレーム送受信は確立後に有効になる
            if let Some(at) = described_at {
                let established = {
                    let inner = self.inner.lock().unwrap();
                    !inner.dave_required
                        || inner
                            .dave
                            .as_ref()
                            .map(|dave| dave.epoch().is_some())
                            .unwrap_or(true)
                };
                if established {
                    return Ok(ssrc);
                }
                if at.elapsed() > Duration::from_secs(5) {
                    eprintln!(
                        "音声サイドカー: DAVEセッションの確立待ちが時間切れになりました（参加は継続します）"
                    );
                    return Ok(ssrc);
                }
            }
            if Instant::now() >= deadline {
                return Err(voice_connect_failed_error());
            }
            if Instant::now() >= next_heartbeat {
                self.send_heartbeat();
                next_heartbeat = Instant::now() + heartbeat_interval;
            }
            let packet = match self.read_packet_timeout(
                Duration::from_millis(100),
            ) {
                Ok(Some(packet)) => packet,
                Ok(None) => continue,
                Err(error) => return Err(error),
            };
            match packet {
                VoicePacket::Binary(op, payload) => {
                    self.handle_dave_binary(op, &payload)?;
                }
                VoicePacket::Json(value) => {
                    let op = value
                        .get("op")
                        .and_then(|op| op.as_i64())
                        .unwrap_or(-1);
                    let data = value
                        .get("d")
                        .cloned()
                        .unwrap_or(serde_json::Value::Null);
                    match op {
                        8 => {
                            // 💡 Hello
                            let millis = data
                                .get("heartbeat_interval")
                                .and_then(|value| value.as_f64())
                                .unwrap_or(5000.0);
                            heartbeat_interval = Duration::from_millis(
                                (millis as u64).max(1000),
                            );
                            next_heartbeat =
                                Instant::now() + heartbeat_interval;
                        }
                        2 => {
                            // 💡 Ready
                            ssrc = data
                                .get("ssrc")
                                .and_then(|value| value.as_u64())
                                .unwrap_or(0) as u32;
                            let udp_ip = data
                                .get("ip")
                                .and_then(|value| value.as_str())
                                .unwrap_or_default()
                                .to_string();
                            let udp_port = data
                                .get("port")
                                .and_then(|value| value.as_u64())
                                .unwrap_or(0) as u16;
                            let modes: Vec<String> = data
                                .get("modes")
                                .and_then(|value| value.as_array())
                                .map(|items| {
                                    items
                                        .iter()
                                        .filter_map(|item| {
                                            item.as_str()
                                                .map(|text| {
                                                    text.to_string()
                                                })
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();
                            if ssrc == 0
                                || udp_ip.is_empty()
                                || udp_port == 0
                            {
                                return Err(
                                    voice_connect_failed_error()
                                );
                            }
                            self.ssrc.store(ssrc, Ordering::SeqCst);
                            // 💡 映像SSRC/RTX SSRC（streamsの先頭）
                            if let Some(stream) = data
                                .get("streams")
                                .and_then(|value| value.as_array())
                                .and_then(|items| items.first())
                            {
                                let mut inner =
                                    self.inner.lock().unwrap();
                                inner.video_ssrc = stream
                                    .get("ssrc")
                                    .and_then(|value| value.as_u64())
                                    .unwrap_or(0)
                                    as u32;
                                inner.video_rtx_ssrc = stream
                                    .get("rtx_ssrc")
                                    .and_then(|value| value.as_u64())
                                    .unwrap_or(0)
                                    as u32;
                            }
                            let mode = choose_voice_mode(&modes)?;
                            self.inner.lock().unwrap().mode = mode.clone();
                            let (address, port) =
                                self.discover_udp(&udp_ip, udp_port)?;
                            let select = serde_json::json!({
                                "op": 1,
                                "d": {
                                    "protocol": "udp",
                                    "data": {
                                        "address": address,
                                        "port": port,
                                        "mode": mode,
                                    },
                                    "codecs": [
                                        {
                                            "name": "opus",
                                            "type": "audio",
                                            "priority": 1000,
                                            "payload_type": 120,
                                        },
                                        {
                                            "name": "H264",
                                            "type": "video",
                                            "priority": 1000,
                                            "payload_type": 103,
                                            "rtx_payload_type": 104,
                                            "encode": true,
                                            "decode": true,
                                        },
                                    ],
                                },
                            });
                            self.ws
                                .lock()
                                .unwrap()
                                .send_text(select.to_string())
                                .map_err(|_| {
                                    voice_connect_failed_error()
                                })?;
                        }
                        4 => {
                            // 💡 Session Description
                            self.handle_session_description(&data)?;
                            described_at = Some(Instant::now());
                        }
                        5 => self.handle_speaking(&data),
                        11 | 13 | 21 | 22 | 24 => {
                            self.handle_dave_json(&value)?;
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // 💡 Session Description（転送鍵とDAVE版）を取り込む
    fn handle_session_description(
        &self,
        data: &serde_json::Value,
    ) -> Result<(), String> {
        let version = data
            .get("dave_protocol_version")
            .and_then(|value| value.as_u64())
            .unwrap_or(0);
        let key: Vec<u8> = data
            .get("secret_key")
            .and_then(|value| value.as_array())
            .map(|items| {
                items
                    .iter()
                    .map(|item| {
                        item.as_u64().unwrap_or(0) as u8
                    })
                    .collect()
            })
            .unwrap_or_default();
        if key.len() != 32 {
            return Err(voice_connect_failed_error());
        }
        let mut inner = self.inner.lock().unwrap();
        if let Some(codec) = data
            .get("video_codec")
            .and_then(|value| value.as_str())
        {
            inner.video_codec = codec.to_string();
        }
        if let Some(mode) =
            data.get("mode").and_then(|value| value.as_str())
        {
            if !mode.is_empty() {
                inner.mode = mode.to_string();
            }
        }
        inner.secret_key = key;
        if version > 0 {
            inner.dave_required = true;
            // 💡 DAVE版の検査はセッション状態機械へ委ねる
            let packet = serde_json::json!({ "op": 4, "d": data });
            match inner.dave.as_mut() {
                Some(dave) => {
                    dave.handle_json(&packet)?;
                }
                None => {
                    return Err(
                        "DAVE必須の通話ですが、DAVEセッションを作れませんでした。BotのユーザーIDを確認してください。"
                            .to_string(),
                    );
                }
            }
        } else {
            // 💡 E2EEなしの通話は平文Opusで参加する
            inner.dave_required = false;
            inner.dave = None;
        }
        Ok(())
    }

    // 💡 Speaking（他参加者のSSRC対応付け）
    fn handle_speaking(&self, data: &serde_json::Value) {
        let ssrc = data
            .get("ssrc")
            .and_then(|value| value.as_u64())
            .unwrap_or(0) as u32;
        let user_id = data
            .get("user_id")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_string();
        if ssrc != 0 && !user_id.is_empty() {
            self.inner
                .lock()
                .unwrap()
                .users
                .insert(ssrc, user_id);
        }
    }

    // 💡 DAVE系JSON（op 11・13・21・22・24）を状態機械へ渡す
    fn handle_dave_json(
        &self,
        value: &serde_json::Value,
    ) -> Result<(), String> {
        let actions = {
            let mut inner = self.inner.lock().unwrap();
            match inner.dave.as_mut() {
                Some(dave) => dave.handle_json(value)?,
                None => return Ok(()),
            }
        };
        self.send_dave_actions(actions)
    }

    // 💡 DAVE系バイナリ（op 25・27・29・30）を状態機械へ渡す
    fn handle_dave_binary(
        &self,
        op: u8,
        payload: &[u8],
    ) -> Result<(), String> {
        // 💡 状態機械は [seq(2)|op(1)|payload] 形式を受ける
        let mut message = vec![0u8, 0, op];
        message.extend_from_slice(payload);
        let actions = {
            let mut inner = self.inner.lock().unwrap();
            match inner.dave.as_mut() {
                Some(dave) => dave.handle_binary(&message)?,
                None => return Ok(()),
            }
        };
        self.send_dave_actions(actions)
    }

    // 💡 状態機械の送信アクションを音声Gatewayへ流す
    fn send_dave_actions(
        &self,
        actions: Vec<dave::session::DaveAction>,
    ) -> Result<(), String> {
        let ws = self.ws.lock().unwrap().clone();
        for action in actions {
            match action {
                dave::session::DaveAction::Json(value) => {
                    ws.send_text(value.to_string())?;
                }
                dave::session::DaveAction::Binary(payload) => {
                    ws.send_binary(payload)?;
                }
            }
        }
        Ok(())
    }

    // 💡 音声Gatewayの1パケットを読む（時間切れはNone）
    // 💡 JSONは {op,d,seq}、バイナリは [seq(2)|op(1)|payload]
    fn read_packet_timeout(
        &self,
        timeout: Duration,
    ) -> Result<Option<VoicePacket>, String> {
        let ws = self.ws.lock().unwrap().clone();
        match ws.recv_timeout(timeout) {
            Ok(WsIn::Text(text)) => {
                let value: serde_json::Value =
                    serde_json::from_str(&text).map_err(|_| {
                        voice_connect_failed_error()
                    })?;
                if let Some(seq) =
                    value.get("seq").and_then(|seq| seq.as_i64())
                {
                    self.last_seq.store(seq, Ordering::SeqCst);
                }
                Ok(Some(VoicePacket::Json(value)))
            }
            Ok(WsIn::Binary(payload)) => {
                if payload.len() < 3 {
                    return Err(voice_connect_failed_error());
                }
                let seq = u16::from_be_bytes([payload[0], payload[1]]);
                self.last_seq
                    .store(seq as i64, Ordering::SeqCst);
                Ok(Some(VoicePacket::Binary(
                    payload[2],
                    payload[3..].to_vec(),
                )))
            }
            Ok(WsIn::Closed(code)) => {
                Err(voice_close_error(code))
            }
            Ok(WsIn::Failed(_)) => {
                Err(voice_connect_failed_error())
            }
            Err(_) => Ok(None),
        }
    }

    // 💡 UDP接続とIP discovery（自分の外部IP/ポート取得）
    fn discover_udp(
        &self,
        ip: &str,
        port: u16,
    ) -> Result<(String, u16), String> {
        let remote = format!("{}:{}", ip, port);
        self.udp
            .connect(&remote)
            .map_err(|_| voice_connect_failed_error())?;
        // 💡 discovery要求: type(2)=1、length(2)=70、SSRC(4)、
        // 💡 address(64)、port(2) の74バイト
        let mut request = vec![0u8; 74];
        request[0..2].copy_from_slice(&1u16.to_be_bytes());
        request[2..4].copy_from_slice(&70u16.to_be_bytes());
        request[4..8]
            .copy_from_slice(&self.own_ssrc().to_be_bytes());
        let _ = self
            .udp
            .set_read_timeout(Some(Duration::from_secs(5)));
        let discovered = (|| -> Option<(String, u16)> {
            self.udp.send(&request).ok()?;
            let mut response = vec![0u8; 74];
            let count = self.udp.recv(&mut response).ok()?;
            if count < 74
                || u16::from_be_bytes([response[0], response[1]]) != 2
            {
                return None;
            }
            let address = String::from_utf8_lossy(&response[8..72])
                .trim_end_matches('\0')
                .to_string();
            let discovered_port =
                u16::from_be_bytes([response[72], response[73]]);
            if address.is_empty() || discovered_port == 0 {
                return None;
            }
            Some((address, discovered_port))
        })();
        let _ = self
            .udp
            .set_read_timeout(Some(Duration::from_millis(500)));
        match discovered {
            Some(pair) => Ok(pair),
            None => {
                // 💡 discoveryに失敗したらローカルアドレスで
                // 💡 続ける（NAT越しでは届かないことがある）
                let local = self
                    .udp
                    .local_addr()
                    .map_err(|_| voice_connect_failed_error())?;
                Ok((local.ip().to_string(), local.port()))
            }
        }
    }

    // 💡 音声Gatewayのheartbeat（v8はseq_ack付き）
    fn send_heartbeat(&self) {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(0);
        let payload = serde_json::json!({
            "op": 3,
            "d": {
                "t": now_ms,
                "seq_ack": self.last_seq.load(Ordering::SeqCst),
            },
        });
        let _ = self
            .ws
            .lock()
            .unwrap()
            .send_text(payload.to_string());
    }

    // 💡 接続後の受信ループ（Speaking・DAVE・heartbeat・resume）
    fn read_loop(&self) {
        let mut heartbeat_interval = Duration::from_secs(5);
        let mut next_heartbeat = Instant::now() + heartbeat_interval;
        let mut resume_attempts = 0u32;
        loop {
            if self.closed.load(Ordering::SeqCst) {
                return;
            }
            if Instant::now() >= next_heartbeat {
                self.send_heartbeat();
                next_heartbeat = Instant::now() + heartbeat_interval;
            }
            let packet = match self.read_packet_timeout(
                Duration::from_millis(100),
            ) {
                Ok(Some(packet)) => packet,
                Ok(None) => continue,
                Err(error) => {
                    // 💡 予期しない切断。resumeを最大3回試みる
                    if self.closed.load(Ordering::SeqCst) {
                        return;
                    }
                    resume_attempts += 1;
                    if resume_attempts > 3
                        || !self.try_resume()
                    {
                        eprintln!(
                            "音声サイドカー: 音声Gatewayから切断されました: {}",
                            error
                        );
                        self.mark_closed();
                        return;
                    }
                    next_heartbeat =
                        Instant::now() + heartbeat_interval;
                    continue;
                }
            };
            resume_attempts = 0;
            let result = match packet {
                VoicePacket::Binary(op, payload) => {
                    self.handle_dave_binary(op, &payload)
                }
                VoicePacket::Json(value) => {
                    let op = value
                        .get("op")
                        .and_then(|op| op.as_i64())
                        .unwrap_or(-1);
                    let data = value
                        .get("d")
                        .cloned()
                        .unwrap_or(serde_json::Value::Null);
                    match op {
                        8 => {
                            let millis = data
                                .get("heartbeat_interval")
                                .and_then(|value| value.as_f64())
                                .unwrap_or(5000.0);
                            heartbeat_interval =
                                Duration::from_millis(
                                    (millis as u64).max(1000),
                                );
                            Ok(())
                        }
                        5 => {
                            self.handle_speaking(&data);
                            Ok(())
                        }
                        4 => self.handle_session_description(&data),
                        11 | 13 | 21 | 22 | 24 => {
                            self.handle_dave_json(&value)
                        }
                        _ => Ok(()),
                    }
                }
            };
            if let Err(error) = result {
                eprintln!(
                    "音声サイドカー: DAVE処理でエラーが発生しました: {}",
                    error
                );
                self.mark_closed();
                return;
            }
        }
    }

    // 💡 音声Gatewayへresume（op 7）で再接続を試みる
    fn try_resume(&self) -> bool {
        let url = match voice_gateway_url(
            &self.endpoint,
            self.allow_loopback,
        ) {
            Ok(url) => url,
            Err(_) => return false,
        };
        std::thread::sleep(Duration::from_secs(1));
        if self.closed.load(Ordering::SeqCst) {
            return false;
        }
        let ws = match WsHandle::connect(&url) {
            Ok(ws) => Arc::new(ws),
            Err(_) => return false,
        };
        {
            let mut current = self.ws.lock().unwrap();
            current.close(1000);
            *current = ws.clone();
        }
        let resume = serde_json::json!({
            "op": 7,
            "d": {
                "server_id": self.guild_id,
                "session_id": self.session_id,
                "token": self.voice_token,
                "seq_ack": self.last_seq.load(Ordering::SeqCst),
            },
        });
        if ws.send_text(resume.to_string()).is_err() {
            return false;
        }
        // 💡 Hello（op 8）とResumed（op 9）を待つ。途中で
        // 💡 DAVE系が来たらそのまま処理する
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            match self.read_packet_timeout(Duration::from_millis(200))
            {
                Ok(Some(VoicePacket::Json(value))) => {
                    let op = value
                        .get("op")
                        .and_then(|op| op.as_i64())
                        .unwrap_or(-1);
                    match op {
                        9 => return true,
                        8 => continue,
                        5 => {
                            let data = value
                                .get("d")
                                .cloned()
                                .unwrap_or(
                                    serde_json::Value::Null,
                                );
                            self.handle_speaking(&data);
                        }
                        11 | 13 | 21 | 22 | 24 => {
                            if self.handle_dave_json(&value).is_err()
                            {
                                return false;
                            }
                        }
                        _ => {}
                    }
                }
                Ok(Some(VoicePacket::Binary(op, payload))) => {
                    if self.handle_dave_binary(op, &payload).is_err()
                    {
                        return false;
                    }
                }
                Ok(None) => continue,
                Err(_) => return false,
            }
        }
        false
    }

    // 💡 切断を記録し、通知する
    fn mark_closed(&self) {
        if self.closed.swap(true, Ordering::SeqCst) {
            return;
        }
        let notify = self.on_disconnect.lock().unwrap().clone();
        if let Some(notify) = notify {
            std::thread::spawn(move || notify());
        }
    }

    // 💡 接続を閉じる（退出時、通知はしない）
    fn close(&self) {
        *self.on_disconnect.lock().unwrap() = None;
        self.closed.store(true, Ordering::SeqCst);
        self.ws.lock().unwrap().close(1000);
    }

    // 💡 接続中かどうか
    fn is_connected(&self) -> bool {
        !self.closed.load(Ordering::SeqCst)
            && !self.inner.lock().unwrap().secret_key.is_empty()
    }

    // 💡 DAVE必須の通話かどうか
    fn dave_required(&self) -> bool {
        self.inner.lock().unwrap().dave_required
    }

    // 💡 Speaking通知（再生開始前に必須）
    fn set_speaking(&self, speaking: bool) -> Result<(), String> {
        let payload = serde_json::json!({
            "op": 5,
            "d": {
                "speaking": if speaking { 1 } else { 0 },
                "delay": 0,
                "ssrc": self.own_ssrc(),
            },
        });
        self.ws
            .lock()
            .unwrap()
            .send_text(payload.to_string())?;
        self.inner.lock().unwrap().speaking = speaking;
        Ok(())
    }

    // 📌 RTPパケットの組み立てと転送暗号化
    // 💡 ヘッダ12バイトは平文（AEADの追加認証データ）、
    // 💡 本文は暗号化し、末尾に32bit nonceを付ける
    fn encrypt_packet(
        &self,
        payload_type: u8,
        marker: bool,
        timestamp: u32,
        payload: &[u8],
    ) -> Result<Vec<u8>, String> {
        self.encrypt_packet_ssrc(
            self.own_ssrc(),
            payload_type,
            marker,
            timestamp,
            payload,
        )
    }

    // 💡 SSRC指定版（映像は音声と別SSRCで送る）
    fn encrypt_packet_ssrc(
        &self,
        ssrc: u32,
        payload_type: u8,
        marker: bool,
        timestamp: u32,
        payload: &[u8],
    ) -> Result<Vec<u8>, String> {
        let (seq, nonce, mode, key) = {
            let mut inner = self.inner.lock().unwrap();
            let seq = if payload_type == 0x78 {
                let seq = inner.seq;
                inner.seq = inner.seq.wrapping_add(1);
                inner.ts = inner.ts.wrapping_add(VOICE_FRAME_SAMPLES);
                seq
            } else {
                let seq = inner.video_seq;
                inner.video_seq = inner.video_seq.wrapping_add(1);
                seq
            };
            let nonce = inner.nonce;
            inner.nonce = inner.nonce.wrapping_add(1);
            (seq, nonce, inner.mode.clone(), inner.secret_key.clone())
        };
        let mut header = vec![0u8; 12];
        header[0] = 0x80;
        header[1] = payload_type | if marker { 0x80 } else { 0 };
        header[2..4].copy_from_slice(&seq.to_be_bytes());
        header[4..8].copy_from_slice(&timestamp.to_be_bytes());
        header[8..12].copy_from_slice(&ssrc.to_be_bytes());
        let ciphertext =
            voice_transport_encrypt(&mode, &key, nonce, &header, payload)?;
        let mut packet =
            Vec::with_capacity(12 + ciphertext.len() + 4);
        packet.extend_from_slice(&header);
        packet.extend_from_slice(&ciphertext);
        packet.extend_from_slice(&nonce.to_be_bytes());
        Ok(packet)
    }

    // 💡 Opusフレームを1件送る（DAVE必須ならフレーム暗号化）
    fn send_opus(&self, opus: &[u8]) -> Result<(), String> {
        let payload = {
            let mut inner = self.inner.lock().unwrap();
            if inner.dave_required {
                match inner.dave.as_mut() {
                    Some(dave) => dave.encrypt_frame(
                        dave::frame::FrameCodec::Opus,
                        opus,
                    )?,
                    None => {
                        return Err(
                            "DAVEセッションが確立していないため音声を送れません。少し待ってから再試行してください。"
                                .to_string(),
                        );
                    }
                }
            } else {
                opus.to_vec()
            }
        };
        let timestamp = self.inner.lock().unwrap().ts;
        let packet =
            self.encrypt_packet(0x78, false, timestamp, &payload)?;
        self.udp
            .send(&packet)
            .map_err(|error| error.to_string())?;
        Ok(())
    }

    // 💡 映像送信の開始・停止を音声Gatewayへ通知する（op 12）
    fn set_video_streaming(
        &self,
        streaming: bool,
    ) -> Result<(), String> {
        let (video_ssrc, rtx_ssrc, codec) = {
            let inner = self.inner.lock().unwrap();
            (
                inner.video_ssrc,
                inner.video_rtx_ssrc,
                inner.video_codec.clone(),
            )
        };
        if streaming {
            if video_ssrc == 0 {
                return Err(
                    "映像用のSSRCが割り当てられていないため映像を送れません。join_voice で参加し直してください。"
                        .to_string(),
                );
            }
            if !codec.is_empty() && !codec.eq_ignore_ascii_case("H264")
            {
                return Err(format!(
                    "映像コーデック {} には対応していません。H264で交渉できる通話で使ってください。",
                    codec
                ));
            }
        }
        let payload = serde_json::json!({
            "op": 12,
            "d": {
                "audio_ssrc": self.own_ssrc(),
                "video_ssrc": if streaming { video_ssrc } else { 0 },
                "rtx_ssrc": if streaming { rtx_ssrc } else { 0 },
                "streams": if streaming {
                    serde_json::json!([{
                        "type": "video",
                        "rid": "100",
                        "ssrc": video_ssrc,
                        "rtx_ssrc": rtx_ssrc,
                        "active": true,
                        "quality": 100,
                    }])
                } else {
                    serde_json::json!([])
                },
            },
        });
        self.ws.lock().unwrap().send_text(payload.to_string())
    }

    // 💡 H264アクセスユニット（Annex BのNAL列）をRTPで送る
    // 💡 DAVE必須時はアクセスユニット全体を先に暗号化し、
    // 💡 その結果をNALとして分割する。timestampは90kHz刻みで
    // 💡 フレームごとに進める
    fn send_h264_access_unit(
        &self,
        access_unit: &[u8],
        fps: u32,
    ) -> Result<(), String> {
        let (video_ssrc, payload_type, timestamp) = {
            let mut inner = self.inner.lock().unwrap();
            let timestamp = inner.video_timestamp;
            let step = 90000 / fps.max(1);
            inner.video_timestamp =
                inner.video_timestamp.wrapping_add(step);
            (inner.video_ssrc, inner.video_payload_type, timestamp)
        };
        if video_ssrc == 0 {
            return Err("映像用のSSRCが割り当てられていないため映像を送れません。".to_string());
        }
        let frame = {
            let mut inner = self.inner.lock().unwrap();
            if inner.dave_required {
                match inner.dave.as_mut() {
                    Some(dave) => dave.encrypt_frame(
                        dave::frame::FrameCodec::H264,
                        access_unit,
                    )?,
                    None => {
                        return Err(
                            "DAVEセッションが確立していないため映像を送れません。少し待ってから再試行してください。"
                                .to_string(),
                        );
                    }
                }
            } else {
                access_unit.to_vec()
            }
        };
        let packets = h264_rtp_payloads(&frame, 1100);
        let last = packets.len().saturating_sub(1);
        for (index, payload) in packets.iter().enumerate() {
            let packet = self.encrypt_packet_ssrc(
                video_ssrc,
                payload_type,
                index == last,
                timestamp,
                payload,
            )?;
            self.udp
                .send(&packet)
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    // 💡 UDP受信ループ（録音中だけフレームを渡す）
    fn udp_read_loop(&self) {
        let mut buffer = vec![0u8; 4096];
        loop {
            if self.closed.load(Ordering::SeqCst) {
                return;
            }
            let count = match self.udp.recv(&mut buffer) {
                Ok(count) => count,
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock
                        || error.kind()
                            == io::ErrorKind::TimedOut =>
                {
                    continue;
                }
                Err(_) => {
                    if self.closed.load(Ordering::SeqCst) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
            };
            let packet = buffer[..count].to_vec();
            let handler = self.on_frame.lock().unwrap().clone();
            let handler = match handler {
                Some(handler) => handler,
                None => continue,
            };
            let (user_id, opus) = match self.decrypt_packet(&packet)
            {
                Ok(pair) => pair,
                Err(_) => continue,
            };
            if opus.is_empty() {
                continue;
            }
            handler(user_id, opus);
        }
    }

    // 📌 RTPパケットの復号（転送暗号化＋DAVEを外す）
    fn decrypt_packet(
        &self,
        packet: &[u8],
    ) -> Result<(String, Vec<u8>), String> {
        let header_size = rtp_header_size(packet)?;
        if packet.len() < header_size + 4 {
            return Err("short packet".to_string());
        }
        let ssrc = u32::from_be_bytes([
            packet[8], packet[9], packet[10], packet[11],
        ]);
        let nonce = u32::from_be_bytes([
            packet[packet.len() - 4],
            packet[packet.len() - 3],
            packet[packet.len() - 2],
            packet[packet.len() - 1],
        ]);
        let ciphertext = &packet[header_size..packet.len() - 4];
        let (mode, key, user_id, dave_required) = {
            let inner = self.inner.lock().unwrap();
            (
                inner.mode.clone(),
                inner.secret_key.clone(),
                inner
                    .users
                    .get(&ssrc)
                    .cloned()
                    .unwrap_or_default(),
                inner.dave_required,
            )
        };
        let payload = voice_transport_decrypt(
            &mode,
            &key,
            nonce,
            &packet[..header_size],
            ciphertext,
        )?;
        let user_id = if user_id.is_empty() {
            ssrc.to_string()
        } else {
            user_id
        };
        if !dave_required {
            return Ok((user_id, payload));
        }
        // 💡 E2EE通話では無音以外はDAVEフレームのはず。
        // 💡 平文フレームは録音へ混ぜない
        if payload == VOICE_SILENCE_FRAME {
            return Ok((user_id, payload));
        }
        if !is_dave_frame(&payload) {
            return Err(
                "DAVE必須の通話で平文フレームを受けました。"
                    .to_string(),
            );
        }
        let sender_id: u64 = user_id.parse().map_err(|_| {
            "送信者のユーザーIDが分からないためDAVEフレームを復号できません。"
                .to_string()
        })?;
        let mut inner = self.inner.lock().unwrap();
        match inner.dave.as_mut() {
            Some(dave) => {
                let opus = dave.decrypt_frame(sender_id, &payload)?;
                Ok((user_id, opus))
            }
            None => Err(
                "DAVEセッションがないためフレームを復号できません。"
                    .to_string(),
            ),
        }
    }
}

// 💡 Annex BのNAL単位へ分ける（開始コードは除く）
fn split_annex_b_nals(data: &[u8]) -> Vec<&[u8]> {
    let mut starts: Vec<(usize, usize)> = Vec::new();
    let mut index = 0usize;
    while index + 3 <= data.len() {
        if data[index..].starts_with(&[0, 0, 0, 1]) {
            starts.push((index, 4));
            index += 4;
        } else if data[index..].starts_with(&[0, 0, 1]) {
            starts.push((index, 3));
            index += 3;
        } else {
            index += 1;
        }
    }
    if starts.is_empty() {
        return if data.is_empty() {
            Vec::new()
        } else {
            vec![data]
        };
    }
    let mut nals = Vec::new();
    for (position, (start, prefix)) in starts.iter().enumerate() {
        let begin = start + prefix;
        let end = starts
            .get(position + 1)
            .map(|(next, _)| *next)
            .unwrap_or(data.len());
        if begin < end {
            nals.push(&data[begin..end]);
        }
    }
    nals
}

// 💡 H264 NAL列をRTPペイロードへ分ける（単一NAL／FU-A）
// 💡 小さいNALはそのまま、大きいNALはFU-Aで分割する
fn h264_rtp_payloads(frame: &[u8], mtu: usize) -> Vec<Vec<u8>> {
    let mtu = mtu.max(64);
    let mut payloads = Vec::new();
    for nal in split_annex_b_nals(frame) {
        if nal.is_empty() {
            continue;
        }
        if nal.len() <= mtu {
            payloads.push(nal.to_vec());
            continue;
        }
        // 💡 FU-A: indicator（型28）＋header（S/E/元の型）
        let header = nal[0];
        let indicator = (header & 0xe0) | 28;
        let nal_type = header & 0x1f;
        let body = &nal[1..];
        let chunk = mtu - 2;
        let mut offset = 0usize;
        while offset < body.len() {
            let end = (offset + chunk).min(body.len());
            let mut payload = Vec::with_capacity(2 + end - offset);
            payload.push(indicator);
            let mut fu_header = nal_type;
            if offset == 0 {
                fu_header |= 0x80;
            }
            if end == body.len() {
                fu_header |= 0x40;
            }
            payload.push(fu_header);
            payload.extend_from_slice(&body[offset..end]);
            payloads.push(payload);
            offset = end;
        }
    }
    payloads
}

// 💡 音声Gatewayの切断コードを明示エラーへ寄せる
fn voice_close_error(code: u16) -> String {
    match code {
        4006 => {
            "音声セッションが無効になりました。join_voice で参加し直してください。"
                .to_string()
        }
        4014 => {
            "ボイスチャンネルから切断されました。Botの接続権限と、チャンネルの定員を確認してください。"
                .to_string()
        }
        4017 => {
            "DAVE（Discordの音声E2EE）の交渉に失敗しました。実行系を更新するか、Python版の saba voice-sidecar（discord.py＋davey）を起動してください。"
                .to_string()
        }
        _ => voice_connect_failed_error(),
    }
}

// 🧪 音声トランスポートの単体・モック統合テスト
#[cfg(test)]
mod voice_tests {
    use super::*;

    fn hex_bytes(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| {
                u8::from_str_radix(&text[i..i + 2], 16).unwrap()
            })
            .collect()
    }

    // 🧪 転送暗号化の公式テストベクタ（XChaCha20-Poly1305）
    #[test]
    fn xchacha20_poly1305_vectors() {
        // 💡 draft-arciszewski-xchacha-03 A.1
        let key = hex_bytes(
            "808182838485868788898a8b8c8d8e8f\
             909192939495969798999a9b9c9d9e9f",
        );
        let nonce = hex_bytes(
            "404142434445464748494a4b4c4d4e4f5051525354555657",
        );
        let plaintext = b"Ladies and Gentlemen of the class \
            of '99: If I could offer you only one tip for \
            the future, sunscreen would be it.";
        let additional = hex_bytes("50515253c0c1c2c3c4c5c6c7");
        let want = hex_bytes(
            "bd6d179d3e83d43b9576579493c0e939\
             572a1700252bfaccbed2902c21396cbb\
             731c7f1b0b4aa6440bf3a82f4eda7e39\
             ae64c6708c54c216cb96b72e1213b452\
             2f8c9ba40db5d945b11b69b982c1bb9e\
             3f3fac2bc369488f76b2383565d3fff9\
             21f9664c97637da9768812f615c68b13\
             b52ec0875924c1c7987947deafd8780a\
             cf49",
        );
        let sealed = xchacha20_poly1305_seal(
            &key,
            &nonce,
            plaintext,
            &additional,
        )
        .unwrap();
        assert_eq!(sealed, want);
        let opened = xchacha20_poly1305_open(
            &key,
            &nonce,
            &sealed,
            &additional,
        )
        .unwrap();
        assert_eq!(opened, plaintext);
        // 💡 改変は検出する
        let mut tampered = sealed.clone();
        tampered[0] ^= 1;
        assert!(xchacha20_poly1305_open(
            &key,
            &nonce,
            &tampered,
            &additional
        )
        .is_err());
        // 💡 HChaCha20ベクタ（XChaChaドラフト）
        let key = hex_bytes(
            "000102030405060708090a0b0c0d0e0f\
             101112131415161718191a1b1c1d1e1f",
        );
        let nonce =
            hex_bytes("000000090000004a0000000031415927");
        let want = hex_bytes(
            "82413b4227b27bfed30e42508a877d73\
             a0f9e4d58a74a853c12ec41326d3ecdc",
        );
        assert_eq!(hchacha20(&key, &nonce), want);
    }

    // 🧪 転送暗号化の往復（両モード）とRTPヘッダ長・モード選択
    #[test]
    fn voice_transport_roundtrip() {
        let key: Vec<u8> = (0u8..32).collect();
        let header = [0x80u8, 0x78, 0, 1, 0, 0, 3, 0xc0, 0, 0, 0x10, 0x92];
        for mode in [VOICE_MODE_AES256_GCM, VOICE_MODE_XCHACHA] {
            let sealed = voice_transport_encrypt(
                mode,
                &key,
                7,
                &header,
                &[1, 2, 3, 4, 5],
            )
            .unwrap();
            let opened = voice_transport_decrypt(
                mode,
                &key,
                7,
                &header,
                &sealed,
            )
            .unwrap();
            assert_eq!(opened, vec![1, 2, 3, 4, 5]);
            // 💡 ヘッダ改変はAADで検出する
            let mut bad_header = header;
            bad_header[8] ^= 1;
            assert!(voice_transport_decrypt(
                mode,
                &key,
                7,
                &bad_header,
                &sealed
            )
            .is_err());
        }
        // 💡 CSRC・拡張ヘッダ付きの長さ計算
        let mut packet = vec![0u8; 12 + 8 + 4 + 8];
        packet[0] = 0x92; // 💡 V2・拡張あり・CSRC 2件
        packet[22..24].copy_from_slice(&2u16.to_be_bytes());
        assert_eq!(rtp_header_size(&packet).unwrap(), 32);
        assert!(rtp_header_size(&[1, 2]).is_err());
        // 💡 モード選択（AES優先、廃止モードは選ばない）
        let modes = vec![
            "xsalsa20_poly1305".to_string(),
            VOICE_MODE_XCHACHA.to_string(),
        ];
        assert_eq!(
            choose_voice_mode(&modes).unwrap(),
            VOICE_MODE_XCHACHA
        );
        assert!(choose_voice_mode(&[
            "xsalsa20_poly1305".to_string()
        ])
        .is_err());
        // 💡 音声endpointのホスト制限
        assert!(voice_gateway_url("evil.example.com", false).is_err());
        assert_eq!(
            voice_gateway_url("us-east1-a.discord.media", false)
                .unwrap(),
            "wss://us-east1-a.discord.media/?v=8"
        );
        assert!(is_dave_frame(&[1, 0xfa, 0xfa]));
        assert!(!is_dave_frame(&[0xf8, 0xff, 0xfe]));
    }

    // 🧪 OggページとOpusパケット読み取り
    #[test]
    fn ogg_opus_packets() {
        let mut buffer = ogg_opus_header_page();
        buffer.extend_from_slice(&ogg_page(&[1, 2, 3], 1, 960, 2, 0));
        buffer.extend_from_slice(&ogg_page(&[4, 5], 1, 1920, 3, 0));
        let mut reader = OggPacketReader::new(io::BufReader::new(
            io::Cursor::new(buffer),
        ));
        assert_eq!(reader.read_opus().unwrap(), vec![1, 2, 3]);
        assert_eq!(reader.read_opus().unwrap(), vec![4, 5]);
        assert!(reader.read_opus().is_err());
    }

    // 📌 モック観測用
    #[derive(Default)]
    struct MockObserved {
        voice_identify: Option<serde_json::Value>,
        select_mode: String,
        speaking: Vec<i64>,
        op4: Vec<serde_json::Value>,
        dave_binary_ops: Vec<u8>,
        dave_ready: bool,
        resumed: bool,
        stage_patch: bool,
        select_codecs: Vec<serde_json::Value>,
        video_ops: Vec<serde_json::Value>,
        gateway_auth_ops: Vec<i64>,
        gateway_resume_seq: Option<i64>,
        gateway_closed_once: bool,
        bob: Option<dave::session::DaveSession>,
    }

    struct VoiceTestEnv {
        backend: Arc<DiscordSidecarBackend>,
        observed: Arc<std::sync::Mutex<MockObserved>>,
        udp_packets: Arc<std::sync::Mutex<Vec<Vec<u8>>>>,
        udp_socket: Arc<std::net::UdpSocket>,
        udp_remote:
            Arc<std::sync::Mutex<Option<std::net::SocketAddr>>>,
        secret_key: Vec<u8>,
        audio_dir: PathBuf,
    }

    impl VoiceTestEnv {
        fn execute(
            &self,
            payload: &str,
        ) -> Result<JVal, String> {
            let parsed = JParser::parse(payload).unwrap();
            let allowed = std::collections::HashSet::new();
            let request =
                validate_sidecar_request(&parsed, true, &allowed)?;
            SidecarBackend::execute(&*self.backend, &request)
        }

        fn wait_for<F: Fn(&MockObserved) -> bool>(
            &self,
            what: &str,
            check: F,
        ) {
            let deadline = Instant::now() + Duration::from_secs(15);
            while Instant::now() < deadline {
                if check(&self.observed.lock().unwrap()) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            panic!("{} が来ません", what);
        }

        fn wait_event(&self, name: &str) -> JVal {
            let deadline = Instant::now() + Duration::from_secs(15);
            let mut since = 0i64;
            while Instant::now() < deadline {
                let result = self.backend.events.wait(since, 0.5);
                if let Some(JVal::List(events)) = result.get("events")
                {
                    for event in events {
                        if let Some(seq) = event
                            .get("seq")
                            .and_then(|value| value.as_f64())
                        {
                            since = seq as i64;
                        }
                        if event.get("event").and_then(|v| v.as_str())
                            == Some(name)
                        {
                            return event.clone();
                        }
                    }
                }
            }
            panic!("イベント {} が来ません", name);
        }
    }

    // 💡 モックWSサーバーを立てる。handlerは接続ごとに走る
    fn mock_ws_server<F>(handler: F) -> String
    where
        F: Fn(tungstenite::WebSocket<std::net::TcpStream>)
            + Send
            + Sync
            + 'static,
    {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handler = Arc::new(handler);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let stream = match stream {
                    Ok(stream) => stream,
                    Err(_) => return,
                };
                let handler = handler.clone();
                std::thread::spawn(move || {
                    let _ = stream.set_read_timeout(Some(
                        Duration::from_millis(200),
                    ));
                    if let Ok(socket) = tungstenite::accept(stream) {
                        handler(socket);
                    }
                });
            }
        });
        format!("127.0.0.1:{}", addr.port())
    }

    // 💡 モックWSの1メッセージを読む（時間切れはNone）
    fn mock_read(
        socket: &mut tungstenite::WebSocket<std::net::TcpStream>,
    ) -> Option<tungstenite::Message> {
        match socket.read() {
            Ok(message) => Some(message),
            Err(tungstenite::Error::Io(error))
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.kind() == io::ErrorKind::TimedOut =>
            {
                None
            }
            Err(_) => None,
        }
    }

    fn mock_send_json(
        socket: &mut tungstenite::WebSocket<std::net::TcpStream>,
        value: serde_json::Value,
    ) {
        let _ = socket.send(tungstenite::Message::Text(
            value.to_string().into(),
        ));
    }

    fn mock_send_binary(
        socket: &mut tungstenite::WebSocket<std::net::TcpStream>,
        seq: u16,
        op: u8,
        payload: &[u8],
    ) {
        let mut message = seq.to_be_bytes().to_vec();
        message.push(op);
        message.extend_from_slice(payload);
        let _ = socket.send(tungstenite::Message::Binary(
            message.into(),
        ));
    }

    // 💡 テスト用外部送信者（op 25ペイロードと秘密鍵）
    fn mock_external_sender() -> (Vec<u8>, Vec<u8>) {
        let secret =
            dave::crypto::p256_random_secret().unwrap();
        let public =
            dave::crypto::p256_public_key(&secret).unwrap();
        let mut payload = Vec::new();
        dave::crypto::mls_write_vec(&mut payload, &public);
        payload.extend_from_slice(&1u16.to_be_bytes());
        dave::crypto::mls_write_vec(
            &mut payload,
            &0u64.to_be_bytes(),
        );
        (secret, payload)
    }

    // 📌 音声テスト環境（REST＋Gateway＋音声Gateway＋UDP）
    fn new_voice_test_env(
        dave_enabled: bool,
        stage: bool,
        close_after_join: bool,
        close_gateway_once: bool,
    ) -> VoiceTestEnv {
        let observed =
            Arc::new(std::sync::Mutex::new(MockObserved::default()));
        let secret_key: Vec<u8> = (1u8..=32).collect();

        // 💡 偽UDP音声サーバー
        let udp_socket = Arc::new(
            std::net::UdpSocket::bind("127.0.0.1:0").unwrap(),
        );
        let udp_port = udp_socket.local_addr().unwrap().port();
        let udp_packets =
            Arc::new(std::sync::Mutex::new(Vec::new()));
        let udp_remote = Arc::new(std::sync::Mutex::new(None));
        {
            let socket = udp_socket.clone();
            let packets = udp_packets.clone();
            let remote_slot = udp_remote.clone();
            std::thread::spawn(move || {
                let mut buffer = vec![0u8; 4096];
                loop {
                    let (count, remote) =
                        match socket.recv_from(&mut buffer) {
                            Ok(pair) => pair,
                            Err(_) => return,
                        };
                    let packet = buffer[..count].to_vec();
                    if count == 74
                        && u16::from_be_bytes([
                            packet[0], packet[1],
                        ]) == 1
                    {
                        let mut response = vec![0u8; 74];
                        response[0..2]
                            .copy_from_slice(&2u16.to_be_bytes());
                        response[2..4]
                            .copy_from_slice(&70u16.to_be_bytes());
                        response[4..8]
                            .copy_from_slice(&packet[4..8]);
                        response[8..17]
                            .copy_from_slice(b"127.0.0.1");
                        response[72..74].copy_from_slice(
                            &remote.port().to_be_bytes(),
                        );
                        // 💡 環境によっては未接続UDP送信が
                        // 💡 塞がれるため、接続してから返す
                        let _ = socket.connect(remote);
                        let _ = socket.send(&response);
                        *remote_slot.lock().unwrap() = Some(remote);
                        continue;
                    }
                    packets.lock().unwrap().push(packet);
                    *remote_slot.lock().unwrap() = Some(remote);
                }
            });
        }

        // 💡 偽音声Gateway
        let (external_secret, external_payload) =
            mock_external_sender();
        let voice_host = {
            let observed = observed.clone();
            let secret_key = secret_key.clone();
            mock_ws_server(move |mut socket| {
                mock_send_json(
                    &mut socket,
                    serde_json::json!({
                        "op": 8,
                        "d": {"heartbeat_interval": 5000, "v": 8},
                    }),
                );
                let mut seq = 0u16;
                let mut bob: Option<dave::session::DaveSession> =
                    None;
                let closed_once = false;
                loop {
                    let message = match mock_read(&mut socket) {
                        Some(message) => message,
                        None => {
                            // 💡 切断テスト: 参加後に1回だけ閉じる
                            if close_after_join
                                && !closed_once
                                && observed
                                    .lock()
                                    .unwrap()
                                    .voice_identify
                                    .is_some()
                            {
                                std::thread::sleep(
                                    Duration::from_millis(300),
                                );
                                let _ = socket.close(None);
                                return;
                            }
                            continue;
                        }
                    };
                    match message {
                        tungstenite::Message::Text(text) => {
                            let packet: serde_json::Value =
                                match serde_json::from_str(&text) {
                                    Ok(packet) => packet,
                                    Err(_) => continue,
                                };
                            let op = packet
                                .get("op")
                                .and_then(|op| op.as_i64())
                                .unwrap_or(-1);
                            let data = packet
                                .get("d")
                                .cloned()
                                .unwrap_or(
                                    serde_json::Value::Null,
                                );
                            match op {
                                0 => {
                                    observed
                                        .lock()
                                        .unwrap()
                                        .voice_identify =
                                        Some(data.clone());
                                    mock_send_json(
                                        &mut socket,
                                        serde_json::json!({
                                            "op": 2,
                                            "d": {
                                                "ssrc": 4242,
                                                "ip": "127.0.0.1",
                                                "port": udp_port,
                                                "modes": [
                                                    VOICE_MODE_XCHACHA,
                                                    VOICE_MODE_AES256_GCM,
                                                ],
                                                "streams": [{
                                                    "type": "video",
                                                    "rid": "100",
                                                    "ssrc": 4243,
                                                    "rtx_ssrc": 4244,
                                                    "quality": 100,
                                                    "active": false,
                                                }],
                                                "heartbeat_interval": 5000,
                                            },
                                        }),
                                    );
                                }
                                1 => {
                                    let mode = data
                                        .get("data")
                                        .and_then(|data| {
                                            data.get("mode")
                                        })
                                        .and_then(|mode| {
                                            mode.as_str()
                                        })
                                        .unwrap_or_default()
                                        .to_string();
                                    observed
                                        .lock()
                                        .unwrap()
                                        .select_mode = mode.clone();
                                    observed
                                        .lock()
                                        .unwrap()
                                        .select_codecs = data
                                        .get("codecs")
                                        .and_then(|value| {
                                            value.as_array()
                                        })
                                        .cloned()
                                        .unwrap_or_default();
                                    mock_send_json(
                                        &mut socket,
                                        serde_json::json!({
                                            "op": 4,
                                            "d": {
                                                "mode": mode,
                                                "secret_key": secret_key,
                                                "video_codec": "H264",
                                                "dave_protocol_version":
                                                    if dave_enabled {
                                                        1
                                                    } else {
                                                        0
                                                    },
                                            },
                                        }),
                                    );
                                    // 💡 Speaking対応付け（888）
                                    mock_send_json(
                                        &mut socket,
                                        serde_json::json!({
                                            "op": 5,
                                            "d": {
                                                "speaking": 1,
                                                "ssrc": 999,
                                                "user_id": "888",
                                            },
                                        }),
                                    );
                                    if dave_enabled {
                                        seq += 1;
                                        mock_send_json(
                                            &mut socket,
                                            serde_json::json!({
                                                "op": 11,
                                                "d": {
                                                    "user_ids": ["888"],
                                                },
                                                "seq": seq,
                                            }),
                                        );
                                        seq += 1;
                                        mock_send_binary(
                                            &mut socket,
                                            seq,
                                            25,
                                            &external_payload,
                                        );
                                    }
                                }
                                5 => {
                                    observed
                                        .lock()
                                        .unwrap()
                                        .speaking
                                        .push(
                                            data.get("speaking")
                                                .and_then(|v| {
                                                    v.as_i64()
                                                })
                                                .unwrap_or(-1),
                                        );
                                }
                                3 => {
                                    mock_send_json(
                                        &mut socket,
                                        serde_json::json!({
                                            "op": 6,
                                            "d": data.get("t"),
                                        }),
                                    );
                                }
                                7 => {
                                    // 💡 resume
                                    observed
                                        .lock()
                                        .unwrap()
                                        .resumed = true;
                                    mock_send_json(
                                        &mut socket,
                                        serde_json::json!({
                                            "op": 9,
                                            "d": {},
                                        }),
                                    );
                                }
                                12 => {
                                    observed
                                        .lock()
                                        .unwrap()
                                        .video_ops
                                        .push(data.clone());
                                }
                                23 => {}
                                _ => {}
                            }
                        }
                        tungstenite::Message::Binary(payload) => {
                            if payload.is_empty() {
                                continue;
                            }
                            let op = payload[0];
                            observed
                                .lock()
                                .unwrap()
                                .dave_binary_ops
                                .push(op);
                            if !dave_enabled {
                                continue;
                            }
                            if op == 26 && bob.is_none() {
                                // 💡 Bob（888）をAdd提案で招く
                                let mut session =
                                    dave::session::DaveSession::new(
                                        888,
                                        456,
                                        dave::crypto::p256_random_secret()
                                            .unwrap(),
                                    )
                                    .unwrap();
                                session
                                    .handle_json(
                                        &serde_json::json!({
                                            "op": 4,
                                            "d": {
                                                "dave_protocol_version": 1,
                                            },
                                        }),
                                    )
                                    .unwrap();
                                session
                                    .handle_json(
                                        &serde_json::json!({
                                            "op": 11,
                                            "d": {
                                                "user_ids": ["777"],
                                            },
                                        }),
                                    )
                                    .unwrap();
                                let mut message =
                                    vec![0u8, 1, 25];
                                message.extend_from_slice(
                                    &external_payload,
                                );
                                let actions = session
                                    .handle_binary(&message)
                                    .unwrap();
                                let key_package_message =
                                    match &actions[0] {
                                        dave::session::DaveAction::Binary(
                                            bytes,
                                        ) => bytes.clone(),
                                        _ => panic!(
                                            "KeyPackageではありません"
                                        ),
                                    };
                                let key_package =
                                    dave::session::parse_key_package_message(
                                        &key_package_message,
                                    )
                                    .unwrap();
                                let proposal =
                                    dave::mls::create_external_proposal_for_test(
                                        &456u64
                                            .to_be_bytes(),
                                        0,
                                        dave::mls::Proposal::Add(
                                            key_package,
                                        ),
                                        &external_secret,
                                    )
                                    .unwrap();
                                bob = Some(session);
                                seq += 1;
                                let mut payload = vec![0u8];
                                payload
                                    .extend_from_slice(&proposal);
                                mock_send_binary(
                                    &mut socket,
                                    seq,
                                    27,
                                    &payload,
                                );
                            } else if op == 28 {
                                // 💡 Botのcommit+welcomeを配る
                                let (commit, welcome) =
                                    dave::session::parse_commit_welcome(
                                        &payload,
                                    )
                                    .unwrap();
                                if let (
                                    Some(session),
                                    Some(welcome),
                                ) = (bob.as_mut(), welcome)
                                {
                                    let mut message =
                                        vec![0u8, 4, 30];
                                    message.extend_from_slice(
                                        &1u16.to_be_bytes(),
                                    );
                                    message
                                        .extend_from_slice(&welcome);
                                    session
                                        .handle_binary(&message)
                                        .unwrap();
                                    session
                                        .handle_json(
                                            &serde_json::json!({
                                                "op": 22,
                                                "d": {
                                                    "transition_id": 1,
                                                },
                                            }),
                                        )
                                        .unwrap();
                                }
                                seq += 1;
                                let mut announce =
                                    1u16.to_be_bytes().to_vec();
                                announce
                                    .extend_from_slice(&commit);
                                mock_send_binary(
                                    &mut socket,
                                    seq,
                                    29,
                                    &announce,
                                );
                                seq += 1;
                                mock_send_json(
                                    &mut socket,
                                    serde_json::json!({
                                        "op": 22,
                                        "d": {"transition_id": 1},
                                        "seq": seq,
                                    }),
                                );
                                let mut guard =
                                    observed.lock().unwrap();
                                guard.bob = bob.take();
                                guard.dave_ready = true;
                            }
                        }
                        tungstenite::Message::Close(_) => return,
                        _ => {}
                    }
                }
            })
        };

        // 💡 偽本体Gateway
        let gateway_host = {
            let observed = observed.clone();
            let voice_host = voice_host.clone();
            mock_ws_server(move |mut socket| {
                mock_send_json(
                    &mut socket,
                    serde_json::json!({
                        "op": 10,
                        "d": {"heartbeat_interval": 60000},
                    }),
                );
                let mut seq = 0i64;
                loop {
                    let message = match mock_read(&mut socket) {
                        Some(message) => message,
                        None => continue,
                    };
                    let text = match message {
                        tungstenite::Message::Text(text) => {
                            text.to_string()
                        }
                        tungstenite::Message::Close(_) => return,
                        _ => continue,
                    };
                    let packet: serde_json::Value =
                        match serde_json::from_str(&text) {
                            Ok(packet) => packet,
                            Err(_) => continue,
                        };
                    let op = packet
                        .get("op")
                        .and_then(|op| op.as_i64())
                        .unwrap_or(-1);
                    let data = packet
                        .get("d")
                        .cloned()
                        .unwrap_or(serde_json::Value::Null);
                    let mut send_event =
                        |socket: &mut tungstenite::WebSocket<
                            std::net::TcpStream,
                        >,
                         event: &str,
                         data: serde_json::Value| {
                            seq += 1;
                            mock_send_json(
                                socket,
                                serde_json::json!({
                                    "op": 0,
                                    "t": event,
                                    "s": seq,
                                    "d": data,
                                }),
                            );
                        };
                    if matches!(op, 2 | 6) {
                        let mut guard = observed.lock().unwrap();
                        guard.gateway_auth_ops.push(op);
                        if op == 6 {
                            guard.gateway_resume_seq = data
                                .get("seq")
                                .and_then(|value| value.as_i64());
                        }
                    }
                    match op {
                        6 => {
                            send_event(
                                &mut socket,
                                "RESUMED",
                                serde_json::json!({}),
                            );
                        }
                        2 => {
                            send_event(
                                &mut socket,
                                "READY",
                                serde_json::json!({
                                    "user": {
                                        "id": "777",
                                        "username": "saba-bot",
                                        "bot": true,
                                    },
                                    "session_id": "gateway-session",
                                    "resume_gateway_url":
                                        "wss://gateway.discord.gg",
                                }),
                            );
                            send_event(
                                &mut socket,
                                "GUILD_CREATE",
                                serde_json::json!({
                                    "id": "123",
                                    "voice_states": [{
                                        "user_id": "888",
                                        "channel_id": "456",
                                        "member": {
                                            "user": {
                                                "id": "888",
                                                "username": "listener",
                                            },
                                        },
                                    }],
                                }),
                            );
                            if close_gateway_once {
                                let should_close = {
                                    let mut guard =
                                        observed.lock().unwrap();
                                    if guard.gateway_closed_once {
                                        false
                                    } else {
                                        guard.gateway_closed_once =
                                            true;
                                        true
                                    }
                                };
                                if should_close {
                                    std::thread::sleep(
                                        Duration::from_millis(300),
                                    );
                                    let _ = socket.close(None);
                                    return;
                                }
                            }
                        }
                        1 => {
                            mock_send_json(
                                &mut socket,
                                serde_json::json!({
                                    "op": 11,
                                    "d": null,
                                }),
                            );
                        }
                        4 => {
                            observed
                                .lock()
                                .unwrap()
                                .op4
                                .push(data.clone());
                            let channel_id = data
                                .get("channel_id")
                                .cloned()
                                .unwrap_or(
                                    serde_json::Value::Null,
                                );
                            if channel_id.is_null() {
                                send_event(
                                    &mut socket,
                                    "VOICE_STATE_UPDATE",
                                    serde_json::json!({
                                        "guild_id": "123",
                                        "user_id": "777",
                                        "channel_id": null,
                                        "session_id": "voice-session",
                                    }),
                                );
                                continue;
                            }
                            send_event(
                                &mut socket,
                                "VOICE_STATE_UPDATE",
                                serde_json::json!({
                                    "guild_id": "123",
                                    "user_id": "777",
                                    "channel_id": channel_id,
                                    "session_id": "voice-session",
                                }),
                            );
                            send_event(
                                &mut socket,
                                "VOICE_SERVER_UPDATE",
                                serde_json::json!({
                                    "guild_id": "123",
                                    "token": "voice-token",
                                    "endpoint": voice_host,
                                }),
                            );
                        }
                        _ => {}
                    }
                }
            })
        };

        // 💡 偽REST
        let rest_host = {
            let observed = observed.clone();
            let listener =
                std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    let mut stream = match stream {
                        Ok(stream) => stream,
                        Err(_) => return,
                    };
                    let observed = observed.clone();
                    std::thread::spawn(move || {
                        use io::{Read, Write};
                        let _ = stream.set_read_timeout(Some(
                            Duration::from_secs(5),
                        ));
                        let mut raw = Vec::new();
                        let mut buf = [0u8; 4096];
                        let header_end = loop {
                            if let Some(position) = raw
                                .windows(4)
                                .position(|w| w == b"\r\n\r\n")
                            {
                                break position + 4;
                            }
                            match stream.read(&mut buf) {
                                Ok(0) => return,
                                Ok(read) => {
                                    raw.extend_from_slice(
                                        &buf[..read],
                                    )
                                }
                                Err(_) => return,
                            }
                        };
                        let head =
                            String::from_utf8_lossy(&raw[..header_end])
                                .to_string();
                        let mut parts =
                            head.split_whitespace();
                        let method =
                            parts.next().unwrap_or_default();
                        let path =
                            parts.next().unwrap_or_default();
                        let content_length = head
                            .lines()
                            .find_map(|line| {
                                let (name, value) =
                                    line.split_once(':')?;
                                if name.trim().eq_ignore_ascii_case(
                                    "content-length",
                                ) {
                                    value.trim().parse::<usize>().ok()
                                } else {
                                    None
                                }
                            })
                            .unwrap_or(0);
                        let mut body_len =
                            raw.len() - header_end;
                        while body_len < content_length {
                            match stream.read(&mut buf) {
                                Ok(0) => break,
                                Ok(read) => body_len += read,
                                Err(_) => break,
                            }
                        }
                        let channel_type = if stage { 13 } else { 2 };
                        let (status, body) = match (method, path) {
                            ("GET", "/users/@me") => (
                                200,
                                r#"{"id":"777","username":"saba-bot"}"#
                                    .to_string(),
                            ),
                            ("GET", "/applications/@me") => {
                                (200, r#"{"id":"777"}"#.to_string())
                            }
                            ("GET", "/guilds/123") => (
                                200,
                                r#"{"id":"123","name":"テスト鯖"}"#
                                    .to_string(),
                            ),
                            ("GET", "/channels/456") => (
                                200,
                                format!(
                                    r#"{{"id":"456","guild_id":"123","type":{},"name":"通話"}}"#,
                                    channel_type
                                ),
                            ),
                            ("GET", "/channels/457") => (
                                200,
                                r#"{"id":"457","guild_id":"123","type":2,"name":"通話2"}"#
                                    .to_string(),
                            ),
                            ("GET", "/channels/789") => (
                                200,
                                r#"{"id":"789","guild_id":"123","type":0,"name":"告知"}"#
                                    .to_string(),
                            ),
                            (
                                "PATCH",
                                "/guilds/123/voice-states/@me",
                            ) => {
                                observed
                                    .lock()
                                    .unwrap()
                                    .stage_patch = true;
                                (204, String::new())
                            }
                            _ => (
                                404,
                                r#"{"code":10008,"message":"Unknown"}"#
                                    .to_string(),
                            ),
                        };
                        let response = format!(
                            "HTTP/1.1 {} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            status,
                            body.len(),
                            body
                        );
                        let _ = stream.write_all(response.as_bytes());
                    });
                }
            });
            format!("127.0.0.1:{}", addr.port())
        };

        // 💡 バックエンド
        let audio_dir = std::env::temp_dir().join(format!(
            "saba-voice-test-{}-{}",
            std::process::id(),
            dave::crypto::random_bytes(4)
                .map(|bytes| bytes
                    .iter()
                    .map(|byte| format!("{:02x}", byte))
                    .collect::<String>())
                .unwrap_or_default()
        ));
        fs::create_dir_all(&audio_dir).unwrap();
        let mut environ = HashMap::new();
        environ.insert(
            "SABA_AUDIO_DIR".to_string(),
            audio_dir.to_string_lossy().to_string(),
        );
        environ.insert(
            "SABA_TTS_COMMAND".to_string(),
            "ffmpeg -v error -f lavfi -i \
             sine=frequency=440:duration=0.2 -y {output}"
                .to_string(),
        );
        environ.insert(
            "SABA_STT_COMMAND".to_string(),
            "echo テスト文字起こし {input}".to_string(),
        );
        let events = Arc::new(SidecarEvents::new());
        let ready_flag = Arc::new(AtomicBool::new(false));
        let mut gateway = SidecarGateway::new(
            "dummy-discord-token".to_string(),
            Rest::new("dummy-discord-token".to_string()),
            ready_flag.clone(),
        );
        gateway.rest.base = format!("http://{}", rest_host);
        gateway.gateway_url_override =
            format!("ws://{}", gateway_host);
        let mut rest = Rest::new("dummy-discord-token".to_string());
        rest.base = format!("http://{}", rest_host);
        let backend = Arc::new(DiscordSidecarBackend {
            rest: std::sync::Mutex::new(rest),
            ready_flag,
            failed_flag: Arc::new(AtomicBool::new(false)),
            shutdown_flag: Arc::new(AtomicBool::new(false)),
            last_error: std::sync::Mutex::new(String::new()),
            environ,
            audio_base: audio_dir.clone(),
            gateway: Arc::new(gateway),
            voice_states: std::sync::Mutex::new(HashMap::new()),
            events,
            voice_endpoint_allow_loopback: true,
            self_ref: std::sync::Mutex::new(None),
        });
        *backend.self_ref.lock().unwrap() =
            Some(Arc::downgrade(&backend));
        {
            let backend = backend.clone();
            std::thread::spawn(move || backend.start());
        }
        let env = VoiceTestEnv {
            backend,
            observed,
            udp_packets,
            udp_socket,
            udp_remote,
            secret_key,
            audio_dir,
        };
        // 💡 GatewayのREADYまで待つ
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline {
            if env.backend.ready()
                && env.backend.gateway.is_connected()
            {
                return env;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("Gatewayがreadyになりません");
    }

    // 💡 テスト用音声ファイルを作る（ffmpegが無ければNone）
    fn make_test_audio(env: &VoiceTestEnv) -> Option<String> {
        if require_ffmpeg().is_err() {
            return None;
        }
        let path = env.audio_dir.join("tone.wav");
        let status = std::process::Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1.0",
                "-ar",
                "48000",
                "-ac",
                "2",
                "-y",
            ])
            .arg(&path)
            .status()
            .ok()?;
        if status.success() && path.is_file() {
            Some("tone.wav".to_string())
        } else {
            None
        }
    }

    // 💡 参加→状態→再生→録音→退出を通す（平文とDAVE共通）
    fn voice_join_play_record_flow(dave_enabled: bool) {
        let env = new_voice_test_env(dave_enabled, false, false, false);
        // 💡 参加（listen）
        let result = env
            .execute(
                r#"{"name":"join_voice","guild_id":"123","channel_id":"456","args":["456"],"options":{"listen":true}}"#,
            )
            .unwrap();
        let status = result.get("status").unwrap().clone();
        assert_eq!(
            status.get("connected"),
            Some(&JVal::Bool(true))
        );
        assert_eq!(
            status.get("listening"),
            Some(&JVal::Bool(true))
        );
        let channel = status.get("channel").unwrap().clone();
        assert_eq!(channel.get("id").unwrap().as_str(), Some("456"));
        // 💡 参加者一覧にlistenerとBotが入る
        let members = match channel.get("members") {
            Some(JVal::List(members)) => members.clone(),
            _ => panic!("membersがありません"),
        };
        assert!(members.iter().any(|member| {
            member.get("id").and_then(|v| v.as_str()) == Some("888")
        }));
        // 💡 IdentifyでDAVE版を申告し、AES-GCMを選ぶ
        env.wait_for("voice identify", |observed| {
            observed.voice_identify.is_some()
        });
        {
            let observed = env.observed.lock().unwrap();
            let identify = observed.voice_identify.clone().unwrap();
            assert_eq!(
                identify
                    .get("max_dave_protocol_version")
                    .and_then(|v| v.as_u64()),
                Some(1)
            );
            assert_eq!(observed.select_mode, VOICE_MODE_AES256_GCM);
        }
        if dave_enabled {
            // 💡 KeyPackage送信とBob追加の完了を待つ
            env.wait_for("dave ready", |observed| {
                observed.dave_ready
            });
            std::thread::sleep(Duration::from_millis(300));
            let observed = env.observed.lock().unwrap();
            assert!(observed.dave_binary_ops.contains(&26));
            assert!(observed.dave_binary_ops.contains(&28));
        }

        // 💡 再生（キュー・一時停止・再開・音量・ループ）
        if let Some(source) = make_test_audio(&env) {
            let payload = format!(
                r#"{{"name":"play","guild_id":"123","args":["{}"],"options":{{"volume":0.5,"loop":true}}}}"#,
                source
            );
            let result = env.execute(&payload).unwrap();
            assert_eq!(
                result
                    .get("status")
                    .unwrap()
                    .get("playing"),
                Some(&JVal::Bool(true))
            );
            // 💡 2件目はキューへ
            let result = env.execute(&payload).unwrap();
            assert_eq!(
                result
                    .get("status")
                    .unwrap()
                    .get("queue_count")
                    .and_then(|v| v.as_f64()),
                Some(1.0)
            );
            let result = env
                .execute(
                    r#"{"name":"pause_playback","guild_id":"123"}"#,
                )
                .unwrap();
            assert_eq!(
                result.get("status").unwrap().get("paused"),
                Some(&JVal::Bool(true))
            );
            env.execute(
                r#"{"name":"resume_playback","guild_id":"123"}"#,
            )
            .unwrap();
            // 💡 RTPパケットが届き、転送復号できる
            let deadline =
                Instant::now() + Duration::from_secs(10);
            let mut checked = false;
            while Instant::now() < deadline && !checked {
                let packets =
                    env.udp_packets.lock().unwrap().clone();
                for packet in &packets {
                    if packet.len() < 12 + 4 {
                        continue;
                    }
                    assert_eq!(packet[0], 0x80);
                    assert_eq!(packet[1], 0x78);
                    let nonce = u32::from_be_bytes([
                        packet[packet.len() - 4],
                        packet[packet.len() - 3],
                        packet[packet.len() - 2],
                        packet[packet.len() - 1],
                    ]);
                    let payload = voice_transport_decrypt(
                        VOICE_MODE_AES256_GCM,
                        &env.secret_key,
                        nonce,
                        &packet[..12],
                        &packet[12..packet.len() - 4],
                    )
                    .unwrap();
                    if dave_enabled {
                        // 💡 無音以外はDAVEフレーム
                        if payload != VOICE_SILENCE_FRAME {
                            assert!(is_dave_frame(&payload));
                            checked = true;
                        }
                    } else {
                        assert!(!payload.is_empty());
                        checked = true;
                    }
                }
                if !checked {
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
            assert!(checked, "RTPパケットが届きません");
            env.wait_for("speaking", |observed| {
                observed.speaking.contains(&1)
            });
            env.execute(
                r#"{"name":"stop_playback","guild_id":"123"}"#,
            )
            .unwrap();
            // 💡 読み上げ（TTSコマンド経由）
            let result = env
                .execute(
                    r#"{"name":"speak","guild_id":"123","args":["こんにちは"],"options":{}}"#,
                )
                .unwrap();
            assert_eq!(
                result
                    .get("status")
                    .unwrap()
                    .get("current")
                    .and_then(|v| v.as_str()),
                Some("こんにちは")
            );
            env.wait_event("playback_end");
        }

        // 💡 録音はffmpegが要るため、無い環境ではこの区間だけ省く
        // 💡 （再生・映像と同じ扱い。CIではffmpegを入れて回す）
        if require_ffmpeg().is_ok() {
            // 💡 録音（受信フレーム→WAV、文字起こし付き）
            let result = env
                .execute(
                    r#"{"name":"start_recording","guild_id":"123","options":{"consent_notice":"録音します","notice_channel_id":"789","max_seconds":60,"transcribe":true,"keep_recording":true}}"#,
                )
                .unwrap();
            assert_eq!(
                result.get("status").unwrap().get("recording"),
                Some(&JVal::Bool(true))
            );
            // 💡 Bob（888）から10フレーム送る
            let remote = env
                .udp_remote
                .lock()
                .unwrap()
                .expect("UDPの相手が分かりません");
            for index in 0..10u16 {
                let opus: Vec<u8> = if dave_enabled {
                    let mut observed = env.observed.lock().unwrap();
                    let bob = observed
                        .bob
                        .as_mut()
                        .expect("BobのDAVEセッションがありません");
                    bob.encrypt_frame(
                        dave::frame::FrameCodec::Opus,
                        &[0xfc, 0xff, 0xfe, index as u8],
                    )
                    .unwrap()
                } else {
                    vec![0xfc, 0xff, 0xfe, index as u8]
                };
                let mut header = vec![0u8; 12];
                header[0] = 0x80;
                header[1] = 0x78;
                header[2..4].copy_from_slice(&index.to_be_bytes());
                header[4..8].copy_from_slice(
                    &(index as u32 * VOICE_FRAME_SAMPLES).to_be_bytes(),
                );
                header[8..12].copy_from_slice(&999u32.to_be_bytes());
                let nonce = 1000 + index as u32;
                let ciphertext = voice_transport_encrypt(
                    VOICE_MODE_AES256_GCM,
                    &env.secret_key,
                    nonce,
                    &header,
                    &opus,
                )
                .unwrap();
                let mut packet = header;
                packet.extend_from_slice(&ciphertext);
                packet.extend_from_slice(&nonce.to_be_bytes());
                let _ = remote;
                env.udp_socket.send(&packet).unwrap();
                std::thread::sleep(Duration::from_millis(10));
            }
            std::thread::sleep(Duration::from_millis(300));
            let result = env
                .execute(
                    r#"{"name":"stop_recording","guild_id":"123","options":{}}"#,
                )
                .unwrap();
            let recording = result.get("recording").unwrap().clone();
            assert_eq!(
                recording.get("member_count").and_then(|v| v.as_f64()),
                Some(1.0)
            );
            assert_eq!(
                recording.get("transcribed"),
                Some(&JVal::Bool(true))
            );
            let relative = recording
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap()
                .to_string();
            assert!(env.audio_dir.join(&relative).is_file());
            env.wait_event("recording_end");
            let event = env.wait_event("transcription");
            let text = event
                .get("transcript")
                .and_then(|t| t.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            assert!(text.contains("テスト文字起こし"), "{}", text);
            // 💡 録音削除
            let payload = format!(
                r#"{{"name":"delete_recording","guild_id":"123","args":["{}"]}}"#,
                relative
            );
            let result = env.execute(&payload).unwrap();
            assert_eq!(result.get("deleted"), Some(&JVal::Bool(true)));

        } else {
            eprintln!("ffmpegが無いため録音区間を省略します");
        }

        // 💡 移動（別VCへ入り直す）
        let result = env
            .execute(
                r#"{"name":"join_voice","guild_id":"123","channel_id":"457","args":["457"],"options":{}}"#,
            )
            .unwrap();
        let channel = result
            .get("status")
            .unwrap()
            .get("channel")
            .unwrap()
            .clone();
        assert_eq!(channel.get("id").unwrap().as_str(), Some("457"));

        // 💡 退出
        let result = env
            .execute(r#"{"name":"leave_voice","guild_id":"123"}"#)
            .unwrap();
        assert_eq!(
            result.get("status").unwrap().get("connected"),
            Some(&JVal::Bool(false))
        );
        env.backend.stop();
        let _ = fs::remove_dir_all(&env.audio_dir);
    }

    // 🧪 参加→再生→録音→移動→退出（E2EEなしの通話）
    #[test]
    fn voice_join_play_record_mock() {
        voice_join_play_record_flow(false);
    }

    // 🧪 参加→再生→録音→移動→退出（DAVE必須の通話）
    #[test]
    fn voice_dave_join_play_record_mock() {
        voice_join_play_record_flow(true);
    }

    // 🧪 ステージVC（発言者への昇格を試みて参加する）
    #[test]
    fn voice_stage_join_mock() {
        let env = new_voice_test_env(false, true, false, false);
        let result = env
            .execute(
                r#"{"name":"join_voice","guild_id":"123","channel_id":"456","args":["456"],"options":{}}"#,
            )
            .unwrap();
        let channel = result
            .get("status")
            .unwrap()
            .get("channel")
            .unwrap()
            .clone();
        assert_eq!(
            channel.get("type").unwrap().as_str(),
            Some("stage_voice")
        );
        env.wait_for("stage patch", |observed| observed.stage_patch);
        env.execute(r#"{"name":"leave_voice","guild_id":"123"}"#)
            .unwrap();
        env.backend.stop();
        let _ = fs::remove_dir_all(&env.audio_dir);
    }

    // 🧪 音声Gateway切断後のresume
    #[test]
    fn voice_resume_mock() {
        let env = new_voice_test_env(false, false, true, false);
        env.execute(
            r#"{"name":"join_voice","guild_id":"123","channel_id":"456","args":["456"],"options":{}}"#,
        )
        .unwrap();
        env.wait_for("resume", |observed| observed.resumed);
        std::thread::sleep(Duration::from_millis(300));
        let result = env
            .execute(r#"{"name":"voice_status","guild_id":"123"}"#)
            .unwrap();
        assert_eq!(
            result.get("status").unwrap().get("connected"),
            Some(&JVal::Bool(true))
        );
        env.execute(r#"{"name":"leave_voice","guild_id":"123"}"#)
            .unwrap();
        env.backend.stop();
        let _ = fs::remove_dir_all(&env.audio_dir);
    }

    // 🧪 H264 RTP分割（単一NALとFU-A）
    #[test]
    fn h264_rtp_payloads_split() {
        let mut frame = vec![0, 0, 0, 1, 0x67, 1, 2, 3];
        frame.extend_from_slice(&[0, 0, 1, 0x65]);
        frame.extend(std::iter::repeat(7u8).take(200));
        let payloads = h264_rtp_payloads(&frame, 64);
        assert_eq!(payloads[0], vec![0x67, 1, 2, 3]);
        assert!(payloads.len() > 2);
        assert_eq!(payloads[1][0] & 0x1f, 28);
        assert_eq!(payloads[1][1] & 0x80, 0x80);
        assert_eq!(payloads.last().unwrap()[1] & 0x40, 0x40);
        let joined: Vec<u8> = payloads[1..]
            .iter()
            .flat_map(|payload| payload[2..].iter().copied())
            .collect();
        assert_eq!(joined, vec![7u8; 200]);
    }

    // 🧪 本体Gateway切断後のresume（op 6・RESUMED）
    #[test]
    fn gateway_resume_mock() {
        let env = new_voice_test_env(false, false, false, true);
        env.wait_for("gateway resume", |observed| {
            observed.gateway_auth_ops.contains(&6)
        });
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline {
            if env.backend.ready() && env.backend.gateway.is_connected()
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(env.backend.gateway.is_connected());
        {
            let observed = env.observed.lock().unwrap();
            assert_eq!(observed.gateway_auth_ops, vec![2, 6]);
            assert!(observed.gateway_resume_seq.unwrap_or(0) >= 2);
        }
        env.execute(
            r#"{"name":"join_voice","guild_id":"123","channel_id":"456","args":["456"],"options":{}}"#,
        )
        .unwrap();
        env.execute(r#"{"name":"leave_voice","guild_id":"123"}"#)
            .unwrap();
        env.backend.stop();
        let _ = fs::remove_dir_all(&env.audio_dir);
    }

    // 💡 テスト用動画を作る（ffmpegが無ければNone）
    fn make_test_video(env: &VoiceTestEnv) -> Option<String> {
        if require_ffmpeg().is_err() {
            return None;
        }
        let path = env.audio_dir.join("clip.mp4");
        let status = std::process::Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=2:size=320x240:rate=30",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-y",
            ])
            .arg(&path)
            .status()
            .ok()?;
        if status.success() && path.is_file() {
            Some("clip.mp4".to_string())
        } else {
            None
        }
    }

    // 💡 映像配信の開始→UDP→停止を通す（平文とDAVE共通）
    fn voice_video_flow(dave_enabled: bool) {
        let env = new_voice_test_env(dave_enabled, false, false, false);
        env.execute(
            r#"{"name":"join_voice","guild_id":"123","channel_id":"456","args":["456"],"options":{}}"#,
        )
        .unwrap();
        if dave_enabled {
            env.wait_for("dave ready", |observed| observed.dave_ready);
            std::thread::sleep(Duration::from_millis(300));
        }
        let Some(source) = make_test_video(&env) else {
            env.backend.stop();
            let _ = fs::remove_dir_all(&env.audio_dir);
            return;
        };
        let payload = format!(
            r#"{{"name":"start_video","guild_id":"123","args":["{}"],"options":{{"loop":false}}}}"#,
            source
        );
        let result = env.execute(&payload).unwrap();
        let status = result.get("status").unwrap().clone();
        assert_eq!(status.get("streaming"), Some(&JVal::Bool(true)));
        assert_eq!(
            status.get("stream").and_then(|v| v.as_str()),
            Some("clip.mp4")
        );
        // 💡 Identifyの映像申告とSelect Protocolのcodec申告
        env.wait_for("video op12", |observed| {
            observed.video_ops.iter().any(|op| {
                op.get("video_ssrc").and_then(|value| value.as_u64())
                    == Some(4243)
            })
        });
        env.wait_for("op4 self_video", |observed| {
            observed.op4.iter().any(|op| {
                op.get("self_video")
                    == Some(&serde_json::Value::Bool(true))
            })
        });
        {
            let observed = env.observed.lock().unwrap();
            let identify = observed.voice_identify.clone().unwrap();
            assert_eq!(
                identify.get("video"),
                Some(&serde_json::Value::Bool(true))
            );
            assert!(observed.select_codecs.iter().any(|codec| {
                codec.get("name").and_then(|v| v.as_str())
                    == Some("H264")
            }));
            assert!(observed.op4.iter().any(|op| {
                op.get("self_video")
                    == Some(&serde_json::Value::Bool(true))
            }));
        }
        // 💡 映像SSRC・payload type 103のUDPパケットが届く
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut checked = false;
        while Instant::now() < deadline && !checked {
            let packets = env.udp_packets.lock().unwrap().clone();
            for packet in &packets {
                if packet.len() < 12 + 4 || packet[1] & 0x7f != 103 {
                    continue;
                }
                assert_eq!(
                    u32::from_be_bytes([
                        packet[8], packet[9], packet[10], packet[11],
                    ]),
                    4243
                );
                let nonce = u32::from_be_bytes([
                    packet[packet.len() - 4],
                    packet[packet.len() - 3],
                    packet[packet.len() - 2],
                    packet[packet.len() - 1],
                ]);
                let payload = voice_transport_decrypt(
                    VOICE_MODE_AES256_GCM,
                    &env.secret_key,
                    nonce,
                    &packet[..12],
                    &packet[12..packet.len() - 4],
                )
                .unwrap();
                assert!(!payload.is_empty());
                if dave_enabled {
                    // 💡 アクセスユニット全体がDAVEフレーム化
                    // 💡 されているため、分割片でも末尾マーカーは
                    // 💡 最終片にだけ現れる。ここでは空でないこと
                    // 💡 とSSRC・型の一致までを確認する
                }
                checked = true;
            }
            if !checked {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        assert!(checked, "映像RTPパケットが届きません");
        let result = env
            .execute(r#"{"name":"stop_video","guild_id":"123"}"#)
            .unwrap();
        assert_eq!(
            result.get("status").unwrap().get("streaming"),
            Some(&JVal::Bool(false))
        );
        env.wait_for("video op12 stop", |observed| {
            observed.video_ops.iter().any(|op| {
                op.get("video_ssrc").and_then(|value| value.as_u64())
                    == Some(0)
            }) && observed.op4.iter().any(|op| {
                op.get("self_video")
                    == Some(&serde_json::Value::Bool(false))
                    && op
                        .get("channel_id")
                        .and_then(|value| value.as_str())
                        == Some("456")
            })
        });
        env.execute(r#"{"name":"leave_voice","guild_id":"123"}"#)
            .unwrap();
        env.backend.stop();
        let _ = fs::remove_dir_all(&env.audio_dir);
    }

    // 🧪 映像配信（E2EEなしの通話）
    #[test]
    fn voice_video_mock() {
        voice_video_flow(false);
    }

    // 🧪 映像配信（DAVE必須の通話）
    #[test]
    fn voice_dave_video_mock() {
        voice_video_flow(true);
    }
}
