use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE};
use md5::{Digest, Md5};

/// Client key used to derive the anonymous username from `deviceId`.
const USERNAME_KEY: &[u8] = b"3go8&$8*3*3h0k(2)2";

/// Derive `username` for `POST /api/register/anonimous`.
///
/// XOR the UTF-8 bytes of the device ID with the repeating client key.
/// Encode their MD5 digest with padded URL-safe Base64. The outer
/// `"<deviceId> <digest>"` uses padded standard Base64.
pub fn anonymous_username(device_id: &str) -> String {
    let xored: Vec<u8> = device_id
        .as_bytes()
        .iter()
        .enumerate()
        .map(|(index, byte)| byte ^ USERNAME_KEY[index % USERNAME_KEY.len()])
        .collect();
    let hash = URL_SAFE.encode(Md5::digest(&xored));
    STANDARD.encode(format!("{device_id} {hash}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_reference_vector() {
        let device = "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123";
        assert_eq!(
            anonymous_username(device),
            "MDEyMzQ1Njc4OUFCQ0RFRjAxMjM0NTY3ODlBQkNERUYwMTIzNDU2Nzg5QUJDREVGMDEyMyBYa2pIc2o5dnlXcTVRNDdCdXYyVWNnPT0="
        );
    }

    #[test]
    fn inner_digest_uses_padded_url_safe_base64() {
        let device_id = "0".repeat(52);
        let username = anonymous_username(&device_id);
        let decoded = String::from_utf8(STANDARD.decode(username).unwrap()).unwrap();
        assert_eq!(decoded, format!("{device_id} n38B6--x1JyE8DL_mQ-Z3Q=="));
    }

    #[test]
    fn non_ascii_device_ids_use_utf8_bytes_and_standard_outer_base64() {
        assert_eq!(
            anonymous_username("测试?ÿ"),
            "5rWL6K+VP8O/IGxDSVE2ZG9RamtRem4xTUlfWXl0Y1E9PQ=="
        );
    }
}
