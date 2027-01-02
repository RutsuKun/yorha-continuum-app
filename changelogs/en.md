## 3.7.0 (02.01.2027)

### Features

- **Linux only:** Added Windows 11-style rounded corners (`8px`) to the main window when client-side decorations are supported, automatically falling back to square corners when unavailable
- **Linux only:** Added Flatpak packaging support and Flathub metadata

### Bug Fixes

- **Linux only:** Fixed resolving bundled Nexus Mods resources in `.AppImage`, `.deb`, `.rpm`, and `.snap` packages
- **Linux only:** Fixed main window resizing and maximizing to keep the intended fixed window size
- **Linux only (Flatpak):** Fixed selecting the game folder via the desktop portal and detecting host Steam installations

## 3.6.0 (01.01.2027)

### Features

- **Linux only:** Added `.rpm` and `.snap` package formats alongside `.AppImage`, `.deb`, and `.tar.gz`
- **Linux only:** Added `XDG_DATA_HOME` support for storing application data
- **Linux only:** Set Wayland application ID and automatic desktop icon registration for proper taskbar and launcher integration
- **Linux only:** Added in-app self-updater for `.deb` and `.rpm` packages using `pkexec` (with automatic fallback to the system software center) and automatic relaunch after updating

### Performance Improvements

- **Linux/macOS (Wine):** Symlinked the Wine app data directory instead of copying files on every launch, with a minimal fallback copy for sandboxed runtimes

### Bug Fixes

- **Linux only:** Hid the duplicate native window titlebar using client-side decorations and enabled dragging the window from the top navigation bar
- **Linux only:** Bundled required runtime shared libraries (such as `libxkbcommon-x11`) into `.AppImage` and `.snap` packages and declared runtime dependencies in `.deb` and `.rpm` packages
- **Linux only:** Prevented `.AppImage` and `.deb` desktop entries from shadowing each other in desktop menus and fixed icon permissions
- **Linux only:** Fixed `.AppImage` self-updates to download the `.AppImage` artifact instead of `.tar.gz` and fixed file permissions in `.tar.gz` bundles
- **Linux only:** Fixed `.snap` runtime compatibility on `core24` with `mesa-2404` GPU/Vulkan support, bundled `libvulkan.so.1`, Wayland socket bridging, and sanitized host Vulkan ICD paths
- **Linux/macOS:** Added automatic fallback to an encrypted `auth-session.enc` file when the OS keyring is unavailable

## 3.5.0 (01.01.2027)

### Features

- Automatically check all installed mods for updates when **Run all mods** is enabled, and update all outdated mods before launching the game
- Added `--show-splash` to the game launch arguments (including the manual launch command in **Troubleshooting**)

### Bug Fixes

- **Linux only:** Enabled Wayland, X11, and font-kit support in GPUI to fix windowing and font rendering on Linux
- **macOS only:** Removed legacy `AppleLanguages` system defaults synchronization when changing the app language

## 3.4.0 (30.12.2026)

### Features

- Added smooth UI animations for page transitions, cards, modals, dropdowns, toast notifications, and hover surfaces
- Added automatic detection of operating system animation/motion preferences, along with a manual toggle in **Settings**

### Bug Fixes

- **Windows only:** Fixed blurry font rendering by upgrading to GPUI 0.3.0 with native Windows ClearType subpixel text rendering

## 3.3.0 (29.12.2026)

### Features

- Added periodic background update checks on the `stable` and `beta` channels so running apps detect new versions automatically without needing a restart
- Deferred showing the update modal while the game is running and automatically display it once the game closes

## 3.2.0 (28.12.2026)

### Features

- Replaced the separate update splash screen with an integrated in-app update modal displaying the localized changelog and live download progress
- **macOS only:** Updates now display and install directly inside the in-app update modal using Sparkle under the hood, replacing the native Sparkle window

### Bug Fixes

- Fixed the main window opening in the background on startup and after restarting from an update

## 3.1.1 (28.12.2026)

### Features

- Added a **Changelog** button in **Settings** to view release notes directly inside the app
- Added localized release notes in all supported app languages across the in-app **Changelog**, the update screen, and macOS Sparkle updates
- **macOS only:** Synced the selected app language with macOS so native dialogs such as Sparkle Updater follow your chosen language

## 3.0.4 (28.12.2026)

- **macOS only:** Automatically starts Steam in the background when launching the game with NotProton if Steam isn't already running, so you no longer need to open Steam manually first
- **macOS only:** Added a notification while waiting for Steam to start before launching the game

## 3.0.3 (28.12.2026)

- Moved **Library** to the first position in the top navigation bar for quicker access to your installed mods
- Matched the mod order in **Library** to the catalog order shown in **Browse mods**
- Updated the back button on mod pages to return you to the view you came from (**Library** or **Browse mods**)
- Fixed an issue where the default app background could disappear after updating, and improved image caching reliability

## 3.0.0 (26.12.2026)

- Complete rewrite of the app in **Rust** — faster startup, lower memory usage, and a smoother, more responsive interface
- Seamless in-place updates with no installer popups after upgrading to 3.0.0
- Added a new **Troubleshooting** tab with automated diagnostics, quick folder access, and shareable reports

## 2.3.9 (10.12.2026)

- General stability improvements and bug fixes

## 2.3.8 (05.12.2026)

- Added a "Login with Discord" option in the account menu for direct Discord sign-in
- Updated account menu icons and labels, with a username fallback when a Discord display name is not set

## 2.3.7 (03.12.2026)

- Added support for the new Moderator role badge and player tag across the navigation bar, profile modal, PvP leaderboard, and in-game player info
- Displayed user role badges and avatar indicators on the PvP leaderboard
- Improved Discord account and role synchronization with real-time updates when your Discord status changes

## 2.3.6 (03.12.2026)

- Added a new Ranked section with Leaderboard, Matches, and Stats views, including player search, filtering, and pagination
- Redesigned the profile management modal with Discord profile sync and improved feedback notifications
- Updated modal headers, close buttons, and interactive styling across the app for better usability

## 2.3.5 (01.12.2026)

- Improved controller and keyboard navigation with smoother switching between mouse and gamepad input
- Refined focus highlights and card outlines on the Browse and Library pages for clearer selection
- Updated the interface styling and layout across menus, modals, and mod management views for better consistency and readability
- General stability improvements and bug fixes

## 2.3.4 (30.11.2026)

- Added visual themes and distinct icons for Beta and Development release channels
- Improved compatibility and detection for Wine and Proton game runtimes
- General stability improvements and bug fixes

## 2.3.3 (27.11.2026)

- Various minor bug fixes

## 2.3.2 (27.11.2026)

- Various minor bug fixes
