import { createWriteStream, existsSync } from "node:fs";
import fs from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { Readable, Transform } from "node:stream";
import { pipeline } from "node:stream/promises";

import { EnvironmentInfo } from "@shared/environment";
import AdmZip from "adm-zip";
import { app, dialog, ipcMain, shell } from "electron";

import { getAppDataRoot } from "../appDataRoot";
import { createDesktopShortcut, deleteDesktopShortcut } from "../desktopShortcut";
import { emitToAll } from "../events";
import type { GameStatusMonitor } from "../game/statusMonitor";
import { detectSteamGamePath } from "../game/steam";
import { getNexusBundledManifest, installNexusBundledFile } from "../nexusBundle";
import { getOsType } from "../platform";
import {
  detectGamePathForWineRuntime,
  detectWineAppDataPath,
  detectWineRuntime,
  detectWineRuntimeCandidates,
  runGame,
  verifyGameInWineRuntime,
} from "../runGame";
import { checkForUpdates, downloadUpdate, installUpdate, openStoreUrl } from "../updater";
import { isNexusModsBuild, runtimeAppVersion } from "../utils";
import type { AuthWindowFlow, WindowManager } from "../windows/windowManager";

export interface RegisterIpcOptions {
  windowManager: WindowManager;
  gameStatusMonitor: GameStatusMonitor;
  consumeShortcutLaunchMod: () => string | null;
}

function getEnvironmentInfo(): EnvironmentInfo {
  const cpus = os.cpus();
  const cpuModel = cpus.find((cpu) => cpu.model.trim())?.model.trim() ?? null;

  return {
    appName: app.getName(),
    appVersion: runtimeAppVersion,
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
      v8: process.versions.v8,
    },
  };
}

const NO_CACHE_RELEASES_HOSTS = new Set(["releases.yasupa.de", "launcher-updates.yasupa.de"]);
const NO_CACHE_MANIFESTS_URL = "http://releases.yasupa.de/manifests.json";
const CACHE_BUSTER_PARAM = "_t";
const DOWNLOAD_PROGRESS_INTERVAL = 150;

interface DownloadFileRequestInit {
  cache?: string;
  headers?: Record<string, string>;
  method?: string;
}

function withFreshReleaseRequest(
  url: string,
  init: DownloadFileRequestInit = {}
): [string, DownloadFileRequestInit] {
  let requestUrl: URL;

  try {
    requestUrl = new URL(url);
  } catch {
    return [url, init];
  }

  if (
    !NO_CACHE_RELEASES_HOSTS.has(requestUrl.hostname) &&
    requestUrl.toString() !== NO_CACHE_MANIFESTS_URL
  ) {
    return [url, init];
  }

  requestUrl.searchParams.set(CACHE_BUSTER_PARAM, Date.now().toString());

  return [
    requestUrl.toString(),
    {
      ...init,
      cache: "no-store",
    },
  ];
}

function getZipEntryPathParts(entryName: string): string[] {
  return entryName.replace(/\\/g, "/").split("/").filter(Boolean);
}

function getSingleRootFolderToStrip(zip: AdmZip, targetRoot: string): string | null {
  const rootFolders = new Set<string>();

  for (const entry of zip.getEntries()) {
    const parts = getZipEntryPathParts(entry.entryName);

    if (!parts.length) {
      continue;
    }

    rootFolders.add(parts[0]);

    if (rootFolders.size > 1) {
      return null;
    }
  }

  const [rootFolder] = [...rootFolders];
  const targetFolder = path.basename(targetRoot);

  return rootFolder && rootFolder.toLowerCase() === targetFolder.toLowerCase() ? rootFolder : null;
}

function getZipEntryTarget(
  targetRoot: string,
  entryName: string,
  rootFolderToStrip: string | null
): string | null {
  const normalizedEntryName = entryName.replace(/\\/g, "/");

  if (path.posix.isAbsolute(normalizedEntryName) || path.win32.isAbsolute(normalizedEntryName)) {
    throw new Error(`Zip entry uses an absolute path: ${entryName}`);
  }

  const parts = getZipEntryPathParts(normalizedEntryName);
  const targetParts =
    rootFolderToStrip && parts[0]?.toLowerCase() === rootFolderToStrip.toLowerCase()
      ? parts.slice(1)
      : parts;

  if (!targetParts.length) {
    return null;
  }

  const entryTarget = path.resolve(targetRoot, ...targetParts);
  const relativePath = path.relative(targetRoot, entryTarget);

  if (relativePath.startsWith("..") || path.isAbsolute(relativePath)) {
    throw new Error(`Zip entry escapes target directory: ${entryName}`);
  }

  return entryTarget;
}

function getPayloadString(payload: Record<string, unknown>, key: string): string {
  const value = payload[key];

  return typeof value === "string" ? value : "";
}

async function extractZip(zipPath: string, targetDirectory: string): Promise<void> {
  const targetRoot = path.resolve(targetDirectory);
  const zip = new AdmZip(zipPath);
  const rootFolderToStrip = getSingleRootFolderToStrip(zip, targetRoot);

  await fs.mkdir(targetRoot, { recursive: true });

  for (const entry of zip.getEntries()) {
    const entryTarget = getZipEntryTarget(targetRoot, entry.entryName, rootFolderToStrip);

    if (!entryTarget) {
      continue;
    }

    if (entry.isDirectory) {
      await fs.mkdir(entryTarget, { recursive: true });
      continue;
    }

    await fs.mkdir(path.dirname(entryTarget), { recursive: true });
    await fs.writeFile(entryTarget, entry.getData());
  }
}

export function registerIpc({
  windowManager,
  gameStatusMonitor,
  consumeShortcutLaunchMod,
}: RegisterIpcOptions): void {
  const { windows } = windowManager;

  ipcMain.on("updater:check-update", (event) => {
    const splashWindow = windows.get("splash");
    const isFromSplash = Boolean(
      splashWindow && !splashWindow.isDestroyed() && event.sender === splashWindow.webContents
    );
    checkForUpdates(app, windows, !isFromSplash);
  });
  ipcMain.on("updater:start-update-download", () => {
    downloadUpdate();
  });
  ipcMain.on("updater:install-update", () => {
    installUpdate();
  });
  ipcMain.on("updater:open-store", (_event, targetUrl?: string, fallbackUrl?: string) => {
    void openStoreUrl(targetUrl, fallbackUrl);
  });

  ipcMain.handle("window:open-auth", (_event, flow?: AuthWindowFlow) => {
    const authFlow = flow ? flow : "sign-in";
    windowManager.createAuthWindow(authFlow);
  });
  ipcMain.handle("window:open-update-splash", () => windowManager.openSplashForUpdate());
  ipcMain.handle("window:show-main", () => windowManager.showMainWindow());
  ipcMain.handle("app:getVersion", () => runtimeAppVersion);
  ipcMain.handle("app:getEnvironmentInfo", () => getEnvironmentInfo());
  ipcMain.handle("os:type", () => getOsType());
  ipcMain.handle("path:appDataRoot", () => getAppDataRoot());
  ipcMain.handle("path:homeDir", () => os.homedir());
  ipcMain.handle("path:resolve", (_event, ...segments: string[]) => path.resolve(...segments));
  ipcMain.handle("dialog:open", async (_event, options) => {
    const result = await dialog.showOpenDialog(
      windowManager.getMainWindow(),
      (options ?? {}) as Electron.OpenDialogOptions
    );

    if (
      (options as Electron.OpenDialogOptions | undefined)?.properties?.includes("multiSelections")
    ) {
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
  ipcMain.handle("window:setTitle", (_event, label: string, title: string) =>
    windowManager.setTitle(label, title)
  );
  ipcMain.handle("window:setResizable", (_event, label: string, value: boolean) =>
    windowManager.setResizable(label, value)
  );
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

  ipcMain.handle("fs:exists", (_event, target: string) => existsSync(target));
  ipcMain.handle("fs:rename", async (_event, oldPath: string, newPath: string) =>
    fs.rename(oldPath, newPath)
  );
  ipcMain.handle("fs:mkdir", async (_event, target: string) =>
    fs.mkdir(target, { recursive: true })
  );
  ipcMain.handle("fs:readTextFile", async (_event, target: string) => fs.readFile(target, "utf8"));
  ipcMain.handle("fs:writeTextFile", async (_event, target: string, data: string) =>
    fs.writeFile(target, data, "utf8")
  );
  ipcMain.handle("fs:writeFile", async (_event, target: string, data: number[]) =>
    fs.writeFile(target, Buffer.from(data))
  );
  ipcMain.handle("fs:remove", async (_event, target: string) =>
    fs.rm(target, { recursive: true, force: true })
  );
  ipcMain.handle("fs:extractZip", async (_event, zipPath: string, target: string) =>
    extractZip(zipPath, target)
  );
  ipcMain.handle("nexus:getBundledManifest", async () => getNexusBundledManifest());
  ipcMain.handle(
    "nexus:installBundledFile",
    async (_event, manifestId: string, targetPath: string) =>
      installNexusBundledFile(manifestId, targetPath)
  );
  ipcMain.handle(
    "fs:downloadFile",
    async (
      event,
      downloadId: string,
      url: string,
      target: string,
      init?: DownloadFileRequestInit
    ) => {
      if (isNexusModsBuild) {
        throw new Error("Runtime file downloads are disabled in Nexus Mods builds.");
      }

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
      const tempTarget = path.join(
        path.dirname(target),
        `.${path.basename(target)}.${downloadId}.download`
      );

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
            total,
          });
        }
      };

      const progress = new Transform({
        transform(chunk: Buffer, _encoding, callback) {
          loaded += chunk.length;
          sendProgress();
          callback(null, chunk);
        },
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
    }
  );

  ipcMain.handle("invoke", async (_event, command: string, payload: Record<string, unknown>) => {
    const gameExePath = typeof payload.gameExePath === "string" ? payload.gameExePath : null;
    const winePath = typeof payload.winePath === "string" ? payload.winePath : null;

    switch (command) {
      case "detect_steam_game_path":
        return detectSteamGamePath();
      case "run_game": {
        // gameStatusMonitor.setGameExePath(gameExePath, winePath);
        const extraLauncherArgs = Array.isArray(payload.extraLauncherArgs)
          ? payload.extraLauncherArgs.filter(
              (argument): argument is string => typeof argument === "string"
            )
          : [];

        runGame(
          getPayloadString(payload, "launcherExePath"),
          getPayloadString(payload, "gameExePath"),
          winePath,
          extraLauncherArgs
        );
        return null;
      }
      case "detect_wine_runtime":
        return detectWineRuntime(gameExePath, winePath);
      case "detect_wine_candidates":
        return detectWineRuntimeCandidates(gameExePath);
      case "verify_game_in_wine_runtime":
        return verifyGameInWineRuntime(gameExePath, winePath);
      case "detect_game_path_for_wine_runtime":
        return detectGamePathForWineRuntime(winePath);
      case "detect_wine_app_data_path":
        return detectWineAppDataPath(gameExePath, winePath);
      case "create_desktop_shortcut": {
        return createDesktopShortcut({
          modId: getPayloadString(payload, "modId"),
          shortcutName: getPayloadString(payload, "shortcutName"),
        });
      }
      case "delete_desktop_shortcut": {
        return deleteDesktopShortcut({
          modId: getPayloadString(payload, "modId"),
          shortcutName: getPayloadString(payload, "shortcutName"),
        });
      }
      case "consume_launch_mod_request":
        return consumeShortcutLaunchMod();
      case "open_devtools":
        windowManager.getMainWindow().webContents.openDevTools({ mode: "detach" });
        return null;
      case "open_folder":
        if (typeof payload.path === "string") {
          await shell.openPath(payload.path);
        }
        return null;
      case "is_game_opened":
        return gameStatusMonitor.isGameOpened(
          typeof payload.gameExePath === "string" ? payload.gameExePath : undefined,
          typeof payload.winePath === "string" ? payload.winePath : undefined
        );
      default:
        return null;
    }
  });
}
