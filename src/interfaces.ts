export interface ModInfo {
    id: string;
    name: string;
    description: string;
    image: string;
}

export interface ModManifest {
    id: string;
    file: string;
    url: string;
    size: string;
    version: string;
    checksum: string;
}