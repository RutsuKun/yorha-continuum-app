import { app, dialog, ipcMain, shell } from "electron";
import fs from "node:fs/promises";
import { createWriteStream, existsSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { Readable, Transform } from "node:stream";
import { pipeline } from "node:stream/promises";
import { emitToAll } from "../events";
import { detectSteamGamePath } from "../game/steam";
import { getOsType } from "../platform";
import { detectWineAppDataPath, detectWineRuntime, runGame } from "../runGame";
import { checkForUpdates, downloadUpdate, installUpdate } from "../updater";
import type { GameStatusMonitor } from "../game/statusMonitor";
import type { WindowManager } from "../windows/windowManager";
import { EnvironmentInfo } from "@/types/environment";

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

function getEnvironmentInfo(): EnvironmentInfo {
  const cpus = os.cpus();
  const cpuModel = cpus.find((cpu) => cpu.model.trim())?.model.trim() ?? null;

  return {
    appName: app.getName(),
    appVersion: app.getVersion(),
    arch: process.arch,
    cpuCount: cpus.length,
    cpuModel,
    endianness: os.endianness(),
    freeMemoryBytes: os.freemem(),
    isPackaged: app.isPackaged,
    machine: os.machine(),
    osName: os.type(),
    osRelease: os.release(),
    osType: getOsType(),
    osVersion: os.version(),
    platform: process.platform,
    totalMemoryBytes: os.totalmem(),
    versions: {
      chrome: process.versions.chrome,
      electron: process.versions.electron,
      node: process.versions.node,
      v8: process.versions.v8
    }
  };
}

const NO_CACHE_RELEASES_HOST = "releases.yasupa.de";
const NO_CACHE_MANIFESTS_URL = "https://gitlab.yasupa.de/nams/releases/-/raw/v4/manifests.json";
const CACHE_BUSTER_PARAM = "_t";
const DOWNLOAD_PROGRESS_INTERVAL = 150;

interface DownloadFileRequestInit {
  cache?: string;
  headers?: Record<string, string>;
  method?: string;
}

function withFreshReleaseRequest(url: string, init: DownloadFileRequestInit = {}): [string, DownloadFileRequestInit] {
  let requestUrl: URL;

  try {
    requestUrl = new URL(url);
  } catch {
    return [url, init];
  }

  if (requestUrl.hostname !== NO_CACHE_RELEASES_HOST && requestUrl.toString() !== NO_CACHE_MANIFESTS_URL) {
    return [url, init];
  }

  requestUrl.searchParams.set(CACHE_BUSTER_PARAM, Date.now().toString());

  return [
    requestUrl.toString(),
    {
      ...init,
      cache: "no-store"
    }
  ];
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
  ipcMain.handle("app:getEnvironmentInfo", () => getEnvironmentInfo());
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
  ipcMain.handle("process:relaunch", () => {
    app.relaunch();
    app.quit();
  });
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
  ipcMain.handle("fs:downloadFile", async (
    event,
    downloadId: string,
    url: string,
    target: string,
    init?: DownloadFileRequestInit
  ) => {
    const [requestUrl, requestInit] = withFreshReleaseRequest(url, init);
    const response = await fetch(requestUrl, requestInit as RequestInit);

    if (!response.ok) {
      throw new Error(`Download error: ${response.status} ${response.statusText}`);
    }

    if (!response.body) {
      throw new Error("Download error: response body is empty");
    }

    const contentLength = response.headers.get("Content-Length");
    const total = contentLength ? parseInt(contentLength, 10) : null;
    const tempTarget = path.join(path.dirname(target), `.${path.basename(target)}.${downloadId}.download`);

    await fs.mkdir(path.dirname(target), { recursive: true });
    await fs.rm(tempTarget, { force: true });

    let loaded = 0;
    let lastUpdate = 0;

    const sendProgress = (force = false) => {
      const now = Date.now();

      if (!force && now - lastUpdate < DOWNLOAD_PROGRESS_INTERVAL) {
        return;
      }

      lastUpdate = now;

      if (!event.sender.isDestroyed()) {
        event.sender.send("fs:downloadFile:progress", {
          id: downloadId,
          loaded,
          total
        });
      }
    };

    const progress = new Transform({
      transform(chunk: Buffer, _encoding, callback) {
        loaded += chunk.length;
        sendProgress();
        callback(null, chunk);
      }
    });

    sendProgress(true);

    try {
      await pipeline(
        Readable.fromWeb(response.body as unknown as Parameters<typeof Readable.fromWeb>[0]),
        progress,
        createWriteStream(tempTarget)
      );
      await fs.rename(tempTarget, target);
      sendProgress(true);
    } catch (error) {
      await fs.rm(tempTarget, { force: true });
      throw error;
    }
  });

  ipcMain.handle("invoke", async (_event, command: string, payload: Record<string, unknown>) => {
    switch (command) {
      case "detect_steam_game_path":
        return detectSteamGamePath();
      case "run_game": {
        const winePath = typeof payload.winePath === "string" ? payload.winePath : null;
        gameStatusMonitor.setGameExePath(
          String(payload.gameExePath ?? "") || null,
          winePath
        );
        await runGame(String(payload.launcherExePath ?? ""), String(payload.gameExePath ?? ""), winePath);
        return null;
      }
      case "detect_wine_runtime":
        return detectWineRuntime(typeof payload.gameExePath === "string" ? payload.gameExePath : null);
      case "detect_wine_app_data_path":
        return detectWineAppDataPath(typeof payload.gameExePath === "string" ? payload.gameExePath : null);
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
        return gameStatusMonitor.isGameOpened(
          typeof payload.gameExePath === "string" ? payload.gameExePath : undefined,
          typeof payload.winePath === "string" ? payload.winePath : undefined
        );
      case "ipc_send_command":
        return null;
      default:
        return null;
    }
  });
}
