import { isElectron } from "./runtime";

interface DialogFilter {
  name: string;
  extensions: string[];
}

interface OpenOptions {
  directory?: boolean;
  multiple?: boolean;
  title?: string;
  filters?: DialogFilter[];
}

export async function open(options: OpenOptions): Promise<string | string[] | null> {
  if (!isElectron()) return null;
  return window.electronAPI.openDialog(options);
}
