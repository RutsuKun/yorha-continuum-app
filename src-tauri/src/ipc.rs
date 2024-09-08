use std::{borrow::Borrow, thread, time::Duration};

use ipc::{command::IpcCommand, connection::Connection};
use mp_middleware::remoteplayer::PlayerInfo;
use tracing::*;

pub fn init_ipc() {
    info!("[IPC] init_ipc()");

    tauri::async_runtime::spawn(async move {
        match Connection::new(true).await {
            Ok(mut connection) => {
                loop {
                    match connection.receive_command().await {
                        Ok(command) => {
                            info!("[IPC] Received command: {:?}", command);
                            handle_command(connection.borrow(), command).await;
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

pub async fn handle_command(conn: &Connection, command: IpcCommand) {
    info!("[IPC] handle_command()");

    match command {
        IpcCommand::GetPlayerInfo => {
            let _ = conn.send_command(ipc::command::IpcCommand::SetPlayerInfo(PlayerInfo {
                name: "RutsuKun".to_owned(),
                country: "Poland".to_owned(),
                country_code: "PL".to_owned(),
            })).await;
        }
        IpcCommand::Ping => {}
        IpcCommand::SetPlayerInfo(_) => {}
    }
}
