export interface DownloadEvent {
  chunkLength?: number;
  contentLength?: number;
}

export interface Update {
  available: boolean;
  version: string;
  body: string;
  download: (onEvent: (event: DownloadEvent) => void) => Promise<void>;
  install: () => Promise<void>;
  downloadAndInstall: () => Promise<void>;
}

export async function check(): Promise<Update | null> {
  return null;
}
