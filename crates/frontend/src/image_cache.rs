use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};

/// Cached images expire after 7 days so updated avatars/covers refresh eventually
/// while staying instantaneous across app restarts.
const CACHE_TTL: Duration = Duration::from_secs(7 * 24 * 60 * 60);

static CACHE_DIR: OnceLock<PathBuf> = OnceLock::new();

fn cache_dir() -> &'static PathBuf {
    CACHE_DIR.get_or_init(|| {
        let dir = yc_backend::config_store::cache_dir().join("images");
        let _ = fs::create_dir_all(&dir);
        dir
    })
}

fn cache_key_hex(url: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(url.as_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

const IMAGE_CACHE_EXTENSIONS: &[&str] = &["png", "jpg", "webp", "gif", "img"];

fn detect_image_ext(bytes: &[u8]) -> &'static str {
    if bytes.len() >= 8 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "png"
    } else if bytes.len() >= 3 && bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "jpg"
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        "webp"
    } else if bytes.len() >= 6 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        "gif"
    } else {
        "img"
    }
}

/// Returns cached image bytes from disk if present and within `CACHE_TTL`.
pub fn read_cached(url: &str) -> Option<Vec<u8>> {
    let dir = cache_dir();
    let key = cache_key_hex(url);
    for ext in IMAGE_CACHE_EXTENSIONS {
        let path = dir.join(format!("{key}.{ext}"));
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.len() == 0 {
            continue;
        }
        if let Ok(modified) = meta.modified() {
            if let Ok(age) = SystemTime::now().duration_since(modified) {
                if age > CACHE_TTL {
                    continue;
                }
            }
        }
        if let Ok(bytes) = fs::read(&path) {
            return Some(bytes);
        }
    }
    None
}

/// Atomically writes image bytes to the disk cache using the detected image extension
/// (`.png`/`.jpg`/`.webp`/`.gif`) so cached images are never written as opaque `.tmp` files.
pub fn write_cached(url: &str, bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    let dir = cache_dir();
    let _ = fs::create_dir_all(dir);
    let key = cache_key_hex(url);
    let ext = detect_image_ext(bytes);
    let final_path = dir.join(format!("{key}.{ext}"));
    let staging_path = dir.join(format!("{key}.{}.{ext}", std::process::id()));

    if fs::write(&staging_path, bytes).is_ok() {
        if fs::rename(&staging_path, &final_path).is_err() {
            let _ = fs::remove_file(&final_path);
            let _ = fs::rename(&staging_path, &final_path);
        }
    } else {
        let _ = fs::remove_file(&staging_path);
    }
}

const BGRA_MAGIC: &[u8; 4] = b"YBG1";

fn bgra_cache_path(url: &str, variant: &str) -> PathBuf {
    cache_dir().join(format!("{}.{variant}.bgra", cache_key_hex(url)))
}

/// Reads a pre-processed BGRA `RenderImage` buffer from disk if present and within `CACHE_TTL`.
/// Avoids PNG/JPEG decoding, resizing, and blurring on subsequent loads.
pub fn read_cached_bgra(url: &str, variant: &str) -> Option<(u32, u32, Vec<u8>)> {
    let path = bgra_cache_path(url, variant);
    let meta = fs::metadata(&path).ok()?;
    if meta.len() < 12 {
        return None;
    }
    if let Ok(modified) = meta.modified() {
        if let Ok(age) = SystemTime::now().duration_since(modified) {
            if age > CACHE_TTL {
                return None;
            }
        }
    }
    let mut raw = fs::read(&path).ok()?;
    if raw.len() < 12 || &raw[0..4] != BGRA_MAGIC {
        return None;
    }
    let width = u32::from_le_bytes(raw[4..8].try_into().ok()?);
    let height = u32::from_le_bytes(raw[8..12].try_into().ok()?);
    let expected_len = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if raw.len() != 12 + expected_len {
        return None;
    }
    raw.drain(0..12);
    Some((width, height, raw))
}

/// Atomically writes a pre-processed BGRA buffer (`YBG1` + width + height + pixels) to disk.
pub fn write_cached_bgra(url: &str, variant: &str, width: u32, height: u32, bgra: &[u8]) {
    if bgra.is_empty() || width == 0 || height == 0 {
        return;
    }
    let dir = cache_dir();
    let _ = fs::create_dir_all(dir);
    let key = cache_key_hex(url);
    let final_path = dir.join(format!("{key}.{variant}.bgra"));
    let tmp_path = dir.join(format!("{key}.{variant}.{}.bgra", std::process::id()));

    let mut buf = Vec::with_capacity(12 + bgra.len());
    buf.extend_from_slice(BGRA_MAGIC);
    buf.extend_from_slice(&width.to_le_bytes());
    buf.extend_from_slice(&height.to_le_bytes());
    buf.extend_from_slice(bgra);

    if fs::write(&tmp_path, &buf).is_ok() {
        if fs::rename(&tmp_path, &final_path).is_err() {
            let _ = fs::remove_file(&final_path);
            let _ = fs::rename(&tmp_path, &final_path);
        }
    } else {
        let _ = fs::remove_file(&tmp_path);
    }
}
