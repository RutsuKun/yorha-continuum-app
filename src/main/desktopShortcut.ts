import { app, shell } from "electron";
import { existsSync } from "node:fs";
import { chmod, copyFile, mkdir, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { getWineAppDataPathForLaunch, syncAppDataToWinePrefix } from "./game/runtime/appData";
import { createWindowsLaunchCommand, createWineLaunchCommand } from "./game/runtime/commands";
import { CURRENT_APP_FOLDER } from "./game/runtime/constants";
import type { RuntimeCommand } from "./game/runtime/types";

interface DesktopShortcutOptions {
  launcherFile: string;
  modFile: string;
  gameExePath: string;
  shortcutName: string;
  winePath?: string | null;
}

interface SyncAppDataScriptOptions {
  source: string;
  target: string;
}

const MAC_APP_EXECUTABLE_NAME = "launch";
const MAC_APP_ICON_NAME = "AppIcon.icns";
const MAC_SHORTCUT_ENV_KEYS = [
  "PATH",
  "WINEDEBUG",
  "WINEPREFIX",
  "STEAM_COMPAT_CLIENT_INSTALL_PATH",
  "STEAM_COMPAT_DATA_PATH",
  "SteamAppId",
  "SteamGameId",
  "CX_BOTTLE"
];
const DEFAULT_MAC_PATH = "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin";

export async function createDesktopShortcut(options: DesktopShortcutOptions): Promise<string> {
  const launcherFile = options.launcherFile;
  const modFile = options.modFile;
  const gameExePath = options.gameExePath;
  const shortcutName = sanitizeShortcutName(options.shortcutName || path.parse(modFile).name);

  if (!launcherFile || !modFile || !gameExePath) {
    throw new Error("Missing shortcut data");
  }

  const appDataPath = getCurrentAppDataPath();
  const launcherPath = path.join(appDataPath, path.basename(launcherFile));

  if (process.platform === "win32") {
    return createWindowsDesktopShortcut({
      launcherPath,
      modFile,
      gameExePath,
      shortcutName,
      appDataPath
    });
  }

  if (process.platform === "darwin") {
    return createMacDesktopShortcut({
      launcherPath,
      modFile,
      gameExePath,
      shortcutName,
      appDataPath,
      winePath: options.winePath
    });
  }

  throw new Error("Desktop shortcuts are not supported on this platform");
}

export async function deleteDesktopShortcut(options: Pick<DesktopShortcutOptions, "modFile" | "shortcutName">): Promise<string> {
  const shortcutName = sanitizeShortcutName(options.shortcutName || path.parse(options.modFile).name);
  const shortcutPath = getDesktopShortcutPath(shortcutName);

  await rm(shortcutPath, { recursive: process.platform === "darwin", force: true });

  return shortcutPath;
}

function createWindowsDesktopShortcut({
  launcherPath,
  modFile,
  gameExePath,
  shortcutName,
  appDataPath
}: {
  launcherPath: string;
  modFile: string;
  gameExePath: string;
  shortcutName: string;
  appDataPath: string;
}): string {
  const shortcutPath = getDesktopShortcutPath(shortcutName);
  const operation: "create" | "replace" = existsSync(shortcutPath) ? "replace" : "create";
  const launchCommand = createWindowsLaunchCommand(
    launcherPath,
    path.dirname(gameExePath),
    appDataPath,
    ["--only", path.basename(modFile)]
  );

  const created = shell.writeShortcutLink(shortcutPath, operation, {
    target: launchCommand.command,
    args: formatWindowsShortcutArgs(launchCommand.args),
    cwd: launchCommand.cwd,
    icon: launchCommand.command
  });

  if (!created) {
    throw new Error("Failed to create desktop shortcut");
  }

  return shortcutPath;
}

async function createMacDesktopShortcut({
  launcherPath,
  modFile,
  gameExePath,
  shortcutName,
  appDataPath,
  winePath
}: {
  launcherPath: string;
  modFile: string;
  gameExePath: string;
  shortcutName: string;
  appDataPath: string;
  winePath?: string | null;
}): Promise<string> {
  const gamePath = path.resolve(gameExePath);
  const launchCommand = createWineLaunchCommand(
    launcherPath,
    gamePath,
    path.dirname(gamePath),
    appDataPath,
    winePath,
    ["--only", path.basename(modFile)]
  );
  const shortcutPath = getDesktopShortcutPath(shortcutName);
  const contentsPath = path.join(shortcutPath, "Contents");
  const macOsPath = path.join(contentsPath, "MacOS");
  const resourcesPath = path.join(contentsPath, "Resources");
  const executablePath = path.join(macOsPath, MAC_APP_EXECUTABLE_NAME);
  const iconSourcePath = getMacShortcutIconPath();
  const syncTarget = getWineAppDataPathForLaunch(launchCommand);
  const syncOptions = syncTarget && path.resolve(appDataPath) !== path.resolve(syncTarget)
    ? { source: appDataPath, target: syncTarget }
    : null;

  syncAppDataToWinePrefix(appDataPath, launchCommand);

  await rm(shortcutPath, { recursive: true, force: true });
  await mkdir(macOsPath, { recursive: true });
  await mkdir(resourcesPath, { recursive: true });
  await writeFile(
    path.join(contentsPath, "Info.plist"),
    createMacInfoPlist(shortcutName, Boolean(iconSourcePath)),
    "utf8"
  );
  await writeFile(executablePath, createMacLauncherScript(launchCommand, syncOptions), {
    encoding: "utf8",
    mode: 0o755
  });
  await chmod(executablePath, 0o755);

  if (iconSourcePath) {
    await copyFile(iconSourcePath, path.join(resourcesPath, MAC_APP_ICON_NAME));
  }

  return shortcutPath;
}

function getCurrentAppDataPath(): string {
  const appDataRoot = process.platform === "win32" ? app.getPath("appData") : os.homedir();

  return path.join(appDataRoot, CURRENT_APP_FOLDER);
}

function getDesktopShortcutPath(shortcutName: string): string {
  const extension = process.platform === "darwin" ? ".app" : ".lnk";

  return path.join(app.getPath("desktop"), `${shortcutName}${extension}`);
}

function sanitizeShortcutName(value: string): string {
  return value.replace(/[<>:"/\\|?*]/g, "").trim() || "YoRHa Continuum";
}

function formatWindowsShortcutArgs(args: string[]): string {
  return args.map(quoteWindowsShortcutArg).join(" ");
}

function quoteWindowsShortcutArg(value: string): string {
  if (value && !/[\s"]/.test(value)) {
    return value;
  }

  return `"${value.replace(/"/g, '\\"')}"`;
}

function createMacLauncherScript(command: RuntimeCommand, syncOptions: SyncAppDataScriptOptions | null): string {
  const envLines = Object.entries(getMacShortcutEnv(command.env))
    .map(([key, value]) => `export ${key}=${quoteShellArg(value)}`);
  const syncLines = syncOptions ? [
    `SOURCE_APP_DATA=${quoteShellArg(syncOptions.source)}`,
    `TARGET_APP_DATA=${quoteShellArg(syncOptions.target)}`,
    `if [ "$SOURCE_APP_DATA" != "$TARGET_APP_DATA" ]; then`,
    `  mkdir -p "$(dirname "$TARGET_APP_DATA")"`,
    `  rm -rf "$TARGET_APP_DATA"`,
    `  ditto "$SOURCE_APP_DATA" "$TARGET_APP_DATA"`,
    `fi`,
    ``
  ] : [];

  return [
    "#!/bin/sh",
    "set -e",
    "",
    ...envLines,
    "",
    ...syncLines,
    `cd ${quoteShellArg(command.cwd)}`,
    `(`,
    `  exec ${[command.command, ...command.args].map(quoteShellArg).join(" ")}`,
    `) >/dev/null 2>&1 &`,
    `exit 0`
  ].join("\n") + "\n";
}

function getMacShortcutEnv(env: NodeJS.ProcessEnv | undefined): Record<string, string> {
  const shortcutEnv: Record<string, string> = {};

  for (const key of MAC_SHORTCUT_ENV_KEYS) {
    const value = env?.[key] ?? (key === "PATH" ? process.env.PATH : undefined);

    if (typeof value === "string" && value.length > 0) {
      shortcutEnv[key] = value;
    }
  }

  shortcutEnv.PATH = shortcutEnv.PATH ?? DEFAULT_MAC_PATH;

  return shortcutEnv;
}

function quoteShellArg(value: string): string {
  return `'${value.replace(/'/g, "'\\''")}'`;
}

function createMacInfoPlist(shortcutName: string, hasIcon: boolean): string {
  const iconEntry = hasIcon
    ? [
      "  <key>CFBundleIconFile</key>",
      `  <string>${escapeXml(path.parse(MAC_APP_ICON_NAME).name)}</string>`
    ]
    : [];

  return [
    `<?xml version="1.0" encoding="UTF-8"?>`,
    `<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">`,
    `<plist version="1.0">`,
    `<dict>`,
    `  <key>CFBundleDevelopmentRegion</key>`,
    `  <string>en</string>`,
    `  <key>CFBundleDisplayName</key>`,
    `  <string>${escapeXml(shortcutName)}</string>`,
    `  <key>CFBundleExecutable</key>`,
    `  <string>${MAC_APP_EXECUTABLE_NAME}</string>`,
    `  <key>CFBundleIdentifier</key>`,
    `  <string>${createMacBundleIdentifier(shortcutName)}</string>`,
    ...iconEntry,
    `  <key>CFBundleInfoDictionaryVersion</key>`,
    `  <string>6.0</string>`,
    `  <key>CFBundleName</key>`,
    `  <string>${escapeXml(shortcutName)}</string>`,
    `  <key>CFBundlePackageType</key>`,
    `  <string>APPL</string>`,
    `  <key>CFBundleShortVersionString</key>`,
    `  <string>1.0</string>`,
    `  <key>CFBundleVersion</key>`,
    `  <string>1</string>`,
    `  <key>NSHighResolutionCapable</key>`,
    `  <true/>`,
    `</dict>`,
    `</plist>`
  ].join("\n") + "\n";
}

function createMacBundleIdentifier(shortcutName: string): string {
  const slug = shortcutName
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 64);

  return `yorha.continuum.shortcut.${slug || "launcher"}`;
}

function escapeXml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&apos;");
}

function getMacShortcutIconPath(): string | null {
  const candidates = [
    path.join(process.resourcesPath, "nams-icons", "mac", "icon.icns"),
    path.join(app.getAppPath(), "build", "nams-icons", "mac", "icon.icns"),
    path.join(process.cwd(), "build", "nams-icons", "mac", "icon.icns")
  ];

  return candidates.find((candidate) => existsSync(candidate)) ?? null;
}
