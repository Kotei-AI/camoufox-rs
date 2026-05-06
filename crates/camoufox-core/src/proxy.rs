//! Proxy handling and IP resolution.

use crate::error::CoreError;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Proxy configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proxy {
    pub server: String,
    pub username: Option<String>,
    pub password: Option<String>,
    pub bypass: Option<String>,
}

impl Proxy {
    /// Build a proxy URL string with embedded credentials.
    pub fn as_url(&self) -> String {
        let re = Regex::new(r"^(?:(?P<schema>\w+)://)?(?P<url>.*?)(?::(?P<port>\d+))?$").unwrap();

        if let Some(caps) = re.captures(&self.server) {
            let schema = caps.name("schema").map(|m| m.as_str()).unwrap_or("http");
            let url = caps.name("url").map(|m| m.as_str()).unwrap_or("");
            let port = caps.name("port").map(|m| m.as_str());

            let mut result = format!("{}://", schema);
            if let Some(ref user) = self.username {
                result.push_str(user);
                if let Some(ref pass) = self.password {
                    result.push(':');
                    result.push_str(pass);
                }
                result.push('@');
            }
            result.push_str(url);
            if let Some(p) = port {
                result.push(':');
                result.push_str(p);
            }
            result
        } else {
            self.server.clone()
        }
    }

    /// Convert to Playwright-compatible proxy dict.
    pub fn as_playwright_proxy(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        map.insert("server".to_string(), self.server.clone());
        if let Some(ref u) = self.username {
            map.insert("username".to_string(), u.clone());
        }
        if let Some(ref p) = self.password {
            map.insert("password".to_string(), p.clone());
        }
        map
    }
}

/// Validate an IPv4 address.
pub fn valid_ipv4(ip: &str) -> bool {
    let re = Regex::new(r"^(?:[0-9]{1,3}\.){3}[0-9]{1,3}$").unwrap();
    re.is_match(ip)
}

/// Validate an IPv6 address.
pub fn valid_ipv6(ip: &str) -> bool {
    let re = Regex::new(r"^(([0-9a-fA-F]{0,4}:){1,7}[0-9a-fA-F]{0,4})$").unwrap();
    re.is_match(ip)
}

/// Validate any IP address.
pub fn validate_ip(ip: &str) -> Result<(), CoreError> {
    if !valid_ipv4(ip) && !valid_ipv6(ip) {
        return Err(CoreError::InvalidProxy(format!("Invalid IP: {}", ip)));
    }
    Ok(())
}

/// Resolve public IP through a proxy.
pub async fn public_ip(proxy: Option<&str>) -> Result<String, CoreError> {
    let urls = [
        "https://api.ipify.org",
        "https://checkip.amazonaws.com",
        "https://ipinfo.io/ip",
        "https://icanhazip.com",
        "https://ifconfig.co/ip",
        "https://ipecho.net/plain",
    ];

    let client = match proxy {
        Some(proxy_url) => {
            let p = reqwest::Proxy::all(proxy_url)
                .map_err(|e| CoreError::InvalidProxy(e.to_string()))?;
            reqwest::Client::builder()
                .proxy(p)
                .danger_accept_invalid_certs(true)
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .map_err(|e| CoreError::InvalidProxy(e.to_string()))?
        }
        None => reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .map_err(|e| CoreError::InvalidProxy(e.to_string()))?,
    };

    let mut last_err = None;
    for url in &urls {
        match client.get(*url).send().await {
            Ok(resp) => {
                if let Ok(text) = resp.text().await {
                    let ip = text.trim().to_string();
                    if validate_ip(&ip).is_ok() {
                        return Ok(ip);
                    }
                }
            }
            Err(e) => {
                last_err = Some(e.to_string());
            }
        }
    }

    Err(CoreError::InvalidProxy(format!(
        "Failed to resolve public IP: {}",
        last_err.unwrap_or_default()
    )))
}
