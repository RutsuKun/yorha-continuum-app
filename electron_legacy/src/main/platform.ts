import fs from "node:fs";

import type { LinuxPackageType } from "../types/updater";

export type OsType = "windows" | "macos" | "linux";

export function getOsType(): OsType {
  if (process.platform === "win32") {
    return "windows";
  }

  if (process.platform === "darwin") {
    return "macos";
  }

  return "linux";
}

export function getLinuxPackageType(): LinuxPackageType {
  if (process.platform !== "linux") {
    return "native";
  }

  if (process.env.APPIMAGE || process.env.APPDIR) {
    return "appimage";
  }

  if (process.env.FLATPAK_ID || fs.existsSync("/.flatpak-info")) {
    return "flatpak";
  }

  if (process.env.SNAP || process.env.SNAP_NAME) {
    return "snap";
  }

  return "native";
}
