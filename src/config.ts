export interface AppConfig {
    gamePath: string;
    modLoaderPath: string;
    installedMods: InstalledMod[]
}

export interface InstalledMod {
    id: string;
    version: string;
}