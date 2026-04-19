import { useEffect, useState } from 'react';
import type { UpdateStatus, UpdateProgress, UpdateInfo } from '../../types/updater';

export function useUpdater() {
  const [status, setStatus] = useState<UpdateStatus>('checking');
  const [progress, setProgress] = useState<number>(0);
  const [info, setInfo] = useState<UpdateInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const onStatusRef = window.updater.onStatus((state, data) => {
      console.log("onStatus", state, data);
      setStatus(state);

      if (state === 'available') {
        setInfo(data as UpdateInfo);
      }

      if (state === 'error') {
        setError(data as string);
      }
    });

    const onProgressRef = window.updater.onProgress((p: UpdateProgress) => {
      setProgress(p.percent);
    });

    return () => {
      onStatusRef();
      onProgressRef();
    }
  }, []);

  return {
    status,
    progress,
    info,
    error,
    check: window.updater.checkUpdate,
    download: window.updater.download,
    install: window.updater.install,
  };
}