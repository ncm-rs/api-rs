use md5::{Digest, Md5};

use crate::{
    CryptoError, EAPI_KEY, EAPI_SEP, aes128_ecb_decrypt, aes128_ecb_encrypt, decode_response_body,
};

/// Seal a logical `uri` + JSON payload into an eapi `params` hex string.
pub fn eapi_seal(uri: &str, json: &str) -> Result<String, CryptoError> {
    let digest = hex::encode(Md5::digest(
        format!("nobody{uri}use{json}md5forencrypt").as_bytes(),
    ));
    let plain = format!("{uri}{EAPI_SEP}{json}{EAPI_SEP}{digest}");
    Ok(hex::encode(aes128_ecb_encrypt(EAPI_KEY, plain.as_bytes())?))
}

/// Decrypt an eapi `params`/`e_r` hex body (AES-128-ECB, hex input).
pub fn eapi_decrypt(hex_body: &str) -> Result<Vec<u8>, CryptoError> {
    let ciphertext = hex::decode(hex_body.trim())?;
    aes128_ecb_decrypt(EAPI_KEY, &ciphertext)
}

/// Decrypt an eapi response body, transparently handling the optional gzip layer
/// used when the client advertises `x-aeapi`.
///
/// # Errors
///
/// Returns an error if decoding fails or the decoded body exceeds 128 MiB.
pub fn eapi_decrypt_body(hex_body: &str) -> Result<Vec<u8>, CryptoError> {
    decode_response_body(eapi_decrypt(hex_body)?)
}
