//! Cross-platform updater backend:
//! - Standard Windows & Linux (AppImage/native): `gpui-updater-core` (`StaticManifestSource` / `AppcastSource`)
//!   with automatic user-wide in-place binary replacement (no manual installer needed).
//! - Standard macOS: `gpui-updater-sparkle` (`SparkleDriver` delegating to Sparkle 2 `Sparkle.framework`).
//! - Nexus Mods build: Nexus Mods v2 GraphQL update checks (`CheckNexusModFileUpdate`).
//! - Linux Flatpak / Snap / distro-managed: `latest-linux.yml` version check + store deep-link.

use crate::logging::log_backend;
use crate::platform::{get_linux_package_type, is_packaged};
use anyhow::Result;
use gpui_updater_core::{AppcastSource, EngineConfig, StaticManifestSource, UpdateEngine, UpdateSource};
use semver::Version;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use parking_lot::Mutex;
use yorha_shared::{
    current_release_profile, LinuxPackageType, UpdateAction, UpdateInfo, UpdateProgress,
    UpdateStatus,
};

const NEXUS_GRAPHQL_ENDPOINT: &str = "https://api.nexusmods.com/v2/graphql";
const NEXUS_BACKGROUND_COOLDOWN: Duration = Duration::from_secs(300);

#[derive(Debug, Clone)]
pub enum UpdaterBackendEvent {
    Status(UpdateStatus, Option<UpdateInfo>, Option<String>),
    Progress(UpdateProgress),
}

pub struct BackendUpdater {
    last_nexus_check: Mutex<Option<Instant>>,
    cached_nexus_update: Mutex<Option<UpdateInfo>>,
}

impl BackendUpdater {
    pub fn new() -> Self {
        Self {
            last_nexus_check: Mutex::new(None),
            cached_nexus_update: Mutex::new(None),
        }
    }

    /// Returns the feed URL for `gpui-updater` on the current platform & release channel.
    pub fn gpui_updater_feed_url() -> String {
        let profile = current_release_profile();
        let base = profile.resolved_update_url();
        let trimmed = base.trim_end_matches('/');
        if cfg!(target_os = "macos") {
            if cfg!(target_arch = "aarch64") {
                format!("{trimmed}/appcast-arm64.xml")
            } else {
                format!("{trimmed}/appcast.xml")
            }
        } else {
            format!("{trimmed}/manifest.json")
        }
    }

    /// Builds a `gpui-updater-core` `UpdateEngine` configured for the current release channel.
    /// Used on Windows and Linux (AppImage / user-wide native installs) for seamless in-place updates.
    pub fn build_core_engine() -> Result<UpdateEngine<Box<dyn UpdateSource>>> {
        let profile = current_release_profile();
        let current_ver = parse_semver_lenient(&profile.effective_version())
            .unwrap_or_else(|| Version::new(2, 3, 9));
        let feed_url = Self::gpui_updater_feed_url();

        let source: Box<dyn UpdateSource> = if cfg!(target_os = "macos") {
            Box::new(AppcastSource::new(&feed_url))
        } else {
            Box::new(StaticManifestSource::new(&feed_url))
        };

        let mut config = EngineConfig::new(current_ver);
        if let Ok(pubkey) = std::env::var("YORHA_MINISIGN_PUBKEY") {
            if !pubkey.trim().is_empty() {
                config = config.minisign_public_key(pubkey);
            }
        }
        Ok(UpdateEngine::new(source, config))
    }

    /// Performs a non-Sparkle update check (Nexus Mods, Linux store packages, or `gpui-updater-core` fallback).
    pub async fn check_for_updates(
        &self,
        background: bool,
    ) -> UpdaterBackendEvent {
        let profile = current_release_profile();
        let force_check = std::env::var("FORCE_UPDATE_CHECK").ok().as_deref() == Some("1");

        if !is_packaged() && !force_check {
            log_backend("INFO", "updater", "Skipping update check in unpackaged dev mode");
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        }

        // 1. Nexus Mods build
        if profile.is_nexus_build() {
            return self.check_nexus_update(background).await;
        }

        // 2. Linux non-AppImage (Flatpak / Snap / native distro package)
        if cfg!(target_os = "linux") {
            let pkg = get_linux_package_type();
            if pkg != LinuxPackageType::AppImage {
                return self.check_linux_store_update(pkg).await;
            }
        }

        // 3. Standard Windows / Linux AppImage check via gpui-updater-core
        let check_res = tokio::task::spawn_blocking(move || {
            let engine = Self::build_core_engine()?;
            engine.check().map_err(|e| anyhow::anyhow!(e))
        })
        .await;

        match check_res {
            Ok(Ok(Some(release))) => {
                let info = UpdateInfo {
                    version: release.version.to_string(),
                    notes: release.notes.clone(),
                    mandatory: false,
                    package_type: if cfg!(target_os = "linux") {
                        Some(get_linux_package_type())
                    } else {
                        None
                    },
                    update_action: Some(UpdateAction::Auto),
                    store_url: None,
                    store_fallback_url: None,
                    store_name: None,
                };
                UpdaterBackendEvent::Status(UpdateStatus::Available, Some(info), None)
            }
            Ok(Ok(None)) => UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None),
            Ok(Err(e)) => {
                log_backend("WARN", "updater", &format!("Update check failed: {e}"));
                // If manifest.json is not yet deployed on the server, don't trap users on splash
                UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None)
            }
            Err(e) => UpdaterBackendEvent::Status(
                UpdateStatus::Error,
                None,
                Some(format!("Update task failed: {e}")),
            ),
        }
    }

    async fn check_nexus_update(&self, background: bool) -> UpdaterBackendEvent {
        if background {
            if let Some(last) = *self.last_nexus_check.lock() {
                if last.elapsed() < NEXUS_BACKGROUND_COOLDOWN {
                    if let Some(cached) = self.cached_nexus_update.lock().clone() {
                        return UpdaterBackendEvent::Status(
                            UpdateStatus::Available,
                            Some(cached),
                            None,
                        );
                    }
                    return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
                }
            }
        }

        let profile = current_release_profile();
        let Some(nexus) = profile.nexus_mods.clone() else {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };

        let platform_key = if cfg!(target_os = "windows") {
            "win"
        } else if cfg!(target_os = "macos") && cfg!(target_arch = "aarch64") {
            "mac-arm64"
        } else if cfg!(target_os = "macos") {
            "mac-x64"
        } else {
            "linux"
        };

        let group_id = nexus
            .file_group_ids
            .get(platform_key)
            .copied()
            .flatten()
            .or(nexus.file_group_id);

        let query = r#"
            query CheckNexusModFileUpdate($gameId: ID!, $modId: ID!) {
                modFiles(modId: $modId, gameId: $gameId) {
                    fileId
                    version
                    category
                    primary
                    date
                    description
                    changelogText
                    mod { uid }
                }
            }
        "#;

        let client = reqwest::Client::new();
        let resp = client
            .post(NEXUS_GRAPHQL_ENDPOINT)
            .json(&json!({
                "query": query,
                "variables": {
                    "gameId": nexus.game_id.to_string(),
                    "modId": nexus.mod_id.to_string(),
                }
            }))
            .send()
            .await;

        *self.last_nexus_check.lock() = Some(Instant::now());

        let Ok(resp) = resp else {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };
        let Ok(body) = resp.json::<Value>().await else {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };

        let files = body
            .pointer("/data/modFiles")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let current_ver = profile.effective_version();
        let mut best: Option<(String, Option<String>)> = None;

        for f in files {
            let category = f.get("category").and_then(|v| v.as_str()).unwrap_or("");
            if category == "ARCHIVED" || category == "OLD_VERSION" {
                continue;
            }
            if let Some(expected_uid) = &nexus.mod_uid {
                if let Some(uid) = f.pointer("/mod/uid").and_then(|v| v.as_str()) {
                    if uid != expected_uid {
                        continue;
                    }
                }
            }
            let _ = group_id;
            if let Some(ver) = f.get("version").and_then(|v| v.as_str()) {
                if is_version_newer(ver, &current_ver) {
                    let notes = f
                        .get("changelogText")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|x| x.as_str())
                                .collect::<Vec<_>>()
                                .join("\n")
                        })
                        .or_else(|| {
                            f.get("description")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string())
                        });
                    best = Some((ver.to_string(), notes));
                    break;
                }
            }
        }

        if let Some((version, notes)) = best {
            let info = UpdateInfo {
                version,
                notes,
                mandatory: true,
                package_type: None,
                update_action: Some(UpdateAction::Nexus),
                store_url: Some(nexus.mod_page_url.clone()),
                store_fallback_url: Some(nexus.mod_page_url),
                store_name: Some("Nexus Mods".to_string()),
            };
            *self.cached_nexus_update.lock() = Some(info.clone());
            UpdaterBackendEvent::Status(UpdateStatus::Available, Some(info), None)
        } else {
            UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None)
        }
    }

    async fn check_linux_store_update(&self, pkg: LinuxPackageType) -> UpdaterBackendEvent {
        let profile = current_release_profile();
        let base = profile.resolved_update_url();
        let url = format!("{}/latest-linux.yml", base.trim_end_matches('/'));
        let client = reqwest::Client::new();
        let ua = format!(
            "{}/{} ({:?})",
            profile.artifact_prefix,
            profile.effective_version(),
            pkg
        );

        let Ok(resp) = client.get(&url).header("User-Agent", ua).send().await else {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };
        let Ok(yaml) = resp.text().await else {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };

        let remote_ver = yaml
            .lines()
            .find_map(|l| l.trim().strip_prefix("version:"))
            .map(|v| v.trim().trim_matches('"').trim_matches('\'').to_string());

        let Some(version) = remote_ver else {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };

        if !is_version_newer(&version, &profile.effective_version()) {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        }

        let (action, store_name, store_url, fallback_url) = match pkg {
            LinuxPackageType::Flatpak => {
                let id = profile
                    .flatpak_id
                    .clone()
                    .unwrap_or_else(|| profile.app_id.clone());
                let fallback = profile
                    .flatpak_url
                    .clone()
                    .unwrap_or_else(|| format!("https://flathub.org/apps/{id}"));
                (
                    UpdateAction::Store,
                    "Flathub / Software Center".to_string(),
                    format!("appstream://{id}"),
                    fallback,
                )
            }
            LinuxPackageType::Snap => {
                let id = profile
                    .snap_store_app_id
                    .clone()
                    .unwrap_or_else(|| profile.artifact_prefix.clone());
                let fallback = profile
                    .snap_store_url
                    .clone()
                    .unwrap_or_else(|| format!("https://snapcraft.io/{id}"));
                (
                    UpdateAction::Store,
                    "Snap Store".to_string(),
                    format!("snap://{id}"),
                    fallback,
                )
            }
            _ => (
                UpdateAction::Manual,
                "Direct Download".to_string(),
                base,
                "https://discord.com/invite/ybrNMCRT5G".to_string(),
            ),
        };

        let info = UpdateInfo {
            version,
            notes: None,
            mandatory: false,
            package_type: Some(pkg),
            update_action: Some(action),
            store_url: Some(store_url),
            store_fallback_url: Some(fallback_url),
            store_name: Some(store_name),
        };

        UpdaterBackendEvent::Status(UpdateStatus::Available, Some(info), None)
    }

    pub fn open_store_url(target: Option<&str>, fallback: Option<&str>) {
        if let Some(url) = target {
            if open::that(url).is_ok() {
                return;
            }
        }
        if let Some(fb) = fallback {
            let _ = open::that(fb);
        }
    }
}

impl Default for BackendUpdater {
    fn default() -> Self {
        Self::new()
    }
}

pub fn parse_semver_lenient(input: &str) -> Option<Version> {
    let cleaned = input.trim().trim_start_matches('v');
    if let Ok(v) = Version::parse(cleaned) {
        return Some(v);
    }
    let parts: Vec<u64> = cleaned
        .split('.')
        .filter_map(|p| p.parse::<u64>().ok())
        .collect();
    if parts.len() >= 3 {
        return Some(Version::new(parts[0], parts[1], parts[2]));
    }
    None
}

pub fn is_version_newer(candidate: &str, current: &str) -> bool {
    match (parse_semver_lenient(candidate), parse_semver_lenient(current)) {
        (Some(a), Some(b)) => a > b,
        _ => candidate.trim() != current.trim(),
    }
}
