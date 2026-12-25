import { isElectron } from "./runtime";

export async function resolve(...segments: string[]): Promise<string> {
  if (!isElectron()) return segments.join("/");
  return window.electronAPI.resolvePath(...segments);
}

export async function appDataRoot(): Promise<string> {
  if (!isElectron()) return "";
  return window.electronAPI.appDataRoot();
}

export async function homeDir(): Promise<string> {
  if (!isElectron()) return "";
  return window.electronAPI.homeDir();
}
