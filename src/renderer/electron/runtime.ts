export const isElectron = (): boolean => typeof window !== "undefined" && Boolean(window.electronAPI);

export const getCurrentWindowLabel = (): string => {
  const params = new URLSearchParams(window.location.search);
  return params.get("windowLabel") ?? "main";
};
