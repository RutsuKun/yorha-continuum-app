// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::panic;

use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

fn likely_launched_via_terminal() -> bool {
    #[cfg(target_os = "macos")]
    {
        use std::env;
        use std::ffi::CStr;

        unsafe {
            if libc::isatty(libc::STDIN_FILENO) == 1 {
                return true;
            }
        }

        if env::var_os("TERM_PROGRAM").is_some() || env::var_os("TERM").is_some() {
            return true;
        }

        unsafe {
            let ppid = libc::getppid();
            if ppid > 0 {
                let mut buf = vec![0u8; 1024];
                extern "C" {
                    fn proc_pidpath(pid: libc::pid_t, buf: *mut libc::c_void, bufsize: u32) -> i32;
                }
                let ret = proc_pidpath(
                    ppid,
                    buf.as_mut_ptr() as *mut libc::c_void,
                    buf.len() as u32,
                );
                if ret > 0 {
                    if let Ok(cstr) = CStr::from_bytes_with_nul(&buf[..ret as usize + 1]) {
                        if let Ok(path) = cstr.to_str() {
                            let lower = path.to_ascii_lowercase();
                            let shells =
                                ["zsh", "bash", "fish", "sh", "tcsh", "ksh", "python", "node"];
                            for s in shells {
                                if lower.contains(s) {
                                    return true;
                                }
                            }

                            if lower.contains("terminal.app/")
                                || lower.contains("iterm.app/")
                                || lower.contains("iterm2")
                            {
                                return true;
                            }
                        }
                    } else {
                    }
                }
            }
        }
    }

    return false;
}

pub fn init_panic_handler() {
    unsafe {
        std::env::set_var("RUST_BACKTRACE", "1");
    }

    std::panic::set_hook(Box::new(|p| {
        let backtrace = std::backtrace::Backtrace::capture();
        let msg = format!("{} Backtrace: \n {backtrace}", p.to_string());

        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Rust panic alert!")
            .set_description(&msg)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }));
}

pub fn test_panic_error() {
    let result = panic::catch_unwind(|| {
        panic!("This is a test panic");
    });

    if result.is_err() {
        println!("Panic handler was called correctly.");
    } else {
        println!("Panic did not occur.");
    }
}

fn init_logger() {
    let subscriber = FmtSubscriber::builder()
        .with_target(false)
        .with_file(true)
        .with_max_level(Level::INFO)
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");
}

fn main() {
    if !cfg!(debug_assertions) && likely_launched_via_terminal() {
        eprintln!("The application cannot be launched directly from the terminal.");
        std::process::exit(1);
    }

    init_panic_handler();
    init_logger();

    info!("main()");
    nao_app_lib::run();
}
