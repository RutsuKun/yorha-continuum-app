import { readFileSync } from "node:fs";

const profiles = JSON.parse(readFileSync(new URL("../release-profiles.json", import.meta.url), "utf8"));

export function getAppPlatform() {
  return process.platform === "win32" ? "win" : process.platform === "darwin" ? "mac" : "linux";
}

export function getReleaseProfileByChannel(channel, platform = getAppPlatform()) {
  const profile = profiles.find((candidate) => candidate.channel === channel);

  if (!profile) {
    return undefined;
  }

  return {
    ...profile,
    updateUrl: profile.updateUrl.replace("{platform}", platform)
  };
}
