import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";

export async function runGame(launcherExePath: string, gameExePath: string): Promise<void> {
  const launcherPath = path.resolve(launcherExePath);
  const gamePath = path.dirname(gameExePath);

  if (!existsSync(launcherPath)) {
    console.error(`launcher not found at: ${launcherExePath}`);
    return;
  }

  const args = ["--nier-path", gamePath];

  console.log(`Running: ${launcherPath} with args:`, args);

  const child = spawn(launcherPath, args, {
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
