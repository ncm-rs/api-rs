use std::sync::{Arc, RwLock};

use bytes::Bytes;
use http::{HeaderMap, HeaderValue, Request};
use ncm_crypto::{XeapiSealInput, eapi_seal, weapi_seal_with_key, xeapi_seal};

use crate::error::Error;
use crate::session::Session;
use crate::types::{CallSpec, Clock, EnvelopeId, Profile, Rng};
use crate::util::{encode_form, urlencode};

/// Everything an envelope may read while sealing or opening one request.
pub struct CallContext<'a> {
    pub profile: &'a Profile,
    /// Snapshot of the session that owns this request.
    pub session: &'a RwLock<Session>,
    pub clock: &'a dyn Clock,
    pub rng: &'a dyn Rng,
}

/// Envelope-level result: the body is decrypted, but not yet interpreted.
#[derive(Debug, Clone)]
pub struct DecodedBody {
    pub status: http::StatusCode,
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
    }
}

pub fn resolve(spec: &CallSpec, profile: &Profile) -> Arc<dyn Envelope> {
    match &spec.envelope {
        Some(EnvelopeRef::Custom(env)) => env.clone(),
        Some(EnvelopeRef::Id(id)) => builtin(*id),
        None => builtin(profile.default_envelope),
    }
}

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

fn endpoint(host: &str, prefix: &str, path: &str) -> String {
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

fn base_headers(ctx: &CallContext<'_>) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        http::header::USER_AGENT,
        HeaderValue::from_str(ctx.profile.user_agent).unwrap_or(HeaderValue::from_static("")),
    );
    let session = ctx.session.read().expect("session lock");
    headers.insert(
        http::header::COOKIE,
        HeaderValue::from_str(&session.cookie_header_at(ctx.profile, ctx.clock.now_ms()))
            .unwrap_or(HeaderValue::from_static("")),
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

// ---------------------------------------------------------------------------
// Plain `/api/...`
// ---------------------------------------------------------------------------

pub struct PlainEnvelope;

impl Envelope for PlainEnvelope {
    fn id(&self) -> EnvelopeId {
        EnvelopeId::Plain
    }

    fn seal(&self, spec: &CallSpec, ctx: &CallContext<'_>) -> Result<Request<Bytes>, Error> {
        let mut headers = base_headers(ctx);
        headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded;charset=utf-8"),
        );
        let url = format!("{}{}", ctx.profile.plain_host, spec.path);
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

// ---------------------------------------------------------------------------
// weapi
// ---------------------------------------------------------------------------

pub struct WeapiEnvelope;

impl Envelope for WeapiEnvelope {
    fn id(&self) -> EnvelopeId {
        EnvelopeId::Weapi
    }

    fn seal(&self, spec: &CallSpec, ctx: &CallContext<'_>) -> Result<Request<Bytes>, Error> {
        let mut data = serde_json::Map::new();
        let session = ctx.session.read().expect("session lock");
        data.insert(
            "csrf_token".into(),
            session
                .csrf_at(ctx.clock.now_ms())
                .unwrap_or_default()
                .into(),
        );
        drop(session);
        for (k, v) in &spec.params {
            data.insert(k.clone(), serde_json::Value::String(v.clone()));
        }
        let json = serde_json::to_string(&data)?;
        let sealed = weapi_seal_with_key(&json, &random_secret_key(ctx))?;

        let body = format!(
            "params={}&encSecKey={}",
            urlencode(&sealed.params),
            urlencode(&sealed.enc_sec_key)
        );
        let mut headers = base_headers(ctx);
        headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded;charset=utf-8"),
        );
        headers.insert(
            http::header::REFERER,
            HeaderValue::from_static("https://music.163.com"),
        );
        let url = endpoint(&ctx.profile.weapi_host, "weapi", &spec.path);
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

// ---------------------------------------------------------------------------
// eapi
// ---------------------------------------------------------------------------

pub struct EapiEnvelope;

impl EapiEnvelope {
    fn header_json(&self, ctx: &CallContext<'_>) -> serde_json::Value {
        let session = ctx.session.read().expect("session lock");
        let now = ctx.clock.now_ms();
        let request_id = format!("{now}_{:04}", now % 10_000);
        let mut header = serde_json::Map::new();
        header.insert("osver".into(), ctx.profile.osver.into());
        header.insert("deviceId".into(), session.device_id.clone().into());
        header.insert("os".into(), ctx.profile.os.into());
        header.insert("appver".into(), ctx.profile.appver.into());
        header.insert("versioncode".into(), "140".into());
        header.insert("mobilename".into(), "".into());
        header.insert("buildver".into(), (now / 1000).to_string().into());
        header.insert("resolution".into(), "1920x1080".into());
        header.insert(
            "__csrf".into(),
            session.csrf_at(now).unwrap_or_default().into(),
        );
        header.insert("channel".into(), ctx.profile.channel.into());
        header.insert("requestId".into(), request_id.into());
        if let Some(v) = session.cookie_at("MUSIC_U", now) {
            header.insert("MUSIC_U".into(), v.into());
        }
        if let Some(v) = session.cookie_at("MUSIC_A", now) {
            header.insert("MUSIC_A".into(), v.into());
        }
        if let Some(v) = session.nmtid_at(now) {
            header.insert("NMTID".into(), v.into());
        }
        serde_json::Value::Object(header)
    }
}

impl Envelope for EapiEnvelope {
    fn id(&self) -> EnvelopeId {
        EnvelopeId::Eapi
    }

    fn seal(&self, spec: &CallSpec, ctx: &CallContext<'_>) -> Result<Request<Bytes>, Error> {
        let mut data = serde_json::Map::new();
        data.insert("header".into(), self.header_json(ctx));
        for (k, v) in &spec.params {
            data.insert(k.clone(), serde_json::Value::String(v.clone()));
        }
        let json = serde_json::to_string(&data)?;
        let params = eapi_seal(&spec.path, &json)?;

        let mut headers = base_headers(ctx);
        headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded;charset=utf-8"),
        );
        let url = endpoint(&ctx.profile.eapi_host, "eapi", &spec.path);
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

// ---------------------------------------------------------------------------
// xeapi
// ---------------------------------------------------------------------------

pub struct XeapiEnvelope;

impl XeapiEnvelope {
    fn extra_headers(&self, ctx: &CallContext<'_>) -> HeaderMap {
        let session = ctx.session.read().expect("session lock");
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
        let session = ctx.session.read().expect("session lock");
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
        drop(session);

        let body = format!(
            "C={}&S={}&R={}",
            urlencode(&sealed.c),
            urlencode(&sealed.s),
            urlencode(&sealed.r)
        );
        let mut headers = self.extra_headers(ctx);
        let base = base_headers(ctx);
        for (name, value) in base.iter() {
            headers.entry(name).or_insert_with(|| value.clone());
        }
        if let Some(id) = session_id {
            headers.insert(
                "x-encr-ssid",
                HeaderValue::from_str(&id).unwrap_or(HeaderValue::from_static("")),
            );
        }

        let url = endpoint(&ctx.profile.xeapi_host, "xeapi", &spec.path);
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
