import { spawn } from "child_process";
import { existsSync } from "fs";
import * as path from "path";

export async function runGame(
    modLoaderPath: string,
    gameExePath: string
): Promise<void> {
    const gamePath = path.dirname(gameExePath);

    const appdata = process.env.APPDATA;
    if (!appdata) {
        console.error("APPDATA cannot be read");
        return;
    }

    const launchNier = path.join(appdata, "nao-app", "launch_nier.exe");

    if (!existsSync(launchNier)) {
        console.error(`launch_nier.exe not found at: ${launchNier}`);
        return;
    }

    const args = [
        "--modloader-dll",
        modLoaderPath,
        "--nier-exe-path",
        gamePath,
        "--is-launched-via-launcher",
        "true",
    ];

    console.log(`Running: ${launchNier} with args:`, args);

    const child = spawn(launchNier, args, {
        windowsHide: true, // odpowiednik creation_flags(0x08000000)
        detached: true,
        stdio: "ignore",
    });

    child.unref();

    child.on("error", (err) => {
        console.error("launch_nier.exe run error:", err);
    });

    console.log(`launch_nier.exe running (pid ${child.pid})`);
}