import path from "node:path";

import { app } from "electron";

import type { ReleaseProfile } from "@/types/release";

type Platform = "win32" | "darwin" | "linux";

export const runtimeReleaseProfile = JSON.parse(__APP_RELEASE_PROFILE__) as ReleaseProfile;
export const isNexusModsBuild = runtimeReleaseProfile.distribution === "nexus";
export const runtimeAppVersion = isNexusModsBuild ? __APP_VERSION__ : app.getVersion();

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
