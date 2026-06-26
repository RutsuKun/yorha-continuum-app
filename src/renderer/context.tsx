import { useMemo, useState } from "react";

import useAppData from "./hooks/use-app-data";
import { AppContext } from "./hooks/use-context";
import useManifests from "./hooks/use-manifests";
import { ControllerType } from "./interfaces";

type GamepadData = {
  active: boolean;
  type: ControllerType;
};

type InternalContext = {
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

  const { manifests, manifestsState, launchers, fetchManifests } = useManifests();

  const appData = useAppData({ init: true, manifests, launchers });
  const value = useMemo<TAppContext>(
    () => ({
      gamepad,
      setGamepad,
      manifests,
      manifestsState,
      launchers,
      fetchManifests,
      ...appData,
    }),
    [gamepad, manifests, manifestsState, launchers, fetchManifests, appData]
  );

  return <AppContext.Provider value={value}>{children}</AppContext.Provider>;
}
