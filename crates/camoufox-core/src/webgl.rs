//! WebGL fingerprint sampling from SQLite database.
//!
//! Port of Python's `webgl/sample.py` — samples WebGL vendor/renderer
//! combinations weighted by OS-specific probabilities.

use crate::error::CoreError;
use crate::paths;
use rand::distributions::WeightedIndex;
use rand::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// WebGL sample result from database.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebGLSample {
    pub vendor: String,
    pub renderer: String,
    #[serde(flatten)]
    pub data: HashMap<String, serde_json::Value>,
}

/// Get the path to the WebGL database.
fn webgl_db_path() -> PathBuf {
    // The database is bundled with the browser installation
    paths::install_dir().join("webgl_data.db")
}

/// Sample a random WebGL configuration based on OS probabilities.
///
/// # Arguments
/// * `os` - Operating system: "win", "mac", or "lin"
/// * `vendor` - Optional specific vendor to use
/// * `renderer` - Optional specific renderer to use
#[cfg(feature = "webgl")]
pub fn sample_webgl(
    os: &str,
    vendor: Option<&str>,
    renderer: Option<&str>,
) -> Result<WebGLSample, CoreError> {
    use rusqlite::Connection;

    let valid_os = ["win", "mac", "lin"];
    if !valid_os.contains(&os) {
        return Err(CoreError::LaunchFailed(format!(
            "Invalid OS for WebGL: {}. Must be one of: win, mac, lin",
            os
        )));
    }

    let db_path = webgl_db_path();
    if !db_path.exists() {
        return Err(CoreError::LaunchFailed(
            "WebGL database not found. It should be bundled with the browser installation."
                .to_string(),
        ));
    }

    let conn = Connection::open(&db_path)
        .map_err(|e| CoreError::LaunchFailed(format!("Failed to open WebGL DB: {}", e)))?;

    if let (Some(v), Some(r)) = (vendor, renderer) {
        // Specific vendor/renderer pair
        let query = format!(
            "SELECT vendor, renderer, data, {} FROM webgl_fingerprints WHERE vendor = ?1 AND renderer = ?2",
            os
        );
        let mut stmt = conn
            .prepare(&query)
            .map_err(|e| CoreError::LaunchFailed(e.to_string()))?;

        let result = stmt
            .query_row(rusqlite::params![v, r], |row| {
                let vendor: String = row.get(0)?;
                let renderer: String = row.get(1)?;
                let data_str: String = row.get(2)?;
                let prob: f64 = row.get(3)?;
                Ok((vendor, renderer, data_str, prob))
            })
            .map_err(|_| {
                CoreError::LaunchFailed(format!(
                    "No WebGL data found for vendor '{}' and renderer '{}'",
                    v, r
                ))
            })?;

        if result.3 <= 0.0 {
            return Err(CoreError::LaunchFailed(format!(
                "Vendor '{}' and renderer '{}' not valid for OS '{}'",
                v, r, os
            )));
        }

        let mut data: HashMap<String, serde_json::Value> =
            serde_json::from_str(&result.2).unwrap_or_default();
        data.insert("vendor".to_string(), serde_json::Value::String(result.0.clone()));
        data.insert("renderer".to_string(), serde_json::Value::String(result.1.clone()));

        return Ok(WebGLSample {
            vendor: result.0,
            renderer: result.1,
            data,
        });
    }

    // Random selection weighted by OS probability
    let query = format!(
        "SELECT vendor, renderer, data, {} FROM webgl_fingerprints WHERE {} > 0",
        os, os
    );
    let mut stmt = conn
        .prepare(&query)
        .map_err(|e| CoreError::LaunchFailed(e.to_string()))?;

    let rows: Vec<(String, String, String, f64)> = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, f64>(3)?,
            ))
        })
        .map_err(|e| CoreError::LaunchFailed(e.to_string()))?
        .filter_map(|r| r.ok())
        .collect();

    if rows.is_empty() {
        return Err(CoreError::LaunchFailed(format!(
            "No WebGL data found for OS: {}",
            os
        )));
    }

    let weights: Vec<f64> = rows.iter().map(|r| r.3).collect();
    let dist = WeightedIndex::new(&weights)
        .map_err(|e| CoreError::LaunchFailed(format!("WebGL weight error: {}", e)))?;

    let mut rng = thread_rng();
    let idx = dist.sample(&mut rng);
    let selected = &rows[idx];

    let mut data: HashMap<String, serde_json::Value> =
        serde_json::from_str(&selected.2).unwrap_or_default();
    data.insert("vendor".to_string(), serde_json::Value::String(selected.0.clone()));
    data.insert("renderer".to_string(), serde_json::Value::String(selected.1.clone()));

    Ok(WebGLSample {
        vendor: selected.0.clone(),
        renderer: selected.1.clone(),
        data,
    })
}

#[cfg(not(feature = "webgl"))]
pub fn sample_webgl(
    _os: &str,
    _vendor: Option<&str>,
    _renderer: Option<&str>,
) -> Result<WebGLSample, CoreError> {
    Err(CoreError::LaunchFailed(
        "WebGL feature not enabled. Compile with `--features webgl`".to_string(),
    ))
}
