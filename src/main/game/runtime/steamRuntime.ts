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

  if (process.env.STEAM_COMPAT_DATA_PATH) {
    return process.env.STEAM_COMPAT_DATA_PATH;
  }

  if (steamContext?.compatDataPath) {
    return steamContext.compatDataPath;
  }

  for (const root of getSteamRootCandidates()) {
    const candidatePath = path.join(
      root,
      "steamapps",
      "compatdata",
      NIER_AUTOMATA_STEAM_APP_ID
    );
    if (existsSync(candidatePath)) {
      return candidatePath;
    }
  }

  if (process.platform === "darwin") {
    return path.join(
      os.homedir(),
      "Library",
      "Application Support",
      "Steam",
      "steamapps",
      "compatdata",
      NIER_AUTOMATA_STEAM_APP_ID
    );
  }

  return path.join(
    os.homedir(),
    ".steam",
    "steam",
    "steamapps",
    "compatdata",
    NIER_AUTOMATA_STEAM_APP_ID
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

export interface NotProtonCandidate {
  runPath: string;
  name: string;
  build: string | null;
}

export interface ProtonCandidate {
  protonPath: string;
  name: string;
  mtimeMs: number;
}

export function findProtonCandidatesList(
  steamRoot?: string | null,
  libraryRoot?: string | null
): ProtonCandidate[] {
  const searchDirs: string[] = [];
  if (steamRoot) {
    searchDirs.push(path.join(steamRoot, "compatibilitytools.d"));
    searchDirs.push(path.join(steamRoot, "steamapps", "common"));
  }
  if (libraryRoot) {
    searchDirs.push(path.join(libraryRoot, "steamapps", "common"));
  }

  for (const root of getSteamRootCandidates()) {
    searchDirs.push(path.join(root, "compatibilitytools.d"));
    searchDirs.push(path.join(root, "steamapps", "common"));
  }

  const uniqueDirs = [...new Set(searchDirs.map((d) => path.resolve(d)))];
  const candidates: ProtonCandidate[] = [];
  const seen = new Set<string>();

  for (const parentDir of uniqueDirs) {
    const list = findProtonCandidates(parentDir);
    for (const c of list) {
      const resolved = path.resolve(c.protonPath);
      if (!seen.has(resolved)) {
        seen.add(resolved);
        candidates.push({
          protonPath: resolved,
          name: c.name,
          mtimeMs: c.mtimeMs,
        });
      }
    }
  }

  candidates.sort((a, b) => {
    if (b.mtimeMs !== a.mtimeMs) {
      return b.mtimeMs - a.mtimeMs;
    }
    return b.name.localeCompare(a.name, undefined, { numeric: true, sensitivity: "base" });
  });

  return candidates;
}

export function findProtonPath(steamRoot: string, libraryRoot: string): string | null {
  const candidates = findProtonCandidatesList(steamRoot, libraryRoot);
  return candidates[0]?.protonPath ?? null;
}

export function findNotProtonCandidatesList(steamRoot?: string | null): NotProtonCandidate[] {
  if (process.platform !== "darwin") {
    return [];
  }

  const toolRoots: string[] = [
    path.join(os.homedir(), "Library", "Application Support", "Steam", "compatibilitytools.d"),
  ];

  if (steamRoot) {
    toolRoots.push(path.join(steamRoot, "compatibilitytools.d"));
  }

  for (const root of getSteamRootCandidates()) {
    toolRoots.push(path.join(root, "compatibilitytools.d"));
  }

  const uniqueDirs = [...new Set(toolRoots.map((d) => path.resolve(d)))];
  const candidates: NotProtonCandidate[] = [];
  const seen = new Set<string>();

  for (const parentDir of uniqueDirs) {
    const list = findNotProtonCandidates(parentDir);
    for (const c of list) {
      const resolved = path.resolve(c.runPath);
      if (!seen.has(resolved)) {
        seen.add(resolved);
        candidates.push({
          runPath: resolved,
          name: c.name,
          build: c.build,
        });
      }
    }
  }

  candidates.sort((a, b) =>
    b.name.localeCompare(a.name, undefined, { numeric: true, sensitivity: "base" })
  );

  return candidates;
}

export function findNotProtonPath(
  steamRoot: string,
  compatDataPath?: string | null
): string | null {
  if (process.platform !== "darwin") {
    return null;
  }

  const candidates = findNotProtonCandidatesList(steamRoot);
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

function findProtonCandidates(parentDir: string): ProtonCandidate[] {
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
        name: path.basename(entryPath),
        mtimeMs: statSync(entryPath).mtimeMs,
      }))
      .filter((candidate) => existsSync(candidate.protonPath))
      .sort((a, b) => b.mtimeMs - a.mtimeMs);
  } catch {
    return [];
  }
}

function findNotProtonCandidates(parentDir: string): NotProtonCandidate[] {
  if (!existsSync(parentDir)) {
    return [];
  }

  try {
    return readdirSync(parentDir)
      .map((entry) => path.join(parentDir, entry))
      .filter((entryPath) => path.basename(entryPath).toLowerCase().startsWith("notproton"))
      .map((entryPath) => ({
        runPath: path.join(entryPath, "run"),
        name: path.basename(entryPath),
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
