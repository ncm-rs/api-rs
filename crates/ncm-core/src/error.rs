use crate::transport::TransportError;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("transport: {0}")]
    Transport(#[from] TransportError),

    #[error("crypto: {0}")]
    Crypto(#[from] ncm_crypto::CryptoError),

    #[error("build: {0}")]
    Build(String),

    #[error("decode: {0}")]
    Decode(String),

    /// The upstream answered, but `body.code != 200`.
    #[error("api error {code}: {msg}")]
    Api { code: i32, msg: String },

    #[error("auth required (code {code})")]
    AuthRequired { code: i32 },

    #[error("unsupported: {0}")]
    Unsupported(String),

    #[error("xeapi server key missing; perform /api/bsr/sk/get first")]
    MissingXeapiKey,

    /// The originating session changed before completion. A sent write may have reached upstream.
    #[error("session changed while the request was in flight")]
    SessionChanged,

    #[error("anti-cheat provider not configured for this endpoint")]
    AntiCheatUnavailable,

    #[error("anti-cheat: {0}")]
    AntiCheat(String),

    #[error("json: {0}")]
    Json(#[from] serde_json::Error),

    #[error("http: {0}")]
    Http(#[from] http::Error),
}
