//! Typed UniFFI surface ("option A") over the single generated `ncm-api` crate.
//!
//! One client can call every endpoint: each generated API resolves its source
//! platform (and therefore its runtime fingerprint) from the builder's `PLATFORM`.
//! The dynamic `raw_call` escape hatch stays available for unknown endpoints.

uniffi::setup_scaffolding!();

use std::collections::HashMap;
use std::sync::Arc;

use ncm_api::prelude::{
    CommentAddSetters, RequestBuilder, SearchGetSetters, SongDownloadUrlSetters, SongUrlSetters,
    SongUrlV1Setters,
};
use ncm_api::{Client, Level, Platform};
use ncm_transport_reqwest::ReqwestTransport;
use tokio::runtime::Runtime;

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

// ---------------------------------------------------------------------------
// Typed enums
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiLevel {
    Standard,
    Higher,
    Exhigh,
    Lossless,
    Hires,
    Jyeffect,
    Dolby,
    Vivid,
    Jymaster,
    Sky,
}

impl From<FfiLevel> for Level {
    fn from(value: FfiLevel) -> Self {
        match value {
            FfiLevel::Standard => Level::Standard,
            FfiLevel::Higher => Level::Higher,
            FfiLevel::Exhigh => Level::Exhigh,
            FfiLevel::Lossless => Level::Lossless,
            FfiLevel::Hires => Level::Hires,
            FfiLevel::Jyeffect => Level::Jyeffect,
            FfiLevel::Dolby => Level::Dolby,
            FfiLevel::Vivid => Level::Vivid,
            FfiLevel::Jymaster => Level::Jymaster,
            FfiLevel::Sky => Level::Sky,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiImmerseType {
    C51,
    C512,
    Ste,
    Ste2,
    Aac,
    Aac2,
}

impl From<FfiImmerseType> for ncm_api::ImmerseType {
    fn from(value: FfiImmerseType) -> Self {
        match value {
            FfiImmerseType::C51 => ncm_api::ImmerseType::C51,
            FfiImmerseType::C512 => ncm_api::ImmerseType::C512,
            FfiImmerseType::Ste => ncm_api::ImmerseType::Ste,
            FfiImmerseType::Ste2 => ncm_api::ImmerseType::Ste2,
            FfiImmerseType::Aac => ncm_api::ImmerseType::Aac,
            FfiImmerseType::Aac2 => ncm_api::ImmerseType::Aac2,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiSearchType {
    Song,
    Album,
    Artist,
    Playlist,
    User,
    Mv,
    Lyric,
    DjRadio,
    Video,
    Comprehensive,
}

impl From<FfiSearchType> for ncm_api::SearchType {
    fn from(value: FfiSearchType) -> Self {
        match value {
            FfiSearchType::Song => ncm_api::SearchType::Song,
            FfiSearchType::Album => ncm_api::SearchType::Album,
            FfiSearchType::Artist => ncm_api::SearchType::Artist,
            FfiSearchType::Playlist => ncm_api::SearchType::Playlist,
            FfiSearchType::User => ncm_api::SearchType::User,
            FfiSearchType::Mv => ncm_api::SearchType::Mv,
            FfiSearchType::Lyric => ncm_api::SearchType::Lyric,
            FfiSearchType::DjRadio => ncm_api::SearchType::DjRadio,
            FfiSearchType::Video => ncm_api::SearchType::Video,
            FfiSearchType::Comprehensive => ncm_api::SearchType::Comprehensive,
        }
    }
}

// ---------------------------------------------------------------------------
// Typed records
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, uniffi::Record)]
pub struct SongUrlArgs {
    pub id: Vec<u64>,
    pub br: Option<u64>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SongUrlV1Args {
    pub ids: Vec<u64>,
    pub level: FfiLevel,
    pub immerse_type: Option<FfiImmerseType>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SearchGetArgs {
    pub keyword: String,
    pub search_type: FfiSearchType,
    pub limit: Option<u64>,
    pub offset: Option<u64>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct CommentAddArgs {
    /// 0 song / 1 mv / 2 playlist / 3 album / 4 dj / 5 video / 6 event / 7 voice
    pub resource_type: u64,
    pub id: u64,
    pub content: String,
    /// 易盾 v3 token; required by upstream, supplied by the host.
    pub anti_cheat_token: Option<String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SongDownloadUrlArgs {
    pub song_id: u64,
    pub level: FfiLevel,
    pub unblock: Option<bool>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SongUrlItem {
    pub id: u64,
    pub url: Option<String>,
    pub br: Option<u64>,
    pub size: Option<u64>,
    pub fee: Option<u64>,
    pub level: Option<String>,
    pub encode_type: Option<String>,
    /// Raw JSON string; a non-null value means the upstream only returned a trial.
    pub free_trial_info: Option<String>,
}

impl From<ncm_api::SongUrlItem> for SongUrlItem {
    fn from(item: ncm_api::SongUrlItem) -> Self {
        Self {
            id: item.id,
            url: item.url,
            br: item.br,
            size: item.size,
            fee: item.fee,
            level: item.level,
            encode_type: item.encode_type,
            free_trial_info: item.free_trial_info.map(|value| value.to_string()),
        }
    }
}

// ---------------------------------------------------------------------------
// Client
// ---------------------------------------------------------------------------

#[derive(uniffi::Object)]
pub struct NcmClient {
    client: Client,
    runtime: Runtime,
}

/// A session is an independent mutable identity.
///
/// Hosts can create many sessions, share one client across them, and use the
/// same session from multiple threads.
#[derive(uniffi::Object)]
pub struct NcmSession {
    store: ncm_core::SessionStore,
}

fn build(profile: &str, base_url: Option<String>) -> Result<(Client, Runtime), FfiError> {
    let platform = match profile {
        "pc" => Platform::Pc,
        "android" => Platform::Android,
        "web" => Platform::Web,
        other => {
            return Err(FfiError::Unsupported {
                message: format!(
                    "unknown profile {other:?}; expected \"pc\", \"android\" or \"web\""
                ),
            });
        }
    };

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| FfiError::Client {
            message: format!("tokio runtime: {error}"),
        })?;
    let transport = ReqwestTransport::new().map_err(|error| FfiError::Client {
        message: format!("transport: {error}"),
    })?;

    let mut builder = ncm_core::Client::builder()
        .default_platform(platform)
        .transport(transport);
    if let Some(base) = base_url {
        builder = builder.base_url(base);
    }
    Ok((Client::from_core(builder.build()), runtime))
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

#[uniffi::export]
impl NcmClient {
    /// `profile` only selects the default fingerprint for raw calls; every
    /// generated endpoint uses the platform recorded in its metadata.
    ///
    /// Methods are blocking and own a Tokio runtime. Do not call them from
    /// inside an existing Tokio runtime.
    #[uniffi::constructor]
    pub fn new(profile: String) -> Result<Arc<Self>, FfiError> {
        let (client, runtime) = build(&profile, None)?;
        Ok(Arc::new(Self { client, runtime }))
    }

    /// Useful for tests and for fronting upstream with your own proxy.
    #[uniffi::constructor]
    pub fn with_base_url(profile: String, base_url: String) -> Result<Arc<Self>, FfiError> {
        let (client, runtime) = build(&profile, Some(base_url))?;
        Ok(Arc::new(Self { client, runtime }))
    }

    /// Create a fresh identity with a random `deviceId`.
    pub fn new_session(&self) -> Arc<NcmSession> {
        Arc::new(NcmSession {
            store: ncm_core::SessionStore::new(self.client.core().new_session()),
        })
    }

    /// Register an anonymous identity (`MUSIC_A`) in `session`.
    pub fn register_anonymous(&self, session: Arc<NcmSession>) -> Result<(), FfiError> {
        self.block_on(ncm_flows::identity::register_anonymous_store(
            &self.client,
            &session.store,
        ))?;
        Ok(())
    }

    /// Register only when `session` has no identity yet.
    pub fn ensure_anonymous(&self, session: Arc<NcmSession>) -> Result<(), FfiError> {
        self.block_on(ncm_flows::identity::ensure_anonymous_store(
            &self.client,
            &session.store,
        ))?;
        Ok(())
    }

    /// Explicitly perform the xeapi key exchange (normally automatic).
    pub fn ensure_xeapi(&self, session: Arc<NcmSession>) -> Result<(), FfiError> {
        self.block_on(self.client.core().ensure_xeapi_store(&session.store))?;
        Ok(())
    }

    /// PC / eapi: `/song/url`
    pub fn song_url(
        &self,
        session: Arc<NcmSession>,
        args: SongUrlArgs,
    ) -> Result<Vec<SongUrlItem>, FfiError> {
        let mut builder = self.client.song_url().ids(args.id);
        if let Some(br) = args.br {
            builder = builder.br(br);
        }
        let response = self.block_on(builder.execute_store(&session.store))?;
        Ok(response
            .into_result()?
            .into_iter()
            .map(SongUrlItem::from)
            .collect())
    }

    /// Android / xeapi: `/song/url/v1`
    pub fn song_url_v1(
        &self,
        session: Arc<NcmSession>,
        args: SongUrlV1Args,
    ) -> Result<Vec<SongUrlItem>, FfiError> {
        let mut builder = self
            .client
            .song_url_v1()
            .ids(args.ids)
            .level(args.level.into());
        if let Some(immerse) = args.immerse_type {
            builder = builder.immerse_type(immerse.into());
        }
        let response = self.block_on(builder.execute_store(&session.store))?;
        Ok(response
            .into_result()?
            .into_iter()
            .map(SongUrlItem::from)
            .collect())
    }

    /// PC / eapi: `/song/download/url`
    pub fn song_download_url(
        &self,
        session: Arc<NcmSession>,
        args: SongDownloadUrlArgs,
    ) -> Result<SongUrlItem, FfiError> {
        let mut builder = self
            .client
            .song_download_url()
            .song_id(args.song_id)
            .level(args.level.into());
        if let Some(unblock) = args.unblock {
            builder = builder.unblock(unblock);
        }
        let response = self.block_on(builder.execute_store(&session.store))?;
        Ok(response.into_result()?.into())
    }

    /// PC / eapi: `/search`. Returns raw JSON because the shape depends on the
    /// search type.
    pub fn search_get(
        &self,
        session: Arc<NcmSession>,
        args: SearchGetArgs,
    ) -> Result<String, FfiError> {
        let mut builder = self
            .client
            .search_get()
            .keyword(args.keyword)
            .search_type(args.search_type.into());
        if let Some(limit) = args.limit {
            builder = builder.limit(limit);
        }
        if let Some(offset) = args.offset {
            builder = builder.offset(offset);
        }
        let response = self.block_on(builder.execute_store(&session.store))?;
        Ok(json_string(response.into_result()?))
    }

    /// PC / weapi: `/user/account`
    pub fn user_account(&self, session: Arc<NcmSession>) -> Result<String, FfiError> {
        let response = self.block_on(self.client.user_account().execute_store(&session.store))?;
        Ok(json_string(response.into_result()?))
    }

    /// Android / xeapi: `/comment/add`
    pub fn comment_add(
        &self,
        session: Arc<NcmSession>,
        args: CommentAddArgs,
    ) -> Result<String, FfiError> {
        let mut builder = self
            .client
            .comment_add()
            .resource_type(args.resource_type)
            .resource_id(args.id)
            .content(args.content);
        if let Some(token) = args.anti_cheat_token {
            builder = builder.header_str("X-antiCheatToken", &token);
        }
        let response = self.block_on(builder.execute_store(&session.store))?;
        Ok(json_string(response.into_result()?))
    }

    /// Call an endpoint that is not in the generated registry.
    pub fn raw_call(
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
        let decoded = self.block_on(call.execute_raw_store(&session.store))?;
        Ok(decoded
            .json
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".into()))
    }
}

impl NcmClient {
    fn block_on<F: std::future::Future>(&self, future: F) -> F::Output {
        self.runtime.block_on(future)
    }
}

fn json_string(value: serde_json::Value) -> String {
    serde_json::to_string(&value).unwrap_or_else(|_| "null".into())
}
