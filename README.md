# YoRHa: Continuum — GPUI Rust Launcher

Exact Rust + GPUI rewrite of the Electron NAO-App launcher with clean backend/bridge/frontend separation, user-wide installation, background migration from Electron, and automatic updates via `gpui-updater` + Sparkle 2.

## Workspace Architecture (Mirrors Electron `main` / `preload` / `renderer`)

- `crates/shared` — Shared DTOs, `release-profiles.json` loader, `AppConfig`, manifests, updater types, launcher argument builders (`src/types/` equivalent).
- `crates/backend` — All native backend services (`src/main/` equivalent):
  - `platform.rs`, `config_store.rs` (preserves & migrates `%APPDATA%\yorha-continuum-app` and legacy `nao-app`), `logging.rs`
  - `single_instance.rs` (single-instance lock + `--launch-mod` IPC handoff)
  - `electron_migration.rs` (detects & uninstalls legacy Electron installations at runtime via startup modal)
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
- `build/` — App icons (`icons/`, `icons-beta/`, `icons-dev/`, `nams-icons/`) and user-wide Windows NSIS installer (`installer.nsi`).
- `scripts/` — Unified cross-platform release builder (`release.mjs`) for Windows, macOS, and Linux, Nexus Mods CI (`nexus-ci.mjs`), and Sparkle key helper (`generate-sparkle-keys.mjs`).

## Development & Building

```sh
# Run in development mode
cargo run

# Run in development mode with live UI hot-reloading (hot-ui)
cargo run -p yc-app --features hot-ui

# Build release binary (electron-migration enabled by default; hot-ui disabled by default)
cargo build --release

# Build without Electron migration feature
cargo build --release --no-default-features

# Build unified release for current OS (Windows / macOS / Linux)
# Outputs directly to releases/<channel>/<version>/
npm run release:stable
npm run release:beta
npm run release:dev
npm run release:nexus

# Or invoke the unified Node script directly with options:
node scripts/release.mjs stable
node scripts/release.mjs beta --arch=arm64
node scripts/release.mjs stable --arch=all
node scripts/release.mjs stable --no-electron-migration
```

## Seamless Migration from Electron

1. **Windows**: `scripts/release.mjs` outputs both `latest.yml` (for existing `electron-updater` users) and `manifest.json` (for future `gpui-updater` atomic in-place updates). When an existing Electron user updates, `electron-updater` runs the new user-wide NSIS installer silently (`/S`), which installs into `%LOCALAPPDATA%\Programs\YoRHa Continuum`, preserves `%APPDATA%\yorha-continuum-app`, and launches the new GPUI app. At startup, the app detects any installed legacy Electron versions and displays a modal allowing the user to uninstall them. Future updates happen silently in-place via `gpui-updater` without any installer wizard or UAC prompt.
2. **macOS**: `scripts/release.mjs` preserves `CFBundleIdentifier`, `SUFeedURL`, and `SUPublicEDKey`, embeds `Sparkle.framework`, builds the `.dmg`, and generates Sparkle 2 appcasts (`appcast-arm64.xml` / `appcast.xml`) in `releases/<channel>/<version>/`. Existing macOS Electron users receive the GPUI build seamlessly through Sparkle 2.

## Nexus Mods Release & CI

The `nexus` channel builds **YoRHa: Network** (`yorha-network.exe` on Windows, `yorha-network` on macOS/Linux) with offline bundled mods (`resources/nexus-mods/`), creating both portable `.zip` archives and platform installers:

- **Windows**: portable zip `releases/nexus/<version>/yorha-network-app_win_<version>_<arch>.zip` (with `yorha-network.exe` + `resources/nexus-mods/`), unpacked portable directory, and user-wide NSIS installer `releases/nexus/<version>/yorha-network-app_win_<version>_setup.exe`.
- **macOS**: zip `releases/nexus/<version>/yorha-network-app_macos_<version>_<arch>.zip` containing the signed `.dmg`, plus `releases/nexus/<version>/yorha-network-app_macos_<version>_<arch>.dmg`.
- **Linux**: portable zip `releases/nexus/<version>/yorha-network-app_linux_<version>_<arch>.zip` and `.AppImage` / `.deb` / `.tar.gz` in `releases/nexus/<version>/`.

### Nexus CI Commands (`scripts/nexus-ci.mjs`)

| Command | Description |
| --- | --- |
| `npm run nexus:status` | Show current Nexus Mods file entries and versions for `win`, `mac-x64`, `mac-arm64`, and `linux` |
| `npm run nexus:audit` | Inspect built binaries (SHA-256, VirusTotal links, Authenticode signatures, PE metadata) |
| `npm run nexus:init -- --platform <target> --save` | Create a new file entry on Nexus Mods and save its `fileGroupIds` entry into `release-profiles.json` |
| `npm run nexus:upload -- --platform <target>` | Upload `.zip` by default on all platforms (override with `--installer` / `--artifact installer` to upload the raw installer) and post changelog from `CHANGELOG.md` |

Common options: `--platform <win|mac-x64|mac-arm64|linux>`, `--version <ver>`, `--artifact <zip|installer>`, `--installer`, `--zip`, `--file <path>`, `--api-key <key>`, `--dry-run`, `--no-changelog`, `--no-archive`, `--update-mod-version`.

### Example: Releasing to Nexus Mods

1. Update the Nexus version in `release-profiles.json` (`nexusMods.version`) and add release notes to `CHANGELOG.md`.
2. Build the Nexus release installer and audit it:

```sh
npm run release:nexus
npm run nexus:audit -- --platform win
```

3. Verify the upload payload with a dry run (no API key required):

```sh
npm run nexus:upload -- --platform win --dry-run
```

4. Upload the installer to Nexus Mods:

```powershell
# PowerShell (Windows)
$env:NEXUSMODS_API_KEY = "your-nexus-api-key"
npm run nexus:upload -- --platform win --update-mod-version
```

```sh
# bash / zsh (macOS / Linux)
NEXUSMODS_API_KEY="your-nexus-api-key" npm run nexus:upload -- --platform mac-arm64
```

For a platform that does not yet have a `fileGroupIds` entry in `release-profiles.json`, initialize it once with `--save`:

```sh
NEXUSMODS_API_KEY="your-nexus-api-key" npm run nexus:init -- --platform mac-arm64 --save
```

## Code Signing Policy

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

### Team Roles

- **Authors / Committers:** Project maintainers with write access to the GitHub repository (`@RutsuKun` and designated contributors).
- **Reviewers:** Project maintainers responsible for reviewing pull requests and release changes prior to merging into protected branches.
- **Approvers:** Project maintainers (`@RutsuKun`) with multi-factor authentication (MFA) enabled on both GitHub and SignPath who approve signing requests for official releases.

### Scope of Signed Artifacts

Only Windows binaries and installers compiled directly from this repository's source code on GitHub-hosted Actions runners are signed with the SignPath Foundation certificate:

- Main launcher executables (`yorha-continuum.exe`, `yorha-network.exe`)
- Windows NSIS installers (`*_setup.exe`)

Third-party or separately distributed mod binaries bundled in the offline Nexus Mods package (`resources/nexus-mods/*`) are **not** signed with this certificate.

## Privacy Policy

See [PRIVACY.md](PRIVACY.md) for details on network communications, optional authentication, and third-party services used by this application.

## License

This project is licensed under the **GNU General Public License v3.0** (GPL-3.0-or-later). See [LICENSE](LICENSE) for the full license text.



