//! Check-token wire formats and the web `r=1` token generator.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicU16, Ordering};

use aes::cipher::{BlockEncrypt, KeyInit};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use md5::{Digest, Md5};
use rand::RngCore;
use rsa::pkcs1::DecodeRsaPublicKey;
use rsa::{Pkcs1v15Encrypt, RsaPublicKey};

use crate::error::Error;

fn random_bytes<const N: usize>(rng: &mut impl RngCore) -> [u8; N] {
    let mut bytes = [0u8; N];
    rng.fill_bytes(&mut bytes);
    bytes
}

const HEX: &[u8; 16] = b"0123456789abcdef";

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0F) as usize] as char);
    }
    out
}

/// Stable-per-client placeholder for presence-only check-token checks.
pub fn random_check_token() -> String {
    hex(&random_bytes::<32>(&mut rand::rngs::OsRng))
}

// ---------------------------------------------------------------------------
// web r=1 token, watchman 2.7.5
// ---------------------------------------------------------------------------

pub const SALT_NONCE: &str = "dAWsBhCqtOaNLLJ25hBzWbqWXwiK99Wd";
pub const XOR_KEY: [u8; 6] = [31, 125, 0xf4, 60, 32, 0x30];

#[inline(always)]
fn spread_u32(x: u32) -> u64 {
    let mut v = x as u64;
    v = (v | (v << 16)) & 0x0000_FFFF_0000_FFFF;
    v = (v | (v << 8)) & 0x00FF_00FF_00FF_00FF;
    v = (v | (v << 4)) & 0x0F0F_0F0F_0F0F_0F0F;
    v = (v | (v << 2)) & 0x3333_3333_3333_3333;
    (v | (v << 1)) & 0x5555_5555_5555_5555
}

#[inline(always)]
fn swap_u16(v: u64) -> u64 {
    ((v & 0x00FF_00FF_00FF_00FF) << 8) | ((v & 0xFF00_FF00_FF00_FF00) >> 8)
}

/// Interleave two little-endian byte lanes. Byte `k` contributes its high
/// nibble first and its low nibble second, matching the token wire format.
#[inline]
fn interleave(t: u64, u: u64) -> (u64, u64) {
    let lo = swap_u16((spread_u32(t as u32) << 1) | spread_u32(u as u32));
    let hi = swap_u16((spread_u32((t >> 32) as u32) << 1) | spread_u32((u >> 32) as u32));
    (lo, hi)
}

/// Build the 16-byte nonce payload shared by the web and Android generators.
///
/// The wire timestamp is big-endian and the UUID is used byte-for-byte.
pub fn nonce_payload(ts_ms: u64, uuid: [u8; 8]) -> [u8; 16] {
    let t = u64::from_le_bytes(ts_ms.to_be_bytes());
    let u = u64::from_le_bytes(uuid);
    let (lo, hi) = interleave(t, u);
    let mut payload = [0u8; 16];
    payload[..8].copy_from_slice(&lo.to_le_bytes());
    payload[8..].copy_from_slice(&hi.to_le_bytes());
    payload
}

#[cfg(test)]
fn interleave_reference(t: &[u8; 8], u: &[u8; 8]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for k in 0..8 {
        let (t, x) = (t[k], u[k]);
        out[2 * k] = (((t >> 4) & 1) << 1)
            | (((t >> 5) & 1) << 3)
            | (((t >> 6) & 1) << 5)
            | (((t >> 7) & 1) << 7)
            | ((x >> 4) & 1)
            | (((x >> 5) & 1) << 2)
            | (((x >> 6) & 1) << 4)
            | (((x >> 7) & 1) << 6);
        out[2 * k + 1] = ((t & 1) << 1)
            | (((t >> 1) & 1) << 3)
            | (((t >> 2) & 1) << 5)
            | (((t >> 3) & 1) << 7)
            | (x & 1)
            | (((x >> 1) & 1) << 2)
            | (((x >> 2) & 1) << 4)
            | (((x >> 3) & 1) << 6);
    }
    out
}

pub fn web_nonce(ts_ms: u64, uuid: [u8; 8]) -> String {
    let payload = nonce_payload(ts_ms, uuid);
    let mut h = Md5::new();
    h.update(hex(&payload).as_bytes());
    h.update(SALT_NONCE.as_bytes());
    let head = h.finalize();
    let mut buf = [0u8; 24];
    buf[..8].copy_from_slice(&head[..8]);
    buf[8..].copy_from_slice(&payload);
    B64.encode(buf)
}

pub fn encrypt_web_token(plain: &[u8]) -> String {
    obfuscated_hex(plain)
}

pub fn build_web_token_with(did: &str, ts_ms: u64, uuid: [u8; 8]) -> String {
    let b = web_nonce(ts_ms, uuid);
    let json = format!(r#"{{"r":1,"d":"{did}","b":"{b}"}}"#);
    encrypt_web_token(json.as_bytes())
}

pub fn build_web_token(did: &str) -> String {
    let ts = std::time::UNIX_EPOCH.elapsed().expect("clock").as_millis() as u64;
    let uuid = random_bytes::<8>(&mut rand::rngs::OsRng);
    build_web_token_with(did, ts, uuid)
}

// ---------------------------------------------------------------------------
// Android r=5 (v4) token, 9.6.22 / com.netease.mobsec.h.{p,q,t}
// ---------------------------------------------------------------------------

pub const ANDROID_R_VERSION: u8 = 5;
const ANDROID_SALT_NONCE: &str = "7pNRBg3m2HgFFIuxSjcxnlGvyRGAnrBY";
const ANDROID_SALT_SIGN: &str = "mvcgwOjB5yIpKyKGbqbmp7w3PBjknDGx";
const ANDROID_RSA_DER_B64: &str = "MIGJAoGBALS9WZIVxbYuTv0Z7PU4D3s8Fv6AXi/MbKiNOCeAX36pEMYImFp4AZI0Ix3WSdiabr8NbwmAtM9FVLt1my8c59vjB1Ct7KVia9AkkeEgcIA6fKx09aWAU6sgJTOl4W/fgv0uJmmZkqJd7pG4355K7XEgrbOu/C0l+Vb8AB91P/6zAgMBAAE=";

/// `t.a()`: `base64(md5(payload + salt)[0..8] + payload)`.
pub fn android_nonce(ts_ms: u64, uuid: [u8; 8]) -> String {
    let payload = nonce_payload(ts_ms, uuid);
    let mut h = Md5::new();
    h.update(payload);
    h.update(ANDROID_SALT_NONCE.as_bytes());
    let head = h.finalize();
    let mut buf = [0u8; 24];
    buf[..8].copy_from_slice(&head[..8]);
    buf[8..].copy_from_slice(&payload);
    B64.encode(buf)
}

/// `p.a(r,d,b)`: `base64(md5(r + d + b + salt))`.
pub fn android_sign(dt: &str, nonce: &str, r: u8) -> String {
    let mut h = Md5::new();
    h.update(format!("{r}{dt}{nonce}").as_bytes());
    h.update(ANDROID_SALT_SIGN.as_bytes());
    B64.encode(h.finalize())
}

fn obfuscated_hex(plain: &[u8]) -> String {
    let mut out = String::with_capacity(plain.len() * 2);
    for (index, byte) in plain.iter().enumerate() {
        let encrypted = (256u16 - ((XOR_KEY[index % XOR_KEY.len()] ^ byte) as u16)) as u8;
        out.push(HEX[(encrypted >> 4) as usize] as char);
        out.push(HEX[(encrypted & 0x0F) as usize] as char);
    }
    out
}

fn android_encrypt(plain: &[u8]) -> String {
    obfuscated_hex(plain)
}

fn android_decrypt(encoded: &str) -> String {
    let bytes: Vec<u8> = (0..encoded.len() / 2)
        .map(|i| u8::from_str_radix(&encoded[i * 2..i * 2 + 2], 16).unwrap())
        .collect();
    let out: Vec<u8> = bytes
        .iter()
        .enumerate()
        .map(|(i, b)| ((256u16 - *b as u16) as u8) ^ XOR_KEY[i % 6])
        .collect();
    String::from_utf8_lossy(&out).to_string()
}

pub fn build_android_token_with(
    dt: &str,
    ts_ms: u64,
    uuid: [u8; 8],
    with_signature: bool,
) -> String {
    let nonce = android_nonce(ts_ms, uuid);
    let mut json = format!(
        r#"{{"r":{},"d":"{}","b":"{}""#,
        ANDROID_R_VERSION, dt, nonce
    );
    if with_signature {
        json.push_str(&format!(
            r#","t":"{}""#,
            android_sign(dt, &nonce, ANDROID_R_VERSION)
        ));
    }
    json.push('}');
    android_encrypt(json.as_bytes())
}

pub fn build_android_token(dt: &str) -> String {
    let ts = std::time::UNIX_EPOCH.elapsed().expect("clock").as_millis() as u64;
    let uuid = random_bytes::<8>(&mut rand::rngs::OsRng);
    build_android_token_with(dt, ts, uuid, true)
}

/// Debug helper: inverse of the token obfuscation.
pub fn decrypt_android_token(encoded: &str) -> String {
    android_decrypt(encoded)
}

static ANDROID_SEQ: AtomicU16 = AtomicU16::new(0);

const ANDROID_REPORT: &str = r#"{
"0":"200","1":"A4.4.7.16","10":"","2":"","3":"","9":"YD00000558929251",
"A":1796568879,"ABS":"","B":36,
"BD":"missi-user 16 BP2A.250605.031.A3 OS3.0.308.0.WNNCNXM release-keys",
"BF":"Redmi/rothko/rothko:16/BP2A.250605.031.A3/OS3.0.308.0.WNNCNXM:user/release-keys",
"BP":"missi","C":"","D":"","F":0,"GSS":"","GVB":"","HW":"mt6989","I":"",
"M":24,"P":"","PB":"rothko","PD":"rothko","PN":"rothko","US":"adb","VD":"",
"a":"2407FRK8EC","b":"arm64-v8a","bl":100,"bn":"44","c":"","ch":"netease",
"cp":"Unknown","cs":1,"d":"","f":12004,"fd":"6","fm":"67160","g":"9.6.13",
"h":729065590,"h2":1428224919,"hf":"android.os.BinderProxy","icp":0,"in":"",
"inf":1,"ll":"zh","mf":"Xiaomi","mo":0,"mr":10610,"n":-1,"nt":-1,
"pn":"com.netease.cloudmusic","psek":"","q":1796568879,"r":0,"rm":0,
"sin":"None","t":5,"ta":"release-keys","td":"481","tm":"11447228","u":0,
"v":"16","vp":"10.1.10.1","wp":"","y":1796568879
}"#;

static ANDROID_REPORT_TEMPLATE: LazyLock<serde_json::Map<String, serde_json::Value>> =
    LazyLock::new(|| {
        serde_json::from_str(ANDROID_REPORT).expect("invalid embedded Android report")
    });

fn android_report() -> Result<serde_json::Map<String, serde_json::Value>, Error> {
    let mut report = ANDROID_REPORT_TEMPLATE.clone();
    let mut rng = rand::rngs::OsRng;
    let i = random_bytes::<8>(&mut rng);
    let device = random_bytes::<16>(&mut rng);
    let mut uuid = random_bytes::<16>(&mut rng);
    uuid[6] = (uuid[6] & 0x0f) | 0x40;
    uuid[8] = (uuid[8] & 0x3f) | 0x80;
    let seq = ANDROID_SEQ.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    let now = std::time::UNIX_EPOCH.elapsed().expect("clock").as_secs();

    report.extend([
        ("I".into(), serde_json::Value::String(hex(&i))),
        ("d".into(), serde_json::Value::String(hex(&device))),
        ("4".into(), serde_json::Value::String(hex(&uuid))),
        ("5".into(), serde_json::Value::String(now.to_string())),
        ("6".into(), serde_json::Value::String(seq.to_string())),
        ("7".into(), serde_json::Value::String(String::new())),
        ("8".into(), serde_json::Value::String(String::new())),
    ]);
    Ok(report)
}

fn aes128_ecb_pkcs7(key: &[u8; 16], plain: &[u8]) -> Result<Vec<u8>, Error> {
    let mut data = plain.to_vec();
    let pad = 16 - (data.len() % 16);
    data.extend(std::iter::repeat_n(pad as u8, pad));
    let cipher = aes::Aes128::new_from_slice(key)
        .map_err(|e| Error::Build(format!("android aes key: {e}")))?;
    for chunk in data.chunks_mut(16) {
        cipher.encrypt_block(aes::Block::from_mut_slice(chunk));
    }
    Ok(data)
}

/// Build the `d=...` form body for `POST https://ac.dun.163.com/v2/m/d`.
pub fn mint_android_body() -> Result<String, Error> {
    let report = android_report()?;
    let plain = serde_json::to_vec(&report).map_err(Error::Json)?;
    let key = random_bytes::<16>(&mut rand::rngs::OsRng);
    let rdata = aes128_ecb_pkcs7(&key, &plain)?;

    let der = B64
        .decode(ANDROID_RSA_DER_B64)
        .map_err(|e| Error::Build(format!("android rsa der: {e}")))?;
    let public = RsaPublicKey::from_pkcs1_der(&der)
        .map_err(|e| Error::Build(format!("android rsa key: {e}")))?;
    let rk = public
        .encrypt(&mut rand::thread_rng(), Pkcs1v15Encrypt, &key)
        .map_err(|e| Error::Build(format!("android rsa encrypt: {e}")))?;

    let payload = serde_json::json!({
        "rdata": B64.encode(rdata),
        "rk": B64.encode(rk),
    });
    Ok(format!(
        "d={}",
        crate::util::urlencode(&payload.to_string())
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_token_vector() {
        let uuid = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77];
        let did = "kWDtXK/cZYhAAEQFVQPZSS0kb8ABWtWq";
        assert_eq!(
            build_web_token_with(did, 1_700_000_000_000, uuid),
            "9ca17ae2e6ffcda170e2e6ee8cd650b88885d0e2529bb88fa2c85b868a9fb1d95991f0a583bb4b8289bcb8f42af0feaec3b92a9cb0bc8dd17eb1888784ea4b839f8ba3c14ba39aa6d8c23eb78c83d9ef4a978aee9e"
        );
    }

    #[test]
    fn interleave_matches_reference() {
        for t in 0u8..=u8::MAX {
            for u in 0u8..=u8::MAX {
                let t = [t; 8];
                let u = [u; 8];
                let (lo, hi) = interleave(u64::from_le_bytes(t), u64::from_le_bytes(u));
                let mut out = [0u8; 16];
                out[..8].copy_from_slice(&lo.to_le_bytes());
                out[8..].copy_from_slice(&hi.to_le_bytes());
                assert_eq!(out, interleave_reference(&t, &u));
            }
        }
    }

    #[test]
    fn random_placeholder_is_long_and_hex() {
        let token = random_check_token();
        assert_eq!(token.len(), 64);
        assert!(token.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }

    #[test]
    fn android_token_contains_dt() {
        let token = build_android_token("dt-token");
        let plain = decrypt_android_token(&token);
        assert!(plain.starts_with(r#"{"r":5,"d":"dt-token","b":""#));
        assert!(plain.contains(r#""t":""#));
    }

    #[test]
    fn android_token_roundtrip() {
        let uuid = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77];
        let token = build_android_token_with("dt-value", 1_700_000_000_000, uuid, true);
        assert_eq!(
            android_nonce(1_700_000_000_000, uuid),
            "VRQxH9y/56EAAAEBBAaFj7C6uTM8lBUV"
        );
        assert_eq!(
            android_sign("dt-value", "VRQxH9y/56EAAAEBBAaFj7C6uTM8lBUV", 5),
            "9hHNJL/ZyT1tLdagvxXYMw=="
        );
        assert_eq!(
            token,
            "9ca17ae2e6fbcda170e2e6ee85f727b6bfa496e82af0feaec3b92a968e9f99cb33bbf1fbd7c84b839f8ba3c14ba39aa6d8c23eb78c83d9ef4a978aeecda180e2e6eedaeb448e9684d0d97398efbcade76ba5aab8b9dc47b5e3f3c300"
        );
        let plain = decrypt_android_token(&token);
        assert!(plain.contains(r#""r":5"#));
        assert!(plain.contains(r#""d":"dt-value""#));
        assert!(plain.contains(r#""t":""#));
    }

    #[test]
    fn android_report_body_has_envelope() {
        let body = mint_android_body().unwrap();
        assert!(body.starts_with("d="));
        assert!(body.contains("rdata"));
        assert!(body.contains("rk"));
    }
}
