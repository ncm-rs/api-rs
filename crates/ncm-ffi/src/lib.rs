//! UniFFI bindings for NCM request builders and business flows.
//!
//! The host supplies a session for each call. Bindings convert arguments,
//! responses and errors to host types. The underlying client handles the
//! protocol both for the typed methods and for [`NcmClient::raw_call`].

uniffi::setup_scaffolding!();

use std::collections::HashMap;
use std::sync::Arc;

mod generated;
pub use generated::*;
use ncm_api::{Client, Platform};
use ncm_core::Transport as CoreTransport;
use ncm_transport_reqwest::ReqwestTransport;

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    #[error("api error {code}: {message}")]
    Api { code: i32, message: String },
    #[error("client error: {message}")]
    Client { message: String },
    #[error("unsupported: {message}")]
    Unsupported { message: String },
}

impl From<ncm_core::Error> for FfiError {
    fn from(error: ncm_core::Error) -> Self {
        match error {
            ncm_core::Error::Api { code, msg } => FfiError::Api { code, message: msg },
            ncm_core::Error::AuthRequired { code } => FfiError::Api {
                code,
                message: "login required".into(),
            },
            other => FfiError::Client {
                message: other.to_string(),
            },
        }
    }
}

/// JSON response bodies for both accepted stages of a playback report.
#[derive(Debug, uniffi::Record)]
pub struct ScrobbleReceipt {
    pub startplay: String,
    pub play: String,
}

/// Observations for one completed playback, with optional per-event JSON objects.
#[derive(Debug, Clone, uniffi::Record)]
pub struct ScrobbleV1Args {
    pub song_id: u64,
    pub played_seconds: f64,
    #[uniffi(default = None)]
    pub total_seconds: Option<f64>,
    #[uniffi(default = None)]
    pub source_id: Option<String>,
    #[uniffi(default = None)]
    pub source: Option<String>,
    #[uniffi(default = None)]
    pub bitrate: Option<u32>,
    #[uniffi(default = None)]
    pub level: Option<String>,
    #[uniffi(default = None)]
    pub plv_context: Option<String>,
    #[uniffi(default = None)]
    pub pld_context: Option<String>,
}

impl TryFrom<ScrobbleV1Args> for ncm_flows::playback::ScrobbleV1Args {
    type Error = FfiScrobbleError;

    fn try_from(args: ScrobbleV1Args) -> Result<Self, Self::Error> {
        let context = |field: &str, value: Option<String>| {
            value
                .map(|text| serde_json::from_str(&text))
                .transpose()
                .map_err(|_| FfiScrobbleError::Failed {
                    stage: "PLV".into(),
                    message: format!("{field} must be a JSON object"),
                    first_response: None,
                    first_file_name: None,
                    response: None,
                })
        };
        Ok(Self {
            song_id: args.song_id,
            played_seconds: args.played_seconds,
            total_seconds: args.total_seconds,
            source_id: args.source_id,
            source: args.source,
            bitrate: args.bitrate,
            level: args.level,
            plv_context: context("plv_context", args.plv_context)?,
            pld_context: context("pld_context", args.pld_context)?,
        })
    }
}

/// The acknowledged upload file name and its complete upstream JSON response.
#[derive(Debug, uniffi::Record)]
pub struct ScrobbleUploadReceipt {
    pub file_name: String,
    pub response: String,
}

impl From<ncm_flows::playback::ScrobbleUploadReceipt> for ScrobbleUploadReceipt {
    fn from(receipt: ncm_flows::playback::ScrobbleUploadReceipt) -> Self {
        Self {
            file_name: receipt.file_name,
            response: json_string(receipt.response),
        }
    }
}

/// The receipts for a completed desktop playback's start and end uploads.
#[derive(Debug, uniffi::Record)]
pub struct ScrobbleV1Receipt {
    pub plv: ScrobbleUploadReceipt,
    pub pld: ScrobbleUploadReceipt,
}

/// A playback stage failed. A sent event may have reached the server.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiScrobbleError {
    #[error("scrobble {stage}: {message}")]
    Failed {
        stage: String,
        message: String,
        first_response: Option<String>,
        first_file_name: Option<String>,
        response: Option<String>,
    },
}

impl From<ncm_flows::playback::ScrobbleError> for FfiScrobbleError {
    fn from(error: ncm_flows::playback::ScrobbleError) -> Self {
        Self::Failed {
            stage: error.stage.to_owned(),
            message: error.source.to_string(),
            first_response: error.first_response.map(|body| json_string(*body)),
            first_file_name: error.first_file_name,
            response: error.response.map(|body| json_string(*body)),
        }
    }
}

// region: Host transport

/// One HTTP header. A list is used instead of a map because response headers
/// such as `Set-Cookie` may repeat.
#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiHeader {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<FfiHeader>,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiResponse {
    pub status: u16,
    pub headers: Vec<FfiHeader>,
    pub body: Vec<u8>,
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiTransportError {
    #[error("{message}")]
    Failed { message: String },
}

/// Host-provided HTTP transport.
///
/// Contract: send the request as given. Do not merge cookies, follow redirects,
/// decompress bodies, or retry; return status, headers and the raw body.
/// Implementations must be thread-safe because one client may be used
/// concurrently.
#[uniffi::export(with_foreign)]
#[async_trait::async_trait]
pub trait FfiTransport: Send + Sync {
    async fn execute(&self, request: FfiRequest) -> Result<FfiResponse, FfiTransportError>;
}

const MAX_RESPONSE_BYTES: usize = 64 * 1024 * 1024;

struct CallbackTransport(Arc<dyn FfiTransport>);

impl CoreTransport for CallbackTransport {
    fn execute<'a>(
        &'a self,
        request: http::Request<bytes::Bytes>,
    ) -> ncm_core::BoxFuture<'a, Result<http::Response<bytes::Bytes>, ncm_core::TransportError>>
    {
        Box::pin(async move {
            let request = to_ffi_request(request)?;
            let response = self
                .0
                .execute(request)
                .await
                .map_err(|error| ncm_core::TransportError::Io(error.to_string()))?;
            to_http_response(response)
        })
    }
}

fn to_ffi_request(
    request: http::Request<bytes::Bytes>,
) -> Result<FfiRequest, ncm_core::TransportError> {
    let (parts, body) = request.into_parts();
    let headers = parts
        .headers
        .iter()
        .map(|(name, value)| {
            let value = value.to_str().map_err(|_| {
                ncm_core::TransportError::Protocol(format!("header `{name}` is not valid UTF-8"))
            })?;
            Ok(FfiHeader {
                name: name.as_str().to_owned(),
                value: value.to_owned(),
            })
        })
        .collect::<Result<Vec<_>, ncm_core::TransportError>>()?;
    Ok(FfiRequest {
        method: parts.method.as_str().to_owned(),
        url: parts.uri.to_string(),
        headers,
        body: body.to_vec(),
    })
}

fn to_http_response(
    response: FfiResponse,
) -> Result<http::Response<bytes::Bytes>, ncm_core::TransportError> {
    if response.body.len() > MAX_RESPONSE_BYTES {
        return Err(ncm_core::TransportError::ResponseTooLarge {
            limit: MAX_RESPONSE_BYTES,
        });
    }
    let status = http::StatusCode::from_u16(response.status).map_err(|_| {
        ncm_core::TransportError::Protocol(format!("invalid HTTP status {}", response.status))
    })?;
    let mut headers = http::HeaderMap::new();
    for header in response.headers {
        let name = http::HeaderName::from_bytes(header.name.as_bytes()).map_err(|_| {
            ncm_core::TransportError::Protocol(format!("invalid header name {:?}", header.name))
        })?;
        let value = http::HeaderValue::from_str(&header.value).map_err(|_| {
            ncm_core::TransportError::Protocol(format!("invalid header value for `{name}`"))
        })?;
        headers.append(name, value);
    }
    let mut response = http::Response::builder()
        .status(status)
        .body(bytes::Bytes::from(response.body))
        .map_err(|error| ncm_core::TransportError::Protocol(error.to_string()))?;
    *response.headers_mut() = headers;
    Ok(response)
}

/// Full decoded response for `*_raw` methods.
#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiRawResponse {
    pub status: u16,
    pub headers: Vec<FfiHeader>,
    /// Decrypted response body bytes.
    pub body: Vec<u8>,
    /// Complete JSON when the endpoint decodes as JSON.
    pub json: Option<String>,
    /// `Location` for redirect endpoints.
    pub location: Option<String>,
}

// region: Client

#[derive(uniffi::Object)]
pub struct NcmClient {
    pub(crate) client: Client,
}

/// A session is an independent mutable identity.
///
/// Hosts can create many sessions, share one client across them, and use the
/// same session from multiple threads.
#[derive(uniffi::Object)]
pub struct NcmSession {
    pub(crate) store: ncm_core::SessionStore,
}

fn build(
    profile: &str,
    base_url: Option<String>,
    transport: Arc<dyn CoreTransport>,
) -> Result<Client, FfiError> {
    let platform = Platform::parse(profile).ok_or_else(|| FfiError::Unsupported {
        message: format!(
            "unknown profile {profile:?}; expected \"pc\", \"android\", \"web\" or \"osx\""
        ),
    })?;

    let mut builder = ncm_core::Client::builder()
        .default_platform(platform)
        .transport_arc(transport);
    if let Some(base) = base_url {
        builder = builder.base_url(base);
    }
    Ok(Client::from_core(builder.build()))
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiEnvelope {
    Weapi,
    Eapi,
    Xeapi,
    Plain,
}

impl From<FfiEnvelope> for ncm_core::EnvelopeId {
    fn from(value: FfiEnvelope) -> Self {
        match value {
            FfiEnvelope::Weapi => ncm_core::EnvelopeId::Weapi,
            FfiEnvelope::Eapi => ncm_core::EnvelopeId::Eapi,
            FfiEnvelope::Xeapi => ncm_core::EnvelopeId::Xeapi,
            FfiEnvelope::Plain => ncm_core::EnvelopeId::Plain,
        }
    }
}

#[uniffi::export]
impl NcmSession {
    /// Restore a session produced by [`Self::to_json`].
    #[uniffi::constructor]
    pub fn from_json(bytes: Vec<u8>) -> Result<Arc<Self>, FfiError> {
        let json = String::from_utf8(bytes).map_err(|error| FfiError::Client {
            message: format!("session is not UTF-8: {error}"),
        })?;
        let state = ncm_core::Session::from_json(&json)?;
        if state.device_id.is_empty() {
            return Err(FfiError::Client {
                message: "session has an empty deviceId".into(),
            });
        }
        Ok(Arc::new(Self {
            store: ncm_core::SessionStore::new(state),
        }))
    }

    pub fn device_id(&self) -> String {
        self.store.snapshot().state.device_id
    }

    pub fn has_identity(&self) -> bool {
        self.store.snapshot().state.has_identity()
    }

    /// Snapshot the committed state. In-flight requests are not included.
    pub fn to_json(&self) -> Result<Vec<u8>, FfiError> {
        let state = self.store.snapshot().state;
        Ok(state.to_json()?.into_bytes())
    }

    /// Replace this session. In-flight responses from the old epoch are ignored.
    pub fn replace_json(&self, bytes: Vec<u8>) -> Result<(), FfiError> {
        let json = String::from_utf8(bytes).map_err(|error| FfiError::Client {
            message: format!("session is not UTF-8: {error}"),
        })?;
        let state = ncm_core::Session::from_json(&json)?;
        if state.device_id.is_empty() {
            return Err(FfiError::Client {
                message: "session has an empty deviceId".into(),
            });
        }
        self.store.replace(state);
        Ok(())
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl NcmClient {
    /// `profile` only selects the default fingerprint for raw calls; every
    /// generated endpoint uses the platform recorded in its metadata.
    ///
    /// API methods are async and run on the host executor; Tokio is used only
    /// for the HTTP stack.
    #[uniffi::constructor]
    pub fn new(profile: String) -> Result<Arc<Self>, FfiError> {
        let transport = Arc::new(ReqwestTransport::new().map_err(|error| FfiError::Client {
            message: format!("transport: {error}"),
        })?) as Arc<dyn CoreTransport>;
        let client = build(&profile, None, transport)?;
        Ok(Arc::new(Self { client }))
    }

    /// Useful for tests and for fronting upstream with your own proxy.
    #[uniffi::constructor]
    pub fn with_base_url(profile: String, base_url: String) -> Result<Arc<Self>, FfiError> {
        let transport = Arc::new(ReqwestTransport::new().map_err(|error| FfiError::Client {
            message: format!("transport: {error}"),
        })?) as Arc<dyn CoreTransport>;
        let client = build(&profile, Some(base_url), transport)?;
        Ok(Arc::new(Self { client }))
    }

    /// Use a host-provided HTTP transport.
    #[uniffi::constructor]
    pub fn with_transport(
        profile: String,
        transport: Arc<dyn FfiTransport>,
    ) -> Result<Arc<Self>, FfiError> {
        let client = build(
            &profile,
            None,
            Arc::new(CallbackTransport(transport)) as Arc<dyn CoreTransport>,
        )?;
        Ok(Arc::new(Self { client }))
    }

    /// Use a host-provided transport and route every profile through `base_url`.
    #[uniffi::constructor]
    pub fn with_base_url_and_transport(
        profile: String,
        base_url: String,
        transport: Arc<dyn FfiTransport>,
    ) -> Result<Arc<Self>, FfiError> {
        let client = build(
            &profile,
            Some(base_url),
            Arc::new(CallbackTransport(transport)) as Arc<dyn CoreTransport>,
        )?;
        Ok(Arc::new(Self { client }))
    }

    /// Create a fresh identity with a random `deviceId`.
    pub fn new_session(&self) -> Arc<NcmSession> {
        Arc::new(NcmSession {
            store: ncm_core::SessionStore::new(self.client.core().new_session()),
        })
    }

    /// Register an anonymous identity (`MUSIC_A`) in `session`.
    pub async fn register_anonymous(&self, session: Arc<NcmSession>) -> Result<(), FfiError> {
        ncm_flows::identity::register_anonymous_store(&self.client, &session.store).await?;
        Ok(())
    }

    /// Log in with an email address and plaintext password.
    pub async fn login_email(
        &self,
        session: Arc<NcmSession>,
        email: String,
        password: String,
    ) -> Result<(), FfiError> {
        ncm_flows::login::email_store(&self.client, &session.store, &email, &password).await?;
        Ok(())
    }

    /// Log in with a phone number and plaintext password.
    #[uniffi::method(default(countrycode = None, secure_captcha = None))]
    pub async fn login_cellphone_password(
        &self,
        session: Arc<NcmSession>,
        phone: String,
        password: String,
        countrycode: Option<String>,
        secure_captcha: Option<String>,
    ) -> Result<(), FfiError> {
        ncm_flows::login::cellphone_password_store(
            &self.client,
            &session.store,
            &phone,
            &password,
            countrycode.as_deref(),
            secure_captcha.as_deref(),
        )
        .await?;
        Ok(())
    }

    /// Log in with a phone number and SMS verification code.
    #[uniffi::method(default(countrycode = None, secure_captcha = None))]
    pub async fn login_cellphone_captcha(
        &self,
        session: Arc<NcmSession>,
        phone: String,
        captcha: String,
        countrycode: Option<String>,
        secure_captcha: Option<String>,
    ) -> Result<(), FfiError> {
        ncm_flows::login::cellphone_captcha_store(
            &self.client,
            &session.store,
            &phone,
            &captcha,
            countrycode.as_deref(),
            secure_captcha.as_deref(),
        )
        .await?;
        Ok(())
    }

    /// Build the URL encoded in a QR login image.
    pub fn login_qr_url(&self, key: String) -> String {
        ncm_flows::login::qr_url(&key)
    }

    /// Report an actual playback and return both upstream JSON bodies.
    ///
    /// The optional time is elapsed seconds in HTTP query text form. A failure
    /// exposes the stage and any accepted first response. Replaying can duplicate events.
    #[uniffi::method(default(time = None))]
    pub async fn scrobble(
        &self,
        session: Arc<NcmSession>,
        song_id: String,
        source_id: String,
        time: Option<String>,
    ) -> Result<ScrobbleReceipt, FfiScrobbleError> {
        let receipt = ncm_flows::playback::scrobble(
            &self.client,
            &session.store,
            &song_id,
            &source_id,
            time.as_deref(),
        )
        .await?;
        Ok(ScrobbleReceipt {
            startplay: json_string(receipt.startplay),
            play: json_string(receipt.play),
        })
    }

    /// Report an observed desktop playback using two acknowledged NCBL uploads.
    pub async fn scrobble_v1(
        &self,
        session: Arc<NcmSession>,
        args: ScrobbleV1Args,
    ) -> Result<ScrobbleV1Receipt, FfiScrobbleError> {
        let args = args.try_into()?;
        let receipt = ncm_flows::playback::scrobble_v1(&self.client, &session.store, &args).await?;
        Ok(ScrobbleV1Receipt {
            plv: receipt.plv.into(),
            pld: receipt.pld.into(),
        })
    }

    /// Register only when `session` has no identity yet.
    pub async fn ensure_anonymous(&self, session: Arc<NcmSession>) -> Result<(), FfiError> {
        ncm_flows::identity::ensure_anonymous_store(&self.client, &session.store).await?;
        Ok(())
    }

    /// Explicitly perform the xeapi key exchange (normally automatic).
    pub async fn ensure_xeapi(&self, session: Arc<NcmSession>) -> Result<(), FfiError> {
        self.client
            .core()
            .ensure_xeapi_store(&session.store)
            .await?;
        Ok(())
    }

    /// Call an endpoint that is not in the generated registry.
    pub async fn raw_call(
        &self,
        session: Arc<NcmSession>,
        path: String,
        params: HashMap<String, String>,
        envelope: Option<FfiEnvelope>,
    ) -> Result<String, FfiError> {
        let mut call = self
            .client
            .core()
            .raw(path)
            .params(params.into_iter().collect());
        if let Some(envelope) = envelope {
            call = call.envelope(envelope.into());
        }
        let decoded = call.execute_raw_store(&session.store).await?;
        Ok(decoded
            .json
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".into()))
    }

    /// Like [`Self::raw_call`] but returns the full decoded response.
    pub async fn raw_call_raw(
        &self,
        session: Arc<NcmSession>,
        path: String,
        params: HashMap<String, String>,
        envelope: Option<FfiEnvelope>,
    ) -> Result<FfiRawResponse, FfiError> {
        let mut call = self
            .client
            .core()
            .raw(path)
            .params(params.into_iter().collect());
        if let Some(envelope) = envelope {
            call = call.envelope(envelope.into());
        }
        let decoded = call.execute_raw_store(&session.store).await?;
        Ok(raw_response(decoded))
    }
}

fn raw_response(decoded: ncm_core::DecodedResponse) -> FfiRawResponse {
    FfiRawResponse {
        status: decoded.status.as_u16(),
        headers: decoded
            .headers
            .iter()
            .map(|(name, value)| FfiHeader {
                name: name.as_str().to_owned(),
                value: String::from_utf8_lossy(value.as_bytes()).into_owned(),
            })
            .collect(),
        body: decoded.body.to_vec(),
        json: decoded.json.map(|value| value.to_string()),
        location: decoded.location,
    }
}

fn json_string(value: serde_json::Value) -> String {
    serde_json::to_string(&value).unwrap_or_else(|_| "null".into())
}

// endregion
