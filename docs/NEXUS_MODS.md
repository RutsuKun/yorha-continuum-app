# Nexus Mods Release & CI

The `nexus` channel builds **YoRHa: Network** (`yorha-network.exe` on Windows, `yorha-network` on macOS/Linux) with offline bundled mods (`resources/nexus-mods/`), producing both portable `.zip` archives and platform installers:

- **Windows**: Portable zip `releases/nexus/<version>/yorha-network-app_win_<version>_<arch>.zip` (containing `yorha-network.exe` + `resources/nexus-mods/`), unpacked portable directory, and per-user NSIS installer `releases/nexus/<version>/yorha-network-app_win_<version>_setup.exe`.
- **macOS**: Zip `releases/nexus/<version>/yorha-network-app_macos_<version>_<arch>.zip` containing the signed `.dmg`, plus `releases/nexus/<version>/yorha-network-app_macos_<version>_<arch>.dmg`.
- **Linux**: Portable zip `releases/nexus/<version>/yorha-network-app_linux_<version>_<arch>.zip` and `.AppImage` / `.deb` / `.tar.gz` in `releases/nexus/<version>/`.

## Nexus CI Commands (`scripts/nexus-ci.mjs`)

| Command | Description |
| --- | --- |
| `npm run nexus:status` | Show current Nexus Mods file entries and versions for `win`, `mac-x64`, `mac-arm64`, and `linux` |
| `npm run nexus:audit` | Inspect built binaries (SHA-256, VirusTotal links, Authenticode signatures, PE metadata) |
| `npm run nexus:init -- --platform <target> --save` | Create a new file entry on Nexus Mods and save its `fileGroupIds` entry into `release-profiles.json` |
| `npm run nexus:upload -- --platform <target>` | Upload `.zip` by default on all platforms (override with `--installer` / `--artifact installer` to upload the raw installer) and post changelog from `changelogs/en.md` (skipped automatically if an entry for that version already exists on Nexus Mods) |

Common options: `--platform <win|mac-x64|mac-arm64|linux>`, `--version <ver>`, `--artifact <zip|installer>`, `--installer`, `--zip`, `--file <path>`, `--api-key <key>`, `--dry-run`, `--no-changelog`, `--force-changelog`, `--no-archive`, `--update-mod-version`.

## Example: Releasing to Nexus Mods

1. Update the Nexus version in `release-profiles.json` (`nexusMods.version`) and add release notes to `changelogs/en.md`.
2. Build the Nexus release package and audit it:

```sh
npm run release:nexus
npm run nexus:audit -- --platform win
```

3. Verify the upload payload with a dry run (no API key required):

```sh
npm run nexus:upload -- --platform win --dry-run
```

4. Upload the package to Nexus Mods:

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
