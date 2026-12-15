use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModManifestAssetVideo {
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub url: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModManifestAssets {
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default)]
    pub background_image: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub videos: Vec<ModManifestAssetVideo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ModManifestLink {
    Link {
        #[serde(default, deserialize_with = "deserialize_null_default")]
        icon: String,
        name: String,
        link: String,
    },
    Modal {
        #[serde(default, deserialize_with = "deserialize_null_default")]
        icon: String,
        name: String,
        modal: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModManifestVariation {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub description: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub default: bool,
    pub launcher: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub news: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub updates: String,
    #[serde(default)]
    pub release: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherManifest {
    pub id: String,
    pub file: String,
    pub release: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModManifest {
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub hidden: bool,
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub description: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub assets: ModManifestAssets,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub links: Vec<ModManifestLink>,
    pub file: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub variations: Vec<ModManifestVariation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamsModManifest {
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub hidden: bool,
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub description: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub assets: ModManifestAssets,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub links: Vec<ModManifestLink>,
    pub launcher: String,
    pub folder: String,
    #[serde(
        default,
        rename = "required_mods",
        deserialize_with = "deserialize_null_default"
    )]
    pub required_mods: Vec<String>,
    #[serde(default)]
    pub news: Option<String>,
    #[serde(default)]
    pub updates: Option<String>,
    #[serde(default)]
    pub release: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RawManifest {
    #[serde(rename = "launcher")]
    Launcher(LauncherManifest),
    #[serde(rename = "mod")]
    Mod(ModManifest),
    #[serde(rename = "nams-mod")]
    NamsMod(NamsModManifest),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlayableModManifest {
    Classic(ModManifest),
    Nams(NamsModManifest),
}

impl PlayableModManifest {
    pub fn id(&self) -> &str {
        match self {
            Self::Classic(m) => &m.id,
            Self::Nams(m) => &m.id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Classic(m) => &m.name,
            Self::Nams(m) => &m.name,
        }
    }

    pub fn description(&self) -> &str {
        match self {
            Self::Classic(m) => &m.description,
            Self::Nams(m) => &m.description,
        }
    }

    pub fn hidden(&self) -> bool {
        match self {
            Self::Classic(m) => m.hidden,
            Self::Nams(m) => m.hidden,
        }
    }

    pub fn assets(&self) -> &ModManifestAssets {
        match self {
            Self::Classic(m) => &m.assets,
            Self::Nams(m) => &m.assets,
        }
    }

    pub fn links(&self) -> &[ModManifestLink] {
        match self {
            Self::Classic(m) => &m.links,
            Self::Nams(m) => &m.links,
        }
    }

    pub fn default_variation(&self) -> Option<&ModManifestVariation> {
        match self {
            Self::Classic(m) => m
                .variations
                .iter()
                .find(|v| v.default)
                .or_else(|| m.variations.first()),
            Self::Nams(_) => None,
        }
    }

    pub fn launcher_id(&self, variation_id: Option<&str>) -> Option<&str> {
        match self {
            Self::Classic(m) => {
                let var = variation_id
                    .and_then(|id| m.variations.iter().find(|v| v.id == id))
                    .or_else(|| self.default_variation());
                var.map(|v| v.launcher.as_str())
            }
            Self::Nams(m) => Some(m.launcher.as_str()),
        }
    }

    pub fn is_coming_soon(&self, variation_id: Option<&str>) -> bool {
        match self {
            Self::Classic(m) => {
                let var = variation_id
                    .and_then(|id| m.variations.iter().find(|v| v.id == id))
                    .or_else(|| self.default_variation());
                var.map(|v| v.release.is_none() || v.url.is_none())
                    .unwrap_or(true)
            }
            Self::Nams(m) => m.release.is_none() || m.url.is_none(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestRelease {
    pub version: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub size: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub checksum: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NexusBundledItem {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub file: String,
    #[serde(default)]
    pub variation_id: Option<String>,
    pub release: ManifestRelease,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NexusBundledManifest {
    pub generated_at: String,
    pub items: HashMap<String, NexusBundledItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestCatalog {
    pub mods: Vec<PlayableModManifest>,
    pub launchers: Vec<LauncherManifest>,
}
