//! Native Linux package (`.deb` / `.rpm`) self-updater driver for `gpui-updater`.
//!
//! When the app is installed via `.deb` or `.rpm` under `/usr/bin/`, a normal
//! user cannot overwrite the binary directly. This driver uses
//! `gpui_updater_core::UpdateEngine` for manifest checks, progress-tracked
//! downloads, and SHA-256 verification, then installs the verified package via:
//!
//! 1. **Primary (`pkexec`):** Prompts for Polkit authentication and runs
//!    `apt-get install -y` (for `.deb`) or `dnf` / `zypper` / `rpm` (for `.rpm`),
//!    preserving the system package database and relaunching automatically.
//! 2. **Fallback (`xdg-open`):** If `pkexec` is unavailable or fails outside of
//!    an explicit user cancellation, opens the verified `.deb`/`.rpm` file in
//!    the desktop's software center (e.g. Ubuntu App Center / GNOME Software /
//!    Discover).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use gpui_updater_core::{
    CancelToken, DriverEvent, DriverEvents, EngineConfig, ErrorKind, Release, StaticManifestSource,
    UpdateDriver, UpdateEngine, UpdateError,
};
use yc_shared::LinuxPackageType;

pub struct LinuxPackageUpdaterDriver {
    pkg_type: LinuxPackageType,
    engine: Arc<UpdateEngine<StaticManifestSource>>,
    events: Option<DriverEvents>,
    available: Arc<Mutex<Option<Release>>>,
    cancel: Arc<Mutex<Option<CancelToken>>>,
    /// Captured before `apt-get`/`dnf` replaces the binary on disk; afterwards
    /// `/proc/self/exe` (`std::env::current_exe()`) has ` (deleted)` appended.
    exe_path: Option<PathBuf>,
}

impl LinuxPackageUpdaterDriver {
    pub fn new(
        pkg_type: LinuxPackageType,
        source: StaticManifestSource,
        config: EngineConfig,
    ) -> Self {
        // `UpdateEngine::download_cancellable` probes write access on `install_root.parent()`
        // before downloading. For `.deb`/`.rpm` installs `/usr/bin` is root-owned (we elevate
        // via `pkexec` or hand off to `xdg-open`), so point `install_root` at `/tmp/...` to
        // satisfy the pre-download write probe without touching `/usr/bin`.
        let config = config.install_root(std::env::temp_dir().join("yorha-pkg-update"));
        Self {
            pkg_type,
            engine: Arc::new(UpdateEngine::new(source, config)),
            events: None,
            available: Arc::new(Mutex::new(None)),
            cancel: Arc::new(Mutex::new(None)),
            exe_path: std::env::current_exe().ok(),
        }
    }
}

impl UpdateDriver for LinuxPackageUpdaterDriver {
    fn start(&mut self, events: DriverEvents) {
        self.events = Some(events);
    }

    fn check(&mut self) {
        let Some(events) = self.events.clone() else {
            return;
        };
        let engine = self.engine.clone();
        let available = self.available.clone();

        events.emit(DriverEvent::Checking);
        std::thread::spawn(move || match engine.check() {
            Ok(Some(release)) => {
                if let Ok(mut guard) = available.lock() {
                    *guard = Some(release.clone());
                }
                events.emit(DriverEvent::Found(release));
            }
            Ok(None) => {
                if let Ok(mut guard) = available.lock() {
                    *guard = None;
                }
                events.emit(DriverEvent::UpToDate);
            }
            Err(err) => {
                events.emit(DriverEvent::Failed(UpdateError::from(&err)));
            }
        });
    }

    fn install(&mut self) {
        let Some(events) = self.events.clone() else {
            return;
        };
        let release = self.available.lock().ok().and_then(|g| g.clone());
        let Some(release) = release else {
            events.emit(DriverEvent::Settled);
            return;
        };

        let cancel = CancelToken::new();
        if let Ok(mut guard) = self.cancel.lock() {
            *guard = Some(cancel.clone());
        }

        let engine = self.engine.clone();
        let pkg_type = self.pkg_type.clone();
        let cancel_slot = self.cancel.clone();

        events.emit(DriverEvent::Downloading {
            downloaded: 0,
            total: None,
        });

        std::thread::spawn(move || {
            let download_res = engine.download_cancellable(&release, &cancel, |downloaded, total| {
                events.emit(DriverEvent::Downloading { downloaded, total });
            });

            if let Ok(mut guard) = cancel_slot.lock() {
                *guard = None;
            }

            let artifact = match download_res {
                Ok(a) => a,
                Err(err) if err.kind() == ErrorKind::Cancelled => {
                    events.emit(DriverEvent::Settled);
                    return;
                }
                Err(err) => {
                    events.emit(DriverEvent::Failed(UpdateError::from(&err)));
                    return;
                }
            };

            events.emit(DriverEvent::Installing);

            // Stage into world-readable `/tmp/<asset_name>` so `_apt` / `pkexec` /
            // `xdg-open` can read the verified package cleanly.
            let staged_pkg = match stage_package_in_tmp(artifact.path(), &release.asset.name) {
                Ok(p) => p,
                Err(msg) => {
                    events.emit(DriverEvent::Failed(UpdateError::new(
                        ErrorKind::Install,
                        msg,
                    )));
                    return;
                }
            };

            match install_via_pkexec(&pkg_type, &staged_pkg) {
                PkexecOutcome::Installed => {
                    let _ = fs::remove_file(&staged_pkg);
                    yc_backend::logging::log_backend(
                        "INFO",
                        "updater",
                        &format!(
                            "Installed {:?} update v{} via pkexec",
                            pkg_type, release.version
                        ),
                    );
                    events.emit(DriverEvent::ReadyToRelaunch(release.version));
                }
                PkexecOutcome::Cancelled => {
                    let _ = fs::remove_file(&staged_pkg);
                    yc_backend::logging::log_backend(
                        "INFO",
                        "updater",
                        "User cancelled Polkit authentication for package update",
                    );
                    events.emit(DriverEvent::Settled);
                }
                PkexecOutcome::FallbackToDesktopInstaller(reason) => {
                    yc_backend::logging::log_backend(
                        "WARN",
                        "updater",
                        &format!(
                            "pkexec install unavailable/failed ({reason}); opening {} with xdg-open",
                            staged_pkg.display()
                        ),
                    );
                    if open_with_xdg(&staged_pkg) {
                        // Keep the staged file in /tmp so the desktop software center
                        // can read and install it, and settle the in-app spinner cleanly.
                        events.emit(DriverEvent::Settled);
                    } else {
                        let _ = fs::remove_file(&staged_pkg);
                        events.emit(DriverEvent::Failed(UpdateError::new(
                            ErrorKind::Install,
                            format!(
                                "Package installation failed ({reason}) and xdg-open could not open the installer"
                            ),
                        )));
                    }
                }
            }
        });
    }

    fn relaunch(&mut self) {
        let exe = self
            .exe_path
            .clone()
            .or_else(|| std::env::current_exe().ok())
            .map(|p| {
                let s = p.to_string_lossy();
                PathBuf::from(s.strip_suffix(" (deleted)").unwrap_or(&s))
            });

        if let Some(exe) = exe {
            // Wait for this process to exit (releasing its single-instance lock)
            // and launch the newly installed binary in a new session so it
            // survives our exit cleanly.
            let pid = std::process::id();
            let escaped = exe.to_string_lossy().replace('\'', "'\\''");
            let script = format!(
                "while kill -0 {pid} 2>/dev/null; do sleep 0.1; done; exec '{escaped}'"
            );
            let mut cmd = if command_exists("setsid") {
                let mut c = Command::new("setsid");
                c.args(["-f", "sh", "-c", &script]);
                c
            } else {
                let mut c = Command::new("sh");
                c.args(["-c", &script]);
                c
            };
            let _ = cmd
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }
        std::process::exit(0);
    }

    fn cancel(&mut self) {
        if let Ok(guard) = self.cancel.lock() {
            if let Some(token) = guard.as_ref() {
                token.cancel();
            }
        }
    }
}

enum PkexecOutcome {
    Installed,
    Cancelled,
    FallbackToDesktopInstaller(String),
}

fn stage_package_in_tmp(src: &Path, asset_name: &str) -> Result<PathBuf, String> {
    let safe_name = Path::new(asset_name)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .unwrap_or("yorha-continuum-update.deb");
    let dest = std::env::temp_dir().join(safe_name);
    fs::copy(src, &dest).map_err(|e| format!("Failed to stage package in /tmp: {e}"))?;
    let _ = fs::set_permissions(&dest, fs::Permissions::from_mode(0o644));
    Ok(dest)
}

fn command_exists(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn install_via_pkexec(pkg_type: &LinuxPackageType, pkg_path: &Path) -> PkexecOutcome {
    if !command_exists("pkexec") {
        return PkexecOutcome::FallbackToDesktopInstaller("pkexec not found".to_string());
    }

    let pkg_str = pkg_path.to_string_lossy().into_owned();
    let args: Vec<&str> = match pkg_type {
        LinuxPackageType::Deb => {
            if command_exists("apt-get") {
                vec![
                    "env",
                    "DEBIAN_FRONTEND=noninteractive",
                    "apt-get",
                    "install",
                    "-y",
                    &pkg_str,
                ]
            } else if command_exists("dpkg") {
                vec!["dpkg", "-i", &pkg_str]
            } else {
                return PkexecOutcome::FallbackToDesktopInstaller(
                    "neither apt-get nor dpkg found".to_string(),
                );
            }
        }
        LinuxPackageType::Rpm => {
            if command_exists("dnf") {
                vec!["dnf", "install", "-y", &pkg_str]
            } else if command_exists("zypper") {
                vec![
                    "zypper",
                    "--non-interactive",
                    "install",
                    "--allow-unsigned-rpm",
                    &pkg_str,
                ]
            } else if command_exists("rpm") {
                vec!["rpm", "-Uvh", &pkg_str]
            } else {
                return PkexecOutcome::FallbackToDesktopInstaller(
                    "neither dnf, zypper, nor rpm found".to_string(),
                );
            }
        }
        _ => {
            return PkexecOutcome::FallbackToDesktopInstaller(format!(
                "unsupported package type {pkg_type:?}"
            ));
        }
    };

    match Command::new("pkexec").args(&args).output() {
        Ok(out) if out.status.success() => PkexecOutcome::Installed,
        Ok(out) => {
            let code = out.status.code().unwrap_or(-1);
            // Polkit exits with 126 when the user dismisses the auth dialog.
            if code == 126 {
                return PkexecOutcome::Cancelled;
            }
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            PkexecOutcome::FallbackToDesktopInstaller(if stderr.is_empty() {
                format!("pkexec exited with status {code}")
            } else {
                format!("pkexec exited with status {code}: {stderr}")
            })
        }
        Err(err) => PkexecOutcome::FallbackToDesktopInstaller(format!("failed to run pkexec: {err}")),
    }
}

fn open_with_xdg(pkg_path: &Path) -> bool {
    Command::new("xdg-open")
        .arg(pkg_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}
