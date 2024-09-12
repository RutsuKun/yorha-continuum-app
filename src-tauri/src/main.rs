// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod discord;
mod injector;
mod ipc;
use discord::*;
use ipc::*;

use std::panic;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread::{self};

use tracing::{error, info, Level};
use tracing_subscriber::FmtSubscriber;

use tauri::{CustomMenuItem, Manager, State, SystemTray, SystemTrayEvent, SystemTrayMenu};

use steamlocate::SteamDir;

struct PresenceState {
    is_active: Arc<Mutex<bool>>,
    start_time: Arc<Mutex<Option<i64>>>,
    username: Arc<Mutex<Option<String>>>, // party_id: Arc<Mutex<Option<String>>>,
                                          // party_size: Arc<Mutex<Option<(i32, i32)>>>,
}

// Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn set_window_fullscreen(app: tauri::AppHandle) {
    let window = app.get_window("main").unwrap();
    let _ = window.set_fullscreen(true);
}

#[tauri::command]
fn detect_steam_game_path() -> String {
    let steamdir = SteamDir::locate();

    let nier_path = match steamdir {
        Some(mut dir) => {
            let path = match dir.app(&524220) {
                Some(app) => {
                    let mut path = app.path.clone();
                    path.push("NieRAutomata.exe");
                    path.to_string_lossy().into_owned()
                }
                None => "null".to_string(),
            };

            path
        }
        None => "null".to_string(),
    };

    nier_path
}

#[tauri::command]
#[cfg(target_os = "windows")]
fn is_game_opened(state: State<PresenceState>, app: tauri::AppHandle) -> bool {
    use std::time::{SystemTime, UNIX_EPOCH};

    use dll_syringe::process::OwnedProcess;

    let mut is_active = state.is_active.lock().unwrap();
    let mut start_time = state.start_time.lock().unwrap();

    if let Some(_) = OwnedProcess::find_first_by_name("NieRAutomata.exe") {
        if start_time.is_none() {
            *start_time = Some(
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

        *is_active = true;

        drop(is_active);
        drop(start_time);

        app.emit_to("main", "game-status", "opened").unwrap();

        true
    } else {
        *is_active = false;
        *start_time = None;

        drop(is_active);
        drop(start_time);

        app.emit_to("main", "game-status", "closed").unwrap();

        false
    }
}

#[tauri::command]
fn run_game(os: &str, game_exe_path: String, mod_loader_path: String) {
    info!("Run Game");
    match os {
        "windows" => {
            #[cfg(target_os = "windows")]
            {
                info!("Preparing to start game...");

                let game_exe_path = game_exe_path.clone();

                thread::spawn(move || {
                    let command = if game_exe_path.contains("steamapps") {
                        format!("start steam://launch/524220")
                    } else {
                        format!("start {:?}", game_exe_path)
                    };

                    match Command::new("powershell")
                        .arg("-command")
                        .arg(command)
                        .spawn()
                    {
                        Ok(_) => info!("Game launched..."),
                        Err(message) => info!("Couldn't launch: {}", message),
                    };
                });

                info!("Preparing to inject...");

                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(tokio::time::Duration::from_millis(10000)).await;
                    injector::inject_mod_loader_windows(mod_loader_path.clone());
                });
            }
        }
        "macos" | "linux" => {
            match std::process::Command::new("wine")
                .arg(game_exe_path)
                .spawn()
            {
                Ok(_) => info!("Launching..."),
                Err(message) => info!("Couldn't launch: {}", message),
            };
        }
        _ => {
            info!("Unsupported OS");
        }
    }
}

pub fn init_panic_handler() {
    unsafe {
        std::env::set_var("RUST_BACKTRACE", "1");
    }

    std::panic::set_hook(Box::new(|p| {
        let backtrace = std::backtrace::Backtrace::capture();
        let msg = format!("{} Backtrace: \n {backtrace}", p.to_string());

        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Rust panic alert!")
            .set_description(&msg)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }));
}

pub fn test_panic_error() {
    let result = panic::catch_unwind(|| {
        panic!("This is a test panic");
    });

    if result.is_err() {
        println!("Panic handler został wywołany poprawnie.");
    } else {
        println!("Panic nie wystąpił.");
    }
}

fn init_logger() {
    let subscriber = FmtSubscriber::builder()
        .with_target(false)
        .with_file(true)
        // all spans/events with a level higher than TRACE (e.g, debug, info, warn, etc.)
        // will be written to stdout.
        .with_max_level(Level::INFO)
        // completes the builder.
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");
}

#[cfg(target_os = "windows")]
fn start_check_if_game_is_opened(state: State<PresenceState>, app: tauri::AppHandle) {
    use std::time::{SystemTime, UNIX_EPOCH};

    use dll_syringe::process::OwnedProcess;
    use tokio::time::interval;

    info!("start_check_if_game_is_opened()");

    let is_active = Arc::clone(&state.is_active);
    let start_time = Arc::clone(&state.start_time);

    let app = app.clone();

    tauri::async_runtime::spawn(async move {
        let mut interval = interval(tokio::time::Duration::from_secs(5));

        loop {
            interval.tick().await;

            let mut is_active_lock = is_active.lock().unwrap();
            let mut start_time_lock = start_time.lock().unwrap();

            if let Some(_) = OwnedProcess::find_first_by_name("NieRAutomata.exe") {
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
#[tokio::main(flavor = "multi_thread", worker_threads = 1)]
async fn main() {
    init_panic_handler();
    init_logger();

    // let name = CustomMenuItem::new("name".to_string(), "NieR Automata: Online").disabled();
    // let hide = CustomMenuItem::new("hide".to_string(), "Hide");
    // let close = CustomMenuItem::new("close".to_string(), "Close");

    // let tray_menu = SystemTrayMenu::new()
    //     .add_item(name)
    //     .add_item(hide)
    //     .add_item(close);

    // let tray = SystemTray::new()
    //     .with_menu(tray_menu)
    //     .with_tooltip("NieR Automata: Online");

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            info!("{}, {argv:?}, {cwd}", app.package_info().name);
            app.trigger_global("single-instance", Some("yes".to_string()))
        }))
        .manage(PresenceState {
            is_active: Arc::new(Mutex::new(false)),
            start_time: Arc::new(Mutex::new(None)),
            username: Arc::new(Mutex::new(Some("".to_owned()))),
            // party_id: Arc::new(Mutex::new(None)),
            // party_size: Arc::new(Mutex::new(None)),
        })
        // .system_tray(tray)
        // .on_system_tray_event(|app, event| match event {
        //     SystemTrayEvent::DoubleClick {
        //         position: _,
        //         size: _,
        //         ..
        //     } => {
        //         info!("system tray received a double click");
        //     }
        //     SystemTrayEvent::LeftClick {
        //         position: _,
        //         size: _,
        //         ..
        //     } => {
        //         let item_handle = app.tray_handle().get_item("hide");
        //         let window = app.get_window("main").unwrap();

        //         let overlay_button = app.get_window("overlay-button");

        //         if let Some(overlay_button) = overlay_button {
        //             info!(
        //                 "overlayButton visible {}",
        //                 overlay_button.is_visible().unwrap()
        //             );

        //             if overlay_button.is_visible().unwrap() == false {
        //                 item_handle.set_title("Hide").unwrap();
        //                 window.unminimize().unwrap();
        //                 window.show().unwrap();
        //                 window.set_focus().unwrap();
        //                 info!("system tray received a left click");
        //             }
        //         } else {
        //             item_handle.set_title("Hide").unwrap();
        //             window.unminimize().unwrap();
        //             window.show().unwrap();
        //             window.set_focus().unwrap();
        //             info!("system tray received a left click");
        //         }
        //     }
        //     SystemTrayEvent::MenuItemClick { id, .. } => {
        //         let item_handle = app.tray_handle().get_item(&id);
        //         match id.as_str() {
        //             "close" => {
        //                 std::process::exit(0);
        //             }
        //             "hide" => {
        //                 let window = app.get_window("main").unwrap();
        //                 let overlay_button = app.get_window("overlay-button");

        //                 if window.is_visible().unwrap() {
        //                     if cfg!(target_os = "windows") {
        //                         window.hide().unwrap();
        //                     } else {
        //                         window.minimize().unwrap();
        //                     }
        //                     item_handle.set_title("Show").unwrap();
        //                 } else {
        //                     if let Some(overlay_button) = overlay_button {
        //                         info!(
        //                             "overlayButton visible {}",
        //                             overlay_button.is_visible().unwrap()
        //                         );

        //                         if overlay_button.is_visible().unwrap() == false {
        //                             if cfg!(target_os = "windows") {
        //                                 window.show().unwrap();
        //                             } else {
        //                                 window.unminimize().unwrap();
        //                             }
        //                             window.set_focus().unwrap();
        //                             item_handle.set_title("Hide").unwrap();
        //                         }
        //                     } else {
        //                         if cfg!(target_os = "windows") {
        //                             window.show().unwrap();
        //                         } else {
        //                             window.unminimize().unwrap();
        //                         }
        //                         window.set_focus().unwrap();
        //                         item_handle.set_title("Hide").unwrap();
        //                     }
        //                 }
        //             }
        //             _ => {}
        //         }
        //     }
        //     _ => {}
        // })
        // .on_window_event(|event| match event.event() {
        //     tauri::WindowEvent::CloseRequested { api, .. } => {
        //         if cfg!(target_os = "windows") {
        //             event.window().hide().unwrap();
        //         } else {
        //             event.window().minimize().unwrap();
        //         }
        //         api.prevent_close();
        //     }
        //     _ => {}
        // })
        .setup(|app| {
            let main_window = app.get_window("main").unwrap().clone();
            let is_active = app.state::<PresenceState>().is_active.clone();
            let start_time = app.state::<PresenceState>().start_time.clone();
            let username = app.state::<PresenceState>().username.clone();

            app.listen_global("single-instance", move |_event| {
                match main_window.is_minimized() {
                    Ok(is_minimized) => {
                        if is_minimized {
                            match main_window.unminimize() {
                                Ok(_) => {
                                    let _ = main_window.set_focus();
                                }
                                Err(_) => {}
                            }
                        }
                    }
                    Err(_) => {}
                }

                match main_window.is_visible() {
                    Ok(is_visible) => {
                        if is_visible == false {
                            match main_window.show() {
                                Ok(_) => {
                                    let _ = main_window.set_focus();
                                }
                                Err(_) => {}
                            }
                        }
                    }
                    Err(_) => {}
                }
            });

            init_ipc(username.clone());

            app.listen_global("discord-username", move |_event| {
                let mut username_lock = username.lock().unwrap();

                if username_lock.clone().unwrap().to_string()
                    != _event.payload().unwrap().to_string()
                {
                    *username_lock = Some(_event.payload().unwrap().to_string());

                    info!(
                        "NEW USERNAME {}",
                        username_lock.clone().unwrap().to_string()
                    );
                }

                drop(username_lock);
            });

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

            let app_cloned = app.app_handle().clone();

            tokio::task::spawn(async {
                init_discord_username(app_cloned).await;
            });

            let state = app.state::<PresenceState>();

            start_check_if_game_is_opened(state, app.handle());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            set_window_fullscreen,
            detect_steam_game_path,
            run_game
        ]);

    #[cfg(target_os = "windows")]
    {
        builder = builder.invoke_handler(tauri::generate_handler![
            greet,
            set_window_fullscreen,
            detect_steam_game_path,
            run_game,
            is_game_opened
        ]);
    }

    builder
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
