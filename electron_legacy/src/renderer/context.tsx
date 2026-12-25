import { useMemo, useState } from "react";

import { useApiProvider } from "./hooks/use-api";
import useAppData from "./hooks/use-app-data";
import { AppContext } from "./hooks/use-context";
import useManifests from "./hooks/use-manifests";
import { ControllerType } from "./interfaces";

type GamepadData = {
  active: boolean;
  type: ControllerType;
};

type InternalContext = {
  api: ReturnType<typeof useApiProvider>;
  gamepad: GamepadData;
  setGamepad: (gamepad: GamepadData) => void;
};

export type TAppContext = InternalContext &
  ReturnType<typeof useManifests> &
  ReturnType<typeof useAppData>;

interface Props {
  children: React.ReactNode;
}

export default function AppContextProvider({ children }: Props) {
  const [gamepad, setGamepad] = useState<GamepadData>({
    active: false,
    type: null,
  });

  const api = useApiProvider();
  const { manifests, manifestsState, launchers, fetchManifests } = useManifests();

  const appData = useAppData({ init: true, manifests, launchers });
  const value = useMemo<TAppContext>(
    () => ({
      api,
      gamepad,
      setGamepad,
      manifests,
      manifestsState,
      launchers,
      fetchManifests,
      ...appData,
    }),
    [api, gamepad, manifests, manifestsState, launchers, fetchManifests, appData]
  );

  return <AppContext value={value}>{children}</AppContext>;
}
