export type LinuxPackageType = "appimage" | "snap" | "flatpak" | "deb" | "rpm" | "native";
export type UpdateAction = "auto" | "store" | "manual" | "nexus";

export type UpdateStatus =
  "checking" | "available" | "not-available" | "downloaded" | "error" | "exit";

export interface UpdateInfo {
  version: string;
  notes?: string;
  mandatory?: boolean;
  packageType?: LinuxPackageType;
  updateAction?: UpdateAction;
  storeUrl?: string;
  storeFallbackUrl?: string;
  storeName?: string;
}

export interface UpdateProgress {
  percent: number;
  bytesPerSecond: number;
}
