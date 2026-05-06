//! Fingerprint generation logic.
//!
//! Equivalent to Python's `fingerprints.py` — generates realistic device
//! fingerprints using presets and randomization.

use crate::error::FingerprintError;
use crate::fonts::generate_random_font_subset;
use crate::presets::{get_random_preset, PresetEntry};
use crate::types::{AudioConfig, CamoufoxConfig, Fingerprint, Navigator, Screen};
use crate::voices::generate_random_voice_subset;
use crate::webgl::sample_webgl;
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::HashMap;

/// Generate a complete fingerprint, optionally filtered by OS.
pub fn generate_fingerprint(
    os_filter: Option<&str>,
    window: Option<(u32, u32)>,
) -> Result<Fingerprint, FingerprintError> {
    let preset = get_random_preset(os_filter)?;
    build_fingerprint_from_preset(preset, window)
}

/// Generate a fingerprint from a specific preset.
pub fn from_preset(
    preset: &PresetEntry,
    window: Option<(u32, u32)>,
) -> Result<Fingerprint, FingerprintError> {
    build_fingerprint_from_preset(preset, window)
}

/// Generate a context-level fingerprint with init script.
/// Returns config suitable for passing to browser context.
pub fn generate_context_fingerprint(
    os_filter: Option<&str>,
    _ff_version: Option<&str>,
    webrtc_ip: Option<&str>,
) -> Result<ContextFingerprint, FingerprintError> {
    let preset = get_random_preset(os_filter)?;
    let target_os = &preset.os;

    let fingerprint = build_fingerprint_from_preset(preset, None)?;

    let mut config = CamoufoxConfig::new();

    // Set navigator properties
    config.set("navigator:userAgent", fingerprint.navigator.user_agent.clone());
    config.set("navigator:platform", fingerprint.navigator.platform.clone());
    config.set(
        "navigator:hardwareConcurrency",
        fingerprint.navigator.hardware_concurrency as i64,
    );
    if let Some(dm) = fingerprint.navigator.device_memory {
        config.set("navigator:deviceMemory", dm);
    }
    config.set("navigator:language", fingerprint.navigator.language.clone());
    config.set(
        "navigator:languages",
        serde_json::Value::Array(
            fingerprint
                .navigator
                .languages
                .iter()
                .map(|l| serde_json::Value::String(l.clone()))
                .collect(),
        ),
    );

    // Set screen properties
    config.set("screen:width", fingerprint.screen.width as i64);
    config.set("screen:height", fingerprint.screen.height as i64);
    config.set("screen:colorDepth", fingerprint.screen.color_depth as i64);

    // Set WebRTC IP if provided
    if let Some(ip) = webrtc_ip {
        config.set("webrtc:ipAddress", ip.to_string());
    }

    // Set fonts
    config.set(
        "fonts",
        serde_json::Value::Array(
            fingerprint
                .fonts
                .iter()
                .map(|f| serde_json::Value::String(f.clone()))
                .collect(),
        ),
    );

    Ok(ContextFingerprint {
        config,
        target_os: target_os.clone(),
        fingerprint,
    })
}

/// Result of context fingerprint generation.
pub struct ContextFingerprint {
    pub config: CamoufoxConfig,
    pub target_os: String,
    pub fingerprint: Fingerprint,
}

fn build_fingerprint_from_preset(
    preset: &PresetEntry,
    window: Option<(u32, u32)>,
) -> Result<Fingerprint, FingerprintError> {
    let mut rng = rand::thread_rng();
    let target_os = &preset.os;

    // Extract navigator from preset data
    let navigator = extract_navigator(&preset.data)?;

    // Extract screen from preset data
    let mut screen = extract_screen(&preset.data)?;

    // Handle custom window size
    if let Some((w, h)) = window {
        handle_window_size(&mut screen, w, h);
    }

    // Generate fonts
    let fonts = generate_random_font_subset(target_os);

    // Generate voices
    let voices = generate_random_voice_subset(target_os);

    // Sample WebGL
    let webgl = sample_webgl(target_os);

    // Generate audio config
    let audio = AudioConfig {
        sample_rate: *[44100.0, 48000.0].choose(&mut rng).unwrap(),
        max_channel_count: *[2u32, 6, 8].choose(&mut rng).unwrap(),
        output_latency: rng.gen_range(0.001..0.03),
    };

    Ok(Fingerprint {
        navigator,
        screen,
        webgl,
        fonts,
        voices,
        audio,
    })
}

fn extract_navigator(
    data: &HashMap<String, serde_json::Value>,
) -> Result<Navigator, FingerprintError> {
    let get_str = |key: &str| -> String {
        data.get(key)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };

    let get_u32 = |key: &str| -> u32 {
        data.get(key)
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32
    };

    Ok(Navigator {
        user_agent: get_str("userAgent"),
        platform: get_str("platform"),
        hardware_concurrency: get_u32("hardwareConcurrency").max(1),
        device_memory: data.get("deviceMemory").and_then(|v| v.as_f64()),
        max_touch_points: get_u32("maxTouchPoints"),
        language: get_str("language"),
        languages: data
            .get("languages")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_else(|| vec!["en-US".to_string()]),
        do_not_track: data.get("doNotTrack").and_then(|v| v.as_str()).map(String::from),
        app_version: get_str("appVersion"),
        vendor: get_str("vendor"),
        oscpu: data.get("oscpu").and_then(|v| v.as_str()).map(String::from),
        build_id: data.get("buildID").and_then(|v| v.as_str()).map(String::from),
        product_sub: data.get("productSub").and_then(|v| v.as_str()).map(String::from),
    })
}

fn extract_screen(
    data: &HashMap<String, serde_json::Value>,
) -> Result<Screen, FingerprintError> {
    let get_u32 = |key: &str| -> u32 {
        data.get(key)
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32
    };

    let get_opt_u32 = |key: &str| -> Option<u32> {
        data.get(key).and_then(|v| v.as_u64()).map(|v| v as u32)
    };

    let get_opt_i32 = |key: &str| -> Option<i32> {
        data.get(key).and_then(|v| v.as_i64()).map(|v| v as i32)
    };

    Ok(Screen {
        width: get_u32("screenWidth").max(800),
        height: get_u32("screenHeight").max(600),
        avail_width: get_u32("availWidth"),
        avail_height: get_u32("availHeight"),
        color_depth: get_u32("colorDepth").max(24),
        pixel_depth: get_u32("pixelDepth").max(24),
        inner_width: get_opt_u32("innerWidth"),
        inner_height: get_opt_u32("innerHeight"),
        outer_width: get_opt_u32("outerWidth"),
        outer_height: get_opt_u32("outerHeight"),
        device_pixel_ratio: data
            .get("devicePixelRatio")
            .and_then(|v| v.as_f64())
            .unwrap_or(1.0),
        screen_x: get_opt_i32("screenX"),
        screen_y: get_opt_i32("screenY"),
    })
}

fn handle_window_size(screen: &mut Screen, outer_width: u32, outer_height: u32) {
    // Center window on screen
    if let Some(ref mut sx) = screen.screen_x {
        *sx += (screen.width as i32 - outer_width as i32) / 2;
    }
    screen.screen_y = Some((screen.height as i32 - outer_height as i32) / 2);

    // Update inner dimensions if set
    if let Some(ref mut iw) = screen.inner_width {
        let current_outer = screen.outer_width.unwrap_or(outer_width);
        *iw = (*iw as i32 + outer_width as i32 - current_outer as i32).max(0) as u32;
    }
    if let Some(ref mut ih) = screen.inner_height {
        let current_outer = screen.outer_height.unwrap_or(outer_height);
        *ih = (*ih as i32 + outer_height as i32 - current_outer as i32).max(0) as u32;
    }

    // Set outer dimensions
    screen.outer_width = Some(outer_width);
    screen.outer_height = Some(outer_height);
}
