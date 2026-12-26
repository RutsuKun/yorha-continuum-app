use std::path::PathBuf;
use sysinfo::System;
use yc_shared::{
    current_platform_slug, current_release_profile, EnvironmentInfo, EnvironmentVersions,
    LinuxPackageType, OsType,
};

pub fn get_os_type() -> OsType {
    OsType::current()
}

pub fn app_data_root() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        dirs::config_dir()
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."))
    }
    #[cfg(target_os = "macos")]
    {
        dirs::home_dir()
            .map(|h| h.join("Library").join("Application Support"))
            .unwrap_or_else(|| PathBuf::from("."))
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        dirs::data_dir()
            .or_else(|| dirs::home_dir().map(|h| h.join(".local").join("share")))
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

pub fn app_data_dir() -> PathBuf {
    let profile = current_release_profile();
    app_data_root().join(&profile.app_data_directory)
}

pub fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

pub fn is_packaged() -> bool {
    if std::env::var("YORHA_DEV_MODE").ok().as_deref() == Some("1") {
        return false;
    }
    !cfg!(debug_assertions)
}

pub fn get_linux_package_type() -> LinuxPackageType {
    if !cfg!(target_os = "linux") {
        return LinuxPackageType::Native;
    }
    if std::env::var_os("APPIMAGE").is_some() || std::env::var_os("APPDIR").is_some() {
        return LinuxPackageType::AppImage;
    }
    if std::env::var_os("FLATPAK_ID").is_some()
        || std::path::Path::new("/.flatpak-info").exists()
    {
        return LinuxPackageType::Flatpak;
    }
    if std::env::var_os("SNAP").is_some() || std::env::var_os("SNAP_NAME").is_some() {
        return LinuxPackageType::Snap;
    }
    LinuxPackageType::Native
}

pub fn get_environment_info() -> EnvironmentInfo {
    let profile = current_release_profile();
    // Use System::new() instead of System::new_all() so sysinfo doesn't enumerate all
    // processes (including lsass.exe) when we only need memory and CPU info.
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_cpu_all();

    let cpu_model = sys.cpus().first().map(|c| c.brand().trim().to_string());
    let endianness = if cfg!(target_endian = "little") {
        "LE".to_string()
    } else {
        "BE".to_string()
    };

    EnvironmentInfo {
        app_name: profile.product_name.clone(),
        app_version: profile.effective_version(),
        arch: std::env::consts::ARCH.to_string(),
        cpu_count: sys.cpus().len().max(1),
        cpu_model,
        endianness,
        free_memory_bytes: sys.available_memory(),
        total_memory_bytes: sys.total_memory(),
        is_packaged: is_packaged(),
        os_name: System::name().unwrap_or_else(|| std::env::consts::OS.to_string()),
        os_release: System::kernel_version().unwrap_or_default(),
        os_type: OsType::current(),
        os_version: System::os_version().unwrap_or_default(),
        platform: current_platform_slug().to_string(),
        versions: EnvironmentVersions {
            rust: Some(env!("CARGO_PKG_VERSION").to_string()),
            gpui: Some("0.2.2".to_string()),
        },
    }
}

/// Native Windows Registry helpers using `advapi32.dll` directly so we never spawn
/// `reg.exe` (which triggers LOLBin heuristics in antivirus/sandbox tools).
#[cfg(all(
    target_os = "windows",
    any(feature = "electron-migration", feature = "self-updater")
))]
pub(crate) mod win_reg {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    pub const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as isize;
    pub const HKEY_LOCAL_MACHINE: isize = 0x8000_0002u32 as isize;

    pub const KEY_READ: u32 = 0x0002_0019;
    pub const KEY_SET_VALUE: u32 = 0x0000_0002;
    pub const KEY_WOW64_64KEY: u32 = 0x0000_0100;
    pub const KEY_WOW64_32KEY: u32 = 0x0000_0200;

    const REG_SZ: u32 = 1;
    const REG_EXPAND_SZ: u32 = 2;
    const REG_DWORD: u32 = 4;
    const ERROR_SUCCESS: i32 = 0;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            hkey: isize,
            lp_sub_key: *const u16,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut isize,
        ) -> i32;

        fn RegQueryValueExW(
            hkey: isize,
            lp_value_name: *const u16,
            lp_reserved: *const u32,
            lp_type: *mut u32,
            lp_data: *mut u8,
            lpcb_data: *mut u32,
        ) -> i32;

        fn RegSetValueExW(
            hkey: isize,
            lp_value_name: *const u16,
            reserved: u32,
            dw_type: u32,
            lp_data: *const u8,
            cb_data: u32,
        ) -> i32;

        fn RegCloseKey(hkey: isize) -> i32;
    }

    fn to_wide_null(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    struct RegKeyHandle(isize);

    impl RegKeyHandle {
        fn open(root: isize, subkey: &str, sam: u32) -> Option<Self> {
            let wide_subkey = to_wide_null(subkey);
            let mut hkey: isize = 0;
            let status = unsafe {
                RegOpenKeyExW(root, wide_subkey.as_ptr(), 0, sam, &mut hkey)
            };
            if status == ERROR_SUCCESS && hkey != 0 {
                Some(Self(hkey))
            } else {
                None
            }
        }
    }

    impl Drop for RegKeyHandle {
        fn drop(&mut self) {
            unsafe {
                let _ = RegCloseKey(self.0);
            }
        }
    }

    /// Reads a `REG_SZ` or `REG_EXPAND_SZ` string value from the Windows Registry.
    pub fn read_reg_sz(
        root: isize,
        subkey: &str,
        value_name: &str,
        extra_flags: u32,
    ) -> Option<String> {
        let key = RegKeyHandle::open(root, subkey, KEY_READ | extra_flags)?;
        let wide_name = to_wide_null(value_name);
        let mut reg_type: u32 = 0;
        let mut byte_len: u32 = 0;

        let status = unsafe {
            RegQueryValueExW(
                key.0,
                wide_name.as_ptr(),
                std::ptr::null(),
                &mut reg_type,
                std::ptr::null_mut(),
                &mut byte_len,
            )
        };
        if status != ERROR_SUCCESS
            || (reg_type != REG_SZ && reg_type != REG_EXPAND_SZ)
            || byte_len == 0
        {
            return None;
        }

        let mut buf = vec![0u8; byte_len as usize];
        let status = unsafe {
            RegQueryValueExW(
                key.0,
                wide_name.as_ptr(),
                std::ptr::null(),
                &mut reg_type,
                buf.as_mut_ptr(),
                &mut byte_len,
            )
        };
        if status != ERROR_SUCCESS {
            return None;
        }

        let u16_len = (byte_len as usize) / 2;
        let mut units = Vec::with_capacity(u16_len);
        for chunk in buf[..u16_len * 2].chunks_exact(2) {
            units.push(u16::from_le_bytes([chunk[0], chunk[1]]));
        }
        while units.last() == Some(&0) {
            units.pop();
        }
        Some(String::from_utf16_lossy(&units))
    }

    /// Reads a `REG_DWORD` value from the Windows Registry.
    pub fn read_reg_dword(
        root: isize,
        subkey: &str,
        value_name: &str,
        extra_flags: u32,
    ) -> Option<u32> {
        let key = RegKeyHandle::open(root, subkey, KEY_READ | extra_flags)?;
        let wide_name = to_wide_null(value_name);
        let mut reg_type: u32 = 0;
        let mut val: u32 = 0;
        let mut byte_len: u32 = std::mem::size_of::<u32>() as u32;

        let status = unsafe {
            RegQueryValueExW(
                key.0,
                wide_name.as_ptr(),
                std::ptr::null(),
                &mut reg_type,
                (&mut val as *mut u32).cast::<u8>(),
                &mut byte_len,
            )
        };
        if status == ERROR_SUCCESS && reg_type == REG_DWORD && byte_len == 4 {
            Some(val)
        } else {
            None
        }
    }

    /// Writes a `REG_SZ` string value to an existing Windows Registry key.
    pub fn write_reg_sz(root: isize, subkey: &str, value_name: &str, value: &str) -> bool {
        let Some(key) = RegKeyHandle::open(root, subkey, KEY_SET_VALUE) else {
            return false;
        };
        let wide_name = to_wide_null(value_name);
        let wide_val = to_wide_null(value);
        let byte_len = (wide_val.len() * std::mem::size_of::<u16>()) as u32;

        let status = unsafe {
            RegSetValueExW(
                key.0,
                wide_name.as_ptr(),
                0,
                REG_SZ,
                wide_val.as_ptr().cast::<u8>(),
                byte_len,
            )
        };
        status == ERROR_SUCCESS
    }

    /// Writes a `REG_DWORD` value to an existing Windows Registry key.
    pub fn write_reg_dword(root: isize, subkey: &str, value_name: &str, value: u32) -> bool {
        let Some(key) = RegKeyHandle::open(root, subkey, KEY_SET_VALUE) else {
            return false;
        };
        let wide_name = to_wide_null(value_name);
        let status = unsafe {
            RegSetValueExW(
                key.0,
                wide_name.as_ptr(),
                0,
                REG_DWORD,
                (&value as *const u32).cast::<u8>(),
                std::mem::size_of::<u32>() as u32,
            )
        };
        status == ERROR_SUCCESS
    }
}

/// Keeps the HKCU Windows Uninstall registry entry (`DisplayVersion`, `EstimatedSize`)
/// up to date after silent in-place `gpui-updater` updates.
/// Skipped in unpackaged dev mode and Nexus builds (which do not perform in-place updates).
pub fn sync_windows_uninstall_registry_in_background() {
    #[cfg(all(target_os = "windows", feature = "self-updater"))]
    {
        if !is_packaged() || current_release_profile().is_nexus_build() {
            return;
        }
        std::thread::Builder::new()
            .name("win-reg-sync".to_string())
            .spawn(|| {
                sync_windows_uninstall_registry();
            })
            .ok();
    }
}

#[cfg(all(target_os = "windows", feature = "self-updater"))]
fn sync_windows_uninstall_registry() {
    use std::path::Path;

    let Ok(exe_path) = std::env::current_exe() else {
        return;
    };
    let Some(exe_dir) = exe_path.parent() else {
        return;
    };

    let profile = current_release_profile();
    let subkey = format!(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{}.gpui",
        profile.app_id
    );

    let Some(install_loc) =
        win_reg::read_reg_sz(win_reg::HKEY_CURRENT_USER, &subkey, "InstallLocation", 0)
    else {
        return;
    };

    let norm_install = install_loc.trim().trim_end_matches(['\\', '/']).to_lowercase();
    let norm_exe_dir = exe_dir
        .to_string_lossy()
        .trim()
        .trim_end_matches(['\\', '/'])
        .to_lowercase();
    if norm_install.is_empty() || norm_install != norm_exe_dir {
        return;
    }

    let version = profile.effective_version();
    let existing_version =
        win_reg::read_reg_sz(win_reg::HKEY_CURRENT_USER, &subkey, "DisplayVersion", 0);
    if existing_version.as_deref() != Some(version.as_str()) {
        let _ = win_reg::write_reg_sz(
            win_reg::HKEY_CURRENT_USER,
            &subkey,
            "DisplayVersion",
            &version,
        );
    }

    let size_bytes = dir_size_excluding_old_exe(Path::new(&install_loc));
    let size_kb = ((size_bytes + 1023) / 1024).max(1) as u32;
    let existing_size =
        win_reg::read_reg_dword(win_reg::HKEY_CURRENT_USER, &subkey, "EstimatedSize", 0);
    if existing_size != Some(size_kb) {
        let _ = win_reg::write_reg_dword(
            win_reg::HKEY_CURRENT_USER,
            &subkey,
            "EstimatedSize",
            size_kb,
        );
    }
}

#[cfg(target_os = "windows")]
pub fn is_any_windows_process_running(targets_lowercase: &[&str]) -> bool {
    use std::ffi::c_void;

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const INVALID_HANDLE_VALUE: isize = -1;
    const MAX_PATH: usize = 260;

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; MAX_PATH],
    }

    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> *mut c_void;
        fn Process32FirstW(h_snapshot: *mut c_void, lppe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(h_snapshot: *mut c_void, lppe: *mut ProcessEntry32W) -> i32;
        fn CloseHandle(h_object: *mut c_void) -> i32;
    }

    // Use Toolhelp32 process snapshots instead of sysinfo::refresh_processes so we never
    // call OpenProcess on unrelated/protected system processes such as lsass.exe.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot.is_null() || snapshot as isize == INVALID_HANDLE_VALUE {
            return false;
        }

        let mut entry = ProcessEntry32W {
            dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
            cnt_usage: 0,
            th32_process_id: 0,
            th32_default_heap_id: 0,
            th32_module_id: 0,
            cnt_threads: 0,
            th32_parent_process_id: 0,
            pc_pri_class_base: 0,
            dw_flags: 0,
            sz_exe_file: [0; MAX_PATH],
        };

        let mut found = false;
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                let len = entry
                    .sz_exe_file
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(MAX_PATH);
                let name = String::from_utf16_lossy(&entry.sz_exe_file[..len]).to_ascii_lowercase();
                if targets_lowercase.iter().any(|target| name == *target) {
                    found = true;
                    break;
                }
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }

        CloseHandle(snapshot);
        found
    }
}

#[cfg(all(target_os = "windows", feature = "self-updater"))]
fn dir_size_excluding_old_exe(dir: &std::path::Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            total = total.saturating_add(dir_size_excluding_old_exe(&path));
        } else if path.is_file() {
            let is_old_exe = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.to_ascii_lowercase().ends_with(".old.exe"));
            if !is_old_exe {
                total = total.saturating_add(entry.metadata().map(|m| m.len()).unwrap_or(0));
            }
        }
    }
    total
}
