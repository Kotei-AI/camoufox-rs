//! Core library for launching and managing Camoufox browser.
//!
//! Handles binary management, GeoIP resolution, configuration,
//! and browser process lifecycle.

pub mod binary;
pub mod config;
pub mod error;
pub mod geoip;
pub mod launch;
pub mod locale;
pub mod paths;
pub mod proxy;
pub mod version;
pub mod virtdisplay;
pub mod webgl;

pub use config::CamoufoxOptions;
pub use error::CoreError;
pub use launch::LaunchedBrowser;
pub use version::{find_installed_version, list_installed, resolve_browser_path};

// Re-export fingerprint crate
pub use camoufox_fingerprint;
