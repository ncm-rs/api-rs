//! Encode NCBL v3 client log uploads.

use chacha20::{ChaCha20, Nonce};
use cipher::{KeyIvInit, StreamCipher, StreamCipherSeek};
use num_bigint_dig::BigUint;

use crate::CryptoError;

const HEADER_LEN: u16 = 70;
const META_BLOCK_TYPE: u16 = 0x4343;
const FRAME_LEN: u16 = 0x8000;
const RSA_MODULUS: [u8; 32] = [
    0xfd, 0x90, 0xbd, 0x46, 0x6f, 0xf9, 0xbc, 0x8a, 0x3f, 0xec, 0x2f, 0xbc, 0xf2, 0x63, 0xb9, 0x0d,
    0x5c, 0x56, 0x48, 0x79, 0xfa, 0x5d, 0x7a, 0xab, 0x89, 0xb3, 0x1c, 0x1d, 0x5c, 0xb4, 0x13, 0x9d,
];

/// Seal the metadata and log body for one upload using the zstd wire format.
///
/// Supply fresh random key bytes, UUID bytes and a starting sequence for each
/// upload. The encoder applies the protocol's key bound and UUID version bits.
///
/// # Errors
///
/// Returns an error if compression fails or the packet exceeds a wire length field.
pub fn seal(
    meta: &[u8],
    body: &[u8],
    mut key: [u8; 32],
    mut uuid: [u8; 16],
    base_seq: u16,
) -> Result<Vec<u8>, CryptoError> {
    let meta_len = u16::try_from(meta.len()).map_err(|_| CryptoError::NcblTooLarge("metadata"))?;
    let header_len = (HEADER_LEN + 4)
        .checked_add(meta_len)
        .ok_or(CryptoError::NcblTooLarge("metadata"))?;
    let compressed = zstd::bulk::compress(body, 0).map_err(CryptoError::NcblCompression)?;
    let (last_seq, framed_len) = frame_layout(compressed.len(), base_seq)?;
    let capacity = usize::from(header_len)
        .checked_add(framed_len as usize)
        .ok_or(CryptoError::NcblTooLarge("packet"))?;
    let mut packet = Vec::new();
    packet
        .try_reserve_exact(capacity)
        .map_err(|_| CryptoError::NcblTooLarge("packet"))?;

    key[0] = key[0].min(0xa2);
    let wrapped = wrap_key(&key);
    uuid[6] = (uuid[6] & 0x0f) | 0x40;
    uuid[8] = (uuid[8] & 0x3f) | 0x80;
    let nonce = Nonce::from_slice(&uuid[..12]);
    let counter = u32::from_le_bytes([uuid[12], uuid[13], uuid[14], uuid[15]]) >> 2;
    let position = u64::from(counter) * 64;

    packet.extend_from_slice(b"NCBL");
    packet.extend_from_slice(&3u32.to_le_bytes());
    packet.extend_from_slice(&header_len.to_le_bytes());
    packet.extend_from_slice(&uuid);
    packet.extend_from_slice(&wrapped);
    packet.extend_from_slice(&u32::from(base_seq).to_le_bytes());
    packet.extend_from_slice(&last_seq.to_le_bytes());
    packet.extend_from_slice(&framed_len.to_le_bytes());
    packet.extend_from_slice(&META_BLOCK_TYPE.to_le_bytes());
    packet.extend_from_slice(&meta_len.to_le_bytes());
    append_ciphertext(&mut packet, meta, &wrapped, nonce, position);

    let frames = compressed.chunks(usize::from(FRAME_LEN));
    for (seq, frame) in (u32::from(base_seq)..=last_seq).zip(frames) {
        packet.extend_from_slice(&(frame.len() as u16).to_le_bytes());
        packet.extend_from_slice(&seq.to_le_bytes());
        // Each frame starts at the UUID-derived stream position.
        append_ciphertext(&mut packet, frame, &key, nonce, position);
    }
    Ok(packet)
}

fn wrap_key(key: &[u8; 32]) -> [u8; 32] {
    let modulus = BigUint::from_bytes_be(&RSA_MODULUS);
    let cipher = BigUint::from_bytes_be(key).modpow(&BigUint::from(65_537u32), &modulus);
    let bytes = cipher.to_bytes_be();
    let mut wrapped = [0; 32];
    wrapped[32 - bytes.len()..].copy_from_slice(&bytes);
    wrapped
}

fn append_ciphertext(
    output: &mut Vec<u8>,
    input: &[u8],
    key: &[u8; 32],
    nonce: &Nonce,
    position: u64,
) {
    let start = output.len();
    output.extend_from_slice(input);
    let mut stream = ChaCha20::new(key.into(), nonce);
    stream.seek(position);
    stream.apply_keystream(&mut output[start..]);
}

fn frame_layout(compressed_len: usize, base_seq: u16) -> Result<(u32, u32), CryptoError> {
    let bytes = u32::try_from(compressed_len).map_err(|_| CryptoError::NcblTooLarge("frames"))?;
    // zstd emits a frame even for an empty input.
    let count = bytes.div_ceil(u32::from(FRAME_LEN)).max(1);
    let framed_len = bytes
        .checked_add(count * 6)
        .ok_or(CryptoError::NcblTooLarge("frames"))?;
    Ok((u32::from(base_seq) + count - 1, framed_len))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_wire_lengths_including_frame_and_metadata_headers() {
        assert!(matches!(
            frame_layout(u32::MAX as usize, 0),
            Err(CryptoError::NcblTooLarge("frames"))
        ));
        let max_meta_len = usize::from(u16::MAX - HEADER_LEN - 4);
        let max = vec![0; max_meta_len];
        let packet = seal(&max, b"", [0; 32], [0; 16], u16::MAX).unwrap();
        assert_eq!(&packet[8..10], &u16::MAX.to_le_bytes());
        let oversized = vec![0; max_meta_len + 1];
        assert!(matches!(
            seal(&oversized, b"", [0; 32], [0; 16], 1),
            Err(CryptoError::NcblTooLarge("metadata"))
        ));
    }
}
