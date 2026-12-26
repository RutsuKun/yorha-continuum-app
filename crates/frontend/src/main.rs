#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod components;
mod hot_bridge;
mod http_client;
mod i18n;
mod image_cache;
mod screens;
mod state;
mod theme;

use crate::assets::{register_embedded_fonts, EmbeddedAssets};
use crate::http_client::ReqwestHttpClient;
use crate::screens::main_screen::open_main_window;
use crate::state::AppState;
use gpui::{AppContext, Application};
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
    bridge.bootstrap();

    // Queue initial `--launch-mod` if invoked from a desktop shortcut
    if let Some(mod_id) = _single_instance.consume_launch_mod() {
        bridge.emit_event(BackendEvent::LaunchModRequested(mod_id));
    }

    let bridge_for_app = bridge.clone();
    let bridge_for_quit = bridge.clone();
    let bridge_for_shutdown = bridge.clone();

    let http_client = std::sync::Arc::new(ReqwestHttpClient::new(bridge.runtime_handle()));

    Application::new()
        .with_assets(EmbeddedAssets)
        .with_http_client(http_client)
        .run(move |cx| {
            register_embedded_fonts(cx);
            crate::hot_bridge::init(cx);

            cx.on_window_closed(|cx| {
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
                // - macOS: SparkleDriver (Sparkle 2) when running from a .app bundle with Sparkle.framework,
                //          falling back to AppcastSource.
                // - Windows / Linux: StaticManifestSource for seamless user-wide atomic updates.
                if profile.is_nexus_build() {
                    None
                } else {
                    Some(cx.new(|cx| {
                        #[cfg(target_os = "macos")]
                        {
                            match gpui_updater_sparkle::SparkleDriver::load(
                                gpui_updater_sparkle::SparkleOptions::new(),
                            ) {
                                Ok(Some(sparkle)) => return Updater::with_driver(sparkle, cx),
                                Ok(None) => {}
                                Err(err) => {
                                    yc_backend::logging::log_backend(
                                        "WARN",
                                        "updater",
                                        &format!("SparkleDriver unavailable, falling back to AppcastSource: {err}"),
                                    );
                                }
                            }
                            Updater::new(
                                AppcastSource::new(&feed_url),
                                EngineConfig::new(current_ver),
                                cx,
                            )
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
                            Updater::new(StaticManifestSource::new(&feed_url), cfg, cx)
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

            // Run the update check immediately in the background; MainScreen will open the
            // update splash window only if an update is actually available.
            let should_check_updates =
                is_packaged() || std::env::var("FORCE_UPDATE_CHECK").ok().as_deref() == Some("1");
            if should_check_updates {
                app_state.update(cx, |s, cx| s.trigger_update_check(true, cx));
            }

            cx.activate(true);
        });

    bridge_for_shutdown.shutdown();
}
