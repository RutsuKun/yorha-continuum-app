import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import os from "node:os";
import path from "node:path";

import { getSteamRootCandidates, readSteamLibraryFolders } from "../steamPaths";
import { NIER_AUTOMATA_STEAM_APP_ID } from "./constants";

export interface SteamContext {
  steamRoot: string;
  libraryRoot: string;
  compatDataPath: string;
}

export function inferSteamContext(gamePath: string): SteamContext | null {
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
    compatDataPath: path.join(libraryRoot, "steamapps", "compatdata", NIER_AUTOMATA_STEAM_APP_ID),
  };
}

export function getProtonCompatDataPath(gamePath: string | null): string {
  const steamContext = gamePath ? inferSteamContext(gamePath) : null;

  return (
    process.env.STEAM_COMPAT_DATA_PATH ??
    steamContext?.compatDataPath ??
    path.join(
      os.homedir(),
      ".steam",
      "steam",
      "steamapps",
      "compatdata",
      NIER_AUTOMATA_STEAM_APP_ID
    )
  );
}

export function getProtonSteamRoot(gamePath: string | null): string {
  const steamContext = gamePath ? inferSteamContext(gamePath) : null;

  return (
    process.env.STEAM_COMPAT_CLIENT_INSTALL_PATH ??
    steamContext?.steamRoot ??
    path.join(os.homedir(), ".steam", "steam")
  );
}

export function findProtonPath(steamRoot: string, libraryRoot: string): string | null {
  const candidates = [
    ...findProtonCandidates(path.join(steamRoot, "compatibilitytools.d")),
    ...findProtonCandidates(path.join(steamRoot, "steamapps", "common")),
    ...findProtonCandidates(path.join(libraryRoot, "steamapps", "common")),
  ];

  return candidates[0] ?? null;
}

export function findNotProtonPath(
  steamRoot: string,
  compatDataPath?: string | null
): string | null {
  if (process.platform !== "darwin") {
    return null;
  }

  const toolRoots = [
    path.join(steamRoot, "compatibilitytools.d"),
    path.join(os.homedir(), "Library", "Application Support", "Steam", "compatibilitytools.d"),
  ];
  const candidates = [...new Set(toolRoots.map((toolRoot) => path.resolve(toolRoot)))].flatMap(
    findNotProtonCandidates
  );

  const recordedBuild = compatDataPath ? readNotProtonBuild(compatDataPath) : null;
  const matchingCandidate = recordedBuild
    ? candidates.find((candidate) => candidate.build === recordedBuild)
    : null;

  return matchingCandidate?.runPath ?? candidates[0]?.runPath ?? null;
}

export function getNotProtonSteamClientPath(gamePath: string | null): string {
  const steamRoot = getProtonSteamRoot(gamePath);
  const macosClientPath = path.join(steamRoot, "Steam.AppBundle", "Steam", "Contents", "MacOS");

  return existsSync(macosClientPath) ? macosClientPath : steamRoot;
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
        mtimeMs: statSync(entryPath).mtimeMs,
      }))
      .filter((candidate) => existsSync(candidate.protonPath))
      .sort((a, b) => b.mtimeMs - a.mtimeMs)
      .map((candidate) => candidate.protonPath);
  } catch {
    return [];
  }
}

function findNotProtonCandidates(parentDir: string): { runPath: string; build: string | null }[] {
  if (!existsSync(parentDir)) {
    return [];
  }

  try {
    return readdirSync(parentDir)
      .map((entry) => path.join(parentDir, entry))
      .filter((entryPath) => path.basename(entryPath).toLowerCase().startsWith("notproton"))
      .map((entryPath) => ({
        runPath: path.join(entryPath, "run"),
        build: readNotProtonToolBuild(entryPath),
      }))
      .filter((candidate) => existsSync(candidate.runPath));
  } catch {
    return [];
  }
}

function readNotProtonBuild(compatDataPath: string): string | null {
  const buildPath = path.join(compatDataPath, "notproton-build");
  if (!existsSync(buildPath)) {
    return null;
  }

  try {
    const [build] = readFileSync(buildPath, "utf8").split(/\r?\n/, 1);
    return build || null;
  } catch {
    return null;
  }
}

function readNotProtonToolBuild(toolPath: string): string | null {
  const buildPath = path.join(toolPath, "build");
  if (!existsSync(buildPath)) {
    return null;
  }

  try {
    return readFileSync(buildPath, "utf8").trim() || null;
  } catch {
    return null;
  }
}
