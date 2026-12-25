import os from "node:os";
import path from "node:path";

import { app } from "electron";

export function getAppDataRoot(): string {
  if (process.platform === "win32") {
    return app.getPath("appData");
  }

  const home = os.homedir();

  if (process.platform === "darwin") {
    return path.join(home, "Library", "Application Support");
  }

  return path.join(home, ".local", "share");
}
