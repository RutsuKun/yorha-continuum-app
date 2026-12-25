export const isElectron = (): boolean =>
  typeof window !== "undefined" && Boolean(window.electronAPI);

export const getCurrentWindowLabel = (): string => {
  return window.electronAPI?.currentWindowLabel ?? "main";
};
