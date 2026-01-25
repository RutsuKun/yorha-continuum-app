#[allow(dead_code)]
#[allow(unused_variables)]
#[allow(unreachable_code)]

use crate::{injector, AppState};
use ipc::command::IpcServerCommand;
use tauri::{Emitter, Manager, State};
use tracing::info;

#[cfg(target_os = "linux")]
use fork::{daemon, Fork};
#[cfg(target_os = "linux")]
use std::{fs::metadata, path::PathBuf};
use std::{
    process::Command,
    thread::{self},
};
#[cfg(target_os = "windows")]
use windows::Win32::{
    Foundation::CloseHandle,
    System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    },
}; // dep: fork = "0.1"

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

#[allow(dead_code)]
pub fn process_exists(filename: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snapshot.is_err() {
                return false;
            }
            let snapshot = snapshot.unwrap();

            let mut entry = PROCESSENTRY32W::default();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

            if Process32FirstW(snapshot, &mut entry).is_ok() {
                loop {
                    let exe_name = String::from_utf16_lossy(
                        &entry
                            .szExeFile
                            .iter()
                            .take_while(|&&c| c != 0)
                            .cloned()
                            .collect::<Vec<u16>>(),
                    );

                    if exe_name.eq_ignore_ascii_case(filename) {
                        CloseHandle(snapshot).unwrap();
                        return true;
                    }

                    if !Process32NextW(snapshot, &mut entry).is_ok() {
                        break;
                    }
                }
            }

            CloseHandle(snapshot).unwrap();
            false
        }
    }
    #[allow(unreachable_code)]
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[tauri::command]
pub fn is_game_opened(state: State<AppState>, app: tauri::AppHandle) -> bool {
    use std::time::{SystemTime, UNIX_EPOCH};

    #[cfg(target_os = "windows")]
    {
        let mut is_active = state.discord.is_active.lock().unwrap();
        let mut start_time = state.discord.start_time.lock().unwrap();

        if process_exists("NieRAutomata.exe") {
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

            return true;
        } else {
            *is_active = false;
            *start_time = None;

            drop(is_active);
            drop(start_time);

            app.emit_to("main", "game-status", "closed").unwrap();

            return false;
        }
    }

    #[allow(unreachable_code)]
    #[cfg(not(target_os = "windows"))]
    {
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

                info!("Preparing to inject...");

                thread::spawn(move || {
                    injector::inject_mod_loader_windows(mod_loader_path.clone(), game_exe_path);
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
