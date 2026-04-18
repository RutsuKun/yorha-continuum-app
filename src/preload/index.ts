import { contextBridge, ipcRenderer } from "electron";

contextBridge.exposeInMainWorld("electronAPI", {
  openAuthWindow: () => ipcRenderer.invoke("window:open-auth"),
  invoke: (command: string, payload?: Record<string, unknown>) => ipcRenderer.invoke("invoke", command, payload ?? {}),
  on: (channel: string, listener: (payload: unknown) => void) => {
    const handler = (_event: unknown, payload: unknown) => listener(payload);
    ipcRenderer.on(`event:${channel}`, handler);
    return () => ipcRenderer.removeListener(`event:${channel}`, handler);
  },
  once: (channel: string, listener: (payload: unknown) => void) => {
    ipcRenderer.once(`event:${channel}`, (_event, payload) => listener(payload));
  },
  emit: (channel: string, payload?: unknown) => ipcRenderer.invoke("event:emit", channel, payload),
  getVersion: () => ipcRenderer.invoke("app:getVersion"),
  getOsType: () => ipcRenderer.invoke("os:type"),
  resolvePath: (...segments: string[]) => ipcRenderer.invoke("path:resolve", ...segments),
  homeDir: () => ipcRenderer.invoke("path:homeDir"),
  openDialog: (options: unknown) => ipcRenderer.invoke("dialog:open", options),
  openExternal: (target: string) => ipcRenderer.invoke("shell:open", target),
  relaunch: () => ipcRenderer.invoke("process:relaunch"),
  exit: () => ipcRenderer.invoke("process:exit"),
  fsExists: (target: string) => ipcRenderer.invoke("fs:exists", target),
  fsReadText: (target: string) => ipcRenderer.invoke("fs:readTextFile", target),
  fsWriteText: (target: string, data: string) => ipcRenderer.invoke("fs:writeTextFile", target, data),
  fsWriteBinary: (target: string, data: number[]) => ipcRenderer.invoke("fs:writeFile", target, data),
  fsMkdir: (target: string) => ipcRenderer.invoke("fs:mkdir", target),
  fsRemove: (target: string) => ipcRenderer.invoke("fs:remove", target),
  createWindow: (label: string, options?: { url?: string }) => ipcRenderer.invoke("window:create", label, options ?? {}),
  getAllWindowLabels: () => ipcRenderer.invoke("window:getAll"),
  windowAction: (label: string, action: string, ...args: unknown[]) => ipcRenderer.invoke(`window:${action}`, label, ...args)
});
