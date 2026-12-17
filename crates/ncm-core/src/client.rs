use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::sync::Arc;

use bytes::Bytes;
use http::{HeaderMap, HeaderValue, StatusCode};
use serde::de::DeserializeOwned;

use crate::envelope::{CallContext, DecodedBody, Envelope, EnvelopeRef, resolve};
use crate::error::Error;
use crate::session::Session;
use crate::session_store::SessionStore;
use crate::transport::{DefaultTransport, Transport};
use crate::types::{
    AntiCheat, CallSpec, CheckTokenPolicy, CheckTokenStore, Clock, DecodeKind, EnvelopeId,
    OsRngImpl, ParamsMap, Platform, PlatformProfiles, Profile, RequestHost, Rng, SystemClock,
};
use crate::util::encode_form;

pub struct ClientInner {
    pub(crate) profiles: PlatformProfiles,
    pub(crate) default_platform: Platform,
    pub(crate) transport: Arc<dyn Transport>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) rng: Arc<dyn Rng>,
    pub(crate) check_token_store: Option<Arc<dyn CheckTokenStore>>,
    pub(crate) random_check_token: String,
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
    check_token_store: Option<Arc<dyn CheckTokenStore>>,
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
            check_token_store: None,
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

    /// Fill request-scoped random fields using this client's configured source.
    pub fn fill_random(&self, bytes: &mut [u8]) {
        self.inner.rng.fill(bytes);
    }

    /// Explicitly perform the xeapi key exchange (normally automatic).
    pub async fn ensure_xeapi(&self, session: &mut Session) -> Result<(), Error> {
        self.handle().ensure_xeapi(session).await
    }

    /// Explicitly perform the xeapi key exchange for a shared session.
    pub async fn ensure_xeapi_store(&self, store: &SessionStore) -> Result<(), Error> {
        self.handle().ensure_xeapi_store(store).await
    }

    /// Register a fresh Android `dt` at `ac.dun.163.com/v2/m/d`.
    ///
    /// Callers usually cache the result for about 20 hours and expose it via a
    /// [`CheckTokenStore`].
    pub async fn mint_android_dt(&self) -> Result<String, Error> {
        let body = crate::check_token::mint_android_body()?;
        let request = http::Request::post("https://ac.dun.163.com/v2/m/d")
            .header(
                http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .header(http::header::USER_AGENT, "okhttp/3.12.13")
            .body(Bytes::from(body))?;
        let response = self.inner.transport.execute(request).await?;
        if !response.status().is_success() {
            return Err(Error::AntiCheat(format!(
                "android dt registration HTTP {}",
                response.status()
            )));
        }
        let value: serde_json::Value = serde_json::from_slice(response.body())?;
        value
            .get("result")
            .and_then(|result| result.get("dt"))
            .and_then(|dt| dt.as_str())
            .map(str::to_owned)
            .ok_or_else(|| Error::AntiCheat("android dt registration returned no dt".into()))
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
            host: RequestHost::Envelope,
            headers: HeaderMap::new(),
            decode: DecodeKind::Json,
            anti_cheat: AntiCheat::None,
            check_token_policy: None,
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
        self.profiles = self.profiles.with_base_url(base);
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

    /// Supply check tokens for `Auto`, `Web`, and `Android` policies.
    pub fn check_token_store(mut self, store: impl CheckTokenStore + 'static) -> Self {
        self.check_token_store = Some(Arc::new(store));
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
                check_token_store: self.check_token_store,
                random_check_token: crate::check_token::random_check_token(),
            }),
        }
    }
}

/// Session snapshot and destination for one call to [`ClientHandle::send_with_session`].
///
/// Pass an exclusive `&mut Session` or a shared `&SessionStore` to that method.
pub struct RequestSession<'a> {
    target: SessionTarget<'a>,
    snapshot: Session,
    identity_checked_at: Option<u64>,
}

enum SessionTarget<'a> {
    Exclusive(&'a mut Session),
    Shared { store: &'a SessionStore, epoch: u64 },
}

impl<'a> From<&'a mut Session> for RequestSession<'a> {
    fn from(session: &'a mut Session) -> Self {
        Self {
            snapshot: session.clone(),
            target: SessionTarget::Exclusive(session),
            identity_checked_at: None,
        }
    }
}

impl<'a> From<&'a SessionStore> for RequestSession<'a> {
    fn from(store: &'a SessionStore) -> Self {
        let snapshot = store.snapshot();
        Self {
            target: SessionTarget::Shared {
                store,
                epoch: snapshot.epoch,
            },
            snapshot: snapshot.state,
            identity_checked_at: None,
        }
    }
}

impl RequestSession<'_> {
    /// The device and credentials captured when this operation began.
    pub fn snapshot(&self) -> &Session {
        &self.snapshot
    }

    /// Borrow the latest state for another request under the original identity.
    ///
    /// Supply the operation's start time and the current time from the client's
    /// clock, both in Unix milliseconds. Response cookies from earlier steps
    /// are visible to the next request.
    ///
    /// # Errors
    ///
    /// Returns [`Error::SessionChanged`] if the store was replaced, the device
    /// changed, or the effective login credentials changed or expired.
    pub fn next(&mut self, started_at: u64, now_ms: u64) -> Result<RequestSession<'_>, Error> {
        let (target, snapshot) = match &mut self.target {
            SessionTarget::Exclusive(session) => {
                let current = (**session).clone();
                (SessionTarget::Exclusive(session), current)
            }
            SessionTarget::Shared { store, epoch } => {
                let current = store.read_current(*epoch, &self.snapshot, Session::clone)?;
                (
                    SessionTarget::Shared {
                        store,
                        epoch: *epoch,
                    },
                    current,
                )
            }
        };
        if !snapshot.same_identity(&self.snapshot)
            || !snapshot.same_active_identity_at(now_ms, &self.snapshot, started_at)
        {
            return Err(Error::SessionChanged);
        }
        Ok(RequestSession {
            target,
            snapshot,
            identity_checked_at: Some(now_ms),
        })
    }
}

struct RequestTime(u64);

impl Clock for RequestTime {
    fn now_ms(&self) -> u64 {
        self.0
    }
}

struct XeapiHandshake {
    key: ncm_crypto::XeapiServerKey,
    headers: HeaderMap,
}

impl XeapiHandshake {
    fn install(self, session: &mut Session) {
        session.set_xeapi(self.key);
        session.observe_headers(&self.headers);
    }
}

struct ResolvedCheckToken {
    token: Option<String>,
    strip_app_cookies: bool,
}

async fn resolve_check_token(
    store: Option<Arc<dyn CheckTokenStore>>,
    policy: CheckTokenPolicy,
    required: AntiCheat,
    random: String,
    explicit: Option<String>,
) -> Result<ResolvedCheckToken, Error> {
    if let Some(token) = explicit {
        let strip_app_cookies = matches!(&policy, CheckTokenPolicy::Web)
            || (matches!(&policy, CheckTokenPolicy::Auto) && required == AntiCheat::Web);
        return Ok(ResolvedCheckToken {
            token: Some(token),
            strip_app_cookies,
        });
    }

    let (token, strip_app_cookies) = match policy {
        CheckTokenPolicy::Auto => {
            if required.is_required() {
                let kind = required;
                let store = store.ok_or(Error::AntiCheatUnavailable)?;
                (store.token(kind).await?, kind == AntiCheat::Web)
            } else {
                (None, false)
            }
        }
        CheckTokenPolicy::None => (None, false),
        CheckTokenPolicy::Web => {
            let store = store.ok_or(Error::AntiCheatUnavailable)?;
            (store.token(AntiCheat::Web).await?, true)
        }
        CheckTokenPolicy::Android => {
            let store = store.ok_or(Error::AntiCheatUnavailable)?;
            (store.token(AntiCheat::Android).await?, false)
        }
        CheckTokenPolicy::Random => (Some(random), false),
        CheckTokenPolicy::Fixed(token) => (Some(token), false),
    };
    Ok(ResolvedCheckToken {
        token,
        strip_app_cookies,
    })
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
        self.send_with_session(
            session,
            |_| Ok(ControlFlow::Continue(spec)),
            |_, response, _| Ok(response),
        )
        .await
    }

    /// Seal, send and decode one request against a shared session.
    pub async fn send_store(
        &self,
        store: &SessionStore,
        spec: CallSpec,
    ) -> Result<DecodedResponse, Error> {
        self.send_with_session(
            store,
            |_| Ok(ControlFlow::Continue(spec)),
            |_, response, _| Ok(response),
        )
        .await
    }

    /// Prepare a request and apply its result within the originating session.
    ///
    /// Preparation reads a snapshot. Returning `ControlFlow::Break` completes
    /// without I/O. Completion receives the live session after its response headers
    /// have been applied, the decoded response and its receipt time in Unix milliseconds.
    /// In shared mode the callback holds the write lock and must not lock the same store.
    ///
    /// # Errors
    ///
    /// Returns [`Error::SessionChanged`] if the store was replaced or its identity
    /// changed before completion. A write already sent to upstream may have completed.
    pub async fn send_with_session<'a, T>(
        &self,
        session: impl Into<RequestSession<'a>> + Send,
        prepare: impl FnOnce(&Session) -> Result<ControlFlow<T, CallSpec>, Error> + Send,
        complete: impl FnOnce(&mut Session, DecodedResponse, u64) -> Result<T, Error> + Send,
    ) -> Result<T, Error> {
        let RequestSession {
            mut target,
            mut snapshot,
            identity_checked_at,
        } = session.into();
        let mut spec = match prepare(&snapshot)? {
            ControlFlow::Break(value) => {
                if let SessionTarget::Shared { store, epoch } = target {
                    store.read_current(epoch, &snapshot, |_| ())?;
                }
                return Ok(value);
            }
            ControlFlow::Continue(spec) => spec,
        };
        let inner = &self.0;
        if !spec.headers.contains_key("X-antiCheatToken") {
            let policy = spec
                .check_token_policy
                .as_deref()
                .cloned()
                .unwrap_or(CheckTokenPolicy::Auto);
            let resolved = resolve_check_token(
                inner.check_token_store.clone(),
                policy,
                spec.anti_cheat,
                inner.random_check_token.clone(),
                None,
            )
            .await?;
            if let Some(token) = resolved.token.filter(|token| !token.is_empty()) {
                let value = HeaderValue::from_str(&token)
                    .map_err(|error| Error::Build(format!("anti-cheat token: {error}")))?;
                spec.headers.insert("X-antiCheatToken", value);
            } else {
                // Mark this call as resolved so dispatch cannot wait on the
                // store again after the final session check.
                spec.check_token_policy = Some(Box::new(CheckTokenPolicy::Fixed(String::new())));
            }
            if resolved.strip_app_cookies {
                spec.strip_app_cookies = true;
            }
        }
        let profile = inner
            .profiles
            .get(spec.platform.unwrap_or(inner.default_platform));
        let envelope = resolve(&spec, profile);
        if envelope.id() == EnvelopeId::Xeapi
            && !matches!(&spec.envelope, Some(EnvelopeRef::Custom(_)))
            && snapshot.xeapi.is_none()
        {
            snapshot = match &mut target {
                SessionTarget::Exclusive(session) => {
                    self.ensure_xeapi(session).await?;
                    (**session).clone()
                }
                SessionTarget::Shared { store, epoch } => {
                    self.ensure_xeapi_snapshot(store, *epoch, &snapshot).await?
                }
            };
        }

        let is_eapi = envelope.id() == EnvelopeId::Eapi;
        let mut retry_at = None;
        loop {
            if let SessionTarget::Shared { store, epoch } = &target {
                store.read_current(*epoch, &snapshot, |_| ())?;
            }
            let ctx = CallContext {
                profile,
                session: &snapshot,
                clock: &*inner.clock,
                rng: &*inner.rng,
            };
            // Seal the headers and payload using the same cookie expiry instant.
            let sent_at = retry_at.unwrap_or_else(|| inner.clock.now_ms());
            if identity_checked_at.is_some_and(|checked| {
                !snapshot.same_active_identity_at(sent_at, &snapshot, checked)
            }) {
                return Err(Error::SessionChanged);
            }
            let request_time = RequestTime(sent_at);
            let seal_ctx = CallContext {
                clock: &request_time,
                ..ctx
            };
            // Keep the pipeline future off the caller's stack; generated
            // callers may chain many requests in one future.
            let response = Box::pin(self.dispatch(&spec, &*envelope, &seal_ctx))
                .await
                .map(|response| {
                    let received_at = inner.clock.now_ms();
                    let headers = response.headers().clone();
                    let decoded = envelope
                        .open(response, &ctx)
                        .and_then(|body| decode_body(spec.decode, body));
                    (received_at, headers, decoded)
                });

            // Apply only this response's headers to the live state. Overlapping
            // requests may have learned other cookies or rotated a session key.
            let mut guard;
            let state = match &mut target {
                SessionTarget::Exclusive(session) => &mut **session,
                SessionTarget::Shared { store, epoch } => {
                    guard = store.write_current(*epoch, &snapshot)?;
                    &mut *guard
                }
            };
            let (now, headers, decoded) = response?;
            state.observe_headers(&headers);
            state.merge_set_cookie_at(&headers, now);
            let decoded = decoded?;
            if is_eapi
                && spec.idempotent
                && retry_at.is_none()
                && !decoded_ok(&decoded)
                && state.same_identity(&snapshot)
                && state.same_active_identity_at(now, &snapshot, sent_at)
                && state.cookie_at("NMTID", now).is_some()
                && state.nmtid_at(now) != snapshot.nmtid_at(sent_at)
            {
                let next_send = inner.clock.now_ms();
                if !state.same_active_identity_at(next_send, &snapshot, sent_at) {
                    return Err(Error::SessionChanged);
                }
                if state.cookie_at("NMTID", next_send).is_some() {
                    retry_at = Some(next_send);
                    snapshot = state.clone();
                    continue;
                }
            }
            if is_eapi {
                state.ensure_nmtid_placeholder_at(&*inner.rng, now);
            }
            return complete(state, decoded, now);
        }
    }

    async fn dispatch(
        &self,
        spec: &CallSpec,
        envelope: &dyn Envelope,
        ctx: &CallContext<'_>,
    ) -> Result<http::Response<Bytes>, Error> {
        let mut owned = spec.clone();

        // An explicit header wins; otherwise apply this call's token policy.
        let explicit = owned
            .headers
            .get("X-antiCheatToken")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let policy = owned
            .check_token_policy
            .as_deref()
            .cloned()
            .unwrap_or(CheckTokenPolicy::Auto);
        let resolved = resolve_check_token(
            self.0.check_token_store.clone(),
            policy,
            owned.anti_cheat,
            self.0.random_check_token.clone(),
            explicit,
        )
        .await?;
        let token = resolved.token;
        let strip_app_cookies = resolved.strip_app_cookies;

        if let Some(token) = token.filter(|token| !token.is_empty()) {
            let value = HeaderValue::from_str(&token)
                .map_err(|e| Error::Build(format!("anti-cheat token: {e}")))?;
            owned
                .params
                .insert("checkToken".to_owned(), serde_json::Value::String(token));
            owned.headers.insert("X-antiCheatToken", value);
        }
        if strip_app_cookies {
            owned.strip_app_cookies = true;
        }

        let mut request = envelope.seal(&owned, ctx)?;
        for (name, value) in owned.headers.iter() {
            request.headers_mut().insert(name.clone(), value.clone());
        }
        Ok(self.0.transport.execute(request).await?)
    }

    /// Decode a JSON response into a typed [`ApiResponse`].
    pub async fn execute<T>(
        &self,
        session: &mut Session,
        spec: CallSpec,
    ) -> Result<ApiResponse<T>, Error>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let label = spec.label.clone();
        self.send(session, spec).await?.into_api_response(&label)
    }

    /// Decode a shared-session JSON response into a typed [`ApiResponse`].
    pub async fn execute_store<T>(
        &self,
        store: &SessionStore,
        spec: CallSpec,
    ) -> Result<ApiResponse<T>, Error>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let label = spec.label.clone();
        self.send_store(store, spec)
            .await?
            .into_api_response(&label)
    }

    /// Install the xeapi server key if the session has none.
    pub async fn ensure_xeapi(&self, session: &mut Session) -> Result<(), Error> {
        if session.xeapi.is_none() {
            self.xeapi_handshake(session).await?.install(session);
        }
        Ok(())
    }

    /// Share one xeapi handshake among concurrent requests for this session.
    pub async fn ensure_xeapi_store(&self, store: &SessionStore) -> Result<(), Error> {
        let snapshot = store.snapshot();
        if snapshot.state.xeapi.is_none() {
            self.ensure_xeapi_snapshot(store, snapshot.epoch, &snapshot.state)
                .await?;
        }
        Ok(())
    }

    async fn ensure_xeapi_snapshot(
        &self,
        store: &SessionStore,
        epoch: u64,
        origin: &Session,
    ) -> Result<Session, Error> {
        let _guard = store.lock_xeapi().await;
        let snapshot = store.read_current(epoch, origin, Session::clone)?;
        if snapshot.xeapi.is_some() {
            return Ok(snapshot);
        }
        let handshake = self.xeapi_handshake(&snapshot).await;
        let mut live = store.write_current(epoch, &snapshot)?;
        if live.xeapi.is_none() {
            handshake?.install(&mut live);
        }
        Ok(live.clone())
    }

    async fn xeapi_handshake(&self, session: &Session) -> Result<XeapiHandshake, Error> {
        let inner = &self.0;
        // The key exchange only exists for the App shape.
        let profile = inner.profiles.get(Platform::Android);
        let device_id = session.device_id.clone();

        let timestamp = inner.clock.now_ms().to_string();
        let nonce = handshake_nonce(&*inner.rng);
        let signature = ncm_crypto::xeapi_sign(&timestamp, &nonce)?;

        let mut params = ParamsMap::new();
        params.insert("appVersion".into(), profile.appver.into());
        params.insert("currentKeyVersion".into(), "".into());
        params.insert("deviceId".into(), device_id.as_str().into());
        params.insert("nonce".into(), nonce.as_str().into());
        params.insert("os".into(), profile.os.into());
        params.insert("requestType".into(), "active".into());
        params.insert("signature".into(), signature.into());
        params.insert("t1".into(), "".into());
        params.insert("t2".into(), "".into());
        params.insert("timestamp".into(), timestamp.into());
        params.insert("uid".into(), "".into());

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

        Ok(XeapiHandshake { key, headers })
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
    /// Original HTTP headers. Content-Encoding and Content-Length describe the wire body.
    pub headers: HeaderMap,
    /// Envelope-decoded bytes, ready for the caller to interpret.
    pub body: Bytes,
    /// Parsed JSON when `DecodeKind::Json`, otherwise `None`.
    pub json: Option<serde_json::Value>,
    /// `Location` header for `DecodeKind::Redirect`.
    pub location: Option<String>,
}

impl DecodedResponse {
    /// Check whether this response sets or expires the named cookie.
    pub fn sets_cookie(&self, name: &str) -> bool {
        crate::session::set_cookie_fields(&self.headers)
            .any(|(cookie_name, _, _)| cookie_name == name)
    }

    /// Decode the JSON response using the same payload rules as a typed request.
    pub fn into_api_response<T: DeserializeOwned>(
        self,
        label: &str,
    ) -> Result<ApiResponse<T>, Error> {
        let json = self.json.ok_or_else(|| {
            Error::Decode(format!(
                "{label}: response is not JSON (use execute_raw for redirect endpoints)"
            ))
        })?;
        ApiResponse::from_json(json)
    }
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

    /// Check the upstream business code, including for responses without a payload.
    pub fn check_code(&self) -> Result<(), Error> {
        match self.code {
            200 => Ok(()),
            301 => Err(Error::AuthRequired { code: self.code }),
            code => Err(Error::Api {
                code,
                msg: self
                    .message()
                    .unwrap_or("unknown upstream error")
                    .to_owned(),
            }),
        }
    }

    /// Return the payload, or `None` for a successful response with a null or absent payload.
    pub fn into_optional_result(self) -> Result<Option<T>, Error> {
        self.check_code()?;
        Ok(self.data.or(self.result))
    }

    /// Check the business code and return the decoded payload.
    pub fn into_result(self) -> Result<T, Error> {
        self.check_code()?;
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
    host: RequestHost,
    headers: HeaderMap,
    decode: DecodeKind,
    anti_cheat: AntiCheat,
    check_token_policy: Option<CheckTokenPolicy>,
    idempotent: bool,
    error: Option<Error>,
}

impl RawCall {
    /// Set one wire field. Strings remain strings, including JSON-looking text.
    pub fn param(mut self, name: impl Into<String>, value: impl Into<serde_json::Value>) -> Self {
        self.params.insert(name.into(), value.into());
        self
    }

    /// Replace all wire fields, accepting both string maps and typed [`ParamsMap`]s.
    pub fn params<V: Into<serde_json::Value>>(mut self, params: BTreeMap<String, V>) -> Self {
        self.params = params
            .into_iter()
            .map(|(key, value)| (key, value.into()))
            .collect();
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

    pub fn anticheat(mut self, policy: CheckTokenPolicy) -> Self {
        self.check_token_policy = Some(policy);
        self
    }

    pub fn idempotent(mut self, idempotent: bool) -> Self {
        self.idempotent = idempotent;
        self
    }

    /// Select the upstream origin for this call using the configured profile.
    pub fn host(mut self, host: RequestHost) -> Self {
        self.host = host;
        self
    }

    pub fn spec(&self) -> CallSpec {
        CallSpec {
            label: Cow::Borrowed("raw"),
            path: Cow::Owned(self.path.clone()),
            method: self.method.clone(),
            envelope: self.envelope.clone(),
            platform: None,
            host: self.host,
            params: self.params.clone(),
            cookie_overrides: Default::default(),
            strip_app_cookies: false,
            headers: self.headers.clone(),
            decode: self.decode,
            anti_cheat: self.anti_cheat,
            check_token_policy: self.check_token_policy.clone().map(Box::new),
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

#[cfg(test)]
mod response_tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn optional_results_allow_null_and_missing_payloads_after_checking_the_business_code() {
        for body in [json!({"code": 200, "data": null}), json!({"code": 200})] {
            let response = ApiResponse::<Value>::from_json(body).unwrap();
            assert_eq!(response.clone().into_optional_result().unwrap(), None);
            assert!(matches!(response.into_result(), Err(Error::Decode(_))));
        }
        let response = ApiResponse::<Value>::from_json(json!({
            "code": 301, "data": null, "msg": "need login"
        }))
        .unwrap();
        assert!(matches!(
            response.into_optional_result(),
            Err(Error::AuthRequired { code: 301 })
        ));
    }
}
