import { invoke } from "../tauri-compat/core.ts";
import { IpcServerCommand } from "../interfaces.ts";


interface IpcResponse<Payload> {
    command: string;
    payload: Payload
}

export const parseIpcCommand = <Payload>(command: object | string): IpcResponse<Payload> => {
    if (typeof command === "string") {
        return { command, payload: null }
    }

    if (typeof command === "object") {
        let keys = Object.keys(command);

        if (keys.length) {
            return {
                command: keys[0],
                // @ts-ignore
                payload: command[keys[0]] as Payload
            }
        }
    }
}

export const sendIpcCommand = async (command: IpcServerCommand, payload?: any) => {
    if (payload) {
        console.log(`[IPC] send command: (${command}) with payload: `, payload);
    } else {
        console.log(`[IPC] send command: (${command})`);
    }

    switch (command) {
        case "Ping":
            await invoke("ipc_send_command", {
                command: "Ping"
            });
            break;
        case 'UpdatePlayerInfo':
            await invoke("ipc_send_command", {
                command: {
                    UpdatePlayerInfo: payload
                }
            })
            break;
        case 'UpdateLoadout':
            await invoke("ipc_send_command", {
                command: {
                    UpdateLoadout: payload
                }
            })
            break;
        case "CreateLobby":
            await invoke("ipc_send_command", {
                command: "CreateLobby"
            })
            break;

        case "JoinLobby":
            await invoke("ipc_send_command", {
                command: {
                    JoinLobby: payload
                }
            })
            break;
        case "LeaveLobby":
            await invoke("ipc_send_command", {
                command: "LeaveLobby"
            })
            break;
        case "UpdateLobbySettings":
            await invoke("ipc_send_command", {
                command: {
                    UpdateLobbySettings: payload
                }
            })
            break;
        case "StartPracticeMode":
            await invoke("ipc_send_command", {
                command: "StartPracticeMode"
            })
            break;
        case "StartGame":
            await invoke("ipc_send_command", {
                command: "StartGame"
            })
            break;

        default:
            break;
    }
}