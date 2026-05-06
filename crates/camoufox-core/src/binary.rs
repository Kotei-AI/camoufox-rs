//! Browser binary download and version management.

use crate::error::CoreError;
use crate::paths::{self, browsers_dir};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A version available for download.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvailableVersion {
    pub repo: String,
    pub channel: String,
    pub version: String,
    pub tag: String,
    pub assets: Vec<Asset>,
    pub prerelease: bool,
}

/// A downloadable asset.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub os: String,
    pub arch: String,
}

/// An installed browser version.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledVersion {
    pub repo: String,
    pub channel: String,
    pub version: String,
    pub path: PathBuf,
    pub is_active: bool,
}

/// Repository configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoConfig {
    pub name: String,
    pub owner: String,
    pub repo: String,
    pub channels: Vec<String>,
}

/// Sync available versions from GitHub repositories.
pub async fn sync_repos(repos: &[RepoConfig]) -> Result<Vec<AvailableVersion>, CoreError> {
    let client = Client::builder()
        .user_agent("camoufox-rust/0.1")
        .build()?;

    let mut all_versions = Vec::new();

    for repo_config in repos {
        let url = format!(
            "https://api.github.com/repos/{}/{}/releases",
            repo_config.owner, repo_config.repo
        );

        let mut request = client.get(&url);

        // Use GITHUB_TOKEN if available
        if let Ok(token) = std::env::var("GITHUB_TOKEN") {
            request = request.header("Authorization", format!("token {}", token));
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            tracing::warn!(
                "Failed to fetch releases from {}/{}: {}",
                repo_config.owner,
                repo_config.repo,
                response.status()
            );
            continue;
        }

        let releases: Vec<GithubRelease> = response.json().await?;

        for release in releases {
            let channel = if release.prerelease {
                "prerelease"
            } else {
                "stable"
            };

            let assets: Vec<Asset> = release
                .assets
                .iter()
                .filter_map(|a| parse_asset(&a.name, &a.browser_download_url, a.size))
                .collect();

            if !assets.is_empty() {
                all_versions.push(AvailableVersion {
                    repo: repo_config.name.clone(),
                    channel: channel.to_string(),
                    version: release.tag_name.clone(),
                    tag: release.tag_name,
                    assets,
                    prerelease: release.prerelease,
                });
            }
        }
    }

    Ok(all_versions)
}

/// Download and install a specific version.
pub async fn fetch_version(
    version: &AvailableVersion,
    on_progress: Option<Box<dyn Fn(u64, u64) + Send>>,
) -> Result<PathBuf, CoreError> {
    let os = paths::os_name();
    let arch = paths::arch_name();

    // Find matching asset
    let asset = version
        .assets
        .iter()
        .find(|a| a.os == os && a.arch == arch)
        .ok_or_else(|| {
            CoreError::DownloadFailed(format!(
                "No asset found for {}-{} in version {}",
                os, arch, version.version
            ))
        })?;

    let client = Client::builder()
        .user_agent("camoufox-rust/0.1")
        .build()?;

    let mut request = client.get(&asset.url);
    if let Ok(token) = std::env::var("GITHUB_TOKEN") {
        request = request.header("Authorization", format!("token {}", token));
    }
    request = request.header("Accept", "application/octet-stream");

    let response = request.send().await?;
    if !response.status().is_success() {
        return Err(CoreError::DownloadFailed(format!(
            "HTTP {}: {}",
            response.status(),
            asset.url
        )));
    }

    let total_size = response.content_length().unwrap_or(asset.size);
    let bytes = response.bytes().await?;

    if let Some(ref cb) = on_progress {
        cb(total_size, total_size);
    }

    // Extract to browsers directory
    let dest = browsers_dir().join(&version.repo).join(&version.version);
    std::fs::create_dir_all(&dest)?;

    // Determine archive type and extract
    if asset.name.ends_with(".zip") {
        extract_zip(&bytes, &dest)?;
    } else if asset.name.ends_with(".tar.gz") || asset.name.ends_with(".tgz") {
        extract_tar_gz(&bytes, &dest)?;
    } else if asset.name.ends_with(".tar.bz2") {
        extract_tar_bz2(&bytes, &dest)?;
    } else {
        return Err(CoreError::DownloadFailed(format!(
            "Unknown archive format: {}",
            asset.name
        )));
    }

    Ok(dest)
}

/// List installed browser versions.
pub fn list_installed() -> Vec<InstalledVersion> {
    let browsers = browsers_dir();
    if !browsers.exists() {
        return Vec::new();
    }

    let mut versions = Vec::new();

    if let Ok(repos) = std::fs::read_dir(&browsers) {
        for repo_entry in repos.flatten() {
            if !repo_entry.path().is_dir() {
                continue;
            }
            let repo_name = repo_entry.file_name().to_string_lossy().to_string();

            if let Ok(ver_dirs) = std::fs::read_dir(repo_entry.path()) {
                for ver_entry in ver_dirs.flatten() {
                    if !ver_entry.path().is_dir() {
                        continue;
                    }
                    let version = ver_entry.file_name().to_string_lossy().to_string();
                    versions.push(InstalledVersion {
                        repo: repo_name.clone(),
                        channel: String::new(), // TODO: determine from metadata
                        version,
                        path: ver_entry.path(),
                        is_active: false, // TODO: check against config
                    });
                }
            }
        }
    }

    versions
}

// --- Internal helpers ---

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    prerelease: bool,
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

fn parse_asset(name: &str, url: &str, size: u64) -> Option<Asset> {
    let lower = name.to_lowercase();

    let os = if lower.contains("win") || lower.contains("windows") {
        "win"
    } else if lower.contains("mac") || lower.contains("macos") || lower.contains("darwin") {
        "mac"
    } else if lower.contains("lin") || lower.contains("linux") {
        "lin"
    } else {
        return None;
    };

    let arch = if lower.contains("arm64") || lower.contains("aarch64") {
        "arm64"
    } else if lower.contains("i686") || lower.contains("i386") {
        "i686"
    } else if lower.contains("x86_64") || lower.contains("amd64") || lower.contains("x64") {
        "x86_64"
    } else {
        return None;
    };

    Some(Asset {
        name: name.to_string(),
        url: url.to_string(),
        size,
        os: os.to_string(),
        arch: arch.to_string(),
    })
}

fn extract_zip(data: &[u8], dest: &std::path::Path) -> Result<(), CoreError> {
    use std::io::Cursor;
    let reader = Cursor::new(data);
    let mut archive = zip::ZipArchive::new(reader)?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = dest.join(file.mangled_name());

        if file.name().ends_with('/') {
            std::fs::create_dir_all(&outpath)?;
        } else {
            if let Some(parent) = outpath.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut outfile = std::fs::File::create(&outpath)?;
            std::io::copy(&mut file, &mut outfile)?;

            // Set permissions on Unix
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = file.unix_mode() {
                    std::fs::set_permissions(&outpath, std::fs::Permissions::from_mode(mode))?;
                }
            }
        }
    }

    Ok(())
}

fn extract_tar_gz(data: &[u8], dest: &std::path::Path) -> Result<(), CoreError> {
    use flate2::read::GzDecoder;
    use std::io::Cursor;
    use tar::Archive;

    let reader = Cursor::new(data);
    let decoder = GzDecoder::new(reader);
    let mut archive = Archive::new(decoder);
    archive.unpack(dest)?;

    Ok(())
}

fn extract_tar_bz2(_data: &[u8], _dest: &std::path::Path) -> Result<(), CoreError> {
    // bz2 support would need an additional crate
    // For now, return an error
    Err(CoreError::DownloadFailed(
        "tar.bz2 extraction not yet supported".to_string(),
    ))
}
