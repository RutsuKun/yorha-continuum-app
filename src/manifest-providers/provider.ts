import { fetch } from '@tauri-apps/plugin-http';
import { ModLoaderManifest, ModManifest } from "../interfaces";

type ProviderType = "YASUPA_DE_GIT" | "NEXUS_MODS";

interface ManifestProviderBase {
    fetchManifest(manifestId: string): Promise<ModManifest>;
    fetchModLoaderManifest(manifestId: string): Promise<ModLoaderManifest>;
}

class ProviderYasupaDeGit implements ManifestProviderBase {
    public async fetchManifest(manifestId: string) {
        const response = await fetch(`https://gitlab.yasupa.de/nams/releases/-/raw/master/mods/${manifestId}/manifest.json`, { method: "GET" });

        try {
            const data = await response.json();

            console.log('FETCHED MANIFEST: ', data.id);
            return data
        } catch (error) {

        }

    }

    public async fetchModLoaderManifest(manifestId: string) {
        const response = await fetch(`https://gitlab.yasupa.de/nams/releases/-/raw/master/mod-loaders/${manifestId}/manifest.json`, { method: "GET" });

        try {
            const data = await response.json();

            console.log('FETCHED MOD LOADER MANIFEST: ', data.id);
            return data
        } catch (error) { }
    }
}

class ProviderNexusMods implements ManifestProviderBase {
    // @ts-ignore
    public async fetchManifest(manifestId: string): Promise<ModManifest> {
        throw new Error("Not implemented") as unknown as ModManifest;
    }

    // @ts-ignore
    public async fetchModLoaderManifest(manifestId: string): Promise<ModLoaderManifest> {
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