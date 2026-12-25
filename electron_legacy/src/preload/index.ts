import type { EnvironmentInfo } from "@shared/environment";
import type { UpdateProgress, UpdateStatus } from "@shared/updater";
import { contextBridge, ipcRenderer, webFrame } from "electron";

const RENDERER_LOG_CHANNEL = "__yorha-renderer-log";

function getCurrentWindowLabel(): string {
  const labelPrefix = "--window-label=";
  const labelArgument = process.argv.find((argument) => argument.startsWith(labelPrefix));

  return labelArgument?.slice(labelPrefix.length) || "main";
}

const currentWindowLabel = getCurrentWindowLabel();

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
  const rendererLogger = globalThis.__yorhaRendererLogger;
  const maxLogDepth = 6;
  const maxLogKeys = 100;

  if (globalThis[installedKey]) {
    return;
  }

  Object.defineProperty(globalThis, installedKey, {
    value: true
  });

  const serializeValue = (value, seen, depth) => {
    if (
      value === null ||
      value === undefined ||
      typeof value === "string" ||
      typeof value === "number" ||
      typeof value === "boolean"
    ) {
      return value;
    }

    if (typeof value === "bigint") {
      return { __yorhaLogType: "bigint", value: value.toString() };
    }

    if (typeof value === "symbol" || typeof value === "function") {
      return { __yorhaLogType: typeof value, value: value.toString() };
    }

    if (value instanceof Error) {
      return {
        __yorhaLogType: "error",
        name: value.name,
        message: value.message,
        stack: value.stack
      };
    }

    if (value instanceof Date) {
      return { __yorhaLogType: "date", value: value.toISOString() };
    }

    if (value instanceof RegExp) {
      return { __yorhaLogType: "regexp", value: value.toString() };
    }

    if (typeof Element !== "undefined" && value instanceof Element) {
      return { __yorhaLogType: "dom", value: value.outerHTML || value.nodeName };
    }

    if (typeof Node !== "undefined" && value instanceof Node) {
      return { __yorhaLogType: "dom", value: value.nodeName };
    }

    if (typeof value !== "object") {
      return String(value);
    }

    if (seen.has(value)) {
      return { __yorhaLogType: "circular", value: "[Circular]" };
    }

    if (depth >= maxLogDepth) {
      return { __yorhaLogType: "truncated", value: Object.prototype.toString.call(value) };
    }

    seen.add(value);

    try {
      if (Array.isArray(value)) {
        return value.map((nestedValue) => serializeValue(nestedValue, seen, depth + 1));
      }

      if (value instanceof Map) {
        return {
          __yorhaLogType: "map",
          entries: Array.from(value.entries()).map(([entryKey, entryValue]) => [
            serializeValue(entryKey, seen, depth + 1),
            serializeValue(entryValue, seen, depth + 1)
          ])
        };
      }

      if (value instanceof Set) {
        return {
          __yorhaLogType: "set",
          values: Array.from(value.values()).map((nestedValue) => serializeValue(nestedValue, seen, depth + 1))
        };
      }

      const keys = Object.keys(value);
      const serialized = {};

      for (const key of keys.slice(0, maxLogKeys)) {
        try {
          serialized[key] = serializeValue(value[key], seen, depth + 1);
        } catch (error) {
          serialized[key] = {
            __yorhaLogType: "unavailable",
            value: error instanceof Error ? error.message : String(error)
          };
        }
      }

      if (keys.length > maxLogKeys) {
        serialized.__truncatedKeys = keys.length - maxLogKeys;
      }

      return serialized;
    } catch (error) {
      return {
        __yorhaLogType: "unavailable",
        value: error instanceof Error ? error.message : String(error)
      };
    } finally {
      seen.delete(value);
    }
  };

  const getWindowLabel = () => ${JSON.stringify(currentWindowLabel)};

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

  const sendRendererLog = (level, data, callSite) => {
    if (!rendererLogger || typeof rendererLogger.send !== "function") {
      return;
    }

    try {
      rendererLogger.send({
        level,
        file: callSite && callSite.file,
        line: callSite && callSite.line,
        data: data.map((value) => serializeValue(value, new WeakSet(), 0))
      });
    } catch {
      // Logging should never change app behavior.
    }
  };

  const formatLogPrefix = (level, callSite) => {
    const timestamp = new Date().toISOString();
    const windowLabel = getWindowLabel();
    const location = callSite && callSite.file
      ? "[" + callSite.file + (callSite.line ? ":" + callSite.line : "") + "]"
      : "";
    const metadata = [
      location,
      windowLabel ? "[" + windowLabel + "]" : "",
    ].filter(Boolean).join(" ");
    return [
      "[" + timestamp + "]",
      "[" + level + "]",
      metadata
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

  const writeConsoleLogLine = (original, level, data, callSite) => {
    const prefix = formatLogPrefix(level, callSite);
    const parts = prefix.match(/^(\\[[^\\]]+\\] )(\\[(DEBUG|INFO|WARN|ERROR)\\])(.*)$/);

    if (!parts) {
      original(prefix, ...data);
      return;
    }

    const format = "%c" +
      escapeConsoleFormatText(parts[1]) +
      "%c" +
      escapeConsoleFormatText(parts[2]) +
      "%c" +
      escapeConsoleFormatText(parts[4] + (data.length > 0 ? " " : ""));
    const styles = [
      defaultConsoleStyle,
      consoleLevelStyles[parts[3]] || defaultConsoleStyle,
      defaultConsoleStyle
    ];

    if (typeof data[0] === "string") {
      original(format + data[0], ...styles, ...data.slice(1));
      return;
    }

    original(format, ...styles, ...data);
  };

  for (const method of Object.keys(consoleLevels)) {
    const original = console[method].bind(console);

    console[method] = (...data) => {
      const level = consoleLevels[method];
      const callSite = getCallSite();

      if (data.length === 1 && typeof data[0] === "string" && formattedLogLinePattern.test(data[0])) {
        sendRendererLog(level, data, callSite);
        writeFormattedLogLine(original, data[0]);
        return;
      }

      sendRendererLog(level, data, callSite);
      writeConsoleLogLine(original, level, data, callSite);
    };
  }
})();
`;

contextBridge.exposeInMainWorld("APP_RELEASE_PLATFORM", __APP_RELEASE_PLATFORM__);
contextBridge.exposeInMainWorld("APP_RELEASE_CHANNEL", __APP_RELEASE_CHANNEL__);
contextBridge.exposeInMainWorld("APP_RELEASE_PROFILE", JSON.parse(__APP_RELEASE_PROFILE__));
contextBridge.exposeInMainWorld("APP_VERSION", __APP_VERSION__);

contextBridge.exposeInMainWorld("__yorhaRendererLogger", {
  send: (payload: unknown) => ipcRenderer.send(RENDERER_LOG_CHANNEL, payload),
});

void webFrame.executeJavaScript(rendererConsoleFormatter).catch((error) => {
  console.error("[Logging] Failed to install renderer console formatter", error);
});

contextBridge.exposeInMainWorld("electronAPI", {
  currentWindowLabel,
  openAuthWindow: (flow?: "sign-in" | "sign-in-discord" | "sign-out" | "re-auth") =>
    ipcRenderer.invoke("window:open-auth", flow),
  openUpdateSplash: () => ipcRenderer.invoke("window:open-update-splash"),
  showMainWindow: () => ipcRenderer.invoke("window:show-main"),
  invoke: (command: string, payload?: Record<string, unknown>) =>
    ipcRenderer.invoke("invoke", command, payload ?? {}),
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
  appDataRoot: () => ipcRenderer.invoke("path:appDataRoot"),
  resolvePath: (...segments: string[]) => ipcRenderer.invoke("path:resolve", ...segments),
  homeDir: () => ipcRenderer.invoke("path:homeDir"),
  openDialog: (options: unknown) => ipcRenderer.invoke("dialog:open", options),
  openExternal: (target: string) => ipcRenderer.invoke("shell:open", target),
  relaunch: () => ipcRenderer.invoke("process:relaunch"),
  exit: () => ipcRenderer.invoke("process:exit"),
  fsExists: (target: string) => ipcRenderer.invoke("fs:exists", target),
  fsRename: (oldPath: string, newPath: string) => ipcRenderer.invoke("fs:rename", oldPath, newPath),
  fsReadText: (target: string) => ipcRenderer.invoke("fs:readTextFile", target),
  fsWriteText: (target: string, data: string) =>
    ipcRenderer.invoke("fs:writeTextFile", target, data),
  fsWriteBinary: (target: string, data: number[]) =>
    ipcRenderer.invoke("fs:writeFile", target, data),
  fsMkdir: (target: string) => ipcRenderer.invoke("fs:mkdir", target),
  fsRemove: (target: string) => ipcRenderer.invoke("fs:remove", target),
  fsExtractZip: (zipPath: string, target: string) =>
    ipcRenderer.invoke("fs:extractZip", zipPath, target),
  fsDownloadFile: (
    downloadId: string,
    url: string,
    target: string,
    init?: { cache?: string; headers?: Record<string, string>; method?: string }
  ) => ipcRenderer.invoke("fs:downloadFile", downloadId, url, target, init),
  nexusGetBundledManifest: () => ipcRenderer.invoke("nexus:getBundledManifest"),
  nexusInstallBundledFile: (manifestId: string, targetPath: string) =>
    ipcRenderer.invoke("nexus:installBundledFile", manifestId, targetPath),
  createWindow: (label: string, options?: { url?: string }) =>
    ipcRenderer.invoke("window:create", label, options ?? {}),
  getAllWindowLabels: () => ipcRenderer.invoke("window:getAll"),
  windowAction: (label: string, action: string, ...args: unknown[]) =>
    ipcRenderer.invoke(`window:${action}`, label, ...args),
});

contextBridge.exposeInMainWorld("updater", {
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
  checkUpdate: () => ipcRenderer.send("updater:check-update"),
  download: () => ipcRenderer.send("updater:start-update-download"),
  install: () => ipcRenderer.send("updater:install-update"),
  openStore: (targetUrl?: string, fallbackUrl?: string) =>
    ipcRenderer.send("updater:open-store", targetUrl, fallbackUrl),
});
