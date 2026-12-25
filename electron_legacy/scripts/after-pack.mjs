import { spawnSync } from "node:child_process";
import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { getReleaseProfileByChannel } from "./release-profiles.mjs";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const sparkleFrameworkSource = path.join(rootDir, "native", "sparkle", "vendor", "Sparkle.framework");
const generateKeysPath = path.join(rootDir, "native", "sparkle", "vendor", "bin", "generate_keys");

const releaseChannel = process.env.APP_RELEASE_CHANNEL;
const releaseProfile = getReleaseProfileByChannel(releaseChannel, "mac");
const isNexusBuild = releaseProfile?.distribution === "nexus";
const nexusModsSource = path.join(rootDir, "build", "nexus-mods");

const sparkleAppcastBaseUrl = releaseProfile?.updateUrl;
const archNames = new Map([
  [0, "ia32"],
  [1, "x64"],
  [2, "armv7l"],
  [3, "arm64"],
  [4, "universal"]
]);

function run(command, args) {
  const result = spawnSync(command, args, {
    cwd: rootDir,
    stdio: "inherit"
  });

  if (result.status !== 0) {
    throw new Error(`${command} ${args.join(" ")} failed`);
  }
}

function setPlistValue(infoPlistPath, key, type, value) {
  spawnSync("/usr/libexec/PlistBuddy", ["-c", `Delete :${key}`, infoPlistPath], {
    cwd: rootDir,
    stdio: "ignore"
  });
  run("/usr/libexec/PlistBuddy", ["-c", `Add :${key} ${type} ${value}`, infoPlistPath]);
}

function getArchName(context) {
  if (typeof context.arch === "string") {
    return context.arch;
  }

  return archNames.get(context.arch) ?? String(context.arch);
}

function getSparkleAppcastUrl(context) {
  const archName = getArchName(context);
  const appcastFileName = archName === "arm64" ? "appcast-arm64.xml" : "appcast.xml";

  return new URL(appcastFileName, sparkleAppcastBaseUrl).toString();
}

function getPublicEdKeyFromKeychain() {
  const result = spawnSync(generateKeysPath, ["-p"], {
    cwd: rootDir,
    encoding: "utf8"
  });

  if (result.status !== 0) {
    const stderr = result.stderr?.trim();
    const detail = stderr ? `\n${stderr}` : "";

    throw new Error(`Sparkle public EdDSA key was not found in the macOS Keychain. Run \`npm run sparkle:keys\` once on this Mac, then rebuild.${detail}`);
  }

  const publicEdKey = result.stdout.trim();

  if (!publicEdKey) {
    throw new Error("Sparkle public EdDSA key lookup returned an empty key. Run `npm run sparkle:keys` once on this Mac, then rebuild.");
  }

  return publicEdKey;
}

async function copyNexusModsBundle(context) {
  const manifestPath = path.join(nexusModsSource, "bundled-manifest.json");
  const rawManifest = await fs.readFile(manifestPath, "utf8");
  const parsed = JSON.parse(rawManifest);

  for (const item of Object.values(parsed.items ?? {})) {
    await fs.access(path.join(nexusModsSource, item.file));
  }

  const resourcesDir =
    context.electronPlatformName === "darwin"
      ? path.join(
          context.appOutDir,
          `${context.packager.appInfo.productFilename}.app`,
          "Contents",
          "Resources"
        )
      : path.join(context.appOutDir, "resources");
  const targetDir = path.join(resourcesDir, "nexus-mods");

  await fs.rm(targetDir, { recursive: true, force: true });
  await fs.mkdir(resourcesDir, { recursive: true });
  await fs.cp(nexusModsSource, targetDir, { recursive: true });
  await fs.rm(path.join(resourcesDir, "app-update.yml"), { force: true });

  if (context.electronPlatformName === "win32") {
    const unusedPaths = [
      path.join(resourcesDir, "icons-beta"),
      path.join(resourcesDir, "icons-dev"),
      path.join(resourcesDir, "icons", "mac"),
      path.join(resourcesDir, "icons", "dmg-installer-background.png"),
      path.join(resourcesDir, "nams-icons", "mac"),
      path.join(resourcesDir, "nams-icons", "dmg-installer-background.png"),
    ];
    for (const unusedPath of unusedPaths) {
      await fs.rm(unusedPath, { recursive: true, force: true });
    }
  }

  console.log(`[Nexus Bundle] Copied bundled mods into ${targetDir}`);
}

async function main(context) {
  if (isNexusBuild) {
    await copyNexusModsBundle(context);
    return;
  }

  if (context.electronPlatformName !== "darwin") {
    return;
  }

  const appContentsDir = path.join(context.appOutDir, `${context.packager.appInfo.productFilename}.app`, "Contents");
  const frameworksDir = path.join(appContentsDir, "Frameworks");
  const sparkleFrameworkTarget = path.join(frameworksDir, "Sparkle.framework");
  const infoPlistPath = path.join(appContentsDir, "Info.plist");

  await fs.access(sparkleFrameworkSource);
  await fs.access(generateKeysPath);
  await fs.mkdir(frameworksDir, { recursive: true });
  await fs.rm(sparkleFrameworkTarget, { recursive: true, force: true });
  await fs.cp(sparkleFrameworkSource, sparkleFrameworkTarget, {
    recursive: true,
    verbatimSymlinks: true
  });

  const sparkleAppcastUrl = getSparkleAppcastUrl(context);
  const publicEdKey = getPublicEdKeyFromKeychain();

  setPlistValue(infoPlistPath, "SUFeedURL", "string", sparkleAppcastUrl);
  setPlistValue(infoPlistPath, "SUPublicEDKey", "string", publicEdKey);
  setPlistValue(infoPlistPath, "SUEnableAutomaticChecks", "bool", "true");
  setPlistValue(infoPlistPath, "SUAllowsAutomaticUpdates", "bool", "false");
  setPlistValue(infoPlistPath, "SUAutomaticallyUpdate", "bool", "false");

  console.log(`[Sparkle] Copied Sparkle.framework and configured Info.plist for ${getArchName(context)} using ${sparkleAppcastUrl}.`);
}

export default main;
