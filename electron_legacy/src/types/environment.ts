export interface EnvironmentVersions {
  chrome?: string;
  electron?: string;
  node?: string;
  v8?: string;
}

export interface EnvironmentInfo {
  appName: string;
  appVersion: string;
  arch: string;
  cpuCount: number;
  cpuModel: string | null;
  endianness: string;
  freeMemoryBytes: number;
  isPackaged: boolean;
  machine: string;
  osName: string;
  osRelease: string;
  osType: string;
  osVersion: string;
  platform: string;
  totalMemoryBytes: number;
  versions: EnvironmentVersions;
}
