//! CLI command implementations.

use camoufox_core::config::CamoufoxOptions;
use camoufox_core::error::CoreError;
use camoufox_core::paths;
use camoufox_core::version;

pub async fn sync() -> Result<(), CoreError> {
    println!("Syncing repositories...");
    // TODO: Load repo configs from embedded repos.yml and call binary::sync_repos
    println!("  (repo config loading from repos.yml needed)");
    Ok(())
}

pub async fn set(specifier: Option<String>) -> Result<(), CoreError> {
    match specifier {
        Some(spec) => {
            let mut config = version::load_config();
            let parts: Vec<&str> = spec.split('/').collect();
            match parts.len() {
                3 => {
                    config.channel = Some(format!("{}/{}", parts[0], parts[1]));
                    config.pinned = Some(parts[2].to_string());
                }
                2 => {
                    config.channel = Some(spec.clone());
                    config.pinned = None;
                }
                _ => {
                    config.pinned = Some(spec.clone());
                }
            }
            version::save_config(&config)?;
            println!("Active set to: {}", spec);
            println!("Run `camoufox fetch` to install.");
        }
        None => {
            println!("Usage: camoufox set <specifier>");
            println!("  camoufox set official/stable       (follow stable channel)");
            println!("  camoufox set official/prerelease   (follow prerelease channel)");
            println!("  camoufox set official/stable/134.0.2-beta.20  (pin version)");
        }
    }
    Ok(())
}

pub async fn fetch(_specifier: Option<String>) -> Result<(), CoreError> {
    println!("Fetching Camoufox browser...");
    let config = version::load_config();
    let channel = config
        .channel
        .unwrap_or_else(|| version::get_default_channel());
    println!("  Channel: {}", channel);
    if let Some(pinned) = config.pinned {
        println!("  Pinned: {}", pinned);
    }
    println!("  (download implementation pending — needs sync first)");
    Ok(())
}

pub async fn list(all: bool) -> Result<(), CoreError> {
    if all {
        let cache = version::load_repo_cache();
        if cache.repos.is_empty() {
            println!("No cached versions. Run `camoufox sync` first.");
        } else {
            println!("Available versions:");
            for repo in &cache.repos {
                println!("  {}/", repo.name);
                for v in &repo.versions {
                    let pre = if v.is_prerelease { " (prerelease)" } else { "" };
                    println!("    {}{}", v.version, pre);
                }
            }
        }
    } else {
        let installed = version::list_installed();
        if installed.is_empty() {
            println!("No browsers installed. Run `camoufox fetch` to install.");
        } else {
            println!("Installed versions:");
            let mut current_repo = String::new();
            for v in &installed {
                if v.repo_name != current_repo {
                    current_repo = v.repo_name.clone();
                    println!("  {}/", current_repo);
                }
                let active = if v.is_active { " (active)" } else { "" };
                let pre = if v.is_prerelease {
                    " (prerelease)"
                } else {
                    " (stable)"
                };
                println!("    v{}{}{}", v.version, pre, active);
            }
        }
    }
    Ok(())
}

pub async fn remove(specifier: Option<String>, yes: bool) -> Result<(), CoreError> {
    match specifier {
        Some(spec) => {
            let found = version::find_installed_version(&spec);
            match found {
                Some(v) => {
                    if !yes {
                        println!("Remove {}? (pass -y to confirm)", v.channel_path());
                        return Ok(());
                    }
                    version::remove_version(&v.path)?;
                    println!("Removed: {}", v.channel_path());
                }
                None => {
                    println!("Version '{}' not found.", spec);
                }
            }
        }
        None => {
            if !yes {
                println!(
                    "Remove ALL camoufox data at {}? (pass -y to confirm)",
                    paths::install_dir().display()
                );
                return Ok(());
            }
            let dir = paths::install_dir();
            if dir.exists() {
                std::fs::remove_dir_all(&dir)?;
                println!("Removed: {}", dir.display());
            }
        }
    }
    Ok(())
}

pub async fn active() -> Result<(), CoreError> {
    let config = version::load_config();
    let channel = config.channel.as_deref().unwrap_or("official/stable");

    if let Some(ref pinned) = config.pinned {
        let display = format!("{}/{}", channel, pinned);
        let found = version::find_installed_version(&display);
        if found.is_some() {
            println!("{}", display);
        } else {
            println!("{} (not fetched)", display);
        }
    } else {
        let installed = version::list_installed();
        if let Some(active_v) = installed.iter().find(|v| v.is_active) {
            println!("{}", active_v.channel_path());
        } else {
            println!("{} (not fetched)", channel);
        }
    }
    Ok(())
}

pub async fn path() -> Result<(), CoreError> {
    println!("{}", paths::install_dir().display());
    Ok(())
}

pub async fn version() -> Result<(), CoreError> {
    println!("camoufox-cli v{}", env!("CARGO_PKG_VERSION"));
    println!("Install path: {}", paths::install_dir().display());

    let installed = version::list_installed();
    if installed.is_empty() {
        println!("Browser: not installed");
    } else {
        println!("Browser:");
        for v in &installed {
            let active = if v.is_active { " (active)" } else { "" };
            let pre = if v.is_prerelease { "prerelease" } else { "stable" };
            println!("  {}/{}/{}{}", v.repo_name, pre, v.version, active);
        }
    }
    Ok(())
}

pub async fn server(port: u16) -> Result<(), CoreError> {
    println!("Launching Camoufox server...");

    let options = CamoufoxOptions::new().headless(true);
    let browser = camoufox_core::launch::launch(options).await?;

    if let Some(ref ws) = browser.ws_endpoint {
        println!("WebSocket endpoint: {}", ws);
        if port > 0 {
            println!("(requested port {} — actual port from browser)", port);
        }
    } else {
        println!("Browser launched (no WebSocket endpoint detected)");
    }

    println!("Press Ctrl+C to stop.");
    tokio::signal::ctrl_c()
        .await
        .map_err(|e| CoreError::LaunchFailed(e.to_string()))?;

    Ok(())
}

pub async fn test(url: Option<String>) -> Result<(), CoreError> {
    let target = url.unwrap_or_else(|| "https://example.com".to_string());
    println!("Opening Camoufox at: {}", target);

    let mut options = CamoufoxOptions::new().headless(false).debug(true);
    options.env.insert("PWDEBUG".to_string(), "1".to_string());
    options.args.push(target);

    let mut browser = camoufox_core::launch::launch(options).await?;
    browser.wait().await?;

    Ok(())
}
