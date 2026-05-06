use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Camoufox not installed. Run `camoufox fetch` first.")]
    NotInstalled,

    #[error("Unsupported OS: {0}")]
    UnsupportedOs(String),

    #[error("Unsupported architecture: {0}")]
    UnsupportedArch(String),

    #[error("Browser binary not found at: {0}")]
    BinaryNotFound(String),

    #[error("Failed to launch browser: {0}")]
    LaunchFailed(String),

    #[error("Failed to download: {0}")]
    DownloadFailed(String),

    #[error("Invalid proxy: {0}")]
    InvalidProxy(String),

    #[error("GeoIP lookup failed: {0}")]
    GeoIpError(String),

    #[error("Version not found: {0}")]
    VersionNotFound(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Fingerprint error: {0}")]
    Fingerprint(#[from] camoufox_fingerprint::FingerprintError),

    #[error("Zip error: {0}")]
    Zip(#[from] zip::result::ZipError),
}
