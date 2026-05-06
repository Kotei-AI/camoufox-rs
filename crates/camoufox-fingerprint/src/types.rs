use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Complete fingerprint for a browser session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fingerprint {
    pub navigator: Navigator,
    pub screen: Screen,
    pub webgl: Option<WebGLConfig>,
    pub fonts: Vec<String>,
    pub voices: Vec<Voice>,
    pub audio: AudioConfig,
}

/// Navigator properties to spoof.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Navigator {
    pub user_agent: String,
    pub platform: String,
    pub hardware_concurrency: u32,
    pub device_memory: Option<f64>,
    pub max_touch_points: u32,
    pub language: String,
    pub languages: Vec<String>,
    #[serde(default)]
    pub do_not_track: Option<String>,
    pub app_version: String,
    pub vendor: String,
    pub oscpu: Option<String>,
    pub build_id: Option<String>,
    pub product_sub: Option<String>,
}

/// Screen and viewport dimensions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Screen {
    pub width: u32,
    pub height: u32,
    pub avail_width: u32,
    pub avail_height: u32,
    pub color_depth: u32,
    pub pixel_depth: u32,
    pub inner_width: Option<u32>,
    pub inner_height: Option<u32>,
    pub outer_width: Option<u32>,
    pub outer_height: Option<u32>,
    pub device_pixel_ratio: f64,
    pub screen_x: Option<i32>,
    pub screen_y: Option<i32>,
}

/// WebGL spoofing configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebGLConfig {
    pub vendor: String,
    pub renderer: String,
    pub version: String,
    pub shading_language_version: String,
    pub extensions: Vec<String>,
    pub params: HashMap<String, serde_json::Value>,
}

/// Voice synthesis entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Voice {
    pub name: String,
    pub lang: String,
    pub local_service: bool,
    pub voice_uri: String,
    #[serde(rename = "default")]
    pub is_default: bool,
}

/// Audio context spoofing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub sample_rate: f64,
    pub max_channel_count: u32,
    pub output_latency: f64,
}

/// Geolocation data resolved from proxy IP.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Geolocation {
    pub locale: Locale,
    pub longitude: f64,
    pub latitude: f64,
    pub timezone: String,
    pub accuracy: Option<f64>,
}

impl Geolocation {
    /// Convert to Camoufox config map entries.
    pub fn as_config(&self) -> HashMap<String, serde_json::Value> {
        let mut map = HashMap::new();
        map.insert(
            "geolocation:longitude".into(),
            serde_json::Value::from(self.longitude),
        );
        map.insert(
            "geolocation:latitude".into(),
            serde_json::Value::from(self.latitude),
        );
        map.insert(
            "timezone".into(),
            serde_json::Value::from(self.timezone.clone()),
        );
        map.extend(self.locale.as_config());
        if let Some(acc) = self.accuracy {
            map.insert(
                "geolocation:accuracy".into(),
                serde_json::Value::from(acc),
            );
        }
        map
    }
}

/// Locale information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Locale {
    pub language: String,
    pub region: Option<String>,
    pub script: Option<String>,
}

impl Locale {
    pub fn as_string(&self) -> String {
        match &self.region {
            Some(r) => format!("{}-{}", self.language, r),
            None => self.language.clone(),
        }
    }

    pub fn as_config(&self) -> HashMap<String, serde_json::Value> {
        let mut map = HashMap::new();
        if let Some(ref region) = self.region {
            map.insert(
                "locale:region".into(),
                serde_json::Value::from(region.clone()),
            );
        }
        map.insert(
            "locale:language".into(),
            serde_json::Value::from(self.language.clone()),
        );
        if let Some(ref script) = self.script {
            map.insert(
                "locale:script".into(),
                serde_json::Value::from(script.clone()),
            );
        }
        map
    }
}

/// Full Camoufox configuration to pass to the browser via env vars.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CamoufoxConfig {
    #[serde(flatten)]
    pub properties: HashMap<String, serde_json::Value>,
}

impl CamoufoxConfig {
    pub fn new() -> Self {
        Self {
            properties: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<serde_json::Value>) {
        self.properties.insert(key.into(), value.into());
    }

    pub fn merge(&mut self, other: HashMap<String, serde_json::Value>) {
        self.properties.extend(other);
    }

    /// Serialize to JSON string.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(&self.properties)
    }

    /// Chunk the config JSON into env-var-sized pieces.
    /// Windows limit: 2047 bytes per env var.
    /// Unix limit: 32767 bytes per env var.
    pub fn to_env_chunks(&self) -> Result<Vec<(String, String)>, serde_json::Error> {
        let json = self.to_json()?;
        let chunk_size = if cfg!(windows) { 2047 } else { 32767 };

        let chunks: Vec<(String, String)> = json
            .as_bytes()
            .chunks(chunk_size)
            .enumerate()
            .map(|(i, chunk)| {
                let key = format!("CAMOU_CONFIG_{}", i + 1);
                let value = String::from_utf8_lossy(chunk).into_owned();
                (key, value)
            })
            .collect();

        Ok(chunks)
    }
}
