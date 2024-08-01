// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod injector;
use std::thread;
use std::{process::Command, thread::sleep, time::Duration};

use tauri::{CustomMenuItem, SystemTrayMenu, SystemTrayMenuItem};
use tauri::{SystemTray, SystemTrayEvent};

use steamlocate::SteamDir;
use tauri::Manager;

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
            let mut path = app.path.clone(); // Skopiowanie oryginalnej ścieżki
            path.push("NieRAutomata.exe"); // Dodanie nazwy pliku do ścieżki
            path.to_string_lossy().into_owned() // Konwersja do String
        }
        None => "null".to_string(), // Zwrócenie "null" w przypadku braku gry
    };
    nier_path // Zwrócenie ścieżki lub "null"
}

#[tauri::command]
#[cfg(target_os = "windows")]
fn is_game_opened() -> bool {
    use dll_syringe::process::OwnedProcess;
    if let Some(_) = OwnedProcess::find_first_by_name("NieRAutomata.exe") {
        true
    } else {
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

                let handle = thread::spawn(move || {
                    sleep(Duration::from_millis(3000));
                    injector::inject_mod_loader_windows(mod_loader_path);
                });

                handle.join().expect("The thread has panicked");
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

fn main() {
    let quit = CustomMenuItem::new("quit".to_string(), "Quit");
    let hide = CustomMenuItem::new("hide".to_string(), "Hide");
    let tray_menu = SystemTrayMenu::new()
        .add_item(quit)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(hide);

    let tray = SystemTray::new().with_menu(tray_menu);

    let mut builder = tauri::Builder::default()
        .system_tray(tray)
        .on_system_tray_event(|app, event| match event {
            SystemTrayEvent::DoubleClick {
                position: _,
                size: _,
                ..
            } => {
                println!("system tray received a double click");
            }
            SystemTrayEvent::MenuItemClick { id, .. } => {
                let item_handle = app.tray_handle().get_item(&id);

                match id.as_str() {
                    "quit" => {
                        std::process::exit(0);
                    }
                    "hide" => {
                        let window = app.get_window("main").unwrap();
                        if window.is_visible().unwrap() {
                            window.hide().unwrap();
                            item_handle.set_title("Show").unwrap();
                        } else {
                            window.show().unwrap();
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
                event.window().minimize().unwrap();
                api.prevent_close();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            set_window_fullscreen,
            detect_steam_game_path,
            run_game,
        ]);

    #[cfg(target_os = "windows")]
    {
        builder = builder.invoke_handler(tauri::generate_handler![is_game_opened]);
    }

    builder
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
