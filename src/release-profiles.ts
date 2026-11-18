export interface ReleaseProfile {
  channel: string;
  platform: string;
  appId: string;
  productName: string;
  appDataDirectory: string;
  electronAppDataDirectory: string;
  updateUrl: string;
  artifactPrefix: string;
  iconDirectory: string;
}

export const getAppPlatform = () => {
  return process.platform === "win32" ? "win" : process.platform === "darwin" ? "mac" : "linux";
};

const profiles: ReleaseProfile[] = [
  {
    channel: "stable",
    platform: getAppPlatform(),
    appId: "yorha.continuum.app",
    productName: "YoRHa Continuum",
    appDataDirectory: "yorha-continuum-app",
    electronAppDataDirectory: "yorha-continuum-app-core",
    updateUrl: "https://gitlab.yasupa.de/nams/releases/-/raw/v4/launcher-updates/",
    artifactPrefix: "yorha-continuum",
    iconDirectory: "icons",
  },
  {
    channel: "beta",
    platform: getAppPlatform(),
    appId: "yorha.continuum.beta",
    productName: "YoRHa Continuum Beta",
    appDataDirectory: "yorha-continuum-app-beta",
    electronAppDataDirectory: "yorha-continuum-app-beta-core",
    updateUrl: "https://gitlab.yasupa.de/nams/releases/-/raw/v4/launcher-updates-beta/",
    artifactPrefix: "yorha-continuum-beta",
    iconDirectory: "icons-beta",
  },
];

export const getReleaseProfileByChannel = (channel: string) =>
  profiles.find((p) => p.channel === channel);

export const currentReleaseProfile: ReleaseProfile = process.env.APP_RELEASE_PROFILE
  ? JSON.parse(process.env.APP_RELEASE_PROFILE)
  : profiles[0];
