import path from "node:path";

import { app } from "electron";
import { currentReleaseProfile } from "@/release-profiles";

type Platform = "win32" | "darwin" | "linux";

const releaseProfile = currentReleaseProfile;

const PATHS: Record<Platform, string> = {
  win32: "win/icon.ico",
  darwin: "mac/icon.icns",
  linux: "png/48x48.png",
};

export function getIconPath(): string {
  const platform = process.platform as Platform;
  const iconPath = PATHS[platform] ?? PATHS.linux;
  const basePath = app.isPackaged ? process.resourcesPath : path.join(app.getAppPath(), "build");

  if (releaseProfile.channel === "beta") {
    return path.join(basePath, "icons-beta", iconPath);
  }

  return path.join(basePath, "icons", iconPath);
}
