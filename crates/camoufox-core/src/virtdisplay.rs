//! Virtual display support for running Camoufox headfully on headless servers.
//!
//! On Linux, uses Xvfb (X Virtual Framebuffer) to create a virtual display.
//! On other platforms, this is a no-op.

use crate::error::CoreError;
use std::collections::HashMap;
#[cfg(target_os = "linux")]
use std::process::Child;

pub struct VirtualDisplay {
    #[cfg(target_os = "linux")]
    process: Option<Child>,
    display: String,
}

impl VirtualDisplay {
    /// Create and start a new virtual display.
    ///
    /// On Linux, spawns Xvfb on an available display number.
    /// On other platforms, returns a no-op instance.
    pub fn new(width: u32, height: u32, depth: u32) -> Result<Self, CoreError> {
        #[cfg(target_os = "linux")]
        {
            Self::start_xvfb(width, height, depth)
        }

        #[cfg(not(target_os = "linux"))]
        {
            let _ = (width, height, depth);
            Ok(Self {
                display: std::env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string()),
            })
        }
    }

    /// Create with default dimensions (1920x1080x24).
    pub fn default_display() -> Result<Self, CoreError> {
        Self::new(1920, 1080, 24)
    }

    /// Get the DISPLAY environment variable value.
    pub fn display(&self) -> &str {
        &self.display
    }

    /// Get environment variables to set for the browser process.
    pub fn env_vars(&self) -> HashMap<String, String> {
        let mut env = HashMap::new();
        env.insert("DISPLAY".to_string(), self.display.clone());
        env
    }

    #[cfg(target_os = "linux")]
    fn start_xvfb(width: u32, height: u32, depth: u32) -> Result<Self, CoreError> {
        use std::process::{Command, Stdio};

        // Find an available display number
        let display_num = Self::find_free_display();
        let display = format!(":{}", display_num);
        let screen_spec = format!("{}x{}x{}", width, height, depth);

        // Check if Xvfb is available
        let xvfb_check = Command::new("which")
            .arg("Xvfb")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();

        if xvfb_check.map_or(true, |s| !s.success()) {
            return Err(CoreError::LaunchFailed(
                "Xvfb not found. Install with: apt-get install xvfb".to_string(),
            ));
        }

        // Start Xvfb
        let process = Command::new("Xvfb")
            .arg(&display)
            .arg("-screen")
            .arg("0")
            .arg(&screen_spec)
            .arg("-ac")
            .arg("+extension")
            .arg("GLX")
            .arg("+render")
            .arg("-noreset")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| CoreError::LaunchFailed(format!("Failed to start Xvfb: {}", e)))?;

        // Wait briefly for Xvfb to start
        std::thread::sleep(std::time::Duration::from_millis(100));

        Ok(Self {
            process: Some(process),
            display,
        })
    }

    #[cfg(target_os = "linux")]
    fn find_free_display() -> u32 {
        use std::path::Path;
        for i in 99..200 {
            let lock_file = format!("/tmp/.X{}-lock", i);
            if !Path::new(&lock_file).exists() {
                return i;
            }
        }
        99 // fallback
    }
}

impl Drop for VirtualDisplay {
    fn drop(&mut self) {
        #[cfg(target_os = "linux")]
        {
            if let Some(ref mut process) = self.process {
                let _ = process.kill();
                let _ = process.wait();
            }
        }
    }
}
