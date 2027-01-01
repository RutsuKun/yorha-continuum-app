use crate::config_store::{cache_dir, downloads_dir};
use crate::logging::logs_dir;
use crate::platform::{app_data_dir, get_environment_info, home_dir};
use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "windows"))]
use sysinfo::System;
use yc_shared::{
    current_release_profile, redact_launcher_args, AppConfig, ManifestCatalog, WineRuntimeInfo,
    WineRuntimeSource,
};

// Known NieR:Automata Steam executable fingerprints (matching yp_launcher_new/game_probe.rs)
const LEGACY_WINDOWS7_SIZE: u64 = 17_786_752;
const WINDOWS10_SIZE: u64 = 17_837_952;
const STEAM_2026_SIZE: u64 = 17_601_536;
const STEAM_2026_SIGNED_SIZE: u64 = 17_613_568;
const STEAM_2021_TIME_DATE_STAMP: u32 = 0x60d3_a8d2;
const STEAM_2026_TIME_DATE_STAMP: u32 = 0x6ac8_9519;
const WOLF_LIMIT_BREAK_SHA256: &str =
    "c9904a39e448d6cb3c98c28a90159cf9314753b0cfea5ceb4e76a12d3308a355";
const PE_SIGNATURE: u32 = 0x0000_4550;
const NT_HEADER_OFFSET: usize = 0x3c;
const PE_HEADER_BYTES: usize = 0x1000;

const CORE_DATA_ARCHIVES: [&str; 17] = [
    "data000.cpk",
    "data001.cpk",
    "data002.cpk",
    "data003.cpk",
    "data004.cpk",
    "data005.cpk",
    "data006.cpk",
    "data008.cpk",
    "data009.cpk",
    "data010.cpk",
    "data012.cpk",
    "data013.cpk",
    "data014.cpk",
    "data015.cpk",
    "data016.cpk",
    "data018.cpk",
    "data019.cpk",
];

const VANILLA_DATA_ROOT_FILES: [&str; 27] = [
    "data000.cpk",
    "data001.cpk",
    "data002.cpk",
    "data003.cpk",
    "data004.cpk",
    "data005.cpk",
    "data006.cpk",
    "data007.cpk",
    "data008.cpk",
    "data009.cpk",
    "data010.cpk",
    "data011.cpk",
    "data012.cpk",
    "data013.cpk",
    "data014.cpk",
    "data015.cpk",
    "data016.cpk",
    "data017.cpk",
    "data018.cpk",
    "data019.cpk",
    "data100.cpk",
    "data101.cpk",
    "data102.cpk",
    "data103.cpk",
    "data105.cpk",
    "data107.cpk",
    "data108.cpk",
];

const VANILLA_GAME_ROOT_ENTRIES: [&str; 11] = [
    "data",
    "wallpaper",
    "redist",
    "logs",
    "nams",
    "nierautomata.exe",
    "nierautomatacompat.exe",
    "latest_buildinfo.properties",
    "steam_api64.dll",
    "installscript.vdf",
    "steam_appid.txt",
];

const PROXY_DLL_NAMES: [&str; 12] = [
    "d3d9.dll",
    "d3d10.dll",
    "d3d11.dll",
    "d3d12.dll",
    "dxgi.dll",
    "dinput8.dll",
    "xinput1_3.dll",
    "xinput1_4.dll",
    "xinput9_1_0.dll",
    "winmm.dll",
    "version.dll",
    "dsound.dll",
];

const SECTION_RULE: &str =
    "========================================================================";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum NamsModKind {
    Native,
    Data,
    Mixed,
    Unknown,
}

impl NamsModKind {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Data => "data",
            Self::Mixed => "mixed",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone)]
struct ScannedModConflict {
    other_mod_id: String,
    kind_label: &'static str,
    detail: String,
}

#[derive(Debug, Clone)]
struct ScannedNamsMod {
    id: String,
    display_name: String,
    version: Option<String>,
    author: Option<String>,
    nams_min_version: Option<String>,
    requires: Vec<String>,
    requires_plugins: Vec<String>,
    replaces: Vec<String>,
    requires_missing: Vec<String>,
    installed_at: Option<String>,
    kind: NamsModKind,
    disabled: bool,
    data_dirs: Vec<String>,
    player_models: Vec<(String, String)>,
    has_bundled_assets: bool,
    conflicts: Vec<ScannedModConflict>,
}

impl ScannedNamsMod {
    fn has_warnings(&self) -> bool {
        !self.conflicts.is_empty() || !self.requires_missing.is_empty()
    }
}

#[derive(Debug, Clone)]
struct ScannedTexturePack {
    name: String,
    source: &'static str,
    dds_count: usize,
    disabled: bool,
}

fn push_section_banner(lines: &mut Vec<String>, title: &str) {
    lines.push(String::new());
    lines.push(SECTION_RULE.to_string());
    lines.push(title.to_string());
    lines.push(SECTION_RULE.to_string());
}

fn player_model_label(stem: &str) -> &'static str {
    match stem.to_ascii_lowercase().as_str() {
        "pl0000" => "2B",
        "pl000d" => "2B (No Skirt)",
        "pl000f" => "2B (DLC)",
        "pl0100" => "9S",
        "pl010d" => "9S (No Shorts)",
        "pl010f" => "9S (DLC)",
        "pl0200" => "A2",
        "pl020d" => "A2 (Short Hair)",
        "pl020f" => "A2 (DLC)",
        "pl0300" => "Flight Unit (2B)",
        "pl0400" => "Flight Unit (9S)",
        "pl0500" => "Devola",
        "pl0600" => "Popola",
        "pl0700" => "Pascal",
        "pl0800" => "Operator",
        "pl0900" => "Commander",
        "pl1000" => "Adam",
        "pl1100" => "Eve",
        "pl1200" => "Emil",
        _ => "Player model",
    }
}

fn parse_toml_string_val(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        Some(trimmed[1..trimmed.len() - 1].to_string())
    } else if !trimmed.is_empty() {
        Some(trimmed.to_string())
    } else {
        None
    }
}

fn parse_toml_string_array(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    let inner = trimmed
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(trimmed);
    inner
        .split(',')
        .filter_map(|part| {
            let s = parse_toml_string_val(part)?;
            if s.is_empty() { None } else { Some(s) }
        })
        .collect()
}

fn parse_disabled_prefixes(path: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with('[') {
            continue;
        }
        // Extract quoted string items from lines like `disabled = ["mods/creeper"]` or `"mods/creeper",`
        let mut rest = t;
        while let Some(start) = rest.find('"') {
            let after = &rest[start + 1..];
            if let Some(end) = after.find('"') {
                let item = after[..end].trim();
                if !item.is_empty() && item != "disabled" && item != "prefixes" {
                    out.push(item.replace('\\', "/"));
                }
                rest = &after[end + 1..];
            } else {
                break;
            }
        }
    }
    out
}

fn matches_disabled_prefix(prefixes: &[String], rel_path: &str) -> bool {
    let norm = rel_path.replace('\\', "/").to_ascii_lowercase();
    let norm_no_mods = norm.strip_prefix("mods/").unwrap_or(&norm);
    prefixes.iter().any(|p| {
        let pl = p.trim_end_matches('/').to_ascii_lowercase();
        let pl_no_mods = pl.strip_prefix("mods/").unwrap_or(&pl);
        norm == pl
            || norm.starts_with(&format!("{pl}/"))
            || norm_no_mods == pl_no_mods
            || norm_no_mods.starts_with(&format!("{pl_no_mods}/"))
    })
}

fn collect_relative_files(base: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_relative_files(base, &p, out);
        } else if p.is_file() {
            if let Ok(rel) = p.strip_prefix(base) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

fn count_dds_files(dir: &Path) -> usize {
    let mut count = 0usize;
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            count += count_dds_files(&p);
        } else if p
            .extension()
            .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("dds"))
        {
            count += 1;
        }
    }
    count
}

fn scan_nams_mods_detailed(
    nams_dir: &Path,
    disabled_prefixes: &[String],
) -> (Vec<ScannedNamsMod>, Vec<String>) {
    let mods_dir = nams_dir.join("mods");
    let mut mods: Vec<ScannedNamsMod> = Vec::new();
    let mut hidden_folders: Vec<String> = Vec::new();
    let mut data_file_owners: BTreeMap<String, Vec<String>> = BTreeMap::new();

    let Ok(entries) = fs::read_dir(&mods_dir) else {
        return (mods, hidden_folders);
    };

    let mut mod_paths: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| (e.file_name().to_string_lossy().to_string(), e.path()))
        .collect();
    mod_paths.sort_by_key(|(name, _)| name.to_ascii_lowercase());

    for (id, mod_path) in mod_paths {
        if id.starts_with('_') {
            hidden_folders.push(id.clone());
            continue;
        }

        let disabled = matches_disabled_prefix(disabled_prefixes, &format!("mods/{id}"));

        // Parse metadata from mod.toml or manifest.toml if present
        let mut display_name = id.clone();
        let mut version: Option<String> = None;
        let mut author: Option<String> = None;
        let mut nams_min_version: Option<String> = None;
        let mut requires: Vec<String> = Vec::new();
        let mut requires_plugins: Vec<String> = Vec::new();
        let mut replaces: Vec<String> = Vec::new();

        for meta_file in ["mod.toml", "manifest.toml", "nams_mod.toml"] {
            let mf = mod_path.join(meta_file);
            if let Ok(txt) = fs::read_to_string(&mf) {
                for line in txt.lines() {
                    let t = line.trim();
                    if t.is_empty() || t.starts_with('#') || t.starts_with('[') {
                        continue;
                    }
                    if let Some((k, v)) = t.split_once('=') {
                        let key = k.trim().to_ascii_lowercase();
                        match key.as_str() {
                            "name" | "display_name" => {
                                if let Some(s) = parse_toml_string_val(v) {
                                    display_name = s;
                                }
                            }
                            "version" => version = parse_toml_string_val(v),
                            "author" => author = parse_toml_string_val(v),
                            "nams_min_version" => nams_min_version = parse_toml_string_val(v),
                            "requires" => requires = parse_toml_string_array(v),
                            "requires_plugins" => requires_plugins = parse_toml_string_array(v),
                            "replaces" => replaces = parse_toml_string_array(v),
                            _ => {}
                        }
                    }
                }
                break;
            }
        }

        let installed_at = fs::metadata(&mod_path)
            .and_then(|m| m.modified())
            .ok()
            .map(|st| {
                let dt: DateTime<Utc> = st.into();
                dt.format("%Y-%m-%dT%H:%M:%SZ").to_string()
            });

        // Inspect data/ directory
        let data_path = mod_path.join("data");
        let mut data_dirs: Vec<String> = Vec::new();
        let mut player_models: Vec<(String, String)> = Vec::new();
        let mut has_data = false;

        if data_path.is_dir() {
            let mut rel_files = Vec::new();
            collect_relative_files(&mod_path, &data_path, &mut rel_files);
            if !rel_files.is_empty() {
                has_data = true;
            }
            if !disabled {
                for rel in rel_files {
                    data_file_owners
                        .entry(rel.to_ascii_lowercase())
                        .or_default()
                        .push(id.clone());
                }
            }

            if let Ok(d_entries) = fs::read_dir(&data_path) {
                for de in d_entries.flatten() {
                    if de.path().is_dir() {
                        data_dirs.push(de.file_name().to_string_lossy().to_string());
                    }
                }
            }
            data_dirs.sort_by_key(|s| s.to_ascii_lowercase());

            let pl_dir = data_path.join("pl");
            if let Ok(pl_entries) = fs::read_dir(&pl_dir) {
                for pe in pl_entries.flatten() {
                    let p = pe.path();
                    if p.is_file()
                        && p.extension()
                            .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("dat"))
                    {
                        let fname = pe.file_name().to_string_lossy().to_string();
                        let label =
                            player_model_label(fname.split('.').next().unwrap_or("")).to_string();
                        player_models.push((fname, label));
                    }
                }
            }
            player_models.sort_by_key(|(f, _)| f.to_ascii_lowercase());
        }

        // Detect native mod markers (mod.toml, scripts/, items/, weapons/, quests/, plugins/, *.rb, *.dll)
        let has_native = ["scripts", "items", "weapons", "outfits", "quests", "plugins", "entities", "patches"]
            .iter()
            .any(|d| mod_path.join(d).is_dir())
            || fs::read_dir(&mod_path)
                .ok()
                .map(|rd| {
                    rd.flatten().any(|e| {
                        let p = e.path();
                        p.is_file()
                            && p.extension().is_some_and(|ext| {
                                let el = ext.to_string_lossy().to_ascii_lowercase();
                                el == "rb" || el == "dll"
                            })
                    })
                })
                .unwrap_or(false)
            || (!has_data && mod_path.join("mod.toml").is_file());

        let kind = match (has_native, has_data) {
            (true, true) => NamsModKind::Mixed,
            (true, false) => NamsModKind::Native,
            (false, true) => NamsModKind::Data,
            (false, false) => NamsModKind::Unknown,
        };

        let has_bundled_assets = mod_path.join("textures").is_dir()
            || mod_path.join("inject").join("textures").is_dir()
            || mod_path.join("movie").is_dir()
            || mod_path.join("cutscenes").is_dir();

        mods.push(ScannedNamsMod {
            id,
            display_name,
            version,
            author,
            nams_min_version,
            requires,
            requires_plugins,
            replaces,
            requires_missing: Vec::new(),
            installed_at,
            kind,
            disabled,
            data_dirs,
            player_models,
            has_bundled_assets,
            conflicts: Vec::new(),
        });
    }

    // Check missing requires
    let installed_ids: BTreeSet<String> = mods
        .iter()
        .filter(|m| !m.disabled)
        .map(|m| m.id.to_ascii_lowercase())
        .collect();
    for m in &mut mods {
        if !m.disabled {
            for req in &m.requires {
                if !installed_ids.contains(&req.to_ascii_lowercase()) {
                    m.requires_missing.push(req.clone());
                }
            }
        }
    }

    // Populate overlapping data file conflicts
    for (rel_path, owners) in &data_file_owners {
        if owners.len() < 2 {
            continue;
        }
        for m in &mut mods {
            if owners.contains(&m.id) {
                for other in owners {
                    if other != &m.id {
                        m.conflicts.push(ScannedModConflict {
                            other_mod_id: other.clone(),
                            kind_label: "overlapping data file",
                            detail: rel_path.clone(),
                        });
                    }
                }
            }
        }
    }

    (mods, hidden_folders)
}

fn scan_texture_packs_detailed(
    game_dir: &Path,
    nams_dir: &Path,
    disabled_prefixes: &[String],
) -> Vec<ScannedTexturePack> {
    let mut packs = Vec::new();
    let sources: [(&'static str, PathBuf, &'static str); 3] = [
        ("nams", nams_dir.join("inject").join("textures"), "inject/textures"),
        ("nams", nams_dir.join("inject_textures"), "inject_textures"),
        (
            "SK_Res",
            game_dir
                .join("SK_Res")
                .join("inject")
                .join("textures")
                .join("NieRAutomata.exe"),
            "SK_Res",
        ),
    ];

    for (source, dir, rel_prefix) in sources {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut dirs: Vec<(String, PathBuf)> = entries
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| (e.file_name().to_string_lossy().to_string(), e.path()))
            .collect();
        dirs.sort_by_key(|(n, _)| n.to_ascii_lowercase());
        for (name, path) in dirs {
            let dds_count = count_dds_files(&path);
            let disabled =
                matches_disabled_prefix(disabled_prefixes, &format!("{rel_prefix}/{name}"));
            packs.push(ScannedTexturePack {
                name,
                source,
                dds_count,
                disabled,
            });
        }
    }
    packs
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DiagnosticLevel {
    Error,
    Warning,
    Info,
}

impl DiagnosticLevel {
    pub fn tag(&self) -> &'static str {
        match self {
            Self::Error => "[ERROR]",
            Self::Warning => "[WARN]",
            Self::Info => "[INFO]",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticFinding {
    pub level: DiagnosticLevel,
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TroubleshootingReport {
    pub generated_at: String,
    pub game_build_label: String,
    pub game_build_ok: bool,
    pub steam_files_ok: bool,
    pub steam_running: bool,
    pub has_dlc: bool,
    pub permissions_ok: bool,
    pub reshade_status: String,
    pub migoto_status: String,
    pub nams_mods_count: usize,
    pub hidden_mod_folders: Vec<String>,
    pub loose_data_files: Vec<String>,
    pub proxy_dlls: Vec<String>,
    pub findings: Vec<DiagnosticFinding>,
    pub summary_text: String,
    pub cache_bytes: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ClearCacheResult {
    pub removed_files: usize,
    pub freed_bytes: u64,
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let end = at.checked_add(4)?;
    let slice: [u8; 4] = bytes.get(at..end)?.try_into().ok()?;
    Some(u32::from_le_bytes(slice))
}

fn pe_time_date_stamp(path: &Path) -> Option<u32> {
    let file = File::open(path).ok()?;
    let mut header = Vec::with_capacity(PE_HEADER_BYTES);
    file.take(PE_HEADER_BYTES as u64).read_to_end(&mut header).ok()?;
    if header.len() < 2 || header[0] != 0x4d || header[1] != 0x5a {
        return None;
    }
    let nt = usize::try_from(u32_at(&header, NT_HEADER_OFFSET)?).ok()?;
    if u32_at(&header, nt)? != PE_SIGNATURE {
        return None;
    }
    u32_at(&header, nt.checked_add(8)?)
}

fn sha256_file_hex(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Some(digest.iter().map(|b| format!("{b:02x}")).collect())
}

fn check_dir_writable(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    let probe = dir.join(".yorha-perm-check.tmp");
    match File::create(&probe) {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn is_steam_running() -> bool {
    #[cfg(target_os = "windows")]
    {
        // Steam maintains its active PID in HKCU\Software\Valve\Steam\ActiveProcess\pid (0 when closed).
        // Reading this avoids calling CreateToolhelp32Snapshot / Process32FirstW.
        crate::platform::win_reg::read_reg_dword(
            crate::platform::win_reg::HKEY_CURRENT_USER,
            "Software\\Valve\\Steam\\ActiveProcess",
            "pid",
            0,
        )
        .is_some_and(|pid| pid > 0)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let mut sys = System::new();
        sys.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::All,
            true,
            sysinfo::ProcessRefreshKind::nothing(),
        );
        sys.processes().values().any(|p| {
            let name = p.name().to_string_lossy().to_ascii_lowercase();
            name == "steam.exe" || name == "steam" || name == "steam_osx"
        })
    }
}

pub fn dir_size_bytes(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }
    let mut total = 0u64;
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if let Ok(meta) = fs::symlink_metadata(&p) {
            if meta.is_dir() {
                total = total.saturating_add(dir_size_bytes(&p));
            } else if meta.is_file() {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

pub fn current_cache_size_bytes() -> u64 {
    dir_size_bytes(&cache_dir()).saturating_add(dir_size_bytes(&downloads_dir()))
}

pub fn clear_cache() -> ClearCacheResult {
    let mut result = ClearCacheResult::default();
    for dir in [cache_dir(), downloads_dir()] {
        if !dir.exists() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if let Ok(meta) = fs::symlink_metadata(&p) {
                    if meta.is_dir() {
                        let size = dir_size_bytes(&p);
                        if fs::remove_dir_all(&p).is_ok() {
                            result.freed_bytes = result.freed_bytes.saturating_add(size);
                            result.removed_files += 1;
                        }
                    } else if meta.is_file() {
                        let size = meta.len();
                        if fs::remove_file(&p).is_ok() {
                            result.freed_bytes = result.freed_bytes.saturating_add(size);
                            result.removed_files += 1;
                        }
                    }
                }
            }
        }
    }
    result
}

pub fn redact_paths(text: &str) -> String {
    let home = home_dir().to_string_lossy().to_string();
    if home.len() > 2 {
        text.replace(&home, "~")
    } else {
        text.to_string()
    }
}

pub fn collect_diagnostics(
    config: &AppConfig,
    catalog: &ManifestCatalog,
    wine_runtime: &WineRuntimeInfo,
) -> TroubleshootingReport {
    let mut findings: Vec<DiagnosticFinding> = Vec::new();
    let mut add = |level: DiagnosticLevel, category: &str, msg: String| {
        findings.push(DiagnosticFinding {
            level,
            category: category.to_string(),
            message: msg,
        });
    };

    let generated_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let env_info = get_environment_info();
    let profile = current_release_profile();
    let steam_running = is_steam_running();
    let cache_bytes = current_cache_size_bytes();

    if !steam_running {
        add(
            DiagnosticLevel::Warning,
            "Steam",
            "Steam does not appear to be running. NAMS requires the Steam client to launch NieR:Automata.".to_string(),
        );
    }

    let app_dir = app_data_dir();
    let app_dir_writable = check_dir_writable(&app_dir);
    if !app_dir_writable {
        add(
            DiagnosticLevel::Error,
            "Permissions",
            format!(
                "Launcher data folder is not writable: {}",
                redact_paths(&app_dir.to_string_lossy())
            ),
        );
    }

    // Check installed launcher files exist
    let mut missing_launcher_files = Vec::new();
    for inst in &config.installed.launchers {
        if let Some(lm) = catalog.launchers.iter().find(|l| l.id == inst.id) {
            let full = app_dir.join(&lm.file);
            if !full.is_file() {
                missing_launcher_files.push(lm.file.clone());
            }
        }
    }
    if !missing_launcher_files.is_empty() {
        add(
            DiagnosticLevel::Error,
            "Launcher",
            format!(
                "Installed launcher files missing ({}): antivirus quarantine? Reinstall the mod or restore from quarantine.",
                missing_launcher_files.join(", ")
            ),
        );
    }

    let mut game_build_label = "Not configured".to_string();
    let mut game_build_ok = false;
    let mut exe_size_bytes: Option<u64> = None;
    let mut exe_stamp: Option<u32> = None;
    let mut steam_manifest_build_id: Option<String> = None;
    let mut steam_files_ok = false;
    let mut has_dlc = false;
    let mut permissions_ok = app_dir_writable;
    let mut reshade_status = "Not installed".to_string();
    let mut migoto_status = "Not installed".to_string();
    let mut nams_mods_count = 0usize;
    let mut scanned_nams_mods: Vec<ScannedNamsMod> = Vec::new();
    let mut scanned_texture_packs: Vec<ScannedTexturePack> = Vec::new();
    let mut thirdparty_game_dlls: Vec<String> = Vec::new();
    let mut thirdparty_graphic_dlls: Vec<String> = Vec::new();
    let mut game_root_extras: Vec<String> = Vec::new();
    let mut disabled_mods_entries: Vec<String> = Vec::new();
    let mut hidden_mod_folders = Vec::new();
    let mut loose_data_files = Vec::new();
    let mut proxy_dlls = Vec::new();
    let mut nams_config_summary: Vec<String> = Vec::new();

    if let Some(game_exe_str) = config.game_path.as_deref().filter(|s| !s.trim().is_empty()) {
        let game_exe = Path::new(game_exe_str);
        let game_dir = game_exe.parent();

        // 1. Executable & Windows build diagnostics
        if !game_exe.is_file() {
            game_build_label = "Missing".to_string();
            add(
                DiagnosticLevel::Error,
                "Game Build",
                "NieRAutomata.exe was not found at the configured game path.".to_string(),
            );
        } else {
            let exe_size = fs::metadata(game_exe).map(|m| m.len()).unwrap_or(0);
            let stamp = pe_time_date_stamp(game_exe);
            exe_size_bytes = Some(exe_size);
            exe_stamp = stamp;

            if exe_size == LEGACY_WINDOWS7_SIZE {
                game_build_label = "Legacy Windows 7/8 (Unsupported)".to_string();
                add(
                    DiagnosticLevel::Error,
                    "Game Build",
                    "NieRAutomata.exe is the legacy Windows 7/8 build. NAMS requires the Windows 10/11 Steam build: switch to Proton Experimental (on Linux/macOS), delete NieRAutomata.exe, and verify game files in Steam.".to_string(),
                );
            } else if exe_size == WINDOWS10_SIZE && stamp == Some(STEAM_2021_TIME_DATE_STAMP) {
                game_build_label = "Steam 2021 (Windows 10/11)".to_string();
                game_build_ok = true;
            } else if exe_size == STEAM_2026_SIZE && stamp == Some(STEAM_2026_TIME_DATE_STAMP) {
                game_build_label = "Steam 2026-11".to_string();
                game_build_ok = true;
            } else if exe_size == STEAM_2026_SIGNED_SIZE && stamp == Some(STEAM_2026_TIME_DATE_STAMP) {
                game_build_label = "Steam 2026-11 (signed)".to_string();
                game_build_ok = true;
            } else if stamp == Some(STEAM_2021_TIME_DATE_STAMP)
                || stamp == Some(STEAM_2026_TIME_DATE_STAMP)
            {
                let sha = sha256_file_hex(game_exe);
                let is_wlb = sha.as_deref() == Some(WOLF_LIMIT_BREAK_SHA256);
                game_build_label = if is_wlb {
                    "Modified (Wolf Limit Break)".to_string()
                } else {
                    "Modified Steam Executable".to_string()
                };
                add(
                    DiagnosticLevel::Error,
                    "Game Build",
                    format!(
                        "NieRAutomata.exe has a known Steam PE timestamp but unexpected file size ({exe_size} bytes){}. Verify game files in Steam.",
                        if is_wlb { " (Wolf Limit Break detected)" } else { "" }
                    ),
                );
            } else if stamp.is_some_and(|s| s > STEAM_2026_TIME_DATE_STAMP) {
                game_build_label = "Newer Unknown Steam Build".to_string();
                add(
                    DiagnosticLevel::Warning,
                    "Game Build",
                    "NieRAutomata.exe appears to be newer than the builds this launcher knows about. Check for launcher/mod updates.".to_string(),
                );
            } else {
                game_build_label = format!("Unknown ({exe_size} bytes)");
                add(
                    DiagnosticLevel::Error,
                    "Game Build",
                    format!(
                        "NieRAutomata.exe is not a recognized Steam build (size {exe_size} bytes). Verify game files in Steam."
                    ),
                );
            }
        }

        if let Some(dir) = game_dir {
            // 2. Permissions check
            let game_writable = check_dir_writable(dir);
            if !game_writable {
                permissions_ok = false;
                add(
                    DiagnosticLevel::Error,
                    "Permissions",
                    "Game folder is not writable. Check folder permissions, read-only attributes, or antivirus Controlled Folder Access.".to_string(),
                );
            }
            let nams_dir = dir.join("nams");
            if nams_dir.is_dir() && !check_dir_writable(&nams_dir) {
                permissions_ok = false;
                add(
                    DiagnosticLevel::Error,
                    "Permissions",
                    "The game's nams/ folder is not writable.".to_string(),
                );
            }

            // 3. Steam files & core game archives
            let mut missing_steam: Vec<String> = Vec::new();
            if !dir.join("steam_api64.dll").is_file() {
                missing_steam.push("steam_api64.dll".to_string());
            }
            let data_dir = dir.join("data");
            if !data_dir.is_dir() {
                missing_steam.push("data/".to_string());
            } else {
                let missing_cpks: Vec<&str> = CORE_DATA_ARCHIVES
                    .iter()
                    .copied()
                    .filter(|f| !data_dir.join(f).is_file())
                    .collect();
                if !missing_cpks.is_empty() {
                    if missing_cpks.len() <= 4 {
                        for f in missing_cpks {
                            missing_steam.push(format!("data/{f}"));
                        }
                    } else {
                        missing_steam.push(format!("{} core data/*.cpk archives", missing_cpks.len()));
                    }
                }
                has_dlc = data_dir.join("data100.cpk").is_file();

                // Loose non-vanilla files dropped into data/
                if let Ok(entries) = fs::read_dir(&data_dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_file() {
                            let name = entry.file_name().to_string_lossy().to_string();
                            if !VANILLA_DATA_ROOT_FILES.contains(&name.to_ascii_lowercase().as_str()) {
                                loose_data_files.push(name);
                            }
                        }
                    }
                }
                loose_data_files.sort();
                if !loose_data_files.is_empty() {
                    let preview: Vec<String> = loose_data_files.iter().take(4).cloned().collect();
                    add(
                        DiagnosticLevel::Warning,
                        "Game Files",
                        format!(
                            "{} loose non-vanilla file(s) found in data/ ({}). NAMS mods belong in nams/mods.",
                            loose_data_files.len(),
                            preview.join(", ")
                        ),
                    );
                }
            }

            // Check Steam appmanifest_524220.acf if inside a steamapps/common folder
            if let Some(common_dir) = dir.parent() {
                if common_dir
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("common"))
                {
                    if let Some(steamapps_dir) = common_dir.parent() {
                        let acf = steamapps_dir.join("appmanifest_524220.acf");
                        if !acf.is_file() {
                            missing_steam.push("steamapps/appmanifest_524220.acf".to_string());
                        } else if let Ok(acf_text) = fs::read_to_string(&acf) {
                            for line in acf_text.lines() {
                                let trimmed = line.trim();
                                if trimmed.to_ascii_lowercase().starts_with("\"buildid\"") {
                                    let parts: Vec<&str> = trimmed.split('"').collect();
                                    if parts.len() >= 4 {
                                        steam_manifest_build_id = Some(parts[3].to_string());
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if missing_steam.is_empty() {
                steam_files_ok = true;
            } else {
                add(
                    DiagnosticLevel::Error,
                    "Steam Files",
                    format!(
                        "Missing Steam/game files: {}. Verify integrity of game files in Steam.",
                        missing_steam.join(", ")
                    ),
                );
            }

            // 4. Proxy DLLs, extra root files & Special K in game root
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let lower = name.to_ascii_lowercase();
                    if PROXY_DLL_NAMES.contains(&lower.as_str()) {
                        proxy_dlls.push(name.clone());
                    }
                    if !VANILLA_GAME_ROOT_ENTRIES.contains(&lower.as_str()) {
                        if entry.path().is_dir() {
                            game_root_extras.push(format!("{name}/"));
                        } else {
                            game_root_extras.push(name);
                        }
                    }
                }
            }
            proxy_dlls.sort();
            game_root_extras.sort_by_key(|s| s.to_ascii_lowercase());
            let has_sk_dir = dir.join("SK_Res").is_dir();
            let has_dinput8 = proxy_dlls
                .iter()
                .any(|d| d.eq_ignore_ascii_case("dinput8.dll"));
            if has_sk_dir && has_dinput8 {
                add(
                    DiagnosticLevel::Info,
                    "Third Party",
                    "Special K (dinput8.dll + SK_Res) detected in game folder. Special K does not run under NAMS; NAMS loads SK_Res textures directly.".to_string(),
                );
            }
            let other_proxies: Vec<&String> = proxy_dlls
                .iter()
                .filter(|d| !(has_sk_dir && d.eq_ignore_ascii_case("dinput8.dll")))
                .collect();
            if !other_proxies.is_empty() {
                let joined = other_proxies
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                add(
                    DiagnosticLevel::Warning,
                    "Third Party",
                    format!(
                        "Proxy DLL(s) in game root ({joined}) are not loaded by NAMS. Install graphic/game DLL mods under nams/thirdparty/."
                    ),
                );
            }

            // 5. ReShade & 3DMigoto inspection
            let thirdparty_dir = nams_dir.join("thirdparty");
            let reshade_dir = thirdparty_dir.join("reshade");
            let legacy_reshade = dir.join("reshade");
            let reshade_ini = dir.join("ReShade.ini");
            let has_reshade = reshade_dir.is_dir() || legacy_reshade.is_dir() || reshade_ini.is_file();
            if has_reshade {
                let d3d_compiler =
                    reshade_dir.join("d3dcompiler_47.dll").is_file() || dir.join("d3dcompiler_47.dll").is_file();
                reshade_status = if reshade_dir.is_dir() {
                    "Installed (nams/thirdparty/reshade)".to_string()
                } else {
                    "Detected in game root".to_string()
                };
                if !d3d_compiler && wine_runtime.source != WineRuntimeSource::Native {
                    add(
                        DiagnosticLevel::Warning,
                        "Third Party",
                        "ReShade detected but d3dcompiler_47.dll is missing; shaders may fail to compile under Wine/Proton.".to_string(),
                    );
                }
            }

            let migoto_dir = thirdparty_dir.join("3dmigoto");
            let migoto_ini = if migoto_dir.join("d3dx.ini").is_file() {
                Some(migoto_dir.join("d3dx.ini"))
            } else if dir.join("d3dx.ini").is_file() {
                Some(dir.join("d3dx.ini"))
            } else {
                None
            };
            if let Some(ini_path) = migoto_ini {
                migoto_status = "Installed".to_string();
                if let Ok(ini_text) = fs::read_to_string(&ini_path) {
                    let target_ok = ini_text.lines().any(|line| {
                        let l = line.trim().to_ascii_lowercase();
                        l.starts_with("target") && l.contains("nams.exe")
                    });
                    if !target_ok {
                        migoto_status = "Installed (target != NAMS.exe)".to_string();
                        add(
                            DiagnosticLevel::Warning,
                            "Third Party",
                            "3DMigoto d3dx.ini [Loader] target does not appear to point to NAMS.exe.".to_string(),
                        );
                    }
                }
            }

            // 6. NAMS third-party DLLs, mods folder, texture packs & nams.toml settings
            for (sub, dst) in [
                ("game", &mut thirdparty_game_dlls),
                ("graphic", &mut thirdparty_graphic_dlls),
            ] {
                if let Ok(entries) = fs::read_dir(thirdparty_dir.join(sub)) {
                    for entry in entries.flatten() {
                        if entry.path().is_file() {
                            dst.push(entry.file_name().to_string_lossy().to_string());
                        }
                    }
                }
                dst.sort();
            }

            disabled_mods_entries = parse_disabled_prefixes(&nams_dir.join("disabled_mods.toml"));
            let (mods_found, hidden_found) =
                scan_nams_mods_detailed(&nams_dir, &disabled_mods_entries);
            nams_mods_count = mods_found.len();
            scanned_nams_mods = mods_found;
            hidden_mod_folders = hidden_found;
            scanned_texture_packs =
                scan_texture_packs_detailed(dir, &nams_dir, &disabled_mods_entries);

            for m in &scanned_nams_mods {
                if !m.requires_missing.is_empty() {
                    add(
                        DiagnosticLevel::Warning,
                        "Mods",
                        format!(
                            "Mod {} needs missing mod(s): {}.",
                            m.id,
                            m.requires_missing.join(", ")
                        ),
                    );
                }
            }
            if !hidden_mod_folders.is_empty() {
                add(
                    DiagnosticLevel::Info,
                    "Mods",
                    format!(
                        "{} mod folder(s) in nams/mods start with '_' ({}).",
                        hidden_mod_folders.len(),
                        hidden_mod_folders.join(", ")
                    ),
                );
            }

            let nams_toml = nams_dir.join("nams.toml");
            if let Ok(toml_text) = fs::read_to_string(&nams_toml) {
                for line in toml_text.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
                        continue;
                    }
                    nams_config_summary.push(trimmed.to_string());
                    let lower = trimmed.to_ascii_lowercase();
                    if lower.starts_with("disable_plugin_loading") && lower.contains("true") {
                        add(
                            DiagnosticLevel::Warning,
                            "NAMS Config",
                            "disable_plugin_loading = true in nams.toml: plugins are disabled.".to_string(),
                        );
                    }
                    if lower.starts_with("disable_texture_injection") && lower.contains("true") {
                        add(
                            DiagnosticLevel::Info,
                            "NAMS Config",
                            "disable_texture_injection = true in nams.toml.".to_string(),
                        );
                    }
                }
            }
        }
    } else {
        add(
            DiagnosticLevel::Error,
            "Game Path",
            "No NieR:Automata executable path is configured. Set it in Settings.".to_string(),
        );
    }

    // Non-Windows Wine/Proton check
    #[cfg(not(target_os = "windows"))]
    {
        let has_wine = config
            .wine_path
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .is_some()
            || wine_runtime
                .path
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .is_some();
        if !has_wine {
            add(
                DiagnosticLevel::Error,
                "Runtime",
                "No Proton, Wine, or CrossOver runtime configured. Set a runtime in Settings.".to_string(),
            );
        }
    }

    findings.sort_by_key(|f| f.level);

    // Collect log files & recent WARN/ERROR lines from launcher logs (newest first)
    let mut log_file_summaries: Vec<String> = Vec::new();
    let mut recent_log_issues: Vec<String> = Vec::new();
    let ldir = logs_dir();
    if let Ok(entries) = fs::read_dir(&ldir) {
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort_by(|a, b| {
            let a_mod = fs::metadata(a)
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            let b_mod = fs::metadata(b)
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            b_mod.cmp(&a_mod).then_with(|| b.cmp(a))
        });
        for p in paths {
            if p.is_file() {
                let name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let size = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                log_file_summaries.push(format!("{name} ({size} bytes)"));
                if name.ends_with(".log") {
                    if let Ok(content) = fs::read_to_string(&p) {
                        for line in content.lines().rev() {
                            if (line.contains("[ERROR]") || line.contains("[WARN]"))
                                && recent_log_issues.len() < 12
                            {
                                recent_log_issues.push(format!("[{name}] {}", line.trim()));
                            }
                        }
                    }
                }
            }
        }
    }
    recent_log_issues.reverse();

    // Build detailed multi-section Diagnostics Report (matching yp_launcher_new style, paths redacted)
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("{} Diagnostics Report", profile.app_name));
    lines.push(format!("Generated: {generated_at}"));

    lines.push(String::new());
    lines.push("== Findings ==".to_string());
    if findings.is_empty() {
        lines.push("  None (all checks passed)".to_string());
    } else {
        for f in &findings {
            lines.push(format!("  {} [{}] {}", f.level.tag(), f.category, f.message));
        }
    }

    lines.push(String::new());
    lines.push("== System & Launcher ==".to_string());
    lines.push(format!(
        "  Launcher: v{} (channel: {}, {})",
        profile.effective_version(),
        profile.channel,
        if env_info.is_packaged {
            "packaged"
        } else {
            "development"
        }
    ));
    lines.push(format!(
        "  OS: {} {} ({})",
        env_info.os_name,
        if env_info.os_version.is_empty() {
            &env_info.os_release
        } else {
            &env_info.os_version
        },
        env_info.arch
    ));
    lines.push(format!(
        "  CPU: {} ({} logical cores)",
        env_info.cpu_model.as_deref().unwrap_or("Unknown"),
        env_info.cpu_count
    ));
    lines.push(format!(
        "  Memory: {:.1} GB total / {:.1} GB free",
        env_info.total_memory_bytes as f64 / (1024.0 * 1024.0 * 1024.0),
        env_info.free_memory_bytes as f64 / (1024.0 * 1024.0 * 1024.0)
    ));
    lines.push(format!(
        "  App Data: {} (writable: {app_dir_writable})",
        redact_paths(&app_dir.to_string_lossy())
    ));
    lines.push(format!(
        "  Cache Size: {:.2} MB",
        cache_bytes as f64 / (1024.0 * 1024.0)
    ));
    if wine_runtime.source != WineRuntimeSource::Native {
        lines.push(format!(
            "  Compat Runtime: {} ({}) path={}",
            wine_runtime.label,
            wine_runtime.source.label(),
            wine_runtime
                .path
                .as_deref()
                .map(redact_paths)
                .unwrap_or_else(|| "none".to_string())
        ));
    }

    lines.push(String::new());
    lines.push("== Game Identity & Steam ==".to_string());
    lines.push(format!(
        "  Game Path: {}",
        config
            .game_path
            .as_deref()
            .map(redact_paths)
            .unwrap_or_else(|| "Not configured".to_string())
    ));
    lines.push(format!(
        "  Build: {game_build_label} (supported: {game_build_ok})"
    ));
    if let Some(sz) = exe_size_bytes {
        let stamp_hex = exe_stamp
            .map(|s| format!("0x{s:08x}"))
            .unwrap_or_else(|| "?".to_string());
        lines.push(format!("  Exe Size: {sz} bytes | PE TimeDateStamp: {stamp_hex}"));
    }
    if let Some(bid) = &steam_manifest_build_id {
        lines.push(format!("  Steam Manifest Build ID: {bid}"));
    }
    lines.push(format!(
        "  Steam Files OK: {steam_files_ok} | DLC (data100.cpk): {has_dlc} | Steam Running: {steam_running} | Permissions OK: {permissions_ok}"
    ));

    lines.push(String::new());
    lines.push("== Game Folder & Extra Files ==".to_string());
    lines.push(format!(
        "  Loose files in data/: {}",
        if loose_data_files.is_empty() {
            "none".to_string()
        } else {
            loose_data_files.join(", ")
        }
    ));
    lines.push(format!(
        "  Extra game root entries ({}): {}",
        game_root_extras.len(),
        if game_root_extras.is_empty() {
            "none".to_string()
        } else {
            game_root_extras
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        }
    ));
    lines.push(format!(
        "  Proxy DLLs in game root: {}",
        if proxy_dlls.is_empty() {
            "none".to_string()
        } else {
            proxy_dlls.join(", ")
        }
    ));

    lines.push(String::new());
    lines.push("== Installed Launcher Mods & Binaries ==".to_string());
    if config.installed.mods.is_empty() {
        lines.push("  Installed Mods: none".to_string());
    } else {
        for m in &config.installed.mods {
            let name = catalog
                .mods
                .iter()
                .find(|c| c.id() == m.id)
                .map(|c| c.name())
                .unwrap_or(m.id.as_str());
            match &m.variation {
                Some(v) => lines.push(format!("  - {name} ({}) v{} [variation: {v}]", m.id, m.version)),
                None => lines.push(format!("  - {name} ({}) v{}", m.id, m.version)),
            }
        }
    }
    if config.installed.launchers.is_empty() {
        lines.push("  Installed Launchers: none".to_string());
    } else {
        for l in &config.installed.launchers {
            let file_status = catalog
                .launchers
                .iter()
                .find(|c| c.id == l.id)
                .map(|c| {
                    if app_dir.join(&c.file).is_file() {
                        format!("{} (present)", c.file)
                    } else {
                        format!("{} (MISSING)", c.file)
                    }
                })
                .unwrap_or_else(|| "unknown binary".to_string());
            lines.push(format!("  - {} v{} [{}]", l.id, l.version, file_status));
        }
    }

    // Detailed NAMS Installed Mods section (yp_launcher_new format)
    push_section_banner(&mut lines, &format!("Installed mods ({})", scanned_nams_mods.len()));
    if !scanned_nams_mods.is_empty() {
        let mut by_kind: BTreeMap<NamsModKind, usize> = BTreeMap::new();
        for m in &scanned_nams_mods {
            *by_kind.entry(m.kind).or_default() += 1;
        }
        let totals: Vec<String> = by_kind
            .iter()
            .map(|(k, c)| format!("{}={c}", k.as_str()))
            .collect();
        let with_warnings = scanned_nams_mods.iter().filter(|m| m.has_warnings()).count();
        let with_bundles = scanned_nams_mods
            .iter()
            .filter(|m| m.has_bundled_assets)
            .count();
        let disabled_count = scanned_nams_mods.iter().filter(|m| m.disabled).count();
        lines.push(format!("Totals by kind: {}", totals.join(", ")));
        lines.push(format!(
            "With warnings: {with_warnings}   With bundled assets: {with_bundles}   Disabled prefixes affecting mods: {disabled_count}"
        ));
        lines.push(String::new());
    } else {
        lines.push("(none)".to_string());
    }

    if !hidden_mod_folders.is_empty() {
        lines.push(format!(
            "Hidden \"_\" folders (NAMS still loads them): {}",
            hidden_mod_folders.join(", ")
        ));
        lines.push(String::new());
    }

    for m in &scanned_nams_mods {
        let state_tag = if m.disabled { "[DISABLED]" } else { "[enabled]" };
        let ver_suffix = m
            .version
            .as_deref()
            .map(|v| format!("  v{v}"))
            .unwrap_or_default();
        let warn_suffix = if m.has_warnings() {
            "  !! warnings"
        } else {
            ""
        };
        lines.push(format!(
            "- {}  {}  [{}]{}{}",
            m.id,
            state_tag,
            m.kind.as_str(),
            ver_suffix,
            warn_suffix
        ));

        let show_details = m.has_warnings()
            || !m.disabled
                && (!m.data_dirs.is_empty()
                    || !m.player_models.is_empty()
                    || m.author.is_some()
                    || m.display_name != m.id);
        if show_details {
            if !m.display_name.is_empty() && m.display_name != m.id {
                lines.push(format!("    name:     {}", m.display_name));
            }
            if let Some(ts) = &m.installed_at {
                lines.push(format!("    installed: {ts}"));
            }
            if let Some(author) = &m.author {
                lines.push(format!("    author:   {author}"));
            }
            if let Some(min_v) = &m.nams_min_version {
                lines.push(format!("    NAMS min version: {min_v}"));
            }
            if !m.requires.is_empty() {
                lines.push(format!("    requires mods:    {}", m.requires.join(", ")));
            }
            if !m.requires_plugins.is_empty() {
                lines.push(format!(
                    "    requires plugins: {}",
                    m.requires_plugins.join(", ")
                ));
            }
            if !m.replaces.is_empty() {
                lines.push(format!("    replaces:         {}", m.replaces.join(", ")));
            }
            if !m.requires_missing.is_empty() {
                lines.push(format!(
                    "    !! missing requires: {}",
                    m.requires_missing.join(", ")
                ));
            }
            if !m.data_dirs.is_empty() {
                lines.push(format!("    data dirs: {}", m.data_dirs.join(", ")));
            }
            if !m.player_models.is_empty() {
                lines.push("    player models:".to_string());
                for (fname, label) in &m.player_models {
                    lines.push(format!("      - {fname}  ->  {label}"));
                }
            }
            if !m.conflicts.is_empty() {
                lines.push(format!("    conflicts ({}):", m.conflicts.len()));
                for c in &m.conflicts {
                    lines.push(format!(
                        "      - vs {} [{}] {}",
                        c.other_mod_id, c.kind_label, c.detail
                    ));
                }
            }
        }
    }

    push_section_banner(
        &mut lines,
        &format!("Disabled mod prefixes ({})", disabled_mods_entries.len()),
    );
    if disabled_mods_entries.is_empty() {
        lines.push("(none)".to_string());
    } else {
        for entry in &disabled_mods_entries {
            lines.push(format!("- {entry}"));
        }
    }

    push_section_banner(
        &mut lines,
        &format!("Texture packs ({})", scanned_texture_packs.len()),
    );
    if scanned_texture_packs.is_empty() {
        lines.push("(none)".to_string());
    } else {
        for pack in &scanned_texture_packs {
            let state = if pack.disabled {
                "disabled (disabled_mods.toml)"
            } else {
                "enabled"
            };
            lines.push(format!(
                "- {}  [{}]  {state}  {} dds",
                pack.name, pack.source, pack.dds_count
            ));
        }
    }

    lines.push(String::new());
    lines.push("== Third Party (ReShade / 3DMigoto / DLLs) ==".to_string());
    lines.push(format!("  ReShade: {reshade_status}"));
    lines.push(format!("  3DMigoto: {migoto_status}"));
    lines.push(format!(
        "  nams/thirdparty/game DLLs: {}",
        if thirdparty_game_dlls.is_empty() {
            "none".to_string()
        } else {
            thirdparty_game_dlls.join(", ")
        }
    ));
    lines.push(format!(
        "  nams/thirdparty/graphic DLLs: {}",
        if thirdparty_graphic_dlls.is_empty() {
            "none".to_string()
        } else {
            thirdparty_graphic_dlls.join(", ")
        }
    ));

    lines.push(String::new());
    lines.push("== Settings & NAMS Config ==".to_string());
    lines.push(format!(
        "  Launcher: run_all_mods={} | game_instances_count={} | current_tab={}",
        config.run_all_mods, config.game_instances_count, config.current_tab
    ));
    if nams_config_summary.is_empty() {
        lines.push("  nams.toml: not found or empty".to_string());
    } else {
        lines.push("  nams.toml:".to_string());
        for entry in &nams_config_summary {
            lines.push(format!("    {entry}"));
        }
    }

    lines.push(String::new());
    lines.push("== Logs & Recent Issues ==".to_string());
    lines.push(format!(
        "  Log files: {}",
        if log_file_summaries.is_empty() {
            "none".to_string()
        } else {
            log_file_summaries.join(", ")
        }
    ));
    if recent_log_issues.is_empty() {
        lines.push("  Recent WARN/ERROR lines: none".to_string());
    } else {
        lines.push("  Recent WARN/ERROR lines:".to_string());
        for line in &recent_log_issues {
            lines.push(format!("    {line}"));
        }
    }

    let summary_text = redact_paths(&lines.join("\n"));

    TroubleshootingReport {
        generated_at,
        game_build_label,
        game_build_ok,
        steam_files_ok,
        steam_running,
        has_dlc,
        permissions_ok,
        reshade_status,
        migoto_status,
        nams_mods_count,
        hidden_mod_folders,
        loose_data_files,
        proxy_dlls,
        findings,
        summary_text,
        cache_bytes,
    }
}

fn quote_arg(arg: &str) -> String {
    if arg.is_empty()
        || arg
            .chars()
            .any(|c| c.is_whitespace() || c == '"' || c == '\'' || c == '(' || c == ')')
    {
        format!("\"{}\"", arg.replace('"', "\\\""))
    } else {
        arg.to_string()
    }
}

/// Builds a copy-pasteable manual launch command matching `run_game()`.
pub fn build_manual_launch_command(
    launcher_file: &str,
    game_exe_path: &str,
    wine_path: Option<&str>,
    extra_args: &[String],
) -> String {
    let launcher_path = app_data_dir().join(launcher_file);
    let game_dir = Path::new(game_exe_path)
        .parent()
        .unwrap_or_else(|| Path::new(game_exe_path));
    let safe_args = redact_launcher_args(extra_args);

    #[cfg(target_os = "windows")]
    {
        let _ = wine_path;
        let launcher_str = launcher_path.to_string_lossy().replace('/', "\\");
        let game_dir_str = game_dir.to_string_lossy().replace('/', "\\");
        let mut parts = vec![
            quote_arg(&launcher_str),
            "run".to_string(),
            "--nier-path".to_string(),
            quote_arg(&game_dir_str),
            "--show-splash".to_string(),
        ];
        for a in &safe_args {
            parts.push(quote_arg(a));
        }
        parts.join(" ")
    }

    #[cfg(not(target_os = "windows"))]
    {
        let wp = wine_path.unwrap_or("wine");
        let runtime = crate::game::runtime::classify_wine_runtime(wp);
        let wine_game_dir = crate::game::runtime::to_wine_path(game_dir);
        let mut parts = Vec::new();
        match runtime.source {
            WineRuntimeSource::Proton => {
                parts.push(format!("SteamAppId={}", crate::game::steam::NIER_AUTOMATA_APP_ID));
                parts.push(quote_arg(wp));
                parts.push("run".to_string());
            }
            WineRuntimeSource::NotProton => {
                parts.push(format!("SteamAppId={}", crate::game::steam::NIER_AUTOMATA_APP_ID));
                parts.push(quote_arg(wp));
                parts.push("waitforexitandrun".to_string());
            }
            _ => {
                parts.push(quote_arg(wp));
            }
        }
        parts.push(quote_arg(&launcher_path.to_string_lossy()));
        parts.push("run".to_string());
        parts.push("--nier-path".to_string());
        parts.push(quote_arg(&wine_game_dir));
        parts.push("--show-splash".to_string());
        for a in &safe_args {
            parts.push(quote_arg(a));
        }
        parts.join(" ")
    }
}

pub fn resolve_game_folder(game_path: Option<&str>) -> Option<PathBuf> {
    let p = Path::new(game_path?.trim());
    if p.as_os_str().is_empty() {
        return None;
    }
    if p.is_dir() {
        Some(p.to_path_buf())
    } else {
        p.parent().map(|parent| parent.to_path_buf())
    }
}

pub fn resolve_nams_config_folder(game_path: Option<&str>) -> Option<PathBuf> {
    let game_dir = resolve_game_folder(game_path)?;
    let nams_dir = game_dir.join("nams");
    if nams_dir.is_dir() {
        Some(nams_dir)
    } else {
        Some(game_dir)
    }
}

pub fn resolve_logs_folder() -> PathBuf {
    logs_dir()
}

pub fn resolve_launcher_folder() -> PathBuf {
    app_data_dir()
}

/// Saves the diagnostics summary report as a timestamped `.txt` file in `logs/`
/// (e.g. `diagnostics-20261215-234550.txt`) and returns the saved file path.
pub fn save_diagnostics_report_txt(report: &TroubleshootingReport) -> anyhow::Result<PathBuf> {
    let dir = logs_dir();
    fs::create_dir_all(&dir)?;
    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let file_path = dir.join(format!("diagnostics-{stamp}.txt"));
    fs::write(&file_path, &report.summary_text)?;
    Ok(file_path)
}
