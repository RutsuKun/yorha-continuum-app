//! Platform-specific `gpui-updater` setup and drivers.
//!
//! - **macOS:** `HeadlessSparkleDriver` (Sparkle 2 `SPUUpdater` with custom
//!   `SPUUserDriver`), falling back to `AppcastSource` when unbundled.
//! - **Linux:** `LinuxPackageUpdaterDriver` (`pkexec` + `xdg-open` fallback) for
//!   `.deb`/`.rpm` installations, and `StaticManifestSource` for `.AppImage` /
//!   portable `.tar.gz` binaries.
//! - **Windows:** `StaticManifestSource` for seamless user-wide atomic updates.

#[cfg(target_os = "linux")]
mod linux_pkg;
#[cfg(target_os = "macos")]
pub mod macos_sparkle;

use gpui::{App, AppContext, Entity};
#[cfg(target_os = "macos")]
use gpui_updater::AppcastSource;
#[cfg(not(target_os = "macos"))]
use gpui_updater::StaticManifestSource;
use gpui_updater::{EngineConfig, Updater};
use yc_backend::updater::{parse_semver_lenient, BackendUpdater};
use yc_shared::current_release_profile;

/// Creates the `gpui-updater` entity for the active release channel and platform.
/// Returns `None` for Nexus Mods builds (which do not use the in-app self-updater).
pub fn create_updater_entity(cx: &mut App) -> Option<Entity<Updater>> {
    let profile = current_release_profile();
    if profile.is_nexus_build() {
        return None;
    }

    let current_ver = parse_semver_lenient(&profile.effective_version())
        .unwrap_or_else(|| gpui_updater::Version::new(2, 3, 9));
    let feed_url = BackendUpdater::gpui_updater_feed_url();

    Some(cx.new(|cx| {
        #[cfg(target_os = "macos")]
        {
            match macos_sparkle::HeadlessSparkleDriver::load() {
                Ok(Some(sparkle)) => return Updater::with_driver(sparkle, cx),
                Ok(None) => {}
                Err(err) => {
                    yc_backend::logging::log_backend(
                        "WARN",
                        "updater",
                        &format!(
                            "HeadlessSparkleDriver unavailable, falling back to AppcastSource: {err}"
                        ),
                    );
                }
            }
            let mut cfg = EngineConfig::new(current_ver);
            if let Some(pubkey) = read_macos_sparkle_ed25519_public_key() {
                cfg = cfg.ed25519_public_key(pubkey);
            }
            Updater::new(AppcastSource::new(&feed_url), cfg, cx)
        }
        #[cfg(not(target_os = "macos"))]
        {
            let mut cfg = EngineConfig::new(current_ver);
            #[cfg(target_os = "windows")]
            {
                // Unsigned Windows builds don't need Authenticode checks; disabling avoids
                // gpui-updater-core spawning a visible PowerShell console window during install.
                cfg = cfg.code_signing(gpui_updater_core::CodeSigning::Off);
            }
            if let Ok(pubkey) = std::env::var("YORHA_MINISIGN_PUBKEY") {
                if !pubkey.trim().is_empty() {
                    cfg = cfg.minisign_public_key(pubkey);
                }
            }
            #[allow(unused_mut)]
            let mut source = StaticManifestSource::new(&feed_url);
            #[cfg(target_os = "linux")]
            {
                use yc_backend::platform::get_linux_package_type;
                use yc_shared::LinuxPackageType;

                source = source.os("linux").arch(std::env::consts::ARCH);
                match get_linux_package_type() {
                    LinuxPackageType::AppImage => {
                        source = source.format("appimage");
                    }
                    LinuxPackageType::Deb => {
                        let deb_source = source.format("deb");
                        return Updater::with_driver(
                            linux_pkg::LinuxPackageUpdaterDriver::new(
                                LinuxPackageType::Deb,
                                deb_source,
                                cfg,
                            ),
                            cx,
                        );
                    }
                    LinuxPackageType::Rpm => {
                        let rpm_source = source.format("rpm");
                        return Updater::with_driver(
                            linux_pkg::LinuxPackageUpdaterDriver::new(
                                LinuxPackageType::Rpm,
                                rpm_source,
                                cfg,
                            ),
                            cx,
                        );
                    }
                    _ => {
                        source = source.format("tar.gz");
                    }
                }
            }
            Updater::new(source, cfg, cx)
        }
    }))
}

#[cfg(target_os = "macos")]
fn read_macos_sparkle_ed25519_public_key() -> Option<String> {
    if let Ok(key) = std::env::var("SUPublicEDKey") {
        let trimmed = key.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    let exe = std::env::current_exe().ok()?;
    let plist_path = exe.parent()?.parent()?.join("Info.plist");
    let plist = std::fs::read_to_string(plist_path).ok()?;
    let after_key = plist.split("<key>SUPublicEDKey</key>").nth(1)?;
    let after_open = after_key.split("<string>").nth(1)?;
    let value = after_open.split("</string>").next()?.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}
