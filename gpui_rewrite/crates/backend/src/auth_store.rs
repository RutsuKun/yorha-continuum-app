use crate::config_store::auth_storage_path;
use crate::http_api::StoredAuthSession;
use crate::logging::log_backend;
use anyhow::{Context, Result};
use keyring::{Entry, Error as KeyringError};
use serde::{Deserialize, Serialize};
use std::fs;
use yorha_shared::{current_channel, current_release_profile};

/// Windows Credential Manager enforces a 2,560-byte limit per `CRED_TYPE_GENERIC` blob.
/// Chunking compact JSON bytes into 2,048-byte segments stays safely below the limit on
/// Windows while working identically on macOS Keychain and Linux Secret Service.
const KEYRING_CHUNK_SIZE: usize = 2048;
const KEYRING_META_ACCOUNT: &str = "auth-session:meta";

#[derive(Debug, Serialize, Deserialize)]
struct KeyringSessionMeta {
    chunks: usize,
}

/// Plaintext `auth-session.json` on disk is kept for the `dev` release profile and
/// local debug builds (`cfg!(debug_assertions)`). Production (`stable`, `nexus`) and
/// `beta` release builds always use the OS secure credential repository.
pub fn should_use_disk_auth_file() -> bool {
    cfg!(debug_assertions) || current_channel() == "dev"
}

fn keyring_service_name() -> String {
    current_release_profile().app_id
}

fn chunk_account_name(index: usize) -> String {
    format!("auth-session:chunk:{index}")
}

fn keyring_entry(service: &str, account: &str) -> Result<Entry> {
    Entry::new(service, account)
        .with_context(|| format!("failed to initialize OS keyring entry ({service}/{account})"))
}

fn delete_entry_ignore_missing(service: &str, account: &str) {
    if let Ok(entry) = Entry::new(service, account) {
        match entry.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => {}
            Err(err) => {
                log_backend(
                    "WARN",
                    "auth_store",
                    &format!("Failed to delete keyring entry {service}/{account}: {err}"),
                );
            }
        }
    }
}

fn read_meta(service: &str) -> Result<Option<KeyringSessionMeta>> {
    let entry = keyring_entry(service, KEYRING_META_ACCOUNT)?;
    match entry.get_secret() {
        Ok(bytes) => {
            let meta = serde_json::from_slice::<KeyringSessionMeta>(&bytes)
                .context("failed to decode keyring session metadata")?;
            Ok(Some(meta))
        }
        Err(KeyringError::NoEntry) => Ok(None),
        Err(err) => Err(err.into()),
    }
}

fn load_from_keyring(service: &str) -> Result<Option<StoredAuthSession>> {
    let Some(meta) = read_meta(service)? else {
        return Ok(None);
    };
    if meta.chunks == 0 {
        return Ok(None);
    }

    let mut payload = Vec::with_capacity(meta.chunks * KEYRING_CHUNK_SIZE);
    for idx in 0..meta.chunks {
        let account = chunk_account_name(idx);
        let entry = keyring_entry(service, &account)?;
        match entry.get_secret() {
            Ok(chunk) => payload.extend_from_slice(&chunk),
            Err(KeyringError::NoEntry) => {
                log_backend(
                    "WARN",
                    "auth_store",
                    &format!("Missing keyring chunk {idx}/{} for {service}; clearing session", meta.chunks),
                );
                clear_from_keyring(service);
                return Ok(None);
            }
            Err(err) => return Err(err.into()),
        }
    }

    let session = serde_json::from_slice::<StoredAuthSession>(&payload)
        .context("failed to deserialize auth session from OS keyring")?;
    Ok(Some(session))
}

fn save_to_keyring(service: &str, session: &StoredAuthSession) -> Result<()> {
    let payload = serde_json::to_vec(session).context("failed to serialize auth session")?;
    let previous_chunks = read_meta(service).ok().flatten().map(|m| m.chunks).unwrap_or(0);

    let chunks: Vec<&[u8]> = payload.chunks(KEYRING_CHUNK_SIZE).collect();
    for (idx, chunk) in chunks.iter().enumerate() {
        let account = chunk_account_name(idx);
        let entry = keyring_entry(service, &account)?;
        entry
            .set_secret(chunk)
            .with_context(|| format!("failed to write keyring chunk {idx}"))?;
    }

    let meta_bytes = serde_json::to_vec(&KeyringSessionMeta {
        chunks: chunks.len(),
    })?;
    let meta_entry = keyring_entry(service, KEYRING_META_ACCOUNT)?;
    meta_entry
        .set_secret(&meta_bytes)
        .context("failed to write keyring session metadata")?;

    for stale_idx in chunks.len()..previous_chunks {
        delete_entry_ignore_missing(service, &chunk_account_name(stale_idx));
    }

    Ok(())
}

fn clear_from_keyring(service: &str) {
    let chunk_count = read_meta(service).ok().flatten().map(|m| m.chunks).unwrap_or(0);
    for idx in 0..chunk_count {
        delete_entry_ignore_missing(service, &chunk_account_name(idx));
    }
    delete_entry_ignore_missing(service, KEYRING_META_ACCOUNT);
}

fn remove_disk_auth_file() {
    let path = auth_storage_path();
    if path.exists() {
        let _ = fs::remove_file(path);
    }
}

fn load_from_disk_file() -> Option<StoredAuthSession> {
    let path = auth_storage_path();
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn load_auth_session() -> Option<StoredAuthSession> {
    if should_use_disk_auth_file() {
        let path = auth_storage_path();
        let session = load_from_disk_file();
        log_backend(
            "INFO",
            "auth_store",
            &format!(
                "load_auth_session (disk): path={}, found={}",
                path.display(),
                session.is_some()
            ),
        );
        return session;
    }

    let service = keyring_service_name();
    match load_from_keyring(&service) {
        Ok(Some(session)) => {
            // Ensure no stale plaintext session file remains on disk.
            remove_disk_auth_file();
            return Some(session);
        }
        Ok(None) => {}
        Err(err) => {
            log_backend(
                "WARN",
                "auth_store",
                &format!("Failed to read auth session from OS keyring: {err}"),
            );
        }
    }

    // One-time migration: if an older build left a plaintext `auth-session.json` on disk,
    // move it into the OS credential store and delete the plaintext file.
    if let Some(legacy_session) = load_from_disk_file() {
        match save_to_keyring(&service, &legacy_session) {
            Ok(()) => {
                remove_disk_auth_file();
                log_backend(
                    "INFO",
                    "auth_store",
                    "Migrated legacy auth-session.json into OS secure credential store and removed plaintext file",
                );
            }
            Err(err) => {
                log_backend(
                    "WARN",
                    "auth_store",
                    &format!("Failed to migrate legacy auth-session.json into OS keyring: {err}"),
                );
            }
        }
        return Some(legacy_session);
    }

    None
}

pub fn save_auth_session(session: &StoredAuthSession) -> Result<()> {
    if should_use_disk_auth_file() {
        let path = auth_storage_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, serde_json::to_string_pretty(session)?)?;
        log_backend(
            "INFO",
            "auth_store",
            &format!("Saved auth session to disk: {}", path.display()),
        );
        return Ok(());
    }

    let service = keyring_service_name();
    save_to_keyring(&service, session)?;
    remove_disk_auth_file();
    log_backend(
        "INFO",
        "auth_store",
        &format!("Saved auth session to OS keyring (service={service})"),
    );
    Ok(())
}

pub fn clear_auth_session() {
    if should_use_disk_auth_file() {
        remove_disk_auth_file();
        return;
    }

    let service = keyring_service_name();
    clear_from_keyring(&service);
    remove_disk_auth_file();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyring_roundtrip_handles_large_chunked_sessions() {
        let service = format!("yorha.continuum.test.{}", uuid::Uuid::new_v4());
        let session = StoredAuthSession {
            access_token: "a".repeat(3200),
            refresh_token: Some("r".repeat(1200)),
            id_token: Some("i".repeat(1600)),
            expires_at: 1_900_000_000,
            user: None,
        };

        save_to_keyring(&service, &session).expect("save to OS keyring should succeed");
        let loaded = load_from_keyring(&service)
            .expect("load from OS keyring should succeed")
            .expect("session should exist in OS keyring");
        assert_eq!(loaded.access_token, session.access_token);
        assert_eq!(loaded.refresh_token, session.refresh_token);
        assert_eq!(loaded.id_token, session.id_token);
        assert_eq!(loaded.expires_at, session.expires_at);

        // Shrink session to verify stale chunks are cleaned up cleanly
        let small = StoredAuthSession {
            access_token: "short".to_string(),
            refresh_token: None,
            id_token: None,
            expires_at: 1_900_000_001,
            user: None,
        };
        save_to_keyring(&service, &small).expect("overwrite with smaller session should succeed");
        let loaded_small = load_from_keyring(&service)
            .expect("load smaller session should succeed")
            .expect("smaller session should exist");
        assert_eq!(loaded_small.access_token, "short");

        clear_from_keyring(&service);
        assert!(
            load_from_keyring(&service)
                .expect("load after clear should succeed")
                .is_none(),
            "session should be removed after clear"
        );
    }
}
