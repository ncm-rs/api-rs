//! Operations that need more than one HTTP request.

pub mod identity;
pub mod song;

pub use identity::{ensure_anonymous, register_anonymous};
pub use song::download_url;
