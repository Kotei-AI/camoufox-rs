//! Fingerprint generation for Camoufox browser.
//!
//! Generates statistically-realistic device fingerprints that mimic
//! real-world browser traffic distribution.

pub mod error;
pub mod fonts;
pub mod generate;
pub mod presets;
pub mod types;
pub mod voices;
pub mod webgl;

pub use error::FingerprintError;
pub use generate::{generate_fingerprint, from_preset, generate_context_fingerprint};
pub use types::{
    CamoufoxConfig, Fingerprint, Geolocation, Locale, Navigator, Screen, WebGLConfig,
};
