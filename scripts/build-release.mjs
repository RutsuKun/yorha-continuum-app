import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";

import { resolveReleaseProfile } from "./release-profile.mjs";

const [channel, platform] = process.argv.slice(2);

if (!channel || !platform || !["win", "mac", "linux"].includes(platform)) {
  throw new Error("Usage: npm run dist:release -- <channel> <win|mac|linux>");
}

const profile = resolveReleaseProfile({ channel, platform });
const npmCommand = process.platform === "win32" ? "npm.cmd" : "npm";
const npxCommand = process.platform === "win32" ? "npx.cmd" : "npx";
const environment = {
  ...process.env,
  NAO_RELEASE_CHANNEL: profile.channel,
  NAO_RELEASE_PLATFORM: profile.platform,
  NAO_RELEASE_PROFILE: JSON.stringify(profile),
};

run(npmCommand, ["run", "build"]);

if (platform === "mac") {
  run(npmCommand, ["run", "prepare:sparkle"]);
  run(npmCommand, ["run", "build:sparkle"]);
}

const targets =
  platform === "win"
    ? ["--win", "nsis"]
    : platform === "mac"
      ? ["--mac"]
      : ["--linux", "AppImage", "deb", "rpm", "snap"];

run(npxCommand, [
  "electron-builder",
  ...targets,
  "--publish",
  "never",
  `--config.appId=${profile.appId}`,
  `--config.productName=${profile.productName}`,
  `--config.artifactName=${profile.artifactPrefix}_\${version}_\${arch}.\${ext}`,
  `--config.nsis.guid=${guidFor(profile.appId)}`,
]);

if (platform === "mac") {
  run(npmCommand, ["run", "sparkle:appcast"]);
}

function run(command, args) {
  const result = spawnSync(command, args, { cwd: process.cwd(), env: environment, stdio: "inherit" });

  if (result.status !== 0) {
    throw new Error(`${command} ${args.join(" ")} failed.`);
  }
}

function guidFor(value) {
  const bytes = Buffer.from(createHash("sha1").update(value).digest().subarray(0, 16));
  bytes[6] = (bytes[6] & 0x0f) | 0x50;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  const hex = bytes.toString("hex");
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}
