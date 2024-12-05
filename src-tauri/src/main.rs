
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::panic;

use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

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

    init_panic_handler();
    init_logger();

    info!("main()");
    nao_app_lib::run();
}
