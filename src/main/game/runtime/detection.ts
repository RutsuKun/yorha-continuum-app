import { existsSync } from "node:fs";
import os from "node:os";
import path from "node:path";

import {
  isCrossOverRuntimePath,
  isNotProtonRuntimePath,
  isProtonRuntimePath,
} from "./commands";
import {
  createCrossOverBottleFromGamePath,
  findCrossOverWine,
  findCrossOverWineCandidates,
  listCrossOverBottles,
  resolveCrossOverBottle,
} from "./crossover";
import { findOnPath } from "./fileSystem";
import {
  findNotProtonCandidatesList,
  findNotProtonPath,
  findProtonCandidatesList,
  findProtonPath,
  getProtonCompatDataPath,
  inferSteamContext,
} from "./steamRuntime";
import type { WineRuntimeInfo } from "./types";
import { verifyGameInWineRuntime } from "./verification";
import { inferWinePrefixFromPath, isCrossOverPrefix } from "./winePaths";

export function detectWineRuntimeCandidates(
  gameExePath?: string | null
): WineRuntimeInfo[] {
  if (process.platform === "win32") {
    return [];
  }

  const results: WineRuntimeInfo[] = [];
  const seenPaths = new Set<string>();

  const addCandidate = (candidate: WineRuntimeInfo) => {
    if (!candidate.path) {
      return;
    }
    const resolved = path.resolve(candidate.path);
    if (!seenPaths.has(resolved) && existsSync(resolved)) {
      seenPaths.add(resolved);
      results.push({
        ...candidate,
        path: resolved,
      });
    }
  };

  const envNotProtonPath = process.env.NAO_NOTPROTON_PATH;
  if (envNotProtonPath && existsSync(envNotProtonPath)) {
    addCandidate({
      path: envNotProtonPath,
      label: "NotProton",
      source: "NAO_NOTPROTON_PATH",
    });
  }

  const envProtonPath = process.env.NAO_PROTON_PATH;
  if (envProtonPath && existsSync(envProtonPath)) {
    addCandidate({
      path: envProtonPath,
      label: "Proton",
      source: "NAO_PROTON_PATH",
    });
  }

  const envWineCommand = process.env.NAO_WINE_COMMAND;
  if (envWineCommand) {
    addCandidate({
      path: envWineCommand,
      label: "Wine",
      source: "NAO_WINE_COMMAND",
    });
  }

  const gamePath = gameExePath ? path.resolve(gameExePath) : null;
  const steamContext = gamePath ? inferSteamContext(gamePath) : null;

  const notProtonCandidates = findNotProtonCandidatesList(steamContext?.steamRoot);
  for (const c of notProtonCandidates) {
    addCandidate({
      path: c.runPath,
      label: `NotProton (${c.name})`,
      source: "NotProton",
    });
  }

  const protonCandidates = findProtonCandidatesList(
    steamContext?.steamRoot,
    steamContext?.libraryRoot
  );
  for (const c of protonCandidates) {
    addCandidate({
      path: c.protonPath,
      label: `Proton (${c.name})`,
      source: "Steam",
    });
  }

  const crossoverWines = findCrossOverWineCandidates();
  for (const cxWine of crossoverWines) {
    const crossoverBottle = gamePath ? resolveCrossOverBottle(gamePath) : null;
    addCandidate({
      path: cxWine,
      label: crossoverBottle ? `CrossOver Wine (${crossoverBottle.name})` : "CrossOver Wine",
      source: "CrossOver",
    });
  }

  for (const bin of ["wine64", "wine"]) {
    const found = findOnPath([bin]);
    if (found) {
      addCandidate({
        path: found,
        label: "Wine",
        source: "PATH",
      });
    }
  }

  if (gamePath) {
    return results.filter((candidate) =>
      verifyGameInWineRuntime(gamePath, candidate.path).valid
    );
  }

  return results;
}

export function detectWineRuntime(
  gameExePath?: string | null,
  winePath?: string | null
): WineRuntimeInfo {
  if (process.platform === "win32") {
    return {
      path: null,
      label: "Windows",
      source: "native",
    };
  }

  if (winePath && existsSync(winePath)) {
    const resolvedPath = path.resolve(winePath);
    const candidates = detectWineRuntimeCandidates(gameExePath);
    const matched = candidates.find((c) => c.path === resolvedPath);
    if (matched) {
      return matched;
    }

    if (isNotProtonRuntimePath(resolvedPath)) {
      const toolDir = path.dirname(resolvedPath);
      const name = path.basename(toolDir);
      return {
        path: resolvedPath,
        label: `NotProton (${name})`,
        source: "NotProton",
      };
    }

    if (isProtonRuntimePath(resolvedPath)) {
      const toolDir = path.dirname(resolvedPath);
      const name = path.basename(toolDir);
      return {
        path: resolvedPath,
        label: `Proton (${name})`,
        source: "Steam",
      };
    }

    if (isCrossOverRuntimePath(resolvedPath)) {
      const gamePath = gameExePath ? path.resolve(gameExePath) : null;
      const crossoverBottle = gamePath ? resolveCrossOverBottle(gamePath) : null;
      return {
        path: resolvedPath,
        label: crossoverBottle ? `CrossOver Wine (${crossoverBottle.name})` : "CrossOver Wine",
        source: "CrossOver",
      };
    }

    return {
      path: resolvedPath,
      label: path.basename(resolvedPath),
      source: "Custom",
    };
  }

  const candidates = detectWineRuntimeCandidates(gameExePath);
  if (candidates.length > 0) {
    return candidates[0];
  }

  return {
    path: null,
    label: null,
    source: null,
  };
}

export function detectWinePrefix(
  gameExePath?: string | null,
  winePath?: string | null
): string | null {
  if (process.platform === "win32") {
    return null;
  }

  const gamePath = gameExePath ? path.resolve(gameExePath) : null;
  const envProtonPath = process.env.NAO_PROTON_PATH;
  if (envProtonPath && existsSync(envProtonPath)) {
    return path.join(getProtonCompatDataPath(gamePath), "pfx");
  }

  const envNotProtonPath = process.env.NAO_NOTPROTON_PATH;
  if (envNotProtonPath && existsSync(envNotProtonPath)) {
    return path.join(getProtonCompatDataPath(gamePath), "pfx");
  }

  const envWineCommand = process.env.NAO_WINE_COMMAND;
  if (envWineCommand) {
    return getPlainWinePrefix(gamePath);
  }

  if (winePath) {
    const resolvedWine = path.resolve(winePath);
    if (isNotProtonRuntimePath(resolvedWine) || isProtonRuntimePath(resolvedWine)) {
      return path.join(getProtonCompatDataPath(gamePath), "pfx");
    }

    if (isCrossOverRuntimePath(resolvedWine)) {
      if (gamePath) {
        const crossoverBottle = resolveCrossOverBottle(gamePath);
        if (crossoverBottle) {
          return inferWinePrefixFromPath(gamePath) ?? crossoverBottle.path;
        }
      }

      const bottles = listCrossOverBottles();
      if (bottles.length > 0) {
        return bottles[0].path;
      }
    }
  }

  if (gamePath) {
    const winePrefix = inferWinePrefixFromPath(gamePath);
    const isCrossOverBottle = winePrefix ? isCrossOverPrefix(winePrefix) : false;

    if (isCrossOverBottle) {
      const crossoverBottle = createCrossOverBottleFromGamePath(gamePath);
      if (winePath && crossoverBottle) {
        return winePrefix ?? crossoverBottle.path;
      }
    }

    const steamContext = inferSteamContext(gamePath);
    const notProtonPath = steamContext
      ? findNotProtonPath(steamContext.steamRoot, steamContext.compatDataPath)
      : null;
    if (notProtonPath) {
      return path.join(steamContext.compatDataPath, "pfx");
    }

    const protonPath = steamContext
      ? findProtonPath(steamContext.steamRoot, steamContext.libraryRoot)
      : null;
    if (protonPath) {
      return path.join(getProtonCompatDataPath(gamePath), "pfx");
    }
  }

  const crossoverWine = findCrossOverWine();
  if (gamePath && crossoverWine) {
    const crossoverBottle = resolveCrossOverBottle(gamePath);

    if (!crossoverBottle) {
      return null;
    }

    return inferWinePrefixFromPath(gamePath) ?? crossoverBottle.path;
  }

  const wine = findOnPath(["wine64", "wine"]);
  if (wine) {
    return getPlainWinePrefix(gamePath);
  }

  return null;
}

function getPlainWinePrefix(gamePath: string | null): string {
  return (
    (gamePath ? inferWinePrefixFromPath(gamePath) : null) ??
    process.env.WINEPREFIX ??
    path.join(os.homedir(), ".wine")
  );
}
