#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const projectRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const parentRoot = path.resolve(projectRoot, "..");

function resolveGenerateKeysPath() {
  const candidates = [
    "scripts/.sparkle-vendor/bin/generate_keys",
    "packaging/.sparkle-vendor/bin/generate_keys",
    "packaging/macos/.sparkle-vendor/bin/generate_keys",
    "native/sparkle/vendor/bin/generate_keys",
  ];
  for (const rel of candidates) {
    const inProject = path.join(projectRoot, rel);
    if (fs.existsSync(inProject)) return inProject;
    if (parentRoot !== projectRoot) {
      const inParent = path.join(parentRoot, rel);
      if (fs.existsSync(inParent)) return inParent;
    }
  }
  return null;
}

function main() {
  if (process.platform !== "darwin") {
    console.log("[Sparkle] Sparkle keys must be generated on macOS.");
    return;
  }

  const generateKeysPath = resolveGenerateKeysPath();
  if (!generateKeysPath) {
    throw new Error(
      "Sparkle tools are missing (generate_keys not found in scripts/.sparkle-vendor, packaging/.sparkle-vendor, or native/sparkle/vendor). Run a macOS release build once to download Sparkle first."
    );
  }

  const result = spawnSync(generateKeysPath, process.argv.slice(2), {
    cwd: projectRoot,
    stdio: "inherit",
  });

  if (result.status !== 0) {
    throw new Error("Sparkle key generation failed.");
  }
}

try {
  main();
} catch (error) {
  console.error(error.message ?? error);
  process.exit(1);
}
