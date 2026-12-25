import os from "node:os";
import path from "node:path";

import { listDirectories } from "./fileSystem";

export function createWineEnv(): NodeJS.ProcessEnv {
  return {
    ...process.env,
    WINEDEBUG: process.env.WINEDEBUG ?? "-all",
  };
}

export function inferWinePrefixFromPath(targetPath: string): string | null {
  const normalized = path.resolve(targetPath);
  const parts = normalized.split(path.sep);
  const driveCIndex = parts.findIndex((part) => part.toLowerCase() === "drive_c");

  if (driveCIndex <= 0) {
    return null;
  }

  return parts.slice(0, driveCIndex).join(path.sep) || path.sep;
}

export function isCrossOverPrefix(prefix: string): boolean {
  const normalized = prefix.toLowerCase();
  return (
    normalized.includes(`${path.sep}crossover${path.sep}bottles${path.sep}`) ||
    normalized.includes(`${path.sep}.cxoffice${path.sep}`)
  );
}

export function toWinePath(targetPath: string): string {
  const normalized = path.resolve(targetPath);
  const parts = normalized.split(path.sep);
  const driveCIndex = parts.findIndex((part) => part.toLowerCase() === "drive_c");

  if (driveCIndex >= 0) {
    return `C:\\${parts.slice(driveCIndex + 1).join("\\")}`;
  }

  return `Z:${normalized.replace(/\//g, "\\")}`;
}

export function getWineRoamingPath(winePrefix: string): string {
  const usersPath = path.join(winePrefix, "drive_c", "users");
  const userName = getWineUserName(usersPath);

  return path.join(usersPath, userName, "AppData", "Roaming");
}

function getWineUserName(usersPath: string): string {
  const preferredNames = [
    process.env.USER,
    process.env.USERNAME,
    safeOsUserName(),
    "steamuser",
    "crossover",
  ]
    .filter((name): name is string => Boolean(name))
    .map((name) => name.toLowerCase());

  const existingUsers = listDirectories(usersPath)
    .map((entryPath) => path.basename(entryPath))
    .filter((name) => name.toLowerCase() !== "public");

  const preferredExistingUser = existingUsers.find((name) =>
    preferredNames.includes(name.toLowerCase())
  );
  if (preferredExistingUser) {
    return preferredExistingUser;
  }

  return (
    existingUsers[0] ?? process.env.USER ?? process.env.USERNAME ?? safeOsUserName() ?? "steamuser"
  );
}

function safeOsUserName(): string | null {
  try {
    return os.userInfo().username;
  } catch {
    return null;
  }
}
