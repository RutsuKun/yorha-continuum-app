use crate::platform::app_data_dir;
use chrono::Utc;
use parking_lot::Mutex;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

struct LogFiles {
    backend: Mutex<Option<File>>,
    frontend: Mutex<Option<File>>,
}

static LOG_FILES: OnceLock<LogFiles> = OnceLock::new();

pub fn logs_dir() -> PathBuf {
    app_data_dir().join("logs")
}

pub fn initialize_logging() {
    let dir = logs_dir();
    let _ = fs::create_dir_all(&dir);

    let backend_file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(dir.join("yorha-continuum-backend.log"))
        .ok();

    let frontend_file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(dir.join("yorha-continuum-frontend.log"))
        .ok();

    let _ = LOG_FILES.set(LogFiles {
        backend: Mutex::new(backend_file),
        frontend: Mutex::new(frontend_file),
    });

    log_backend("INFO", "logging", "Logging initialized");
}

fn write_line(target: &Mutex<Option<File>>, level: &str, scope: &str, message: &str) {
    let ts = Utc::now().to_rfc3339();
    let indented = message.replace('\n', "\n    ");
    let line = format!("[{ts}] [{level}] [{scope}] {indented}\n");
    if let Some(file) = target.lock().as_mut() {
        let _ = file.write_all(line.as_bytes());
        let _ = file.flush();
    }
    eprint!("{line}");
}

pub fn log_backend(level: &str, scope: &str, message: &str) {
    if let Some(files) = LOG_FILES.get() {
        write_line(&files.backend, level, scope, message);
    } else {
        eprintln!("[{level}] [{scope}] {message}");
    }
}

pub fn log_frontend(level: &str, scope: &str, message: &str) {
    if let Some(files) = LOG_FILES.get() {
        write_line(&files.frontend, level, scope, message);
    } else {
        eprintln!("[{level}] [{scope}] {message}");
    }
}
