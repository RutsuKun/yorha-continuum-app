#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod animations;
mod assets;
mod components;
mod hot_bridge;
mod http_client;
mod i18n;
mod image_cache;
mod screens;
mod state;
mod theme;
#[cfg(feature = "self-updater")]
mod updater;

use crate::assets::{register_embedded_fonts, EmbeddedAssets};
use crate::http_client::ReqwestHttpClient;
use crate::screens::main_screen::open_main_window;
use crate::state::AppState;
use gpui::AppContext;
use yc_backend::platform::is_packaged;
use yc_backend::single_instance::SingleInstanceGuard;
use yc_bridge::{BackendBridge, BackendEvent};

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
            let gpui_updater_entity = crate::updater::create_updater_entity(cx);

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
