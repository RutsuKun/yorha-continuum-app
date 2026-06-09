import { fetch as tauriFetch } from '../tauri-compat/plugin-http';
import { Manifest, ManifestRelease, LauncherManifest, ModManifest } from '../interfaces';
import { useCallback, useEffect, useMemo, useState } from 'react';
import { core } from '../tauri-compat/api';
import { withFreshReleaseRequest } from '../utils/release-fetch';

const fetch = core.isTauri() ? tauriFetch : window.fetch;

export const fetchRelease = async (url: string): Promise<ManifestRelease> => {
    console.log("[FETCH RELEASE] url: ", url);
    const [requestUrl, requestInit] = withFreshReleaseRequest(url, { method: "GET" });
    const response = await fetch(requestUrl, requestInit);

    if (!response.ok) {
        throw new Error(`Release request failed: ${response.status} ${response.statusText}`);
    }

    return response.json();
}

export default function useManifests() {
    const [manifestsState, setManifestsState] = useState<"loading" | "fetched" | "error">("loading");
    const [manifests, setManifests] = useState<ModManifest[]>([]);
    const [launchers, setLaunchers] = useState<LauncherManifest[]>([]);

    const fetchManifestsList = useCallback(async (): Promise<Manifest[]> => {
        const [requestUrl, requestInit] = withFreshReleaseRequest(`https://gitlab.yasupa.de/nams/releases/-/raw/v4/manifests.json`, { method: "GET" });
        const response = await fetch(requestUrl, requestInit);

        if (!response.ok) {
            throw new Error(`Manifest request failed: ${response.status} ${response.statusText}`);
        }

        const data = await response.json();

        if (!Array.isArray(data)) {
            throw new Error("Manifest response is not a list");
        }

        return data;
    }, []);

    const fetchManifests = useCallback(async () => {
        try {
            const list = await fetchManifestsList();

            setManifests(list.filter((item): item is ModManifest => item.type === "mod"));
            setLaunchers(list.filter((item): item is LauncherManifest => item.type === "launcher"));
            setManifestsState("fetched");

            console.log('[useManifests] fetchManifests allManifests: ', list);
        } catch (err) {
            console.log("ERROR", err);
            setManifestsState("error");
        }
    }, [fetchManifestsList]);

    useEffect(() => {
        setManifests([]);
        setLaunchers([]);
        setManifestsState("loading");
        void fetchManifests();
    }, [fetchManifests]);

    return useMemo(() => ({
        manifests,
        manifestsState,
        launchers,
        fetchManifests
    }), [manifests, manifestsState, launchers, fetchManifests]);
}
