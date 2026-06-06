import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import os from "node:os";
import path from "node:path";

const STEAM_LIBRARY_MARKER = "steamapps";

export function getSteamLibraries(): string[] {
  const libraries = new Set<string>();
  const roots = getSteamRootCandidates().filter((candidate) => existsSync(candidate));

  for (const root of roots) {
    for (const library of readSteamLibraryFolders(root)) {
      if (isSteamLibraryRoot(library)) {
        libraries.add(resolvePath(library));
      }
    }
  }

  for (const library of discoverSteamLibraryCandidates()) {
    libraries.add(resolvePath(library));
  }

  return [...libraries];
}

export function getSteamRootCandidates(): string[] {
  return uniquePaths([
    ...getSteamRootEnvironmentCandidates(),
    ...getPlatformSteamRootCandidates(),
    ...discoverSteamRootsInWineBottles()
  ]);
}

export function readSteamLibraryFolders(steamRoot: string): string[] {
  const libraryFoldersPath = path.join(steamRoot, STEAM_LIBRARY_MARKER, "libraryfolders.vdf");
  if (!existsSync(libraryFoldersPath)) {
    return [steamRoot];
  }

  try {
    const vdf = readFileSync(libraryFoldersPath, "utf8");
    const libraries = [steamRoot];
    const regex = /"path"\s+"((?:\\"|[^"])*)"/g;
    let match: RegExpExecArray | null;

    while ((match = regex.exec(vdf)) !== null) {
      libraries.push(normalizeSteamLibraryPath(match[1], steamRoot));
    }

    return uniquePaths(libraries);
  } catch {
    return [steamRoot];
  }
}

function getSteamRootEnvironmentCandidates(): string[] {
  return [
    process.env.STEAM_COMPAT_CLIENT_INSTALL_PATH,
    process.env.STEAM_COMPAT_INSTALL_PATH,
    process.env.STEAM_PATH,
    process.env.STEAMDIR,
    process.env.STEAM_HOME,
    process.env.SteamPath,
    process.env.SteamClientLaunch
      ? path.dirname(process.env.SteamClientLaunch)
      : undefined
  ].filter((candidate): candidate is string => !!candidate);
}

function getPlatformSteamRootCandidates(): string[] {
  const home = os.homedir();

  if (process.platform === "win32") {
    const programFilesX86 = process.env["ProgramFiles(x86)"];
    const programFiles = process.env.ProgramFiles;
    const programW6432 = process.env.ProgramW6432;

    return uniquePaths([
      ...(programFilesX86 ? [path.join(programFilesX86, "Steam")] : []),
      ...(programFiles ? [path.join(programFiles, "Steam")] : []),
      ...(programW6432 ? [path.join(programW6432, "Steam")] : []),
      ...getWindowsDriveRoots().flatMap((drive) => [
        path.join(drive, "Steam"),
        path.join(drive, "Program Files", "Steam"),
        path.join(drive, "Program Files (x86)", "Steam"),
        path.join(drive, "Games", "Steam")
      ])
    ]);
  }

  if (process.platform === "darwin") {
    return [
      path.join(home, "Library", "Application Support", "Steam")
    ];
  }

  const xdgDataHome = process.env.XDG_DATA_HOME ?? path.join(home, ".local", "share");

  return [
    path.join(home, ".steam", "steam"),
    path.join(home, ".steam", "root"),
    path.join(xdgDataHome, "Steam"),
    path.join(home, ".var", "app", "com.valvesoftware.Steam", ".local", "share", "Steam"),
    path.join(home, "snap", "steam", "common", ".local", "share", "Steam")
  ];
}

function discoverSteamRootsInWineBottles(): string[] {
  const roots: string[] = [];

  for (const bottleRoot of getWineBottleRoots()) {
    for (const bottlePath of listChildDirectories(bottleRoot)) {
      roots.push(
        path.join(bottlePath, "drive_c", "Program Files (x86)", "Steam"),
        path.join(bottlePath, "drive_c", "Program Files", "Steam")
      );
    }
  }

  return roots.filter((candidate) => existsSync(candidate));
}

function getWineBottleRoots(): string[] {
  const home = os.homedir();

  if (process.platform === "darwin") {
    return [
      path.join(home, "Library", "Application Support", "CrossOver", "Bottles"),
      path.join(home, "Library", "Application Support", "CrossOver Preview", "Bottles"),
      path.join(home, "Library", "Containers", "com.isaacmarovitz.Whisky", "Bottles")
    ].filter((candidate) => existsSync(candidate));
  }

  return [
    path.join(home, ".cxoffice"),
    path.join(home, ".var", "app", "com.codeweavers.CrossOver", "data", "crossover", "bottles")
  ].filter((candidate) => existsSync(candidate));
}

function discoverSteamLibraryCandidates(): string[] {
  const candidates = [
    ...getExplicitLibraryCandidates(),
    ...scanForSteamLibraries(getSteamLibrarySearchRoots(), 2)
  ];

  return uniquePaths(candidates).filter(isSteamLibraryRoot);
}

function getExplicitLibraryCandidates(): string[] {
  const home = os.homedir();

  if (process.platform === "win32") {
    return getWindowsDriveRoots().flatMap((drive) => [
      path.join(drive, "SteamLibrary"),
      path.join(drive, "Steam"),
      path.join(drive, "Games", "SteamLibrary"),
      path.join(drive, "Games", "Steam")
    ]);
  }

  if (process.platform === "darwin") {
    return [
      path.join(home, "SteamLibrary"),
      path.join(home, "Games", "SteamLibrary"),
      ...listChildDirectories("/Volumes").flatMap((volume) => [
        path.join(volume, "SteamLibrary"),
        path.join(volume, "Games", "SteamLibrary")
      ])
    ];
  }

  const user = os.userInfo().username;

  return [
    path.join(home, "SteamLibrary"),
    path.join(home, "Games", "SteamLibrary"),
    ...listChildDirectories("/mnt"),
    ...listChildDirectories("/media", user),
    ...listChildDirectories("/run/media", user)
  ];
}

function getSteamLibrarySearchRoots(): string[] {
  const home = os.homedir();

  if (process.platform === "win32") {
    return getWindowsDriveRoots().flatMap((drive) => [
      drive,
      path.join(drive, "Games")
    ]);
  }

  if (process.platform === "darwin") {
    return [
      home,
      path.join(home, "Games"),
      "/Volumes"
    ];
  }

  const user = os.userInfo().username;

  return [
    home,
    path.join(home, "Games"),
    "/mnt",
    path.join("/media", user),
    path.join("/run/media", user)
  ];
}

function scanForSteamLibraries(searchRoots: string[], maxDepth: number): string[] {
  const libraries: string[] = [];
  const visited = new Set<string>();

  const visit = (currentPath: string, depth: number) => {
    if (depth < 0 || visited.has(resolvePath(currentPath)) || !existsSync(currentPath)) {
      return;
    }

    visited.add(resolvePath(currentPath));

    if (isSteamLibraryRoot(currentPath)) {
      libraries.push(currentPath);
      return;
    }

    if (depth === 0) {
      return;
    }

    for (const childPath of listChildDirectories(currentPath)) {
      visit(childPath, depth - 1);
    }
  };

  for (const root of searchRoots) {
    visit(root, maxDepth);
  }

  return libraries;
}

function isSteamLibraryRoot(candidate: string): boolean {
  return existsSync(path.join(candidate, STEAM_LIBRARY_MARKER));
}

function normalizeSteamLibraryPath(vdfPath: string, steamRoot: string): string {
  const unescapedPath = vdfPath
    .replace(/\\"/g, "\"")
    .replace(/\\\\/g, "\\");

  if (/^[a-z]:\\/i.test(unescapedPath)) {
    const winePrefix = inferWinePrefixFromSteamRoot(steamRoot);
    if (winePrefix) {
      const drive = unescapedPath[0].toLowerCase();
      const drivePath = unescapedPath.slice(3).split("\\").filter(Boolean);
      const driveRoot = drive === "c"
        ? path.join(winePrefix, "drive_c")
        : path.join(winePrefix, "dosdevices", `${drive}:`);

      return path.join(driveRoot, ...drivePath);
    }
  }

  return unescapedPath;
}

function inferWinePrefixFromSteamRoot(steamRoot: string): string | null {
  const parts = path.resolve(steamRoot).split(path.sep);
  const driveCIndex = parts.findIndex((part) => part.toLowerCase() === "drive_c");

  if (driveCIndex <= 0) {
    return null;
  }

  return parts.slice(0, driveCIndex).join(path.sep) || path.sep;
}

function getWindowsDriveRoots(): string[] {
  const drives = new Set<string>();

  for (const envName of ["SystemDrive", "HOMEDRIVE"]) {
    const drive = process.env[envName];
    if (drive) {
      drives.add(drive.endsWith("\\") ? drive : `${drive}\\`);
    }
  }

  for (let charCode = 67; charCode <= 90; charCode += 1) {
    drives.add(`${String.fromCharCode(charCode)}:\\`);
  }

  return [...drives];
}

function listChildDirectories(parentPath: string, childPath?: string): string[] {
  const resolvedParent = childPath ? path.join(parentPath, childPath) : parentPath;
  if (!existsSync(resolvedParent)) {
    return [];
  }

  try {
    return readdirSync(resolvedParent)
      .map((entry) => path.join(resolvedParent, entry))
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

function uniquePaths(paths: string[]): string[] {
  const seen = new Set<string>();
  const unique: string[] = [];

  for (const candidate of paths) {
    const key = resolvePath(candidate).toLowerCase();
    if (!seen.has(key)) {
      seen.add(key);
      unique.push(candidate);
    }
  }

  return unique;
}

function resolvePath(candidate: string): string {
  try {
    return path.resolve(candidate);
  } catch {
    return candidate;
  }
}
