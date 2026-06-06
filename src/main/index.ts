import { app, protocol, BrowserWindow, dialog, ipcMain, shell, net } from "electron";
import { autoUpdater } from "electron-updater";
import path from "node:path";
import os from "node:os";
import fs from "node:fs/promises";
import { existsSync } from "node:fs";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { runGame } from "./runGame";
import { getIconPath } from "./utils";
import { DiscordUser, startDiscordIpcListener } from "./discordIpc";

protocol.registerSchemesAsPrivileged([
  { scheme: 'app', privileges: { standard: true, secure: true, supportFetchAPI: true } }
]);

let checkGameRunningTimeoutRef: NodeJS.Timeout = null;
let isGameRunning = false;
let lastGameStatus: "opened" | "closed" = null;
let startTime: number | null = null;
let stopDiscordIpcListener: (() => void) | null = null;
let discordUserBroadcastIntervalRef: NodeJS.Timeout = null;
let currentDiscordUser: DiscordUser | null | undefined;

const execFileAsync = promisify(execFile);
const windows = new Map<string, BrowserWindow>();

function restoreAndFocusWindow(win: BrowserWindow): void {
  if (win.isDestroyed()) {
    return;
  }

  if (win.isMinimized()) {
    win.restore();
  }

  if (!win.isVisible()) {
    win.show();
  }

  win.moveTop();
  win.focus();
}

function restoreExistingInstance(): void {
  const main = windows.get("main");
  if (main && !main.isDestroyed() && (main.isVisible() || main.isMinimized())) {
    restoreAndFocusWindow(main);
    return;
  }

  const splash = windows.get("splash");
  if (splash && !splash.isDestroyed()) {
    restoreAndFocusWindow(splash);
    return;
  }

  if (main && !main.isDestroyed()) {
    restoreAndFocusWindow(main);
    return;
  }

  const availableWindow = BrowserWindow.getAllWindows().find((win) => !win.isDestroyed());
  if (availableWindow) {
    restoreAndFocusWindow(availableWindow);
    return;
  }

  if (app.isReady()) {
    restoreAndFocusWindow(createMainWindow());
  }
}

function getRendererUrl(windowLabel: string, route?: string): string {
  const baseUrl = process.env.NODE_ENV === "development" ? "http://localhost:5173" : `app://renderer/index.html`;
  const url = new URL(baseUrl);
  url.searchParams.set("windowLabel", windowLabel);
  if (route) {
    url.searchParams.set("route", route);
  }
  return url.toString();
}

function createSplashWindow(): BrowserWindow {
  const baseUrl = `app://renderer/splash.html`;

  const url = new URL(baseUrl);
  url.searchParams.set("windowLabel", "splash");

  const win = new BrowserWindow({
    width: 400,
    height: 300,
    resizable: false,
    closable: true,
    minimizable: false,
    show: false,
    title: "YoRHa: Continuum",
    titleBarStyle: "hidden",
    titleBarOverlay: process.platform === "darwin" ? true : false,
    icon: getIconPath(),
    webPreferences: {
      preload: path.join(__dirname, "../preload/index.js"),
      contextIsolation: true,
      nodeIntegration: false,
    }
  });

  windows.set("splash", win);
  win.once('ready-to-show', () => {
    win.show()
  })
  win.on("closed", () => {
    const main = windows.get("main");
    if (!main || !main.isVisible()) {
      app.quit();
    }
    windows.delete("splash");
  });
  win.loadURL(url.toString());
  return win;
}

function createMainWindow(): BrowserWindow {
  if (windows.has("main")) {
    return windows.get("main");
  }

  const win = new BrowserWindow({
    width: 1050,
    height: 550,
    resizable: false,
    show: false,
    title: "YoRHa: Continuum",
    titleBarStyle: "hidden",
    titleBarOverlay: process.platform === "darwin" ? true : false,
    icon: getIconPath(),
    webPreferences: {
      preload: path.join(__dirname, "../preload/index.js"),
      contextIsolation: true,
      nodeIntegration: false,
      devTools: true
    }
  });

  const blockYoutube = (url: string) => {
    return url.includes("youtube.com") || url.includes("youtu.be");
  };

  windows.set("main", win);

  win.webContents.on("will-navigate", (event, url) => {
    if (blockYoutube(url)) {
      event.preventDefault();
      shell.openExternal(url);
    }
  });

  win.webContents.setWindowOpenHandler(({ url }) => {
    if (blockYoutube(url)) {
      shell.openExternal(url);
      return { action: "deny" };
    }

    return { action: "allow" };
  });

  win.webContents.on("did-finish-load", () => {
    if (currentDiscordUser !== undefined) {
      win.webContents.send("discord-user", currentDiscordUser);
    }
  });

  win.on("show", () => {
    startCheckIfGameIsOpened();
  });
  win.on("closed", () => windows.delete("main"));
  win.loadURL(getRendererUrl("main", null));
  return win;
}

function createAuthWindow() {
  if (windows.has("auth")) {
    return windows.get("auth").focus();
  }
  const baseUrl = process.env.NODE_ENV === "development" ? "http://localhost:5173/auth.html" : `app://renderer/auth.html`;

  const url = new URL(baseUrl);
  url.searchParams.set("windowLabel", "auth");

  const win = new BrowserWindow({
    width: 900,
    height: 600,
    resizable: false,
    closable: true,
    minimizable: false,
    show: false,
    title: "Auth - YoRHa: Continuum",
    titleBarStyle: "default",
    modal: false,
    parent: windows.get("main"),
    icon: getIconPath(),
    webPreferences: {
      preload: path.join(__dirname, "../preload/index.js"),
      contextIsolation: true,
      nodeIntegration: false,
    }
  });
  win.setMenuBarVisibility(false);

  windows.set("auth", win);
  win.once('ready-to-show', () => {
    win.show()
  });
  win.on("closed", () => {
    windows.delete("auth");
  });
  win.loadURL(url.toString());
  return win;
}

function createWindow(label: string, route?: string): BrowserWindow {
  const win = new BrowserWindow({
    width: 900,
    height: 650,
    resizable: false,
    show: true,
    title: "YoRHa: Continuum",
    autoHideMenuBar: true,
    icon: getIconPath(),
    webPreferences: {
      preload: path.join(__dirname, "../preload/index.js"),
      contextIsolation: true,
      nodeIntegration: false
    }
  });

  windows.set(label, win);
  win.on("closed", () => windows.delete(label));
  win.loadURL(getRendererUrl(label, route));
  return win;
}

function getMainWindow(): BrowserWindow {
  return windows.get("main") ?? createMainWindow();
}

// Object.defineProperty(app, 'isPackaged', {
//   get() {
//     return true;
//   },
// });

function initAutoUpdater() {
  if (app.isPackaged) {
    autoUpdater.setFeedURL({
      provider: "generic",
      url: "https://gitlab.yasupa.de/nams/releases/-/raw/v4/launcher-updates/"
    });
    autoUpdater.autoDownload = false;
    autoUpdater.fullChangelog = false;
  }

  autoUpdater.on("checking-for-update", () => {
    emitToAll("updater:update-status", "checking");
  });

  autoUpdater.on("update-available", (info) => {
    emitToAll("updater:update-status", "available", {
      version: info.version,
      notes: info.releaseNotes
    });
  });

  autoUpdater.on("update-not-available", () => {
    emitToAll("updater:update-status", "not-available");
  });

  autoUpdater.on("download-progress", (progress: any) => {
    emitToAll("updater:update-progress", progress);
  });

  autoUpdater.on("update-downloaded", () => {
    emitToAll("updater:update-status", "downloaded");
  });

  autoUpdater.on("error", (err) => {
    emitToAll("updater:update-status", "error", err.message);
  });
}

function emitToAll(channel: string, ...args: any[]): void {
  for (const win of windows.values()) {
    if (!win.isDestroyed()) {
      win.webContents.send(`${channel}`, ...args);
    }
  }
}

function emitDiscordUser(user: DiscordUser | null): void {
  currentDiscordUser = user;
  emitToAll("discord-user", user);
}

function startDiscordIpc(): void {
  if (stopDiscordIpcListener) {
    return;
  }

  stopDiscordIpcListener = startDiscordIpcListener(emitDiscordUser);

  if (discordUserBroadcastIntervalRef) {
    clearInterval(discordUserBroadcastIntervalRef);
  }

  discordUserBroadcastIntervalRef = setInterval(() => {
    if (currentDiscordUser !== undefined) {
      emitToAll("discord-user", currentDiscordUser);
    }
  }, 5000);
}

async function detectSteamGamePath(): Promise<string> {
  if (process.platform !== "win32") {
    return "null";
  }

  const candidates = [
    "C:\\Program Files (x86)\\Steam\\steamapps\\common\\NieRAutomata\\NieRAutomata.exe",
    "C:\\Program Files\\Steam\\steamapps\\common\\NieRAutomata\\NieRAutomata.exe"
  ];

  for (const candidate of candidates) {
    if (existsSync(candidate)) {
      return candidate;
    }
  }

  return "null";
}

export function startCheckIfGameIsOpened(): void {
  console.log("startCheckIfGameIsOpened()");

  if (checkGameRunningTimeoutRef) {
    clearInterval(checkGameRunningTimeoutRef);
  }

  checkGameRunningTimeoutRef = setInterval(async () => {
    const running = await isGameOpened();
    const status = running ? "opened" : "closed";

    if (running) {
      console.log("GAME IS OPENED");

      if (startTime === null) {
        startTime = Math.floor(Date.now() / 1000);
      }
    } else {
      isGameRunning = false;

      if (startTime) {
        startTime = null;
      }
    }

    if (lastGameStatus !== status) {
      isGameRunning = running;
      emitToAll("game-status", status);
    }
  }, 5000);
}

async function isGameOpened(): Promise<boolean> {
  if (process.platform !== "win32") {
    return false;
  }

  try {
    const { stdout } = await execFileAsync("tasklist", ["/FI", "IMAGENAME eq nams.exe"]);
    const opened = stdout.toLowerCase().includes("nams.exe");
    return opened;
  } catch {
    return false;
  }
}

function registerIpc(): void {
  ipcMain.on('updater:check-update', () => {
    if (app.isPackaged) {
      autoUpdater.checkForUpdates();
    } else {
      emitToAll("updater:update-status", "not-available");
    }
  });
  ipcMain.on('updater:start-update-download', () => {
    autoUpdater.downloadUpdate();
  });
  ipcMain.on('updater:install-update', () => {
    autoUpdater.quitAndInstall();
  });
  ipcMain.handle("window:open-auth", () => {
    createAuthWindow();
  });
  ipcMain.handle("app:getVersion", () => app.getVersion());
  ipcMain.handle("os:type", () => {
    if (process.platform === "win32") return "windows";
    if (process.platform === "darwin") return "macos";
    return "linux";
  });
  ipcMain.handle("path:homeDir", () => os.homedir());
  ipcMain.handle("path:resolve", (_event, ...segments: string[]) => path.resolve(...segments));
  ipcMain.handle("dialog:open", async (_event, options) => {
    const result = await dialog.showOpenDialog(getMainWindow(), (options ?? {}) as Electron.OpenDialogOptions);
    if (options?.multiple) {
      return result.filePaths;
    }
    return result.filePaths[0] ?? null;
  });
  ipcMain.handle("shell:open", (_event, target: string) => shell.openExternal(target));
  ipcMain.handle("process:relaunch", () => app.relaunch());
  ipcMain.handle("process:exit", () => app.quit());
  ipcMain.handle("window:minimize", (_e, label: string) => windows.get(label)?.minimize());
  ipcMain.handle("window:close", (_e, label: string) => windows.get(label)?.close());
  ipcMain.handle("window:focus", (_e, label: string) => windows.get(label)?.focus());
  ipcMain.handle("window:show", (_e, label: string) => windows.get(label)?.show());
  ipcMain.handle("window:hide", (_e, label: string) => windows.get(label)?.hide());
  ipcMain.handle("window:setTitle", (_e, label: string, title: string) => windows.get(label)?.setTitle(title));
  ipcMain.handle("window:setResizable", (_e, label: string, value: boolean) => windows.get(label)?.setResizable(value));
  ipcMain.handle("window:setSize", (_e, label: string, width: number, height: number) => windows.get(label)?.setSize(width, height));
  ipcMain.handle("window:center", (_e, label: string) => windows.get(label)?.center());
  ipcMain.handle("window:getAll", () => Array.from(windows.keys()));
  ipcMain.handle("window:create", (_e, label: string, options: { url?: string }) => {
    if (windows.has(label)) {
      return label;
    }
    createWindow(label, options?.url);
    return label;
  });

  ipcMain.handle("event:emit", (_e, channel: string, payload?: unknown) => {
    emitToAll(channel, payload);
  });

  ipcMain.handle("fs:exists", async (_e, target: string) => existsSync(target));
  ipcMain.handle("fs:rename", async (_e, oldPath: string, newPath: string) => fs.rename(oldPath, newPath));
  ipcMain.handle("fs:mkdir", async (_e, target: string) => fs.mkdir(target, { recursive: true }));
  ipcMain.handle("fs:readTextFile", async (_e, target: string) => fs.readFile(target, "utf8"));
  ipcMain.handle("fs:writeTextFile", async (_e, target: string, data: string) => fs.writeFile(target, data, "utf8"));
  ipcMain.handle("fs:writeFile", async (_e, target: string, data: number[]) => fs.writeFile(target, Buffer.from(data)));
  ipcMain.handle("fs:remove", async (_e, target: string) => fs.rm(target, { recursive: true, force: true }));

  ipcMain.handle("invoke", async (_event, command: string, payload: Record<string, unknown>) => {
    switch (command) {
      case "detect_steam_game_path":
        return detectSteamGamePath();
      case "run_game":
        runGame(String(payload.launcherExePath ?? ""), String(payload.gameExePath ?? ""));
        return null;
      case "open_devtools":
        getMainWindow().webContents.openDevTools({ mode: "detach" });
        return null;
      case "open_folder":
        if (payload.path) {
          await shell.openPath(String(payload.path));
        }
        return null;
      case "is_game_opened":
        return isGameOpened();
      case "ipc_send_command":
        return null;
      default:
        return null;
    }
  });
}

const gotTheLock = app.requestSingleInstanceLock();

if (!gotTheLock) {
  app.quit();
} else {
  app.on("second-instance", () => {
    restoreExistingInstance();
  });

  app.whenReady().then(() => {

    protocol.handle('app', (request) => {
      const url = request.url.replace('app://', '');
      const filePath = path.join(__dirname, "..", url)
      return net.fetch('file://' + filePath);
    });

    registerIpc();
    createSplashWindow();
    createMainWindow();
    initAutoUpdater();
    startDiscordIpc();

    app.on("activate", () => {
      if (BrowserWindow.getAllWindows().length === 0) {
        createMainWindow();
      }
    });
  });
}

app.on("window-all-closed", () => {
  // if (process.platform !== "darwin") {
  app.quit();
  // }
});

if (process.env.NODE_ENV === "development") {
  process.on("exit", () => {
    app.quit();
  });
}

process.on("SIGINT", () => {
  console.log("SIGINT received, quitting...");
  app.quit();
  process.exit(0);
});

process.on("SIGTERM", () => {
  app.quit();
  process.exit(0);
});
