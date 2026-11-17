export interface ReleaseProfile {
  channel: string;
  platform: string;
  appId: string;
  productName: string;
  appDataDirectory: string;
  updateUrl: string;
  artifactPrefix: string;
}

const stableProfile: ReleaseProfile = {
  channel: "stable",
  platform: process.platform,
  appId: "yorha.continuum.app",
  productName: "YoRHa Continuum",
  appDataDirectory: "yorha-continuum-app",
  updateUrl: "https://gitlab.yasupa.de/nams/releases/-/raw/v4/launcher-updates/",
  artifactPrefix: "yorha-continuum",
};

export const releaseProfile: ReleaseProfile = JSON.parse(
  process.env.NAO_RELEASE_PROFILE ?? JSON.stringify(stableProfile)
) as ReleaseProfile;
