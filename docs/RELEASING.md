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
