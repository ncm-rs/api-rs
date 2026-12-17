use std::collections::BTreeMap;
use std::time::UNIX_EPOCH;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use http::HeaderMap;
use ncm_crypto::XeapiServerKey;

use crate::error::Error;
use crate::types::{Clock, Profile, Rng, SystemClock};

const IDENTITY_COOKIES: [&str; 2] = ["MUSIC_U", "MUSIC_A"];
const APP_DEVICE_COOKIE_KEYS: [&str; 12] = [
    "deviceId",
    "sDeviceId",
    "os",
    "osver",
    "appver",
    "versioncode",
    "mobilename",
    "buildver",
    "resolution",
    "screenType",
    "brand",
    "channel",
];

pub(crate) fn is_app_device_cookie(name: &str) -> bool {
    APP_DEVICE_COOKIE_KEYS.contains(&name)
}

/// Everything identity-related that survives across calls.
///
/// Use [`Session::new`] for a fresh device or [`Session::from_json`] to restore
/// its persisted state.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Session {
    pub device_id: String,
    pub cookies: BTreeMap<String, String>,
    pub csrf: Option<String>,
    pub nmtid: Option<String>,
    pub xeapi: Option<XeapiState>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    cookie_expires_at: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct XeapiState {
    pub server_key: XeapiServerKey,
    pub session_id: Option<String>,
    /// 16-byte session key handed out as `x-encr-sskey`.
    pub session_key: Option<[u8; 16]>,
}

impl Session {
    pub(crate) fn same_identity(&self, other: &Self) -> bool {
        self.device_id == other.device_id
            && self.device_ids_at(None) == other.device_ids_at(None)
            && IDENTITY_COOKIES
                .into_iter()
                .all(|name| self.cookies.get(name) == other.cookies.get(name))
    }

    fn identity_at(&self, now_ms: u64) -> [Option<&str>; 2] {
        IDENTITY_COOKIES.map(|name| self.cookie_at(name, now_ms))
    }

    pub(crate) fn same_active_identity_at(&self, now: u64, origin: &Self, then: u64) -> bool {
        self.identity_at(now) == origin.identity_at(then)
            && self.device_ids_at(Some(now)) == origin.device_ids_at(Some(then))
    }

    // Desktop EAPI accepts deviceId. Desktop upload also accepts sDeviceId.
    fn device_ids_at(&self, now: Option<u64>) -> [&str; 2] {
        let read = |name: &str| match now {
            Some(now) => self.cookie_at(name, now),
            None => self
                .cookies
                .get(name)
                .map(String::as_str)
                .filter(|s| !s.is_empty()),
        };
        let primary = read("deviceId");
        [
            primary.unwrap_or(&self.device_id),
            primary
                .or_else(|| read("sDeviceId"))
                .unwrap_or(&self.device_id),
        ]
    }

    /// Merge the changes between `base` and `updated` into `self`.
    ///
    /// Only fields that differ between the two snapshots are applied, so a
    /// concurrent response that touched other cookies is preserved.
    pub(crate) fn merge_changes(&mut self, base: &Self, updated: &Self) {
        let names: std::collections::BTreeSet<&str> = base
            .cookies
            .keys()
            .chain(updated.cookies.keys())
            .map(String::as_str)
            .chain(["NMTID", "__csrf"])
            .collect();
        for name in names {
            let base_value = base.cookies.get(name);
            let updated_value = updated.cookies.get(name);
            let base_expiry = base.cookie_expires_at.get(name);
            let updated_expiry = updated.cookie_expires_at.get(name);
            let cookie_unchanged = base_value == updated_value && base_expiry == updated_expiry;
            match name {
                "NMTID" => {
                    if cookie_unchanged && base.nmtid == updated.nmtid {
                        continue;
                    }
                    // A local fallback may replace only the exact cookie and deadline it observed.
                    if updated_value.is_none()
                        && updated.nmtid.is_some()
                        && (self.nmtid != base.nmtid
                            || self.cookies.get(name) != base_value
                            || self.cookie_expires_at.get(name) != base_expiry)
                    {
                        continue;
                    }
                    self.nmtid.clone_from(&updated.nmtid);
                }
                "__csrf" => {
                    if cookie_unchanged && base.csrf == updated.csrf {
                        continue;
                    }
                    self.csrf.clone_from(&updated.csrf);
                }
                _ if cookie_unchanged => continue,
                _ => {}
            }
            match updated_value {
                Some(value) => {
                    self.cookies.insert(name.to_owned(), value.clone());
                }
                None => {
                    self.cookies.remove(name);
                }
            }
            match updated_expiry {
                Some(expires) => {
                    self.cookie_expires_at.insert(name.to_owned(), *expires);
                }
                None => {
                    self.cookie_expires_at.remove(name);
                }
            }
        }

        if base.xeapi != updated.xeapi {
            if self.xeapi == base.xeapi {
                self.xeapi.clone_from(&updated.xeapi);
            } else if let (Some(before), Some(after), Some(current)) =
                (&base.xeapi, &updated.xeapi, &mut self.xeapi)
                && before.server_key == current.server_key
            {
                if before.server_key != after.server_key {
                    current.server_key.clone_from(&after.server_key);
                }
                if before.session_id != after.session_id {
                    current.session_id.clone_from(&after.session_id);
                }
                if before.session_key != after.session_key {
                    current.session_key = after.session_key;
                }
            }
        }
        if base.device_id != updated.device_id && self.device_id == base.device_id {
            self.device_id = updated.device_id.clone();
        }
    }

    pub fn new(device_id: impl Into<String>) -> Self {
        Self {
            device_id: device_id.into(),
            cookies: BTreeMap::new(),
            csrf: None,
            nmtid: None,
            xeapi: None,
            cookie_expires_at: BTreeMap::new(),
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

    /// Check for an unexpired account or anonymous identity.
    pub fn has_identity(&self) -> bool {
        self.has_identity_at(SystemClock.now_ms())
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
        self.ensure_nmtid_placeholder_at(rng, SystemClock.now_ms());
    }

    pub(crate) fn ensure_nmtid_placeholder_at(&mut self, rng: &dyn Rng, now_ms: u64) {
        if self.nmtid_at(now_ms).is_some() {
            return;
        }
        const ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
        let mut bytes = [0u8; 19];
        rng.fill(&mut bytes);
        let suffix: String = bytes
            .iter()
            .map(|byte| ALPHABET[*byte as usize % ALPHABET.len()] as char)
            .collect();
        self.remove_cookie("NMTID");
        self.nmtid = Some(format!("00O{suffix}"));
    }

    pub fn music_u(&self) -> Option<&str> {
        let now_ms = SystemClock.now_ms();
        IDENTITY_COOKIES
            .iter()
            .find_map(|name| self.cookie_at(name, now_ms))
    }

    /// Check for an unexpired identity at the given time in Unix milliseconds.
    pub fn has_identity_at(&self, now_ms: u64) -> bool {
        IDENTITY_COOKIES
            .iter()
            .any(|name| self.cookie_at(name, now_ms).is_some())
    }

    /// Return a nonempty cookie valid at the given time in Unix milliseconds.
    pub fn cookie_at(&self, name: &str, now_ms: u64) -> Option<&str> {
        if self.is_expired(name, now_ms) {
            return None;
        }
        self.cookies
            .get(name)
            .map(String::as_str)
            .filter(|value| !value.is_empty())
    }

    /// The effective NMTID at the given time in Unix milliseconds.
    pub fn nmtid_at(&self, now_ms: u64) -> Option<&str> {
        if self.is_expired("NMTID", now_ms) {
            return None;
        }
        self.nmtid
            .as_deref()
            .filter(|value| !value.is_empty())
            .or_else(|| self.cookie_at("NMTID", now_ms))
    }

    /// The effective CSRF token at the given time in Unix milliseconds.
    pub fn csrf_at(&self, now_ms: u64) -> Option<&str> {
        if self.is_expired("__csrf", now_ms) {
            return None;
        }
        self.csrf
            .as_deref()
            .filter(|value| !value.is_empty())
            .or_else(|| self.cookie_at("__csrf", now_ms))
    }

    /// Set a session cookie without an expiry deadline.
    pub fn set_cookie(&mut self, name: impl Into<String>, value: impl Into<String>) {
        let name = name.into();
        let value = value.into();
        if value.is_empty() && clears_on_empty(&name) {
            self.remove_cookie(&name);
            return;
        }
        self.cookie_expires_at.remove(&name);
        if name == "__csrf" {
            self.csrf = Some(value.clone());
        }
        if name == "NMTID" {
            self.nmtid = Some(value.clone());
        }
        self.cookies.insert(name, value);
    }

    fn remove_cookie(&mut self, name: &str) {
        self.cookies.remove(name);
        self.cookie_expires_at.remove(name);
        match name {
            "__csrf" => self.csrf = None,
            "NMTID" => self.nmtid = None,
            _ => {}
        }
    }

    fn is_expired(&self, name: &str, now_ms: u64) -> bool {
        self.cookie_expires_at
            .get(name)
            .is_some_and(|expires| *expires <= now_ms)
    }

    /// Cookie header in the shape the official clients send: user cookies plus
    /// the fingerprint fields the web/app clients always add.
    pub fn cookie_header(&self, profile: &Profile) -> String {
        self.cookie_header_at(profile, SystemClock.now_ms())
    }

    pub(crate) fn cookie_header_at(&self, profile: &Profile, now_ms: u64) -> String {
        self.cookie_header_at_with(profile, now_ms, false)
    }

    pub(crate) fn cookie_header_at_without_app_cookies(
        &self,
        profile: &Profile,
        now_ms: u64,
    ) -> String {
        self.cookie_header_at_with(profile, now_ms, true)
    }

    fn cookie_header_at_with(
        &self,
        profile: &Profile,
        now_ms: u64,
        strip_app_cookies: bool,
    ) -> String {
        let mut pairs: Vec<(&str, &str)> = self
            .cookies
            .iter()
            .filter(|(name, value)| {
                name.as_str() != "NMTID"
                    && !self.is_expired(name, now_ms)
                    && !(value.is_empty() && clears_on_empty(name))
                    && !(strip_app_cookies && APP_DEVICE_COOKIE_KEYS.contains(&name.as_str()))
            })
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();

        let defaults: &[(&str, &str)] = if strip_app_cookies {
            &[("__remember_me", "true")]
        } else {
            &[
                ("__remember_me", "true"),
                ("os", profile.os),
                ("appver", profile.appver),
                ("channel", profile.channel),
                ("deviceId", self.device_id.as_str()),
            ]
        };
        for (name, value) in defaults.iter().copied() {
            if !pairs.iter().any(|(cookie, _)| *cookie == name) {
                pairs.push((name, value));
            }
        }
        if let Some(nmtid) = self.nmtid_at(now_ms) {
            pairs.push(("NMTID", nmtid));
        }

        pairs
            .into_iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// Apply `Set-Cookie` values and expiry deadlines to the NCM session.
    pub fn merge_set_cookie(&mut self, headers: &HeaderMap) {
        self.merge_set_cookie_at(headers, SystemClock.now_ms());
    }

    pub(crate) fn merge_set_cookie_at(&mut self, headers: &HeaderMap, now_ms: u64) {
        for (name, value, attributes) in set_cookie_fields(headers) {
            let expires = cookie_expiry(attributes, now_ms);
            if expires.is_some_and(|expires| expires <= now_ms)
                || (value.is_empty() && clears_on_empty(name))
            {
                self.remove_cookie(name);
                continue;
            }
            self.set_cookie(name, value);
            if let Some(expires) = expires {
                self.cookie_expires_at.insert(name.to_owned(), expires);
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
        if let Some(nmtid) = header_str(headers, "x-nmtid").filter(|value| !value.is_empty()) {
            self.set_cookie("NMTID", nmtid);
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

fn clears_on_empty(name: &str) -> bool {
    IDENTITY_COOKIES.contains(&name) || matches!(name, "__csrf" | "NMTID")
}

pub(crate) fn set_cookie_fields(
    headers: &HeaderMap,
) -> impl Iterator<Item = (&str, &str, std::str::Split<'_, char>)> {
    headers
        .get_all(http::header::SET_COOKIE)
        .into_iter()
        .filter_map(|value| {
            let mut fields = value.to_str().ok()?.split(';');
            let (name, value) = fields.next()?.split_once('=')?;
            let name = name.trim();
            (!name.is_empty()).then_some((name, value.trim(), fields))
        })
}

fn cookie_expiry<'a>(attributes: impl Iterator<Item = &'a str>, now_ms: u64) -> Option<u64> {
    let mut max_age = None;
    let mut expires = None;
    for (name, value) in attributes.filter_map(|attribute| attribute.trim().split_once('=')) {
        let name = name.trim();
        let value = value.trim();
        if name.eq_ignore_ascii_case("Max-Age") {
            if let Ok(seconds) = value.parse::<i64>() {
                max_age = Some(seconds);
            }
        } else if name.eq_ignore_ascii_case("Expires")
            && let Ok(time) = httpdate::parse_http_date(value)
                .or_else(|_| httpdate::parse_http_date(&value.replace('-', " ")))
        {
            expires = Some(
                time.duration_since(UNIX_EPOCH)
                    .map_or(0, |duration| duration.as_secs().saturating_mul(1000)),
            );
        }
    }
    max_age
        .map(|seconds| now_ms.saturating_add((seconds.max(0) as u64).saturating_mul(1000)))
        .or(expires)
}

fn header_str<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

fn decode_session_key(raw: &str) -> Option<[u8; 16]> {
    if let Ok(bytes) = hex::decode(raw)
        && bytes.len() >= 16
    {
        return bytes[..16].try_into().ok();
    }
    if let Ok(bytes) = STANDARD.decode(raw)
        && bytes.len() >= 16
    {
        return bytes[..16].try_into().ok();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echoing_the_same_device_id_keeps_the_original_identity() {
        let origin = Session::new("device");
        let mut current = origin.clone();
        for name in ["sDeviceId", "deviceId"] {
            current.set_cookie(name, "device");
            assert!(current.same_identity(&origin));
            assert!(current.same_active_identity_at(2, &origin, 1));
        }
        current.set_cookie("deviceId", "other");
        assert!(!current.same_identity(&origin));
        assert!(!current.same_active_identity_at(2, &origin, 1));
    }

    #[test]
    fn csrf_renewal_commits_the_cookie_token_and_deadline_together() {
        let now = 1_000;
        let mut base = Session::new("device");
        base.set_cookie("__csrf", "first");
        let store = crate::SessionStore::new(base.clone());
        let epoch = store.epoch();

        let mut rotation = base.clone();
        rotation.set_cookie("__csrf", "second");
        store.commit(&base, &rotation, epoch);
        let mut renewal = base.clone();
        let mut headers = HeaderMap::new();
        headers.insert(
            http::header::SET_COOKIE,
            "__csrf=first; Max-Age=2".parse().unwrap(),
        );
        renewal.merge_set_cookie_at(&headers, now);

        let state = store.commit(&base, &renewal, epoch);
        assert_eq!(state.cookie_at("__csrf", now + 1_999), Some("first"));
        assert_eq!(state.csrf_at(now + 1_999), Some("first"));
        assert!(state.cookie_at("__csrf", now + 2_000).is_none());
        assert!(state.csrf_at(now + 2_000).is_none());
    }

    #[test]
    fn committing_a_local_nmtid_and_a_server_renewal_preserves_the_cookie_deadline() {
        struct ZeroRng;
        impl Rng for ZeroRng {
            fn fill(&self, bytes: &mut [u8]) {
                bytes.fill(0);
            }
        }

        let now = 1_000;
        let mut base = Session::new("device");
        let mut headers = HeaderMap::new();
        headers.insert(
            http::header::SET_COOKIE,
            "NMTID=server; Max-Age=1".parse().unwrap(),
        );
        base.merge_set_cookie_at(&headers, now);
        let mut fallback = base.clone();
        fallback.ensure_nmtid_placeholder_at(&ZeroRng, now + 1_000);
        let mut renewal = base.clone();
        headers.insert(
            http::header::SET_COOKIE,
            "NMTID=server; Max-Age=5".parse().unwrap(),
        );
        renewal.merge_set_cookie_at(&headers, now + 1_000);

        for (first, second) in [(&fallback, &renewal), (&renewal, &fallback)] {
            let store = crate::SessionStore::new(base.clone());
            let epoch = store.epoch();
            store.commit(&base, first, epoch);
            let state = store.commit(&base, second, epoch);
            assert_eq!(state.cookies["NMTID"], "server");
            assert_eq!(state.nmtid.as_deref(), Some("server"));
            assert_eq!(state.nmtid_at(now + 5_999), Some("server"));
            assert!(state.nmtid_at(now + 6_000).is_none());
        }
    }

    #[test]
    fn committing_a_new_xeapi_key_preserves_a_concurrent_session_id() {
        let mut base = Session::new("device");
        let server_key = XeapiServerKey {
            public_key: [7; 32],
            version: "first".into(),
            sk: "sk".into(),
        };
        base.set_xeapi(server_key.clone());
        let store = crate::SessionStore::new(base.clone());
        let epoch = store.epoch();
        let mut id = base.clone();
        id.xeapi.as_mut().unwrap().session_id = Some("rotated".into());
        store.commit(&base, &id, epoch);

        let mut key = base.clone();
        key.set_xeapi(XeapiServerKey {
            version: "second".into(),
            ..server_key
        });
        key.xeapi.as_mut().unwrap().session_key = Some([8; 16]);
        let committed = store.commit(&base, &key, epoch).xeapi.unwrap();
        assert_eq!(committed.server_key.version, "second");
        assert_eq!(committed.session_id.as_deref(), Some("rotated"));
        assert_eq!(committed.session_key, Some([8; 16]));
    }

    #[test]
    fn cookie_deadlines_survive_session_restore() {
        let mut session = Session::new("device");
        let now = 1_700_000_000_000;
        let mut headers = HeaderMap::new();
        headers.insert(
            http::header::SET_COOKIE,
            "MUSIC_U=account; Max-Age=2; Expires=Thu, 01 Jan 1970 00:00:00 GMT"
                .parse()
                .unwrap(),
        );
        session.merge_set_cookie_at(&headers, now);
        let session = Session::from_json(&session.to_json().unwrap()).unwrap();
        assert!(session.has_identity_at(now + 1_999));
        assert!(!session.has_identity_at(now + 2_000));
        assert!(
            !session
                .cookie_header_at(&Profile::pc(), now + 2_000)
                .contains("MUSIC_U")
        );
    }

    #[test]
    fn explicit_cookie_expiry_clears_identity_and_session_fields() {
        let mut session = Session::new("device");
        session.set_cookie("MUSIC_U", "account");
        session.set_cookie("NMTID", "tracking");
        session.set_cookie("__csrf", "csrf");
        let mut headers = HeaderMap::new();
        headers.append(
            http::header::SET_COOKIE,
            "MUSIC_U=deleted; Max-Age=0".parse().unwrap(),
        );
        headers.append(
            http::header::SET_COOKIE,
            "NMTID=tracking; Expires=Thu, 01 Jan 1970 00:00:00 GMT"
                .parse()
                .unwrap(),
        );
        headers.append(http::header::SET_COOKIE, "__csrf=; Path=/".parse().unwrap());
        session.merge_set_cookie_at(&headers, 1_700_000_000_000);
        assert!(!session.has_identity());
        assert!(session.nmtid.is_none());
        assert!(session.csrf.is_none());
    }

    #[test]
    fn legacy_session_exports_one_nmtid_and_skips_empty_credentials() {
        let session = Session::from_json(
            r#"{"device_id":"device","cookies":{"MUSIC_U":"","MUSIC_A":"anon","NMTID":"older"},"nmtid":"current"}"#,
        ).unwrap();
        let header = session.cookie_header(&Profile::pc());
        assert_eq!(session.music_u(), Some("anon"));
        assert_eq!(header.matches("NMTID=").count(), 1);
        assert!(header.contains("NMTID=current"));
        assert!(!header.contains("MUSIC_U="));
    }

    #[test]
    fn web_cookie_header_drops_app_device_fields() {
        let mut session = Session::new("device");
        session.set_cookie("MUSIC_U", "account");
        for (name, value) in [
            ("deviceId", "app-device"),
            ("os", "android"),
            ("appver", "9.9.9"),
            ("channel", "netease"),
            ("brand", "brand"),
        ] {
            session.set_cookie(name, value);
        }
        let now = 1_700_000_000_000;
        let header = session.cookie_header_at_without_app_cookies(&Profile::pc(), now);
        assert!(header.contains("MUSIC_U=account"));
        assert!(header.contains("__remember_me=true"));
        for name in ["deviceId=", "os=", "appver=", "channel=", "brand="] {
            assert!(!header.contains(name), "unexpected {name} in {header}");
        }
    }
}
