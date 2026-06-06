import { existsSync, readFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";

const NIER_AUTOMATA_APP_ID = "524220";
const NIER_AUTOMATA_EXE = path.join("steamapps", "common", "NieRAutomata", "NieRAutomata.exe");

const WINDOWS_STEAM_GAME_PATH_CANDIDATES = [
  "C:\\Program Files (x86)\\Steam\\steamapps\\common\\NieRAutomata\\NieRAutomata.exe",
  "C:\\Program Files\\Steam\\steamapps\\common\\NieRAutomata\\NieRAutomata.exe"
];

export async function detectSteamGamePath(): Promise<string> {
  if (process.platform === "win32") {
    return WINDOWS_STEAM_GAME_PATH_CANDIDATES.find((candidate) => existsSync(candidate)) ?? "null";
  }

  const candidates = getSteamLibraries()
    .flatMap((library) => [
      path.join(library, NIER_AUTOMATA_EXE),
      path.join(library, "steamapps", "compatdata", NIER_AUTOMATA_APP_ID, "pfx", "drive_c", "Program Files (x86)", "Steam", "steamapps", "common", "NieRAutomata", "NieRAutomata.exe")
    ]);

  return candidates.find((candidate) => existsSync(candidate)) ?? "null";
}

function getSteamLibraries(): string[] {
  const roots = getSteamRootCandidates().filter((candidate) => existsSync(candidate));
  const libraries = new Set<string>();

  for (const root of roots) {
    libraries.add(root);

    for (const library of readSteamLibraryFolders(root)) {
      libraries.add(library);
    }
  }

  return [...libraries];
}

function getSteamRootCandidates(): string[] {
  const home = os.homedir();

  if (process.platform === "darwin") {
    return [
      path.join(home, "Library", "Application Support", "Steam"),
      path.join(home, "Library", "Application Support", "CrossOver", "Bottles", "Steam", "drive_c", "Program Files (x86)", "Steam")
    ];
  }

  return [
    path.join(home, ".steam", "steam"),
    path.join(home, ".local", "share", "Steam"),
    path.join(home, ".var", "app", "com.valvesoftware.Steam", ".local", "share", "Steam")
  ];
}

function readSteamLibraryFolders(steamRoot: string): string[] {
  const libraryFoldersPath = path.join(steamRoot, "steamapps", "libraryfolders.vdf");
  if (!existsSync(libraryFoldersPath)) {
    return [];
  }

  try {
    const vdf = readFileSync(libraryFoldersPath, "utf8");
    const libraries: string[] = [];
    const regex = /"path"\s+"([^"]+)"/g;
    let match: RegExpExecArray | null;

    while ((match = regex.exec(vdf)) !== null) {
      libraries.push(match[1].replace(/\\\\/g, "\\"));
    }

    return libraries;
  } catch {
    return [];
  }
}
