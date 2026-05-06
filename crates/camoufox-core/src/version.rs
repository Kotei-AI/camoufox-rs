//! Version resolution and multi-version management.
//!
//! Handles config.json, repo_cache.json, active version tracking,
//! and resolving which browser binary to launch.

use crate::error::CoreError;
use crate::paths::{self, browsers_dir, config_file, install_dir, repo_cache_file};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// User configuration stored in config.json.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserConfig {
    /// Currently active version path relative to install dir (e.g. "browsers/official/134.0.2-beta.20")
    pub active_version: Option<String>,
    /// Channel to follow (e.g. "official/stable")
    pub channel: Option<String>,
    /// Pinned version string (e.g. "134.0.2-beta.20")
    pub pinned: Option<String>,
}

/// Cached repository data.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RepoCache {
    pub repos: Vec<CachedRepo>,
    pub last_sync: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedRepo {
    pub name: String,
    pub versions: Vec<CachedVersion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedVersion {
    pub build: String,
    pub version: String,
    pub url: String,
    pub is_prerelease: bool,
    pub asset_id: Option<u64>,
    pub asset_size: Option<u64>,
    pub asset_updated_at: Option<String>,
}

/// Metadata stored alongside each installed browser version.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionMetadata {
    pub version: String,
    pub build: String,
    pub prerelease: bool,
    pub asset_id: Option<u64>,
    pub asset_size: Option<u64>,
    pub asset_updated_at: Option<String>,
}

/// An installed browser version with full context.
#[derive(Debug, Clone)]
pub struct InstalledVersion {
    pub repo_name: String,
    pub version: String,
    pub path: PathBuf,
    pub is_active: bool,
    pub is_prerelease: bool,
    pub metadata: Option<VersionMetadata>,
}

impl InstalledVersion {
    /// Path relative to install dir.
    pub fn relative_path(&self) -> String {
        format!("browsers/{}/{}", self.repo_name, self.version)
    }

    /// Channel display string (e.g. "official/stable/134.0.2-beta.20").
    pub fn channel_path(&self) -> String {
        let ctype = if self.is_prerelease {
            "prerelease"
        } else {
            "stable"
        };
        format!("{}/{}/{}", self.repo_name, ctype, self.version)
    }
}

// --- Config persistence ---

/// Load user config from disk.
pub fn load_config() -> UserConfig {
    let path = config_file();
    if !path.exists() {
        return UserConfig::default();
    }
    match std::fs::read(&path) {
        Ok(data) => serde_json::from_slice(&data).unwrap_or_default(),
        Err(_) => UserConfig::default(),
    }
}

/// Save user config to disk.
pub fn save_config(config: &UserConfig) -> Result<(), CoreError> {
    let path = config_file();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_vec_pretty(config)?;
    std::fs::write(&path, data)?;
    Ok(())
}

/// Load repo cache from disk.
pub fn load_repo_cache() -> RepoCache {
    let path = repo_cache_file();
    if !path.exists() {
        return RepoCache::default();
    }
    match std::fs::read(&path) {
        Ok(data) => serde_json::from_slice(&data).unwrap_or_default(),
        Err(_) => RepoCache::default(),
    }
}

/// Save repo cache to disk.
pub fn save_repo_cache(cache: &RepoCache) -> Result<(), CoreError> {
    let path = repo_cache_file();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_vec_pretty(cache)?;
    std::fs::write(&path, data)?;
    Ok(())
}

// --- Version scanning ---

/// Scan browsers/ directory for installed versions.
pub fn list_installed() -> Vec<InstalledVersion> {
    let browsers = browsers_dir();
    if !browsers.exists() {
        return Vec::new();
    }

    let config = load_config();
    let active = config.active_version.as_deref();
    let mut installed = Vec::new();

    let repo_dirs = match std::fs::read_dir(&browsers) {
        Ok(dirs) => dirs,
        Err(_) => return Vec::new(),
    };

    for repo_entry in repo_dirs.flatten() {
        if !repo_entry.path().is_dir() {
            continue;
        }
        let repo_name = repo_entry.file_name().to_string_lossy().to_string();
        if repo_name.starts_with('.') {
            continue;
        }

        let version_dirs = match std::fs::read_dir(repo_entry.path()) {
            Ok(dirs) => dirs,
            Err(_) => continue,
        };

        for ver_entry in version_dirs.flatten() {
            if !ver_entry.path().is_dir() {
                continue;
            }

            let version_json_path = ver_entry.path().join("version.json");
            if !version_json_path.exists() {
                continue;
            }

            let metadata: Option<VersionMetadata> = std::fs::read(&version_json_path)
                .ok()
                .and_then(|data| serde_json::from_slice(&data).ok());

            let version_str = ver_entry.file_name().to_string_lossy().to_string();
            let rel_path = format!("browsers/{}/{}", repo_name, version_str);
            let is_active = active.map_or(false, |a| a == rel_path);
            let is_prerelease = metadata
                .as_ref()
                .map_or(false, |m| m.prerelease);

            installed.push(InstalledVersion {
                repo_name: repo_name.clone(),
                version: version_str,
                path: ver_entry.path(),
                is_active,
                is_prerelease,
                metadata,
            });
        }
    }

    // Sort by repo name, then version descending
    installed.sort_by(|a, b| {
        a.repo_name
            .cmp(&b.repo_name)
            .then_with(|| b.version.cmp(&a.version))
    });

    installed
}

/// Set the active version.
pub fn set_active(relative_path: &str) -> Result<(), CoreError> {
    let mut config = load_config();
    config.active_version = Some(relative_path.to_string());
    save_config(&config)
}

/// Get the default channel string.
pub fn get_default_channel() -> String {
    "official/stable".to_string()
}

// --- Version resolution ---

/// Resolve which browser binary to use based on config.
/// Returns the path to the browser executable.
pub fn resolve_browser_path() -> Result<PathBuf, CoreError> {
    let config = load_config();

    // If there's an active version set, use it
    if let Some(ref active) = config.active_version {
        let path = install_dir().join(active);
        if path.exists() {
            let launch_file = paths::launch_filename();
            let executable = path.join(launch_file);
            if executable.exists() {
                return Ok(executable);
            }
            // Try without subdirectory (some versions extract flat)
            return Ok(path.join(launch_file));
        }
    }

    // Fallback: find any installed version
    let installed = list_installed();
    if let Some(first) = installed.first() {
        let launch_file = paths::launch_filename();
        let executable = first.path.join(launch_file);
        return Ok(executable);
    }

    Err(CoreError::NotInstalled)
}

/// Find an installed version by specifier string.
/// Supports: "repo/channel/version", "repo/version", "version"
pub fn find_installed_version(specifier: &str) -> Option<InstalledVersion> {
    let installed = list_installed();
    let spec_lower = specifier.to_lowercase();
    let parts: Vec<&str> = spec_lower.split('/').collect();

    for v in &installed {
        // Match full channel path
        if v.channel_path().to_lowercase() == spec_lower {
            return Some(v.clone());
        }
        // Match relative path
        if v.relative_path().to_lowercase() == spec_lower {
            return Some(v.clone());
        }
        // Match version string alone
        if v.version.to_lowercase() == spec_lower {
            return Some(v.clone());
        }
    }

    // Match repo/channel (get latest for that channel)
    if parts.len() == 2 {
        let (repo, channel) = (parts[0], parts[1]);
        let is_pre = channel == "prerelease";
        for v in &installed {
            if v.repo_name.to_lowercase() == repo && v.is_prerelease == is_pre {
                return Some(v.clone());
            }
        }
        // Also try repo/version
        for v in &installed {
            if v.repo_name.to_lowercase() == repo && v.version.to_lowercase() == channel {
                return Some(v.clone());
            }
        }
    }

    None
}

/// Remove a specific installed version.
pub fn remove_version(path: &PathBuf) -> Result<bool, CoreError> {
    if !path.exists() {
        return Ok(false);
    }

    std::fs::remove_dir_all(path)?;

    // Clean up empty parent directories
    if let Some(parent) = path.parent() {
        if parent.exists() && parent != browsers_dir().as_path() {
            if std::fs::read_dir(parent)
                .map(|mut d| d.next().is_none())
                .unwrap_or(false)
            {
                let _ = std::fs::remove_dir(parent);
            }
        }
    }

    // Update config if this was the active version
    let config = load_config();
    if let Some(ref active) = config.active_version {
        let full_path = install_dir().join(active);
        if full_path == *path {
            let remaining = list_installed();
            let mut new_config = config.clone();
            new_config.active_version = remaining.first().map(|v| v.relative_path());
            save_config(&new_config)?;
        }
    }

    Ok(true)
}
