//! Camoufox launch options builder.

use crate::error::CoreError;
use crate::paths;
use crate::proxy::Proxy;
use camoufox_fingerprint::generate_fingerprint;
use camoufox_fingerprint::types::CamoufoxConfig;
use std::collections::HashMap;
use std::path::PathBuf;

/// Options for launching Camoufox.
#[derive(Debug, Clone)]
pub struct CamoufoxOptions {
    /// Run in headless mode.
    pub headless: bool,
    /// Custom executable path (overrides installed version).
    pub executable_path: Option<PathBuf>,
    /// Target OS for fingerprint generation ("windows", "macos", "linux").
    pub os: Option<String>,
    /// Proxy configuration.
    pub proxy: Option<Proxy>,
    /// Custom config properties to inject.
    pub config: HashMap<String, serde_json::Value>,
    /// Additional browser args.
    pub args: Vec<String>,
    /// Firefox user preferences.
    pub firefox_user_prefs: HashMap<String, serde_json::Value>,
    /// Enable WebGL.
    pub enable_webgl: bool,
    /// Enable image loading.
    pub enable_images: bool,
    /// Enable cache.
    pub enable_cache: bool,
    /// Custom window size (width, height).
    pub window: Option<(u32, u32)>,
    /// Specific browser version to use.
    pub browser_version: Option<String>,
    /// Additional environment variables.
    pub env: HashMap<String, String>,
    /// Addon paths to load.
    pub addons: Vec<String>,
    /// Exclude default addons.
    pub exclude_default_addons: bool,
    /// Debug mode.
    pub debug: bool,
    /// Additional Playwright launch options.
    pub launch_options: HashMap<String, serde_json::Value>,
}

impl Default for CamoufoxOptions {
    fn default() -> Self {
        Self {
            headless: true,
            executable_path: None,
            os: None,
            proxy: None,
            config: HashMap::new(),
            args: Vec::new(),
            firefox_user_prefs: HashMap::new(),
            enable_webgl: true,
            enable_images: true,
            enable_cache: false,
            window: None,
            browser_version: None,
            env: HashMap::new(),
            addons: Vec::new(),
            exclude_default_addons: false,
            debug: false,
            launch_options: HashMap::new(),
        }
    }
}

impl CamoufoxOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn headless(mut self, headless: bool) -> Self {
        self.headless = headless;
        self
    }

    pub fn proxy(mut self, proxy: Proxy) -> Self {
        self.proxy = Some(proxy);
        self
    }

    pub fn os(mut self, os: impl Into<String>) -> Self {
        self.os = Some(os.into());
        self
    }

    pub fn window(mut self, width: u32, height: u32) -> Self {
        self.window = Some((width, height));
        self
    }

    pub fn config_property(
        mut self,
        key: impl Into<String>,
        value: impl Into<serde_json::Value>,
    ) -> Self {
        self.config.insert(key.into(), value.into());
        self
    }

    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    pub fn addon(mut self, path: impl Into<String>) -> Self {
        self.addons.push(path.into());
        self
    }

    pub fn debug(mut self, debug: bool) -> Self {
        self.debug = debug;
        self
    }

    /// Build the final launch configuration.
    /// Returns (executable_path, args, env_vars, firefox_user_prefs).
    pub fn build(self) -> Result<LaunchConfig, CoreError> {
        // Resolve executable path
        let executable_path = match self.executable_path {
            Some(p) => p,
            None => match &self.browser_version {
                Some(ver) => {
                    let installed = crate::version::find_installed_version(ver)
                        .ok_or_else(|| CoreError::VersionNotFound(ver.clone()))?;
                    installed.path.join(paths::launch_filename())
                }
                None => crate::version::resolve_browser_path()?,
            },
        };

        if !executable_path.exists() {
            return Err(CoreError::BinaryNotFound(
                executable_path.display().to_string(),
            ));
        }

        // Generate fingerprint
        let os_filter = self.os.as_deref();
        let fingerprint = generate_fingerprint(os_filter, self.window)?;

        // Build config
        let mut camoufox_config = CamoufoxConfig::new();

        // Add fingerprint properties
        camoufox_config.set("navigator:userAgent", fingerprint.navigator.user_agent.clone());
        camoufox_config.set("navigator:platform", fingerprint.navigator.platform.clone());
        camoufox_config.set(
            "navigator:hardwareConcurrency",
            fingerprint.navigator.hardware_concurrency as i64,
        );
        if let Some(dm) = fingerprint.navigator.device_memory {
            camoufox_config.set("navigator:deviceMemory", dm);
        }
        camoufox_config.set("navigator:language", fingerprint.navigator.language.clone());

        // Screen
        camoufox_config.set("screen:width", fingerprint.screen.width as i64);
        camoufox_config.set("screen:height", fingerprint.screen.height as i64);
        camoufox_config.set("screen:colorDepth", fingerprint.screen.color_depth as i64);

        // Fonts
        camoufox_config.set(
            "fonts",
            serde_json::Value::Array(
                fingerprint.fonts.iter().map(|f| serde_json::Value::String(f.clone())).collect(),
            ),
        );

        // User custom config overrides
        for (k, v) in &self.config {
            camoufox_config.set(k.clone(), v.clone());
        }

        // GeoIP resolution from proxy
        if let Some(ref _proxy) = self.proxy {
            // GeoIP resolution will be done at runtime when proxy IP is known.
            // The locale/timezone/geolocation will be injected into config
            // after resolving the proxy's exit IP via public_ip().
        }

        // Build env vars
        let mut env_vars = HashMap::new();
        let chunks = camoufox_config.to_env_chunks()?;
        for (key, value) in chunks {
            env_vars.insert(key, value);
        }
        env_vars.extend(self.env);

        // Build args
        let mut args = self.args;
        args.push("--remote-debugging-port=0".to_string());
        if self.headless {
            args.push("--headless".to_string());
        }

        // Addons
        if !self.addons.is_empty() {
            let addons_json = serde_json::to_string(&self.addons)
                .map_err(|e| CoreError::LaunchFailed(e.to_string()))?;
            args.push(format!("--addons={}", addons_json));
        }

        Ok(LaunchConfig {
            executable_path,
            args,
            env: env_vars,
            firefox_user_prefs: self.firefox_user_prefs,
            headless: self.headless,
            proxy: self.proxy,
        })
    }
}

/// Resolved launch configuration ready to spawn a process.
#[derive(Debug, Clone)]
pub struct LaunchConfig {
    pub executable_path: PathBuf,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub firefox_user_prefs: HashMap<String, serde_json::Value>,
    pub headless: bool,
    pub proxy: Option<Proxy>,
}
