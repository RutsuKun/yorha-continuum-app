# Building & Releasing

All release packaging is handled by the unified, zero-dependency Node script [`scripts/release.mjs`](../scripts/release.mjs), which writes artifacts to `releases/<channel>/<version>/`.

## Local Development & Builds

```sh
# Development run
cargo run

# Development run with live UI hot-reloading
cargo run -p yc-app --features hot-ui

# Release binary
cargo build --release
```

## Unified Release Packaging

```sh
# Build release artifacts for the current OS (Windows / macOS / Linux)
npm run release:stable
npm run release:beta
npm run release:dev
npm run release:nexus

# Direct invocation with options
node scripts/release.mjs stable
node scripts/release.mjs beta --arch=arm64
node scripts/release.mjs stable --arch=all
```

### Platform Outputs

- **Windows**: Per-user NSIS installer (`*_setup.exe`, installs into `%LOCALAPPDATA%\Programs\<ProductName>` without UAC), standalone binary for `gpui-updater` (`manifest.json`), and `latest.yml`.
- **macOS**: Signed `.app` bundle with embedded `Sparkle.framework`, `.dmg` disk image, and Sparkle 2 appcasts (`appcast-arm64.xml` / `appcast.xml`).
- **Linux**: `.tar.gz`, `.deb`, `.AppImage`, `.rpm`, `.snap`, `manifest.json`, and `latest-linux.yml`.

## Staged Windows CI & SignPath Signing

GitHub Actions (`.github/workflows/release-windows.yml`) uses the staged mode of `scripts/release.mjs` so that both the launcher binary and the NSIS installer are signed via **SignPath Foundation** before updater hashes are generated:

1. `--stage=build` — Compiles the unsigned `.exe` into `releases/<channel>/<version>/unsigned/<arch>/`.
2. **SignPath #1** — Uploads the `.exe` artifact and signs it via `signpath/github-action-submit-signing-request@v3`.
3. `--stage=package --signed-exe=<path>` — Packages the signed `.exe` into the NSIS installer (and portable `.zip` for the `nexus` channel).
4. **SignPath #2** — Uploads and signs the NSIS `*_setup.exe` installer.
5. `--stage=finalize --signed-exe=<path> --signed-installer=<path>` — Places final signed artifacts, computes SHA-256 / SHA-512 manifests (`manifest.json`, `latest.yml`), and removes temporary unsigned files.

## Snap Store Releases (Linux)

Snap Store publishing is handled by [`scripts/snap-store.mjs`](../scripts/snap-store.mjs), which wraps `snapcraft` and automatically resolves the Snap name (`snapStoreAppId` in `release-profiles.json`), version (`Cargo.toml`), and `.snap` artifact from `releases/<channel>/<version>/`.

### Prerequisites

- **Build on Ubuntu 24.04 LTS** (glibc 2.39, e.g. WSL `Ubuntu-24.04`) so the compiled binary matches the Snap `base: core24` runtime and stays forward-compatible with newer distributions.
- Install packaging and publishing tools on Linux/WSL:
  ```sh
  sudo apt install -y squashfs-tools
  sudo snap install snapcraft --classic
  ```

### One-Time Setup

```sh
# 1. Authenticate with Ubuntu One (skipped automatically if SNAPCRAFT_STORE_CREDENTIALS is set)
npm run snap:login
npm run snap -- whoami

# 2. Register the snap name on the Snap Store (once per snap ID)
npm run snap -- register --channel stable   # yorha-continuum
npm run snap -- register --channel beta     # yorha-continuum-beta

# Optional: export scoped credentials for CI / headless shells
npm run snap -- export-login --channel beta
```

To make a snap publicly searchable in Ubuntu App Center, set **Visibility → Public** in the Snapcraft dashboard (`https://snapcraft.io/<snap-name>/settings`). Both `yorha-continuum` (`stable`) and `yorha-continuum-beta` (`beta`) are packaged with `grade: stable` and published to their own `stable` Snap channel.

### Building & Publishing

```sh
# 1. Build Linux artifacts (including .snap) on Ubuntu 24.04
npm run release:beta
# or for stable:
npm run release:stable

# 2. Preview the resolved .snap file, SHA-256, and snapcraft command
npm run snap:upload:beta -- --dry-run

# 3. Upload and release to the Snap Store
npm run snap:upload:beta
npm run snap:upload:stable

# Check published revisions & channels
npm run snap:status -- --channel beta

# Promote an existing revision to another Snap risk channel (stable | candidate | beta | edge)
npm run snap:release -- --channel stable --revision <rev> --snap-channel stable
```

Additional flags supported by `scripts/snap-store.mjs`: `--version <ver>`, `--arch <x64|arm64>`, `--file <path>`, `--snap-channel <channel>`, `--no-release`, and `--dry-run`.
