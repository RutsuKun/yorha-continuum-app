use std::sync::{Arc, Mutex};

use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use tokio::time::interval;
use tracing::{error, info};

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
