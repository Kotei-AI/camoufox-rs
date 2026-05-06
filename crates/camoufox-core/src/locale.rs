//! Statistical locale selection based on CLDR territory data.
//!
//! Port of Python's `locales.py` — selects random locales weighted by
//! real-world language population distribution per territory.

use camoufox_fingerprint::types::Locale;
use rand::distributions::WeightedIndex;
use rand::prelude::*;
use std::sync::OnceLock;

/// Embedded territory info XML from CLDR.
const TERRITORY_XML: &str = include_str!("../../../data/territoryInfo.xml");

/// Parsed territory data (loaded once).
static TERRITORY_DATA: OnceLock<TerritoryDatabase> = OnceLock::new();

/// Pre-parsed territory database.
struct TerritoryDatabase {
    territories: Vec<Territory>,
}

struct Territory {
    iso_code: String,
    population: f64,
    literacy_percent: f64,
    languages: Vec<LanguagePopulation>,
}

struct LanguagePopulation {
    language: String,
    population_percent: f64,
}

fn parse_territory_data() -> TerritoryDatabase {
    let mut territories = Vec::new();

    // Simple XML parsing without full XML crate — parse the specific structure
    // territoryInfo.xml has: <territory type="XX" population="N" literacyPercent="N">
    //   <languagePopulation type="lang" populationPercent="N"/>
    // </territory>

    let mut current_territory: Option<(String, f64, f64, Vec<LanguagePopulation>)> = None;

    for line in TERRITORY_XML.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("<territory ") {
            let iso = extract_attr(trimmed, "type").unwrap_or_default();
            let pop = extract_attr(trimmed, "population")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0);
            let lit = extract_attr(trimmed, "literacyPercent")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(100.0);

            // Check if self-closing
            if trimmed.ends_with("/>") {
                territories.push(Territory {
                    iso_code: iso,
                    population: pop,
                    literacy_percent: lit,
                    languages: Vec::new(),
                });
            } else {
                current_territory = Some((iso, pop, lit, Vec::new()));
            }
        } else if trimmed.starts_with("<languagePopulation ") {
            if let Some(ref mut terr) = current_territory {
                let lang = extract_attr(trimmed, "type").unwrap_or_default();
                let pct = extract_attr(trimmed, "populationPercent")
                    .and_then(|s| s.parse::<f64>().ok())
                    .unwrap_or(0.0);

                if !lang.is_empty() && pct > 0.0 {
                    terr.3.push(LanguagePopulation {
                        language: lang,
                        population_percent: pct,
                    });
                }
            }
        } else if trimmed.starts_with("</territory>") {
            if let Some((iso, pop, lit, langs)) = current_territory.take() {
                territories.push(Territory {
                    iso_code: iso,
                    population: pop,
                    literacy_percent: lit,
                    languages: langs,
                });
            }
        }
    }

    TerritoryDatabase { territories }
}

/// Extract an XML attribute value from a tag string.
fn extract_attr(tag: &str, attr_name: &str) -> Option<String> {
    let pattern = format!("{}=\"", attr_name);
    let start = tag.find(&pattern)? + pattern.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

fn get_territory_db() -> &'static TerritoryDatabase {
    TERRITORY_DATA.get_or_init(parse_territory_data)
}

/// Get a random locale based on territory ISO code.
/// Weighted by language population percentage in that territory.
pub fn locale_from_region(region: &str) -> Option<Locale> {
    let db = get_territory_db();
    let region_upper = region.to_uppercase();

    let territory = db
        .territories
        .iter()
        .find(|t| t.iso_code == region_upper)?;

    if territory.languages.is_empty() {
        return None;
    }

    let weights: Vec<f64> = territory
        .languages
        .iter()
        .map(|l| l.population_percent)
        .collect();

    let dist = WeightedIndex::new(&weights).ok()?;
    let mut rng = thread_rng();
    let idx = dist.sample(&mut rng);

    let language = territory.languages[idx]
        .language
        .replace('_', "-");

    Some(Locale {
        language,
        region: Some(region_upper),
        script: None,
    })
}

/// Get a random locale based on language code.
/// Weighted by total speakers of that language per territory.
pub fn locale_from_language(language: &str) -> Option<Locale> {
    let db = get_territory_db();

    let mut regions = Vec::new();
    let mut weights = Vec::new();

    for territory in &db.territories {
        for lang_pop in &territory.languages {
            if lang_pop.language == language || lang_pop.language.starts_with(&format!("{}_", language)) {
                let weight = lang_pop.population_percent
                    * territory.literacy_percent
                    / 10_000.0
                    * territory.population;
                if weight > 0.0 {
                    regions.push(territory.iso_code.clone());
                    weights.push(weight);
                }
            }
        }
    }

    if regions.is_empty() {
        return None;
    }

    let dist = WeightedIndex::new(&weights).ok()?;
    let mut rng = thread_rng();
    let idx = dist.sample(&mut rng);

    Some(Locale {
        language: language.to_string(),
        region: Some(regions[idx].clone()),
        script: None,
    })
}

/// Resolve locale from either a region code, language code, or full locale string.
pub fn resolve_locale(input: &str) -> Option<Locale> {
    // Full locale: "en-US", "zh-Hans-CN"
    if input.contains('-') {
        let parts: Vec<&str> = input.split('-').collect();
        if parts.len() >= 2 {
            let language = parts[0].to_string();
            let last = parts.last().unwrap().to_uppercase();
            // If last part is 2 chars, it's likely a region
            if last.len() == 2 {
                return Some(Locale {
                    language,
                    region: Some(last),
                    script: if parts.len() == 3 {
                        Some(parts[1].to_string())
                    } else {
                        None
                    },
                });
            }
        }
    }

    // 2-char uppercase: region code
    if input.len() == 2 && input.chars().all(|c| c.is_ascii_alphabetic()) {
        return locale_from_region(input);
    }

    // 2-3 char lowercase: language code
    if input.len() <= 3 && input.chars().all(|c| c.is_ascii_lowercase()) {
        return locale_from_language(input);
    }

    None
}
