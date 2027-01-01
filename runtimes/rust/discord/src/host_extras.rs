// 📌 実接続ホスト拡張（メディア実ファイル・外部コマンド）
// 💡 依存クレートを増やさず、PNG（inflate/deflate自前）・BMP・
// 💡 GIF（全フレーム）・JPEG（ベースラインDCT）・WebP
// 💡 （VP8Lロスレス、アニメーション含む）を読み書きし、
// 💡 埋め込みビットマップフォントで文字も描く。
// 💡 ロッシーWebP（VP8キーフレーム、ALPH付き含む）も復号する
// 🔐 ファイルはBotフォルダ配下の相対パスだけ（safe_local_path）
// 🔐 外部コマンドはbot宣言の許可リストだけをシェルなしで実行する

// 💡 画像の画素数上限（Python版MAX_IMAGE_PIXELSと同じ）
const MEDIA_MAX_PIXELS: usize = 16_000_000;
// 💡 添付サイズ上限（Python版MAX_ATTACHMENT_SIZEと同じ）
const MEDIA_MAX_BYTES: usize = 25_000_000;

// 💡 RGBA画像（行優先・左上原点）
#[derive(Clone)]
struct RgbaImage {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 4]>,
}

impl RgbaImage {
    // 💡 単色で埋めた画像を作る
    fn filled(width: usize, height: usize, color: [u8; 4]) -> RgbaImage {
        RgbaImage {
            width,
            height,
            pixels: vec![color; width * height],
        }
    }

    // 💡 画素を読む（範囲外は透明）
    fn get(&self, x: usize, y: usize) -> [u8; 4] {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x]
        } else {
            [0, 0, 0, 0]
        }
    }

    // 💡 画素を書く（範囲外は無視）
    fn set(&mut self, x: i64, y: i64, color: [u8; 4]) {
        if x >= 0
            && y >= 0
            && (x as usize) < self.width
            && (y as usize) < self.height
        {
            let index = y as usize * self.width + x as usize;
            self.pixels[index] = color;
        }
    }
}

// 💡 アニメーションの1フレーム（合成済み全画面と表示時間）
#[derive(Clone)]
struct MediaFrame {
    image: RgbaImage,
    delay_ms: u32,
}

// 💡 全フレーム保持の画像（静止画は1フレーム）
#[derive(Clone)]
struct AnimatedImage {
    width: usize,
    height: usize,
    frames: Vec<MediaFrame>,
    loop_count: Option<u16>,
}

impl AnimatedImage {
    // 💡 静止画を1フレームのアニメーションにする
    fn single(image: RgbaImage) -> AnimatedImage {
        AnimatedImage {
            width: image.width,
            height: image.height,
            frames: vec![MediaFrame {
                image,
                delay_ms: 0,
            }],
            loop_count: None,
        }
    }

    // 💡 先頭フレーム
    fn first(&self) -> &RgbaImage {
        &self.frames[0].image
    }
}

// 💡 フレーム数と総画素数の上限を確かめる
fn media_check_animation(
    frames: &[MediaFrame],
) -> Result<(), String> {
    let total: usize = frames
        .iter()
        .map(|frame| frame.image.width * frame.image.height)
        .sum();
    if frames.len() > 1024 || total > 32_000_000 {
        return Err(
            "アニメーションのフレームが多すぎます。".to_string()
        );
    }
    Ok(())
}

// 💡 寸法が上限内か確かめる
fn media_check_dims(width: usize, height: usize) -> Result<(), String> {
    if width == 0
        || height == 0
        || width.checked_mul(height).map_or(true, |pixels| {
            pixels > MEDIA_MAX_PIXELS
        })
    {
        return Err("画像の大きさが上限を超えています。".to_string());
    }
    Ok(())
}

// 📌 CRC32・Adler32（PNG / zlib用）
// 💡 CRC32（IEEE）を計算する
fn media_crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xffff_ffff;
    for byte in data {
        crc ^= *byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

// 💡 Adler32を計算する
fn media_adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5552) {
        for byte in chunk {
            a += *byte as u32;
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    (b << 16) | a
}

// 📌 inflate（zlib / deflate復号）
// 💡 ビット読み取り（LSB優先）
struct InflateBits<'a> {
    data: &'a [u8],
    pos: usize,
    bit: u32,
}

impl<'a> InflateBits<'a> {
    // 💡 nビット読む
    fn read(&mut self, count: u32) -> Result<u32, String> {
        let mut value = 0u32;
        for shift in 0..count {
            let byte = self.data.get(self.pos).ok_or_else(|| {
                "圧縮データが途中で終わっています。".to_string()
            })?;
            if (byte >> self.bit) & 1 == 1 {
                value |= 1 << shift;
            }
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.pos += 1;
            }
        }
        Ok(value)
    }

    // 💡 バイト境界へそろえる
    fn align(&mut self) {
        if self.bit != 0 {
            self.bit = 0;
            self.pos += 1;
        }
    }
}

// 💡 正準Huffman表（puff方式の復号）
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    // 💡 コード長一覧から表を作る
    fn new(lengths: &[u8]) -> Result<Huffman, String> {
        let mut counts = [0u16; 16];
        for length in lengths {
            if *length > 15 {
                return Err("圧縮データが壊れています。".to_string());
            }
            counts[*length as usize] += 1;
        }
        if counts[0] as usize == lengths.len() {
            // 💡 空の表（距離コードが1件も無い等）は許す
            return Ok(Huffman {
                counts,
                symbols: Vec::new(),
            });
        }
        // 💡 過不足のあるコードを弾く
        let mut left: i32 = 1;
        for length in 1..16 {
            left <<= 1;
            left -= counts[length] as i32;
            if left < 0 {
                return Err("圧縮データが壊れています。".to_string());
            }
        }
        let mut offsets = [0u16; 16];
        for length in 1..15 {
            offsets[length + 1] =
                offsets[length] + counts[length];
        }
        let mut symbols =
            vec![0u16; lengths.len() - counts[0] as usize];
        for (symbol, length) in lengths.iter().enumerate() {
            if *length != 0 {
                symbols[offsets[*length as usize] as usize] =
                    symbol as u16;
                offsets[*length as usize] += 1;
            }
        }
        Ok(Huffman { counts, symbols })
    }

    // 💡 1シンボル復号する
    fn decode(
        &self,
        bits: &mut InflateBits<'_>,
    ) -> Result<u16, String> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for length in 1..16 {
            code |= bits.read(1)? as i32;
            let count = self.counts[length] as i32;
            if code - count < first {
                let at = (index + (code - first)) as usize;
                return self.symbols.get(at).copied().ok_or_else(
                    || "圧縮データが壊れています。".to_string(),
                );
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("圧縮データが壊れています。".to_string())
    }
}

// 💡 長さコードの基準値と追加ビット数
const INFLATE_LENGTHS: [(usize, u32); 29] = [
    (3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0),
    (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2),
    (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3),
    (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5),
    (163, 5), (195, 5), (227, 5), (258, 0),
];
// 💡 距離コードの基準値と追加ビット数
const INFLATE_DISTANCES: [(usize, u32); 30] = [
    (1, 0), (2, 0), (3, 0), (4, 0), (5, 1), (7, 1), (9, 2),
    (13, 2), (17, 3), (25, 3), (33, 4), (49, 4), (65, 5),
    (97, 5), (129, 6), (193, 6), (257, 7), (385, 7), (513, 8),
    (769, 8), (1025, 9), (1537, 9), (2049, 10), (3073, 10),
    (4097, 11), (6145, 11), (8193, 12), (12289, 12),
    (16385, 13), (24577, 13),
];

// 💡 Huffman符号化ブロックを展開する
fn inflate_block(
    bits: &mut InflateBits<'_>,
    lit: &Huffman,
    dist: &Huffman,
    out: &mut Vec<u8>,
    limit: usize,
) -> Result<(), String> {
    loop {
        let symbol = lit.decode(bits)?;
        match symbol {
            0..=255 => {
                out.push(symbol as u8);
                if out.len() > limit {
                    return Err(
                        "画像の大きさが上限を超えています。"
                            .to_string(),
                    );
                }
            }
            256 => return Ok(()),
            257..=285 => {
                let (base, extra) =
                    INFLATE_LENGTHS[(symbol - 257) as usize];
                let length = base + bits.read(extra)? as usize;
                let dist_symbol = dist.decode(bits)?;
                if dist_symbol > 29 {
                    return Err(
                        "圧縮データが壊れています。".to_string()
                    );
                }
                let (dist_base, dist_extra) =
                    INFLATE_DISTANCES[dist_symbol as usize];
                let distance =
                    dist_base + bits.read(dist_extra)? as usize;
                if distance > out.len() {
                    return Err(
                        "圧縮データが壊れています。".to_string()
                    );
                }
                if out.len() + length > limit {
                    return Err(
                        "画像の大きさが上限を超えています。"
                            .to_string(),
                    );
                }
                let start = out.len() - distance;
                for offset in 0..length {
                    let byte = out[start + offset];
                    out.push(byte);
                }
            }
            _ => {
                return Err("圧縮データが壊れています。".to_string())
            }
        }
    }
}

// 💡 deflate列を上限付きで展開する
fn inflate(data: &[u8], limit: usize) -> Result<Vec<u8>, String> {
    let mut bits = InflateBits {
        data,
        pos: 0,
        bit: 0,
    };
    let mut out: Vec<u8> = Vec::new();
    loop {
        let last = bits.read(1)? == 1;
        match bits.read(2)? {
            0 => {
                bits.align();
                let header = data
                    .get(bits.pos..bits.pos + 4)
                    .ok_or_else(|| {
                        "圧縮データが途中で終わっています。"
                            .to_string()
                    })?;
                let length =
                    u16::from_le_bytes([header[0], header[1]])
                        as usize;
                let inverse =
                    u16::from_le_bytes([header[2], header[3]]);
                if length as u16 != !inverse {
                    return Err(
                        "圧縮データが壊れています。".to_string()
                    );
                }
                bits.pos += 4;
                let chunk = data
                    .get(bits.pos..bits.pos + length)
                    .ok_or_else(|| {
                        "圧縮データが途中で終わっています。"
                            .to_string()
                    })?;
                if out.len() + length > limit {
                    return Err(
                        "画像の大きさが上限を超えています。"
                            .to_string(),
                    );
                }
                out.extend_from_slice(chunk);
                bits.pos += length;
            }
            1 => {
                let mut lit_lengths = [8u8; 288];
                for item in lit_lengths.iter_mut().take(256).skip(144)
                {
                    *item = 9;
                }
                for item in lit_lengths.iter_mut().take(280).skip(256)
                {
                    *item = 7;
                }
                let lit = Huffman::new(&lit_lengths)?;
                let dist = Huffman::new(&[5u8; 30])?;
                inflate_block(&mut bits, &lit, &dist, &mut out, limit)?;
            }
            2 => {
                let lit_count = bits.read(5)? as usize + 257;
                let dist_count = bits.read(5)? as usize + 1;
                let code_count = bits.read(4)? as usize + 4;
                const ORDER: [usize; 19] = [
                    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12,
                    3, 13, 2, 14, 1, 15,
                ];
                let mut code_lengths = [0u8; 19];
                for index in 0..code_count {
                    code_lengths[ORDER[index]] = bits.read(3)? as u8;
                }
                let code_table = Huffman::new(&code_lengths)?;
                let total = lit_count + dist_count;
                let mut lengths: Vec<u8> = Vec::with_capacity(total);
                while lengths.len() < total {
                    let symbol = code_table.decode(&mut bits)?;
                    match symbol {
                        0..=15 => lengths.push(symbol as u8),
                        16 => {
                            let repeat =
                                bits.read(2)? as usize + 3;
                            let previous =
                                *lengths.last().ok_or_else(|| {
                                    "圧縮データが壊れています。"
                                        .to_string()
                                })?;
                            if lengths.len() + repeat > total {
                                return Err(
                                    "圧縮データが壊れています。"
                                        .to_string(),
                                );
                            }
                            lengths.extend(
                                std::iter::repeat(previous)
                                    .take(repeat),
                            );
                        }
                        17 => {
                            let repeat =
                                bits.read(3)? as usize + 3;
                            if lengths.len() + repeat > total {
                                return Err(
                                    "圧縮データが壊れています。"
                                        .to_string(),
                                );
                            }
                            lengths.extend(
                                std::iter::repeat(0).take(repeat),
                            );
                        }
                        18 => {
                            let repeat =
                                bits.read(7)? as usize + 11;
                            if lengths.len() + repeat > total {
                                return Err(
                                    "圧縮データが壊れています。"
                                        .to_string(),
                                );
                            }
                            lengths.extend(
                                std::iter::repeat(0).take(repeat),
                            );
                        }
                        _ => {
                            return Err(
                                "圧縮データが壊れています。"
                                    .to_string(),
                            )
                        }
                    }
                }
                if lengths[256] == 0 {
                    return Err(
                        "圧縮データが壊れています。".to_string()
                    );
                }
                let lit = Huffman::new(&lengths[..lit_count])?;
                let dist = Huffman::new(&lengths[lit_count..])?;
                inflate_block(&mut bits, &lit, &dist, &mut out, limit)?;
            }
            _ => return Err("圧縮データが壊れています。".to_string()),
        }
        if last {
            return Ok(out);
        }
    }
}

// 💡 zlib列を上限付きで展開し、Adler32も確かめる
fn zlib_inflate(
    data: &[u8],
    limit: usize,
) -> Result<Vec<u8>, String> {
    if data.len() < 6 {
        return Err("圧縮データが壊れています。".to_string());
    }
    let (cmf, flg) = (data[0], data[1]);
    if cmf & 0x0f != 8 || ((cmf as u32) << 8 | flg as u32) % 31 != 0
    {
        return Err("圧縮データが壊れています。".to_string());
    }
    if flg & 0x20 != 0 {
        return Err(
            "このPNGは加工できません（辞書付き圧縮）。".to_string()
        );
    }
    let out = inflate(&data[2..data.len() - 4], limit)?;
    let expected = u32::from_be_bytes([
        data[data.len() - 4],
        data[data.len() - 3],
        data[data.len() - 2],
        data[data.len() - 1],
    ]);
    if media_adler32(&out) != expected {
        return Err("圧縮データが壊れています。".to_string());
    }
    Ok(out)
}

// 📌 deflate符号化（固定Huffman＋貪欲LZ77）
// 💡 ビット書き込み（LSB優先、Huffman符号は反転して書く）
struct DeflateBits {
    out: Vec<u8>,
    current: u32,
    used: u32,
}

impl DeflateBits {
    // 💡 下位ビットから書く
    fn write(&mut self, value: u32, count: u32) {
        self.current |= value << self.used;
        self.used += count;
        while self.used >= 8 {
            self.out.push((self.current & 0xff) as u8);
            self.current >>= 8;
            self.used -= 8;
        }
    }

    // 💡 Huffman符号を書く（符号は最上位ビットから）
    fn write_code(&mut self, code: u32, count: u32) {
        let mut reversed = 0u32;
        for shift in 0..count {
            if (code >> shift) & 1 == 1 {
                reversed |= 1 << (count - 1 - shift);
            }
        }
        self.write(reversed, count);
    }

    // 💡 残りを吐き出す
    fn finish(mut self) -> Vec<u8> {
        if self.used > 0 {
            self.out.push((self.current & 0xff) as u8);
        }
        self.out
    }
}

// 💡 固定Huffmanのリテラル・長さ符号
fn deflate_lit_code(symbol: u16) -> (u32, u32) {
    match symbol {
        0..=143 => (0x30 + symbol as u32, 8),
        144..=255 => (0x190 + (symbol as u32 - 144), 9),
        256..=279 => (symbol as u32 - 256, 7),
        _ => (0xc0 + (symbol as u32 - 280), 8),
    }
}

// 💡 deflate列へ圧縮する（単一の最終ブロック）
fn deflate(data: &[u8]) -> Vec<u8> {
    let mut bits = DeflateBits {
        out: Vec::new(),
        current: 0,
        used: 0,
    };
    bits.write(1, 1);
    bits.write(1, 2);
    // 💡 3バイト列の直近位置を連鎖で引く
    let mut heads: HashMap<u32, i64> = HashMap::new();
    let mut previous: Vec<i64> = vec![-1; data.len()];
    let key_at = |pos: usize| -> u32 {
        ((data[pos] as u32) << 16)
            | ((data[pos + 1] as u32) << 8)
            | data[pos + 2] as u32
    };
    let mut pos = 0usize;
    while pos < data.len() {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;
        if pos + 3 <= data.len() {
            let mut candidate =
                heads.get(&key_at(pos)).copied().unwrap_or(-1);
            let mut tries = 0;
            while candidate >= 0 && tries < 32 {
                let start = candidate as usize;
                let distance = pos - start;
                if distance > 32768 {
                    break;
                }
                let max_len = (data.len() - pos).min(258);
                let mut length = 0usize;
                while length < max_len
                    && data[start + length] == data[pos + length]
                {
                    length += 1;
                }
                if length >= 3 && length > best_len {
                    best_len = length;
                    best_dist = distance;
                    if length >= max_len {
                        break;
                    }
                }
                candidate = previous[start];
                tries += 1;
            }
        }
        if best_len >= 3 {
            let symbol = if best_len == 258 {
                285
            } else {
                let mut found = 257u16;
                for (index, (base, _)) in
                    INFLATE_LENGTHS.iter().enumerate()
                {
                    if best_len >= *base {
                        found = 257 + index as u16;
                    }
                }
                found
            };
            let (code, count) = deflate_lit_code(symbol);
            bits.write_code(code, count);
            let (base, extra) =
                INFLATE_LENGTHS[(symbol - 257) as usize];
            if extra > 0 {
                bits.write((best_len - base) as u32, extra);
            }
            let mut dist_symbol = 0u16;
            for (index, (base, _)) in
                INFLATE_DISTANCES.iter().enumerate()
            {
                if best_dist >= *base {
                    dist_symbol = index as u16;
                }
            }
            bits.write_code(dist_symbol as u32, 5);
            let (dist_base, dist_extra) =
                INFLATE_DISTANCES[dist_symbol as usize];
            if dist_extra > 0 {
                bits.write((best_dist - dist_base) as u32, dist_extra);
            }
            // 💡 一致区間の位置も索引へ入れてから区間末尾へ進む
            let match_end = pos + best_len;
            let index_end =
                match_end.min(data.len().saturating_sub(2));
            while pos < index_end {
                let key = key_at(pos);
                previous[pos] =
                    heads.get(&key).copied().unwrap_or(-1);
                heads.insert(key, pos as i64);
                pos += 1;
            }
            pos = match_end;
        } else {
            let (code, count) = deflate_lit_code(data[pos] as u16);
            bits.write_code(code, count);
            if pos + 3 <= data.len() {
                let key = key_at(pos);
                previous[pos] =
                    heads.get(&key).copied().unwrap_or(-1);
                heads.insert(key, pos as i64);
            }
            pos += 1;
        }
    }
    let (code, count) = deflate_lit_code(256);
    bits.write_code(code, count);
    bits.finish()
}

// 💡 zlib列へ圧縮する
fn zlib_deflate(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x9c];
    out.extend_from_slice(&deflate(data));
    out.extend_from_slice(&media_adler32(data).to_be_bytes());
    out
}

// 📌 PNG読み書き
// 💡 PNGチャンクを足す
fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    let mut crc_data = Vec::with_capacity(4 + body.len());
    crc_data.extend_from_slice(kind);
    crc_data.extend_from_slice(body);
    out.extend_from_slice(&media_crc32(&crc_data).to_be_bytes());
}

// 💡 RGBA画像をPNGへ符号化する
fn png_encode(image: &RgbaImage) -> Vec<u8> {
    let mut raw =
        Vec::with_capacity(image.height * (1 + image.width * 4));
    for y in 0..image.height {
        raw.push(0);
        for x in 0..image.width {
            raw.extend_from_slice(&image.get(x, y));
        }
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend_from_slice(&(image.width as u32).to_be_bytes());
    header.extend_from_slice(&(image.height as u32).to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]);
    png_chunk(&mut out, b"IHDR", &header);
    png_chunk(&mut out, b"IDAT", &zlib_deflate(&raw));
    png_chunk(&mut out, b"IEND", &[]);
    out
}

// 💡 PNGの寸法だけ読む
fn png_size(data: &[u8]) -> Option<(usize, usize)> {
    if data.len() < 24 || !data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return None;
    }
    let width = u32::from_be_bytes([
        data[16], data[17], data[18], data[19],
    ]) as usize;
    let height = u32::from_be_bytes([
        data[20], data[21], data[22], data[23],
    ]) as usize;
    Some((width, height))
}

// 💡 PNGをRGBAへ復号する（インタレース・各種ビット深度対応）
fn png_decode(data: &[u8]) -> Result<RgbaImage, String> {
    if !data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("PNG ファイルではありません。".to_string());
    }
    let (mut width, mut height) = (0usize, 0usize);
    let (mut bit_depth, mut color_type, mut interlace) = (0u8, 0u8, 0u8);
    let mut palette: Vec<[u8; 3]> = Vec::new();
    let mut transparency: Vec<u8> = Vec::new();
    let mut trans_gray: Option<u16> = None;
    let mut trans_rgb: Option<[u16; 3]> = None;
    let mut compressed: Vec<u8> = Vec::new();
    let mut pos = 8usize;
    while pos + 8 <= data.len() {
        let length = u32::from_be_bytes([
            data[pos],
            data[pos + 1],
            data[pos + 2],
            data[pos + 3],
        ]) as usize;
        let kind = &data[pos + 4..pos + 8];
        let body = data.get(pos + 8..pos + 8 + length).ok_or_else(
            || "PNG ファイルが壊れています。".to_string(),
        )?;
        let crc_at = pos + 8 + length;
        let stored_crc = data
            .get(crc_at..crc_at + 4)
            .map(|bytes| {
                u32::from_be_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3],
                ])
            })
            .ok_or_else(|| {
                "PNG ファイルが壊れています。".to_string()
            })?;
        let mut crc_data = Vec::with_capacity(4 + length);
        crc_data.extend_from_slice(kind);
        crc_data.extend_from_slice(body);
        if media_crc32(&crc_data) != stored_crc {
            return Err("PNG ファイルが壊れています。".to_string());
        }
        match kind {
            b"IHDR" => {
                if body.len() < 13 {
                    return Err(
                        "PNG ファイルが壊れています。".to_string()
                    );
                }
                width = u32::from_be_bytes([
                    body[0], body[1], body[2], body[3],
                ]) as usize;
                height = u32::from_be_bytes([
                    body[4], body[5], body[6], body[7],
                ]) as usize;
                bit_depth = body[8];
                color_type = body[9];
                interlace = body[12];
                if body[10] != 0 || body[11] != 0 || interlace > 1 {
                    return Err(
                        "このPNGは加工できません。".to_string()
                    );
                }
            }
            b"PLTE" => {
                for chunk in body.chunks_exact(3) {
                    palette.push([chunk[0], chunk[1], chunk[2]]);
                }
            }
            b"tRNS" => match color_type {
                3 => transparency = body.to_vec(),
                0 if body.len() >= 2 => {
                    trans_gray =
                        Some(u16::from_be_bytes([body[0], body[1]]));
                }
                2 if body.len() >= 6 => {
                    trans_rgb = Some([
                        u16::from_be_bytes([body[0], body[1]]),
                        u16::from_be_bytes([body[2], body[3]]),
                        u16::from_be_bytes([body[4], body[5]]),
                    ]);
                }
                _ => {}
            },
            b"IDAT" => compressed.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        pos = crc_at + 4;
    }
    media_check_dims(width, height)?;
    let channels = match color_type {
        0 => 1,
        2 => 3,
        3 => 1,
        4 => 2,
        6 => 4,
        _ => {
            return Err(
                "このPNGは加工できません（色形式）。".to_string()
            )
        }
    };
    let depth_ok = match color_type {
        0 => matches!(bit_depth, 1 | 2 | 4 | 8 | 16),
        3 => matches!(bit_depth, 1 | 2 | 4 | 8),
        _ => matches!(bit_depth, 8 | 16),
    };
    if !depth_ok {
        return Err(
            "このPNGは加工できません（ビット深度）。".to_string()
        );
    }
    // 💡 Adam7のパス（開始・間隔）。非インタレースは1パス
    let passes: &[(usize, usize, usize, usize)] = if interlace == 1 {
        &[
            (0, 0, 8, 8),
            (4, 0, 8, 8),
            (0, 4, 4, 8),
            (2, 0, 4, 4),
            (0, 2, 2, 4),
            (1, 0, 2, 2),
            (0, 1, 1, 2),
        ]
    } else {
        &[(0, 0, 1, 1)]
    };
    let bits_per_pixel = channels * bit_depth as usize;
    let mut expected = 0usize;
    for (x_start, y_start, x_step, y_step) in passes {
        let pass_w = width.saturating_sub(*x_start).div_ceil(*x_step);
        let pass_h =
            height.saturating_sub(*y_start).div_ceil(*y_step);
        if pass_w == 0 || pass_h == 0 {
            continue;
        }
        let stride = (pass_w * bits_per_pixel).div_ceil(8);
        expected += pass_h * (1 + stride);
    }
    let raw = zlib_inflate(&compressed, expected)?;
    if raw.len() < expected {
        return Err("PNG ファイルが壊れています。".to_string());
    }
    let mut image = RgbaImage::filled(width, height, [0, 0, 0, 0]);
    let bytes_per_pixel = bits_per_pixel.div_ceil(8).max(1);
    let mut offset = 0usize;
    for (x_start, y_start, x_step, y_step) in passes {
        let pass_w = width.saturating_sub(*x_start).div_ceil(*x_step);
        let pass_h =
            height.saturating_sub(*y_start).div_ceil(*y_step);
        if pass_w == 0 || pass_h == 0 {
            continue;
        }
        let stride = (pass_w * bits_per_pixel).div_ceil(8);
        let mut previous = vec![0u8; stride];
        for pass_y in 0..pass_h {
            let filter = raw[offset];
            let mut line =
                raw[offset + 1..offset + 1 + stride].to_vec();
            offset += 1 + stride;
            for index in 0..stride {
                let left = if index >= bytes_per_pixel {
                    line[index - bytes_per_pixel]
                } else {
                    0
                };
                let up = previous[index];
                let up_left = if index >= bytes_per_pixel {
                    previous[index - bytes_per_pixel]
                } else {
                    0
                };
                line[index] = match filter {
                    0 => line[index],
                    1 => line[index].wrapping_add(left),
                    2 => line[index].wrapping_add(up),
                    3 => line[index].wrapping_add(
                        ((left as u16 + up as u16) / 2) as u8,
                    ),
                    4 => {
                        let guess = left as i32 + up as i32
                            - up_left as i32;
                        let distances = [
                            (guess - left as i32).abs(),
                            (guess - up as i32).abs(),
                            (guess - up_left as i32).abs(),
                        ];
                        let predictor = if distances[0] <= distances[1]
                            && distances[0] <= distances[2]
                        {
                            left
                        } else if distances[1] <= distances[2] {
                            up
                        } else {
                            up_left
                        };
                        line[index].wrapping_add(predictor)
                    }
                    _ => {
                        return Err(
                            "PNG ファイルが壊れています。".to_string()
                        )
                    }
                };
            }
            // 💡 標本を取り出す（低ビット深度は詰め込み）
            let sample = |pixel: usize, channel: usize| -> u16 {
                let bit_pos =
                    pixel * bits_per_pixel + channel * bit_depth as usize;
                match bit_depth {
                    16 => {
                        let at = bit_pos / 8;
                        u16::from_be_bytes([line[at], line[at + 1]])
                    }
                    8 => line[bit_pos / 8] as u16,
                    depth => {
                        let byte = line[bit_pos / 8];
                        let shift = 8 - depth - (bit_pos % 8) as u8;
                        ((byte >> shift) & ((1u16 << depth) - 1) as u8)
                            as u16
                    }
                }
            };
            let scale = |value: u16| -> u8 {
                match bit_depth {
                    16 => (value >> 8) as u8,
                    8 => value as u8,
                    1 => {
                        if value == 0 {
                            0
                        } else {
                            255
                        }
                    }
                    2 => (value * 85) as u8,
                    _ => (value * 17) as u8,
                }
            };
            for pass_x in 0..pass_w {
                let color = match color_type {
                    0 => {
                        let gray = sample(pass_x, 0);
                        let alpha = if trans_gray == Some(gray) {
                            0
                        } else {
                            255
                        };
                        let value = scale(gray);
                        [value, value, value, alpha]
                    }
                    2 => {
                        let rgb = [
                            sample(pass_x, 0),
                            sample(pass_x, 1),
                            sample(pass_x, 2),
                        ];
                        let alpha = if trans_rgb == Some(rgb) {
                            0
                        } else {
                            255
                        };
                        [scale(rgb[0]), scale(rgb[1]), scale(rgb[2]), alpha]
                    }
                    3 => {
                        let index = sample(pass_x, 0) as usize;
                        let rgb = palette
                            .get(index)
                            .copied()
                            .unwrap_or([0, 0, 0]);
                        let alpha = transparency
                            .get(index)
                            .copied()
                            .unwrap_or(255);
                        [rgb[0], rgb[1], rgb[2], alpha]
                    }
                    4 => {
                        let value = scale(sample(pass_x, 0));
                        [value, value, value, scale(sample(pass_x, 1))]
                    }
                    _ => [
                        scale(sample(pass_x, 0)),
                        scale(sample(pass_x, 1)),
                        scale(sample(pass_x, 2)),
                        scale(sample(pass_x, 3)),
                    ],
                };
                image.set(
                    (x_start + pass_x * x_step) as i64,
                    (y_start + pass_y * y_step) as i64,
                    color,
                );
            }
            previous = line;
        }
    }
    Ok(image)
}

// 📌 BMP読み書き（無圧縮のみ）
// 💡 BMPの寸法だけ読む
fn bmp_size(data: &[u8]) -> Option<(usize, usize)> {
    if data.len() < 26 || !data.starts_with(b"BM") {
        return None;
    }
    let width = i32::from_le_bytes([
        data[18], data[19], data[20], data[21],
    ]);
    let height = i32::from_le_bytes([
        data[22], data[23], data[24], data[25],
    ]);
    if width <= 0 || height == 0 {
        return None;
    }
    Some((width as usize, height.unsigned_abs() as usize))
}

// 💡 BMPをRGBAへ復号する（1/4/8/24/32ビット・無圧縮）
fn bmp_decode(data: &[u8]) -> Result<RgbaImage, String> {
    let bad = || "BMP ファイルが読めませんでした。".to_string();
    if data.len() < 54 || !data.starts_with(b"BM") {
        return Err(bad());
    }
    let data_offset = u32::from_le_bytes([
        data[10], data[11], data[12], data[13],
    ]) as usize;
    let header_size = u32::from_le_bytes([
        data[14], data[15], data[16], data[17],
    ]) as usize;
    if header_size < 40 {
        return Err(
            "このBMPは加工できません（古い形式）。".to_string()
        );
    }
    let width_raw = i32::from_le_bytes([
        data[18], data[19], data[20], data[21],
    ]);
    let height_raw = i32::from_le_bytes([
        data[22], data[23], data[24], data[25],
    ]);
    let planes =
        u16::from_le_bytes([data[26], data[27]]);
    let depth =
        u16::from_le_bytes([data[28], data[29]]) as usize;
    let compression = u32::from_le_bytes([
        data[30], data[31], data[32], data[33],
    ]);
    if width_raw <= 0 || height_raw == 0 || planes != 1 {
        return Err(bad());
    }
    if compression != 0 {
        return Err(
            "圧縮BMP（RLE等）は加工できません。".to_string()
        );
    }
    if !matches!(depth, 1 | 4 | 8 | 24 | 32) {
        return Err(format!(
            "{}ビットBMPは加工できません。",
            depth
        ));
    }
    let width = width_raw as usize;
    let height = height_raw.unsigned_abs() as usize;
    media_check_dims(width, height)?;
    let top_down = height_raw < 0;
    let colors_used = if data.len() >= 50 {
        u32::from_le_bytes([data[46], data[47], data[48], data[49]])
            as usize
    } else {
        0
    };
    let palette_count = if depth <= 8 {
        if colors_used == 0 {
            1usize << depth
        } else {
            colors_used
        }
    } else {
        0
    };
    let palette_at = 14 + header_size;
    let mut palette: Vec<[u8; 4]> = Vec::new();
    for index in 0..palette_count {
        let at = palette_at + index * 4;
        let entry = data.get(at..at + 4).ok_or_else(bad)?;
        palette.push([entry[2], entry[1], entry[0], 255]);
    }
    let stride = ((width * depth + 31) / 32) * 4;
    let mut image = RgbaImage::filled(width, height, [0, 0, 0, 255]);
    for row in 0..height {
        let source_row = if top_down { row } else { height - 1 - row };
        let at = data_offset + source_row * stride;
        let line = data.get(at..at + stride).ok_or_else(bad)?;
        for x in 0..width {
            let color = match depth {
                32 => {
                    let p = &line[x * 4..x * 4 + 4];
                    // 💡 alphaが全て0の32ビットBMPは不透明として扱う
                    [p[2], p[1], p[0], p[3]]
                }
                24 => {
                    let p = &line[x * 3..x * 3 + 3];
                    [p[2], p[1], p[0], 255]
                }
                8 => palette
                    .get(line[x] as usize)
                    .copied()
                    .unwrap_or([0, 0, 0, 255]),
                4 => {
                    let byte = line[x / 2];
                    let index = if x % 2 == 0 {
                        byte >> 4
                    } else {
                        byte & 0x0f
                    };
                    palette
                        .get(index as usize)
                        .copied()
                        .unwrap_or([0, 0, 0, 255])
                }
                _ => {
                    let byte = line[x / 8];
                    let index = (byte >> (7 - (x % 8))) & 1;
                    palette
                        .get(index as usize)
                        .copied()
                        .unwrap_or([0, 0, 0, 255])
                }
            };
            image.set(x as i64, row as i64, color);
        }
    }
    if depth == 32
        && image.pixels.iter().all(|pixel| pixel[3] == 0)
    {
        for pixel in image.pixels.iter_mut() {
            pixel[3] = 255;
        }
    }
    Ok(image)
}

// 💡 RGBA画像を24ビットBMPへ符号化する（alphaは落ちる）
fn bmp_encode(image: &RgbaImage) -> Vec<u8> {
    let stride = ((image.width * 24 + 31) / 32) * 4;
    let data_size = stride * image.height;
    let mut out = Vec::with_capacity(54 + data_size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + data_size) as u32).to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(image.width as i32).to_le_bytes());
    out.extend_from_slice(&(image.height as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(data_size as u32).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for row in (0..image.height).rev() {
        let start = out.len();
        for x in 0..image.width {
            let pixel = image.get(x, row);
            out.extend_from_slice(&[pixel[2], pixel[1], pixel[0]]);
        }
        while out.len() - start < stride {
            out.push(0);
        }
    }
    out
}

// 📌 GIF読み書き（全フレーム・遅延・ループ保持）
// 💡 GIFの寸法だけ読む
fn gif_size(data: &[u8]) -> Option<(usize, usize)> {
    if data.len() < 10
        || !(data.starts_with(b"GIF87a")
            || data.starts_with(b"GIF89a"))
    {
        return None;
    }
    Some((
        u16::from_le_bytes([data[6], data[7]]) as usize,
        u16::from_le_bytes([data[8], data[9]]) as usize,
    ))
}

// 💡 GIFのLZW列を展開する
fn gif_lzw_decode(
    min_code: usize,
    data: &[u8],
    limit: usize,
) -> Result<Vec<u8>, String> {
    let bad = || "GIF ファイルが壊れています。".to_string();
    if !(2..=8).contains(&min_code) {
        return Err(bad());
    }
    let clear = 1usize << min_code;
    let end = clear + 1;
    let mut table: Vec<Vec<u8>> = Vec::new();
    let reset = |table: &mut Vec<Vec<u8>>| {
        table.clear();
        for index in 0..clear {
            table.push(vec![index as u8]);
        }
        table.push(Vec::new());
        table.push(Vec::new());
    };
    reset(&mut table);
    let mut code_size = min_code + 1;
    let (mut bit_pos, mut previous): (usize, Option<Vec<u8>>) =
        (0, None);
    let mut out: Vec<u8> = Vec::new();
    loop {
        let byte_pos = bit_pos / 8;
        if byte_pos >= data.len() {
            break;
        }
        let mut code = 0usize;
        for shift in 0..code_size {
            let at = bit_pos + shift;
            if at / 8 >= data.len() {
                return Err(bad());
            }
            if (data[at / 8] >> (at % 8)) & 1 == 1 {
                code |= 1 << shift;
            }
        }
        bit_pos += code_size;
        if code == clear {
            reset(&mut table);
            code_size = min_code + 1;
            previous = None;
            continue;
        }
        if code == end {
            break;
        }
        let entry = if code < table.len() && !table[code].is_empty()
        {
            table[code].clone()
        } else if code == table.len() {
            let prev = previous.as_ref().ok_or_else(bad)?;
            let mut entry = prev.clone();
            entry.push(prev[0]);
            entry
        } else {
            return Err(bad());
        };
        if out.len() + entry.len() > limit {
            return Err(
                "画像の大きさが上限を超えています。".to_string()
            );
        }
        out.extend_from_slice(&entry);
        if let Some(prev) = &previous {
            if table.len() < 4096 {
                let mut added = prev.clone();
                added.push(entry[0]);
                table.push(added);
                if table.len() == (1usize << code_size)
                    && code_size < 12
                {
                    code_size += 1;
                }
            }
        }
        previous = Some(entry);
    }
    Ok(out)
}

// 💡 GIFを全フレーム復号する（処分方法を反映して合成済みで返す）
fn gif_decode_all(data: &[u8]) -> Result<AnimatedImage, String> {
    let bad = || "GIF ファイルが読めませんでした。".to_string();
    let (width, height) = gif_size(data).ok_or_else(bad)?;
    media_check_dims(width, height)?;
    let packed = data[10];
    let mut pos = 13usize;
    let mut global_palette: Vec<[u8; 3]> = Vec::new();
    if packed & 0x80 != 0 {
        let count = 1usize << ((packed & 0x07) + 1);
        for index in 0..count {
            let at = pos + index * 3;
            let entry = data.get(at..at + 3).ok_or_else(bad)?;
            global_palette.push([entry[0], entry[1], entry[2]]);
        }
        pos += count * 3;
    }
    // 💡 次フレームへ効く図形制御（遅延・処分・透明色）
    let mut delay_ms = 0u32;
    let mut disposal = 0u8;
    let mut transparent: Option<usize> = None;
    let mut loop_count: Option<u16> = None;
    let mut canvas = RgbaImage::filled(width, height, [0, 0, 0, 0]);
    let mut previous_canvas: Option<RgbaImage> = None;
    let mut pending_disposal: Option<(u8, usize, usize, usize, usize)> =
        None;
    let mut frames: Vec<MediaFrame> = Vec::new();
    while pos < data.len() {
        match data[pos] {
            0x3b => break,
            0x21 => {
                let label = *data.get(pos + 1).ok_or_else(bad)?;
                pos += 2;
                let mut first_block = true;
                loop {
                    let size =
                        *data.get(pos).ok_or_else(bad)? as usize;
                    pos += 1;
                    if size == 0 {
                        break;
                    }
                    let block =
                        data.get(pos..pos + size).ok_or_else(bad)?;
                    if label == 0xf9 && size >= 4 {
                        disposal = (block[0] >> 2) & 0x07;
                        delay_ms = u16::from_le_bytes([
                            block[1], block[2],
                        ]) as u32
                            * 10;
                        transparent = if block[0] & 1 != 0 {
                            Some(block[3] as usize)
                        } else {
                            None
                        };
                    } else if label == 0xff
                        && first_block
                        && size >= 11
                        && (&block[..8] == b"NETSCAPE"
                            || &block[..8] == b"ANIMEXTS")
                    {
                        // 💡 繰り返し回数は次の副ブロックで読む
                        loop_count = Some(0);
                    } else if label == 0xff
                        && loop_count == Some(0)
                        && size >= 3
                        && block[0] == 1
                    {
                        loop_count = Some(u16::from_le_bytes([
                            block[1], block[2],
                        ]));
                    }
                    first_block = false;
                    pos += size;
                }
            }
            0x2c => {
                // 💡 前フレームの処分を反映してから描く
                if let Some((method, left, top, w, h)) =
                    pending_disposal.take()
                {
                    match method {
                        2 => {
                            for y in top..top + h {
                                for x in left..left + w {
                                    canvas.set(
                                        x as i64,
                                        y as i64,
                                        [0, 0, 0, 0],
                                    );
                                }
                            }
                        }
                        3 => {
                            if let Some(saved) =
                                previous_canvas.take()
                            {
                                canvas = saved;
                            }
                        }
                        _ => {}
                    }
                }
                let header =
                    data.get(pos + 1..pos + 10).ok_or_else(bad)?;
                let left =
                    u16::from_le_bytes([header[0], header[1]])
                        as usize;
                let top =
                    u16::from_le_bytes([header[2], header[3]])
                        as usize;
                let frame_w =
                    u16::from_le_bytes([header[4], header[5]])
                        as usize;
                let frame_h =
                    u16::from_le_bytes([header[6], header[7]])
                        as usize;
                let frame_packed = header[8];
                pos += 10;
                let mut palette = global_palette.clone();
                if frame_packed & 0x80 != 0 {
                    palette.clear();
                    let count =
                        1usize << ((frame_packed & 0x07) + 1);
                    for index in 0..count {
                        let at = pos + index * 3;
                        let entry =
                            data.get(at..at + 3).ok_or_else(bad)?;
                        palette.push([entry[0], entry[1], entry[2]]);
                    }
                    pos += count * 3;
                }
                let min_code =
                    *data.get(pos).ok_or_else(bad)? as usize;
                pos += 1;
                let mut compressed: Vec<u8> = Vec::new();
                loop {
                    let size =
                        *data.get(pos).ok_or_else(bad)? as usize;
                    pos += 1;
                    if size == 0 {
                        break;
                    }
                    compressed.extend_from_slice(
                        data.get(pos..pos + size).ok_or_else(bad)?,
                    );
                    pos += size;
                }
                media_check_dims(frame_w.max(1), frame_h.max(1))?;
                let indices = gif_lzw_decode(
                    min_code,
                    &compressed,
                    frame_w * frame_h,
                )?;
                if indices.len() < frame_w * frame_h {
                    return Err(bad());
                }
                if disposal == 3 {
                    previous_canvas = Some(canvas.clone());
                }
                // 💡 インタレース行順を戻す
                let row_order: Vec<usize> =
                    if frame_packed & 0x40 != 0 {
                        let mut order = Vec::new();
                        for (start, step) in
                            [(0, 8), (4, 8), (2, 4), (1, 2)]
                        {
                            let mut row = start;
                            while row < frame_h {
                                order.push(row);
                                row += step;
                            }
                        }
                        order
                    } else {
                        (0..frame_h).collect()
                    };
                for (source_row, dest_row) in
                    row_order.iter().enumerate()
                {
                    for x in 0..frame_w {
                        let index =
                            indices[source_row * frame_w + x]
                                as usize;
                        if transparent == Some(index) {
                            continue;
                        }
                        let rgb = palette
                            .get(index)
                            .copied()
                            .unwrap_or([0, 0, 0]);
                        canvas.set(
                            (left + x) as i64,
                            (top + dest_row) as i64,
                            [rgb[0], rgb[1], rgb[2], 255],
                        );
                    }
                }
                frames.push(MediaFrame {
                    image: canvas.clone(),
                    delay_ms,
                });
                media_check_animation(&frames)?;
                pending_disposal =
                    Some((disposal, left, top, frame_w, frame_h));
                // 💡 図形制御は次フレーム用に初期化する
                delay_ms = 0;
                disposal = 0;
                transparent = None;
            }
            _ => return Err(bad()),
        }
    }
    if frames.is_empty() {
        return Err(bad());
    }
    Ok(AnimatedImage {
        width,
        height,
        frames,
        loop_count,
    })
}

// 💡 GIFをRGBAへ復号する（先頭フレーム）
fn gif_decode(data: &[u8]) -> Result<RgbaImage, String> {
    Ok(gif_decode_all(data)?.frames.remove(0).image)
}

// 💡 RGBA画像を256色パレットと索引列へ減色する
// 💡 半透明は透明枠へ寄せ、不透明色が256色を超えたら3-3-2bit格子
fn gif_quantize(image: &RgbaImage) -> (Vec<[u8; 3]>, Vec<u8>, bool) {
    let mut palette: Vec<[u8; 3]> = Vec::new();
    let mut exact: HashMap<[u8; 3], u8> = HashMap::new();
    let has_transparent =
        image.pixels.iter().any(|pixel| pixel[3] < 128);
    if has_transparent {
        palette.push([0, 0, 0]);
    }
    let mut overflow = false;
    for pixel in &image.pixels {
        if pixel[3] < 128 {
            continue;
        }
        let rgb = [pixel[0], pixel[1], pixel[2]];
        if !exact.contains_key(&rgb) {
            if palette.len() >= 256 {
                overflow = true;
                break;
            }
            exact.insert(rgb, palette.len() as u8);
            palette.push(rgb);
        }
    }
    let indices: Vec<u8> = if overflow {
        palette.clear();
        if has_transparent {
            palette.push([0, 0, 0]);
        }
        // 💡 透明枠を除いた255色を3-3-2bit格子で埋める
        let offset = palette.len();
        for index in 0..(256 - offset) {
            let value = index as u32;
            palette.push([
                ((value >> 5) & 7) as u8 * 36,
                ((value >> 2) & 7) as u8 * 36,
                (value & 3) as u8 * 85,
            ]);
        }
        image
            .pixels
            .iter()
            .map(|pixel| {
                if pixel[3] < 128 {
                    0
                } else {
                    let value = (((pixel[0] >> 5) as usize) << 5)
                        | (((pixel[1] >> 5) as usize) << 2)
                        | ((pixel[2] >> 6) as usize);
                    (offset + value.min(255 - offset)) as u8
                }
            })
            .collect()
    } else {
        image
            .pixels
            .iter()
            .map(|pixel| {
                if pixel[3] < 128 {
                    0
                } else {
                    exact[&[pixel[0], pixel[1], pixel[2]]]
                }
            })
            .collect()
    };
    while palette.len() < 256 {
        palette.push([0, 0, 0]);
    }
    (palette, indices, has_transparent)
}

// 💡 索引列をGIFのLZW列へ符号化する（最小コード8bit）
fn gif_lzw_encode(indices: &[u8]) -> Vec<u8> {
    let mut compressed: Vec<u8> = Vec::new();
    let (mut current, mut used) = (0u32, 0u32);
    let mut code_size = 9u32;
    let mut table: HashMap<(u16, u8), u16> = HashMap::new();
    let mut next_code = 258u16;
    let write_code = |code: u16,
                      size: u32,
                      compressed: &mut Vec<u8>,
                      current: &mut u32,
                      used: &mut u32| {
        *current |= (code as u32) << *used;
        *used += size;
        while *used >= 8 {
            compressed.push((*current & 0xff) as u8);
            *current >>= 8;
            *used -= 8;
        }
    };
    write_code(
        256,
        code_size,
        &mut compressed,
        &mut current,
        &mut used,
    );
    if !indices.is_empty() {
        let mut prefix = indices[0] as u16;
        for next in &indices[1..] {
            if let Some(code) = table.get(&(prefix, *next)) {
                prefix = *code;
                continue;
            }
            write_code(
                prefix,
                code_size,
                &mut compressed,
                &mut current,
                &mut used,
            );
            if next_code < 4096 {
                table.insert((prefix, *next), next_code);
                next_code += 1;
                if next_code - 1 == (1u16 << code_size)
                    && code_size < 12
                {
                    code_size += 1;
                }
            } else {
                write_code(
                    256,
                    code_size,
                    &mut compressed,
                    &mut current,
                    &mut used,
                );
                table.clear();
                next_code = 258;
                code_size = 9;
            }
            prefix = *next as u16;
        }
        write_code(
            prefix,
            code_size,
            &mut compressed,
            &mut current,
            &mut used,
        );
    }
    write_code(
        257,
        code_size,
        &mut compressed,
        &mut current,
        &mut used,
    );
    if used > 0 {
        compressed.push((current & 0xff) as u8);
    }
    compressed
}

// 💡 アニメーションGIFへ符号化する（全フレーム・遅延・ループ）
fn gif_encode_animated(animation: &AnimatedImage) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"GIF89a");
    out.extend_from_slice(&(animation.width as u16).to_le_bytes());
    out.extend_from_slice(&(animation.height as u16).to_le_bytes());
    // 💡 全体パレットは持たず、フレームごとの局所パレットを使う
    out.extend_from_slice(&[0x70, 0, 0]);
    if animation.frames.len() > 1 {
        if let Some(loop_count) = animation.loop_count {
            out.extend_from_slice(b"\x21\xff\x0bNETSCAPE2.0\x03\x01");
            out.extend_from_slice(&loop_count.to_le_bytes());
            out.push(0);
        }
    }
    for frame in &animation.frames {
        let (palette, indices, has_transparent) =
            gif_quantize(&frame.image);
        // 💡 図形制御（遅延・透明・処分）
        // 💡 合成済み全画面フレームなので、透明があれば背景へ戻す
        let disposal: u8 = if has_transparent { 2 } else { 1 };
        let delay_cs =
            ((frame.delay_ms + 5) / 10).min(u16::MAX as u32) as u16;
        out.extend_from_slice(&[
            0x21,
            0xf9,
            4,
            (disposal << 2) | u8::from(has_transparent),
        ]);
        out.extend_from_slice(&delay_cs.to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out.push(0x2c);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(
            &(frame.image.width as u16).to_le_bytes(),
        );
        out.extend_from_slice(
            &(frame.image.height as u16).to_le_bytes(),
        );
        out.push(0x87);
        for rgb in &palette {
            out.extend_from_slice(rgb);
        }
        out.push(8);
        let compressed = gif_lzw_encode(&indices);
        for chunk in compressed.chunks(255) {
            out.push(chunk.len() as u8);
            out.extend_from_slice(chunk);
        }
        out.push(0);
    }
    out.push(0x3b);
    out
}

// 💡 RGBA画像をGIFへ符号化する（256色へ減色、半透明は透明化）
fn gif_encode(image: &RgbaImage) -> Vec<u8> {
    gif_encode_animated(&AnimatedImage::single(image.clone()))
}

// 📌 JPEG読み書き（DCT・ロスレス自前コーデック）
// 💡 復号はSOF0/SOF1（逐次DCT）とSOF2（プログレッシブ、
// 💡 スペクトル選択・逐次近似の全スキャン）、SOF3（ロスレス
// 💡 予測、予測子1〜7・ポイント変換）に対応し、精度は
// 💡 2〜16bit（12bit含む、8bitへ換算して描く）、
// 💡 グレースケール・YCbCr・RGB・CMYK/YCCK、任意の標本化率、
// 💡 リスタートマーカーを読む。算術符号（SOF9〜11）と階層型
// 💡 （SOF5〜7・13〜15、DHP/EXP）は、統計モデルと差分フレーム
// 💡 の検証用符号化器が手元になく正しさを確かめられないため、
// 💡 誤復号を避けて明示エラーにする
// 💡 符号化は品質90・4:2:0のベースラインで、alphaは落とす
// 💡 （Python版のconvert("RGB")と同じ）

// 💡 JPEGのジグザグ走査順
const JPEG_ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19,
    26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42,
    49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

// 💡 JPEGのSOFから寸法を読む
fn jpeg_size(data: &[u8]) -> Option<(usize, usize)> {
    if data.len() < 4 || !data.starts_with(&[0xff, 0xd8]) {
        return None;
    }
    let mut pos = 2usize;
    while pos + 4 <= data.len() {
        if data[pos] != 0xff {
            return None;
        }
        let marker = data[pos + 1];
        if marker == 0xd9 || marker == 0xda {
            return None;
        }
        if (0xd0..=0xd7).contains(&marker) || marker == 0x01 {
            pos += 2;
            continue;
        }
        let length =
            u16::from_be_bytes([data[pos + 2], data[pos + 3]])
                as usize;
        if length < 2 || pos + 2 + length > data.len() {
            return None;
        }
        if matches!(
            marker,
            0xc0 | 0xc1 | 0xc2 | 0xc3 | 0xc5 | 0xc6 | 0xc7 | 0xc9
                | 0xca | 0xcb | 0xcd | 0xce | 0xcf
        ) && length >= 7
        {
            let height = u16::from_be_bytes([
                data[pos + 5],
                data[pos + 6],
            ]) as usize;
            let width = u16::from_be_bytes([
                data[pos + 7],
                data[pos + 8],
            ]) as usize;
            return Some((width, height));
        }
        pos += 2 + length;
    }
    None
}

// 💡 JPEG用Huffman表（正準符号）
#[derive(Clone)]
struct JpegHuff {
    counts: [u16; 16],
    symbols: Vec<u8>,
    min_code: [i32; 16],
    max_code: [i32; 16],
    value_ptr: [usize; 16],
}

impl JpegHuff {
    // 💡 コード長ごとの個数と記号列から表を作る
    fn new(counts: [u16; 16], symbols: Vec<u8>) -> JpegHuff {
        let mut min_code = [0i32; 16];
        let mut max_code = [-1i32; 16];
        let mut value_ptr = [0usize; 16];
        let (mut code, mut index) = (0i32, 0usize);
        for len in 0..16 {
            if counts[len] > 0 {
                value_ptr[len] = index;
                min_code[len] = code;
                index += counts[len] as usize;
                code += counts[len] as i32;
                max_code[len] = code - 1;
            }
            code <<= 1;
        }
        JpegHuff {
            counts,
            symbols,
            min_code,
            max_code,
            value_ptr,
        }
    }

    // 💡 符号化用の記号→(コード,長さ)表を作る
    fn encode_table(&self) -> [(u32, u32); 256] {
        let mut table = [(0u32, 0u32); 256];
        let (mut code, mut index) = (0u32, 0usize);
        for len in 0..16 {
            for _ in 0..self.counts[len] {
                table[self.symbols[index] as usize] =
                    (code, len as u32 + 1);
                code += 1;
                index += 1;
            }
            code <<= 1;
        }
        table
    }
}

// 💡 JPEGエントロピー列のビット読み手（FF00詰めとマーカー処理）
struct JpegBitReader<'a> {
    data: &'a [u8],
    pos: usize,
    acc: u32,
    bits: u32,
    marker: Option<u8>,
}

impl<'a> JpegBitReader<'a> {
    // 💡 読み手を作る
    fn new(data: &'a [u8], pos: usize) -> JpegBitReader<'a> {
        JpegBitReader {
            data,
            pos,
            acc: 0,
            bits: 0,
            marker: None,
        }
    }

    // 💡 1ビット読む（マーカー到達後は1で埋める）
    fn bit(&mut self) -> u32 {
        if self.bits == 0 {
            self.acc = 0xff;
            self.bits = 8;
            if self.marker.is_none() && self.pos < self.data.len() {
                let byte = self.data[self.pos];
                if byte == 0xff {
                    // 💡 FFの連続は詰め物として読み飛ばす
                    let mut next = self.pos + 1;
                    while next < self.data.len()
                        && self.data[next] == 0xff
                    {
                        next += 1;
                    }
                    if next < self.data.len() {
                        let marker = self.data[next];
                        if marker == 0 {
                            self.pos = next + 1;
                        } else {
                            self.marker = Some(marker);
                            self.pos = next + 1;
                            return 1;
                        }
                    } else {
                        self.pos = next;
                    }
                } else {
                    self.acc = byte as u32;
                    self.pos += 1;
                }
            }
        }
        self.bits -= 1;
        (self.acc >> self.bits) & 1
    }

    // 💡 nビットを符号なしで読む
    fn receive(&mut self, count: u32) -> i32 {
        let mut value = 0i32;
        for _ in 0..count {
            value = (value << 1) | self.bit() as i32;
        }
        value
    }

    // 💡 Huffman記号を1つ読む
    fn decode(&mut self, table: &JpegHuff) -> Option<u8> {
        let mut code = self.bit() as i32;
        for len in 0..16 {
            if table.max_code[len] >= 0
                && code <= table.max_code[len]
            {
                let index = table.value_ptr[len]
                    + (code - table.min_code[len]) as usize;
                return table.symbols.get(index).copied();
            }
            code = (code << 1) | self.bit() as i32;
        }
        None
    }

    // 💡 スキャン終端の次マーカー位置を返す
    fn end_position(&self) -> usize {
        if self.marker.is_some() {
            return self.pos.saturating_sub(2);
        }
        // 💡 末尾の詰めビットを読み飛ばしてマーカーを探す
        let mut at = self.pos;
        while at + 1 < self.data.len() {
            if self.data[at] == 0xff
                && self.data[at + 1] != 0
                && self.data[at + 1] != 0xff
            {
                return at;
            }
            at += 1;
        }
        self.data.len()
    }

    // 💡 リスタート境界でマーカーを確かめてビット位置を捨てる
    fn restart(&mut self, expected: u8) -> Result<(), String> {
        self.bits = 0;
        if self.marker.is_none() {
            // 💡 まだ読んでいないマーカーを探す
            while self.pos + 1 < self.data.len() {
                if self.data[self.pos] == 0xff
                    && self.data[self.pos + 1] != 0
                    && self.data[self.pos + 1] != 0xff
                {
                    self.marker = Some(self.data[self.pos + 1]);
                    self.pos += 2;
                    break;
                }
                self.pos += 1;
            }
        }
        match self.marker.take() {
            Some(marker) if marker == expected => Ok(()),
            _ => Err("JPEG ファイルが壊れています。".to_string()),
        }
    }
}

// 💡 JPEGの成分1つ分
struct JpegComponent {
    id: u8,
    h: usize,
    v: usize,
    quant: usize,
    dc_table: usize,
    ac_table: usize,
    dc_pred: i32,
    sample_w: usize,
    sample_h: usize,
    plane_w: usize,
    plane: Vec<u8>,
    // 💡 ロスレス用（元の精度のサンプル面。DCTでは空）
    samples: Vec<i32>,
    // 💡 プログレッシブ・拡張逐次用（ジグザグ順の量子化係数）
    blocks_x: usize,
    coeffs: Vec<[i32; 64]>,
}

// 💡 逆DCTの余弦表
fn jpeg_cos_table() -> [[f64; 8]; 8] {
    let mut table = [[0.0f64; 8]; 8];
    for (u, row) in table.iter_mut().enumerate() {
        for (x, slot) in row.iter_mut().enumerate() {
            *slot = ((2 * x + 1) as f64 * u as f64
                * std::f64::consts::PI
                / 16.0)
                .cos();
        }
    }
    table
}

// 💡 精度precisionのサンプル値を8bitへ換算する
fn jpeg_scale_sample(value: f64, precision: u32) -> u8 {
    if precision == 8 {
        return value.round().clamp(0.0, 255.0) as u8;
    }
    let max = ((1u32 << precision) - 1) as f64;
    (value.clamp(0.0, max) * 255.0 / max)
        .round()
        .clamp(0.0, 255.0) as u8
}

// 💡 8x8ブロックを逆DCTして成分面へ書く（面は8bit換算済み）
fn jpeg_idct_block(
    coeffs: &[i32; 64],
    cos: &[[f64; 8]; 8],
    plane: &mut [u8],
    plane_w: usize,
    block_x: usize,
    block_y: usize,
    precision: u32,
) {
    // 💡 行方向の1次元逆DCT
    let mut tmp = [0.0f64; 64];
    for y in 0..8 {
        for x in 0..8 {
            let mut sum = 0.0;
            for u in 0..8 {
                let cu = if u == 0 {
                    std::f64::consts::FRAC_1_SQRT_2
                } else {
                    1.0
                };
                sum += cu * coeffs[y * 8 + u] as f64 * cos[u][x];
            }
            tmp[y * 8 + x] = sum * 0.5;
        }
    }
    // 💡 列方向の1次元逆DCTとレベルシフト
    for y in 0..8 {
        for x in 0..8 {
            let mut sum = 0.0;
            for v in 0..8 {
                let cv = if v == 0 {
                    std::f64::consts::FRAC_1_SQRT_2
                } else {
                    1.0
                };
                sum += cv * tmp[v * 8 + x] * cos[v][y];
            }
            // 💡 レベルシフトは2^(精度-1)（12bitでは2048）
            let level = (1u32 << (precision - 1)) as f64;
            let value = sum * 0.5 + level;
            let px = block_x * 8 + x;
            let py = block_y * 8 + y;
            if px < plane_w && py * plane_w + px < plane.len() {
                plane[py * plane_w + px] =
                    jpeg_scale_sample(value, precision);
            }
        }
    }
}

// 💡 逐次DCTのブロック1つ分を復号する（係数はジグザグ順・
// 💡 量子化前の値で返す）
fn jpeg_decode_block(
    reader: &mut JpegBitReader,
    dc: &JpegHuff,
    ac: &JpegHuff,
    dc_pred: &mut i32,
    coeffs: &mut [i32; 64],
) -> Result<(), String> {
    let bad = || "JPEG ファイルが壊れています。".to_string();
    *coeffs = [0; 64];
    let size = reader.decode(dc).ok_or_else(bad)? as u32;
    if size > 24 {
        return Err(bad());
    }
    let diff = if size == 0 {
        0
    } else {
        let value = reader.receive(size);
        if value < (1 << (size - 1)) {
            value - ((1 << size) - 1)
        } else {
            value
        }
    };
    *dc_pred += diff;
    coeffs[0] = *dc_pred;
    let mut index = 1usize;
    while index < 64 {
        let run_size = reader.decode(ac).ok_or_else(bad)?;
        let run = (run_size >> 4) as usize;
        let size = (run_size & 0x0f) as u32;
        if size == 0 {
            if run != 15 {
                break;
            }
            index += 16;
            continue;
        }
        index += run;
        if index >= 64 || size > 24 {
            return Err(bad());
        }
        let value = reader.receive(size);
        let value = if value < (1 << (size - 1)) {
            value - ((1 << size) - 1)
        } else {
            value
        };
        coeffs[index] = value;
        index += 1;
    }
    Ok(())
}

// 💡 プログレッシブDCスキャンのブロック1つ分（初回・精細化）
fn jpeg_decode_dc_progressive(
    reader: &mut JpegBitReader,
    dc: &JpegHuff,
    dc_pred: &mut i32,
    coeffs: &mut [i32; 64],
    ah: u32,
    al: u32,
) -> Result<(), String> {
    let bad = || "JPEG ファイルが壊れています。".to_string();
    if ah == 0 {
        let size = reader.decode(dc).ok_or_else(bad)? as u32;
        if size > 24 {
            return Err(bad());
        }
        let diff = if size == 0 {
            0
        } else {
            let value = reader.receive(size);
            if value < (1 << (size - 1)) {
                value - ((1 << size) - 1)
            } else {
                value
            }
        };
        *dc_pred += diff;
        coeffs[0] = *dc_pred << al;
    } else if reader.bit() == 1 {
        // 💡 精細化は対象ビットを立てる（2の補数でそのまま効く）
        coeffs[0] |= 1 << al;
    }
    Ok(())
}

// 💡 プログレッシブAC初回スキャンのブロック1つ分
// 💡 （EOBRUNはスキャン全体で引き継ぐ）
#[allow(clippy::too_many_arguments)]
fn jpeg_decode_ac_first(
    reader: &mut JpegBitReader,
    ac: &JpegHuff,
    coeffs: &mut [i32; 64],
    ss: usize,
    se: usize,
    al: u32,
    eobrun: &mut usize,
) -> Result<(), String> {
    let bad = || "JPEG ファイルが壊れています。".to_string();
    if *eobrun > 0 {
        *eobrun -= 1;
        return Ok(());
    }
    let mut index = ss;
    while index <= se {
        let run_size = reader.decode(ac).ok_or_else(bad)?;
        let run = (run_size >> 4) as usize;
        let size = run_size & 0x0f;
        if size == 0 {
            if run < 15 {
                *eobrun = 1usize << run;
                if run > 0 {
                    *eobrun += reader.receive(run as u32) as usize;
                }
                *eobrun -= 1;
                break;
            }
            index += 16;
            continue;
        }
        if size > 24 {
            return Err(bad());
        }
        // 💡 係数はAlビット落とした値の大きさカテゴリで届く
        let value = reader.receive(size as u32);
        let value = if value < (1 << (size - 1)) {
            value - ((1 << size) - 1)
        } else {
            value
        };
        index += run;
        if index > se {
            return Err(bad());
        }
        coeffs[index] = value << al;
        index += 1;
    }
    Ok(())
}

// 💡 既存係数1つへ精細化ビットを反映する
fn jpeg_correct_coeff(
    reader: &mut JpegBitReader,
    coeff: &mut i32,
    al: u32,
) {
    if *coeff != 0
        && reader.bit() == 1
        && *coeff & (1 << al) == 0
    {
        if *coeff > 0 {
            *coeff += 1 << al;
        } else {
            *coeff -= 1 << al;
        }
    }
}

// 💡 プログレッシブAC精細化スキャンのブロック1つ分
// 💡 （既存係数の補正ビットと新規係数を走査順に読む）
#[allow(clippy::too_many_arguments)]
fn jpeg_decode_ac_refine(
    reader: &mut JpegBitReader,
    ac: &JpegHuff,
    coeffs: &mut [i32; 64],
    ss: usize,
    se: usize,
    al: u32,
    eobrun: &mut usize,
) -> Result<(), String> {
    let bad = || "JPEG ファイルが壊れています。".to_string();
    if *eobrun > 0 {
        *eobrun -= 1;
        for coeff in coeffs.iter_mut().take(se + 1).skip(ss) {
            jpeg_correct_coeff(reader, coeff, al);
        }
        return Ok(());
    }
    let mut index = ss;
    while index <= se {
        let run_size = reader.decode(ac).ok_or_else(bad)?;
        let run = (run_size >> 4) as usize;
        let size = run_size & 0x0f;
        if size == 0 {
            if run < 15 {
                // 💡 EOBRUN開始。残りの既存係数はこの場で補正する
                *eobrun = 1usize << run;
                if run > 0 {
                    *eobrun += reader.receive(run as u32) as usize;
                }
                for coeff in
                    coeffs.iter_mut().take(se + 1).skip(index)
                {
                    jpeg_correct_coeff(reader, coeff, al);
                }
                *eobrun -= 1;
                return Ok(());
            }
            // 💡 ZRL: ゼロ係数を16個飛ばす（既存係数は補正する）
            let mut skip = 16usize;
            while skip > 0 {
                if index > se {
                    return Err(bad());
                }
                if coeffs[index] != 0 {
                    jpeg_correct_coeff(
                        reader,
                        &mut coeffs[index],
                        al,
                    );
                } else {
                    skip -= 1;
                }
                index += 1;
            }
            continue;
        }
        if size != 1 {
            return Err(bad());
        }
        let sign = reader.bit();
        let value = if sign == 1 { 1 << al } else { -(1 << al) };
        // 💡 ゼロ係数をrun個飛ばした位置へ新規係数を置く
        let mut skip = run;
        loop {
            if index > se {
                return Err(bad());
            }
            if coeffs[index] != 0 {
                jpeg_correct_coeff(reader, &mut coeffs[index], al);
            } else if skip == 0 {
                coeffs[index] = value;
                index += 1;
                break;
            } else {
                skip -= 1;
            }
            index += 1;
        }
    }
    Ok(())
}

// 💡 成分面を双線形補間で標本化する
fn jpeg_sample(
    component: &JpegComponent,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> f64 {
    let sample_w = component.sample_w;
    let sample_h = component.sample_h;
    let fx = (x as f64 + 0.5) * component.sample_w as f64
        / width as f64
        - 0.5;
    let fy = (y as f64 + 0.5) * component.sample_h as f64
        / height as f64
        - 0.5;
    let x0 = fx.floor().clamp(0.0, (sample_w - 1) as f64) as usize;
    let y0 = fy.floor().clamp(0.0, (sample_h - 1) as f64) as usize;
    let x1 = (x0 + 1).min(sample_w - 1);
    let y1 = (y0 + 1).min(sample_h - 1);
    let tx = (fx - x0 as f64).clamp(0.0, 1.0);
    let ty = (fy - y0 as f64).clamp(0.0, 1.0);
    let at = |px: usize, py: usize| {
        component.plane[py * component.plane_w + px] as f64
    };
    (at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx) * (1.0 - ty)
        + (at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx) * ty
}

// 💡 係数バッファから成分面を作る（逆量子化＋逆DCT）
fn jpeg_finish_planes(
    components: &mut [JpegComponent],
    quant_tables: &[Option<[i32; 64]>; 4],
    precision: u32,
    lossless: bool,
    rct: bool,
) -> Result<(), String> {
    let bad = || "JPEG ファイルが読めませんでした。".to_string();
    let cos = jpeg_cos_table();
    if rct {
        // 💡 可逆色変換（Y=(R+2G+B)/4、U=B-G+256、V=R-G+256）
        // 💡 を戻して成分面へRGBを直接書く
        let count = components[0].samples.len();
        for at in 0..count {
            let y = components[0].samples[at];
            let u = components[1].samples[at] - 256;
            let v = components[2].samples[at] - 256;
            let g = y - ((u + v) >> 2);
            components[0].plane[at] =
                (v + g).clamp(0, 255) as u8;
            components[1].plane[at] = g.clamp(0, 255) as u8;
            components[2].plane[at] =
                (u + g).clamp(0, 255) as u8;
        }
        return Ok(());
    }
    for component in components.iter_mut() {
        if lossless {
            // 💡 ロスレス面を8bitへ換算する。ffmpegのljpegは
            // 💡 8bit入力でも精度9と書き、値は8bit範囲のまま
            // 💡 なので、その形だけ換算せずそのまま使う
            let ffmpeg_9bit = precision == 9
                && component
                    .samples
                    .iter()
                    .all(|value| (0..=255).contains(value));
            for (slot, value) in component
                .plane
                .iter_mut()
                .zip(component.samples.iter())
            {
                *slot = if ffmpeg_9bit {
                    *value as u8
                } else {
                    jpeg_scale_sample(*value as f64, precision)
                };
            }
            continue;
        }
        if component.coeffs.is_empty() {
            continue;
        }
        let quant = quant_tables
            .get(component.quant)
            .and_then(|t| t.as_ref())
            .ok_or_else(bad)?;
        let blocks_y = component.coeffs.len() / component.blocks_x;
        for by in 0..blocks_y {
            for bx in 0..component.blocks_x {
                let raw =
                    component.coeffs[by * component.blocks_x + bx];
                let mut coeffs = [0i32; 64];
                for (index, value) in raw.iter().enumerate() {
                    coeffs[JPEG_ZIGZAG[index]] =
                        value * quant[JPEG_ZIGZAG[index]];
                }
                let plane_w = component.plane_w;
                jpeg_idct_block(
                    &coeffs,
                    &cos,
                    &mut component.plane,
                    plane_w,
                    bx,
                    by,
                    precision,
                );
            }
        }
    }
    Ok(())
}

// 💡 成分面を色変換してRGBAへ
fn jpeg_render(
    width: usize,
    height: usize,
    components: &[JpegComponent],
    adobe_transform: Option<u8>,
) -> Result<RgbaImage, String> {
    let bad = || "JPEG ファイルが読めませんでした。".to_string();
    let mut image = RgbaImage::filled(width, height, [0, 0, 0, 255]);
    let ids: Vec<u8> = components.iter().map(|c| c.id).collect();
    for y in 0..height {
        for x in 0..width {
            let sample = |index: usize| {
                jpeg_sample(&components[index], x, y, width, height)
            };
            let clamp = |value: f64| {
                value.round().clamp(0.0, 255.0) as u8
            };
            let pixel = match components.len() {
                1 => {
                    let gray = clamp(sample(0));
                    [gray, gray, gray, 255]
                }
                3 => {
                    let (a, b, c) = (sample(0), sample(1), sample(2));
                    if adobe_transform == Some(0)
                        || ids == [b'R', b'G', b'B']
                    {
                        [clamp(a), clamp(b), clamp(c), 255]
                    } else {
                        [
                            clamp(a + 1.402 * (c - 128.0)),
                            clamp(
                                a - 0.34414 * (b - 128.0)
                                    - 0.71414 * (c - 128.0),
                            ),
                            clamp(a + 1.772 * (b - 128.0)),
                            255,
                        ]
                    }
                }
                4 => {
                    let (a, b, c, k) =
                        (sample(0), sample(1), sample(2), sample(3));
                    if adobe_transform == Some(2) {
                        // 💡 YCCK: YCbCrへ戻してからKを掛ける
                        let r = a + 1.402 * (c - 128.0);
                        let g = a - 0.34414 * (b - 128.0)
                            - 0.71414 * (c - 128.0);
                        let bl = a + 1.772 * (b - 128.0);
                        [
                            clamp(r * k / 255.0),
                            clamp(g * k / 255.0),
                            clamp(bl * k / 255.0),
                            255,
                        ]
                    } else {
                        // 💡 CMYK（Adobe形式は反転して格納）
                        let (c, m, yv, k) =
                            if adobe_transform == Some(0) {
                                (
                                    255.0 - a,
                                    255.0 - b,
                                    255.0 - c,
                                    255.0 - k,
                                )
                            } else {
                                (a, b, c, k)
                            };
                        [
                            clamp((255.0 - c) * (255.0 - k) / 255.0),
                            clamp((255.0 - m) * (255.0 - k) / 255.0),
                            clamp((255.0 - yv) * (255.0 - k) / 255.0),
                            255,
                        ]
                    }
                }
                _ => return Err(bad()),
            };
            image.set(x as i64, y as i64, pixel);
        }
    }
    Ok(image)
}

// 💡 JPEGをRGBAへ復号する（逐次・プログレッシブ・ロスレス）
fn jpeg_decode(data: &[u8]) -> Result<RgbaImage, String> {
    let bad = || "JPEG ファイルが読めませんでした。".to_string();
    if !data.starts_with(&[0xff, 0xd8]) {
        return Err(bad());
    }
    let mut quant_tables: [Option<[i32; 64]>; 4] = [None; 4];
    let mut dc_tables: [Option<JpegHuff>; 4] =
        [None, None, None, None];
    let mut ac_tables: [Option<JpegHuff>; 4] =
        [None, None, None, None];
    let mut restart_interval = 0usize;
    let mut adobe_transform: Option<u8> = None;
    // 💡 (幅, 高さ, 成分, プログレッシブ, ロスレス, 精度)
    let mut frame: Option<(
        usize,
        usize,
        Vec<JpegComponent>,
        bool,
        bool,
        u32,
    )> = None;
    let mut scanned = false;
    let mut pos = 2usize;
    loop {
        // 💡 マーカーを探す（詰め物のFFは読み飛ばす）
        if pos + 1 >= data.len() || data[pos] != 0xff {
            // 💡 スキャン済みならEOI欠落でも描画する
            if scanned {
                break;
            }
            return Err(bad());
        }
        let mut marker = data[pos + 1];
        while marker == 0xff {
            pos += 1;
            if pos + 1 >= data.len() {
                return Err(bad());
            }
            marker = data[pos + 1];
        }
        pos += 2;
        match marker {
            0xd9 => break,
            0x01 | 0xd0..=0xd8 => continue,
            0xda => {
                // 💡 SOS: スキャン開始。ここからエントロピー列を読む
                let (
                    width,
                    height,
                    components,
                    progressive,
                    lossless,
                    precision,
                ) = frame.as_mut().ok_or_else(bad)?;
                let (width, height, progressive, lossless, precision) = (
                    *width,
                    *height,
                    *progressive,
                    *lossless,
                    *precision,
                );
                let length = u16::from_be_bytes([
                    *data.get(pos).ok_or_else(bad)?,
                    *data.get(pos + 1).ok_or_else(bad)?,
                ]) as usize;
                let header = data
                    .get(pos + 2..pos + length)
                    .ok_or_else(bad)?;
                let scan_count =
                    *header.first().ok_or_else(bad)? as usize;
                if scan_count == 0
                    || scan_count > components.len()
                    || header.len() < 1 + scan_count * 2 + 3
                {
                    return Err(bad());
                }
                let mut scan: Vec<usize> = Vec::new();
                for index in 0..scan_count {
                    let id = header[1 + index * 2];
                    let tables = header[2 + index * 2];
                    let component = components
                        .iter_mut()
                        .find(|c| c.id == id)
                        .ok_or_else(bad)?;
                    component.dc_table = (tables >> 4) as usize;
                    component.ac_table = (tables & 0x0f) as usize;
                    component.dc_pred = 0;
                    scan.push(
                        components
                            .iter()
                            .position(|c| c.id == id)
                            .ok_or_else(bad)?,
                    );
                }
                let tail = &header[1 + scan_count * 2..];
                let (ss, se) = (tail[0] as usize, tail[1] as usize);
                let (ah, al) =
                    ((tail[2] >> 4) as u32, (tail[2] & 0x0f) as u32);
                if lossless {
                    // 💡 Ss=予測子1〜7、Al=ポイント変換
                    if !(1..=7).contains(&ss)
                        || se != 0
                        || ah != 0
                        || al >= precision
                    {
                        return Err(bad());
                    }
                } else if progressive {
                    // 💡 DCは複数成分可、ACは単一成分のみ
                    if ss == 0 {
                        if se != 0 {
                            return Err(bad());
                        }
                    } else if scan.len() != 1 || ss > se || se > 63 {
                        return Err(bad());
                    }
                    if ah > 15 || al > 15 {
                        return Err(bad());
                    }
                } else if ss != 0 || se != 63 || ah != 0 || al != 0 {
                    return Err(
                        "このJPEGは加工できません\
                         （逐次DCT以外）。PNG・GIF・BMPへ変換するか、\
                         Python版（Pillow）を使ってください。"
                            .to_string(),
                    );
                }
                let mut reader =
                    JpegBitReader::new(data, pos + length);
                let h_max = components
                    .iter()
                    .map(|c| c.h)
                    .max()
                    .unwrap_or(1);
                let v_max = components
                    .iter()
                    .map(|c| c.v)
                    .max()
                    .unwrap_or(1);
                // 💡 MCU（非インターリーブ時はブロック、ロスレス
                // 💡 ではサンプル）の並びを作る
                let mut units: Vec<Vec<(usize, usize, usize)>> =
                    Vec::new();
                // 💡 ロスレスの近傍がリスタート区間内か判定する
                // 💡 ためのMCU横数（非インターリーブ時は成分幅）
                let mut lossless_mcus_x = 0usize;
                if scan.len() == 1 {
                    let index = scan[0];
                    let component = &components[index];
                    if lossless {
                        lossless_mcus_x = component.sample_w;
                        for y in 0..component.sample_h {
                            for x in 0..component.sample_w {
                                units.push(vec![(index, x, y)]);
                            }
                        }
                    } else {
                        let blocks_x =
                            component.sample_w.div_ceil(8);
                        let blocks_y =
                            component.sample_h.div_ceil(8);
                        for by in 0..blocks_y {
                            for bx in 0..blocks_x {
                                units.push(vec![(index, bx, by)]);
                            }
                        }
                    }
                } else if lossless {
                    let mcus_x = width.div_ceil(h_max);
                    let mcus_y = height.div_ceil(v_max);
                    lossless_mcus_x = mcus_x;
                    for my in 0..mcus_y {
                        for mx in 0..mcus_x {
                            let mut unit = Vec::new();
                            for &index in &scan {
                                let component = &components[index];
                                for dy in 0..component.v {
                                    for dx in 0..component.h {
                                        unit.push((
                                            index,
                                            mx * component.h + dx,
                                            my * component.v + dy,
                                        ));
                                    }
                                }
                            }
                            units.push(unit);
                        }
                    }
                } else {
                    let mcus_x = width.div_ceil(h_max * 8);
                    let mcus_y = height.div_ceil(v_max * 8);
                    for my in 0..mcus_y {
                        for mx in 0..mcus_x {
                            let mut unit = Vec::new();
                            for &index in &scan {
                                let component = &components[index];
                                for by in 0..component.v {
                                    for bx in 0..component.h {
                                        unit.push((
                                            index,
                                            mx * component.h + bx,
                                            my * component.v + by,
                                        ));
                                    }
                                }
                            }
                            units.push(unit);
                        }
                    }
                }
                let cos = jpeg_cos_table();
                let mut eobrun = 0usize;
                // 💡 ロスレス予測のリセット区間（開始MCU番号）
                let mut segment_start = 0usize;
                for (unit_index, unit) in units.iter().enumerate() {
                    if restart_interval > 0
                        && unit_index > 0
                        && unit_index % restart_interval == 0
                    {
                        segment_start = unit_index;
                        let expected = 0xd0
                            + ((unit_index / restart_interval - 1)
                                % 8) as u8;
                        reader.restart(expected)?;
                        eobrun = 0;
                        for component in components.iter_mut() {
                            component.dc_pred = 0;
                        }
                    }
                    for &(index, bx, by) in unit {
                        let (dc_index, ac_index, quant_index) = {
                            let component = &components[index];
                            (
                                component.dc_table,
                                component.ac_table,
                                component.quant,
                            )
                        };
                        // 💡 プログレッシブではDC/AC片方だけの
                        // 💡 スキャンがあり、不要な表は未定義でもよい
                        let empty = JpegHuff::new([0; 16], Vec::new());
                        let dc = dc_tables
                            .get(dc_index)
                            .and_then(|t| t.as_ref())
                            .unwrap_or(&empty);
                        let ac = ac_tables
                            .get(ac_index)
                            .and_then(|t| t.as_ref())
                            .unwrap_or(&empty);
                        let component = &mut components[index];
                        if lossless {
                            // 💡 予測差分を読む（カテゴリ16は
                            // 💡 -32768で追加ビットなし）
                            let size =
                                reader.decode(dc).ok_or_else(bad)?
                                    as u32;
                            let diff = if size == 0 {
                                0
                            } else if size == 16 {
                                -32768
                            } else if size > 16 {
                                return Err(bad());
                            } else {
                                let value = reader.receive(size);
                                if value < (1 << (size - 1)) {
                                    value - ((1 << size) - 1)
                                } else {
                                    value
                                }
                            };
                            let init =
                                1i32 << (precision - al - 1);
                            let (sample_w, sample_h) = (
                                component.sample_w,
                                component.sample_h,
                            );
                            // 💡 近傍サンプル（区間外・範囲外は
                            // 💡 初期値。リスタートで予測が
                            // 💡 リセットされる仕様に合わせる）
                            let neighbor = |nx: usize,
                                            ny: usize,
                                            component: &JpegComponent|
                             -> i32 {
                                if nx >= sample_w || ny >= sample_h {
                                    return init;
                                }
                                let mcu = if scan.len() == 1 {
                                    ny * sample_w + nx
                                } else {
                                    (ny / component.v)
                                        * lossless_mcus_x
                                        + nx / component.h
                                };
                                if mcu < segment_start {
                                    init
                                } else {
                                    component.samples
                                        [ny * sample_w + nx]
                                        >> al
                                }
                            };
                            let pred = if bx == 0 && by == 0 {
                                init
                            } else if by == 0 {
                                neighbor(bx - 1, by, component)
                            } else if bx == 0 {
                                neighbor(bx, by - 1, component)
                            } else {
                                let ra = neighbor(
                                    bx - 1,
                                    by,
                                    component,
                                );
                                let rb = neighbor(
                                    bx,
                                    by - 1,
                                    component,
                                );
                                let rc = neighbor(
                                    bx - 1,
                                    by - 1,
                                    component,
                                );
                                match ss {
                                    1 => ra,
                                    2 => rb,
                                    3 => rc,
                                    4 => ra + rb - rc,
                                    5 => ra + ((rb - rc) >> 1),
                                    6 => rb + ((ra - rc) >> 1),
                                    _ => (ra + rb) >> 1,
                                }
                            };
                            let modulus =
                                1i32 << (precision - al);
                            let value = (pred + diff)
                                .rem_euclid(modulus)
                                << al;
                            if bx < sample_w && by < sample_h {
                                component.samples
                                    [by * sample_w + bx] = value;
                            }
                        } else if component.coeffs.is_empty() {
                            // 💡 ベースラインは直接成分面へ書く
                            let quant = quant_tables
                                .get(quant_index)
                                .and_then(|t| t.as_ref())
                                .ok_or_else(bad)?;
                            let mut raw = [0i32; 64];
                            jpeg_decode_block(
                                &mut reader,
                                dc,
                                ac,
                                &mut component.dc_pred,
                                &mut raw,
                            )?;
                            let mut coeffs = [0i32; 64];
                            for (at, value) in
                                raw.iter().enumerate()
                            {
                                coeffs[JPEG_ZIGZAG[at]] = value
                                    * quant[JPEG_ZIGZAG[at]];
                            }
                            let plane_w = component.plane_w;
                            jpeg_idct_block(
                                &coeffs,
                                &cos,
                                &mut component.plane,
                                plane_w,
                                bx,
                                by,
                                precision,
                            );
                        } else {
                            // 💡 係数バッファへ溜めて全スキャン後に描く
                            let at = by * component.blocks_x + bx;
                            let block = component
                                .coeffs
                                .get_mut(at)
                                .ok_or_else(bad)?;
                            if !progressive {
                                jpeg_decode_block(
                                    &mut reader,
                                    dc,
                                    ac,
                                    &mut component.dc_pred,
                                    block,
                                )?;
                            } else if ss == 0 {
                                jpeg_decode_dc_progressive(
                                    &mut reader,
                                    dc,
                                    &mut component.dc_pred,
                                    block,
                                    ah,
                                    al,
                                )?;
                            } else if ah == 0 {
                                jpeg_decode_ac_first(
                                    &mut reader, ac, block, ss,
                                    se, al, &mut eobrun,
                                )?;
                            } else {
                                jpeg_decode_ac_refine(
                                    &mut reader, ac, block, ss,
                                    se, al, &mut eobrun,
                                )?;
                            }
                        }
                    }
                }
                scanned = true;
                pos = reader.end_position();
            }
            _ => {
                let length = u16::from_be_bytes([
                    *data.get(pos).ok_or_else(bad)?,
                    *data.get(pos + 1).ok_or_else(bad)?,
                ]) as usize;
                if length < 2 || pos + length > data.len() {
                    return Err(bad());
                }
                let body = &data[pos + 2..pos + length];
                match marker {
                    0xdb => {
                        // 💡 DQT（量子化表、8bit/16bit）
                        let mut at = 0usize;
                        while at < body.len() {
                            let info = body[at];
                            at += 1;
                            let precision = info >> 4;
                            let id = (info & 0x0f) as usize;
                            if id >= 4 {
                                return Err(bad());
                            }
                            let mut table = [0i32; 64];
                            for slot in table.iter_mut() {
                                *slot = if precision == 0 {
                                    let value = *body
                                        .get(at)
                                        .ok_or_else(bad)?
                                        as i32;
                                    at += 1;
                                    value
                                } else if precision == 1 {
                                    let value = u16::from_be_bytes([
                                        *body.get(at).ok_or_else(bad)?,
                                        *body
                                            .get(at + 1)
                                            .ok_or_else(bad)?,
                                    ]) as i32;
                                    at += 2;
                                    value
                                } else {
                                    return Err(bad());
                                };
                            }
                            // 💡 表はジグザグ順で格納されている
                            let mut ordered = [0i32; 64];
                            for (index, value) in
                                table.iter().enumerate()
                            {
                                ordered[JPEG_ZIGZAG[index]] = *value;
                            }
                            quant_tables[id] = Some(ordered);
                        }
                    }
                    0xc4 => {
                        // 💡 DHT（Huffman表）
                        let mut at = 0usize;
                        while at < body.len() {
                            let info = body[at];
                            at += 1;
                            let class = info >> 4;
                            let id = (info & 0x0f) as usize;
                            if id >= 4 || class > 1 {
                                return Err(bad());
                            }
                            let mut counts = [0u16; 16];
                            let mut total = 0usize;
                            for count in counts.iter_mut() {
                                *count = *body
                                    .get(at)
                                    .ok_or_else(bad)?
                                    as u16;
                                total += *count as usize;
                                at += 1;
                            }
                            if total > 256
                                || at + total > body.len()
                            {
                                return Err(bad());
                            }
                            let symbols =
                                body[at..at + total].to_vec();
                            at += total;
                            let table =
                                JpegHuff::new(counts, symbols);
                            if class == 0 {
                                dc_tables[id] = Some(table);
                            } else {
                                ac_tables[id] = Some(table);
                            }
                        }
                    }
                    0xdd => {
                        // 💡 DRI（リスタート間隔）
                        if body.len() >= 2 {
                            restart_interval =
                                u16::from_be_bytes([body[0], body[1]])
                                    as usize;
                        }
                    }
                    0xee => {
                        // 💡 APP14（Adobeの色変換方式）
                        if body.len() >= 12
                            && &body[..5] == b"Adobe"
                        {
                            adobe_transform = Some(body[11]);
                        }
                    }
                    0xc0 | 0xc1 | 0xc2 | 0xc3 => {
                        // 💡 SOF0〜3（逐次・プログレッシブ・
                        // 💡 ロスレス。精度2〜16bit、12bit含む）
                        if body.len() < 6 {
                            return Err(bad());
                        }
                        let precision = body[0] as u32;
                        if !(2..=16).contains(&precision) {
                            return Err(format!(
                                "このJPEGは加工できません\
                                 （{}bit）。PNG・GIF・BMPへ変換するか、\
                                 Python版（Pillow）を使ってください。",
                                precision
                            ));
                        }
                        let height = u16::from_be_bytes([
                            body[1], body[2],
                        ]) as usize;
                        let width = u16::from_be_bytes([
                            body[3], body[4],
                        ]) as usize;
                        media_check_dims(width, height)?;
                        let count = body[5] as usize;
                        if !(1..=4).contains(&count)
                            || body.len() < 6 + count * 3
                        {
                            return Err(bad());
                        }
                        let mut raw: Vec<(u8, usize, usize, usize)> =
                            Vec::new();
                        for index in 0..count {
                            let at = 6 + index * 3;
                            let sampling = body[at + 1];
                            let (h, v) = (
                                (sampling >> 4) as usize,
                                (sampling & 0x0f) as usize,
                            );
                            if !(1..=4).contains(&h)
                                || !(1..=4).contains(&v)
                            {
                                return Err(bad());
                            }
                            raw.push((
                                body[at],
                                h,
                                v,
                                body[at + 2] as usize,
                            ));
                        }
                        let h_max =
                            raw.iter().map(|c| c.1).max().unwrap();
                        let v_max =
                            raw.iter().map(|c| c.2).max().unwrap();
                        let progressive = marker == 0xc2;
                        let lossless = marker == 0xc3;
                        // 💡 拡張逐次・プログレッシブは係数を保持する
                        let keep_coeffs =
                            marker == 0xc1 || marker == 0xc2;
                        let components = raw
                            .into_iter()
                            .map(|(id, h, v, quant)| {
                                let sample_w = (width * h)
                                    .div_ceil(h_max);
                                let sample_h = (height * v)
                                    .div_ceil(v_max);
                                // 💡 ロスレス面は詰めなしの
                                // 💡 サンプル寸法そのまま
                                let (plane_w, plane_h) =
                                    if lossless {
                                        (sample_w, sample_h)
                                    } else {
                                        (
                                            sample_w.div_ceil(8)
                                                * 8,
                                            sample_h.div_ceil(8)
                                                * 8,
                                        )
                                    };
                                // 💡 MCU詰め分まで係数置き場を取る
                                let blocks_x = sample_w
                                    .div_ceil(8)
                                    .max(
                                        width.div_ceil(h_max * 8)
                                            * h,
                                    );
                                let blocks_y = sample_h
                                    .div_ceil(8)
                                    .max(
                                        height
                                            .div_ceil(v_max * 8)
                                            * v,
                                    );
                                JpegComponent {
                                    id,
                                    h,
                                    v,
                                    quant,
                                    dc_table: 0,
                                    ac_table: 0,
                                    dc_pred: 0,
                                    sample_w,
                                    sample_h,
                                    plane_w,
                                    plane: vec![
                                        0;
                                        plane_w * plane_h
                                    ],
                                    samples: if lossless {
                                        vec![
                                            0;
                                            sample_w * sample_h
                                        ]
                                    } else {
                                        Vec::new()
                                    },
                                    blocks_x,
                                    coeffs: if keep_coeffs {
                                        vec![
                                            [0; 64];
                                            blocks_x * blocks_y
                                        ]
                                    } else {
                                        Vec::new()
                                    },
                                }
                            })
                            .collect();
                        frame = Some((
                            width,
                            height,
                            components,
                            progressive,
                            lossless,
                            precision,
                        ));
                    }
                    // 💡 算術符号（SOF9〜11・DAC）と階層型
                    // 💡 （SOF5〜7・13〜15・DHP・EXP）は、検証用
                    // 💡 符号化器が手元になく誤復号を避けるため
                    // 💡 明示エラーにする
                    0xc9 | 0xca | 0xcb | 0xcc => {
                        return Err(
                            "このJPEGは加工できません\
                             （算術符号）。PNG・GIF・BMPへ変換するか、\
                             Python版（Pillow）を使ってください。"
                                .to_string(),
                        );
                    }
                    0xc5 | 0xc6 | 0xc7 | 0xcd | 0xce | 0xcf
                    | 0xde | 0xdf => {
                        return Err(
                            "このJPEGは加工できません\
                             （階層型）。PNG・GIF・BMPへ変換して\
                             ください。"
                                .to_string(),
                        );
                    }
                    _ => {}
                }
                pos += length;
            }
        }
    }
    if !scanned {
        return Err(bad());
    }
    let (width, height, mut components, _, lossless, precision) =
        frame.take().ok_or_else(bad)?;
    // 💡 ffmpeg・libjpeg系のロスレスRGBは、精度9・3成分・
    // 💡 標本化1x1・成分ID 1,2,3で可逆色変換（RCT）を使う
    // 💡 慣行があるため、その形だけRCTとして戻す
    let rct = lossless
        && precision == 9
        && components.len() == 3
        && adobe_transform.is_none()
        && components
            .iter()
            .map(|c| c.id)
            .collect::<Vec<u8>>()
            == [1, 2, 3]
        && components.iter().all(|c| c.h == 1 && c.v == 1);
    jpeg_finish_planes(
        &mut components,
        &quant_tables,
        precision,
        lossless,
        rct,
    )?;
    if rct {
        // 💡 面はRGBになっている
        adobe_transform = Some(0);
    }
    jpeg_render(width, height, &components, adobe_transform)
}

// 💡 符号化用の量子化表（JPEG Annex Kの標準表）
const JPEG_QUANT_LUM: [i32; 64] = [
    16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55,
    14, 13, 16, 24, 40, 57, 69, 56, 14, 17, 22, 29, 51, 87, 80, 62,
    18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113,
    92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112,
    100, 103, 99,
];
const JPEG_QUANT_CHROM: [i32; 64] = [
    17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99,
    24, 26, 56, 99, 99, 99, 99, 99, 47, 66, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
];

// 💡 符号化用の標準Huffman表（Annex K）
fn jpeg_standard_tables() -> (JpegHuff, JpegHuff, JpegHuff, JpegHuff) {
    let dc_lum = JpegHuff::new(
        [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0],
        (0..12).collect(),
    );
    let dc_chrom = JpegHuff::new(
        [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0],
        (0..12).collect(),
    );
    let ac_lum = JpegHuff::new(
        [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 125],
        vec![
            0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21,
            0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07, 0x22, 0x71,
            0x14, 0x32, 0x81, 0x91, 0xa1, 0x08, 0x23, 0x42, 0xb1,
            0xc1, 0x15, 0x52, 0xd1, 0xf0, 0x24, 0x33, 0x62, 0x72,
            0x82, 0x09, 0x0a, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x25,
            0x26, 0x27, 0x28, 0x29, 0x2a, 0x34, 0x35, 0x36, 0x37,
            0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48,
            0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59,
            0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a,
            0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x83,
            0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x92, 0x93,
            0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3,
            0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3,
            0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3,
            0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3,
            0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2,
            0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf1,
            0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa,
        ],
    );
    let ac_chrom = JpegHuff::new(
        [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 119],
        vec![
            0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31,
            0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71, 0x13, 0x22,
            0x32, 0x81, 0x08, 0x14, 0x42, 0x91, 0xa1, 0xb1, 0xc1,
            0x09, 0x23, 0x33, 0x52, 0xf0, 0x15, 0x62, 0x72, 0xd1,
            0x0a, 0x16, 0x24, 0x34, 0xe1, 0x25, 0xf1, 0x17, 0x18,
            0x19, 0x1a, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x35, 0x36,
            0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47,
            0x48, 0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58,
            0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69,
            0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a,
            0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a,
            0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a,
            0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa,
            0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba,
            0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca,
            0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda,
            0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea,
            0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa,
        ],
    );
    (dc_lum, ac_lum, dc_chrom, ac_chrom)
}

// 💡 JPEGエントロピー列のビット書き手（FFへ00を詰める）
struct JpegBitWriter {
    out: Vec<u8>,
    acc: u32,
    bits: u32,
}

impl JpegBitWriter {
    // 💡 書き手を作る
    fn new() -> JpegBitWriter {
        JpegBitWriter {
            out: Vec::new(),
            acc: 0,
            bits: 0,
        }
    }

    // 💡 コードを書く
    fn write(&mut self, code: u32, length: u32) {
        self.acc = (self.acc << length) | code;
        self.bits += length;
        while self.bits >= 8 {
            self.bits -= 8;
            let byte = (self.acc >> self.bits) as u8;
            self.out.push(byte);
            if byte == 0xff {
                self.out.push(0);
            }
        }
        self.acc &= (1u32 << self.bits) - 1;
    }

    // 💡 残りを1で埋めて終える
    fn finish(mut self) -> Vec<u8> {
        if self.bits > 0 {
            let pad = 8 - self.bits;
            self.write((1u32 << pad) - 1, pad);
        }
        self.out
    }
}

// 💡 係数の大きさカテゴリ（ビット数）
fn jpeg_magnitude(value: i32) -> u32 {
    let mut value = value.unsigned_abs();
    let mut size = 0;
    while value > 0 {
        size += 1;
        value >>= 1;
    }
    size
}

// 💡 RGBA画像をJPEGへ符号化する（品質90・4:2:0・alphaは落とす）
fn jpeg_encode(image: &RgbaImage) -> Vec<u8> {
    let (width, height) = (image.width, image.height);
    // 💡 品質90の量子化表（標準表を20%へ縮小）
    let scale = |table: &[i32; 64]| {
        let mut scaled = [0i32; 64];
        for (slot, value) in scaled.iter_mut().zip(table.iter()) {
            *slot = ((value * 20 + 50) / 100).clamp(1, 255);
        }
        scaled
    };
    let quant_lum = scale(&JPEG_QUANT_LUM);
    let quant_chrom = scale(&JPEG_QUANT_CHROM);
    let (dc_lum, ac_lum, dc_chrom, ac_chrom) =
        jpeg_standard_tables();
    // 💡 YCbCr面を作る（色差は2x2平均で間引く）
    let padded_w = width.div_ceil(16) * 16;
    let padded_h = height.div_ceil(16) * 16;
    let mut lum = vec![0.0f64; padded_w * padded_h];
    let mut cb = vec![0.0f64; (padded_w / 2) * (padded_h / 2)];
    let mut cr = vec![0.0f64; (padded_w / 2) * (padded_h / 2)];
    for y in 0..padded_h {
        for x in 0..padded_w {
            let pixel = image.get(
                x.min(width - 1),
                y.min(height - 1),
            );
            let (r, g, b) = (
                pixel[0] as f64,
                pixel[1] as f64,
                pixel[2] as f64,
            );
            lum[y * padded_w + x] =
                0.299 * r + 0.587 * g + 0.114 * b;
            let at = (y / 2) * (padded_w / 2) + x / 2;
            cb[at] += (-0.16874 * r - 0.33126 * g + 0.5 * b
                + 128.0)
                / 4.0;
            cr[at] += (0.5 * r - 0.41869 * g - 0.08131 * b
                + 128.0)
                / 4.0;
        }
    }
    let cos = jpeg_cos_table();
    let mut writer = JpegBitWriter::new();
    let dc_lum_enc = dc_lum.encode_table();
    let ac_lum_enc = ac_lum.encode_table();
    let dc_chrom_enc = dc_chrom.encode_table();
    let ac_chrom_enc = ac_chrom.encode_table();
    let mut dc_preds = [0i32; 3];
    // 💡 ブロック1つを順DCT・量子化・Huffman符号化する
    let encode_block = |writer: &mut JpegBitWriter,
                            plane: &[f64],
                            plane_w: usize,
                            block_x: usize,
                            block_y: usize,
                            quant: &[i32; 64],
                            dc_enc: &[(u32, u32); 256],
                            ac_enc: &[(u32, u32); 256],
                            dc_pred: &mut i32| {
        let mut tmp = [0.0f64; 64];
        for y in 0..8 {
            for u in 0..8 {
                let cu = if u == 0 {
                    std::f64::consts::FRAC_1_SQRT_2
                } else {
                    1.0
                };
                let mut sum = 0.0;
                for x in 0..8 {
                    sum += (plane[(block_y * 8 + y) * plane_w
                        + block_x * 8
                        + x]
                        - 128.0)
                        * cos[u][x];
                }
                tmp[y * 8 + u] = sum * cu * 0.5;
            }
        }
        let mut coeffs = [0i32; 64];
        for v in 0..8 {
            for u in 0..8 {
                let cv = if v == 0 {
                    std::f64::consts::FRAC_1_SQRT_2
                } else {
                    1.0
                };
                let mut sum = 0.0;
                for y in 0..8 {
                    sum += tmp[y * 8 + u] * cos[v][y];
                }
                let value = sum * cv * 0.5;
                coeffs[v * 8 + u] =
                    (value / quant[v * 8 + u] as f64).round() as i32;
            }
        }
        let diff = coeffs[0] - *dc_pred;
        *dc_pred = coeffs[0];
        let size = jpeg_magnitude(diff);
        let (code, length) = dc_enc[size as usize];
        writer.write(code, length);
        if size > 0 {
            let bits = if diff < 0 {
                diff + (1 << size) - 1
            } else {
                diff
            };
            writer.write(bits as u32, size);
        }
        let mut run = 0usize;
        for index in 1..64 {
            let value = coeffs[JPEG_ZIGZAG[index]];
            if value == 0 {
                run += 1;
                continue;
            }
            while run > 15 {
                let (code, length) = ac_enc[0xf0];
                writer.write(code, length);
                run -= 16;
            }
            let size = jpeg_magnitude(value);
            let symbol = ((run as u8) << 4) | size as u8;
            let (code, length) = ac_enc[symbol as usize];
            writer.write(code, length);
            let bits = if value < 0 {
                value + (1 << size) - 1
            } else {
                value
            };
            writer.write(bits as u32, size);
            run = 0;
        }
        if run > 0 {
            let (code, length) = ac_enc[0x00];
            writer.write(code, length);
        }
    };
    for my in 0..padded_h / 16 {
        for mx in 0..padded_w / 16 {
            for by in 0..2 {
                for bx in 0..2 {
                    encode_block(
                        &mut writer,
                        &lum,
                        padded_w,
                        mx * 2 + bx,
                        my * 2 + by,
                        &quant_lum,
                        &dc_lum_enc,
                        &ac_lum_enc,
                        &mut dc_preds[0],
                    );
                }
            }
            encode_block(
                &mut writer,
                &cb,
                padded_w / 2,
                mx,
                my,
                &quant_chrom,
                &dc_chrom_enc,
                &ac_chrom_enc,
                &mut dc_preds[1],
            );
            encode_block(
                &mut writer,
                &cr,
                padded_w / 2,
                mx,
                my,
                &quant_chrom,
                &dc_chrom_enc,
                &ac_chrom_enc,
                &mut dc_preds[2],
            );
        }
    }
    let entropy = writer.finish();
    // 💡 セグメントを組み立てる
    let mut out = vec![0xff, 0xd8];
    let segment = |out: &mut Vec<u8>, marker: u8, body: &[u8]| {
        out.extend_from_slice(&[0xff, marker]);
        out.extend_from_slice(
            &((body.len() + 2) as u16).to_be_bytes(),
        );
        out.extend_from_slice(body);
    };
    segment(
        &mut out,
        0xe0,
        b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0",
    );
    for (id, quant) in [(0u8, &quant_lum), (1, &quant_chrom)] {
        let mut body = vec![id];
        for index in 0..64 {
            body.push(quant[JPEG_ZIGZAG[index]] as u8);
        }
        segment(&mut out, 0xdb, &body);
    }
    let mut sof = vec![8u8];
    sof.extend_from_slice(&(height as u16).to_be_bytes());
    sof.extend_from_slice(&(width as u16).to_be_bytes());
    sof.extend_from_slice(&[3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
    segment(&mut out, 0xc0, &sof);
    for (info, table) in [
        (0x00u8, &dc_lum),
        (0x10, &ac_lum),
        (0x01, &dc_chrom),
        (0x11, &ac_chrom),
    ] {
        let mut body = vec![info];
        for count in table.counts {
            body.push(count as u8);
        }
        body.extend_from_slice(&table.symbols);
        segment(&mut out, 0xc4, &body);
    }
    segment(
        &mut out,
        0xda,
        &[3, 1, 0x00, 2, 0x11, 3, 0x11, 0, 63, 0],
    );
    out.extend_from_slice(&entropy);
    out.extend_from_slice(&[0xff, 0xd9]);
    out
}

// 📌 WebP読み書き（VP8Lロスレス自前コーデック）
// 💡 復号はVP8L（変換4種・メタHuffman・LZ77・色キャッシュ全部）と
// 💡 VP8X容器、アニメーション（ANMFのVP8Lフレーム）に対応する
// 💡 VP8ロッシー（不可逆）はDCT・確率符号化が大きく依存なしでは
// 💡 担えないため明示エラーにする。符号化はVP8L（緑差分変換＋
// 💡 LZ77＋Huffman）で、alphaを保持する。アニメーションは
// 💡 VP8X＋ANIM＋ANMF（VP8Lフレーム）で書く

// 💡 WebPのヘッダから寸法を読む
fn webp_size(data: &[u8]) -> Option<(usize, usize)> {
    if data.len() < 21
        || !data.starts_with(b"RIFF")
        || &data[8..12] != b"WEBP"
    {
        return None;
    }
    match &data[12..16] {
        b"VP8X" if data.len() >= 30 => Some((
            (data[24] as usize
                | (data[25] as usize) << 8
                | (data[26] as usize) << 16)
                + 1,
            (data[27] as usize
                | (data[28] as usize) << 8
                | (data[29] as usize) << 16)
                + 1,
        )),
        b"VP8L" if data.len() >= 25 && data[20] == 0x2f => {
            let bits = u32::from_le_bytes([
                data[21], data[22], data[23], data[24],
            ]);
            Some((
                (bits & 0x3fff) as usize + 1,
                ((bits >> 14) & 0x3fff) as usize + 1,
            ))
        }
        b"VP8 " if data.len() >= 30 => Some((
            (u16::from_le_bytes([data[26], data[27]]) & 0x3fff)
                as usize,
            (u16::from_le_bytes([data[28], data[29]]) & 0x3fff)
                as usize,
        )),
        _ => None,
    }
}

// 💡 VP8Lのビット読み手（LSB優先）
struct Vp8lReader<'a> {
    data: &'a [u8],
    pos: usize,
    acc: u32,
    bits: u32,
}

impl<'a> Vp8lReader<'a> {
    // 💡 読み手を作る
    fn new(data: &'a [u8]) -> Vp8lReader<'a> {
        Vp8lReader {
            data,
            pos: 0,
            acc: 0,
            bits: 0,
        }
    }

    // 💡 nビット読む（足りなければエラー）
    fn read(&mut self, count: u32) -> Result<u32, String> {
        while self.bits < count {
            let byte = *self
                .data
                .get(self.pos)
                .ok_or_else(|| "WebP ファイルが壊れています。".to_string())?;
            self.pos += 1;
            self.acc |= (byte as u32) << self.bits;
            self.bits += 8;
        }
        let value = if count == 0 {
            0
        } else {
            self.acc & ((1u32 << count) - 1)
        };
        self.acc >>= count;
        self.bits -= count;
        Ok(value)
    }
}

// 💡 VP8Lの正準Huffman符号
struct Vp8lHuff {
    counts: [u16; 16],
    symbols: Vec<u16>,
    single: Option<u16>,
}

impl Vp8lHuff {
    // 💡 コード長列から符号を作る（完全性も確かめる）
    fn from_lengths(lengths: &[u8]) -> Result<Vp8lHuff, String> {
        let bad =
            || "WebP ファイルが壊れています。".to_string();
        let mut counts = [0u16; 16];
        let mut used = 0usize;
        let mut single = None;
        for (symbol, length) in lengths.iter().enumerate() {
            if *length > 15 {
                return Err(bad());
            }
            if *length > 0 {
                counts[*length as usize] += 1;
                used += 1;
                single = Some(symbol as u16);
            }
        }
        if used == 0 {
            return Err(bad());
        }
        if used == 1 {
            // 💡 記号1つだけの符号はビットを読まない
            return Ok(Vp8lHuff {
                counts,
                symbols: Vec::new(),
                single,
            });
        }
        // 💡 Kraft和がちょうど1か確かめる
        let mut left: i32 = 1;
        for len in 1..16 {
            left <<= 1;
            left -= counts[len] as i32;
            if left < 0 {
                return Err(bad());
            }
        }
        if left != 0 {
            return Err(bad());
        }
        let mut symbols = Vec::with_capacity(used);
        for len in 1..16 {
            for (symbol, length) in lengths.iter().enumerate() {
                if *length as usize == len {
                    symbols.push(symbol as u16);
                }
            }
        }
        Ok(Vp8lHuff {
            counts,
            symbols,
            single: None,
        })
    }

    // 💡 記号を1つ読む
    fn decode(
        &self,
        reader: &mut Vp8lReader,
    ) -> Result<u16, String> {
        if let Some(symbol) = self.single {
            return Ok(symbol);
        }
        let (mut code, mut first, mut index) = (0i32, 0i32, 0usize);
        for len in 1..16 {
            code = (code << 1) | reader.read(1)? as i32;
            let count = self.counts[len] as i32;
            if code - first < count {
                return Ok(
                    self.symbols[index + (code - first) as usize]
                );
            }
            index += count as usize;
            first = (first + count) << 1;
        }
        Err("WebP ファイルが壊れています。".to_string())
    }
}

// 💡 コード長符号の格納順
const VP8L_CL_ORDER: [usize; 19] = [
    17, 18, 0, 1, 2, 3, 4, 5, 16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
];

// 💡 Huffman符号を1つ読む（単純形式と通常形式）
fn vp8l_read_huff(
    reader: &mut Vp8lReader,
    alphabet: usize,
) -> Result<Vp8lHuff, String> {
    let bad = || "WebP ファイルが壊れています。".to_string();
    if reader.read(1)? == 1 {
        // 💡 単純形式（記号1〜2個、各長さ1）
        let count = reader.read(1)? as usize + 1;
        let first_is_8bit = reader.read(1)? == 1;
        let first = if first_is_8bit {
            reader.read(8)? as usize
        } else {
            reader.read(1)? as usize
        };
        if first >= alphabet {
            return Err(bad());
        }
        let mut lengths = vec![0u8; alphabet];
        lengths[first] = 1;
        if count == 2 {
            let second = reader.read(8)? as usize;
            if second >= alphabet {
                return Err(bad());
            }
            lengths[second] = 1;
        }
        return Vp8lHuff::from_lengths(&lengths);
    }
    // 💡 通常形式（コード長自体をHuffman符号化）
    let num_cl = reader.read(4)? as usize + 4;
    let mut cl_lengths = [0u8; 19];
    for index in 0..num_cl {
        cl_lengths[VP8L_CL_ORDER[index]] = reader.read(3)? as u8;
    }
    let cl_code = Vp8lHuff::from_lengths(&cl_lengths)?;
    let max_symbol = if reader.read(1)? == 1 {
        let nbits = 2 + 2 * reader.read(3)?;
        2 + reader.read(nbits)? as usize
    } else {
        alphabet
    };
    if max_symbol > alphabet {
        return Err(bad());
    }
    let mut lengths = vec![0u8; alphabet];
    let mut previous = 8u8;
    let mut index = 0usize;
    while index < max_symbol {
        let symbol = cl_code.decode(reader)?;
        match symbol {
            0..=15 => {
                lengths[index] = symbol as u8;
                if symbol != 0 {
                    previous = symbol as u8;
                }
                index += 1;
            }
            16 => {
                let repeat = 3 + reader.read(2)? as usize;
                if index + repeat > max_symbol {
                    return Err(bad());
                }
                for slot in
                    lengths[index..index + repeat].iter_mut()
                {
                    *slot = previous;
                }
                index += repeat;
            }
            17 => {
                let repeat = 3 + reader.read(3)? as usize;
                if index + repeat > max_symbol {
                    return Err(bad());
                }
                index += repeat;
            }
            18 => {
                let repeat = 11 + reader.read(7)? as usize;
                if index + repeat > max_symbol {
                    return Err(bad());
                }
                index += repeat;
            }
            _ => return Err(bad()),
        }
    }
    Vp8lHuff::from_lengths(&lengths)
}

// 💡 LZ77の長さ・距離の接頭符号を値へ戻す
fn vp8l_prefix_value(
    reader: &mut Vp8lReader,
    prefix: u32,
) -> Result<usize, String> {
    if prefix < 4 {
        return Ok(prefix as usize + 1);
    }
    let extra = (prefix - 2) >> 1;
    let offset = (2 + (prefix & 1)) << extra;
    Ok((offset + reader.read(extra)? + 1) as usize)
}

// 💡 距離コード1〜120の近傍位置（xi, yi）
const VP8L_PLANE: [(i32, i32); 120] = [
    (0, 1), (1, 0), (1, 1), (-1, 1), (0, 2), (2, 0), (1, 2),
    (-1, 2), (2, 1), (-2, 1), (2, 2), (-2, 2), (0, 3), (3, 0),
    (1, 3), (-1, 3), (3, 1), (-3, 1), (2, 3), (-2, 3), (3, 2),
    (-3, 2), (0, 4), (4, 0), (1, 4), (-1, 4), (4, 1), (-4, 1),
    (3, 3), (-3, 3), (2, 4), (-2, 4), (4, 2), (-4, 2), (0, 5),
    (3, 4), (-3, 4), (4, 3), (-4, 3), (5, 0), (1, 5), (-1, 5),
    (5, 1), (-5, 1), (2, 5), (-2, 5), (5, 2), (-5, 2), (4, 4),
    (-4, 4), (3, 5), (-3, 5), (5, 3), (-5, 3), (0, 6), (6, 0),
    (1, 6), (-1, 6), (6, 1), (-6, 1), (2, 6), (-2, 6), (6, 2),
    (-6, 2), (4, 5), (-4, 5), (5, 4), (-5, 4), (3, 6), (-3, 6),
    (6, 3), (-6, 3), (0, 7), (7, 0), (1, 7), (-1, 7), (5, 5),
    (-5, 5), (7, 1), (-7, 1), (4, 6), (-4, 6), (6, 4), (-6, 4),
    (2, 7), (-2, 7), (7, 2), (-7, 2), (3, 7), (-3, 7), (7, 3),
    (-7, 3), (5, 6), (-5, 6), (6, 5), (-6, 5), (8, 0), (4, 7),
    (-4, 7), (7, 4), (-7, 4), (8, 1), (8, 2), (6, 6), (-6, 6),
    (8, 3), (5, 7), (-5, 7), (7, 5), (-7, 5), (8, 4), (6, 7),
    (-6, 7), (7, 6), (-7, 6), (8, 5), (7, 7), (-7, 7), (8, 6),
    (8, 7),
];

// 💡 部分画像の寸法（タイル単位への切り上げ）
fn vp8l_subsample(size: usize, bits: u32) -> usize {
    (size + (1usize << bits) - 1) >> bits
}

// 💡 エントロピー符号化画像をARGB列へ復号する
// 💡 is_mainのときだけメタHuffman（複数符号群）を許す
fn vp8l_decode_entropy(
    reader: &mut Vp8lReader,
    width: usize,
    height: usize,
    is_main: bool,
) -> Result<Vec<u32>, String> {
    let bad = || "WebP ファイルが壊れています。".to_string();
    media_check_dims(width, height)?;
    // 💡 色キャッシュ情報
    let cache_bits = if reader.read(1)? == 1 {
        let bits = reader.read(4)?;
        if bits == 0 || bits > 11 {
            return Err(bad());
        }
        bits
    } else {
        0
    };
    let cache_size = if cache_bits == 0 {
        0
    } else {
        1usize << cache_bits
    };
    // 💡 メタHuffman（符号群の選択画像）
    let mut prefix_bits = 0u32;
    let mut entropy_image: Vec<u32> = Vec::new();
    let mut entropy_w = 0usize;
    let mut group_count = 1usize;
    if is_main && reader.read(1)? == 1 {
        prefix_bits = reader.read(3)? + 2;
        entropy_w = vp8l_subsample(width, prefix_bits);
        let entropy_h = vp8l_subsample(height, prefix_bits);
        entropy_image = vp8l_decode_entropy(
            reader, entropy_w, entropy_h, false,
        )?;
        group_count = entropy_image
            .iter()
            .map(|pixel| ((pixel >> 8) & 0xffff) as usize + 1)
            .max()
            .unwrap_or(1);
        if group_count > 65536 {
            return Err(bad());
        }
    }
    // 💡 符号群（緑・赤・青・alpha・距離）を読む
    let green_alphabet = 256 + 24 + cache_size;
    let mut groups: Vec<[Vp8lHuff; 5]> = Vec::new();
    for _ in 0..group_count {
        groups.push([
            vp8l_read_huff(reader, green_alphabet)?,
            vp8l_read_huff(reader, 256)?,
            vp8l_read_huff(reader, 256)?,
            vp8l_read_huff(reader, 256)?,
            vp8l_read_huff(reader, 40)?,
        ]);
    }
    let total = width * height;
    let mut pixels: Vec<u32> = Vec::with_capacity(total);
    let mut cache = vec![0u32; cache_size];
    let cache_insert = |cache: &mut [u32], pixel: u32| {
        if cache_bits > 0 {
            let index = (0x1e35_a7bdu32.wrapping_mul(pixel)
                >> (32 - cache_bits)) as usize;
            cache[index] = pixel;
        }
    };
    while pixels.len() < total {
        let group = if entropy_image.is_empty() {
            0
        } else {
            let x = pixels.len() % width;
            let y = pixels.len() / width;
            let at = (y >> prefix_bits) * entropy_w
                + (x >> prefix_bits);
            ((entropy_image[at] >> 8) & 0xffff) as usize
        };
        let codes = &groups[group];
        let symbol = codes[0].decode(reader)? as usize;
        if symbol < 256 {
            let red = codes[1].decode(reader)? as u32;
            let blue = codes[2].decode(reader)? as u32;
            let alpha = codes[3].decode(reader)? as u32;
            let pixel = (alpha << 24)
                | (red << 16)
                | ((symbol as u32) << 8)
                | blue;
            pixels.push(pixel);
            cache_insert(&mut cache, pixel);
        } else if symbol < 280 {
            let length =
                vp8l_prefix_value(reader, (symbol - 256) as u32)?;
            let dist_symbol = codes[4].decode(reader)?;
            let dist_code =
                vp8l_prefix_value(reader, dist_symbol as u32)?;
            let distance = if dist_code > 120 {
                dist_code - 120
            } else {
                let (xi, yi) = VP8L_PLANE[dist_code - 1];
                (yi * width as i32 + xi).max(1) as usize
            };
            if distance == 0
                || distance > pixels.len()
                || pixels.len() + length > total
            {
                return Err(bad());
            }
            for _ in 0..length {
                let pixel = pixels[pixels.len() - distance];
                pixels.push(pixel);
                cache_insert(&mut cache, pixel);
            }
        } else {
            let index = symbol - 280;
            if index >= cache_size {
                return Err(bad());
            }
            let pixel = cache[index];
            pixels.push(pixel);
            cache_insert(&mut cache, pixel);
        }
    }
    Ok(pixels)
}

// 💡 VP8L変換の種類と付随データ
enum Vp8lTransform {
    Predictor {
        bits: u32,
        tiles: Vec<u32>,
        tiles_w: usize,
    },
    Color {
        bits: u32,
        tiles: Vec<u32>,
        tiles_w: usize,
    },
    SubtractGreen,
    ColorIndex {
        palette: Vec<u32>,
        width_bits: u32,
    },
}

// 💡 ARGBの各成分を符号なしで足す
fn vp8l_add_argb(a: u32, b: u32) -> u32 {
    let mut out = 0u32;
    for shift in [0, 8, 16, 24] {
        let sum = (((a >> shift) & 0xff)
            .wrapping_add((b >> shift) & 0xff))
            & 0xff;
        out |= sum << shift;
    }
    out
}

// 💡 予測子の平均（成分ごと）
fn vp8l_average(a: u32, b: u32) -> u32 {
    let mut out = 0u32;
    for shift in [0, 8, 16, 24] {
        let value =
            (((a >> shift) & 0xff) + ((b >> shift) & 0xff)) / 2;
        out |= value << shift;
    }
    out
}

// 💡 予測モードから予測画素を作る
fn vp8l_predict(
    mode: u32,
    left: u32,
    top: u32,
    top_left: u32,
    top_right: u32,
) -> u32 {
    let clamp = |value: i32| value.clamp(0, 255) as u32;
    match mode {
        1 => left,
        2 => top,
        3 => top_right,
        4 => top_left,
        5 => vp8l_average(vp8l_average(left, top_right), top),
        6 => vp8l_average(left, top_left),
        7 => vp8l_average(left, top),
        8 => vp8l_average(top_left, top),
        9 => vp8l_average(top, top_right),
        10 => vp8l_average(
            vp8l_average(left, top_left),
            vp8l_average(top, top_right),
        ),
        11 => {
            // 💡 左と上のうち左上からの外挿に近い方
            let mut dist_left = 0i32;
            let mut dist_top = 0i32;
            for shift in [0, 8, 16, 24] {
                let l = ((left >> shift) & 0xff) as i32;
                let t = ((top >> shift) & 0xff) as i32;
                let tl = ((top_left >> shift) & 0xff) as i32;
                let estimate = l + t - tl;
                dist_left += (estimate - l).abs();
                dist_top += (estimate - t).abs();
            }
            if dist_left < dist_top {
                left
            } else {
                top
            }
        }
        12 => {
            let mut out = 0u32;
            for shift in [0, 8, 16, 24] {
                let value = ((left >> shift) & 0xff) as i32
                    + ((top >> shift) & 0xff) as i32
                    - ((top_left >> shift) & 0xff) as i32;
                out |= clamp(value) << shift;
            }
            out
        }
        13 => {
            let average = vp8l_average(left, top);
            let mut out = 0u32;
            for shift in [0, 8, 16, 24] {
                let a = ((average >> shift) & 0xff) as i32;
                let b = ((top_left >> shift) & 0xff) as i32;
                out |= clamp(a + (a - b) / 2) << shift;
            }
            out
        }
        // 💡 0と14・15は黒
        _ => 0xff00_0000,
    }
}

// 💡 VP8Lビット列をRGBAへ復号する
fn vp8l_decode(data: &[u8]) -> Result<RgbaImage, String> {
    let bad = || "WebP ファイルが読めませんでした。".to_string();
    let mut reader = Vp8lReader::new(data);
    if reader.read(8)? != 0x2f {
        return Err(bad());
    }
    let width = reader.read(14)? as usize + 1;
    let height = reader.read(14)? as usize + 1;
    let _alpha_used = reader.read(1)?;
    if reader.read(3)? != 0 {
        return Err(bad());
    }
    media_check_dims(width, height)?;
    vp8l_decode_body(&mut reader, width, height)
}

// 💡 VP8L本体（変換＋エントロピー）を復号する
// 💡 ALPHの圧縮alphaは署名・寸法なしでここから始まる
fn vp8l_decode_body(
    reader: &mut Vp8lReader,
    width: usize,
    height: usize,
) -> Result<RgbaImage, String> {
    let bad = || "WebP ファイルが読めませんでした。".to_string();
    // 💡 変換の並びを読む（各種類は1回まで）
    let mut transforms: Vec<Vp8lTransform> = Vec::new();
    let mut seen = [false; 4];
    let mut current_w = width;
    while reader.read(1)? == 1 {
        let kind = reader.read(2)? as usize;
        if seen[kind] {
            return Err(bad());
        }
        seen[kind] = true;
        match kind {
            0 | 1 => {
                let bits = reader.read(3)? + 2;
                let tiles_w = vp8l_subsample(current_w, bits);
                let tiles_h = vp8l_subsample(height, bits);
                let tiles = vp8l_decode_entropy(
                    reader, tiles_w, tiles_h, false,
                )?;
                transforms.push(if kind == 0 {
                    Vp8lTransform::Predictor {
                        bits,
                        tiles,
                        tiles_w,
                    }
                } else {
                    Vp8lTransform::Color {
                        bits,
                        tiles,
                        tiles_w,
                    }
                });
            }
            2 => transforms.push(Vp8lTransform::SubtractGreen),
            _ => {
                let palette_size = reader.read(8)? as usize + 1;
                let raw = vp8l_decode_entropy(
                    reader,
                    palette_size,
                    1,
                    false,
                )?;
                // 💡 パレットは差分符号化されている
                let mut palette = Vec::with_capacity(palette_size);
                let mut current = 0u32;
                for entry in raw {
                    current = vp8l_add_argb(current, entry);
                    palette.push(current);
                }
                let width_bits = match palette_size {
                    1 | 2 => 3,
                    3 | 4 => 2,
                    5..=16 => 1,
                    _ => 0,
                };
                current_w = vp8l_subsample(current_w, width_bits);
                transforms.push(Vp8lTransform::ColorIndex {
                    palette,
                    width_bits,
                });
            }
        }
    }
    let mut pixels = vp8l_decode_entropy(
        reader,
        current_w,
        height,
        true,
    )?;
    // 💡 変換を逆順に解く
    for transform in transforms.iter().rev() {
        match transform {
            Vp8lTransform::SubtractGreen => {
                for pixel in pixels.iter_mut() {
                    let green = (*pixel >> 8) & 0xff;
                    let red = ((*pixel >> 16) & 0xff)
                        .wrapping_add(green);
                    let blue = (*pixel & 0xff).wrapping_add(green);
                    *pixel = (*pixel & 0xff00_ff00)
                        | ((red & 0xff) << 16)
                        | (blue & 0xff);
                }
            }
            Vp8lTransform::Color {
                bits,
                tiles,
                tiles_w,
            } => {
                for y in 0..height {
                    for x in 0..current_w {
                        let tile = tiles[(y >> bits) * tiles_w
                            + (x >> bits)];
                        // 💡 赤=red_to_blue、緑=green_to_blue、
                        // 💡 青=green_to_red の乗数
                        let green_to_red =
                            (tile & 0xff) as u8 as i8 as i32;
                        let green_to_blue =
                            ((tile >> 8) & 0xff) as u8 as i8 as i32;
                        let red_to_blue =
                            ((tile >> 16) & 0xff) as u8 as i8
                                as i32;
                        let at = y * current_w + x;
                        let pixel = pixels[at];
                        // 💡 deltaは乗数も色値も符号付き8bitで計算する
                        let green =
                            ((pixel >> 8) & 0xff) as u8 as i8 as i32;
                        let mut red =
                            ((pixel >> 16) & 0xff) as i32;
                        let mut blue = (pixel & 0xff) as i32;
                        red += (green_to_red * green) >> 5;
                        blue += (green_to_blue * green) >> 5;
                        blue += (red_to_blue
                            * ((red & 0xff) as u8 as i8 as i32))
                            >> 5;
                        pixels[at] = (pixel & 0xff00_ff00)
                            | (((red as u32) & 0xff) << 16)
                            | ((blue as u32) & 0xff);
                    }
                }
            }
            Vp8lTransform::Predictor {
                bits,
                tiles,
                tiles_w,
            } => {
                for y in 0..height {
                    for x in 0..current_w {
                        let at = y * current_w + x;
                        let prediction = if x == 0 && y == 0 {
                            0xff00_0000
                        } else if y == 0 {
                            pixels[at - 1]
                        } else if x == 0 {
                            pixels[at - current_w]
                        } else {
                            let mode = (tiles[(y >> bits)
                                * tiles_w
                                + (x >> bits)]
                                >> 8)
                                & 0x0f;
                            let top_right = if x + 1 < current_w {
                                pixels[at - current_w + 1]
                            } else {
                                pixels[y * current_w]
                            };
                            vp8l_predict(
                                mode,
                                pixels[at - 1],
                                pixels[at - current_w],
                                pixels[at - current_w - 1],
                                top_right,
                            )
                        };
                        pixels[at] =
                            vp8l_add_argb(prediction, pixels[at]);
                    }
                }
            }
            Vp8lTransform::ColorIndex {
                palette,
                width_bits,
            } => {
                let mut expanded =
                    Vec::with_capacity(width * height);
                let per_pixel = 1usize << width_bits;
                let mask = (1u32 << (8 >> width_bits)) - 1;
                for y in 0..height {
                    for x in 0..width {
                        let stored = pixels
                            [y * current_w + x / per_pixel];
                        let shift =
                            (x % per_pixel) as u32 * (8 >> width_bits);
                        let index =
                            ((stored >> 8) >> shift) & mask;
                        expanded.push(
                            palette
                                .get(index as usize)
                                .copied()
                                .unwrap_or(0),
                        );
                    }
                }
                pixels = expanded;
                current_w = width;
            }
        }
    }
    let mut image = RgbaImage::filled(width, height, [0, 0, 0, 0]);
    for (index, pixel) in pixels.iter().enumerate() {
        image.pixels[index] = [
            (pixel >> 16) as u8,
            (pixel >> 8) as u8,
            *pixel as u8,
            (pixel >> 24) as u8,
        ];
    }
    Ok(image)
}

// 📌 VP8（ロッシーWebP）復号
// 💡 RFC 6386のキーフレーム復号を自前実装する（WebPのVP8は
// 💡 常にキーフレーム）。確率表は同RFC 11.5/13.4/13.5/14.1の
// 💡 定数。ループフィルタも同RFC §15どおり適用する。色差の
// 💡 拡大は双線形のため、Pillow（libwebp）と画素が少し違う
// 💡 場合がある

// 💡 係数トークン確率の初期値 [種別][バンド][文脈][節]
const VP8_COEF_PROBS: [[[[u8; 11]; 3]; 8]; 4] = [
    [
        [[128; 11], [128; 11], [128; 11]],
        [
            [253, 136, 254, 255, 228, 219, 128, 128, 128, 128, 128],
            [189, 129, 242, 255, 227, 213, 255, 219, 128, 128, 128],
            [106, 126, 227, 252, 214, 209, 255, 255, 128, 128, 128],
        ],
        [
            [1, 98, 248, 255, 236, 226, 255, 255, 128, 128, 128],
            [181, 133, 238, 254, 221, 234, 255, 154, 128, 128, 128],
            [78, 134, 202, 247, 198, 180, 255, 219, 128, 128, 128],
        ],
        [
            [1, 185, 249, 255, 243, 255, 128, 128, 128, 128, 128],
            [184, 150, 247, 255, 236, 224, 128, 128, 128, 128, 128],
            [77, 110, 216, 255, 236, 230, 128, 128, 128, 128, 128],
        ],
        [
            [1, 101, 251, 255, 241, 255, 128, 128, 128, 128, 128],
            [170, 139, 241, 252, 236, 209, 255, 255, 128, 128, 128],
            [37, 116, 196, 243, 228, 255, 255, 255, 128, 128, 128],
        ],
        [
            [1, 204, 254, 255, 245, 255, 128, 128, 128, 128, 128],
            [207, 160, 250, 255, 238, 128, 128, 128, 128, 128, 128],
            [102, 103, 231, 255, 211, 171, 128, 128, 128, 128, 128],
        ],
        [
            [1, 152, 252, 255, 240, 255, 128, 128, 128, 128, 128],
            [177, 135, 243, 255, 234, 225, 128, 128, 128, 128, 128],
            [80, 129, 211, 255, 194, 224, 128, 128, 128, 128, 128],
        ],
        [
            [1, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128],
            [246, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128],
            [255, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128],
        ],
    ],
    [
        [
            [198, 35, 237, 223, 193, 187, 162, 160, 145, 155, 62],
            [131, 45, 198, 221, 172, 176, 220, 157, 252, 221, 1],
            [68, 47, 146, 208, 149, 167, 221, 162, 255, 223, 128],
        ],
        [
            [1, 149, 241, 255, 221, 224, 255, 255, 128, 128, 128],
            [184, 141, 234, 253, 222, 220, 255, 199, 128, 128, 128],
            [81, 99, 181, 242, 176, 190, 249, 202, 255, 255, 128],
        ],
        [
            [1, 129, 232, 253, 214, 197, 242, 196, 255, 255, 128],
            [99, 121, 210, 250, 201, 198, 255, 202, 128, 128, 128],
            [23, 91, 163, 242, 170, 187, 247, 210, 255, 255, 128],
        ],
        [
            [1, 200, 246, 255, 234, 255, 128, 128, 128, 128, 128],
            [109, 178, 241, 255, 231, 245, 255, 255, 128, 128, 128],
            [44, 130, 201, 253, 205, 192, 255, 255, 128, 128, 128],
        ],
        [
            [1, 132, 239, 251, 219, 209, 255, 165, 128, 128, 128],
            [94, 136, 225, 251, 218, 190, 255, 255, 128, 128, 128],
            [22, 100, 174, 245, 186, 161, 255, 199, 128, 128, 128],
        ],
        [
            [1, 182, 249, 255, 232, 235, 128, 128, 128, 128, 128],
            [124, 143, 241, 255, 227, 234, 128, 128, 128, 128, 128],
            [35, 77, 181, 251, 193, 211, 255, 205, 128, 128, 128],
        ],
        [
            [1, 157, 247, 255, 236, 231, 255, 255, 128, 128, 128],
            [121, 141, 235, 255, 225, 227, 255, 255, 128, 128, 128],
            [45, 99, 188, 251, 195, 217, 255, 224, 128, 128, 128],
        ],
        [
            [1, 1, 251, 255, 213, 255, 128, 128, 128, 128, 128],
            [203, 1, 248, 255, 255, 128, 128, 128, 128, 128, 128],
            [137, 1, 177, 255, 224, 255, 128, 128, 128, 128, 128],
        ],
    ],
    [
        [
            [253, 9, 248, 251, 207, 208, 255, 192, 128, 128, 128],
            [175, 13, 224, 243, 193, 185, 249, 198, 255, 255, 128],
            [73, 17, 171, 221, 161, 179, 236, 167, 255, 234, 128],
        ],
        [
            [1, 95, 247, 253, 212, 183, 255, 255, 128, 128, 128],
            [239, 90, 244, 250, 211, 209, 255, 255, 128, 128, 128],
            [155, 77, 195, 248, 188, 195, 255, 255, 128, 128, 128],
        ],
        [
            [1, 24, 239, 251, 218, 219, 255, 205, 128, 128, 128],
            [201, 51, 219, 255, 196, 186, 128, 128, 128, 128, 128],
            [69, 46, 190, 239, 201, 218, 255, 228, 128, 128, 128],
        ],
        [
            [1, 191, 251, 255, 255, 128, 128, 128, 128, 128, 128],
            [223, 165, 249, 255, 213, 255, 128, 128, 128, 128, 128],
            [141, 124, 248, 255, 255, 128, 128, 128, 128, 128, 128],
        ],
        [
            [1, 16, 248, 255, 255, 128, 128, 128, 128, 128, 128],
            [190, 36, 230, 255, 236, 255, 128, 128, 128, 128, 128],
            [149, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128],
        ],
        [
            [1, 226, 255, 128, 128, 128, 128, 128, 128, 128, 128],
            [247, 192, 255, 128, 128, 128, 128, 128, 128, 128, 128],
            [240, 128, 255, 128, 128, 128, 128, 128, 128, 128, 128],
        ],
        [
            [1, 134, 252, 255, 255, 128, 128, 128, 128, 128, 128],
            [213, 62, 250, 255, 255, 128, 128, 128, 128, 128, 128],
            [55, 93, 255, 128, 128, 128, 128, 128, 128, 128, 128],
        ],
        [[128; 11], [128; 11], [128; 11]],
    ],
    [
        [
            [202, 24, 213, 235, 186, 191, 220, 160, 240, 175, 255],
            [126, 38, 182, 232, 169, 184, 228, 174, 255, 187, 128],
            [61, 46, 138, 219, 151, 178, 240, 170, 255, 216, 128],
        ],
        [
            [1, 112, 230, 250, 199, 191, 247, 159, 255, 255, 128],
            [166, 109, 228, 252, 211, 215, 255, 174, 128, 128, 128],
            [39, 77, 162, 232, 172, 180, 245, 178, 255, 255, 128],
        ],
        [
            [1, 52, 220, 246, 198, 199, 249, 220, 255, 255, 128],
            [124, 74, 191, 243, 183, 193, 250, 221, 255, 255, 128],
            [24, 71, 130, 219, 154, 170, 243, 182, 255, 255, 128],
        ],
        [
            [1, 182, 225, 249, 219, 240, 255, 224, 128, 128, 128],
            [149, 150, 226, 252, 216, 205, 255, 171, 128, 128, 128],
            [28, 108, 170, 242, 183, 194, 254, 223, 255, 255, 128],
        ],
        [
            [1, 81, 230, 252, 204, 203, 255, 192, 128, 128, 128],
            [123, 102, 209, 247, 188, 196, 255, 233, 128, 128, 128],
            [20, 95, 153, 243, 164, 173, 255, 203, 128, 128, 128],
        ],
        [
            [1, 222, 248, 255, 216, 213, 128, 128, 128, 128, 128],
            [168, 175, 246, 252, 235, 205, 255, 255, 128, 128, 128],
            [47, 116, 215, 255, 211, 212, 255, 255, 128, 128, 128],
        ],
        [
            [1, 121, 236, 253, 212, 214, 255, 255, 128, 128, 128],
            [141, 84, 213, 252, 201, 202, 255, 219, 128, 128, 128],
            [42, 80, 160, 240, 162, 185, 255, 205, 128, 128, 128],
        ],
        [
            [1, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128],
            [244, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128],
            [238, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128],
        ],
    ],
];

// 💡 係数トークン確率の更新フラグ確率（255は実質更新なし）
const VP8_COEF_UPDATE: [[[[u8; 11]; 3]; 8]; 4] = [
    [
        [[255; 11], [255; 11], [255; 11]],
        [
            [176, 246, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [223, 241, 252, 255, 255, 255, 255, 255, 255, 255, 255],
            [249, 253, 253, 255, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 244, 252, 255, 255, 255, 255, 255, 255, 255, 255],
            [234, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [253, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 246, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [239, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [254, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 248, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [251, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [255; 11],
        ],
        [
            [255, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [251, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [254, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 254, 253, 255, 254, 255, 255, 255, 255, 255, 255],
            [250, 255, 254, 255, 254, 255, 255, 255, 255, 255, 255],
            [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        ],
        [[255; 11], [255; 11], [255; 11]],
    ],
    [
        [
            [217, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [225, 252, 241, 253, 255, 255, 254, 255, 255, 255, 255],
            [234, 250, 241, 250, 253, 255, 253, 254, 255, 255, 255],
        ],
        [
            [255, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [223, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [238, 253, 254, 254, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 248, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [249, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [255; 11],
        ],
        [
            [255, 253, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [247, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [255; 11],
        ],
        [
            [255, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [252, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [255; 11],
        ],
        [
            [255, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [253, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [255; 11],
        ],
        [
            [255, 254, 253, 255, 255, 255, 255, 255, 255, 255, 255],
            [250, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        ],
        [[255; 11], [255; 11], [255; 11]],
    ],
    [
        [
            [186, 251, 250, 255, 255, 255, 255, 255, 255, 255, 255],
            [234, 251, 244, 254, 255, 255, 255, 255, 255, 255, 255],
            [251, 251, 243, 253, 254, 255, 254, 255, 255, 255, 255],
        ],
        [
            [255, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [236, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [251, 253, 253, 254, 254, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [254, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [255; 11],
        ],
        [
            [255, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [254, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255; 11],
            [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [255; 11],
        ],
        [[255; 11], [255; 11], [255; 11]],
        [[255; 11], [255; 11], [255; 11]],
        [[255; 11], [255; 11], [255; 11]],
    ],
    [
        [
            [248, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [250, 254, 252, 254, 255, 255, 255, 255, 255, 255, 255],
            [248, 254, 249, 253, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 253, 253, 255, 255, 255, 255, 255, 255, 255, 255],
            [246, 253, 253, 255, 255, 255, 255, 255, 255, 255, 255],
            [252, 254, 251, 254, 254, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 254, 252, 255, 255, 255, 255, 255, 255, 255, 255],
            [248, 254, 253, 255, 255, 255, 255, 255, 255, 255, 255],
            [253, 255, 254, 254, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 251, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [245, 251, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [253, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 251, 253, 255, 255, 255, 255, 255, 255, 255, 255],
            [252, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [255, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 252, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [249, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255],
            [255, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255],
        ],
        [
            [255, 255, 253, 255, 255, 255, 255, 255, 255, 255, 255],
            [250, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [255; 11],
        ],
        [
            [255; 11],
            [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            [255; 11],
        ],
    ],
];

// 💡 キーフレームのサブブロックモード確率 [上][左][節]
const VP8_BMODE_PROBS: [[[u8; 9]; 10]; 10] = [
    [
        [231, 120, 48, 89, 115, 113, 120, 152, 112],
        [152, 179, 64, 126, 170, 118, 46, 70, 95],
        [175, 69, 143, 80, 85, 82, 72, 155, 103],
        [56, 58, 10, 171, 218, 189, 17, 13, 152],
        [144, 71, 10, 38, 171, 213, 144, 34, 26],
        [114, 26, 17, 163, 44, 195, 21, 10, 173],
        [121, 24, 80, 195, 26, 62, 44, 64, 85],
        [170, 46, 55, 19, 136, 160, 33, 206, 71],
        [63, 20, 8, 114, 114, 208, 12, 9, 226],
        [81, 40, 11, 96, 182, 84, 29, 16, 36],
    ],
    [
        [134, 183, 89, 137, 98, 101, 106, 165, 148],
        [72, 187, 100, 130, 157, 111, 32, 75, 80],
        [66, 102, 167, 99, 74, 62, 40, 234, 128],
        [41, 53, 9, 178, 241, 141, 26, 8, 107],
        [104, 79, 12, 27, 217, 255, 87, 17, 7],
        [74, 43, 26, 146, 73, 166, 49, 23, 157],
        [65, 38, 105, 160, 51, 52, 31, 115, 128],
        [87, 68, 71, 44, 114, 51, 15, 186, 23],
        [47, 41, 14, 110, 182, 183, 21, 17, 194],
        [66, 45, 25, 102, 197, 189, 23, 18, 22],
    ],
    [
        [88, 88, 147, 150, 42, 46, 45, 196, 205],
        [43, 97, 183, 117, 85, 38, 35, 179, 61],
        [39, 53, 200, 87, 26, 21, 43, 232, 171],
        [56, 34, 51, 104, 114, 102, 29, 93, 77],
        [107, 54, 32, 26, 51, 1, 81, 43, 31],
        [39, 28, 85, 171, 58, 165, 90, 98, 64],
        [34, 22, 116, 206, 23, 34, 43, 166, 73],
        [68, 25, 106, 22, 64, 171, 36, 225, 114],
        [34, 19, 21, 102, 132, 188, 16, 76, 124],
        [62, 18, 78, 95, 85, 57, 50, 48, 51],
    ],
    [
        [193, 101, 35, 159, 215, 111, 89, 46, 111],
        [60, 148, 31, 172, 219, 228, 21, 18, 111],
        [112, 113, 77, 85, 179, 255, 38, 120, 114],
        [40, 42, 1, 196, 245, 209, 10, 25, 109],
        [100, 80, 8, 43, 154, 1, 51, 26, 71],
        [88, 43, 29, 140, 166, 213, 37, 43, 154],
        [61, 63, 30, 155, 67, 45, 68, 1, 209],
        [142, 78, 78, 16, 255, 128, 34, 197, 171],
        [41, 40, 5, 102, 211, 183, 4, 1, 221],
        [51, 50, 17, 168, 209, 192, 23, 25, 82],
    ],
    [
        [125, 98, 42, 88, 104, 85, 117, 175, 82],
        [95, 84, 53, 89, 128, 100, 113, 101, 45],
        [75, 79, 123, 47, 51, 128, 81, 171, 1],
        [57, 17, 5, 71, 102, 57, 53, 41, 49],
        [115, 21, 2, 10, 102, 255, 166, 23, 6],
        [38, 33, 13, 121, 57, 73, 26, 1, 85],
        [41, 10, 67, 138, 77, 110, 90, 47, 114],
        [101, 29, 16, 10, 85, 128, 101, 196, 26],
        [57, 18, 10, 102, 102, 213, 34, 20, 43],
        [117, 20, 15, 36, 163, 128, 68, 1, 26],
    ],
    [
        [138, 31, 36, 171, 27, 166, 38, 44, 229],
        [67, 87, 58, 169, 82, 115, 26, 59, 179],
        [63, 59, 90, 180, 59, 166, 93, 73, 154],
        [40, 40, 21, 116, 143, 209, 34, 39, 175],
        [57, 46, 22, 24, 128, 1, 54, 17, 37],
        [47, 15, 16, 183, 34, 223, 49, 45, 183],
        [46, 17, 33, 183, 6, 98, 15, 32, 183],
        [65, 32, 73, 115, 28, 128, 23, 128, 205],
        [40, 3, 9, 115, 51, 192, 18, 6, 223],
        [87, 37, 9, 115, 59, 77, 64, 21, 47],
    ],
    [
        [104, 55, 44, 218, 9, 54, 53, 130, 226],
        [64, 90, 70, 205, 40, 41, 23, 26, 57],
        [54, 57, 112, 184, 5, 41, 38, 166, 213],
        [30, 34, 26, 133, 152, 116, 10, 32, 134],
        [75, 32, 12, 51, 192, 255, 160, 43, 51],
        [39, 19, 53, 221, 26, 114, 32, 73, 255],
        [31, 9, 65, 234, 2, 15, 1, 118, 73],
        [88, 31, 35, 67, 102, 85, 55, 186, 85],
        [56, 21, 23, 111, 59, 205, 45, 37, 192],
        [55, 38, 70, 124, 73, 102, 1, 34, 98],
    ],
    [
        [102, 61, 71, 37, 34, 53, 31, 243, 192],
        [69, 60, 71, 38, 73, 119, 28, 222, 37],
        [68, 45, 128, 34, 1, 47, 11, 245, 171],
        [62, 17, 19, 70, 146, 85, 55, 62, 70],
        [75, 15, 9, 9, 64, 255, 184, 119, 16],
        [37, 43, 37, 154, 100, 163, 85, 160, 1],
        [63, 9, 92, 136, 28, 64, 32, 201, 85],
        [86, 6, 28, 5, 64, 255, 25, 248, 1],
        [56, 8, 17, 132, 137, 255, 55, 116, 128],
        [58, 15, 20, 82, 135, 57, 26, 121, 40],
    ],
    [
        [164, 50, 31, 137, 154, 133, 25, 35, 218],
        [51, 103, 44, 131, 131, 123, 31, 6, 158],
        [86, 40, 64, 135, 148, 224, 45, 183, 128],
        [22, 26, 17, 131, 240, 154, 14, 1, 209],
        [83, 12, 13, 54, 192, 255, 68, 47, 28],
        [45, 16, 21, 91, 64, 222, 7, 1, 197],
        [56, 21, 39, 155, 60, 138, 23, 102, 213],
        [85, 26, 85, 85, 128, 128, 32, 146, 171],
        [18, 11, 7, 63, 144, 171, 4, 4, 246],
        [35, 27, 10, 146, 174, 171, 12, 26, 128],
    ],
    [
        [190, 80, 35, 99, 180, 80, 126, 54, 45],
        [85, 126, 47, 87, 176, 51, 41, 20, 32],
        [101, 75, 128, 139, 118, 146, 116, 128, 85],
        [56, 41, 15, 176, 236, 85, 37, 9, 62],
        [146, 36, 19, 30, 171, 255, 97, 27, 20],
        [71, 30, 17, 119, 118, 255, 17, 18, 138],
        [101, 38, 60, 138, 55, 70, 43, 26, 142],
        [138, 45, 61, 62, 219, 1, 81, 188, 64],
        [32, 41, 20, 117, 151, 142, 20, 21, 163],
        [112, 19, 12, 61, 195, 128, 48, 4, 24],
    ],
];

// 💡 逆量子化表（DC・AC）
const VP8_DC_Q: [i32; 128] = [
    4, 5, 6, 7, 8, 9, 10, 10, 11, 12, 13, 14, 15, 16, 17, 17, 18,
    19, 20, 20, 21, 21, 22, 22, 23, 23, 24, 25, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 37, 38, 39, 40, 41, 42,
    43, 44, 45, 46, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56,
    57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71,
    72, 73, 74, 75, 76, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85,
    86, 87, 88, 89, 91, 93, 95, 96, 98, 100, 101, 102, 104, 106,
    108, 110, 112, 114, 116, 118, 122, 124, 126, 128, 130, 132,
    134, 136, 138, 140, 143, 145, 148, 151, 154, 157,
];
const VP8_AC_Q: [i32; 128] = [
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
    20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34,
    35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 60, 62, 64, 66, 68, 70,
    72, 74, 76, 78, 80, 82, 84, 86, 88, 90, 92, 94, 96, 98, 100,
    102, 104, 106, 108, 110, 112, 114, 116, 119, 122, 125, 128,
    131, 134, 137, 140, 143, 146, 149, 152, 155, 158, 161, 164,
    167, 170, 173, 177, 181, 185, 189, 193, 197, 201, 205, 209,
    213, 217, 221, 225, 229, 234, 239, 245, 249, 254, 259, 264,
    269, 274, 279, 284,
];

// 💡 VP8のブール算術復号器（RFC 6386 7章）
struct Vp8Bool<'a> {
    data: &'a [u8],
    pos: usize,
    range: u32,
    value: u32,
    bit_count: u32,
}

impl<'a> Vp8Bool<'a> {
    // 💡 復号器を作る（先頭2バイトを初期値にする）
    fn new(data: &'a [u8]) -> Vp8Bool<'a> {
        let value = if data.len() >= 2 {
            ((data[0] as u32) << 8) | data[1] as u32
        } else {
            0
        };
        Vp8Bool {
            data,
            pos: 2.min(data.len()),
            range: 255,
            value,
            bit_count: 0,
        }
    }

    // 💡 確率prob/256で0になるブール値を読む
    fn get(&mut self, prob: u8) -> u32 {
        let split = 1 + (((self.range - 1) * prob as u32) >> 8);
        let result = if self.value >= split << 8 {
            self.range -= split;
            self.value -= split << 8;
            1
        } else {
            self.range = split;
            0
        };
        while self.range < 128 {
            self.value <<= 1;
            self.range <<= 1;
            self.bit_count += 1;
            if self.bit_count == 8 {
                self.bit_count = 0;
                if self.pos < self.data.len() {
                    self.value |= self.data[self.pos] as u32;
                    self.pos += 1;
                }
            }
        }
        result
    }

    // 💡 等確率の1ビットを読む
    fn bit(&mut self) -> u32 {
        self.get(128)
    }

    // 💡 等確率のnビット符号なし整数を読む
    fn uint(&mut self, bits: u32) -> u32 {
        let mut value = 0u32;
        for _ in 0..bits {
            value = (value << 1) | self.bit();
        }
        value
    }

    // 💡 符号付きデルタ（フラグ＋大きさ＋符号）を読む
    fn maybe_int(&mut self, bits: u32) -> i32 {
        if self.bit() == 0 {
            return 0;
        }
        let magnitude = self.uint(bits) as i32;
        if self.bit() == 1 {
            -magnitude
        } else {
            magnitude
        }
    }

    // 💡 木符号化された値を読む（葉は負数で表す）
    fn tree(&mut self, tree: &[i32], probs: &[u8]) -> usize {
        let mut index = 0usize;
        loop {
            let bit = self.get(probs[index / 2]) as usize;
            let next = tree[index + bit];
            if next <= 0 {
                return (-next) as usize;
            }
            index = next as usize;
        }
    }
}

// 💡 係数位置→バンドの対応
const VP8_BANDS: [usize; 16] =
    [0, 1, 2, 3, 6, 4, 5, 6, 6, 6, 6, 6, 6, 6, 6, 7];
// 💡 4x4ジグザグ走査順
const VP8_ZIGZAG: [usize; 16] =
    [0, 1, 4, 8, 5, 2, 3, 6, 9, 12, 13, 10, 7, 11, 14, 15];
// 💡 カテゴリ追加ビットの確率
const VP8_PCAT: [&[u8]; 6] = [
    &[159],
    &[165, 145],
    &[173, 148, 140],
    &[176, 155, 140, 135],
    &[180, 157, 141, 134, 130],
    &[254, 254, 243, 230, 196, 177, 153, 140, 133, 130, 129],
];

// 💡 マクロブロック1つ分の予測情報
#[derive(Clone)]
struct Vp8Mb {
    segment: usize,
    skip: bool,
    y_mode: usize,
    b_modes: [usize; 16],
    uv_mode: usize,
}

// 💡 係数ブロック1つを復号する（ジグザグ順・非ゼロ有無も返す）
fn vp8_decode_block(
    reader: &mut Vp8Bool,
    probs: &[[[[u8; 11]; 3]; 8]; 4],
    block_type: usize,
    first: usize,
    context: usize,
) -> ([i32; 16], bool) {
    let mut coeffs = [0i32; 16];
    let mut has_nonzero = false;
    let mut ctx = context;
    let mut prev_zero = false;
    for index in first..16 {
        let table = &probs[block_type][VP8_BANDS[index]][ctx];
        // 💡 トークン木を辿る（前が0ならEOB枝を飛ばす）
        let token = if !prev_zero && reader.get(table[0]) == 0 {
            break;
        } else if reader.get(table[1]) == 0 {
            0usize
        } else if reader.get(table[2]) == 0 {
            1
        } else if reader.get(table[3]) == 0 {
            if reader.get(table[4]) == 0 {
                2
            } else if reader.get(table[5]) == 0 {
                3
            } else {
                4
            }
        } else if reader.get(table[6]) == 0 {
            if reader.get(table[7]) == 0 {
                5
            } else {
                6
            }
        } else if reader.get(table[8]) == 0 {
            if reader.get(table[9]) == 0 {
                7
            } else {
                8
            }
        } else if reader.get(table[10]) == 0 {
            9
        } else {
            10
        };
        let value = if token == 0 {
            0
        } else if token <= 4 {
            token as i32
        } else {
            // 💡 カテゴリの追加ビットを読む
            let mut extra = 0i32;
            for &prob in VP8_PCAT[token - 5] {
                extra = extra + extra + reader.get(prob) as i32;
            }
            [5, 7, 11, 19, 35, 67][token - 5] + extra
        };
        if value != 0 {
            has_nonzero = true;
            coeffs[index] = if reader.get(128) == 1 {
                -value
            } else {
                value
            };
        }
        ctx = match value {
            0 => 0,
            1 => 1,
            _ => 2,
        };
        prev_zero = value == 0;
    }
    (coeffs, has_nonzero)
}

// 💡 逆WHT（Y2のDC係数を16個のDCへ戻す）
fn vp8_inv_walsh(input: &[i32; 16]) -> [i32; 16] {
    let mut tmp = [0i32; 16];
    for col in 0..4 {
        let a1 = input[col] + input[12 + col];
        let b1 = input[4 + col] + input[8 + col];
        let c1 = input[4 + col] - input[8 + col];
        let d1 = input[col] - input[12 + col];
        tmp[col] = a1 + b1;
        tmp[4 + col] = c1 + d1;
        tmp[8 + col] = a1 - b1;
        tmp[12 + col] = d1 - c1;
    }
    let mut out = [0i32; 16];
    for row in 0..4 {
        let at = row * 4;
        let a1 = tmp[at] + tmp[at + 3];
        let b1 = tmp[at + 1] + tmp[at + 2];
        let c1 = tmp[at + 1] - tmp[at + 2];
        let d1 = tmp[at] - tmp[at + 3];
        out[at] = (a1 + b1 + 3) >> 3;
        out[at + 1] = (c1 + d1 + 3) >> 3;
        out[at + 2] = (a1 - b1 + 3) >> 3;
        out[at + 3] = (d1 - c1 + 3) >> 3;
    }
    out
}

// 💡 逆DCT（4x4、予測へ加算して面へ書く）
fn vp8_idct_add(
    coeffs: &[i32; 16],
    plane: &mut [u8],
    stride: usize,
    x: usize,
    y: usize,
) {
    // 💡 列方向の1次元逆DCT
    let mut tmp = [0i32; 16];
    for col in 0..4 {
        let a1 = coeffs[col] + coeffs[8 + col];
        let b1 = coeffs[col] - coeffs[8 + col];
        let temp1 = (coeffs[4 + col] * 35468) >> 16;
        let temp2 =
            coeffs[12 + col] + ((coeffs[12 + col] * 20091) >> 16);
        let c1 = temp1 - temp2;
        let temp1 =
            coeffs[4 + col] + ((coeffs[4 + col] * 20091) >> 16);
        let temp2 = (coeffs[12 + col] * 35468) >> 16;
        let d1 = temp1 + temp2;
        tmp[col] = a1 + d1;
        tmp[12 + col] = a1 - d1;
        tmp[4 + col] = b1 + c1;
        tmp[8 + col] = b1 - c1;
    }
    // 💡 行方向の1次元逆DCTと予測への加算
    for row in 0..4 {
        let at = row * 4;
        let a1 = tmp[at] + tmp[at + 2];
        let b1 = tmp[at] - tmp[at + 2];
        let temp1 = (tmp[at + 1] * 35468) >> 16;
        let temp2 = tmp[at + 3] + ((tmp[at + 3] * 20091) >> 16);
        let c1 = temp1 - temp2;
        let temp1 = tmp[at + 1] + ((tmp[at + 1] * 20091) >> 16);
        let temp2 = (tmp[at + 3] * 35468) >> 16;
        let d1 = temp1 + temp2;
        let residue = [
            (a1 + d1 + 4) >> 3,
            (b1 + c1 + 4) >> 3,
            (b1 - c1 + 4) >> 3,
            (a1 - d1 + 4) >> 3,
        ];
        for (col, value) in residue.iter().enumerate() {
            let index = (y + row) * stride + x + col;
            plane[index] =
                (plane[index] as i32 + value).clamp(0, 255) as u8;
        }
    }
}

// 💡 面の画素を読む（上は127・左は129・右端は端の画素）
fn vp8_pixel(
    plane: &[u8],
    stride: usize,
    x: i32,
    y: i32,
) -> i32 {
    if y < 0 {
        return 127;
    }
    if x < 0 {
        return 129;
    }
    let x = (x as usize).min(stride - 1);
    plane[y as usize * stride + x] as i32
}

// 💡 16x16/8x8予測（DC・V・H・TM）を面へ書く
#[allow(clippy::too_many_arguments)]
fn vp8_predict_block(
    plane: &mut [u8],
    stride: usize,
    x: usize,
    y: usize,
    size: usize,
    mode: usize,
) {
    let (xi, yi) = (x as i32, y as i32);
    let above: Vec<i32> = (0..size)
        .map(|i| vp8_pixel(plane, stride, xi + i as i32, yi - 1))
        .collect();
    let left: Vec<i32> = (0..size)
        .map(|i| vp8_pixel(plane, stride, xi - 1, yi + i as i32))
        .collect();
    let corner = vp8_pixel(plane, stride, xi - 1, yi - 1);
    let dc = if x == 0 && y == 0 {
        128
    } else if y == 0 {
        (left.iter().sum::<i32>() + (size as i32) / 2)
            / size as i32
    } else if x == 0 {
        (above.iter().sum::<i32>() + (size as i32) / 2)
            / size as i32
    } else {
        (above.iter().sum::<i32>() + left.iter().sum::<i32>()
            + size as i32)
            / (2 * size as i32)
    };
    for row in 0..size {
        for col in 0..size {
            let value = match mode {
                0 => dc,
                1 => above[col],
                2 => left[row],
                _ => (left[row] + above[col] - corner).clamp(0, 255),
            };
            plane[(y + row) * stride + x + col] = value as u8;
        }
    }
}

// 💡 4x4サブブロック予測（10モード）を面へ書く
#[allow(clippy::too_many_arguments)]
fn vp8_predict_subblock(
    plane: &mut [u8],
    stride: usize,
    x: usize,
    y: usize,
    mb_x: usize,
    mb_y: usize,
    mode: usize,
) {
    let (xi, yi) = (x as i32, y as i32);
    // 💡 上の行A[-1..8]（右端サブブロックの右上はMB右上を使う）
    let mut above = [0i32; 9];
    for i in -1..8i32 {
        above[(i + 1) as usize] =
            if x % 16 == 12 && i >= 4 && y % 16 != 0 {
                vp8_pixel(
                    plane,
                    stride,
                    (mb_x * 16 + 16 + (i - 4) as usize) as i32,
                    (mb_y * 16) as i32 - 1,
                )
            } else {
                vp8_pixel(plane, stride, xi + i, yi - 1)
            };
    }
    let mut left = [0i32; 4];
    for i in 0..4i32 {
        left[i as usize] = vp8_pixel(plane, stride, xi - 1, yi + i);
    }
    // 💡 A[-1]をabove[0]、A[0]をabove[1]として読む
    let a = |i: i32| above[(i + 1) as usize];
    let avg3 = |p: i32, q: i32, r: i32| (p + q + q + r + 2) >> 2;
    let avg2 = |p: i32, q: i32| (p + q + 1) >> 1;
    // 💡 E[0..9] = L3,L2,L1,L0,P,A0,A1,A2,A3
    let e = [
        left[3], left[2], left[1], left[0], a(-1), a(0), a(1),
        a(2), a(3),
    ];
    // 💡 B_DCは端でも上4点・左4点（端は127/129）の平均
    let dc =
        ((0..4).map(|i| a(i) + left[i as usize]).sum::<i32>() + 4) >> 3;
    let mut out = [[0i32; 4]; 4];
    match mode {
        0 => out = [[dc; 4]; 4],
        1 => {
            for row in 0..4 {
                for col in 0..4 {
                    out[row][col] =
                        (left[row] + a(col as i32) - a(-1))
                            .clamp(0, 255);
                }
            }
        }
        2 => {
            for col in 0..4i32 {
                let value = avg3(a(col - 1), a(col), a(col + 1));
                for row in out.iter_mut() {
                    row[col as usize] = value;
                }
            }
        }
        3 => {
            let values = [
                avg3(a(-1), left[0], left[1]),
                avg3(left[0], left[1], left[2]),
                avg3(left[1], left[2], left[3]),
                avg3(left[2], left[3], left[3]),
            ];
            for row in 0..4 {
                out[row] = [values[row]; 4];
            }
        }
        4 => {
            // 💡 LD: 左下方向
            let d = [
                avg3(a(0), a(1), a(2)),
                avg3(a(1), a(2), a(3)),
                avg3(a(2), a(3), a(4)),
                avg3(a(3), a(4), a(5)),
                avg3(a(4), a(5), a(6)),
                avg3(a(5), a(6), a(7)),
                avg3(a(6), a(7), a(7)),
            ];
            for row in 0..4 {
                for col in 0..4 {
                    out[row][col] = d[row + col];
                }
            }
        }
        5 => {
            // 💡 RD: 右下方向
            let d = [
                avg3(e[0], e[1], e[2]),
                avg3(e[1], e[2], e[3]),
                avg3(e[2], e[3], e[4]),
                avg3(e[3], e[4], e[5]),
                avg3(e[4], e[5], e[6]),
                avg3(e[5], e[6], e[7]),
                avg3(e[6], e[7], e[8]),
            ];
            for row in 0..4 {
                for col in 0..4 {
                    out[row][col] = d[col + 3 - row];
                }
            }
        }
        6 => {
            // 💡 VR: 垂直右方向
            out[3][0] = avg3(e[1], e[2], e[3]);
            out[2][0] = avg3(e[2], e[3], e[4]);
            out[3][1] = avg3(e[3], e[4], e[5]);
            out[1][0] = out[3][1];
            out[2][1] = avg2(e[4], e[5]);
            out[0][0] = out[2][1];
            out[3][2] = avg3(e[4], e[5], e[6]);
            out[1][1] = out[3][2];
            out[2][2] = avg2(e[5], e[6]);
            out[0][1] = out[2][2];
            out[3][3] = avg3(e[5], e[6], e[7]);
            out[1][2] = out[3][3];
            out[2][3] = avg2(e[6], e[7]);
            out[0][2] = out[2][3];
            out[1][3] = avg3(e[6], e[7], e[8]);
            out[0][3] = avg2(e[7], e[8]);
        }
        7 => {
            // 💡 VL: 垂直左方向
            out[0][0] = avg2(a(0), a(1));
            out[1][0] = avg3(a(0), a(1), a(2));
            out[2][0] = avg2(a(1), a(2));
            out[0][1] = out[2][0];
            out[1][1] = avg3(a(1), a(2), a(3));
            out[3][0] = out[1][1];
            out[2][1] = avg2(a(2), a(3));
            out[0][2] = out[2][1];
            out[1][2] = avg3(a(2), a(3), a(4));
            out[3][1] = out[1][2];
            out[2][2] = avg2(a(3), a(4));
            out[0][3] = out[2][2];
            out[1][3] = avg3(a(3), a(4), a(5));
            out[3][2] = out[1][3];
            out[2][3] = avg3(a(4), a(5), a(6));
            out[3][3] = avg3(a(5), a(6), a(7));
        }
        8 => {
            // 💡 HD: 水平下方向
            out[3][0] = avg2(e[0], e[1]);
            out[3][1] = avg3(e[0], e[1], e[2]);
            out[2][0] = avg2(e[1], e[2]);
            out[3][2] = out[2][0];
            out[2][1] = avg3(e[1], e[2], e[3]);
            out[3][3] = out[2][1];
            out[2][2] = avg2(e[2], e[3]);
            out[1][0] = out[2][2];
            out[2][3] = avg3(e[2], e[3], e[4]);
            out[1][1] = out[2][3];
            out[1][2] = avg2(e[3], e[4]);
            out[0][0] = out[1][2];
            out[1][3] = avg3(e[3], e[4], e[5]);
            out[0][1] = out[1][3];
            out[0][2] = avg3(e[4], e[5], e[6]);
            out[0][3] = avg3(e[5], e[6], e[7]);
        }
        _ => {
            // 💡 HU: 水平上方向
            out[0][0] = avg2(left[0], left[1]);
            out[0][1] = avg3(left[0], left[1], left[2]);
            out[0][2] = avg2(left[1], left[2]);
            out[1][0] = out[0][2];
            out[0][3] = avg3(left[1], left[2], left[3]);
            out[1][1] = out[0][3];
            out[1][2] = avg2(left[2], left[3]);
            out[2][0] = out[1][2];
            out[1][3] = avg3(left[2], left[3], left[3]);
            out[2][1] = out[1][3];
            for row in 2..4 {
                for col in 0..4 {
                    if row == 2 && col < 2 {
                        continue;
                    }
                    out[row][col] = left[3];
                }
            }
        }
    }
    for row in 0..4 {
        for col in 0..4 {
            plane[(y + row) * stride + x + col] =
                out[row][col].clamp(0, 255) as u8;
        }
    }
}
// 📌 VP8ループフィルタ（RFC 6386 §15）
// 💡 符号付き8bitへ丸める
fn vp8_clamp8(value: i32) -> i32 {
    value.clamp(-128, 127)
}

// 💡 境界2画素を近づける共通調整（戻り値は調整量）
fn vp8_common_adjust(outer_taps: bool, seg: &mut [i32; 8]) -> i32 {
    let (p1, p0, q0, q1) = (seg[2], seg[3], seg[4], seg[5]);
    let outer = if outer_taps {
        vp8_clamp8(p1 - q1)
    } else {
        0
    };
    let a = vp8_clamp8(outer + 3 * (q0 - p0));
    let b = vp8_clamp8(a + 3) >> 3;
    let a = vp8_clamp8(a + 4) >> 3;
    seg[4] = vp8_clamp8(q0 - a);
    seg[3] = vp8_clamp8(p0 + b);
    a
}

// 💡 1セグメントへフィルタを掛ける
// 💡 kind: 0=シンプル、1=サブブロック境界、2=MB境界
fn vp8_filter_segment(
    kind: usize,
    interior: i32,
    edge_limit: i32,
    hev_threshold: i32,
    seg: &mut [i32; 8],
) {
    let (p3, p2, p1, p0) = (seg[0], seg[1], seg[2], seg[3]);
    let (q0, q1, q2, q3) = (seg[4], seg[5], seg[6], seg[7]);
    let edge = (p0 - q0).abs() * 2 + (p1 - q1).abs() / 2;
    if kind == 0 {
        if edge <= edge_limit {
            vp8_common_adjust(true, seg);
        }
        return;
    }
    let yes = edge <= edge_limit
        && (p3 - p2).abs() <= interior
        && (p2 - p1).abs() <= interior
        && (p1 - p0).abs() <= interior
        && (q3 - q2).abs() <= interior
        && (q2 - q1).abs() <= interior
        && (q1 - q0).abs() <= interior;
    if !yes {
        return;
    }
    let hev = (p1 - p0).abs() > hev_threshold
        || (q1 - q0).abs() > hev_threshold;
    if kind == 1 {
        let a = (vp8_common_adjust(hev, seg) + 1) >> 1;
        if !hev {
            seg[5] = vp8_clamp8(q1 - a);
            seg[2] = vp8_clamp8(p1 + a);
        }
    } else if hev {
        vp8_common_adjust(true, seg);
    } else {
        let w = vp8_clamp8(vp8_clamp8(p1 - q1) + 3 * (q0 - p0));
        for (p_at, q_at, mult) in [(3, 4, 27), (2, 5, 18), (1, 6, 9)]
        {
            let a = vp8_clamp8((mult * w + 63) >> 7);
            seg[q_at] = vp8_clamp8(seg[q_at] - a);
            seg[p_at] = vp8_clamp8(seg[p_at] + a);
        }
    }
}

// 💡 1本の境界（縦または横）へフィルタを掛ける
#[allow(clippy::too_many_arguments)]
fn vp8_filter_edge(
    plane: &mut [u8],
    stride: usize,
    vertical: bool,
    edge: usize,
    start: usize,
    len: usize,
    kind: usize,
    interior: i32,
    edge_limit: i32,
    hev_threshold: i32,
) {
    for i in 0..len {
        let mut seg = [0i32; 8];
        for (offset, slot) in seg.iter_mut().enumerate() {
            let across = edge + offset - 4;
            let at = if vertical {
                (start + i) * stride + across
            } else {
                across * stride + start + i
            };
            *slot = plane[at] as i32 - 128;
        }
        vp8_filter_segment(
            kind,
            interior,
            edge_limit,
            hev_threshold,
            &mut seg,
        );
        for (offset, value) in seg.iter().enumerate() {
            let across = edge + offset - 4;
            let at = if vertical {
                (start + i) * stride + across
            } else {
                across * stride + start + i
            };
            plane[at] = (value + 128) as u8;
        }
    }
}

// 💡 VP8キーフレームをRGBAへ復号する
fn vp8_decode(data: &[u8]) -> Result<RgbaImage, String> {
    let bad = || "WebP ファイルが読めませんでした。".to_string();
    if data.len() < 10 {
        return Err(bad());
    }
    let tag = data[0] as u32
        | (data[1] as u32) << 8
        | (data[2] as u32) << 16;
    if tag & 1 != 0 {
        return Err(
            "ロッシーWebP（VP8）のキーフレーム以外は加工できません。\
             PNG・GIF・BMPへ変換するか、Python版（Pillow）を\
             使ってください。"
                .to_string(),
        );
    }
    let part0_size = ((tag >> 5) & 0x7ffff) as usize;
    if data[3..6] != [0x9d, 0x01, 0x2a] {
        return Err(bad());
    }
    let width = (u16::from_le_bytes([data[6], data[7]]) & 0x3fff)
        as usize;
    let height = (u16::from_le_bytes([data[8], data[9]]) & 0x3fff)
        as usize;
    media_check_dims(width, height)?;
    let part0 = data.get(10..10 + part0_size).ok_or_else(bad)?;
    let token_data = data.get(10 + part0_size..).ok_or_else(bad)?;
    let mut reader = Vp8Bool::new(part0);
    // 💡 色空間・クランプ指定（予約ビットは読み飛ばす）
    reader.uint(2);
    // 💡 セグメンテーション
    let mut seg_enabled = false;
    let mut seg_update_map = false;
    let mut seg_abs = false;
    let mut seg_quant = [0i32; 4];
    let mut seg_filter = [0i32; 4];
    let mut seg_probs = [255u8; 3];
    if reader.bit() == 1 {
        seg_enabled = true;
        seg_update_map = reader.bit() == 1;
        if reader.bit() == 1 {
            seg_abs = reader.bit() == 1;
            for slot in seg_quant.iter_mut() {
                *slot = reader.maybe_int(7);
            }
            for slot in seg_filter.iter_mut() {
                *slot = reader.maybe_int(6);
            }
        }
        if seg_update_map {
            for slot in seg_probs.iter_mut() {
                if reader.bit() == 1 {
                    *slot = reader.uint(8) as u8;
                }
            }
        }
    }
    // 💡 ループフィルタ設定
    let filter_simple = reader.bit() == 1;
    let filter_level = reader.uint(6) as i32;
    let sharpness = reader.uint(3) as i32;
    let mut ref_deltas = [0i32; 4];
    let mut mode_deltas = [0i32; 4];
    let mut lf_deltas = false;
    if reader.bit() == 1 {
        lf_deltas = true;
        if reader.bit() == 1 {
            for slot in ref_deltas.iter_mut() {
                *slot = reader.maybe_int(6);
            }
            for slot in mode_deltas.iter_mut() {
                *slot = reader.maybe_int(6);
            }
        }
    }
    let partitions = 1usize << reader.uint(2);
    // 💡 量子化インデックスとデルタ
    let base_qi = reader.uint(7) as i32;
    let y_dc_delta = reader.maybe_int(4);
    let y2_dc_delta = reader.maybe_int(4);
    let y2_ac_delta = reader.maybe_int(4);
    let uv_dc_delta = reader.maybe_int(4);
    let uv_ac_delta = reader.maybe_int(4);
    // 💡 エントロピー確率の保持指定（単一フレームでは不要）
    reader.bit();
    // 💡 係数トークン確率の更新
    let mut coef_probs = VP8_COEF_PROBS;
    for kind in 0..4 {
        for band in 0..8 {
            for ctx in 0..3 {
                for node in 0..11 {
                    if reader.get(
                        VP8_COEF_UPDATE[kind][band][ctx][node],
                    ) == 1
                    {
                        coef_probs[kind][band][ctx][node] =
                            reader.uint(8) as u8;
                    }
                }
            }
        }
    }
    let mb_no_skip = reader.bit() == 1;
    let prob_skip = if mb_no_skip {
        reader.uint(8) as u8
    } else {
        0
    };
    // 💡 トークンパーティションを切り分ける
    let mut token_parts: Vec<&[u8]> = Vec::new();
    if partitions == 1 {
        token_parts.push(token_data);
    } else {
        let header = (partitions - 1) * 3;
        if token_data.len() < header {
            return Err(bad());
        }
        let mut at = header;
        for index in 0..partitions - 1 {
            let size = token_data[index * 3] as usize
                | (token_data[index * 3 + 1] as usize) << 8
                | (token_data[index * 3 + 2] as usize) << 16;
            token_parts.push(
                token_data.get(at..at + size).ok_or_else(bad)?,
            );
            at += size;
        }
        token_parts.push(token_data.get(at..).ok_or_else(bad)?);
    }
    let mb_cols = width.div_ceil(16);
    let mb_rows = height.div_ceil(16);
    // 💡 マクロブロックの予測モードを全部読む
    const KF_YMODE_TREE: [i32; 8] = [-4, 2, 4, 6, -0, -1, -2, -3];
    const UV_MODE_TREE: [i32; 6] = [-0, 2, -1, 4, -2, -3];
    const BMODE_TREE: [i32; 18] = [
        -0, 2, -1, 4, -2, 6, 8, 12, -3, 10, -5, -6, -4, 14, -7,
        16, -8, -9,
    ];
    const SEG_TREE: [i32; 6] = [2, 4, 0, -1, -2, -3];
    let mut mbs: Vec<Vp8Mb> = Vec::with_capacity(mb_cols * mb_rows);
    let mut above_bmodes = vec![[0usize; 4]; mb_cols];
    for _row in 0..mb_rows {
        let mut left_bmodes = [0usize; 4];
        for col in 0..mb_cols {
            let segment = if seg_enabled && seg_update_map {
                reader.tree(&SEG_TREE, &seg_probs)
            } else {
                0
            };
            let skip =
                mb_no_skip && reader.get(prob_skip) == 1;
            let y_mode =
                reader.tree(&KF_YMODE_TREE, &[145, 156, 163, 128]);
            let mut b_modes = [0usize; 16];
            if y_mode == 4 {
                for index in 0..16 {
                    let (bx, by) = (index % 4, index / 4);
                    let above_mode = if by == 0 {
                        above_bmodes[col][bx]
                    } else {
                        b_modes[index - 4]
                    };
                    let left_mode = if bx == 0 {
                        left_bmodes[by]
                    } else {
                        b_modes[index - 1]
                    };
                    b_modes[index] = reader.tree(
                        &BMODE_TREE,
                        &VP8_BMODE_PROBS[above_mode][left_mode],
                    );
                }
            } else {
                // 💡 16x16モードからサブブロックモードを導く
                let derived = [0usize, 2, 3, 1][y_mode];
                b_modes = [derived; 16];
            }
            let uv_mode =
                reader.tree(&UV_MODE_TREE, &[142, 114, 183]);
            above_bmodes[col] =
                [b_modes[12], b_modes[13], b_modes[14], b_modes[15]];
            left_bmodes =
                [b_modes[3], b_modes[7], b_modes[11], b_modes[15]];
            mbs.push(Vp8Mb {
                segment,
                skip,
                y_mode,
                b_modes,
                uv_mode,
            });
        }
    }
    // 💡 セグメントごとの逆量子化係数
    // 💡 [Y1, UV, Y2] x [DC, AC]
    let mut dequant = [[[0i32; 2]; 3]; 4];
    for (segment, factors) in dequant.iter_mut().enumerate() {
        let qi = if seg_enabled {
            if seg_abs {
                seg_quant[segment]
            } else {
                base_qi + seg_quant[segment]
            }
        } else {
            base_qi
        };
        let dc_q = |delta: i32| {
            VP8_DC_Q[(qi + delta).clamp(0, 127) as usize]
        };
        let ac_q = |delta: i32| {
            VP8_AC_Q[(qi + delta).clamp(0, 127) as usize]
        };
        factors[0] = [dc_q(y_dc_delta), ac_q(0)];
        factors[1] = [dc_q(uv_dc_delta).min(132), ac_q(uv_ac_delta)];
        factors[2] = [
            dc_q(y2_dc_delta) * 2,
            (ac_q(y2_ac_delta) * 155 / 100).max(8),
        ];
    }
    // 💡 YUV面を再構成する
    let y_stride = mb_cols * 16;
    let uv_stride = mb_cols * 8;
    let mut y_plane = vec![0u8; y_stride * mb_rows * 16];
    let mut u_plane = vec![0u8; uv_stride * mb_rows * 8];
    let mut v_plane = vec![0u8; uv_stride * mb_rows * 8];
    let mut token_readers: Vec<Vp8Bool> =
        token_parts.iter().map(|part| Vp8Bool::new(part)).collect();
    // 💡 非ゼロ係数の文脈（上方向は列ごと、左方向は行ごと）
    let mut above_y = vec![[false; 4]; mb_cols];
    let mut above_u = vec![[false; 2]; mb_cols];
    let mut above_v = vec![[false; 2]; mb_cols];
    let mut above_y2 = vec![false; mb_cols];
    for row in 0..mb_rows {
        let mut left_y = [false; 4];
        let mut left_u = [false; 2];
        let mut left_v = [false; 2];
        let mut left_y2 = false;
        for col in 0..mb_cols {
            let mb = &mbs[row * mb_cols + col];
            let factors = &dequant[mb.segment];
            let token = &mut token_readers[row % partitions];
            // 💡 係数を復号する（Y2、Y、U、Vの順）
            let mut y_coeffs = [[0i32; 16]; 16];
            let mut u_coeffs = [[0i32; 16]; 4];
            let mut v_coeffs = [[0i32; 16]; 4];
            if !mb.skip {
                let mut y2_dc = [0i32; 16];
                if mb.y_mode != 4 {
                    let context = above_y2[col] as usize
                        + left_y2 as usize;
                    let (coeffs, has) = vp8_decode_block(
                        token, &coef_probs, 1, 0, context,
                    );
                    above_y2[col] = has;
                    left_y2 = has;
                    let mut dequantized = [0i32; 16];
                    for (index, value) in coeffs.iter().enumerate() {
                        let factor = if index == 0 {
                            factors[2][0]
                        } else {
                            factors[2][1]
                        };
                        dequantized[VP8_ZIGZAG[index]] =
                            value * factor;
                    }
                    y2_dc = vp8_inv_walsh(&dequantized);
                }
                for index in 0..16 {
                    let (bx, by) = (index % 4, index / 4);
                    let context = above_y[col][bx] as usize
                        + left_y[by] as usize;
                    let (block_type, first) = if mb.y_mode == 4 {
                        (3, 0)
                    } else {
                        (0, 1)
                    };
                    let (coeffs, has) = vp8_decode_block(
                        token,
                        &coef_probs,
                        block_type,
                        first,
                        context,
                    );
                    above_y[col][bx] = has;
                    left_y[by] = has;
                    for (at, value) in coeffs.iter().enumerate() {
                        let factor = if at == 0 {
                            factors[0][0]
                        } else {
                            factors[0][1]
                        };
                        y_coeffs[index][VP8_ZIGZAG[at]] =
                            value * factor;
                    }
                    if mb.y_mode != 4 {
                        y_coeffs[index][0] = y2_dc[index];
                    }
                }
                for (plane_coeffs, above, left) in [
                    (&mut u_coeffs, &mut above_u, &mut left_u),
                    (&mut v_coeffs, &mut above_v, &mut left_v),
                ] {
                    for index in 0..4 {
                        let (bx, by) = (index % 2, index / 2);
                        let context = above[col][bx] as usize
                            + left[by] as usize;
                        let (coeffs, has) = vp8_decode_block(
                            token, &coef_probs, 2, 0, context,
                        );
                        above[col][bx] = has;
                        left[by] = has;
                        for (at, value) in
                            coeffs.iter().enumerate()
                        {
                            let factor = if at == 0 {
                                factors[1][0]
                            } else {
                                factors[1][1]
                            };
                            plane_coeffs[index][VP8_ZIGZAG[at]] =
                                value * factor;
                        }
                    }
                }
            } else {
                // 💡 スキップ時は文脈を空にする（Y2はB_PREDで保持）
                above_y[col] = [false; 4];
                left_y = [false; 4];
                above_u[col] = [false; 2];
                left_u = [false; 2];
                above_v[col] = [false; 2];
                left_v = [false; 2];
                if mb.y_mode != 4 {
                    above_y2[col] = false;
                    left_y2 = false;
                }
            }
            // 💡 予測して残差を加える（B_PREDは再構成済みの
            // 💡 隣接サブブロックで予測するため1つずつ進める）
            if mb.y_mode == 4 {
                for index in 0..16 {
                    vp8_predict_subblock(
                        &mut y_plane,
                        y_stride,
                        col * 16 + (index % 4) * 4,
                        row * 16 + (index / 4) * 4,
                        col,
                        row,
                        mb.b_modes[index],
                    );
                    vp8_idct_add(
                        &y_coeffs[index],
                        &mut y_plane,
                        y_stride,
                        col * 16 + (index % 4) * 4,
                        row * 16 + (index / 4) * 4,
                    );
                }
            } else {
                vp8_predict_block(
                    &mut y_plane,
                    y_stride,
                    col * 16,
                    row * 16,
                    16,
                    mb.y_mode,
                );
                for index in 0..16 {
                    vp8_idct_add(
                        &y_coeffs[index],
                        &mut y_plane,
                        y_stride,
                        col * 16 + (index % 4) * 4,
                        row * 16 + (index / 4) * 4,
                    );
                }
            }
            for plane in [&mut u_plane, &mut v_plane] {
                vp8_predict_block(
                    plane,
                    uv_stride,
                    col * 8,
                    row * 8,
                    8,
                    mb.uv_mode,
                );
            }
            for index in 0..4 {
                vp8_idct_add(
                    &u_coeffs[index],
                    &mut u_plane,
                    uv_stride,
                    col * 8 + (index % 2) * 4,
                    row * 8 + (index / 2) * 4,
                );
                vp8_idct_add(
                    &v_coeffs[index],
                    &mut v_plane,
                    uv_stride,
                    col * 8 + (index % 2) * 4,
                    row * 8 + (index / 2) * 4,
                );
            }
        }
    }
    // 💡 ループフィルタをMB順に掛ける（RFC 6386 §15.1）
    for row in 0..mb_rows {
        for col in 0..mb_cols {
            let mb = &mbs[row * mb_cols + col];
            let mut level = filter_level;
            if seg_enabled {
                level = if seg_abs {
                    seg_filter[mb.segment]
                } else {
                    level + seg_filter[mb.segment]
                };
            }
            if lf_deltas {
                level += ref_deltas[0];
                if mb.y_mode == 4 {
                    level += mode_deltas[0];
                }
            }
            let level = level.clamp(0, 63);
            if level == 0 {
                continue;
            }
            let mut interior = level;
            if sharpness > 0 {
                interior >>= if sharpness > 4 { 2 } else { 1 };
                interior = interior.min(9 - sharpness);
            }
            let interior = interior.max(1);
            let mb_limit = (level + 2) * 2 + interior;
            let sub_limit = level * 2 + interior;
            let hev_threshold = if level >= 40 {
                2
            } else if level >= 15 {
                1
            } else {
                0
            };
            // 💡 係数なしの16x16予測では内側境界を飛ばす
            let inner = mb.y_mode == 4 || !mb.skip;
            // 💡 (面, stride, MB寸法) の組。シンプルは輝度のみ
            let mut planes: Vec<(&mut [u8], usize, usize)> =
                vec![(&mut y_plane, y_stride, 16)];
            if !filter_simple {
                planes.push((&mut u_plane, uv_stride, 8));
                planes.push((&mut v_plane, uv_stride, 8));
            }
            for (plane, stride, size) in planes {
                let (x0, y0) = (col * size, row * size);
                let mb_kind = if filter_simple { 0 } else { 2 };
                let sub_kind = if filter_simple { 0 } else { 1 };
                // 💡 1. 左のMB境界、2. 縦のサブブロック境界
                if col > 0 {
                    vp8_filter_edge(
                        plane, stride, true, x0, y0, size, mb_kind,
                        interior, mb_limit, hev_threshold,
                    );
                }
                if inner {
                    for at in [4, 8, 12] {
                        if at < size {
                            vp8_filter_edge(
                                plane, stride, true, x0 + at, y0,
                                size, sub_kind, interior, sub_limit,
                                hev_threshold,
                            );
                        }
                    }
                }
                // 💡 3. 上のMB境界、4. 横のサブブロック境界
                if row > 0 {
                    vp8_filter_edge(
                        plane, stride, false, y0, x0, size, mb_kind,
                        interior, mb_limit, hev_threshold,
                    );
                }
                if inner {
                    for at in [4, 8, 12] {
                        if at < size {
                            vp8_filter_edge(
                                plane, stride, false, y0 + at, x0,
                                size, sub_kind, interior, sub_limit,
                                hev_threshold,
                            );
                        }
                    }
                }
            }
        }
    }
    // 💡 YUV（BT.601限定レンジ）からRGBAへ変換する
    // 💡 色差は双線形補間で拡大する
    let chroma = |plane: &[u8], x: usize, y: usize| -> f64 {
        let fx = (x as f64 - 0.5) / 2.0;
        let fy = (y as f64 - 0.5) / 2.0;
        let x0 = fx.floor().clamp(0.0, (uv_stride - 1) as f64);
        let y0 = fy.floor().clamp(
            0.0,
            (mb_rows * 8 - 1) as f64,
        );
        let x1 = (x0 + 1.0).min((uv_stride - 1) as f64);
        let y1 = (y0 + 1.0).min((mb_rows * 8 - 1) as f64);
        let tx = (fx - x0).clamp(0.0, 1.0);
        let ty = (fy - y0).clamp(0.0, 1.0);
        let at = |px: f64, py: f64| {
            plane[py as usize * uv_stride + px as usize] as f64
        };
        (at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx) * (1.0 - ty)
            + (at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx) * ty
    };
    let mut image = RgbaImage::filled(width, height, [0, 0, 0, 255]);
    for y in 0..height {
        for x in 0..width {
            let luma = y_plane[y * y_stride + x] as f64;
            let u = chroma(&u_plane, x, y) - 128.0;
            let v = chroma(&v_plane, x, y) - 128.0;
            let base = 1.164 * (luma - 16.0);
            let clamp = |value: f64| {
                value.round().clamp(0.0, 255.0) as u8
            };
            image.set(x as i64, y as i64, [
                clamp(base + 1.596 * v),
                clamp(base - 0.813 * v - 0.391 * u),
                clamp(base + 2.018 * u),
                255,
            ]);
        }
    }
    Ok(image)
}

// 📌 VP8（ロッシーWebP）符号化
// 💡 キーフレームを自前符号化する。予測は16x16/8x8の
// 💡 DC・V・H・TMから誤差最小のものを選び、ループフィルタは
// 💡 掛けない（level 0）。量子化インデックスは固定で、
// 💡 画質はPillow既定（品質80相当）を目安にする

// 💡 VP8のブール算術符号器（RFC 6386 7章、復号器と対）
struct Vp8BoolWriter {
    low: u32,
    range: u32,
    count: i32,
    out: Vec<u8>,
}

impl Vp8BoolWriter {
    // 💡 符号器を作る
    fn new() -> Vp8BoolWriter {
        Vp8BoolWriter {
            low: 0,
            range: 255,
            count: -24,
            out: Vec::new(),
        }
    }

    // 💡 確率prob/256で0になるブール値を書く
    fn put(&mut self, prob: u8, bit: u32) {
        let split =
            1 + (((self.range - 1) * prob as u32) >> 8);
        if bit == 1 {
            self.low += split;
            self.range -= split;
        } else {
            self.range = split;
        }
        while self.range < 128 {
            self.low <<= 1;
            self.range <<= 1;
            self.count += 1;
            if self.count == 0 {
                // 💡 上位バイトが確定する（low+rangeの上限から
                // 💡 桁上がりは起きない）
                self.out.push((self.low >> 24) as u8);
                self.low &= 0x00ff_ffff;
                self.count = -8;
            }
        }
    }

    // 💡 等確率の1ビットを書く
    fn bit(&mut self, bit: u32) {
        self.put(128, bit);
    }

    // 💡 等確率のnビット符号なし整数を書く
    fn uint(&mut self, value: u32, bits: u32) {
        for at in (0..bits).rev() {
            self.bit((value >> at) & 1);
        }
    }

    // 💡 木符号化された値を書く（葉は負数で表す）
    fn tree(&mut self, tree: &[i32], probs: &[u8], value: usize) {
        // 💡 葉までの経路（節位置, ビット）を探す
        fn find(
            tree: &[i32],
            index: usize,
            value: usize,
            path: &mut Vec<(usize, u32)>,
        ) -> bool {
            for bit in 0..2usize {
                let next = tree[index + bit];
                path.push((index, bit as u32));
                if next <= 0 {
                    if (-next) as usize == value {
                        return true;
                    }
                } else if find(tree, next as usize, value, path) {
                    return true;
                }
                path.pop();
            }
            false
        }
        let mut path = Vec::new();
        find(tree, 0, value, &mut path);
        for (index, bit) in path {
            self.put(probs[index / 2], bit);
        }
    }

    // 💡 残りを0ビットで流して終える
    fn finish(mut self) -> Vec<u8> {
        for _ in 0..32 {
            self.bit(0);
        }
        self.out
    }
}

// 💡 係数ブロック1つを符号化する（復号器と対のトークン列）
// 💡 coeffsはジグザグ順の量子化係数。非ゼロ有無を返す
fn vp8_encode_block(
    writer: &mut Vp8BoolWriter,
    block_type: usize,
    first: usize,
    context: usize,
    coeffs: &[i32; 16],
) -> bool {
    let mut ctx = context;
    let mut prev_zero = false;
    let mut has_nonzero = false;
    for index in first..16 {
        let table = &VP8_COEF_PROBS[block_type][VP8_BANDS[index]]
            [ctx];
        let rest_zero =
            coeffs[index..].iter().all(|value| *value == 0);
        if rest_zero && !prev_zero {
            // 💡 EOB
            writer.put(table[0], 0);
            break;
        }
        if !prev_zero {
            writer.put(table[0], 1);
        }
        let value = coeffs[index];
        if value == 0 {
            writer.put(table[1], 0);
            ctx = 0;
            prev_zero = true;
            continue;
        }
        has_nonzero = true;
        writer.put(table[1], 1);
        let magnitude = value.unsigned_abs() as i32;
        // 💡 トークン木（復号側の分岐と対にする）
        let (token, extra, extra_bits) = if magnitude <= 4 {
            (magnitude as usize, 0, 0usize)
        } else {
            let bases = [5, 7, 11, 19, 35, 67];
            let mut token = 10usize;
            for (at, base) in bases.iter().enumerate() {
                let bits = VP8_PCAT[at].len();
                if magnitude < base + (1 << bits) {
                    token = at + 5;
                    break;
                }
            }
            let at = token - 5;
            (token, magnitude - bases[at], VP8_PCAT[at].len())
        };
        match token {
            1 => writer.put(table[2], 0),
            2..=4 => {
                writer.put(table[2], 1);
                writer.put(table[3], 0);
                if token == 2 {
                    writer.put(table[4], 0);
                } else if token == 3 {
                    writer.put(table[4], 1);
                    writer.put(table[5], 0);
                } else {
                    writer.put(table[4], 1);
                    writer.put(table[5], 1);
                }
            }
            5 | 6 => {
                writer.put(table[2], 1);
                writer.put(table[3], 1);
                writer.put(table[6], 0);
                writer.put(table[7], (token - 5) as u32);
            }
            7 | 8 => {
                writer.put(table[2], 1);
                writer.put(table[3], 1);
                writer.put(table[6], 1);
                writer.put(table[8], 0);
                writer.put(table[9], (token - 7) as u32);
            }
            _ => {
                writer.put(table[2], 1);
                writer.put(table[3], 1);
                writer.put(table[6], 1);
                writer.put(table[8], 1);
                writer.put(table[10], (token - 9) as u32);
            }
        }
        if token >= 5 {
            for at in (0..extra_bits).rev() {
                writer.put(
                    VP8_PCAT[token - 5][extra_bits - 1 - at],
                    ((extra >> at) & 1) as u32,
                );
            }
        }
        writer.put(128, u32::from(value < 0));
        ctx = if magnitude == 1 { 1 } else { 2 };
        prev_zero = false;
    }
    has_nonzero
}

// 💡 順DCT（4x4、逆DCTの転置に合わせた浮動小数点版）
fn vp8_fdct(residual: &[i32; 16]) -> [f64; 16] {
    // 💡 逆変換行列A（残差 = A・係数・A転置 / 8）なので
    // 💡 順変換は係数 = A転置・残差・A / 2
    const A: [[f64; 4]; 4] = [
        [1.0, 1.306562965, 1.0, 0.541196100],
        [1.0, 0.541196100, -1.0, -1.306562965],
        [1.0, -0.541196100, -1.0, 1.306562965],
        [1.0, -1.306562965, 1.0, -0.541196100],
    ];
    let mut tmp = [0.0f64; 16];
    for row in 0..4 {
        for col in 0..4 {
            tmp[row * 4 + col] = (0..4)
                .map(|at| {
                    A[at][row] * residual[at * 4 + col] as f64
                })
                .sum();
        }
    }
    let mut out = [0.0f64; 16];
    for row in 0..4 {
        for col in 0..4 {
            out[row * 4 + col] = (0..4)
                .map(|at| tmp[row * 4 + at] * A[at][col])
                .sum::<f64>()
                / 2.0;
        }
    }
    out
}

// 💡 順WHT（YのDC係数16個をY2係数へ）
fn vp8_fwd_walsh(input: &[i32; 16]) -> [f64; 16] {
    // 💡 逆WHTがH・係数・H / 8なので順変換はH・DC・H / 2
    let mut tmp = [0.0f64; 16];
    for col in 0..4 {
        let (a, b, c, d) = (
            input[col] as f64,
            input[4 + col] as f64,
            input[8 + col] as f64,
            input[12 + col] as f64,
        );
        tmp[col] = a + b + c + d;
        tmp[4 + col] = a + b - c - d;
        tmp[8 + col] = a - b - c + d;
        tmp[12 + col] = a - b + c - d;
    }
    let mut out = [0.0f64; 16];
    for row in 0..4 {
        let at = row * 4;
        let (a, b, c, d) =
            (tmp[at], tmp[at + 1], tmp[at + 2], tmp[at + 3]);
        out[at] = (a + b + c + d) / 2.0;
        out[at + 1] = (a + b - c - d) / 2.0;
        out[at + 2] = (a - b - c + d) / 2.0;
        out[at + 3] = (a - b + c - d) / 2.0;
    }
    out
}

// 💡 係数を量子化する（丸めは最近傍、大きさは符号化上限内）
fn vp8_quantize(value: f64, factor: i32) -> i32 {
    let magnitude =
        ((value.abs() + factor as f64 / 2.0) / factor as f64)
            .floor() as i32;
    let magnitude = magnitude.min(2047);
    if value < 0.0 {
        -magnitude
    } else {
        magnitude
    }
}

// 💡 16x16/8x8予測の値を読む（面へは書かない、モード選択用）
fn vp8_predict_values(
    plane: &[u8],
    stride: usize,
    x: usize,
    y: usize,
    size: usize,
    mode: usize,
) -> Vec<i32> {
    let (xi, yi) = (x as i32, y as i32);
    let above: Vec<i32> = (0..size)
        .map(|i| vp8_pixel(plane, stride, xi + i as i32, yi - 1))
        .collect();
    let left: Vec<i32> = (0..size)
        .map(|i| vp8_pixel(plane, stride, xi - 1, yi + i as i32))
        .collect();
    let corner = vp8_pixel(plane, stride, xi - 1, yi - 1);
    let dc = if x == 0 && y == 0 {
        128
    } else if y == 0 {
        (left.iter().sum::<i32>() + (size as i32) / 2)
            / size as i32
    } else if x == 0 {
        (above.iter().sum::<i32>() + (size as i32) / 2)
            / size as i32
    } else {
        (above.iter().sum::<i32>() + left.iter().sum::<i32>()
            + size as i32)
            / (2 * size as i32)
    };
    let mut out = vec![0i32; size * size];
    for row in 0..size {
        for col in 0..size {
            out[row * size + col] = match mode {
                0 => dc,
                1 => above[col],
                2 => left[row],
                _ => (left[row] + above[col] - corner).clamp(0, 255),
            };
        }
    }
    out
}

// 💡 RGBA画像をVP8キーフレームへ符号化する（alphaは含まない）
fn vp8_encode(image: &RgbaImage) -> Vec<u8> {
    let (width, height) = (image.width, image.height);
    let mb_cols = width.div_ceil(16);
    let mb_rows = height.div_ceil(16);
    let y_stride = mb_cols * 16;
    let uv_stride = mb_cols * 8;
    // 💡 BT.601限定レンジのYUVへ変換し、色差は2x2平均で落とす
    let mut y_src = vec![0u8; y_stride * mb_rows * 16];
    let mut u_src = vec![128u8; uv_stride * mb_rows * 8];
    let mut v_src = vec![128u8; uv_stride * mb_rows * 8];
    let pixel = |x: usize, y: usize| {
        image.get(x.min(width - 1), y.min(height - 1))
    };
    for y in 0..mb_rows * 16 {
        for x in 0..y_stride {
            let [r, g, b, _] = pixel(x, y);
            let (r, g, b) = (r as f64, g as f64, b as f64);
            y_src[y * y_stride + x] =
                (16.0 + 0.2568 * r + 0.5041 * g + 0.0979 * b)
                    .round()
                    .clamp(0.0, 255.0) as u8;
        }
    }
    for y in 0..mb_rows * 8 {
        for x in 0..uv_stride {
            let (mut u, mut v) = (0.0f64, 0.0f64);
            for dy in 0..2 {
                for dx in 0..2 {
                    let [r, g, b, _] =
                        pixel(x * 2 + dx, y * 2 + dy);
                    let (r, g, b) =
                        (r as f64, g as f64, b as f64);
                    u += 128.0 - 0.1482 * r - 0.2910 * g
                        + 0.4392 * b;
                    v += 128.0 + 0.4392 * r - 0.3678 * g
                        - 0.0714 * b;
                }
            }
            u_src[y * uv_stride + x] =
                (u / 4.0).round().clamp(0.0, 255.0) as u8;
            v_src[y * uv_stride + x] =
                (v / 4.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    // 💡 量子化（デルタなし、セグメントなし）
    let qi = 32usize;
    let y_ac_q = VP8_AC_Q[qi];
    let uv_dc_q = VP8_DC_Q[qi].min(132);
    let uv_ac_q = VP8_AC_Q[qi];
    let y2_dc_q = VP8_DC_Q[qi] * 2;
    let y2_ac_q = (VP8_AC_Q[qi] * 155 / 100).max(8);
    // 💡 再構成面（予測の参照は復号側とそろえる）
    let mut y_plane = vec![0u8; y_stride * mb_rows * 16];
    let mut u_plane = vec![0u8; uv_stride * mb_rows * 8];
    let mut v_plane = vec![0u8; uv_stride * mb_rows * 8];
    let mut header = Vp8BoolWriter::new();
    let mut tokens = Vp8BoolWriter::new();
    // 💡 フレームヘッダ（色空間・セグメント・フィルタ等）
    header.uint(0, 2);
    header.bit(0);
    header.bit(0);
    header.uint(0, 6);
    header.uint(0, 3);
    header.bit(0);
    header.uint(0, 2);
    header.uint(qi as u32, 7);
    for _ in 0..5 {
        header.bit(0);
    }
    header.bit(0);
    for kind in 0..4 {
        for band in 0..8 {
            for ctx in 0..3 {
                for node in 0..11 {
                    header.put(
                        VP8_COEF_UPDATE[kind][band][ctx][node],
                        0,
                    );
                }
            }
        }
    }
    header.bit(0);
    const KF_YMODE_TREE: [i32; 8] = [-4, 2, 4, 6, -0, -1, -2, -3];
    const UV_MODE_TREE: [i32; 6] = [-0, 2, -1, 4, -2, -3];
    // 💡 非ゼロ係数の文脈（復号側と同じ追跡）
    let mut above_y = vec![[false; 4]; mb_cols];
    let mut above_u = vec![[false; 2]; mb_cols];
    let mut above_v = vec![[false; 2]; mb_cols];
    let mut above_y2 = vec![false; mb_cols];
    for row in 0..mb_rows {
        let mut left_y = [false; 4];
        let mut left_u = [false; 2];
        let mut left_v = [false; 2];
        let mut left_y2 = false;
        for col in 0..mb_cols {
            // 💡 輝度モードを誤差最小で選ぶ
            let mut best_y = (0usize, i64::MAX);
            for mode in 0..4 {
                let predicted = vp8_predict_values(
                    &y_plane,
                    y_stride,
                    col * 16,
                    row * 16,
                    16,
                    mode,
                );
                let mut cost = 0i64;
                for dy in 0..16 {
                    for dx in 0..16 {
                        let src = y_src
                            [(row * 16 + dy) * y_stride
                                + col * 16
                                + dx] as i32;
                        cost += (src - predicted[dy * 16 + dx])
                            .unsigned_abs() as i64;
                    }
                }
                if cost < best_y.1 {
                    best_y = (mode, cost);
                }
            }
            let y_mode = best_y.0;
            // 💡 色差モードも同様（U・V共通）
            let mut best_uv = (0usize, i64::MAX);
            for mode in 0..4 {
                let mut cost = 0i64;
                for (plane, src_plane) in
                    [(&u_plane, &u_src), (&v_plane, &v_src)]
                {
                    let predicted = vp8_predict_values(
                        plane,
                        uv_stride,
                        col * 8,
                        row * 8,
                        8,
                        mode,
                    );
                    for dy in 0..8 {
                        for dx in 0..8 {
                            let src = src_plane
                                [(row * 8 + dy) * uv_stride
                                    + col * 8
                                    + dx] as i32;
                            cost += (src
                                - predicted[dy * 8 + dx])
                                .unsigned_abs()
                                as i64;
                        }
                    }
                }
                if cost < best_uv.1 {
                    best_uv = (mode, cost);
                }
            }
            let uv_mode = best_uv.0;
            header.tree(
                &KF_YMODE_TREE,
                &[145, 156, 163, 128],
                y_mode,
            );
            header.tree(&UV_MODE_TREE, &[142, 114, 183], uv_mode);
            // 💡 予測を再構成面へ書き、残差を変換・量子化する
            vp8_predict_block(
                &mut y_plane,
                y_stride,
                col * 16,
                row * 16,
                16,
                y_mode,
            );
            let mut y_coeffs = [[0i32; 16]; 16];
            let mut y_dcs = [0i32; 16];
            for index in 0..16 {
                let (bx, by) = (index % 4, index / 4);
                let mut residual = [0i32; 16];
                for dy in 0..4 {
                    for dx in 0..4 {
                        let at = (row * 16 + by * 4 + dy)
                            * y_stride
                            + col * 16
                            + bx * 4
                            + dx;
                        residual[dy * 4 + dx] =
                            y_src[at] as i32 - y_plane[at] as i32;
                    }
                }
                let coeffs = vp8_fdct(&residual);
                y_dcs[index] =
                    coeffs[0].round() as i32;
                for at in 1..16 {
                    y_coeffs[index][at] =
                        vp8_quantize(coeffs[at], y_ac_q);
                }
            }
            // 💡 DCはWHTしてY2として符号化し、再構成へ戻す
            let y2 = vp8_fwd_walsh(&y_dcs);
            let mut y2_coeffs = [0i32; 16];
            for at in 0..16 {
                let factor = if at == 0 { y2_dc_q } else { y2_ac_q };
                y2_coeffs[at] = vp8_quantize(y2[at], factor);
            }
            let context = above_y2[col] as usize + left_y2 as usize;
            let mut y2_zigzag = [0i32; 16];
            for at in 0..16 {
                y2_zigzag[at] = y2_coeffs[VP8_ZIGZAG[at]];
            }
            let has = vp8_encode_block(
                &mut tokens,
                1,
                0,
                context,
                &y2_zigzag,
            );
            above_y2[col] = has;
            left_y2 = has;
            let mut y2_dequant = [0i32; 16];
            for at in 0..16 {
                let factor = if at == 0 { y2_dc_q } else { y2_ac_q };
                y2_dequant[at] = y2_coeffs[at] * factor;
            }
            let recon_dcs = vp8_inv_walsh(&y2_dequant);
            for index in 0..16 {
                let (bx, by) = (index % 4, index / 4);
                let context = above_y[col][bx] as usize
                    + left_y[by] as usize;
                let mut zigzag = [0i32; 16];
                for at in 0..16 {
                    zigzag[at] = y_coeffs[index][VP8_ZIGZAG[at]];
                }
                let has = vp8_encode_block(
                    &mut tokens,
                    0,
                    1,
                    context,
                    &zigzag,
                );
                above_y[col][bx] = has;
                left_y[by] = has;
                // 💡 再構成（逆量子化＋逆DCTを予測へ加算）
                let mut dequant = [0i32; 16];
                for at in 1..16 {
                    dequant[at] = y_coeffs[index][at] * y_ac_q;
                }
                dequant[0] = recon_dcs[index];
                vp8_idct_add(
                    &dequant,
                    &mut y_plane,
                    y_stride,
                    col * 16 + bx * 4,
                    row * 16 + by * 4,
                );
            }
            // 💡 色差（U・Vの順）
            for (plane, src_plane, above, left) in [
                (&mut u_plane, &u_src, &mut above_u, &mut left_u),
                (&mut v_plane, &v_src, &mut above_v, &mut left_v),
            ] {
                vp8_predict_block(
                    plane,
                    uv_stride,
                    col * 8,
                    row * 8,
                    8,
                    uv_mode,
                );
                for index in 0..4 {
                    let (bx, by) = (index % 2, index / 2);
                    let mut residual = [0i32; 16];
                    for dy in 0..4 {
                        for dx in 0..4 {
                            let at = (row * 8 + by * 4 + dy)
                                * uv_stride
                                + col * 8
                                + bx * 4
                                + dx;
                            residual[dy * 4 + dx] =
                                src_plane[at] as i32
                                    - plane[at] as i32;
                        }
                    }
                    let coeffs = vp8_fdct(&residual);
                    let mut quantized = [0i32; 16];
                    for at in 0..16 {
                        let factor =
                            if at == 0 { uv_dc_q } else { uv_ac_q };
                        quantized[at] =
                            vp8_quantize(coeffs[at], factor);
                    }
                    let context = above[col][bx] as usize
                        + left[by] as usize;
                    let mut zigzag = [0i32; 16];
                    for at in 0..16 {
                        zigzag[at] = quantized[VP8_ZIGZAG[at]];
                    }
                    let has = vp8_encode_block(
                        &mut tokens,
                        2,
                        0,
                        context,
                        &zigzag,
                    );
                    above[col][bx] = has;
                    left[by] = has;
                    let mut dequant = [0i32; 16];
                    for at in 0..16 {
                        let factor =
                            if at == 0 { uv_dc_q } else { uv_ac_q };
                        dequant[at] = quantized[at] * factor;
                    }
                    vp8_idct_add(
                        &dequant,
                        plane,
                        uv_stride,
                        col * 8 + bx * 4,
                        row * 8 + by * 4,
                    );
                }
            }
        }
    }
    let part0 = header.finish();
    let token_data = tokens.finish();
    let mut out = Vec::new();
    let tag = ((part0.len() as u32) << 5) | (1 << 4);
    out.extend_from_slice(&tag.to_le_bytes()[..3]);
    out.extend_from_slice(&[0x9d, 0x01, 0x2a]);
    out.extend_from_slice(&(width as u16).to_le_bytes());
    out.extend_from_slice(&(height as u16).to_le_bytes());
    out.extend_from_slice(&part0);
    out.extend_from_slice(&token_data);
    out
}

// 💡 alpha面をALPHチャンク本体へ符号化する（VP8L圧縮）
fn webp_alpha_encode(image: &RgbaImage) -> Vec<u8> {
    let mut alpha_image = RgbaImage::filled(
        image.width,
        image.height,
        [0, 0, 0, 255],
    );
    for (slot, pixel) in alpha_image
        .pixels
        .iter_mut()
        .zip(image.pixels.iter())
    {
        slot[1] = pixel[3];
    }
    // 💡 VP8Lの署名・寸法（先頭5バイト）はALPHでは省略される
    let body = vp8l_encode(&alpha_image);
    let mut out = vec![0x01];
    out.extend_from_slice(&body[5..]);
    out
}

// 💡 RGBA画像をロッシーWebP（VP8、alphaはALPH）へ符号化する
fn webp_encode_lossy(image: &RgbaImage) -> Vec<u8> {
    let mut chunks = Vec::new();
    let alpha_used =
        image.pixels.iter().any(|pixel| pixel[3] < 255);
    if alpha_used {
        let mut vp8x = vec![0x10, 0, 0, 0];
        for size in [image.width - 1, image.height - 1] {
            vp8x.extend_from_slice(&[
                (size & 0xff) as u8,
                ((size >> 8) & 0xff) as u8,
                ((size >> 16) & 0xff) as u8,
            ]);
        }
        webp_chunk(&mut chunks, b"VP8X", &vp8x);
        webp_chunk(
            &mut chunks,
            b"ALPH",
            &webp_alpha_encode(image),
        );
    }
    webp_chunk(&mut chunks, b"VP8 ", &vp8_encode(image));
    webp_wrap(&chunks)
}

// 💡 ALPHチャンクからalpha面を読む
fn webp_alpha(
    body: &[u8],
    width: usize,
    height: usize,
) -> Result<Vec<u8>, String> {
    let bad = || "WebP ファイルが読めませんでした。".to_string();
    let header = *body.first().ok_or_else(bad)?;
    let compression = header & 0x03;
    let filter = (header >> 2) & 0x03;
    let data = &body[1..];
    let mut alpha = if compression == 1 {
        // 💡 VP8Lで圧縮され、alphaは緑チャンネルに入る
        // 💡 署名・寸法は省略され、寸法はキャンバスから分かる
        let mut reader = Vp8lReader::new(data);
        let image = vp8l_decode_body(&mut reader, width, height)?;
        if image.width != width || image.height != height {
            return Err(bad());
        }
        image.pixels.iter().map(|pixel| pixel[1]).collect()
    } else if compression == 0 {
        if data.len() < width * height {
            return Err(bad());
        }
        data[..width * height].to_vec()
    } else {
        return Err(bad());
    };
    // 💡 予測フィルタを戻す
    if filter != 0 {
        for y in 0..height {
            for x in 0..width {
                let at = y * width + x;
                let left = if x > 0 { alpha[at - 1] } else { 0 };
                let above = if y > 0 { alpha[at - width] } else { 0 };
                let above_left = if x > 0 && y > 0 {
                    alpha[at - width - 1]
                } else {
                    0
                };
                let predictor = match filter {
                    1 => {
                        if x > 0 {
                            left
                        } else {
                            above
                        }
                    }
                    2 => {
                        if y > 0 {
                            above
                        } else {
                            left
                        }
                    }
                    _ => (left as i32 + above as i32
                        - above_left as i32)
                        .clamp(0, 255) as u8,
                };
                alpha[at] = alpha[at].wrapping_add(predictor);
            }
        }
    }
    Ok(alpha)
}

// 💡 画像へalpha面を適用する
fn webp_apply_alpha(image: &mut RgbaImage, alpha: &[u8]) {
    for (pixel, value) in image.pixels.iter_mut().zip(alpha.iter()) {
        pixel[3] = *value;
    }
}

// 💡 RIFFチャンクを列挙する（種類, 中身）
fn webp_chunks(data: &[u8]) -> Result<Vec<([u8; 4], &[u8])>, String> {
    let bad = || "WebP ファイルが読めませんでした。".to_string();
    if data.len() < 12
        || !data.starts_with(b"RIFF")
        || &data[8..12] != b"WEBP"
    {
        return Err(bad());
    }
    let mut chunks = Vec::new();
    let mut pos = 12usize;
    while pos + 8 <= data.len() {
        let kind: [u8; 4] =
            data[pos..pos + 4].try_into().map_err(|_| bad())?;
        let size = u32::from_le_bytes([
            data[pos + 4],
            data[pos + 5],
            data[pos + 6],
            data[pos + 7],
        ]) as usize;
        let body = data
            .get(pos + 8..pos + 8 + size)
            .ok_or_else(bad)?;
        chunks.push((kind, body));
        pos += 8 + size + (size & 1);
    }
    Ok(chunks)
}

// 💡 WebPを全フレーム復号する（VP8・VP8Lとアニメーション）
fn webp_decode_all(data: &[u8]) -> Result<AnimatedImage, String> {
    let bad = || "WebP ファイルが読めませんでした。".to_string();
    let chunks = webp_chunks(data)?;
    let mut canvas_size: Option<(usize, usize)> = None;
    let mut loop_count: Option<u16> = None;
    let mut frames: Vec<MediaFrame> = Vec::new();
    let mut canvas: Option<RgbaImage> = None;
    let mut pending_disposal: Option<(bool, usize, usize, usize, usize)> =
        None;
    let mut pending_alpha: Option<&[u8]> = None;
    for (kind, body) in &chunks {
        match kind {
            b"VP8L" => {
                let image = vp8l_decode(body)?;
                return Ok(AnimatedImage::single(image));
            }
            b"VP8 " => {
                let mut image = vp8_decode(body)?;
                if let Some(alpha_body) = pending_alpha.take() {
                    let alpha = webp_alpha(
                        alpha_body,
                        image.width,
                        image.height,
                    )?;
                    webp_apply_alpha(&mut image, &alpha);
                }
                return Ok(AnimatedImage::single(image));
            }
            b"ALPH" => {
                pending_alpha = Some(body);
            }
            b"VP8X" => {
                if body.len() < 10 {
                    return Err(bad());
                }
                let width = (body[4] as usize
                    | (body[5] as usize) << 8
                    | (body[6] as usize) << 16)
                    + 1;
                let height = (body[7] as usize
                    | (body[8] as usize) << 8
                    | (body[9] as usize) << 16)
                    + 1;
                media_check_dims(width, height)?;
                canvas_size = Some((width, height));
            }
            b"ANIM" => {
                if body.len() >= 6 {
                    loop_count = Some(u16::from_le_bytes([
                        body[4], body[5],
                    ]));
                }
            }
            b"ANMF" => {
                let (width, height) =
                    canvas_size.ok_or_else(bad)?;
                if body.len() < 16 {
                    return Err(bad());
                }
                let read24 = |at: usize| {
                    body[at] as usize
                        | (body[at + 1] as usize) << 8
                        | (body[at + 2] as usize) << 16
                };
                let frame_x = read24(0) * 2;
                let frame_y = read24(3) * 2;
                let frame_w = read24(6) + 1;
                let frame_h = read24(9) + 1;
                let duration = read24(12) as u32;
                let flags = body[15];
                let dispose_to_bg = flags & 1 != 0;
                let no_blend = flags & 2 != 0;
                // 💡 フレーム内チャンクからVP8Lを探す
                let mut frame_image: Option<RgbaImage> = None;
                let mut frame_alpha: Option<&[u8]> = None;
                let mut pos = 16usize;
                while pos + 8 <= body.len() {
                    let sub_kind = &body[pos..pos + 4];
                    let size = u32::from_le_bytes([
                        body[pos + 4],
                        body[pos + 5],
                        body[pos + 6],
                        body[pos + 7],
                    ]) as usize;
                    let sub = body
                        .get(pos + 8..pos + 8 + size)
                        .ok_or_else(bad)?;
                    match sub_kind {
                        b"VP8L" => {
                            frame_image = Some(vp8l_decode(sub)?);
                        }
                        b"VP8 " => {
                            frame_image = Some(vp8_decode(sub)?);
                        }
                        b"ALPH" => {
                            frame_alpha = Some(sub);
                        }
                        _ => {}
                    }
                    pos += 8 + size + (size & 1);
                }
                let mut frame_image =
                    frame_image.ok_or_else(bad)?;
                if let Some(alpha_body) = frame_alpha {
                    let alpha = webp_alpha(
                        alpha_body,
                        frame_image.width,
                        frame_image.height,
                    )?;
                    webp_apply_alpha(&mut frame_image, &alpha);
                }
                let canvas = canvas.get_or_insert_with(|| {
                    RgbaImage::filled(width, height, [0, 0, 0, 0])
                });
                if let Some((dispose, x, y, w, h)) =
                    pending_disposal.take()
                {
                    if dispose {
                        for py in y..y + h {
                            for px in x..x + w {
                                canvas.set(
                                    px as i64,
                                    py as i64,
                                    [0, 0, 0, 0],
                                );
                            }
                        }
                    }
                }
                for y in 0..frame_h.min(frame_image.height) {
                    for x in 0..frame_w.min(frame_image.width) {
                        let pixel = frame_image.get(x, y);
                        let (dx, dy) = (frame_x + x, frame_y + y);
                        if dx >= width || dy >= height {
                            continue;
                        }
                        if no_blend || pixel[3] == 255 {
                            canvas.set(
                                dx as i64,
                                dy as i64,
                                pixel,
                            );
                        } else if pixel[3] > 0 {
                            let under = canvas.get(dx, dy);
                            let ratio = pixel[3] as f64 / 255.0;
                            canvas.set(dx as i64, dy as i64, [
                                (pixel[0] as f64 * ratio
                                    + under[0] as f64
                                        * (1.0 - ratio))
                                    as u8,
                                (pixel[1] as f64 * ratio
                                    + under[1] as f64
                                        * (1.0 - ratio))
                                    as u8,
                                (pixel[2] as f64 * ratio
                                    + under[2] as f64
                                        * (1.0 - ratio))
                                    as u8,
                                under[3].max(pixel[3]),
                            ]);
                        }
                    }
                }
                frames.push(MediaFrame {
                    image: canvas.clone(),
                    delay_ms: duration,
                });
                media_check_animation(&frames)?;
                pending_disposal = Some((
                    dispose_to_bg,
                    frame_x,
                    frame_y,
                    frame_w,
                    frame_h,
                ));
            }
            _ => {}
        }
    }
    if frames.is_empty() {
        // 💡 VP8Xだけで中身が無い
        return Err(bad());
    }
    let (width, height) = canvas_size.ok_or_else(bad)?;
    Ok(AnimatedImage {
        width,
        height,
        frames,
        loop_count,
    })
}

// 💡 VP8Lのビット書き手（LSB優先）
struct Vp8lWriter {
    out: Vec<u8>,
    acc: u32,
    bits: u32,
}

impl Vp8lWriter {
    // 💡 書き手を作る
    fn new() -> Vp8lWriter {
        Vp8lWriter {
            out: Vec::new(),
            acc: 0,
            bits: 0,
        }
    }

    // 💡 値をLSB優先で書く
    fn write(&mut self, value: u32, count: u32) {
        if count == 0 {
            return;
        }
        self.acc |= (value & ((1u32 << count) - 1)) << self.bits;
        self.bits += count;
        while self.bits >= 8 {
            self.out.push((self.acc & 0xff) as u8);
            self.acc >>= 8;
            self.bits -= 8;
        }
    }

    // 💡 Huffmanコードを書く（最上位ビットから）
    fn write_code(&mut self, code: u32, length: u32) {
        let reversed = code.reverse_bits() >> (32 - length);
        self.write(reversed, length);
    }

    // 💡 残りを0で埋めて終える
    fn finish(mut self) -> Vec<u8> {
        if self.bits > 0 {
            self.out.push((self.acc & 0xff) as u8);
        }
        self.out
    }
}

// 💡 長さ制限付きHuffmanコード長をpackage-mergeで求める
fn vp8l_huffman_lengths(freqs: &[u64], max_len: u8) -> Vec<u8> {
    let mut lengths = vec![0u8; freqs.len()];
    let used: Vec<usize> = (0..freqs.len())
        .filter(|index| freqs[*index] > 0)
        .collect();
    if used.is_empty() {
        return lengths;
    }
    if used.len() == 1 {
        lengths[used[0]] = 1;
        return lengths;
    }
    // 💡 葉は頻度順。同頻度は記号順で決定的にする
    let mut leaves: Vec<(u64, Vec<usize>)> = used
        .iter()
        .map(|index| (freqs[*index], vec![*index]))
        .collect();
    leaves.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut list = leaves.clone();
    for _ in 1..max_len {
        // 💡 隣同士を束ねて葉と併合する
        let mut packages: Vec<(u64, Vec<usize>)> = Vec::new();
        let mut index = 0;
        while index + 1 < list.len() {
            let mut symbols = list[index].1.clone();
            symbols.extend_from_slice(&list[index + 1].1);
            packages.push((
                list[index].0 + list[index + 1].0,
                symbols,
            ));
            index += 2;
        }
        let mut merged = leaves.clone();
        merged.extend(packages);
        merged.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        list = merged;
    }
    // 💡 先頭2n-2個に現れた回数がコード長になる
    for (_, symbols) in list.iter().take(2 * used.len() - 2) {
        for symbol in symbols {
            lengths[*symbol] += 1;
        }
    }
    lengths
}

// 💡 コード長列から正準コードを作る
fn vp8l_canonical_codes(lengths: &[u8]) -> Vec<(u32, u32)> {
    let mut codes = vec![(0u32, 0u32); lengths.len()];
    let mut next_code = [0u32; 16];
    let mut code = 0u32;
    for len in 1..16 {
        next_code[len] = code;
        let count = lengths.iter().filter(|l| **l as usize == len).count();
        code = (code + count as u32) << 1;
    }
    for (symbol, length) in lengths.iter().enumerate() {
        if *length > 0 {
            let len = *length as usize;
            codes[symbol] = (next_code[len], len as u32);
            next_code[len] += 1;
        }
    }
    codes
}

// 💡 Huffman符号を1つ書く（単純形式が使えれば使う）
fn vp8l_write_huff(writer: &mut Vp8lWriter, lengths: &[u8]) {
    let used: Vec<usize> = (0..lengths.len())
        .filter(|index| lengths[*index] > 0)
        .collect();
    if used.len() <= 2 && used.iter().all(|symbol| *symbol <= 255) {
        writer.write(1, 1);
        writer.write((used.len() - 1) as u32, 1);
        let first = used[0];
        if first <= 1 {
            writer.write(0, 1);
            writer.write(first as u32, 1);
        } else {
            writer.write(1, 1);
            writer.write(first as u32, 8);
        }
        if used.len() == 2 {
            writer.write(used[1] as u32, 8);
        }
        return;
    }
    // 💡 通常形式: 長さ列を繰り返し記号で圧縮する
    let max_symbol = lengths.len();
    let mut tokens: Vec<(u8, u32, u32)> = Vec::new();
    let mut previous = 8u8;
    let mut index = 0usize;
    while index < max_symbol {
        let length = lengths[index];
        let mut run = 1usize;
        while index + run < max_symbol
            && lengths[index + run] == length
        {
            run += 1;
        }
        if length == 0 {
            let mut rest = run;
            while rest >= 11 {
                let take = rest.min(138);
                tokens.push((18, (take - 11) as u32, 7));
                rest -= take;
            }
            if rest >= 3 {
                tokens.push((17, (rest - 3) as u32, 3));
                rest = 0;
            }
            for _ in 0..rest {
                tokens.push((0, 0, 0));
            }
        } else {
            let mut rest = run;
            if length == previous && rest >= 3 {
                // 💡 先頭から前回値の繰り返しで書ける
            } else {
                tokens.push((length, 0, 0));
                rest -= 1;
            }
            while rest >= 3 {
                let take = rest.min(6);
                tokens.push((16, (take - 3) as u32, 2));
                rest -= take;
            }
            for _ in 0..rest {
                tokens.push((length, 0, 0));
            }
            previous = length;
        }
        index += run;
    }
    // 💡 コード長符号自体のHuffman（最大7bit）
    let mut cl_freqs = [0u64; 19];
    for (symbol, _, _) in &tokens {
        cl_freqs[*symbol as usize] += 1;
    }
    let cl_lengths = vp8l_huffman_lengths(&cl_freqs, 7);
    let cl_codes = vp8l_canonical_codes(&cl_lengths);
    writer.write(0, 1);
    // 💡 格納順の末尾の0は省く（最低4個）
    let mut num_cl = 19usize;
    while num_cl > 4 && cl_lengths[VP8L_CL_ORDER[num_cl - 1]] == 0 {
        num_cl -= 1;
    }
    writer.write((num_cl - 4) as u32, 4);
    for index in 0..num_cl {
        writer.write(cl_lengths[VP8L_CL_ORDER[index]] as u32, 3);
    }
    if max_symbol < lengths.len() {
        // 💡 末尾の0を省く切り詰め指定
        writer.write(1, 1);
        let value = (max_symbol - 2) as u32;
        let mut nbits = 2u32;
        while (1u32 << nbits) <= value {
            nbits += 2;
        }
        writer.write((nbits - 2) / 2, 3);
        writer.write(value, nbits);
    } else {
        writer.write(0, 1);
    }
    let single_cl = cl_freqs.iter().filter(|f| **f > 0).count() == 1;
    for (symbol, extra, extra_bits) in &tokens {
        if !single_cl {
            let (code, length) = cl_codes[*symbol as usize];
            writer.write_code(code, length);
        }
        if *extra_bits > 0 {
            writer.write(*extra, *extra_bits);
        }
    }
}

// 💡 値の接頭符号と追加ビットを求める
fn vp8l_prefix_encode(value: usize) -> (u32, u32, u32) {
    // 💡 戻り値は(接頭符号, 追加ビット値, 追加ビット数)
    if value <= 4 {
        return ((value - 1) as u32, 0, 0);
    }
    let mut prefix = 4u32;
    loop {
        let extra = (prefix - 2) >> 1;
        let offset = ((2 + (prefix & 1)) << extra) as usize;
        let span = 1usize << extra;
        if value >= offset + 1 && value < offset + 1 + span {
            return (prefix, (value - offset - 1) as u32, extra);
        }
        prefix += 1;
    }
}

// 💡 エントロピー符号化画像を書く（色キャッシュ・メタHuffmanなし）
fn vp8l_write_entropy(
    mut writer: &mut Vp8lWriter,
    pixels: &[u32],
    width: usize,
    is_main: bool,
) {
    // 💡 色キャッシュなし
    writer.write(0, 1);
    if is_main {
        // 💡 メタHuffmanなし（符号群は1つ）
        writer.write(0, 1);
    }
    // 💡 LZ77の一致探し（画素ハッシュで直近候補だけ見る）
    enum Token {
        Literal(u32),
        Match(usize, usize),
    }
    let mut tokens: Vec<Token> = Vec::new();
    let mut table: HashMap<u32, usize> = HashMap::new();
    let mut index = 0usize;
    while index < pixels.len() {
        let pixel = pixels[index];
        let mut best: Option<(usize, usize)> = None;
        if index > 0 {
            let candidates = [
                table.get(&pixel).copied(),
                Some(index - 1),
                if index >= width {
                    Some(index - width)
                } else {
                    None
                },
            ];
            for candidate in candidates.into_iter().flatten() {
                if candidate >= index {
                    continue;
                }
                let distance = index - candidate;
                let mut length = 0usize;
                while index + length < pixels.len()
                    && length < 4096
                    && pixels[index + length]
                        == pixels[index + length - distance]
                {
                    length += 1;
                }
                if length >= 3
                    && best.map_or(true, |(best_len, _)| {
                        length > best_len
                    })
                {
                    best = Some((length, distance));
                }
            }
        }
        table.insert(pixel, index);
        match best {
            Some((length, distance)) => {
                // 💡 一致範囲の画素も候補へ入れて次へ活かす
                for at in index + 1..index + length {
                    table.insert(pixels[at], at);
                }
                tokens.push(Token::Match(length, distance));
                index += length;
            }
            None => {
                tokens.push(Token::Literal(pixel));
                index += 1;
            }
        }
    }
    // 💡 頻度を数えてHuffman符号を作る
    let mut green_freqs = vec![0u64; 280];
    let mut red_freqs = vec![0u64; 256];
    let mut blue_freqs = vec![0u64; 256];
    let mut alpha_freqs = vec![0u64; 256];
    let mut dist_freqs = vec![0u64; 40];
    for token in &tokens {
        match token {
            Token::Literal(pixel) => {
                green_freqs[((pixel >> 8) & 0xff) as usize] += 1;
                red_freqs[((pixel >> 16) & 0xff) as usize] += 1;
                blue_freqs[(pixel & 0xff) as usize] += 1;
                alpha_freqs[((pixel >> 24) & 0xff) as usize] += 1;
            }
            Token::Match(length, distance) => {
                let (prefix, _, _) = vp8l_prefix_encode(*length);
                green_freqs[256 + prefix as usize] += 1;
                let (prefix, _, _) =
                    vp8l_prefix_encode(distance + 120);
                dist_freqs[prefix as usize] += 1;
            }
        }
    }
    if dist_freqs.iter().all(|freq| *freq == 0) {
        dist_freqs[0] = 1;
    }
    let green_lengths = vp8l_huffman_lengths(&green_freqs, 15);
    let red_lengths = vp8l_huffman_lengths(&red_freqs, 15);
    let blue_lengths = vp8l_huffman_lengths(&blue_freqs, 15);
    let alpha_lengths = vp8l_huffman_lengths(&alpha_freqs, 15);
    let dist_lengths = vp8l_huffman_lengths(&dist_freqs, 15);
    let green_codes = vp8l_canonical_codes(&green_lengths);
    let red_codes = vp8l_canonical_codes(&red_lengths);
    let blue_codes = vp8l_canonical_codes(&blue_lengths);
    let alpha_codes = vp8l_canonical_codes(&alpha_lengths);
    let dist_codes = vp8l_canonical_codes(&dist_lengths);
    vp8l_write_huff(&mut writer, &green_lengths);
    vp8l_write_huff(&mut writer, &red_lengths);
    vp8l_write_huff(&mut writer, &blue_lengths);
    vp8l_write_huff(&mut writer, &alpha_lengths);
    vp8l_write_huff(&mut writer, &dist_lengths);
    let write_symbol = |writer: &mut Vp8lWriter,
                        codes: &[(u32, u32)],
                        symbol: usize| {
        let (code, length) = codes[symbol];
        // 💡 記号1つだけの符号はビットを書かない
        if length > 1
            || codes.iter().filter(|(_, len)| *len > 0).count() > 1
        {
            writer.write_code(code, length);
        }
    };
    for token in &tokens {
        match token {
            Token::Literal(pixel) => {
                write_symbol(
                    &mut writer,
                    &green_codes,
                    ((pixel >> 8) & 0xff) as usize,
                );
                write_symbol(
                    &mut writer,
                    &red_codes,
                    ((pixel >> 16) & 0xff) as usize,
                );
                write_symbol(
                    &mut writer,
                    &blue_codes,
                    (pixel & 0xff) as usize,
                );
                write_symbol(
                    &mut writer,
                    &alpha_codes,
                    ((pixel >> 24) & 0xff) as usize,
                );
            }
            Token::Match(length, distance) => {
                let (prefix, extra, extra_bits) =
                    vp8l_prefix_encode(*length);
                write_symbol(
                    &mut writer,
                    &green_codes,
                    256 + prefix as usize,
                );
                writer.write(extra, extra_bits);
                let (prefix, extra, extra_bits) =
                    vp8l_prefix_encode(distance + 120);
                write_symbol(
                    &mut writer,
                    &dist_codes,
                    prefix as usize,
                );
                writer.write(extra, extra_bits);
            }
        }
    }

}

// 💡 RGBA画像をVP8Lビット列へ符号化する
// 💡 予測変換（タイルごとに最適モード選択）と緑差分変換を使う
fn vp8l_encode(image: &RgbaImage) -> Vec<u8> {
    let (width, height) = (image.width, image.height);
    let argb: Vec<u32> = image
        .pixels
        .iter()
        .map(|pixel| {
            ((pixel[3] as u32) << 24)
                | ((pixel[0] as u32) << 16)
                | ((pixel[1] as u32) << 8)
                | pixel[2] as u32
        })
        .collect();
    // 💡 タイルごとに予測モードを選ぶ
    let bits = 4u32;
    let tiles_w = vp8l_subsample(width, bits);
    let tiles_h = vp8l_subsample(height, bits);
    let predict_at = |mode: u32, x: usize, y: usize| -> u32 {
        let at = y * width + x;
        if x == 0 && y == 0 {
            0xff00_0000
        } else if y == 0 {
            argb[at - 1]
        } else if x == 0 {
            argb[at - width]
        } else {
            let top_right = if x + 1 < width {
                argb[at - width + 1]
            } else {
                argb[y * width]
            };
            vp8l_predict(
                mode,
                argb[at - 1],
                argb[at - width],
                argb[at - width - 1],
                top_right,
            )
        }
    };
    let mut tiles: Vec<u32> = Vec::with_capacity(tiles_w * tiles_h);
    let mut modes: Vec<u32> = Vec::with_capacity(tiles_w * tiles_h);
    for tile_y in 0..tiles_h {
        for tile_x in 0..tiles_w {
            let mut best_mode = 1u32;
            let mut best_cost = u64::MAX;
            for mode in 1..=13u32 {
                let mut cost = 0u64;
                for y in tile_y << bits
                    ..((tile_y + 1) << bits).min(height)
                {
                    for x in tile_x << bits
                        ..((tile_x + 1) << bits).min(width)
                    {
                        let prediction = predict_at(mode, x, y);
                        let pixel = argb[y * width + x];
                        for shift in [0, 8, 16] {
                            let residual = (((pixel >> shift)
                                & 0xff)
                                .wrapping_sub(
                                    (prediction >> shift) & 0xff,
                                ))
                                & 0xff;
                            cost += residual
                                .min(256 - residual as u32)
                                as u64;
                        }
                    }
                }
                if cost < best_cost {
                    best_cost = cost;
                    best_mode = mode;
                }
            }
            modes.push(best_mode);
            tiles.push(0xff00_0000 | (best_mode << 8));
        }
    }
    // 💡 予測残差へ緑差分変換を掛けた列
    let mut pixels: Vec<u32> = Vec::with_capacity(argb.len());
    for y in 0..height {
        for x in 0..width {
            let mode = modes[(y >> bits) * tiles_w + (x >> bits)];
            let prediction = predict_at(mode, x, y);
            let pixel = argb[y * width + x];
            let mut residual = 0u32;
            for shift in [0, 8, 16, 24] {
                let value = (((pixel >> shift) & 0xff)
                    .wrapping_sub((prediction >> shift) & 0xff))
                    & 0xff;
                residual |= value << shift;
            }
            let green = (residual >> 8) & 0xff;
            let red = ((residual >> 16) & 0xff)
                .wrapping_sub(green);
            let blue = (residual & 0xff).wrapping_sub(green);
            pixels.push(
                (residual & 0xff00_ff00)
                    | ((red & 0xff) << 16)
                    | (blue & 0xff),
            );
        }
    }
    let mut writer = Vp8lWriter::new();
    writer.write(0x2f, 8);
    writer.write((width - 1) as u32, 14);
    writer.write((height - 1) as u32, 14);
    let alpha_used =
        image.pixels.iter().any(|pixel| pixel[3] < 255);
    writer.write(u32::from(alpha_used), 1);
    writer.write(0, 3);
    // 💡 変換は予測と緑差分
    writer.write(1, 1);
    writer.write(0, 2);
    writer.write(bits - 2, 3);
    vp8l_write_entropy(&mut writer, &tiles, tiles_w, false);
    writer.write(1, 1);
    writer.write(2, 2);
    writer.write(0, 1);
    vp8l_write_entropy(&mut writer, &pixels, width, true);
    writer.finish()
}

// 💡 RIFFチャンクを書く
fn webp_chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    out.extend_from_slice(kind);
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    if body.len() % 2 == 1 {
        out.push(0);
    }
}

// 💡 RIFF容器で包む
fn webp_wrap(chunks: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((chunks.len() + 4) as u32).to_le_bytes());
    out.extend_from_slice(b"WEBP");
    out.extend_from_slice(chunks);
    out
}

// 💡 RGBA画像をWebPへ符号化する（ロスレスVP8Lとロッシー
// 💡 VP8+ALPHのうち小さい方。平坦な絵はロスレスのまま
// 💡 完全一致し、写真的な絵はロッシーで小さくなる）
fn webp_encode(image: &RgbaImage) -> Vec<u8> {
    let mut chunks = Vec::new();
    webp_chunk(&mut chunks, b"VP8L", &vp8l_encode(image));
    let lossless = webp_wrap(&chunks);
    if image.width > 16383 || image.height > 16383 {
        return lossless;
    }
    let lossy = webp_encode_lossy(image);
    if lossy.len() < lossless.len() {
        lossy
    } else {
        lossless
    }
}

// 💡 アニメーションWebPへ符号化する（VP8X＋ANIM＋ANMF）
fn webp_encode_animated(animation: &AnimatedImage) -> Vec<u8> {
    if animation.frames.len() <= 1 {
        return webp_encode(animation.first());
    }
    let mut chunks = Vec::new();
    let alpha_used = animation.frames.iter().any(|frame| {
        frame.image.pixels.iter().any(|pixel| pixel[3] < 255)
    });
    // 💡 VP8X（alpha・アニメーション旗と画布寸法）
    let mut vp8x = vec![
        (if alpha_used { 0x10 } else { 0 }) | 0x02,
        0,
        0,
        0,
    ];
    for size in [animation.width - 1, animation.height - 1] {
        vp8x.extend_from_slice(&[
            (size & 0xff) as u8,
            ((size >> 8) & 0xff) as u8,
            ((size >> 16) & 0xff) as u8,
        ]);
    }
    webp_chunk(&mut chunks, b"VP8X", &vp8x);
    // 💡 ANIM（背景色は透明、繰り返し回数）
    let mut anim = vec![0u8; 4];
    anim.extend_from_slice(
        &animation.loop_count.unwrap_or(0).to_le_bytes(),
    );
    webp_chunk(&mut chunks, b"ANIM", &anim);
    for frame in &animation.frames {
        let mut anmf = Vec::new();
        let write24 = |out: &mut Vec<u8>, value: usize| {
            out.extend_from_slice(&[
                (value & 0xff) as u8,
                ((value >> 8) & 0xff) as u8,
                ((value >> 16) & 0xff) as u8,
            ]);
        };
        write24(&mut anmf, 0);
        write24(&mut anmf, 0);
        write24(&mut anmf, frame.image.width - 1);
        write24(&mut anmf, frame.image.height - 1);
        write24(&mut anmf, frame.delay_ms as usize);
        // 💡 処分=背景へ戻す、合成=しない（全画面合成済みのため）
        anmf.push(0x03);
        // 💡 フレームごとにロスレスとロッシーの小さい方を選ぶ
        let mut lossless = Vec::new();
        webp_chunk(
            &mut lossless,
            b"VP8L",
            &vp8l_encode(&frame.image),
        );
        let mut lossy = Vec::new();
        if frame.image.width <= 16383
            && frame.image.height <= 16383
        {
            if frame
                .image
                .pixels
                .iter()
                .any(|pixel| pixel[3] < 255)
            {
                webp_chunk(
                    &mut lossy,
                    b"ALPH",
                    &webp_alpha_encode(&frame.image),
                );
            }
            webp_chunk(
                &mut lossy,
                b"VP8 ",
                &vp8_encode(&frame.image),
            );
        }
        if !lossy.is_empty() && lossy.len() < lossless.len() {
            anmf.extend_from_slice(&lossy);
        } else {
            anmf.extend_from_slice(&lossless);
        }
        webp_chunk(&mut chunks, b"ANMF", &anmf);
    }
    webp_wrap(&chunks)
}

// 📌 形式判定と読み書きの入口
// 💡 形式を中身から判定して寸法を読む
fn media_image_size(
    data: &[u8],
    filename: &str,
) -> (usize, usize) {
    png_size(data)
        .or_else(|| gif_size(data))
        .or_else(|| bmp_size(data))
        .or_else(|| jpeg_size(data))
        .or_else(|| webp_size(data))
        .unwrap_or_else(|| {
            let _ = filename;
            (0, 0)
        })
}

// 💡 画像バイト列を全フレーム復号する（形式は中身で判定）
fn media_decode_all(data: &[u8]) -> Result<AnimatedImage, String> {
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        Ok(AnimatedImage::single(png_decode(data)?))
    } else if data.starts_with(b"GIF8") {
        gif_decode_all(data)
    } else if data.starts_with(b"BM") {
        Ok(AnimatedImage::single(bmp_decode(data)?))
    } else if data.starts_with(&[0xff, 0xd8]) {
        Ok(AnimatedImage::single(jpeg_decode(data)?))
    } else if data.len() >= 12
        && data.starts_with(b"RIFF")
        && &data[8..12] == b"WEBP"
    {
        webp_decode_all(data)
    } else {
        Err("画像ファイルが読めませんでした。".to_string())
    }
}

// 💡 画像バイト列をRGBAへ復号する（先頭フレーム）
fn media_decode(data: &[u8]) -> Result<RgbaImage, String> {
    Ok(media_decode_all(data)?.frames.remove(0).image)
}

// 💡 RGBA画像を拡張子の形式で符号化する
fn media_encode(
    image: &RgbaImage,
    extension: &str,
) -> Result<Vec<u8>, String> {
    match extension {
        "png" => Ok(png_encode(image)),
        "gif" => Ok(gif_encode(image)),
        "bmp" => Ok(bmp_encode(image)),
        "jpg" | "jpeg" => Ok(jpeg_encode(image)),
        "webp" => Ok(webp_encode(image)),
        _ => Err("出力先は画像ファイルにしてください。".to_string()),
    }
}

// 💡 全フレームを拡張子の形式で符号化する
// 💡 GIF・WebPはアニメーションを保ち、他形式は先頭フレームだけ
fn media_encode_all(
    animation: &AnimatedImage,
    extension: &str,
) -> Result<Vec<u8>, String> {
    match extension {
        "gif" => Ok(gif_encode_animated(animation)),
        "webp" => Ok(webp_encode_animated(animation)),
        _ => media_encode(animation.first(), extension),
    }
}

// 📌 メディア実ファイル生成・加工
// 💡 #RRGGBBを色にする（不正なら明示エラー）
fn media_parse_color(
    text: &str,
    what: &str,
) -> Result<[u8; 4], String> {
    let digits = text.strip_prefix('#').unwrap_or("");
    if digits.len() != 6 {
        return Err(format!(
            "{} は #RRGGBB の形で書いてください。",
            what
        ));
    }
    let value = u32::from_str_radix(digits, 16).map_err(|_| {
        format!("{} は #RRGGBB の形で書いてください。", what)
    })?;
    Ok([
        (value >> 16) as u8,
        (value >> 8) as u8,
        value as u8,
        255,
    ])
}

// 💡 色を混ぜる
fn media_mix(
    a: [u8; 3],
    b: [u8; 3],
    ratio: f64,
) -> [u8; 4] {
    let ratio = ratio.clamp(0.0, 1.0);
    [
        (a[0] as f64 + (b[0] as f64 - a[0] as f64) * ratio) as u8,
        (a[1] as f64 + (b[1] as f64 - a[1] as f64) * ratio) as u8,
        (a[2] as f64 + (b[2] as f64 - a[2] as f64) * ratio) as u8,
        255,
    ]
}

// 💡 最近傍で拡縮する
fn media_resize(
    source: &RgbaImage,
    width: usize,
    height: usize,
) -> RgbaImage {
    let mut out = RgbaImage::filled(width, height, [0, 0, 0, 0]);
    for y in 0..height {
        for x in 0..width {
            let sx = x * source.width / width.max(1);
            let sy = y * source.height / height.max(1);
            out.set(
                x as i64,
                y as i64,
                source.get(
                    sx.min(source.width - 1),
                    sy.min(source.height - 1),
                ),
            );
        }
    }
    out
}

// 💡 対象引数から相対パス候補を取り出す
fn media_source_path(source: &Value) -> String {
    if source.is_object() {
        // 💡 生成済みファイルはpathが正（nameはファイル名だけ）
        for key in ["path", "url", "filename", "name"] {
            let value = field_text(source, key);
            if !value.is_empty() {
                return value;
            }
        }
        String::new()
    } else {
        to_text(source)
    }
}

// 💡 対象のバイト列とファイル名を読む
// 🔐 ローカルはBotフォルダ配下だけ、URLはDiscord CDN添付だけ
fn media_source_bytes(
    source: &Value,
) -> Result<(Vec<u8>, String), String> {
    let raw = media_source_path(source);
    if raw.starts_with("https://") {
        let host = raw
            .strip_prefix("https://")
            .and_then(|rest| rest.split('/').next())
            .unwrap_or("");
        if host != "cdn.discordapp.com"
            && host != "media.discordapp.net"
        {
            return Err(
                "画像の対象はBotフォルダ内のファイルかDiscord添付\
                 にしてください。"
                    .to_string(),
            );
        }
        let declared = if source.is_object() {
            field(source, "size").as_num().unwrap_or(0.0)
        } else {
            0.0
        };
        if declared > MEDIA_MAX_BYTES as f64 {
            return Err(format!(
                "添付ファイルが大きすぎます（{}バイトまで）。",
                MEDIA_MAX_BYTES
            ));
        }
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(30)))
            .build();
        let agent = ureq::Agent::new_with_config(config);
        let mut response = agent.get(&raw).call().map_err(|_| {
            "添付をダウンロードできませんでした。".to_string()
        })?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(format!(
                "添付をダウンロードできませんでした（HTTP {}）。",
                status
            ));
        }
        let data = response
            .body_mut()
            .with_config()
            .limit((MEDIA_MAX_BYTES + 1) as u64)
            .read_to_vec()
            .map_err(|_| "添付を読めませんでした。".to_string())?;
        if data.len() > MEDIA_MAX_BYTES {
            return Err(format!(
                "添付ファイルが大きすぎます（{}バイトまで）。",
                MEDIA_MAX_BYTES
            ));
        }
        let filename = if source.is_object() {
            let name = field_text(source, "filename");
            if name.is_empty() {
                attachment_filename(source)
            } else {
                name
            }
        } else {
            attachment_filename(source)
        };
        return Ok((data, filename));
    }
    let (full, clean) = safe_local_path(&raw)?;
    let meta = fs::metadata(&full)
        .map_err(|_| format!("ファイルが見つかりません: {}", raw))?;
    if meta.is_dir() {
        return Err(format!("ファイルが見つかりません: {}", raw));
    }
    if meta.len() > MEDIA_MAX_BYTES as u64 {
        return Err(format!(
            "ファイル {} が大きすぎます（{}バイトまで）。",
            raw, MEDIA_MAX_BYTES
        ));
    }
    let data = fs::read(&full)
        .map_err(|_| format!("ファイルを読めません: {}", raw))?;
    let filename = Path::new(&clean)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    Ok((data, filename))
}

// 💡 max_sizeオプションを確かめる
fn media_check_max_size(
    options: &Value,
    size: usize,
) -> Result<(), String> {
    if let Some(limit) = options.get("max_size") {
        if let Some(limit) = limit.as_num() {
            if size > limit as usize {
                return Err(format!(
                    "画像が大きすぎます（{}バイトまで）。",
                    limit as i64
                ));
            }
        }
    }
    Ok(())
}

// 💡 出力先へ実ファイルを書き、記述子を返す
fn media_save(
    image: &RgbaImage,
    dest: &str,
    options: &Value,
) -> Result<Value, String> {
    media_save_all(
        &AnimatedImage::single(image.clone()),
        dest,
        options,
    )
}

// 💡 全フレームを出力先へ実ファイルで書き、記述子を返す
fn media_save_all(
    animation: &AnimatedImage,
    dest: &str,
    options: &Value,
) -> Result<Value, String> {
    let image = animation.first();
    let (full, clean) = safe_local_path(dest)?;
    let extension = filename_extension(&clean);
    if !matches!(
        extension.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp"
    ) {
        return Err("出力先は画像ファイルにしてください。".to_string());
    }
    if full.exists() && !bool_field(options, "overwrite") {
        return Err(format!(
            "{} はすでにあります。overwrite: true で\
             上書きできます。",
            dest
        ));
    }
    let data = media_encode_all(animation, &extension)?;
    if data.len() > MEDIA_MAX_BYTES {
        return Err(format!(
            "生成した画像が大きすぎます（{}バイトまで）。",
            MEDIA_MAX_BYTES
        ));
    }
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).map_err(|_| {
            "出力先フォルダを作れませんでした。".to_string()
        })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(
                parent,
                fs::Permissions::from_mode(0o700),
            );
        }
    }
    // 💡 同じフォルダへ書いてから置き換え、途中で壊れた形を残さない
    let temporary = full.with_extension(format!(
        "{}.tmp-{}",
        extension,
        process::id()
    ));
    fs::write(&temporary, &data)
        .map_err(|_| "画像を保存できませんでした。".to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(
            &temporary,
            fs::Permissions::from_mode(0o600),
        );
    }
    if fs::rename(&temporary, &full).is_err() {
        let _ = fs::remove_file(&temporary);
        fs::write(&full, &data)
            .map_err(|_| "画像を保存できませんでした。".to_string())?;
    }
    let record = media_file_descriptor(
        &clean,
        image.width as i64,
        image.height as i64,
        options,
    );
    record.set("id", text_value(&clean));
    record.set("size", Value::Num(data.len() as f64));
    let description = field_text(options, "description");
    if !description.is_empty() {
        record.set("description", text_value(&description));
    }
    Ok(record)
}

// 📌 文字描画（埋め込みビットマップフォント）
// 💡 Noto Sans CJK JP（SIL Open Font License 1.1）から抽出した
// 💡 16x16・4階調グリフと、Noto Color Emoji（同ライセンス）
// 💡 から抽出した16x16・RGBA4444カラーグリフをzlib圧縮で
// 💡 埋め込む（host_font.bin、生成は
// 💡 scripts/generate_media_font.py）。収録はASCII・Latin-1・
// 💡 半角カナ・JIS X 0208第一・第二水準と単体の絵文字に加え、
// 💡 複合絵文字（ZWJ連結・国旗・肌色・キーキャップ・タグ国旗
// 💡 等、フォントのGSUB合字表にあるシーケンス）を1セルで
// 💡 描く。範囲外の文字は豆腐（□）で描く。Python版のPillow文字描画
// 💡 （make_imageのtext、frame_imageのプレート）へ合わせる

// 💡 埋め込みフォント（zlib圧縮済み）
const MEDIA_FONT_PACKED: &[u8] = include_bytes!("host_font.bin");

// 💡 展開済みフォント（コードポイント順の索引とビットマップ）
struct MediaFont {
    // 💡 (コードポイント, 種別1=半角2=全角3=カラー絵文字, 位置)
    entries: Vec<(u32, u8, usize)>,
    // 💡 複合絵文字（コードポイント列, ビットマップ位置）
    sequences: Vec<(Vec<u32>, usize)>,
    bitmaps: Vec<u8>,
}

// 💡 フォントを一度だけ展開する
fn media_font() -> &'static MediaFont {
    static FONT: std::sync::OnceLock<MediaFont> =
        std::sync::OnceLock::new();
    FONT.get_or_init(|| {
        let raw = zlib_inflate(MEDIA_FONT_PACKED, 8_000_000)
            .unwrap_or_default();
        let mut entries = Vec::new();
        let mut sequences = Vec::new();
        let mut bitmaps = Vec::new();
        if raw.len() >= 4 {
            let count = u32::from_le_bytes([
                raw[0], raw[1], raw[2], raw[3],
            ]) as usize;
            let mut offset = 4 + count * 5;
            for index in 0..count {
                let at = 4 + index * 5;
                if at + 5 > raw.len() || offset > raw.len() {
                    break;
                }
                let code = u32::from_le_bytes([
                    raw[at],
                    raw[at + 1],
                    raw[at + 2],
                    raw[at + 3],
                ]);
                let kind = raw[at + 4];
                entries.push((code, kind, offset));
                offset += match kind {
                    1 => 32,
                    3 => 512,
                    _ => 64,
                };
            }
            // 💡 末尾のSEQ1区画（複合絵文字シーケンス）
            if raw.get(offset..offset + 4) == Some(b"SEQ1")
                && offset + 8 <= raw.len()
            {
                let seq_count = u32::from_le_bytes([
                    raw[offset + 4],
                    raw[offset + 5],
                    raw[offset + 6],
                    raw[offset + 7],
                ]) as usize;
                let mut at = offset + 8;
                for _ in 0..seq_count {
                    if at >= raw.len() {
                        break;
                    }
                    let len = raw[at] as usize;
                    at += 1;
                    if at + len * 4 + 512 > raw.len() {
                        break;
                    }
                    let mut codes = Vec::with_capacity(len);
                    for _ in 0..len {
                        codes.push(u32::from_le_bytes([
                            raw[at],
                            raw[at + 1],
                            raw[at + 2],
                            raw[at + 3],
                        ]));
                        at += 4;
                    }
                    sequences.push((codes, at));
                    at += 512;
                }
            }
            bitmaps = raw;
        }
        MediaFont {
            entries,
            sequences,
            bitmaps,
        }
    })
}

// 💡 文字のグリフ（種別とビットマップ）
fn media_glyph(ch: char) -> Option<(u8, &'static [u8])> {
    let font = media_font();
    let code = ch as u32;
    let index = font
        .entries
        .binary_search_by_key(&code, |entry| entry.0)
        .ok()?;
    let (_, kind, offset) = font.entries[index];
    let size = match kind {
        1 => 32,
        3 => 512,
        _ => 64,
    };
    font.bitmaps
        .get(offset..offset + size)
        .map(|bitmap| (kind, bitmap))
}

// 💡 複合絵文字シーケンスのカラーグリフ
fn media_sequence_glyph(codes: &[u32]) -> Option<&'static [u8]> {
    let font = media_font();
    let index = font
        .sequences
        .binary_search_by(|entry| entry.0.as_slice().cmp(codes))
        .ok()?;
    let offset = font.sequences[index].1;
    font.bitmaps.get(offset..offset + 512)
}

// 💡 幅を持たない文字（異体字セレクタ・ZWJ・肌色修飾子・
// 💡 結合文字・タグ文字等）
fn media_zero_width(ch: char) -> bool {
    matches!(ch as u32,
        0x0300..=0x036f
        | 0x1ab0..=0x1aff
        | 0x1dc0..=0x1dff
        | 0x200c | 0x200d
        | 0x20d0..=0x20ff
        | 0xfe00..=0xfe0f
        | 0xfe20..=0xfe2f
        | 0x1f3fb..=0x1f3ff
        | 0xe0020..=0xe007f
        | 0xe0100..=0xe01ef)
}

// 💡 描画クラスタ1つ分（バイト範囲、送り幅、グリフ、空白か）
struct MediaCluster {
    start: usize,
    end: usize,
    width: usize,
    glyph: Option<(u8, &'static [u8])>,
    blank: bool,
}

// 💡 1行を描画クラスタへ分ける（複合絵文字は最長一致で
// 💡 1セルにまとめ、異体字セレクタVS16は照合時に飛ばす）
fn media_clusters(line: &str) -> Vec<MediaCluster> {
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let mut clusters = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        let (start, ch) = chars[index];
        // 💡 複合絵文字の最長一致を探す（VS16は飛ばして照合）
        let mut codes: Vec<u32> = Vec::new();
        let mut ends: Vec<usize> = Vec::new();
        let mut at = index;
        while at < chars.len() && codes.len() < 12 {
            let (pos, next) = chars[at];
            if next as u32 == 0xfe0f && !codes.is_empty() {
                at += 1;
                continue;
            }
            codes.push(next as u32);
            ends.push(
                chars
                    .get(at + 1)
                    .map(|entry| entry.0)
                    .unwrap_or(line.len()),
            );
            let _ = pos;
            at += 1;
        }
        let mut matched: Option<(usize, &'static [u8])> = None;
        for len in (2..=codes.len()).rev() {
            if let Some(bitmap) =
                media_sequence_glyph(&codes[..len])
            {
                matched = Some((len, bitmap));
                break;
            }
        }
        if let Some((len, bitmap)) = matched {
            // 💡 照合で飛ばしたVS16もクラスタへ含める
            let mut consumed = index;
            let mut counted = 0usize;
            while consumed < chars.len() && counted < len {
                if chars[consumed].1 as u32 != 0xfe0f
                    || counted == 0
                {
                    counted += 1;
                }
                consumed += 1;
            }
            while consumed < chars.len()
                && chars[consumed].1 as u32 == 0xfe0f
            {
                consumed += 1;
            }
            clusters.push(MediaCluster {
                start,
                end: chars
                    .get(consumed)
                    .map(|entry| entry.0)
                    .unwrap_or(line.len()),
                width: 16,
                glyph: Some((3, bitmap)),
                blank: false,
            });
            index = consumed;
            continue;
        }
        let end = chars
            .get(index + 1)
            .map(|entry| entry.0)
            .unwrap_or(line.len());
        if ch == '\t' || ch.is_control() {
            clusters.push(MediaCluster {
                start,
                end,
                width: 8,
                glyph: None,
                blank: true,
            });
        } else {
            clusters.push(MediaCluster {
                start,
                end,
                width: media_char_width(ch),
                glyph: media_glyph(ch),
                blank: false,
            });
        }
        index += 1;
    }
    clusters
}

// 💡 文字の送り幅（半角8・全角16。未収録は文字種で決める）
fn media_char_width(ch: char) -> usize {
    if media_zero_width(ch) {
        return 0;
    }
    if let Some((kind, _)) = media_glyph(ch) {
        return if kind == 1 { 8 } else { 16 };
    }
    // 💡 CJK・かな・全角形は全角、それ以外は半角の豆腐にする
    if (ch as u32) >= 0x1100 {
        16
    } else {
        8
    }
}

// 💡 文字列の描画幅（改行は行ごとに最大、複合絵文字は1セル）
fn media_text_width(text: &str) -> usize {
    text.split('\n')
        .map(|line| {
            media_clusters(line)
                .iter()
                .map(|cluster| cluster.width)
                .sum::<usize>()
        })
        .max()
        .unwrap_or(0)
}

// 💡 文字列を描く（倍率は整数、4階調で重ねる）。描画幅を返す
fn media_draw_text(
    image: &mut RgbaImage,
    x: i64,
    y: i64,
    text: &str,
    scale: usize,
    color: [u8; 3],
) -> usize {
    let scale = scale.max(1);
    let mut max_width = 0usize;
    let mut line_y = y;
    for line in text.split('\n') {
        let mut cursor = x;
        for cluster in media_clusters(line) {
            if cluster.blank {
                cursor += 8 * scale as i64;
                continue;
            }
            let width = cluster.width;
            if width == 0 {
                continue;
            }
            match cluster.glyph {
                Some((3, bitmap)) => {
                    // 💡 カラー絵文字はRGBA4444をそのまま重ねる
                    for row in 0..16usize {
                        for col in 0..16usize {
                            let at = (row * 16 + col) * 2;
                            let (hi, lo) = (bitmap[at], bitmap[at + 1]);
                            let alpha = (lo & 0x0f) * 17;
                            if alpha == 0 {
                                continue;
                            }
                            let src = [
                                (hi & 0xf0) | (hi >> 4),
                                ((hi & 0x0f) << 4) | (hi & 0x0f),
                                (lo & 0xf0) | (lo >> 4),
                            ];
                            let ratio = alpha as f64 / 255.0;
                            for dy in 0..scale {
                                for dx in 0..scale {
                                    let px = cursor
                                        + (col * scale + dx) as i64;
                                    let py = line_y
                                        + (row * scale + dy) as i64;
                                    if px < 0 || py < 0 {
                                        continue;
                                    }
                                    let under = image.get(
                                        px as usize,
                                        py as usize,
                                    );
                                    image.set(px, py, [
                                        (src[0] as f64 * ratio
                                            + under[0] as f64
                                                * (1.0 - ratio))
                                            as u8,
                                        (src[1] as f64 * ratio
                                            + under[1] as f64
                                                * (1.0 - ratio))
                                            as u8,
                                        (src[2] as f64 * ratio
                                            + under[2] as f64
                                                * (1.0 - ratio))
                                            as u8,
                                        under[3].max(alpha),
                                    ]);
                                }
                            }
                        }
                    }
                }
                Some((_, bitmap)) => {
                    let row_bytes = width / 4;
                    for row in 0..16usize {
                        for col in 0..width {
                            let byte =
                                bitmap[row * row_bytes + col / 4];
                            let level =
                                (byte >> (6 - (col % 4) * 2)) & 3;
                            if level == 0 {
                                continue;
                            }
                            let ratio = level as f64 / 3.0;
                            for dy in 0..scale {
                                for dx in 0..scale {
                                    let px = cursor
                                        + (col * scale + dx) as i64;
                                    let py = line_y
                                        + (row * scale + dy) as i64;
                                    if px < 0 || py < 0 {
                                        continue;
                                    }
                                    let under = image.get(
                                        px as usize,
                                        py as usize,
                                    );
                                    image.set(px, py, [
                                        (color[0] as f64 * ratio
                                            + under[0] as f64
                                                * (1.0 - ratio))
                                            as u8,
                                        (color[1] as f64 * ratio
                                            + under[1] as f64
                                                * (1.0 - ratio))
                                            as u8,
                                        (color[2] as f64 * ratio
                                            + under[2] as f64
                                                * (1.0 - ratio))
                                            as u8,
                                        under[3]
                                            .max(level * 85),
                                    ]);
                                }
                            }
                        }
                    }
                }
                None => {
                    // 💡 未収録文字は豆腐（□）で描く
                    let w = (width * scale) as i64;
                    let h = (16 * scale) as i64;
                    let inset = scale as i64;
                    for px in cursor + inset..cursor + w - inset {
                        for py in [
                            line_y + inset,
                            line_y + h - inset - 1,
                        ] {
                            image.set(
                                px,
                                py,
                                [color[0], color[1], color[2], 255],
                            );
                        }
                    }
                    for py in line_y + inset..line_y + h - inset {
                        for px in [
                            cursor + inset,
                            cursor + w - inset - 1,
                        ] {
                            image.set(
                                px,
                                py,
                                [color[0], color[1], color[2], 255],
                            );
                        }
                    }
                }
            }
            cursor += (width * scale) as i64;
        }
        max_width = max_width.max((cursor - x).max(0) as usize);
        line_y += (18 * scale) as i64;
    }
    max_width
}

// 💡 幅へ収まるよう倍率を下げ、なお溢れたら末尾を…で切る
fn media_fit_text(
    text: &str,
    mut scale: usize,
    max_width: usize,
) -> (String, usize) {
    while scale > 1 && media_text_width(text) * scale > max_width {
        scale -= 1;
    }
    if media_text_width(text) * scale <= max_width {
        return (text.to_string(), scale);
    }
    // 💡 複合絵文字を割らないようクラスタ境界で切る
    let mut fitted = String::new();
    for line in text.split('\n') {
        if !fitted.is_empty() {
            fitted.push('\n');
        }
        for cluster in media_clusters(line) {
            let piece = &line[cluster.start..cluster.end];
            let candidate = format!("{}{}…", fitted, piece);
            if media_text_width(&candidate) * scale > max_width {
                break;
            }
            fitted.push_str(piece);
        }
    }
    if fitted.is_empty() {
        (String::new(), scale)
    } else {
        (format!("{}…", fitted), scale)
    }
}

// 💡 カード風画像を作る（Python版Pillow有りと同じく文字を描く）
fn media_make_image(
    width: usize,
    height: usize,
    options: &Value,
) -> Result<RgbaImage, String> {
    if !(16..=4000).contains(&width) || !(16..=4000).contains(&height)
    {
        return Err(
            "画像の幅と高さは16〜4000にしてください。".to_string()
        );
    }
    media_check_dims(width, height)?;
    let color_text = {
        let text = field_text(options, "color");
        if text.is_empty() {
            "#5865F2".to_string()
        } else {
            text
        }
    };
    let base = media_parse_color(&color_text, "color")?;
    let accent_text = field_text(options, "accent");
    let accent = if accent_text.is_empty() {
        [
            255 - base[0] / 2,
            255 - base[1] / 2,
            255 - base[2] / 2,
            255,
        ]
    } else {
        media_parse_color(&accent_text, "accent")?
    };
    let text: String = field_text(options, "text")
        .chars()
        .take(100)
        .collect();
    let band = (height / 8).max(8);
    let top = (height / 40).max(4);
    let mut image = RgbaImage::filled(width, height, base);
    for y in 0..height {
        for x in 0..width {
            let ratio =
                (x + y) as f64 / (width + height).max(1) as f64;
            let mut color = media_mix(
                [base[0], base[1], base[2]],
                [accent[0], accent[1], accent[2]],
                ratio,
            );
            if y >= height - band || y < top {
                color = accent;
            }
            image.set(x as i64, y as i64, color);
        }
    }
    // 💡 文字は白で左寄せ（Python版Pillowの位置に合わせる）
    if !text.is_empty() {
        let scale = (height / 160).clamp(1, 4);
        let (fitted, scale) =
            media_fit_text(&text, scale, width * 7 / 8);
        media_draw_text(
            &mut image,
            (width / 16) as i64,
            (height / 3) as i64,
            &fitted,
            scale,
            [255, 255, 255],
        );
    }
    Ok(image)
}

// 💡 画像加工（切り抜き・白黒・反転・回転・拡縮）
fn media_process(
    mut image: RgbaImage,
    options: &Value,
) -> Result<RgbaImage, String> {
    let crop_x = media_int(&field(options, "crop_x"));
    let crop_y = media_int(&field(options, "crop_y"));
    let mut crop_w = media_int(&field(options, "crop_width"));
    let mut crop_h = media_int(&field(options, "crop_height"));
    if crop_w > 0 || crop_h > 0 {
        if crop_w == 0 {
            crop_w = image.width as i64 - crop_x;
        }
        if crop_h == 0 {
            crop_h = image.height as i64 - crop_y;
        }
        if crop_x < 0
            || crop_y < 0
            || crop_w <= 0
            || crop_h <= 0
            || crop_x + crop_w > image.width as i64
            || crop_y + crop_h > image.height as i64
        {
            return Err("切り抜き範囲が画像の外です。".to_string());
        }
        let mut cropped = RgbaImage::filled(
            crop_w as usize,
            crop_h as usize,
            [0, 0, 0, 0],
        );
        for y in 0..crop_h as usize {
            for x in 0..crop_w as usize {
                cropped.set(
                    x as i64,
                    y as i64,
                    image.get(
                        crop_x as usize + x,
                        crop_y as usize + y,
                    ),
                );
            }
        }
        image = cropped;
    }
    if bool_field(options, "grayscale") {
        for pixel in image.pixels.iter_mut() {
            let gray = (0.299 * pixel[0] as f64
                + 0.587 * pixel[1] as f64
                + 0.114 * pixel[2] as f64) as u8;
            *pixel = [gray, gray, gray, pixel[3]];
        }
    }
    let flip = field_text(options, "flip");
    if flip == "horizontal" || flip == "vertical" {
        let mut flipped = RgbaImage::filled(
            image.width,
            image.height,
            [0, 0, 0, 0],
        );
        for y in 0..image.height {
            for x in 0..image.width {
                let (sx, sy) = if flip == "horizontal" {
                    (image.width - 1 - x, y)
                } else {
                    (x, image.height - 1 - y)
                };
                flipped.set(x as i64, y as i64, image.get(sx, sy));
            }
        }
        image = flipped;
    } else if !flip.is_empty() {
        return Err(
            "flip は horizontal か vertical です。".to_string()
        );
    }
    let rotate =
        media_int(&field(options, "rotate")).rem_euclid(360);
    if !matches!(rotate, 0 | 90 | 180 | 270) {
        return Err(
            "rotate は0、90、180、270のどれかです。".to_string()
        );
    }
    for _ in 0..rotate / 90 {
        let mut rotated = RgbaImage::filled(
            image.height,
            image.width,
            [0, 0, 0, 0],
        );
        for y in 0..rotated.height {
            for x in 0..rotated.width {
                rotated.set(
                    x as i64,
                    y as i64,
                    image.get(y, image.height - 1 - x),
                );
            }
        }
        image = rotated;
    }
    let mut target_w = media_int(&field(options, "width"));
    let mut target_h = media_int(&field(options, "height"));
    if target_w > 0 || target_h > 0 {
        if target_w == 0 {
            target_w = media_round(
                image.width as f64 * target_h as f64
                    / image.height as f64,
            )
            .max(1);
        }
        if target_h == 0 {
            target_h = media_round(
                image.height as f64 * target_w as f64
                    / image.width as f64,
            )
            .max(1);
        }
        if !(1..=4000).contains(&target_w)
            || !(1..=4000).contains(&target_h)
        {
            return Err(
                "画像の幅と高さは1〜4000にしてください。".to_string()
            );
        }
        media_check_dims(target_w as usize, target_h as usize)?;
        image =
            media_resize(&image, target_w as usize, target_h as usize);
    }
    Ok(image)
}

// 💡 額縁を付ける（Python版frame_image_bytesの描画に寄せる）
fn media_frame(
    source: RgbaImage,
    options: &Value,
) -> Result<RgbaImage, String> {
    let style_raw = {
        let text = field_text(options, "style").to_lowercase();
        if text.is_empty() {
            "gold".to_string()
        } else {
            text
        }
    };
    let style = match style_raw.as_str() {
        "gold" | "金" => "gold",
        "wood" | "木" => "wood",
        "black" | "黒" => "black",
        "white" | "白" => "white",
        "silver" | "銀" => "silver",
        _ => {
            return Err(
                "frame_image の style は gold（金）、wood（木）、\
                 black（黒）、white（白）、silver（銀）の\
                 どれかです。"
                    .to_string(),
            )
        }
    };
    if let Some(shadow) = options.get("shadow") {
        if !matches!(shadow, Value::Bool(_) | Value::Null) {
            return Err(
                "frame_image の shadow は true か false です。"
                    .to_string(),
            );
        }
    }
    let shadow =
        !matches!(field(options, "shadow"), Value::Bool(false));
    let title = field_text(options, "title")
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    let author = field_text(options, "author")
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    for (what, text) in [("title", &title), ("author", &author)] {
        if text.chars().count() > 100 {
            return Err(format!(
                "frame_image の {} は100文字までにしてください。",
                what
            ));
        }
    }
    let target_w = media_int(&field(options, "width"));
    if target_w != 0 && !(16..=4000).contains(&target_w) {
        return Err(
            "frame_image の width は16〜4000にしてください。"
                .to_string(),
        );
    }
    let frame_width_option =
        media_int(&field(options, "frame_width"));
    if frame_width_option != 0
        && !(8..=240).contains(&frame_width_option)
    {
        return Err(
            "frame_image の frame_width は8〜240にしてください。"
                .to_string(),
        );
    }
    let inner = if target_w > 0 && target_w as usize != source.width
    {
        let target_h = media_round(
            source.height as f64 * target_w as f64
                / source.width as f64,
        )
        .max(1) as usize;
        media_resize(&source, target_w as usize, target_h)
    } else {
        source
    };
    let (total_w, total_h) = frame_dims(
        inner.width as i64,
        inner.height as i64,
        options,
    )
    .map_err(|error| flow_message(&error))?;
    let (total_w, total_h) = (total_w as usize, total_h as usize);
    media_check_dims(total_w, total_h)?;
    // 💡 (暗い色, 基本色, 明るい色, 縁取り, プレート地, プレート文字)
    let (dark, base, light, trim, plate_bg, plate_fg) = match style {
        "wood" => (
            [62, 36, 18],
            [107, 63, 34],
            [156, 102, 58],
            [214, 176, 128],
            [84, 52, 28],
            [246, 230, 205],
        ),
        "black" => (
            [8, 8, 10],
            [28, 28, 33],
            [74, 74, 84],
            [150, 150, 160],
            [38, 38, 44],
            [235, 235, 240],
        ),
        "white" => (
            [176, 168, 152],
            [232, 227, 216],
            [255, 253, 248],
            [198, 188, 168],
            [240, 236, 226],
            [84, 76, 62],
        ),
        "silver" => (
            [110, 118, 128],
            [176, 184, 194],
            [238, 242, 246],
            [255, 255, 255],
            [150, 158, 168],
            [32, 38, 46],
        ),
        _ => (
            [122, 82, 8],
            [184, 134, 30],
            [246, 211, 101],
            [255, 242, 176],
            [146, 104, 24],
            [255, 246, 214],
        ),
    };
    let frame_w = if frame_width_option == 0 {
        media_round(inner.width as f64 * 0.062).clamp(20, 76)
            as usize
    } else {
        frame_width_option as usize
    };
    let mat = media_round(frame_w as f64 * 0.55).max(10) as usize;
    let scale = (inner.width as f64 / 800.0).max(0.5);
    let plate_lines =
        [&title, &author].iter().filter(|t| !t.is_empty()).count();
    let mut bottom_w = frame_w;
    if plate_lines > 0 {
        let plate = if plate_lines > 1 { 64.0 } else { 52.0 };
        bottom_w = bottom_w.max(media_round(plate * scale) as usize);
    }
    let pad = if shadow {
        media_round(frame_w as f64 * 0.95) as usize
    } else {
        0
    };
    let mut canvas =
        RgbaImage::filled(total_w, total_h, [0, 0, 0, 0]);
    let fill_rect = |canvas: &mut RgbaImage,
                     x0: i64,
                     y0: i64,
                     x1: i64,
                     y1: i64,
                     color: [u8; 4]| {
        for y in y0..=y1 {
            for x in x0..=x1 {
                canvas.set(x, y, color);
            }
        }
    };
    let (fx, fy) = (pad as i64, pad as i64);
    let (fw, fh) = (
        (total_w - pad * 2) as i64,
        (total_h - pad * 2) as i64,
    );
    if shadow {
        for y in 0..total_h {
            let wall = media_mix(
                [238, 235, 229],
                [214, 210, 201],
                y as f64 / (total_h - 1).max(1) as f64,
            );
            fill_rect(
                &mut canvas,
                0,
                y as i64,
                total_w as i64 - 1,
                y as i64,
                wall,
            );
        }
        // 💡 ぼかした影（額縁の外側だけ暗くする）
        let blur = media_round(frame_w as f64 * 0.45).max(6) as i64;
        let off_x = media_round(pad as f64 * 0.32);
        let off_y = media_round(pad as f64 * 0.42);
        let (sx0, sy0) = (fx + off_x, fy + off_y);
        let (sx1, sy1) = (sx0 + fw - 1, sy0 + fh - 1);
        for y in 0..total_h as i64 {
            for x in 0..total_w as i64 {
                if x >= fx && x < fx + fw && y >= fy && y < fy + fh {
                    continue;
                }
                let dx = (sx0 - x).max(x - sx1).max(0) as f64;
                let dy = (sy0 - y).max(y - sy1).max(0) as f64;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < blur as f64 {
                    let ratio =
                        (1.0 - dist / blur as f64).powi(2) * 0.42;
                    let pixel =
                        canvas.get(x as usize, y as usize);
                    canvas.set(x, y, [
                        (pixel[0] as f64 * (1.0 - ratio)) as u8,
                        (pixel[1] as f64 * (1.0 - ratio)) as u8,
                        (pixel[2] as f64 * (1.0 - ratio)) as u8,
                        255,
                    ]);
                }
            }
        }
    }
    fill_rect(
        &mut canvas,
        fx,
        fy,
        fx + fw - 1,
        fy + fh - 1,
        [base[0], base[1], base[2], 255],
    );
    // 💡 同心矩形で額縁の断面を表す
    let steps = frame_w.max(bottom_w);
    for i in 0..steps {
        let depth = (i as f64 / frame_w as f64).min(1.0);
        let profile = (depth * std::f64::consts::PI * 0.82).sin();
        let mut color =
            media_mix(dark, base, 0.25 + profile * 0.75);
        if style == "wood" {
            let grain =
                (i as f64 * 0.9 + (i as f64 * 0.23).sin() * 2.4)
                    .sin();
            let toward = if grain > 0.0 { dark } else { light };
            color = media_mix(
                [color[0], color[1], color[2]],
                toward,
                grain.abs() * 0.18,
            );
        }
        if i < (frame_w as f64 * 0.05).round().max(2.0) as usize {
            color =
                media_mix([color[0], color[1], color[2]], dark, 0.55);
        }
        let i = i as i64;
        let (x0, y0) = (fx + i, fy + i);
        let (x1, y1) = (fx + fw - 1 - i, fy + fh - 1 - i);
        if (i as usize) < frame_w {
            fill_rect(&mut canvas, x0, y0, x1, y0, color);
            fill_rect(&mut canvas, x0, y0, x0, y1, color);
            fill_rect(&mut canvas, x1, y0, x1, y1, color);
        }
        if (i as usize) < bottom_w {
            fill_rect(&mut canvas, x0, y1, x1, y1, color);
        }
    }
    // 💡 内側の縁取り線
    let trim_w =
        media_round(frame_w as f64 * 0.07).max(2) as i64;
    for i in 0..trim_w {
        let x0 = fx + frame_w as i64 - trim_w + i;
        let y0 = fy + frame_w as i64 - trim_w + i;
        let x1 = fx + fw - frame_w as i64 + trim_w - 1 - i;
        let y1 = fy + fh - bottom_w as i64 + trim_w - 1 - i;
        let color = [trim[0], trim[1], trim[2], 255];
        fill_rect(&mut canvas, x0, y0, x1, y0, color);
        fill_rect(&mut canvas, x0, y1, x1, y1, color);
        fill_rect(&mut canvas, x0, y0, x0, y1, color);
        fill_rect(&mut canvas, x1, y0, x1, y1, color);
    }
    // 💡 四隅のひし形飾り
    let corner = media_round(frame_w as f64 * 0.20).max(5);
    let corner_color = media_mix(base, light, 0.65);
    for (cx, cy) in [
        (fx + frame_w as i64 / 2, fy + frame_w as i64 / 2),
        (
            fx + fw - frame_w as i64 / 2 - 1,
            fy + frame_w as i64 / 2,
        ),
        (
            fx + frame_w as i64 / 2,
            fy + fh - bottom_w as i64 / 2 - 1,
        ),
        (
            fx + fw - frame_w as i64 / 2 - 1,
            fy + fh - bottom_w as i64 / 2 - 1,
        ),
    ] {
        for dy in -corner..=corner {
            let span = corner - dy.abs();
            fill_rect(
                &mut canvas,
                cx - span,
                cy + dy,
                cx + span,
                cy + dy,
                corner_color,
            );
        }
    }
    // 💡 マットと中身（半透明は台紙色へ合成）
    let (mx, my) = (fx + frame_w as i64, fy + frame_w as i64);
    let (mw, mh) = (
        fw - frame_w as i64 * 2,
        fh - frame_w as i64 - bottom_w as i64,
    );
    for y in 0..mh {
        let color = media_mix(
            [250, 248, 242],
            [238, 234, 224],
            y as f64 / (mh - 1).max(1) as f64,
        );
        fill_rect(&mut canvas, mx, my + y, mx + mw - 1, my + y, color);
    }
    let (ix, iy) = (mx + mat as i64, my + mat as i64);
    for y in 0..inner.height {
        for x in 0..inner.width {
            let pixel = inner.get(x, y);
            let alpha = pixel[3] as f64 / 255.0;
            let blended = [
                (pixel[0] as f64 * alpha + 246.0 * (1.0 - alpha))
                    as u8,
                (pixel[1] as f64 * alpha + 243.0 * (1.0 - alpha))
                    as u8,
                (pixel[2] as f64 * alpha + 235.0 * (1.0 - alpha))
                    as u8,
                255,
            ];
            canvas.set(ix + x as i64, iy + y as i64, blended);
        }
    }
    // 💡 プレート地と題名・作者の文字
    if plate_lines > 0 {
        let plate_h = ((if plate_lines > 1 { 58.0 } else { 42.0 })
            * scale)
            .round()
            .max(24.0) as i64;
        let plate_w = ((fw as f64 * 0.62).round() as i64)
            .min(fw - frame_w as i64);
        let plate_x = fx + (fw - plate_w) / 2;
        let plate_y =
            fy + fh - bottom_w as i64 + (bottom_w as i64 - plate_h) / 2;
        fill_rect(
            &mut canvas,
            plate_x,
            plate_y,
            plate_x + plate_w,
            plate_y + plate_h,
            [plate_bg[0], plate_bg[1], plate_bg[2], 255],
        );
        // 💡 題名は大きく、作者は小さく中央へ刻む
        // 💡 （Python版の24/18px比に寄せ、収まらなければ縮める）
        let lines: Vec<(&String, usize)> = [
            (&title, (24.0 * scale / 16.0).round() as usize),
            (&author, (18.0 * scale / 16.0).round() as usize),
        ]
        .into_iter()
        .filter(|(text, _)| !text.is_empty())
        .map(|(text, size)| (text, size.max(1)))
        .collect();
        let mut sizes: Vec<usize> =
            lines.iter().map(|(_, size)| *size).collect();
        while sizes.iter().map(|size| size * 18).sum::<usize>()
            > plate_h as usize
            && sizes.iter().any(|size| *size > 1)
        {
            for size in sizes.iter_mut() {
                *size = size.saturating_sub(1).max(1);
            }
        }
        let total_h: usize =
            sizes.iter().map(|size| size * 18).sum();
        let mut cursor =
            plate_y + (plate_h - total_h as i64) / 2;
        for ((text, _), size) in lines.iter().zip(sizes.iter()) {
            let (fitted, fitted_scale) = media_fit_text(
                text,
                *size,
                (plate_w - 16).max(16) as usize,
            );
            let text_w = media_text_width(&fitted) * fitted_scale;
            media_draw_text(
                &mut canvas,
                plate_x + (plate_w - text_w as i64) / 2,
                cursor,
                &fitted,
                fitted_scale,
                plate_fg,
            );
            cursor += (size * 18) as i64;
        }
    }
    Ok(canvas)
}


// 💡 名言画像を描く（Python版quote_image_bytesに寄せる）
// 💡 左に大きなアバターを白黒＋黒フェード、右に大きな引用文
fn media_quote(
    source: RgbaImage,
    options: &Value,
) -> Result<RgbaImage, String> {
    let text = field_text(options, "text").trim().to_string();
    if text.is_empty() {
        return Err(
            "make_quote_image には text が必要です。".to_string()
        );
    }
    if text.chars().count() > 300 {
        return Err(
            "make_quote_image の text は300文字までに\\
             してください。"
                .to_string(),
        );
    }
    let author = field_text(options, "author")
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    let username = field_text(options, "username")
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    let (width, height) = (1200usize, 675usize);
    let mut canvas =
        RgbaImage::filled(width, height, [0, 0, 0, 255]);
    // 💡 アバターを正方形へ切り抜き、白黒化して右端を溶かす
    let side = source.width.min(source.height).max(1);
    let mut avatar = RgbaImage::filled(side, side, [0, 0, 0, 255]);
    for y in 0..side {
        for x in 0..side {
            avatar.set(
                x as i64,
                y as i64,
                source.get(
                    (source.width - side) / 2 + x,
                    (source.height - side) / 2 + y,
                ),
            );
        }
    }
    let avatar = media_resize(&avatar, height, height);
    let fade_start = height * 45 / 100;
    for y in 0..height {
        for x in 0..height {
            let pixel = avatar.get(x, y);
            let gray = (0.299 * pixel[0] as f64
                + 0.587 * pixel[1] as f64
                + 0.114 * pixel[2] as f64) as f64;
            let keep = if x >= fade_start {
                let ratio = (x - fade_start) as f64
                    / (height - fade_start).max(1) as f64;
                (1.0 - ratio).powf(1.5)
            } else {
                1.0
            };
            let value = (gray * keep) as u8;
            canvas.set(
                x as i64,
                y as i64,
                [value, value, value, 255],
            );
        }
    }
    let text_x = (width * 52 / 100) as i64;
    let text_w = width - text_x as usize - 56;
    // 💡 引用符を薄く大きく置く
    media_draw_text(
        &mut canvas,
        text_x - 8,
        36,
        "\u{201c}",
        6,
        [90, 90, 90],
    );
    // 💡 本文は収まる最大の倍率を選ぶ（クラスタ単位で折り返す）
    let wrap = |scale: usize| -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        for paragraph in text.split('\n') {
            let mut line = String::new();
            let mut line_w = 0usize;
            for cluster in media_clusters(paragraph) {
                let piece = &paragraph[cluster.start..cluster.end];
                let piece_w = cluster.width * scale;
                if !line.is_empty() && line_w + piece_w > text_w {
                    lines.push(line.trim_end().to_string());
                    line = String::new();
                    line_w = 0;
                    if piece == " " {
                        continue;
                    }
                }
                line.push_str(piece);
                line_w += piece_w;
            }
            lines.push(line);
        }
        lines
    };
    let mut chosen: Option<(usize, Vec<String>)> = None;
    for scale in (2..=4usize).rev() {
        let lines = wrap(scale);
        if lines.len() * scale * 21 <= 360 {
            chosen = Some((scale, lines));
            break;
        }
    }
    let (scale, mut lines) = match chosen {
        Some(pair) => pair,
        None => (2, wrap(2)),
    };
    lines.truncate(10);
    let line_h = (scale * 21) as i64;
    let block_h = line_h * lines.len() as i64;
    let mut cursor =
        ((height as i64 - 150 - block_h) / 2).max(120);
    for line in &lines {
        media_draw_text(
            &mut canvas,
            text_x,
            cursor,
            line,
            scale,
            [255, 255, 255],
        );
        cursor += line_h;
    }
    // 💡 名前とユーザー名は下部へ
    let name_y = height as i64 - 132;
    if !author.is_empty() {
        let (fitted, fitted_scale) =
            media_fit_text(&author, 2, text_w);
        media_draw_text(
            &mut canvas,
            text_x,
            name_y,
            &fitted,
            fitted_scale,
            [255, 255, 255],
        );
    }
    if !username.is_empty() {
        let label = format!("@{}", username);
        let (fitted, fitted_scale) =
            media_fit_text(&label, 2, text_w);
        media_draw_text(
            &mut canvas,
            text_x,
            name_y + 52,
            &fitted,
            fitted_scale,
            [160, 160, 160],
        );
    }
    // 💡 ビットマップ拡大の粗さを右側だけ軽くぼかす
    let source_pixels = canvas.pixels.clone();
    for y in 1..height - 1 {
        for x in (text_x as usize)..width - 1 {
            let mut sum = [0u32; 3];
            for dy in 0..3usize {
                for dx in 0..3usize {
                    let pixel = source_pixels
                        [(y + dy - 1) * width + x + dx - 1];
                    for channel in 0..3 {
                        sum[channel] += pixel[channel] as u32;
                    }
                }
            }
            let center = source_pixels[y * width + x];
            let mut pixel = [0u8; 4];
            for channel in 0..3 {
                pixel[channel] = ((center[channel] as u32 * 2
                    + sum[channel] / 9)
                    / 3) as u8;
            }
            pixel[3] = 255;
            canvas.set(x as i64, y as i64, pixel);
        }
    }
    Ok(canvas)
}

// 💡 実接続のメディア組み込みを実行する
fn media_live(name: &str, args: &[Value]) -> Result<Value, String> {
    match name {
        "make_image" => {
            let dest = args.first().ok_or_else(|| {
                "make_image には出力先のパスが必要です。".to_string()
            })?;
            let dest = to_text(dest);
            if filename_extension(&dest) != "png" {
                return Err(
                    "make_image の出力先は .png にしてください。"
                        .to_string(),
                );
            }
            let options = media_options(args, 1);
            let mut width = media_int(&field(&options, "width"));
            if width == 0 {
                width = 800;
            }
            let mut height = media_int(&field(&options, "height"));
            if height == 0 {
                height = 450;
            }
            if width < 0 || height < 0 {
                return Err(
                    "画像の幅と高さは16〜4000にしてください。"
                        .to_string(),
                );
            }
            let image = media_make_image(
                width as usize,
                height as usize,
                &options,
            )?;
            media_save(&image, &dest, &options)
        }
        "image_info" => {
            let source =
                args.first().cloned().unwrap_or(Value::Null);
            // 💡 Discord添付レコードは寸法を持つので取得しない
            if source.is_object()
                && media_source_path(&source).starts_with("https://")
            {
                let width =
                    media_int(&field(&source, "width")).max(0);
                let height =
                    media_int(&field(&source, "height")).max(0);
                let filename = attachment_filename(&source);
                let extension = filename_extension(&filename);
                let record = media_file_descriptor(
                    &filename,
                    width,
                    height,
                    &Value::empty_object(),
                );
                return Ok(obj(vec![
                    ("filename", text_value(&filename)),
                    ("extension", text_value(&extension)),
                    ("format", text_value(&extension)),
                    (
                        "size",
                        Value::Num(
                            field(&source, "size")
                                .as_num()
                                .unwrap_or(0.0),
                        ),
                    ),
                    ("width", Value::Num(width as f64)),
                    ("height", Value::Num(height as f64)),
                    ("content_type", field(&record, "content_type")),
                ]));
            }
            let (data, filename) = media_source_bytes(&source)?;
            let (width, height) = media_image_size(&data, &filename);
            let extension = filename_extension(&filename);
            let record = media_file_descriptor(
                &filename,
                width as i64,
                height as i64,
                &Value::empty_object(),
            );
            Ok(obj(vec![
                ("filename", text_value(&filename)),
                ("extension", text_value(&extension)),
                ("format", text_value(&extension)),
                ("size", Value::Num(data.len() as f64)),
                ("width", Value::Num(width as f64)),
                ("height", Value::Num(height as f64)),
                ("content_type", field(&record, "content_type")),
            ]))
        }
        "process_image" => {
            if args.len() < 2 {
                return Err(
                    "process_image には対象と出力先が必要です。"
                        .to_string(),
                );
            }
            let options = media_options(args, 2);
            let (data, _) = media_source_bytes(&args[0])?;
            media_check_max_size(&options, data.len())?;
            let mut animation = media_decode_all(&data)?;
            for frame in animation.frames.iter_mut() {
                frame.image =
                    media_process(frame.image.clone(), &options)?;
            }
            animation.width = animation.first().width;
            animation.height = animation.first().height;
            media_save_all(&animation, &to_text(&args[1]), &options)
        }
        "overlay_image" => {
            if args.len() < 3 {
                return Err(
                    "overlay_image には対象・重ね画像・出力先が\
                     必要です。"
                        .to_string(),
                );
            }
            let options = media_options(args, 3);
            let (base_data, _) = media_source_bytes(&args[0])?;
            let (over_data, _) = media_source_bytes(&args[1])?;
            media_check_max_size(
                &options,
                base_data.len().max(over_data.len()),
            )?;
            let mut base = media_decode_all(&base_data)?;
            let mut over = media_decode_all(&over_data)?;
            let target_w = media_int(&field(&options, "width"));
            let target_h = media_int(&field(&options, "height"));
            if target_w > 0 || target_h > 0 {
                let width = if target_w > 0 {
                    target_w as usize
                } else {
                    base.width
                };
                let height = if target_h > 0 {
                    target_h as usize
                } else {
                    base.height
                };
                media_check_dims(width, height)?;
                for frame in over.frames.iter_mut() {
                    frame.image =
                        media_resize(&frame.image, width, height);
                }
                over.width = width;
                over.height = height;
            }
            let pos_x = media_int(&field(&options, "x"));
            let pos_y = media_int(&field(&options, "y"));
            // 💡 土台の各フレームへ重ね画像を合成する
            // 💡 （重ね側もアニメーションなら循環させる）
            for (index, frame) in base.frames.iter_mut().enumerate() {
                let over_image =
                    &over.frames[index % over.frames.len()].image;
                let base_image = &mut frame.image;
                for y in 0..over_image.height {
                    for x in 0..over_image.width {
                        let dx = pos_x + x as i64;
                        let dy = pos_y + y as i64;
                        if dx < 0
                            || dy < 0
                            || dx as usize >= base_image.width
                            || dy as usize >= base_image.height
                        {
                            continue;
                        }
                        let pixel = over_image.get(x, y);
                        if pixel[3] == 0 {
                            continue;
                        }
                        let under =
                            base_image.get(dx as usize, dy as usize);
                        let ratio = pixel[3] as f64 / 255.0;
                        base_image.set(dx, dy, [
                            (pixel[0] as f64 * ratio
                                + under[0] as f64 * (1.0 - ratio))
                                as u8,
                            (pixel[1] as f64 * ratio
                                + under[1] as f64 * (1.0 - ratio))
                                as u8,
                            (pixel[2] as f64 * ratio
                                + under[2] as f64 * (1.0 - ratio))
                                as u8,
                            under[3].max(pixel[3]),
                        ]);
                    }
                }
            }
            media_save_all(&base, &to_text(&args[2]), &options)
        }
        "frame_image" => {
            if args.len() < 2 {
                return Err(
                    "frame_image には対象と出力先が必要です。"
                        .to_string(),
                );
            }
            let options = media_options(args, 2);
            let (data, _) = media_source_bytes(&args[0])?;
            media_check_max_size(&options, data.len())?;
            let mut animation = media_decode_all(&data)?;
            for frame in animation.frames.iter_mut() {
                frame.image =
                    media_frame(frame.image.clone(), &options)?;
            }
            animation.width = animation.first().width;
            animation.height = animation.first().height;
            media_save_all(&animation, &to_text(&args[1]), &options)
        }
        "make_quote_image" => {
            if args.len() < 2 {
                return Err(
                    "make_quote_image にはアバターと出力先が\
                     必要です。"
                        .to_string(),
                );
            }
            let options = media_options(args, 2);
            let (data, _) = media_source_bytes(&args[0])?;
            media_check_max_size(&options, data.len())?;
            let animation = media_decode_all(&data)?;
            let image =
                media_quote(animation.first().clone(), &options)?;
            media_save(&image, &to_text(&args[1]), &options)
        }
        _ => Err(format!("{} に対応していません。", name)),
    }
}

// 📌 外部コマンド実行（run_external）
// 🔐 bot宣言のexternal_commands許可リストだけを、シェルなし・
// 🔐 入出力上限・タイムアウト・最小環境変数で実行する
// 💡 上限付きで読み切る（超えた分は捨てて印を付ける）
fn external_read_capped(
    mut reader: impl std::io::Read,
    limit: usize,
) -> (Vec<u8>, bool) {
    let mut kept: Vec<u8> = Vec::new();
    let mut truncated = false;
    let mut buffer = [0u8; 8192];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                let room = limit.saturating_sub(kept.len());
                if count > room {
                    kept.extend_from_slice(&buffer[..room]);
                    truncated = true;
                } else {
                    kept.extend_from_slice(&buffer[..count]);
                }
            }
            Err(_) => break,
        }
    }
    (kept, truncated)
}

// 💡 run_externalを実実行する（VM側で許可・引数検査済みだが再検査する）
fn run_external_live(
    bot: &Value,
    args: &[Value],
) -> Result<Value, String> {
    let name = args.first().map(to_text).unwrap_or_default();
    let decl = list_field(bot, "external_commands")
        .into_iter()
        .find(|item| str_field(item, "name") == name)
        .ok_or_else(|| {
            format!(
                "外部コマンド {} は bot 宣言の \
                 external_commands で許可されていません。\
                 明示opt-inが必要です。",
                name
            )
        })?;
    let command = str_field(&decl, "command");
    if command.is_empty() || command.contains('\0') {
        return Err(format!(
            "外部コマンド {} の実行ファイルが見つかりません。\
             bot 宣言の command の場所を確認してください。",
            name
        ));
    }
    let mut argv: Vec<String> = Vec::new();
    if let Some(raw) = args.get(1) {
        if !matches!(raw, Value::Null) {
            if !raw.is_list() {
                return Err(
                    "run_external の2番目は引数のリストに\
                     してください。"
                        .to_string(),
                );
            }
            let items = raw.items();
            if items.len() > 32 {
                return Err(
                    "run_external の引数は32件までです。".to_string()
                );
            }
            for item in &items {
                if !matches!(item, Value::Str(_) | Value::Num(_)) {
                    return Err(
                        "run_external の引数は文字列か数値の\
                         リストにしてください。"
                            .to_string(),
                    );
                }
                let text = to_text(item);
                if text.chars().count() > 4000
                    || text.contains('\0')
                {
                    return Err(
                        "run_external の引数が長すぎるか、\
                         使えない文字が入っています。"
                            .to_string(),
                    );
                }
                argv.push(text);
            }
        }
    }
    let options = media_options(args, 2);
    let input = to_text(&field(&options, "input"));
    let mut max_input = media_int(&field(&decl, "max_input_bytes"));
    if max_input == 0 {
        max_input = 65536;
    }
    if input.len() as i64 > max_input {
        return Err(format!(
            "run_external の入力は{}バイト以内にしてください。",
            max_input
        ));
    }
    let mut timeout =
        field(&decl, "timeout_seconds").as_num().unwrap_or(0.0);
    if timeout == 0.0 {
        timeout = 10.0;
    }
    if let Some(requested) =
        field(&options, "timeout_seconds").as_num()
    {
        if requested < timeout {
            timeout = requested;
        }
    }
    if timeout <= 0.0 || !timeout.is_finite() {
        return Err(
            "run_external の timeout が正しくありません。".to_string()
        );
    }
    let mut max_output =
        media_int(&field(&decl, "max_output_bytes"));
    if max_output == 0 {
        max_output = 65536;
    }
    let max_output = max_output.max(0) as usize;
    let mut process_command = process::Command::new(&command);
    process_command
        .args(&argv)
        .current_dir(audio_base_dir())
        .stdin(process::Stdio::piped())
        .stdout(process::Stdio::piped())
        .stderr(process::Stdio::piped())
        .env_clear();
    // 🔐 環境変数は最小限だけ渡す（トークン・鍵は渡さない）
    for key in [
        "PATH", "LANG", "LC_ALL", "TZ", "SYSTEMROOT", "WINDIR",
        "TEMP", "TMP",
    ] {
        if let Some(value) = env::var_os(key) {
            process_command.env(key, value);
        }
    }
    let mut child = process_command.spawn().map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            format!(
                "外部コマンド {} の実行ファイルが見つかりません。\
                 bot 宣言の command の場所を確認してください。",
                name
            )
        } else {
            format!("外部コマンド {} を実行できませんでした。", name)
        }
    })?;
    // 💡 入力・出力を別スレッドで流し、詰まりを避ける
    let input_bytes = input.into_bytes();
    let stdin_thread = child.stdin.take().map(|mut stdin| {
        std::thread::spawn(move || {
            use std::io::Write as _;
            let _ = stdin.write_all(&input_bytes);
        })
    });
    let stdout_thread = child.stdout.take().map(|stdout| {
        std::thread::spawn(move || {
            external_read_capped(stdout, max_output)
        })
    });
    let stderr_thread = child.stderr.take().map(|stderr| {
        std::thread::spawn(move || {
            external_read_capped(stderr, max_output)
        })
    });
    let deadline = Instant::now() + Duration::from_secs_f64(timeout);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    // 💡 直接の子だけ止める（孫プロセスは残り得る）
                    let _ = child.kill();
                    let _ = child.wait();
                    if let Some(thread) = stdin_thread {
                        let _ = thread.join();
                    }
                    if let Some(thread) = stdout_thread {
                        let _ = thread.join();
                    }
                    if let Some(thread) = stderr_thread {
                        let _ = thread.join();
                    }
                    return Err(format!(
                        "外部コマンド {} が時間内に\
                         終わりませんでした。",
                        name
                    ));
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => {
                return Err(format!(
                    "外部コマンド {} を実行できませんでした。",
                    name
                ))
            }
        }
    };
    if let Some(thread) = stdin_thread {
        let _ = thread.join();
    }
    let (stdout, stdout_truncated) = stdout_thread
        .and_then(|thread| thread.join().ok())
        .unwrap_or_default();
    let (stderr, stderr_truncated) = stderr_thread
        .and_then(|thread| thread.join().ok())
        .unwrap_or_default();
    let exit_code = match status.code() {
        Some(code) => code,
        None => {
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                -status.signal().unwrap_or(1)
            }
            #[cfg(not(unix))]
            {
                -1
            }
        }
    };
    Ok(obj(vec![
        ("exit_code", Value::Num(exit_code as f64)),
        (
            "stdout",
            text_value(&String::from_utf8_lossy(&stdout)),
        ),
        (
            "stderr",
            text_value(&String::from_utf8_lossy(&stderr)),
        ),
        (
            "truncated",
            Value::Bool(stdout_truncated || stderr_truncated),
        ),
    ]))
}
