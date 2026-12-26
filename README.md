# YoRHa: Continuum

Native Rust + [GPUI](https://www.gpui.rs/) desktop launcher for **NieR:Automata** multiplayer and mods, featuring clean backend/bridge/frontend separation, per-user installation, and automatic updates via `gpui-updater` and Sparkle 2.

## Features

- **Native Performance** — Built in Rust with GPUI for a fast, lightweight desktop interface styled after the NieR:Automata aesthetic.
- **Mod & Library Management** — Browse, download, verify, and manage mods with atomic updates and safe archive extraction.
- **Cross-Platform Game Launching** — Automatic Steam library discovery (`libraryfolders.vdf`), Proton/Wine/CrossOver detection, and detached game process monitoring.
- **Automatic Updates** — Silent in-place updates on Windows/Linux (`gpui-updater`) and Sparkle 2 on macOS.
- **Integrations** — Optional Logto OAuth2 PKCE account sign-in, ranked/PvP API integration, and local Discord Rich Presence.
- **Offline Distribution** — Dedicated `nexus` channel (**YoRHa: Network**) with bundled offline mods.

## Quick Start

```sh
# Run in development mode
cargo run

# Run with live UI hot-reloading
cargo run -p yc-app --features hot-ui

# Build release binary
cargo build --release

# Build release package for current OS (stable | beta | dev | nexus)
npm run release:stable
```

## Documentation

| Document | Description |
| --- | --- |
| [Architecture](docs/ARCHITECTURE.md) | Workspace crate layout (`shared`, `backend`, `bridge`, `frontend`) and services |
| [Building & Releasing](docs/RELEASING.md) | Cross-platform packaging (`scripts/release.mjs`) and Windows SignPath CI |
| [Nexus Mods CI](docs/NEXUS_MODS.md) | Building, auditing, and uploading **YoRHa: Network** releases to Nexus Mods |
| [Code Signing Policy](docs/CODE_SIGNING.md) | SignPath Foundation team roles, signing scope, and provenance |
| [Privacy Policy](PRIVACY.md) | Network communications, optional authentication, and local data handling |

## Code Signing

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

See the full [Code Signing Policy](docs/CODE_SIGNING.md) for team roles, build provenance, and the scope of signed artifacts.

## Privacy Policy

See [PRIVACY.md](PRIVACY.md) for details on network communications, optional authentication, and third-party services used by this application.

## License

This project is licensed under the **GNU General Public License v3.0** (`GPL-3.0-or-later`). See [LICENSE](LICENSE) for the full license text.
