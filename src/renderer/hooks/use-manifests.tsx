import { fetch as tauriFetch } from '../tauri-compat/plugin-http';
import { Manifest, ManifestRelease, ModLoaderManifest, ModManifest } from '../interfaces';
import { useEffect, useState } from 'react';
import { core } from '../tauri-compat/api';

const fetch = core.isTauri() ? tauriFetch : window.fetch;

export const fetchRelease = async (url: string): Promise<ManifestRelease> => {
    console.log("[FETCH RELEASE] url: ", url);
    const response = await fetch(url, { method: "GET" });

    try {
        return await response.json();
    } catch (error) {
        console.error("ERROR", error);
        return null;
    }
}

interface Props {
    useV3: boolean;
}

export default function useManifests(props?: Props) {

    const useV3 = props?.useV3 || false;

    const [manifestsState, setManifestsState] = useState<"loading" | "fetched" | "error">("loading");
    const [manifests, setManifests] = useState<ModManifest[]>([]);
    const [modLoaders, setModLoaders] = useState<ModLoaderManifest[]>([]);

    const fetchManifestsList = async (): Promise<Manifest[]> => {
        const response = await fetch(`https://gitlab.yasupa.de/nams/releases/-/raw/${useV3 ? "v3" : "v2"}/manifests.json`, { method: "GET" });

        try {
            const data = await response.json();
            return data;
        } catch (error) { }
    }

    const fetchManifests = async () => {
        try {
            const list = await fetchManifestsList();

            setManifests(() => list.filter((item) => item.type === "mod"));
            setManifestsState(() => "fetched");
            setModLoaders(() => list.filter((item) => item.type === "mod-loader"));

            console.log('[useManifests] fetchManifests allManifests: ', list);
        } catch (err) {
            console.log("ERROR", err);
            setManifestsState("error");
        }
    }



    useEffect(() => {
        setManifests([]);
        setModLoaders([]);
        setManifestsState("loading");
        fetchManifests();
    }, []);

    return { manifests, manifestsState, modLoaders, fetchManifests }
}