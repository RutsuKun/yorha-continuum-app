export type GameType = "nier-automata" | "nier-replicant";

interface ModManifestBase {
    id: string;
    name: string;
    description: string;
    image: string;
    author: {
        avatar: string;
        name: string;
    };
    links: ModManifestLinkType[];
}

export interface ModLoaderManifest extends ModManifestBase {
    id: string;
    type: "mod-loader";
    file: string;
    url: string;
    size: string;
    version: string;
    checksum: string;
    canReplace: ["xinput1_4.dll", "dinput8.dll"];
    canInject: boolean;
}

export interface ModDllManifest extends ModManifestBase {
    type: "mod-dll";
    file: string;
    requiredModLoader: string;
    news: string;
    updates: string;
    variations: ModManifestVariation[];
}

export interface ModGameManifest extends ModManifestBase {
    type: "game-mod";
    news: string;
    updates: string;
    variations: ModManifestVariation[];
}

export interface ModManifestVariation {
    id: string;
    name: string;
    description: string;
    url: string;
    size: string;
    version: string;
    checksum: string;
    files: ModManifestGameFile[];
}

interface ModManifestGameFile {
    path: string;
    size: string;
    checksum: string;
}

export type ModManifest = ModLoaderManifest | ModDllManifest | ModGameManifest;

export type ModManifestLinkType = ModManifestLink | ModManifestModal;

interface ModManifestLink {
    type: "link";
    icon: string;
    name: string;
    link: string;
}

interface ModManifestModal {
    type: "modal";
    icon: string;
    name: string;
    modal: string;
}