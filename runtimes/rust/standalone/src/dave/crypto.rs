// 📌 DAVE暗号基盤（MLS ciphersuite 2）
// 💡 SHA-256・HMAC・AES-128-GCM・乱数は既存依存のringを使う
// 💡 （rustls経由で既にCargo.lockにある版を直接依存化した）。
// 💡 P-256のECDH・ECDSAはringが静的秘密鍵からのECDHを
// 💡 公開していないため自前実装する。スカラー倍は定数時間では
// 💡 ないため、秘密鍵は通話ごとの使い捨てに限る前提で使う

use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_128_GCM};
use ring::rand::SecureRandom;

// 📌 暗号エラー（日本語で返す）
pub(crate) type CryptoResult<T> = Result<T, String>;

// 💡 乱数バイト列
pub(crate) fn random_bytes(len: usize) -> CryptoResult<Vec<u8>> {
    let mut buf = vec![0u8; len];
    ring::rand::SystemRandom::new()
        .fill(&mut buf)
        .map_err(|_| "乱数を生成できませんでした。".to_string())?;
    Ok(buf)
}

// 💡 SHA-256
pub(crate) fn sha256(data: &[u8]) -> [u8; 32] {
    let digest = ring::digest::digest(&ring::digest::SHA256, data);
    let mut out = [0u8; 32];
    out.copy_from_slice(digest.as_ref());
    out
}

// 💡 HMAC-SHA256
pub(crate) fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, key);
    let tag = ring::hmac::sign(&key, data);
    let mut out = [0u8; 32];
    out.copy_from_slice(tag.as_ref());
    out
}

// 💡 HMAC-SHA256の検証（定数時間比較はring側）
pub(crate) fn hmac_verify(key: &[u8], data: &[u8], tag: &[u8]) -> bool {
    let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, key);
    ring::hmac::verify(&key, data, tag).is_ok()
}

// 💡 HKDF-Extract（RFC 5869。salt空はゼロ埋め）
pub(crate) fn hkdf_extract(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    if salt.is_empty() {
        hmac_sha256(&[0u8; 32], ikm)
    } else {
        hmac_sha256(salt, ikm)
    }
}

// 💡 HKDF-Expand（RFC 5869）
pub(crate) fn hkdf_expand(
    prk: &[u8],
    info: &[u8],
    len: usize,
) -> CryptoResult<Vec<u8>> {
    if len > 255 * 32 {
        return Err("HKDFの出力長が大きすぎます。".to_string());
    }
    let mut out = Vec::with_capacity(len);
    let mut block: Vec<u8> = Vec::new();
    let mut counter = 1u8;
    while out.len() < len {
        let mut input = block.clone();
        input.extend_from_slice(info);
        input.push(counter);
        block = hmac_sha256(prk, &input).to_vec();
        out.extend_from_slice(&block);
        counter = counter.wrapping_add(1);
    }
    out.truncate(len);
    Ok(out)
}

// 💡 AES-128-GCM暗号化（タグ16バイト付きで返す）
pub(crate) fn aes128_gcm_seal(
    key: &[u8],
    nonce: &[u8],
    aad: &[u8],
    plaintext: &[u8],
) -> CryptoResult<Vec<u8>> {
    if key.len() != 16 || nonce.len() != 12 {
        return Err("AES-128-GCMの鍵またはnonceの長さが不正です。"
            .to_string());
    }
    let unbound = UnboundKey::new(&AES_128_GCM, key)
        .map_err(|_| "AES-128-GCMの鍵が不正です。".to_string())?;
    let key = LessSafeKey::new(unbound);
    let mut nonce_bytes = [0u8; 12];
    nonce_bytes.copy_from_slice(nonce);
    let mut buf = plaintext.to_vec();
    key.seal_in_place_append_tag(
        Nonce::assume_unique_for_key(nonce_bytes),
        Aad::from(aad),
        &mut buf,
    )
    .map_err(|_| "AES-128-GCMで暗号化できませんでした。".to_string())?;
    Ok(buf)
}

// 💡 AES-128-GCM復号（タグ16バイト付き入力）
pub(crate) fn aes128_gcm_open(
    key: &[u8],
    nonce: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
) -> CryptoResult<Vec<u8>> {
    if key.len() != 16 || nonce.len() != 12 {
        return Err("AES-128-GCMの鍵またはnonceの長さが不正です。"
            .to_string());
    }
    if ciphertext.len() < 16 {
        return Err("AES-128-GCMの暗号文が短すぎます。".to_string());
    }
    let unbound = UnboundKey::new(&AES_128_GCM, key)
        .map_err(|_| "AES-128-GCMの鍵が不正です。".to_string())?;
    let key = LessSafeKey::new(unbound);
    let mut nonce_bytes = [0u8; 12];
    nonce_bytes.copy_from_slice(nonce);
    let mut buf = ciphertext.to_vec();
    let plain = key
        .open_in_place(
            Nonce::assume_unique_for_key(nonce_bytes),
            Aad::from(aad),
            &mut buf,
        )
        .map_err(|_| {
            "AES-128-GCMの復号に失敗しました（改ざんまたは鍵違い）。"
                .to_string()
        })?;
    Ok(plain.to_vec())
}

// 📌 256ビット整数（リトルエンディアン4リム）
// 💡 P-256の体・スカラー演算用。法は引数で渡す
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct U256(pub(crate) [u64; 4]);

impl U256 {
    // 💡 ゼロ
    pub(crate) const ZERO: U256 = U256([0, 0, 0, 0]);
    // 💡 1
    pub(crate) const ONE: U256 = U256([1, 0, 0, 0]);

    // 💡 ビッグエンディアン32バイトから
    pub(crate) fn from_be(bytes: &[u8]) -> Option<U256> {
        if bytes.len() != 32 {
            return None;
        }
        let mut limbs = [0u64; 4];
        for i in 0..4 {
            let mut limb = [0u8; 8];
            limb.copy_from_slice(&bytes[(3 - i) * 8..(3 - i) * 8 + 8]);
            limbs[i] = u64::from_be_bytes(limb);
        }
        Some(U256(limbs))
    }

    // 💡 ビッグエンディアン32バイトへ
    pub(crate) fn to_be(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for i in 0..4 {
            out[(3 - i) * 8..(3 - i) * 8 + 8]
                .copy_from_slice(&self.0[i].to_be_bytes());
        }
        out
    }

    // 💡 ゼロかどうか
    pub(crate) fn is_zero(&self) -> bool {
        self.0 == [0, 0, 0, 0]
    }

    // 💡 偶数かどうか
    pub(crate) fn is_even(&self) -> bool {
        self.0[0] & 1 == 0
    }

    // 💡 大小比較（self >= other）
    pub(crate) fn ge(&self, other: &U256) -> bool {
        for i in (0..4).rev() {
            if self.0[i] != other.0[i] {
                return self.0[i] > other.0[i];
            }
        }
        true
    }

    // 💡 ビット参照
    pub(crate) fn bit(&self, index: usize) -> bool {
        (self.0[index / 64] >> (index % 64)) & 1 == 1
    }

    // 💡 加算（桁あふれは捨てる）
    fn add_raw(&self, other: &U256) -> (U256, bool) {
        let mut limbs = [0u64; 4];
        let mut carry = 0u128;
        for i in 0..4 {
            let sum =
                self.0[i] as u128 + other.0[i] as u128 + carry;
            limbs[i] = sum as u64;
            carry = sum >> 64;
        }
        (U256(limbs), carry != 0)
    }

    // 💡 減算（self >= other 前提）
    fn sub_raw(&self, other: &U256) -> U256 {
        let mut limbs = [0u64; 4];
        let mut borrow = 0i128;
        for i in 0..4 {
            let diff =
                self.0[i] as i128 - other.0[i] as i128 - borrow;
            if diff < 0 {
                limbs[i] = (diff + (1i128 << 64)) as u64;
                borrow = 1;
            } else {
                limbs[i] = diff as u64;
                borrow = 0;
            }
        }
        U256(limbs)
    }

    // 💡 法つき加算
    pub(crate) fn add_mod(&self, other: &U256, modulus: &U256) -> U256 {
        let (sum, carry) = self.add_raw(other);
        if carry || sum.ge(modulus) {
            // 💡 桁あふれ分は 2^256 - modulus を足して戻す
            if carry {
                let adjust = U256::ZERO.sub_raw(modulus);
                sum.add_raw(&adjust).0
            } else {
                sum.sub_raw(modulus)
            }
        } else {
            sum
        }
    }

    // 💡 法つき減算
    pub(crate) fn sub_mod(&self, other: &U256, modulus: &U256) -> U256 {
        if self.ge(other) {
            self.sub_raw(other)
        } else {
            self.add_raw(modulus).0.sub_raw(other)
        }
    }

    // 💡 法つき乗算（P-256の法はMontgomery還元、それ以外は素朴な剰余）
    pub(crate) fn mul_mod(&self, other: &U256, modulus: &U256) -> U256 {
        let product = self.mul_wide(other);
        if *modulus == P256_P {
            let reduced = montgomery_reduce(&product, modulus, &P256_MPRIME);
            let product = reduced.mul_wide(&P256_R2);
            return montgomery_reduce(&product, modulus, &P256_MPRIME);
        }
        if *modulus == P256_N {
            let reduced =
                montgomery_reduce(&product, modulus, &P256_N_MPRIME);
            let product = reduced.mul_wide(&P256_N_R2);
            return montgomery_reduce(
                &product,
                modulus,
                &P256_N_MPRIME,
            );
        }
        // 💡 上位から1ビットずつ余りを更新する
        let mut rem = U256::ZERO;
        for bit in (0..512).rev() {
            let mut carry = (product[bit / 64] >> (bit % 64)) & 1;
            for limb in rem.0.iter_mut() {
                let next_carry = *limb >> 63;
                *limb = (*limb << 1) | carry;
                carry = next_carry;
            }
            if carry != 0 || rem.ge(modulus) {
                rem = rem.sub_raw(modulus);
            }
        }
        rem
    }

    // 💡 512ビット積
    fn mul_wide(&self, other: &U256) -> [u64; 8] {
        let mut product = [0u64; 8];
        for i in 0..4 {
            let mut carry = 0u128;
            for j in 0..4 {
                let acc = product[i + j] as u128
                    + self.0[i] as u128 * other.0[j] as u128
                    + carry;
                product[i + j] = acc as u64;
                carry = acc >> 64;
            }
            product[i + 4] = carry as u64;
        }
        product
    }

    // 💡 法つき累乗（指数は256ビット）
    pub(crate) fn pow_mod(&self, exponent: &U256, modulus: &U256) -> U256 {
        let mut result = U256::ONE;
        let mut base = *self;
        for i in 0..256 {
            if exponent.bit(i) {
                result = result.mul_mod(&base, modulus);
            }
            base = base.mul_mod(&base, modulus);
        }
        result
    }

    // 💡 法つき逆元（法が素数の前提でフェルマーの小定理）
    pub(crate) fn inv_mod(&self, modulus: &U256) -> U256 {
        let exponent = modulus.sub_raw(&U256([2, 0, 0, 0]));
        self.pow_mod(&exponent, modulus)
    }
}

// 💡 Montgomery還元（512ビット値へ R^-1 を掛けて法で割る）
fn montgomery_reduce(
    product: &[u64; 8],
    modulus: &U256,
    mprime: &U256,
) -> U256 {
    // 💡 m = ((product mod R) * mprime) mod R
    let mut m = [0u64; 4];
    for i in 0..4 {
        let mut carry = 0u128;
        for j in 0..(4 - i) {
            let acc = m[i + j] as u128
                + product[i] as u128 * mprime.0[j] as u128
                + carry;
            m[i + j] = acc as u64;
            carry = acc >> 64;
        }
    }
    // 💡 sum = product + m * modulus（下位256ビットはゼロになる）
    let mut sum = [0u64; 9];
    sum[..8].copy_from_slice(product);
    for i in 0..4 {
        let mut carry = 0u128;
        for j in 0..4 {
            let acc = sum[i + j] as u128
                + m[i] as u128 * modulus.0[j] as u128
                + carry;
            sum[i + j] = acc as u64;
            carry = acc >> 64;
        }
        let mut index = i + 4;
        while carry != 0 {
            let acc = sum[index] as u128 + carry;
            sum[index] = acc as u64;
            carry = acc >> 64;
            index += 1;
        }
    }
    let mut result = U256([sum[4], sum[5], sum[6], sum[7]]);
    if sum[8] != 0 || result.ge(modulus) {
        result = result.sub_raw(modulus);
    }
    result
}

// 📌 P-256パラメータ
// 💡 p = 2^256 - 2^224 + 2^192 + 2^96 - 1
pub(crate) const P256_P: U256 = U256([
    0xffffffffffffffff,
    0x00000000ffffffff,
    0x0000000000000000,
    0xffffffff00000001,
]);
// 💡 位数 n
pub(crate) const P256_N: U256 = U256([
    0xf3b9cac2fc632551,
    0xbce6faada7179e84,
    0xffffffffffffffff,
    0xffffffff00000000,
]);
// 💡 Montgomery還元用 R^2 mod p（R = 2^256）
const P256_R2: U256 = U256([
    0x0000000000000003,
    0xfffffffbffffffff,
    0xfffffffffffffffe,
    0x00000004fffffffd,
]);
// 💡 Montgomery還元用 R^2 と -法^-1 mod R
const P256_N_R2: U256 = U256([
    0x83244c95be79eea2,
    0x4699799c49bd6fa6,
    0x2845b2392b6bec59,
    0x66e12d94f3d95620,
]);
const P256_MPRIME: U256 = U256([
    0x0000000000000001,
    0x0000000100000000,
    0x0000000000000000,
    0xffffffff00000002,
]);
const P256_N_MPRIME: U256 = U256([
    0xccd1c8aaee00bc4f,
    0x48c944087d74d2e4,
    0x50fe77ecc588c6f6,
    0x60d06633a9d6281c,
]);
// 💡 曲線係数 b
const P256_B: U256 = U256([
    0x3bce3c3e27d2604b,
    0x651d06b0cc53b0f6,
    0xb3ebbd55769886bc,
    0x5ac635d8aa3a93e7,
]);
// 💡 生成点 Gx・Gy
const P256_GX: U256 = U256([
    0xf4a13945d898c296,
    0x77037d812deb33a0,
    0xf8bce6e563a440f2,
    0x6b17d1f2e12c4247,
]);
const P256_GY: U256 = U256([
    0xcbb6406837bf51f5,
    0x2bce33576b315ece,
    0x8ee7eb4a7c0f9e16,
    0x4fe342e2fe1a7f9b,
]);

// 📌 ヤコビ座標の点（無限遠点は z = 0）
#[derive(Clone, Copy)]
struct JacPoint {
    x: U256,
    y: U256,
    z: U256,
}

impl JacPoint {
    // 💡 無限遠点
    fn infinity() -> JacPoint {
        JacPoint {
            x: U256::ONE,
            y: U256::ONE,
            z: U256::ZERO,
        }
    }

    // 💡 アフィン座標から
    fn from_affine(x: U256, y: U256) -> JacPoint {
        JacPoint {
            x,
            y,
            z: U256::ONE,
        }
    }

    // 💡 アフィン座標へ（無限遠点は None）
    fn to_affine(&self) -> Option<(U256, U256)> {
        if self.z.is_zero() {
            return None;
        }
        let z_inv = self.z.inv_mod(&P256_P);
        let z_inv2 = z_inv.mul_mod(&z_inv, &P256_P);
        let z_inv3 = z_inv2.mul_mod(&z_inv, &P256_P);
        Some((
            self.x.mul_mod(&z_inv2, &P256_P),
            self.y.mul_mod(&z_inv3, &P256_P),
        ))
    }

    // 💡 2倍算（a = -3 の公式）
    fn double(&self) -> JacPoint {
        if self.z.is_zero() || self.y.is_zero() {
            return JacPoint::infinity();
        }
        let p = &P256_P;
        let y2 = self.y.mul_mod(&self.y, p);
        let s = self
            .x
            .mul_mod(&y2, p)
            .mul_mod(&U256([4, 0, 0, 0]), p);
        let z2 = self.z.mul_mod(&self.z, p);
        let m = self
            .x
            .sub_mod(&z2, p)
            .mul_mod(&self.x.add_mod(&z2, p), p)
            .mul_mod(&U256([3, 0, 0, 0]), p);
        let x3 = m.mul_mod(&m, p).sub_mod(
            &s.mul_mod(&U256([2, 0, 0, 0]), p),
            p,
        );
        let y4 = y2.mul_mod(&y2, p);
        let y3 = m.mul_mod(&s.sub_mod(&x3, p), p).sub_mod(
            &y4.mul_mod(&U256([8, 0, 0, 0]), p),
            p,
        );
        let z3 = self
            .y
            .mul_mod(&self.z, p)
            .mul_mod(&U256([2, 0, 0, 0]), p);
        JacPoint {
            x: x3,
            y: y3,
            z: z3,
        }
    }

    // 💡 加算
    fn add(&self, other: &JacPoint) -> JacPoint {
        if self.z.is_zero() {
            return *other;
        }
        if other.z.is_zero() {
            return *self;
        }
        let p = &P256_P;
        let z1z1 = self.z.mul_mod(&self.z, p);
        let z2z2 = other.z.mul_mod(&other.z, p);
        let u1 = self.x.mul_mod(&z2z2, p);
        let u2 = other.x.mul_mod(&z1z1, p);
        let s1 = self
            .y
            .mul_mod(&other.z, p)
            .mul_mod(&z2z2, p);
        let s2 = other
            .y
            .mul_mod(&self.z, p)
            .mul_mod(&z1z1, p);
        if u1 == u2 {
            if s1 != s2 {
                return JacPoint::infinity();
            }
            return self.double();
        }
        let h = u2.sub_mod(&u1, p);
        let two_h = h.mul_mod(&U256([2, 0, 0, 0]), p);
        let i = two_h.mul_mod(&two_h, p);
        let j = h.mul_mod(&i, p);
        let r = s2
            .sub_mod(&s1, p)
            .mul_mod(&U256([2, 0, 0, 0]), p);
        let v = u1.mul_mod(&i, p);
        let x3 = r
            .mul_mod(&r, p)
            .sub_mod(&j, p)
            .sub_mod(&v.mul_mod(&U256([2, 0, 0, 0]), p), p);
        let y3 = r.mul_mod(&v.sub_mod(&x3, p), p).sub_mod(
            &s1.mul_mod(&j, p).mul_mod(&U256([2, 0, 0, 0]), p),
            p,
        );
        let z_sum = self.z.add_mod(&other.z, p);
        let z3 = z_sum
            .mul_mod(&z_sum, p)
            .sub_mod(&z1z1, p)
            .sub_mod(&z2z2, p)
            .mul_mod(&h, p);
        JacPoint {
            x: x3,
            y: y3,
            z: z3,
        }
    }

    // 💡 スカラー倍（定数時間ではない。使い捨て鍵前提）
    fn scalar_mul(&self, scalar: &U256) -> JacPoint {
        let mut result = JacPoint::infinity();
        for i in (0..256).rev() {
            result = result.double();
            if scalar.bit(i) {
                result = result.add(self);
            }
        }
        result
    }
}

// 💡 公開鍵（非圧縮点 0x04 || X || Y）の検証と分解
fn parse_public_key(bytes: &[u8]) -> CryptoResult<(U256, U256)> {
    if bytes.len() != 65 || bytes[0] != 0x04 {
        return Err(
            "P-256公開鍵は非圧縮点65バイトにしてください。"
                .to_string(),
        );
    }
    let x = U256::from_be(&bytes[1..33]).unwrap();
    let y = U256::from_be(&bytes[33..65]).unwrap();
    if x.ge(&P256_P) || y.ge(&P256_P) {
        return Err("P-256公開鍵の座標が範囲外です。".to_string());
    }
    // 💡 y^2 = x^3 - 3x + b の確認
    let left = y.mul_mod(&y, &P256_P);
    let right = x
        .mul_mod(&x, &P256_P)
        .mul_mod(&x, &P256_P)
        .sub_mod(
            &x.mul_mod(&U256([3, 0, 0, 0]), &P256_P),
            &P256_P,
        )
        .add_mod(&P256_B, &P256_P);
    if left != right {
        return Err("P-256公開鍵が曲線上にありません。".to_string());
    }
    Ok((x, y))
}

// 💡 公開鍵の形式だけ検証する
pub(crate) fn p256_validate_public_key(bytes: &[u8]) -> CryptoResult<()> {
    parse_public_key(bytes).map(|_| ())
}

// 💡 秘密スカラーの検証（1 <= d < n）
fn parse_scalar(bytes: &[u8]) -> CryptoResult<U256> {
    let scalar = U256::from_be(bytes).ok_or_else(|| {
        "P-256秘密鍵は32バイトにしてください。".to_string()
    })?;
    if scalar.is_zero() || scalar.ge(&P256_N) {
        return Err("P-256秘密鍵が範囲外です。".to_string());
    }
    Ok(scalar)
}

// 💡 秘密鍵から公開鍵（非圧縮点65バイト）
pub(crate) fn p256_public_key(secret: &[u8]) -> CryptoResult<Vec<u8>> {
    let scalar = parse_scalar(secret)?;
    let point = JacPoint::from_affine(P256_GX, P256_GY)
        .scalar_mul(&scalar)
        .to_affine()
        .ok_or_else(|| "P-256公開鍵を計算できませんでした。".to_string())?;
    let mut out = vec![0x04u8];
    out.extend_from_slice(&point.0.to_be());
    out.extend_from_slice(&point.1.to_be());
    Ok(out)
}

// 💡 ECDH（共有点のx座標32バイト）
pub(crate) fn p256_ecdh(
    secret: &[u8],
    peer_public: &[u8],
) -> CryptoResult<[u8; 32]> {
    let scalar = parse_scalar(secret)?;
    let (x, y) = parse_public_key(peer_public)?;
    let point = JacPoint::from_affine(x, y)
        .scalar_mul(&scalar)
        .to_affine()
        .ok_or_else(|| "ECDHの共有点が無限遠点になりました。".to_string())?;
    Ok(point.0.to_be())
}

// 💡 乱数スカラー生成（棄却サンプリング）
pub(crate) fn p256_random_secret() -> CryptoResult<Vec<u8>> {
    loop {
        let candidate = random_bytes(32)?;
        if parse_scalar(&candidate).is_ok() {
            return Ok(candidate);
        }
    }
}

// 💡 ECDSA署名（SHA-256、DER形式、low-s正規化）
pub(crate) fn p256_sign(
    secret: &[u8],
    message: &[u8],
) -> CryptoResult<Vec<u8>> {
    let scalar = parse_scalar(secret)?;
    let hash = sha256(message);
    let z = U256::from_be(&hash).unwrap();
    let z = if z.ge(&P256_N) {
        z.sub_raw(&P256_N)
    } else {
        z
    };
    loop {
        let k_bytes = p256_random_secret()?;
        let k = parse_scalar(&k_bytes)?;
        let point = JacPoint::from_affine(P256_GX, P256_GY)
            .scalar_mul(&k)
            .to_affine()
            .ok_or_else(|| "ECDSA署名に失敗しました。".to_string())?;
        let r = if point.0.ge(&P256_N) {
            point.0.sub_raw(&P256_N)
        } else {
            point.0
        };
        if r.is_zero() {
            continue;
        }
        let s = k.inv_mod(&P256_N).mul_mod(
            &z.add_mod(&r.mul_mod(&scalar, &P256_N), &P256_N),
            &P256_N,
        );
        if s.is_zero() {
            continue;
        }
        // 💡 low-sへ正規化する
        let half = P256_N.sub_raw(&U256::ONE);
        let half = U256([
            (half.0[0] >> 1) | (half.0[1] << 63),
            (half.0[1] >> 1) | (half.0[2] << 63),
            (half.0[2] >> 1) | (half.0[3] << 63),
            half.0[3] >> 1,
        ]);
        let s = if s.ge(&half) {
            P256_N.sub_raw(&s)
        } else {
            s
        };
        return Ok(der_encode_signature(&r, &s));
    }
}

// 💡 DER整数の符号化
fn der_integer(value: &U256) -> Vec<u8> {
    let bytes = value.to_be();
    let mut start = 0;
    while start < 31 && bytes[start] == 0 {
        start += 1;
    }
    let mut body = Vec::new();
    if bytes[start] & 0x80 != 0 {
        body.push(0);
    }
    body.extend_from_slice(&bytes[start..]);
    let mut out = vec![0x02, body.len() as u8];
    out.extend_from_slice(&body);
    out
}

// 💡 ECDSA署名のDER符号化
fn der_encode_signature(r: &U256, s: &U256) -> Vec<u8> {
    let mut body = der_integer(r);
    body.extend_from_slice(&der_integer(s));
    let mut out = vec![0x30, body.len() as u8];
    out.extend_from_slice(&body);
    out
}

// 💡 DER整数の復号（位置を進める）
fn der_read_integer(
    bytes: &[u8],
    pos: &mut usize,
) -> CryptoResult<U256> {
    if *pos + 2 > bytes.len() || bytes[*pos] != 0x02 {
        return Err("ECDSA署名のDER形式が不正です。".to_string());
    }
    let len = bytes[*pos + 1] as usize;
    *pos += 2;
    if len == 0 || len > 33 || *pos + len > bytes.len() {
        return Err("ECDSA署名のDER形式が不正です。".to_string());
    }
    let mut body = &bytes[*pos..*pos + len];
    *pos += len;
    if body.len() == 33 {
        if body[0] != 0 {
            return Err("ECDSA署名のDER形式が不正です。".to_string());
        }
        // 💡 先頭ゼロ付き33バイトでは次バイトの最上位ビットを許す
        body = &body[1..];
    } else if body[0] & 0x80 != 0 {
        return Err("ECDSA署名のDER形式が不正です。".to_string());
    }
    let mut padded = [0u8; 32];
    padded[32 - body.len()..].copy_from_slice(body);
    Ok(U256::from_be(&padded).unwrap())
}

// 💡 ECDSA検証（SHA-256、DER形式）
pub(crate) fn p256_verify(
    public: &[u8],
    message: &[u8],
    signature: &[u8],
) -> CryptoResult<()> {
    let (qx, qy) = parse_public_key(public)?;
    if signature.len() < 2
        || signature[0] != 0x30
        || signature[1] as usize != signature.len() - 2
    {
        return Err("ECDSA署名のDER形式が不正です。".to_string());
    }
    let mut pos = 2usize;
    let r = der_read_integer(signature, &mut pos)?;
    let s = der_read_integer(signature, &mut pos)?;
    if pos != signature.len()
        || r.is_zero()
        || r.ge(&P256_N)
        || s.is_zero()
        || s.ge(&P256_N)
    {
        return Err("ECDSA署名の値が範囲外です。".to_string());
    }
    let hash = sha256(message);
    let z = U256::from_be(&hash).unwrap();
    let z = if z.ge(&P256_N) {
        z.sub_raw(&P256_N)
    } else {
        z
    };
    let w = s.inv_mod(&P256_N);
    let u1 = z.mul_mod(&w, &P256_N);
    let u2 = r.mul_mod(&w, &P256_N);
    let point = JacPoint::from_affine(P256_GX, P256_GY)
        .scalar_mul(&u1)
        .add(
            &JacPoint::from_affine(qx, qy).scalar_mul(&u2),
        )
        .to_affine()
        .ok_or_else(|| "ECDSA署名の検証に失敗しました。".to_string())?;
    let v = if point.0.ge(&P256_N) {
        point.0.sub_raw(&P256_N)
    } else {
        point.0
    };
    if v != r {
        return Err("ECDSA署名の検証に失敗しました。".to_string());
    }
    Ok(())
}

// 📌 HPKE（RFC 9180、DHKEM(P-256,HKDF-SHA256)・HKDF-SHA256・
// 📌 AES-128-GCM、baseモードのみ）
// 💡 KEM suite_id
fn kem_suite_id() -> [u8; 5] {
    [b'K', b'E', b'M', 0x00, 0x10]
}

// 💡 HPKE suite_id
fn hpke_suite_id() -> [u8; 10] {
    [
        b'H', b'P', b'K', b'E', 0x00, 0x10, 0x00, 0x01, 0x00, 0x01,
    ]
}

// 💡 LabeledExtract（RFC 9180 §4）
fn labeled_extract(
    suite_id: &[u8],
    salt: &[u8],
    label: &[u8],
    ikm: &[u8],
) -> [u8; 32] {
    let mut labeled_ikm = b"HPKE-v1".to_vec();
    labeled_ikm.extend_from_slice(suite_id);
    labeled_ikm.extend_from_slice(label);
    labeled_ikm.extend_from_slice(ikm);
    hkdf_extract(salt, &labeled_ikm)
}

// 💡 LabeledExpand（RFC 9180 §4）
fn labeled_expand(
    suite_id: &[u8],
    prk: &[u8],
    label: &[u8],
    info: &[u8],
    len: usize,
) -> CryptoResult<Vec<u8>> {
    let mut labeled_info = (len as u16).to_be_bytes().to_vec();
    labeled_info.extend_from_slice(b"HPKE-v1");
    labeled_info.extend_from_slice(suite_id);
    labeled_info.extend_from_slice(label);
    labeled_info.extend_from_slice(info);
    hkdf_expand(prk, &labeled_info, len)
}

// 💡 DeriveKeyPair（RFC 9180 §7.1.3、棄却サンプリング）
pub(crate) fn hpke_derive_key_pair(
    ikm: &[u8],
) -> CryptoResult<(Vec<u8>, Vec<u8>)> {
    let dkp_prk =
        labeled_extract(&kem_suite_id(), &[], b"dkp_prk", ikm);
    for counter in 0..=255u8 {
        let candidate = labeled_expand(
            &kem_suite_id(),
            &dkp_prk,
            b"candidate",
            &[counter],
            32,
        )?;
        if parse_scalar(&candidate).is_ok() {
            let public = p256_public_key(&candidate)?;
            return Ok((candidate, public));
        }
    }
    Err("HPKE鍵ペアを導出できませんでした。".to_string())
}

// 💡 ランダムなHPKE鍵ペア
pub(crate) fn hpke_generate_key_pair(
) -> CryptoResult<(Vec<u8>, Vec<u8>)> {
    hpke_derive_key_pair(&random_bytes(32)?)
}

// 💡 ExtractAndExpand（RFC 9180 §4.1）
fn kem_extract_and_expand(
    dh: &[u8],
    kem_context: &[u8],
) -> CryptoResult<Vec<u8>> {
    let eae_prk =
        labeled_extract(&kem_suite_id(), &[], b"eae_prk", dh);
    labeled_expand(
        &kem_suite_id(),
        &eae_prk,
        b"shared_secret",
        kem_context,
        32,
    )
}

// 💡 Encap（決定的版はテスト用にikmを渡せる）
pub(crate) fn hpke_encap_with_ikm(
    recipient_public: &[u8],
    ikm: &[u8],
) -> CryptoResult<(Vec<u8>, Vec<u8>)> {
    p256_validate_public_key(recipient_public)?;
    let (ephemeral_secret, enc) = hpke_derive_key_pair(ikm)?;
    let dh = p256_ecdh(&ephemeral_secret, recipient_public)?;
    let mut kem_context = enc.clone();
    kem_context.extend_from_slice(recipient_public);
    let shared = kem_extract_and_expand(&dh, &kem_context)?;
    Ok((shared, enc))
}

// 💡 Decap
pub(crate) fn hpke_decap(
    recipient_secret: &[u8],
    enc: &[u8],
) -> CryptoResult<Vec<u8>> {
    let recipient_public = p256_public_key(recipient_secret)?;
    let dh = p256_ecdh(recipient_secret, enc)?;
    let mut kem_context = enc.to_vec();
    kem_context.extend_from_slice(&recipient_public);
    kem_extract_and_expand(&dh, &kem_context)
}

// 💡 HPKE鍵スケジュール（baseモード、RFC 9180 §5.1）
fn hpke_key_schedule(
    shared_secret: &[u8],
    info: &[u8],
) -> CryptoResult<(Vec<u8>, Vec<u8>)> {
    let psk_id_hash = labeled_extract(
        &hpke_suite_id(),
        &[],
        b"psk_id_hash",
        &[],
    );
    let info_hash =
        labeled_extract(&hpke_suite_id(), &[], b"info_hash", info);
    let mut context = vec![0u8];
    context.extend_from_slice(&psk_id_hash);
    context.extend_from_slice(&info_hash);
    let secret = labeled_extract(
        &hpke_suite_id(),
        shared_secret,
        b"secret",
        &[],
    );
    let key =
        labeled_expand(&hpke_suite_id(), &secret, b"key", &context, 16)?;
    let nonce = labeled_expand(
        &hpke_suite_id(),
        &secret,
        b"base_nonce",
        &context,
        12,
    )?;
    Ok((key, nonce))
}

// 💡 SealBase（1回だけの暗号化）
pub(crate) fn hpke_seal_base(
    recipient_public: &[u8],
    info: &[u8],
    aad: &[u8],
    plaintext: &[u8],
) -> CryptoResult<(Vec<u8>, Vec<u8>)> {
    let (shared, enc) =
        hpke_encap_with_ikm(recipient_public, &random_bytes(32)?)?;
    let (key, nonce) = hpke_key_schedule(&shared, info)?;
    let ciphertext = aes128_gcm_seal(&key, &nonce, aad, plaintext)?;
    Ok((enc, ciphertext))
}

// 💡 OpenBase
pub(crate) fn hpke_open_base(
    recipient_secret: &[u8],
    enc: &[u8],
    info: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
) -> CryptoResult<Vec<u8>> {
    let shared = hpke_decap(recipient_secret, enc)?;
    let (key, nonce) = hpke_key_schedule(&shared, info)?;
    aes128_gcm_open(&key, &nonce, aad, ciphertext)
}

// 📌 MLS暗号プリミティブ（RFC 9420 §5.1・§8）
// 💡 MLS varint長ヘッダ付きバイト列（<V>）
pub(crate) fn mls_varint_len(len: usize) -> Vec<u8> {
    if len < 64 {
        vec![len as u8]
    } else if len < 16384 {
        ((len as u16) | 0x4000).to_be_bytes().to_vec()
    } else if len < 1 << 30 {
        ((len as u32) | 0x8000_0000).to_be_bytes().to_vec()
    } else {
        ((len as u64) | 0xc000_0000_0000_0000)
            .to_be_bytes()
            .to_vec()
    }
}

// 💡 <V>形式で書く
pub(crate) fn mls_write_vec(out: &mut Vec<u8>, data: &[u8]) {
    out.extend_from_slice(&mls_varint_len(data.len()));
    out.extend_from_slice(data);
}

// 💡 ExpandWithLabel（RFC 9420 §8）
pub(crate) fn expand_with_label(
    secret: &[u8],
    label: &str,
    context: &[u8],
    len: usize,
) -> CryptoResult<Vec<u8>> {
    let mut info = (len as u16).to_be_bytes().to_vec();
    mls_write_vec(&mut info, format!("MLS 1.0 {}", label).as_bytes());
    mls_write_vec(&mut info, context);
    hkdf_expand(secret, &info, len)
}

// 💡 DeriveSecret（RFC 9420 §8）
pub(crate) fn derive_secret(
    secret: &[u8],
    label: &str,
) -> CryptoResult<Vec<u8>> {
    expand_with_label(secret, label, &[], 32)
}

// 💡 DeriveTreeSecret（RFC 9420 §9.1、generationはuint32 BE）
pub(crate) fn derive_tree_secret(
    secret: &[u8],
    label: &str,
    generation: u32,
    len: usize,
) -> CryptoResult<Vec<u8>> {
    expand_with_label(secret, label, &generation.to_be_bytes(), len)
}

// 💡 RefHash（RFC 9420 §5.2）
pub(crate) fn ref_hash(label: &str, value: &[u8]) -> [u8; 32] {
    let mut input = Vec::new();
    mls_write_vec(&mut input, label.as_bytes());
    mls_write_vec(&mut input, value);
    sha256(&input)
}

// 💡 SignWithLabel（RFC 9420 §5.1.2）
pub(crate) fn sign_with_label(
    secret: &[u8],
    label: &str,
    content: &[u8],
) -> CryptoResult<Vec<u8>> {
    let mut sign_content = Vec::new();
    mls_write_vec(
        &mut sign_content,
        format!("MLS 1.0 {}", label).as_bytes(),
    );
    mls_write_vec(&mut sign_content, content);
    p256_sign(secret, &sign_content)
}

// 💡 VerifyWithLabel
pub(crate) fn verify_with_label(
    public: &[u8],
    label: &str,
    content: &[u8],
    signature: &[u8],
) -> CryptoResult<()> {
    let mut sign_content = Vec::new();
    mls_write_vec(
        &mut sign_content,
        format!("MLS 1.0 {}", label).as_bytes(),
    );
    mls_write_vec(&mut sign_content, content);
    p256_verify(public, &sign_content, signature)
}

// 💡 EncryptWithLabel（RFC 9420 §5.1.3）
pub(crate) fn encrypt_with_label(
    public: &[u8],
    label: &str,
    context: &[u8],
    plaintext: &[u8],
) -> CryptoResult<(Vec<u8>, Vec<u8>)> {
    let mut info = Vec::new();
    mls_write_vec(&mut info, format!("MLS 1.0 {}", label).as_bytes());
    mls_write_vec(&mut info, context);
    hpke_seal_base(public, &info, &[], plaintext)
}

// 💡 DecryptWithLabel
pub(crate) fn decrypt_with_label(
    secret: &[u8],
    label: &str,
    context: &[u8],
    kem_output: &[u8],
    ciphertext: &[u8],
) -> CryptoResult<Vec<u8>> {
    let mut info = Vec::new();
    mls_write_vec(&mut info, format!("MLS 1.0 {}", label).as_bytes());
    mls_write_vec(&mut info, context);
    hpke_open_base(secret, kem_output, &info, &[], ciphertext)
}

// 📌 テスト用hex変換
#[cfg(test)]
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

// 💡 テスト用hex復号
#[cfg(test)]
pub(crate) fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // 🧪 SHA-256・HMAC・HKDFの既知ベクタ
    #[test]
    fn hash_hmac_hkdf_vectors() {
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // 💡 RFC 4231 テストケース1
        assert_eq!(
            hex(&hmac_sha256(&[0x0b; 20], b"Hi There")),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
        // 💡 RFC 5869 テストケース1
        let prk = hkdf_extract(
            &unhex("000102030405060708090a0b0c"),
            &[0x0b; 22],
        );
        assert_eq!(
            hex(&prk),
            "077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5"
        );
        let okm = hkdf_expand(
            &prk,
            &unhex("f0f1f2f3f4f5f6f7f8f9"),
            42,
        )
        .unwrap();
        assert_eq!(
            hex(&okm),
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"
        );
    }

    // 🧪 AES-128-GCMのNISTベクタと改ざん検出
    #[test]
    fn aes_gcm_vector() {
        let ct = aes128_gcm_seal(
            &[0; 16],
            &[0; 12],
            &[],
            &[0; 16],
        )
        .unwrap();
        assert_eq!(
            hex(&ct),
            "0388dace60b6a392f328c2b971b2fe78ab6e47d42cec13bdf53a67b21257bddf"
        );
        assert_eq!(
            aes128_gcm_open(&[0; 16], &[0; 12], &[], &ct).unwrap(),
            vec![0u8; 16]
        );
        let mut tampered = ct.clone();
        tampered[0] ^= 1;
        assert!(aes128_gcm_open(&[0; 16], &[0; 12], &[], &tampered)
            .is_err());
    }

    // 🧪 P-256生成点・ECDH・ECDSA
    #[test]
    fn p256_basics() {
        // 💡 秘密鍵1の公開鍵は生成点そのもの
        let mut one = [0u8; 32];
        one[31] = 1;
        let public = p256_public_key(&one).unwrap();
        assert_eq!(
            hex(&public),
            concat!(
                "046b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0",
                "f4a13945d898c2964fe342e2fe1a7f9b8ee7eb4a7c0f9e16",
                "2bce33576b315ececbb6406837bf51f5"
            )
        );
        let alice = p256_random_secret().unwrap();
        let bob = p256_random_secret().unwrap();
        let alice_pub = p256_public_key(&alice).unwrap();
        let bob_pub = p256_public_key(&bob).unwrap();
        assert_eq!(
            p256_ecdh(&alice, &bob_pub).unwrap(),
            p256_ecdh(&bob, &alice_pub).unwrap()
        );
        let signature = p256_sign(&alice, b"hello").unwrap();
        p256_verify(&alice_pub, b"hello", &signature).unwrap();
        assert!(p256_verify(&alice_pub, b"hellx", &signature).is_err());
        assert!(p256_verify(&bob_pub, b"hello", &signature).is_err());
        // 💡 曲線外の点は拒否する
        let mut bad = alice_pub.clone();
        bad[64] ^= 1;
        assert!(p256_validate_public_key(&bad).is_err());
    }

    // 🧪 HPKE DeriveKeyPair棄却サンプリング（RFC 9180付録の
    // 🧪 派生ベクタ。ikmRからskRm・pkRmが決まる）
    #[test]
    fn hpke_derive_key_pair_vector() {
        let ikm = unhex(
            "68706b652d656467652d703235362d72656a656374696f6e00000001c6be4ce7",
        );
        let (secret, public) = hpke_derive_key_pair(&ikm).unwrap();
        assert_eq!(
            hex(&secret),
            "d9cbff7adaa1c604a2e4fcfb762c9e1c5ed7d2e33b15fcad4c6c3f23a9637325"
        );
        assert_eq!(
            hex(&public),
            concat!(
                "04d3bec6a691f47bbedd5caa1d51c7228f6afeeec5576495b",
                "855bbe6595e49643570be005fc177b3d80f6eeef280b1cf8",
                "a565d7ca28116dee2e875550ef3050ca8"
            )
        );
    }

    // 🧪 HPKE Decap（RFC 9180 A.3.1のenc・共有秘密）
    #[test]
    fn hpke_decap_vector() {
        let secret = unhex(
            "f3ce7fdae57e1a310d87f1ebbde6f328be0a99cdbcadf4d6589cf29de4b8ffd2",
        );
        let enc = unhex(concat!(
            "04a92719c6195d5085104f469a8b9814d5838ff72b60501e2c4466e5e67b32",
            "5ac98536d7b61a1af4b78e5b7f951c0900be863c403ce65c9bfcb9382657222d18c4"
        ));
        let shared = hpke_decap(&secret, &enc).unwrap();
        assert_eq!(
            hex(&shared),
            "c0d26aeab536609a572b07695d933b589dcf363ff9d93c93adea537aeabb8cb8"
        );
    }

    // 🧪 HPKE Seal/Open往復とラベル付き暗号化
    #[test]
    fn hpke_round_trip() {
        let (secret, public) = hpke_generate_key_pair().unwrap();
        let (enc, ct) =
            hpke_seal_base(&public, b"info", b"aad", b"secret data")
                .unwrap();
        assert_eq!(
            hpke_open_base(&secret, &enc, b"info", b"aad", &ct)
                .unwrap(),
            b"secret data"
        );
        assert!(hpke_open_base(&secret, &enc, b"info2", b"aad", &ct)
            .is_err());
        let (kem, ct) = encrypt_with_label(
            &public,
            "Welcome",
            b"context",
            b"group secrets",
        )
        .unwrap();
        assert_eq!(
            decrypt_with_label(
                &secret,
                "Welcome",
                b"context",
                &kem,
                &ct
            )
            .unwrap(),
            b"group secrets"
        );
    }
}
