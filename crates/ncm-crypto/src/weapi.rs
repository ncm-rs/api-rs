use rand::RngCore;
use rand::rngs::OsRng;
use rsa::RsaPublicKey;
use rsa::pkcs8::DecodePublicKey;
use rsa::traits::PublicKeyParts;

use crate::{
    CryptoError, PRESET_KEY, WEAPI_IV, WEAPI_PUBLIC_KEY, aes128_cbc_encrypt, b64, b64_decode_loose,
};

/// Result of sealing a weapi payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeapiSealed {
    /// base64(params)
    pub params: String,
    /// hex(encSecKey)
    pub enc_sec_key: String,
}

const BASE62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// 16 random base62 characters, the per-request `secretKey`.
pub fn weapi_secret_key() -> [u8; 16] {
    let mut out = [0u8; 16];
    let mut rng = OsRng;
    let mut buf = [0u8; 16];
    rng.fill_bytes(&mut buf);
    for (slot, byte) in out.iter_mut().zip(buf.iter()) {
        *slot = BASE62[(*byte as usize) % BASE62.len()];
    }
    out
}

/// Seal with a fresh random `secretKey`.
pub fn weapi_seal(json: &str) -> Result<WeapiSealed, CryptoError> {
    weapi_seal_with_key(json, &weapi_secret_key())
}

/// Seal with an explicit `secretKey` (deterministic; used by tests).
pub fn weapi_seal_with_key(json: &str, secret_key: &[u8; 16]) -> Result<WeapiSealed, CryptoError> {
    let step1 = aes128_cbc_encrypt(PRESET_KEY, WEAPI_IV, json.as_bytes())?;
    let step1 = b64(&step1);
    let step2 = aes128_cbc_encrypt(secret_key, WEAPI_IV, step1.as_bytes())?;
    let params = b64(&step2);

    let mut reversed = *secret_key;
    reversed.reverse();
    let enc_sec_key = hex::encode(rsa_no_padding(WEAPI_PUBLIC_KEY, &reversed)?);

    Ok(WeapiSealed {
        params,
        enc_sec_key,
    })
}

/// Decrypt the first layer of a weapi payload (the outer AES-CBC with `secretKey`).
///
/// Kept for tests and for callers that capture traffic and want to debug it.
pub fn weapi_open_outer(params_b64: &str, secret_key: &[u8; 16]) -> Result<Vec<u8>, CryptoError> {
    let outer = b64_decode_loose(params_b64)?;
    crate::aes128_cbc_decrypt(secret_key, WEAPI_IV, &outer)
}

/// RSA encryption with **no** padding: `c = m^e mod n`, big-endian, left padded
/// to the modulus size. The NCM client reverses the 16-byte key before calling
/// this, which is why `encSecKey` decrypts back to the reversed key.
pub fn rsa_no_padding(public_key_pem: &str, message: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let key = RsaPublicKey::from_public_key_pem(public_key_pem)
        .map_err(|e| CryptoError::Rsa(e.to_string()))?;

    let m = num_bigint_dig::BigUint::from_bytes_be(message);
    if m >= *key.n() {
        return Err(CryptoError::MessageTooLarge);
    }
    let c = m.modpow(key.e(), key.n());

    let size = key.size();
    let bytes = c.to_bytes_be();
    if bytes.len() > size {
        return Err(CryptoError::MessageTooLarge);
    }
    let mut out = vec![0u8; size - bytes.len()];
    out.extend_from_slice(&bytes);
    Ok(out)
}
