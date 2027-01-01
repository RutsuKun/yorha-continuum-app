#[cfg(not(target_os = "windows"))]
use crate::config_store::{
    CACHE_FOLDER, CONFIG_FILE_NAME, DOWNLOADS_FOLDER, PLUGINS_FOLDER, SCREEN_STATE_FILE_NAME,
};
#[cfg(not(target_os = "windows"))]
use crate::game::runtime::{
    classify_wine_runtime, detect_wine_app_data_path, resolve_wine_prefix, to_wine_path,
};
#[cfg(not(target_os = "windows"))]
use crate::game::steam::{
    discover_native_steam_roots, discover_steam_roots, NIER_AUTOMATA_APP_ID,
};
use crate::logging::log_backend;
use anyhow::{anyhow, Result};
#[cfg(not(target_os = "windows"))]
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use yc_shared::redact_launcher_args;
#[cfg(not(target_os = "windows"))]
use yc_shared::WineRuntimeSource;

pub fn run_game(
    launcher_exe_path: &str,
    game_exe_path: &str,
    wine_path: Option<&str>,
    extra_launcher_args: &[String],
) -> Result<std::process::Child> {
    run_game_with_hooks(
        launcher_exe_path,
        game_exe_path,
        wine_path,
        extra_launcher_args,
        || {},
    )
}

pub fn run_game_with_hooks<F>(
    launcher_exe_path: &str,
    game_exe_path: &str,
    wine_path: Option<&str>,
    extra_launcher_args: &[String],
    on_steam_starting: F,
) -> Result<std::process::Child>
where
    F: FnOnce(),
{
    let launcher_path = Path::new(launcher_exe_path);
    let game_path = Path::new(game_exe_path);
    let launcher_dir = launcher_path
        .parent()
        .ok_or_else(|| anyhow!("Invalid launcher path"))?;
    let game_dir = game_path
        .parent()
        .ok_or_else(|| anyhow!("Invalid game path"))?;

    let redacted = redact_launcher_args(extra_launcher_args);
    log_backend(
        "INFO",
        "run_game",
        &format!(
            "Launching game: launcher={}, game={}, args={:?}",
            launcher_path.display(),
            game_path.display(),
            redacted
        ),
    );

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        const DETACHED_PROCESS: u32 = 0x00000008;

        let _ = (wine_path, on_steam_starting);
        let mut cmd = Command::new(launcher_path);
        cmd.arg("run")
            .arg("--nier-path")
            .arg(game_dir)
            .arg("--show-splash")
            .args(extra_launcher_args)
            .current_dir(launcher_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
        let child = cmd.spawn()?;
        return Ok(child);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let wp = wine_path.ok_or_else(|| anyhow!("Wine runtime path is required on this OS"))?;
        let runtime = classify_wine_runtime(wp);

        // Expose launcher appData inside Wine prefix Roaming folder before launch
        // (symlink when possible; minimal required-files copy for sandboxed runtimes).
        if let Some(wine_app_data) = detect_wine_app_data_path(Some(game_exe_path), Some(wp)) {
            let target = Path::new(&wine_app_data);
            if target != launcher_dir {
                if let Err(err) = sync_wine_app_data(launcher_dir, target, launcher_path, wp) {
                    log_backend(
                        "WARN",
                        "run_game",
                        &format!(
                            "Failed to prepare Wine appData ({} -> {}): {err}",
                            launcher_dir.display(),
                            target.display()
                        ),
                    );
                }
            }
        }

        let wine_game_dir = to_wine_path(game_dir);
        let mut cmd = Command::new(wp);
        cmd.env(
            "WINEDEBUG",
            std::env::var("WINEDEBUG").unwrap_or_else(|_| "-all".to_string()),
        );

        match runtime.source {
            WineRuntimeSource::Proton => {
                let _ = on_steam_starting;
                let compat_data = game_exe_path
                    .find("steamapps")
                    .map(|idx| {
                        format!(
                            "{}steamapps/compatdata/{NIER_AUTOMATA_APP_ID}",
                            &game_exe_path[..idx]
                        )
                    })
                    .unwrap_or_default();
                if let Some(steam_root) = discover_steam_roots().first() {
                    cmd.env("STEAM_COMPAT_CLIENT_INSTALL_PATH", steam_root);
                }
                if !compat_data.is_empty() {
                    cmd.env("STEAM_COMPAT_DATA_PATH", compat_data);
                }
                cmd.env("SteamAppId", NIER_AUTOMATA_APP_ID);
                cmd.env("SteamGameId", NIER_AUTOMATA_APP_ID);
                cmd.arg("run")
                    .arg(launcher_path)
                    .arg("run")
                    .arg("--nier-path")
                    .arg(&wine_game_dir)
                    .arg("--show-splash")
                    .args(extra_launcher_args)
                    .current_dir(launcher_dir);
            }
            WineRuntimeSource::NotProton => {
                #[cfg(target_os = "macos")]
                crate::game::steam::ensure_macos_steam_running(on_steam_starting)?;
                #[cfg(not(target_os = "macos"))]
                let _ = on_steam_starting;

                let compat_data = game_exe_path
                    .find("steamapps")
                    .map(|idx| {
                        format!(
                            "{}steamapps/compatdata/{NIER_AUTOMATA_APP_ID}",
                            &game_exe_path[..idx]
                        )
                    })
                    .unwrap_or_default();
                if let Some(steam_root) = discover_native_steam_roots()
                    .into_iter()
                    .next()
                    .or_else(|| discover_steam_roots().into_iter().next())
                {
                    let mac_bundle = steam_root.join("Steam.AppBundle/Steam/Contents/MacOS");
                    if mac_bundle.exists() {
                        cmd.env("STEAM_COMPAT_CLIENT_INSTALL_PATH", mac_bundle);
                    } else {
                        cmd.env("STEAM_COMPAT_CLIENT_INSTALL_PATH", steam_root);
                    }
                }
                if !compat_data.is_empty() {
                    cmd.env("STEAM_COMPAT_DATA_PATH", compat_data);
                }
                cmd.env("STEAM_COMPAT_INSTALL_PATH", game_dir);
                cmd.env("STEAM_COMPAT_APP_ID", NIER_AUTOMATA_APP_ID);
                cmd.env("SteamAppId", NIER_AUTOMATA_APP_ID);
                cmd.env("SteamGameId", NIER_AUTOMATA_APP_ID);
                cmd.arg("waitforexitandrun")
                    .arg(launcher_path)
                    .arg("run")
                    .arg("--nier-path")
                    .arg(&wine_game_dir)
                    .arg("--show-splash")
                    .args(extra_launcher_args)
                    .current_dir(launcher_dir);
            }
            WineRuntimeSource::Crossover => {
                let _ = on_steam_starting;
                if let Some(prefix) = resolve_wine_prefix(Some(game_exe_path), Some(wp)) {
                    let bottle_name = prefix
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Steam")
                        .to_string();
                    cmd.env("CX_BOTTLE", &bottle_name);
                    cmd.env("WINEPREFIX", &prefix);
                    cmd.arg("--bottle")
                        .arg(&bottle_name)
                        .arg("--workdir")
                        .arg(launcher_dir)
                        .arg(launcher_path)
                        .arg("--nier-path")
                        .arg(&wine_game_dir)
                        .arg("--show-splash")
                        .args(extra_launcher_args)
                        .current_dir(launcher_dir);
                }
            }
            _ => {
                let _ = on_steam_starting;
                if let Some(prefix) = resolve_wine_prefix(Some(game_exe_path), Some(wp)) {
                    cmd.env("WINEPREFIX", prefix);
                }
                cmd.arg(launcher_path)
                    .arg("run")
                    .arg("--nier-path")
                    .arg(&wine_game_dir)
                    .arg("--show-splash")
                    .args(extra_launcher_args)
                    .current_dir(launcher_dir);
            }
        }

        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child = cmd.spawn()?;
        Ok(child)
    }
}

#[cfg(not(target_os = "windows"))]
fn is_sandboxed_wine_environment(wine_path: &str, target_dir: &Path) -> bool {
    let target_str = target_dir.to_string_lossy();
    let check = |s: &str| {
        s.contains("/.var/app/")
            || s.contains("/flatpak/")
            || s.contains("/snap/")
            || s.starts_with("/app/")
    };
    check(wine_path) || check(&target_str)
}

#[cfg(not(target_os = "windows"))]
fn sync_wine_app_data(
    src: &Path,
    dst: &Path,
    launcher_path: &Path,
    wine_path: &str,
) -> Result<()> {
    if src == dst {
        return Ok(());
    }
    if let (Ok(c_src), Ok(c_dst)) = (fs::canonicalize(src), fs::canonicalize(dst)) {
        if c_src == c_dst {
            if !is_sandboxed_wine_environment(wine_path, dst) {
                return Ok(());
            }
        }
    }

    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }

    if !is_sandboxed_wine_environment(wine_path, dst) {
        if let Ok(meta) = fs::symlink_metadata(dst) {
            if meta.file_type().is_symlink() {
                if fs::read_link(dst).ok().as_deref() == Some(src) {
                    return Ok(());
                }
                let _ = fs::remove_file(dst);
            } else if meta.is_dir() {
                let _ = fs::remove_dir_all(dst);
            } else {
                let _ = fs::remove_file(dst);
            }
        }

        match std::os::unix::fs::symlink(src, dst) {
            Ok(()) => {
                log_backend(
                    "INFO",
                    "run_game",
                    &format!("Linked Wine appData: {} -> {}", dst.display(), src.display()),
                );
                return Ok(());
            }
            Err(err) => {
                log_backend(
                    "WARN",
                    "run_game",
                    &format!(
                        "Symlink for Wine appData failed ({} -> {}): {err}; falling back to minimal copy",
                        dst.display(),
                        src.display()
                    ),
                );
            }
        }
    }

    sync_required_runtime_files(src, dst, launcher_path)
}

/// Copies only the runtime files needed by the Windows launcher and mods
/// (the launcher executable, any sibling `.dll` files, and `plugins/`),
/// excluding native app state, logs, caches, downloads, and auth tokens.
#[cfg(not(target_os = "windows"))]
fn sync_required_runtime_files(src: &Path, dst: &Path, launcher_path: &Path) -> Result<()> {
    if let Ok(meta) = fs::symlink_metadata(dst) {
        if meta.file_type().is_symlink() || !meta.is_dir() {
            fs::remove_file(dst)?;
        }
    }
    fs::create_dir_all(dst)?;

    // Clean up native-only app files/dirs that may remain from older full-directory copies
    const APP_ONLY_FILES: &[&str] = &[
        CONFIG_FILE_NAME,
        SCREEN_STATE_FILE_NAME,
        "auth-session.json",
        ".instance-port",
    ];
    const APP_ONLY_DIRS: &[&str] = &["logs", CACHE_FOLDER, DOWNLOADS_FOLDER];

    for name in APP_ONLY_FILES {
        let p = dst.join(name);
        if p.exists() {
            let _ = fs::remove_file(p);
        }
    }
    for name in APP_ONLY_DIRS {
        let p = dst.join(name);
        if p.is_dir() {
            let _ = fs::remove_dir_all(p);
        }
    }

    // 1. Copy the active launcher executable
    if launcher_path.is_file() {
        if let Some(file_name) = launcher_path.file_name() {
            copy_file_if_changed(launcher_path, &dst.join(file_name))?;
        }
    }

    // 2. Copy any companion .dll files directly in launcher_dir
    if let Ok(entries) = fs::read_dir(src) {
        for entry in entries.flatten() {
            let path = entry.path();
            let is_dll = path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("dll"));
            if is_dll {
                copy_file_if_changed(&path, &dst.join(entry.file_name()))?;
            }
        }
    }

    // 3. Sync plugins/ directory incrementally
    let src_plugins = src.join(PLUGINS_FOLDER);
    let dst_plugins = dst.join(PLUGINS_FOLDER);
    if src_plugins.is_dir() {
        sync_directory_incremental(&src_plugins, &dst_plugins)?;
    }

    log_backend(
        "INFO",
        "run_game",
        &format!(
            "Synced required Wine runtime files: {} -> {}",
            src.display(),
            dst.display()
        ),
    );
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn copy_file_if_changed(src: &Path, dst: &Path) -> Result<()> {
    if let (Ok(src_meta), Ok(dst_meta)) = (fs::metadata(src), fs::metadata(dst)) {
        let same_len = src_meta.len() == dst_meta.len();
        let same_mtime = match (src_meta.modified(), dst_meta.modified()) {
            (Ok(s), Ok(d)) => s == d,
            _ => false,
        };
        if same_len && same_mtime {
            return Ok(());
        }
    }
    fs::copy(src, dst)?;
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn sync_directory_incremental(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;

    // Remove entries in dst that no longer exist in src
    if let Ok(dst_entries) = fs::read_dir(dst) {
        for entry in dst_entries.flatten() {
            let name = entry.file_name();
            if !src.join(&name).exists() {
                let p = entry.path();
                if p.is_dir() {
                    let _ = fs::remove_dir_all(p);
                } else {
                    let _ = fs::remove_file(p);
                }
            }
        }
    }

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dst_path = dst.join(entry.file_name());
        if ty.is_dir() {
            sync_directory_incremental(&entry.path(), &dst_path)?;
        } else if ty.is_file() {
            copy_file_if_changed(&entry.path(), &dst_path)?;
        }
    }
    Ok(())
}

#[cfg(all(test, not(target_os = "windows")))]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "yc_run_game_test_{label}_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn detects_sandboxed_wine_environments() {
        assert!(is_sandboxed_wine_environment(
            "/home/user/.var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/common/Proton/proton",
            Path::new("/home/user/.var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/compatdata/524220/pfx/drive_c/users/steamuser/AppData/Roaming/yorha-continuum-app")
        ));
        assert!(is_sandboxed_wine_environment(
            "/usr/bin/wine",
            Path::new("/home/user/snap/steam/common/.local/share/Steam/steamapps/compatdata/524220/pfx/drive_c/users/steamuser/AppData/Roaming/yorha-continuum-app")
        ));
        assert!(is_sandboxed_wine_environment(
            "/var/lib/flatpak/app/com.usebottles.bottles/current/active/files/bin/wine",
            Path::new("/home/user/.wine/drive_c/users/user/AppData/Roaming/yorha-continuum-app")
        ));
        assert!(!is_sandboxed_wine_environment(
            "/home/user/.local/share/Steam/steamapps/common/Proton - Experimental/proton",
            Path::new("/home/user/.local/share/Steam/steamapps/compatdata/524220/pfx/drive_c/users/steamuser/AppData/Roaming/yorha-continuum-app")
        ));
        assert!(!is_sandboxed_wine_environment(
            "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine",
            Path::new("/Users/user/Library/Application Support/CrossOver/Bottles/Steam/drive_c/users/crossover/AppData/Roaming/yorha-continuum-app")
        ));
    }

    #[test]
    fn creates_and_reuses_symlink_for_non_sandboxed_runtime() {
        let root = make_temp_dir("symlink");
        let src = root.join("native");
        let dst = root.join("wine_pfx/drive_c/users/user/AppData/Roaming/yorha-continuum-app");
        fs::create_dir_all(src.join(PLUGINS_FOLDER)).unwrap();
        let launcher = src.join("launcher.exe");
        fs::write(&launcher, b"exe").unwrap();

        // Pre-populate dst as an old real directory to ensure it gets replaced by a symlink
        fs::create_dir_all(&dst).unwrap();
        fs::write(dst.join("old.txt"), b"legacy").unwrap();

        sync_wine_app_data(&src, &dst, &launcher, "/usr/bin/wine").unwrap();

        let meta = fs::symlink_metadata(&dst).unwrap();
        assert!(meta.file_type().is_symlink());
        assert_eq!(fs::read_link(&dst).unwrap(), src);

        // Calling again is idempotent
        sync_wine_app_data(&src, &dst, &launcher, "/usr/bin/wine").unwrap();
        assert_eq!(fs::read_link(&dst).unwrap(), src);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn copies_only_required_files_for_sandboxed_runtime() {
        let root = make_temp_dir("sandbox_copy");
        let src = root.join("native");
        let dst = root.join(".var/app/com.valvesoftware.Steam/pfx/drive_c/users/steamuser/AppData/Roaming/yorha-continuum-app");

        fs::create_dir_all(src.join(PLUGINS_FOLDER).join("sub")).unwrap();
        fs::create_dir_all(src.join("logs")).unwrap();
        fs::create_dir_all(src.join(CACHE_FOLDER)).unwrap();
        fs::create_dir_all(src.join(DOWNLOADS_FOLDER)).unwrap();

        let launcher = src.join("nams_launcher.exe");
        fs::write(&launcher, b"launcher-bin").unwrap();
        fs::write(src.join("helper.dll"), b"dll-bin").unwrap();
        fs::write(src.join(PLUGINS_FOLDER).join("mod.dll"), b"mod-bin").unwrap();
        fs::write(src.join(PLUGINS_FOLDER).join("sub/data.bin"), b"sub-data").unwrap();

        // App-only files that must NOT be copied
        fs::write(src.join(CONFIG_FILE_NAME), b"{}").unwrap();
        fs::write(src.join("auth-session.json"), b"secret").unwrap();
        fs::write(src.join(SCREEN_STATE_FILE_NAME), b"{}").unwrap();
        fs::write(src.join(".instance-port"), b"12345").unwrap();
        fs::write(src.join("logs/app.log"), b"log").unwrap();
        fs::write(src.join(CACHE_FOLDER).join("manifests.json"), b"{}").unwrap();
        fs::write(src.join(DOWNLOADS_FOLDER).join("big.zip"), b"zip").unwrap();

        // Pre-existing stale app-only file + mod-created file in dst
        fs::create_dir_all(&dst).unwrap();
        fs::write(dst.join("auth-session.json"), b"old-secret").unwrap();
        fs::write(dst.join("mod_user_settings.ini"), b"keep-me").unwrap();

        sync_wine_app_data(&src, &dst, &launcher, "/usr/bin/wine").unwrap();

        assert!(!fs::symlink_metadata(&dst).unwrap().file_type().is_symlink());
        // Required files exist
        assert!(dst.join("nams_launcher.exe").is_file());
        assert!(dst.join("helper.dll").is_file());
        assert!(dst.join(PLUGINS_FOLDER).join("mod.dll").is_file());
        assert!(dst.join(PLUGINS_FOLDER).join("sub/data.bin").is_file());
        // Mod-created file preserved
        assert!(dst.join("mod_user_settings.ini").is_file());
        // App-only files excluded and cleaned up
        assert!(!dst.join(CONFIG_FILE_NAME).exists());
        assert!(!dst.join("auth-session.json").exists());
        assert!(!dst.join(SCREEN_STATE_FILE_NAME).exists());
        assert!(!dst.join(".instance-port").exists());
        assert!(!dst.join("logs").exists());
        assert!(!dst.join(CACHE_FOLDER).exists());
        assert!(!dst.join(DOWNLOADS_FOLDER).exists());

        let _ = fs::remove_dir_all(&root);
    }
}
