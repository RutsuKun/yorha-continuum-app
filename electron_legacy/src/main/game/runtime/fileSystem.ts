import { existsSync, readdirSync, statSync } from "node:fs";
import path from "node:path";

export function listDirectories(parentDir: string): string[] {
  try {
    return readdirSync(parentDir)
      .map((entry) => path.join(parentDir, entry))
      .filter((entryPath) => {
        try {
          return statSync(entryPath).isDirectory();
        } catch {
          return false;
        }
      });
  } catch {
    return [];
  }
}

export function findExistingFile(candidates: string[]): string | null {
  return candidates.find((candidate) => existsSync(candidate)) ?? null;
}

export function findOnPath(commands: string[]): string | null {
  const pathValue = process.env.PATH ?? "";
  const pathParts = pathValue.split(path.delimiter).filter(Boolean);

  for (const command of commands) {
    if (path.isAbsolute(command) && existsSync(command)) {
      return command;
    }

    for (const pathPart of pathParts) {
      const candidate = path.join(pathPart, command);
      if (existsSync(candidate)) {
        return candidate;
      }
    }
  }

  return null;
}

export function formatError(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
