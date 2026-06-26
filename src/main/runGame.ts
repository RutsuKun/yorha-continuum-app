import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";
import { detectWineAppDataPath, syncAppDataToWinePrefix } from "./game/runtime/appData";
import { createWindowsLaunchCommand, createWineLaunchCommand } from "./game/runtime/commands";
import { detectWineRuntime } from "./game/runtime/detection";
import type { RuntimeCommand, WineRuntimeInfo } from "./game/runtime/types";

export type { RuntimeCommand, WineRuntimeInfo };
export { detectWineAppDataPath, detectWineRuntime };

export async function runGame(
  launcherExePath: string,
  gameExePath: string,
  winePath?: string | null,
  extraLauncherArgs: string[] = []
): Promise<void> {
  const launcherPath = path.resolve(launcherExePath);
  const gamePath = path.resolve(gameExePath);
  const gameDir = path.dirname(gamePath);
  const launcherDir = path.dirname(launcherPath);

  console.log("[RUN GAME] launcherPath: ", [launcherPath]);
  console.log("[RUN GAME] launcherDir: ", [launcherDir]);
  console.log("[RUN GAME] gamePath: ", [gamePath]);
  console.log("[RUN GAME] gameDir: ", [gameDir]);
  console.log("[RUN GAME] winePath: ", [winePath]);
  console.log("[RUN GAME] extraLauncherArgs: ", extraLauncherArgs);

  if (!existsSync(launcherPath)) {
    throw new Error(`Launcher not found at: ${launcherExePath}`);
  }

  if (!existsSync(gamePath)) {
    throw new Error(`Game executable not found at: ${gameExePath}`);
  }

  const launchCommand =
    process.platform === "win32"
      ? createWindowsLaunchCommand(launcherPath, gameDir, launcherDir, extraLauncherArgs)
      : createWineLaunchCommand(
          launcherPath,
          gamePath,
          gameDir,
          launcherDir,
          winePath,
          extraLauncherArgs
        );

  if (process.platform !== "win32") {
    syncAppDataToWinePrefix(launcherDir, launchCommand);
  }

  console.log(
    `[RUN GAME] Running via ${launchCommand.label}: ${launchCommand.command} with cwd: ${launchCommand.cwd} with args:`,
    launchCommand.args
  );

  const child = spawn(launchCommand.command, launchCommand.args, {
    cwd: launchCommand.cwd,
    env: launchCommand.env,
    windowsHide: true,
    detached: true,
    stdio: "ignore",
  });

  child.on("spawn", () => {
    console.log(`launcher running (pid ${child.pid})`);
    child.unref();
  });

  child.on("error", (err) => {
    console.error("launcher run error:", err);
  });
}
