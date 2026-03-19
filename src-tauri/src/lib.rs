mod commands;
mod discord;
mod injector;
mod ipc;

use crate::commands::*;
use crate::discord::*;
use crate::ipc::*;

use ::ipc::connection::IpcConnection;
use std::sync::{Arc, Mutex};
use tauri::WindowEvent;
use tauri::{Manager, State};
use tracing::{error, info};

struct DiscordState {
    is_active: Arc<Mutex<bool>>,
    start_time: Arc<Mutex<Option<i64>>>,
}

struct AppState {
    discord: DiscordState,
    ipc_connection: Arc<Mutex<Option<IpcConnection>>>,
    // party_id: Arc<Mutex<Option<String>>>,
    // party_size: Arc<Mutex<Option<(i32, i32)>>>,
}

fn start_check_if_game_is_opened(state: State<AppState>, app: tauri::AppHandle) {
    #[cfg(target_os = "windows")]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        use tauri::Emitter;
        use tokio::time::interval;

        info!("start_check_if_game_is_opened()");

        let is_active = Arc::clone(&state.discord.is_active);
        let start_time = Arc::clone(&state.discord.start_time);

        let app = app.clone();

        tauri::async_runtime::spawn(async move {
            let mut interval = interval(tokio::time::Duration::from_secs(5));

            loop {
                interval.tick().await;

                let mut is_active_lock = is_active.lock().unwrap();
                let mut start_time_lock = start_time.lock().unwrap();

                if process_exists("NieRAutomata.exe") {
                    info!("GAME IS OPENED");
                    if start_time_lock.is_none() {
                        *start_time_lock = Some(
                            SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .unwrap()
                                .as_secs() as i64,
                        );
                    }

                    // let mut party_id = state.party_id.lock().unwrap();
                    // let mut party_size = state.party_size.lock().unwrap();

                    // *party_id = Some(String::from("ae488379-351d-4a4f-ad32-2b9b01c91657"));
                    // *party_size = Some((1, 64));

                    *is_active_lock = true;

                    drop(is_active_lock);
                    drop(start_time_lock);

                    app.emit_to("main", "game-status", "opened").unwrap();
                    app.emit_to("overlay-button", "game-status", "opened")
                        .unwrap();
                } else {
                    *is_active_lock = false;
                    *start_time_lock = None;

                    drop(is_active_lock);
                    drop(start_time_lock);

                    app.emit_to("main", "game-status", "closed").unwrap();
                    app.emit_to("overlay-button", "game-status", "closed")
                        .unwrap();
                }
            }
        });
    }
}

// #[tokio::main(flavor = "multi_thread", worker_threads = 1)]
pub fn run() {
    let dir = std::env::temp_dir();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(
            tauri_plugin_updater::Builder::new()
                .default_version_comparator(|current, update| {
                    // default comparison: `update.version > current`
                    if cfg!(debug_assertions) {
                        return update.version > current;
                    }

                    update.version != current
                })
                .build(),
        )
        .plugin(
            tauri_plugin_log::Builder::new()
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Folder {
                        path: dir,
                        file_name: Some("nao-app".to_owned()),
                    },
                ))
                .build(),
        )
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            info!("{}, {argv:?}, {cwd}", app.package_info().name);

            if let Some(main_window) = app.get_webview_window("main").clone() {
                let is_minimized = main_window.is_minimized().ok();

                if is_minimized == Some(true) {
                    main_window.unminimize().ok();
                }

                main_window.set_focus().ok();
            }
        }))
        .on_window_event(|window, event| {
            if let WindowEvent::Destroyed = event {
                if window.label() == "splashscreen" {
                    let app = window.app_handle();
                    let visible_window_exists = app.webview_windows().values().any(|w| {
                        if let Ok(visible) = w.is_visible() {
                            visible
                        } else {
                            false
                        }
                    });

                    if !visible_window_exists {
                        info!("No visible windows - exiting application");
                        app.exit(0);
                    } else {
                        info!("Main window is visible - not exiting application");
                    }
                }
            }
        })
        .manage(AppState {
            discord: DiscordState {
                is_active: Arc::new(Mutex::new(false)),
                start_time: Arc::new(Mutex::new(None)),
            },
            ipc_connection: Arc::new(Mutex::new(None)),
            // party_id: Arc::new(Mutex::new(None)),
            // party_size: Arc::new(Mutex::new(None)),
        })
        .setup(move |app| {
            let _main_window = app.get_webview_window("main").unwrap().clone();
            let is_active = app.state::<AppState>().discord.is_active.clone();
            let start_time = app.state::<AppState>().discord.start_time.clone();
            // let discord_username = app.state::<AppState>().discord.username.clone();
            // let force_username = app.state::<AppState>().force_username.clone();

            let app_state = app.state::<AppState>();
            let app_handle = app.app_handle().clone();

            init_ipc(app_state, app_handle.clone());

            tauri::async_runtime::spawn(async move {
                match init_discord_client() {
                    Ok(client) => {
                        info!("[Discord Rich Presence] init_discord_client() - SUCCESS");
                        start_discord_presence(is_active, start_time, client);
                    }
                    Err(err) => {
                        error!(
                            "[Discord Rich Presence] start_discord_presence() - ERROR - {}",
                            err.to_string()
                        );
                    }
                }
            });

            init_discord_username(app_handle.clone());

            // init_pad_controller(app_handle.clone());

            let state = app.state::<AppState>();

            start_check_if_game_is_opened(state, app.handle().clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            open_devtools,
            open_folder,
            set_window_fullscreen,
            detect_steam_game_path,
            run_game,
            is_game_opened,
            ipc_send_command
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|_app, _event| {
            // println!("aaaaaaa 4");

            // if let tauri::RunEvent::WindowEvent { label, .. } = event {
            //     println!("{}", label);
            // }
        });
}
