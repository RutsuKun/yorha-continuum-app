import path from "node:path";

import { app, BrowserWindow, shell } from "electron";

import { PRODUCTION_APP_HOST } from "../../types/appUrls";
import type { DiscordUser } from "../discordIpc";
import { emitToAll, type WindowRegistry } from "../events";
import { getIconPath } from "../utils";
import { getRendererDocumentUrl, getRendererUrl } from "./rendererUrl";

type AuthWindowFlow = "sign-in" | "sign-out" | "re-auth";

const MACOS_TRAFFIC_LIGHT_POSITION = { x: 16, y: 24 };

export interface WindowManagerOptions {
  onMainWindowShow: () => void;
  getCurrentDiscordUser: () => DiscordUser | null | undefined;
  onWindowCreated?: (label: string, win: BrowserWindow) => void;
}

export class WindowManager {
  readonly windows: WindowRegistry = new Map();

  constructor(private readonly options: WindowManagerOptions) {}

  createSplashWindow(options: { force?: boolean } = {}): BrowserWindow | null {
    if (!app.isPackaged && !options.force) {
      return null;
    }

    const win = new BrowserWindow({
      width: 400,
      height: 300,
      resizable: false,
      closable: true,
      minimizable: false,
      show: false,
      title: "YoRHa: Continuum",
      titleBarStyle: "hidden",
      titleBarOverlay: process.platform === "darwin",
      icon: getIconPath(),
      webPreferences: this.createWebPreferences("splash"),
    });

    this.windows.set("splash", win);
    this.options.onWindowCreated?.("splash", win);

    win.once("ready-to-show", () => win.show());
    win.on("closed", () => {
      const main = this.windows.get("main");

      if (!main || !main.isVisible()) {
        app.quit();
      }

      this.windows.delete("splash");
    });
    win.loadURL(getRendererDocumentUrl("splash.html"));

    return win;
  }

  createMainWindow(): BrowserWindow {
    const existing = this.windows.get("main");

    if (existing && !existing.isDestroyed()) {
      return existing;
    }

    const win = new BrowserWindow({
      width: 1050,
      height: 550,
      resizable: false,
      show: false,
      title: "YoRHa: Continuum",
      titleBarStyle: "hidden",
      titleBarOverlay: process.platform === "darwin",
      trafficLightPosition:
        process.platform === "darwin" ? MACOS_TRAFFIC_LIGHT_POSITION : undefined,
      icon: getIconPath(),
      webPreferences: this.createWebPreferences("main"),
    });

    this.windows.set("main", win);
    this.options.onWindowCreated?.("main", win);
    this.registerRendererCallbackNavigationHandler(win);
    this.registerExternalNavigationHandlers(win);

    win.webContents.on("did-finish-load", () => {
      const currentDiscordUser = this.options.getCurrentDiscordUser();

      if (currentDiscordUser !== undefined) {
        win.webContents.send("discord-user", currentDiscordUser);
      }
    });

    win.once("ready-to-show", () => {
      if (!app.isPackaged) {
        win.show();
      }
    });
    win.on("show", () => this.options.onMainWindowShow());
    win.on("closed", () => this.windows.delete("main"));
    win.loadURL(getRendererUrl());

    return win;
  }

  createAuthWindow(flow: AuthWindowFlow = "sign-in"): BrowserWindow {
    const existing = this.windows.get("auth");
    const authWindowUrl = this.getAuthWindowUrl(flow);

    if (existing && !existing.isDestroyed()) {
      if (flow === "sign-out" || flow === "re-auth") {
        void existing.loadURL(authWindowUrl);
      }

      existing.focus();
      return existing;
    }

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
      parent: this.windows.get("main"),
      icon: getIconPath(),
      webPreferences: this.createWebPreferences("auth"),
    });

    win.setMenuBarVisibility(false);
    this.windows.set("auth", win);
    this.options.onWindowCreated?.("auth", win);
    this.registerRendererCallbackNavigationHandler(win, {
      onRendererCallbackUrl: (target) => {
        if (!this.isRendererRootUrl(target)) {
          return false;
        }

        emitToAll(this.windows, "signed-out");
        this.reloadMainWindow();

        if (!win.isDestroyed()) {
          win.close();
        }

        return true;
      },
    });

    win.once("ready-to-show", () => win.show());
    win.on("closed", () => this.windows.delete("auth"));
    win.loadURL(authWindowUrl);

    return win;
  }

  createWindow(label: string, route?: string): BrowserWindow {
    const win = new BrowserWindow({
      width: 900,
      height: 650,
      resizable: false,
      show: true,
      title: "YoRHa: Continuum",
      autoHideMenuBar: true,
      icon: getIconPath(),
      webPreferences: this.createWebPreferences(label),
    });

    this.windows.set(label, win);
    this.options.onWindowCreated?.(label, win);
    win.on("closed", () => this.windows.delete(label));
    win.loadURL(getRendererUrl(route));

    return win;
  }

  /**
   * Opens the splash window (which handles the update flow) and closes the main window.
   * The splash is created before the main window is closed so the app does not quit
   * through "window-all-closed".
   */
  openSplashForUpdate(): void {
    const splash = this.windows.get("splash");

    if (splash && !splash.isDestroyed()) {
      this.restoreAndFocusWindow(splash);
    } else {
      this.createSplashWindow({ force: true });
    }

    const main = this.windows.get("main");

    if (main && !main.isDestroyed()) {
      main.close();
    }
  }

  /**
   * Shows the main window, recreating it if it was closed (e.g. after the update splash).
   * Resolves once the window is visible.
   */
  async showMainWindow(): Promise<void> {
    const existing = this.windows.get("main");

    if (existing && !existing.isDestroyed()) {
      this.restoreAndFocusWindow(existing);
      return;
    }

    const win = this.createMainWindow();

    await new Promise<void>((resolve) => {
      win.once("ready-to-show", () => {
        this.restoreAndFocusWindow(win);
        resolve();
      });
    });
  }

  getMainWindow(): BrowserWindow {
    const main = this.windows.get("main");

    if (main && !main.isDestroyed()) {
      return main;
    }

    return this.createMainWindow();
  }

  getWindowLabels(): string[] {
    return Array.from(this.windows.keys());
  }

  hasWindow(label: string): boolean {
    const win = this.windows.get(label);
    return Boolean(win && !win.isDestroyed());
  }

  restoreExistingInstance(): void {
    const main = this.windows.get("main");

    if (main && !main.isDestroyed() && (main.isVisible() || main.isMinimized())) {
      this.restoreAndFocusWindow(main);
      return;
    }

    const splash = this.windows.get("splash");

    if (splash && !splash.isDestroyed()) {
      this.restoreAndFocusWindow(splash);
      return;
    }

    if (main && !main.isDestroyed()) {
      this.restoreAndFocusWindow(main);
      return;
    }

    const availableWindow = BrowserWindow.getAllWindows().find((win) => !win.isDestroyed());

    if (availableWindow) {
      this.restoreAndFocusWindow(availableWindow);
      return;
    }

    if (app.isReady()) {
      this.restoreAndFocusWindow(this.createMainWindow());
    }
  }

  minimize(label: string): void {
    this.windows.get(label)?.minimize();
  }

  close(label: string): void {
    this.windows.get(label)?.close();
  }

  focus(label: string): void {
    this.windows.get(label)?.focus();
  }

  show(label: string): void {
    this.windows.get(label)?.show();
  }

  hide(label: string): void {
    this.windows.get(label)?.hide();
  }

  isVisible(label: string): boolean {
    return this.windows.get(label)?.isVisible() ?? false;
  }

  setTitle(label: string, title: string): void {
    this.windows.get(label)?.setTitle(title);
  }

  setResizable(label: string, value: boolean): void {
    this.windows.get(label)?.setResizable(value);
  }

  setSize(label: string, width: number, height: number): void {
    this.windows.get(label)?.setSize(width, height);
  }

  center(label: string): void {
    this.windows.get(label)?.center();
  }

  private restoreAndFocusWindow(win: BrowserWindow): void {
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

  private createWebPreferences(windowLabel: string): Electron.WebPreferences {
    return {
      preload: path.join(__dirname, "../preload/index.js"),
      contextIsolation: true,
      nodeIntegration: false,
      additionalArguments: [`--window-label=${windowLabel}`],
    };
  }

  private registerExternalNavigationHandlers(win: BrowserWindow): void {
    const isYoutubeUrl = (url: string) => url.includes("youtube.com") || url.includes("youtu.be");

    win.webContents.on("will-navigate", (event, url) => {
      if (isYoutubeUrl(url)) {
        event.preventDefault();
        void shell.openExternal(url);
      }
    });

    win.webContents.setWindowOpenHandler(({ url }) => {
      if (isYoutubeUrl(url)) {
        void shell.openExternal(url);
        return { action: "deny" };
      }

      return { action: "allow" };
    });
  }

  private getAuthWindowUrl(flow: AuthWindowFlow): string {
    const url = new URL(getRendererDocumentUrl("auth.html"));

    if (flow === "sign-out") {
      url.searchParams.set("flow", "sign-out");
    } else if (flow === "re-auth") {
      url.searchParams.set("flow", "re-auth");
    }

    return url.toString();
  }

  private isRendererUrl(target: string): boolean {
    try {
      const url = new URL(target);
      const rendererOrigin = new URL(getRendererUrl()).origin;

      return (
        url.origin === rendererOrigin ||
        (url.protocol === "http:" && url.hostname === PRODUCTION_APP_HOST)
      );
    } catch {
      return false;
    }
  }

  private isRendererRootUrl(target: string): boolean {
    try {
      const url = new URL(target);

      return this.isRendererUrl(target) && (url.pathname === "" || url.pathname === "/");
    } catch {
      return false;
    }
  }

  private registerRendererCallbackNavigationHandler(
    win: BrowserWindow,
    options: {
      onRendererCallbackUrl?: (target: string) => boolean;
    } = {}
  ): void {
    const reloadedCallbackUrls = new Set<string>();

    const isRendererCallbackUrl = (target: string): boolean => {
      return this.isRendererUrl(target);
    };

    const reloadCallbackUrl = (target: string): void => {
      if (win.isDestroyed() || reloadedCallbackUrls.has(target)) {
        return;
      }

      reloadedCallbackUrls.add(target);
      setImmediate(() => {
        if (!win.isDestroyed()) {
          void win.loadURL(target);
        }
      });
    };

    win.webContents.on("will-redirect", (event, target) => {
      if (!isRendererCallbackUrl(target)) {
        return;
      }

      event.preventDefault();
      if (options.onRendererCallbackUrl?.(target)) {
        return;
      }

      reloadCallbackUrl(target);
    });

    win.webContents.on("will-navigate", (event, target) => {
      if (!isRendererCallbackUrl(target)) {
        return;
      }

      event.preventDefault();
      if (options.onRendererCallbackUrl?.(target)) {
        return;
      }

      reloadCallbackUrl(target);
    });

    win.webContents.on(
      "did-fail-load",
      (_event, _errorCode, _errorDescription, target, isMainFrame) => {
        if (!isMainFrame || !isRendererCallbackUrl(target)) {
          return;
        }

        if (options.onRendererCallbackUrl?.(target)) {
          return;
        }

        reloadCallbackUrl(target);
      }
    );
  }

  private reloadMainWindow(): void {
    const main = this.windows.get("main");

    if (!main || main.isDestroyed()) {
      return;
    }

    main.webContents.reload();
  }
}
