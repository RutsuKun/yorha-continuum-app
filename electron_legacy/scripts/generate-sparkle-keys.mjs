import { spawnSync } from "node:child_process";
import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const generateKeysPath = path.join(rootDir, "native", "sparkle", "vendor", "bin", "generate_keys");

async function main() {
  if (process.platform !== "darwin") {
    console.log("[Sparkle] Sparkle keys must be generated on macOS.");
    return;
  }

  await fs.access(generateKeysPath).catch(() => {
    throw new Error("Sparkle tools are missing. Run `npm run prepare:sparkle` first.");
  });

  const result = spawnSync(generateKeysPath, [], {
    cwd: rootDir,
    stdio: "inherit"
  });

  if (result.status !== 0) {
    throw new Error("Sparkle key generation failed.");
  }
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
