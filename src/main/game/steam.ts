import { existsSync } from "node:fs";

const STEAM_GAME_PATH_CANDIDATES = [
  "C:\\Program Files (x86)\\Steam\\steamapps\\common\\NieRAutomata\\NieRAutomata.exe",
  "C:\\Program Files\\Steam\\steamapps\\common\\NieRAutomata\\NieRAutomata.exe"
];

export async function detectSteamGamePath(): Promise<string> {
  if (process.platform !== "win32") {
    return "null";
  }

  return STEAM_GAME_PATH_CANDIDATES.find((candidate) => existsSync(candidate)) ?? "null";
}
