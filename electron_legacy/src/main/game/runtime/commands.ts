import { existsSync, mkdirSync } from "node:fs";
import path from "node:path";

import { CURRENT_APP_FOLDER, NIER_AUTOMATA_STEAM_APP_ID } from "./constants";
import { createCrossOverBottleFromGamePath } from "./crossover";
import {
  getNotProtonSteamClientPath,
  getProtonCompatDataPath,
  getProtonSteamRoot,
  inferSteamContext,
} from "./steamRuntime";
import type { CrossOverBottle, LaunchCommand } from "./types";
import {
  createWineEnv,
  getWineRoamingPath,
  inferWinePrefixFromPath,
  toWinePath,
} from "./winePaths";

export function createWindowsLaunchCommand(
  launcherPath: string,
  gameDir: string,
  launcherDir: string,
  extraLauncherArgs: string[] = []
): LaunchCommand {
  return {
    command: launcherPath,
    args: ["run", "--nier-path", gameDir, ...extraLauncherArgs],
    cwd: launcherDir,
    label: "Windows",
  };
}

export function createWineLaunchCommand(
  launcherPath: string,
  gamePath: string,
  gameDir: string,
  launcherDir: string,
  wineRuntimePath?: string | null,
  extraLauncherArgs: string[] = []
): LaunchCommand {
  const launcherArgs = ["run", "--nier-path", toWinePath(gameDir), ...extraLauncherArgs];
  const env = createWineEnv();
  const configuredWineRuntimePath = normalizeConfiguredWineRuntimePath(wineRuntimePath);

  if (!configuredWineRuntimePath) {
    throw new Error(
      "No configured Windows compatibility runtime was provided. Detect or configure Wine, Proton, NotProton, or CrossOver before launching."
    );
  }

  if (isProtonRuntimePath(configuredWineRuntimePath)) {
    const proton = createProtonLaunchCommand(
      configuredWineRuntimePath,
      launcherPath,
      launcherArgs,
      launcherDir,
      gamePath,
      env
    );
    if (!proton) {
      throw new Error(`Configured Proton runtime not found at: ${configuredWineRuntimePath}`);
    }

    return proton;
  }

  if (isNotProtonRuntimePath(configuredWineRuntimePath)) {
    return createNotProtonLaunchCommand(
      configuredWineRuntimePath,
      launcherPath,
      launcherArgs,
      launcherDir,
      gamePath,
      env
    );
  }

  if (isCrossOverRuntimePath(configuredWineRuntimePath)) {
    const crossoverBottle = createCrossOverBottleFromGamePath(gamePath);
    if (!crossoverBottle) {
      throw new Error(
        "Configured CrossOver runtime could not be matched to a bottle. Select the game executable inside the CrossOver bottle."
      );
    }

    return createCrossOverLaunchCommand(
      configuredWineRuntimePath,
      launcherPath,
      launcherDir,
      gamePath,
      env,
      crossoverBottle,
      extraLauncherArgs
    );
  }

  return createPlainWineLaunchCommand(
    configuredWineRuntimePath,
    launcherPath,
    launcherArgs,
    launcherDir,
    gamePath,
    env,
    "Wine"
  );
}

function normalizeConfiguredWineRuntimePath(wineRuntimePath?: string | null): string | null {
  return wineRuntimePath
    ? path.isAbsolute(wineRuntimePath)
      ? path.resolve(wineRuntimePath)
      : wineRuntimePath
    : null;
}

export function isProtonRuntimePath(runtimePath: string): boolean {
  return path.basename(runtimePath).toLowerCase() === "proton";
}

export function isCrossOverRuntimePath(runtimePath: string): boolean {
  const normalized = runtimePath.toLowerCase();
  return normalized.includes("crossover") || normalized.includes(`${path.sep}cxoffice${path.sep}`);
}

export function isNotProtonRuntimePath(runtimePath: string): boolean {
  const normalized = runtimePath.toLowerCase();
  const toolDirectory = path.dirname(normalized);
  return (
    path.basename(normalized) === "run" &&
    (normalized.includes(`${path.sep}compatibilitytools.d${path.sep}notproton`) ||
      (path.basename(toolDirectory).startsWith("notproton") &&
        existsSync(path.join(toolDirectory, "build")) &&
        existsSync(path.join(toolDirectory, "flavor"))))
  );
}

function createPlainWineLaunchCommand(
  wineCommand: string,
  launcherPath: string,
  launcherArgs: string[],
  launcherDir: string,
  gamePath: string,
  baseEnv: NodeJS.ProcessEnv,
  label: string
): LaunchCommand {
  const winePrefix = inferWinePrefixFromPath(gamePath) ?? process.env.WINEPREFIX;
  const env = {
    ...baseEnv,
    ...(winePrefix ? { WINEPREFIX: winePrefix } : {}),
  };

  return {
    command: wineCommand,
    args: [launcherPath, ...launcherArgs],
    cwd: launcherDir,
    env,
    label,
  };
}

function createCrossOverLaunchCommand(
  crossoverWineCommand: string,
  launcherPath: string,
  launcherDir: string,
  gamePath: string,
  baseEnv: NodeJS.ProcessEnv,
  bottle: CrossOverBottle,
  extraLauncherArgs: string[]
): LaunchCommand {
  const winePrefix = inferWinePrefixFromPath(gamePath) ?? bottle.path;
  const gamePathForBottle = bottle.gamePath ?? gamePath;
  const bottleLauncherDir = path.join(getWineRoamingPath(winePrefix), CURRENT_APP_FOLDER);
  const bottleLauncherPath = path.join(bottleLauncherDir, path.basename(launcherPath));
  const launcherArgs = [
    "--nier-path",
    toWinePath(path.dirname(gamePathForBottle)),
    ...extraLauncherArgs,
  ];
  // const safeBottleLogName = bottle.name.replace(/[^a-z0-9._-]/gi, "_");
  // const crossOverLogPath = path.join(launcherDir, `crossover-${safeBottleLogName}-launch.log`);

  const args = [
    "--bottle",
    bottle.name,
    // "--cx-log",
    // crossOverLogPath,
    "--workdir",
    launcherDir,
    bottleLauncherPath,
    // "--",
    ...launcherArgs,
  ];
  const env = {
    ...baseEnv,
    CX_BOTTLE: bottle.name,
    WINEPREFIX: winePrefix,
  };

  return {
    command: crossoverWineCommand,
    args,
    cwd: bottleLauncherDir,
    env,
    label: `CrossOver Wine (${bottle.name})`,
  };
}

function createProtonLaunchCommand(
  protonPath: string,
  launcherPath: string,
  launcherArgs: string[],
  launcherDir: string,
  gamePath: string,
  baseEnv: NodeJS.ProcessEnv
): LaunchCommand | null {
  if (!existsSync(protonPath)) {
    return null;
  }

  const compatDataPath = getProtonCompatDataPath(gamePath);
  const steamRoot = getProtonSteamRoot(gamePath);

  try {
    mkdirSync(compatDataPath, { recursive: true });
  } catch {
    // Proton can still report the underlying issue; keep launch attempts non-destructive.
  }

  return {
    command: protonPath,
    args: ["run", launcherPath, ...launcherArgs],
    cwd: launcherDir,
    env: {
      ...baseEnv,
      STEAM_COMPAT_CLIENT_INSTALL_PATH: steamRoot,
      STEAM_COMPAT_DATA_PATH: compatDataPath,
      SteamAppId: NIER_AUTOMATA_STEAM_APP_ID,
      SteamGameId: NIER_AUTOMATA_STEAM_APP_ID,
    },
    label: "Proton",
  };
}

function createNotProtonLaunchCommand(
  notProtonPath: string,
  launcherPath: string,
  launcherArgs: string[],
  launcherDir: string,
  gamePath: string,
  baseEnv: NodeJS.ProcessEnv
): LaunchCommand {
  if (!existsSync(notProtonPath)) {
    throw new Error(`Configured NotProton runtime not found at: ${notProtonPath}`);
  }

  const steamContext = inferSteamContext(gamePath);
  if (!steamContext) {
    throw new Error(
      "NotProton can only launch games installed in a Steam library. Select the game executable from Steam's steamapps/common folder."
    );
  }

  const compatDataPath = steamContext.compatDataPath;

  try {
    mkdirSync(compatDataPath, { recursive: true });
  } catch {
    // The NotProton shim will report a more specific error if it cannot prepare the prefix.
  }

  return {
    command: notProtonPath,
    args: ["waitforexitandrun", launcherPath, ...launcherArgs],
    cwd: launcherDir,
    env: {
      ...baseEnv,
      STEAM_COMPAT_CLIENT_INSTALL_PATH: getNotProtonSteamClientPath(gamePath),
      STEAM_COMPAT_DATA_PATH: compatDataPath,
      STEAM_COMPAT_INSTALL_PATH: path.dirname(gamePath),
      STEAM_COMPAT_LIBRARY_PATHS: steamContext.libraryRoot,
      STEAM_COMPAT_APP_ID: NIER_AUTOMATA_STEAM_APP_ID,
      SteamAppId: NIER_AUTOMATA_STEAM_APP_ID,
      SteamGameId: NIER_AUTOMATA_STEAM_APP_ID,
    },
    label: "NotProton",
  };
}
