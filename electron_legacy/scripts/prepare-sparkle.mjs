import { spawnSync } from "node:child_process";
import { createWriteStream } from "node:fs";
import fs from "node:fs/promises";
import https from "node:https";
import path from "node:path";
import { fileURLToPath } from "node:url";

const SPARKLE_VERSION = "2.10.1";
const SPARKLE_ARCHIVE_URL = `https://github.com/sparkle-project/Sparkle/releases/download/${SPARKLE_VERSION}/Sparkle-${SPARKLE_VERSION}.tar.xz`;

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const vendorDir = path.join(rootDir, "native", "sparkle", "vendor");
const frameworkDir = path.join(vendorDir, "Sparkle.framework");
const frameworkInfoPlistPath = path.join(frameworkDir, "Resources", "Info.plist");
const generateAppcastPath = path.join(vendorDir, "bin", "generate_appcast");

function getInstalledSparkleVersion() {
  const result = spawnSync(
    "/usr/libexec/PlistBuddy",
    ["-c", "Print :CFBundleShortVersionString", frameworkInfoPlistPath],
    { encoding: "utf8" }
  );

  if (result.status !== 0) {
    return null;
  }

  return result.stdout.trim() || null;
}

async function exists(target) {
  try {
    await fs.access(target);
    return true;
  } catch {
    return false;
  }
}

async function download(url, target) {
  await fs.mkdir(path.dirname(target), { recursive: true });

  await new Promise((resolve, reject) => {
    const request = https.get(url, (response) => {
      if (response.statusCode && response.statusCode >= 300 && response.statusCode < 400 && response.headers.location) {
        response.resume();
        download(new URL(response.headers.location, url).toString(), target).then(resolve, reject);
        return;
      }

      if (response.statusCode !== 200) {
        response.resume();
        reject(new Error(`Download failed with HTTP ${response.statusCode}: ${url}`));
        return;
      }

      const file = createWriteStream(target);
      response.pipe(file);
      file.on("finish", () => file.close(resolve));
      file.on("error", reject);
    });

    request.on("error", reject);
  });
}

async function main() {
  if (process.platform !== "darwin") {
    console.log("[Sparkle] Skipping Sparkle preparation on non-macOS host.");
    return;
  }

  if ((await exists(frameworkDir)) && (await exists(generateAppcastPath))) {
    const installedVersion = getInstalledSparkleVersion();

    if (installedVersion === SPARKLE_VERSION) {
      console.log(`[Sparkle] Sparkle ${SPARKLE_VERSION} is already prepared.`);
      return;
    }

    console.log(
      `[Sparkle] Updating vendored Sparkle (${installedVersion ?? "unknown"} -> ${SPARKLE_VERSION})...`
    );
  }

  await fs.mkdir(vendorDir, { recursive: true });

  const tempDir = await fs.mkdtemp(path.join(vendorDir, ".tmp-"));
  const archivePath = path.join(tempDir, `Sparkle-${SPARKLE_VERSION}.tar.xz`);

  try {
    console.log(`[Sparkle] Downloading Sparkle ${SPARKLE_VERSION}...`);
    await download(SPARKLE_ARCHIVE_URL, archivePath);

    console.log("[Sparkle] Extracting distribution...");
    const tar = spawnSync("tar", ["-xJf", archivePath, "-C", tempDir], { stdio: "inherit" });

    if (tar.status !== 0) {
      throw new Error("Could not extract Sparkle distribution archive.");
    }

    await fs.rm(frameworkDir, { recursive: true, force: true });
    await fs.rm(path.join(vendorDir, "bin"), { recursive: true, force: true });
    await fs.cp(path.join(tempDir, "Sparkle.framework"), frameworkDir, {
      recursive: true,
      verbatimSymlinks: true
    });
    await fs.cp(path.join(tempDir, "bin"), path.join(vendorDir, "bin"), {
      recursive: true,
      verbatimSymlinks: true
    });

    console.log(`[Sparkle] Prepared Sparkle ${SPARKLE_VERSION}.`);
  } finally {
    await fs.rm(tempDir, { recursive: true, force: true });
  }
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
