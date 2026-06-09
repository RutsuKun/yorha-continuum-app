import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";
import { detectWineAppDataPath, syncAppDataToWinePrefix } from "./game/runtime/appData";
import { createWindowsLaunchCommand, createWineLaunchCommand, createWineTaskListCommand } from "./game/runtime/commands";
import { detectWineRuntime } from "./game/runtime/detection";
import type { RuntimeCommand, WineRuntimeInfo } from "./game/runtime/types";

export type { RuntimeCommand, WineRuntimeInfo };
export { createWineTaskListCommand, detectWineAppDataPath, detectWineRuntime };

export async function runGame(launcherExePath: string, gameExePath: string): Promise<void> {
  const launcherPath = path.resolve(launcherExePath);
  const gamePath = path.resolve(gameExePath);
  const gameDir = path.dirname(gamePath);
  const launcherDir = path.dirname(launcherPath);

  if (!existsSync(launcherPath)) {
    throw new Error(`Launcher not found at: ${launcherExePath}`);
  }

  if (!existsSync(gamePath)) {
    throw new Error(`Game executable not found at: ${gameExePath}`);
  }

  const launchCommand = process.platform === "win32"
    ? createWindowsLaunchCommand(launcherPath, gameDir, launcherDir)
    : createWineLaunchCommand(launcherPath, gamePath, gameDir, launcherDir);

  if (process.platform !== "win32") {
    syncAppDataToWinePrefix(launcherDir, launchCommand);
  }

  console.log(`Running via ${launchCommand.label}: ${launchCommand.command} with args:`, launchCommand.args);

  const child = spawn(launchCommand.command, launchCommand.args, {
    cwd: launchCommand.cwd,
    env: launchCommand.env,
    windowsHide: true,
    detached: true,
    stdio: "ignore"
  });

  child.unref();

  child.on("error", (err) => {
    console.error("launcher run error:", err);
  });

  console.log(`launcher running (pid ${child.pid})`);
}
