import { isElectron } from "./runtime";

export async function relaunch(): Promise<void> {
  if (!isElectron()) return;
  await window.electronAPI.relaunch();
}

export async function exit(): Promise<void> {
  if (!isElectron()) return;
  await window.electronAPI.exit();
}
