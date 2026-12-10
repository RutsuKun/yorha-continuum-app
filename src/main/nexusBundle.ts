import { existsSync } from "node:fs";
import fs from "node:fs/promises";
import path from "node:path";

import type { NexusBundledManifest } from "@shared/nexusBundle";
import { app } from "electron";

import { isNexusModsBuild } from "./utils";

let cachedBundledManifest: NexusBundledManifest | null = null;

function getBundledModsDirectory(): string {
  const basePath = app.isPackaged ? process.resourcesPath : path.join(app.getAppPath(), "build");
  return path.join(basePath, "nexus-mods");
}

export async function getNexusBundledManifest(): Promise<NexusBundledManifest | null> {
  if (!isNexusModsBuild) {
    return null;
  }

  if (cachedBundledManifest) {
    return cachedBundledManifest;
  }

  const manifestPath = path.join(getBundledModsDirectory(), "bundled-manifest.json");
  if (!existsSync(manifestPath)) {
    console.error(`[Nexus Bundle] Bundled manifest not found at ${manifestPath}`);
    return null;
  }

  const raw = await fs.readFile(manifestPath, "utf8");
  cachedBundledManifest = JSON.parse(raw) as NexusBundledManifest;
  return cachedBundledManifest;
}

export async function installNexusBundledFile(
  manifestId: string,
  targetPath: string
): Promise<void> {
  if (!isNexusModsBuild) {
    throw new Error("Bundled mod installation is only available in Nexus Mods builds.");
  }

  const manifest = await getNexusBundledManifest();
  const item = manifest?.items?.[manifestId];

  if (!item) {
    throw new Error(`No bundled file is available for "${manifestId}".`);
  }

  const safeFileName = path.basename(item.file);
  if (safeFileName !== item.file) {
    throw new Error(`Invalid bundled file name for "${manifestId}".`);
  }

  const sourcePath = path.join(getBundledModsDirectory(), safeFileName);
  if (!existsSync(sourcePath)) {
    throw new Error(`Bundled file "${safeFileName}" is missing from application resources.`);
  }

  await fs.mkdir(path.dirname(targetPath), { recursive: true });
  await fs.copyFile(sourcePath, targetPath);
}
