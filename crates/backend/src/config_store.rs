use crate::logging::log_backend;
use crate::platform::{app_data_dir, app_data_root};
#[cfg(not(target_os = "windows"))]
use crate::platform::home_dir;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use yc_shared::{current_release_profile, AppConfig};

static CONFIG_SAVE_LOCK: Mutex<()> = Mutex::new(());
static SCREEN_STATE_SAVE_LOCK: Mutex<()> = Mutex::new(());
static PENDING_CONFIG_SAVES: AtomicUsize = AtomicUsize::new(0);

struct PendingSaveGuard;

impl PendingSaveGuard {
    fn new() -> Self {
        PENDING_CONFIG_SAVES.fetch_add(1, Ordering::SeqCst);
        Self
    }
}

impl Drop for PendingSaveGuard {
    fn drop(&mut self) {
        PENDING_CONFIG_SAVES.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Returns `true` if a `config.json` write is currently in progress or queued.
pub fn has_pending_config_save() -> bool {
    PENDING_CONFIG_SAVES.load(Ordering::SeqCst) > 0
}

/// Blocks until all in-flight `save_config` calls have finished writing to disk.
pub fn wait_for_pending_config_saves() {
    let _guard = CONFIG_SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
}

pub const CONFIG_FILE_NAME: &str = "config.json";
pub const SCREEN_STATE_FILE_NAME: &str = "screen-state.json";
pub const LEGACY_APP_FOLDER: &str = "nao-app";
pub const LEGACY_CONFIG_FILE_NAME: &str = "nier-automata-config.json";
pub const LEGACY_MODS_FOLDER: &str = "mods";
pub const PLUGINS_FOLDER: &str = "plugins";
pub const DOWNLOADS_FOLDER: &str = "downloads";
pub const CACHE_FOLDER: &str = "cache";
pub const MANIFESTS_CACHE_FILE_NAME: &str = "manifests.json";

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

pub fn manifests_cache_path() -> PathBuf {
    cache_dir().join(MANIFESTS_CACHE_FILE_NAME)
}

pub fn auth_storage_path() -> PathBuf {
    app_data_dir().join("auth-session.json")
}

pub fn screen_state_path() -> PathBuf {
    app_data_dir().join(SCREEN_STATE_FILE_NAME)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenState {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_uuid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_bounds: Option<DisplayBounds>,
}

/// Checks whether first-time pre-configuration or legacy migration is needed before startup.
/// Returns `None` on normal subsequent launches when directories and `config.json` already exist.
pub fn pending_initialization_message() -> Option<&'static str> {
    let data_dir = app_data_dir();
    let profile = current_release_profile();

    #[cfg(not(target_os = "windows"))]
    {
        let legacy_home_dir = home_dir().join(&profile.app_data_directory);
        if legacy_home_dir != data_dir && legacy_home_dir.exists() {
            return Some("Migration in progress");
        }
    }

    if !profile.is_nexus_build() {
        let legacy_nao_dir = app_data_root().join(LEGACY_APP_FOLDER);
        if legacy_nao_dir != data_dir && legacy_nao_dir.exists() {
            return Some("Migration in progress");
        }
    }

    if !data_dir.exists() || !plugins_dir().exists() || !config_path().exists() {
        return Some("Pre-configuration in progress");
    }

    None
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

    // 2. All-OS legacy path: <appDataRoot>/nao-app (not used in standalone Nexus builds)
    if !profile.is_nexus_build() {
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
    let _pending = PendingSaveGuard::new();
    let _lock = CONFIG_SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut normalized = config.clone();
    let profile = current_release_profile();
    normalized.normalize(profile.is_nexus_build());
    let json = serde_json::to_string_pretty(&normalized)?;

    let tmp_path = path.with_extension("json.tmp");
    {
        let mut file = fs::File::create(&tmp_path)?;
        file.write_all(json.as_bytes())?;
        let _ = file.sync_all();
    }
    if fs::rename(&tmp_path, &path).is_err() {
        // Fallback if target is transiently locked on Windows
        let _ = fs::remove_file(&tmp_path);
        fs::write(&path, &json)?;
    }
    Ok(())
}

pub fn load_screen_state() -> Option<ScreenState> {
    let path = screen_state_path();
    let text = fs::read_to_string(&path).ok()?;
    serde_json::from_str::<ScreenState>(&text).ok()
}

pub fn save_screen_state(state: &ScreenState) -> Result<()> {
    let _lock = SCREEN_STATE_SAVE_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    let path = screen_state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(state)?;

    let tmp_path = path.with_extension("json.tmp");
    {
        let mut file = fs::File::create(&tmp_path)?;
        file.write_all(json.as_bytes())?;
        let _ = file.sync_all();
    }
    if fs::rename(&tmp_path, &path).is_err() {
        let _ = fs::remove_file(&tmp_path);
        fs::write(&path, &json)?;
    }
    Ok(())
}
