//! Browser process lifecycle management.

use crate::config::{CamoufoxOptions, LaunchConfig};
use crate::error::CoreError;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

/// A launched Camoufox browser process.
pub struct LaunchedBrowser {
    /// WebSocket endpoint URL for Playwright connection.
    pub ws_endpoint: Option<String>,
    /// The browser child process.
    process: Child,
}

impl LaunchedBrowser {
    /// Wait for the browser process to exit.
    pub async fn wait(&mut self) -> std::io::Result<std::process::ExitStatus> {
        self.process.wait().await
    }

    /// Kill the browser process.
    pub async fn kill(&mut self) -> std::io::Result<()> {
        self.process.kill().await
    }

    /// Check if the process is still running.
    pub fn is_running(&mut self) -> bool {
        self.process.try_wait().ok().flatten().is_none()
    }

    /// Get the process ID.
    pub fn pid(&self) -> Option<u32> {
        self.process.id()
    }
}

impl Drop for LaunchedBrowser {
    fn drop(&mut self) {
        // Attempt to kill the process on drop to prevent orphans
        let _ = self.process.start_kill();
    }
}

/// Launch Camoufox with the given options.
pub async fn launch(options: CamoufoxOptions) -> Result<LaunchedBrowser, CoreError> {
    let config = options.build()?;
    launch_from_config(config).await
}

/// Launch Camoufox from a pre-built config.
pub async fn launch_from_config(config: LaunchConfig) -> Result<LaunchedBrowser, CoreError> {
    let mut cmd = Command::new(&config.executable_path);
    cmd.args(&config.args);
    cmd.envs(&config.env);
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    // Prevent the child from inheriting stdin
    cmd.stdin(Stdio::null());

    // On Windows, prevent console window from appearing
    #[cfg(windows)]
    {
        #[allow(unused_imports)]
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| CoreError::LaunchFailed(format!("Failed to spawn: {}", e)))?;

    // Try to read WebSocket endpoint from stdout
    let ws_endpoint = if let Some(stdout) = child.stdout.take() {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let timeout = tokio::time::Duration::from_secs(30);

        match tokio::time::timeout(timeout, async {
            loop {
                line.clear();
                let bytes_read = reader.read_line(&mut line).await?;
                if bytes_read == 0 {
                    break;
                }
                if line.contains("ws://") || line.contains("wss://") {
                    // Extract the WebSocket URL
                    if let Some(start) = line.find("ws://").or_else(|| line.find("wss://")) {
                        let ws_url = line[start..].trim().to_string();
                        return Ok::<Option<String>, std::io::Error>(Some(ws_url));
                    }
                }
            }
            Ok(None)
        })
        .await
        {
            Ok(Ok(ws)) => ws,
            _ => None,
        }
    } else {
        None
    };

    Ok(LaunchedBrowser {
        ws_endpoint,
        process: child,
    })
}
