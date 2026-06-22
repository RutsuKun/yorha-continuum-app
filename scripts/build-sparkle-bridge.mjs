import fs from "node:fs/promises";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const sourcePath = path.join(rootDir, "native", "sparkle", "sparkle_bridge.mm");
const outputDir = path.join(rootDir, "dist", "native");
const outputPath = path.join(outputDir, "sparkle.node");
const nodeIncludeDir = path.join(path.dirname(process.execPath), "..", "include", "node");

async function main() {
  if (process.platform !== "darwin") {
    console.log("[Sparkle] Skipping native bridge build on non-macOS host.");
    return;
  }

  await fs.access(path.join(nodeIncludeDir, "node_api.h")).catch(() => {
    throw new Error(`Node headers were not found at ${nodeIncludeDir}`);
  });

  await fs.mkdir(outputDir, { recursive: true });

  const args = [
    "-dynamiclib",
    "-fobjc-arc",
    "-std=c++17",
    "-DNAPI_VERSION=8",
    "-arch",
    "arm64",
    "-arch",
    "x86_64",
    "-I",
    nodeIncludeDir,
    sourcePath,
    "-framework",
    "AppKit",
    "-framework",
    "Foundation",
    "-undefined",
    "dynamic_lookup",
    "-o",
    outputPath
  ];

  console.log("[Sparkle] Building native bridge...");
  const result = spawnSync("clang++", args, {
    cwd: rootDir,
    stdio: "inherit"
  });

  if (result.status !== 0) {
    throw new Error("Could not build the Sparkle native bridge.");
  }

  console.log(`[Sparkle] Built ${path.relative(rootDir, outputPath)}.`);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
