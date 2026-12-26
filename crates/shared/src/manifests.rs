use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestTextTranslation {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub modal: Option<String>,
}

fn find_translation<'a>(
    translations: &'a HashMap<String, ManifestTextTranslation>,
    locale: &str,
) -> Option<&'a ManifestTextTranslation> {
    let trimmed = locale.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(exact) = translations.get(trimmed) {
        return Some(exact);
    }

    if let Some((_, matched)) = translations
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(trimmed))
    {
        return Some(matched);
    }

    let primary = trimmed.split(['-', '_']).next().unwrap_or(trimmed);
    if !primary.is_empty() {
        if let Some((_, matched)) = translations
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(primary))
        {
            return Some(matched);
        }
    }

    None
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|s| !s.trim().is_empty())
}

fn resolve_translation_field<'a, F>(
    translations: &'a HashMap<String, ManifestTextTranslation>,
    locale: &str,
    extract: F,
) -> Option<&'a str>
where
    F: Fn(&'a ManifestTextTranslation) -> Option<&'a str>,
{
    find_translation(translations, locale)
        .and_then(|t| non_empty(extract(t)))
        .or_else(|| {
            find_translation(translations, "en").and_then(|t| non_empty(extract(t)))
        })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModManifestAssetVideo {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub url: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub translations: HashMap<String, ManifestTextTranslation>,
}

impl ModManifestAssetVideo {
    pub fn localized_name(&self, locale: &str) -> &str {
        resolve_translation_field(&self.translations, locale, |t| t.name.as_deref())
            .unwrap_or(&self.name)
    }

    pub fn localized_description(&self, locale: &str) -> Option<&str> {
        resolve_translation_field(&self.translations, locale, |t| t.description.as_deref())
            .or_else(|| non_empty(self.description.as_deref()))
    }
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
        #[serde(default, deserialize_with = "deserialize_null_default")]
        name: String,
        link: String,
        #[serde(default, deserialize_with = "deserialize_null_default")]
        translations: HashMap<String, ManifestTextTranslation>,
    },
    Modal {
        #[serde(default, deserialize_with = "deserialize_null_default")]
        icon: String,
        #[serde(default, deserialize_with = "deserialize_null_default")]
        name: String,
        #[serde(default, deserialize_with = "deserialize_null_default")]
        modal: String,
        #[serde(default, deserialize_with = "deserialize_null_default")]
        translations: HashMap<String, ManifestTextTranslation>,
    },
}

impl ModManifestLink {
    pub fn localized_name(&self, locale: &str) -> &str {
        match self {
            Self::Link {
                name, translations, ..
            }
            | Self::Modal {
                name, translations, ..
            } => resolve_translation_field(translations, locale, |t| t.name.as_deref())
                .unwrap_or(name),
        }
    }

    pub fn localized_modal(&self, locale: &str) -> Option<&str> {
        match self {
            Self::Link { .. } => None,
            Self::Modal {
                modal,
                translations,
                ..
            } => Some(
                resolve_translation_field(translations, locale, |t| t.modal.as_deref())
                    .unwrap_or(modal),
            ),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModManifestVariation {
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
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
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub translations: HashMap<String, ManifestTextTranslation>,
}

impl ModManifestVariation {
    pub fn localized_name(&self, locale: &str) -> &str {
        resolve_translation_field(&self.translations, locale, |t| t.name.as_deref())
            .unwrap_or(&self.name)
    }

    pub fn localized_description(&self, locale: &str) -> &str {
        resolve_translation_field(&self.translations, locale, |t| t.description.as_deref())
            .unwrap_or(&self.description)
    }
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
    #[serde(default, deserialize_with = "deserialize_null_default")]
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
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub translations: HashMap<String, ManifestTextTranslation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamsModManifest {
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub hidden: bool,
    #[serde(default, deserialize_with = "deserialize_null_default")]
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
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub translations: HashMap<String, ManifestTextTranslation>,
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
        self.localized_name("en")
    }

    pub fn localized_name(&self, locale: &str) -> &str {
        match self {
            Self::Classic(m) => {
                resolve_translation_field(&m.translations, locale, |t| t.name.as_deref())
                    .unwrap_or(&m.name)
            }
            Self::Nams(m) => {
                resolve_translation_field(&m.translations, locale, |t| t.name.as_deref())
                    .unwrap_or(&m.name)
            }
        }
    }

    pub fn description(&self) -> &str {
        self.localized_description("en")
    }

    pub fn localized_description(&self, locale: &str) -> &str {
        match self {
            Self::Classic(m) => {
                resolve_translation_field(&m.translations, locale, |t| t.description.as_deref())
                    .unwrap_or(&m.description)
            }
            Self::Nams(m) => {
                resolve_translation_field(&m.translations, locale, |t| t.description.as_deref())
                    .unwrap_or(&m.description)
            }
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_manifest_without_translations_falls_back_to_base_fields() {
        let json = r#"{
            "type": "nams-mod",
            "id": "test-mod",
            "hidden": false,
            "name": "Test Mod",
            "description": "English description",
            "launcher": "nams-launcher",
            "folder": "test_mod"
        }"#;
        let raw: RawManifest = serde_json::from_str(json).expect("should deserialize");
        let RawManifest::NamsMod(m) = raw else {
            panic!("expected nams-mod");
        };
        let playable = PlayableModManifest::Nams(m);
        assert_eq!(playable.localized_name("pl"), "Test Mod");
        assert_eq!(playable.localized_description("de"), "English description");
    }

    #[test]
    fn manifest_translations_resolve_exact_case_and_primary_subtag() {
        let json = r#"{
            "type": "mod",
            "id": "nao-pvp",
            "hidden": false,
            "name": "Duels & Battle Royale",
            "description": "English description",
            "file": "mp-client.dll",
            "translations": {
                "pl": {
                    "name": "Pojedynki i Battle Royale",
                    "description": "Polski opis"
                },
                "zh-CN": {
                    "name": "决斗与大逃杀"
                }
            },
            "links": [
                {
                    "type": "modal",
                    "icon": "info-square-rounded",
                    "name": "About Mod",
                    "modal": "<span>About</span>",
                    "translations": {
                        "pl": {
                            "name": "O modzie",
                            "modal": "<span>O modzie</span>"
                        }
                    }
                }
            ],
            "variations": [
                {
                    "id": "nao-pvp",
                    "name": "Stable",
                    "description": null,
                    "default": true,
                    "launcher": "nams-launcher",
                    "translations": {
                        "pl": {
                            "name": "Stabilna"
                        }
                    }
                }
            ]
        }"#;
        let raw: RawManifest = serde_json::from_str(json).expect("should deserialize");
        let RawManifest::Mod(m) = raw else {
            panic!("expected mod");
        };
        let playable = PlayableModManifest::Classic(m);
        assert_eq!(playable.localized_name("pl"), "Pojedynki i Battle Royale");
        assert_eq!(playable.localized_name("pl-PL"), "Pojedynki i Battle Royale");
        assert_eq!(playable.localized_name("zh-cn"), "决斗与大逃杀");
        assert_eq!(playable.localized_description("zh-CN"), "English description");
        assert_eq!(playable.localized_name("fr"), "Duels & Battle Royale");
        assert_eq!(playable.links()[0].localized_name("pl"), "O modzie");
        assert_eq!(
            playable.links()[0].localized_modal("pl"),
            Some("<span>O modzie</span>")
        );
        assert_eq!(
            playable.links()[0].localized_modal("en"),
            Some("<span>About</span>")
        );
        assert_eq!(
            playable.default_variation().unwrap().localized_name("pl"),
            "Stabilna"
        );
    }

    #[test]
    fn manifest_translations_prefer_en_over_legacy_base_and_support_missing_base_fields() {
        let json = r#"{
            "type": "mod",
            "id": "nao-pvp",
            "hidden": false,
            "name": "Legacy Name",
            "description": "Legacy description",
            "file": "mp-client.dll",
            "assets": {
                "videos": [
                    {
                        "type": "youtube",
                        "url": "https://www.youtube.com/embed/example",
                        "translations": {
                            "en": {
                                "name": "Showcase",
                                "description": "English video description"
                            },
                            "pl": {
                                "name": "Prezentacja"
                            }
                        }
                    }
                ]
            },
            "translations": {
                "en": {
                    "name": "Duels & Battle Royale",
                    "description": "English translated description"
                },
                "pl": {
                    "name": "Pojedynki i Battle Royale"
                }
            },
            "links": [
                {
                    "type": "modal",
                    "icon": "info-square-rounded",
                    "modal": "<span>Legacy HTML</span>",
                    "translations": {
                        "en": {
                            "name": "About Mod",
                            "modal": "**Markdown** modal"
                        }
                    }
                }
            ],
            "variations": [
                {
                    "id": "nao-pvp",
                    "default": true,
                    "launcher": "nams-launcher",
                    "translations": {
                        "en": {
                            "name": "Stable"
                        }
                    }
                }
            ]
        }"#;
        let raw: RawManifest = serde_json::from_str(json).expect("should deserialize");
        let RawManifest::Mod(m) = raw else {
            panic!("expected mod");
        };
        let playable = PlayableModManifest::Classic(m);
        // `en` takes precedence over legacy base fields
        assert_eq!(playable.name(), "Duels & Battle Royale");
        assert_eq!(playable.description(), "English translated description");
        assert_eq!(playable.localized_name("en"), "Duels & Battle Royale");
        assert_eq!(playable.localized_name("en-US"), "Duels & Battle Royale");
        // Missing field in target locale falls back to `en` before legacy base
        assert_eq!(
            playable.localized_description("pl"),
            "English translated description"
        );
        // Unsupported locale falls back to `en` before legacy base
        assert_eq!(playable.localized_name("fr"), "Duels & Battle Royale");
        assert_eq!(
            playable.links()[0].localized_name("fr"),
            "About Mod"
        );
        assert_eq!(
            playable.links()[0].localized_modal("en"),
            Some("**Markdown** modal")
        );
        assert_eq!(
            playable.links()[0].localized_modal("fr"),
            Some("**Markdown** modal")
        );
        assert_eq!(
            playable.default_variation().unwrap().localized_name("fr"),
            "Stable"
        );
        assert_eq!(playable.assets().videos[0].localized_name("pl"), "Prezentacja");
        assert_eq!(
            playable.assets().videos[0].localized_description("pl"),
            Some("English video description")
        );
        assert_eq!(playable.assets().videos[0].localized_name("fr"), "Showcase");
    }
}
