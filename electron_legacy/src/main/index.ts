import { app, BrowserWindow } from "electron";
import path from "path";

import { configureApplicationMenu } from "./applicationMenu";
import { parseLaunchModArgument } from "./desktopShortcut";
import { DiscordPresenceService } from "./discordPresence";
import { emitToAll } from "./events";
import { GameStatusMonitor } from "./game/statusMonitor";
import { registerIpc } from "./ipc/registerIpc";
import { initializeLogging } from "./logging";
import { registerAppProtocolHandler, registerAppProtocolScheme } from "./protocol";
import { initAutoUpdater } from "./updater";
import { runtimeReleaseProfile } from "./utils";
import { WindowManager } from "./windows/windowManager";

app.setName(runtimeReleaseProfile.productName);
app.setPath(
  "sessionData",
  path.join(app.getPath("appData"), runtimeReleaseProfile.electronAppDataDirectory)
);
app.setPath(
  "userData",
  path.join(app.getPath("appData"), runtimeReleaseProfile.electronAppDataDirectory, "UserData")
);

registerAppProtocolScheme();

let windowManager: WindowManager;
let gameStatusMonitor: GameStatusMonitor;
let discordPresenceService: DiscordPresenceService;
let pendingShortcutLaunchMod = parseLaunchModArgument(process.argv);

function consumeShortcutLaunchMod(): string | null {
  const modId = pendingShortcutLaunchMod;

  pendingShortcutLaunchMod = null;

  return modId;
}

function queueShortcutLaunchMod(argv: string[]): void {
  const modId = parseLaunchModArgument(argv);

  if (!modId) {
    return;
  }

  pendingShortcutLaunchMod = modId;

  if (windowManager) {
    windowManager.restoreExistingInstance();
    emitToAll(windowManager.windows, "launch-mod-requested");
  }
}

function bootstrap(): void {
  const logging = initializeLogging();

  console.info("[APP] Backend log:", logging.backendLogPath);
  console.info("[APP] Frontend log:", logging.frontendLogPath);
  console.info("[APP] aaaaaaaaaa:", app.getPath("userData"));

  if (!app.isPackaged && process.platform === "darwin") {
    app.dock?.setIcon(
      path.join(__dirname, "../../build", runtimeReleaseProfile.iconDirectory, "png/128x128.png")
    );
  }

  gameStatusMonitor = new GameStatusMonitor({
    onStatusChange: (status) => {
      emitToAll(windowManager.windows, "game-status", status);
      discordPresenceService?.setGameActivity(
        status === "opened",
        gameStatusMonitor.getStartTime()
      );
    },
  });

  discordPresenceService = new DiscordPresenceService({
    onUser: (user) => {
      emitToAll(windowManager.windows, "discord-user", user);
    },
  });

  windowManager = new WindowManager({
    onMainWindowShow: () => gameStatusMonitor.start(),
    getCurrentDiscordUser: () => discordPresenceService.getCurrentUser(),
    onWindowCreated: (label, win) => logging.attachRendererLogger(win, label),
  });
  configureApplicationMenu(windowManager.windows);

  registerAppProtocolHandler();
  registerIpc({
    windowManager,
    gameStatusMonitor,
    consumeShortcutLaunchMod,
  });
  windowManager.createSplashWindow();
  windowManager.createMainWindow();
  initAutoUpdater(app, windowManager.windows);
  discordPresenceService.start();

  app.once("before-quit", () => {
    discordPresenceService.stop();
  });

  app.on("activate", () => {
    if (BrowserWindow.getAllWindows().length === 0) {
      windowManager.createMainWindow();
    }
  });
}

const gotTheLock = app.requestSingleInstanceLock();

if (!gotTheLock) {
  app.quit();
} else {
  app.on("second-instance", (_event, commandLine) => {
    queueShortcutLaunchMod(commandLine);

    if (!parseLaunchModArgument(commandLine)) {
      windowManager?.restoreExistingInstance();
    }
  });

  app.whenReady().then(bootstrap);
}

app.on("window-all-closed", () => {
  app.quit();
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
