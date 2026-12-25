import type { EnvironmentInfo } from "@shared/environment";
import type { NexusBundledManifest } from "@shared/nexusBundle";
import { UpdateInfo, UpdateProgress, UpdateStatus } from "@shared/updater";

export {};

declare global {
  interface Window {
    electronAPI: {
      currentWindowLabel: string;
      openAuthWindow: (
        flow?: "sign-in" | "sign-in-discord" | "sign-out" | "re-auth"
      ) => Promise<unknown>;
      openUpdateSplash: () => Promise<void>;
      showMainWindow: () => Promise<void>;
      invoke: (command: string, payload?: Record<string, unknown>) => Promise<unknown>;
      on: (channel: string, listener: (payload: unknown) => void) => () => void;
      once: (channel: string, listener: (payload: unknown) => void) => void;
      emit: (channel: string, payload?: unknown) => Promise<void>;
      getVersion: () => Promise<string>;
      getEnvironmentInfo: () => Promise<EnvironmentInfo>;
      getOsType: () => Promise<"windows" | "macos" | "linux">;
      appDataRoot: () => Promise<string>;
      resolvePath: (...segments: string[]) => Promise<string>;
      homeDir: () => Promise<string>;
      openDialog: (options: unknown) => Promise<string | string[] | null>;
      openExternal: (target: string) => Promise<void>;
      relaunch: () => Promise<void>;
      exit: () => Promise<void>;
      fsExists: (target: string) => Promise<boolean>;
      fsRename: (oldPath: string, newPath: string) => Promise<void>;
      fsReadText: (target: string) => Promise<string>;
      fsWriteText: (target: string, data: string) => Promise<void>;
      fsWriteBinary: (target: string, data: number[]) => Promise<void>;
      fsMkdir: (target: string) => Promise<void>;
      fsRemove: (target: string) => Promise<void>;
      fsExtractZip: (zipPath: string, target: string) => Promise<void>;
      fsDownloadFile: (
        downloadId: string,
        url: string,
        target: string,
        init?: { cache?: string; headers?: Record<string, string>; method?: string }
      ) => Promise<void>;
      nexusGetBundledManifest: () => Promise<NexusBundledManifest | null>;
      nexusInstallBundledFile: (manifestId: string, targetPath: string) => Promise<void>;
      createWindow: (label: string, options?: { url?: string }) => Promise<string>;
      getAllWindowLabels: () => Promise<string[]>;
      windowAction: <T = void>(label: string, action: string, ...args: unknown[]) => Promise<T>;
    };
    updater: {
      onStatus: (cb: (status: UpdateStatus, data?: UpdateInfo | string) => void) => () => void;
      onProgress: (cb: (progress: UpdateProgress) => void) => () => void;
      checkUpdate: () => void;
      download: () => void;
      install: () => void;
      openStore: (targetUrl?: string, fallbackUrl?: string) => void;
    };
  }
}
