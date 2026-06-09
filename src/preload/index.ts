import { contextBridge, ipcRenderer } from "electron";
import type { EnvironmentInfo } from "@shared/environment";
import type { UpdateProgress, UpdateStatus } from "@shared/updater";

contextBridge.exposeInMainWorld("electronAPI", {
  openAuthWindow: () => ipcRenderer.invoke("window:open-auth"),
  invoke: (command: string, payload?: Record<string, unknown>) => ipcRenderer.invoke("invoke", command, payload ?? {}),
  on: (channel: string, listener: (payload: unknown) => void) => {
    const handler = (_event: unknown, payload: unknown) => listener(payload);
    ipcRenderer.on(`${channel}`, handler);
    return () => ipcRenderer.removeListener(`${channel}`, handler);
  },
  once: (channel: string, listener: (payload: unknown) => void) => {
    ipcRenderer.once(`event:${channel}`, (_event, payload) => listener(payload));
  },
  emit: (channel: string, payload?: unknown) => ipcRenderer.invoke("event:emit", channel, payload),
  getVersion: () => ipcRenderer.invoke("app:getVersion"),
  getEnvironmentInfo: (): Promise<EnvironmentInfo> => ipcRenderer.invoke("app:getEnvironmentInfo"),
  getOsType: () => ipcRenderer.invoke("os:type"),
  resolvePath: (...segments: string[]) => ipcRenderer.invoke("path:resolve", ...segments),
  homeDir: () => ipcRenderer.invoke("path:homeDir"),
  openDialog: (options: unknown) => ipcRenderer.invoke("dialog:open", options),
  openExternal: (target: string) => ipcRenderer.invoke("shell:open", target),
  relaunch: () => ipcRenderer.invoke("process:relaunch"),
  exit: () => ipcRenderer.invoke("process:exit"),
  fsExists: (target: string) => ipcRenderer.invoke("fs:exists", target),
  fsRename: (oldPath: string, newPath: string) => ipcRenderer.invoke("fs:rename", oldPath, newPath),
  fsReadText: (target: string) => ipcRenderer.invoke("fs:readTextFile", target),
  fsWriteText: (target: string, data: string) => ipcRenderer.invoke("fs:writeTextFile", target, data),
  fsWriteBinary: (target: string, data: number[]) => ipcRenderer.invoke("fs:writeFile", target, data),
  fsMkdir: (target: string) => ipcRenderer.invoke("fs:mkdir", target),
  fsRemove: (target: string) => ipcRenderer.invoke("fs:remove", target),
  fsDownloadFile: (
    downloadId: string,
    url: string,
    target: string,
    init?: { cache?: string; headers?: Record<string, string>; method?: string }
  ) => ipcRenderer.invoke("fs:downloadFile", downloadId, url, target, init),
  createWindow: (label: string, options?: { url?: string }) => ipcRenderer.invoke("window:create", label, options ?? {}),
  getAllWindowLabels: () => ipcRenderer.invoke("window:getAll"),
  windowAction: (label: string, action: string, ...args: unknown[]) => ipcRenderer.invoke(`window:${action}`, label, ...args)
});

contextBridge.exposeInMainWorld('updater', {
  onStatus: (cb: (status: UpdateStatus, data?: any) => void) => {
    const handler = (_event: unknown, status: UpdateStatus, data?: any) => cb(status, data);
    ipcRenderer.on("updater:update-status", handler);
    return () => ipcRenderer.removeListener("updater:update-status", handler);
  },
  onProgress: (cb: (progress: UpdateProgress) => void) => {
    const handler = (_event: unknown, progress: UpdateProgress) => cb(progress);
    ipcRenderer.on("updater:update-progress", handler);
    return () => ipcRenderer.removeListener("updater:update-progress", handler);
  },
  checkUpdate: () => ipcRenderer.send('updater:check-update'),
  download: () => ipcRenderer.send('updater:start-update-download'),
  install: () => ipcRenderer.send('updater:install-update'),
});
