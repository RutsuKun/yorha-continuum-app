use anyhow::{anyhow, Result};
use parking_lot::Mutex;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use yc_shared::{is_nexus_mods_build, NexusBundledManifest};

static CACHED_MANIFEST: OnceLock<Mutex<Option<NexusBundledManifest>>> = OnceLock::new();

pub fn nexus_bundle_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidates = [
                // Windows portable/installer & Linux .tar.gz
                dir.join("resources").join("nexus-mods"),
                // macOS .app bundle (Contents/MacOS -> Contents/Resources/nexus-mods)
                dir.join("../Resources/nexus-mods"),
                // Linux AppImage ($APPDIR/usr/bin -> $APPDIR/usr/share/nexus-mods)
                dir.join("../share/nexus-mods"),
                // Linux .deb / .rpm (/usr/bin -> /usr/share/yorha-network-app/nexus-mods)
                dir.join("../share/yorha-network-app/nexus-mods"),
                // Linux .snap ($SNAP/bin -> $SNAP/usr/share/nexus-mods)
                dir.join("../usr/share/nexus-mods"),
            ];
            for candidate in candidates {
                if candidate.exists() {
                    return candidate;
                }
            }
        }
    }
    for env_var in ["APPDIR", "SNAP"] {
        if let Some(root) = std::env::var_os(env_var) {
            let candidate = PathBuf::from(root).join("usr/share/nexus-mods");
            if candidate.exists() {
                return candidate;
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let local = cwd.join("build").join("nexus-mods");
        if local.exists() {
            return local;
        }
        let parent = cwd.join("..").join("build").join("nexus-mods");
        if parent.exists() {
            return parent;
        }
    }
    PathBuf::from("build/nexus-mods")
}

pub fn get_nexus_bundled_manifest() -> Result<Option<NexusBundledManifest>> {
    if !is_nexus_mods_build() {
        return Ok(None);
    }

    let cache = CACHED_MANIFEST.get_or_init(|| Mutex::new(None));
    if let Some(existing) = cache.lock().clone() {
        return Ok(Some(existing));
    }

    let path = nexus_bundle_dir().join("bundled-manifest.json");
    if !path.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path)?;
    let parsed: NexusBundledManifest = serde_json::from_str(&text)?;
    *cache.lock() = Some(parsed.clone());
    Ok(Some(parsed))
}

pub fn install_nexus_bundled_file(manifest_id: &str, target_path: &Path) -> Result<()> {
    if !is_nexus_mods_build() {
        return Err(anyhow!("Bundled Nexus files are only available in Nexus builds"));
    }
    let manifest = get_nexus_bundled_manifest()?
        .ok_or_else(|| anyhow!("Bundled Nexus manifest not found"))?;
    let item = manifest
        .items
        .get(manifest_id)
        .ok_or_else(|| anyhow!("Bundled Nexus item '{manifest_id}' not found"))?;

    // Path traversal guard: item.file must be a single filename
    let file_name = Path::new(&item.file)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    if file_name != item.file || file_name.is_empty() {
        return Err(anyhow!("Invalid bundled file path: {}", item.file));
    }

    let source = nexus_bundle_dir().join(file_name);
    if !source.exists() {
        return Err(anyhow!("Bundled file missing on disk: {}", source.display()));
    }

    if let Some(parent) = target_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::copy(&source, target_path)?;
    Ok(())
}
