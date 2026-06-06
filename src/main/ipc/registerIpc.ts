import { app, dialog, ipcMain, shell } from "electron";
import fs from "node:fs/promises";
import { existsSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { emitToAll } from "../events";
import { detectSteamGamePath } from "../game/steam";
import { getOsType } from "../platform";
import { runGame } from "../runGame";
import { checkForUpdates, downloadUpdate, installUpdate } from "../updater";
import type { GameStatusMonitor } from "../game/statusMonitor";
import type { WindowManager } from "../windows/windowManager";

export interface RegisterIpcOptions {
  windowManager: WindowManager;
  gameStatusMonitor: GameStatusMonitor;
}

function quoteShortcutArg(value: string): string {
  return `"${value.replace(/"/g, '\\"')}"`;
}

function sanitizeShortcutName(value: string): string {
  return value.replace(/[<>:"/\\|?*]/g, "").trim() || "YoRHa Continuum";
}

export function registerIpc({ windowManager, gameStatusMonitor }: RegisterIpcOptions): void {
  const { windows } = windowManager;

  ipcMain.on("updater:check-update", () => {
    checkForUpdates(app, windows);
  });
  ipcMain.on("updater:start-update-download", () => {
    downloadUpdate();
  });
  ipcMain.on("updater:install-update", () => {
    installUpdate();
  });

  ipcMain.handle("window:open-auth", () => {
    windowManager.createAuthWindow();
  });
  ipcMain.handle("app:getVersion", () => app.getVersion());
  ipcMain.handle("os:type", () => getOsType());
  ipcMain.handle("path:homeDir", () => os.homedir());
  ipcMain.handle("path:resolve", (_event, ...segments: string[]) => path.resolve(...segments));
  ipcMain.handle("dialog:open", async (_event, options) => {
    const result = await dialog.showOpenDialog(
      windowManager.getMainWindow(),
      (options ?? {}) as Electron.OpenDialogOptions
    );

    if ((options as Electron.OpenDialogOptions | undefined)?.properties?.includes("multiSelections")) {
      return result.filePaths;
    }

    if ((options as { multiple?: boolean } | undefined)?.multiple) {
      return result.filePaths;
    }

    return result.filePaths[0] ?? null;
  });
  ipcMain.handle("shell:open", (_event, target: string) => shell.openExternal(target));
  ipcMain.handle("process:relaunch", () => app.relaunch());
  ipcMain.handle("process:exit", () => app.quit());

  ipcMain.handle("window:minimize", (_event, label: string) => windowManager.minimize(label));
  ipcMain.handle("window:close", (_event, label: string) => windowManager.close(label));
  ipcMain.handle("window:focus", (_event, label: string) => windowManager.focus(label));
  ipcMain.handle("window:show", (_event, label: string) => windowManager.show(label));
  ipcMain.handle("window:hide", (_event, label: string) => windowManager.hide(label));
  ipcMain.handle("window:isVisible", (_event, label: string) => windowManager.isVisible(label));
  ipcMain.handle("window:setTitle", (_event, label: string, title: string) => windowManager.setTitle(label, title));
  ipcMain.handle("window:setResizable", (_event, label: string, value: boolean) => windowManager.setResizable(label, value));
  ipcMain.handle("window:setSize", (_event, label: string, width: number, height: number) => {
    windowManager.setSize(label, width, height);
  });
  ipcMain.handle("window:center", (_event, label: string) => windowManager.center(label));
  ipcMain.handle("window:getAll", () => windowManager.getWindowLabels());
  ipcMain.handle("window:create", (_event, label: string, options: { url?: string }) => {
    if (!windowManager.hasWindow(label)) {
      windowManager.createWindow(label, options?.url);
    }

    return label;
  });

  ipcMain.handle("event:emit", (_event, channel: string, payload?: unknown) => {
    emitToAll(windows, channel, payload);
  });

  ipcMain.handle("fs:exists", async (_event, target: string) => existsSync(target));
  ipcMain.handle("fs:rename", async (_event, oldPath: string, newPath: string) => fs.rename(oldPath, newPath));
  ipcMain.handle("fs:mkdir", async (_event, target: string) => fs.mkdir(target, { recursive: true }));
  ipcMain.handle("fs:readTextFile", async (_event, target: string) => fs.readFile(target, "utf8"));
  ipcMain.handle("fs:writeTextFile", async (_event, target: string, data: string) => fs.writeFile(target, data, "utf8"));
  ipcMain.handle("fs:writeFile", async (_event, target: string, data: number[]) => fs.writeFile(target, Buffer.from(data)));
  ipcMain.handle("fs:remove", async (_event, target: string) => fs.rm(target, { recursive: true, force: true }));

  ipcMain.handle("invoke", async (_event, command: string, payload: Record<string, unknown>) => {
    switch (command) {
      case "detect_steam_game_path":
        return detectSteamGamePath();
      case "run_game":
        await runGame(String(payload.launcherExePath ?? ""), String(payload.gameExePath ?? ""));
        return null;
      case "create_desktop_shortcut": {
        const launcherFile = String(payload.launcherFile ?? "");
        const modFile = String(payload.modFile ?? "");
        const gameExePath = String(payload.gameExePath ?? "");
        const shortcutName = sanitizeShortcutName(String(payload.shortcutName ?? path.parse(modFile).name));

        if (!launcherFile || !modFile || !gameExePath) {
          throw new Error("Missing shortcut data");
        }

        const appDataPath = path.join(app.getPath("appData"), "yorha-continuum-app");
        const launcherExePath = path.join(appDataPath, path.basename(launcherFile));
        const shortcutPath = path.join(app.getPath("desktop"), `${shortcutName}.lnk`);
        const operation = existsSync(shortcutPath) ? "replace" : "create";
        const args = [
          "--nier-path",
          quoteShortcutArg(path.dirname(gameExePath)),
          "--only",
          quoteShortcutArg(path.basename(modFile))
        ].join(" ");

        const created = shell.writeShortcutLink(shortcutPath, operation, {
          target: launcherExePath,
          args,
          cwd: appDataPath,
          icon: launcherExePath
        });

        if (!created) {
          throw new Error("Failed to create desktop shortcut");
        }

        return shortcutPath;
      }
      case "delete_desktop_shortcut": {
        const modFile = String(payload.modFile ?? "");
        const shortcutName = sanitizeShortcutName(String(payload.shortcutName ?? path.parse(modFile).name));
        const shortcutPath = path.join(app.getPath("desktop"), `${shortcutName}.lnk`);

        await fs.rm(shortcutPath, { force: true });

        return shortcutPath;
      }
      case "open_devtools":
        windowManager.getMainWindow().webContents.openDevTools({ mode: "detach" });
        return null;
      case "open_folder":
        if (payload.path) {
          await shell.openPath(String(payload.path));
        }
        return null;
      case "is_game_opened":
        return gameStatusMonitor.isGameOpened();
      case "ipc_send_command":
        return null;
      default:
        return null;
    }
  });
}
