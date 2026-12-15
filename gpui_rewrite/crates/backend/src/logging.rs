use crate::platform::app_data_dir;
use chrono::{DateTime, Local, Utc};
use parking_lot::Mutex;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;

const ACTIVE_LOG_FILE: &str = "yorha-continuum.log";
const ARCHIVED_LOG_PREFIX: &str = "yorha-continuum-";
const LOG_EXTENSION: &str = ".log";
const LEGACY_LOG_FILES: &[&str] = &[
    "yorha-continuum-backend.log",
    "yorha-continuum-frontend.log",
];
const MAX_LOG_FILES: usize = 5;

static LOG_FILE: OnceLock<Mutex<Option<File>>> = OnceLock::new();

pub fn logs_dir() -> PathBuf {
    app_data_dir().join("logs")
}

fn next_archived_log_path(dir: &Path, stamp: &str) -> PathBuf {
    let base = dir.join(format!("{ARCHIVED_LOG_PREFIX}{stamp}{LOG_EXTENSION}"));
    if !base.exists() {
        return base;
    }
    let mut counter = 1u32;
    loop {
        let candidate = dir.join(format!(
            "{ARCHIVED_LOG_PREFIX}{stamp}-{counter}{LOG_EXTENSION}"
        ));
        if !candidate.exists() {
            return candidate;
        }
        counter += 1;
    }
}

fn prepare_log_directory(dir: &Path) -> PathBuf {
    let _ = fs::create_dir_all(dir);

    // Remove legacy separate backend/frontend log files if present.
    for legacy in LEGACY_LOG_FILES {
        let legacy_path = dir.join(legacy);
        if legacy_path.exists() {
            let _ = fs::remove_file(legacy_path);
        }
    }

    // Rotate the existing active log file by appending a timestamp suffix.
    let active_path = dir.join(ACTIVE_LOG_FILE);
    if active_path.is_file() {
        let stamp = fs::metadata(&active_path)
            .and_then(|meta| meta.modified())
            .map(DateTime::<Local>::from)
            .unwrap_or_else(|_| Local::now())
            .format("%Y%m%d-%H%M%S")
            .to_string();
        let archived_path = next_archived_log_path(dir, &stamp);
        let _ = fs::rename(&active_path, archived_path);
    }

    // Keep only the most recent archived logs so total log files (including the new active log) <= MAX_LOG_FILES.
    let max_archived = MAX_LOG_FILES.saturating_sub(1);
    if let Ok(entries) = fs::read_dir(dir) {
        let mut archived: Vec<(SystemTime, String, PathBuf)> = entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                if !path.is_file() {
                    return None;
                }
                let name = path.file_name()?.to_string_lossy().to_string();
                if !name.starts_with(ARCHIVED_LOG_PREFIX) || !name.ends_with(LOG_EXTENSION) {
                    return None;
                }
                let modified = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                Some((modified, name, path))
            })
            .collect();

        // Sort newest first (by modified timestamp, then file stem descending as tie-breaker).
        archived.sort_by(|a, b| {
            let a_stem = a.1.strip_suffix(LOG_EXTENSION).unwrap_or(&a.1);
            let b_stem = b.1.strip_suffix(LOG_EXTENSION).unwrap_or(&b.1);
            b.0.cmp(&a.0).then_with(|| b_stem.cmp(a_stem))
        });

        for (_, _, old_path) in archived.into_iter().skip(max_archived) {
            let _ = fs::remove_file(old_path);
        }
    }

    active_path
}

pub fn initialize_logging() {
    let dir = logs_dir();
    let active_path = prepare_log_directory(&dir);

    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(active_path)
        .ok();

    let _ = LOG_FILE.set(Mutex::new(file));

    log_message("INFO", "logging", "Logging initialized");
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

pub fn log_message(level: &str, scope: &str, message: &str) {
    if let Some(file) = LOG_FILE.get() {
        write_line(file, level, scope, message);
    } else {
        eprintln!("[{level}] [{scope}] {message}");
    }
}

pub fn log_backend(level: &str, scope: &str, message: &str) {
    log_message(level, scope, message);
}

pub fn log_frontend(level: &str, scope: &str, message: &str) {
    log_message(level, scope, message);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    fn temp_test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "yorha_logging_test_{name}_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn removes_legacy_logs_and_rotates_keeping_five_most_recent() {
        let dir = temp_test_dir("rotate_and_prune");

        // Legacy backend/frontend logs should be removed.
        fs::write(dir.join("yorha-continuum-backend.log"), "old backend").unwrap();
        fs::write(dir.join("yorha-continuum-frontend.log"), "old frontend").unwrap();
        // Unrelated file (like diagnostics report) should be untouched.
        fs::write(dir.join("diagnostics-20261215-000000.txt"), "diag").unwrap();

        // Simulate 7 consecutive app startups.
        for run in 1..=7 {
            let active = prepare_log_directory(&dir);
            fs::write(&active, format!("run {run}\n")).unwrap();
            // Small sleep so modified timestamps differ across runs.
            thread::sleep(Duration::from_millis(15));
        }

        assert!(!dir.join("yorha-continuum-backend.log").exists());
        assert!(!dir.join("yorha-continuum-frontend.log").exists());
        assert!(dir.join("diagnostics-20261215-000000.txt").exists());

        let log_files: Vec<PathBuf> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("log"))
            .collect();

        // 1 active log + 4 archived logs = 5 total.
        assert_eq!(log_files.len(), MAX_LOG_FILES);
        assert!(dir.join(ACTIVE_LOG_FILE).exists());

        let contents: Vec<String> = log_files
            .iter()
            .map(|p| fs::read_to_string(p).unwrap())
            .collect();
        for expected_run in 3..=7 {
            assert!(
                contents.iter().any(|c| c.contains(&format!("run {expected_run}"))),
                "expected run {expected_run} to be kept, got {contents:?}"
            );
        }
        assert!(!contents.iter().any(|c| c.contains("run 1")));
        assert!(!contents.iter().any(|c| c.contains("run 2")));

        let _ = fs::remove_dir_all(&dir);
    }
}
