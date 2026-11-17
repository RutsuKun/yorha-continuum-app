const UPDATE_ROOT = "https://gitlab.yasupa.de/nams/releases/-/raw/v4/launcher-updates/";

export function resolveReleaseProfile({ channel = "stable", platform = process.platform } = {}) {
  const normalizedChannel = channel.toLowerCase().replace(/[^a-z0-9-]/g, "-");
  const normalizedPlatform = platform.toLowerCase();

  if (!normalizedChannel || !normalizedPlatform) {
    throw new Error("A release channel and platform are required.");
  }

  const isStable = normalizedChannel === "stable";
  const suffix = isStable ? "" : `-${normalizedChannel}`;
  const updatePath = isStable ? "" : `${normalizedChannel}/${normalizedPlatform}/`;

  return {
    channel: normalizedChannel,
    platform: normalizedPlatform,
    appId: `yorha.continuum${isStable ? ".app" : `.${normalizedChannel}`}`,
    productName: `YoRHa Continuum${isStable ? "" : ` ${toDisplayName(normalizedChannel)}`}`,
    appDataDirectory: `yorha-continuum-app${suffix}`,
    updateUrl: new URL(updatePath, UPDATE_ROOT).toString(),
    artifactPrefix: `yorha-continuum${suffix}_${normalizedPlatform}`,
  };
}

function toDisplayName(value) {
  return value.replace(/(^|-)([a-z0-9])/g, (_match, separator, character) =>
    `${separator}${character.toUpperCase()}`
  );
}
