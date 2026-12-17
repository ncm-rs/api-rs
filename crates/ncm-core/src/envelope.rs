use std::collections::BTreeMap;
use std::sync::Arc;

use bytes::Bytes;
use http::{HeaderMap, HeaderValue, Request};
use ncm_crypto::{XeapiSealInput, eapi_seal, weapi_seal_with_key, xeapi_seal};

use crate::error::Error;
use crate::session::Session;
use crate::types::{CallSpec, Clock, EnvelopeId, OSX_EAPI_USER_AGENT, Platform, Profile, Rng};
use crate::util::{encode_form, encode_uri_component, urlencode};

#[cfg(feature = "ncbl")]
mod ncbl;
#[cfg(feature = "ncbl")]
pub use ncbl::NcblEnvelope;

/// Everything an envelope may read while sealing or opening one request.
pub struct CallContext<'a> {
    pub profile: &'a Profile,
    /// Snapshot of the session that owns this request.
    pub session: &'a Session,
    pub clock: &'a dyn Clock,
    pub rng: &'a dyn Rng,
}

/// Envelope-level result: the body is decrypted, but not yet interpreted.
#[derive(Debug, Clone)]
pub struct DecodedBody {
    pub status: http::StatusCode,
    /// Original HTTP headers, including the encoding and length of the wire body.
    pub headers: HeaderMap,
    pub body: Bytes,
}

#[derive(Clone)]
pub enum EnvelopeRef {
    Id(EnvelopeId),
    Custom(Arc<dyn Envelope>),
}

impl std::fmt::Debug for EnvelopeRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnvelopeRef::Id(id) => write!(f, "EnvelopeRef::Id({})", id.as_str()),
            EnvelopeRef::Custom(env) => write!(f, "EnvelopeRef::Custom({})", env.id().as_str()),
        }
    }
}

/// Turns a `CallSpec` into an HTTP request, and turns the raw response back into
/// plaintext bytes. Host, path prefix, body transform, headers and decryption
/// all live here — which is why an envelope override is a legitimate,
/// self-contained operation rather than a crypto swap.
///
/// Interpreting the bytes (JSON, redirect, ...) is [`crate::DecodeKind`]'s job.
pub trait Envelope: Send + Sync + 'static {
    fn id(&self) -> EnvelopeId;
    fn seal(&self, spec: &CallSpec, ctx: &CallContext<'_>) -> Result<Request<Bytes>, Error>;
    fn open(
        &self,
        response: http::Response<Bytes>,
        ctx: &CallContext<'_>,
    ) -> Result<DecodedBody, Error>;
}

pub fn builtin(id: EnvelopeId) -> Arc<dyn Envelope> {
    match id {
        EnvelopeId::Plain => Arc::new(PlainEnvelope),
        EnvelopeId::Weapi => Arc::new(WeapiEnvelope),
        EnvelopeId::Eapi => Arc::new(EapiEnvelope),
        EnvelopeId::Xeapi => Arc::new(XeapiEnvelope),
        #[cfg(feature = "ncbl")]
        EnvelopeId::Ncbl => Arc::new(NcblEnvelope),
    }
}

pub fn resolve(spec: &CallSpec, profile: &Profile) -> Arc<dyn Envelope> {
    match &spec.envelope {
        Some(EnvelopeRef::Custom(env)) => env.clone(),
        Some(EnvelopeRef::Id(id)) => builtin(*id),
        None => builtin(profile.default_envelope),
    }
}

// region: Shared helpers

fn endpoint(host: &str, prefix: &str, path: &str) -> String {
    let host = host.trim_end_matches('/');
    let suffix = path
        .strip_prefix("/api/")
        .or_else(|| path.strip_prefix('/'))
        .unwrap_or(path);
    if prefix.is_empty() {
        format!("{host}{path}")
    } else {
        format!("{host}/{prefix}/{suffix}")
    }
}

fn base_headers(spec: &CallSpec, ctx: &CallContext<'_>) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        http::header::USER_AGENT,
        HeaderValue::from_str(ctx.profile.user_agent).unwrap_or(HeaderValue::from_static("")),
    );
    let cookie = if spec.cookie_overrides.is_empty() && !spec.strip_app_cookies {
        ctx.session
            .cookie_header_at(ctx.profile, ctx.clock.now_ms())
    } else {
        let mut session = ctx.session.clone();
        for (name, value) in &spec.cookie_overrides {
            session.set_cookie(name, value);
        }
        if spec.strip_app_cookies {
            session.cookie_header_at_without_app_cookies(ctx.profile, ctx.clock.now_ms())
        } else {
            session.cookie_header_at(ctx.profile, ctx.clock.now_ms())
        }
    };
    headers.insert(
        http::header::COOKIE,
        HeaderValue::from_str(&cookie).unwrap_or(HeaderValue::from_static("")),
    );
    headers
}

fn random_bytes<const N: usize>(ctx: &CallContext<'_>) -> [u8; N] {
    let mut out = [0u8; N];
    ctx.rng.fill(&mut out);
    out
}

const BASE62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

fn random_secret_key(ctx: &CallContext<'_>) -> [u8; 16] {
    let mut out = [0u8; 16];
    let bytes = random_bytes::<16>(ctx);
    for (slot, byte) in out.iter_mut().zip(bytes.iter()) {
        *slot = BASE62[(*byte as usize) % BASE62.len()];
    }
    out
}

fn request(
    method: http::Method,
    url: String,
    headers: HeaderMap,
    body: String,
) -> Result<Request<Bytes>, Error> {
    let mut builder = Request::builder().method(method).uri(url);
    for (name, value) in headers.iter() {
        builder = builder.header(name, value);
    }
    Ok(builder.body(Bytes::from(body))?)
}

/// Decrypt an e_r / xeapi style body. Plain JSON is returned untouched and empty
/// bodies (redirect / 204) pass through, so the decode step can decide.
fn body_or_decrypted(body: Bytes) -> Result<Bytes, Error> {
    if body.is_empty() {
        return Ok(body);
    }
    let text = String::from_utf8_lossy(&body);
    let trimmed = text.trim();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        return Ok(body);
    }
    match ncm_crypto::eapi_decrypt_body(trimmed) {
        Ok(plain) => Ok(Bytes::from(plain)),
        Err(
            error @ (ncm_crypto::CryptoError::Gzip(_)
            | ncm_crypto::CryptoError::ResponseTooLarge { .. }),
        ) => Err(error.into()),
        Err(_) => Ok(body),
    }
}

fn split_response(response: http::Response<Bytes>, body: Bytes) -> DecodedBody {
    let (parts, _) = response.into_parts();
    DecodedBody {
        status: parts.status,
        headers: parts.headers,
        body,
    }
}

// endregion

// region: Plain `/api/...`

pub struct PlainEnvelope;

impl Envelope for PlainEnvelope {
    fn id(&self) -> EnvelopeId {
        EnvelopeId::Plain
    }

    fn seal(&self, spec: &CallSpec, ctx: &CallContext<'_>) -> Result<Request<Bytes>, Error> {
        let mut headers = base_headers(spec, ctx);
        headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded;charset=utf-8"),
        );
        let url = endpoint(spec.host.resolve(ctx.profile, self.id()), "", &spec.path);
        request(spec.method.clone(), url, headers, encode_form(&spec.params))
    }

    fn open(
        &self,
        response: http::Response<Bytes>,
        _ctx: &CallContext<'_>,
    ) -> Result<DecodedBody, Error> {
        let body = response.body().clone();
        Ok(split_response(response, body))
    }
}

// endregion

// region: weapi

pub struct WeapiEnvelope;

impl Envelope for WeapiEnvelope {
    fn id(&self) -> EnvelopeId {
        EnvelopeId::Weapi
    }

    fn seal(&self, spec: &CallSpec, ctx: &CallContext<'_>) -> Result<Request<Bytes>, Error> {
        let mut data = serde_json::Map::new();
        let session = ctx.session;
        data.insert(
            "csrf_token".into(),
            session
                .csrf_at(ctx.clock.now_ms())
                .unwrap_or_default()
                .into(),
        );
        data.extend(
            spec.params
                .iter()
                .map(|(key, value)| (key.clone(), value.clone())),
        );
        let json = serde_json::to_string(&data)?;
        let sealed = weapi_seal_with_key(&json, &random_secret_key(ctx))?;

        let body = format!(
            "params={}&encSecKey={}",
            urlencode(&sealed.params),
            urlencode(&sealed.enc_sec_key)
        );
        let mut headers = base_headers(spec, ctx);
        headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded;charset=utf-8"),
        );
        headers.insert(
            http::header::REFERER,
            HeaderValue::from_static("https://music.163.com"),
        );
        let url = endpoint(
            spec.host.resolve(ctx.profile, self.id()),
            "weapi",
            &spec.path,
        );
        request(spec.method.clone(), url, headers, body)
    }

    fn open(
        &self,
        response: http::Response<Bytes>,
        _ctx: &CallContext<'_>,
    ) -> Result<DecodedBody, Error> {
        let body = body_or_decrypted(response.body().clone())?;
        Ok(split_response(response, body))
    }
}

// endregion

// region: eapi

pub struct EapiEnvelope;

impl EapiEnvelope {
    fn header_fields(&self, spec: &CallSpec, ctx: &CallContext<'_>) -> BTreeMap<String, String> {
        let session = ctx.session;
        let now = ctx.clock.now_ms();
        let profile = ctx.profile;
        // An imported session represents a cookie object. The macOS client supplies
        // defaults only for fields missing from that object.
        let imported = |key: &str| {
            if let Some(value) = spec.cookie_overrides.get(key) {
                Some(value.as_str())
            } else if profile.platform == Platform::Osx {
                session.cookie_at(key, now)
            } else {
                None
            }
        };
        let os = imported("os").unwrap_or(profile.os);
        let (osver, appver, channel) = if os == profile.os {
            (profile.osver, profile.appver, profile.channel)
        } else {
            match os {
                "android" => ("14", "8.20.20.231215173437", "xiaomi"),
                "linux" => ("Deepin 20.9", "1.2.1.0428", "netease"),
                "iphone" => ("16.2", "9.0.90", "distribution"),
                "osx" => ("15.5", "3.1.10.5100", "netease"),
                _ => (
                    "Microsoft-Windows-10-Professional-build-19045-64bit",
                    "3.1.17.204416",
                    "netease",
                ),
            }
        };
        let mut header = BTreeMap::from([
            (
                "osver".to_owned(),
                imported("osver").unwrap_or(osver).to_owned(),
            ),
            (
                "deviceId".to_owned(),
                imported("deviceId")
                    .unwrap_or(&session.device_id)
                    .to_owned(),
            ),
            ("os".to_owned(), os.to_owned()),
            (
                "appver".to_owned(),
                imported("appver").unwrap_or(appver).to_owned(),
            ),
            (
                "versioncode".to_owned(),
                imported("versioncode").unwrap_or("140").to_owned(),
            ),
            (
                "mobilename".to_owned(),
                imported("mobilename").unwrap_or("").to_owned(),
            ),
            (
                "buildver".to_owned(),
                imported("buildver").map_or_else(|| (now / 1000).to_string(), str::to_owned),
            ),
            (
                "resolution".to_owned(),
                imported("resolution").unwrap_or("1920x1080").to_owned(),
            ),
            (
                "__csrf".to_owned(),
                session.csrf_at(now).unwrap_or_default().to_owned(),
            ),
            (
                "channel".to_owned(),
                imported("channel").unwrap_or(channel).to_owned(),
            ),
            ("requestId".to_owned(), format!("{now}_{:04}", now % 10_000)),
        ]);
        if let Some(v) = session.cookie_at("MUSIC_U", now) {
            header.insert("MUSIC_U".into(), v.into());
        }
        if let Some(v) = session.cookie_at("MUSIC_A", now) {
            header.insert("MUSIC_A".into(), v.into());
        }
        if let Some(v) = session.nmtid_at(now) {
            header.insert("NMTID".into(), v.into());
        }
        for (name, value) in &spec.cookie_overrides {
            header.insert(name.clone(), value.clone());
        }
        header
    }
}

impl Envelope for EapiEnvelope {
    fn id(&self) -> EnvelopeId {
        EnvelopeId::Eapi
    }

    fn seal(&self, spec: &CallSpec, ctx: &CallContext<'_>) -> Result<Request<Bytes>, Error> {
        let header = self.header_fields(spec, ctx);
        let mut headers = if ctx.profile.platform == Platform::Osx {
            let mut headers = HeaderMap::new();
            let cookie = header
                .iter()
                .filter(|(name, _)| {
                    !spec.strip_app_cookies || !crate::session::is_app_device_cookie(name)
                })
                .map(|(name, value)| format!("{name}={}", encode_uri_component(value)))
                .collect::<Vec<_>>()
                .join("; ");
            let user_agent =
                if header["os"] != "osx" && ctx.profile.user_agent == OSX_EAPI_USER_AGENT {
                    "NeteaseMusic 9.0.90/5038 (iPhone; iOS 16.2; zh_CN)"
                } else {
                    ctx.profile.user_agent
                };
            headers.insert(
                http::header::COOKIE,
                HeaderValue::from_str(&cookie).map_err(http::Error::from)?,
            );
            headers.insert(
                http::header::USER_AGENT,
                HeaderValue::from_str(user_agent).map_err(http::Error::from)?,
            );
            headers
        } else {
            base_headers(spec, ctx)
        };
        let mut data = serde_json::Map::new();
        data.insert("header".into(), serde_json::to_value(header)?);
        data.extend(
            spec.params
                .iter()
                .map(|(key, value)| (key.clone(), value.clone())),
        );
        let json = serde_json::to_string(&data)?;
        let params = eapi_seal(&spec.path, &json)?;

        headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded;charset=utf-8"),
        );
        let url = endpoint(
            spec.host.resolve(ctx.profile, self.id()),
            "eapi",
            &spec.path,
        );
        request(
            spec.method.clone(),
            url,
            headers,
            format!("params={params}"),
        )
    }

    fn open(
        &self,
        response: http::Response<Bytes>,
        _ctx: &CallContext<'_>,
    ) -> Result<DecodedBody, Error> {
        let body = body_or_decrypted(response.body().clone())?;
        Ok(split_response(response, body))
    }
}

// endregion

// region: xeapi

pub struct XeapiEnvelope;

impl XeapiEnvelope {
    fn extra_headers(&self, ctx: &CallContext<'_>) -> HeaderMap {
        let session = ctx.session;
        let mut headers = HeaderMap::new();
        headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded;charset=utf-8"),
        );
        headers.insert("X-Client-Enc-State", HeaderValue::from_static("ENCRYPTED"));
        headers.insert("x-aeapi", HeaderValue::from_static("true"));
        if let Ok(v) = HeaderValue::from_str(&session.device_id) {
            headers.insert("x-deviceid", v.clone());
            headers.insert("x-sdeviceid", v);
        }
        headers.insert(
            "x-os",
            HeaderValue::from_str(ctx.profile.os).unwrap_or(HeaderValue::from_static("android")),
        );
        headers.insert(
            "x-osver",
            HeaderValue::from_str(ctx.profile.osver).unwrap_or(HeaderValue::from_static("14")),
        );
        headers.insert(
            "x-appver",
            HeaderValue::from_str(ctx.profile.appver).unwrap_or(HeaderValue::from_static("9.5.61")),
        );
        headers.insert(
            "x-buildver",
            HeaderValue::from_str(&ctx.clock.now_ms().to_string())
                .unwrap_or(HeaderValue::from_static("0")),
        );
        if let Some(music_u) = session.cookie_at("MUSIC_U", ctx.clock.now_ms())
            && let Ok(v) = HeaderValue::from_str(music_u)
        {
            headers.insert("x-music-u", v);
        }
        headers
    }
}

impl Envelope for XeapiEnvelope {
    fn id(&self) -> EnvelopeId {
        EnvelopeId::Xeapi
    }

    fn seal(&self, spec: &CallSpec, ctx: &CallContext<'_>) -> Result<Request<Bytes>, Error> {
        let session = ctx.session;
        let state = session.xeapi.as_ref().ok_or(Error::MissingXeapiKey)?;
        let dynamic_key = state.session_key.unwrap_or_else(|| random_bytes::<16>(ctx));
        let content = encode_form(&spec.params);
        let content_type = Some("application/x-www-form-urlencoded;charset=utf-8");
        let sealed = xeapi_seal(&XeapiSealInput {
            query_string: "",
            content: &content,
            content_type,
            method: None,
            server_key: &state.server_key,
            dynamic_key,
            session_id: state.session_id.as_deref(),
            os: ctx.profile.os,
        })?;
        let session_id = state.session_id.clone();

        let body = format!(
            "C={}&S={}&R={}",
            urlencode(&sealed.c),
            urlencode(&sealed.s),
            urlencode(&sealed.r)
        );
        let mut headers = self.extra_headers(ctx);
        let base = base_headers(spec, ctx);
        for (name, value) in base.iter() {
            headers.entry(name).or_insert_with(|| value.clone());
        }
        if let Some(id) = session_id {
            headers.insert(
                "x-encr-ssid",
                HeaderValue::from_str(&id).unwrap_or(HeaderValue::from_static("")),
            );
        }

        let url = endpoint(
            spec.host.resolve(ctx.profile, self.id()),
            "xeapi",
            &spec.path,
        );
        request(spec.method.clone(), url, headers, body)
    }

    fn open(
        &self,
        response: http::Response<Bytes>,
        _ctx: &CallContext<'_>,
    ) -> Result<DecodedBody, Error> {
        let raw = response.body().clone();
        let plain = ncm_crypto::xeapi_decrypt_response_bytes(&raw)?;
        Ok(split_response(response, Bytes::from(plain)))
    }
}

// endregion
