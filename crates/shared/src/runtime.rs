use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OsType {
    Windows,
    Macos,
    Linux,
}

impl OsType {
    pub fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::Macos
        } else {
            Self::Linux
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::Macos => "macos",
            Self::Linux => "linux",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WineRuntimeSource {
    Native,
    NotProton,
    Proton,
    Crossover,
    Wine,
    Missing,
}

impl WineRuntimeSource {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::NotProton => "notproton",
            Self::Proton => "proton",
            Self::Crossover => "crossover",
            Self::Wine => "wine",
            Self::Missing => "missing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WineRuntimeInfo {
    pub path: Option<String>,
    pub source: WineRuntimeSource,
    pub label: String,
}

impl Default for WineRuntimeInfo {
    fn default() -> Self {
        if cfg!(target_os = "windows") {
            Self {
                path: None,
                source: WineRuntimeSource::Native,
                label: "Native Windows".to_string(),
            }
        } else {
            Self {
                path: None,
                source: WineRuntimeSource::Missing,
                label: "Not detected".to_string(),
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WineVerificationResult {
    pub valid: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentVersions {
    pub rust: Option<String>,
    pub gpui: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentInfo {
    pub app_name: String,
    pub app_version: String,
    pub arch: String,
    pub cpu_count: usize,
    pub cpu_model: Option<String>,
    pub endianness: String,
    pub free_memory_bytes: u64,
    pub total_memory_bytes: u64,
    pub is_packaged: bool,
    pub os_name: String,
    pub os_release: String,
    pub os_type: OsType,
    pub os_version: String,
    pub platform: String,
    pub versions: EnvironmentVersions,
}
