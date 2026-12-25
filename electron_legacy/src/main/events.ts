import type { BrowserWindow } from "electron";

export type WindowRegistry = Map<string, BrowserWindow>;

export function emitToAll(windows: WindowRegistry, channel: string, ...args: unknown[]): void {
  for (const win of windows.values()) {
    if (!win.isDestroyed()) {
      win.webContents.send(channel, ...args);
    }
  }
}
