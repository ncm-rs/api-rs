//! Cross-implementation golden vectors.
//!
//! Generated independently with a Node.js reference implementation
//! (`crypto.createCipheriv` + `crypto.publicEncrypt` with `RSA_NO_PADDING`),
//! so these tests catch "we are consistent with ourselves but wrong" bugs.

use ncm_crypto::{eapi_decrypt, eapi_seal, weapi_seal_with_key, weapi_secret_key};

#[test]
fn eapi_matches_node_reference() {
    let uri = "/api/song/enhance/player/url/v1";
    let json = r#"{"ids":"[33894312]","level":"exhigh","encodeType":"flac"}"#;
    let params = eapi_seal(uri, json).unwrap();

    assert_eq!(
        params,
        "fa90b329e9614f79e79598f37dc2edb487f00d1bc4c9b24cd57e6c318b9073569338432cd7d98d1a3626e997a2c531219f7dd8ff31b2e259dbca22f31a11628dd8baa052f1854d973c4f33312c905a8f43b3579770bb9a18cb701d3b0bc6d06534152c48015a10b37d65eaf37aa55cdb9e8f32e8c54f2a113f06998f81c418cb6db05f0d5e09a268c72d17d2d11eaf39e3eeb48fe51ca0b30b70970c54611606"
    );

    let plain = eapi_decrypt(&params).unwrap();
    let expected = format!("{uri}-36cd479b6b5-{json}-36cd479b6b5-3fe5cbc715930418694dd9e16f5a86f9");
    assert_eq!(String::from_utf8(plain).unwrap(), expected);
}

#[test]
fn weapi_matches_node_reference() {
    let secret = *b"abcdefghijklmnop";
    let json = r#"{"csrf_token":"","id":"1"}"#;
    let sealed = weapi_seal_with_key(json, &secret).unwrap();

    assert_eq!(
        sealed.params,
        "Xq7VamFhKH1OmZhJfUWqvvD2ngrCB1vNuJyfv/CX4PD96Bx/nDAKGMcaQ6ALIdrW"
    );
    assert_eq!(
        sealed.enc_sec_key,
        "d15a1683c992095d0c234c19966605c5c5964911268bbeda8cb8d08d834913e59d53b32358903a121b5fca784c1f5ae44951fd02524df58ecc98e52cc7cf8689b42c2e93ddf05b0592512d87f5960467e2f086c018849d76014d323500e30f13ef4cafbb0cf5a66731a3f1776c75ca35d0062dac70a3e33245afabcf47938487"
    );

    // The outer layer must decrypt with the per-request secret key.
    let step1 = ncm_crypto::weapi_open_outer(&sealed.params, &secret).unwrap();
    assert_eq!(
        String::from_utf8(step1).unwrap(),
        "eHhjXckqrtZkqcwCalCMx3mNTwcfBlzbZhb81ZM938A="
    );
}

#[test]
fn secret_key_is_sixteen_base62_chars() {
    let key = weapi_secret_key();
    assert_eq!(key.len(), 16);
    assert!(key.iter().all(|b| b.is_ascii_alphanumeric()));
}

#[cfg(feature = "ncbl")]
#[test]
fn ncbl_packets_match_api_enhanced_with_zstd() {
    use serde::Deserialize;
    use sha2::{Digest, Sha256};

    #[derive(Deserialize)]
    struct Vectors {
        key_hex: String,
        uuid_hex: String,
        base_seq: u16,
        meta: String,
        body: String,
        packet_hex: String,
        hash_blocks: u32,
        multi_packet_sha256: String,
    }

    let vectors: Vectors = serde_json::from_str(include_str!("ncbl.json")).unwrap();
    let mut key = [0; 32];
    let mut uuid = [0; 16];
    hex::decode_to_slice(vectors.key_hex, &mut key).unwrap();
    hex::decode_to_slice(vectors.uuid_hex, &mut uuid).unwrap();
    let seal = |body: &[u8]| {
        ncm_crypto::ncbl::seal(vectors.meta.as_bytes(), body, key, uuid, vectors.base_seq).unwrap()
    };
    let packet = seal(vectors.body.as_bytes());
    assert_eq!(hex::encode(packet), vectors.packet_hex);

    let body: Vec<_> = (0..vectors.hash_blocks)
        .flat_map(|index| Sha256::digest(index.to_le_bytes()))
        .collect();
    let multi = seal(&body);
    assert_eq!(&multi[58..62], &65_535u32.to_le_bytes());
    assert_eq!(&multi[62..66], &65_537u32.to_le_bytes());
    assert_eq!(
        hex::encode(Sha256::digest(multi)),
        vectors.multi_packet_sha256
    );
}
