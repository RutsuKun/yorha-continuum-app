export async function exists(path: string): Promise<boolean> {
  return window.electronAPI.fsExists(path);
}

export async function rename(oldPath: string, newPath: string): Promise<void> {
  return window.electronAPI.fsRename(oldPath, newPath);
}

export async function readTextFile(path: string): Promise<string> {
  return window.electronAPI.fsReadText(path);
}

export async function writeTextFile(path: string, data: string): Promise<void> {
  return window.electronAPI.fsWriteText(path, data);
}

export async function writeFile(path: string, data: Uint8Array): Promise<void> {
  return window.electronAPI.fsWriteBinary(path, Array.from(data));
}

export async function mkdir(path: string): Promise<void> {
  return window.electronAPI.fsMkdir(path);
}

export async function remove(path: string): Promise<void> {
  return window.electronAPI.fsRemove(path);
}
