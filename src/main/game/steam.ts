import { existsSync } from "node:fs";
import path from "node:path";
import { getSteamLibraries } from "./steamPaths";

const NIER_AUTOMATA_APP_ID = "524220";
const NIER_AUTOMATA_EXE = path.join("steamapps", "common", "NieRAutomata", "NieRAutomata.exe");

const WINDOWS_STEAM_GAME_PATH_CANDIDATES = [
  "C:\\Program Files (x86)\\Steam\\steamapps\\common\\NieRAutomata\\NieRAutomata.exe",
  "C:\\Program Files\\Steam\\steamapps\\common\\NieRAutomata\\NieRAutomata.exe",
];

export async function detectSteamGamePath(): Promise<string> {
  const candidates = [
    ...WINDOWS_STEAM_GAME_PATH_CANDIDATES,
    ...getSteamLibraries().flatMap((library) => [
      path.join(library, NIER_AUTOMATA_EXE),
      path.join(
        library,
        "steamapps",
        "compatdata",
        NIER_AUTOMATA_APP_ID,
        "pfx",
        "drive_c",
        "Program Files (x86)",
        "Steam",
        "steamapps",
        "common",
        "NieRAutomata",
        "NieRAutomata.exe"
      ),
    ]),
  ];

  return candidates.find((candidate) => existsSync(candidate)) ?? "null";
}
