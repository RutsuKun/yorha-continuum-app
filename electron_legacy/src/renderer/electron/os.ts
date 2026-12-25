export type OsType = "windows" | "macos" | "linux";

export async function type(): Promise<OsType> {
  return window.electronAPI.getOsType();
}
