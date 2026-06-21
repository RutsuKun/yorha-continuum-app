import type { App } from "electron";
import type { WindowRegistry } from "./events";
import { autoUpdater } from "electron-updater";
import { emitToAll } from "./events";

const UPDATE_FEED_URL = "https://gitlab.yasupa.de/nams/releases/-/raw/v4/launcher-updates/";

export function initAutoUpdater(app: App, windows: WindowRegistry): void {
  // Object.defineProperty(app, 'isPackaged', {
  //   get() {
  //     return true;
  //   },
  // });

  if (app.isPackaged) {
    autoUpdater.setFeedURL({
      provider: "generic",
      url: UPDATE_FEED_URL
    });
    autoUpdater.autoDownload = false;
    autoUpdater.fullChangelog = false;
    autoUpdater.autoInstallOnAppQuit = false;
  }

  autoUpdater.on("checking-for-update", () => {
    emitToAll(windows, "updater:update-status", "checking");
  });

  autoUpdater.on("update-available", (info) => {
    const manual = process.platform === "darwin";
    const arch = process.arch; // "x64" | "arm64"

    const file = info.files.find((file) => {
      const url = file.url;

      if (arch === "arm64") {
        return url.endsWith("-arm64.dmg");
      }

      return url.endsWith(".dmg") && !url.endsWith("-arm64.dmg");
    });

    emitToAll(windows, "updater:update-status", "available", {
      version: info.version,
      notes: info.releaseNotes,
      downloadURL: manual && file ? `${UPDATE_FEED_URL}/${file.url}` : null,
    });
  });

  autoUpdater.on("update-not-available", () => {
    emitToAll(windows, "updater:update-status", "not-available");
    // emitToAll(windows, "updater:update-status", "available", {
    //   version: "2.1.4",
    //   notes: "test 123",
    //   downloadURL: null
    // });
  });

  autoUpdater.on("download-progress", (progress) => {
    emitToAll(windows, "updater:update-progress", progress);
  });

  autoUpdater.on("update-downloaded", () => {
    emitToAll(windows, "updater:update-status", "downloaded");
  });

  autoUpdater.on("error", (err) => {
    emitToAll(windows, "updater:update-status", "error", err.message);
  });
}

export function checkForUpdates(app: App, windows: WindowRegistry): void {
  if (app.isPackaged) {
    void autoUpdater.checkForUpdates();
    return;
  }

  emitToAll(windows, "updater:update-status", "not-available");
}

export function downloadUpdate(): void {
  void autoUpdater.downloadUpdate();
}

export function installUpdate(): void {
  autoUpdater.quitAndInstall();
}
