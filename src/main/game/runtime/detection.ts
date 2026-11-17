import { existsSync } from "node:fs";
import os from "node:os";
import path from "node:path";

import {
  createCrossOverBottleFromGamePath,
  findCrossOverWine,
  resolveCrossOverBottle,
} from "./crossover";
import { findOnPath } from "./fileSystem";
import {
  findNotProtonPath,
  findProtonPath,
  getProtonCompatDataPath,
  inferSteamContext,
} from "./steamRuntime";
import type { WineRuntimeInfo } from "./types";
import { inferWinePrefixFromPath, isCrossOverPrefix } from "./winePaths";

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

  const gamePath = gameExePath ? path.resolve(gameExePath) : null;
  const envProtonPath = process.env.NAO_PROTON_PATH;
  if (envProtonPath && existsSync(envProtonPath)) {
    return {
      path: envProtonPath,
      label: "Proton",
      source: "NAO_PROTON_PATH",
    };
  }

  const envNotProtonPath = process.env.NAO_NOTPROTON_PATH;
  if (envNotProtonPath && existsSync(envNotProtonPath)) {
    return {
      path: envNotProtonPath,
      label: "NotProton",
      source: "NAO_NOTPROTON_PATH",
    };
  }

  const envWineCommand = process.env.NAO_WINE_COMMAND;
  if (envWineCommand) {
    return {
      path: envWineCommand,
      label: "Wine",
      source: "NAO_WINE_COMMAND",
    };
  }

  if (gamePath) {
    const winePrefix = inferWinePrefixFromPath(gamePath);
    const isCrossOverBottle = winePrefix ? isCrossOverPrefix(winePrefix) : false;

    if (isCrossOverBottle) {
      const crossoverWine = winePath ?? findCrossOverWine();
      const crossoverBottle = createCrossOverBottleFromGamePath(gamePath);
      if (crossoverWine && crossoverBottle) {
        return {
          path: crossoverWine,
          label: `CrossOver Wine (${crossoverBottle.name})`,
          source: "CrossOver",
        };
      }
    }

    const steamContext = inferSteamContext(gamePath);
    const notProtonPath = steamContext
      ? findNotProtonPath(steamContext.steamRoot, steamContext.compatDataPath)
      : null;
    if (notProtonPath) {
      return {
        path: notProtonPath,
        label: "NotProton",
        source: "NotProton",
      };
    }

    const protonPath = steamContext
      ? findProtonPath(steamContext.steamRoot, steamContext.libraryRoot)
      : null;
    if (protonPath) {
      return {
        path: protonPath,
        label: "Proton",
        source: "Steam",
      };
    }
  }

  const crossoverWine = findCrossOverWine();
  const crossoverBottle = gamePath && crossoverWine ? resolveCrossOverBottle(gamePath) : null;
  if (crossoverWine && crossoverBottle) {
    return {
      path: crossoverWine,
      label: `CrossOver Wine (${crossoverBottle.name})`,
      source: "CrossOver",
    };
  }

  const wine = findOnPath(["wine64", "wine"]);
  if (wine) {
    return {
      path: wine,
      label: "Wine",
      source: "PATH",
    };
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
