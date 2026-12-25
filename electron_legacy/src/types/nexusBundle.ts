export interface NexusBundledRelease {
  version: string;
  size: string;
  checksum: string;
}

export interface NexusBundledItem {
  id: string;
  type: "launcher" | "mod";
  file: string;
  variationId: string | null;
  release: NexusBundledRelease;
}

export interface NexusBundledManifest {
  generatedAt: string;
  items: Record<string, NexusBundledItem>;
}
