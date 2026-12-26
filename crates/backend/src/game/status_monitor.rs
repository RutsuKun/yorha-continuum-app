use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use parking_lot::Mutex;
#[cfg(not(target_os = "windows"))]
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[cfg(not(target_os = "windows"))]
const MONITORED_PROCESSES: &[&str] = &["nams.exe"];

pub fn is_game_opened() -> bool {
    #[cfg(target_os = "windows")]
    {
        false
    }

    #[cfg(not(target_os = "windows"))]
    {
        let mut sys = System::new();
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
        );
        for proc in sys.processes().values() {
            let name = proc.name().to_string_lossy().to_ascii_lowercase();
            if MONITORED_PROCESSES.iter().any(|target| name == *target) {
                return true;
            }
            let is_compat_runner = name.contains("wine")
                || name.contains("proton")
                || name.contains("crossover")
                || name.contains("umu");
            if is_compat_runner {
                for arg in proc.cmd() {
                    let arg_lower = arg.to_string_lossy().to_ascii_lowercase();
                    let basename = arg_lower
                        .trim_matches(['"', '\''])
                        .rsplit(['/', '\\'])
                        .next();
                    if let Some(base) = basename {
                        if MONITORED_PROCESSES.iter().any(|target| base == *target) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}

pub struct GameStatusMonitor {
    running: Arc<AtomicBool>,
    is_open: Arc<AtomicBool>,
    start_time: Arc<Mutex<Option<i64>>>,
    tracked_children: Arc<Mutex<Vec<Child>>>,
}

impl GameStatusMonitor {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            is_open: Arc::new(AtomicBool::new(false)),
            start_time: Arc::new(Mutex::new(None)),
            tracked_children: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn track_child(&self, child: Child) {
        self.tracked_children.lock().push(child);
    }

    pub fn is_open(&self) -> bool {
        self.is_open.load(Ordering::SeqCst)
    }

    pub fn start_time(&self) -> Option<i64> {
        *self.start_time.lock()
    }

    pub fn start<F>(&self, on_change: F)
    where
        F: Fn(bool, Option<i64>) + Send + Sync + 'static,
    {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }
        let running = self.running.clone();
        let is_open = self.is_open.clone();
        let start_time = self.start_time.clone();
        let tracked_children = self.tracked_children.clone();

        std::thread::Builder::new()
            .name("game-status-monitor".to_string())
            .spawn(move || {
                while running.load(Ordering::SeqCst) {
                    let has_tracked_alive = {
                        let mut children = tracked_children.lock();
                        children.retain_mut(|c| matches!(c.try_wait(), Ok(None)));
                        !children.is_empty()
                    };
                    #[cfg(target_os = "windows")]
                    let currently_open = has_tracked_alive;
                    #[cfg(not(target_os = "windows"))]
                    let currently_open = has_tracked_alive || is_game_opened();

                    let prev = is_open.swap(currently_open, Ordering::SeqCst);
                    if currently_open != prev {
                        let ts = if currently_open {
                            let now = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_secs() as i64)
                                .ok();
                            *start_time.lock() = now;
                            now
                        } else {
                            *start_time.lock() = None;
                            None
                        };
                        on_change(currently_open, ts);
                    }
                    std::thread::sleep(Duration::from_secs(2));
                }
            })
            .ok();
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }
}

impl Default for GameStatusMonitor {
    fn default() -> Self {
        Self::new()
    }
}
