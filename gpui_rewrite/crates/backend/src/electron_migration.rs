//! Detects and silently removes legacy Electron installations in the background
//! when migrating users to the user-wide GPUI Rust application.

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
use crate::logging::log_backend;
#[cfg(all(target_os = "windows", feature = "electron-migration"))]
use yorha_shared::current_channel;

/// Known Electron NSIS uninstall registry subkeys for the stable channel & legacy launcher.
#[cfg(all(target_os = "windows", feature = "electron-migration"))]
const ELECTRON_STABLE_UNINSTALL_KEYS: &[&str] = &[
    // Current Electron stable GUID (yorha.continuum.app)
    "949ead76-d273-57e3-bbd1-629062e8e363",
    // Previous Electron stable GUID (yorha.continuum)
    "51165917-b100-5d8b-a932-91a7dbb8b85c",
    // Legacy NieR Automata Online launcher
    "NieR Automata Online",
];

/// Known Electron NSIS uninstall registry subkeys for the beta channel.
/// Computed by `guidFor("yorha.continuum.beta")` in `scripts/build-release.mjs`.
#[cfg(all(target_os = "windows", feature = "electron-migration"))]
const ELECTRON_BETA_UNINSTALL_KEYS: &[&str] = &["c7acf8ae-b536-589b-8c27-ce6b6284adec"];

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
fn uninstall_keys_for_channel(channel: &str) -> &'static [&'static str] {
    match channel {
        "stable" => ELECTRON_STABLE_UNINSTALL_KEYS,
        "beta" => ELECTRON_BETA_UNINSTALL_KEYS,
        _ => &[],
    }
}

/// Spawns a non-blocking background check on Windows to uninstall any leftover
/// Electron installation silently without touching user AppData (`config.json` / `plugins`).
///
/// Disabled by default; enabled only when compiled with the `electron-migration` feature.
pub fn uninstall_previous_electron_in_background() {
    #[cfg(all(target_os = "windows", feature = "electron-migration"))]
    {
        std::thread::Builder::new()
            .name("electron-migration".to_string())
            .spawn(|| {
                if let Err(err) = run_windows_electron_cleanup() {
                    log_backend(
                        "WARN",
                        "electron_migration",
                        &format!("Background Electron cleanup skipped or failed: {err}"),
                    );
                }
            })
            .ok();
    }
}

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
fn run_windows_electron_cleanup() -> anyhow::Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    // Query both HKCU and HKLM (64-bit & 32-bit views) for Electron uninstall strings.
    // We only uninstall entries whose UninstallString points to an Electron NSIS uninstaller
    // (Uninstall YoRHa Continuum.exe / Uninstall.exe) and NOT our new user-wide GPUI install.
    let current_exe = std::env::current_exe().ok();
    let current_dir = current_exe
        .as_ref()
        .and_then(|p| p.parent())
        .map(|p| p.to_string_lossy().to_lowercase());

    let channel = current_channel();
    let keys = uninstall_keys_for_channel(&channel);
    if keys.is_empty() {
        return Ok(());
    }

    for key in keys {
        for root in ["HKCU", "HKLM"] {
            let reg_path = format!(
                "{root}\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{key}"
            );
            let output = Command::new("reg")
                .args(["query", &reg_path, "/v", "UninstallString"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();

            let Ok(out) = output else { continue };
            if !out.status.success() {
                continue;
            }
            let stdout = String::from_utf8_lossy(&out.stdout);
            let Some(uninstall_cmd) = parse_reg_sz_value(&stdout, "UninstallString") else {
                continue;
            };

            let uninstaller_exe = extract_exe_path(&uninstall_cmd);
            if uninstaller_exe.is_empty() || !std::path::Path::new(&uninstaller_exe).exists() {
                continue;
            }

            // Never uninstall ourselves
            if let Some(cur) = &current_dir {
                if uninstaller_exe.to_lowercase().starts_with(cur) {
                    continue;
                }
            }

            log_backend(
                "INFO",
                "electron_migration",
                &format!(
                    "Found previous Electron installation ({reg_path}), uninstalling silently in background: {uninstaller_exe}"
                ),
            );

            // NSIS silent uninstall flag: /S (preserves AppData because deleteAppDataOnUninstall=false)
            let status = Command::new(&uninstaller_exe)
                .arg("/S")
                .creation_flags(CREATE_NO_WINDOW)
                .status();

            match status {
                Ok(s) if s.success() => {
                    log_backend(
                        "INFO",
                        "electron_migration",
                        &format!("Successfully uninstalled legacy Electron app ({key})"),
                    );
                }
                Ok(s) => {
                    log_backend(
                        "WARN",
                        "electron_migration",
                        &format!(
                            "Legacy Electron uninstaller ({key}) exited with status {s} (may require elevation if per-machine)"
                        ),
                    );
                }
                Err(e) => {
                    log_backend(
                        "WARN",
                        "electron_migration",
                        &format!("Failed to launch legacy Electron uninstaller ({key}): {e}"),
                    );
                }
            }
        }
    }

    Ok(())
}

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
fn parse_reg_sz_value(stdout: &str, value_name: &str) -> Option<String> {
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(value_name) {
            // Format: UninstallString    REG_SZ    "C:\...\Uninstall.exe"
            let parts: Vec<&str> = trimmed.splitn(3, "REG_").collect();
            if parts.len() >= 2 {
                let after_type = parts[1]
                    .split_once(char::is_whitespace)
                    .map(|(_, rest)| rest.trim())
                    .unwrap_or("");
                if !after_type.is_empty() {
                    return Some(after_type.to_string());
                }
            }
        }
    }
    None
}

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
fn extract_exe_path(cmd: &str) -> String {
    let trimmed = cmd.trim();
    if let Some(rest) = trimmed.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return rest[..end].to_string();
        }
    }
    trimmed
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_string()
}
