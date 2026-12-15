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

    // Extract the 256x256 PNG frame from icon.ico so runtime code can downscale it
    // with Lanczos3 to exact DPI-aware SM_CXICON / SM_CXSMICON dimensions.
    let ico_bytes = std::fs::read(&icon_path).expect("failed to read icon.ico");
    let png_frame = extract_png_frame_from_ico(&ico_bytes)
        .expect("Windows icon.ico must contain a 256x256 PNG frame");
    std::fs::write(out_dir.join("app_icon_256.png"), png_frame)
        .expect("failed to write app_icon_256.png");
}

#[cfg(target_os = "windows")]
fn extract_png_frame_from_ico(ico: &[u8]) -> Option<&[u8]> {
    if ico.len() < 6 {
        return None;
    }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut best: Option<(u32, &[u8])> = None;
    for i in 0..count {
        let off = 6 + i * 16;
        if off + 16 > ico.len() {
            break;
        }
        let w = if ico[off] == 0 { 256 } else { ico[off] as u32 };
        let size = u32::from_le_bytes([ico[off + 8], ico[off + 9], ico[off + 10], ico[off + 11]])
            as usize;
        let img_off =
            u32::from_le_bytes([ico[off + 12], ico[off + 13], ico[off + 14], ico[off + 15]])
                as usize;
        if img_off + size <= ico.len() {
            let slice = &ico[img_off..img_off + size];
            if slice.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
                if best.map(|(bw, _)| w > bw).unwrap_or(true) {
                    best = Some((w, slice));
                }
            }
        }
    }
    best.map(|(_, s)| s)
}
