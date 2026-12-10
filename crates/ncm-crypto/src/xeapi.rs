use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes128Gcm, Nonce};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, Mac};
use rand::RngCore;
use rand::rngs::OsRng;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

use crate::{
    CryptoError, EAPI_KEY, XEAPI_SIGN_KEY, XEAPI_STATIC_KEY, aes128_ecb_decrypt,
    aes128_ecb_encrypt, aes256_ecb_decrypt, aes256_ecb_encrypt, b64, b64_decode_loose, b64url,
};

type HmacSha256 = Hmac<Sha256>;

/// Server-side X25519 state, normally obtained from `POST /api/bsr/sk/get`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct XeapiServerKey {
    /// Raw 32-byte X25519 public key (base64 decoded by the caller).
    pub public_key: [u8; 32],
    /// Key version, embedded in `R`.
    pub version: String,
    /// Opaque `sk` field, embedded in the `S` plaintext.
    pub sk: String,
}

/// Inputs for one xeapi seal.
pub struct XeapiSealInput<'a> {
    /// Query string of the upstream URI; `&e_r=true` is appended automatically.
    pub query_string: &'a str,
    /// Form-encoded business payload.
    pub content: &'a str,
    /// Only sent when the request is not `application/x-www-form-urlencoded`.
    pub content_type: Option<&'a str>,
    /// Only sent when the method is not `POST`.
    pub method: Option<&'a str>,
    pub server_key: &'a XeapiServerKey,
    /// 16-byte dynamic key. Reuse the session key once the server handed one out.
    pub dynamic_key: [u8; 16],
    /// Session id from `x-encr-ssid`, if the server handed one out.
    pub session_id: Option<&'a str>,
    /// Client OS marker; fixed to `android` for the App profile.
    pub os: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XeapiSealed {
    pub c: String,
    pub s: String,
    pub r: String,
}

/// `midTransform`: xor with a 16-byte mask, then left-rotate, prefixed by the mask.
pub fn xeapi_mid_transform(input: &[u8], mask: &[u8; 16]) -> Vec<u8> {
    let mut xored: Vec<u8> = input
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ mask[i & 0x0f])
        .collect();
    if !xored.is_empty() {
        let shift = (mask[0] & 0x0f) as usize % xored.len();
        xored.rotate_left(shift);
    }
    let mut out = Vec::with_capacity(16 + xored.len());
    out.extend_from_slice(mask);
    out.extend_from_slice(&xored);
    out
}

/// Inverse of [`xeapi_mid_transform`], for tests and traffic debugging.
pub fn xeapi_mid_untransform(input: &[u8]) -> Result<Vec<u8>, CryptoError> {
    if input.len() < 16 {
        return Err(CryptoError::Decrypt);
    }
    let (mask, rest) = input.split_at(16);
    let mut body = rest.to_vec();
    if !body.is_empty() {
        let shift = (mask[0] & 0x0f) as usize % body.len();
        body.rotate_right(shift);
    }
    Ok(body
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ mask[i & 0x0f])
        .collect())
}

/// Seal one request into the `C` / `S` / `R` triple.
pub fn xeapi_seal(input: &XeapiSealInput<'_>) -> Result<XeapiSealed, CryptoError> {
    let mut fields = serde_json::Map::new();
    if let Some(ct) = input.content_type {
        fields.insert("contentType".into(), ct.into());
    }
    if let Some(method) = input.method {
        fields.insert("method".into(), method.into());
    }
    let query = if input.query_string.is_empty() {
        "e_r=true".to_string()
    } else {
        format!("{}&e_r=true", input.query_string.trim_end_matches('&'))
    };
    fields.insert("queryString".into(), query.into());
    fields.insert("content".into(), input.content.into());

    let plaintext = serde_json::to_vec(&fields)
        .map_err(|e| CryptoError::Rsa(format!("serialize fields: {e}")))?;

    let inner = aes256_ecb_encrypt(&XEAPI_STATIC_KEY, &plaintext)?;

    let mut mask = [0u8; 16];
    OsRng.fill_bytes(&mut mask);
    let mid = xeapi_mid_transform(&inner, &mask);
    let c = b64url(&aes128_ecb_encrypt(&input.dynamic_key, &mid)?);

    let s = seal_s(input)?;
    let r_plain = format!(
        "{}|{}",
        input.server_key.version,
        input.session_id.unwrap_or("")
    );
    let r = b64(&aes256_ecb_encrypt(&XEAPI_STATIC_KEY, r_plain.as_bytes())?);

    Ok(XeapiSealed { c, s, r })
}

fn seal_s(input: &XeapiSealInput<'_>) -> Result<String, CryptoError> {
    let mut ephemeral = [0u8; 32];
    OsRng.fill_bytes(&mut ephemeral);
    let secret = StaticSecret::from(ephemeral);
    let public = PublicKey::from(&secret);

    let server = PublicKey::from(input.server_key.public_key);
    let shared = secret.diffie_hellman(&server);

    // HKDF-Extract with a zero salt, then one HKDF-Expand block.
    let mut extract = <HmacSha256 as Mac>::new_from_slice(&[0u8; 32])
        .map_err(|e| CryptoError::Rsa(format!("hmac: {e}")))?;
    extract.update(shared.as_bytes());
    let prk = extract.finalize().into_bytes();

    let mut expand = <HmacSha256 as Mac>::new_from_slice(&prk)
        .map_err(|e| CryptoError::Rsa(format!("hmac: {e}")))?;
    expand.update(public.as_bytes());
    expand.update(&[0x01]);
    let okm = expand.finalize().into_bytes();
    let aes_key = &okm[..16];

    let s_plain = format!(
        "{}|{}|{}",
        b64(&input.dynamic_key),
        input.os,
        input.server_key.sk
    );

    let cipher = Aes128Gcm::new_from_slice(aes_key).map_err(|_| CryptoError::Decrypt)?;
    let mut iv = [0u8; 12];
    OsRng.fill_bytes(&mut iv);
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&iv), s_plain.as_bytes())
        .map_err(|_| CryptoError::Decrypt)?;

    let mut out = Vec::with_capacity(32 + 12 + ciphertext.len());
    out.extend_from_slice(public.as_bytes());
    out.extend_from_slice(&iv);
    out.extend_from_slice(&ciphertext);
    Ok(STANDARD.encode(out))
}

/// Decrypt a xeapi response body: AES-128-ECB(eapiKey) -> optional gzip.
///
/// xeapi responses are raw ciphertext bytes (unlike eapi's `e_r=true`, which is
/// hex-encoded).
pub fn xeapi_decrypt_response_bytes(body: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let mut plain = aes128_ecb_decrypt(EAPI_KEY, body)?;
    if plain.starts_with(&[0x1f, 0x8b]) {
        use std::io::Read;
        let mut decoder = flate2::read::GzDecoder::new(plain.as_slice());
        let mut out = Vec::new();
        decoder
            .read_to_end(&mut out)
            .map_err(|e| CryptoError::Gzip(e.to_string()))?;
        plain = out;
    }
    Ok(plain)
}

/// Hex variant, kept for traffic-debugging and `e_r=true` style bodies.
pub fn xeapi_decrypt_response(hex_body: &str) -> Result<Vec<u8>, CryptoError> {
    let ciphertext = hex::decode(hex_body.trim())?;
    xeapi_decrypt_response_bytes(&ciphertext)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{XEAPI_STATIC_KEY, aes128_ecb_decrypt, aes256_ecb_decrypt};
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes128Gcm, Nonce};
    use base64::Engine;
    use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    fn server_keypair() -> (StaticSecret, XeapiServerKey) {
        let secret = StaticSecret::from([7u8; 32]);
        let public = PublicKey::from(&secret);
        (
            secret,
            XeapiServerKey {
                public_key: *public.as_bytes(),
                version: "9.5.61".into(),
                sk: "sk-test".into(),
            },
        )
    }

    fn input<'a>(
        server_key: &'a XeapiServerKey,
        dynamic_key: [u8; 16],
        session_id: Option<&'a str>,
    ) -> XeapiSealInput<'a> {
        XeapiSealInput {
            query_string: "",
            content: "ids=%5B1%5D&level=exhigh",
            content_type: None,
            method: None,
            server_key,
            dynamic_key,
            session_id,
            os: "android",
        }
    }

    #[test]
    fn c_round_trips_to_the_plaintext_container() {
        let (_secret, key) = server_keypair();
        let dynamic = [3u8; 16];
        let sealed = xeapi_seal(&input(&key, dynamic, None)).unwrap();

        let c = URL_SAFE_NO_PAD.decode(&sealed.c).unwrap();
        let mid = aes128_ecb_decrypt(&dynamic, &c).unwrap();
        let inner = xeapi_mid_untransform(&mid).unwrap();
        let plain = aes256_ecb_decrypt(&XEAPI_STATIC_KEY, &inner).unwrap();

        let v: serde_json::Value = serde_json::from_slice(&plain).unwrap();
        assert_eq!(v["content"], "ids=%5B1%5D&level=exhigh");
        assert_eq!(v["queryString"], "e_r=true");
        assert!(v.get("method").is_none());
    }

    #[test]
    fn s_carries_dynamic_key_os_and_sk() {
        let (server_secret, key) = server_keypair();
        let dynamic = [9u8; 16];
        let sealed = xeapi_seal(&input(&key, dynamic, None)).unwrap();

        let raw = STANDARD.decode(&sealed.s).unwrap();
        let client_public: [u8; 32] = raw[..32].try_into().unwrap();
        let iv = &raw[32..44];
        let ciphertext = &raw[44..];

        let shared = server_secret.diffie_hellman(&PublicKey::from(client_public));
        let mut extract = <Hmac<Sha256> as Mac>::new_from_slice(&[0u8; 32]).unwrap();
        extract.update(shared.as_bytes());
        let prk = extract.finalize().into_bytes();
        let mut expand = <Hmac<Sha256> as Mac>::new_from_slice(&prk).unwrap();
        expand.update(&client_public);
        expand.update(&[0x01]);
        let okm = expand.finalize().into_bytes();

        let cipher = Aes128Gcm::new_from_slice(&okm[..16]).unwrap();
        let plain = cipher.decrypt(Nonce::from_slice(iv), ciphertext).unwrap();
        assert_eq!(
            String::from_utf8(plain).unwrap(),
            format!("{}|android|sk-test", b64(&dynamic))
        );
    }

    #[test]
    fn r_carries_version_and_session_id() {
        let (_secret, key) = server_keypair();
        let sealed = xeapi_seal(&input(&key, [1u8; 16], Some("sess-1"))).unwrap();
        let raw = STANDARD.decode(&sealed.r).unwrap();
        let plain = aes256_ecb_decrypt(&XEAPI_STATIC_KEY, &raw).unwrap();
        assert_eq!(String::from_utf8(plain).unwrap(), "9.5.61|sess-1");
    }

    #[test]
    fn encrypted_and_gzipped_response_is_decoded() {
        use std::io::Write;
        let json = br#"{"code":200,"data":[]}"#;
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(json).unwrap();
        let gz = enc.finish().unwrap();

        let ct = crate::aes128_ecb_encrypt(crate::EAPI_KEY, &gz).unwrap();
        let body = hex::encode(ct);
        let out = xeapi_decrypt_response(&body).unwrap();
        assert_eq!(out, json);
    }
}

/// HMAC-SHA256 signature for `/api/bsr/sk/get`:
/// base64(HMAC(key, `<timestamp><nonce>`)).
pub fn xeapi_sign(timestamp: &str, nonce: &str) -> Result<String, CryptoError> {
    let key = XEAPI_SIGN_KEY.as_bytes();
    let mut mac = <HmacSha256 as Mac>::new_from_slice(key)
        .map_err(|e| CryptoError::Rsa(format!("hmac: {e}")))?;
    mac.update(format!("{timestamp}{nonce}").as_bytes());
    Ok(b64(&mac.finalize().into_bytes()))
}

/// Constant-time verification of [`xeapi_sign`].
pub fn xeapi_verify(timestamp: &str, nonce: &str, signature: &str) -> Result<bool, CryptoError> {
    let key = XEAPI_SIGN_KEY.as_bytes();
    let provided = b64_decode_loose(signature)?;
    let mut mac = <HmacSha256 as Mac>::new_from_slice(key)
        .map_err(|e| CryptoError::Rsa(format!("hmac: {e}")))?;
    mac.update(format!("{timestamp}{nonce}").as_bytes());
    Ok(mac.verify_slice(&provided).is_ok())
}

/// Decrypt the `encryptedData` field of `/api/bsr/sk/get` into the X25519 state.
pub fn xeapi_unwrap_server_key(encrypted_data: &str) -> Result<XeapiServerKey, CryptoError> {
    let ciphertext = b64_decode_loose(encrypted_data)?;
    let plain = aes256_ecb_decrypt(&XEAPI_STATIC_KEY, &ciphertext)?;
    let value: serde_json::Value = serde_json::from_slice(&plain)
        .map_err(|e| CryptoError::Json(format!("sk payload: {e}")))?;

    let public = value
        .get("publicKey")
        .and_then(|v| v.as_str())
        .ok_or_else(|| CryptoError::Json("sk payload missing publicKey".into()))?;
    let public_key: [u8; 32] =
        b64_decode_loose(public)?
            .try_into()
            .map_err(|_| CryptoError::KeyLength {
                expected: 32,
                actual: 0,
            })?;

    let version = value
        .get("version")
        .and_then(|v| v.as_str())
        .ok_or_else(|| CryptoError::Json("sk payload missing version".into()))?;
    let sk = value.get("sk").and_then(|v| v.as_str()).unwrap_or_default();

    Ok(XeapiServerKey {
        public_key,
        version: version.to_owned(),
        sk: sk.to_owned(),
    })
}

#[cfg(test)]
mod handshake_tests {
    use super::*;
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;

    #[test]
    fn signature_round_trips() {
        let signature = xeapi_sign("1700000000000", "0123456789012345").unwrap();
        assert!(xeapi_verify("1700000000000", "0123456789012345", &signature).unwrap());
        assert!(!xeapi_verify("1700000000000", "0123456789012346", &signature).unwrap());
    }

    #[test]
    fn server_key_payload_decrypts() {
        let public = [9u8; 32];
        let payload = format!(
            r#"{{"publicKey":"{}","version":"9.5.61","sk":"sk-1"}}"#,
            STANDARD.encode(public)
        );
        let ciphertext = aes256_ecb_encrypt(&XEAPI_STATIC_KEY, payload.as_bytes()).unwrap();
        let key = xeapi_unwrap_server_key(&STANDARD.encode(ciphertext)).unwrap();
        assert_eq!(key.public_key, public);
        assert_eq!(key.version, "9.5.61");
        assert_eq!(key.sk, "sk-1");
    }
}
