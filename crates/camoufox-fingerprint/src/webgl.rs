//! WebGL fingerprint sampling.

use crate::types::WebGLConfig;

/// Sample a random WebGL configuration for the given OS.
/// Full implementation uses SQLite in camoufox-core.
/// This returns None — the core crate handles WebGL via its own webgl module.
pub fn sample_webgl(target_os: &str) -> Option<WebGLConfig> {
    let _ = target_os;
    None
}
