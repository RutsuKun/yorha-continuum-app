# Code Signing Policy

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

## Team Roles

- **Authors / Committers:** Project maintainers with write access to the GitHub repository (`@RutsuKun` and designated contributors).
- **Reviewers:** Project maintainers responsible for reviewing pull requests and release changes prior to merging into protected branches.
- **Approvers:** Project maintainers (`@RutsuKun`) with multi-factor authentication (MFA) enabled on both GitHub and SignPath who approve signing requests for official releases.

## Build Provenance

All signed Windows binaries are compiled from this repository's public source code on GitHub-hosted Actions runners (`.github/workflows/release-windows.yml`) and submitted directly to SignPath via the official SignPath GitHub Action. Local or self-hosted builds are never signed with the SignPath Foundation certificate.

## Scope of Signed Artifacts

Only Windows executables and installers built directly from this repository are signed with the SignPath Foundation certificate:

- Main launcher executables (`yorha-continuum.exe`, `yorha-network.exe`)
- Windows NSIS installers (`*_setup.exe`)

Third-party or separately distributed mod binaries bundled in the offline Nexus Mods package (`resources/nexus-mods/*`) are **not** signed with this certificate.

## Privacy Policy

See [PRIVACY.md](../PRIVACY.md) for information on how this application handles network requests, optional user authentication, and third-party services.
