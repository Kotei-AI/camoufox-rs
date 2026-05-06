//! OS-specific path management for Camoufox installations.

use directories::ProjectDirs;
use std::path::PathBuf;
use std::sync::OnceLock;

static PROJECT_DIRS: OnceLock<ProjectDirs> = OnceLock::new();

fn project_dirs() -> &'static ProjectDirs {
    PROJECT_DIRS.get_or_init(|| {
        ProjectDirs::from("", "", "camoufox")
            .expect("Failed to determine project directories")
    })
}

/// Base install directory (~/.cache/camoufox on Linux, AppData on Windows, etc.)
pub fn install_dir() -> PathBuf {
    project_dirs().cache_dir().to_path_buf()
}

/// Directory where browser versions are stored.
pub fn browsers_dir() -> PathBuf {
    install_dir().join("browsers")
}

/// Directory for addons.
pub fn addons_dir() -> PathBuf {
    install_dir().join("addons")
}

/// Directory for GeoIP databases.
pub fn geoip_dir() -> PathBuf {
    install_dir().join("geoip")
}

/// Config file path.
pub fn config_file() -> PathBuf {
    install_dir().join("config.json")
}

/// Repo cache file path.
pub fn repo_cache_file() -> PathBuf {
    install_dir().join("repo_cache.json")
}

/// Get the launch executable name for current OS.
pub fn launch_filename() -> &'static str {
    if cfg!(windows) {
        "camoufox.exe"
    } else if cfg!(target_os = "macos") {
        "../MacOS/camoufox"
    } else {
        "camoufox-bin"
    }
}

/// Get the current OS identifier.
pub fn os_name() -> &'static str {
    if cfg!(windows) {
        "win"
    } else if cfg!(target_os = "macos") {
        "mac"
    } else {
        "lin"
    }
}

/// Get the current architecture identifier.
pub fn arch_name() -> &'static str {
    if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "x86") {
        "i686"
    } else {
        "x86_64" // fallback
    }
}
