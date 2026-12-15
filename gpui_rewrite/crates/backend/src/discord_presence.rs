use crate::discord_ipc::{
    connect_discord_pipe, handle_incoming_frame, read_frame, send_handshake, send_set_activity,
    DiscordActivity,
};
use crate::logging::log_backend;
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use yorha_shared::DiscordUser;

pub struct DiscordPresenceService {
    running: Arc<AtomicBool>,
    activity: Arc<Mutex<DiscordActivity>>,
    dirty: Arc<AtomicBool>,
    current_user: Arc<Mutex<Option<DiscordUser>>>,
}

impl DiscordPresenceService {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            activity: Arc::new(Mutex::new(DiscordActivity::default())),
            dirty: Arc::new(AtomicBool::new(true)),
            current_user: Arc::new(Mutex::new(None)),
        }
    }

    pub fn current_user(&self) -> Option<DiscordUser> {
        self.current_user.lock().clone()
    }

    pub fn set_game_active(&self, active: bool, start_timestamp: Option<i64>) {
        let mut act = self.activity.lock();
        if active {
            act.state = "Playing the game".to_string();
            act.start_timestamp = start_timestamp;
        } else {
            act.state = "Browsing mods".to_string();
            act.start_timestamp = None;
        }
        act.large_image = "logo-new".to_string();
        self.dirty.store(true, Ordering::SeqCst);
    }

    pub fn start<F>(&self, on_user: F)
    where
        F: Fn(Option<DiscordUser>) + Send + Sync + 'static,
    {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }

        let running = self.running.clone();
        let activity = self.activity.clone();
        let dirty = self.dirty.clone();
        let current_user = self.current_user.clone();

        std::thread::Builder::new()
            .name("discord-presence".to_string())
            .spawn(move || {
                let mut last_user_key = String::new();
                while running.load(Ordering::SeqCst) {
                    let Some(mut pipe) = connect_discord_pipe() else {
                        std::thread::sleep(Duration::from_secs(5));
                        continue;
                    };

                    if let Err(err) = send_handshake(pipe.as_mut()) {
                        log_backend(
                            "DEBUG",
                            "discord_presence",
                            &format!("Discord handshake failed: {err}"),
                        );
                        std::thread::sleep(Duration::from_secs(5));
                        continue;
                    }

                    // Read initial READY frame
                    if let Ok((op, payload)) = read_frame(pipe.as_mut()) {
                        if let Some(user) = handle_incoming_frame(pipe.as_mut(), op, &payload, &running) {
                            let key = format!(
                                "{}:{}:{}",
                                user.id,
                                user.avatar.as_deref().unwrap_or(""),
                                user.username
                            );
                            if key != last_user_key {
                                last_user_key = key;
                                *current_user.lock() = Some(user.clone());
                                on_user(Some(user));
                            }
                        }
                    }

                    let mut last_refresh = Instant::now() - Duration::from_secs(15);

                    while running.load(Ordering::SeqCst) {
                        if dirty.swap(false, Ordering::SeqCst)
                            || last_refresh.elapsed() >= Duration::from_secs(10)
                        {
                            let snapshot = activity.lock().clone();
                            if send_set_activity(pipe.as_mut(), Some(&snapshot)).is_err() {
                                break;
                            }
                            last_refresh = Instant::now();
                        }
                        std::thread::sleep(Duration::from_millis(500));
                    }

                    if !running.load(Ordering::SeqCst) {
                        let _ = send_set_activity(pipe.as_mut(), None);
                    }
                }
            })
            .ok();
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }
}

impl Default for DiscordPresenceService {
    fn default() -> Self {
        Self::new()
    }
}
