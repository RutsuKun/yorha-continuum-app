import { existsSync } from "node:fs";
import { chmod, copyFile, mkdir, rm, writeFile } from "node:fs/promises";
import path from "node:path";

import { app, shell } from "electron";

interface DesktopShortcutOptions {
  modId: string;
  shortcutName: string;
}

const LAUNCH_MOD_ARGUMENT = "--launch-mod";
const MAC_APP_EXECUTABLE_NAME = "launch";
const MAC_APP_ICON_NAME = "AppIcon.icns";

export async function createDesktopShortcut(options: DesktopShortcutOptions): Promise<string> {
  const modId = options.modId.trim();
  const shortcutName = sanitizeShortcutName(options.shortcutName || modId);

  if (!modId) {
    throw new Error("Missing shortcut data");
  }

  if (process.platform === "win32") {
    return createWindowsDesktopShortcut({ modId, shortcutName });
  }

  if (process.platform === "darwin") {
    return createMacDesktopShortcut({ modId, shortcutName });
  }

  throw new Error("Desktop shortcuts are not supported on this platform");
}

export async function deleteDesktopShortcut(options: DesktopShortcutOptions): Promise<string> {
  const shortcutName = sanitizeShortcutName(options.shortcutName || options.modId);
  const shortcutPath = getDesktopShortcutPath(shortcutName);

  await rm(shortcutPath, { recursive: process.platform === "darwin", force: true });

  return shortcutPath;
}

export function getLaunchModArgument(modId: string): string {
  return `${LAUNCH_MOD_ARGUMENT}=${modId}`;
}

export function parseLaunchModArgument(argv: string[]): string | null {
  const prefixedValue = `${LAUNCH_MOD_ARGUMENT}=`;
  const prefixedArgument = argv.find((argument) => argument.startsWith(prefixedValue));

  if (prefixedArgument) {
    return prefixedArgument.slice(prefixedValue.length).trim() || null;
  }

  const argumentIndex = argv.findIndex((argument) => argument === LAUNCH_MOD_ARGUMENT);
  const value = argumentIndex >= 0 ? argv[argumentIndex + 1] : null;

  return value?.trim() || null;
}

async function createWindowsDesktopShortcut({
  modId,
  shortcutName,
}: {
  modId: string;
  shortcutName: string;
}): Promise<string> {
  const shortcutPath = getDesktopShortcutPath(shortcutName);
  const target = app.getPath("exe");
  const icon = getWindowsShortcutIconPath();

  if (!icon) {
    throw new Error("NAMS shortcut icon was not found");
  }

  await rm(shortcutPath, { force: true });

  const created = shell.writeShortcutLink(shortcutPath, "create", {
    target,
    args: formatWindowsShortcutArgs(getElectronLaunchArguments(modId)),
    cwd: path.dirname(target),
    icon,
    iconIndex: 0,
  });

  if (!created) {
    throw new Error("Failed to create desktop shortcut");
  }

  return shortcutPath;
}

async function createMacDesktopShortcut({
  modId,
  shortcutName,
}: {
  modId: string;
  shortcutName: string;
}): Promise<string> {
  const shortcutPath = getDesktopShortcutPath(shortcutName);
  const contentsPath = path.join(shortcutPath, "Contents");
  const macOsPath = path.join(contentsPath, "MacOS");
  const resourcesPath = path.join(contentsPath, "Resources");
  const executablePath = path.join(macOsPath, MAC_APP_EXECUTABLE_NAME);
  const iconSourcePath = getMacShortcutIconPath();

  await rm(shortcutPath, { recursive: true, force: true });
  await mkdir(macOsPath, { recursive: true });
  await mkdir(resourcesPath, { recursive: true });
  await writeFile(
    path.join(contentsPath, "Info.plist"),
    createMacInfoPlist(shortcutName, Boolean(iconSourcePath)),
    "utf8"
  );
  await writeFile(executablePath, createMacLauncherScript(modId), {
    encoding: "utf8",
    mode: 0o755,
  });
  await chmod(executablePath, 0o755);

  if (iconSourcePath) {
    await copyFile(iconSourcePath, path.join(resourcesPath, MAC_APP_ICON_NAME));
  }

  return shortcutPath;
}

function getElectronLaunchArguments(modId: string): string[] {
  const launchArguments = [getLaunchModArgument(modId)];

  if (process.defaultApp) {
    return [app.getAppPath(), ...launchArguments];
  }

  return launchArguments;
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

function createMacLauncherScript(modId: string): string {
  const command = [app.getPath("exe"), ...getElectronLaunchArguments(modId)]
    .map(quoteShellArg)
    .join(" ");

  return ["#!/bin/sh", "set -e", "", `(${command}) >/dev/null 2>&1 &`, "exit 0"].join("\n") + "\n";
}

function quoteShellArg(value: string): string {
  return `'${value.replace(/'/g, "'\\''")}'`;
}

function createMacInfoPlist(shortcutName: string, hasIcon: boolean): string {
  const iconEntry = hasIcon
    ? [
        "  <key>CFBundleIconFile</key>",
        `  <string>${escapeXml(path.parse(MAC_APP_ICON_NAME).name)}</string>`,
      ]
    : [];

  return (
    [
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
      `</plist>`,
    ].join("\n") + "\n"
  );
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

function getWindowsShortcutIconPath(): string | null {
  const candidates = [
    path.join(process.resourcesPath, "nams-icons", "win", "icon.ico"),
    path.join(app.getAppPath(), "build", "nams-icons", "win", "icon.ico"),
    path.join(process.cwd(), "build", "nams-icons", "win", "icon.ico"),
  ];

  return candidates.find((candidate) => existsSync(candidate)) ?? null;
}

function getMacShortcutIconPath(): string | null {
  const candidates = [
    path.join(process.resourcesPath, "nams-icons", "mac", "icon.icns"),
    path.join(app.getAppPath(), "build", "nams-icons", "mac", "icon.icns"),
    path.join(process.cwd(), "build", "nams-icons", "mac", "icon.icns"),
  ];

  return candidates.find((candidate) => existsSync(candidate)) ?? null;
}
