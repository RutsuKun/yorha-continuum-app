import { createRequire } from "node:module";
import path from "node:path";

import type { App } from "electron";
import { net, shell } from "electron";
import { autoUpdater } from "electron-updater";

import type { UpdateInfo, UpdateStatus } from "../types/updater";
import type { WindowRegistry } from "./events";
import { emitToAll } from "./events";
import { getLinuxPackageType } from "./platform";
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
      packageType: process.platform === "linux" ? "appimage" : undefined,
      updateAction: "auto",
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

function parseSemver(v: string): number[] {
  return v
    .replace(/^v/, "")
    .split("-")[0]
    .split(".")
    .map((part) => parseInt(part, 10) || 0);
}

function isVersionNewer(remoteVersion: string, currentVersion: string): boolean {
  const remote = parseSemver(remoteVersion);
  const current = parseSemver(currentVersion);

  for (let i = 0; i < Math.max(remote.length, current.length); i++) {
    const r = remote[i] ?? 0;
    const c = current[i] ?? 0;
    if (r > c) return true;
    if (r < c) return false;
  }

  return remoteVersion !== currentVersion;
}

function parseLatestYaml(text: string): { version?: string; releaseNotes?: string } {
  const versionMatch = text.match(/^version:\s*(.+)$/m);
  const version = versionMatch ? versionMatch[1].trim().replace(/^['"]|['"]$/g, "") : undefined;

  let releaseNotes: string | undefined;
  const notesBlockMatch = text.match(
    /^releaseNotes:\s*(?:\|-?|>)?\r?\n([\s\S]*?)(?=\r?\n[a-zA-Z0-9_-]+:|$)/m
  );
  if (notesBlockMatch) {
    const rawLines = notesBlockMatch[1].split(/\r?\n/);
    const nonBlankLines = rawLines.filter((l) => l.trim().length > 0);
    const minIndent = nonBlankLines.reduce((min, l) => {
      const indent = l.match(/^\s*/)?.[0].length ?? 0;
      return Math.min(min, indent);
    }, Infinity);

    releaseNotes = rawLines
      .map((l) => (minIndent === Infinity ? l : l.slice(minIndent)))
      .join("\n")
      .trim();
  } else {
    const singleLineMatch = text.match(/^releaseNotes:\s*(.+)$/m);
    if (singleLineMatch) {
      releaseNotes = singleLineMatch[1].trim().replace(/^['"]|['"]$/g, "");
    }
  }

  return { version, releaseNotes };
}

async function checkLinuxStoreUpdates(app: App, windows: WindowRegistry): Promise<void> {
  emitUpdateStatus(windows, "checking");

  const feedUrl = `${ELECTRON_UPDATER_FEED_URL.replace(/\/?$/, "/")}latest-linux.yml`;
  const pkgType = getLinuxPackageType();

  try {
    const response = await net.fetch(feedUrl, {
      headers: {
        "User-Agent": `${runtimeReleaseProfile.artifactPrefix}/${app.getVersion()} (${pkgType})`,
      },
    });

    if (!response.ok) {
      console.warn(`[Updater] Linux update feed returned ${response.status}: ${feedUrl}`);
      emitUpdateStatus(windows, "not-available");
      return;
    }

    const text = await response.text();
    const { version, releaseNotes } = parseLatestYaml(text);

    if (!version) {
      console.warn("[Updater] Unable to parse version from Linux update feed");
      emitUpdateStatus(windows, "not-available");
      return;
    }

    if (!isVersionNewer(version, app.getVersion())) {
      console.info(`[Updater] Linux app is up to date (${app.getVersion()})`);
      emitUpdateStatus(windows, "not-available");
      return;
    }

    let storeUrl = "";
    let storeFallbackUrl = "";
    let storeName = "";
    let updateAction: "store" | "manual" = "store";

    if (pkgType === "flatpak") {
      const flatpakId = runtimeReleaseProfile.flatpakId ?? runtimeReleaseProfile.appId;
      const customUrl = runtimeReleaseProfile.flatpakUrl;

      if (customUrl) {
        if (customUrl.startsWith("appstream://")) {
          storeUrl = customUrl;
          storeFallbackUrl = flatpakId ? `https://flathub.org/apps/${flatpakId}` : customUrl;
        } else {
          storeUrl = flatpakId ? `appstream://${flatpakId}` : customUrl;
          storeFallbackUrl = customUrl;
        }
      } else {
        storeUrl = flatpakId ? `appstream://${flatpakId}` : "";
        storeFallbackUrl = flatpakId ? `https://flathub.org/apps/${flatpakId}` : "";
      }
      storeUrl = storeUrl || storeFallbackUrl;
      storeFallbackUrl = storeFallbackUrl || storeUrl;
      storeName = "Flathub / Software Center";
      updateAction = "store";
    } else if (pkgType === "snap") {
      const snapAppId =
        runtimeReleaseProfile.snapStoreAppId ?? runtimeReleaseProfile.artifactPrefix;
      const customUrl = runtimeReleaseProfile.snapStoreUrl;

      if (customUrl) {
        if (customUrl.startsWith("snap://")) {
          storeUrl = customUrl;
          storeFallbackUrl = snapAppId ? `https://snapcraft.io/${snapAppId}` : customUrl;
        } else {
          storeUrl = snapAppId ? `snap://${snapAppId}` : customUrl;
          storeFallbackUrl = customUrl;
        }
      } else {
        storeUrl = snapAppId ? `snap://${snapAppId}` : "";
        storeFallbackUrl = snapAppId ? `https://snapcraft.io/${snapAppId}` : "";
      }
      storeUrl = storeUrl || storeFallbackUrl;
      storeFallbackUrl = storeFallbackUrl || storeUrl;
      storeName = "Snap Store";
      updateAction = "store";
    } else {
      storeUrl = ELECTRON_UPDATER_FEED_URL;
      storeFallbackUrl = "https://discord.com/invite/ybrNMCRT5G";
      storeName = "Direct Download";
      updateAction = "manual";
    }

    emitUpdateStatus(windows, "available", {
      version,
      notes: releaseNotes,
      packageType: pkgType,
      updateAction,
      storeUrl,
      storeFallbackUrl,
      storeName,
    });
  } catch (error) {
    console.error("[Updater] Failed to check Linux store updates:", error);
    emitUpdateStatus(windows, "not-available");
  }
}

export async function openStoreUrl(targetUrl?: string, fallbackUrl?: string): Promise<void> {
  const urlToOpen = targetUrl || fallbackUrl;
  if (!urlToOpen) {
    return;
  }

  try {
    await shell.openExternal(urlToOpen);
  } catch (error) {
    console.warn(`[Updater] Failed to open primary store URL (${urlToOpen}):`, error);
    if (fallbackUrl && fallbackUrl !== urlToOpen) {
      try {
        await shell.openExternal(fallbackUrl);
      } catch (fallbackError) {
        console.error(
          `[Updater] Failed to open fallback store URL (${fallbackUrl}):`,
          fallbackError
        );
      }
    }
  }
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
    return;
  }

  if (process.platform === "linux") {
    const pkgType = getLinuxPackageType();
    if (pkgType === "appimage") {
      initElectronUpdater(app, windows);
    }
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

  if (process.platform === "linux" && app.isPackaged) {
    const pkgType = getLinuxPackageType();
    if (pkgType === "appimage") {
      void autoUpdater.checkForUpdates();
    } else {
      void checkLinuxStoreUpdates(app, windows);
    }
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
    return;
  }

  if (process.platform === "linux") {
    const pkgType = getLinuxPackageType();
    if (pkgType === "appimage") {
      void autoUpdater.downloadUpdate();
    }
  }
}

export function installUpdate(): void {
  if (process.platform === "win32") {
    autoUpdater.quitAndInstall();
    return;
  }

  if (process.platform === "linux") {
    const pkgType = getLinuxPackageType();
    if (pkgType === "appimage") {
      autoUpdater.quitAndInstall();
    }
  }
}
