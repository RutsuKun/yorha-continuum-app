import { fetch } from '@tauri-apps/plugin-http';
import { ModLoaderManifest, ModManifest } from '../interfaces';
import { getProvider, ProviderType } from '../manifest-providers/provider';
import { useEffect, useState } from 'react';


export default function useManifests() {
    const [manifestsState, setManifestsState] = useState<"loading" | "fetched" | "error">("loading");
    const [manifests, setManifests] = useState<ModManifest[]>([]);
    const [modLoaders, setModLoaders] = useState<ModLoaderManifest[]>([]);

    const fetchManifestsList = async (): Promise<{ id: string; type: "mod-loader" | "mod"; provider: ProviderType }[]> => {
        const response = await fetch("https://gitlab.yasupa.de/nams/releases/-/raw/master/manifests.json", { method: "GET" });

        try {
            const data = await response.json();
            return data;
        } catch (error) { }
    }

    const fetchManifests = async () => {
        const list = await fetchManifestsList();

        Promise.all(
            list.filter((item) => item.type === "mod").map((m) => getProvider(m.provider).fetchManifest(m.id))
        ).then((allManifests) => {
            setManifests(allManifests);
            setManifestsState("fetched");
            console.log('[useManifests] fetchManifests allManifests: ', allManifests);
        }).catch((err) => {
            console.log("ERROR", err);
            setManifestsState("error");
        });

        Promise.all(
            list.filter((item) => item.type === "mod-loader").map((m) => getProvider(m.provider).fetchModLoaderManifest(m.id))
        ).then((allManifests) => {
            setModLoaders(allManifests);
            console.log('FETCHED MANIFESTS (mod loaders) ', allManifests);
        });
    }

    useEffect(() => {
        setManifests([]);
        setModLoaders([]);
        setManifestsState("loading");
        fetchManifests();
    }, []);

    return { manifests, manifestsState, modLoaders, fetchManifests }
}