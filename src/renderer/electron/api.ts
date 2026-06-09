import { getCurrentWindowLabel, isElectron } from "./runtime";
import { ElectronWindow } from "./windows";

export const core = {
  isElectron,
  invoke: (command: string, payload?: Record<string, unknown>) => {
    if (!isElectron()) return Promise.resolve(null);
    return window.electronAPI.invoke(command, payload);
  }
};

export const app = {
  getVersion: async (): Promise<string> => {
    if (!isElectron()) return "0.0.0";
    return window.electronAPI.getVersion();
  }
};

export const appWindow = {
  openAuthWindow: async (): Promise<unknown> => {
    if (!isElectron()) null
    return window.electronAPI.openAuthWindow();
  }
};

export const windows = {
  getCurrentWindow: () => new ElectronWindow(getCurrentWindowLabel()),
  getByLabel: (label: string) =>  new ElectronWindow(label),
  getAllWindows: async () => {
    if (!isElectron()) return [];
    const labels = await window.electronAPI.getAllWindowLabels();
    return labels.map((label) => new ElectronWindow(label));
  },
  ElectronWindow
};
