import { existsSync } from "node:fs";
import os from "node:os";
import path from "node:path";

import { detectSteamGamePath } from "../steam";
import { getSteamLibraries, readSteamLibraryFolders } from "../steamPaths";
import {
  isCrossOverRuntimePath,
  isNotProtonRuntimePath,
  isProtonRuntimePath,
} from "./commands";
import {
  createCrossOverBottleFromGamePath,
  getCrossOverNierGamePathCandidates,
  isPathInside,
  listCrossOverBottles,
  resolveCrossOverBottle,
} from "./crossover";
import {
  findNotProtonCandidatesList,
  findProtonCandidatesList,
  inferSteamContext,
} from "./steamRuntime";
import { inferWinePrefixFromPath } from "./winePaths";

export interface WineRuntimeVerificationResult {
  valid: boolean;
  error?: string;
}

export function verifyGameInWineRuntime(
  gameExePath?: string | null,
  winePath?: string | null
): WineRuntimeVerificationResult {
  if (process.platform === "win32") {
    return { valid: true };
  }

  if (!gameExePath) {
    return { valid: true };
  }

  if (!winePath) {
    return {
      valid: false,
      error: "No Wine runtime was provided.",
    };
  }

  const normalizedGamePath = path.resolve(gameExePath);
  const normalizedWinePath = path.resolve(winePath);

  // 1. NotProton runtime (macOS Steam compatibility tool)
  if (isNotProtonRuntimePath(normalizedWinePath)) {
    const steamContext = inferSteamContext(normalizedGamePath);
    if (!steamContext) {
      return {
        valid: false,
        error:
          "Game executable is not located within a Steam library for NotProton. Select the game from Steam's steamapps/common folder.",
      };
    }

    const candidates = findNotProtonCandidatesList(steamContext.steamRoot);
    const hasTool = candidates.some(
      (candidate) => path.resolve(candidate.runPath) === normalizedWinePath
    );

    if (!hasTool) {
      return {
        valid: false,
        error:
          "Game executable's Steam installation does not match the specified NotProton runtime.",
      };
    }

    return { valid: true };
  }

  // 2. Proton runtime (Linux/Steam compatibility tool)
  if (isProtonRuntimePath(normalizedWinePath)) {
    const steamContext = inferSteamContext(normalizedGamePath);
    if (!steamContext) {
      return {
        valid: false,
        error:
          "Game executable is not located within a Steam library for Proton. Select the game from Steam's steamapps/common folder.",
      };
    }

    const candidates = findProtonCandidatesList(
      steamContext.steamRoot,
      steamContext.libraryRoot
    );
    const hasTool = candidates.some(
      (candidate) => path.resolve(candidate.protonPath) === normalizedWinePath
    );

    if (!hasTool) {
      return {
        valid: false,
        error:
          "Game executable's Steam installation does not match the specified Proton runtime.",
      };
    }

    return { valid: true };
  }

  // 3. CrossOver runtime
  if (isCrossOverRuntimePath(normalizedWinePath)) {
    const crossoverBottle =
      createCrossOverBottleFromGamePath(normalizedGamePath) ??
      resolveCrossOverBottle(normalizedGamePath);

    if (!crossoverBottle || !isPathInside(normalizedGamePath, crossoverBottle.path)) {
      return {
        valid: false,
        error:
          "Game executable is not located within a CrossOver bottle for the specified CrossOver runtime. Select the game inside the CrossOver bottle.",
      };
    }

    return { valid: true };
  }

  // 4. Plain Wine or custom Wine runtime
  const winePrefix = inferWinePrefixFromPath(normalizedGamePath);

  if (!winePrefix) {
    return {
      valid: false,
      error:
        "Game executable is not located within a valid Wine prefix (drive_c) for the specified plain Wine runtime.",
    };
  }

  return { valid: true };
}

export function detectGamePathForWineRuntime(winePath?: string | null): string | null {
  if (process.platform === "win32") {
    const steamPath = detectSteamGamePath();
    return steamPath !== "null" ? steamPath : null;
  }

  if (!winePath) {
    return null;
  }

  const normalizedWinePath = path.resolve(winePath);

  // 1. NotProton or Proton
  if (isNotProtonRuntimePath(normalizedWinePath) || isProtonRuntimePath(normalizedWinePath)) {
    const candidatesToCheck: string[] = [];
    const toolDir = path.dirname(normalizedWinePath);
    const parentDir = path.dirname(toolDir);
    if (path.basename(parentDir) === "compatibilitytools.d") {
      const steamRoot = path.dirname(parentDir);
      for (const lib of readSteamLibraryFolders(steamRoot)) {
        candidatesToCheck.push(
          path.join(lib, "steamapps", "common", "NieRAutomata", "NieRAutomata.exe")
        );
      }
    }

    for (const lib of getSteamLibraries()) {
      candidatesToCheck.push(
        path.join(lib, "steamapps", "common", "NieRAutomata", "NieRAutomata.exe")
      );
    }

    for (const candidate of candidatesToCheck) {
      if (existsSync(candidate)) {
        const resolved = path.resolve(candidate);
        if (verifyGameInWineRuntime(resolved, normalizedWinePath).valid) {
          return resolved;
        }
      }
    }

    return null;
  }

  // 2. CrossOver runtime
  if (isCrossOverRuntimePath(normalizedWinePath)) {
    for (const bottle of listCrossOverBottles()) {
      const candidates = [
        ...getCrossOverNierGamePathCandidates(bottle.path),
        path.join(bottle.path, "drive_c", "Games", "NieRAutomata", "NieRAutomata.exe"),
        path.join(bottle.path, "drive_c", "NieRAutomata", "NieRAutomata.exe"),
      ];
      for (const candidate of candidates) {
        if (existsSync(candidate)) {
          const resolved = path.resolve(candidate);
          if (verifyGameInWineRuntime(resolved, normalizedWinePath).valid) {
            return resolved;
          }
        }
      }
    }

    return null;
  }

  // 3. Plain Wine runtime
  const prefixes = [process.env.WINEPREFIX, path.join(os.homedir(), ".wine")].filter(
    (p): p is string => Boolean(p) && existsSync(p)
  );

  for (const prefix of prefixes) {
    const candidates = [
      path.join(
        prefix,
        "drive_c",
        "Program Files (x86)",
        "Steam",
        "steamapps",
        "common",
        "NieRAutomata",
        "NieRAutomata.exe"
      ),
      path.join(
        prefix,
        "drive_c",
        "Program Files",
        "Steam",
        "steamapps",
        "common",
        "NieRAutomata",
        "NieRAutomata.exe"
      ),
      path.join(prefix, "drive_c", "Games", "NieRAutomata", "NieRAutomata.exe"),
      path.join(prefix, "drive_c", "NieRAutomata", "NieRAutomata.exe"),
    ];
    for (const candidate of candidates) {
      if (existsSync(candidate)) {
        const resolved = path.resolve(candidate);
        if (verifyGameInWineRuntime(resolved, normalizedWinePath).valid) {
          return resolved;
        }
      }
    }
  }

  return null;
}
