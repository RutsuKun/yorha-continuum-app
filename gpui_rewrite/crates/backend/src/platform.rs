use std::path::PathBuf;
use sysinfo::System;
use yorha_shared::{
    current_platform_slug, current_release_profile, EnvironmentInfo, EnvironmentVersions,
    LinuxPackageType, OsType,
};

pub fn get_os_type() -> OsType {
    OsType::current()
}

pub fn app_data_root() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        dirs::config_dir()
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."))
    }
    #[cfg(target_os = "macos")]
    {
        dirs::home_dir()
            .map(|h| h.join("Library").join("Application Support"))
            .unwrap_or_else(|| PathBuf::from("."))
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        dirs::data_dir()
            .or_else(|| dirs::home_dir().map(|h| h.join(".local").join("share")))
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

pub fn app_data_dir() -> PathBuf {
    let profile = current_release_profile();
    app_data_root().join(&profile.app_data_directory)
}

pub fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

pub fn is_packaged() -> bool {
    if std::env::var("YORHA_DEV_MODE").ok().as_deref() == Some("1") {
        return false;
    }
    !cfg!(debug_assertions)
}

pub fn get_linux_package_type() -> LinuxPackageType {
    if !cfg!(target_os = "linux") {
        return LinuxPackageType::Native;
    }
    if std::env::var_os("APPIMAGE").is_some() || std::env::var_os("APPDIR").is_some() {
        return LinuxPackageType::AppImage;
    }
    if std::env::var_os("FLATPAK_ID").is_some()
        || std::path::Path::new("/.flatpak-info").exists()
    {
        return LinuxPackageType::Flatpak;
    }
    if std::env::var_os("SNAP").is_some() || std::env::var_os("SNAP_NAME").is_some() {
        return LinuxPackageType::Snap;
    }
    LinuxPackageType::Native
}

pub fn get_environment_info() -> EnvironmentInfo {
    let profile = current_release_profile();
    let mut sys = System::new_all();
    sys.refresh_memory();
    sys.refresh_cpu_all();

    let cpu_model = sys.cpus().first().map(|c| c.brand().trim().to_string());
    let endianness = if cfg!(target_endian = "little") {
        "LE".to_string()
    } else {
        "BE".to_string()
    };

    EnvironmentInfo {
        app_name: profile.product_name.clone(),
        app_version: profile.effective_version(),
        arch: std::env::consts::ARCH.to_string(),
        cpu_count: sys.cpus().len().max(1),
        cpu_model,
        endianness,
        free_memory_bytes: sys.available_memory(),
        total_memory_bytes: sys.total_memory(),
        is_packaged: is_packaged(),
        os_name: System::name().unwrap_or_else(|| std::env::consts::OS.to_string()),
        os_release: System::kernel_version().unwrap_or_default(),
        os_type: OsType::current(),
        os_version: System::os_version().unwrap_or_default(),
        platform: current_platform_slug().to_string(),
        versions: EnvironmentVersions {
            rust: Some(env!("CARGO_PKG_VERSION").to_string()),
            gpui: Some("0.2.2".to_string()),
        },
    }
}

/// Keeps the HKCU Windows Uninstall registry entry (`DisplayVersion`, `EstimatedSize`,
/// `HelpLink`, `URLInfoAbout`) up to date after silent in-place `gpui-updater` updates.
/// Only updates an existing entry whose `InstallLocation` matches the running executable.
pub fn sync_windows_uninstall_registry_in_background() {
    #[cfg(target_os = "windows")]
    {
        if !is_packaged() {
            return;
        }
        std::thread::Builder::new()
            .name("win-reg-sync".to_string())
            .spawn(|| {
                sync_windows_uninstall_registry();
            })
            .ok();
    }
}

#[cfg(target_os = "windows")]
fn sync_windows_uninstall_registry() {
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    const HELP_URL: &str = "https://discord.com/invite/ybrNMCRT5G";

    let Ok(exe_path) = std::env::current_exe() else {
        return;
    };
    let Some(exe_dir) = exe_path.parent() else {
        return;
    };

    let profile = current_release_profile();
    let reg_key = format!(
        "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{}.gpui",
        profile.app_id
    );

    let Ok(out) = Command::new("reg")
        .args(["query", &reg_key, "/v", "InstallLocation"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return;
    };
    if !out.status.success() {
        return;
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let Some(install_loc) = parse_reg_sz(&stdout, "InstallLocation") else {
        return;
    };

    let norm_install = install_loc.trim().trim_end_matches(['\\', '/']).to_lowercase();
    let norm_exe_dir = exe_dir
        .to_string_lossy()
        .trim()
        .trim_end_matches(['\\', '/'])
        .to_lowercase();
    if norm_install.is_empty() || norm_install != norm_exe_dir {
        return;
    }

    let version = profile.effective_version();
    let size_bytes = dir_size_excluding_old_exe(Path::new(&install_loc));
    let size_kb = ((size_bytes + 1023) / 1024).max(1) as u32;

    let _ = Command::new("reg")
        .args(["add", &reg_key, "/v", "DisplayVersion", "/t", "REG_SZ", "/d", &version, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let size_str = size_kb.to_string();
    let _ = Command::new("reg")
        .args(["add", &reg_key, "/v", "EstimatedSize", "/t", "REG_DWORD", "/d", &size_str, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let _ = Command::new("reg")
        .args(["add", &reg_key, "/v", "HelpLink", "/t", "REG_SZ", "/d", HELP_URL, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let _ = Command::new("reg")
        .args(["add", &reg_key, "/v", "URLInfoAbout", "/t", "REG_SZ", "/d", HELP_URL, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
}

#[cfg(target_os = "windows")]
fn parse_reg_sz(stdout: &str, value_name: &str) -> Option<String> {
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(value_name) {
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

#[cfg(target_os = "windows")]
fn dir_size_excluding_old_exe(dir: &std::path::Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            total = total.saturating_add(dir_size_excluding_old_exe(&path));
        } else if path.is_file() {
            let is_old_exe = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.to_ascii_lowercase().ends_with(".old.exe"));
            if !is_old_exe {
                total = total.saturating_add(entry.metadata().map(|m| m.len()).unwrap_or(0));
            }
        }
    }
    total
}
