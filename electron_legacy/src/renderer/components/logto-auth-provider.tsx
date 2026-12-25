import { core } from "@electron/api";
import { listen, UnlistenFn } from "@electron/event";
import { LogtoProvider } from "@logto/react";
import { type ReactNode, useEffect, useState } from "react";

import { logtoConfig } from "../logto";

export default function LogtoAuthProvider({ children }: { children: ReactNode }) {
  const [config, setConfig] = useState(() => ({ ...logtoConfig }));

  useEffect(() => {
    let refreshTimer: number | null = null;

    const scheduleAuthRefresh = () => {
      if (refreshTimer !== null) {
        window.clearTimeout(refreshTimer);
      }

      refreshTimer = window.setTimeout(() => {
        refreshTimer = null;
        setConfig({ ...logtoConfig });
      }, 50);
    };

    const handleStorage = (event: StorageEvent) => {
      if (event.key === null || event.key.startsWith("logto:")) {
        scheduleAuthRefresh();
      }
    };

    window.addEventListener("storage", handleStorage);

    let isDisposed = false;
    const unlisteners: UnlistenFn[] = [];

    if (core.isElectron()) {
      const subscribe = (event: "authenticated" | "signed-out") => {
        void listen(event, scheduleAuthRefresh).then((unlisten) => {
          if (isDisposed) {
            unlisten();
            return;
          }

          unlisteners.push(unlisten);
        });
      };

      subscribe("authenticated");
      subscribe("signed-out");
    }

    return () => {
      isDisposed = true;
      if (refreshTimer !== null) {
        window.clearTimeout(refreshTimer);
      }
      window.removeEventListener("storage", handleStorage);
      unlisteners.forEach((unlisten) => unlisten());
    };
  }, []);

  return <LogtoProvider config={config}>{children}</LogtoProvider>;
}
