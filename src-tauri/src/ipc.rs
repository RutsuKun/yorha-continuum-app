use std::{borrow::Borrow, thread, time::Duration};

use ipc::{command::IpcCommand, connection::Connection};
use mp_middleware::remoteplayer::PlayerInfo;
use std::sync::{Arc, Mutex};
use tracing::*;

pub fn init_ipc(username: Arc<Mutex<Option<String>>>) {
    info!("[IPC] init_ipc()");

    tauri::async_runtime::spawn(async move {
        match Connection::new(true).await {
            Ok(mut connection) => {

                loop {

                    match connection.receive_command().await {
                        
                        Ok(command) => {
                            info!("[IPC] Received command: {:?}", command);

                            let username = username.lock().unwrap().clone();

                            info!("AAAAAA {:?}", username.clone());

                            match command {
                                IpcCommand::GetPlayerInfo => {
                                    let _ = connection
                                        .send_command(ipc::command::IpcCommand::SetPlayerInfo(
                                            PlayerInfo {
                                                name: username.clone().unwrap().to_owned(),
                                                country: "TODO".to_owned(),
                                                country_code: "TODO".to_owned(),
                                            },
                                        ))
                                        .await;
                                }
                                IpcCommand::Ping => {}
                                IpcCommand::SetPlayerInfo(_) => {}
                            }
                        }
                        Err(e) => {
                            error!("Failed to receive command: {}", e);
                            thread::sleep(Duration::from_secs(1)); // Retry after some time
                        }
                    }
                }
            }
            Err(_) => {}
        }
    });
}
