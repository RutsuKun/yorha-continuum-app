use std::path::PathBuf;
use tracing::{error, info};

#[cfg(target_os = "windows")]
pub fn inject_mod_loader_windows(mod_loader_path: String, game_exe_path: String) {
    match launch_nier::launch(
        mod_loader_path.into(),
        Some(
            PathBuf::from(game_exe_path)
                .parent()
                .expect("Nier exe had no parent folder wtf")
                .into(),
        ),
        1,
        Vec::new(),
        true,
    ) {
        Ok(_) => info!("Launch done"),
        Err(err) => error!("Launch error: {err}"),
    };
}
