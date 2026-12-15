use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const RELEASE_PROFILES_JSON: &str = include_str!("../../../../release-profiles.json");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppDistribution {
    Standard,
    Nexus,
}

impl Default for AppDistribution {
    fn default() -> Self {
        Self::Standard
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NexusModsConfig {
    pub version: Option<String>,
    pub game_domain: String,
    pub game_id: u64,
    pub mod_id: u64,
    pub mod_uid: Option<String>,
    pub file_group_id: Option<u64>,
    #[serde(default)]
    pub file_group_ids: HashMap<String, Option<u64>>,
    pub mod_page_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseProfile {
    pub channel: String,
    #[serde(default)]
    pub distribution: AppDistribution,
    pub app_id: String,
    pub app_name: String,
    pub product_name: String,
    pub app_data_directory: String,
    pub electron_app_data_directory: String,
    pub update_url: String,
    pub api_graphql_endpoint: String,
    pub artifact_prefix: String,
    pub icon_directory: String,
    pub snap_store_app_id: Option<String>,
    pub snap_store_url: Option<String>,
    pub flatpak_id: Option<String>,
    pub flatpak_url: Option<String>,
    pub nexus_mods: Option<NexusModsConfig>,
}

impl ReleaseProfile {
    pub fn is_nexus_build(&self) -> bool {
        self.distribution == AppDistribution::Nexus
    }

    pub fn resolved_update_url(&self) -> String {
        self.update_url.replace("{platform}", current_platform_slug())
    }

    pub fn effective_version(&self) -> String {
        if self.is_nexus_build() {
            if let Ok(v) = std::env::var("NEXUS_APP_VERSION") {
                if !v.trim().is_empty() {
                    return v;
                }
            }
            if let Some(v) = self.nexus_mods.as_ref().and_then(|n| n.version.clone()) {
                return v;
            }
        }
        option_env!("APP_VERSION")
            .unwrap_or(APP_VERSION)
            .to_string()
    }
}

pub fn current_platform_slug() -> &'static str {
    if cfg!(target_os = "windows") {
        "win"
    } else if cfg!(target_os = "macos") {
        "mac"
    } else {
        "linux"
    }
}

pub fn current_channel() -> String {
    if let Ok(ch) = std::env::var("APP_RELEASE_CHANNEL") {
        if !ch.trim().is_empty() {
            return ch;
        }
    }
    if let Some(ch) = option_env!("APP_RELEASE_CHANNEL") {
        if !ch.is_empty() {
            return ch.to_string();
        }
    }
    if cfg!(debug_assertions) {
        "dev".to_string()
    } else {
        "stable".to_string()
    }
}

pub fn all_release_profiles() -> Vec<ReleaseProfile> {
    serde_json::from_str(RELEASE_PROFILES_JSON).expect("release-profiles.json must be valid JSON")
}

pub fn current_release_profile() -> ReleaseProfile {
    let channel = current_channel();
    let profiles = all_release_profiles();
    profiles
        .into_iter()
        .find(|p| p.channel == channel)
        .unwrap_or_else(|| {
            all_release_profiles()
                .into_iter()
                .next()
                .expect("at least one release profile must exist")
        })
}

pub fn is_nexus_mods_build() -> bool {
    current_release_profile().is_nexus_build()
}

pub fn default_tab_for_profile(profile: &ReleaseProfile) -> &'static str {
    if profile.is_nexus_build() {
        "mod-nao-pvp"
    } else {
        "browse"
    }
}

pub fn logto_endpoint() -> String {
    if let Ok(v) = std::env::var("VITE_LOGTO_ENDPOINT") {
        if !v.trim().is_empty() {
            return v;
        }
    }
    if let Some(v) = option_env!("VITE_LOGTO_ENDPOINT") {
        if !v.is_empty() {
            return v.to_string();
        }
    }
    if current_channel() == "dev" {
        "https://n259sh.logto.app/".to_string()
    } else {
        "https://tbnf2e.logto.app/".to_string()
    }
}

pub fn logto_app_id() -> String {
    if let Ok(v) = std::env::var("VITE_LOGTO_APP_ID") {
        if !v.trim().is_empty() {
            return v;
        }
    }
    if let Some(v) = option_env!("VITE_LOGTO_APP_ID") {
        if !v.is_empty() {
            return v.to_string();
        }
    }
    if current_channel() == "dev" {
        "yesgxxbm1mv338rlxjmdv".to_string()
    } else {
        "ox1qalwhl2bbs03p6i7jz".to_string()
    }
}
