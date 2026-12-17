use crate::events::BackendEvent;
use anyhow::{anyhow, Result};
use async_channel::Sender;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use yorha_backend::config_store::{downloads_dir, plugins_dir, save_config};
use yorha_backend::http_api::{extract_zip_safe, user_facing_download_error, HttpApiClient};
use yorha_backend::logging::log_backend;
use yorha_backend::nexus_bundle::{get_nexus_bundled_manifest, install_nexus_bundled_file};
use yorha_backend::platform::app_data_dir;
use yorha_shared::{
    is_nexus_mods_build, AppConfig, DownloadProgress, InstalledMod, LauncherManifest,
    ManifestCatalog, ManifestRelease, PlayableModManifest,
};

pub fn nams_mod_install_dir(game_path: &str, folder: &str) -> Result<PathBuf> {
    if folder.is_empty()
        || folder.contains('/')
        || folder.contains('\\')
        || folder == "."
        || folder == ".."
    {
        return Err(anyhow!("Invalid NAMS mod folder: {folder}"));
    }
    let game_dir = Path::new(game_path)
        .parent()
        .ok_or_else(|| anyhow!("Invalid game path"))?;
    Ok(game_dir.join("nams").join("mods").join(folder))
}

async fn resolve_release(
    http: &HttpApiClient,
    manifest_id: &str,
    release_url: &str,
) -> Result<ManifestRelease> {
    if is_nexus_mods_build() {
        let bundled = get_nexus_bundled_manifest()?
            .ok_or_else(|| anyhow!("Bundled Nexus manifest missing"))?;
        let item = bundled
            .items
            .get(manifest_id)
            .ok_or_else(|| anyhow!("Bundled item '{manifest_id}' missing"))?;
        Ok(item.release.clone())
    } else {
        http.fetch_release(release_url).await
    }
}

async fn install_launcher_if_needed(
    http: &HttpApiClient,
    launcher: &LauncherManifest,
    config: &mut AppConfig,
    events: &Sender<BackendEvent>,
) -> Result<()> {
    let release = resolve_release(http, &launcher.id, &launcher.release).await?;
    let target_path = app_data_dir().join(&launcher.file);

    let already_current = config
        .installed
        .launchers
        .iter()
        .find(|l| l.id == launcher.id)
        .map(|l| l.version == release.version && target_path.exists())
        .unwrap_or(false);

    if already_current {
        return Ok(());
    }

    let dl_id = format!("launcher-{}", launcher.id);
    if is_nexus_mods_build() {
        install_nexus_bundled_file(&launcher.id, &target_path)?;
    } else {
        let ev = events.clone();
        http.download_file_with_progress(&dl_id, &launcher.url, &target_path, move |p| {
            let _ = ev.try_send(BackendEvent::DownloadProgress(p));
        })
        .await?;
    }

    if let Some(existing) = config
        .installed
        .launchers
        .iter_mut()
        .find(|l| l.id == launcher.id)
    {
        existing.version = release.version;
    } else {
        config.installed.launchers.push(InstalledMod {
            id: launcher.id.clone(),
            variation: None,
            version: release.version,
        });
    }
    save_config(config)?;
    Ok(())
}

pub async fn install_mod_flow(
    http: &HttpApiClient,
    catalog: &ManifestCatalog,
    manifest: &PlayableModManifest,
    variation_id: Option<&str>,
    mut config: AppConfig,
    events: &Sender<BackendEvent>,
) -> Result<AppConfig> {
    let mut visited = HashSet::new();
    if let Err(err) = install_mod_recursive(
        http,
        catalog,
        manifest,
        variation_id,
        &mut config,
        &mut visited,
        events,
    )
    .await
    {
        log_backend(
            "ERROR",
            "mod_installer",
            &format!("Mod install/update failed for '{}': {err:#}", manifest.id()),
        );
        return Err(anyhow!("{}", user_facing_download_error(&err)));
    }
    Ok(config)
}

fn install_mod_recursive<'a>(
    http: &'a HttpApiClient,
    catalog: &'a ManifestCatalog,
    manifest: &'a PlayableModManifest,
    variation_id: Option<&'a str>,
    config: &'a mut AppConfig,
    visited: &'a mut HashSet<String>,
    events: &'a Sender<BackendEvent>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send + 'a>> {
    Box::pin(async move {
        if !visited.insert(manifest.id().to_string()) {
            return Err(anyhow!("Circular mod dependency detected for {}", manifest.id()));
        }

        // For NAMS mods, install required_mods first
        if let PlayableModManifest::Nams(nams) = manifest {
            for req_id in &nams.required_mods {
                let already = config.installed.mods.iter().any(|m| m.id == *req_id);
                if !already {
                    if let Some(req_manifest) = catalog.mods.iter().find(|m| m.id() == req_id) {
                        let req_var = req_manifest.default_variation().map(|v| v.id.as_str());
                        install_mod_recursive(
                            http,
                            catalog,
                            req_manifest,
                            req_var,
                            config,
                            visited,
                            events,
                        )
                        .await?;
                    }
                }
            }
        }

        let (release_url, download_url, selected_var_id, launcher_id, target_path, is_nams_zip, nams_dir) =
            match manifest {
                PlayableModManifest::Classic(classic) => {
                    let var = variation_id
                        .and_then(|id| classic.variations.iter().find(|v| v.id == id))
                        .or_else(|| manifest.default_variation())
                        .ok_or_else(|| anyhow!("No variation available for mod {}", classic.id))?;
                    let rel_url = var
                        .release
                        .clone()
                        .ok_or_else(|| anyhow!("Mod {} is coming soon (no release URL)", classic.id))?;
                    let dl_url = var
                        .url
                        .clone()
                        .ok_or_else(|| anyhow!("Mod {} is coming soon (no download URL)", classic.id))?;
                    let target = plugins_dir().join(&classic.file);
                    (
                        rel_url,
                        dl_url,
                        Some(var.id.clone()),
                        var.launcher.clone(),
                        target,
                        false,
                        None,
                    )
                }
                PlayableModManifest::Nams(nams) => {
                    let rel_url = nams
                        .release
                        .clone()
                        .ok_or_else(|| anyhow!("Mod {} is coming soon (no release URL)", nams.id))?;
                    let dl_url = nams
                        .url
                        .clone()
                        .ok_or_else(|| anyhow!("Mod {} is coming soon (no download URL)", nams.id))?;
                    let game_path = config
                        .game_path
                        .as_deref()
                        .ok_or_else(|| anyhow!("Game path must be configured before installing NAMS mods"))?;
                    let install_dir = nams_mod_install_dir(game_path, &nams.folder)?;
                    let zip_path = downloads_dir().join(format!("{}.zip", nams.id));
                    (
                        rel_url,
                        dl_url,
                        None,
                        nams.launcher.clone(),
                        zip_path,
                        true,
                        Some(install_dir),
                    )
                }
            };

        let release = resolve_release(http, manifest.id(), &release_url).await?;
        let dl_id = manifest.id().to_string();

        let mod_already_current = config
            .installed
            .mods
            .iter()
            .find(|m| m.id == manifest.id())
            .map(|m| {
                let file_ok = if is_nams_zip {
                    nams_dir.as_ref().map(|d| d.exists()).unwrap_or(false)
                } else {
                    target_path.exists()
                };
                m.version == release.version && m.variation == selected_var_id && file_ok
            })
            .unwrap_or(false);

        if !mod_already_current {
            if is_nexus_mods_build() {
                let _ = events.try_send(BackendEvent::DownloadProgress(DownloadProgress {
                    id: dl_id.clone(),
                    percent: Some(0.0),
                    loaded: 0,
                    total: None,
                    loaded_formatted: "0.00 B".to_string(),
                    total_formatted: "Bundled".to_string(),
                }));
                install_nexus_bundled_file(manifest.id(), &target_path)?;
                let _ = events.try_send(BackendEvent::DownloadProgress(DownloadProgress {
                    id: dl_id.clone(),
                    percent: Some(100.0),
                    loaded: 100,
                    total: Some(100),
                    loaded_formatted: "Bundled".to_string(),
                    total_formatted: "Bundled".to_string(),
                }));
            } else {
                let ev = events.clone();
                http.download_file_with_progress(&dl_id, &download_url, &target_path, move |p| {
                    let _ = ev.try_send(BackendEvent::DownloadProgress(p));
                })
                .await?;
            }

            if is_nams_zip {
                if let Some(dir) = nams_dir {
                    if dir.exists() {
                        let _ = fs::remove_dir_all(&dir);
                    }
                    extract_zip_safe(&target_path, &dir)?;
                    let _ = fs::remove_file(&target_path);
                }
            }

            if let Some(existing) = config.installed.mods.iter_mut().find(|m| m.id == manifest.id())
            {
                existing.variation = selected_var_id;
                existing.version = release.version;
            } else {
                config.installed.mods.push(InstalledMod {
                    id: manifest.id().to_string(),
                    variation: selected_var_id,
                    version: release.version,
                });
            }
            save_config(config)?;
        }

        if let Some(launcher) = catalog.launchers.iter().find(|l| l.id == launcher_id) {
            install_launcher_if_needed(http, launcher, config, events).await?;
        }

        Ok(())
    })
}

pub async fn update_mod_flow(
    http: &HttpApiClient,
    catalog: &ManifestCatalog,
    manifest: &PlayableModManifest,
    variation_id: Option<&str>,
    config: AppConfig,
    events: &Sender<BackendEvent>,
) -> Result<AppConfig> {
    install_mod_flow(http, catalog, manifest, variation_id, config, events).await
}

pub fn uninstall_mod_flow(
    catalog: &ManifestCatalog,
    manifest: Option<&PlayableModManifest>,
    mod_id: &str,
    mut config: AppConfig,
) -> Result<AppConfig> {
    let installed_entry = config
        .installed
        .mods
        .iter()
        .find(|m| m.id == mod_id)
        .cloned();

    let removed_launcher_id = manifest.and_then(|m| {
        m.launcher_id(
            installed_entry
                .as_ref()
                .and_then(|e| e.variation.as_deref()),
        )
        .map(|s| s.to_string())
    });

    if let Some(m) = manifest {
        match m {
            PlayableModManifest::Classic(classic) => {
                let p = plugins_dir().join(&classic.file);
                if p.exists() {
                    let _ = fs::remove_file(p);
                }
            }
            PlayableModManifest::Nams(nams) => {
                if let Some(game_path) = &config.game_path {
                    if let Ok(dir) = nams_mod_install_dir(game_path, &nams.folder) {
                        if dir.exists() {
                            let _ = fs::remove_dir_all(dir);
                        }
                    }
                }
            }
        }
    }

    config.installed.mods.retain(|m| m.id != mod_id);

    // Orphan launcher cleanup
    if let Some(lid) = removed_launcher_id {
        let still_used = config.installed.mods.iter().any(|other| {
            catalog
                .mods
                .iter()
                .find(|m| m.id() == other.id)
                .and_then(|m| m.launcher_id(other.variation.as_deref()))
                == Some(lid.as_str())
        });
        if !still_used {
            if let Some(launcher) = catalog.launchers.iter().find(|l| l.id == lid) {
                let lp = app_data_dir().join(&launcher.file);
                if lp.exists() {
                    let _ = fs::remove_file(lp);
                }
            }
            config.installed.launchers.retain(|l| l.id != lid);
        }
    }

    save_config(&config)?;
    Ok(config)
}
