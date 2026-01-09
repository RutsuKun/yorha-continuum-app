import { createContext, useState } from 'react';
import useManifests from './hooks/use-manifests';
import useAppData from './hooks/use-app-data';

type TAppContext = ReturnType<typeof useManifests> & ReturnType<typeof useAppData>;

export const AppContext = createContext<TAppContext>(null);

interface Props {
    children: React.ReactNode;
}

export default function AppContextProvider({ children }: Props) {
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