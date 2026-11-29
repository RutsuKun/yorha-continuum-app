import { createRequire } from "node:module";
import path from "node:path";

import type { App } from "electron";
// import { app } from "electron";
import { autoUpdater } from "electron-updater";

import type { UpdateInfo, UpdateStatus } from "../types/updater";
import type { WindowRegistry } from "./events";
import { emitToAll } from "./events";
import { runtimeReleaseProfile } from "./utils";

const appPlatform =
  process.platform === "win32" ? "win" : process.platform === "darwin" ? "mac" : "linux";
const ELECTRON_UPDATER_FEED_URL = runtimeReleaseProfile.updateUrl.replace(
  "{platform}",
  appPlatform
);

// if (!app.isPackaged) {
//   Object.defineProperty(app, "isPackaged", {
//     get() {
//       return true;
//     },
//   });
// }

interface SparkleBridge {
  start: (options: {
    frameworkPath: string;
    onStatus: (status: UpdateStatus, data?: UpdateInfo | string) => void;
  }) => boolean;
  checkForUpdates: () => void;
  checkForUpdatesInBackground?: () => void;
}

type SparkleStatusState = {
  status: UpdateStatus;
  data?: UpdateInfo | string;
};

const nativeRequire = createRequire(__filename);

let windowsRef: WindowRegistry | null = null;
let sparkleBridge: SparkleBridge | null = null;
let sparkleInitError: string | null = null;
let _sparkleStatus: SparkleStatusState | null = null;

function getUnpackedPath(target: string): string {
  return target.includes("app.asar") ? target.replace("app.asar", "app.asar.unpacked") : target;
}

function getSparkleBridgePath(): string {
  return getUnpackedPath(path.join(__dirname, "..", "native", "sparkle.node"));
}

function getSparkleFrameworkPath(): string {
  return path.join(process.resourcesPath, "..", "Frameworks", "Sparkle.framework");
}

function emitUpdateStatus(
  windows: WindowRegistry,
  status: UpdateStatus,
  data?: UpdateInfo | string
): void {
  emitToAll(windows, "updater:update-status", status, data);
}

function isUpdateStatus(status: unknown): status is UpdateStatus {
  return (
    status === "checking" ||
    status === "available" ||
    status === "not-available" ||
    status === "downloaded" ||
    status === "error" ||
    status === "exit"
  );
}

function rememberSparkleStatus(
  status: UpdateStatus,
  data?: UpdateInfo | string,
  windows: WindowRegistry | null = windowsRef
): void {
  _sparkleStatus = { status, data };

  if (windows) {
    emitUpdateStatus(windows, status, data);
  }
}

function handleSparkleStatus(
  app: App,
  windows: WindowRegistry,
  status: UpdateStatus,
  data?: UpdateInfo | string
): void {
  console.log("[SPARKLE] handleSparkleStatus: ", status, data);

  if (!isUpdateStatus(status)) {
    return;
  }

  if (status === "exit") {
    app.quit();
    return;
  }

  if (status === "available") {
    const main = windows.get("main");
    const splash = windows.get("splash");

    if (main) {
      main.hide();
    }

    if (splash) {
      splash.hide();
    }
    return;
  }

  if (status === "error") {
    rememberSparkleStatus(status, typeof data === "string" ? data : "Sparkle update check failed");
    return;
  }

  rememberSparkleStatus(status);
}

// @ts-ignore
function _emitStoredSparkleStatus(windows: WindowRegistry): boolean {
  if (!_sparkleStatus) {
    return false;
  }

  emitUpdateStatus(windows, _sparkleStatus.status, _sparkleStatus.data);
  return true;
}

function emitSparkleError(windows: WindowRegistry, error: unknown): void {
  rememberSparkleStatus("error", error instanceof Error ? error.message : String(error), windows);
}

function runSparkleUpdateCheck(windows: WindowRegistry, options: { background: boolean }): void {
  if (!sparkleBridge) {
    rememberSparkleStatus("error", "Sparkle updater is unavailable", windows);
    return;
  }

  rememberSparkleStatus("checking", undefined, windows);

  try {
    if (options.background && sparkleBridge.checkForUpdatesInBackground) {
      sparkleBridge.checkForUpdatesInBackground();
      return;
    }

    sparkleBridge.checkForUpdates();
  } catch (error) {
    emitSparkleError(windows, error);
  }
}

function initSparkleUpdater(app: App, windows: WindowRegistry): boolean {
  if (!app.isPackaged) {
    return false;
  }

  try {
    const bridge = nativeRequire(getSparkleBridgePath()) as SparkleBridge;
    bridge.start({
      frameworkPath: getSparkleFrameworkPath(),
      onStatus: (status, data) => handleSparkleStatus(app, windows, status, data),
    });

    sparkleBridge = bridge;
    sparkleInitError = null;
    console.info("[Updater] Sparkle updater initialized");
    return true;
  } catch (error) {
    sparkleBridge = null;
    sparkleInitError = error instanceof Error ? error.message : String(error);
    console.error("[Updater] Failed to initialize Sparkle updater", error);
    return false;
  }
}

function initElectronUpdater(app: App, windows: WindowRegistry): void {
  if (app.isPackaged) {
    autoUpdater.setFeedURL({
      provider: "generic",
      url: ELECTRON_UPDATER_FEED_URL,
    });
    autoUpdater.autoDownload = false;
    autoUpdater.fullChangelog = false;
    autoUpdater.autoInstallOnAppQuit = false;
  }

  autoUpdater.on("checking-for-update", () => {
    emitUpdateStatus(windows, "checking");
  });

  autoUpdater.on("update-available", (info) => {
    emitUpdateStatus(windows, "available", {
      version: info.version,
      notes: typeof info.releaseNotes === "string" ? info.releaseNotes : undefined,
    });
  });

  autoUpdater.on("update-not-available", () => {
    emitUpdateStatus(windows, "not-available");
  });

  autoUpdater.on("download-progress", (progress) => {
    emitToAll(windows, "updater:update-progress", progress);
  });

  autoUpdater.on("update-downloaded", () => {
    emitUpdateStatus(windows, "downloaded");
  });

  autoUpdater.on("error", (err) => {
    emitUpdateStatus(windows, "error", err.message);
  });
}

export function initAutoUpdater(app: App, windows: WindowRegistry): void {
  windowsRef = windows;

  if (process.platform === "darwin") {
    if (initSparkleUpdater(app, windows)) {
      runSparkleUpdateCheck(windows, { background: true });
    }

    return;
  }

  if (process.platform === "win32") {
    initElectronUpdater(app, windows);
  }
}

export function checkForUpdates(app: App, windows: WindowRegistry, background = true): void {
  if (process.platform === "darwin") {
    if (!app.isPackaged) {
      emitUpdateStatus(windows, "not-available");
      return;
    }

    if (sparkleInitError) {
      emitUpdateStatus(windows, "error", sparkleInitError);
      return;
    }

    // if (emitStoredSparkleStatus(windows)) {
    //   return;
    // }

    runSparkleUpdateCheck(windows, { background });
    return;
  }

  if (process.platform === "win32" && app.isPackaged) {
    void autoUpdater.checkForUpdates();
    return;
  }

  emitUpdateStatus(windows, "not-available");
}

export function downloadUpdate(): void {
  if (process.platform === "darwin") {
    if (windowsRef) {
      runSparkleUpdateCheck(windowsRef, { background: false });
    }

    return;
  }

  if (process.platform === "win32") {
    void autoUpdater.downloadUpdate();
  }
}

export function installUpdate(): void {
  if (process.platform === "win32") {
    autoUpdater.quitAndInstall();
  }
}
