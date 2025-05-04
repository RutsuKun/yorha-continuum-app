use tracing::{error, info};

#[cfg(target_os = "windows")]
pub fn inject_mod_loader_windows(mod_loader_path: String) {
    use dll_syringe::{process::OwnedProcess, Syringe};
    use std::time::Instant;

    let start_time = Instant::now();
    let target_process = loop {
        if let Some(target_process) = OwnedProcess::find_first_by_name("NieRAutomata.exe") {
            // std::thread::sleep(std::time::Duration::from_millis(50));
            info!("Found Process!");
            break Some(target_process);
        } else {
            if start_time.elapsed().as_secs_f32() >= 30.0 {
                info!("There is no process!");
                break None;
            }
            info!("Seaching process...");
        }
    };

    if let Some(target_process) = target_process {
        let syringe = Syringe::for_process(target_process);

        info!("MOD LOADER PATH: {:?}", mod_loader_path);

        match syringe.inject(mod_loader_path) {
            Ok(_) => {
                info!("DLL injected successfully");
            }
            Err(_) => {
                error!("DLL failed to inject");
            }
        };
    }
}
