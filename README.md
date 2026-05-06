# Camoufox

A Rust client library for [Camoufox](https://camoufox.com) — the stealth browser built for AI agents.

Generates realistic fingerprints, manages browser installations, and launches Camoufox with full anti-detection configuration.

## Features

- **Fingerprint generation** — realistic navigator, screen, fonts, voices, audio, WebGL
- **Multi-version management** — install, switch, and manage multiple browser versions
- **GeoIP + locale** — automatic timezone/locale from proxy IP (MaxMind)
- **Statistical locale selection** — weighted by real-world language population data (CLDR)
- **WebGL sampling** — OS-weighted vendor/renderer from SQLite database
- **Cross-platform** — Windows, macOS, Linux (x86_64, arm64)

## Installation

### From source

```bash
git clone https://github.com/daijro/camoufox.git
cd camoufox
cargo install --path crates/camoufox-cli
```

### Prerequisites

| OS | Requirements |
|----|-------------|
| **Windows** | [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022) with "Desktop development with C++" workload |
| **macOS** | Xcode Command Line Tools: `xcode-select --install` |
| **Linux** | `build-essential` package: `sudo apt install build-essential pkg-config libssl-dev` |

Rust toolchain (1.70+): [rustup.rs](https://rustup.rs)

## Usage

### CLI

```bash
# Install browser binary
camoufox fetch

# List installed versions
camoufox list

# Set active version
camoufox set official/stable

# Launch with Playwright inspector
camoufox test https://browserleaks.com/canvas

# Start WebSocket server
camoufox server

# Show install path
camoufox path
```

### As a library

Add to your `Cargo.toml`:

```toml
[dependencies]
camoufox-core = { path = "crates/camoufox-core" }
tokio = { version = "1", features = ["full"] }
```

```rust
use camoufox_core::{CamoufoxOptions, launch};

#[tokio::main]
async fn main() {
    let browser = CamoufoxOptions::new()
        .headless(true)
        .os("windows")
        .window(1920, 1080)
        .launch()
        .await
        .expect("Failed to launch");

    // Connect with any Playwright client via WebSocket
    println!("WebSocket: {:?}", browser.ws_endpoint);
}
```

### Fingerprint-only usage

Use the fingerprint crate standalone (no network, no IO):

```toml
[dependencies]
camoufox-fingerprint = { path = "crates/camoufox-fingerprint" }
```

```rust
use camoufox_fingerprint::generate_fingerprint;

let fp = generate_fingerprint(Some("windows"), Some((1920, 1080))).unwrap();
println!("UA: {}", fp.navigator.user_agent);
println!("Screen: {}x{}", fp.screen.width, fp.screen.height);
println!("Fonts: {} installed", fp.fonts.len());
```

## Project Structure

```
camoufox/
├── Cargo.toml              # Workspace root
├── data/                   # Embedded at compile time
│   ├── fingerprint-presets.json
│   ├── fonts.json
│   ├── voices.json
│   └── territoryInfo.xml
└── crates/
    ├── camoufox-fingerprint/   # Fingerprint generation (standalone)
    ├── camoufox-core/          # Browser lifecycle management
    └── camoufox-cli/           # CLI binary
```

## How It Works

1. Generates a statistically-realistic device fingerprint
2. Serializes config to JSON, chunks into environment variables
3. Launches the Camoufox browser binary with config injected
4. Browser reads `CAMOU_CONFIG_1`, `CAMOU_CONFIG_2`... on startup
5. Returns WebSocket endpoint for Playwright connection

The browser binary is downloaded separately via `camoufox fetch` from GitHub releases.

## License

MIT
