//! Transport-agnostic pipeline for the NetEase Cloud Music (NCM) private API.
//!
//! The layering is deliberate:
//!
//! ```text
//! generated builder  (params, setters)
//!        |
//!        v
//!   CallSpec          (params + metadata + envelope override)
//!        |
//!        v
//!   Envelope          (host + prefix + body + headers + decoding)
//!        |
//!        v
//!   Transport         (bytes in, bytes out; no cookies, no redirects)
//! ```
//!
//! Everything above `Transport` is protocol semantics and is owned by this
//! crate; everything below it is I/O and is owned by the caller.

use std::future::Future;
use std::pin::Pin;

pub mod builder;
pub mod client;
pub mod envelope;
pub mod error;
pub mod session;
mod session_store;
pub mod transport;
pub mod types;
mod util;

pub use builder::{DynRequestBuilder, RequestBuilder};
pub use client::{ApiResponse, Client, ClientBuilder, ClientHandle, DecodedResponse, RawCall};
pub use envelope::{CallContext, DecodedBody, Envelope, EnvelopeRef};
pub use error::Error;
pub use session::{Session, XeapiState};
pub use session_store::{SessionSnapshot, SessionStore};
pub use transport::{BoxFuture, MockTransport, TcpTransport, Transport, TransportError};
pub use types::{
    AntiCheat, AntiCheatProvider, CallSpec, Clock, DecodeKind, EnvelopeId, ParamsMap, Platform,
    PlatformProfiles, Profile, RequestParams, Rng,
};

/// Convenience alias for boxed futures used at the public boundary.
pub type BoxedFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
