#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod components;
mod http_client;
mod image_cache;
mod screens;
mod state;
mod theme;

use crate::assets::{apply_window_icon, register_embedded_fonts, EmbeddedAssets};
use crate::http_client::ReqwestHttpClient;
use crate::screens::main_screen::open_main_window;
use crate::screens::splash::SplashScreen;
use crate::state::AppState;
use gpui::{px, size, AppContext, Application, TitlebarOptions, WindowBounds, WindowOptions};
#[cfg(target_os = "macos")]
use gpui_updater::AppcastSource;
#[cfg(not(target_os = "macos"))]
use gpui_updater::StaticManifestSource;
use gpui_updater::{EngineConfig, Updater};
use yorha_backend::platform::is_packaged;
use yorha_backend::single_instance::SingleInstanceGuard;
use yorha_backend::updater::{parse_semver_lenient, BackendUpdater};
use yorha_bridge::{BackendBridge, BackendEvent};
use yorha_shared::current_release_profile;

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
    bridge.bootstrap();

    // Queue initial `--launch-mod` if invoked from a desktop shortcut
    if let Some(mod_id) = _single_instance.consume_launch_mod() {
        bridge.emit_event(BackendEvent::LaunchModRequested(mod_id));
    }

    let bridge_for_app = bridge.clone();
    let bridge_for_shutdown = bridge.clone();

    let http_client = std::sync::Arc::new(ReqwestHttpClient::new(bridge.runtime_handle()));

    Application::new()
        .with_assets(EmbeddedAssets)
        .with_http_client(http_client)
        .run(move |cx| {
            register_embedded_fonts(cx);

            let profile = current_release_profile();
            let current_ver = parse_semver_lenient(&profile.effective_version())
                .unwrap_or_else(|| gpui_updater::Version::new(2, 3, 9));
            let feed_url = BackendUpdater::gpui_updater_feed_url();

            // Build gpui-updater Entity:
            // - macOS: SparkleDriver (Sparkle 2) when running from a .app bundle with Sparkle.framework,
            //          falling back to AppcastSource.
            // - Windows / Linux: StaticManifestSource for seamless user-wide atomic updates.
            let gpui_updater_entity = if profile.is_nexus_build() {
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
                                yorha_backend::logging::log_backend(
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
                        if let Ok(pubkey) = std::env::var("YORHA_MINISIGN_PUBKEY") {
                            if !pubkey.trim().is_empty() {
                                cfg = cfg.minisign_public_key(pubkey);
                            }
                        }
                        Updater::new(StaticManifestSource::new(&feed_url), cfg, cx)
                    }
                }))
            };

            let app_state = cx.new(|cx| AppState::new(bridge_for_app, gpui_updater_entity, cx));

            let show_splash =
                is_packaged() || std::env::var("FORCE_UPDATE_CHECK").ok().as_deref() == Some("1");

            if show_splash {
                let bounds = WindowBounds::centered(size(px(400.0), px(300.0)), cx);
                let _ = cx.open_window(
                    WindowOptions {
                        window_bounds: Some(bounds),
                        is_resizable: false,
                        titlebar: Some(TitlebarOptions {
                            title: Some(profile.app_name.into()),
                            appears_transparent: true,
                            traffic_light_position: None,
                        }),
                        ..Default::default()
                    },
                    move |window, cx| {
                        apply_window_icon(window);
                        cx.new(|cx| SplashScreen::new(app_state, cx))
                    },
                );
            } else {
                open_main_window(app_state, cx);
            }

            cx.activate(true);
        });

    bridge_for_shutdown.shutdown();
}
