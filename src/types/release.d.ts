import type { ReleaseProfile } from "@/renderer/release-profiles";

declare global {
  type AppReleasePlatform = "win" | "mac" | "linux";
  type AppReleaseChannel = "stable" | "beta" | "dev" | (string & {});

  /**
   * Platform identifier defined at compile time by electron-vite.
   */
  const __APP_RELEASE_PLATFORM__: AppReleasePlatform;

  /**
   * Platform identifier exposed at runtime to renderer via preload contextBridge.
   */
  const APP_RELEASE_PLATFORM: AppReleasePlatform;

  /**
   * Release channel defined at compile time by electron-vite.
   */
  const __APP_RELEASE_CHANNEL__: AppReleaseChannel;

  /**
   * Release channel exposed at runtime to renderer via preload contextBridge.
   */
  const APP_RELEASE_CHANNEL: AppReleaseChannel;

  /**
   * Release profile JSON string defined at compile time by electron-vite.
   */
  const __APP_RELEASE_PROFILE__: string;

  /**
   * Release profile object exposed at runtime to renderer via preload contextBridge.
   */
  const APP_RELEASE_PROFILE: ReleaseProfile;

  interface Window {
    __APP_RELEASE_PLATFORM__: AppReleasePlatform;
    APP_RELEASE_PLATFORM: AppReleasePlatform;
    __APP_RELEASE_CHANNEL__: AppReleaseChannel;
    APP_RELEASE_CHANNEL: AppReleaseChannel;
    __APP_RELEASE_PROFILE__: string;
    APP_RELEASE_PROFILE: ReleaseProfile;
  }
}

export type { AppReleaseChannel, AppReleasePlatform };
