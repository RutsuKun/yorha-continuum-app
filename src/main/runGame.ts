import { spawn } from "child_process";
import { existsSync } from "fs";
import * as path from "path";

export async function runGame(
    launcherExePath: string,
    gameExePath: string
): Promise<void> {
    const launcherPath = path.resolve(launcherExePath);
    const gamePath = path.dirname(gameExePath);

    const appdata = process.env.APPDATA;
    if (!appdata) {
        console.error("APPDATA cannot be read");
        return;
    }

    if (!existsSync(launcherPath)) {
        console.error(`launcher not found at: ${launcherExePath}`);
        return;
    }

    const args = [
        "--nier-path",
        gamePath
    ];

    console.log(`Running: ${launcherPath} with args:`, args);

    const child = spawn(launcherPath, args, {
        windowsHide: true, // odpowiednik creation_flags(0x08000000)
        detached: true,
        stdio: "ignore",
    });

    child.unref();

    child.on("error", (err) => {
        console.error("launcher run error:", err);
    });

    console.log(`launcher running (pid ${child.pid})`);
}