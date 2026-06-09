import { isElectron } from "./runtime";

export async function open(target: string): Promise<void> {
  if (!isElectron()) return;
  await window.electronAPI.openExternal(target);
}
