// 📌 実接続ホスト拡張（メディア実ファイル・外部コマンド）
// 💡 依存クレートを増やさず、PNG（inflate/deflate自前）・BMP・
// 💡 GIF（先頭フレーム）を読み書きする。JPEG・WebPは寸法取得
// 💡 （image_info）だけ対応し、画素の復号・符号化は明示エラーに
// 💡 する（Python版Pillow有り・Go版標準ライブラリとの差）
// 🔐 ファイルはBotフォルダ配下の相対パスだけ（safe_local_path）
// 🔐 外部コマンドはbot宣言の許可リストだけをシェルなしで実行する

// 💡 画像の画素数上限（Python版MAX_IMAGE_PIXELSと同じ）
const MEDIA_MAX_PIXELS: usize = 16_000_000;
// 💡 添付サイズ上限（Python版MAX_ATTACHMENT_SIZEと同じ）
const MEDIA_MAX_BYTES: usize = 25_000_000;

// 💡 RGBA画像（行優先・左上原点）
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

// 📌 GIF読み書き（先頭フレーム）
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

// 💡 GIFをRGBAへ復号する（アニメーションは先頭フレームだけ）
fn gif_decode(data: &[u8]) -> Result<RgbaImage, String> {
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
    let mut transparent: Option<usize> = None;
    let mut canvas = RgbaImage::filled(width, height, [0, 0, 0, 0]);
    let mut frames = 0usize;
    while pos < data.len() {
        match data[pos] {
            0x3b => break,
            0x21 => {
                // 💡 拡張ブロック（図形制御で透明色を読む）
                let label = *data.get(pos + 1).ok_or_else(bad)?;
                pos += 2;
                loop {
                    let size =
                        *data.get(pos).ok_or_else(bad)? as usize;
                    pos += 1;
                    if size == 0 {
                        break;
                    }
                    let block =
                        data.get(pos..pos + size).ok_or_else(bad)?;
                    if label == 0xf9 && size >= 4 && block[0] & 1 != 0
                    {
                        transparent = Some(block[3] as usize);
                    }
                    pos += size;
                }
            }
            0x2c => {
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
                frames += 1;
                // 💡 先頭フレームだけ使う
                break;
            }
            _ => return Err(bad()),
        }
    }
    if frames == 0 {
        return Err(bad());
    }
    Ok(canvas)
}

// 💡 RGBA画像をGIFへ符号化する（256色へ減色、半透明は不透明化）
fn gif_encode(image: &RgbaImage) -> Vec<u8> {
    // 💡 色が256色以内ならそのまま、超えたら3-3-2bitへ減色する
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
    // 💡 LZW符号化（最小コード8bit）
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
    let mut out = Vec::new();
    out.extend_from_slice(b"GIF89a");
    out.extend_from_slice(&(image.width as u16).to_le_bytes());
    out.extend_from_slice(&(image.height as u16).to_le_bytes());
    out.extend_from_slice(&[0xf7, 0, 0]);
    for rgb in &palette {
        out.extend_from_slice(rgb);
    }
    if has_transparent {
        out.extend_from_slice(&[0x21, 0xf9, 4, 1, 0, 0, 0, 0]);
    }
    out.push(0x2c);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(image.width as u16).to_le_bytes());
    out.extend_from_slice(&(image.height as u16).to_le_bytes());
    out.push(0);
    out.push(8);
    for chunk in compressed.chunks(255) {
        out.push(chunk.len() as u8);
        out.extend_from_slice(chunk);
    }
    out.push(0);
    out.push(0x3b);
    out
}

// 📌 JPEG・WebPの寸法だけ読む（画素復号は未対応）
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

// 💡 画像バイト列をRGBAへ復号する（形式は中身で判定）
fn media_decode(data: &[u8]) -> Result<RgbaImage, String> {
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        png_decode(data)
    } else if data.starts_with(b"GIF8") {
        gif_decode(data)
    } else if data.starts_with(b"BM") {
        bmp_decode(data)
    } else if data.starts_with(&[0xff, 0xd8]) {
        Err("JPEG画像の加工はこの実行系では未対応です。\
             PNG・GIF・BMPへ変換するか、Python版（Pillow）・\
             Go単体版を使ってください。"
            .to_string())
    } else if data.len() >= 12
        && data.starts_with(b"RIFF")
        && &data[8..12] == b"WEBP"
    {
        Err("WebP画像の加工はこの実行系では未対応です。\
             PNG・GIF・BMPへ変換するか、Python版（Pillow）を\
             使ってください。"
            .to_string())
    } else {
        Err("画像ファイルが読めませんでした。".to_string())
    }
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
        "jpg" | "jpeg" => Err(
            "JPEG形式への出力はこの実行系では未対応です。\
             出力先を .png / .gif / .bmp にしてください。"
                .to_string(),
        ),
        "webp" => Err(
            "WebP形式への出力はこの実行系では未対応です。\
             出力先を .png / .gif / .bmp にしてください。"
                .to_string(),
        ),
        _ => Err("出力先は画像ファイルにしてください。".to_string()),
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
    let data = media_encode(image, &extension)?;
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

// 💡 カード風画像を作る（Python版Pillow無しと同じ模様）
// 💡 textは文字描画せず模様の種にする（フォントを持たないため）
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
    let text = field_text(options, "text");
    // 💡 文字由来の模様種（FNV-1aを広げた決定的な列）
    let mut seed = [0u8; 32];
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    for (index, slot) in seed.iter_mut().enumerate() {
        hash ^= (index as u64).wrapping_add(0x9e37_79b9);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        *slot = (hash >> 32) as u8;
    }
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
            } else if !text.is_empty()
                && seed[(x / 32 + y / 32) % seed.len()] % 5 == 0
                && y > band
            {
                for channel in color.iter_mut().take(3) {
                    *channel = channel.saturating_add(40);
                }
            }
            image.set(x as i64, y as i64, color);
        }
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
// 💡 プレートの文字は描かず地だけ描く（フォントを持たないため）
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
    // 💡 (暗い色, 基本色, 明るい色, 縁取り, プレート地)
    let (dark, base, light, trim, plate_bg) = match style {
        "wood" => (
            [62, 36, 18],
            [107, 63, 34],
            [156, 102, 58],
            [214, 176, 128],
            [84, 52, 28],
        ),
        "black" => (
            [8, 8, 10],
            [28, 28, 33],
            [74, 74, 84],
            [150, 150, 160],
            [38, 38, 44],
        ),
        "white" => (
            [176, 168, 152],
            [232, 227, 216],
            [255, 253, 248],
            [198, 188, 168],
            [240, 236, 226],
        ),
        "silver" => (
            [110, 118, 128],
            [176, 184, 194],
            [238, 242, 246],
            [255, 255, 255],
            [150, 158, 168],
        ),
        _ => (
            [122, 82, 8],
            [184, 134, 30],
            [246, 211, 101],
            [255, 242, 176],
            [146, 104, 24],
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
    // 💡 プレート地（文字は描かない）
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
            let image = media_process(media_decode(&data)?, &options)?;
            media_save(&image, &to_text(&args[1]), &options)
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
            let mut base = media_decode(&base_data)?;
            let mut over = media_decode(&over_data)?;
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
                over = media_resize(&over, width, height);
            }
            let pos_x = media_int(&field(&options, "x"));
            let pos_y = media_int(&field(&options, "y"));
            for y in 0..over.height {
                for x in 0..over.width {
                    let dx = pos_x + x as i64;
                    let dy = pos_y + y as i64;
                    if dx < 0
                        || dy < 0
                        || dx as usize >= base.width
                        || dy as usize >= base.height
                    {
                        continue;
                    }
                    let pixel = over.get(x, y);
                    if pixel[3] == 0 {
                        continue;
                    }
                    let under =
                        base.get(dx as usize, dy as usize);
                    let ratio = pixel[3] as f64 / 255.0;
                    base.set(dx, dy, [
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
            media_save(&base, &to_text(&args[2]), &options)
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
            let image =
                media_frame(media_decode(&data)?, &options)?;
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
