# YoRHa: Continuum — GPUI Rust Rewrite (`gpui_rewrite`)

Exact Rust + GPUI rewrite of the Electron NAO-App launcher with clean backend/bridge/frontend separation, user-wide installation, background migration from Electron, and automatic updates via `gpui-updater` + Sparkle 2.

## Workspace Architecture (Mirrors Electron `main` / `preload` / `renderer`)

- `crates/shared` — Shared DTOs, `release-profiles.json` loader, `AppConfig`, manifests, updater types, launcher argument builders (`src/types/` equivalent).
- `crates/backend` — All native backend services (`src/main/` equivalent):
  - `platform.rs`, `config_store.rs` (preserves & migrates `%APPDATA%\yorha-continuum-app` and legacy `nao-app`), `logging.rs`
  - `single_instance.rs` (single-instance lock + `--launch-mod` IPC handoff)
  - `electron_migration.rs` (detects & silently uninstalls legacy Electron installations in background)
  - `discord_ipc.rs` / `discord_presence.rs` (native Windows named pipe & Unix socket RPC)
  - `desktop_shortcut.rs` (Windows `.lnk`, macOS `.app`)
  - `nexus_bundle.rs` (offline Nexus Mods bundled manifest & file installer)
  - `updater.rs` (`gpui-updater-core`, `gpui-updater-sparkle`, Nexus GraphQL, Linux store feeds)
  - `game/` (Steam `libraryfolders.vdf` discovery, Proton/NotProton/CrossOver/Wine detection & verification, process monitor for `nams.exe`, detached launcher)
  - `http_api.rs` (manifests, atomic file downloads with progress, safe zip extraction, GraphQL ranked API, Logto OAuth2 PKCE loopback flow & My Account API)
- `crates/bridge` — Typed command & event bridge (`src/preload/` equivalent): decouples UI from backend via `BackendBridge` and `BackendEvent` channel.
- `crates/frontend` — GPUI native desktop app (`src/renderer/` equivalent):
  - `theme.rs` & `assets.rs` (exact NieR palette `#4e4b42` / `#cdc8b0`, channel top-nav colors, embedded `ITCBenguiatStd` fonts, `bg.png`, `app-icon.svg`)
  - `components/` (reusable `ui`, `top_navigation`, `browse`, `library`, `mod_view`, `pvp`, `settings`, `modals`)
  - `screens/` (`splash` & `main_screen`)
- `packaging/` — User-wide Windows NSIS installer (`windows/installer.nsi`), macOS Sparkle 2 bundler (`macos/package-macos.sh`), and release builder (`release.mjs`).

## Development & Building

```sh
# Run in development mode
cargo run --manifest-path gpui_rewrite/Cargo.toml

# Run in development mode with live UI hot-reloading (hot-ui)
cargo run --manifest-path gpui_rewrite/Cargo.toml -p yorha-continuum --features hot-ui

# Build release binary (Electron uninstaller migration & hot-ui disabled by default)
cargo build --release --manifest-path gpui_rewrite/Cargo.toml

# Build with Electron migration/uninstaller enabled
cargo build --release --manifest-path gpui_rewrite/Cargo.toml --features electron-migration

# Build Windows user-wide installer + latest.yml + gpui-updater manifest.json
node gpui_rewrite/packaging/release.mjs stable
# Or with Electron migration/uninstaller enabled:
node gpui_rewrite/packaging/release.mjs stable --electron-migration

# Build macOS .app + .dmg + Sparkle 2 appcast
bash gpui_rewrite/packaging/macos/package-macos.sh stable arm64
bash gpui_rewrite/packaging/macos/package-macos.sh stable x64
```

## Seamless Migration from Electron

1. **Windows**: `packaging/release.mjs` outputs both `latest.yml` (for existing `electron-updater` users) and `manifest.json` (for future `gpui-updater` atomic in-place updates). When an existing Electron user updates, `electron-updater` runs the new user-wide NSIS installer silently (`/S`), which installs into `%LOCALAPPDATA%\Programs\YoRHa Continuum`, uninstalls the previous Electron version in the background, preserves `%APPDATA%\yorha-continuum-app`, and launches the new GPUI app. Future updates happen silently in-place via `gpui-updater` without any installer wizard or UAC prompt.
2. **macOS**: `packaging/macos/package-macos.sh` preserves `CFBundleIdentifier`, `SUFeedURL`, and `SUPublicEDKey`, embeds `Sparkle.framework`, and uses `gpui-updater-sparkle` (`SparkleDriver`). Existing macOS Electron users receive the GPUI build seamlessly through Sparkle 2.

