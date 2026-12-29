use crate::release_profiles::{current_release_profile, default_tab_for_profile};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledMod {
    pub id: String,
    pub variation: Option<String>,
    pub version: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledItems {
    #[serde(default)]
    pub launchers: Vec<InstalledMod>,
    #[serde(default)]
    pub mods: Vec<InstalledMod>,
}

pub const DEFAULT_LANGUAGE: &str = "system";

pub const SUPPORTED_LANGUAGES: &[&str] = &["system", "en", "de", "th", "zh-CN", "ja", "pl"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    #[serde(default = "default_current_tab")]
    pub current_tab: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub game_path: Option<String>,
    #[serde(default)]
    pub wine_path: Option<String>,
    #[serde(default, rename = "run_all_mods")]
    pub run_all_mods: bool,
    #[serde(default = "default_instances_count")]
    pub game_instances_count: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animations_enabled: Option<bool>,
    #[serde(default)]
    pub installed: InstalledItems,
}

fn default_current_tab() -> String {
    default_tab_for_profile(&current_release_profile()).to_string()
}

fn default_language() -> String {
    DEFAULT_LANGUAGE.to_string()
}

fn default_instances_count() -> u8 {
    1
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            current_tab: default_current_tab(),
            language: default_language(),
            game_path: None,
            wine_path: None,
            run_all_mods: false,
            game_instances_count: 1,
            animations_enabled: None,
            installed: InstalledItems::default(),
        }
    }
}

impl AppConfig {
    /// Returns whether animations are effectively enabled, falling back to the
    /// OS-level preference when the user has not explicitly overridden it.
    pub fn effective_animations_enabled(&self, system_enabled: bool) -> bool {
        self.animations_enabled.unwrap_or(system_enabled)
    }

    pub fn normalize(&mut self, is_nexus: bool) {
        if is_nexus && self.current_tab != "mod-nao-pvp" && self.current_tab != "settings" {
            self.current_tab = "mod-nao-pvp".to_string();
        }
        if self.current_tab.trim().is_empty() {
            self.current_tab = if is_nexus {
                "mod-nao-pvp".to_string()
            } else {
                "browse".to_string()
            };
        }
        if self
            .game_path
            .as_deref()
            .is_some_and(|p| p.trim().is_empty())
        {
            self.game_path = None;
        }
        if self
            .wine_path
            .as_deref()
            .is_some_and(|p| p.trim().is_empty())
        {
            self.wine_path = None;
        }
        let lang = self.language.trim();
        self.language = match lang {
            "system" | "en" | "de" | "th" | "zh-CN" | "ja" | "pl" => lang.to_string(),
            "zh" | "zh-cn" | "zh_CN" | "zh-Hans" | "zh-hans" => "zh-CN".to_string(),
            "en-US" | "en-GB" | "en_US" | "en_GB" => "en".to_string(),
            "de-DE" | "de_DE" | "de-AT" | "de-CH" => "de".to_string(),
            "th-TH" | "th_TH" => "th".to_string(),
            "ja-JP" | "ja_JP" => "ja".to_string(),
            "pl-PL" | "pl_PL" => "pl".to_string(),
            _ => DEFAULT_LANGUAGE.to_string(),
        };
        self.game_instances_count = self.game_instances_count.clamp(1, 5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animations_enabled_defaults_to_system_and_persists_override() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.animations_enabled, None);
        assert!(cfg.effective_animations_enabled(true));
        assert!(!cfg.effective_animations_enabled(false));

        cfg.animations_enabled = Some(true);
        assert!(cfg.effective_animations_enabled(false));

        cfg.animations_enabled = Some(false);
        assert!(!cfg.effective_animations_enabled(true));

        let json = serde_json::to_string(&cfg).unwrap();
        let parsed: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.animations_enabled, Some(false));
    }
}
