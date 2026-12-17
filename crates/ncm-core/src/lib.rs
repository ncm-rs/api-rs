//! Transport-agnostic pipeline for the NetEase Cloud Music (NCM) private API.
//!
//! Generated builders and [raw calls](Client::raw) supply a [`CallSpec`].
//! Core seals the request for its platform and session, delegates HTTP I/O to
//! [`Transport`], applies response cookies and decodes the response. Both entry
//! points share the same handshake, retry and session consistency rules.
//! Endpoint-specific fields and credential updates belong to the caller.

use std::future::Future;
use std::pin::Pin;

pub mod builder;
pub mod check_token;
pub mod client;
pub mod envelope;
pub mod error;
pub mod session;
mod session_store;
pub mod transport;
pub mod types;
mod util;

pub use builder::{CheckTokenBuilder, DynRequestBuilder, RequestBuilder};
pub use check_token::{build_android_token, build_web_token, random_check_token};
pub use client::{
    ApiResponse, Client, ClientBuilder, ClientHandle, DecodedResponse, RawCall, RequestSession,
};
pub use envelope::{CallContext, DecodedBody, Envelope, EnvelopeRef};
pub use error::Error;
pub use session::{Session, XeapiState};
pub use session_store::{SessionSnapshot, SessionStore};
pub use transport::{BoxFuture, MockTransport, TcpTransport, Transport, TransportError};
pub use types::{
    AntiCheat, CallSpec, CheckToken, CheckTokenPolicy, CheckTokenStore, Clock, DecodeKind,
    EnvelopeId, ParamsMap, Platform, PlatformProfiles, Profile, RequestHost, RequestParams, Rng,
};

/// Convenience alias for boxed futures used at the public boundary.
pub type BoxedFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
