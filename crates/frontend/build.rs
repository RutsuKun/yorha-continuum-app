fn main() {
    println!("cargo:rerun-if-env-changed=APP_RELEASE_CHANNEL");
    println!("cargo:rerun-if-env-changed=APP_VERSION");

    #[cfg(target_os = "windows")]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            embed_windows_resources();
        }
    }
}

#[cfg(target_os = "windows")]
fn parse_version_quad(version: &str) -> (u16, u16, u16, u16) {
    let clean = version.split(['-', '+']).next().unwrap_or(version);
    let mut parts = clean
        .split('.')
        .map(|p| p.parse::<u16>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);
    let build = parts.next().unwrap_or(0);
    (major, minor, patch, build)
}

#[cfg(target_os = "windows")]
fn escape_rc_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\"\"")
}

#[cfg(target_os = "windows")]
fn embed_windows_resources() {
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
    let (icon_dir, product_name, file_description, internal_name, original_filename) =
        match channel.as_str() {
            "beta" => (
                "icons-beta",
                "YoRHa Continuum Beta",
                "YoRHa: Continuum Beta",
                "yorha-continuum",
                "yorha-continuum.exe",
            ),
            "dev" => (
                "icons-dev",
                "YoRHa Continuum Dev",
                "YoRHa: Continuum Dev",
                "yorha-continuum",
                "yorha-continuum.exe",
            ),
            "nexus" => (
                "icons",
                "YoRHa Network",
                "YoRHa: Network",
                "yorha-network",
                "yorha-network.exe",
            ),
            _ => (
                "icons",
                "YoRHa Continuum",
                "YoRHa: Continuum",
                "yorha-continuum",
                "yorha-continuum.exe",
            ),
        };

    let version = std::env::var("APP_VERSION")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| {
            std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "3.0.0".to_string())
        });
    let (v1, v2, v3, v4) = parse_version_quad(&version);
    let file_version_str = format!("{v1}.{v2}.{v3}.{v4}");

    let manifest_dir = PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR must be set"),
    );
    let icon_path = manifest_dir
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

    let desc_esc = escape_rc_str(file_description);
    let prod_esc = escape_rc_str(product_name);
    let ver_esc = escape_rc_str(&version);
    let fver_esc = escape_rc_str(&file_version_str);

    // GPUI loads the Windows application/window icon from resource ID 1 (PCWSTR(1 as _)).
    let rc_contents = format!(
        r#"1 ICON "{normalized_icon}"

1 VERSIONINFO
FILEVERSION {v1},{v2},{v3},{v4}
PRODUCTVERSION {v1},{v2},{v3},{v4}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "YoRHa: Continuum"
            VALUE "Comments", "{desc_esc}"
            VALUE "FileDescription", "{desc_esc}"
            VALUE "FileVersion", "{fver_esc}"
            VALUE "InternalName", "{internal_name}"
            VALUE "LegalCopyright", "Copyright (C) YoRHa: Continuum"
            VALUE "OriginalFilename", "{original_filename}"
            VALUE "ProductName", "{prod_esc}"
            VALUE "ProductVersion", "{ver_esc}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#
    );
    std::fs::write(&rc_path, rc_contents).expect("failed to write app_icon.rc");

    embed_resource::compile(&rc_path, embed_resource::NONE)
        .manifest_required()
        .expect("failed to compile Windows icon and version resource");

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
