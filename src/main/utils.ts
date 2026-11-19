import path from "node:path";

import { app } from "electron";

import { ReleaseProfile } from "@/renderer/release-profiles";

type Platform = "win32" | "darwin" | "linux";

export const runtimeReleaseProfile = JSON.parse(__APP_RELEASE_PROFILE__) as ReleaseProfile;

const PATHS: Record<Platform, string> = {
  win32: "win/icon.ico",
  darwin: "mac/icon.icns",
  linux: "png/48x48.png",
};

export function getIconPath(): string {
  const platform = process.platform as Platform;
  const iconPath = PATHS[platform] ?? PATHS.linux;
  const basePath = app.isPackaged ? process.resourcesPath : path.join(app.getAppPath(), "build");

  return path.join(basePath, runtimeReleaseProfile.iconDirectory, iconPath);
}
