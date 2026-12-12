//! Business operations built on the generated NCM request builders.
//!
//! Flows derive endpoint-specific inputs, update credentials and interpret
//! results, including operations that complete in a single request.

pub mod identity;
pub mod login;
pub mod playback;
pub mod song;

pub use identity::{ensure_anonymous, register_anonymous};
pub use playback::{scrobble, scrobble_v1};
pub use song::download_url;
