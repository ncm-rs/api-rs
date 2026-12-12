//! Wire-format cryptography for the NetEase Cloud Music (NCM) private API.
//!
//! Envelope implementations supply bytes and keys. Identity flows supply the
//! device identifier to [`anonymous_username`] and store the resulting credentials.
//! The following modules implement the wire algorithms.
//!
//! * [`weapi`] — double AES-128-CBC + RSA with *no* padding
//! * [`eapi`] — MD5 digest + AES-128-ECB
//! * [`xeapi`] — AES-256-ECB + AES-128-ECB + X25519/HMAC/AES-GCM
//! * `ncbl` (feature) — sealed, compressed client log uploads

use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyInit, KeyIvInit};
use aes::{Aes128, Aes256};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use ecb::cipher::block_padding::Pkcs7;
use std::io::Read;

pub mod anonymous;
pub mod eapi;
pub mod login;
#[cfg(feature = "ncbl")]
pub mod ncbl;
pub mod weapi;
pub mod xeapi;

pub use anonymous::anonymous_username;
pub use eapi::{eapi_decrypt, eapi_decrypt_body, eapi_seal};
pub use login::md5_password;
pub use weapi::{WeapiSealed, weapi_open_outer, weapi_seal, weapi_seal_with_key, weapi_secret_key};
pub use xeapi::{
    XeapiSealInput, XeapiSealed, XeapiServerKey, xeapi_decrypt_response,
    xeapi_decrypt_response_bytes, xeapi_mid_transform, xeapi_mid_untransform, xeapi_seal,
    xeapi_sign, xeapi_unwrap_server_key, xeapi_verify,
};

/// `presetKey` — first AES key of weapi.
pub const PRESET_KEY: &[u8; 16] = b"0CoJUm6Qyw8W8jud";
/// Fixed weapi AES-CBC IV.
pub const WEAPI_IV: &[u8; 16] = b"0102030405060708";
/// `eapiKey` — AES-128-ECB key for eapi request/response.
pub const EAPI_KEY: &[u8; 16] = b"e82ckenh8dichen8";
/// eapi plaintext separator.
pub const EAPI_SEP: &str = "-36cd479b6b5-";
/// HMAC key used by `/api/bsr/sk/get` (base64).
pub const XEAPI_SIGN_KEY: &str =
    "mUHCwVNWJbunMqAHf5MImuirT6plvs6VSFW62MGHstFQxhBGdEoIhLItH3djc4+FB/OKty3+lL2rGeoFBpVe5g==";

/// xeapi static AES-256 key (hex-decoded at compile time by [`xeapi`]).
pub const XEAPI_STATIC_KEY: [u8; 32] = [
    0xab, 0x1d, 0x5a, 0x43, 0x0f, 0x6b, 0xb0, 0x4a, 0x3f, 0x01, 0xe8, 0x1d, 0xdd, 0x72, 0xbd, 0x91,
    0x6d, 0x5c, 0xe5, 0x91, 0x24, 0x8a, 0xc1, 0x28, 0x71, 0x48, 0x06, 0xd7, 0xf8, 0xfb, 0x1b, 0x84,
];

/// weapi RSA public key shipped with the official client.
pub const WEAPI_PUBLIC_KEY: &str = "-----BEGIN PUBLIC KEY-----
MIGfMA0GCSqGSIb3DQEBAQUAA4GNADCBiQKBgQDgtQn2JZ34ZC28NWYpAUd98iZ3
7BUrX/aKzmFbt7clFSs6sXqHauqKWqdtLkF2KexO40H1YTX8z2lSgBBOAxLsvakl
V8k4cBFK9snQXE9/DDaFt6Rr7iVZMldczhC0JNgTz+SHXT6CBHuX3e9SdB1Ua44o
ncaTWz7OBGLbCiK45wIDAQAB
-----END PUBLIC KEY-----";

#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
    #[error("invalid key length: expected {expected}, got {actual}")]
    KeyLength { expected: usize, actual: usize },
    #[error("decryption failed (bad padding or wrong key)")]
    Decrypt,
    #[error("invalid hex: {0}")]
    Hex(#[from] hex::FromHexError),
    #[error("rsa: {0}")]
    Rsa(String),
    #[error("base64: {0}")]
    Base64(#[from] base64::DecodeError),
    #[error("utf-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error("gzip: {0}")]
    Gzip(String),
    #[error("decoded response body exceeds the {limit}-byte limit")]
    ResponseTooLarge { limit: usize },
    #[error("json: {0}")]
    Json(String),
    #[error("plaintext too large for RSA modulus")]
    MessageTooLarge,
    #[cfg(feature = "ncbl")]
    #[error("NCBL {0} exceeds the wire length limit")]
    NcblTooLarge(&'static str),
    #[cfg(feature = "ncbl")]
    #[error("NCBL zstd compression failed: {0}")]
    NcblCompression(#[source] std::io::Error),
}

const MAX_DECODED_RESPONSE_BYTES: usize = 128 * 1024 * 1024;

fn decode_response_body(plain: Vec<u8>) -> Result<Vec<u8>, CryptoError> {
    decode_response_body_with_limit(plain, MAX_DECODED_RESPONSE_BYTES)
}

fn decode_response_body_with_limit(plain: Vec<u8>, limit: usize) -> Result<Vec<u8>, CryptoError> {
    let body = if plain.starts_with(&[0x1f, 0x8b]) {
        let mut body = Vec::new();
        flate2::read::GzDecoder::new(plain.as_slice())
            .take(limit as u64 + 1)
            .read_to_end(&mut body)
            .map_err(|error| CryptoError::Gzip(error.to_string()))?;
        body
    } else {
        plain
    };
    if body.len() > limit {
        return Err(CryptoError::ResponseTooLarge { limit });
    }
    Ok(body)
}

#[cfg(test)]
#[test]
fn decoded_size_limit_applies_at_the_gzip_boundary() {
    use std::io::Write;

    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(b"body").unwrap();
    let compressed = encoder.finish().unwrap();
    assert_eq!(
        decode_response_body_with_limit(compressed.clone(), 4).unwrap(),
        b"body"
    );
    assert!(matches!(
        decode_response_body_with_limit(compressed, 3),
        Err(CryptoError::ResponseTooLarge { limit: 3 }),
    ));
}

pub(crate) fn key16(key: &[u8]) -> Result<[u8; 16], CryptoError> {
    key.try_into().map_err(|_| CryptoError::KeyLength {
        expected: 16,
        actual: key.len(),
    })
}

pub(crate) fn key32(key: &[u8]) -> Result<[u8; 32], CryptoError> {
    key.try_into().map_err(|_| CryptoError::KeyLength {
        expected: 32,
        actual: key.len(),
    })
}

/// AES-128-ECB with PKCS#7 padding.
pub fn aes128_ecb_encrypt(key: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let key = key16(key)?;
    let cipher = ecb::Encryptor::<Aes128>::new((&key).into());
    Ok(cipher.encrypt_padded_vec_mut::<Pkcs7>(plaintext))
}

/// AES-128-ECB with PKCS#7 padding removal.
pub fn aes128_ecb_decrypt(key: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let key = key16(key)?;
    let cipher = ecb::Decryptor::<Aes128>::new((&key).into());
    cipher
        .decrypt_padded_vec_mut::<Pkcs7>(ciphertext)
        .map_err(|_| CryptoError::Decrypt)
}

/// AES-256-ECB with PKCS#7 padding.
pub fn aes256_ecb_encrypt(key: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let key = key32(key)?;
    let cipher = ecb::Encryptor::<Aes256>::new((&key).into());
    Ok(cipher.encrypt_padded_vec_mut::<Pkcs7>(plaintext))
}

/// AES-256-ECB with PKCS#7 padding removal.
pub fn aes256_ecb_decrypt(key: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let key = key32(key)?;
    let cipher = ecb::Decryptor::<Aes256>::new((&key).into());
    cipher
        .decrypt_padded_vec_mut::<Pkcs7>(ciphertext)
        .map_err(|_| CryptoError::Decrypt)
}

/// AES-128-CBC with PKCS#7 padding.
pub fn aes128_cbc_encrypt(key: &[u8], iv: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let key = key16(key)?;
    let iv = key16(iv)?;
    let cipher = cbc::Encryptor::<Aes128>::new((&key).into(), (&iv).into());
    Ok(cipher.encrypt_padded_vec_mut::<Pkcs7>(plaintext))
}

/// AES-128-CBC with PKCS#7 padding removal.
pub fn aes128_cbc_decrypt(
    key: &[u8],
    iv: &[u8],
    ciphertext: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    let key = key16(key)?;
    let iv = key16(iv)?;
    let cipher = cbc::Decryptor::<Aes128>::new((&key).into(), (&iv).into());
    cipher
        .decrypt_padded_vec_mut::<Pkcs7>(ciphertext)
        .map_err(|_| CryptoError::Decrypt)
}

pub(crate) fn b64(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

pub(crate) fn b64url(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Decode standard base64, tolerating URL-safe alphabets and missing padding.
pub(crate) fn b64_decode_loose(s: &str) -> Result<Vec<u8>, CryptoError> {
    let cleaned: String = s
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '-' => '+',
            '_' => '/',
            other => other,
        })
        .collect();
    let padded = match cleaned.len() % 4 {
        2 => format!("{cleaned}=="),
        3 => format!("{cleaned}="),
        0 => cleaned,
        _ => cleaned,
    };
    STANDARD.decode(padded).map_err(CryptoError::Base64)
}
