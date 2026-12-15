use crate::game::steam::{discover_steam_libraries, discover_steam_roots, NIER_AUTOMATA_APP_ID};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use yorha_shared::{current_release_profile, WineRuntimeInfo, WineRuntimeSource, WineVerificationResult};

pub fn classify_wine_runtime(path: &str) -> WineRuntimeInfo {
    let p = Path::new(path);
    let base = p
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    let lower = path.to_lowercase();

    if base == "proton" {
        let label = p
            .parent()
            .and_then(|d| d.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Proton")
            .to_string();
        return WineRuntimeInfo {
            path: Some(path.to_string()),
            source: WineRuntimeSource::Proton,
            label,
        };
    }

    if base == "run" && lower.contains("notproton") {
        let label = p
            .parent()
            .and_then(|d| d.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("NotProton")
            .to_string();
        return WineRuntimeInfo {
            path: Some(path.to_string()),
            source: WineRuntimeSource::NotProton,
            label,
        };
    }

    if lower.contains("crossover") || lower.contains("cxoffice") {
        return WineRuntimeInfo {
            path: Some(path.to_string()),
            source: WineRuntimeSource::Crossover,
            label: "CrossOver".to_string(),
        };
    }

    WineRuntimeInfo {
        path: Some(path.to_string()),
        source: WineRuntimeSource::Wine,
        label: format!("Wine ({base})"),
    }
}

pub fn detect_wine_candidates(game_exe_path: Option<&str>) -> Vec<WineRuntimeInfo> {
    if cfg!(target_os = "windows") {
        return vec![WineRuntimeInfo {
            path: None,
            source: WineRuntimeSource::Native,
            label: "Native Windows".to_string(),
        }];
    }

    let mut candidates = Vec::new();
    let mut seen = HashSet::new();
    let mut push_path = |p: PathBuf| {
        if p.exists() {
            let s = p.to_string_lossy().to_string();
            if seen.insert(s.clone()) {
                candidates.push(classify_wine_runtime(&s));
            }
        }
    };

    // 1. Explicit env overrides
    for env_key in ["NAO_NOTPROTON_PATH", "NAO_PROTON_PATH", "NAO_WINE_COMMAND"] {
        if let Ok(v) = std::env::var(env_key) {
            if !v.trim().is_empty() {
                push_path(PathBuf::from(v.trim()));
            }
        }
    }

    // 2. Steam Proton & NotProton tools
    for root in discover_steam_roots() {
        let compat_dir = root.join("compatibilitytools.d");
        if let Ok(entries) = fs::read_dir(&compat_dir) {
            for entry in entries.flatten() {
                let dir = entry.path();
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if cfg!(target_os = "macos") && name.starts_with("notproton") {
                    push_path(dir.join("run"));
                }
                if name.contains("proton") {
                    push_path(dir.join("proton"));
                }
            }
        }
    }

    for lib in discover_steam_libraries() {
        let common = lib.join("steamapps/common");
        if let Ok(entries) = fs::read_dir(&common) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.contains("proton") {
                    push_path(entry.path().join("proton"));
                }
            }
        }
    }

    // 3. CrossOver
    for cx in [
        "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine64",
        "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine",
        "/Applications/CrossOver Preview.app/Contents/SharedSupport/CrossOver/bin/wine64",
        "/opt/cxoffice/bin/wine64",
        "/opt/cxoffice/bin/wine",
        "/opt/crossover/bin/wine64",
        "/opt/crossover/bin/wine",
    ] {
        push_path(PathBuf::from(cx));
    }

    // 4. Plain wine on PATH
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for bin in ["wine64", "wine"] {
                push_path(dir.join(bin));
            }
        }
    }

    if let Some(game) = game_exe_path {
        let filtered: Vec<_> = candidates
            .iter()
            .filter(|c| verify_game_in_wine_runtime(Some(game), c.path.as_deref()).valid)
            .cloned()
            .collect();
        if !filtered.is_empty() {
            return filtered;
        }
    }

    candidates
}

pub fn detect_wine_runtime(
    game_exe_path: Option<&str>,
    configured_wine_path: Option<&str>,
) -> WineRuntimeInfo {
    if cfg!(target_os = "windows") {
        return WineRuntimeInfo::default();
    }
    if let Some(p) = configured_wine_path {
        if !p.trim().is_empty() && Path::new(p).exists() {
            return classify_wine_runtime(p);
        }
    }
    detect_wine_candidates(game_exe_path)
        .into_iter()
        .next()
        .unwrap_or(WineRuntimeInfo {
            path: None,
            source: WineRuntimeSource::Missing,
            label: "Not detected".to_string(),
        })
}

pub fn verify_game_in_wine_runtime(
    game_exe_path: Option<&str>,
    wine_path: Option<&str>,
) -> WineVerificationResult {
    if cfg!(target_os = "windows") || game_exe_path.is_none() {
        return WineVerificationResult {
            valid: true,
            error: None,
        };
    }
    let Some(wp) = wine_path else {
        return WineVerificationResult {
            valid: false,
            error: Some("No Wine runtime selected".to_string()),
        };
    };
    let game = game_exe_path.unwrap_or("");
    let info = classify_wine_runtime(wp);
    match info.source {
        WineRuntimeSource::Proton | WineRuntimeSource::NotProton => {
            if game.contains("steamapps/common") || game.contains("steamapps\\common") {
                WineVerificationResult {
                    valid: true,
                    error: None,
                }
            } else {
                WineVerificationResult {
                    valid: false,
                    error: Some("Game must be inside a Steam library for Proton/NotProton".to_string()),
                }
            }
        }
        WineRuntimeSource::Crossover => {
            if game.contains("drive_c")
                && (game.contains("CrossOver") || game.contains("cxoffice"))
            {
                WineVerificationResult {
                    valid: true,
                    error: None,
                }
            } else {
                WineVerificationResult {
                    valid: false,
                    error: Some("Game must be inside a CrossOver bottle".to_string()),
                }
            }
        }
        WineRuntimeSource::Wine => {
            if game.contains("drive_c") {
                WineVerificationResult {
                    valid: true,
                    error: None,
                }
            } else {
                WineVerificationResult {
                    valid: false,
                    error: Some("Game must be inside a Wine prefix (drive_c)".to_string()),
                }
            }
        }
        _ => WineVerificationResult {
            valid: true,
            error: None,
        },
    }
}

pub fn detect_game_path_for_wine_runtime(wine_path: Option<&str>) -> Option<String> {
    if cfg!(target_os = "windows") {
        return crate::game::steam::detect_steam_game_path();
    }
    let wp = wine_path?;
    let info = classify_wine_runtime(wp);
    match info.source {
        WineRuntimeSource::Proton | WineRuntimeSource::NotProton => {
            for lib in discover_steam_libraries() {
                let candidate = lib.join("steamapps/common/NieRAutomata/NieRAutomata.exe");
                if candidate.exists() {
                    return Some(candidate.to_string_lossy().to_string());
                }
            }
            None
        }
        _ => crate::game::steam::detect_steam_game_path(),
    }
}

pub fn to_wine_path(target: &Path) -> String {
    let s = target.to_string_lossy();
    if let Some(idx) = s.find("drive_c") {
        let rest = s[idx + "drive_c".len()..]
            .trim_start_matches(['/', '\\'])
            .replace('/', "\\");
        format!("C:\\{rest}")
    } else {
        let replaced = s.replace('/', "\\");
        format!("Z:{replaced}")
    }
}

pub fn resolve_wine_prefix(game_exe_path: Option<&str>, wine_path: Option<&str>) -> Option<PathBuf> {
    if cfg!(target_os = "windows") {
        return None;
    }
    if let Some(game) = game_exe_path {
        if let Some(idx) = game.find("drive_c") {
            let prefix = PathBuf::from(&game[..idx]);
            if prefix.exists() {
                return Some(prefix);
            }
        }
        // Check Steam compatdata for app 524220
        if let Some(idx) = game.find("steamapps") {
            let pfx = PathBuf::from(&game[..idx])
                .join(format!("steamapps/compatdata/{NIER_AUTOMATA_APP_ID}/pfx"));
            if pfx.exists() {
                return Some(pfx);
            }
        }
    }
    let _ = wine_path;
    if let Ok(wp) = std::env::var("WINEPREFIX") {
        let p = PathBuf::from(wp);
        if p.exists() {
            return Some(p);
        }
    }
    dirs::home_dir().map(|h| h.join(".wine")).filter(|p| p.exists())
}

pub fn detect_wine_app_data_path(
    game_exe_path: Option<&str>,
    wine_path: Option<&str>,
) -> Option<String> {
    let prefix = resolve_wine_prefix(game_exe_path, wine_path)?;
    let users_dir = prefix.join("drive_c/users");
    let mut chosen_user = "steamuser".to_string();
    let preferred = [
        std::env::var("USER").ok(),
        std::env::var("USERNAME").ok(),
        Some("steamuser".to_string()),
        Some("crossover".to_string()),
    ];
    if users_dir.exists() {
        for cand in preferred.into_iter().flatten() {
            let u = users_dir.join(&cand);
            if u.exists() && cand.to_lowercase() != "public" {
                chosen_user = cand;
                break;
            }
        }
    }
    let profile = current_release_profile();
    Some(
        users_dir
            .join(chosen_user)
            .join("AppData/Roaming")
            .join(profile.app_data_directory)
            .to_string_lossy()
            .to_string(),
    )
}
