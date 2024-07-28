// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod injector;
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
fn run_game(os: &str, game_exe_path: &str, _mod_loader_path: &str) {
    println!("Run Game");
    match os {
        "windows" => {
            #[cfg(target_os = "windows")]
            {
                match std::process::Command::new("powershell")
                    .arg("-command")
                    .arg(&format!("start {:?}", game_exe_path))
                    .spawn()
                {
                    Ok(child) => {
                        println!("Launching game...");

                        injector::inject_dll_windows(child.id(), _mod_loader_path);
                    }
                    Err(message) => println!("Couldn't launch: {}", message),
                };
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
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            greet,
            set_window_fullscreen,
            run_game
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
