use std::borrow::Cow;
use std::sync::Arc;

use bytes::Bytes;
use http::{HeaderMap, HeaderValue, StatusCode};
use serde::de::DeserializeOwned;

use crate::envelope::{CallContext, DecodedBody, EnvelopeRef, resolve};
use crate::error::Error;
use crate::session::Session;
use crate::session_store::{SessionSnapshot, SessionStore};
use crate::transport::{DefaultTransport, Transport};
use crate::types::{
    AntiCheat, AntiCheatProvider, CallSpec, Clock, DecodeKind, EnvelopeId, OsRngImpl, ParamsMap,
    Platform, PlatformProfiles, Profile, Rng, SystemClock,
};
use crate::util::encode_form;

pub struct ClientInner {
    pub(crate) profiles: PlatformProfiles,
    pub(crate) default_platform: Platform,
    pub(crate) transport: Arc<dyn Transport>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) rng: Arc<dyn Rng>,
    pub(crate) anti_cheat: Option<Arc<dyn AntiCheatProvider>>,
}

/// Cheap, cloneable handle used by generated builders.
#[derive(Clone)]
pub struct ClientHandle(pub(crate) Arc<ClientInner>);

#[derive(Clone)]
pub struct Client {
    inner: Arc<ClientInner>,
}

pub struct ClientBuilder {
    profiles: PlatformProfiles,
    default_platform: Platform,
    transport: Option<Arc<dyn Transport>>,
    clock: Arc<dyn Clock>,
    rng: Arc<dyn Rng>,
    anti_cheat: Option<Arc<dyn AntiCheatProvider>>,
}

impl Client {
    /// All platform fingerprints are available; `default_platform` is only used
    /// for raw calls and for endpoints without platform metadata.
    pub fn builder() -> ClientBuilder {
        ClientBuilder {
            profiles: PlatformProfiles::default(),
            default_platform: Platform::Pc,
            transport: None,
            clock: Arc::new(SystemClock),
            rng: Arc::new(OsRngImpl),
            anti_cheat: None,
        }
    }

    /// Create a client with the default transport.
    ///
    /// The default transport supports HTTPS with the default features.
    pub fn new() -> Self {
        Self::builder().build()
    }

    /// Pick which fingerprint raw calls use by default.
    pub fn for_platform(platform: Platform) -> Self {
        Self::builder().default_platform(platform).build()
    }

    pub fn handle(&self) -> ClientHandle {
        ClientHandle(self.inner.clone())
    }

    /// Fingerprint used for raw calls (the default platform).
    pub fn profile(&self) -> &Profile {
        self.inner.profiles.get(self.inner.default_platform)
    }

    pub fn profile_for(&self, platform: Platform) -> &Profile {
        self.inner.profiles.get(platform)
    }

    pub fn default_platform(&self) -> Platform {
        self.inner.default_platform
    }

    pub fn profiles(&self) -> &PlatformProfiles {
        &self.inner.profiles
    }

    /// Create a fresh session with a random 52-hex `deviceId`.
    pub fn new_session(&self) -> Session {
        Session::new(Session::generate_device_id(&*self.inner.rng))
    }

    /// Current time from the client's injected clock.
    pub fn now_ms(&self) -> u64 {
        self.inner.clock.now_ms()
    }

    /// Explicitly perform the xeapi key exchange (normally automatic).
    pub async fn ensure_xeapi(&self, session: &mut Session) -> Result<(), Error> {
        self.handle().ensure_xeapi(session).await
    }

    /// Explicitly perform the xeapi key exchange for a shared session.
    pub async fn ensure_xeapi_store(&self, store: &SessionStore) -> Result<(), Error> {
        self.handle().ensure_xeapi_store(store).await
    }

    /// Call an endpoint that is not in the generated registry, reusing the full
    /// pipeline (cookies, device id, csrf, xeapi session, error normalisation).
    /// Opt in to NMTID retries with [`RawCall::idempotent`] for repeatable calls.
    pub fn raw(&self, path: impl Into<String>) -> RawCall {
        let path = path.into();
        let mut call = RawCall {
            client: self.handle(),
            path: path.clone(),
            method: http::Method::POST,
            params: ParamsMap::new(),
            envelope: None,
            headers: HeaderMap::new(),
            decode: DecodeKind::Json,
            anti_cheat: AntiCheat::None,
            idempotent: false,
            error: None,
        };
        if !path.starts_with("/api/") {
            call.error = Some(Error::Build(format!(
                "raw path must be a logical NCM path starting with /api/: {path:?}"
            )));
        }
        call
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientBuilder {
    pub fn default_platform(mut self, platform: Platform) -> Self {
        self.default_platform = platform;
        self
    }

    /// Replace the fingerprint for the platform the profile declares.
    pub fn profile(mut self, profile: Profile) -> Self {
        self.profiles.set(profile);
        self
    }

    /// Point every platform profile at one origin (tests, local proxy).
    pub fn base_url(mut self, base: impl Into<String>) -> Self {
        let base = base.into();
        for platform in [Platform::Pc, Platform::Android, Platform::Web] {
            let profile = self
                .profiles
                .get(platform)
                .clone()
                .with_base_url(base.clone());
            *self.profiles.get_mut(platform) = profile;
        }
        self
    }

    pub fn transport(mut self, transport: impl Transport) -> Self {
        self.transport = Some(Arc::new(transport));
        self
    }

    pub fn transport_arc(mut self, transport: Arc<dyn Transport>) -> Self {
        self.transport = Some(transport);
        self
    }

    pub fn clock(mut self, clock: impl Clock + 'static) -> Self {
        self.clock = Arc::new(clock);
        self
    }

    pub fn rng(mut self, rng: impl Rng + 'static) -> Self {
        self.rng = Arc::new(rng);
        self
    }

    /// Provider for 易盾 tokens. Needed by endpoints whose metadata says
    /// `anti_cheat = "v2" | "v3"`, unless the caller injects the header itself.
    pub fn anti_cheat_provider(mut self, provider: impl AntiCheatProvider + 'static) -> Self {
        self.anti_cheat = Some(Arc::new(provider));
        self
    }

    pub fn build(self) -> Client {
        let transport = self
            .transport
            .unwrap_or_else(|| Arc::new(DefaultTransport::default()));
        Client {
            inner: Arc::new(ClientInner {
                profiles: self.profiles,
                default_platform: self.default_platform,
                transport,
                clock: self.clock,
                rng: self.rng,
                anti_cheat: self.anti_cheat,
            }),
        }
    }
}

impl ClientHandle {
    pub fn now_ms(&self) -> u64 {
        self.0.clock.now_ms()
    }

    pub fn profile(&self) -> &Profile {
        self.0.profiles.get(self.0.default_platform)
    }

    pub fn profile_for(&self, platform: Platform) -> &Profile {
        self.0.profiles.get(platform)
    }

    pub fn client(&self) -> Client {
        Client {
            inner: self.0.clone(),
        }
    }

    /// Seal, send and decode one request against an explicit session.
    pub async fn send(
        &self,
        session: &mut Session,
        spec: CallSpec,
    ) -> Result<DecodedResponse, Error> {
        let inner = &self.0;
        let platform = spec.platform.unwrap_or(inner.default_platform);
        let profile = inner.profiles.get(platform);
        let effective_envelope = match &spec.envelope {
            Some(EnvelopeRef::Id(id)) => Some(*id),
            Some(EnvelopeRef::Custom(_)) => None,
            None => Some(profile.default_envelope),
        };
        if effective_envelope == Some(EnvelopeId::Xeapi) && session.xeapi.is_none() {
            self.ensure_xeapi(session).await?;
        }
        let envelope = resolve(&spec, profile);
        let is_eapi = envelope.id() == EnvelopeId::Eapi;
        let mut can_retry = is_eapi && spec.idempotent;

        loop {
            let ctx = CallContext {
                profile,
                session,
                clock: &*inner.clock,
                rng: &*inner.rng,
            };
            let sent_at = inner.clock.now_ms();
            let sent_nmtid = session.nmtid_at(sent_at).map(str::to_owned);
            let mut request = envelope.seal(&spec, &ctx)?;

            for (name, value) in spec.headers.iter() {
                request.headers_mut().insert(name.clone(), value.clone());
            }

            // 易盾 tokens are single-use and must be fetched per request. A caller
            // that already injected the header wins and skips the provider.
            if spec.anti_cheat.is_required() && !request.headers().contains_key("X-antiCheatToken")
            {
                let provider = inner
                    .anti_cheat
                    .as_ref()
                    .ok_or(Error::AntiCheatUnavailable)?;
                let token = provider.token(spec.anti_cheat)?;
                let value = HeaderValue::from_str(&token)
                    .map_err(|e| Error::Build(format!("anti-cheat token: {e}")))?;
                request.headers_mut().insert("X-antiCheatToken", value);
            }

            let response = inner.transport.execute(request).await?;
            let headers = response.headers().clone();
            let decoded = envelope
                .open(response, &ctx)
                .and_then(|body| decode_body(spec.decode, body));

            let now = inner.clock.now_ms();
            session.observe_headers(&headers);
            session.merge_set_cookie_at(&headers, now);
            let decoded = decoded?;

            if is_eapi {
                // A retry must carry a different NMTID within the same identity.
                let received_nmtid = session.nmtid_at(now).map(str::to_owned);
                if can_retry
                    && !decoded_ok(&decoded)
                    && received_nmtid.is_some()
                    && received_nmtid != sent_nmtid
                {
                    can_retry = false;
                    continue;
                }
                session.ensure_nmtid_placeholder_at(&*inner.rng, now);
            }
            return Ok(decoded);
        }
    }

    /// Typed convenience: decode `{code, data|result}` into `ApiResponse<T>`.
    pub async fn execute<T>(
        &self,
        session: &mut Session,
        spec: CallSpec,
    ) -> Result<ApiResponse<T>, Error>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let label = spec.label.clone();
        let decoded = self.send(session, spec).await?;
        let json = decoded.json.ok_or_else(|| {
            Error::Decode(format!(
                "{label}: response is not JSON (use execute_raw for redirect endpoints)"
            ))
        })?;
        ApiResponse::from_json(json)
    }

    /// Fetch and install the xeapi X25519 state from `/api/bsr/sk/get`.
    ///
    /// Idempotent: a session that already has state returns immediately. This is
    /// called automatically before any call whose effective envelope is xeapi.
    /// Seal, send and decode one request against a shared session store.
    ///
    /// Requests sharing a store may be in flight concurrently; only the
    /// response diff is committed. The xeapi handshake is single-flight.
    pub async fn send_store(
        &self,
        store: &SessionStore,
        spec: CallSpec,
    ) -> Result<DecodedResponse, Error> {
        let inner = &self.0;
        let platform = spec.platform.unwrap_or(inner.default_platform);
        let profile = inner.profiles.get(platform);
        let effective_envelope = match &spec.envelope {
            Some(EnvelopeRef::Id(id)) => Some(*id),
            Some(EnvelopeRef::Custom(_)) => None,
            None => Some(profile.default_envelope),
        };
        if effective_envelope == Some(EnvelopeId::Xeapi) && store.snapshot().state.xeapi.is_none() {
            self.ensure_xeapi_store(store).await?;
        }
        let envelope = resolve(&spec, profile);
        let is_eapi = envelope.id() == EnvelopeId::Eapi;
        let mut can_retry = is_eapi && spec.idempotent;
        let mut snapshot = store.snapshot();

        loop {
            let ctx = CallContext {
                profile,
                session: &snapshot.state,
                clock: &*inner.clock,
                rng: &*inner.rng,
            };
            let sent_at = inner.clock.now_ms();
            let sent_nmtid = snapshot.state.nmtid_at(sent_at).map(str::to_owned);
            let mut request = envelope.seal(&spec, &ctx)?;

            for (name, value) in spec.headers.iter() {
                request.headers_mut().insert(name.clone(), value.clone());
            }

            if spec.anti_cheat.is_required() && !request.headers().contains_key("X-antiCheatToken")
            {
                let provider = inner
                    .anti_cheat
                    .as_ref()
                    .ok_or(Error::AntiCheatUnavailable)?;
                let token = provider.token(spec.anti_cheat)?;
                let value = HeaderValue::from_str(&token)
                    .map_err(|e| Error::Build(format!("anti-cheat token: {e}")))?;
                request.headers_mut().insert("X-antiCheatToken", value);
            }

            let response = inner.transport.execute(request).await?;
            let headers = response.headers().clone();
            let decoded = envelope
                .open(response, &ctx)
                .and_then(|body| decode_body(spec.decode, body));

            let now = inner.clock.now_ms();
            let mut updated = snapshot.state.clone();
            updated.observe_headers(&headers);
            updated.merge_set_cookie_at(&headers, now);
            let decoded = decoded?;

            let mut retry = false;
            if is_eapi {
                let received_nmtid = updated.nmtid_at(now).map(str::to_owned);
                if can_retry
                    && !decoded_ok(&decoded)
                    && received_nmtid.is_some()
                    && received_nmtid != sent_nmtid
                {
                    retry = true;
                }
                updated.ensure_nmtid_placeholder_at(&*inner.rng, now);
            }

            let epoch = snapshot.epoch;
            let committed = store.commit(&snapshot.state, &updated, epoch);
            if retry && store.epoch() == epoch {
                can_retry = false;
                snapshot = SessionSnapshot {
                    state: committed,
                    epoch,
                };
                continue;
            }
            return Ok(decoded);
        }
    }

    /// Typed convenience over [`Self::send_store`].
    pub async fn execute_store<T>(
        &self,
        store: &SessionStore,
        spec: CallSpec,
    ) -> Result<ApiResponse<T>, Error>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let label = spec.label.clone();
        let decoded = self.send_store(store, spec).await?;
        let json = decoded.json.ok_or_else(|| {
            Error::Decode(format!(
                "{label}: response is not JSON (use execute_raw for redirect endpoints)"
            ))
        })?;
        ApiResponse::from_json(json)
    }

    pub async fn ensure_xeapi(&self, session: &mut Session) -> Result<(), Error> {
        if session.xeapi.is_some() {
            return Ok(());
        }
        *session = self.xeapi_handshake(session).await?;
        Ok(())
    }

    /// Ensure the xeapi key exists in a shared store, with a single handshake.
    pub async fn ensure_xeapi_store(&self, store: &SessionStore) -> Result<(), Error> {
        if store.snapshot().state.xeapi.is_some() {
            return Ok(());
        }
        let _guard = store.lock_xeapi().await;
        if store.snapshot().state.xeapi.is_some() {
            return Ok(());
        }
        let snapshot = store.snapshot();
        let updated = self.xeapi_handshake(&snapshot.state).await?;
        store.commit(&snapshot.state, &updated, snapshot.epoch);
        Ok(())
    }

    async fn xeapi_handshake(&self, session: &Session) -> Result<Session, Error> {
        let inner = &self.0;
        // The key exchange only exists for the App shape.
        let profile = inner.profiles.get(Platform::Android);
        let device_id = session.device_id.clone();
        let current_version = String::new();

        let timestamp = inner.clock.now_ms().to_string();
        let nonce = handshake_nonce(&*inner.rng);
        let signature = ncm_crypto::xeapi_sign(&timestamp, &nonce)?;

        let mut params = ParamsMap::new();
        params.insert("appVersion".into(), profile.appver.to_owned());
        params.insert("currentKeyVersion".into(), current_version);
        params.insert("deviceId".into(), device_id.clone());
        params.insert("nonce".into(), nonce.clone());
        params.insert("os".into(), profile.os.to_owned());
        params.insert("requestType".into(), "active".into());
        params.insert("signature".into(), signature);
        params.insert("t1".into(), String::new());
        params.insert("t2".into(), String::new());
        params.insert("timestamp".into(), timestamp);
        params.insert("uid".into(), String::new());

        let url = format!(
            "{}/api/bsr/sk/get",
            profile.xeapi_host.trim_end_matches('/')
        );
        let mut headers = HeaderMap::new();
        headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );
        headers.insert(
            http::header::USER_AGENT,
            HeaderValue::from_str(profile.user_agent).unwrap_or(HeaderValue::from_static("")),
        );
        headers.insert(
            http::header::COOKIE,
            HeaderValue::from_str(&format!("deviceId={device_id}"))
                .unwrap_or(HeaderValue::from_static("")),
        );

        let mut builder = http::Request::builder().method(http::Method::POST).uri(url);
        for (name, value) in headers.iter() {
            builder = builder.header(name, value);
        }
        let request = builder.body(Bytes::from(encode_form(&params)))?;

        let response = inner.transport.execute(request).await?;
        let headers = response.headers().clone();
        let body = response.body().clone();

        let json: serde_json::Value = serde_json::from_slice(&body)?;
        let code = json.get("code").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        if code != 200 {
            return Err(Error::Api {
                code,
                msg: json
                    .get("msg")
                    .and_then(|v| v.as_str())
                    .unwrap_or("bsr/sk/get failed")
                    .to_owned(),
            });
        }

        let data = json
            .get("data")
            .ok_or_else(|| Error::Decode("bsr/sk/get: missing data".into()))?;
        let data_code = data.get("code").and_then(|v| v.as_i64()).unwrap_or(200) as i32;
        if data_code != 200 {
            return Err(Error::Api {
                code: data_code,
                msg: data
                    .get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("bsr/sk/get failed")
                    .to_owned(),
            });
        }
        let response_timestamp = scalar(data.get("timestamp"))
            .ok_or_else(|| Error::Decode("bsr/sk/get: missing timestamp".into()))?;
        let response_signature = data
            .get("signature")
            .and_then(|v| v.as_str())
            .ok_or_else(|| Error::Decode("bsr/sk/get: missing signature".into()))?;
        if !ncm_crypto::xeapi_verify(&response_timestamp, &nonce, response_signature)? {
            return Err(Error::Decode("bsr/sk/get: signature mismatch".into()));
        }

        let encrypted = data
            .get("encryptedData")
            .and_then(|v| v.as_str())
            .ok_or_else(|| Error::Decode("bsr/sk/get: missing encryptedData".into()))?;
        let key = ncm_crypto::xeapi_unwrap_server_key(encrypted)?;

        let mut updated = session.clone();
        updated.set_xeapi(key);
        updated.observe_headers(&headers);
        Ok(updated)
    }
}

fn handshake_nonce(rng: &dyn Rng) -> String {
    let mut bytes = [0u8; 16];
    rng.fill(&mut bytes);
    bytes
        .iter()
        .map(|byte| char::from(b'0' + (byte % 10)))
        .collect()
}

fn scalar(value: Option<&serde_json::Value>) -> Option<String> {
    match value? {
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// Upstream occasionally concatenates the same JSON object twice; accept the
/// first value instead of failing the whole call.
fn parse_json(body: &[u8]) -> Result<serde_json::Value, Error> {
    if let Ok(value) = serde_json::from_slice(body) {
        return Ok(value);
    }
    let mut stream = serde_json::Deserializer::from_slice(body).into_iter::<serde_json::Value>();
    match stream.next() {
        Some(Ok(value)) => Ok(value),
        Some(Err(error)) => Err(Error::Decode(format!("json: {error}"))),
        None => Err(Error::Decode("json: empty body".into())),
    }
}

fn decoded_ok(decoded: &DecodedResponse) -> bool {
    match &decoded.json {
        Some(json) => json
            .get("code")
            .and_then(|code| code.as_i64())
            .is_none_or(|code| code == 200),
        None => decoded.status.is_success(),
    }
}

fn decode_body(kind: DecodeKind, decoded: DecodedBody) -> Result<DecodedResponse, Error> {
    let json = match kind {
        DecodeKind::Json => {
            if decoded.body.is_empty() {
                None
            } else {
                Some(parse_json(&decoded.body)?)
            }
        }
        DecodeKind::Redirect => None,
    };
    let location = decoded
        .headers
        .get(http::header::LOCATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    Ok(DecodedResponse {
        status: decoded.status,
        headers: decoded.headers,
        body: decoded.body,
        json,
        location,
    })
}

#[derive(Debug, Clone)]
pub struct DecodedResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    /// Decrypted body bytes, before interpretation.
    pub body: Bytes,
    /// Parsed JSON when `DecodeKind::Json`, otherwise `None`.
    pub json: Option<serde_json::Value>,
    /// `Location` header for `DecodeKind::Redirect`.
    pub location: Option<String>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ApiResponse<T> {
    #[serde(default)]
    pub code: i32,
    #[serde(default)]
    pub msg: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
    pub data: Option<T>,
    pub result: Option<T>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl<T: DeserializeOwned> ApiResponse<T> {
    fn from_json(value: serde_json::Value) -> Result<Self, Error> {
        let has_named_payload = value.get("data").is_some() || value.get("result").is_some();
        let ApiResponse {
            code,
            msg,
            message,
            data,
            result,
            extra,
        } = serde_json::from_value::<ApiResponse<serde_json::Value>>(value)?;
        let parse_payload = |payload: Option<serde_json::Value>| {
            let parsed = payload.map(serde_json::from_value).transpose();
            if code == 200 {
                parsed
            } else {
                Ok(parsed.ok().flatten())
            }
        };
        let mut data = parse_payload(data)?;
        let result = parse_payload(result)?;
        if code == 200 && !has_named_payload && !extra.is_empty() {
            // Some endpoints return business fields next to `code`.
            data = serde_json::from_value(serde_json::Value::Object(extra.clone())).ok();
        }
        Ok(Self {
            code,
            msg,
            message,
            data,
            result,
            extra,
        })
    }
}

impl<T> ApiResponse<T> {
    pub fn is_ok(&self) -> bool {
        self.code == 200
    }

    pub fn message(&self) -> Option<&str> {
        self.msg.as_deref().or(self.message.as_deref())
    }

    pub fn payload(&self) -> Option<&T> {
        self.data.as_ref().or(self.result.as_ref())
    }

    /// Check the business code and return the decoded payload.
    pub fn into_result(self) -> Result<T, Error> {
        if self.code != 200 {
            return Err(match self.code {
                301 => Error::AuthRequired { code: self.code },
                _ => Error::Api {
                    code: self.code,
                    msg: self
                        .msg
                        .clone()
                        .or_else(|| self.message.clone())
                        .unwrap_or_else(|| "unknown upstream error".into()),
                },
            });
        }
        self.into_payload()
    }

    pub fn into_payload(self) -> Result<T, Error> {
        self.data
            .or(self.result)
            .ok_or_else(|| Error::Decode("response has neither `data` nor `result`".into()))
    }
}

/// Builder for caller-defined endpoints.
pub struct RawCall {
    client: ClientHandle,
    path: String,
    method: http::Method,
    params: ParamsMap,
    envelope: Option<EnvelopeRef>,
    headers: HeaderMap,
    decode: DecodeKind,
    anti_cheat: AntiCheat,
    idempotent: bool,
    error: Option<Error>,
}

impl RawCall {
    pub fn param(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.params.insert(name.into(), value.into());
        self
    }

    pub fn params(mut self, params: ParamsMap) -> Self {
        self.params = params;
        self
    }

    pub fn method(mut self, method: http::Method) -> Self {
        self.method = method;
        self
    }

    pub fn envelope(mut self, id: EnvelopeId) -> Self {
        self.envelope = Some(EnvelopeRef::Id(id));
        self
    }

    pub fn envelope_with(mut self, envelope: Arc<dyn crate::envelope::Envelope>) -> Self {
        self.envelope = Some(EnvelopeRef::Custom(envelope));
        self
    }

    pub fn header(mut self, name: http::HeaderName, value: HeaderValue) -> Self {
        self.headers.insert(name, value);
        self
    }

    pub fn header_str(mut self, name: &str, value: &str) -> Self {
        use std::str::FromStr;
        if let (Ok(name), Ok(value)) = (
            http::HeaderName::from_str(name),
            http::HeaderValue::from_str(value),
        ) {
            self.headers.insert(name, value);
        }
        self
    }

    pub fn decode(mut self, kind: DecodeKind) -> Self {
        self.decode = kind;
        self
    }

    pub fn anti_cheat(mut self, kind: AntiCheat) -> Self {
        self.anti_cheat = kind;
        self
    }

    pub fn idempotent(mut self, idempotent: bool) -> Self {
        self.idempotent = idempotent;
        self
    }

    pub fn spec(&self) -> CallSpec {
        CallSpec {
            label: Cow::Borrowed("raw"),
            path: Cow::Owned(self.path.clone()),
            method: self.method.clone(),
            envelope: self.envelope.clone(),
            platform: None,
            params: self.params.clone(),
            headers: self.headers.clone(),
            decode: self.decode,
            anti_cheat: self.anti_cheat,
            idempotent: self.idempotent,
        }
    }

    pub async fn execute<T>(self, session: &mut Session) -> Result<ApiResponse<T>, Error>
    where
        T: DeserializeOwned + Send + 'static,
    {
        if let Some(error) = self.error {
            return Err(error);
        }
        let client = self.client.clone();
        client.execute(session, self.spec()).await
    }

    pub async fn execute_raw(self, session: &mut Session) -> Result<DecodedResponse, Error> {
        if let Some(error) = self.error {
            return Err(error);
        }
        self.client.send(session, self.spec()).await
    }

    pub async fn execute_store<T>(self, store: &SessionStore) -> Result<ApiResponse<T>, Error>
    where
        T: DeserializeOwned + Send + 'static,
    {
        if let Some(error) = self.error {
            return Err(error);
        }
        self.client.execute_store(store, self.spec()).await
    }

    pub async fn execute_raw_store(self, store: &SessionStore) -> Result<DecodedResponse, Error> {
        if let Some(error) = self.error {
            return Err(error);
        }
        self.client.send_store(store, self.spec()).await
    }
}
