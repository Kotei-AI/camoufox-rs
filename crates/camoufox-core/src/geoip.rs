//! GeoIP lookup using MaxMind databases.

use crate::error::CoreError;
use crate::paths::geoip_dir;
use camoufox_fingerprint::types::{Geolocation, Locale};
use std::net::IpAddr;
use std::path::PathBuf;
use std::str::FromStr;

/// Path to the MMDB file.
fn mmdb_path(ip_version: &str) -> PathBuf {
    geoip_dir().join("mmdb").join(format!("geolite2-{}.mmdb", ip_version))
}

/// Check if GeoIP database is installed.
pub fn is_geoip_installed() -> bool {
    mmdb_path("ipv4").exists()
}

/// Lookup geolocation for an IP address.
#[cfg(feature = "geoip")]
pub fn get_geolocation(ip: &str) -> Result<Geolocation, CoreError> {
    let ip_version = if ip.contains(':') { "ipv6" } else { "ipv4" };
    let db_path = mmdb_path(ip_version);

    if !db_path.exists() {
        return Err(CoreError::GeoIpError(
            "GeoIP database not installed. Run `camoufox fetch` with geoip enabled.".to_string(),
        ));
    }

    let reader = maxminddb::Reader::open_readfile(&db_path)
        .map_err(|e| CoreError::GeoIpError(e.to_string()))?;

    let addr: IpAddr = IpAddr::from_str(ip)
        .map_err(|e| CoreError::GeoIpError(format!("Invalid IP: {}", e)))?;

    let result: maxminddb::geoip2::City = reader
        .lookup(addr)
        .map_err(|e| CoreError::GeoIpError(format!("Lookup failed: {}", e)))?;

    let longitude = result
        .location
        .as_ref()
        .and_then(|l| l.longitude)
        .unwrap_or(0.0);
    let latitude = result
        .location
        .as_ref()
        .and_then(|l| l.latitude)
        .unwrap_or(0.0);
    let timezone = result
        .location
        .as_ref()
        .and_then(|l| l.time_zone)
        .unwrap_or("UTC")
        .to_string();
    let iso_code = result
        .country
        .as_ref()
        .and_then(|c| c.iso_code)
        .unwrap_or("US")
        .to_string();

    Ok(Geolocation {
        locale: Locale {
            language: "en".to_string(), // TODO: statistical locale selection
            region: Some(iso_code),
            script: None,
        },
        longitude,
        latitude,
        timezone,
        accuracy: result.location.as_ref().and_then(|l| l.accuracy_radius).map(|r| r as f64),
    })
}

#[cfg(not(feature = "geoip"))]
pub fn get_geolocation(_ip: &str) -> Result<Geolocation, CoreError> {
    Err(CoreError::GeoIpError(
        "GeoIP feature not enabled. Compile with `--features geoip`".to_string(),
    ))
}
