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
