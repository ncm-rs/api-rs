use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use http::HeaderMap;
use ncm_crypto::XeapiServerKey;

use crate::error::Error;
use crate::types::{Profile, Rng};

/// Everything identity-related that survives across calls.
///
/// This is protocol state, not transport state: the transport must not touch
/// cookies, and the envelope only reads from here.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Session {
    pub device_id: String,
    pub cookies: BTreeMap<String, String>,
    pub csrf: Option<String>,
    pub nmtid: Option<String>,
    pub xeapi: Option<XeapiState>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct XeapiState {
    pub server_key: XeapiServerKey,
    pub session_id: Option<String>,
    /// 16-byte session key handed out as `x-encr-sskey`.
    pub session_key: Option<[u8; 16]>,
}

impl Session {
    pub fn new(device_id: impl Into<String>) -> Self {
        Self {
            device_id: device_id.into(),
            cookies: BTreeMap::new(),
            csrf: None,
            nmtid: None,
            xeapi: None,
        }
    }

    /// 52 uppercase hex characters, stable for the lifetime of the session.
    pub fn generate_device_id(rng: &dyn Rng) -> String {
        let mut buf = [0u8; 26];
        rng.fill(&mut buf);
        let mut out = String::with_capacity(52);
        for byte in buf {
            out.push_str(&format!("{byte:02X}"));
        }
        out
    }

    pub fn with_device_id(mut self, device_id: impl Into<String>) -> Self {
        self.device_id = device_id.into();
        self
    }

    /// True when either an account (`MUSIC_U`) or anonymous (`MUSIC_A`) identity
    /// is present.
    pub fn has_identity(&self) -> bool {
        self.cookies.contains_key("MUSIC_U") || self.cookies.contains_key("MUSIC_A")
    }

    /// Persist the session (device id, cookies, xeapi state) as JSON.
    pub fn to_json(&self) -> Result<String, Error> {
        Ok(serde_json::to_string(self)?)
    }

    /// Restore a session written by [`Session::to_json`].
    pub fn from_json(json: &str) -> Result<Self, Error> {
        Ok(serde_json::from_str(json)?)
    }

    /// Placeholder used when eapi never handed out an `NMTID`.
    pub fn ensure_nmtid_placeholder(&mut self, rng: &dyn Rng) {
        if self.nmtid.is_some() {
            return;
        }
        const ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
        let mut bytes = [0u8; 19];
        rng.fill(&mut bytes);
        let suffix: String = bytes
            .iter()
            .map(|byte| ALPHABET[*byte as usize % ALPHABET.len()] as char)
            .collect();
        self.nmtid = Some(format!("00O{suffix}"));
    }

    pub fn music_u(&self) -> Option<&str> {
        self.cookies
            .get("MUSIC_U")
            .or_else(|| self.cookies.get("MUSIC_A"))
            .map(String::as_str)
    }

    pub fn set_cookie(&mut self, name: impl Into<String>, value: impl Into<String>) {
        let name = name.into();
        let value = value.into();
        if name == "__csrf" {
            self.csrf = Some(value.clone());
        }
        if name == "NMTID" {
            self.nmtid = Some(value.clone());
        }
        self.cookies.insert(name, value);
    }

    /// Cookie header in the shape the official clients send: user cookies plus
    /// the fingerprint fields the web/app clients always add.
    pub fn cookie_header(&self, profile: &Profile) -> String {
        let mut pairs: Vec<(String, String)> = self
            .cookies
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();

        let defaults = [
            ("__remember_me", "true".to_string()),
            ("os", profile.os.to_string()),
            ("appver", profile.appver.to_string()),
            ("channel", profile.channel.to_string()),
            ("deviceId", self.device_id.clone()),
        ];
        for (name, value) in defaults {
            if !self.cookies.contains_key(name) {
                pairs.push((name.to_string(), value));
            }
        }
        if let Some(nmtid) = &self.nmtid {
            pairs.push(("NMTID".to_string(), nmtid.clone()));
        }

        pairs
            .into_iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// Merge every `Set-Cookie` into the jar, last value wins.
    pub fn merge_set_cookie(&mut self, headers: &HeaderMap) {
        for value in headers.get_all(http::header::SET_COOKIE) {
            let Ok(value) = value.to_str() else { continue };
            let pair = value.split(';').next().unwrap_or_default().trim();
            if let Some((name, val)) = pair.split_once('=') {
                self.set_cookie(name.trim(), val.trim());
            }
        }
    }

    /// Learn session state that upstream returns in headers rather than cookies.
    pub fn observe_headers(&mut self, headers: &HeaderMap) {
        if let Some(state) = self.xeapi.as_mut() {
            if let Some(ssid) = header_str(headers, "x-encr-ssid") {
                state.session_id = Some(ssid.to_owned());
            }
            if let Some(sskey) = header_str(headers, "x-encr-sskey") {
                state.session_key = decode_session_key(sskey);
            }
        }
        if self.nmtid.is_none() {
            if let Some(nmtid) = header_str(headers, "x-nmtid") {
                self.nmtid = Some(nmtid.to_owned());
            }
        }
    }

    pub fn set_xeapi(&mut self, server_key: XeapiServerKey) {
        let previous = self.xeapi.take();
        self.xeapi = Some(XeapiState {
            server_key,
            session_id: previous.as_ref().and_then(|s| s.session_id.clone()),
            session_key: previous.as_ref().and_then(|s| s.session_key),
        });
    }
}

fn header_str<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

fn decode_session_key(raw: &str) -> Option<[u8; 16]> {
    if let Ok(bytes) = hex::decode(raw) {
        if bytes.len() >= 16 {
            return bytes[..16].try_into().ok();
        }
    }
    if let Ok(bytes) = STANDARD.decode(raw) {
        if bytes.len() >= 16 {
            return bytes[..16].try_into().ok();
        }
    }
    None
}
