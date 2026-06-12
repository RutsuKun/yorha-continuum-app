import { contextBridge, ipcRenderer, webFrame } from "electron";
import type { EnvironmentInfo } from "@shared/environment";
import type { UpdateProgress, UpdateStatus } from "@shared/updater";

const rendererConsoleFormatter = `
(() => {
  const installedKey = "__yorhaConsoleFormatterInstalled";
  const formattedLogLinePattern = /^\\[\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z\\] \\[(?:DEBUG|INFO|WARN|ERROR)\\](?:\\s|$)/;
  const consoleLevels = {
    debug: "DEBUG",
    log: "INFO",
    info: "INFO",
    warn: "WARN",
    error: "ERROR"
  };
  const consoleLevelStyles = {
    DEBUG: "color: #8b949e; font-weight: 700;",
    INFO: "color: #2f81f7; font-weight: 700;",
    WARN: "color: #d29922; font-weight: 700;",
    ERROR: "color: #f85149; font-weight: 700;"
  };
  const defaultConsoleStyle = "color: inherit; font-weight: inherit;";

  if (globalThis[installedKey]) {
    return;
  }

  Object.defineProperty(globalThis, installedKey, {
    value: true
  });

  const formatValue = (value, seen) => {
    if (typeof value === "string") {
      return value;
    }

    if (value instanceof Error) {
      return value.stack || value.message;
    }

    if (value === undefined) {
      return "undefined";
    }

    if (typeof value === "bigint") {
      return value.toString() + "n";
    }

    if (typeof value === "symbol") {
      return value.toString();
    }

    if (value === null || typeof value !== "object") {
      return String(value);
    }

    try {
      return JSON.stringify(value, (_key, nestedValue) => {
        if (typeof nestedValue === "bigint") {
          return nestedValue.toString() + "n";
        }

        if (nestedValue instanceof Error) {
          return nestedValue.stack || nestedValue.message;
        }

        if (nestedValue && typeof nestedValue === "object") {
          if (seen.has(nestedValue)) {
            return "[Circular]";
          }

          seen.add(nestedValue);
        }

        return nestedValue;
      });
    } catch {
      return String(value);
    }
  };

  const getWindowLabel = () => {
    try {
      return new URLSearchParams(globalThis.location.search).get("windowLabel");
    } catch {
      return null;
    }
  };

  const normalizeSourcePath = (source) => {
    try {
      const url = new URL(source);

      if (url.protocol === "file:") {
        return decodeURIComponent(url.pathname).replace(/^\\/([A-Za-z]:\\/)/, "$1");
      }

      if (url.protocol === "http:" || url.protocol === "https:" || url.protocol === "app:" || url.protocol === "webpack:") {
        return decodeURIComponent(url.pathname).replace(/^\\/+/g, "");
      }
    } catch {
      // Fall through to plain path cleanup.
    }

    return source.replace(/[?#].*$/, "");
  };

  const parseStackCallSite = (line) => {
    let location = line.trim().replace(/^at\\s+/, "");
    const parenthesizedLocation = location.match(/\\((.*)\\)$/);

    if (parenthesizedLocation) {
      location = parenthesizedLocation[1];
    }

    if (location.includes("<anonymous>")) {
      return null;
    }

    const match = location.match(/^(.*):(\\d+):(\\d+)$/);

    if (!match) {
      return null;
    }

    return {
      file: normalizeSourcePath(match[1]),
      line: Number(match[2])
    };
  };

  const isInternalStackLine = (line) => (
    line.includes("getCallSite") ||
    line.includes("parseStackCallSite") ||
    line.includes("isInternalStackLine") ||
    line.includes("formatLogLine") ||
    line.includes("writeFormattedLogLine") ||
    line.includes("console.")
  );

  const getCallSite = () => {
    const stack = new Error().stack;

    if (!stack) {
      return null;
    }

    for (const line of stack.split(/\\r?\\n/).slice(1)) {
      if (isInternalStackLine(line)) {
        continue;
      }

      const callSite = parseStackCallSite(line);

      if (callSite) {
        return callSite;
      }
    }

    return null;
  };

  const formatLogLine = (level, data) => {
    const timestamp = new Date().toISOString();
    const windowLabel = getWindowLabel();
    const callSite = getCallSite();
    const location = callSite && callSite.file
      ? callSite.file + (callSite.line ? ":" + callSite.line : "")
      : "";
    const metadata = [
      location,
      windowLabel ? "window=" + JSON.stringify(windowLabel) : "",
    ].filter(Boolean).join(" ");
    const message = data.map((value) => formatValue(value, new WeakSet()))
      .join(" ")
      .replace(/\\r?\\n/g, "\\n    ");

    return [
      "[" + timestamp + "]",
      "[" + level + "]",
      metadata,
      message
    ].filter(Boolean).join(" ");
  };

  const escapeConsoleFormatText = (value) => value.replace(/%/g, "%%");

  const writeFormattedLogLine = (original, line) => {
    const parts = line.match(/^(\\[[^\\]]+\\] )(\\[(DEBUG|INFO|WARN|ERROR)\\])(.*)$/);

    if (!parts) {
      original(line);
      return;
    }

    original(
      "%c" + escapeConsoleFormatText(parts[1]) + "%c" + escapeConsoleFormatText(parts[2]) + "%c" + escapeConsoleFormatText(parts[4]),
      defaultConsoleStyle,
      consoleLevelStyles[parts[3]] || defaultConsoleStyle,
      defaultConsoleStyle
    );
  };

  for (const method of Object.keys(consoleLevels)) {
    const original = console[method].bind(console);

    console[method] = (...data) => {
      if (data.length === 1 && typeof data[0] === "string" && formattedLogLinePattern.test(data[0])) {
        writeFormattedLogLine(original, data[0]);
        return;
      }

      writeFormattedLogLine(original, formatLogLine(consoleLevels[method], data));
    };
  }
})();
`;

void webFrame.executeJavaScript(rendererConsoleFormatter).catch((error) => {
  console.error("[Logging] Failed to install renderer console formatter", error);
});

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
