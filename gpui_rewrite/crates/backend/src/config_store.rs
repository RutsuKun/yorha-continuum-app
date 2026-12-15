use crate::logging::log_backend;
use crate::platform::{app_data_dir, app_data_root};
#[cfg(not(target_os = "windows"))]
use crate::platform::home_dir;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};
use yorha_shared::{current_release_profile, AppConfig};

pub const CONFIG_FILE_NAME: &str = "config.json";
pub const LEGACY_APP_FOLDER: &str = "nao-app";
pub const LEGACY_CONFIG_FILE_NAME: &str = "nier-automata-config.json";
pub const LEGACY_MODS_FOLDER: &str = "mods";
pub const PLUGINS_FOLDER: &str = "plugins";
pub const DOWNLOADS_FOLDER: &str = "downloads";
pub const CACHE_FOLDER: &str = "cache";

pub fn config_path() -> PathBuf {
    app_data_dir().join(CONFIG_FILE_NAME)
}

pub fn plugins_dir() -> PathBuf {
    app_data_dir().join(PLUGINS_FOLDER)
}

pub fn downloads_dir() -> PathBuf {
    app_data_dir().join(DOWNLOADS_FOLDER)
}

pub fn cache_dir() -> PathBuf {
    app_data_dir().join(CACHE_FOLDER)
}

pub fn auth_storage_path() -> PathBuf {
    app_data_dir().join("auth-session.json")
}

/// Ensures app data directories exist and migrates legacy Electron/NAO configs if present.
/// Returns `true` if a legacy migration occurred.
pub fn ensure_initialized_and_migrate() -> Result<bool> {
    let data_dir = app_data_dir();
    fs::create_dir_all(&data_dir)?;

    let mut migrated = false;
    let profile = current_release_profile();

    // 1. Non-Windows legacy path: ~/yorha-continuum-app
    #[cfg(not(target_os = "windows"))]
    {
        let legacy_home_dir = home_dir().join(&profile.app_data_directory);
        if legacy_home_dir != data_dir && legacy_home_dir.exists() {
            if migrate_legacy_dir(
                &legacy_home_dir,
                CONFIG_FILE_NAME,
                PLUGINS_FOLDER,
                &data_dir,
            ) {
                migrated = true;
            }
        }
    }

    // 2. All-OS legacy path: <appDataRoot>/nao-app
    let legacy_nao_dir = app_data_root().join(LEGACY_APP_FOLDER);
    if legacy_nao_dir != data_dir && legacy_nao_dir.exists() {
        if migrate_legacy_dir(
            &legacy_nao_dir,
            LEGACY_CONFIG_FILE_NAME,
            LEGACY_MODS_FOLDER,
            &data_dir,
        ) {
            migrated = true;
        }
    }

    fs::create_dir_all(plugins_dir())?;
    fs::create_dir_all(downloads_dir())?;
    fs::create_dir_all(cache_dir())?;
    let _ = &profile;
    Ok(migrated)
}

fn migrate_legacy_dir(
    legacy_dir: &Path,
    legacy_config_name: &str,
    legacy_mods_name: &str,
    target_dir: &Path,
) -> bool {
    let mut moved_any = false;
    let mut all_moved = true;

    let old_cfg = legacy_dir.join(legacy_config_name);
    let new_cfg = target_dir.join(CONFIG_FILE_NAME);
    if old_cfg.exists() {
        if !new_cfg.exists() {
            if fs::rename(&old_cfg, &new_cfg).is_ok() {
                moved_any = true;
            } else {
                all_moved = false;
            }
        } else {
            all_moved = false;
        }
    }

    let old_mods = legacy_dir.join(legacy_mods_name);
    let new_mods = target_dir.join(PLUGINS_FOLDER);
    if old_mods.exists() {
        if !new_mods.exists() {
            if fs::rename(&old_mods, &new_mods).is_ok() {
                moved_any = true;
            } else {
                all_moved = false;
            }
        } else {
            all_moved = false;
        }
    }

    if moved_any && all_moved {
        let _ = fs::remove_dir_all(legacy_dir);
    }

    if moved_any {
        log_backend(
            "INFO",
            "config_store",
            &format!("Migrated legacy app data from {}", legacy_dir.display()),
        );
    }

    moved_any
}

pub fn load_config() -> Result<Option<AppConfig>> {
    let path = config_path();
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path)?;
    let mut cfg: AppConfig = serde_json::from_str(&text)?;
    let profile = current_release_profile();
    cfg.normalize(profile.is_nexus_build());
    Ok(Some(cfg))
}

pub fn save_config(config: &AppConfig) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut normalized = config.clone();
    let profile = current_release_profile();
    normalized.normalize(profile.is_nexus_build());
    let json = serde_json::to_string_pretty(&normalized)?;
    fs::write(path, json)?;
    Ok(())
}
