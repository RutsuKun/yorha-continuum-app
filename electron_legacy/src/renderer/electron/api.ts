import type { EnvironmentInfo } from "@shared/environment";

import { getCurrentWindowLabel, isElectron } from "./runtime";
import { ElectronWindow } from "./windows";

export const core = {
  isElectron,
  invoke: (command: string, payload?: Record<string, unknown>) => {
    if (!isElectron()) return Promise.resolve(null);
    return window.electronAPI.invoke(command, payload);
  },
};

export const app = {
  getVersion: async (): Promise<string> => {
    if (typeof APP_VERSION !== "undefined") return APP_VERSION;
    if (!isElectron()) return "0.0.0";
    return window.electronAPI.getVersion();
  },
  getEnvironmentInfo: async (): Promise<EnvironmentInfo | null> => {
    if (!isElectron()) return null;
    return window.electronAPI.getEnvironmentInfo();
  },
};

export const appWindow = {
  openAuthWindow: async (
    flow?: "sign-in" | "sign-in-discord" | "sign-out" | "re-auth"
  ): Promise<unknown> => {
    if (!isElectron()) return null;
    return window.electronAPI.openAuthWindow(flow);
  },
  openUpdateSplash: async (): Promise<void> => {
    if (!isElectron()) return;
    return window.electronAPI.openUpdateSplash();
  },
  showMainWindow: async (): Promise<void> => {
    if (!isElectron()) return;
    return window.electronAPI.showMainWindow();
  },
};

export const windows = {
  getCurrentWindow: () => new ElectronWindow(getCurrentWindowLabel()),
  getByLabel: (label: string) => new ElectronWindow(label),
  getAllWindows: async () => {
    if (!isElectron()) return [];
    const labels = await window.electronAPI.getAllWindowLabels();
    return labels.map((label) => new ElectronWindow(label));
  },
  ElectronWindow,
};
