use crate::AppState;
use ipc::{command::IpcClientCommand, connection::IpcConnection};
use std::{thread, time::Duration};
use tauri::{AppHandle, Manager, State};
use tracing::*;

pub fn init_ipc(state: State<'_, AppState>, app: AppHandle) {
    info!("[IPC] init_ipc()");

    let ipc_connection = state.ipc_connection.clone();


    tauri::async_runtime::spawn(async move {
        match IpcConnection::new(true).await {
            Ok(connection) => {

                let mut connection_clone = connection.clone();

                {
                    let mut ipc_connection_locked = ipc_connection.lock().unwrap();
                    *ipc_connection_locked = Some(connection);
                }

                loop {
                    match connection_clone.receive_command::<IpcClientCommand>().await {
                        Ok(command) => {

                            {
                                let mut ipc_connection_locked = ipc_connection.lock().unwrap();
                                *ipc_connection_locked = Some(connection_clone.clone());
                            }

                            match command {
                                IpcClientCommand::ShowOverlay(winner) => {
                                    let _ = app.emit_to("overlay", "ShowOverlay", winner);
                                }
                                IpcClientCommand::GetPlayerInfo => {
                                    let _ = app.emit_to("overlay", "GetPlayerInfo", Some("".to_owned()));
                                }
                                IpcClientCommand::SetLobbiesState(state) => {
                                    let _ = app.emit_to("overlay", "SetLobbiesState", state);
                                },
                                _ => {}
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
