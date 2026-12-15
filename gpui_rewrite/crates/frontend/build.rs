fn main() {
    println!("cargo:rerun-if-env-changed=APP_RELEASE_CHANNEL");

    #[cfg(target_os = "windows")]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            embed_windows_icon();
        }
    }
}

#[cfg(target_os = "windows")]
fn embed_windows_icon() {
    use std::path::PathBuf;

    let default_channel = if std::env::var("PROFILE").as_deref() == Ok("debug") {
        "dev"
    } else {
        "stable"
    };
    let channel = std::env::var("APP_RELEASE_CHANNEL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| default_channel.to_string());
    let icon_dir = match channel.as_str() {
        "beta" => "icons-beta",
        "dev" => "icons-dev",
        _ => "icons",
    };

    let manifest_dir = PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR must be set"),
    );
    let icon_path = manifest_dir
        .join("..")
        .join("..")
        .join("..")
        .join("build")
        .join(icon_dir)
        .join("win")
        .join("icon.ico");

    assert!(
        icon_path.exists(),
        "Windows app icon not found at {}",
        icon_path.display()
    );

    println!("cargo:rerun-if-changed={}", icon_path.display());

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR must be set"));
    let rc_path = out_dir.join("app_icon.rc");
    let normalized_icon = icon_path.to_string_lossy().replace('\\', "/");

    // GPUI loads the Windows application/window icon from resource ID 1 (PCWSTR(1 as _)).
    let rc_contents = format!("1 ICON \"{normalized_icon}\"\n");
    std::fs::write(&rc_path, rc_contents).expect("failed to write app_icon.rc");

    embed_resource::compile(&rc_path, embed_resource::NONE)
        .manifest_required()
        .expect("failed to compile Windows icon resource");
}
