use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const NIER_AUTOMATA_APP_ID: &str = "524220";
const GAME_REL_PATH: &str = "steamapps/common/NieRAutomata/NieRAutomata.exe";

pub fn discover_steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let mut seen = HashSet::new();

    let mut push = |p: PathBuf| {
        if p.exists() && seen.insert(p.clone()) {
            roots.push(p);
        }
    };

    for env_key in [
        "STEAM_COMPAT_CLIENT_INSTALL_PATH",
        "STEAM_COMPAT_INSTALL_PATH",
        "STEAM_PATH",
        "STEAMDIR",
        "STEAM_HOME",
        "SteamPath",
    ] {
        if let Ok(v) = std::env::var(env_key) {
            if !v.is_empty() {
                push(PathBuf::from(v));
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        for env_key in ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432"] {
            if let Ok(base) = std::env::var(env_key) {
                push(PathBuf::from(base).join("Steam"));
            }
        }
        for drive in b'C'..=b'Z' {
            let root = format!("{}:\\", drive as char);
            let root_path = PathBuf::from(&root);
            if !root_path.exists() {
                continue;
            }
            for sub in [
                "Steam",
                "Program Files\\Steam",
                "Program Files (x86)\\Steam",
                "Games\\Steam",
                "SteamLibrary",
            ] {
                push(root_path.join(sub));
            }
        }
    }

    #[cfg(target_os = "macos")]
    if let Some(home) = dirs::home_dir() {
        push(home.join("Library/Application Support/Steam"));
        for bottle_root in [
            home.join("Library/Application Support/CrossOver/Bottles"),
            home.join("Library/Application Support/CrossOver Preview/Bottles"),
            home.join("Library/Containers/com.isaacmarovitz.Whisky/Bottles"),
        ] {
            if let Ok(entries) = fs::read_dir(&bottle_root) {
                for entry in entries.flatten() {
                    let b = entry.path();
                    push(b.join("drive_c/Program Files (x86)/Steam"));
                    push(b.join("drive_c/Program Files/Steam"));
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    if let Some(home) = dirs::home_dir() {
        push(home.join(".steam/steam"));
        push(home.join(".steam/root"));
        let xdg_data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"));
        push(xdg_data.join("Steam"));
        push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
        push(home.join("snap/steam/common/.local/share/Steam"));

        for bottle_root in [
            home.join(".cxoffice"),
            home.join(".var/app/com.codeweavers.CrossOver/data/cxoffice"),
        ] {
            if let Ok(entries) = fs::read_dir(&bottle_root) {
                for entry in entries.flatten() {
                    let b = entry.path();
                    push(b.join("drive_c/Program Files (x86)/Steam"));
                    push(b.join("drive_c/Program Files/Steam"));
                }
            }
        }
    }

    roots
}

pub fn discover_steam_libraries() -> Vec<PathBuf> {
    let mut libs = Vec::new();
    let mut seen = HashSet::new();

    for root in discover_steam_roots() {
        if seen.insert(root.clone()) {
            libs.push(root.clone());
        }
        let vdf = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(content) = fs::read_to_string(&vdf) {
            for path in parse_libraryfolders_vdf(&content, &root) {
                if path.exists() && seen.insert(path.clone()) {
                    libs.push(path);
                }
            }
        }
    }
    libs
}

fn parse_libraryfolders_vdf(content: &str, steam_root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        // Matches lines like: "path"		"D:\\SteamLibrary"
        if let Some(rest) = trimmed.strip_prefix("\"path\"") {
            let rest = rest.trim();
            if let Some(quoted) = rest.strip_prefix('"') {
                if let Some(end) = quoted.rfind('"') {
                    let raw = quoted[..end].replace("\\\\", "\\");
                    let translated = translate_vdf_path(&raw, steam_root);
                    out.push(translated);
                }
            }
        }
    }
    out
}

fn translate_vdf_path(raw: &str, steam_root: &Path) -> PathBuf {
    #[cfg(not(target_os = "windows"))]
    {
        // Translate Windows drive paths inside Wine prefixes if steam_root is inside drive_c
        let root_str = steam_root.to_string_lossy();
        if let Some(idx) = root_str.find("/drive_c") {
            let prefix = &root_str[..idx];
            if raw.len() >= 2 && raw.as_bytes()[1] == b':' {
                let drive = (raw.as_bytes()[0] as char).to_ascii_lowercase();
                let rel = raw[2..].trim_start_matches(['\\', '/']).replace('\\', "/");
                if drive == 'c' {
                    return PathBuf::from(prefix).join("drive_c").join(rel);
                }
                return PathBuf::from(prefix)
                    .join("dosdevices")
                    .join(format!("{drive}:"))
                    .join(rel);
            }
        }
    }
    let _ = steam_root;
    PathBuf::from(raw)
}

pub fn detect_steam_game_path() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        for direct in [
            r"C:\Program Files (x86)\Steam\steamapps\common\NieRAutomata\NieRAutomata.exe",
            r"C:\Program Files\Steam\steamapps\common\NieRAutomata\NieRAutomata.exe",
        ] {
            if Path::new(direct).exists() {
                return Some(direct.to_string());
            }
        }
    }

    for lib in discover_steam_libraries() {
        let direct = lib.join(GAME_REL_PATH);
        if direct.exists() {
            return Some(direct.to_string_lossy().to_string());
        }
        let compat = lib.join(format!(
            "steamapps/compatdata/{NIER_AUTOMATA_APP_ID}/pfx/drive_c/Program Files (x86)/Steam/{GAME_REL_PATH}"
        ));
        if compat.exists() {
            return Some(compat.to_string_lossy().to_string());
        }
    }
    None
}
