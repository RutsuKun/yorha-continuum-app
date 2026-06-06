import { fetch as tauriFetch } from '../tauri-compat/plugin-http';
import { Manifest, ManifestRelease, LauncherManifest, ModManifest } from '../interfaces';
import { useEffect, useState } from 'react';
import { core } from '../tauri-compat/api';
import { withFreshReleaseRequest } from '../utils/release-fetch';

const fetch = core.isTauri() ? tauriFetch : window.fetch;

export const fetchRelease = async (url: string): Promise<ManifestRelease> => {
    console.log("[FETCH RELEASE] url: ", url);
    const [requestUrl, requestInit] = withFreshReleaseRequest(url, { method: "GET" });
    const response = await fetch(requestUrl, requestInit);

    try {
        return await response.json();
    } catch (error) {
        console.error("ERROR", error);
        return null;
    }
}

export default function useManifests() {
    const [manifestsState, setManifestsState] = useState<"loading" | "fetched" | "error">("loading");
    const [manifests, setManifests] = useState<ModManifest[]>([]);
    const [launchers, setLaunchers] = useState<LauncherManifest[]>([]);

    const fetchManifestsList = async (): Promise<Manifest[]> => {
        const [requestUrl, requestInit] = withFreshReleaseRequest(`https://gitlab.yasupa.de/nams/releases/-/raw/v4/manifests.json`, { method: "GET" });
        const response = await fetch(requestUrl, requestInit);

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
            setLaunchers(() => list.filter((item) => item.type === "launcher"));

            console.log('[useManifests] fetchManifests allManifests: ', list);
        } catch (err) {
            console.log("ERROR", err);
            setManifestsState("error");
        }
    }



    useEffect(() => {
        setManifests([]);
        setLaunchers([]);
        setManifestsState("loading");
        fetchManifests();
    }, []);

    return { manifests, manifestsState, launchers, fetchManifests }
}
