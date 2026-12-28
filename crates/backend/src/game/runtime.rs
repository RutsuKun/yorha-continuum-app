use crate::game::steam::{
    discover_native_steam_libraries, discover_native_steam_roots, read_steam_library_folders,
    NIER_AUTOMATA_APP_ID,
};
use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;
use yc_shared::{
    current_release_profile, WineRuntimeInfo, WineRuntimeSource, WineVerificationResult,
};

#[derive(Debug, Clone)]
struct SteamContext {
    steam_root: PathBuf,
    library_root: PathBuf,
    compat_data_path: PathBuf,
}

#[derive(Debug, Clone)]
struct CrossOverBottle {
    name: String,
    path: PathBuf,
}

fn non_empty_str<'a>(value: Option<&'a str>) -> Option<&'a str> {
    value.map(str::trim).filter(|s| !s.is_empty())
}

/// Lexically resolves `.` and `..` without following symlinks (preserving names like `wine64`).
fn resolve_path_lexically(path: &Path) -> PathBuf {
    let abs = if path.is_absolute() || path.has_root() {
        path.to_path_buf()
    } else if let Ok(cwd) = std::env::current_dir() {
        cwd.join(path)
    } else {
        path.to_path_buf()
    };

    let mut out = PathBuf::new();
    for comp in abs.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn is_path_inside(target: &Path, parent: &Path) -> bool {
    let target_norm = resolve_path_lexically(target);
    let parent_norm = resolve_path_lexically(parent);
    target_norm == parent_norm || target_norm.starts_with(&parent_norm)
}

pub fn infer_wine_prefix_from_path(target: &Path) -> Option<PathBuf> {
    let norm = resolve_path_lexically(target);
    let mut prefix = PathBuf::new();
    let mut found = false;
    for comp in norm.components() {
        if let Component::Normal(os_str) = comp {
            if os_str.to_string_lossy().eq_ignore_ascii_case("drive_c") {
                found = true;
                break;
            }
        }
        prefix.push(comp.as_os_str());
    }
    if found && !prefix.as_os_str().is_empty() {
        Some(prefix)
    } else {
        None
    }
}

fn is_crossover_prefix(prefix: &Path) -> bool {
    let lower = prefix.to_string_lossy().replace('\\', "/").to_lowercase();
    lower.contains("/crossover/bottles/")
        || lower.contains("/crossover preview/bottles/")
        || lower.contains("/.cxoffice/")
        || lower.contains("/com.codeweavers.crossover/")
}

fn crossover_bottle_roots() -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    let candidates = if cfg!(target_os = "macos") {
        vec![
            home.join("Library/Application Support/CrossOver/Bottles"),
            home.join("Library/Application Support/CrossOver Preview/Bottles"),
        ]
    } else {
        vec![
            home.join(".cxoffice"),
            home.join(".var/app/com.codeweavers.CrossOver/data/crossover/bottles"),
            home.join(".var/app/com.codeweavers.CrossOver/data/cxoffice"),
        ]
    };
    candidates.into_iter().filter(|p| p.exists()).collect()
}

fn list_crossover_bottles() -> Vec<CrossOverBottle> {
    let mut bottles = Vec::new();
    let mut seen = HashSet::new();
    for root in crossover_bottle_roots() {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = resolve_path_lexically(&entry.path());
            if path.is_dir() && path.join("drive_c").exists() && seen.insert(path.clone()) {
                let name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("CrossOver")
                    .to_string();
                bottles.push(CrossOverBottle { name, path });
            }
        }
    }
    bottles.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    bottles
}

fn crossover_nier_game_candidates(bottle_path: &Path) -> Vec<PathBuf> {
    vec![
        bottle_path.join("drive_c/Program Files (x86)/Steam/steamapps/common/NieRAutomata/NieRAutomata.exe"),
        bottle_path.join("drive_c/Program Files/Steam/steamapps/common/NieRAutomata/NieRAutomata.exe"),
        bottle_path.join("drive_c/Games/NieRAutomata/NieRAutomata.exe"),
        bottle_path.join("drive_c/NieRAutomata/NieRAutomata.exe"),
    ]
}

fn create_crossover_bottle_from_game_path(game_path: &Path) -> Option<CrossOverBottle> {
    let prefix = infer_wine_prefix_from_path(game_path)?;
    if !is_crossover_prefix(&prefix) {
        return None;
    }
    let resolved = resolve_path_lexically(&prefix);
    let name = resolved
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("CrossOver")
        .to_string();
    Some(CrossOverBottle {
        name,
        path: resolved,
    })
}

fn resolve_crossover_bottle(game_path: &Path) -> Option<CrossOverBottle> {
    if let Some(bottle) = create_crossover_bottle_from_game_path(game_path) {
        return Some(bottle);
    }

    let bottles = list_crossover_bottles();
    if let Some(bottle) = bottles.iter().find(|b| is_path_inside(game_path, &b.path)) {
        return Some(bottle.clone());
    }

    if let Ok(env_bottle) = std::env::var("CX_BOTTLE") {
        let target = env_bottle.trim().to_lowercase();
        if !target.is_empty() {
            if let Some(bottle) = bottles.iter().find(|b| b.name.to_lowercase() == target) {
                return Some(bottle.clone());
            }
        }
    }

    let matching: Vec<_> = bottles
        .into_iter()
        .filter(|b| {
            crossover_nier_game_candidates(&b.path)
                .iter()
                .any(|c| c.exists())
        })
        .collect();
    if matching.len() == 1 {
        return matching.into_iter().next();
    }

    None
}

fn infer_steam_context(game_path: &Path) -> Option<SteamContext> {
    // Games inside a Wine / CrossOver `drive_c` prefix belong to CrossOver/Wine,
    // NOT native Steam Proton/NotProton.
    if infer_wine_prefix_from_path(game_path).is_some() {
        return None;
    }

    let resolved = resolve_path_lexically(game_path);
    let normalized = resolved.to_string_lossy().replace('\\', "/");
    let lower = normalized.to_lowercase();
    let marker = "/steamapps/common/";
    let idx = lower.find(marker)?;

    let library_root = PathBuf::from(&normalized[..idx]);
    let steam_root = find_steam_root_for_library(&library_root).unwrap_or_else(|| library_root.clone());
    let compat_data_path = library_root
        .join("steamapps")
        .join("compatdata")
        .join(NIER_AUTOMATA_APP_ID);

    Some(SteamContext {
        steam_root,
        library_root,
        compat_data_path,
    })
}

fn find_steam_root_for_library(library_root: &Path) -> Option<PathBuf> {
    let target = resolve_path_lexically(library_root);
    for root in discover_native_steam_roots() {
        if resolve_path_lexically(&root) == target {
            return Some(root);
        }
        if read_steam_library_folders(&root)
            .iter()
            .any(|lib| resolve_path_lexically(lib) == target)
        {
            return Some(root);
        }
    }
    None
}

fn is_proton_runtime_path(path: &Path) -> bool {
    path.file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("proton"))
}

fn is_not_proton_runtime_path(path: &Path) -> bool {
    let is_run = path
        .file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("run"));
    if !is_run {
        return false;
    }
    let lower = path.to_string_lossy().replace('\\', "/").to_lowercase();
    if lower.contains("/compatibilitytools.d/notproton") {
        return true;
    }
    path.parent()
        .and_then(|d| d.file_name())
        .and_then(|s| s.to_str())
        .is_some_and(|name| name.to_lowercase().starts_with("notproton"))
}

fn is_crossover_runtime_path(path: &Path) -> bool {
    let lower = path.to_string_lossy().replace('\\', "/").to_lowercase();
    lower.contains("crossover") || lower.contains("/cxoffice/")
}

pub fn classify_wine_runtime(path: &str) -> WineRuntimeInfo {
    classify_wine_runtime_for_game(path, None)
}

pub fn classify_wine_runtime_for_game(
    path: &str,
    game_exe_path: Option<&str>,
) -> WineRuntimeInfo {
    let p = Path::new(path);
    let base_orig = p
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("wine");
    let base_lower = base_orig.to_lowercase();

    if is_proton_runtime_path(p) {
        let name = p
            .parent()
            .and_then(|d| d.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Proton");
        return WineRuntimeInfo {
            path: Some(path.to_string()),
            source: WineRuntimeSource::Proton,
            label: format!("Proton ({name})"),
        };
    }

    if is_not_proton_runtime_path(p) {
        let name = p
            .parent()
            .and_then(|d| d.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("NotProton");
        return WineRuntimeInfo {
            path: Some(path.to_string()),
            source: WineRuntimeSource::NotProton,
            label: format!("NotProton ({name})"),
        };
    }

    if is_crossover_runtime_path(p) {
        let bottle_label = non_empty_str(game_exe_path)
            .and_then(|g| resolve_crossover_bottle(Path::new(g)))
            .map(|b| format!("CrossOver Wine ({})", b.name))
            .unwrap_or_else(|| "CrossOver Wine".to_string());
        return WineRuntimeInfo {
            path: Some(path.to_string()),
            source: WineRuntimeSource::Crossover,
            label: bottle_label,
        };
    }

    let label = if base_lower == "wine" || base_lower == "wine64" {
        format!("Wine ({base_lower})")
    } else {
        base_orig.to_string()
    };

    WineRuntimeInfo {
        path: Some(path.to_string()),
        source: WineRuntimeSource::Wine,
        label,
    }
}

fn find_not_proton_candidates(steam_root: Option<&Path>) -> Vec<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }

    let mut tool_roots = Vec::new();
    if let Some(home) = dirs::home_dir() {
        tool_roots.push(home.join("Library/Application Support/Steam/compatibilitytools.d"));
    }
    if let Some(sr) = steam_root {
        tool_roots.push(sr.join("compatibilitytools.d"));
    }
    for root in discover_native_steam_roots() {
        tool_roots.push(root.join("compatibilitytools.d"));
    }

    let mut seen_dirs = HashSet::new();
    let mut seen_runs = HashSet::new();
    let mut found: Vec<(String, PathBuf)> = Vec::new();

    for parent in tool_roots {
        let parent_norm = resolve_path_lexically(&parent);
        if !seen_dirs.insert(parent_norm.clone()) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&parent_norm) else {
            continue;
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.to_lowercase().starts_with("notproton") {
                let run_path = resolve_path_lexically(&dir.join("run"));
                if run_path.exists() && seen_runs.insert(run_path.clone()) {
                    found.push((name, run_path));
                }
            }
        }
    }

    // Sort descending by name so newest version appears first.
    found.sort_by(|a, b| b.0.to_lowercase().cmp(&a.0.to_lowercase()));
    found.into_iter().map(|(_, p)| p).collect()
}

fn find_proton_candidates(
    steam_root: Option<&Path>,
    library_root: Option<&Path>,
) -> Vec<PathBuf> {
    let mut search_dirs = Vec::new();
    if let Some(sr) = steam_root {
        search_dirs.push(sr.join("compatibilitytools.d"));
        search_dirs.push(sr.join("steamapps/common"));
    }
    if let Some(lr) = library_root {
        search_dirs.push(lr.join("steamapps/common"));
    }
    for root in discover_native_steam_roots() {
        search_dirs.push(root.join("compatibilitytools.d"));
        search_dirs.push(root.join("steamapps/common"));
    }
    for lib in discover_native_steam_libraries() {
        search_dirs.push(lib.join("steamapps/common"));
    }

    let mut seen_dirs = HashSet::new();
    let mut seen_protons = HashSet::new();
    let mut found: Vec<(u128, String, PathBuf)> = Vec::new();

    for parent in search_dirs {
        let parent_norm = resolve_path_lexically(&parent);
        if !seen_dirs.insert(parent_norm.clone()) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&parent_norm) else {
            continue;
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.to_lowercase().contains("proton") {
                continue;
            }
            let proton_path = resolve_path_lexically(&dir.join("proton"));
            if proton_path.exists() && seen_protons.insert(proton_path.clone()) {
                let mtime_ms = fs::metadata(&dir)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                found.push((mtime_ms, name, proton_path));
            }
        }
    }

    // Sort descending by mtime, then descending by name.
    found.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.to_lowercase().cmp(&a.1.to_lowercase()))
    });
    found.into_iter().map(|(_, _, p)| p).collect()
}

fn find_crossover_wine_candidates() -> Vec<PathBuf> {
    let binary_candidates = [
        "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine64",
        "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine",
        "/Applications/CrossOver Preview.app/Contents/SharedSupport/CrossOver/bin/wine64",
        "/Applications/CrossOver Preview.app/Contents/SharedSupport/CrossOver/bin/wine",
        "/opt/cxoffice/bin/wine64",
        "/opt/cxoffice/bin/wine",
        "/opt/crossover/bin/wine64",
        "/opt/crossover/bin/wine",
    ];

    let mut results = Vec::new();
    let mut seen_dirs = HashSet::new();

    for candidate in binary_candidates {
        let p = resolve_path_lexically(Path::new(candidate));
        if p.exists() {
            if let Some(dir) = p.parent().map(Path::to_path_buf) {
                // Only add one binary per CrossOver bin dir (preferring wine64 over wine)
                if seen_dirs.insert(dir) {
                    results.push(p);
                }
            }
        }
    }

    results
}

fn wine_search_dirs() -> Vec<PathBuf> {
    let mut dirs_out = Vec::new();
    let mut seen = HashSet::new();
    let mut push = |p: PathBuf| {
        let norm = resolve_path_lexically(&p);
        if seen.insert(norm.clone()) {
            dirs_out.push(norm);
        }
    };

    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            if !dir.as_os_str().is_empty() {
                push(dir);
            }
        }
    }

    // GUI apps launched from Finder/Dock on macOS often inherit a minimal PATH
    // without Homebrew / MacPorts / Wine.app binary directories.
    #[cfg(target_os = "macos")]
    {
        for extra in [
            "/opt/homebrew/bin",
            "/usr/local/bin",
            "/opt/local/bin",
            "/Applications/Wine Stable.app/Contents/Resources/wine/bin",
            "/Applications/Wine Devel.app/Contents/Resources/wine/bin",
            "/Applications/Wine Staging.app/Contents/Resources/wine/bin",
        ] {
            push(PathBuf::from(extra));
        }
    }

    #[cfg(target_os = "linux")]
    {
        for extra in ["/usr/local/bin", "/usr/bin"] {
            push(PathBuf::from(extra));
        }
    }

    dirs_out
}

pub fn detect_wine_candidates(game_exe_path: Option<&str>) -> Vec<WineRuntimeInfo> {
    if cfg!(target_os = "windows") {
        return Vec::new();
    }

    let game_opt = non_empty_str(game_exe_path);
    let mut candidates = Vec::new();
    let mut seen_paths = HashSet::new();
    let mut seen_canonical = HashSet::new();

    let mut push_path = |p: PathBuf| {
        let resolved = resolve_path_lexically(&p);
        if !resolved.is_file() {
            return;
        }
        let s = resolved.to_string_lossy().to_string();
        if !seen_paths.insert(s.clone()) {
            return;
        }
        let canon = fs::canonicalize(&resolved).unwrap_or_else(|_| resolved.clone());
        if !seen_canonical.insert(canon) {
            return;
        }
        candidates.push(classify_wine_runtime_for_game(&s, game_opt));
    };

    // 1. Explicit env overrides
    for env_key in ["NAO_NOTPROTON_PATH", "NAO_PROTON_PATH", "NAO_WINE_COMMAND"] {
        if let Ok(v) = std::env::var(env_key) {
            if !v.trim().is_empty() {
                push_path(PathBuf::from(v.trim()));
            }
        }
    }

    let steam_context = game_opt.and_then(|g| infer_steam_context(Path::new(g)));

    // 2. Steam NotProton (macOS) & Proton tools
    for run_path in find_not_proton_candidates(steam_context.as_ref().map(|c| c.steam_root.as_path()))
    {
        push_path(run_path);
    }

    for proton_path in find_proton_candidates(
        steam_context.as_ref().map(|c| c.steam_root.as_path()),
        steam_context.as_ref().map(|c| c.library_root.as_path()),
    ) {
        push_path(proton_path);
    }

    // 3. CrossOver (deduplicated per CrossOver installation)
    for cx_path in find_crossover_wine_candidates() {
        push_path(cx_path);
    }

    // 4. Plain wine on PATH (+ standard macOS/Linux fallback directories)
    let search_dirs = wine_search_dirs();
    for bin in ["wine64", "wine"] {
        for dir in &search_dirs {
            let candidate = dir.join(bin);
            if candidate.is_file() && !is_crossover_runtime_path(&candidate) {
                push_path(candidate);
                break;
            }
        }
    }

    if let Some(game) = game_opt {
        return candidates
            .into_iter()
            .filter(|c| verify_game_in_wine_runtime(Some(game), c.path.as_deref()).valid)
            .collect();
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

    let game_opt = non_empty_str(game_exe_path);

    if let Some(p) = non_empty_str(configured_wine_path) {
        if Path::new(p).exists() {
            let resolved = resolve_path_lexically(Path::new(p));
            return classify_wine_runtime_for_game(&resolved.to_string_lossy(), game_opt);
        }
        return WineRuntimeInfo {
            path: None,
            source: WineRuntimeSource::Missing,
            label: "Not detected".to_string(),
        };
    }

    detect_wine_candidates(game_opt)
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
    if cfg!(target_os = "windows") {
        return WineVerificationResult {
            valid: true,
            error: None,
        };
    }
    verify_game_in_wine_runtime_inner(game_exe_path, wine_path)
}

fn verify_game_in_wine_runtime_inner(
    game_exe_path: Option<&str>,
    wine_path: Option<&str>,
) -> WineVerificationResult {
    let Some(game) = non_empty_str(game_exe_path) else {
        return WineVerificationResult {
            valid: true,
            error: None,
        };
    };
    let Some(wp) = non_empty_str(wine_path) else {
        return WineVerificationResult {
            valid: false,
            error: Some("No Wine runtime selected".to_string()),
        };
    };

    let game_path = resolve_path_lexically(Path::new(game));
    let info = classify_wine_runtime(wp);

    match info.source {
        WineRuntimeSource::NotProton => {
            if infer_steam_context(&game_path).is_some() {
                WineVerificationResult {
                    valid: true,
                    error: None,
                }
            } else {
                WineVerificationResult {
                    valid: false,
                    error: Some(
                        "Game executable is not located within a Steam library for NotProton. Select the game from Steam's steamapps/common folder."
                            .to_string(),
                    ),
                }
            }
        }
        WineRuntimeSource::Proton => {
            if infer_steam_context(&game_path).is_some() {
                WineVerificationResult {
                    valid: true,
                    error: None,
                }
            } else {
                WineVerificationResult {
                    valid: false,
                    error: Some(
                        "Game executable is not located within a Steam library for Proton. Select the game from Steam's steamapps/common folder."
                            .to_string(),
                    ),
                }
            }
        }
        WineRuntimeSource::Crossover => {
            let bottle = create_crossover_bottle_from_game_path(&game_path)
                .or_else(|| resolve_crossover_bottle(&game_path));
            if let Some(b) = bottle {
                if is_path_inside(&game_path, &b.path) {
                    return WineVerificationResult {
                        valid: true,
                        error: None,
                    };
                }
            }
            WineVerificationResult {
                valid: false,
                error: Some(
                    "Game executable is not located within a CrossOver bottle for the specified CrossOver runtime."
                        .to_string(),
                ),
            }
        }
        WineRuntimeSource::Wine => {
            if infer_wine_prefix_from_path(&game_path).is_some() {
                WineVerificationResult {
                    valid: true,
                    error: None,
                }
            } else {
                WineVerificationResult {
                    valid: false,
                    error: Some(
                        "Game executable is not located within a valid Wine prefix (drive_c)."
                            .to_string(),
                    ),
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
    let wp = non_empty_str(wine_path)?;
    let normalized_wp = resolve_path_lexically(Path::new(wp));
    let wp_str = normalized_wp.to_string_lossy().to_string();
    let info = classify_wine_runtime(&wp_str);

    match info.source {
        WineRuntimeSource::Proton | WineRuntimeSource::NotProton => {
            let mut candidates_to_check = Vec::new();
            if let Some(tool_dir) = normalized_wp.parent() {
                if let Some(parent_dir) = tool_dir.parent() {
                    if parent_dir
                        .file_name()
                        .and_then(|s| s.to_str())
                        .is_some_and(|n| n.eq_ignore_ascii_case("compatibilitytools.d"))
                    {
                        if let Some(steam_root) = parent_dir.parent() {
                            for lib in read_steam_library_folders(steam_root) {
                                candidates_to_check.push(
                                    lib.join("steamapps/common/NieRAutomata/NieRAutomata.exe"),
                                );
                            }
                        }
                    }
                }
            }

            for lib in discover_native_steam_libraries() {
                candidates_to_check.push(lib.join("steamapps/common/NieRAutomata/NieRAutomata.exe"));
            }

            for candidate in candidates_to_check {
                if candidate.exists() {
                    let resolved = resolve_path_lexically(&candidate);
                    let s = resolved.to_string_lossy().to_string();
                    if verify_game_in_wine_runtime(Some(&s), Some(&wp_str)).valid {
                        return Some(s);
                    }
                }
            }
            None
        }
        WineRuntimeSource::Crossover => {
            for bottle in list_crossover_bottles() {
                for candidate in crossover_nier_game_candidates(&bottle.path) {
                    if candidate.exists() {
                        let resolved = resolve_path_lexically(&candidate);
                        let s = resolved.to_string_lossy().to_string();
                        if verify_game_in_wine_runtime(Some(&s), Some(&wp_str)).valid {
                            return Some(s);
                        }
                    }
                }
            }
            None
        }
        WineRuntimeSource::Wine => {
            let mut prefixes = Vec::new();
            if let Ok(env_prefix) = std::env::var("WINEPREFIX") {
                if !env_prefix.trim().is_empty() {
                    let p = PathBuf::from(env_prefix.trim());
                    if p.exists() {
                        prefixes.push(p);
                    }
                }
            }
            if let Some(home) = dirs::home_dir() {
                let default_wine = home.join(".wine");
                if default_wine.exists() {
                    prefixes.push(default_wine);
                }
            }

            for prefix in prefixes {
                for candidate in crossover_nier_game_candidates(&prefix) {
                    if candidate.exists() {
                        let resolved = resolve_path_lexically(&candidate);
                        let s = resolved.to_string_lossy().to_string();
                        if verify_game_in_wine_runtime(Some(&s), Some(&wp_str)).valid {
                            return Some(s);
                        }
                    }
                }
            }
            None
        }
        _ => crate::game::steam::detect_steam_game_path(),
    }
}

pub fn to_wine_path(target: &Path) -> String {
    let resolved = resolve_path_lexically(target);
    let s = resolved.to_string_lossy();
    let lower = s.to_lowercase();
    if let Some(idx) = lower.find("drive_c") {
        let rest = s[idx + "drive_c".len()..]
            .trim_start_matches(['/', '\\'])
            .replace('/', "\\");
        format!("C:\\{rest}")
    } else {
        let replaced = s.replace('/', "\\");
        format!("Z:{replaced}")
    }
}

fn proton_compat_data_path(game_path: Option<&Path>) -> Option<PathBuf> {
    if let Ok(env_compat) = std::env::var("STEAM_COMPAT_DATA_PATH") {
        if !env_compat.trim().is_empty() {
            return Some(PathBuf::from(env_compat.trim()));
        }
    }
    if let Some(gp) = game_path {
        if let Some(ctx) = infer_steam_context(gp) {
            return Some(ctx.compat_data_path);
        }
    }
    for root in discover_native_steam_roots() {
        let candidate = root
            .join("steamapps")
            .join("compatdata")
            .join(NIER_AUTOMATA_APP_ID);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

pub fn resolve_wine_prefix(game_exe_path: Option<&str>, wine_path: Option<&str>) -> Option<PathBuf> {
    if cfg!(target_os = "windows") {
        return None;
    }

    let game_path = non_empty_str(game_exe_path).map(|g| resolve_path_lexically(Path::new(g)));

    if let Some(wp) = non_empty_str(wine_path) {
        let info = classify_wine_runtime(wp);
        match info.source {
            WineRuntimeSource::Proton | WineRuntimeSource::NotProton => {
                if let Some(compat) = proton_compat_data_path(game_path.as_deref()) {
                    let pfx = compat.join("pfx");
                    if pfx.exists() {
                        return Some(pfx);
                    }
                    return Some(pfx);
                }
            }
            WineRuntimeSource::Crossover => {
                if let Some(gp) = game_path.as_deref() {
                    if let Some(bottle) = resolve_crossover_bottle(gp) {
                        return infer_wine_prefix_from_path(gp).or(Some(bottle.path));
                    }
                }
                if let Some(first) = list_crossover_bottles().into_iter().next() {
                    return Some(first.path);
                }
            }
            _ => {}
        }
    }

    if let Some(gp) = game_path.as_deref() {
        if let Some(prefix) = infer_wine_prefix_from_path(gp) {
            if prefix.exists() {
                return Some(prefix);
            }
        }
        if let Some(ctx) = infer_steam_context(gp) {
            let pfx = ctx.compat_data_path.join("pfx");
            if pfx.exists() {
                return Some(pfx);
            }
        }
    }

    if let Ok(wp) = std::env::var("WINEPREFIX") {
        if !wp.trim().is_empty() {
            let p = PathBuf::from(wp.trim());
            if p.exists() {
                return Some(p);
            }
        }
    }

    dirs::home_dir()
        .map(|h| h.join(".wine"))
        .filter(|p| p.exists())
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
        let existing_users: Vec<String> = fs::read_dir(&users_dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|name| !name.eq_ignore_ascii_case("public"))
            .collect();

        let preferred_lower: Vec<String> = preferred
            .into_iter()
            .flatten()
            .map(|s| s.to_lowercase())
            .collect();

        if let Some(matched) = existing_users
            .iter()
            .find(|u| preferred_lower.contains(&u.to_lowercase()))
        {
            chosen_user = matched.clone();
        } else if let Some(first) = existing_users.into_iter().next() {
            chosen_user = first;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_not_proton_proton_crossover_and_wine() {
        let np = classify_wine_runtime(
            "/Users/test/Library/Application Support/Steam/compatibilitytools.d/NotProton-1.2/run",
        );
        assert_eq!(np.source, WineRuntimeSource::NotProton);
        assert_eq!(np.label, "NotProton (NotProton-1.2)");

        let pr = classify_wine_runtime(
            "/home/test/.steam/steam/steamapps/common/Proton - Experimental/proton",
        );
        assert_eq!(pr.source, WineRuntimeSource::Proton);
        assert_eq!(pr.label, "Proton (Proton - Experimental)");

        let cx = classify_wine_runtime(
            "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine",
        );
        assert_eq!(cx.source, WineRuntimeSource::Crossover);
        assert_eq!(cx.label, "CrossOver Wine");

        let cx_with_game = classify_wine_runtime_for_game(
            "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine",
            Some("/Users/test/Library/Application Support/CrossOver/Bottles/Steam/drive_c/Program Files (x86)/Steam/steamapps/common/NieRAutomata/NieRAutomata.exe"),
        );
        assert_eq!(cx_with_game.source, WineRuntimeSource::Crossover);
        assert_eq!(cx_with_game.label, "CrossOver Wine (Steam)");

        let w = classify_wine_runtime("/opt/homebrew/bin/wine");
        assert_eq!(w.source, WineRuntimeSource::Wine);
        assert_eq!(w.label, "Wine (wine)");
    }

    #[test]
    fn verifies_crossover_vs_not_proton_distinctly() {
        let crossover_game = "/Users/test/Library/Application Support/CrossOver/Bottles/Steam/drive_c/Program Files (x86)/Steam/steamapps/common/NieRAutomata/NieRAutomata.exe";
        let steam_game = "/Users/test/Library/Application Support/Steam/steamapps/common/NieRAutomata/NieRAutomata.exe";
        let crossover_wine = "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine";
        let not_proton = "/Users/test/Library/Application Support/Steam/compatibilitytools.d/NotProton/run";

        assert!(verify_game_in_wine_runtime_inner(Some(crossover_game), Some(crossover_wine)).valid);
        assert!(!verify_game_in_wine_runtime_inner(Some(crossover_game), Some(not_proton)).valid);

        assert!(verify_game_in_wine_runtime_inner(Some(steam_game), Some(not_proton)).valid);
        assert!(!verify_game_in_wine_runtime_inner(Some(steam_game), Some(crossover_wine)).valid);

        // Empty game path should be treated as unset (valid)
        assert!(verify_game_in_wine_runtime_inner(Some(""), Some(crossover_wine)).valid);
        assert!(verify_game_in_wine_runtime_inner(None, Some(crossover_wine)).valid);
    }

    #[test]
    fn infers_wine_prefix_case_insensitively() {
        let p = Path::new("/Users/test/Library/Application Support/CrossOver/Bottles/Steam/drive_c/Program Files/Steam/NieRAutomata.exe");
        assert_eq!(
            infer_wine_prefix_from_path(p),
            Some(PathBuf::from(
                "/Users/test/Library/Application Support/CrossOver/Bottles/Steam"
            ))
        );
        assert!(is_crossover_prefix(
            Path::new("/Users/test/Library/Application Support/CrossOver Preview/Bottles/Steam")
        ));
    }
}
