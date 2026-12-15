use crate::logging::log_backend;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use yorha_shared::DiscordUser;

pub const DISCORD_CLIENT_ID: &str = "1267800792811835446";
const DISCORD_IPC_ATTEMPTS: usize = 10;

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;

#[derive(Debug, Clone)]
pub struct DiscordActivity {
    pub state: String,
    pub start_timestamp: Option<i64>,
    pub large_image: String,
}

impl Default for DiscordActivity {
    fn default() -> Self {
        Self {
            state: "Browsing mods".to_string(),
            start_timestamp: None,
            large_image: "logo-new".to_string(),
        }
    }
}

pub trait DiscordTransport: Read + Write + Send {}
impl<T: Read + Write + Send> DiscordTransport for T {}

pub fn connect_discord_pipe() -> Option<Box<dyn DiscordTransport>> {
    #[cfg(target_os = "windows")]
    {
        use std::fs::OpenOptions;
        for i in 0..DISCORD_IPC_ATTEMPTS {
            for prefix in [r"\\?\pipe\discord-ipc-", r"\\.\pipe\discord-ipc-"] {
                let path = format!("{prefix}{i}");
                if let Ok(file) = OpenOptions::new().read(true).write(true).open(&path) {
                    return Some(Box::new(file));
                }
            }
        }
        None
    }

    #[cfg(unix)]
    {
        use std::os::unix::net::UnixStream;
        let mut dirs_to_try: Vec<String> = Vec::new();
        for env_key in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
            if let Ok(v) = std::env::var(env_key) {
                if !v.is_empty() {
                    dirs_to_try.push(v);
                }
            }
        }
        dirs_to_try.push(std::env::temp_dir().to_string_lossy().to_string());
        dirs_to_try.push("/tmp".to_string());

        for dir in dirs_to_try {
            let trimmed = dir.trim_end_matches('/');
            for i in 0..DISCORD_IPC_ATTEMPTS {
                let path = format!("{trimmed}/discord-ipc-{i}");
                if let Ok(stream) = UnixStream::connect(&path) {
                    let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(500)));
                    let _ = stream.set_write_timeout(Some(std::time::Duration::from_millis(1000)));
                    return Some(Box::new(stream));
                }
            }
        }
        None
    }
}

pub fn write_frame(transport: &mut dyn DiscordTransport, opcode: u32, payload: &Value) -> std::io::Result<()> {
    let bytes = serde_json::to_vec(payload)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let mut header = [0u8; 8];
    header[0..4].copy_from_slice(&opcode.to_le_bytes());
    header[4..8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    transport.write_all(&header)?;
    transport.write_all(&bytes)?;
    transport.flush()?;
    Ok(())
}

pub fn read_frame(transport: &mut dyn DiscordTransport) -> std::io::Result<(u32, Value)> {
    let mut header = [0u8; 8];
    transport.read_exact(&mut header)?;
    let opcode = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
    let length = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
    if length > 4 * 1024 * 1024 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Discord IPC frame too large",
        ));
    }
    let mut buf = vec![0u8; length];
    transport.read_exact(&mut buf)?;
    let val: Value = serde_json::from_slice(&buf).unwrap_or(Value::Null);
    Ok((opcode, val))
}

pub fn send_handshake(transport: &mut dyn DiscordTransport) -> std::io::Result<()> {
    write_frame(
        transport,
        OP_HANDSHAKE,
        &json!({
            "v": 1,
            "client_id": DISCORD_CLIENT_ID
        }),
    )
}

pub fn send_set_activity(
    transport: &mut dyn DiscordTransport,
    activity: Option<&DiscordActivity>,
) -> std::io::Result<()> {
    let pid = std::process::id();
    let nonce = uuid::Uuid::new_v4().to_string();
    let activity_json = match activity {
        Some(act) => {
            let mut obj = json!({
                "state": act.state,
                "assets": {
                    "large_image": if act.large_image.is_empty() { "logo" } else { &act.large_image }
                }
            });
            if let Some(start) = act.start_timestamp {
                obj["timestamps"] = json!({ "start": start });
            }
            obj
        }
        None => Value::Null,
    };

    write_frame(
        transport,
        OP_FRAME,
        &json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": pid,
                "activity": activity_json
            },
            "nonce": nonce
        }),
    )
}

pub fn handle_incoming_frame(
    transport: &mut dyn DiscordTransport,
    opcode: u32,
    payload: &Value,
    running: &Arc<AtomicBool>,
) -> Option<DiscordUser> {
    match opcode {
        OP_PING => {
            let _ = write_frame(transport, OP_PONG, payload);
            None
        }
        OP_CLOSE => {
            log_backend("INFO", "discord_ipc", "Discord IPC closed connection");
            None
        }
        OP_FRAME => {
            let _ = running.load(Ordering::Relaxed);
            extract_discord_user(payload)
        }
        _ => None,
    }
}

pub fn extract_discord_user(payload: &Value) -> Option<DiscordUser> {
    let user_val = payload
        .get("data")
        .and_then(|d| d.get("user"))
        .or_else(|| payload.get("data").filter(|d| d.get("id").is_some()))?;

    let id = user_val.get("id")?.as_str()?.to_string();
    let username = user_val
        .get("username")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let name = user_val
        .get("global_name")
        .or_else(|| user_val.get("name"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let avatar = user_val
        .get("avatar")
        .and_then(|v| v.as_str())
        .map(|av| normalize_discord_avatar(&id, av));

    Some(DiscordUser {
        id,
        username,
        name,
        avatar,
    })
}

fn normalize_discord_avatar(id: &str, avatar: &str) -> String {
    if avatar.starts_with("http://") || avatar.starts_with("https://") {
        return avatar.to_string();
    }
    let ext = if avatar.starts_with("a_") { "gif" } else { "png" };
    format!("https://cdn.discordapp.com/avatars/{id}/{avatar}.{ext}?size=128")
}
