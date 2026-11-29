import profileDefinitions from "../../release-profiles.json";

export interface ReleaseProfile {
  channel: string;
  appId: string;
  appName: string;
  productName: string;
  appDataDirectory: string;
  electronAppDataDirectory: string;
  updateUrl: string;
  artifactPrefix: string;
  iconDirectory: string;
}

export const getAppPlatform = () => {
  return APP_RELEASE_PLATFORM ?? null;
};

const platform =
  getAppPlatform() ??
  (process.platform === "win32" ? "win" : process.platform === "darwin" ? "mac" : "linux");
const profiles: ReleaseProfile[] = profileDefinitions.map((p) => ({
  ...p,
  updateUrl: p.updateUrl.replace("{platform}", platform),
}));

export const getReleaseProfileByChannel = (channel: string) =>
  profiles.find((p) => p.channel === channel);

export const currentReleaseProfile: ReleaseProfile = APP_RELEASE_PROFILE
  ? {
      ...APP_RELEASE_PROFILE,
      updateUrl: APP_RELEASE_PROFILE.updateUrl.replace("{platform}", platform),
    }
  : profiles[0];
