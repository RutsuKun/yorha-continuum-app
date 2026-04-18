import { app, BrowserWindow, dialog, ipcMain, shell } from "electron";
import path from "node:path";
import os from "node:os";
import fs from "node:fs/promises";
import { existsSync } from "node:fs";
import { execFile, spawn } from "node:child_process";
import { promisify } from "node:util";

const execFileAsync = promisify(execFile);
const windows = new Map<string, BrowserWindow>();


function getRendererUrl(windowLabel: string, route?: string): string {
  const baseUrl = process.env.NODE_ENV === "development" ? "http://localhost:5173" : `file://${path.join(__dirname, "../renderer/index.html")}`;
  const url = new URL(baseUrl);
  url.searchParams.set("windowLabel", windowLabel);
  if (route) {
    url.searchParams.set("route", route);
  }
  return url.toString();
}

function createSplashWindow(): BrowserWindow {
  const baseUrl = process.env.NODE_ENV === "development" ? "http://localhost:5173/splash.html" : `file://${path.join(__dirname, "../renderer/splash.html")}`;

  const url = new URL(baseUrl);
  url.searchParams.set("windowLabel", "splash");

  const win = new BrowserWindow({
    width: 400,
    height: 300,
    resizable: false,
    closable: true,
    minimizable: false,
    show: false,
    title: "NieR Automata: Online",
    titleBarStyle: "hidden",
    titleBarOverlay: true,
    icon: path.join(process.cwd(), "src-tauri", "icons", "icon.ico"),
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
    if (!main.isVisible()) {
      app.quit();
    }
    windows.delete("splash");
  });
  win.loadURL(url.toString());
  return win;
}

function createMainWindow(): BrowserWindow {
  const win = new BrowserWindow({
    width: 1050,
    height: 550,
    resizable: false,
    show: false,
    title: "NieR Automata: Online",
    titleBarStyle: "hidden",
    titleBarOverlay: true,
    icon: path.join(process.cwd(), "src-tauri", "icons", "icon.ico"),
    webPreferences: {
      preload: path.join(__dirname, "../preload/index.js"),
      contextIsolation: true,
      nodeIntegration: false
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

  win.on("closed", () => windows.delete("main"));
  win.loadURL(getRendererUrl("main", null));
  return win;
}

function createAuthWindow() {
  if (windows.has("auth")) {
    return windows.get("auth").focus();
  }
  const baseUrl = process.env.NODE_ENV === "development" ? "http://localhost:5173/auth.html" : `file://${path.join(__dirname, "../renderer/auth.html")}`;

  const url = new URL(baseUrl);
  url.searchParams.set("windowLabel", "auth");

  const win = new BrowserWindow({
    width: 900,
    height: 600,
    resizable: false,
    closable: true,
    minimizable: false,
    show: false,
    title: "Auth - NieR Automata: Online",
    titleBarStyle: "default",
    modal: false,
    parent: windows.get("main"),
    icon: path.join(process.cwd(), "src-tauri", "icons", "icon.ico"),
    webPreferences: {
      preload: path.join(__dirname, "../preload/index.js"),
      contextIsolation: true,
      nodeIntegration: false,
    }
  });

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
    title: "NieR Automata: Online",
    autoHideMenuBar: true,
    icon: path.join(process.cwd(), "src-tauri", "icons", "icon.ico"),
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

function emitToAll(channel: string, payload?: unknown): void {
  for (const win of windows.values()) {
    if (!win.isDestroyed()) {
      win.webContents.send(`event:${channel}`, payload);
    }
  }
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

async function isGameOpened(): Promise<boolean> {
  if (process.platform !== "win32") {
    return false;
  }

  try {
    const { stdout } = await execFileAsync("tasklist", ["/FI", "IMAGENAME eq NieRAutomata.exe"]);
    const opened = stdout.toLowerCase().includes("nierautomata.exe");
    emitToAll("game-status", opened ? "opened" : "closed");
    return opened;
  } catch {
    return false;
  }
}

function runGame(gameExePath: string): void {
  if (!gameExePath) {
    return;
  }
  spawn(gameExePath, [], { detached: true, stdio: "ignore" }).unref();
}

function registerIpc(): void {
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
        runGame(String(payload.gameExePath ?? ""));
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

app.whenReady().then(() => {
  registerIpc();
  createSplashWindow();
  createMainWindow();

  app.on("activate", () => {
    if (BrowserWindow.getAllWindows().length === 0) {
      createMainWindow();
    }
  });
});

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