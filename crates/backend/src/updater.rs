//! Cross-platform updater backend:
//! - Standard Windows & Linux (AppImage/native): `gpui-updater-core` (`StaticManifestSource` / `AppcastSource`)
//!   with automatic user-wide in-place binary replacement (no manual installer needed).
//! - Standard macOS: `gpui-updater-sparkle` (`SparkleDriver` delegating to Sparkle 2 `Sparkle.framework`).
//! - Nexus Mods build: Nexus Mods v2 GraphQL update checks (`CheckNexusModFileUpdate`).
//! - Linux Flatpak / Snap / distro-managed: `latest-linux.yml` version check + store deep-link.

use crate::logging::log_backend;
use crate::platform::{get_linux_package_type, is_packaged};
#[cfg(feature = "self-updater")]
use anyhow::Result;
#[cfg(feature = "self-updater")]
use gpui_updater_core::{AppcastSource, EngineConfig, StaticManifestSource, UpdateEngine, UpdateSource};
use semver::Version;
use serde_json::{json, Value};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use parking_lot::Mutex;
use yc_shared::{
    current_release_profile, LinuxPackageType, UpdateAction, UpdateInfo, UpdateProgress,
    UpdateStatus,
};

const NEXUS_GRAPHQL_ENDPOINT: &str = "https://api.nexusmods.com/v2/graphql";
const NEXUS_BACKGROUND_COOLDOWN: Duration = Duration::from_secs(300);
const CHANGELOG_RAW_BASES: [&str; 2] = [
    "https://raw.githubusercontent.com/RutsuKun/yorha-continuum-app/master/changelogs",
    "https://gitlab.yasupa.de/nams/NAO-app/-/raw/master/changelogs",
];
const CHANGELOG_FETCH_TIMEOUT: Duration = Duration::from_secs(10);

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
    #[cfg(feature = "self-updater")]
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
        #[cfg(target_os = "windows")]
        {
            config = config.code_signing(gpui_updater_core::CodeSigning::Off);
        }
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
        #[cfg(feature = "self-updater")]
        {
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
        #[cfg(not(feature = "self-updater"))]
        {
            UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None)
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

        let Some(target_group_id) = group_id else {
            *self.cached_nexus_update.lock() = None;
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };

        let current_ver = profile.effective_version();
        let query = r#"
            query CheckNexusModFileUpdate($gameIdStr: ID!, $modIdStr: ID!) {
                modFiles(gameId: $gameIdStr, modId: $modIdStr) {
                    fileId
                    groupId
                    modUid
                    sqid
                    name
                    version
                    category
                    changelogText
                    date
                    description
                    primary
                }
            }
        "#;

        let client = reqwest::Client::new();
        let ua = format!("{}/{}", profile.artifact_prefix, current_ver);
        let resp = client
            .post(NEXUS_GRAPHQL_ENDPOINT)
            .header("User-Agent", ua)
            .json(&json!({
                "query": query,
                "variables": {
                    "gameIdStr": nexus.game_id.to_string(),
                    "modIdStr": nexus.mod_id.to_string(),
                }
            }))
            .send()
            .await;

        *self.last_nexus_check.lock() = Some(Instant::now());

        let Ok(resp) = resp else {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };
        if !resp.status().is_success() {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        }
        let Ok(body) = resp.json::<Value>().await else {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };
        if body
            .get("errors")
            .and_then(|e| e.as_array())
            .is_some_and(|arr| !arr.is_empty())
        {
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        }

        let files = body
            .pointer("/data/modFiles")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let latest_file = select_latest_nexus_file_in_group(
            &files,
            target_group_id,
            nexus.mod_uid.as_deref(),
        );

        let Some(latest_file) = latest_file else {
            *self.cached_nexus_update.lock() = None;
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };

        let Some(latest_ver) = latest_file
            .get("version")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            *self.cached_nexus_update.lock() = None;
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        };

        if !is_version_newer(latest_ver, &current_ver) {
            *self.cached_nexus_update.lock() = None;
            return UpdaterBackendEvent::Status(UpdateStatus::NotAvailable, None, None);
        }

        let notes = format_nexus_file_changelog(latest_file);
        let info = UpdateInfo {
            version: latest_ver.to_string(),
            notes: Some(notes),
            mandatory: true,
            package_type: None,
            update_action: Some(UpdateAction::Nexus),
            store_url: Some(nexus.mod_page_url.clone()),
            store_fallback_url: Some(nexus.mod_page_url),
            store_name: Some("Nexus Mods".to_string()),
        };
        *self.cached_nexus_update.lock() = Some(info.clone());
        UpdaterBackendEvent::Status(UpdateStatus::Available, Some(info), None)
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

    /// Fetches the app changelog as Markdown, filtered to versions `<= current_version`.
    /// - Standard builds fetch `changelogs/<locale>.md` from GitHub (falling back to `en.md`).
    /// - Nexus Mods builds fetch changelogs from the linked platform file group on Nexus Mods.
    pub async fn fetch_changelog(&self, locale: &str) -> std::result::Result<String, String> {
        let profile = current_release_profile();
        if profile.is_nexus_build() {
            self.fetch_nexus_changelog().await
        } else {
            self.fetch_github_changelog(locale).await
        }
    }

    /// Fetches localized release notes for a single target `version` (used by the update splash
    /// screen on Windows/Linux). Returns `None` for Nexus builds or when unavailable so the caller
    /// can cleanly fall back to the default notes bundled in the update manifest.
    pub async fn fetch_version_release_notes(&self, version: &str, locale: &str) -> Option<String> {
        let profile = current_release_profile();
        if profile.is_nexus_build() {
            return None;
        }
        let lang = normalize_changelog_locale(locale);
        let ua = format!("{}/{}", profile.artifact_prefix, profile.effective_version());
        let raw = fetch_remote_changelog_raw(lang, &ua, false).await.ok()?;
        extract_changelog_section_for_version(&raw, version)
    }

    async fn fetch_github_changelog(&self, locale: &str) -> std::result::Result<String, String> {
        let profile = current_release_profile();
        let current_ver = profile.effective_version();
        let ua = format!("{}/{}", profile.artifact_prefix, current_ver);
        let lang = normalize_changelog_locale(locale);

        let raw = fetch_remote_changelog_raw(lang, &ua, true).await?;
        let filtered = filter_changelog_markdown(&raw, &current_ver);
        if filtered.trim().is_empty() {
            Ok(String::new())
        } else {
            Ok(filtered)
        }
    }

    async fn fetch_nexus_changelog(&self) -> std::result::Result<String, String> {
        let profile = current_release_profile();
        let Some(nexus) = profile.nexus_mods.clone() else {
            return Err("Nexus Mods profile is not configured.".to_string());
        };

        let platform_key = nexus_platform_key();
        let group_id = nexus
            .file_group_ids
            .get(platform_key)
            .copied()
            .flatten()
            .or(nexus.file_group_id);

        let Some(target_group_id) = group_id else {
            return Err(format!(
                "No Nexus Mods file group is configured for platform '{platform_key}'."
            ));
        };

        let current_ver = profile.effective_version();
        let query = r#"
            query FetchNexusModFileChangelogs($gameIdStr: ID!, $modIdStr: ID!) {
                modFiles(gameId: $gameIdStr, modId: $modIdStr) {
                    fileId
                    groupId
                    modUid
                    name
                    version
                    category
                    changelogText
                    date
                    description
                    primary
                }
            }
        "#;

        let client = reqwest::Client::new();
        let ua = format!("{}/{}", profile.artifact_prefix, current_ver);
        let resp = client
            .post(NEXUS_GRAPHQL_ENDPOINT)
            .header("User-Agent", ua)
            .json(&json!({
                "query": query,
                "variables": {
                    "gameIdStr": nexus.game_id.to_string(),
                    "modIdStr": nexus.mod_id.to_string(),
                }
            }))
            .send()
            .await
            .map_err(|e| format!("Failed to fetch Nexus Mods changelog: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!(
                "Failed to fetch Nexus Mods changelog (HTTP {})",
                resp.status().as_u16()
            ));
        }

        let body = resp
            .json::<Value>()
            .await
            .map_err(|e| format!("Failed to parse Nexus Mods response: {e}"))?;

        if body
            .get("errors")
            .and_then(|e| e.as_array())
            .is_some_and(|arr| !arr.is_empty())
        {
            return Err("Nexus Mods API returned an error while fetching changelog.".to_string());
        }

        let files = body
            .pointer("/data/modFiles")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        Ok(build_nexus_changelog_markdown(
            &files,
            target_group_id,
            nexus.mod_uid.as_deref(),
            &current_ver,
        ))
    }
}

impl Default for BackendUpdater {
    fn default() -> Self {
        Self::new()
    }
}

fn normalize_changelog_locale(locale: &str) -> &str {
    match locale.trim() {
        "de" | "th" | "zh-CN" | "ja" | "pl" => locale.trim(),
        _ => "en",
    }
}

/// Fetches a raw changelog file trying GitHub first and falling back to GitLab.
/// When `fallback_to_en` is true and `lang != "en"`, also falls back to `en.md` across both hosts.
async fn fetch_remote_changelog_raw(
    lang: &str,
    user_agent: &str,
    fallback_to_en: bool,
) -> std::result::Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(CHANGELOG_FETCH_TIMEOUT)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    let mut langs = vec![lang];
    if fallback_to_en && lang != "en" {
        langs.push("en");
    }

    let cache_buster = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut last_err = "Failed to fetch changelog.".to_string();
    for target_lang in langs {
        for base in CHANGELOG_RAW_BASES {
            let url = format!("{base}/{target_lang}.md?t={cache_buster}");
            match client
                .get(&url)
                .header("User-Agent", user_agent)
                .header("Cache-Control", "no-cache")
                .header("Pragma", "no-cache")
                .send()
                .await
            {
                Ok(resp) if resp.status().is_success() => match resp.text().await {
                    Ok(text) if !text.trim().is_empty() => return Ok(text),
                    Ok(_) => {
                        last_err = format!("Changelog response from {url} was empty.");
                    }
                    Err(e) => {
                        last_err = format!("Failed to read changelog response: {e}");
                    }
                },
                Ok(resp) => {
                    last_err = format!(
                        "Failed to fetch changelog (HTTP {})",
                        resp.status().as_u16()
                    );
                }
                Err(e) => {
                    last_err = format!("Failed to fetch changelog: {e}");
                }
            }
        }
    }

    Err(last_err)
}

fn nexus_platform_key() -> &'static str {
    if cfg!(target_os = "windows") {
        "win"
    } else if cfg!(target_os = "macos") && cfg!(target_arch = "aarch64") {
        "mac-arm64"
    } else if cfg!(target_os = "macos") {
        "mac-x64"
    } else {
        "linux"
    }
}

fn extract_heading_version(heading_line: &str) -> Option<&str> {
    let rest = heading_line.trim().strip_prefix("##")?;
    let rest = rest.trim_start();
    if rest.is_empty() || rest.starts_with('#') {
        return None;
    }
    let cleaned = rest.trim_start_matches('[').trim_start_matches(['v', 'V']);
    let token = cleaned
        .split(|c: char| c.is_whitespace() || c == ']' || c == '(')
        .next()
        .unwrap_or("");
    if token.is_empty() {
        None
    } else {
        Some(token)
    }
}

/// Extracts the Markdown body of a single `## VERSION ...` section from a changelog file.
pub fn extract_changelog_section_for_version(raw: &str, target_version: &str) -> Option<String> {
    let normalized = raw.replace("\r\n", "\n");
    let mut collecting = false;
    let mut lines: Vec<&str> = Vec::new();

    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("## ") || trimmed.starts_with("##\t") {
            if collecting {
                break;
            }
            if let Some(ver) = extract_heading_version(trimmed) {
                if compare_versions(ver, target_version) == std::cmp::Ordering::Equal {
                    collecting = true;
                }
            }
        } else if collecting {
            lines.push(line);
        }
    }

    let body = lines.join("\n").trim().to_string();
    if body.is_empty() {
        None
    } else {
        Some(body)
    }
}

/// Filters a Markdown changelog so that only version sections `<= current_version` are kept.
pub fn filter_changelog_markdown(raw: &str, current_version: &str) -> String {
    let normalized = raw.replace("\r\n", "\n");
    let mut kept_sections: Vec<String> = Vec::new();
    let mut current_section_lines: Vec<&str> = Vec::new();
    let mut include_current = false;

    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("## ") || trimmed.starts_with("##\t") {
            if include_current && !current_section_lines.is_empty() {
                kept_sections.push(current_section_lines.join("\n").trim().to_string());
            }
            current_section_lines.clear();

            if let Some(ver) = extract_heading_version(trimmed) {
                include_current = !is_version_newer(ver, current_version);
            } else {
                include_current = true;
            }
            if include_current {
                current_section_lines.push(line);
            }
        } else if include_current {
            current_section_lines.push(line);
        }
    }

    if include_current && !current_section_lines.is_empty() {
        kept_sections.push(current_section_lines.join("\n").trim().to_string());
    }

    kept_sections.join("\n\n")
}

/// Builds a Markdown changelog from Nexus Mods `modFiles` entries belonging to `file_group_id`,
/// excluding any version newer than `current_version`.
fn build_nexus_changelog_markdown(
    files: &[Value],
    file_group_id: u64,
    mod_uid: Option<&str>,
    current_version: &str,
) -> String {
    let mut group_files: Vec<&Value> = files
        .iter()
        .filter(|file| {
            let matches_group =
                file.get("groupId").and_then(|v| v.as_u64()) == Some(file_group_id);
            let matches_uid = match mod_uid {
                Some(expected) => file
                    .get("modUid")
                    .and_then(|v| v.as_str())
                    .map(|u| u == expected)
                    .unwrap_or(true),
                None => true,
            };
            let ver = file
                .get("version")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or("");
            let not_newer = ver.is_empty() || !is_version_newer(ver, current_version);
            matches_group && matches_uid && not_newer
        })
        .collect();

    group_files.sort_by(|a, b| {
        let ver_a = a.get("version").and_then(|v| v.as_str()).unwrap_or("");
        let ver_b = b.get("version").and_then(|v| v.as_str()).unwrap_or("");
        compare_versions(ver_b, ver_a)
            .then_with(|| {
                let date_a = a.get("date").and_then(|v| v.as_u64()).unwrap_or(0);
                let date_b = b.get("date").and_then(|v| v.as_u64()).unwrap_or(0);
                date_b.cmp(&date_a)
            })
            .then_with(|| {
                let cat_a =
                    nexus_category_priority(a.get("category").and_then(|v| v.as_str()).unwrap_or(""));
                let cat_b =
                    nexus_category_priority(b.get("category").and_then(|v| v.as_str()).unwrap_or(""));
                cat_b.cmp(&cat_a)
            })
    });

    let mut seen_versions = std::collections::HashSet::new();
    let mut sections: Vec<String> = Vec::new();

    for file in group_files {
        let ver = file
            .get("version")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .unwrap_or("");
        if !ver.is_empty() && !seen_versions.insert(ver.to_string()) {
            continue;
        }

        let body = if let Some(arr) = file.get("changelogText").and_then(|v| v.as_array()) {
            let lines: Vec<&str> = arr
                .iter()
                .filter_map(|x| x.as_str().map(str::trim_end))
                .filter(|s| !s.trim().is_empty())
                .collect();
            if !lines.is_empty() {
                lines.join("\n")
            } else {
                file.get("description")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .unwrap_or("")
                    .to_string()
            }
        } else {
            file.get("description")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or("")
                .to_string()
        };

        if body.is_empty() {
            continue;
        }

        let date_suffix = file
            .get("date")
            .and_then(|v| v.as_i64())
            .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0))
            .map(|dt| format!(" ({})", dt.format("%d.%m.%Y")))
            .unwrap_or_default();

        let title = if ver.is_empty() {
            file.get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("Release")
        } else {
            ver
        };

        sections.push(format!("## {title}{date_suffix}\n\n{body}"));
    }

    sections.join("\n\n")
}

fn nexus_category_priority(category: &str) -> u8 {
    match category {
        "MAIN" => 4,
        "UPDATE" => 3,
        "OPTIONAL" => 2,
        "MISCELLANEOUS" => 1,
        _ => 0,
    }
}

fn select_latest_nexus_file_in_group<'a>(
    files: &'a [Value],
    file_group_id: u64,
    mod_uid: Option<&str>,
) -> Option<&'a Value> {
    let group_files: Vec<&Value> = files
        .iter()
        .filter(|file| {
            let matches_group = file.get("groupId").and_then(|v| v.as_u64()) == Some(file_group_id);
            let matches_uid = match mod_uid {
                Some(expected) => file
                    .get("modUid")
                    .and_then(|v| v.as_str())
                    .map(|u| u == expected)
                    .unwrap_or(true),
                None => true,
            };
            matches_group && matches_uid
        })
        .collect();

    if group_files.is_empty() {
        return None;
    }

    let active_files: Vec<&Value> = group_files
        .iter()
        .copied()
        .filter(|file| {
            let cat = file.get("category").and_then(|v| v.as_str()).unwrap_or("");
            cat != "ARCHIVED" && cat != "OLD_VERSION"
        })
        .collect();

    let mut candidates = if !active_files.is_empty() {
        active_files
    } else {
        group_files
    };

    candidates.sort_by(|a, b| {
        let cat_a = nexus_category_priority(a.get("category").and_then(|v| v.as_str()).unwrap_or(""));
        let cat_b = nexus_category_priority(b.get("category").and_then(|v| v.as_str()).unwrap_or(""));
        cat_b
            .cmp(&cat_a)
            .then_with(|| {
                let prim_a = a.get("primary").and_then(|v| v.as_u64()).unwrap_or(0);
                let prim_b = b.get("primary").and_then(|v| v.as_u64()).unwrap_or(0);
                prim_b.cmp(&prim_a)
            })
            .then_with(|| {
                let ver_a = a.get("version").and_then(|v| v.as_str()).unwrap_or("");
                let ver_b = b.get("version").and_then(|v| v.as_str()).unwrap_or("");
                compare_versions(ver_b, ver_a)
            })
            .then_with(|| {
                let date_a = a.get("date").and_then(|v| v.as_u64()).unwrap_or(0);
                let date_b = b.get("date").and_then(|v| v.as_u64()).unwrap_or(0);
                date_b.cmp(&date_a)
            })
    });

    candidates.into_iter().next()
}

fn format_nexus_file_changelog(file: &Value) -> String {
    if let Some(arr) = file.get("changelogText").and_then(|v| v.as_array()) {
        let lines: Vec<&str> = arr
            .iter()
            .filter_map(|x| x.as_str().map(str::trim))
            .filter(|s| !s.is_empty())
            .collect();
        if !lines.is_empty() {
            return lines.join("\n");
        }
    }

    if let Some(desc) = file
        .get("description")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return desc.to_string();
    }

    "A new version is available on Nexus Mods.".to_string()
}

pub fn parse_semver_lenient(input: &str) -> Option<Version> {
    let cleaned = input.trim().trim_start_matches(['v', 'V']);
    if let Ok(v) = Version::parse(cleaned) {
        return Some(v);
    }
    let parts = parse_numeric_version_parts(cleaned)?;
    let major = *parts.first()?;
    let minor = parts.get(1).copied().unwrap_or(0);
    let patch = parts.get(2).copied().unwrap_or(0);
    Some(Version::new(major, minor, patch))
}

fn parse_numeric_version_parts(input: &str) -> Option<Vec<u64>> {
    let cleaned = input.trim().trim_start_matches(['v', 'V']);
    let core = cleaned.split(['-', '+']).next().unwrap_or("");
    if core.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    for seg in core.split('.') {
        let num = seg.parse::<u64>().ok()?;
        parts.push(num);
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts)
    }
}

pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    match (parse_numeric_version_parts(a), parse_numeric_version_parts(b)) {
        (Some(pa), Some(pb)) => {
            let max_len = pa.len().max(pb.len());
            for i in 0..max_len {
                let va = pa.get(i).copied().unwrap_or(0);
                let vb = pb.get(i).copied().unwrap_or(0);
                match va.cmp(&vb) {
                    std::cmp::Ordering::Equal => continue,
                    ord => return ord,
                }
            }
            std::cmp::Ordering::Equal
        }
        _ => std::cmp::Ordering::Equal,
    }
}

pub fn is_version_newer(candidate: &str, current: &str) -> bool {
    compare_versions(candidate, current) == std::cmp::Ordering::Greater
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_four_part_versions_accurately() {
        assert!(!is_version_newer("3.0.0.0", "3.0.0.0"));
        assert!(!is_version_newer("3.0.0", "3.0.0.0"));
        assert!(!is_version_newer("2.3.9.1", "3.0.0.0"));
        assert!(is_version_newer("3.0.0.1", "3.0.0.0"));
        assert!(is_version_newer("2.3.9.2", "2.3.9.1"));
        assert!(!is_version_newer("invalid", "3.0.0.0"));
    }

    #[test]
    fn selects_only_matching_file_group() {
        let files = vec![
            json!({
                "fileId": 1,
                "groupId": 9999999,
                "modUid": "8375186227844",
                "version": "9.9.9.9",
                "category": "MAIN",
                "primary": 1,
                "date": 200
            }),
            json!({
                "fileId": 2,
                "groupId": 8567058,
                "modUid": "8375186227844",
                "version": "3.0.0.0",
                "category": "MAIN",
                "primary": 1,
                "date": 150
            }),
            json!({
                "fileId": 3,
                "groupId": 8567058,
                "modUid": "8375186227844",
                "version": "2.3.9.1",
                "category": "OLD_VERSION",
                "primary": 0,
                "date": 100
            }),
        ];

        let selected = select_latest_nexus_file_in_group(&files, 8567058, Some("8375186227844"))
            .expect("should match group 8567058");
        assert_eq!(selected.get("fileId").and_then(|v| v.as_u64()), Some(2));
        assert_eq!(selected.get("version").and_then(|v| v.as_str()), Some("3.0.0.0"));
    }

    #[test]
    fn filters_changelog_versions_newer_than_current() {
        let md = "\
## 4.0.0 (30.12.2026)

### Features

- Beta-only feature

## 3.5.0 (28.12.2026)

### Bug Fixes

- Stable fix

## 3.0.4

- Older change
";
        let filtered = filter_changelog_markdown(md, "3.5.0");
        assert!(!filtered.contains("4.0.0"));
        assert!(!filtered.contains("Beta-only feature"));
        assert!(filtered.contains("## 3.5.0 (28.12.2026)"));
        assert!(filtered.contains("### Bug Fixes"));
        assert!(filtered.contains("## 3.0.4"));

        let extracted = extract_changelog_section_for_version(md, "3.5.0")
            .expect("should extract 3.5.0 section");
        assert!(extracted.contains("### Bug Fixes"));
        assert!(extracted.contains("- Stable fix"));
        assert!(!extracted.contains("3.0.4"));
        assert!(!extracted.contains("4.0.0"));
    }

    #[test]
    fn builds_nexus_changelog_for_group_up_to_current_version() {
        let files = vec![
            json!({
                "fileId": 10,
                "groupId": 8710356,
                "modUid": "8375186227844",
                "version": "4.0.0.0",
                "category": "MAIN",
                "date": 1798500000,
                "changelogText": ["- Future release"]
            }),
            json!({
                "fileId": 9,
                "groupId": 8710356,
                "modUid": "8375186227844",
                "version": "3.0.0.0",
                "category": "MAIN",
                "date": 1798416000,
                "changelogText": ["### Features", "- Rewrite in Rust"]
            }),
            json!({
                "fileId": 8,
                "groupId": 9999999,
                "modUid": "8375186227844",
                "version": "2.9.0.0",
                "category": "MAIN",
                "date": 1798300000,
                "changelogText": ["- Wrong group"]
            }),
            json!({
                "fileId": 7,
                "groupId": 8710356,
                "modUid": "8375186227844",
                "version": "2.3.9.1",
                "category": "OLD_VERSION",
                "date": 1798200000,
                "changelogText": ["- Stability fix"]
            }),
        ];

        let md = build_nexus_changelog_markdown(&files, 8710356, Some("8375186227844"), "3.0.0.0");
        assert!(!md.contains("4.0.0.0"));
        assert!(!md.contains("Wrong group"));
        assert!(md.contains("## 3.0.0.0"));
        assert!(md.contains("Rewrite in Rust"));
        assert!(md.contains("## 2.3.9.1"));
        assert!(md.contains("Stability fix"));
    }
}
