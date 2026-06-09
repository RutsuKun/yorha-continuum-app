import { existsSync, mkdirSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { CURRENT_APP_FOLDER, NIER_AUTOMATA_STEAM_APP_ID } from "./constants";
import { findCrossOverWine, resolveCrossOverBottle } from "./crossover";
import { findOnPath } from "./fileSystem";
import { findProtonPath, getProtonCompatDataPath, getProtonSteamRoot, inferSteamContext } from "./steamRuntime";
import type { CrossOverBottle, LaunchCommand, RuntimeCommand } from "./types";
import { createWineEnv, getWineRoamingPath, inferWinePrefixFromPath, isCrossOverPrefix, toWinePath } from "./winePaths";

export function createWindowsLaunchCommand(launcherPath: string, gameDir: string, launcherDir: string): LaunchCommand {
  return {
    command: launcherPath,
    args: ["--nier-path", gameDir],
    cwd: launcherDir,
    label: "Windows"
  };
}

export function createWineLaunchCommand(
  launcherPath: string,
  gamePath: string,
  gameDir: string,
  launcherDir: string,
  wineRuntimePath?: string | null
): LaunchCommand {
  const launcherArgs = ["--nier-path", toWinePath(gameDir)];
  const env = createWineEnv();
  const configuredWineRuntimePath = normalizeConfiguredWineRuntimePath(wineRuntimePath);

  if (configuredWineRuntimePath) {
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

    if (isCrossOverRuntimePath(configuredWineRuntimePath)) {
      const crossoverBottle = resolveCrossOverBottle(gamePath);
      if (crossoverBottle) {
        return createCrossOverLaunchCommand(
          configuredWineRuntimePath,
          launcherPath,
          launcherDir,
          gamePath,
          env,
          crossoverBottle
        );
      }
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

  const envProtonPath = process.env.NAO_PROTON_PATH;
  if (envProtonPath) {
    const proton = createProtonLaunchCommand(envProtonPath, launcherPath, launcherArgs, launcherDir, gamePath, env);
    if (proton) {
      return proton;
    }
  }

  const envWineCommand = process.env.NAO_WINE_COMMAND;
  if (envWineCommand) {
    return createPlainWineLaunchCommand(envWineCommand, launcherPath, launcherArgs, launcherDir, gamePath, env, "Wine");
  }

  const winePrefix = inferWinePrefixFromPath(gamePath);
  const isCrossOverBottle = winePrefix ? isCrossOverPrefix(winePrefix) : false;

  if (isCrossOverBottle) {
    const crossoverWine = findCrossOverWine();
    const crossoverBottle = resolveCrossOverBottle(gamePath);
    if (crossoverWine && crossoverBottle) {
      return createCrossOverLaunchCommand(crossoverWine, launcherPath, launcherDir, gamePath, env, crossoverBottle);
    }
  }

  const proton = findProtonLaunchCommand(launcherPath, launcherArgs, launcherDir, gamePath, env);
  if (proton) {
    return proton;
  }

  const crossoverWine = findCrossOverWine();
  const crossoverBottle = crossoverWine ? resolveCrossOverBottle(gamePath) : null;
  if (crossoverWine && crossoverBottle) {
    return createCrossOverLaunchCommand(crossoverWine, launcherPath, launcherDir, gamePath, env, crossoverBottle);
  }

  const wine = findOnPath(["wine64", "wine"]);
  if (wine) {
    return createPlainWineLaunchCommand(wine, launcherPath, launcherArgs, launcherDir, gamePath, env, "Wine");
  }

  throw new Error(
    "No Windows compatibility runtime was found. Install Proton through Steam, CrossOver, or standard Wine, or set NAO_PROTON_PATH / NAO_WINE_COMMAND."
  );
}

export function createWineTaskListCommand(gameExePath?: string | null, wineRuntimePath?: string | null): RuntimeCommand | null {
  if (process.platform === "win32") {
    return null;
  }

  const gamePath = gameExePath ? path.resolve(gameExePath) : null;
  const cwd = gamePath ? path.dirname(gamePath) : os.homedir();
  const env = createWineEnv();
  const configuredWineRuntimePath = normalizeConfiguredWineRuntimePath(wineRuntimePath);

  if (!configuredWineRuntimePath) {
    return null;
  }

  if (isProtonRuntimePath(configuredWineRuntimePath)) {
    return createProtonTaskListCommand(configuredWineRuntimePath, gamePath, cwd, env);
  }

  if (gamePath && isCrossOverRuntimePath(configuredWineRuntimePath)) {
    const crossoverBottle = resolveCrossOverBottle(gamePath);
    if (crossoverBottle) {
      return createCrossOverTaskListCommand(configuredWineRuntimePath, cwd, env, crossoverBottle);
    }
  }

  return createPlainWineTaskListCommand(configuredWineRuntimePath, gamePath, cwd, env, "Wine");
}

function normalizeConfiguredWineRuntimePath(wineRuntimePath?: string | null): string | null {
  return wineRuntimePath
    ? path.isAbsolute(wineRuntimePath) ? path.resolve(wineRuntimePath) : wineRuntimePath
    : null;
}

function isProtonRuntimePath(runtimePath: string): boolean {
  return path.basename(runtimePath).toLowerCase() === "proton";
}

function isCrossOverRuntimePath(runtimePath: string): boolean {
  const normalized = runtimePath.toLowerCase();
  return normalized.includes("crossover") || normalized.includes(`${path.sep}cxoffice${path.sep}`);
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
    ...(winePrefix ? { WINEPREFIX: winePrefix } : {})
  };

  return {
    command: wineCommand,
    args: [launcherPath, ...launcherArgs],
    cwd: launcherDir,
    env,
    label
  };
}

function createPlainWineTaskListCommand(
  wineCommand: string,
  gamePath: string | null,
  cwd: string,
  baseEnv: NodeJS.ProcessEnv,
  label: string
): RuntimeCommand {
  const winePrefix = gamePath ? inferWinePrefixFromPath(gamePath) ?? process.env.WINEPREFIX : process.env.WINEPREFIX;
  const env = {
    ...baseEnv,
    ...(winePrefix ? { WINEPREFIX: winePrefix } : {})
  };

  return {
    command: wineCommand,
    args: ["tasklist.exe"],
    cwd,
    env,
    label
  };
}

function createCrossOverLaunchCommand(
  crossoverWineCommand: string,
  launcherPath: string,
  launcherDir: string,
  gamePath: string,
  baseEnv: NodeJS.ProcessEnv,
  bottle: CrossOverBottle
): LaunchCommand {
  const winePrefix = inferWinePrefixFromPath(gamePath) ?? bottle.path;
  const gamePathForBottle = bottle.gamePath ?? gamePath;
  const bottleLauncherDir = path.join(getWineRoamingPath(winePrefix), CURRENT_APP_FOLDER);
  const bottleLauncherPath = path.join(bottleLauncherDir, path.basename(launcherPath));
  const launcherArgs = ["--nier-path", toWinePath(path.dirname(gamePathForBottle))];
  const safeBottleLogName = bottle.name.replace(/[^a-z0-9._-]/gi, "_");
  const crossOverLogPath = path.join(launcherDir, `crossover-${safeBottleLogName}-launch.log`);

  const args = [
    "--bottle",
    bottle.name,
    "--cx-log",
    crossOverLogPath,
    // "--workdir",
    // launcherDir,
    bottleLauncherPath,
    // "--",
    ...launcherArgs,
  ];
  const env = {
    ...baseEnv,
    CX_BOTTLE: bottle.name,
    WINEPREFIX: winePrefix
  };

  return {
    command: crossoverWineCommand,
    args,
    cwd: bottleLauncherDir,
    env,
    label: `CrossOver Wine (${bottle.name})`
  };
}

function createCrossOverTaskListCommand(
  crossoverWineCommand: string,
  cwd: string,
  baseEnv: NodeJS.ProcessEnv,
  bottle: CrossOverBottle
): RuntimeCommand {
  return {
    command: crossoverWineCommand,
    args: ["--bottle", bottle.name, "tasklist.exe"],
    cwd,
    env: {
      ...baseEnv,
      CX_BOTTLE: bottle.name,
      WINEPREFIX: bottle.path
    },
    label: `CrossOver Wine (${bottle.name})`
  };
}

function findProtonLaunchCommand(
  launcherPath: string,
  launcherArgs: string[],
  launcherDir: string,
  gamePath: string,
  baseEnv: NodeJS.ProcessEnv
): LaunchCommand | null {
  const steamContext = inferSteamContext(gamePath);
  if (!steamContext) {
    return null;
  }

  const protonPath = findProtonPath(steamContext.steamRoot, steamContext.libraryRoot);
  if (!protonPath) {
    return null;
  }

  return createProtonLaunchCommand(protonPath, launcherPath, launcherArgs, launcherDir, gamePath, baseEnv);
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
      SteamGameId: NIER_AUTOMATA_STEAM_APP_ID
    },
    label: "Proton"
  };
}

function createProtonTaskListCommand(
  protonPath: string,
  gamePath: string | null,
  cwd: string,
  baseEnv: NodeJS.ProcessEnv
): RuntimeCommand | null {
  if (!existsSync(protonPath)) {
    return null;
  }

  const compatDataPath = getProtonCompatDataPath(gamePath);
  const steamRoot = getProtonSteamRoot(gamePath);

  return {
    command: protonPath,
    args: ["run", "tasklist.exe"],
    cwd,
    env: {
      ...baseEnv,
      STEAM_COMPAT_CLIENT_INSTALL_PATH: steamRoot,
      STEAM_COMPAT_DATA_PATH: compatDataPath,
      SteamAppId: NIER_AUTOMATA_STEAM_APP_ID,
      SteamGameId: NIER_AUTOMATA_STEAM_APP_ID
    },
    label: "Proton"
  };
}
