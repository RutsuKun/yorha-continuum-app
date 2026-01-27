use std::sync::{Arc, Mutex};

use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
pub use discord_sdk as ds;
use discord_sdk::{Snowflake};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::time::interval;
use tracing::{error, info};

#[derive(Debug, Clone, Serialize)]
struct DiscordUser {
    id: Snowflake,
    username: String,
}

pub fn set_presence(client: &mut DiscordIpcClient, is_active: bool, start_time: Option<i64>) {
    info!("[Discord Rich Presence] set_presence()");

    let mut activity =
        activity::Activity::new().assets(activity::Assets::new().large_image("logo"));

    if is_active {
        activity = activity.state("Playing the game");
    } else {
        activity = activity.state("Browsing mods");
    }

    if let Some(timestamp) = start_time {
        activity = activity.timestamps(activity::Timestamps::new().start(timestamp));
    }

    // std::thread::spawn(move || {
    //     let rt = tokio::runtime::Runtime::new().unwrap();

    //     rt.block_on(async {
    //         get_username().await;
    //     });
    // });

    // if let Some(party_id) = &*party_id {
    //     info!("has party");
    //     if let Some((current_size, max_size)) = *party_size {
    //         activity = activity.party(
    //             activity::Party::new()
    //                 .id(party_id)
    //                 .size([current_size, max_size]),
    //         );
    //     }

    //     // activity = activity.secrets(
    //     //     activity::Secrets::new()
    //     //         .join("abc")
    //     //         .r#match("efg")
    //     //         .spectate("hij"),
    //     // );
    // }

    match client.set_activity(activity) {
        Ok(_) => {
            info!("[Discord Rich Presence] set_presence() - SUCCESS")
        }
        Err(err) => {
            error!("[Discord Rich Presence] set_presence() - ERROR {:?}", err)
        }
    }
}

pub fn init_discord_client() -> Result<DiscordIpcClient, Box<dyn std::error::Error>> {
    let mut client = DiscordIpcClient::new("1267800792811835446")?;
    client.connect()?;
    Ok(client)
}

pub fn start_discord_presence(
    is_active: Arc<Mutex<bool>>,
    start_time: Arc<Mutex<Option<i64>>>,
    mut client: DiscordIpcClient,
) {
    info!("[Discord Rich Presence] start_discord_presence()");

    // let party_id = app.state::<PresenceState>().party_id.clone();
    // let party_size = app.state::<PresenceState>().party_size.clone();

    tauri::async_runtime::spawn(async move {
        let mut interval = interval(tokio::time::Duration::from_secs(10));

        loop {
            interval.tick().await;

            let is_active = is_active.lock().unwrap().clone();
            let start_time = start_time.lock().unwrap().clone();

            set_presence(&mut client, is_active, start_time);
        }
    });
}

pub fn init_discord_username(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        info!("[Discord Rich Presence] init_discord_username()");

        let (wheel, handler) = ds::wheel::Wheel::new(Box::new(|err| {
            error!(error = ?err, "encountered an error");
        }));

        let mut user = wheel.user();

        let _discord = ds::Discord::new(
            ds::DiscordApp::PlainId(1267800792811835446),
            ds::Subscriptions::USER,
            Box::new(handler),
        )
        .expect("unable to create discord client");

        user.0.changed().await.unwrap();

        let mut interval = interval(tokio::time::Duration::from_secs(2));

        loop {
            interval.tick().await;

            let user_borrow = user.0.borrow();

            let user = match &*user_borrow {
                ds::wheel::UserState::Connected(user) => Ok(user.clone()),
                ds::wheel::UserState::Disconnected(err) => {
                    error!("failed to connect to Discord: {}", err);
                    Err(err)
                }
            };

            // info!("[DISCORD] local user is {:#?}", user);

            match user {
                Ok(user) => {
                    app.emit_to::<&str, Option<DiscordUser>>(
                        "main",
                        "discord-user",
                        Some(DiscordUser {
                            id: user.id,
                            username: user.username,
                        }),
                    )
                    .ok();
                }
                Err(_err) => {
                    app.emit_to::<&str, Option<DiscordUser>>("main", "discord-user", None)
                        .ok();
                }
            }
        }
    });
}
