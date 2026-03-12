import { createContext, useState } from 'react';
import useManifests from './hooks/use-manifests';
import useAppData from './hooks/use-app-data';
import { ControllerType } from './interfaces';

type GamepadData = {
    active: boolean;
    type: ControllerType;
}

type InternalContext = {
    gamepad: GamepadData;
    setGamepad: (gamepad: GamepadData) => void;
}

type TAppContext = InternalContext & ReturnType<typeof useManifests> & ReturnType<typeof useAppData>;

export const AppContext = createContext<TAppContext>(null);

interface Props {
    children: React.ReactNode;
}

export default function AppContextProvider({ children }: Props) {
    const [gamepad, setGamepad] = useState<GamepadData>({
        active: false,
        type: null
    })
    const {
        manifests,
        manifestsState,
        modLoaders,
        fetchManifests
    } = useManifests({
        useV3: true
    });

    const appData = useAppData({ init: true, manifests, modLoaders });

    return (
        <AppContext.Provider value={{
            gamepad: gamepad,
            setGamepad: setGamepad,
            manifests,
            manifestsState,
            modLoaders,
            fetchManifests,
            ...appData
        }}>
            {children}
        </AppContext.Provider>
    )
}