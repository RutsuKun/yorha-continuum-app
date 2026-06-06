export type OsType = "windows" | "macos" | "linux";

export function getOsType(): OsType {
  if (process.platform === "win32") {
    return "windows";
  }

  if (process.platform === "darwin") {
    return "macos";
  }

  return "linux";
}
