//! Voice synthesis spoofing data.

use crate::types::Voice;
use rand::seq::SliceRandom;
use rand::Rng;
use std::sync::OnceLock;

/// Embedded voices data.
const VOICES_JSON: &str = include_str!("../../../data/voices.json");

/// Voices grouped by OS.
static VOICES: OnceLock<serde_json::Value> = OnceLock::new();

fn load_voices() -> &'static serde_json::Value {
    VOICES.get_or_init(|| {
        serde_json::from_str(VOICES_JSON).unwrap_or(serde_json::Value::Null)
    })
}

/// Generate a random subset of voices for the given OS.
pub fn generate_random_voice_subset(target_os: &str) -> Vec<Voice> {
    let voices_data = load_voices();
    let os_key = match target_os {
        "macos" => "mac",
        "windows" => "win",
        "linux" => "lin",
        other => other,
    };

    let os_voices = match voices_data.get(os_key) {
        Some(v) => v,
        None => return Vec::new(),
    };

    let all_voices: Vec<Voice> = match serde_json::from_value(os_voices.clone()) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };

    if all_voices.is_empty() {
        return Vec::new();
    }

    // Select a random subset (40-80% of available voices)
    let mut rng = rand::thread_rng();
    let pct = rng.gen_range(40..=80);
    let count = (pct as f64 / 100.0 * all_voices.len() as f64).round() as usize;

    all_voices
        .choose_multiple(&mut rng, count.max(1).min(all_voices.len()))
        .cloned()
        .collect()
}
