import { getCurrentWindowLabel, isElectron } from "./runtime";
import { WebviewWindow } from "./webviewWindow";

export const core = {
  isTauri: () => isElectron(),
  convertFileSrc: (src: string) => src,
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

export const webviewWindow = {
  getCurrentWebviewWindow: () => new WebviewWindow(getCurrentWindowLabel()),
  getByLabel: (label: string) =>  new WebviewWindow(label),
  getAllWebviewWindows: async () => {
    if (!isElectron()) return [];
    const labels = await window.electronAPI.getAllWindowLabels();
    return labels.map((label) => new WebviewWindow(label));
  },
  WebviewWindow
};
