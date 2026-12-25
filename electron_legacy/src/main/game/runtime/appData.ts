import { cpSync, mkdirSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";

import { CURRENT_APP_FOLDER } from "./constants";
import { detectWinePrefix } from "./detection";
import { formatError } from "./fileSystem";
import type { LaunchCommand } from "./types";
import { getWineRoamingPath } from "./winePaths";

export function detectWineAppDataPath(
  gameExePath?: string | null,
  winePath?: string | null
): string | null {
  const winePrefix = detectWinePrefix(gameExePath, winePath);

  if (!winePrefix) {
    return null;
  }

  return path.join(getWineRoamingPath(winePrefix), CURRENT_APP_FOLDER);
}

export function syncAppDataToWinePrefix(
  sourceAppFolder: string,
  launchCommand: LaunchCommand
): void {
  const targetAppFolder = getWineAppDataPathForLaunch(launchCommand);
  if (!targetAppFolder) {
    return;
  }

  if (path.resolve(sourceAppFolder) === path.resolve(targetAppFolder)) {
    return;
  }

  try {
    mkdirSync(path.dirname(targetAppFolder), { recursive: true });
    rmSync(targetAppFolder, { recursive: true, force: true });
    cpSync(sourceAppFolder, targetAppFolder, {
      recursive: true,
      force: true,
      errorOnExist: false,
    });
    console.log(`[RUN GAME] Copied app data to Wine prefix: ${targetAppFolder}`);
  } catch (error) {
    throw new Error(
      `[RUN GAME] Failed to copy app data to Wine prefix (${targetAppFolder}): ${formatError(error)}`,
      { cause: error }
    );
  }
}

export function getWineAppDataPathForLaunch(launchCommand: LaunchCommand): string | null {
  const winePrefix = getWinePrefixForLaunch(launchCommand);
  if (!winePrefix) {
    return null;
  }

  return path.join(getWineRoamingPath(winePrefix), CURRENT_APP_FOLDER);
}

function getWinePrefixForLaunch(launchCommand: LaunchCommand): string | null {
  const compatDataPath = launchCommand.env?.STEAM_COMPAT_DATA_PATH;
  if (compatDataPath) {
    return path.join(compatDataPath, "pfx");
  }

  return launchCommand.env?.WINEPREFIX ?? path.join(os.homedir(), ".wine");
}
