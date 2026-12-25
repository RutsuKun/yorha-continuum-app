//! Detects and uninstalls legacy Electron installations at runtime when migrating
//! users to the user-wide GPUI Rust application.

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
use crate::logging::log_backend;
#[cfg(all(target_os = "windows", feature = "electron-migration"))]
use yc_shared::current_channel;

/// Metadata about a detected legacy Electron installation on Windows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyElectronInstallation {
    /// Registry subkey name (e.g. GUID or `"NieR Automata Online"`).
    pub registry_key: String,
    /// Full registry path (e.g. `"HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\..."`).
    pub registry_path: String,
    /// Optional registry view flag (`"/reg:64"` or `"/reg:32"`).
    pub reg_view_flag: Option<String>,
    /// Human-readable display name from registry (with fallback).
    pub display_name: String,
    /// Installed version string from registry, if present.
    pub display_version: Option<String>,
    /// Install directory from registry or parent folder of the uninstaller.
    pub install_location: Option<String>,
    /// Full path to the legacy uninstaller executable.
    pub uninstaller_path: String,
    /// `true` if registered under `HKLM` (per-machine, typically requires UAC elevation).
    pub is_per_machine: bool,
}

/// Result of attempting to uninstall one or more legacy Electron installations.
#[derive(Debug, Clone)]
pub struct LegacyElectronUninstallResult {
    pub removed_count: usize,
    pub remaining: Vec<LegacyElectronInstallation>,
    pub errors: Vec<String>,
}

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

/// Detects any installed legacy Electron versions on Windows (HKCU & HKLM 64-bit/32-bit).
///
/// Returns an empty list on non-Windows platforms or when compiled without the
/// `electron-migration` feature.
pub fn detect_legacy_electron_installations() -> Vec<LegacyElectronInstallation> {
    #[cfg(all(target_os = "windows", feature = "electron-migration"))]
    {
        detect_windows_legacy_installations()
    }
    #[cfg(not(all(target_os = "windows", feature = "electron-migration")))]
    {
        Vec::new()
    }
}

/// Uninstalls the provided legacy Electron installations silently (`/S`), elevating
/// via UAC when necessary (per-machine `HKLM` installs), while preserving user AppData.
///
/// Re-scans after uninstallation and returns the count of removed entries, any
/// remaining installations, and any errors encountered.
pub fn uninstall_legacy_electron_installations(
    installations: &[LegacyElectronInstallation],
) -> LegacyElectronUninstallResult {
    #[cfg(all(target_os = "windows", feature = "electron-migration"))]
    {
        run_windows_legacy_uninstall(installations)
    }
    #[cfg(not(all(target_os = "windows", feature = "electron-migration")))]
    {
        let _ = installations;
        LegacyElectronUninstallResult {
            removed_count: 0,
            remaining: Vec::new(),
            errors: Vec::new(),
        }
    }
}

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
fn detect_windows_legacy_installations() -> Vec<LegacyElectronInstallation> {
    use std::collections::HashSet;
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Command;

    let current_exe = std::env::current_exe().ok();
    let current_dir = current_exe
        .as_ref()
        .and_then(|p| p.parent())
        .map(|p| p.to_string_lossy().to_lowercase());

    let channel = current_channel();
    let keys = uninstall_keys_for_channel(&channel);
    if keys.is_empty() {
        return Vec::new();
    }

    let queries: &[(&str, Option<&str>)] = &[
        ("HKCU", None),
        ("HKLM", Some("/reg:64")),
        ("HKLM", Some("/reg:32")),
    ];

    let mut found = Vec::new();
    let mut seen_paths: HashSet<String> = HashSet::new();

    for key in keys {
        for &(root, view_flag) in queries {
            let reg_path = format!(
                "{root}\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{key}"
            );

            let mut cmd = Command::new("reg");
            cmd.args(["query", &reg_path]);
            if let Some(flag) = view_flag {
                cmd.arg(flag);
            }
            let output = cmd.creation_flags(CREATE_NO_WINDOW).output();

            let Ok(out) = output else { continue };
            if !out.status.success() {
                continue;
            }

            let stdout = String::from_utf8_lossy(&out.stdout);
            let Some(uninstall_cmd) = parse_reg_sz_value(&stdout, "UninstallString") else {
                continue;
            };

            let uninstaller_exe = extract_exe_path(&uninstall_cmd);
            if uninstaller_exe.is_empty() || !Path::new(&uninstaller_exe).exists() {
                continue;
            }

            // Never uninstall ourselves
            let normalized = uninstaller_exe.to_lowercase();
            if let Some(cur) = &current_dir {
                if normalized.starts_with(cur) {
                    continue;
                }
            }

            if !seen_paths.insert(normalized) {
                continue;
            }

            let display_name = parse_reg_sz_value(&stdout, "DisplayName")
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| fallback_display_name(key));
            let display_version = parse_reg_sz_value(&stdout, "DisplayVersion")
                .filter(|s| !s.trim().is_empty());
            let install_location = parse_reg_sz_value(&stdout, "InstallLocation")
                .filter(|s| !s.trim().is_empty())
                .or_else(|| {
                    Path::new(&uninstaller_exe)
                        .parent()
                        .map(|p| p.to_string_lossy().to_string())
                });

            found.push(LegacyElectronInstallation {
                registry_key: (*key).to_string(),
                registry_path: reg_path,
                reg_view_flag: view_flag.map(str::to_string),
                display_name,
                display_version,
                install_location,
                uninstaller_path: uninstaller_exe,
                is_per_machine: root == "HKLM",
            });
        }
    }

    if !found.is_empty() {
        log_backend(
            "INFO",
            "electron_migration",
            &format!(
                "Detected {} legacy Electron installation(s) for channel '{channel}'",
                found.len()
            ),
        );
    }

    found
}

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
fn run_windows_legacy_uninstall(
    installations: &[LegacyElectronInstallation],
) -> LegacyElectronUninstallResult {
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Command;
    use std::time::Duration;

    const ERROR_ELEVATION_REQUIRED: i32 = 740;

    let initial_count = installations.len();
    let mut errors = Vec::new();

    for inst in installations {
        if !Path::new(&inst.uninstaller_path).exists() {
            continue;
        }

        log_backend(
            "INFO",
            "electron_migration",
            &format!(
                "Uninstalling legacy Electron app '{}' ({}): {}",
                inst.display_name, inst.registry_path, inst.uninstaller_path
            ),
        );

        let status_res = if inst.is_per_machine {
            run_elevated_uninstaller(&inst.uninstaller_path)
        } else {
            match Command::new(&inst.uninstaller_path)
                .arg("/S")
                .creation_flags(CREATE_NO_WINDOW)
                .status()
            {
                Err(e) if e.raw_os_error() == Some(ERROR_ELEVATION_REQUIRED) => {
                    run_elevated_uninstaller(&inst.uninstaller_path)
                }
                other => other,
            }
        };

        match status_res {
            Ok(s) if s.success() => {
                // NSIS uninstallers copy themselves to %TEMP% and exit the parent process
                // immediately while the temp copy finishes deleting files & registry keys.
                // Poll briefly so our re-scan reflects the completed uninstall.
                for _ in 0..40 {
                    if !Path::new(&inst.uninstaller_path).exists()
                        || !registry_uninstall_key_exists(
                            &inst.registry_path,
                            inst.reg_view_flag.as_deref(),
                        )
                    {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                }

                log_backend(
                    "INFO",
                    "electron_migration",
                    &format!("Finished uninstalling legacy Electron app '{}'", inst.display_name),
                );
            }
            Ok(s) => {
                let msg = format!(
                    "{}: uninstaller exited with status {s}",
                    inst.display_name
                );
                log_backend("WARN", "electron_migration", &msg);
                errors.push(msg);
            }
            Err(e) => {
                let msg = format!("{}: failed to launch uninstaller ({e})", inst.display_name);
                log_backend("WARN", "electron_migration", &msg);
                errors.push(msg);
            }
        }
    }

    let remaining = detect_windows_legacy_installations();
    let removed_count = initial_count.saturating_sub(remaining.len());

    LegacyElectronUninstallResult {
        removed_count,
        remaining,
        errors,
    }
}

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
fn run_elevated_uninstaller(exe_path: &str) -> std::io::Result<std::process::ExitStatus> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let escaped = exe_path.replace('\'', "''");
    let ps_script = format!(
        "$p = Start-Process -FilePath '{escaped}' -ArgumentList '/S' -Verb RunAs -PassThru -Wait; if ($null -eq $p) {{ exit 1 }} else {{ exit $p.ExitCode }}"
    );

    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &ps_script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
}

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
fn registry_uninstall_key_exists(reg_path: &str, view_flag: Option<&str>) -> bool {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let mut cmd = Command::new("reg");
    cmd.args(["query", reg_path, "/v", "UninstallString"]);
    if let Some(flag) = view_flag {
        cmd.arg(flag);
    }
    cmd.creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
fn fallback_display_name(key: &str) -> String {
    match key {
        "NieR Automata Online" => "NieR Automata Online".to_string(),
        "c7acf8ae-b536-589b-8c27-ce6b6284adec" => "YoRHa Continuum Beta".to_string(),
        _ => "YoRHa Continuum".to_string(),
    }
}

#[cfg(all(target_os = "windows", feature = "electron-migration"))]
fn parse_reg_sz_value(stdout: &str, value_name: &str) -> Option<String> {
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(value_name) {
            // Ensure exact value-name match followed by whitespace
            let after_name = &trimmed[value_name.len()..];
            if !after_name.starts_with(char::is_whitespace) {
                continue;
            }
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
