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

        // Sync launcher appData into Wine prefix Roaming folder before launch
        if let Some(wine_app_data) = detect_wine_app_data_path(Some(game_exe_path), Some(wp)) {
            let target = Path::new(&wine_app_data);
            if target != launcher_dir {
                let _ = sync_directory(launcher_dir, target);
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
fn sync_directory(src: &Path, dst: &Path) -> Result<()> {
    if dst.exists() {
        let _ = fs::remove_dir_all(dst);
    }
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dst_path = dst.join(entry.file_name());
        if ty.is_dir() {
            sync_directory(&entry.path(), &dst_path)?;
        } else {
            fs::copy(entry.path(), dst_path)?;
        }
    }
    Ok(())
}
