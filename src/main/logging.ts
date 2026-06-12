import type { BrowserWindow } from "electron";
import { app } from "electron";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { formatWithOptions } from "node:util";

const APP_DATA_FOLDER = "yorha-continuum-app";
const LOGS_FOLDER = "logs";
const BACKEND_LOG_FILE = "yorha-continuum-backend.log";
const FRONTEND_LOG_FILE = "yorha-continuum-frontend.log";
const FORMATTED_LOG_LINE_PATTERN = /^\[\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z\] \[(?:DEBUG|INFO|WARN|ERROR)\](?:\s|$)/;
const ANSI_RESET = "\x1b[0m";
const ANSI_LEVEL_COLORS: Record<LogLevel, string> = {
  debug: "\x1b[90m",
  info: "\x1b[36m",
  warn: "\x1b[33m",
  error: "\x1b[31m"
};

type LogLevel = "debug" | "info" | "warn" | "error";
type ConsoleMethod = "debug" | "log" | "info" | "warn" | "error";

interface Logging {
  backendLogPath: string;
  frontendLogPath: string;
  attachRendererLogger: (win: BrowserWindow, label: string) => void;
}

const consoleLevels: Record<ConsoleMethod, LogLevel> = {
  debug: "debug",
  log: "info",
  info: "info",
  warn: "warn",
  error: "error"
};

const originalConsole: Record<ConsoleMethod, (...data: unknown[]) => void> = {
  debug: console.debug.bind(console),
  log: console.log.bind(console),
  info: console.info.bind(console),
  warn: console.warn.bind(console),
  error: console.error.bind(console)
};

let consoleLoggerInstalled = false;
let writeErrorReported = false;

export function initializeLogging(): Logging {
  const logsPath = getLogsPath();
  const backendLogPath = path.join(logsPath, BACKEND_LOG_FILE);
  const frontendLogPath = path.join(logsPath, FRONTEND_LOG_FILE);

  installBackendConsoleLogger(backendLogPath);

  writeLogLine(backendLogPath, "info", ["Backend logging started"]);
  writeLogLine(frontendLogPath, "info", ["Frontend logging started"]);

  return {
    backendLogPath,
    frontendLogPath,
    attachRendererLogger: (win, label) => attachRendererLogger(win, label, frontendLogPath)
  };
}

function getLogsPath(): string {
  const appDataRoot = process.platform === "win32"
    ? app.getPath("appData")
    : os.homedir();

  return path.join(appDataRoot, APP_DATA_FOLDER, LOGS_FOLDER);
}

function installBackendConsoleLogger(logPath: string): void {
  if (consoleLoggerInstalled) {
    return;
  }

  consoleLoggerInstalled = true;

  for (const method of Object.keys(consoleLevels) as ConsoleMethod[]) {
    console[method] = (...data: unknown[]) => {
      const level = consoleLevels[method];
      const line = writeLogLine(logPath, level, data);

      originalConsole[method](formatConsoleLogLine(line, level));
    };
  }
}

function attachRendererLogger(win: BrowserWindow, label: string, logPath: string): void {
  win.webContents.on("console-message", (details, legacyLevel, legacyMessage, legacyLine, legacySourceId) => {
    const level = normalizeRendererLevel(details.level ?? legacyLevel);
    const message = details.message ?? legacyMessage;
    const lineNumber = details.lineNumber ?? legacyLine;
    const sourceId = details.sourceId ?? legacySourceId;

    writeRendererLogLine(logPath, level, message, {
      window: label,
      source: sourceId,
      line: lineNumber
    });
  });

  win.webContents.on("render-process-gone", (_event, details) => {
    writeLogLine(logPath, "error", ["Renderer process exited", details], {
      window: label
    });
  });
}

function writeRendererLogLine(
  logPath: string,
  level: LogLevel,
  message: string,
  metadata: Record<string, string | number | undefined>
): string {
  if (FORMATTED_LOG_LINE_PATTERN.test(message)) {
    appendLogLine(logPath, message);
    return message;
  }

  return writeLogLine(logPath, level, [message], metadata);
}

function normalizeRendererLevel(level: Electron.WebContentsConsoleMessageEventParams["level"] | number | undefined): LogLevel {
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

function writeLogLine(
  logPath: string,
  level: LogLevel,
  data: unknown[],
  metadata: Record<string, string | number | undefined> = {}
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
    if (!writeErrorReported) {
      writeErrorReported = true;
      originalConsole.error("[Logging] Failed to write log file", error);
    }
  }
}

function formatLogLine(
  level: LogLevel,
  data: unknown[],
  metadata: Record<string, string | number | undefined>
): string {
  const timestamp = new Date().toISOString();
  const metadataText = Object.entries(metadata)
    .filter((entry): entry is [string, string | number] => entry[1] !== undefined && entry[1] !== "")
    .map(([key, value]) => `${key}=${JSON.stringify(String(value))}`)
    .join(" ");
  const message = formatWithOptions({ colors: false, depth: 6 }, ...data)
    .replace(/\r?\n/g, "\n    ");

  return [
    `[${timestamp}]`,
    `[${level.toUpperCase()}]`,
    metadataText,
    message
  ].filter(Boolean).join(" ");
}

function formatConsoleLogLine(line: string, level: LogLevel): string {
  const levelText = `[${level.toUpperCase()}]`;

  return line.replace(levelText, `${ANSI_LEVEL_COLORS[level]}${levelText}${ANSI_RESET}`);
}
