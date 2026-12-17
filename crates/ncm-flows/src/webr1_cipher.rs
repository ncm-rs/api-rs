#![allow(dead_code)]

//! 易盾 Web SDK /v3/d body 加密（kb）的 Rust 移植
//! 常量与算法来自 watchman 2.7.5_602a5ad7

const RB: &str = "NiYht0P.fcLyE8RH2dZXj1GCMFpWqvlAQT/4sw7amebBk6nUxKIJr5zuOV+SogD9";
const PAD: char = '3';
const SALT: &str = "77c41e1486ec4773a35957f68abc7e33";

#[rustfmt::skip]
const YC: [u8; 256] = [
     67, 146, 225,  34,  71, 170,  80, 113, 189,  59, 252, 105, 126, 122, 135,  30,
     83,  51,   7, 128,  13, 185,  74,   9,   5, 130,  76, 166,  29,  95,  62, 226,
    227, 233, 131, 134,  86, 250, 231, 117, 222, 236,  19, 139,   2,  53, 237,  60,
    124,  43,  24,  41, 186, 147, 202, 169, 254, 242, 208, 199, 159, 132,  88,  15,
    234,  97,  18, 229, 107, 246,  40, 239, 156, 120,  11,  94, 140, 163, 110, 158,
    133,  72, 167, 221,  70,  54,  77,  16, 108,  46,  39, 210,  27, 213,  21, 196,
    103, 102, 255,  78,  66,  31,   6, 218, 141,  92, 235,  35, 119,  52,  85,  32,
    215, 175, 173, 136, 179,  79, 138,  47, 149, 109,  14, 100, 220, 162, 116,  63,
     12,  90,  58,  45, 104,  10, 251, 145, 232, 228, 212, 247,  33, 219, 150,  61,
     22, 174, 245, 201, 142, 148, 217, 230,  56, 144,  57, 187,  23,  99, 224,  98,
    143, 200,  49, 223, 243, 205, 183, 180, 112, 178, 111, 204, 190, 176,  81, 177,
    198,   4,   1, 188, 155, 121, 191, 209, 172, 153, 181,  38, 152,  37, 165,  73,
    151,  55,  69, 238,  28, 125, 160, 182, 216,  64, 123,  87, 203, 214,  65, 154,
     44, 101,   3, 248, 192,   8, 249,  17,  50, 137,  91, 164,  96, 161,   0, 106,
     26,  68, 168, 194,  84, 129, 127, 211, 240, 206, 195,  25, 118,  42, 115,  93,
     82, 157,  75,  20, 197, 253,  36, 193,  89, 244,  48, 207, 171, 184, 114, 241,
];

const BLOCK_SIZE: usize = 64;
type Block = [u8; BLOCK_SIZE];

const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut j = 0;
        while j < 8 {
            c = (c >> 1) ^ (0xEDB88320 & 0u32.wrapping_sub(c & 1));
            j += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

static CRC_TABLE: [u32; 256] = crc_table();

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &byte in data {
        c = (c >> 8) ^ CRC_TABLE[((c ^ byte as u32) & 0xFF) as usize];
    }
    c ^ 0xFFFF_FFFF
}

fn hex(bytes: &[u8]) -> String {
    const LUT: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(LUT[(byte >> 4) as usize] as char);
        out.push(LUT[(byte & 0x0F) as usize] as char);
    }
    out
}

fn repeat_block(input: &[u8]) -> Block {
    let mut out = [0u8; BLOCK_SIZE];
    if input.is_empty() {
        return out;
    }
    for (index, slot) in out.iter_mut().enumerate() {
        *slot = input[index % input.len()];
    }
    out
}

fn xor_block(dst: &mut Block, rhs: &Block) {
    for (left, right) in dst.iter_mut().zip(rhs) {
        *left ^= *right;
    }
}

// ad = Zc(91) -> $c(-127) -> Zb(108) -> Zb(-51), simplified
// element-wise: (x ^ (91 - q)) + q - 70.
fn ad_forward(block: &mut Block) {
    for (q, byte) in block.iter_mut().enumerate() {
        let q = q as u8;
        let mixed = *byte ^ 91u8.wrapping_sub(q);
        *byte = mixed.wrapping_add(q).wrapping_sub(70);
    }
}

fn ad_inverse(block: &mut Block) {
    for (q, byte) in block.iter_mut().enumerate() {
        let q = q as u8;
        let unshifted = byte.wrapping_sub(q).wrapping_add(70);
        *byte = unshifted ^ 91u8.wrapping_sub(q);
    }
}

fn sbox(block: &mut Block) {
    for byte in block {
        *byte = YC[*byte as usize];
    }
}

const fn invert_sbox(table: [u8; 256]) -> [u8; 256] {
    let mut inverse = [0u8; 256];
    let mut index = 0;
    while index < 256 {
        inverse[table[index] as usize] = index as u8;
        index += 1;
    }
    inverse
}

static YC_INV: [u8; 256] = invert_sbox(YC);

fn sbox_inverse(block: &mut Block) {
    for byte in block {
        *byte = YC_INV[*byte as usize];
    }
}

fn mix_with_e(block: &mut Block, key: &Block) {
    for (byte, key) in block.iter_mut().zip(key) {
        *byte = byte.wrapping_add(*key) ^ *key;
    }
}

fn unmix_with_e(block: &mut Block, key: &Block) {
    for (byte, key) in block.iter_mut().zip(key) {
        *byte = (*byte ^ *key).wrapping_sub(*key);
    }
}

fn aa(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = (bytes[i + 1] as char).to_digit(16).unwrap_or(0);
            let l = (bytes[i + 2] as char).to_digit(16).unwrap_or(0);
            out.push((h * 16 + l) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

fn sb(bytes: &[u8], alphabet: &[char]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        out.push(alphabet[((b0 >> 2) & 63) as usize]);
        out.push(alphabet[(((b0 << 4) & 48) | ((b1 >> 4) & 15)) as usize]);
        if chunk.len() > 1 {
            out.push(alphabet[(((b1 << 2) & 60) | ((b2 >> 6) & 3)) as usize]);
        } else {
            out.push(PAD);
        }
        if chunk.len() > 2 {
            out.push(alphabet[(b2 & 63) as usize]);
        } else {
            out.push(PAD);
        }
    }
    out
}

fn sb_decode(s: &str, alphabet: &[char]) -> Vec<u8> {
    let values: Vec<Option<u32>> = s
        .chars()
        .map(|c| alphabet.iter().position(|&a| a == c).map(|p| p as u32))
        .collect();
    let mut out = Vec::new();
    for group in values.chunks(4) {
        let v0 = group[0].unwrap_or(0);
        let v1 = group.get(1).copied().flatten().unwrap_or(0);
        let v2 = group.get(2).copied().flatten();
        let v3 = group.get(3).copied().flatten();
        out.push(((v0 << 2) | (v1 >> 4)) as u8);
        if let Some(v2) = v2 {
            out.push((((v1 & 15) << 4) | (v2 >> 2)) as u8);
            if let Some(v3) = v3 {
                out.push((((v2 & 3) << 6) | v3) as u8);
            }
        }
    }
    out
}

pub fn encrypt_body(payload: &[i8], rand4: [i8; 4]) -> String {
    let mut data = Vec::with_capacity(payload.len() + 8);
    data.extend(payload.iter().map(|&byte| byte as u8));
    let crc = crc32(&data);
    data.extend(hex(&crc.to_be_bytes()).bytes());

    let rand4 = rand4.map(|byte| byte as u8);
    let salt = aa(SALT);
    let mut c = repeat_block(&salt);
    xor_block(&mut c, &repeat_block(&rand4));
    let mut e = c;

    let p = data.len();
    let padding = if p % BLOCK_SIZE <= 60 {
        BLOCK_SIZE - p % BLOCK_SIZE - 4
    } else {
        2 * BLOCK_SIZE - p % BLOCK_SIZE - 4
    };
    data.resize(p + padding, 0);
    data.extend_from_slice(&(p as u32).to_be_bytes());

    let mut out = Vec::with_capacity(4 + data.len());
    out.extend_from_slice(&rand4);
    for block in data.as_chunks::<BLOCK_SIZE>().0 {
        let mut m = *block;
        ad_forward(&mut m);
        xor_block(&mut m, &c);
        mix_with_e(&mut m, &e);
        sbox(&mut m);
        sbox(&mut m);
        e = m;
        out.extend_from_slice(&e);
    }

    let alphabet: Vec<char> = RB.chars().collect();
    sb(&out, &alphabet)
}

pub fn decrypt_body(encoded: &str) -> Result<Vec<i8>, String> {
    let alphabet: Vec<char> = RB.chars().collect();
    let raw = sb_decode(encoded, &alphabet);
    if raw.len() < 68 || !(raw.len() - 4).is_multiple_of(BLOCK_SIZE) {
        return Err(format!("bad length {}", raw.len()));
    }
    let rand4: [u8; 4] = raw[..4].try_into().expect("4-byte rand");
    let salt = aa(SALT);
    let mut c = repeat_block(&salt);
    xor_block(&mut c, &repeat_block(&rand4));
    let mut e = c;
    let mut plain = Vec::with_capacity(raw.len() - 4);

    for block in raw[4..].as_chunks::<BLOCK_SIZE>().0 {
        let mut m = *block;
        sbox_inverse(&mut m);
        sbox_inverse(&mut m);
        unmix_with_e(&mut m, &e);
        xor_block(&mut m, &c);
        ad_inverse(&mut m);
        plain.extend_from_slice(&m);
        e = *block;
    }

    let p = plain.len();
    if p < 4 {
        return Err("short".into());
    }
    let len = u32::from_be_bytes([plain[p - 4], plain[p - 3], plain[p - 2], plain[p - 1]]) as usize;
    if len < 8 || len > p - 4 {
        return Err(format!("bad plain len {len} (max {})", p - 4));
    }
    plain.truncate(len);
    let data_len = len - 8;
    let crc_expected = hex(&crc32(&plain[..data_len]).to_be_bytes());
    let embedded = String::from_utf8_lossy(&plain[data_len..]).to_string();
    if embedded != crc_expected {
        return Err(format!("crc mismatch: {embedded} vs {crc_expected}"));
    }
    plain.truncate(data_len);
    Ok(plain.into_iter().map(|byte| byte as i8).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kb_vector() {
        const PAYLOAD: [i8; 280] = [
            0, 9, 0, 16, 89, 68, 48, 48, 48, 48, 48, 53, 53, 56, 57, 50, 57, 50, 53, 49, 0, 5, 0,
            4, 107, 27, -60, -89, 3, 36, 0, 8, 57, 52, 51, 52, 50, 99, 51, 100, 0, 6, 0, 1, 2, 0,
            0, 0, 3, 50, 48, 48, 3, 34, 0, 8, 50, 48, 51, 52, 51, 100, 101, 50, 0, 4, 0, 32, 53,
            56, 53, 48, 53, 55, 55, 99, 56, 54, 56, 53, 52, 99, 100, 53, 98, 102, 50, 53, 55, 51,
            51, 54, 101, 101, 52, 57, 51, 52, 48, 57, 0, 8, 0, 32, 107, 77, 102, 75, 90, 83, 69,
            117, 68, 87, 49, 65, 66, 85, 86, 66, 66, 65, 102, 99, 71, 68, 119, 119, 102, 116, 70,
            73, 118, 98, 97, 79, 0, 2, 0, 32, 98, 100, 53, 100, 50, 102, 57, 55, 51, 101, 102, 55,
            52, 99, 100, 50, 97, 54, 49, 51, 50, 53, 97, 52, 49, 50, 97, 101, 53, 52, 100, 57, 0,
            3, 0, 32, 105, 105, 48, 113, 71, 52, 111, 47, 47, 70, 116, 66, 82, 85, 82, 81, 65, 85,
            98, 100, 84, 87, 103, 107, 75, 115, 81, 77, 43, 101, 109, 114, 3, 32, 0, 8, 101, 49,
            51, 52, 56, 55, 101, 98, 0, 1, 0, 14, 50, 46, 55, 46, 53, 95, 54, 48, 50, 97, 53, 97,
            100, 55, 0, 7, 0, 32, 65, 105, 68, 83, 90, 122, 105, 73, 87, 114, 86, 66, 85, 86, 86,
            81, 69, 69, 98, 99, 68, 67, 107, 49, 97, 52, 86, 77, 114, 76, 102, 75, 2, -58, 0, 2, 0,
            12,
        ];
        const RAND: [i8; 4] = [2, 2, 3, 3];
        const OUT: &str = "NQfhNgmsWWa5TrLJWBtVFHfwcC9M9vhe8TnQyDMAybMWonffgruHyvJf6pnTWaTcn6mPO7Gr.fPPMphWwZNiNXZExJJYUfdtBLEy5fTQRHODb5JFrTSQm0lfo1Z8Sjfo67zqBjkZcBFhxinHVZhPVjV4yrwosy2UyDZ0HOplvCq71AZwusua8yGGrmMlDthPpiueQqcobrs7UgddeiUD.HjC/QNFdpM6SMrk6SXfdMslDNgvFd+T4pSEiBcCf1yslF99J2W50a6KIoRzX8xBzMB0Oj64JRybtLXSwaQfPxdE9JYz1aGcFVRy.zKydf746BrlFouELD0V.xkpbxoD5CxTZbZ6KiQExOS/hEE0/FB0gWQDw7gBzYrzZ/TjxQ/Xwy8SsqcEHf/N5R5x/o+lVDHpJmyFMnc4qEfdxB.N+AgEssrR";
        assert_eq!(encrypt_body(&PAYLOAD, RAND), OUT);
    }
}

#[cfg(test)]
mod roundtrip_tests {
    use super::*;

    #[test]
    fn body_roundtrip() {
        let payload: Vec<i8> = (0..300).map(|i| ((i * 37 + 11) % 256) as i8).collect();
        for rand in [[0i8, 0, 0, 0], [2, 2, 3, 3], [-1, 7, 99, -128]] {
            let enc = encrypt_body(&payload, rand);
            let dec = decrypt_body(&enc).expect("decrypt");
            assert_eq!(dec, payload);
        }
        let payload2: Vec<i8> = (0..13).map(|i| i as i8).collect();
        let enc = encrypt_body(&payload2, [1, 2, 3, 4]);
        assert_eq!(decrypt_body(&enc).unwrap(), payload2);
    }
}
