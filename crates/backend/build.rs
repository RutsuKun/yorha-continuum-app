use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DEFAULT_MANIFESTS_URL: &str = "https://releases.yasupa.de/manifests.json";
const OUTPUT_FILE_NAME: &str = "default_manifests.json";

fn write_if_changed(path: &std::path::Path, contents: &str) {
    if fs::read_to_string(path).ok().as_deref() == Some(contents) {
        return;
    }
    fs::write(path, contents).expect("failed to write default_manifests.json");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=YORHA_DEFAULT_MANIFESTS_PATH");
    println!("cargo:rerun-if-env-changed=YORHA_MANIFESTS_URL");
    println!("cargo:rerun-if-env-changed=YORHA_MANIFESTS_BUILD_TS");
    println!("cargo:rerun-if-env-changed=YORHA_ALLOW_EMPTY_DEFAULT_MANIFESTS");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR must be set"));
    let out_path = out_dir.join(OUTPUT_FILE_NAME);

    // 1. Explicit local file override (useful for offline/CI builds).
    if let Ok(override_path) = std::env::var("YORHA_DEFAULT_MANIFESTS_PATH") {
        let trimmed = override_path.trim();
        if !trimmed.is_empty() {
            let path = PathBuf::from(trimmed);
            println!("cargo:rerun-if-changed={}", path.display());
            let raw = fs::read_to_string(&path).unwrap_or_else(|e| {
                panic!(
                    "Failed to read YORHA_DEFAULT_MANIFESTS_PATH ({}): {e}",
                    path.display()
                )
            });
            validate_manifests_json(&raw, false).unwrap_or_else(|e| {
                panic!(
                    "Invalid JSON in YORHA_DEFAULT_MANIFESTS_PATH ({}): {e}",
                    path.display()
                )
            });
            write_if_changed(&out_path, &raw);
            return;
        }
    }

    // 2. Fetch live manifests.json during build.
    let base_url = std::env::var("YORHA_MANIFESTS_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_MANIFESTS_URL.to_string());

    match fetch_manifests_json(&base_url) {
        Ok(raw) => {
            let normalized = raw
                .replace("http://releases.yasupa.de/", "https://releases.yasupa.de/")
                .replace("http://launcher-updates.yasupa.de/", "https://launcher-updates.yasupa.de/");
            write_if_changed(&out_path, &normalized);
        }
        Err(fetch_err) => {
            // 3. Reuse previously fetched OUT_DIR copy if valid and non-empty.
            if let Ok(existing) = fs::read_to_string(&out_path) {
                if validate_manifests_json(&existing, true).is_ok() {
                    println!(
                        "cargo:warning=Failed to fetch manifests.json from {base_url} ({fetch_err}); reusing previously downloaded default_manifests.json"
                    );
                    return;
                }
            }

            let is_release = std::env::var("PROFILE").as_deref() == Ok("release");
            let allow_empty =
                std::env::var("YORHA_ALLOW_EMPTY_DEFAULT_MANIFESTS").as_deref() == Ok("1");

            if is_release && !allow_empty {
                panic!(
                    "Failed to retrieve default manifests.json from {base_url} during release build: {fetch_err}. \
                     Ensure network access is available, set YORHA_DEFAULT_MANIFESTS_PATH to a local manifests.json file, \
                     or set YORHA_ALLOW_EMPTY_DEFAULT_MANIFESTS=1 to override."
                );
            }

            println!(
                "cargo:warning=Failed to fetch default manifests.json from {base_url} ({fetch_err}); embedding empty fallback for non-release build"
            );
            fs::write(&out_path, "[]").expect("failed to write fallback default_manifests.json");
        }
    }
}

fn fetch_manifests_json(base_url: &str) -> Result<String, String> {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let separator = if base_url.contains('?') { '&' } else { '?' };
    let url = format!("{base_url}{separator}_t={ts}");

    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build();
    let agent: ureq::Agent = config.into();

    let mut response = agent
        .get(&url)
        .header("Cache-Control", "no-store")
        .call()
        .map_err(|e| format!("HTTP request failed: {e}"))?;

    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("failed to read response body: {e}"))?;

    validate_manifests_json(&body, true)?;
    Ok(body)
}

fn validate_manifests_json(raw: &str, require_non_empty: bool) -> Result<(), String> {
    let parsed: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("JSON parse error: {e}"))?;
    let arr = parsed
        .as_array()
        .ok_or_else(|| "expected top-level JSON array".to_string())?;
    if require_non_empty && arr.is_empty() {
        return Err("manifests.json array is empty".to_string());
    }
    if !arr.iter().all(|item| item.is_object()) {
        return Err("expected every entry in manifests.json to be a JSON object".to_string());
    }
    Ok(())
}
