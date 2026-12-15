use crate::logging::log_backend;
use crate::platform::app_data_dir;
use parking_lot::Mutex;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use yorha_shared::current_release_profile;

pub fn parse_launch_mod_arg(args: &[String]) -> Option<String> {
    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        if let Some(val) = arg.strip_prefix("--launch-mod=") {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        } else if arg == "--launch-mod" {
            if let Some(next) = iter.next() {
                let trimmed = next.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    None
}

fn lock_port_file() -> std::path::PathBuf {
    app_data_dir().join(".instance-port")
}

#[cfg(target_os = "windows")]
fn allow_set_foreground_window() {
    const ASFW_ANY: u32 = u32::MAX;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn AllowSetForegroundWindow(dw_process_id: u32) -> i32;
    }
    unsafe {
        AllowSetForegroundWindow(ASFW_ANY);
    }
}

pub struct SingleInstanceGuard {
    _listener_thread: Option<std::thread::JoinHandle<()>>,
    pending_launch_mod: Arc<Mutex<Option<String>>>,
}

impl SingleInstanceGuard {
    /// Acquires single-instance lock via a local TCP port recorded in appData.
    /// If another instance is already running, forwards `--launch-mod` (or `ACTIVATE`)
    /// to the existing instance and returns `None` so the caller should exit immediately.
    pub fn acquire<F>(initial_args: &[String], on_second_instance: F) -> Option<Self>
    where
        F: Fn(Option<String>) + Send + Sync + 'static,
    {
        let launch_mod = parse_launch_mod_arg(initial_args);
        let port_file = lock_port_file();

        // Try connecting to an existing instance first
        if let Ok(port_str) = std::fs::read_to_string(&port_file) {
            if let Ok(port) = port_str.trim().parse::<u16>() {
                let addr = SocketAddr::from(([127, 0, 0, 1], port));
                if let Ok(mut stream) =
                    TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(300))
                {
                    #[cfg(target_os = "windows")]
                    allow_set_foreground_window();

                    let msg = match &launch_mod {
                        Some(m) => format!("LAUNCH:{m}\n"),
                        None => "ACTIVATE\n".to_string(),
                    };
                    let _ = stream.write_all(msg.as_bytes());
                    let _ = stream.flush();
                    log_backend(
                        "INFO",
                        "single_instance",
                        "Forwarded launch request to existing instance",
                    );
                    return None;
                }
            }
        }

        // Bind a fresh loopback port for this primary instance
        let _ = std::fs::create_dir_all(app_data_dir());
        let listener = match TcpListener::bind("127.0.0.1:0") {
            Ok(l) => l,
            Err(e) => {
                log_backend(
                    "WARN",
                    "single_instance",
                    &format!("Failed to bind single-instance socket: {e}"),
                );
                return Some(Self {
                    _listener_thread: None,
                    pending_launch_mod: Arc::new(Mutex::new(launch_mod)),
                });
            }
        };

        if let Ok(addr) = listener.local_addr() {
            let _ = std::fs::write(&port_file, addr.port().to_string());
        }

        let pending = Arc::new(Mutex::new(launch_mod));
        let pending_clone = pending.clone();
        let profile_name = current_release_profile().product_name;

        let handle = std::thread::Builder::new()
            .name(format!("{profile_name}-ipc"))
            .spawn(move || {
                for incoming in listener.incoming() {
                    if let Ok(mut stream) = incoming {
                        let mut buf = String::new();
                        let _ = stream.read_to_string(&mut buf);
                        let line = buf.trim();
                        let requested = line
                            .strip_prefix("LAUNCH:")
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty());
                        if let Some(mod_id) = &requested {
                            *pending_clone.lock() = Some(mod_id.clone());
                        }
                        on_second_instance(requested);
                    }
                }
            })
            .ok();

        Some(Self {
            _listener_thread: handle,
            pending_launch_mod: pending,
        })
    }

    pub fn consume_launch_mod(&self) -> Option<String> {
        self.pending_launch_mod.lock().take()
    }
}
