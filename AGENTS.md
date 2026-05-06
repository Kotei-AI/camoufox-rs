# AGENTS.md — Camoufox

## What This Is

Rust client library for the Camoufox stealth browser. Generates fingerprints, manages browser binaries, and launches Camoufox with anti-detection config.

## Build

```bash
cargo build --release                      # → target/release/camoufox.exe (5MB)
cargo install --path crates/camoufox-cli   # Install globally as `camoufox`
```

**Windows**: Requires MSVC Build Tools + Windows SDK. Run from "Developer Command Prompt" or call `vcvars64.bat` first.
**Linux**: `sudo apt install build-essential pkg-config libssl-dev`
**macOS**: `xcode-select --install`

## Workspace Structure

```
Cargo.toml                    (workspace root, resolver=2)
data/                         (embedded at compile time via include_str!)
├── fingerprint-presets.json
├── fonts.json
├── voices.json
└── territoryInfo.xml
crates/
├── camoufox-fingerprint/     (standalone, no IO, no network)
├── camoufox-core/            (binary mgmt, launch, geoip, config, webgl)
└── camoufox-cli/             (clap CLI binary → `camoufox` command)
```

## Crate Responsibilities

| Crate | Does | Key deps |
|-------|------|----------|
| `camoufox-fingerprint` | Fingerprint generation from embedded presets. Pure computation. | `serde`, `rand` |
| `camoufox-core` | Download/install browser, resolve versions, build config, launch process, GeoIP, WebGL sampling | `tokio`, `reqwest`, `rusqlite`, `maxminddb` |
| `camoufox-cli` | CLI wrapping core | `clap`, `indicatif` |

## Key Design Decisions

- **Data embedded at compile time** — `include_str!()` from `data/` directory. No runtime file loading for presets.
- **Config via env vars** — Browser reads `CAMOU_CONFIG_1`, `CAMOU_CONFIG_2`... Chunked at 2047 bytes (Windows) or 32767 (Unix).
- **Browser binary is separate** — Not in this repo. Downloaded from GitHub releases via `camoufox fetch`.
- **Feature flags**: `geoip` (MaxMind lookup), `webgl` (SQLite sampling) — both default-on.
- **`rusqlite` with `bundled`** — Compiles SQLite from source, no system dependency needed.
- **Workspace deps** — All shared deps declared in root `Cargo.toml` `[workspace.dependencies]`.

## Conventions

- `thiserror` for all error enums
- `tokio` async runtime (full features)
- `serde` + `serde_json` serialization
- `OnceLock` for lazy static data loading
- `tracing` for logging (not `log`)
- Edition 2021

## Gotchas

- **`include_str!` paths are relative to source file** — `../../../data/foo.json` from `crates/*/src/*.rs` reaches repo root `data/`.
- **Windows build needs vcvars64.bat** — Without it, `link.exe` can't find `kernel32.lib`.
- **`rusqlite` bundled feature** — Compiles C code, needs a C compiler on all platforms.
- **WebGL database (`webgl_data.db`)** — NOT embedded. Expected at runtime in install dir. Bundled with browser binary download.
- **Process orphan prevention** — `LaunchedBrowser` kills child on `Drop`. On Windows uses `CREATE_NO_WINDOW` flag.
