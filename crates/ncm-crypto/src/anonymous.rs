use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md5::{Digest, Md5};

/// Client key used to derive the anonymous username from `deviceId`.
const USERNAME_KEY: &[u8] = b"3go8&$8*3*3h0k(2)2";

/// Derive `username` for `POST /api/register/anonimous`.
///
/// The upstream algorithm is: XOR `deviceId` with [`USERNAME_KEY`], MD5 the
/// result, base64 it, then base64 `"<deviceId> <hash>"`.
pub fn anonymous_username(device_id: &str) -> String {
    let xored: Vec<u8> = device_id
        .as_bytes()
        .iter()
        .enumerate()
        .map(|(index, byte)| byte ^ USERNAME_KEY[index % USERNAME_KEY.len()])
        .collect();
    let hash = STANDARD.encode(Md5::digest(&xored));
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
}
