use anyhow::{anyhow, Result};
use std::path::PathBuf;

fn sanitize_shortcut_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "YoRHa Continuum".to_string()
    } else {
        trimmed.to_string()
    }
}

fn desktop_dir() -> Result<PathBuf> {
    dirs::desktop_dir().ok_or_else(|| anyhow!("Could not locate Desktop directory"))
}

pub fn create_desktop_shortcut(mod_id: &str, shortcut_name: &str) -> Result<String> {
    let safe_name = sanitize_shortcut_name(shortcut_name);
    let exe_path = std::env::current_exe()?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        let lnk_path = desktop_dir()?.join(format!("{safe_name}.lnk"));
        let icon_path = find_nams_icon_windows().unwrap_or_else(|| exe_path.clone());
        let ps_script = format!(
            "$ws = New-Object -ComObject WScript.Shell; \
             $s = $ws.CreateShortcut('{}'); \
             $s.TargetPath = '{}'; \
             $s.Arguments = '--launch-mod={}'; \
             $s.IconLocation = '{}'; \
             $s.Save()",
            lnk_path.display().to_string().replace('\'', "''"),
            exe_path.display().to_string().replace('\'', "''"),
            mod_id.replace('\'', "''"),
            icon_path.display().to_string().replace('\'', "''"),
        );

        let status = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &ps_script,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;
        if !status.success() {
            return Err(anyhow!("Failed to create Windows desktop shortcut"));
        }
        return Ok(lnk_path.to_string_lossy().to_string());
    }

    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::PermissionsExt;
        let app_dir = desktop_dir()?.join(format!("{safe_name}.app"));
        let contents = app_dir.join("Contents");
        let macos_dir = contents.join("MacOS");
        let resources_dir = contents.join("Resources");
        std::fs::create_dir_all(&macos_dir)?;
        std::fs::create_dir_all(&resources_dir)?;

        let slug: String = mod_id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let plist = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>{safe_name}</string>
  <key>CFBundleIdentifier</key><string>yorha.continuum.shortcut.{slug}</string>
  <key>CFBundleExecutable</key><string>launch</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
</dict>
</plist>
"#
        );
        std::fs::write(contents.join("Info.plist"), plist)?;

        let script = format!(
            "#!/bin/sh\n\"{}\" --launch-mod=\"{}\" >/dev/null 2>&1 &\n",
            exe_path.display(),
            mod_id
        );
        let launcher_script = macos_dir.join("launch");
        std::fs::write(&launcher_script, script)?;
        std::fs::set_permissions(&launcher_script, std::fs::Permissions::from_mode(0o755))?;

        if let Some(icns) = find_nams_icon_macos() {
            let _ = std::fs::copy(icns, resources_dir.join("AppIcon.icns"));
        }

        return Ok(app_dir.to_string_lossy().to_string());
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let _ = (mod_id, safe_name, exe_path);
        Err(anyhow!("Desktop shortcuts are not supported on this platform"))
    }
}

pub fn delete_desktop_shortcut(_mod_id: &str, shortcut_name: &str) -> Result<String> {
    let safe_name = sanitize_shortcut_name(shortcut_name);

    #[cfg(target_os = "windows")]
    {
        let lnk_path = desktop_dir()?.join(format!("{safe_name}.lnk"));
        if lnk_path.exists() {
            let _ = std::fs::remove_file(&lnk_path);
        }
        return Ok(lnk_path.to_string_lossy().to_string());
    }

    #[cfg(target_os = "macos")]
    {
        let app_dir = desktop_dir()?.join(format!("{safe_name}.app"));
        if app_dir.exists() {
            let _ = std::fs::remove_dir_all(&app_dir);
        }
        return Ok(app_dir.to_string_lossy().to_string());
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let _ = safe_name;
        Ok(String::new())
    }
}

#[cfg(target_os = "windows")]
fn find_nams_icon_windows() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("resources").join("nams-icons").join("win").join("icon.ico"));
            candidates.push(dir.join("nams-icons").join("win").join("icon.ico"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("build").join("nams-icons").join("win").join("icon.ico"));
        candidates.push(cwd.join("..").join("build").join("nams-icons").join("win").join("icon.ico"));
    }
    candidates.into_iter().find(|p| p.exists())
}

#[cfg(target_os = "macos")]
fn find_nams_icon_macos() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("../Resources/nams-icons/mac/icon.icns"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("build/nams-icons/mac/icon.icns"));
    }
    candidates.into_iter().find(|p| p.exists())
}
