import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const MANIFESTS_URL = "http://releases.yasupa.de/manifests.json";
const BUNDLED_MOD_IDS = ["nams-launcher", "nao-pvp", "nao-yorha-protocol"];

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const outputDir = path.join(rootDir, "build", "nexus-mods");

function withCacheBuster(url) {
  const parsed = new URL(url);
  parsed.searchParams.set("_t", Date.now().toString());
  return parsed.toString();
}

async function fetchJson(url) {
  const response = await fetch(withCacheBuster(url), { cache: "no-store" });
  if (!response.ok) {
    throw new Error(`Failed to fetch ${url}: ${response.status} ${response.statusText}`);
  }
  return response.json();
}

async function downloadToFile(url, targetPath) {
  const response = await fetch(withCacheBuster(url), { cache: "no-store" });
  if (!response.ok) {
    throw new Error(`Failed to download ${url}: ${response.status} ${response.statusText}`);
  }

  const buffer = Buffer.from(await response.arrayBuffer());
  if (buffer.length === 0) {
    throw new Error(`Downloaded empty file from ${url}`);
  }

  await fs.writeFile(targetPath, buffer);
  return buffer.length;
}

async function main() {
  console.log(`[Nexus Bundle] Fetching manifests from ${MANIFESTS_URL}...`);
  const manifests = await fetchJson(MANIFESTS_URL);

  if (!Array.isArray(manifests)) {
    throw new Error("Invalid manifests.json response: expected an array");
  }

  await fs.rm(outputDir, { recursive: true, force: true });
  await fs.mkdir(outputDir, { recursive: true });

  const items = {};

  for (const manifestId of BUNDLED_MOD_IDS) {
    const manifest = manifests.find((entry) => entry.id === manifestId);
    if (!manifest) {
      throw new Error(`Required manifest "${manifestId}" was not found in manifests.json`);
    }

    let releaseUrl;
    let downloadUrl;
    let variationId = null;

    if (manifest.type === "launcher") {
      releaseUrl = manifest.release;
      downloadUrl = manifest.url;
    } else if (manifest.type === "mod") {
      const variation =
        manifest.variations?.find((candidate) => candidate.default) ?? manifest.variations?.[0];
      if (!variation) {
        throw new Error(`No variation found for mod "${manifestId}"`);
      }
      variationId = variation.id;
      releaseUrl = variation.release;
      downloadUrl = variation.url;
    } else {
      throw new Error(`Unsupported bundled manifest type "${manifest.type}" for "${manifestId}"`);
    }

    if (!manifest.file || !releaseUrl || !downloadUrl) {
      throw new Error(`Incomplete manifest entry for "${manifestId}"`);
    }

    const fileName = path.basename(manifest.file);
    const targetPath = path.join(outputDir, fileName);

    console.log(`[Nexus Bundle] Fetching release metadata for ${manifestId}...`);
    const release = await fetchJson(releaseUrl);

    console.log(`[Nexus Bundle] Downloading ${fileName} from ${downloadUrl}...`);
    const bytes = await downloadToFile(downloadUrl, targetPath);

    items[manifestId] = {
      id: manifestId,
      type: manifest.type,
      file: fileName,
      variationId,
      release,
    };

    console.log(
      `[Nexus Bundle] Bundled ${manifestId} -> ${fileName} (v${release.version}, ${bytes} bytes)`
    );
  }

  const bundledManifest = {
    generatedAt: new Date().toISOString(),
    items,
  };

  await fs.writeFile(
    path.join(outputDir, "bundled-manifest.json"),
    `${JSON.stringify(bundledManifest, null, 2)}\n`,
    "utf8"
  );

  console.log(`[Nexus Bundle] Prepared ${Object.keys(items).length} bundled files in ${outputDir}`);
}

main().catch((error) => {
  console.error("[Nexus Bundle] Preparation failed:", error);
  process.exit(1);
});
