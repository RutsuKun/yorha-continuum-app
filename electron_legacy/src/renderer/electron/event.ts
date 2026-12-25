import { isElectron } from "./runtime";

export type UnlistenFn = () => void;

export function listen<T>(
  event: string,
  callback: (payload: { payload: T }) => void
): Promise<UnlistenFn> {
  if (!isElectron()) {
    return Promise.resolve(() => undefined);
  }

  return Promise.resolve(
    window.electronAPI.on(event, (payload) => callback({ payload: payload as T }))
  );
}

export async function emit<T>(event: string, payload?: T): Promise<void> {
  if (!isElectron()) return;
  await window.electronAPI.emit(event, payload);
}
