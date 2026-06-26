import dgram, { RemoteInfo, Socket } from "node:dgram";

export type IpcCommand = string | Record<string, unknown>;

const IPC_HOST = "127.0.0.1";
const IPC_PORT = 6969;

function isIpcCommand(value: unknown): value is IpcCommand {
  if (typeof value === "string") {
    return true;
  }

  return Boolean(value) && typeof value === "object" && !Array.isArray(value);
}

export class IpcConnection {
  private readonly socket: Socket;
  private receiverAddress: { address: string; port: number } | null = null;
  private isReady = false;

  constructor() {
    this.socket = dgram.createSocket("udp4");
  }

  init(onCommand: (command: IpcCommand) => void): void {
    console.info("[IPC] Init");

    this.socket.on("error", (error) => {
      console.error("[IPC] Socket Error", error);
    });

    this.socket.on("listening", () => {
      this.isReady = true;
      console.info("[IPC] Socket Address:", this.socket.address());
    });

    this.socket.on("message", (message, remote) => {
      this.receiverAddress = {
        address: remote.address,
        port: remote.port,
      };

      const command = this.parseCommand(message, remote);

      if (command) {
        onCommand(command);
      }
    });

    this.socket.bind(IPC_PORT, IPC_HOST);
  }

  sendCommand(command: IpcCommand): Promise<void> {
    if (!this.receiverAddress || !this.isReady) {
      return Promise.resolve();
    }

    const receiverAddress = this.receiverAddress;
    const serialized = Buffer.from(JSON.stringify(command));

    return new Promise((resolve, reject) => {
      this.socket.send(serialized, receiverAddress.port, receiverAddress.address, (error) => {
        if (error) {
          reject(error);
          return;
        }

        resolve();
      });
    });
  }

  close(): void {
    console.log("[IPC] Close Socket");
    try {
      this.socket.close();
    } catch {
      // The app can call this while Electron is already tearing down the socket.
    }
  }

  private parseCommand(message: Buffer, remote: RemoteInfo): IpcCommand | null {
    try {
      const command = JSON.parse(message.toString("utf8")) as unknown;

      if (!isIpcCommand(command)) {
        console.error("[IPC] Failed to deserialize command: invalid command shape");
        return null;
      }

      return command;
    } catch (error) {
      console.error(`Failed to deserialize command from ${remote.address}:${remote.port}:`, error);
      return null;
    }
  }
}

export function initIpcServer(onCommand: (command: IpcCommand) => void): IpcConnection {
  const connection = new IpcConnection();
  connection.init(onCommand);
  return connection;
}
