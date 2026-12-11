use crate::types::ParamsMap;

/// Percent-encode for `application/x-www-form-urlencoded` bodies.
pub(crate) fn urlencode(input: &str) -> String {
    percent_encode(input, b"")
}

/// Match JavaScript's `encodeURIComponent` when rendering EAPI header cookies.
pub(crate) fn encode_uri_component(input: &str) -> String {
    percent_encode(input, b"!'()*")
}

fn percent_encode(input: &str, extra: &[u8]) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            other if extra.contains(&other) => out.push(other as char),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

pub(crate) fn encode_form(params: &ParamsMap) -> String {
    params
        .iter()
        .map(|(name, value)| {
            let encoded_value = match value {
                serde_json::Value::String(text) => urlencode(text),
                other => urlencode(&other.to_string()),
            };
            format!("{}={encoded_value}", urlencode(name))
        })
        .collect::<Vec<_>>()
        .join("&")
}
