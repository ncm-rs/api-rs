//! 627-byte /v3/d payload template (52 fields).
//! Field IDs are from watchman 2.7.5 / tool.min.js; only the dynamic fields are touched.

const TEMPLATE: &[u8] = include_bytes!("webr1_template.json");

pub const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Safari/537.36";

/// Build a fresh 627-byte plaintext payload.
pub fn fresh_payload() -> Vec<u8> {
    let raw: Vec<i64> = serde_json::from_slice(TEMPLATE).expect("embedded template");
    let mut data: Vec<u8> = raw.iter().map(|&x| x as u8).collect();

    // Parse TLV.
    let mut fields = Vec::new();
    let mut i = 0usize;
    while i + 4 <= data.len() {
        let tag = data[i];
        let id = data[i + 1];
        let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
        let val = data[i + 4..i + 4 + len].to_vec();
        fields.push((tag, id, val));
        i += 4 + len;
    }
    assert_eq!(i, data.len(), "template TLV trailing bytes");

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs() as u32;
    let mut rnd = [0u8; 16];
    getrandom::getrandom(&mut rnd).expect("rng");
    let rnd_hex = rnd.iter().map(|b| format!("{:02x}", b)).collect::<String>();
    let suffix = UA.trim_start_matches("Mozilla/");

    data.clear();
    for (tag, id, mut val) in fields {
        if tag == 0 {
            match (id, val.len()) {
                (0x05, 4) => val = now.to_be_bytes().to_vec(),
                (0x04, 32) => val = rnd_hex.as_bytes().to_vec(),
                (0xc8, _) => val = UA.as_bytes().to_vec(),
                (0xe9, _) => val = suffix.as_bytes().to_vec(),
                (0xd5, _) => val = b"Win32".to_vec(),
                _ => {}
            }
        }
        data.push(tag);
        data.push(id);
        data.extend_from_slice(&(val.len() as u16).to_be_bytes());
        data.extend_from_slice(&val);
    }
    assert_eq!(data.len(), 627, "v3/d payload must stay 627 bytes");
    data
}

/// application/x-www-form-urlencoded for the encrypted body.
pub fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}
