use std::borrow::Cow;
use std::collections::BTreeMap;

use http::HeaderMap;
use serde_json::Value;

use crate::envelope::EnvelopeRef;
use crate::error::Error;

/// Ordered wire fields supplied to an envelope.
///
/// JSON envelopes preserve each value's type. Form envelopes percent-encode
/// strings verbatim and render other values as compact JSON first.
pub type ParamsMap = BTreeMap<String, Value>;

/// A typed parameter set knows how to lower itself into the wire form.
pub trait RequestParams: Send + Sync {
    fn encode(&self) -> Result<ParamsMap, Error>;
}

impl<V: Clone + Into<Value> + Send + Sync> RequestParams for BTreeMap<String, V> {
    fn encode(&self) -> Result<ParamsMap, Error> {
        Ok(self
            .iter()
            .map(|(key, value)| (key.clone(), value.clone().into()))
            .collect())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnvelopeId {
    /// Plain `/api/...` form POST, no envelope.
    Plain,
    Weapi,
    Eapi,
    Xeapi,
}

impl EnvelopeId {
    pub fn as_str(self) -> &'static str {
        match self {
            EnvelopeId::Plain => "api",
            EnvelopeId::Weapi => "weapi",
            EnvelopeId::Eapi => "eapi",
            EnvelopeId::Xeapi => "xeapi",
        }
    }
}

/// Which official client shape an endpoint comes from. Metadata only: it picks
/// the runtime [`Profile`] for a call, it does not decide the crate layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Platform {
    Pc,
    Android,
    Web,
}

impl Platform {
    pub const fn as_str(self) -> &'static str {
        match self {
            Platform::Pc => "pc",
            Platform::Android => "android",
            Platform::Web => "web",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "pc" => Some(Platform::Pc),
            "android" => Some(Platform::Android),
            "web" => Some(Platform::Web),
            _ => None,
        }
    }
}

/// How the response body should be interpreted. Only shapes that actually
/// exist in the API corpus are represented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeKind {
    /// Parse JSON and judge success by `body.code`.
    Json,
    /// The result is the target of a 302; read the `Location` header.
    Redirect,
}

impl DecodeKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            DecodeKind::Json => "json",
            DecodeKind::Redirect => "redirect",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "json" => Some(DecodeKind::Json),
            "redirect" => Some(DecodeKind::Redirect),
            _ => None,
        }
    }
}

/// NetEase anti-cheat (易盾) requirement for one endpoint. The token is fetched
/// per request; v2 and v3 have completely different acquisition mechanisms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntiCheat {
    None,
    V2,
    V3,
}

impl AntiCheat {
    pub const fn as_str(self) -> &'static str {
        match self {
            AntiCheat::None => "none",
            AntiCheat::V2 => "v2",
            AntiCheat::V3 => "v3",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "none" | "" => Some(AntiCheat::None),
            "v2" => Some(AntiCheat::V2),
            "v3" => Some(AntiCheat::V3),
            _ => None,
        }
    }

    pub const fn is_required(self) -> bool {
        !matches!(self, AntiCheat::None)
    }
}

/// Everything the type-erased pipeline needs to send one call.
///
/// Typed builders fill this from associated constants; raw calls own their
/// strings. There is deliberately no broader "API metadata" struct: fields
/// without a runtime consumer live in the IR and generated docs instead.
#[derive(Debug, Clone)]
pub struct CallSpec {
    /// Stable identifier used in errors and logs (`"song.url.v1"`, `"raw"`).
    pub label: Cow<'static, str>,
    /// Logical NCM path, always `/api/...`.
    pub path: Cow<'static, str>,
    pub method: http::Method,
    /// `None` means "use the profile default" (raw calls).
    pub envelope: Option<EnvelopeRef>,
    /// `None` means "use the client's default platform" (raw calls).
    pub platform: Option<Platform>,
    pub params: ParamsMap,
    pub headers: HeaderMap,
    pub decode: DecodeKind,
    pub anti_cheat: AntiCheat,
    /// Safe to retry without changing observable behavior.
    pub idempotent: bool,
}

/// Host + fingerprint + default envelope for one client shape.
#[derive(Debug, Clone)]
pub struct Profile {
    pub name: &'static str,
    pub platform: Platform,
    pub os: &'static str,
    pub osver: &'static str,
    pub appver: &'static str,
    pub channel: &'static str,
    pub user_agent: &'static str,
    pub default_envelope: EnvelopeId,
    pub weapi_host: String,
    pub eapi_host: String,
    pub xeapi_host: String,
    pub plain_host: String,
}

impl Profile {
    pub fn pc() -> Self {
        Self {
            name: "pc",
            platform: Platform::Pc,
            os: "pc",
            osver: "Microsoft-Windows-10-Professional-build-19045-64bit",
            appver: "3.1.17.204417",
            channel: "netease",
            user_agent: "NeteaseMusic/3.1.17.204417.207476 (Windows 10; x64)",
            default_envelope: EnvelopeId::Eapi,
            weapi_host: "https://music.163.com".into(),
            eapi_host: "https://interfacepc.music.163.com".into(),
            xeapi_host: "https://interface3.music.163.com".into(),
            plain_host: "https://interface.music.163.com".into(),
        }
    }

    pub fn android() -> Self {
        Self {
            name: "android",
            platform: Platform::Android,
            os: "android",
            osver: "14",
            appver: "9.5.61",
            channel: "netease",
            user_agent: "NeteaseMusic/9.5.61.241129 (Android 14; Xiaomi 23127PN0CC)",
            default_envelope: EnvelopeId::Xeapi,
            weapi_host: "https://music.163.com".into(),
            eapi_host: "https://interfacepc.music.163.com".into(),
            xeapi_host: "https://interface3.music.163.com".into(),
            plain_host: "https://interface.music.163.com".into(),
        }
    }

    pub fn web() -> Self {
        Self {
            name: "web",
            platform: Platform::Web,
            os: "pc",
            osver: "Microsoft-Windows-10-Professional-build-19045-64bit",
            appver: "2.10.13",
            channel: "netease",
            user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
                         (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36",
            default_envelope: EnvelopeId::Weapi,
            weapi_host: "https://music.163.com".into(),
            eapi_host: "https://interfacepc.music.163.com".into(),
            xeapi_host: "https://interface3.music.163.com".into(),
            plain_host: "https://interface.music.163.com".into(),
        }
    }

    pub fn for_platform(platform: Platform) -> Self {
        match platform {
            Platform::Pc => Self::pc(),
            Platform::Android => Self::android(),
            Platform::Web => Self::web(),
        }
    }

    /// Point every envelope host at one origin. Used by tests and by users who
    /// front the upstream with their own proxy.
    pub fn with_base_url(mut self, base: impl Into<String>) -> Self {
        let base = base.into();
        let base = base.trim_end_matches('/').to_owned();
        self.weapi_host = base.clone();
        self.eapi_host = base.clone();
        self.xeapi_host = base.clone();
        self.plain_host = base;
        self
    }

    pub fn host(&self, envelope: EnvelopeId) -> &str {
        match envelope {
            EnvelopeId::Plain => &self.plain_host,
            EnvelopeId::Weapi => &self.weapi_host,
            EnvelopeId::Eapi => &self.eapi_host,
            EnvelopeId::Xeapi => &self.xeapi_host,
        }
    }
}

/// One runtime fingerprint per source platform, so a single client can call
/// PC, App and Web endpoints with the shape each endpoint expects.
#[derive(Debug, Clone)]
pub struct PlatformProfiles {
    pc: Profile,
    android: Profile,
    web: Profile,
}

impl Default for PlatformProfiles {
    fn default() -> Self {
        Self {
            pc: Profile::pc(),
            android: Profile::android(),
            web: Profile::web(),
        }
    }
}

impl PlatformProfiles {
    pub fn get(&self, platform: Platform) -> &Profile {
        match platform {
            Platform::Pc => &self.pc,
            Platform::Android => &self.android,
            Platform::Web => &self.web,
        }
    }

    pub fn get_mut(&mut self, platform: Platform) -> &mut Profile {
        match platform {
            Platform::Pc => &mut self.pc,
            Platform::Android => &mut self.android,
            Platform::Web => &mut self.web,
        }
    }

    pub fn set(&mut self, profile: Profile) {
        let platform = profile.platform;
        *self.get_mut(platform) = profile;
    }

    pub fn with_base_url(mut self, base: impl Into<String>) -> Self {
        let base = base.into();
        for platform in [Platform::Pc, Platform::Android, Platform::Web] {
            let profile = self.get_mut(platform);
            *profile = profile.clone().with_base_url(base.clone());
        }
        self
    }
}

/// Injectable clock: weapi request ids, timestamps and cache busting all read it.
pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
}

/// Injectable RNG: deterministic tests for weapi `secretKey`, xeapi nonces, etc.
pub trait Rng: Send + Sync {
    fn fill(&self, buf: &mut [u8]);
}

#[derive(Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }
}

#[derive(Debug, Default)]
pub struct OsRngImpl;

impl Rng for OsRngImpl {
    fn fill(&self, buf: &mut [u8]) {
        use rand::RngCore;
        rand::rngs::OsRng.fill_bytes(buf);
    }
}

/// Supplies 易盾 tokens. v3 is plain HTTP and can be implemented by the crate;
/// v2 needs a browser JS runtime, so it must be supplied by the host (also the
/// natural UniFFI foreign-trait case).
pub trait AntiCheatProvider: Send + Sync {
    fn token(&self, kind: AntiCheat) -> Result<String, Error>;
}
