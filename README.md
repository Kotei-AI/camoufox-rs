# 🦊 Camoufox-RS

Rust client library for [Camoufox](https://camoufox.com) — the stealth browser built for web scraping and AI agents.

Generates realistic browser fingerprints, manages browser installations, and launches Camoufox with full anti-detection configuration.

## Features

- **Realistic fingerprint generation** — navigator, screen, fonts, voices, audio, WebGL
- **Multi-version browser management** — install, switch, and manage multiple Camoufox versions
- **GeoIP + locale injection** — automatic timezone/locale/geolocation from proxy IP
- **Statistical locale selection** — weighted by real-world CLDR language population data
- **WebGL sampling** — OS-weighted vendor/renderer combinations
- **Cross-platform** — Windows, macOS, Linux (x86_64, arm64)
- **Headless & headful** — virtual display support for headless Linux servers

## Quick Start

### Install CLI

```bash
cargo install --path crates/camoufox-cli
```

### Download browser

```bash
camoufox fetch
```

### Launch

```bash
# Start WebSocket server for Playwright connection
camoufox server

# Open with Playwright inspector
camoufox test https://browserleaks.com/canvas
```

## Installation

### Prerequisites

| Platform | Requirements |
|----------|-------------|
| **Windows** | [Visual Studio Build Tools 2022](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022) — select "Desktop development with C++" |
| **macOS** | Xcode Command Line Tools: `xcode-select --install` |
| **Linux (Debian/Ubuntu)** | `sudo apt install build-essential pkg-config libssl-dev` |
| **Linux (Fedora)** | `sudo dnf install gcc pkg-config openssl-devel` |
| **Linux (Arch)** | `sudo pacman -S base-devel pkg-config openssl` |

Rust 1.70+ required: [rustup.rs](https://rustup.rs)

### From source

```bash
git clone https://github.com/Kotei-AI/camoufox-rs.git
cd camoufox-rs
cargo build --release
cargo install --path crates/camoufox-cli
```

## CLI Usage

```bash
camoufox fetch                  # Download/install browser binary
camoufox list                   # List installed versions
camoufox list --all             # List all available versions
camoufox set official/stable    # Set active channel
camoufox active                 # Show current active version
camoufox server                 # Launch WebSocket server
camoufox server --port 9222     # Launch on specific port
camoufox test                   # Launch with Playwright inspector
camoufox test https://example.com
camoufox path                   # Print install directory
camoufox version                # Show version info
camoufox remove                 # Remove all data
camoufox remove <version> -y    # Remove specific version
```

## Library Usage

### Add dependencies

```toml
[dependencies]
camoufox-core = { git = "https://github.com/Kotei-AI/camoufox-rs.git" }
tokio = { version = "1", features = ["full"] }
```

### Launch browser

```rust
use camoufox_core::{CamoufoxOptions, launch};

#[tokio::main]
async fn main() {
    let browser = CamoufoxOptions::new()
        .headless(true)
        .os("windows")              // Fingerprint target OS
        .window(1920, 1080)         // Window dimensions
        .launch()
        .await
        .expect("Failed to launch");

    println!("WebSocket: {:?}", browser.ws_endpoint);
    // Connect with any Playwright client via this WebSocket URL
}
```

### Launch with proxy

```rust
use camoufox_core::{CamoufoxOptions, launch};
use camoufox_core::proxy::Proxy;

#[tokio::main]
async fn main() {
    let browser = CamoufoxOptions::new()
        .headless(true)
        .proxy(Proxy {
            server: "http://proxy.example.com:8080".into(),
            username: Some("user".into()),
            password: Some("pass".into()),
            bypass: None,
        })
        .launch()
        .await
        .expect("Failed to launch");
}
```

### Custom config injection

```rust
use camoufox_core::CamoufoxOptions;

#[tokio::main]
async fn main() {
    let browser = CamoufoxOptions::new()
        .headless(false)
        .os("macos")
        .config_property("webrtc:ipAddress", "1.2.3.4")
        .config_property("navigator:maxTouchPoints", 0)
        .addon("/path/to/extension.xpi")
        .debug(true)
        .launch()
        .await
        .expect("Failed to launch");
}
```

### Fingerprint-only (no browser)

Use the fingerprint crate standalone — no network, no IO:

```toml
[dependencies]
camoufox-fingerprint = { git = "https://github.com/Kotei-AI/camoufox-rs.git" }
```

```rust
use camoufox_fingerprint::generate_fingerprint;

fn main() {
    let fp = generate_fingerprint(Some("windows"), Some((1920, 1080))).unwrap();

    println!("User-Agent: {}", fp.navigator.user_agent);
    println!("Platform: {}", fp.navigator.platform);
    println!("Screen: {}x{}", fp.screen.width, fp.screen.height);
    println!("Fonts: {} installed", fp.fonts.len());
    println!("Voices: {} available", fp.voices.len());
    println!("Device Memory: {:?} GB", fp.navigator.device_memory);
}
```

### GeoIP locale resolution

```rust
use camoufox_core::geoip::get_geolocation;
use camoufox_core::locale::locale_from_region;

fn main() {
    // From IP address (requires MaxMind DB installed)
    let geo = get_geolocation("8.8.8.8").unwrap();
    println!("Timezone: {}", geo.timezone);
    println!("Coords: {}, {}", geo.latitude, geo.longitude);

    // Statistical locale from region code
    let locale = locale_from_region("JP").unwrap();
    println!("Locale: {}-{}", locale.language, locale.region.unwrap());
}
```

## Project Structure

```
camoufox-rs/
├── Cargo.toml                  # Workspace root
├── data/                       # Embedded at compile time (include_str!)
│   ├── fingerprint-presets.json
│   ├── fonts.json
│   ├── voices.json
│   └── territoryInfo.xml
└── crates/
    ├── camoufox-fingerprint/   # Pure fingerprint generation (no deps)
    ├── camoufox-core/          # Browser management + launch
    └── camoufox-cli/           # CLI binary
```

### Crate overview

| Crate | Purpose | Key deps |
|-------|---------|----------|
| `camoufox-fingerprint` | Fingerprint generation from embedded presets | `serde`, `rand` |
| `camoufox-core` | Download, install, configure, launch browser | `tokio`, `reqwest`, `rusqlite`, `maxminddb` |
| `camoufox-cli` | CLI tool (`camoufox` command) | `clap`, `indicatif` |

## How It Works

1. `camoufox fetch` downloads the pre-built Camoufox browser from GitHub releases
2. On launch, a realistic device fingerprint is generated
3. Config is serialized to JSON and chunked into environment variables
4. Browser process is spawned with the config injected
5. Browser reads `CAMOU_CONFIG_1`, `CAMOU_CONFIG_2`... on startup
6. WebSocket endpoint is returned for Playwright connection

## License

MIT
