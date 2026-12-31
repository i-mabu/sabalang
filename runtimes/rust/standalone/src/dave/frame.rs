// 📌 DAVEフレーム暗号化（Discord Secure Frames）
// 💡 AES-128-GCM・切り詰めタグ8バイト・ULEB128 nonce・
// 💡 非暗号化範囲・supplemental data末尾のmagic 0xFAFAを扱う
// 💡 KeyRatchetの導出式・送信nonce開始値・full nonceのバイト順は
// 💡 実Discord・libdaveとの相互運用で未確認のため、定数と関数へ分離する

use super::crypto::*;
use std::collections::{HashMap, HashSet};

// 💡 送信nonce開始値（0か1かは実相互運用で要確認）
pub(crate) const START_NONCE: u32 = 0;
// 💡 無音パケット（暗号化せずそのまま通す）
pub(crate) const SILENCE_PACKET: [u8; 3] = [0xf8, 0xff, 0xfe];
// 💡 supplemental data末尾のmagic
const SUPPLEMENTAL_MAGIC: [u8; 2] = [0xfa, 0xfa];
// 💡 切り詰めタグ長
const TRUNCATED_TAG_LEN: usize = 8;

// 📌 対応コーデック
// 💡 H264/H265はAnnex B（start code区切り）、AV1はOBU列を
// 💡 前提に、パラメータセット等の非暗号化範囲を切り出す。
// 💡 範囲の切り方はlibdaveの方式に倣った候補で、実Discord・
// 💡 libdaveとの相互運用で要確認
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FrameCodec {
    Opus,
    Vp8Keyframe,
    Vp8Delta,
    Vp9,
    H264,
    H265,
    Av1,
}

impl FrameCodec {
    // 💡 非暗号化範囲（offset・length、昇順・重なりなし）
    fn unencrypted_ranges(
        &self,
        frame: &[u8],
    ) -> Result<Vec<(usize, usize)>, String> {
        match self {
            FrameCodec::Opus | FrameCodec::Vp9 => Ok(vec![]),
            FrameCodec::Vp8Keyframe | FrameCodec::Vp8Delta => {
                let prefix = if *self == FrameCodec::Vp8Keyframe {
                    10
                } else {
                    1
                };
                if frame.len() <= prefix {
                    return Err(
                        "VP8フレームが非暗号化prefix以下しかありません。"
                            .to_string(),
                    );
                }
                Ok(vec![(0, prefix)])
            }
            FrameCodec::H264 => annex_b_ranges(frame, false),
            FrameCodec::H265 => annex_b_ranges(frame, true),
            FrameCodec::Av1 => av1_ranges(frame),
        }
    }
}

// 💡 Annex BのNAL単位を走査し、非暗号化範囲を切り出す
// 💡 start code＋NALヘッダ（H264は1バイト、H265は2バイト）は
// 💡 常に非暗号化。パラメータセット・SEI・AUDは全体を
// 💡 非暗号化にする（中継側が読める必要があるため）
fn annex_b_ranges(
    frame: &[u8],
    h265: bool,
) -> Result<Vec<(usize, usize)>, String> {
    // 💡 start codeの位置と長さを集める
    let mut starts: Vec<(usize, usize)> = Vec::new();
    let mut index = 0usize;
    while index + 3 <= frame.len() {
        if frame[index] == 0
            && frame[index + 1] == 0
            && frame[index + 2] == 1
        {
            // 💡 直前の0は4バイトstart codeの一部として含める
            let (start, len) = if index > 0
                && frame[index - 1] == 0
                && starts
                    .last()
                    .map(|(prev, prev_len)| {
                        prev + prev_len < index
                    })
                    .unwrap_or(true)
            {
                (index - 1, 4)
            } else {
                (index, 3)
            };
            starts.push((start, len));
            index += 3;
        } else {
            index += 1;
        }
    }
    if starts.is_empty() || starts[0].0 != 0 {
        return Err(
            "H264/H265フレームがAnnex B形式ではありません。"
                .to_string(),
        );
    }
    let header_len = if h265 { 2 } else { 1 };
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for (position, (start, code_len)) in starts.iter().enumerate() {
        let nal_start = start + code_len;
        let nal_end = starts
            .get(position + 1)
            .map(|(next, _)| *next)
            .unwrap_or(frame.len());
        if nal_end <= nal_start + header_len {
            return Err(
                "H264/H265のNAL単位が短すぎます。".to_string()
            );
        }
        let nal_type = if h265 {
            (frame[nal_start] >> 1) & 0x3f
        } else {
            frame[nal_start] & 0x1f
        };
        // 💡 全体を非暗号化にするNAL種別
        let whole = if h265 {
            // 💡 VPS・SPS・PPS・AUD・SEI（prefix/suffix）
            matches!(nal_type, 32 | 33 | 34 | 35 | 39 | 40)
        } else {
            // 💡 SEI・SPS・PPS・AUD
            matches!(nal_type, 6 | 7 | 8 | 9)
        };
        if whole {
            ranges.push((*start, nal_end - start));
        } else {
            ranges.push((*start, code_len + header_len));
        }
    }
    Ok(merge_ranges(ranges))
}

// 💡 AV1のOBU列を走査し、非暗号化範囲を切り出す
// 💡 OBUヘッダ＋拡張＋leb128サイズは常に非暗号化。
// 💡 temporal delimiter・sequence headerは全体を非暗号化にする
fn av1_ranges(frame: &[u8]) -> Result<Vec<(usize, usize)>, String> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut offset = 0usize;
    while offset < frame.len() {
        let header = frame[offset];
        if header & 0x80 != 0 {
            return Err(
                "AV1 OBUヘッダの禁止ビットが立っています。"
                    .to_string(),
            );
        }
        let obu_type = (header >> 3) & 0x0f;
        let extension = header & 0x04 != 0;
        let has_size = header & 0x02 != 0;
        let mut cursor = offset + 1;
        if extension {
            cursor += 1;
        }
        if !has_size {
            // 💡 サイズなしOBUはフレーム末尾までとみなす。
            // 💡 ヘッダだけ非暗号化にし、残りは暗号化する
            if cursor >= frame.len() {
                return Err(
                    "AV1 OBUが短すぎます。".to_string()
                );
            }
            ranges.push((offset, cursor - offset));
            break;
        }
        // 💡 leb128サイズを読む（最大8バイト）
        let mut size = 0u64;
        let mut shift = 0u32;
        loop {
            if cursor >= frame.len() || shift >= 56 {
                return Err(
                    "AV1 OBUのサイズが不正です。".to_string()
                );
            }
            let byte = frame[cursor];
            cursor += 1;
            size |= ((byte & 0x7f) as u64) << shift;
            shift += 7;
            if byte & 0x80 == 0 {
                break;
            }
        }
        let payload_end = cursor
            .checked_add(size as usize)
            .filter(|end| *end <= frame.len())
            .ok_or_else(|| {
                "AV1 OBUのサイズがフレームを超えています。"
                    .to_string()
            })?;
        // 💡 temporal delimiter(2)・sequence header(1)は全体
        if matches!(obu_type, 1 | 2) {
            ranges.push((offset, payload_end - offset));
        } else {
            ranges.push((offset, cursor - offset));
        }
        offset = payload_end;
    }
    if ranges.is_empty() {
        return Err("AV1フレームが空です。".to_string());
    }
    Ok(merge_ranges(ranges))
}

// 💡 隣接・重なる範囲を1件へまとめる
fn merge_ranges(
    ranges: Vec<(usize, usize)>,
) -> Vec<(usize, usize)> {
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (offset, length) in ranges {
        if let Some((last_offset, last_length)) = merged.last_mut()
        {
            if *last_offset + *last_length >= offset {
                let end = (*last_offset + *last_length)
                    .max(offset + length);
                *last_length = end - *last_offset;
                continue;
            }
        }
        merged.push((offset, length));
    }
    merged
}

// 📌 世代ごとの鍵を導くKeyRatchet
// 💡 導出式はMLS sender ratchetに倣った候補で、実相互運用で要確認
pub(crate) struct KeyRatchet {
    base_secret: Vec<u8>,
    generation_secrets: HashMap<u32, Vec<u8>>,
    erased_below: u32,
}

impl KeyRatchet {
    // 💡 sender base secret（16バイト）から作る
    pub(crate) fn new(base_secret: &[u8]) -> Result<KeyRatchet, String> {
        if base_secret.len() != 16 {
            return Err(
                "DAVE sender base secretは16バイトにしてください。"
                    .to_string(),
            );
        }
        Ok(KeyRatchet {
            base_secret: base_secret.to_vec(),
            generation_secrets: HashMap::new(),
            erased_below: 0,
        })
    }

    // 💡 世代secretを取り出す（必要なら連鎖を進める）
    fn generation_secret(
        &mut self,
        generation: u32,
    ) -> Result<Vec<u8>, String> {
        if generation < self.erased_below
            && !self.generation_secrets.contains_key(&generation)
        {
            return Err(format!(
                "DAVEフレームのgeneration {} は消去済みです。",
                generation
            ));
        }
        if let Some(secret) = self.generation_secrets.get(&generation)
        {
            return Ok(secret.clone());
        }
        // 💡 キャッシュ済みで最大の世代から連鎖を進める
        let mut current_generation = 0u32;
        let mut current_secret = self.base_secret.clone();
        for (cached_generation, cached_secret) in
            &self.generation_secrets
        {
            if *cached_generation <= generation
                && *cached_generation >= current_generation
            {
                current_generation = *cached_generation;
                current_secret = cached_secret.clone();
            }
        }
        while current_generation < generation {
            current_secret = expand_with_label(
                &current_secret,
                "secret",
                &current_generation.to_be_bytes(),
                16,
            )?;
            current_generation += 1;
            self.generation_secrets
                .insert(current_generation, current_secret.clone());
        }
        self.generation_secrets
            .insert(generation, current_secret.clone());
        Ok(current_secret)
    }

    // 💡 世代鍵を取り出す
    pub(crate) fn key_for_generation(
        &mut self,
        generation: u32,
    ) -> Result<Vec<u8>, String> {
        let secret = self.generation_secret(generation)?;
        expand_with_label(
            &secret,
            "key",
            &generation.to_be_bytes(),
            16,
        )
    }

    // 💡 指定世代より古いsecretを消去する
    pub(crate) fn erase_before(&mut self, generation: u32) {
        self.generation_secrets
            .retain(|cached, _| *cached >= generation);
        if generation > self.erased_below {
            self.erased_below = generation;
        }
    }
}

// 💡 ULEB128符号化
pub(crate) fn write_uleb128(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

// 💡 ULEB128復号（位置を進める）
pub(crate) fn read_uleb128(
    bytes: &[u8],
    pos: &mut usize,
) -> Result<u32, String> {
    let mut value = 0u64;
    let mut shift = 0u32;
    loop {
        if *pos >= bytes.len() {
            return Err(
                "DAVE supplemental dataが途中で終わっています。"
                    .to_string(),
            );
        }
        let byte = bytes[*pos];
        *pos += 1;
        value |= ((byte & 0x7f) as u64) << shift;
        if byte & 0x80 == 0 {
            break;
        }
        shift += 7;
        if shift >= 35 {
            return Err(
                "DAVE supplemental dataのULEB128が大きすぎます。"
                    .to_string(),
            );
        }
    }
    u32::try_from(value).map_err(|_| {
        "DAVE supplemental dataのULEB128が大きすぎます。".to_string()
    })
}

// 💡 truncated nonceからfull nonceを作る（末尾4バイトはBE、要確認）
fn full_nonce(truncated_nonce: u32) -> [u8; 12] {
    let mut nonce = [0u8; 12];
    nonce[8..].copy_from_slice(&truncated_nonce.to_be_bytes());
    nonce
}

// 💡 非暗号化範囲と暗号化範囲へ分ける
fn split_ranges(
    frame: &[u8],
    ranges: &[(usize, usize)],
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let mut aad = Vec::new();
    let mut plaintext = Vec::new();
    let mut cursor = 0usize;
    for (offset, length) in ranges {
        if *offset < cursor || offset + length > frame.len() {
            return Err(
                "DAVEフレームの非暗号化範囲が不正です。".to_string(),
            );
        }
        plaintext.extend_from_slice(&frame[cursor..*offset]);
        aad.extend_from_slice(&frame[*offset..offset + length]);
        cursor = offset + length;
    }
    plaintext.extend_from_slice(&frame[cursor..]);
    Ok((aad, plaintext))
}

// 💡 暗号化範囲を置き換えてフレームを組み直す
fn interleave(
    frame: &[u8],
    ranges: &[(usize, usize)],
    replacement: &[u8],
) -> Vec<u8> {
    let mut out = frame.to_vec();
    let mut cursor = 0usize;
    let mut consumed = 0usize;
    for (offset, length) in ranges {
        let segment_len = offset - cursor;
        out[cursor..*offset]
            .copy_from_slice(&replacement[consumed..consumed + segment_len]);
        consumed += segment_len;
        cursor = offset + length;
    }
    out[cursor..].copy_from_slice(&replacement[consumed..]);
    out
}

// 📌 フレーム送信側
pub(crate) struct FrameEncryptor {
    ratchet: KeyRatchet,
    next_nonce: u32,
}

impl FrameEncryptor {
    // 💡 sender base secretから作る
    pub(crate) fn new(
        base_secret: &[u8],
    ) -> Result<FrameEncryptor, String> {
        Ok(FrameEncryptor {
            ratchet: KeyRatchet::new(base_secret)?,
            next_nonce: START_NONCE,
        })
    }

    // 💡 次に使うnonce（状態確認用）
    pub(crate) fn next_nonce(&self) -> u32 {
        self.next_nonce
    }

    // 💡 フレームを暗号化してsupplemental dataを付ける
    pub(crate) fn encrypt(
        &mut self,
        codec: FrameCodec,
        frame: &[u8],
    ) -> Result<Vec<u8>, String> {
        if codec == FrameCodec::Opus && frame == SILENCE_PACKET {
            return Ok(frame.to_vec());
        }
        if frame.is_empty() {
            return Err("空のDAVEフレームは暗号化できません。".to_string());
        }
        let ranges = codec.unencrypted_ranges(frame)?;
        let (aad, plaintext) = split_ranges(frame, &ranges)?;
        let truncated_nonce = self.next_nonce;
        let generation = truncated_nonce >> 24;
        let key = self.ratchet.key_for_generation(generation)?;
        let sealed = aes128_gcm_seal(
            &key,
            &full_nonce(truncated_nonce),
            &aad,
            &plaintext,
        )?;
        let (ciphertext, tag) =
            sealed.split_at(sealed.len() - 16);
        let mut out = interleave(frame, &ranges, ciphertext);
        // 💡 supplemental dataを組み立てる
        let mut supplemental = Vec::new();
        supplemental.extend_from_slice(&tag[..TRUNCATED_TAG_LEN]);
        write_uleb128(&mut supplemental, truncated_nonce);
        for (offset, length) in &ranges {
            write_uleb128(&mut supplemental, *offset as u32);
            write_uleb128(&mut supplemental, *length as u32);
        }
        // 💡 size自身とmagicを含む合計が255以下であること
        let supplemental_size = supplemental.len() + 1 + 2;
        if supplemental_size > 255 {
            return Err(
                "DAVE supplemental dataが255バイトを超えました。"
                    .to_string(),
            );
        }
        supplemental.push(supplemental_size as u8);
        supplemental.extend_from_slice(&SUPPLEMENTAL_MAGIC);
        out.extend_from_slice(&supplemental);
        self.next_nonce = truncated_nonce.checked_add(1).ok_or_else(|| {
            "DAVEフレームのnonceを使い切りました。epochを更新してください。"
                .to_string()
        })?;
        Ok(out)
    }
}

// 📌 フレーム受信側
pub(crate) struct FrameDecryptor {
    ratchet: KeyRatchet,
    used_nonces: HashSet<u32>,
    highest_generation: Option<u32>,
}

impl FrameDecryptor {
    // 💡 sender base secretから作る
    pub(crate) fn new(
        base_secret: &[u8],
    ) -> Result<FrameDecryptor, String> {
        Ok(FrameDecryptor {
            ratchet: KeyRatchet::new(base_secret)?,
            used_nonces: HashSet::new(),
            highest_generation: None,
        })
    }

    // 💡 フレームを復号する（nonce再使用は拒否する）
    pub(crate) fn decrypt(
        &mut self,
        frame: &[u8],
    ) -> Result<Vec<u8>, String> {
        if frame == SILENCE_PACKET {
            return Ok(frame.to_vec());
        }
        if frame.len() < TRUNCATED_TAG_LEN + 1 + 1 + 2
            || frame[frame.len() - 2..] != SUPPLEMENTAL_MAGIC
        {
            return Err(
                "DAVE supplemental dataがありません。".to_string(),
            );
        }
        let supplemental_size = frame[frame.len() - 3] as usize;
        if supplemental_size < TRUNCATED_TAG_LEN + 1 + 1 + 2
            || supplemental_size >= frame.len()
        {
            return Err(
                "DAVE supplemental dataの長さが不正です。".to_string(),
            );
        }
        let media_len = frame.len() - supplemental_size;
        let supplemental = &frame[media_len..frame.len() - 3];
        let truncated_tag = &supplemental[..TRUNCATED_TAG_LEN];
        let mut pos = TRUNCATED_TAG_LEN;
        let truncated_nonce = read_uleb128(supplemental, &mut pos)?;
        let mut ranges = Vec::new();
        while pos < supplemental.len() {
            let offset = read_uleb128(supplemental, &mut pos)? as usize;
            let length = read_uleb128(supplemental, &mut pos)? as usize;
            ranges.push((offset, length));
        }
        if self.used_nonces.contains(&truncated_nonce) {
            return Err(
                "DAVEフレームのnonceが再使用されています。".to_string(),
            );
        }
        let media = &frame[..media_len];
        let (aad, ciphertext) = split_ranges(media, &ranges)?;
        let generation = truncated_nonce >> 24;
        let key = self.ratchet.key_for_generation(generation)?;
        let nonce = full_nonce(truncated_nonce);
        // 💡 ゼロ平文の暗号化からkeystream相当を取り出して復元する
        let zeros = vec![0u8; ciphertext.len()];
        let sealed_zeros =
            aes128_gcm_seal(&key, &nonce, &aad, &zeros)?;
        let plaintext: Vec<u8> = ciphertext
            .iter()
            .zip(sealed_zeros.iter())
            .map(|(cipher, stream)| cipher ^ stream)
            .collect();
        // 💡 復元平文を暗号化し直して切り詰めタグを照合する
        let resealed =
            aes128_gcm_seal(&key, &nonce, &aad, &plaintext)?;
        let tag = &resealed[resealed.len() - 16..];
        let mut difference = 0u8;
        for index in 0..TRUNCATED_TAG_LEN {
            difference |= tag[index] ^ truncated_tag[index];
        }
        if difference != 0 {
            return Err(
                "DAVEフレームの認証タグが一致しません（改ざんまたは鍵違い）。"
                    .to_string(),
            );
        }
        self.used_nonces.insert(truncated_nonce);
        // 💡 世代が進んだら古い世代のsecretを消去する
        match self.highest_generation {
            Some(highest) if generation > highest => {
                self.ratchet
                    .erase_before(generation.saturating_sub(1));
                self.highest_generation = Some(generation);
            }
            None => {
                self.highest_generation = Some(generation);
            }
            _ => {}
        }
        Ok(interleave(media, &ranges, &plaintext))
    }
}

// 💡 表示用コードを作る（group_sizeバイトずつ剰余を取る）
pub(crate) fn displayable_code(
    input: &[u8],
    digits: usize,
    group_size: usize,
) -> Result<String, String> {
    if group_size == 0 || group_size >= 8 {
        return Err(
            "表示用コードのgroup_sizeは1以上8未満にしてください。"
                .to_string(),
        );
    }
    if digits == 0 || digits % group_size != 0 {
        return Err(
            "表示用コードの桁数はgroup_sizeの倍数にしてください。"
                .to_string(),
        );
    }
    if input.len() < digits {
        return Err(
            "表示用コードの入力が桁数より短いです。".to_string(),
        );
    }
    let modulus = 10u64.pow(group_size as u32);
    let mut groups = Vec::new();
    for chunk in input[..digits].chunks(group_size) {
        let mut value = 0u64;
        for byte in chunk {
            value = (value * 256 + *byte as u64) % modulus;
        }
        groups.push(format!("{:0width$}", value, width = group_size));
    }
    Ok(groups.join(" "))
}

// 💡 epoch authenticatorの表示用コード（30桁・5桁グループ）
pub(crate) fn epoch_authenticator_code(
    authenticator: &[u8],
) -> Result<String, String> {
    displayable_code(authenticator, 30, 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 💡 テスト用base secret
    fn base_secret() -> Vec<u8> {
        (0u8..16).collect()
    }

    // 🧪 ULEB128の往復
    #[test]
    fn uleb128_roundtrip() {
        for value in [0u32, 1, 127, 128, 16383, 16384, u32::MAX] {
            let mut encoded = Vec::new();
            write_uleb128(&mut encoded, value);
            let mut pos = 0;
            assert_eq!(read_uleb128(&encoded, &mut pos).unwrap(), value);
            assert_eq!(pos, encoded.len());
        }
    }

    // 🧪 Opusフレームの往復・改ざん検出・nonce再使用拒否
    #[test]
    fn opus_roundtrip_and_replay() {
        let mut encryptor =
            FrameEncryptor::new(&base_secret()).unwrap();
        let mut decryptor =
            FrameDecryptor::new(&base_secret()).unwrap();
        let frame = b"opus-frame-payload";
        let encrypted =
            encryptor.encrypt(FrameCodec::Opus, frame).unwrap();
        assert_eq!(&encrypted[encrypted.len() - 2..], &[0xfa, 0xfa]);
        assert_ne!(&encrypted[..frame.len()], frame);
        assert_eq!(decryptor.decrypt(&encrypted).unwrap(), frame);
        // 💡 同じフレームの再送はnonce再使用で拒否する
        assert!(decryptor.decrypt(&encrypted).is_err());
        // 💡 改ざんは認証タグで検出する
        let encrypted2 =
            encryptor.encrypt(FrameCodec::Opus, frame).unwrap();
        let mut tampered = encrypted2.clone();
        tampered[0] ^= 1;
        assert!(decryptor.decrypt(&tampered).is_err());
        assert_eq!(decryptor.decrypt(&encrypted2).unwrap(), frame);
    }

    // 🧪 VP8の非暗号化prefixが保たれる
    #[test]
    fn vp8_prefix_preserved() {
        let mut encryptor =
            FrameEncryptor::new(&base_secret()).unwrap();
        let mut decryptor =
            FrameDecryptor::new(&base_secret()).unwrap();
        let frame: Vec<u8> = (0u8..40).collect();
        let encrypted = encryptor
            .encrypt(FrameCodec::Vp8Keyframe, &frame)
            .unwrap();
        assert_eq!(&encrypted[..10], &frame[..10]);
        assert_ne!(&encrypted[10..40], &frame[10..40]);
        assert_eq!(decryptor.decrypt(&encrypted).unwrap(), frame);
        let encrypted = encryptor
            .encrypt(FrameCodec::Vp8Delta, &frame)
            .unwrap();
        assert_eq!(encrypted[0], frame[0]);
        assert_eq!(decryptor.decrypt(&encrypted).unwrap(), frame);
        // 💡 prefix以下しかないフレームは明示エラー
        assert!(encryptor
            .encrypt(FrameCodec::Vp8Keyframe, &[1, 2, 3])
            .is_err());
    }

    // 🧪 無音パケットはそのまま通る
    #[test]
    fn silence_passthrough() {
        let mut encryptor =
            FrameEncryptor::new(&base_secret()).unwrap();
        let mut decryptor =
            FrameDecryptor::new(&base_secret()).unwrap();
        assert_eq!(
            encryptor
                .encrypt(FrameCodec::Opus, &SILENCE_PACKET)
                .unwrap(),
            SILENCE_PACKET
        );
        assert_eq!(
            decryptor.decrypt(&SILENCE_PACKET).unwrap(),
            SILENCE_PACKET
        );
        assert_eq!(encryptor.next_nonce(), START_NONCE);
    }

    // 🧪 世代ごとに鍵が変わる
    #[test]
    fn generation_keys_differ() {
        let mut ratchet = KeyRatchet::new(&base_secret()).unwrap();
        let key0 = ratchet.key_for_generation(0).unwrap();
        let key1 = ratchet.key_for_generation(1).unwrap();
        let key2 = ratchet.key_for_generation(2).unwrap();
        assert_ne!(key0, key1);
        assert_ne!(key1, key2);
        assert_eq!(ratchet.key_for_generation(1).unwrap(), key1);
        ratchet.erase_before(2);
        assert!(ratchet.key_for_generation(0).is_err());
        assert_eq!(ratchet.key_for_generation(2).unwrap(), key2);
    }

    // 🧪 表示用コード
    #[test]
    fn displayable_code_format() {
        let zeros = vec![0u8; 32];
        assert_eq!(
            epoch_authenticator_code(&zeros).unwrap(),
            "00000 00000 00000 00000 00000 00000"
        );
        let mut input = vec![0u8; 32];
        input[4] = 1;
        input[9] = 2;
        assert_eq!(
            epoch_authenticator_code(&input).unwrap(),
            "00001 00002 00000 00000 00000 00000"
        );
        assert!(displayable_code(&zeros, 30, 8).is_err());
        assert!(displayable_code(&zeros[..10], 30, 5).is_err());
    }

    // 🧪 H264/H265/AV1の非暗号化範囲が保たれて往復する
    #[test]
    fn video_codec_ranges_preserved() {
        let mut encryptor =
            FrameEncryptor::new(&base_secret()).unwrap();
        let mut decryptor =
            FrameDecryptor::new(&base_secret()).unwrap();
        // 💡 H264: SPS(7)全体＋IDR(5)はstart codeとヘッダだけ
        let mut h264 = vec![0, 0, 0, 1, 0x67, 0x42, 0x00, 0x1e];
        h264.extend_from_slice(&[0, 0, 1, 0x65]);
        h264.extend_from_slice(b"idr-slice-payload-bytes");
        let encrypted =
            encryptor.encrypt(FrameCodec::H264, &h264).unwrap();
        assert_eq!(&encrypted[..8], &h264[..8]);
        assert_eq!(&encrypted[8..12], &h264[8..12]);
        assert_ne!(&encrypted[12..h264.len()], &h264[12..]);
        assert_eq!(decryptor.decrypt(&encrypted).unwrap(), h264);
        // 💡 H265: VPS(32)全体＋IDR(19)はstart codeと2バイトヘッダ
        let mut h265 = vec![0, 0, 0, 1, 0x40, 0x01, 0x0c, 0x01];
        h265.extend_from_slice(&[0, 0, 1, 0x26, 0x01]);
        h265.extend_from_slice(b"h265-slice-payload-bytes");
        let encrypted =
            encryptor.encrypt(FrameCodec::H265, &h265).unwrap();
        assert_eq!(&encrypted[..8], &h265[..8]);
        assert_eq!(&encrypted[8..13], &h265[8..13]);
        assert_ne!(&encrypted[13..h265.len()], &h265[13..]);
        assert_eq!(decryptor.decrypt(&encrypted).unwrap(), h265);
        // 💡 AV1: sequence header(1)全体＋frame(6)はヘッダとサイズ
        let mut av1 = vec![0x0a, 0x03, 0xaa, 0xbb, 0xcc];
        av1.extend_from_slice(&[0x32, 0x05]);
        av1.extend_from_slice(b"av1fr");
        let encrypted =
            encryptor.encrypt(FrameCodec::Av1, &av1).unwrap();
        assert_eq!(&encrypted[..5], &av1[..5]);
        assert_eq!(&encrypted[5..7], &av1[5..7]);
        assert_ne!(&encrypted[7..av1.len()], &av1[7..]);
        assert_eq!(decryptor.decrypt(&encrypted).unwrap(), av1);
        // 💡 形式が違うフレームは明示エラー
        assert!(encryptor
            .encrypt(FrameCodec::H264, b"not-annex-b")
            .is_err());
        assert!(encryptor
            .encrypt(FrameCodec::Av1, &[0x32, 0xff])
            .is_err());
    }
}
