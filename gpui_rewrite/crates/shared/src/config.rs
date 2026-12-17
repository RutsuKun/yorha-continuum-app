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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    #[serde(default = "default_current_tab")]
    pub current_tab: String,
    #[serde(default)]
    pub game_path: Option<String>,
    #[serde(default)]
    pub wine_path: Option<String>,
    #[serde(default, rename = "run_all_mods")]
    pub run_all_mods: bool,
    #[serde(default = "default_instances_count")]
    pub game_instances_count: u8,
    #[serde(default)]
    pub installed: InstalledItems,
}

fn default_current_tab() -> String {
    default_tab_for_profile(&current_release_profile()).to_string()
}

fn default_instances_count() -> u8 {
    1
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            current_tab: default_current_tab(),
            game_path: None,
            wine_path: None,
            run_all_mods: false,
            game_instances_count: 1,
            installed: InstalledItems::default(),
        }
    }
}

impl AppConfig {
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
        self.game_instances_count = self.game_instances_count.clamp(1, 5);
    }
}
