// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod injector;
use std::process::Command;
use std::ptr::null_mut;
use std::sync::{Arc, Mutex};
use std::thread;
use tokio::task::LocalSet;
use tokio::time::{sleep, Duration};

use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use tauri::{CustomMenuItem, Manager, State, SystemTray, SystemTrayEvent, SystemTrayMenu};

use steamlocate::SteamDir;
use winapi::um::winuser;

struct PresenceState {
    is_active: Arc<Mutex<bool>>,
    start_time: Arc<Mutex<Option<i64>>>,
    party_id: Arc<Mutex<Option<String>>>,
    party_size: Arc<Mutex<Option<(i32, i32)>>>,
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
    let mut steamdir = SteamDir::locate().unwrap();
    let nier_path = match steamdir.app(&524220) {
        Some(app) => {
            let mut path = app.path.clone();
            path.push("NieRAutomata.exe");
            path.to_string_lossy().into_owned()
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

        let mut party_id = state.party_id.lock().unwrap();
        let mut party_size = state.party_size.lock().unwrap();

        *party_id = Some(String::from("ae488379-351d-4a4f-ad32-2b9b01c91657"));
        *party_size = Some((1, 64));

        *is_active = true;

        app.emit_to("main", "game-status", "opened").unwrap();

        true
    } else {
        *is_active = false;
        *start_time = None;
        app.emit_to("main", "game-status", "closed").unwrap();

        false
    }
}

#[tauri::command]
fn run_game(os: &str, game_exe_path: String, mod_loader_path: String) {
    println!("Run Game");
    match os {
        "windows" => {
            #[cfg(target_os = "windows")]
            {
                println!("Preparing to start game...");

                let game_exe_path = game_exe_path.clone();

                thread::spawn(move || {
                    match Command::new("powershell")
                        .arg("-command")
                        .arg(&format!("start {:?}", game_exe_path))
                        .spawn()
                    {
                        Ok(_) => println!("Game launched..."),
                        Err(message) => println!("Couldn't launch: {}", message),
                    };
                });

                let mod_loader_path = mod_loader_path.clone();

                println!("Preparing to inject...");

                tauri::async_runtime::spawn(async move {
                    sleep(Duration::from_millis(3000)).await;
                    injector::inject_mod_loader_windows(mod_loader_path);
                });
            }
        }
        "macos" | "linux" => {
            match std::process::Command::new("wine")
                .arg(game_exe_path)
                .spawn()
            {
                Ok(_) => println!("Launching..."),
                Err(message) => println!("Couldn't launch: {}", message),
            };
        }
        _ => {
            println!("Unsupported OS");
        }
    }
}

pub fn set_panichandler() {
    std::panic::set_hook(Box::new(|p| {
        let backtrace = std::backtrace::Backtrace::capture();
        let l_msg: Vec<u16> = format!("{} Backtrace: \n {backtrace}\0", p.to_string())
            .encode_utf16()
            .collect();
        let l_title: Vec<u16> = "Rust panic alert!\0".encode_utf16().collect();
        unsafe {
            winapi::um::winuser::MessageBoxW(
                null_mut(),
                l_msg.as_ptr(),
                l_title.as_ptr(),
                winuser::MB_OK | winuser::MB_ICONINFORMATION,
            );
        }
    }));
}

fn main() {
    set_panichandler();

    let name = CustomMenuItem::new("name".to_string(), "NieR Automata: Online").disabled();
    let hide = CustomMenuItem::new("hide".to_string(), "Hide");
    let close = CustomMenuItem::new("close".to_string(), "Close");

    let tray_menu = SystemTrayMenu::new()
        .add_item(name)
        .add_item(hide)
        .add_item(close);

    let tray = SystemTray::new()
        .with_menu(tray_menu)
        .with_tooltip("NieR Automata: Online");

    let mut builder = tauri::Builder::default()
        .manage(PresenceState {
            is_active: Arc::new(Mutex::new(false)),
            start_time: Arc::new(Mutex::new(None)),
            party_id: Arc::new(Mutex::new(None)),
            party_size: Arc::new(Mutex::new(None)),
        })
        .system_tray(tray)
        .on_system_tray_event(|app, event| match event {
            SystemTrayEvent::DoubleClick {
                position: _,
                size: _,
                ..
            } => {
                println!("system tray received a double click");
            }
            SystemTrayEvent::LeftClick {
                position: _,
                size: _,
                ..
            } => {
                let item_handle = app.tray_handle().get_item("hide");
                let window = app.get_window("main").unwrap();
                item_handle.set_title("Hide").unwrap();
                window.unminimize().unwrap();
                window.show().unwrap();
                window.set_focus().unwrap();
                println!("system tray received a left click");
            }
            SystemTrayEvent::MenuItemClick { id, .. } => {
                let item_handle = app.tray_handle().get_item(&id);

                match id.as_str() {
                    "close" => {
                        std::process::exit(0);
                    }
                    "hide" => {
                        let window = app.get_window("main").unwrap();
                        if window.is_visible().unwrap() {
                            if cfg!(target_os = "windows") {
                                window.hide().unwrap();
                            } else {
                                window.minimize().unwrap();
                            }

                            item_handle.set_title("Show").unwrap();
                        } else {
                            window.show().unwrap();

                            if cfg!(target_os = "windows") {
                                window.show().unwrap();
                            } else {
                                window.unminimize().unwrap();
                            }

                            window.set_focus().unwrap();
                            item_handle.set_title("Hide").unwrap();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        })
        .on_window_event(|event| match event.event() {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                if cfg!(target_os = "windows") {
                    event.window().hide().unwrap();
                } else {
                    event.window().minimize().unwrap();
                }

                api.prevent_close();
            }
            _ => {}
        })
        .setup(|app| {
            let app_handle = Arc::new(Mutex::new(app.handle().clone()));

            tauri::async_runtime::spawn({
                let app_handle = app_handle.clone();
                async move {
                    sleep(Duration::from_secs(10)).await;

                    let app = app_handle.lock();
                    app.unwrap()
                        .emit_to("main", "game-status", "eeeeeee")
                        .unwrap();
                }
            });

            let is_active = app.state::<PresenceState>().is_active.clone();
            let start_time = app.state::<PresenceState>().start_time.clone();
            // let party_id = app.state::<PresenceState>().party_id.clone();
            // let party_size = app.state::<PresenceState>().party_size.clone();

            tauri::async_runtime::block_on(async move {
                let local = LocalSet::new();

                local
                    .run_until(async move {
                        tokio::task::spawn_local(async move {
                            let mut client = match DiscordIpcClient::new("1267800792811835446") {
                                Ok(client) => client,
                                Err(err) => {
                                    println!(
                                        "[Discord Rich Presence] Initialization error: {:?}",
                                        err
                                    );
                                    return;
                                }
                            };

                            match client.connect() {
                                Ok(_) => loop {
                                    {
                                        let is_active = is_active.lock().unwrap();
                                        let start_time = start_time.lock().unwrap();
                                        // let party_id = party_id.lock().unwrap();
                                        // let party_size = party_size.lock().unwrap();

                                        let mut activity = activity::Activity::new()
                                            .assets(activity::Assets::new().large_image("logo"));

                                        if *is_active {
                                            activity = activity.state("Playing the game");
                                        } else {
                                            activity = activity.state("Browsing mods");
                                        }

                                        if let Some(timestamp) = *start_time {
                                            activity = activity.timestamps(
                                                activity::Timestamps::new().start(timestamp),
                                            );
                                        }

                                        // if let Some(party_id) = &*party_id {
                                        //     println!("has party");
                                        //     if let Some((current_size, max_size)) = *party_size {
                                        //         activity = activity.party(
                                        //             activity::Party::new()
                                        //                 .id(party_id)
                                        //                 .size([current_size, max_size]),
                                        //         );
                                        //     }

                                        //     // activity = activity.secrets(
                                        //     //     activity::Secrets::new()
                                        //     //         .join("abc")
                                        //     //         .r#match("efg")
                                        //     //         .spectate("hij"),
                                        //     // );
                                        // }

                                        match client.set_activity(activity) {
                                            Ok(_) => {
                                                println!("[Discord Rich Presence] set success")
                                            }
                                            Err(err) => {
                                                println!(
                                                    "[Discord Rich Presence] set error: {:?}",
                                                    err
                                                )
                                            }
                                        }
                                    }

                                    // client.clear_activity().unwrap();

                                    sleep(Duration::from_secs(10)).await;
                                },
                                Err(err) => {
                                    println!("[Discord Rich Presence] connect error: {:?}", err);
                                    // Tutaj możesz podjąć dalsze kroki, jak na przykład próba ponownego połączenia.
                                }
                            }
                        })
                        .await
                        .unwrap()
                    })
                    .await;
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            set_window_fullscreen,
            detect_steam_game_path,
            run_game,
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
