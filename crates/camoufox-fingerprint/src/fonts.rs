//! Font list management and random subset generation.

use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Embedded fonts data.
const FONTS_JSON: &str = include_str!("../../../data/fonts.json");

/// OS font lists: { "win": [...], "mac": [...], "lin": [...] }
static OS_FONTS: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();

fn load_os_fonts() -> &'static HashMap<String, Vec<String>> {
    OS_FONTS.get_or_init(|| {
        serde_json::from_str(FONTS_JSON).unwrap_or_default()
    })
}

/// CreepJS OS marker fonts used for OS detection.
const MACOS_MARKER_FONTS: &[&str] = &[
    "Helvetica Neue",
    "PingFang HK",
    "PingFang SC",
    "PingFang TC",
];

const LINUX_MARKER_FONTS: &[&str] = &["Arimo", "Cousine", "Tinos", "Twemoji Mozilla"];

const WINDOWS_MARKER_FONTS: &[&str] = &["Segoe UI", "Tahoma", "Cambria Math", "Nirmala UI"];

/// Essential fonts per OS that must always be included.
const ESSENTIAL_FONTS_MACOS: &[&str] = &[
    "Arial", "Helvetica", "Times New Roman", "Courier New", "Verdana",
    "Georgia", "Trebuchet MS", "Tahoma", "Helvetica Neue", "Lucida Grande",
    "Menlo", "Monaco", "Geneva", "PingFang HK", "PingFang SC", "PingFang TC",
];

const ESSENTIAL_FONTS_WINDOWS: &[&str] = &[
    "Arial", "Times New Roman", "Courier New", "Verdana", "Georgia",
    "Trebuchet MS", "Tahoma", "Segoe UI", "Calibri", "Cambria Math",
    "Nirmala UI", "Consolas",
];

const ESSENTIAL_FONTS_LINUX: &[&str] = &[
    "Arimo", "Cousine", "Tinos", "Twemoji Mozilla",
    "Noto Sans Devanagari", "Noto Sans JP", "Noto Sans KR",
    "Noto Sans SC", "Noto Sans TC",
];

/// Generate a random subset of fonts for the given OS.
/// Picks 30-78% of non-essential fonts, always includes essential + marker fonts.
pub fn generate_random_font_subset(target_os: &str) -> Vec<String> {
    let os_fonts = load_os_fonts();
    let os_key = match target_os {
        "macos" => "mac",
        "windows" => "win",
        "linux" => "lin",
        other => other,
    };

    let full_list = match os_fonts.get(os_key) {
        Some(fonts) => fonts,
        None => return Vec::new(),
    };

    let (essential, markers): (&[&str], &[&str]) = match target_os {
        "windows" => (ESSENTIAL_FONTS_WINDOWS, WINDOWS_MARKER_FONTS),
        "linux" => (ESSENTIAL_FONTS_LINUX, LINUX_MARKER_FONTS),
        _ => (ESSENTIAL_FONTS_MACOS, MACOS_MARKER_FONTS),
    };

    let essential_set: HashSet<&str> = essential.iter().copied().collect();

    // Split into essential and non-essential
    let mut result: Vec<String> = full_list
        .iter()
        .filter(|f| essential_set.contains(f.as_str()))
        .cloned()
        .collect();

    let non_essential: Vec<&String> = full_list
        .iter()
        .filter(|f| !essential_set.contains(f.as_str()))
        .collect();

    // Random percentage between 30-78%
    let mut rng = rand::thread_rng();
    let pct = rng.gen_range(30..=78);
    let count = (pct as f64 / 100.0 * non_essential.len() as f64).round() as usize;

    // Randomly select non-essential fonts
    let selected: Vec<String> = non_essential
        .choose_multiple(&mut rng, count.min(non_essential.len()))
        .map(|s| (*s).clone())
        .collect();
    result.extend(selected);

    // Ensure marker fonts are present
    let existing: HashSet<String> = result.iter().cloned().collect();
    for marker in markers {
        if !existing.contains(*marker) {
            result.push(marker.to_string());
        }
    }

    result
}
