# Privacy Policy

**YoRHa: Continuum** (including **YoRHa: Continuum Beta** and **YoRHa: Network**) is an open-source desktop launcher licensed under the GNU General Public License v3.0.

This application does not include advertising, analytics, or background behavioral telemetry. It only communicates with external networked systems as necessary to provide core launcher functionality or features explicitly initiated by the user.

## Network Communications & Data Handling

1. **Mod & Release Manifests (`https://releases.yasupa.de/`)**
   - The launcher fetches public manifest JSON files and mod archives when browsing, installing, or updating mods.
   - No personal data is transmitted; only standard HTTP request metadata (such as IP address and User-Agent) is processed by the hosting server.

2. **Automatic Launcher Updates (`https://launcher-updates.yasupa.de/`)**
   - In the `stable` and `beta` channels, the launcher checks for application updates via `gpui-updater` (Windows/Linux) or Sparkle 2 (macOS) and downloads signed update packages when available.
   - Automatic self-updates are compiled out and disabled in the `nexus` (**YoRHa: Network**) distribution.

3. **Account Authentication (`https://tbnf2e.logto.app/` — Logto)**
   - Signing in is optional and only occurs when explicitly triggered by the user via an OAuth 2.0 PKCE browser flow.
   - Resulting session tokens are stored locally using platform-specific encrypted storage (Windows DPAPI, macOS Keychain, or Linux Secret Service).
   - For details on how Logto handles authentication data, see the [Logto Privacy Policy](https://logto.io/privacy-policy).

4. **Community & Ranked Backend API (`https://gitlab.yasupa.de/api-graphql`)**
   - Used to retrieve public ranked/multiplayer data and, when signed in, user account profile information requested through the launcher UI.

5. **Discord Rich Presence (Local IPC)**
   - When enabled, the launcher communicates locally with a running Discord desktop client over a local named pipe (Windows) or Unix domain socket (macOS/Linux) to display game/mod activity.
   - Governed by the [Discord Privacy Policy](https://discord.com/privacy).

6. **Nexus Mods (`https://www.nexusmods.com` / `https://api.nexusmods.com`)**
   - The `nexus` (**YoRHa: Network**) distribution may query public Nexus Mods version metadata to inform users about new releases on Nexus Mods.
   - Governed by the [Nexus Mods Privacy Policy](https://help.nexusmods.com/article/20-privacy-policy).

## Local Storage

Configuration files, downloaded mod archives, and diagnostic logs are stored locally on the user's device (for example under `%APPDATA%\yorha-continuum-app` on Windows). Diagnostic logs are never uploaded automatically.

## Contact

If you have questions regarding privacy or data handling in this project, please open an issue on the [GitHub repository](https://github.com/RutsuKun/yorha-continuum-app/issues).
