import { randomUUID } from "node:crypto";
import net from "node:net";
import os from "node:os";
import path from "node:path";

const DISCORD_CLIENT_ID = "1267800792811835446";
const DISCORD_IPC_RECONNECT_DELAY_MS = 5000;
const DISCORD_IPC_CONNECT_TIMEOUT_MS = 1000;
const DISCORD_IPC_PATH_ATTEMPTS = 10;

const enum DiscordIpcOpcode {
  Handshake = 0,
  Frame = 1,
  Close = 2,
  Ping = 3,
  Pong = 4,
}

export interface DiscordUser {
  id: string;
  avatar: string | null;
  username: string;
}

export interface DiscordPresenceActivity {
  state: string;
  largeImageKey?: string;
  startTimestamp?: number | null;
}

export interface DiscordIpcConnection {
  setActivity: (activity: DiscordPresenceActivity) => void;
  clearActivity: () => void;
  stop: () => void;
}

interface DiscordRpcMessage {
  evt?: string | null;
  data?:
    | {
        user?: DiscordRpcUser;
      }
    | DiscordRpcUser
    | null;
}

interface DiscordRpcUser {
  id?: unknown;
  avatar?: unknown;
  username?: unknown;
}

export function startDiscordIpcListener(onUser: (user: DiscordUser | null) => void): () => void {
  return startDiscordIpcClient(onUser).stop;
}

export function startDiscordIpcClient(
  onUser: (user: DiscordUser | null) => void
): DiscordIpcConnection {
  let socket: net.Socket | null = null;
  let reconnectTimeoutRef: NodeJS.Timeout | null = null;
  let bufferedData = Buffer.alloc(0);
  let stopped = false;
  let ready = false;
  let pendingActivity: DiscordPresenceActivity | null | undefined;
  let lastUserKey: string | null | undefined;

  const emitUser = (user: DiscordUser | null) => {
    const userKey = user ? `${user.id}:${user.avatar ?? ""}:${user.username}` : null;

    if (lastUserKey === userKey) {
      return;
    }

    lastUserKey = userKey;
    onUser(user);
  };

  const scheduleReconnect = () => {
    if (stopped || reconnectTimeoutRef) {
      return;
    }

    reconnectTimeoutRef = setTimeout(() => {
      reconnectTimeoutRef = null;
      void connect();
    }, DISCORD_IPC_RECONNECT_DELAY_MS);
  };

  const handleFrame = (opcode: DiscordIpcOpcode, payload: Buffer) => {
    if (opcode === DiscordIpcOpcode.Ping) {
      socket?.write(createDiscordIpcFrame(DiscordIpcOpcode.Pong, payload));
      return;
    }

    if (opcode === DiscordIpcOpcode.Close) {
      socket?.end();
      return;
    }

    if (opcode !== DiscordIpcOpcode.Frame || payload.length === 0) {
      return;
    }

    try {
      const message = JSON.parse(payload.toString("utf8")) as DiscordRpcMessage;
      const user = normalizeDiscordUser(message.data);

      if (message.evt === "READY") {
        ready = true;
        emitUser(user);

        if (pendingActivity !== undefined) {
          sendLatestActivity();
        }

        return;
      }

      if (message.evt === "USER_UPDATE" || user) {
        emitUser(user);
      }
    } catch (err) {
      console.warn("[Discord IPC] Failed to parse frame", err);
    }
  };

  const handleData = (chunk: Buffer) => {
    bufferedData = Buffer.concat([bufferedData, chunk]);

    while (bufferedData.length >= 8) {
      const opcode = bufferedData.readUInt32LE(0) as DiscordIpcOpcode;
      const payloadLength = bufferedData.readUInt32LE(4);
      const frameLength = 8 + payloadLength;

      if (bufferedData.length < frameLength) {
        break;
      }

      const payload = bufferedData.subarray(8, frameLength);
      bufferedData = bufferedData.subarray(frameLength);

      handleFrame(opcode, payload);
    }
  };

  const connect = async () => {
    if (stopped || socket) {
      return;
    }

    try {
      const connectedSocket = await connectToDiscordIpc();

      if (!connectedSocket) {
        emitUser(null);
        scheduleReconnect();
        return;
      }

      socket = connectedSocket;
      bufferedData = Buffer.alloc(0);

      socket.on("data", handleData);
      socket.on("error", (err) => {
        console.warn("[Discord IPC] Socket error", err);
      });
      socket.once("close", () => {
        socket = null;
        ready = false;
        emitUser(null);
        scheduleReconnect();
      });

      socket.write(
        createDiscordIpcJsonFrame(DiscordIpcOpcode.Handshake, {
          v: 1,
          client_id: DISCORD_CLIENT_ID,
        })
      );
    } catch (err) {
      console.warn("[Discord IPC] Unable to connect", err);
      emitUser(null);
      scheduleReconnect();
    }
  };

  void connect();

  const sendRpcCommand = (command: string, args: Record<string, unknown>) => {
    if (!socket || !ready) {
      return;
    }

    socket.write(
      createDiscordIpcJsonFrame(DiscordIpcOpcode.Frame, {
        cmd: command,
        args,
        nonce: randomUUID(),
      })
    );
  };

  const sendLatestActivity = () => {
    if (pendingActivity === undefined) {
      return;
    }

    if (pendingActivity === null) {
      sendRpcCommand("SET_ACTIVITY", {
        pid: process.pid,
        activity: null,
      });
      return;
    }

    const activity: {
      state: string;
      assets: {
        large_image: string;
      };
      timestamps?: {
        start: number;
      };
    } = {
      state: pendingActivity.state,
      assets: {
        large_image: pendingActivity.largeImageKey ?? "logo",
      },
    };

    if (pendingActivity.startTimestamp) {
      activity.timestamps = {
        start: pendingActivity.startTimestamp,
      };
    }

    sendRpcCommand("SET_ACTIVITY", {
      pid: process.pid,
      activity,
    });
  };

  const stop = () => {
    stopped = true;

    if (reconnectTimeoutRef) {
      clearTimeout(reconnectTimeoutRef);
      reconnectTimeoutRef = null;
    }

    if (socket) {
      socket.removeAllListeners();
      socket.destroy();
      socket = null;
    }
  };

  return {
    setActivity: (activity) => {
      pendingActivity = activity;
      sendLatestActivity();
    },
    clearActivity: () => {
      pendingActivity = null;
      sendLatestActivity();
    },
    stop,
  };
}

async function connectToDiscordIpc(): Promise<net.Socket | null> {
  for (const ipcPath of getDiscordIpcPaths()) {
    try {
      return await connectToDiscordIpcPath(ipcPath);
    } catch {
      // Try the next Discord IPC pipe.
    }
  }

  return null;
}

function connectToDiscordIpcPath(ipcPath: string): Promise<net.Socket> {
  return new Promise((resolve, reject) => {
    const socket = net.createConnection(ipcPath);
    const timeoutRef = setTimeout(() => {
      cleanup();
      socket.destroy();
      reject(new Error(`Timed out connecting to ${ipcPath}`));
    }, DISCORD_IPC_CONNECT_TIMEOUT_MS);

    const cleanup = () => {
      clearTimeout(timeoutRef);
      socket.removeListener("connect", handleConnect);
      socket.removeListener("error", handleError);
    };

    const handleConnect = () => {
      cleanup();
      resolve(socket);
    };

    const handleError = (err: Error) => {
      cleanup();
      socket.destroy();
      reject(err);
    };

    socket.once("connect", handleConnect);
    socket.once("error", handleError);
  });
}

function getDiscordIpcPaths(): string[] {
  const indexes = Array.from({ length: DISCORD_IPC_PATH_ATTEMPTS }, (_, index) => index);

  if (process.platform === "win32") {
    return indexes.flatMap((index) => [
      `\\\\?\\pipe\\discord-ipc-${index}`,
      `\\\\.\\pipe\\discord-ipc-${index}`,
    ]);
  }

  const runtimePaths = [
    process.env.XDG_RUNTIME_DIR,
    process.env.TMPDIR,
    process.env.TMP,
    process.env.TEMP,
    os.tmpdir(),
    "/tmp",
  ].filter((runtimePath): runtimePath is string => Boolean(runtimePath));

  return runtimePaths.flatMap((runtimePath) =>
    indexes.map((index) => path.join(runtimePath, `discord-ipc-${index}`))
  );
}

function createDiscordIpcJsonFrame(opcode: DiscordIpcOpcode, payload: unknown): Buffer {
  return createDiscordIpcFrame(opcode, Buffer.from(JSON.stringify(payload), "utf8"));
}

function createDiscordIpcFrame(opcode: DiscordIpcOpcode, payload: Buffer): Buffer {
  const header = Buffer.alloc(8);
  header.writeUInt32LE(opcode, 0);
  header.writeUInt32LE(payload.length, 4);

  return Buffer.concat([header, payload]);
}

function normalizeDiscordUser(data: DiscordRpcMessage["data"]): DiscordUser | null {
  const user = isDiscordRpcUser(data) ? data : data?.user;

  if (!user || typeof user.id !== "string" || typeof user.username !== "string") {
    return null;
  }

  return {
    id: user.id,
    avatar: normalizeDiscordAvatar(user.id, user.avatar),
    username: user.username,
  };
}

function isDiscordRpcUser(data: DiscordRpcMessage["data"]): data is DiscordRpcUser {
  return Boolean(data && "id" in data && "username" in data);
}

function normalizeDiscordAvatar(userId: string, avatar: unknown): string | null {
  if (typeof avatar !== "string" || !avatar) {
    return null;
  }

  if (avatar.startsWith("http://") || avatar.startsWith("https://")) {
    return avatar;
  }

  const extension = avatar.startsWith("a_") ? "gif" : "png";
  return `https://cdn.discordapp.com/avatars/${userId}/${avatar}.${extension}?size=128`;
}
