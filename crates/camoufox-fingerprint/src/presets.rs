//! Load and manage fingerprint presets from embedded JSON data.

use crate::error::FingerprintError;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Raw preset data as stored in fingerprint-presets.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetEntry {
    pub os: String,
    #[serde(flatten)]
    pub data: HashMap<String, serde_json::Value>,
}

/// Embedded preset data (loaded once at runtime).
static PRESETS: OnceLock<Vec<PresetEntry>> = OnceLock::new();

/// Embedded fingerprint presets JSON.
const PRESETS_JSON: &str = include_str!("../../../data/fingerprint-presets.json");

fn load_presets() -> &'static Vec<PresetEntry> {
    PRESETS.get_or_init(|| {
        serde_json::from_str(PRESETS_JSON).unwrap_or_else(|e| {
            tracing::error!("Failed to parse fingerprint presets: {}", e);
            Vec::new()
        })
    })
}

/// Get a random preset, optionally filtered by OS.
pub fn get_random_preset(
    os_filter: Option<&str>,
) -> Result<&'static PresetEntry, FingerprintError> {
    let presets = load_presets();
    let mut rng = rand::thread_rng();

    let filtered: Vec<&PresetEntry> = match os_filter {
        Some(os) => presets.iter().filter(|p| p.os == os).collect(),
        None => presets.iter().collect(),
    };

    if filtered.is_empty() {
        return Err(FingerprintError::NoPresetsForOs(
            os_filter.unwrap_or("any").to_string(),
        ));
    }

    filtered
        .choose(&mut rng)
        .copied()
        .ok_or_else(|| FingerprintError::NoPresetsForOs("any".to_string()))
}

/// Get all available OS types from presets.
pub fn available_os_types() -> Vec<String> {
    let presets = load_presets();
    let mut os_types: Vec<String> = presets.iter().map(|p| p.os.clone()).collect();
    os_types.sort();
    os_types.dedup();
    os_types
}
