import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, rmSync } from "node:fs";
import path from "node:path";

import { getAppPlatform, getReleaseProfileByChannel } from "./release-profiles.mjs";

const packageJson = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));
const appVersion = packageJson.version;

const [channel] = process.argv.slice(2);
const platform = getAppPlatform();

if (!channel) {
  throw new Error("Usage: npm run dist:release -- <channel>");
}

const releaseProfile = getReleaseProfileByChannel(channel, platform);
if (!releaseProfile) {
  throw new Error(`Unknown release channel: ${channel}`);
}

const isNexusBuild = releaseProfile.distribution === "nexus";
const nexusAppVersion =
  process.env.NEXUS_APP_VERSION?.trim() ||
  releaseProfile.nexusMods?.version?.trim() ||
  appVersion;
const effectiveAppVersion = isNexusBuild ? nexusAppVersion : appVersion;
const effectiveReleaseProfile =
  isNexusBuild && releaseProfile.nexusMods
    ? {
        ...releaseProfile,
        nexusMods: {
          ...releaseProfile.nexusMods,
          version: effectiveAppVersion,
        },
      }
    : releaseProfile;
const npmCommand = platform === "win" ? "npm.cmd" : "npm";
const electronBuilderCli = "node_modules/electron-builder/out/cli/cli.js";
const environment = {
  ...process.env,
  APP_RELEASE_CHANNEL: effectiveReleaseProfile.channel,
  APP_RELEASE_PLATFORM: platform,
  APP_RELEASE_PROFILE: JSON.stringify(effectiveReleaseProfile),
  APP_VERSION: effectiveAppVersion,
  ...(isNexusBuild ? { NEXUS_APP_VERSION: effectiveAppVersion } : {}),
};

if (isNexusBuild) {
  run(npmCommand, ["run", "prepare:nexus-mods"]);
}

run(npmCommand, ["run", "build"]);

if (platform === "mac" && !isNexusBuild) {
  run(npmCommand, ["run", "prepare:sparkle"]);
  run(npmCommand, ["run", "build:sparkle"]);
}

const targets =
  platform === "win"
    ? isNexusBuild
      ? ["--win", "dir"]
      : ["--win", "nsis"]
    : platform === "mac"
      ? ["--mac"]
      // Flatpak is disabled until the project goes open-source: ["--linux", "AppImage", "flatpak", "deb", "rpm", "snap"]
      : ["--linux", "AppImage", "deb", "rpm", "snap"];
const artifactName = isNexusBuild
  ? `${releaseProfile.artifactPrefix}_${platform}_${effectiveAppVersion}_\${arch}.\${ext}`
  : `${releaseProfile.artifactPrefix}_${platform}_\${version}_\${arch}.\${ext}`;
const nexusRevisionMatch = isNexusBuild ? effectiveAppVersion.match(/^\d+\.\d+\.\d+\.(\d+)$/) : null;
const buildVersionOptions = nexusRevisionMatch
  ? [
      `--config.buildVersion=${effectiveAppVersion}`,
      `--config.buildNumber=${nexusRevisionMatch[1]}`,
    ]
  : [];
const iconDirectory = `build/${releaseProfile.iconDirectory}`;
const platformArtifactOptions =
  platform === "win"
    ? isNexusBuild
      ? []
      : [`--config.nsis.artifactName=${artifactName}`]
    : platform === "mac"
      ? [`--config.mac.artifactName=${artifactName}`]
      : [`--config.linux.artifactName=${artifactName}`];
const publishOptions = isNexusBuild
  ? []
  : ["--config.publish.provider=generic", `--config.publish.url=${releaseProfile.updateUrl}`];

run(process.execPath, [
  electronBuilderCli,
  ...targets,
  "--publish",
  "never",
  `-c.extraMetadata.desktopName=${releaseProfile.appId}`,
  `--config.directories.output=releases/${releaseProfile.channel}/${effectiveAppVersion}`,
  `--config.appId=${releaseProfile.appId}`,
  `--config.productName=${releaseProfile.productName}`,
  `--config.artifactName=${artifactName}`,
  ...buildVersionOptions,
  ...publishOptions,
  ...platformArtifactOptions,
  ...iconConfiguration(platform, iconDirectory, isNexusBuild),
  ...(releaseProfile.channel !== "stable" && !isNexusBuild
    ? [`--config.nsis.guid=${guidFor(releaseProfile.appId)}`]
    : []),
]);

if (!isNexusBuild) {
  if (platform === "mac") {
    run(npmCommand, ["run", "sparkle:appcast"]);
  } else {
    run(npmCommand, ["run", "update:latest-yaml"]);
  }
} else {
  const releaseOutputDir = path.join(
    process.cwd(),
    "releases",
    releaseProfile.channel,
    effectiveAppVersion
  );
  for (const updateMetadataFile of ["latest.yml", "latest-linux.yml", "latest-mac.yml"]) {
    rmSync(path.join(releaseOutputDir, updateMetadataFile), { force: true });
  }
}

function run(command, args) {
  const options = {
    cwd: process.cwd(),
    env: environment,
    stdio: "inherit",
  };

  // npm.cmd is a Windows command shim. Node 26 no longer permits spawning it
  // directly, so invoke cmd.exe explicitly and quote every argument.
  const result =
    platform === "win" && command !== process.execPath
      ? spawnSync(process.env.ComSpec ?? "cmd.exe", ["/d", "/s", "/c", formatWindowsCommand(command, args)], options)
      : spawnSync(command, args, options);

  if (result.status !== 0) {
    throw new Error(`${command} ${args.join(" ")} failed.`);
  }
}

function formatWindowsCommand(command, args) {
  return [command, ...args]
    .map((value) => (/\s/.test(value) ? `"${value.replace(/"/g, '\\"')}"` : value))
    .join(" ");
}

function guidFor(value) {
  const bytes = Buffer.from(createHash("sha1").update(value).digest().subarray(0, 16));
  bytes[6] = (bytes[6] & 0x0f) | 0x50;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  const hex = bytes.toString("hex");
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

function iconConfiguration(platform, iconDirectory, isNexusBuild = false) {
  const iconSvg = `${iconDirectory}/icon.svg`;

  if (platform === "win") {
    if (isNexusBuild) {
      return [`--config.win.icon=${iconSvg}`];
    }

    const icon = `${iconDirectory}/win/icon.ico`;

    return [
      `--config.win.icon=${iconSvg}`,
      `--config.nsis.installerIcon=${icon}`,
      `--config.nsis.uninstallerIcon=${icon}`,
      `--config.nsis.installerSidebar=${iconDirectory}/installer-sidebar-image.bmp`,
      `--config.nsis.uninstallerSidebar=${iconDirectory}/installer-sidebar-image.bmp`,
    ];
  }

  if (platform === "mac") {
    return [`--config.mac.icon=${iconSvg}`];
  }

  return [`--config.linux.icon=${iconSvg}`];
}
