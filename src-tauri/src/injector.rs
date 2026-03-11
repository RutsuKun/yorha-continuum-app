use std::env;
use std::path::PathBuf;
use std::process::Command;
use tracing::{error, info};

#[cfg(target_os = "windows")]
pub fn inject_mod_loader_windows(mod_loader_path: String, game_exe_path: String) {
    use std::os::windows::process::CommandExt;

    let binding = PathBuf::from(&game_exe_path);
    let game_path = binding.parent().expect("Nier exe had no parent folder wtf");

    let appdata = match env::var("APPDATA") {
        Ok(val) => PathBuf::from(val),
        Err(err) => {
            error!("APPDATA cannot be read: {err}");
            return;
        }
    };

    let launch_nier = appdata.join("nao-app").join("launch_nier.exe");

    if !launch_nier.exists() {
        error!(
            "launch_nier.exe not found in path:: {}",
            launch_nier.display()
        );
        match launch_nier::launch(
            mod_loader_path.into(),
            Some(PathBuf::from(game_path).into()),
            1,
            Vec::new(),
            true,
        ) {
            Ok(_) => info!("Launch done"),
            Err(err) => error!("Launch error: {err}"),
        };

        return;
    }

    let args = [
        "--modloader-dll",
        &mod_loader_path,
        "--nier-exe-path",
        &game_path.to_str().unwrap(),
        "--is-launched-via-launcher",
        "true",
    ];

    info!(
        "run launch_nier.exe: {} with args: {:?}",
        launch_nier.display(),
        args
    );

    match Command::new(&launch_nier)
        .creation_flags(0x08000000)
        .args(&args)
        .spawn()
    {
        Ok(child) => {
            info!("launch_nier.exe running (pid {}).", child.id());
        }
        Err(err) => {
            error!("launch_nier.exe run error: {err}");
        }
    }
}
