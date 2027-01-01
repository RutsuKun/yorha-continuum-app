#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod animations;
mod assets;
mod components;
mod hot_bridge;
mod http_client;
mod i18n;
mod image_cache;
#[cfg(all(target_os = "linux", feature = "self-updater"))]
mod linux_pkg_updater;
#[cfg(all(target_os = "macos", feature = "self-updater"))]
mod macos_sparkle;
mod screens;
mod state;
mod theme;

use crate::assets::{register_embedded_fonts, EmbeddedAssets};
use crate::http_client::ReqwestHttpClient;
use crate::screens::main_screen::open_main_window;
use crate::state::AppState;
use gpui::AppContext;
#[cfg(all(target_os = "macos", feature = "self-updater"))]
use gpui_updater::AppcastSource;
#[cfg(all(not(target_os = "macos"), feature = "self-updater"))]
use gpui_updater::StaticManifestSource;
#[cfg(feature = "self-updater")]
use gpui_updater::{EngineConfig, Updater};
use yc_backend::platform::is_packaged;
use yc_backend::single_instance::SingleInstanceGuard;
#[cfg(feature = "self-updater")]
use yc_backend::updater::{parse_semver_lenient, BackendUpdater};
use yc_bridge::{BackendBridge, BackendEvent};
#[cfg(feature = "self-updater")]
use yc_shared::current_release_profile;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let bridge = BackendBridge::new();

    // Single-instance lock & `--launch-mod=<id>` forwarding
    let bridge_for_ipc = bridge.clone();
    let _single_instance = match SingleInstanceGuard::acquire(&args, move |maybe_mod| {
        bridge_for_ipc.emit_event(BackendEvent::ActivateWindow);
        if let Some(mod_id) = maybe_mod {
            bridge_for_ipc.emit_event(BackendEvent::LaunchModRequested(mod_id));
        }
    }) {
        Some(guard) => guard,
        None => return,
    };

    // Start backend services (logging, legacy Electron background cleanup, Discord RPC, game monitor)
    i18n::init_from_preference(yc_shared::DEFAULT_LANGUAGE);
    animations::init_from_system(bridge.system_animations_enabled());
    bridge.bootstrap();

    // Queue initial `--launch-mod` if invoked from a desktop shortcut
    if let Some(mod_id) = _single_instance.consume_launch_mod() {
        bridge.emit_event(BackendEvent::LaunchModRequested(mod_id));
    }

    let bridge_for_app = bridge.clone();
    let bridge_for_quit = bridge.clone();
    let bridge_for_shutdown = bridge.clone();

    let http_client = std::sync::Arc::new(ReqwestHttpClient::new(bridge.runtime_handle()));

    gpui_platform::application()
        .with_assets(EmbeddedAssets)
        .with_http_client(http_client)
        .run(move |cx| {
            register_embedded_fonts(cx);
            crate::hot_bridge::init(cx);

            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            cx.on_app_quit(move |_| {
                let bridge = bridge_for_quit.clone();
                async move {
                    bridge.shutdown();
                }
            })
            .detach();

            #[cfg(feature = "self-updater")]
            let gpui_updater_entity = {
                let profile = current_release_profile();
                let current_ver = parse_semver_lenient(&profile.effective_version())
                    .unwrap_or_else(|| gpui_updater::Version::new(2, 3, 9));
                let feed_url = BackendUpdater::gpui_updater_feed_url();

                // Build gpui-updater Entity:
                // - macOS: HeadlessSparkleDriver (Sparkle 2 SPUUpdater with custom SPUUserDriver,
                //          no Sparkle window — rendered through our in-app update modal), falling
                //          back to AppcastSource when unbundled.
                // - Windows / Linux: StaticManifestSource for seamless user-wide atomic updates.
                if profile.is_nexus_build() {
                    None
                } else {
                    Some(cx.new(|cx| {
                        #[cfg(target_os = "macos")]
                        {
                            match crate::macos_sparkle::HeadlessSparkleDriver::load() {
                                Ok(Some(sparkle)) => return Updater::with_driver(sparkle, cx),
                                Ok(None) => {}
                                Err(err) => {
                                    yc_backend::logging::log_backend(
                                        "WARN",
                                        "updater",
                                        &format!("HeadlessSparkleDriver unavailable, falling back to AppcastSource: {err}"),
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
                                            crate::linux_pkg_updater::LinuxPackageUpdaterDriver::new(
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
                                            crate::linux_pkg_updater::LinuxPackageUpdaterDriver::new(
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
            };

            #[cfg(feature = "self-updater")]
            let app_state = cx.new(|cx| AppState::new(bridge_for_app, gpui_updater_entity, cx));
            #[cfg(not(feature = "self-updater"))]
            let app_state = cx.new(|cx| AppState::new(bridge_for_app, cx));

            // Always open the main window immediately for instant startup.
            open_main_window(app_state.clone(), cx);

            // Run the update check immediately in the background; MainScreen will show the
            // update modal with the changelog if an update is available.
            let should_check_updates =
                is_packaged() || std::env::var("FORCE_UPDATE_CHECK").ok().as_deref() == Some("1");
            if should_check_updates {
                app_state.update(cx, |s, cx| s.trigger_update_check(true, cx));
            }

            cx.activate(true);
        });

    bridge_for_shutdown.shutdown();
}

#[cfg(all(target_os = "macos", feature = "self-updater"))]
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
