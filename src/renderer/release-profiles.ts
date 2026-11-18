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
  // @ts-ignore
  return APP_RELEASE_PLATFORM ?? null;
};

const profiles: ReleaseProfile[] = profileDefinitions;

export const getReleaseProfileByChannel = (channel: string) =>
  profiles.find((p) => p.channel === channel);

// @ts-ignore
export const currentReleaseProfile: ReleaseProfile = APP_RELEASE_PROFILE ? APP_RELEASE_PROFILE : profiles[0];
