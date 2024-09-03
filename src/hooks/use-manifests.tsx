import { useEffect, useState } from "react";
import { fetch } from '@tauri-apps/api/http';
import { GameType, ModLoaderManifest, ModManifest } from "../interfaces";
import { getProvider, ProviderType } from "../manifest-providers/provider";

interface Props {
    game: GameType;
}

export default function useManifests({ game }: Props) {
    const [manifestsState, setManifestsState] = useState<"loading" | "fetched" | "error">("loading");
    const [manifests, setManifests] = useState<ModManifest[]>([]);
    const [modLoaders, setModLoaders] = useState<ModLoaderManifest[]>([]);

    const fetchManifestsList = async (): Promise<{ id: string; type: "mod-loader" | "mod"; provider: ProviderType }[]> => {
        const { data } = await fetch<{ id: string; type: "mod-loader" | "mod"; provider: ProviderType }[]>(`https://git.yasupa.de/RutsuKun/nams-releases/raw/branch/nier-hub/${game}/manifests.json`, { method: "GET" });
        return data;
    }

    const fetchManifests = async () => {
        const list = await fetchManifestsList();

        Promise.all(
            list.filter((item) => item.type === "mod").map((m) => getProvider(m.provider).fetchManifest(game, m.id))
        ).then((allManifests) => {
            setManifests(allManifests);
            setManifestsState("fetched");
            console.log('FETCHED MANIFESTS (mods) ', allManifests);
        }).catch((err) => {
            console.log("ERROR", err);
            setManifestsState("error");
        });

        Promise.all(
            list.filter((item) => item.type === "mod-loader").map((m) => getProvider(m.provider).fetchModLoaderManifest(game, m.id))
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
    }, [game]);

    return { manifests, manifestsState, modLoaders, fetchManifests }
}