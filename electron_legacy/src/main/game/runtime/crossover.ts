import { existsSync, readdirSync, statSync } from "node:fs";
import os from "node:os";
import path from "node:path";

import type { CrossOverBottle } from "./types";
import { inferWinePrefixFromPath, isCrossOverPrefix } from "./winePaths";

export function findCrossOverWine(): string | null {
  return findCrossOverWineCandidates()[0] ?? null;
}

export function findCrossOverWineCandidates(): string[] {
  const binaryCandidates = [
    "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine64",
    "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine",
    "/Applications/CrossOver Preview.app/Contents/SharedSupport/CrossOver/bin/wine64",
    "/Applications/CrossOver Preview.app/Contents/SharedSupport/CrossOver/bin/wine",
    "/opt/cxoffice/bin/wine64",
    "/opt/cxoffice/bin/wine",
    "/opt/crossover/bin/wine64",
    "/opt/crossover/bin/wine",
  ];

  const results: string[] = [];
  const seenDirs = new Set<string>();

  for (const candidate of binaryCandidates) {
    if (existsSync(candidate)) {
      const dir = path.dirname(candidate);
      if (!seenDirs.has(dir)) {
        seenDirs.add(dir);
        results.push(path.resolve(candidate));
      }
    }
  }

  return results;
}

export function resolveCrossOverBottle(
  gamePath: string,
  options: { searchContainingGame?: boolean } = {}
): CrossOverBottle | null {
  const bottleFromGamePath = createCrossOverBottleFromGamePath(gamePath);
  if (bottleFromGamePath) {
    return bottleFromGamePath;
  }

  const envBottle = process.env.CX_BOTTLE;
  if (envBottle) {
    const bottle = findCrossOverBottleByName(envBottle);
    if (bottle) {
      return withCrossOverGamePath(bottle, gamePath);
    }
  }

  if (options.searchContainingGame === false) {
    return null;
  }

  return findCrossOverBottleContainingGame(gamePath);
}

export function createCrossOverBottleFromGamePath(gamePath: string): CrossOverBottle | null {
  const winePrefix = inferWinePrefixFromPath(gamePath);
  if (!winePrefix || !isCrossOverPrefix(winePrefix)) {
    return null;
  }

  return createCrossOverBottleFromPrefix(winePrefix, gamePath);
}

function createCrossOverBottleFromPrefix(prefix: string, gamePath?: string): CrossOverBottle {
  const resolvedPrefix = path.resolve(prefix);

  return {
    name: path.basename(resolvedPrefix),
    path: resolvedPrefix,
    gamePath,
  };
}

function findCrossOverBottleByName(name: string): CrossOverBottle | null {
  const normalizedName = name.toLowerCase();
  return (
    listCrossOverBottles().find((bottle) => bottle.name.toLowerCase() === normalizedName) ?? null
  );
}

function findCrossOverBottleContainingGame(gamePath: string): CrossOverBottle | null {
  const normalizedGamePath = path.resolve(gamePath);
  const bottleFromSelectedPath = listCrossOverBottles().find((bottle) =>
    isPathInside(normalizedGamePath, bottle.path)
  );
  if (bottleFromSelectedPath) {
    return {
      ...bottleFromSelectedPath,
      gamePath,
    };
  }

  const matches = listCrossOverBottles().filter((bottle) => {
    return getCrossOverNierGamePathCandidates(bottle.path).some((candidate) =>
      existsSync(candidate)
    );
  });

  return matches.length === 1 ? withCrossOverGamePath(matches[0], gamePath) : null;
}

function withCrossOverGamePath(bottle: CrossOverBottle, selectedGamePath: string): CrossOverBottle {
  if (isPathInside(selectedGamePath, bottle.path)) {
    return {
      ...bottle,
      gamePath: selectedGamePath,
    };
  }

  const installedGamePath = getCrossOverNierGamePathCandidates(bottle.path).find((candidate) =>
    existsSync(candidate)
  );
  return {
    ...bottle,
    ...(installedGamePath ? { gamePath: installedGamePath } : {}),
  };
}

export function listCrossOverBottles(): CrossOverBottle[] {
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
          path: entryPath,
        }));
    } catch {
      return [];
    }
  });
}

function getCrossOverBottleRoots(): string[] {
  const home = os.homedir();
  const candidates =
    process.platform === "darwin"
      ? [
          path.join(home, "Library", "Application Support", "CrossOver", "Bottles"),
          path.join(home, "Library", "Application Support", "CrossOver Preview", "Bottles"),
        ]
      : [
          path.join(home, ".cxoffice"),
          path.join(
            home,
            ".var",
            "app",
            "com.codeweavers.CrossOver",
            "data",
            "crossover",
            "bottles"
          ),
        ];

  return candidates.filter((candidate) => existsSync(candidate));
}

export function getCrossOverNierGamePathCandidates(bottlePath: string): string[] {
  return [
    path.join(
      bottlePath,
      "drive_c",
      "Program Files (x86)",
      "Steam",
      "steamapps",
      "common",
      "NieRAutomata",
      "NieRAutomata.exe"
    ),
    path.join(
      bottlePath,
      "drive_c",
      "Program Files",
      "Steam",
      "steamapps",
      "common",
      "NieRAutomata",
      "NieRAutomata.exe"
    ),
  ];
}

export function isPathInside(targetPath: string, parentPath: string): boolean {
  const relative = path.relative(path.resolve(parentPath), path.resolve(targetPath));
  return (
    relative === "" || (!!relative && !relative.startsWith("..") && !path.isAbsolute(relative))
  );
}
