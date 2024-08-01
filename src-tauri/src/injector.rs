#[cfg(target_os = "windows")]
pub fn inject_mod_loader_windows(mod_loader_path: String) {
    use dll_syringe::{process::OwnedProcess, Syringe};
    use std::time::Instant;

    let start_time = Instant::now();
    let target_process = loop {
        if let Some(target_process) = OwnedProcess::find_first_by_name("NieRAutomata.exe") {
            println!("Found Process!");
            break Some(target_process);
        } else {
            if start_time.elapsed().as_secs_f32() >= 30.0 {
                println!("There is no process!");
                break None;
            }
            println!("Seaching process...");
        }
    };

    if let Some(target_process) = target_process {
        let syringe = Syringe::for_process(target_process);

        println!("MOD LOADER PATH: {:?}", mod_loader_path);

        match syringe.inject(mod_loader_path) {
            Ok(_) => {
                println!("DLL injected successfully");
            }
            Err(_) => {
                println!("DLL failed to inject");
            }
        };
    }
}
