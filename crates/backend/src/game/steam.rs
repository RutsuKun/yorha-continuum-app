use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const NIER_AUTOMATA_APP_ID: &str = "524220";
const GAME_REL_PATH: &str = "steamapps/common/NieRAutomata/NieRAutomata.exe";

/// Discovers native Steam installation roots (excluding Steam installs inside Wine/CrossOver bottles).
pub fn discover_native_steam_roots() -> Vec<PathBuf> {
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
            if !v.trim().is_empty() {
                push(PathBuf::from(v.trim()));
            }
        }
    }
    if let Ok(v) = std::env::var("SteamClientLaunch") {
        if !v.trim().is_empty() {
            if let Some(parent) = Path::new(v.trim()).parent() {
                push(parent.to_path_buf());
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
    }

    #[cfg(target_os = "linux")]
    if let Some(home) = dirs::home_dir() {
        push(home.join(".steam/steam"));
        push(home.join(".steam/root"));
        // Inside Flatpak, XDG_DATA_HOME points to ~/.var/app/<app-id>/data,
        // so check the host's default ~/.local/share/Steam explicitly as well.
        push(home.join(".local/share/Steam"));
        if let Some(xdg_data) = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
            push(xdg_data.join("Steam"));
        }
        push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
        push(home.join("snap/steam/common/.local/share/Steam"));
    }

    roots
}

/// Discovers Steam roots installed inside CrossOver / Whisky bottles.
pub fn discover_wine_bottle_steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let mut seen = HashSet::new();

    #[allow(unused_mut, unused_variables)]
    let mut push = |p: PathBuf| {
        if p.exists() && seen.insert(p.clone()) {
            roots.push(p);
        }
    };

    #[cfg(target_os = "macos")]
    if let Some(home) = dirs::home_dir() {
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
        for bottle_root in [
            home.join(".cxoffice"),
            home.join(".var/app/com.codeweavers.CrossOver/data/cxoffice"),
            home.join(".var/app/com.codeweavers.CrossOver/data/crossover/bottles"),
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

pub fn discover_steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let mut seen = HashSet::new();
    for root in discover_native_steam_roots()
        .into_iter()
        .chain(discover_wine_bottle_steam_roots())
    {
        if seen.insert(root.clone()) {
            roots.push(root);
        }
    }
    roots
}

pub fn read_steam_library_folders(steam_root: &Path) -> Vec<PathBuf> {
    let mut libs = Vec::new();
    let mut seen = HashSet::new();

    if steam_root.exists() && seen.insert(steam_root.to_path_buf()) {
        libs.push(steam_root.to_path_buf());
    }
    let vdf = steam_root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(content) = fs::read_to_string(&vdf) {
        for path in parse_libraryfolders_vdf(&content, steam_root) {
            if path.exists() && seen.insert(path.clone()) {
                libs.push(path);
            }
        }
    }
    libs
}

fn discover_extra_native_libraries() -> Vec<PathBuf> {
    #[allow(unused_mut)]
    let mut candidates: Vec<PathBuf> = Vec::new();

    #[cfg(target_os = "macos")]
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join("SteamLibrary"));
        candidates.push(home.join("Games/SteamLibrary"));
        if let Ok(entries) = fs::read_dir("/Volumes") {
            for entry in entries.flatten() {
                let vol = entry.path();
                if vol.is_dir() {
                    candidates.push(vol.join("SteamLibrary"));
                    candidates.push(vol.join("Games/SteamLibrary"));
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join("SteamLibrary"));
        candidates.push(home.join("Games/SteamLibrary"));
        let user = std::env::var("USER").unwrap_or_default();
        for mount_base in [
            PathBuf::from("/mnt"),
            PathBuf::from("/media").join(&user),
            PathBuf::from("/run/media").join(&user),
        ] {
            if let Ok(entries) = fs::read_dir(&mount_base) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        candidates.push(p.join("SteamLibrary"));
                        candidates.push(p.join("Games/SteamLibrary"));
                        candidates.push(p);
                    }
                }
            }
        }
    }

    candidates
        .into_iter()
        .filter(|p| p.join("steamapps").exists())
        .collect()
}

/// Discovers native Steam libraries (excluding Wine/CrossOver bottle Steam libraries).
pub fn discover_native_steam_libraries() -> Vec<PathBuf> {
    let mut libs = Vec::new();
    let mut seen = HashSet::new();

    for root in discover_native_steam_roots() {
        for lib in read_steam_library_folders(&root) {
            if seen.insert(lib.clone()) {
                libs.push(lib);
            }
        }
    }
    for lib in discover_extra_native_libraries() {
        if seen.insert(lib.clone()) {
            libs.push(lib);
        }
    }
    libs
}

pub fn discover_steam_libraries() -> Vec<PathBuf> {
    let mut libs = Vec::new();
    let mut seen = HashSet::new();

    for root in discover_steam_roots() {
        for lib in read_steam_library_folders(&root) {
            if seen.insert(lib.clone()) {
                libs.push(lib);
            }
        }
    }
    for lib in discover_extra_native_libraries() {
        if seen.insert(lib.clone()) {
            libs.push(lib);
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
                    let raw = quoted[..end]
                        .replace("\\\"", "\"")
                        .replace("\\\\", "\\");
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
        let lower = root_str.to_lowercase();
        if let Some(idx) = lower.find("/drive_c") {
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

#[cfg(target_os = "macos")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MacSteamProcessState {
    steam_osx: bool,
    steam_helper: bool,
    ipc_server: bool,
}

#[cfg(target_os = "macos")]
impl MacSteamProcessState {
    fn is_ready(self) -> bool {
        self.steam_osx && (self.steam_helper || self.ipc_server)
    }
}

#[cfg(target_os = "macos")]
fn detect_macos_steam_state_from_processes<I, S, P>(procs: I) -> MacSteamProcessState
where
    I: IntoIterator<Item = (S, Option<P>)>,
    S: AsRef<str>,
    P: AsRef<str>,
{
    let mut state = MacSteamProcessState {
        steam_osx: false,
        steam_helper: false,
        ipc_server: false,
    };
    for (name, exe_path) in procs {
        let lower = name.as_ref().to_ascii_lowercase();
        if lower == "steam_osx" {
            state.steam_osx = true;
        } else if lower.starts_with("steam helper") || lower.starts_with("steamwebhelper") {
            state.steam_helper = true;
        } else if lower == "ipcserver" {
            let is_steam_ipc = exe_path
                .as_ref()
                .map(|p| p.as_ref().to_ascii_lowercase().contains("steam"))
                .unwrap_or(true);
            if is_steam_ipc {
                state.ipc_server = true;
            }
        }
        if state.is_ready() {
            break;
        }
    }
    state
}

#[cfg(target_os = "macos")]
fn macos_steam_process_state() -> MacSteamProcessState {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    detect_macos_steam_state_from_processes(sys.processes().values().map(|p| {
        let name = p.name().to_string_lossy().into_owned();
        let exe = p.exe().map(|path| path.to_string_lossy().into_owned());
        (name, exe)
    }))
}

#[cfg(target_os = "macos")]
fn launch_macos_steam() -> anyhow::Result<()> {
    use std::process::{Command, Stdio};

    let open_attempts: &[&[&str]] = &[
        &["-g", "-b", "com.valvesoftware.steam", "--args", "-silent"],
        &["-g", "-a", "Steam", "--args", "-silent"],
    ];

    for args in open_attempts {
        if let Ok(status) = Command::new("open")
            .args(*args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
        {
            if status.success() {
                return Ok(());
            }
        }
    }

    let mut app_candidates = vec![PathBuf::from("/Applications/Steam.app")];
    if let Some(home) = dirs::home_dir() {
        app_candidates.push(home.join("Applications/Steam.app"));
    }
    for app in app_candidates {
        if app.exists() {
            if let Ok(status) = Command::new("open")
                .arg("-g")
                .arg(&app)
                .args(["--args", "-silent"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
            {
                if status.success() {
                    return Ok(());
                }
            }
        }
    }

    for root in discover_native_steam_roots() {
        let steam_osx = root.join("Steam.AppBundle/Steam/Contents/MacOS/steam_osx");
        if steam_osx.is_file() {
            if Command::new(&steam_osx)
                .arg("-silent")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .is_ok()
            {
                return Ok(());
            }
        }
    }

    Err(anyhow::anyhow!(
        "Could not launch Steam. Please start Steam manually and try again."
    ))
}

/// Ensures the native macOS Steam client is running and ready before launching NotProton.
#[cfg(target_os = "macos")]
pub fn ensure_macos_steam_running<F>(on_starting: F) -> anyhow::Result<()>
where
    F: FnOnce(),
{
    use crate::logging::log_backend;
    use std::time::{Duration, Instant};

    const STEAM_READY_TIMEOUT: Duration = Duration::from_secs(30);
    const STEAM_POLL_INTERVAL: Duration = Duration::from_millis(500);
    const STEAM_IPC_GRACE_DELAY: Duration = Duration::from_secs(3);

    let initial = macos_steam_process_state();
    if initial.is_ready() {
        return Ok(());
    }

    on_starting();

    if !initial.steam_osx {
        log_backend(
            "INFO",
            "steam",
            "Native macOS Steam is not running; launching Steam before NotProton",
        );
        launch_macos_steam()?;
    } else {
        log_backend(
            "INFO",
            "steam",
            "Native macOS Steam is starting up; waiting for client readiness before NotProton",
        );
    }

    let started = Instant::now();
    while started.elapsed() < STEAM_READY_TIMEOUT {
        std::thread::sleep(STEAM_POLL_INTERVAL);
        if macos_steam_process_state().is_ready() {
            log_backend(
                "INFO",
                "steam",
                &format!(
                    "Native macOS Steam became ready after {:.1}s; waiting {:.0}s for IPC initialization",
                    started.elapsed().as_secs_f32(),
                    STEAM_IPC_GRACE_DELAY.as_secs_f32(),
                ),
            );
            std::thread::sleep(STEAM_IPC_GRACE_DELAY);
            return Ok(());
        }
    }

    let final_state = macos_steam_process_state();
    if final_state.steam_osx {
        log_backend(
            "WARN",
            "steam",
            "Timed out waiting for native macOS Steam to finish initializing",
        );
        Err(anyhow::anyhow!(
            "Steam did not finish starting in time. Please sign in to Steam if prompted and try again."
        ))
    } else {
        log_backend(
            "WARN",
            "steam",
            "Timed out waiting for native macOS Steam process to appear",
        );
        Err(anyhow::anyhow!(
            "Steam failed to start. Please launch Steam manually and try again."
        ))
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn detects_steam_osx_helper_and_ipcserver_readiness() {
        let none = detect_macos_steam_state_from_processes([
            ("Finder", Option::<&str>::None),
            ("Dock", None),
        ]);
        assert!(!none.steam_osx);
        assert!(!none.steam_helper);
        assert!(!none.ipc_server);
        assert!(!none.is_ready());

        let bootstrapping =
            detect_macos_steam_state_from_processes([("steam_osx", Option::<&str>::None)]);
        assert!(bootstrapping.steam_osx);
        assert!(!bootstrapping.steam_helper);
        assert!(!bootstrapping.ipc_server);
        assert!(!bootstrapping.is_ready());

        let ready_helper = detect_macos_steam_state_from_processes([
            ("steam_osx", Option::<&str>::None),
            ("Steam Helper", None),
        ]);
        assert!(ready_helper.steam_osx);
        assert!(ready_helper.steam_helper);
        assert!(ready_helper.is_ready());

        let ready_ipc = detect_macos_steam_state_from_processes([
            ("steam_osx", None),
            (
                "ipcserver",
                Some("/Users/test/Library/Application Support/Steam/Steam.AppBundle/Steam/Contents/MacOS/ipcserver"),
            ),
        ]);
        assert!(ready_ipc.steam_osx);
        assert!(ready_ipc.ipc_server);
        assert!(ready_ipc.is_ready());
    }
}
