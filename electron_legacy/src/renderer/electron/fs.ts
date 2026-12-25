import { withFreshReleaseRequest } from "../utils/release-fetch";

type DownloadProgressPayload = {
  id: string;
  loaded: number;
  total: number | null;
};

type DownloadProgressHandler = (percent: number, downloaded: string, total: string) => void;

const formatBytes = (bytes: number) => {
  if (bytes === 0) {
    return "0 B";
  }

  const unit = 1024;
  const sizes = ["B", "KB", "MB", "GB", "TB"];
  const index = Math.floor(Math.log(bytes) / Math.log(unit));

  return `${parseFloat((bytes / Math.pow(unit, index)).toFixed(2))} ${sizes[index]}`;
};

const createDownloadId = () => {
  if (window.crypto?.randomUUID) {
    return window.crypto.randomUUID();
  }

  return `${Date.now()}-${Math.random().toString(36).slice(2)}`;
};

const isDownloadProgressPayload = (payload: unknown): payload is DownloadProgressPayload =>
  typeof payload === "object" &&
  payload !== null &&
  typeof (payload as DownloadProgressPayload).id === "string" &&
  typeof (payload as DownloadProgressPayload).loaded === "number" &&
  ((payload as DownloadProgressPayload).total === null ||
    typeof (payload as DownloadProgressPayload).total === "number");

const serializeRequestInit = (init: RequestInit) => ({
  cache: init.cache,
  headers: init.headers ? Object.fromEntries(new Headers(init.headers).entries()) : undefined,
  method: init.method,
});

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

export async function extractZip(zipPath: string, target: string): Promise<void> {
  return window.electronAPI.fsExtractZip(zipPath, target);
}

export async function installBundledModFile(manifestId: string, targetPath: string): Promise<void> {
  return window.electronAPI.nexusInstallBundledFile(manifestId, targetPath);
}

export async function downloadFile(
  path: string,
  url: string,
  onProgress: DownloadProgressHandler
): Promise<void> {
  const id = createDownloadId();
  const [requestUrl, requestInit] = withFreshReleaseRequest(url);
  const unsubscribe = window.electronAPI.on("fs:downloadFile:progress", (payload) => {
    if (!isDownloadProgressPayload(payload) || payload.id !== id) {
      return;
    }

    onProgress(
      payload.total ? (payload.loaded / payload.total) * 100 : 0,
      formatBytes(payload.loaded),
      payload.total ? formatBytes(payload.total) : "Unknown size"
    );
  });

  try {
    await window.electronAPI.fsDownloadFile(
      id,
      requestUrl,
      path,
      serializeRequestInit(requestInit)
    );
  } finally {
    unsubscribe();
  }
}
