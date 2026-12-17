//! Business operations built on the generated NCM request builders.
//!
//! Flows derive endpoint-specific inputs, update credentials and interpret
//! results, including operations that complete in a single request.

pub mod checktoken;
pub mod identity;
pub mod login;
pub mod playback;
pub mod song;

#[cfg(feature = "web-checktoken")]
mod webr1_cipher;
#[cfg(feature = "web-checktoken")]
mod webr1_payload;

#[cfg(feature = "web-checktoken")]
pub use checktoken::mint_web_d;
pub use identity::{ensure_anonymous, register_anonymous};
pub use playback::{scrobble, scrobble_v1};
pub use song::download_url;
