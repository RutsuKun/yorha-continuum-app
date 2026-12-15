use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use parking_lot::Mutex;
use sysinfo::{ProcessesToUpdate, System};

const MONITORED_PROCESSES: &[&str] = &["nams.exe"];

pub fn is_game_opened() -> bool {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    for proc in sys.processes().values() {
        let name = proc.name().to_string_lossy().to_lowercase();
        let cmd = proc
            .cmd()
            .iter()
            .map(|s| s.to_string_lossy().to_lowercase())
            .collect::<Vec<_>>()
            .join(" ");
        for target in MONITORED_PROCESSES {
            if name.contains(target) || cmd.contains(target) {
                return true;
            }
        }
    }
    false
}

pub struct GameStatusMonitor {
    running: Arc<AtomicBool>,
    is_open: Arc<AtomicBool>,
    start_time: Arc<Mutex<Option<i64>>>,
}

impl GameStatusMonitor {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            is_open: Arc::new(AtomicBool::new(false)),
            start_time: Arc::new(Mutex::new(None)),
        }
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

        std::thread::Builder::new()
            .name("game-status-monitor".to_string())
            .spawn(move || {
                while running.load(Ordering::SeqCst) {
                    let currently_open = is_game_opened();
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
                    std::thread::sleep(Duration::from_secs(5));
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
