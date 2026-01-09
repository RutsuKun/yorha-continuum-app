import { createContext, useState } from 'react';
import useManifests from './hooks/use-manifests';
import useAppData from './hooks/use-app-data';

type BaseContext = {
    currentTab: string;
    setCurrentTab: (tab: string) => void;
}

type TAppContext = BaseContext & ReturnType<typeof useManifests> & ReturnType<typeof useAppData>;

export const AppContext = createContext<TAppContext>(null);

interface Props {
    children: React.ReactNode;
}

export default function AppContextProvider({ children }: Props) {
    const [currentTab, setCurrentTab] = useState("browse");

    const {
        manifests,
        manifestsState,
        modLoaders,
        fetchManifests
    } = useManifests({
        useV3: true
    });

    const appData = useAppData({ init: true, manifests, modLoaders });

    const _setCurrentTab = (tab: string) => {
        setCurrentTab(() => tab);
    }

    return (
        <AppContext.Provider value={{
            currentTab,
            setCurrentTab: _setCurrentTab,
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