use ipc::command::IpcServerCommand;
use tauri::{Manager, State, Emitter};
use tracing::info;
use crate::{injector, AppState};

use std::{
    process::Command,
    thread::{self},
};
#[cfg(target_os = "linux")]
use fork::{daemon, Fork};
#[cfg(target_os = "linux")]
use std::{fs::metadata, path::PathBuf}; // dep: fork = "0.1"

use steamlocate::SteamDir;

// // Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
pub fn open_devtools(app: tauri::AppHandle) {
    let window = app.get_webview_window("main").unwrap();
    let _ = window.open_devtools();
}

#[tauri::command]
pub fn open_folder(path: String) {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .args(["/open,", &path]) // The comma after select is not a typo
            .spawn()
            .unwrap();
    }

    #[cfg(target_os = "linux")]
    {
        if path.contains(",") {
            // see https://gitlab.freedesktop.org/dbus/dbus/-/issues/76
            let new_path = match metadata(&path).unwrap().is_dir() {
                true => path,
                false => {
                    let mut path2 = PathBuf::from(path);
                    path2.pop();
                    path2.into_os_string().into_string().unwrap()
                }
            };
            Command::new("xdg-open").arg(&new_path).spawn().unwrap();
        } else {
            if let Ok(Fork::Child) = daemon(false, false) {
                Command::new("dbus-send")
                    .args([
                        "--session",
                        "--dest=org.freedesktop.FileManager1",
                        "--type=method_call",
                        "/org/freedesktop/FileManager1",
                        "org.freedesktop.FileManager1.ShowItems",
                        format!("array:string:\"file://{path}\"").as_str(),
                        "string:\"\"",
                    ])
                    .spawn()
                    .unwrap();
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open").args(["-R", &path]).spawn().unwrap();
    }
}

#[tauri::command]
pub fn set_window_fullscreen(app: tauri::AppHandle) {
    let window = app.get_webview_window("main").unwrap();
    let _ = window.set_fullscreen(true);
}

#[tauri::command]
pub fn detect_steam_game_path() -> String {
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
pub fn is_game_opened(state: State<AppState>, app: tauri::AppHandle) -> bool {
    use std::time::{SystemTime, UNIX_EPOCH};

    use dll_syringe::process::OwnedProcess;



    let mut is_active = state.discord.is_active.lock().unwrap();
    let mut start_time = state.discord.start_time.lock().unwrap();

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
pub fn run_game(os: &str, game_exe_path: String, mod_loader_path: String) {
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

#[tauri::command]
pub async fn ipc_send_command(command: IpcServerCommand, app: tauri::AppHandle) {
    let connection = app.state::<AppState>().ipc_connection.clone();

    let connection = connection.clone().lock().unwrap().to_owned().unwrap();

    let _ = connection.send_command::<IpcServerCommand>(command).await;
}
