# Workspace Architecture

YoRHa: Continuum is structured as a Cargo workspace with strict separation between shared types, native backend services, the typed command/event bridge, and the GPUI frontend.

## Crates

- **`crates/shared`** — Shared DTOs, `release-profiles.json` loader, `AppConfig`, manifests, updater types, and launcher argument builders.
- **`crates/backend`** — Native backend services:
  - `platform.rs`, `config_store.rs` (manages user configuration under `%APPDATA%\yorha-continuum-app` and platform equivalents), `logging.rs`
  - `single_instance.rs` (single-instance lock and `--launch-mod` IPC handoff)
  - `discord_ipc.rs` / `discord_presence.rs` (native Windows named pipe & Unix socket RPC)
  - `desktop_shortcut.rs` (Windows `.lnk` and macOS `.app` shortcut creation)
  - `nexus_bundle.rs` (offline Nexus Mods bundled manifest & file installer)
  - `updater.rs` (`gpui-updater-core`, `gpui-updater-sparkle`, Nexus GraphQL, Linux store feeds)
  - `game/` (Steam `libraryfolders.vdf` discovery, Proton/NotProton/CrossOver/Wine detection & verification, process monitor for `nams.exe`, detached launcher)
  - `http_api.rs` (manifests, atomic file downloads with progress, safe zip extraction, GraphQL ranked API, Logto OAuth2 PKCE loopback flow & My Account API)
- **`crates/bridge`** — Typed command and event bridge decoupling the UI from the backend via `BackendBridge` and `BackendEvent` channels.
- **`crates/frontend`** (`yc-app`) — GPUI native desktop application:
  - `theme.rs` & `assets.rs` (NieR palette `#4e4b42` / `#cdc8b0`, channel top-nav colors, embedded `ITCBenguiatStd` fonts, `bg.png`, `app-icon.svg`)
  - `components/` (reusable `ui`, `top_navigation`, `browse`, `library`, `mod_view`, `pvp`, `settings`, `modals`)
  - `screens/` (`splash` & `main_screen`)

## Supporting Directories

- **`build/`** — Channel-specific app icons (`icons/`, `icons-beta/`, `icons-dev/`, `nams-icons/`) and the per-user Windows NSIS installer script (`installer.nsi`).
- **`scripts/`** — Unified cross-platform release builder (`release.mjs`), Nexus Mods CI (`nexus-ci.mjs`), and Sparkle key generator (`generate-sparkle-keys.mjs`).
- **`.github/workflows/`** — Automated GitHub Actions release and code-signing pipelines.
