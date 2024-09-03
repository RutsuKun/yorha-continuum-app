import { fetch } from '@tauri-apps/api/http';
import { GameType, ModLoaderManifest, ModManifest } from "../interfaces";

type ProviderType = "YASUPA_DE_GIT" | "NEXUS_MODS";

interface ManifestProviderBase {
    fetchManifest(gameType: GameType, manifestId: string): Promise<ModManifest>;
    fetchModLoaderManifest(gameType: GameType, manifestId: string): Promise<ModLoaderManifest>;
}

class ProviderYasupaDeGit implements ManifestProviderBase {
    public async fetchManifest(gameType: GameType, manifestId: string) {
        const { data } = await fetch<ModManifest>(`https://git.yasupa.de/RutsuKun/nams-releases/raw/branch/nier-hub/${gameType}/mods/${manifestId}/manifest.json`, { method: "GET" });
        console.log('FETCHED MANIFEST: ', data.id);
        return data
    }

    public async fetchModLoaderManifest(gameType: GameType, manifestId: string) {
        const { data } = await fetch<ModLoaderManifest>(`https://git.yasupa.de/RutsuKun/nams-releases/raw/branch/nier-hub/${gameType}/mod-loaders/${manifestId}/manifest.json`, { method: "GET" });
        console.log('FETCHED MOD LOADER MANIFEST: ', data.id);
        return data
    }
}

class ProviderNexusMods implements ManifestProviderBase {
    // @ts-ignore
    public async fetchManifest(gameType: GameType, manifestId: string): Promise<ModManifest> {
        throw new Error("Not implemented") as unknown as ModManifest;
    }

     // @ts-ignore
     public async fetchModLoaderManifest(gameType: GameType, manifestId: string): Promise<ModLoaderManifest> {
         throw new Error("Not implemented") as unknown as ModLoaderManifest;
     }
}


const getProvider = (providerType: ProviderType): ManifestProviderBase => {
    switch (providerType) {
        case "YASUPA_DE_GIT":
            return new ProviderYasupaDeGit()
        case "NEXUS_MODS":
            return new ProviderNexusMods();
    }
}

export type { ProviderType };
export { getProvider };