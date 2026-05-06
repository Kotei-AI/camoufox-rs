use thiserror::Error;

#[derive(Debug, Error)]
pub enum FingerprintError {
    #[error("No presets available for OS: {0}")]
    NoPresetsForOs(String),

    #[error("Invalid fingerprint preset: {0}")]
    InvalidPreset(String),

    #[error("Failed to parse data file: {0}")]
    ParseError(String),

    #[error("Invalid locale: {0}")]
    InvalidLocale(String),

    #[error("Unknown territory: {0}")]
    UnknownTerritory(String),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),
}
