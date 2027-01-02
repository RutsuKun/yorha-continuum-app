use crate::config_store::auth_storage_path;
use crate::http_api::StoredAuthSession;
use crate::logging::log_backend;
use anyhow::{Context, Result};
#[cfg(not(target_os = "windows"))]
use keyring::{Entry, Error as KeyringError};
#[cfg(not(target_os = "windows"))]
use serde::{Deserialize, Serialize};
use std::fs;
use yc_shared::{current_channel, current_release_profile};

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

// ─── Encrypted Session File Store (AES-256-GCM + HKDF-SHA256) ────────────────
// Primary store on Windows (avoids CredReadW/DPAPI AV heuristics) and automatic
// fallback on macOS/Linux whenever the OS keyring (e.g. Secret Service /
// gnome-keyring-daemon) is unavailable or has no unlocked default collection.

mod encrypted_store {
    use super::*;
    use anyhow::anyhow;
    use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
    use ring::hkdf::{Salt, HKDF_SHA256};
    use ring::rand::{SecureRandom, SystemRandom};
    use sha2::{Digest, Sha256};
    use std::path::{Path, PathBuf};

    const FILE_MAGIC: &[u8; 4] = b"YCA1";
    const SALT_LEN: usize = 16;
    const NONCE_LEN: usize = 12;
    const HEADER_LEN: usize = FILE_MAGIC.len() + SALT_LEN + NONCE_LEN;
    const DOMAIN_SEPARATOR: &[u8] = b"yorha-continuum:auth-session:v1";

    pub fn encrypted_storage_path() -> PathBuf {
        auth_storage_path().with_extension("enc")
    }

    #[cfg(target_os = "windows")]
    fn machine_user_ikm(app_id: &str) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(DOMAIN_SEPARATOR);
        hasher.update(b"\0");
        hasher.update(app_id.as_bytes());
        for var in ["USERNAME", "USERDOMAIN", "COMPUTERNAME", "APPDATA"] {
            hasher.update(b"\0");
            hasher.update(var.as_bytes());
            hasher.update(b"=");
            if let Ok(val) = std::env::var(var) {
                hasher.update(val.to_ascii_lowercase().as_bytes());
            }
        }
        hasher.finalize().into()
    }

    #[cfg(not(target_os = "windows"))]
    fn machine_user_ikm(app_id: &str) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(DOMAIN_SEPARATOR);
        hasher.update(b"\0");
        hasher.update(app_id.as_bytes());
        for var in ["USER", "LOGNAME", "HOME"] {
            hasher.update(b"\0");
            hasher.update(var.as_bytes());
            hasher.update(b"=");
            if let Ok(val) = std::env::var(var) {
                hasher.update(val.as_bytes());
            }
        }
        for path in ["/etc/machine-id", "/var/lib/dbus/machine-id", "/etc/hostname"] {
            hasher.update(b"\0");
            hasher.update(path.as_bytes());
            hasher.update(b"=");
            if let Ok(val) = fs::read_to_string(path) {
                hasher.update(val.trim().as_bytes());
            }
        }
        hasher.finalize().into()
    }

    fn derive_aes_key(app_id: &str, salt_bytes: &[u8]) -> Result<LessSafeKey> {
        let ikm = machine_user_ikm(app_id);
        let salt = Salt::new(HKDF_SHA256, salt_bytes);
        let prk = salt.extract(&ikm);
        let info = [DOMAIN_SEPARATOR, app_id.as_bytes()];
        let okm = prk
            .expand(&info, &AES_256_GCM)
            .map_err(|_| anyhow!("HKDF key expansion failed"))?;
        let mut raw_key = [0u8; 32];
        okm.fill(&mut raw_key)
            .map_err(|_| anyhow!("HKDF key material fill failed"))?;
        let unbound = UnboundKey::new(&AES_256_GCM, &raw_key)
            .map_err(|_| anyhow!("failed to initialize AES-256-GCM key"))?;
        Ok(LessSafeKey::new(unbound))
    }

    fn build_aad(app_id: &str, salt: &[u8]) -> Vec<u8> {
        let mut aad = Vec::with_capacity(FILE_MAGIC.len() + salt.len() + app_id.len());
        aad.extend_from_slice(FILE_MAGIC);
        aad.extend_from_slice(salt);
        aad.extend_from_slice(app_id.as_bytes());
        aad
    }

    pub fn encrypt_session(app_id: &str, session: &StoredAuthSession) -> Result<Vec<u8>> {
        let rng = SystemRandom::new();
        let mut salt = [0u8; SALT_LEN];
        let mut nonce_bytes = [0u8; NONCE_LEN];
        rng.fill(&mut salt)
            .map_err(|_| anyhow!("failed to generate random salt"))?;
        rng.fill(&mut nonce_bytes)
            .map_err(|_| anyhow!("failed to generate random nonce"))?;

        let key = derive_aes_key(app_id, &salt)?;
        let nonce = Nonce::assume_unique_for_key(nonce_bytes);
        let aad = build_aad(app_id, &salt);

        let mut in_out =
            serde_json::to_vec(session).context("failed to serialize auth session")?;
        key.seal_in_place_append_tag(nonce, Aad::from(&aad), &mut in_out)
            .map_err(|_| anyhow!("AES-256-GCM encryption failed"))?;

        let mut out = Vec::with_capacity(HEADER_LEN + in_out.len());
        out.extend_from_slice(FILE_MAGIC);
        out.extend_from_slice(&salt);
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&in_out);
        Ok(out)
    }

    pub fn decrypt_session(app_id: &str, blob: &[u8]) -> Result<StoredAuthSession> {
        if blob.len() <= HEADER_LEN || &blob[..4] != FILE_MAGIC {
            return Err(anyhow!("invalid encrypted auth session header"));
        }
        let salt = &blob[4..4 + SALT_LEN];
        let nonce_slice = &blob[4 + SALT_LEN..HEADER_LEN];
        let mut nonce_bytes = [0u8; NONCE_LEN];
        nonce_bytes.copy_from_slice(nonce_slice);

        let key = derive_aes_key(app_id, salt)?;
        let nonce = Nonce::assume_unique_for_key(nonce_bytes);
        let aad = build_aad(app_id, salt);

        let mut ciphertext = blob[HEADER_LEN..].to_vec();
        let plaintext = key
            .open_in_place(nonce, Aad::from(&aad), &mut ciphertext)
            .map_err(|_| anyhow!("AES-256-GCM authentication/decryption failed"))?;

        serde_json::from_slice::<StoredAuthSession>(plaintext)
            .context("failed to deserialize decrypted auth session")
    }

    pub fn write_encrypted_file(path: &Path, app_id: &str, session: &StoredAuthSession) -> Result<()> {
        let blob = encrypt_session(app_id, session)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp_path = path.with_extension(format!("{}.enc", std::process::id()));
        fs::write(&tmp_path, &blob)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600));
        }
        if fs::rename(&tmp_path, path).is_err() {
            let _ = fs::remove_file(path);
            fs::rename(&tmp_path, path)?;
        }
        Ok(())
    }

    pub fn read_encrypted_file(path: &Path, app_id: &str) -> Result<Option<StoredAuthSession>> {
        if !path.exists() {
            return Ok(None);
        }
        let blob = fs::read(path)?;
        let session = decrypt_session(app_id, &blob)?;
        Ok(Some(session))
    }

    pub fn remove_encrypted_file(path: &Path) {
        if path.exists() {
            let _ = fs::remove_file(path);
        }
    }
}

/// Plaintext `auth-session.json` on disk is kept for the `dev` release profile and
/// local debug builds (`cfg!(debug_assertions)`). Production (`stable`, `nexus`) and
/// `beta` release builds use the encrypted session store on Windows.
#[cfg(target_os = "windows")]
pub fn should_use_disk_auth_file() -> bool {
    cfg!(debug_assertions) || current_channel() == "dev"
}

#[cfg(target_os = "windows")]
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

    let app_id = current_release_profile().app_id;
    let enc_path = encrypted_store::encrypted_storage_path();

    match encrypted_store::read_encrypted_file(&enc_path, &app_id) {
        Ok(Some(session)) => {
            remove_disk_auth_file();
            return Some(session);
        }
        Ok(None) => {}
        Err(err) => {
            log_backend(
                "WARN",
                "auth_store",
                &format!("Failed to read encrypted auth session ({}): {err}", enc_path.display()),
            );
        }
    }

    // One-time migration: if an older build left a plaintext `auth-session.json` on disk,
    // encrypt it into `auth-session.enc` and remove the plaintext file.
    if let Some(legacy_session) = load_from_disk_file() {
        match encrypted_store::write_encrypted_file(&enc_path, &app_id, &legacy_session) {
            Ok(()) => {
                remove_disk_auth_file();
                log_backend(
                    "INFO",
                    "auth_store",
                    "Migrated legacy auth-session.json into encrypted auth-session.enc",
                );
            }
            Err(err) => {
                log_backend(
                    "WARN",
                    "auth_store",
                    &format!("Failed to migrate legacy auth-session.json: {err}"),
                );
            }
        }
        return Some(legacy_session);
    }

    None
}

#[cfg(target_os = "windows")]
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

    let app_id = current_release_profile().app_id;
    let enc_path = encrypted_store::encrypted_storage_path();
    encrypted_store::write_encrypted_file(&enc_path, &app_id, session)?;
    remove_disk_auth_file();
    log_backend(
        "INFO",
        "auth_store",
        &format!("Saved encrypted auth session: {}", enc_path.display()),
    );
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn clear_auth_session() {
    if should_use_disk_auth_file() {
        remove_disk_auth_file();
        return;
    }

    let enc_path = encrypted_store::encrypted_storage_path();
    encrypted_store::remove_encrypted_file(&enc_path);
    remove_disk_auth_file();
}

// ─── macOS / Linux: OS keyring (Keychain / Secret Service) ────────────────────

#[cfg(not(target_os = "windows"))]
const KEYRING_CHUNK_SIZE: usize = 2048;
#[cfg(not(target_os = "windows"))]
const KEYRING_META_ACCOUNT: &str = "auth-session:meta";

#[cfg(not(target_os = "windows"))]
#[derive(Debug, Serialize, Deserialize)]
struct KeyringSessionMeta {
    chunks: usize,
}

/// Plaintext `auth-session.json` on disk is kept for the `dev` release profile and
/// local debug builds (`cfg!(debug_assertions)`). Production (`stable`, `nexus`) and
/// `beta` release builds always use the OS secure credential repository (or the
/// encrypted `auth-session.enc` store inside Flatpak).
#[cfg(not(target_os = "windows"))]
pub fn should_use_disk_auth_file() -> bool {
    cfg!(debug_assertions) || current_channel() == "dev"
}

/// Flatpak builds intentionally avoid OS keyring (`org.freedesktop.secrets`)
/// access and always store sessions in the encrypted `auth-session.enc` file.
#[cfg(not(target_os = "windows"))]
fn should_bypass_os_keyring() -> bool {
    crate::platform::get_linux_package_type() == yc_shared::LinuxPackageType::Flatpak
}

#[cfg(not(target_os = "windows"))]
fn keyring_service_name() -> String {
    current_release_profile().app_id
}

#[cfg(not(target_os = "windows"))]
fn chunk_account_name(index: usize) -> String {
    format!("auth-session:chunk:{index}")
}

#[cfg(not(target_os = "windows"))]
fn keyring_entry(service: &str, account: &str) -> Result<Entry> {
    Entry::new(service, account)
        .with_context(|| format!("failed to initialize OS keyring entry ({service}/{account})"))
}

#[cfg(not(target_os = "windows"))]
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

#[cfg(not(target_os = "windows"))]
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

#[cfg(not(target_os = "windows"))]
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

#[cfg(not(target_os = "windows"))]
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

#[cfg(not(target_os = "windows"))]
fn clear_from_keyring(service: &str) {
    let chunk_count = read_meta(service).ok().flatten().map(|m| m.chunks).unwrap_or(0);
    for idx in 0..chunk_count {
        delete_entry_ignore_missing(service, &chunk_account_name(idx));
    }
    delete_entry_ignore_missing(service, KEYRING_META_ACCOUNT);
}

#[cfg(not(target_os = "windows"))]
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
    let enc_path = encrypted_store::encrypted_storage_path();
    let mut keyring_available = !should_bypass_os_keyring();

    if keyring_available {
        match load_from_keyring(&service) {
            Ok(Some(session)) => {
                encrypted_store::remove_encrypted_file(&enc_path);
                remove_disk_auth_file();
                return Some(session);
            }
            Ok(None) => {}
            Err(err) => {
                keyring_available = false;
                log_backend(
                    "INFO",
                    "auth_store",
                    &format!(
                        "OS keyring unavailable ({err}); using encrypted auth-session.enc fallback"
                    ),
                );
            }
        }
    }

    match encrypted_store::read_encrypted_file(&enc_path, &service) {
        Ok(Some(session)) => {
            remove_disk_auth_file();
            if keyring_available && save_to_keyring(&service, &session).is_ok() {
                encrypted_store::remove_encrypted_file(&enc_path);
                log_backend(
                    "INFO",
                    "auth_store",
                    "Migrated encrypted auth-session.enc back into OS keyring",
                );
            }
            return Some(session);
        }
        Ok(None) => {}
        Err(err) => {
            log_backend(
                "WARN",
                "auth_store",
                &format!(
                    "Failed to read encrypted auth session ({}): {err}",
                    enc_path.display()
                ),
            );
        }
    }

    if let Some(legacy_session) = load_from_disk_file() {
        let migrated = if keyring_available {
            save_to_keyring(&service, &legacy_session)
                .map(|()| "OS secure credential store")
                .or_else(|_| {
                    encrypted_store::write_encrypted_file(&enc_path, &service, &legacy_session)
                        .map(|()| "encrypted auth-session.enc")
                })
        } else {
            encrypted_store::write_encrypted_file(&enc_path, &service, &legacy_session)
                .map(|()| "encrypted auth-session.enc")
        };

        match migrated {
            Ok(target) => {
                remove_disk_auth_file();
                log_backend(
                    "INFO",
                    "auth_store",
                    &format!("Migrated legacy auth-session.json into {target} and removed plaintext file"),
                );
            }
            Err(err) => {
                log_backend(
                    "WARN",
                    "auth_store",
                    &format!("Failed to migrate legacy auth-session.json: {err}"),
                );
            }
        }
        return Some(legacy_session);
    }

    None
}

#[cfg(not(target_os = "windows"))]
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
    let enc_path = encrypted_store::encrypted_storage_path();
    if should_bypass_os_keyring() {
        encrypted_store::write_encrypted_file(&enc_path, &service, session)?;
        remove_disk_auth_file();
        log_backend(
            "INFO",
            "auth_store",
            &format!("Saved encrypted auth session (Flatpak): {}", enc_path.display()),
        );
        return Ok(());
    }

    match save_to_keyring(&service, session) {
        Ok(()) => {
            encrypted_store::remove_encrypted_file(&enc_path);
            remove_disk_auth_file();
            log_backend(
                "INFO",
                "auth_store",
                &format!("Saved auth session to OS keyring (service={service})"),
            );
            Ok(())
        }
        Err(err) => {
            log_backend(
                "INFO",
                "auth_store",
                &format!(
                    "OS keyring unavailable ({err}); falling back to encrypted auth-session.enc"
                ),
            );
            encrypted_store::write_encrypted_file(&enc_path, &service, session)?;
            remove_disk_auth_file();
            log_backend(
                "INFO",
                "auth_store",
                &format!("Saved encrypted auth session: {}", enc_path.display()),
            );
            Ok(())
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn clear_auth_session() {
    if should_use_disk_auth_file() {
        remove_disk_auth_file();
        return;
    }

    let service = keyring_service_name();
    let enc_path = encrypted_store::encrypted_storage_path();
    if !should_bypass_os_keyring() {
        clear_from_keyring(&service);
    }
    encrypted_store::remove_encrypted_file(&enc_path);
    remove_disk_auth_file();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypted_session_roundtrip_and_tamper_detection() {
        let app_id = format!("yorha.continuum.test.{}", uuid::Uuid::new_v4());
        let session = StoredAuthSession {
            access_token: "a".repeat(3200),
            refresh_token: Some("r".repeat(1200)),
            id_token: Some("i".repeat(1600)),
            expires_at: 1_900_000_000,
            user: None,
        };

        let mut blob = encrypted_store::encrypt_session(&app_id, &session)
            .expect("encrypt_session should succeed");
        let loaded = encrypted_store::decrypt_session(&app_id, &blob)
            .expect("decrypt_session should succeed");
        assert_eq!(loaded.access_token, session.access_token);
        assert_eq!(loaded.refresh_token, session.refresh_token);
        assert_eq!(loaded.id_token, session.id_token);
        assert_eq!(loaded.expires_at, session.expires_at);

        // Wrong app_id must fail decryption
        assert!(encrypted_store::decrypt_session("other.app", &blob).is_err());

        // Tampered ciphertext must fail GCM authentication
        let last = blob.len() - 1;
        blob[last] ^= 0xFF;
        assert!(encrypted_store::decrypt_session(&app_id, &blob).is_err());
    }

    #[cfg(not(target_os = "windows"))]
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
