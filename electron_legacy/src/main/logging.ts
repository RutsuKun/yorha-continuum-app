import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { formatWithOptions } from "node:util";

import type { BrowserWindow } from "electron";
import { app, ipcMain, type IpcMainEvent } from "electron";
import { type RawSourceMap, SourceMapConsumer } from "source-map";

import { getAppDataRoot } from "./appDataRoot";
import { runtimeReleaseProfile } from "./utils";

const LOGS_FOLDER = "logs";
const BACKEND_LOG_FILE = "yorha-continuum-backend.log";
const FRONTEND_LOG_FILE = "yorha-continuum-frontend.log";
const RENDERER_LOG_CHANNEL = "__yorha-renderer-log";
const FORMATTED_LOG_LINE_PATTERN =
  /^(?:%c)?(\[\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z\]\s+)(?:%c)?(\[(?:DEBUG|INFO|WARN|ERROR)\])(?:%c)?([\s\S]*)$/;
const RENDERER_CONSOLE_FORMATTER_STYLES = [
  "color: inherit; font-weight: inherit;",
  "color: #8b949e; font-weight: 700;",
  "color: #2f81f7; font-weight: 700;",
  "color: #d29922; font-weight: 700;",
  "color: #f85149; font-weight: 700;",
];
const ANSI_RESET = "\x1b[0m";
const ANSI_LEVEL_COLORS: Record<LogLevel, string> = {
  debug: "\x1b[90m",
  info: "\x1b[36m",
  warn: "\x1b[33m",
  error: "\x1b[31m",
};

type LogLevel = "debug" | "info" | "warn" | "error";
type ConsoleMethod = "debug" | "log" | "info" | "warn" | "error";
type LogMetadata = Record<string, string | number | undefined>;

interface StackCallSite {
  file: string;
  line: number;
  column: number;
}

interface Logging {
  backendLogPath: string;
  frontendLogPath: string;
  attachRendererLogger: (win: BrowserWindow, label: string) => void;
}

interface RendererLogPayload {
  level?: unknown;
  data?: unknown;
  file?: unknown;
  line?: unknown;
}

const consoleLevels: Record<ConsoleMethod, LogLevel> = {
  debug: "debug",
  log: "info",
  info: "info",
  warn: "warn",
  error: "error",
};

const originalConsole: Record<ConsoleMethod, (...data: unknown[]) => void> = {
  debug: console.debug.bind(console),
  log: console.log.bind(console),
  info: console.info.bind(console),
  warn: console.warn.bind(console),
  error: console.error.bind(console),
};

let consoleLoggerInstalled = false;
let writeErrorReported = false;
const sourceMapConsumers = new Map<string, SourceMapConsumer | null>();

export function initializeLogging(): Logging {
  const logsPath = getLogsPath();
  const backendLogPath = path.join(logsPath, BACKEND_LOG_FILE);
  const frontendLogPath = path.join(logsPath, FRONTEND_LOG_FILE);

  resetLogFile(backendLogPath);
  resetLogFile(frontendLogPath);
  installBackendConsoleLogger(backendLogPath);

  writeLogLine(backendLogPath, "info", ["Backend logging started"]);
  writeLogLine(frontendLogPath, "info", ["Frontend logging started"]);

  return {
    backendLogPath,
    frontendLogPath,
    attachRendererLogger: (win, label) => attachRendererLogger(win, label, frontendLogPath),
  };
}

function getLogsPath(): string {
  return path.join(getAppDataRoot(), runtimeReleaseProfile.appDataDirectory, LOGS_FOLDER);
}

function installBackendConsoleLogger(logPath: string): void {
  if (consoleLoggerInstalled) {
    return;
  }

  consoleLoggerInstalled = true;

  for (const method of Object.keys(consoleLevels) as ConsoleMethod[]) {
    console[method] = (...data: unknown[]) => {
      const level = consoleLevels[method];
      const line = writeLogLine(logPath, level, data, getBackendLogMetadata());

      originalConsole[method](formatConsoleLogLine(line, level));
    };
  }
}

function attachRendererLogger(win: BrowserWindow, label: string, logPath: string): void {
  const webContents = win.webContents;
  const handleRendererLog = (event: IpcMainEvent, payload: RendererLogPayload = {}) => {
    if (event.sender !== webContents) {
      return;
    }

    if (!payload || typeof payload !== "object") {
      return;
    }

    const metadata: LogMetadata = {
      window: label,
      file: typeof payload.file === "string" ? normalizeSourcePath(payload.file) : undefined,
      line: typeof payload.line === "number" ? payload.line : undefined,
    };
    const data = Array.isArray(payload.data) ? payload.data.map(reviveRendererLogValue) : [];

    writeLogLine(logPath, normalizeRendererPayloadLevel(payload.level), data, metadata);
  };

  ipcMain.on(RENDERER_LOG_CHANNEL, handleRendererLog);
  win.once("closed", () => ipcMain.removeListener(RENDERER_LOG_CHANNEL, handleRendererLog));

  win.webContents.on("console-message", ({ level, message, lineNumber, sourceId }) => {
    if (normalizeFormattedLogLine(message)) {
      return;
    }

    writeRendererLogLine(logPath, normalizeRendererLevel(level), message, {
      window: label,
      file: normalizeSourcePath(sourceId),
      line: lineNumber,
    });
  });

  win.webContents.on("render-process-gone", (_event, details) => {
    writeLogLine(logPath, "error", ["Renderer process exited", details], {
      window: label,
    });
  });
}

function writeRendererLogLine(
  logPath: string,
  level: LogLevel,
  message: string,
  metadata: LogMetadata
): string {
  const formattedMessage = normalizeFormattedLogLine(message);

  if (formattedMessage) {
    appendLogLine(logPath, formattedMessage);
    return formattedMessage;
  }

  return writeLogLine(logPath, level, [message], metadata);
}

function normalizeFormattedLogLine(message: string): string | null {
  const match = stripRendererConsoleFormatterStyles(message).match(FORMATTED_LOG_LINE_PATTERN);

  if (!match) {
    return null;
  }

  return `${match[1]}${match[2]}${match[3]}`;
}

function resetLogFile(logPath: string): void {
  try {
    fs.mkdirSync(path.dirname(logPath), { recursive: true });
    fs.writeFileSync(logPath, "", "utf8");
  } catch (error) {
    reportLogWriteError(error);
  }
}

function normalizeRendererLevel(
  level: Electron.WebContentsConsoleMessageEventParams["level"] | number | undefined
): LogLevel {
  if (level === "error" || level === 3) {
    return "error";
  }

  if (level === "warning" || level === 2) {
    return "warn";
  }

  if (level === "debug" || level === 0) {
    return "debug";
  }

  return "info";
}

function normalizeRendererPayloadLevel(level: unknown): LogLevel {
  if (level === "ERROR" || level === "error") {
    return "error";
  }

  if (level === "WARN" || level === "warn") {
    return "warn";
  }

  if (level === "DEBUG" || level === "debug") {
    return "debug";
  }

  return "info";
}

function stripRendererConsoleFormatterStyles(message: string): string {
  let text = message.replace(/%c/g, "");

  for (const style of RENDERER_CONSOLE_FORMATTER_STYLES) {
    text = text.split(style).join("");
  }

  return text.replace(/[ \t]+$/g, "");
}

function reviveRendererLogValue(value: unknown): unknown {
  if (Array.isArray(value)) {
    return value.map(reviveRendererLogValue);
  }

  if (!value || typeof value !== "object") {
    return value;
  }

  const record = value as Record<string, unknown>;
  const type = record.__yorhaLogType;

  if (type === "bigint" && typeof record.value === "string") {
    return `${record.value}n`;
  }

  if (type === "error") {
    const error = new Error(typeof record.message === "string" ? record.message : undefined);

    error.name = typeof record.name === "string" ? record.name : "Error";
    error.stack = typeof record.stack === "string" ? record.stack : error.stack;

    return error;
  }

  if (type === "date" && typeof record.value === "string") {
    return new Date(record.value);
  }

  if (type === "regexp" && typeof record.value === "string") {
    return record.value;
  }

  if (type === "map" && Array.isArray(record.entries)) {
    return new Map(
      record.entries.map((entry): [unknown, unknown] =>
        Array.isArray(entry)
          ? [reviveRendererLogValue(entry[0]), reviveRendererLogValue(entry[1])]
          : [entry, undefined]
      )
    );
  }

  if (type === "set" && Array.isArray(record.values)) {
    return new Set(record.values.map(reviveRendererLogValue));
  }

  if (typeof type === "string" && typeof record.value === "string") {
    return record.value;
  }

  return Object.fromEntries(
    Object.entries(record).map(([key, nestedValue]) => [key, reviveRendererLogValue(nestedValue)])
  );
}

function writeLogLine(
  logPath: string,
  level: LogLevel,
  data: unknown[],
  metadata: LogMetadata = {}
): string {
  const line = formatLogLine(level, data, metadata);

  appendLogLine(logPath, line);

  return line;
}

function appendLogLine(logPath: string, line: string): void {
  try {
    fs.mkdirSync(path.dirname(logPath), { recursive: true });
    fs.appendFileSync(logPath, `${line}\n`, "utf8");
  } catch (error) {
    reportLogWriteError(error);
  }
}

function reportLogWriteError(error: unknown): void {
  if (!writeErrorReported) {
    writeErrorReported = true;
    originalConsole.error("[Logging] Failed to write log file", error);
  }
}

function formatLogLine(level: LogLevel, data: unknown[], metadata: LogMetadata): string {
  const timestamp = new Date().toISOString();
  const metadataText = formatMetadata(metadata);
  const message = formatWithOptions({ colors: false, depth: 6 }, ...data).replace(
    /\r?\n/g,
    "\n    "
  );

  return [`[${timestamp}]`, `[${level.toUpperCase()}]`, metadataText, message]
    .filter(Boolean)
    .join(" ");
}

function formatConsoleLogLine(line: string, level: LogLevel): string {
  const levelText = `[${level.toUpperCase()}]`;

  return line.replace(levelText, `${ANSI_LEVEL_COLORS[level]}${levelText}${ANSI_RESET}`);
}

function formatMetadata(metadata: LogMetadata): string {
  const location = formatLocation(metadata.file, metadata.line);
  const metadataText = Object.entries(metadata)
    .filter(
      ([key, value]) => key !== "file" && key !== "line" && value !== undefined && value !== ""
    )
    .map(([key, value]) => `[${key}=${JSON.stringify(String(value))}]`)
    .join(" ");

  return [location, metadataText].filter(Boolean).join(" ");
}

function formatLocation(
  file: string | number | undefined,
  line: string | number | undefined
): string | null {
  if (file === undefined || file === "") {
    return null;
  }

  if (line === undefined || line === "") {
    return String(file);
  }

  return `[${String(file)}:${String(line)}]`;
}

function getBackendLogMetadata(): LogMetadata {
  const stack = new Error().stack;

  if (!stack) {
    return {};
  }

  for (const line of stack.split(/\r?\n/).slice(1)) {
    if (isInternalLogStackLine(line)) {
      continue;
    }

    const callSite = parseStackCallSite(line);

    if (callSite) {
      const sourceCallSite = mapCompiledCallSite(callSite);

      return {
        file: toProjectPath(sourceCallSite.file),
        line: sourceCallSite.line,
      };
    }
  }

  return {};
}

function isInternalLogStackLine(line: string): boolean {
  return [
    "getBackendLogMetadata",
    "isInternalLogStackLine",
    "parseStackCallSite",
    "formatConsoleLogLine",
    "writeLogLine",
    "console.",
  ].some((marker) => line.includes(marker));
}

function parseStackCallSite(line: string): StackCallSite | null {
  const match = line.match(
    /\(?((?:[A-Za-z]:\\|\/|file:\/\/|https?:\/\/|app:\/\/|webpack:\/\/).+?):(\d+):(\d+)\)?$/
  );

  if (!match) {
    return null;
  }

  return {
    file: match[1],
    line: Number(match[2]),
    column: Number(match[3]),
  };
}

function normalizeSourcePath(source: string | undefined): string | undefined {
  if (!source) {
    return undefined;
  }

  try {
    const url = new URL(source);

    if (url.protocol === "file:") {
      return normalizeWindowsPath(decodeURIComponent(url.pathname));
    }

    if (
      url.protocol === "http:" ||
      url.protocol === "https:" ||
      url.protocol === "app:" ||
      url.protocol === "webpack:"
    ) {
      return decodeURIComponent(url.pathname).replace(/^\/+/, "");
    }
  } catch {
    // Fall through to plain path cleanup.
  }

  return source.replace(/[?#].*$/, "");
}

function normalizeWindowsPath(source: string): string {
  return source.replace(/^\/([A-Za-z]:\/)/, "$1");
}

function mapCompiledCallSite(callSite: StackCallSite): StackCallSite {
  try {
    const sourceMap = getSourceMapConsumer(callSite.file);

    if (!sourceMap || typeof sourceMap.originalPositionFor !== "function") {
      return callSite;
    }

    const originalPosition = sourceMap.originalPositionFor({
      line: callSite.line,
      column: Math.max(callSite.column - 1, 0),
    });

    if (!originalPosition.source || !originalPosition.line) {
      return callSite;
    }

    return {
      file: originalPosition.source,
      line: originalPosition.line,
      column: originalPosition.column + 1,
    };
  } catch {
    return callSite;
  }
}

function getSourceMapConsumer(sourceFile: string): SourceMapConsumer | null {
  const filePath = toFileSystemPath(sourceFile);

  if (!filePath) {
    return null;
  }

  const sourceMapPath = `${filePath}.map`;
  const cached = sourceMapConsumers.get(sourceMapPath);

  if (cached !== undefined) {
    return cached;
  }

  try {
    const rawSourceMap = JSON.parse(fs.readFileSync(sourceMapPath, "utf8")) as RawSourceMap;
    const consumer = new SourceMapConsumer(rawSourceMap);

    if (
      !consumer ||
      typeof (consumer as unknown as { originalPositionFor?: unknown }).originalPositionFor !==
        "function"
    ) {
      sourceMapConsumers.set(sourceMapPath, null);
      return null;
    }

    sourceMapConsumers.set(sourceMapPath, consumer);

    return consumer;
  } catch {
    sourceMapConsumers.set(sourceMapPath, null);
    return null;
  }
}

function toFileSystemPath(source: string): string | null {
  try {
    if (source.startsWith("file://")) {
      return fileURLToPath(source);
    }
  } catch {
    return null;
  }

  if (/^[A-Za-z]:\\/.test(source) || path.isAbsolute(source)) {
    return source;
  }

  return null;
}

function toProjectPath(source: string): string {
  const normalizedSource = normalizeSourcePath(source) ?? source;
  const absolutePath = toAbsoluteProjectPath(normalizedSource);

  if (absolutePath) {
    return path.relative(getProjectRoot(), absolutePath).replace(/\\/g, "/");
  }

  return normalizedSource.replace(/\\/g, "/").replace(/^(\.\.\/)+/, "");
}

function toAbsoluteProjectPath(source: string): string | null {
  const normalized = source.replace(/\\/g, "/");
  const sourceIndex = normalized.lastIndexOf("/src/");

  if (sourceIndex >= 0) {
    return path.join(getProjectRoot(), normalized.slice(sourceIndex + 1));
  }

  if (normalized.startsWith("src/")) {
    return path.join(getProjectRoot(), normalized);
  }

  const filePath = toFileSystemPath(source);

  if (filePath) {
    return filePath;
  }

  return null;
}

function getProjectRoot(): string {
  if (app.isPackaged) {
    return path.dirname(app.getPath("exe"));
  }

  return app.getAppPath();
}
