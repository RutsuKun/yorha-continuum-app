import { spawn } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readdirSync, rmSync, statSync } from "node:fs";
import path from "node:path";
import os from "node:os";
import { getSteamRootCandidates, readSteamLibraryFolders } from "./game/steamPaths";

const NIER_AUTOMATA_STEAM_APP_ID = "524220";
const CURRENT_APP_FOLDER = "yorha-continuum-app";

export interface RuntimeCommand {
  command: string;
  args: string[];
  cwd: string;
  env?: NodeJS.ProcessEnv;
  label: string;
}

interface LaunchCommand extends RuntimeCommand {}

interface CrossOverBottle {
  name: string;
  path: string;
  gamePath?: string;
}

export interface WineRuntimeInfo {
  path: string | null;
  label: string | null;
  source: string | null;
}

export async function runGame(launcherExePath: string, gameExePath: string): Promise<void> {
  const launcherPath = path.resolve(launcherExePath);
  const gamePath = path.resolve(gameExePath);
  const gameDir = path.dirname(gamePath);
  const launcherDir = path.dirname(launcherPath);

  if (!existsSync(launcherPath)) {
    throw new Error(`Launcher not found at: ${launcherExePath}`);
  }

  if (!existsSync(gamePath)) {
    throw new Error(`Game executable not found at: ${gameExePath}`);
  }

  const launchCommand = process.platform === "win32"
    ? createWindowsLaunchCommand(launcherPath, gameDir, launcherDir)
    : createWineLaunchCommand(launcherPath, gamePath, gameDir, launcherDir);

  if (process.platform !== "win32") {
    syncAppDataToWinePrefix(launcherDir, launchCommand);
  }

  console.log(`Running via ${launchCommand.label}: ${launchCommand.command} with args:`, launchCommand.args);

  const child = spawn(launchCommand.command, launchCommand.args, {
    cwd: launchCommand.cwd,
    env: launchCommand.env,
    windowsHide: true,
    detached: true,
    stdio: "ignore"
  });

  child.unref();

  child.on("error", (err) => {
    console.error("launcher run error:", err);
  });

  console.log(`launcher running (pid ${child.pid})`);
}

export function detectWineRuntime(gameExePath?: string | null): WineRuntimeInfo {
  if (process.platform === "win32") {
    return {
      path: null,
      label: "Windows",
      source: "native"
    };
  }

  const gamePath = gameExePath ? path.resolve(gameExePath) : null;
  const envProtonPath = process.env.NAO_PROTON_PATH;
  if (envProtonPath && existsSync(envProtonPath)) {
    return {
      path: envProtonPath,
      label: "Proton",
      source: "NAO_PROTON_PATH"
    };
  }

  const envWineCommand = process.env.NAO_WINE_COMMAND;
  if (envWineCommand) {
    return {
      path: envWineCommand,
      label: "Wine",
      source: "NAO_WINE_COMMAND"
    };
  }

  if (gamePath) {
    const winePrefix = inferWinePrefixFromPath(gamePath);
    const isCrossOverBottle = winePrefix ? isCrossOverPrefix(winePrefix) : false;

    if (isCrossOverBottle) {
      const crossoverWine = findCrossOverWine();
      const crossoverBottle = resolveCrossOverBottle(gamePath);
      if (crossoverWine && crossoverBottle) {
        return {
          path: crossoverWine,
          label: `CrossOver Wine (${crossoverBottle.name})`,
          source: "CrossOver"
        };
      }
    }

    const steamContext = inferSteamContext(gamePath);
    const protonPath = steamContext ? findProtonPath(steamContext.steamRoot, steamContext.libraryRoot) : null;
    if (protonPath) {
      return {
        path: protonPath,
        label: "Proton",
        source: "Steam"
      };
    }
  }

  const crossoverWine = findCrossOverWine();
  const crossoverBottle = gamePath && crossoverWine ? resolveCrossOverBottle(gamePath) : null;
  if (crossoverWine && crossoverBottle) {
    return {
      path: crossoverWine,
      label: `CrossOver Wine (${crossoverBottle.name})`,
      source: "CrossOver"
    };
  }

  const wine = findOnPath(["wine64", "wine"]);
  if (wine) {
    return {
      path: wine,
      label: "Wine",
      source: "PATH"
    };
  }

  return {
    path: null,
    label: null,
    source: null
  };
}

export function detectWineAppDataPath(gameExePath?: string | null): string | null {
  const winePrefix = detectWinePrefix(gameExePath);

  if (!winePrefix) {
    return null;
  }

  return path.join(getWineRoamingPath(winePrefix), CURRENT_APP_FOLDER);
}

export function createWineTaskListCommand(gameExePath?: string | null): RuntimeCommand | null {
  if (process.platform === "win32") {
    return null;
  }

  const gamePath = gameExePath ? path.resolve(gameExePath) : null;
  const cwd = gamePath ? path.dirname(gamePath) : os.homedir();
  const env = createWineEnv();

  const envProtonPath = process.env.NAO_PROTON_PATH;
  if (envProtonPath) {
    const command = createProtonTaskListCommand(envProtonPath, gamePath, cwd, env);
    if (command) {
      return command;
    }
  }

  const envWineCommand = process.env.NAO_WINE_COMMAND;
  if (envWineCommand) {
    return createPlainWineTaskListCommand(envWineCommand, gamePath, cwd, env, "Wine");
  }

  if (gamePath) {
    const winePrefix = inferWinePrefixFromPath(gamePath);
    const isCrossOverBottle = winePrefix ? isCrossOverPrefix(winePrefix) : false;

    if (isCrossOverBottle) {
      const crossoverWine = findCrossOverWine();
      const crossoverBottle = resolveCrossOverBottle(gamePath);
      if (crossoverWine && crossoverBottle) {
        return createCrossOverTaskListCommand(crossoverWine, cwd, env, crossoverBottle);
      }
    }

    const steamContext = inferSteamContext(gamePath);
    const protonPath = steamContext ? findProtonPath(steamContext.steamRoot, steamContext.libraryRoot) : null;
    if (protonPath) {
      return createProtonTaskListCommand(protonPath, gamePath, cwd, env);
    }
  }

  const crossoverWine = findCrossOverWine();
  const crossoverBottle = gamePath && crossoverWine ? resolveCrossOverBottle(gamePath) : null;
  if (crossoverWine && crossoverBottle) {
    return createCrossOverTaskListCommand(crossoverWine, cwd, env, crossoverBottle);
  }

  const wine = findOnPath(["wine64", "wine"]);
  if (wine) {
    return createPlainWineTaskListCommand(wine, gamePath, cwd, env, "Wine");
  }

  return null;
}

function detectWinePrefix(gameExePath?: string | null): string | null {
  if (process.platform === "win32") {
    return null;
  }

  const gamePath = gameExePath ? path.resolve(gameExePath) : null;
  const envProtonPath = process.env.NAO_PROTON_PATH;
  if (envProtonPath && existsSync(envProtonPath)) {
    return path.join(getProtonCompatDataPath(gamePath), "pfx");
  }

  const envWineCommand = process.env.NAO_WINE_COMMAND;
  if (envWineCommand) {
    return getPlainWinePrefix(gamePath);
  }

  if (gamePath) {
    const winePrefix = inferWinePrefixFromPath(gamePath);
    const isCrossOverBottle = winePrefix ? isCrossOverPrefix(winePrefix) : false;

    if (isCrossOverBottle) {
      const crossoverWine = findCrossOverWine();
      const crossoverBottle = resolveCrossOverBottle(gamePath);
      if (crossoverWine && crossoverBottle) {
        return winePrefix ?? crossoverBottle.path;
      }
    }

    const steamContext = inferSteamContext(gamePath);
    const protonPath = steamContext ? findProtonPath(steamContext.steamRoot, steamContext.libraryRoot) : null;
    if (protonPath) {
      return path.join(getProtonCompatDataPath(gamePath), "pfx");
    }
  }

  const crossoverWine = findCrossOverWine();
  const crossoverBottle = gamePath && crossoverWine ? resolveCrossOverBottle(gamePath) : null;
  if (crossoverWine && crossoverBottle) {
    return inferWinePrefixFromPath(gamePath) ?? crossoverBottle.path;
  }

  const wine = findOnPath(["wine64", "wine"]);
  if (wine) {
    return getPlainWinePrefix(gamePath);
  }

  return null;
}

function getPlainWinePrefix(gamePath: string | null): string {
  return (gamePath ? inferWinePrefixFromPath(gamePath) : null) ?? process.env.WINEPREFIX ?? path.join(os.homedir(), ".wine");
}

function getProtonCompatDataPath(gamePath: string | null): string {
  const steamContext = gamePath ? inferSteamContext(gamePath) : null;

  return process.env.STEAM_COMPAT_DATA_PATH
    ?? steamContext?.compatDataPath
    ?? path.join(os.homedir(), ".steam", "steam", "steamapps", "compatdata", NIER_AUTOMATA_STEAM_APP_ID);
}

function getProtonSteamRoot(gamePath: string | null): string {
  const steamContext = gamePath ? inferSteamContext(gamePath) : null;

  return process.env.STEAM_COMPAT_CLIENT_INSTALL_PATH
    ?? steamContext?.steamRoot
    ?? path.join(os.homedir(), ".steam", "steam");
}

function createWindowsLaunchCommand(launcherPath: string, gameDir: string, launcherDir: string): LaunchCommand {
  return {
    command: launcherPath,
    args: ["--nier-path", gameDir],
    cwd: launcherDir,
    label: "Windows"
  };
}

function createWineLaunchCommand(
  launcherPath: string,
  gamePath: string,
  gameDir: string,
  launcherDir: string
): LaunchCommand {
  const launcherArgs = ["--nier-path", toWinePath(gameDir)];
  const env = createWineEnv();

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
    launcherPath,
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
    cwd: launcherDir,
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

function createWineEnv(): NodeJS.ProcessEnv {
  return {
    ...process.env,
    WINEDEBUG: process.env.WINEDEBUG ?? "-all"
  };
}

function syncAppDataToWinePrefix(sourceAppFolder: string, launchCommand: LaunchCommand): void {
  const winePrefix = getWinePrefixForLaunch(launchCommand);
  if (!winePrefix) {
    return;
  }

  const roamingPath = getWineRoamingPath(winePrefix);
  const targetAppFolder = path.join(roamingPath, CURRENT_APP_FOLDER);

  if (path.resolve(sourceAppFolder) === path.resolve(targetAppFolder)) {
    return;
  }

  try {
    mkdirSync(roamingPath, { recursive: true });
    rmSync(targetAppFolder, { recursive: true, force: true });
    cpSync(sourceAppFolder, targetAppFolder, {
      recursive: true,
      force: true,
      errorOnExist: false
    });
    console.log(`Copied app data to Wine prefix: ${targetAppFolder}`);
  } catch (error) {
    throw new Error(`Failed to copy app data to Wine prefix (${targetAppFolder}): ${formatError(error)}`);
  }
}

function getWinePrefixForLaunch(launchCommand: LaunchCommand): string | null {
  const compatDataPath = launchCommand.env?.STEAM_COMPAT_DATA_PATH;
  if (compatDataPath) {
    return path.join(compatDataPath, "pfx");
  }

  return launchCommand.env?.WINEPREFIX ?? path.join(os.homedir(), ".wine");
}

function getWineRoamingPath(winePrefix: string): string {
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
    "crossover"
  ]
    .filter((name): name is string => Boolean(name))
    .map((name) => name.toLowerCase());

  const existingUsers = listDirectories(usersPath)
    .map((entryPath) => path.basename(entryPath))
    .filter((name) => name.toLowerCase() !== "public");

  const preferredExistingUser = existingUsers.find((name) => preferredNames.includes(name.toLowerCase()));
  if (preferredExistingUser) {
    return preferredExistingUser;
  }

  return existingUsers[0] ?? process.env.USER ?? process.env.USERNAME ?? safeOsUserName() ?? "steamuser";
}

function safeOsUserName(): string | null {
  try {
    return os.userInfo().username;
  } catch {
    return null;
  }
}

function listDirectories(parentDir: string): string[] {
  try {
    return readdirSync(parentDir)
      .map((entry) => path.join(parentDir, entry))
      .filter((entryPath) => {
        try {
          return statSync(entryPath).isDirectory();
        } catch {
          return false;
        }
      });
  } catch {
    return [];
  }
}

function formatError(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function inferWinePrefixFromPath(targetPath: string): string | null {
  const normalized = path.resolve(targetPath);
  const parts = normalized.split(path.sep);
  const driveCIndex = parts.findIndex((part) => part.toLowerCase() === "drive_c");

  if (driveCIndex <= 0) {
    return null;
  }

  return parts.slice(0, driveCIndex).join(path.sep) || path.sep;
}

function isCrossOverPrefix(prefix: string): boolean {
  const normalized = prefix.toLowerCase();
  return normalized.includes(`${path.sep}crossover${path.sep}bottles${path.sep}`)
    || normalized.includes(`${path.sep}.cxoffice${path.sep}`);
}

function toWinePath(targetPath: string): string {
  const normalized = path.resolve(targetPath);
  const parts = normalized.split(path.sep);
  const driveCIndex = parts.findIndex((part) => part.toLowerCase() === "drive_c");

  if (driveCIndex >= 0) {
    return `C:\\${parts.slice(driveCIndex + 1).join("\\")}`;
  }

  return `Z:${normalized.replace(/\//g, "\\")}`;
}

function findCrossOverWine(): string | null {
  return findExistingFile([
    "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine64",
    "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine",
    "/Applications/CrossOver Preview.app/Contents/SharedSupport/CrossOver/bin/wine64",
    "/Applications/CrossOver Preview.app/Contents/SharedSupport/CrossOver/bin/wine",
    "/opt/cxoffice/bin/wine64",
    "/opt/cxoffice/bin/wine",
    "/opt/crossover/bin/wine64",
    "/opt/crossover/bin/wine"
  ]);
}

function resolveCrossOverBottle(gamePath: string): CrossOverBottle | null {
  const winePrefix = inferWinePrefixFromPath(gamePath);
  if (winePrefix && isCrossOverPrefix(winePrefix)) {
    return getCrossOverBottleFromPrefix(winePrefix, gamePath);
  }

  const envBottle = process.env.CX_BOTTLE;
  if (envBottle) {
    const bottle = findCrossOverBottleByName(envBottle);
    if (bottle) {
      return withCrossOverGamePath(bottle, gamePath);
    }
  }

  return findCrossOverBottleContainingGame(gamePath);
}

function getCrossOverBottleFromPrefix(prefix: string, gamePath?: string): CrossOverBottle {
  const resolvedPrefix = path.resolve(prefix);
  const bottleRoots = getCrossOverBottleRoots();

  for (const root of bottleRoots) {
    const resolvedRoot = path.resolve(root);
    const relative = path.relative(resolvedRoot, resolvedPrefix);

    if (relative && !relative.startsWith("..") && !path.isAbsolute(relative)) {
      return {
        name: relative.split(path.sep)[0],
        path: resolvedPrefix,
        gamePath
      };
    }
  }

  return {
    name: path.basename(resolvedPrefix),
    path: resolvedPrefix,
    gamePath
  };
}

function findCrossOverBottleByName(name: string): CrossOverBottle | null {
  const normalizedName = name.toLowerCase();
  return listCrossOverBottles().find((bottle) => bottle.name.toLowerCase() === normalizedName) ?? null;
}

function findCrossOverBottleContainingGame(gamePath: string): CrossOverBottle | null {
  const normalizedGamePath = path.resolve(gamePath);
  const bottleFromSelectedPath = listCrossOverBottles().find((bottle) => isPathInside(normalizedGamePath, bottle.path));
  if (bottleFromSelectedPath) {
    return {
      ...bottleFromSelectedPath,
      gamePath
    };
  }

  const matches = listCrossOverBottles().filter((bottle) => {
    return getCrossOverNierGamePathCandidates(bottle.path).some((candidate) => existsSync(candidate));
  });

  return matches.length === 1 ? withCrossOverGamePath(matches[0], gamePath) : null;
}

function withCrossOverGamePath(bottle: CrossOverBottle, selectedGamePath: string): CrossOverBottle {
  if (isPathInside(selectedGamePath, bottle.path)) {
    return {
      ...bottle,
      gamePath: selectedGamePath
    };
  }

  const installedGamePath = getCrossOverNierGamePathCandidates(bottle.path).find((candidate) => existsSync(candidate));
  return {
    ...bottle,
    ...(installedGamePath ? { gamePath: installedGamePath } : {})
  };
}

function listCrossOverBottles(): CrossOverBottle[] {
  return getCrossOverBottleRoots().flatMap((root) => {
    try {
      return readdirSync(root)
        .map((entry) => path.join(root, entry))
        .filter((entryPath) => {
          try {
            return statSync(entryPath).isDirectory() && existsSync(path.join(entryPath, "drive_c"));
          } catch {
            return false;
          }
        })
        .map((entryPath) => ({
          name: path.basename(entryPath),
          path: entryPath
        }));
    } catch {
      return [];
    }
  });
}

function getCrossOverBottleRoots(): string[] {
  const home = os.homedir();
  const candidates = process.platform === "darwin"
    ? [
      path.join(home, "Library", "Application Support", "CrossOver", "Bottles"),
      path.join(home, "Library", "Application Support", "CrossOver Preview", "Bottles")
    ]
    : [
      path.join(home, ".cxoffice"),
      path.join(home, ".var", "app", "com.codeweavers.CrossOver", "data", "crossover", "bottles")
    ];

  return candidates.filter((candidate) => existsSync(candidate));
}

function getCrossOverNierGamePathCandidates(bottlePath: string): string[] {
  return [
    path.join(bottlePath, "drive_c", "Program Files (x86)", "Steam", "steamapps", "common", "NieRAutomata", "NieRAutomata.exe"),
    path.join(bottlePath, "drive_c", "Program Files", "Steam", "steamapps", "common", "NieRAutomata", "NieRAutomata.exe")
  ];
}

function isPathInside(targetPath: string, parentPath: string): boolean {
  const relative = path.relative(path.resolve(parentPath), path.resolve(targetPath));
  return relative === "" || (!!relative && !relative.startsWith("..") && !path.isAbsolute(relative));
}

interface SteamContext {
  steamRoot: string;
  libraryRoot: string;
  compatDataPath: string;
}

function inferSteamContext(gamePath: string): SteamContext | null {
  const normalized = path.resolve(gamePath);
  const marker = `${path.sep}steamapps${path.sep}common${path.sep}`;
  const markerIndex = normalized.toLowerCase().indexOf(marker);

  if (markerIndex === -1) {
    return null;
  }

  const libraryRoot = normalized.slice(0, markerIndex);
  const steamRoot = findSteamRootForLibrary(libraryRoot) ?? libraryRoot;

  return {
    steamRoot,
    libraryRoot,
    compatDataPath: path.join(libraryRoot, "steamapps", "compatdata", NIER_AUTOMATA_STEAM_APP_ID)
  };
}

function findSteamRootForLibrary(libraryRoot: string): string | null {
  const candidates = getSteamRootCandidates();
  for (const candidate of candidates) {
    if (!existsSync(candidate)) {
      continue;
    }

    if (path.resolve(candidate) === path.resolve(libraryRoot)) {
      return candidate;
    }

    const libraries = readSteamLibraryFolders(candidate);
    if (libraries.some((library) => path.resolve(library) === path.resolve(libraryRoot))) {
      return candidate;
    }
  }

  return null;
}

function findProtonPath(steamRoot: string, libraryRoot: string): string | null {
  const candidates = [
    ...findProtonCandidates(path.join(steamRoot, "compatibilitytools.d")),
    ...findProtonCandidates(path.join(steamRoot, "steamapps", "common")),
    ...findProtonCandidates(path.join(libraryRoot, "steamapps", "common"))
  ];

  return candidates[0] ?? null;
}

function findProtonCandidates(parentDir: string): string[] {
  if (!existsSync(parentDir)) {
    return [];
  }

  try {
    return readdirSync(parentDir)
      .map((entry) => path.join(parentDir, entry))
      .filter((entryPath) => {
        try {
          return statSync(entryPath).isDirectory();
        } catch {
          return false;
        }
      })
      .filter((entryPath) => path.basename(entryPath).toLowerCase().includes("proton"))
      .map((entryPath) => ({
        protonPath: path.join(entryPath, "proton"),
        mtimeMs: statSync(entryPath).mtimeMs
      }))
      .filter((candidate) => existsSync(candidate.protonPath))
      .sort((a, b) => b.mtimeMs - a.mtimeMs)
      .map((candidate) => candidate.protonPath);
  } catch {
    return [];
  }
}

function findExistingFile(candidates: string[]): string | null {
  return candidates.find((candidate) => existsSync(candidate)) ?? null;
}

function findOnPath(commands: string[]): string | null {
  const pathValue = process.env.PATH ?? "";
  const pathParts = pathValue.split(path.delimiter).filter(Boolean);

  for (const command of commands) {
    if (path.isAbsolute(command) && existsSync(command)) {
      return command;
    }

    for (const pathPart of pathParts) {
      const candidate = path.join(pathPart, command);
      if (existsSync(candidate)) {
        return candidate;
      }
    }
  }

  return null;
}
